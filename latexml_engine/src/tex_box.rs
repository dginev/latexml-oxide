//! TeX Box
//!
//! Core TeX Implementation for LaTeXML

mod drawing_text;
mod line_indentation;
mod vlist_glue;

use std::cell::{Cell, RefCell};

use latexml_core::{
  common::{error::emit_warn, font::is_finished_paragraph, numeric_ops::round_to},
  stomach::{
    TEMPLATE_BRACE_AT, TEMPLATE_BRACE_OPEN, TEMPLATE_HAS_BRACES, digest_group_body_in_paragraph,
    frames_are_a_box, off_save_closer,
  },
  stored_dimension,
};

use crate::{prelude::*, tex_tables::row_boxes, text_box_args::font_command_as_box};

/// tex.web §1083 (`vpack(…, exactly | additional)`): `\vbox to <h>` is `h` high, a `spread <s>` box its contents'
/// height plus `s` — Perl `setHeight` (TeX_Box.pool.ltxml:549-552, :571-574), which the port had left out: `\vbox to
/// 50pt{\hbox{A}}` measured 6.83pt. A `\vtop` keeps its first box's height and takes the rest into its depth (§1087:
/// `d := x + d - h`, the packed box's height and depth less the first item's height): `\vtop to 30pt{\hbox{A}}` is
/// 6.83pt high and 23.17pt deep (Perl set the height, OXIDIZED_DESIGN_DIVERGENCES #420).
fn set_specified_height(whatsit: &mut Whatsit, top: bool) {
  let Some(height) = assigned_height(whatsit) else {
    return;
  };
  if top {
    let (_, packed_depth) = packed_size(whatsit.get_arg(2));
    let first = match whatsit.get_height() {
      Some(RegisterValue::Dimension(h)) => h,
      _ => Dimension::default(),
    };
    whatsit.set_depth(height.add(packed_depth).subtract(first));
  } else {
    whatsit.set_height(height);
  }
}

/// The height `vpack` sets a `\vbox` or `\vtop` to (tex.web §672): `to <h>`, or `spread <s>` over its natural one.
fn assigned_height(whatsit: &Whatsit) -> Option<Dimension> {
  let spec = whatsit.get_arg(1);
  if let Some(ArgWrap::Dimension(to)) = GetKeyVal!(spec, "to") {
    return Some(*to);
  }
  match GetKeyVal!(spec, "spread") {
    Some(ArgWrap::Dimension(spread)) => Some(packed_size(whatsit.get_arg(2)).0.add(*spread)),
    _ => None,
  }
}

/// The contents of a `\vbox` or `\vtop` packed as `\vbox` packs them (tex.web §668 `vpack`): the height down to the
/// last item's baseline and that item's depth. A `\vtop`'s contents are measured top-aligned, so they are measured
/// here as a bottom-aligned copy.
fn packed_size(contents: Option<&Digested>) -> (Dimension, Dimension) {
  let dimension = |value: Option<RegisterValue>| match value {
    Some(RegisterValue::Dimension(d)) => d,
    _ => Dimension::default(),
  };
  match contents.map(Digested::data) {
    Some(DigestedData::List(list)) => {
      let mut bottom = list.borrow().clone();
      bottom
        .properties
        .insert("vattach", Stored::String(pin!("bottom")));
      bottom
        .compute_size(SymHashMap::default())
        .map(|(_, height, depth)| (height, depth))
        .unwrap_or_default()
    },
    Some(_) => contents.map_or_else(Default::default, |item| {
      (dimension(item.get_height()), dimension(item.get_depth()))
    }),
    None => Default::default(),
  }
}

/// A box flagged as space: `\indent` (an empty hbox, tex.web §1091) and the phantoms (plain.tex/latex.ltx
/// `\finph@nt`: an hbox of the argument's size). `\lastbox` takes them, and an alignment cell keeps a leading one as its
/// content, not as padding (tex_tables.rs `extract_alignment_column`).
pub(crate) fn is_space_flagged_box(whatsit: &Whatsit) -> bool {
  matches!(
    whatsit.get_definition().get_cs_name().as_ref(),
    "\\indent"
      | "\\phantom"
      | "\\lx@text@hphantom"
      | "\\lx@math@hphantom"
      | "\\vphantom"
      | "\\mathstrut"
  )
}

/// tex.web §1110 `unpackage`: `\unhbox`/`\unhcopy` put a box's list into the current list. A register filled by
/// `\setbox0\hbox{…}` (LaTeX's `\sbox`, `\savebox`) holds the `\hbox` whatsit, whose list is its contents (argument 2);
/// Perl puts the whatsit back whole (`Whatsit::unlist` returns itself), so `\unhbox0\unskip` could not reach the box's
/// last glue, `\lastbox` after `\unhbox` took the whole box, and `\hbox{\unhcopy0}` kept a `to` width (KNOWN_PERL_ERRORS
/// #434). Any other box goes back as it is. `\unhcopy` puts back copies (§1110 `copy_node_list`): a later `\lastbox` or
/// `\wd` acts on them, not on the register's box. Put into a paragraph, the items are paragraph material
/// (`in_paragraph`): digested inside the `\hbox`, a `\parbox` there — in a group's body — was restricted-box material,
/// and one spliced at a paragraph's start was set apart as a paragraph of its own; what a box inside holds stays
/// restricted (`\rotatebox{90}{\parbox…}`). In math mode, where TeX refuses to unpack a box ("Incompatible list
/// can't be unboxed"), the box goes back whole, as Perl does: LaTeXML is in math mode inside `$\emph{…}$`, where TeX is
/// not.
fn hlist_of(stuff: &Digested, copy: bool) -> Vec<Digested> {
  crate::latex_constructs::note_box_used(stuff);
  if lookup_bool_sym(pin!("IN_MATH")) {
    return stuff.unlist();
  }
  let items = match stuff.data() {
    _ if let Some(row) = row_boxes(stuff) => row,
    DigestedData::Whatsit(w)
      if w
        .try_borrow()
        .is_ok_and(|w| w.get_definition().get_cs_name().as_ref() == "\\hbox") =>
    {
      w.borrow()
        .get_arg(2)
        .map(Digested::unlist)
        .unwrap_or_default()
    },
    _ => stuff.unlist(),
  };
  let in_paragraph = lookup_mode() == pin!("horizontal");
  items
    .into_iter()
    .map(|item| {
      let mut item = spliced(item, in_paragraph, copy);
      // In a paragraph each is an item of its line (tex.web §1076): a minipage keeps its own (vertical) mode, and
      // the paragraph's repack (stomach.rs `repack_paragraph`) stopped at it, stacking tcolorbox's `sidebyside`
      // halves (`\unhbox\tcb@upperbox\kern…\unhbox\tcb@lowerbox`) instead of setting them side by side.
      if in_paragraph && matches!(item.data(), DigestedData::Whatsit(_)) {
        item.set_property("in_hlist", true);
      }
      item
    })
    .collect()
}

/// tex.web §1110 `unpackage` for `\unvbox`/`\unvcopy` (§1109 `vmode+un_vbox`): the box's list goes into the current
/// vertical list and the box itself — its dimensions, its `to` height, its being one item — is gone. A register
/// filled by `\setbox0\vbox{…}` or `\vtop{…}` holds the whatsit, whose list is its contents (argument 2). Perl puts the
/// whatsit back whole (`Whatsit::unlist` returns itself, TeX_Box.pool.ltxml:725-742), so a `\lastbox` after `\unvbox`
/// took the whole box and a peel loop never ended: `\setbox\pb=\vbox{\unvbox\pb \global\setbox\lb=\lastbox}` took the
/// box, left an empty `\vbox{}`, and took that again the next round, for ever (infernce.sty's `\@adjustPremises`, under
/// every semantic.sty `\inference`: ~315 arXiv `oom:alloc_failed` Fatals, among them 1603.01635 and 2506.05832;
/// KNOWN_PERL_ERRORS #840; the study's other `\lastbox` users, 1209.2208 and math0301370, fail elsewhere). `\unvcopy`
/// puts back copies (§1110 `copy_node_list`).
///
/// The list is put back where it goes into a vertical box's own list (`\vbox`, `\vtop`, `\parbox` contents:
/// [`in_vertical_box_list`]), where LaTeXML sets the box's lines as lines, bracketed by a pair of boundary marks
/// ([`splice_mark`]): the box's end closed whatever its contents had opened (§1086 `vbox_group`: `end_graf`; a
/// minipage's or `\parbox`'s `ltx:p`; a `\noindent` paragraph's `ltx:para`), and the end mark closes it in the new
/// list, so what follows the spliced material starts a line of its own (without it: "Para two.More.", "MiniA" and
/// "AfterA" side by side). Elsewhere — the main vertical list, a float's, footnote's or minipage's body — and in math
/// the box goes back whole, as Perl's: spliced there, its hboxes ran together into one paragraph
/// (OXIDIZED_DESIGN_DIVERGENCES #637; the shape needs R6, `\hbox` in vertical mode as a line, and a ruling: repro
/// boxes-groups/box_primitives_unpack cases 8-9).
fn vlist_of(stuff: &Digested, copy: bool) -> Vec<Digested> {
  crate::latex_constructs::note_box_used(stuff);
  let is_vbox = |w: &Whatsit| {
    matches!(
      w.get_definition().get_cs_name().as_ref(),
      "\\vbox" | "\\vtop"
    )
  };
  match stuff.data() {
    DigestedData::Whatsit(w)
      if !lookup_bool_sym(pin!("IN_MATH"))
        && w.try_borrow().is_ok_and(|w| is_vbox(&w))
        && in_vertical_box_list() =>
    {
      let mut items: Vec<Digested> = w
        .borrow()
        .get_arg(2)
        .map(Digested::unlist)
        .unwrap_or_default();
      if copy {
        items = items
          .into_iter()
          .map(|item| spliced(item, false, true))
          .collect();
      }
      // A list of nothing but the marks of earlier splices brackets nothing: put back empty, as the box was.
      if items.iter().all(is_splice_mark) {
        return Vec::new();
      }
      let serial = SPLICE_SERIAL.get() + 1;
      SPLICE_SERIAL.set(serial);
      if let (Some(begin), Some(end)) = (
        splice_mark(&T_CS!("\\lx@splice@begin"), serial, true),
        splice_mark(&T_CS!("\\lx@splice@end"), serial, false),
      ) {
        items.insert(0, begin);
        items.push(end);
      }
      items
    },
    _ => stuff.unlist(),
  }
}

/// Whether the current list is a vertical box's own (`VBoxContents`: `\vbox`, `\vtop`, `\parbox`, a `p` column's
/// cell): the frame its mode was bound in (`begin_mode`'s `BOUND_MODE`) is the one the box reader marked
/// (`lx@vbox@list`, base_utilities.rs `predigest_list_in_mode`). A group inside the box is still the box's list; a
/// minipage, a float, a footnote begun in it are lists of their own.
fn in_vertical_box_list() -> bool {
  for frame in 0..undo_depth() {
    if is_value_bound("BOUND_MODE", Some(frame)) {
      return is_value_bound("lx@vbox@list", Some(frame));
    }
  }
  false
}

thread_local! {
  /// The serial of the last spliced list ([`vlist_of`]); a pair of boundary marks shares one.
  static SPLICE_SERIAL: Cell<i64> = const { Cell::new(0) };
  /// The begin marks absorbed whose end mark is not yet: serial → the [`SPLICE_ATTRIBUTE`] value of the element it
  /// recorded, and that element's name then.
  static SPLICE_STARTS: RefCell<HashMap<i64, (String, SymStr)>> = RefCell::default();
}

/// Clear unmatched splice begin-marks between conversions so an aborted paper
/// or `\vsplit`-discarded end mark never leaks across papers or `arena::reset()`.
pub fn reset_splice_state() {
  SPLICE_SERIAL.with(|s| s.set(0));
  SPLICE_STARTS.with(|starts| starts.borrow_mut().clear());
}

/// The internal attribute by which a begin mark records the element it was absorbed in — a value, not a node handle,
/// which `rename_node` or a removal would leave dangling —, removed again by the end mark of the splice that set it
/// (and stripped from the output with every `_` attribute should that end mark not come).
const SPLICE_ATTRIBUTE: &str = "_lx_splice";

/// A boundary mark of a list `\unvbox` spliced ([`vlist_of`]), `cs` `\lx@splice@begin` or `\lx@splice@end`: no node in
/// TeX, so the list-tail primitives see through it (stomach.rs `is_list_tail_transparent`) and it reverts as nothing.
/// Absorbed, the begin mark records the element the list starts in; the end mark closes back to it whatever the list
/// opened and left open — only to that element, only while it is open under the same name, only if what lies between
/// may auto-close, and nothing at all for an end mark whose begin mark was not absorbed (a `\vsplit` took it).
fn splice_mark(cs: &Token, serial: i64, begins: bool) -> Option<Digested> {
  let definition = lookup_definition(cs).ok().flatten()?;
  let mut mark = Whatsit {
    definition,
    ..Whatsit::default()
  };
  // What a constructor's invocation gives every whatsit (constructor.rs): its font, mode and math flag; the sizing
  // pass reads the font.
  let font = lookup_font().unwrap_or_else(|| Rc::new(Font::text_default()));
  mark.set_property("font", Stored::Font(font));
  mark.set_property("isMath", false);
  mark.set_property("mode", lookup_mode());
  mark.set_property("alignmentSkippable", true);
  mark.set_property("lx@splice", Stored::Int(serial));
  mark.set_property("lx@splice@begins", begins);
  mark.set_property("reversion", Tokens!());
  Some(Digested::from(mark))
}

/// Whether `item` is a boundary mark of a spliced list ([`splice_mark`]).
fn is_splice_mark(item: &Digested) -> bool {
  match item.data() {
    DigestedData::Whatsit(w) => w.try_borrow().is_ok_and(|w| {
      matches!(
        w.get_definition().get_cs_name().as_ref(),
        "\\lx@splice@begin" | "\\lx@splice@end"
      )
    }),
    _ => false,
  }
}

/// The begin mark's absorption ([`splice_mark`]): record the current element, by the [`SPLICE_ATTRIBUTE`] it already
/// carries (an enclosing splice began there) or one it now gets.
fn absorb_splice_begin(document: &mut Document, serial: i64) -> Result<()> {
  let Some(mut node) = document.get_element() else {
    return Ok(());
  };
  let value = match node.get_attribute(SPLICE_ATTRIBUTE) {
    Some(value) => value,
    None => {
      let value = serial.to_string();
      node.set_attribute(SPLICE_ATTRIBUTE, &value)?;
      value
    },
  };
  let qname = document::get_node_qname(&node);
  SPLICE_STARTS.with_borrow_mut(|starts| starts.insert(serial, (value, qname)));
  Ok(())
}

/// The end mark's absorption ([`splice_mark`]): close back to the element its begin mark recorded.
fn absorb_splice_end(document: &mut Document, serial: i64) -> Result<()> {
  let Some((value, qname)) = SPLICE_STARTS.with_borrow_mut(|starts| starts.remove(&serial)) else {
    return Ok(());
  };
  let Some(current) = document.get_element() else {
    return Ok(());
  };
  let mut node = current.clone();
  let mut closeable = true;
  loop {
    if node.get_attribute(SPLICE_ATTRIBUTE).as_deref() == Some(value.as_str()) {
      break;
    }
    closeable &= document::can_auto_close(&node);
    match node.get_parent() {
      Some(parent) if parent.get_type() == Some(NodeType::ElementNode) => node = parent,
      _ => return Ok(()),
    }
  }
  if closeable && node != current && document::get_node_qname(&node) == qname {
    document.close_to_node(&node, true)?;
  }
  // The begin mark that gave the element its value ends last of those sharing it (the splices nest): the record goes.
  if value == serial.to_string() {
    node.remove_attribute(SPLICE_ATTRIBUTE)?;
  }
  Ok(())
}

