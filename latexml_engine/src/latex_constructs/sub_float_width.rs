//! The width of a sub-float whose source states none (FIGURE_MODEL.md R12): its body's, as the `\hbox` TeX measures.

use super::*;
use crate::base_utilities::PANEL_FLOATS;

/// The property of a sub-float the source gives no width: its body's (`note_sub_float_body_width`), 0 where that has
/// none.
const BODY_WIDTH: &str = "panel_body_width";
/// The property of one whose `BODY_WIDTH` is not its body's, a missing image's: it places the panel, no more.
const BODY_WIDTH_GUESSED: &str = "panel_body_width_guessed";

/// `note_sub_float_body_width` for a sub-float environment of subcaption's that was given no width: a binding's
/// (`\lx@panel@unstated`: `\subfloat`, `\subcaptionbox{…}{…}`, caption.sty:462-464), or one that is no box's (0pt).
pub fn note_unsized_sub_float(whatsit: &mut Whatsit) {
  if whatsit.get_property_bool(STATED_LENGTHS_WITHHELD)
    || whatsit
      .get_arg(4)
      .is_some_and(|width| width.value_of() <= 0)
  {
    note_sub_float_body_width(whatsit);
  }
}

/// A sub-float of no stated width is as wide as its body, its caption and `\label`s left out: subfigure.sty:245,
/// subfig.sty:371 and caption.sty:463 set the body in an `\hbox` and the sub-caption in a `\parbox` of that width
/// (OXIDIZED_DESIGN_DIVERGENCES #876, #885). Counted is what the source states: the material, the natural width of its
/// glue and kerns (`stated_space`) and the spaces of its text, not those round an image (FIDELITY_CHARTER
/// §2 "Float panels"). A line end adds nothing and ends no line. With the caption counted, panels stood one per row
/// (2006.08949 Fig. 2; cond-mat9707225, astro-ph0205132, 2012.09475, 1110.0084, hep-ex0004031, 1703.00699, 2511.21020
/// Figs 7-8, 1607.02761, 2211.12798); a `\label`'s key had a width (0907.1044, 1601.02116, 1007.2355 Figs 1, 3); the
/// stated glue sets 1307.3388 Fig. 3 and 2008.06630 Figs 1, 7. Perl measured the whole box (KNOWN_PERL_ERRORS #1144).
pub fn note_sub_float_body_width(whatsit: &mut Whatsit) {
  let Ok(Some(body)) = whatsit.get_body() else {
    return;
  };
  let mut line = BodyLine::default();
  line.add(body.unlist());
  let font = match whatsit.get_property("font").as_deref() {
    Some(Stored::Font(font)) => Some(font.clone()),
    _ => lookup_font(),
  };
  let Some(font) = font else {
    return;
  };
  let measure = |boxes: &[Digested]| {
    let mut options = SymHashMap::default();
    options.insert("mode", Stored::String(pin!("restricted_horizontal")));
    let size = font.compute_boxes_size(boxes, options);
    size.map_or(0, |(width, ..)| width.value_of())
  };
  let mut width = line.inner + measure(&line.material);
  if width <= 0 {
    // An image whose file we did not find (1408.2843 Fig. 1): the spaces round it, so the panels still share a row.
    width = measure(&line.with_glue).max(line.stated);
    line.guessed = true;
  } else if width + line.stated > 0 {
    width += line.stated;
  }
  // (0 where it holds nothing but its caption, the `\captionof` environment's of caption_sty.rs, or nothing with a
  // width: `panel_width` takes the box's)
  whatsit.set_property(BODY_WIDTH, Stored::Dimension(Dimension::new(width)));
  if line.guessed {
    whatsit.set_property(BODY_WIDTH_GUESSED, true);
  }
}

