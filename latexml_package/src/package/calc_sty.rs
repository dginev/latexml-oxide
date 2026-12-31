use latexml_core::{
  common::numeric_ops::{MAX_DIMEN, MAX_INTEGER, NumericOps, UNITY, kround, report_arith_overflow},
  definition::register::RegisterValue,
  gullet::dimension_too_large,
};
use latexml_engine::latex_constructs::advance_register;

use crate::prelude::*;

// calc.sty expression parser — ported from Perl calc.sty.ltxml
// Grammar:
//   <expression> -> <term> ((+|-) <term>)*
//   <term>       -> <value> ((*|/) <value>)*  (where multiply/divide factor is float-aware)
//   <value>      -> <literal> | \real{...} | \ratio{...}{...}
//                 | \minof{...}{...} | \maxof{...}{...}
//                 | \widthof{...} | ( <expression> )

/// Internal representation for calc values: either an integer-based RegisterValue
/// or a floating-point factor (from \real or \ratio).
enum CalcValue {
  Reg(RegisterValue),
  Flt(f64),
}

impl CalcValue {
  fn into_regval(self, expr_type: &str) -> RegisterValue {
    match self {
      CalcValue::Reg(rv) => rv,
      CalcValue::Flt(f) => {
        if expr_type == "Number" {
          RegisterValue::Number(Number::new(f as i64))
        } else {
          RegisterValue::Glue(Glue::new(f as i64))
        }
      },
    }
  }
}

/// calc.sty:51-56 `\calc@assign@generic`: evaluate `expression` as `kind` and
/// assign it to the register `variable` names (silently nothing when it names
/// none, as `\setlength` here). What calc could not parse (after it reported
/// the first token) stays in the input, read after the assignment.
fn calc_assign(variable: ArgWrap, expression: Tokens, kind: &str) -> Result<()> {
  if let ArgWrap::RegisterDefinition(dbox) = variable {
    let (rtoken, params) = *dbox;
    if let Some(defn) = rtoken.to_register() {
      let stated = expression.clone();
      let reads = length_reads();
      let (value, tail) = evaluate(kind, expression)?;
      if kind != "Number" {
        note_length_assigned(defn.mark_name(), value.clone().value_of(), reads);
      }
      // What a length's assignment states, for a float's width read through the register (the panel grid rule,
      // `note_setlength`).
      if kind != "Number" && params.is_empty() {
        engine::latex_constructs::note_setlength(
          &defn.get_cs_name(),
          &stated,
          value.clone().value_of(),
        );
      }
      defn.set_value(value, None, params)?;
      unread_vec(tail);
    }
  }
  Ok(())
}

/// `\setlength{#1}{…}` runs `#1\calc@B` (calc.sty:51-53): `head`, the first token of `#1`, is a command that reads the
/// value, neither a register nor a prefix before one, nor undefined.
fn runs_before_the_value(head: &Token) -> bool {
  head.get_catcode().is_active_or_cs()
    && lookup_register_definition(head).is_none()
    && lookup_definition(head)
      .ok()
      .flatten()
      .is_some_and(|defn| !defn.is_prefix())
    && (!head.defined_as(&TOKEN_RELAX) || *head == T_CS!("\\protect"))
}

/// Evaluate the calc expression `tokens` as `expr_type` — calc.sty:51-53
/// `\calc@open(#4!`, the whole argument — and return the value with whatever
/// followed the expression. A token that is not an operator, `)`, `\relax` or
/// the end is reported by [`read_whole_expression`] and consumed; the rest is the
/// returned tail, which calc leaves in the input (OXIDIZED_DESIGN #317).
fn evaluate(expr_type: &str, tokens: Tokens) -> Result<(RegisterValue, Vec<Token>)> {
  read_braced(tokens, || read_whole_expression(expr_type))
}

/// A nested calc expression (`\ratio`, `\minof`/`\maxof` operands, a
/// parenthesized group): its unparsable rest was reported by [`read_whole_expression`]
/// and has no input to return to.
fn read_expression(expr_type: &str, tokens: Tokens) -> Result<RegisterValue> {
  Ok(evaluate(expr_type, tokens)?.0)
}

