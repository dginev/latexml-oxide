//! Presentation MathML rendering rules.
//!
//! Port of `LaTeXML::Post::MathML::Presentation` (146 lines) +
//! the presentation portion of `LaTeXML::Post::MathML` (main module, ~1000 lines).
//! Converts XMath nodes to Presentation MathML elements (mi, mo, mn, mrow, etc.).
//!
//! Key concepts:
//! - `pmml(node)` dispatches conversion by tag (XMTok, XMApp, XMDual, etc.)
//! - `stylizeContent(item, tag)` determines text, mathvariant, size, spacing
//! - Scripts (sub/sup/under/over) handle pre/mid/post positioning
//! - Style context tracks display/text/script/scriptscript levels

use std::cell::Cell;

use latexml_core::common::{float::perl_g15, xml::name_is};
use libxml::tree::Node;
use rustc_hash::FxHashMap as HashMap;

use super::{boxes, edges, operator_dictionary, sizes};
use crate::document::{NodeData, PostDocument, XMBranch, element_children, element_children_iter};

// Thread-local flag for invisible times emission.
// When false, U+2062 is replaced with U+200B (zero-width space).
thread_local! {
  static INVISIBLE_TIMES: Cell<bool> = const { Cell::new(true) };
  /// Whether to remap styled alphanumerics into Unicode's Plane-1 Mathematical
  /// Alphanumeric Symbols. Perl `$$MATHPROCESSOR{plane1}`, defaulted to 1 in
  /// `preprocess` (L70) and negatable with `latexmlpost --noplane1`. When off, the
  /// text stays ASCII and the style is carried by a `mathvariant` attribute
  /// instead — which some renderers and screen readers handle far better than the
  /// Plane-1 codepoints, whose font coverage is patchy.
  static PLANE1: Cell<bool> = const { Cell::new(true) };
  /// Perl `$$MATHPROCESSOR{hackplane1}` (`--hackplane1`): remap only the variants
  /// in `plane1_hackable`, and to the SIMPLER variant it names. This exists
  /// because the doubly-styled blocks (bold-script, bold-fraktur) are the worst
  /// supported of all, so `\mathbf{\mathcal{E}}` is better served by the plain
  /// script codepoint than by a bold-script one no font will have. Implies
  /// `plane1` (Perl L71).
  static HACK_PLANE1: Cell<bool> = const { Cell::new(false) };
  /// Inherited style context (Perl `pmml_top` L278-285 binds
  /// $LaTeXML::MathML::FONT/COLOR/BGCOLOR/OPACITY from the XMath node's
  /// ancestor chain; `pmml` L332-335 locally rebinds them from each node on
  /// the way down). A token missing its own attribute styles from context —
  /// e.g. `{\color{red}$a+b$}` colors every token. (audit F8b; the SIZE/
  /// DESIRED_SIZE half is `sizes`: our engine stamps absolute fontsize on tokens.)
  static CTX_FONT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
  /// The font of the text around the formula (Perl's `$LaTeXML::MathML::FONT`, MathML.pm:278), which an `XMText`'s
  /// content is written against and its `m:mtext` falls back to; the tokens' own context is `CTX_FONT`, read inside
  /// the formula only (`math_context_font`, OXIDIZED_DESIGN_DIVERGENCES #780).
  static CTX_TEXTFONT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
  static CTX_COLOR: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
  static CTX_BGCOLOR: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
  static CTX_OPACITY: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
  /// Current math style context, tracking Perl's `$LaTeXML::MathML::STYLE` /
  /// `$LaTeXML::MathML::SIZE`. Stepped down inside sub/superscripts (`pmml_scriptsize`)
  /// and fraction parts (`pmml_smaller`); its `style_scale()` is the contextual size a
  /// token's `fontsize` is compared against (`sizes`; Perl `stylizeContent` L777), so
  /// only one that *differs* from what the surrounding script/fraction structure
  /// already implies is written. Reset to `Display` at each
  /// `convert_to_pmml` entry.
  static CURRENT_STYLE: Cell<MathStyle> = const { Cell::new(MathStyle::Display) };
}

/// Set whether to emit invisible times (called by MathML processor before rendering).
pub fn set_invisible_times(emit: bool) { INVISIBLE_TIMES.with(|f| f.set(emit)); }

fn get_invisible_times() -> bool { INVISIBLE_TIMES.with(|f| f.get()) }

/// Set the Plane-1 remapping mode (called by the MathML processor before
/// rendering). Mirrors Perl `preprocess` L69-71: `hackplane1` implies `plane1`.
pub fn set_plane1(plane1: bool, hack_plane1: bool) {
  PLANE1.with(|f| f.set(plane1 || hack_plane1));
  HACK_PLANE1.with(|f| f.set(hack_plane1));
}

/// Perl `%plane1hackable` (L659-664) — the mathvariants worth remapping under
/// `--hackplane1`, each mapped to the simpler variant to remap it AS. A variant
/// absent from this table is left un-remapped in hack mode, which is the whole
/// point: `bold` stays `mathvariant="bold"` on ASCII rather than becoming 𝐃.
fn plane1_hackable(variant: &str) -> Option<&'static str> {
  match variant {
    "script" | "bold-script" => Some("script"),
    "fraktur" | "bold-fraktur" => Some("fraktur"),
    "double-struck" => Some("double-struck"),
    _ => None,
  }
}

/// The variant to actually remap with, or `None` to skip remapping entirely.
///
/// Port of Perl `stylizeContent` L734-736:
/// ```text
/// my $u_variant = $variant
///   && ($plane1hack ? $plane1hackable{$variant}
///   : ($plane1 ? $variant : undef));
/// ```
fn plane1_target_variant(variant: &str) -> Option<&str> {
  if HACK_PLANE1.with(|f| f.get()) {
    plane1_hackable(variant)
  } else if PLANE1.with(|f| f.get()) {
    Some(variant)
  } else {
    None
  }
}

/// The scale of the script level around an element, by which MathML scales an `em` there.
pub(super) fn style_scale() -> f64 {
  match CURRENT_STYLE.with(|s| s.get()) {
    MathStyle::Script => 0.7,
    MathStyle::ScriptScript => 0.5,
    MathStyle::Display | MathStyle::Text => 1.0,
  }
}

/// Math style levels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MathStyle {
  Display,
  Text,
  Script,
  ScriptScript,
}

impl MathStyle {
  /// Step down one level (for fractions, etc.).
  pub fn step_down(self) -> Self {
    match self {
      MathStyle::Display => MathStyle::Text,
      MathStyle::Text => MathStyle::Script,
      MathStyle::Script => MathStyle::ScriptScript,
      MathStyle::ScriptScript => MathStyle::ScriptScript,
    }
  }

  /// Step to script size (for sub/superscripts).
  pub fn script_step(self) -> Self {
    match self {
      MathStyle::Display | MathStyle::Text => MathStyle::Script,
      MathStyle::Script => MathStyle::ScriptScript,
      MathStyle::ScriptScript => MathStyle::ScriptScript,
    }
  }

  /// CSS-style size percentage.
  pub fn size_percent(self) -> &'static str {
    match self {
      MathStyle::Display | MathStyle::Text => "100%",
      MathStyle::Script => "70%",
      MathStyle::ScriptScript => "50%",
    }
  }

  /// Parse a source `mathstyle` attribute (Perl gates on `$stylestep{$style}`,
  /// so only the four canonical names count).
  pub fn from_attr(s: &str) -> Option<Self> {
    match s {
      "display" => Some(MathStyle::Display),
      "text" => Some(MathStyle::Text),
      "script" => Some(MathStyle::Script),
      "scriptscript" => Some(MathStyle::ScriptScript),
      _ => None,
    }
  }
}

/// m:mstyle attributes for a mathstyle transition.
///
/// Port of Perl `%stylemap` (`needs`=true: something below cares about
/// displaystyle) and `%stylemap2` (`needs`=false: only a fontsize context is
/// required), MathML.pm L240-268. Same-style transitions yield nothing.
fn stylemap_attrs(
  ostyle: MathStyle,
  nstyle: MathStyle,
  needs: bool,
) -> &'static [(&'static str, &'static str)] {
  use MathStyle::*;
  match (ostyle, nstyle, needs) {
    (Display, Text, true) => &[("displaystyle", "false")],
    (Display, Script, true) => &[("displaystyle", "false"), ("scriptlevel", "+1")],
    (Display, ScriptScript, true) => &[("displaystyle", "false"), ("scriptlevel", "+2")],
    (Text, Display, true) => &[("displaystyle", "true")],
    (Display, Script, false) | (Text, Script, _) => &[("scriptlevel", "+1")],
    (Display, ScriptScript, false) | (Text, ScriptScript, _) => &[("scriptlevel", "+2")],
    (Script, Display, _) => &[("displaystyle", "true"), ("scriptlevel", "-1")],
    (Script, Text, _) => &[("scriptlevel", "-1")],
    (Script, ScriptScript, _) => &[("scriptlevel", "+1")],
    (ScriptScript, Display, _) => &[("displaystyle", "true"), ("scriptlevel", "-2")],
    (ScriptScript, Text, _) => &[("scriptlevel", "-2")],
    (ScriptScript, Script, _) => &[("scriptlevel", "-1")],
    _ => &[],
  }
}

/// Does this subtree contain something whose rendering depends on
/// displaystyle? Port of Perl `needsMathstyle` (MathML.pm L512-523):
/// m:mfrac → yes; `_largeop` → yes; an m:mstyle that already pins
/// displaystyle shields its subtree.
fn needs_mathstyle(node: &NodeData) -> bool {
  if let NodeData::Element { tag, attributes, children } = node {
    if tag == "m:mfrac" {
      return true;
    }
    if let Some(attrs) = attributes {
      if attrs.contains_key("_largeop") {
        return true;
      }
      if tag == "m:mstyle" && attrs.contains_key("displaystyle") {
        return false;
      }
    }
    return children.iter().any(needs_mathstyle);
  }
  false
}

/// Wrap `result` in m:mstyle for an ostyle→nstyle transition, when the
/// transition table says the wrap carries information (Perl MathML.pm
/// L421-427 / L487-491).
fn maybe_style_wrap(result: NodeData, ostyle: MathStyle, nstyle: Option<MathStyle>) -> NodeData {
  let Some(nstyle) = nstyle else { return result };
  let style_attrs = stylemap_attrs(ostyle, nstyle, needs_mathstyle(&result));
  if style_attrs.is_empty() {
    return result;
  }
  sizes::note_restyled();
  NodeData::Element {
    tag:        "m:mstyle".to_string(),
    attributes: Some(HashMap::from_iter(
      style_attrs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string())),
    )),
    children:   vec![result],
  }
}

/// Wrap `result` in m:mpadded / frame it, when the source node (or its
/// containing XMDual) carries sizing attributes.
///
/// Port of Perl `pmml_maybe_resize` (MathML.pm L525-575): stretchy-ARROW
/// width → m:mover + m:mspace; width/height/depth/xoffset/yoffset →
/// m:mpadded (reusing an existing mpadded/mrow); framed/framecolor →
/// ltx_framed_* class + border-color style.
fn pmml_maybe_resize(doc: &PostDocument, node: &Node, result: NodeData) -> NodeData {
  // Relevant attributes MAY sit on a containing XMDual (Perl L529-531).
  let parent = node.get_parent().filter(|p| doc.is_qname(p, "ltx:XMDual"));
  let getattr = |name: &str| {
    node
      .get_attribute(name)
      .or_else(|| parent.as_ref().and_then(|p| p.get_attribute(name)))
  };
  let width = getattr("width");
  let height = getattr("height");
  let depth = getattr("depth");
  let xoff = getattr("xoffset");
  let yoff = getattr("yoffset");
  let role = getattr("role");
  let class = getattr("class");

  let mut result = result;
  if let Some(ref w) = width
    && role.as_deref() == Some("ARROW")
    && class.as_deref().is_some_and(|c| {
      c.split_ascii_whitespace()
        .any(|w| w == "ltx_horizontally_stretchy")
    })
  {
    // Special-case hack for stretchy arrows with a specified width;
    // stretchiness (currently) only has effect within munder/mover (Perl L543-545).
    result = NodeData::Element {
      tag:        "m:mover".to_string(),
      attributes: None,
      children:   vec![result, NodeData::Element {
        tag:        "m:mspace".to_string(),
        attributes: Some(HashMap::from_iter([("width".to_string(), w.clone())])),
        children:   vec![],
      }],
    };
  } else if width.is_some()
    || height.is_some()
    || depth.is_some()
    || xoff.is_some()
    || yoff.is_some()
  {
    // Reuse an m:mpadded, convert an m:mrow, else wrap (Perl L547-552).
    let needs_wrap = !matches!(&result,
      NodeData::Element { tag, .. } if tag == "m:mpadded" || tag == "m:mrow");
    if needs_wrap {
      result = NodeData::Element {
        tag:        "m:mpadded".to_string(),
        attributes: None,
        children:   vec![result],
      };
    }
    if let NodeData::Element { tag, attributes, .. } = &mut result {
      if tag == "m:mrow" {
        *tag = "m:mpadded".to_string();
      }
      let attrs = attributes.get_or_insert_with(Default::default);
      for (key, val) in [
        ("width", width),
        ("height", height),
        ("depth", depth),
        ("lspace", xoff),
        ("voffset", yoff),
      ] {
        if let Some(v) = val {
          attrs.insert(key.to_string(), v);
        }
      }
    }
  }

  // framed/framecolor come from the node itself only (Perl L566-574).
  if let Some(frame) = node.get_attribute("framed")
    && let NodeData::Element { attributes, .. } = &mut result
  {
    let attrs = attributes.get_or_insert_with(Default::default);
    let frame_class = format!("ltx_framed_{frame}");
    let merged = match attrs.get("class") {
      Some(c) if !c.is_empty() => format!("{c} {frame_class}"),
      _ => frame_class,
    };
    attrs.insert("class".to_string(), merged);
    if let Some(color) = node.get_attribute("framecolor") {
      let style = format!("border-color: {color}");
      let merged = match attrs.get("style") {
        Some(s) if !s.is_empty() => format!("{s}; {style}"),
        _ => style,
      };
      attrs.insert("style".to_string(), merged);
    }
  }
  result
}

fn ctx_get(
  cell: &'static std::thread::LocalKey<std::cell::RefCell<Option<String>>>,
) -> Option<String> {
  cell.with(|c| c.borrow().clone())
}

/// Rebind a context cell to the node's attribute (if present) for a scope;
/// returns the saved value for restore. Perl's `local $CTX = attr || $CTX`.
fn ctx_rebind(
  cell: &'static std::thread::LocalKey<std::cell::RefCell<Option<String>>>,
  attr: Option<String>,
) -> Option<String> {
  // Perl-falsy: an empty attribute value keeps the inherited context.
  let attr = attr.filter(|v| !v.is_empty());
  cell.with(|c| {
    let old = c.borrow().clone();
    if attr.is_some() {
      *c.borrow_mut() = attr;
    }
    old
  })
}

fn ctx_set(
  cell: &'static std::thread::LocalKey<std::cell::RefCell<Option<String>>>,
  val: Option<String>,
) {
  cell.with(|c| *c.borrow_mut() = val);
}

/// Embellishing roles (scripts/accents applied to operators).
fn is_embellishing_role(role: &str) -> bool {
  matches!(
    role,
    "SUPERSCRIPTOP" | "SUBSCRIPTOP" | "OVERACCENT" | "UNDERACCENT" | "MODIFIER" | "MODIFIEROP"
  )
}

/// Default token content for invisible operators — Perl's
/// `%default_token_content`, consulted by `stylizeContent`'s empty-item
/// failsafe. Shared with the `m:mtext` half of that function in the parent
/// module, so the two arms cannot drift.
pub(super) fn default_token_content(role: &str) -> Option<&'static str> {
  match role {
    "MULOP" => Some("\u{2062}"), // INVISIBLE TIMES
    "ADDOP" => Some("\u{2064}"), // INVISIBLE PLUS
    "PUNCT" => Some("\u{2063}"), // INVISIBLE SEPARATOR
    _ => None,
  }
}

/// Get the operator role, following embellished operators.
fn get_operator_role(doc: &PostDocument, node: &Node) -> Option<String> {
  if let Some(role) = node.get_attribute("role") {
    return Some(role);
  }
  if doc.is_qname(node, "ltx:XMApp") {
    let children = element_children(node);
    if children.len() >= 2 {
      let op_role = children[0].get_attribute("role").unwrap_or_default();
      if is_embellishing_role(&op_role) {
        return get_operator_role(doc, &children[1]);
      }
    }
  }
  None
}

/// Convert an XMath tree to Presentation MathML.
///
/// Entry point for Presentation MathML conversion.
/// Port of `MathML::Presentation::convertNode` + `pmml_top`.
pub fn convert_to_pmml(doc: &PostDocument, xmath: &Node) -> NodeData {
  sizes::for_formula(|| {
    let mut result = convert_in_formula(doc, xmath);
    sizes::settle(&mut result, is_display(xmath));
    clean_internal_attrs(&mut result);
    result
  })
}

fn is_display(xmath: &Node) -> bool {
  xmath
    .get_parent()
    .and_then(|p| p.get_attribute("mode"))
    .is_some_and(|m| m == "display")
}

/// `convert_to_pmml` for a formula whose symbols stand in the formula around it, which settles their sizes.
pub(super) fn convert_in_formula(doc: &PostDocument, xmath: &Node) -> NodeData {
  // Reentrancy-safe: `convert_to_pmml` can run WHILE an outer conversion is in
  // progress — a nested `ltx:Math` inside a \parbox/\mbox/inline-block that
  // itself sits in math (arXiv html_feedback #6847). This function overwrites
  // the inherited style/context thread-locals below, so snapshot them on entry
  // and restore on exit; otherwise the outer conversion resumes with the
  // nested math's style/font and mangles its remaining tokens.
  let saved_style = CURRENT_STYLE.with(|s| s.get());
  let saved_font = CTX_FONT.with(|c| c.borrow().clone());
  let saved_text_font = CTX_TEXTFONT.with(|c| c.borrow().clone());
  let saved_color = CTX_COLOR.with(|c| c.borrow().clone());
  let saved_bgcolor = CTX_BGCOLOR.with(|c| c.borrow().clone());
  let saved_opacity = CTX_OPACITY.with(|c| c.borrow().clone());

  // Perl Presentation.pm `convertNode` L20-21 + `pmml_top`: display-mode math
  // starts in displaystyle, everything else in textstyle. Both are 100% size,
  // but the mathstyle transitions (m:mstyle wraps for \tfrac/\dfrac/
  // \displaystyle, audit F7) key off this baseline.
  CURRENT_STYLE.with(|s| {
    s.set(if is_display(xmath) {
      MathStyle::Display
    } else {
      MathStyle::Text
    })
  });
  // Perl pmml_top L278-285: bind the inherited style context from the XMath
  // node's ancestor chain, so tokens without their own attributes pick up
  // the surrounding color ({\color{red}$a+b$}); the font from inside the
  // formula only (`math_context_font`, OXIDIZED_DESIGN_DIVERGENCES #780).
  ctx_set(&CTX_FONT, super::math_context_font(xmath));
  ctx_set(
    &CTX_TEXTFONT,
    super::find_inherited_attribute(doc, xmath, "font"),
  );
  ctx_set(
    &CTX_COLOR,
    super::find_inherited_attribute(doc, xmath, "color"),
  );
  ctx_set(
    &CTX_BGCOLOR,
    super::find_inherited_attribute(doc, xmath, "backgroundcolor"),
  );
  ctx_set(
    &CTX_OPACITY,
    super::find_inherited_attribute(doc, xmath, "opacity"),
  );
  let children = element_children(xmath);
  let results: Vec<NodeData> = children.iter().map(|c| pmml(doc, c)).collect();
  let mut result = if results.len() == 1 {
    results.into_iter().next().unwrap()
  } else {
    pmml_row(results)
  };
  fill_empty_operands(&mut result);
  // Adjust spacing to match TeX rules (Perl's adjust_spacing)
  adjust_spacing(&mut result);
  boxes::set_noted_spaces(&mut result);
  // The formula around it has its own spacing walk; what it needs of this one's symbols are the sizes.
  clean_spacing_attrs(&mut result);

  // Restore the caller's inherited context (see the reentrancy note above).
  CURRENT_STYLE.with(|s| s.set(saved_style));
  ctx_set(&CTX_FONT, saved_font);
  ctx_set(&CTX_TEXTFONT, saved_text_font);
  ctx_set(&CTX_COLOR, saved_color);
  ctx_set(&CTX_BGCOLOR, saved_bgcolor);
  ctx_set(&CTX_OPACITY, saved_opacity);
  result
}

