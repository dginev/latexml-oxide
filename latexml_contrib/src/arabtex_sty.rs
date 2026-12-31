//! arabtex.sty (no Perl binding): under `\setcode{utf8}` (utf8.sty:22) `\RL`/`\R`, `\<…>` and `arabtext`/`RLtext`
//! keep their Unicode text in logical order, past the glyph scanner (LAE's active letters ran `\unp@ck@token` away,
//! awrite.sty:391) and `\a@@Rsplit`'s splice (apatch.sty:1891). Witnesses 2003.09520 2511.14696 2310.14819 2608.13580.
use latexml_package::prelude::*;

/// The argument as `\test@special` reads it (apatch.sty:1105-1126): an active character ≥ U+0080 by its code point
/// (utfcode.sty:20-38 reads `` `#1 ``, never LAE's `\dal`), a `<` of any catcode a Roman insertion (arabtex.sty:490).
///
/// A `_` or `^` outside math is the character the author typed, as digits and Latin letters are (utfcode.sty:37-72
/// hands each to the transliteration, which is not modelled; TeX prints a filled box for `_`): no script Error
/// (2106.07540). Math (`$…$`, `\(…\)`) and the braced argument right after a control sequence are left as written.
fn utf_text(tokens: Tokens) -> Tokens {
  let (open, close) = (T_CS!("\\("), T_CS!("\\)"));
  let (mut in_math, mut after_cs, mut cs_group) = (false, false, 0_usize);
  Tokens::new(
    tokens
      .unlist()
      .into_iter()
      .map(|t| {
        let catcode = t.get_catcode();
        // Inside `\cs{…}` (a label, a key, `\ensuremath`) a script character is left alone.
        if cs_group > 0 || (after_cs && catcode == Catcode::BEGIN) {
          match catcode {
            Catcode::BEGIN => cs_group += 1,
            Catcode::END => cs_group -= 1,
            _ => {},
          }
        }
        after_cs = catcode == Catcode::CS;
        match catcode {
          Catcode::MATH => in_math = !in_math,
          Catcode::CS if t == open => in_math = true,
          Catcode::CS if t == close => in_math = false,
          _ => {},
        }
        let as_typed = !in_math && cs_group == 0;
        match catcode {
          Catcode::ACTIVE | Catcode::OTHER if t.get_charcode() == u32::from('<') => {
            T_CS!("\\lx@arabtex@LR")
          },
          Catcode::ACTIVE if t.get_charcode() >= 0x80 => t.as_other(),
          Catcode::SUB if as_typed => T_CS!("\\textunderscore"),
          Catcode::SUPER if as_typed => T_CS!("\\textasciicircum"),
          _ => t,
        }
      })
      .collect(),
  )
}

/// An environment's body as `\test@token` meets it (arabtex.sty:291-293): up to the first `\end` it did not open, its
/// own or a wrapper's (`\newenvironment{ar}{\begin{arabtext}}{\end{arabtext}}`, whose `\endar` holds the
/// `\end{arabtext}`); that `\end` is put back. A `\begin…\end` pair inside is body.
fn read_text_body() -> Result<Vec<Token>> {
  let (begin, end) = (T_CS!("\\begin"), T_CS!("\\end"));
  let mut body = Vec::new();
  let mut open: Vec<String> = Vec::new();
  while let Some(token) = read_token()? {
    if token != begin && token != end {
      body.push(token);
      continue;
    }
    let env = read_arg(ExpansionLevel::Off)?;
    let name = env.to_string();
    let closes = token == end && open.last() != Some(&name);
    let mut group = vec![token, T_BEGIN!()];
    group.extend(env.unlist());
    group.push(T_END!());
    if closes {
      unread_vec(group);
      break;
    }
    if token == begin {
      open.push(name);
    } else {
      open.pop();
    }
    body.extend(group);
  }
  Ok(body)
}