/// calc.sty:144-160 `\calc@post@scan`: the token after a term, where calc expects `+ - * / )` or the expression's end
/// (`None`); `\relax` is skipped. It is an undelimited argument, so a group there stands for its content:
/// `0.45\textwidth{}` (1901.01328), `4cm{+1cm}`.
fn calc_post_scan() -> Result<Option<Token>> {
  loop {
    unbrace_next()?;
    let mut token = read_x_token(None, false, None)?;
    // `\@calc@post@scan` takes an argument of its own: an empty one there leaves calc's end mark `!`, an error
    if let Some(open) = token.filter(|t| t.get_catcode() == Catcode::BEGIN) {
      unread_one(open);
      unbrace_next()?;
      token = read_token()?.or(Some(T_OTHER!("!")));
    }
    // An undefined control sequence was reported and stubbed as it was
    // expanded; TeX discards it (tex.web §370) and calc never sees it:
    // `\hspace{6\@p@t}` with USG.cls's `\@p@t` missing (2605.25073, 10 → 242
    // errors in the first cut), `\setlength{\itemsep}{\bibitemsep}` (2605.08378).
    match token {
      Some(t)
        if t.get_catcode() == Catcode::SPACE || t.defined_as(&TOKEN_RELAX) || is_error_stub(&t) => {
      },
      next => return Ok(next),
    }
  }
}

/// What a term may be followed by: [`calc_post_scan`] in an argument calc has to itself, [`live_operator`] where the
/// document's text follows.
type AfterTerm = fn() -> Result<Option<Token>>;

/// The operator after a term read off the live input; anything else (`\vspace`'s `\relax`, the group after it) stays.
fn live_operator() -> Result<Option<Token>> {
  Ok(read_keyword(&["*", "/", "+", "-"])?.map(|op| T_OTHER!(&op)))
}

/// A group that comes next loses its braces, as an undelimited argument does.
fn unbrace_next() -> Result<()> {
  if let Some(token) = read_non_space()? {
    if token.get_catcode() == Catcode::BEGIN {
      let group = read_balanced(ExpansionLevel::Off, false, false)?;
      unread(group);
    } else {
      unread_one(token);
    }
  }
  Ok(())
}

/// An expression and its end; what stands there instead goes to calc.sty:281-284 `\calc@error`, which reports
/// "`x' invalid at this point" and consumes it (its `#1`). `A\hspace{1em\foo}B` with `\def\foo{x}` and
/// calc: pdflatex reports the `x`.
///
/// A package may take calc's error over: picture.sty:79-120 `\let`s
/// `\calc@error` to a handler that accepts the `\unitlength` after a LENGTH
/// (`\setlength\dimen@{#1\unitlength}`, so a picture coordinate may be `1cm`),
/// gobbling the rest of the expression to calc's `!`, and passes any other
/// token to calc's own (`\PcOrg@calc@error`, :88-107). That handler runs on
/// calc.sty's internals, which this binding does not have, so its decision is
/// taken here: under a redefined `\calc@error` a `\unitlength` ends the
/// expression silently (circledsteps' `\oval(\csteps@XLength,…)` under
/// picture.sty: 2605.09094, 2605.10684); anything else is reported.
fn read_whole_expression(expr_type: &str) -> Result<RegisterValue> {
  let (value, next) = read_expression_body(expr_type, calc_post_scan)?;
  if let Some(token) = next {
    let own = x_equals(&T_CS!("\\calc@error"), &T_CS!("\\lx@calc@error"));
    if !own && x_equals(&token, &T_CS!("\\unitlength")) {
      take_rest_of_mouth();
    } else {
      report_invalid(&token)?;
    }
  }
  Ok(value)
}

/// calc.sty:281-284 `\calc@error`'s report.
fn report_invalid(token: &Token) -> Result<()> {
  Error!(
    "unexpected",
    token.stringify(),
    s!("`{}' invalid at this point", Tokens!(*token)),
    "calc expected to see one of: + - * / )"
  );
  Ok(())
}

/// The calc `<expression> -> <term> ((+|-) <term>)*` loop, reading from the
/// CURRENT gullet context, with the token that ended it. [`read_whole_expression`] wraps it with a mouth over a
/// captured token list; the base-dimension seam (installed below) calls it
/// directly on the live stream to evaluate an inline `( … ) * \real{…}` width.
fn read_expression_body(
  expr_type: &str,
  after_term: AfterTerm,
) -> Result<(RegisterValue, Option<Token>)> {
  let (mut result, mut next) = read_term(expr_type, after_term)?;
  while let Some(op) = next.filter(|op| *op == T_OTHER!("+") || *op == T_OTHER!("-")) {
    let (term, after) = read_term(expr_type, after_term)?;
    result = if op == T_OTHER!("+") {
      result.add(term)
    } else {
      result.subtract(term)
    };
    next = after;
  }
  Ok((result, next))
}

