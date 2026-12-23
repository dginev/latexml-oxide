//! The size of a formula and of its parts (Perl's `$SIZE`, MathML.pm:281 and :777-798, which sizes symbol by symbol).
//!
//! The conversion notes the size each token is drawn at; `settle` divides it by the share its place has in the markup
//! (MathML Core §4.5 `font-size: math`), and states the quotient, the text size, once, on the outermost element whose
//! tokens agree on it. OXIDIZED_DESIGN_DIVERGENCES #1551.

use std::cell::Cell;

use latexml_core::common::float::perl_g15;
use rustc_hash::FxHashMap as HashMap;

use super::presentation::{is_format_char, style_scale};
use crate::document::NodeData;

/// On a token: the size it is drawn at, against the text around the formula.
const SIZE: &str = "_size";
/// On a scaled box: that size, for what no token in it states.
const BOX: &str = "_box_size";
/// On an `m:mtext` of raw markup, which states its sizes itself: the size they count from.
const RAW: &str = "_raw_size";
/// On a delimiter that does not stretch: its attributes when it is drawn larger (`\big`).
const FENCE: &str = "_fence";
/// On an `m:mpadded` whose `width` is TeX's of the sized content (a phantom's), in 10pt over this scale.
pub(super) const MEASURED: &str = "_measured";
/// On the converted formula: the `m:math`'s own size.
const FORMULA: &str = "_formula_size";

/// TeX's smallest script is 5pt (fontmath.ltx `\DeclareMathSizes`), half the text's size.
const SMALLEST_SCRIPT: f64 = 0.5;

thread_local! {
  /// May an element of this formula stand where MathML gives it another size than its own?
  static SIZED: Cell<bool> = const { Cell::new(false) };
  /// The scale of the box around (`\scalebox`, or the text around a formula in it).
  static SCALE: Cell<f64> = const { Cell::new(1.0) };
}

fn differ(a: f64, b: f64) -> bool { (a / b - 1.0).abs() > 0.03 }

fn percent(size: &str) -> Option<f64> { Some(size.strip_suffix('%')?.parse::<f64>().ok()? / 100.0) }

fn em(length: f64) -> String { format!("{length:.3}em") }

/// Runs `convert` for a formula of its own, whose sizes count from the text around it.
pub(super) fn for_formula<T>(convert: impl FnOnce() -> T) -> T {
  let outer = (SIZED.replace(false), SCALE.replace(1.0));
  let result = convert();
  SIZED.set(outer.0);
  SCALE.set(outer.1);
  result
}

/// Runs `convert` for content `factor` times as large; returns the scale it has then.
pub(super) fn scaled<T>(factor: f64, convert: impl FnOnce() -> T) -> (T, f64) {
  let outer = SCALE.get();
  let size = outer * factor;
  SCALE.set(size);
  let result = convert();
  SCALE.set(outer);
  (result, size)
}

/// `scaled` for a formula in a text of `fontsize`, whose own style starts at the text's.
pub(super) fn in_text<T>(fontsize: Option<&str>, convert: impl FnOnce() -> T) -> T {
  let size = fontsize.and_then(percent).unwrap_or(1.0);
  if differ(size, style_scale()) {
    note_restyled();
  }
  scaled(size, convert).0
}

/// Notes that the markup around an element may give it another style than it was converted in (its own `mathstyle`).
pub(super) fn note_restyled() { SIZED.set(true); }

/// The `fontsize` of an element of `own` size in one of size `around`.
pub(super) fn nested(around: &Option<String>, own: Option<String>) -> Option<String> {
  match (
    around.as_deref().and_then(percent),
    own.as_deref().and_then(percent),
  ) {
    (Some(outer), Some(inner)) => Some(format!(
      "{}%",
      perl_g15((1e4 * outer * inner).round() / 100.0)
    )),
    _ => own
      .filter(|size| !size.is_empty())
      .or_else(|| around.clone()),
  }
}

fn drawn_size(fontsize: Option<&str>) -> Option<f64> {
  let size = fontsize.map_or(Some(1.0), percent)?;
  (size > 0.0).then(|| size * SCALE.get())
}

