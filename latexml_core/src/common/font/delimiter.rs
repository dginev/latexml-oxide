//! TeX's sizes of math delimiters and fractions, from the Computer Modern TFMs plain TeX and LaTeX load for math
//! (fontmath.ltx: family 0 `cmr`, 1 `cmmi`, 2 `cmsy` at the text, script and scriptscript sizes; 3 `cmex10`). Under
//! amsmath, family 3's script sizes are `cmex7` (amsmath.sty:109-112), which this leaves out: a script-size fraction
//! rule is cmex10's 0.40pt here where it is cmex7's 0.34pt there.
//!
//! tex.web §706-714 `var_delimiter` picks a delimiter's variant for a height, §743-748 `make_fraction` sets a
//! generalized fraction and §762 `make_left_right` sizes a `\left…\right` pair. Sizes are in scaled points; `k` scales
//! the 10pt design sizes to the document's (`\normalsize` over 10pt), the scaling the standard metrics use.
use std::cell::RefCell;

use rustc_hash::FxHashMap;

use super::tfm::{Tfm, tfm_for};

/// A math size: tex.web's `cur_size` (§699), 0 text, 1 script, 2 scriptscript.
pub type MathSize = usize;

/// The math size of a math style (tex.web §703): display and text set at the text size.
pub fn math_size_of_style(style: &str) -> MathSize {
  match style {
    "script" => 1,
    "scriptscript" => 2,
    _ => 0,
  }
}

/// The scale `k` of a font `size_pt` large in math style `style`: its size over the style's 10pt design size.
pub fn design_scale(size_pt: f64, style: &str) -> f64 {
  size_pt / design_pt(math_size_of_style(style))
}

/// The 10pt design size of a math style's font (fontmath.ltx `\DeclareMathSizes{10}{10}{7}{5}`).
fn design_pt(size: MathSize) -> f64 { [10.0, 7.0, 5.0][size.min(2)] }

/// The font of family `fam` at math size `size` and its size in sp; `None` for a family LaTeX does not preset.
pub(super) fn family_font(fam: u32, size: MathSize, k: f64) -> Option<(std::rc::Rc<Tfm>, i64)> {
  let pt = design_pt(size);
  let (name, at) = match fam {
    0 => (format!("cmr{pt}"), pt),
    1 => (format!("cmmi{pt}"), pt),
    2 => (format!("cmsy{pt}"), pt),
    // `\DeclareSymbolFont{largesymbols}{OMX}{cmex}{m}{n}`: cmex10 at every size of a 10pt document (amsmath's cmex7
    // script fonts left out).
    3 => ("cmex10".to_string(), 10.0),
    _ => return None,
  };
  Some((tfm_for(&name)?, (at * k * 65536.0).round() as i64))
}

thread_local! {
  /// [`mathsy`] memoized: every inter-atom space reads the quad (`math_bearing_of_types`).
  static MATHSY: RefCell<FxHashMap<(usize, MathSize, u64), i64>> = RefCell::default();
}

/// Forgets the memoized [`mathsy`] values with the TFMs they were read from (`tfm::reset_tfm_cache`).
pub(super) fn reset_mathsy() { MATHSY.with(|memo| memo.borrow_mut().clear()); }

/// `\fontdimen n` (1-based) of `\textfont2`/`\scriptfont2`/`\scriptscriptfont2` (tex.web §700 `mathsy`), 0 without the
/// TFM.
pub fn mathsy(n: usize, size: MathSize, k: f64) -> i64 {
  MATHSY.with(|memo| {
    *memo
      .borrow_mut()
      .entry((n, size, k.to_bits()))
      .or_insert_with(|| {
        family_font(2, size, k)
          .and_then(|(tfm, at)| tfm.parameters_at(at).get(n - 1).copied())
          .unwrap_or(0)
      })
  })
}

/// `\fontdimen n` of `\textfont3` (tex.web §701 `mathex`): `default_rule_thickness` is the eighth.
pub fn mathex(n: usize, size: MathSize, k: f64) -> i64 {
  family_font(3, size, k)
    .and_then(|(tfm, at)| tfm.parameters_at(at).get(n - 1).copied())
    .unwrap_or(0)
}

/// amsmath's `\fontdimen8\scriptfont3`: under its `cmex10=7` default (amsmath.sty:109-114) family 3 is cmex7, 8, 9 or
/// 10 by the script size, where the kernel keeps cmex10 ([`mathex`]).
pub fn amsmath_script_rule(k: f64) -> i64 {
  let at = design_pt(1) * k;
  let design = (at.floor() as usize).clamp(7, 10);
  tfm_for(&format!("cmex{design}"))
    .and_then(|tfm| {
      tfm
        .parameters_at((at * 65536.0).round() as i64)
        .get(7)
        .copied()
    })
    .unwrap_or_else(|| mathex(8, 1, k))
}

