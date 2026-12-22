//! A box with a transform (`\reflectbox`, `\rotatebox`, `\scalebox`, `\resizebox`) inside a formula, for
//! `cleanup_xmtext`. Perl unwraps it and its transform is lost (OXIDIZED_DESIGN_DIVERGENCES #1543).

use super::*;

/// The attributes stating a transformed box's sizes.
const BOX_LENGTHS: [&str; 8] = [
  "width",
  "height",
  "depth",
  "innerwidth",
  "innerheight",
  "innerdepth",
  "xtranslate",
  "ytranslate",
];

pub(super) enum BoxTransform {
  /// No transform, unequal positive factors, or only space in it, which its width says: unwrapped, as Perl every box.
  Plain,
  /// Turned or mirrored, so kept whole: the symbol in it is another symbol (`\reflectbox{$\in$}` is ∋; 2006.01613).
  Turned,
  /// Transformed around a drawing or a paragraph box, whose lengths no font size scales, so kept whole (1512.06751).
  Drawing,
  /// Scaled by one positive factor, which a font size carries (2003.13457).
  Scaled(f64),
}

pub(super) fn box_transform(document: &mut Document, node: &Node) -> BoxTransform {
  if !document::with_node_qname(node, |qname| qname == "ltx:inline-block") {
    return BoxTransform::Plain;
  }
  let number = |name: &str| {
    node
      .get_attribute(name)
      .and_then(|value| value.parse::<f64>().ok())
      .filter(|value| value.is_finite())
  };
  let (xscale, yscale) = (number("xscale"), number("yscale"));
  let (x, y) = (xscale.unwrap_or(1.0), yscale.unwrap_or(1.0));
  let turned = x < 0.0 || y < 0.0 || number("angle").is_some_and(|angle| angle % 360.0 != 0.0);
  let scaled = xscale.is_some() && x > 0.0 && (x - y).abs() <= 0.001 * x;
  if !turned && !scaled {
    BoxTransform::Plain
  } else if (turned || (x - 1.0).abs() > 0.001)
    && !document
      .findnodes(
        "descendant::ltx:picture | descendant::ltx:graphics | descendant::svg:svg | \
         descendant::ltx:*[@width][not(starts-with(local-name(), 'XM'))]\
           [not(self::ltx:inline-block and count(*)=1)]",
        Some(node),
      )
      .is_empty()
  {
    BoxTransform::Drawing
  } else if node.get_content().trim().is_empty() {
    BoxTransform::Plain
  } else if turned {
    BoxTransform::Turned
  } else {
    BoxTransform::Scaled(x)
  }
}

/// Does `boxed`, the outermost box of an `XMText`, keep the size of the script it is in? amstext's `\text` does
/// (`_script_text`; amstext.sty:28-39), and a `\textrm` (`_nfss_text`) where `\nfss@text` is `\text` (:31), no `\mbox`.
pub(super) fn keeps_script_size(boxed: &Node) -> bool {
  boxed.has_attribute("_script_text")
    || boxed.has_attribute("_nfss_text") && x_equals(&T_CS!("\\nfss@text"), &T_CS!("\\text"))
}

/// The sizes, in pt, of a transformed box in a script or a fraction's part.
pub(super) struct ScriptSize {
  /// The formula's text size, TeX's for the box.
  text:              f64,
  /// The size of the script.
  pub(super) script: f64,
  /// The size of the box's own text, larger where the part was digested before it was a script's (`\binom`).
  content:           f64,
  /// What undoes the size stated on the box (`style`, where it keeps the script's) for a size switch in it: 1 or more.
  switched:          f64,
}

impl ScriptSize {
  pub(super) fn style(&self) -> f64 { self.script / self.text }

  /// How much larger TeX sets what ours has at `size`: a size above the script's is the text size, or a size switch's.
  fn growth(&self, size: f64) -> f64 {
    [self.script, self.content]
      .iter()
      .find(|start| size <= *start * (1.0 + 1e-6))
      .map_or(self.switched, |start| self.text / start)
  }
}

