//! The SVG an `\xy…\endxy` is drawn as, alone (`\lx@xy@svg`) or inside another's (`\lx@xy@svgnested`); Perl
//! xy.tex.ltxml:79-141.
use crate::{
  engine::base_utilities::ink_word_text,
  package::{pgfsys_latexml_def, xylatexml_tex::dim_to_px},
  prelude::*,
};

/// Saves the picture's px geometry from `saved_xy_range` (Perl's `properties` callbacks) on its whatsit. A
/// `nested` picture of its own stands where TeX raises its box: the box it stands in is laid out by its extent, not
/// by the outer line's baseline.
pub(super) fn note_geometry(whatsit: &mut Whatsit, nested: bool) -> Result<()> {
  let range: Vec<f64> = lookup_string("saved_xy_range")
    .split(',')
    .filter_map(|sp| sp.trim().parse::<i64>().ok())
    .map(|sp| dim_to_px(Dimension::new(sp)))
    .collect();
  let at = |i: usize| range.get(i).copied().unwrap_or(0.0);
  // An empty range, which a picture that drops nothing keeps from its start, is zero (xy.tex:290-293)
  let extent = |low: f64, high: f64| if high < low { (0.0, 0.0) } else { (low, high) };
  let ((x0, x1), (y0, y1)) = (extent(at(0), at(2)), extent(at(1), at(3)));
  // Inside another picture's group (Perl L85-91): centred on the math axis in a formula
  let in_math = lookup_bool_sym(pin!("IN_MATH"));
  let nested_y = if in_math { -((y1 - y0) / 2.0) } else { 0.0 };
  whatsit.set_property(
    "nested_transform",
    Stored::from(s!("matrix(1 0 0 1 {} {})", x0.max(0.0), nested_y)),
  );
  // As a picture of its own (Perl L117-141)
  let (w, h) = (x1 - x0, y1 - y0);
  let raise = if nested && in_math {
    dim_to_px(math_axis()?)
  } else {
    0.0
  };
  let (x, y) = (-x0, h);
  let (minx, miny) = (x, -(y0 + raise));
  let (pxwidth, pxheight) = (w.max(1.0), h.max(1.0));
  whatsit.set_property("pxwidth", Stored::from(s!("{pxwidth:.2}")));
  whatsit.set_property("pxheight", Stored::from(s!("{pxheight:.2}")));
  whatsit.set_property(
    "viewBox",
    Stored::from(s!("{minx:.2} {miny:.2} {pxwidth:.2} {pxheight:.2}")),
  );
  whatsit.set_property("transform", Stored::from(s!("matrix(1 0 0 -1 {x} {y})")));
  if miny != 0.0 {
    whatsit.set_property("style", Stored::from(s!("vertical-align:{}px", -miny)));
  }
  // The baseline shift's px, for the svg's root em (`pgfsys_latexml_def::root_em_svg`).
  whatsit.set_property("pxshift", Stored::from(s!("{}", -miny)));
  Ok(())
}

/// What a nested `\xy` raises its box by in a formula, wherever its drawing lies (xy.tex:272, :297-302).
fn math_axis() -> Result<Dimension> {
  reading_from_mouth(Mouth::new("", None)?, move || {
    unread(TokenizeInternal!(r"\fontdimen22\textfont2 "));
    read_dimension()
  })
}

fn property(props: &SymHashMap<Stored>, key: &str) -> String {
  match props.get(key) {
    Some(Stored::String(value)) => to_string(*value),
    _ => String::new(),
  }
}

/// Draws an `\xy` as a picture of its own.
pub(super) fn draw(
  document: &mut Document,
  content: Option<&Digested>,
  props: &SymHashMap<Stored>,
) -> Result<()> {
  let (pxwidth, pxheight) = (property(props, "pxwidth"), property(props, "pxheight"));
  // Perl L101-104: width and height in em; in root em of the viewBox's px here, as pgf's
  // (`pgfsys_latexml_def::root_em_svg`).
  let px = |key: &str| property(props, key).parse::<f64>().unwrap_or(0.0);
  let root_em =
    pgfsys_latexml_def::root_em_svg(document, px("pxwidth"), px("pxheight"), px("pxshift"));
  let picture = string_map!("width" => pxwidth, "height" => pxheight);
  document.open_element("ltx:picture", Some(picture), None)?;
  let [width, height, style] =
    root_em.unwrap_or_else(|| [pxwidth.clone(), pxheight.clone(), property(props, "style")]);
  let mut svg = string_map!(
    "version" => "1.1", "overflow" => "visible",
    "width" => width, "height" => height,
    "viewBox" => property(props, "viewBox")
  );
  if !style.is_empty() {
    svg.insert(String::from("style"), style);
  }
  document.open_element("svg:svg", Some(svg), None)?;
  draw_group(document, content, property(props, "transform"))?;
  document.close_element("svg:svg")?;
  document.close_element("ltx:picture")?;
  Ok(())
}

/// Draws an `\xy` inside another's: a group of its drawing, or a picture of its own in an object's formula or box,
/// as xy.tex's `\xy` makes an `\hbox` there too (:271-273). Witnesses 1008.0370, 1106.2128, 1512.07892, 1703.10793.
pub(super) fn draw_nested(
  document: &mut Document,
  content: Option<&Digested>,
  props: &SymHashMap<Stored>,
) -> Result<()> {
  let node = document.get_node();
  let in_drawing = with(document::get_node_qname(node), |name| {
    name.starts_with("svg:")
  }) && document::can_contain_node_somehow(node, "svg:g") == Some(None);
  if in_drawing {
    draw_group(document, content, property(props, "nested_transform"))
  } else {
    draw(document, content, props)
  }
}

fn draw_group(
  document: &mut Document,
  content: Option<&Digested>,
  transform: String,
) -> Result<()> {
  document.open_element("svg:g", Some(string_map!("transform" => transform)), None)?;
  if let Some(content) = content {
    document.absorb(content, None)?;
  }
  document.close_element("svg:g")?;
  Ok(())
}

/// Says that a piece of a drawing outside any picture is skipped (`svg_insertion_hopeless`), with what it loses;
/// nothing for a piece that shows neither text nor a line.
pub(crate) fn warn_skipped(content: Option<&Digested>) {
  let Some(content) = content else { return };
  let mut ink = String::new();
  ink_word_text(content, &mut ink);
  let words = ink
    .split(|c: char| c.is_whitespace() || c.is_control())
    .filter(|word| !word.is_empty())
    .count();
  let lost = match words {
    0 if draws(content) => String::from("a line"),
    0 => return,
    words => s!("{words} word(s) of text"),
  };
  Warn!(
    "malformed",
    "svg:g",
    s!("A piece of an xy picture stands outside any drawing; it is skipped, with {lost}")
  );
}

/// Whether digested material holds a line or a curve of the xy driver (each notes its `xy_stroke`).
fn draws(content: &Digested) -> bool {
  match content.data() {
    DigestedData::List(list) => list.borrow().boxes.iter().any(draws),
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      whatsit.has_property("xy_stroke")
        || whatsit.get_args().iter().flatten().any(draws)
        || matches!(whatsit.get_body(), Ok(Some(body)) if draws(&body))
    },
    _ => false,
  }
}