fn read_term(expr_type: &str, after_term: AfterTerm) -> Result<(RegisterValue, Option<Token>)> {
  skip_spaces()?;
  let mut factor = read_value(expr_type)?.into_regval(expr_type);
  loop {
    let op = match after_term()? {
      Some(op) if op == T_OTHER!("*") => "*",
      Some(op) if op == T_OTHER!("/") => "/",
      next => return Ok((factor, next)),
    };
    // calc.sty:174-187 tests the token after `*`/`/` unexpanded and by name (`\calc@real@x`), so a `\real` the
    // document or physics.sty defined still reads as calc's.
    skip_spaces()?;
    let factor2 = match read_token()? {
      Some(t) if t == T_CS!("\\real") || t == T_CS!("\\ratio") => read_real_or_ratio(t)?,
      other => {
        if let Some(t) = other {
          unread_one(t);
        }
        read_value("Number")?
      },
    };
    factor = match factor2 {
      CalcValue::Flt(f) => {
        let product = apply_float_op(&factor, op, f);
        // calc.sty:235 `\calc@multiply@by@real` scans it as a dimension
        let size = product.clone().value_of();
        let scanned = dimension_too_large(Ok(size), f < 0.0)?;
        if scanned == size {
          product
        } else {
          CalcValue::Flt(scanned as f64).into_regval(expr_type)
        }
      },
      CalcValue::Reg(by) => {
        let result = match op {
          "*" => Some(factor.clone().multiply(by)),
          _ if by.clone().value_of() == 0 => None,
          _ => Some(factor.clone().divide(by)),
        };
        result.filter(in_range).unwrap_or_else(|| {
          report_arith_overflow("the value stays as it was (tex.web §1240)");
          factor
        })
      },
    };
  }
}

/// Whether TeX's `\multiply` can store `value` (tex.web §105, §1240).
fn in_range(value: &RegisterValue) -> bool {
  match value {
    RegisterValue::Number(n) => n.value_of().abs() <= MAX_INTEGER,
    RegisterValue::Glue(g) => [Some(g.skip), g.plus, g.minus]
      .iter()
      .flatten()
      .all(|part| part.abs() <= MAX_DIMEN),
    other => other.clone().value_of().abs() <= MAX_DIMEN,
  }
}

/// Apply a float multiply/divide to a RegisterValue, preserving Glue components
fn apply_float_op(val: &RegisterValue, op: &str, f: f64) -> RegisterValue {
  match val {
    RegisterValue::Glue(g) => {
      if op == "*" {
        RegisterValue::Glue(Glue {
          skip:  (g.skip as f64 * f) as i64,
          plus:  g.plus.map(|p| (p as f64 * f) as i64),
          pfill: g.pfill,
          minus: g.minus.map(|m| (m as f64 * f) as i64),
          mfill: g.mfill,
        })
      } else {
        let div = if f == 0.0 { 1.0 } else { f };
        RegisterValue::Glue(Glue {
          skip:  (g.skip as f64 / div) as i64,
          plus:  g.plus.map(|p| (p as f64 / div) as i64),
          pfill: g.pfill,
          minus: g.minus.map(|m| (m as f64 / div) as i64),
          mfill: g.mfill,
        })
      }
    },
    RegisterValue::Number(n) => {
      let v = n.value_of() as f64;
      if op == "*" {
        RegisterValue::Number(Number::new((v * f) as i64))
      } else {
        let div = if f == 0.0 { 1.0 } else { f };
        RegisterValue::Number(Number::new((v / div) as i64))
      }
    },
    RegisterValue::Dimension(d) => {
      let v = d.value_of() as f64;
      if op == "*" {
        RegisterValue::Dimension(Dimension::new((v * f) as i64))
      } else {
        let div = if f == 0.0 { 1.0 } else { f };
        RegisterValue::Dimension(Dimension::new((v / div) as i64))
      }
    },
    _ => val.clone(),
  }
}

#[cfg(test)]
mod tests {
  use latexml_core::common::{glue::Glue, numeric_ops::NumericOps};

  use super::*;