/// An item put back by `\unhbox` (`copy` false: itself, unless it must be marked as paragraph material) or `\unhcopy`
/// (`copy`: a copy, arguments and body included). `in_paragraph` marks the item and the items of a group's body, never
/// what a constructor's arguments hold, nor an environment's body, which is digested in its own mode (restricted
/// horizontal unless declared: `{rotate}`'s `\parbox` stays a box's content, as typed; arXiv 2605.20645's
/// `\rotatebox{90}{\parbox…}` shape).
fn spliced(item: Digested, in_paragraph: bool, copy: bool) -> Digested {
  if !copy && !in_paragraph {
    return item;
  }
  match item.data() {
    DigestedData::Whatsit(w) => match w.try_borrow() {
      Ok(w) => {
        let mut whatsit = w.clone();
        if copy {
          whatsit.args = std::mem::take(&mut whatsit.args)
            .into_iter()
            .map(|arg| arg.map(|arg| spliced(arg, false, true)))
            .collect();
        }
        if let Some(Stored::Digested(body)) = whatsit.properties.get("body").cloned() {
          // No declared mode: a group (`\lx@hidden@bgroup`), whose body shares the box's list; an environment's body
          // has its own. Constructors that start a mode in `before_digest` (inline math, notes) pass too — harmless:
          // only `\parbox` and `{minipage}` read the mark, marked anyway in a note and ignored in math.
          let shares_list = whatsit
            .get_definition()
            .declared_mode()
            .is_none_or(|declared| declared.mode.is_none());
          whatsit.properties.insert(
            "body",
            Stored::Digested(spliced(body, in_paragraph && shares_list, copy)),
          );
        }
        if in_paragraph {
          whatsit.set_property("in_paragraph", true);
        }
        Digested::from(whatsit)
      },
      Err(_) => item.clone(),
    },
    DigestedData::List(list) => match list.try_borrow() {
      Ok(list) => {
        let mut list = list.clone();
        list.boxes = std::mem::take(&mut list.boxes)
          .into_iter()
          .map(|item| spliced(item, in_paragraph, copy))
          .collect();
        Digested::from(list)
      },
      Err(_) => item.clone(),
    },
    _ => item,
  }
}

/// `\unvbox`/`\unvcopy` of a list LaTeXML does not unpack (a `\vsplit` piece, a list without a mode: R2) goes back
/// as one item at its contents' natural size: the split height, or a `\ht`/`\dp`/`\wd` set on the box, belongs to
/// the box, not to the list `unpackage` puts back (tex.web §1110). `\vbox{\unvbox2}` of a piece split `to 12pt`
/// measured 12pt; TeX's is the line's 6.83pt. Residual (R2): a piece of several lines is measured side by side.
fn at_natural_size(stuff: Digested) -> Digested {
  const BOX_SIZE: [&str; 3] = ["height", "depth", "width"];
  if let DigestedData::List(list) = stuff.data()
    && let Ok(list) = list.try_borrow()
    && BOX_SIZE.iter().any(|key| list.properties.contains_key(key))
  {
    let mut natural = list.clone();
    for key in BOX_SIZE
      .iter()
      .chain(&["cached_width", "cached_height", "cached_depth"])
    {
      natural.properties.remove(key);
    }
    return Digested::from(natural);
  }
  stuff
}

/// Perl: hackVBoxAttachment($box, $valign)
/// Sets vattach on the box, with special handling for \halign alignment objects.
///
/// For \halign inside \vbox/\vtop, vattach must be set on the alignment's XML
/// attributes (so it becomes an attribute on `<tabular>`), NOT on the box property
/// (which would end up on `<para>` via insertBlock).
///
/// Perl's List() simplification returns single-item vertical lists unwrapped,
/// so $box->getProperty('alignment') finds the alignment directly. In Rust,
/// Lists are not simplified, so we must walk into children to find it.
fn hack_vbox_attachment(whatsit: &mut Whatsit, valign: &'static str) {
  if let Some(content_box) = whatsit.get_arg_mut(2)
    && !set_halign_vattach(content_box, valign)
  {
    // No \halign alignment found — set vattach as property on the box
    content_box.set_property("vattach", valign);
  }
}

/// A rule node (tex.web §138).
pub(crate) fn is_rule(whatsit: &Whatsit) -> bool {
  matches!(
    whatsit.get_definition().get_cs_name().as_ref(),
    "\\hrule" | "\\vrule"
  )
}

/// An hlist or vlist node, what `\lastbox` takes (tex.web §1080): not a character, a formula, a rule, a penalty,
/// glue, a kern or a space. `\indent` and the phantoms are hboxes (plain.tex), though flagged as space here.
pub(crate) fn is_box_node(item: &Digested) -> bool {
  match item.data() {
    DigestedData::TBox(_) => false,
    DigestedData::Whatsit(w) => w.try_borrow().is_ok_and(|w| {
      is_space_flagged_box(&w)
        || !(is_rule(&w)
          || w.is_math()
          || w
            .get_property("mode")
            .is_some_and(|mode| mode.to_string() == "math")
          || [
            "isPenalty",
            "isSkip",
            "isKern",
            "isVerticalSpace",
            "isSpace",
            "isHorizontalRule",
            "isVerticalRule",
          ]
          .iter()
          .any(|key| w.get_property_bool(key)))
    }),
    _ => ![
      "isPenalty",
      "isSkip",
      "isKern",
      "isVerticalSpace",
      "isSpace",
    ]
    .iter()
    .any(|key| item.get_property_bool(key)),
  }
}

/// A vertical box is as wide as its widest item (tex.web §668 `vpack`), and a paragraph's lines are `\hsize` wide
/// (§889): a `\vbox`/`\vtop` whose every box item is a paragraph of text records that width in a picture label, as a
/// `\parbox` does, so the label wraps at it (`svg.rs` `is_measured_box`). One holding an `\hbox` (or an `\mbox`,
/// `\makebox`, `\fbox`, `\raisebox`, `\textsuperscript`, `\footnotemark`), beside its paragraphs or in one, records
/// none and keeps `nowrap`: an `\hbox` never breaks, though TeX still wraps the paragraph around it (row PICVBOXLRBOX).
/// An environment is a box item here: a `\list`'s lines are `\linewidth` wide (latex.ltx `\list`'s `\parshape`), which
/// the paragraph does not record. Only in a picture's own drawing (not a pgf `svg:` one) and in a box 0pt wide
/// (`\rlap{\vbox{\hsize…}}`), which breaks no line else (LaTeXML-common.xsl): elsewhere it would re-lay out every raw
/// class's `\vbox` (OXIDIZED_DESIGN_DIVERGENCES #1332).
fn note_paragraph_width(
  document: &Document,
  contents: &Digested,
  attr: &mut HashMap<String, String>,
) -> Result<()> {
  // Whether every box item of `item` is a paragraph, counting them in `paragraphs`. An item of no width (an empty
  // `\hbox`, a `\par`, `\centering`'s markers) cannot widen the box; glue, kerns and penalties are no box
  // (`is_box_node`).
  fn only_paragraphs(item: &Digested, paragraphs: &mut usize) -> bool {
    if is_finished_paragraph(item) {
      *paragraphs += 1;
      return !holds_hbox(item);
    }
    if matches!(item.data(), DigestedData::List(_)) {
      return item
        .unlist_ref()
        .iter()
        .all(|bx| only_paragraphs(bx, paragraphs));
    }
    !is_widening_box(item)
  }
  // An `\hbox` in the paragraph never breaks, where the browser's wider font would break it: on TeX's vertical list
  // before the paragraph (Perl's `repackHorizontal`, Stomach.pm:452-470, packs it in) or in its line alike.
  fn holds_hbox(paragraph: &Digested) -> bool {
    paragraph.unlist_ref().iter().any(|item| {
      if matches!(item.data(), DigestedData::List(_)) {
        holds_hbox(item)
      } else {
        item.get_property("mode").is_some_and(
          |mode| !matches!(&*mode, Stored::String(mode) if *mode == pin!("horizontal")),
        ) && is_widening_box(item)
      }
    })
  }
  fn is_widening_box(item: &Digested) -> bool {
    is_box_node(item)
      && item
        .get_width(None)
        .ok()
        .flatten()
        .is_some_and(|w| w.value_of() != 0)
  }
  let measured_here = || {
    let mut node = Some(document.get_node().clone());
    // (the nearest box that says its width)
    let mut width: Option<String> = None;
    while let Some(current) = node {
      let qname = document::get_node_qname(&current);
      width = width.or_else(|| current.get_attribute("width"));
      if qname == pin!("ltx:picture") || width.as_deref() == Some("0.0pt") {
        return true;
      }
      if with(qname, |q| q.starts_with("svg:")) {
        return false;
      }
      node = current.get_parent();
    }
    false
  };
  let mut paragraphs = 0;
  if measured_here()
    && only_paragraphs(contents, &mut paragraphs)
    && paragraphs > 0
    && let Some(width) = contents.get_width(None).ok().flatten()
  {
    attr.insert("width".to_string(), width.to_attribute());
  }
  Ok(())
}

/// Walk into a Digested tree to find a \halign Whatsit with an 'alignment' property.
/// If found, set vattach on the alignment's XML attributes and return true.
/// Returns false if no \halign alignment was found.
fn set_halign_vattach(digested: &Digested, valign: &str) -> bool {
  match digested.data() {
    DigestedData::Whatsit(w) => {
      let w_ref = w.borrow();
      if w_ref.get_property("alignment").is_some() {
        // Check if this whatsit's definition is \halign
        let def = w_ref.get_definition();
        let is_halign = *def.get_cs_name() == *"\\halign";
        if is_halign {
          // Get the alignment property value and set vattach on it
          if let Some(Cow::Borrowed(Stored::Digested(alignment_dig))) =
            w_ref.get_property("alignment")
            && let DigestedData::Alignment(ref alignment_cell) = *alignment_dig.data()
          {
            alignment_cell
              .borrow_mut()
              .get_xml_attributes_mut()
              .insert(String::from("vattach"), String::from(valign));
            return true;
          }
        }
        // Has alignment but not \halign (e.g. tabular) — don't set vattach
        return false;
      }
      false
    },
    DigestedData::List(list_cell) => {
      // Walk children to find a \halign
      let children = list_cell.borrow().unlist();
      for child in children.iter() {
        if set_halign_vattach(child, valign) {
          return true;
        }
      }
      false
    },
    _ => false,
  }
}

/// Helper to get (width, height, depth) from a Digested node_box without mutable borrows.
/// This avoids RefCell conflicts when called during the absorption pipeline.
/// For simple TBox/Whatsit: reads the declared width/height/depth, else the cached ones.
/// For Lists: sums child box widths and takes max height/depth.
fn fobj_get_size(digested: &Digested) -> (Dimension, Dimension, Dimension) {
  // Declared before cached: Perl's `\ht` setter writes `cheight` too (TeX_Box.pool.ltxml:620-628, Box.pm `setHeight`),
  // so a size measured before it never wins (repro graphics-tikz/node_box_declared_size_over_measured; 2408.03209).
  // A declared size stored as a String (diagbox, `\rotate[f]`, "1em") is no Dimension: the measured one stands.
  fn read_dims(d: &Digested) -> (Dimension, Dimension, Dimension) {
    d.with_properties(|props| {
      let dim = |declared: &str, cached: &str| {
        stored_dimension(props.get(declared))
          .or_else(|| stored_dimension(props.get(cached)))
          .unwrap_or_default()
      };
      (
        dim("width", "cached_width"),
        dim("height", "cached_height"),
        dim("depth", "cached_depth"),
      )
    })
  }
  let dims = read_dims(digested);
  if dims.0.value_of() != 0 || dims.1.value_of() != 0 || dims.2.value_of() != 0 {
    return dims;
  }
  // If zero dims: for Lists, sum children's dimensions
  if let DigestedData::List(list_cell) = digested.data()
    && let Ok(list) = list_cell.try_borrow()
  {
    let mut total_w: i64 = 0;
    let mut max_h: i64 = 0;
    let mut max_d: i64 = 0;
    for child in &list.boxes {
      let (cw, ch, cd) = fobj_get_size(child);
      total_w += cw.value_of();
      max_h = max_h.max(ch.value_of());
      max_d = max_d.max(cd.value_of());
    }
    return (
      Dimension::new(total_w),
      Dimension::new(max_h),
      Dimension::new(max_d),
    );
  }
  dims
}

/// Perl: collapseSVGGroup (TeX_Box.pool.ltxml L199-271)
/// Collapse/remove/unwrap unneeded svg:g elements to reduce tree depth.
fn collapse_svg_group(document: &mut Document, node: &mut Node) -> Result<()> {
  use latexml_core::common::xml::element_nodes;

  // Collapsible SVG group attributes (Perl L193-197)
  const COLLAPSIBLE: &[&str] = &[
    "fill",
    "fill-rule",
    "fill-opacity",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-dasharray",
    "stroke-dashoffset",
    "stroke-opacity",
    "color",
  ];

  // Record public (non-internal) attributes on this node
  let nodeattr: HashMap<String, String> = node
    .get_attributes()
    .into_iter()
    .filter(|(k, _)| !k.starts_with('_'))
    .collect();
  // Perl L208: skip if clip-path is set
  if nodeattr.contains_key("clip-path") {
    return Ok(());
  }

  let is_svg_g = |n: &Node| -> bool { document::with_node_qname(n, |q| q == "svg:g") };

  // Step 1: Remove empty svg:g children (Perl L211-214)
  let mut children = element_nodes(node);
  let mut nempty = 0;
  for c in &children {
    if is_svg_g(c) && element_nodes(c).is_empty() {
      document.remove_node(c.clone());
      nempty += 1;
    }
  }
  if nempty > 0 {
    children = element_nodes(node);
  }

  // Step 2: Pop leading children that completely mask parent attributes (Perl L218-228)
  // If a leading child svg:g has collapsible attributes covering ALL of parent's attributes,
  // the child "masks" the parent — move it before parent in the DOM.
  let nodeattr_count = nodeattr.len();
  let mut npopped = 0;
  while !children.is_empty() && is_svg_g(&children[0]) {
    let c = &children[0];
    let mut nmasked = 0;
    for (key, _val) in c.get_attributes() {
      if !key.starts_with('_') && COLLAPSIBLE.contains(&key.as_str()) && nodeattr.contains_key(&key)
      {
        nmasked += 1;
      }
    }
    if nmasked != nodeattr_count {
      break; // child doesn't completely mask parent
    }
    // Move child before node in parent
    let mut child = children.remove(0);
    node.add_prev_sibling(&mut child)?;
    npopped += 1;
  }

  // Step 3: Push trailing children that completely mask parent attributes (Perl L230-237)
  let mut npushed = 0;
  while !children.is_empty() && is_svg_g(children.last().unwrap()) {
    let c = children.last().unwrap();
    let mut nmasked = 0;
    for (key, _val) in c.get_attributes() {
      if !key.starts_with('_') && COLLAPSIBLE.contains(&key.as_str()) && nodeattr.contains_key(&key)
      {
        nmasked += 1;
      }
    }
    if nmasked != nodeattr_count {
      break; // child doesn't completely mask parent
    }
    // Move child after node in parent
    let mut child = children.pop().unwrap();
    node.add_next_sibling(&mut child)?;
    npushed += 1;
  }
  if npopped > 0 || npushed > 0 {
    children = element_nodes(node);
  }

  // Step 4: Remove redundant svg:g children (same attributes as parent, Perl L239-250)
  let mut nredundant = 0;
  for c in &children {
    if is_svg_g(c) {
      let mut is_same = true;
      for (key, val) in c.get_attributes() {
        if key.starts_with('_') {
          continue;
        }
        // Perl L245-246: different value OR key is 'transform' → not redundant
        if val != *nodeattr.get(&key).unwrap_or(&String::new()) || key == "transform" {
          is_same = false;
          break;
        }
      }
      if is_same {
        document.unwrap_nodes(c.clone())?;
        nredundant += 1;
      }
    }
  }
  if nredundant > 0 {
    children = element_nodes(node);
  }

  // Step 5: Merge single svg:g child into parent (Perl L254-270)
  if children.len() == 1 && is_svg_g(&children[0]) {
    let c = &children[0];
    let mut av: HashMap<String, String> = HashMap::default();
    let mut mergeable = true;
    for (key, val) in c.get_attributes() {
      if key.starts_with('_') || COLLAPSIBLE.contains(&key.as_str()) {
        av.insert(key, val);
      } else if key == "transform" {
        // Compose transforms: parent's transform + child's transform
        let composed = if let Some(parent_t) = nodeattr.get("transform") {
          format!("{} {}", parent_t, val)
        } else {
          val
        };
        av.insert(key, composed);
      } else {
        mergeable = false;
        break;
      }
    }
    if mergeable {
      for (key, val) in &av {
        node.set_attribute(key, val)?;
      }
      document.unwrap_nodes(children[0].clone())?;
    }
  }

  Ok(())
}

