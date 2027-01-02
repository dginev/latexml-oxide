//! pgfmath.code.tex — PGF math operations accelerator
//! Perl: pgfmath.code.tex.ltxml (737 lines)
//!
//! Replaces TeX-level pgfmath operations with native Rust implementations
//! for better precision and performance. Without this, pgf math runs in
//! TeX's fixed-point arithmetic which has different rounding behavior.
use latexml_core::common::{
  dimension::fixedformat,
  numeric_ops::{
    MAX_DIMEN, UNITY, UNITY_F64, fixpoint_unit_checked, round_decimals, scale_by_factor,
  },
};

use crate::prelude::*;

mod pgf_macros;
pub(crate) use pgf_macros::needs_pgfs_parser;

const PI: f64 = std::f64::consts::PI;
const E_CONST: f64 = std::f64::consts::E;
const LOG2: f64 = std::f64::consts::LN_2;
const LOG10: f64 = std::f64::consts::LN_10;
const MAX_PGF_NUMBER: f64 = 16383.99998;
/// `\maxdimen` in points, 2^30−1 sp (tex.web §421).
const MAX_DIMEN_POINTS: f64 = 1_073_741_823.0 / 65536.0;

/// Whether TeX would stop on "Dimension too large" holding `points`: past 2^30−1 sp after its rounding of the
/// fraction (tex.web §452-453, §461), so `16383.99999pt` is `\maxdimen` (1811.10950, the invclip idiom).
fn exceeds_max_dimen(points: f64) -> bool { (points * 65536.0).round().abs() >= 1_073_741_824.0 }

/// pgf's fpu computes in floats (pgflibraryfpu.code.tex:29-46): no TeX dimension holds its result (2109.14286).
fn fpu_active() -> bool { pgfkeys_code_tex::newif_true("\\ifpgfmathfloatparseactive") }

/// Whether pgf's division sees `b` as zero. pgf divides dimensions: the divisor is a length first (`\pgfmath@y=#2pt`,
/// basic.code.tex:66-80; `\pgfmath@x#1pt`, trigonometric.code.tex:206-217; `mod` divides sp counts, :271-281), so one
/// that rounds to 0 sp is zero to it — `reciprocal(0.000001)`, `5/0.000001` and `mod(5,0.000001)` are 1.0, 5.0 and 5.0
/// in pdflatex, and `sec(90)` and `cot(180)` are 1.0 and -1.0, where pgf's sine table gives an exact 0 and `f64` a
/// ~1e-16. The fpu divides floats, where only 0 is zero (`1/0.000001` is 1e6 there).
fn zero_divisor(b: f64) -> bool {
  if fpu_active() {
    b == 0.0
  } else {
    (b * 65536.0).round() == 0.0
  }
}

/// `<number><unit>` as pgf's scan into `\pgfmath@x` reads it, in the fpu too: past `\maxdimen` "Dimension too large"
/// (tex.web §460) and `\maxdimen` kept.
fn scanned_dimension(number: f64, unit: &str) -> f64 {
  let points = pgfmath_convert(number, unit);
  if !exceeds_max_dimen(points) {
    return points;
  }
  report_pgfmath_error(
    "pgfmath",
    "overflow",
    &format!("Dimension too large: {points}. Input was: {number}{unit}"),
  );
  MAX_DIMEN_POINTS.copysign(points)
}

// ==================== Result Formatting ====================

/// Format a RAW pgfmath result, as set by pgf's internal `@`-suffixed
/// functions (e.g. `\pgfmathmod@`, the trig used by
/// `\pgfmathanglebetweenpoints`). Real pgf's `\pgfmath@tonumber`
/// (`\expandafter\Pgf@geT\the<dimen>`) converts a dimension (e.g. `0.0pt`) to
/// `"0.0"` preserving the decimal dot. Delimited parameter scanners like
/// `\pgfplotscolormap@floor@unforgiving#1.#2\relax` require the dot.
/// Perl pgfmath.code.tex.ltxml:85-90 strips `.0`, which latexml-oxide diverges
/// from (surpass, OXIDIZED_DESIGN) to match real pgf.
///
/// Note: previously 2201.09268's bisection in `\pgfmathpointintersectionoflineandarc`
/// needed bare integers, but batch 56ac replaced that bisection with a closed-form
/// binding (KNOWN_PERL_ERRORS #210).
fn pgfmath_result_str(value: f64) -> String {
  if value.is_nan() || value.is_infinite() {
    return "0.0".to_string();
  }
  let clamped = value.clamp(-MAX_PGF_NUMBER, MAX_PGF_NUMBER);
  if clamped == (clamped as i64) as f64 {
    return format!("{}.0", clamped as i64);
  }
  let mut s = format!("{:.5}", clamped);
  // Strip trailing zeros after the decimal point, preserving at least one digit after the dot.
  if s.contains('.') {
    while s.ends_with('0') && !s.ends_with(".0") {
      s.pop();
    }
  }
  s
}

// ==================== pgf's dimension arithmetic ====================

/// A pgfmath value as pgf holds it, in a TeX dimension register (`\pgfmath@x=#1pt`): scaled points. pgf's functions
/// scan each operand as `#1pt` (tex.web §102 `round_decimals`), compute on the integers and print the result with
/// `\the` (`\pgfmath@returnone`, §103 `print_scaled`), so the natives compute on these to give pgf's digits (DG
/// 2026-12-05). Perl computes in f64 (pgfmath.code.tex.ltxml:182-218, :575, :638; KNOWN_PERL_ERRORS #1391): a 1sp
/// drift between two corner anchors of a `rounded rectangle` sent its border anchor down a 2sp segment whose
/// intersection overflowed (2609.20331). In f64 rounded to five decimals, the cloud shape's border-anchor binary search
/// (pgflibraryshapes.symbols.code.tex:1236-1292, ending on `\ifdim\p pt=\s pt`) rounded its midpoint up to its end
/// forever: Fatal on 2606.26406 and 2508.07407 (KNOWN_PERL_ERRORS #461).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Sp(i64);

impl Sp {
  const ZERO: Sp = Sp(0);
  const ONE: Sp = Sp(UNITY);

  /// A dimension as TeX's `scan_dimen` ends it: past `max_dimen` the Error "Dimension too large" and `max_dimen`,
  /// negated only for a sign that was scanned (tex.web §448, §453, §460) — `div(304,0.00651)` is 16383 in pdflatex,
  /// and `-16000-1000` is +16383.99998, its sign held in the register, not scanned.
  fn scanned(sp: i64, negative: bool) -> Sp {
    if sp.abs() <= MAX_DIMEN {
      return Sp(sp);
    }
    report_pgfmath_error(
      "pgfmath",
      "overflow",
      &format!("Dimension too large: {}", fixedformat(sp, None)),
    );
    Sp(if negative { -MAX_DIMEN } else { MAX_DIMEN })
  }

  /// `\pgfmath@returnone\pgfmath@x` (pgfmathutil.code.tex:280-284): the register assigned to itself, which TeX's
  /// `scan_dimen` clamps — a sum or a reciprocal past `max_dimen` (`\advance` never checks, §1238) ends there.
  fn returned(self) -> Sp { Sp::scanned(self.0, false) }

  /// `#1pt` of a value: its magnitude rounded half up (tex.web §102), its sign apart (§448).
  fn of(points: f64) -> Sp { Sp::scanned((points * UNITY_F64).round() as i64, points < 0.0) }

  /// `<int>.<digits>pt`, the integer part already a magnitude.
  fn decimal(negative: bool, int: i64, digits: &[u8]) -> Sp {
    let sp = int
      .saturating_mul(UNITY)
      .saturating_add(round_decimals(digits));
    Sp::scanned(if negative { -sp } else { sp }, negative)
  }

  /// `±I.DDDDD`, given in units of 1e-5 (a pgf table entry, a `sqrt` root), as `#1pt` scans it.
  fn five_places(value: i64) -> Sp {
    let magnitude = value.unsigned_abs();
    let mut digits = [b'0'; 5];
    let mut rest = magnitude % 100_000;
    for digit in digits.iter_mut().rev() {
      *digit = b'0' + (rest % 10) as u8;
      rest /= 10;
    }
    Sp::decimal(value < 0, (magnitude / 100_000) as i64, &digits)
  }

  fn points(self) -> f64 { self.0 as f64 / UNITY_F64 }

  /// `\pgfmath@tonumber`: the value as `\the` prints it, without its `pt`.
  fn printed(self) -> String { fixedformat(self.0, None) }

  /// The digits `\the` prints after the point (tex.web §103 `print_scaled`, at least one, at most five), unallocated.
  fn fraction_digits(self) -> ([u8; 5], usize) {
    let (mut digits, mut places) = ([b'0'; 5], 0);
    let (mut s, mut delta) = (10 * (self.0.abs() % UNITY) + 5, 10);
    loop {
      if delta > UNITY {
        s += 0x8000 - 50000;
      }
      digits[places] = b'0' + (s / UNITY) as u8;
      places += 1;
      s = 10 * (s % UNITY);
      delta *= 10;
      if s <= delta {
        return (digits, places);
      }
    }
  }

  /// The integer part `\the` prints, which a count assignment reads up to the `.`.
  fn whole(self) -> i64 { self.0 / UNITY }

  /// The fraction after that `.`, a positive dimension (pgf's `\afterassignment\pgfmath@xa`).
  fn fraction(self) -> Sp { Sp(self.0.abs() % UNITY) }

  /// `\pgfmath@x=\pgfmath@tonumber{factor}\pgfmath@x` (tex.web §455).
  fn times(self, factor: Sp) -> Sp { Sp::scanned(scale_by_factor(self.0, factor.0), factor.0 < 0) }

  /// `\divide` by a count, truncated (§1240, §106); by 0 TeX's "Arithmetic overflow" leaves the register.
  fn over(self, n: i64) -> Sp { if n == 0 { self } else { Sp(self.0 / n) } }

  fn abs(self) -> Sp { Sp(self.0.abs()) }
}

impl std::ops::Add for Sp {
  type Output = Sp;
  fn add(self, other: Sp) -> Sp { Sp(self.0.saturating_add(other.0)) }
}

impl std::ops::Sub for Sp {
  type Output = Sp;
  fn sub(self, other: Sp) -> Sp { Sp(self.0.saturating_sub(other.0)) }
}

impl std::ops::Neg for Sp {
  type Output = Sp;
  fn neg(self) -> Sp { Sp(-self.0) }
}

/// A primitive's operand (`\pgfmathadd@{#1}{#2}`), read as pgf's `\pgfmath@x=#1pt\relax` reads it
/// (pgfmathfunctions.basic.code.tex:562-564): a plain number directly, clamped as TeX's `arith_error` clamps (§460); any
/// other scanned from the input, so a `\@gobbletwo` ending it takes the `pt` (yquant-shapes.tex:240, 2504.06175).
fn pgfmath_operand(text: &Tokens) -> Result<Sp> {
  if let Some(value) = plain_pgf_number(text) {
    return Ok(Sp::of(value.clamp(-MAX_PGF_NUMBER, MAX_PGF_NUMBER)));
  }
  let mut scanned = text.clone().unlist();
  scanned.extend([T_LETTER!("p"), T_LETTER!("t"), T_RELAX!()]);
  unread_vec(scanned);
  let dimension = read_dimension()?;
  match read_token()? {
    Some(token) if token == T_RELAX!() => {},
    Some(token) => unread_one(token),
    None => {},
  }
  Ok(Sp(dimension.value_of()))
}

/// pgf's `\pgfmath@small@number`, 0.00002pt: where its long division stops (pgfmathfunctions.basic.code.tex:102).
const PGF_SMALL_NUMBER: Sp = Sp(1);

/// pgf's `divide` (pgfmathfunctions.basic.code.tex:66-100): a whole divisor divides the scaled points as TeX's
/// `\divide` does, truncating toward zero (§1240 → §106 `x_over_n`), so an interval halved to 1sp has its midpoint at
/// its start; a divisor below 1pt multiplies by its `reciprocal`; any other is pgf's long division, digit by digit.
/// A zero divisor leaves the dividend ([`pgfmath_divide`]).
fn pgf_divide(x: Sp, y: Sp) -> Sp {
  if y == Sp::ZERO {
    return Sp::of(pgfmath_divide(x.points(), 0.0));
  }
  if y.fraction() == Sp::ZERO {
    return x.over(y.whole());
  }
  let quotient = if y.abs() < Sp::ONE {
    x.abs().times(pgf_reciprocal(y.abs()))
  } else {
    pgf_long_division(x.abs(), y.abs())
  };
  if (x.0 < 0) != (y.0 < 0) {
    -quotient
  } else {
    quotient
  }
  .returned()
}

/// `\pgfmathresult` as `\pgfmathdivide@@` writes it (pgfmathfunctions.basic.code.tex:104-146): its whole part, whether
/// its point is written, and the digits after it, of which `scan_dimen` reads the first 17 (tex.web §452).
#[derive(Default)]
struct QuotientText {
  whole:  i64,
  point:  bool,
  digits: [u8; 17],
  places: usize,
}

impl QuotientText {
  /// `\edef\pgfmathresult{\pgfmathresult\the\c@pgfmath@counta}`: all the count's decimal digits, after the whole part
  /// or after the point (a count before the point has several, 151 in `500/3.3`).
  fn append(&mut self, count: i64) {
    let mut buffer = [0u8; 20];
    let mut start = buffer.len();
    let mut rest = count;
    loop {
      start -= 1;
      buffer[start] = b'0' + (rest % 10) as u8;
      rest /= 10;
      if rest == 0 {
        break;
      }
    }
    for &digit in &buffer[start..] {
      if !self.point {
        self.whole = self
          .whole
          .saturating_mul(10)
          .saturating_add(i64::from(digit - b'0'));
      } else {
        if let Some(slot) = self.digits.get_mut(self.places) {
          *slot = digit;
        }
        self.places += 1;
      }
    }
  }

  /// The text read as `pt`.
  fn value(&self) -> Sp { Sp::decimal(false, self.whole, &self.digits[..self.places.min(17)]) }

  /// `\pgfmathdivide@advance@last@digit` (:148-176): a unit of the last place written, the fifth at most, added
  /// (`\advance`), and the sum written back as `\the` prints it, a zero fraction as no digit.
  fn carry(&mut self) {
    let unit = match self.places {
      0 => Sp::ONE,
      places => Sp::decimal(false, 0, &b"00001"[5 - places.min(5)..]),
    };
    let sum = self.value() + unit;
    self.whole = sum.whole();
    let (fraction, places) = sum.fraction_digits();
    self.places = if sum.fraction() == Sp::ZERO {
      0
    } else {
      places
    };
    self.digits[..places].copy_from_slice(&fraction[..places]);
  }
}

/// pgf's `\pgfmathdivide@@` (pgfmathfunctions.basic.code.tex:104-146): the quotient's decimal digits, the divisor
/// divided by ten through its printed form (`\pgfmathdivide@dimenbyten`, :180-191) at each place, and a count of 10
/// or more behind the point carried into the place before it (`\pgfmathdivide@advance@last@digit`, :148-176).
fn pgf_long_division(mut x: Sp, mut y: Sp) -> Sp {
  let mut quotient = QuotientText::default();
  while PGF_SMALL_NUMBER < x && PGF_SMALL_NUMBER < y {
    if y > x {
      quotient.point = true;
      // `\pgfmathdivide@dimenbyten`: the printed point moved one place left, read back.
      let (int, (fraction, places)) = (y.whole(), y.fraction_digits());
      let mut digits = [b'0'; 6];
      digits[0] = b'0' + (int % 10) as u8;
      digits[1..=places].copy_from_slice(&fraction[..places]);
      y = Sp::decimal(false, int / 10, &digits[..=places]);
      if y > x {
        quotient.append(0);
      }
    } else {
      let mut count = x.0 / y.0;
      x = x - Sp(count * y.0);
      if quotient.point && count > 9 {
        quotient.carry();
        count -= 10;
        if count == 0 {
          continue;
        }
      }
      quotient.append(count);
    }
  }
  quotient.value()
}

/// pgf's `reciprocal` (pgfmathfunctions.basic.code.tex:194-243): `1/y` from the digits of `y` as printed, an integer
/// by `\divide`, otherwise `10^9` divided by its leading digits, the remainder scaled back by `\divide` or by 0.1 four
/// times.
fn pgf_reciprocal(y: Sp) -> Sp {
  let negative = y < Sp::ZERO;
  let int = y.abs().whole();
  let (fraction, places) = y.fraction_digits();
  let mut padded = [b'0'; 5];
  padded[..places].copy_from_slice(&fraction[..places]);
  let signed = |places: usize| {
    let value = padded[..places]
      .iter()
      .fold(int, |value, digit| 10 * value + i64::from(digit - b'0'));
    if negative { -value } else { value }
  };
  if padded.iter().all(|&digit| digit == b'0') {
    return Sp::ONE.over(if negative { -int } else { int });
  }
  let large = !negative && int > 100;
  let leading = signed(if large { 3 } else { 5 });
  let quotient = 1_000_000_000 / leading;
  let whole = quotient / 10_000;
  let rest = Sp((quotient - whole * 10_000) * UNITY);
  let rest = if large {
    rest.over(1_000_000)
  } else {
    let tenth = Sp::of(0.1);
    rest.times(tenth).times(tenth).times(tenth).times(tenth)
  };
  (Sp::scanned(whole * UNITY, whole < 0) + rest).returned()
}

/// pgf's `mod` (pgfmathfunctions.basic.code.tex:263-278): the dividend less the divisor times their truncated quotient
/// in scaled points; a zero divisor leaves the dividend. Its `Mod` (:286-297) adds the divisor to a negative result.
fn pgf_mod(x: Sp, y: Sp, never_negative: bool) -> Sp {
  if y == Sp::ZERO {
    return Sp::of(pgfmath_divide(x.points(), 0.0));
  }
  let rest = x - Sp(y.0 * (x.0 / y.0));
  if never_negative && rest < Sp::ZERO {
    rest + y
  } else {
    rest
  }
}

/// pgf's `ln` (pgfmathfunctions.basic.code.tex:303-437): the argument halved or doubled into (1/2, 2] by a power of
/// two, then a fifth-degree polynomial, plus that power, times ln 2. `None` for an argument not above 0, where pgf
/// errs.
fn pgf_ln(x: Sp) -> Option<Sp> {
  if x <= Sp::ZERO {
    return None;
  }
  let pt = |value: f64| Sp::of(value);
  let power: i64 = if x > pt(2.0) {
    // Divided by 2^k for the least k with x < 2^(k+1)pt, at most 13.
    (1..13).find(|k| x < Sp(UNITY << (k + 1))).unwrap_or(13)
  } else if x < Sp::ONE {
    let above = |exponent: i32| x > Sp::of(2_f64.powi(-exponent));
    let pick = |test: bool, yes: i64, no: i64| if test { yes } else { no };
    if above(7) {
      if above(3) {
        pick(above(1), -1, -2)
      } else if above(5) {
        pick(above(4), -3, -4)
      } else {
        pick(above(6), -5, -6)
      }
    } else if above(11) {
      if above(9) {
        pick(above(8), -7, -8)
      } else {
        pick(above(10), -9, -10)
      }
    } else if above(13) {
      pick(x > pt(0.0002441406256), -11, -12)
    } else {
      -13
    }
  } else {
    0
  };
  let x = if power >= 0 {
    x.over(1 << power)
  } else {
    Sp(x.0 << -power)
  };
  let mut sum = x.times(pt(0.04300521312)) - pt(0.4025153233);
  for coefficient in [1.589480044, -3.489886985, 5.047861502, -2.787927935] {
    sum = sum.times(x) + pt(coefficient);
  }
  Some((sum + Sp(power * UNITY)).times(pt(PGF_LN_2)))
}

/// pgf's `exp` (pgfmathfunctions.basic.code.tex:461-487): the Taylor series of `e^|x|` term by term until the sum stops
/// changing, the reciprocal of it for a negative `x`, and 1sp below -9.
fn pgf_exp(x: Sp) -> Sp {
  if x < Sp::of(-9.0) {
    return Sp(1);
  }
  let magnitude = x.abs();
  let (mut sum, mut term) = (Sp::ONE, Sp::ONE);
  for n in 1.. {
    term = term.over(n).times(magnitude);
    let next = sum + term;
    if next == sum {
      break;
    }
    sum = next;
  }
  if x < Sp::ZERO {
    pgf_reciprocal(sum)
  } else {
    sum
  }
}

/// pgf's `pow` (pgfmathfunctions.basic.code.tex:666-708): `0^0` is 1, `0^y` 0; a whole exponent by repeated squaring
/// (of the reciprocal for a negative one), any other `exp(y·ln x)`. `None` where `ln` errs.
fn pgf_pow(x: Sp, y: Sp) -> Option<Sp> {
  if x == Sp::ZERO {
    return Some(if y == Sp::ZERO { Sp::ONE } else { Sp::ZERO });
  }
  if y.fraction() != Sp::ZERO {
    return Some(pgf_exp(pgf_ln(x)?.times(y)));
  }
  let mut count = y.whole();
  let mut base = x;
  if count < 0 {
    count = -count;
    base = pgf_reciprocal(x);
  }
  let mut power = Sp::ONE;
  while count > 0 {
    if count % 2 == 1 {
      power = base.times(power);
    }
    if count > 1 {
      base = base.times(base);
    }
    count /= 2;
  }
  Some(power)
}

/// pgf's cosine table, `\pgfmath@cos@0` to `\pgfmath@cos@180` in 1e-5 (pgfmathfunctions.trigonometric.code.tex:417-507).
#[rustfmt::skip]
const PGF_COS_TABLE: [i32; 181] = [
  100000, 99985, 99939, 99863, 99756, 99619, 99452, 99255, 99027, 98769, 98481, 98163,
  97815, 97437, 97030, 96593, 96126, 95630, 95106, 94552, 93969, 93358, 92718, 92050,
  91355, 90631, 89879, 89101, 88295, 87462, 86603, 85717, 84805, 83867, 82904, 81915,
  80902, 79864, 78801, 77715, 76604, 75471, 74314, 73135, 71934, 70711, 69466, 68200,
  66913, 65606, 64279, 62932, 61566, 60182, 58779, 57358, 55919, 54464, 52992, 51504,
  50000, 48481, 46947, 45399, 43837, 42262, 40674, 39073, 37461, 35837, 34202, 32557,
  30902, 29237, 27564, 25882, 24192, 22495, 20791, 19081, 17365, 15643, 13917, 12187,
  10453, 8716, 6976, 5234, 3490, 1745, 0, -1745, -3490, -5234, -6976, -8716,
  -10453, -12187, -13917, -15643, -17365, -19081, -20791, -22495, -24192, -25882, -27564, -29237,
  -30902, -32557, -34202, -35837, -37461, -39073, -40674, -42262, -43837, -45399, -46947, -48481,
  -50000, -51504, -52992, -54464, -55919, -57358, -58779, -60182, -61566, -62932, -64279, -65606,
  -66913, -68200, -69466, -70711, -71934, -73135, -74314, -75471, -76604, -77715, -78801, -79864,
  -80902, -81915, -82904, -83867, -84805, -85717, -86603, -87462, -88295, -89101, -89879, -90631,
  -91355, -92050, -92718, -93358, -93969, -94552, -95106, -95630, -96126, -96593, -97030, -97437,
  -97815, -98163, -98481, -98769, -99027, -99255, -99452, -99619, -99756, -99863, -99939, -99985,
  -100000,
];