/// Notes a token's size; one without `fontsize` has the formula's text size, in a script too (`x_{\textstyle y}`).
/// `stretches`: it takes its height from its row.
pub(super) fn note_size(
  attributes: &mut HashMap<String, String>,
  fontsize: Option<String>,
  stretches: bool,
) {
  if let Some(size) = drawn_size(fontsize.as_deref()) {
    attributes.insert(SIZE.to_string(), size.to_string());
    if !stretches && differ(size, style_scale()) {
      SIZED.set(true);
    }
  } else if let Some(size) = fontsize.filter(|size| percent(size).is_none()) {
    attributes.insert("mathsize".to_string(), size);
  }
}

/// Notes that a sized delimiter needs `stretchy` or `symmetric` where it is drawn larger than its row.
pub(super) fn note_fence(
  attributes: &mut HashMap<String, String>,
  stretchy: bool,
  symmetric: bool,
) {
  if number(attributes, SIZE).is_some_and(|size| differ(size, style_scale())) {
    let needs = [(stretchy, "stretchy"), (symmetric, "symmetric")];
    let needs: Vec<&str> = needs.iter().filter(|(on, _)| *on).map(|n| n.1).collect();
    attributes.insert(FENCE.to_string(), needs.join(" "));
  }
}

/// A delimiter drawn larger than its text (`\vphantom{\Bigl(}`).
pub(super) fn is_enlarged_fence(attributes: &HashMap<String, String>) -> bool {
  attributes.contains_key(FENCE)
    && number(attributes, SIZE).is_some_and(|size| size > style_scale())
}

/// Notes that the markup in this `m:mtext` states its sizes against text of `fontsize`.
pub(super) fn note_raw(attributes: &mut HashMap<String, String>, fontsize: Option<&str>) {
  let size = drawn_size(fontsize).unwrap_or_else(style_scale);
  if differ(size, style_scale()) {
    SIZED.set(true);
  }
  attributes.insert(RAW.to_string(), size.to_string());
}

/// Notes a scaled box's size.
pub(super) fn note_box(result: &mut NodeData, size: f64) {
  if differ(size, style_scale())
    && let NodeData::Element { attributes, .. } = result
  {
    attributes
      .get_or_insert_with(HashMap::default)
      .insert(BOX.to_string(), size.to_string());
    SIZED.set(true);
  }
}

fn number(attributes: &HashMap<String, String>, key: &str) -> Option<f64> {
  attributes.get(key)?.parse().ok()
}

/// The text size the tokens of an element are drawn for.
#[derive(Clone, Copy)]
enum Agreed {
  NoToken,
  On(f64),
  Mixed,
}

struct Sizes {
  agreed: Agreed,
  parts:  Vec<Sizes>,
}

fn is_blank(node: &NodeData) -> bool {
  match node {
    NodeData::Text(text) => text.chars().all(|c| c.is_whitespace() || is_format_char(c)),
    _ => false,
  }
}

/// A `smallmatrix`, set in script style whatever its formula's size.
fn is_script_array(node: &NodeData) -> bool {
  matches!(node, NodeData::Element { attributes: Some(attributes), .. }
    if attributes.get("class").is_some_and(|class| class.contains("ltx_scriptstyle_array")))
}

/// The text size `node`'s tokens agree on, `node` standing at `place`: what they are drawn at, over their place's share.
fn measure(node: &NodeData, place: Place) -> Sizes {
  let mut sizes = Sizes {
    agreed: Agreed::NoToken,
    parts:  vec![],
  };
  let NodeData::Element { tag, attributes, children } = node else {
    return sizes;
  };
  let place = place.inside(tag, attributes);
  let of = |key: &str| Some(number(attributes.as_ref()?, key)? / place.share);
  match tag.as_str() {
    "m:mi" | "m:mn" | "m:mo" | "m:mtext" | "m:ms" => {
      let fence = attributes.as_ref().is_some_and(|a| a.contains_key(FENCE));
      if let Some(size) = of(SIZE).filter(|_| !fence && !children.iter().all(is_blank)) {
        sizes.agreed = Agreed::On(size);
      }
    },
    "m:merror" => {},
    _ if tag.starts_with("m:") => {
      let parts = children.iter().enumerate();
      sizes.parts = parts
        .map(|(i, child)| measure(child, place.child(tag, attributes, i)))
        .collect();
      let voters = children.iter().zip(&sizes.parts);
      for (_, part) in voters.filter(|(child, _)| !is_script_array(child)) {
        sizes.agreed = match (sizes.agreed, part.agreed) {
          (agreed, Agreed::NoToken) => agreed,
          (Agreed::NoToken, part) => part,
          (Agreed::On(a), Agreed::On(b)) if !differ(a, b) => sizes.agreed,
          _ => Agreed::Mixed,
        };
      }
    },
    _ => {},
  }
  if let (Some(size), Agreed::NoToken | Agreed::Mixed) = (of(BOX), sizes.agreed) {
    sizes.agreed = Agreed::On(size);
  }
  sizes
}