/// Presentation conversion of a node for use as ci CONTENT by the content
/// side (Perl `cmml_decoratedSymbol` L1403 calls pmml($item)).
pub(super) fn pmml_for_ci(doc: &PostDocument, node: &Node) -> NodeData {
  let mut symbol = sizes::for_formula(|| pmml(doc, node));
  sizes::settle_alone(&mut symbol);
  symbol
}

/// Bind the top-level conversion context for the CONTENT pipeline.
///
/// Port of Perl `cmml_top` (MathML.pm L1290-1300): content conversion runs
/// under STYLE='text' with the same inherited FONT/COLOR/BGCOLOR/OPACITY
/// bindings as `pmml_top` — the pmml subtrees embedded in content (ci
/// interiors via `cmml_decoratedSymbol`) and `stylize_ci_content`'s font
/// fallback depend on them. Without this the content path ran at whatever
/// the previous conversion left (audit should-fix 11).
pub(super) fn bind_cmml_top_context(doc: &PostDocument, xmath: &Node) {
  CURRENT_STYLE.with(|s| s.set(MathStyle::Text));
  ctx_set(&CTX_FONT, super::math_context_font(xmath));
  ctx_set(
    &CTX_TEXTFONT,
    super::find_inherited_attribute(doc, xmath, "font"),
  );
  ctx_set(
    &CTX_COLOR,
    super::find_inherited_attribute(doc, xmath, "color"),
  );
  ctx_set(
    &CTX_BGCOLOR,
    super::find_inherited_attribute(doc, xmath, "backgroundcolor"),
  );
  ctx_set(
    &CTX_OPACITY,
    super::find_inherited_attribute(doc, xmath, "opacity"),
  );
}

/// The inherited font context, for the content side's ci stylization
/// (Perl stylizeContent's `|| $LaTeXML::MathML::FONT` fallback).
pub(super) fn ctx_font() -> Option<String> { ctx_get(&CTX_FONT) }

/// The text font around the formula, for an `XMText`'s `m:mtext` (Perl stylizeContent's `|| $LaTeXML::MathML::FONT`).
pub(super) fn ctx_text_font() -> Option<String> { ctx_get(&CTX_TEXTFONT) }

/// The inherited color context (Perl `|| $LaTeXML::MathML::COLOR`).
pub(super) fn ctx_color() -> Option<String> { ctx_get(&CTX_COLOR) }

/// The inherited background-color context (Perl `|| $LaTeXML::MathML::BGCOLOR`).
pub(super) fn ctx_bgcolor() -> Option<String> { ctx_get(&CTX_BGCOLOR) }

/// The inherited opacity context (Perl `|| $LaTeXML::MathML::OPACITY`).
pub(super) fn ctx_opacity() -> Option<String> { ctx_get(&CTX_OPACITY) }

/// `pmml_maybe_resize`, for the `ltx:text` arm of `pmml_text_aux` (Perl L1059).
pub(super) fn maybe_resize(doc: &PostDocument, node: &Node, result: NodeData) -> NodeData {
  pmml_maybe_resize(doc, node, result)
}

/// Converts `node` as the sized box it may be: in a script too that is set in the text size, and its content (`boxes`).
fn in_box(node: &Node, convert: impl FnOnce() -> NodeData) -> NodeData {
  let Some(percent) = boxes::box_size(node) else {
    return convert();
  };
  let outer_style = CURRENT_STYLE.with(|s| s.get());
  let around = style_scale();
  if around < 1.0 {
    CURRENT_STYLE.with(|s| s.set(MathStyle::Text));
  }
  let (mut result, size) = sizes::scaled(percent / 100.0, convert);
  CURRENT_STYLE.with(|s| s.set(outer_style));
  sizes::note_box(&mut result, size);
  result
}

/// Core dispatch: convert a single XMath node to Presentation MathML.
///
/// Port of `pmml` + `pmml_internal`.
fn pmml(doc: &PostDocument, node: &Node) -> NodeData {
  // Perl L332-335: rebind the color/background/opacity context from this
  // node for the subtree, so styles inherit downward.
  let saved_color = ctx_rebind(&CTX_COLOR, node.get_attribute("color"));
  let saved_bg = ctx_rebind(&CTX_BGCOLOR, node.get_attribute("backgroundcolor"));
  let saved_op = ctx_rebind(&CTX_OPACITY, node.get_attribute("opacity"));
  let mut result = in_box(node, || pmml_inner(doc, node));
  ctx_set(&CTX_COLOR, saved_color);
  ctx_set(&CTX_BGCOLOR, saved_bg);
  ctx_set(&CTX_OPACITY, saved_op);
  // Perl MathML.pm L339-341: wrap in m:menclose if the source node carries an
  // `enclose` attribute (e.g. \boxed puts enclose="box" on the whole XMApp).
  if let Some(enclose) = node.get_attribute("enclose").filter(|e| !e.is_empty()) {
    let mut attrs = HashMap::default();
    attrs.insert("notation".to_string(), enclose);
    result = NodeData::Element {
      tag:        "m:menclose".to_string(),
      attributes: Some(attrs),
      children:   vec![result],
    };
  }
  // Port of Perl MathML.pm L344-348: attach author spacing (lpadding/rpadding,
  // e.g. from `~` ties or collapsed XMHints — `{\rm number~of~…}`) as the
  // internal `_lpadding`/`_rpadding` attributes the space_walk consumes.
  // Perl's `_getspace($refr, $node, …)` SUMS the referring XMRef's padding
  // with the target's; here the XMRef branch of `pmml_inner` recurses through
  // this wrapper for the target, and the XMRef's own padding is then added on
  // top — same sum. Without this attachment the spacewalk sees zero author
  // padding and `~`-separated words render jammed together (witness
  // astro-ph0001001 S9.Ex4.m1). Same recursion argument covers enclose /
  // class / _role below, with refr-preference falling out of the outer level
  // overwriting (_role) or appending (class) the inner one; sole corner
  // divergence: an XMRef AND its target both carrying `enclose` would nest
  // two m:menclose where Perl picks the XMRef's one.
  if doc.is_qname(node, "ltx:XMRef") {
    // XMRef level: SUM the referring node's padding onto the target's
    // (Perl `_getspace` refr+node).
    add_source_padding(node, &mut result);
  } else {
    // Ordinary level: the node's padding ASSIGNS (an XMDual over a padded
    // presentation child must not double-count — Perl overwrites).
    attach_source_padding(node, &mut result);
  }
  // Perl L350-352: merge the source node's class onto the result. A stand-in's (OD #1249) goes on the token that
  // holds its twin instead, never on a wrapper (`\boxed`'s menclose, `\mathrlap`'s mpadded), which keeps its own.
  if let Some(cl) = node.get_attribute("class").filter(|cl| !cl.is_empty()) {
    let standin = cl.split_whitespace().any(|c| c == "ltx_standin");
    match standin.then(|| standin_token(&mut result)).flatten() {
      Some(token) => merge_class(token, cl),
      None => merge_class(&mut result, cl),
    }
  }
  if let NodeData::Element { ref mut attributes, .. } = result {
    // Perl L354-355: record the source role so the spacewalk can atom-type
    // composite results (XMApp/XMDual with role=RELOP etc., not just tokens).
    if let Some(role) = node.get_attribute("role") {
      let attrs = attributes.get_or_insert_with(Default::default);
      attrs.insert("_role".to_string(), role);
    }
  }
  result
}

/// Perl MathML.pm L350-352: `class` joined onto an element result's own; a token the result already has is not
/// repeated (Perl compares the whole strings).
fn merge_class(result: &mut NodeData, cl: String) {
  if let NodeData::Element { attributes, .. } = result {
    let attrs = attributes.get_or_insert_with(Default::default);
    match attrs.get("class") {
      Some(ocl) if !ocl.is_empty() => {
        let mut merged = ocl.clone();
        for token in cl.split_whitespace() {
          if !merged.split_whitespace().any(|have| have == token) {
            merged.push(' ');
            merged.push_str(token);
          }
        }
        attrs.insert("class".to_string(), merged);
      },
      _ => {
        attrs.insert("class".to_string(), cl);
      },
    }
  }
}

const TOKEN_TAGS: [&str; 4] = ["m:mtext", "m:mi", "m:mn", "m:mo"];

fn is_token(data: &NodeData) -> bool {
  matches!(data, NodeData::Element { tag, .. } if TOKEN_TAGS.contains(&tag.as_str()))
}

/// The one token inside a wrapper result, which holds a stand-in's twin; `None` when the result is itself a token
/// or holds other than exactly one.
fn standin_token(result: &mut NodeData) -> Option<&mut NodeData> {
  fn count(data: &NodeData) -> usize {
    match data {
      NodeData::Element { children, .. } => children
        .iter()
        .map(|child| usize::from(is_token(child)) + count(child))
        .sum(),
      _ => 0,
    }
  }
  fn first(data: &mut NodeData) -> Option<&mut NodeData> {
    let NodeData::Element { children, .. } = data else {
      return None;
    };
    for child in children {
      if is_token(child) {
        return Some(child);
      }
      if let Some(token) = first(child) {
        return Some(token);
      }
    }
    None
  }
  if is_token(result) || count(result) != 1 {
    return None;
  }
  first(result)
}

/// Add `node`'s lpadding/rpadding (converted to em) onto `result`'s internal
/// `_lpadding`/`_rpadding`, summing with any value already present.
fn attach_source_padding(node: &Node, result: &mut NodeData) {
  // Perl ASSIGNS (`$$result[1]{_lpadding} = $l if $l`) — the outer node's
  // padding wins over whatever the inner conversion set (an XMDual whose
  // presentation child also carries padding must not double-count). The
  // XMRef branch separately ADDS the referring node's padding on top,
  // reproducing Perl's `_getspace` refr+node SUM (see `pmml_inner`).
  for (src, dst) in [("lpadding", "_lpadding"), ("rpadding", "_rpadding")] {
    if let Some(v) = node.get_attribute(src) {
      let em = super::get_xm_hint_spacing(&v);
      let none = src == "rpadding" && v == "0pt"; // (`states_no_space`)
      if (em != 0.0 || none)
        && let NodeData::Element { ref mut attributes, .. } = *result
      {
        let attrs = attributes.get_or_insert_with(Default::default);
        attrs.insert(dst.to_string(), fmt_em(em));
      }
    }
  }
}

/// ADD `node`'s padding onto the result (XMRef-over-target: Perl `_getspace`
/// SUMS the referring node's padding with the target's).
fn add_source_padding(node: &Node, result: &mut NodeData) {
  for (src, dst) in [("lpadding", "_lpadding"), ("rpadding", "_rpadding")] {
    if let Some(v) = node.get_attribute(src) {
      let em = super::get_xm_hint_spacing(&v);
      if em != 0.0
        && let NodeData::Element { ref mut attributes, .. } = *result
      {
        let attrs = attributes.get_or_insert_with(Default::default);
        let prior = attrs
          .get(dst)
          .and_then(|s| s.trim_end_matches("em").parse::<f64>().ok())
          .unwrap_or(0.0);
        attrs.insert(dst.to_string(), fmt_em(prior + em));
      }
    }
  }
}

fn pmml_inner(doc: &PostDocument, node: &Node) -> NodeData {
  // Fast-path dispatch: all tags we recognize live in the ltx namespace.
  // Compare localname directly and check namespace prefix separately to
  // avoid the `format!("{}:{}", prefix, localname)` allocation inside
  // `get_qname`. On non-ltx nodes, fall through to the generic m:mtext
  // wrapping (same as the original catchall).
  let is_ltx = doc.qname_prefix(node).as_deref() == Some("ltx");
  let localname = if is_ltx {
    node.get_name()
  } else {
    String::new()
  };

  // Follow XMRef
  if is_ltx && localname == "XMRef" {
    if let Some(idref) = node.get_attribute("idref") {
      if let Some(target) = doc.find_node_by_id(&idref) {
        return pmml(doc, target);
      }
    }
    return pmml_error("Unresolved XMRef");
  }

  if is_ltx {
    match localname.as_str() {
      "XMath" => {
        let results: Vec<NodeData> = element_children_iter(node).map(|c| pmml(doc, &c)).collect();
        return pmml_row(results);
      },
      "XMDual" => {
        let children = element_children(node);
        return if children.len() >= 2 {
          pmml(doc, &children[1]) // Presentation branch
        } else {
          pmml_error("Empty XMDual")
        };
      },
      "XMWrap" | "XMArg" => {
        // Perl L400-401: only present when parsing failed; resizable.
        let results: Vec<NodeData> = element_children_iter(node).map(|c| pmml(doc, &c)).collect();
        return pmml_maybe_resize(doc, node, pmml_row(results));
      },
      "XMApp" => return pmml_apply(doc, node),
      "XMTok" => return pmml_token(doc, node),
      "XMHint" => return pmml_hint(doc, node),
      "XMArray" => return pmml_array(doc, node),
      "XMText" => {
        // Perl L494-501: iterate over child nodes, not just text content.
        // This preserves ltx:picture (SVG) elements inside XMText.
        let mut children = Vec::new();
        if let Some(child) = node.get_first_child() {
          let mut current = Some(child);
          while let Some(ref c) = current {
            children.extend(super::pmml_text_aux(doc, c, &super::TextAttrs::default()));
            current = c.get_next_sibling();
          }
        }
        return pmml_maybe_resize(doc, node, pmml_row(children));
      },
      "ERROR" => {
        // Perl L503-506: an `m:merror` of class `ltx_ERROR` around the source text (issue 1132). The node's own class
        // (`undefined`) is merged on once by `pmml`, where Perl's L350-352 merges it a second time ("undefined
        // undefined", KNOWN_PERL_ERRORS #1369).
        let mut merror = pmml_error(&node.get_content());
        if let NodeData::Element { ref mut attributes, .. } = merror {
          *attributes = Some(HashMap::from_iter([(
            "class".to_string(),
            "ltx_ERROR".to_string(),
          )]));
        }
        return merror;
      },
      _ => {},
    }
  }

  // Catchall: wrap content in m:mtext.
  NodeData::Element {
    tag:        "m:mtext".to_string(),
    attributes: None,
    children:   vec![NodeData::Text(node.get_content())],
  }
}

/// Convert an XMApp to Presentation MathML.
///
/// Port of `pmml_internal` XMApp branch.
fn pmml_apply(doc: &PostDocument, node: &Node) -> NodeData {
  let children = element_children(node);
  if children.is_empty() {
    return pmml_error("Missing Operator");
  }

  let role = node.get_attribute("role").unwrap_or_default();

  // Handle floating/post scripts.
  //
  // `<msub>` / `<msup>` require a base; for "floating" scripts (e.g.
  // `{}^c`, `_d`) the base is structurally absent. We materialize
  // the missing base as `<m:mrow></m:mrow>`: an empty `<mi>` claims an
  // identifier with no text (task #264). Unlike an absent operand's slot
  // (`invisible_operand`, issue 991), a script base is no row child, so no
  // operator is spaced against it.
  if role.contains("SUBSCRIPT") || role.contains("SUPERSCRIPT") {
    let is_sub = role.contains("SUB");
    let tag = if is_sub { "m:msub" } else { "m:msup" };
    return NodeData::Element {
      tag:        tag.to_string(),
      attributes: None,
      children:   vec![
        NodeData::Element {
          tag:        "m:mrow".to_string(),
          attributes: None,
          children:   vec![],
        },
        pmml_scriptsize(doc, &children[0]),
      ],
    };
  }

  let op = &children[0];
  let args = &children[1..];

  // Realize the operator
  let rop = if doc.is_qname(op, "ltx:XMRef") {
    op.get_attribute("idref")
      .and_then(|id| doc.find_node_by_id(&id).cloned())
      .unwrap_or_else(|| op.clone())
  } else {
    op.clone()
  };

  let op_role = get_operator_role(doc, &rop).unwrap_or_default();
  let meaning = rop.get_attribute("meaning").unwrap_or_default();

  // Perl MathML.pm L413-427: the operator's `mathstyle` switches the current
  // style for the conversion of this application, and the result is wrapped
  // in m:mstyle per the transition tables (\tfrac in display math →
  // <mstyle displaystyle="false">, \dfrac in text → displaystyle="true").
  let style_attr = rop
    .get_attribute("mathstyle")
    .or_else(|| op.get_attribute("mathstyle"));
  let ostyle = CURRENT_STYLE.with(|s| s.get());
  let nstyle = style_attr.as_deref().and_then(MathStyle::from_attr);
  if let Some(n) = nstyle {
    CURRENT_STYLE.with(|s| s.set(n));
  }
  let result = pmml_apply_dispatch(doc, op, &rop, args, &op_role, &meaning);
  CURRENT_STYLE.with(|s| s.set(ostyle));
  // Perl L421: resize BEFORE the mstyle wrap.
  let result = pmml_maybe_resize(doc, node, result);
  maybe_style_wrap(result, ostyle, nstyle)
}