/// Width (with the italic correction, tex.web §752), height and depth of character `c` of family `fam` at math size
/// `size`.
pub fn math_char_dims(fam: u32, c: u32, size: MathSize, k: f64) -> Option<(i64, i64, i64)> {
  let (font, at) = family_font(fam, size, k)?;
  char_box(&font, at, c)
}

/// [`math_char_dims`] of a character given by its number, in math style `style` of a font `size_pt` large; `op` for class
/// 1, set by tex.web §749 `make_op`: the next larger variant in display style, centred on the axis.
pub fn math_number_dims(
  fam: u32,
  c: u32,
  op: bool,
  style: &str,
  size_pt: f64,
) -> Option<(i64, i64, i64)> {
  let size = math_size_of_style(style);
  let k = design_scale(size_pt, style);
  let (font, at) = family_font(fam, size, k)?;
  let c = match font.char_tag_rem(c) {
    Some((2, larger)) if op && style == "display" => u32::from(larger),
    _ => c,
  };
  let (w, h, d) = char_box(&font, at, c)?;
  if !op {
    return Some((w, h, d));
  }
  let shift = half(h - d) - mathsy(22, size, k);
  Some((w, h - shift, d + shift))
}

/// tex.web §716 `mu_mult`: a mu length `x` (sp of mu) in the math unit `m` (sp per mu), whose fraction
/// `xn_over_d` truncates toward zero.
pub fn mu_mult(x: i64, m: i64) -> i64 { m.div_euclid(65536) * x + x * m.rem_euclid(65536) / 65536 }

/// tex.web §100 `half`.
pub fn half(x: i64) -> i64 { if x % 2 != 0 { (x + 1) / 2 } else { x / 2 } }

/// tex.web §706 `var_delimiter`: width, height and depth of the variant of delimiter code `code` (a 24-bit `\delcode`,
/// small family and character, large family and character) whose height plus depth reaches `v`, centred on the
/// axis; `None` for the null delimiter, whose box is `\nulldelimiterspace` wide.
pub fn var_delimiter(code: u32, size: MathSize, v: i64, k: f64) -> Option<(i64, i64, i64)> {
  let mut best: Option<(std::rc::Rc<Tfm>, i64, u32)> = None;
  let mut extensible = false;
  let mut w = 0;
  'found: for (z, x) in [
    ((code >> 20) & 15, (code >> 12) & 255),
    ((code >> 8) & 15, code & 255),
  ] {
    if z == 0 && x == 0 {
      continue;
    }
    // §707: the family at the current size, then each smaller math size down to the text size.
    for s in (0..=size).rev() {
      let Some((font, at)) = family_font(z, s, k) else {
        continue;
      };
      let mut y = x;
      // §708: the character's charlist, until a variant is large enough.
      while let Some((tag, rem)) = font.char_tag_rem(y) {
        if tag == 3 {
          best = Some((font.clone(), at, y));
          extensible = true;
          break 'found;
        }
        let (_, h, d) = font.char_dims(y, at)?;
        if h + d > w {
          best = Some((font.clone(), at, y));
          w = h + d;
          if w >= v {
            break 'found;
          }
        }
        if tag != 2 {
          break;
        }
        y = u32::from(rem);
      }
    }
  }
  let (font, at, c) = best?;
  let (width, height, depth) = if extensible {
    extensible_box(&font, at, c, v)?
  } else {
    char_box(&font, at, c)?
  };
  let shift = half(height - depth) - mathsy(22, size, k);
  Some((width, height - shift, depth + shift))
}

/// tex.web §709 `char_box`: the width includes the italic correction.
fn char_box(font: &Tfm, at: i64, c: u32) -> Option<(i64, i64, i64)> {
  let (w, h, d) = font.char_dims(c, at)?;
  Some((w + font.char_italic(c, at), h, d))
}

/// tex.web §713-714: an extensible delimiter built of its recipe's pieces until its height plus depth reaches `v`; the
/// box is as high as its topmost piece.
fn extensible_box(font: &Tfm, at: i64, c: u32, v: i64) -> Option<(i64, i64, i64)> {
  let (_, rem) = font.char_tag_rem(c)?;
  let [top, mid, bot, rep] = font.extensible(rem)?.map(u32::from);
  let hpd = |c: u32| font.char_dims(c, at).map_or(0, |(_, h, d)| h + d);
  let u = hpd(rep);
  let (width, ..) = char_box(font, at, rep)?;
  let mut w = [bot, mid, top]
    .iter()
    .filter(|&&c| c != 0)
    .map(|&c| hpd(c))
    .sum::<i64>();
  let mut n = 0;
  if u > 0 {
    while w < v {
      w += u;
      n += 1;
      if mid != 0 {
        w += u;
      }
    }
  }
  // The last piece stacked sets the box's height (§711 `stack_into_box`).
  let last = [top, rep, mid, rep, bot]
    .into_iter()
    .zip([top != 0, n > 0, mid != 0, n > 0, bot != 0])
    .find_map(|(c, stacked)| stacked.then_some(c));
  let height = last
    .and_then(|c| font.char_dims(c, at))
    .map_or(0, |(_, h, _)| h);
  Some((width, height, w - height))
}