LoadDefinitions!({
  // alatex.sty:105-120 replaces `\end` and `\begin` with LaTeX2e's old pair, whose `\@ifundefined{#1}` misses an
  // environment a binding defines only as `\begin{name}` (lstlisting) and whose `\end` a verbatim reader
  // (verbatim.sty's `comment`) never meets: the rest of the paper was lost (2504.05154, 1212.3393). The kernel's pair
  // stays, its `\end` ending with `\a@endx`'s `\if@ignore` test (latex.ltx:15392); alatex's `\end` serves the Arabic
  // environments.
  Let!("\\lx@arabtex@kernel@begin", "\\begin");
  Let!("\\lx@arabtex@kernel@end", "\\end");
  InputDefinitions!("arabtex", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  Let!("\\lx@arabtex@end", "\\end");
  Let!("\\begin", "\\lx@arabtex@kernel@begin");
  Let!("\\end", "\\lx@arabtex@kernel@end");
  // In Arabic mode the scanner runs `\a@c@begin` and `\a@c@end` (acmd.sty:44-47, :163), whose environments close with
  // alatex's `\end` and continue scanning (`\a@endy`, alatex.sty:125-135): a transliterated `arabtext` with a
  // `center` inside (1108.0452). arabtex.sty:329's `\RLtext` and `\arabtex` are copies of `\arabtext`; the tail
  // alatex's `\begin` gave the environment (`\aftergroup\a@endx`, alatex.sty:119) comes with its `\end`.
  RawTeX!(
    r"\def\lx@arabtex@alatex@end#1{%
  \expandafter\let\csname lx@arabtex@alatex@#1\expandafter\endcsname\csname#1\endcsname
  \expandafter\def\csname#1\endcsname{\let\end\lx@arabtex@end\aftergroup\a@endx\csname lx@arabtex@alatex@#1\endcsname}}
\lx@arabtex@alatex@end{arabtext}\lx@arabtex@alatex@end{RLtext}\lx@arabtex@alatex@end{arabtex}"
  );
  DefMacro!("\\lx@arabtex@chars{}", sub[(text)] { Ok(utf_text(text)) });
  DefMacro!("\\lx@arabtex@env", {
    Ok(utf_text(Tokens::new(read_text_body()?)))
  });
  // Under utf8 the transliteration (`\transtrue`, `\arabfalse`; abidir.sty:71-72) is not modelled.
  DefPrimitive!("\\lx@arabtex@notrans", {
    Warn!(
      "unexpected",
      "arabtex",
      "transliteration is not supported under \\setcode{utf8}; the Arabic text is kept"
    );
  });
  // Installed after apatch.sty:36-38 reads itself again at `\document`; the scanner is tested at the call (2511.14696).
  // A `\setcode` inside the environment (the scanner's `\a@c@…`, acmd.sty:18-49): what follows is read in the new code,
  // the line scanned so far put out first where that code is utf8's (2312.08032).
  // `\<` keeps `<` in math and its `\unskip` (arabtex.sty:514, :535); `\\` and `\|` break lines (:302); `\RL`
  // in math is a box (abidir.sty:76-78 `\ifinner`). Run once, should `\document` run again.
  RawTeX!(
    r"\def\lx@arabtex@ifutf{\ifx\a@scan\utfc@scan\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\def\lx@arabtex@check{\iftrans\lx@arabtex@notrans\else\ifarab\else\lx@arabtex@notrans\fi\fi}
\def\lx@arabtex@RL#1{\lx@arabtex@check
  \ifmmode\hbox{\lx@arabtex@chars{#1}}\else\leavevmode{\lx@arabtex@chars{#1}}\fi}
\def\lx@arabtex@ins#1>{\lx@arabtex@check\leavevmode{\lx@arabtex@chars{#1}\unskip}}
\def\lx@arabtex@LR{\ifmmode<\else\expandafter\lx@arabtex@@LR\fi}
\def\lx@arabtex@@LR#1>{{\rm#1}}
\def\lx@arabtex@text{\lx@arabtex@check\par\let\\\newline\let\|\newline
  \let\endarabtext\par\let\endRLtext\par\let\endarabtex\par\lx@arabtex@env}
\def\lx@arabtex@install{\ifx\lx@arabtex@a@RL\@undefined\expandafter\lx@arabtex@@install\fi}
\def\lx@arabtex@@install{%
  \global\let\lx@arabtex@a@RL\a@RL
  \gdef\a@RL{\lx@arabtex@ifutf\lx@arabtex@RL\lx@arabtex@a@RL}%
  \global\let\lx@arabtex@a@ins\a@ins
  \gdef\a@ins{\lx@arabtex@ifutf{\ifmmode\expandafter\lx@arabtex@a@ins\else\expandafter\lx@arabtex@ins\fi}%
    \lx@arabtex@a@ins}%
  \gdef\a@c@setcode##1{\unarab@codes\setcode{##1}\lx@arabtex@ifutf{\a@@par\lx@arabtex@text}\arab@tail}%
  \lx@arabtex@env@utf{arabtext}\lx@arabtex@env@utf{RLtext}\lx@arabtex@env@utf{arabtex}}
\def\lx@arabtex@env@utf#1{%
  \expandafter\global\expandafter\let\csname lx@arabtex@raw@#1\expandafter\endcsname\csname#1\endcsname
  \expandafter\gdef\csname#1\endcsname{\lx@arabtex@ifutf{\lx@arabtex@text}{\csname lx@arabtex@raw@#1\endcsname}}}
\a@extend\document{\lx@arabtex@install}"
  );
});