/// Role/meaning dispatch for an XMApp (the body of Perl's
/// `lookupPresenter('Apply',…)` call in `pmml_internal`).
fn pmml_apply_dispatch(
  doc: &PostDocument,
  op: &Node,
  rop: &Node,
  args: &[Node],
  op_role: &str,
  meaning: &str,
) -> NodeData {
  // Dispatch by role
  match op_role {
    "SUPERSCRIPTOP" | "SUBSCRIPTOP" if args.len() >= 2 => {
      pmml_script_full(doc, op, &args[0], &args[1])
    },
    "FRACOP" if args.len() >= 2 => {
      // Perl MathML.pm L1597-1605 `Apply:FRACOP:?`: linethickness passes
      // through VERBATIM whenever defined (\binom → "0pt", \genfrac 2pt →
      // "2.0pt"); mathcolor from the op's color OR the inherited context
      // ({\color{red}$\frac{a}{b}$} colors the fraction bar, Perl L1600);
      // bevelled fractions carry class="ltx_bevelled" → bevelled="true".
      let mut attrs = HashMap::default();
      if let Some(t) = rop.get_attribute("thickness") {
        attrs.insert("linethickness".to_string(), t);
      }
      if let Some(c) = rop
        .get_attribute("color")
        .filter(|c| !c.is_empty())
        .or_else(|| ctx_get(&CTX_COLOR))
      {
        attrs.insert("mathcolor".to_string(), c);
      }
      if let Some(cl) = rop.get_attribute("class")
        && cl.split_ascii_whitespace().any(|c| c == "ltx_bevelled")
      {
        attrs.insert("bevelled".to_string(), "true".to_string());
      }
      NodeData::Element {
        tag:        "m:mfrac".to_string(),
        attributes: if attrs.is_empty() { None } else { Some(attrs) },
        children:   vec![pmml_smaller(doc, &args[0]), pmml_smaller(doc, &args[1])],
      }
    },
    "OVERACCENT" if !args.is_empty() => {
      // Perl MathML.pm L1492-1504: check if base is XMApp with UNDERACCENT → m:munderover
      let base = &args[0];
      let base_children = element_children(base);
      if doc.is_qname(base, "ltx:XMApp") && base_children.len() == 2 {
        let inner_role = base_children[0].get_attribute("role").unwrap_or_default();
        if inner_role == "UNDERACCENT" {
          // Combine into m:munderover: base_of_inner, under_accent, over_accent
          let marks = HashMap::from_iter([
            ("accent".to_string(), "true".to_string()),
            ("accentunder".to_string(), "true".to_string()),
          ]);
          return NodeData::Element {
            tag:        "m:munderover".to_string(),
            attributes: Some(with_class_of_nucleus(doc, marks, rop, base)),
            children:   vec![
              pmml(doc, &base_children[1]), // the actual base
              pmml(doc, &base_children[0]), // the under-accent
              pmml(doc, op),                // the over-accent
            ],
          };
        }
      }
      let mark = HashMap::from_iter([("accent".to_string(), "true".to_string())]);
      NodeData::Element {
        tag:        "m:mover".to_string(),
        attributes: Some(with_class_of_nucleus(doc, mark, rop, base)),
        children:   vec![pmml(doc, base), pmml(doc, op)],
      }
    },
    "UNDERACCENT" if !args.is_empty() => {
      // Perl MathML.pm L1507-1519: check if base is XMApp with OVERACCENT → m:munderover
      let base = &args[0];
      let base_children = element_children(base);
      if doc.is_qname(base, "ltx:XMApp") && base_children.len() == 2 {
        let inner_role = base_children[0].get_attribute("role").unwrap_or_default();
        if inner_role == "OVERACCENT" {
          let marks = HashMap::from_iter([
            ("accent".to_string(), "true".to_string()),
            ("accentunder".to_string(), "true".to_string()),
          ]);
          return NodeData::Element {
            tag:        "m:munderover".to_string(),
            attributes: Some(with_class_of_nucleus(doc, marks, rop, base)),
            children:   vec![
              pmml(doc, &base_children[1]), // the actual base
              pmml(doc, op),                // the under-accent
              pmml(doc, &base_children[0]), // the over-accent
            ],
          };
        }
      }
      let mark = HashMap::from_iter([("accentunder".to_string(), "true".to_string())]);
      NodeData::Element {
        tag:        "m:munder".to_string(),
        attributes: Some(with_class_of_nucleus(doc, mark, rop, base)),
        children:   vec![pmml(doc, base), pmml(doc, op)],
      }
    },
    "POSTFIX" if !args.is_empty() => {
      let mut items: Vec<NodeData> = args.iter().map(|a| pmml(doc, a)).collect();
      items.push(pmml(doc, op));
      pmml_row(items)
    },
    "ADDOP" | "RELOP" | "MULOP" | "BINOP" | "ARROW" | "METARELOP" | "COMPOSEOP" | "MODIFIEROP"
    | "MIDDLE" => {
      // Infix: arg1 op arg2 op arg3 ...
      pmml_infix(doc, op, args)
    },
    "SUMOP" | "INTOP" | "BIGOP" | "LIMITOP" => {
      // Big operator: Σ/∫ applied to args (gets FUNCTION APPLICATION ⁡).
      // DIFFOP (∂, d, ∇-as-diff) is deliberately EXCLUDED — Perl MathML.pm:702
      // `$ismoveop = … (SUMOP|INTOP|BIGOP|LIMITOP)$/  # Not DIFFOP`; a DIFFOP
      // falls to the generic apply below, which juxtaposes (no ⁡) because its
      // base renders as <m:mo>. (Witness: `\partial f` → ∂f, not ∂⁡f.)
      pmml_summation(doc, op, args)
    },
    "OPEN" | "CLOSE" if !args.is_empty() => {
      // Fenced: (args)
      pmml_parenthesize(doc, op, args)
    },
    "ENCLOSE" if !args.is_empty() => {
      // Perl MathML.pm L1507-1513 `Apply:ENCLOSE:?`: m:menclose with the
      // operator's `enclose` attribute as notation (e.g. \cancel →
      // updiagonalstrike); if the op (or the inherited context) carries a
      // color, the enclosure gets it as mathcolor and the base is reset via
      // m:mstyle to the context color (default black).
      let mut attrs = HashMap::default();
      if let Some(notation) = rop.get_attribute("enclose").filter(|n| !n.is_empty()) {
        attrs.insert("notation".to_string(), notation);
      }
      let color = rop
        .get_attribute("color")
        .filter(|c| !c.is_empty())
        .or_else(|| ctx_get(&CTX_COLOR));
      let base = pmml(doc, &args[0]);
      let inner = if let Some(ref c) = color {
        attrs.insert("mathcolor".to_string(), c.clone());
        // Perl: ['m:mstyle', { mathcolor => $COLOR || 'black' }, …] — reset
        // the base to the CONTEXT color so only the enclosure is tinted.
        NodeData::Element {
          tag:        "m:mstyle".to_string(),
          attributes: Some(HashMap::from_iter([(
            "mathcolor".to_string(),
            ctx_get(&CTX_COLOR).unwrap_or_else(|| "black".to_string()),
          )])),
          children:   vec![base],
        }
      } else {
        base
      };
      NodeData::Element {
        tag:        "m:menclose".to_string(),
        attributes: if attrs.is_empty() { None } else { Some(attrs) },
        children:   vec![inner],
      }
    },
    _ if meaning == "multirelation" => {
      // Multirelation: a = b = c (interleaved args and operators)
      // Port of `Apply:?:multirelation` handler.
      let mut items = Vec::new();
      for (i, arg) in args.iter().enumerate() {
        if i > 0 && i % 2 == 1 {
          // Odd positions are operators in multirelation
          items.push(pmml(doc, arg));
        } else {
          items.push(pmml(doc, arg));
        }
      }
      pmml_row(items)
    },
    _ => {
      // Default: function application
      if meaning == "limit-from" && !args.is_empty() {
        // limit-from: base followed by direction
        let items: Vec<NodeData> = args.iter().map(|a| pmml(doc, a)).collect();
        pmml_row(items)
      } else if meaning == "annotated" && args.len() >= 2 {
        // annotated: variable with annotation (e.g. "x modulo p")
        pmml_row(vec![
          pmml(doc, &args[0]),
          NodeData::Element {
            tag:        "m:mspace".to_string(),
            attributes: Some(HashMap::from_iter([(
              "width".to_string(),
              "0.389em".to_string(),
            )])),
            children:   vec![],
          },
          pmml(doc, &args[1]),
        ])
      } else if meaning == "square-root" && !args.is_empty() {
        // Perl L1639-1642: mathcolor from the op's color or the context.
        NodeData::Element {
          tag:        "m:msqrt".to_string(),
          attributes: rop
            .get_attribute("color")
            .or_else(|| ctx_get(&CTX_COLOR))
            .map(|c| HashMap::from_iter([("mathcolor".to_string(), c)])),
          children:   vec![pmml(doc, &args[0])],
        }
      } else if meaning == "continued-fraction" && args.len() >= 2 {
        pmml_cfrac(doc, op, &args[0], &args[1])
      } else if meaning == "nth-root" && args.len() >= 2 {
        // Perl L1644-1647: `['m:mroot', …, pmml($_[2]), pmml_scriptsize($_[1])]`
        // — args are (degree, radicand) in BOTH engines' XMath; m:mroot takes
        // the base first, then the scriptsized degree. (Previously swapped:
        // degree rendered as the base, radicand shrunk.)
        NodeData::Element {
          tag:        "m:mroot".to_string(),
          attributes: rop
            .get_attribute("color")
            .or_else(|| ctx_get(&CTX_COLOR))
            .map(|c| HashMap::from_iter([("mathcolor".to_string(), c)])),
          children:   vec![pmml(doc, &args[1]), pmml_root_index(doc, &args[0])],
        }
      } else {
        // Generic application: op(arg1, arg2, ...). Insert FUNCTION APPLICATION
        // (⁡, U+2061) ONLY when the operator's base is NOT an <m:mo> — Perl
        // MathML.pm `Apply:?:?` (`$is_mo ? () : pmml_mo("\x{2061}")`). So an
        // OPERATOR/DIFFOP like ∇ juxtaposes (∇ϕ, spacing via the mo's rspace),
        // while a function identifier f gets f⁡(x).
        let pop = pmml(doc, op);
        let needs_apply = !op_base_is_mo(&pop);
        let mut items = vec![pop];
        if needs_apply {
          items.push(pmml_mo_str("\u{2061}")); // FUNCTION APPLICATION
        }
        for arg in args {
          items.push(pmml(doc, arg));
        }
        pmml_row(items)
      }
    },
  }
}

/// amsmath's `\overset` and `\underset` take the class of what they mark (amsmath.sty:915-920, `\binrel@@`), noted as the
/// item's role; a bar, a brace or an accent is an Ord (tex.web §1165). Their marks are both `OVERACCENT`s: an accent is a
/// token of its nucleus's size, the other mark a formula in the smaller style of a limit.
fn with_class_of_nucleus(
  doc: &PostDocument,
  mut attributes: HashMap<String, String>,
  mark: &Node,
  nucleus: &Node,
) -> HashMap<String, String> {
  // (`\varinjlim`, `\mathop{\underrightarrow{…}}`, has its class on the dual around it, which a script drops: 2607.14120)
  let dual = nucleus
    .get_parent()
    .and_then(|item| item.get_parent())
    .filter(|around| name_is(around, "XMDual"));
  let role = dual
    .and_then(|dual| dual.get_attribute("role"))
    .or_else(|| {
      (!is_accent_of(mark, nucleus))
        .then(|| class_of_nucleus(doc, nucleus))
        .flatten()
    });
  if let Some(role) = role {
    attributes.insert("_role".to_string(), role);
  }
  attributes
}

/// Is `mark` an accent, a bar or a brace on `nucleus`: a token of the nucleus's size?
fn is_accent_of(mark: &Node, nucleus: &Node) -> bool {
  let size = |node: &Node| node.get_attribute("fontsize");
  let mut core = nucleus.clone();
  while name_is(&core, "XMApp")
    && let Some(inner) = element_children(&core).into_iter().nth(1)
  {
    core = inner;
  }
  name_is(mark, "XMTok") && mark.has_attribute("name") && size(mark) == size(&core)
}

/// The role of the operator a nucleus is: under an `\overset` or `\underset` of its own, or beside a space, which puts it
/// in a dual (`\overset{x}{=\quad}`, 1912.07718).
fn class_of_nucleus(doc: &PostDocument, nucleus: &Node) -> Option<String> {
  let drawn = doc.realize_xm_node_branch(nucleus, XMBranch::Presentation)?;
  if let Some(role) = [nucleus, &drawn]
    .iter()
    .find_map(|node| node.get_attribute("role"))
  {
    return Some(role);
  }
  let children = element_children(&drawn);
  let inner = if name_is(&drawn, "XMWrap") {
    let mut items = children.iter().filter(|item| !name_is(item, "XMHint"));
    items.next().filter(|_| items.next().is_none())
  } else {
    let marked =
      |mark: &Node| is_embellishing_role(&mark.get_attribute("role").unwrap_or_default());
    match children.as_slice() {
      [mark, marked_item, ..] if marked(mark) && !is_accent_of(mark, marked_item) => {
        Some(marked_item)
      },
      _ => None,
    }
  };
  class_of_nucleus(doc, inner?)
}

/// Convert an XMTok to the appropriate Presentation MathML token.
///
/// Port of `stylizeContent` + token converter.
fn pmml_token(doc: &PostDocument, node: &Node) -> NodeData {
  // Perl `pmml_bigop` (MathML.pm L847-856): a SUMOP/INTOP/BIGOP token whose
  // recorded `mathstyle` differs from the current style converts under the
  // switched style and wraps in m:mstyle via %stylemap (the displaystyle-
  // carrying table, unconditionally) — e.g. `\displaystyle\sum` in inline
  // math keeps its large rendering. Token:LIMITOP is plain pmml_mo in Perl.
  let nstyle = match node.get_attribute("role").as_deref() {
    Some("SUMOP" | "INTOP" | "BIGOP") => node
      .get_attribute("mathstyle")
      .as_deref()
      .and_then(MathStyle::from_attr),
    _ => None,
  };
  let ostyle = CURRENT_STYLE.with(|s| s.get());
  if let Some(n) = nstyle {
    CURRENT_STYLE.with(|s| s.set(n));
  }
  let result = pmml_token_inner(doc, node, None);
  CURRENT_STYLE.with(|s| s.set(ostyle));
  match nstyle {
    Some(n) if n != ostyle => {
      let style_attrs = stylemap_attrs(ostyle, n, true);
      if style_attrs.is_empty() {
        result
      } else {
        sizes::note_restyled();
        NodeData::Element {
          tag:        "m:mstyle".to_string(),
          attributes: Some(HashMap::from_iter(
            style_attrs
              .iter()
              .map(|(k, v)| (k.to_string(), v.to_string())),
          )),
          children:   vec![result],
        }
      }
    },
    _ => result,
  }
}

/// A Format character (Unicode Cf) of those that occur in math: invisible operators, ZWSP, …
pub(super) fn is_format_char(c: char) -> bool {
  matches!(c,
    '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}')
}

/// A visible operator of MathML Core category K (infix `/`, `\`, `_`, U+2206): no operator space,
/// as TeX's Ord `/` (mathcode "013D) and `\backslash` ("26E30F); issue 789. The invisible K
/// operators (U+2061-2064) stay bare, as Format text gets no presentation attributes (Perl L747).
fn is_core_k_glyph(text: &str, role: &str) -> bool {
  !text.chars().all(is_format_char) && operator_dictionary::opdict_category(text, role) == "K"
}

/// The text of the invisible operand: U+2060 WORD JOINER — zero-width, default-ignorable, not
/// White_Space anywhere (Unicode, JS `\s`/`trim()`, Python, Rust), no line break (UAX #14 WJ),
/// and no math meaning (unlike the invisible operators U+2061-2064). Issue 991.
const INVISIBLE_OPERAND_TEXT: &str = "\u{2060}";
/// The `_role` of an `absent` token's placeholder: an empty box's (`\mbox{}`) is TeX's Ord wherever it stands.
const ABSENT: &str = "ABSENT";

/// The placeholder for an operand that is not there (an `absent` token, an empty-symbol unit):
/// `<m:mphantom><m:mi>&#x2060;</m:mi></m:mphantom>`, where Perl writes an empty `<m:mi/>`
/// (`MathML.pm:1475`). The `mi` is an Ord atom, as amsmath's `{}` before an align cell is
/// (`\displaystyle{{}##}`): MathJax spaces an operator by the class of the atom before it, and an
/// EMPTY `mphantom` has none, so the `=` after it got no space (issue 991). The `mphantom` keeps
/// it invisible; the `mi` is never empty (the `debug_assert!` in `document.rs`). OXIDIZED_DESIGN #1150.
fn invisible_operand() -> NodeData {
  NodeData::Element {
    tag:        "m:mphantom".to_string(),
    attributes: None,
    children:   vec![NodeData::Element {
      tag:        "m:mi".to_string(),
      attributes: None,
      children:   vec![NodeData::Text(INVISIBLE_OPERAND_TEXT.to_string())],
    }],
  }
}

/// An empty box beside an operator (`\mbox{}=b`, `a=\strut`, `\makebox[0pt]{}=b`, `\mbox{}-b`: an empty `XMText`, an
/// empty `<m:mrow>` as in Perl, MathML.pm:499) is TeX's zero-width Ord atom, so it gets the absent operand's
/// placeholder: empty, it has no class in MathJax, which sets the operator with no space on its side (issue 991), and
/// the spacing walk reads `−` as unary. Rows only: in a script or fraction slot the empty `<m:mrow>` stays. A box sized anywhere
/// inside (`\makebox[0pt]{}`, `\mbox{\makebox[1cm]{}\makebox[1cm]{}}`) keeps it all, the placeholder added as its
/// last child. OXIDIZED_DESIGN #1150.
fn fill_empty_operands(node: &mut NodeData) {
  let NodeData::Element { tag, children, .. } = node else {
    return;
  };
  if is_mrow_like(tag) {
    let beside_operator = |i: usize| {
      let left = children[..i].iter().rev().find(|c| !is_space_like(c));
      let right = children[i + 1..].iter().find(|c| !is_space_like(c));
      left.is_some_and(is_embellished_operator) || right.is_some_and(is_embellished_operator)
    };
    let empty: Vec<usize> = (0..children.len())
      .filter(|&i| is_empty_box(&children[i]) && beside_operator(i))
      .collect();
    for i in empty {
      let slot = &mut children[i];
      if has_output_attributes(slot) {
        if let NodeData::Element { children: inner, .. } = slot {
          inner.push(invisible_operand());
        }
      } else {
        // Only internal attributes (`\mbox{}\,`'s `_rpadding`): kept on the placeholder for the spacing walk.
        let internal = match slot {
          NodeData::Element { attributes, .. } => attributes.take(),
          _ => None,
        };
        *slot = invisible_operand();
        if let NodeData::Element { attributes, .. } = slot {
          *attributes = internal;
        }
      }
    }
  }
  for child in children.iter_mut() {
    fill_empty_operands(child);
  }
}

/// A grouping element whose children all are such, an empty one vacuously: what an empty `XMText` becomes.
fn is_empty_box(node: &NodeData) -> bool {
  matches!(node, NodeData::Element { tag, children, .. }
    if matches!(tag.as_str(), "m:mrow" | "m:mpadded" | "m:mstyle") && children.iter().all(is_empty_box))
}

/// An attribute that reaches the output (not an internal `_role`, `_rpadding`, …) on `node` or any descendant.
fn has_output_attributes(node: &NodeData) -> bool {
  matches!(node, NodeData::Element { attributes, children, .. }
    if attributes.as_ref().is_some_and(|a| a.keys().any(|k| !k.starts_with('_')))
      || children.iter().any(has_output_attributes))
}

/// MathML Core §3.2.5.1: an `mtext`, an `mspace`, or a grouping element whose in-flow children all are space-like.
fn is_space_like(node: &NodeData) -> bool {
  match node {
    NodeData::Element { tag, children, .. } => match tag.as_str() {
      "m:mtext" | "m:mspace" => true,
      "m:mrow" | "m:mpadded" | "m:mstyle" | "m:mphantom" => children.iter().all(is_space_like),
      _ => false,
    },
    _ => false,
  }
}

/// A visible `mo`, or a script element whose base is one (MathML Core's embellished operator, in the cases we emit).
/// An invisible operator (`\text{}A`'s U+200B, an invisible times) is spaced the same in every form.
fn is_embellished_operator(node: &NodeData) -> bool {
  match node {
    NodeData::Element { tag, .. } if tag == "m:mo" => !is_node_text_invisible_op(node),
    NodeData::Element { tag, children, .. } if is_embellisher_tag(tag) => {
      children.first().is_some_and(is_embellished_operator)
    },
    _ => false,
  }
}