/// pgf's `\pgfmath@atan@0` to `\pgfmath@atan@1000`, `atan(k/1000)` in degrees, in 1e-5 (pgfmathfunctions.trigonometric.code.tex:563-1063).
#[rustfmt::skip]
const PGF_ATAN_TABLE: [i32; 1001] = [
  0, 5729, 11459, 17188, 22918, 28647, 34377, 40106, 45835, 51564, 57293, 63022,
  68751, 74480, 80208, 85937, 91665, 97393, 103121, 108848, 114576, 120303, 126030, 131757,
  137483, 143209, 148935, 154661, 160386, 166111, 171835, 177560, 183284, 189007, 194730, 200453,
  206175, 211897, 217619, 223340, 229061, 234781, 240500, 246220, 251938, 257657, 263374, 269092,
  274808, 280524, 286240, 291955, 297669, 303383, 309097, 314809, 320521, 326232, 331943, 337653,
  343363, 349071, 354779, 360487, 366193, 371899, 377604, 383308, 389012, 394715, 400417, 406118,
  411819, 417518, 423217, 428915, 434612, 440308, 446004, 451698, 457392, 463084, 468776, 474467,
  480157, 485846, 491534, 497221, 502907, 508592, 514276, 519959, 525641, 531322, 537002, 542681,
  548359, 554035, 559711, 565385, 571059, 576731, 582402, 588072, 593741, 599409, 605075, 610741,
  616405, 622068, 627729, 633390, 639049, 644707, 650364, 656019, 661673, 667326, 672978, 678628,
  684277, 689924, 695571, 701216, 706859, 712501, 718142, 723781, 729419, 735056, 740691, 746324,
  751957, 757587, 763217, 768844, 774471, 780095, 785719, 791340, 796961, 802579, 808196, 813812,
  819426, 825038, 830649, 836258, 841866, 847472, 853076, 858679, 864280, 869879, 875477, 881073,
  886667, 892260, 897851, 903440, 909027, 914613, 920197, 925779, 931359, 936938, 942515, 948090,
  953663, 959235, 964804, 970372, 975938, 981502, 987064, 992624, 998182, 1003739, 1009294, 1014846,
  1020397, 1025946, 1031493, 1037037, 1042580, 1048121, 1053660, 1059197, 1064732, 1070265, 1075796, 1081325,
  1086852, 1092377, 1097900, 1103420, 1108939, 1114456, 1119970, 1125483, 1130993, 1136501, 1142007, 1147511,
  1153013, 1158512, 1164010, 1169505, 1174998, 1180489, 1185977, 1191464, 1196948, 1202430, 1207910, 1213388,
  1218863, 1224336, 1229807, 1235275, 1240741, 1246205, 1251667, 1257126, 1262583, 1268038, 1273490, 1278940,
  1284388, 1289833, 1295276, 1300717, 1306155, 1311590, 1317024, 1322455, 1327883, 1333309, 1338733, 1344154,
  1349573, 1354989, 1360403, 1365814, 1371223, 1376630, 1382034, 1387435, 1392834, 1398230, 1403624, 1409015,
  1414404, 1419790, 1425174, 1430555, 1435933, 1441309, 1446682, 1452053, 1457421, 1462787, 1468149, 1473510,
  1478867, 1484222, 1489575, 1494924, 1500271, 1505615, 1510957, 1516296, 1521632, 1526966, 1532297, 1537625,
  1542950, 1548273, 1553593, 1558910, 1564224, 1569536, 1574845, 1580151, 1585454, 1590755, 1596052, 1601347,
  1606640, 1611929, 1617215, 1622499, 1627780, 1633058, 1638333, 1643605, 1648875, 1654142, 1659405, 1664666,
  1669924, 1675179, 1680431, 1685680, 1690927, 1696170, 1701411, 1706648, 1711883, 1717114, 1722343, 1727569,
  1732792, 1738012, 1743228, 1748442, 1753653, 1758861, 1764066, 1769268, 1774467, 1779663, 1784855, 1790045,
  1795232, 1800416, 1805596, 1810774, 1815949, 1821120, 1826289, 1831454, 1836616, 1841775, 1846931, 1852084,
  1857234, 1862381, 1867525, 1872665, 1877803, 1882937, 1888068, 1893196, 1898321, 1903443, 1908562, 1913677,
  1918789, 1923898, 1929004, 1934107, 1939206, 1944303, 1949396, 1954486, 1959572, 1964656, 1969736, 1974813,
  1979887, 1984958, 1990025, 1995089, 2000150, 2005208, 2010262, 2015313, 2020361, 2025406, 2030447, 2035485,
  2040520, 2045551, 2050579, 2055604, 2060626, 2065644, 2070659, 2075670, 2080679, 2085684, 2090685, 2095684,
  2100678, 2105670, 2110658, 2115643, 2120625, 2125603, 2130578, 2135549, 2140517, 2145482, 2150444, 2155402,
  2160356, 2165307, 2170255, 2175200, 2180140, 2185078, 2190012, 2194943, 2199870, 2204794, 2209715, 2214632,
  2219546, 2224456, 2229362, 2234266, 2239166, 2244062, 2248955, 2253845, 2258731, 2263613, 2268492, 2273368,
  2278240, 2283109, 2287974, 2292836, 2297694, 2302549, 2307400, 2312248, 2317092, 2321933, 2326770, 2331604,
  2336434, 2341261, 2346084, 2350904, 2355720, 2360532, 2365341, 2370147, 2374949, 2379747, 2384542, 2389334,
  2394122, 2398906, 2403687, 2408464, 2413238, 2418008, 2422774, 2427537, 2432296, 2437052, 2441804, 2446553,
  2451298, 2456040, 2460778, 2465512, 2470243, 2474970, 2479693, 2484413, 2489130, 2493842, 2498551, 2503257,
  2507959, 2512657, 2517352, 2522043, 2526731, 2531414, 2536095, 2540771, 2545444, 2550114, 2554780, 2559442,
  2564100, 2568755, 2573406, 2578054, 2582698, 2587338, 2591975, 2596608, 2601237, 2605863, 2610485, 2615103,
  2619718, 2624329, 2628937, 2633541, 2638141, 2642737, 2647330, 2651919, 2656505, 2661086, 2665665, 2670239,
  2674810, 2679377, 2683941, 2688500, 2693057, 2697609, 2702158, 2706703, 2711244, 2715782, 2720316, 2724846,
  2729373, 2733896, 2738415, 2742931, 2747443, 2751951, 2756455, 2760956, 2765453, 2769947, 2774437, 2778923,
  2783405, 2787884, 2792359, 2796830, 2801297, 2805761, 2810221, 2814678, 2819130, 2823579, 2828025, 2832466,
  2836904, 2841338, 2845769, 2850196, 2854619, 2859038, 2863454, 2867865, 2872274, 2876678, 2881079, 2885476,
  2889869, 2894259, 2898645, 2903027, 2907405, 2911780, 2916151, 2920519, 2924882, 2929242, 2933598, 2937951,
  2942299, 2946644, 2950986, 2955323, 2959657, 2963987, 2968314, 2972636, 2976955, 2981270, 2985582, 2989890,
  2994194, 2998494, 3002791, 3007084, 3011373, 3015658, 3019940, 3024218, 3028492, 3032763, 3037030, 3041293,
  3045552, 3049808, 3054060, 3058308, 3062553, 3066794, 3071031, 3075264, 3079494, 3083720, 3087942, 3092160,
  3096375, 3100586, 3104794, 3108997, 3113197, 3117393, 3121586, 3125775, 3129960, 3134141, 3138319, 3142493,
  3146663, 3150829, 3154992, 3159151, 3163306, 3167458, 3171606, 3175750, 3179891, 3184028, 3188161, 3192290,
  3196416, 3200538, 3204656, 3208771, 3212882, 3216989, 3221092, 3225192, 3229288, 3233381, 3237469, 3241554,
  3245636, 3249713, 3253787, 3257857, 3261924, 3265987, 3270046, 3274101, 3278153, 3282201, 3286246, 3290286,
  3294323, 3298357, 3302386, 3306412, 3310435, 3314453, 3318468, 3322479, 3326487, 3330491, 3334491, 3338488,
  3342481, 3346470, 3350455, 3354437, 3358416, 3362390, 3366361, 3370328, 3374292, 3378252, 3382208, 3386161,
  3390110, 3394055, 3397997, 3401935, 3405869, 3409800, 3413727, 3417650, 3421570, 3425486, 3429398, 3433307,
  3437212, 3441114, 3445012, 3448906, 3452797, 3456684, 3460567, 3464447, 3468323, 3472195, 3476064, 3479930,
  3483791, 3487649, 3491504, 3495354, 3499202, 3503045, 3506885, 3510721, 3514554, 3518383, 3522209, 3526031,
  3529849, 3533664, 3537475, 3541282, 3545086, 3548886, 3552683, 3556476, 3560266, 3564052, 3567834, 3571613,
  3575388, 3579160, 3582928, 3586692, 3590453, 3594211, 3597965, 3601715, 3605461, 3609204, 3612944, 3616680,
  3620412, 3624141, 3627866, 3631588, 3635306, 3639021, 3642732, 3646440, 3650144, 3653844, 3657541, 3661234,
  3664924, 3668611, 3672293, 3675973, 3679648, 3683321, 3686989, 3690654, 3694316, 3697974, 3701629, 3705280,
  3708928, 3712572, 3716212, 3719849, 3723483, 3727113, 3730740, 3734363, 3737982, 3741598, 3745211, 3748820,
  3752426, 3756028, 3759627, 3763222, 3766814, 3770402, 3773987, 3777568, 3781146, 3784720, 3788291, 3791859,
  3795423, 3798983, 3802540, 3806094, 3809644, 3813191, 3816734, 3820274, 3823811, 3827344, 3830873, 3834399,
  3837922, 3841441, 3844957, 3848469, 3851979, 3855484, 3858986, 3862485, 3865980, 3869472, 3872961, 3876446,
  3879928, 3883406, 3886881, 3890353, 3893821, 3897285, 3900747, 3904205, 3907659, 3911111, 3914558, 3918003,
  3921444, 3924882, 3928316, 3931747, 3935175, 3938599, 3942020, 3945438, 3948852, 3952263, 3955670, 3959074,
  3962475, 3965873, 3969267, 3972658, 3976045, 3979429, 3982810, 3986188, 3989562, 3992933, 3996300, 3999665,
  4003025, 4006383, 4009737, 4013088, 4016436, 4019781, 4023122, 4026459, 4029794, 4033125, 4036453, 4039778,
  4043099, 4046417, 4049732, 4053044, 4056352, 4059657, 4062959, 4066257, 4069553, 4072845, 4076133, 4079419,
  4082701, 4085980, 4089256, 4092528, 4095798, 4099064, 4102326, 4105586, 4108842, 4112095, 4115345, 4118592,
  4121836, 4125076, 4128313, 4131547, 4134777, 4138005, 4141229, 4144450, 4147668, 4150882, 4154094, 4157302,
  4160507, 4163709, 4166908, 4170103, 4173296, 4176485, 4179671, 4182854, 4186034, 4189210, 4192383, 4195554,
  4198721, 4201885, 4205046, 4208203, 4211358, 4214509, 4217657, 4220802, 4223944, 4227083, 4230219, 4233352,
  4236481, 4239607, 4242731, 4245851, 4248968, 4252082, 4255193, 4258300, 4261405, 4264507, 4267605, 4270701,
  4273793, 4276882, 4279968, 4283051, 4286131, 4289208, 4292282, 4295353, 4298421, 4301485, 4304547, 4307605,
  4310661, 4313713, 4316763, 4319809, 4322853, 4325893, 4328930, 4331964, 4334996, 4338024, 4341049, 4344071,
  4347090, 4350106, 4353119, 4356130, 4359137, 4362141, 4365142, 4368140, 4371135, 4374127, 4377116, 4380102,
  4383086, 4386066, 4389043, 4392017, 4394988, 4397957, 4400922, 4403884, 4406844, 4409800, 4412754, 4415704,
  4418652, 4421597, 4424538, 4427477, 4430413, 4433346, 4436276, 4439203, 4442127, 4445048, 4447966, 4450882,
  4453794, 4456704, 4459610, 4462514, 4465415, 4468313, 4471208, 4474100, 4476989, 4479876, 4482759, 4485640,
  4488517, 4491392, 4494264, 4497133, 4500000,
];

/// pgf's `\pgfmath@acos@0` to `\pgfmath@acos@1000`, `acos(k/1000)` in degrees, in 1e-5 (:1065-1565).
#[rustfmt::skip]
const PGF_ACOS_TABLE: [i32; 1001] = [
  9000000, 8994270, 8988540, 8982811, 8977081, 8971352, 8965622, 8959892, 8954162, 8948433, 8942703, 8936973,
  8931243, 8925513, 8919783, 8914053, 8908322, 8902592, 8896862, 8891131, 8885400, 8879670, 8873939, 8868208,
  8862476, 8856745, 8851014, 8845282, 8839550, 8833818, 8828086, 8822354, 8816622, 8810889, 8805156, 8799423,
  8793690, 8787957, 8782223, 8776489, 8770755, 8765021, 8759286, 8753552, 8747817, 8742081, 8736346, 8730610,
  8724874, 8719138, 8713401, 8707664, 8701927, 8696190, 8690452, 8684714, 8678975, 8673237, 8667497, 8661758,
  8656018, 8650278, 8644538, 8638797, 8633056, 8627314, 8621572, 8615830, 8610087, 8604344, 8598601, 8592857,
  8587113, 8581368, 8575623, 8569877, 8564131, 8558385, 8552638, 8546891, 8541143, 8535395, 8529646, 8523897,
  8518147, 8512397, 8506646, 8500895, 8495144, 8489392, 8483639, 8477886, 8472132, 8466378, 8460623, 8454868,
  8449112, 8443355, 8437598, 8431841, 8426083, 8420324, 8414564, 8408805, 8403044, 8397283, 8391521, 8385759,
  8379996, 8374232, 8368468, 8362703, 8356938, 8351171, 8345405, 8339637, 8333869, 8328100, 8322330, 8316560,
  8310789, 8305018, 8299245, 8293472, 8287698, 8281924, 8276149, 8270373, 8264596, 8258819, 8253040, 8247261,
  8241482, 8235701, 8229920, 8224138, 8218355, 8212571, 8206786, 8201001, 8195215, 8189428, 8183640, 8177851,
  8172062, 8166272, 8160480, 8154688, 8148895, 8143102, 8137307, 8131511, 8125715, 8119917, 8114119, 8108320,
  8102520, 8096719, 8090917, 8085114, 8079310, 8073505, 8067699, 8061893, 8056085, 8050276, 8044466, 8038656,
  8032844, 8027031, 8021218, 8015403, 8009587, 8003770, 7997953, 7992134, 7986314, 7980493, 7974671, 7968848,
  7963024, 7957198, 7951372, 7945545, 7939716, 7933886, 7928056, 7922224, 7916391, 7910556, 7904721, 7898885,
  7893047, 7887208, 7881368, 7875527, 7869685, 7863841, 7857997, 7852151, 7846304, 7840455, 7834606, 7828755,
  7822903, 7817050, 7811195, 7805339, 7799482, 7793624, 7787764, 7781903, 7776041, 7770178, 7764313, 7758447,
  7752579, 7746711, 7740841, 7734969, 7729096, 7723222, 7717347, 7711470, 7705591, 7699712, 7693831, 7687948,
  7682064, 7676179, 7670292, 7664404, 7658515, 7652624, 7646731, 7640837, 7634942, 7629045, 7623147, 7617247,
  7611346, 7605443, 7599538, 7593632, 7587725, 7581816, 7575906, 7569994, 7564080, 7558165, 7552248, 7546330,
  7540410, 7534489, 7528566, 7522641, 7516715, 7510787, 7504857, 7498926, 7492993, 7487059, 7481123, 7475185,
  7469245, 7463304, 7457361, 7451417, 7445471, 7439523, 7433573, 7427621, 7421668, 7415713, 7409757, 7403798,
  7397838, 7391876, 7385912, 7379946, 7373979, 7368010, 7362039, 7356066, 7350091, 7344115, 7338136, 7332156,
  7326174, 7320190, 7314204, 7308216, 7302226, 7296235, 7290241, 7284246, 7278248, 7272249, 7266248, 7260244,
  7254239, 7248232, 7242223, 7236212, 7230198, 7224183, 7218166, 7212147, 7206125, 7200102, 7194077, 7188049,
  7182019, 7175988, 7169954, 7163918, 7157880, 7151840, 7145798, 7139754, 7133707, 7127658, 7121608, 7115555,
  7109499, 7103442, 7097382, 7091321, 7085257, 7079190, 7073122, 7067051, 7060978, 7054903, 7048826, 7042746,
  7036664, 7030579, 7024493, 7018404, 7012312, 7006218, 7000122, 6994024, 6987923, 6981820, 6975714, 6969606,
  6963496, 6957383, 6951268, 6945150, 6939030, 6932908, 6926783, 6920655, 6914525, 6908393, 6902258, 6896120,
  6889980, 6883837, 6877692, 6871544, 6865394, 6859241, 6853086, 6846928, 6840767, 6834604, 6828438, 6822269,
  6816098, 6809924, 6803748, 6797568, 6791386, 6785202, 6779014, 6772824, 6766631, 6760436, 6754237, 6748036,
  6741832, 6735626, 6729416, 6723204, 6716988, 6710770, 6704550, 6698326, 6692099, 6685870, 6679637, 6673402,
  6667164, 6660923, 6654679, 6648432, 6642182, 6635929, 6629673, 6623414, 6617152, 6610887, 6604619, 6598348,
  6592074, 6585796, 6579516, 6573233, 6566946, 6560657, 6554364, 6548068, 6541769, 6535467, 6529161, 6522853,
  6516541, 6510226, 6503908, 6497586, 6491261, 6484933, 6478602, 6472267, 6465929, 6459588, 6453244, 6446896,
  6440544, 6434190, 6427832, 6421470, 6415105, 6408737, 6402365, 6395990, 6389611, 6383229, 6376844, 6370455,
  6364062, 6357666, 6351266, 6344863, 6338456, 6332045, 6325631, 6319213, 6312792, 6306367, 6299938, 6293506,
  6287070, 6280630, 6274187, 6267740, 6261289, 6254834, 6248376, 6241913, 6235447, 6228977, 6222504, 6216026,
  6209545, 6203059, 6196570, 6190077, 6183580, 6177079, 6170574, 6164065, 6157552, 6151035, 6144514, 6137988,
  6131459, 6124926, 6118389, 6111847, 6105302, 6098752, 6092199, 6085641, 6079078, 6072512, 6065941, 6059367,
  6052787, 6046204, 6039616, 6033025, 6026428, 6019828, 6013223, 6006613, 6000000, 5993381, 5986759, 5980132,
  5973500, 5966864, 5960224, 5953579, 5946929, 5940275, 5933617, 5926953, 5920285, 5913613, 5906936, 5900254,
  5893568, 5886876, 5880180, 5873480, 5866774, 5860064, 5853349, 5846629, 5839905, 5833175, 5826441, 5819702,
  5812957, 5806208, 5799454, 5792695, 5785931, 5779162, 5772388, 5765608, 5758824, 5752035, 5745240, 5738441,
  5731636, 5724826, 5718010, 5711190, 5704364, 5697533, 5690697, 5683855, 5677008, 5670156, 5663298, 5656435,
  5649567, 5642693, 5635813, 5628928, 5622038, 5615141, 5608240, 5601333, 5594420, 5587501, 5580577, 5573647,
  5566712, 5559770, 5552823, 5545871, 5538912, 5531947, 5524977, 5518001, 5511019, 5504030, 5497036, 5490036,
  5483030, 5476018, 5469000, 5461976, 5454945, 5447909, 5440866, 5433817, 5426762, 5419701, 5412633, 5405559,
  5398479, 5391392, 5384299, 5377199, 5370093, 5362981, 5355862, 5348736, 5341604, 5334466, 5327320, 5320168,
  5313010, 5305844, 5298672, 5291494, 5284308, 5277115, 5269916, 5262710, 5255497, 5248276, 5241049, 5233815,
  5226574, 5219326, 5212070, 5204808, 5197538, 5190261, 5182976, 5175685, 5168386, 5161080, 5153766, 5146445,
  5139117, 5131781, 5124437, 5117086, 5109728, 5102361, 5094987, 5087606, 5080216, 5072819, 5065414, 5058001,
  5050580, 5043152, 5035715, 5028270, 5020818, 5013357, 5005888, 4998411, 4990926, 4983432, 4975930, 4968420,
  4960902, 4953375, 4945839, 4938296, 4930743, 4923182, 4915613, 4908035, 4900448, 4892852, 4885248, 4877634,
  4870012, 4862381, 4854741, 4847092, 4839434, 4831767, 4824091, 4816405, 4808710, 4801006, 4793293, 4785570,
  4777838, 4770096, 4762345, 4754585, 4746814, 4739034, 4731244, 4723445, 4715635, 4707816, 4699987, 4692147,
  4684298, 4676439, 4668569, 4660690, 4652800, 4644899, 4636989, 4629068, 4621136, 4613194, 4605241, 4597278,
  4589304, 4581319, 4573323, 4565317, 4557299, 4549271, 4541231, 4533180, 4525118, 4517045, 4508961, 4500865,
  4492757, 4484638, 4476508, 4468366, 4460212, 4452046, 4443869, 4435680, 4427478, 4419265, 4411039, 4402802,
  4394552, 4386289, 4378014, 4369727, 4361427, 4353115, 4344790, 4336452, 4328101, 4319737, 4311360, 4302970,
  4294567, 4286151, 4277721, 4269278, 4260821, 4252351, 4243867, 4235370, 4226858, 4218333, 4209793, 4201240,
  4192672, 4184090, 4175493, 4166882, 4158257, 4149617, 4140962, 4132292, 4123607, 4114908, 4106193, 4097463,
  4088717, 4079956, 4071180, 4062388, 4053580, 4044756, 4035916, 4027061, 4018189, 4009300, 4000396, 3991474,
  3982537, 3973582, 3964611, 3955622, 3946617, 3937594, 3928554, 3919496, 3910421, 3901328, 3892218, 3883089,
  3873942, 3864777, 3855594, 3846392, 3837171, 3827932, 3818673, 3809396, 3800100, 3790784, 3781448, 3772093,
  3762719, 3753324, 3743909, 3734474, 3725019, 3715542, 3706046, 3696528, 3686989, 3677429, 3667848, 3658245,
  3648621, 3638974, 3629305, 3619615, 3609901, 3600165, 3590406, 3580625, 3570820, 3560991, 3551139, 3541263,
  3531364, 3521440, 3511491, 3501518, 3491520, 3481497, 3471449, 3461375, 3451276, 3441150, 3430999, 3420821,
  3410616, 3400385, 3390126, 3379840, 3369526, 3359184, 3348814, 3338416, 3327989, 3317533, 3307047, 3296532,
  3285988, 3275413, 3264807, 3254171, 3243504, 3232806, 3222076, 3211314, 3200520, 3189693, 3178833, 3167939,
  3157012, 3146051, 3135056, 3124026, 3112961, 3101860, 3090724, 3079551, 3068341, 3057095, 3045811, 3034489,
  3023128, 3011729, 3000291, 2988813, 2977294, 2965736, 2954136, 2942494, 2930810, 2919084, 2907315, 2895502,
  2883645, 2871743, 2859796, 2847803, 2835763, 2823677, 2811542, 2799360, 2787128, 2774847, 2762516, 2750134,
  2737700, 2725214, 2712675, 2700082, 2687434, 2674731, 2661973, 2649157, 2636283, 2623351, 2610359, 2597306,
  2584193, 2571017, 2557778, 2544475, 2531106, 2517671, 2504169, 2490598, 2476958, 2463247, 2449464, 2435608,
  2421678, 2407672, 2393588, 2379427, 2365185, 2350863, 2336457, 2321967, 2307391, 2292728, 2277975, 2263132,
  2248195, 2233164, 2218036, 2202810, 2187483, 2172053, 2156518, 2140876, 2125124, 2109260, 2093281, 2077185,
  2060969, 2044630, 2028165, 2011570, 1994844, 1977982, 1960981, 1943837, 1926546, 1909105, 1891509, 1873754,
  1855835, 1837748, 1819487, 1801047, 1782423, 1763609, 1744598, 1725385, 1705962, 1686322, 1666457, 1646359,
  1626020, 1605430, 1584580, 1563459, 1542057, 1520360, 1498357, 1476033, 1453374, 1430364, 1406986, 1383221,
  1359049, 1334447, 1309392, 1283856, 1257811, 1231225, 1204060, 1176278, 1147834, 1118676, 1088748, 1057984,
  1026309, 993636, 959863, 924870, 888512, 850614, 810961, 769281, 725224, 678328, 627958, 573196,
  512640, 443922, 362430, 256255, 0,
];

/// pgf's `cos` (pgfmathfunctions.trigonometric.code.tex:134-173): the angle reduced to [0, 180] in degrees, the table
/// at its whole degrees, linearly interpolated between them.
fn pgf_cos(x: Sp) -> Sp {
  let table = |degree: i64| Sp::five_places(i64::from(PGF_COS_TABLE[degree as usize]));
  let mut x = x - Sp(x.whole() / 360 * 360 * UNITY);
  x = x.abs();
  if x >= Sp(180 * UNITY) {
    x = Sp(360 * UNITY) - x;
  }
  let (degree, fraction) = (x.whole(), x.fraction());
  if fraction == Sp::ZERO {
    return table(degree);
  }
  let next = if degree + 1 == 181 { 179 } else { degree + 1 };
  (Sp::ONE - fraction).times(table(degree)) + fraction.times(table(next))
}

/// pgf's `sin`: the `cos` 90 degrees less (pgfmathfunctions.trigonometric.code.tex:88-128).
fn pgf_sin(x: Sp) -> Sp { pgf_cos(x - Sp(90 * UNITY)) }

/// `\pgfmathreciprocal@` where pgf divides by a value: by 0 pgf errs and `\divide` leaves its `1pt`
/// (pgfmathfunctions.basic.code.tex:204-217), so `sec(90)` is 1.0; ours warns ([`pgfmath_divide`]).
fn pgf_inverse(y: Sp) -> Sp {
  if y == Sp::ZERO {
    return Sp::of(pgfmath_divide(1.0, 0.0));
  }
  pgf_reciprocal(y)
}

/// `\pgfmath@multiply@thousand` (pgfmathfunctions.trigonometric.code.tex:240-242): the printed magnitude with its point
/// moved three places right, read back as `pt` — pgf's lossless `*1000` into its 1001-entry tables.
fn pgf_times_thousand(x: Sp) -> Sp {
  let (fraction, places) = x.fraction_digits();
  let mut shifted = [b'0'; 8];
  shifted[..places].copy_from_slice(&fraction[..places]);
  let int = shifted[..3].iter().fold(x.abs().whole(), |value, digit| {
    10 * value + i64::from(digit - b'0')
  });
  Sp::decimal(false, int, &shifted[3..places + 3])
}

/// `\pgfmath@table@lookup` (pgfmathfunctions.trigonometric.code.tex:279-299): the entry at the whole part of `x`,
/// interpolated toward the next by `0.<its printed fraction>` times their difference. `None` past the table, where
/// pgf's `\csname` is undefined.
fn pgf_table_lookup(table: &[i32; 1001], x: Sp) -> Option<Sp> {
  let index = usize::try_from(x.whole()).ok()?;
  let value = Sp::five_places(i64::from(*table.get(index)?));
  Some(match table.get(index + 1) {
    Some(&next) => value + (Sp::five_places(i64::from(next)) - value).times(x.fraction()),
    None => value,
  })
}

/// pgf's `asin` and `acos` (pgfmathfunctions.trigonometric.code.tex:248-271, :305-327): the `acos` table at a thousand
/// times the magnitude, `asin` 90 less it, each signed back.
fn pgf_acos(x: Sp, arcsine: bool) -> Option<Sp> {
  let angle = pgf_table_lookup(&PGF_ACOS_TABLE, pgf_times_thousand(x))?;
  let right = Sp(90 * UNITY);
  Some(match (arcsine, x < Sp::ZERO) {
    (true, negative) => {
      let angle = right - angle;
      if negative { -angle } else { angle }
    },
    (false, true) => Sp(180 * UNITY) - angle,
    (false, false) => angle,
  })
}

/// pgf's `atan` (pgfmathfunctions.trigonometric.code.tex:329-360): past 1 the reciprocal's angle from 90, the table at
/// a thousand times the magnitude, signed back.
fn pgf_atan(x: Sp) -> Sp {
  let magnitude = x.abs();
  let steep = magnitude > Sp::ONE;
  let reduced = if steep {
    pgf_reciprocal(magnitude)
  } else {
    magnitude
  };
  let mut angle =
    pgf_table_lookup(&PGF_ATAN_TABLE, pgf_times_thousand(reduced)).unwrap_or(Sp::ZERO);
  if steep {
    angle = Sp(90 * UNITY) - angle;
  }
  if x < Sp::ZERO { -angle } else { angle }
}

/// pgf's `atan2(y, x)` (pgfmathfunctions.trigonometric.code.tex:362-411): an axis below `|y|` of 0.001pt, otherwise
/// `atan` of the smaller leg over the larger, placed in its quadrant.
fn pgf_atan2(y: Sp, x: Sp) -> Sp {
  let right = Sp(90 * UNITY);
  let straight = Sp(180 * UNITY);
  if y.abs() < Sp::decimal(false, 0, b"001") {
    return if x < Sp::ZERO {
      straight
    } else if x > Sp::ZERO {
      Sp::ZERO
    } else if y < Sp::ZERO {
      -right
    } else {
      right
    };
  }
  let angle = if y.abs() > x.abs() {
    right - pgf_atan(pgf_divide(x, y.abs()))
  } else if x < Sp::ZERO {
    pgf_atan(pgf_divide(y.abs(), x)) + straight
  } else {
    pgf_atan(pgf_divide(y.abs(), x))
  };
  if y < Sp::ZERO { -angle } else { angle }
}