/// Where an element stands: MathML Core's `math-depth` and `math-style`, and what they make of a size.
#[derive(Clone, Copy)]
struct Place {
  /// The text size in force, against the text around the formula.
  text:     f64,
  /// The size CSS gives an element here that states none.
  drawn:    f64,
  /// The share of `text` that TeX's style here has, and that style's script level.
  share:    f64,
  script:   i32,
  /// CSS's `math-depth`.
  depth:    i32,
  display:  bool,
  smallest: f64,
  /// No size is stated around here: scripts are drawn as in a formula that states none.
  plain:    bool,
}

/// A script level's size (MathML Core §4.5; a math font's `scriptPercentScaleDown`, 0.7 and 0.5 as `size_percent`).
fn level(depth: i32) -> f64 {
  match depth {
    0 => 1.0,
    1 => 0.7,
    2 => 0.5,
    deeper if deeper > 2 => 0.5 * 0.71f64.powi(deeper - 2),
    larger => 0.71f64.powi(larger),
  }
}

impl Place {
  /// A formula's, whose text size is `text`.
  fn start(text: f64, display: bool) -> Self {
    Place {
      text,
      drawn: text,
      share: 1.0,
      script: 0,
      depth: 0,
      display,
      smallest: SMALLEST_SCRIPT,
      plain: text == 1.0,
    }
  }

  fn deepen(&mut self, by: i32) {
    // TeX's smallest style is scriptscript; CSS shrinks on.
    self.share *= level((self.script + by).min(2)) / level(self.script.min(2));
    self.script += by;
    self.drawn *= level(self.depth + by) / level(self.depth);
    self.depth += by;
  }

  /// The place of the `i`-th child of an element here, by MathML Core's user agent stylesheet (appendix A).
  fn child(mut self, tag: &str, attributes: &Option<HashMap<String, String>>, i: usize) -> Self {
    let is = |key: &str| {
      let value = attributes.as_ref().and_then(|a| a.get(key));
      value.is_some_and(|value| value == "true")
    };
    let by = match tag {
      "m:mfrac" => i32::from(!self.display),
      "m:msub" | "m:msup" | "m:msubsup" | "m:mmultiscripts" if i > 0 => 1,
      "m:munder" | "m:mover" | "m:munderover" if i > 0 => {
        let over = tag == "m:mover" || i == 2;
        if is(if over { "accent" } else { "accentunder" }) {
          // `font-size: inherit`
          self.script += 1;
          self.depth += 1;
          self.display = false;
          return self;
        }
        1
      },
      "m:mroot" if i > 0 => 2,
      _ => return self,
    };
    self.deepen(by);
    self.display = false;
    self
  }

  /// This place under the element's own `scriptlevel`, as the conversion means it (on top of a script's), and
  /// `displaystyle`.
  fn inside(mut self, tag: &str, attributes: &Option<HashMap<String, String>>) -> Self {
    let of = |key: &str| attributes.as_ref().and_then(|a| a.get(key));
    if let Some(value) = of("scriptlevel")
      && let Ok(by) = value.parse::<i32>()
    {
      let absolute = !value.starts_with(['+', '-']);
      self.deepen(if absolute { by - self.depth } else { by });
    }
    self.display = match of("displaystyle").map(String::as_str) {
      Some(value) => value == "true",
      None => self.display && tag != "m:mtable",
    };
    self
  }

  /// The size TeX draws an element of text size `text` at.
  fn wanted(&self, text: f64) -> f64 {
    let size = text * self.share;
    if self.share < 1.0 {
      size.max(self.smallest.min(text))
    } else {
      size
    }
  }
}

