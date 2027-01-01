//! siunitx version 2: SI units and number formatting, the port of Perl's binding.
//! Perl: siunitx.sty.ltxml (1817 lines)
//!
//! Full semantic port: number parsing, formatting with XMDual semantics,
//! unit parsing/formatting, options system, table columns.
use latexml_core::common::error::emit_error;

use super::number_font;
use crate::{prelude::*, xmath_helpers::*};

/// Read the control-sequence argument of a siunitx `\Declare…` primitive,
/// handling BOTH the bare form `\DeclareSIPrefix \yocto {…}{…}` AND the
/// braced `m`-arg form `\DeclareSIPrefix{\million}{…}{…}` (Perl uses the
/// `DefToken` parameter type, which accepts either). A plain
/// `gullet::read_token()` reads `{` (catcode BEGIN) for the braced form, so
/// the real cs (`\million`) was never registered and stayed undefined —
/// witness 1811.03510 (`\DeclareSIPrefix{\million}{\text{M}}{2}` then
/// `\SI{185}{\million rays/s}`). `read_arg` strips the optional braces and
/// yields the single cs token in both cases.
fn read_si_declare_cs() -> Result<Token> {
  let toks = read_arg(ExpansionLevel::Off)?;
  Ok(
    toks
      .unlist_ref()
      .first()
      .copied()
      .unwrap_or_else(|| T_CS!("\\relax")),
  )
}

/// Structured error emission for siunitx (parallels
/// `latexml_post::diag::log_post_error!` and the engine `Error!` macro).
///
/// Why not `latexml_core::Error!`: the full macro early-returns
/// `Err(LatexmlError)` on max-errors / runaway-loop, but the siunitx
/// parsing helpers below return `Option<…>` / `Tokens` / `Vec<…>`,
/// not `Result<_, LatexmlError>`, so the early-return would type-mismatch.
/// The thin emit-only macro keeps the harness `Error:<class>:<object>`
/// format contract while staying type-compatible.
macro_rules! six_log_error {
  ($category:expr_2021, $object:expr_2021, $msg:expr_2021) => {
    emit_error(
      &format!("{}", $category), &format!("{}", $object),
      &format!("{}{}", $msg, ::latexml_core::common::error::location_line()))
  };
  ($category:expr_2021, $object:expr_2021, $fmt:expr_2021, $($arg:tt)+) => {
    emit_error(
      &format!("{}", $category), &format!("{}", $object),
      &format!("{}{}", format!($fmt, $($arg)+), ::latexml_core::common::error::location_line()))
  };
}

/// Run the binding's copy of siunitx's own unit declarations as siunitx reads them, in expl3 files where a space or
/// line end is ignored (`siunitx.sty:50` `\ProvidesExplPackage`, `siunitx-version-1.cfg:16` `\ProvidesExplFile`):
/// `\gmol` is "g-mol", not "g - mol" (KNOWN_PERL_ERRORS #1483). A document's declarations keep their spaces.
fn six_raw_declarations(text: &str) -> Result<()> {
  let saved = [' ', '\r'].map(|c| (c, lookup_catcode(c)));
  for (c, _) in saved {
    assign_catcode(c, Catcode::IGNORE, None);
  }
  let result = raw_tex(text);
  for (c, catcode) in saved {
    if let Some(catcode) = catcode {
      assign_catcode(c, catcode, None);
    }
  }
  result
}

//======================================================================
// Perl siunitx.sty.ltxml L1747-1817: six_load_compat1 — RawTeX block of
// DeclareSIPrePower / DeclareSIUnit calls fired when the user opts in
// via `\usepackage[version-1-compatibility]{siunitx}` or any
// `\usepackage[alsoload=<x>]{siunitx}` (e.g. `alsoload=synchem` for
// `\Molar`). Copied verbatim from the Perl source so the v2-by-default
// engine still recognises legacy aliases used by older arXiv papers.
pub(super) const SIX_LOAD_COMPAT1: &str = r"
\DeclareSIPrePower \Square  { 2 }
\DeclareSIPrePower \ssquare { 2 }
\DeclareSIUnit \BAR   { \bar }
\DeclareSIUnit \bbar  { \bar }
\DeclareSIUnit \Day   { \day }
\DeclareSIUnit \dday  { \day }
\DeclareSIUnit \Gray  { \gray }
\DeclareSIUnit \ggray { \gray }
\DeclareSIUnit \atomicmass { \atomicmassunit }
\DeclareSIUnit \arcmin     { \arcminute }
\DeclareSIUnit \arcsec     { \arcsecond }
\DeclareSIUnit \are      { a }
\DeclareSIUnit \curie    { Ci }
\DeclareSIUnit \gal      { Gal }
\DeclareSIUnit \millibar { \milli \bar }
\DeclareSIUnit \rad      { rad }
\DeclareSIUnit \rem      { rem }
\DeclareSIUnit \roentgen { R }
\DeclareSIUnit \micA   { \micro \ampere }
\DeclareSIUnit \micmol { \micro \mole   }
\DeclareSIUnit \micl   { \micro \litre  }
\DeclareSIUnit \micL   { \micro \liter  }
\DeclareSIUnit \nanog  { \nano  \gram   }
\DeclareSIUnit \micg   { \micro \gram   }
\DeclareSIUnit \picm   { \pico  \metre  }
\DeclareSIUnit \micm   { \micro \metre  }
\DeclareSIUnit \Sec    { \second }
\DeclareSIUnit \mics   { \micro \second }
\DeclareSIUnit \cmc    { \centi \metre \cubed }
\DeclareSIUnit \dmc    { \deci  \metre \cubed }
\DeclareSIUnit \cms    { \centi \metre \squared }
\DeclareSIUnit \centimetrecubed   { \centi \metre \cubed }
\DeclareSIUnit \centimetresquared { \centi \metre \squared }
\DeclareSIUnit \cubiccentimetre   { \centi \metre \cubed }
\DeclareSIUnit \cubicdecimetre    { \deci \metre \cubed }
\DeclareSIUnit \squarecentimetre  { \centi \metre \squared }
\DeclareSIUnit \squaremetre       { \metre \squared }
\DeclareSIUnit \squarekilometre   { \kilo \metre \squared }
\DeclareSIUnit \parsec    { pc }
\DeclareSIUnit \lightyear { ly }
\DeclareSIUnit \gmol  { g  \text { - } mol }
\DeclareSIUnit \kgmol { kg \text { - } mol }
\DeclareSIUnit \lbmol { lb \text { - } mol }
\DeclareSIUnit \molar { \mole \per \cubic \deci \metre }
\DeclareSIUnit \Molar { \textsc { m } }
\DeclareSIUnit \torr  { Torr }
\DeclareSIUnit \gon    { gon }
\DeclareSIUnit \clight { \text { \ensuremath { c } } }
\DeclareSIUnit \micron    { \micro \metre }
\DeclareSIUnit \mrad      { \milli \rad }
\DeclareSIUnit \gauss     { G }
\DeclareSIUnit \eVperc    { \eV \per \clight }
\DeclareSIUnit \nanobarn  { \nano \barn }
\DeclareSIUnit \picobarn  { \pico \barn }
\DeclareSIUnit \femtobarn { \femto \barn }
\DeclareSIUnit \attobarn  { \atto \barn }
\DeclareSIUnit \zeptobarn { \zepto \barn }
\DeclareSIUnit \yoctobarn { \yocto \barn }
\DeclareSIUnit \nb        { \nano \barn }
\DeclareSIUnit \pb        { \pico \barn }
\DeclareSIUnit \fb        { \femto \barn }
\DeclareSIUnit \ab        { \atto \barn }
\DeclareSIUnit \zb        { \zepto \barn }
\DeclareSIUnit \yb        { \yocto \barn }
";

//======================================================================
// SIX keyvals helpers
//======================================================================

/// `six_pin!("key")` — concatenates `"SIX_"` + `key` at compile time,
/// then caches the interned `SymStr` per call site. Every subsequent
/// lookup on the same thread is a `OnceCell` load + u32 compare — no
/// `format!()` allocation, no hash probe into the arena.
///
/// siunitx reads its options on every `\num` / `\SI` / `\ang` expansion
/// and `format!("SIX_{key}")` was one of the measurable chunks of the
/// siunitx critical path. This macro replaces the `&str`-based `six_get`
/// family for the (41 of 52) call sites that pass a string literal.
macro_rules! six_pin {
  ($key:literal) => {
    ::latexml_core::pin!(concat!("SIX_", $key))
  };
}

/// SymStr-keyed six_get: skip the per-call `format!` + `arena::pin`
/// that the `&str` variant pays.
fn six_get_sym(key: SymStr) -> Option<Stored> { with_value_sym(key, |v| v.cloned()) }

/// Is siunitx being loaded as its v2 release? siunitx.sty:37-39 `\DeclareRelease{2}{2010-05-23}{siunitx-v2.sty}`,
/// `\DeclareRelease{v2}{…}` and `\DeclareCurrentRelease{}{2021-05-17}`: the request `\usepackage{siunitx}[=v2]` (or
/// `[=2]`, or a rollback date before 2021-05-17) picks siunitx-v2.sty (latex.ltx:19172-19280). The request is the
/// one `\@onefilewithoptions` recorded for the file being loaded (`pkgcls@targetdate` = 1 for a label, `YYYYMMDD`
/// for a date; latex_constructs/sect05.rs `pkgcls_set_request`).
pub(super) fn release_requested() -> bool {
  match lookup_int("pkgcls@targetdate") {
    1 => with_value("pkgcls@targetlabel", |v| {
      v.is_some_and(|label| matches!(label.to_string().as_str(), "2" | "v2"))
    }),
    date => date > 1 && date < 20210517,
  }
}

fn six_get_tokens_sym(key: SymStr) -> Tokens {
  match six_get_sym(key) {
    Some(Stored::Tokens(t)) => t,
    Some(Stored::String(s)) => {
      let txt = with(s, |t| t.to_string());
      Tokenize!(TeXString::assembled(txt))
    },
    _ => Tokens::default(),
  }
}

fn six_get_bool_sym(key: SymStr) -> bool {
  match six_get_sym(key) {
    Some(Stored::String(s)) => with(s, |txt| txt.trim() == "true"),
    Some(Stored::Tokens(t)) => t.to_string().trim() == "true",
    Some(Stored::Bool(b)) => b,
    _ => false,
  }
}

fn six_get_choice_sym(key: SymStr) -> String {
  match six_get_sym(key) {
    Some(Stored::String(s)) => with(s, |txt| txt.trim().to_string()),
    Some(Stored::Tokens(t)) => t.to_string().trim().to_string(),
    Some(v) => v.to_string().trim().to_string(),
    None => String::new(),
  }
}

// six_get(&str) removed — all callers now use six_get_sym + six_pin!
// which skips the per-call format!(\"SIX_{key}\") and arena::pin.

/// Build raw keyvals content (without brackets) for passing to i_wrap
fn make_kv_content(kv: &[(&str, Tokens)]) -> Option<Tokens> {
  if kv.is_empty() {
    return None;
  }
  let mut tks = Vec::new();
  for (i, (key, value)) in kv.iter().enumerate() {
    if i > 0 {
      tks.push(T_OTHER!(","));
    }
    tks.extend(ExplodeText!(key));
    tks.push(T_OTHER!("="));
    tks.push(T_BEGIN!());
    tks.extend_from_slice(value.unlist_ref());
    tks.push(T_END!());
  }
  Some(Tokens::new(tks))
}

/// Perl: six_get_op — look up an option, wrap in \text{} and I_wrap
fn six_get_op_sym(kv: &[(&str, Tokens)], key: SymStr) -> Tokens {
  let text = six_get_tokens_sym(key);
  if text.is_empty() {
    i_wrap(make_kv_content(kv), Tokens::default())
  } else {
    let mut tks = vec![T_CS!("\\text"), T_BEGIN!()];
    tks.extend(text.unlist());
    tks.push(T_END!());
    i_wrap(make_kv_content(kv), Tokens::new(tks))
  }
}

/// siunitx v3 renamed a handful of v2 option keys. This binding implements the
/// v2 vocabulary (as Perl's does), so the v3 spelling is canonicalised to its v2
/// name at the single point where every option is assigned — which routes it
/// into the existing machinery instead of needing a parallel implementation.
/// (Upstream ships the two versions as separate files via `\DeclareRelease`, so
/// there is no upstream alias table to port; these come from the v3 manual.)
fn six_canonical_key(key: &str) -> &str {
  match key {
    // Separator between the number and its unit. Witness 2606.13010, whose
    // `\qtyhy` sets `quantity-product = \text{-}` for attributive "10-MHz".
    "quantity-product" => "number-unit-product",
    // siunitx.sty:8670-8824, v3's names for v2 keys this binding reads: the
    // v2 key is kept there as a deprecated alias setting the v3 one.
    "print-unity-mantissa" => "retain-unity-mantissa",
    "print-zero-exponent" => "retain-zero-exponent",
    "print-zero-integer" => "add-integer-zero",
    "drop-uncertainty" => "omit-uncertainty",
    "bracket-ambiguous-numbers" => "bracket-numbers",
    // :8817-8824: deprecated in v3 for `drop-zero-decimal`.
    "zero-decimal-to-integer" => "drop-zero-decimal",
    other => other,
  }
}

/// siunitx.sty:4956-5013 `locale`: each locale is a `.meta:n` setting three keys
/// (decimal marker, exponent product, inter-unit product). False for a value that
/// names no locale (an l3keys error in siunitx).
fn six_apply_locale(locale: &str) -> bool {
  let (marker, exponent, inter_unit) = match locale.trim() {
    "BR" | "FR" | "IT" | "SI" => (",", "\\times", "\\,"),
    "DE" => (",", "\\cdot", "\\,"),
    "PL" => (",", "\\cdot", "\\cdot"),
    "ZA" => (",", "\\times", "\\cdot"),
    "UK" | "US" => (".", "\\times", "\\,"),
    _ => return false,
  };
  for (key, value) in [
    ("output-decimal-marker", marker),
    ("exponent-product", exponent),
    ("inter-unit-product", inter_unit),
  ] {
    let toks = Tokenize!(TeXString::assembled(value.to_string()));
    assign_value(&format!("SIX_{key}"), Stored::Tokens(toks), None);
  }
  true
}

/// siunitx.sty:8532-8592: the font keys each deprecated `detect-*` key sets (`detect-italic`, v2 only, sets none).
fn six_detect_meta(key: &str) -> Option<&'static [(&'static str, &'static str)]> {
  Some(match key {
    "detect-all" => &[
      ("number-mode", "match"),
      ("reset-math-version", "false"),
      ("reset-text-family", "false"),
      ("reset-text-series", "false"),
      ("reset-text-shape", "false"),
      ("text-family-to-math", "true"),
      ("text-series-to-math", "true"),
    ],
    "detect-family" => &[
      ("reset-text-family", "false"),
      ("text-family-to-math", "true"),
    ],
    "detect-mode" => &[("number-mode", "match")],
    "detect-none" => &[
      ("number-mode", "math"),
      ("reset-math-version", "true"),
      ("reset-text-family", "true"),
      ("reset-text-series", "true"),
      ("text-family-to-math", "false"),
      ("text-series-to-math", "false"),
    ],
    "detect-shape" => &[("reset-text-shape", "false")],
    "detect-weight" => &[
      ("reset-text-series", "false"),
      ("text-series-to-math", "true"),
    ],
    _ => return None,
  })
}

/// Which of the surrounding text font's series (`s`), family (`f`) and shape (`h`) a number takes: siunitx.sty:5180-5193
/// `\siunitx_print_math:n` (a bold series is `\mathversion{bold}` under `text-series-to-math`), :5262-5272 (a sans or
/// typewriter family is `\mathsf`/`\mathtt` under `text-family-to-math`), :5355-5370 `\siunitx_print_text:n` (in text,
/// each `reset-text-*` false keeps that axis); `number-mode = match` prints in text outside math (:5157-5162).
fn six_number_font_flags() -> String {
  let mode = six_get_choice_sym(six_pin!("number-mode"));
  let in_text = mode == "text" || (mode == "match" && !lookup_bool("IN_MATH"));
  let mut flags = String::new();
  if in_text {
    for (key, axis) in [
      (six_pin!("reset-text-series"), 's'),
      (six_pin!("reset-text-family"), 'f'),
      (six_pin!("reset-text-shape"), 'h'),
    ] {
      if !six_get_bool_sym(key) {
        flags.push(axis);
      }
    }
  } else {
    if six_get_bool_sym(six_pin!("text-series-to-math")) {
      flags.push('s');
    }
    if six_get_bool_sym(six_pin!("text-family-to-math")) {
      flags.push('f');
    }
  }
  flags
}

/// A formatted number under `\lx@six@font`, which gives it the surrounding text's font axes the detection keys keep
/// (`six_number_font_flags`); unchanged under siunitx's defaults, which reset them all.
fn six_font_number(number: Tokens) -> Tokens {
  let flags = six_number_font_flags();
  if flags.is_empty() || number.is_empty() {
    return number;
  }
  let mut tks = vec![T_CS!("\\lx@six@font"), T_BEGIN!()];
  tks.extend(ExplodeText!(&flags));
  tks.push(T_END!());
  tks.push(T_BEGIN!());
  tks.extend(number.unlist());
  tks.push(T_END!());
  Tokens::new(tks)
}

/// Perl: six_setup — assign all keyvals to SIX_key state values
fn six_setup(kv: &KeyVals) {
  for (key, value) in kv.get_pairs() {
    let key_str = six_canonical_key(key).to_string();
    if key_str == "locale" {
      let locale = value.to_string();
      if !six_apply_locale(&locale) {
        // siunitx.sty:4958 `locale .choice:`: l3keys errors on an unknown choice.
        // (`six_setup` returns no Result, so the record is emitted directly.)
        emit_record(
          LogStatus::Error,
          "unexpected:locale",
          &s!(
            "siunitx: the key 'locale' only accepts BR, DE, FR, IT, PL, SI, UK, US or ZA, not '{}'",
            locale.trim()
          ),
        );
      }
      continue;
    }
    // siunitx.sty:8532-8592: v3 keeps v2's `detect-*` as deprecated metas of its font keys, the value unread
    // (`detect-weight=false` sets them too).
    if let Some(settings) = six_detect_meta(&key_str) {
      for (k, v) in settings {
        assign_value(&format!("SIX_{k}"), Stored::from(*v), None);
      }
      continue;
    }
    // siunitx.sty:5085-5086 `mode .meta:n = { number-mode = #1 , unit-mode = #1 }`.
    if key_str == "mode" {
      assign_value(
        "SIX_number-mode",
        Stored::from(value.to_string().trim().to_string()),
        None,
      );
    }
    // siunitx.sty:2202-2204 `uncertainty-mode`, and its v2 alias table (:8676-
    // 8689: `separate-uncertainty = true` is `uncertainty-mode = separate`, `false`
    // is `compact`). The binding prints `compact`, `compact-marker` and `full` alike.
    if key_str == "uncertainty-mode" {
      let separate = value.to_string().trim() == "separate";
      assign_value(
        "SIX_separate-uncertainty",
        Stored::from(if separate { "true" } else { "false" }),
        None,
      );
      continue;
    }
    match value {
      ArgWrap::Tokens(t) => {
        // An empty value of a key whose value is a token list (its current one neither `true` nor `false`) is that
        // empty list: atlaspackage.sty:225-227 `number-unit-product={}` prints no space (2504.05919).
        let token_list = || {
          lookup_value(&format!("SIX_{key_str}"))
            .is_some_and(|current| !matches!(current.to_string().trim(), "" | "true" | "false"))
        };
        if t.is_empty() && token_list() {
          assign_value(&format!("SIX_{key_str}"), Stored::Tokens(Tokens!()), None);
        } else if t.is_empty() {
          // Bare flag (e.g., "parse-numbers" without "= true") → set "true"
          assign_value(&format!("SIX_{key_str}"), Stored::from("true"), None);
        } else {
          assign_value(&format!("SIX_{key_str}"), Stored::Tokens(t.clone()), None);
        }
      },
      ArgWrap::KV(_) => {
        assign_value(
          &format!("SIX_{key_str}"),
          Stored::from(value.to_string()),
          None,
        );
      },
      _ => {
        // Empty value (boolean flag) or other
        let s = value.to_string();
        if s.is_empty() {
          assign_value(&format!("SIX_{key_str}"), Stored::from("true"), None);
        } else {
          assign_value(&format!("SIX_{key_str}"), Stored::from(s), None);
        }
      },
    }
  }
}

/// Perl: six_begin_processing — bgroup + apply keyvals + redefine input-protect-tokens
fn six_begin_processing(kv: Option<&KeyVals>) { six_begin_processing_for_units(kv, None) }

/// The state key holding the options a `\DeclareSIUnit[<options>]\<unit>` declared for `<unit>`.
fn six_unit_options_key(name: &str) -> String { s!("SIX_unit_options:{name}") }

/// [`six_begin_processing`] for a command with a unit argument, `units`: a unit argument that is one unit macro
/// applies the options its `\DeclareSIUnit` declared before the command's own (siunitx.sty:6684-6694
/// `\siunitx_unit_options_apply:n`, on a single token; :9167, :9529 `\qty`, `\SI`). Perl stores the options and
/// applies none (siunitx.sty.ltxml:1343-1353): atlaspackage.sty:225-227 `\DeclareSIUnit[number-unit-product={}]\percent`
/// printed "60 %" for pdflatex's "60%" (2504.05919).
fn six_begin_processing_for_units(kv: Option<&KeyVals>, units: Option<&Tokens>) {
  bgroup();
  let mut unit = units
    .into_iter()
    .flat_map(|units| units.unlist_ref().iter())
    .filter(|t| t.get_catcode() != Catcode::SPACE);
  if let (Some(unit), None) = (unit.next(), unit.next())
    && unit.get_catcode().is_active_or_cs()
    && let Some(Stored::KeyVals(options)) = lookup_value(&six_unit_options_key(
      unit.to_string().trim_start_matches('\\'),
    ))
  {
    six_setup(&options);
  }
  if let Some(kv) = kv {
    six_setup(kv);
  }
  six_protect_input_tokens();
}

/// Perl siunitx.sty.ltxml:98-100 (`six_begin_processing`): each `input-protect-tokens` control sequence is let to a
/// character of its own name, so the parser reads it whole.
fn six_protect_input_tokens() {
  // Perl L98-100: `Let($token, T_OTHER($name))` — make each input-protect
  // CS *let-equal to a non-expandable character token* of its own name, so a
  // later `Expand($expr)` in `\num` leaves the CS in place (instead of
  // expanding it to its `\def` body) and it then matches the `input-symbols`
  // list, which holds the same CS. This MUST be a let-to-char (`Stored::Token`),
  // NOT an expandable macro: an expandable redefinition still expands (e.g.
  // `\def\odd{\xi}` → `\odd` → `\xi`) and the now-bare `\xi` fails to match
  // `input-symbols={\odd}`, yielding `Not matched in \num: \xi`. Witness:
  // si.tex L98-100 `\num[input-symbols=\odd, input-protect-tokens=\odd]{3\odd}`.
  if let Some(Stored::Tokens(protect)) = six_get_sym(six_pin!("input-protect-tokens")) {
    // A control sequence token has catcode CS (or ACTIVE) AFTER tokenization —
    // NOT ESCAPE (catcode 0, the pre-tokenization backslash *character*). The
    // prior `== Catcode::ESCAPE` guard was therefore always false, so the
    // protect-token redefinition never fired and `input-protect-tokens` was a
    // silent no-op (the root cause of the `\xi` long tail). Perl
    // (`six_begin_processing` L98-100) applies `Let` to every token in the
    // list unconditionally; restrict to CS/active so `getCSName`/name-trim is
    // well-defined.
    for token in protect.unlist() {
      if token.get_catcode().is_active_or_cs() {
        let name = token.to_string();
        let other_name = name.trim_start_matches('\\');
        assign_meaning(&token, Stored::Token(T_OTHER!(other_name)), None);
      }
    }
  }
}

/// Perl: six_end_processing — egroup
fn six_end_processing() { let _ = egroup(); }

//======================================================================
// Number parsing — six_match_* functions
//======================================================================

/// Parsed number structure (mirrors Perl hash)
#[derive(Clone, Debug)]
enum SixNumber {
  Simple {
    sign:     Option<Tokens>,
    integer:  Option<Tokens>,
    decimal:  Option<Tokens>,
    fraction: Option<Tokens>,
  },
  Operator {
    operator:   String,
    arg1:       Option<Box<SixNumber>>,
    arg2:       Option<Box<SixNumber>>,
    sign:       Option<Tokens>,
    symbol:     Option<Tokens>,
    comparator: Option<Tokens>,
  },
}

impl SixNumber {
  fn simple(
    sign: Option<Tokens>,
    integer: Option<Tokens>,
    decimal: Option<Tokens>,
    fraction: Option<Tokens>,
  ) -> Self {
    SixNumber::Simple {
      sign,
      integer,
      decimal,
      fraction,
    }
  }

  fn get_sign(&self) -> Option<&Tokens> {
    match self {
      SixNumber::Simple { sign, .. } | SixNumber::Operator { sign, .. } => sign.as_ref(),
    }
  }

  fn set_sign(&mut self, new_sign: Option<Tokens>) {
    match self {
      SixNumber::Simple { sign, .. } | SixNumber::Operator { sign, .. } => *sign = new_sign,
    }
  }

  fn get_integer(&self) -> Option<&Tokens> {
    match self {
      SixNumber::Simple { integer, .. } => integer.as_ref(),
      _ => None,
    }
  }

  fn get_fraction(&self) -> Option<&Tokens> {
    match self {
      SixNumber::Simple { fraction, .. } => fraction.as_ref(),
      _ => None,
    }
  }

  fn is_operator(&self) -> bool { matches!(self, SixNumber::Operator { .. }) }
}

/// Perl: six_match_keys — match and remove leading tokens matching sixkeys
fn six_match_keys(tokens: &mut Vec<Token>, keys: &[SymStr]) -> Option<Tokens> {
  let mut tomatch: Vec<Token> = vec![T_SPACE!()];
  for key in keys {
    if let Some(Stored::Tokens(toks)) = six_get_sym(*key) {
      tomatch.extend(toks.unlist());
    }
  }

  // Match by Token-text equality against `tomatch`. For a typical
  // `tomatch` of a few dozen tokens and input of a few dozen tokens
  // this is O(n*m) — still fast because `Token` eq is a `SymStr` u32
  // compare, not a string compare.
  let mut matched = Vec::new();
  let mut consumed = 0;
  for t in tokens.iter() {
    if !tomatch.iter().any(|m| t == m) {
      break;
    }
    consumed += 1;
    if t.get_catcode() != Catcode::SPACE {
      if t.get_catcode() == Catcode::ESCAPE {
        matched.push(*t);
        matched.push(T_SPACE!());
      } else {
        matched.push(*t);
      }
    }
  }
  // Single drain at the end — the prior `tokens.remove(0)` per match
  // was O(n) each call (memmove of the tail on every consumed token).
  if consumed > 0 {
    tokens.drain(..consumed);
  }
  if matched.is_empty() {
    None
  } else {
    Some(Tokens::new(matched))
  }
}