/// Options for [`framed_properties`] (Perl `framedProperties(%options)`,
/// TeX_Box.pool.ltxml #2829).
#[derive(Default)]
pub struct FramedOptions {
  /// the frame kind (default "rectangle")
  pub frame:           Option<String>,
  /// the margin separation, e.g. `margin => '\fboxsep'`
  pub margin:          Option<String>,
  /// the rule thickness
  pub rule:            Option<String>,
  /// the rule color (default, the current font color)
  pub color:           Option<String>,
  /// the background color (default, NONE)
  pub backgroundcolor: Option<String>,
}

/// `\smash`'s box has no height (`top`) or no depth (`bottom`) in TeX (latex.ltx:15630, amsmath.sty:940), where ours
/// keeps its content's size for what is drawn: TeX's, for [`tex_height_and_depth`].
pub fn smash_properties(
  content: Option<&Digested>,
  top: bool,
  bottom: bool,
) -> Result<SymHashMap<Stored>> {
  let (h, d) = match content {
    Some(content) if !(top && bottom) => tex_height_and_depth(content)?,
    _ => Default::default(),
  };
  let side =
    |smashed: bool, size| Stored::Dimension(if smashed { Dimension::default() } else { size });
  Ok(stored_map!("tex_height" => side(top, h), "tex_depth" => side(bottom, d)))
}

/// The height and depth of TeX's box: `bx`'s own, but where a piece on its line states others (`tex_height`,
/// `tex_depth`: a `\smash`), the largest over the line's pieces. A box is followed inside only
/// where it is exactly as high and deep as what it holds (a group, `\mbox`, a formula), so never into stacked lines.
pub fn tex_height_and_depth(bx: &Digested) -> Result<(Dimension, Dimension)> {
  let (_, h, d, ..) = bx.clone().get_size(None)?;
  let stated = |key: &str| stored_dimension(bx.get_property(key).as_deref());
  let (tex_h, tex_d) = (stated("tex_height"), stated("tex_depth"));
  if tex_h.is_some() || tex_d.is_some() {
    return Ok((tex_h.unwrap_or(h), tex_d.unwrap_or(d)));
  }
  over_the_line(bx, (h, d), tex_height_and_depth)
}

/// How far `bx` draws above and below its base line. TeX sets what an `\hbox` holds from that line, whatever `\ht` and
/// `\dp` say (tex.web §623), and what a `\vbox` holds from its height down, each glue as the box sets it (§629-§634:
/// `\vss` on top lifts the contents over a box too low for them, `vlist_glue`). PiCTeX's `\ht\!picbox=\!Ytop` is 0pt
/// over and under a dotted line (cond-mat9712192). A drawing (pgf's, by specials) is as high as it says itself.
pub fn drawn_height_and_depth(bx: &Digested) -> Result<(Dimension, Dimension)> {
  let (_, h, d, ..) = bx.clone().get_size(None)?;
  if let DigestedData::Whatsit(whatsit) = bx.data() {
    let whatsit = whatsit.borrow();
    let content = whatsit.get_arg(2);
    if let (Some(content), Some(up)) = (
      content,
      stored_dimension(whatsit.get_property("y").as_deref()),
    ) {
      let ((h, d), zero) = (drawn_height_and_depth(content)?, Dimension::default());
      return Ok((h.add(up).larger(zero), d.subtract(up).larger(zero)));
    }
    if let (Some(content), true) = (content, is_hbox(&whatsit)) {
      return drawn_height_and_depth(content);
    }
    if let (Some(content), true) = (content, whatsit.get_property_bool("is_vbox")) {
      let (_, list_h, list_d, ..) = content.clone().get_size(None)?;
      let (first, last) = match assigned_height(&whatsit) {
        Some(target) => vlist_glue::drawn_shift(content, packed_size(Some(content)).0, target)?,
        None => Default::default(),
      };
      let below = list_h.add(list_d).add(last).subtract(h);
      return Ok((
        h.subtract(first).larger(Dimension::default()),
        d.larger(below),
      ));
    }
    if whatsit.has_property("height") {
      return Ok((h, d));
    }
  }
  if bx.get_property_string("mode").ends_with("vertical") {
    return Ok((h, d));
  }
  let natural = at_natural_size(bx.clone());
  let (_, h, d, ..) = natural.clone().get_size(None)?;
  over_the_line(&natural, (h, d), drawn_height_and_depth)
}

/// The largest `measure` over the pieces of the line `bx` holds, where it is exactly as high and deep (`size`) as they
/// are; else `size`.
fn over_the_line(
  bx: &Digested,
  size: (Dimension, Dimension),
  measure: fn(&Digested) -> Result<(Dimension, Dimension)>,
) -> Result<(Dimension, Dimension)> {
  let pieces: Vec<Digested> = match bx.data() {
    DigestedData::List(_) => bx.unlist(),
    DigestedData::Whatsit(whatsit) => match bx.get_body()? {
      Some(body) => body.unlist(),
      None => (whatsit.borrow().get_args().iter().flatten())
        .flat_map(|arg| arg.unlist())
        .collect(),
    },
    _ => return Ok(size),
  };
  // (as `compute_boxes_size` sizes a line: glue has no height, but a `\vphantom`, a space too, declares its own)
  let sized = |piece: &&Digested| {
    piece.has_property("height")
      || !(piece.get_property_bool("isSpace") || piece.has_property("isEmpty"))
  };
  let (mut ours, mut measured) = <((Dimension, Dimension), (Dimension, Dimension))>::default();
  for piece in pieces.iter().filter(sized) {
    let (_, h, d, ..) = piece.clone().get_size(None)?;
    ours = (ours.0.larger(h), ours.1.larger(d));
  }
  if ours != size {
    return Ok(size);
  }
  for piece in pieces.iter().filter(sized) {
    let (h, d) = measure(piece)?;
    measured = (measured.0.larger(h), measured.1.larger(d));
  }
  Ok(measured)
}

/// Compute the properties required for a framed something.
///
/// Port of Perl `framedProperties` (TeX_Box.pool.ltxml L69-89, #2829):
/// consistent `framed`/`framecolor`/`backgroundcolor`/`cssstyle` attributes,
/// plus `padtop`/`padbottom`/`padleft`/`padright` Dimension properties
/// (margin + rule per side) that feed the whatsit size computation.
/// `cssstyle` carries `padding:` whenever a margin is given, and
/// `border-width:` only when the rule differs from the 0.4pt default.
pub fn framed_properties(options: FramedOptions) -> SymHashMap<Stored> {
  // Perl `$options{margin} && LookupDimension(...)`: an absent OR empty
  // option is falsy and skips the lookup entirely.
  let sep = options
    .margin
    .as_deref()
    .filter(|m| !m.is_empty())
    .and_then(|m| lookup_dimension_cs(m, false));
  let th = options
    .rule
    .as_deref()
    .filter(|r| !r.is_empty())
    .and_then(|r| lookup_dimension_cs(r, false));
  let pad = match (sep, th) {
    (Some(s), Some(t)) => Some(Dimension::new(s.value_of() + t.value_of())),
    (s, t) => s.or(t),
  };
  let th_pt = th.map(|t| t.to_attribute());
  let mut style_parts: Vec<String> = Vec::new();
  if let Some(s) = sep {
    style_parts.push(s!("padding:{}", s.to_attribute()));
  }
  if let (Some(t), Some(tp)) = (th, th_pt.as_deref())
    && tp != "0.4pt"
  {
    style_parts.push(s!("border-width:{}", t.to_attribute()));
  }
  let style = style_parts.join(";");

  let mut props: SymHashMap<Stored> = SymHashMap::default();
  props.insert(
    "framed",
    Stored::from(options.frame.unwrap_or_else(|| "rectangle".to_string())),
  );
  // Perl `LookupValue('font')->getColor` always yields a color (default
  // Black), so framecolor is always present.
  let framecolor = options
    .color
    .or_else(|| lookup_font().and_then(|f| f.get_color().map(|c| c.to_attribute())))
    .unwrap_or_else(|| s!("#000000"));
  props.insert("framecolor", Stored::from(framecolor));
  if let Some(bg) = options.backgroundcolor {
    props.insert("backgroundcolor", Stored::from(bg));
  }
  if !style.is_empty() {
    props.insert("cssstyle", Stored::from(style));
  }
  if let Some(p) = pad {
    props.insert("padtop", Stored::Dimension(p));
    props.insert("padbottom", Stored::Dimension(p));
    props.insert("padleft", Stored::Dimension(p));
    props.insert("padright", Stored::Dimension(p));
  }
  props
}

/// Marks an `\hrule`'s element in an `ltx:listingline`, for [`give_rules_their_rows`].
const RULE_ROW: &str = "_rule_row";

/// The `ltx:listingline` the current point stands in, inside nothing but the elements of running text (a colour, an
/// `\emph`, algpseudocodex's step).
fn open_text_line(document: &Document) -> Option<Node> {
  let mut node = document.get_element()?;
  while [pin!("ltx:text"), pin!("ltx:emph")].contains(&document::get_node_qname(&node)) {
    node = node.get_parent()?;
  }
  (document::get_node_qname(&node) == pin!("ltx:listingline")).then_some(node)
}

/// Is `node` the bar algorithm2e draws beside a nested block's lines (`\lx@algo@rule`)? It is no part of a statement.
pub fn is_indentation_bar(node: &Node) -> bool {
  document::get_node_qname(node) == pin!("ltx:rule")
    && node.get_attribute("width").as_deref() == Some("1px")
    && node.get_attribute("height").as_deref() == Some("100%")
}

/// An `\hrule` ends the paragraph before it, and the text after it begins one (tex.web §1094). A text line of an
/// `{algorithmic}`, which opened by itself, is one (latexml_package `algorithm_sty/text_lines.rs`) and closes. A line
/// `\State` or algorithm2e opened stays open, its number and labels are the whole line's ([`give_rules_their_rows`]).
fn end_text_line(document: &mut Document) -> Result<()> {
  if open_text_line(document).is_some()
    && let Some(line) = document.is_closeable("ltx:listingline")
  {
    document.close_to_node(&line, true)?;
    if line.has_attribute("_autoopened") {
      document.maybe_close_element("ltx:listingline")?;
    }
  }
  Ok(())
}

/// Set each `\hrule` of a closed `ltx:listingline` on a row of its own: between breaks after text, above the line where
/// only the number comes before it (algorithm2e and algorithmic print the number with the first text after the rule).
/// Witnesses 2012.03618, 2302.08993, 1211.4909. Guards listings-algorithms/*rule*.
fn give_rules_their_rows(document: &mut Document, line: &mut Node) -> Result<()> {
  let prints = |node: &Node| match node.get_type() {
    Some(NodeType::ElementNode) => {
      document::get_node_qname(node) != pin!("ltx:tags") && !is_indentation_bar(node)
    },
    Some(NodeType::TextNode) => !node.get_content().trim().is_empty(),
    _ => false,
  };
  let own_line = line.clone();
  // (the rule may stand in the elements of running text inside the line)
  let beside = |rule: &Node, step: fn(&Node) -> Option<Node>| {
    std::iter::successors(Some(rule.clone()), |node| node.get_parent())
      .take_while(|node| *node != own_line)
      .flat_map(|node| std::iter::successors(step(&node), step))
      .find(&prints)
  };
  for mut rule in document.findnodes(&s!("descendant::ltx:rule[@{RULE_ROW}]"), Some(line)) {
    rule.remove_attribute(RULE_ROW)?;
    let before = beside(&rule, Node::get_prev_sibling);
    let after = beside(&rule, Node::get_next_sibling);
    if before.is_none() && after.is_some() {
      if let Some(mut row) = document.wrap_nodes("ltx:listingline", vec![rule])? {
        row.unlink();
        line.add_prev_sibling(&mut row)?;
      }
      continue;
    }
    if before.is_some_and(|node| document::get_node_qname(&node) != pin!("ltx:break")) {
      document.insert_element_before(&rule, "break", None)?;
    }
    if after.is_some() {
      let mut end = document.insert_element_before(&rule, "break", None)?;
      end.unlink();
      rule.add_next_sibling(&mut end)?;
    }
  }
  Ok(())
}