/// TeX sets a box in the text size, in a script too (tex.web §1076), where ours, `boxed` in the `XMText` `text_node` of
/// that `font`, starts at the script's (`stomach::hbox_font_in_math`, as Perl). `None` at a size no math style gives.
/// `keeps_size`: `keeps_script_size` of the outermost box.
pub(super) fn script_size(
  document: &Document,
  text_node: &Node,
  font: Option<&str>,
  boxed: &Node,
  keeps_size: bool,
) -> Option<ScriptSize> {
  let mut in_application = false;
  let mut around = text_node.get_parent();
  while let Some(node) = around {
    if document::with_node_qname(&node, |qname| qname == "ltx:Math") {
      let text_size = document.get_node_font(&node).get_size()?;
      let of_a_style = |size: &f64| {
        [0.7, 0.5]
          .iter()
          .any(|style| (size - style * text_size).abs() < 1e-6 * text_size)
      };
      // (a size switch around the box, `\text{\small\reflectbox{R}}`, is no size the box starts at)
      let content = document
        .get_node_font(boxed)
        .get_size()
        .filter(|size| of_a_style(size) || (size - text_size).abs() < 1e-6 * text_size);
      // A fraction's part is an `XMText` of the fraction's font; elsewhere a smaller box in it has a size switch.
      let size = font
        .and_then(|font| document.decode_font(font)?.get_size())
        .filter(of_a_style)
        .or_else(|| content.filter(|_| in_application).filter(of_a_style))?;
      return Some(ScriptSize {
        text:     text_size,
        script:   size,
        content:  content.map_or(size, |content| content.max(size)),
        switched: if keeps_size { text_size / size } else { 1.0 },
      });
    }
    in_application |= document::with_node_qname(&node, |qname| qname == "ltx:XMApp");
    around = node.get_parent();
  }
  None
}

/// Sets `node`'s content as large as TeX does: its fonts and its transformed boxes' lengths. `around` is the size there.
pub(super) fn resize(
  document: &mut Document,
  node: &mut Node,
  sizes: &ScriptSize,
  around: f64,
) -> Result<()> {
  let mut here = around;
  if document.has_node_font(node) {
    let mut font = document.get_node_font(node).clone();
    if let Some(size) = font.size {
      here = size;
      // (rounded, so that 7pt × 10/7 is 10pt)
      font.size = Some((size * sizes.growth(size) * 1e6).round() / 1e6);
      document.set_node_font(node, &font)?;
    }
  }
  if node.has_attribute("xscale") || node.has_attribute("angle") {
    for name in BOX_LENGTHS {
      scale_length(document, node, name, sizes.growth(here))?;
    }
  }
  for mut child in node.get_child_elements() {
    resize(document, &mut child, sizes, here)?;
  }
  Ok(())
}

pub(super) fn scale_length(
  document: &mut Document,
  node: &mut Node,
  name: &str,
  factor: f64,
) -> Result<()> {
  if factor != 1.0
    && let Some(length) = node
      .get_attribute(name)
      .and_then(|value| Dimension::from_str(&value).ok())
  {
    let scaled = Dimension::new((length.value_of() as f64 * factor).round() as i64);
    document.set_attribute(node, name, &scaled.to_attribute())?;
  }
  Ok(())
}

/// States on `node` the size of its content against the formula's text size, as a CSS `font-size`: the one style
/// attribute every XMath element admits, which the parse carries to the element it makes of `node`.
pub(super) fn state_box_size(document: &mut Document, node: &mut Node, factor: f64) -> Result<()> {
  let percent = (factor * 1e4).round() / 100.0;
  let size = s!("font-size:{percent}%");
  let style = match node.get_attribute("cssstyle") {
    Some(style) if !style.is_empty() => s!("{size};{style}"),
    _ => size,
  };
  document.set_attribute(node, "cssstyle", &style)
}
