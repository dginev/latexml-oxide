mod float_lines;
pub mod helpers;
pub mod id_index;
mod line_leading;
pub use line_leading::{LINE_SIZE, LineLeading};
mod node_box_removal;
pub mod notes;
pub mod resource;
mod step_anchor;
mod step_number;
mod step_objects;
pub use step_anchor::{holds_only_anchors, is_empty_anchor, shown_text};
pub use step_objects::StepKind;
pub mod tag;

use std::{
  borrow::Cow,
  collections::{BTreeSet, VecDeque},
  rc::Rc,
  sync::LazyLock,
};

use libxml::{
  readonly::RoNode,
  tree::{Document as XmlDoc, Namespace, Node, NodeType},
};
use regex::Regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::{
  BoxOps, Digested, DigestedData, Tbox, TexMode,
  binding::counter::dialect::RawRefstep,
  common::{
    arena::{self, SymHashMap, SymStr},
    error::{emit_error, emit_warn, *},
    font::{FONT_TEXT_DEFAULT, Font},
    locator::Locator,
    model,
    numeric_ops::NumericOps,
    object::Object,
    store::Stored,
    xml::{self, XML_NS, XPath, name_is},
  },
  definition::FontDirective,
  document::{
    resource::{BINDING_RESOURCE_CLASS, Resource, ResourceOrigin, is_remote},
    tag::{TagConstructionClosure, TagOptionName},
  },
  ligature::{self, FontTestClosure, LigatureClosure, LigatureMatcher},
  list::List,
  pin, state,
  util::radix::radix_alpha,
};

static HAS_NONSPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\S").unwrap());
static ONLY_SPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+$").unwrap());
static DASHES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\-\-+").unwrap());

static NON_MERGEABLE_ATTRIBUTES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
  HashSet::from_iter([
    "about",
    "aboutlabelref",
    "aboutidref",
    "resource",
    "resourcelabelref",
    "resourceidref",
    "property",
    "rel",
    "rev",
    "tyupeof",
    "datatype",
    "content",
    "data",
    "datamimetype",
    "dataencoding",
    // a frame stands round its own content: `\fbox{\fbox{x}}`, `\makebox[4cm]{\fbox{x}}`, `\text{\fbox{x}}`
    "framed",
  ])
});
// When merging attributes of two nodes, some attributes should be combined
// Merged space separated
static MERGE_ATTRIBUTE_SPACEJOIN: LazyLock<HashSet<&'static str>> =
  LazyLock::new(|| HashSet::from_iter(["class", "lists", "inlist", "labels"]));
// Merged ";" separated
static MERGE_ATTRIBUTE_SEMICOLONJOIN: LazyLock<HashSet<&'static str>> =
  LazyLock::new(|| HashSet::from_iter(["cssstyle"]));
// Summed lengths
static MERGE_ATTRIBUTE_SUMLENGTH: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
  HashSet::from_iter([
    "xoffset",
    "yoffset",
    "lpadding",
    "rpadding",
    "xtranslate",
    "ytranslate",
  ])
});

pub static FONT_ELEMENT_NAME: &str = "ltx:text";
pub static MATH_TOKEN_NAME: &str = "ltx:XMTok";
pub static MATH_HINT_NAME: &str = "ltx:XMHint";

/// Is `node` a phantom's hint holding its argument (`\phantom`, `\hphantom`, `\vphantom` in math, math_common.rs): a
/// box of its content, not spacing (OXIDIZED_DESIGN_DIVERGENCES #1141)? An empty argument (`\phantom{}`) makes none:
/// an empty `XMArg` before the parse, an `absent` token after it.
pub fn is_phantom_box(node: &Node) -> bool {
  node.get_name() == "XMHint"
    && node
      .get_attribute("name")
      .is_some_and(|name| name.ends_with("phantom"))
    && node
      .get_child_elements()
      .iter()
      .any(|child| match child.get_name().as_str() {
        "XMArg" => child.get_first_element_child().is_some(),
        "XMTok" => child.get_attribute("meaning").as_deref() != Some("absent"),
        _ => true,
      })
}

/// The parsed item of a list (an `XMath`, or an `XMArg` slot) that keeps its edge phantoms beside it (the math parser's
/// `parse_single`; OXIDIZED_DESIGN_DIVERGENCES #1141): its one element child but hints, when one of them is a phantom.
/// Content, OpenMath and text read the list as that item; presentation draws the row. Any phantom, not only a box: once
/// parsed, a phantom of spacing holds `absent` (`\sqrt{\phantom{\quad}x}`), and is still no item.
pub fn item_beside_phantoms(node: &Node) -> Option<Node> {
  let children = node.get_child_elements();
  let is_phantom = |child: &Node| {
    child.get_name() == "XMHint"
      && child
        .get_attribute("name")
        .is_some_and(|name| name.ends_with("phantom"))
  };
  if !children.iter().any(is_phantom) {
    return None;
  }
  let mut items = children
    .into_iter()
    .filter(|child| child.get_name() != "XMHint");
  let item = items.next()?;
  items.next().is_none().then_some(item)
}

/// How [`Document::close_element`] and its variants treat open descendants that do not
/// auto-close.
#[derive(Clone, Copy)]
enum CloseDescendants {
  /// An Error (`malformed`).
  Strict,
  /// An Info line: the source groups were abandoned and reported already.
  Abandoned,
}

pub struct Document {
  pub document:                  XmlDoc,
  pub pending:                   Vec<Node>,
  context:                       Option<XPath>,
  pub node:                      Node,
  pub node_boxes:                HashMap<usize, Digested>, // used to be _box attribute
  /// How often each box is in a node's long box list, for [`Document::remove_node_box`].
  node_box_tallies:              node_box_removal::NodeBoxTallies,
  /// Per-document index of `ltx:note` elements for `relocate_footnote`.
  notes:                         notes::NoteIndex,
  pub node_fonts:                HashMap<u64, Font>, // used to be _font attribute
  pub idstore:                   HashMap<String, Node>,
  /// While `prune_xmduals` runs: the elements carrying each `idref` value, so a collapsed dual's references are renamed
  /// without a whole-document `//*[@idref=…]` per dual (#802); `remove_node` and `merge_attributes` keep it current.
  idref_index:                   Option<HashMap<String, Vec<Node>>>,
  /// Streaming pass 1: every `xml:id` moved out of `idstore` by a spill.
  /// The GLOBAL half of id-collision dedup — a later build-time minting of
  /// the same id must rename exactly as eager would have (witness: the
  /// 131 MB book restarts chapter numbering per part, and the second `Ch1`
  /// collided only with a SPILLED chapter).
  pub spilled_ids:               rustc_hash::FxHashSet<String>,
  /// Streaming pass 1: the ids spilled runs mint their top nodes' ids under (`SegmentMeta::anchor`) while those
  /// elements stay resident; once one spills too, its `_ID_counter_*` attributes move to `spilled_anchor_counters`.
  spill_anchors:                 rustc_hash::FxHashSet<String>,
  spilled_anchor_counters:       rustc_hash::FxHashMap<String, Vec<(String, String)>>,
  /// Streaming pass 2: the segment's `SegmentMeta::anchor`. `generate_id` mints under it what eager mints under that
  /// element, the parse wrapper holding its counters.
  pub fragment_anchor_id:        Option<String>,
  /// Every SVG `id` (the svg schema's ID attribute, not `xml:id`) handed out
  /// (`record_svg_ids`). Ids only, no nodes or addresses: whether an element was already walked
  /// travels on the element itself (its `_svgid` mark), so a removed picture leaves nothing
  /// dangling, and an id stays taken once given.
  pub svg_ids:                   rustc_hash::FxHashSet<String>,
  /// The next suffix to try per SVG id base (`record_svg_ids`), so the n-th copy of a picture
  /// does not re-probe the n-1 suffixes before it.
  pub svg_id_suffixes:           rustc_hash::FxHashMap<String, i64>,
  /// Streaming pass 1: every namespace PREFIX (`xlink`, `svg`, …) an element
  /// or attribute of a spilled subtree used. `apply_document_namespace_
  /// declarations` declares a prefix on the root only when it is used
  /// (Perl behaviour) and scans the RESIDENT DOM; a prefix used solely inside
  /// spilled segments (`xlink:href` on `svg:pattern`/`svg:use`) was serialized
  /// unbound — six TikZ manuals flipped schema-invalid at the transition
  /// watermark (atableau, circuitikzmanual, tikzlings-doc, tkz-grapheur-doc-en/
  /// -fr, tzplot-doc; batch 56fr). Guard
  /// `streaming_declares_namespaces_used_only_in_spilled_segments`.
  pub spilled_ns_prefixes:       rustc_hash::FxHashSet<String>,
  // the rewrite labels used to be in each rewrite rule, but they make more sense in doc
  pub rewrite_labels:            HashMap<String, String>,
  /// Document-wide labels SHARED by every streaming pass-2 fragment and the
  /// spine, consulted only when `rewrite_labels` misses: the spilled content's
  /// and the spine's id-bearing ones, built once before pass 2. Copying the
  /// spilled index into each fragment's own map was quadratic in document size:
  /// 28,068 labels × 459,579 segments on the 131 MB witness = 12.9 billion
  /// String allocations. Frag-local labels still win.
  pub rewrite_labels_shared:     Option<Rc<HashMap<String, String>>>,
  // the following are internal "local"-based declarations in Perl
  localized_constructed_nodes:   Vec<Vec<Node>>,
  constructed_nodes:             Vec<Node>,
  /// Free-list of emptied `Vec<Node>` buffers, reused across `init_constructed_nodes`
  /// / `close_constructed_nodes` cycles. The per-body constructed-nodes frame pushes
  /// here after its elements are drained so the next `init_constructed_nodes` can pop
  /// a buffer with pre-existing capacity instead of heap-allocating a fresh one.
  /// Cuts the `Vec<Node>::from_iter` hotspot that dominated absorb profiles.
  reusable_node_buffers:         Vec<Vec<Node>>,
  localized_boxes:               Vec<(Option<Digested>, bool)>,
  /// Whether `box_to_absorb` never ended ([`crate::stomach::UNENDED`]), read when it was set: an
  /// alignment is absorbed while mutably borrowed.
  box_unended:                   bool,
  box_to_absorb:                 Option<Digested>, // local $LaTeXML::BOX;
  /// Transient handoff from `open_text`'s verbatim-space exception to
  /// `open_text_internal`: whitespace-only TYPEWRITER text (verbatim
  /// indentation / space-only verbatim lines) must be INSERTED even where
  /// the current node needs an auto-open to reach a `#PCDATA` context —
  /// both whitespace gates would otherwise drop it. Consumed (reset) by
  /// `open_text_internal`.
  verbatim_space_pending:        bool,
  /// The font the open text node's runs were inserted with ([`Self::open_text`]), for the ligature test
  /// when it closes. A run whose font changes only what the XML does not show — its encoding — opens no
  /// element and would merge into a text node of another encoding: a Latin `\textLR{``q''}` run inside an
  /// Arabic (LAE) paragraph took the paragraph's font, failed the OT1/T1 quote ligatures and kept its
  /// grave/acute quote pairs (59r). Perl tests the parent's font (Document.pm `closeText_internal`); the
  /// difference shows only where an encoding switch opens no element. The `usize` is the byte where the current run
  /// starts in the node: `apply_text_ligatures` ligates from there, so a run's ligatures never reach an earlier run.
  text_run_font:                 Option<(Node, Font, usize)>,
  /// The text node `close_text_internal` last ligated and how many bytes of it: a return to that node (`set_node`
  /// back after a `\label`'s float, which closed it) ligates only what is inserted after, as an open run would.
  ligated_text:                  Option<(Node, usize)>,
  /// Source-map (`--source-map`) cache: the current `box_to_absorb`'s
  /// source range, captured as a plain `Copy` `Locator` at set time so
  /// stamping never re-borrows the box's `RefCell` mid-absorb (which
  /// panics for the mutably-borrowed `Alignment` path). Mirrors the
  /// `box_to_absorb` save stack; `None` when source-map is off.
  current_box_locator:           Option<Locator>,
  localized_box_locators:        Vec<Option<Locator>>,
  localized_fonts:               Vec<Rc<Font>>,
  /// Streaming mode only: the store holding processed spilled segments. Set
  /// by the streaming driver after pass 2; `serialize_into` then splices each
  /// segment's text where its `<_spilled_ ref="N"/>` placeholder sits. `None`
  /// on the eager path and on fragment documents.
  spill_store:                   Option<crate::sxml::SegmentStore>,
  /// Streaming only: RDFa prefixes USED inside spilled (freed) content,
  /// recorded at spill time — `set_rdfa_prefixes` scans the live DOM, and
  /// spilled usages would otherwise vanish from the root's `prefix=`.
  extra_rdfa_prefixes:           Vec<String>,
  /// Streaming: serialize spill placeholders LITERALLY (`<_spilled_ ref=…/>`)
  /// instead of splicing the segment text. True during pass 1 (a spilling
  /// ancestor must keep its children's placeholders — inlining them rebuilt
  /// multi-GB segments: an 841 MB and a 1.85 GB one on the 131 MB witness,
  /// and pass 2 died re-parsing them) and on pass-2 fragment docs (which
  /// re-emit the placeholders they contain). False only at final assembly,
  /// where the splice resolves placeholders RECURSIVELY.
  pub literal_placeholders:      bool,
  /// Streaming: called on each subtree as it spills, while it is still in the live DOM, so a document-wide fact that
  /// pass 2 needs before processing any segment can be gathered from content pass 1 no longer holds (the math
  /// parser's `d`-token evidence, `latexml_math_parser::read_differential_evidence`).
  pub spill_observer:            Option<fn(&Document, &Node)>,
  /// Serialize spill segments FLAT — no indentation, no decorative newlines.
  ///
  /// A spilled segment's text is an intermediate: pass 2 re-parses it,
  /// processes it, and re-serializes with `serialize_aux` at the recorded
  /// depth, and only THAT text reaches the output. The indentation pass 1 used
  /// to emit was therefore generated, written to disk, read back, materialized
  /// as libxml2 text nodes, deleted again by `strip_indentation_whitespace`,
  /// and finally regenerated — pure round-trip tax.
  ///
  /// Measured on the 131 MB witness: **51.2% of serialized bytes are leading
  /// whitespace + newlines** (189.4 MB of 381.5 MB sampled, 6,092,937 lines).
  /// Over ~2.45 GB of segment text that is ~1.2 GB generated and written, read
  /// back, and ~40M text nodes allocated in pass 2's parse — which
  /// `strip_indentation_whitespace` then `unlink_node`s, and unlink does not
  /// free, so they are orphaned for the fragment's lifetime.
  ///
  /// Set for pass 1 only. Fragment documents in pass 2 are separate `Document`s
  /// and default to `false`, so the OUTPUT keeps its formatting exactly.
  pub spill_flat:                bool,
  /// Streaming pass 2 only: the fragment's ancestor `xml:id`s at spill time
  /// (SegmentMeta::ancestors). A `label:`/`id:`-scoped rewrite whose scope
  /// resolves to one of these covers the WHOLE fragment.
  pub fragment_ancestor_ids:     rustc_hash::FxHashSet<String>,
  /// The element built for each event a `\label` can name, by the event's serial ([`adopt_step`](Self::adopt_step)).
  step_objects:                  step_objects::StepObjects,
  /// The anchors of labels made between paragraphs, each with the element it waits in
  /// ([`anchor_step`](Self::anchor_step)): no part of the tree until the next paragraph begins there or the element ends.
  waiting_anchors:               Vec<(Node, Node)>,
  /// The keys a `\label` has placed ([`release_earlier_label_holders`](Self::release_earlier_label_holders)).
  placed_labels:                 rustc_hash::FxHashSet<String>,
  /// Streaming pass 2 only: the recorded qname of the fragment's REAL parent
  /// (SegmentMeta::parent). `finalize_rec` substitutes it for the
  /// `ltx:_lxfragment` parse wrapper in schema decisions, so top-level
  /// fragment content is judged against the element it will splice back
  /// under (e.g. the empty-`ltx:text` collapse needs
  /// `can_contain(parent, grandchild)`).
  pub fragment_parent_qname:     Option<SymStr>,
  /// Streaming pass 1 only: suppress the ROOT element's `after_open` hook
  /// dispatch. Eager semantics guarantee every hook runs with digestion
  /// COMPLETE (build starts after digestion ends); interleaving would fire
  /// the root's hooks during fragment 1 instead — with harmful effects, not
  /// just missed data: the frontmatter hook (`base_utilities.rs`,
  /// `Tag!("ltx:document", after_open_late)`) would run `insert_frontmatter`
  /// against still-EMPTY frontmatter state and mark it done, discarding the
  /// document's abstract when the real content arrived. The streaming driver
  /// dispatches the root's hooks exactly once, after digestion finishes.
  defer_root_after_open:         bool,
  /// Size of `node_boxes` after the last sweep (lowered when a spill purges
  /// below it); the streaming sweep gate measures growth from it.
  pub last_swept_node_boxes_len: usize,
  /// The open run of field ink (`FieldRun`): what is being absorbed was digested from a frontmatter field's stored
  /// tokens (their out-of-band provenance, [`Token::prov`](crate::token::Token)).
  field_run:                     Option<FieldRun>,
  /// The serial of the last field-ink run opened (each run's two marks carry it).
  field_run_serial:              u32,
  /// The nesting of [`Document::absorb`] calls while field ink is being marked (a run closes at the level it opened).
  absorb_level:                  u32,
  /// How many field-ink whatsits are being absorbed around the current point: what they absorb is their ink.
  field_inherit:                 u32,
  /// Set once the frontmatter placement settled the field ink (latexml_engine `lift_marked_field_ink`): no more
  /// field marks after it.
  pub field_ink_settled:         bool,
  /// A TeX box's constructor is being absorbed and has opened no element yet ([`FIELD_BOX_PROPERTY`]): the next
  /// [`Document::open_element`] is its own and is marked; any absorb or text before it disarms the mark.
  field_box_pending:             bool,
  /// The size and leading of the paragraph of a drawing's label being absorbed ([`line_leading`]).
  line_leading:                  Option<LineLeading>,
  /// The construction-time position marks made in this document ([`Document::insert_mark`]), by qualified name, each
  /// once.
  marks_made:                    Vec<String>,
  /// The back matter floated out of a float or a heading ([`Document::float_backmatter_out_of_container`]): the
  /// node it was built in, and the insertion point to return to when it closes.
  floated_backmatter:            Vec<(Node, Node)>,
}
impl Default for Document {
  fn default() -> Self { Self::new() }
}

thread_local! {
  /// Number of subtree runs spilled to disk this conversion (streaming mode;
  /// telemetry + test probe). Thread-local like the engine itself.
  static SPILLED_SEGMENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many segment runs the current conversion has spilled (0 = eager).
pub fn spilled_segment_count() -> usize { SPILLED_SEGMENTS.get() }

thread_local! {
  /// Segments spliced back from inside another segment at final assembly (a test probe, reset with
  /// [`spilled_segment_count`]'s).
  static NESTED_SPLICES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many nested segments the current conversion's assembly spliced back.
pub fn nested_splice_count() -> usize { NESTED_SPLICES.get() }

/// Reset the spill probe (the streaming driver calls this at conversion
/// start; eager conversions never touch it).
pub fn reset_spilled_segment_count() {
  SPILLED_SEGMENTS.set(0);
  NESTED_SPLICES.set(0);
}

/// The bookkeeping attribute on an `ltx:abstract` whose body was still open at `\end{document}` (sect02.rs
/// `\lx@end@open@frontmatter`): it swallowed the main matter, so its theorems stay theorems (DG 2026-11-20; OD #1097).
pub const ABSTRACT_OPEN_AT_END: &str = "_open_at_end";

/// The bookkeeping attribute (dropped at the end, as every `_` attribute) on an object a raw counter step numbered:
/// the step's serial ([`Document::take_raw_refstep_number`], OXIDIZED_DESIGN_DIVERGENCES #813).
pub const RAW_REFSTEP_MARK: &str = "_raw_refstep";

/// Whether `node` stands inside an `ltx:Math` (a box in an `ltx:XMText`: `\text{\begin{tcolorbox}…}`): math is
/// rendered as one formula, so an id there names no object the HTML keeps and a label there would dangle
/// ([`Document::float_to_label_for`]; review probes rev78g3 tbx.tex, tbx3.tex; repro
/// `cross-references/math_box_label_climbs_to_the_display.tex`).
fn within_math(node: &Node) -> bool {
  let mut parent = node.get_parent();
  while let Some(current) = parent {
    if current.get_type() != Some(NodeType::ElementNode) {
      return false;
    }
    if get_node_qname(&current) == pin!("ltx:Math") {
      return true;
    }
    parent = current.get_parent();
  }
  false
}

/// The target of the processing instructions marking a run of a frontmatter field's ink (`FieldRun`):
/// construction-time scaffolding, never in the output (the engine's frontmatter placement removes them; the finalize
/// drops a stray one).
pub const FIELD_MARK_TARGET: &str = "ltx-field-mark";

thread_local! {
  /// Has this conversion stamped any token with a field provenance (latexml_engine `\lx@field@mark`)? Only a gate:
  /// while false, [`Document::absorb`] does no field-ink work at all. Cleared at every conversion's start
  /// ([`reset_field_provenance`]).
  static FIELD_PROV_STAMPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Note that a field's stored tokens now carry their provenance (`FIELD_PROV_STAMPED`).
pub fn note_field_prov_stamped() { FIELD_PROV_STAMPED.set(true); }
/// The `FIELD_PROV_STAMPED` gate as it stands (to put it back after a rehearsal the document never keeps,
/// [`FieldLedgerScope`](crate::token::FieldLedgerScope)).
pub fn field_prov_stamped() -> bool { FIELD_PROV_STAMPED.get() }
/// Put the `FIELD_PROV_STAMPED` gate back as [`field_prov_stamped`] read it.
pub fn restore_field_prov_stamped(stamped: bool) { FIELD_PROV_STAMPED.set(stamped); }
/// Clear the `FIELD_PROV_STAMPED` gate (conversion start).
pub fn reset_field_prov_stamped() { FIELD_PROV_STAMPED.set(false); }
/// Reset every piece of a conversion's field-provenance thread state (OXIDIZED_DESIGN #715): the stamped gate, the
/// field ledger and its settled flag, the pending cover. Run at the start of every conversion (the converter's
/// `reset_conversion_state`, at `initialize_report`), whatever the thread converted before: a persistent `cortex_worker` thread, a streaming restart
/// and the CLI's supplements convert on one thread without an engine reset, and a ledger settled by the previous
/// document recorded nothing for the next one, which then lifted no print at all (review r4 finding 1).
pub fn reset_field_provenance() {
  reset_field_prov_stamped();
  crate::token::reset_field_cover_pending();
}

/// The box property holding the field provenance of the token a box or whatsit was digested from (the stomach sets
/// it, `invoke_token`; [`Token::prov`](crate::token::Token)).
pub const FIELD_PROV_PROPERTY: &str = "fieldProv";
/// The box property holding the serial of the box's cover in the field ledger
/// ([`field_ledger_push`](crate::token::field_ledger_push): its own position, the arguments its invocation consumed, a
/// boxless font switch before it).
pub const FIELD_SERIAL_PROPERTY: &str = "fieldSerial";
/// A formula's first position in a field, under a rehearsal's notes only (the engine's `field_notes`): the opening shift's, its
/// box stamped by the closing one, whose invocation built it.
pub const FIELD_FORMULA_START_PROPERTY: &str = "fieldFormulaStart";

/// The whatsit property of a TeX box's constructor (OXIDIZED_DESIGN #715), set where it is digested while field ink
/// is recorded ([`field_box_whatsit`]): a constructor whose declared mode is `restricted_horizontal` outside math
/// (`\hbox`, `\mbox`, `\makebox`, `\raisebox`, `\fcolorbox`, `\scalebox`/`\resizebox`/`\rotatebox`/`\reflectbox`,
/// core `Constructor::digest_to_whatsit`), `\framebox`/`\fbox` (its text branch), an environment whose begin code
/// opens a box group (a minipage, `dialect::def_environment`). [`Document::absorb`] marks the first element its
/// constructor opens ([`FIELD_BOX_ATTRIBUTE`]), before it absorbs anything; one that opens none marks nothing.
pub const FIELD_BOX_PROPERTY: &str = "fieldBox";
/// The bookkeeping attribute (stripped at finalize, as every `_` attribute) of the element a TeX box's constructor
/// opened for its material ([`Document::mark_field_box`]).
pub const FIELD_BOX_ATTRIBUTE: &str = "_fieldbox";
/// The bookkeeping attribute of the capture of an aligning environment (`{center}`, `{flushleft}`, `{flushright}`)
/// whose lines the engine sets (OXIDIZED_DESIGN_DIVERGENCES #1200): the whitespace [`Document::open_text`] drops there
/// is kept on the piece before it ([`SPACE_AFTER_ATTRIBUTE`]).
pub const ALIGNED_LINES_ATTRIBUTE: &str = "_alignedlines";
/// The bookkeeping attribute of a line an aligning environment nested in another's lines aligned, which the outer one
/// leaves as it is: the inner alignment is in force at the line's `\par` (OXIDIZED_DESIGN_DIVERGENCES #1200).
pub const NESTED_LINE_ATTRIBUTE: &str = "_nestedline";
/// The whitespace that followed a piece of an aligning environment's line ([`ALIGNED_LINES_ATTRIBUTE`]), the space
/// between it and the next piece once they are one paragraph.
pub const SPACE_AFTER_ATTRIBUTE: &str = "_spaceafter";

/// The bookkeeping attribute of a piece of a line in a float: TeX can end no line between it and the next
/// (`line_breaks::Junction`), so `arrange_panels` ends no row there. Set only where the
/// digested list says so.
pub const JOINED_ATTRIBUTE: &str = "_joinednext";
/// The bookkeeping attribute of a piece of a line in a float the next is moved back over: how far, in scaled points.
pub const OVERLAID_ATTRIBUTE: &str = "_overlaidnext";
/// The bookkeeping attribute of the first piece of a line in a float that negative space before it moves back.
pub const OPENS_BACK_ATTRIBUTE: &str = "_opensback";
/// The bookkeeping attribute of what stands in a paragraph `\centering`, `\raggedright`, `\raggedleft` or their
/// environments set: its lines can be of any width (not a box's own, which is set in the paragraph around it).
pub const RAGGED_ATTRIBUTE: &str = "_raggedline";
/// The bookkeeping attribute of a piece of a line in a float: glue without limit is between it and the next (`1`), and
/// stays where a line ends there, after a box that prints nothing or an `\hspace*`'s rule ([`KEPT_FILL`]).
pub const FILL_ATTRIBUTE: &str = "_fillnext";
/// The value of [`FILL_ATTRIBUTE`] for glue a line that begins there keeps.
pub const KEPT_FILL: &str = "kept";
/// The value of [`FILL_ATTRIBUTE`] for an `\hspace*{…}` a line that begins there keeps, no fill.
pub const KEPT_SPACE: &str = "space";
/// The bookkeeping attribute of the `ltx:break` a separator between a float's panels is until its rows are set (the
/// engine's `note_panel_separator`): no content.
pub const PANEL_SEPARATOR_ATTRIBUTE: &str = "_panelsep";

/// The box property of a Warning that belongs to the box's print, not to its digestion ([`absorb_warning`]): raised
/// when [`Document::absorb`] takes the box (a [`Tbox`] or a whatsit) into the document, once per key. A box digested and
/// never absorbed — measured (`\settowidth`), saved and never used (`\sbox`), made by a rehearsal or a speculative
/// digestion, or under a [`DiagnosticsHold`](crate::util::logger::DiagnosticsHold) it discards — raises nothing and
/// leaves no key set, so the box the document prints still raises it. An undecodable math glyph's once-per-font
/// Warning (latexml_engine sect08.rs `undecodable_math_slot`, OXIDIZED_DESIGN_DIVERGENCES #27).
pub const ABSORB_WARNING_PROPERTY: &str = "absorbWarning";
// `pin!` takes a literal: [`raise_absorb_warning`]'s lookup spells the name, tied to the constant here.
const _: () = assert!(matches!(
  ABSORB_WARNING_PROPERTY.as_bytes(),
  b"absorbWarning"
));
/// The source position, recorded at digestion, at which a constructor's [`ABSORB_WARNING_PROPERTY`] Warning is raised:
/// the gullet's as the constructor's arguments are read (core `dialect::transfer_common_constructor_options`), the
/// position a [`Tbox`] carries as its locator. A whatsit's own locator is set only under `--source-map`.
pub const ABSORB_WARNING_LOCATOR_PROPERTY: &str = "absorbWarningLocator";
const _: () = assert!(matches!(
  ABSORB_WARNING_LOCATOR_PROPERTY.as_bytes(),
  b"absorbWarningLocator"
));

/// The [`ABSORB_WARNING_PROPERTY`] value of `Warning:<category>:<object> <message>`, raised once per `once_key`: the
/// first absorbed box carrying the key raises it, the key is then set (a global state value, as the text side's once
/// keys are), and every later one is silent.
pub fn absorb_warning(once_key: &str, category: &str, object: &str, message: &str) -> Stored {
  Stored::Strings(Rc::from([
    arena::pin(once_key),
    arena::pin(category),
    arena::pin(object),
    arena::pin(message),
  ]))
}

/// Raise the [`ABSORB_WARNING_PROPERTY`] Warning `object` carries, if its key is not yet set; the one place the key is
/// set. Looked up by its cached symbol and without a copy of the map: this runs for every box absorbed.
fn raise_absorb_warning(object: &Digested) {
  let Some((warning, recorded)) =
    object.with_properties(|props| match props.get_sym(pin!("absorbWarning")) {
      Some(Stored::Strings(warning)) => Some((
        Rc::clone(warning),
        match props.get_sym(pin!("absorbWarningLocator")) {
          Some(Stored::Locator(locator)) => Some(**locator),
          _ => None,
        },
      )),
      _ => None,
    })
  else {
    return;
  };
  let [key, category, name, message] = *warning else {
    return;
  };
  if state::lookup_bool_sym(key) {
    return;
  }
  state::assign_value(&arena::to_string(key), true, Some(state::Scope::Global));
  // At the box's source position, where it was digested: a constructor's recorded one
  // ([`ABSORB_WARNING_LOCATOR_PROPERTY`]), else the box's locator (a Tbox's). The gullet's, at build time, is the
  // document's end.
  let location = recorded
    .or_else(|| object.get_locator())
    .map_or_else(crate::gullet::get_location, |locator| s!("at {locator}"));
  emit_warn(
    &arena::to_string(category),
    &arena::to_string(name),
    &s!(
      "{}\n\t{location}\n\tIn {}:{}:{}\n",
      arena::to_string(message),
      file!(),
      line!(),
      column!()
    ),
  );
}

/// Can a box digested now still matter to a frontmatter field's print (the field ledger not settled)? The gate of
/// every digest-time field-box mark, checked before anything else is looked up. It does not wait for a field to be
/// stamped: a header box may be digested before the document declares its `\title` (fms1 round-6 review finding 1);
/// [`Document::mark_field_box`] applies the stamp at absorb time.
#[inline]
pub fn field_box_marks_live() -> bool { crate::token::field_ledger_live() }

/// Mark `whatsit` as a TeX box's constructor ([`FIELD_BOX_PROPERTY`]), while a field's print can still be lifted.
pub fn field_box_whatsit(whatsit: &mut crate::whatsit::Whatsit) {
  if field_box_marks_live() {
    whatsit.set_property(FIELD_BOX_PROPERTY, true);
  }
}

/// The box property of an alignment's whatsit holding the field-ledger serials of the row-end markers its body
/// consumed (a field value's `\\`, [`field_ink_taken_serials`]): taken when the document absorbs the whatsit.
pub const FIELD_TAKEN_PROPERTY: &str = "fieldTaken";

/// The field-ledger serials of the boxes in `digested` (an alignment's row-end marker, a value's `\\`, latexml_engine
/// `digest_alignment_body`), pushed onto `serials`: the structure the print is set in consumes them, never absorbed.
/// The alignment keeps them on its whatsit ([`FIELD_TAKEN_PROPERTY`]), and they are noted taken
/// ([`field_ledger_take`](crate::token::field_ledger_take)) only when [`Document::absorb`] absorbs that whatsit, so
/// the run of ink the row ends may cover them and no other run does; an alignment never shown (in an unused
/// `\setbox`, `\sbox`, `{lrbox}`) takes nothing (OXIDIZED_DESIGN #715; review r4 finding 2, probes s25, s27, s28).
pub fn field_ink_taken_serials(digested: &Digested, serials: &mut Vec<u32>) {
  if !FIELD_PROV_STAMPED.get() || !crate::token::field_ledger_live() {
    return;
  }
  for item in digested.unlist() {
    if matches!(item.data(), DigestedData::List(_)) {
      field_ink_taken_serials(&item, serials);
    } else if let Some(serial) =
      item.with_properties(|props| match props.get_sym(pin!("fieldSerial")) {
        Some(Stored::Int(serial)) => u32::try_from(*serial).ok(),
        _ => None,
      })
    {
      serials.push(serial);
    }
  }
}

/// A run of one frontmatter field's ink being absorbed: boxes digested from that field's stored tokens, one after the
/// other at one absorb level, in the order of the value (a box whose cover ends at or before the start of a box the run
/// holds reads the value again and begins a new print: `\StrLeft{\@title}{3}\@title` is two runs). It opens with `<?ltx-field-mark begin <field> <id>?>`
/// where its first box goes and closes with `<?ltx-field-mark end <field> <id> <serials>?>` after its last (`<serials>`:
/// the field-ledger serials of the boxes it absorbed, `first:last` intervals joined by `,`,
/// [`field_ledger_cover`](crate::token::field_ledger_cover), so the engine can tell a whole print from a fragment by
/// every position of the value its own boxes consumed, its structure's tokens too). The two marks of a run carry its
/// id: they pair by construction, never with another print's (OXIDIZED_DESIGN #715).
#[derive(Debug, Clone)]
struct FieldRun {
  field:     u16,
  id:        u32,
  level:     u32,
  /// the serials of the boxes absorbed, as inclusive intervals in absorption order
  serials:   Vec<(u32, u32)>,
  /// the highest position a box of the run starts at
  max_start: u16,
}

impl FieldRun {
  /// Note that the run absorbed the box recorded with `serial` (a box used twice is in each run that absorbs it).
  fn take(&mut self, serial: u32) {
    match self.serials.last_mut() {
      Some((first, last)) if *first <= serial && serial <= *last + 1 => *last = (*last).max(serial),
      _ => self.serials.push((serial, serial)),
    }
  }
}

/// Element names whose closed instances may be spilled from ROOT level.
/// Leading non-sectional root children (title, creators, abstract, resources)
/// must stay live: the frontmatter fallback and `maybe_promote_leading_title`
/// operate on them at end-of-build (`base_utilities.rs`).
/// Root-level children the frontmatter machinery keeps MUTATING after they
/// close — the schema's `SectionalFrontMatter.class`/`FrontMatter.class`
/// (LaTeXML-structure.rnc:666-672) plus the resource/RDF/capture nodes: a later
/// `\maketitle` or `\lx@frontmatter@fallback` re-inserts, merges and retypes
/// them (`insert_frontmatter`, the `_Capture_` wrapper, contact→note). Their
/// content is never spilled, even the parts holding no prose (a `personname`
/// spilled from under a resident `creator` left `\thanks` marks absorbing into
/// a placeholder: sweep witnesses tests/cluster_regressions/frontmatter_spconf_name,
/// tests/structure/amsarticle). Body wrappers (`ltx:para`, `ltx:quote`,
/// `ltx:figure`, …) are closed for good and take `spill_prose_free_children`.
const ROOT_FRONTMATTER: &[&str] = &[
  "title",
  "toctitle",
  "subtitle",
  "tags",
  "creator",
  "date",
  "abstract",
  "keywords",
  "classification",
  "pubnote",
  "acknowledgements",
  "resource",
  "rdf",
  "_Capture_",
];

const ROOT_SPILLABLE: &[&str] = &[
  "section",
  "chapter",
  "part",
  "appendix",
  "subsection",
  "subsubsection",
  "paragraph",
  "subparagraph",
  "index",
  "glossary",
  "acknowledgements",
  "pagination",
];

/// The placeholder element left in the live DOM where a spilled run sat.
/// Never serialized: `serialize_into` splices the processed segment instead.
pub(crate) const SPILL_PLACEHOLDER: &str = "_spilled_";

/// The placeholder attribute of a spilled run that prints nothing ([`prints_nothing`]).
const SPILLED_INKLESS: &str = "inkless";

/// Is `node` the placeholder of a spilled run that prints nothing (`prints_nothing`)? Content-free to the frontmatter's
/// cover reading as the run is (titlepage_layout.rs `node_is_content_free`), so a late abstract follows a cover holding
/// article's `\newpage\null` (`\@maketitle`) at a small fragment budget as in the eager build
/// (OXIDIZED_DESIGN_DIVERGENCES #903, #1149).
pub fn is_spilled_inkless(node: &Node) -> bool {
  node.get_name() == SPILL_PLACEHOLDER && node.has_attribute(SPILLED_INKLESS)
}

/// Does `node` print nothing: a page break, a glossary definition, or a subtree of paragraphs, lines, breaks and
/// `ltx:text` that can paint nothing (none of `framed`, `framecolor`, `backgroundcolor`, `class`, `cssstyle`), holding no
/// text but whitespace? The frontmatter's reading of a content-free node (titlepage_layout.rs `node_is_content_free`,
/// `subtree_elements_all_invisible`), for a run spilled out of its reach. (The attribute list is `text_is_ink_free`'s,
/// titlepage_layout.rs: change both together.)
fn prints_nothing(node: &Node) -> bool {
  match node.get_type() {
    Some(NodeType::TextNode) => node.get_content().trim().is_empty(),
    Some(NodeType::ElementNode) => {
      let q = get_node_qname(node);
      if q == pin!("ltx:pagination") || q == pin!("ltx:glossarydefinition") {
        return true;
      }
      let ink_free_text = q == pin!("ltx:text")
        && ![
          "framed",
          "framecolor",
          "backgroundcolor",
          "class",
          "cssstyle",
        ]
        .iter()
        .any(|attr| node.has_attribute(attr));
      (ink_free_text || q == pin!("ltx:para") || q == pin!("ltx:p") || q == pin!("ltx:break"))
        && node.get_child_nodes().iter().all(prints_nothing)
    },
    _ => true,
  }
}

impl Object for Document {
  fn get_locator(&self) -> Option<Locator> {
    self
      .get_node_box(&self.node)
      .and_then(|tbox| tbox.get_locator())
  }
}

/// Attachment policy for `Document::add_comment`. Kept module-local.
enum Placement_ {
  AppendChild,
  PrevSibling,
}

/// Whether `node`'s subtree (itself included) holds a paragraph with visible
/// text outside any picture: `descendant-or-self::ltx:p[not(ancestor::ltx:picture)]
/// [.//text()[normalize-space()][not(ancestor::ltx:picture)]]`, walked with an
/// early exit instead of collecting every match. The streaming spill asks it for
/// every resident root child on every yield (roadmap stream C, 2026-09-25).
fn subtree_holds_prose(node: &Node) -> bool {
  fn is_ltx(node: &Node, local: &str) -> bool {
    node.get_type() == Some(NodeType::ElementNode) && xml::is_ltx_element(node, local)
  }
  fn text_outside_pictures(node: &Node) -> bool {
    let mut child = node.get_first_child();
    while let Some(c) = child {
      let holds = match c.get_type() {
        // `normalize-space()` strips XML whitespace only (#x20 #x9 #xD #xA),
        // so a no-break space is visible text.
        Some(NodeType::TextNode | NodeType::CDataSectionNode) => c
          .get_content()
          .contains(|ch: char| !matches!(ch, ' ' | '\t' | '\r' | '\n')),
        Some(NodeType::ElementNode) => !is_ltx(&c, "picture") && text_outside_pictures(&c),
        _ => false,
      };
      if holds {
        return true;
      }
      child = c.get_next_sibling();
    }
    false
  }
  fn walk(node: &Node) -> bool {
    if node.get_type() != Some(NodeType::ElementNode) || is_ltx(node, "picture") {
      return false;
    }
    if is_ltx(node, "p") && text_outside_pictures(node) {
      return true;
    }
    let mut child = node.get_first_child();
    while let Some(c) = child {
      if walk(&c) {
        return true;
      }
      child = c.get_next_sibling();
    }
    false
  }
  let mut up = node.get_parent();
  while let Some(a) = up {
    if is_ltx(&a, "picture") {
      return false;
    }
    up = a.get_parent();
  }
  walk(node)
}

impl Document {
  pub fn new() -> Self {
    crate::ensure_libxml_init(); // Thread-safe libxml2 initialization
    // Node-mutation aliasing is enforced by libxml's `Node::node_ptr_mut`
    // (`RefCell::try_borrow_mut`, libxml >= 0.3.14): it rejects only an *active*
    // re-entrant borrow, not a high `Rc::strong_count` from benign clones. The
    // former `set_node_rc_guard(8192)` band-aid — which raised a clone-count
    // threshold to stop spurious "shared Node" errors on deeply-shared docs
    // (e.g. arxiv 0805.2376 dcpic) — is no longer needed. See WISDOM.md #46.
    let doc_scaffold = XmlDoc::new().unwrap();
    let root = match doc_scaffold.get_root_element() {
      Some(root) => root,
      None => doc_scaffold.as_node(), // when empty, set the document node as a node.
    };
    Self::from_parts(doc_scaffold, root, HashMap::default())
  }

  /// Build a `Document` around an existing `XmlDoc`, insertion point, and font
  /// map without allocating a throwaway `XmlDoc` (Audit F4).
  fn from_parts(document: XmlDoc, node: Node, node_fonts: HashMap<u64, Font>) -> Self {
    Document {
      document,
      node,
      node_boxes: HashMap::default(),
      node_box_tallies: Default::default(),
      notes: notes::NoteIndex::default(),
      node_fonts,
      idstore: HashMap::default(),
      idref_index: None,
      spilled_ids: rustc_hash::FxHashSet::default(),
      spill_anchors: rustc_hash::FxHashSet::default(),
      spilled_anchor_counters: rustc_hash::FxHashMap::default(),
      fragment_anchor_id: None,
      svg_ids: rustc_hash::FxHashSet::default(),
      svg_id_suffixes: rustc_hash::FxHashMap::default(),
      spilled_ns_prefixes: rustc_hash::FxHashSet::default(),
      rewrite_labels: HashMap::default(),
      rewrite_labels_shared: None,
      pending: Vec::new(),
      localized_constructed_nodes: Vec::new(),
      constructed_nodes: Vec::new(),
      reusable_node_buffers: Vec::new(),
      box_to_absorb: None,
      verbatim_space_pending: false,
      text_run_font: None,
      ligated_text: None,
      current_box_locator: None,
      localized_box_locators: Vec::new(),
      context: None,
      localized_boxes: Vec::new(),
      box_unended: false,
      localized_fonts: Vec::new(),
      spill_store: None,
      extra_rdfa_prefixes: Vec::new(),
      literal_placeholders: false,
      spill_observer: None,
      spill_flat: false,
      fragment_ancestor_ids: rustc_hash::FxHashSet::default(),
      step_objects: HashMap::default(),
      waiting_anchors: Vec::new(),
      placed_labels: rustc_hash::FxHashSet::default(),
      fragment_parent_qname: None,
      defer_root_after_open: false,
      last_swept_node_boxes_len: 0,
      field_run: None,
      field_run_serial: 0,
      absorb_level: 0,
      field_inherit: 0,
      field_ink_settled: false,
      field_box_pending: false,
      line_leading: None,
      marks_made: Vec::new(),
      floated_backmatter: Vec::new(),
    }
  }

  /// Wrap an existing XML document (a streamed fragment from
  /// [`crate::sxml::FragmentReader`]) as a `Document`, so the pass-2 phases —
  /// rewrites, math parsing, per-fragment finalize — run on it with the same
  /// machinery the eager path uses. The insertion point starts at the root;
  /// the idstore is rebuilt from the fragment's own `xml:id`s; `node_fonts`
  /// is seeded by the caller (the hash→Font table is conversion-global and
  /// pointer-free, so sharing its contents is safe).
  pub fn from_xml_document(doc: XmlDoc, node_fonts: HashMap<u64, Font>) -> Result<Self> {
    crate::ensure_libxml_init();
    let node = match doc.get_root_element() {
      Some(root) => root,
      None => doc.as_node(),
    };
    let mut document = Self::from_parts(doc, node, node_fonts);
    if let Some(root) = document.document.get_root_element() {
      document.record_node_ids(&root)?;
    }
    Ok(document)
  }

  /// Get the element at (or containing) the current insertion point.
  pub fn get_element(&self) -> Option<Node> {
    let mut node = &self.node;
    let parent = node.get_parent();
    if node.get_type() == Some(NodeType::TextNode) {
      node = parent.as_ref().unwrap();
    }
    let final_type = node.get_type();
    if final_type.is_none() || final_type == Some(NodeType::DocumentNode) {
      None
    } else {
      Some(node.clone())
    }
  }

  /// Find the nodes according to the given `xpath` expression,
  /// the xpath is relative to $node (if given), otherwise to the document node.
  pub fn findnodes(&mut self, xpath: &str, node_opt: Option<&Node>) -> Vec<Node> {
    let node = match node_opt {
      Some(node) => Cow::Borrowed(node),
      None => match self.document.get_root_element() {
        Some(root) => Cow::Owned(root),
        None => return Vec::new(),
      },
    };
    self.get_xpath();
    let context = self.context.as_mut().expect("get_xpath made it");
    match context.walk(&self.document, xpath, Some(&node)) {
      Some(found) => found,
      None => context.findnodes(xpath, Some(&node)),
    }
  }

  /// Get an XPath context that knows about our namespace mappings.
  pub fn get_xpath(&mut self) -> &mut XPath {
    if let Some(ref mut ctxt) = self.context {
      ctxt
    } else {
      let mut context = XPath::new(&self.document, HashMap::default());
      model::with_code_namespaces(|code_ns| {
        for (prefix, ns) in code_ns {
          // TODO: Is this too slow? We may need to store an active context in the state as an
          // alternative
          arena::with2(*prefix, *ns, |p_str, ns_str| {
            context
              .register_namespace(p_str, ns_str)
              .expect("register_namespace has no reason to fail during get_xpath?");
          });
        }
      });
      self.context = Some(context);
      self.context.as_mut().unwrap()
    }
  }

  /// The document's elements that `keep` accepts, in document order: `//*[pred]` as a walk, which cannot fail on a large
  /// document as libxml2's node set does ([`xml::descendant_or_self_elements`], #802).
  pub fn find_elements(&self, keep: impl FnMut(&Node) -> bool) -> Vec<Node> {
    match self.document.get_root_element() {
      Some(root) => xml::descendant_or_self_elements(&root, keep),
      None => Vec::new(),
    }
  }

  /// Like findnodes, but only returns the first matched node
  pub fn findnode(&mut self, xpath: &str, node: Option<&Node>) -> Option<Node> {
    self.get_xpath();
    let context = self.context.as_mut().expect("get_xpath made it");
    if let Some(node) = node
      && let Some(first) = context.walk_first(&self.document, xpath, Some(node))
    {
      return first;
    }
    let mut nodes = context.findnodes(xpath, node);
    if nodes.is_empty() {
      None
    } else {
      Some(nodes.remove(0))
    }
  }

  /// Like findnodes, but expects an xpath that evaluates to a literal value (e.g. for attributes)
  pub fn findvalues(&mut self, xpath: &str, node_opt: Option<&Node>) -> Vec<String> {
    match node_opt {
      Some(node) => self.get_xpath().findvalues(xpath, Some(node)),
      None => match self.document.get_root_element() {
        Some(root) => self.get_xpath().findvalues(xpath, Some(&root)),
        _ => Vec::new(),
      },
    }
  }

  /// The current insertion point: the node that absorbed content is appended
  /// to, and the one [`open_element`](Self::open_element) opens beneath.
  /// Perl's `$document->getNode`.
  pub fn get_node(&self) -> &Node { &self.node }
  pub fn get_node_mut(&mut self) -> &mut Node { &mut self.node }

  pub fn get_document(&self) -> &XmlDoc { &self.document }
  pub fn get_document_mut(&mut self) -> &mut XmlDoc { &mut self.document }

  // **********************************************************************
  // This should be called before returning the final XML::LibXML::Document to the
  // outside world.  It resolves the fonts for each node relative to it's
  // ancestors. It removes the `helper' attributes that store fonts, source
  // box, etc.
  pub fn finalize(&mut self) -> Result<()> {
    // Belt-and-suspenders idstore rebuild before prune_xmduals.
    // Originally guarded a SIGSEGV on arxiv 1605.08055 where
    // `mark_xmnode_visibility` dereferenced dangling lookup_id
    // entries while recursing through XMRef nodes. Cycle 72 audited
    // the 5 hazard call sites the earlier comment listed (math-parser
    // `replace_tree` at parser.rs:456/690, `unbind_node` loops at
    // parser.rs:639/856 and rewrite.rs:522); all 5 now have proper
    // unrecord_node_ids / remove_node-cascade coverage. The rebuild
    // call is retained as a safety net pending empirical
    // 10k-sandbox verification on 1605.08055 — see SYNC_STATUS.md
    // D3b [~] entry. A fresh DOM walk drops any surviving dangling
    // entries; duplicates in DOM get modify_id via record_node_ids.
    self.rebuild_idstore_from_dom()?;
    // Sweep dangling XMRefs that were specifically created by
    // amsmath::rearrange_ams_split (tagged with `_split_ref="1"`).
    // The math parser later absorbs some XMArray cells (inserted
    // MULOPs, etc.) and the parallel XMWrap refs end up pointing
    // at vanished targets, cascading through Warning:expected:node
    // (here) and Error:expected:id (post-process) for ~1500 wp3
    // canvas papers. Restricting the sweep to `_split_ref` avoids
    // breaking declare_test's renamed-id case (XMRefs pointing to
    // `S1.Ex1.m1.1`-style ids that resolve through Perl-faithful
    // idstore staleness; those don't carry the marker).
    self.prune_dangling_split_xmrefs()?;
    self.prune_xmduals()?;
    if let Some(mut root) = self.document.get_root_element() {
      self.set_local_font(Rc::new(Font::text_default()));
      self.finalize_rec(&mut root)?;
      self.set_rdfa_prefixes();
      self.apply_document_namespace_declarations(&mut root);
      self.expire_local_font();
    }
    Ok(())
  }

  /// [`finalize`](Self::finalize) restricted to one subtree: resolve fonts
  /// against ancestors and strip the `_font`/`_autoopened`/… bookkeeping
  /// attributes, without the document-level passes (idstore rebuild, XMDual
  /// pruning, RDFa/namespace declarations) that only make sense for a complete
  /// document.
  ///
  /// Used by `latexml_post::make_bibliography` to render a `.bib` field value
  /// into an XML fragment through the real engine: it absorbs into a scratch
  /// `ltx:text` wrapper and serializes that wrapper's children.
  ///
  /// Whole-document [`finalize`](Self::finalize) cannot serve that caller —
  /// **not** because it errors (it returns `Ok`), but because running
  /// `finalize_rec` from the ROOT legitimately UNWRAPS a redundant font-only
  /// `ltx:text`: measured on such a scratch document, the content survives at
  /// the root while the caller's wrapper handle is left detached and childless
  /// (`wrapper_children 1 -> 0`, `parent = None`), so it serializes to nothing.
  /// Starting the recursion AT the wrapper keeps it addressable.
  pub fn finalize_subtree(&mut self, node: &mut Node) -> Result<()> {
    self.finalize_subtree_in(node, Font::text_default())
  }

  /// [`finalize_subtree`](Self::finalize_subtree) under `context`, the font declared around the subtree (a streamed
  /// segment's [`SegmentMeta::font`](crate::sxml::SegmentMeta)).
  pub fn finalize_subtree_in(&mut self, node: &mut Node, context: Font) -> Result<()> {
    self.set_local_font(Rc::new(context));
    let result = self.finalize_rec(node);
    self.expire_local_font();
    result
  }

  /// Apply registered document namespace declarations to the root element.
  /// Perl's RegisterDocumentNamespace stores prefix→URI mappings in the model.
  /// These must appear as xmlns:prefix="URI" on the root element during serialization.
  /// Only emit namespaces that are actually used in the document (Perl behavior).
  fn apply_document_namespace_declarations(&self, root: &mut Node) {
    let prefixes = model::get_document_namespace_prefixes();
    // Collect which prefixes are actually used in the document
    let nsnodes = root.get_namespace_declarations();
    let existing_prefixes: Vec<String> = nsnodes.iter().map(|ns| ns.get_prefix()).collect();
    // Skip internal/default namespaces, namespaces containing "DEFAULT#" (internal model
    // entries), and prefixes already declared on root.
    let wanted = |prefix: &str, ns_uri: &str| {
      !(prefix.is_empty() || prefix == "ltx" || prefix == "xml")
        && !ns_uri.contains("DEFAULT#")
        && !existing_prefixes.iter().any(|p| p == prefix)
    };
    // Whether a descendant uses the prefix — on the resident DOM, or inside a subtree that
    // streaming pass 1 spilled to disk before this pass ran (`spilled_ns_prefixes`). One walk
    // answers for every prefix the spill does not.
    let to_find: Vec<&str> = prefixes
      .iter()
      .filter(|(prefix, ns_uri)| {
        wanted(prefix, ns_uri) && !self.spilled_ns_prefixes.contains(prefix)
      })
      .map(|(prefix, _)| prefix.as_str())
      .collect();
    let in_use = namespace_prefixes_in_use(root, &to_find);
    for (prefix, ns_uri) in &prefixes {
      if !wanted(prefix, ns_uri) {
        continue;
      }
      if self.spilled_ns_prefixes.contains(prefix) || in_use.contains(prefix.as_str()) {
        let attr_name = format!("xmlns:{prefix}");
        root.set_attribute(&attr_name, ns_uri).ok();
      }
    }
  }

  /// Remove xml:ids from XMTok elements that aren't referenced by any idref.
  /// The Rust math parser generates xml:ids on XMTok nodes for internal XMRef linkage
  /// during parsing. After finalization (which includes prune_xmduals), some ids
  /// are no longer referenced. Perl's parser doesn't generate these ids.
  pub fn cleanup_unreferenced_xmtok_ids(&mut self) {
    use rustc_hash::FxHashSet as HashSet;
    let mut referenced_ids: HashSet<String> = HashSet::default();
    let xml_ns = "http://www.w3.org/XML/1998/namespace";
    // One walk for `descendant-or-self::*[@idref]` and `descendant-or-self::ltx:XMTok[@xml:id]` (#802).
    let toks = self.find_elements(|node| {
      if let Some(idref) = node.get_attribute_no_ns("idref") {
        referenced_ids.insert(idref);
      }
      xml::is_ltx_element(node, "XMTok") && node.get_attribute_ns("id", xml_ns).is_some()
    });
    for mut tok in toks {
      if let Some(id) = tok.get_attribute_ns("id", xml_ns)
        && !referenced_ids.contains(&id)
      {
        self.unrecord_id(&id);
        // Remove both the prefixed attribute and the ns attribute
        let _ = tok.remove_attribute("xml:id");
        let _ = tok.remove_attribute_ns("id", xml_ns);
      }
    }
  }

  /// Iterative implementation of finalize_rec to avoid stack overflow.
  /// Uses an explicit heap-allocated work stack instead of call-stack recursion.
  /// Resolves fonts for each node relative to its ancestors, and removes
  /// helper attributes (_font, _standalone_font, etc).
  fn finalize_rec(&mut self, node: &mut Node) -> Result<()> {
    // Work items for the iterative traversal.
    // Enter: process font declarations and children (text children handled inline,
    //        element children deferred to the stack).
    // PostElement: after finalizing an element child, check for font wrapper collapse.
    // PostWork: after all children processed, remove bookkeeping attrs and expire font.
    #[allow(clippy::enum_variant_names)]
    enum Work {
      Enter(Node),
      PostElement {
        child:         Node,
        parent_qname:  SymStr,
        was_forcefont: bool,
      },
      PostWork {
        node: Node,
      },
    }

    let mut stack: Vec<Work> = Vec::new();
    // Track nodes that have no visible attributes after bookkeeping removal.
    // Used in PostElement to decide collapse without calling get_attributes()
    // (which can crash on corrupted libxml2 attribute lists after replace_node).
    let mut empty_attr_nodes: HashSet<usize> = HashSet::default();
    // Defer collapse operations to avoid libxml2 memory corruption.
    // Collapsing nodes during tree traversal corrupts attribute linked lists
    // of ancestor nodes. By collecting collapses and running them after
    // the entire traversal completes, we avoid accessing corrupted state.
    let mut deferred_collapses: Vec<(Node, SymStr)> = Vec::new();
    // The text font declared around each open `ltx:Math`, innermost last: an `XMText` in it is text, set in that font
    // (see the reset at `ltx:Math` below).
    let mut math_outer_fonts: Vec<Rc<Font>> = Vec::new();
    stack.push(Work::Enter(node.clone()));

    while let Some(work) = stack.pop() {
      match work {
        Work::Enter(mut current) => {
          let raw_qname = get_node_qname(&current);
          // Streaming pass 2: judge the fragment's parse wrapper as the REAL
          // parent it splices back under, so schema decisions for top-level
          // fragment content match the eager walk (see the field docs).
          let qname = match self.fragment_parent_qname {
            Some(parent) if raw_qname == pin!("ltx:_lxfragment") => parent,
            _ => raw_qname,
          };
          let local_font = self.get_local_font().unwrap();
          // _standalone_font is typically for metadata that gets extracted out of context
          let mut declared_font = if current.has_attribute("_standalone_font") {
            Cow::Borrowed(&*FONT_TEXT_DEFAULT)
          } else {
            Cow::Borrowed(&*local_font)
          };
          // An `XMText` (`\text`, `\mbox` in a formula) is set in the text font around the formula (amstext's `\text`
          // takes `\f@family`, `\f@series`, `\f@shape`), so its content is written against that, as Perl writes it.
          if qname == pin!("ltx:XMText")
            && let Some(outer) = math_outer_fonts.last()
          {
            let mut text_context = declared_font.into_owned();
            text_context.family.clone_from(&outer.family);
            text_context.series.clone_from(&outer.series);
            text_context.shape.clone_from(&outer.shape);
            declared_font = Cow::Owned(text_context);
          }

          // TODO: _pre_comment / _comment insertion requires create_comment support in libxml
          // wrapper Perl: parent.insertBefore(XML::LibXML::Comment.new(comment), node)
          // Perl: parent.insertAfter(XML::LibXML::Comment.new(comment), node)

          // Use boxed HashMap to reduce work item size — Font is ~500 bytes per entry
          let mut pending_declaration: Box<HashMap<String, (String, Font)>> = Box::default();

          if self.has_node_font(&current) {
            let desired_font = self.get_node_font(&current);
            *pending_declaration = desired_font.relative_to(&declared_font);
            if (current.get_first_child().is_some() || current.has_attribute("_force_font"))
              && !pending_declaration.is_empty()
            {
              let mut keys_to_remove: Vec<SymStr> = Vec::new();
              let mut attrs_to_set: Vec<(SymStr, SymStr)> = Vec::new();
              for (key, (value, properties)) in pending_declaration.iter() {
                if model::can_have_attribute(qname, arena::pin(key)) {
                  let key_sym = arena::pin(key);
                  attrs_to_set.push((key_sym, arena::pin(value)));
                  // Merge to set the font currently in effect
                  declared_font = Cow::Owned(declared_font.merge_ref(properties));
                  keys_to_remove.push(key_sym);
                }
              }

              for (key, mut value) in attrs_to_set {
                if key == pin!("class") {
                  // Merge and sort class values alphabetically, matching Perl's behavior
                  if let Some(ovalue) = current.get_attribute("class") {
                    let new_s = arena::with(value, |s| s.to_string());
                    let mut classes: Vec<&str> = new_s
                      .split_whitespace()
                      .chain(ovalue.split_whitespace())
                      .collect();
                    classes.sort_unstable();
                    classes.dedup();
                    value = arena::pin(classes.join(" "));
                  }
                }
                // Resolve to owned Strings before calling set_attribute,
                // to avoid holding an arena borrow while set_attribute may need arena::pin
                // for schema-based attribute filtering (canHaveAttribute check).
                let key_s = arena::with(key, |s| s.to_string());
                let value_s = arena::with(value, |s| s.to_string());
                self.set_attribute(&mut current, &key_s, &value_s)?;
              }
              for key in keys_to_remove {
                arena::with(key, |key_str| pending_declaration.remove(key_str));
              }
            }
          }
          // Optionally add ids to all nodes (AFTER all parsing, rearrangement, etc)
          // (gate on the RAW name: a fragment wrapper standing in for its
          // real parent must not mint an id — it is never serialized).
          if raw_qname != pin!("ltx:document")
            && raw_qname != pin!("ltx:_lxfragment")
            && state::lookup_bool("GENERATE_IDS")
            && !current.has_attribute("xml:id")
            && !current.has_attribute("id") // SVG elements with plain id don't need xml:id
            && arena::with(qname, |qname_str| can_have_attribute(qname_str, "xml:id"))
          {
            self.generate_id(&mut current, "")?;
          }
          // A measured foreignObject declares its font size: its style's `font-size` anchor (tex_box.rs), carried in
          // `_font_anchor`, so its content's `fontsize` is relative to that, not to the size declared around the
          // picture — a `\footnotesize` figure's node text was shrunk twice (KNOWN_PERL_ERRORS #439; witness
          // tests/tikz/consort-flowchart).
          if let Some(anchor) = current.get_attribute("_font_anchor") {
            let size = anchor.parse::<f64>().unwrap_or(10.0);
            declared_font = Cow::Owned(declared_font.merge_ref(&Font {
              size: Some(size),
              ..Font::default()
            }));
            pending_declaration.remove("fontsize");
          }
          // A formula's fonts are the math fonts (fontmath.ltx's math versions), never the text family, series or
          // shape around it: `$y$` in `\emph` of a sans document is CMMI10, `\mathsf{G}` in `\textit` CMSS10. So its
          // tokens are written relative to the text default's family, series and shape (size and colour do reach
          // math), not to the enclosing text element as Perl's finalize_rec does (Document.pm:385-410) — against
          // a `sansserif italic` `\emph` the italic `y` was written `font="serif"`, which MathML reads whole
          // (MathML.pm:677) as upright: 2608.14133 (1,890 letters), 2608.31026, 2605.03549, 2604.00146,
          // 2607.19982, 2606.05381, 2604.16675; `\textsf{\emph{$y$}}` in Perl too (KNOWN_PERL_ERRORS #1002). The
          // MathML side reads the context font from inside the formula only (`math_context_font`). An `XMText` in it
          // returns to the text font (above). OXIDIZED_DESIGN_DIVERGENCES #780; guards
          // `perfect_kernel_batch77u::math_fonts_*`.
          if qname == pin!("ltx:Math") {
            math_outer_fonts.push(Rc::new(declared_font.clone().into_owned()));
            let mut math_context = declared_font.into_owned();
            math_context.family.clone_from(&FONT_TEXT_DEFAULT.family);
            math_context.series.clone_from(&FONT_TEXT_DEFAULT.series);
            math_context.shape.clone_from(&FONT_TEXT_DEFAULT.shape);
            declared_font = Cow::Owned(math_context);
          }
          self.set_local_font(Rc::new(declared_font.into_owned()));

          // Process children using the snapshot from get_child_nodes().
          // Element children are deferred to the stack; text children are handled inline.
          // PostWork is pushed first (runs after all children), then children in reverse.
          //
          // No attribute snapshot is taken here: PostWork deliberately
          // re-derives the bookkeeping set at its own time (see the comment
          // there — descendant `generate_id` calls write `_ID_counter_*` onto
          // this node AFTER Enter). Capturing it here cost a full
          // `get_attributes()` HashMap plus a String per attribute on every
          // node — ~10M nodes on the streaming witness — and the result was
          // never read.
          stack.push(Work::PostWork { node: current.clone() });

          // Leftover `*_Capture_` wrappers/markers (`ltx:_Capture_`, the frontmatter
          // position marker `ltx:_Frontmatter_Capture_`) are construction-time
          // scaffolding that a document ending abnormally (a Fatal, `\end{document}`
          // swallowed by an unbalanced conditional, a streaming spill) can strand in
          // the tree; the schema admits them nowhere ("not allowed anywhere"). Unwrap
          // the ones with content, drop the empty ones, then snapshot the children.
          // ONE pass over the direct children only — no re-scan after an unwrap and
          // no `_CaptureBlock_`: under streaming a fragment is finalized MID-BUILD
          // (spill threshold 3 in `114_streaming_*`), when an `insert_frontmatter`
          // `_Capture_` wrapper or an `insert_block` box capture can be legitimately
          // live; chasing wrappers exposed by an unwrap re-ordered faketitlepage's
          // abstract above its titlepage. One `ends_with` per child on the common
          // no-scrap path (this is the streaming hot path — see the
          // `get_attributes` note above). `_lxfragment` is not one.
          // The engine's field marks (processing instructions, [`FIELD_MARK_TARGET`]) are scaffolding too.
          // (read-only: only a scrap is wrapped as a `Node`)
          let scraps: Vec<Node> = current
            .as_readonly()
            .get_child_nodes()
            .into_iter()
            .filter(|c| match c.get_type() {
              Some(NodeType::ElementNode) => c.with_name(|name| name.ends_with("_Capture_")),
              Some(NodeType::PiNode) => c.with_name(|name| name == FIELD_MARK_TARGET),
              _ => false,
            })
            .map(|c| current.node_from_readonly(c))
            .collect();
          for scrap in scraps {
            if scrap.get_type() == Some(NodeType::PiNode) {
              self.remove_node(scrap);
            } else if scrap.get_first_element_child().is_some()
              || !scrap.get_content().trim().is_empty()
            {
              self.unwrap_nodes(scrap)?;
            } else {
              self.remove_node(scrap);
            }
          }
          // (read-only; a child is wrapped as a `Node` where it becomes work)
          let children = current.as_readonly().get_child_nodes();
          // Collect work items forward, then push in reverse for left-to-right processing
          let mut child_work: Vec<Work> = Vec::new();
          for &ro_child in &children {
            let child_type = ro_child.get_type();
            if child_type == Some(NodeType::ElementNode) {
              let child = current.node_from_readonly(ro_child);
              let was_forcefont = child.has_attribute("_force_font");
              // Enter first, PostElement after (reversed when pushed to stack)
              child_work.push(Work::Enter(child.clone()));
              child_work.push(Work::PostElement {
                child: child.clone(),
                parent_qname: qname,
                was_forcefont,
              });
            } else if child_type == Some(NodeType::TextNode) {
              // Text node: wrap with font element if needed (handled inline)
              let mut text_keys_to_remove = Vec::new();
              for key in pending_declaration.keys() {
                if !can_have_attribute(FONT_ELEMENT_NAME, key) {
                  text_keys_to_remove.push(key.clone());
                }
              }
              for key in text_keys_to_remove {
                pending_declaration.remove(&key);
              }
              if can_contain(&current, FONT_ELEMENT_NAME)
                && !pending_declaration.is_empty()
                && let Some(mut text) = self.wrap_nodes(FONT_ELEMENT_NAME, vec![
                  current.node_from_readonly(ro_child),
                ])?
              {
                for (key, (value, _properties)) in pending_declaration.iter() {
                  self.set_attribute(&mut text, key, value)?;
                }
                // Text wrapper finalization is shallow (only text content), push to stack
                child_work.push(Work::Enter(text));
              }
            }
          }
          // Push in reverse so left-to-right processing order is maintained
          for work_item in child_work.into_iter().rev() {
            stack.push(work_item);
          }
        },
        Work::PostElement {
          child,
          parent_qname,
          was_forcefont,
        } => {
          // After finalizing a child element, check if it should be collapsed.
          // Use empty_attr_nodes set instead of child.get_attributes().is_empty()
          // to avoid traversing the attribute linked list, which can be corrupted
          // by prior replace_node operations in libxml2.
          // Defer the actual collapse to after the traversal completes, since
          // replace_node can corrupt ancestor attribute lists in libxml2.
          if (get_node_qname(&child) == pin!("ltx:text"))
            && !was_forcefont
            && empty_attr_nodes.contains(&child.to_hashable())
          {
            let grandchildren = child.get_child_nodes();
            if grandchildren
              .iter()
              .all(|gchild| can_contain_qsym(parent_qname, get_node_qname(gchild)))
            {
              deferred_collapses.push((child, parent_qname));
            }
          }
        },
        Work::PostWork { mut node } => {
          // Mirrors Perl `Document.pm:452`: at finalize time, ANY attribute
          // whose name starts with `_` is internal bookkeeping and gets
          // stripped. The set MUST be derived here, at PostWork time, and not
          // captured back at Enter, because descendant
          // `generate_id` calls can write `_ID_counter_<prefix>_` attributes
          // ONTO the current node (their nearest-id-bearing ancestor) during
          // child traversal — those late-added attrs were missing from the
          // Enter snapshot and would otherwise leak into the output XML,
          // causing duplicate xml:id collisions in the post-processing
          // libxml2 validator (1312.5864 cluster: 70× `S8.T5.m2241 already
          // defined`, where the Math element carried `_ID_counter__="1"`
          // populated post-Enter).
          //
          // EXCEPT the streaming pass-2 parse wrapper: it is never
          // serialized, and its `_ID_counter_*` attrs are how id numbering
          // carries ACROSS segments (read back after each segment — see
          // `streaming_pass2`).
          if get_node_qname(&node) != pin!("ltx:_lxfragment") {
            // Only a non-namespaced `_` attribute is bookkeeping (Perl matches the nodeName, so `xml:_a` stays).
            let mut has_visible = false;
            let mut bookkeeping_attrs: Vec<String> = Vec::new();
            node.as_readonly().for_each_property_ns(|name, href, _| {
              if href.is_none() && name.starts_with('_') {
                bookkeeping_attrs.push(name.to_owned());
              } else {
                has_visible = true;
              }
            });
            for name in &bookkeeping_attrs {
              let _ = node.remove_attribute_no_ns(name);
            }
            // If all attributes were bookkeeping, the node now has empty attrs.
            if !has_visible {
              empty_attr_nodes.insert(node.to_hashable());
            }
          }
          if get_node_qname(&node) == pin!("ltx:Math") {
            math_outer_fonts.pop();
          }
          self.expire_local_font();
        },
      }
    }
    // Execute deferred font wrapper collapses now that the entire tree has been
    // finalized. Process from deepest (last) to shallowest (first) to avoid
    // corrupting ancestor attribute lists during the replacement operations.
    // This deferred approach prevents libxml2 memory corruption that occurs
    // when replace_node runs during tree traversal.
    for (child, _parent_qname) in deferred_collapses.into_iter().rev() {
      let grandchildren = child.get_child_nodes();
      if grandchildren.is_empty() {
        // Empty font wrapper — just remove it
        self.remove_node(child);
      } else {
        Debug!(
          "will replace {} grandchildren nodes in finalize_rec (deferred)",
          grandchildren.len()
        );
        self.replace_node(child, grandchildren)?;
      }
    }
    Ok(())
  }

  /// Document construction at the Current Insertion Point.
  ///
  /// absorb the given $box into the DOM (called from constructors).
  /// This will return a list of whatever nodes were created.
  /// Note that this may include nodes that are children of other nodes in the list
  /// or nodes that are no longer in the document.
  /// Also, note that when a text nodes is appended to, the complete text node is in the list,
  /// not just the portion that was added.
  /// [Note that recording the nodes being constructed isn't all that costly,
  /// but filtering them for parent/child relations IS, particularly since it usually isn't needed]
  ///
  /// A box that is a TBox, or List, or Whatsit, is responsible for carrying out
  /// its own insertion, but it should ultimately call methods of Document
  /// that will record the nodes that were created.
  /// $box can also be a plain string (Digested::Postponed)
  /// which will be inserted according to whatever
  /// font, mode, etc, are in %props.
  pub fn absorb(&mut self, object: &Digested, props_opt: Option<SymHashMap<Stored>>) -> Result<()> {
    // a box's constructor absorbing material before it opened an element of its own: none is its own
    self.field_box_pending = false;
    // (every box in a box comes through here: PiCTeX's put into each other end 1401.7561 with an overflow otherwise)
    let absorb =
      |this: &mut Self| crate::stack_guard::maybe_grow(|| this.absorb_boxes(object, props_opt));
    if !self.field_marking_live() {
      return absorb(self);
    }
    self.absorb_level += 1;
    let result = absorb(self);
    // a run of field ink ends with the absorb that opened it (a table cell's, an environment body's)
    if result.is_ok()
      && self.field_inherit == 0
      && self
        .field_run
        .as_ref()
        .is_some_and(|r| r.level >= self.absorb_level)
    {
      self.close_field_run()?;
    }
    self.absorb_level -= 1;
    result
  }

  /// Is field ink being marked (`FieldRun`)? Not once the frontmatter placement settled it, not in a conversion
  /// that stamped no field.
  #[inline]
  fn field_marking_live(&self) -> bool { FIELD_PROV_STAMPED.get() && !self.field_ink_settled }

  /// Mark `element`, opened by a TeX box's constructor for its material (an `\hbox`'s `ltx:text`, a
  /// `\vbox`/`\parbox`/minipage capture, an alignment's container), with [`FIELD_BOX_ATTRIBUTE`]: the text a box
  /// sets is no body text of the page for a field's print outside it (latexml_engine `field_runs_after_body_text`,
  /// OXIDIZED_DESIGN #715). Only the element the box's own constructor opened, at the point it opens it: material a
  /// box absorbs straight into its context (a `\vbox` in a `\vbox`, a capture unwrapped) marks nothing (review r5
  /// finding 1).
  pub fn mark_field_box(&mut self, element: &mut Node) {
    if self.field_marking_live() && element.get_type() == Some(NodeType::ElementNode) {
      let _ = element.set_attribute(FIELD_BOX_ATTRIBUTE, "true");
    }
  }

  /// Arm [`Self::mark_field_box`] for the next element opened ([`Self::open_element`]), when it is the caller's own
  /// (an alignment's `open_container`); [`Self::disarm_field_box`] after it.
  pub fn arm_field_box(&mut self) { self.field_box_pending = self.field_marking_live(); }
  /// Disarm [`Self::arm_field_box`].
  pub fn disarm_field_box(&mut self) { self.field_box_pending = false; }

  /// Before absorbing `object`: open, continue or close the run of field ink (`FieldRun`) by the field provenance
  /// the box was digested with ([`FIELD_PROV_PROPERTY`]). Returns whether `object` is a field-ink whatsit whose own
  /// absorption is its ink (the caller counts it in `field_inherit` meanwhile). Nothing in math: a formula is one box of
  /// the text around it, and what it holds (an `\mbox` of the field) is no print of the field.
  fn field_ink_before(&mut self, object: &Digested) -> Result<bool> {
    if !self.field_marking_live() {
      return Ok(false);
    }
    // an alignment shown: the row-end markers its body consumed are taken now ([`FIELD_TAKEN_PROPERTY`]); a TeX box's
    // constructor ([`FIELD_BOX_PROPERTY`]): the first element it opens is marked
    if matches!(object.data(), DigestedData::Whatsit(_)) {
      self.field_box_pending = object.with_properties(|props| {
        if let Some(Stored::VecDequeStored(serials)) = props.get_sym(pin!("fieldTaken")) {
          for serial in serials {
            if let Stored::Int(serial) = serial
              && let Ok(serial) = u32::try_from(*serial)
            {
              crate::token::field_ledger_take(serial);
            }
          }
        }
        props.get_sym(pin!("fieldBox")).is_some()
      });
    }
    // `fieldProv` ([`FIELD_PROV_PROPERTY`]), by its cached symbol and without a copy: this runs for every box
    let (prov, serial) = object.with_properties(|props| match props.get_sym(pin!("fieldProv")) {
      Some(Stored::Int(p)) => (*p as u16, match props.get_sym(pin!("fieldSerial")) {
        Some(Stored::Int(s)) => u32::try_from(*s).ok(),
        _ => None,
      }),
      _ => (0, None),
    });
    let field = crate::token::field_prov_field(prov);
    if self.field_inherit > 0 {
      // inside a field-ink whatsit: its ink, whatever provenance its parts have (a formula's characters count for the
      // run's extent: `Szabo$^3$` ends with the `3`)
      if prov != 0
        && let Some(run) = self.field_run.as_mut()
        && run.field == field
        && let Some(serial) = serial
      {
        run.take(serial);
      }
      return Ok(false);
    }
    // (the common case first: a box of no field, no run open — nothing to do)
    if prov == 0 {
      if self.field_run.is_some() && !self.in_math_node() {
        self.close_field_run()?;
      }
      return Ok(false);
    }
    if self.in_math_node() {
      return Ok(false);
    }
    let Some(serial) = serial else {
      // a box the full ledger holds no cover of: no whole print
      if self.field_run.is_some() {
        self.close_field_run()?;
      }
      return Ok(false);
    };
    let cover = crate::token::field_ledger_entry(serial).map_or_else(Default::default, |e| e.cover);
    match self.field_run.as_mut() {
      // the value read on in its order (the boxes of one macro's expansion all start at the macro's position; a
      // construct's own box, absorbed around what its argument made, covers it: `\textsc{One}`'s whatsit after `One`)
      Some(run) if run.field == field && cover.end > run.max_start => {
        run.take(serial);
        run.max_start = run.max_start.max(cover.start);
      },
      // another field's ink, or the value read again from before a position the run reached (`\StrLeft{\@title}{3}
      // \@title`: the second print's `T`): a print of its own
      _ => {
        if self.field_run.is_some() {
          self.close_field_run()?;
        }
        self.open_field_run(field, serial, cover.start)?;
      },
    }
    Ok(!matches!(object.data(), DigestedData::TBox(_)))
  }

  /// Is the insertion point in math (inside an `ltx:Math`: a formula's tokens, an `\mbox` in it)?
  fn in_math_node(&self) -> bool {
    let mut node = if self.node.get_type() == Some(NodeType::ElementNode) {
      Some(self.node.clone())
    } else {
      self.node.get_parent()
    };
    while let Some(element) = node {
      if element.get_type() != Some(NodeType::ElementNode) {
        return false;
      }
      if arena::with(get_node_qname(&element), |q| {
        q.starts_with("ltx:XM") || q == "ltx:Math"
      }) {
        return true;
      }
      node = element.get_parent();
    }
    false
  }

  /// Append a field mark (a [`FIELD_MARK_TARGET`] processing instruction) at the insertion point, the open text node
  /// closed first, so the ink on each side of it is in its own node. Returns false where no element takes it.
  fn append_field_mark(&mut self, content: &str) -> Result<bool> {
    let mut element = self.close_text_internal()?;
    if element.get_type() != Some(NodeType::ElementNode) {
      return Ok(false);
    }
    let Ok(mut mark) = self
      .document
      .create_processing_instruction(FIELD_MARK_TARGET, content)
    else {
      return Ok(false);
    };
    element.add_child(&mut mark)?;
    Ok(true)
  }

  fn open_field_run(&mut self, field: u16, serial: u32, start: u16) -> Result<()> {
    let id = self.field_run_serial + 1;
    if self.append_field_mark(&s!("begin {field} {id}"))? {
      self.field_run_serial = id;
      self.field_run = Some(FieldRun {
        field,
        id,
        level: self.absorb_level,
        serials: vec![(serial, serial)],
        max_start: start,
      });
    }
    Ok(())
  }

  fn close_field_run(&mut self) -> Result<()> {
    if let Some(run) = self.field_run.take() {
      let serials = run
        .serials
        .iter()
        .map(|(first, last)| s!("{first}:{last}"))
        .collect::<Vec<_>>()
        .join(",");
      self.append_field_mark(&s!("end {} {} {serials}", run.field, run.id))?;
    }
    Ok(())
  }

  /// Close the open run of field ink, if any, and mark no more (`FieldRun`): the frontmatter placement settled it.
  /// The field ledger records no more either ([`field_ledger_settle`](crate::token::field_ledger_settle)).
  pub fn settle_field_ink(&mut self) -> Result<()> {
    if self.field_run.is_some() {
      self.close_field_run()?;
    }
    self.field_ink_settled = true;
    crate::token::field_ledger_settle();
    Ok(())
  }

  fn absorb_boxes(
    &mut self,
    object: &Digested,
    props_opt: Option<SymHashMap<Stored>>,
  ) -> Result<()> {
    use DigestedData::*;
    let props = props_opt.unwrap_or_default();
    let mut boxes = vec![Cow::Borrowed(object)];
    while let Some(front_box) = boxes.pop() {
      // Cooperative guard tick — the SAME one the digestion loops run
      // (`stomach.rs`, three sites). Build had none, and Build is where a large
      // document actually peaks: measured 2026-07-29 on 800k words of plain
      // prose, digest ends under 2 GB while Build takes it to 6.4 GB (54 % of
      // wall, ~70 % of peak RSS). So `--max-memory` guarded only the cheap
      // phase, and what a user hit was the HARD watchdog: SIGKILL, exit 137, no
      // `Fatal:` line, no partial document — the 0-byte output reported against
      // rc4 on a 131 MB source. The tick makes the ceiling cooperative here
      // too, so an over-budget document degrades to a graceful Fatal that the
      // caller can salvage from (`core_interface::convert_document`).
      //
      // Cost is negligible: `check_timeout` only samples RSS every ~1024 calls,
      // and this loop already does far more work per iteration than a counter
      // increment.
      crate::stomach::check_timeout()?;
      match front_box.data() {
        // (a line of a float: what stands between its boxes is stated on them)
        List(list) if float_lines::sets_boxes(&list.borrow()) && self.in_float_line() => {
          let line = list.borrow().clone();
          self.absorb_float_line(&line)?;
        },
        // (a paragraph of a drawing's label: its elements state its leading)
        List(list) if let Some(leading) = self.label_line_leading(&list.borrow()) => {
          let outer = self.line_leading.replace(leading);
          let items = list.borrow().unlist();
          let absorbed = items
            .iter()
            .try_for_each(|item| self.absorb_boxes(item, None));
          self.line_leading = outer;
          absorbed?;
        },
        List(list) => {
          // Simply unwind Lists to avoid unneccessary recursion; This occurs quite frequently!
          for tbox in list.borrow().unlist().into_iter().rev() {
            boxes.push(Cow::Owned(tbox));
          }
        },
        // A Proper Box or Whatsit? Absorb it.
        TBox(digested) => {
          raise_absorb_warning(&front_box);
          self.field_ink_before(&front_box)?;
          self.set_box_to_absorb(Some((*front_box).clone()));
          self.init_constructed_nodes();
          digested.borrow().be_absorbed(self)?;
          // record these for OUTER caller, but return only the most recent set
          self.close_constructed_nodes();
          self.expire_box_to_absorb();
        },
        Whatsit(digested) => {
          raise_absorb_warning(&front_box);
          let field_ink = self.field_ink_before(&front_box)?;
          self.field_inherit += u32::from(field_ink);
          self.set_box_to_absorb(Some((*front_box).clone()));
          self.init_constructed_nodes();
          let absorbed = digested.borrow().be_absorbed(self);
          self.field_box_pending = false;
          self.field_inherit -= u32::from(field_ink);
          absorbed?;
          self.close_constructed_nodes();
          self.expire_box_to_absorb();
        },
        Alignment(alignment) => {
          self.set_box_to_absorb(Some((*front_box).clone()));
          self.init_constructed_nodes();
          // A self-referential alignment (transitively contains itself) would
          // re-enter `borrow_mut` here and panic ("already borrowed"). Guard like
          // the size-computation traversal (digested.rs) and skip the re-entrant
          // absorption to break the cycle. Witness: astro-ph0310145 et al.
          match alignment.try_borrow_mut() {
            Ok(mut a) => {
              a.be_absorbed_mut(self)?;
            },
            Err(_) => {
              // Degrading MUST be loud (fail-toward-flagging): the whole
              // alignment's content is being dropped from the output.
              Error!(
                "unexpected",
                "self_referential_alignment",
                "Skipping absorption of a self-referential alignment (its content is lost)"
              );
            },
          }
          self.close_constructed_nodes();
          self.expire_box_to_absorb();
        },
        Comment(comment) => {
          comment.be_absorbed(self)?;
        },
        Postponed(tokens) => {
          let text_font_opt = if let Some(Stored::Font(prop_font)) = props.get("font") {
            Some(Rc::clone(prop_font))
          } else {
            match self.box_to_absorb {
              Some(ref thisbox) => thisbox.get_font()?,
              None => None,
            }
          };
          let text_font = text_font_opt.unwrap_or_default();
          if let Some(new_text) = self.open_text(&tokens.to_string(), &text_font)? {
            self.record_constructed_node(&new_text);
          }
        },
        KeyVals(kv) => {
          // When KeyVals appear in body absorption (e.g. #1 for RequiredKeyVals),
          // convert them to text representation matching Perl's stringify behavior.
          let text = kv.to_string();
          if !text.is_empty() {
            let text_font = match self.box_to_absorb {
              Some(ref thisbox) => thisbox.get_font()?.unwrap_or_default(),
              None => Rc::default(),
            };
            if let Some(new_text) = self.open_text(&text, &text_font)? {
              self.record_constructed_node(&new_text);
            }
          }
        },
        RegisterValue(_) => {
          // RegisterValue should not normally appear in the absorption pipeline.
        },
      }
    }
    Ok(())
  }

  fn init_constructed_nodes(&mut self) {
    // Pop a buffer from the free-list (retaining its previously-grown capacity);
    // fall back to a fresh empty Vec if the pool is dry. Swap it in as the new
    // inner frame; the outgoing outer frame goes onto the save stack.
    let fresh = self.reusable_node_buffers.pop().unwrap_or_default();
    let prev = std::mem::replace(&mut self.constructed_nodes, fresh);
    self.localized_constructed_nodes.push(prev);
  }

  /// Close the current constructed-nodes frame, restoring the outer frame and
  /// re-recording the inner frame's nodes into it. The drained inner buffer
  /// is returned to `reusable_node_buffers` (empty but with capacity intact)
  /// so the next `init_constructed_nodes` can reuse it without allocating.
  fn close_constructed_nodes(&mut self) {
    let outer = self.localized_constructed_nodes.pop().unwrap_or_default();
    let mut inner = std::mem::replace(&mut self.constructed_nodes, outer);
    for n in inner.drain(..) {
      self.record_constructed_node(&n);
    }
    // `inner` is now empty; its capacity is preserved. Return it to the pool.
    self.reusable_node_buffers.push(inner);
  }
  pub fn get_constructed_nodes(&self) -> &[Node] { &self.constructed_nodes }

  /// This is a refactored `else` cases from the main absorb routine, to allow for better type
  /// hygiene
  pub fn absorb_string(
    &mut self,
    object: &str,
    props: &SymHashMap<Stored>,
  ) -> Result<Option<Node>> {
    // a box's constructor setting text before it opened an element of its own: none is its own
    self.field_box_pending = false;
    // Else, plain string in text mode.
    let ismath: bool = match props.get("isMath") {
      Some(v) => v.into(),
      None => false,
    };
    if !ismath {
      // Perf: avoid cloning Rc<Font> into owned Font in the common case.
      // We pull out the Rc (shared reference is fine since open_text only
      // borrows the Font, not self) and go through Cow<Font>.
      let font_opt: Option<Rc<Font>> = match props.get("font") {
        Some(Stored::Font(fnt)) => Some(Rc::clone(fnt)),
        Some(Stored::FontDirective(FontDirective::Asset(fnt))) => Some(Rc::clone(fnt)),
        _ => None,
      };
      if let Some(fnt) = font_opt {
        return self.open_text(object, &fnt);
      }
      if let Some(Stored::FontDirective(FontDirective::Closure(code))) = props.get("font") {
        let fnt = code(None)?;
        return self.open_text(object, &fnt);
      }
      // Fallback to box_to_absorb font.
      let fnt = self.box_to_absorb.as_ref().unwrap().get_font()?.unwrap();
      self.open_text(object, &fnt)
    } else if get_node_qname(&self.node) == pin!("ltx:XMTok") {
      // Or plain string in math mode.
      // Note text nodes can ONLY appear in <XMTok> or <text>!!!
      // Have we already opened an XMTok? Then insert into it.
      Ok(Some(self.open_math_text_internal(object)?))
    // Else create the XMTok now.
    } else {
      // Odd case: constructors that work in math & text can insert raw strings in Math mode.
      let font_math_opt = match props.get("font") {
        Some(Stored::Font(fnt)) => Some(Cow::Borrowed(&**fnt)),
        Some(Stored::FontDirective(FontDirective::Asset(fnt))) => Some(Cow::Borrowed(&**fnt)),
        Some(Stored::FontDirective(FontDirective::Closure(code))) => Some(Cow::Owned(code(None)?)),
        _ => None,
      };
      if let Some(font_math) = font_math_opt {
        Ok(Some(self.insert_math_token(
          object,
          HashMap::default(),
          Some(&font_math),
        )?))
      } else {
        Ok(Some(self.insert_math_token(
          object,
          HashMap::default(),
          None,
        )?))
      }
    }
  }
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  /// Perl: insertElementBefore — insert a new element before a given point node.
  /// Creates a new element with the given qname and attributes, inserts it
  /// before `point` in the DOM tree, and returns the new node.
  pub fn insert_element_before(
    &self,
    point: &Node,
    qname: &str,
    attrib: Option<HashMap<String, String>>,
  ) -> Result<Node> {
    // Create element in LTX namespace (matching Perl's setNamespace($LTX_NS,'',1))
    let mut new_node = Node::new(qname, None, &self.document)?;
    if let Some(attrs) = attrib {
      for (key, value) in attrs {
        let _ = new_node.set_attribute(&key, &value);
      }
    }
    // insertBefore: add new_node before point
    let mut point_mut = point.clone();
    point_mut.add_prev_sibling(&mut new_node).ok();
    Ok(new_node)
  }

  /// Insert a construction-time position mark: an empty internal element (`*_Capture_`-suffixed, admitted anywhere by
  /// the model, never in the output) at the current point, as [`Document::insert_element`] does, its name recorded
  /// first. A mark of a name a pass gates on with [`Document::made_mark`] (`_Frontmatter_Capture_`,
  /// `_CoverTitleBegin_Capture_`, `_CoverTitleEnd_Capture_`) must be made only here (or copied from one made here), so a
  /// pass looking for marks of a name none was made of has none to find and skips its scan of the document; other marks
  /// (`insert_element`) are not recorded.
  pub fn insert_mark(
    &mut self,
    qname: &str,
    attrib: Option<HashMap<String, String>>,
  ) -> Result<Node> {
    if !self.made_mark(qname) {
      self.marks_made.push(qname.to_string());
    }
    self.insert_element(qname, Vec::new(), attrib)
  }

  /// Was a position mark named `qname` ever made in this document ([`Document::insert_mark`])? False: none is in it.
  pub fn made_mark(&self, qname: &str) -> bool { self.marks_made.iter().any(|made| made == qname) }

  /// Was a field mark ([`FIELD_MARK_TARGET`]) ever made in this document? False: none is in it — a field mark is made
  /// only where a run of field ink opens or closes, and a run's end mark only after its begin mark (a copy is copied
  /// from one).
  pub fn made_field_marks(&self) -> bool { self.field_run_serial > 0 }

  /// Shorthand for open,absorb,close, but returns the new node.
  pub fn insert_element(
    &mut self,
    qname: &str,
    content: Vec<&Digested>,
    attrib: Option<HashMap<String, String>>,
  ) -> Result<Node> {
    // TODO: Quickly hacked together, needs a careful refactor with all .clone()
    // calls removed
    let node = self.open_element(qname, attrib, None)?;
    // Debug!("Inserting element {:?} with body: {:?}", qname, content);
    for digested in content {
      self.absorb(digested, None)?;
    }

    // Walk up from the current insertion point to learn whether `node` is still
    // an open ancestor (so it can be closed below). `self.node` may be the
    // parentless document root, and an intermediate node may be detached — a
    // `None` parent there simply means `node` is NOT an ancestor (stop the walk),
    // so don't `.unwrap()`-panic on it. Witnesses: hep-th0201062, 1009.0637.
    let mut c = self.node.get_parent();
    while c.is_some()
      && c.as_ref() != Some(&node)
      && c.as_ref().unwrap().get_type() != Some(NodeType::DocumentNode)
    {
      c = match c.as_ref().unwrap().get_parent() {
        None => None,
        Some(parent) => match parent.get_type() {
          Some(NodeType::DocumentNode) | None => None,
          Some(_) => Some(parent),
        },
      };
    }

    // In obscure situations, `node` may have already gotten closed?
    // close it if it is still open.
    if (self.node == node) || (c.as_ref() == Some(&node)) {
      self.close_element(qname)?;
    }
    Ok(node)
  }

  /// Insert a ProcessingInstruction of the form <?op attr=value ...?>
  /// Does NOT move the current insertion point to the PI,
  /// but may move up past a text node.
  // Rust note: attrib would have been best as Vec<(String,String)> but
  // currently quote!() doesn't work out of the box on them
  pub fn insert_pi(
    &mut self,
    op: &str,
    attributes_opt: Option<HashMap<String, String>>,
  ) -> Result<()> {
    let data = attributes_opt.as_ref().map(pi_data).unwrap_or_default();
    // self.close_text_internal();  // Close any open text node
    let mut pi_node = self
      .document
      .create_processing_instruction(op, &data)
      .unwrap();
    // Perl (Core/Document.pm insertPI): a PI always lands before the root
    // element. When the root already exists — a mid-body or document-final PI
    // (#683's `<?latexml nominal-font-size?>` is emitted at finalization) —
    // insert directly before it, whatever the current insertion point. Only
    // when NO root has been opened yet (the usual pre-`\begin{document}` case)
    // queue the PI in `pending`, to be flushed the moment the root opens
    // (`open_element_at`). The old code keyed solely on the insertion point
    // being the DocumentNode and so re-queued a post-root PI into `pending`,
    // which drains once and never again — the PI was silently lost.
    if let Some(mut root) = self.document.get_root_element() {
      root.add_prev_sibling(&mut pi_node)?;
    } else if self.node.get_type() == Some(NodeType::DocumentNode) {
      self.pending.push(pi_node);
    } else {
      self.node.add_prev_sibling(&mut pi_node)?;
    }
    Ok(())
  }

  /// Open a new `qname` element and make it the current insertion point.
  ///
  /// Where it opens is the model's decision, not the caller's: the insertion
  /// point is first moved by [`find_insertion_point`](Self::find_insertion_point),
  /// which auto-opens any element the schema requires in between and
  /// auto-closes any that cannot contain `qname`. So a binding may open a
  /// `ltx:para` without first checking what is currently open.
  ///
  /// See [`open_element_at`](Self::open_element_at) to open at an explicit node
  /// instead, and [`close_element`](Self::close_element) for the counterpart.
  pub fn open_element(
    &mut self,
    qname: &str,
    attributes: Option<HashMap<String, String>>,
    font_opt: Option<&Font>,
  ) -> Result<Node> {
    // NoteProgress('.') if (self.progress}++ % 25) == 0;
    // Debug!(
    //   s!("Open element {:?} at {:?}",
    //   qname,
    //   self.with_node_qname(&self.node))
    // );
    // a TeX box's constructor opening its own element ([`FIELD_BOX_PROPERTY`]); not one auto-opened on the way
    let field_box = std::mem::take(&mut self.field_box_pending);
    let mut point = self.find_insertion_point(qname, None)?;
    if !self.waiting_anchors.is_empty() {
      self.anchors_before(&point, qname)?;
    }
    // Perl Document.pm:792 `$attributes{_box} = $LaTeXML::BOX unless
    // $attributes{_box}`: an element opened at the insertion point is recorded
    // with the box being absorbed, ahead of the insertion point's own box
    // (which is what a bare `openElementAt` falls back to). Underscore
    // attributes such as `_box` and `_font` are bookkept in `node_boxes` /
    // `node_fonts` rather than as libxml attributes.
    let requested_box = self.box_to_absorb.clone();
    let mut newnode = self.open_element_at_with_box(
      &mut point,
      qname,
      attributes,
      font_opt.cloned(),
      requested_box,
    )?;
    // An element of a construct that never ended (its group abandoned, `stomach::UNENDED`)
    // auto-closes: Perl's per-node `_autoclose` (Document.pm `canAutoClose`). OXIDIZED_DESIGN #542.
    // So does an element auto-opened inside such an element (an implicit wrapper its parent's
    // close would close).
    let unended = self.absorbing_unended_box()
      || (newnode.has_attribute("_autoopened")
        && newnode
          .get_parent()
          .is_some_and(|parent| parent.has_attribute(UNENDED_ATTRIBUTE)));
    // `_noautoclose` (an `\fbox`'s `ltx:text`, 1210.0368) holds against font switches in a box
    // that ends; this one does not.
    if unended {
      let _ = newnode.remove_attribute("_noautoclose");
      let _ = newnode.set_attribute("_autoclose", "true");
      // Its closer finds it closed already when the structure after it closed it.
      let _ = newnode.set_attribute(UNENDED_ATTRIBUTE, "true");
    }
    if field_box {
      self.mark_field_box(&mut newnode);
    }
    if self.line_leading.is_some() {
      self.note_line_leading(&mut newnode)?;
    }
    self.adopt_opened(&newnode);
    self.set_node(&newnode);
    if !self.waiting_anchors.is_empty() {
      self.anchors_into(&mut newnode)?;
    }

    Ok(newnode)
  }

  /// Stamp a freshly-opened element with its source range as a
  /// `data-sourcepos` attribute, for the `--source-map` feature (issues
  /// #47/#92). The range comes from the construct currently being absorbed
  /// (`box_to_absorb`); the integer file `tag` is resolved through the
  /// document-level `sources` table (`state::source_tag`) so no path is
  /// inlined. See `docs/performance/SOURCE_PROVENANCE.md` §0/§2.
  ///
  /// Math is kept **opaque** per the MVP scope: the `ltx:Math` wrapper is
  /// stamped, but its `ltx:XM*` MathML internals are skipped (the Marpa
  /// math parser has no locator awareness — §7 A.3). Only invoked when the
  /// source-map switch is on (the caller gates it).
  fn stamp_source_locator(&mut self, node: &Node, qname: &str) {
    // Math internals: stamp only the leaf token elements (`ltx:XMTok` — the
    // operators / identifiers / numbers) when token-locators gives them a real
    // located box locator (the math char's source origin). This is the per-token
    // in-equation provenance step (§7 A.3). The structural XM* (XMApp/XMDual/
    // XMArray) are rebuilt by the Marpa parser — created directly, not via
    // `open_element` — so they never reach here; the remaining digestion-built
    // wrappers (XMArg/XMHint/XMText/XMRef/XMWrap) stay opaque. The `data:sourcepos`
    // rides the XMTok element through the parser's restructuring (attribute on a
    // reparented node) and through the XMath→MathML XSLT.
    //
    // Gated at compile time: feature-OFF keeps math fully opaque (the MVP scope
    // and the golden's math-opacity assertion); only the token-locators build
    // exposes the located XMTok leaves.
    #[cfg(not(feature = "token-locators"))]
    if qname.starts_with("ltx:XM") {
      return;
    }
    #[cfg(feature = "token-locators")]
    if qname.starts_with("ltx:XM") && qname != "ltx:XMTok" {
      return;
    }
    // Read the pre-captured Copy locator — never re-borrow the box here.
    let Some(loc) = self.current_box_locator else {
      return;
    };
    // Skip locators with no real source position (default/synthetic).
    if loc.from_line == 0 {
      return;
    }
    // User-source only (§7.B): emit a navigable locator only into an editable
    // user document — `.tex`/`.ltx`, plus the bibliography sources `.bbl` (the
    // BibTeX-generated, but author-editable, list of `\bibitem`s) and `.bib`
    // (BibTeX database entries). All four are files the editor may legitimately
    // scroll into. This skips both synthetic default locators (whose source is
    // `…/locator.rs`, from `Locator::default()`'s `file!()`) and foreign
    // package/class files (`.sty`/`.cls`/…) — the editor must never scroll into
    // those. Foreign/unstamped elements inherit their nearest user-source
    // ancestor's range client-side (DOM walk-up). (MVP heuristic; a tracked
    // user-input set would be more precise.)
    let src = loc.get_source();
    let is_user_source = arena::with(src, |s| {
      let s = s.to_ascii_lowercase();
      s.ends_with(".tex") || s.ends_with(".ltx") || s.ends_with(".bbl") || s.ends_with(".bib")
    });
    if !is_user_source {
      return;
    }
    let tag = state::source_tag(src);
    // Emit in LaTeXML's `data:` namespace (`http://dlmf.nist.gov/LaTeXML/data`,
    // registered in `base_schema.rs:19`). The post XSLT's `copy_foreign_attributes`
    // path converts a `data:`-prefixed *foreign-namespaced* attribute to the HTML
    // `data-sourcepos` attribute (`LaTeXML-common.xsl`: `data:` prefix → `data-…`
    // when `USE_DATA_ATTRIBUTES` = true, i.e. HTML5). Faithful to Perl LaTeXML's
    // foreign-attribute convention; no XSLT change needed. The general namespaced-
    // attribute binding lives in `set_attribute` (shared with `aria:` etc.).
    let mut n = node.clone();
    let _ = self.set_attribute(&mut n, "data:sourcepos", &loc.to_sourcepos(tag));
  }

  /// Note: This closes the deepest open node of a given type.
  /// This can cause problems with auto-opened nodes, esp. ones for fontswitches!
  /// Since this is an "explicit request", we're currently skipping over those nodes,
  /// ie. we're automatically closing them, even if they're the same type as we're asking to
  /// close!!! This is kinda risky! Maybe we should try to request closing of specific nodes.
  /// `close_element`, but a no-op when no `qname` element is open on the
  /// current ancestor chain: the strict close (auto-closing or force-closing
  /// the intervening descendants) whenever the element is still open, and
  /// silence only when content that the element could not hold auto-closed
  /// it already. Used for a replacement's closing tag of an element the same
  /// replacement opened (OXIDIZED_DESIGN_DIVERGENCES #202).
  pub fn close_element_if_open(&mut self, qname: &str) -> Result<Option<Node>> {
    if self.is_open_on_chain(qname) {
      self.close_element(qname)
    } else {
      Debug!(
        "document",
        "close_element",
        s!("Element {:?} already closed by its content", qname)
      );
      Ok(None)
    }
  }

  /// Close the `{quote}`, `{quotation}` or `{verse}` (`ltx:quote`, which does not auto-close) standing between the
  /// current point and a place that can hold one of `qsyms` — a display sectioning unit `\part`..`\subsubsection`
  /// (`find_insertion_point_qsym`; a run-in `\paragraph`/`\subparagraph` stays in the quote, `is_quote_closing_unit`)
  /// or a bibliography and the unit it stands as (latex_constructs `adjust_backmatter_element`). Each of these environments
  /// is LaTeX's unlabelled list `\list{}{…}\item\relax` (article.cls:389-408), a margin, no structure: the heading and
  /// what follows it are the document's own unit, typeset within the margin (latex.ltx `\@startsection`;
  /// `thebibliography` = `\section*` + `\list`, article.cls:565-584). The quotes in the way, from the innermost, are
  /// closed only when that alone (with the auto-closing elements between) makes the place reachable — a quote in a list
  /// item, or outside the `minipage` the point is in, stays open (probes b_qiq, b_qmq) and the caller reports as before — and each one left empty
  /// is dropped. The environment's end then finds its quote closed (`latex_constructs` sect06 `quote_environment`).
  /// Returns whether it closed any. User rulings 2026-10-16 (D1, bibliography) and 2026-10-17 (D5, sectioning units: as
  /// the item bridge's margin-list exemption), OXIDIZED_DESIGN_DIVERGENCES #677, #678; witnesses 2203.09193 1904.12066
  /// 1610.09996 2109.09861 2403.09260 1609.06434 astro-ph0410583 1504.06728 (bibliography), 0712.1985 (a title page in
  /// `{quotation}`). Guards `perfect_kernel_batch69a::{bibliography_in_a_quote_closes_the_quote,
  /// section_in_a_quotation_closes_it}`.
  pub fn close_quotes_blocking(&mut self, qsyms: &[SymStr]) -> Result<bool> {
    let mut node = if self.node.get_type() == Some(NodeType::TextNode) {
      self.node.get_parent()
    } else {
      Some(self.node.clone())
    };
    let mut quotes: Vec<Node> = Vec::new();
    // Whether the walk has left a box's capture (a `minipage`, a `\parbox`): it takes any content by the model, but a
    // bibliography in it is placed outside the box (`adjust_backmatter_element`), so the walk looks further up — and a
    // quote outside the box is not closed from within it (probe b_qmq; b_quote_in_minipage's own quote is closed).
    let mut left_box = false;
    loop {
      let Some(current) = node else {
        return Ok(false);
      };
      if current.get_type() != Some(NodeType::ElementNode) {
        return Ok(false);
      }
      if is_capture_block(&current) {
        left_box = true;
        node = current.get_parent();
        continue;
      }
      let current_qname = get_node_qname(&current);
      if qsyms.iter().any(|q| {
        sym_can_contain_somehow(current_qname, *q).is_some() && holds_in_quote_block(&current, *q)
      }) {
        break;
      }
      if current_qname == pin!("ltx:quote") && !can_auto_close(&current) && !left_box {
        quotes.push(current.clone());
      } else if !can_auto_close(&current) {
        return Ok(false);
      }
      node = current.get_parent();
    }
    let Some(outermost) = quotes.last().cloned() else {
      return Ok(false);
    };
    self.close_node_internal(&outermost)?;
    for quote in quotes {
      let empty = quote.get_child_nodes().iter().all(|child| {
        child.get_type() == Some(NodeType::TextNode) && child.get_content().trim().is_empty()
      });
      if empty {
        self.remove_node(quote);
      }
    }
    Ok(true)
  }

  /// A bibliography begun in a float or a heading (the nearest container that does not auto-close) is built after it, in
  /// the nearest open ancestor that can hold it (cond-mat0108156, hep-ph0004227; OXIDIZED_DESIGN_DIVERGENCES #1099).
  pub fn float_backmatter_out_of_container(&mut self, qname: &str) -> Result<bool> {
    let mut node = Some(self.node.clone());
    while let Some(current) = node {
      if current.get_type() == Some(NodeType::ElementNode) && !can_auto_close(&current) {
        if !with_node_qname(&current, |q| {
          matches!(q, "ltx:figure" | "ltx:table" | "ltx:float" | "ltx:title")
        }) {
          return Ok(false);
        }
        break;
      }
      node = current.get_parent();
    }
    let Some(saved) = self.float_to_element(qname, false)? else {
      return Ok(false);
    };
    let container = self.node.clone();
    self.floated_backmatter.push((container, saved));
    Ok(true)
  }

  /// The close of back matter [`Document::float_backmatter_out_of_container`] floated: back to the point it left.
  pub fn restore_floated_backmatter(&mut self) {
    if self
      .floated_backmatter
      .last()
      .is_some_and(|(container, _)| *container == self.node)
      && let Some((_, saved)) = self.floated_backmatter.pop()
    {
      self.set_node(&saved);
    }
  }

  /// A theorem or proof in an abstract, dissolved at its close (DG 2026-11-19: a theorem there is markup used for
  /// typesetting, the abstract is what stays): its title opens its first paragraph as a run-in `ltx:text`, as the PDF
  /// sets it; its paragraphs, lists, equations and quotes go into the abstract in its place. That paragraph takes the
  /// theorem's id only: neither `ltx:p` nor `ltx:block` carries `labels` or `ltx:tags` in the schema, so its label and
  /// number tags are dropped and a `\ref` to it is unresolved (DG 2026-11-20). Witnesses 1908.02189, math0111087
  /// (`\proclaim`), 0804.0728 (`\newtheorem*{keywords}`); OXIDIZED_DESIGN_DIVERGENCES #1097.
  fn dissolve_theorem_in_abstract(&mut self, theorem: &Node) -> Result<()> {
    let id = theorem.get_attribute_ns("id", XML_NS);
    let mut tags = None;
    let mut title = None;
    let mut body = Vec::new();
    for child in theorem.get_child_nodes() {
      let qname = if child.get_type() == Some(NodeType::ElementNode) {
        arena::to_string(get_node_qname(&child))
      } else {
        String::new()
      };
      match qname.as_str() {
        "ltx:tags" => tags = Some(child),
        "ltx:title" => title = Some(child),
        "ltx:toctitle" => self.remove_node(child),
        // A paragraph (Para.class) cannot stand in the abstract; its blocks can.
        "ltx:para" => body.extend(child.get_child_nodes()),
        _ => body.push(child),
      }
    }
    let starts_with_p = body.first().is_some_and(|n| name_is(n, "p"));
    let mut first_p = if starts_with_p {
      body[0].clone()
    } else if title.is_some() || id.is_some() {
      // A theorem opening on a display or a list: its title is a paragraph of its own.
      let mut parent = theorem
        .get_parent()
        .expect("a theorem to dissolve has a parent");
      let mut p = self.open_element_at(&mut parent, "ltx:p", None, None)?;
      p.unlink();
      body.insert(0, p.clone());
      p
    } else {
      return self.replace_node(theorem.clone(), body);
    };
    if let Some(mut title) = title {
      // `ltx:tag` is no inline element: the title's number becomes a text in its font, as the title itself.
      for tag in xml::element_nodes(&title) {
        if name_is(&tag, "tag") {
          let font = self.get_node_font(&tag).clone();
          let mut text = self.rename_node(tag, "ltx:text", false)?;
          self.set_node_font(&mut text, &font)?;
        }
      }
      let mut font = self.get_node_font(&title).clone();
      let class = title.get_attribute("class").unwrap_or_default();
      if !class.split_whitespace().any(|c| c == "ltx_runin") {
        // A display title (amsppt's `\proclaim`, math0111087) is a bold heading: bold when run in.
        if let Some(bold) = crate::common::font::lookup_font_series("b") {
          font = font.merge_ref(bold);
        }
        title.set_attribute(
          "class",
          class
            .split_whitespace()
            .chain(["ltx_runin"])
            .collect::<Vec<_>>()
            .join(" ")
            .as_str(),
        )?;
      }
      let mut runin = self.rename_node(title, "ltx:text", false)?;
      self.set_node_font(&mut runin, &font)?;
      runin.unlink();
      match first_p.get_first_child() {
        // libxml2 merges a text node added beside a text node: the space joins the text instead.
        Some(mut first) if first.get_type() == Some(NodeType::TextNode) => {
          first.add_prev_sibling(&mut runin)?;
          let content = first.get_content();
          first.set_content(&format!(" {}", content.trim_start()))?;
        },
        Some(mut first) => {
          first.add_prev_sibling(&mut runin)?;
          let mut space = Node::new_text(" ", &self.document)?;
          first.add_prev_sibling(&mut space)?;
        },
        None => first_p.add_child(&mut runin)?,
      }
    }
    if let Some(tags) = tags {
      // The printed number is in the run-in title already; the abstract admits no `ltx:tags`.
      self.remove_node(tags);
    }
    self.replace_node(theorem.clone(), body)?;
    if let Some(id) = id {
      if let Some(old) = first_p.get_attribute_ns("id", XML_NS) {
        self.unrecord_id(&old);
      }
      self.set_attribute(&mut first_p, "xml:id", &id)?;
    }
    Ok(())
  }

  /// Whether a `qname` element is open on the current ancestor chain (a font-switch `ltx:text`
  /// does not count as an open `ltx:text`).
  fn is_open_on_chain(&self, qname: &str) -> bool {
    let qsym = arena::pin(qname);
    let mut node = if self.node.get_type() == Some(NodeType::TextNode) {
      self.node.get_parent()
    } else {
      Some(self.node.clone())
    };
    while let Some(n) = node {
      if n.get_type() != Some(NodeType::ElementNode) {
        break;
      }
      if get_node_qname(&n) == qsym && !(qsym == pin!("ltx:text") && n.has_attribute("_fontswitch"))
      {
        return true;
      }
      node = n.get_parent();
    }
    false
  }

  /// Closes a still-open `qname` element whose source groups were ABANDONED (tex.web §1335: the
  /// groups open at `\end` are reported once, then dropped): every descendant still open closes
  /// with it — running each one's close-time hooks: the bare-`\bibitem` bibliography's heading
  /// absorption (repros boxes-groups/abandoned_document_close_runs_bibliography_hooks,
  /// …_invents_no_bibliography_title), the empty-para prune (jpnedumathsymbols-doc), the `ltx:p`
  /// whitespace trim (tikz-optics). The descendants that do not auto-close are listed in an Info
  /// line (biblatex-ms: `itemize`), not a Warning: the abandonment was reported already. A no-op
  /// when no `qname` element is open.
  pub fn close_abandoned_element(&mut self, qname: &str) -> Result<Option<Node>> {
    if self.is_open_on_chain(qname) {
      self.close_element_impl(qname, CloseDescendants::Abandoned)
    } else {
      Ok(None)
    }
  }

  pub fn close_element(&mut self, qname: &str) -> Result<Option<Node>> {
    self.close_element_impl(qname, CloseDescendants::Strict)
  }

  fn close_element_impl(
    &mut self,
    qname: &str,
    descendants: CloseDescendants,
  ) -> Result<Option<Node>> {
    Debug!(
      "document",
      "close_element",
      s!(
        "Close element {:?} at {:?}",
        qname,
        self.document.node_to_string(&self.node)
      )
    );
    let qsym = arena::pin(qname);
    self.close_text_internal()?;
    let mut node = self.node.clone();
    let mut cant_close = Vec::new();
    while node.get_type() != Some(NodeType::DocumentNode) {
      let t = get_node_qname(&node);
      // autoclose until node of same name BUT also close nodes opened' for font
      // switches!
      if t == qsym
        && !(t == pin!("ltx:text") && node.has_attribute("_fontswitch"))
        && !is_trivlist(&node)
      {
        break;
      }
      if !can_auto_close(&node) {
        cant_close.push(node.clone());
      }
      match node.get_parent() {
        Some(parent) => {
          node = parent;
        },
        None => break, // detached node — treat as not found
      }
    }

    if node.get_type() == Some(NodeType::DocumentNode) {
      // Didn't find $qname at all!! Unless the construct closing it never ended: its element
      // auto-closed already, when the structure after it arrived (OXIDIZED_DESIGN #542).
      if self.absorbing_unended_box() {
        return Ok(None);
      }
      let qname_msg: String = match qname {
        "#PCDATA" => qname.to_owned(),
        _ => s!("</{qname}>"),
      };
      let message = s!(
        "Attempt to close {}, which isn't open. Currently in {}",
        qname_msg,
        self.get_insertion_context(None)?
      );
      Error!("malformed", qname, message);
      Ok(None)
    } else {
      // Found node.
      if !cant_close.is_empty() {
        // Intervening non-auto-closeable nodes!!
        let message = s!(
          "Closing tag {:?} whose open descendents do not auto-close. Descendants are {:?}",
          qname,
          cant_close
            .into_iter()
            .map(|n| n.get_name())
            .collect::<Vec<String>>()
            .join(",")
        );
        match descendants {
          CloseDescendants::Strict => Error!("malformed", qname, message),
          CloseDescendants::Abandoned => {
            Info!(
              "malformed",
              qname,
              s!("{message} (their groups were abandoned)")
            )
          },
        }
      }
      // So, now close up to the desired node.
      self.close_node_internal(&node)?;
      Ok(Some(node))
    }
  }

  // Check whether it is possible to open $qname at this point,
  // possibly by autoOpen'ing & autoClosing other tags.
  pub fn is_openable(&self, test_qname: &str) -> bool {
    let mut node_opt = Some(self.node.clone());
    let test_sym = arena::pin(test_qname);
    while let Some(node) = node_opt {
      let node_qname = get_node_qname(&node);
      if sym_can_contain_somehow(node_qname, test_sym).is_some() {
        return true;
      } else if !can_auto_close(&node) {
        return false; // could close, then check if parent can contain
      } else {
        node_opt = node.get_parent();
      }
    }
    false
  }

  /// Check whether it is possible to close each element in @tags,
  /// any intervening nodes must be autocloseable.
  /// returning the last Some(node) that would be closed if it is possible,
  /// otherwise None
  pub fn is_closeable<T: IntoVDQS>(&self, tags: T) -> Option<Node> {
    let mut tags: VecDeque<SymStr> = tags.into_vdqs();
    let mut node_opt = if self.node.get_type() == Some(NodeType::TextNode) {
      self.node.get_parent()
    } else {
      Some(self.node.clone())
    };
    while let Some(qname) = tags.pop_front() {
      'inner: loop {
        let node: &Node = match node_opt {
          None => break,
          Some(ref n) => n,
        };
        let node_type = node.get_type();
        if node_type == Some(NodeType::DocumentNode) || node_type.is_none() {
          return None;
        }
        let this_qname = get_node_qname(node);
        if this_qname == qname && !is_trivlist(node) {
          break 'inner;
        }
        if !can_auto_close(node) {
          Debug!(
            "It was impossible to autoclose node: {:?}",
            self.document.node_to_string(node)
          );
          return None;
        }
        node_opt = node.get_parent();
      }
      if !tags.is_empty()
        && let Some(node) = node_opt
      {
        node_opt = node.get_parent();
      }
    }
    node_opt
  }

  /// Close `qname`, if it is closeable — the forgiving counterpart to
  /// [`close_element`](Self::close_element).
  ///
  /// Returns the closed node, or `None` when no such element is open (or it
  /// cannot be auto-closed from here). That "or nothing happens" is the point:
  /// it lets a binding close an element it *may* have opened without having to
  /// track whether it did, where `close_element` would report an error.
  pub fn maybe_close_element(&mut self, qname: &str) -> Result<Option<Node>> {
    match self.is_closeable(qname) {
      Some(node) => {
        self.close_node_internal(&node)?;
        Ok(Some(node))
      },
      _ => Ok(None),
    }
  }

  /// Closes all nodes until $node becomes the current point.
  pub fn close_to_node(&mut self, node: &Node, ifopen: bool) -> Result<()> {
    let mut cant_close = Vec::new();
    let mut lastopen: Option<Node> = None;
    let mut n = self.node.clone();
    let mut n_type = n.get_type();
    // go up the tree from current node, till we find `node`
    while n_type != Some(NodeType::DocumentNode) && &n != node {
      if !can_auto_close(&n) {
        cant_close.push(n.clone());
      }
      lastopen = Some(n.clone());
      match n.get_parent() {
        Some(p) => {
          n = p;
          n_type = n.get_type();
        },
        _ => {
          break;
        },
      }
    }
    // A `ltx:_CaptureBlock_` is a completed BOX (`\parbox`/minipage/`\vbox`
    // capture, `insert_block`): tex.web's box completeness — nothing stays
    // open across a finished box — so its non-auto-closeable descendants are
    // closed BY the box, not reported (the close already happened below; the
    // Error was a spurious diagnostic over an identical tree, Perl the same:
    // testnumberedblock `numVblock` around `verbatim`, algpseudocodex and
    // coloredtheorem `algorithmic` lines in a minipage). Guard:
    // `perfect_kernel_batch54::capture_box_closes_its_descendants`.
    if is_capture_block(node) {
      cant_close.clear();
    }
    if n_type == Some(NodeType::DocumentNode) {
      // Didn't find $node at all!!
      // Perl: suppress error when $ifopen is true. Nor when the node's construct never ended:
      // it auto-closed already (OXIDIZED_DESIGN #542).
      if !ifopen && !node.has_attribute(UNENDED_ATTRIBUTE) {
        let message = s!("Attempt to close {:?}, which isn't open", node.get_name());
        arena::with(get_node_qname(node), |qname_str| {
          {
            Error!("malformed", qname_str, message)
          };
          Ok(())
        })?;
      }
    } else {
      // Found node.
      if !cant_close.is_empty() {
        // But found has intervening non-auto-closeable nodes!!
        let qname = get_node_qname(node);
        let message = s!(
          "Closing {:?} whose open descendents do not auto-close. Descendants are: {:?}",
          qname,
          cant_close
            .into_iter()
            .map(|n| n.get_name())
            .collect::<Vec<String>>()
            .join(",")
        );
        arena::with(qname, |qname_str| {
          {
            Error!("malformed", qname_str, message)
          };
          Ok(())
        })?;
      }
      if let Some(lastopen_node) = lastopen {
        // Open text alone is no element to close: `close_node_internal` never meets it on its way up and runs the
        // `after_close` of every element to the root, as Perl does (Document.pm:890, :1239-1249; KNOWN_PERL_ERRORS #1686).
        if lastopen_node.get_type() == Some(NodeType::TextNode) {
          self.close_text_internal()?;
        } else {
          self.close_node_internal(&lastopen_node)?;
        }
      }
    }
    Ok(())
  }

  /// Closes all nodes until $node is closed.
  pub fn close_node(&mut self, node: &Node) -> Result<()> {
    self.close_node_with_strictness(true, node)
  }
  /// Only if needed/possible: closes all nodes until $node is closed
  pub fn maybe_close_node(&mut self, node: &Node) -> Result<()> {
    self.close_node_with_strictness(false, node)
  }

  pub fn close_node_with_strictness(&mut self, strict: bool, node: &Node) -> Result<()> {
    // Perl: my ($t, @cant_close) = (); ... while ((($t = $n->getType) != XML_DOCUMENT_NODE) ...
    let mut cant_close: Vec<Node> = Vec::new();
    let mut n = self.node.clone();
    let mut t = n.get_type(); // track walker node type, not target
    while t.is_some() && t != Some(NodeType::DocumentNode) && &n != node {
      if !can_auto_close(&n) {
        cant_close.push(n.clone());
      }
      match n.get_parent() {
        Some(parent) => {
          n = parent;
          t = n.get_type();
        },
        None => {
          t = None; // detached node — stop walking
        },
      }
    }

    if is_capture_block(node) {
      cant_close.clear(); // box completeness, see `close_to_node`
    }
    if t == Some(NodeType::DocumentNode) || t.is_none() {
      // Didn't find $qname at all!! (A node whose construct never ended auto-closed already,
      // OXIDIZED_DESIGN #542.)
      if strict && !node.has_attribute(UNENDED_ATTRIBUTE) {
        let qname = get_node_qname(node);
        arena::with(qname, |qname_str| {
          let message = s!(
            "Attempt to close {}, which isn't open. Currently in {:?}",
            qname_str,
            self.get_insertion_context(None)?
          );
          {
            Error!("malformed", qname_str, message)
          };
          Ok(())
        })?;
      }
    } else {
      // Found node.
      // Intervening non-auto-closeable nodes!!
      if !cant_close.is_empty() {
        model::with_node_qname(node, |qname| {
          let message = s!(
            "Closing {} whose open descendents do not auto-close. Descendents are {}",
            qname,
            cant_close
              .iter()
              .map(Node::get_name)
              .collect::<Vec<String>>()
              .join(", ")
          );
          if strict {
            Error!("malformed", qname, message);
          } else {
            Info!("malformed", qname, message);
          }
          Ok(())
        })?;
      }
      self.close_node_internal(node)?;
    }
    Ok(())
  }

  /// Like [`Self::get_tag_action_list`], but keeps the `_Late` bucket
  /// separate. Streaming needs the split: a root's early/normal hooks
  /// (structural — the pending-resource drain) run at open as usual, while
  /// its `_late` hooks (semantically "with digestion complete" — frontmatter
  /// placement, root classes) are deferred to end-of-digestion.
  pub fn get_tag_action_list_parts(
    &self,
    tag: SymStr,
    when: TagOptionName,
  ) -> (Vec<TagConstructionClosure>, Vec<TagConstructionClosure>) {
    use self::tag::TagOptionName::*;
    let (when_early, when_late) = match when {
      AfterOpen => (Some(AfterOpenEarly), Some(AfterOpenLate)),
      AfterClose => (Some(AfterCloseEarly), Some(AfterCloseLate)),
      _ => (None, None),
    };
    let mut prompt = Vec::new();
    let mut late = Vec::new();
    state::with_tag_property(tag, |tag_hash| {
      state::with_tag_property(pin!("ltx:*"), |all_hash| {
        let collect =
          |bucket: &mut Vec<TagConstructionClosure>, opts: Option<&tag::TagOptions>, key| {
            if let Some(v) = opts.and_then(|o| o.get(key)) {
              bucket.extend(v.iter().cloned());
            }
          };
        if let Some(when0) = &when_early {
          collect(&mut prompt, tag_hash, when0);
          collect(&mut prompt, all_hash, when0);
        }
        collect(&mut prompt, tag_hash, &when);
        collect(&mut prompt, all_hash, &when);
        if let Some(when1) = &when_late {
          collect(&mut late, tag_hash, when1);
          collect(&mut late, all_hash, when1);
        }
      });
    });
    (prompt, late)
  }

  /// get the actions that should be performed on afterOpen or afterClose
  pub fn get_tag_action_list(
    &self,
    tag: SymStr,
    when: TagOptionName,
  ) -> Vec<TagConstructionClosure> {
    use self::tag::TagOptionName::*;
    // my ($p, $n) = (undef, $tag);
    // if ($tag =~ /^([^:]+):(.+)$/) {
    //   ($p, $n) = ($1, $2); }
    let mut when_early = None;
    let mut when_late = None;

    match when {
      AfterOpen => {
        when_early = Some(AfterOpenEarly);
        when_late = Some(AfterOpenLate);
      },
      AfterClose => {
        when_early = Some(AfterCloseEarly);
        when_late = Some(AfterCloseLate);
      },
      _ => {},
    };

    let mut actions = Vec::new();
    // Borrow the per-tag and `ltx:*` option hashes in place instead of cloning
    // the whole `TagOptions` map twice per call (this runs on every element
    // open/close — ~8.8M calls across the witness corpus). We only need to copy
    // the matched action lists, and those hold `Rc<>` closures, so cloning each
    // is just a pointer + refcount bump. `with_tag_property` returns `None` for
    // an absent tag, equivalent to an empty `TagOptions` for a read (the only
    // difference vs `get_tag_property` is it skips vivifying an empty default,
    // which has no observable effect).
    state::with_tag_property(tag, |tag_hash| {
      state::with_tag_property(pin!("ltx:*"), |all_hash| {
        let mut collect = |opts: Option<&tag::TagOptions>, key: &TagOptionName| {
          if let Some(v) = opts.and_then(|o| o.get(key)) {
            actions.extend(v.iter().cloned());
          }
        };
        if let Some(when0) = when_early {
          collect(tag_hash, &when0);
          // ns_hash TODO
          collect(all_hash, &when0);
        }
        collect(tag_hash, &when);
        // ns_hash TODO
        collect(all_hash, &when);
        if let Some(when1) = when_late {
          collect(tag_hash, &when1);
          // ns_hash TODO
          collect(all_hash, &when1);
        }
      });
    });
    // return (
    //   (($v = $$taghash{$when0}) ? @$v : ()),
    //   (($v = $$nshash{$when0})  ? @$v : ()),
    //   (($v = $$allhash{$when0}) ? @$v : ()),
    //   (($v = $$taghash{$when})  ? @$v : ()),
    //   (($v = $$nshash{$when})   ? @$v : ()),
    //   (($v = $$allhash{$when})  ? @$v : ()),
    //   (($v = $$taghash{$when1}) ? @$v : ()),
    //   (($v = $$nshash{$when1})  ? @$v : ()),
    //   (($v = $$allhash{$when1}) ? @$v : ()),
    //   );
    actions
  }

  pub fn serialize_to_string(&self) -> String {
    // This line is to use libxml2's built-in serializer w/indentation heuristic.
    // Apparently, libxml2 is giving us "binary" or byte strings which we'd prefer
    // to have as text. return decode('UTF-8',
    // $self->getDocument->toString($format)); } This uses our own serializer
    // emulating libxml2's heuristic indentation.
    // This uses our own serializer with the correct schema-based indentation rules:
    // noindent_children=true when the element can contain #PCDATA per the schema.
    let mut result = self.serialize_aux(&self.document.as_node(), 0, false, false);
    // Trim trailing newline in place (the root element adds \n after </document>
    // but Perl doesn't include it) without allocating a second document-sized String.
    let trimmed_len = result.trim_end_matches('\n').len();
    result.truncate(trimmed_len);
    result.push('\n');
    result
  }

  /// [`Document::serialize_to_string`]'s bytes, written to a new file at `path` instead: a split run's core
  /// result goes to post through a file, and a document-sized `String` (2 GiB for Nasser's whole book, issue 777)
  /// would exist only to be written there. On a write error the partial file is removed. Returns the bytes written.
  pub fn serialize_to_file(&self, path: &std::path::Path) -> std::io::Result<u64> {
    let mut sink = FileSink::new(std::fs::File::create(path)?, 1 << 20);
    self.serialize_into(
      &mut sink,
      self.document.as_node().as_readonly(),
      0,
      false,
      false,
    );
    let result = sink.finish();
    if result.is_err() {
      let _ = std::fs::remove_file(path);
    }
    result
  }

  /// We ought to try for something close to C14N (<http://www.w3.org/TR/xml-c14n>),
  /// but keep XML declaration, comments and don't convert empty elements.
  pub fn serialize_aux(
    &self,
    node: &Node,
    depth: usize,
    noindent: bool,
    heuristic: bool,
  ) -> String {
    let mut serialized = String::new();
    self.serialize_into(
      &mut serialized,
      node.as_readonly(),
      depth,
      noindent,
      heuristic,
    );
    serialized
  }

  /// Splice a processed segment's text into `out`, resolving NESTED
  /// placeholders recursively (final assembly only). A segment spilled by a
  /// closing ancestor keeps its children's `<_spilled_ ref=…/>` markers as
  /// literal elements — inlining their text at spill time rebuilt multi-GB
  /// segments that pass 2 could not re-materialize. Each literal marker
  /// occupies either a full line (`indent + element + newline`, the
  /// indenting serialization) or an exact element span (noindent contexts);
  /// the inner segment text carries its own indentation/newline, so the
  /// marker's surrounding whitespace is dropped — but ONLY when the marker
  /// is line-positioned, so content spaces in noindent contexts survive.
  /// `<` is escaped everywhere in serialized text/attribute content, so the
  /// scan cannot match anything but real markers.
  fn splice_segment_text<S: SerializeSink>(&self, out: &mut S, text: &str) {
    let mut rest = text;
    while !out.failed()
      && let Some(pos) = rest.find("<_spilled_ ")
    {
      let (before, from) = rest.split_at(pos);
      let Some(elem_end) = from.find("/>").map(|e| e + 2) else {
        break; // malformed marker: emit as-is below
      };
      let elem = &from[..elem_end];
      let seg_opt = elem
        .split_once("ref=\"")
        .and_then(|(_, tail)| tail.split_once('"'))
        .and_then(|(num, _)| num.parse::<u32>().ok())
        .map(crate::sxml::SegmentId);
      let inner = seg_opt.and_then(|seg| {
        self
          .spill_store
          .as_ref()
          .and_then(|store| store.read_segment(seg).ok())
      });
      let Some(inner) = inner else {
        emit_error(
          "spill",
          "unresolved",
          &format!("a nested disk-staged segment could not be spliced back ({elem})"),
        );
        out.push_str(before);
        out.push_str("<!-- latexml-oxide: LOST staged segment -->\n");
        rest = &from[elem_end..];
        continue;
      };
      // Drop the marker's own line whitespace when line-positioned.
      let mut cut = before.len();
      while cut > 0 && before.as_bytes()[cut - 1] == b' ' {
        cut -= 1;
      }
      let line_positioned = cut == 0 || before.as_bytes()[cut - 1] == b'\n';
      if line_positioned {
        out.push_str(&before[..cut]);
      } else {
        out.push_str(before);
      }
      NESTED_SPLICES.set(NESTED_SPLICES.get() + 1);
      self.splice_segment_text(out, &inner);
      rest = &from[elem_end..];
      if line_positioned && rest.starts_with('\n') {
        rest = &rest[1..];
      }
    }
    out.push_str(rest);
  }

  /// Buffer-threaded core of [`serialize_aux`]. Writes the subtree directly into
  /// `out` instead of building (and re-copying) a fresh `String` per node — the
  /// recursive return-a-String pattern was the single largest byte source in the
  /// allocation profile (~2.8 GB across the witness corpus). Output is identical. The walk is read-only, so it
  /// wraps no `Node`s: a wrapper is a registry entry kept until the document drops (PERF2 R5).
  fn serialize_into<S: SerializeSink>(
    &self,
    out: &mut S,
    node: RoNode,
    depth: usize,
    noindent: bool,
    heuristic: bool,
  ) {
    // Push `depth` levels of two-space indent without the `"  ".repeat(depth)`
    // allocation the old code paid on every call (including text nodes).
    fn push_indent<S: SerializeSink>(out: &mut S, depth: usize) {
      for _ in 0..depth {
        out.push_str("  ");
      }
    }
    if out.failed() {
      return;
    }
    // `spill_flat` means "emit no decorative whitespace", which is exactly what
    // `noindent` already means at every emission site — so fold it in ONCE here
    // rather than testing it at each. It suppresses formatting only; the
    // schema-driven `noindent_children` still governs mixed content, whose
    // whitespace is meaningful and was never indented anyway.
    let noindent = noindent || self.spill_flat;

    match node.get_type() {
      Some(NodeType::DocumentNode) => {
        out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        let mut child = node.get_first_child();
        while let Some(current) = child {
          self.serialize_into(out, current, depth, noindent, heuristic);
          child = current.get_next_sibling();
        }
      },
      Some(NodeType::ElementNode) => {
        // Get the qualified name (prefix:localname) for namespace-prefixed elements
        let local_name = node.with_name(str::to_owned);
        // Streaming assembly: a spill placeholder serializes as the processed
        // segment's text, spliced verbatim from disk (same depth/noindent by
        // construction — the segment was serialized with the exact values this
        // recursion carries here). A placeholder that cannot be resolved is
        // LOST CONTENT: flag it loudly in the log AND the output, never drop
        // it silently (fail toward flagging).
        if local_name == SPILL_PLACEHOLDER && !self.literal_placeholders {
          let resolved = self
            .spill_store
            .as_ref()
            .zip(node.get_attribute("ref"))
            .and_then(|(store, r)| {
              let seg = crate::sxml::SegmentId(r.parse::<u32>().ok()?);
              store.read_segment(seg).ok()
            });
          match resolved {
            Some(text) => self.splice_segment_text(out, &text),
            None => {
              // `Error!` can early-return and this serializer returns `()`,
              // so raise through the logger; the marker keeps the loss
              // visible in the output itself.
              emit_error(
                "spill",
                "unresolved",
                &format!(
                  "a disk-staged segment could not be spliced back (ref={:?})",
                  node.get_attribute("ref")
                ),
              );
              out.push_str("<!-- latexml-oxide: LOST staged segment -->\n");
            },
          }
          return;
        }
        // (a literal_placeholders doc falls through: the placeholder is an
        // ordinary childless element and serializes as itself)
        let tag = node.with_namespace_prefix(|prefix| match prefix {
          Some(prefix) if !prefix.is_empty() => s!("{}:{}", prefix, local_name),
          _ => local_name,
        });
        let children = node.get_child_nodes();

        // Every attribute's local name, document qname and value, in libxml2's order; each is its own
        // attribute, keyed by its qname as Perl's `%atnodes` is (Document.pm:491), so `lang` beside `xml:lang`
        // or `id` beside `xml:id` keeps both. `document_qname` resolves the attribute's NAMESPACE: "xml:id" for
        // an `xml:id`, "id" for a genuine plain `id`, which the model really does declare (see
        // `LaTeXML-bib.rnc:335,353`: `ltx:bib-identifier/@id`, `ltx:bib-review/@id`; witness arXiv 2508.17585).
        // Ordering stays keyed on the local name, which is what the goldens encode (`xml:lang` files under
        // "lang", so it precedes `role`), with `xml:id` forced last; two attributes sharing a local name go in
        // qname order, as Perl's `sort keys`.
        let mut anodes: Vec<(String, SymStr, String)> = Vec::new();
        node.for_each_property_ns(|key, href, value| {
          anodes.push((
            key.to_owned(),
            model::document_qname(href, key),
            value.to_owned(),
          ));
        });
        // Rank: xmlns:* declarations first (matching Perl's output order), then
        // the ordinary attributes by local name, then xml:id last.
        let rank = |qname: SymStr, key: &String| -> u8 {
          if key.starts_with("xmlns:") {
            0
          } else if arena::with(qname, |q| q == "xml:id") {
            2
          } else {
            1
          }
        };
        anodes.sort_by(|(a_key, a_sym, _), (b_key, b_sym, _)| {
          rank(*a_sym, a_key)
            .cmp(&rank(*b_sym, b_key))
            .then_with(|| a_key.cmp(b_key))
            .then_with(|| arena::with(*a_sym, |a| arena::with(*b_sym, |b| a.cmp(b))))
        });
        let noindent_children: bool = if heuristic {
          // libxml2's heuristic: inline (noindent) if ANY direct child is a text node.
          // Crucially, this does NOT propagate the parent's noindent — each element
          // independently checks its own children for text nodes.
          children
            .iter()
            .any(|e| e.get_type() == Some(NodeType::TextNode))
        } else {
          // This is the "Correct" way to determine whether to add indentation
          let node_qname = model::get_ro_node_qname(node);
          model::can_contain_sym(node_qname, pin!("#PCDATA"))
        };

        let noindent_children = noindent_children || self.spill_flat;
        if !noindent {
          push_indent(out, depth);
        }
        // The open tag, written in place: its namespace declarations, then the attributes, each value escaped.
        out.push('<');
        out.push_str(&tag);
        for ns in node.get_namespace_declarations() {
          let prefix = ns.get_prefix();
          out.push_str(" xmlns");
          if !prefix.is_empty() {
            out.push(':');
            out.push_str(&prefix);
          }
          out.push_str("=\"");
          out.push_str(&ns.get_href());
          out.push('"');
        }
        for (_, key_sym, value) in anodes {
          out.push(' ');
          arena::with(key_sym, |key_str| out.push_str(key_str));
          out.push_str("=\"");
          push_escaped_attr(out, &value);
          out.push('"');
        }
        // Perl serializes elements with children (including empty text nodes) as
        // <tag>...</tag>, and truly childless elements as <tag/>. Match this behavior.
        if !children.is_empty() {
          // with contents.
          out.push('>');
          if !noindent_children {
            out.push('\n');
          }
          for child in children {
            self.serialize_into(out, child, depth + 1, noindent_children, heuristic);
          }
          if !noindent_children {
            push_indent(out, depth);
          }
          out.push_str("</");
          out.push_str(&tag);
          out.push('>');
        } else {
          // empty element.
          out.push_str("/>");
        }
        if !noindent {
          out.push('\n');
        }
      },
      Some(NodeType::TextNode) => {
        node.with_content(|text| push_escaped_text(out, text));
      },
      Some(NodeType::PiNode) => {
        // should code this by hand, as well...
        if !noindent {
          push_indent(out, depth);
        }
        out.push_str(&self.document.ronode_to_string(&node));
        if !noindent {
          out.push('\n');
        }
      },
      Some(NodeType::CommentNode) => {
        out.push_str("<!-- ");
        node.with_content(|text| push_escaped_text(out, text));
        out.push_str("-->");
      },
      _ => {},
    }
  }

  /// Move the current insertion point to `node` — Perl `Document.pm:setNode`
  /// L74-87.
  ///
  /// A document fragment is not itself an insertion point: as in Perl, a
  /// single-child fragment is descended into, and a fragment with several
  /// children is an error (reported, not fatal — see the body comment on why
  /// this returns `()`).
  pub fn set_node(&mut self, node: &Node) {
    // Perl Document.pm:setNode L74-76: close any open text node first, so its ligatures run — moving the insertion
    // point (a `^` float such as a footnote's `<ltx:note>` lifting to the paragraph) abandoned it unligated, and a
    // paragraph's text before a `\footnote` kept `‘‘a’’ b--c` (Perl and pdflatex “a” b–c). The error is libxml's
    // `set_content` on a live text node, as in every other close. Guard
    // `perfect_kernel_batch60::text_before_a_footnote_is_ligatured`. A `fontTest`'s Fatal stops the build's next step
    // (Perl dies here; rhai-bindings/fonttest_fatal_closed_by_set_node.tex).
    if let Err(e) = self.close_text_internal()
      && e.is_logged_fatal()
    {
      crate::stomach::stash_fatal(e);
    }
    // Perl Document.pm:setNode L77-87: if the candidate is a
    // DOCUMENT_FRAG_NODE, validate that it has exactly one child and
    // descend to that child. The original Rust port had this check
    // commented-out with a wrong-node-type marker (`DocumentNode`
    // instead of `DocumentFragNode`); revived with the correct enum.
    let mut chosen = node.clone();
    if chosen.get_type() == Some(NodeType::DocumentFragNode) {
      let children = chosen.get_child_nodes();
      // Wrap the Error!/note_status side-effects in an IIFE to swallow the
      // `Result<()>` the macro returns (it can early-return Err if the
      // MAX_ERRORS cap is hit). `set_node` returns `()` and is called from
      // 32 call-sites; threading `Result` through all of them is out of
      // scope for an audit-fix. The hot path stays the same; the rare
      // hit-the-cap case loses one escape attempt but the next Error!
      // anywhere else will trigger the cap regardless.
      let _ = (|| -> Result<()> {
        if children.len() > 1 {
          Error!(
            "unexpected",
            "multiple-nodes",
            "Cannot set insertion point to a DOCUMENT_FRAG_NODE"
          );
        } else if children.is_empty() {
          Error!(
            "unexpected",
            "empty-nodes",
            "Cannot set insertion point to an empty DOCUMENT_FRAG_NODE"
          );
        }
        Ok(())
      })();
      if let Some(first) = children.into_iter().next() {
        chosen = first;
      }
    }
    self.node = chosen;
  }

  // Internals
  /// Scan for RDFa attributes in the document and set the `prefix` attribute
  /// on the root element based on which RDFa prefixes are actually used.
  fn set_rdfa_prefixes(&mut self) {
    // Collect the RDFa prefix mapping from state
    let prefix_map: HashMap<String, String> = state::with_mapping_keys("RDFa_prefixes", |keys| {
      let mut map = HashMap::default();
      for key_sym in keys {
        let key_str = arena::to_string(key_sym);
        if let Some(stored) = state::lookup_mapping("RDFa_prefixes", &key_str) {
          map.insert(key_str, stored.to_string());
        }
      }
      map
    });
    if prefix_map.is_empty() {
      return;
    }

    let non_rdf_prefixes: HashSet<&str> = ["http", "https", "ftp"].iter().copied().collect();
    let rdf_term_attrs = [
      "about", "resource", "property", "typeof", "rel", "rev", "datatype",
    ];

    // Build XPath to find elements with any RDFa term attribute
    let xpath = format!(
      "descendant::*[{}]",
      rdf_term_attrs
        .iter()
        .map(|a| format!("@{a}"))
        .collect::<Vec<_>>()
        .join(" or ")
    );

    let mut used_prefixes: BTreeSet<String> = BTreeSet::new();

    let nodes = self.findnodes(&xpath, None);
    for node in &nodes {
      for attr_name in &rdf_term_attrs {
        if let Some(value) = node.get_attribute(attr_name) {
          for term in value.split_whitespace() {
            if let Some(colon_pos) = term.find(':') {
              let prefix = &term[..colon_pos];
              if !non_rdf_prefixes.contains(prefix) && prefix_map.contains_key(prefix) {
                used_prefixes.insert(prefix.to_string());
              }
            }
          }
        }
      }
    }

    for prefix in &self.extra_rdfa_prefixes {
      if !non_rdf_prefixes.contains(prefix.as_str()) && prefix_map.contains_key(prefix) {
        used_prefixes.insert(prefix.clone());
      }
    }

    if !used_prefixes.is_empty()
      && let Some(mut root) = self.document.get_root_element()
    {
      let prefix_str = used_prefixes
        .iter()
        .map(|p| format!("{}: {}", p, prefix_map[p]))
        .collect::<Vec<_>>()
        .join(" ");
      let _ = root.set_attribute("prefix", &prefix_str);
    }
  }

  pub fn insert_math_token(
    &mut self,
    text: &str,
    mut attributes: HashMap<String, String>,
    font_opt: Option<&Font>,
  ) -> Result<Node> {
    // Perf: avoid allocating the "role" String key unless the entry is missing.
    // HashMap::entry() takes an owned K, which forces allocation even on the
    // common path where "role" is already present.
    if !attributes.contains_key("role") {
      attributes.insert(String::from("role"), String::from("UNKNOWN"));
    }
    // Remove internal-only properties that should not become XML attributes.
    // In Perl, these are filtered by canHaveAttribute (model validation),
    // but we filter them explicitly here.
    attributes.remove("mode");
    attributes.remove("isMath");
    attributes.remove("cached_width");
    attributes.remove("cached_height");
    attributes.remove("cached_depth");
    attributes.remove(ABSORB_WARNING_PROPERTY);
    // attributes.remove("stretchy");

    let is_space = attributes.contains_key("isSpace");
    let qname = if is_space {
      MATH_HINT_NAME
    } else {
      MATH_TOKEN_NAME
    };
    let cur_qname = get_node_qname(&self.node);
    let text = if is_space && !text.is_empty() && text.chars().all(|c| c.is_whitespace()) {
      "" // Make empty hint, of only spaces
    } else {
      text
    };
    if qname == MATH_TOKEN_NAME && cur_qname == pin!("ltx:XMTok") {
      // Already INSIDE a token!
      if !text.is_empty() {
        self.open_math_text_internal(text)?;
      }
    } else {
      let mut node = self.open_element(qname, Some(attributes), None)?;
      // let tbox  = $attributes{_box} || $LaTeXML::BOX;
      let font = match font_opt {
        Some(f) => f.clone(),
        None => match self.box_to_absorb {
          Some(ref tbox) => match tbox.get_font()? {
            Some(f) => (*f).clone(),
            None => Font::math_default(), // should never happen?
          },
          None => Font::math_default(), // should never happen?
        },
      };
      self.set_node_font(&mut node, &font)?;
      if let Some(ref digested) = self.box_to_absorb {
        // TODO: The Rc<Digested> node boxes still have some way to go until they are fully
        // ergonomic...
        self.set_node_box(&node, digested.clone());
      }
      if !text.is_empty() {
        self.open_math_text_internal(text)?;
      }
      self.close_node_internal(&node)?; // Should be safe.
    }
    Ok(self.node.clone())
  }

  /// Create a libxml2 comment node and attach it to `anchor` according to
  /// the supplied Placement. Called from `insert_comment`. Thin wrapper
  /// around the safe rust-libxml API (`Node::new_comment` +
  /// `add_child`/`add_prev_sibling`) — earlier versions of this method
  /// made direct FFI calls, which is now forbidden by the D3b policy.
  fn add_comment(document: &XmlDoc, anchor: &Node, comment_text: &str, placement: Placement_) {
    let Ok(mut comment) = Node::new_comment(comment_text, document) else {
      return;
    };
    let mut anchor = anchor.clone();
    match placement {
      Placement_::AppendChild => {
        let _ = anchor.add_child(&mut comment);
      },
      Placement_::PrevSibling => {
        let _ = anchor.add_prev_sibling(&mut comment);
      },
    }
  }

  /// Insert a new comment, or append to previous comment.
  /// Does NOT move the current insertion point to the Comment,
  /// but may move up past a text node.
  /// Perl: Document.pm lines 678-698
  pub fn insert_comment(&mut self, text: &str) -> Result<Node> {
    let trimmed = text.trim_end();
    let clean = DASHES_RE.replace_all(trimmed, "__");
    // Perl does NOT close the text node here — it uses getElement() to find
    // the nearest element, then inserts the comment relative to element children.
    // This preserves self.node as the current text node, so subsequent text
    // appends correctly and ligatures fire on the full text run.

    let comment_text = s!(" {} ", clean);

    if self.node.get_type() == Some(NodeType::DocumentNode) {
      Self::add_comment(
        &self.document,
        &self.node,
        &comment_text,
        Placement_::AppendChild,
      );
    } else {
      if let Some(node) = self.get_element() {
        // Get the nearest element node (Perl: getElement)
        let prev = node.get_last_child();
        let prevtype = prev.as_ref().and_then(|n| n.get_type());

        if prevtype == Some(NodeType::CommentNode) {
          // Merge with previous comment
          if let Some(mut prev_comment) = prev {
            let existing = prev_comment.get_content();
            let merged = s!("{}\n     {} ", existing, clean);
            prev_comment.set_content(&merged).ok();
          }
        } else if prevtype == Some(NodeType::TextNode) {
          let prev_node = prev.unwrap();
          // If the node before the text is already a comment, just append new comment
          // Otherwise, insert before the text to avoid splitting text runs
          let before_text = prev_node.get_prev_sibling();
          let before_is_comment =
            before_text.as_ref().and_then(|n| n.get_type()) == Some(NodeType::CommentNode);

          if before_is_comment {
            Self::add_comment(
              &self.document,
              &node,
              &comment_text,
              Placement_::AppendChild,
            );
          } else {
            Self::add_comment(
              &self.document,
              &prev_node,
              &comment_text,
              Placement_::PrevSibling,
            );
          }
        } else {
          Self::add_comment(
            &self.document,
            &node,
            &comment_text,
            Placement_::AppendChild,
          );
        }
      }
    }
    Ok(self.node.clone())
  }

  // **********************************************************************
  // Middle level, mostly public, API.
  // Handlers for various construction operations.
  // General naming: 'open' opens a node at current pos and sets it to current,
  // 'close' closes current node(s), inserts opens & closes, ie. w/o moving
  // current

  // Tricky: Insert some text in a particular font.
  // We need to find the current effective -- being the closest  _declared_ font,
  // (ie. it will appear in the elements attributes).  We may also want
  // to open/close some elements in such a way as to minimize the font switchiness.
  // I guess we should only open/close "text" elements, though.
  // [Actually, we'd like the user to _declare_ what element to use....
  //  I don't like having "text" built in here!
  //  AND, we've assumed that "font" names the relevant attribute!!!]

  /// Perl `openText`'s whitespace rule (Document.pm:747-749): whitespace is dropped at the document
  /// start and in an element that cannot hold text.
  pub fn drops_whitespace_here(&self) -> bool {
    match self.node.get_type() {
      Some(NodeType::DocumentNode) => true,
      Some(NodeType::ElementNode) => !can_contain(&self.node, "#PCDATA"),
      _ => false,
    }
  }

  pub fn open_text(&mut self, text: &str, font: &Font) -> Result<Option<Node>> {
    let node_type = self.node.get_type();
    {
      // Ignore initial whitespace
      if (text.is_empty() || ONLY_SPACE_RE.is_match(text)) && self.drops_whitespace_here() {
        // ...EXCEPT whitespace that is verbatim CONTENT rather than ignorable
        // lexical padding: (a) TYPEWRITER-font spaces — fancyvrb/fvextra map
        // every verbatim space to a digested space box (`\FV@Space` →
        // `\FV@SpaceCatTen`, a braced ordinary space), so the line-LEADING
        // indentation of a code block arrives here at a not-yet-opened
        // paragraph, and dropping it deleted JSON-schema indentation and
        // collapsed space-only verbatim lines out of the height budget
        // (2605.00468 Prompt boxes: flush-left schemas, 15-33px frame
        // spills); (b) an EXPLICIT control space `\ ` (Box name="space"),
        // which TeX always typesets. Line-leading cat-10 SOURCE spaces never
        // reach this point (the mouth's state-N skip eats them), so this
        // does not resurrect source-formatting whitespace. Same-host Perl
        // cannot convert the fancyvrb constructs at all (raw
        // fvextra+breaklines exceeds 7 min on a 6-line file) — surpass-Perl
        // scope, not a parity break. Fall through: the normal insertion
        // machinery auto-opens the paragraph and keeps the spaces as text.
        // Not inside SVG, where Perl's rule stands (DIVERGENCES #47): pgf pads
        // every protocol literal with a `\space` (pgfsysprotocol.code.tex:33),
        // which `\pgfsys@invoke` hands on to digestion (Perl's constructor
        // absorbs it the same way, pgfsys-latexml.def.ltxml:832-836), and
        // under `\ttfamily` each one opened a whitespace-only
        // `svg:foreignObject` — 185 in 2605.01517, 2605.07323, 2605.27124;
        // Perl none. A node text's leading `\ ` is dropped there too, as Perl
        // drops it; the rendered node is the same. Nor where no auto-opened element reaches text (Perl's rule there
        // too): an `{algorithmic}` set in `\ttfamily` (WileyNJDv5.cls:6953 `\algrenewcommand\ALG@beginalgorithmic
        // {\ttfamily}`) put the space before its first `\item` straight into the `ltx:listing`, whose model is
        // `listingline*` (2608.15322, 2602.03247, 2607.19926: schema-invalid).
        // In the `ltx:picture`/`ltx:g` drawing model only after a box or inline content, where it is text as a
        // letter would be (`$x$\ label`, `\psframebox{…}\ \ 1`: math0406190, cs0608104, 0801.0882); at the start or
        // after a shape it is dropped, as in Perl (Document.pm:747-749): a `\ ` between `\psline`s opened an
        // `ltx:text` the next one nested a picture in, 403 deep (0905.4216 `\PutGrid`).
        let drawing = |node: &Node| {
          let qname = get_node_qname(node);
          qname == arena::pin("ltx:picture") || qname == arena::pin("ltx:g")
        };
        let explicit_space = node_type == Some(NodeType::ElementNode)
          && !text.is_empty()
          && can_contain_node_somehow(&self.node, "#PCDATA").is_some()
          && (font.family.as_deref() == Some("typewriter")
            || self.box_to_absorb.as_ref().is_some_and(|b| {
              b.get_property("name")
                .is_some_and(|n| n.to_string() == "space")
            }))
          && !arena::with(get_node_qname(&self.node), |qname| {
            qname.starts_with("svg:")
          })
          && (!drawing(&self.node)
            || self.node.get_last_element_child().is_some_and(|prev| {
              drawing(&prev)
                || can_contain_qsym(arena::pin(FONT_ELEMENT_NAME), get_node_qname(&prev))
            }));
        if !explicit_space {
          if !text.is_empty()
            && self.node.get_attribute(ALIGNED_LINES_ATTRIBUTE).is_some()
            && let Some(mut piece) = self.node.get_last_element_child()
            && piece.get_attribute(SPACE_AFTER_ATTRIBUTE).is_none()
          {
            piece.set_attribute(SPACE_AFTER_ATTRIBUTE, text)?;
          }
          return Ok(None);
        }
        // open_text_internal has its own whitespace-only gate (mirroring
        // Perl L1146: insert only if `\S` or direct #PCDATA) — hand it the
        // decision so the spaces survive the auto-open.
        self.verbatim_space_pending = true;
      }
    }
    if matches!(&font.family.as_deref(), Some("nullfont")) {
      return Ok(None);
    };
    Debug!(
      "document",
      "open_text",
      s!(
        "Insert text {:?} at {:?}",
        text,
        self.document.node_to_string(&self.node)
      )
    );

    // Get the desired font attributes, particularly the desired element
    // (usually ltx:text, but let Font override, eg for \emph)
    let declared_font = self.get_node_font(&self.node);
    let pending_declaration = font.relative_to(declared_font);
    let elementname = match pending_declaration.get("element") {
      Some((k, _v)) => k,
      None => FONT_ELEMENT_NAME,
    };
    let element_sym = arena::pin(elementname);
    // If not at document begin. And not appending text in same font.
    //
    // Defense-in-depth (issue #217): a current TextNode should always have a
    // parent element, so this used to be `self.node.get_parent().unwrap()`.
    // Match the `None` instead of unwrapping — if the current node were ever a
    // detached text node, skip this un-anchorable insert rather than panic.
    // (The macOS corruption that could produce such a node was root-caused
    // and fixed in open_text_internal's text-merge detection.)
    let text_same_font = if node_type == Some(NodeType::TextNode) {
      match self.node.get_parent() {
        Some(parent) => font.distance(self.get_node_font(&parent)) == 0,
        None => return Ok(None),
      }
    } else {
      false
    };
    if node_type != Some(NodeType::DocumentNode) && !text_same_font {
      // then we'll need to do some open/close to get fonts matched.
      let node = self.close_text_internal()?; // Close text node, if any.
      let mut bestdiff = 99;
      let rc_node = Rc::new(node);
      let mut closeto: Rc<Node> = Rc::clone(&rc_node);
      let mut n: Rc<Node> = Rc::clone(&rc_node);
      while n.get_type() != Some(NodeType::DocumentNode) {
        let node_font = self.get_node_font(&n);
        let d = font.distance(node_font);
        if d < bestdiff {
          bestdiff = d;
          closeto = n.clone();
          if d == 0 {
            break;
          }
        }
        // Stop if not a font element, or if marked _noautoclose, or if
        // this is an explicit (non-fontswitch) text wrapper. A constructor-
        // opened `<ltx:text class='...'>` (e.g. `\uline{...}`) MUST NOT be
        // closed-out-of by a font-distance heuristic just because the parent
        // happens to score better — that produces an empty wrapper and
        // siblings the inner content (driver: 2402.16319 `\uline{\textbf{2}}`
        // inside `\sc` tabular). Only auto-opened fontswitch wrappers are
        // safe to walk past.
        if get_node_qname(&n) != element_sym
          || n.has_attribute("_noautoclose")
          || !n.has_attribute("_fontswitch")
        {
          break;
        }
        match n.get_parent() {
          Some(p) => n = Rc::new(p),
          None => break,
        }
      }

      // Move to best starting point for this text.
      if *closeto != *rc_node {
        self.close_to_node(&closeto, false)?;
      }
      if bestdiff > 0 {
        // Open if needed.
        self.open_element(
          elementname,
          Some(string_map!("_fontswitch" => "true", "_autoopened" => "true")),
          Some(font),
        )?;
      }
    }

    // Finally, insert the darned text. Before a run in another encoding or family, the open text node's
    // ligatures are applied under its own runs' font (`text_run_font`); the node stays open — closing it would
    // let libxml merge the next text node into it, out of reach of the ligatures. Each run's ligatures reach only
    // that run, from its start in the node: TeX ligates only characters of one font, and a later run's (LMC's
    // `”о` → ө) took the closing quote of an earlier one (`a''{\mnr o}`, KNOWN_PERL_ERRORS #438; witness
    // montex/montex).
    let previous = self.node.clone();
    let ligated = self.ligated_text.take();
    let ligated_len = |node: &Node| match &ligated {
      Some((ligated_node, len)) if ligated_node == node => *len,
      _ => 0,
    };
    let mut run_start = ligated_len(&previous);
    if previous.get_type() == Some(NodeType::TextNode)
      && let Some((run_node, run_font, start)) = self.text_run_font.take()
      && run_node == previous
    {
      if run_font.get_encoding() != font.get_encoding()
        || run_font.get_family() != font.get_family()
      {
        self.apply_text_ligatures(&run_font, start)?;
        run_start = self.node.get_content().len();
      } else {
        run_start = start;
      }
    }
    let outnode = self.open_text_internal(text)?;
    if outnode.get_type() == Some(NodeType::TextNode) {
      // A closed text node the insertion re-entered (`swap_comment_text_if_needed` sets the node back on it) was
      // ligated up to where `close_text_internal` left it; a text sibling libxml merged the insertion into
      // (`open_text_internal`) holds this run at its end.
      let start = if outnode == previous {
        run_start
      } else {
        match &ligated {
          Some((ligated_node, len)) if *ligated_node == outnode => *len,
          _ => outnode
            .as_readonly()
            .with_content(str::len)
            .saturating_sub(text.len()),
        }
      };
      self.text_run_font = Some((outnode.clone(), font.clone(), start));
    }
    self.record_constructed_node(&outnode);
    Ok(Some(outnode))
  }

  /// The text ligatures (`TEXT_LIGATURES`) whose font test accepts `font`, applied to the open text node from byte
  /// `start`, where the run set in `font` begins.
  fn apply_text_ligatures(&mut self, font: &Font, start: usize) -> Result<()> {
    // Characters set one per box form no ligature: a listing's code (listings' fixed columns, `_noligatures` on its
    // lines and inline listings, listings_sty.rs).
    let mut ancestor = self.node.get_parent();
    while let Some(element) = ancestor {
      if element.has_attribute("_noligatures") {
        return Ok(());
      }
      ancestor = element.get_parent();
    }
    let whole = self.node.get_content();
    // A start no longer in the node (its content rewritten before the run) falls back to the whole node.
    let start = if whole.is_char_boundary(start) {
      start
    } else {
      0
    };
    let mut head = whole;
    let ocontent = head.split_off(start);
    let mut content = Cow::Borrowed(&ocontent);
    let mut apply = |font_test: Option<&FontTestClosure>, code: &LigatureClosure| -> Result<()> {
      if let Some(font_test) = font_test
        && !font_test(font)?
      {
        return Ok(()); // if the font test fails, skip the ligature
      }
      content = Cow::Owned(code(&content));
      Ok(())
    };
    if ligature::script_ligatures() {
      // (a script's `fontTest` may assign values: the closures are taken out of the state first, Perl
      // Document.pm:1225-1228; rhai-bindings/fonttest_assigns_a_value.tex)
      let ligatures = state::with_value("TEXT_LIGATURES", |value_opt| match value_opt {
        Some(Stored::VecDequeStored(ligatures)) => ligatures
          .iter()
          .filter_map(|stored| match stored {
            Stored::Ligature(ligature) => {
              Some((ligature.font_test.clone(), ligature.code.clone()?))
            },
            _ => None,
          })
          .collect(),
        _ => Vec::new(),
      });
      for (font_test, code) in &ligatures {
        apply(font_test.as_ref(), code)?;
      }
    } else {
      state::with_value("TEXT_LIGATURES", |value_opt| -> Result<()> {
        if let Some(Stored::VecDequeStored(ligatures)) = value_opt {
          for stored in ligatures {
            if let Stored::Ligature(ligature) = stored
              && let Some(code) = &ligature.code
            {
              apply(ligature.font_test.as_ref(), code)?;
            }
          }
        }
        Ok(())
      })?;
    }
    if *content != ocontent {
      self.node.set_content(&format!("{head}{content}"))?;
    }
    Ok(())
  }

  pub fn close_text_internal(&mut self) -> Result<Node> {
    if self.node.get_type() == Some(NodeType::TextNode) {
      // Current node is text? A detached one (a rename's reinsert, a rescue moving away from a dead point) has
      // nothing to close into.
      let Some(parent) = self.node.get_parent() else {
        return Ok(self.node.clone());
      };
      // The font its runs were inserted with (the last run's), else its parent's, as Perl
      // (Document.pm `closeText_internal`).
      // Only this node's run entry: a text node opened and closed while another is open (for example a rename's
      // reinsert) leaves the outer node's in place.
      let (font, start) = match self.text_run_font.take_if(|(node, ..)| *node == self.node) {
        Some((_, font, start)) => (font, start),
        _ => (self.get_node_font(&parent).clone(), 0),
      };
      self.apply_text_ligatures(&font, start)?;
      self.ligated_text = Some((
        self.node.clone(),
        self.node.as_readonly().with_content(str::len),
      ));
      self.node = parent.clone(); // Effectively closed (->setNode, but don't recurse)
      Ok(parent)
    } else {
      Ok(self.node.clone())
    }
  }

  /// Close `node`, and any current nodes below it.
  /// No checking! Use this when you've already verified that `node` can be closed.
  /// and, of course, `node` must be current or some ancestor of it!!!
  pub fn close_node_internal(&mut self, node: &Node) -> Result<()> {
    let closeto = match node.get_parent() {
      Some(p) => p,
      None => {
        // Node has been detached — nothing to close up to.
        return Ok(());
      },
    };
    let mut n = self.close_text_internal()?; // Close any open text node.
    while n.get_type() == Some(NodeType::ElementNode) {
      self.close_element_at(&mut n)?;
      self.auto_collapse_children(&mut n)?;
      let parent = n.get_parent();
      if is_theorem_to_dissolve(&n) {
        self.dissolve_theorem_in_abstract(&n)?;
      }
      if *node == n {
        break;
      }
      match parent {
        Some(parent) => {
          n = parent;
        },
        None => {
          // Node was detached during close/collapse — bail out safely.
          break;
        },
      }
    }
    self.set_node(&closeto);
    Ok(())
  }

  /// Avoid redundant nesting of font switching elements:
  /// If we're closing a node that can take font switches and it contains
  /// a single FONT_ELEMENT_NAME node; pull it up.
  fn auto_collapse_children(&mut self, node: &mut Node) -> Result<()> {
    let qname = get_node_qname(node);
    if qname != pin!("ltx:_Capture_") {
      let mut c = node.get_child_nodes();
      // with single child, AND, $node can have all the attributes that the child has (but at least
      // "font") BUT, it isn"t being forced somehow
      if c.len() == 1
        && (get_node_qname(&c[0]) == pin!("ltx:text"))
        && model::can_have_attribute(qname, pin!("font"))
        && c[0]
          .get_attributes()
          .keys()
          .filter(|x| !x.starts_with('_'))
          .all(|v| {
            model::can_have_attribute(qname, arena::pin(v))
              && !(NON_MERGEABLE_ATTRIBUTES.contains(v.as_str()))
          })
        && !c[0].has_attribute("_force_font")
      {
        let c_first = c.pop().unwrap();
        let c_first_font = self.get_node_font(&c_first).clone();
        self.set_node_font(node, &c_first_font)?;
        for mut gc in c_first.get_child_nodes().into_iter() {
          gc.unlink();
          node.add_child(&mut gc)?;
        }
        // Re-record ids once, after ALL grandchildren are moved. Calling this
        // per-grandchild inside the loop re-scanned the whole growing `node`
        // subtree each iteration — O(G²) `descendant-or-self::*[@xml:id]` XPath
        // scans per merge (115k scans / ~50% of build wall on a PiCTeX paper).
        // record_id_with_node is idempotent for already-correct nodes and the
        // final set/document-order is identical, so one post-loop call is
        // output-equivalent. See PERFORMANCE.md.
        self.record_node_ids(node)?;
        // Merge the attributes from the child onto $node
        self.merge_attributes(&c_first, node, None)?;
        // a TeX box's element merged up (an `\mbox` alone in its paragraph): all `node` holds is that box's material
        // (OXIDIZED_DESIGN #715; merge_attributes skips bookkeeping)
        if c_first.has_attribute(FIELD_BOX_ATTRIBUTE) {
          let _ = node.set_attribute(FIELD_BOX_ATTRIBUTE, "true");
        }
        self.remove_node(c_first);
      }
    }
    Ok(())
  }

  pub fn merge_attributes(
    &mut self,
    from: &Node,
    to: &mut Node,
    force: Option<&HashSet<&'static str>>,
  ) -> Result<()> {
    // Key order, so the attributes merged onto `to` land deterministically.
    let mut attrs: Vec<(String, String)> = from.get_attributes().into_iter().collect();
    attrs.sort();
    for (key, val) in attrs.iter() {
      // Skip internal attributes
      if key.starts_with('_') {
        continue;
      }
      // Normalize key: get_attributes() returns "id" for xml:id attributes.
      // Check both "xml:id" and bare "id" with XML namespace for the special case.
      let is_xml_id = key.as_str() == "xml:id"
        || (key.as_str() == "id"
          && from
            .get_attribute_ns("id", "http://www.w3.org/XML/1998/namespace")
            .is_some());
      let effective_key = if is_xml_id { "xml:id" } else { key.as_str() };
      let is_forced = force.is_some_and(|f| f.contains(effective_key));
      // Special case attributes
      if is_xml_id {
        // Use the replacement id. record_id_with_node returns a
        // deduplicated id when a DIFFERENT node already claims the
        // same one; must use the return value, not the original `val`.
        let to_has_id = to.has_attribute("xml:id")
          || to
            .get_attribute_ns("id", "http://www.w3.org/XML/1998/namespace")
            .is_some();
        if !to_has_id || is_forced {
          self.unrecord_id(val);
          let deduped = self.record_id_with_node(val, to);
          to.set_attribute("xml:id", &deduped)?;
        }
      } else if MERGE_ATTRIBUTE_SPACEJOIN.contains(key.as_str()) {
        self.add_ss_values(to, key, val)?;
      } else if MERGE_ATTRIBUTE_SEMICOLONJOIN.contains(key.as_str()) {
        if let Some(existing) = to.get_attribute(key) {
          let merged = format!("{existing}; {val}");
          to.set_attribute(key, &merged)?;
        } else {
          to.set_attribute(key, val)?;
        }
      } else if MERGE_ATTRIBUTE_SUMLENGTH.contains(key.as_str()) {
        if let Some(val2) = to.get_attribute(key) {
          // Parse and sum pt values
          let v1 = val.trim_end_matches("pt").parse::<f64>().unwrap_or(0.0);
          let v2 = val2.trim_end_matches("pt").parse::<f64>().unwrap_or(0.0);
          to.set_attribute(key, &format!("{}pt", v1 + v2))?;
        } else {
          to.set_attribute(key, val)?;
        }
      } else if !to.has_attribute(key) || is_forced {
        // Else if attribute not present on $to, or if we specifically override it, just copy
        let reindex = key == "idref";
        if reindex {
          self.unindex_idref(to);
        }
        to.set_attribute(key, val)?;
        if reindex {
          self.index_idref(to);
        }
      }
    }
    Ok(())
  }

  fn open_text_internal(&mut self, text: &str) -> Result<Node> {
    // Consume the verbatim-space handoff (see `verbatim_space_pending`);
    // taking it here keeps the flag from leaking into unrelated calls.
    let force_whitespace = std::mem::take(&mut self.verbatim_space_pending);
    if text.is_empty() {
      return Ok(self.node.clone());
    }
    // Sibling guard to open_math_text_internal: libxml's append_text uses
    // CString and panics on embedded NULs (forbidden in XML text per spec).
    // Strip them — and the rest of the XML-invalid control class — up-front
    // so all downstream append_text calls are safe and the output stays
    // well-formed (shared policy with `set_attribute`, see `xml_sanitize`).
    if let Cow::Owned(cleaned) = xml_sanitize(text) {
      self.verbatim_space_pending = force_whitespace; // re-arm for the recursion
      return self.open_text_internal(&cleaned);
    }
    if self.node.get_type() == Some(NodeType::TextNode) {
      // current node already is a text node.
      Debug!(
        "document",
        "open_text_internal",
        s!(
          "Appending text {:?} to {:?}",
          text,
          self.document.node_to_string(&self.node)
        )
      );

      let parent = self.node.get_parent().unwrap();
      if self.box_to_absorb.is_some() && parent.has_attribute("_autoopened") {
        // Perl L1136-1137: appendNodeBox to accumulate boxes for autoopened elements
        let bta = self.box_to_absorb.clone().unwrap();
        self.append_node_box(&parent, &bta);
      }
      // K10: under the byte mouth every character reaches the document as
      // single-byte boxes (tex.web §1034: one char node per byte; pdfTeX's
      // subfont encoding turns the run back into a glyph). The text node is
      // that run: reassemble it here, once the new byte is on — the font
      // decoding step of a byte-mouth run.
      if state::lookup_bool("PDFTEX_BYTE_MOUTH")
        && text.chars().any(|c| ('\u{80}'..='\u{FF}').contains(&c))
      {
        // Only the pending tail (an incomplete sequence's bytes) plus the new
        // piece is decoded — re-decoding the whole node per byte was O(n²)
        // and, given a runaway feeding one node, a 2^32-byte String
        // (chinesechess, sweep 70).
        let content = self.node.get_content();
        let split = crate::mouth::byte_mouth_pending_tail(&content);
        let tail = s!("{}{}", &content[split..], text);
        let decoded = crate::mouth::decode_byte_mouth_runs(&tail);
        if split == content.len() {
          self.node.append_text(&decoded)?;
        } else {
          self
            .node
            .set_content(&s!("{}{}", &content[..split], decoded))?;
        }
      } else {
        self.node.append_text(text)?;
      }
    }
    // Perl lines 1139-1144: if lastChild is a comment node and its previous sibling is
    // a text node, swap them to avoid splitting text runs, then recurse.
    // This avoids libxml text-node merging which would bypass ligature processing.
    else if self.swap_comment_text_if_needed(text)? {
      // Handled by recursive call
    } else if HAS_NONSPACE_RE.is_match(text)
      || force_whitespace
      || can_contain(&self.node, "#PCDATA")
    {
      // or text allowed here
      let mut point = self.find_insertion_point("#PCDATA", None)?;
      // Perl L1149-1150: appendNodeBox for autoopened insertion points
      if self.box_to_absorb.is_some() && point.has_attribute("_autoopened") {
        let bta = self.box_to_absorb.clone().unwrap();
        self.append_node_box(&point, &bta);
      }
      Debug!(
        "document",
        "open_text_internal",
        s!(
          "Inserting text node for {:?} into {:?}",
          text,
          self.document.node_to_string(&point)
        )
      );
      let mut node = Node::new_text(text, &self.document)?;
      point.add_child(&mut node)?;
      // libxml2 MERGES adjacent text nodes: when `point`'s last child was
      // already a text node, `xmlAddChild` appends our content to it and
      // FREES the just-created `node`, leaving its wrapper dangling.
      //
      // The previous detection — `node.get_type().is_none()` — is a
      // use-after-free: it reads the freed node's `type` field. That is
      // *benign on glibc* (the freed slot still reads as the old/None type,
      // so the merge is detected), but **unsound on macOS libmalloc**, which
      // recycles/scribbles the freed slot so `get_type()` returns garbage
      // (EntityNode/ElementDecl/…) and the merge goes UNDETECTED — installing
      // a freed node as `self.node` and corrupting the current insertion
      // point (issue #217; the macOS-only worker-thread crashes).
      //
      // Detect the merge WITHOUT dereferencing the possibly-freed node:
      // after `add_child` our text is `point`'s last child in both cases
      // (the appended `node`, or the sibling it merged into). `Node`'s
      // `PartialEq` compares the stored `xmlNodePtr` values (no deref), so
      // this pointer-identity check is allocator-independent and UAF-safe.
      if point.get_last_child().as_ref() == Some(&node) {
        // `node` was appended (not merged) — it is live and current.
        self.set_node(&node);
      } else if let Some(merged) = point.get_last_child()
        && merged.get_type() == Some(NodeType::TextNode)
      {
        // `node` was merged into a text sibling and freed: that sibling holds the text now and is the current
        // node, as the appended node would be (Perl `setNode($node)`, Document.pm openText_internal), so its
        // close ligates what was inserted. Leaving the parent current kept the rest of the run out of every
        // ligature: text after a formula `cleanup_math` turns into spaces (`500$\,$hPa 1989--2008`) merges into
        // the spaces' text node (witnesses nucl-ex0511052, 2208.08472; guard
        // `perfect_kernel_batch78a::text_after_a_space_only_formula_is_ligatured`).
        self.set_node(&merged);
      } else {
        self.set_node(&point);
      }
    }
    Ok(self.node.clone())
  }

  /// Perl lines 1139-1144: Avoid splitting text runs across comments.
  /// If the current node's lastChild is a comment and the previous sibling is a text node,
  /// swap them so the text node is last, set it as current, and recurse to append new text.
  /// Returns true if the swap+append was performed, false otherwise.
  fn swap_comment_text_if_needed(&mut self, text: &str) -> Result<bool> {
    if self.node.get_type() != Some(NodeType::ElementNode) {
      return Ok(false);
    }
    if let Some(last_child) = self.node.get_last_child()
      && last_child.get_type() == Some(NodeType::CommentNode)
      && let Some(mut prev_text) = last_child.get_prev_sibling()
      && prev_text.get_type() == Some(NodeType::TextNode)
    {
      // Swap: move text node after comment node
      let mut comment_node = last_child;
      comment_node.add_next_sibling(&mut prev_text)?;
      // Set current node to the moved text node and recurse. Use
      // pointer-identity, not the `prev_text` handle directly:
      // `add_next_sibling` of a text node can MERGE it into an adjacent
      // text sibling and FREE it (the same libxml2 hazard fixed in
      // open_text_internal — benign on glibc, a use-after-free on macOS
      // libmalloc, issue #217). The moved/merged text is `comment_node`'s
      // next sibling either way; if that is still `prev_text` it survived,
      // otherwise `prev_text` was freed — fall back to the live sibling.
      match comment_node.get_next_sibling() {
        Some(moved) => self.set_node(&moved),
        None => self.set_node(&prev_text),
      }
      self.open_text_internal(text)?;
      return Ok(true);
    }
    Ok(false)
  }

  /// Perl `appendNodeBox` (Core/Document.pm:1685-1700): record `thisbox` as
  /// (part of) the box that created `node`, then do the same for each
  /// auto-opened ancestor in turn — an auto-opened node's box is the record of
  /// everything opened or written inside it, which is what an auto-opened
  /// `ltx:picture` or `svg:foreignObject` measures when it closes. Nothing is
  /// added where the box is already the node's, or the last of its
  /// `unlist` (Perl `eq`).
  ///
  /// Perl combines with `List($origbox, $box, mode => $origbox->getProperty
  /// ('mode'))` (List.pm:31-55): in horizontal mode one flat list, the boxes
  /// of any horizontal list among the two taken in its place; in any other
  /// mode a nested pair. A flat list this makes is the node's own
  /// (`node_box` property): while no one else holds it, the next box is pushed
  /// onto it in place (Perl builds a new list each time, O(n²) in a
  /// paragraph); while it is shared, a new one is built, as Perl does.
  /// OXIDIZED_DESIGN_DIVERGENCES #319.
  fn append_node_box(&mut self, node: &Node, thisbox: &Digested) {
    let mut node = node.clone();
    loop {
      let key = node.to_hashable();
      // Whether the node's box is held only here, read before our own clone.
      let (orig, owned) = match self.node_boxes.get(&key) {
        None => {
          self.node_boxes.insert(key, thisbox.clone());
          (None, false)
        },
        Some(orig) => {
          let owned = orig.strong_count() == 1;
          (Some(orig.clone()), owned)
        },
      };
      if let Some(orig) = orig {
        let already_there = same_box(thisbox, &orig)
          || unlist_last(&orig).is_some_and(|last| same_box(thisbox, &last));
        if !already_there {
          let mode = box_mode(&orig);
          if flattens(mode) {
            if !(owned && push_onto_node_box(&orig, thisbox)) {
              let mut boxes = flatten_horizontal(&orig);
              boxes.extend(flatten_horizontal(thisbox));
              self.node_boxes.insert(key, node_box_list(boxes, mode));
            }
          } else {
            let list = node_box_list(vec![orig, thisbox.clone()], mode);
            self.node_boxes.insert(key, list);
          }
        }
      }
      match node.get_parent() {
        Some(parent) if is_autoopened_element(&parent) => node = parent,
        _ => break,
      }
    }
  }

  // Question: Why do I have math ligatures handled within openMathText_internal,
  // but text ligatures handled within closeText_internal ???

  /// Needed externally only for the binding generation
  fn open_math_text_internal(&mut self, text: &str) -> Result<Node> {
    // And if there's already text???
    let mut node = self.node.clone();
    // my $font = $self->getNodeFont($node);
    // libxml's append_text uses CString and panics on embedded NULs. NUL is
    // forbidden in XML text per spec anyway, so strip it (and the rest of the
    // XML-invalid control class — shared policy with `set_attribute`, see
    // `xml_sanitize`). Witness: astro-ph0202376 (a paper that produces math
    // tokens with \char0 / NUL bytes embedded in their content). Matches
    // Perl's libxml behavior which silently drops NULs in text content.
    node.append_text(&xml_sanitize(text))?;
    // print STDERR "Trying Math Ligatures at \"$string\"\n";
    if !state::get_nomathparse_flag() {
      self.apply_math_ligatures(&mut node)?;
    }
    Ok(node)
  }

  // New strategy (but inefficient): apply ligatures until one succeeds,
  // then remove it, and repeat until ALL (remaining) fail.
  fn apply_math_ligatures(&mut self, node: &mut Node) -> Result<()> {
    // (the matchers are taken out of the state first: a matcher may assign values or define ligatures, Perl
    // Document.pm:1174 `lookupValue`; rhai-bindings/math_ligature_matcher_defines_one.tex)
    let mut matchers = state::with_value("MATH_LIGATURES", |value| match value {
      Some(Stored::VecDequeStored(ligatures)) => ligatures
        .iter()
        .filter_map(|stored| match stored {
          Stored::Ligature(ligature) => ligature.matcher.clone(),
          _ => None,
        })
        .collect(),
      _ => Vec::new(),
    });
    // Apply the first that matches, drop it, and repeat until all the remaining ones fail (Perl Document.pm:1176-1183).
    while let Some(at) = self.first_math_ligature_match(node, &matchers)? {
      matchers.remove(at);
    }
    Ok(())
  }

  fn first_math_ligature_match(
    &mut self,
    node: &mut Node,
    matchers: &[LigatureMatcher],
  ) -> Result<Option<usize>> {
    for (at, matcher) in matchers.iter().enumerate() {
      if self.apply_math_ligature(node, matcher)? {
        return Ok(Some(at));
      }
    }
    Ok(None)
  }

  /// Apply ligature operation to `node`, presumed the last insertion into it's parent(?)
  fn apply_math_ligature(&mut self, node: &mut Node, matcher: &LigatureMatcher) -> Result<bool> {
    if let Some((nmatched, newstring, attr)) = matcher(self, node)? {
      let mut boxes = VecDeque::new();
      boxes.push_front(self.get_node_box(node).unwrap());
      node.get_first_child().unwrap().set_content(&newstring)?;
      // `nmatched - 1` (usize) underflows to usize::MAX if a matcher returns a
      // zero-length match, spinning `get_prev_sibling().unwrap()` until it
      // panics. Saturate: a 0/1-length match removes no prior siblings.
      // Perl Document.pm:1194-1199: a comment the matcher stepped over (and counted) stays.
      // Guard: `perfect_kernel_batch56::letters_ligature_joins_across_a_comment`.
      let mut prev = node.clone();
      for _idx in 0..nmatched.saturating_sub(1) {
        // The matcher can OVER-report nmatched past the actual sibling count
        // (the mirror of the zero-length underflow above) — stop instead of
        // panicking on the unwrap (PR_READINESS must-fix 5).
        let Some(remove) = prev.get_prev_sibling() else {
          Error!(
            "unexpected",
            "ligature",
            "Math ligature matched more siblings than exist; truncating the merge"
          );
          break;
        };
        if let Some(b) = self.get_node_box(&remove) {
          boxes.push_front(b);
        }
        // The merged token's box is taken out of no enclosing box: it lives on
        // in `node`'s composite box below. Perl's `removeNode` here
        // (Document.pm:1199) runs `removeNodeBox` on the token's parent, which
        // takes the `2` and `.` of a `2.414` out of an aligned cell's box
        // list, whose reversion is the cell Math's `tex` (Perl:
        // `tex="\displaystyle=414\times 0^{-3}"`; KNOWN_PERL_ERRORS #272).
        // Witnesses 2605.02288, 2605.00812; guard
        // `node_box_append::math_ligatures_keep_their_boxes`.
        if remove.get_type() == Some(NodeType::CommentNode) {
          prev = remove;
        } else {
          self.remove_node_keeping_box(remove);
        }
      }
      // This fragment replaces the node's box by the composite boxes it replaces
      // HOWEVER, this gets things out of sync because parent lists of boxes still
      // have the old ones.  Unless we could recursively replace all of them, we'd better skip
      // it(??)
      if boxes.len() > 1 {
        // TODO: Cloning boxes is BAD. What is a better model?
        let mut list = List::new(boxes.into_iter().collect::<Vec<_>>());
        list.mode = Some(TexMode::Math);
        self.set_node_box(node, list.into());
      }
      for (key, value_opt) in attr.sorted_each() {
        if let Some(value) = value_opt {
          node.set_attribute(key, value)?;
        } else {
          node.remove_attribute(key)?;
        }
      }
      Ok(true)
    } else {
      Ok(false)
    }
  }

  /// Note that a box has been absorbed creating `node`;
  /// This does book keeping so that we can return the sequence of nodes
  /// that were added by absorbing material.
  pub fn record_constructed_node(&mut self, node: &Node) {
    // if ((defined $LaTeXML::RECORDING_CONSTRUCTION)    // If we're recording!
    let should_push = match self.constructed_nodes.last() {
      // and this node isn't already recorded
      None => true,
      Some(last_node) => last_node != node,
    };
    if should_push {
      self.constructed_nodes.push(node.clone());
    }
  }

  pub fn filter_deletions(&self, nodes: Vec<Node>) -> Vec<Node> {
    // This test seems to successfully determine inclusion,
    // without requiring the (dangerous? & dubious?) unbindNode to be used.
    match self.document.get_root_element() {
      Some(root) => nodes
        .into_iter()
        .filter(|node| xml::is_descendant_or_self(node, &root))
        .collect(),
      _ => Vec::new(),
    }
  }

  /// Given a list of nodes such as from ->absorb,
  /// filter out all the nodes that are children of other nodes in the list.
  pub fn filter_children(&self, mut nodes: Vec<Node>) -> Vec<Node> {
    if nodes.is_empty() {
      Vec::new()
    } else {
      let mut new = vec![nodes.remove(0)];
      for node in nodes {
        if new
          .iter()
          .all(|other| !xml::is_descendant_or_self(&node, other))
        {
          new.push(node)
        }
      }
      new
    }
  }

  //**********************************************************************
  // Low level internal interface

  /// Return a string indicating the path to the current insertion point in the document.
  /// if $levels is defined, show only that many levels
  pub fn get_insertion_context(&self, levels_opt: Option<usize>) -> Result<String> {
    let mut levels = match levels_opt {
      None => {
        // Default depth is based on verbosity
        if state::current_verbosity() <= 1 {
          Some(5)
        } else {
          None
        }
      },
      Some(t) => Some(t),
    };
    let mut node = self.node.clone();
    let node_type = node.get_type();
    if node_type != Some(NodeType::TextNode)
      && node_type != Some(NodeType::ElementNode)
      && node_type != Some(NodeType::DocumentNode)
    {
      let message = s!(
        "Insertion point is not an element, document or text: {:?}",
        self.document.node_to_string(&node)
      );
      Error!("internal", "context", message);
      return Ok(String::new());
    }
    // Build a context path like "<ltx:document><ltx:section><ltx:p>" by walking
    // ancestors and prepending each element's qname. Mirrors Perl's
    // `Stringify($node)` chain with a depth cap from `levels_opt`.
    //
    // Cap each qname at 80 chars. Pathological inputs (e.g. xy-pic
    // emitting unparsed `\fontdimen 17 \cmr10 at NNsp` strings that
    // become element names through a sequence of recovery errors)
    // can produce multi-MB qnames; walking 5+ ancestors and
    // `format!`-ing each yields a 3.25 GB allocation request that
    // OOM-kills the worker. Truncating preserves the diagnostic
    // signal ("first 80 chars + …") without the unbounded growth.
    // Witness papers: math0203082, math0402448 (R35.B, sandbox).
    const QNAME_CAP: usize = 80;
    let truncate_qname = |qname: &str| -> String {
      if qname.len() <= QNAME_CAP {
        qname.to_string()
      } else {
        let mut s: String = qname.chars().take(QNAME_CAP).collect();
        s.push('…');
        s
      }
    };
    let qn_for = |n: &Node| -> String {
      match n.get_type() {
        Some(NodeType::ElementNode) => {
          with_node_qname(n, |qname| format!("<{}>", truncate_qname(qname)))
        },
        Some(NodeType::TextNode) => "#text".to_string(),
        Some(NodeType::DocumentNode) => "#document".to_string(),
        _ => "?".to_string(),
      }
    };
    let mut path = qn_for(&node);
    while let Some(parent_node) = node.get_parent() {
      node = parent_node;
      if let Some(levels_val) = levels {
        levels = Some(levels_val - 1);
        if levels_val <= 1 {
          path = format!("...{path}");
          break;
        }
      }
      path = format!("{}{}", qn_for(&node), path);
    }
    Ok(path)
  }

  /// Find the node where an element with qualified name `qname` can be inserted.
  /// This will move up the tree (closing auto-closable elements),
  /// or down (inserting auto-openable elements), as needed.
  pub fn find_insertion_point(
    &mut self,
    qname: &str,
    has_opened_opt: Option<SymStr>,
  ) -> Result<Node> {
    let qsym = arena::pin(qname);
    self.find_insertion_point_qsym(qsym, has_opened_opt)
  }

  pub fn find_insertion_point_qsym(
    &mut self,
    qsym: SymStr,
    has_opened_opt: Option<SymStr>,
  ) -> Result<Node> {
    self.find_insertion_point_in(qsym, has_opened_opt, false)
  }

  /// Sets the insertion point where TeX sets `qname` in place, inside its container: a wrap float in a box (a
  /// footnote, a `\parbox`, a cell; wrapfig.sty:104-107 `\ifinner`). These are [`Self::find_insertion_point`]'s routes,
  /// with the `ltx:inline-logical-block` bridge of a theorem (OXIDIZED_DESIGN_DIVERGENCES #689) open to it in a
  /// container that holds no Para.class (a note), so that a closing float marker (`^^`) then finds it held where it
  /// stands. Not in a frontmatter container (#689's exclusion): there the point stays and the marker floats it out
  /// (OXIDIZED_DESIGN_DIVERGENCES #1254).
  pub fn set_in_place(&mut self, qname: &str) -> Result<()> {
    if !outside_frontmatter_container(&self.node) {
      return Ok(());
    }
    let point = self.find_insertion_point_in(arena::pin(qname), None, true)?;
    self.set_node(&point);
    Ok(())
  }

  /// [`Self::find_insertion_point_qsym`]; `in_place`: for [`Self::set_in_place`].
  fn find_insertion_point_in(
    &mut self,
    qsym: SymStr,
    has_opened_opt: Option<SymStr>,
    in_place: bool,
  ) -> Result<Node> {
    self.close_text_internal()?; // Close any current text node.
    let cur_qname = get_node_qname(&self.node);
    // If `qname` is allowed at the current point, we're done (a display unit at a quote's run-in block goes on to
    // close the quote, `holds_in_quote_block`).
    if can_contain_qsym(cur_qname, qsym) && holds_in_quote_block(&self.node, qsym) {
      return Ok(self.node.clone());
    // Else, if we can create an intermediate node that accepts $qname, we'll do
    // that.
    } else if let Some(inter) = can_contain_indirect(cur_qname, qsym)
      && (inter != qsym)
      && (inter != cur_qname)
    {
      // TODO: can we avoid the clone here? there is a mutability conflict...
      let node_font = self.get_node_font(&self.node).clone();
      // TODO: avoid this clone?
      let inter_string = arena::to_string(inter);
      self.open_element(
        &inter_string,
        Some(string_map!("_autoopened" => "true")),
        Some(&node_font),
      )?;
      // And retry insertion (should work now).
      return self.find_insertion_point_in(qsym, Some(inter), in_place);
    }
    if let Some(has_opened) = has_opened_opt {
      // out of options if already inside an auto-open chain
      let message: String =
        arena::with2(has_opened, cur_qname, |has_opened_str, cur_qname_str| {
          Ok::<String, Error>(format!(
            "failed auto-open through <{}> at inadmissible <{}>. Currently in {}",
            has_opened_str,
            cur_qname_str,
            self.get_insertion_context(None)?
          ))
        })?;
      Error!("malformed", arena::to_string(qsym), message);
      Ok(self.node.clone()) // But we'll do it anyway, unless Error => Fatal.
    } else {
      // Now we're getting more desparate...
      // Check if we can auto close some nodes, and _then_ insert the `qname`.
      let mut node = self.node.clone();
      let mut close_to = None;
      while (node.get_type() != Some(NodeType::DocumentNode)) && can_auto_close(&node) {
        let parent_opt = node.get_parent();
        let parent_name = match parent_opt {
          None => pin!(""),
          Some(ref p) => get_node_qname(p),
        };
        if sym_can_contain_somehow(parent_name, qsym).is_some()
          && parent_opt
            .as_ref()
            .is_none_or(|p| holds_in_quote_block(p, qsym))
        {
          close_to = Some(node);
          break;
        }
        // A sectioning unit nested in an unlabelled list item (a margin list's `\item[]`, which opens no inline
        // sectional block; an error below) is CLOSED by the next sectioning unit, which becomes its sibling inside the
        // item — latex.ltx's `\@startsection` ends the previous heading's scope but not the list (2201.06926; Perl
        // nests Y inside X with a second error). OD #189. Guard
        // `perfect_kernel_batch64::section_in_margin_list_keeps_bibliography`.
        if is_lenient_sectioning_unit(qsym)
          && is_lenient_sectioning_unit(get_node_qname(&node))
          && parent_name == pin!("ltx:item")
        {
          close_to = Some(node);
          break;
        }
        node = match parent_opt {
          Some(p) => p,
          None => break,
        };
      }
      if let Some(close_to_node) = close_to {
        self.close_node_internal(&close_to_node)?; // Close the auto closeable nodes.
        self.find_insertion_point_in(qsym, None, in_place) // Then retry, possibly w/auto open's
      } else if is_quote_closing_unit(qsym) && self.close_quotes_blocking(&[qsym])? {
        // A display sectioning unit in a `{quote}`, `{quotation}` or `{verse}` closed it (`close_quotes_blocking`).
        self.find_insertion_point_in(qsym, None, in_place)
      } else {
        // Cascading-rejection suppression (2026-05-01): when a math leaf
        // element (`<ltx:XMTok>`) tries to insert into a text-mode
        // container (`<ltx:p>`/`<ltx:text>`), it's almost always a
        // cascade from a previously-rejected math wrapper (XMApp /
        // XMDual) — Perl emits the wrapper's rejection error but
        // doesn't continue to log per-child cascade errors. Mirror
        // that to drop the redundant noise. The Δ=2 witnesses are
        // hep-th0101146 (`$$ ... \end{equation}` mismatch) and
        // nlin0211024 (`${\mbox M}^{...}$$` inside `\begin{center}`).
        // We still return self.node.clone() so the caller proceeds
        // (the XMTok still gets inserted illegally, but the schema
        // validator will reject the whole math construct on
        // serialization anyway — the noise was purely diagnostic).
        let qsym_str = arena::to_string(qsym);
        let cur_str = arena::to_string(cur_qname);
        let is_math_leaf = qsym_str == "ltx:XMTok" || qsym_str == "ltx:XMArg";
        // `ltx:emph` added 2026-05-01 after math0010241 triage:
        // 13 XMTok-in-emph + 1 (Building line) cascade noise drops
        // Rust from 33 → 19, exact parity with Perl=19.
        let is_text_container =
          cur_str == "ltx:p" || cur_str == "ltx:text" || cur_str == "ltx:emph";
        if is_math_leaf && is_text_container {
          // Cascading rejection — skip the error log (Perl-faithful).
          return Ok(self.node.clone());
        }
        // Sectioning-unit-in-frontmatter leniency (Perl-faithful). A
        // `\paragraph{Keywords.}` / `\paragraph{MSC.}` inside an `abstract`
        // (a common author idiom) produces `<ltx:paragraph>` inside
        // `<ltx:abstract>`. The RNG `abstract_model = Block.model` excludes
        // sectioning units, but Perl's builder inserts it WITHOUT erroring
        // (Perl 0 / Rust 2 on 2311.06870) — its output literally nests
        // `<ltx:paragraph inlist="toc">` in `<ltx:abstract>`. Mirror that
        // build-leniency for the narrow sectioning-into-frontmatter case so
        // we don't out-strict Perl. Same `return self.node` "insert anyway"
        // mechanism as the math-leaf cascade above.
        // A sectioning unit inside a list item or a float body is not lenient here: it opens an
        // `ltx:inline-sectional-block` (the bridges below; rulings 2026-10-06, 2026-10-09; OD #189).
        let is_sectioning_unit = is_lenient_sectioning_unit(qsym);
        // A display unit after a run-in `\paragraph` in an abstract ends that paragraph, as `\@startsection` does, and
        // opens the abstract's block below.
        if is_sectioning_unit
          && !arena::with(qsym, is_run_in_unit_name)
          && let Some(run_in) = run_in_unit_in_abstract(&self.node)
        {
          self.close_node_internal(&run_in)?;
          return self.find_insertion_point_in(qsym, None, in_place);
        }
        // Container is either a frontmatter block (abstract/acknowledgements,
        // Block.model — no sectioning units) OR another sectioning unit that
        // can't hold it (a 2nd `\paragraph` nests inside the 1st when the
        // enclosing abstract can't auto-close to a section level). Perl's
        // builder produces exactly this nested `<ltx:paragraph><ltx:paragraph>`
        // shape inside `<ltx:abstract>` without erroring (2311.06870: Perl 0).
        // A display unit (`\section`..`\subsubsection`) meeting the abstract itself opens a block instead (the bridges).
        let is_lenient_container = (cur_str == "ltx:abstract"
          && arena::with(qsym, is_run_in_unit_name))
          || cur_str == "ltx:acknowledgements"
          || cur_str == "ltx:paragraph"
          || cur_str == "ltx:subparagraph";
        if is_sectioning_unit && is_lenient_container {
          return Ok(self.node.clone());
        }
        // Auto-open bridges — ONE rule, tex.web has none: when a child cannot
        // go here, cannot be reached by any autoOpen path of the model
        // (Perl Document.pm:974-1010 `computeIndirectModel`) and the current
        // element cannot autoClose, open the container chain that the model
        // says would hold it, marked `_autoopened`/`_autoclose` so it closes
        // with what it wraps. Perl shares every one of these errors (its only
        // autoOpen tags are the model's); the bridges are the documented
        // surpasses, one table row each, in precedence order:
        //
        //   Math: a math node arriving in an INLINE-model element opened
        //   while in math mode — `\hyperref[l]{b}`/`\glsdisp{k}{k}` whose
        //   content is math (glosmathtools.sty:74 `\ensuremath{\glsdisp…}`;
        //   `<ltx:XMTok> isn't allowed in <ltx:glossaryref>`,
        //   sample_glosmathtools ×2 53 errors; Perl TeX_Math.pool:42 autoOpens
        //   only XMText). Wrapper = inline `ltx:Math`/`ltx:XMath`, the shape
        //   `\text{$k$}` already has. Guard:
        //   `perfect_kernel_batch54::math_content_in_a_ref_gets_an_inline_math`.
        //
        //   inline-block: block content in an inline container that cannot
        //   auto-close — a `{lstlisting}` in an `l`/`c`/`r` tabular cell or a
        //   `{tabbing}` field (engtlc, lexref, expex-glossonly: `<ltx:listing>
        //   isn't allowed in <ltx:td>`) — takes the shape the `p{}` column
        //   already gives cell blocks (`insert_block`). Only when every direct,
        //   auto-open and auto-close route above is exhausted, so a display
        //   equation in a paragraph still closes the `ltx:p` (Document.pm:1008;
        //   making `inline-block` an autoOpen tag globally would wrap
        //   equations instead of closing paragraphs). PLANS P37. Guard:
        //   `perfect_kernel_batch54::listing_in_a_tabular_cell_gets_an_inline_block`.
        //
        //   foreignObject: block content inside an SVG group — a TikZ node
        //   whose text holds a `\verb` or a paragraph (makeshape 22, optikz
        //   46: `<ltx:p> isn't allowed in <svg:g>`) — takes `svg:foreignObject`,
        //   whose model is Flow (LaTeXML-misc.rnc `SVG.foreignObject.content`),
        //   the same shape `\lxSVG@includegraphics` uses for non-SVG content
        //   (pgfsys-latexml.def.ltxml:202 absorbs the node box into the group
        //   directly). OXIDIZED_DESIGN #186, PLANS P37 (svg half). Guard:
        //   `perfect_kernel_batch54::verbatim_in_a_tikz_node_gets_a_foreign_object`.
        //
        //   itemize: a list item stranded outside its list — `\item` digested
        //   inside a box whose body `insert_block` captures (`\parbox`/
        //   `minipage`/`\vbox` inside a list item: tikz-ext-manual's
        //   `{arrowtip}` puts `\tipCompat`'s `\item` in a `minipage` inside a
        //   `\pgfmanualentryheadline` item; `<ltx:item> isn't allowed in
        //   <ltx:_CaptureBlock_>`). The item is still the enclosing list's
        //   `\@item` (latex.ltx's `\@parboxrestore` resets no list bindings),
        //   and pdflatex typesets it as a labelled paragraph inside the box;
        //   only `ltx:item` is autoOpen (latex_constructs.pool.ltxml:1277), so
        //   `computeIndirectModel` has no `_CaptureBlock_`→`item` route.
        //   Wrapper = the shape LaTeX gives an item outside its list, an
        //   `ltx:itemize`; an item in an inline `\fbox` still reports. Guard:
        //   `perfect_kernel_batch56::item_in_a_captured_box_gets_an_itemize`.
        //
        // A row applies when its own predicate holds, the current element can
        // hold the chain's first wrapper and the chain's last wrapper can hold
        // the child (both by the model, never by name).
        struct AutoOpenBridge {
          /// The wrapper chain, outermost first.
          chain:    &'static [&'static str],
          /// The row's own predicate on (current element, arriving child).
          applies:  fn(cur: &str, qsym: &str) -> bool,
          /// Extra attributes on the outermost wrapper.
          attrs:    &'static [(&'static str, &'static str)],
          /// The row's predicate on the current node itself.
          holder:   fn(node: &Node) -> bool,
          /// Whether the auto-closable elements around the current point close first, up to the outermost one whose
          /// parent holds the wrapper (the paragraph a `\trivlist` ends, latex.ltx `\@trivlist`'s `\par`).
          close_up: bool,
          /// Whether the row also takes an element a binding sets in place (`set_in_place`: a wrap float in a box).
          in_place: bool,
        }
        const AUTO_OPEN_BRIDGES: &[AutoOpenBridge] = &[
          AutoOpenBridge {
            chain:    &["ltx:Math", "ltx:XMath"],
            applies:  |_cur, qsym| qsym.starts_with("ltx:XM"),
            attrs:    &[("mode", "inline")],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          AutoOpenBridge {
            chain:    &["ltx:inline-block"],
            applies:  |_cur, qsym| qsym != "ltx:inline-block",
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          AutoOpenBridge {
            chain:    &["svg:foreignObject"],
            applies:  |cur, qsym| cur.starts_with("svg:") && qsym != "svg:foreignObject",
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          AutoOpenBridge {
            chain:    &["ltx:itemize"],
            applies:  |_cur, qsym| qsym == "ltx:item",
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          // A sectioning unit in a float body (`\section` in a `figure`, `\subsection` in a `table`; 38 2609 papers,
          // 117 errors) opens an `ltx:inline-sectional-block` there: the heading keeps its number in the sequence,
          // its id and its labels, as the PDF prints it, and the float stays whole (user ruling 2026-10-06,
          // OXIDIZED_DESIGN_DIVERGENCES #189). The float's own id is fixed before the unit steps the counters it is
          // made within (`pin_float_id_before_its_sectioning`).
          AutoOpenBridge {
            chain:    &["ltx:inline-sectional-block"],
            applies:  |cur, qsym| {
              matches!(cur, "ltx:figure" | "ltx:table" | "ltx:float")
                && is_sectioning_unit_name(qsym)
            },
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          // …and a display unit meeting an abstract or keywords from a group in it (`{\bfseries\section*{Abstract}}`,
          // IEEEtran's shape; it does not end them, `heading_in_abstract.rs`): the block a `{center}` there gets
          // (2509.16361). A run-in `\paragraph` goes in an abstract as it is (above, 2311.06870). OD #189.
          AutoOpenBridge {
            chain:    &["ltx:inline-sectional-block"],
            applies:  |cur, qsym| {
              matches!(cur, "ltx:abstract" | "ltx:keywords")
                && is_sectioning_unit_name(qsym)
                && !is_run_in_unit_name(qsym)
            },
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          // …and in a list item (an itemize, enumerate or description item, nested or not; 2304.10050, 2312.11556,
          // 2406.02069, 2411.15124, 2412.04099, 2501.07868, 2501.07938, 2511.00839; the TeX Live manuals ddphonism,
          // phonrule, prerex, pdfmarginpar) the same block, in a paragraph of the
          // item, since an item holds paragraphs only (LaTeXML-block.rnc:257 `item_model = tags?, Para.model`): the
          // list stays one list, a later `\item` or the list's end closes the block, and a second heading in the item
          // is the first's sibling in it (user ruling 2026-10-09, OXIDIZED_DESIGN_DIVERGENCES #189). Only a labelled
          // item: an unlabelled `\item[]` is a margin list's (`changemargin`, `\list{}{…}\item[]`, a whole paper in it:
          // 2201.06926, 2505.05767), no list but a margin, whose sections nest as Perl's do, its back matter in the last
          // of them — the block would leave the appendix, acknowledgements and bibliography no place. An item's id is
          // made when it is digested, before the heading steps any counter. Guards
          // `perfect_kernel_batch54::{sectioning_unit_inside_item_or_figure_opens_a_block,
          // next_sectioning_unit_in_an_item_is_a_sibling}`.
          AutoOpenBridge {
            chain:    &["ltx:para", "ltx:inline-sectional-block"],
            applies:  |cur, qsym| cur == "ltx:item" && is_sectioning_unit_name(qsym),
            attrs:    &[],
            holder:   item_has_label,
            close_up: false,
            in_place: false,
          },
          // …and a run-in `\paragraph` or `\subparagraph` in a `{quote}`, `{quotation}` or `{verse}`: pdflatex sets
          // the heading and the text after it, up to the environment's end, inside the quote's `\list` margins
          // (article.cls:389-408, `quote` = `\list{}{\rightmargin\leftmargin}\item\relax`), and the quote holds the
          // block directly (LaTeXML-block.rnc `quote_model` takes `Misc.class`); the quote's end closes it, and a later
          // display unit in the same quote closes the quote (`close_quotes_blocking` above). The display units
          // `\part`..`\subsubsection` open no block (`is_quote_closing_unit`; `\begin{quotation}\section*{}` around a
          // title page's abstract, 0712.1985). Main-session ruling 2026-10-17, OXIDIZED_DESIGN_DIVERGENCES #678;
          // witnesses 2607.27159 2505.18677 2305.11603 1809.03802 2208.14587. Guards `perfect_kernel_batch69a::{
          // paragraph_in_a_quote_stays_in_it, section_after_a_paragraph_in_a_quote_closes_it}`.
          AutoOpenBridge {
            chain:    &["ltx:inline-sectional-block"],
            applies:  |cur, qsym| cur == "ltx:quote" && is_run_in_unit_name(qsym),
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          AutoOpenBridge {
            chain:    &["ltx:item", "ltx:para"],
            applies:  |cur, qsym| cur == qsym,
            attrs:    &[],
            holder:   |_| true,
            close_up: false,
            in_place: false,
          },
          // A theorem, a proof or a table of contents written inside a container whose model holds no Para.class (a
          // `{quote}`, a `\footnote`'s `ltx:note`, a `{wrapfigure}`, a font or color group's `ltx:text`, a tabular
          // cell): pdflatex sets it there, inside the container's own box, so it opens an `ltx:inline-logical-block`
          // (Misc.class, model Para.model: LaTeXML-para.rnc:77-90), the wrapper `\marginpar` already gives its note
          // body (sect09.rs `\lx@marginpar`) — the content stays in place and the schema is unchanged (main-session
          // ruling P1 2026-10-17; OXIDIZED_DESIGN #271 keeps the quote model as it is). The `\trivlist` that starts a
          // theorem ends the paragraph it meets (latex.ltx `\@trivlist`'s `\par`), so the auto-closable elements around
          // the point (the `ltx:p`, a font switch's `ltx:text`) close first, up to the outermost whose parent holds
          // the wrapper; a container that cannot auto-close (the note, a constructor's `ltx:text`) keeps it inside.
          // Perl shares every one of these errors (same schema, no such autoOpen). Not inside a frontmatter
          // container (`ltx:abstract`, `ltx:acknowledgements`, `ltx:keywords`, `ltx:classification`, `ltx:creator`, or
          // anything in one): there the "isn't allowed" Error stands, as in Perl (main-session ruling 2026-10-17), but
          // a theorem or proof in an abstract is dissolved into it (below, `dissolve_theorem_in_abstract`); a kernel
          // table of contents there goes after the container instead (`float_out_of_frontmatter`, OD #753).
          // Witnesses 2406.11811, 2103.03402, 0806.0214, 2602.15784, 2301.10544, 1410.7242 (theorem in a quote),
          // 1412.2039, math0603642 (TOC in a quote), 2507.09788, 2307.10959, 2308.06338, 2410.15097, 0804.3724,
          // math0612590 (theorem in a footnote), 1310.0491 (an ltx:text). Guards
          // `perfect_kernel_batch69c::{para_level_block_in_quote_opens_an_inline_logical_block,
          // para_level_block_in_note_and_wrapfigure_opens_an_inline_logical_block}`; OXIDIZED_DESIGN_DIVERGENCES #689.
          AutoOpenBridge {
            chain:    &["ltx:inline-logical-block"],
            applies:  |_cur, qsym| matches!(qsym, "ltx:theorem" | "ltx:proof" | "ltx:TOC"),
            attrs:    &[],
            holder:   outside_frontmatter_container,
            close_up: true,
            in_place: true,
          },
        ];
        for bridge in AUTO_OPEN_BRIDGES {
          let first = arena::pin(bridge.chain[0]);
          let last = arena::pin(bridge.chain[bridge.chain.len() - 1]);
          let applies = (arena::with2(cur_qname, qsym, |cur, q| (bridge.applies)(cur, q))
            || (in_place && bridge.in_place))
            && (bridge.holder)(&self.node);
          if applies && bridge.close_up && can_contain_qsym(last, qsym) {
            let mut node = self.node.clone();
            let mut close_to = None;
            while node.get_type() == Some(NodeType::ElementNode) && can_auto_close(&node) {
              let Some(parent) = node.get_parent() else {
                break;
              };
              if parent.get_type() == Some(NodeType::ElementNode)
                && can_contain_qsym(get_node_qname(&parent), first)
              {
                close_to = Some(node);
              }
              node = parent;
            }
            if let Some(close_to_node) = close_to {
              self.close_node_internal(&close_to_node)?;
            }
          }
          let cur_qname = get_node_qname(&self.node);
          if applies && can_contain_qsym(cur_qname, first) && can_contain_qsym(last, qsym) {
            let node_font = self.get_node_font(&self.node).clone();
            for (i, wrapper) in bridge.chain.iter().enumerate() {
              let mut attrs = string_map!("_autoopened" => "true", "_autoclose" => "true");
              if i == 0 {
                for (k, v) in bridge.attrs {
                  attrs.insert((*k).to_string(), (*v).to_string());
                }
              }
              self.open_element(wrapper, Some(attrs), Some(&node_font))?;
            }
            return self.find_insertion_point_in(qsym, Some(last), in_place);
          }
        }
        // A theorem or proof in an abstract (Block.model: no Para.class) goes in as it is, closing the paragraph it
        // meets as `\@trivlist` does; at its close it is dissolved into the abstract (`dissolve_theorem_in_abstract`).
        if arena::with(qsym, |q| matches!(q, "ltx:theorem" | "ltx:proof"))
          && within_abstract(&self.node)
        {
          let mut node = self.node.clone();
          let mut close_to = None;
          while node.get_type() == Some(NodeType::ElementNode) && can_auto_close(&node) {
            close_to = Some(node.clone());
            let Some(parent) = node.get_parent() else {
              break;
            };
            node = parent;
          }
          if let Some(close_to_node) = close_to {
            self.close_node_internal(&close_to_node)?;
          }
          return Ok(self.node.clone());
        }
        // Didn't find a legit place.
        // Perl Document.pm:1008-1010: "<qname> isn't allowed in <cur_qname>"
        // (a bare qname for #PCDATA), with "Currently in <insertion
        // context>" as a SEPARATE Error detail — NOT a Rust backtrace
        // (`disabled backtrace`) merged into the user-facing message.
        let message = arena::with2(cur_qname, qsym, |cur_qname_str, qname| {
          let qname_disp = if qname == "#PCDATA" {
            qname.to_string()
          } else {
            s!("<{}>", qname)
          };
          s!("{} isn't allowed in <{}>", qname_disp, cur_qname_str)
        });
        let context = s!("Currently in {}", self.get_insertion_context(None)?);
        Error!("malformed", arena::to_string(qsym), message, context);

        // But we'll do it anyway, unless Error => Fatal.
        Ok(self.node.clone())
      }
    }
  }

  fn get_insertion_candidates(&self, node: &Node) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    // Check the current element FIRST, then build list of candidates.
    let first = if node.get_type() == Some(NodeType::TextNode) {
      Cow::Owned(node.get_parent().unwrap())
    } else {
      Cow::Borrowed(node)
    };
    let is_capture = name_is(&first, "_Capture_");

    if first.get_type() != Some(NodeType::DocumentNode) && !is_capture {
      nodes.push(first.clone().into_owned());
    }

    // Collect previous siblings, if node is a text node.
    let mut element_node_opt: Option<Cow<Node>> = if node.get_type() == Some(NodeType::TextNode) {
      let mut current_opt = Some(Cow::Borrowed(node));
      while let Some(current) = current_opt {
        current_opt = current.get_prev_sibling().map(Cow::Owned);
        if name_is(&current, "_Capture_") {
          nodes.extend(xml::element_nodes(&current));
        } else {
          nodes.push(current.into_owned());
        }
      }
      node.get_parent().map(Cow::Owned)
    } else {
      Some(Cow::Borrowed(node))
    };
    // Now collect (element) node & ancestors
    while let Some(element_node) = element_node_opt {
      element_node_opt = element_node.get_parent().map(Cow::Owned);
      let node_type = element_node.get_type();
      if node_type.is_none() || node_type == Some(NodeType::DocumentNode) {
        break;
      }
      if name_is(&element_node, "_Capture_") {
        nodes.extend(xml::element_nodes(&element_node));
      } else {
        nodes.push(element_node.into_owned());
      }
    }
    if is_capture {
      nodes.push(first.into_owned());
    }

    nodes
  }

  pub fn node_set_attribute(&mut self, key: &str, value: &str) -> Result<()> {
    if value.is_empty() {
      return Ok(()); // skip if empty
    }
    if key == "xml:id" {
      // If it's an ID attribute
      let recorded = self.record_id(value); // Do id book keeping

      // TODO: Need to improve Namespace ergonomics, also in rust-libxml
      // let node_ns = self
      //   .document
      //   .get_root_element()
      //   .unwrap()
      //   .get_namespace_declarations()
      //   .into_iter()
      //   .find(|ns| ns.get_href() == XML_NS)
      //   .unwrap_or_else(|| {
      //     node
      //       .get_namespace_declarations()
      //       .into_iter()
      //       .find(|ns| ns.get_href() == XML_NS)
      //       .unwrap_or_else(|| {
      //         Namespace::new(
      //           "xml",
      //           &XML_NS.to_string().clone(),
      //           &mut self.document.get_root_element().unwrap(),
      //         ).unwrap_or_else(|_| {
      //           panic!(
      //             "Could not set NS for {:?}\n\n at \n\n {:?}",
      //             self.document.node_to_string(node),
      //             self.document.to_string(true)
      //           )
      //         })
      //       })
      //   });

      self.node.set_attribute("xml:id", &recorded)?; // and bypass all ns stuff
    } else if !key.contains(':') {
      // No colon; no namespace (the common case!)
      // Ignore attributes not allowed by the model,
      // but accept "internal" attributes.
      let qname = get_node_qname(&self.node);
      if key.starts_with('_') || model::can_have_attribute(qname, arena::pin(key)) {
        self.node.set_attribute(key, value)?
      };
    } else {
      // Namespaced attributes: set directly for now.
      // TODO: proper namespace prefix resolution via model->decodeQName
      self.node.set_attribute(key, value)?;
      //     else {
      //       node.setAttributeNS($ns, "$prefix:$name" => $value); } }
      //   else {
      //     node.setAttribute($name => $value); } }
    } // redundant case...
    Ok(())
  }
  pub fn node_get_attribute(&mut self, name: &str) -> Option<String> {
    self.node.get_attribute(name)
  }
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Document surgery (?)
  // %%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // The following carry out DOM modification but NOT relative to any current
  // insertion point (eg self.node), but rather relative to nodes specified
  // in the arguments.

  /// Set any allowed attribute on a node, decoding the prefix, if any.
  /// Also records, and checks, any id attributes.
  /// \[xml:id and namespaced attributes are always allowed\]
  ///
  /// "Allowed" is the document model's call, so this is not a plain libxml
  /// write: an attribute the schema does not permit on `node` is dropped rather
  /// than emitted, which is what keeps a binding from producing a document that
  /// fails validation.
  pub fn set_attribute(&mut self, node: &mut Node, key: &str, value: &str) -> Result<()> {
    self.set_attribute_internal(node, key, value, false)
  }

  /// [`Document::set_attribute`] of an attribute COPIED from another tree ([`Document::append_tree`]): an empty
  /// value is kept on an element outside the ltx namespace, where it is data (HTML's `disabled=""`, `alt=""`;
  /// #1034, OXIDIZED_DESIGN_DIVERGENCES #1184). Perl's `setAttribute` drops every empty value (Document.pm:1381).
  fn set_copied_attribute(&mut self, node: &mut Node, key: &str, value: &str) -> Result<()> {
    let keep_empty = !node
      .as_readonly()
      .with_namespace_href(|href| href == Some(model::LTX_NAMESPACE));
    self.set_attribute_internal(node, key, value, keep_empty)
  }

  fn set_attribute_internal(
    &mut self,
    node: &mut Node,
    key: &str,
    value: &str,
    keep_empty: bool,
  ) -> Result<()> {
    // An empty id (`id` is this port's spelling of `xml:id`) is no id, and an `_` attribute is internal.
    let keep_empty = keep_empty && key != "xml:id" && key != "id" && !key.starts_with('_');
    // Sanitize BEFORE the empty check: a value of only invalid chars (e.g. a
    // lone NUL) must degrade to the skip path, not reach libxml. Without this
    // an interior NUL panics in libxml's `CString::new(value).unwrap()`
    // (node.rs:639) and aborts the whole conversion — witness `$a^^@b$`-class
    // stray NULs (BibTeX `\"u`-mangling) reaching the `tex=` reversion
    // attribute now that NUL's catcode is 12/OTHER like Perl. The text sinks
    // (`open_text_internal`/`open_math_text_internal`) already stripped NUL;
    // this attribute sink did not. PR #249 review P0-1.
    let value_sanitized = xml_sanitize(value);
    // `class` is a list of NMTOKENs (LaTeXML-common.rng:94) and `xml:id` an
    // XML Name (:120); the ONE emitter every writer funnels through
    // (`add_ss_values` too) makes them so — user ruling 2026-09-18, beyond
    // Perl, which emits listings' `ltx_lst_language_{TeX}_LaTeX` / `C++` /
    // an unexpanded `\lexer@cs`, raw `\lx@add@class` `@` names, fontawesome's
    // `fa-*`, and csvsimple-legacy's `\par` leaking into a class and an id
    // (33 manuals, 3,488 jing lines; 2 manuals, 1,231). A value that is
    // already valid is untouched.
    let value_sanitized: Cow<'_, str> = match key {
      "class" => Cow::Owned(nmtokens_clean(&value_sanitized)),
      "xml:id" if !is_xml_name(&value_sanitized) => {
        Cow::Owned(crate::common::cleaners::clean_id(&value_sanitized))
      },
      _ => value_sanitized,
    };
    let value: &str = &value_sanitized;
    if value.is_empty() && !keep_empty {
      return Ok(()); // skip if empty
    }
    // Normalise the key first, then run Perl's plain `setAttribute`
    // (`Core/Document.pm:1370-1386`): schema-check, then the LITERAL `xml:id`
    // test. The normalisation is needed because this port spells `xml:id` as a
    // bare `id` throughout its property/attribute maps -- the math parser,
    // `base_xmath`, alignment rows and `RefStepID`'s `#id` all do it, where
    // Perl's constructors always write `xml:id` out in full -- so a bare `id`
    // arriving here normally MEANS `xml:id`. The exception is that `id` is ALSO
    // a real attribute in the model: `LaTeXML-bib.rnc:335,353` declare
    // `attribute id { text }?` on `ltx:bib-identifier` and `ltx:bib-review`,
    // carrying the ISSN/DOI/MR identifier itself. Letting the alias apply
    // unconditionally rewrote those into invalid-NCName ids
    // (`xml:id="0010-3640,1097-0312"`) -- witness arXiv 2508.17585.
    let key = if key == "id" && !model::can_have_attribute(get_node_qname(node), arena::pin("id")) {
      "xml:id"
    } else {
      key
    };
    // Accept internal attributes (starting with _), namespaced (containing :), and model-allowed.
    if !key.starts_with('_') && !key.contains(':') {
      let qname = get_node_qname(node);
      if !model::can_have_attribute(qname, arena::pin(key)) {
        return Ok(()); // silently skip attributes not allowed by schema
      }
    }
    if key == "xml:id" {
      // record_id_with_node detects duplicates and returns a
      // deduplicated id when a DIFFERENT node already claims the
      // same id. Previously we discarded that return value and
      // wrote the original `value`, which meant libxml2 saw two
      // nodes with the same xml:id. The post-processing scan's
      // libxml2 idHash lookups then ran O(n²) on any document
      // with enough duplicates (see 1106.1389 / KNOWN_PERL_ERRORS
      // #13: 14 duplicate-id sites from \addtocounter{equation}{-1}
      // + \subequations inside a \newtheorem[equation] theorem).
      let deduped = self.record_id_with_node(value, node);
      node.set_attribute("xml:id", &deduped)?;
    } else if !key.contains(':') {
      // No colon; no namespace (the common case!)
      // Note: Full model validation (can_have_attribute) is done in node_set_attribute.
      // Here we just set the attribute, since the caller is responsible for filtering.
      node.set_attribute(key, value)?;
    } else {
      // Namespaced attribute (`prefix:local`). Mirror Perl
      // `Core/Document.pm::setAttribute`, whose `getDocumentNamespacePrefix($ns, 1)`
      // *promotes* the prefix's namespace to a document namespace on first use.
      // That lets finalize's `apply_document_namespace_declarations` declare
      // `xmlns:prefix` on the root, so the prefixed attribute resolves into its
      // namespace on serialization and the post XSLT can copy it (e.g.
      // `data:sourcepos` → `data-sourcepos`). Without the promotion a code-only
      // namespace (like `data`, used by `--source-map`) is emitted unbound and
      // dropped. General over any registered prefix — implements the decodeQName
      // TODO. (`aria`/schema namespaces are already document namespaces, so the
      // re-registration is an idempotent no-op for them.)
      if let Ok((Some(ns_uri), _local)) = model::decode_qname(key) {
        let prefix = key.split(':').next().unwrap_or("");
        model::register_document_namespace(prefix, Some(&ns_uri));
      }
      node.set_attribute(key, value)?;
    }
    // ... TODO: continue (see Perl)
    if notes::is_note_index_attr(key) && notes::is_ltx_note(node) {
      self.record_note(node);
    }
    Ok(())
  }

  pub fn add_ss_values(&mut self, node: &mut Node, key: &str, values_str: &str) -> Result<()> {
    // $values = $values->toAttribute if ref $values;
    if !values_str.is_empty() {
      // Skip if `empty'; but 0 is OK!
      let mut values: Vec<&str> = values_str.split_whitespace().collect();
      if let Some(oldvalues) = node.get_attribute(key) {
        // previous values?
        let mut old: Vec<&str> = oldvalues.split_whitespace().collect();
        for new in values {
          if old.iter().all(|v| *v != new) {
            old.push(new);
          }
        }
        old.sort_unstable();
        self.set_attribute(node, key, &old.join(" "))?;
      } else {
        values.sort_unstable();
        self.set_attribute(node, key, &values.join(" "))?;
      }
    }
    Ok(())
  }

  /// Add one or more CSS classes to a node, without disturbing the ones it
  /// already carries.
  ///
  /// `class` is treated as the space-separated set it is
  /// ([`add_ss_values`](Self::add_ss_values)), so several bindings can each
  /// contribute a class to the same element — which is why this exists rather
  /// than a plain `setAttribute("class", …)`, and what
  /// [`remove_ss_values`](Self::remove_ss_values) undoes.
  pub fn add_class(&mut self, node: &mut Node, class: &str) -> Result<()> {
    self.add_ss_values(node, "class", class)
  }

  /// Remove space-separated values from an attribute.
  /// Perl: sub removeSSValues (Document.pm lines 1423-1437)
  pub fn remove_ss_values(&mut self, node: &mut Node, key: &str, values: &str) {
    let to_remove: Vec<&str> = values.split_whitespace().collect();
    if to_remove.is_empty() {
      return;
    }
    if let Some(current) = node.get_attribute(key) {
      let updated: Vec<&str> = current
        .split_whitespace()
        .filter(|v| !to_remove.contains(v))
        .collect();
      if updated.is_empty() {
        let _ = node.remove_attribute(key);
      } else {
        let mut sorted = updated;
        sorted.sort_unstable();
        node
          .set_attribute(key, &sorted.join(" "))
          .unwrap_or_default();
      }
    }
  }

  /// Remove CSS class from element.
  /// Perl: sub removeClass (Document.pm lines 1439-1442)
  pub fn remove_class(&mut self, node: &mut Node, class: &str) {
    self.remove_ss_values(node, "class", class);
  }

  /// Float to a node that can accept the given attribute.
  /// Returns the previous node so it can be restored after setting the attribute.
  /// Perl: sub floatToAttribute (Document.pm lines 1080-1092)
  pub fn float_to_attribute(&mut self, key: &str) -> Option<Node> {
    let candidates = self.get_insertion_candidates(&self.node);
    for candidate in candidates {
      let qname_sym = get_node_qname(&candidate);
      if sym_can_have_attribute(qname_sym, arena::pin(key)) {
        let savenode = self.node.clone();
        self.set_node(&candidate);
        return Some(savenode);
      }
    }
    Warn!(
      "malformed",
      key,
      s!("No open node can get attribute '{}'", key)
    );
    None
  }

  /// Check if a node is currently open (i.e., is or contains the current node).
  /// Perl: sub isOpen (Document.pm lines 1998-2006)
  pub fn is_open(&self, node: &Node) -> bool {
    if *node == self.node {
      return true;
    }
    for child in node.get_child_nodes() {
      if self.is_open(&child) {
        return true;
      }
    }
    false
  }

  //**********************************************************************
  // Association of nodes and ids (xml:id)

  /// Records the association of the current Document `node` with the `id`,
  /// which should be the `xml:id` attribute of the `node`.
  /// Usually this association will be maintained by the methods
  /// that create nodes or set attributes.
  fn record_id(&mut self, id: &str) -> String {
    let needs_modify = if let Some(prev) = self.idstore.get(id) {
      // Whoops! Already assigned!!!
      // Can we recover?
      self.node != *prev
    } else {
      false
    };
    let final_id = if needs_modify {
      let badid = id.to_string();
      let new_id = self.modify_id(badid);
      Info!(
        "malformed",
        "id",
        s!("Duplicated attribute xml:id. Using id='{}'", new_id)
      );
      new_id
    } else {
      id.to_string()
    };
    self.idstore.insert(final_id.clone(), self.node.clone());
    id_index::note_named(&self.node);
    final_id
  }

  /// Records the association of the given `node` with the `id`,
  /// which should be the `xml:id` attribute of the `node`.
  /// Usually this association will be maintained by the methods
  /// that create nodes or set attributes.
  fn record_id_with_node(&mut self, id: &str, node: &Node) -> String {
    let prev_opt = if let Some(prev) = self.idstore.get(id) {
      // Whoops! Already assigned!!!
      // Can we recover? Only conflict if a DIFFERENT node already has this id.
      if node != prev {
        Some(prev.clone())
      } else {
        None
      }
    } else {
      None
    };
    // The spilled half: an id that left the idstore with a spilled fragment
    // is just as taken (its node is on disk, not in the tree).
    let spilled_collision = prev_opt.is_none() && self.spilled_ids.contains(id);
    let final_id = if spilled_collision {
      let new_id = self.modify_id(id.to_owned());
      Debug!(
        "malformed",
        "id",
        s!(
          "Duplicated attribute xml:id. Using id='{}' on <{}> id='{}' already set on a disk-staged fragment",
          new_id,
          arena::to_string(get_node_qname(node)),
          id
        )
      );
      new_id
    } else if let Some(prev) = prev_opt {
      let badid = id;
      let new_id = self.modify_id(id.to_owned());
      // Concise node descriptions, mirroring Perl `Stringify($node)`
      // (Common/Object.pm L40-49: `<tag attrs…>` with no child
      // serialization). Rust previously dumped the FULL node via
      // `node_to_string`, which (a) diverged from Perl's concise form and
      // (b) spilled child TEXT into the log — e.g. a figure caption
      // beginning "Error bars are the standard deviations…" then appears as
      // a line starting "Error" and is mis-counted as an error by
      // text-grep error sweeps (false positive on 2009.01426, which has
      // ZERO real errors). Use just the qname (+ the relevant id), which is
      // what an id-dedup diagnostic actually needs.
      let message = s!(
        "Duplicated attribute xml:id. Using id='{}' on <{}> id='{}' already set on <{}>",
        new_id,
        arena::to_string(get_node_qname(node)),
        badid,
        arena::to_string(get_node_qname(&prev))
      );
      // Perl-faithful (Document.pm L1454): Info-level. The id-counter
      // collision is the dedup-recovery path (`modify_id` appends
      // suffix), not silent corruption. The earlier Error-level
      // promotion was motivated by 1410.8171 (Sárkány PRA), but root-
      // cause investigation showed the empty-S3+ rendering there was
      // the siunitx ExplodeText! tokenization bug (fixed by
      // fc2aae7266), not the dedup recovery. After that fix, the
      // residual dedup events on the canvas are SHARED with Perl —
      // the in-tree test fixture tests/math/declare.xml itself bakes
      // in the `xml:id="S1.Ex1.m1.2a"` dedup result, confirming
      // Perl produces the same behavior. Downstream broken XMRefs
      // (post-dedup) emit Warning:expected:node "No node found with
      // id=…" which already surfaces the consequence at the appro-
      // priate severity. Math-parser hygiene fix (preventing the
      // collision in the first place) is tracked separately.
      Debug!("malformed", "id", message);
      new_id
    } else {
      id.to_string()
    };
    self.idstore.insert(final_id.clone(), node.clone());
    id_index::note_named(node);
    final_id
  }

  pub fn unrecord_id(&mut self, id: &str) { self.idstore.remove(id); }

  /// Guardian-safe unlink: walk `node`'s subtree invalidating every `xml:id`
  /// idstore entry, then detach it from its parent. Use this in preference
  /// to a raw `node.unlink()` anywhere the node *might* carry an `xml:id`
  /// (subtree reshuffles in math-parser, post-processing cleanup, etc.),
  /// to prevent the dangling-Node class of bug that produced the 1605.08055
  /// Finalizing-phase SIGSEGV (see SYNC_STATUS.md D3b).
  ///
  /// This is the unlink-only half of `remove_node` — it does **not** adjust
  /// `self.node` / the insertion point, which is correct for callers that
  /// intend to re-parent the unlinked subtree elsewhere (the common case).
  /// Callers that want the insertion-point bookkeeping should use
  /// `remove_node` instead.
  pub fn safe_unlink(&mut self, mut node: Node) {
    if node.get_type() == Some(NodeType::ElementNode) {
      if let Some(id) = node.get_attribute_ns("id", XML_NS) {
        self.unrecord_id(&id);
      }
      for child in node.get_child_nodes() {
        self.remove_node_aux(child);
      }
    }
    node.unlink();
  }

  /// These are used to record or unrecord, in bulk, all the ids within a node (tree).
  ///
  /// When `record_id_with_node` detects a duplicate it renames the id (e.g.
  /// `X.1.mf` → `X.1.mfa`). Any sibling `<ltx:XMRef idref="X.1.mf"/>` in the
  /// same subtree would otherwise become a dangling reference for the post-
  /// processor. After re-recording IDs, sweep the subtree once and update any
  /// XMRef whose `idref` matches an entry in the rename map.
  ///
  /// Perl `Core::Document::recordNodeIDs` (Document.pm L1466-1472) has the
  /// same latent bug — recording renames but XMRefs aren't touched. The bug
  /// surfaces in our port because the math-parser path
  /// (`parser.rs::install_replacements`-style `unrecord+record` round-trips)
  /// is denser than Perl's; both end up needing this remap to keep XMRef
  /// chains intact. Intentional surpass-Perl divergence; tracked in
  /// SYNC_STATUS Task #10.
  pub fn record_node_ids(&mut self, node: &Node) -> Result<()> {
    use rustc_hash::FxHashMap;
    let mut rename: FxHashMap<String, String> = FxHashMap::default();
    // `descendant-or-self::*[@xml:id]` as a walk: finalize's rebuild runs it from the root (#802).
    for mut idnode in xml::descendant_or_self_elements(node, |n| n.has_attribute_ns("id", XML_NS)) {
      if let Some(id) = idnode.get_attribute_ns("id", XML_NS) {
        let newid = self.record_id_with_node(&id, &idnode);
        if newid != id {
          idnode.set_attribute("xml:id", &newid)?;
          rename.insert(id, newid);
        }
      }
    }
    if !rename.is_empty() {
      for mut xmref in xml::descendant_or_self_elements(node, |n| n.has_attribute_no_ns("idref")) {
        if let Some(idref) = xmref.get_attribute("idref")
          && let Some(new) = rename.get(&idref)
        {
          xmref.set_attribute("idref", new)?;
        }
      }
    }
    Ok(())
  }

  /// Makes the SVG ids under `root` unique in the document, as the svg schema types them
  /// (svg-core-attrib.rng:26-28). A picture TeX copies — `\copy`, `\usebox`, expl3's `\box_use:N`
  /// (tex.web:20952 copies a node list with its whatsits verbatim) — writes the ids the pgf driver
  /// fixed at digestion (pgfsys-latexml.def.ltxml:346-352, :678-714) once per copy; PDF has no ids,
  /// XML must not repeat them (suanpan-l3: 9,480 jing lines; thuaslogos: copies nested in one
  /// picture). Walks `root` in document order: an SVG element's `id` already handed out (or held by
  /// an `xml:id`) is renamed with the next free suffix, and every reference — `url(#X)` in any
  /// attribute, `href`/`xlink:href` `#X` — binds to the latest preceding definition of X under
  /// `root`; a reference to a definition elsewhere is left alone.
  ///
  /// A walked element is marked (`_svgid`, a bookkeeping attribute finalize strips): the math
  /// parser re-creates a picture where it moves it (`append_tree`), each re-creation closing a new
  /// `svg:svg` — the mark travels with the copied attributes, so a moved picture keeps its ids and
  /// references, where an unmarked one is a new copy. `append_clone` (the alignment split's MathFork,
  /// the frontmatter writer's contacts and notes) instead makes a second copy beside the original: it
  /// copies the svg `id` as Perl does and drops the mark, so the copy's own walk renames the ids it
  /// repeats (guard `perfect_kernel_batchne7::tikz_badges_in_frontmatter_contacts_keep_svg_ids`). A picture keeps Perl's
  /// ids unless an earlier element already holds them (a relocated footnote copy can). Perl writes
  /// the duplicates (KNOWN_PERL_ERRORS #391); the id map follows its `appendClone`
  /// (Document.pm:1920-1956). Guards: `perfect_kernel_batch57::copied_pictures_keep_unique_svg_ids`,
  /// `perfect_kernel_batch57::rebuilt_math_pictures_keep_their_svg_ids`.
  pub fn record_svg_ids(&mut self, root: &Node) -> Result<()> {
    use rustc_hash::FxHashMap;
    if root.has_attribute("_svgid") {
      return Ok(());
    }
    let mut in_effect: FxHashMap<String, String> = FxHashMap::default();
    for mut node in self.findnodes("descendant-or-self::*", Some(root)) {
      let is_svg = with_node_qname(&node, |qname| qname.starts_with("svg:"));
      if !is_svg {
        continue;
      }
      let walked = node.has_attribute("_svgid");
      if !walked {
        node.set_attribute("_svgid", "1")?;
      }
      if let Some(id) = node.get_attribute_no_ns("id") {
        let taken = !walked
          && (self.svg_ids.contains(&id)
            || self.idstore.contains_key(&id)
            || self.spilled_ids.contains(&id));
        let effective = if taken {
          let candidate = self.next_svg_id(&id);
          node.set_attribute("id", &candidate)?;
          candidate
        } else {
          id.clone()
        };
        self.svg_ids.insert(effective.clone());
        in_effect.insert(id, effective);
      }
      if in_effect.is_empty() {
        continue;
      }
      // `xlink:href` is set as a literal prefixed name until finalize declares the namespace
      // (`Document::set_attribute`), so the local name is the part after the prefix.
      for ((name, ns), value) in node.get_properties_ns() {
        let rebound = if value.contains("url(#") {
          let mut out = String::with_capacity(value.len());
          let mut rest = value.as_str();
          while let Some(at) = rest.find("url(#") {
            out.push_str(&rest[..at + 5]);
            rest = &rest[at + 5..];
            let end = rest.find(')').unwrap_or(rest.len());
            let target = &rest[..end];
            out.push_str(in_effect.get(target).map_or(target, String::as_str));
            rest = &rest[end..];
          }
          out.push_str(rest);
          out
        } else if name.rsplit(':').next() == Some("href")
          && let Some(target) = value.strip_prefix('#')
          && let Some(new) = in_effect.get(target)
        {
          s!("#{}", new)
        } else {
          continue;
        };
        if rebound != value {
          match ns {
            Some(ns) => node.set_attribute_ns(&name, &rebound, &ns)?,
            None => node.set_attribute(&name, &rebound)?,
          }
        }
      }
    }
    Ok(())
  }

  /// The next free SVG id for a repeat of `id`: `id` with a `radix_alpha` suffix, as `modify_id`
  /// makes them, free of every SVG id, `xml:id` and spilled id.
  fn next_svg_id(&mut self, id: &str) -> String {
    let mut n = self.svg_id_suffixes.get(id).copied().unwrap_or(1);
    loop {
      let candidate = s!("{}{}", id, radix_alpha(n));
      n += 1;
      if !self.svg_ids.contains(&candidate)
        && !self.idstore.contains_key(&candidate)
        && !self.spilled_ids.contains(&candidate)
      {
        self.svg_id_suffixes.insert(id.to_string(), n);
        return candidate;
      }
    }
  }

  pub fn unrecord_node_ids(&mut self, node: &Node) {
    for idnode in xml::descendant_or_self_elements(node, |n| n.has_attribute_ns("id", XML_NS)) {
      if let Some(id) = idnode.get_attribute_ns("id", XML_NS) {
        self.unrecord_id(&id);
      }
    }
  }

  //**********************************************************************
  // Streaming (fragmented) conversion: spill closed subtrees to disk.

  /// Spill closed subtrees to the segment store, freeing their DOM memory
  /// (streaming pass 1).
  ///
  /// Walks the SPINE — root element down to the current insertion element —
  /// and, at every level, spills the runs of closed element children that
  /// precede the open (spine) child: serialize in the pre-finalize form with
  /// the exact `(depth, noindent)` the eager serializer would use, write to
  /// `store`, record every spilled `xml:id`/label in `index`, purge the
  /// pointer-keyed registries (`idstore` via `unrecord_id`, `node_boxes` by
  /// key — freed nodes' pointers can be REUSED, so a stale entry is not just
  /// dangling but can mis-associate a box with a future node), replace the
  /// run with one `<_spilled_ ref="N"/>` placeholder, and unlink+free the
  /// nodes. Serialization at assembly time splices the processed segment
  /// where the placeholder sits, so document order, nesting and
  /// spine-attribute finality are preserved by construction.
  ///
  /// Two deliberate exclusions:
  /// * ROOT-level children spill only when sectional (`ROOT_SPILLABLE`):
  ///   the frontmatter fallback and `maybe_promote_leading_title` operate on
  ///   the leading non-sectional root children at end-of-build.
  /// * An open element's heading parts (`ltx:tags`, `ltx:title`, `ltx:toctitle`) never spill: its close-time
  ///   hooks read them (a bibliography taking the place of the unit that heads it, latexml_engine sect11.rs
  ///   `absorb_bibliography_heading`). One title per open element, so the memory cost is negligible.
  ///
  /// Returns the number of runs spilled.
  pub fn spill_closed_subtrees(&mut self, index: &mut crate::sxml::FragmentIndex) -> Result<usize> {
    debug_assert!(
      self.spill_store.is_some(),
      "spill_closed_subtrees needs the store attached (set_spill_store)"
    );
    let Some(root) = self.document.get_root_element() else {
      return Ok(0);
    };
    // The spine, root-first. The insertion point may be a text node; start
    // from its nearest element.
    let mut spine: Vec<Node> = Vec::new();
    let mut cursor = if self.node.get_type() == Some(NodeType::ElementNode) {
      Some(self.node.clone())
    } else {
      self.node.get_parent()
    };
    while let Some(n) = cursor {
      if n.get_type() != Some(NodeType::ElementNode) {
        break;
      }
      cursor = n.get_parent();
      spine.push(n);
    }
    spine.reverse();
    if spine.is_empty() && self.node.get_type() == Some(NodeType::DocumentNode) {
      // The ROOT itself has closed (`\end{document}` absorbed): everything
      // under it is a closed subtree now, so the spine is just the root and
      // every eligible child may spill. Without this case the FINAL spill of
      // a streaming conversion silently no-ops — the witness kept 27,400
      // formulae live into the spine tail this way and died there.
      spine.push(root.clone());
    }
    if spine.first() != Some(&root) {
      // The insertion point is outside the tree under the root: nothing is
      // safely classifiable as closed.
      return Ok(0);
    }
    let namespaces: Vec<(String, String)> = root
      .get_namespace_declarations()
      .iter()
      .map(|ns| (ns.get_prefix(), ns.get_href()))
      .collect();
    let aligning = Self::pending_aligning_context();

    let mut runs_spilled = 0usize;
    // Every spine level INCLUDING the insertion element itself: at a legal
    // yield seam the insertion point routinely IS the root (between
    // top-level constructs), where a levels-above-only walk sees an empty
    // spine range and spills NOTHING — the witness leaked two thirds of its
    // chapters into the spine tail exactly this way. The insertion element's
    // children are complete, closed subtrees at a seam (the constructed-node
    // stacks expire between absorbs); its level simply has no barrier child.
    for level in 0..spine.len() {
      let parent = spine[level].clone();
      let barrier = spine.get(level + 1).cloned();
      // The serializer's recursion contract for children of `parent`
      // (`serialize_into`: depth+1, parent's schema-driven noindent).
      let noindent = {
        let parent_qname = get_node_qname(&parent);
        model::can_contain_sym(parent_qname, pin!("#PCDATA"))
      };
      // Do NOT spill the sole `ltx:text` child of an open `ltx:text` frame: that
      // is exactly the `auto_collapse_children` pattern (a redundant font/frame
      // wrapper merged into its parent at close). Spilling the child first leaves
      // the still-open frame with a `<_spilled_/>` placeholder, so the close-time
      // collapse sees a non-`ltx:text` child and skips the merge the EAGER path
      // performs — the streamed output then nests where eager collapses, breaking
      // the byte-identity invariant (witness: a `breaklines=true` framed
      // `Verbatim` whose parbox layer crosses a fragment seam, issue #702). The
      // protected node is a small wrapper; keeping it resident until the frame
      // closes costs negligible memory. Conservative on purpose: it also spares a
      // few wrappers `auto_collapse` would NOT merge (`_force_font` /
      // non-mergeable attr), which stay nested in BOTH paths anyway.
      let parent_is_collapse_frame = get_node_qname(&parent) == pin!("ltx:text") && {
        let elem_kids: Vec<Node> = parent
          .get_child_nodes()
          .into_iter()
          .filter(|c| c.get_type() == Some(NodeType::ElementNode) && !name_is(c, SPILL_PLACEHOLDER))
          .collect();
        elem_kids.len() == 1 && get_node_qname(&elem_kids[0]) == pin!("ltx:text")
      };
      let mut run: Vec<Node> = Vec::new();
      let pending_from = Self::pending_alignment_from(&parent, &aligning);
      let mut pending = matches!(pending_from, Some(None));
      for child in parent.get_child_nodes() {
        if Some(&child) == barrier.as_ref() {
          break;
        }
        // `prev` itself predates the declaration and may spill; its
        // followers may not.
        let is_pending_anchor = pending_from
          .as_ref()
          .is_some_and(|prev| prev.as_ref() == Some(&child));
        let eligible = child.get_type() == Some(NodeType::ElementNode)
          && !name_is(&child, SPILL_PLACEHOLDER)
          && !pending
          && !parent_is_collapse_frame
          && (level > 0 || ROOT_SPILLABLE.contains(&child.get_name().as_str()))
          // A bibliography pins its subtree in RAM: a LATER `\bibstyle`
          // writes attributes onto it through a doc-wide search (sweep
          // witness tests/structure/bibsect.tex). Rare and small.
          && self
            .findnodes("descendant-or-self::ltx:bibliography", Some(&child))
            .is_empty()
          // (`parent` is open: its heading stays until it closes, and the anchor of a step for the labels after it)
          && !is_empty_anchor(&child)
          && !matches!(
            get_node_qname(&child),
            q if q == pin!("ltx:tags") || q == pin!("ltx:title") || q == pin!("ltx:toctitle")
          )
          // The unit right before the bibliography still open (the barrier) stays too: closing, the
          // bibliography may take its place (latexml_engine sect11.rs `absorb_bibliography_heading`).
          && !barrier.as_ref().is_some_and(|open| {
            get_node_qname(open) == pin!("ltx:bibliography")
              && child.get_next_element_sibling().as_ref() == Some(open)
          });
        if eligible {
          run.push(child);
        } else {
          if !run.is_empty() {
            // A non-eligible node interrupts the run: flush what precedes it so
            // each placeholder replaces exactly the contiguous nodes it stands
            // for, and document order is preserved around the interloper.
            runs_spilled += self.spill_run(&mut run, level + 1, noindent, &namespaces, index)?;
          }
          // A closed NON-sectional root child stays resident for the
          // frontmatter heuristics, but only its prose is read: spill the
          // rest of it (`spill_prose_free_children`).
          let resident_root_child = level == 0
            && child.get_type() == Some(NodeType::ElementNode)
            && !name_is(&child, SPILL_PLACEHOLDER)
            && !ROOT_SPILLABLE.contains(&child.get_name().as_str())
            && !ROOT_FRONTMATTER.contains(&child.get_name().as_str());
          if resident_root_child {
            runs_spilled +=
              self.spill_prose_free_children(&child, level + 2, &namespaces, &aligning, index)?;
          }
        }
        if is_pending_anchor {
          pending = true;
        }
      }
      if !run.is_empty() {
        runs_spilled += self.spill_run(&mut run, level + 1, noindent, &namespaces, index)?;
      }
    }
    Ok(runs_spilled)
  }

  /// `ROOT_SPILLABLE` keeps a non-sectional root-level child resident for the
  /// end-of-build frontmatter heuristics (`maybe_promote_leading_title`,
  /// `maybe_dedup_leading_title_ink` in `base_utilities.rs`), which read the
  /// text and font of the leading `ltx:p` paragraphs and nothing else. So its
  /// closed element children that hold no prose paragraph spill like any other
  /// closed subtree — a paragraph inside drawn content (an `svg:foreignObject`
  /// label under `ltx:picture`) is not document prose. A child that does hold
  /// prose stays resident and is walked the same way, so a wrapper
  /// (`ltx:quote`, `ltx:logical-block`) keeps its paragraphs and sheds its
  /// pictures, tables and equations; an `ltx:p` itself is kept whole.
  ///
  /// Witness: pgf-PeriodicTable's eight sectionless `\pgfPT` tables (one
  /// `ltx:para > ltx:picture` each) climbed ~106 MB per table under
  /// `--streaming` with every picture-end seam honored, because nothing under
  /// a root-level `ltx:para` ever spilled and the sweep of `node_boxes` found
  /// every table's boxes still live.
  fn spill_prose_free_children(
    &mut self,
    parent: &Node,
    depth: usize,
    namespaces: &[(String, String)],
    aligning: &Option<(Node, Option<Node>)>,
    index: &mut crate::sxml::FragmentIndex,
  ) -> Result<usize> {
    let noindent = model::can_contain_sym(get_node_qname(parent), pin!("#PCDATA"));
    let mut runs_spilled = 0usize;
    let mut run: Vec<Node> = Vec::new();
    let mut resident: Vec<Node> = Vec::new();
    let pending_from = Self::pending_alignment_from(parent, aligning);
    let mut pending = matches!(pending_from, Some(None));
    for child in parent.get_child_nodes() {
      if pending_from
        .as_ref()
        .is_some_and(|prev| prev.as_ref() == Some(&child))
      {
        // `prev` itself predates the declaration and may spill; its followers
        // may not.
        pending = true;
      }
      // Only content the schema admits directly in a paragraph block
      // (`ltx:para` = Block/Misc/Meta: pictures, tabulars, equations, nested
      // blocks) may become a segment root: pass 2 re-parses a segment under
      // the `_lxfragment` wrapper, whose schema decisions cannot host inline
      // content (a spilled `ltx:sup` from a root-level `ltx:note` failed
      // there: tests/cluster_regressions/frontmatter_spconf_name).
      let is_element = child.get_type() == Some(NodeType::ElementNode)
        && !name_is(&child, SPILL_PLACEHOLDER)
        && model::can_contain_sym(pin!("ltx:para"), get_node_qname(&child));
      // Prose = an `ltx:p` outside any picture that holds non-space text
      // outside any picture. A text-less `ltx:p` — an inline centered picture
      // closing under `ltx:para > ltx:p > ltx:text > ltx:picture` (no `\par`
      // inside the paragraph; pgf-spectra LSE emits 141 spectra that way) —
      // is never a leading-title candidate (`maybe_dedup_leading_title_ink`
      // needs alphabetic text) and spills whole like a bare picture would.
      // Matching the `ltx:p` itself kept every such paragraph resident and
      // pinned its digested boxes in `node_boxes` (163,636 entries, ~4.4 GB
      // of the 4.8 GB fuse on LSE); guard
      // `inline_pictures_in_paragraphs_stay_memory_bounded`.
      let holds_prose = is_element && subtree_holds_prose(&child);
      let eligible = is_element
        && !holds_prose
        && !pending
        && self
          .findnodes("descendant-or-self::ltx:bibliography", Some(&child))
          .is_empty();
      if eligible {
        if std::env::var_os("LXML_TRACE_NODE_BOXES").is_some() {
          eprintln!(
            "streaming: prose-free spill of {} under {}",
            child.get_name(),
            parent.get_name()
          );
        }
        run.push(child);
        continue;
      }
      if !run.is_empty() {
        runs_spilled += self.spill_run(&mut run, depth, noindent, namespaces, index)?;
      }
      if holds_prose && !pending && get_node_qname(&child) != pin!("ltx:p") {
        resident.push(child);
      }
    }
    if !run.is_empty() {
      runs_spilled += self.spill_run(&mut run, depth, noindent, namespaces, index)?;
    }
    for wrapper in resident {
      runs_spilled +=
        self.spill_prose_free_children(&wrapper, depth + 1, namespaces, aligning, index)?;
    }
    if runs_spilled > 0 {
      self.release_wrapper_boxes(parent);
    }
    Ok(runs_spilled)
  }

  /// The pending aligning context, if any: `\centering`/`\raggedright`/
  /// `\raggedleft` record the current element and its last child
  /// (`setup_aligning_context`, latex_constructs/mod.rs) and stamp the class
  /// on that element's LATER children when the group ends
  /// (`apply_aligning_context`). Those children are not closed yet.
  fn pending_aligning_context() -> Option<(Node, Option<Node>)> {
    let node = state::with_value("ALIGNING_NODE", |v| match v {
      Some(Stored::Node(n)) => Some(n.clone()),
      _ => None,
    })?;
    let prev = state::with_value("ALIGNING_PREV_CHILD", |v| match v {
      Some(Stored::Node(p)) => Some(p.clone()),
      _ => None,
    });
    Some((node, prev))
  }

  /// For `parent` under a pending aligning context: `Some(prev)` when the
  /// context's children after `prev` (all of them for `Some(None)`) are still
  /// to be stamped and must stay resident. Spilling them frees the anchor, and
  /// a later node allocated at the same address matched it instead
  /// (tikz-network under tufte-book: `ltx_align_left` moved from the title
  /// block and the first chapter to a later chapter and an appendix).
  fn pending_alignment_from(
    parent: &Node,
    aligning: &Option<(Node, Option<Node>)>,
  ) -> Option<Option<Node>> {
    aligning
      .as_ref()
      .filter(|(node, _)| node == parent)
      .map(|(_, prev)| prev.clone())
  }

  /// A resident wrapper's recorded box owns what was just spilled beneath it:
  /// every element a constructor opens records the SAME whatsit
  /// (`set_node_box` on `ltx:para`, `ltx:p`, `ltx:picture`, `svg:svg` alike),
  /// so dropping the spilled nodes' entries frees nothing while the wrapper's
  /// entry still holds the picture whatsit and, through it, the whole box tree
  /// (the n8 witness kept every table alive this way: the sweep found the
  /// wrappers live, and their box was the table). Drop the entries of the
  /// wrapper and its ancestors below the root; the root's own box (the
  /// `\begin{document}` whatsit) owns no body content. A wrapper's box is
  /// consulted only while it is the insertion point's ancestor, which a closed
  /// root-level child never is again.
  fn release_wrapper_boxes(&mut self, wrapper: &Node) {
    let mut cursor = Some(wrapper.clone());
    while let Some(n) = cursor {
      if n.get_type() != Some(NodeType::ElementNode) || get_node_qname(&n) == pin!("ltx:document") {
        break;
      }
      self.node_boxes.remove(&n.to_hashable());
      cursor = n.get_parent();
    }
  }

  /// Spill one contiguous run of closed sibling elements as a single segment.
  /// Consumes (drains) `run`; on success the nodes are unlinked and freed.
  /// Serialized-bytes ceiling per SEGMENT. A spill run is chunked so no
  /// segment exceeds it (approximately — a single oversized subtree still
  /// becomes one segment): pass 2 re-materializes a segment WHOLE, so the
  /// segment size bounds pass-2 peak memory the way the yield budget bounds
  /// pass 1. The witness's first RSS-triggered yield once spilled half the
  /// document as ONE 512 MB segment, and pass 2 died re-parsing it.
  fn segment_chunk_bytes() -> usize {
    // Calibration override (`LATEXML_SEGMENT_CHUNK_MIB`), deliberately env-only
    // and NOT a CLI flag — the same reasoning as `LATEXML_SPILL_AT_MIB`, and
    // for the same reason: MAX below is an ARGUED constant, not a measured one.
    //
    // Its stated basis is a TIME claim ("the point past which a single
    // segment's re-parse dominates pass 2"), but the pass-2 tail is linear in
    // fragment size — `prune_dangling_split_xmrefs`, `prune_xmduals`,
    // `mark_xmnode_visibility` and `cleanup_unreferenced_xmtok_ids` are each
    // one `findnodes` plus an O(1)-per-node loop, `finalize_subtree` is a
    // recursive walk, and the rewrite rule set is fixed. Larger segments
    // should also SUIT the allocator, which is the largest single profile
    // category (~16.5%): fewer, bigger alloc/free cycles.
    //
    // Note what the derivation below wants: at --max-memory 48000 it computes
    // watermark/72 = 166 MB and MAX then clamps it to 32 MB. This knob exists
    // so that ceiling can be swept rather than argued.
    if let Some(mib) = std::env::var("LATEXML_SEGMENT_CHUNK_MIB")
      .ok()
      .and_then(|v| v.parse::<usize>().ok())
      .filter(|mib| *mib > 0)
    {
      return mib.saturating_mul(1024 * 1024);
    }
    /// Validated on the 131 MB witness. The accompanying claim that a single
    /// segment's re-parse dominates pass 2 past this point is NOT substantiated
    /// by the pass-2 tail, which is linear — see the override above.
    const MAX: usize = 32 * 1024 * 1024;
    /// Below this, per-segment overhead (parse, index merge, reserialize)
    /// outweighs the memory saved.
    const MIN: usize = 4 * 1024 * 1024;
    /// Serialized bytes → live DOM, measured: 18.6 MB of core XML
    /// materialized as ~1,346 MB of libxml2 DOM on a witness slice.
    const DOM_EXPANSION: u64 = 72;
    match crate::stomach::spill_watermark_bytes() {
      // Pass 2 re-materializes ONE segment whole, so a chunk must fit the
      // same watermark pass 1 respects — otherwise the phase that exists to
      // bound memory becomes the phase that blows it on a small machine.
      Some(watermark) => ((watermark / DOM_EXPANSION) as usize).clamp(MIN, MAX),
      None => MAX,
    }
  }

  fn spill_run(
    &mut self,
    run: &mut Vec<Node>,
    depth: usize,
    noindent: bool,
    namespaces: &[(String, String)],
    index: &mut crate::sxml::FragmentIndex,
  ) -> Result<usize> {
    use crate::sxml::SegmentMeta;
    // An element whose children are exclusively EMPTY text nodes serializes
    // as `<p></p>` — indistinguishable, after a parse round-trip, from a
    // childless `<p/>`. Mark such elements before serializing so pass 2 can
    // restore the empty text child and keep the round-trip exact (sweep
    // witness tests/fonts/abxtest.tex).
    fn mark_empty_text_elements(node: &Node) {
      if node.get_type() != Some(NodeType::ElementNode) {
        return;
      }
      let children = node.get_child_nodes();
      if !children.is_empty()
        && children
          .iter()
          .all(|c| c.get_type() == Some(NodeType::TextNode) && c.get_content().is_empty())
      {
        let mut n = node.clone();
        let _ = n.set_attribute("_lx_empty_text", "1");
      }
      for child in children {
        mark_empty_text_elements(&child);
      }
    }
    for node in run.iter() {
      mark_empty_text_elements(node);
    }
    if let Some(observe) = self.spill_observer {
      for node in run.iter() {
        observe(self, node);
      }
    }
    // What eager finalize reads above the run, for pass 2: the font it declares there, and the element it mints the
    // run's id-less top nodes under (2507.13358).
    let spill_parent = run.first().and_then(|n| n.get_parent());
    let context_font = spill_parent.as_ref().map(|parent| {
      let font = self.finalize_context_font(parent);
      let key = font.to_hashable();
      self.node_fonts.entry(key).or_insert(font);
      key.to_string()
    });
    let anchor = spill_parent.as_ref().and_then(Self::spill_anchor);
    if let Some(anchor) = &anchor {
      self.spill_anchors.insert(anchor.clone());
    }
    // Chunk the run so each segment stays under `segment_chunk_bytes()` of
    // serialized text; every chunk gets its own segment + placeholder, so
    // document order is preserved chunk-by-chunk.
    let chunk_ceiling = Self::segment_chunk_bytes();
    let mut runs_spilled = 0usize;
    let mut chunk: Vec<Node> = Vec::new();
    let mut xml = String::new();
    let all: Vec<Node> = std::mem::take(run);
    let total = all.len();
    for (i, node) in all.into_iter().enumerate() {
      // A spilled subtree can CONTAIN placeholders from earlier, deeper
      // spills (a closing section swallows its paragraphs' placeholders).
      // They serialize LITERALLY (`literal_placeholders` is set for all of
      // pass 1) and the final assembly's splice resolves them recursively —
      // inlining them here instead once rebuilt an 841 MB and a 1.85 GB
      // segment out of chapter shells on the 131 MB witness, and pass 2
      // died re-materializing them.
      debug_assert!(
        self.literal_placeholders,
        "spill_run must serialize placeholders literally (set for all of pass 1)"
      );
      self.serialize_into(&mut xml, node.as_readonly(), depth, noindent, false);
      chunk.push(node);
      let last = i + 1 == total;
      if xml.len() >= chunk_ceiling || last {
        let meta = SegmentMeta {
          depth,
          noindent,
          font: context_font.clone(),
          anchor: anchor.clone(),
          namespaces: namespaces.to_vec(),
          parent: chunk
            .first()
            .and_then(|n| n.get_parent())
            .map(|p| arena::to_string(get_node_qname(&p))),
          ancestors: {
            // Every ancestor xml:id: a scope rooted at one of these covers
            // the whole fragment (see SegmentMeta::ancestors).
            let mut ids = Vec::new();
            let mut cur = chunk.first().and_then(|n| n.get_parent());
            while let Some(n) = cur {
              // Both attribute forms — constructed ancestors carry the plain
              // one (see `node_xml_id_any_form`); a namespace-only read left
              // these lists near-empty, so label/id-scoped rules could not
              // cover their fragments.
              if let Some(id) = Self::node_xml_id_any_form(&n) {
                ids.push(id);
              }
              cur = n.get_parent();
            }
            ids
          },
        };
        let store = self
          .spill_store
          .as_mut()
          .expect("checked at spill_closed_subtrees entry");
        let seg = store.write_segment(&xml, meta)?;
        xml.clear();
        // Index + purge while the nodes are still alive, then placeholder +
        // free.
        for node in chunk.iter() {
          self.index_and_purge_spilled(node, seg, index);
        }
        let spill_error = |details: String| {
          Error::from(ErrorData {
            target:   ErrorTarget::Document,
            category: ErrorCategory::Libxml,
            message:  s!("segment staging: {}", details),
          })
        };
        let mut placeholder = Node::new(SPILL_PLACEHOLDER, None, &self.document)
          .map_err(|()| spill_error(s!("cannot create the placeholder node")))?;
        placeholder
          .set_attribute("ref", &seg.to_string())
          .map_err(|e| spill_error(s!("cannot mark the placeholder: {e}")))?;
        // Record the LAST spilled sibling's qname: build-time hooks that
        // consult a previous element sibling (prune_empty_para's
        // was-I-first test — sweep witness tests/alignment/colortbls.tex)
        // would otherwise see the placeholder where eager sees that node.
        // Never serialized — assembly splices the segment text instead.
        if let Some(last) = chunk.last() {
          placeholder
            .set_attribute("last", &arena::to_string(get_node_qname(last)))
            .map_err(|e| spill_error(s!("cannot mark the placeholder: {e}")))?;
        }
        if chunk.iter().all(prints_nothing) {
          placeholder
            .set_attribute(SPILLED_INKLESS, "1")
            .map_err(|e| spill_error(s!("cannot mark the placeholder: {e}")))?;
        }
        chunk
          .first_mut()
          .expect("a flushed chunk is non-empty")
          .add_prev_sibling(&mut placeholder)
          .map_err(|e| spill_error(s!("cannot insert the placeholder: {e}")))?;
        for node in chunk.drain(..) {
          // Actually FREE the spilled subtree (unlink alone leaks — see
          // Node::free_subtree). Its ids were unrecorded by
          // index_and_purge_spilled above; discard_subtree re-purges
          // node_boxes (cheap) and reclaims the C memory, which is the whole
          // point of the spill.
          self.discard_subtree(node);
        }
        SPILLED_SEGMENTS.set(SPILLED_SEGMENTS.get() + 1);
        runs_spilled += 1;
      }
    }
    Ok(runs_spilled)
  }

  /// The nearest `xml:id` on `node` or an ancestor below the root ([`SegmentMeta::anchor`](crate::sxml::SegmentMeta)).
  fn spill_anchor(node: &Node) -> Option<String> {
    let mut cur = Some(node.clone());
    while let Some(n) = cur {
      let parent = n
        .get_parent()
        .filter(|p| p.get_type() == Some(NodeType::ElementNode));
      parent.as_ref()?;
      if let Some(id) = Self::node_xml_id_any_form(&n) {
        return Some(id);
      }
      cur = parent;
    }
    None
  }

  /// The font `finalize_rec` declares for `parent`'s children: from the text default, each ancestor's font
  /// attributes its element can carry, root first ([`SegmentMeta::font`](crate::sxml::SegmentMeta)).
  fn finalize_context_font(&self, parent: &Node) -> Font {
    let mut chain = Vec::new();
    let mut cur = Some(parent.clone());
    while let Some(n) = cur.filter(|n| n.get_type() == Some(NodeType::ElementNode)) {
      cur = n.get_parent();
      chain.push(n);
    }
    let mut declared = Font::text_default();
    for node in chain.iter().rev() {
      if node.has_attribute("_standalone_font") {
        declared = Font::text_default();
      }
      if self.has_node_font(node) {
        let qname = get_node_qname(node);
        for (key, (_, properties)) in self.get_node_font(node).relative_to(&declared) {
          if model::can_have_attribute(qname, arena::pin(&key)) {
            declared = declared.merge_ref(&properties);
          }
        }
      }
      if let Some(anchor) = node.get_attribute("_font_anchor") {
        declared = declared.merge_ref(&Font {
          size: Some(anchor.parse::<f64>().unwrap_or(10.0)),
          ..Font::default()
        });
      }
    }
    declared
  }

  /// Streaming, after pass 1: every spill anchor's `_ID_counter_*` attributes as construction left them — recorded
  /// when it spilled, else read from the spine. Pass 2 continues them; [`Self::set_id_counters`] hands them back.
  pub fn take_spill_anchor_counters(
    &mut self,
  ) -> rustc_hash::FxHashMap<String, Vec<(String, String)>> {
    let mut counters = std::mem::take(&mut self.spilled_anchor_counters);
    for id in std::mem::take(&mut self.spill_anchors) {
      if let Some(node) = self.lookup_id(&id) {
        counters.insert(id, id_counters(node));
      }
    }
    counters
  }

  /// Set the `_ID_counter_*` attributes of the element `id` names, if it is in this document.
  pub fn set_id_counters(&mut self, id: &str, counters: &[(String, String)]) {
    if let Some(node) = self.idstore.get_mut(id) {
      for (key, value) in counters {
        let _ = node.set_attribute(key, value);
      }
    }
  }

  /// A node's `xml:id`, namespace-aware with a defensive plain-name fallback.
  ///
  /// MECHANISM CORRECTION (2026-08-04, empirically probed against libxml
  /// 0.3.21): `set_attribute("xml:id", …)` DOES namespace the attribute
  /// (`xmlSetProp` resolves the predefined `xml` prefix), so builder-
  /// CONSTRUCTED nodes and PARSED nodes both store the namespaced form and
  /// `get_attribute_ns("id", XML_NS)` reads both; no code path in this
  /// workspace produces a literal-named "xml:id" attribute. The earlier
  /// claim here that constructed nodes carry the plain form does not
  /// reproduce. The 131 MB-book witness (2026-08-01: spill-time indexing
  /// registered 865 of 23,654 labels) was fixed by the commit that added
  /// this helper, but the missing-id mechanism was misattributed; the bare
  /// fallback is kept as belt (it is dead under the probed model, and
  /// harmless).
  pub(crate) fn node_xml_id_any_form(node: &Node) -> Option<String> {
    node
      .get_attribute_ns("id", XML_NS)
      .or_else(|| node.get_attribute("xml:id"))
  }

  /// Record a spilled subtree's ids and labels in the fragment index, and
  /// purge every registry holding a handle or pointer into it.
  fn index_and_purge_spilled(
    &mut self,
    node: &Node,
    seg: crate::sxml::SegmentId,
    index: &mut crate::sxml::FragmentIndex,
  ) {
    // Box entries exist for TEXT nodes too (see purge_node_boxes_rec) —
    // purge before the element gate or a prose-heavy document leaks a
    // pinned `Digested` per spilled text node.
    self.node_boxes.remove(&node.to_hashable());
    if node.get_type() != Some(NodeType::ElementNode) {
      return;
    }
    // Namespace prefixes this subtree uses leave the resident DOM with it;
    // the root declaration pass consults `spilled_ns_prefixes` for them.
    if let Some(ns) = node.get_namespace() {
      let prefix = ns.get_prefix();
      if !prefix.is_empty() {
        self.spilled_ns_prefixes.insert(prefix);
      }
    }
    for (key, _) in node.get_attributes() {
      if let Some(colon) = key.find(':') {
        let prefix = &key[..colon];
        if !self.spilled_ns_prefixes.contains(prefix) {
          self.spilled_ns_prefixes.insert(prefix.to_string());
        }
      }
    }
    for attr in [
      "about", "resource", "property", "typeof", "rel", "rev", "datatype",
    ] {
      if let Some(value) = node.get_attribute(attr) {
        for term in value.split_whitespace() {
          if let Some(colon) = term.find(':') {
            index.record_rdfa_prefix(&term[..colon], "");
          }
        }
      }
    }
    let id_opt = Self::node_xml_id_any_form(node);
    if let Some(id) = &id_opt {
      index.record_id(id, seg);
      self.unrecord_id(id);
      self.spilled_ids.insert(id.clone());
      if self.spill_anchors.remove(id) {
        self
          .spilled_anchor_counters
          .insert(id.clone(), id_counters(node));
      }
      if let Some(labels) = node.get_attribute("labels") {
        for label in labels.split_whitespace() {
          index.record_label(label, id);
        }
      }
    }
    for child in node.get_child_nodes() {
      self.index_and_purge_spilled(&child, seg, index);
    }
  }

  // `strip_indentation_whitespace` lived here until `spill_flat` (its only
  // caller was streaming pass 2): it deleted the whitespace-only text nodes
  // our own pretty-printer had added to spill segments, via the same
  // `model::can_contain_sym(#PCDATA)` query the serializer indents by. Flat
  // spill serialization means those nodes are never created, so the
  // generate-then-undo pair is gone. It also `unlink_node`d rather than
  // freed — the orphan-leak trap — so do not resurrect it as-is.

  /// Remove the pointer-keyed `node_boxes` entries for `node` and its whole
  /// subtree. MANDATORY before freeing nodes mid-conversion: a freed node's
  /// address is REUSED by later allocations, and a stale entry then
  /// mis-associates the old box (and its font) with an unrelated new node —
  /// observed as spurious `<text font="italic">` wrappers the moment the
  /// math parser started freeing replaced trees promptly.
  pub fn purge_node_boxes_rec(&mut self, node: &Node) {
    // EVERY node type can carry an entry: absorbing text records the box
    // against the TEXT node (`openText_internal`), and `get_node_box` never
    // reads those — but an unpurged one pins its whole `Digested` forever.
    // Measured: the dominant pass-1 creep on a 131 MB prose-heavy book
    // (~11 GB of orphaned text-node boxes; every probed collection flat).
    self.node_boxes.remove(&node.to_hashable());
    if node.get_type() != Some(NodeType::ElementNode) {
      return; // only elements have children to descend into
    }
    for child in node.get_child_nodes() {
      self.purge_node_boxes_rec(&child);
    }
  }

  /// Forget what the document keeps about a subtree about to be freed: its `node_boxes` entries and the idstore
  /// entries that point INTO it. Not `unrecord_node_ids`: a discard often follows a copy (`append_tree`) that
  /// re-recorded the SAME id strings for the copies, and those live entries stay. One walk, as `purge_node_boxes_rec`.
  fn forget_freed_subtree(&mut self, node: &Node) {
    self.node_boxes.remove(&node.to_hashable());
    if node.get_type() != Some(NodeType::ElementNode) {
      return;
    }
    // (`c"id"` reads `xml:id` without allocating; the pointer comparison keeps it exact)
    if let Some(Some(id)) = node.with_attribute(c"id", |id| {
      (self.idstore.get(id) == Some(node)).then(|| id.to_owned())
    }) {
      self.idstore.remove(&id);
    }
    for child in node.get_child_nodes() {
      self.forget_freed_subtree(&child);
    }
  }

  /// Perl `Document.pm:removeNode` L1783-1792, "Don't remove insertion point!": a point at or inside `subtree`
  /// moves to `parent`. When the subtree is already detached it moves to the root element: our own choice (Perl's
  /// `removeNode` assumes a parent, :1793, and the math parser's unbound children, MathParser.pm:330, keep its point
  /// alive in the garbage tree); nothing is built after the post-build math parse, so no content moves (issue #790).
  fn keep_point_out_of(&mut self, subtree: &Node, parent: Option<&Node>) {
    if xml::is_descendant_or_self(&self.node, subtree)
      && let Some(target) = parent.cloned().or_else(|| self.document.get_root_element())
    {
      self.set_node(&target);
    }
  }

  /// Discard a garbage subtree for good: purge the pointer-keyed
  /// `node_boxes` entries, then free the C memory NOW via the fork's
  /// `Node::free_subtree` — the missing half of every unlink-to-discard
  /// site (rust-libxml Linkage: a doc-created node that is unlinked but
  /// never re-attached is freed by NOBODY; math parsing discards thousands
  /// of replaced subtrees per document, measured ~1.4 MB/formula, ~1.8 GB
  /// retained per 32 MB streaming segment). `free_subtree` also
  /// neutralizes every live wrapper into the subtree, so stray clones in
  /// long-lived collections (`constructed_nodes`, an idstore epoch) go
  /// inert instead of firing a deferred `xmlFreeNode` after the document
  /// itself is gone.
  ///
  /// The idstore entries that point INTO the subtree are dropped with its boxes (`forget_freed_subtree`): a math
  /// phantom's dropped hint holding an XMDual's ids left them pointing at freed nodes, and the next record of such an
  /// id renamed a live token against a `<#BrokenNode>` (witnesses 2606.13225, 2605.00485, 2605.29246).
  ///
  /// PRECONDITION (the caller's contract): no live handle into the subtree is used afterwards.
  pub fn discard_subtree(&mut self, node: Node) {
    // The subtree is still alive here, so its ancestor walks are safe (#790: 0710.4421 freed the point).
    self.keep_point_out_of(&node, node.get_parent().as_ref());
    if self
      .text_run_font
      .as_ref()
      .is_some_and(|(run, ..)| xml::is_descendant_or_self(run, &node))
    {
      self.text_run_font = None;
    }
    self.forget_freed_subtree(&node);
    // The last ligated text node may be in the freed subtree, and libxml may hand its address to the next node
    // created: forget it (the next close then ligates from the start, as Perl's).
    self.ligated_text = None;
    node.free_subtree();
  }

  /// Drop every `node_boxes` entry whose node is no longer IN this document
  /// tree (streaming pass 1's self-healing sweep). Entries are written for
  /// every constructed node and purged at the spill/discard chokepoints —
  /// but dozens of build-time discard paths (alignment rearrangement above
  /// all: 105k `align` environments on the 131 MB witness) detach nodes
  /// without purging, and each stale entry pins a whole `Digested` box tree.
  /// Measured: ~518k stale entries before the FIRST spill, growing past
  /// 1.75M — the dominant residual pass-1 creep after the C-side frees.
  /// A mark-and-retain against the live tree is immune to every such path,
  /// including future ones. The mark phase walks the whole live DOM, so the
  /// streaming driver gates it on `node_boxes` growth (core_interface.rs).
  pub fn sweep_stale_node_boxes(&mut self) {
    let t_start = std::time::Instant::now();
    fn mark(node: &Node, live: &mut rustc_hash::FxHashSet<usize>) {
      live.insert(node.to_hashable());
      if node.get_type() == Some(NodeType::ElementNode) {
        for child in node.get_child_nodes() {
          mark(&child, live);
        }
      }
    }
    let mut live: rustc_hash::FxHashSet<usize> = rustc_hash::FxHashSet::default();
    if let Some(root) = self.document.get_root_element() {
      mark(&root, &mut live);
    }
    for (_, anchor) in &self.waiting_anchors {
      mark(anchor, &mut live);
    }
    let t_mark = t_start.elapsed();
    let before = self.node_boxes.len();
    let t_retain_start = std::time::Instant::now();
    self.node_boxes.retain(|k, _| live.contains(k));
    self
      .step_objects
      .retain(|_, (_, object)| live.contains(&object.to_hashable()));
    let t_retain = t_retain_start.elapsed();
    let after = self.node_boxes.len();
    self.last_swept_node_boxes_len = after;
    let total = t_start.elapsed();
    if std::env::var_os("LXML_TRACE_NODE_BOXES").is_some() {
      eprintln!(
        "streaming: node_boxes sweep {before} -> {after} (live: {}, dropped: {}) | mark: {t_mark:?}, retain: {t_retain:?}, total: {total:?}",
        live.len(),
        before - after
      );
    }
  }

  /// Attach the processed-segment store for serialization: from here on,
  /// `serialize_into` splices each segment's output text where its
  /// placeholder sits (streaming assembly).
  pub fn set_spill_store(&mut self, store: crate::sxml::SegmentStore) {
    self.spill_store = Some(store);
  }

  /// Streaming pass 1 switch: defer (true) or restore (false) the ROOT
  /// element's `after_open` hook dispatch. See the field docs.
  pub fn set_defer_root_after_open(&mut self, defer: bool) { self.defer_root_after_open = defer; }

  /// Is the root's late-hook dispatch currently deferred (streaming pass 1)?
  /// Engine bindings consult this to defer digestion-state-dependent
  /// insertions (frontmatter) to end-of-digestion.
  pub fn root_after_open_deferred(&self) -> bool { self.defer_root_after_open }

  /// Open a `ltx:_Capture_` wrapper at the TOP of the root — after the last
  /// existing `ltx:resource` child (resources lead the document in the eager
  /// output), else as the first child. Shared insertion context for the
  /// streaming-mode operations that must place content where an
  /// empty-just-opened root would have put it.
  fn open_root_top_capture(&mut self) -> Result<Option<Node>> {
    let Some(mut root) = self.document.get_root_element() else {
      return Ok(None);
    };
    let mut last_resource: Option<Node> = None;
    for child in root.get_child_nodes() {
      if child.get_type() == Some(NodeType::ElementNode) && name_is(&child, "resource") {
        last_resource = Some(child);
      }
    }
    let wrapper = match last_resource {
      Some(r) => match r.get_next_sibling() {
        Some(next) => self.insert_element_before(&next, "ltx:_Capture_", None)?,
        None => self.open_element_at(&mut root, "ltx:_Capture_", None, None)?,
      },
      None => match root.get_first_child() {
        Some(first) => self.insert_element_before(&first, "ltx:_Capture_", None)?,
        None => self.open_element_at(&mut root, "ltx:_Capture_", None, None)?,
      },
    };
    Ok(Some(wrapper))
  }

  /// Streaming pass 1: fold freshly queued resources into the live document
  /// as they arrive, at the top of the root. Perl's own contract
  /// (`Package.pm:RequireResource`): with a live document, `addResource`
  /// inserts DIRECTLY; only a document-less preamble queues. The eager path
  /// keeps the queue until the root's `after_open` because its build starts
  /// post-digestion; under streaming that drain is deferred to
  /// end-of-digestion, and mid-digestion consumers — the frontmatter
  /// fallback's `/ltx:document/ltx:resource[last()]` anchor — need the
  /// resources already placed.
  pub fn process_pending_resources_at_top(&mut self) -> Result<()> {
    let resources: Vec<Resource> = state::take_pending_resources();
    if resources.is_empty() {
      state::reset_pending_resources();
      return Ok(());
    }
    let Some(wrapper) = self.open_root_top_capture()? else {
      // No root yet: re-queue for the next absorb (or the deferred drain).
      for resource in resources {
        state::push_pending_resource(resource);
      }
      return Ok(());
    };
    let savenode = self.node.clone();
    self.set_node(&wrapper);
    for resource in resources {
      self.add_resource(resource)?;
    }
    state::reset_pending_resources();
    self.unwrap_nodes(wrapper)?;
    self.set_node(&savenode);
    Ok(())
  }

  /// Streaming: dispatch the ROOT's deferred after-open hooks at
  /// end-of-digestion — the eager timing (build starts only after digestion
  /// ends) — with the insertion point at the TOP of the root, as if it had
  /// just opened empty. `after_open` itself cannot be used here: it pins the
  /// current node to the dispatched element, so everything the hooks insert
  /// (resources, frontmatter) would APPEND after the built content instead
  /// of leading it. A `ltx:_Capture_` wrapper as first child recreates the
  /// empty-root insertion context (the frontmatter fallback's own
  /// technique), and is unwrapped afterwards.
  pub fn dispatch_deferred_root_hooks(&mut self) -> Result<()> {
    debug_assert!(
      !self.defer_root_after_open,
      "clear the deferral before dispatching"
    );
    let Some(mut root) = self.document.get_root_element() else {
      return Ok(());
    };
    let savenode = self.node.clone();
    let Some(wrapper) = self.open_root_top_capture()? else {
      return Ok(());
    };
    self.set_node(&wrapper);
    let qname = get_node_qname(&root);
    let box_opt = self.get_node_box(&root);
    let (_prompt, late) = self.get_tag_action_list_parts(qname, TagOptionName::AfterOpen);
    for action in late {
      action(self, &mut root, box_opt.as_ref())?;
    }
    self.unwrap_nodes(wrapper)?;
    self.set_node(&savenode);
    Ok(())
  }

  /// Merge RDFa prefixes recorded from spilled content, so the root's
  /// `prefix=` attribute covers usages the live-DOM scan can no longer see.
  pub fn add_extra_rdfa_prefixes<'a>(&mut self, prefixes: impl Iterator<Item = &'a str>) {
    self.extra_rdfa_prefixes.extend(prefixes.map(String::from));
  }

  /// Detach the spill store (the streaming driver takes it out for pass 2 —
  /// which mutates segments while fragment documents exist independently —
  /// and re-attaches it for assembly).
  pub fn take_spill_store(&mut self) -> Option<crate::sxml::SegmentStore> {
    self.spill_store.take()
  }

  /// Discard the in-memory `idstore` cache and rebuild it from the
  /// current DOM state. Historically guarded the 1605.08055 SIGSEGV
  /// where `mark_xmnode_visibility` dereferenced dangling lookup_id
  /// entries while recursing through XMRef targets.
  ///
  /// As of cycle 72, the 5 call sites that previously dropped nodes
  /// without unrecord_id — math-parser `replace_tree` at
  /// parser.rs:456/690 (cascades via remove_node) and `unbind_node`
  /// loops at parser.rs:639/856 + rewrite.rs:522 (all have
  /// preceding unrecord_node_ids guards) — are ID-safe. This rebuild
  /// is retained as a belt-and-suspenders probe until the
  /// 1605.08055 verification per SYNC_STATUS.md D3b lands.
  ///
  /// The rebuild is a DOM walk, so live id uniqueness is restored
  /// alongside — duplicates already in DOM are resolved with
  /// `modify_id`, matching `record_node_ids` semantics.
  pub fn rebuild_idstore_from_dom(&mut self) -> Result<()> {
    self.idstore.clear();
    if let Some(root) = self.document.get_root_element() {
      self.record_node_ids(&root)?;
    }
    Ok(())
  }

  /// Get a new, related, but unique id.
  /// Sneaky option: try "ID_SUFFIX" as a suffix for id, first.
  /// Perl: sub modifyID (Document.pm lines 1483-1494)
  pub fn modify_id(&mut self, id: String) -> String {
    if self.idstore.contains_key(&id) || self.spilled_ids.contains(&id) {
      // Whoops! Already assigned!!!
      // Can we recover?
      let badid = id;
      // First try ID_SUFFIX if set
      if let Some(Stored::String(suffix)) = state::lookup_value("ID_SUFFIX") {
        let suffixed = s!("{}{}", badid, arena::to_string(suffix));
        if !self.idstore.contains_key(&suffixed) && !self.spilled_ids.contains(&suffixed) {
          return suffixed;
        }
      }
      // Try radix_alpha(1) through radix_alpha(26^3)
      // Gotta give up, eventually; is 3 letters enough?
      for s1 in 1_i64..=(26 * 26 * 26) {
        let candidate = s!("{}{}", badid, radix_alpha(s1));
        if !self.idstore.contains_key(&candidate) && !self.spilled_ids.contains(&candidate) {
          return candidate;
        }
      }
      emit_error(
        "malformed",
        "id",
        &format!("Automatic incrementing of ID counters failed for '{badid}'"),
      );
      badid
    } else {
      id
    }
  }

  pub fn lookup_id(&self, id: &str) -> Option<&Node> { self.idstore.get(id) }

  /// Clone the idstore for use in thread-local contexts (math parsing).
  pub fn get_idstore_clone(&self) -> HashMap<String, Node> { self.idstore.clone() }

  // ======================================================================
  //  Odd bit:
  //  In an XMDual, in each branch (content, presentation) there will be atoms
  //  that correspond to the input (one will be real, the other an XMRef to the first).
  //  But also there will be additional "decoration" (delimiters, punctuation, etc on the
  // presentation  side; other symbols, bindings, whatever, on the content side).
  //  These decorations should NOT be subject to rewrite rules,
  //  and in cross-linked parallel markup, they should be attributed to the
  //  upper containing object's ID, rather than left dangling.
  //
  //  To determine this, we mark all math nodes as to whether they are "visible" from
  //  presentation, content or both (the default top-level being both).
  //  Decorations are the nodes that are visible to only one mode.
  //  Note that nodes that are not visible at all CAN occur (& do currently when the parser
  //  creates XMDuals), pruneXMDuals (below) gets rid of them.

  // NOTE: This should ultimately be in a base Document class,
  // since it is also needed before conversion to parallel markup!
  pub fn mark_xmnode_visibility(&mut self) -> Result<()> {
    let xmath = self.findnodes("//ltx:XMath/*", None);
    for math in xmath.iter() {
      for mut node in self.findnodes("descendant-or-self::*[@_pvis or @_cvis]", Some(math)) {
        node.remove_attribute("_pvis")?;
        node.remove_attribute("_cvis")?;
      }
    }
    for math in xmath {
      self.mark_xmnode_visibility_aux(math, true, true)?;
    }
    Ok(())
  }

  fn mark_xmnode_visibility_aux(&self, node: Node, cvis: bool, pvis: bool) -> Result<()> {
    // Recurses to math-tree depth via XMDual/XMRef-following + element-
    // child fan-out. Deep grammar-ambiguous papers (sandbox 0711.4787
    // et al, #17) hit Rust's 8 MB main-thread stack here during the
    // `Finalizing...` phase (via prune_xmduals → mark_xmnode_visibility).
    // Grow the stack on demand instead of overflowing (guard params are
    // configurable in `crate::stack_guard`).
    crate::stack_guard::maybe_grow(move || self.mark_xmnode_visibility_aux_inner(node, cvis, pvis))
  }

  fn mark_xmnode_visibility_aux_inner(
    &self,
    mut node: Node,
    cvis: bool,
    mut pvis: bool,
  ) -> Result<()> {
    if (!cvis || node.has_attribute("_cvis")) && (!pvis || node.has_attribute("_pvis")) {
      return Ok(());
    }
    let qname = get_node_qname(&node);
    // Special case: for XMArg used to wrap "formal" arguments on the content side,
    // mark them as visible as presentation as well.
    if cvis && (qname == pin!("ltx:XMArg")) {
      pvis = true;
    }
    if cvis {
      node.set_attribute("_cvis", "1")?;
    }
    if pvis {
      node.set_attribute("_pvis", "1")?;
    }
    if qname == pin!("ltx:XMDual") {
      let mut children = xml::element_nodes(&node);
      // XMDual should have exactly 2 element children (content + presentation),
      // but a malformed math parse (e.g. semantic action producing empty pair
      // during deep ambiguity collapse) can leave an empty XMDual. Skip
      // visibility-marking rather than panicking on `children.remove(0)` —
      // see wp5 sandbox 2110.10033 and 4 sibling papers.
      if children.len() >= 2 {
        let c = children.remove(0);
        let p = children.remove(0);
        if cvis {
          self.mark_xmnode_visibility_aux(c, true, false)?;
        }
        if pvis {
          self.mark_xmnode_visibility_aux(p, false, true)?;
        }
      }
    } else if qname == pin!("ltx:XMRef") {
      match node.get_attribute("idref") {
        None => {
          let key = node.get_attribute("_xmkey");
          Warn!(
            "expected",
            "id",
            "Missing idref on ltx:XMRef",
            s!("_xmkey is `{}`", key.unwrap_or_default())
          );
        },
        Some(id) => match self.lookup_id(&id) {
          None => {
            Warn!(
              "expected",
              "node",
              s!("No node found with id='{id}' (referred to from ltx:XMRef)")
            );
          },
          Some(reffed) => {
            self.mark_xmnode_visibility_aux(reffed.clone(), cvis, pvis)?;
          },
        },
      }
    } else {
      for child in xml::element_nodes(&node) {
        self.mark_xmnode_visibility_aux(child, cvis, pvis)?;
      }
    }
    Ok(())
  }

  /// Remove `ltx:XMRef[@_split_ref="1"]` whose `idref` no longer
  /// resolves. These are the XMRefs minted by
  /// `amsmath::rearrange_ams_split` to mirror the flattened cell
  /// sequence inside an `XMDual(XMWrap(refs), XMArray(cells))`. The
  /// math parser can later absorb some cells (typically inserted
  /// MULOP times-ops on `\mathcal{L}\rho` chains) into wrapping
  /// XMApps, dropping their xml:id from the live DOM and leaving
  /// the sibling XMRefs dangling. Left in place, each dangling
  /// XMRef trips three separate diagnostics later — math parser's
  /// read_xmref Warn, finalize's mark_xmnode_visibility Warn, and
  /// post-process's mark_xm_node_visibility Error.
  ///
  /// We restrict the sweep to the `_split_ref` marker so refs from
  /// other provenance (base_xmath `\lx@dual`, renamed-id cases like
  /// declare_test's `S1.Ex1.m1.1` → `.1a` rename) stay untouched.
  ///
  /// Content-preserving: XMRefs are structural cross-references,
  /// not author body, and the math parser has already absorbed the
  /// referenced cell into the visible XMArray branch — no glyph or
  /// formula material is lost.
  pub fn prune_dangling_split_xmrefs(&mut self) -> Result<()> {
    // `//ltx:XMRef[@_split_ref or @_mf_ref]` and `//ltx:XMRef[@idref]`, walked (#802).
    let is_xmref = |n: &Node| xml::is_ltx_element(n, "XMRef");
    let xmrefs = self.find_elements(|n| {
      is_xmref(n) && (n.has_attribute_no_ns("_split_ref") || n.has_attribute_no_ns("_mf_ref"))
    });
    for xmref in xmrefs {
      let idref = match xmref.get_attribute("idref") {
        Some(id) => id,
        None => continue,
      };
      if self.lookup_id(&idref).is_none() && xmref.get_parent().is_some() {
        self.remove_node(xmref);
      }
    }
    // Broader sweep: any XMRef pointing to a canonical math node id
    // `S<N>.E<M>.m1.<K>...` that no longer resolves. These are minted
    // by base_xmath::add_column_to_math_fork during rearrange_ams_*
    // (align/gather/multline), but unlike `_split_ref` they aren't
    // marked. The math parser absorbs cells later, leaving the refs
    // dangling and triggering the `Error:expected:id` cascade in
    // post-processing.
    //
    // We restrict the regex to the equation-numbered form (E<digit>,
    // not Ex<digit>) so declare_test's renamed-id case
    // (`S1.Ex1.m1.1` → `.1a`) stays untouched. canvas papers using
    // `\begin{equation}` produce `E1`/`E2`/... ids.
    static RE_MATH_ID: LazyLock<Regex> =
      LazyLock::new(|| Regex::new(r"^S\d+\.E\d+\.m\d+\.").unwrap());
    let xmrefs2 = self.find_elements(|n| is_xmref(n) && n.has_attribute_no_ns("idref"));
    for xmref in xmrefs2 {
      // Skip if already pruned via _split_ref sweep above.
      if xmref.get_parent().is_none() {
        continue;
      }
      let idref = match xmref.get_attribute("idref") {
        Some(id) => id,
        None => continue,
      };
      if RE_MATH_ID.is_match(&idref) && self.lookup_id(&idref).is_none() {
        // Safety guard: NEVER drop a ref that is an OPERAND of an XMApp.
        // Removing it would corrupt the application — e.g. an `\lx@dual`
        // content arm `XMApp(probability, XMRef)` would lose its argument,
        // emitting a malformed `apply(probability)` with no operand (silent
        // content-MathML corruption; witnessed on `aligned`+`\Pr(a,b|c)`,
        // docs/reproducers/class_b_aligned_pr_xmref.tex). Such content-arm
        // refs are essential shared links — they are NEVER the redundant
        // MathFork/`_split_ref` mirrors this sweep targets (those live in
        // XMWrap/XMArray, not as XMApp operands). Leave it dangling so the
        // faithful "No node found" Warn (`mark_xmnode_visibility`) fires
        // rather than silently corrupting the content tree.
        if let Some(parent) = xmref.get_parent()
          && get_node_qname(&parent) == pin!("ltx:XMApp")
        {
          let kids = parent.get_child_elements();
          let is_operand = kids
            .iter()
            .position(|k| *k == xmref)
            .is_some_and(|pos| pos > 0);
          if is_operand {
            continue;
          }
        }
        self.remove_node(xmref);
      }
    }
    Ok(())
  }

  /// Reduce any ltx:XMDual's to just the visible branch, if the other is not visible
  /// (according to markXMNodeVisibility)
  /// If we could be 100% sure that the marking had stayed consistent (after various doc surgery)
  /// we could avoid re-marking, but we'd better be sure before removing nodes!
  pub fn prune_xmduals(&mut self) -> Result<()> {
    // RE-mark visibility!
    self.mark_xmnode_visibility()?;
    let pruned = self.prune_marked_xmduals();
    self.idref_index = None;
    pruned
  }

  /// `prune_xmduals`' loop, over the marked visibility; `idref_index` lives only while it runs.
  fn prune_marked_xmduals(&mut self) -> Result<()> {
    // will reversing keep from problems removing nodes from trees that already have been removed?
    for dual in self
      .findnodes("descendant-or-self::ltx:XMDual", None)
      .into_iter()
      .rev()
    {
      let mut dual_children = xml::element_nodes(&dual);
      // Defensive: an XMDual should always have presentation +
      // content children, but a malformed math parse (post-ambiguity
      // collapse) can yield <2. Skip rather than panic.
      // Witness 2110.10033 (panicked at document.rs:3120, post-fix
      // continuation of earlier guard at document.rs:2993).
      let Some(presentation) = dual_children.pop() else {
        continue;
      };
      let Some(content) = dual_children.pop() else {
        continue;
      };
      if self
        .findnode("descendant-or-self::*[@_pvis or @_cvis]", Some(&content))
        .is_none()
      {
        // content never seen
        self.collapse_xmdual(dual, presentation)?;
      } else if self
        .findnode(
          "descendant-or-self::*[@_pvis or @_cvis]",
          Some(&presentation),
        )
        .is_none()
      {
        // pres.
        self.collapse_xmdual(dual, content)?;
      } else {
        // compact aligned structures, where possible
        self.compact_xmdual(dual, content, Some(presentation))?;
      }
    }
    Ok(())
  }

  fn compact_xmdual(
    &mut self,
    dual: Node,
    content: Node,
    presentation: Option<Node>,
  ) -> Result<()> {
    // Perl: our $content_transfer_overrides = { decl_id, meaning, name, omcd };
    // Perl: our $dual_transfer_overrides = { decl_id, meaning, name, omcd, xml:id, role };
    static CONTENT_TRANSFER: LazyLock<HashSet<&'static str>> =
      LazyLock::new(|| HashSet::from_iter(["decl_id", "meaning", "name", "omcd"]));
    static DUAL_TRANSFER: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
      HashSet::from_iter(["decl_id", "meaning", "name", "omcd", "xml:id", "role"])
    });

    let presentation = match presentation {
      Some(p) => p,
      None => return Ok(()),
    };
    let c_name = with_node_qname(&content, |n| n.to_string());
    let p_name = with_node_qname(&presentation, |n| n.to_string());

    // Case 1: Quick fix — merge two tokens (Perl compactXMDual L1588-1593).
    // Perl has NO id cleanup here: mergeAttributes deliberately TRANSFERS the
    // content/dual xml:id onto the surviving presentation token (unRecordID +
    // recordID, L1308-1313), keeping refs to that id resolvable. A former
    // Rust-only "remove the leaked content id" block contradicted that — and
    // was dead anyway (its bare has/get/remove_attribute("xml:id") calls
    // always missed the namespaced attribute).
    if c_name == "ltx:XMTok" && p_name == "ltx:XMTok" {
      let mut pres = presentation;
      self.merge_attributes(&content, &mut pres, Some(&CONTENT_TRANSFER))?;
      self.merge_attributes(&dual, &mut pres, Some(&DUAL_TRANSFER))?;
      // Unlink presentation from dual before replacing, since presentation is a child of dual
      pres.unlink();
      self.replace_node(dual, vec![pres])?;
      return Ok(());
    }

    // Case 2: Compact mirror XMApp nodes
    if c_name != "ltx:XMApp" || p_name != "ltx:XMApp" {
      return Ok(());
    }
    let content_args = xml::element_nodes(&content);
    let pres_args = xml::element_nodes(&presentation);
    if content_args.len() != pres_args.len() {
      return Ok(());
    }
    let n_args = content_args.len();

    // Walk the corresponding children, double-check they are referenced in the same order
    enum NewArg {
      Single(Node),
      Pair(Node, Node), // (content_arg, pres_arg) — to be merged
    }
    let mut new_args: Vec<NewArg> = Vec::with_capacity(n_args);
    for (c_arg, p_arg) in content_args.into_iter().zip(pres_args) {
      if let Some(c_idref) = c_arg.get_attribute("idref")
        && c_idref == p_arg.get_attribute_ns("id", XML_NS).unwrap_or_default()
      {
        new_args.push(NewArg::Single(p_arg));
        continue;
      }
      if let Some(p_idref) = p_arg.get_attribute("idref")
        && p_idref == c_arg.get_attribute_ns("id", XML_NS).unwrap_or_default()
      {
        new_args.push(NewArg::Single(c_arg));
        continue;
      }
      // We can handle content-side XMToks to any XM* presentation subtree
      let c_arg_name = with_node_qname(&c_arg, |n| n.to_string());
      if c_arg_name != "ltx:XMTok" {
        return Ok(()); // Can't compact this structure
      }
      new_args.push(NewArg::Pair(c_arg, p_arg));
    }

    // If we made it here, this dual has two mirrored applications — compact it.
    let mut parent = match dual.get_parent() {
      Some(p) => p,
      None => return Ok(()),
    };
    let mut compact_apply = self.open_element_at(&mut parent, "ltx:XMApp", None, None)?;
    for n_arg in new_args {
      let mut node = match n_arg {
        NewArg::Single(n) => n,
        NewArg::Pair(c_arg, mut p_arg) => {
          self.merge_attributes(&c_arg, &mut p_arg, Some(&CONTENT_TRANSFER))?;
          p_arg
        },
      };
      node.unlink();
      compact_apply.add_child(&mut node)?;
    }
    // Migrate dual attributes to the new XMApp
    self.merge_attributes(&dual, &mut compact_apply, Some(&DUAL_TRANSFER))?;
    // Direct DOM swap: replace dual with compact_apply without re-creating nodes.
    // Perl uses replaceChild which is a direct swap; replace_tree calls append_tree
    // which re-creates elements and fires afterOpen/afterClose hooks a second time.
    compact_apply.unlink();
    let mut dual_mut = dual;
    dual_mut.add_prev_sibling(&mut compact_apply).ok();
    self.remove_node(dual_mut);
    Ok(())
  }

  /// Replace an XMDual with one of its branches
  fn collapse_xmdual(&mut self, dual: Node, mut branch: Node) -> Result<()> {
    // The other branch is not visible, nor referenced,
    // but the dual may have an id and be referenced
    if let Some(dualid) = dual.get_attribute_ns("id", XML_NS) {
      self.unrecord_id(&dualid); // We'll move or remove the ID from the dual
      if let Some(branchid) = branch.get_attribute_ns("id", XML_NS) {
        // branch has id too! Change dualid refs to branchid (Perl's `//*[@idref='$dualid']`, Document.pm:1643, #802)
        // No freed handle can be here: remove_node unindexes a subtree's references before discard_subtree frees it.
        let mut refs = self.idref_index().remove(&dualid).unwrap_or_default();
        for tref in &mut refs {
          tref.set_attribute("idref", &branchid)?;
        }
        self.idref_index().entry(branchid).or_default().extend(refs);
      } else {
        // Assign the dual's id to the branch. Record first so we
        // receive a deduplicated id if something else claimed it
        // between the `unrecord_id` above and now — write the
        // deduped value, not the original.
        let deduped = self.record_id_with_node(&dualid, &branch);
        branch.set_attribute("xml:id", &deduped)?;
      }
    }
    // An operator's role says how its application prints: `0.3 (sys)`, its second part a POSTFIX (siunitx).
    if dual.get_prev_element_sibling().is_none()
      && dual
        .get_parent()
        .is_some_and(|parent| get_node_qname(&parent) == pin!("ltx:XMApp"))
      && !branch.has_attribute_no_ns("role")
      && let Some(role) = dual.get_attribute("role")
    {
      branch.set_attribute("role", &role)?;
    }
    // Direct DOM swap: Perl uses replaceChild (no re-creation, no hooks fired twice)
    let mut dual_mut = dual;
    dual_mut.add_prev_sibling(&mut branch).ok();
    self.remove_node(dual_mut);
    Ok(())
  }

  /// `idref_index`, built by one walk of the document on first use.
  fn idref_index(&mut self) -> &mut HashMap<String, Vec<Node>> {
    if self.idref_index.is_none() {
      let mut index: HashMap<String, Vec<Node>> = HashMap::default();
      for node in self.find_elements(|n| n.has_attribute_no_ns("idref")) {
        if let Some(idref) = node.get_attribute_no_ns("idref") {
          index.entry(idref).or_default().push(node);
        }
      }
      self.idref_index = Some(index);
    }
    self.idref_index.get_or_insert_default()
  }

  /// Take `node` out of `idref_index` (when one is live), before it is freed or its `idref` changes.
  fn unindex_idref(&mut self, node: &Node) {
    if let Some(index) = self.idref_index.as_mut()
      && let Some(idref) = node.get_attribute_no_ns("idref")
      && let Some(refs) = index.get_mut(&idref)
    {
      // O(references to this idref) per removed node: a bucket is a dual's few references.
      refs.retain(|tref| tref != node);
    }
  }

  /// Put `node` into `idref_index` (when one is live) under its current `idref`.
  fn index_idref(&mut self, node: &Node) {
    if let Some(index) = self.idref_index.as_mut()
      && let Some(idref) = node.get_attribute_no_ns("idref")
    {
      index.entry(idref).or_default().push(node.clone());
    }
  }

  //**********************************************************************
  /// Record the Box that created this node.
  pub fn set_node_box(&mut self, node: &Node, digested: Digested) {
    let nodeid = node.to_hashable();
    self.node_boxes.insert(nodeid, digested);
  }

  pub fn get_node_box(&self, node: &Node) -> Option<Digested> {
    if node.get_type() == Some(NodeType::ElementNode) {
      let nodeid = node.to_hashable();
      self.node_boxes.get(&nodeid).cloned()
    } else {
      None
    }
  }

  //**********************************************************************
  /// Record the Font of a node
  pub fn set_node_font(&mut self, node: &mut Node, font: &Font) -> Result<()> {
    let fontid = font.to_hashable();
    node.set_attribute("_font", &fontid.to_string())?;
    // try to avoid aggressive clones, when unnecessary
    match self.node_fonts.get(&fontid) {
      None => {
        self.node_fonts.insert(fontid, font.clone());
      },
      Some(v) => {
        if v != font {
          self.node_fonts.insert(fontid, font.clone());
        }
      },
    }
    Ok(())
  }

  pub fn copy_node_font(&mut self, from: &Node, to: &mut Node) -> Result<()> {
    if let Some(fontid) = from.get_attribute("_font") {
      to.set_attribute("_font", &fontid)?;
    }
    Ok(())
  }

  /// Possibly a sign of a design flaw; Set the node's font & all children that HAD the same font.
  pub fn merge_node_font_rec(&mut self, node: &Node, font: &Font) -> Result<()> {
    let oldfont = self.get_node_font(node);
    let props = oldfont.purestyle_changes(font);
    let mut nodes = VecDeque::new();
    nodes.push_front(node.clone());
    while let Some(mut n) = nodes.pop_front() {
      if n.get_type() == Some(NodeType::ElementNode) {
        let font = &self.get_node_font(&n).merge_ref(&props);
        self.set_node_font(&mut n, font)?;
        for child in n.get_child_nodes() {
          nodes.push_back(child);
        }
      }
    }
    Ok(())
  }

  pub fn set_box_font(&mut self, node: &mut Node) -> Result<()> {
    if let Some(ref thisbox) = self.box_to_absorb
      && let Some(font) = thisbox.get_font()?
    {
      let todo_font_clone = (*font).clone();
      self.set_node_font(node, &todo_font_clone)?;
    }
    Ok(())
  }

  pub fn get_node_font(&self, node: &Node) -> &Font {
    if let Some(element) = xml::closest_element(node) {
      // Use the closest element (for text nodes, this is the parent element); the id is read in place, not copied
      // (`_font` is read on every text chunk: docs/performance/PERFORMANCE.md P11).
      // Tolerate non-numeric `_font` attributes — they can occur when
      // a corrupted property propagates across reversion (driver:
      // 2304.07380 panicked at parse::<u64>().unwrap()). Fall through
      // to the default font instead of aborting the run.
      if let Some(Ok(id)) = element.with_attribute(c"_font", str::parse::<u64>)
        && let Some(fnt) = self.node_fonts.get(&id)
      {
        return fnt;
      }
    }
    &FONT_TEXT_DEFAULT
  }

  /// Decode a _font hash string to a Font object
  pub fn decode_font(&self, font_hash: &str) -> Option<&Font> {
    font_hash
      .parse::<u64>()
      .ok()
      .and_then(|id| self.node_fonts.get(&id))
  }

  pub fn has_node_font(&self, node: &Node) -> bool {
    match xml::closest_element(node) {
      Some(element) => element.has_attribute("_font"),
      _ => false,
    }
  }

  pub fn get_node_language(&self, node: &Node) -> String {
    let mut node_ref = node;
    let mut current;
    loop {
      if node_ref.get_type() != Some(NodeType::ElementNode) {
        break;
      }
      // `xml:lang` is stored namespaced (local name "lang"); the string
      // accessor `get_attribute("xml:lang")` always returns None — read it via
      // the XML namespace. (Same libxml footgun as xml:id; see
      // docs/archive/XMLID_ACCESSOR_AUDIT_2026-06-08.md.)
      if let Some(lang) = node_ref.get_attribute_ns("lang", XML_NS) {
        return lang;
      }
      // Perl `getNodeLanguage` reads `_font` off the SAME (walked) ancestor,
      // not the original node — use `node_ref`, not `node`. Be robust against a
      // missing/foreign _font property (Perl PR #2767): never panic on a
      // non-numeric font id.
      if let Some(Ok(id)) = node_ref.with_attribute(c"_font", str::parse::<u64>)
        && let Some(font) = self.node_fonts.get(&id)
        && let Some(lang) = font.get_language()
      {
        return lang.to_string();
      }
      match node_ref.get_parent() {
        Some(parent) => {
          current = parent;
          node_ref = &current;
        },
        _ => {
          break;
        },
      }
    }
    String::from("en")
  }

  // sub decodeFont {
  //   my ($self, $fontid) = @_;
  //   return $$self{node_fonts}{$fontid} || LaTeXML::Common::Font->textDefault(); }

  /// Remove a node from the document (from it's parent).
  ///
  /// Two pieces of bookkeeping come with it: the `xml:id` of the node and of
  /// every descendant is un-recorded, so the ids are free for reuse and no
  /// dangling reference is left behind; and if the insertion point was inside
  /// what is being removed, it is rescued up to the parent — otherwise the
  /// document would go on building into a detached subtree.
  ///
  /// The node's box leaves the boxes of its parent and of the parent's
  /// auto-opened ancestors (Perl `removeNode` → `removeNodeBox`,
  /// Document.pm:1788-1789): what the node contributed to them is gone.
  pub fn remove_node(&mut self, node: Node) {
    self.remove_node_with_box_action(node, NodeBoxAction::Unlink)
  }

  /// [`remove_node`](Self::remove_node) for a node whose content lives on in
  /// another node, so its box stays in the boxes it is part of: a copy
  /// (`append_tree`; Perl's `appendChild` moves the node itself — `\sideset`'s
  /// nucleus, amsmath), a renamed node, a token a math ligature merged, a node
  /// its replacements stand for (Perl's `replaceChild` has moved it into a
  /// document fragment, where `removeNodeBox` finds no element to update).
  /// Unlinking these boxes took pieces out of the reversions that `tex=` is
  /// read from (KNOWN_PERL_ERRORS #272).
  pub fn remove_node_keeping_box(&mut self, node: Node) {
    self.remove_node_with_box_action(node, NodeBoxAction::Keep)
  }

  /// The shared body of [`remove_node`](Self::remove_node) and
  /// [`remove_node_keeping_box`](Self::remove_node_keeping_box): `box_action`
  /// says whether the node's box is unlinked from its enclosing boxes.
  fn remove_node_with_box_action(&mut self, node: Node, box_action: NodeBoxAction) {
    let mut chopped: bool = self.node == node; // Note if we're removing insertion point
    if node.get_type() == Some(NodeType::ElementNode) {
      // If an element, do ID bookkeeping.
      if let Some(id) = node.get_attribute_ns("id", XML_NS) {
        self.unrecord_id(&id);
      }
      self.unindex_idref(&node);
      if box_action == NodeBoxAction::Unlink
        && let Some(nodebox) = self.get_node_box(&node)
        && let Some(parent) = node.get_parent()
      {
        self.remove_node_box(&parent, &nodebox);
      }
      for child in node.get_child_nodes() {
        chopped = chopped || self.remove_node_aux(child);
      }
    }
    if let Some(parent) = node.get_parent() {
      if chopped {
        // Don't remove insertion point!
        self.set_node(&parent);
      }
      // Perl's `removeChild` hands the node to XML::LibXML's proxy GC, which
      // frees it with the last reference. Here an unlinked node whose
      // `node->doc` is still set is freed by NOBODY (the fork's `Drop` frees
      // only doc-less nodes, and `xmlFreeDoc` never reaches an orphan), so a
      // bare `unlink` leaked every removed subtree for the process lifetime:
      // ~5-6 MB per tikz picture of pgfsys transient `svg:g` groups dropped
      // by `collapse_svg_group`, eager and streaming alike (pgf-PeriodicTable
      // n8: the glibc heap climbed 11 → 47 MB across eight spilled tables and
      // the manual reached 742 MB of orphans by fragment 256). The ids are
      // unrecorded above, so `discard_subtree`'s contract holds.
      self.discard_subtree(node);
    }
  }

  fn remove_node_aux(&mut self, node: Node) -> bool {
    let mut chopped = self.node == node;
    if node.get_type() == Some(NodeType::ElementNode) {
      // If an element, do ID bookkeeping.
      if let Some(id) = node.get_attribute_ns("id", XML_NS) {
        self.unrecord_id(&id);
      }
      self.unindex_idref(&node);
      for child in node.get_child_nodes() {
        chopped = chopped || self.remove_node_aux(child);
      }
    }
    chopped
  }

  //**********************************************************************
  // Inserting new nodes at random points into the document,
  // typically, later in the process or during some kind of rearrangement.

  // This is a somewhat strange situation; There are commands and environments
  // that do some interesting thing to their contents. This include things like
  // center, flushleft, or rotate, or ...
  // Naively one is tempted to create a containing block with appropriate type &
  // attributes. However, since these things can be allowed in so many places
  // by LaTeX, that one has a difficult time creating a sensible document model.
  // The purpose of transformingBlock is to set the contents (possibly creating a
  // consistent <p> around them, if called for), and returning the list of newly
  // created nodes. These nodes can then have appropriate attributes added as
  // needed for each specific case.

  // Since this situation can occur in both LaTeX and AmSTeX type documents,
  // we'll put it in the TeX pool so it can be reused.

  // Tricky bit for creating nodes late in the game,

  ////// See createElementAt
  /// This opens a new element at the _specified_ point, rather than the current insertion point.
  /// This is useful during document rearrangement or augmentation that may be needed later
  /// in the process.
  pub fn open_element_at(
    &mut self,
    point: &mut Node,
    qname: &str,
    attributes: Option<HashMap<String, String>>,
    font_opt: Option<Font>,
  ) -> Result<Node> {
    self.open_element_at_with_box(point, qname, attributes, font_opt, None)
  }

  /// [`open_element_at`](Self::open_element_at) with Perl's `_box` attribute:
  /// `requested_box` is the box the new node records, ahead of the insertion
  /// point's box and the box being absorbed (Document.pm:1861).
  fn open_element_at_with_box(
    &mut self,
    point: &mut Node,
    qname: &str,
    attributes: Option<HashMap<String, String>>,
    mut font_opt: Option<Font>,
    requested_box: Option<Digested>,
  ) -> Result<Node> {
    // Font resolution priority (matching Perl's openElement/openElementAt):
    // 1. Explicit font_opt parameter
    // 2. _font attribute in attributes hash
    // 3. box_to_absorb.get_font() — the font of the current box being absorbed (Perl:
    //    $attributes{_box} = $LaTeXML::BOX; $font = $attributes{_box}->getFont)
    // 4. Insertion point's font (final fallback, handled later)
    if font_opt.is_none()
      && let Some(ref attrs) = attributes
      && let Some(fontid) = attrs.get("_font")
    {
      // Tolerate non-numeric `_font` attributes — see get_node_font
      // for the same defensive read; same panic site, different
      // call. Driver: 2406.14188.
      if let Ok(id) = fontid.parse::<u64>() {
        font_opt = self.node_fonts.get(&id).cloned();
      }
    }
    if font_opt.is_none()
      && let Some(ref digested) = self.box_to_absorb
      && let Ok(Some(font)) = digested.get_font()
    {
      font_opt = Some((*font).clone());
    }
    let (decoded_ns, tag) = model::decode_qname(qname)?;
    let mut newnode;
    // box = self.node_boxes.get(box);    // may already be the string key
    // If this will be the document root node, things are slightly more involved.
    if point.get_type() == Some(NodeType::DocumentNode) {
      // First node! (?)
      Debug!("adding schema declaration, new node will be : {}", tag);
      model::add_schema_declaration(self);
      newnode = Node::new(&tag, None, &self.document)?;
      self.record_constructed_node(&newnode);
      self.document.set_root_element(&newnode);
      for node in &mut self.pending {
        newnode.add_prev_sibling(node)?; // Add saved comments, PI's
      }

      if let Some(ns) = decoded_ns {
        // Here, we're creating the initial, document element, which will hold ALL of
        // the namespace declarations. If there is a default namespace (no
        // prefix), that will also be declared, and applied here. However, if
        // there is ALSO a prefix associated with that namespace, we have to declare it
        // FIRST due to the (apparently) buggy way that XML::LibXML works with
        // namespaces in setAttributeNS.
        let prefix_opt = model::get_document_namespace_prefix(&ns, false, false);
        let attprefix_opt = model::get_document_namespace_prefix(&ns, true, true);
        if prefix_opt.is_none()
          && let Some(attprefix_sym) = attprefix_opt
        {
          let attr_ns_node = arena::with(attprefix_sym, |attprefix| {
            Namespace::new(attprefix, &ns, &mut newnode)
          })
          .unwrap();
          newnode.set_namespace(&attr_ns_node)?;
        }
        // TODO: Figure out a better way to achieve the "activate" effect in
        // XML:LibXML::Element it seems just creating the namespace without
        // setting it is equivalent ??
        let ns_node = Namespace::new("", &ns, &mut newnode).unwrap();
        newnode.set_namespace(&ns_node)?;
      }
    } else {
      if font_opt.is_none() {
        font_opt = Some(self.get_node_font(point).clone());
      }
      newnode = self.open_element_internal(point, decoded_ns, &tag)?;
    }

    // Source-locator stamping (`--source-map`, issues #47/#92). `open_element_at`
    // is the shared element-creation primitive (plain `open_element`, math, and
    // alignment all route here), so stamping here covers them uniformly —
    // including the `ltx:Math` wrapper that bypasses `open_element`. Off by
    // default; the cheap gate keeps the normal path free.
    if state::source_map_enabled() {
      self.stamp_source_locator(&newnode, qname);
    }

    if let Some(attrs) = attributes {
      let mut sorted_keys = attrs.keys().map(String::as_str).collect::<Vec<_>>();
      sorted_keys.sort_unstable();
      for key in sorted_keys {
        if key == "font" || key == "locator" {
          continue;
        }
        self.set_attribute(&mut newnode, key, &attrs[key])?;
      }
    }
    if let Some(font) = font_opt {
      self.set_node_font(&mut newnode, &font)?;
    }

    // Perl Document.pm:1861-1862: the new node's box is the requested `_box`
    // (`openElement` passes `$LaTeXML::BOX`), else the insertion point's box,
    // else `$LaTeXML::BOX`; and `appendNodeBox` records it on the new node AND
    // extends the box of every auto-opened ancestor with it, so an auto-opened
    // `ltx:picture` or `svg:foreignObject` measures everything opened inside it,
    // not just the box that opened it (batch 56iy's residual). Guard:
    // `node_box_append::*`. (A `Digested` clone is an `Rc` clone.)
    let node_box = requested_box
      .or_else(|| self.get_node_box(point))
      .or_else(|| self.box_to_absorb.clone());
    // A fresh node holds only this box (its pointer key may be a freed node's
    // stale entry, which must not combine with it); the walk then goes on
    // from the parent, as Perl's `appendNodeBox` finds the new node holding it.
    if let Some(node_box) = node_box {
      self
        .node_boxes
        .insert(newnode.to_hashable(), node_box.clone());
      if let Some(parent) = newnode.get_parent()
        && is_autoopened_element(&parent)
      {
        self.append_node_box(&parent, &node_box);
      }
    }

    // Debug!(
    //   s!("Inserting {:?} into {:?}", get_node_qname(&newnode), get_node_qname(point))
    // );

    // Run afterOpen operations
    self.after_open(&mut newnode)?;

    Ok(newnode)
  }

  fn open_element_internal(
    &mut self,
    point: &mut Node,
    ns_opt: Option<String>,
    tag: &str,
  ) -> Result<Node> {
    // TODO:
    //
    // I am seriously irritated by the XML namespace and the confusion of the "default#"
    // tricks and libxml2's custom decisions about namespace interactions
    //
    // I have "hacked together" a working flow for now, but I expect to
    // encounter bugs related to the shortcuts taken here. I would welcome a
    // redesign       that simplifies the namespace logic dramatically.

    // An element added to a text node is merged away and freed by libxml, losing
    // it and its subtree silently; Perl dies here (no `addNewChild` on a Text, #1034).
    if point.get_type() == Some(NodeType::TextNode) {
      let message = s!("cannot insert element {tag:?} into a text node");
      Error!("malformed", tag, message.clone());
      return Err(message.into());
    }
    let new_ns = match ns_opt {
      Some(ns_uri) => {
        match point.lookup_namespace_prefix(&ns_uri) {
          // namespace not already declared?
          None => {
            if let Some(prefix) = model::get_document_namespace_prefix(&ns_uri, false, false) {
              if prefix != pin!("") {
                let mut root = self.document.get_root_element().unwrap();
                match arena::with(prefix, |prefix_str| {
                  Namespace::new(prefix_str, &ns_uri, &mut root)
                }) {
                  Ok(ns) => Some(ns),
                  Err(_) => {
                    // The namespace already exists on root (declared by an
                    // earlier element of the same namespace — e.g. a prior
                    // tikz/SVG picture) but `lookup_namespace_prefix` did not
                    // find it from this deeply-nested insertion point. Recover
                    // by reusing the root declaration (or creating it on the
                    // insertion point), exactly as the already-declared branch
                    // below — do NOT drop the namespace. Witness 1802.00756:
                    // a `tikzpicture` inside a nested `gather*`/`minipage`/
                    // `figure*` emitted 14× "failed to create namespace: svg"
                    // and the `<svg:svg>`/`<svg:g>` lost their namespace.
                    arena::with(prefix, |prefix_str| {
                      let found = root
                        .get_namespace_declarations()
                        .into_iter()
                        .find(|ns| ns.get_prefix() == prefix_str);
                      if found.is_none() {
                        Namespace::new(prefix_str, &ns_uri, point).ok()
                      } else {
                        found
                      }
                    })
                  },
                }
              } else {
                // default namespace?
                None
              }
            } else {
              // default namespace?
              None
            }
          },
          Some(prefix) => {
            if !prefix.is_empty() {
              let mut root = self.document.get_root_element().unwrap();
              match Namespace::new(&prefix, &ns_uri, &mut root) {
                Ok(ns) => Some(ns),
                Err(_) => {
                  // Namespace already exists on root — find and reuse it.
                  // We search declarations then fall back to creating on the
                  // insertion point (which inherits from root).
                  let found = root
                    .get_namespace_declarations()
                    .into_iter()
                    .find(|ns| ns.get_prefix() == prefix);
                  if found.is_none() {
                    // Try creating on the insertion point instead
                    Namespace::new(&prefix, &ns_uri, point).ok()
                  } else {
                    found
                  }
                },
              }
            } else {
              // default namespace?
              None
            }
          },
        }
      },
      None => None,
    };

    let no_ns = new_ns.is_none();
    let mut newnode = match Node::new(tag, new_ns.clone(), &self.document) {
      Ok(n) => n,
      Err(_) => {
        // libxml2 rejected the tag (e.g. NUL byte, malformed name).
        // Bail out of element creation rather than aborting; caller
        // can recover. Driver: 2304.07380 panic at Node::new unwrap.
        let message = s!("failed to create element {:?}", tag);
        Error!("document", "open_element_internal", message);
        return Err(message.into());
      },
    };
    point.add_child(&mut newnode)?;
    if no_ns {
      // When no explicit namespace was determined (default namespace element),
      // try to find the root's default namespace first. This prevents inheriting
      // the parent's namespace when inside a different namespace context (e.g.,
      // SVG elements getting svg: prefix on LaTeXML elements like Math/XMath).
      let root_ns = self
        .document
        .get_root_element()
        .and_then(|r| r.get_namespace());
      let parent_ns = point.get_namespace();
      if let Some(ref rns) = root_ns {
        // Use root's namespace for default-namespace elements
        let _ = newnode.set_namespace(rns);
      } else if let Some(ns) = parent_ns {
        // Fallback: inherit from parent (original behavior)
        newnode.set_namespace(&ns)?;
      }
    } else if let Some(ref ns) = new_ns {
      // For explicitly namespaced elements (e.g., svg:svg), ensure the namespace
      // is set after add_child — Node::new may not properly bind the namespace
      // when the Namespace was retrieved from get_namespace_declarations().
      let _ = newnode.set_namespace(ns);
    }

    self.record_constructed_node(&newnode);
    if tag == "note" && notes::is_ltx_note(&newnode) {
      self.record_note(&newnode);
    }
    Ok(newnode)
  }

  /// Whenever a node has been created using openElementAt,
  /// closeElementAt ought to be used to close it, when you're finished inserting into $node.
  /// Basically, this just runs any afterClose operations.
  pub fn close_element_at(&mut self, node: &mut Node) -> Result<()> { self.after_close(node) }

  pub fn after_open(&mut self, node: &mut Node) -> Result<()> {
    // Streaming pass 1: the root's LATE hooks are deferred to
    // end-of-digestion (their eager semantics are "digestion complete") but
    // its early/normal hooks — structural work like the pending-resource
    // drain, which mid-digestion consumers depend on — still run at open.
    // See the `defer_root_after_open` field docs.
    if self.defer_root_after_open && self.document.get_root_element().as_ref() == Some(node) {
      let savenode = self.node.clone();
      self.set_node(node);
      let node_qname = get_node_qname(node);
      let box_opt = self.get_node_box(node);
      let (prompt, _late) = self.get_tag_action_list_parts(node_qname, TagOptionName::AfterOpen);
      for action in prompt {
        action(self, node, box_opt.as_ref())?;
      }
      self.set_node(&savenode);
      return Ok(());
    }
    // Set current point to this node, just in case the afterOpen's use it.
    let savenode = self.node.clone();
    self.set_node(node);
    let node_qname = get_node_qname(node);
    // Perl: my $box = getNodeBox($self, $node);
    let box_opt = self.get_node_box(node);
    for action in self.get_tag_action_list(node_qname, TagOptionName::AfterOpen) {
      action(self, node, box_opt.as_ref())?;
    }
    self.set_node(&savenode);
    Ok(())
  }

  pub fn after_close(&mut self, node: &mut Node) -> Result<()> {
    if !self.waiting_anchors.is_empty() {
      self.anchors_alone(node)?;
    }
    // Should we set point to this node? (or to last child, or something ??
    let savenode = self.node.clone();
    let node_qname = get_node_qname(node);
    // Perl: my $box = getNodeBox($self, $node);
    let box_opt = self.get_node_box(node);
    for action in self.get_tag_action_list(node_qname, TagOptionName::AfterClose) {
      action(self, node, box_opt.as_ref())?;
    }
    // (unless a hook removed the node it stood on — algorithm2e's listing drops an empty line the close walk began
    // in — where `remove_node` already moved the point)
    if !savenode.is_null() {
      self.set_node(&savenode);
    }
    Ok(())
  }

  //**********************************************************************
  // Appending clones of nodes

  // Inserting clones of nodes into the document.
  // Nodes that exist in some other part of the document (or some other document)
  /// Append COPIES of `new_children` under `node`.
  ///
  /// Cloning rather than moving is what makes this usable on nodes that belong
  /// to another document — moving them would remove them from it. Three things
  /// are repaired on the way in: document fragments are expanded to their
  /// children, the namespace structure is rebuilt clean (libxml2 otherwise has
  /// a tendency to introduce annoying "default" namespace prefix
  /// declarations), and every `xml:id` in the copy is rewritten to a fresh id,
  /// with internal references remapped to match — otherwise the copy would
  /// duplicate the original's ids.
  // # Should have variants here for prepend, insert before, insert after.... ???
  pub fn append_clone(&mut self, node: &mut Node, new_children: Vec<Node>) -> Result<()> {
    // Expand any document fragments
    let new_children = new_children
      .into_iter()
      .flat_map(|child| {
        if child.get_type() == Some(NodeType::DocumentFragNode) {
          child.get_child_nodes()
        } else {
          vec![child]
        }
      })
      .collect::<Vec<Node>>();
    // Now find all xml:id's in the new_children and record replacement id's for them
    let mut id_map = HashMap::default();
    // Find all id's defined in the copy and change the id.
    // Note: XPath ".//@xml:id" can fail to find namespace-qualified attributes.
    // Use DOM walking as fallback to ensure all ids are found.
    for child in new_children.iter() {
      let mut xpath_ids: Vec<String> = self.findvalues(".//@xml:id", Some(child));
      if xpath_ids.is_empty() {
        // Fallback: walk DOM to find xml:id attributes
        Self::collect_xml_ids_from(child, &mut xpath_ids);
      }
      for id in xpath_ids {
        id_map.insert(id.clone(), self.modify_id(id));
      }
    }
    // Now do the cloning (actually copying) and insertion.
    self.append_clone_aux(node, new_children, &mut id_map)
  }

  /// Walk DOM to collect xml:id attribute values (fallback when XPath fails).
  fn collect_xml_ids_from(node: &Node, ids: &mut Vec<String>) {
    if let Some(id) = node.get_attribute("xml:id") {
      ids.push(id);
    } else if let Some(id) = node.get_attribute_ns("id", XML_NS) {
      ids.push(id);
    }
    for child in node.get_child_nodes() {
      if child.get_type() == Some(NodeType::ElementNode) {
        Self::collect_xml_ids_from(&child, ids);
      }
    }
  }

  fn append_clone_aux(
    &mut self,
    node: &mut Node,
    new_children: Vec<Node>,
    id_map: &mut HashMap<String, String>,
  ) -> Result<()> {
    for child in new_children.into_iter() {
      match child.get_type() {
        Some(NodeType::ElementNode) => {
          let mut new = self.open_element_internal(
            node,
            child.get_namespace().map(|ns| ns.get_href()),
            &child.get_name(),
          )?;
          // Key order: `get_attributes` is a HashMap, libxml appends on set —
          // sort so a cloned subtree serializes deterministically
          // (`open_element_at` emits sorted; Perl's native clone keeps it).
          let mut attrs: Vec<(String, String)> = child.get_attributes().into_iter().collect();
          attrs.sort();
          // `get_attributes` names both an `xml:id` and an SVG element's plain `id` (the svg
          // schema's ID attribute) "id". Perl remaps only `xml:id` and copies every other
          // attribute as it is (Document.pm:1943-1954), so an SVG element's own `id` is copied
          // verbatim: remapped into an `xml:id`, the copy was schema-invalid (tikz-shields-doc,
          // a TikZ badge in a frontmatter contact). Only on SVG elements: elsewhere a bare `id`
          // stays the `xml:id` whose namespace a cloneNode stripped (1410.8508, below).
          let svg_id = if with_node_qname(&child, |qname| qname.starts_with("svg:")) {
            child.get_attribute_no_ns("id")
          } else {
            None
          };
          for (key, val) in attrs {
            match key.as_str() {
              // The walked mark of `record_svg_ids` stays on the original: the clone is a second
              // copy, so its own `svg:svg` close renames the ids it repeats, with their references.
              "_svgid" => {},
              "xml:id" | "id" if svg_id.is_some() => {
                new.set_attribute("id", svg_id.as_deref().unwrap_or_default())?;
              },
              "xml:id" | "id" => {
                // Use the replacement id. The pre-walk
                // (findvalues/collect_xml_ids_from) normally populates
                // id_map with every `xml:id` it can see, but the
                // namespace/prefix of the attribute key returned by
                // libxml2's `get_attributes()` can differ from what the
                // XPath / DOM walk picked up (e.g. when the incoming
                // node's tree came through a cloneNode that stripped
                // the xml namespace). Fall back to minting a fresh
                // replacement id on-the-fly rather than panicking —
                // 1410.8508 hit this when the pre-walk found zero ids
                // but attributes on a child node did carry xml:id.
                let fresh;
                let mapped_id = match id_map.get(&val) {
                  Some(id) => id,
                  None => {
                    fresh = self.modify_id(val.clone());
                    id_map.insert(val.clone(), fresh.clone());
                    id_map.get(&val).unwrap()
                  },
                };
                let newid = self.record_id_with_node(mapped_id, &new);
                // Write the literal "xml:id" key (not the bare "id" local-
                // name returned by libxml's get_attributes). Otherwise the
                // cloned node only gets a plain `id` attribute, and the
                // subsequent `after_open` chain's `has_attribute_ns("id",
                // XML_NS)` check returns false, causing `generate_id` to
                // mint a fresh `.<parent>.N` xml:id that doesn't match the
                // sibling XMRef idrefs (which were rewritten from id_map).
                // Witness: arXiv:2509.07628 — MathFork mainfork emitted
                // 154 XMRefs with `.mf` idrefs while the cloned target
                // nodes received parent-scoped `.m2.N` xml:ids, leaving
                // every XMRef dangling and triggering 4
                // `Error:expected:id` per equation during post-processing
                // visibility marking. Same shape applies anywhere a
                // cloned subtree carries xml:id attributes — MathFork,
                // tabular-cell clone, _Capture_ flush.
                new.set_attribute("xml:id", &newid)?;
                // Update id_map so subsequent idref lookups use the ACTUAL recorded id.
                // record_id_with_node may change the id (e.g., if there are conflicts),
                // so the mapped_id and newid may differ.
                if *mapped_id != newid {
                  id_map.insert(val.clone(), newid);
                }
              },
              "idref" => {
                // Refer to the replacement id if it was replaced
                let id = id_map.get(&val).unwrap_or(&val);
                new.set_attribute(&key, id)?;
              },
              other_key =>
              // TODO: Are namespaced attributes successfully handled here? Check.
              {
                new.set_attribute(other_key, &val)?
              },
            };
          }
          // Carry the source node's box onto the clone, matching Perl: its
          // `cloneNode` copies the internal `_box` attribute, so `getNodeBox`
          // still resolves on the clone. Our node box is a side map keyed by
          // node identity, so a fresh clone is box-less unless carried
          // explicitly — the same invariant repaired in `rename_node_internal`
          // for arXiv/html_feedback#6873. This completes node-box carrying
          // across all four node-creating ops (open / wrap / rename / clone).
          // Latent today — the current `append_clone` sites (MathFork, contacts)
          // don't re-read a clone's box for size, and box-derived outputs
          // (`tex=`, ids) ride across as copied attributes — but it keeps a
          // future size-dependent afterClose on cloned SVG content from
          // silently misfiring the way the foreignObject y-flip transform did.
          if let Some(childbox) = self.get_node_box(&child) {
            self.set_node_box(&new, childbox);
          }
          self.after_open(&mut new)?;
          self.append_clone_aux(&mut new, child.get_child_nodes(), id_map)?;
          self.after_close(&mut new)?;
        },
        Some(NodeType::TextNode) => node.append_text(&child.get_content())?,
        Some(NodeType::CommentNode) => {
          // Skip XML comments during cloning (Perl also skips them in most contexts)
        },
        other => {
          emit_warn(
            "internal",
            "document",
            &format!("append_clone_aux: skipping unsupported {other:?} node type"),
          );
        },
      };
    }
    Ok(())
  }

  //**********************************************************************
  // Wrapping & Unwrapping nodes by another element.

  /// Wrap `nodes` with an element named `qname`, making the new element replace
  /// the first `node`, and all `nodes` becomes the child of the new node.
  /// \[this makes most sense if `nodes` are a sequence of siblings\]
  ///
  /// Returns `None` if `qname` isn't allowed in the parent, or if `nodes`
  /// aren't allowed in `qname`, otherwise the newly created `qname` — so a
  /// caller must treat "wrapped" as a request the model may decline, not as a
  /// guarantee. `None` also covers a first node with no parent (already
  /// detached, or the root): there is nothing to wrap it in place of. Witness
  /// 1804.09736.
  ///
  /// The wrapper inherits the parent's font and box, so wrapping does not
  /// change how the enclosed material renders. [`unwrap_nodes`](Self::unwrap_nodes)
  /// is the inverse.
  pub fn wrap_nodes(&mut self, qname: &str, nodes: Vec<Node>) -> Result<Option<Node>> {
    self.wrap_nodes_as(qname, nodes, &[])
  }

  /// [`wrap_nodes`](Self::wrap_nodes), the wrapper carrying `attributes` from its opening, so its
  /// `after_open`/`after_close` hooks see them: an `xml:id` given here is the one `generate_id`
  /// keeps.
  pub fn wrap_nodes_as(
    &mut self,
    qname: &str,
    nodes: Vec<Node>,
    attributes: &[(String, String)],
  ) -> Result<Option<Node>> {
    if nodes.is_empty() {
      return Ok(None);
    }
    let first_node = &nodes[0];
    // Can't wrap a node that has no parent (already detached / is the root) —
    // return None like the other "can't wrap here" paths. Witness: 1804.09736.
    let Some(mut parent) = first_node.get_parent() else {
      return Ok(None);
    };
    let (ns, tag) = model::decode_qname(qname)?;
    let mut new = self.open_element_internal(&mut parent, ns, &tag)?;
    for (name, value) in attributes {
      self.set_attribute(&mut new, name, value)?;
    }
    self.after_open(&mut new)?;
    parent.replace_child_node(new.clone(), first_node.clone())?;

    self.copy_node_font(&parent, &mut new)?;

    if let Some(tbox) = self.get_node_box(&parent) {
      self.set_node_box(&new, tbox);
    }
    for mut node in nodes.into_iter() {
      node.unlink();
      new.add_child(&mut node)?;
    }
    self.after_close(&mut new)?;
    Ok(Some(new))
  }

  /// Unwrap the children of $node, by replacing $node by its children.
  pub fn unwrap_nodes(&mut self, node: Node) -> Result<()> {
    let children = node.get_child_nodes();
    self.replace_node(node, children)
  }

  /// Replace `node` by `nodes` (presumably descendants of some kind?)
  // DG: Don't return the replaced `node`, as it is groudns for memory management trouble
  //     with the low-level libxml layer. I've encountered segfaults here.
  ///
  /// No box changes hands (Perl Document.pm:2011-2025): Perl's first
  /// `replaceChild` moves `node` into a document fragment, so its `removeNode`
  /// finds no parent element whose box to update, and its closing
  /// `appendNodeBox` map runs over the `@nodes` its `while (shift)` loop has
  /// emptied. Only a `node` replaced by nothing leaves its parent's box, as
  /// `removeNode` does. The `\@framebox` unwrap inside an auto-opened picture
  /// keeps the frame's size (`x \put(0,0){A} \fbox{…} y`). Guard:
  /// `node_box_append::replacing_a_node_keeps_the_boxes`.
  pub fn replace_node(&mut self, mut node: Node, with: Vec<Node>) -> Result<()> {
    if node.get_parent().is_some() {
      let replaced = !with.is_empty();
      // libxml2's xmlAddNextSibling merges consecutive text nodes: when both
      // the reference sibling and the new node are TextNode, it appends the
      // new node's content to the reference node and frees the new node. The
      // Rust wrapper doesn't surface the merged result, so naively advancing
      // `c0_opt` to `with_node` would capture a pointer to freed memory,
      // producing silent data loss for the third+ insertion and eventually
      // a libxml2 SIGSEGV when the dangling pointer is re-traversed (e.g.
      // during a later XPath evaluation). Detect the text-text case and
      // coalesce in-place instead.
      let mut c0_opt: Option<Node> = None;
      for mut with_node in with.into_iter() {
        with_node.unlink();
        let is_text = with_node.get_type() == Some(NodeType::TextNode);
        if let Some(mut c0) = c0_opt {
          let c0_is_text = c0.get_type() == Some(NodeType::TextNode);
          if is_text && c0_is_text {
            let existing = c0.get_content();
            let added = with_node.get_content();
            c0.set_content(&format!("{existing}{added}"))?;
            // with_node is a standalone (unlinked) text node whose content
            // now lives in c0: free it (see `remove_node`).
            self.discard_subtree(with_node);
            c0_opt = Some(c0);
            continue;
          }
          c0.add_next_sibling(&mut with_node)?;
        } else {
          // first node, swap in
          node.add_next_sibling(&mut with_node)?;
        }
        c0_opt = Some(with_node);
      }
      if replaced {
        self.remove_node_keeping_box(node);
      } else {
        self.remove_node(node);
      }
    }
    Ok(())
  }

  /// Replace `node` by `with` as Perl's `replaceTree` (Document.pm:2079-2091)
  /// does with their boxes: `node`'s box leaves its parent's (`removeNode`
  /// while `node` is still in place), then each element of `with` is recorded
  /// as `appendTree` → `openElementAt` records a node it re-creates — its own
  /// box, else the parent's, else the box being absorbed — which extends an
  /// auto-opened parent's box (`appendNodeBox`). `cleanup_math` unwraps a
  /// Math that holds only text this way (TeX_Math.pool.ltxml:219): the
  /// auto-opened `svg:foreignObject` around an `\hbox` in an xymatrix cell
  /// measures the `\hbox` in place of the Math (tests/graphics/xytest).
  pub fn replace_node_as_tree(&mut self, node: Node, with: Vec<Node>) -> Result<()> {
    let Some(parent) = node.get_parent() else {
      return Ok(());
    };
    if with.is_empty() {
      self.remove_node(node);
      return Ok(());
    }
    if let Some(nodebox) = self.get_node_box(&node) {
      self.remove_node_box(&parent, &nodebox);
    }
    let elements: Vec<Node> = with
      .iter()
      .filter(|n| n.get_type() == Some(NodeType::ElementNode))
      .cloned()
      .collect();
    let has_text = elements.len() < with.len();
    self.replace_node(node, with)?;
    for element in elements {
      let element_box = self
        .get_node_box(&element)
        .or_else(|| self.get_node_box(&parent))
        .or_else(|| self.box_to_absorb.clone());
      if let Some(element_box) = element_box {
        self.append_node_box(&element, &element_box);
      }
    }
    // Text pieces (an `XMHint`'s spaces) Perl's `appendTree` adds raw, with no
    // box. An auto-opened `svg:foreignObject` left with no box at all (the
    // `$\phantom{H}$` of a quantikz cell) Perl then turns into `svg:text`
    // (TeX_Box.pool.ltxml:386-389), which needs no size; the Rust
    // foreignObject stays and must be sized, so it records the box being
    // absorbed, as text arriving at an auto-opened node does
    // (`openText_internal`, Document.pm:1149-1150). OXIDIZED_DESIGN_DIVERGENCES
    // #319; guard `cluster_schema::empty_node_foreign_object_is_sized`.
    if has_text
      && is_autoopened_element(&parent)
      && get_node_qname(&parent) == pin!("svg:foreignObject")
      && self.get_node_box(&parent).is_none()
      && let Some(absorbed) = self.box_to_absorb.clone()
    {
      self.append_node_box(&parent, &absorbed);
    }
    Ok(())
  }

  /// Rename an element to `newname`, returning the new node.
  ///
  /// Not an in-place rename: a fresh element is opened next to the original,
  /// the attributes and (when `reinsert`) the children are carried over, and
  /// the original is removed. Perl went this way "initially since
  /// `$node->setNodeName` was broken in XML::LibXML 1.58", and kept it because
  /// building the replacement through the normal open path is what runs the
  /// model's checks and `afterOpen` hooks for the new tag — a raw rename would
  /// leave an element the schema never vetted.
  ///
  /// [`rename_node_qsym`](Self::rename_node_qsym) is the same for an already
  /// interned name.
  pub fn rename_node(&mut self, node: Node, newname: &str, reinsert: bool) -> Result<Node> {
    let (ns, tag) = model::decode_qname(newname)?;
    let newsym = arena::pin(newname);
    self.rename_node_internal(node, newsym, ns, tag, reinsert)
  }
  pub fn rename_node_qsym(&mut self, node: Node, newsym: SymStr, reinsert: bool) -> Result<Node> {
    let (ns, tag) = model::decode_qname_sym(newsym)?;
    self.rename_node_internal(node, newsym, ns, tag, reinsert)
  }
  fn rename_node_internal(
    &mut self,
    mut node: Node,
    newname: SymStr,
    ns: Option<String>,
    tag: String,
    reinsert: bool,
  ) -> Result<Node> {
    let mut parent = node
      .get_parent()
      .expect("rename should never be called on an orphan or root node.");
    let mut new = self.open_element_internal(&mut parent, ns, &tag)?;
    // Move to the position AFTER node
    node.add_next_sibling(&mut new)?;
    // Copy ALL attributes from `node` to `newnode`, in key order (HashMap
    // iteration would serialize the renamed element's attributes in a
    // per-process random order; the original was emitted sorted).
    let mut id = None;
    let mut attrs: Vec<(String, String)> = node.get_attributes().into_iter().collect();
    attrs.sort();
    for (key, value) in attrs {
      // `get_attributes()` returns the `xml:id` attribute under its LOCAL name
      // `"id"` (it lives in the XML namespace), NOT the prefixed `"xml:id"`.
      // Capture it here so it can be re-registered on `new` AFTER `remove_node`
      // unrecords it below — and re-set it through `Document::set_attribute`
      // (which routes "id"/"xml:id" through `record_id_with_node` + the XML
      // namespace), rather than the raw `Node::set_attribute` copy used for
      // ordinary attributes (that would drop the namespace AND the idstore
      // registration). Missing this stranded the equation refnum id across
      // `rearrange_lone_ams_aligned`'s equation→equationgroup rename, leaving
      // the group with a generic paragraph id and dangling intra-math XMRefs
      // (witness 2311.01600; see docs/archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md).
      if key == "xml:id" || key == "id" {
        id = Some(value);
        continue;
      }
      let can_have = model::can_have_attribute(newname, arena::pin(&key));
      if can_have {
        new.set_attribute(&key, &value)?;
      }
    }
    // AND move all content from `node` to `newnode`
    if !reinsert {
      for mut child in node.get_child_nodes() {
        child.unbind();
        new.add_child(&mut child)?;
      }
    } else {
      std::mem::swap(&mut self.node, &mut new);
      for mut child in node.get_child_nodes() {
        child.unbind();
        if child.get_type() == Some(NodeType::TextNode) {
          self.open_text_internal(&child.get_content())?;
          self.close_text_internal()?;
        } else {
          let child_qname = get_node_qname(&child);
          let mut point = self.find_insertion_point_qsym(child_qname, None)?;
          point.add_child(&mut child)?;
        }
      }
      std::mem::swap(&mut self.node, &mut new);
    }
    // Carry the node box across the rename. Perl's `renameNode` copies ALL of
    // `$node`'s attributes to `$new`, and the box is recorded as the internal
    // `_box` attribute, so `afterClose`'s `getNodeBox($new)` still finds it. Our
    // node box lives in a side map keyed by node identity — the fresh `new` node
    // would otherwise be box-less, so a size-dependent afterClose handler
    // misfires. Concretely: `insert_block` renames a `_CaptureBlock_` (which
    // carries the block's box) to `svg:foreignObject`; without the box, the fo's
    // afterClose (`tex_box.rs`, Perl `TeX_Box.pool.ltxml` L407-423) can't read a
    // size and skips the y-flip `transform="matrix(1 0 0 -1 0 h)"`, so a
    // `tabular` inside a `tcolorbox` `enhanced` skin renders upside down in the
    // TeX-y-up SVG group (arXiv/html_feedback#6873, paper 2601.13118 Table 2).
    self.rename_step_object(&node, &new);
    if let Some(nodebox) = self.get_node_box(&node) {
      self.set_node_box(&new, nodebox);
    }
    // THEN call afterOpen... ?
    //   It would normally be called before children added,
    //   but how can we know if we're duplicated auto-added stuff?
    self.after_open(&mut new)?;
    self.after_close(&mut new)?;
    // Finally, remove the old node — its box stays where it is: `new` holds it
    // and lives on in its place. Perl's `removeNode` here (Document.pm:2064)
    // takes the box out of the parent's, so an XMText renamed to XMWrap by
    // `cleanup_XMText` drops a `\mbox`/`\raisebox`/`\hbox`/`\resizebox` from an
    // aligned cell's `tex` (KNOWN_PERL_ERRORS #272; witnesses 2605.07372,
    // 2605.17816, 2605.23113; guard `node_box_append::aligned_cells_keep_their_boxed_pieces`).
    self.remove_node_keeping_box(node);

    // and FINALLY, we can register the new node under the id.
    // `Document::set_attribute("xml:id", …)` routes through
    // `record_id_with_node` (idstore registration + dedup) and sets the
    // correctly-namespaced `xml:id` attribute. Only set it when the new qname
    // can carry an id (mirrors the per-attribute `can_have_attribute` gate).
    if let Some(id) = id
      && model::can_have_attribute(newname, arena::pin("xml:id"))
    {
      self.set_attribute(&mut new, "xml:id", &id)?;
    }

    Ok(new)
  }

  /// Whitespace inside an explicit TYPEWRITER text wrapper is verbatim
  /// CONTENT (code indentation, measured by the sizing pass) — the p-edge
  /// trim recursion must not descend into it. During construction the
  /// public `font` attribute may not be written yet, so also decode the
  /// internal `_font`. `ltx:verbatim` itself is EXEMPT: Perl's edge trim
  /// descends into an inline `\verb` at a paragraph edge and trims its
  /// leading space (tokenize/verb.t), and we keep that parity.
  fn is_typewriter_wrapper(&self, node: &Node) -> bool {
    if name_is(node, "verbatim") {
      return false;
    }
    if node
      .get_attribute("font")
      .is_some_and(|f| f.contains("typewriter"))
    {
      return true;
    }
    node
      .get_attribute("_font")
      .and_then(|id| self.decode_font(&id))
      .is_some_and(|f| f.family.as_deref() == Some("typewriter"))
  }

  pub fn trim_node_whitespace(&mut self, node: &Node) -> Result<()> {
    // A paragraph in a typewriter CONTEXT keeps its whitespace: verbatim
    // content is line-mapped into ltx:p's (fancyvrb et al.), where leading
    // spaces ARE the code indentation (2605.00468 JSON schemas flush-left)
    // and a space-only line is real content. Keyed on the PARENT's font
    // context — NOT on the node's own computed font, which is stamped from
    // whichever box auto-opened it (a prose paragraph STARTING with inline
    // \verb reads as typewriter and would wrongly keep its trailing prose
    // whitespace; tokenize/verb.t). Perl's own {verbatim} lands in
    // ltx:verbatim (no trim hook) so it never faces this; the raw-fancyvrb
    // constructs that do cannot be converted by Perl at all (fvextra
    // breaklines exceeds 7 min on a 6-line file) — surpass-Perl scope.
    if let Some(parent) = node.get_parent()
      && self.get_node_font(&parent).family.as_deref() == Some("typewriter")
    {
      return Ok(());
    }
    self.trim_node_left_whitespace(node)?;
    self.trim_node_right_whitespace(node)?;
    Ok(())
  }

  fn trim_node_left_whitespace(&self, node: &Node) -> Result<()> {
    // An empty construction-time marker (`*_Capture_`: the frontmatter position mark, the cover-title marks) is no
    // content: the trim reaches past it, as it would were the marker not there.
    let mut candidate = node.get_first_child();
    while let Some(ref child) = candidate {
      if is_empty_capture_mark(child) {
        candidate = child.get_next_sibling();
      } else {
        break;
      }
    }
    if let Some(mut first_child) = candidate {
      match first_child.get_type() {
        Some(NodeType::TextNode) => {
          let content = first_child.get_content();
          // Perl: s/^ +// — only trim ASCII spaces, preserve unicode spaces (nbsp, em-space, etc.)
          let trimmed_content = content.trim_start_matches(' ');
          if !content.is_empty() && (trimmed_content != content) {
            first_child.set_content(trimmed_content)?;
          }
        },
        Some(NodeType::ElementNode)
          if !self.is_typewriter_wrapper(&first_child) && !is_formula(&first_child) =>
        {
          self.trim_node_left_whitespace(&first_child)?
        },
        _ => {},
      };
    }
    Ok(())
  }

  fn trim_node_right_whitespace(&mut self, node: &Node) -> Result<()> {
    // Skip trailing empty <text> font wrapper elements to find the real last content.
    // These are artifacts of font change tracking during alignment absorption.
    let mut candidate = node.get_last_child();
    while let Some(ref child) = candidate {
      if (child.get_type() == Some(NodeType::ElementNode)
        && name_is(child, "text")
        && child.get_first_child().is_none()
        && child.has_attribute("_noautoclose"))
        // …and an empty construction-time marker (`trim_node_left_whitespace`)
        || is_empty_capture_mark(child)
      {
        candidate = child.get_prev_sibling();
      } else {
        break;
      }
    }
    if let Some(mut last_child) = candidate {
      match last_child.get_type() {
        Some(NodeType::TextNode) => {
          let content = last_child.get_content();
          // Perl: s/\s+$// (TeX_Paragraph.pool.ltxml:190), all Unicode
          // whitespace: a U+2009 after text (babel french), the U+2002 U+200A
          // a classed column rule leaves at a cell's end (arydshln `:`/`;`,
          // repro kernel-alignment/cell_trim_unicode_space.tex). Like Perl's,
          // the trim reaches only the last text node, and the two engines
          // split text into nodes differently (SYNC_STATUS "A paragraph's
          // trailing whitespace").
          let trimmed_content = content.trim_end_matches(char::is_whitespace);
          if !content.is_empty() && (trimmed_content != content) {
            if trimmed_content.is_empty() {
              // Remove AND free the entirely-whitespace text node (see
              // `remove_node`: a bare unlink leaks it), purging its
              // `node_boxes` entry so a later node at the same address cannot
              // inherit the phantom box.
              self.discard_subtree(last_child);
            } else {
              last_child.set_content(trimmed_content)?;
            }
          }
        },
        Some(NodeType::ElementNode)
          if !self.is_typewriter_wrapper(&last_child) && !is_formula(&last_child) =>
        {
          self.trim_node_right_whitespace(&last_child)?
        },
        _ => {},
      };
    }
    Ok(())
  }

  pub fn add_resource(&mut self, resource: Resource) -> Result<()> {
    // let savenode_opt = self.float_to_element("ltx:resource", false);
    let savenode_opt = None;
    let mut attrib: HashMap<String, String> = HashMap::default();
    attrib.insert(s!("type"), resource.mimetype);
    attrib.insert(s!("media"), resource.media);
    // The origin matters only where post may keep the link without default resources: a remote source (OD #1249).
    if resource.origin == ResourceOrigin::Binding && is_remote(&resource.name) {
      attrib.insert(s!("class"), BINDING_RESOURCE_CLASS.to_string());
    }
    attrib.insert(s!("src"), resource.name);
    let content_box = Digested::from(Tbox {
      text: arena::pin(resource.content),
      ..Tbox::default()
    });
    self.insert_element("ltx:resource", vec![&content_box], Some(attrib))?;
    if let Some(savenode) = savenode_opt {
      self.set_node(&savenode);
    }
    Ok(())
  }

  pub fn process_pending_resources(&mut self) -> Result<()> {
    let resources: Vec<Resource> = state::take_pending_resources();
    for resource in resources {
      self.add_resource(resource)?;
    }
    state::reset_pending_resources();
    Ok(())
  }

  pub fn make_error(&mut self, error_class: &str, content: &str) -> Result<()> {
    let savenode_opt = if !self.is_openable("ltx:ERROR") {
      self.float_to_element("ltx:ERROR", false)?
    } else {
      None
    };
    self.open_element("ltx:ERROR", Some(string_map!("class"=>error_class)), None)?;
    // Perl `Document.pm:makeError` L1346: `openText_internal($self,
    // ToString($content))`. Drops the failing token name (`\foo`,
    // `\bar`, …) as visible text inside the ERROR element so the
    // HTML5 `<span class="ltx_ERROR ...">` is not empty. Without
    // this, the user sees a zero-width invisible span where the
    // problem source should be.
    if !content.is_empty() {
      self.open_text_internal(content)?;
    }
    self.close_element("ltx:ERROR")?;
    if let Some(savenode) = savenode_opt {
      self.set_node(&savenode);
    }
    Ok(())
  }

  // The following "floatTo" operations find an appropriate point
  // within the document tree preceding the current insertion point.
  // They return undef (& issue a warning) if such a point cannot be found.
  // Otherwise, they move the current insertion point to the appropriate node,
  // and return the previous insertion point.
  // After you make whatever changes (insertions or whatever) to the tree,
  // you should do
  //   document.set_node(savenode)
  // to reset the insertion point to where it had been.

  /// Whether `node` is the insertion point's element or one of its ancestors.
  fn is_open_node(&self, node: &Node) -> bool {
    let mut current = Some(self.node.clone());
    while let Some(n) = current {
      if &n == node {
        return true;
      }
      current = n.get_parent();
    }
    false
  }

  /// [`Self::float_to_element`] (closing form) for an element a frontmatter container (`ltx:abstract`…) refuses,
  /// when the insertion point is inside one: the element goes to the nearest open ancestor that admits it, as Perl's
  /// `floatToElement` places one (Document.pm:1052-1077), and the insertion point comes back (the saved node is
  /// returned for the caller to restore), so what follows stays in the container. Elsewhere `None`: the element is
  /// inserted where it stands, by [`Self::find_insertion_point`]'s rules. A `\tableofcontents` inside an abstract
  /// (1011.3976, 1602.08755, 2007.03709; OXIDIZED_DESIGN_DIVERGENCES #753).
  pub fn float_out_of_frontmatter(&mut self, qname: &str) -> Result<Option<Node>> {
    if outside_frontmatter_container(&self.node) {
      return Ok(None);
    }
    self.float_to_element(qname, true)
  }

  /// Find a node in the document that can contain an element `qname`
  pub fn float_to_element(&mut self, qname: &str, closeifpossible: bool) -> Result<Option<Node>> {
    let mut candidates: VecDeque<Node> = VecDeque::from(self.get_insertion_candidates(&self.node));
    let mut closeable = true;
    // If the current node can contain already, we're fine right here - just return
    if !candidates.is_empty() && can_contain(&candidates[0], qname) {
      // Edge case: Don't resume at a text node, if it is current.
      // Don't append more to it after other insertions.
      if self.node.get_type() == Some(NodeType::TextNode) {
        self.set_node(&candidates[0]);
      }
      return Ok(candidates.pop_front());
    }
    // The closing form (`^^`) reaches a container by closing up to it, which only an OPEN node — the insertion
    // point's element or one of its ancestors — can be (Perl `closeToNode`, Document.pm:869, walks ancestors). The
    // candidates also hold a text node's previous siblings (Perl `getInsertionCandidates`, Document.pm:1020-1032,
    // there for the non-closing form to enter), so while the walk can still close they are passed over: neither chosen
    // nor counted towards `closeable`. Closing to one reported "Attempt to close … which isn't open" over an unchanged
    // tree (a minipage that already holds a float, then `\caption` after its `\end{minipage}` line: 2609.15558, 33998);
    // and a sibling that cannot auto-close (a Math, a rule) between two such minipages must not stop the closing walk
    // and send the float into the earlier box (OXIDIZED_DESIGN_DIVERGENCES #455).
    while let Some(candidate) = candidates.front() {
      if closeifpossible && closeable && !self.is_open_node(candidate) {
        candidates.pop_front();
        continue;
      }
      if can_contain(candidate, qname) {
        break;
      }
      if closeable {
        closeable = can_auto_close(candidate);
      }
      candidates.pop_front();
    }
    match candidates.pop_front() {
      Some(n) => {
        if closeifpossible && closeable {
          self.close_to_node(&n, false)?;
        } else {
          let savenode = self.node.clone();
          self.set_node(&n);
          // Debug!("Floating from " . Stringify($savenode) . " to " . Stringify($n) . " for
          // $qname")   if ($$savenode ne $$n) && $LaTeXML::DEBUG{document};
          return Ok(Some(savenode));
        }
      },
      _ => {
        if can_contain_node_somehow(&self.node, qname).is_none() {
          Warn!(
            "malformed",
            qname,
            s!("No open node can contain element '{}'", qname)
          );
          // self.get_insertion_context())
        }
      },
    }
    Ok(None)
  }

  // find a node that can accept a label.
  // A bit more than just whether the element can have the attribute, but
  // whether it has an id (and ideally either a refnum or title)
  pub fn float_to_label(&mut self) -> Option<Node> { self.float_to_label_for(None) }

  /// [`float_to_label`](Self::float_to_label) for a label that names a counter step no element took (`raw_step`, the
  /// step's serial: a raw `\refstepcounter`, `binding::counter::current_raw_refstep`), which a picture may carry: a box
  /// drawn as a picture frame is the object such a step numbers (tcolorbox's `\refstepcounter` in its phantom code,
  /// tcolorbox.sty:2311 and :1154-1161, placed in the frame at :1925; a `\put` in a `picture`), as LaTeX's `\label`
  /// after the step names the step's anchor (latex.ltx:14963-14967 `\@currentlabel`). An object another raw step
  /// numbered ([`take_raw_refstep_number`](Self::take_raw_refstep_number)) is not this step's: the label climbs past it,
  /// as Perl's does (a second `\put` step in one `picture`; pdflatex prints each step's number, an object this port
  /// cannot give, OXIDIZED_DESIGN_DIVERGENCES #813). Any other label climbs past a picture, and past an object a raw
  /// step numbered (whose number its `\@currentlabel` is not: a `{gather*}` row's `\label` after the `\labelrel` idiom's
  /// immediate one, 2310.19138), to the object its step numbered, as Perl's does (Document.pm:1098-1127; the picture
  /// carries no `labels` there). Witnesses: 2506.01072
  /// (`\newtcbtheorem`), 2505.20088 (`[auto counter]`), 2402.06608 (`[blend into=figures]`), 2609.20563
  /// (`\newtcblisting`). An object inside `ltx:Math` (the box of a `\text{\begin{tcolorbox}…}` in a display) is not
  /// the step's either: its id does not survive the math's rendering, so the label climbs out of the math to where
  /// Perl's lands: a display, which takes the step's number when it has none
  /// ([`take_raw_refstep_number`](Self::take_raw_refstep_number): a `{gather*}` row, `\[…\]`) and keeps its own
  /// otherwise (a numbered `{equation}`), or past an inline formula the enclosing unit; the author's own step has
  /// an anchor before the formula ([`anchor_step`](Self::anchor_step)) (OXIDIZED_DESIGN_DIVERGENCES #813). Repro `cross-references/math_box_label_climbs_to_the_display.tex`.
  pub fn float_to_label_for(&mut self, raw_step: Option<&RawRefstep>) -> Option<Node> {
    self.float_to_label_scoped(raw_step, false, false)
  }

  /// [`float_to_label_for`](Self::float_to_label_for) for a label that follows a counter step a group has since
  /// undone (`after_undone_step`, `binding::counter::label_follows_an_undone_step`): it names the step still in scope,
  /// not the object just closed beside it (Perl's last-child start, Document.pm:1103-1104), so the climb starts at the
  /// current node. Where no ancestor takes it, Perl's fallback (:1113-1119, the last child, else the root) stays: a
  /// label at the document's own level (lastpage's `\AtEndDocument{\label{lastpage}}`) keeps its old place, where the
  /// root taking it gave the root an id and renumbered every generated one. Witness math0107195: a `\label` after an
  /// inner `equation`, still inside a theorem, names the theorem ("Theorem 5.3"; Perl and int52a the equation's 16,
  /// KNOWN_PERL_ERRORS #1092; OXIDIZED_DESIGN_DIVERGENCES #856). Repro
  /// `cross-references/label_after_an_inner_equation_names_the_theorem.tex`.
  ///
  /// `of_the_float`: the raw step is of the type of the innermost float, which has no caption to number it
  /// (`\refstepcounter{table}\label{a}` before a hand-made one: 1901.06326, 1907.06904, 1608.07322).
  pub fn float_to_label_scoped(
    &mut self,
    raw_step: Option<&RawRefstep>,
    after_undone_step: bool,
    of_the_float: bool,
  ) -> Option<Node> {
    let key = "labels";
    // The object that printed the step's number itself (an algorithm2e line, `adopt_step`) takes the
    // label wherever it stands, as `\@currentlabel` is that number until the next step: in the line, or after it, at
    // the start of the next line or of a block (`stmt\; \label{x}`, `\While{c}{\label{x} …}`: pdflatex the line's
    // number). Its id is made only later (the `\lx@label` hook, sect11.rs). Witnesses 2406.05437 (`step1`, `step2`:
    // PDF 14, 17), 1602.05866 (`algline:mainloop`, PDF 8); OXIDIZED_DESIGN_DIVERGENCES #877.
    // (an anchor is the step's own: a unit begun since takes a label itself)
    if let Some(object) = raw_step.and_then(|step| {
      self
        .step_object(step.serial, StepKind::Raw)
        .filter(|object| step.alone || !is_empty_anchor(object))
    }) {
      let savenode = self.node.clone();
      self.set_node(&object);
      return Some(savenode);
    }
    let may_label = |node: &Node| {
      can_node_have_attribute(node, key)
        && (node.has_attribute_ns("id", XML_NS)
          || (of_the_float && self.is_open_uncaptioned_float(node)))
        && !self.is_closed_note(node)
        // (a `\hypertarget`'s or a `\phantomsection`'s anchor steps nothing: 2605.06890)
        && (get_node_qname(node) != pin!("ltx:anchor")
          || raw_step.is_some_and(|step| {
            self.step_object(step.serial, StepKind::Raw).as_ref() == Some(node)
          }))
        && match raw_step {
          Some(RawRefstep { serial, .. }) => {
            node
              .get_attribute(RAW_REFSTEP_MARK)
              .is_none_or(|numbered| numbered == serial.to_string())
              && !within_math(node)
          },
          None => {
            get_node_qname(node) != pin!("ltx:picture")
              && node.get_attribute(RAW_REFSTEP_MARK).is_none()
          },
        }
    };
    // Perl: start from lastChild of current node if it's an element
    let start = if self.node.get_type() == Some(NodeType::ElementNode) && !after_undone_step {
      // (not a separator of a float's panels, a mark after the object: 2607.12114)
      let mut last = self.node.get_last_child();
      while let Some(separator) = last
        .as_ref()
        .filter(|node| node.has_attribute(PANEL_SEPARATOR_ATTRIBUTE))
      {
        last = separator.get_prev_sibling();
      }
      last
        // (a closed sub-float with no number stepped nothing: `\caption*`, 2312.00252's Table 4; the float's label then)
        .filter(|last| !(is_unnumbered_sub_float(last) && may_label(&self.node)))
        .unwrap_or_else(|| self.node.clone())
    } else {
      self.node.clone()
    };
    let ancestors: Vec<Node> = self
      .get_insertion_candidates(&start)
      .into_iter()
      .filter(|node| node.get_type() == Some(NodeType::ElementNode))
      .collect();
    let mut candidates: VecDeque<&Node> = ancestors.iter().collect();
    // Should we only accept a node that already has an id, or should we create an id?
    let mut node_opt: Option<Cow<Node>> = None;
    while let Some(candidate) = candidates.pop_front() {
      if may_label(candidate) {
        node_opt = Some(Cow::Borrowed(candidate));
        break;
      }
    }

    if node_opt.is_none() {
      // No appropriate ancestor?
      let sib: Option<Node> = match ancestors.first() {
        Some(n) => n.get_last_child(),
        None => None,
      };
      if let Some(sibling) = sib {
        if may_label(&sibling) {
          node_opt = Some(Cow::Owned(sibling));
        } else if !ancestors.is_empty() {
          // just take root element?
          node_opt = Some(Cow::Borrowed(ancestors.last().as_ref().unwrap()));
        }
      } else if !ancestors.is_empty() {
        // just take root element?
        node_opt = Some(Cow::Borrowed(ancestors.last().as_ref().unwrap()));
      }
    }
    if let Some(node) = node_opt {
      let savenode = self.node.clone();
      self.set_node(&node);
      Some(savenode)
    } else {
      let message = s!("No open node with an xml:id can get attribute {:?}", key);
      Warn!("malformed", key, message);
      //  $self->getInsertionContext());
      None
    }
  }

  /// The object a label after a raw counter step names (the node [`float_to_label_for`](Self::float_to_label_for)
  /// found, current) takes the step's number: the `tags` LaTeXML makes for every step
  /// (`binding::counter::dialect::label_stepped_counter`), whose `refnum` is what `\ref` prints, as LaTeX's `\ref`
  /// prints the step's `\@currentlabel` (latex.ltx:14963-14967). Only an object with no number of its own (a box drawn
  /// as a picture, a listing's line, a `\section*` after the step: `may_take_step_number`), or whose number the step's
  /// replaces for references (an item: `number_by_step`). The tag without a role, the number
  /// as the object prints it, is not kept: the box printed its number itself (tcolorbox's title "Theorem 1: …"). The
  /// object is marked with the step's `serial` (`_raw_refstep`, a bookkeeping attribute), so another step's label does
  /// not take it. Perl leaves the label on the enclosing section, whose number `\ref` prints (KNOWN_PERL_ERRORS
  /// #1038). Witnesses: 2506.01072 (`\newtcbtheorem`), 2505.20088 (`\newtcolorbox[auto counter]`), 2402.06608,
  /// 2609.20563 (`\newtcblisting`); guards `perfect_kernel_batch78g`.
  pub fn take_raw_refstep_number(&mut self, step: &RawRefstep) -> Result<()> {
    let (tags, serial) = (&step.tags, step.serial);
    let mut target = self.node.clone();
    let own_tags = target
      .get_child_elements()
      .into_iter()
      .find(|child| get_node_qname(child) == pin!("ltx:tags"));
    if let Some(own_tags) = own_tags {
      // An object that printed the step's number itself and gives no reference form (an algorithm2e line's tag:
      // `\nl`'s `\refstepcounter{AlgoLine}` then `\algocf@printnl`, algorithm2e.sty:1662-1667) takes the step's
      // reference forms into its tags, after the printed one: `\ref` prints `\theAlgoLine` (pdflatex 14 for
      // 2406.05437's `step1`, which named the algorithm, 1; OXIDIZED_DESIGN_DIVERGENCES #877).
      let numbered_here = target.get_attribute(RAW_REFSTEP_MARK) == Some(serial.to_string());
      if !numbered_here {
        return self.number_by_step(&target, own_tags, step);
      }
      let has_forms = own_tags
        .get_child_elements()
        .iter()
        .any(|tag| tag.has_attribute("role"));
      if !has_forms {
        self.add_reference_forms(&target, own_tags, tags)?;
      }
      return Ok(());
    }
    let Some(alone) = self.may_take_step_number(&target, serial) else {
      return Ok(());
    };
    let before = target.get_child_nodes();
    self.absorb(tags, None)?;
    if alone {
      let _ = target.set_attribute(RAW_REFSTEP_MARK, &serial.to_string());
    }
    let first = before.first().cloned();
    for mut new in target.get_child_nodes() {
      if before.contains(&new) {
        continue;
      }
      for tag in new.get_child_elements() {
        if get_node_qname(&tag) == pin!("ltx:tag") && !tag.has_attribute("role") {
          self.remove_node(tag);
        }
      }
      // The number first, where an object's `ltx:tags` stands.
      if let Some(mut first) = first.clone() {
        new.unlink_node();
        first.add_prev_sibling(&mut new).ok();
      }
    }
    Ok(())
  }

  /// A `\label{key}` placed on `holder` takes `key` from the elements holding it before that contain `holder` or that it
  /// contains: LaTeX's last `\newlabel` wins (latex.ltx `\@newl@bel`: `\global\@namedef{r@key}`, "Label multiply
  /// defined"), where the post scan registers in document order, the outer element first (Perl Scan.pm:196-203, ours
  /// `latexml_post/src/scan.rs` `register_scanned`), so an earlier label on an element inside a later one won: 2001.00288's
  /// `\label{algo2}` after `\KwOut` (its line) and again after `\caption` (the algorithm) printed "Algorithm 1" for
  /// pdflatex's "Algorithm 2" (KNOWN_PERL_ERRORS #1131, OXIDIZED_DESIGN_DIVERGENCES #877). Holders apart from each other
  /// keep the key: pdflatex's last `\newlabel` is the last written, the later in the document but for a float LaTeX
  /// defers past a later label of the key (not modelled: `[p]` figure then `\section{Two}\label{k}`, pdflatex the
  /// figure), and the scan already takes the later; an element
  /// the streaming build spilled may be one (spills are closed top-level elements, never `holder`'s ancestors or, below
  /// the document root, its descendants), so streaming and eager builds agree. Searched only for a key placed before.
  /// Guard `perfect_kernel_batch78t::the_later_label_wins`.
  pub fn release_earlier_label_holders(&mut self, key: &str, holder: &Node) {
    if self.placed_labels.insert(key.to_string()) {
      return;
    }
    // The document root holds what no element took; its descendants may have been spilled.
    let Some(parent) = holder
      .get_parent()
      .filter(|p| p.get_type() == Some(NodeType::ElementNode))
    else {
      return;
    };
    let mut nested = self.findnodes("descendant::*[@labels]", Some(holder));
    let mut ancestor = Some(parent);
    while let Some(node) = ancestor {
      ancestor = node
        .get_parent()
        .filter(|p| p.get_type() == Some(NodeType::ElementNode));
      nested.push(node);
    }
    for mut node in nested {
      let Some(labels) = node.get_attribute("labels") else {
        continue;
      };
      if !labels.split_whitespace().any(|label| label == key) {
        continue;
      }
      let rest: Vec<&str> = labels
        .split_whitespace()
        .filter(|label| *label != key)
        .collect();
      if rest.is_empty() {
        let _ = node.remove_attribute("labels");
      } else {
        let _ = node.set_attribute("labels", &rest.join(" "));
      }
    }
  }

  /// The reference forms of `tags` (its tags with a role: refnum, typerefnum, …) appended to `own_tags`, an `ltx:tags`
  /// of `target` ([`take_raw_refstep_number`](Self::take_raw_refstep_number)).
  fn add_reference_forms(
    &mut self,
    target: &Node,
    mut own_tags: Node,
    tags: &Digested,
  ) -> Result<()> {
    let before = target.get_child_nodes();
    let savenode = self.node.clone();
    self.set_node(target);
    self.absorb(tags, None)?;
    self.set_node(&savenode);
    for new in target.get_child_nodes() {
      if before.contains(&new) {
        continue;
      }
      for mut tag in new.get_child_elements() {
        if get_node_qname(&tag) == pin!("ltx:tag") && tag.has_attribute("role") {
          tag.unlink_node();
          own_tags.add_child(&mut tag).ok();
        }
      }
      self.remove_node(new);
    }
    Ok(())
  }

  /// One `ltx:tags` for an object a raw step numbered ([`take_raw_refstep_number`](Self::take_raw_refstep_number))
  /// that a later construct tags as well (`\eqno`'s, made after the label in `$$ \refstepcounter{foo}\label{x2} c=d
  /// \eqno(B) $$`): the later tags' tags join the step's `ltx:tags`, before its `refnum`, so the object shows "(B)" and
  /// `\ref` prints the step's number (pdflatex 42; the `\@currentlabel` `\eqno` leaves alone). The nearest open
  /// element holding an `ltx:tags`, from the current node. Repro
  /// `cross-references/unnumbered_display_label_takes_the_step_number.tex`.
  pub fn merge_raw_refstep_tags(&mut self) {
    let mut node = Some(self.node.clone());
    while let Some(current) = node {
      let tags: Vec<Node> = current
        .get_child_elements()
        .into_iter()
        .filter(|child| get_node_qname(child) == pin!("ltx:tags"))
        .collect();
      if !tags.is_empty() {
        if tags.len() > 1 && current.get_attribute(RAW_REFSTEP_MARK).is_some() {
          let mut first = tags[0].clone();
          let anchor = first.get_first_child();
          for mut later in tags.into_iter().skip(1) {
            for mut tag in later.get_child_nodes() {
              tag.unlink_node();
              match &anchor {
                Some(anchor) => {
                  let mut anchor = anchor.clone();
                  anchor.add_prev_sibling(&mut tag).ok();
                },
                None => {
                  first.add_child(&mut tag).ok();
                },
              }
            }
            later.unlink_node();
          }
        }
        return;
      }
      node = current
        .get_parent()
        .filter(|p| p.get_type() == Some(NodeType::ElementNode));
    }
  }

  pub fn set_box_to_absorb(&mut self, arg: Option<Digested>) {
    self
      .localized_boxes
      .push((self.box_to_absorb.take(), self.box_unended));
    // A whatsit the document ended inside of never ended (OXIDIZED_DESIGN #542). Any other box
    // shares the state of the one absorbing it: an alignment is its `\lx@begin@alignment`
    // whatsit's property, a cell's content opens the cell's `ltx:XMArg` (nucl-th0401019).
    self.box_unended = match arg {
      Some(ref tbox) if matches!(tbox.data(), DigestedData::Whatsit(_)) => {
        tbox.get_property_bool(crate::stomach::UNENDED)
      },
      Some(_) => self.box_unended,
      None => false,
    };
    self
      .localized_box_locators
      .push(self.current_box_locator.take());
    self.box_to_absorb = arg;
    // Capture the locator now, while the box's RefCell is unborrowed — the
    // source-map stamping (`open_element`) reads this Copy value instead of
    // re-borrowing the box mid-`be_absorbed`. Gated so the normal path is free.
    self.current_box_locator = if state::source_map_enabled() {
      self.box_to_absorb.as_ref().and_then(|b| b.get_locator())
    } else {
      None
    };
  }
  /// Whether the box being absorbed never ended ([`crate::stomach::UNENDED`]): the elements it
  /// opens auto-close ([`UNENDED_ATTRIBUTE`]).
  fn absorbing_unended_box(&self) -> bool { self.box_unended }

  pub fn expire_box_to_absorb(&mut self) {
    (self.box_to_absorb, self.box_unended) = self.localized_boxes.pop().unwrap();
    self.current_box_locator = self.localized_box_locators.pop().unwrap_or(None);
  }

  /// token-locators: directly set the locator used to stamp the NEXT opened
  /// element, without touching the `box_to_absorb` stack. The alignment absorb
  /// uses this to give each `tabular`/`tr`/`td` its own (table/row/cell) span,
  /// since those elements are opened *before* their content's `box_to_absorb`
  /// is set. Transient: each cell overwrites it and the enclosing
  /// `expire_box_to_absorb` (the Alignment absorb frame) restores the prior
  /// value. See docs/performance/SOURCE_PROVENANCE.md §3.1.3.
  #[cfg(feature = "token-locators")]
  pub fn set_current_box_locator(&mut self, loc: Option<Locator>) {
    self.current_box_locator = loc;
  }

  /// Resolve a rewrite label: this document's own labels first, then the
  /// shared document-wide map a streaming fragment carries
  /// (`rewrite_labels_shared`). The two-level lookup replaces copying the
  /// whole label index into every fragment — see the field docs.
  pub fn lookup_rewrite_label(&self, key: &str) -> Option<String> {
    self
      .rewrite_labels
      .get(key)
      .or_else(|| {
        self
          .rewrite_labels_shared
          .as_ref()
          .and_then(|shared| shared.get(key))
      })
      .cloned()
  }

  pub fn load_labels_for_rewrite(&mut self) -> Result<()> {
    // Perl Rewrite.pm:38's `//*[@labels]`, walked (#802).
    for mut node in self.find_elements(|n| n.has_attribute_no_ns("labels")) {
      if let Some(labels) = node.get_attribute("labels") {
        // A labelled node MUST carry an xml:id so `\ref` can resolve to it.
        // The `Tag('ltx:*', afterClose:late)` GenerateID hook
        // (latex_constructs/sect11.rs) stamps one when the node closes — the
        // <ltx:document> root too, which receives a label when a bare
        // `\label{…}` appears with no enclosing id'd sectioning (e.g.
        // `\input{abs}` then `\label{sec:intro}` before any \section; witness
        // 1703.09326; Perl's output is `<document … labels="LABEL:sec:intro"
        // xml:id="id1">`). This is the safety net for a labelled node still
        // without one: generate it here, exactly as Perl's GenerateID does (an
        // id-less root yields "id1" from `generate_id`'s empty-prefix→"id",
        // no-ancestor path), never an error.
        let id = match node.get_attribute("id") {
          Some(id) => Some(id),
          None => {
            self.generate_id(&mut node, "")?;
            node.get_attribute_ns("id", XML_NS)
          },
        };
        if let Some(id) = id {
          for label in labels.split_whitespace() {
            self.rewrite_labels.insert(label.to_string(), id.clone());
          }
        }
        // If generate_id still couldn't assign one (a node the model forbids
        // an xml:id on), the label is simply unresolvable — drop it silently
        // (Perl does not error here either).
      }
    }
    Ok(())
  }

  fn set_local_font(&mut self, arg: Rc<Font>) { self.localized_fonts.push(arg); }
  fn get_local_font(&self) -> Option<Rc<Font>> { self.localized_fonts.last().cloned() }
  fn expire_local_font(&mut self) { self.localized_fonts.pop(); }

  //**********************************************************************
  /// This function computes an xml:id for a node, if it hasn't already got one.
  /// It is suitable for use in Tag afterOpen as
  ///  `Tag('ltx:para',afterOpen=>sub { GenerateID(@_,'p'); });`
  /// It generates an id of the form `<parentid>.<prefix><number>`
  /// The parent node (the one with `ID=<parentid>`) also maintains a counter
  /// stored in an attribute `_ID_counter_<prefix>` recording the last used
  /// `number` for `prefix` amongst its descendents.
  pub fn generate_id(&mut self, node: &mut Node, mut prefix: &str) -> Result<()> {
    // If node doesn't already have an id, and can
    // but isn't a _Capture_ node (which ultimately should disappear)
    let qname = get_node_qname(node);
    if !node.has_attribute_ns("id", XML_NS)
      && model::can_have_attribute(qname, pin!("xml:id"))
      && (qname != pin!("ltx:_Capture_"))
    {
      // Nearest ancestor element carrying @xml:id — a direct parent-chain
      // walk, equivalent to the previous `ancestor::*[@xml:id][1]` findnode
      // but without a per-call XPath parse+eval (generate_id runs once per
      // id-lacking node during finalize; 2026-08-23 audit R5).
      let mut found = None;
      let mut cur = node.get_parent();
      while let Some(p) = cur {
        if p.get_type() == Some(NodeType::ElementNode) && p.has_attribute_ns("id", XML_NS) {
          found = Some(p);
          break;
        }
        cur = p.get_parent();
      }
      // A streamed segment's top nodes are minted under the spine element it splices back under (pass 2).
      let anchor = found
        .is_none()
        .then(|| self.fragment_anchor_id.clone())
        .flatten();
      let mut ancestor = found.unwrap_or_else(|| self.get_document().get_root_element().unwrap());
      //// Old versions don't like ancestor.getAttribute('xml:id');
      let ancestor_id = ancestor.get_attribute_ns("id", XML_NS).or(anchor);
      // If we've got no ancestor_id, then we've got no ancestor (no document yet!),
      // or ancestor IS the root element (but without an id);
      // If we also have no prefix, we'll end up with an illegal id (just digits)!!!
      // We'll use "id" for an id prefix; this will work whether or not we have an ancestor.
      if prefix.is_empty() && ancestor_id.is_none() {
        prefix = "id";
      }

      // Perl `Package.pm:939` (`'_ID_counter_' . ($prefix ? $prefix . '_' : '')`)
      // — empty prefix uses `_ID_counter_` with a single trailing underscore,
      // not `_ID_counter__`. Matters for interop with code that reads the
      // attribute by exact name (e.g. `Base_XMath.pool.ltxml:940` reads
      // `_ID_counter_` for the empty-prefix counter).
      let ctrkey = if prefix.is_empty() {
        s!("_ID_counter_")
      } else {
        s!("_ID_counter_") + prefix + "_"
      };
      let a_ctr = ancestor.get_attribute(&ctrkey).unwrap_or_else(|| s!("0"));

      let ctr_int = 1 + a_ctr.parse::<u32>().unwrap_or(0);
      let ctr = ctr_int.to_string();

      let id = match ancestor_id {
        Some(aid) => aid + ".",
        None => String::new(),
      } + prefix
        + &ctr;

      ancestor.set_attribute(&ctrkey, &ctr)?;
      self.set_attribute(node, "xml:id", &id)?;
    }
    Ok(())
  }

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Finally, another set of surgery methods
  // These take an array representation of the XML Tree to append
  //   [tagname,{attributes..}, children]
  // THESE SHOULD BE PART OF A COMMON BASE CLASS; DUPLICATED IN Post::Document
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  /// `replace_tree`, minus the free: the detached original stays alive and
  /// the CALLER owns it. The math parser needs this — parsing one formula
  /// rebuilds its tree while later formulae, queued up front, may sit inside
  /// the replaced subtree (a `\text{…$x$…}` inside math), so it defers every
  /// free to the end of the parse (`replace_tree_deferred` /
  /// `data::defer_discard`); freeing here handed those formulae to the parser
  /// detached and lost whole documents (sweep 102: glosmathtools, prftree,
  /// t-angles).
  pub fn replace_tree_detach(&mut self, new: Node, old: Node) -> Result<Option<Node>> {
    match old.get_parent() {
      Some(mut parent) => {
        let mut following = VecDeque::new(); // Collect the matching and following nodes
        while let Some(mut sib) = parent.get_last_child() {
          if sib == old {
            break;
          }
          // parent.remove_child(sib); // We're putting these back, in a moment!
          sib.unlink();
          following.push_front(sib);
        }
        // Unrecord old's ids BEFORE the copy, so the copy's freshly
        // recorded entries (append_tree → open_element_at) survive — the
        // copy typically re-uses the same id strings.
        self.unrecord_node_ids(&old);
        // COPY FIRST, detach `old` after: `new` may sit INSIDE `old`
        // (parse_single's single-node shortcut returns an original child;
        // tex_box's foreignObject cleanup replaces a node with its own
        // grandchild), so `old` must stay intact while append_tree
        // serializes the copy. With `following` detached, the copy lands in
        // old's slot either way.
        self.append_tree(&mut parent, vec![new])?;
        let inserted = parent.get_last_child();
        // The `chopped` half of remove_node; its id bookkeeping happened above.
        self.keep_point_out_of(&old, Some(&parent));
        // Detach `old` (the original of the copy `append_tree` just
        // inserted); `replace_tree` frees it, the parser defers that.
        {
          let mut old = old;
          old.unlink();
        }
        for mut child in following {
          parent.add_child(&mut child)?; // No need for clone
        }
        Ok(inserted)
      },
      _ => Ok(None),
    }
  }

  /// Replace `old` by `new` (copied into place) and FREE the original: its
  /// ids were unrecorded before the copy and no handle into it is used
  /// afterwards (see `remove_node` for why a bare unlink leaks). Callers that
  /// must keep the original alive use `replace_tree_detach`.
  pub fn replace_tree(&mut self, new: Node, old: Node) -> Result<Option<Node>> {
    let inserted = self.replace_tree_detach(new, old.clone())?;
    if inserted.is_some() {
      self.discard_subtree(old);
    }
    Ok(inserted)
  }

  pub fn append_tree(&mut self, node: &mut Node, data: Vec<Node>) -> Result<()> {
    self.append_tree_checked(node, data, false)
  }

  /// [`Document::append_tree`]; `checked` (an `insertXML` chunk) warns where an `ltx:` element is opened in a node the
  /// model says cannot contain it, as a block `<ltx:p>` at a text point (OXIDIZED_DESIGN_DIVERGENCES #1186).
  fn append_tree_checked(&mut self, node: &mut Node, data: Vec<Node>, checked: bool) -> Result<()> {
    for child in data {
      match child.get_type() {
        Some(NodeType::ElementNode) => {
          // Keyed by qualified name, the namespace's code prefix (Perl `getNodeQName`, Document.pm:2108-2109;
          // Model.pm:306-309), so `xml:lang` and `xlink:href` survive the copy.
          let mut attributes: HashMap<String, String> = HashMap::default();
          child.for_each_property_ns(|name, ns, value| {
            let prefix = ns.and_then(|ns| model::get_namespace_prefix(ns, false, true));
            let key =
              prefix.map_or_else(|| name.to_owned(), |p| arena::with(p, |p| s!("{p}:{name}")));
            attributes.insert(key, value.to_owned());
          });
          // Perl appendTree: REMOVE xml:id from source node before re-creation.
          // This prevents duplicate ID registration. The ID will be re-registered
          // by open_element_at when the new node is created with the same ID.
          if let Some(xmlid) = attributes.get("xml:id") {
            // Unrecord before re-creation (Perl: $child->removeAttribute('xml:id') + unRecordID)
            self.unrecord_id(xmlid);
          }

          // `get_FOREIGN_node_qname`: `data` may be a tree parsed elsewhere
          // (`Document::insert_xml`), whose elements can sit in a DEFAULT
          // namespace that is not ours — `<p xmlns="…/1999/xhtml">`. Only here is
          // that shape possible, and only here do we pay to resolve it.
          let tag_sym = model::get_foreign_node_qname(&child);
          let tag = arena::to_string(tag_sym);
          if checked && tag.starts_with("ltx:") && !node_can_contain_sym(node, tag_sym) {
            let parent = arena::to_string(get_node_qname(node));
            Warn!(
              "malformed",
              &tag,
              s!("<{tag}> isn't allowed in <{parent}>; inserted anyway")
            );
          }
          // Perl copies every attribute, `_box` included (Document.pm:2110-2116),
          // so the new node keeps the copied node's box rather than taking its
          // new parent's: a foreignObject re-created by the math parser is
          // sized from its own box again (tests/graphics/xytest).
          let child_box = self.get_node_box(&child);
          let mut empty_keys: Vec<String> = attributes
            .iter()
            .filter(|(key, value)| value.is_empty() && *key != "font" && *key != "locator")
            .map(|(key, _)| key.clone())
            .collect();
          empty_keys.sort_unstable();
          let mut new =
            self.open_element_at_with_box(node, &tag, Some(attributes), None, child_box)?;
          // The empty values `open_element_at` dropped, kept outside the ltx namespace (#1034; it skips
          // `font` and `locator` whatever their value).
          for key in empty_keys {
            self.set_copied_attribute(&mut new, &key, "")?;
          }
          self.append_tree_checked(&mut new, child.get_child_nodes(), checked)?;
          self.close_element_at(&mut new)?;
        },
        Some(NodeType::DocumentFragNode) => {
          self.append_tree_checked(node, child.get_child_nodes(), checked)?;
        },
        Some(NodeType::TextNode) => {
          child
            .as_readonly()
            .with_content(|text| node.append_text(text))?;
        },
        other => {
          log::debug!("append_tree: unhandled libxml NodeType {other:?}");
        },
      }
    }
    Ok(())
  }

  /// Parse an XML / (X)HTML markup string and splice the resulting subtree into
  /// the document at the current insertion point.
  ///
  /// Named as the markup counterpart to [`Document::insert_element`] (Perl
  /// `insertElement`): both insert an already-FINISHED thing at the current point.
  /// Deliberately NOT an `absorb*` name — in Perl `absorb` consumes a digested
  /// Box and has no `XML::LibXML` branch at all (it would die on a node), so
  /// borrowing that verb here would imply a kinship that does not exist.
  ///
  /// This is the Rust analog of Perl BookML's `\bmlRawHTML` idiom, which composes
  /// two mechanisms core never chains itself: `XML::LibXML->parse_string`
  /// (`LaTeXML::Common::XML::Parser` `parseChunk`, `Common/XML/Parser.pm:36-39`)
  /// and `$document->appendTree`
  /// (`Document.pm:2093`, foreign-node branch `:2105-2124`). Both halves already
  /// exist here — libxml's parser (a direct `latexml_core` dep, used in
  /// `common/relaxng/scan.rs`) and [`Document::append_tree`] — so this is pure
  /// glue.
  ///
  /// The markup must be WELL-FORMED, but need not be a single root: several
  /// sibling nodes, or bare text, are accepted as a document fragment
  /// (OXIDIZED_DESIGN #66 — Perl's `parseChunk` is single-node only). The parsed
  /// nodes are re-created one by one through `append_tree`'s model-aware path, so
  /// namespaces declared in the snippet (e.g. xhtml) are preserved and `xml:id`s
  /// re-registered. Malformed markup is REJECTED, never salvaged — see
  /// [`crate::common::xml::parse_chunk`] for what libxml's recovery mode
  /// destroys — and surfaces as a clean `Error:` that inserts nothing, degrading
  /// the offending binding rather than aborting the conversion (the
  /// runtime-bindings failure-isolation contract).
  pub fn insert_xml(&mut self, xml: &str) -> Result<()> {
    // The parsed Document OWNS the nodes `append_tree` re-creates from, so it
    // must stay alive across the call below (bound here, dropped at fn end).
    let parsed = match xml::parse_fragment(xml) {
      Ok(doc) => doc,
      Err(e) => {
        // Quote the offending snippet: a binding may insert markup from several
        // places, and the reason alone would not say WHICH one to go fix. Capped
        // so a runaway string cannot flood the log with a single message.
        const SNIPPET_CAP: usize = 200;
        let mut snippet: String = xml.chars().take(SNIPPET_CAP).collect();
        if xml.chars().nth(SNIPPET_CAP).is_some() {
          snippet.push('…');
        }
        Error!(
          "malformed",
          "insertXML",
          format!("could not parse XML markup: {e}"),
          format!("in: {snippet}")
        );
        return Ok(());
      },
    };
    if parsed.is_empty() {
      Error!(
        "malformed",
        "insertXML",
        "XML markup parsed to an empty document".to_string()
      );
      return Ok(());
    }
    // `parsed` stays bound until this returns, so it keeps owning the nodes.
    self.insert_nodes(parsed.nodes())
  }

  /// Splice ALREADY-PARSED nodes into the document at the current insertion
  /// point. The shared tail of [`Document::insert_xml`] and of any caller that
  /// obtained its nodes some other way (a script that parsed once and inserts
  /// repeatedly, or that edited the parsed tree before inserting).
  ///
  /// The caller must keep whatever owns `nodes` alive across this call: libxml
  /// nodes are pointers into their document. [`crate::common::xml::ParsedFragment`]
  /// exists to make that ownership explicit rather than a comment.
  ///
  /// As Perl's `appendTree` on `getElement` (Document.pm:2093, :98); the model only warns (OXIDIZED_DESIGN_DIVERGENCES
  /// #1186). After text the point is the open text node: it is closed first, since libxml frees an element added to a
  /// text node (#1034).
  pub fn insert_nodes(&mut self, nodes: Vec<Node>) -> Result<()> {
    let mut point = self.close_text_internal()?;
    self.append_tree_checked(&mut point, nodes, true)
  }
}

// Auxiliary

/// Where [`Document`]'s serializer writes: a `String`, or a file ([`Document::serialize_to_file`]).
trait SerializeSink {
  fn push_str(&mut self, s: &str);
  fn push(&mut self, c: char) { self.push_str(c.encode_utf8(&mut [0; 4])) }
  /// True once an underlying I/O error has latched, so traversal can stop early
  /// instead of reading/splicing the rest of a multi-GB document into a dead sink.
  #[inline]
  fn failed(&self) -> bool { false }
}

impl SerializeSink for String {
  #[inline]
  fn push_str(&mut self, s: &str) { String::push_str(self, s) }
  #[inline]
  fn push(&mut self, c: char) { String::push(self, c) }
}

/// A file sink buffering in a `String`, as cheap per push as the `String` sink, and writing it out in chunks of
/// `chunk` bytes (1 MiB). The buffer's trailing newlines stay held back, so the file ends as `serialize_to_string`'s
/// trimmed result does. The first write error is kept and later writes are skipped.
struct FileSink {
  file:    std::fs::File,
  buf:     String,
  chunk:   usize,
  error:   Option<std::io::Error>,
  written: u64,
}

impl FileSink {
  fn new(file: std::fs::File, chunk: usize) -> Self {
    FileSink {
      file,
      buf: String::with_capacity(chunk + (chunk >> 4)),
      chunk,
      error: None,
      written: 0,
    }
  }

  fn write_bytes(&mut self, bytes: &[u8]) {
    if self.error.is_none() {
      match std::io::Write::write_all(&mut self.file, bytes) {
        Ok(()) => self.written += bytes.len() as u64,
        Err(e) => self.error = Some(e),
      }
    }
  }

  /// Write the buffer, and then `s`, up to their trailing newlines. A large `s` (a spliced segment's text) is
  /// written straight from its own string, not copied into the buffer.
  #[cold]
  fn write_out(&mut self, s: &str) {
    if s.len() < self.chunk {
      self.buf.push_str(s);
      let body = self.buf.trim_end_matches('\n').len();
      let buf = std::mem::take(&mut self.buf);
      self.write_bytes(&buf.as_bytes()[..body]);
      self.buf = buf;
      self.buf.drain(..body);
      return;
    }
    let body = s.trim_end_matches('\n').len();
    if body > 0 {
      let buf = std::mem::take(&mut self.buf);
      self.write_bytes(buf.as_bytes());
      self.write_bytes(&s.as_bytes()[..body]);
      self.buf = buf;
      self.buf.clear();
    }
    self.buf.push_str(&s[body..]);
  }

  /// The last write, the buffer's trailing newlines trimmed to one; the bytes written.
  fn finish(mut self) -> std::io::Result<u64> {
    let body = self.buf.trim_end_matches('\n').len();
    self.buf.truncate(body);
    self.buf.push('\n');
    let buf = std::mem::take(&mut self.buf);
    self.write_bytes(buf.as_bytes());
    match self.error.take() {
      Some(e) => Err(e),
      None => Ok(self.written),
    }
  }
}

impl SerializeSink for FileSink {
  #[inline]
  fn push_str(&mut self, s: &str) {
    if self.error.is_some() {
      return;
    }
    if self.buf.len() + s.len() < self.chunk {
      self.buf.push_str(s);
    } else {
      self.write_out(s);
    }
  }

  #[inline]
  fn failed(&self) -> bool { self.error.is_some() }
}

/// Strip characters that may not appear in XML 1.0 content at all: NUL and
/// the other C0 controls except TAB/LF/CR, plus the non-characters
/// U+FFFE/U+FFFF. libxml's `CString`-based APIs *panic* on interior NULs
/// (node.rs:639), and the rest produce non-well-formed output that downstream
/// XML consumers reject. Single shared policy for the document sinks
/// (`set_attribute`, `open_text_internal`, `open_math_text_internal`).
/// Borrow-free in the (overwhelmingly common) clean case.
fn xml_sanitize(value: &str) -> Cow<'_, str> {
  fn invalid(c: char) -> bool {
    (c < '\u{20}' && c != '\t' && c != '\n' && c != '\r') || c == '\u{FFFE}' || c == '\u{FFFF}'
  }
  if value.chars().any(invalid) {
    Cow::Owned(value.chars().filter(|c| !invalid(*c)).collect())
  } else {
    Cow::Borrowed(value)
  }
}

/// Text content with its basic entities escaped (`&`, `>`, `<`), appended to `out` in one pass. No replacement
/// contains a character escaped, so this equals replacing `&` first and the rest after (the guard
/// `serializer_escape_matches_sequential_replace`).
fn push_escaped_text<S: SerializeSink>(out: &mut S, string: &str) {
  push_escaped(out, string, false)
}

/// An attribute value escaped as [`push_escaped_text`], and `"`, newline and tab too.
fn push_escaped_attr<S: SerializeSink>(out: &mut S, string: &str) {
  push_escaped(out, string, true)
}

fn push_escaped<S: SerializeSink>(out: &mut S, string: &str, attr: bool) {
  let mut rest = string;
  // Copy each run up to the next escaped character whole; every escaped character is ASCII.
  while let Some(at) =
    rest.find(|c| matches!(c, '&' | '<' | '>') || (attr && matches!(c, '"' | '\n' | '\t')))
  {
    out.push_str(&rest[..at]);
    out.push_str(match rest.as_bytes()[at] {
      b'&' => "&amp;",
      b'<' => "&lt;",
      b'>' => "&gt;",
      b'"' => "&quot;",
      b'\n' => "&#10;",
      _ => "&#9;",
    });
    rest = &rest[at + 1..];
  }
  out.push_str(rest);
}

pub trait IntoVDQS {
  fn into_vdqs(self) -> VecDeque<SymStr>
  where Self: Sized;
}
impl IntoVDQS for SymStr {
  fn into_vdqs(self) -> VecDeque<SymStr> {
    let mut vdq = VecDeque::new();
    vdq.push_front(self);
    vdq
  }
}
impl IntoVDQS for &str {
  fn into_vdqs(self) -> VecDeque<SymStr> {
    let mut vdq = VecDeque::new();
    vdq.push_front(arena::pin(self));
    vdq
  }
}

impl IntoVDQS for VecDeque<SymStr> {
  fn into_vdqs(self) -> VecDeque<SymStr> { self }
}

// containment checks are package-level (and maybe can be moved in a new submodule?)

pub fn can_contain(node: &Node, child: &str) -> bool {
  let tag = model::get_node_qname(node);
  model::can_contain_sym(tag, arena::pin(child))
}

pub fn can_contain_node(node: &Node, child: &Node) -> bool {
  let tag = model::get_node_qname(node);
  let child_tag = model::get_node_qname(child);
  model::can_contain_sym(tag, child_tag)
}

pub fn can_contain_qname(tag: &str, child: &str) -> bool { model::can_contain(tag, child) }

pub fn node_can_contain_sym(node: &Node, child: SymStr) -> bool {
  let tag = model::get_node_qname(node);
  model::can_contain_sym(tag, child)
}
pub fn can_contain_qsym(tag: SymStr, child: SymStr) -> bool { model::can_contain_sym(tag, child) }

/// Can an element with (qualified name) `tag` contain a `childtag` element indirectly?
/// That is, by openning some number of autoOpen'able tags?
/// And if so, return the tag to open.
pub fn can_contain_indirect(tag: SymStr, child: SymStr) -> Option<SymStr> {
  // $tag = $model->getNodeQName($tag) if ref $tag;          // In case tag is a
  // node. $child = $model->getNodeQName($child) if ref $child;    // In case
  // child is a node.
  if !state::has_indirect_model() {
    let i_model = state::compute_indirect_model();
    state::set_indirect_model(i_model);
  }
  state::get_indirect_model_relationship(tag, child)
}

pub fn can_contain_node_somehow(node: &Node, child: &str) -> Option<Option<SymStr>> {
  let child_sym = arena::pin(child);
  sym_can_contain_somehow(model::get_node_qname(node), child_sym)
}

pub fn can_contain_somehow(tag: &str, child: &str) -> bool {
  let tag_sym = arena::pin(tag);
  let child_sym = arena::pin(child);
  sym_can_contain_somehow(tag_sym, child_sym).is_some()
}

/// The return type of this method is somewhat artisinal, as we have a three-way semantics:
/// - `None`: There is no known structure that allows `child` as a descendant of `tag`
/// - `Some(None)`: `child` is directly allowed inside `tag`
/// - `Some(Some(inter_tag))`: `child` is allowed inside `inter_tag`, which is allowed in `tag`
///
/// This could also (maybe more naturally?) be represented with a custom 3-valued enum.
/// That said, I think it may be wiser to refactor the method entirely, always requiring a `bool`
/// check, followed by an explicit request for the `inner_tag` name, which can be `Option<SymStr>`.
pub fn sym_can_contain_somehow(tag: SymStr, child: SymStr) -> Option<Option<SymStr>> {
  match model::can_contain_sym(tag, child) {
    true => Some(None),
    false => can_contain_indirect(tag, child).map(Some),
  }
}

/// Is `node` a float inside a float that carries no number (no `ltx:tags`)?
fn is_unnumbered_sub_float(node: &Node) -> bool {
  let is_float = |node: &Node| {
    let qname = get_node_qname(node);
    qname == pin!("ltx:figure") || qname == pin!("ltx:table") || qname == pin!("ltx:float")
  };
  is_float(node)
    && node.get_parent().is_some_and(|parent| is_float(&parent))
    && node
      .get_child_elements()
      .iter()
      .all(|child| get_node_qname(child) != pin!("ltx:tags"))
}

pub fn can_node_have_attribute(node: &Node, attrib: &str) -> bool {
  let qname = model::get_node_qname(node);
  model::can_have_attribute(qname, arena::pin(attrib))
}
pub fn can_have_attribute(tag: &str, attrib: &str) -> bool {
  model::can_have_attribute(arena::pin(tag), arena::pin(attrib))
}
pub fn sym_can_have_attribute(tag: SymStr, attrib: SymStr) -> bool {
  model::can_have_attribute(tag, attrib)
}

// Dirty little secrets:
//  You can generically allow an element to autoClose using Tag.
// OR you can indicate a specific node can autoClose, or forbid it, using
// the _autoclose or _noautoclose attributes!
/// The sectioning units `\section`…`\subparagraph` open, which a frontmatter block takes without an error, as Perl's
/// builder does (the leniency in `find_insertion_point_qsym`).
fn is_lenient_sectioning_unit(qsym: SymStr) -> bool {
  qsym == pin!("ltx:section")
    || qsym == pin!("ltx:subsection")
    || qsym == pin!("ltx:subsubsection")
    || qsym == pin!("ltx:paragraph")
    || qsym == pin!("ltx:subparagraph")
}

/// Whether a sectioning unit opened at `node` goes into an `ltx:inline-sectional-block` (`AUTO_OPEN_BRIDGES`): one is
/// open above it, or the labelled list item holding it does not auto-close. That block holds sections, not appendices.
pub fn sectioning_unit_lands_in_a_block(node: &Node) -> bool {
  let mut cur = Some(node.clone());
  while let Some(n) = cur {
    let qname = get_node_qname(&n);
    if qname == pin!("ltx:inline-sectional-block") {
      return true;
    }
    if qname == pin!("ltx:item") {
      return item_has_label(&n) && !can_auto_close(&n);
    }
    cur = n.get_parent();
  }
  false
}

/// Whether a list item carries its label (`ltx:tags`: a bullet, a number, a description term); a margin list's
/// `\item[]` has none.
fn item_has_label(node: &Node) -> bool {
  node
    .get_child_elements()
    .iter()
    .any(|child| get_node_qname(child) == pin!("ltx:tags"))
}

/// Whether neither `node` nor any of its ancestors is a frontmatter container (`ltx:abstract`, `ltx:acknowledgements`,
/// `ltx:keywords`, `ltx:classification`, `ltx:creator`), which the theorem/proof/TOC bridge leaves alone
/// (OXIDIZED_DESIGN_DIVERGENCES #689).
fn outside_frontmatter_container(node: &Node) -> bool {
  let mut cur = Some(node.clone());
  while let Some(n) = cur {
    if n.get_type() == Some(NodeType::ElementNode)
      && with_node_qname(&n, |q| {
        matches!(
          q,
          "ltx:abstract"
            | "ltx:acknowledgements"
            | "ltx:keywords"
            | "ltx:classification"
            | "ltx:creator"
        )
      })
    {
      return false;
    }
    cur = n.get_parent();
  }
  true
}

/// Whether the nearest frontmatter container around `node` is an `ltx:abstract` its own end closed (a theorem there is
/// dissolved, OD #1097); one open at `\end{document}` ([`ABSTRACT_OPEN_AT_END`]: an environment never ended, cond-mat9410055) is not.
fn within_abstract(node: &Node) -> bool {
  let mut cur = Some(node.clone());
  while let Some(n) = cur {
    if n.get_type() == Some(NodeType::ElementNode) {
      let kind = with_node_qname(&n, |q| match q {
        "ltx:abstract" => Some(!n.has_attribute(ABSTRACT_OPEN_AT_END)),
        "ltx:acknowledgements" | "ltx:keywords" | "ltx:classification" | "ltx:creator" => {
          Some(false)
        },
        _ => None,
      });
      if let Some(inside) = kind {
        return inside;
      }
    }
    cur = n.get_parent();
  }
  false
}

/// A closed `ltx:theorem`/`ltx:proof` whose container cannot hold it, inside an abstract (OD #1097).
fn is_theorem_to_dissolve(node: &Node) -> bool {
  with_node_qname(node, |q| matches!(q, "ltx:theorem" | "ltx:proof"))
    && node.get_parent().is_some_and(|parent| {
      parent.get_type() == Some(NodeType::ElementNode)
        && !can_contain_qsym(get_node_qname(&parent), get_node_qname(node))
        && within_abstract(&parent)
    })
}

/// Whether `qname` is one of the sectioning units `\section`…`\subparagraph` open, by name (the auto-open bridges'
/// predicates see names).
fn is_sectioning_unit_name(qname: &str) -> bool {
  matches!(
    qname,
    "ltx:section" | "ltx:subsection" | "ltx:subsubsection" | "ltx:paragraph" | "ltx:subparagraph"
  )
}

/// The sectioning units that close a quote they arrive in (`Document::close_quotes_blocking`): the display units
/// `\part` to `\subsubsection`, starred or not (an `\appendix`'s units are these too). The run-in `\paragraph` and
/// `\subparagraph` (latex.ltx `\@startsection` with a negative after-skip, article.cls:314-321) are not: pdflatex sets
/// the heading and the text after it inside the quote's margins, so they open an `ltx:inline-sectional-block` in the
/// quote (`AUTO_OPEN_BRIDGES`; main-session ruling 2026-10-17, OXIDIZED_DESIGN_DIVERGENCES #678; 2607.27159
/// 2505.18677 2305.11603 1809.03802 2208.14587).
fn is_quote_closing_unit(qsym: SymStr) -> bool {
  qsym == pin!("ltx:part")
    || qsym == pin!("ltx:chapter")
    || qsym == pin!("ltx:section")
    || qsym == pin!("ltx:subsection")
    || qsym == pin!("ltx:subsubsection")
}

/// Whether `node` may hold a `qsym` it can contain by the model: false only for a display unit
/// (`is_quote_closing_unit`) at the `ltx:inline-sectional-block` a run-in `\paragraph`/`\subparagraph` opened in a
/// quote (`AUTO_OPEN_BRIDGES`) — a later `\section` in the same quote closes the quote, as one before the run-in heading does
/// (2110.03376, 1905.08876; guard `perfect_kernel_batch69a::section_after_a_paragraph_in_a_quote_closes_it`).
fn holds_in_quote_block(node: &Node, qsym: SymStr) -> bool {
  !(is_quote_closing_unit(qsym)
    && get_node_qname(node) == pin!("ltx:inline-sectional-block")
    && node
      .get_parent()
      .is_some_and(|parent| get_node_qname(&parent) == pin!("ltx:quote")))
}

/// Whether `qname` is a run-in sectioning unit, `\paragraph` or `\subparagraph`, by name.
fn is_run_in_unit_name(qname: &str) -> bool {
  matches!(qname, "ltx:paragraph" | "ltx:subparagraph")
}

/// The run-in unit an abstract holds directly, reached from `node` through auto-closable elements: a display unit
/// arriving there closes it (`Document::find_insertion_point_in`).
fn run_in_unit_in_abstract(node: &Node) -> Option<Node> {
  let mut cur = node.clone();
  while cur.get_type() == Some(NodeType::ElementNode) && can_auto_close(&cur) {
    let parent = cur.get_parent()?;
    if with_node_qname(&cur, is_run_in_unit_name)
      && with_node_qname(&parent, |q| q == "ltx:abstract")
    {
      return Some(cur);
    }
    cur = parent;
  }
  None
}

/// A `\trivlist`'s list (`_trivlist`, latex_constructs sect06.rs): ended by its `\endtrivlist` or at its group's
/// end, never the target of a close by name, which closes through it (it auto-closes) to the enclosing element of that
/// name, as a font switch's `ltx:text` — a `\trivlist` left open in an `{itemize}` ends with it (KNOWN_PERL_ERRORS
/// #456).
fn is_trivlist(node: &Node) -> bool { node.has_attribute("_trivlist") }

pub fn can_auto_close(node: &Node) -> bool {
  // text or comments auto close
  // otherwise must be element
  // without _noautoclose
  // and either with _autoclose
  // OR it has autoClose set on tag properties
  match node.get_type() {
    Some(NodeType::TextNode) | Some(NodeType::CommentNode) => true,
    Some(NodeType::ElementNode) if !node.has_attribute("_noautoclose") => {
      if node.has_attribute("_autoclose") {
        true
      } else {
        state::with_tag_property(get_node_qname(node), |props_opt| {
          if let Some(props) = props_opt {
            props.auto_close.unwrap_or(false)
          } else {
            false
          }
        })
      }
    },
    _ => false,
  }
}
/// Get the node's qualified name in standard form.
///
/// Ie. using the registered prefix for that namespace.
/// NOTE: Reconsider how _Capture_ & _WildCard_ should be integrated!?!
/// NOTE: Should Deprecate! (use model)
/// The internal attribute of an element opened by a construct the document ended inside of
/// ([`crate::stomach::UNENDED`]), set with `_autoclose`: closing it once it auto-closed is no
/// error. OXIDIZED_DESIGN #542.
const UNENDED_ATTRIBUTE: &str = "_unended";

/// The transient box-capture element of `insert_block` (`ltx:_CaptureBlock_`):
/// a completed box, whose close force-closes its descendants.
pub fn is_capture_block(node: &Node) -> bool {
  arena::with(get_node_qname(node), |q| q == "ltx:_CaptureBlock_")
}

pub fn get_node_qname(node: &Node) -> SymStr { model::get_node_qname(node) }
pub fn with_node_qname<R, FnR>(node: &Node, caller: FnR) -> R
where FnR: FnOnce(&str) -> R {
  model::with_node_qname(node, caller)
}

/// `class` as a list of NMTOKENs: every whitespace-separated token keeps its
/// NameChars (letters, digits, `.`, `-`, `_`, `:`) and loses the rest
/// (`\\ { } @ * +` from listings language literals, raw `@` names, `fa-*`);
/// emptied tokens drop, and a token the cleaning made a duplicate of an
/// earlier one drops too (`C++`, `C+` and `C` all clean to `C`). Idempotent on
/// a valid list.
fn nmtokens_clean(value: &str) -> String {
  let mut out = String::with_capacity(value.len());
  let mut seen: Vec<String> = Vec::new();
  for token in value.split_whitespace() {
    let cleaned: String = token.chars().filter(|c| is_name_char(*c)).collect();
    if cleaned.is_empty() || seen.contains(&cleaned) {
      continue;
    }
    if !out.is_empty() {
      out.push(' ');
    }
    out.push_str(&cleaned);
    seen.push(cleaned);
  }
  out
}

/// XML `NameChar` (letters, digits, `.`, `-`, `_`, `:`, and the non-ASCII
/// name ranges, approximated by `is_alphanumeric`).
fn is_name_char(c: char) -> bool { c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ':') }

/// XML `Name` without a colon (an `xml:id`): starts with a letter or `_`, then
/// NameChars only.
fn is_xml_name(value: &str) -> bool {
  let mut chars = value.chars();
  match chars.next() {
    Some(c) if c.is_alphabetic() || c == '_' => {},
    _ => return false,
  }
  chars.all(|c| is_name_char(c) && c != ':')
}

/// Perl `eq` on two boxes: the same box object.
fn same_box(a: &Digested, b: &Digested) -> bool { a.as_ptr() == b.as_ptr() }

/// A box's `mode` property (Perl `$box->getProperty('mode')`).
fn box_mode(bx: &Digested) -> Option<SymStr> {
  bx.get_property("mode").and_then(|m| match m.as_ref() {
    Stored::String(s) => Some(*s),
    _ => None,
  })
}

fn is_autoopened_element(node: &Node) -> bool {
  node.get_type() == Some(NodeType::ElementNode) && node.has_attribute("_autoopened")
}

/// Whether Perl's `List(…, mode => $mode)` flattens horizontal lists in this
/// mode: `horizontal` (List.pm:45-48). A box with no `mode` counts as
/// horizontal: a Rust `Tbox` carries none, where Perl's `Box()` records the
/// `MODE` it was made in (Package.pm, `mode => $state->lookupValue('MODE')`),
/// `horizontal` for paragraph text.
fn flattens(mode: Option<SymStr>) -> bool { mode.is_none_or(|m| m == pin!("horizontal")) }

/// Perl `$box->unlist`: a list's boxes, else the box itself.
/// What [`Document::remove_node_with_box_action`] does with the removed node's
/// box in the boxes of its parent and of the parent's auto-opened ancestors:
/// [`Document::remove_node`] unlinks it, [`Document::remove_node_keeping_box`]
/// keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeBoxAction {
  /// The box leaves them: the node's content is gone.
  Unlink,
  /// The box stays: the node's content lives on in another node.
  Keep,
}

fn unlist(bx: &Digested) -> Vec<Digested> {
  match bx.data() {
    DigestedData::List(cell) => match cell.try_borrow() {
      Ok(list) => list.boxes.clone(),
      Err(_) => vec![bx.clone()],
    },
    _ => vec![bx.clone()],
  }
}

/// `($box->unlist)[-1]`, without copying the list.
fn unlist_last(bx: &Digested) -> Option<Digested> {
  match bx.data() {
    DigestedData::List(cell) => cell
      .try_borrow()
      .ok()
      .and_then(|list| list.boxes.last().cloned()),
    _ => Some(bx.clone()),
  }
}

/// What a horizontal `List()` puts in place of `bx` (List.pm:45-48): the boxes
/// of a horizontal list, else `bx`.
fn flatten_horizontal(bx: &Digested) -> Vec<Digested> {
  if matches!(bx.data(), DigestedData::List(_)) && flattens(box_mode(bx)) {
    unlist(bx)
  } else {
    vec![bx.clone()]
  }
}

/// Push `thisbox` (flattened, as a horizontal `List()` would) onto `list`, the
/// node's own flat box list; false when `list` is not one (a list someone else
/// built, or one being read). Its cached size is dropped: the list grew.
fn push_onto_node_box(list: &Digested, thisbox: &Digested) -> bool {
  let own = list.as_ptr();
  let DigestedData::List(cell) = list.data() else {
    return false;
  };
  let Ok(mut list) = cell.try_borrow_mut() else {
    return false;
  };
  // `flatten_horizontal`, without a Vec for the one box that is not a list (MEM1 L4e).
  let unlisted;
  let pushed = if matches!(thisbox.data(), DigestedData::List(_)) && flattens(box_mode(thisbox)) {
    unlisted = unlist(thisbox);
    unlisted.as_slice()
  } else {
    std::slice::from_ref(thisbox)
  };
  // Pushing the list into itself would make it contain itself.
  if !list.properties.contains_key_sym(&pin!("node_box"))
    || pushed.iter().any(|b| b.as_ptr() == own)
  {
    return false;
  }
  list.push_boxes(pushed.iter().cloned());
  for cached in [
    pin!("cached_width"),
    pin!("cached_height"),
    pin!("cached_depth"),
  ] {
    list.properties.remove_sym(cached);
  }
  true
}

/// Perl `List(@boxes, mode => $mode)` (List.pm:31-55) for a node's box, of two
/// or more boxes: a list of that mode, with `\\baselineskip` as its baseline
/// when vertical. A horizontal one is marked `node_box`, the node's own flat
/// list ([`push_onto_node_box`]).
fn node_box_list(boxes: Vec<Digested>, mode: Option<SymStr>) -> Digested {
  let nonempty = !boxes.is_empty();
  let mut list = List::new(boxes);
  if flattens(mode) {
    list
      .properties
      .insert_sym(pin!("node_box"), Stored::Bool(true));
  }
  if let Some(mode) = mode {
    list.properties.insert("mode", Stored::String(mode));
    if nonempty
      && arena::with(mode, |m| m.ends_with("vertical"))
      && let Some(baseline) = state::lookup_dimension("\\baselineskip")
    {
      list
        .properties
        .insert("baseline", Stored::Dimension(baseline));
      // With the rest of the interline parameters (tex.web §679), as a box's list records them — read when the node
      // is built, the parameters in force then.
      for (key, register) in [
        ("lineskip", "\\lineskip"),
        ("lineskiplimit", "\\lineskiplimit"),
      ] {
        if let Some(value) = state::lookup_register_quiet(register) {
          list
            .properties
            .insert(key, Stored::Dimension(crate::Dimension(value.value_of())));
        }
      }
    }
  }
  list.into()
}

/// The `prefixes` that some node of `root`'s subtree uses: an attribute of `root` or of a
/// descendant element whose name is `prefix:…`, or a namespace declaration of `prefix` on a
/// descendant element. One preorder walk that stops once every prefix is found — it was a
/// recursion per prefix, each building a child `Vec` at every node (about 4–5 % of an ordinary
/// paper's core time, the 2026-10-16 study's 80-paper gdb sample).
fn namespace_prefixes_in_use<'p>(root: &Node, prefixes: &[&'p str]) -> HashSet<&'p str> {
  let mut found = HashSet::default();
  if prefixes.is_empty() {
    return found;
  }
  let note_attributes = |node: &Node, found: &mut HashSet<&'p str>| {
    node.as_readonly().for_each_property(|key, _| {
      for &prefix in prefixes {
        let plen = prefix.len();
        if key.len() > plen && key.starts_with(prefix) && key.as_bytes()[plen] == b':' {
          found.insert(prefix);
        }
      }
    });
  };
  note_attributes(root, &mut found);
  let mut cur = root.get_first_child();
  while let Some(node) = cur {
    if found.len() == prefixes.len() {
      break;
    }
    let mut descend = None;
    if node.get_type() == Some(NodeType::ElementNode) {
      for ns in node.get_namespace_declarations() {
        let ns_prefix = ns.get_prefix();
        if let Some(&prefix) = prefixes.iter().find(|&&p| p == ns_prefix) {
          found.insert(prefix);
        }
      }
      note_attributes(&node, &mut found);
      descend = node.get_first_child();
    }
    cur = descend.or_else(|| {
      let mut up = node;
      loop {
        if let Some(next) = up.get_next_sibling() {
          return Some(next);
        }
        match up.get_parent() {
          Some(parent) if parent != *root => up = parent,
          _ => return None,
        }
      }
    });
  }
  found
}

/// A formula is one item of its paragraph or cell, so the edge trims (`trim_node_whitespace`) stop at it: TeX's
/// `\unskip` and the paragraph's end remove only a trailing glue node (tex.web §1105, §816), never a space inside the
/// formula, such as the strut of a stretchy fence (`append_stretchy_fence`, 2310.17416; OD #1294; Perl trims it,
/// KNOWN_PERL_ERRORS #1443).
fn is_formula(node: &Node) -> bool { get_node_qname(node) == pin!("ltx:Math") }

/// An empty construction-time marker element (`*_Capture_`: `ltx:_Frontmatter_Capture_`, the cover-title marks), which
/// never reaches the output.
fn is_empty_capture_mark(node: &Node) -> bool {
  node.get_type() == Some(NodeType::ElementNode)
    && node.get_first_child().is_none()
    && node.get_name().ends_with("_Capture_")
}

/// A processing instruction's data, `key="value"` pairs (Perl Document.pm:707-709 `insertPI`): the main "operator"
/// first (`class`, `package`, `options`), each only when its value is true to Perl (`$attrib{$_} ? ($_) : ()`: not
/// empty, not `0`), then the other keys sorted (`sort keys %attrib`), so the order is the keys' and not the hash
/// table's (det354 C3). An operator key with a false value is left out altogether, as Perl's second list excludes the
/// three names (review rev78w finding 6).
fn pi_data(attributes: &HashMap<String, String>) -> String {
  let mut other_keys: Vec<&str> = attributes
    .keys()
    .map(String::as_str)
    .filter(|k| !matches!(*k, "class" | "package" | "options"))
    .collect();
  other_keys.sort_unstable();
  let operator_keys = ["class", "package", "options"].into_iter().filter(|key| {
    attributes
      .get(*key)
      .is_some_and(|value| !value.is_empty() && value != "0")
  });
  operator_keys
    .chain(other_keys)
    .filter_map(|key| attributes.get(key).map(|value| s!("{}=\"{}\"", key, value)))
    .collect::<Vec<_>>()
    .join(" ")
}

/// An element's `_ID_counter_*` attributes, the counters `generate_id` keeps for the ids minted under it.
pub fn id_counters(node: &Node) -> Vec<(String, String)> {
  node
    .get_attributes()
    .into_iter()
    .filter(|(key, _)| key.starts_with("_ID_counter"))
    .collect()
}

#[cfg(test)]
mod pi_data_order {
  use super::{HashMap, pi_data};

  /// Perl Document.pm:707-708: `class`/`package`/`options` first, then the rest in key order, whatever order the map
  /// holds them in (det354 C3).
  #[test]
  fn a_pi_lists_its_operator_then_its_keys_sorted() {
    for listed in [["zeta", "alpha", "mid"], ["mid", "zeta", "alpha"], [
      "alpha", "mid", "zeta",
    ]] {
      let mut attributes: HashMap<String, String> = HashMap::default();
      for key in listed {
        attributes.insert(key.to_string(), format!("{key}-v"));
      }
      attributes.insert("package".to_string(), "p".to_string());
      assert_eq!(
        pi_data(&attributes),
        r#"package="p" alpha="alpha-v" mid="mid-v" zeta="zeta-v""#
      );
    }
  }

  /// Perl Document.pm:707 keeps `class`/`package`/`options` only when the value is true (`$attrib{$_} ? ($_) : ()`):
  /// an empty or `0` one is left out, where it printed as `options=""` (review rev78w finding 6); another key with an
  /// empty value stays, as Perl's `sort keys` list takes every other key.
  #[test]
  fn a_pi_drops_an_operator_key_perl_reads_as_false() {
    let mut attributes: HashMap<String, String> = HashMap::default();
    attributes.insert("class".to_string(), "article".to_string());
    attributes.insert("options".to_string(), String::new());
    attributes.insert("package".to_string(), "0".to_string());
    attributes.insert("dpi".to_string(), String::new());
    assert_eq!(pi_data(&attributes), r#"class="article" dpi="""#);
    attributes.insert("options".to_string(), "11pt".to_string());
    assert_eq!(
      pi_data(&attributes),
      r#"class="article" options="11pt" dpi="""#
    );
  }
}

#[cfg(test)]
mod attribute_cleaners {
  use super::{is_xml_name, nmtokens_clean};

  /// The emitter's `class` cleaner: listings' brace/plus/backslash language
  /// literals, raw `@` names and a leaked `\par` become NMTOKENs; a valid
  /// list is untouched.
  #[test]
  fn class_values_become_nmtokens() {
    assert_eq!(
      nmtokens_clean("ltx_lst_language_{TeX}_LaTeX"),
      "ltx_lst_language_TeX_LaTeX"
    );
    assert_eq!(nmtokens_clean("ltx_lst_language_C++"), "ltx_lst_language_C");
    assert_eq!(
      nmtokens_clean("ltx_lst_language_C++ ltx_lst_language_C+ ltx_lst_language_C ltx_lstlisting"),
      "ltx_lst_language_C ltx_lstlisting"
    );
    assert_eq!(
      nmtokens_clean("ltx_lstlisting \\par\\par ltx_lst_language_\\lexer@cs"),
      "ltx_lstlisting parpar ltx_lst_language_lexercs"
    );
    assert_eq!(nmtokens_clean("fas fa-*"), "fas fa-");
    assert_eq!(
      nmtokens_clean("ltx_font_bold ltx_align_center"),
      "ltx_font_bold ltx_align_center"
    );
    assert_eq!(nmtokens_clean("{}"), "");
  }

  /// `xml:id` values: a valid Name is left alone; the rest go through
  /// `clean_id` (a leading `.` gets the `X` prefix, a `\par` leak is dropped).
  #[test]
  fn ids_are_xml_names() {
    assert!(is_xml_name("S2.I10.i1"));
    assert!(is_xml_name("_x-1"));
    assert!(!is_xml_name(".1"));
    assert!(!is_xml_name("S2.I10.i1\\par"));
    assert!(!is_xml_name("a:b"));
    assert_eq!(crate::common::cleaners::clean_id(".1"), "X.1");
    assert_eq!(
      crate::common::cleaners::clean_id("S2.I10.i1\\par"),
      "S2.I10.i1par"
    );
  }
}

#[cfg(test)]
mod serializer_escape {
  use super::{FileSink, SerializeSink, push_escaped_attr, push_escaped_text};

  /// The one-pass escape writes exactly what the sequential `replace` chain wrote (`&` first, then `>`, `<`, and for an
  /// attribute `"`, newline, tab), on strings made of every escaped character, the unescaped `\r` and `'`, entities
  /// already escaped, and non-ASCII text around them.
  #[test]
  fn serializer_escape_matches_sequential_replace() {
    fn text_by_replace(s: &str) -> String {
      s.replace('&', "&amp;")
        .replace('>', "&gt;")
        .replace('<', "&lt;")
    }
    fn attr_by_replace(s: &str) -> String {
      text_by_replace(s)
        .replace('"', "&quot;")
        .replace('\n', "&#10;")
        .replace('\t', "&#9;")
    }
    let alphabet = [
      "&", "<", ">", "\"", "'", "\r", "\t", "\n", "a", "é", "∑", "&amp;", "&lt;", "&#10;",
      "&quot;", ";", "#",
    ];
    let mut cases: Vec<String> = vec![
      String::new(),
      "plain".into(),
      "&amp;&amp;amp;".into(),
      "a<b>&c\"d'e\r\nf\tg".into(),
      "x\u{1F600}&\u{0300}<".into(),
    ];
    // Every string of up to three pieces of the alphabet.
    for a in alphabet {
      for b in alphabet {
        for c in alphabet {
          cases.push(format!("{a}{b}{c}"));
        }
      }
    }
    for case in &cases {
      let mut text = String::from("prefix");
      push_escaped_text(&mut text, case);
      assert_eq!(
        text,
        format!("prefix{}", text_by_replace(case)),
        "text {case:?}"
      );
      let mut attr = String::new();
      push_escaped_attr(&mut attr, case);
      assert_eq!(attr, attr_by_replace(case), "attribute {case:?}");
    }
  }

  /// The file sink writes the `String` sink's bytes with the trailing newlines trimmed to one, whatever the pushes'
  /// sizes against its chunk: small runs, newline-only pushes across a chunk boundary, pushes larger than a chunk.
  #[test]
  fn file_sink_writes_the_trimmed_string() {
    let pushes: &[&[&str]] = &[
      &["<a>", "\n", "  ", "text", "</a>", "\n"],
      &["0123456789", "\n\n\n", "\n\n", "x", "\n"],
      &[
        "abc",
        "a long segment\nlonger than a chunk\n\n",
        "\n",
        "tail\n\n\n",
      ],
      &["\n\n\n\n\n\n\n\n\n\n\n\n", "z"],
      &["", "\n"],
      &["no newline at all"],
    ];
    let dir = std::env::temp_dir().join(format!("lx-file-sink-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    for (n, case) in pushes.iter().enumerate() {
      for chunk in [1, 4, 8, 1 << 20] {
        let path = dir.join(format!("{n}.{chunk}.xml"));
        let mut sink = FileSink::new(std::fs::File::create(&path).expect("file"), chunk);
        let mut string = String::new();
        for push in *case {
          sink.push_str(push);
          string.push_str(push);
        }
        let written = sink.finish().expect("written");
        string.truncate(string.trim_end_matches('\n').len());
        string.push('\n');
        let file = std::fs::read_to_string(&path).expect("read");
        assert_eq!(file, string, "case {n}, chunk {chunk}");
        assert_eq!(written, string.len() as u64, "case {n}, chunk {chunk}");
      }
    }
    let _ = std::fs::remove_dir_all(&dir);
  }

  /// A failed write is kept, the first one: nothing more is written or counted after it, and `finish` returns it.
  #[cfg(target_os = "linux")]
  #[test]
  fn file_sink_keeps_the_first_write_error() {
    let full = std::fs::OpenOptions::new()
      .write(true)
      .open("/dev/full")
      .expect("/dev/full");
    let mut sink = FileSink::new(full, 4);
    sink.push_str("<a>");
    assert_eq!((sink.written, sink.error.is_none()), (0, true), "buffered");
    assert!(!sink.failed());
    sink.push_str("text\n");
    assert!(sink.failed());
    let first = sink.error.as_ref().map(std::io::Error::raw_os_error);
    assert_eq!(first, Some(Some(28)), "ENOSPC on the first chunk");
    assert_eq!(sink.written, 0);
    sink.push_str("a segment longer than a chunk\n");
    sink.push_str("</a>\n");
    assert_eq!(sink.written, 0, "nothing counted after the error");
    let err = sink.finish().expect_err("the write error");
    assert_eq!(err.raw_os_error(), Some(28));
  }
}

#[cfg(test)]
mod attribute_qnames {
  use libxml::tree::Node;

  use super::Document;

  /// An attribute is keyed by its qualified name, in the serializer and in the bookkeeping strip (Perl
  /// Document.pm:449-451, :491): `xml:lang` beside `lang` and `xml:id` beside `id` keep both, each with its own
  /// value, and only the non-namespaced `_a` is bookkeeping, so `xml:_a` stays (row XMLATTR).
  #[test]
  fn attributes_sharing_a_local_name_keep_their_own_qnames() {
    let mut document = Document::new();
    let xml = document.get_document_mut();
    let mut root = Node::new("document", None, xml).unwrap();
    xml.set_root_element(&root);
    for (order, pairs) in [
      ("lang", [("xml:lang", "en"), ("lang", "de")]),
      ("lang-rev", [("lang", "de"), ("xml:lang", "en")]),
      ("id", [("xml:id", "p1.x"), ("id", "plain")]),
      ("_a", [("_a", "1"), ("xml:_a", "2")]),
      ("_a-rev", [("xml:_a", "2"), ("_a", "1")]),
    ] {
      let mut p = Node::new("p", None, xml).unwrap();
      root.add_child(&mut p).unwrap();
      p.set_attribute("class", order).unwrap();
      for (name, value) in pairs {
        p.set_attribute(name, value).unwrap();
      }
    }
    document.finalize().unwrap();
    let serialized = document.serialize_to_string();
    let lines: Vec<&str> = serialized
      .lines()
      .filter(|l| l.contains("<p "))
      .map(str::trim)
      .collect();
    assert_eq!(lines, [
      r#"<p class="lang" lang="de" xml:lang="en"/>"#,
      r#"<p class="lang-rev" lang="de" xml:lang="en"/>"#,
      r#"<p class="id" id="plain" xml:id="p1.x"/>"#,
      r#"<p xml:_a="2" class="_a"/>"#,
      r#"<p xml:_a="2" class="_a-rev"/>"#,
    ]);
  }
}