/// Writes the sizes of `node`, which stands in an element drawn at `around` of `math-depth` `outer_depth`.
fn write(node: &mut NodeData, sizes: &Sizes, around: f64, outer_depth: i32, place: Place) {
  let NodeData::Element { tag, attributes, children } = node else {
    return;
  };
  if !tag.starts_with("m:") || tag == "m:merror" {
    return;
  }
  let mut place = place.inside(tag, attributes);
  if let Some(level) = attributes.as_mut().and_then(|a| a.get_mut("scriptlevel")) {
    // CSS sets it in place of a script's own +1 (MathML Core §2.1.6), so it counts from the parent's.
    *level = format!("{:+}", place.depth - outer_depth);
  }
  let of = |key: &str| Some(number(attributes.as_ref()?, key)? / place.share);
  let stated = match sizes.agreed {
    Agreed::On(size) => Some(size),
    _ => of(SIZE).or_else(|| of(RAW)),
  };
  if let Some(size) = stated.filter(|size| differ(*size, place.text)) {
    place.text = size;
  }
  if let Some(size) = of(BOX) {
    place.smallest = place.smallest.min(SMALLEST_SCRIPT * size * place.share);
  }
  let wanted = place.wanted(place.text);
  // The third script level of plain text stays CSS's, below TeX's 5pt, as in a formula nothing is sized in.
  let left_to_css = place.plain && place.script > 2 && !differ(place.text, 1.0);
  if stated.is_some() && differ(wanted, place.drawn) && !left_to_css {
    let attributes = attributes.get_or_insert_with(HashMap::default);
    match attributes.get(FENCE) {
      Some(needs) if wanted > place.drawn => {
        // "Thanks Peter Krautzberger" (MathML.pm:790): the font's larger glyphs, not a larger font.
        let (stretchy, symmetric) = (needs.contains("stretchy"), needs.contains("symmetric"));
        let size = em((100.0 * wanted / place.drawn + 1e-6).floor() / 100.0);
        attributes.remove("stretchy");
        for (key, on) in [("stretchy", stretchy), ("symmetric", symmetric)] {
          if on {
            attributes.insert(key.to_string(), "true".to_string());
          }
        }
        attributes.insert("minsize".to_string(), size.clone());
        attributes.insert("maxsize".to_string(), size);
      },
      _ => {
        attributes.insert("mathsize".to_string(), em(wanted / around));
        if place.depth != outer_depth {
          // Firefox ignores a relative size on an element of another `math-depth` than its parent's (151, 2026-12-22).
          attributes.insert("scriptlevel".to_string(), "+0".to_string());
          place.depth = outer_depth;
        }
        place.drawn = wanted;
        place.plain = false;
      },
    }
  }
  if let Some(attributes) = attributes
    && let Some(scale) = number(attributes, MEASURED)
    && let Some(width) = attributes.get_mut("width")
    && let Some(length) = width.strip_suffix("em").and_then(|w| w.parse::<f64>().ok())
  {
    *width = em(length * scale / (place.text * place.share));
  }
  for (i, (child, sizes)) in children.iter_mut().zip(&sizes.parts).enumerate() {
    write(
      child,
      sizes,
      place.drawn,
      place.depth,
      place.child(tag, attributes, i),
    );
  }
}

/// Writes the noted sizes of a converted formula, and leaves the formula's own for its `m:math` (`formula_size`).
pub(super) fn settle(formula: &mut NodeData, display: bool) {
  if !SIZED.get() {
    return;
  }
  let sizes = measure(formula, Place::start(1.0, display));
  let text = match sizes.agreed {
    Agreed::On(size) if differ(size, 1.0) => size,
    _ => 1.0,
  };
  write(formula, &sizes, text, 0, Place::start(text, display));
  if text != 1.0
    && let NodeData::Element { attributes, .. } = formula
  {
    // In em: "safari apparently ignores %" (MathML.pm:792).
    attributes
      .get_or_insert_with(HashMap::default)
      .insert(FORMULA.to_string(), em(text));
  }
}

/// `settle` for a symbol of Content MathML, which stands in no formula of its size.
pub(super) fn settle_alone(symbol: &mut NodeData) {
  let place = Place::start(1.0, false);
  let sizes = measure(symbol, place);
  write(symbol, &sizes, 1.0, 0, place);
}

/// The size `settle` found for the formula's `m:math`; `formula` may be its `m:semantics`.
pub(super) fn formula_size(formula: &NodeData) -> Option<String> {
  let NodeData::Element { tag, attributes, children } = formula else {
    return None;
  };
  if tag == "m:semantics" {
    return formula_size(children.first()?);
  }
  attributes.as_ref()?.get(FORMULA).cloned()
}

/// Drops the notes.
pub(super) fn clean(attributes: &mut HashMap<String, String>) {
  for key in [SIZE, BOX, RAW, FENCE, MEASURED] {
    attributes.remove(key);
  }
}