/// Perl `six_match1($token, @keys)`: non-consuming test of whether a *single*
/// leading token belongs to any of the named option lists (used by the column
/// pre-peel loop to decide whether a leading control sequence is an
/// input-symbol/comparator/protect-token — which stays for number matching —
/// or surrounding formatting material — which is peeled into `pre`).
fn six_token_matches_keys(tok: &Token, keys: &[SymStr]) -> bool {
  for key in keys {
    if let Some(Stored::Tokens(toks)) = six_get_sym(*key)
      && toks.unlist().iter().any(|m| tok == m)
    {
      return true;
    }
  }
  false
}

fn six_match_sign(tokens: &mut Vec<Token>) -> Option<Tokens> {
  six_match_keys(tokens, &[six_pin!("input-signs")])
}

fn six_match_simplenumber(tokens: &mut Vec<Token>) -> Option<SixNumber> {
  let sign = six_match_sign(tokens);
  let integer = six_match_keys(tokens, &[
    six_pin!("input-digits"),
    six_pin!("input-symbols"),
  ]);
  let (decimal, fraction) =
    if six_match_keys(tokens, &[six_pin!("input-decimal-markers")]).is_some() {
      (
        Some(Tokens::default()),
        six_match_keys(tokens, &[
          six_pin!("input-digits"),
          six_pin!("input-symbols"),
        ]),
      )
    } else {
      (None, None)
    };

  if sign.is_some() || integer.is_some() || decimal.is_some() || fraction.is_some() {
    Some(SixNumber::simple(sign, integer, decimal, fraction))
  } else {
    None
  }
}

fn six_match_uncertainnumber(tokens: &mut Vec<Token>) -> Option<SixNumber> {
  let number = six_match_simplenumber(tokens)?;

  if let Some(sign) = six_match_keys(tokens, &[six_pin!("input-uncertainty-signs")]) {
    let int = six_match_keys(tokens, &[
      six_pin!("input-digits"),
      six_pin!("input-symbols"),
    ]);
    let (dec, frac) = if six_match_keys(tokens, &[six_pin!("input-decimal-markers")]).is_some() {
      (
        Some(Tokens::default()),
        six_match_keys(tokens, &[
          six_pin!("input-digits"),
          six_pin!("input-symbols"),
        ]),
      )
    } else {
      (None, None)
    };

    if six_match_keys(tokens, &[
      six_pin!("input-decimal-markers"),
      six_pin!("input-complex-roots"),
    ])
    .is_some()
    {
      return Some(number);
    }

    let uncertainty = SixNumber::simple(Some(sign), int, dec, frac);
    return Some(SixNumber::Operator {
      operator:   "uncertain".to_string(),
      arg1:       Some(Box::new(number)),
      arg2:       Some(Box::new(uncertainty)),
      sign:       None,
      symbol:     None,
      comparator: None,
    });
  }

  if six_match_keys(tokens, &[six_pin!("input-open-uncertainty")]).is_some() {
    let mut number = number;
    let mut int = six_match_keys(tokens, &[
      six_pin!("input-digits"),
      six_pin!("input-symbols"),
    ]);
    // A decimal marker in the brackets (`4.02(0.52)`, `11.0(1.7)`): siunitx.sty:700-712 `\__siunitx_number_parse_uncert_auxi:N`
    // → `\__siunitx_number_parse_uncert_marker:` (:752-848) takes the uncertainty as digits in the last places of the
    // number: its digits without their leading zeros (:690-698), the number's fraction padded with zeros to the
    // uncertainty's (:832-837) — pdflatex "4.02(52)", "1.08(3)", "11.0(17)". An uncertainty with more integer digits
    // than the number is no match (:758-760). Perl's parser takes digits only (siunitx.sty.ltxml:243-246,
    // KNOWN_PERL_ERRORS #941). Witnesses 2311.18489, 2504.14399, 2605.13387; repro
    // `package-bindings/siunitx_uncertainty_with_decimal_marker`.
    if let Some(marker) = six_match_keys(tokens, &[six_pin!("input-decimal-markers")]) {
      let digits = |t: &Option<Tokens>| -> Vec<Token> {
        t.as_ref()
          .map(|t| {
            t.unlist_ref()
              .iter()
              .copied()
              .filter(|t| t.get_catcode() != Catcode::SPACE)
              .collect()
          })
          .unwrap_or_default()
      };
      let int_digits: Vec<Token> = digits(&int)
        .into_iter()
        .skip_while(|t| t.text == pin!("0"))
        .collect();
      let number_int_len = match &number {
        SixNumber::Simple { integer, .. } => digits(integer).len(),
        _ => 0,
      };
      if int_digits.len() > number_int_len {
        tokens.splice(0..0, marker.unlist());
      } else {
        let frac = digits(&six_match_keys(tokens, &[
          six_pin!("input-digits"),
          six_pin!("input-symbols"),
        ]));
        let mut uncertainty = int_digits;
        uncertainty.extend(frac.iter().copied());
        let uncertainty: Vec<Token> = uncertainty
          .into_iter()
          .skip_while(|t| t.text == pin!("0"))
          .collect();
        int = Some(if uncertainty.is_empty() {
          Tokens::new(vec![T_OTHER!("0")])
        } else {
          Tokens::new(uncertainty)
        });
        if let SixNumber::Simple { decimal, fraction, .. } = &mut number {
          let mut places = digits(fraction);
          if places.len() < frac.len() {
            places.resize(frac.len(), T_OTHER!("0"));
            *decimal = Some(decimal.take().unwrap_or_default());
            *fraction = Some(Tokens::new(places));
          }
        }
      }
    }
    six_match_keys(tokens, &[six_pin!("input-close-uncertainty")]);
    let uncertainty = SixNumber::simple(None, int, None, None);
    return Some(SixNumber::Operator {
      operator:   "uncertain".to_string(),
      arg1:       Some(Box::new(number)),
      arg2:       Some(Box::new(uncertainty)),
      sign:       None,
      symbol:     None,
      comparator: None,
    });
  }

  Some(number)
}

fn six_match_complexnumber(tokens: &mut Vec<Token>) -> Option<SixNumber> {
  // Perl siunitx.sty.ltxml:253 `my $number = six_match_uncertainnumber($tokens)`
  // — `$number` MAY be undef. Do NOT early-return here: a pure-imaginary input
  // like `\num{i}` (the imaginary unit alone, no preceding number) has no
  // uncertain-number but must still match the `input-complex-roots` key below.
  let number_opt = six_match_uncertainnumber(tokens);

  if let Some(i) = six_match_keys(tokens, &[six_pin!("input-complex-roots")]) {
    // pure imaginary! Perl L255-256: $sign = $$number{sign}; $$number{sign}=undef
    // (make the sign "infix"); $number = {complex, symbol=>i, sign, arg2=>$number}.
    // $number may be undef (`\num{i}`) → no sign, no arg2.
    let (sign, arg2) = match number_opt {
      Some(mut n) => {
        let s = n.get_sign().cloned();
        n.set_sign(None);
        (s, Some(Box::new(n)))
      },
      None => (None, None),
    };
    return Some(SixNumber::Operator {
      operator: "complex".to_string(),
      arg1: None,
      arg2,
      sign,
      symbol: Some(i),
      comparator: None,
    });
  }

  // Past the pure-imaginary case the remaining forms (`a ± b i`) all operate on
  // a real preceding number; if there wasn't one, Perl returns the undef
  // `$number` and the caller reports the "Not matched" error.
  let number = number_opt?;

  if let Some(sign) = six_match_sign(tokens) {
    if let Some(i) = six_match_keys(tokens, &[six_pin!("input-complex-roots")]) {
      if let Some(imag) = six_match_uncertainnumber(tokens) {
        return Some(SixNumber::Operator {
          operator:   "complex".to_string(),
          arg1:       Some(Box::new(number)),
          arg2:       Some(Box::new(imag)),
          sign:       Some(sign),
          symbol:     Some(i),
          comparator: None,
        });
      }
    } else if let Some(imag) = six_match_uncertainnumber(tokens) {
      if let Some(i) = six_match_keys(tokens, &[six_pin!("input-complex-roots")]) {
        return Some(SixNumber::Operator {
          operator:   "complex".to_string(),
          arg1:       Some(Box::new(number)),
          arg2:       Some(Box::new(imag)),
          sign:       Some(sign),
          symbol:     Some(i),
          comparator: None,
        });
      }
      // Imaginary part matched but no `input-complex-roots` key — incomplete
      // complex form. Perl siunitx.sty.ltxml:266 — Error('unexpected',
      // 'sign', undef, "expected to find complex number")
      six_log_error!("unexpected", "sign", "expected to find complex number");
    } else {
      // Perl siunitx.sty.ltxml:266 — same Error site (no imaginary part
      // followed the matched sign).
      six_log_error!("unexpected", "sign", "expected to find complex number");
    }
  }

  Some(number)
}

fn six_match_scinumber(tokens: &mut Vec<Token>) -> Option<SixNumber> {
  // Perl siunitx.sty.ltxml:270-279 — `$number` may be undef and the
  // exponent-marker still matches. `\SI{e12}{G}` is a valid no-mantissa
  // form that defaults to `10^12`. Without this branch our `?` short-
  // circuited on a missing mantissa and the exponent-marker leaked into
  // the leftover-tokens "Not matched in \num" error path. Witnesses:
  // arXiv:2509.14043 / 2509.16675 — `\SIrange{e12}{e15}{G}` and
  // `\SI{4e13}{G}` astro-physics magnetic-field strings.
  let number = six_match_complexnumber(tokens);

  if six_match_keys(tokens, &[six_pin!("input-exponent-markers")]).is_some() {
    let sign = six_match_sign(tokens);
    let exp = six_match_keys(tokens, &[
      six_pin!("input-digits"),
      six_pin!("input-symbols"),
    ]);
    let exp_number = SixNumber::simple(sign, exp, None, None);
    return Some(SixNumber::Operator {
      operator:   "exponent".to_string(),
      arg1:       number.map(Box::new),
      arg2:       Some(Box::new(exp_number)),
      sign:       None,
      symbol:     None,
      comparator: None,
    });
  }

  number
}

fn six_match_compoundnumber(tokens: &mut Vec<Token>) -> Option<SixNumber> {
  if let Some(comp) = six_match_keys(tokens, &[six_pin!("input-comparators")]) {
    return Some(SixNumber::Operator {
      operator:   "comparator".to_string(),
      arg1:       six_match_number(tokens).map(Box::new),
      arg2:       None,
      sign:       None,
      symbol:     None,
      comparator: Some(comp),
    });
  }

  let mut number = six_match_scinumber(tokens)?;
  loop {
    if six_match_keys(tokens, &[six_pin!("input-product")]).is_some() {
      let rhs = six_match_scinumber(tokens);
      number = SixNumber::Operator {
        operator:   "product".to_string(),
        arg1:       Some(Box::new(number)),
        arg2:       rhs.map(Box::new),
        sign:       None,
        symbol:     None,
        comparator: None,
      };
    } else if six_match_keys(tokens, &[six_pin!("input-quotient")]).is_some() {
      let rhs = six_match_scinumber(tokens);
      number = SixNumber::Operator {
        operator:   "quotient".to_string(),
        arg1:       Some(Box::new(number)),
        arg2:       rhs.map(Box::new),
        sign:       None,
        symbol:     None,
        comparator: None,
      };
    } else {
      return Some(number);
    }
  }
}

fn six_match_number(tokens: &mut Vec<Token>) -> Option<SixNumber> {
  six_match_compoundnumber(tokens)
}

//======================================================================
// Math ligatures
//======================================================================

fn six_apply_mathligatures(tokens: Vec<Token>) -> Vec<Token> {
  let mut result = Vec::with_capacity(tokens.len());
  let mut iter = tokens.into_iter().peekable();
  // Pre-intern the ligature trigger chars so the per-token dispatch
  // below compares SymStr (u32 equality) instead of allocating
  // `t.to_string()` to compare with "+" / ">" / "<" / etc.
  let plus = pin!("+");
  let minus = pin!("-");
  let gt = pin!(">");
  let lt = pin!("<");
  let eq = pin!("=");
  while let Some(t) = iter.next() {
    if t.get_catcode() == Catcode::COMMENT {
      continue;
    }
    if t.text == plus {
      if iter.peek().is_some_and(|n| n.text == minus) {
        iter.next();
        result.push(T_CS!("\\pm"));
      } else {
        result.push(t);
      }
    } else if t.text == gt {
      if let Some(ns) = iter.peek().map(|n| n.text) {
        if ns == eq {
          iter.next();
          result.push(T_CS!("\\ge"));
        } else if ns == gt {
          iter.next();
          result.push(T_CS!("\\gg"));
        } else {
          result.push(t);
        }
      } else {
        result.push(t);
      }
    } else if t.text == lt {
      if let Some(ns) = iter.peek().map(|n| n.text) {
        if ns == eq {
          iter.next();
          result.push(T_CS!("\\le"));
        } else if ns == lt {
          iter.next();
          result.push(T_CS!("\\ll"));
        } else {
          result.push(t);
        }
      } else {
        result.push(t);
      }
    } else {
      result.push(t);
    }
  }
  result
}

//======================================================================
// Number post-processing
//======================================================================

fn six_postprocess(number: Option<SixNumber>) -> Option<SixNumber> {
  number.map(six_postprocess_aux)
}

/// Which digits of a number a `Simple` part is: v3 pads and drops only the
/// decimal part of a value (siunitx.sty:1306-1330 `\__siunitx_number_digits:nnnnnnn`
/// touches #4, not the exponent), and drops a zero decimal only when there is no
/// uncertainty (:2078-2089).
#[derive(Clone, Copy, PartialEq)]
enum SixDigits {
  /// A value with no uncertainty.
  Value,
  /// The value of an `uncertain` operator.
  UncertainValue,
  /// An exponent or an uncertainty.
  Other,
}

/// Perl `six_compute_separate_uncertainty` (siunitx.sty.ltxml:329-351): the
/// compact uncertainty of `12.3(4)` as a value of its own, `0.4` — its digits
/// count from the value's last decimal place. An uncertainty given with a sign
/// (`12.3 \pm 0.4`) is already separate.
fn six_compute_separate_uncertainty(value: &SixNumber, uncertainty: &SixNumber) -> SixNumber {
  let SixNumber::Simple { sign: None, integer, .. } = uncertainty else {
    return uncertainty.clone();
  };
  let mut digits: Vec<Token> = integer
    .as_ref()
    .map(|i| i.clone().unlist())
    .unwrap_or_default();
  let n = digits.len();
  let places = value.get_fraction().map_or(0, |f| f.unlist_ref().len());
  let pm = Some(Tokens::new(vec![T_CS!("\\pm")]));
  if n <= places {
    digits.splice(0..0, std::iter::repeat_n(T_OTHER!("0"), places - n));
    SixNumber::simple(
      pm,
      Some(Tokens::new(vec![T_OTHER!("0")])),
      Some(Tokens::default()),
      Some(Tokens::new(digits)),
    )
  } else {
    let fraction = digits.split_off(n - places);
    // An integer value's uncertainty is an integer: `123 ± 45` as siunitx prints
    // it (Perl returns an empty fraction and prints `123 ± 45.`).
    let (decimal, fraction) = if fraction.is_empty() {
      (None, None)
    } else {
      (Some(Tokens::default()), Some(Tokens::new(fraction)))
    };
    SixNumber::simple(pm, Some(Tokens::new(digits)), decimal, fraction)
  }
}

/// Perl `six_compute_relative_uncertainty` (siunitx.sty.ltxml:353-375): the
/// separate uncertainty of `12.3 \pm 0.4` in compact form, `4`. When it has more
/// decimals than the value, the value is padded (`12.3 \pm 0.45` → `12.30(45)`).
fn six_compute_relative_uncertainty(value: &mut SixNumber, uncertainty: &SixNumber) -> SixNumber {
  let SixNumber::Simple {
    sign: Some(_),
    integer,
    fraction,
    ..
  } = uncertainty
  else {
    return uncertainty.clone();
  };
  let mut digits: Vec<Token> = fraction
    .as_ref()
    .map(|f| f.clone().unlist())
    .unwrap_or_default();
  let decimals = digits.len();
  let places = value.get_fraction().map_or(0, |f| f.unlist_ref().len());
  digits.extend(std::iter::repeat_n(
    T_OTHER!("0"),
    places.saturating_sub(decimals),
  ));
  if let Some(int) = integer {
    digits.splice(0..0, int.clone().unlist());
  }
  let zeros = digits.iter().take_while(|t| **t == T_OTHER!("0")).count();
  digits.drain(..zeros);
  if decimals > places
    && let SixNumber::Simple {
      decimal,
      fraction: value_fraction,
      ..
    } = value
  {
    let mut padded = value_fraction
      .take()
      .map(|f| f.unlist())
      .unwrap_or_default();
    padded.extend(std::iter::repeat_n(T_OTHER!("0"), decimals - places));
    *value_fraction = Some(Tokens::new(padded));
    if decimal.is_none() {
      *decimal = Some(Tokens::default());
    }
  }
  SixNumber::simple(None, Some(Tokens::new(digits)), None, None)
}

fn six_postprocess_aux(number: SixNumber) -> SixNumber {
  six_postprocess_digits(number, SixDigits::Value)
}

fn six_postprocess_digits(mut number: SixNumber, role: SixDigits) -> SixNumber {
  match &mut number {
    SixNumber::Operator { operator, arg1, arg2, .. } => {
      let (role1, role2) = match operator.as_str() {
        "uncertain" if role == SixDigits::Value => (SixDigits::UncertainValue, SixDigits::Other),
        "uncertain" | "exponent" => (role, SixDigits::Other),
        _ => (role, role),
      };
      *arg1 = arg1
        .take()
        .map(|n| Box::new(six_postprocess_digits(*n, role1)));
      *arg2 = arg2
        .take()
        .map(|n| Box::new(six_postprocess_digits(*n, role2)));
    },
    SixNumber::Simple {
      decimal,
      fraction,
      integer,
      sign,
      ..
    } => {
      if six_get_bool_sym(six_pin!("add-decimal-zero")) && decimal.is_some() && fraction.is_none() {
        *fraction = Some(Tokens::new(vec![T_OTHER!("0")]));
      }
      // siunitx.sty:1000-1001: `drop-zero-decimal` (:2068-2090) drops an
      // all-zero decimal part, then `minimum-decimal-digits` (:1301-1330) pads
      // the decimal part with zeros.
      if role == SixDigits::Value
        && six_get_bool_sym(six_pin!("drop-zero-decimal"))
        && fraction
          .as_ref()
          .is_some_and(|f| f.unlist_ref().iter().all(|t| *t == T_OTHER!("0")))
      {
        *fraction = None;
        *decimal = None;
      }
      if role != SixDigits::Other {
        let min_decimal: usize = six_get_choice_sym(six_pin!("minimum-decimal-digits"))
          .parse()
          .unwrap_or(0);
        let have = fraction.as_ref().map_or(0, |f| f.unlist_ref().len());
        if min_decimal > have {
          let mut padded = fraction.take().map(|f| f.unlist()).unwrap_or_default();
          padded.extend(std::iter::repeat_n(T_OTHER!("0"), min_decimal - have));
          *fraction = Some(Tokens::new(padded));
          if decimal.is_none() {
            *decimal = Some(Tokens::new(vec![T_OTHER!(".")]));
          }
        }
      }
      if six_get_bool_sym(six_pin!("add-integer-zero")) && decimal.is_some() && integer.is_none() {
        *integer = Some(Tokens::new(vec![T_OTHER!("0")]));
      }
      if sign.is_none()
        && let Some(Stored::Tokens(s)) = six_get_sym(six_pin!("explicit-sign"))
        && !s.is_empty()
      {
        *sign = Some(s);
      }
    },
  }
  number
}

//======================================================================
// Top-level number parsing
//======================================================================

enum SixParseResult {
  Parsed(SixNumber),
  Raw(Tokens),
  /// An EMPTY component between `;` separators in `\ang` / `\numlist` etc.
  /// Perl represents these as `undef` in `six_parse_numbers`'s result list —
  /// e.g. `\ang{;;1.0}` (empty degrees, empty minutes, 1.0 seconds) yields
  /// `(undef, undef, <1.0>)`. The component is skipped at format time.
  Empty,
}

/// Perl siunitx.sty.ltxml:402-413. The expansion is partial, where Perl's :406 (and :420) `Expand` is full (the
/// rows note SIXEXPANDPARTIAL); its `Err` propagates, as Perl has no `eval`: a loop's Fatal stops the reading
/// (Common/Error.pm:315).
fn six_parse_number(expr: &Tokens) -> Result<SixParseResult> {
  if six_get_bool_sym(six_pin!("parse-numbers")) {
    let expanded = do_expand_partially(expr.clone())?;
    let mut tokens = six_apply_mathligatures(expanded.unlist());
    let result = six_postprocess(six_match_number(&mut tokens));
    if !tokens.is_empty() {
      // Perl siunitx.sty.ltxml:410 — Error('unexpected', $$tokens[0],
      //   $gullet, "Not matched in \\num: ...")
      let leftover = Tokens::new(tokens.clone()).to_string();
      let first_obj = tokens.first().map(|t| t.to_string()).unwrap_or_default();
      six_log_error!(
        "unexpected",
        first_obj,
        "Not matched in \\num: {}",
        leftover
      );
      return Ok(SixParseResult::Raw(expr.clone()));
    }
    Ok(match result {
      Some(n) => SixParseResult::Parsed(n),
      None => SixParseResult::Raw(expr.clone()),
    })
  } else {
    Ok(SixParseResult::Raw(expr.clone()))
  }
}

/// Perl siunitx.sty.ltxml:415-442; the expansion's `Err` propagates, as in [`six_parse_number`].
fn six_parse_numbers(expr: &Tokens) -> Result<Vec<SixParseResult>> {
  if six_get_bool_sym(six_pin!("parse-numbers")) {
    let expanded = do_expand_partially(expr.clone())?;
    let mut tokens = six_apply_mathligatures(expanded.unlist());
    let mut results = Vec::new();
    loop {
      // Perl siunitx.sty.ltxml:six_parse_numbers ALWAYS pushes the result —
      // `undef` (our `Empty`) for an empty component between `;` separators —
      // then consumes the `;` and continues. Breaking on `None` (the previous
      // Rust behavior) made `\ang{;;1.0}` (empty;empty;1.0) leave `;;1.0`
      // unconsumed → spurious "Not matched in \num: ;;1.0". The trailing `;`
      // check still guarantees progress (each iteration either matches a
      // number or consumes one `;`). Witness: 2007.08215.
      let result = six_postprocess(six_match_number(&mut tokens));
      results.push(match result {
        Some(n) => SixParseResult::Parsed(n),
        None => SixParseResult::Empty,
      });
      if tokens.first().is_some_and(|t| t.text == pin!(";")) {
        tokens.remove(0);
      } else {
        break;
      }
    }
    if !tokens.is_empty() {
      // Perl siunitx.sty.ltxml:430 — Error('unexpected', $$tokens[0],
      //   $gullet, "Not matched in \\num: ...")
      let leftover = Tokens::new(tokens.clone()).to_string();
      let first_obj = tokens.first().map(|t| t.to_string()).unwrap_or_default();
      six_log_error!(
        "unexpected",
        first_obj,
        "Not matched in \\num: {}",
        leftover
      );
      return Ok(vec![SixParseResult::Raw(expr.clone())]);
    }
    Ok(results)
  } else {
    let mut results = Vec::new();
    let mut current = Vec::new();
    for t in expr.unlist_ref() {
      if t.text == pin!(";") {
        results.push(SixParseResult::Raw(Tokens::new(std::mem::take(
          &mut current,
        ))));
      } else {
        current.push(*t);
      }
    }
    if !current.is_empty() {
      results.push(SixParseResult::Raw(Tokens::new(current)));
    }
    Ok(results)
  }
}

//======================================================================
// Number formatting
//======================================================================

fn six_number_string(number: &SixNumber) -> String {
  match number {
    SixNumber::Operator {
      operator,
      arg1,
      arg2,
      sign,
      comparator,
      ..
    } => match operator.as_str() {
      "uncertain" => {
        let a1 = arg1
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        if let Some(a2) = arg2 {
          format!("{}({})", a1, six_number_string(a2))
        } else {
          a1
        }
      },
      "comparator" => {
        let comp = comparator
          .as_ref()
          .map(|t| t.to_string())
          .unwrap_or_default();
        let a1 = arg1
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        format!("{}{}", comp, a1)
      },
      "product" => {
        let a1 = arg1
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        let a2 = arg2
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        format!("{}*{}", a1, a2)
      },
      "quotient" => {
        let a1 = arg1
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        let a2 = arg2
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        format!("{}/{}", a1, a2)
      },
      "complex" => {
        let a1 = arg1
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        let a2 = arg2
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        let s = sign
          .as_ref()
          .map(|t| t.to_string())
          .unwrap_or_else(|| "+".to_string());
        format!("{}{}{}\u{2148}", a1, s, a2)
      },
      "exponent" => {
        let a1 = arg1
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        let a2 = arg2
          .as_ref()
          .map(|n| six_number_string(n))
          .unwrap_or_default();
        format!("{}E{}", a1, a2)
      },
      _ => String::new(),
    },
    SixNumber::Simple { sign, integer, fraction, .. } => {
      let s = sign.as_ref().map(|t| t.to_string()).unwrap_or_default();
      let i = integer.as_ref().map(|t| t.to_string()).unwrap_or_default();
      let f = fraction
        .as_ref()
        .map(|t| format!(".{}", t))
        .unwrap_or_default();
      format!("{}{}{}", s, i, f)
    },
  }
}

fn six_groupdigits(digits: &Tokens, direction: i32) -> Tokens {
  let min: usize = six_get_choice_sym(six_pin!("group-minimum-digits"))
    .parse()
    .unwrap_or(5);
  if min > digits.len() {
    return digits.clone();
  }
  let digs: Vec<Token> = digits.unlist_ref().clone();
  let sep = six_get_tokens_sym(six_pin!("group-separator"));
  let g = 3usize;
  let mut result = Vec::new();

  if direction > 0 {
    let mut remaining = digs;
    while !remaining.is_empty() {
      let mut chunk = Vec::new();
      for _ in 0..g {
        if remaining.is_empty() {
          break;
        }
        chunk.insert(0, remaining.pop().unwrap());
      }
      if !result.is_empty() {
        result.splice(0..0, sep.unlist_ref().iter().copied());
      }
      result.splice(0..0, chunk);
    }
  } else {
    let mut remaining = digs;
    while !remaining.is_empty() {
      if !result.is_empty() {
        result.extend_from_slice(sep.unlist_ref());
      }
      for _ in 0..g {
        if remaining.is_empty() {
          break;
        }
        result.push(remaining.remove(0));
      }
    }
  }

  Tokens::new(result)
}

