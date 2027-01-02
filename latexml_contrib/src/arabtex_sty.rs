//! arabtex.sty (no Perl binding): under `\setcode{utf8}` (utf8.sty:22) `\RL`/`\R`, `\<…>` and `arabtext`/`RLtext`
//! keep their Unicode text in logical order, past the glyph scanner (LAE's active letters ran `\unp@ck@token` away,
//! awrite.sty:391) and `\a@@Rsplit`'s splice (apatch.sty:1891). Witnesses 2003.09520 2511.14696 2310.14819 2608.13580.
use latexml_package::prelude::*;

/// The argument as `\test@special` reads it (apatch.sty:1105-1126): an active character ≥ U+0080 by its code point
/// (utfcode.sty:20-38 reads `` `#1 ``, never LAE's `\dal`), a `<` of any catcode a Roman insertion (arabtex.sty:490).
fn utf_text(tokens: Tokens) -> Tokens {
  Tokens::new(
    tokens
      .unlist()
      .into_iter()
      .map(|t| match t.get_catcode() {
        Catcode::ACTIVE | Catcode::OTHER if t.get_charcode() == u32::from('<') => {
          T_CS!("\\lx@arabtex@LR")
        },
        Catcode::ACTIVE if t.get_charcode() >= 0x80 => t.as_other(),
        _ => t,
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
  // The scanner deposits an ASCII byte itself (utfcode.sty:64, :74-75 `\utf@asci`): TeX never reads a `_` or `^` of the
  // Arabic text as a script, so in text it is the character typed, with no Error (2106.07540). `\lx@arabtex@roman`
  // ends that where the package hands the text back to LaTeX (`\unarab@codes`: abidir.sty:21, acmd.sty:304, :310).
  DefPrimitive!("\\lx@arabtex@@typed", {
    assign_value(
      latexml_engine::tex_math::WRITTEN_COPY,
      true,
      Some(Scope::Local),
    );
  });
  DefPrimitive!("\\lx@arabtex@roman", {
    assign_value(
      latexml_engine::tex_math::WRITTEN_COPY,
      false,
      Some(Scope::Local),
    );
  });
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
  \ifmmode\hbox{\lx@arabtex@typed\lx@arabtex@chars{#1}}%
  \else\leavevmode{\lx@arabtex@typed\lx@arabtex@chars{#1}}\fi}
\def\lx@arabtex@ins#1>{\lx@arabtex@check\leavevmode{\lx@arabtex@typed\lx@arabtex@chars{#1}\unskip}}
\def\lx@arabtex@LR{\ifmmode<\else\expandafter\lx@arabtex@@LR\fi}
\def\lx@arabtex@@LR#1>{{\rm\lx@arabtex@roman#1}}
\def\lx@arabtex@typed{\lx@arabtex@@typed\let\LR\lx@arabtex@LRarg\let\L\lx@arabtex@LRarg
  \lx@arabtex@latex@arg{footnote}\lx@arabtex@latex@arg{marginpar}}
\def\lx@arabtex@LRarg#1{{\lx@arabtex@roman#1}}
\def\lx@arabtex@latex@arg#1{\expandafter\ifx\csname lx@arabtex@latex@#1\endcsname\relax
  \expandafter\let\csname lx@arabtex@latex@#1\expandafter\endcsname\csname#1\endcsname
  \expandafter\def\csname lx@arabtex@roman@#1\endcsname{\@ifnextchar[{\lx@arabtex@opt@arg{#1}}{\lx@arabtex@@latex@arg{#1}{}}}%
  \expandafter\let\csname#1\expandafter\endcsname\csname lx@arabtex@roman@#1\endcsname\fi}
\def\lx@arabtex@opt@arg#1[#2]{\lx@arabtex@@latex@arg{#1}{[{#2}]}}
\def\lx@arabtex@@latex@arg#1#2#3{\csname lx@arabtex@latex@#1\endcsname#2{\lx@arabtex@roman#3}}
\def\lx@arabtex@text{\lx@arabtex@check\par\lx@arabtex@typed\let\\\newline\let\|\newline
  \let\endarabtext\par\let\endRLtext\par\let\endarabtex\par\lx@arabtex@env}
\def\lx@arabtex@install{\ifx\lx@arabtex@a@RL\@undefined\expandafter\lx@arabtex@@install\fi}
\def\lx@arabtex@@install{%
  \global\let\lx@arabtex@a@RL\a@RL
  \gdef\a@RL{\lx@arabtex@ifutf\lx@arabtex@RL\lx@arabtex@a@RL}%
  \global\let\lx@arabtex@a@ins\a@ins
  \gdef\a@ins{\lx@arabtex@ifutf{\ifmmode\expandafter\lx@arabtex@a@ins\else\expandafter\lx@arabtex@ins\fi}%
    \lx@arabtex@a@ins}%
  \gdef\a@c@setcode##1{\unarab@codes\setcode{##1}%
    \lx@arabtex@ifutf{\a@@par\lx@arabtex@text}{\lx@arabtex@roman\arab@tail}}%
  \lx@arabtex@env@utf{arabtext}\lx@arabtex@env@utf{RLtext}\lx@arabtex@env@utf{arabtex}}
\def\lx@arabtex@env@utf#1{%
  \expandafter\global\expandafter\let\csname lx@arabtex@raw@#1\expandafter\endcsname\csname#1\endcsname
  \expandafter\gdef\csname#1\endcsname{\lx@arabtex@ifutf{\lx@arabtex@text}{\csname lx@arabtex@raw@#1\endcsname}}}
\a@extend\document{\lx@arabtex@install}"
  );
});