/// pgf's `sqrt` (pgfmathfunctions.basic.code.tex:562-735): the root of the printed value digit by digit, two digits
/// of it at a time, to five places, truncated, in units of 0.00001. `None` below 0, where pgf errs.
fn pgf_sqrt_root(x: Sp) -> Option<i64> {
  if x < Sp::ZERO {
    return None;
  }
  // A leading 0 pairs the integer digits; the places before the root's point.
  let (pad, places) = match x.whole() {
    0..10 => (true, 1),
    10..100 => (false, 1),
    100..1000 => (true, 2),
    1000..10000 => (false, 2),
    _ => (true, 3),
  };
  // `\pgfmath@zeros\pgfmath@tonumber{\pgfmath@x}` without its point: at most a 0, five whole and five fraction digits.
  let mut digits = [0i64; 11];
  let mut len = usize::from(pad);
  let whole = x.whole();
  let width = whole.checked_ilog10().map_or(1, |log| log as usize + 1);
  for k in 0..width {
    digits[len + width - 1 - k] = whole / 10_i64.pow(k as u32) % 10;
  }
  len += width;
  let (fraction, count) = x.fraction_digits();
  for &digit in &fraction[..count] {
    digits[len] = i64::from(digit - b'0');
    len += 1;
  }
  let digit = |k: usize| if k < len { digits[k] } else { 0 };
  let pair = |k: usize| 10 * digit(2 * k) + digit(2 * k + 1);
  let first = pair(0);
  let mut root = (0..=9).rev().find(|d| d * d <= first).unwrap_or(0);
  let mut remainder = first - root * root;
  for k in 1..=places + 4 {
    remainder = 100 * remainder + pair(k);
    let digit = (0..=9)
      .rev()
      .find(|d| (20 * root + d) * d <= remainder)
      .unwrap_or(0);
    remainder -= (20 * root + digit) * digit;
    root = 10 * root + digit;
  }
  Some(root)
}

/// pgf's `pi` and `e` (pgfmathfunctions.trigonometric.code.tex:19, basic.code.tex:329), written as these digits. These
/// and the constants below are pgf's own decimals, which clippy reads as approximations of Rust's.
#[allow(clippy::approx_constant)]
const PGF_PI: f64 = 3.141592654;
#[allow(clippy::approx_constant)]
const PGF_E: f64 = 2.718281828;
/// `rad`'s π (pgfmathfunctions.trigonometric.code.tex:80).
#[allow(clippy::approx_constant)]
const PGF_RAD_PI: f64 = 3.14159;
/// ln 2 in `ln`, 1/ln 2 in `log2` (pgfmathfunctions.basic.code.tex:495, :506).
#[allow(clippy::approx_constant)]
const PGF_LN_2: f64 = 0.6931471806;
#[allow(clippy::approx_constant)]
const PGF_LOG2_E: f64 = 1.442695041;

/// A number as pgf writes one, `-1.41421`, `.5`, `7`: its part before the point, sign and all, and the digits after it.
fn pgf_decimal(text: &str) -> Option<(&str, Option<&str>)> {
  let (whole, fraction) = match text.split_once('.') {
    Some((whole, fraction)) => (whole, Some(fraction)),
    None => (text, None),
  };
  let unsigned = whole.strip_prefix(['-', '+']).unwrap_or(whole);
  let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
  let some_digit = !unsigned.is_empty() || fraction.is_some_and(|f| !f.is_empty());
  (some_digit && digits(unsigned) && fraction.is_none_or(digits)).then_some((whole, fraction))
}

/// The functions that write their `\pgfmathresult` as text, not through `\pgfmath@returnone`: `sqrt` its root's digits
/// (`1.41421`, `2.00000`; basic.code.tex:731-735), `pi` and `e` their constants, `int` and `frac` the pieces of their
/// operand's text split at its point (round.code.tex:83-105: `int(-0.5)` is 0, `frac(sqrt(3))` 0.73205, `frac(7)`
/// 0.0). The value is that text read as `pt`.
fn pgfmath_written(name: &str, args: &[f64], operand: Option<&str>) -> Option<(Sp, String)> {
  match name {
    "int" => {
      let (whole, _) = pgf_decimal(operand?)?;
      // (`\pgfmath@in@{#1}{+-+0-0}`: an empty, signed or zero whole part is 0; `\in@` searches `+-+0-0#1`, so a match
      // that starts in `+-+0-0` and runs into the appended copy counts too: `00`, `000`)
      let whole = if format!("+-+0-0{whole}").find(whole).is_some_and(|k| k < 6) {
        "0"
      } else {
        whole
      };
      let value = whole.parse::<i64>().unwrap_or(0);
      Some((Sp(value.saturating_mul(UNITY)), whole.to_string()))
    },
    "frac" => {
      let (_, fraction) = pgf_decimal(operand?)?;
      Some(match fraction {
        Some(digits) => (
          Sp::decimal(false, 0, digits.as_bytes()),
          format!("0.{digits}"),
        ),
        None => (Sp::ZERO, "0.0".to_string()),
      })
    },
    "sqrt" => {
      let root = pgf_sqrt_root(Sp::of(args.first().copied().unwrap_or(0.0)))?;
      Some((
        Sp::five_places(root),
        format!("{}.{:05}", root / 100_000, root % 100_000),
      ))
    },
    "pi" => Some((Sp::of(PGF_PI), PGF_PI.to_string())),
    "e" => Some((Sp::of(PGF_E), PGF_E.to_string())),
    _ => None,
  }
}

/// pgf's `cosh`, `sinh` (pgfmathfunctions.misc.code.tex:90-111): `exp(x)` and `exp(-x)`, each as `\pgfmathexp@` returns
/// it (held to `\maxdimen`), added or subtracted, halved by `\divide`.
fn pgf_cosh_sinh(x: Sp, sine: bool) -> Sp {
  let (up, down) = (pgf_exp(x).returned(), pgf_exp(-x).returned());
  (if sine { up - down } else { up + down }).over(2)
}

/// pgf's `veclen` (pgfmathfunctions.misc.code.tex:14-68): the larger leg times a polynomial in the squared ratio of the
/// legs, both legs first divided by 1, 50, 150 or 1500 by the larger's size and the result multiplied back.
fn pgf_veclen(a: Sp, b: Sp) -> Sp {
  let (mut x, mut y) = (a.abs(), b.abs());
  if x == Sp::ZERO {
    return y;
  }
  if y == Sp::ZERO {
    return x;
  }
  if x > y {
    std::mem::swap(&mut x, &mut y);
  }
  let scale = [(10_000, 1500), (1000, 150), (100, 50)]
    .into_iter()
    .find(|&(size, _)| y > Sp(size * UNITY))
    .map_or(1, |(_, scale)| scale);
  let (x, y) = (x.over(scale), y.over(scale));
  let ratio = x.times(pgf_reciprocal(y));
  let square = ratio.times(ratio);
  let mut sum = square.times(Sp::of(-0.01019210944)) + Sp::of(0.04453994279);
  for coefficient in [-0.1195159052, 0.4993615349, 1.000012594] {
    sum = sum.times(square) + Sp::of(coefficient);
  }
  Sp(sum.times(y).0 * scale)
}

/// An arithmetic operation of the native parser: on scaled points as pgf computes, or on floats in pgf's fpu.
fn pgfmath_arith(
  exact: bool,
  a: f64,
  b: f64,
  sp: fn(Sp, Sp) -> Sp,
  float: fn(f64, f64) -> f64,
) -> f64 {
  if exact {
    sp(Sp::of(a), Sp::of(b)).returned().points()
  } else {
    float(a, b)
  }
}

/// `\def\pgfmathresult{<body>}` in the current group, where `\pgfmath@returnone` smuggles it (pgfmathutil.code.tex).
/// The natives are primitives that call this when digested, as the raw functions compute only after their opening
/// `\begingroup`: a DefMacro computed inside a <dimen> scan's look for its optional space (tex.web §443, §448), before
/// the assignment it ended (Perl pgfmath.code.tex.ltxml:85-90, :147-243; KNOWN_PERL_ERRORS #1274; witness 2606.14412).
fn def_pgfmath_result(body: Vec<Token>) -> Result<()> {
  do_def(
    false,
    T_CS!("\\pgfmathresult"),
    Tokens::new(Vec::new()),
    Tokens::new(body),
  )
}

/// The `\ignorespaces` that ends pgf's `\pgfmathparse` and `\pgfmathsetlength` (tex.web §1045).
fn pgfmath_ignorespaces() -> Result<()> {
  if let Some(t) = read_x_non_space()? {
    unread_one(t);
  }
  Ok(())
}

/// `\pgfmathresult` for a value in scaled points, printed as `\the` prints a dimension, without its `pt` (§103).
fn set_pgfmath_sp_result(sp: Sp) -> Result<()> { def_pgfmath_result(Explode!(sp.printed())) }

/// `\pgfmathresult` of a native `\pgfmath<name>@{#1}…`: its operands scanned as `#1pt`, its result held to TeX's
/// largest dimension and printed as `\pgfmath@returnone` prints it, or as the text `sqrt`, `pi` and `e` write.
fn set_pgfmath_fn_result(function: PgfFn, args: &[Tokens]) -> Result<()> {
  let operands = args
    .iter()
    .map(pgfmath_operand)
    .collect::<Result<Vec<Sp>>>()?;
  set_pgfmath_fn_sp_result(function, &operands)
}

/// [`set_pgfmath_fn_result`] of operands already read.
fn set_pgfmath_fn_sp_result(function: PgfFn, operands: &[Sp]) -> Result<()> {
  let operand = |k: usize| operands.get(k).copied().unwrap_or(Sp::ZERO);
  let (a, b) = (operand(0), operand(1));
  if matches!(function, PgfFn::Sqrt | PgfFn::Pi | PgfFn::E)
    && let Some((_, text)) = pgfmath_written(function.name(), &[a.points()], None)
  {
    return def_pgfmath_result(Explode!(text));
  }
  if let Some(result) = function.apply(a, b) {
    return set_pgfmath_sp_result(result);
  }
  // (an operand where pgf errs: Perl's float)
  let points = &[a.points(), b.points()][..operands.len().min(2)];
  let max = MAX_DIMEN_POINTS;
  set_pgfmath_sp_result(Sp::of(
    pgfmath_apply_fn(function.name(), points, false).clamp(-max, max),
  ))
}

/// `\pgfmathresult` for a value.
fn set_pgfmath_result(value: f64) -> Result<()> {
  def_pgfmath_result(Explode!(pgfmath_result_str(value)))
}

/// `\pgfmathresult` for a string result.
///
/// pgfmathparser.code.tex:392-396 keeps a `"…"` string operand as the REAL
/// tokens it was written with, so a ternary like braids.sty:276
/// `\pgfmathparse{\value{c} < \n ? "\noexpand\setcounter{c}{\n}" : ""}` followed
/// by `\pgfmathresult` EXECUTES the `\setcounter`. Our evaluator carries the
/// string through Rust, so a result holding a control sequence is re-tokenized
/// (at the caller's `@` catcode — braids.sty runs under `\makeatletter`) instead
/// of exploded into dead `\`+letters. Numbers explode as before. Perl's pgfmath
/// cannot parse the ternary at all (SHARED). Witness: braids/braids.
/// Guard: `perfect_kernel_batch56::pgfmath_string_result_keeps_control_sequences`.
fn set_pgfmath_result_str(s: &str) -> Result<()> { def_pgfmath_result(pgfmath_text_tokens(s)) }

/// The tokens of a result's text, or of a user function's argument.
fn pgfmath_text_tokens(s: &str) -> Vec<Token> {
  // pgfmathparser.code.tex:35-40 `\pgfmath@catcodes` re-catcodes only `= , | &`,
  // so a string operand's LETTERS stay catcode 11: tikz's path dispatcher
  // `\tikz@handle` (tikz.code.tex:2134-2163) `\ifx`-matches the letter `a` of
  // an `arc[…]` result against a catcode-11 `{a}` — exploded OTHER letters never
  // dispatch and the path gives up (zx-calculus curved wires,
  // tikzlibraryzx-calculus.code.tex:56-63; Perl's `ExplodeText` shares the
  // gap). Guard: `perfect_kernel_batch56::pgfmath_string_result_keeps_letter_catcodes`.
  // A `{` is read back too: `{0.5}{4}` is two groups, not characters; and a tie, `$`, `^` or `_` (`"1~000"`, `"$1$"`).
  if s
    .chars()
    .any(|c| matches!(c, '\\' | '{') || c.is_ascii_alphabetic() || is_special_in_text(c))
  {
    // A control word with `@` in the string is an internal name a macro in it expanded to, so it
    // is read back with `@` a letter even in the document body (wheelchart.tex's
    // `5>10?"#1":"\,\%"` labels were 29 undefined `\lx`).
    let internal_name = s.split('\\').skip(1).any(|rest| {
      let name: &str = rest
        .split(|c: char| !(c.is_ascii_alphabetic() || c == '@'))
        .next()
        .unwrap_or("");
      // Only a defined `@`-name: a user's `"\LaTeX@home"` stays `\LaTeX` then `@home`.
      name.contains('@')
        && lookup_definition(&T_CS!(&s!("\\{name}")))
          .ok()
          .flatten()
          .is_some()
    });
    let at_letter = internal_name || matches!(lookup_catcode('@'), Some(Catcode::LETTER));
    let src = TeXString::assembled(s.to_string());
    let retok = if at_letter {
      TokenizeInternal!(src)
    } else {
      Tokenize!(src)
    };
    names_read_back(special_characters_in_force(s, retok))
  } else {
    Explode!(s)
  }
}

/// `tokens` with each name [`pgfmath_input_text`] spelled `\csname textbf \endcsname` as its token again, which is what
/// pgf's string holds (`array({"\textbf{x}"},1)` is `\textbf␣`).
fn names_read_back(tokens: Vec<Token>) -> Vec<Token> {
  let mut read = Vec::with_capacity(tokens.len());
  let mut rest = tokens.into_iter();
  while let Some(token) = rest.next() {
    if token.defined_as(&T_CS!("\\csname")) {
      let end = T_CS!("\\endcsname");
      let name: String = rest
        .by_ref()
        .take_while(|t| !t.defined_as(&end))
        .map(|t| t.to_string())
        .collect();
      read.push(T_CS!(s!("\\{name}")));
    } else {
      read.push(token);
    }
  }
  read
}

/// The characters of a string's text read with the category in force (underscore.sty's active `_`), else TeX's own (a
/// `~` under expl3's space). Not `&`, a character to pgf (pgfmathparser.code.tex:35-40), nor `%`, a character wherever
/// it is a token, nor `#`, an error in a result.
const SPECIAL_IN_TEXT: [char; 4] = ['~', '$', '^', '_'];

fn is_special_in_text(c: char) -> bool {
  SPECIAL_IN_TEXT.contains(&c)
    && !matches!(lookup_catcode(c), Some(Catcode::LETTER | Catcode::OTHER))
}

/// The tokens of `text`, read under TeX's own categories, with [`SPECIAL_IN_TEXT`] in the category in force. A name
/// spelled `\csname a_b\endcsname` ([`pgfmath_input_text`]) keeps its characters.
pub(crate) fn special_characters_in_force(text: &str, tokens: Tokens) -> Vec<Token> {
  let mut tokens = tokens.unlist();
  if !text.contains(SPECIAL_IN_TEXT) {
    return tokens;
  }
  let mut in_name = false;
  for t in &mut tokens {
    if t.get_catcode() == Catcode::CS {
      in_name = *t == T_CS!("\\csname") || (in_name && *t != T_CS!("\\endcsname"));
    } else if !in_name
      && let Some(c) = t.with_str(|text| text.chars().next())
      && SPECIAL_IN_TEXT.contains(&c)
      && let Some(code @ (Catcode::LETTER | Catcode::OTHER | Catcode::ACTIVE)) = lookup_catcode(c)
    {
      *t = CharToken!(c, code);
    }
  }
  tokens
}

/// The tokens pgf holds an operand as: its text where it has one, an integer without a point.
fn pgfmath_operand_tokens(value: f64, int: bool, text: Option<String>) -> Vec<Token> {
  pgfmath_text_tokens(&text.unwrap_or_else(|| {
    if int && value == (value as i64) as f64 {
      format!("{}", value as i64)
    } else {
      pgfmath_result_str(value)
    }
  }))
}

/// pgf's `mod` (pgfmathfunctions.basic.code.tex:263-278): truncated, as TeX's `\divide` truncates, and a zero divisor
/// leaves the dividend (`mod(x, 0)` is `x`, :271). Its `Mod` (:286-297) is that `mod` plus the divisor when it is
/// negative, so a multiple of the divisor is 0 (`Mod(-5,5)`: 1811.01404's `style\st`, style5 for style0). Perl's
/// floor mod (pgfmath.code.tex.ltxml:196-200) makes it the divisor, and its second `\pgfmathmod@` (:206) defines
/// `mod` as that floor mod (KNOWN_PERL_ERRORS #944). Guard `perfect_kernel_batch71a::pgfmath_mod_of_a_multiple_is_zero`.
fn pgfmath_mod(a: f64, b: f64, never_negative: bool) -> f64 {
  if zero_divisor(b) {
    // `\divide` leaves the dividend, and `Mod` adds the divisor, which is 0 sp here (pdflatex: `Mod(-5,0.000001)` is -5.0).
    return pgfmath_divide(a, 0.0) + 0.0;
  }
  let truncated = a % b + 0.0;
  if never_negative && truncated < 0.0 {
    truncated + b
  } else {
    truncated
  }
}

/// pgf's `divide`: `\pgfmath@x` is divided by the integer divisor with TeX's
/// `\divide` (pgfmathfunctions.basic.code.tex:66-80), and a zero divisor
/// leaves the register UNCHANGED — tex.web §107 `x_over_n` sets `arith_error`
/// and §1240 `do_register_command` returns after the error without storing —
/// so `divide(x, 0)` is `x` (pdflatex: "You've asked me to divide 'x' by
/// '0.0'", recoverable). Perl's epsilon divisor gave `x / 0.00001` instead: a
/// decoration whose `segment length` had degraded to 0 (carbohydrates.sty:158
/// reads chemfig's renamed `\CF@atom@sep`) then set its step from
/// `len / int(len / 0)` — ~1 sp instead of pgf's ~1 pt — and pgf's decoration
/// automaton walked a 16 pt path a million steps into the pushback limit
/// (batch 56gb; RUST-ONLY, Perl never draws it).
/// Also pgf's `mod`: the same `\divide` leaves its dividend, so `mod(x, 0)` is `x`;
/// and `reciprocal`, which divides `1pt` with `\divide`
/// (pgfmathfunctions.trigonometric.code.tex:212-217), so `reciprocal(0)` is 1 —
/// and with it `sec`, `cosec` (`reciprocal` of `cos`/`sin`, :209-221) and `cot`
/// (`reciprocal(sin)` times `cos`, :227-238). Perl's port returned `x / epsilon`
/// for all of these (and warned, pgfmath.code.tex.ltxml:255); the dividend is the
/// pgf/pdflatex value — OXIDIZED_DESIGN #259.
fn pgfmath_divide(a: f64, b: f64) -> f64 {
  if zero_divisor(b) {
    Warn!(
      "unexpected",
      "<number>",
      "pgfmath: divisor should never be zero!"
    );
    a
  } else {
    a / b
  }
}

/// Convert degrees to radians (pgf default is degrees)
fn pgfmath_arg_radians(arg: f64) -> f64 { arg.to_radians() }

/// Factorial (matches Perl's memoized_pgf_factorial)
fn pgfmath_factorial(n: i64) -> f64 {
  static FACTS: [f64; 22] = [
    1.0,
    1.0,
    2.0,
    6.0,
    24.0,
    120.0,
    720.0,
    5040.0,
    40320.0,
    362880.0,
    3628800.0,
    39916800.0,
    479001600.0,
    6227020800.0,
    87178291200.0,
    1307674368000.0,
    20922789888000.0,
    355687428096000.0,
    6402373705728000.0,
    121645100408832000.0,
    2432902008176640000.0,
    51090942171709440000.0,
  ];
  let n_orig = n;
  let n = n.unsigned_abs() as usize;
  if n >= FACTS.len() {
    // Perl pgfmath.code.tex.ltxml L68:
    //   Error("pgfmath", "overflow", undef,
    //     "Arithmetic overflow: $arg! is too large.");
    //   return Pgfmath::FALSE;   # i.e. 0
    // Emit the diagnostic and return 0 exactly like Perl. We must NOT run the
    // product loop: `n` is a saturating `f64 as i64 as usize`, so a user
    // `\pgfmathparse{1e20!}` makes `n ≈ 9.2e18` and `(22..=n).fold(..)` spins
    // ~9.2e18 iterations — a hang reachable from plain document TeX (review
    // B2). 0 is also benign downstream and any n ≥ 22! already overflows pgf's
    // MAX_PGF_NUMBER range, so the prior `clamp`-to-max output was meaningless.
    let _ = (|| -> Result<()> {
      Error!(
        "pgfmath",
        "overflow",
        format!("Arithmetic overflow: {n_orig}! is too large.")
      );
      Ok(())
    })();
    0.0
  } else {
    FACTS[n]
  }
}

/// Parse a pgfNumber argument: expand macros, then convert to f64
/// Perl: pgfNumber parameter type reads and evaluates the number
fn parse_pgf_number(arg: &Tokens) -> f64 {
  if let Some(v) = plain_pgf_number(arg) {
    return v;
  }
  // If direct parse fails (e.g. unexpanded macro), expand and retry
  match do_expand(arg.clone()) {
    Ok(expanded) => {
      let s = expanded.to_string();
      let s = strip_leading_double_negation(s.trim());
      if s == "." {
        return 0.0;
      }
      s.parse::<f64>().unwrap_or(0.0)
    },
    _ => 0.0,
  }
}

/// A pgfNumber written as a plain number, read without expansion (Perl's `pgfNumber`, pgfmath.code.tex.ltxml:108-113).
fn plain_pgf_number(arg: &Tokens) -> Option<f64> {
  let s = arg.to_string();
  let s = strip_leading_double_negation(s.trim());
  if s == "." {
    return Some(0.0);
  }
  s.parse::<f64>().ok()
}

// Perl #2711 uses `s/^\-\-//g`, which strips every leading `--` pair
// (e.g. `----5` → `5`). `strip_prefix` only removes one pair.
fn strip_leading_double_negation(mut s: &str) -> &str {
  while let Some(rest) = s.strip_prefix("--") {
    s = rest;
  }
  s
}

// ==================== Simple Number Check ====================
// Perl: /^([-+])?(\d+)(\.[\d.]*)?$/

/// Try to parse input as a simple number and format per Perl rules.
/// Returns None if input is not a simple number.
fn try_simple_number(input: &str) -> Option<String> {
  let bytes = input.as_bytes();
  let mut pos = 0;

  // Optional sign
  let sign: Option<char> = if pos < bytes.len() && (bytes[pos] == b'+' || bytes[pos] == b'-') {
    let c = bytes[pos] as char;
    pos += 1;
    Some(c)
  } else {
    None
  };

  // Required: at least one digit
  let int_start = pos;
  while pos < bytes.len() && bytes[pos].is_ascii_digit() {
    pos += 1;
  }
  if pos == int_start {
    return None;
  }
  let integer = &input[int_start..pos];

  // Optional decimal part: \.[\d.]*
  let decimals: Option<&str> = if pos < bytes.len() && bytes[pos] == b'.' {
    let dec_start = pos;
    pos += 1;
    while pos < bytes.len() && (bytes[pos].is_ascii_digit() || bytes[pos] == b'.') {
      pos += 1;
    }
    Some(&input[dec_start..pos])
  } else {
    None
  };

  // Must be at end of string
  if pos != bytes.len() {
    return None;
  }

  // Format result (Perl L332-344)
  let mut result = input.to_string();
  if let Some(s) = sign {
    if s == '+' {
      result = match decimals {
        Some(d) => format!("{}{}", integer, d),
        None => integer.to_string(),
      };
    } else {
      // sign == '-'
      if !result.contains(|c: char| ('1'..='9').contains(&c)) {
        result = "0.0".to_string();
      } else if decimals.is_none() {
        result = format!("{}.0", result);
      }
      // pgf negates in `\pgfmath@x` (Perl .ltxml:342-344 errs on `-16383.99999` too), not in the fpu.
      if let Ok(numval) = result.parse::<f64>()
        && numval < -MAX_PGF_NUMBER
        && !fpu_active()
      {
        if exceeds_max_dimen(numval) {
          report_pgfmath_error(
            "pgfmath",
            "overflow",
            &format!("Dimension too large: {result}. Input was: {input}"),
          );
        }
        result = format!("{}", -MAX_PGF_NUMBER);
      }
    }
  }
  Some(result)
}

// ==================== Unit Conversion ====================

/// Convert number with unit to points
/// Perl: sub pgfmath_convert (L476-485)
///
/// `em` and `ex` are the quad and x-height of the font `\pgfmath@selectfont` selects, as pgf parses after it
/// (pgfmathparser.code.tex:132): inside a picture that is the document's font, not the `\nullfont` in force.
///
/// The scaled points are TeX's (tex.web §458, [`fixpoint_unit_checked`]); past an i64 the value is infinite, for the
/// caller's "Dimension too large".
fn pgfmath_convert(number: f64, unit: &str) -> f64 {
  let (num, den) = match unit.to_lowercase().as_str() {
    "em" | "ex" => pgfmath_font().map_or_else(
      || convert_unit_ratio(unit),
      |font| {
        if !text_font_measured(&font) {
          note_inexact_length_read();
        }
        let metric = if unit.eq_ignore_ascii_case("em") {
          font.get_em_width()
        } else {
          font.get_ex_height()
        };
        (metric, UNITY)
      },
    ),
    _ => convert_unit_ratio(unit),
  };
  fixpoint_unit_checked(number, num, den).map_or_else(
    |sign| sign as f64 * f64::INFINITY,
    |sp| sp as f64 / UNITY_F64,
  )
}

/// The font `\pgfmath@selectfont` (= `\selectfont`, pgfmathutil.code.tex:167-174) puts in force: the current font with
/// LaTeX's family, series and shape, so a picture's `\nullfont` gives way to the document's font. pgf evaluates every
/// length under it (pgfmathcalc.code.tex:30-38, pgfmathparser.code.tex:132): `8em` at `\footnotesize` is cmr8's quad,
/// 68.00098pt, where the `\nullfont` in force gave 64.00012pt and a node's frame came out narrower than its `text
/// width` (consort-flowchart; repro graphics-tikz/pgfmath_em_selectfont).
fn pgfmath_font() -> Option<Font> {
  let current = lookup_font()?;
  // Plain TeX has no NFSS: pgf's `\pgfmath@selectfont` is `\rm` there (pgfmathutil.code.tex:169), for which the font
  // in force stands in (the same at 10pt; not after a raw `\font\x=cmr12 \x`).
  if lookup_definition(&T_CS!("\\f@family"))
    .ok()
    .flatten()
    .is_none()
  {
    return Some((*current).clone());
  }
  latexml_engine::latex_constructs::nfss_selected_font(&current, false).ok()
}