/// `role_override` mirrors Perl's `pmml_mo($op, role => 'OPERATOR')` call
/// (MathML.pm L634): the caller forces the operator dictionary to a specific
/// role (`OPERATOR` → PREFIX form) rather than the node's stored role. When set,
/// this is a DIRECT `pmml_mo` invocation, so — like Perl's `pmml_mo`, which
/// records no `_role` (only the `pmml` wrapper does, MathML.pm L354) — we leave
/// `_role` unset so the operator atom-types as `Ord` rather than by its infix
/// role. See `pmml_infix`'s single-argument (prefix) branch and issue #535.
fn pmml_token_inner(doc: &PostDocument, node: &Node, role_override: Option<&str>) -> NodeData {
  let role = role_override
    .map(String::from)
    .or_else(|| node.get_attribute("role"))
    .unwrap_or_else(|| "UNKNOWN".to_string());
  // Perl stylizeContent L678: token attribute, else the inherited context.
  let font = node.get_attribute("font").or_else(|| ctx_get(&CTX_FONT));
  let mut text = node.get_content();
  let meaning = node.get_attribute("meaning");

  // Handle special meanings
  if meaning.as_deref() == Some("absent") {
    // "absent" is XMath's placeholder for a structurally missing operand: the LHS of an
    // `align` continuation cell `& = …`, a prefix relation, `\frac{a}{}`, `\sqrt{}`.
    let mut operand = invisible_operand();
    // (the parser fills an application's operand; in an unparsed list it is the author's `{}`, an Ord: `\phantom{{}={}}`)
    if node
      .get_parent()
      .is_some_and(|p| doc.is_qname(&p, "ltx:XMApp"))
    {
      set_node_attr(&mut operand, "_role", ABSENT);
    }
    return operand;
  }

  // Determine tag based on role
  let tag = match role.as_str() {
    "NUMBER" => "m:mn",
    "ID" | "UNKNOWN" => "m:mi",
    "FUNCTION" | "OPFUNCTION" | "TRIGFUNCTION" => "m:mi",
    _ => "m:mo",
  };

  // Handle empty tokens
  if text.is_empty() {
    // arXiv/html_feedback#970 (paper 2312.06275): a siunitx unit declared with an
    // empty symbol — `\DeclareSIUnit{\nothing}{\relax}` — reaches here with empty
    // content but `meaning`=<unit name>. The general fallback below turns that
    // into a visible `<m:mi>nothing</m:mi>` (Perl renders the same, in red —
    // SHARED-FAILURE). A unit whose symbol produces nothing must render
    // INVISIBLY: the same invisible placeholder used for `absent` above, never the
    // unit name. OXIDIZED_DESIGN #114.
    if node
      .get_attribute("class")
      .is_some_and(|c| c.split_whitespace().any(|w| w == "ltx_unit"))
    {
      return invisible_operand();
    }
    if let Some(default) = default_token_content(&role) {
      text = default.to_string();
    } else {
      text = meaning
        .or_else(|| node.get_attribute("name"))
        .unwrap_or_else(|| role.clone());
    }
  }

  // Minus sign normalization
  if text == "-" && matches!(role.as_str(), "ADDOP" | "OPERATOR") {
    text = "\u{2212}".to_string(); // MINUS SIGN
  }

  // Perl L772-775: when invisibletimes is false, replace U+2062 with U+200B
  let is_replaced_invisible_times = text == "\u{2062}" && !get_invisible_times();
  if is_replaced_invisible_times {
    text = "\u{200B}".to_string(); // ZERO WIDTH SPACE
  }

  let mut attrs = HashMap::default();

  // Perl L747-748: text consisting only of Format characters (invisible
  // times/apply/separator, ZWSP, …) gets NO visual styling attributes —
  // without this, context color would paint invisible operators.
  // (Approximates \p{Format} with the Cf codepoints that occur in math.)
  let is_format_only = text.chars().all(is_format_char);

  // Perl: zero-width space <mo> needs lspace/rspace="0em" to prevent browser
  // default operator spacing that creates visible gaps between letters.
  // Issue 789: likewise a visible Core-K operator, as Chrome 155 spaces a bare
  // `<mo>/</mo>` 0.222em each side.
  if tag == "m:mo" && (is_replaced_invisible_times || is_core_k_glyph(&text, &role)) {
    attrs.insert("lspace".to_string(), "0em".to_string());
    attrs.insert("rspace".to_string(), "0em".to_string());
  }

  // Math variant from font — with Plane 1 Unicode conversion.
  // Port of Perl stylizeContent lines 689-756.
  if !is_format_only {
    use crate::unicode;
    let mut variant: Option<&str> = font.as_deref().map(unicode::unicode_mathvariant);

    // Perl MathML.pm:717-719: a single char in `mi` is italic by default (MathML Core
    // `text-transform: math-auto`), so an italic variant says nothing and anything else — no
    // font, an upright `\mathrm{d}`, `\operatorname{e}` — must say `normal` explicitly.
    // Repro math-parse/upright_single_letter_is_normal; guards
    // `perfect_kernel_batch56::{upright_single_letter_is_normal,
    // letters_in_an_italic_context_stay_plain_mi, declaremathoperator_keeps_the_following_letters_italic}`.
    if tag == "m:mi" && text.chars().count() == 1 {
      if variant == Some("italic") {
        variant = None;
      } else if variant.is_none_or(str::is_empty) {
        variant = Some("normal");
      }
    } else if font.is_some() && variant == Some("normal") {
      variant = None; // normal is default for non-single-char-mi tokens
    } else if tag == "m:mi" && text.chars().count() > 1 && font.is_none() {
      variant = Some("normal"); // multi-char mi without font → normal
    }

    // Plane 1 Unicode conversion. Perl L734-737 picks the variant to remap WITH:
    // under `--hackplane1` only the `plane1_hackable` variants remap (and to the
    // simpler variant named there), under the default `plane1` the variant itself,
    // and under `--noplane1` nothing remaps — the text stays ASCII and the
    // `mathvariant` attribute emitted below carries the style instead. `m:mtext`
    // never remaps at all.
    if let Some(v) = variant
      && tag != "m:mtext"
      && let Some(u_variant) = plane1_target_variant(v)
      && let Some(u_text) = unicode::unicode_convert(&text, u_variant)
      && (!u_text.is_empty() || text.is_empty())
    {
      text = u_text;
      // Perl L739-740 keeps a BOLD variant when the hack downgraded it (e.g.
      // `bold-script` remapped as `script` still deserves `mathvariant="bold"`,
      // since the codepoint carries only the script-ness); otherwise the
      // character carries the whole style and the attribute is dropped.
      variant = if u_variant != v && v.starts_with("bold") {
        Some("bold")
      } else {
        None
      };
    }

    // Emit remaining variant attribute
    if let Some(v) = variant {
      if tag == "m:mi" && text.chars().count() == 1 {
        if v != "italic" {
          attrs.insert("mathvariant".to_string(), v.to_string());
        }
      } else if v != "normal" {
        attrs.insert("mathvariant".to_string(), v.to_string());
      }
    }

    // Font-based CSS class fallbacks.
    // Port of Perl L746-756: added regardless of plane1 conversion.
    let is_format_only = text.chars().all(|c| {
      matches!(c,
        '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202F}'
        | '\u{2060}'..='\u{2064}' | '\u{FEFF}' | '\u{00AD}')
    }) && !text.is_empty();
    if let Some(ref f) = font {
      if !is_format_only {
        if f.contains("caligraphic") {
          let prev = attrs.get("class").cloned().unwrap_or_default();
          let new = if prev.is_empty() {
            "ltx_font_mathcaligraphic".to_string()
          } else {
            format!("{} ltx_font_mathcaligraphic", prev)
          };
          attrs.insert("class".to_string(), new);
        } else if f.contains("script") {
          let prev = attrs.get("class").cloned().unwrap_or_default();
          let new = if prev.is_empty() {
            "ltx_font_mathscript".to_string()
          } else {
            format!("{} ltx_font_mathscript", prev)
          };
          attrs.insert("class".to_string(), new);
        } else if f.contains("fraktur") && text.chars().all(|c| "+-0123456789.".contains(c)) {
          let prev = attrs.get("class").cloned().unwrap_or_default();
          let new = if prev.is_empty() {
            "ltx_font_oldstyle".to_string()
          } else {
            format!("{} ltx_font_oldstyle", prev)
          };
          attrs.insert("class".to_string(), new);
        } else if f.contains("smallcaps") {
          let prev = attrs.get("class").cloned().unwrap_or_default();
          let new = if prev.is_empty() {
            "ltx_font_smallcaps".to_string()
          } else {
            format!("{} ltx_font_smallcaps", prev)
          };
          attrs.insert("class".to_string(), new);
        } else if let Some(v) = variant {
          if v != "normal" {
            let prev = attrs.get("class").cloned().unwrap_or_default();
            let new = if prev.is_empty() {
              format!("ltx_mathvariant_{}", v)
            } else {
              format!("{} ltx_mathvariant_{}", prev, v)
            };
            attrs.insert("class".to_string(), new);
          }
        }
      }
    }
  }

  // Perl sizes ALL token types, not just m:mo.
  if tag != "m:mo" && !is_format_only {
    sizes::note_size(&mut attrs, node.get_attribute("fontsize"), false);
  }

  // Operator-specific attributes: the mo half of Perl `stylizeContent`
  // (L697-827) — operator-dictionary xor-emission, size/stretchy interplay,
  // largeop/movablelimits/symmetric. (audit F8)
  if tag == "m:mo" {
    let props = operator_dictionary::opdict_lookup(&text, &role);
    // Perl L697-704: implied attributes.
    let mut stretchy = node.with_attribute(c"stretchy", |v| v == "true") == Some(true);
    let is_fence = matches!(role.as_str(), "OPEN" | "CLOSE" | "MIDDLE");
    let is_sep = role == "PUNCT";
    let is_largeop = matches!(role.as_str(), "SUMOP" | "INTOP");
    let is_moveop = matches!(role.as_str(), "SUMOP" | "INTOP" | "BIGOP" | "LIMITOP"); // Not DIFFOP
    let is_symm = is_largeop || text == "/"; // WANTS to be symmetric
    let pos = node
      .get_attribute("scriptpos")
      .unwrap_or_else(|| "post".to_string());

    // Include U+200B: under --noinvisibletimes the ⁢ was already replaced by
    // ZWSP above, and its size/stretchiness must still be cleared (Perl L774-778
    // runs this check on the ORIGINAL text before replacing).
    let is_invisible = !text.is_empty()
      && text
        .chars()
        .all(|c| matches!(c, '\u{2061}'..='\u{2063}' | '\u{200B}'));
    if is_invisible {
      stretchy = false;
    } else {
      sizes::note_size(&mut attrs, node.get_attribute("fontsize"), stretchy);
      if !stretchy && !is_largeop && !props.largeop && (is_symm || props.symmetric) {
        // Force the attribute to avoid browser bugs (esp "|").
        let bracket = matches!(text.as_str(), "(" | ")" | "[" | "]" | "{" | "}");
        sizes::note_fence(
          &mut attrs,
          !(bracket && props.stretchy),
          is_symm && !props.symmetric,
        );
      }
    }

    // Perl L811-826: emit operator-dictionary attributes only where the
    // wanted value differs from what the dictionary already implies (xor).
    if stretchy != props.stretchy {
      attrs.insert(
        "stretchy".to_string(),
        (if stretchy { "true" } else { "false" }).to_string(),
      );
    }
    if is_fence != props.fence {
      attrs.insert(
        "fence".to_string(),
        (if is_fence { "true" } else { "false" }).to_string(),
      );
    }
    if is_sep != props.separator {
      attrs.insert(
        "separator".to_string(),
        (if is_sep { "true" } else { "false" }).to_string(),
      );
    }
    if is_largeop != props.largeop {
      attrs.insert(
        "largeop".to_string(),
        (if is_largeop { "true" } else { "false" }).to_string(),
      );
    }
    if is_largeop {
      attrs.insert("_largeop".to_string(), "1".to_string()); // For needsMathstyle
    }
    if is_symm && !props.symmetric && (stretchy || props.stretchy) {
      attrs.insert("symmetric".to_string(), "true".to_string());
    }
    // If an operator has specifically located its scripts, don't let MathML
    // move them. (Perl also honors $NOMOVABLELIMITS from script layout —
    // unported, audit F17.)
    if is_moveop && pos.contains("mid") {
      attrs.insert("movablelimits".to_string(), "false".to_string());
    }

    // Store internal spacing attributes for adjust_spacing (Perl L821-824).
    // Perl's `pmml_mo` records no `_role` — only the `pmml()` wrapper does
    // (MathML.pm L354). A direct `pmml_mo` call (role_override set) therefore
    // leaves `_role` absent so the spacewalk atom-types the operator as `Ord`,
    // not by an infix role it does not actually carry here (issue #535). On the
    // ordinary path the `pmml()` wrapper re-stamps `_role` anyway.
    if role_override.is_none() {
      attrs.insert("_role".to_string(), role);
    }
    if props.lspace > 0.0 {
      attrs.insert("_lspace".to_string(), fmt_em(props.lspace));
    }
    if props.rspace > 0.0 {
      attrs.insert("_rspace".to_string(), fmt_em(props.rspace));
    }
  }

  // Color / background / opacity (Perl L680-687 fallback to the inherited
  // context; L761-762 opacity → css style; the Format suppression above).
  if !is_format_only {
    if let Some(color) = node.get_attribute("color").or_else(|| ctx_get(&CTX_COLOR)) {
      attrs.insert("mathcolor".to_string(), color);
    }
    // NB Perl's `$attr{backgroundcolor} && $item->getAttribute(…) || $BGCOLOR`
    // (L683-684) means a token's OWN backgroundcolor attribute is never
    // consulted on this path — only the context. Mirrored faithfully.
    if let Some(bg) = ctx_get(&CTX_BGCOLOR) {
      attrs.insert("mathbackground".to_string(), bg);
    }
    let (_, cssstyle) = boxes::split_box_size(&node.get_attribute("cssstyle").unwrap_or_default());
    let opacity = node
      .get_attribute("opacity")
      .or_else(|| ctx_get(&CTX_OPACITY));
    let style = match (cssstyle.is_empty(), opacity) {
      (true, None) => String::new(),
      (true, Some(op)) => format!("opacity:{op}"),
      (false, None) => cssstyle,
      (false, Some(op)) => format!("{cssstyle};opacity:{op}"),
    };
    if !style.is_empty() {
      attrs.insert("style".to_string(), style);
    }
  }

  // Href
  if let Some(href) = node.get_attribute("href") {
    attrs.insert("href".to_string(), href);
  }

  // Class
  if let Some(class) = node.get_attribute("class") {
    attrs.insert("class".to_string(), class);
  }

  // Source locator (token-locators): carry the XMTok's source position onto the
  // MathML token element so the editor can map a rendered symbol back to its
  // source (per-token in-equation provenance, §7 A.3). The math XSLT copies the
  // generated MathML verbatim, so emit the final HTML5 `data-sourcepos` name.
  // `data:sourcepos` is namespaced (the LaTeXML `data:` namespace), so read it
  // by local name + namespace URI (like `xml:id` is read elsewhere).
  if let Some(sp) = node.get_attribute_ns("sourcepos", "http://dlmf.nist.gov/LaTeXML/data") {
    attrs.insert("data-sourcepos".to_string(), sp);
  }

  // Perl pmml_mi/pmml_mn/pmml_mo (L830-845) all pass the token through
  // pmml_maybe_resize (raised/framed/phantom-sized tokens).
  pmml_maybe_resize(doc, node, NodeData::Element {
    tag:        tag.to_string(),
    attributes: if attrs.is_empty() { None } else { Some(attrs) },
    children:   vec![NodeData::Text(text)],
  })
}

/// Convert an XMHint to MathML.
///
/// Port of Hint handler.
fn pmml_hint(doc: &PostDocument, node: &Node) -> NodeData {
  if latexml_core::document::is_phantom_box(node) {
    return pmml_phantom(doc, node);
  }
  // Perl `Hint:?:?` (MathML.pm L1479-1483): the width is normalized through
  // getXMHintSpacing to em (so `\qquad` → width="2em", not the raw "20pt");
  // zero-width hints still MUST return a node, marked `_ignorable` so
  // filter_row drops them from rows.
  let w = node
    .get_attribute("width")
    .map(|w| super::get_xm_hint_spacing(&w))
    .unwrap_or(0.0);
  let attrs = if w != 0.0 {
    // Perl appends 'em' to the raw number ($w . 'em'), NOT fmt_em — emulate
    // Perl's default %.15g stringification.
    HashMap::from_iter([("width".to_string(), format!("{}em", perl_g15(w)))])
  } else {
    HashMap::from_iter([("_ignorable".to_string(), "1".to_string())])
  };
  NodeData::Element {
    tag:        "m:mspace".to_string(),
    attributes: Some(attrs),
    children:   vec![],
  }
}

/// A phantom's hint holding its argument (math_common.rs; OXIDIZED_DESIGN_DIVERGENCES #1141): TeX's invisible box of
/// it (latex.ltx `\finph@nt`), `<mphantom>` (MathML Core §3.3.7) sized by the browser's font; `\hphantom` drops the
/// height and depth, `\vphantom` the width, through `<mpadded>` (§3.3.6). A phantom whose items carry spacing, which
/// its row has no operator to set (`\phantom{b\,c}`), takes TeX's width of its box (`phantom_spacing_as_width`).
fn pmml_phantom(doc: &PostDocument, node: &Node) -> NodeData {
  let content: Vec<NodeData> = element_children_iter(node).map(|c| pmml(doc, &c)).collect();
  let mut content = pmml_row(content);
  if is_phantom_operator(&content) {
    quiet_phantom_operator(&mut content);
  }
  let name = node.get_attribute("name");
  let width = if name.as_deref() == Some("vphantom") {
    None
  } else {
    phantom_spacing_as_width(node, &mut content)
  };
  // With a unit: the XSLT's styling of a size reads its unit (LaTeXML-common.xsl `f:adddim` knows pt and px; a bare `0` gave NaN).
  let zero = || "0pt".to_string();
  let mut padded = match name.as_deref() {
    Some("hphantom") => HashMap::from_iter([
      ("height".to_string(), zero()),
      ("depth".to_string(), zero()),
    ]),
    Some("vphantom") => HashMap::from_iter([("width".to_string(), zero())]),
    _ => HashMap::default(),
  };
  if let Some(width) = width {
    padded.insert("width".to_string(), width);
    padded.insert(sizes::MEASURED.to_string(), style_scale().to_string());
  }
  phantom_box(content, padded)
}

/// `content`, invisible, in a box of the stated sizes.
fn phantom_box(content: NodeData, padded: HashMap<String, String>) -> NodeData {
  let phantom = NodeData::Element {
    tag:        "m:mphantom".to_string(),
    attributes: None,
    children:   vec![content],
  };
  if padded.is_empty() {
    return phantom;
  }
  NodeData::Element {
    tag:        "m:mpadded".to_string(),
    attributes: Some(padded),
    children:   vec![phantom],
  }
}

/// The content of an `ltx:text` in a formula's text, invisible when the text is a phantom (math_common.rs): Perl prints it,
/// `h_{\text{ip\hphantom{p}}}` as "ipp" (KNOWN_PERL_ERRORS #1622).
pub(super) fn phantom_in_text(node: &Node, content: NodeData) -> NodeData {
  let class = node.get_attribute("class").unwrap_or_default();
  let is = |name: &str| class.split_ascii_whitespace().any(|word| word == name);
  if !is("ltx_phantom") {
    return content;
  }
  let mut padded = HashMap::default();
  if is("ltx_vphantom") {
    padded.insert("width".to_string(), "0pt".to_string());
  }
  phantom_box(content, padded)
}

/// The width of a phantom's box when its items carry spacing (an `lpadding`/`rpadding`: `\phantom{b\,c}`,
/// `\phantom{x\!}`, a phantom inside folded into its neighbour's, `\phantom{b\phantom{c}d}`): the hint's `width`, TeX's
/// (math_common.rs), as `<mpadded>`'s; a row of the phantom's items has no operator to set it on, so it was lost.
/// The items' padding leaves them, the width holding it.
fn phantom_spacing_as_width(node: &Node, content: &mut NodeData) -> Option<String> {
  let items: Vec<Node> = element_children_iter(node)
    .flat_map(|child| {
      if child.get_name() == "XMArg" {
        element_children_iter(&child).collect()
      } else {
        vec![child]
      }
    })
    .collect();
  if !items
    .iter()
    .any(|item| item.has_attribute("lpadding") || item.has_attribute("rpadding"))
  {
    return None;
  }
  // (TeX sets the box at the script size already; MathML scales `em` by the script level again (`size_percent`), so
  // in a script the width is written over that scale: `x_{\phantom{b\,c}d}`, TeX 8.46pt, was drawn 5.8pt)
  let width = super::get_xm_hint_spacing(&node.get_attribute("width")?) / style_scale();
  let mut unpad = |item: &mut NodeData| {
    if let NodeData::Element { attributes: Some(attrs), .. } = item {
      attrs.remove("_lpadding");
      attrs.remove("_rpadding");
    }
  };
  match content {
    NodeData::Element { tag, children, .. } if tag == "m:mrow" => {
      children.iter_mut().for_each(&mut unpad)
    },
    item => unpad(item),
  }
  Some(fmt_em(width.max(0.0)))
}

/// Is a phantom's content a lone operator, which makes the phantom an embellished operator (MathML Core §3.2.4): an
/// `mo`, a script of one (`is_embellished_operator`), or a grouping element of one, as `\displaystyle` gives every
/// alignment cell's (`<mstyle>`).
fn is_phantom_operator(node: &NodeData) -> bool {
  match node {
    NodeData::Element { tag, children, .. }
      if matches!(tag.as_str(), "m:mstyle" | "m:mrow" | "m:mpadded") =>
    {
      matches!(&children[..], [only] if is_phantom_operator(only))
    },
    _ => is_embellished_operator(node),
  }
}

/// The core `mo` of a phantom's lone operator (`is_phantom_operator`): a phantom of it is an embellished operator, which
/// the row around it spaces by the `mo`'s `lspace`/`rspace` and, a fence, stretches; TeX's box of it is an Ord, unspaced
/// and of its own size (`a\vphantom{=}b`, `\sqrt{\vphantom{\int}x}`, `\left(\mathstrut\frac12\right)`). A sized
/// delimiter (`\vphantom{\Bigl(}`) keeps its stretch, which they fix, so it follows U+2060 in an
/// `<mrow>`, no longer an embellished operator the row's fences would leave out of their stretch.
fn quiet_phantom_operator(node: &mut NodeData) {
  let text = get_node_text(node);
  let NodeData::Element { tag, attributes, children } = node else {
    return;
  };
  if is_embellisher_tag(tag) || matches!(tag.as_str(), "m:mstyle" | "m:mrow" | "m:mpadded") {
    if let Some(base) = children.first_mut() {
      quiet_phantom_operator(base);
    }
    return;
  }
  if tag != "m:mo" {
    return;
  }
  let attrs = attributes.get_or_insert_with(HashMap::default);
  let enlarged = sizes::is_enlarged_fence(attrs);
  attrs.insert("lspace".to_string(), "0em".to_string());
  attrs.insert("rspace".to_string(), "0em".to_string());
  let role = attrs.get("_role").map_or("ATOM", String::as_str);
  let stretchy = match attrs.get("stretchy").map(String::as_str) {
    Some(stretchy) => stretchy == "true",
    None => operator_dictionary::opdict_lookup(&text, role).stretchy,
  };
  if !stretchy && !enlarged {
    return;
  }
  if !enlarged {
    attrs.insert("stretchy".to_string(), "false".to_string());
    return;
  }
  let operator = std::mem::replace(node, NodeData::Text(String::new()));
  *node = NodeData::Element {
    tag:        "m:mrow".to_string(),
    attributes: None,
    children:   vec![
      NodeData::Element {
        tag:        "m:mi".to_string(),
        attributes: None,
        children:   vec![NodeData::Text(INVISIBLE_OPERAND_TEXT.to_string())],
      },
      operator,
    ],
  };
}