fn six_format_simplenumber(number: &SixNumber) -> Tokens {
  if let SixNumber::Simple {
    sign,
    integer,
    fraction,
    decimal,
  } = number
  {
    let grouping = six_get_choice_sym(six_pin!("group-digits"));
    let mut tokens = Vec::new();
    let mut trailer = Vec::new();

    if let Some(s) = sign {
      let s_str = s.to_string();
      if s_str.contains('-') {
        if let Some(Stored::Tokens(c)) = six_get_sym(six_pin!("negative-color")) {
          tokens.push(T_BEGIN!());
          tokens.push(T_CS!("\\color"));
          tokens.push(T_BEGIN!());
          tokens.extend(c.unlist());
          tokens.push(T_END!());
          trailer.insert(0, T_END!());
        }
        if six_get_bool_sym(six_pin!("bracket-negative-numbers")) {
          tokens.extend(six_get_tokens_sym(six_pin!("open-bracket")).unlist());
          let cb = six_get_tokens_sym(six_pin!("close-bracket"));
          trailer.splice(0..0, cb.unlist());
        } else {
          tokens.extend_from_slice(s.unlist_ref());
        }
      } else if s_str.contains('+') && !six_get_bool_sym(six_pin!("retain-explicit-plus")) {
        // drop +
      } else {
        tokens.extend_from_slice(s.unlist_ref());
      }
    }

    if let Some(int) = integer {
      let i = if grouping == "true" || grouping == "integer" {
        six_groupdigits(int, 1)
      } else {
        int.clone()
      };
      tokens.extend(i.unlist());
    }

    let has_decimal = decimal.is_some();
    let has_fraction = fraction.is_some();
    if six_get_bool_sym(six_pin!("copy-decimal-marker")) {
      if has_decimal && let Some(d) = decimal {
        if !d.is_empty() {
          tokens.extend_from_slice(d.unlist_ref());
        } else {
          tokens.extend(six_get_tokens_sym(six_pin!("output-decimal-marker")).unlist());
        }
      }
    } else if has_fraction || has_decimal {
      tokens.extend(six_get_tokens_sym(six_pin!("output-decimal-marker")).unlist());
    }

    if let Some(frac) = fraction {
      let f = if grouping == "true" || grouping == "decimal" {
        six_groupdigits(frac, -1)
      } else {
        frac.clone()
      };
      tokens.extend(f.unlist());
    }

    tokens.extend(trailer);

    let meaning = six_number_string(number);
    let meaning_toks = Tokenize!(TeXString::assembled(meaning));
    let symbol = i_symbol(
      &[("role", Tokenize!("NUMBER")), ("meaning", meaning_toks)],
      None,
    );
    let wrapped = i_wrap(None, Tokens::new(tokens));
    i_dual(
      &[("revert_as", Tokenize!("presentation"))],
      symbol,
      wrapped,
      vec![],
    )
    .unwrap_or_default()
  } else {
    Tokens::default()
  }
}

fn six_format_infix(
  op: Tokens,
  left: Option<Tokens>,
  right: Option<Tokens>,
  args: Vec<Tokens>,
) -> Tokens {
  let n = args.len();
  if n < 1 {
    return Tokens::default();
  }
  if n == 1 {
    return args.into_iter().next().unwrap();
  }

  // Perl: I_apply({}, map { I_arg($_) } 1..n+1)
  // First arg is the operator, rest are operands
  let content = i_apply(
    &[],
    Tokens::new(vec![i_arg("1")]),
    (2..=n + 1)
      .map(|i| Tokens::new(vec![i_arg(&i.to_string())]))
      .collect(),
  );

  let mut pres = Vec::new();
  if let Some(l) = &left {
    pres.extend_from_slice(l.unlist_ref());
  }
  pres.push(i_arg("2"));
  for i in 3..=n + 1 {
    pres.push(i_arg("1"));
    pres.push(i_arg(&i.to_string()));
  }
  if let Some(r) = &right {
    pres.extend_from_slice(r.unlist_ref());
  }

  let mut all_args = vec![op];
  all_args.extend(args);

  i_dual(
    &[("revert_as", Tokenize!("presentation"))],
    content,
    Tokens::new(pres),
    all_args,
  )
  .unwrap_or_default()
}

fn six_format_number(number: &SixParseResult, bracket: i32) -> Tokens {
  match number {
    SixParseResult::Raw(toks) => i_wrap(None, toks.clone()),
    SixParseResult::Parsed(num) => six_format_number_inner(num, bracket),
    SixParseResult::Empty => Tokens::default(),
  }
}

fn six_format_number_inner(number: &SixNumber, bracket: i32) -> Tokens {
  let bracket = if bracket > 0 && six_get_bool_sym(six_pin!("bracket-numbers")) {
    bracket
  } else {
    0
  };

  match number {
    SixNumber::Simple { .. } => six_format_simplenumber(number),
    SixNumber::Operator { operator, arg1, arg2, .. } => match operator.as_str() {
      "uncertain" => {
        let a1 = arg1.as_deref();
        let a2 = arg2.as_deref();
        if a2.is_none() || six_get_bool_sym(six_pin!("omit-uncertainty")) {
          return a1
            .map(|n| six_format_number_inner(n, 0))
            .unwrap_or_default();
        }
        let (Some(a1), Some(a2)) = (a1, a2) else {
          return Tokens::default();
        };
        // Perl six_format_uncertainnumber (siunitx.sty.ltxml:528-553): the
        // uncertainty is converted to the requested form first.
        if six_get_bool_sym(six_pin!("separate-uncertainty")) {
          let mut separate = six_compute_separate_uncertainty(a1, a2);
          let sign = separate.get_sign().cloned();
          separate.set_sign(None);
          six_format_infix(
            sign.unwrap_or_else(|| Tokens::new(vec![T_CS!("\\pm")])),
            (bracket > 0).then(|| six_get_tokens_sym(six_pin!("open-bracket"))),
            (bracket > 0).then(|| six_get_tokens_sym(six_pin!("close-bracket"))),
            vec![
              six_format_number_inner(a1, 0),
              six_format_number_inner(&separate, 0),
            ],
          )
        } else {
          let mut value = a1.clone();
          let relative = six_compute_relative_uncertainty(&mut value, a2);
          let open = six_get_tokens_sym(six_pin!("output-open-uncertainty"));
          let close = six_get_tokens_sym(six_pin!("output-close-uncertainty"));
          let mut tks = six_format_number_inner(&value, 0).unlist();
          tks.extend(open.unlist());
          tks.extend(six_format_number_inner(&relative, 0).unlist());
          tks.extend(close.unlist());
          Tokens::new(tks)
        }
      },
      // Perl six_format_complexnumber L555-576.
      "complex" => {
        if let SixNumber::Operator { arg1, arg2, sign, symbol, .. } = number {
          let real = arg1.as_deref().map(|n| six_format_number_inner(n, 0));
          // Perl L561: return $real unless $arg2
          let Some(imag) = arg2.as_deref().map(|n| six_format_number_inner(n, 0)) else {
            return real.unwrap_or_default();
          };
          // Perl L562: echo the root as the author typed it, or emit the configured one.
          let root = if six_get_bool_sym(six_pin!("copy-complex-root")) {
            symbol
              .clone()
              .unwrap_or_else(|| six_get_tokens_sym(six_pin!("output-complex-root")))
          } else {
            six_get_tokens_sym(six_pin!("output-complex-root"))
          };
          // Perl L563-564: the imaginary unit carries its own semantics.
          let mut texed = vec![T_CS!("\\text"), T_BEGIN!()];
          texed.extend(root.unlist());
          texed.push(T_END!());
          let root = i_wrap(
            make_kv_content(&[
              ("role", Tokenize!("ID")),
              ("meaning", Tokenize!("imaginary-unit")),
            ]),
            Tokens::new(texed),
          );
          // Perl L565-566
          let args = if six_get_choice_sym(six_pin!("complex-root-position")) == "before-number" {
            vec![root, imag]
          } else {
            vec![imag, root]
          };
          let mut result = six_format_infix(
            Tokens::new(vec![T_CS!("\\lx@InvisibleTimes")]),
            None,
            None,
            args,
          );
          if let Some(real) = real {
            // Perl L570-575
            let (open, close) = if bracket > 0 {
              (
                Some(six_get_tokens_sym(six_pin!("open-bracket"))),
                Some(six_get_tokens_sym(six_pin!("close-bracket"))),
              )
            } else {
              (None, None)
            };
            result = six_format_infix(sign.clone().unwrap_or_default(), open, close, vec![
              real, result,
            ]);
          } else if let Some(sign) = sign {
            // Perl L567-569: force an explicit sign on a pure imaginary?
            if sign.to_string() == "+" && six_get_bool_sym(six_pin!("retain-explicit-plus")) {
              let mut tks = sign.unlist_ref().to_vec();
              tks.extend(result.unlist());
              result = i_wrap(None, Tokens::new(tks));
            }
          }
          result
        } else {
          Tokens::default()
        }
      },
      "exponent" => {
        let a1 = arg1.as_deref();
        let a2 = arg2.as_deref();

        if let Some(a2) = a2 {
          let has_content = a2.get_integer().is_some_and(|i| !i.is_empty())
            || a2.get_fraction().is_some_and(|f| !f.is_empty());
          if !six_get_bool_sym(six_pin!("retain-zero-exponent")) && !has_content {
            return a1
              .map(|n| six_format_number_inner(n, 0))
              .unwrap_or_default();
          }
        }

        let fa1 = a1
          .map(|n| six_format_number_inner(n, 1))
          .unwrap_or_default();
        let base = six_get_tokens_sym(six_pin!("exponent-base"));
        let fa2 = a2
          .map(|n| six_format_number_inner(n, 0))
          .unwrap_or_default();
        let power = i_superscript(&[("operator_meaning", Tokenize!("power"))], base, fa2);
        // `retain-unity-mantissa = false` (v3 `print-unity-mantissa`): a mantissa
        // of exactly 1 is not printed, nor its product: `\num{1e3}` is 10³.
        // Perl leaves the key unhandled (siunitx.sty.ltxml:304).
        if !six_get_bool_sym(six_pin!("retain-unity-mantissa"))
          && let Some(SixNumber::Simple {
            sign: None,
            integer: Some(int),
            fraction: None,
            ..
          }) = a1
          && int.to_string() == "1"
        {
          return power;
        }

        let has_mantissa = a1.is_some_and(|n| {
          n.get_integer().is_some() || n.get_fraction().is_some() || n.is_operator()
        });
        let times = if has_mantissa {
          six_get_op_sym(
            &[
              ("role", Tokenize!("MULOP")),
              ("meaning", Tokenize!("times")),
            ],
            six_pin!("exponent-product"),
          )
        } else {
          Tokens::new(vec![T_CS!("\\lx@InvisibleTimes")])
        };

        six_format_infix(
          times,
          if bracket > 1 {
            Some(six_get_tokens_sym(six_pin!("open-bracket")))
          } else {
            None
          },
          if bracket > 1 {
            Some(six_get_tokens_sym(six_pin!("close-bracket")))
          } else {
            None
          },
          vec![fa1, power],
        )
      },
      "comparator" => {
        if let SixNumber::Operator { comparator, .. } = number {
          let comp = comparator.clone().unwrap_or_default();
          let a1 = arg1
            .as_deref()
            .map(|n| six_format_number_inner(n, 0))
            .unwrap_or_default();
          let mut tks = comp.unlist();
          tks.extend(a1.unlist());
          i_wrap(None, Tokens::new(tks))
        } else {
          Tokens::default()
        }
      },
      "product" => {
        let fa1 = arg1
          .as_deref()
          .map(|n| six_format_number_inner(n, 1))
          .unwrap_or_default();
        let fa2 = arg2
          .as_deref()
          .map(|n| six_format_number_inner(n, 1))
          .unwrap_or_default();
        let times = six_get_op_sym(
          &[
            ("role", Tokenize!("MULOP")),
            ("meaning", Tokenize!("times")),
          ],
          six_pin!("output-product"),
        );
        six_format_infix(times, None, None, vec![fa1, fa2])
      },
      "quotient" => {
        let fa1 = arg1
          .as_deref()
          .map(|n| six_format_number_inner(n, 1))
          .unwrap_or_default();
        let fa2 = arg2
          .as_deref()
          .map(|n| six_format_number_inner(n, 2))
          .unwrap_or_default();
        if six_get_choice_sym(six_pin!("quotient-mode")) == "fraction" {
          let frac = six_get_tokens_sym(six_pin!("fraction-function"));
          let mut tks = frac.unlist();
          tks.push(T_BEGIN!());
          tks.extend(fa1.unlist());
          tks.push(T_END!());
          tks.push(T_BEGIN!());
          tks.extend(fa2.unlist());
          tks.push(T_END!());
          Tokens::new(tks)
        } else {
          let div = six_get_op_sym(
            &[
              ("role", Tokenize!("MULOP")),
              ("meaning", Tokenize!("divide")),
            ],
            six_pin!("output-quotient"),
          );
          six_format_infix(div, None, None, vec![fa1, fa2])
        }
      },
      other => {
        // Perl siunitx.sty.ltxml:642 — Error('unexpected', $op, undef,
        //   "Unrecognized operator $op in siunitx number")
        six_log_error!(
          "unexpected",
          other,
          "Unrecognized operator {} in siunitx number",
          other
        );
        Tokens::default()
      },
    },
  }
}

fn six_format_range(bracketed: bool, first: Tokens, last: Tokens) -> Tokens {
  let mut range_pres = Vec::new();
  range_pres.push(i_arg("1"));
  range_pres
    .extend(six_get_op_sym(&[("role", Tokenize!("PUNCT"))], six_pin!("range-phrase")).unlist());
  range_pres.push(i_arg("2"));

  if bracketed {
    // Perl six_format_range: `unshift(@range, six_get_op({role=>'OPEN'},
    // 'open-bracket'))` prepends the ENTIRE open-bracket op. The earlier
    // Rust port did `range_pres.insert(0, open.unlist().remove(0))`, which
    // kept only the op's FIRST token and dropped the rest — corrupting the
    // bracketed presentation so the dual lost its first argument
    // (`range@([], 4)` instead of `range@(2, 4)`). Prepend the whole op,
    // matching Perl. Witness: si.tex `\SIrange[range-units=brackets]{2}{4}
    // {\degreeCelsius}`.
    let mut bracketed_pres =
      six_get_op_sym(&[("role", Tokenize!("OPEN"))], six_pin!("open-bracket")).unlist();
    bracketed_pres.append(&mut range_pres);
    range_pres = bracketed_pres;
    range_pres
      .extend(six_get_op_sym(&[("role", Tokenize!("CLOSE"))], six_pin!("close-bracket")).unlist());
  }

  let content = i_apply(
    &[],
    i_symbol(&[("meaning", Tokenize!("range"))], None),
    vec![Tokens::new(vec![i_arg("1")]), Tokens::new(vec![i_arg("2")])],
  );

  i_dual(&[], content, Tokens::new(range_pres), vec![first, last]).unwrap_or_default()
}

fn six_format_list(bracketed: bool, items: Vec<Tokens>) -> Tokens {
  let n = items.len();
  if n == 0 {
    return Tokens::default();
  }
  if n == 1 {
    return items.into_iter().next().unwrap();
  }

  let mut list_pres = Vec::new();
  if n == 2 {
    list_pres.push(i_arg("1"));
    list_pres.extend(
      six_get_op_sym(
        &[("role", Tokenize!("PUNCT"))],
        six_pin!("list-pair-separator"),
      )
      .unlist(),
    );
    list_pres.push(i_arg("2"));
  } else {
    list_pres.push(i_arg("1"));
    for i in 2..n {
      list_pres.extend(
        six_get_op_sym(&[("role", Tokenize!("PUNCT"))], six_pin!("list-separator")).unlist(),
      );
      list_pres.push(i_arg(&i.to_string()));
    }
    list_pres.extend(
      six_get_op_sym(
        &[("role", Tokenize!("PUNCT"))],
        six_pin!("list-final-separator"),
      )
      .unlist(),
    );
    list_pres.push(i_arg(&n.to_string()));
  }

  if n > 1 && bracketed {
    list_pres.splice(
      0..0,
      six_get_op_sym(&[("role", Tokenize!("OPEN"))], six_pin!("open-bracket")).unlist(),
    );
    list_pres
      .extend(six_get_op_sym(&[("role", Tokenize!("CLOSE"))], six_pin!("close-bracket")).unlist());
  }

  let content = i_apply(
    &[],
    i_symbol(&[("meaning", Tokenize!("list"))], None),
    (1..=n)
      .map(|i| Tokens::new(vec![i_arg(&i.to_string())]))
      .collect(),
  );

  i_dual(&[], content, Tokens::new(list_pres), items).unwrap_or_default()
}

/// A table cell's material for the SI parser, read with expansion under LaTeX's `\protected@edef` regime up to the
/// column's `\lx@si@column@end` — or up to a `\relax`, where siunitx's own collector stops (siunitx.sty:5641-5664
/// `\__siunitx_table_collect_relax:N`, the token `\relax` itself): it is left to run, and the rest of the cell is set
/// as it comes. siunitx collects without expanding; read with expansion, a `\relax` a macro yields ends it too. csvsimple ends each row's command with one (csvsimple-legacy.sty:289-293 `\csv@body\relax`); read
/// on, the expansion unrolled its next-line loop without end, the `\read` never run (2108.13640, `PushbackLimit`).
/// Perl reads to the column's end (`XUntil`, siunitx.sty.ltxml:1414; KPE #474). The read takes `\end` as `\end `, its body: under
/// this regime `\end` is `\protect\end ` (KPE #1211), and a last row's cell with no `\\` read on past the table to the next one's
/// column (2505.21533, 2105.06936: E 1 → 113, 0 → 2). siunitx.sty:5647 stops at the token; here its end brings the column's.
///
/// A column with a `>{…}` prefix (`>{\centering\arraybackslash}S`) has it between the column's own tokens and the
/// `\ignorespaces` array.sty's `\insert@column` puts before the cell; siunitx takes it as given, unexpanded
/// (siunitx.sty:5625 `\__siunitx_table_collect_begin:w #1 \ignorespaces`), so it reaches the cell as leading material
/// (`\lx@si@column@prefix` marks it, `add_si_column`). Read with expansion, `\arraybackslash`'s `\let\\\tabularnewline`
/// ran the `\\` inside the cell: the row ended before the cell's content, "Missing { inserted" in every row (2504.01955;
/// pdflatex 0 errors; KNOWN_PERL_ERRORS #1155), and `\centering`'s `\\` opened every cell with a line break.
pub(super) fn read_si_cell() -> Result<Tokens> {
  let mut prefix = read_si_prefix()?;
  let (cell, stop) = with_unexpandable_protect(|| {
    with_let(&T_CS!("\\end"), &T_CS!("\\end "), || {
      read_x_until_any(&[T_CS!("\\lx@si@column@end"), T_CS!("\\relax")])
    })
  })?;
  if stop == Some(T_CS!("\\relax")) {
    unread_one(T_CS!("\\relax"));
  }
  if prefix.is_empty() {
    return Ok(cell);
  }
  prefix.extend(cell.unlist());
  Ok(Tokens::new(prefix))
}

/// The column's `>{…}` tokens, where `add_si_column` marked that it has some, as given: unexpanded.
fn read_si_prefix() -> Result<Vec<Token>> {
  // the marker is the template's own token, pushed back with the column's: looked at in place, as the alignment's
  // count must not be touched before the cell is read
  if peek_upcoming_tokens(0, 0, 1).next() != Some(T_CS!("\\lx@si@column@prefix")) {
    return Ok(Vec::new());
  }
  read_token()?;
  Ok(read_until_token(T_CS!("\\ignorespaces"))?.unlist())
}

/// The state that `\lx@si@column@end` closes the cell's formula; every column's start clears it, for a table in a cell.
const CELL_FORMULA: &str = "lx@si@cell@formula";

pub(super) fn no_cell_formula() { assign_value(CELL_FORMULA, false, None); }

/// Version 2: the state that holds the `[…]` of the column being read.
const COLUMN_KEYS: &str = "SIX_column_keys";

/// Version 2: the state that the input's decimal markers are active in the formula of an unparsed cell.
const MARKERS_ACTIVE: &str = "SIX_markers_active";

/// The group depth of an unparsed cell's formula.
const FORMULA_DEPTH: &str = "lx@si@cell@formula@depth";

fn input_decimal_markers() -> Vec<char> {
  let markers = six_get_tokens_sym(six_pin!("input-decimal-markers"));
  let characters = markers
    .unlist_ref()
    .iter()
    .filter(|token| token.get_catcode() != Catcode::CS);
  characters
    .filter_map(|token| token.to_string().chars().next())
    .collect()
}

fn marker_code_key(marker: char) -> String { s!("SIX_marker_mathcode:{marker}") }

/// A cell under `parse-numbers = false`. siunitx reads none (siunitx.sty `\__siunitx_table_direct_begin:w`): after the `>{…}`
/// it opens a formula, in which the cell runs as it comes (`\makecell`, 2602.13723; an `\edef`, 2510.20784), and a cell that
/// begins with `{` is text. `\lx@si@unparsed@markers` is the version's own: its decimal markers there.
pub(super) fn define_unparsed_cell() -> Result<()> {
  DefMacro!("\\lx@si@unparsed@cell", sub[_args] {
    let mut cell = read_si_prefix()?;
    cell.push(T_CS!("\\lx@si@unparsed@begin"));
    Ok(Tokens::new(cell))
  });
  // (read and put back: the read ends the template, where the alignment's count starts at 0, tex.web §324; in
  // `peek_token`'s scope that start is lost)
  DefMacro!("\\lx@si@unparsed@begin", sub[_args] {
    no_cell_formula();
    let next = read_non_space()?;
    if let Some(token) = next {
      unread_one(token);
    }
    Ok(if next.is_some_and(|token| token.defined_as(&T_BEGIN!())) {
      Tokens!()
    } else {
      Tokens!(
        T_CS!("\\lx@si@unparsed@markers"),
        T_CS!("\\lx@si@unparsed@math"),
        T_CS!("\\lx@si@integer@begin")
      )
    })
  });
  DefPrimitive!("\\lx@si@unparsed@math", {
    if lookup_bool_sym(pin!("IN_MATH")) {
      invoke_token(&T_CS!("\\lx@math@in@hbox"))
    } else {
      assign_value(CELL_FORMULA, true, None);
      invoke_token(&T_CS!("\\lx@begin@inline@math"))
    }
  });
  // siunitx's first marker closes the box of the integer part, and the group with it: the `\\` that a `\centering` there set is
  // gone before the row ends (siunitx.sty `\__siunitx_table_direct_marker_switch:`). Ours is one formula and gives `\\` back.
  DefPrimitive!("\\lx@si@integer@begin", {
    let_i(&T_CS!("\\lx@si@row@end"), &T_CS!("\\\\"), None);
    assign_value(FORMULA_DEPTH, get_frame_depth() as i64, None);
  });
  DefPrimitive!("\\lx@si@integer@end", {
    if get_frame_depth() as i64 == lookup_int(FORMULA_DEPTH) {
      let_i(&T_CS!("\\\\"), &T_CS!("\\lx@si@row@end"), None);
    }
  });
  // (a primitive: `read_si_cell` stops at it)
  DefPrimitive!("\\lx@si@column@end", {
    if lookup_bool(CELL_FORMULA) {
      invoke_token(&T_CS!("\\lx@end@inline@math"))
    } else {
      Ok(Vec::new())
    }
  });
  Ok(())
}

/// Perl siunitx.sty.ltxml L1379-1399 `DefColumnType('S'|'s' Optional, …)`: add
/// an alignment column whose `before`/`after` wrap each cell as
/// `{ \lx@si@column@prep[kv] <parse> <cell> \lx@si@column@end }`, routing the
/// cell through the SI parser so table numbers/units render in MATH mode (like
/// `\num`/`\si`). `parse_cs` is `\lx@SI@column@parse` (number parse, the `S`
/// column) or `\lx@si@column@parse` (unit parse, the lowercase `s` column).
/// The Rust S/s columns used to be stubs (default Cell, no before/after) →
/// cells rendered as bare text, never `<ltx:Math>`. Witness 1909.01486
/// (siunitx `S[table-format=…]` tables: RUST 303 Math vs PERL 578; table@671
/// RUST 6 vs PERL 174).
pub(super) fn add_si_column(kv: Option<Tokens>, parse_cs: &str) {
  let mut before: Vec<Token> = vec![T_BEGIN!(), T_CS!("\\lx@si@column@prep")];
  if let Some(kv) = kv
    && !kv.is_empty()
  {
    before.push(T_OTHER!("["));
    before.extend(kv.unlist());
    before.push(T_OTHER!("]"));
  }
  before.push(T_CS!(parse_cs));
  let after = Tokens!(T_CS!("\\lx@si@column@end"), T_END!());
  with_current_build_template(|template_opt| {
    if let Some(t) = template_opt {
      if t.has_pending_prefix() {
        before.push(T_CS!("\\lx@si@column@prefix"));
      }
      t.add_column(Cell {
        before: Some(Tokens::new(before.clone())),
        after: Some(after.clone()),
        ..Cell::default()
      });
    }
  });
}

/// Perl siunitx.sty.ltxml L751-759: `sub six_wrap`. Reads color ONCE
/// at entry and reuses the captured value for both the open `{ \color
/// {...}` and the matching close `}`.
fn six_wrap(content: Tokens) -> Tokens {
  let color = six_get_tokens_sym(six_pin!("color"));
  let has_color = !color.is_empty();
  let mut tks = Vec::new();
  if has_color {
    tks.push(T_BEGIN!());
    tks.push(T_CS!("\\color"));
    tks.push(T_BEGIN!());
    tks.extend(color.unlist());
    tks.push(T_END!());
  }
  tks.push(T_CS!("\\lx@begin@inline@math"));
  tks.extend(content.unlist());
  tks.push(T_CS!("\\lx@end@inline@math"));
  if has_color {
    tks.push(T_END!());
  }
  Tokens::new(tks)
}

//======================================================================
// Unit system
//======================================================================