// ==================== Register Lookup ====================

/// Look up a TeX register value, return as points, and whether it is a count
/// Perl: sub pgfmath_register (L487-493)
fn pgfmath_register_lookup(cs: &str) -> (f64, bool) {
  // A register computed from arguments (`\fontcharwd\font`m`) is not read here: pdflatex errs on it in a coordinate
  // too ("You can't use `\fontcharwd' in restricted horizontal mode"), and its getter cannot run without them.
  let register = lookup_register_definition(&T_CS!(cs));
  if register.is_none()
    && let Some(value) = pgfmath_macro_dimension(cs)
  {
    return (value, false);
  }
  if register.is_some_and(|r| r.parameters.is_some() && r.getter.is_some()) {
    let _ = (|| -> Result<()> {
      Error!(
        "unexpected",
        cs,
        format!("pgfmath cannot read {cs} without its arguments")
      );
      Ok(())
    })();
    return (0.0, false);
  }
  match lookup_register(cs, vec![]) {
    Ok(Some(reg)) => match reg {
      RegisterValue::Number(n) => (n.value_of() as f64, true),
      RegisterValue::Dimension(d) => (d.value_of() as f64 / 65536.0, false),
      RegisterValue::Glue(g) => (g.value_of() as f64 / 65536.0, false),
      _ => (0.0, false),
    },
    _ => (0.0, false),
  }
}

/// The value of a macro the parse's edef left (`\protected\def\w{3pt}`), which pgf assigns to a dimension as it does a
/// register (`\pgfmath@dimen=\w`, pgfmathparser.code.tex:434-438; a bare number is TeX's "Illegal unit of measure");
/// `None` for no macro. One with arguments is no operand: pgf errs and reads 0.
fn pgfmath_macro_dimension(cs: &str) -> Option<f64> {
  let token = T_CS!(cs);
  let definition = lookup_definition(&token).ok().flatten()?;
  if !definition.is_expandable() {
    return None;
  }
  if definition.get_num_args() > 0 {
    report_pgfmath_error(
      "unexpected",
      cs,
      &format!("pgfmath cannot read {cs} without its arguments"),
    );
    return Some(0.0);
  }
  let read = Mouth::new("", None).and_then(|mouth| {
    reading_from_mouth(mouth, move || {
      unread_one(token);
      read_dimension()
    })
  });
  Some(read.map_or(0.0, |value| value.value_of() as f64 / 65536.0))
}

/// The e-TeX expression `text` opens (`\dimexpr`, `\glueexpr`, `\numexpr`, `\muexpr`), read as TeX reads pgf's
/// `\pgfmath@dimen\dimexpr…` (pgfmathparser.code.tex:571-600): its value (points, the integer, or the mu) and the
/// bytes of `text` before the text TeX left (1711.06128, 2206.04438).
fn pgfmath_read_expr(primitive: &str, text: &str) -> Option<(f64, usize)> {
  let tokens = mouth::tokenize_internal(TeXString::assembled(text.to_string()));
  let integer = primitive == "\\numexpr";
  let mu = primitive == "\\muexpr";
  let (value, left) = Mouth::new("", None)
    .and_then(|mouth| {
      reading_from_mouth(mouth, move || {
        unread(tokens);
        let value = if integer {
          read_number()?.value_of() as f64
        } else if mu {
          read_mu_glue()?.value_of() as f64 / 65536.0
        } else {
          read_dimension()?.value_of() as f64 / 65536.0
        };
        let mut left = Vec::new();
        while let Some(token) = read_token()? {
          left.push(token);
        }
        Ok((value, Tokens::new(left).to_string()))
      })
    })
    .ok()?;
  // Where the text left starts in `text`, matched from the end, spaces aside.
  let text = text.trim_end();
  let mut chars = text
    .char_indices()
    .rev()
    .filter(|(_, c)| !c.is_whitespace());
  let mut start = text.len();
  for wanted in left.chars().rev().filter(|c| !c.is_whitespace()) {
    let (at, c) = chars.next()?;
    if c != wanted {
      return None;
    }
    start = at;
  }
  Some((value, start))
}

/// `\wd`/`\ht`/`\dp` of box `number`, in points (Perl `pgfmath_getwidth`/`getheight`/`getdepth`,
/// pgfmath.code.tex.ltxml:499-521): the box register's own getter, a void box 0.
fn pgfmath_box_dimension(dimension: &str, number: i64) -> f64 {
  match lookup_register(dimension, vec![ArgWrap::Number(Number::new(number))]) {
    Ok(Some(RegisterValue::Dimension(d))) => d.value_of() as f64 / 65536.0,
    _ => 0.0,
  }
}

// ==================== Built-in Function Application ====================

/// TeX units recognized by the parser (Perl L714-715)
const PGF_UNITS: &[&str] = &[
  "ex", "em", "pt", "pc", "in", "bp", "cm", "mm", "dd", "cc", "sp",
];

