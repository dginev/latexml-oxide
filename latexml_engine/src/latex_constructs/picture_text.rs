//! The size of a `{picture}`'s labels: TeX sets one at the size of the text the picture stands in, and the drawing is
//! 96 pixels to the inch, so the picture states the document's body size in TeX points and its labels are relative to
//! it (2003.04321 Fig. 20, 2201.05989 Fig. 3). OXIDIZED_DESIGN_DIVERGENCES #1588.

use latexml_core::{
  binding::content::{PICTURE_TEXT_SCALE, size_is_in_points},
  common::xml::descendant_or_self_elements,
};

use super::*;

/// The document's body size in TeX points, and what the engine calls it: the bindings' `\normalsize` is 10pt whatever
/// the class. `None`: no binding states it.
fn body_text_size() -> Option<(f64, f64)> {
  let known = |name: &str| match lookup_value(name) {
    Some(Stored::Float(points)) if points.0 > 0.0 => Some(points.0),
    _ => None,
  };
  let nominal = font::defsize();
  // (a class's size stands for the binding's `\normalsize` (`COLUMN_BODY_POINTS`); a renewed one is its own)
  known(COLUMN_BODY_POINTS)
    .map(|size| (size, nominal))
    .or_else(|| known(BODY_SIZE_POINTS).map(|size| (size, size)))
    .or_else(|| root_em().map(|size| (size, nominal)))
}

/// The text size of the picture entered, while its group lasts: what its element states. None for one that states none.
const PICTURE_TEXT_SIZE: &str = "lx@picture@text@size";
/// The whatsit property that hands the text size a picture was entered with to its element.
pub const TEXT_SIZE: &str = "picture_text_size";

/// A picture begins: from here to its group's end its text has TeX's size, so that what the engine measures (`\makebox`,
/// kerns, formulas, nodes) is what is drawn; the size commands go by [`PICTURE_TEXT_SCALE`] (cond-mat9505034,
/// q-alg9712027, 1008.3124, 1105.5066, 2406.11400, math0606725), and so does the size in force unless it is one in points
/// already. In a drawing or a title that decided before, nothing.
pub fn enter_picture_text() -> Result<()> {
  if lookup_float(PICTURE_TEXT_SCALE).is_some()
    || lookup_string("lx_frontmatter_item") == "ltx:title"
  {
    assign_value(PICTURE_TEXT_SIZE, Stored::None, None);
    return Ok(());
  }
  let Some((points, nominal)) = body_text_size() else {
    return Ok(());
  };
  let scale = points / nominal;
  let size = || lookup_font().and_then(|font| font.get_size());
  if (scale - 1.0).abs() > 0.0005
    && !size_is_in_points()
    && let Some(size) = size()
  {
    let leading = do_expand(T_CS!("\\f@baselineskip"))?.to_string();
    let leading = leading
      .trim()
      .trim_end_matches("pt")
      .parse()
      .unwrap_or(1.2 * size);
    let [size, leading] = [size, leading].map(|length| font::format_points(length * scale));
    // (`\selectfont`'s size half alone: the family may be a `\font`'s)
    raw_tex(&s!(r"\fontsize{{{size}}}{{{leading}}}\size@update"))?;
  }
  assign_value(PICTURE_TEXT_SCALE, Stored::Float(Float(scale)), None);
  assign_value(PICTURE_TEXT_SIZE, Stored::Float(Float(points)), None);
  Ok(())
}

/// The property [`TEXT_SIZE`] of the picture entered.
pub fn picture_text_size() -> Stored { lookup_value(PICTURE_TEXT_SIZE).unwrap_or(Stored::None) }

/// From here to the group's end a picture states no size of its own: a pgf drawing is sized as a whole
/// (OXIDIZED_DESIGN_DIVERGENCES #1300), a title by the stylesheet.
pub fn keep_text_size() {
  if lookup_float(PICTURE_TEXT_SCALE).is_none() {
    assign_value(PICTURE_TEXT_SCALE, Stored::Float(Float(1.0)), None);
  }
}

/// Digests a heading's title, in which no picture states a size ([`keep_text_size`]).
pub(super) fn digest_title(title: Tokens) -> Result<Digested> {
  let outer = lookup_value(PICTURE_TEXT_SCALE);
  keep_text_size();
  let digested = digest(title);
  assign_value(PICTURE_TEXT_SCALE, outer.unwrap_or(Stored::None), None);
  digested
}

/// States on a finished `ltx:picture` that holds words or images the text size it was entered with.
pub(super) fn state_picture_text_size(
  document: &mut Document,
  node: &mut Node,
  picture: Option<&Digested>,
) -> Result<()> {
  if let Some(Stored::Float(size)) = picture.and_then(|p| p.get_property(TEXT_SIZE)).as_deref()
    && !node.has_attribute("_font_anchor")
    && holds_text_or_image(document, node)
  {
    let points = font::format_points(size.0);
    // (the property is ar5iv.css's, which sizes the words of every drawing)
    let style = s!("font-size:{points}pt;--svg-text-size:{points}pt");
    let style = match node.get_attribute("cssstyle") {
      Some(own) if !own.is_empty() => s!("{style};{own}"),
      _ => style,
    };
    document.set_attribute(node, "cssstyle", &style)?;
    document.set_attribute(node, "_font_anchor", &size.0.to_string())?;
    if let Some((points, nominal)) = body_text_size()
      && points != nominal
    {
      state_math_spacing(document, node, nominal / points)?;
    }
  }
  Ok(())
}

/// A formula's spaces are written in points of the 10pt text's em (Perl MathML.pm:380-385 `getXMHintSpacing`): in a
/// picture, where they are real points, times `scale`.
fn state_math_spacing(document: &mut Document, picture: &Node, scale: f64) -> Result<()> {
  let points = |word: &str| word.strip_suffix("pt")?.parse::<f64>().ok();
  // (a named space, `\,`, is in mu of that em already; a phantom's name is no space's)
  let hint = |node: &Node| {
    document::get_node_qname(node) == pin!("ltx:XMHint")
      && (!node.has_attribute("name") || document::is_phantom_box(node))
  };
  for mut hint in descendant_or_self_elements(picture, hint) {
    if let Some(glue) = hint.get_attribute("width") {
      let glue: Vec<String> = glue
        .split(' ')
        .map(|word| match points(word) {
          Some(length) => Dimension::new_f64(length * scale * 65536.0).to_attribute(),
          None => word.to_string(),
        })
        .collect();
      document.set_attribute(&mut hint, "width", &glue.join(" "))?;
    }
  }
  Ok(())
}

fn holds_text_or_image(document: &mut Document, node: &Node) -> bool {
  !node.get_content().trim().is_empty()
    || !document
      .findnodes("descendant::ltx:graphics", Some(node))
      .is_empty()
}