/// What a sub-float's body sets on the one line of its `\hbox`.
#[derive(Default)]
struct BodyLine {
  /// its boxes, and the spaces of its text
  material:   Vec<Digested>,
  /// its boxes with all their glue
  with_glue:  Vec<Digested>,
  /// the natural width of the glue and kerns the source states (scaled points)
  stated:     i64,
  /// the widths of the sub-floats in it that state none (scaled points)
  inner:      i64,
  /// one of those is a guess (`BODY_WIDTH_GUESSED`)
  guessed:    bool,
  /// the spaces since the last box
  spaces:     Vec<Digested>,
  /// the last box sets text
  after_text: bool,
}

impl BodyLine {
  fn add(&mut self, boxes: Vec<Digested>) {
    for bx in boxes {
      if matches!(bx.data(), DigestedData::List(_)) {
        self.add(bx.unlist());
      } else if let Some(width) = stated_space(&bx) {
        self.stated += width;
        if is_word_space(&bx) {
          self.spaces.push(bx.clone());
        }
        self.with_glue.push(bx);
      } else if bx.get_property_bool("isBreak") {
        // (`\\` takes the space before it away, latex.ltx:9251, and adds only `\hfil`)
        self.spaces.clear();
      } else if is_no_material(&bx) {
        continue;
      } else {
        let inner = body_width(&bx);
        let text = inner.is_none() && sets_text(&bx);
        let spaces = std::mem::take(&mut self.spaces);
        if (text || self.after_text) && !self.material.is_empty() {
          self.material.extend(spaces);
        }
        self.after_text = text;
        self.with_glue.push(bx.clone());
        match inner {
          Some(width) => {
            self.inner += width;
            self.guessed |= bx.get_property_bool(BODY_WIDTH_GUESSED);
          },
          None => self.material.push(bx),
        }
      }
    }
  }
}

/// Whether `bx` is a caption or a `\label` (a `\write`), no box of the body's line.
fn is_no_material(bx: &Digested) -> bool {
  matches!(bx.data(), DigestedData::Whatsit(w) if matches!(
    w.borrow().get_definition().get_cs_name().as_ref(),
    "\\lx@@caption" | "\\@@toccaption" | "\\lx@label"
  ))
}

/// Whether `bx` is the space of a space token (its glue has no `width`, where a `\hskip`'s, a `\ `'s and a `~`'s have).
fn is_word_space(bx: &Digested) -> bool {
  match bx.data() {
    DigestedData::TBox(b) => b.borrow().get_tokens().is_some_and(|tokens| {
      let tokens = tokens.unlist_ref();
      tokens.len() == 1 && tokens[0].get_catcode() == Catcode::SPACE
    }),
    _ => false,
  }
}

/// The width `note_sub_float_body_width` measured `bx` at (scaled points), where it is a sub-float it did.
fn body_width(bx: &Digested) -> Option<i64> {
  match bx.data() {
    DigestedData::Whatsit(w) => match w.borrow().get_property(BODY_WIDTH).as_deref() {
      Some(Stored::Dimension(width)) => Some(width.value_of()),
      _ => None,
    },
    _ => None,
  }
}

/// A sub-float panel's measured body width (scaled points; `note_sub_float_body_width`), where it has one above 0.
pub(super) fn panel_body_width_of(document: &Document, node: &Node) -> Option<f64> {
  let width = body_width(&document.get_node_box(node)?)?;
  (width > 0).then_some(width as f64)
}

/// The width (scaled points) `bx` adds to the line of its `\hbox` where it is glue, a kern or a phantom, `None` where it
/// is a box: the natural width of what the source states — `\hskip`, `\hspace`, `\hspace*`, `\quad`, `\ `, `\kern`,
/// `\enspace`, `\,`, `\hphantom` (all `isSpace` with a `width`) — and 0 for `\hfill`, `\hss` and a space of the text.
/// A `\kern` that begins the body was digested in vertical mode, its size its `height`; in the `\hbox` it is horizontal.
fn stated_space(bx: &Digested) -> Option<i64> {
  if !matches!(bx.data(), DigestedData::TBox(_) | DigestedData::Whatsit(_))
    || !(bx.get_property_bool("isSpace") || bx.get_property_bool("isSkip"))
  {
    return None;
  }
  let vertical = bx.get_property_bool("isVerticalSpace");
  if vertical && !bx.get_property_bool("isKern") {
    return None;
  }
  let width = bx.get_property(if vertical { "height" } else { "width" });
  let width = width.and_then(|w| Option::<RegisterValue>::from(w.as_ref()));
  Some(width.map_or(0, |w| w.value_of()))
}