/// Unit definition record
#[derive(Clone, Debug)]
#[allow(dead_code)]
struct SixUnitDefn {
  name:         String,
  unit_type:    String,
  presentation: Tokens,
  power:        Option<Tokens>,
  base:         Option<i32>,
  arg:          Option<String>,
  color:        Option<Tokens>,
}

#[derive(Clone, Debug, Default)]
struct SixUnit {
  per:             bool,
  prefix:          Option<SixUnitDefn>,
  unit:            Option<SixUnitDefn>,
  prepower:        Option<SixUnitDefn>,
  postpower:       Option<SixUnitDefn>,
  qualifier:       Option<SixUnitDefn>,
  cancel:          bool,
  highlight_color: Option<Tokens>,
}

/// Parse unit definitions into structured units
fn six_parse_units(defns: Vec<SixUnitDefn>) -> Vec<SixUnit> {
  let mut units = Vec::new();
  let sticky_per = six_get_bool_sym(six_pin!("sticky-per"));
  let mut saved_per = false;
  // Consume defns as an iterator of Options — each slot holds the
  // SixUnitDefn until we move it into a SixUnit role slot. This skips
  // the per-role `.clone()` pass the prior `&[SixUnitDefn]` signature
  // forced (6 × N clones per unit block, each cloning 3 Strings + 3
  // optional allocations). Cost drops to zero allocations for the
  // role-binding phase.
  let mut slots: Vec<Option<SixUnitDefn>> = defns.into_iter().map(Some).collect();
  let mut idx = 0;

  while idx < slots.len() {
    let mut unit = SixUnit::default();
    // A `\cancel`/`\highlight` after the prefix or unit applies to the NEXT unit (Perl `@save`,
    // siunitx.sty.ltxml:943-950, :964: `\si{\metre\highlight{blue}\second}` colours the s).
    let mut save: Vec<SixUnitDefn> = Vec::new();

    for role in &[
      "per",
      "prepower",
      "prefix",
      "unit",
      "qualifier",
      "postpower",
    ] {
      while idx < slots.len() {
        let r_matches = slots[idx].as_ref().map(|d| d.unit_type.as_str()) == Some(*role);
        let r_is_style = slots[idx].as_ref().map(|d| d.unit_type.as_str()) == Some("style");
        if r_matches {
          let d = slots[idx].take().unwrap();
          match *role {
            "per" => unit.per = true,
            "prepower" => unit.prepower = Some(d),
            "prefix" => unit.prefix = Some(d),
            "unit" => unit.unit = Some(d),
            "qualifier" => unit.qualifier = Some(d),
            "postpower" => unit.postpower = Some(d),
            _ => {},
          }
          idx += 1;
          break;
        } else if r_is_style {
          let d = slots[idx].take().unwrap();
          if unit.prefix.is_none() && unit.unit.is_none() {
            if d.name == "cancel" {
              unit.cancel = true;
            }
            if d.name == "highlight" {
              unit.highlight_color = d.color;
            }
          } else {
            save.push(d);
          }
          idx += 1;
        } else {
          break;
        }
      }
    }

    // Perl `unshift(@defns, @save) if @defns`: the saved styles lead the next unit.
    if idx < slots.len() {
      slots.splice(idx..idx, save.into_iter().map(Some));
    }

    if unit.unit.is_none()
      && unit.prefix.is_none()
      && !unit.per
      && unit.prepower.is_none()
      && unit.postpower.is_none()
    {
      if idx < slots.len() {
        idx += 1;
      }
      continue;
    }

    if saved_per {
      unit.per = true;
    } else if sticky_per && unit.per {
      saved_per = true;
    }

    units.push(unit);
  }

  units
}

/// Format a single unit
fn six_format_1unit(unit: &SixUnit) -> Tokens {
  let mut p = unit
    .prepower
    .as_ref()
    .and_then(|pp| pp.power.clone())
    .or_else(|| unit.postpower.as_ref().and_then(|pp| pp.power.clone()));

  if unit.per {
    p = Some(if let Some(pp) = p {
      let mut tks = vec![T_OTHER!("-")];
      tks.extend(pp.unlist());
      Tokens::new(tks)
    } else {
      Tokens::new(vec![T_OTHER!("-"), T_OTHER!("1")])
    });
  }

  // Perl siunitx.sty.ltxml:976-1000: the qualifier by `qualifier-mode` — a subscript, brackets
  // or text beside the unit, or (`phrase`/`space`) folded into the unit's presentation with the
  // prefix, bracketed when the unit carries a power. The binding dropped it (RUST-ONLY).
  let mathrm = |inner: Vec<Token>| {
    let mut t = vec![T_CS!("\\mathrm"), T_BEGIN!()];
    t.extend(inner);
    t.push(T_END!());
    t
  };
  let mut prefix_pres: Option<Vec<Token>> = unit.prefix.as_ref().map(six_parsed_presentation);
  let mut unit_pres: Option<Vec<Token>> = unit.unit.as_ref().map(six_parsed_presentation);
  let mut qualifier: Option<Vec<Token>> = None;
  if let Some(q) = unit.qualifier.as_ref() {
    let q_pres = six_parsed_presentation(q);
    match six_get_choice_sym(six_pin!("qualifier-mode")).as_str() {
      "subscript" => {
        let mut t = vec![T_SUB!(), T_BEGIN!()];
        t.extend(mathrm(q_pres));
        t.push(T_END!());
        qualifier = Some(t);
      },
      "brackets" => {
        let mut t = six_get_tokens_sym(six_pin!("open-bracket")).unlist();
        t.extend(mathrm(q_pres));
        t.extend(six_get_tokens_sym(six_pin!("close-bracket")).unlist());
        qualifier = Some(t);
      },
      mode @ ("phrase" | "space") => {
        let sep = if mode == "phrase" {
          six_get_tokens_sym(six_pin!("qualifier-phrase")).unlist()
        } else {
          vec![T_CS!("\\;")]
        };
        let mut t = Vec::new();
        if p.is_some() {
          t.extend(six_get_tokens_sym(six_pin!("open-bracket")).unlist());
        }
        t.extend(prefix_pres.take().unwrap_or_default());
        t.extend(unit_pres.take().unwrap_or_default());
        t.extend(sep);
        t.extend(q_pres);
        if p.is_some() {
          t.extend(six_get_tokens_sym(six_pin!("close-bracket")).unlist());
        }
        unit_pres = Some(t);
      },
      "text" => qualifier = Some(mathrm(q_pres)),
      _ => qualifier = Some(q_pres),
    }
  }

  // Build unit name for meaning
  let unit_name = format!(
    "{}{}{}",
    if prefix_pres.is_some() {
      unit.prefix.as_ref().map(|p| p.name.as_str()).unwrap_or("")
    } else {
      ""
    },
    if unit_pres.is_some() {
      unit.unit.as_ref().map(|u| u.name.as_str()).unwrap_or("")
    } else {
      ""
    },
    match (&qualifier, unit.qualifier.as_ref()) {
      (Some(_), Some(q)) => format!("-{}", q.name),
      _ => String::new(),
    },
  );

  // Build presentation: \mathrm{prefix + unit}, each its Tokens (`six_parsed_presentation`): `\micro`'s
  // `\SIUnitSymbolMicro` stays a control sequence, µ (1410.8171 once printed `\SIUnitSymbolMicroK`).
  let mut pres_inner = Vec::new();
  pres_inner.extend(prefix_pres.unwrap_or_default());
  pres_inner.extend(unit_pres.unwrap_or_default());

  // \lx@unit{name}{\mathrm{presentation}}
  let mut result_tks = vec![T_CS!("\\lx@unit"), T_BEGIN!()];
  result_tks.extend(ExplodeText!(&unit_name));
  result_tks.push(T_END!());
  result_tks.push(T_BEGIN!());
  result_tks.push(T_CS!("\\mathrm"));
  result_tks.push(T_BEGIN!());
  result_tks.extend(pres_inner);
  result_tks.push(T_END!());
  result_tks.extend(qualifier.unwrap_or_default());
  result_tks.push(T_END!());

  let mut result = Tokens::new(result_tks);

  // Apply power
  if let Some(pp) = p {
    let mut tks = vec![T_CS!("\\lx@power"), T_BEGIN!()];
    tks.extend(result.unlist());
    tks.push(T_END!());
    tks.push(T_BEGIN!());
    tks.extend(pp.unlist());
    tks.push(T_END!());
    result = Tokens::new(tks);
  }

  if unit.cancel {
    let mut tks = vec![T_CS!("\\cancel"), T_BEGIN!()];
    tks.extend(result.unlist());
    tks.push(T_END!());
    result = Tokens::new(tks);
  }

  // Perl siunitx.sty.ltxml:1004-1005: `\highlight{colour}` colours the unit.
  if let Some(color) = unit.highlight_color.as_ref() {
    let mut tks = vec![T_BEGIN!(), T_CS!("\\color"), T_BEGIN!()];
    tks.extend(color.clone().unlist());
    tks.push(T_END!());
    tks.extend(result.unlist());
    tks.push(T_END!());
    result = Tokens::new(tks);
  }

  result
}

/// Format product of units
fn six_format_unitproduct(bracketed: bool, units: &[SixUnit]) -> Tokens {
  let formatted: Vec<Tokens> = units.iter().map(six_format_1unit).collect();
  let inter = six_get_op_sym(
    &[
      ("role", Tokenize!("MULOP")),
      ("meaning", Tokenize!("times")),
    ],
    six_pin!("inter-unit-product"),
  );
  six_format_infix(
    inter,
    if bracketed {
      Some(six_get_op_sym(
        &[("role", Tokenize!("OPEN"))],
        six_pin!("open-bracket"),
      ))
    } else {
      None
    },
    if bracketed {
      Some(six_get_op_sym(
        &[("role", Tokenize!("CLOSE"))],
        six_pin!("close-bracket"),
      ))
    } else {
      None
    },
    formatted,
  )
}

/// Format units handling per-mode
fn six_format_units(units: &[SixUnit]) -> Tokens {
  let permode = six_get_choice_sym(six_pin!("per-mode"));
  // Perl siunitx.sty.ltxml L1062-1063: `symbol-or-fraction` is resolved up
  // front to `fraction` in display math, `symbol` otherwise. Without this
  // remap it falls through to the "Unknown siunitx per-mode" catchall.
  // Witness 1811.06895 (`\sisetup{per-mode=symbol-or-fraction}`).
  // siunitx's `power` / `power-positive-first` (its DEFAULT since v3) are
  // what our `reciprocal` variants render — per-units as negative exponents,
  // in order (`six_format_1unit`); they fell to the catchall Error
  // (quantum-chemistry-bonn.sty:55; SHARED, Perl siunitx.sty.ltxml:1094).
  // Guard: `perfect_kernel_batch56::siunitx_per_mode_power_renders_reciprocal`.
  let permode = match permode.as_str() {
    "power" => "reciprocal".to_string(),
    "power-positive-first" => "reciprocal-positive-first".to_string(),
    _ => permode,
  };
  let permode = if permode == "symbol-or-fraction" {
    let is_display = lookup_font()
      .and_then(|f| f.mathstyle.as_ref().map(|ms| ms.as_ref() == "display"))
      .unwrap_or(false);
    if is_display {
      "fraction".to_string()
    } else {
      "symbol".to_string()
    }
  } else {
    permode
  };
  if permode == "reciprocal" || units.iter().all(|u| !u.per) {
    // Perl siunitx.sty.ltxml L1065-1066: each unit processed in order with
    // its own per (if any).
    return six_format_unitproduct(false, units);
  }

  // Perl L1068-1072: collect numerator & denominator units (positive vs
  // negative powers). The denominator units keep their `per` markers for
  // now — `reciprocal-positive-first` needs them intact.
  let mut numer_units: Vec<SixUnit> = Vec::with_capacity(units.len());
  let mut denom_units: Vec<SixUnit> = Vec::with_capacity(units.len());
  for u in units {
    if u.per {
      denom_units.push(u.clone());
    } else {
      numer_units.push(u.clone());
    }
  }

  if permode == "reciprocal-positive-first" {
    // Perl L1073-1074: re-ordered (numerators first, then denominators),
    // each per left as-is (markers NOT stripped).
    let mut all = numer_units;
    all.extend(denom_units);
    return six_format_unitproduct(false, &all);
  }

  // Perl L1075-1076: otherwise, remove the per markers from the
  // denominator units before formatting.
  for u in &mut denom_units {
    u.per = false;
  }

  if permode == "fraction" {
    // Perl L1077-1080
    let mut tks = vec![T_CS!("\\frac"), T_BEGIN!()];
    tks.extend(six_format_unitproduct(false, &numer_units).unlist());
    tks.push(T_END!());
    tks.push(T_BEGIN!());
    tks.extend(six_format_unitproduct(false, &denom_units).unlist());
    tks.push(T_END!());
    Tokens::new(tks)
  } else if permode == "repeated-symbol" {
    // Perl L1081-1085: the per-symbol (divide MULOP) prefixes EACH
    // denominator unit in turn — `numer / d1 / d2 / …` rather than
    // `numer / (d1·d2)`. Witness 1812.05943 (elsarticle,
    // `\sisetup{per-mode=repeated-symbol}`).
    let per_sym = six_get_op_sym(
      &[
        ("role", Tokenize!("MULOP")),
        ("meaning", Tokenize!("divide")),
      ],
      six_pin!("per-symbol"),
    );
    let mut result = six_format_unitproduct(false, &numer_units);
    for d in &denom_units {
      result = six_format_infix(per_sym.clone(), None, None, vec![
        result,
        six_format_1unit(d),
      ]);
    }
    result
  } else if permode == "symbol" {
    // Perl L1086-1093
    let bracket = denom_units.len() > 1 && six_get_bool_sym(six_pin!("bracket-unit-denominator"));
    let per_sym = six_get_op_sym(
      &[
        ("role", Tokenize!("MULOP")),
        ("meaning", Tokenize!("divide")),
      ],
      six_pin!("per-symbol"),
    );
    six_format_infix(per_sym, None, None, vec![
      six_format_unitproduct(false, &numer_units),
      six_format_unitproduct(bracket, &denom_units),
    ])
  } else {
    // Perl siunitx.sty.ltxml:1094 — Error('unexpected', $permode, undef,
    //   "Unknown siunitx per-mode $permode") for the catchall arm.
    // In Rust we still emit the structured error; defaulting back to
    // a flat unit product mirrors the Perl caller's recovery path.
    six_log_error!(
      "unexpected",
      permode,
      "Unknown siunitx per-mode {}",
      permode
    );
    six_format_unitproduct(false, units)
  }
}

/// Perl: six_parse_literalunits — parse literal (non-macro) unit expressions
fn six_parse_literalunits(expr: &Tokens) -> Tokens {
  let mut result = Vec::new();
  // siunitx.sty:6810-6813 reads a `^` or `_` of any catcode as the script it stands for (`\token_to_str:N ^` → `^`):
  // under breqn's mathstyle they are "other" in the body (breqn_sty.rs), and `\si{m^2}` still raises its unit.
  let mut iter = expr
    .unlist_ref()
    .iter()
    .map(|&t| match t.get_catcode() {
      Catcode::OTHER | Catcode::ACTIVE if t.text == pin!("^") => T_SUPER!(),
      Catcode::OTHER | Catcode::ACTIVE if t.text == pin!("_") => T_SUB!(),
      _ => t,
    })
    .peekable();

  while let Some(t) = iter.next() {
    let tc = t.get_catcode();
    if t.text == pin!(".") {
      result.extend(six_get_tokens_sym(six_pin!("inter-unit-product")).unlist());
    } else if tc == Catcode::SUPER {
      if let Some(next) = iter.peek() {
        if next.get_catcode() == Catcode::BEGIN {
          iter.next();
          let mut g = Vec::new();
          let mut level = 1;
          for t2 in iter.by_ref() {
            if t2.get_catcode() == Catcode::END {
              level -= 1;
              if level == 0 {
                break;
              }
            } else if t2.get_catcode() == Catcode::BEGIN {
              level += 1;
            }
            g.push(t2);
          }
          result.push(T_SUPER!());
          result.push(T_BEGIN!());
          result.extend(g);
          result.push(T_END!());
        } else {
          let next = iter.next().unwrap();
          result.push(T_SUPER!());
          result.push(T_BEGIN!());
          result.push(next);
          result.push(T_END!());
        }
      }
    } else if tc == Catcode::LETTER || tc == Catcode::OTHER {
      result.push(T_CS!("\\mathrm"));
      result.push(T_BEGIN!());
      result.push(t);
      result.push(T_END!());
    } else if tc == Catcode::BEGIN {
      // Perl L1119-1123: peel an explicit `{...}` group and emit it as-is,
      // WITHOUT re-walking its contents. Without this, the group's letters
      // would be re-wrapped in `\mathrm{}` even though they were already
      // wrapped by `six_resolve_unit_objects` (driver: `\mathrm{c}` from
      // `\centi` → `\mathrm{\mathrm{c}}` double-wrap).
      let mut g = Vec::new();
      let mut level = 1;
      for t2 in iter.by_ref() {
        if t2.get_catcode() == Catcode::END {
          level -= 1;
          if level == 0 {
            break;
          }
        } else if t2.get_catcode() == Catcode::BEGIN {
          level += 1;
        }
        g.push(t2);
      }
      result.push(T_BEGIN!());
      result.extend(g);
      result.push(T_END!());
    } else {
      result.push(t);
    }
  }

  Tokens::new(result)
}

/// Perl: six_process_units — top-level unit processing
/// Tries structured unit parsing first, falls back to literal parsing.
/// For mixed content (\pi . \mm . \mrad), resolves \lx@six@unitobject tokens
/// to their \mathrm{presentation} BEFORE falling to literalunits, while the
/// siunitx_macros mapping is still active.
///
/// The expansion's Fatal propagates (Perl siunitx.sty.ltxml:1132 has no `eval`): a unit that loops in TeX,
/// `\DeclareSIUnit{\lps}{\loopy}`, stops the reading. 2507.15382's `\DeclareSIUnit{\gbps}{G\acl{bit}/s}` looped only
/// in our emulation, from a full expansion of acro's protected `\acl` (fixed by SIUNITROBUST).
fn six_process_units(expr: &Tokens) -> Result<Tokens> {
  let expanded = do_expand_partially(expr.clone())?;
  if let Some(defns) = six_convert_units_from_tokens(&expanded)
    && !defns.is_empty()
  {
    let units = six_parse_units(defns);
    return Ok(six_format_units(&units));
  }
  // Fallback: resolve any \lx@six@unitobject tokens to their presentation
  // while the siunitx_macros mapping is still active, then parse as literal.
  let resolved = six_resolve_unit_objects(&expanded);
  Ok(six_parse_literalunits(&resolved))
}

/// Replace \lx@six@unitobject{name} tokens with \mathrm{presentation} tokens.
/// Must be called while siunitx_macros mapping is active (inside \SI{}{} processing).
///
/// A PRE-power (`\square`, `\cubic`, `\raiseto{n}`) raises the item that
/// FOLLOWS it, as siunitx's literal branch does: `\siunitx_declare_power:NNn`
/// gives the prefix form `\__siunitx_unit_literal_power:nn {n}` =
/// `#2 ^ {n}`, taking the next token (or braced group) as `#2`
/// (siunitx.sty:6633-6641, :6801; `\raiseto`, :6707-6709). Perl emits the
/// power in place, before its unit (`\mathrm{^{2}}\mathrm{m}`);
/// `\watt\per(\square\meter\kelvin)` is "W/(m² K)" in pdflatex. A power with
/// no item to raise — at the end, before a `}`, or before another pre-power —
/// stays where it was written.
fn six_resolve_unit_objects(tokens: &Tokens) -> Tokens {
  let mut result = Vec::new();
  let mut iter = tokens.unlist_ref().iter().copied().peekable();
  let mut had_substitution = false;
  // The power a pre-power object left for the next item.
  let mut pending_power: Option<Tokens> = None;
  // Push one item, raised by the pending pre-power if there is one.
  let push_item = |result: &mut Vec<Token>, pending: &mut Option<Tokens>, item: Vec<Token>| {
    match pending.take() {
      Some(power) => {
        result.push(T_BEGIN!());
        result.extend(item);
        result.push(T_END!());
        result.push(T_SUPER!());
        result.push(T_BEGIN!());
        result.extend(power.unlist());
        result.push(T_END!());
      },
      None => result.extend(item),
    }
  };
  // A pre-power with no item to raise, kept in place (Perl's rendering).
  let power_in_place = |result: &mut Vec<Token>, pending: &mut Option<Tokens>| {
    if let Some(power) = pending.take() {
      result.push(T_CS!("\\mathrm"));
      result.push(T_BEGIN!());
      result.push(T_SUPER!());
      result.push(T_BEGIN!());
      result.extend(power.unlist());
      result.push(T_END!());
      result.push(T_END!());
    }
  };
  // Pre-intern the two dispatch CS names so the per-token check is
  // u32 equality (not `t.to_string()` alloc + string compare).
  let unitobject_sym = pin!("\\lx@six@unitobject");
  let unitobject_arg_sym = pin!("\\lx@six@unitobject@arg");

  while let Some(t) = iter.next() {
    if t.text == unitobject_sym {
      if let Some(name) = read_brace_group_str(&mut iter) {
        if let Some(Stored::String(encoded)) = lookup_mapping_sym(pin!("siunitx_macros"), &name) {
          // Decode directly from the arena-borrowed &str — was
          // cloning via `.to_string()` into a temporary String.
          if let Some(defn) = decode_unit_defn_from_encoded_sym(&name, encoded) {
            if defn.unit_type == "prepower"
              && let Some(power) = defn.power.clone()
            {
              power_in_place(&mut result, &mut pending_power);
              pending_power = Some(power);
              had_substitution = true;
              continue;
            }
            let pres = defn.presentation;
            if !pres.is_empty() {
              // Mirror Perl L1216 (`siunitx.sty.ltxml`):
              //   `return Tokens(T_CS('\mathrm'), T_BEGIN, $pres, T_END);`
              // The `\mathrm{...}` wrapper is required so each unit becomes a
              // separate math atom; emitting raw presentation tokens leaves
              // prepower/postpower presentations like `^{3}` (from `\cubic`)
              // bare, which the math digester then sees as a second
              // superscript on the preceding atom (driver: 2304.12803).
              // The unit commands in it are units, as siunitx's literal path reads them (`six_literal_presentation`).
              let mut item = vec![T_CS!("\\mathrm"), T_BEGIN!()];
              item.extend(six_literal_presentation(&pres));
              item.push(T_END!());
              push_item(&mut result, &mut pending_power, item);
            }
            // A known object with an empty presentation (`\cancel`, a
            // style) prints nothing in the literal branch (siunitx.sty
            // :6698-6700; Perl `\mathrm{}`): `\per\cancel{c^2}` is "/c²"
            // (witness 2602.18218), not "/cancelc²".
            had_substitution = true;
            continue;
          }
        }
        // Fallback: emit name as raw text
        push_item(&mut result, &mut pending_power, ExplodeText!(&name));
        had_substitution = true;
      }
    } else if t.text == unitobject_arg_sym {
      if let Some(name) = read_brace_group_str(&mut iter)
        && let Some(arg) = read_brace_group_str(&mut iter)
        && let Some(Stored::String(encoded)) = lookup_mapping_sym(pin!("siunitx_macros"), &name)
        && let Some(defn) = decode_unit_defn_from_encoded_sym(&name, encoded)
      {
        if defn.unit_type == "prepower" {
          // Re-tokenized, as the symbolic path reads the argument.
          power_in_place(&mut result, &mut pending_power);
          pending_power = Some(Tokenize!(TeXString::assembled(arg)));
          had_substitution = true;
          continue;
        }
        let pres = defn.presentation;
        if !pres.is_empty() {
          // Perl L1223: `Tokens($pres, T_BEGIN, $data, T_END)` — the
          // presentation here takes the data as its argument (e.g.
          // `\tothe{2}` → `^{2}`). The presentation already supplies
          // its own grouping so we don't add a `\mathrm{...}` wrapper.
          let mut item = pres.unlist();
          item.push(T_BEGIN!());
          item.extend(ExplodeText!(&arg));
          item.push(T_END!());
          push_item(&mut result, &mut pending_power, item);
          had_substitution = true;
          continue;
        }
      }
    } else if pending_power.is_some() && t.get_catcode() == Catcode::SPACE {
      // `#2` of `\__siunitx_unit_literal_power:nn` skips spaces.
      result.push(t);
    } else if pending_power.is_some() && t.get_catcode() == Catcode::BEGIN {
      // A braced group is one `#2`; the unit objects inside it are resolved
      // like any others (`\square{\kilo\meter}` is km²).
      let mut inner = Vec::new();
      let mut level = 1;
      for t2 in iter.by_ref() {
        match t2.get_catcode() {
          Catcode::BEGIN => level += 1,
          Catcode::END => {
            level -= 1;
            if level == 0 {
              break;
            }
          },
          _ => {},
        }
        inner.push(t2);
      }
      let mut item = vec![T_BEGIN!()];
      item.extend(six_resolve_unit_objects(&Tokens::new(inner)).unlist());
      item.push(T_END!());
      push_item(&mut result, &mut pending_power, item);
    } else if pending_power.is_some() && t.get_catcode() == Catcode::END {
      power_in_place(&mut result, &mut pending_power);
      result.push(t);
    } else if pending_power.is_some() && matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER)
    {
      // A literal character is upright, as `six_parse_literalunits` sets
      // it; the raising braces would otherwise hide it from that pass.
      push_item(&mut result, &mut pending_power, vec![
        T_CS!("\\mathrm"),
        T_BEGIN!(),
        t,
        T_END!(),
      ]);
    } else {
      push_item(&mut result, &mut pending_power, vec![t]);
    }
  }
  power_in_place(&mut result, &mut pending_power);

  if had_substitution {
    Tokens::new(result)
  } else {
    tokens.clone() // No changes — return original
  }
}