macro_rules! name_list {
  ($(#[$doc:meta])* $test:ident, $all:ident: $($name:literal)*) => {
    const $all: &[&str] = &[$($name),*];
    $(#[$doc])*
    fn $test(name: &str) -> bool { matches!(name, $($name)|*) }
  };
}

name_list! {
  /// A function the native parser computes (Perl L720). `random` and the base conversions run pgf's macros: their
  /// numbers and digits are pgf's (`pgfmathfunctions.random.code.tex`, `pgfmathfunctions.base.code.tex`).
  is_builtin_function, NATIVE_FUNCTIONS:
  "abs" "acos" "array" "dim" "asin" "atan2" "atan" "angle" "ceil" "cos" "cosec" "cosh" "cot" "deg" "exp" "factorial" "floor" "frac" "gcd" "int" "ifthenelse" "iseven" "isodd" "isprime" "ln" "log10" "log2" "max" "min" "mod" "Mod" "neg" "not" "pow" "rad" "real" "round" "scalar" "sec" "sign" "sin" "sinh" "sqrt" "subtract" "tan" "tanh" "add" "and" "divide" "div" "equal" "greater" "less" "multiply" "notequal" "notgreater" "notless" "or" "veclen"
}

name_list! {
  /// A constant, a function without arguments, the native parser computes (Perl L717); `rnd` and `rand` are pgf's.
  is_builtin_constant, NATIVE_CONSTANTS:
  "e" "pi" "false" "true" "axis_height" "rule_thickness"
}

/// pgf's functions that compute on scaled points, each a `\pgfmath<name>@` and the parser's `<name>(…)`: resolved from
/// the name once, so a native primitive calls its function directly.
macro_rules! pgf_functions {
  ($($function:ident = $name:literal),* $(,)?) => {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum PgfFn { $($function),* }
    impl PgfFn {
      fn named(name: &str) -> Option<PgfFn> {
        match name {
          $($name => Some(PgfFn::$function),)*
          _ => None,
        }
      }
      fn name(self) -> &'static str {
        match self {
          $(PgfFn::$function => $name),*
        }
      }
    }
  };
}

pgf_functions! {
  Add = "add", Subtract = "subtract", Neg = "neg", Multiply = "multiply", Divide = "divide", Reciprocal = "reciprocal",
  Div = "div", Mod = "mod", ModPositive = "Mod", Abs = "abs", Sign = "sign", Real = "real", Round = "round",
  Floor = "floor", Ceil = "ceil", Equal = "equal", NotEqual = "notequal", Greater = "greater", Less = "less",
  NotGreater = "notgreater", NotLess = "notless", Ln = "ln", Log2 = "log2", Log10 = "log10", Exp = "exp", Pow = "pow",
  Cos = "cos", Sin = "sin", Tan = "tan", Cot = "cot", Sec = "sec", Cosec = "cosec", Asin = "asin", Acos = "acos",
  Atan = "atan", Atan2 = "atan2", Angle = "angle", Veclen = "veclen", Deg = "deg", Rad = "rad", Sqrt = "sqrt",
  Pi = "pi", E = "e", Cosh = "cosh", Sinh = "sinh", Tanh = "tanh",
}

impl PgfFn {
  /// The function on its operands as pgf computes it (DG 2026-12-05): each scanned as `#1pt` and the result as
  /// `\pgfmath@returnone` holds it, by pgf's own algorithm (its tables, series, long division and digit-by-digit root).
  /// `None` for an operand where pgf errs.
  fn apply(self, a: Sp, b: Sp) -> Option<Sp> {
    use PgfFn::*;
    let flag = |test: bool| if test { Sp::ONE } else { Sp::ZERO };
    let result = match self {
      Add => a + b,
      Subtract => a - b,
      Neg => -a,
      Multiply => a.times(b),
      Divide => pgf_divide(a, b),
      Reciprocal => pgf_inverse(a),
      Div => Sp(pgf_divide(a, b).whole() * UNITY),
      Mod | ModPositive => pgf_mod(a, b, self == ModPositive),
      Abs => a.abs(),
      Sign => Sp(a.0.signum() * UNITY),
      Real => a,
      // round.code.tex: `round` away from zero at .5, `floor`/`ceil` on the scaled points.
      Round => Sp((a.whole() + a.0.signum() * i64::from(a.fraction() >= Sp(UNITY / 2))) * UNITY),
      Floor => Sp(a.0.div_euclid(UNITY) * UNITY),
      Ceil => Sp(-((-a.0).div_euclid(UNITY)) * UNITY),
      Equal => flag(a == b),
      NotEqual => flag(a != b),
      Greater => flag(a > b),
      Less => flag(a < b),
      NotGreater => flag(a <= b),
      NotLess => flag(a >= b),
      Ln => pgf_ln(a)?,
      Log2 => pgf_ln(a)?.times(Sp::of(PGF_LOG2_E)),
      Log10 => pgf_ln(a)?.times(Sp::of(0.43429441)),
      Exp => pgf_exp(a),
      Pow => pgf_pow(a, b)?,
      Cos => pgf_cos(a),
      Sin => pgf_sin(a),
      // trigonometric.code.tex:192-238: `tan` the sine times the cosine's reciprocal, `cot` the reverse.
      Tan => pgf_sin(a).times(pgf_inverse(pgf_cos(a))),
      Cot => pgf_cos(a).times(pgf_inverse(pgf_sin(a))),
      Sec => pgf_inverse(pgf_cos(a)),
      Cosec => pgf_inverse(pgf_sin(a)),
      Asin => pgf_acos(a, true)?,
      Acos => pgf_acos(a, false)?,
      Atan => pgf_atan(a),
      Atan2 | Angle => pgf_atan2(a, b),
      Veclen => pgf_veclen(a, b),
      // trigonometric.code.tex:26-49: 57.29577 degrees to the radian, 3.14159/180 radians to the degree.
      Deg => a.times(Sp::of(57.29577)),
      Rad => a.times(Sp::of(PGF_RAD_PI)).over(180),
      Sqrt => Sp::five_places(pgf_sqrt_root(a)?),
      Pi => Sp::of(PGF_PI),
      E => Sp::of(PGF_E),
      Cosh => pgf_cosh_sinh(a, false),
      Sinh => pgf_cosh_sinh(a, true),
      Tanh => pgf_divide(pgf_cosh_sinh(a, true), pgf_cosh_sinh(a, false)),
    };
    Some(result.returned())
  }
}

/// A built-in function on scaled points, as pgf computes it ([`PgfFn::apply`]), with the forms no primitive has: `int`
/// and `frac` of a number, `max` and `min` of a list. `None` for a function this does not compute, or an operand where
/// pgf errs.
fn pgfmath_apply_sp(name: &str, args: &[f64]) -> Option<Sp> {
  // `int` and `frac` split their operand's text at its point and define the pieces (round.code.tex:83-105): no
  // register scans it or holds them, so `int(16384.4)` is 16384 without an error.
  let text = args.first().copied().unwrap_or(0.0);
  match name {
    "int" => return Some(Sp(text.trunc() as i64 * UNITY)),
    "frac" => return Some(Sp((text.abs().fract() * UNITY_F64).round() as i64)),
    _ => {},
  }
  // (both operands scanned first, each past `\maxdimen` an Error, also for a function pgf does not scan them in: a row)
  let operand = |k: usize| Sp::of(args.get(k).copied().unwrap_or(0.0));
  let (a, b) = (operand(0), operand(1));
  if matches!(name, "max" | "min") && !args.is_empty() {
    let values = args.iter().map(|&v| Sp::of(v));
    let result = if name == "max" {
      values.fold(Sp::of(-16383.0), Sp::max)
    } else {
      values.fold(Sp::of(16383.0), Sp::min)
    };
    return Some(result.returned());
  }
  PgfFn::named(name)?.apply(a, b)
}

/// Apply a built-in function (Perl L556-647): on scaled points ([`pgfmath_apply_sp`]) unless pgf's fpu parses
/// (`exact` false), where the floats are Perl's.
fn pgfmath_apply_fn(name: &str, args: &[f64], exact: bool) -> f64 {
  if exact && let Some(value) = pgfmath_apply_sp(name, args) {
    return value.points();
  }
  let a = args.first().copied().unwrap_or(0.0);
  let b = args.get(1).copied().unwrap_or(0.0);
  match name {
    // Constants
    "e" => E_CONST,
    "pi" => PI,
    "false" => 0.0,
    "true" => 1.0,
    "axis_height" => 2.5,
    "rule_thickness" => 0.39998,
    // Arithmetic
    "add" => a + b,
    "subtract" => a - b,
    "neg" => -a,
    "multiply" => a * b,
    "divide" => pgfmath_divide(a, b),
    "div" => pgfmath_divide(a, b) as i64 as f64,
    "pow" => a.powf(b),
    "abs" => a.abs(),
    "round" => a.round(),
    "floor" => a.floor(),
    "ceil" => a.ceil(),
    "int" => a as i64 as f64,
    "real" => a,
    "mod" | "Mod" => pgfmath_mod(a, b, name == "Mod"),
    "sign" => {
      if a > 0.0 {
        1.0
      } else if a < 0.0 {
        -1.0
      } else {
        0.0
      }
    },
    "factorial" => pgfmath_factorial(a as i64),
    // Trigonometric (input in degrees)
    "sin" => pgfmath_arg_radians(a).sin(),
    "cos" => pgfmath_arg_radians(a).cos(),
    "tan" => pgfmath_arg_radians(a).tan(),
    "cot" => {
      let r = pgfmath_arg_radians(a);
      pgfmath_divide(r.cos(), r.sin())
    },
    "sec" => pgfmath_divide(1.0, pgfmath_arg_radians(a).cos()),
    "cosec" => pgfmath_divide(1.0, pgfmath_arg_radians(a).sin()),
    "asin" => a.asin().to_degrees(),
    "acos" => a.acos().to_degrees(),
    "atan" => a.atan().to_degrees(),
    "atan2" | "angle" => a.atan2(b).to_degrees(),
    "sinh" => a.sinh(),
    "cosh" => a.cosh(),
    "tanh" => a.tanh(),
    // Exponential/logarithmic
    "exp" => a.exp(),
    "ln" => a.ln(),
    "log10" => a.ln() / LOG10,
    "log2" => a.ln() / LOG2,
    "sqrt" => a.sqrt(),
    // Conversion
    "deg" => a.to_degrees(),
    "rad" => a.to_radians(),
    // Comparison/logic
    "equal" => {
      if a == b {
        1.0
      } else {
        0.0
      }
    },
    "greater" => {
      if a > b {
        1.0
      } else {
        0.0
      }
    },
    "less" => {
      if a < b {
        1.0
      } else {
        0.0
      }
    },
    "notequal" => {
      if a != b {
        1.0
      } else {
        0.0
      }
    },
    "notgreater" => {
      if a <= b {
        1.0
      } else {
        0.0
      }
    },
    "notless" => {
      if a >= b {
        1.0
      } else {
        0.0
      }
    },
    "and" => {
      if a != 0.0 && b != 0.0 {
        1.0
      } else {
        0.0
      }
    },
    "or" => {
      if a != 0.0 || b != 0.0 {
        1.0
      } else {
        0.0
      }
    },
    "not" => {
      if a == 0.0 {
        1.0
      } else {
        0.0
      }
    },
    // Misc — variadic, as pgfmathfunctions.misc.code.tex:292-336 declares
    // `min`/`max` `{...}` and folds `\pgfmathmin@@`/`\pgfmathmax@@` over the
    // whole list from the `±16383pt` sentinel; the binary `a.max(b)` dropped
    // every argument past the second (ribbonproofs.sty:1213
    // `min(\@leftPositions)` → wrong `\@stepLeft`, a ribbon re-started
    // "already active" and a `\fi`/`\iffalse` cascade inside the tikz
    // `\foreach`; ribbonproofsmanual 3, pdflatex clean). A single argument
    // goes to pgf's macro (`function_call`).
    "max" => args.iter().copied().fold(-16383.0, f64::max),
    "min" => args.iter().copied().fold(16383.0, f64::min),
    "iseven" => {
      if (a as i64) % 2 == 0 {
        1.0
      } else {
        0.0
      }
    },
    "isodd" => {
      if (a as i64) % 2 != 0 {
        1.0
      } else {
        0.0
      }
    },
    "ifthenelse" => {
      let c = args.get(2).copied().unwrap_or(0.0);
      if a != 0.0 { b } else { c }
    },
    "veclen" => (a * a + b * b).sqrt(),
    "frac" => a - (a as i64 as f64), // fractional part
    _ => {
      // Try user-defined function; if neither built-in nor user-defined,
      // Perl pgfmath.code.tex.ltxml L457-459:
      //   Error('unexpected', $op, undef, "Unimplemented pgfmath operator '$op'");
      //   return 0;
      pgfmath_apply_user_reported(name, args, &[], &[]).0
    },
  }
}

/// Apply a user-defined pgf math function by calling TeX
/// Perl: sub pgfmath_apply (L447-459)
///
/// An argument with text (`arg_texts`, [`pgf_decimal`]) is passed as that text, one in integer form (`arg_ints`) as an
/// integer (`7`, not `7.0`), and the result's own form is returned with it: a body whose `\pgfmathresult` is an
/// integer literal (`\pgfmathparse{#1>0}`, `\def\pgfmathresult{1}`) yields an integer, as pgf leaves it. A function of
/// one argument, or of any number (`...`), takes several as one list, `{1}{2}` (1606.07046's `strcat("a","b")`).
fn pgfmath_apply_user(
  name: &str,
  args: &[f64],
  arg_ints: &[bool],
  arg_texts: &[Option<String>],
) -> UserApply {
  let cs_name = format!("\\pgfmath{}@", name);
  let cs_tok = T_CS!(&cs_name);
  // Check if the function is defined
  if !matches!(lookup_definition(&cs_tok), Ok(Some(_))) {
    return UserApply::Undefined;
  }
  // Build invocation tokens: \pgfmath{name}@{arg1}{arg2}...
  let mut tokens: Vec<Token> = vec![cs_tok];
  let list = args.len() > 1 && pgf_macros::arity(name) == Some(1);
  if list {
    tokens.push(T_BEGIN!());
  }
  for (k, arg) in args.iter().enumerate() {
    let text = arg_texts.get(k).cloned().flatten();
    let int = arg_ints.get(k).copied().unwrap_or(false);
    tokens.push(T_BEGIN!());
    tokens.extend(pgfmath_operand_tokens(*arg, int, text));
    tokens.push(T_END!());
  }
  if list {
    tokens.push(T_END!());
  }
  // pgf's parser leaves the argument in `\pgfmathresult`, `{0.5}{4}` for several (pgfmathparser.code.tex:938, :964-979),
  // and a body that sets none returns it.
  let _ = match args.len() {
    0 => Ok(()),
    1 => def_pgfmath_result(tokens[2..tokens.len() - 1].to_vec()),
    _ if list => def_pgfmath_result(tokens[2..tokens.len() - 1].to_vec()),
    _ => def_pgfmath_result(tokens[1..].to_vec()),
  };
  // Reset the global `\ifpgfmathunitsdeclared` flag BEFORE digesting the body
  // so that, afterwards, the flag reflects ONLY whether THIS function body
  // parsed a unit'd value. A user function body may run a nested
  // `\pgfmathparse` (e.g. pgfplots' `pgfplotsbarwidthgeneric` body parses the
  // `<bar width>pt` dimension); the outer parser must inherit that via
  // `absorb_units_flag` so it doesn't clobber the flag back to false on exit.
  // Without the reset a prior parse's stale flag would leak in for bodies that
  // set `\pgfmathresult` directly (e.g. `\def\pgfmathresult{42}`). Mirrors
  // Perl, where `\ifpgfmathunitsdeclared` is a persistent global threaded
  // through nested evaluations. Fixes `bar shift={\pgfplotbarwidth}` under
  // `symbolic x coords` (2110.14597).
  let _ = digest(Tokens::from(vec![T_CS!("\\pgfmathunitsdeclaredfalse")]));
  // Digest the invocation (sets \pgfmathresult) inside the parse's group
  // (`pgfmath_grammar::evaluate`): what the body defines locally — a tikzmath function's
  // parameters `\cx=#1` — is seen by later calls of the same parse and gone after it. Ungrouped
  // (Perl pgfmath.code.tex.ltxml:452-455 too, KPE #421), 2605.28612's indexed variable
  // `\CircleCenterX1` read the leaked parameter: `0`, `1` → `01`, then 11, 111 cm.
  let _ = digest(Tokens::from(tokens));
  // Read back \pgfmathresult via expansion
  let result = do_expand(Tokens::from(vec![T_CS!("\\pgfmathresult")]));
  let Ok(result_tokens) = result else {
    return UserApply::Text(String::new());
  };
  let s = result_tokens.to_string();
  let s = s.trim();
  // (only a decimal is a number: `hex(485)` is the text `1e5`)
  match pgf_decimal(s).map(|_| s.parse::<f64>()) {
    Some(Ok(value)) => UserApply::Value(value, s.parse::<i64>().is_ok(), Some(s.to_string())),
    // (its commands kept, as the parse's own argument is read)
    _ => UserApply::Text(
      pgfmath_edef(Tokens::from(vec![T_CS!("\\pgfmathresult")]))
        .map(|kept| pgfmath_input_text(kept).trim().to_string())
        .unwrap_or_default(),
    ),
  }
}

/// The outcome of calling a pgfmath function through its TeX body.
enum UserApply {
  /// The result, whether it is in integer form, and its text where it is a decimal pgf keeps as written (`1.41421`,
  /// `.5`; pgf's result is the `\pgfmathresult` the body leaves).
  Value(f64, bool, Option<String>),
  /// The body left a `\pgfmathresult` that is not a number, which pgf keeps (a colour's name).
  Text(String),
  /// No `\pgfmath<name>@` is defined.
  Undefined,
}

/// [`pgfmath_apply_user`], its body run once, an undefined operator reported (Perl pgfmath.code.tex.ltxml:457-459) and
/// read as 0. Text has the number an operation reads from it, 0 where it reads none.
fn pgfmath_apply_user_reported(
  name: &str,
  args: &[f64],
  arg_ints: &[bool],
  arg_texts: &[Option<String>],
) -> (f64, bool, Option<String>) {
  match pgfmath_apply_user(name, args, arg_ints, arg_texts) {
    UserApply::Value(value, int, text) => (value, int, text),
    UserApply::Text(text) => (pgfmath_grammar::text_as_number(&text).0, false, Some(text)),
    UserApply::Undefined => {
      let message = format!("Unimplemented pgfmath operator '{name}'");
      report_pgfmath_error("unexpected", name, &message);
      (0.0, false, None)
    },
  }
}

// ==================== Recursive Descent Parser ====================
// Faithful translation of the Parse::RecDescent grammar from
// pgfmath.code.tex.ltxml L653-732
//
// Grammar rules:
//   formula     : expr ? expr : expr | expr CMP expr | expr
//   expr        : term (ADDOP term)*
//   term        : factor (MULOP factor)*
//   factor      : simplefactor (^ simplefactor | !)*   (postfix ! and r wait for the ^ chain after them)
//   simplefactor: ( formula ) | PREFIX simplefactor | FUNCTION(...) |
//                 FUNCTION0 | NUMBER UNIT | NUMBER | REGISTER

/// Read the global `\ifpgfmathunitsdeclared` boolean — true iff the most
/// recent (possibly nested) evaluation parsed a unit'd value. The winnow
/// grammar inherits this after a user function/constant via
/// `pgfmath_grammar::absorb_units_flag`; see `pgfmath_apply_user`, which resets
/// the flag before digesting each user body. Mirrors Perl, where
/// `\ifpgfmathunitsdeclared` is a persistent global threaded through nested
/// evaluations. Lives at file scope (not in the grammar module) because
/// `if_condition` / `T_CS!` come from the crate prelude here.
fn pgfmath_units_declared_global() -> bool {
  if_condition(&T_CS!("\\ifpgfmathunitsdeclared")).unwrap_or(None) == Some(true)
}

// ── pgfmath grammar (winnow; #171 family) ────────────────────────────────
// A 1:1 port of the battle-tested hand-written recdescent above-replaced
// (which itself mirrored Perl pgfmath.code.tex.ltxml's Parse::RecDescent
// grammar, `<skip:'[\s\{\}]*'>`), preserving its post-port improvements —
// gated by the 64-expression golden corpus + the 85_pgf/86_tikz suites.
// State (`units_declared`) rides the winnow `Stateful` input and is NOT
// rolled back on backtrack, matching the original's flag semantics.
mod pgfmath_grammar {
  use std::borrow::Cow;

  use latexml_core::{T_CS, stomach::digest, tokens::Tokens};
  use winnow::{
    error::{ContextError, ErrMode},
    prelude::*,
    stream::Stream,
  };

  use super::{
    PGF_UNITS, Sp, is_builtin_constant, is_builtin_function, pgf_divide, pgf_macros,
    pgfmath_apply_fn, pgfmath_arith, pgfmath_cmp_op, pgfmath_convert, pgfmath_divide,
    pgfmath_factorial, pgfmath_register_lookup,
  };

  pub(super) type In<'a> = winnow::Stateful<&'a str, Flags>;

  #[derive(Debug, Default, Clone)]
  pub(super) struct Flags {
    pub units_declared: bool,
    /// arXiv-fork c52d3cf6: comparison operators return INTEGERS
    /// (`2 == 2` -> "1", not "1.0") so `\ifnum\pgfmathresult=1`-style
    /// tests work downstream.
    pub int_result:     bool,
    /// A user function was called: the parse's `\begingroup` is open (see `evaluate`).
    pub group_open:     bool,
    /// The value is not a number: an array's text element, or an array, as pgf's `\pgfmathresult` holds it.
    pub text_result:    Option<String>,
    /// pgf computes on scaled points (`super::Sp`): not in its fpu.
    pub exact:          bool,
    /// Input the parse left unread.
    pub unread:         bool,
    /// The value a stray `)` or `]` reduced (see `formula_carrying`), the next operand's: value, integer flag, text.
    carried:            Option<(f64, bool, Option<String>)>,
    /// The operand before the last operator or `,`, which pgf still has in `\pgfmathresult` (see [`left_operand`]).
    left:               Option<(f64, bool, Option<String>)>,
  }

  /// The literal [`try_number`] read: digits and points, a base prefix's digits, or an exponent's.
  enum Literal {
    Decimal(String),
    Based,
    Scientific,
  }

  /// A control sequence's operand ([`try_cs_register`]): a dimension, which scales a number before it; a count, an
  /// integer that takes its place; an expression's value, which takes its place.
  enum CsOperand {
    Scales(f64),
    Count(f64),
    Replaces(f64),
  }

  impl CsOperand {
    /// The operand's value after `number`, the parse's integer flag set from it.
    fn after(self, i: &mut In, number: f64) -> f64 {
      i.state.int_result = matches!(self, CsOperand::Count(_));
      match self {
        CsOperand::Scales(value) => number * value,
        CsOperand::Count(value) | CsOperand::Replaces(value) => value,
      }
    }
  }

  /// An element of a pgfmath array, `{"a",1+1,{2,3}}` (pgfmathparser.code.tex:951-954, `"` :392, :931): pgf keeps each
  /// as its result, in a parser that has only numbers these are kept apart.
  enum ArrayElement {
    Number(f64, bool),
    Text(String),
    Array(Vec<ArrayElement>),
  }

  impl ArrayElement {
    /// As `\pgfmathresult` holds it: `2`, `2.0`, `up`, an array as its elements' groups, `{1}{2}`.
    fn result_text(&self) -> String {
      match self {
        ArrayElement::Number(value, true) => format!("{}", *value as i64),
        ArrayElement::Number(value, false) => super::format_parse_result(*value, ""),
        ArrayElement::Text(text) => text.clone(),
        ArrayElement::Array(elements) => elements
          .iter()
          .map(|element| format!("{{{}}}", element.result_text()))
          .collect(),
      }
    }
  }

  /// Whether an unpaired backslash stands before `byte`: an accent's `\"` is no quote, the one of `\\"` ends its string.
  /// `escape` is the scan's state.
  pub(super) fn escaped(escape: &mut bool, byte: u8) -> bool {
    let was = *escape;
    *escape = byte == b'\\' && !was;
    was
  }

  /// The index of a `{`-group's closing brace in `s`, which starts with it (a quoted string's braces count for nothing).
  pub(super) fn matching_brace(s: &str) -> Option<usize> {
    let mut depth = 0usize;
    let (mut quoted, mut escape) = (false, false);
    for (at, byte) in s.bytes().enumerate() {
      let escaped = escaped(&mut escape, byte);
      match byte {
        b'"' if !escaped => quoted = !quoted,
        b'{' if !quoted => depth += 1,
        b'}' if !quoted => {
          depth -= 1;
          if depth == 0 {
            return Some(at);
          }
        },
        _ => {},
      }
    }
    None
  }

  /// Whether the `{`-group `s` starts with is an array, not the grouping the grammar skips: one indexed, `{…}[i]`, or a
  /// list that is the rest of the formula, `{1,2,3}`.
  fn opens_array(s: &str) -> bool {
    let Some(end) = matching_brace(s) else {
      return false;
    };
    let after = s[end + 1..].trim_start();
    after.starts_with('[')
      || (after.is_empty() && {
        let inner = &s[1..end];
        inner.trim_start().starts_with('"')
          || super::split_top_commas(inner).is_some_and(|l| l.len() > 1)
      })
  }

  /// The string `rest` goes on with, its opening `"` read, and what follows its closing one: pgf's delimited argument
  /// `#1"` (pgfmathparser.code.tex:392), which an accent's `\"` or a `"` in braces does not end, and whose braces go
  /// where they hold all of it.
  fn quoted(rest: &str) -> Option<(&str, &str)> {
    let (mut depth, mut escape) = (0usize, false);
    for (at, byte) in rest.bytes().enumerate() {
      if escaped(&mut escape, byte) {
        continue;
      }
      match byte {
        b'{' => depth += 1,
        b'}' => depth = depth.saturating_sub(1),
        b'"' if depth == 0 => {
          let text = &rest[..at];
          let text = match text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
            Some(inner) if matching_brace(text) == Some(at - 1) => inner,
            _ => text,
          };
          return Some((text, &rest[at + 1..]));
        },
        _ => {},
      }
    }
    None
  }

  /// A number is wanted here, where the value so far may be text. pgf's arithmetic reads an operand as TeX reads
  /// `\pgfmath@x=#1pt` (pgfmathfunctions.basic.code.tex), so [`text_as_number`] gave the value and text a number can't
  /// be read from is "Missing number, treated as zero" (live pgf, `{"a","b"}[0]+1` is 1.0 and that error).
  fn number_wanted(i: &mut In) { operand_text(i); }

  /// [`number_wanted`] of the operand an operator follows, kept as what a function without arguments finds in
  /// `\pgfmathresult`: pgf calls it as it reads its name (pgfmathparser.code.tex:689-692), so `3+f` is 6.0 where `f`'s
  /// body sets nothing.
  fn left_operand(i: &mut In, value: f64) {
    let int = i.state.int_result;
    let text = operand_text(i);
    i.state.left = Some((value, int, text));
  }

  /// The value's text, taken as an operand ([`number_wanted`]): kept where a number reads from it, the text pgf hands
  /// the operation.
  fn operand_text(i: &mut In) -> Option<String> {
    let text = i.state.text_result.take()?;
    if text_as_number(&text).1 {
      return Some(text);
    }
    super::report_pgfmath_error(
      "expected",
      "<number>",
      "Missing number, treated as zero: a pgfmath string in arithmetic",
    );
    None
  }

  /// The number TeX reads from a text value followed by `pt`, and whether it reads all it should: `1` and `1.5`, a unit
  /// of its own (`1pt` and `1cm`, whose `pt` left over prints in pgf's null font), but `1e2` is 1 and an illegal unit,
  /// `a` is a missing number.
  pub(super) fn text_as_number(text: &str) -> (f64, bool) {
    let sign = text
      .bytes()
      .take_while(|b| matches!(b, b'+' | b'-'))
      .count();
    let mut point = false;
    let digits = text[sign..]
      .bytes()
      .take_while(|b| b.is_ascii_digit() || (*b == b'.' && !std::mem::replace(&mut point, true)))
      .count();
    let (number, unit) = text.split_at(sign + digits);
    let negative = number.bytes().filter(|b| *b == b'-').count() % 2 == 1;
    let Ok(value) = number[sign..].parse::<f64>() else {
      return (0.0, false);
    };
    let value = if negative { -value } else { value };
    if unit.is_empty() {
      return (value, true);
    }
    match PGF_UNITS.iter().find(|known| unit.starts_with(**known)) {
      Some(known) => (pgfmath_convert(value, known), true),
      None => (value, false),
    }
  }

  /// The bytes of the token `text` opens with: a character, or a control sequence (one spelled `\csname…\endcsname`
  /// by `pgfmath_input_text` whole).
  fn token_width(text: &str) -> usize {
    if text.starts_with("\\csname ")
      && let Some((_, len)) = cs_at(text)
    {
      return len;
    }
    match text.strip_prefix('\\') {
      Some(name) => {
        let letters = name.bytes().take_while(u8::is_ascii_alphabetic).count();
        1 + if letters > 0 {
          letters
        } else {
          name.chars().next().map_or(0, char::len_utf8)
        }
      },
      None => text.chars().next().map_or(0, char::len_utf8),
    }
  }

  /// The tokens of a value, as elements: `\pgfmatharray@@`'s undelimited argument skips spaces, and takes a group whole.
  /// A robust command is `\protect` and its inner command in pgf's `\protected@edef` (2607.05393's `"\phantom{64}"`).
  fn text_tokens(text: &str) -> Vec<ArrayElement> {
    let mut tokens = Vec::new();
    let mut rest = text.trim_start();
    while let Some(c) = rest.chars().next() {
      let width = if c == '{' {
        matching_brace(rest).map_or(1, |end| end + 1)
      } else {
        token_width(rest)
      };
      let (token, tail) = rest.split_at(width);
      if c == '\\' && pgf_macros::stands_for_a_robust_command(token) {
        tokens.push(ArrayElement::Text("\\protect".to_string()));
      }
      tokens.push(ArrayElement::Text(
        token
          .strip_prefix('{')
          .and_then(|t| t.strip_suffix('}'))
          .unwrap_or(token)
          .to_string(),
      ));
      rest = tail.trim_start();
    }
    tokens
  }

  /// What `\pgfmath@collect@`'s `\pgfmath@bgroup@strip` leaves of a string in a list of two or more
  /// (pgfmathparser.code.tex:963, :984-1009): its re-read `\pgfmath@bgroup@@@strip#1#2#3` takes two undelimited arguments,
  /// which skip the spaces before them, so a space before the first token or the second goes and any later one stays
  /// (`"a b"` is `ab`, `"a ? b"` is `a? b`, `"ab c"` stays). A string that opens with a group is kept whole.
  fn collected_string(text: &str) -> String {
    let rest = text.trim_start();
    if rest.starts_with('{') {
      return text.to_string();
    }
    let first = token_width(rest);
    let (head, tail) = rest.split_at(first);
    // (a control word keeps the space that ends it, which is no token)
    let word = head.len() > 2 && head.starts_with('\\');
    if word {
      rest.to_string()
    } else {
      format!("{head}{}", tail.trim_start())
    }
  }

  /// The elements of the array `{…}` the input starts at (each a string, a nested array, or a formula), consumed.
  fn array_literal(i: &mut In) -> ModalResult<Vec<ArrayElement>> {
    let text = i.input;
    let Some(end) = matching_brace(text) else {
      return fail();
    };
    let inner = &text[1..end];
    let mut elements = Vec::new();
    if !inner.trim().is_empty() {
      let pieces = super::split_top_commas(inner).unwrap_or_default();
      let collected = pieces.len() > 1;
      for piece in pieces {
        let piece = piece.trim();
        let string = piece
          .strip_prefix('"')
          .and_then(quoted)
          .filter(|(_, rest)| rest.is_empty());
        if let Some((string, _)) = string {
          elements.push(ArrayElement::Text(if collected {
            collected_string(string)
          } else {
            string.to_string()
          }));
        } else if piece.is_empty() {
          elements.push(ArrayElement::Text(String::new()));
        } else if piece.starts_with('{') && matching_brace(piece) == Some(piece.len() - 1) {
          i.input = piece;
          let mut inner = array_literal(i)?;
          // (a list's strip takes a lone string's braces too: `{{"a b"},"d"}[0]` is `ab`)
          elements.push(match inner.as_mut_slice() {
            [ArrayElement::Text(text)] if collected => ArrayElement::Text(collected_string(text)),
            _ => ArrayElement::Array(inner),
          });
        } else {
          i.input = piece;
          let value = formula(i);
          let number = value.unwrap_or(0.0);
          elements.push(match i.state.text_result.take() {
            Some(string) => ArrayElement::Text(string),
            None => ArrayElement::Number(number, i.state.int_result),
          });
        }
      }
    }
    i.input = &text[end + 1..];
    Ok(elements)
  }

  /// `elements[index]`, `index` truncated as `\pgfmath@count=#2` does; out of bounds is pgf's error and result 0.
  fn array_element(elements: Vec<ArrayElement>, index: f64) -> ArrayElement {
    let chosen = if index.trunc() >= 0.0 {
      elements.into_iter().nth(index.trunc() as usize)
    } else {
      None
    };
    chosen.unwrap_or_else(|| {
      super::report_pgfmath_error(
        "unexpected",
        "array",
        "PGF Math Error: Array index out of bounds.",
      );
      ArrayElement::Number(0.0, true)
    })
  }

  /// `array(…)` opens every lone inner list, as TeX strips the braces of an argument that is one group
  /// (`\pgfmath@function@@@@process`): `array({{{1,2,3}}},1)` is 2. The index form `{{1,2,3}}[0]` keeps it.
  fn lone_lists_opened(mut elements: Vec<ArrayElement>) -> Vec<ArrayElement> {
    while let [ArrayElement::Array(inner)] = elements.as_mut_slice() {
      elements = std::mem::take(inner);
    }
    elements
  }

  /// `elements[index]` of a list as pgf holds it. A list of one is no group of groups: `\pgfmatharray@@` indexes the tokens
  /// of its value, `{"ab"}[1]` is `b`, `{1cm}[0]` is `2` (pgfmathfunctions.misc.code.tex:243-262), and one such list inside
  /// another is that value's group, `{{"ab"}}[0]` is `ab`.
  fn list_element(mut elements: Vec<ArrayElement>, index: f64) -> ArrayElement {
    let is_value = |element: &ArrayElement| !matches!(element, ArrayElement::Array(_));
    match elements.as_mut_slice() {
      [ArrayElement::Array(inner)] if inner.len() == 1 && is_value(&inner[0]) => {
        array_element(std::mem::take(inner), index)
      },
      [one] if is_value(one) => array_element(text_tokens(&one.result_text()), index),
      _ => array_element(elements, index),
    }
  }

  /// A function's argument: its value, integer form and text.
  type Argument = (f64, bool, Option<String>);

  /// The value of a whole array element: a number as it is, text in the result, an array as its text.
  fn array_value(i: &mut In, value: ArrayElement) -> f64 {
    match value {
      ArrayElement::Number(number, int) => {
        i.state.int_result = int;
        number
      },
      other => {
        let text = other.result_text();
        let number = text_as_number(&text).0;
        i.state.text_result = Some(text);
        i.state.int_result = false;
        number
      },
    }
  }

  /// `{…}` and its accesses `[i][j]…` (pgfmathparser.code.tex:943-949 `\pgfmath@startindex@`, which gives an array
  /// element back in a group of its own: `{{1,2},{3,4}}[1]` is `{{3}{4}}`). Live pgf for each form, repro
  /// graphics-tikz/pgfmath_array_primary_and_strings.
  fn array_primary(i: &mut In) -> ModalResult<f64> {
    let mut value = ArrayElement::Array(array_literal(i)?);
    let mut indexed = false;
    loop {
      let spaces = i.input.bytes().take_while(u8::is_ascii_whitespace).count();
      if i.input.as_bytes().get(spaces) != Some(&b'[') {
        break;
      }
      bump(i, spaces + 1);
      let index = formula(i)?;
      number_wanted(i);
      eat(i, b']');
      value = match value {
        ArrayElement::Array(elements) => list_element(elements, index),
        // an index into what is no array: pgf reads its one token as the array
        other => array_element(vec![other], index),
      };
      indexed = true;
    }
    // (a whole formula's braces go before pgf reads it, pgfmathparser.code.tex:139: `{"a"}` is `"a"`)
    if !indexed
      && let ArrayElement::Array(elements) = &mut value
      && matches!(elements.as_slice(), [ArrayElement::Text(_)])
    {
      value = elements.remove(0);
    }
    let array = indexed && matches!(value, ArrayElement::Array(_));
    let number = array_value(i, value);
    if array {
      i.state.text_result = i.state.text_result.take().map(|text| format!("{{{text}}}"));
    }
    Ok(number)
  }

  fn fail<T>() -> ModalResult<T> { Err(ErrMode::Backtrack(ContextError::new())) }

  /// `\pgfmathparse` evaluates in one group (pgfmathparser.code.tex:21, :145-148,
  /// `\pgfmath@smuggleone\pgfmathresult\endgroup`): a user function's body runs in it, so what
  /// one call defines locally is seen by a later call of the same parse and gone after it. Opened
  /// on the first user call (a parse of builtins digests nothing), closed by `evaluate`.
  fn open_parse_group(i: &mut In) {
    if !i.state.group_open {
      let _ = digest(Tokens::from(vec![T_CS!("\\begingroup")]));
      i.state.group_open = true;
    }
  }

  /// Parse `input` as a formula, closing the parse's group if a user function opened it; the
  /// units flag, global in pgf (pgfmathparser.code.tex:51-52), is set after the group from the
  /// parse's own.
  pub(super) fn evaluate(input: &str) -> (ModalResult<f64>, Flags) {
    let state = Flags {
      exact: !super::fpu_active(),
      ..Flags::default()
    };
    let mut stream = winnow::Stateful { input, state };
    // At the top level a stray `)` or `]` reduces the whole operator stack (2401.12327).
    let result = formula_carrying(&mut stream, b")]");
    sb(&mut stream);
    stream.state.unread = !stream.input.is_empty();
    if stream.state.group_open {
      // The parse's own units flag (each user body reset the global one before it ran).
      let units = if stream.state.units_declared {
        "\\pgfmathunitsdeclaredtrue"
      } else {
        "\\pgfmathunitsdeclaredfalse"
      };
      let _ = digest(Tokens::from(vec![T_CS!("\\endgroup")]));
      let _ = digest(Tokens::from(vec![T_CS!(units)]));
    }
    (result, stream.state)
  }

  /// A formula, and its continuation past each stray closer in `closers`. pgf's `)` and `]` are postfix operators that
  /// reduce the operator stack down to an operator of lower precedence (pgfmathparser.code.tex:757-795, :923-925): with
  /// no `(` or `[` open, `2*3)*5` is `(2*3)*5`, 30.0. `]` (6) stops at a `(` (5), so inside a group or a function's
  /// argument only a `]` is stray and the group goes on: `2-(1+2]*5)` is -13.0, as `2-((1+2)*5)`.
  fn formula_carrying(i: &mut In, closers: &[u8]) -> ModalResult<f64> {
    let mut result = formula(i);
    while let Ok(value) = result {
      sb(i);
      let cp = i.checkpoint();
      if !first(i).is_some_and(|byte| closers.contains(&byte)) {
        break;
      }
      bump(i, 1);
      let (int, text) = (i.state.int_result, i.state.text_result.take());
      let units = i.state.units_declared;
      i.state.carried = Some((value, int, text.clone()));
      result = formula(i);
      if result.is_err() {
        // What follows is no operator's operand: the value stands, the rest is left unread.
        i.reset(&cp);
        (i.state.int_result, i.state.text_result) = (int, text);
        i.state.units_declared = units;
        i.state.carried = None;
        return Ok(value);
      }
    }
    result
  }

  /// The grammar-wide skip: `[\s\{\}]*`, but for the brace of an array.
  fn sb(i: &mut In) {
    let bytes = i.input.as_bytes();
    let mut n = 0;
    while let Some(byte) = bytes.get(n) {
      match byte {
        b' ' | b'\t' | b'\n' | b'\r' | b'}' => n += 1,
        b'{' if !opens_array(&i.input[n..]) => n += 1,
        _ => break,
      }
    }
    i.input = &i.input[n..];
  }
  fn first(i: &In) -> Option<u8> { i.input.as_bytes().first().copied() }
  fn second(i: &In) -> Option<u8> { i.input.as_bytes().get(1).copied() }
  fn bump(i: &mut In, n: usize) { i.input = &i.input[n..]; }
  fn eat(i: &mut In, b: u8) -> bool {
    sb(i);
    if first(i) == Some(b) {
      bump(i, 1);
      true
    } else {
      false
    }
  }

  /// formula := logic ('?' logic ':' logic)*
  ///
  /// pgf's precedences (pgfmathparser.code.tex:898-916): `?` 100 and `:` 101 are the loosest,
  /// then `&&`/`||` 200, the comparisons 250, `+`/`-` 500; so chained ternaries group to the
  /// left, `a?b:c?d:e` is `(a?b:c)?d:e`. The ternary yields its chosen branch as that branch
  /// left the result (an integer literal stays `7`, arithmetic gives a real); a missing `:`
  /// branch is 0.
  pub(super) fn formula(i: &mut In) -> ModalResult<f64> {
    let mut condition = logic(i)?;
    loop {
      sb(i);
      if !eat(i, b'?') {
        return Ok(condition);
      }
      left_operand(i, condition);
      // An operand left out is empty text, on either side (pgf's operators take what stands between them, :915-916;
      // `x ? : "dashed"`, 1605.07639).
      let left_out = || (0.0, false, Some(String::new()), None);
      sb(i);
      let (then_val, then_int, then_text, then_literal) = if first(i) == Some(b':') {
        left_out()
      } else {
        branch(i)?
      };
      let (else_val, else_int, else_text, else_literal) = if eat(i, b':') {
        i.state.left = Some((then_val, then_int, then_text.clone()));
        sb(i);
        if matches!(first(i), None | Some(b')')) {
          left_out()
        } else {
          branch(i)?
        }
      } else {
        (0.0, false, None, None)
      };
      // Beside a string a decimal branch is the literal pgf keeps (`x ? "a" : 2.50`); two numbers as before.
      let (then_text, else_text) = match (then_text, else_text) {
        (None, Some(text)) => (then_literal.map(str::to_string), Some(text)),
        (Some(text), None) => (Some(text), else_literal.map(str::to_string)),
        both => both,
      };
      i.state.text_result = if condition != 0.0 {
        then_text
      } else {
        else_text
      };
      let (value, int) = if condition != 0.0 {
        (then_val, then_int)
      } else {
        (else_val, else_int)
      };
      i.state.int_result = int;
      condition = value;
    }
  }

  /// A branch of `?:`: its value, integer form, text, and its [`decimal_literal`].
  fn branch<'a>(i: &mut In<'a>) -> ModalResult<(f64, bool, Option<String>, Option<&'a str>)> {
    let input = i.input;
    let value = logic(i)?;
    let text = i.state.text_result.take();
    Ok((
      value,
      i.state.int_result,
      text,
      decimal_literal(input, i.input),
    ))
  }

  /// What was read of `input` up to `rest`, where it is digits and a point alone.
  fn decimal_literal<'a>(input: &'a str, rest: &str) -> Option<&'a str> {
    let read = input[..input.len() - rest.len()].trim();
    (read.contains('.') && read.bytes().all(|c| c.is_ascii_digit() || c == b'.')).then_some(read)
  }

  /// logic := relation (('&&'|'||') relation)*, an integer.
  fn logic(i: &mut In) -> ModalResult<f64> {
    let mut left = relation(i)?;
    loop {
      sb(i);
      let op = match i.input.as_bytes() {
        [b'&', b'&', ..] => "&&",
        [b'|', b'|', ..] => "||",
        _ => break,
      };
      let cp = i.checkpoint();
      bump(i, 2);
      left_operand(i, left);
      match relation(i) {
        Ok(right) => {
          number_wanted(i);
          left = pgfmath_cmp_op(op, left, right, i.state.exact);
          i.state.int_result = true;
        },
        Err(_) => {
          i.reset(&cp);
          break;
        },
      }
    }
    Ok(left)
  }

  /// relation := expr (CMPOP expr)*, left-associative, an integer.
  fn relation(i: &mut In) -> ModalResult<f64> {
    let mut left = expr(i)?;
    loop {
      let cp = i.checkpoint();
      let Some(op) = cmp_op(i) else {
        break;
      };
      left_operand(i, left);
      match expr(i) {
        Ok(right) => {
          number_wanted(i);
          left = pgfmath_cmp_op(&op, left, right, i.state.exact);
          i.state.int_result = true;
        },
        Err(_) => {
          i.reset(&cp);
          break;
        },
      }
    }
    Ok(left)
  }

  fn cmp_op(i: &mut In) -> Option<String> {
    sb(i);
    let b = i.input.as_bytes();
    if b.len() >= 2
      && let two @ (b"==" | b"!=" | b">=" | b"<=") = &[b[0], b[1]]
    {
      let op = std::str::from_utf8(two.as_slice()).unwrap().to_string();
      bump(i, 2);
      return Some(op);
    }
    match b.first() {
      Some(c @ (b'>' | b'<')) => {
        let op = (*c as char).to_string();
        bump(i, 1);
        Some(op)
      },
      _ => None,
    }
  }

  /// expr := term (('+'|'-') term)*
  fn expr(i: &mut In) -> ModalResult<f64> {
    let mut result = term(i)?;
    loop {
      sb(i);
      match first(i) {
        Some(b'+') => {
          bump(i, 1);
          left_operand(i, result);
          let right = term(i)?;
          result = pgfmath_arith(i.state.exact, result, right, |a, b| a + b, |a, b| a + b);
          number_wanted(i);
          // Arithmetic yields a real: `2+(1<2)` → "3.0", NOT the integer a bare
          // comparison produces (pgfmath ground truth). A comparison anywhere in
          // an operand set int_result; combining it arithmetically clears that.
          i.state.int_result = false;
        },
        Some(b'-') => {
          bump(i, 1);
          left_operand(i, result);
          let right = term(i)?;
          result = pgfmath_arith(i.state.exact, result, right, |a, b| a - b, |a, b| a - b);
          number_wanted(i);
          i.state.int_result = false;
        },
        _ => break,
      }
    }
    Ok(result)
  }

  /// term := factor (('*'|'/') factor | 'r' power_tail)* — postfix `r` (deg, 600) is below `*`/`/` (700), `!` (800)
  /// and `^` (900): pgf's operator stack holds it until the term ends, so it applies to the product so far and to the
  /// powers and factorials after it (`4/2r` (4/2)r, `3*2r^2` ((3*2)^2)r; pgfmathparser.code.tex:765-790, 900-919).
  fn term(i: &mut In) -> ModalResult<f64> {
    let mut result = factor(i)?;
    let mut degrees = 0;
    loop {
      sb(i);
      match first(i) {
        Some(b'r') if !second(i).map(|c| c.is_ascii_alphabetic()).unwrap_or(false) => {
          bump(i, 1);
          number_wanted(i);
          degrees += 1;
          result = power_tail(i, result)?;
          i.state.int_result = false;
        },
        Some(b'*') => {
          bump(i, 1);
          left_operand(i, result);
          let right = factor(i)?;
          result = pgfmath_arith(i.state.exact, result, right, Sp::times, |a, b| a * b);
          number_wanted(i);
          // See expr(): arithmetic demotes a comparison's integer to a real
          // (`2*(1<2)` → "2.0", not "2").
          i.state.int_result = false;
        },
        Some(b'/') => {
          bump(i, 1);
          left_operand(i, result);
          // Infix `/` is pgf's `divide`: a zero divisor leaves the dividend.
          let right = factor(i)?;
          result = pgfmath_arith(i.state.exact, result, right, pgf_divide, pgfmath_divide);
          number_wanted(i);
          i.state.int_result = false;
        },
        _ => break,
      }
    }
    for _ in 0..degrees {
      result = pgfmath_apply_fn("deg", &[result], i.state.exact);
    }
    Ok(result)
  }

  /// factor := simplefactor power_tail
  fn factor(i: &mut In) -> ModalResult<f64> {
    let base = simplefactor(i)?;
    power_tail(i, base)
  }

  /// power_tail := ('^' simplefactor | '!')* — `^` (900) left-associative (`2^3^2` 64.0); a postfix `!` (800) waits
  /// on the stack for the `^` chain after it, so it applies to the whole power (`2^2!` 24.0, `2!^2` (2^2)! 24.0).
  fn power_tail(i: &mut In, mut result: f64) -> ModalResult<f64> {
    let mut factorials = 0;
    loop {
      sb(i);
      match first(i) {
        Some(b'^') => {
          bump(i, 1);
          left_operand(i, result);
          let exp = simplefactor(i)?;
          number_wanted(i);
          i.state.int_result = false; // exponentiation yields a real
          result = pgfmath_apply_fn("pow", &[result, exp], i.state.exact);
        },
        Some(b'!') if second(i) != Some(b'=') => {
          bump(i, 1);
          number_wanted(i);
          factorials += 1;
          i.state.int_result = false;
        },
        _ => break,
      }
    }
    for _ in 0..factorials {
      result = pgfmath_factorial(result as i64);
    }
    Ok(result)
  }

  /// simplefactor — the atom: parens, prefix ops, numbers (with unit/register
  /// suffix), registers, identifiers (functions/constants), lone dot.
  fn simplefactor(i: &mut In) -> ModalResult<f64> {
    if let Some((value, int, text)) = i.state.carried.take() {
      (i.state.int_result, i.state.text_result) = (int, text);
      return Ok(value);
    }
    sb(i);
    // A value is a real unless it is an integer literal, a comparison, or an integer function
    // (pgf keeps `7` and `(7)` as typed; `-7`, `\pgf@x`, `2pt`, `max(1,2)` print `.0`).
    i.state.int_result = false;
    match first(i) {
      None => return fail(),
      Some(b'{') => return array_primary(i),
      // A quoted operand (`\pgfmath@parse@operand@quote`, :392-396): its text is the result, which an operation reads
      // a number from (colour names: 2601.14798, 1802.04876).
      Some(b'"') => {
        let input = i.input;
        let Some((text, after)) = quoted(&input[1..]) else {
          return fail();
        };
        bump(i, input.len() - after.len());
        i.state.text_result = Some(text.to_string());
        return Ok(text_as_number(text).0);
      },
      Some(b'(') => {
        bump(i, 1);
        let val = formula_carrying(i, b"]")?;
        sb(i);
        eat(i, b')'); // forgive unclosed at end (Perl)
        return Ok(val);
      },
      Some(b'-') => {
        // Unary minus is pgf's `neg` at precedence 500 (pgfmathfunctions.basic.code.tex:46-49), below `r` (600),
        // `*` and `/` (700), `!` (800) and `^` (900): it negates the whole term after it (`-2^2` -4.0, `-3!` -6.0,
        // `8/-2*2` -2.0, `2^-1*3` 0.125 in pdflatex; witness 2311.02367's `exp(-(\y)^2)`).
        bump(i, 1);
        let value = pgfmath_apply_fn("neg", &[term(i)?], i.state.exact);
        number_wanted(i);
        i.state.int_result = false;
        return Ok(value);
      },
      Some(b'+') => {
        bump(i, 1);
        return simplefactor(i);
      },
      Some(b'!') => {
        if second(i) == Some(b'=') {
          return fail();
        }
        bump(i, 1);
        let val = simplefactor(i)?;
        number_wanted(i);
        i.state.int_result = true; // `!0` → `1` (live pgf), like `not(0)`
        return Ok(if val == 0.0 { 1.0 } else { 0.0 });
      },
      _ => {},
    }

    if let Some((num, literal)) = try_number(i) {
      sb(i);
      if let Some(unit) = try_unit(i) {
        i.state.units_declared = true;
        return Ok(super::scanned_dimension(num, &unit));
      }
      if first(i) == Some(b'\\') {
        let cp = i.checkpoint();
        if let Some(operand) = try_cs_register(i) {
          return Ok(operand.after(i, num));
        }
        i.reset(&cp);
      }
      // An integer literal keeps its form: decimal digits, or a hex/binary literal (`0x1F` 31); one opening with `0`
      // is octal (`010+1` is 9.0, pgfmathparser.code.tex:355-358, 486-497).
      return Ok(match literal {
        Literal::Based => {
          i.state.int_result = true;
          num
        },
        Literal::Decimal(digits) if digits.bytes().all(|b| b.is_ascii_digit()) => {
          i.state.int_result = true;
          match digits.strip_prefix('0') {
            Some(octal) if !octal.is_empty() => {
              i64::from_str_radix(octal, 8).map_or(num, |v| v as f64)
            },
            _ => num,
          }
        },
        _ => num,
      });
    }

    if first(i) == Some(b'\\')
      && let Some(operand) = try_cs_register(i)
    {
      let value = operand.after(i, 1.0);
      sb(i);
      if first(i) == Some(b'\\') {
        let cp = i.checkpoint();
        if let Some(operand) = try_cs_register(i) {
          return Ok(operand.after(i, value));
        }
        i.reset(&cp);
      }
      return Ok(value);
    }

    if first(i).map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
      let name = read_identifier(i);
      if matches!(name.as_str(), "width" | "height" | "depth")
        && let Some(text) = quoted_argument(i)
      {
        return Ok(super::pgfmath_sizer(&name, text));
      }
      if is_native(i, &name) {
        return if is_builtin_function(&name) {
          function_call(i, &name, true)
        } else {
          Ok(apply_builtin(i, &name, &[], None))
        };
      }
      let arity = pgf_macros::arity(&name);
      if arity.is_some_and(|arguments| arguments > 0) {
        // A user function whose TeX body may declare units — inherit them
        // afterwards (see `absorb_units_flag`). Builtin functions above must
        // NOT absorb: they compute purely in Rust and never touch the global
        // `\ifpgfmathunitsdeclared`, so reading it could only pick up a STALE
        // true from an earlier evaluation and wrongly mark e.g. `sin(30)` as
        // unit'd. (Real `\pgfmathparse` resets the global at parse-start, which
        // is why #249's recdescent — which absorbed for builtins too — never
        // tripped; the golden corpus runs evals back-to-back without that
        // reset and exposes the staleness.)
        let v = function_call(i, &name, false)?;
        absorb_units_flag(i);
        return Ok(v);
      }
      if arity.is_some() {
        // A 0-arg user pseudo-constant whose body may parse a unit'd value
        // (e.g. `pgfplotsbarwidthgeneric`). Inherit its units flag — see
        // `absorb_units_flag`. Builtin constants above are pure and need no
        // absorb.
        open_parse_group(i);
        if let Some((value, int, text)) = i.state.left.take() {
          let _ = super::def_pgfmath_result(super::pgfmath_operand_tokens(value, int, text));
        }
        let v = user_result(i, super::pgfmath_apply_user_reported(&name, &[], &[], &[]));
        absorb_units_flag(i);
        return Ok(v);
      }
      return fail();
    }

    if first(i) == Some(b'.') {
      bump(i, 1);
      return Ok(0.0);
    }
    fail()
  }

  /// `("…")`, the quoted text argument of `width`/`height`/`depth` (pgf's SIZER, Perl
  /// pgfmath.code.tex.ltxml:682, :724), consumed; nothing is consumed when it is absent. pgf takes a `{"…"}` as well, its
  /// operand one group: circuitikz's `height{"Q"}` (pgfcircvoltage.tex:192, circuitikzmanual's `raised voltages`), 0 and
  /// no Error before arrays, "Missing number" with them.
  fn quoted_argument<'a>(i: &mut In<'a>) -> Option<&'a str> {
    let input: &'a str = i.input;
    let rest = input.trim_start();
    let close = match rest.as_bytes().first() {
      Some(b'(') => ')',
      Some(b'{') => '}',
      _ => return None,
    };
    let (text, after) = quoted(rest[1..].trim_start().strip_prefix('"')?)?;
    let after = after.trim_start().strip_prefix(close)?;
    bump(i, input.len() - after.len());
    Some(text)
  }

  /// After evaluating a USER-declared pgfmath function/constant (NOT a
  /// builtin), inherit the global `\ifpgfmathunitsdeclared` flag that its body
  /// may have set (its body runs with the flag reset by `pgfmath_apply_user`,
  /// then a nested `\pgfmathparse` of a unit'd value sets it). Mirrors Perl,
  /// where the flag is a persistent global threaded through nested evaluations.
  /// Monotonic — only ever sets the flag, as `try_cs_register` does for a
  /// dimension operand (a count leaves it). Call ONLY from the user-function / user-constant
  /// dispatch arms: builtins never touch the global, so absorbing after one
  /// would leak a stale true into a dimensionless result. Fixes
  /// `bar shift={\pgfplotbarwidth}` under `symbolic x coords` (2110.14597):
  /// `\pgfplotbarwidth` → `pgfplotsbarwidthgeneric` (a 0-arg pseudo-constant)
  /// whose body parses the bar-width dimension.
  fn absorb_units_flag(i: &mut In) {
    if super::pgfmath_units_declared_global() {
      i.state.units_declared = true;
    }
  }

  /// Whether a `{` follows blanks (which are consumed): the first argument of `array` and `dim`.
  fn brace_follows(i: &mut In) -> bool {
    let spaces = i.input.bytes().take_while(u8::is_ascii_whitespace).count();
    bump(i, spaces);
    first(i) == Some(b'{')
  }

  /// Whether the native parser computes `name`: unless the document changed its macro (the fpu's are its own).
  fn is_native(i: &In, name: &str) -> bool {
    (is_builtin_function(name) || is_builtin_constant(name))
      && (!i.state.exact || pgf_macros::is_unchanged(name))
  }

  /// Whether an operand ends before it began: pgf reads an empty one there (pgfmathparser.code.tex:426-540), and calls
  /// `random*2` as `random()*2` (1805.03929).
  fn operand_is_empty(i: &mut In) -> bool {
    sb(i);
    match first(i) {
      None => true,
      Some(b'!') => second(i) == Some(b'='),
      Some(byte) => b"*/^=<>?:,)]&|".contains(&byte),
    }
  }

  /// An argument of a function: its value, integer form and text. pgf hands a function its operands' `\pgfmathresult`
  /// (`f(sqrt(2))`'s `#1` is 1.41421, `f("a")`'s a), and `ifthenelse` and `scalar` return theirs as it is
  /// (pgfmathfunctions.comparison.code.tex:77-86), text too, so those want no number.
  fn argument(i: &mut In, name: &str, native: bool, at: usize) -> ModalResult<Argument> {
    if !native && operand_is_empty(i) {
      return Ok((0.0, false, Some(String::new())));
    }
    let input = i.input;
    let value = formula_carrying(i, b"]")?;
    let text = match name {
      _ if !native => i.state.text_result.take(),
      "scalar" | "ifthenelse" if at > 0 || name == "scalar" => {
        let text = i.state.text_result.take();
        text.or_else(|| decimal_literal(input, i.input).map(str::to_string))
      },
      "min" | "max" if at == 0 && !comma_follows(i) => i.state.text_result.take(),
      _ => operand_text(i),
    };
    Ok((value, i.state.int_result, text))
  }

  fn comma_follows(i: &mut In) -> bool {
    sb(i);
    first(i) == Some(b',')
  }

  /// FUNCTION '(' formula (',' formula)* ')' | FUNCTION simplefactor; `native` for a function computed here.
  fn function_call(i: &mut In, name: &str, native: bool) -> ModalResult<f64> {
    sb(i);
    // `array({e0,e1,…}, index)` — the one builtin whose FIRST argument is a
    // brace-delimited expression list, not a formula (pgfmathfunctions.code
    // `\pgfmatharray@`). Parse the elements in place with the shared parser,
    // then select by the (0-based) index; out-of-bounds yields 0 like an
    // empty result. Witness colorblind.sty L433-449
    // `round(255*array({\colorspec},0))`.
    // `dim({…})`, the number of its elements (pgfmathfunctions.misc.code.tex:269-290): an array's, or 1 for any other
    // value (tikzpingus.sty's lists; `dim(5)`).
    if native && name == "dim" && first(i) == Some(b'(') {
      bump(i, 1);
      let count = if brace_follows(i) {
        array_literal(i)?.len()
      } else {
        formula(i)?;
        i.state.text_result = None;
        1
      };
      sb(i);
      eat(i, b')');
      i.state.int_result = true;
      return Ok(count as f64);
    }
    if native && name == "array" && first(i) == Some(b'(') {
      bump(i, 1);
      if brace_follows(i) {
        let elements = array_literal(i)?;
        sb(i);
        let index = if eat(i, b',') { formula(i)? } else { 0.0 };
        number_wanted(i);
        sb(i);
        eat(i, b')');
        let element = list_element(lone_lists_opened(elements), index);
        return Ok(array_value(i, element));
      }
      sb(i);
      // Brace-less form: pgfmath's own macro layers can strip the list
      // braces before the expression reaches this evaluator, leaving
      // `array(3,7,5,1)` — the LAST value is the index, the rest the
      // elements.
      let mut elems: Vec<f64> = Vec::new();
      // Each element's integer form: `array` returns the chosen element as it is.
      let mut elem_ints: Vec<bool> = Vec::new();
      while let Ok(v) = formula(i) {
        elems.push(v);
        elem_ints.push(i.state.int_result);
        sb(i);
        if !eat(i, b',') {
          break;
        }
      }
      elem_ints.pop();
      let idx = elems.pop().unwrap_or(0.0);
      sb(i);
      eat(i, b')');
      let idx = idx.round();
      let (val, int) = if idx >= 0.0 {
        (
          elems.get(idx as usize).copied().unwrap_or(0.0),
          elem_ints.get(idx as usize).copied().unwrap_or(false),
        )
      } else {
        (0.0, false)
      };
      i.state.int_result = int;
      return Ok(val);
    }
    if first(i) == Some(b'(') {
      bump(i, 1);
      let (value, int, text) = argument(i, name, native, 0)?;
      let (mut args, mut arg_ints, mut arg_texts) = (vec![value], vec![int], vec![text]);
      let mut comma = false;
      while comma_follows(i) {
        comma = true;
        bump(i, 1);
        let last = args.len() - 1;
        i.state.left = Some((args[last], arg_ints[last], arg_texts[last].clone()));
        let Ok((value, int, text)) = argument(i, name, native, last + 1) else {
          break;
        };
        args.push(value);
        arg_ints.push(int);
        arg_texts.push(text);
      }
      sb(i);
      eat(i, b')');
      if args.len() > 1 && (!native || name == "ifthenelse") {
        // `,` strips each side (`\pgfmath@collect@`, pgfmathparser.code.tex:957-974).
        for text in arg_texts.iter_mut().flatten() {
          *text = collected_string(text);
        }
      }
      // `min(20)`: pgf's macro walks the tokens of an argument that is no list, `min(2,0)`; `min(20,)` is the list `{20}`
      // and its empty end (pgfmathfunctions.misc.code.tex:294-338; 2403.14475).
      let lone = args.len() == 1 && !comma && matches!(name, "min" | "max") && i.state.exact;
      if !native || lone {
        open_parse_group(i);
        let result = super::pgfmath_apply_user_reported(name, &args, &arg_ints, &arg_texts);
        return Ok(user_result(i, result));
      }
      if name == "scalar" {
        return Ok(scalar(i, args[0], arg_ints[0], arg_texts.swap_remove(0)));
      }
      if name == "ifthenelse" && args.len() == 3 {
        let chosen = if args[0] != 0.0 { 1 } else { 2 };
        i.state.int_result = arg_ints[chosen];
        i.state.text_result = arg_texts.swap_remove(chosen);
        return Ok(pgfmath_apply_fn(name, &args, i.state.exact));
      }
      let operand = (args.len() == 1)
        .then(|| arg_texts.swap_remove(0))
        .flatten();
      return Ok(apply_builtin(i, name, &args, operand.as_deref()));
    }
    let empty = !native && operand_is_empty(i);
    if empty {
      i.state.text_result = Some(String::new());
      i.state.int_result = false;
    }
    let arg = if empty { 0.0 } else { simplefactor(i)? };
    let lone = matches!(name, "min" | "max") && i.state.exact;
    if !native || lone {
      let text = i.state.text_result.take();
      open_parse_group(i);
      let int = i.state.int_result;
      let result = super::pgfmath_apply_user_reported(name, &[arg], &[int], &[text]);
      return Ok(user_result(i, result));
    }
    if name == "scalar" {
      let (int, text) = (i.state.int_result, i.state.text_result.take());
      return Ok(scalar(i, arg, int, text));
    }
    let text = operand_text(i);
    Ok(apply_builtin(i, name, &[arg], text.as_deref()))
  }

  /// `scalar`: its argument as it is, and the units read so far forgotten (pgfmathfunctions.misc.code.tex:350-353;
  /// 2508.04092's `scalar(atan2(\y1,\x1))`).
  fn scalar(i: &mut In, value: f64, int: bool, text: Option<String>) -> f64 {
    i.state.units_declared = false;
    user_result(i, (value, int, text))
  }

  /// The value a user function's body left, its integer form and its text set.
  fn user_result(i: &mut In, (value, int, text): (f64, bool, Option<String>)) -> f64 {
    i.state.int_result = int;
    i.state.text_result = text;
    value
  }

  /// A builtin's value, its integer form set; `sqrt`, `pi` and `e` leave the text pgf writes for them, `int` and `frac`
  /// the pieces of their `operand`'s text ([`super::pgfmath_written`]), which the result keeps until an operation wants
  /// its number (`sqrt(2)` is 1.41421, `sqrt(2)+0` 1.41422, `frac(sqrt(3))` 0.73205, as in pdflatex).
  fn apply_builtin(i: &mut In, name: &str, args: &[f64], operand: Option<&str>) -> f64 {
    set_int_result_for_fn(i, name);
    if i.state.exact
      && let Some((value, text)) = super::pgfmath_written(name, args, operand)
    {
      i.state.text_result = Some(text);
      return value.points();
    }
    pgfmath_apply_fn(name, args, i.state.exact)
  }

  /// Real pgfmath returns BARE integers from the comparison/logic function
  /// forms — probed against pdflatex/pgf TL2025 (2026-08-31): `notless(5,3)`
  /// → `1`, `equal(2,2)` → `1`, `and(1,1)` → `1`, `not(1)` → `0`,
  /// `int(5/2)` → `2` — while arithmetic keeps the fixed-point `.0`
  /// (`2*3` → `6.0`). Without this, `\edef`'d results like `1.0` broke every
  /// downstream `\ifnum\pgfmathresult=1` (pgf-spectra.sty L490/L503 spectral
  /// loop: 7k `expected:<relationaltoken>` errors PER DOC, ~18k corpus-wide;
  /// witnesses pgf-spectra/pgf-spectraManual, *PreviewDataLSE, *PreviewDataNIST).
  /// Same flag the infix comparison path sets; surrounding arithmetic still
  /// clears it (`2+(equal(1,1))` → `3.0`). `ifthenelse` returns its chosen argument as
  /// it is, and `function_call` takes that argument's form instead.
  fn set_int_result_for_fn(i: &mut In, name: &str) {
    i.state.int_result = matches!(
      name,
      "equal"
        | "greater"
        | "less"
        | "notequal"
        | "notgreater"
        | "notless"
        | "and"
        | "or"
        | "not"
        | "int"
        // Integer-literal results in pgf (`\def\pgfmathresult{1}`, no
        // `\pgfmath@tonumber`): `sign` (pgfmathfunctions.basic.code.tex:312-
        // 325), `iseven`/`isodd`/`isprime`/`gcd`/`div` (integerarithmetics),
        // `true`/`false`. Probed against pdflatex/pgf TL2025
        // (2026-09-03): `sign(-2.5)`=`-1`, `iseven(4)`=`1`, `gcd(12,18)`=`6`,
        // `div(7,2)`=`3`, `true`=`1` — while `floor`/`ceil`/
        // `round`/`abs`/`max`/`min`/`factorial` keep the `.0`. tikzbricks.sty:
        // 146-151 does `\ifnum\brick@sin<0` on `sign(sin(…))` and the former
        // `-1.0` broke at the `.` ("Expected a relational token", tikzbricks
        // doc 90 errors; Perl identical). Guard:
        // `perfect_kernel_batch54::pgfmath_integer_functions_yield_integers`.
        | "sign"
        | "iseven"
        | "isodd"
        | "isprime"
        | "gcd"
        | "div"
        | "true"
        | "false"
    );
  }

  /// pgf's number (pgfmathparser.code.tex:426-540): digits and points, with the spaces between them skipped as pgf's
  /// argument reading skips them (`-4 .5` is -4.5, 1612.03043); then an exponent `e`/`E` and its integer, or after a
  /// lone `0` a base prefix `x`/`X`, `b`/`B` and its digits, unless the letter opens a unit (`0bp`, 1106.3771,
  /// 1104.5553, 1503.00895). Returns the value and the literal as pgf collected it.
  fn try_number(i: &mut In) -> Option<(f64, Literal)> {
    sb(i);
    let b = i.input.as_bytes();
    let skip = |mut at: usize| {
      while b.get(at) == Some(&b' ') {
        at += 1;
      }
      at
    };
    let mut pos = 0;
    let mut number = String::new();
    loop {
      let at = skip(pos);
      match b.get(at) {
        Some(c) if c.is_ascii_digit() || *c == b'.' => {
          number.push(*c as char);
          pos = at + 1;
        },
        _ => break,
      }
    }
    if !number.bytes().any(|c| c.is_ascii_digit()) {
      return None;
    }
    let at = skip(pos);
    let next = b.get(at).copied();
    let radix = match next {
      Some(b'x' | b'X') => 16,
      Some(b'b' | b'B') => 2,
      _ => 0,
    };
    if number == "0" && radix != 0 && !opens_unit(&i.input[at..]) {
      let mut digits = String::new();
      let mut end = at + 1;
      loop {
        let at = skip(end);
        match b.get(at) {
          Some(c) if (*c as char).is_digit(radix) => {
            digits.push(*c as char);
            end = at + 1;
          },
          _ => break,
        }
      }
      let value = i64::from_str_radix(&digits, radix).ok()? as f64;
      bump(i, end);
      return Some((value, Literal::Based));
    }
    if matches!(next, Some(b'e' | b'E')) {
      // `\pgfmath@count` reads the exponent as TeX reads an integer: spaces, a sign, digits.
      let mut end = skip(at + 1);
      let negative = b.get(end) == Some(&b'-');
      if matches!(b.get(end), Some(b'+' | b'-')) {
        end = skip(end + 1);
      }
      let digits = b[end.min(b.len())..]
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .count();
      if digits > 0 {
        let exponent = &i.input[end..end + digits];
        if i.state.exact {
          let power = exponent.parse::<i64>().unwrap_or(i64::MAX);
          if let Some(value) =
            pgf_macros::scientific(&number, if negative { -power } else { power })
          {
            bump(i, end + digits);
            return Some((value.points(), Literal::Scientific));
          }
        }
        let sign = if negative { "-" } else { "" };
        let value = format!("{number}e{sign}{exponent}")
          .parse::<f64>()
          .unwrap_or(0.0);
        bump(i, end + digits);
        return Some((value, Literal::Scientific));
      }
    }
    let value = number.parse::<f64>().unwrap_or(0.0);
    bump(i, pos);
    Some((value, Literal::Decimal(number)))
  }

  /// Whether `text` opens with one of pgf's two-letter units, the letters read as pgf reads them, spaces between them
  /// skipped, and no letter after them.
  fn unit_at(text: &str) -> Option<(&'static str, usize)> {
    let b = text.as_bytes();
    PGF_UNITS.iter().find_map(|unit| {
      let u = unit.as_bytes();
      if b.first() != Some(&u[0]) {
        return None;
      }
      let second = 1 + b[1..].iter().take_while(|c| **c == b' ').count();
      let end = second + 1;
      (b.get(second) == Some(&u[1]) && !b.get(end).is_some_and(|c| c.is_ascii_alphabetic()))
        .then_some((*unit, end))
    })
  }

  fn opens_unit(text: &str) -> bool { unit_at(text).is_some() }

  fn try_unit(i: &mut In) -> Option<String> {
    sb(i);
    let (unit, end) = unit_at(i.input)?;
    bump(i, end);
    Some(unit.to_string())
  }

  /// A register or an e-TeX expression. A dimension scales a number before it (`2\mydim`); a count or an expression
  /// takes its place, as pgf reads them (pgfmathparser.code.tex:430-476): `2\mycount` is the count, `0.5\dimexpr 4pt`
  /// is 4.0. Perl's `/\\[a-zA-Z@]*/` (pgfmath.code.tex.ltxml:704) splits `\l_x_dim` (pgf-interference) and
  /// `\pal@data1H` (pagelayout's manuals); pdflatex reads the register token, as [`cs_at`] does. Guards
  /// `perfect_kernel_batch56::pgfmath_reads_expl3_register_names`, row `pgfmath_csname_register_operands`.
  fn try_cs_register(i: &mut In) -> Option<CsOperand> {
    sb(i);
    let (cs, len) = cs_at(i.input)?;
    if matches!(&*cs, "\\wd" | "\\ht" | "\\dp") {
      let cp = i.checkpoint();
      bump(i, len);
      if let Some(number) = box_number(i) {
        i.state.units_declared = true;
        return Some(CsOperand::Scales(super::pgfmath_box_dimension(&cs, number)));
      }
      i.reset(&cp);
    }
    if matches!(&*cs, "\\dimexpr" | "\\glueexpr" | "\\numexpr" | "\\muexpr") {
      let (value, read) = super::pgfmath_read_expr(&cs, i.input)?;
      bump(i, read);
      if matches!(&*cs, "\\numexpr") {
        return Some(CsOperand::Count(value));
      }
      i.state.units_declared |= matches!(&*cs, "\\dimexpr" | "\\glueexpr");
      return Some(CsOperand::Replaces(value));
    }
    let (value, count) = pgfmath_register_lookup(&cs);
    bump(i, len);
    if count {
      return Some(CsOperand::Count(value));
    }
    i.state.units_declared = true;
    Some(CsOperand::Scales(value))
  }

  /// The control word `input` opens with and its bytes: `\` and a `[a-zA-Z@]` run, or a name that is no such run in
  /// the `\csname…\endcsname` that `pgfmath_input_text` spelled it in; `None` for neither.
  fn cs_at(input: &str) -> Option<(Cow<'_, str>, usize)> {
    if let Some(rest) = input.strip_prefix("\\csname ")
      && let Some(end) = rest.find("\\endcsname")
    {
      let len = "\\csname ".len() + end + "\\endcsname".len();
      return Some((Cow::Owned(format!("\\{}", &rest[..end])), len));
    }
    let b = input.as_bytes().strip_prefix(b"\\")?;
    let n = b
      .iter()
      .take_while(|c| c.is_ascii_alphabetic() || **c == b'@')
      .count();
    (n > 0).then(|| (Cow::Borrowed(&input[..1 + n]), 1 + n))
  }

  /// The box after `\wd`/`\ht`/`\dp`: a register holding its number (`\wd\mybox`, an expl3 `\wd\l_my_box`; Perl's
  /// `/\\wd/ CS`, pgfmath.code.tex.ltxml:696-701; tikzscale.sty:522-524), or decimal digits (`\wd0`, which TeX and pgf
  /// read; Perl's grammar reads none and returns 0).
  fn box_number(i: &mut In) -> Option<i64> {
    let spaces = i.input.bytes().take_while(|c| *c == b' ').count();
    let rest = &i.input[spaces..];
    if let Some((cs, len)) = cs_at(rest) {
      let number = pgfmath_register_lookup(&cs).0 as i64;
      bump(i, spaces + len);
      return Some(number);
    }
    if rest.starts_with('\\') {
      return None;
    }
    let digits = rest.bytes().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
      return None;
    }
    let number = rest[..digits].parse().ok()?;
    bump(i, spaces + digits);
    Some(number)
  }

  fn read_identifier(i: &mut In) -> String {
    let n = i
      .input
      .bytes()
      .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
      .count();
    let name = i.input[..n].to_string();
    bump(i, n);
    name
  }
}

