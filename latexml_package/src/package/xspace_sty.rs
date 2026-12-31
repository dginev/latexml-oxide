use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: \xspace reads the next token. If it's NOT in a set of
  // "no-space" tokens, insert a space. The no-space set includes:
  // T_BEGIN, T_END, punctuation (.,:;!?/')-~), and certain CS tokens.
  // This makes \No\xspace produce "No " before words but "No." before periods.
  // Perl kind is DefMacro with a gullet-reading sub body; Rust DefPrimitive
  // reads + unreads at stomach time. WISDOM #44: this is NOT a universal
  // equivalence — `\xspace` inside `\edef` would behave differently (Perl
  // expands at \edef time; Rust freezes the CS). Safe in practice because
  // `\xspace` call sites are post-expansion text-mode position.
  DefPrimitive!("\\xspace", {
    let next = read_token()?;
    // No next token (the end of a box's argument, `\text{GeV\xspace}`, where TeX reads the `}`) adds no space
    // either (Perl xspace.sty.ltxml:29-34; hepunits 1.1.1's units, 1104.2893).
    let is_no_space = next.as_ref().map(|t| {
      // xspace.sty:97 spaces before a letter, implicit ones too (`\ifcat\noexpand\@let@token @`), before it
      // `\ifx`s the next token against each added exception (:114-123; hyperref.sty:4068-4081's
      // `\Hy@xspace@end,\hyper@linkend,\hyper@anchorend`; onedown.sty:58's `T J Q K A` never match).
      if is_letter_meaning(t) {
        return false;
      }
      if added_exceptions().iter().any(|e| x_equals(t, e)) {
        return true;
      }
      let cc = t.get_catcode();
      // T_BEGIN ({) and T_END (}) suppress space (Perl: @XSPACES includes T_BEGIN, T_END)
      if matches!(cc, Catcode::BEGIN | Catcode::END) {
        return true;
      }
      // A PENDING SPACE TOKEN suppresses too — xspace.sty:49 lists `\@sptoken`
      // (LaTeX's `\let` alias of a catcode-10 space) among the exceptions, so
      // `\bazA[x] and` (space token survives after a `]`-delimited argument, or
      // after amsgen's non-space-skipping `\new@ifnextchar`) gets ONE space.
      // Perl's @XSPACES compares against the literal CS `\@sptoken`, never a
      // space token, so it doubles the space (pdflatex-probed: single space).
      // Witness: glossaries `\gls{potato} and` (structure/glossary golden).
      if cc == Catcode::SPACE {
        return true;
      }
      // CS tokens: \/, \ , \xspace, \space, \@sptoken, \@xobeysp
      if cc == Catcode::CS {
        return t.with_str(|s| matches!(s,
          "\\/"|"\\ "|"\\xspace"|"\\space"|"\\@sptoken"|"\\@xobeysp"|"\\lx@number@end"
        ));
      }
      // Punctuation and special characters
      t.with_str(|s| matches!(s,
        "." | "," | ":" | ";" | "!" | "?" | "/" | "'" | ")" | "-" | "~"
        | "\u{00A0}" // non-breaking space
      ))
    }).unwrap_or(true);
    if let Some(tok) = next {
      unread(Tokens!(tok));
    }
    if !is_no_space {
      // Insert a space token
      unread(Tokens!(T_SPACE!()));
    }
  });

  // xspace.sty:57-59: `\xspaceaddexceptions` appends to `\@xspace@exceptions@tlp`, which here holds only the added
  // exceptions (the sty's own list is the primitive's above, Perl's @XSPACES). Removing one is not modeled. Definers,
  // not RawTeX: a subfile's preamble loads xspace mid-paragraph (repro loader/subfile_preamble).
  DefMacro!("\\@xspace@exceptions@tlp", "");
  DefMacro!("\\xspaceaddexceptions", "\\g@addto@macro\\@xspace@exceptions@tlp");
  def_macro_noop("\\xspaceremoveexception{}")?;
});

/// A catcode-11 token, or a control sequence `\let` to one: what `\ifcat\noexpand\@let@token @` calls a letter.
fn is_letter_meaning(t: &Token) -> bool {
  match t.get_catcode() {
    Catcode::LETTER => true,
    cc if cc.is_active_or_cs() => {
      matches!(lookup_meaning(t), Some(Stored::Token(ref m)) if m.get_catcode() == Catcode::LETTER)
    },
    _ => false,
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