/// Whether the sub-float `node` was measured by the spaces round a missing image: no width to state.
pub(super) fn body_width_guessed(document: &Document, node: &Node) -> bool {
  document
    .get_node_box(node)
    .is_some_and(|float| float.get_property_bool(BODY_WIDTH_GUESSED))
}

/// Is `bx` glue — a space, `\hskip`, `\hspace`, `\quad`, `\hfill` (`isSkip`, or `isSpace` and not a kern)?
pub(super) fn is_glue(bx: &Digested) -> bool {
  matches!(bx.data(), DigestedData::TBox(_) | DigestedData::Whatsit(_))
    && (bx.get_property_bool("isSkip")
      || bx.get_property_bool("isSpace") && !bx.get_property_bool("isKern"))
}

/// Whether the source gives the sub-float `node` its width (`{subfigure}{0.5\linewidth}`).
pub(super) fn sub_float_states_its_width(document: &Document, node: &Node) -> bool {
  with(document::get_node_qname(node), |q| {
    PANEL_FLOATS.contains(&q)
  }) && document.get_node_box(node).is_some_and(|float| {
    !float.get_property_bool(STATED_LENGTHS_WITHHELD)
      && matches!(float.get_property("width").as_deref(), Some(Stored::Dimension(width)) if width.value_of() > 0)
  })
}

/// Whether all a measured sub-float sets is one image in a `tabular`: as exact as the image (1903.10543 S4.F7,
/// `\subfloat[…]{\begin{tabular}{c}\includegraphics[width=5.6cm]{…}\end{tabular}}`).
pub(super) fn holds_one_graphic_in_a_tabular(panel: &Node) -> bool {
  fn graphics(node: &Node) -> Option<usize> {
    let mut found = 0;
    for child in node.get_child_nodes() {
      match child.get_type() {
        Some(NodeType::TextNode) if !child.get_content().trim().is_empty() => return None,
        Some(NodeType::ElementNode) => {
          found += with(document::get_node_qname(&child), |q| match q {
            "ltx:graphics" => Some(1),
            "ltx:tbody" | "ltx:tr" | "ltx:td" | "ltx:text" | "ltx:p" | "ltx:inline-block" => {
              graphics(&child)
            },
            _ => None,
          })?;
        },
        _ => {},
      }
    }
    Some(found)
  }
  sole_part(panel).is_some_and(|tabular| {
    document::get_node_qname(&tabular) == pin!("ltx:tabular") && graphics(&tabular) == Some(1)
  })
}

/// The one element a sub-float holds beside its number, captions and breaks.
fn sole_part(panel: &Node) -> Option<Node> {
  let mut parts = panel
    .get_child_elements()
    .into_iter()
    .filter(|child| !is_panel_break_name(document::get_node_qname(child)));
  let part = parts.next()?;
  parts.next().is_none().then_some(part)
}

/// The width of a bare sub-caption's panel (`OWN_PARAGRAPH`), no box in TeX: that of the one image or box it holds, for
/// its place beside the next column's (`multicols`; 2104.10753, 2108.13066). `None`: the line.
pub(super) fn own_paragraph_width(document: &Document, panel: &Node) -> Option<f64> {
  sole_part(panel)
    .filter(states_its_width)
    .map(|part| panel_width(document, &part))
    .filter(|width| *width > 0.0)
}
