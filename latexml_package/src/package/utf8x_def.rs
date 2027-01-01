//! utf8x.def — ucs's UTF-8 input encoding.
//!
//! Perl: utf8x.def.ltxml, "a copy of utf8.def.ltxml for now": the utf8 binding, then what utf8x.def adds over utf8.def.
use super::inputenc_sty::utf8_char_tokens;
use crate::prelude::*;

/// utf8x.def:34-45's `\unichar{<number>}`, defined where ucs is not loaded (:19): the code is a TeX number
/// (`\count@#1\relax`), 127 and below typeset as `\char`, above as utf8.def's reader yields it (`\parse@XML@charref`).
/// ucs's own `\unichar` (ucs.sty:627) is the contrib ucs binding's.
fn define_unichar() -> Result<()> {
  RawTeX!(
    r"\protected\def\unichar#1{\begingroup\count@#1\relax
  \expandafter\endgroup\expandafter\lx@utfviii@unichar\expandafter{\the\count@}}"
  );
  DefMacro!("\\lx@utfviii@unichar{}", sub[(code)] {
    let code: i64 = code.to_string().parse().unwrap_or(0);
    if code < 0 {
      // `\char` of a negative code: tex.web:8629-8635 `scan_char_num`, which recovers with 0.
      Error!("unexpected", "\\unichar", s!("\\unichar{{{code}}}: Bad character code ({code})"));
      return Ok(Tokenize!(r"\char0\relax"));
    }
    if code <= 127 {
      return Ok(Tokenize!(TeXString::assembled(s!("\\char{code}\\relax"))));
    }
    match u32::try_from(code).ok().and_then(char::from_u32) {
      Some(ch) => Ok(utf8_char_tokens(ch)),
      None => {
        Error!("unexpected", "\\unichar", s!("\\unichar{{{code}}}: no Unicode character has this code"));
        Ok(Tokens::default())
      }
    }
  });
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  utf8_def::load_definitions()?;
  if !package_loaded("ucs") {
    define_unichar()?;
  }
  // utf8x.def:62 `\ifx\@nodocument\relax\else\AtEndOfPackage{\RequirePackage{ucs}}\fi`, which TL 2025's utf8x.def
  // reaches only with ucs already loaded, and its older versions always. ucs's binding carries its commands and none
  // of its processing, so a document of that era keeps `\PrerenderUnicode` (0706.2600, 0908.2125, 1305.0499).
  // OXIDIZED_DESIGN_DIVERGENCES #1305, KNOWN_PERL_ERRORS #1459. That load is ours, so it is not recorded: csquotes.sty:45
  // refuses a document with ucs (2411.08252, 2608.26234), and its own `\usepackage{ucs}` still loads it.
  RawTeX!(r"\ifx\@nodocument\relax\else\AtEndOfPackage{\lx@utfviiix@ucs}\fi");
  DefPrimitive!("\\lx@utfviiix@ucs", {
    if !package_loaded("ucs") {
      RequirePackage!("ucs");
      unmark_loaded("ucs.sty");
    }
  });
});
