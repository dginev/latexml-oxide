//! A box with a transform (`\reflectbox`, `\rotatebox`, `\scalebox`, `\resizebox`) inside a formula, for
//! `cleanup_xmtext`. Perl unwraps it and its transform is lost (OXIDIZED_DESIGN_DIVERGENCES #1543).

use super::*;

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
