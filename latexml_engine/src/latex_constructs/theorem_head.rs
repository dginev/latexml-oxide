//! The head a theorem prints: the body of `\format@title@<theorem>` (its argument is the note).
use super::*;

/// Is a head to be made by the document's `\thmhead` or `\swappedhead`? Its macro, and amsthm's own meaning of it.
struct WrittenHead {
  head: &'static str,
  own:  &'static str,
}

/// amsthm.sty:167-172 `\thm@swap\swappedhead\thmhead{<name>}{<number>}{<note>}`: under `\swapnumbers` (a starred theorem
/// is never swapped, :80) the head is `\swappedhead` whatever the style says; else the style's head format
/// (`formatter`, argument 9 of `\newtheoremstyle`), else `\thmhead`. Perl runs the format always
/// (latex_constructs.pool.ltxml:2945; 1702.08816, 1901.08833, 2008.02635) and knows no other head than its own two.
pub(super) fn theorem_head_body(
  thmset: &str,
  counter: &str,
  name: Option<&Tokens>,
  starred: bool,
  swap: bool,
  formatter: Tokens,
) -> Tokens {
  let swapped = swap && !starred;
  if !formatter.is_empty() && !swapped {
    return Tokens::new(called_head(&formatter, counter, name, starred));
  }
  let note = if name.is_some() {
    "\\if\\relax\\detokenize{#1}\\relax\\else\\space\\the\\thm@notefont(#1)\\fi"
  } else {
    "#1"
  };
  let plain = mouth::tokenize_internal(TeXString::assembled(s!(
    // The `{}` after `\endcsname` is OXIDIZED_DESIGN #85 — see `\lx@fnum@@` in `base_utilities.rs`. A theorem set's
    // `\fnum@<set>` reaches the same trap: an author redefinition that takes an argument (to eat LaTeX's separator
    // token) otherwise scans past the hook and swallows the tag group's closing brace.
    "{{\\the\\thm@headfont\\lx@tag{{\\csname fnum@{thmset}\\endcsname{{}}}}{{{note}}}\\the\\thm@headpunct}}"
  )));
  // (amsthm alone defines this; read where the head is printed, as TeX does)
  if !is_defined("\\lx@amsthm@styles@head") {
    return plain;
  }
  let WrittenHead { head, own } = if swapped {
    // (compared with amsthm's text: asl.cls and birkjour.cls write `\swappedhead@plain` too)
    WrittenHead {
      head: "\\swappedhead",
      own:  "\\lx@amsthm@swappedhead@plain",
    }
  } else {
    WrittenHead {
      head: "\\thmhead",
      own:  "\\thmhead@plain",
    }
  };
  let written = Tokens!(T_CS!("\\lx@amsthm@styles@head"), T_CS!(head));
  let mut body = vec![
    T_CS!("\\ifx"),
    T_CS!(head),
    T_CS!(own),
    T_CS!("\\expandafter"),
    T_CS!("\\@firstoftwo"),
    T_CS!("\\else"),
    T_CS!("\\expandafter"),
    T_CS!("\\@secondoftwo"),
    T_CS!("\\fi"),
    T_BEGIN!(),
  ];
  body.extend(plain.unlist());
  body.extend([T_END!(), T_BEGIN!(), T_BEGIN!()]);
  body.extend(called_head(&written, counter, name, starred));
  body.extend([T_END!(), T_END!()]);
  Tokens::new(body)
}

/// `head{<name>}{<number>}{<note>}` in the head font, before the punctuation. A starred theorem's number is empty
/// (amsthm.sty:144 `\@begintheorem{#3}{}`), so a format's `\thmnumber` prints nothing.
fn called_head(head: &Tokens, counter: &str, name: Option<&Tokens>, starred: bool) -> Vec<Token> {
  let mut body = vec![T_CS!("\\the"), T_CS!("\\thm@headfont")];
  body.extend(head.unlist_ref().iter().cloned());
  body.push(T_BEGIN!());
  if let Some(name) = name {
    body.extend(name.unlist_ref().iter().cloned());
  }
  body.extend([T_END!(), T_BEGIN!()]);
  if !starred {
    body.push(T_CS!(s!("\\the{counter}")));
  }
  body.extend([
    T_END!(),
    T_BEGIN!(),
    T_PARAM!(),
    T_OTHER!("1"),
    T_END!(),
    T_CS!("\\the"),
    T_CS!("\\thm@headpunct"),
  ]);
  body
}