/// Convert an XMArray to an mtable.
///
/// Port of `pmml_internal` XMArray branch (`MathML.pm` L432-486).
fn pmml_array(doc: &PostDocument, node: &Node) -> NodeData {
  // Perl `pmml_internal` XMArray branch (L432-506): the array's `mathstyle`
  // switches the current style for the cell conversions; the mtable gets
  // displaystyle="true" when that style is display ("Mozilla seems to need
  // some encouragement?"), and the whole result wraps in m:mstyle per the
  // transition tables.
  let ostyle = CURRENT_STYLE.with(|s| s.get());
  let nstyle = node
    .get_attribute("mathstyle")
    .as_deref()
    .and_then(MathStyle::from_attr);
  if let Some(n) = nstyle {
    CURRENT_STYLE.with(|s| s.set(n));
  }
  let result = pmml_array_inner(doc, node);
  CURRENT_STYLE.with(|s| s.set(ostyle));
  // Perl L492-506: XMArray resizes AFTER the mstyle wrap (XMApp: before).
  let result = maybe_style_wrap(result, ostyle, nstyle);
  pmml_maybe_resize(doc, node, result)
}

/// A length attribute that is zero (`0pt`, `0`, `0.0pt`, `-0em`); an unreadable one is not.
fn is_zero_length(length: &str) -> bool {
  length
    .trim()
    .trim_end_matches(|c: char| c.is_ascii_alphabetic())
    .trim()
    .parse::<f64>()
    .is_ok_and(|v| v == 0.0)
}

fn pmml_array_inner(doc: &PostDocument, node: &Node) -> NodeData {
  let mut rows = Vec::new();
  let width = node.get_attribute("width");
  let vattach = node
    .get_attribute("vattach")
    .unwrap_or_else(|| "middle".to_string());
  // Perl MathML.pm:438-440 (#2875): a top-attached array sits on its first row's baseline, a bottom one on its last's.
  let align = match vattach.as_str() {
    "top" => "baseline1",
    "bottom" => "baseline-1",
    "middle" | "" => "axis",
    _ => vattach.as_str(),
  };
  // Perl L478-481 defaults `rowsep` to `0pt`; only an author's non-zero one is written (below).
  let rowsep = node
    .get_attribute("rowsep")
    .filter(|sep| !is_zero_length(sep));
  let colsep = node
    .get_attribute("colsep")
    .unwrap_or_else(|| "5pt".to_string());

  let mut nrows = 0;
  let mut ncols = 0;
  // (the template of `aligned`, `alignedat` and `split`, a pair of columns)
  let in_pairs = node.get_attribute("name").as_deref() == Some("aligned");
  for row_node in element_children(node) {
    let mut cols = Vec::new();
    let mut nc = 0;
    for cell_node in element_children(&row_node) {
      nc += 1;
      let cell_align = cell_node.get_attribute("align");
      let colspan = cell_node.get_attribute("colspan");
      let rowspan = cell_node.get_attribute("rowspan");
      let mut td_attrs = HashMap::default();
      if let Some(a) = &cell_align {
        if a != "center" {
          td_attrs.insert("columnalign".to_string(), a.clone());
          td_attrs.insert("class".to_string(), format!("ltx_align_{}", a));
        }
      }
      // Perl MathML.pm L456-473: fold `border` → `ltx_border_*` and `thead` →
      // `ltx_th_*` (each attribute is space-separated values) together with any
      // explicit `class` into the `m:mtd` `class`. This is how a column rule
      // (`|` / `\hline` / array `!{|}`, dginev#740) and colortbl rules reach the
      // rendered table — the CSS paints `ltx_border_*`. Perl assembles the cell
      // from a hash literal whose LATER `class` key wins, so when a cell has BOTH
      // a non-center align AND a border/thead/class the border/thead/class value
      // REPLACES the `ltx_align_*` class set just above (the `columnalign`
      // attribute stays). We mirror that by overwriting the `class` key here.
      let bc = cell_node.get_attribute("border").and_then(|b| {
        let s = b
          .split_whitespace()
          .map(|p| format!("ltx_border_{p}"))
          .collect::<Vec<_>>()
          .join(" ");
        (!s.is_empty()).then_some(s)
      });
      let hc = cell_node.get_attribute("thead").and_then(|t| {
        let s = t
          .split_whitespace()
          .map(|p| format!("ltx_th_{p}"))
          .collect::<Vec<_>>()
          .join(" ");
        (!s.is_empty()).then_some(s)
      });
      // Perl `$c = ($bc ? ($hc ? "$bc $hc" : $bc) : $hc)`.
      let border_thead = match (bc, hc) {
        (Some(bc), Some(hc)) => Some(format!("{bc} {hc}")),
        (Some(bc), None) => Some(bc),
        (None, Some(hc)) => Some(hc),
        (None, None) => None,
      };
      let cl = cell_node.get_attribute("class").filter(|s| !s.is_empty());
      // Perl `($c || $cl ? (class => ($c && $cl ? "$c $cl" : $c || $cl)) : ())`.
      if let Some(class) = match (border_thead, cl) {
        (Some(c), Some(cl)) => Some(format!("{c} {cl}")),
        (Some(c), None) => Some(c),
        (None, Some(cl)) => Some(cl),
        (None, None) => None,
      } {
        td_attrs.insert("class".to_string(), class);
      }
      if let Some(cs) = colspan {
        td_attrs.insert("columnspan".to_string(), cs);
      }
      if let Some(rs) = rowspan {
        td_attrs.insert("rowspan".to_string(), rs);
      }
      // A cell's `backgroundcolor` (e.g. nicematrix `\CodeBefore` fills, #6569)
      // rides onto the `m:mtd` as `mathbackground`, matching how token-level
      // backgrounds are emitted (`mod.rs` `pmml_token`).
      if let Some(bg) = cell_node.get_attribute("backgroundcolor") {
        td_attrs.insert("mathbackground".to_string(), bg);
      }

      let cell_children = element_children(&cell_node);
      let cell_content = if cell_children.is_empty() {
        vec![]
      } else {
        // Perl L468: cells filter _ignorable items too.
        filter_row(cell_children.iter().map(|c| pmml(doc, c)).collect())
      };

      if in_pairs
        && nc % 2 == 0
        && let (Some(before), Some(first)) = (cols.last_mut(), cell_content.first())
      {
        edges::note_space_of_next_cell(before, first);
      }
      cols.push(NodeData::Element {
        tag:        "m:mtd".to_string(),
        attributes: if td_attrs.is_empty() {
          None
        } else {
          Some(td_attrs)
        },
        children:   cell_content,
      });
    }
    if nc > ncols {
      ncols = nc;
    }
    nrows += 1;
    rows.push(NodeData::Element {
      tag:        "m:mtr".to_string(),
      attributes: row_node
        .get_attribute("backgroundcolor")
        .map(|bg| HashMap::from_iter([("mathbackground".to_string(), bg)])),
      children:   cols,
    });
  }

  // Perl L478-482: no separators for one row/column. The default `rowspacing="0pt"` is not written: Core has
  // none, and Firefox and MathJax set its rows touching (issue 695, OXIDIZED_DESIGN #1041).
  let emit_colsep = ncols >= 2;

  let mut table_attrs = HashMap::default();
  if align != "axis" {
    table_attrs.insert("align".to_string(), align.to_string());
  }
  if let Some(rowsep) = rowsep.filter(|_| nrows >= 2) {
    table_attrs.insert("rowspacing".to_string(), rowsep);
  }
  if emit_colsep {
    table_attrs.insert("columnspacing".to_string(), colsep);
  }
  if let Some(w) = width {
    table_attrs.insert("width".to_string(), w);
  }
  // Perl L484-485: "Mozilla seems to need some encouragement?"
  if CURRENT_STYLE.with(|s| s.get()) == MathStyle::Display {
    table_attrs.insert("displaystyle".to_string(), "true".to_string());
  }

  NodeData::Element {
    tag:        "m:mtable".to_string(),
    attributes: if table_attrs.is_empty() {
      None
    } else {
      Some(table_attrs)
    },
    children:   rows,
  }
}

// ======================================================================
// Layout helpers

/// Simple sub/superscript.
fn pmml_script_simple(doc: &PostDocument, tag: &str, base: &Node, script: &Node) -> NodeData {
  NodeData::Element {
    tag:        tag.to_string(),
    attributes: None,
    children:   vec![pmml(doc, base), pmml_scriptsize(doc, script)],
  }
}

/// Convert node at script size (sub/superscripts). Port of Perl `pmml_scriptsize`:
/// steps the style to scriptstyle (→ scriptscript when already in a script) for the
/// duration of the recursion, so contained tokens compare against the smaller size.
fn pmml_scriptsize(doc: &PostDocument, node: &Node) -> NodeData {
  let old = CURRENT_STYLE.with(|s| {
    let o = s.get();
    s.set(o.script_step());
    o
  });
  let r = pmml(doc, node);
  CURRENT_STYLE.with(|s| s.set(old));
  r
}

/// A root's index, which MathML and TeX set in scriptscript style (latex.ltx `\root`), and the XML, as Perl
/// (`\sqrt`'s `OptionalInScriptStyle`, math_common.pool.ltxml:698), in script style.
fn pmml_root_index(doc: &PostDocument, node: &Node) -> NodeData {
  let xml = if style_scale() < 1.0 { 0.5 } else { 0.7 };
  sizes::scaled(0.5 / xml, || pmml_scriptsize(doc, node)).0
}

/// Convert node at smaller size (fraction numerator/denominator). Port of Perl
/// `pmml_smaller`: steps the style down one level for the duration of the recursion.
fn pmml_smaller(doc: &PostDocument, node: &Node) -> NodeData {
  let old = CURRENT_STYLE.with(|s| {
    let o = s.get();
    s.set(o.step_down());
    o
  });
  let r = pmml(doc, node);
  CURRENT_STYLE.with(|s| s.set(old));
  r
}

/// Infix operator: arg1 op arg2 op arg3 ...
///
/// Port of `pmml_infix`.
fn pmml_infix(doc: &PostDocument, op: &Node, args: &[Node]) -> NodeData {
  // `args` is matched UNFILTERED — XMath's `absent` placeholders keep their
  // slot. They exist to satisfy the content-arm contract (every binary
  // application has 2 operands), and it is tempting to drop them so no empty box
  // reaches the output — but the slot is the atom the operator is spaced against.
  //
  // Dropping the absent LHS of a continuation row (`& = RHS` in an `align`, whose
  // LHS is inherited from the row above) makes `<mo>=</mo>` the first child of its
  // `<mrow>`: MathJax spaces an operator by the TeX class of the atom before it, so
  // the `=` got no left space and the `=` column stopped lining up. That is issue
  // #312 — reported against 0.7.5-rc1 as "the alignment is all off around `=`".
  //
  // The slot must be an atom, too: `pmml_token` renders `absent` through `invisible_operand`
  // (an `<m:mphantom>` holding a U+2060 `<m:mi>`, an Ord), where an empty `mphantom`, which
  // has no TeX class in MathJax, left the `=` without its space (issue 991).
  // Perl's slot is an empty `<m:mi/>` (`MathML.pm:1475`). Task #264 proposed suppressing
  // the placeholder; that is what regressed #312, so it is closed in the other direction.
  match args {
    [] => pmml(doc, op),
    // One operand is rendered PREFIX. Port of Perl `pmml_infix` L632-635:
    // "Infix with 1 arg is presumably Prefix! (aka Operator)" — genuine unary
    // operators (`-21`, `+x`). Perl renders the operator via
    // `pmml_mo($op, role => 'OPERATOR')` when `$op` is an `ltx:XMTok`, which
    // selects the operator dictionary's PREFIX entry (e.g. `−` gets lspace 0,
    // not the infix ADDOP's 0.278em). WITHOUT this, a unary minus after a
    // relation (`a = -b`) reaches the spacewalk with infix ADDOP spacing on the
    // `−` and role ADDOP; the walk then wants no TeX space (Rel→Bin = 0) yet
    // sees 0.556em of dictionary spacing and zeroes BOTH `=`.rspace and
    // `−`.lspace, collapsing the gap (issue #535). A non-token (embellished)
    // operator renders normally, exactly as Perl's ternary does.
    [arg] => {
      let op_prefix = if name_is(op, "XMTok") {
        let mut prefix = in_box(op, || pmml_token_inner(doc, op, Some("OPERATOR")));
        // (`\quad-1`: `pmml`, which Perl too goes round here, attaches it; a negative one would narrow the fence before
        // the sign, or the sign, which alone in an `<mpadded>` is infix: row NEGSCRIPT)
        attach_source_padding(op, &mut prefix);
        for side in ["_lpadding", "_rpadding"] {
          if get_node_attr_f64(&prefix, side) < 0.0 {
            edges::take_edge_padding(&mut prefix, side);
          }
        }
        prefix
      } else {
        pmml(doc, op)
      };
      pmml_row(vec![op_prefix, pmml(doc, arg)])
    },
    // arg1 op arg2 op arg3 …
    [first, rest @ ..] => {
      let mut op_mml = pmml(doc, op);
      let mut items = vec![pmml(doc, first)];
      for (i, arg) in rest.iter().enumerate() {
        items.push(op_mml.clone());
        items.push(pmml(doc, arg));
        if i == 0
          && let NodeData::Element {
            attributes: Some(attributes), ..
          } = &mut op_mml
        {
          // One token stands for every operator; the space beside it is the first one's (`parser/absorbed.rs`). A space
          // within it is every copy's (`\mathbin{\;[\perp]\;}`, 1308.5858).
          for side in ["_lpadding", "_rpadding"] {
            attributes.remove(side);
          }
        }
      }
      pmml_row(items)
    },
  }
}

/// Big operator with possible limits.
///
/// Port of `pmml_summation`.
fn pmml_summation(doc: &PostDocument, op: &Node, args: &[Node]) -> NodeData {
  let op_mml = pmml(doc, op);
  // FUNCTION APPLICATION (⁡) only if the operator base is NOT an <m:mo> — Perl's
  // universal is_mo rule (MathML.pm Apply:?:?). Big operators ∑/∫/⋃/∏/lim all
  // render as <m:mo> (incl. scripted forms like ∑_i via munder), so they
  // juxtapose their body (∑a_i, ∫f) rather than emit ∑⁡a_i — matching Perl.
  let needs_apply = !op_base_is_mo(&op_mml);
  let mut items = vec![op_mml];
  if needs_apply {
    items.push(pmml_mo_str("\u{2061}")); // FUNCTION APPLICATION
  }
  for arg in args {
    items.push(pmml(doc, arg));
  }
  pmml_row(items)
}

/// Parenthesized/fenced expression.
///
/// Port of `pmml_parenthesize`.
fn pmml_parenthesize(doc: &PostDocument, op: &Node, args: &[Node]) -> NodeData {
  let mut items = vec![pmml(doc, op)];
  for arg in args {
    items.push(pmml(doc, arg));
  }
  pmml_row(items)
}

// ======================================================================
// Script handling
//
// Port of `pmml_script` + `pmml_script_decipher` + `pmml_script_multi_layout`.
// Handles complex sub/superscript positioning with pre/mid/post scripts.

/// Script pair: (sub, sup) where either can be None.
type ScriptPair = (Option<Node>, Option<Node>);

/// Full script handler: disentangles pre/mid/post scripts.
///
/// Port of `pmml_script`.
fn pmml_script_full(doc: &PostDocument, op: &Node, base: &Node, script: &Node) -> NodeData {
  let (inner_base, pre_scripts, mid_scripts, post_scripts, emb_right) =
    pmml_script_decipher(doc, op, base, script);

  // Perl `pmml_script` (L876-891) + `pmml_script_mid_layout` (L899-906):
  // the inner base converts under ITS recorded mathstyle (blocking a nested
  // m:mstyle from the token/apply paths), and when that style differs from
  // the context the whole script layout gets one m:mstyle displaystyle wrap
  // — mstyle doesn't nest well inside scripts.
  let ostyle = CURRENT_STYLE.with(|s| s.get());
  let bstyle = inner_base
    .get_attribute("mathstyle")
    .as_deref()
    .and_then(MathStyle::from_attr);
  if let Some(b) = bstyle {
    CURRENT_STYLE.with(|s| s.set(b));
    if b != ostyle {
      sizes::note_restyled();
    }
  }
  let base_mml = pmml(doc, &inner_base);
  CURRENT_STYLE.with(|s| s.set(ostyle));

  // Apply mid scripts (under/over)
  let base_mml = apply_mid_scripts(doc, base_mml, &mid_scripts, emb_right.as_ref());

  // Apply pre/post scripts
  let layout = apply_multi_scripts(doc, base_mml, &pre_scripts, &post_scripts);
  match bstyle {
    Some(b) if b != ostyle => NodeData::Element {
      tag:        "m:mstyle".to_string(),
      attributes: Some(HashMap::from_iter([(
        "displaystyle".to_string(),
        (if b == MathStyle::Display {
          "true"
        } else {
          "false"
        })
        .to_string(),
      )])),
      children:   vec![layout],
    },
    _ => layout,
  }
}

/// Decipher nested script applications into pre/mid/post groups.
///
/// Port of `pmml_script_decipher`.
fn pmml_script_decipher(
  doc: &PostDocument,
  op: &Node,
  base: &Node,
  script: &Node,
) -> (
  Node,
  Vec<ScriptPair>,
  Vec<ScriptPair>,
  Vec<ScriptPair>,
  Option<Node>,
) {
  let mut pre_scripts: Vec<ScriptPair> = Vec::new();
  let mut mid_scripts: Vec<ScriptPair> = Vec::new();
  let mut post_scripts: Vec<ScriptPair> = Vec::new();
  // Perl's `$emb_right` — the base's RIGHT embellishment, used to phantom-pad
  // the under/over scripts (L968, L1015-1017). Perl also declares `$emb_left`
  // but NEVER assigns it, so that half of `pmml_scriptsize_padded` is dead code
  // upstream and is deliberately not represented here.
  let mut emb_right: Option<Node> = None;
  let mut saw_mid = false;

  // Perl tracks the last level seen in each of the three groups, so that a
  // script at a DIFFERENT nesting level starts a new pair instead of filling the
  // free slot of the current one. Perl compares with `ne`, and the initials are
  // the number 0 — which stringifies to "0" and so matches a literal `post0`.
  let (mut pre_level, mut mid_level, mut post_level) =
    ("0".to_string(), "0".to_string(), "0".to_string());

  let (pos, level) = parse_scriptpos(op);
  let is_sub = op.get_attribute("role").unwrap_or_default().contains("SUB");

  // Place the first script.
  let pair = if is_sub {
    (Some(script.clone()), None)
  } else {
    (None, Some(script.clone()))
  };
  match pos {
    ScriptPos::Pre => {
      pre_scripts.push(pair);
      pre_level = level;
    },
    ScriptPos::Mid => {
      saw_mid = true;
      mid_scripts.push(pair);
      mid_level = level;
    },
    ScriptPos::Post => {
      post_scripts.push(pair);
      post_level = level;
    },
  }

  // Walk down through nested scripts on the base.
  let mut current_base = base.clone();
  loop {
    // Perl `$base = realize($base, 'presentation')` — note it ASSIGNS, so the
    // base ultimately returned is the realized one, and the realization follows
    // XMDual as well as XMRef.
    let Some(realized) = doc.realize_xm_node_branch(&current_base, XMBranch::Presentation) else {
      break;
    };
    current_base = realized;

    if !doc.is_qname(&current_base, "ltx:XMApp") {
      break;
    }

    let children = element_children(&current_base);
    if children.len() < 3 {
      break;
    }

    let xop = &children[0];
    if !doc.is_qname(xop, "ltx:XMTok") {
      break;
    }

    let xrole = xop.get_attribute("role").unwrap_or_default();
    let is_script_op = xrole.contains("SUPERSCRIPTOP") || xrole.contains("SUBSCRIPTOP");
    if !is_script_op {
      break;
    }

    let xbase = children[1].clone();
    let xscript = &children[2];
    let (xpos, xlevel) = parse_scriptpos(xop);
    let x_is_sub = xrole.contains("SUB");

    match xpos {
      // Prescripts accumulate outward-in, so Perl appends (`push`) and inspects
      // the LAST pair; mid and post scripts accumulate inward-out, so it
      // prepends (`unshift`) and inspects the FIRST.
      ScriptPos::Pre => place_script(
        &mut pre_scripts,
        &mut pre_level,
        xlevel,
        x_is_sub,
        xscript.clone(),
        false,
      ),
      ScriptPos::Mid => {
        saw_mid = true;
        place_script(
          &mut mid_scripts,
          &mut mid_level,
          xlevel,
          x_is_sub,
          xscript.clone(),
          true,
        );
      },
      ScriptPos::Post => {
        // Perl L1015-1017: a POST script found BELOW a mid (under/over) script is
        // not a script of the outer construct at all — it is an embellishment of
        // the base, e.g. the prime in `\mathop{X'}\limits_{p}^{q}`. Record it for
        // phantom padding and STOP the walk WITHOUT descending, so `current_base`
        // stays the embellished `Apply(post-sup, X, ')` and renders whole. Without
        // this the prime is treated as an outer postscript, which inverts the
        // nesting (`msup` outside `munderover` instead of in) and leaves the limits
        // uncentred over the primed base.
        if saw_mid {
          emb_right = Some(xscript.clone());
          break;
        }
        place_script(
          &mut post_scripts,
          &mut post_level,
          xlevel,
          x_is_sub,
          xscript.clone(),
          true,
        );
      },
    }

    current_base = xbase;
  }

  (
    current_base,
    pre_scripts,
    mid_scripts,
    post_scripts,
    emb_right,
  )
}