/// The colour a rule is painted in: the text's, unless black (Perl TeX_Box.pool.ltxml, `\vrule` and `\hrule`).
pub(crate) fn rule_color() -> Option<String> {
  lookup_font()
    .and_then(|font| font.color)
    .filter(|color| *color != common::color::BLACK)
    .map(|color| color.to_attribute())
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Box Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // These define the handler for { } (or anything of catcode BEGIN, END)
  // Perl TeX_Box.pool.ltxml L32-47 (T_BEGIN, T_END handlers).

  // These are actually TeX primitives, but we treat them as a Whatsit so they
  // remain in the constructed tree.
  DefPrimitive!("{", {
    // R2: were we mid-paragraph when this group opened? If so, the characters
    // typeset so far belong to the OUTER paragraph. Perl's text-mode `{...}`
    // flows FLAT (`digestUntil`), so a grouped `\par` repacks them; Rust
    // localizes the group (below), hiding them from the inner `\par`, and its list
    // continues their paragraph (`digest_group_body_in_paragraph`). Captured
    // BEFORE `bgroup` (the matching `}` restores mode via `egroup`).
    let mid_para = {
      lookup_mode() == pin!("horizontal")
        && with(lookup_string_sym_from_sym(pin!("BOUND_MODE")), |bound| {
          bound.ends_with("vertical")
        })
    };
    bgroup();
    let open = Tbox::new(
      pin!(""),
      None,
      None,
      Tokens!(T_BEGIN!()),
      stored_map!("isEmpty" => true),
    );
    let mode = Some(if lookup_bool_sym(pin!("IN_MATH")) {
      TexMode::Math
    } else {
      TexMode::Text
    });
    let body = if mid_para {
      digest_group_body_in_paragraph()?
    } else {
      digest_next_body(None)?
    };
    // R2: if this text-mode group actually broke a paragraph (its digested body
    // resumed vertical mode — i.e. contains a `\par` whatsit), repack the outer
    // paragraph's now-restored loose run NOW, so the box-list matches Perl's flat
    // digestion (packed paragraph List, not loose chars). Gated on `mid_para` and
    // non-math, so ordinary inline `{...}` groups and math groups are untouched;
    // fires only for the rare `\par`-inside-text-group idiom (`\tcbline@`'s
    // `{\parskip\z@\par\nointerlineskip}`). See OXIDIZED_DESIGN #100.
    if mid_para
      && !lookup_bool_sym(pin!("IN_MATH"))
      && body.iter().any(|b| {
        b.get_property("mode")
          .map(|m| m.to_string().ends_with("vertical"))
          .unwrap_or(false)
      })
    {
      repack_horizontal();
    }
    let mut boxes = vec![Digested::from(open)];
    boxes.extend(body);
    let mut font = None;
    for abox in boxes.iter().rev() {
      if let Some(boxfont) = abox.get_font()? {
        font = Some((*boxfont).clone());
        break;
      }
    }
    let mut properties = SymHashMap::default();
    // Perl `List()` (List.pm:31-55) records the current mode and gives a vertical list its
    // baseline, never a width; Perl's text-mode `{` digests flat into the paragraph
    // (TeX_Box.pool.ltxml:30-42). A text group in a paragraph is therefore a `horizontal` List,
    // which `flatten_paragraph` opens into the paragraph around it: given `width=\hsize` and no
    // mode it was measured as a paragraph of its own, one `\hsize`-wide word that broke the lines
    // around it — `\setbox0\vbox{Plain {x} y.\par}` 30.94pt high for pdflatex's 6.94pt,
    // `\parbox{3cm}{A {\bfseries B} C}` 17.92pt, and a reledmac `\pstart` with `{\em x}` split
    // into an extra numbered line (58b, reledmac root A; K18 width-leak family). Guard
    // `perfect_kernel_batch58::text_group_is_measured_in_its_line`.
    let mode_sym = lookup_mode();
    if with(mode_sym, |mode_str| mode_str.ends_with("vertical"))
      || (matches!(mode, Some(TexMode::Text)) && mode_sym == pin!("horizontal"))
    {
      properties.insert("mode", Stored::String(mode_sym));
    }
    List {
      boxes,
      mode,
      font: font.map(Rc::new),
      locator: None,
      properties,
    }
  });

  DefPrimitive!("}", {
    let f = LookupFont!();
    egroup()?;
    Tbox::new(
      pin!(""),
      f,
      None,
      Tokens!(T_END!()),
      stored_map!("isEmpty"=>true),
    )
  });

  // The boundary marks of a list `\unvbox` spliced into a vertical box's own list (`vlist_of`, `splice_mark`):
  // Rust-only, no node in TeX, reverting as nothing (OXIDIZED_DESIGN_DIVERGENCES #637).
  DefConstructor!("\\lx@splice@begin",
    sub[document, _args, props] {
      if let Some(&Stored::Int(serial)) = props.get("lx@splice") {
        absorb_splice_begin(document, serial)?;
      }
    },
    reversion => ""
  );
  DefConstructor!("\\lx@splice@end",
    sub[document, _args, props] {
      if let Some(&Stored::Int(serial)) = props.get("lx@splice") {
        absorb_splice_end(document, serial)?;
      }
    },
    reversion => ""
  );

  // Perl TeX_Box.pool.ltxml L50-55: \lx@hidden@bgroup / \lx@hidden@egroup
  // — scoping without visible { } in reversion.
  DefConstructor!("\\lx@hidden@bgroup", "#body",
    before_digest => { bgroup(); },
    capture_body => true,
    reversion => sub[whatsit, _args] {
      match whatsit.get_body()? { Some(body) => {
        body.revert()
      } _ => { Ok(Tokens!()) }}
    }
  );
  DefConstructor!("\\lx@hidden@egroup", "",
    after_digest => sub[_whatsit] { egroup()?; },
    reversion => ""
  );

  // The braces of an alignment template's math cell, `$\displaystyle{##}$` (latex.ltx:15760-15763 `{eqnarray}`,
  // amsmath.sty:1483/1576/2350/2424): the u-part's `{` and the v-part's `}` enclose the cell's text, and TeX resets
  // the alignment state after the u-part (tex.web §324, §789), so a cell's own `}` closes the template's `{` and the
  // v-part's `}` closes a cell's `{` (`G_t(h)=}\det(h)-e^{\frac{a}{2}g_t.`, 2207.06932, 1912.10594). The pair opens
  // no group of its own: the u-part marks the cell's frame (stomach.rs `TEMPLATE_BRACE_OPEN`), and the cell's `}`
  // that would close that frame closes the mark instead (stomach.rs `egroup`), so a well-formed cell digests, nests
  // and reverts exactly as without the braces, and a cell that leaves a group or a mode open meets the cell's end as
  // before; a net stray `}` leaves the alignment count at −1, so the column end reaches the stomach and gets its `{`
  // (stomach.rs `align_error`, tex.web §1127), which this v-part closes. Rust-only: Perl's templates have no braces
  // (KNOWN_PERL_ERRORS #908, #923). Guard
  // `perfect_kernel_batch69c::eqnarray_cell_braces_balance_across_the_template`.
  DefPrimitive!("\\lx@template@bgroup", {
    assign_value(TEMPLATE_BRACE_OPEN, true, None);
    assign_value(TEMPLATE_HAS_BRACES, true, None);
    assign_value(TEMPLATE_BRACE_AT, with_box_list(<[_]>::len), None);
  });
  DefPrimitive!("\\lx@template@egroup", {
    if is_value_bound(TEMPLATE_BRACE_OPEN, Some(0)) {
      if lookup_bool(TEMPLATE_BRACE_OPEN) {
        // A well-formed cell: the pair closes.
        assign_value(TEMPLATE_BRACE_OPEN, false, None);
      } else {
        // The cell's `}` closed the template's `{` and opened nothing after, the cell still ending here — an `\egroup`
        // (`a\egroup &=& b`; a `}` token would leave the alignment count at −1, so its `&` would be no cell end): this
        // `}` meets the cell's formula (tex.web §1069 `extra_right_brace`), deleted. Guard
        // `perfect_kernel_batch69c::egroup_closing_a_template_brace_errs_once`.
        Error!(
          "unexpected",
          "}",
          "Extra }, or forgotten $",
          "The alignment template's } has no group left to close in the cell; deleted."
        );
      }
    } else if !lookup_bool(TEMPLATE_BRACE_OPEN)
      && (off_save_closer().is_some_and(|closer| closer == T_END!()) || frames_are_a_box(0))
    {
      // The cell's `}` closed the template's `{`, and a `{` or a box of the cell is open (`1 } \hbox{x`, tex.web §1068,
      // §1085; 2003.05018): this `}` closes it. It is put back, as the reader of a box or an argument takes its `}` from the
      // input; put back and read again, it leaves the alignment count as it is.
      unread_one(T_END!());
    }
    // That `{` may be the one `align_error` inserted before the column end (`a} &=& b`, KNOWN_PERL_ERRORS #923).
    // Otherwise a group or a mode the cell left open (math9805003's `{Sb}`, a stray `$`'s in-math text): left to the
    // cell's end, as without the braces.
  });

  // These are for those screwy cases where you need to create a group like box,
  // more than just bgroup, egroup,
  // BUT you DON'T want extra {, } showing up in any untex-ing.
  DefConstructor!("\\@hidden@bgroup", "#body",
    before_digest => { bgroup(); },
    capture_body => true,
    reversion=> sub[whatsit,_args] {
      match whatsit.get_body()? { Some(body) => {
        body.revert()
      } _ => { Ok(Tokens!()) }}
    }
  );
  DefConstructor!("\\@hidden@egroup", "",
    after_digest => { egroup()?; },
    reversion => ""
  );

  // (protected: first in a cell, the look-ahead for the cell's end took one branch without its `\fi`, 1209.6381)
  DefMacro!(
    "\\lx@nounicode {}",
    r"\ifmmode\lx@math@nounicode#1\else\lx@text@nounicode#1\fi",
    protected => true
  );

  // Perl TeX_Box.pool.ltxml L61-90 (#2829): `\lx@framed` takes keyvals to
  // specify framing parameters; framedProperties massages them into
  // consistent attributes + padding properties for size calculations.
  DefKeyVal!("framed", "margin", "Dimension");
  DefKeyVal!("framed", "rule", "Dimension");
  DefConstructor!(
    "\\lx@framed OptionalKeyValsWhole:framed {}",
    "<ltx:text framed='#framed' framecolor='#framecolor' cssstyle='#cssstyle' \
  _noautoclose='1'>#2</ltx:text>",
    enter_horizontal => true,
    sizer => "#2",
    properties => sub[args] {
      let mut opts = FramedOptions::default();
      // The OptionalKeyVals arg arrives already digested in a properties
      // closure — read its data directly (be_digested would panic here).
      if let Some(kv) = args[0].as_ref()
        && let DigestedData::KeyVals(dkv) = kv.data()
      {
        // Perl passes the whole getHash through; framedProperties reads
        // margin/rule (declared Dimension keyvals) plus any of its other
        // recognized options.
        let hash = dkv.get_hash_digested();
        opts.margin = hash.get("margin").cloned();
        opts.rule = hash.get("rule").cloned();
        opts.frame = hash.get("frame").cloned();
        opts.color = hash.get("color").cloned();
        opts.backgroundcolor = hash.get("backgroundcolor").cloned();
      }
      Ok(framed_properties(opts))
    }
  );
  // Perl: enterHorizontal => 1
  DefConstructor!(
    "\\lx@hflipped{}",
    "<ltx:text class='ltx_hflipped' _noautoclose='1'>#1</ltx:text>",
    enter_horizontal => true
  );

  // Perl TeX_Box.pool.ltxml L69-74: \lx@overlay — overlay one glyph
  // on another (used by \accent fallback). Moved here from the
  // bottom of the LoadDefinitions block to mirror Perl's order.
  DefConstructor!("\\lx@overlay{}{}",
    "<ltx:text class='ltx_overlay' _noautoclose='1'>\
       <ltx:text class='ltx_overlay_base' _noautoclose='1'>#1</ltx:text>\
       <ltx:text class='ltx_overlay_over' _noautoclose='1'>#2</ltx:text>\
     </ltx:text>",
    enter_horizontal => true
  );

  // WARNING: These two definitions MUST be active. When they were commented out,
  // \lx@nounicode expanded to \lx@text@nounicode which was undefined, causing
  // an unbounded memory leak / infinite loop that OOM-killed tests.
  //
  // Perl: DefPrimitive('\lx@math@nounicode DefToken', sub {
  //   reportNoUnicode($cs);
  //   Box(ToString($cs), undef, undef, $cs, class => 'ltx_nounicode'); });
  DefPrimitive!("\\lx@math@nounicode DefToken", sub[(cs)] {
    // `cs.get_sym()` returns the already-interned SymStr for the token
    // text — avoids the `cs.to_string() + arena::pin` round-trip which
    // allocated a String just to re-intern the same bytes.
    let tbox = Tbox::new(
      cs.get_sym(),
      None,
      None,
      Tokens!(cs),
      stored_map!("class" => "ltx_nounicode"),
    );
    Ok(vec![Digested::from(tbox)])
  });
  // Perl: DefConstructor('\lx@text@nounicode DefToken',
  //   "<ltx:text _no_autoclose='true' class='ltx_nounicode'>#1</ltx:text>", ...);
  // It stands for a glyph, which starts the paragraph (OXIDIZED_DESIGN_DIVERGENCES #1079).
  DefConstructor!(
    "\\lx@text@nounicode DefToken",
    "<ltx:text class='ltx_nounicode'>#1</ltx:text>",
    enter_horizontal => true
  );

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Box creation commands
  // ----------------------------------------------------------------------
  // \hbox           c  constructs a box holding horizontal material.
  // \vbox           c  constructs a box holding vertical material.
  // \vtop           c  is an alternate way to construct a box holding vertical material.
  //
  // \everyhbox      pt holds tokens inserted at the start of every hbox.
  // \everyvbox      pt holds tokens inserted at the start of every vbox.
  // ======================================================================

  DefParameterType!(BoxSpecification, sub[_inner, _extra] {
    crate::tex_tables::give_the_box_a_row_ends_brace()?;
    if let Some(key) = read_keyword(&["to", "spread"])? {
      Ok(Tokens!(T_OTHER!(key)))
    } else {
      Ok(Tokens!())
    }
  },
  // The predigest closure reads the dimension from the gullet and stores it as KeyVals.
  // This allows afterDigest to use GetKeyVal!(spec, "to") / GetKeyVal!(spec, "spread").
  // Perl: DefParameterType('BoxSpecification', sub { ... $keyvals->setValue($key, $dim); },
  //   reversion => sub { Tokens(Tokenize($key), Revert($dim)) },
  //   optional => 1, undigested => 1);
  predigest => sub[key] {
    if !key.is_empty() {
      let mut keyvals = KeyVals::new(
        KeyvalsConfig{skip_missing: keyvals::SkipMissing::All, ..KeyvalsConfig::default()});
      let dim = read_dimension()?;
      keyvals.set_value(&key.owned_tokens().unwrap().to_string(), dim.into(), false)?;
      keyvals.into()
    } else {
      Ok(None)
    }
  },
  // Perl: reversion => sub { Tokens(Tokenize('to'), Revert($to)) }
  // Produces "to128.0374pt" as letter tokens + dimension reversion tokens,
  // matching Perl's Tokens(Tokenize('to'), Revert($to)) format exactly.
  digested_reversion => sub[spec] {
    if let DigestedData::KeyVals(keyval) = spec.data() {
      if let Some(ArgWrap::Dimension(dim)) = keyval.get_value("to") {
        let mut tks = ExplodeText!("to");
        tks.extend(dim.revert()?.unlist());
        Ok(Tokens::new(tks))
      } else if let Some(ArgWrap::Dimension(dim)) = keyval.get_value("spread") {
        let mut tks = ExplodeText!("spread");
        tks.extend(dim.revert()?.unlist());
        Ok(Tokens::new(tks))
      } else {
        Ok(Tokens!())
      }
    } else {
      Ok(Tokens!())
    }
  },
  optional => true);

  DefRegister!("\\everyhbox", Tokens!());
  DefRegister!("\\everyvbox", Tokens!());

  // Perl TeX_Box.pool.ltxml L156-167: HBoxContents/VBoxContents both call
  // readBoxContents($gullet, $everybox, $mode) with the mode argument
  // hardcoded to 'restricted_horizontal' / 'internal_vertical'
  // respectively — independent of the current mode at invocation time.
  DefParameterType!(HBoxContents, sub[_inner, _extra] {
    read_box_contents(lookup_tokens("\\everyhbox")) },
  predigest => sub[arg] {
    with_own_adjust_queue(|| predigest_box_contents_in_mode(arg, "restricted_horizontal")) },
  // Same brace re-wrap as VBoxContents below: the one-frame loop returns a
  // bare `List::new(boxes)` (batch 54n), so `\\hbox{a}` reverts as `\\hbox{a}`.
  reversion => sub[arg, _inner, _extra] {
    let mut t: Vec<Token> = vec![T_BEGIN!()];
    t.extend(arg);
    t.push(T_END!());
    Ok(Tokens::new(t))
  });
  // Perl `{}` box argument (latex_constructs.pool.ltxml:4649 `\\mbox {}`,
  // :4658 `\\@makebox[..]{}`, :4689 `\\@framebox[..]{}`, :4800 `\\raisebox
  // {..}[..][..]{}`): one macro argument — braced, or a single token — digested
  // by the same live one-frame loop as `HBoxContents` (divergence #188). See
  // `read_box_arg_contents`.
  // `HBoxArgContents:\lx@box@text@end`: latex.ltx sets the argument as `\color@begingroup#2\color@endgroup` (16085-16087
  // `\@begin@tempboxa`), so its last macro reads a token there, not the box's `}` (tex.web §395), and an unbraced
  // `\input` name ends there (§526; 1110.5495); the extra stands in: unexpandable, as `\color@endgroup` is, and empty.
  DefPrimitive!("\\lx@box@text@end", { Ok(Vec::new()) });
  DefParameterType!(HBoxArgContents, sub[_inner, extra] {
    read_box_arg_contents(lookup_tokens("\\everyhbox"), extra.first()) },
  predigest => sub[arg] {
    with_own_adjust_queue(|| match arg {
      // The unbraced single token: Perl `readArg`'s `Tokens($token)`,
      // digested from its own mouth (the loop ends at its EOF).
      ArgWrap::Tokens(body) if !body.is_empty() => reading_from_mouth(Mouth::default(), move || {
        unread(body);
        predigest_box_contents_in_mode(ArgWrap::None, "restricted_horizontal")
      }),
      _ => predigest_box_contents_in_mode(arg, "restricted_horizontal"),
    }) },
  reversion => sub[arg, _inner, _extra] {
    let mut t: Vec<Token> = vec![T_BEGIN!()];
    t.extend(arg);
    t.push(T_END!());
    Ok(Tokens::new(t))
  });
  DefParameterType!(VBoxContents, sub[_inner, _extra] {
    read_box_contents(lookup_tokens("\\everyvbox")) },
  predigest => sub[arg] {
    predigest_box_contents_in_mode(arg, "internal_vertical") },
  // The faithful vertical-box loop (`predigest_box_contents_in_mode`) rebuilds the
  // body as a fresh `List::new(boxes)`, whose `revert()` concatenates the boxes
  // WITHOUT the delimiting group braces (the old `invoke_token(T_BEGIN)` group
  // box carried them). Re-add the `{}` here so `\vbox{a}` reverts to `\vbox{a}`
  // (not `\vbox a`) — matching Perl. Mirrors the standard `{}`-arg `Plain`/
  // `DefPlain` reversion (base_parameter_types.rs).
  reversion => sub[arg, _inner, _extra] {
    let mut t: Vec<Token> = vec![T_BEGIN!()];
    t.extend(arg);
    t.push(T_END!());
    Ok(Tokens::new(t))
  });
  // Perl TeX_Box.pool.ltxml:200-209: like `VBoxContents`, but horizontal mode starts at once
  // (`\lx@enterhorizontal` in front of the material), so the result is one paragraph of the current width, set in an
  // internal vertical list: a caption (`\@@caption PBoxContents`, latex_constructs.pool.ltxml:3368), whose `$$` is
  // display math as in the `\vbox` LaTeX sets a caption in (amsart.cls:1386-1392 `\vbox{\noindent…}`), where a
  // restricted horizontal argument would make it an empty formula (tex.web §1138; 1005.1555, 1907.01498, 2310.11556,
  // 1404.2359). The material is the braced argument, digested from a mouth of its own, as `HBoxArgContents` digests
  // an unbraced one: a caption is a macro's argument, tokenized before `\lx@@caption` reads it, and a formula it
  // leaves open (an author's `$` inside a math `\qty` unit, 2512.12866) ends with it, where Perl's live reader
  // (`readBoxContents`) took the caption's `}` as the formula's and read on through the document. The box's mode is
  // the inline form, which ends no paragraph around it with a `\par` (Perl's `internal_vertical` does): a caption the
  // engine had set as text never did, and a `\par` an enclosing list redefined — an aas `\references` entry — must
  // not run for it (OXIDIZED_DESIGN_DIVERGENCES #769).
  DefParameterType!(PBoxContents, sub[_inner, _extra] {
    let mut body = box_prefix_tokens(Some(Tokens!(T_CS!("\\lx@enterhorizontal")))).unlist();
    body.extend(read_required_arg(ExpansionLevel::Off, "PBoxContents")?.unlist());
    Ok(Tokens::new(body))
  },
  predigest => sub[arg] {
    match arg {
      ArgWrap::Tokens(body) => reading_from_mouth(Mouth::default(), move || {
        unread(body);
        predigest_box_contents_in_mode(ArgWrap::None, "inline_internal_vertical")
      }),
      _ => predigest_box_contents_in_mode(arg, "inline_internal_vertical"),
    } },
  reversion => sub[arg, _inner, _extra] {
    let mut t: Vec<Token> = vec![T_BEGIN!()];
    t.extend(arg);
    t.push(T_END!());
    Ok(Tokens::new(t))
  });
  // Perl TeX_Box.pool.ltxml:211-213 `$_[0]->enterHorizontal`, which fires no `\everypar`.
  DefPrimitive!("\\lx@enterhorizontal", {
    enter_horizontal_without_everypar();
  });

  // This re-binds a number of important control sequences to their default text binding.
  // This is useful within common boxing or footnote macros that can appear within
  // alignments or special environments that have redefined many of these.
  AssignValue!("TEXT_MODE_BINDINGS"  => Stored::VecDequeStored(VecDeque::new()));
  AssignValue!("HTEXT_MODE_BINDINGS" => Stored::VecDequeStored(VecDeque::new()));
  AssignValue!("VTEXT_MODE_BINDINGS" => Stored::VecDequeStored(VecDeque::new()));
  push_value(
    "HTEXT_MODE_BINDINGS",
    Tokens!(T_MATH!(), T_CS!("\\lx@dollar@in@textmode")),
  )?;
  push_value(
    "VTEXT_MODE_BINDINGS",
    Tokens!(T_MATH!(), T_CS!("\\lx@dollar@in@normalmode")),
  )?;

  // Perl: collapseSVGGroup (TeX_Box.pool.ltxml L199-271)
  // Collapse/remove/unwrap unneeded svg:g's to reduce tree depth.
  Tag!("svg:g", after_close => sub[document, node] {
    collapse_svg_group(document, node)?;
  });
  Tag!("ltx:listingline", after_close => sub[document, line] {
    give_rules_their_rows(document, line)?;
    line_indentation::state_line_indentation(document, line)?;
  });
  // A picture TeX copied (`\usebox`, expl3's `\box_use:N`) repeats its svg ids: an outermost svg
  // root makes the ids under it unique, with their references (`Document::record_svg_ids`;
  // suanpan-l3, thuaslogos; KNOWN_PERL_ERRORS #391). A nested root is its outer root's.
  Tag!("svg:svg", after_close => sub[document, node] {
    let mut outermost = true;
    let mut ancestor = node.get_parent();
    while let Some(parent) = ancestor {
      if document::with_node_qname(&parent, |qname| qname.starts_with("svg:")) {
        outermost = false;
        break;
      }
      ancestor = parent.get_parent();
    }
    if outermost {
      document.record_svg_ids(node)?;
    }
  });

  DefConstructor!("\\hbox BoxSpecification HBoxContents", sub[document, args, props] {
    // "<ltx:text width='#width' _noautoclose='1'>#2</ltx:text>",
    unpack_opt_ref!(args => _spec_opt, contents_opt);
    // HBoxContents can legitimately be None: the predigest returns None when
    // the box body digested to zero boxes (a malformed \hbox after mode
    // damage — witness math-ph/0405041, LamsTeX `\list\item` +
    // `$$…\tag\label{…}$$`). Perl's template `#2` of undef renders nothing
    // and the conversion completes with errors; mirror that, don't panic.
    let contents_opt = contents_opt.as_ref();
    if contents_opt.is_none() {
      Info!("empty", "hbox",
        "\\hbox contents digested to nothing; emitting an empty box");
    }
    let current_opt = document.get_element();

    // Perl: $tag eq 'ltx:_CaptureBlock_' — detect if going into insertBlock
    let is_svg = if let Some(ref current) = current_opt {
      document::with_node_qname(current, |qname| qname.starts_with("svg:"))
    } else { false };
    let vmode = if let Some(ref current) = current_opt {
      document::with_node_qname(current, |qname| qname == "ltx:_CaptureBlock_")
    } else { false };
    // Perl: $inline = $document->canContain($current, '#PCDATA')
    let inline = if let Some(ref current) = current_opt {
      document::can_contain(current, "#PCDATA")
    } else { false };
    // Perl: $newtag = ($issvg ? 'svg:g' : ($vmode ? ($inline ? 'ltx:inline-block' : 'ltx:p')
    //                                              : 'ltx:text'))
    let newtag = if is_svg { "svg:g" }
      else if vmode { if inline { "ltx:inline-block" } else { "ltx:p" } }
      else { "ltx:text" };
    // `\hbox to \hsize` is relativized to width:100% (fill the line/column) rather than
    // a frozen pt value — see the after_digest `fill_line` note. OXIDIZED_DESIGN #152.
    let is_fill_line = props.get("fill_line").is_some();
    let width : String = if is_fill_line {
      "100%".to_string()
    } else if let Some(Stored::Dimension(w)) = props.get("width") {
      w.to_attribute()
    } else {
      String::new()
    };
    let mut attrs = string_map!("_noautoclose" => "true", "width" => width);
    // A full-line leader-fill box (`\hbox to \hsize{\dashfill\hfil}`) must occupy its
    // OWN line. Two such separators flank a centered label on ONE `nowrap` listingline;
    // as `width:100%` inline-blocks laid out side by side they sum to >200% and overflow
    // the listing (arXiv 1510.02728 "Modified ellipsoid method" separators). Mark the box
    // so CSS sets `display:block`, stacking them like the pdflatex golden. Rides on the
    // `fill_line` gate, so only the `\hbox to <line-register>{leader}` idiom is marked;
    // fancyvrb text boxes (345pt parity) and `\hbox to 100pt` are untouched.
    // OXIDIZED_DESIGN #152.
    if is_fill_line {
      attrs.insert("class".to_string(), "ltx_leaderfill".to_string());
    }
    // (a TeX box: `mode => "restricted_horizontal"` marks this element for a frontmatter field's print, core
    // `document::FIELD_BOX_PROPERTY`, OXIDIZED_DESIGN #715)
    // (a line of its own in a float: `PANEL_OWN_HBOX`; an empty one, `\null\hfill A B`, is no line to see)
    let own_line = prop_bool!(props, crate::latex_constructs::PANEL_OWN_HBOX)
      && contents_opt.is_some_and(|contents| !contents.unlist().is_empty())
      && crate::latex_constructs::end_hbox_line(document)?;
    if own_line {
      attrs.insert(crate::latex_constructs::OWN_LINE.to_string(), "1".to_string());
    }
    let node = document.open_element(newtag, Some(attrs), None)?;
    if let Some(contents) = contents_opt {
      document.absorb(contents, None)?;
    }
    // Perl L318-321: cleanup auto-opened svg:g/svg:svg (only when NOT in SVG),
    // then always close the specific node we opened.
    if !is_svg {
      // `get_element()` returns None at the document root (e.g. a malformed
      // `\hbox` whose body over-closed up to the root). Perl's `getElement`
      // there yields the document node whose `hasAttribute('_beginscope')` is
      // false → its loop falls through to a no-op `maybeCloseElement` and stops.
      // Rust must NOT `.unwrap()` the None (FATAL_101 panic, witness 2312.10730):
      // treat "no current element" as "stop" — behaviour-equivalent to Perl.
      while document.get_element().is_some_and(|e| !e.has_attribute("_beginscope")) &&
        document.maybe_close_element("svg:g")?.is_some() {}
      document.maybe_close_element("svg:svg")?;
    }
    document.maybe_close_node(&node)?;
    if own_line {
      crate::latex_constructs::end_hbox_line(document)?;
    }
  },
  mode => "restricted_horizontal",
  bounded => true,
  sizer => "#2",
  properties => { Ok(crate::latex_constructs::hbox_line_property()) },
  // Perl TeX_Box.pool.ltxml L300-334: `\hbox` has NO beforeDigest. The
  // outer T_MATH binding (e.g. revtex3's `\lx@dollar@in@oldrevtex` set
  // by the {equation} env) MUST persist into the hbox body so that the
  // closing `$` inside `\hbox\bgroup ... $\egroup` can toggle back via
  // the state-aware switch. Earlier Rust called `reenter_text_mode(false)`
  // here, which rebound T_MATH to `\lx@dollar@in@textmode`, breaking the
  // revtex3 `$ in equation` toggle (8+ sandbox papers, ~300 errors).
  after_digest => sub[whatsit] {
    // A `\hbox to <line-width>` whose body is a horizontal LEADER FILL
    // (`\dashfill`/`\hrulefill`/`\dotfill` = `\leaders…\hfill`, marked `hfill_leader`)
    // is a fill-to-width separator: it should render at width:100% of its HTML
    // container, not a frozen pt value. This distinguishes such a separator from a
    // fixed-width box whose body is text (fancyvrb boxes each verbatim line in
    // `\hbox to \linewidth{…text…}`, whose 345pt is deliberate Perl parity —
    // wisdom_fancyvrb_linewidth_box_parity — and must stay pt).
    let has_fill_leader = whatsit.get_arg(2).is_some_and(|content| {
      content.any(|d| matches!(d.data(), DigestedData::Whatsit(w)
        if w.borrow().get_property("hfill_leader").is_some()))
    });
    let mut fill_line = false;
    let width : Option<RegisterValue> = {
      let spec = whatsit.get_arg(1);
      if let Some(ArgWrap::Dimension(w)) = GetKeyVal!(spec, "to") {
        // `\hbox to \hsize{…}` (and \linewidth/\columnwidth/\textwidth — all equal at
        // \begin{document}) sizes the box to the current line/column width. Freezing
        // that as an absolute pt attribute (article's 345pt \textwidth default, since
        // two-column class widths aren't modeled) makes a leader-fill separator render
        // too wide in fluid HTML — the dashed line overflows its algorithm. When the
        // body is a leader fill, emit a RELATIVE width:100% so it fills the HTML
        // container, matching the pdflatex golden (box confined to the column). Compare
        // the RESOLVED value to the CURRENT register, so a `\hbox to \hsize` inside a
        // narrowed parbox relativizes to that parbox too. Perl LaTeXML emits the same
        // frozen pt and renders equally too-wide — surpass, OXIDIZED_DESIGN #152.
        // Witness 1510.02728 (`\hbox to \hsize{\dashfill\hfil}`). A fixed `\hbox to
        // 100pt` (≠ any full-line register) and non-leader bodies are unaffected.
        let wd: Dimension = *w;
        fill_line = has_fill_leader && ["\\hsize", "\\linewidth", "\\columnwidth", "\\textwidth"]
          .iter()
          .any(|reg| lookup_dimension(reg) == Some(wd));
        Some(wd.into())
      } else if let Some(ArgWrap::Dimension(s_num_ref)) = GetKeyVal!(spec, "spread") {
        // The contents arg (and its width) can be absent for a degenerate
        // \hbox (see the None-contents note in the constructor above) —
        // skip the spread adjustment rather than panic.
        let s_num = *s_num_ref;
        if let Some(tbox) = whatsit.get_arg_mut(2)
          && let Some(current_w) = tbox.get_width(None)? {
            Some(current_w.add(s_num))
          } else {
            None
          }
      } else {
        None
      }
    };
    if let Some(w) = width {
      whatsit.set_width(w);
    }
    if fill_line {
      whatsit.set_property("fill_line", Stored::from("true"));
    }
    // Perl: $whatsit->setProperty(content_box => $box)
    whatsit.set_property("content_box", whatsit.get_arg(2).cloned());
  });

  // Perl: Tag('svg:foreignObject', autoOpen => 1, autoClose => 1, afterClose => ...)
  // This enables automatic insertion of <svg:foreignObject> when non-SVG content
  // (like <ltx:text>, <ltx:Math>) appears inside <svg:g>.
  // The afterClose handler (Perl L337-388) cleans up empty foreignObjects,
  // converts text-only content to svg:text, and sets size attributes.
  Tag!("svg:foreignObject", auto_open => true, auto_close => true,
    after_close => sub[document, node, whatsit] {
      use latexml_core::common::xml::element_nodes;
      // Perl L341: my @fo = $node->childNodes
      let has_any_child = node.get_first_child().is_some();
      // Perl L342-344: Empty foreignObject → remove
      if !has_any_child {
        let n = node.clone();
        document.remove_node(n);
        return Ok(());
      }
      let children = element_nodes(node);
      // Perl L349-362: Single <p/> cleanup
      if children.len() == 1 {
        let child_qname = document::get_node_qname(&children[0]);
        if with(child_qname, |s| s == "ltx:p") {
          let p_children = element_nodes(&children[0]);
          if p_children.is_empty() {
            let n = node.clone();
            document.remove_node(n);
            return Ok(());
          }
          if p_children.len() == 1 {
            let inner_qname = document::get_node_qname(&p_children[0]);
            if with(inner_qname, |s| s == "ltx:picture" || s == "ltx:text") {
              let pic_children = element_nodes(&p_children[0]);
              if pic_children.len() == 1 {
                let svg_qname = document::get_node_qname(&pic_children[0]);
                if with(svg_qname, |s| s == "svg:svg") {
                  let replacement = pic_children[0].clone();
                  document.replace_tree(replacement, node.clone())?;
                  return Ok(());
                }
              }
            }
          }
        }
      }
      // Perl L363-388: Set size and transform on remaining foreignObjects
      let mut has_dims = false;
      if let Some(wh) = whatsit {
        // Perl L368: my ($w, $h, $d) = $whatsit->getSize;
        // For accumulated Lists (from appendNodeBox), read cached dimensions
        // or sum up child box dimensions. Avoids mutable borrows that conflict
        // with the absorption pipeline's active RefCell borrows.
        let dims = fobj_get_size(wh);
        let (mut w, h, d) = dims;
        // If the foreignObject wraps a block with explicit width (minipage/parbox),
        // use that width instead of the accumulated box widths.
        // Perl: the node_box IS the minipage whatsit with getSize returning the
        // specified width. Our appendNodeBox creates Lists that sum widths incorrectly.
        // `insert_block` writes that width as the Dimension; it is rewritten below in ems of this foreignObject's
        // anchor, the one basis the browser reads it by (DIVERGENCES #46). Converting it in `insert_block` by the
        // body's font instead disagreed with the anchor wherever the two fonts differ — an italic or typewriter last
        // box (2605.01325, 2605.07905), a `\ttfamily` or `\scriptsize` node — and the box overran or fell short of
        // its frame (guard `picture_sizing::svg_block_width_is_in_font_size_ems`).
        let mut sized_block = None;
        if w.value_of() != 0 {
          for child_el in &children {
            let child_qname = document::get_node_qname(child_el);
            let is_block = with(child_qname, |s|
              s == "ltx:inline-block" || s == "ltx:_CaptureBlock_");
            if is_block
              && let Some(width_attr) = child_el.get_attribute("width")
              && let Some(val) = width_attr.trim().strip_suffix("pt").and_then(|v| v.parse::<f64>().ok())
            {
              w = Dimension::new((val * 65536.0) as i64);
              sized_block = Some(child_el.clone());
              break;
            }
          }
        }
        // Perl TeX_Box.pool.ltxml:409-424 sizes the foreignObject whenever the
        // whatsit exists — a ZERO-size box gets `width="0" height="0"` too
        // (quantikz's empty cells, tikz-cd's empty matrix nodes); the schema
        // requires both attributes (svg-extensibility.rnc:38-45), and a
        // zero-size guard here left 3,010 foreignObjects sizeless in 32 sweep-78
        // manuals. Guard: `cluster_schema::empty_node_foreign_object_is_sized`.
        {
          has_dims = true;
          let w_px = w.px_value(Some(2));
          let h_px = h.px_value(Some(2));
          // Perl L369: my $H = $h->add($d); — add in sp first, then convert to px
          let total_h_dim = Dimension::new(h.value_of() + d.value_of());
          let total_h = total_h_dim.px_value(Some(2));
          // Perl L378-382: width and height (total height = h + d)
          if !node.has_attribute("width") {
            document.set_attribute(node, "width", &s!("{}", w_px))?;
          }
          if !node.has_attribute("height") {
            document.set_attribute(node, "height", &s!("{}", total_h))?;
          }
          // Perl L381: transform flips y-axis, offset by height above baseline
          document.set_attribute(node, "transform",
            &s!("matrix(1 0 0 -1 0 {})", h_px))?;
          document.set_attribute(node, "overflow", "visible")?;
          // Perl TeX_Box.pool.ltxml:409-431: CSS custom properties in em units, divided by the whatsit's quad and
          // anchored at its size (DIVERGENCES #46). Here the em is the size of the foreignObject's node font — the
          // font around the picture — and the anchor below declares it: `finalize` sets the content's `fontsize`
          // relative to it (`_font_anchor`), so the content renders at TeX's sizes. The node whatsit's font is a
          // picture's `\nullfont` at the size in force, or the node's own `font=`: anchored at its quad, a
          // `font=\scriptsize` node's `fontsize="70%"` text came out 0.7 × 7.97pt = 5.58pt (TeX 7pt), a
          // `{\scriptsize …}` node's 7.97pt (repro graphics-tikz/foreignobject_anchor_font_size).
          // (the size of its text, not always the place's own font: `drawing_text`)
          let em_width = drawing_text::label_size(document, node) * 65536.0;
          document.set_attribute(node, "_font_anchor", &(em_width / 65536.0).to_string())?;
          let w_em = w.value_f64() / em_width;
          let h_em = h.value_f64() / em_width;
          let d_em = d.value_f64() / em_width;
          // Perl: roundto(val, undef) uses epsilon-adjusted rounding, strips trailing zeros
          let fmt_em = |v: f64| {
            let r = round_to(v, None);
            if r == r.floor() { format!("{}", r as i64) }
            else { format!("{:.2}", r).trim_end_matches('0').to_string() }
          };
          // Perl TeX_Box.pool L427-430 also appends `font-size:<size>pt` —
          // WITHOUT it the em-valued --ltx-fo-* vars resolve against the
          // browser's inherited font-size (16px) instead of the TeX em
          // (10pt ~= 13.3px), inflating the container ~20% past the drawn
          // frame: tcolorbox content ran through the right border
          // (2605.02240; 509px content in a 440px box).
          // The anchor MUST be the SAME em basis the divisions above used:
          // dividing by one basis and anchoring at another (cmtt10's quad
          // 10.5pt against its 10pt size) shrank every typewriter-content box
          // by quad/size ~ 5% (2605.00468: fo 348.8pt vs its own 366.2pt
          // lines, uniform 17.4pt deficit poking text past the frame).
          let font_size = em_width / 65536.0;
          document.set_attribute(node, "style",
            &s!("--ltx-fo-width:{}em;--ltx-fo-height:{}em;--ltx-fo-depth:{}em;font-size:{}pt;",
              fmt_em(w_em), fmt_em(h_em), fmt_em(d_em), fmt_em(font_size)))?;
          drawing_text::state_leading(document, node, font_size)?;
          if let Some(mut block) = sized_block {
            document.set_attribute(&mut block, "width", &s!("{}em", fmt_em(w_em)))?;
          }
        }
      }
      if !has_dims && !node.has_attribute("overflow") {
        document.set_attribute(node, "overflow", "visible")?;
      }
    }
  );

  DefConstructor!("\\vbox BoxSpecification VBoxContents", sub[document, args, _props] {
      // None contents is unreachable today (the vertical-mode predigest always
      // builds a List), but guard like \hbox rather than panic if that changes.
      if let Some(contents) = args[1].as_ref() {
        // Perl: is_vbox property detects nested \vbox|\vtop — only inner one affects vattach
        if contents.get_property_bool("is_vbox") {
          document.absorb(contents, None)?;
        } else {
          let mut attr = string_map!("vattach" => "bottom");
          note_paragraph_width(document, contents, &mut attr)?;
          insert_block(document, contents, attr)?;
        }
      }
    },
    sizer       => "#2",
    properties  => { stored_map!("vattach" => "bottom") },
    // Perl #2798: \vbox is an inline block — internal_vertical but no leaveHorizontal.
    mode        => "inline_internal_vertical",
    after_digest => sub[whatsit] {
      // Perl: hackVBoxAttachment($box, 'bottom')
      hack_vbox_attachment(whatsit, "bottom");
      set_specified_height(whatsit, false);
      whatsit.set_property("content_box", whatsit.get_arg(2).cloned());
      whatsit.set_property("is_vbox", true);
    }
  );

  DefConstructor!("\\vtop BoxSpecification VBoxContents", sub[document, args, _props] {
      // None contents is unreachable today — see the \vbox note above.
      if let Some(contents) = args[1].as_ref() {
        // Perl: is_vbox property detects nested \vbox|\vtop — only inner one affects vattach
        if contents.get_property_bool("is_vbox") {
          document.absorb(contents, None)?;
        } else {
          let mut attr = string_map!("vattach" => "top");
          note_paragraph_width(document, contents, &mut attr)?;
          insert_block(document, contents, attr)?;
        }
      }
    },
    sizer       => "#2",
    properties  => { stored_map!("vattach" => "top") },
    // Perl #2798: \vtop is an inline block — internal_vertical but no leaveHorizontal.
    mode        => "inline_internal_vertical",
    after_digest => sub[whatsit] {
      // Perl: hackVBoxAttachment($box, 'top')
      hack_vbox_attachment(whatsit, "top");
      set_specified_height(whatsit, true);
      whatsit.set_property("content_box", whatsit.get_arg(2).cloned());
      whatsit.set_property("is_vbox", true);
    }
  );

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Commands to store and use boxes
  // ----------------------------------------------------------------------
  // \setbox         c  assigns an hbox, vbox, or vtop to a box register.
  // \dp             iq is the depth of a box.
  // \ht             iq is the height of a box.
  // \wd             iq is the width of a box.
  // \box            c  puts the box's contents in the current list and empties the box.
  // \copy           c  puts the box's contents in the current list but does not empty the box     .
  // \unhbox         c  puts unwrapped hbox contents in the current list and empties the box.
  // \unhcopy        c  puts unwrapped hbox contents in the current list but does not empty the box.
  // \unvbox         c  puts unwrapped vbox contents in the current list and empties the box.
  // \unvcopy        c  puts unwrapped vbox contents in the current list but does not empty the box.
  // \lastbox        c  is void or the last hbox or vbox on the current list.
  // ======================================================================

  // tex.web §1080: the last item of the current list when it is an hlist or vlist node, else void and the item
  // stays — at a character, a formula, a rule, a penalty, glue, a kern or a space; and void in a paragraph with
  // nothing of its own yet (`peek_own_box`). Perl pops any item (TeX_Box.pool.ltxml:596-597, KNOWN_PERL_ERRORS
  // #432): `\hbox{xy\lastbox}` lost its "y". A paragraph's closing `\par` marker is no node: `\lastbox` takes the
  // paragraph's line before it (`end_graf`), so `\loop\unskip\unpenalty\setbox0\lastbox\ifvoid0…` counts a one-line
  // paragraph once (short-math-guide.tex:140-187; caesar_book.cls:106-115, sidenotes caesar_example). `\indent` is
  // an empty hbox, and the phantoms are hboxes (plain.tex `\phantom`, `\mathstrut`), though both are flagged as space
  // here. Residual: a group's list in horizontal mode is taken whole. Guard `box_primitives::lastbox`.
  DefPrimitive!("\\lastbox", {
    expose_last_row(true);
    match peek_own_box() {
      Some(item) if is_box_node(&item) => pop_own_box().into_iter().collect(),
      Some(_) => Vec::new(),
      // The implicit indent box at a paragraph's start is taken, though void here: TeX's is an empty `\hbox to
      // \parindent` (KNOWN_PERL_ERRORS #432 residual).
      None => {
        take_implicit_indent();
        Vec::new()
      },
    }
  });

  // tex.web §1241 `scan_optional_equals` (§405) expands while it looks for `=`: reledmac's
  // `\setbox\l@dlp@rbox\ifleftnoteup=\vbox…` (reledmac.sty:7474-7479) typeset "=" when the `=` was matched
  // unexpanded (Perl `SkipMatch:=`, KNOWN_PERL_ERRORS #398). Guard
  // `perfect_kernel_batch58::optional_equals_expands`.
  DefPrimitive!("\\setbox Number SkipKeyword:=", sub[(number)] {
    // If there is any afterAssignment tokens, move them over so BoxContents parameter will use them
    if let Some(after_token) = remove_value("afterAssignment") {
      assign_value("BeforeNextBox", after_token, None);
    }
    // Save global flag, since we're digesting to get the box content, which resets the flag!
    // Should afterDigest be responsible for resetting flags?
    let scope = if get_prefix("global") {
      Some(Scope::Global)
    } else {
      None
    };
    clear_prefixes(); // before invoke, below; we've saved the only relevant one (global)
    // `\setbox0 = \hbox{…}` typesets the box, where the space after `=` was
    // taken as the operand and the box landed in the text (19 files under TL
    // tex/latex and tex/generic spell it so; Perl alike, KPE #254).
    let reads = length_reads();
    let xtoken = read_box_operand()?;
    let mut rest = if let Some(xtoken) = xtoken {
        let _stored = crate::tex_glue::StoredBox::begin();
        invoke_token(&xtoken)?
    } else { Vec::new() };
    let stuff = if !rest.is_empty() {
      let item = rest.remove(0);
      crate::latex_constructs::as_stored(&item);
      crate::latex_constructs::note_box_set(&item, reads);
      Stored::Digested(item)
    } else {
      Stored::None
    };
    assign_value(&format!("box{}", number.value_of()), stuff, scope);
    // A `\box`/`\copy`/`\lastbox`/`\vsplit` operand has no body to take the
    // pending `\afterassignment` token: TeX inserts it right after the
    // assignment (tex.web §1211 `done:`, §1269). Left pending, it fired inside
    // some later box: luatexja's `\raise`/`\lower` via `\ltj@afterbox`
    // (luatexja-core.sty:684-702) emptied every pgf picture. Perl
    // (TeX_Box.pool.ltxml:599-617) has the same gap (KNOWN_PERL_ERRORS #253).
    // Witnesses: suanpan-l3 (2,342 empty pictures), arXiv 2605.30618.
    // Guard: `perfect_kernel_batch56::afterassignment_setbox_box_operand`.
    let pending = box_prefix_tokens(None);
    if !pending.is_empty() {
      unread(pending);
    }
    rest
  });

  // # <box dimension> = \ht | \wd | \dp
  // NOTE: \ht, \wd, \dp use checkout_value/checkin_value to extract the box from state
  // before computing dimensions. This avoids borrow conflicts when compute_size() needs
  // to access state (font metrics, etc.) during dimension computation.
  DefRegister!("\\ht Number", Dimension::new(0),
  getter => sub[args] {
    if args.is_empty() { return Some(RegisterValue::Dimension(Dimension::default())); }
    let n = args.remove(0).expect_number();
    let boxid = format!("box{}", n.value_of());
    let stuff = checkout_value(&boxid);
    let result = if let Some(Stored::Digested(ref thebox)) = stuff {
      note_box_measured(thebox);
      thebox.get_height()
    } else {
      Some(RegisterValue::Dimension(Dimension::default()))
    };
    if let Some(thebox) = stuff {
      checkin_value(&boxid, thebox);
    }
    result
  },
  setter => sub[value,_scope,args] {
    let n = args.remove(0).expect_number();
    let boxkey = format!("box{}", n.value_of());
    journal_box_dimension(&boxkey, "height");
    with_value_mut(&boxkey, |val_opt|
    if let Some(Stored::Digested(thebox)) = val_opt {
      thebox.set_height(value);
    })});

  DefRegister!("\\wd Number", Dimension::default(),
  getter => sub[args] {
    if args.is_empty() { return Some(RegisterValue::Dimension(Dimension::default())); }
    let n = args.remove(0).expect_number();
    let boxid = format!("box{}", n.value_of());
    let mut stuff = checkout_value(&boxid);
    let result = {if let Some(Stored::Digested(ref mut thebox)) = stuff {
      note_box_measured(thebox);
      match thebox.get_width(None) {
        Ok(v) => v,
        Err(e) => {
          let err = || {Error!("method", "get_width", format!("{e}")); Ok(()) };
          err().ok();
          None
        }
      }
    } else {
      Some(RegisterValue::Dimension(Dimension::default()))
    }};
    if let Some(thebox) = stuff {
      checkin_value(&boxid, thebox);
    }
    result
  },
  setter => sub[value,_scope,args] {
    let n = args.remove(0).expect_number();
    let boxkey = format!("box{}", n.value_of());
    journal_box_dimension(&boxkey, "width");
    with_value_mut(&boxkey, |val_opt|
    if let Some(Stored::Digested(thebox)) = val_opt {
      thebox.set_width(value);
    })});

  DefRegister!("\\dp Number", Dimension::new(0),
  getter => sub[args] {
    if args.is_empty() { return Some(RegisterValue::Dimension(Dimension::default())); }
    let n = args.remove(0).expect_number();
    let boxid = format!("box{}", n.value_of());
    let stuff = checkout_value(&boxid);
    let result = if let Some(Stored::Digested(ref thebox)) = stuff {
      note_box_measured(thebox);
      thebox.get_depth()
    } else {
      Some(RegisterValue::Dimension(Dimension::default()))
    };
    if let Some(thebox) = stuff {
      checkin_value(&boxid, thebox);
    }
    result
  },
  setter => sub[value,_scope,args] {
    let n = args.remove(0).expect_number();
    let boxkey = format!("box{}", n.value_of());
    journal_box_dimension(&boxkey, "depth");
    with_value_mut(&boxkey, |val_opt|
    if let Some(Stored::Digested(thebox)) = val_opt {
      thebox.set_depth(value);
    })
  });

  // Perl: \box does NOT call enterHorizontal (TeX_Box.pool.ltxml line 647)
  DefPrimitive!("\\box Number", sub[(number)] {
    let box_key = s!("box{}", number.value_of());
    match remove_value(&box_key) { Some(Stored::Digested(stuff)) => {
      Ok(vec![crate::latex_constructs::as_listed(stuff, false)])
    } _ => {
      Ok(Vec::new())
    }}
  });

  // Perl: \copy does NOT call enterHorizontal (TeX_Box.pool.ltxml line 653)
  DefPrimitive!("\\copy Number", sub[(number)] {
    let box_key = s!("box{}", number.value_of());
    match lookup_value(&box_key) { Some(Stored::Digested(stuff)) => {
      Ok(vec![crate::latex_constructs::as_listed(stuff, true)])
    } _ => {
      Ok(Vec::new())
    }}
  });

  // \unhbox<8bit>, \unhcopy<8bit>
  // Perl: $stomach->enterHorizontal (TeX_Box.pool.ltxml lines 663, 673)
  DefPrimitive!("\\unhbox Number", sub[(number)] {
    let box_key = s!("box{}", number.value_of());
    enter_horizontal();
    match remove_value(&box_key) { Some(Stored::Digested(stuff)) => {
      // Only unlist if box is horizontal (mode ends with "horizontal")
      let mode = stuff.get_property_string("mode");
      if mode.ends_with("horizontal") {
        Ok(hlist_of(&stuff, false))
      } else {
        Ok(vec![stuff])
      }
    } _ => {
      Ok(Vec::new())
    }}
  });

  DefPrimitive!("\\unhcopy Number", sub[(number)] {
    let box_key = s!("box{}", number.value_of());
    enter_horizontal();
    match lookup_value(&box_key) { Some(Stored::Digested(stuff)) => {
      let mode = stuff.get_property_string("mode");
      if mode.ends_with("horizontal") {
        Ok(hlist_of(&stuff, true))
      } else {
        Ok(vec![stuff])
      }
    } _ => {
      Ok(Vec::new())
    }}
  });

  // \unvbox<8bit>, \unvcopy<8bit>
  // Perl: $stomach->leaveHorizontal (TeX_Box.pool.ltxml lines 683, 693)
  DefPrimitive!("\\unvbox Number", sub[(number)] {
    leave_horizontal()?;
    let box_key = s!("box{}", number.value_of());
    match remove_value(&box_key) { Some(Stored::Digested(stuff)) => {
      // Only unlist if box is vertical (mode ends with "vertical")
      let mode = stuff.get_property_string("mode");
      if mode.ends_with("vertical") {
        Ok(vlist_of(&stuff, false))
      } else {
        Ok(vec![at_natural_size(stuff)])
      }
    } _ => {
      Ok(Vec::new())
    }}
  });

  // Perl: $stomach->leaveHorizontal (TeX_Box.pool.ltxml line 693)
  DefPrimitive!("\\unvcopy Number", sub[(number)] {
    leave_horizontal()?;
    let box_key = s!("box{}", number.value_of());
    match lookup_value(&box_key) { Some(Stored::Digested(stuff)) => {
      let mode = stuff.get_property_string("mode");
      if mode.ends_with("vertical") {
        Ok(vlist_of(&stuff, true))
      } else {
        Ok(vec![at_natural_size(stuff)])
      }
    } _ => {
      Ok(Vec::new())
    }}
  });

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Various box related parameters
  // ----------------------------------------------------------------------
  // \prevdepth      iq is the depth of the last box added to the current vertical list.
  // \boxmaxdepth    pd is the maximum possible depth of a vertical box.
  // \badness        iq is 0-10,000 and represents the badness of the glue settings
  //                    in the last constructed box.
  // \hbadness       pi is the badness above which bad hboxes are reported.
  // \vbadness       pi is the badness above which bad vboxes are reported.
  // \hfuzz          pd is the overrun allowed before overfull hboxes are reported.
  // \vfuzz          pd is the overrun allowed before overfull vboxes are reported.
  // \overfullrule   pd is the width of the rule appended to an overfull box.
  // ======================================================================
  DefRegister!("\\prevdepth", Dimension::new(0));
  DefRegister!("\\boxmaxdepth", Dimension!("16383.99999pt"));
  DefRegister!("\\hfuzz", Dimension!("0.1pt"));
  DefRegister!("\\vfuzz", Dimension!("0.1pt"));
  DefRegister!("\\overfullrule", Dimension!("5pt"));
  DefRegister!("\\badness", Number::new(0), readonly => true); // Perl: readonly
  DefRegister!("\\hbadness", Number!(1000)); // Perl: NOT readonly (writable threshold)
  DefRegister!("\\vbadness", Number!(1000));

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Rules and Leaders
  // ----------------------------------------------------------------------
  // \hrule          c  makes a rule box in vertical mode.
  // \vrule          c  makes a rule box in horizontal mode.
  // \cleaders       c  insert centered leaders.
  // \leaders        c  fill space using specified glue with a box or rule.
  // \xleaders       c  insert expanded leaders.
  // ======================================================================
  DefParameterType!(RuleSpecification, sub[_inner, _extra] {
    let mut keyvals = KeyVals::new(
      KeyvalsConfig{ skip_missing: keyvals::SkipMissing::All, .. KeyvalsConfig::default()});
    while let Some(key) = read_keyword(&["width", "height", "depth"])? {
      keyvals.set_value(key, ArgWrap::Dimension(read_dimension()?), false)?;
    }
    keyvals
  },
  optional => true,
  predigest => sub[arg] {
    match arg {
      ArgWrap::KV(kv) => Ok(Some(Digested::from(*kv))),
      _ => Ok(arg.undigested()),
    }
  });

  // \hrule, \vrule are awkward in trying to deal with 3 cases
  //  * as rules within an alignment/table
  //  * as separating lines within text
  //  * as graphical lines within svg
  // and each has different requirements for size
  DefConstructor!("\\vrule RuleSpecification",
    "?#invisible()(?#isVerticalRule()(<ltx:rule ?#rheight(height='#rheight') ?#rdepth(depth='#rdepth')\
       ?#rwidth(width='#rwidth') ?#color(color='#color')/>))",
  after_digest => sub [whatsit] {
    // Extract dimensions from keyvals arg (Perl: TeX_Box.pool.ltxml L752-760)
    use latexml_core::digested::DigestedData;
    use latexml_core::definition::argument::ArgWrap;
    use latexml_core::common::dimension::Dimension;
    let arg1 = whatsit.get_arg(1);
    let (width, height, depth) = if let Some(d) = &arg1 {
      if let DigestedData::KeyVals(kv) = d.data() {
        let w = kv.get_value("width").and_then(|a| if let ArgWrap::Dimension(d) = a { Some(*d) } else { None });
        let h = kv.get_value("height").and_then(|a| if let ArgWrap::Dimension(d) = a { Some(*d) } else { None });
        let d = kv.get_value("depth").and_then(|a| if let ArgWrap::Dimension(d) = a { Some(*d) } else { None });
        (w, h, d)
      } else { (None, None, None) }
    } else { (None, None, None) };

    // Perl: $stomach->enterHorizontal — but not for the rule `\leaders` reads (see `\hrule`).
    if lookup_bool("lx@leaders@rule") {
      assign_value("lx@leaders@rule", false, None);
      whatsit.set_property("leader_rule", true);
    } else {
      enter_horizontal();
    }

    // Perl: rwidth => $width, cwidth => $width || Dimension('0.4pt'), etc.
    // Use to_attribute() for 1-decimal-place formatting matching Perl's Dimension->toAttribute
    use latexml_core::common::numeric_ops::NumericOps;
    if let Some(w) = width { whatsit.set_property("rwidth", w.to_attribute()); }
    if let Some(h) = height { whatsit.set_property("rheight", h.to_attribute()); }
    if let Some(d) = depth { whatsit.set_property("rdepth", d.to_attribute()); }
    // Set computed sizes (Perl: cwidth/cheight/cdepth) as cached_width/cached_height/cached_depth
    // These are used by get_size() to determine box dimensions for alignment cell sizing.
    // Perl: cwidth => $width || Dimension('0.4pt')
    let default_width: Dimension = "0.4pt".parse().unwrap_or_default();
    let cwidth = width.unwrap_or(default_width);
    let cheight = height.unwrap_or_default();
    let cdepth = depth.unwrap_or_default();
    whatsit.set_property("cached_width", cwidth);
    whatsit.set_property("cached_height", cheight);
    whatsit.set_property("cached_depth", cdepth);

    let w_pt = width.map(|d| d.value_of() as f64 / 65536.0);
    let h_pt = height.map(|d| d.value_of() as f64 / 65536.0);

    // OXIDIZED_DESIGN #176: a zero-width rule has nothing to draw anywhere —
    // it is the standard strut (`\vrule height 12pt width 0pt`, and
    // latex.ltx:12596's `\strutbox`, which `\strut` `\unhcopy`s into every
    // TeXbook `\halign{\strut#&…}` template) — so it is `invisible` even in
    // an alignment. Perl tests the alignment branch first and its
    // `h > 3 * w` reads any positive height as a column rule (`border="ll"`
    // on the strutted cell; KNOWN_PERL_ERRORS #131). Guard:
    // `perfect_kernel_batch54::zero_width_vrule_is_a_strut_not_a_border`.
    if w_pt == Some(0.0) {
      whatsit.set_property("invisible", true);
      whatsit.set_property("alignmentSkippable", true);
    } else if lookup_alignment().is_some() {
      // Perl: set isVerticalRule only if dimensions suggest a real rule
      let dominated_by_height = match (h_pt, w_pt) {
        (None, None) => true,
        (Some(h), None) => h > 20.0,
        (Some(h), Some(w)) => h > 3.0 * w,
        _ => false,
      };
      if dominated_by_height {
        whatsit.set_property("isVerticalRule", true);
      }
    }
    if let Some(color) = rule_color() {
      whatsit.set_property("color", color);
    }
    Ok(Vec::new())
  });

  DefConstructor!("\\hrule RuleSpecification",
    "?#isHorizontalRule()(<ltx:rule ?#rheight(height='#rheight') ?#rdepth(depth='#rdepth')\
       ?#rwidth(width='#rwidth') ?#color(color='#color')/>)",
  before_construct => sub[document, whatsit] {
    // Perl: maybeCloseElement('ltx:p') if rwidth is '100%' — not for a leader's rule, which ends no
    // paragraph (tex.web §1084; #805).
    if whatsit.get_property_string("rwidth") == "100%" && !whatsit.get_property_bool("leader_rule") {
      document.maybe_close_element("ltx:p")?;
    }
    // Any width is TeX's return to vertical mode (§1094), so a line of an aligning environment ends before and after
    // it (OXIDIZED_DESIGN_DIVERGENCES #1200; 1006.0517's preprint.cls `\@maketitle` rule).
    if !whatsit.get_property_bool("leader_rule") {
      note_aligned_line_end(document, "env")?;
      end_text_line(document)?;
    }
  },
  after_construct => sub[document, whatsit] {
    if !whatsit.get_property_bool("leader_rule") {
      if open_text_line(document).is_some()
        && let Some(mut rule) = document
          .get_element()
          .and_then(|here| here.get_last_element_child())
          .filter(|rule| document::get_node_qname(rule) == pin!("ltx:rule"))
      {
        rule.set_attribute(RULE_ROW, "1")?;
      }
      note_aligned_line_end(document, "env")?;
      end_text_line(document)?;
    }
  },
  after_digest => sub [whatsit] {
    use latexml_core::digested::DigestedData;
    use latexml_core::definition::argument::ArgWrap;
    use latexml_core::common::numeric_ops::NumericOps;
    let (width, height, depth) = if let Some(d) = whatsit.get_arg(1) {
      if let DigestedData::KeyVals(kv) = d.data() {
        let w = kv.get_value("width").and_then(|a| if let ArgWrap::Dimension(d) = a { Some(*d) } else { None });
        let h = kv.get_value("height").and_then(|a| if let ArgWrap::Dimension(d) = a { Some(*d) } else { None });
        let d = kv.get_value("depth").and_then(|a| if let ArgWrap::Dimension(d) = a { Some(*d) } else { None });
        (w, h, d)
      } else { (None, None, None) }
    } else { (None, None, None) };

    // Perl: $stomach->leaveHorizontal; — but not for the rule `\leaders` reads: there it is a rule
    // specification (tex.web §1078/§1084 `scan_box`), never executed, so it ends no paragraph (Perl
    // ends it, TeX_Box.pool.ltxml:838; KPE #405). Guard
    // `perfect_kernel_batch58::leaders_rule_keeps_the_paragraph`.
    if lookup_bool("lx@leaders@rule") {
      assign_value("lx@leaders@rule", false, None);
      whatsit.set_property("leader_rule", true);
    } else {
      leave_horizontal()?;
    }
    let w_pt = width.map(|d| d.value_of() as f64 / 65536.0);
    let h_pt = height.map(|d| d.value_of() as f64 / 65536.0);

    // Perl: rwidth => $width || '100%', rheight => $height || '1px'
    whatsit.set_property("rwidth", width.map(|w| w.to_attribute()).unwrap_or_else(|| "100%".to_string()));
    whatsit.set_property("rheight", height.map(|h| h.to_attribute()).unwrap_or_else(|| "1px".to_string()));
    if let Some(d) = depth { whatsit.set_property("rdepth", d.to_attribute()); }
    // Set computed sizes for alignment cell sizing
    let cheight = height.unwrap_or_else(|| "1px".parse::<Dimension>().unwrap_or_default());
    let cdepth = depth.unwrap_or_default();
    whatsit.set_property("cached_height", cheight);
    whatsit.set_property("cached_depth", cdepth);
    // hrule defaults to full width — don't cache a specific width

    // An `\hrule` is the alignment's own only on the alignment's vertical list, between its rows (`\noalign`, an
    // `\hline`, digested in a pseudo-row's column): in an open cell it is the cell's material — in TeX an error in the cell's restricted horizontal mode,
    // the rule of a box's own vertical list inside it (tex.web §1076 `begin_box` starts that list; §1094
    // `head_for_vmode`). Perl adds a border row for any `\hrule` while an `Alignment` is visible
    // (TeX_Box.pool.ltxml:846-851) and `add_line` restarts the row's columns (Alignment.pm:126), so a cell's
    // `\vbox{…\hrule…}` (ytableau's box frames, ytableau.sty:260-296) dropped the row's middle cells and, after an
    // `\omit` cell, set the next cell outside its template's math (2308.07459; KNOWN_PERL_ERRORS #669). Guard:
    // `perfect_kernel_batch66n::rule_in_a_cell_box_keeps_the_row`.
    let between_rows = lookup_alignment().is_some_and(|alignment| {
      alignment.alignment_cell().is_some_and(|cell| {
        let cell = cell.borrow();
        !cell.is_in_column() || cell.current_row().is_some_and(|row| row.is_pseudo())
      })
    });
    if between_rows {
      // Perl: set isHorizontalRule only if dimensions suggest a real rule
      // A full-width (default) rule with an explicit height is a horizontal
      // rule too — `\noalign{\hrule height 1pt}` fell through the former
      // `_ => false` and was neither rendered nor a border (Perl
      // TeX_Box.pool:851 shares the heuristic). Guard:
      // `perfect_kernel_batch54::noalign_rule_with_height_is_a_border`.
      let dominated_by_width = match (h_pt, w_pt) {
        (None, None) | (Some(_), None) => true,
        (None, Some(w)) => w > 20.0,
        (Some(h), Some(w)) => w > 3.0 * h,
      };
      if dominated_by_width {
        // no border from a misplaced `\noalign`'s body (`tex_tables::alignment_to_rule`)
        if let Some(alignment) = crate::tex_tables::alignment_to_rule() {
          alignment.alignment_cell().unwrap().borrow_mut().add_line("t", Vec::new());
        }
        whatsit.set_property("isHorizontalRule", true);
      }
    }
    // Outside alignment: isHorizontalRule is NOT set, so template outputs <ltx:rule>
    if let Some(color) = rule_color() {
      whatsit.set_property("color", color);
    }
    Ok(Vec::new())
  });

  // Various leaders — fill space with box or rule
  // Perl: DefConstructor('\leaders Digested Digested', sub { ... },
  //   bounded => 1, beforeDigest => sub { $STATE->assignValue(Alignment => undef); });
  DefConstructor!("\\leaders Digested Digested", sub [document, args] {
    let filler = &args[0];
    let _glue = &args[1];

    // Get the context element's box to check for explicit width
    let context = document.get_element();
    let cbox = context.as_ref().and_then(|n| document.get_node_box(n));
    let req_width: Option<Dimension> = cbox.as_ref().and_then(|b| {
      b.get_property("width").and_then(|s| {
        let dim_opt: Option<Dimension> = (&*s).into();
        dim_opt
      })
    });

    // A rule filler is a rule specification (tex.web §1078, §1084), so it opens no container: the
    // `ltx:rule` is the leader. Perl wraps every filler in an `ltx:text` and closes it by name
    // (TeX_Box.pool.ltxml:879, :897), which a hook closing that text breaks (KPE #1282; #805).
    let rule_filler = filler.as_ref().is_some_and(|f| {
      f.any(|d| matches!(d.data(), DigestedData::Whatsit(w) if w.borrow().get_property_bool("leader_rule")))
    });
    if rule_filler {
      let first = document.get_constructed_nodes().len();
      if let Some(filler_d) = filler {
        document.absorb(filler_d, None)?;
      }
      let rule = document.get_constructed_nodes()[first..]
        .iter()
        .find(|n| document::get_node_qname(n) == pin!("ltx:rule"))
        .cloned();
      if let Some(mut rule) = rule {
        if let (Some(_), Some(rw)) = (&cbox, &req_width) {
          document.set_attribute(&mut rule, "width", &rw.to_attribute())?;
          document.add_class(&mut rule, "ltx_filled_leader")?;
        } else {
          document.add_class(&mut rule, "ltx_leader")?;
        }
      }
    } else {
      let mut noautoclose_attrs = HashMap::default();
      noautoclose_attrs.insert(String::from("_noautoclose"), String::from("1"));
      let mut container = document.open_element("ltx:text", Some(noautoclose_attrs), None)?;
      document.add_class(&mut container, "ltx_leader")?;
      if let Some(filler_d) = filler {
        document.absorb(filler_d, None)?;
      }
      // closed by node, and only if the filler left it open
      if document.is_open(&container) {
        document.close_node(&container)?;
      }
    }
  },
    bounded => true,
    before_digest => sub {
      // Hide alignment so that \hrule inside \leaders doesn't add border="t"
      // Perl: $STATE->assignValue(Alignment => undef);
      assign_value("Alignment", Stored::None, None);
      // tex.web §1084 `scan_box` (`read_box_operand`): the next token after expansion that is
      // neither a spacer nor `\relax` decides; an `\hrule`/`\vrule` there is a rule specification,
      // read and never executed, so it leaves or enters no paragraph. A box filler's own rules
      // execute as usual. Skipping by meaning also lets a robust (`\protect\relax`-headed) filler
      // through, which Perl's literal-`\relax` skip loses (KPE #405).
      if let Some(token) = read_box_operand()? {
        if token.defined_as(&T_CS!("\\hrule")) || token.defined_as(&T_CS!("\\vrule")) {
          assign_value("lx@leaders@rule", true, None);
        }
        unread_one(token);
      }
    },
    after_digest => sub[whatsit] {
      // Mark the leader whatsit as a horizontal FILL leader. `\hbox to <line-width>`
      // uses this to distinguish a fill-to-width separator (`\dashfill`/`\hrulefill`/
      // `\dotfill`) — which should render at width:100% — from a fixed-width box whose
      // body is text (e.g. fancyvrb verbatim lines). See the `\hbox` after_digest /
      // OXIDIZED_DESIGN #152.
      whatsit.set_property("hfill_leader", Stored::from("true"));
    }
  );

  let_i(&T_CS!("\\cleaders"), &T_CS!("\\leaders"), None);
  let_i(&T_CS!("\\xleaders"), &T_CS!("\\leaders"), None);

  // \lx@overlay was here in the old Rust order; moved to its
  // Perl-mirrored position (TeX_Box.pool.ltxml L69) right after
  // \lx@hflipped to satisfy the file-order parity audit.
});