/// Apply a comparison operator
/// A comparison, `\ifdim#1pt<#2pt` in pgf (comparison.code.tex): on scaled points unless the fpu parses.
fn pgfmath_cmp_op(op: &str, left: f64, right: f64, exact: bool) -> f64 {
  let (left, right) = if exact {
    (Sp::of(left).points(), Sp::of(right).points())
  } else {
    (left, right)
  };
  let result = match op {
    "==" => left == right,
    "!=" => left != right,
    ">" => left > right,
    "<" => left < right,
    ">=" => left >= right,
    "<=" => left <= right,
    "&&" => left != 0.0 && right != 0.0,
    "||" => left != 0.0 || right != 0.0,
    _ => false,
  };
  if result { 1.0 } else { 0.0 }
}

// ==================== Main pgfmathparse ====================

/// pgf's `width("…")`/`height("…")`/`depth("…")`: the text typeset in a box, its dimension in
/// points (pgfmathfunctions.misc.code.tex `\pgfmathwidth@`; Perl `pgfmath_sizer`,
/// pgfmath.code.tex.ltxml:523-537 digests the text). Measured in a fresh restricted
/// horizontal box, as calc's `\widthof`. wheelchart's `value=width("\WCvarC")` (wheelchart.tex)
/// sized every slice 0.
fn pgfmath_sizer(dimension: &str, text: &str) -> f64 {
  let measure = || -> Result<f64> {
    begin_mode("restricted_horizontal")?;
    // Typeset after `\pgfmath@selectfont` (pgfmathparser.code.tex:132): in a picture the document's font, not the
    // `\nullfont` that measures every character 0.
    if let Some(font) = pgfmath_font() {
      assign_font(Rc::new(font), Some(Scope::Local));
    }
    let boxed = digest(mouth::tokenize_internal(TeXString::assembled(
      text.to_string(),
    )));
    end_mode("restricted_horizontal")?;
    let boxed = boxed?;
    let value = match dimension {
      "height" => boxed.get_height(),
      "depth" => boxed.get_depth(),
      _ => boxed.get_width(None)?,
    };
    Ok(value.map_or(0.0, |v| v.value_of() as f64 / 65536.0))
  };
  with_own_adjust_queue(measure).unwrap_or(0.0)
}