/// Where a script sits relative to its base — the keyword half of the
/// `scriptpos` attribute.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScriptPos {
  /// Before the base, as an `m:mmultiscripts` prescript.
  Pre,
  /// Under/over the base, as `m:munder`/`m:mover`/`m:munderover`.
  Mid,
  /// After the base — the default, and the only one `m:msub`/`m:msup` express.
  Post,
}

/// Split a `scriptpos` attribute into its position keyword and nesting level.
///
/// Port of Perl's
/// `($op->getAttribute('scriptpos') || 'post0') =~ /^(pre|mid|post)?(\d+)?$/`.
/// Both capture groups are optional, so a value with neither part (or one that
/// does not match at all, leaving both undef) yields no keyword — which Perl's
/// `$pos eq 'pre'` / `eq 'mid'` chain then falls through to post. The level is
/// compared with `ne` against the running level, never arithmetically, so it
/// stays a string here; a missing one is Perl's undef, i.e. `""`.
fn parse_scriptpos(op: &Node) -> (ScriptPos, String) {
  let raw = op
    .get_attribute("scriptpos")
    .unwrap_or_else(|| "post0".to_string());
  let (pos, rest) = if let Some(rest) = raw.strip_prefix("pre") {
    (ScriptPos::Pre, rest)
  } else if let Some(rest) = raw.strip_prefix("mid") {
    (ScriptPos::Mid, rest)
  } else if let Some(rest) = raw.strip_prefix("post") {
    (ScriptPos::Post, rest)
  } else {
    (ScriptPos::Post, raw.as_str())
  };
  // The regex is anchored, so a trailing remainder that is not all digits means
  // the whole match failed: no keyword and no level.
  if rest.is_empty() || rest.bytes().all(|b| b.is_ascii_digit()) {
    (pos, rest.to_string())
  } else {
    (ScriptPos::Post, String::new())
  }
}

/// Add one script to a pre/mid/post group, at the given nesting level.
///
/// Port of the shared shape of Perl `pmml_script_decipher` L1005-1020:
/// ```text
/// push/unshift(@list, [undef, undef]) if ($level ne $nl) || $list[END][$spos];
/// $list[END][$spos] = $xscript; $level = $nl;
/// ```
/// A script starts a NEW pair when it would collide with the current pair's
/// occupied slot **or** when it sits at a different nesting level — the latter
/// being what keeps `{x_a}^b` a two-pair `m:mmultiscripts` (the `b` rides to the
/// right of the whole `x_a` box) rather than collapsing to an `m:msubsup` that
/// stacks the two.
///
/// `at_front` selects Perl's `unshift`/`$list[0]` (mid and post, which
/// accumulate inward-out) over `push`/`$list[-1]` (pre).
///
/// One deliberate divergence: on an empty list Perl's pre arm evaluates
/// `$pres[-1][$spos]` as undef and, if the levels happen to match, then dies
/// assigning to `$pres[-1]`. Creating the pair is the obvious reading of the
/// intent, and cannot differ from Perl anywhere Perl does not simply crash.
fn place_script(
  list: &mut Vec<ScriptPair>,
  level: &mut String,
  new_level: String,
  is_sub: bool,
  script: Node,
  at_front: bool,
) {
  let slot_taken = |p: &ScriptPair| if is_sub { p.0.is_some() } else { p.1.is_some() };
  let current = if at_front { list.first() } else { list.last() };
  if current.is_none_or(slot_taken) || *level != new_level {
    if at_front {
      list.insert(0, (None, None));
    } else {
      list.push((None, None));
    }
  }
  let pair = if at_front {
    list.first_mut()
  } else {
    list.last_mut()
  }
  .expect("a pair was just ensured to exist");
  if is_sub {
    pair.0 = Some(script);
  } else {
    pair.1 = Some(script);
  }
  *level = new_level;
}

/// Apply mid scripts (under/over) to a base.
fn apply_mid_scripts(
  doc: &PostDocument,
  mut base: NodeData,
  mid_scripts: &[ScriptPair],
  emb_right: Option<&Node>,
) -> NodeData {
  for (sub_opt, sup_opt) in mid_scripts {
    let under = sub_opt
      .as_ref()
      .map(|s| pmml_scriptsize_padded(doc, s, emb_right));
    let over = sup_opt
      .as_ref()
      .map(|s| pmml_scriptsize_padded(doc, s, emb_right));

    base = match (under, over) {
      (Some(u), None) => NodeData::Element {
        tag:        "m:munder".to_string(),
        attributes: None,
        children:   vec![base, u],
      },
      (None, Some(o)) => NodeData::Element {
        tag:        "m:mover".to_string(),
        attributes: None,
        children:   vec![base, o],
      },
      (Some(u), Some(o)) => NodeData::Element {
        tag:        "m:munderover".to_string(),
        attributes: None,
        children:   vec![base, u, o],
      },
      (None, None) => base,
    };
  }
  base
}

/// An under/over script at scriptsize, padded by a phantom of the base's right
/// embellishment when there is one.
///
/// Port of `pmml_scriptsize_padded` (`MathML.pm` L925-934) — "This is to handle
/// primed sums, etc." An `\mathop{X'}\limits_{p}^{q}` centres its limits on the
/// whole `X′` box unless each limit is widened by an invisible copy of the `′`,
/// which shifts them back over the `X` itself.
///
/// Perl's `$emb_left` arm is NOT ported: `pmml_script_decipher` declares
/// `$emb_left` and never assigns it (L968 → L1022), so the left phantom is
/// unreachable upstream. Only the right embellishment can occur, so this takes a
/// single `emb_right`.
fn pmml_scriptsize_padded(doc: &PostDocument, script: &Node, emb_right: Option<&Node>) -> NodeData {
  let script_mml = pmml_scriptsize(doc, script);
  match emb_right {
    None => script_mml,
    Some(emb) => NodeData::Element {
      tag:        "m:mrow".to_string(),
      attributes: None,
      children:   vec![script_mml, NodeData::Element {
        tag:        "m:mphantom".to_string(),
        attributes: None,
        children:   vec![pmml_scriptsize(doc, emb)],
      }],
    },
  }
}

/// Apply pre/post scripts to a base.
///
/// Port of `pmml_script_multi_layout`.
fn apply_multi_scripts(
  doc: &PostDocument,
  base: NodeData,
  pre_scripts: &[ScriptPair],
  post_scripts: &[ScriptPair],
) -> NodeData {
  // An absent script slot is an empty `<m:mrow/>`, as Perl emits (`pmml_scriptsize`
  // of an undefined slot). MathML Core **removed** `<m:none/>`; an empty `m:mrow`
  // is the accepted placeholder for an omitted subtree, so this is both the
  // faithful and the standards-current choice.
  let none_mml = || NodeData::Element {
    tag:        "m:mrow".to_string(),
    attributes: None,
    children:   vec![],
  };

  if !pre_scripts.is_empty() {
    // mmultiscripts with prescripts
    let mut children = vec![base];
    for (sub_opt, sup_opt) in post_scripts {
      children.push(
        sub_opt
          .as_ref()
          .map(|s| pmml_scriptsize(doc, s))
          .unwrap_or_else(none_mml),
      );
      children.push(
        sup_opt
          .as_ref()
          .map(|s| pmml_scriptsize(doc, s))
          .unwrap_or_else(none_mml),
      );
    }
    children.push(NodeData::Element {
      tag:        "m:mprescripts".to_string(),
      attributes: None,
      children:   vec![],
    });
    for (sub_opt, sup_opt) in pre_scripts {
      children.push(
        sub_opt
          .as_ref()
          .map(|s| pmml_scriptsize(doc, s))
          .unwrap_or_else(none_mml),
      );
      children.push(
        sup_opt
          .as_ref()
          .map(|s| pmml_scriptsize(doc, s))
          .unwrap_or_else(none_mml),
      );
    }
    NodeData::Element {
      tag: "m:mmultiscripts".to_string(),
      attributes: None,
      children,
    }
  } else if post_scripts.len() > 1 {
    // mmultiscripts with multiple postscripts
    let mut children = vec![base];
    for (sub_opt, sup_opt) in post_scripts {
      children.push(
        sub_opt
          .as_ref()
          .map(|s| pmml_scriptsize(doc, s))
          .unwrap_or_else(none_mml),
      );
      children.push(
        sup_opt
          .as_ref()
          .map(|s| pmml_scriptsize(doc, s))
          .unwrap_or_else(none_mml),
      );
    }
    NodeData::Element {
      tag: "m:mmultiscripts".to_string(),
      attributes: None,
      children,
    }
  } else if post_scripts.is_empty() {
    base
  } else {
    // Single post script pair
    let (sub_opt, sup_opt) = &post_scripts[0];
    match (sub_opt, sup_opt) {
      (Some(sub_node), None) => NodeData::Element {
        tag:        "m:msub".to_string(),
        attributes: None,
        children:   vec![base, pmml_scriptsize(doc, sub_node)],
      },
      (None, Some(sup_node)) => NodeData::Element {
        tag:        "m:msup".to_string(),
        attributes: None,
        children:   vec![base, pmml_scriptsize(doc, sup_node)],
      },
      (Some(sub_node), Some(sup_node)) => NodeData::Element {
        tag:        "m:msubsup".to_string(),
        attributes: None,
        children:   vec![
          base,
          pmml_scriptsize(doc, sub_node),
          pmml_scriptsize(doc, sup_node),
        ],
      },
      (None, None) => base,
    }
  }
}

// ======================================================================
// Continued fractions
//
// Port of `do_cfrac`.

/// Handle continued fraction rendering.
///
/// Port of `Apply:?:continued-fraction` + `do_cfrac`.
fn pmml_cfrac(doc: &PostDocument, op: &Node, numer: &Node, denom: &Node) -> NodeData {
  // Perl registration (L1954-1960): only the `cfrac-inline` variant unrolls
  // via do_cfrac; display cfrac is a plain (recursively converted) mfrac.
  if op.with_attribute(c"name", |v| v == "cfrac-inline") == Some(true) {
    return pmml_row(do_cfrac(doc, numer, denom));
  }
  NodeData::Element {
    tag:        "m:mfrac".to_string(),
    attributes: None,
    children:   vec![pmml_smaller(doc, numer), pmml_smaller(doc, denom)],
  }
}

/// Port of Perl `do_cfrac` (L1930-1951): unroll an inline continued fraction —
/// when the denominator is a sum (or \cdots) its LAST summand is pulled up to
/// the top level (a trailing \cdots, a nested cfrac unrolled recursively, or
/// an invisible-times of \cdots and a factor), leaving the current fraction
/// with the trailing operator inside its denominator row.
fn do_cfrac(doc: &PostDocument, numer: &Node, denom: &Node) -> Vec<NodeData> {
  if doc.is_qname(denom, "ltx:XMApp") {
    let dchildren = element_children(denom);
    if dchildren.len() >= 2 {
      let denomop = &dchildren[0];
      let denomargs = &dchildren[1..];
      if denomop.with_attribute(c"role", |v| v == "ADDOP") == Some(true)
        || denomop.get_content() == "\u{22EF}"
      {
        let (rest, last) = denomargs.split_at(denomargs.len() - 1);
        let last = &last[0];
        if !rest.is_empty() {
          let curr = NodeData::Element {
            tag:        "m:mfrac".to_string(),
            attributes: None,
            children:   vec![pmml_smaller(doc, numer), NodeData::Element {
              tag:        "m:mrow".to_string(),
              attributes: None,
              children:   vec![
                if rest.len() > 1 {
                  pmml_infix(doc, denomop, rest)
                } else {
                  pmml_smaller(doc, &rest[0])
                },
                pmml_smaller(doc, denomop),
              ],
            }],
          };
          if last.get_content() == "\u{22EF}" {
            // Denominator ends with \cdots: bring the dots up to toplevel.
            return vec![curr, pmml_smaller(doc, last)];
          } else if doc.is_qname(last, "ltx:XMApp") {
            let lchildren = element_children(last);
            if lchildren.len() >= 2 {
              let lastop = &lchildren[0];
              let lastargs = &lchildren[1..];
              if lastop.with_attribute(c"meaning", |v| v == "continued-fraction") == Some(true)
                && lastargs.len() >= 2
              {
                // Denominator ends with a cfrac: unroll it to toplevel.
                let mut out = vec![curr];
                out.extend(do_cfrac(doc, &lastargs[0], &lastargs[1]));
                return out;
              } else if lastop.get_content() == "\u{2062}"
                && lastargs.len() == 2
                && lastargs[0].get_content() == "\u{22EF}"
              {
                // Denominator ends with (invisible-times of) \cdots · factor.
                return vec![
                  curr,
                  pmml_smaller(doc, &lastargs[0]),
                  pmml_smaller(doc, &lastargs[1]),
                ];
              }
            }
          }
        }
      }
    }
  }
  vec![NodeData::Element {
    tag:        "m:mfrac".to_string(),
    attributes: None,
    children:   vec![pmml_smaller(doc, numer), pmml_smaller(doc, denom)],
  }]
}

// ======================================================================
// Utility functions

/// Wrap nodes in an mrow (or return single node unwrapped).
/// Perl MathML.pm `Apply:?:?`: descend through script wrappers (msub/msup/…) to
/// the operator's base and report whether it renders as `<m:mo>`. A generic
/// application inserts FUNCTION APPLICATION (⁡) only when the base is NOT an
/// `<m:mo>`, so an OPERATOR/DIFFOP (∇, ∂) juxtaposes its argument while a
/// function identifier (`f`, `\sin`) gets the invisible apply char.
fn op_base_is_mo(node: &NodeData) -> bool {
  let mut cur = node;
  loop {
    let NodeData::Element { tag, children, .. } = cur else {
      return false;
    };
    if tag == "m:mo" {
      return true;
    }
    // Perl regex `^m:(?:msub|msup|munder|mover|mprescripts)` — a prefix match,
    // so it also covers msubsup/munderover; descend to the base (first child).
    // m:mstyle: the F7 mathstyle wrap (e.g. `\displaystyle\sum`) is transparent
    // embellishment too — Perl's summation never re-examines it (it never
    // emits ⁡ at all, L1796-1798).
    if matches!(
      tag.as_str(),
      "m:msub"
        | "m:msup"
        | "m:msubsup"
        | "m:munder"
        | "m:mover"
        | "m:munderover"
        | "m:mprescripts"
        | "m:mstyle"
    ) {
      match children.first() {
        Some(child) => cur = child,
        None => return false,
      }
    } else if tag == "m:mrow"
      && let [child] = children
        .iter()
        .filter(|c| !is_drawn_phantom(c))
        .collect::<Vec<_>>()[..]
    {
      // An operator beside an edge phantom (`\mathop{\vphantom{X}\sum}`, the parser's XMWrap dual) is still that
      // operator; before the phantom was drawn it was the bare `<mo>`.
      cur = child;
    } else {
      return false;
    }
  }
}

/// A phantom as presentation draws it: `<mphantom>`, or the `<mpadded>` of `\hphantom`/`\vphantom` around one.
fn is_drawn_phantom(node: &NodeData) -> bool {
  match node {
    NodeData::Element { tag, children, .. } => {
      tag == "m:mphantom"
        || (tag == "m:mpadded" && matches!(&children[..], [only] if is_drawn_phantom(only)))
    },
    _ => false,
  }
}

/// Port of Perl `filter_row` (L577-579): drop `_ignorable` items.
fn filter_row(items: Vec<NodeData>) -> Vec<NodeData> {
  items
    .into_iter()
    .filter(|i| {
      !matches!(i, NodeData::Element { attributes: Some(a), .. } if a.contains_key("_ignorable"))
    })
    .collect()
}

fn pmml_row(children: Vec<NodeData>) -> NodeData {
  // Perl `pmml_row` (L581-584) filters `_ignorable` items (zero-width hints).
  let children = filter_row(children);
  if children.len() == 1 {
    children.into_iter().next().unwrap()
  } else {
    NodeData::Element {
      tag: "m:mrow".to_string(),
      attributes: None,
      children,
    }
  }
}

/// Create an mo element from a string.
fn pmml_mo_str(text: &str) -> NodeData {
  NodeData::Element {
    tag:        "m:mo".to_string(),
    attributes: None,
    children:   vec![NodeData::Text(text.to_string())],
  }
}

/// Create a MathML error element.
fn pmml_error(msg: &str) -> NodeData {
  NodeData::Element {
    tag:        "m:merror".to_string(),
    attributes: None,
    children:   vec![NodeData::Element {
      tag:        "m:mtext".to_string(),
      attributes: None,
      children:   vec![NodeData::Text(msg.to_string())],
    }],
  }
}

/// Map a LaTeXML font name to a MathML mathvariant value.
///
/// Wrapper around `unicode::unicode_mathvariant` (full Perl parity).
/// Returns `Some(variant)` for recognized fonts, `None` only for empty input.
pub fn font_to_mathvariant(font: &str) -> Option<&'static str> {
  if font.is_empty() {
    return None;
  }
  Some(crate::unicode::unicode_mathvariant(font))
}

// ======================================================================
// TeX spacing adjustment
//
// Port of Perl's `adjust_spacing` / `space_walk` / `adjust_pair`.
// Walks adjacent pairs in mrow and adjusts lspace/rspace to match TeX spacing.

/// TeX spacing values: thin=3mu, med=4mu, thick=5mu (in em = mu/18)
const TEX_SPACING: [f64; 4] = [0.0, 0.167, 0.222, 0.2778];

/// Spacing epsilon — ignore differences below this (em)
pub(super) const SPACING_EPSILON: f64 = 0.01;

/// Don't complain if we can't adjust less than this (em) — Perl `$fudge`.
const SPACING_FUDGE: f64 = 0.3;

/// Map LaTeXML role to TeX atom type.
pub(super) fn role_to_atom_type(role: &str) -> &'static str {
  match role {
    "ATOM" | "UNKNOWN" | "ID" | "NUMBER" | "POSTFIX" | "FUNCTION" | "DIFFOP" | "SUPOP"
    | "ELIDEOP" => "Ord",
    "OPFUNCTION" | "TRIGFUNCTION" | "BIGOP" | "SUMOP" | "INTOP" | "LIMITOP" | "OPERATOR" => "Op",
    "ADDOP" | "MULOP" | "BINOP" | "APPLYOP" | "COMPOSEOP" => "Bin",
    "RELOP" | "METARELOP" | "MODIFIEROP" | "MODIFIER" | "ARROW" => "Rel",
    "OPEN" => "Open",
    "CLOSE" => "Close",
    "PUNCT" | "VERTBAR" | "PERIOD" => "Punct",
    "POSTSUBSCRIPT" | "POSTSUPERSCRIPT" | "FLOATSUPERSCRIPT" | "FLOATSUBSCRIPT" => "Inner",
    // An array is a `\vcenter`, which TeX spaces as an Ord (tex.web §761); Perl has Inner.
    "ARRAY" | "MIDDLE" => "Ord",
    _ => "Ord",
  }
}

/// Get TeX spacing code for a pair of atom types.
fn atompair_spacing(left: &str, right: &str) -> i32 {
  match (left, right) {
    ("Ord", "Op") | ("Op", "Ord") | ("Op", "Op") | ("Close", "Op") => 1,
    ("Ord", "Bin")
    | ("Bin", "Ord")
    | ("Bin", "Open")
    | ("Bin", "Inner")
    | ("Close", "Bin")
    | ("Inner", "Bin")
    | ("Bin", "Op") => -2,
    ("Ord", "Rel")
    | ("Rel", "Ord")
    | ("Op", "Rel")
    | ("Rel", "Open")
    | ("Rel", "Inner")
    | ("Close", "Rel")
    | ("Inner", "Rel")
    | ("Rel", "Op") => -3,
    ("Ord", "Inner")
    | ("Op", "Inner")
    | ("Close", "Inner")
    | ("Inner", "Inner")
    | ("Inner", "Open")
    | ("Punct", "Ord")
    | ("Punct", "Op")
    | ("Punct", "Rel")
    | ("Punct", "Open")
    | ("Punct", "Close")
    | ("Punct", "Punct")
    | ("Punct", "Inner")
    | ("Inner", "Ord")
    | ("Inner", "Punct") => -1,
    ("Inner", "Op") => 1,
    _ => 0,
  }
}