/// tex.web §762 `make_left_right`: the height plus depth a `\left`/`\middle`/`\right` delimiter must reach around a
/// subformula `max_h` high and `max_d` deep, under `\delimiterfactor` and `\delimitershortfall`.
pub fn left_right_target(
  max_h: i64,
  max_d: i64,
  size: MathSize,
  k: f64,
  factor: i64,
  shortfall: i64,
) -> i64 {
  let axis = mathsy(22, size, k);
  let delta2 = max_d + axis;
  let delta1 = (max_h + max_d - delta2).max(delta2);
  ((delta1 / 500) * factor).max(delta1 + delta1 - shortfall)
}

/// tex.web §743-746 `make_fraction`'s height and depth for a numerator `num` and denominator `den` (height, depth)
/// in a display or other style, `thickness` the rule's (`None`: `default_rule_thickness`).
pub fn fraction_height_depth(
  num: (i64, i64),
  den: (i64, i64),
  display: bool,
  thickness: Option<i64>,
  size: MathSize,
  k: f64,
) -> (i64, i64) {
  let thickness = thickness.unwrap_or_else(|| mathex(8, size, k));
  let (mut shift_up, mut shift_down) = if display {
    (mathsy(8, size, k), mathsy(11, size, k))
  } else if thickness != 0 {
    (mathsy(9, size, k), mathsy(12, size, k))
  } else {
    (mathsy(10, size, k), mathsy(12, size, k))
  };
  let ((_, num_d), (den_h, _)) = (num, den);
  if thickness == 0 {
    // §745
    let clr = if display { 7 } else { 3 } * mathex(8, size, k);
    let delta = half(clr - ((shift_up - num_d) - (den_h - shift_down)));
    if delta > 0 {
      shift_up += delta;
      shift_down += delta;
    }
  } else {
    // §746
    let clr = if display { 3 * thickness } else { thickness };
    let delta = half(thickness);
    let axis = mathsy(22, size, k);
    let delta1 = clr - ((shift_up - num_d) - (axis + delta));
    let delta2 = clr - ((axis - delta) - (den_h - shift_down));
    if delta1 > 0 {
      shift_up += delta1;
    }
    if delta2 > 0 {
      shift_down += delta2;
    }
  }
  (shift_up + num.0, den.1 + shift_down)
}

/// The delimiter code of a delimiter glyph as plain TeX and fontmath.ltx declare it (fontmath.ltx:162-173, 457-500;
/// the `\delcode`s of plain.tex:178-186): small family and character, large family and character.
pub fn delimiter_code(glyph: char) -> Option<u32> {
  Some(match glyph {
    '(' => 0x028300,
    ')' => 0x029301,
    '[' => 0x05B302,
    ']' => 0x05D303,
    '/' => 0x02F30E,
    '|' => 0x26A30C,
    '\\' => 0x26E30F,
    '{' => 0x266308,
    '}' => 0x267309,
    '\u{230A}' => 0x262304, // \lfloor
    '\u{230B}' => 0x263305,
    '\u{2308}' => 0x264306, // \lceil
    '\u{2309}' => 0x265307,
    '\u{27E8}' => 0x26830A, // \langle
    '\u{27E9}' => 0x26930B,
    '\u{2016}' => 0x26B30D, // \Vert
    '\u{2191}' => 0x222378, // \uparrow
    '\u{2193}' => 0x223379,
    '\u{2195}' => 0x26C33F,
    '\u{21D1}' => 0x22A37E, // \Uparrow
    '\u{21D3}' => 0x22B37F,
    '\u{21D5}' => 0x26D377,
    '\u{27EE}' => 0x33A33A, // \lgroup
    '\u{27EF}' => 0x33B33B,
    '\u{23B0}' => 0x37A340, // \lmoustache
    '\u{23B1}' => 0x37B341,
    _ => return None,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn half_rounds_odd_up() {
    assert_eq!(half(5), 3);
    assert_eq!(half(-5), -2);
    assert_eq!(half(4), 2);
  }

  #[test]
  fn reset_tfm_cache_forgets_mathsy() {
    mathsy(6, 0, 1.0);
    assert_eq!(MATHSY.with(|memo| memo.borrow().len()), 1);
    super::super::tfm::reset_tfm_cache();
    assert!(MATHSY.with(|memo| memo.borrow().is_empty()));
  }
}