/// Reader for `HBoxContents`/`VBoxContents` (`\hbox`, `\vbox`, `\vtop`, `\vcenter`): after the box
/// specification, the `{` as tex.web §645 `scan_spec` ends with §403 `scan_left_brace` — expanded, past spaces and
/// `\relax`, else "Missing { inserted" — then `\everyhbox`/`\everyvbox` (§1083) and any `\afterassignment` token.
/// Perl's `readBoxContents` (TeX_Box.pool.ltxml:139-160) skipped any token, unexpanded, to the next `{`:
/// `E\hbox\relax\mac F` with `\def\mac{{bravo}}` dropped the rest of the document without a diagnostic
/// (pdflatex: "EbravoF"). Repro boxes-groups/box_brace_is_scanned.
///
/// In a formula a font command may stand there (`\hbox \mathrm{for}`, [`font_command_as_box`]).
pub fn read_box_contents(everybox_opt: Option<Tokens>) -> Result<Tokens> {
  crate::tex_tables::give_the_box_a_row_ends_brace()?;
  match read_non_blank_non_relax()? {
    Some(token) if is_left_brace(&token) => {},
    found => {
      if let Some(token) = found {
        match font_command_as_box(&token)? {
          Some(boxed) => unread(boxed),
          None => unread_one(token),
        }
      }
      scan_left_brace()?;
    },
  }
  unread(box_prefix_tokens(everybox_opt));
  Ok(Tokens!())
}

