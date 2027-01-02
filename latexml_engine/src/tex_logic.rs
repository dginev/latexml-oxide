//! TeX Logic
//!
//! Core TeX Implementation for LaTeXML

use crate::prelude::*;

/// Whether `token` is the kernel's paragraph end where LaTeX makes it the macro `\para_end:` (latex.ltx:9134-9136: `\par`,
/// `\@@par`, `\endgraf` and their `\let` copies): TeX expands it, so `\if`, `\ifcat`, `\noexpand` and `\meaning` treat it
/// as a macro. The names the format keeps for the primitive (:9130, :9133) share its meaning here and are no macro.
pub fn is_latex_par_macro(token: &Token) -> bool {
  token.get_catcode() == Catcode::CS
    && x_equals(token, &T_CS!("\\lx@normal@par"))
    && has_meaning(&T_CS!("\\para_end:"))
    && !token.with_str(|name| matches!(name, "\\tex_par:D" | "\\para_raw_end:" | "\\RawParEnd"))
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Logic Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  //======================================================================
  // Basic logic
  //----------------------------------------------------------------------
  // \iftrue           c  is a conditional which is always true.
  // \iffalse          c  is a conditional which is always false.
  // \else             c  begins the false part of a conditional.
  // \fi               c  is the concluding command of a conditional.
  // \or               c  separates cases in an \ifcase conditional.
  DefConditional!("\\iftrue", { true });
  DefConditional!("\\iffalse", { false });
  DefConditional!("\\else"); // BUILT-IN to Definition
  DefConditional!("\\or"); // BUILT-IN to Definition
  DefConditional!("\\fi"); // BUILT-IN to Definition

  //======================================================================
  // Token testing
  //----------------------------------------------------------------------
  // \if               c  tests if two tokens have the same character codes (i.e., values 0-256).
  // \ifx              c  tests if two tokens are the same.
  // \ifcat            c  tests if two tokens have the same category codes (i.e., values 0-16).
  DefParameterType!(ExpandedIfToken, sub[_inner, _extra] {
    let token_opt = read_x_token(Some(false), true, None)?;
    match token_opt {
      // LaTeX's `\par` is the macro `\para_end:` (latex.ltx:9088-9108), ours a primitive: the test reads what `get_x_token`
      // (tex.web §506) finds, `\scan_stop:` and then `\tex_unskip:D` in a paragraph (its end stays to be run), nothing more
      // in an `\hbox`, `\tex_par:D` elsewhere. A `\noexpand`ed one comes marked and is no match. Witness 2406.02505.
      Some(t) if is_latex_par_macro(&t) => {
        if lookup_mode() == pin!("horizontal") {
          unread_one(t);
        } else if !mode_ends_with("restricted_horizontal") {
          unread_one(T_CS!("\\relax"));
        }
        T_CS!("\\relax")
      },
      Some(t) => t,
      None => {
        Error!("expected", "ExpandedIfToken",
          "conditional expected a token argument, came back empty. Falling back to \\lx@empty");
        T_CS!("\\lx@empty")
      }}
  });

  DefConditional!("\\if ExpandedIfToken ExpandedIfToken", sub[(left,right)] {
    left.get_charcode() == right.get_charcode()
  });
  DefConditional!("\\ifx NormalToken NormalToken", sub[(left,right)] { x_equals(&left, &right) });
  DefConditional!("\\ifcat ExpandedIfToken ExpandedIfToken", sub[(left,right)] {
    left.get_catcode() == right.get_catcode()
  });

  //======================================================================
  // Number testing
  //----------------------------------------------------------------------
  // \ifnum            c  compares two integers.
  // \ifodd            c  tests for an odd integer.
  // \ifcase           c  begins a multi-case conditional.
  // Perl (2026-03-18): Relation parameter type = skip spaces + readXToken (for <, =, >)
  DefConditional!("\\ifnum Number Relation Number", sub[(u,rel,v)] {
    compare(u.value_of(), rel, v.value_of())
  });
  // Perl TeX_Logic.pool.ltxml:83 `sub { $_[1]->valueOf % 2; }` — Perl's `%`
  // returns a result with the divisor's sign, so a negative odd value yields
  // `1` (true). Rust's `%` is truncated (`-23 % 2 == -1`), so the faithful
  // translation must test `!= 0`, NOT `== 1` — matching TeX's sign-independent
  // oddness (LSB set). The `== 1` form wrongly classified every negative odd
  // integer as even, which broke expl3 l3regex: `\__regex_if_in_class:` is
  // `\if_int_odd:w \l__regex_mode_int`, and the cs-mode class state is the
  // negative odd int `-23` (cs-mode `-2` with a `3` digit appended on entering
  // a `[...]` class) — so `\c{[...]}` patterns (e.g. datatool-base.sty) lost
  // their class, leaving an unclosed `\if_false:{\fi:}` brace trick.
  DefConditional!("\\ifodd Number", sub[(u)] {
    u.value_of() % 2 != 0
  });
  DefConditional!("\\ifcase Number");

  //======================================================================
  // Dimension testing
  //----------------------------------------------------------------------
  // \ifdim            c  compares two dimensions.
  DefConditional!("\\ifdim Dimension Relation Dimension", sub[(u,rel,v)] {
    compare(u.value_of(), rel, v.value_of())
  });

  //======================================================================
  // Box testing
  //----------------------------------------------------------------------
  // \ifhbox           c  is true if a box register contains an \hbox.
  // \ifvbox           c  is true if a box register contains a \vbox.
  // \ifvoid           c  is true if a box register is void.
  //
  // Perl TeX_Logic.pool.ltxml L111-113: \ifvoid / \ifhbox / \ifvbox.
  DefConditional!("\\ifvoid Number", sub[(arg)] { classify_box(arg)?.is_empty() });
  DefConditional!("\\ifhbox Number", sub[(arg)] { classify_box(arg)? == "hbox" });
  DefConditional!("\\ifvbox Number", sub[(arg)] { classify_box(arg)? == "vbox" });

  //======================================================================
  // Mode testing
  //----------------------------------------------------------------------
  // \ifhmode          c  is true if TeX is in horizontal or restricted horizontal mode.
  // \ifinner          c  is true if TeX is in internal vertical, restricted horizontal, or
  // nondisplay math mode. \ifmmode          c  is true if TeX is in math or display math mode.
  // \ifvmode          c  is true if TeX is in vertical or internal vertical mode.

  DefConditional!("\\ifvmode", { mode_ends_with("vertical") });
  DefConditional!("\\ifhmode", { mode_ends_with("horizontal") });
  // tex.web §211: inner = a box or non-display-math interior. The frame-bound
  // `INNER_BOX` flag (stomach.rs `begin_mode_opt`) carries that sign; the
  // former mode-string test read the document body's `internal_vertical`
  // galley as inner (Perl TeX_Logic.pool:127 identical).
  DefConditional!("\\ifinner", { lookup_bool_sym(pin!("INNER_BOX")) });
  // Perl: LookupValue('MODE') =~ /math$/
  DefConditional!("\\ifmmode", { mode_ends_with("math") });

  //======================================================================
  // I/O testing
  //----------------------------------------------------------------------
  // \ifeof c tests for the end of a file .
  DefConditional!("\\ifeof Number", sub[(port)] {
    with_value(&s!("input_file:{}", port), |val_opt|
      if let Some(Stored::Mouth(mouth)) = val_opt {
        mouth.borrow().at_eof()
      } else {
        true
      })
  });
});

pub(crate) fn compare(u: i64, rel: Token, v: i64) -> Result<bool> {
  // NOTE: One would expect this to be best written as an advanced match state::ent
  // however, due to the shallow comparison of Cow<str> the Cow::Borrowed("<") and
  // Cow::Owned("<") variants will NOT be equal via a destructuring match.
  // However, since we've defined our own PartialEq trait over Token, an equality comparison
  // will produce the right behavior
  if rel == T_OTHER!("<") || rel == T_CS!("\\@@<") {
    Ok(u < v)
  } else if rel == T_OTHER!("=") {
    Ok(u == v)
  } else if rel == T_OTHER!(">") || rel == T_CS!("\\@@>") {
    Ok(u > v)
  } else {
    let message = s!(
      "Expected a relational token for comparision. Got {:?} (cc {:?})",
      rel,
      rel.get_catcode()
    );
    // The error cap's Fatal propagates and ends the run, as Perl's `die` (TeX_Logic.pool.ltxml:62-74 has no eval;
    // 1510.04725, 1511.02193: an old expl3's `\c_one` loop).
    Error!("expected", "<relationaltoken>", message);
    Ok(false)
  }
}