  #[test]
  fn apply_float_op_number_multiply() {
    let n = RegisterValue::Number(Number::new(10));
    let result = apply_float_op(&n, "*", 2.5);
    match result {
      RegisterValue::Number(v) => assert_eq!(v.value_of(), 25),
      other => panic!("expected Number, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_number_divide() {
    let n = RegisterValue::Number(Number::new(100));
    let result = apply_float_op(&n, "/", 4.0);
    match result {
      RegisterValue::Number(v) => assert_eq!(v.value_of(), 25),
      other => panic!("expected Number, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_divide_by_zero_is_identity_divisor() {
    // Guard: division by zero uses divisor=1 → returns the original value.
    let n = RegisterValue::Number(Number::new(42));
    let result = apply_float_op(&n, "/", 0.0);
    match result {
      RegisterValue::Number(v) => assert_eq!(v.value_of(), 42),
      other => panic!("expected Number, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_dimension_multiply() {
    let d = RegisterValue::Dimension(Dimension::new(1000));
    let result = apply_float_op(&d, "*", 0.5);
    match result {
      RegisterValue::Dimension(v) => assert_eq!(v.value_of(), 500),
      other => panic!("expected Dimension, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_glue_multiply_scales_all_components() {
    let g = RegisterValue::Glue(Glue {
      skip:  100,
      plus:  Some(10),
      pfill: None,
      minus: Some(5),
      mfill: None,
    });
    let result = apply_float_op(&g, "*", 3.0);
    match result {
      RegisterValue::Glue(v) => {
        assert_eq!(v.skip, 300);
        assert_eq!(v.plus, Some(30));
        assert_eq!(v.minus, Some(15));
      },
      other => panic!("expected Glue, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_glue_divide_scales_all_components() {
    let g = RegisterValue::Glue(Glue {
      skip:  600,
      plus:  Some(60),
      pfill: None,
      minus: Some(30),
      mfill: None,
    });
    let result = apply_float_op(&g, "/", 2.0);
    match result {
      RegisterValue::Glue(v) => {
        assert_eq!(v.skip, 300);
        assert_eq!(v.plus, Some(30));
        assert_eq!(v.minus, Some(15));
      },
      other => panic!("expected Glue, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_glue_preserves_none_components() {
    let g = RegisterValue::Glue(Glue {
      skip:  100,
      plus:  None,
      pfill: None,
      minus: None,
      mfill: None,
    });
    let result = apply_float_op(&g, "*", 2.0);
    match result {
      RegisterValue::Glue(v) => {
        assert_eq!(v.skip, 200);
        assert!(v.plus.is_none());
        assert!(v.minus.is_none());
      },
      other => panic!("expected Glue, got {other:?}"),
    }
  }

  #[test]
  fn apply_float_op_unsupported_variant_is_identity() {
    // Anything not Number / Dimension / Glue hits the `_ => val.clone()` arm.
    let muglue = RegisterValue::MuGlue(Default::default());
    let result = apply_float_op(&muglue, "*", 3.125);
    // Muglue clones through untouched.
    assert_eq!(result, muglue);
  }
}

/// calc's `\real{<decimal>}` or `\ratio{<dimen expr>}{<dimen expr>}`, after its name: a Float factor.
fn read_real_or_ratio(peek: Token) -> Result<CalcValue> {
  if peek == T_CS!("\\real") {
    let arg = read_arg(ExpansionLevel::Off)?;
    let reader_mouth = Mouth::new("", None)?;
    let float = reading_from_mouth(reader_mouth, move || {
      unread(arg);
      let f = read_float()?;
      // Round as fixpoint, matching Perl calc.sty.ltxml line 164
      Ok(kround(f.value_f64() * UNITY as f64) as f64 / UNITY as f64)
    })?;
    return Ok(CalcValue::Flt(float));
  }
  let arg_x = read_arg(ExpansionLevel::Off)?;
  let arg_y = read_arg(ExpansionLevel::Off)?;
  let x = read_expression("Glue", arg_x)?;
  let y = read_expression("Glue", arg_y)?;
  let y_val = y.value_of() as f64;
  let y_pt = if y_val == 0.0 { 1.0 } else { y_val };
  Ok(CalcValue::Flt(x.value_of() as f64 / y_pt))
}

/// Perl calc.sty.ltxml:140-155 measures every `\widthof`/`\heightof`/
/// `\depthof`/`\totalheightof` argument via
/// `readBoxContents($gullet, undef, 'restricted_horizontal')` — a fresh
/// box mode. The mode matters: mhchem's `\mhchem@minispace` (mhchem.sty:
/// 2898-2904) runs `\setlength{…}{…\widthof{${}^8_8$}…}` INSIDE an open
/// `\ensuremath` (:2781, prescripts `\ce{^{227}Th}`), and a bare `digest`
/// inherits the ambient `IN_MATH`, so the argument's own `$` tried to close
/// the ENCLOSING math frame (`\lx@end@inline@math … Attempt to end mode
/// math`, ×54 in mhchem/mhchem). Witness: mhchem/mhchem 67 → 13; guard
/// `perfect_kernel_batch50::calc_widthof_in_math_measures_own_box`.
fn digest_measured_box(arg: Tokens) -> Result<Digested> {
  with_own_adjust_queue(|| {
    begin_mode("restricted_horizontal")?;
    let result = digest(arg);
    if let Ok(measured) = &result {
      note_box_measured(measured);
    }
    end_mode("restricted_horizontal")?;
    result
  })
}

fn read_value(expr_type: &str) -> Result<CalcValue> {
  skip_spaces()?;
  let peek = read_x_token(None, false, None)?;
  // A braced group is calc.sty:88-89 `\calc@pre@scan#1`'s undelimited argument
  // after `\romannumeral` expanded the first token: one level of braces goes
  // and the content is tested as written (`\ifx(#1`, `\ifx\widthof#1`), then
  // read — `\def\a{{\a}}` ends in "Missing number", as in TeX, not a loop.
  // mhchem.sty:1020 `\__mhchem_arrow_options_minLength:n` = `{2em}` reaches
  // `\makebox[#7]` (:1239) and `\__mhchem_arrow_base:` as `{2em}-1em`.
  let peek = match peek {
    Some(open) if open.get_catcode() == Catcode::BEGIN => {
      let group = read_balanced(ExpansionLevel::Off, false, false)?;
      unread(group);
      read_token()?
    },
    other => other,
  };
  let peek = match peek {
    Some(t) => t,
    None => {
      if expr_type == "Number" {
        return Ok(CalcValue::Reg(RegisterValue::Number(Number::new(0))));
      } else {
        return Ok(CalcValue::Reg(RegisterValue::Glue(Glue::new(0))));
      }
    },
  };
  // \widthof{...} — Perl calc.sty.ltxml L139-143
  if peek == T_CS!("\\widthof") {
    let arg = read_arg(ExpansionLevel::Off)?;
    let box_result = digest_measured_box(arg)?;
    if expr_type == "Number" {
      Error!(
        "unexpected",
        "\\widthof",
        format!("\\widthof not expected here (reading {expr_type})")
      );
    }
    let width = box_result
      .get_width(None)?
      .unwrap_or_else(|| RegisterValue::Dimension(Dimension::new(0)));
    return Ok(CalcValue::Reg(width));
  }
  // \heightof{...} — Perl calc.sty.ltxml L144-148
  if peek == T_CS!("\\heightof") {
    let arg = read_arg(ExpansionLevel::Off)?;
    let box_result = digest_measured_box(arg)?;
    if expr_type == "Number" {
      Error!(
        "unexpected",
        "\\heightof",
        format!("\\heightof not expected here (reading {expr_type})")
      );
    }
    let height = box_result
      .get_height()
      .unwrap_or_else(|| RegisterValue::Dimension(Dimension::new(0)));
    return Ok(CalcValue::Reg(height));
  }
  // \depthof{...} — Perl calc.sty.ltxml L149-153
  if peek == T_CS!("\\depthof") {
    let arg = read_arg(ExpansionLevel::Off)?;
    let box_result = digest_measured_box(arg)?;
    if expr_type == "Number" {
      Error!(
        "unexpected",
        "\\depthof",
        format!("\\depthof not expected here (reading {expr_type})")
      );
    }
    let depth = box_result
      .get_depth()
      .unwrap_or_else(|| RegisterValue::Dimension(Dimension::new(0)));
    return Ok(CalcValue::Reg(depth));
  }
  // \totalheightof{...} — Perl calc.sty.ltxml L154-158
  if peek == T_CS!("\\totalheightof") {
    let arg = read_arg(ExpansionLevel::Off)?;
    let box_result = digest_measured_box(arg)?;
    if expr_type == "Number" {
      Error!(
        "unexpected",
        "\\totalheightof",
        format!("\\totalheightof not expected here (reading {expr_type})")
      );
    }
    let height = box_result
      .get_height()
      .unwrap_or_else(|| RegisterValue::Dimension(Dimension::new(0)));
    let depth = box_result
      .get_depth()
      .unwrap_or_else(|| RegisterValue::Dimension(Dimension::new(0)));
    return Ok(CalcValue::Reg(height.add(depth)));
  }
  if peek == T_CS!("\\real") || peek == T_CS!("\\ratio") {
    return read_real_or_ratio(peek);
  }
  // \minof{<expr>}{<expr>}
  if peek == T_CS!("\\minof") {
    let arg_x = read_arg(ExpansionLevel::Off)?;
    let arg_y = read_arg(ExpansionLevel::Off)?;
    let x = read_expression(expr_type, arg_x)?;
    let y = read_expression(expr_type, arg_y)?;
    return Ok(CalcValue::Reg(x.smaller(y)));
  }
  // \maxof{<expr>}{<expr>}
  if peek == T_CS!("\\maxof") {
    let arg_x = read_arg(ExpansionLevel::Off)?;
    let arg_y = read_arg(ExpansionLevel::Off)?;
    let x = read_expression(expr_type, arg_x)?;
    let y = read_expression(expr_type, arg_y)?;
    return Ok(CalcValue::Reg(x.larger(y)));
  }
  // Parenthesized subexpression: ( <expression> ) — calc.sty:106-108
  // `\calc@open(` opens a group that its matching `)` (`\calc@close`) ends, so
  // the expression is read in place and parentheses nest. Perl (calc.sty.ltxml
  // :183-184) and this port read up to the FIRST `)`: hexgame.sty:77
  // `1.5\halfhexwidth*((\value{modulocounter})-1)` lost its `-1)`, silently while
  // an argument's rest was dropped.
  if peek == T_OTHER!("(") {
    let (value, next) = read_expression_body(expr_type, calc_post_scan)?;
    // Not a `)`: it is reported where the expression ends.
    if let Some(other) = next.filter(|close| *close != T_OTHER!(")")) {
      unread_one(other);
    }
    return Ok(CalcValue::Reg(value));
  }
  // Else: literal value — put back token and read normally. calc.sty:110 reads it by assigning to a register
  // (`\calc@numeric` = `\afterassignment\calc@post@scan \global\calc@A`), whose `<optional equals>` (tex.web
  // §1224) takes one `=`: `\resizebox{=0.93\textwidth}{!}{…}` (2606.05909).
  if peek != T_OTHER!("=") {
    unread_one(peek);
  }
  if expr_type == "Number" {
    Ok(CalcValue::Reg(RegisterValue::Number(read_number()?)))
  } else {
    Ok(CalcValue::Reg(RegisterValue::Glue(read_glue()?)))
  }
}

/// Which box dimension `\widthof`/`\heightof`/`\depthof`/`\totalheightof` reports.
#[derive(Clone, Copy)]
enum BoxDim {
  Width,
  Height,
  Depth,
  TotalHeight,
}

/// Digest a `\widthof{…}`-family box argument and return the requested size.
///
/// The LaTeXML analogue of calc.sty's `\let\widthof\wd` (calc.sty L124-137):
/// inside its expression scanner real calc typesets the argument into a box and
/// takes `\wd`/`\ht`/`\dp` of it. Called from the base dimension reader's
/// internal-dimension seam (installed below) so `\makebox[\widthof{X}]`,
/// `\rule{\widthof{X}}{…}`, `\hspace{\widthof{X}}`, … — whose length is read by
/// the base gullet dimension reader, NOT calc's own `read_value` scanner (which
/// keeps its inline digest for `\setlength`) — resolve to the real size.
/// Surpass-perl: OXIDIZED_DESIGN #115.
fn measure_box_dim(toks: Tokens, kind: BoxDim) -> RegisterValue {
  let zero = || RegisterValue::Dimension(Dimension::new(0));
  // Measured in its own box mode, like `digest_measured_box` above: from a
  // `<dimen>` read inside `align*` (mathtools `\mathmakebox[\widthof{$x$}]`,
  // optidef) a bare digest's `$` closed the ENCLOSING math.
  let box_result = match digest_measured_box(toks) {
    Ok(b) => b,
    Err(_) => return zero(),
  };
  match kind {
    BoxDim::Width => box_result
      .get_width(None)
      .ok()
      .flatten()
      .unwrap_or_else(zero),
    BoxDim::Height => box_result.get_height().unwrap_or_else(zero),
    BoxDim::Depth => box_result.get_depth().unwrap_or_else(zero),
    BoxDim::TotalHeight => {
      let h = box_result.get_height().unwrap_or_else(zero);
      let d = box_result.get_depth().unwrap_or_else(zero);
      h.add(d)
    },
  }
}

LoadDefinitions!({
  // Stub primitives so they're defined but NOT expandable.
  // The expression parser recognizes these tokens and handles them.
  // (Perl calc.sty.ltxml lines 23-28)
  def_primitive_noop("\\minof")?;
  def_primitive_noop("\\maxof")?;
  def_primitive_noop("\\widthof")?;
  def_primitive_noop("\\heightof")?;
  def_primitive_noop("\\depthof")?;
  def_primitive_noop("\\totalheightof")?;
  // calc.sty:170-171 (Perl calc.sty.ltxml:23-28 defines them, so a later `\newcommand\real` was refused;
  // 1805.06061, 2501.13830; KNOWN_PERL_ERRORS #1225).
  RawTeX!(r"\ifx\real\@undefined\let\real\relax\fi \ifx\ratio\@undefined\let\ratio\relax\fi");
  // calc.sty:281-284; `\lx@calc@error` keeps calc's own for `read_whole_expression`
  // to tell a package's redefinition (picture.sty:82) from it.
  DefPrimitive!("\\calc@error{}", sub[(token)] {
    let token: Tokens = token;
    if let Some(first) = token.unlist_ref().first() {
      report_invalid(first)?;
    }
  });
  Let!("\\lx@calc@error", "\\calc@error");

  // Resolve `\widthof`/`\heightof`/`\depthof`/`\totalheightof` to the measured
  // box size in EVERY dimension context, not only inside a calc expression.
  // Perl (and our own `read_value`) evaluate them only in calc's expression
  // parser (`\setlength`), so `\makebox[\widthof{X}][r]{Y}` / `\rule{\widthof{X}}`
  // — whose length is read by the BASE gullet dimension reader — collapse to 0
  // (Perl even warns "Missing number (Dimension), treated as zero"), so the
  // boxed content has no advance width and overlaps its neighbour. Real
  // LaTeX+calc gives the true width there (calc.sty L124-137 `\let\widthof\wd`).
  // `\widthof` stays a bare no-op primitive (above) so its digestion/reversion
  // is unchanged (`\mathmakebox[\widthof{…}]` parity is preserved); the hook
  // fires ONLY when the dimension reader — not digestion — meets the token.
  // Surpass-perl: OXIDIZED_DESIGN #115. html_feedback#6869; witness 2603.23669.
  // A binding's braced length argument (`{Dimension}`/`{Glue}`, `[Dimension]`)
  // is the operand latex.ltx hands to `\setlength` (`\@imakebox`, `\@rule`,
  // `\@hspace`, …), which calc evaluates as a whole expression (calc.sty:86,
  // :51-53): `\makebox[\widthof{ab}+\widthof{cdefgh}]{M}` is 38.6pt wide in
  // pdflatex, where the base reader stopped after the first term (10.6pt) and
  // dropped the rest. OXIDIZED_DESIGN #317; guard `braced_quantity_tail`.
  set_braced_length_fn(Rc::new(|_kind| read_whole_expression("Glue")));
  // What each operator's braces hold (calc.sty:128-137 `\calc@textsize`; :203 `\ratio`, :240-265 `\maxof`/`\minof`): a
  // width read again never enters a text (2108.01744, 2501.05340, 1410.6759, 2607.20734).
  set_length_operators(
    [
      ("\\widthof", LengthOperand::Text),
      ("\\heightof", LengthOperand::Text),
      ("\\depthof", LengthOperand::Text),
      ("\\totalheightof", LengthOperand::Text),
      ("\\minof", LengthOperand::Lengths),
      ("\\maxof", LengthOperand::Lengths),
      ("\\ratio", LengthOperand::Lengths),
    ]
    .into_iter()
    .map(|(cs, operand)| (T_CS!(cs), operand))
    .collect(),
  );

  set_internal_dimension_fn(Rc::new(|tok: &Token| {
    // calc infix expression opening with `(` — the base dimension reader
    // (read_dimension/read_glue) cannot parse it and would warn "Missing number
    // (Dimension), treated as zero". The canonical trigger is Pandoc's default
    // relative-width table column `p{(\columnwidth - N\tabcolsep) * \real{X}}`:
    // an unparsed width collapses the p{} column to a zero-width cell whose text
    // wraps one character per line ("a river of characters").
    //
    // Real LaTeX defers this length: `array.sty`'s `\@startpbox` (L189-191) keeps
    // the `p{}` width as *tokens* and only later assigns `\setlength\hsize{#1}`,
    // and calc.sty patches `\setlength` to run its scanner — so the expression is
    // evaluated at box-setup time, never eagerly. LaTeXML has no such deferral: it
    // must yield the width *value* to emit `<td>`'s `width=` attribute, so it reads
    // the width eagerly here. We evaluate with calc's OWN parser (`read_value` ->
    // `read_expression_body`, the same grammar `\setlength` uses), so the result
    // matches calc — only the invocation point differs. The parser reads the whole
    // expression off the LIVE stream and stops before the first non-(+|-|*|/) token (`live_operator`), so
    // it never over-consumes; scoped to a leading `(` (the exact Pandoc idiom), so
    // nothing that parsed before is disturbed. `read_dimension` has already peeled
    // any leading sign, so `-(…)` negates the evaluated result correctly.
    //
    // Surpass-perl (Perl 0.8.8 emits the same 0pt): OXIDIZED_DESIGN #141.
    // arXiv/html_feedback#6909; witness 2606.08266.
    if *tok == T_OTHER!("(") {
      unread_one(*tok);
      // "Glue" mirrors calc's `\setlength`; the cell width is a pure `<dimen>`, so
      // coerce down (dropping any stretch/shrink) exactly as `read_internal_dimension`
      // does for a register value.
      let (value, _) = read_expression_body("Glue", live_operator)?;
      return Ok(Some(RegisterValue::Dimension(value.into())));
    }
    let kind = if *tok == T_CS!("\\widthof") {
      BoxDim::Width
    } else if *tok == T_CS!("\\heightof") {
      BoxDim::Height
    } else if *tok == T_CS!("\\depthof") {
      BoxDim::Depth
    } else if *tok == T_CS!("\\totalheightof") {
      BoxDim::TotalHeight
    } else {
      return Ok(None);
    };
    let toks = read_arg(ExpansionLevel::Off)?;
    Ok(Some(measure_box_dim(toks, kind)))
  }));

  // \setcounter{<ctr>}{<integer expression>}
  // calc.sty:60-63: an undefined counter's expression is not evaluated
  // (`\@ifundefined{c@#1}{\@nocounterr{#1}}`); see the engine's `\setcounter`. Macros around
  // the assignments, as calc.sty's own, so they stay patchable (KNOWN_PERL_ERRORS #399).
  DefMacro!("\\setcounter{}{}", "\\lx@calc@setcounter{#1}{#2}");
  DefMacro!("\\addtocounter{}{}", "\\lx@calc@addtocounter{#1}{#2}");
  // calc.sty:64-69: its `\stepcounter` advances the counter itself rather than through
  // `\addtocounter`, then resets the counters within (reledmac.sty:6645 patches it for that reason).
  DefMacro!(
    "\\stepcounter{}",
    "\\lx@addtocounter{#1}\\@ne\\lx@stepcounter@within{#1}"
  );
  DefPrimitive!("\\lx@calc@setcounter{}{}", sub[(ctr, arg)] {
    let ctr_str = Expand!(ctr).to_string();
    if !counter_is_defined(&ctr_str) {
      SetCounter!(&ctr_str, Number::new(0));
      return Ok(Vec::new());
    }
    let (value, tail) = evaluate("Number", arg)?;
    let num = Number::new(value.value_of());
    SetCounter!(&ctr_str, num);
    unread_vec(tail);
  });

  // \addtocounter{<ctr>}{<integer expression>}
  DefPrimitive!("\\lx@calc@addtocounter{}{}", sub[(ctr, arg)] {
    let ctr_str = Expand!(ctr).to_string();
    if !counter_is_defined(&ctr_str) {
      AddToCounter!(&ctr_str, Number::new(0));
      return Ok(Vec::new());
    }
    let (value, tail) = evaluate("Number", arg)?;
    let num = Number::new(value.value_of());
    AddToCounter!(&ctr_str, num);
    unread_vec(tail);
  });

  // \setlength{Variable}{} — Perl parity: silently no-op on undefined variable
  // (Perl: `return unless $defn && ($defn ne 'missing');`).
  // The first argument may be a command, not a register: `\setlength{\hspace*}{0.4cm*2}` is a space (2111.02706).
  DefPrimitive!("\\setlength{}{}", sub[(target, arg)] {
    let (head, rest) = read_braced(target, || {
      skip_spaces()?;
      read_x_token(None, false, None)
    })?;
    let mut target: Vec<Token> = head.into_iter().chain(rest).collect();
    if head.is_some_and(|t| runs_before_the_value(&t)) {
      let (value, tail) = evaluate("Glue", arg)?;
      assign_register("\\calc@Bskip", value, None, Vec::new())?;
      target.push(T_CS!("\\calc@Bskip"));
      target.extend(tail);
      unread_vec(target);
    } else {
      unread(build_invocation(T_CS!("\\lx@calc@setlength"), vec![Some(Tokens::new(target)), Some(arg)])?);
    }
  });
  DefRegister!("\\calc@Bskip", Glue::new(0));
  DefPrimitive!("\\lx@calc@setlength{Variable}{}", sub[(variable, arg)] {
    calc_assign(variable, arg, "Glue")?;
  }, alias => "\\setlength");

  // calc.sty:54-56 `\calc@assign@count`/`@dimen`/`@skip<register>{<expression>}`,
  // the assignments behind `\setcounter`/`\setlength`, which packages call
  // directly: xifthen.sty:41-42/76-77 `\numtest`/`\dimtest` evaluate their
  // operands into `\@tempcnta`/`\@tempskipa` with them (novel's layout sanity
  // check, novel-CalculateLayout.sty:289; TeX Live class census 2026-09-24).
  DefPrimitive!("\\calc@assign@count{Variable}{}", sub[(variable, arg)] {
    calc_assign(variable, arg, "Number")?;
  });
  DefPrimitive!("\\calc@assign@dimen{Variable}{}", sub[(variable, arg)] {
    calc_assign(variable, arg, "Dimension")?;
  });
  DefPrimitive!("\\calc@assign@skip{Variable}{}", sub[(variable, arg)] {
    calc_assign(variable, arg, "Glue")?;
  });

  // \addtolength{Variable}{} — Perl parity: silently no-op on undefined variable.
  DefPrimitive!("\\addtolength{Variable}{}", sub[(variable, arg)] {
    if let ArgWrap::RegisterDefinition(dbox) = variable {
      let (rtoken, params) = *dbox;
      if let Some(defn) = rtoken.to_register() {
        let reads = length_reads();
        let (delta, tail) = evaluate("Glue", arg)?;
        advance_register(&defn, params, delta, reads)?;
        unread_vec(tail);
      }
    }
  });

  // \settowidth, \settoheight, \settodepth, \settototalheight
  // Keep the LaTeX default implementations which use \@settodim
  // (calc.sty enhances \setlength to parse expressions, so \settowidth -> \setlength works)
});
