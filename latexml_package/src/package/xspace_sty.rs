use latexml_core::definition::origin::DefinitionOrigin;

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // xspace.sty:92-111 `\@xspace`: a letter behind it takes the space; an exception takes none; what TeX expands there is
  // expanded and looked at again; anything else takes the space. Perl's expandable `\xspace` (xspace.sty.ltxml:27-34)
  // reads one token; a DefPrimitive here, as the sty's `\futurelet` is not expandable (WISDOM #44).
  DefPrimitive!("\\xspace", {
    let space = loop {
      // No next token (the end of a box's argument, `\text{GeV\xspace}`, where TeX reads the `}`) adds no space
      // either (Perl xspace.sty.ltxml:29-34; hepunits 1.1.1's units, 1104.2893).
      let Some(next) = read_token()? else { break false };
      // (:97, a letter, implicit ones too, before the exceptions; onedown.sty:58's `T J Q K A` never match)
      let exception = meant(&next).get_catcode() != Catcode::LETTER && is_exception(&next);
      if exception || !expands_behind(&next)? || !expand_once_partial(next)? {
        unread_one(next);
        break !exception;
      }
    };
    if space {
      unread_one(T_SPACE!());
    }
  });

  // xspace.sty:57-59: `\xspaceaddexceptions` appends to `\@xspace@exceptions@tlp`, which here holds only the added
  // exceptions (the sty's own list is the primitive's above, Perl's @XSPACES). Removing one is not modeled. Definers,
  // not RawTeX: a subfile's preamble loads xspace mid-paragraph (repro loader/subfile_preamble).
  DefMacro!("\\@xspace@exceptions@tlp", "");
  DefMacro!("\\xspaceaddexceptions", "\\g@addto@macro\\@xspace@exceptions@tlp");
  def_macro_noop("\\xspaceremoveexception{}")?;
});

/// The commands among the exceptions (xspace.sty:47-52), compared by meaning.
const COMMANDS: [&str; 7] = [
  "\\/",
  "\\ ",
  "\\space",
  "\\@xobeysp",
  "\\footnote",
  "\\footnotemark",
  "\\xspace",
];

/// Is `t` an exception (`\@xspace@exceptions@tlp`, xspace.sty:47-52; `\ifx`ed, :114-123)?
fn is_exception(t: &Token) -> bool {
  // (what `\xspaceaddexceptions` added: hyperref.sty:4068-4081's `\Hy@xspace@end,\hyper@linkend,\hyper@anchorend`)
  if added_exceptions().iter().any(|e| x_equals(t, e)) {
    return true;
  }
  if t.get_catcode().is_active_or_cs() && COMMANDS.iter().any(|cs| x_equals(t, &T_CS!(*cs))) {
    return true;
  }
  let t = meant(t);
  match t.get_catcode() {
    // `\bgroup\egroup\@sptoken`: a brace, and a pending space token (after a `]`-delimited argument, `\bazA[x] and`),
    // which Perl doubles (pdflatex: one space; glossaries' `\gls{potato} and`, structure/glossary golden)
    Catcode::BEGIN | Catcode::END | Catcode::SPACE => true,
    // (`\xspace@check@icr`, latex.ltx:14207, ends `\textit`'s argument: `\textit{\foo}.`; by name, as ours is empty)
    Catcode::CS => t.with_str(|s| s == "\\check@icr"),
    // Punctuation, and the non-breaking space
    _ => t.with_str(|s| {
      matches!(
        s,
        "." | "," | ":" | ";" | "!" | "?" | "/" | "'" | ")" | "-" | "~" | "\u{00A0}"
      )
    }),
  }
}

/// Does `\xspace` expand `t` to look behind it (xspace.sty:106-109)? A conditional's `\fi` or `\else`, `\expandafter`, and
/// the document's or a raw file's macros. A macro of LaTeXML's own is not the text TeX expands there and may stand for an
/// unexpandable token of TeX's, which takes the space: `\lx@empty` for the `\null` after a number (latex.ltx:14910).
fn expands_behind(t: &Token) -> Result<bool> {
  Ok(lookup_definition(t)?.is_some_and(|defn| {
    defn.is_expandable()
      && !defn.peeks_by_futurelet()
      && (defn.get_conditional_type().is_some()
        || x_equals(t, &T_CS!("\\expandafter"))
        || matches!(
          defn.get_origin(),
          DefinitionOrigin::File | DefinitionOrigin::Document
        ))
  }))
}

/// The character a control sequence was `\let` to (`\bgroup`, `\@sptoken`), which TeX's `\ifcat` and `\ifx` compare; else
/// `t` itself.
fn meant(t: &Token) -> Token {
  match lookup_meaning(t) {
    Some(Stored::Token(m)) if t.get_catcode().is_active_or_cs() => m,
    _ => *t,
  }
}

/// The tokens `\xspaceaddexceptions` added (`\@xspace@exceptions@tlp`'s body).
fn added_exceptions() -> Vec<Token> {
  match lookup_definition(&T_CS!("\\@xspace@exceptions@tlp")) {
    Ok(Some(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.unlist_ref().to_vec(),
      _ => Vec::new(),
    },
    _ => Vec::new(),
  }
}