/// Map MathML tag to TeX atom type.
fn m_atom_type(tag: &str) -> Option<&'static str> {
  match tag {
    "m:mfrac" => Some("Ord"),
    "m:marray" => Some("Inner"),
    "m:mspace" => Some("Ord"),
    _ => None,
  }
}

/// Check if a MathML tag is an embellished operator container.
fn is_embellisher_tag(tag: &str) -> bool {
  matches!(
    tag,
    "m:msub" | "m:msup" | "m:msubsup" | "m:munder" | "m:mover" | "m:munderover"
  )
}

/// Check if a MathML tag is mrow-like.
fn is_mrow_like(tag: &str) -> bool {
  matches!(
    tag,
    "m:mrow" | "m:mpadded" | "m:msqrt" | "m:mstyle" | "m:merror" | "m:mphantom" | "m:mtd"
  )
}

/// Check if text is an invisible operator.
fn is_invisible_op(text: &str) -> bool {
  !text.is_empty()
    && text
      .chars()
      .all(|c| matches!(c, '\u{200B}' | '\u{2061}' | '\u{2062}' | '\u{2063}'))
}

/// Format em value. Port of Perl `fmt_em` (MathML.pm L1285):
/// `sprintf("%.3fem")` — trailing zeros are KEPT ("0.330em", "1.200em"),
/// matching Perl byte-for-byte; zero (Perl false-y) → "0em". (audit F4)
pub(super) fn fmt_em(val: f64) -> String {
  if val == 0.0 {
    "0em".to_string()
  } else {
    format!("{val:.3}em")
  }
}

/// Get role from a NodeData, following embellished operators.
fn get_node_role(node: &NodeData) -> String {
  match node {
    NodeData::Element { tag, attributes, children } => {
      if is_embellisher_tag(tag) {
        if let Some(base) = children.first() {
          return get_node_role(base);
        }
      }
      attributes
        .as_ref()
        .and_then(|a| a.get("_role"))
        .cloned()
        .unwrap_or_default()
    },
    _ => String::new(),
  }
}

pub(super) fn get_node_tag(node: &NodeData) -> &str {
  match node {
    NodeData::Element { tag, .. } => tag,
    _ => "",
  }
}

fn get_node_text(node: &NodeData) -> String {
  match node {
    NodeData::Text(t) => t.clone(),
    NodeData::Element { children, .. } => children.iter().map(get_node_text).collect(),
    _ => String::new(),
  }
}

/// An atom's box for the negative-space rewrap in `adjust_pair`: the text to measure in the math font, and the sp
/// declared by the svg, graphic or rule it holds: the box as the page draws it, not its labels' text (Perl
/// MathML.pm:1256 measures the first child's string: KNOWN_PERL_ERRORS #1446, OXIDIZED_DESIGN_DIVERGENCES #1296;
/// hep-th0208058, 2607.15091, 2312.16301, 1611.07444, 2108.10297).
fn atom_box_parts(node: &NodeData) -> (String, i64) {
  // An svg width and an imagewidth are CSS px (96 per inch, the width the page draws); a rule's is a TeX dimension.
  fn px_sp(v: &str) -> f64 { v.trim().parse::<f64>().unwrap_or(0.0) * 72.27 / 96.0 * 65536.0 }
  fn walk(node: &NodeData, text: &mut String, sp: &mut f64) {
    let NodeData::Element { tag, attributes, children } = node else {
      if let NodeData::Text(t) = node {
        text.push_str(t);
      }
      return;
    };
    let attr = |k: &str| attributes.as_ref().and_then(|a| a.get(k));
    if tag == "svg:svg" {
      // A pgf or xy svg is sized in em (pgfsys-latexml.def.ltxml:91-92): its px width is the viewBox's.
      let view_w = || crate::svg::view_box(attr("viewBox")?).map(|[_, _, w, _]| w.to_string());
      let w = attr("width")
        .filter(|w| w.trim().parse::<f64>().is_ok())
        .cloned()
        .or_else(view_w);
      // A picture under 1px wide is drawn 1px, its `margin-right` giving the rest back (svg.rs `process_svg`).
      let give_back = attr("style").and_then(|s| crate::svg::margin_right(s));
      *sp += w.map_or(0.0, |w| px_sp(&w)) + give_back.map_or(0.0, px_sp);
    } else if let Some(w) = attr("imagewidth") {
      *sp += px_sp(w);
    } else if tag == "ltx:rule" {
      let pt = attr("width").and_then(|w| w.trim().strip_suffix("pt")?.trim().parse::<f64>().ok());
      *sp += pt.unwrap_or(0.0) * 65536.0;
    } else {
      let is_elt = |i: usize| matches!(children.get(i), Some(NodeData::Element { .. }));
      for (i, child) in children.iter().enumerate() {
        // Collapsible whitespace beside markup (the serializer's indentation) adds no width.
        let collapsible =
          matches!(child, NodeData::Text(t) if t.bytes().all(|b| b.is_ascii_whitespace()));
        if !(collapsible && ((i > 0 && is_elt(i - 1)) || is_elt(i + 1))) {
          walk(child, text, sp);
        }
      }
    }
  }
  let (mut text, mut sp) = (String::new(), 0.0);
  walk(node, &mut text, &mut sp);
  (text, sp.round() as i64)
}

/// Check if all text in `node` consists only of invisible-op characters,
/// without allocating a concatenated String like `get_node_text` does.
/// Used by `adjust_spacing` where we only need the boolean answer.
fn is_node_text_invisible_op(node: &NodeData) -> bool {
  fn check(node: &NodeData, seen_any: &mut bool) -> bool {
    match node {
      NodeData::Text(t) => {
        if !t.is_empty() {
          *seen_any = true;
        }
        t.chars()
          .all(|c| matches!(c, '\u{200B}' | '\u{2061}'..='\u{2064}'))
      },
      NodeData::Element { children, .. } => children.iter().all(|c| check(c, seen_any)),
      _ => true,
    }
  }
  let mut seen_any = false;
  let ok = check(node, &mut seen_any);
  ok && seen_any
}

pub(super) fn set_node_attr(node: &mut NodeData, key: &str, value: &str) {
  if let NodeData::Element { attributes, .. } = node {
    let attrs = attributes.get_or_insert_with(HashMap::default);
    attrs.insert(key.to_string(), value.to_string());
  }
}

pub(super) fn get_node_attr(node: &NodeData, key: &str) -> Option<String> {
  match node {
    NodeData::Element { attributes, .. } => attributes.as_ref().and_then(|a| a.get(key)).cloned(),
    _ => None,
  }
}

pub(super) fn get_node_attr_f64(node: &NodeData, key: &str) -> f64 {
  match node {
    NodeData::Element { attributes, .. } => attributes
      .as_ref()
      .and_then(|a| a.get(key))
      .and_then(|v| v.strip_suffix("em"))
      .and_then(|v| v.parse::<f64>().ok())
      .unwrap_or(0.0),
    _ => 0.0,
  }
}

/// Perl `%tag_arg_pattern` (MathML.pm L1084-1088): how a tag participates in
/// the spacing walk.
#[derive(PartialEq, Clone, Copy)]
enum WalkType {
  Atom,
  Mrow,
  Other,
}
fn walk_type(tag: &str) -> WalkType {
  match tag {
    "m:mi" | "m:mo" | "m:mn" | "m:ms" | "m:mtext" => WalkType::Atom,
    "m:mrow" | "m:mpadded" | "m:msqrt" | "m:mstyle" | "m:merror" | "m:mphantom" | "m:mtd" => {
      WalkType::Mrow
    },
    _ => WalkType::Other,
  }
}

/// A row, by its tag or an inferred one (MathML Core §3.3.1), not a slot.
pub(super) fn is_row(tag: &str) -> bool { walk_type(tag) == WalkType::Mrow }

/// Resolve a child-index path from the walk root. The walk mutates only
/// attributes and rewraps nodes in place (sibling indices stay stable), so
/// queued paths never dangle.
pub(super) fn node_at<'a>(root: &'a NodeData, path: &[usize]) -> &'a NodeData {
  let mut cur = root;
  for &i in path {
    match cur {
      NodeData::Element { children, .. } => cur = &children[i],
      _ => unreachable!("spacewalk path into non-element"),
    }
  }
  cur
}

pub(super) fn node_at_mut<'a>(root: &'a mut NodeData, path: &[usize]) -> &'a mut NodeData {
  let mut cur = root;
  for &i in path {
    match cur {
      NodeData::Element { children, .. } => cur = &mut children[i],
      _ => unreachable!("spacewalk path into non-element"),
    }
  }
  cur
}

pub(super) fn child_path(path: &[usize], i: usize) -> Vec<usize> {
  let mut p = path.to_vec();
  p.push(i);
  p
}

/// Descend through embellished operators (scripts) to the inner operator,
/// for role/opdict-spacing reads (Perl adjust_pair L1225-1227).
pub(super) fn descend_embellishers(root: &NodeData, mut path: Vec<usize>) -> Vec<usize> {
  loop {
    match node_at(root, &path) {
      NodeData::Element { tag, children, .. }
        if is_embellisher_tag(tag) && !children.is_empty() =>
      {
        path.push(0);
      },
      _ => return path,
    }
  }
}

/// Walk the MathML tree and adjust spacing. Port of Perl `adjust_spacing` /
/// `space_walk` (MathML.pm L1079-1133): resolves the difference between
/// TeX's inter-atom spacing and MathML's operator-dictionary spacing.
pub fn adjust_spacing(node: &mut NodeData) { list_walk(node, vec![Vec::new()]); }

/// Walks the lists `path` holds: a row is one, and each slot of another element, which Perl's `space_walk` entered without
/// looking at the item it holds.
fn space_walk(root: &mut NodeData, path: Vec<usize>) {
  let (wt, nch) = match node_at(root, &path) {
    NodeData::Element { tag, children, .. } => (walk_type(tag), children.len()),
    _ => return,
  };
  let nodes = (0..nch).map(|i| child_path(&path, i));
  match wt {
    WalkType::Atom => {},
    WalkType::Other => nodes.for_each(|slot| list_walk(root, vec![slot])),
    WalkType::Mrow => list_walk(root, nodes.collect()),
  }
}

/// Port of Perl `space_walk`: pairs VISUALLY adjacent items by unwinding
/// nested mrows into the pair stream, streaming script bases (TeX attaches
/// scripts without affecting inter-atom spacing) while recursing on the
/// scripts themselves, and carrying invisible operators between a pair as
/// the preferred place to materialize an adjustment. `nodes` are the list's, siblings.
pub(super) fn list_walk(root: &mut NodeData, nodes: Vec<Vec<usize>>) {
  let depth = nodes.first().map_or(0, Vec::len);
  let mut queue = std::collections::VecDeque::from(nodes);
  // The visually adjacent atoms, each with the invisible operator before it. The first is unwrapped like the
  // others (Perl keeps its script whole, L1105-1108).
  let mut items: Vec<(Option<Vec<usize>>, Vec<usize>)> = Vec::new();
  while let Some(popped) = queue.pop_front() {
    let mut next = popped;
    // Save an invisible operator as the potential target for lspace
    // (Perl L1111-1114).
    let mut invisop: Option<Vec<usize>> = None;
    {
      let n = node_at(root, &next);
      if get_node_tag(n) == "m:mo" && is_node_text_invisible_op(n) {
        invisop = Some(next);
        match queue.pop_front() {
          Some(p) => next = p,
          None => break,
        }
      }
    }
    enum Kind {
      Mrow(usize),
      Nucleus,
      Script(usize),
      Plain,
    }
    let kind = match node_at(root, &next) {
      NodeData::Element { tag, children, .. } => {
        if edges::is_noad_of_a_list(node_at(root, &next)) {
          Kind::Nucleus
        } else if tag == "m:mrow" {
          Kind::Mrow(children.len())
        } else if !children.is_empty() && is_script_tag(tag) {
          // A CHILDLESS script element (malformed input) is treated as
          // Plain — streaming its base would index children[0] (Perl's
          // undef-shift exits silently).
          Kind::Script(children.len())
        } else {
          Kind::Plain
        }
      },
      _ => Kind::Plain,
    };
    match kind {
      Kind::Mrow(n) => {
        // Unwrap into the stream; the invisible op goes back in front.
        hand_padding_to_edges(root, &next, n);
        for i in (0..n).rev() {
          queue.push_front(child_path(&next, i));
        }
        if let Some(iv) = invisop {
          queue.push_front(iv);
        }
        continue;
      },
      Kind::Nucleus => {
        edges::walk_nucleus(root, &next);
        items.push((invisop, next));
        continue;
      },
      Kind::Script(n) => {
        // Stream the base; recurse on the scripts (Perl L1121-1128).
        for i in 1..n {
          list_walk(root, vec![child_path(&next, i)]);
        }
        edges::note_nucleus_edges(root, &next);
        hand_padding_to_edges(root, &next, 1);
        let base = child_path(&next, 0);
        if matches!(node_at(root, &base), NodeData::Element { tag, children, .. } if tag == "m:mrow" && children.is_empty())
        {
          // An absent base is an Ord in TeX's list (`{}_5\times S`, hep-th0402149 `AdS$_3\times S^2$`).
          items.push((invisop, base));
          continue;
        }
        queue.push_front(base);
        if let Some(iv) = invisop {
          queue.push_front(iv);
        }
        continue;
      },
      Kind::Plain => {},
    }
    space_walk(root, next.clone());
    items.push((invisop, next));
  }
  let absent_end = drop_absent_operands(root, &mut items);
  let (Some((_, first)), Some((_, last))) = (items.first(), items.last()) else {
    return;
  };
  let edge_padding = edges::edge_padding(root, first, last);
  let nucleus_spaced = [first, last].map(|item| edges::has_noted_space(node_at(root, item)));
  if items.len() > 1 {
    space_pairs(root, &items);
  }
  edges::note_edges(root, [first, last], depth, edge_padding);
  // (an `mspace` is glue, no noad)
  let mut noads =
    (0..items.len()).filter(|&i| get_node_tag(node_at(root, &items[i].1)) != "m:mspace");
  let Some(first) = noads.next() else {
    return;
  };
  let last = noads.next_back().unwrap_or(first);
  let beside = [
    first > 0 || edge_padding[0] > SPACING_EPSILON || nucleus_spaced[0],
    !edges::stands_for_next_cell(root, &items[last].1, depth)
      && (last + 1 < items.len()
        || edge_padding[1] > SPACING_EPSILON
        || absent_end
        || nucleus_spaced[1]),
  ];
  edges::close_ends(root, [&items[first].1, &items[last].1], depth, beside);
}

/// An absent operand stands for the `{}` amsmath sets before an operator; after one TeX has no noad (`R=&`, `(a<)`), so it
/// is no item, and what is written there is the operator's. Says whether one stood last.
fn drop_absent_operands(
  root: &mut NodeData,
  items: &mut Vec<(Option<Vec<usize>>, Vec<usize>)>,
) -> bool {
  let mut last = false;
  for i in (1..items.len()).rev() {
    if get_node_role(node_at(root, &items[i].1)) != ABSENT
      || (items.get(i + 1))
        .is_some_and(|(_, next)| matches!(item_atom_type(root, next), "Bin" | "Rel"))
    {
      continue;
    }
    last |= i + 1 == items.len();
    let (_, absent) = items.remove(i);
    let width = edges::take_edge_padding(node_at_mut(root, &absent), "_rpadding");
    if width != 0.0 {
      let operator = node_at_mut(root, &items[i - 1].1);
      let own = get_node_attr_f64(operator, "_rpadding");
      set_node_attr(operator, "_rpadding", &fmt_em(own + width));
    }
  }
  last
}

/// Sets the space between each two of a list's items.
fn space_pairs(root: &mut NodeData, items: &[(Option<Vec<usize>>, Vec<usize>)]) {
  let (roles, classes) = tex_atom_types(root, items);
  let converted = |i: usize| roles[i] == "Bin" && classes[i] == "Ord";
  // A Bin TeX made an Ord (`a+-b`'s `−`, `a+b+`) is tight where Core spaces it: a later child by its infix
  // entry, as postfix `+`/`−` have none (§3.2.4.2); a first child is prefix, 0 already (issue 824).
  for (i, (_, path)) in items.iter().enumerate().skip(1) {
    let inner = descend_embellishers(root, path.clone());
    let node = node_at(root, &inner);
    if converted(i)
      && get_node_tag(node) == "m:mo"
      && get_node_attr_f64(node, "_lspace") + get_node_attr_f64(node, "_rspace") > SPACING_EPSILON
    {
      let sign = node_at_mut(root, &inner);
      for key in ["lspace", "rspace", "_lspace", "_rspace"] {
        set_node_attr(sign, key, "0em");
      }
    }
  }
  // The pairs of a converted atom or of an absent base (the one `mrow` left) read TeX's classes (`|⊥⟩`, 2405.12855,
  // and `\|\cdot\|_1`: a bar is an Ord); the others the role table.
  let absent = |i: usize| {
    let node = node_at(root, &items[i].1);
    get_node_tag(node) == "m:mrow" && !edges::is_noad_of_a_list(node)
  };
  let by_class: Vec<bool> = (0..items.len())
    .map(|i| converted(i) || absent(i))
    .collect();
  for (i, (invisop, next)) in items.iter().enumerate().skip(1) {
    let prev = &items[i - 1].1;
    let types = if by_class[i - 1] || by_class[i] {
      &classes
    } else {
      &roles
    };
    adjust_pair(root, prev, next, invisop.as_deref(), types[i - 1], types[i]);
  }
}

/// A script element, whose base stands in its row; a prefix match like Perl's covers `msubsup` and `munderover`.
pub(super) fn is_script_tag(tag: &str) -> bool {
  ["m:msup", "m:msub", "m:munder", "m:mover", "m:mmultiscripts"]
    .iter()
    .any(|script| tag.starts_with(script))
}

/// Is the item the base of a script, or the end of a row that is one?
fn is_script_base(root: &NodeData, item: &[usize]) -> bool {
  let Some((&index, around)) = item.split_last() else {
    return false;
  };
  match node_at(root, around) {
    NodeData::Element { tag, .. } if is_script_tag(tag) => index == 0,
    NodeData::Element { tag, children, .. } => {
      tag == "m:mrow" && index + 1 == children.len() && is_script_base(root, around)
    },
    _ => false,
  }
}

/// Hands the author's space beside an unwrapped row, or a script whose base is streamed, to the atoms at its edges (its
/// first `n` children): Perl's walk forgets it, `a_i\,b_i\,c_i` keeps the first space only (KNOWN_PERL_ERRORS #1619).
fn hand_padding_to_edges(root: &mut NodeData, path: &[usize], n: usize) {
  let Some(last) = n.checked_sub(1) else { return };
  for (side, child) in [("_lpadding", 0), ("_rpadding", last)] {
    let width = get_node_attr_f64(node_at(root, path), side);
    if width != 0.0 {
      let edge = node_at_mut(root, &child_path(path, child));
      let sum = width + get_node_attr_f64(edge, side);
      set_node_attr(edge, side, &fmt_em(sum));
    }
  }
}

/// Does an operator stand in the item's own row?
fn holds_operator(node: &NodeData) -> bool {
  match node {
    NodeData::Element { tag, .. } if tag == "m:mo" => true,
    NodeData::Element { tag, children, .. } if is_script_tag(tag) => {
      children.first().is_some_and(holds_operator)
    },
    NodeData::Element { tag, children, .. } => {
      matches!(tag.as_str(), "m:mrow" | "m:mpadded" | "m:mstyle")
        && children.iter().any(holds_operator)
    },
    _ => false,
  }
}

/// Is it the [`invisible_operand`], which stands for one that is not there?
fn is_invisible_operand(node: &NodeData) -> bool {
  get_node_tag(node) == "m:mphantom" && get_node_text(node) == INVISIBLE_OPERAND_TEXT
}

/// Does the item say `rpadding="0pt"`: it has the space in its own text and no other?
fn states_no_space(node: &NodeData) -> bool {
  get_node_attr(node, "_rpadding").is_some() && get_node_attr_f64(node, "_rpadding") == 0.0
}