/// An Error of the native parser (`pgfmath_grammar`).
fn report_pgfmath_error(category: &str, object: &str, message: &str) {
  let _ = (|| -> Result<()> {
    Error!(category, object, message);
    Ok(())
  })();
}

/// Format the result of pgfmathparse for output
/// Perl: L383-393 of pgfmath.code.tex.ltxml
fn format_parse_result(result: f64, input: &str) -> String {
  // A non-finite result — NaN from `sqrt(-1)`/`ln(-1)`/`asin(5)`, or ±inf from
  // an overflow — must NOT serialize as the literal "NaN"/"inf": that string
  // poisons every downstream `\pgfmathresult` dimension read. Mirror the
  // sibling `pgfmath_result_str` guard (L21) and degrade to 0; the public path
  // keeps the `.0`. NB `clamp` below does NOT rescue NaN (`NaN.clamp(..) ==
  // NaN`), so this must come first. Review M4.
  if result.is_nan() || result.is_infinite() {
    return "0.0".to_string();
  }
  // pgf's `\pgfmath@x=…pt` stops on "Dimension too large" (tex.web §460) and prints `\maxdimen` as 16383.99998;
  // Perl errs on the five-decimal result (.ltxml:391-393), `16383.99999pt` too (KNOWN_PERL_ERRORS #1232).
  let exact = !fpu_active();
  let result = if !exact {
    result
  } else {
    if exceeds_max_dimen(result) {
      report_pgfmath_error(
        "pgfmath",
        "overflow",
        &format!("Dimension too large: {result}. Input was: {input}"),
      );
    }
    result.clamp(-MAX_PGF_NUMBER, MAX_PGF_NUMBER)
  };

  // (Perl keeps an integer for an input that opens with `int(`, `int(5)*1` too, 5.0 in pgf; the parse says so here)
  if result == (result as i64) as f64 {
    return format!("{}.0", result as i64);
  }

  // pgf prints its register (`\pgfmath@returnone`, tex.web §103); Perl's sprintf("%.5f") in the fpu.
  if exact {
    return Sp::of(result).printed();
  }
  let mut s = format!("{:.5}", result);
  if s.contains('.') {
    while s.ends_with('0') && !s.ends_with(".0") {
      s.pop();
    }
  }
  s
}

/// The seven calc-package names pgf `\let`s to its own for a parse (pgfmathparser.code.tex:124-130).
const CALC_COMPAT: [(&str, &str); 7] = [
  ("\\real", "\\pgfmath@calc@real"),
  ("\\minof", "\\pgfmath@calc@minof"),
  ("\\maxof", "\\pgfmath@calc@maxof"),
  ("\\ratio", "\\pgfmath@calc@ratio"),
  ("\\widthof", "\\pgfmath@calc@widthof"),
  ("\\heightof", "\\pgfmath@calc@heightof"),
  ("\\depthof", "\\pgfmath@calc@depthof"),
];

/// pgf `\let`s the calc names in `\pgfmathparse@@` (pgfmathparser.code.tex:124-130), after its edef expanded the
/// argument (:54): a user's `\newcommand\ratio{0.5}` reads as 0.5, and only a calc name the edef left reads as pgf's.
/// Perl lets them first (KNOWN_PERL_ERRORS #1225). Per parse, never for the document: `\real` as ℝ (1608.06741).
/// TL 2025's pgf errs on such a name and computes 0; pgf before 3.0.1 (CHANGELOG.md:1389) read calc's value: one
/// Warning per parse, calc's value kept (OXIDIZED_DESIGN #1007, DG 2026-12-20; 1411.2639's `y=\heightof{\strut}`).
fn calc_compat_expand(expanded: Tokens) -> Result<Tokens> {
  let names: [Token; 7] = CALC_COMPAT.map(|(cs, ..)| T_CS!(cs));
  let Some(i) = expanded
    .unlist_ref()
    .iter()
    .find_map(|t| names.iter().position(|n| n == t))
  else {
    return Ok(expanded);
  };
  let (name, _) = CALC_COMPAT[i];
  Warn!(
    "unexpected",
    name,
    s!(
      "pgf's parser (TL 2025) rejects calc's `{name}'; calc's value is used, as pgf before 3.0.1 computed it"
    )
  );
  let saved: Vec<(Token, Stored)> = names
    .iter()
    .map(|t| (*t, lookup_meaning(t).unwrap_or(Stored::None)))
    .collect();
  for (name, (_, helper)) in names.iter().zip(CALC_COMPAT) {
    let_i(name, &T_CS!(helper), None);
  }
  let reexpanded = pgfmath_edef(expanded);
  for (t, m) in saved {
    assign_meaning(&t, m, None);
  }
  reexpanded
}

/// The argument as pgf's parser gets it: `\pgfmath@catcodes` lets an active `"` be `\pgfmath@char@quote`, then
/// `\pgfmath@protected@edef` (pgfmathparser.code.tex:33-41, :55), so a `\protected` or robust command stands. Perl
/// expands it all (KNOWN_PERL_ERRORS #1515; 2605.25983, 2607.00661). Without a macro to expand, the plain read.
pub(crate) fn expand_pgfmath_argument(tokens: Tokens) -> Result<Tokens> {
  if !tokens
    .unlist_ref()
    .iter()
    .any(|t| matches!(t.get_catcode(), Catcode::CS | Catcode::ACTIVE))
  {
    return do_expand(tokens);
  }
  begingroup();
  let_i(
    &T_ACTIVE!('"'),
    &T_CS!("\\pgfmath@char@quote"),
    Some(Scope::Local),
  );
  let expanded = pgfmath_edef(tokens);
  endgroup()?;
  expanded
}

/// `\pgfmath@protected@edef`: LaTeX's `\protected@edef` where it is defined, else `\edef` (pgfmathparser.code.tex:11-14).
fn pgfmath_edef(tokens: Tokens) -> Result<Tokens> {
  with_unexpandable_protect(|| do_expand_partially(tokens))
}

/// Whether `\pgfmathparse` is the native parser still: the fpu lets it to its own (pgflibraryfpu.code.tex:400), and a
/// document may. The commands built on it take their native path only then, else pgf's body.
pub(crate) fn parses_natively() -> bool {
  x_equals(&T_CS!("\\pgfmathparse"), &T_CS!("\\lx@pgfmath@parse"))
}

/// Perl's `sub pgfmathparse` (pgfmath.code.tex.ltxml:316-394), which `\pgfmathparse`, `\lx@pgfmath@parseX` and
/// `\pgfmathsetmacro` share: expand, read the text, evaluate; returns the result and whether units were declared.
pub(crate) fn pgfmathparse(tokens: Tokens) -> Result<(String, bool)> {
  pgfmathparse_expanded(expand_pgfmath_argument(tokens)?)
}

/// `pgfmathparse` on an argument its caller expanded (`\pgfmathsetlength` looks for pgf's `+` first). Sets both
/// units flags globally, as pgf's parse does (pgfmathparser.code.tex:51-52, 443-503); no `mu` is read yet.
pub(crate) fn pgfmathparse_expanded(expanded: Tokens) -> Result<(String, bool)> {
  let reads = length_reads();
  let (result, units) =
    pgfmathparse_eval_with_units(&pgfmath_input_text(calc_compat_expand(expanded)?));
  if length_reads() != reads
    && let Ok(points) = result.parse::<f64>()
  {
    note_length_written((points * UNITY_F64).round() as i64, reads);
  }
  // (a document's own pgf 1.x, whose `\pgfsetdash` alone comes here, has neither: 0704.2264, cond-mat0610559,
  // math0511304, math0702316)
  for (flag, value) in [
    ("\\ifpgfmathunitsdeclared", units),
    ("\\ifpgfmathmathunitsdeclared", false),
  ] {
    if is_defined(flag) {
      set_condition(&T_CS!(flag), value, Some(Scope::Global));
    }
  }
  Ok((result, units))
}

/// The parser's text of an expanded argument: its string, keeping the space TeX's mouth skipped after a control word
/// where a letter follows (`\mydim r` is `\mydim` then `r`, not `\mydimr` as Perl's pgfmath.code.tex.ltxml:328 reads;
/// KNOWN_PERL_ERRORS #1226). A name its text would not read back as one token (`\pal@data1H`, `\l_x_dim`) is spelled
/// `\csname…\endcsname`, so every reader of the text gets the token TeX holds (`pgfmath_grammar::cs_at`).
fn pgfmath_input_text(tokens: Tokens) -> String {
  let mut spaced = Vec::with_capacity(tokens.unlist_ref().len());
  let mut after_control_word = false;
  for t in tokens.unlist() {
    let code = t.get_catcode();
    if after_control_word && code == Catcode::LETTER {
      spaced.push(T_SPACE!());
    }
    if code == Catcode::CS
      && let Some(name) = t.with_str(|cs| {
        let name = cs.strip_prefix('\\').unwrap_or(cs);
        (name.chars().nth(1).is_some()
          && !name.bytes().all(|c| c.is_ascii_alphabetic() || c == b'@'))
        .then(|| name.to_string())
      })
    {
      spaced.extend([
        T_CS!("\\csname"),
        T_SPACE!(),
        T_OTHER!(&name),
        T_CS!("\\endcsname"),
      ]);
      after_control_word = true;
      continue;
    }
    // A control word as tex.web's print_cs (§262) reads one: a name of two or more characters, or a single letter.
    after_control_word = code == Catcode::CS
      && t.with_str(|name| {
        let mut chars = name.strip_prefix('\\').unwrap_or(name).chars();
        match (chars.next(), chars.next()) {
          (Some(c), None) => lookup_catcode(c) == Some(Catcode::LETTER),
          (first, _) => first.is_some(),
        }
      });
    spaced.push(t);
  }
  Tokens::new(spaced).to_string()
}

/// Main pgfmathparse evaluation function
/// Perl: sub pgfmathparse (L316-394)
/// Returns (result_string, units_declared)
pub(crate) fn pgfmathparse_eval_with_units(raw_input: &str) -> (String, bool) {
  // Normalize whitespace
  let input: String = raw_input.split_whitespace().collect::<Vec<_>>().join(" ");
  let mut input = input.trim();
  // `\pgfmath@bgroup@strip` takes a whole formula's braces (pgfmathparser.code.tex:139); the group under the last pair
  // the grammar reads, an array or a grouping (`{{"a","b"}}` is `{a}{b}`)
  while let Some(inner) = input
    .strip_prefix('{')
    .and_then(|rest| rest.strip_suffix('}'))
    && pgfmath_grammar::matching_brace(input) == Some(input.len() - 1)
    && inner.trim_start().starts_with('{')
    && pgfmath_grammar::matching_brace(inner.trim()) == Some(inner.trim().len() - 1)
  {
    input = inner.trim();
  }

  // 1. Simple number check (Perl L332-345)
  if let Some(result) = try_simple_number(input) {
    return (result, false);
  }

  // 2. Unit expression check (Perl L352-354): /^([+-]?[\d\.]+)(UNIT)$/ Handled by the parser below,
  //    since it's a subset of the grammar.

  // 3. Parse with the winnow grammar (replaces both Perl eval and RecDescent; partial parses still
  //    return what was read, as before).
  let (parsed, state) = pgfmath_grammar::evaluate(input);
  if parsed.is_ok()
    && let Some(text) = state.text_result
  {
    if state.unread && input.contains('"') {
      report_unparsed(input);
    }
    return (text, state.units_declared);
  }
  if let Ok(result) = parsed {
    // arXiv-fork c52d3cf6: a top-level comparison returns an integer string.
    if state.int_result && result == (result as i64) as f64 {
      return (format!("{}", result as i64), state.units_declared);
    }
    return (format_parse_result(result, input), state.units_declared);
  }

  // 4. Fallback; a formula with a string that does not parse errs, as pgf's parser does
  if input.contains('"') {
    report_unparsed(input);
  }
  ("0.0".to_string(), false)
}

/// Perl's Error for a formula its parser leaves unread (pgfmath.code.tex.ltxml:379-382).
fn report_unparsed(input: &str) {
  report_pgfmath_error(
    "pgfparse",
    "pgfparse",
    &format!("Parse of '{input}' failed"),
  );
}

/// The result string alone, for the golden rows.
#[cfg(test)]
fn pgfmathparse_eval(raw_input: &str) -> String { pgfmathparse_eval_with_units(raw_input).0 }

/// Split a string on commas at the top level (depth 0), skipping
/// nested parens/brackets and quoted substrings.
fn split_top_commas(s: &str) -> Option<Vec<&str>> {
  let bytes = s.as_bytes();
  let mut parts = Vec::new();
  let mut start = 0usize;
  let mut depth: i32 = 0;
  let (mut in_quote, mut escape) = (false, false);
  for (i, &b) in bytes.iter().enumerate() {
    let escaped = pgfmath_grammar::escaped(&mut escape, b);
    match b {
      b'"' if !escaped => in_quote = !in_quote,
      b'(' | b'[' | b'{' if !in_quote => depth += 1,
      b')' | b']' | b'}' if !in_quote => depth -= 1,
      b',' if !in_quote && depth == 0 => {
        parts.push(&s[start..i]);
        start = i + 1;
      },
      _ => {},
    }
  }
  parts.push(&s[start..]);
  Some(parts)
}

// ==================== Macro Definitions ====================

