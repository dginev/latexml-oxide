use std::{fmt, sync::LazyLock};

use regex::Regex;

use crate::{
  common::{error::Result, numeric_ops::NumericOps, object::Object},
  definition::register::RegisterType,
  mouth,
  tokens::{TeXString, Tokens},
};

static TRAILING_ZEROS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"0+$").unwrap());

//======================================================================
// Strictly speaking, Float isn't part of TeX, but it's handy.

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Float(pub f64);

impl Default for Float {
  fn default() -> Self { Float(0.0) }
}

impl Object for Float {
  fn revert(&self) -> Result<Tokens> { Ok(Tokens::new(ExplodeText!(&self.to_string()))) }
  fn stringify(&self) -> String { s!("Float[{}]", self.0) }
  fn be_digested(self) -> Result<crate::Digested> {
    // Float can be digested as a text box containing its string representation
    // TODO: Perl's Float digests to itself (Common/Object.pm:156 `beDigested`),
    // a value that is no box and measures nothing; this text box measures its
    // digits. That needs a `RegisterValue::Float` (own batch), and would make
    // the explicit sizers of the `{Float}` picture constructors unnecessary
    // (latex_constructs/sect13.rs: `\lx@pic@line` and `\vector` `sizer => 0`,
    // `\circle` `sizer => "#1"`, `\oval` `sizer => "#3"`).
    let s = self.to_string();
    Ok(
      crate::Tbox::new(
        // `pin` takes `AsRef<str>` — `&String` borrows cleanly without
        // an extra `.to_string()` clone that `into_pin` would force.
        crate::common::arena::pin(&s),
        None,
        None,
        Tokens::new(ExplodeText!(&s)),
        crate::common::arena::SymHashMap::default(),
      )
      .into(),
    )
  }
}

impl NumericOps for Float {
  fn new(number: i64) -> Self { Float(number as f64) }
  fn new_f64(number: f64) -> Self { Float(number) }
  fn value_of(self) -> i64 { self.0 as i64 }
  fn value_f64(self) -> f64 { self.0 }
  fn negate(self) -> Self { Float(-self.0) }
  fn register_type(&self) -> RegisterType { RegisterType::Number }
  fn add<T: NumericOps>(self, other: T) -> Self { Float::new_f64(self.0 + other.value_f64()) }
  fn subtract<T: NumericOps>(self, other: T) -> Self { Float::new_f64(self.0 - other.value_f64()) }
  fn multiply<T: NumericOps>(self, other: T) -> Self { Float::new_f64(self.0 * other.value_f64()) }
  fn divide<T: NumericOps>(self, other: T) -> Self { Float::new_f64(self.0 / other.value_f64()) }
}

impl From<Float> for Tokens {
  fn from(v: Float) -> Tokens { mouth::tokenize_internal(TeXString::assembled(v.to_string())) }
}

impl From<Float> for Option<Tokens> {
  fn from(v: Float) -> Option<Tokens> { Some(v.into()) }
}

impl fmt::Display for Float {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", floatformat(self.0)) }
}

impl Float {
  /// Tight formatting of floats, where we emit them as integers when they do not have a decimal
  /// part used in e.g. the multido.sty binding and test
  pub fn to_tight_string(&self) -> String { custom_float_format(self.0, true) }
}

/// Utility for formatting sane numbers.
pub fn floatformat(n: f64) -> String { custom_float_format(n, false) }
pub fn custom_float_format(n: f64, tight: bool) -> String {
  let mut s = format!("{:.5}", n);
  if s.contains('.') {
    s = TRAILING_ZEROS.replace(&s, "").to_string();
  }
  if s.ends_with('.') {
    if tight {
      // tight format does not need the trailing dot
      s.pop();
    } else {
      s.push('0'); //  Seems TeX prints .0 which in odd corner cases, people use?
    }
  }
  s
}