/// Parse expanded tokens looking for \lx@six@unitobject{name} patterns
fn six_convert_units_from_tokens(tokens: &Tokens) -> Option<Vec<SixUnitDefn>> {
  let mut iter = tokens.unlist_ref().iter().copied().peekable();
  let mut defns = Vec::new();

  // Pre-intern the CS token names we dispatch on — avoid a per-iteration
  // `t.to_string()` String alloc (was called on every peeked token).
  let unitobject_sym = pin!("\\lx@six@unitobject");
  let unitobject_arg_sym = pin!("\\lx@six@unitobject@arg");
  let dot_sym = pin!(".");

  while let Some(t) = iter.peek() {
    if t.text == unitobject_sym {
      iter.next();
      // Read {name} group
      if let Some(name) = read_brace_group_str(&mut iter) {
        // Look up in siunitx_macros mapping
        if let Some(Stored::String(encoded)) = lookup_mapping_sym(pin!("siunitx_macros"), &name)
          && let Some(defn) = decode_unit_defn_from_encoded_sym(&name, encoded)
        {
          defns.push(defn);
        }
      }
    } else if t.text == unitobject_arg_sym {
      iter.next();
      if let Some(name) = read_brace_group_str(&mut iter)
        && let Some(arg) = read_brace_group_str(&mut iter)
        && let Some(Stored::String(encoded)) = lookup_mapping_sym(pin!("siunitx_macros"), &name)
        && let Some(mut defn) = decode_unit_defn_from_encoded_sym(&name, encoded)
      {
        // Apply arg to the appropriate field
        if defn.unit_type == "postpower" || defn.unit_type == "prepower" {
          defn.power = Some(Tokenize!(TeXString::assembled(arg.clone())));
        } else if defn.unit_type == "qualifier" {
          defn.presentation = Tokenize!(TeXString::assembled(arg.clone()));
        } else if name == "highlight" {
          // Perl siunitx.sty.ltxml:1373-1374: `\highlight`'s argument is its colour
          // (`arg => 'color'`).
          defn.color = Some(Tokenize!(TeXString::assembled(arg.clone())));
        }
        defns.push(defn);
      }
    } else if t.get_catcode() == Catcode::SPACE || t.text == dot_sym {
      iter.next(); // skip spaces and dots (unit product separators)
    } else {
      // Any other token makes the whole input LITERAL: Perl six_convertUnits
      // `else { return; }` (siunitx.sty.ltxml:903-927), as siunitx's own test
      // does (`\__siunitx_unit_if_symbolic:n`, siunitx.sty:6596-6613: symbolic
      // only when nothing but unit macros is left). Keeping the units read so
      // far and stopping here dropped the rest: `\watt\per(\square\meter
      // \kelvin)` came out "W^{-1}" at 0 errors (nomencl sample03.tex:13;
      // pdflatex "W/(m² K)"). Guard:
      // `package_leads_56::siunitx_mixed_unit_input_is_literal`.
      return None;
    }
  }

  Some(defns)
}

/// Read a brace-delimited group and return its string content
fn read_brace_group_str<I: Iterator<Item = Token>>(
  iter: &mut std::iter::Peekable<I>,
) -> Option<String> {
  if let Some(t) = iter.peek()
    && t.get_catcode() == Catcode::BEGIN
  {
    iter.next();
    let mut result = String::new();
    let mut level = 1;
    for t in iter.by_ref() {
      if t.get_catcode() == Catcode::END {
        level -= 1;
        if level == 0 {
          break;
        }
      } else if t.get_catcode() == Catcode::BEGIN {
        level += 1;
      }
      // `.with_str` borrows the arena entry directly — no per-token
      // String alloc (the prior `&t.to_string()` was ~30 ns/token).
      t.with_str(|s| result.push_str(s));
    }
    return Some(result);
  }
  None
}

// Cache of decoded SixUnitDefn "template" (everything except the
// caller-provided `name`) keyed by the encoded string's interned
// SymStr. Every \SI / \num / \si invocation re-decodes the same
// unit definitions (e.g. `\metre`, `\kilo`) for every usage — the
// raw decode allocates 3 Strings + 2 Token vectors each time.
// Caching by the encoded SymStr is automatically invalidation-safe:
// if a \DeclareSIUnit redefines `\metre`, the new encoded string
// interns to a different SymStr, so the old cache entry is simply
// never looked up again.
thread_local! {
  /// The units whose presentation `\lx@six@unitobject@collapsible` is expanding (innermost last).
  static COLLAPSING_UNITS: std::cell::RefCell<Vec<String>> =
    const { std::cell::RefCell::new(Vec::new()) };
  static UNIT_DEFN_CACHE: std::cell::RefCell<
    rustc_hash::FxHashMap<::latexml_core::common::arena::SymStr, SixUnitDefn>,
  > = std::cell::RefCell::new(rustc_hash::FxHashMap::default());
}

/// Clear siunitx's per-conversion thread-local caches so persistent workers
/// (`cortex_worker`, LSP) and `arena::reset()` never retain custom units or
/// stale `SymStr`s across conversions.
pub fn reset_conversion_caches() {
  COLLAPSING_UNITS.with(|c| c.borrow_mut().clear());
  UNIT_DEFN_CACHE.with(|c| c.borrow_mut().clear());
}

/// Decode a SixUnitDefn from "type|presentation|power|base" format.
/// Takes the already-interned `encoded_sym` so we can cache-lookup
/// without re-pinning. `name` is the caller's lookup key (not part of
/// the encoded value).
fn decode_unit_defn_from_encoded_sym(
  name: &str,
  encoded_sym: ::latexml_core::common::arena::SymStr,
) -> Option<SixUnitDefn> {
  // Fast path: cache hit by the encoded string's SymStr.
  // The declaration's Tokens, where it kept them (`assign_unit_mapping`), stand for the encoded text.
  let declared = match lookup_mapping_sym(pin!("siunitx_presentations"), name) {
    Some(Stored::Tokens(tokens)) => Some(tokens),
    _ => None,
  };
  if let Some(cached) = UNIT_DEFN_CACHE.with(|c| c.borrow().get(&encoded_sym).cloned()) {
    let mut defn = cached;
    defn.name = name.to_string();
    if let Some(tokens) = declared {
      defn.presentation = tokens;
    }
    return Some(defn);
  }

  let defn = ::latexml_core::common::arena::with(encoded_sym, |encoded| {
    let parts: Vec<&str> = encoded.splitn(4, '|').collect();
    if parts.is_empty() {
      return None;
    }
    Some(SixUnitDefn {
      name:         name.to_string(),
      unit_type:    parts[0].to_string(),
      presentation: Tokenize!(TeXString::assembled(
        parts.get(1).unwrap_or(&"").to_string()
      )),
      power:        parts.get(2).and_then(|p| {
        if p.is_empty() {
          None
        } else {
          Some(Tokenize!(TeXString::assembled(p.to_string())))
        }
      }),
      base:         parts.get(3).and_then(|b| b.parse().ok()),
      arg:          None,
      color:        None,
    })
  })?;
  UNIT_DEFN_CACHE.with(|c| c.borrow_mut().insert(encoded_sym, defn.clone()));
  let mut defn = defn;
  if let Some(tokens) = declared {
    defn.presentation = tokens;
  }
  Some(defn)
}

/// Each declared unit, prefix, qualifier and power name (`register_unit_macro_name`).
fn for_each_unit_macro_name(mut f: impl FnMut(&str)) {
  // with_value avoids the Stored::String envelope clone; we only need
  // the inner SymStr stringified for iteration.
  let names_str = with_value("siunitx_macro_names", |v| match v {
    Some(Stored::String(s)) => with(*s, |s| s.to_string()),
    _ => String::new(),
  });
  for name in names_str.split(',').filter(|name| !name.is_empty()) {
    f(name);
  }
}

/// Perl: six_enableUnitMacros — let each unit CS point to its lx@six@ implementation
fn six_enable_unit_macros(overwrite: bool) {
  // siunitx's own symbolic commands: SIunits has none, so beside it they are the document's (`\newcommand\cancel`)
  let siunits_alone = for_siunits_alone();
  for_each_unit_macro_name(|name| {
    if siunits_alone && matches!(name, "cancel" | "highlight" | "of" | "raiseto" | "tothe") {
      return;
    }
    let cs = T_CS!(&format!("\\{name}"));
    let impl_cs = T_CS!(&format!("\\lx@six@{name}"));
    if overwrite || !has_meaning(&cs) {
      let_i(&cs, &impl_cs, None);
    }
  });
}

/// The `s` column's cell, read with expansion (`read_si_cell`, Perl's `XUntil`) while each unit command still undefined
/// is `\relax`: the cell's unit names are mapped in afterwards, where the expanding read would take an undefined one for
/// an error. siunitx's own commands are `\protected` by then (`six_command_create`) and pass through; this covers the
/// version-1 units declared beside them, which stay undefined outside the read.
fn read_si_unit_cell() -> Result<Tokens> {
  push_frame();
  for_each_unit_macro_name(|name| {
    let cs = T_CS!(&format!("\\{name}"));
    if !has_meaning(&cs) {
      let_i(&cs, &T_CS!("\\relax"), None);
    }
  });
  let cell = read_si_cell();
  pop_frame()?;
  cell
}

/// Register a unit macro name for six_enableUnitMacros, and for `six_command_create` unless it is one of the
/// version-1 units this binding declares beside siunitx's own (`lx@six@surplus@units`).
fn register_unit_macro_name(name: &str) {
  append_name_list("siunitx_macro_names", name);
  if !lookup_bool("lx@six@surplus@units") {
    append_name_list("siunitx_command_names", name);
  }
}

/// Record a declared unit, prefix, power or qualifier: its encoded string, and its presentation as the declaration read
/// it, Tokens, as Perl keeps it (siunitx.sty.ltxml:1347-1349). The string's copy, read again under the document's
/// catcodes, took a package's `@` command for `\@` and letters: hepunits' `\eVc{\@eVoverc}` (hepunits.sty:112-120)
/// printed "GeVoverc" (2211.02491).
fn assign_unit_mapping(name: &str, encoded: String, presentation: Option<&Tokens>) {
  assign_mapping("siunitx_macros", name, Some(Stored::from(encoded)));
  assign_mapping(
    "siunitx_presentations",
    name,
    presentation.map(|p| Stored::Tokens(p.clone())),
  );
}

/// The presentation of the declared unit `name` (encoded as `encoded`): its declaration's Tokens, or, for a builtin
/// declared by its encoding alone, the encoding's text.
fn unit_presentation_tokens(name: &str, encoded: &str) -> Tokens {
  match lookup_mapping_sym(pin!("siunitx_presentations"), name) {
    Some(Stored::Tokens(tokens)) => tokens,
    _ => Tokenize!(TeXString::assembled(
      encoded.split('|').nth(1).unwrap_or("").to_string()
    )),
  }
}

/// Is siunitx loaded as its v2 release (`release_requested`)?
fn six_v2() -> bool { lookup_bool("lx@six@v2") }

fn append_name_list(key: &str, name: &str) {
  let existing = with_value(key, |v| v.map(|s| s.to_string()).unwrap_or_default());
  let new = if existing.is_empty() {
    name.to_string()
  } else {
    format!("{existing},{name}")
  };
  assign_value(key, Stored::from(new), None);
}

/// siunitx.sty:8369-8378 `\siunitx_command_create:` (`\AtBeginDocument`): each unit, prefix, power and qualifier
/// siunitx declared whose command the document leaves free (`\cs_if_free:N`, LaTeX's `\@ifundefined`) becomes
/// `\protected` and means `\ERROR` — an error where it is used outside a unit argument, and a protected macro to an
/// alignment's look-ahead and an expanding read (an `s` column's cell). The version-1 units declared here beside
/// siunitx's own stay undefined: `\tikzmath{\yb = .6;}` assigns a variable (2409.01115). None where the SIunits binding
/// loaded siunitx for its machinery (`lx@six@no@command@create`, siunits_sty.rs).
fn six_command_create() -> Result<()> {
  if lookup_bool("lx@six@no@command@create") {
    return Ok(());
  }
  let names = with_value("siunitx_command_names", |v| {
    v.map(|s| s.to_string()).unwrap_or_default()
  });
  let relax = T_CS!("\\relax");
  for name in names.split(',').filter(|name| !name.is_empty()) {
    let cs = T_CS!(&format!("\\{name}"));
    if has_meaning(&cs) && !x_equals(&cs, &relax) {
      // the binding's own outside-a-unit `\per`, `\of`, … stands where siunitx leaves the command free
      if x_equals(&cs, &T_CS!(&format!("\\lx@six@outside@{name}"))) {
        assign_mapping("siunitx_free_units", name, Some(true));
      }
      continue;
    }
    let mut error = Expandable::new(
      cs,
      None,
      Some(ExpansionBody::Tokens(Tokens!(T_CS!("\\ERROR")))),
      None,
    )?;
    error.is_protected = true;
    install_definition(error, None);
    // a unit command `six_parsed_presentation` resolves
    assign_mapping("siunitx_free_units", name, Some(true));
  }
  Ok(())
}

/// Whether SIunits' binding read the machinery and no request of siunitx's own followed ([`complete_machinery`]).
fn for_siunits_alone() -> bool {
  lookup_bool("lx@six@no@command@create") && !package_loaded("siunitx")
}

/// siunitx leaves its symbolic unit commands `\per`, `\of`, `\highlight`, `\tothe`, `\raiseto` undefined in the
/// preamble and makes each one still free (`\cs_if_free:N`) `\ERROR` at `\begin{document}` (siunitx.sty:8369-8378,
/// siunitx-v2.sty:4264-4268, :7632-7633), so a preamble `\newcommand\per` is the document's everywhere. A free one
/// gets the binding's meaning outside a unit (content first) and counts as free in a v3 unit body
/// (`six_command_create`).
fn six_symbolic_create() {
  let relax = T_CS!("\\relax");
  for name in ["highlight", "of", "tothe", "raiseto", "per"] {
    let cs = T_CS!(&format!("\\{name}"));
    if !has_meaning(&cs) || x_equals(&cs, &relax) {
      let_i(&cs, &T_CS!(&format!("\\lx@six@outside@{name}")), None);
    }
  }
}

/// Define a macro dynamically (CS, no params, expansion tokens)
fn define_macro_simple(cs: Token, expansion: Tokens) -> Result<()> {
  let def = Expandable::new(cs, None, Some(ExpansionBody::Tokens(expansion)), None)?;
  install_definition(def, None);
  Ok(())
}

/// Resolve unit presentation: each control sequence that is a declared unit is replaced by its own presentation,
/// resolved in turn. E.g., \DeclareSIUnit \metre { \meter } → resolve \meter → "m".
fn resolve_unit_presentation(pres: &Tokens) -> Tokens {
  resolve_unit_presentation_within(pres, &mut Vec::new(), false)
}

/// [`resolve_unit_presentation`] inside the units being resolved (`within`); a character code (tex.web §442) and a unit
/// inside its own body stay as written (atlaspackage.sty:225-227 recursed until the stack overflowed; 2504.05919).
/// `after_group`: a v3 unit body typeset after its unit group, where a unit command the document defined is its own
/// (OXIDIZED_DESIGN_DIVERGENCES #1325).
fn resolve_unit_presentation_within(
  pres: &Tokens,
  within: &mut Vec<String>,
  after_group: bool,
) -> Tokens {
  let mut result = Vec::new();
  let mut after_backquote = false;
  for &tok in pres.unlist_ref() {
    let char_code = std::mem::replace(
      &mut after_backquote,
      tok.get_catcode() == Catcode::OTHER && tok.text == pin!("`"),
    );
    if tok.get_catcode() == Catcode::CS && !char_code {
      let cs_name = tok.to_string();
      let unit_name = cs_name.trim_start_matches('\\');
      // one the document left free is kept as its unit, with no Error: pdflatex's Error needs siunitx's symbolic
      // test on the body as written and nested unit arguments skipped (row SIUNITFREEUNITERR; 2305.00635, 2510.24199)
      let defined =
        after_group && lookup_mapping_sym(pin!("siunitx_free_units"), unit_name).is_none();
      if !within.iter().any(|name| name == unit_name)
        && !defined
        && let Some(Stored::String(encoded)) = lookup_mapping_sym(pin!("siunitx_macros"), unit_name)
      {
        let sub = with(encoded, |encoded| {
          unit_presentation_tokens(unit_name, encoded)
        });
        within.push(unit_name.to_string());
        result.extend(resolve_unit_presentation_within(&sub, within, false).unlist());
        within.pop();
        continue;
      }
    }
    result.push(tok);
  }
  Tokens::new(result)
}

/// The presentation of `unit` as siunitx's parsed path typesets it ([`six_format_1unit`]); its body is not only units
/// (the collapse declined). v3 stores such a body as written and typesets it after the unit group
/// (siunitx.sty:6668-6676 `\__siunitx_unit_parse_unit:Nn`, :6768-6799), where a unit command means what the document
/// gives it: pdflatex errs on `\DeclareSIUnit\cmw{\centi\metre\,\ce{H2O}}` and drops "cm" (2003.10405); here the
/// unit is kept, with no Error (row SIUNITFREEUNITERR). v2 typesets with every unit command let to its literal
/// (siunitx-v2.sty:4839-4840, :4864-4865): "cm H2O", 0 errors.
fn six_parsed_presentation(unit: &SixUnitDefn) -> Vec<Token> {
  if six_v2() {
    six_literal_presentation(&unit.presentation)
  } else {
    resolve_unit_presentation_within(&unit.presentation, &mut Vec::new(), true).unlist()
  }
}

/// A presentation as siunitx's literal path typesets it: each unit command in it is its literal, as v3's
/// `\protected@edef` with the units mapped reads it (siunitx.sty:6771-6772, :6805-6836) and v2's lets (above). Under
/// v2 a unit command reached through another command is a unit too (`\lx@six@literal@units`): hepunits'
/// `\eVc{\@eVoverc}`, whose `\@eVoverc` uses `\eV` (hepunits.sty:112-120), is "GeV/c" (2211.02491).
fn six_literal_presentation(pres: &Tokens) -> Vec<Token> {
  let resolved = resolve_unit_presentation(pres).unlist();
  let reached = if six_v2() {
    six_units_reached(&resolved)
  } else {
    Some(Vec::new())
  };
  if reached.as_ref().is_some_and(Vec::is_empty) {
    return resolved;
  }
  let mut scoped = vec![
    T_CS!("\\begingroup"),
    T_CS!("\\lx@six@literal@units"),
    T_BEGIN!(),
  ];
  // `*`: every unit
  scoped.extend(Explode!(
    &reached.map_or_else(|| "*".to_string(), |names| names.join(","))
  ));
  scoped.push(T_END!());
  scoped.extend(resolved);
  scoped.push(T_CS!("\\endgroup"));
  scoped
}

/// The unit commands that the commands left in a v2 unit's presentation reach through their macro bodies and argument
/// defaults, and the units those reach in turn: `\lx@six@literal@units` lets only these (letting every unit cost 4.9 %
/// on 406 `\micro` uses); `None`, every unit, past a macro whose body is code.
fn six_units_reached(tokens: &[Token]) -> Option<Vec<String>> {
  // the control sequences of `list`, but a character code's (tex.web §442)
  fn commands(list: &[Token], pending: &mut Vec<Token>) {
    let backquote = |t: &Token| t.get_catcode() == Catcode::OTHER && t.text == pin!("`");
    let mut after_backquote = false;
    for tok in list {
      if tok.get_catcode() == Catcode::CS && !after_backquote {
        pending.push(*tok);
      }
      after_backquote = backquote(tok);
    }
  }
  let mut reached = Vec::new();
  let mut seen: Vec<Token> = Vec::new();
  let mut pending: Vec<Token> = Vec::new();
  commands(tokens, &mut pending);
  while let Some(tok) = pending.pop() {
    if seen.contains(&tok) {
      continue;
    }
    if seen.len() > 256 {
      return None;
    }
    seen.push(tok);
    let name = tok.to_string();
    let name = name.trim_start_matches('\\');
    if let Some(Stored::String(encoded)) = lookup_mapping_sym(pin!("siunitx_macros"), name) {
      reached.push(name.to_string());
      let presentation = with(encoded, |encoded| unit_presentation_tokens(name, encoded));
      commands(presentation.unlist_ref(), &mut pending);
    } else if let Some(Stored::Expandable(defn)) = lookup_meaning(&tok) {
      match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => commands(body.unlist_ref(), &mut pending),
        Some(ExpansionBody::Closure(_)) => return None,
        None => {},
      }
      for parameter in defn
        .get_parameters()
        .map_or(&[][..], |p| p.get_parameters())
      {
        for default in &parameter.extra {
          commands(default.unlist_ref(), &mut pending);
        }
      }
    }
  }
  Some(reached)
}

/// Build expansion tokens: \lx@six@unitobject{name}
/// Using T_CS! to avoid catcode issues with @ in the CS name.
fn make_unitobject_expansion(name: &str) -> Tokens {
  let mut tks = vec![T_CS!("\\lx@six@unitobject"), T_BEGIN!()];
  tks.extend(ExplodeText!(name));
  tks.push(T_END!());
  Tokens::new(tks)
}

/// Shared body of `\DeclareSIPrePower` / `\DeclareSIPostPower` (Perl L1283-1305),
/// and hence of v3's `\DeclareSIPower`, which declares one of each.
/// `kind` is `prepower` (applies before the unit, `\square\metre`) or `postpower`
/// (after it, `\metre\squared`).
fn declare_si_power(cs: &Token, power: &Tokens, kind: &str) -> Result<()> {
  let name = cs.to_string().trim_start_matches('\\').to_string();
  let encoded = format!("{kind}|^{{{power}}}|{power}");
  assign_unit_mapping(&name, encoded, None);
  register_unit_macro_name(&name);

  define_macro_simple(
    T_CS!(&format!("\\lx@six@{name}")),
    make_unitobject_expansion(&name),
  )?;
  // The command itself is left alone: siunitx's unit commands mean something only inside a unit argument
  // (`six_enable_unit_macros`); see `\DeclareSIUnit`.
  Ok(())
}

/// Build expansion tokens: \lx@six@unitobject@collapsible{name}{presentation}
/// Perl L1227-1249: If presentation expands to more \lx@six@unitobject tokens,
/// pass them through (alias collapsing, e.g. \metre → \meter).
/// Otherwise fall back to \lx@six@unitobject{name}.
///
/// The presentation MUST be passed as Tokens (preserving CS catcodes), not
/// stringified-then-re-exploded — `ExplodeText!` would turn `\meter` into
/// the six character tokens `\`, `m`, `e`, `t`, `e`, `r` and silently break
/// the alias chain. Perl's `DefMacroI` re-tokenizes its body string with
/// current catcodes and produces a real CS token, so the Rust port must
/// pass real CS tokens through.
fn make_collapsible_expansion(name: &str, presentation: &Tokens) -> Tokens {
  let mut tks = vec![T_CS!("\\lx@six@unitobject@collapsible"), T_BEGIN!()];
  tks.extend(ExplodeText!(name));
  tks.push(T_END!());
  tks.push(T_BEGIN!());
  tks.extend(presentation.unlist_ref().iter().copied());
  tks.push(T_END!());
  Tokens::new(tks)
}

/// The packages siunitx loads beside expl3 and amstext, which SIunits' machinery does without (SIunits.sty:173).
#[rustfmt::skip]
fn load_packages(v2_release: bool) -> Result<()> {
  // siunitx-v2.sty:17, whose `g` argument type a document's `\NewDocumentCommand{\Section}{mg}` uses (2109.02367).
  if v2_release {
    RequirePackage!("xparse");
  }
  RequirePackage!("xcolor");
  RequirePackage!("array");
  // siunitx's unit parser accepts `\cancel{<unit>}` as a "style"
  // (registered as a builtin below), and the formatter at
  // `six_format_1unit` emits `\cancel{...}` in the output token stream.
  // Auto-load the cancel binding so papers that use the unit-cancel
  // style without explicitly `\usepackage{cancel}`'ing it still
  // convert. (TL siunitx registers its own internal `\cancel` for the
  // same reason: `\__siunitx_unit_set_symbolic:Npnn \cancel { ... }`.)
  // Witness: arXiv:2602.18218 `\SI{1}{\milli\electronvolt\per\cancel{c^2}}`.
  RequirePackage!("cancel");
  // siunitx.sty:5014-5016 `\file_if_exist:nT { translations.sty }
  // { \RequirePackage { translations } … }` — translations.sty:36 pulls in
  // etoolbox, which is how a class that loads siunitx early gets
  // `\AtEndPreamble` (neoschool.cls:1123; was `undefined:\AtEndPreamble`,
  // Perl 0). Guard: `perfect_kernel_batch53::siunitx_loads_translations`.
  RequirePackage!("translations");
  Ok(())
}

/// siunitx's table columns `S` and `s`.
#[rustfmt::skip]
fn declare_columns(v2_release: bool) -> Result<()> {
  // siunitx.sty:9322-9330 (v3) warns at begin-document whenever `\NC@find@S` exists, so an `S` some package or the
  // document declared BEFORE siunitx loaded is overwritten with the warning too; our load-time `DefColumnType`
  // replaces it silently, so whether one was there is noted here.
  let column_s_predeclared = is_defined("\\NC@rewrite@S");
  // v3 has no `s` column, so an `s` declared before siunitx loaded stays the document's too (`\newcolumntype{s}{l}`
  // before `\usepackage{siunitx}`: pdflatex sets the cell as text); the Perl-era load-time `s` is declared only where
  // none exists, or under the `[=v2]` rollback, which re-creates it.
  let keep_document_s = !v2_release && is_defined("\\NC@rewrite@s");
  // Perl L1379-1399: `S` → number parse, lowercase `s` → unit parse.
  DefColumnType!("S Optional", sub[args] {
    add_si_column(args.first().cloned().and_then(ArgWrap::owned_tokens), "\\lx@SI@column@parse");
  });
  if !keep_document_s {
    DefColumnType!("s Optional", sub[args] {
      add_si_column(args.first().cloned().and_then(ArgWrap::owned_tokens), "\\lx@si@column@parse");
    });
  }
  // siunitx owns its column letters at begin-document, declared at load only here (Perl siunitx.sty.ltxml
  // :1379-1399), so a column package loaded after siunitx (cellspace.sty:174-177 `S`, its default `column=S`) kept
  // the letter, which in LaTeX it loses to siunitx — 2410.09116's `{llSS}` tables, 74 errors. The load-time
  // definitions are kept and the release's own begin-document declarations reinstate them:
  // * v3 (siunitx.sty:9364-9373) maps only `\l__siunitx_column_type_tl` (`table-column-type`, default `S`, :9101)
  //   through `\__siunitx_declare_column:Nnn` (:9322-9330), which warns "Tabular column type "S" overwritten with
  //   siunitx definition." when another `S` exists — declared after siunitx or before it. v3 has no `s` column, so
  //   a document's own `\newcolumntype{s}` (tabularx's `>{\hsize=.5\hsize}X` idiom), declared after siunitx or
  //   before it, stays the document's.
  // * the `[=v2]` rollback (siunitx.sty:37-39, siunitx-v2.sty:5624-5625 `\__siunitx_table_rewrite_create:N`)
  //   re-creates `s` and `S`, without a warning of its own (array.sty:345 warns "Column s is already defined" for
  //   its `\newcolumntype`, which our `\newcolumntype` never does). Not ported: v2's cellspace special case
  //   (siunitx-v2.sty:5559-5588), which moves cellspace's column to `C` with the warning "Column type for cellspace
  //   package moved to 'C'."
  // `table-column-type` is not a key here. KNOWN_PERL_ERRORS #781. Guards:
  // `perfect_kernel_batch68f::siunitx_column_wins_over_a_later_cellspace_column`,
  // `…::siunitx_v3_leaves_a_document_s_column_alone`, `…::siunitx_v3_warns_over_a_column_declared_before_it`,
  // `…::siunitx_v2_rollback_reinstates_both_columns_silently`, `…::siunitx_v3_keeps_an_s_column_declared_before_it`.
  RawTeX!(r##"\let\lx@six@column@S\NC@rewrite@S
\let\lx@six@column@s\NC@rewrite@s
\def\lx@six@restore@column#1{%
  \expandafter\let\csname NC@rewrite@#1\expandafter\endcsname\csname lx@six@column@#1\endcsname}
\def\lx@six@column@overwritten#1{%
  \PackageWarningNoLine{siunitx}{Tabular column type "#1" overwritten with siunitx definition.}}
\def\lx@six@redeclare@column#1{%
  \expandafter\ifx\csname NC@rewrite@#1\expandafter\endcsname\csname lx@six@column@#1\endcsname\else
    \lx@six@restore@column#1\lx@six@column@overwritten#1%
  \fi}"##);
  if v2_release {
    RawTeX!(r"\AtBeginDocument{\lx@six@restore@column s\lx@six@restore@column S}");
  } else if column_s_predeclared {
    RawTeX!(r"\AtBeginDocument{\lx@six@restore@column S\lx@six@column@overwritten S}");
  } else {
    RawTeX!(r"\AtBeginDocument{\lx@six@redeclare@column S}");
  }
  Ok(())
}