#[rustfmt::skip]
LoadDefinitions!({
  // Load pgf's raw TeX math code first (reloadable to bypass the loaded guard,
  // since our binding was already marked as loaded by the dispatch system)
  InputDefinitions!("pgfmath.code", extension => Some(Cow::Borrowed("tex")), noltxml => true, reloadable => true);

  // Then override math operations with native Rust implementations.
  // Perl: "using pgflibraryluamath.code.tex as a guide for what needs doing"

  // Conditionals needed by pgfmath
  RawTeX!(r"\lx@ifundefined{pgfmathunitsdeclaredtrue}{\newif\ifpgfmathunitsdeclared}{}");
  RawTeX!(r"\lx@ifundefined{pgfmathmathunitsdeclaredtrue}{\newif\ifpgfmathmathunitsdeclared}{}");

  // pgf's functions, computed as pgf computes them ([`pgfmath_apply_sp`]).
  DefPrimitive!("\\pgfmathpi@", sub[_args] { set_pgfmath_fn_result(PgfFn::Pi, &[])?; });
  DefPrimitive!("\\pgfmathe@", sub[_args] { set_pgfmath_fn_result(PgfFn::E, &[])?; });
  DefPrimitive!("\\pgfmathadd@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Add, &[a, b])?; });
  DefPrimitive!("\\pgfmathsubtract@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Subtract, &[a, b])?; });
  DefPrimitive!("\\pgfmathneg@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Neg, &[a])?; });
  DefPrimitive!("\\pgfmathmultiply@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Multiply, &[a, b])?; });
  DefPrimitive!("\\pgfmathdivide@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Divide, &[a, b])?; });
  DefPrimitive!("\\pgfmathpow@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Pow, &[a, b])?; });
  DefPrimitive!("\\pgfmathabs@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Abs, &[a])?; });
  DefPrimitive!("\\pgfmathround@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Round, &[a])?; });
  DefPrimitive!("\\pgfmathfloor@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Floor, &[a])?; });
  DefPrimitive!("\\pgfmathceil@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Ceil, &[a])?; });
  // Trigonometric, in degrees.
  DefPrimitive!("\\pgfmathsin@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Sin, &[a])?; });
  DefPrimitive!("\\pgfmathcos@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Cos, &[a])?; });
  DefPrimitive!("\\pgfmathtan@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Tan, &[a])?; });
  DefPrimitive!("\\pgfmathatan@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Atan, &[a])?; });
  DefPrimitive!("\\pgfmathatantwo@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Atan2, &[a, b])?; });
  Let!("\\pgfmathatan2@", "\\pgfmathatantwo@");
  DefPrimitive!("\\pgfmathasin@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Asin, &[a])?; });
  DefPrimitive!("\\pgfmathacos@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Acos, &[a])?; });
  DefPrimitive!("\\pgfmathcot@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Cot, &[a])?; });
  DefPrimitive!("\\pgfmathsec@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Sec, &[a])?; });
  DefPrimitive!("\\pgfmathcosec@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Cosec, &[a])?; });
  // Exponential and logarithmic
  DefPrimitive!("\\pgfmathexp@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Exp, &[a])?; });
  DefPrimitive!("\\pgfmathln@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Ln, &[a])?; });
  DefPrimitive!("\\pgfmathlogten@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Log10, &[a])?; });
  DefPrimitive!("\\pgfmathsqrt@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Sqrt, &[a])?; });

  // Random numbers are pgf's own (pgfmathfunctions.random.code.tex); only its default seed, `\time*\year`, is fixed, so
  // that a conversion is reproducible (2606.21656's seeded points equal the PDF's).
  RawTeX!(r"\gdef\pgfmath@rnd@z{2026}");

  // `reciprocal(0)` is 1, pgf's `\divide` by 0 leaving its 1pt ([`pgfmath_divide`] warns).
  DefPrimitive!("\\pgfmathreciprocal@ {}", sub[(a)] {
    let a = pgfmath_operand(&a)?;
    if a == Sp::ZERO {
      set_pgfmath_result(pgfmath_divide(1.0, 0.0))?;
    } else {
      set_pgfmath_fn_sp_result(PgfFn::Reciprocal, &[a])?;
    }
  });
  DefPrimitive!("\\pgfmathmod@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::Mod, &[a, b])?; });
  DefPrimitive!("\\pgfmathMod@ {} {}", sub[(a, b)] { set_pgfmath_fn_result(PgfFn::ModPositive, &[a, b])?; });
  DefPrimitive!("\\pgfmathrad@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Rad, &[a])?; });
  DefPrimitive!("\\pgfmathdeg@ {}", sub[(a)] { set_pgfmath_fn_result(PgfFn::Deg, &[a])?; });

  // Integer operations
  // `\pgfmathint@` is the one `@`-function that does NOT go through
  // `\pgfmath@returnone`/`\pgfmath@tonumber`: pgfmathfunctions.round.code.tex:83-96
  // sets `\pgfmathresult` to the bare integer (`6`, not `6.0`; verified with
  // pdflatex — Gemini round-10 N1 review).
  DefPrimitive!("\\pgfmathint@ {}", sub[(a)] {
    def_pgfmath_result(Explode!((parse_pgf_number(&a) as i64).to_string()))?;
  });

  // Calc package compatibility
  DefMacro!("\\pgfmath@calc@real{}", "#1");
  DefMacro!("\\pgfmath@calc@minof{}{}", "min(#1,#2)");
  DefMacro!("\\pgfmath@calc@maxof{}{}", "max(#1,#2)");
  DefMacro!("\\pgfmath@calc@ratio{}{}", "#1/#2");
  DefMacro!("\\pgfmath@calc@widthof{}", "width(\"#1\")");
  DefMacro!("\\pgfmath@calc@heightof{}", "height(\"#1\")");
  DefMacro!("\\pgfmath@calc@depthof{}", "depth(\"#1\")");

  // Perl `Let`s the calc names to these per parse (pgfmath.code.tex.ltxml:320-327); `calc_compat_expand` lets them
  // only for a parse whose expansion left one, as pgf, and warns that TL 2025's pgf rejects it.

  // ==================== pgfmathparse override ====================
  // Perl L401-403: DefMacro('\lx@pgfmath@parse{}', sub { ... }), a primitive here (`def_pgfmath_result`); pgf's
  // parse ends with `\endgroup\ignorespaces` (pgfmathparser.code.tex:146-149).
  // pgf's own parser is kept for what ours does not read (`needs_pgfs_parser`).
  if !parses_natively() {
    Let!("\\lx@pgfmath@texparse", "\\pgfmathparse");
  }
  DefPrimitive!("\\lx@pgfmath@parse {}", sub[(tokens)] {
    let expanded = expand_pgfmath_argument(tokens)?;
    if needs_pgfs_parser(&expanded) {
      unread(Tokens!(T_CS!("\\lx@pgfmath@texparse"), T_BEGIN!(), expanded, T_END!()));
    } else {
      let (result, _units) = pgfmathparse_expanded(expanded)?;
      set_pgfmath_result_str(&result)?;
      pgfmath_ignorespaces()?;
    }
  });

  // Perl L442: Let('\pgfmathparse', '\lx@pgfmath@parse');
  Let!("\\pgfmathparse", "\\lx@pgfmath@parse");

  // Perl L396-399: \lx@pgfmath@parseX (alternative that uses \lx@pgfmathresult)
  DefPrimitive!("\\lx@pgfmath@parseX {}", sub[(tokens)] {
    let (result, _units) = pgfmathparse(tokens)?;
    do_def(false, T_CS!("\\lx@pgfmathresult"), Tokens::new(Vec::new()), Tokens::new(Explode!(result)))?;
  });

  // Perl L425: save original \pgfmathparse
  Let!("\\@orig@pgfmathparse", "\\pgfmathparse");

  // ==================== \pgfmathsetlength ====================
  // Perl L405-423: DefPrimitive('\pgfmathsetlength DefToken {}', sub { ... })
  //
  // The raw TeX \pgfmathsetlength uses \pgfmath@onquick with \pgfmath@ as a
  // delimiter token. Our engine can choke on this delimiter pattern, causing
  // "undefined:\pgfmath@" errors that cascade into group mismatches. The Perl
  // binding overrides this with a native implementation that:
  //   1. Strips leading spaces from #2
  //   2. If #2 starts with '+', treats it as plain glue (readGlue)
  //   3. Otherwise, evaluates via pgfmathparse and converts to Dimension
  //   4. Assigns the result to register #1
  // Without a `+`, and with a `\pgfmathparse` that is not ours, pgf's own body runs ([`parses_natively`]).
  RawTeX!(r"\def\lx@pgfmath@setlength#1#2{\pgfmathparse{#2}\lx@pgfmath@assignlength{#1}}");
  RawTeX!(r"\def\lx@pgfmath@assignlength#1{\ifpgfmathmathunitsdeclared#1\pgfmathresult mu\relax\else#1\pgfmathresult pt\relax\fi\ignorespaces}");
  // pgf's quick path whole (pgfmathcalc.code.tex:34-38), for a #1 that is more than a register's name.
  RawTeX!(r"\def\lx@pgfmath@setlength@quick#1#2{\begingroup\pgfmath@selectfont#1#2\unskip\expandafter\endgroup\expandafter#1\the#1\relax\ignorespaces}");
  DefPrimitive!("\\pgfmathsetlength {}{}", sub[(name, tokens)] {
    // #1 is an undelimited argument that pgf writes before the value (`#1\pgfmathresult pt\relax`): only one token
    // naming a register without parameters is assigned natively; any other (`\dimen100`, `\global\len`) TeX reads.
    let mut named = name.unlist_ref().iter().filter(|t| t.get_catcode() != Catcode::SPACE);
    let register = match (named.next(), named.next()) {
      (Some(token), None)
        if !lookup_register_definition(token).is_some_and(|defn| defn.parameters.as_ref().is_some_and(|p| p.get_num_args() > 0)) =>
      {
        Some(*token)
      },
      _ => None,
    };
    // EXPAND before testing the leading-'+' fast-path. pgf fast-paths a
    // '+'-prefixed (relative/glue) value through native glue reading, which CAN
    // read box dimension registers like `\wd<box>` that the pgfmath expression
    // parser cannot (pgfmath returns 0 for `\wd`/`\ht`/`\dp`). The value is very
    // often delivered via a MACRO — e.g. the pgf decoration automaton calls
    // `\pgfmathsetlength\pgf@decorate@distancetomove{\pgf@decorate@width}` where
    // `\pgf@decorate@width` expands to `+.5\wd\pgf@lib@dec@text@box`. Testing the
    // *raw* first token sees the macro (not '+'), so we fell to pgfmathparse,
    // `\wd<box>` → 0, the decoration never advanced along the path, and
    // `text along path` (decorations.text) looped forever placing boxes → RSS
    // runaway. Expanding first lets the '+' surface (pdflatex ground truth:
    // `\pgfmathsetlength\d{+.5\wd0}` = 3.75pt). Witnesses: arXiv 1709.07916 /
    // 1912.13052 / 2004.14791 / 1312.6499 (STABILITY_WITNESSES Cluster E).
    let written = (!parses_natively()).then(|| tokens.clone());
    let toks: Vec<Token> =
      expand_pgfmath_argument(tokens)?
        .unlist_ref()
        .iter()
        .skip_while(|t| t.get_catcode() == Catcode::SPACE)
        .cloned()
        .collect();

    let Some(register) = register else {
      let body = if toks.first().is_some_and(|t| t.text == pin!("+")) {
        T_CS!("\\lx@pgfmath@setlength@quick")
      } else {
        T_CS!("\\lx@pgfmath@setlength")
      };
      let value = written.unwrap_or_else(|| Tokens::new(toks));
      unread(Tokens!(body, T_BEGIN!(), name, T_END!(), T_BEGIN!(), value, T_END!()));
      return Ok(Vec::new());
    };
    if toks.first().is_some_and(|t| t.text == pin!("+")) {
      // Starts with '+' → read as TeX reads the assignment, from the argument alone: pgf
      // assigns `#1#2\unskip` (pgfmathcalc.code.tex:30-38), so the scan ends with the
      // argument. Read from the live input, the optional space and `plus` keyword scan after
      // the unit expanded the next token — `\ifdim\pgfdecoratedremainingdistance<\pgf@x`
      // (pgfmoduledecorations.code.tex:1020-1035) then compared the stale `\pgf@x`, and text
      // along a left-to-right path stopped short (wheelchart `arc data`). A dimen register
      // takes a dimension (no `plus`/`minus`), a skip register glue. Perl reads the live input
      // too (pgfmath.code.tex.ltxml:412-416).
      // Tokens after the value stay in the input, typeset after the assignment as in TeX
      // (`\pgfmathsetlength\d{+3pt XY}` prints "XY", a dimen's `plus 2pt` is text) — here after the group,
      // where pgf sets them inside it (KNOWN_PERL_ERRORS #437 residual).
      // That quick path reads in a group under `\pgfmath@selectfont`: `em` is the document font's, not a picture's
      // `\nullfont` (KNOWN_PERL_ERRORS #437); the register is assigned after it, and the group closes on an error.
      let register_type = lookup_register_definition(&register).and_then(|defn| defn.register_type());
      begingroup();
      if let Some(font) = pgfmath_font() {
        assign_font(Rc::new(font), Some(Scope::Local));
      }
      let read = Mouth::new("", None).and_then(|mouth| reading_from_mouth(mouth, move || {
        unread(Tokens::new(toks));
        let value: RegisterValue = match register_type {
          Some(RegisterType::Glue) => read_glue()?.into(),
          Some(RegisterType::MuGlue) => read_mu_glue()?.into(),
          Some(RegisterType::MuDimension) => read_mu_dimension()?.into(),
          _ => read_dimension()?.into(),
        };
        let mut rest = Vec::new();
        while let Some(token) = read_token()? {
          rest.push(token);
        }
        // pgf's `\unskip` after `#2` removes a trailing space (pgf's decoration states pass
        // `+.5\pgfdecorationsegmentlength ` with one).
        while rest.last().is_some_and(|t| t.get_catcode() == Catcode::SPACE) {
          rest.pop();
        }
        Ok((value, rest))
      }));
      endgroup()?;
      let (value, rest): (RegisterValue, Vec<Token>) = read?;
      let cs = register.to_string();
      assign_register(&cs, value, None, vec![])?;
      // pgf's `\ignorespaces` follows the group that set the rest (pgfmathcalc.code.tex:48).
      pgfmath_ignorespaces()?;
      if !rest.is_empty() {
        unread(Tokens::new(rest));
      }
    } else if let Some(written) =
      written.or_else(|| { let list = Tokens::new(toks.clone()); needs_pgfs_parser(&list).then_some(list) })
    {
      unread(Tokens!(T_CS!("\\lx@pgfmath@setlength"), T_BEGIN!(), register, T_END!(), T_BEGIN!(), written, T_END!()));
    } else {
      // pgf's `\pgfmathparse{#2}` (pgfmathcalc.code.tex:40) on the tokens expanded above; its units are
      // `\pgfmath@selectfont`'s (`pgfmath_convert`), and it sets both units flags globally.
      let (result_str, _units) = pgfmathparse_expanded(Tokens::new(toks))?;
      set_pgfmath_result_str(&result_str)?;
      let Ok(value) = result_str.parse::<f64>() else {
        // No number: TeX reads `\pgfmathresult pt` and says so.
        unread(Tokens!(T_CS!("\\lx@pgfmath@assignlength"), T_BEGIN!(), register, T_END!()));
        return Ok(Vec::new());
      };

      // Perl L419-422: check \ifpgfmathmathunitsdeclared for mu units
      let cs = register.to_string();
      let is_mu = if_condition(&T_CS!("\\ifpgfmathmathunitsdeclared"))
        .unwrap_or(None) == Some(true);
      if is_mu {
        let mu_sp = convert_unit("mu");
        let mu_dim = Dimension((value * mu_sp as f64).round() as i64);
        assign_register(&cs, mu_dim.into(), None, vec![])?;
      } else {
        // Convert pgfmath result (in pt) to sp (× 65536), round to nearest
        let dim = Dimension((value * 65536.0).round() as i64);
        assign_register(&cs, dim.into(), None, vec![])?;
      }
      pgfmath_ignorespaces()?;
    }
  });

  // Also override \pgfmathsetlengthmacro (Perl L426 area — uses same approach
  // but assigns to a macro instead of a register; we approximate by just doing
  // pgfmathparse and \def-ing the result)

  // ==================== \pgfmath@smuggleone ====================
  // Perl L285-299: DefMacro('\pgfmath@smuggleone Until:\endgroup', sub { ... })
  //
  // The raw TeX definition is: \def\pgfmath@smuggleone#1\endgroup{...}
  // It "smuggles" a definition out of a group by expanding before \endgroup.
  // Perl overrides: for expandables, emit the expansion chain; for primitives,
  // just emit \endgroup (bindings are already global, no smuggling needed).
  // The definition smuggled is the whole argument, as pgfmathutil.code.tex:295-296 writes `#1` twice: a
  // `\pgfmathtruncatemacro{\y0}` defines `\y` delimited by `0\expandafter` and never expands it. Perl took only the
  // argument's first token, so `\y` was expanded without its `0` (KNOWN_PERL_ERRORS #464; witness 2606.15113, six
  // "Missing argument" errors, pdflatex clean).
  DefMacro!("\\pgfmath@smuggleone Until:\\endgroup", sub[(arg)] {
    let toks: Vec<Token> = arg.unlist_ref().iter()
      .filter(|t| !matches!(t.get_catcode(), Catcode::COMMENT | Catcode::MARKER))
      .copied()
      .collect();
    let first = toks.iter().find(|t| t.get_catcode() != Catcode::SPACE).copied();
    let smuggle = first.is_some_and(|first| {
      matches!(lookup_definition(&first), Ok(Some(defn)) if defn.is_expandable())
    });
    if smuggle {
      // Texlive 2020 definition: smuggle by expanding before endgroup
      let mut out = vec![
        T_CS!("\\expandafter"), T_CS!("\\endgroup"),
        T_CS!("\\expandafter"), T_CS!("\\def"),
        T_CS!("\\expandafter"),
      ];
      out.extend(toks.iter().copied());
      out.push(T_CS!("\\expandafter"));
      out.push(T_BEGIN!());
      out.extend(toks.iter().copied());
      out.push(T_END!());
      out
    } else {
      // For primitives/bindings: already global, just close the group
      vec![T_CS!("\\endgroup")]
    }
  });

  pgf_macros::take_snapshots();
});

#[cfg(test)]
mod pgfmath_golden_tests {
  fn describe(expr: &str) -> String {
    let (result, units) = super::pgfmathparse_eval_with_units(expr);
    format!("{result}@{}", if units { "u" } else { "-" })
  }

  /// Golden corpus pinning the battle-tested recdescent's behavior
  /// (captured 2026-06-10) — incl. its deliberate quirks (pass-through
  /// formatting of "+3"/"3."); rows re-blessed against live pgf say so.
  /// The gate for the winnow grammar: divergence = regression.
  #[test]
  fn golden_pgfmath_corpus() {
    latexml_core::state::set_state(latexml_core::state::State::new(
      latexml_core::state::StateOptions::default(),
    ));
    let golden: &[(&str, &str)] = &[
      ("1+1", "2.0@-"),
      ("2+3*4", "14.0@-"),
      ("2*3+4", "10.0@-"),
      ("10/4", "2.5@-"),
      ("2^10", "1024.0@-"),
      ("(1+2)*3", "9.0@-"),
      ("-5+2", "-3.0@-"),
      ("+3", "3@-"),
      ("--2", "2.0@-"),
      ("3!", "6.0@-"),
      ("1.5^2", "2.25@-"),
      ("7/2", "3.5@-"),
      ("1/3", "0.33333@-"),
      ("57.29577951r", "3282.80598@-"),
      // Hex and binary literals are integers in pgf (lualatex/pgf TL2025, 2026-10-01).
      ("0x1F", "31@-"),
      ("0b101", "5@-"),
      (".5", "0.5@-"),
      ("3.", "3.@-"),
      ("1.2e3", "1200.0@-"),
      ("1e-2", "0.01@-"),
      ("2.5E+2", "250.0@-"),
      (".", "0.0@-"),
      ("2pt", "2.0@u"),
      ("1cm", "28.45274@u"),
      ("10mm", "28.45274@u"),
      ("1in", "72.26999@u"),
      ("3bp", "3.01125@u"),
      ("1dd", "1.07@u"),
      ("1cc", "12.8401@u"),
      ("100sp", "0.00153@u"),
      ("3>2", "1@-"),
      ("2>=3", "0@-"),
      ("1==1", "1@-"),
      ("1!=2", "1@-"),
      ("1&&0", "0@-"),
      ("0||1", "1@-"),
      // `?:` binds looser than the comparisons (pgfmathparser.code.tex:898-916); the integer
      // literal branch is kept as typed (lualatex/pgf TL2025, 2026-10-01).
      ("3>2 ? 10 : 20", "10@-"),
      ("(1<2)&&(3<4)", "1@-"),
      // `!` yields an integer literal in real pgf (`!0` → `1`), like `not()`;
      // re-blessed 2026-09-03 against pdflatex/pgf TL2025 (batch 54o).
      ("!1", "0@-"),
      ("!0", "1@-"),
      ("sin(30)", "0.5@-"),
      ("cos(60)", "0.5@-"),
      ("tan(45)", "1.00005@-"), // pdflatex 1.00005 (pgf's table sine times its cosine's reciprocal)
      ("min(3,5)", "3.0@-"),
      ("max(3,5)", "5.0@-"),
      ("mod(7,3)", "1.0@-"),
      ("abs(-4)", "4.0@-"),
      ("sqrt(16)", "4.00000@-"), // pdflatex 4.00000: pgf writes the root's digits
      ("sqrt(16)*1", "4.0@-"),
      ("floor(1.7)", "1.0@-"),
      ("ceil(1.2)", "2.0@-"),
      ("round(2.5)", "3.0@-"),
      ("int(3.9)", "3@-"),
      ("exp(1)", "2.71825@-"),
      ("ln(2.718281828)", "0.99995@-"),
      ("pow(2,8)", "256.0@-"),
      ("veclen(3,4)", "4.99994@-"),
      ("atan(1)", "45.0@-"),
      ("pi", "3.141592654@-"), // pdflatex: pgf's constants as written
      ("e", "2.718281828@-"),
      ("pi*2", "6.28317@-"),
      ("sin 30", "0.5@-"),
      ("{1}+{2}", "3.0@-"),
      (" 1 + { 2 } ", "3.0@-"),
      ("2*3pt", "6.0@u"),
      // DTL1: pgf's operator precedences (pgfmathparser.code.tex:898-919, `neg` 500 at
      // pgfmathfunctions.basic.code.tex:46-49): unary minus negates the whole term after it, `^` is
      // left-associative, `r` applies to the product so far. pdflatex/pgf TL2025
      // values; where pgf's own series rounds the last digit the row says so (2311.02367).
      ("-2^2", "-4.0@-"),
      ("-3!", "-6.0@-"),
      ("2^-1", "0.5@-"),
      ("-(2)^2", "-4.0@-"),
      ("exp(-(1)^2)", "0.36787@-"), // pdflatex 0.36787 (pgf's exp series), Perl 0.36788
      ("8/-2*2", "-2.0@-"),
      ("2^-1*3", "0.125@-"),
      ("2*-3^2", "-18.0@-"),
      ("-2^2+1", "-3.0@-"),
      ("3--2^2", "7.0@-"),
      ("-2^-2", "-0.25@-"),
      ("-2pt^2", "-4.0@u"),
      ("2^3^2", "64.0@-"),
      ("2^2!", "24.0@-"),
      ("-2^2!", "-24.0@-"),
      // `r`'s last digit: our f64 against pgf's fixed-point TeX dimens (pdflatex 114.59155, 344.77466).
      ("4/2r", "114.59155@-"),
      ("1+2*3r", "344.77466@-"),
      // DTL1e: a postfix `!` or `r` waits for the stronger operators after it (pgfmathparser.code.tex:765-790); the
      // pdflatex values of `graphics-tikz/pgfmath_postfix_before_power.tex` and its siblings (revDTL1b S1, P3).
      ("2!^2", "24.0@-"),
      ("2!^2*3", "72.0@-"),
      ("-2!^2", "-24.0@-"),
      ("2r^2", "229.1831@-"),     // pdflatex 229.1831
      ("-2r^2", "-229.1831@-"),   // pdflatex -229.1831
      ("3r^2", "515.66199@-"),    // pdflatex 515.66199
      ("3*2r^2", "2062.64795@-"), // pdflatex 2062.64795
      ("2r^2!", "1375.09863@-"),  // pdflatex 1375.09863
      ("3r!", "343.77466@-"),     // pdflatex 343.77466
      ("-1r!", "-57.29578@-"),
      // pgf's number (pgfmathparser.code.tex:426-540; pdflatex TL 2025, 2026-11-12): a unit before a base prefix
      // (`0bp`, 1106.3771), the spaces inside a number skipped (`-4 .5`, 1612.03043), either case of prefix, octal.
      ("0bp+1pt", "1.0@u"),
      ("0bp", "0.0@u"),
      ("2*0bp", "0.0@u"),
      ("0B101", "5@-"),
      ("0X1F", "31@-"),
      ("0x 1F", "31@-"),
      ("0 b101", "5@-"),
      ("0b1 01", "5@-"),
      ("010+1", "9.0@-"),
      ("-010+0", "-8.0@-"),
      ("(010)", "8@-"),
      ("0777+0", "511.0@-"),
      ("010e1", "100.0@-"),
      ("010pt", "10.0@u"),
      ("-4 .5", "-4.5@-"),
      ("1 2", "12@-"),
      ("1. 5", "1.5@-"),
      ("1 .5e 2", "150.0@-"),
      ("1 e2", "100.0@-"),
      ("1 0pt", "10.0@u"),
      ("2 p t", "2.0@u"),
      // A `)` or `]` with no opener reduces what was read and the parse goes on (pgfmathparser.code.tex:757-795,
      // :923, :925; pdflatex TL 2025, 2026-12-18, `graphics-tikz/pgfmath_stray_paren_reduces_and_continues.tex`).
      ("2*3)*5", "30.0@-"),
      ("1+2)*5", "15.0@-"),
      ("2*(3+1))*5", "40.0@-"),
      ("1+2)*3)*2", "18.0@-"),
      ("2-1)-1", "0.0@-"),
      ("1<2)+1", "2.0@-"),
      ("1?2:3)*5", "10.0@-"),
      ("4)", "4@-"),
      ("2*3)", "6.0@-"),
      ("2*3]*5", "30.0@-"),
      ("2*3) )*5", "30.0@-"),
      ("-2)*3", "-6.0@-"),
      ("2)^2", "4.0@-"),
      ("3)!", "6.0@-"),
      ("2)r", "114.59155@-"),
      ("sin(30))*2", "1.0@-"),
      ("{1,2}[1])*3", "6.0@-"),
      // A `]` (precedence 6) stops at a `(` (5): in a group or a function's argument the group goes on (:774, :923-925;
      // pdflatex TL 2025, 2026-12-18, `graphics-tikz/pgfmath_stray_bracket_stops_at_its_group.tex`).
      ("2-(1+2]*5)", "-13.0@-"),
      ("10-(2*3]+1)", "3.0@-"),
      ("2-max(1+2]*5,1)", "-13.0@-"),
      ("2-(1+2]*5]*2)", "-28.0@-"),
      ("3*(2-(1]*4))", "-6.0@-"),
    ];
    for (expr, expected) in golden {
      assert_eq!(&describe(expr), expected, "pgfmath diverged on {expr:?}");
    }
  }

  /// Review B2: a huge factorial argument must NOT spin the product loop.
  /// `1e20!` saturates `n` to ~9.2e18; the pre-fix code looped that many
  /// times (hang/DoS reachable from `\pgfmathparse{1e20!}`). It must now
  /// return promptly with the Perl overflow value (0). The test itself
  /// completing IS the DoS assertion.
  #[test]
  fn factorial_overflow_is_bounded() {
    latexml_core::state::set_state(latexml_core::state::State::new(
      latexml_core::state::StateOptions::default(),
    ));
    assert_eq!(super::pgfmathparse_eval("1e20!"), "0.0");
    // A few more saturating / large arguments — all overflow → 0, no spin.
    assert_eq!(super::pgfmathparse_eval("1000000!"), "0.0");
    assert_eq!(super::pgfmathparse_eval("100!"), "0.0");
    // Small factorials still compute (table path).
    assert_eq!(super::pgfmathparse_eval("5!"), "120.0");
  }

  /// Review M4: an invalid op yields NaN; the PUBLIC parse path must degrade
  /// it to "0.0", never serialize the literal "NaN" (which would poison a
  /// downstream `\pgfmathresult` dimension read).
  #[test]
  fn nan_results_format_as_zero() {
    latexml_core::state::set_state(latexml_core::state::State::new(
      latexml_core::state::StateOptions::default(),
    ));
    for expr in ["sqrt(-1)", "ln(-1)", "asin(5)", "acos(-5)"] {
      assert_eq!(
        super::pgfmathparse_eval(expr),
        "0.0",
        "non-finite {expr} must format as 0.0, not the literal NaN/inf"
      );
    }
  }

  /// A comparison yields an INTEGER string, but arithmetic that consumes a
  /// comparison yields a REAL — `int_result` must be scoped to the actual
  /// result, not left globally set by a nested comparison. Ground truth from
  /// real pgfmath (`\pgfmathparse` + `\pgfmathresult`, TeX Live): `2==2`→1,
  /// `(1<2)`→1 (parens preserve), but `2*(1<2)`→2.0 and `2+(1<2)`→3.0.
  /// Regression guard for the arXiv-fork c52d3cf6 comparison port, which set a
  /// stream-global flag so `2*(1<2)` wrongly truncated to "2".
  #[test]
  fn comparison_int_result_is_scoped_not_global() {
    latexml_core::state::set_state(latexml_core::state::State::new(
      latexml_core::state::StateOptions::default(),
    ));
    // Bare / parenthesised comparison → integer.
    assert_eq!(super::pgfmathparse_eval("2==2"), "1");
    assert_eq!(super::pgfmathparse_eval("1<2"), "1");
    assert_eq!(super::pgfmathparse_eval("(1<2)"), "1");
    // Arithmetic over a comparison → real (the leak this guards against).
    assert_eq!(super::pgfmathparse_eval("2*(1<2)"), "2.0");
    assert_eq!(super::pgfmathparse_eval("2+(1<2)"), "3.0");
    // A comparison that evaluates false, then multiplied, is still a real.
    assert_eq!(super::pgfmathparse_eval("5*(3<2)"), "0.0");
    // Plain arithmetic is unaffected (no comparison anywhere).
    assert_eq!(super::pgfmathparse_eval("1+1"), "2.0");
  }

  /// pgfmath precedence (pgfmathparser.code.tex:898-916): `?:` is loosest, then `&&`/`||`,
  /// then the comparisons, then `+`/`-`. The ternary yields its chosen branch as pgf leaves it:
  /// an integer literal keeps its form (`7`, also parenthesized), arithmetic and real
  /// functions give a real (`5.0`, `-1.0`, `2.0`), a comparison or `int` an integer. Ground
  /// truth: lualatex/pgf TL2025 `\pgfmathparse` probes (2026-10-01). wheelchart's
  /// `arc data dir={\WCmidangle<180?1:-1}` (wheelchart.tex:714) gave 0 and walked a
  /// zero-length arc forever.
  #[test]
  fn ternary_and_logic_follow_pgf_precedence() {
    latexml_core::state::set_state(latexml_core::state::State::new(
      latexml_core::state::StateOptions::default(),
    ));
    for (expr, pgf) in [
      ("1>0?7:5", "7"),
      ("1<0?7:5", "5"),
      ("1>0?7.5:5", "7.5"),
      ("1>0?2+3:5", "5.0"),
      ("230.5<180?1:-1", "-1.0"),
      ("1<2&&3<2?1:0", "0"),
      ("1<2||3<2?1:0", "1"),
      ("1<2==1", "1"),
      ("2+(1<2)", "3.0"),
      ("1>0?(0>1?3:4):5", "4"),
      ("0>1?3:0>1?4:5", "5"),
      ("1+1>1?10:20", "10"),
      ("3<2+2", "1"),
      ("!(1<2)", "0"),
      ("(7)", "7"),
      ("7*1", "7.0"),
      ("-7", "-7.0"),
      ("3^1", "3.0"),
      ("max(1,2)", "2.0"),
      ("sin(0)", "0.0"),
      ("0.5*2", "1.0"),
      ("1?7:5", "7"),
      ("0?7:5", "5"),
      ("1>0?-1:1", "-1.0"),
      ("1>0?max(1,2):0", "2.0"),
      ("int(3.7)", "3"),
      ("1>0?int(3.7):0", "3"),
      ("abs(-3)", "3.0"),
      ("1>0?7", "7"),
      ("(1<2)", "1"),
      ("1<2?1>0:5", "1"),
      // `?` 100 / `:` 101: chained ternaries group to the left, `(a?b:c)?d:e`.
      ("1?2:3?4:5", "4"),
      ("1?0:3?4:5", "5"),
      ("1<2?3:4?5:6", "5"),
      ("-5<0?-1:-5>0?1:0", "1"),
      // `ifthenelse` and `array` return the chosen argument as it is.
      ("ifthenelse(3>2,1,0)", "1"),
      ("ifthenelse(2>1,1<2,9)", "1"),
      ("ifthenelse(1,(7),9)", "7"),
      ("ifthenelse(1<2,7,9)", "7"),
      ("ifthenelse(1,2*3,9)", "6.0"),
      ("ifthenelse(1,-7,9)", "-7.0"),
      ("array({2*3,8},0)", "6.0"),
      ("array({-7,8},0)", "-7.0"),
      ("array({7,8},1+0)", "8"),
      // Hex and binary literals are integers.
      ("0x1F", "31"),
      ("(0x1F)", "31"),
      ("0b101", "5"),
    ] {
      assert_eq!(
        super::pgfmathparse_eval(expr),
        pgf,
        "\\pgfmathparse{{{expr}}}"
      );
    }
  }

  /// Comparison/logic FUNCTION forms return bare integers, matching live
  /// pgfmath probes (pdflatex/pgf TL2025, 2026-08-31). The `1.0`-vs-`1`
  /// mismatch broke `\ifnum\pgfmathresult=1` in pgf-spectra's spectral
  /// loop — ~7k `expected:<relationaltoken>` errors per manual (witnesses
  /// pgf-spectra/pgf-spectraManual, *PreviewDataLSE, *PreviewDataNIST).
  #[test]
  fn min_max_fold_over_every_argument() {
    // pgfmathfunctions.misc.code.tex:292-336: `min`/`max` are variadic.
    assert_eq!(
      super::pgfmath_apply_fn("min", &[55.0, 74.0, 35.0], true),
      35.0
    );
    assert_eq!(
      super::pgfmath_apply_fn("max", &[10.0, 20.0, 30.0], true),
      30.0
    );
    assert_eq!(
      super::pgfmath_apply_fn("max", &[1.0, 2.0, 3.0, 4.0, 5.0], true),
      5.0
    );
    assert_eq!(super::pgfmath_apply_fn("min", &[55.0, 35.0], true), 35.0);
  }

  #[test]
  fn boolean_function_forms_return_bare_integers() {
    latexml_core::state::set_state(latexml_core::state::State::new(
      latexml_core::state::StateOptions::default(),
    ));
    assert_eq!(super::pgfmathparse_eval("notless(5,3)"), "1");
    assert_eq!(super::pgfmathparse_eval("notless(1,3)"), "0");
    assert_eq!(super::pgfmathparse_eval("notgreater(5,3)"), "0");
    assert_eq!(super::pgfmathparse_eval("equal(2,2)"), "1");
    assert_eq!(super::pgfmathparse_eval("greater(5,3)"), "1");
    assert_eq!(super::pgfmathparse_eval("less(5,3)"), "0");
    assert_eq!(super::pgfmathparse_eval("and(1,1)"), "1");
    assert_eq!(super::pgfmathparse_eval("or(0,0)"), "0");
    assert_eq!(super::pgfmathparse_eval("not(1)"), "0");
    assert_eq!(super::pgfmathparse_eval("int(5/2)"), "2");
    // Arithmetic over a boolean function demotes to real, same as infix.
    assert_eq!(super::pgfmathparse_eval("2*equal(1,1)"), "2.0");
    // Arithmetic keeps its fixed-point .0 (probed: 2*3 → 6.0).
    assert_eq!(super::pgfmathparse_eval("2*3"), "6.0");
  }
}