/// Reader for `HBoxArgContents`: ONE macro argument (Perl `Gullet::readArg`,
/// Gullet.pm:732-741 — skip spaces, a catcode-BEGIN token opens a balanced
/// group, any other single token IS the argument), positioned for the live
/// one-frame box loop of `predigest_box_contents_in_mode`. The four Perl
/// `{}`-argument box constructors (`\mbox`, `\@makebox`, `\@framebox`,
/// `\raisebox`) are `\hbox{#1}` of a macro argument (latex.ltx:16082
/// `\DeclareRobustCommand\mbox[1]{\leavevmode\hbox{#1}}`), so `\mbox\qquad` is
/// `\hbox{\qquad}`. `read_box_contents`'s brace scan is the `\hbox` primitive's
/// (tex.web §1083 `scan_spec` … `scan_left_brace`); the forward skip to the next `{`
/// it was before 60j, on an unbraced argument, consumed the `}` closing an
/// enclosing group and took a later `{` as the box: `\subsection{… ggg\\\mbox\qquad and packages}` leaked
/// one group per sectioning re-digest ("\end occurred inside a group at level
/// 4", the title truncated after the `\\`; ltnews issue 40, an `\endgroup`
/// error under the renewed `document` of divergence #232). Three cases: a
/// braced argument leaves the live gullet positioned after its `{` (empty
/// result, as `read_box_contents`); an implicit begin-group (`\bgroup`) is
/// re-inserted as `\bgroup }` for the live loop, TeX's `\hbox{\bgroup}` whose
/// body runs on to the `\egroup`; any other single token comes back as the
/// result, an ISOLATED list like Perl's `Tokens($token)` — the
/// `HBoxArgContents` predigest digests it from its own mouth, so an
/// argument-taking token (`\mbox\emph{x}`: pdflatex rejects it, Perl and this
/// engine are lenient) finds its argument exhausted rather than swallowing
/// the box's `}`. `closing`, when given, is put after the argument, before
/// the box's `}`, as TeX's own definition has a token there.
pub fn read_box_arg_contents(
  everybox_opt: Option<Tokens>,
  closing: Option<&Tokens>,
) -> Result<Tokens> {
  let prefix = box_prefix_tokens(everybox_opt);
  match read_non_space()? {
    Some(t) if t.get_catcode() != Catcode::BEGIN && !t.defined_as(&T_BEGIN!()) => {
      let mut body = prefix.unlist();
      body.push(t);
      body.extend(
        closing
          .into_iter()
          .flat_map(|c| c.unlist_ref().iter().copied()),
      );
      Ok(Tokens::new(body))
    },
    Some(t) if t.get_catcode() != Catcode::BEGIN => {
      // An implicit begin-group (`\mbox\bgroup z\egroup`): TeX's `\hbox{\bgroup}`
      // — the `}` closes the `\bgroup` and the box body runs on in the live
      // stream up to the `\egroup`, so it is re-inserted as `\bgroup }` for
      // the live loop (tex.web §1068: a `}` may close a `\bgroup` group).
      let mut live = prefix.unlist();
      live.push(t);
      live.push(T_END!());
      unread(Tokens::new(live));
      Ok(Tokens!())
    },
    found => {
      // `None`: the input ran out (OD #304).
      if found.is_none() {
        note_missing_argument("HBoxArgContents", "HBoxArgContents")?;
      } else if let Some(closing) = closing {
        // A braced argument with a closing: read as the macro argument it is in TeX, and handed to the live loop
        // with the closing before its `}`.
        let (body, close) = read_balanced_with_close(ExpansionLevel::Off, false, false)?;
        let mut live = prefix.unlist();
        live.extend(body.unlist());
        live.extend(closing.unlist_ref().iter().copied());
        live.extend(close);
        unread(Tokens::new(live));
        return Ok(Tokens!());
      }
      unread(prefix);
      Ok(Tokens!())
    },
  }
}