/// A float as Perl stringifies a non-integer NV, its default `%.15g`: up to 15 significant digits, trailing zeros and
/// '.' stripped, where Rust's `{}` gives the shortest round-trip form (`4.26790654311135` for Rust's
/// `4.267906543111354`, `26.4` for `26.400000000000002`). Used where Perl writes a computed number into the output.
pub fn perl_g15(v: f64) -> String {
  if v == 0.0 {
    return "0".to_string();
  }
  if !v.is_finite() {
    return format!("{v}");
  }
  const PREC: i32 = 15;
  let exp = v.abs().log10().floor() as i32;
  // %g uses %e when exp < -4 or exp >= PREC, else %f.
  if !(-4..PREC).contains(&exp) {
    let s = format!("{:.*e}", (PREC - 1) as usize, v);
    match s.split_once('e') {
      Some((mant, ex)) => {
        let mant = if mant.contains('.') {
          mant.trim_end_matches('0').trim_end_matches('.')
        } else {
          mant
        };
        // C's exponent: a sign and at least two digits (`1.5e-05`)
        let (sign, digits) = ex
          .strip_prefix('-')
          .map_or(("+", ex), |digits| ("-", digits));
        format!("{mant}e{sign}{digits:0>2}")
      },
      None => s,
    }
  } else {
    let decimals = (PREC - 1 - exp).max(0) as usize;
    let s = format!("{:.*}", decimals, v);
    if s.contains('.') {
      s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
      s
    }
  }
}

impl From<&str> for Float {
  /// Non-numeric input silently becomes 0.0 (Perl parity — see the
  /// `From<String>` impl).
  fn from(spec: &str) -> Self { Float(spec.trim().parse::<f64>().unwrap_or(0.0)) }
}
impl From<String> for Float {
  /// Parse a string into a Float. Non-numeric input silently becomes 0.0
  /// to match Perl's implicit numeric coercion — `Float("abc")` + x in
  /// Perl yields x, not a panic.
  fn from(spec: String) -> Self { Float(spec.trim().parse::<f64>().unwrap_or(0.0)) }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn perl_g15_is_percent_15g() {
    assert_eq!(perl_g15(26.400000000000002), "26.4");
    assert_eq!(perl_g15(4.267906543111354), "4.26790654311135");
    assert_eq!(perl_g15(10.0), "10");
    assert_eq!(perl_g15(-0.5), "-0.5");
    assert_eq!(perl_g15(0.0000152), "1.52e-05");
    assert_eq!(perl_g15(1.5e20), "1.5e+20");
  }

  #[test]
  fn floatformat_integer_gets_dot_zero() {
    assert_eq!(floatformat(1.0), "1.0");
    assert_eq!(floatformat(0.0), "0.0");
    assert_eq!(floatformat(-5.0), "-5.0");
  }

  #[test]
  fn floatformat_trims_trailing_zeros() {
    assert_eq!(floatformat(1.5), "1.5");
    assert_eq!(floatformat(1.25), "1.25");
    assert_eq!(floatformat(0.10000), "0.1");
  }

  #[test]
  fn tight_format_drops_dot_for_integers() {
    assert_eq!(Float(1.0).to_tight_string(), "1");
    assert_eq!(Float(0.0).to_tight_string(), "0");
    assert_eq!(Float(1.5).to_tight_string(), "1.5");
  }

  #[test]
  fn custom_float_format_precision() {
    let out = custom_float_format(0.123456789, false);
    assert!(
      out.starts_with("0.12346") || out.starts_with("0.12345"),
      "got {out:?}"
    );
  }

  #[test]
  fn from_str_nonnumeric_is_zero() {
    assert_eq!(Float::from("abc").0, 0.0);
    assert_eq!(Float::from("  xyz  ").0, 0.0);
    assert_eq!(Float::from("").0, 0.0);
  }

  #[test]
  fn from_str_numeric_parses() {
    assert_eq!(Float::from("1.5").0, 1.5);
    assert_eq!(Float::from("  -3.125  ").0, -3.125);
    assert_eq!(Float::from("42").0, 42.0);
  }

  #[test]
  fn from_string_matches_from_str() {
    for s in &["1", "1.5", "", "abc", "-0.0001"] {
      let a = Float::from(*s).0;
      let b = Float::from(s.to_string()).0;
      assert_eq!(a, b, "divergence on {s:?}: {a} vs {b}");
    }
  }

  #[test]
  fn float_arithmetic_roundtrip() {
    let a = Float::new_f64(1.5);
    let b = Float::new_f64(2.5);
    assert_eq!(a.add(b).value_f64(), 4.0);
    assert_eq!(b.subtract(a).value_f64(), 1.0);
    assert_eq!(a.multiply(b).value_f64(), 3.75);
    assert_eq!(b.divide(a).value_f64(), 2.5 / 1.5);
  }

  #[test]
  fn float_negate() {
    assert_eq!(Float::new_f64(1.5).negate().value_f64(), -1.5);
    assert_eq!(Float::new_f64(0.0).negate().value_f64(), 0.0);
  }
}