/// siunitx's own user commands (siunitx.sty:9116-9703), which a document with SIunits alone is free to define
/// (1904.02005: aastex62.cls:1730 `\tablenum`).
const USER_COMMANDS: &[&str] = &[
  "ang",
  "num",
  "numlist",
  "numproduct",
  "numrange",
  "complexnum",
  "complexqty",
  "qty",
  "qtylist",
  "qtyproduct",
  "qtyrange",
  "si",
  "SI",
  "SIlist",
  "SIrange",
  "sisetup",
  "tablenum",
  "DeclareSIUnit",
  "DeclareSIPrefix",
  "DeclareSIPrePower",
  "DeclareSIPostPower",
  "DeclareSIPower",
  "DeclareSIQualifier",
  "DeclareBinaryPrefix",
  "SendSettingsToPgf",
];

/// Perl siunitx.sty.ltxml L112-115: the options given to siunitx (`opt@siunitx.sty`:
/// `\usepackage[alsoload=synchem, …]{siunitx}`) digested as `\sisetup{…}`, by the command `sisetup`.
#[rustfmt::skip]
fn digest_package_options(sisetup: Token) -> Result<()> {
  let pkg_opts: Vec<String> = match lookup_value("opt@siunitx.sty") {
    Some(Stored::VecDequeStored(vdq)) => vdq.iter().filter_map(|item| match item {
      Stored::String(s) => Some(with(*s, |s| s.to_string())),
      _ => None,
    }).collect(),
    Some(Stored::Strings(rc)) => rc.iter().map(|s| with(*s, |s| s.to_string())).collect(),
    _ => Vec::new(),
  };
  if !pkg_opts.is_empty() {
    let mut setup = vec![sisetup, T_BEGIN!()];
    setup.extend(Tokenize!(TeXString::assembled(pkg_opts.join(","))).unlist());
    setup.push(T_END!());
    Digest!(Tokens::new(setup))?;
  }
  Ok(())
}

/// The machinery for numbers and units alone, for SIunits' binding, which loads no siunitx: no package, no column,
/// and the user commands under `\lx@six@own@<name>`, each public name meaning what it did before.
pub(super) fn load_machinery() -> Result<()> {
  assign_value("lx@six@no@command@create", true, Some(Scope::Global));
  for name in USER_COMMANDS {
    let_i(
      &T_CS!(&format!("\\lx@six@before@{name}")),
      &T_CS!(&format!("\\{name}")),
      Some(Scope::Global),
    );
  }
  load_definitions()?;
  for name in USER_COMMANDS {
    let public = T_CS!(&format!("\\{name}"));
    let_i(
      &T_CS!(&format!("\\lx@six@own@{name}")),
      &public,
      Some(Scope::Global),
    );
    let_i(
      &public,
      &T_CS!(&format!("\\lx@six@before@{name}")),
      Some(Scope::Global),
    );
  }
  Ok(())
}

/// siunitx's own request after SIunits' (1605.04692): what [`load_machinery`] left out. TeX errs there
/// (`incompatible-package`, siunitx.sty:52-71) and reads siunitx on.
pub(super) fn complete_machinery() -> Result<()> {
  let v2_release = release_requested();
  assign_value("lx@six@v2", v2_release, Some(Scope::Global));
  load_packages(v2_release)?;
  let relax = T_CS!("\\relax");
  for name in USER_COMMANDS {
    let public = T_CS!(&format!("\\{name}"));
    if !has_meaning(&public) || x_equals(&public, &relax) {
      let_i(
        &public,
        &T_CS!(&format!("\\lx@six@own@{name}")),
        Some(Scope::Global),
      );
    }
  }
  declare_columns(v2_release)?;
  // siunitx.sty:9115 reads its options at the load, so a later `\sisetup` wins and a document's own is not called
  digest_package_options(T_CS!("\\lx@six@own@sisetup"))
}

//======================================================================
// LoadDefinitions! block
//======================================================================