/// The box operand of `\setbox` and `\shipout`: tex.web §1084 `scan_box` reads
/// the next token after expansion whose command is neither a spacer nor
/// `\relax` (§404: an implicit space such as `\@sptoken`, a `\let` alias of
/// `\relax` such as `\scan_stop:` and a `\noexpand`-ed token, §358, are skipped
/// too; guard `perfect_kernel_batch58::box_operand_skips_noexpanded_token`); `None` at the end of
/// input. TeX requires a box command (`\hbox`, `\vbox`, `\vtop`, `\box`,
/// `\copy`, `\lastbox`, `\vsplit`) and otherwise reports "A `<box>` was
/// supposed to be here"; the caller invokes whatever comes (SYNC_STATUS).
/// `\leaders` peeks with it (the same §1084 read) and unreads the token, to
/// tell a rule specification from a box filler.
pub fn read_box_operand() -> Result<Option<Token>> {
  let mut xtoken = read_x_token(None, false, None)?;
  while let Some(ref t) = xtoken {
    // A `\noexpand`-ed token has `\relax`'s meaning here (§358).
    if is_space_or_implicit_space(t) || t.defined_as(&T_CS!("\\relax")) || t.is_noexpand_family() {
      xtoken = read_x_token(None, false, None)?;
    } else {
      break;
    }
  }
  Ok(xtoken)
}

/// The tokens a box body starts with, once its `{` has been consumed:
/// `\everyhbox` / `\everyvbox`, then the pending `\afterassignment` token
/// (`BeforeNextBox`) — the order the former two `unread`s produced.
fn box_prefix_tokens(everybox_opt: Option<Tokens>) -> Tokens {
  let mut prefix: Vec<Token> = Vec::new();
  // AND, insert any extra tokens passed in, due to everyhbox or everyvbox
  if let Some(everybox) = everybox_opt {
    prefix.extend(everybox.unlist());
  }
  // Now, insert some extra tokens, if any, possibly from \afterassignment
  match remove_value("BeforeNextBox") {
    Some(Stored::Tokens(tokens)) => prefix.extend(tokens.unlist()),
    Some(Stored::Token(token)) => prefix.push(token),
    None | Some(Stored::None) => {},
    Some(other) => emit_warn(
      "internal",
      "after_assignment",
      &format!("afterAssignment should be a token, got: {other}"),
    ),
  };
  Tokens::new(prefix)
}
