use latexml_package::{package::inputenc_sty::utf8_char_tokens, prelude::*};

/// What ucs's `\unichar` typesets for `code` (ucs.sty:254-256 `\uni@char`): uni-0.def's text command for the eleven
/// ASCII codes it maps to one (:9-102), a space for 32 (:5), another of 33-126 as `\textascii` the character itself
/// (ucsencs.def:80-82), and the Unicode character above. A control code (0-31, 127-159), a surrogate, a negative code
/// or one past U+10FFFF is ucs.sty:553's "Unknown Unicode character" Error, a repeat of it ucs.sty:558's "appeared
/// again" Warning (the `missing-unicode-warned-<n>` flag, :549-552), with the `[U+…]` placeholder both times
/// (:251-253 `\unicode@invalidglyph`). An unassigned or private-use code (U+0378, U+E000) ucs errs on too; we print it.
fn ucs_unichar_tokens(code: i64) -> Result<Tokens> {
  let text_command = match code {
    34 => Some("\\textquotedbl"),
    39 => Some("\\textquoteright"),
    60 => Some("\\textless"),
    62 => Some("\\textgreater"),
    92 => Some("\\textbackslash"),
    94 => Some("\\textasciicircum"),
    95 => Some("\\textunderscore"),
    123 => Some("\\textbraceleft"),
    124 => Some("\\textbar"),
    125 => Some("\\textbraceright"),
    126 => Some("\\textasciitilde"),
    _ => None,
  };
  if let Some(cs) = text_command {
    return Ok(Tokens!(T_CS!(cs)));
  }
  let ch = match u32::try_from(code).ok().and_then(char::from_u32) {
    Some(' ') => return Ok(Tokens!(T_SPACE!())),
    Some(ch) if !ch.is_control() => ch,
    _ => {
      let hex = if code < 0 {
        String::new()
      } else {
        format!("{code:04X}")
      };
      let flag = s!("missing-unicode-warned-{code}");
      if lookup_bool(&flag) {
        Warn!(
          "unexpected",
          "\\unichar",
          s!("Unknown character {code} = 0x{hex} appeared again.")
        );
      } else {
        assign_value(&flag, true, Some(Scope::Global));
        // The file is ucs.sty:541-542's `uni-\number\count255.def`, `\divide` truncating toward zero as `/` does.
        Error!(
          "unexpected",
          "\\unichar",
          s!(
            "Unknown Unicode character {code} = U+{hex}, possibly declared in uni-{}.def.",
            code / 256
          )
        );
      }
      return Ok(Tokenize!(TeXString::assembled(s!(
        "{{\\texttt{{[U+{hex}]}}}}"
      ))));
    },
  };
  Ok(if ch.is_ascii() {
    Tokens!(CharToken!(ch))
  } else {
    utf8_char_tokens(ch)
  })
}

#[rustfmt::skip]
LoadDefinitions!({
  // ucs.sty:155-156 `\SetUnicodeOption[<priority>]{<option>}`.
  def_macro_noop("\\SetUnicodeOption[]{}")?;
  DefMacro!("\\unicodevirtual{}", "#1");
  def_macro_noop("\\unicodecombine")?;

  // ucs.sty:627 `\let\unichar\uni@char`, :254-256 `\number#1`: a decimal code (a TeX number).
  RawTeX!(
    r"\protected\def\unichar#1{\begingroup\count@#1\relax
  \expandafter\endgroup\expandafter\lx@ucs@unichar\expandafter{\the\count@}}"
  );
  DefMacro!("\\lx@ucs@unichar{}", sub[(code)] {
    let code: i64 = code.to_string().parse().unwrap_or(0);
    ucs_unichar_tokens(code)
  });

  // `\DeclareUnicodeCharacterAsOptional` forwards to `\DeclareUnicodeCharacter`, dropping the second argument (the
  // optional alternative rendering, which we don't use).
  DefMacro!(
    "\\DeclareUnicodeCharacterAsOptional{}{}{}",
    "\\DeclareUnicodeCharacter{#1}{#3}"
  );
  // Shadow `\DeclareUnicodeCharacter` with a hex-strip pass: trims the optional leading `"` before calling the saved
  // original.
  Let!("\\@saved@DeclareUnicodeCharacter", "\\DeclareUnicodeCharacter");
  DefMacro!("\\DeclareUnicodeCharacter Expanded {}", sub[(hexcode, expansion)] {
    let mut hex = hexcode.to_string();
    if hex.starts_with('"') { hex.remove(0); }
    let mut out: Vec<Token> = vec![
      T_CS!("\\@saved@DeclareUnicodeCharacter"),
      T_OTHER!(hex),
      T_BEGIN!(),
    ];
    out.extend(expansion.unlist());
    // ucs typesets the glyph macro inside its own tests (`\uni@char`, ucs.sty:254-285; `\uc@checkopt@stick`), so the
    // macro finds their `\fi` behind it, never the document's next token: `\@empty` stands there, and expands away.
    out.extend([T_CS!("\\@empty"), T_END!()]);
    Ok(Tokens::new(out))
  });

  def_macro_noop("\\DeclareUnicodeOption[]{}")?;
  def_macro_noop("\\LinkUnicodeOptionToPkg{}{}")?;
  def_macro_noop("\\PreloadUnicodePage{}")?;
  // ucs.sty:591-592 `\PrerenderUnicode*{<text>}`: the star prerenders `\unichar` codes too.
  def_macro_noop("\\PrerenderUnicode OptionalMatch:* {}")?;
  // ucs.sty:665-675; babel's vietnamese.ldf calls `\UCSProtectionIeC` (2104.02256, 2206.09600, 2611.18961).
  RawTeX!(
    r"\def\UnicodeCharFilter#1{\let\unicode@charfilter=#1}
\def\UCSProtectionNone{\def\ucs@protected@unichar{}\UnicodeCharFilter\@firstofone}
\def\UCSProtectionIeC{\def\ucs@protected@unichar{}\UnicodeCharFilter\IeC}
\def\UCSProtectionUnichar{\def\ucs@protected@unichar##1{\ifx\protect\@typeset@protect}\UnicodeCharFilter\@firstofone}
\UCSProtectionIeC"
  );
});