#[rustfmt::skip]
LoadDefinitions!({
  // For SIunits alone (`load_machinery`): no packages, no columns; the release request on record is SIunits' own.
  let machinery = lookup_bool("lx@six@no@command@create");
  // Read before the loads below: a `\RequirePackage` in them records its own (empty) release request.
  let v2_release = !machinery && release_requested();
  assign_value("lx@six@v2", v2_release, Some(Scope::Global));
  // (a kernel that holds expl3 is enough for the machinery: latex.ltx records no expl3 package)
  if !machinery || !has_meaning(&T_CS!("\\tex_let:D")) {
    RequirePackage!("expl3");
  }
  RequirePackage!("amstext");
  if !machinery {
    load_packages(v2_release)?;
  }

  //======================================================================
  // Boolean SIX options. Perl siunitx.sty.ltxml L38-54:
  //   foreach my $key (qw(...)) { DefKeyVal('SIX', $key, '', 'true'); }
  // Without these registrations, the keyvals lookup during `\sisetup{...}`
  // / `\SI[opts]{...}{...}` falls through to the unknown-key path and
  // emits "Encountered unknown KeyVals key" (Warn-level after `21e730e71e`).
  for key in [
    "version-1-compatibility", "abbreviations", "binary-units",
    "free-standing-units", "overwrite-functions",
    "bracket-numbers", "detect-family", "detect-italic", "detect-mode",
    "detect-shape", "detect-weight", "multi-part-units", "parse-numbers",
    "parse-units", "product-units",
    "copy-complex-root", "copy-decimal-marker",
    "bracket-negative-numbers",
    "separate-uncertainty", "tight-spacing",
    "retain-explicit-plus", "add-decimal-zero", "add-integer-zero",
    "retain-unity-mantissa", "retain-zero-exponent",
    "omit-uncertainty",
    "add-arc-degree-zero", "add-arc-minute-zero", "add-arc-second-zero",
    "angle-symbol-over-decimal",
    "sticky-per", "prefixes-as-symbols",
    // siunitx-v2.sty:393-437: the two meta choices that set the five `detect-*` keys above at once; in v3 all seven
    // set the font keys (`six_detect_meta`). Missing from Perl's list (an Info there, a Warn here):
    // `\sisetup{detect-all}` warned in 34 papers of arXiv 2605 (2605.00471) and 2 of 2606.
    "detect-all", "detect-none",
  ] {
    DefKeyVal!("SIX", key, "", "true");
  }
  // Non-boolean SIX options that siunitx initializes via the
  // `\sisetup{...}` defaults block below (L2495-L2540 in this file).
  // Perl leaves these unregistered (Info-level pass-through under
  // KeyVals.pm:97). Rust would otherwise emit ~30 Warn entries per
  // siunitx-using paper after `21e730e71e`'s Info→Warn promotion —
  // pure noise from siunitx-internal initialization, not user typos.
  // Rust-only divergence: register the keys siunitx uses so the Warn
  // level is reserved for genuinely unknown keys (typos, version drift).
  for key in [
    "input-product", "input-quotient", "input-close-uncertainty",
    "input-complex-roots", "input-comparators", "input-decimal-markers",
    "input-digits", "input-exponent-markers", "input-open-uncertainty",
    "input-protect-tokens", "input-signs", "input-symbols",
    "input-uncertainty-signs",
    "close-bracket", "open-bracket", "complex-root-position",
    "exponent-base", "exponent-product",
    "group-digits", "group-minimum-digits", "group-separator",
    "output-close-uncertainty", "output-complex-root",
    "output-decimal-marker", "output-open-uncertainty",
    "output-product", "output-quotient",
    "fraction-function", "quotient-mode", "per-mode", "per-symbol",
    "qualifier-mode", "bracket-unit-denominator",
    "inter-unit-product", "number-unit-product", "number-angle-product",
    "list-final-separator", "list-pair-separator", "list-separator",
    "list-units", "range-phrase", "range-units",
    "arc-separator", "alsoload", "color",
    // siunitx 2.x rounding / formatting / table-figure / scientific
    // options exercised by `tests/complex/si.tex`.
    "round-mode", "round-precision", "round-half", "round-minimum",
    "round-integer-to-decimal",
    "scientific-notation", "fixed-exponent", "exponent-to-prefix",
    "explicit-sign", "literal-superscript-as-power",
    "minimum-integer-digits", "group-four-digits", "negative-color",
    "output-exponent-marker", "power-font",
    "qualifier-phrase", "uncertainty-separator",
    "table-figures-decimal", "table-figures-exponent",
    "table-figures-integer", "table-format",
    "table-number-alignment",
    "table-space-text-post", "table-space-text-pre",
    // The rest of Perl's `\sisetup` defaults block (L1493-1632), mirrored
    // verbatim below. Perl sets these without registering them; we register
    // so our own defaults pass — and any document that sets them — is quiet.
    "math-rm", "math-sf", "math-tt", "mode", "number-mode", "unit-mode",
    "text-rm", "text-sf", "text-tt",
    "forbid-literal-units", "multi-part-units",
    "table-unit-alignment", "table-align-comparator", "table-align-exponent",
    "table-align-text-pre", "table-align-text-post", "table-align-uncertainty",
    "table-omit-exponent", "table-parse-only", "table-text-alignment",
    "redefine-symbols",
    "math-angstrom", "math-arcminute", "math-arcsecond", "math-celsius",
    "math-degree", "math-micro", "math-ohm",
    "text-angstrom", "text-arcminute", "text-arcsecond", "text-celsius",
    "text-degree", "text-micro", "text-ohm",
    "detect-family", "detect-italic", "detect-mode", "detect-shape",
    "detect-weight", "number-angle-separator",
    // siunitx v3-only spellings with no v2 equivalent to route them to. They
    // select fonts/families that LaTeXML models structurally rather than
    // visually, so they are accepted and ignored — but accepting them keeps
    // Warn meaningful. Witness 2606.13010 `\sisetup{reset-text-family,
    // unit-font-command}`.
    "reset-text-family", "unit-font-command",
    // siunitx.sty:5095-5114, the rest of v3's font-matching keys (`\l__siunitx_
    // print_*`; the series, family and shape ones read by `six_number_font_flags`),
    // and :931 `round-pad`, which only acts when rounding (the rounding keys above
    // are accepted without rounding, as in Perl).
    "reset-text-series", "reset-text-shape", "reset-math-version",
    "text-series-to-math", "text-family-to-math", "propagate-math-font",
    "text-font-command", "text-superscript-command", "text-subscript-command",
    "round-pad",
    // v3 keys this binding implements (`six_setup`, `six_postprocess_aux`).
    "locale", "uncertainty-mode", "minimum-decimal-digits", "drop-zero-decimal",
    "zero-decimal-to-integer",
    // v3 names routed to their v2 keys by `six_canonical_key`.
    "print-unity-mantissa", "print-zero-exponent", "print-zero-integer",
    "drop-uncertainty", "bracket-ambiguous-numbers",
    // v3 spellings routed to their v2 names by `six_canonical_key`.
    "quantity-product",
  ] {
    DefKeyVal!("SIX", key, "", "");
  }

  //======================================================================
  // Key symbols
  DefMath!("\\SIUnitSymbolDegree", None, "\u{00B0}",
    meaning => "arcdegree", name => "");
  DefMath!("\\SIUnitSymbolArcminute", None, "\u{2032}",
    meaning => "arcminute", name => "");
  DefMath!("\\SIUnitSymbolArcsecond", None, "\u{2033}",
    meaning => "arcsecond", name => "");
  DefMath!("\\SIUnitSymbolCelsius", None, "\u{00B0}C");
  DefMath!("\\SIUnitSymbolOhm", None, "\u{2126}");
  DefMath!("\\SIUnitSymbolAngstrom", None, "\u{00C5}");
  DefMath!("\\SIUnitSymbolMicro", None, "\u{00B5}");

  //======================================================================
  // \lx@unit constructor — Perl siunitx.sty.ltxml L1009: `requireMath => 1`
  // forces the wrapper into math mode when invoked in text context, so the
  // inner XMWrap lands inside an <ltx:Math> subtree as Perl expects.
  DefConstructor!("\\lx@unit{}{}",
    "<ltx:XMWrap role='ID' meaning='#1' class='ltx_unit'>#2</ltx:XMWrap>",
    require_math => true, reversion => "#2");

  //======================================================================
  // Arc overlays
  DefConstructor!("\\lx@zerowidthperiod",
    "<ltx:XMTok width='0pt'>.</ltx:XMTok>");
  DefMacro!("\\lx@arcdegreeoverdot", "\\lx@zerowidthperiod\\SIUnitSymbolDegree");
  DefMacro!("\\lx@arcminuteoverdot", "\\lx@zerowidthperiod\\SIUnitSymbolArcminute");
  DefMacro!("\\lx@arcsecondoverdot", "\\lx@zerowidthperiod\\SIUnitSymbolArcsecond");

  //======================================================================
  // \sisetup
  DefPrimitive!("\\sisetup RequiredKeyVals:SIX", sub[(kv_arg)] {
    six_setup(&kv_arg);
  });

  // Perl siunitx.sty.ltxml L110 stubs `\ProvidesExplFile` to NOTHING — but
  // the real macro (expl3.sty L33-47) ends in `\ExplSyntaxOn`: it is the
  // switch that puts an expl3 FILE into expl3 syntax. With the empty stub,
  // every later raw expl3 file (numerica-tables.sty …) read `\cs_new…` as
  // `\cs` + junk and leaked `#1` to the stomach (latex-via-exemplos, 186
  // errors; Perl fails identically — Perl-origin, fixed here per the
  // KNOWN_PERL_ERRORS protocol).
  DefMacro!("\\ProvidesExplFile{}{}{}{}", "\\ExplSyntaxOn");

  //======================================================================
  // \lx@six@initialize
  DefPrimitive!("\\lx@six@initialize", {
    // Perl siunitx.sty.ltxml L112-115. The machinery SIunits read has them from siunitx's own request at its load
    // ([`complete_machinery`]), or none.
    if !lookup_bool("lx@six@no@command@create") {
      digest_package_options(T_CS!("\\sisetup"))?;
    }

    // Perl siunitx.sty.ltxml L115-121: if version-1-compatibility OR
    // alsoload is set, load six_load_compat1's DeclareSIPrePower /
    // DeclareSIUnit chain. The user's `\usepackage[alsoload=synchem]
    // {siunitx}` sets alsoload=synchem (truthy) so compat1 fires;
    // `\Molar`, `\torr`, `\angstrom`, `\parsec`, `\lightyear` etc.
    // become defined. Witness: 2209.04575 (Quantum Sci. Technol., uses
    // `\SI{50}{\micro\Molar}`).
    let v1_compat = six_get_bool_sym(six_pin!("version-1-compatibility"));
    let alsoload = six_get_sym(six_pin!("alsoload"))
      .map(|s| !s.to_string().trim().is_empty())
      .unwrap_or(false);
    if v1_compat || alsoload {
      six_raw_declarations(SIX_LOAD_COMPAT1)?;
    }
    if !for_siunits_alone() {
      six_symbolic_create();
    }
    if six_get_bool_sym(six_pin!("free-standing-units")) {
      six_enable_unit_macros(six_get_bool_sym(six_pin!("overwrite-functions")));
      // a free-standing unit is its unit wherever it is typeset (`six_parsed_presentation`)
      for_each_unit_macro_name(|name| {
        if x_equals(&T_CS!(&format!("\\{name}")), &T_CS!(&format!("\\lx@six@{name}"))) {
          assign_mapping("siunitx_free_units", name, Some(false));
        }
      });
    }
    six_command_create()?;
  });

  at_begin_document(TokenizeInternal!(r"\lx@six@initialize"))?;

  //======================================================================
  // Unit object macros (fallback expansion).
  // Perl double-binds: first DefPrimitive (empty body, :1209) then DefMacro
  // with a siunitx_macros lookup sub (:1212, protected=>1) that emits
  // `\mathrm{presentation}` or "??". Rust uses only the empty DefPrimitive
  // — the literal-parser (`six_parse_literalunits`) walks token streams
  // containing these CSes and performs the siunitx_macros lookup itself
  // (see :1570+), so the DefMacro fallback would never fire in normal
  // control flow. Structural adaptation — audit flags last-binding-wins.
  DefPrimitive!("\\lx@six@unitobject{}", "");
  DefPrimitive!("\\lx@six@unitobject@arg{}{}", "");
  // Perl's fallback (siunitx.sty.ltxml:1212-1223, `protected`): a unit object typeset prints its presentation, or "??".
  // Bound to `\lx@six@unitobject` only inside `\lx@six@literal@units`.
  DefMacro!("\\lx@six@unitobject@typeset{}", sub[(name)] {
    let name = name.to_string();
    Ok(match lookup_mapping_sym(pin!("siunitx_macros"), &name) {
      Some(Stored::String(encoded)) => {
        let pres = with(encoded, |encoded| unit_presentation_tokens(&name, encoded));
        let mut tks = vec![T_CS!("\\mathrm"), T_BEGIN!()];
        tks.extend(pres.unlist());
        tks.push(T_END!());
        Tokens::new(tks)
      },
      _ => Tokens!(T_OTHER!("??")),
    })
  }, protected => true);
  DefMacro!("\\lx@six@unitobject@arg@typeset{}{}", sub[(name, data)] {
    let name = name.to_string();
    Ok(match lookup_mapping_sym(pin!("siunitx_macros"), &name) {
      Some(Stored::String(encoded)) => {
        let mut tks = with(encoded, |encoded| unit_presentation_tokens(&name, encoded)).unlist();
        tks.push(T_BEGIN!());
        tks.extend(data.unlist());
        tks.push(T_END!());
        Tokens::new(tks)
      },
      _ => Tokens!(T_OTHER!("??")),
    })
  }, protected => true);
  // siunitx v2 typesets a unit with each unit command let to its literal (siunitx-v2.sty:4839-4840, :4864-4865), so a
  // unit command inside another command in a unit's body prints its unit (`six_literal_presentation`), in this group;
  // the units it reaches (`six_units_reached`) are let.
  DefPrimitive!("\\lx@six@literal@units{}", sub[(names)] {
    let names = names.to_string();
    if names == "*" {
      six_enable_unit_macros(true);
    }
    for name in names.split(',').filter(|name| !name.is_empty() && *name != "*") {
      let_i(&T_CS!(&format!("\\{name}")), &T_CS!(&format!("\\lx@six@{name}")), None);
    }
    let_i(&T_CS!("\\lx@six@unitobject"), &T_CS!("\\lx@six@unitobject@typeset"), None);
    let_i(&T_CS!("\\lx@six@unitobject@arg"), &T_CS!("\\lx@six@unitobject@arg@typeset"), None);
  });

  // Collapsible unit object: if presentation expands to unit objects, pass them through.
  // Otherwise fall back to \lx@six@unitobject{name}.
  // Perl L1227-1249: Enables alias collapsing (e.g. \metre → \meter).
  DefMacro!("\\lx@six@unitobject@collapsible{}{}", sub [args] {
    let name = args[0].to_string();
    let data_toks = args[1].clone().owned_tokens().unwrap_or_default();
    // A unit whose presentation reaches the unit itself is a literal: atlaspackage.sty:225-227
    // `\DeclareSIUnit[number-unit-product={}]\%{\char`\%}`, where TeX reads the `\%` after `\char`` unexpanded
    // (tex.web §442), the chardef, never the unit (2504.05919: the expansion below re-entered this unit's own
    // collapsing until the stack overflowed).
    if COLLAPSING_UNITS.with(|units| units.borrow().contains(&name)) {
      return Ok(make_unitobject_expansion(&name));
    }
    COLLAPSING_UNITS.with(|units| units.borrow_mut().push(name.clone()));
    struct CollapsingGuard;
    impl Drop for CollapsingGuard {
      fn drop(&mut self) { COLLAPSING_UNITS.with(|units| { units.borrow_mut().pop(); }); }
    }
    let _collapsing = CollapsingGuard;
    // Expand partially under `\@unexpandable@protect`, as siunitx.sty:6596-6613's `\protected@edef` test (Perl :1230
    // `ExpandPartially` keeps `\protect`=`\relax`): a protected, robust or optional-argument command stops the collapse
    // (2507.15382, 2606.10708, 2003.10405, 2211.02491; KNOWN_PERL_ERRORS #1475, OXIDIZED_DESIGN_DIVERGENCES #1318).
    let expanded = with_unexpandable_protect(|| do_expand_partially(data_toks))?;
    let toks = expanded.unlist();
    let mut result: Vec<Token> = Vec::new();
    let mut i = 0;
    let mut all_units = true;
    while i < toks.len() {
      let ts = toks[i].to_string();
      if ts == "\\lx@six@unitobject" || ts == "\\lx@six@unitobject@arg" {
        let ngroups = if ts == "\\lx@six@unitobject@arg" { 2 } else { 1 };
        result.push(toks[i]);
        i += 1;
        // Collect the brace groups
        for _ in 0..ngroups {
          if i < toks.len() {
            result.push(toks[i]); // T_BEGIN
            i += 1;
            let mut depth = 1;
            while i < toks.len() && depth > 0 {
              if toks[i].code == Catcode::BEGIN { depth += 1; }
              if toks[i].code == Catcode::END { depth -= 1; }
              result.push(toks[i]);
              i += 1;
            }
          }
        }
      } else if toks[i].code == Catcode::SPACE {
        i += 1; // Skip spaces (Perl L1245-1246)
      } else {
        // Non-unit content found — fall back to simple unitobject
        all_units = false;
        break;
      }
    }
    if all_units && !result.is_empty() {
      Tokens::new(result)
    } else {
      make_unitobject_expansion(&name)
    }
  });

  //======================================================================
  // Unit declaration primitives
  //======================================================================

  // \DeclareSIUnit [kv] \cs {presentation}
  // Perl `DefPrimitive('\DeclareSIUnit OptionalKeyVals:SIX SkipSpaces DefToken {}', ...)`
  // — `DefToken` reads either `\cs` directly OR `{\cs}` (braced) form.
  // hepunits.sty L79+ writes `\DeclareSIUnit{\invbarn}{\barn\tothe{-1}}`
  // (braced); siunitx's own internal config uses `\DeclareSIUnit \cs {…}`
  // (unbraced). Both must work. `DefToken` parameter type covers both;
  // earlier `gullet::read_token` would treat `{` as the token in the
  // braced case and miss the binding entirely, leaving \invbarn undefined.
  // Spec mirrors Perl `\DeclareSIUnit OptionalKeyVals:SIX SkipSpaces DefToken {}`
  // (siunitx.sty.ltxml:1343). The `SkipSpaces` between `[]` and the
  // CS is load-bearing: papers commonly write
  // `\DeclareSIUnit[opt=val] \dBm{dBm}` with a space before the CS,
  // which without `SkipSpaces` causes the DefToken arg to read the
  // space character and the actual CS to be parsed as the body.
  // Driver: 1501.03532 (stage 17 RUST-REGRESSION: \dBm undefined).
  DefPrimitive!("\\DeclareSIUnit OptionalKeyVals:SIX SkipSpaces DefToken {}", sub[(kv, cs, presentation)] {
    let name = cs.to_string().trim_start_matches('\\').to_string();
    let newcs_name = format!("\\lx@six@{name}");
    // The unit's own options (siunitx.sty:6681-6682 `\siunitx_unit_options_declare:Nn`, local), applied where the
    // unit is a command's whole unit argument (`six_begin_processing_for_units`).
    assign_value(&six_unit_options_key(&name), kv.map_or(Stored::None, |kv| Stored::KeyVals(Rc::new(kv))), None);

    // Store in mapping as a simple string encoding (raw presentation), read again as TeX (`decode_unit_defn_from_
    // encoded_sym`): untexed, so a control word keeps its space before a letter (`\DeclareSIUnit\um{\textmu m}` is
    // not an undefined `\textmum`; `\char`\a b` is "ab").
    let pres_str = presentation.clone().untex();
    let encoded = format!("unit|{}", pres_str);
    assign_unit_mapping(&name, encoded, Some(&presentation));
    register_unit_macro_name(&name);

    // Define \lx@six@<name> → expands to \lx@six@unitobject@collapsible{name}{presentation}
    // Perl L1350-1351: Uses collapsible form to enable alias resolution
    define_macro_simple(T_CS!(&newcs_name), make_collapsible_expansion(&name, &presentation))?;

    // The unit's command is not defined here: siunitx keeps a unit to its unit arguments (siunitx.sty:6620-6631
    // `\__siunitx_unit_set_symbolic:Nnnn` stores it as `\__siunitx_unit_<name>:w`, which `\unit` maps its argument
    // through), `free-standing-units` defines the commands the document leaves free (`six_enable_unit_macros`), and
    // `\begin{document}` makes the rest `\protected` `\ERROR` (`six_command_create`). Perl lets an undefined one
    // `\relax` at once (siunitx.sty.ltxml:1352, KNOWN_PERL_ERRORS #1181), so free-standing units never replaced the
    // placeholders, and this binding's version-1 units (`\yb`, siunitx-version-1.cfg only) were defined in every
    // document: tikz's math library, which takes a defined non-macro for a keyword, read 2409.01115's
    // `\tikzmath{… \yb = .6;}` as the keyword `\yb` (1,001 errors).
  });

  // \DeclareSIPrefix [kv] \cs {presentation} {power}
  DefPrimitive!("\\DeclareSIPrefix[]", {
    skip_spaces()?;
    let cs = read_si_declare_cs()?;
    skip_spaces()?;
    let presentation = read_arg(ExpansionLevel::Off)?;
    let power = read_arg(ExpansionLevel::Off)?;
    let name = cs.to_string().trim_start_matches('\\').to_string();
    let newcs_name = format!("\\lx@six@{name}");

    let pres_str = presentation.clone().untex();
    let encoded = format!("prefix|{}|{}|10", pres_str, power);
    assign_unit_mapping(&name, encoded, Some(&presentation));
    register_unit_macro_name(&name);

    // Perl L1264: Uses collapsible form for prefix declarations
    define_macro_simple(T_CS!(&newcs_name), make_collapsible_expansion(&name, &presentation))?;
    // (the command itself is left alone, as for `\DeclareSIUnit`)
  });

  // \DeclareSIPrePower [kv] \cs {power}
  DefPrimitive!("\\DeclareSIPrePower[]", {
    skip_spaces()?;
    let cs = read_si_declare_cs()?;
    skip_spaces()?;
    let power = read_arg(ExpansionLevel::Off)?;
    declare_si_power(&cs, &power, "prepower")?;
  });

  // \DeclareSIPostPower [kv] \cs {power}
  DefPrimitive!("\\DeclareSIPostPower[]", {
    skip_spaces()?;
    let cs = read_si_declare_cs()?;
    skip_spaces()?;
    let power = read_arg(ExpansionLevel::Off)?;
    declare_si_power(&cs, &power, "postpower")?;
  });

  // siunitx v3 \DeclareSIPower [kv] \before \after {power} — "creates two
  // symbols, one for use before a unit, the second for use after a unit, both
  // of which are equivalent to the <power>" (manual §"\DeclareSIPower", e.g.
  // `\DeclareSIPower\quartic\tothefourth{4}`). Exactly one \DeclareSIPrePower
  // plus one \DeclareSIPostPower, so it reuses their shared body.
  DefPrimitive!("\\DeclareSIPower[]", {
    skip_spaces()?;
    let before = read_si_declare_cs()?;
    skip_spaces()?;
    let after = read_si_declare_cs()?;
    skip_spaces()?;
    let power = read_arg(ExpansionLevel::Off)?;
    declare_si_power(&before, &power, "prepower")?;
    declare_si_power(&after, &power, "postpower")?;
  });

  // \SendSettingsToPgf — "deprecated, and should be replaced simply by setting
  // the appropriate \pgfkeys in parallel to \sisetup" (manual §6). Takes no
  // arguments; we model the deprecation as a no-op rather than leaving the CS
  // undefined, since LaTeXML has no pgf key state to push settings into.
  DefMacro!("\\SendSettingsToPgf", "");

  // \DeclareSIQualifier [kv] \cs {qualifier}
  DefPrimitive!("\\DeclareSIQualifier[]", {
    skip_spaces()?;
    let cs = read_si_declare_cs()?;
    skip_spaces()?;
    let qualifier = read_arg(ExpansionLevel::Off)?;
    let name = cs.to_string().trim_start_matches('\\').to_string();
    let newcs_name = format!("\\lx@six@{name}");

    let encoded = format!("qualifier|{}", qualifier.clone().untex());
    assign_unit_mapping(&name, encoded, Some(&qualifier));
    register_unit_macro_name(&name);

    define_macro_simple(T_CS!(&newcs_name), make_unitobject_expansion(&name))?;
    // (the command itself is left alone, as for `\DeclareSIUnit`)
  });

  // \DeclareBinaryPrefix [kv] \cs {presentation} {power}
  DefPrimitive!("\\DeclareBinaryPrefix[]", {
    skip_spaces()?;
    let cs = read_si_declare_cs()?;
    skip_spaces()?;
    let presentation = read_arg(ExpansionLevel::Off)?;
    let power = read_arg(ExpansionLevel::Off)?;
    let name = cs.to_string().trim_start_matches('\\').to_string();
    let newcs_name = format!("\\lx@six@{name}");

    let encoded = format!("prefix|{}|{}|2", presentation.clone().untex(), power);
    assign_unit_mapping(&name, encoded, Some(&presentation));
    register_unit_macro_name(&name);

    define_macro_simple(T_CS!(&newcs_name), make_unitobject_expansion(&name))?;
    // (the command itself is left alone, as for `\DeclareSIUnit`)
  });

  //======================================================================
  // Special builtins: \per, \tothe, \raiseto, \of, \highlight
  //======================================================================

  DefMacro!("\\lx@six@per", "\\lx@six@unitobject{per}");
  DefMacro!("\\lx@six@tothe{}", "\\lx@six@unitobject@arg{tothe}{#1}");
  DefMacro!("\\lx@six@raiseto{}", "\\lx@six@unitobject@arg{raiseto}{#1}");
  DefMacro!("\\lx@six@of{}", "\\lx@six@unitobject@arg{of}{#1}");
  DefMacro!("\\lx@six@highlight{}", "\\lx@six@unitobject@arg{highlight}{#1}");
  DefMacro!("\\lx@six@cancel", "\\lx@six@unitobject{cancel}");

  // Register builtins in mapping
  DefPrimitive!("\\lx@six@builtins@setup", {
    let builtins = [
      ("per", "per|/"),
      ("cancel", "style|"),
      ("highlight", "style|"),
      ("tothe", "postpower|^"),
      ("raiseto", "prepower|^"),
      ("of", "qualifier|\\mathrm"),
    ];
    for (name, encoded) in &builtins {
      assign_unit_mapping(name, encoded.to_string(), None);
      register_unit_macro_name(name);
    }
  });
  RawTeX!(r"\lx@six@builtins@setup");

  //======================================================================
  // Top-level macros: \num, \si, \SI, etc.
  //======================================================================

  number_font::define()?;

  // \num[options]{number}
  DefMacro!("\\num OptionalKeyVals:SIX {}", sub[(kv, number_arg)] {
    let number_tokens = number_arg;
    six_begin_processing(kv.as_ref());
    let parsed = six_parse_number(&number_tokens)?;
    let formatted = six_font_number(six_format_number(&parsed, 0));
    let result = six_wrap(formatted);
    six_end_processing();
    Ok(result)
  });

  // \numlist[options]{number;...}
  DefMacro!("\\numlist OptionalKeyVals:SIX {}", sub[(kv, numbers_arg)] {
    let numbers = numbers_arg;
    six_begin_processing(kv.as_ref());
    let parsed = six_parse_numbers(&numbers)?;
    let formatted: Vec<Tokens> = parsed.iter().map(|p| six_format_number(p, 0)).collect();
    let list = six_format_list(false, formatted);
    let result = six_wrap(list);
    six_end_processing();
    Ok(result)
  });

  // \numrange[options]{first}{last}
  DefMacro!("\\numrange OptionalKeyVals:SIX {}{}", sub[(kv, first_arg, last_arg)] {
    let first = first_arg;
    let last = last_arg;
    six_begin_processing(kv.as_ref());
    let f = six_format_number(&six_parse_number(&first)?, 0);
    let l = six_format_number(&six_parse_number(&last)?, 0);
    let result = six_wrap(six_format_range(false, f, l));
    six_end_processing();
    Ok(result)
  });

  // \ang[options]{degrees;minutes;seconds}
  DefMacro!("\\ang OptionalKeyVals:SIX {}", sub[(kv, expr_arg)] {
    let expr = expr_arg;
    six_begin_processing(kv.as_ref());

    let mut items = six_parse_numbers(&expr)?;
    // Pad to 3 components so degree/minute/second indices are addressable.
    while items.len() < 3 {
      items.push(SixParseResult::Empty);
    }
    // Perl `\ang`: substitute "0" for an EMPTY component when the matching
    // `add-arc-<unit>-zero` option is set — minute/second gated on the earlier
    // components carrying no fractional part (siunitx.sty.ltxml L802-813).
    {
      let is_empty = |it: &SixParseResult| matches!(it, SixParseResult::Empty);
      let has_frac = |it: &SixParseResult| {
        matches!(it, SixParseResult::Parsed(SixNumber::Simple { fraction: Some(_), .. }))
      };
      let addd0 = is_empty(&items[0]) && six_get_bool_sym(six_pin!("add-arc-degree-zero"));
      let addm0 = is_empty(&items[1])
        && six_get_bool_sym(six_pin!("add-arc-minute-zero"))
        && (is_empty(&items[0]) || !has_frac(&items[0]));
      let adds0 = is_empty(&items[2])
        && six_get_bool_sym(six_pin!("add-arc-second-zero"))
        && (is_empty(&items[0]) || !has_frac(&items[0]))
        && (is_empty(&items[1]) || !has_frac(&items[1]));
      if addd0 {
        items[0] = SixParseResult::Parsed(SixNumber::simple(None, Some(Tokenize!("0")), None, None));
      }
      if addm0 {
        items[1] = SixParseResult::Parsed(SixNumber::simple(None, Some(Tokenize!("0")), None, None));
      }
      if adds0 {
        items[2] = SixParseResult::Parsed(SixNumber::simple(None, Some(Tokenize!("0")), None, None));
      }
    }
    // Perl `\ang`: pull the (overall) sign out of the first signed component —
    // it applies to the whole angle — and clear the per-component signs so it
    // renders once, in front (siunitx.sty.ltxml L815-821). Without this,
    // `\ang{;-2;}` with add-arc-degree-zero formats as `0°-2′` instead of
    // Perl's `-0°2′`.
    let overall_sign: Option<Tokens> = items.iter().find_map(|it| match it {
      SixParseResult::Parsed(n) => n.get_sign().cloned(),
      _ => None,
    });
    for it in items.iter_mut() {
      if let SixParseResult::Parsed(n) = it {
        n.set_sign(None);
      }
    }
    let sign_prefix: &str = match overall_sign.as_ref().map(|s| s.to_string()) {
      Some(st) if st.contains('-') => "-",
      Some(st) if st.contains('+') => "+",
      _ => "",
    };
    let mulop = Tokens::new(vec![T_CS!("\\lx@InvisibleTimes")]);
    let mut parts = Vec::new();

    // Perl `\ang` pushes a D/M/S component only if it is defined AND formats
    // to non-empty (`if ($fdegrees && $fdegrees->unlist)`). An `Empty`
    // component (e.g. the `;;` of `\ang{;;1.0}`) contributes no symbol.
    let push_part = |parts: &mut Vec<Tokens>, item: Option<&SixParseResult>, symbol: &str, mulop: &Tokens| {
      if let Some(c) = item
        && !matches!(c, SixParseResult::Empty) {
          let f = six_format_number(c, 0);
          if !f.is_empty() {
            parts.push(six_format_infix(
              mulop.clone(), None, None,
              vec![f, Tokens::new(vec![T_CS!(symbol)])],
            ));
          }
        }
    };
    push_part(&mut parts, items.first(), "\\SIUnitSymbolDegree", &mulop);
    push_part(&mut parts, items.get(1), "\\SIUnitSymbolArcminute", &mulop);
    push_part(&mut parts, items.get(2), "\\SIUnitSymbolArcsecond", &mulop);

    let combined = if parts.len() > 1 {
      let addop = Tokens::new(vec![T_CS!("\\lx@InvisiblePlus")]);
      six_format_infix(addop, None, None, parts)
    } else {
      parts.into_iter().next().unwrap_or_default()
    };
    // Perl: `if ($sign) { @punctuated = I_apply({}, $sign, @punctuated); }`
    let combined = if let Some(sign) = &overall_sign {
      i_apply(&[], sign.clone(), vec![combined])
    } else {
      combined
    };

    let mut meaning = String::from(sign_prefix);
    if let Some(SixParseResult::Parsed(d)) = items.first() {
      meaning.push_str(&six_number_string(d)); meaning.push('\u{00B0}');
    }
    if let Some(SixParseResult::Parsed(m)) = items.get(1) {
      meaning.push_str(&six_number_string(m)); meaning.push('\u{2032}');
    }
    if let Some(SixParseResult::Parsed(s)) = items.get(2) {
      meaning.push_str(&six_number_string(s)); meaning.push('\u{2033}');
    }

    let symbol = i_symbol(
      &[("role", Tokenize!("NUMBER")), ("meaning", Tokenize!(TeXString::assembled(meaning)))],
      None,
    );
    let dual = i_dual(&[], symbol, combined, vec![]).unwrap_or_default();
    let result = six_wrap(dual);
    six_end_processing();
    Ok(result)
  });

  // \si[options]{units}
  DefMacro!("\\si OptionalKeyVals:SIX {}", sub[(kv, units_arg)] {
    let units = units_arg;
    six_begin_processing_for_units(kv.as_ref(), Some(&units));
    six_enable_unit_macros(true);
    let funits = six_wrap(six_process_units(&units)?);
    six_end_processing();
    Ok(funits)
  });

  // siunitx v3 \unit[options]{units} — equivalent to v2 \si — but ONLY when
  // `\unit` isn't already defined. The older `units` package also defines
  // `\unit` (the `\unit[value]{unit}` syntax), and when both packages are
  // loaded Perl keeps units' `\unit` (siunitx.sty.ltxml never redefines it).
  // Unconditionally `\let`-ing `\unit` to `\si` clobbered units' command, so
  // `\unit[1.8$\times$10$^{17}$]{s$^{-1}$}` (units syntax) had its optional
  // `[…]` mis-scanned by `\si` → the inner `$…$` never entered math → `^`
  // "can only appear in math mode" (witness 1610.06392, units+siunitx). The
  // `\@ifundefined` guard preserves siunitx-only `\unit` (witnesses 2406.02765,
  // 2406.18417: `\unit` is undefined there, so it is defined here) while
  // deferring to units' `\unit` when that package is present — matching Perl,
  // and order-independent (if siunitx loads first, units' later DefMacro wins).
  RawTeX!(r"\@ifundefined{unit}{\let\unit\si}{}");

  // siunitx v3 \qty[options]{number}{units} — equivalent to v2 \SI.
  // Witness 2406.20067, 2407.03167. Defined below by Let to \SI after
  // \SI's own DefMacro registration.

  // \SI[options]{number}[pre-unit]{units}: siunitx.sty:9535 `O{} m o m` prints the pre-unit
  // before the quantity (`\SI{10}[\$]{\per\kilo\gram}` is "$10 kg⁻¹"); Perl's (L1150) reads no
  // pre-unit, so its `[…]` was printed as text (KPE #375).
  DefMacro!("\\SI OptionalKeyVals:SIX {}[]{}", sub[(kv, number_arg, pre_arg, units_arg)] {
    let number = number_arg;
    let units = units_arg;
    six_begin_processing_for_units(kv.as_ref(), Some(&units));
    let fnumber = six_font_number(six_format_number(&six_parse_number(&number)?, 0));
    six_enable_unit_macros(true);
    // An empty pre-unit, `\SI{7}[]{\metre}`, prints nothing (siunitx's `\IfNoValueF` sees a value,
    // but its unit is empty).
    let fpre = pre_arg
      .filter(|pre| pre.unlist_ref().iter().any(|t| t.get_catcode() != Catcode::SPACE))
      .map(|pre| six_process_units(&pre).map(|units| i_wrap(None, units)))
      .transpose()?;
    let times = six_get_op_sym(&[("role", Tokenize!("MULOP")), ("meaning", Tokenize!("times"))], six_pin!("number-unit-product"));
    let funits = i_wrap(None, six_process_units(&units)?);
    let quantity = six_format_infix(times, None, None, vec![fnumber, funits]);
    let result = six_wrap(match fpre {
      Some(fpre) => Tokens::new(fpre.unlist().into_iter().chain(quantity.unlist()).collect()),
      None => quantity,
    });
    six_end_processing();
    Ok(result)
  });

  // \SIlist[options]{number;...}{units}
  DefMacro!("\\SIlist OptionalKeyVals:SIX {}{}", sub[(kv, numbers_arg, units_arg)] {
    let numbers = numbers_arg;
    let units = units_arg;
    six_begin_processing_for_units(kv.as_ref(), Some(&units));
    let times = six_get_op_sym(&[("role", Tokenize!("MULOP")), ("meaning", Tokenize!("times"))], six_pin!("number-unit-product"));
    let mode = six_get_choice_sym(six_pin!("list-units"));
    let items: Vec<Tokens> = six_parse_numbers(&numbers)?.iter()
      .map(|p| six_format_number(p, 0)).collect();
    six_enable_unit_macros(true);
    let funits = six_process_units(&units)?;
    let result = if mode == "repeat" {
      let items_with_units: Vec<Tokens> = items.iter()
        .map(|item| six_format_infix(times.clone(), None, None, vec![item.clone(), funits.clone()]))
        .collect();
      six_format_list(mode == "brackets", items_with_units)
    } else {
      let list = six_format_list(mode == "brackets", items);
      six_format_infix(times, None, None, vec![list, funits])
    };
    let result = six_wrap(result);
    six_end_processing();
    Ok(result)
  });

  // \SIrange[options]{first}{last}{units}
  DefMacro!("\\SIrange OptionalKeyVals:SIX {}{}{}", sub[(kv, first_arg, last_arg, units_arg)] {
    let first = first_arg;
    let last = last_arg;
    let units = units_arg;
    six_begin_processing_for_units(kv.as_ref(), Some(&units));
    let times = six_get_op_sym(&[("role", Tokenize!("MULOP")), ("meaning", Tokenize!("times"))], six_pin!("number-unit-product"));
    let mode = six_get_choice_sym(six_pin!("range-units"));
    let fnumber = six_format_number(&six_parse_number(&first)?, 0);
    let lnumber = six_format_number(&six_parse_number(&last)?, 0);
    six_enable_unit_macros(true);
    let funits = six_process_units(&units)?;
    let result = if mode == "repeat" {
      let fn_with = six_format_infix(times.clone(), None, None, vec![fnumber, funits.clone()]);
      let ln_with = six_format_infix(times, None, None, vec![lnumber, funits]);
      six_format_range(mode == "brackets", fn_with, ln_with)
    } else {
      let range = six_format_range(mode == "brackets", fnumber, lnumber);
      six_format_infix(times, None, None, vec![range, funits])
    };
    let result = six_wrap(result);
    six_end_processing();
    Ok(result)
  });

  // (with `parse-numbers = false` a cell that runs as it comes: siunitx-v2.sty `\tablenum`)
  DefMacro!("\\tablenum OptionalKeyVals:SIX {}", sub[(kv, number)] {
    six_begin_processing(kv.as_ref());
    let parsed = six_get_bool_sym(six_pin!("parse-numbers"));
    six_end_processing();
    let options = kv.map(|kv| kv.revert()).transpose()?;
    let options = options.map_or_else(Tokens::default, |keys| Tokens!(T_OTHER!("["), keys, T_OTHER!("]")));
    Ok(if parsed {
      Tokens!(T_CS!("\\num"), options, T_BEGIN!(), number, T_END!())
    } else {
      Tokens!(T_CS!("\\leavevmode"), T_BEGIN!(), T_CS!("\\lx@si@column@prep"), options, T_CS!("\\lx@SI@column@parse"), number,
        T_CS!("\\lx@si@column@end"), T_END!())
    })
  });

  // siunitx v3 \qty[options]{number}{units} — v3 spelling of v2 \SI.
  // Witness 2406.20067, 2407.03167.
  //
  // Only define `\qty` if not already defined. The physics package's
  // `\qty` ([opt]{expr} that wraps expr in delimiters) commonly
  // pre-occupies the name in papers that load both `physics` and
  // `siunitx`. siunitx-after-physics with unconditional Let blindly
  // shadows the physics shape, which causes papers writing
  // `\qty[ 1 + ... ] \rho` to mis-parse as
  // `\SI[opt-list]{value-only}` and fire siunitx number-parse errors.
  // Witness 2305.09755.
  // v3's `\qty` is `O{} m m` (siunitx.sty:9163), no pre-unit: as `\SI` it also reads an optional
  // after the number, a harmless superset (as `\qtyproduct`, `\complexqty` below).
  RawTeX!("\\@ifundefined{qty}{\\let\\qty\\SI}{}");
  Let!("\\qtylist", "\\SIlist");
  Let!("\\qtyrange", "\\SIrange");

  // siunitx v3 renamed some v2 spellings and added commands whose behaviour the
  // v2 number grammar already covers, so they are aliases rather than new code:
  //
  // * `\numproduct{5 x 100 x 2}` / `\qtyproduct{...}{unit}` — a *product*
  //   (`5 × 100 × 2`, siunitx manual §"product-mode"), which `six_parse_number`
  //   already builds from `input-product` into an `operator => 'product'` node
  //   (Perl L288-289) and formats through the MULOP/times op (Perl L625-627).
  //   `\qtyproduct` previously aliased `\SIlist`, which rendered a product as a
  //   comma-and-"and" *list* — wrong output, not just wrong semantics.
  // * `\complexnum{1+2i}` / `\complexqty{1+2i}{unit}` — Cartesian `a+bi`/`a+ib`
  //   or polar `r:θ`, "otherwise identical to the standard \num/\qty command"
  //   (manual §3.5). `six_match_complexnumber` (Perl L251) already parses these.
  Let!("\\numproduct", "\\num");
  Let!("\\qtyproduct", "\\SI");
  Let!("\\complexnum", "\\num");
  Let!("\\complexqty", "\\SI");

  //======================================================================
  // Table column types S and s — Perl: DefColumnType('S Optional', ...) and
  // 's Optional'. The optional `[<options>]` (e.g. round-precision=1) must
  // be consumed by the column-type reader; otherwise each character of the
  // option string leaks back into the tabular template parser as a separate
  // column letter (driver: 1904.04279 with `S[round-precision=1]`).
  // Perl L1401-1407: cell-prep (begin SI processing for this column's [kv])
  // and the empty end-delimiter.
  // (an unparsed cell, for which siunitx-v2 enables no unit macro, is set with the column's keys: they are kept)
  DefMacro!("\\lx@si@column@prep OptionalKeyVals:SIX", sub[(kv)] {
    no_cell_formula();
    six_begin_processing(kv.as_ref());
    assign_value(COLUMN_KEYS, kv.map_or(Stored::None, |kv| Stored::KeyVals(Rc::new(kv))), None);
    six_enable_unit_macros(true);
    Ok(Tokens!())
  });
  define_unparsed_cell()?;
  // siunitx-v2.sty `\__siunitx_table_print_S_direct_centered:`: the input's markers are active in the cell's formula, and
  // the first one there prints the output's.
  DefPrimitive!("\\lx@si@unparsed@markers", {
    // (a cell in this formula finds them active, and keeps the codes saved)
    if !lookup_bool(MARKERS_ACTIVE) {
      assign_value(MARKERS_ACTIVE, true, None);
      for marker in input_decimal_markers() {
        let code = lookup_mathcode(&marker.to_string()).unwrap_or_default();
        assign_value(&marker_code_key(marker), i64::from(code), None);
        let_i(&T_ACTIVE!(marker), &T_CS!("\\lx@si@first@marker"), None);
        assign_mathcode(marker, 0x8000u16, None);
      }
    }
  });
  DefMacro!("\\lx@si@first@marker", sub[_args] {
    assign_value(MARKERS_ACTIVE, false, None);
    for marker in input_decimal_markers() {
      assign_mathcode(marker, lookup_int(&marker_code_key(marker)) as u16, None);
    }
    let kind = make_kv_content(&[("role", Tokenize!("PERIOD")), ("name", Tokenize!("decimal-marker"))]);
    let mut printed = vec![T_CS!("\\lx@si@integer@end")];
    printed.extend(i_wrap(kind, six_get_tokens_sym(six_pin!("output-decimal-marker"))).unlist());
    Ok(Tokens::new(printed))
  });
  // marks a column's `>{…}` prefix for `read_si_cell`, which takes it away; a no-op wherever else it is met
  DefPrimitive!("\\lx@si@column@prefix", {});
  // Perl L1414-1451 `\lx@SI@column@parse` (the `S`, number column): read the
  // cell up to `\lx@si@column@end`, peel leading "surrounding material" —
  // spaces, leading non-symbol control sequences (formatting like `\bfseries`,
  // `\color`), and whole braced groups — into `pre`, parse the rest as a
  // number (NO error on leftover, UNLIKE `\num`), then emit
  // `pre + {\color{…}}?six_wrap(result) + post`. A leading `\color` cancels
  // the column's auto-color (Perl L1429).
  // The cell is read with expansion under LaTeX's `\protected@edef` regime
  // (`read_si_cell`, as `ProtectedXUntil` reads): a raw class's robust size
  // command stays `\protect\small ` instead of re-expanding `\@setfontsize`
  // without end (zugferd-invoice.sty:113 `\small\emph{Pos.}&…` in an `S`
  // column under scrartcl; KPE #178).
  DefMacro!("\\lx@SI@column@parse", sub[_args] {
    use latexml_core::token::Catcode;
    if !six_get_bool_sym(six_pin!("parse-numbers")) {
      let keys = lookup_value(COLUMN_KEYS);
      six_end_processing();
      if let Some(Stored::KeyVals(keys)) = keys {
        six_setup(&keys);
      }
      // Version 2 looks first and has the `>{…}` in the formula too (siunitx-v2.sty `\__siunitx_table_collect_begin:Nw`);
      // a tree's version 3 that this binding stands for does not.
      let mut cell = vec![T_CS!("\\lx@si@unparsed@cell")];
      if lookup_bool("lx@six@v2") {
        cell = vec![T_CS!("\\lx@si@unparsed@begin")];
        cell.extend(read_si_prefix()?);
      }
      return Ok(Tokens::new(cell));
    }
    // The prep's unit macros made `\pm` the picometre abbreviation (siunitx.sty:8279 `\pm` = `\pico\metre`, a unit
    // only inside a unit argument): the number's protected tokens are themselves again, so `1.2 \pm 0.3` and `\pm 0.5`
    // parse as in `\num` (pdflatex "1.2(3)", "±0.5"; Perl's and ours printed "p m"/nothing, KPE #1326).
    six_protect_input_tokens();
    let mut tokens: Vec<Token> = read_si_cell()?.unlist();
    let mut color = six_get_tokens_sym(six_pin!("color"));
    let mut pre: Vec<Token> = Vec::new();
    let color_cs = T_CS!("\\color");
    loop {
      match tokens.first().map(|t| t.get_catcode()) {
        // SPACE, or a leading CS that is NOT an input-comparator/protect-token/symbol → peel into `pre`. A control
        // sequence's catcode is CS (Perl's `CC_CS`), not ESCAPE: a cell's leading `\centering`/`\bfseries` is peeled, its number parsed.
        Some(Catcode::SPACE) => { pre.push(tokens.remove(0)); },
        Some(Catcode::CS) if !six_token_matches_keys(&tokens[0], &[
            six_pin!("input-comparators"),
            six_pin!("input-protect-tokens"),
            six_pin!("input-symbols")]) => {
          if tokens[0] == color_cs { color = Tokens::new(vec![]); }
          pre.push(tokens.remove(0));
        },
        Some(Catcode::BEGIN) => {
          let mut depth = 0i32;
          let mut i = 0usize;
          while i < tokens.len() {
            match tokens[i].get_catcode() {
              Catcode::BEGIN => depth += 1,
              Catcode::END => { depth -= 1; if depth == 0 { i += 1; break; } },
              _ => {},
            }
            i += 1;
          }
          pre.extend(tokens.drain(0..i));
        },
        _ => break,
      }
    }
    let mut post = six_apply_mathligatures(tokens);
    let result = match six_postprocess(six_match_number(&mut post)) {
      Some(num) => six_font_number(six_format_number(&SixParseResult::Parsed(num), 0)),
      None => Tokens!(),
    };
    // Perl L1445-1447: color wraps the result (pre … {\color{c} result } … post).
    if !color.is_empty() {
      pre.push(T_BEGIN!());
      pre.push(color_cs);
      pre.push(T_BEGIN!());
      pre.extend(color.unlist());
      pre.push(T_END!());
      post.insert(0, T_END!());
    }
    six_end_processing();
    // The cell content is emitted as ONE GROUP: LaTeX's column template wraps
    // every entry in `{…}` (latex.ltx `\@classz`), so an unbraced `\small`
    // peeled into `pre` is scoped to the cell. Emitted bare under a KOMA
    // class, `\small` (→ `\@setfontsize`) leaked past the cell and the
    // font restore re-ran KOMA's `\normalsize` without end (87,713
    // `\@setfontsize\normalsize` iterations → `PushbackLimit`; zugferd-
    // invoice.sty:113 `\small\emph{Pos.}&…` in an `S` column, scrartcl).
    // Guard: `perfect_kernel_batch54::s_column_unbraced_size_command_is_scoped`.
    let mut out: Vec<Token> = vec![T_BEGIN!()];
    out.extend(pre);
    if !result.is_empty() {
      out.extend(six_wrap(result).unlist());
    }
    out.extend(post);
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // Perl L1454-1485 `\lx@si@column@parse` (the lowercase `s`, UNIT column):
  // peel leading spaces / braced groups into `pre`, then parse the remainder
  // as UNITS (`six_convertUnits`/`six_parse_units`/`six_format_units`, via the
  // shared `six_process_units` used by `\si`) rather than as a number. Color
  // wraps the whole cell (Perl L1479-1481: `{\color{c} pre result post }`).
  DefMacro!("\\lx@si@column@parse", sub[_args] {
    use latexml_core::token::Catcode;
    let mut tokens: Vec<Token> = read_si_unit_cell()?.unlist();
    let color = six_get_tokens_sym(six_pin!("color"));
    let mut pre: Vec<Token> = Vec::new();
    loop {
      match tokens.first().map(|t| t.get_catcode()) {
        Some(Catcode::SPACE) => { pre.push(tokens.remove(0)); },
        Some(Catcode::BEGIN) => {
          let mut depth = 0i32;
          let mut i = 0usize;
          while i < tokens.len() {
            match tokens[i].get_catcode() {
              Catcode::BEGIN => depth += 1,
              Catcode::END => { depth -= 1; if depth == 0 { i += 1; break; } },
              _ => {},
            }
            i += 1;
          }
          pre.extend(tokens.drain(0..i));
        },
        _ => break,
      }
    }
    // Perl L1472: drop a trailing `\lx@column@trimright` sentinel if present.
    if tokens.last().map(|t| *t == T_CS!("\\lx@column@trimright")).unwrap_or(false) {
      tokens.pop();
    }
    let result = six_process_units(&Tokens::new(tokens))?;
    let mut post: Vec<Token> = Vec::new();
    let mut pre_out: Vec<Token> = Vec::new();
    // Perl L1479-1481: color wraps EVERYTHING (`{\color{c}` at the FRONT).
    if !color.is_empty() {
      pre_out.push(T_BEGIN!());
      pre_out.push(T_CS!("\\color"));
      pre_out.push(T_BEGIN!());
      pre_out.extend(color.unlist());
      pre_out.push(T_END!());
      post.push(T_END!());
    }
    pre_out.extend(pre);
    six_end_processing();
    let mut out: Vec<Token> = pre_out;
    if !result.is_empty() {
      out.extend(six_wrap(result).unlist());
    }
    out.extend(post);
    Ok(Tokens::new(out))
  });
  if !machinery {
    declare_columns(v2_release)?;
  }

  //======================================================================
  // Default options
  //======================================================================
  // Default options — a verbatim mirror of Perl siunitx.sty.ltxml
  // L1493-L1632 (including its comments, so the two blocks stay diffable).
  // Perl sets 107 keys; we previously set 57. None of the 50 added here are
  // read by this file (they are state parity only), so the port is inert —
  // its value is that `\sisetup{mode = math}` & co. are now known keys.
  RawTeX!(r#"\sisetup{
  abbreviations,
  binary-units,

  math-rm = \mathrm,
  math-sf = \mathsf,
  math-tt = \mathtt,
  mode    = math,
  text-rm = \rmfamily,
  text-sf = \sffamily,
  text-tt = \ttfamily,

  input-product  = x,
  input-quotient = /,
%(
  input-close-uncertainty = ),
  input-complex-roots     = ij,
  input-comparators       = {<=>\approx\ge\geq\gg\le\leq\ll\sim},
  input-decimal-markers   = {.,},
  input-digits            = 0123456789,
  input-exponent-markers  = dDeE,
  input-open-uncertainty  = (, % )
  input-protect-tokens    = \approx\dots\ge\geq\gg\le\leq\ll\mp\pi\pm\sim,
  input-signs             = +-\mp\pm,
  input-symbols           = \dots\pi,
  input-uncertainty-signs = \pm,

  add-decimal-zero      = true,
  add-integer-zero      = true,
  retain-unity-mantissa = true,
  round-half            = up,
  round-minimum         = 0,
  round-precision       = 2,

  bracket-numbers           = true                          , % (
  close-bracket             = )                             ,
  complex-root-position     = after-number                  ,
  copy-decimal-marker       = false                         ,
  exponent-base             = 10                            ,
  exponent-product          = \times                        ,
  group-digits              = true                          ,
  group-minimum-digits      = 5                             ,
  group-separator           = \,                            ,
  open-bracket              = (                             , % ) (
  output-close-uncertainty  = )                             ,
  output-complex-root       = \ensuremath { \mathrm { i } } ,
  output-decimal-marker     = .                             ,
  output-open-uncertainty   = (, % )

  fraction-function = \frac  ,
  output-product    = \times ,
  output-quotient   = /      ,
  parse-numbers     = true   ,
  quotient-mode     = symbol,


  forbid-literal-units = false,
  parse-units          = true,

  prefixes-as-symbols = true,

  bracket-unit-denominator     = true,
  inter-unit-product           = \,,
  literal-superscript-as-power = true,
  per-mode                     = reciprocal,
  per-symbol                   = /,
  power-font                   = number,
  qualifier-mode               = subscript,
  qualifier-phrase             = { ~ of ~ },

  multi-part-units    = brackets,
  number-unit-product = \,      ,
  product-units       = repeat,

  list-final-separator = { and } ,
  list-pair-separator  = { and } ,
  list-separator       = {, }    ,
  list-units           = repeat,

  range-phrase = { to },
  range-units  = repeat,

  table-unit-alignment = center,

  table-align-comparator  = true,
  table-align-exponent    = true,
  table-align-text-pre    = true,
  table-align-text-post   = true,
  table-align-uncertainty = true,
  table-omit-exponent     = false,
  table-parse-only        = false,
  table-number-alignment  = center-decimal-marker,
  table-text-alignment    = center,
  table-figures-decimal   = 2,
  table-figures-integer   = 3,

  redefine-symbols = true,

  math-angstrom  = \text { \AA },
  math-arcminute = { } ^ { \prime },
  math-arcsecond = { } ^ { \prime \prime },
  math-celsius   = { } ^ { \circ } \kern - \scriptspace \__siunitx_unit_mathrm:n { C } ,
  math-degree    = { } ^ { \circ },
  math-micro     = \text { \c__siunitx_mu_tl },
  math-ohm       = \text { \ensuremath { \c__siunitx_omega_tl } },

  text-angstrom  = \AA,
  text-arcminute = \ensuremath { { } ^ { \prime } },
  text-arcsecond = \ensuremath { { } ^ { \prime \prime } },
  text-celsius   =
    \ensuremath { { } ^ { \circ } } \kern -\scriptspace C ,
  text-degree    = \ensuremath { { } ^ { \circ } },
  text-micro     = \c__siunitx_mu_tl ,
  text-ohm       = \ensuremath { \c__siunitx_omega_tl },

% if strict;
% bracket-numbers  = true,
% detect-family    = false,
% detect-mode      = false,
% detect-shape     = false,
% detect-weight    = false,
% multi-part-units = brackets,
% parse-numbers    = true,
% parse-units      = true,
% product-units    = repeat,
% otherwise (Perl sets the five detect-* keys here, unread; they set the font keys below, siunitx.sty:5574-5582)
  bracket-numbers  ,
  multi-part-units ,
  parse-numbers    ,
  parse-units      ,
  product-units,
  number-angle-product=,
  number-angle-separator=,
  arc-separator=,
  reset-math-version  = true,
  reset-text-shape    = true,
  reset-text-series   = true,
  reset-text-family   = true,
  text-family-to-math = false,
  text-series-to-math = false,
}"#);

  //======================================================================
  // Unit declarations
  //======================================================================
  six_raw_declarations(r#"
\DeclareSIUnit \kilogram { \kilo \gram }
\DeclareSIUnit \meter    { m }
\DeclareSIUnit \metre    { \meter }
\DeclareSIUnit \mole     { mol }
\DeclareSIUnit \second   { s }
\DeclareSIUnit \ampere   { A }
\DeclareSIUnit \kelvin   { K }
\DeclareSIUnit \candela  { cd }
\DeclareSIUnit \gram { g }
\DeclareSIPrefix \yocto { y } { -24 }
\DeclareSIPrefix \zepto { z } { -21 }
\DeclareSIPrefix \atto  { a } { -18 }
\DeclareSIPrefix \femto { f } { -15 }
\DeclareSIPrefix \pico  { p } { -12 }
\DeclareSIPrefix \nano  { n } { -9 }
\DeclareSIPrefix \micro { \SIUnitSymbolMicro } { -6 }
\DeclareSIPrefix \milli { m } { -3 }
\DeclareSIPrefix \centi { c } { -2 }
\DeclareSIPrefix \deci  { d } { -1 }
\DeclareSIPrefix \deca  { da } { 1 }
\DeclareSIPrefix \deka  { da } { 1 }
\DeclareSIPrefix \hecto { h }  { 2 }
\DeclareSIPrefix \kilo  { k }  { 3 }
\DeclareSIPrefix \mega  { M }  { 6 }
\DeclareSIPrefix \giga  { G }  { 9 }
\DeclareSIPrefix \tera  { T }  { 12 }
\DeclareSIPrefix \peta  { P }  { 15 }
\DeclareSIPrefix \exa   { E }  { 18 }
\DeclareSIPrefix \zetta { Z }  { 21 }
\DeclareSIPrefix \yotta { Y }  { 24 }
\DeclareSIUnit \becquerel     { Bq }
\DeclareSIUnit \celsius       { \SIUnitSymbolCelsius }
\DeclareSIUnit \degreeCelsius { \SIUnitSymbolCelsius }
\DeclareSIUnit \coulomb       { C }
\DeclareSIUnit \farad         { F }
\DeclareSIUnit \gray          { Gy }
\DeclareSIUnit \hertz         { Hz }
\DeclareSIUnit \henry         { H }
\DeclareSIUnit \joule         { J }
\DeclareSIUnit \katal         { kat }
\DeclareSIUnit \lumen         { lm }
\DeclareSIUnit \lux           { lx }
\DeclareSIUnit \newton    { N }
\DeclareSIUnit \ohm       { \SIUnitSymbolOhm }
\DeclareSIUnit \pascal    { Pa }
\DeclareSIUnit \radian    { rad }
\DeclareSIUnit \siemens   { S }
\DeclareSIUnit \sievert   { Sv }
\DeclareSIUnit \steradian { sr }
\DeclareSIUnit \tesla     { T }
\DeclareSIUnit \volt      { V }
\DeclareSIUnit \watt      { W }
\DeclareSIUnit \weber     { Wb }
\DeclareSIUnit \arcmin { \arcminute }
\DeclareSIUnit \arcminute { \SIUnitSymbolArcminute }
\DeclareSIUnit \arcsecond { \SIUnitSymbolArcsecond }
\DeclareSIUnit \day { d }
\DeclareSIUnit \degree { \SIUnitSymbolDegree }
\DeclareSIUnit \hectare { ha }
\DeclareSIUnit \hour    { h }
\DeclareSIUnit \litre   { l }
\DeclareSIUnit \liter   { L }
\DeclareSIUnit \minute  { min }
\DeclareSIUnit \percent { \% }
\DeclareSIUnit \tonne   { t }
\DeclareSIUnit \astronomicalunit { ua }
\DeclareSIUnit \atomicmassunit   { u }
\DeclareSIUnit \electronvolt     { eV }
\DeclareSIUnit \dalton           { Da }
\DeclareSIUnit \clight { c }
\DeclareSIUnit \electronmass { m }
\DeclareSIUnit \planckbar { \hbar }
\DeclareSIUnit \elementarycharge { e }
\DeclareSIUnit \bohr { a }
\DeclareSIUnit \hartree { E }
\DeclareSIUnit \angstrom     { \SIUnitSymbolAngstrom }
\DeclareSIUnit \bar          { bar }
\DeclareSIUnit \barn         { b }
\DeclareSIUnit \bel          { B }
\DeclareSIUnit \decibel      { \deci \bel }
\DeclareSIUnit \knot         { kn }
\DeclareSIUnit \mmHg         { mmHg }
\DeclareSIUnit \torr         { Torr }
\DeclareSIUnit \nauticalmile { M }
\DeclareSIUnit \neper        { Np }
\DeclareSIPrePower  \square  { 2 }
\DeclareSIPostPower \squared { 2 }
\DeclareSIPrePower  \cubic   { 3 }
\DeclareSIPostPower \cubed   { 3 }
\DeclareSIPrePower  \Square  { 2 }
\DeclareSIPrePower  \ssquare { 2 }
"#)?;

  //======================================================================
  // Abbreviation units (from siunitx-abbreviations.cfg)
  six_raw_declarations(r#"
\DeclareSIUnit \A  { \ampere }
\DeclareSIUnit \pA { \pico \ampere }
\DeclareSIUnit \nA { \nano \ampere }
\DeclareSIUnit \uA { \micro \ampere }
\DeclareSIUnit \mA { \milli \ampere }
\DeclareSIUnit \kA { \kilo \ampere }
\DeclareSIUnit \Hz  { \hertz }
\DeclareSIUnit \mHz { \milli \hertz }
\DeclareSIUnit \kHz { \kilo \hertz }
\DeclareSIUnit \MHz { \mega \hertz }
\DeclareSIUnit \GHz { \giga \hertz }
\DeclareSIUnit \THz { \tera \hertz }
\DeclareSIUnit \mol  { \mole }
\DeclareSIUnit \fmol { \femto \mole }
\DeclareSIUnit \pmol { \pico \mole }
\DeclareSIUnit \nmol { \nano \mole }
\DeclareSIUnit \umol { \micro \mole }
\DeclareSIUnit \mmol { \milli \mole }
\DeclareSIUnit \kmol { \kilo \mole }
\DeclareSIUnit \V  { \volt }
\DeclareSIUnit \pV { \pico \volt }
\DeclareSIUnit \nV { \nano \volt }
\DeclareSIUnit \uV { \micro \volt }
\DeclareSIUnit \mV { \milli \volt }
\DeclareSIUnit \kV { \kilo \volt }
\DeclareSIUnit \hl { \hecto \litre }
\DeclareSIUnit \l  { \litre }
\DeclareSIUnit \ml { \milli \litre }
\DeclareSIUnit \ul { \micro \litre }
\DeclareSIUnit \hL { \hecto \liter }
\DeclareSIUnit \L  { \liter }
\DeclareSIUnit \mL { \milli \liter }
\DeclareSIUnit \uL { \micro \liter }
\DeclareSIUnit \fg  { \femto \gram }
\DeclareSIUnit \pg  { \pico \gram }
\DeclareSIUnit \ng  { \nano \gram }
\DeclareSIUnit \ug  { \micro \gram }
\DeclareSIUnit \mg  { \milli \gram }
\DeclareSIUnit \g   { \gram }
\DeclareSIUnit \kg  { \kilo \gram }
\DeclareSIUnit \amu { \atomicmassunit }
\DeclareSIUnit \W   { \watt }
\DeclareSIUnit \uW  { \micro \watt }
\DeclareSIUnit \mW  { \milli \watt }
\DeclareSIUnit \kW  { \kilo \watt }
\DeclareSIUnit \MW  { \mega \watt }
\DeclareSIUnit \GW  { \giga \watt }
\DeclareSIUnit \J   { \joule }
\DeclareSIUnit \uJ  { \micro \joule }
\DeclareSIUnit \mJ  { \milli \joule }
\DeclareSIUnit \kJ  { \kilo \joule }
\DeclareSIUnit \eV  { \electronvolt }
\DeclareSIUnit \meV { \milli \electronvolt }
\DeclareSIUnit \keV { \kilo \electronvolt }
\DeclareSIUnit \MeV { \mega \electronvolt }
\DeclareSIUnit \GeV { \giga \electronvolt }
\DeclareSIUnit \TeV { \tera \electronvolt }
\DeclareSIUnit \kWh { \kilo \watt \hour }
\DeclareSIUnit \m  { \metre }
\DeclareSIUnit \pm { \pico \metre }
\DeclareSIUnit \nm { \nano \metre }
\DeclareSIUnit \um { \micro \metre }
\DeclareSIUnit \mm { \milli \metre }
\DeclareSIUnit \cm { \centi \metre }
\DeclareSIUnit \dm { \deci \metre }
\DeclareSIUnit \km { \kilo \metre }
\DeclareSIUnit \K { \kelvin }
\DeclareSIUnit \dB { \deci \bel }
\DeclareSIUnit \F  { \farad }
\DeclareSIUnit \fF { \femto \farad }
\DeclareSIUnit \pF { \pico \farad }
\DeclareSIUnit \N  { \newton }
\DeclareSIUnit \mN { \milli \newton }
\DeclareSIUnit \kN { \kilo \newton }
\DeclareSIUnit \MN { \mega \newton }
\DeclareSIUnit \Pa  { \pascal }
\DeclareSIUnit \kPa { \kilo \pascal }
\DeclareSIUnit \MPa { \mega \pascal }
\DeclareSIUnit \GPa { \giga \pascal }
\DeclareSIUnit \mohm { \milli \ohm }
\DeclareSIUnit \kohm { \kilo \ohm }
\DeclareSIUnit \Mohm { \mega \ohm }
\DeclareSIUnit \s  { \second }
\DeclareSIUnit \as { \atto \second }
\DeclareSIUnit \fs { \femto \second }
\DeclareSIUnit \ps { \pico \second }
\DeclareSIUnit \ns { \nano \second }
\DeclareSIUnit \us { \micro \second }
\DeclareSIUnit \ms { \milli \second }
\DeclareBinaryPrefix \kibi { Ki } { 10 }
\DeclareBinaryPrefix \mebi { Mi } { 20 }
\DeclareBinaryPrefix \gibi { Gi } { 30 }
\DeclareBinaryPrefix \tebi { Ti } { 40 }
\DeclareBinaryPrefix \pebi { Pi } { 50 }
\DeclareBinaryPrefix \exbi { Ei } { 60 }
\DeclareBinaryPrefix \zebi { Zi } { 70 }
\DeclareBinaryPrefix \yobi { Yi } { 80 }
\DeclareSIUnit \bit  { bit }
\DeclareSIUnit \byte { B }
"#)?;

  // Version-1 compatibility units (siunitx-version-1.cfg). Activated by
  // the `version-1-compatibility` package option. The v1.cfg file
  // declares ~65 v1-only unit aliases (BAR, Day, Gray, atomicmass,
  // arcmin, are, curie, gal, millibar, rad, rem, roentgen, micA, micg,
  // picm, micm, Sec, mics, cmc, cubiccentimetre, cubicdecimetre, etc.).
  // We always declare them — the names don't conflict with v3's
  // DeclareSIUnit set above, so the cost is just a few extra entries.
  // Driver: 2007.02084 \cubiccentimetre R=1 → R=0. Their commands are not siunitx's (`six_command_create`).
  assign_value("lx@six@surplus@units", true, None);
  six_raw_declarations(r#"
\DeclareSIUnit \BAR        { \bar }
\DeclareSIUnit \bbar       { \bar }
\DeclareSIUnit \Day        { \day }
\DeclareSIUnit \dday       { \day }
\DeclareSIUnit \Gray       { \gray }
\DeclareSIUnit \ggray      { \gray }
\DeclareSIUnit \atomicmass { \atomicmassunit }
\DeclareSIUnit \arcmin     { \arcminute }
\DeclareSIUnit \arcsec     { \arcsecond }
\DeclareSIUnit \are        { a }
\DeclareSIUnit \curie      { Ci }
\DeclareSIUnit \gal        { Gal }
\DeclareSIUnit \millibar   { \milli \bar }
\DeclareSIUnit \rad        { rad }
\DeclareSIUnit \rem        { rem }
\DeclareSIUnit \roentgen   { R }
\DeclareSIUnit \micA       { \micro \ampere }
\DeclareSIUnit \micmol     { \micro \mole   }
\DeclareSIUnit \micl       { \micro \litre  }
\DeclareSIUnit \micL       { \micro \liter  }
\DeclareSIUnit \nanog      { \nano  \gram   }
\DeclareSIUnit \micg       { \micro \gram   }
\DeclareSIUnit \picm       { \pico  \metre  }
\DeclareSIUnit \micm       { \micro \metre  }
\DeclareSIUnit \Sec        { \second }
\DeclareSIUnit \mics       { \micro \second }
\DeclareSIUnit \cmc        { \centi \metre \cubed }
\DeclareSIUnit \dmc        { \deci  \metre \cubed }
\DeclareSIUnit \cms        { \centi \metre \squared }
\DeclareSIUnit \centimetrecubed   { \centi \metre \cubed }
\DeclareSIUnit \centimetresquared { \centi \metre \squared }
\DeclareSIUnit \cubiccentimetre { \centi \metre \cubed }
\DeclareSIUnit \cubicdecimetre  { \deci \metre \cubed }
\DeclareSIUnit \squarecentimetre { \centi \metre \squared }
\DeclareSIUnit \squaremetre      { \metre \squared }
\DeclareSIUnit \squarekilometre  { \kilo \metre \squared }
\DeclareSIUnit \molar      { \mole \per \cubic \deci \metre }
\DeclareSIUnit \nb         { \nano \barn }
\DeclareSIUnit \pb         { \pico \barn }
\DeclareSIUnit \fb         { \femto \barn }
\DeclareSIUnit \ab         { \atto \barn }
\DeclareSIUnit \zb         { \zepto \barn }
\DeclareSIUnit \yb         { \yocto \barn }
% hep / particle-physics units — Perl siunitx.sty.ltxml L1795-1812.
% Activated by `\usepackage[alsoload=hep]{siunitx}` or
% `version-1-compatibility`. Driver: 1607.04783 (stage 19 RUST-
% REGRESSION: `\eVperc`/`\gauss`/`\nanobarn` undefined).
\DeclareSIUnit \gon        { gon }
\DeclareSIUnit \clight     { \text { \ensuremath { c } } }
\DeclareSIUnit \micron     { \micro \metre }
\DeclareSIUnit \mrad       { \milli \rad }
\DeclareSIUnit \gauss      { G }
\DeclareSIUnit \eVperc     { \eV \per \clight }
\DeclareSIUnit \nanobarn   { \nano \barn }
\DeclareSIUnit \picobarn   { \pico \barn }
\DeclareSIUnit \femtobarn  { \femto \barn }
\DeclareSIUnit \attobarn   { \atto \barn }
\DeclareSIUnit \zeptobarn  { \zepto \barn }
\DeclareSIUnit \yoctobarn  { \yocto \barn }
"#)?;
  assign_value("lx@six@surplus@units", false, None);

  // The meanings outside a unit `six_symbolic_create` gives `\highlight`, `\of`, `\tothe`, `\raiseto`, `\per` where the
  // document leaves them free at `\begin{document}`.
  DefMacro!("\\lx@six@outside@highlight{}", "#1");
  DefMacro!("\\lx@six@outside@of{}", "(#1)");
  DefMacro!("\\lx@six@outside@tothe{}", "\\textsuperscript{#1}");
  DefMacro!("\\lx@six@outside@raiseto{}", "\\textsuperscript{#1}");
  DefMacro!("\\lx@six@outside@per", "/");

  // Restore `~` to its normal ACTIVE (13) catcode after the expl3-backed
  // load. siunitx is an expl3 package; `\RequirePackage{expl3}` (above) plus
  // the `\ExplSyntaxOn` regime in our RawTeX blocks leave `~` at catcode 10
  // (SPACE), because Rust's `\ExplSyntaxOff` does not fully restore it (the
  // known partial-expl3-kernel gap). Real siunitx's `\ExplSyntaxOff` puts
  // `~` back to ACTIVE; xparse_sty.rs already does this same restore for its
  // own load. Without it, a LATER `\usepackage[english]{babel}` runs
  // `\initiate@active@char{~}` with `~` at catcode 10 → an
  // `expected:<relationaltoken>` cascade (Rust 86 / Perl 0 on 2204.05282;
  // minimal repro: `\usepackage{siunitx}\usepackage[english]{babel}`). Order-
  // sensitive: babel-before-siunitx was already fine. `~` is not part of the
  // expl3 LETTER set (unlike `_`/`:`), so this restore does not touch the
  // glossary-sensitive codepoint path.
  assign_catcode('~', Catcode::ACTIVE, Some(Scope::Global));
  // siunitx v3 expl3 API `\siunitx_number_format:nN {number} \tl` (siunitx.sty
  // `\siunitx_number_format:nN` — parses and formats the number into the token
  // list; zugferd.sty:415 rounds invoice amounts with it): the number text
  // is kept as written (the formatting options are presentation).
  RawTeX!(
    r"\ExplSyntaxOn
\cs_if_exist:NF \siunitx_number_format:nN
  { \cs_new_protected:Npn \siunitx_number_format:nN #1#2 { \tl_set:Nn #2 {#1} } }
\ExplSyntaxOff"
  );
});