/// An Ord in TeX (class 0) that the role table reads as an Op.
pub(super) fn is_ord_glyph(node: &NodeData) -> bool {
  matches!(get_node_text(node).as_str(), "∇" | "∀" | "∃" | "∄" | "¬")
}

/// The TeX atom type of a walk item, by its tag or its (embellished) operator's role (Perl adjust_pair L1229-1230).
/// A Core-K glyph in a Bin role (`/` MULOP, also siunitx's `m/s`) is TeX's Ord (issue 789); a kept Rel or Punct (`\mathrel{/}`,
/// `\mathpunct{/}`) spaces by its class over the forced zero (revMML2).
fn item_atom_type(root: &NodeData, path: &[usize]) -> &'static str {
  if edges::is_noad_of_a_list(node_at(root, path)) {
    let role = get_node_attr(node_at(root, path), "_role");
    return role_to_atom_type(role.as_deref().unwrap_or("ATOM"));
  }
  let inner = descend_embellishers(root, path.to_vec());
  let node = node_at(root, &inner);
  let tag = get_node_tag(node);
  let role = get_node_attr(node, "_role").unwrap_or_else(|| "ATOM".to_string());
  // With a script, `∇_μ A`; the bare ones follow their role still (row MML729).
  if is_script_base(root, path) && is_ord_glyph(node) {
    return "Ord";
  }
  // Text that begins with its own space is spaced already: siunitx's `\,` of `15\,m`, its ` to ` (2603.08366). A plain
  // space there is layout before a box, which no browser shows.
  let text = get_node_text(node);
  if tag == "m:mtext" && text.starts_with(|c: char| c.is_whitespace() && !c.is_ascii()) {
    return "Ord";
  }
  m_atom_type(tag).unwrap_or_else(|| match role_to_atom_type(&role) {
    "Bin" if is_core_k_glyph(&text, &role) => "Ord",
    // (siunitx's separators, `, `, ` to `: compounds.rs)
    "Punct" if tag == "m:mtext" && states_no_space(node_at(root, path)) => "Ord",
    class => class,
  })
}

/// The items' atom types after TeX's pass over the list (tex.web §728-729): a Bin first, after a Bin, Op, Rel,
/// Open or Punct, before a Rel, Close or Punct, or last is an Ord. An `mspace` is glue there, not an atom. The pass
/// reads `∇`, `|`, `‖` and `.` as TeX does, Ords (class 0), not as the role table's Op and Punct. Returns the role
/// table's types and the classes after the pass.
fn tex_atom_types(
  root: &NodeData,
  items: &[(Option<Vec<usize>>, Vec<usize>)],
) -> (Vec<&'static str>, Vec<&'static str>) {
  let roles: Vec<&'static str> = items.iter().map(|(_, p)| item_atom_type(root, p)).collect();
  let mut types: Vec<&'static str> = items
    .iter()
    .zip(&roles)
    .map(|((_, p), &ty)| {
      let inner = descend_embellishers(root, p.clone());
      match get_node_attr(node_at(root, &inner), "_role").as_deref() {
        Some("OPERATOR" | "VERTBAR" | "PERIOD") => "Ord",
        _ => ty,
      }
    })
    .collect();
  let mut r: Option<usize> = None; // the previous noad; none acts as TeX's initial `op_noad`
  for (i, (_, path)) in items.iter().enumerate() {
    if get_node_tag(node_at(root, path)) == "m:mspace" {
      continue;
    }
    let r_type = r.map_or("Op", |j| types[j]);
    match (types[i], r) {
      ("Bin", _) if matches!(r_type, "Bin" | "Op" | "Rel" | "Open" | "Punct") => types[i] = "Ord",
      ("Rel" | "Close" | "Punct", Some(j)) if r_type == "Bin" => types[j] = "Ord",
      _ => {},
    }
    r = Some(i);
  }
  if let Some(j) = r.filter(|&j| types[j] == "Bin") {
    types[j] = "Ord";
  }
  (roles, types)
}

/// Adjust the spacing between a visually adjacent pair. Port of Perl
/// `adjust_pair` (MathML.pm L1220-1284), all branches.
fn adjust_pair(
  root: &mut NodeData,
  prev: &[usize],
  next: &[usize],
  invisop: Option<&[usize]>,
  prev_type: &str,
  next_type: &str,
) {
  let iprev = descend_embellishers(root, prev.to_vec());
  let inext = descend_embellishers(root, next.to_vec());

  // Author spacing (in em) reads from the OUTER pair; role/opdict spacing
  // from the inner (possibly embellished) operator.
  let prev_req_right = get_node_attr_f64(node_at(root, prev), "_rpadding");
  let next_req_left = get_node_attr_f64(node_at(root, next), "_lpadding");
  let prev_dict_right = get_node_attr_f64(node_at(root, &iprev), "_rspace");
  let next_dict_left = get_node_attr_f64(node_at(root, &inext), "_lspace");
  let tex_code = atompair_spacing(prev_type, next_type);
  let tex_space = TEX_SPACING[tex_code.unsigned_abs() as usize];
  let target = prev_req_right + next_req_left + tex_space;
  let default = prev_dict_right + next_dict_left;
  if (target - default).abs() <= SPACING_EPSILON {
    return;
  }

  let prev_tag = get_node_tag(node_at(root, prev)).to_string();
  let next_tag = get_node_tag(node_at(root, next)).to_string();
  // In MathML Core neither mspace nor mpadded may have negative width, and
  // relative +/- widths are unsupported — so a NEGATIVE target rewraps prev
  // in an m:mpadded with an ADJUSTED absolute width (Perl L1252-1260,
  // compute_size L1135-1145: atoms only, string metrics of the default math
  // font, with the ridiculous-but-Perl minimum-10pt hack for mathscript); a
  // picture, graphic or rule counts its declared width (`atom_box_parts`).
  if target < 0.0 && is_script_base(root, prev) {
    // Narrower, the base of a script would pull the script onto itself (`f_i\!\left(x\right)`), and a tall fence with
    // one (`\left(…\right)^2\!c`) no longer stretch: an operator gives up its own space, no more (`\sum_t\!\!f`).
    for (item, tag, own, side) in [
      (prev, prev_tag, prev_dict_right, "rspace"),
      (next, next_tag, next_dict_left, "lspace"),
    ] {
      if tag == "m:mo" && own > SPACING_EPSILON {
        set_node_attr(node_at_mut(root, item), side, "0em");
      }
    }
  } else if target < 0.0 {
    let sizeable = match node_at(root, prev) {
      NodeData::Element { tag, attributes, .. } if walk_type(tag) == WalkType::Atom => Some(
        attributes
          .as_ref()
          .and_then(|a| a.get("class"))
          .cloned()
          .unwrap_or_default(),
      ),
      _ => None,
    };
    if let Some(class) = sizeable {
      let (text, declared_sp) = atom_box_parts(node_at(root, prev));
      let font = latexml_core::common::font::Font::math_default();
      let (w, _h, _d) = font.compute_string_size(&text, Default::default());
      let mut w_sp = w.0 + declared_sp;
      // Perl L1140-1141: minimum of 10pt for mathscript — Dimension(10*65535)
      // (Perl's constant, one sp shy of 10pt), applied regardless of width
      // (Perl's $w is an always-truthy Dimension object).
      if class.contains("mathscript") {
        w_sp = w_sp.max(10 * 65535);
      }
      let mut reqw = (w_sp as f64 / 65536.0) / 10.0 + target;
      if reqw < 0.0 {
        reqw = 0.0;
      }
      let slot = node_at_mut(root, prev);
      let old = std::mem::replace(slot, NodeData::Text(String::new()));
      *slot = NodeData::Element {
        tag:        "m:mpadded".to_string(),
        attributes: Some(HashMap::from_iter([("width".to_string(), fmt_em(reqw))])),
        children:   vec![old],
      };
    }
  } else if prev_tag == "m:mspace" || next_tag == "m:mspace" {
    // Merge into the mspace's existing width (Perl L1261-1262).
    let target_path = if prev_tag == "m:mspace" { prev } else { next };
    let n = node_at_mut(root, target_path);
    let old_w = match n {
      NodeData::Element { attributes, .. } => attributes
        .as_ref()
        .and_then(|a| a.get("width"))
        .map(|w| super::get_xm_hint_spacing(w))
        .unwrap_or(0.0),
      _ => 0.0,
    };
    set_node_attr(n, "width", &fmt_em(target + old_w));
  } else if let Some(iv) = invisop {
    set_node_attr(node_at_mut(root, iv), "lspace", &fmt_em(target));
  } else if prev_tag == "m:mo" && next_tag == "m:mo" {
    // BOTH are mo: account for each one's dictionary spacing (Perl L1264-1275).
    let p = prev_dict_right;
    let n = next_dict_left;
    let rem = target - n;
    if rem >= 0.0 {
      let v = if rem > SPACING_EPSILON { rem } else { 0.0 };
      set_node_attr(node_at_mut(root, prev), "rspace", &fmt_em(v));
    } else {
      let rem = target - p;
      if rem >= 0.0 {
        let v = if rem > SPACING_EPSILON { rem } else { 0.0 };
        set_node_attr(node_at_mut(root, next), "lspace", &fmt_em(v));
      } else {
        // Split the difference; Perl concatenates the raw number here
        // (`$rem . 'em'`), NOT fmt_em.
        let rem = target / 2.0;
        if rem != p {
          set_node_attr(
            node_at_mut(root, prev),
            "rspace",
            &format!("{}em", perl_g15(rem)),
          );
        }
        if rem != n {
          set_node_attr(
            node_at_mut(root, next),
            "lspace",
            &format!("{}em", perl_g15(rem)),
          );
        }
      }
    }
  } else if prev_tag == "m:mo" {
    set_node_attr(node_at_mut(root, prev), "rspace", &fmt_em(target));
  } else if next_tag == "m:mo" {
    set_node_attr(node_at_mut(root, next), "lspace", &fmt_em(target));
  } else if let own = [prev, next]
    .map(|item| node_at(root, item))
    .iter()
    .any(|item| {
      holds_operator(item) && !edges::is_noad_of_a_list(item) || is_invisible_operand(item)
    })
    && let space = target - default - if own { tex_space } else { 0.0 }
    && space > SPACING_EPSILON
  {
    // Neither side has an `lspace` or `rspace`: an `m:mspace`, after the scripts and rows that end with `prev`. (An
    // operator in a raised row sets the space of its class itself: `a\raisebox{1pt}{$=\phantom{x}$}b`; TeX has no
    // operand, so no pair, where ours stands for an absent one.)
    let outer = edges::outermost(root, prev, edges::SPACE_AFTER, 0);
    set_node_attr(node_at_mut(root, outer), edges::SPACE_AFTER, &fmt_em(space));
  } else if (target - default).abs() > SPACING_FUDGE {
    Info!(
      "ignored",
      "spacing",
      &format!("No place to set spacing to {target} (default {default})")
    );
  }
}

/// Clean up internal _role/_lspace/_rspace attributes before serialization.
pub fn clean_internal_attrs(node: &mut NodeData) { clean_attrs(node, true); }

fn clean_spacing_attrs(node: &mut NodeData) { clean_attrs(node, false); }

fn clean_attrs(node: &mut NodeData, with_sizes: bool) {
  if let NodeData::Element { attributes, children, .. } = node {
    if let Some(attrs) = attributes {
      attrs.remove("_role");
      attrs.remove("_lspace");
      attrs.remove("_rspace");
      attrs.remove("_largeop");
      attrs.remove("_lpadding");
      attrs.remove("_rpadding");
      attrs.remove("_ignorable");
      attrs.remove(edges::NEXT_CELL_SPACED);
      if with_sizes {
        sizes::clean(attrs);
      }
      if attrs.is_empty() {
        *attributes = None;
      }
    }
    for child in children {
      clean_attrs(child, with_sizes);
    }
  }
}

#[cfg(test)]
mod tests {
  use rustc_hash::FxHashMap as HashMap;

  use super::*;

  #[test]
  fn math_style_step_down_monotone_saturates_at_scriptscript() {
    assert_eq!(MathStyle::Display.step_down(), MathStyle::Text);
    assert_eq!(MathStyle::Text.step_down(), MathStyle::Script);
    assert_eq!(MathStyle::Script.step_down(), MathStyle::ScriptScript);
    assert_eq!(MathStyle::ScriptScript.step_down(), MathStyle::ScriptScript);
  }

  #[test]
  fn math_style_script_step_collapses_display_and_text() {
    assert_eq!(MathStyle::Display.script_step(), MathStyle::Script);
    assert_eq!(MathStyle::Text.script_step(), MathStyle::Script);
    assert_eq!(MathStyle::Script.script_step(), MathStyle::ScriptScript);
    assert_eq!(
      MathStyle::ScriptScript.script_step(),
      MathStyle::ScriptScript
    );
  }

  #[test]
  fn math_style_size_percent_matches_tex_tradition() {
    assert_eq!(MathStyle::Display.size_percent(), "100%");
    assert_eq!(MathStyle::Text.size_percent(), "100%");
    assert_eq!(MathStyle::Script.size_percent(), "70%");
    assert_eq!(MathStyle::ScriptScript.size_percent(), "50%");
  }

  #[test]
  fn invisible_times_roundtrip() {
    set_invisible_times(false);
    assert!(!get_invisible_times());
    set_invisible_times(true);
    assert!(get_invisible_times());
  }

  #[test]
  fn embellishing_role_matches_canonical_set() {
    for r in [
      "SUPERSCRIPTOP",
      "SUBSCRIPTOP",
      "OVERACCENT",
      "UNDERACCENT",
      "MODIFIER",
      "MODIFIEROP",
    ] {
      assert!(is_embellishing_role(r), "{} should embellish", r);
    }
  }

  /// `merge_class` joins by token: one the result already has is not repeated (`ltx_markedasmath` twice in the
  /// audit's pages), new ones follow in order, an empty or absent class takes the new one whole.
  #[test]
  fn merge_class_repeats_no_token() {
    let merged = |own: Option<&str>, class: &str| {
      let mut attributes = HashMap::default();
      if let Some(own) = own {
        attributes.insert("class".to_string(), own.to_string());
      }
      let mut node = NodeData::Element {
        tag:        "m:mtext".to_string(),
        attributes: Some(attributes),
        children:   Vec::new(),
      };
      merge_class(&mut node, class.to_string());
      match node {
        NodeData::Element { attributes, .. } => attributes.unwrap()["class"].clone(),
        _ => unreachable!(),
      }
    };
    assert_eq!(merged(Some("a b"), "b"), "a b");
    assert_eq!(merged(Some("a b"), "b c a d"), "a b c d");
    assert_eq!(merged(Some("a"), "a"), "a");
    assert_eq!(merged(Some("a"), "b"), "a b");
    assert_eq!(merged(Some(""), "b c"), "b c");
    assert_eq!(merged(None, "b c"), "b c");
  }

  #[test]
  fn embellishing_role_rejects_others() {
    for r in ["ADDOP", "MULOP", "ATOM", "UNKNOWN", ""] {
      assert!(!is_embellishing_role(r), "{} should not embellish", r);
    }
  }

  #[test]
  fn default_token_content_maps_invisible_chars() {
    assert_eq!(default_token_content("MULOP"), Some("\u{2062}"));
    assert_eq!(default_token_content("ADDOP"), Some("\u{2064}"));
    assert_eq!(default_token_content("PUNCT"), Some("\u{2063}"));
  }

  #[test]
  fn default_token_content_none_for_other_roles() {
    assert_eq!(default_token_content("ATOM"), None);
    assert_eq!(default_token_content(""), None);
    assert_eq!(default_token_content("RELOP"), None);
  }

  #[test]
  fn clean_internal_attrs_removes_underscore_attrs() {
    let mut node = NodeData::Element {
      tag:        "mrow".to_string(),
      attributes: Some(HashMap::from_iter([
        ("_role".to_string(), "MULOP".to_string()),
        ("_lspace".to_string(), "4".to_string()),
        ("keep".to_string(), "yes".to_string()),
      ])),
      children:   vec![],
    };
    clean_internal_attrs(&mut node);
    if let NodeData::Element { attributes, .. } = &node {
      let attrs = attributes
        .as_ref()
        .expect("still has the non-internal attr");
      assert_eq!(attrs.len(), 1);
      assert_eq!(attrs.get("keep").map(String::as_str), Some("yes"));
    } else {
      panic!("expected element");
    }
  }

  #[test]
  fn clean_internal_attrs_unsets_attributes_when_empty() {
    let mut node = NodeData::Element {
      tag:        "mrow".to_string(),
      attributes: Some(HashMap::from_iter([
        ("_role".to_string(), "MULOP".to_string()),
        ("_largeop".to_string(), "true".to_string()),
      ])),
      children:   vec![],
    };
    clean_internal_attrs(&mut node);
    if let NodeData::Element { attributes, .. } = &node {
      // All attrs were internal → attributes becomes None.
      assert!(attributes.is_none());
    } else {
      panic!("expected element");
    }
  }

  #[test]
  fn clean_internal_attrs_recurses_into_children() {
    let mut node = NodeData::Element {
      tag:        "mrow".to_string(),
      attributes: None,
      children:   vec![NodeData::Element {
        tag:        "mi".to_string(),
        attributes: Some(HashMap::from_iter([(
          "_rspace".to_string(),
          "1".to_string(),
        )])),
        children:   vec![],
      }],
    };
    clean_internal_attrs(&mut node);
    if let NodeData::Element { children, .. } = &node {
      if let NodeData::Element { attributes, .. } = &children[0] {
        assert!(attributes.is_none(), "recursion cleared child's only attr");
      } else {
        panic!("expected element child");
      }
    } else {
      panic!("expected element root");
    }
  }

  #[test]
  fn clean_internal_attrs_ignores_text_nodes() {
    let mut node = NodeData::Text("x".to_string());
    clean_internal_attrs(&mut node);
    match &node {
      NodeData::Text(s) => assert_eq!(s, "x"),
      _ => panic!("expected text untouched"),
    }
  }
  #[test]
  fn test_role_to_atom_type() {
    // Perl MathML.pm $role_atomtype (L1150)
    assert_eq!(role_to_atom_type("ID"), "Ord");
    assert_eq!(role_to_atom_type("NUMBER"), "Ord");
    assert_eq!(role_to_atom_type("ADDOP"), "Bin");
    assert_eq!(role_to_atom_type("RELOP"), "Rel");
    assert_eq!(role_to_atom_type("OPEN"), "Open");
    assert_eq!(role_to_atom_type("CLOSE"), "Close");
    assert_eq!(role_to_atom_type("SUMOP"), "Op");
    assert_eq!(role_to_atom_type("PUNCT"), "Punct");
    // (Perl: Inner; TeX spaces the `\vcenter` of an array as an Ord, KNOWN_PERL_ERRORS #1619)
    assert_eq!(role_to_atom_type("ARRAY"), "Ord");
    assert_eq!(role_to_atom_type("no-such-role"), "Ord");
  }

  #[test]
  fn test_atompair_spacing() {
    // Perl MathML.pm $atompair_spacing (L1196): negative = display/text-style only
    assert_eq!(atompair_spacing("Ord", "Op"), 1);
    assert_eq!(atompair_spacing("Ord", "Bin"), -2);
    assert_eq!(atompair_spacing("Rel", "Ord"), -3);
    assert_eq!(atompair_spacing("Open", "Ord"), 0);
    assert_eq!(atompair_spacing("Open", "Open"), 0);
    assert_eq!(atompair_spacing("Punct", "Bin"), 0);
    // The full Inner row (Perl L1207) — the (Inner, Punct) cell was MISSING
    // until 2026-07-02 (PR_READINESS review): matrix-then-comma lost its
    // thin space.
    assert_eq!(atompair_spacing("Inner", "Ord"), -1);
    assert_eq!(atompair_spacing("Inner", "Op"), 1);
    assert_eq!(atompair_spacing("Inner", "Bin"), -2);
    assert_eq!(atompair_spacing("Inner", "Rel"), -3);
    assert_eq!(atompair_spacing("Inner", "Open"), -1);
    assert_eq!(atompair_spacing("Inner", "Close"), 0);
    assert_eq!(atompair_spacing("Inner", "Punct"), -1);
    assert_eq!(atompair_spacing("Inner", "Inner"), -1);
  }

  #[test]
  fn test_fmt_em() {
    // Perl fmt_em (L1285) byte-parity: %.3f keeps trailing zeros (audit F4).
    assert_eq!(fmt_em(0.0), "0em");
    assert_eq!(fmt_em(1.0), "1.000em");
    assert_eq!(fmt_em(0.167), "0.167em");
    assert_eq!(fmt_em(0.33), "0.330em");
    assert_eq!(fmt_em(1.2), "1.200em");
  }
}
