//! geophysics.cls (SEG, not in TeX Live), read raw: `{abstract}` prints the title page (geophysics.cls:414-425); until
//! then `\address` (:389) and seg.sty's `\email` (:46) only store text. A preprint prints no address and the default
//! `blind` no author either (:399-411); both are kept here. 2403.07393, 2006.10886, 2212.04567, 1907.11048, 2303.01009, 2604.17235, 2605.16783.
use latexml_package::{
  engine::base_utilities::printed_footnote_mark,
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

use crate::vtex_authors::braced;

const GEOPHYSICS: RawRead = RawRead {
  shipped: true,
  ..RawRead::new("geophysics", "cls")
};

/// The names' `\footnotemark[n]`s print the body's `\thefootnote`: neither `\maketitle` nor `{abstract}` changes it
/// (geophysics.cls:390-425), and the address's entries are led by the same marks.
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "geophysics",
  binding: "geophysics.cls",
  title_marks: FmTitleMarks::Body,
  cite: "geophysics.cls:390-425; OD #1053 (2403.07393, 2006.10886)",
  ..FM_KERNEL_CONVENTIONS
};

/// The number `n` of a `\footnotemark[n]` whose tokens after the command `rest` starts with, and the tokens it takes.
fn mark_number(rest: &[Token]) -> Option<(String, usize)> {
  if *rest.first()? != T_OTHER!("[") {
    return None;
  }
  let close = rest.iter().position(|t| *t == T_OTHER!("]"))?;
  let number = Tokens::new(rest[1..close].to_vec()).to_string();
  let number = number.trim();
  (!number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
    .then(|| (number.to_string(), close + 1))
}

/// `tokens` with each `\footnotemark[n]` that `keep` answers written as the superscript it prints, its label: `\thefootnote`
/// with the counter at `n` (latex.ltx:17678-17682 `\@xfootnotemark`), not the number `n` (2402.02116).
fn marks_as_labels(
  tokens: &[Token],
  mut keep: impl FnMut(&str, usize) -> bool,
) -> Result<Vec<Token>> {
  let (mark, mut out) = (
    T_CS!("\\footnotemark"),
    Vec::with_capacity(tokens.len() + 8),
  );
  let (mut depth, mut i) = (0usize, 0usize);
  while let Some(t) = tokens.get(i) {
    i += 1;
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ => {},
    }
    if *t == mark
      && let Some((number, taken)) = mark_number(&tokens[i..])
      && keep(&number, depth)
    {
      i += taken;
      out.extend([T_CS!("\\textsuperscript"), T_BEGIN!()]);
      out.extend(Explode!(printed_footnote_mark(
        number.parse().unwrap_or_default()
      )?));
      out.push(T_END!());
    } else {
      out.push(*t);
    }
  }
  Ok(out)
}

/// The stored address with each entry on a line of its own: an entry starts at each `\footnotemark[n]`, typed after a `\\`,
/// an empty line (1911.01192, 2006.10886) or nothing at all (2604.17235, 2104.02750, 2303.01009).
fn address_entries(address: &[Token]) -> Vec<Token> {
  let line_break = T_CS!("\\\\");
  let mut out: Vec<Token> = Vec::with_capacity(address.len() + 8);
  let mut depth = 0usize;
  for (i, &t) in address.iter().enumerate() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ => {},
    }
    let mark = t == T_CS!("\\footnotemark") && mark_number(&address[i + 1..]).is_some();
    if depth == 0 && (mark || t == T_CS!("\\par")) {
      let last = out.iter().rfind(|t| t.get_catcode() != Catcode::SPACE);
      if last.is_some_and(|last| *last != line_break) {
        out.push(line_break);
      }
      if !mark {
        continue;
      }
    }
    out.push(t);
  }
  out
}

LoadDefinitions!({
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  if !read_raw(&GEOPHYSICS)? {
    return Ok(());
  }
  // A `\footnotemark[n]` of the names that no entry of the address has stays a footnote's (2303.07260's
  // `\footnotetext[n]`s).
  DefMacro!("\\lx@seg@block{}{}", sub[(author, address)] {
    let mut labels: Vec<String> = Vec::new();
    let address = marks_as_labels(&address_entries(address.unlist_ref()), |number, depth| {
      if depth == 0 {
        labels.push(number.to_string());
      }
      depth == 0
    })?;
    let mut calls: Vec<Token> = Vec::new();
    if !author.is_empty() {
      let author = marks_as_labels(author.unlist_ref(), |number, _| {
        labels.iter().any(|label| label == number)
      })?;
      calls.push(T_CS!("\\lx@seg@author"));
      calls.extend(braced(&author));
    }
    if address.iter().any(|t| t.get_catcode() != Catcode::SPACE) {
      calls.extend(TokenizeInternal!("\\lx@add@affiliation@shared[annotate=run]").unlist());
      calls.extend(braced(&address));
    }
    Ok(Tokens::new(calls))
  });
  // The e-mail footnote's list, `a@x (corresponding author); b@y.` (2204.07103): each piece an address and what follows it,
  // placed as a class's address list is (`\lx@add@contact@list`, its item ijcai's).
  DefMacro!("\\lx@seg@mail{}", sub[(list)] {
    let pieces = split_tokens(list.clone(), vec![T_OTHER!(";").into()]);
    if pieces.len() < 2 {
      let mut call = TokenizeInternal!("\\lx@add@contact@list\\lx@ijcai@email").unlist();
      call.extend(braced(list.unlist_ref()));
      return Ok(Tokens::new(call));
    }
    let blank = |t: &Token| {
      t.get_catcode() == Catcode::SPACE
        || [T_CS!("\\\\"), T_CS!("\\par"), T_OTHER!(".")].contains(t)
    };
    let mut calls = vec![T_CS!("\\lx@sequence@call")];
    for piece in pieces {
      if let Some(end) = piece.unlist_ref().iter().rposition(|t| !blank(t)) {
        calls.push(T_CS!("\\lx@ijcai@email"));
        calls.extend(braced(&piece.unlist_ref()[..=end]));
      }
    }
    Ok(Tokens::new(calls))
  });
  // (`\lx@seg@author` is the kernel's `\author`, whose lock refuses the class's; a paper prints `\seg@address` itself,
  // 2512.00191)
  RawTeX!(
    r"\let\lx@seg@author\author
\let\lx@seg@names\@empty\let\lx@seg@address\@empty\let\lx@seg@email\@empty
\long\def\lx@seg@store#1#2{\gdef#1{#2}}
\renewcommand\author[2][]{\lx@seg@store\lx@seg@names{#2}}
\long\def\address#1{\gdef\seg@address{#1}\lx@seg@store\lx@seg@address{#1}}
\long\def\email{\lx@seg@store\lx@seg@email}
\def\lx@seg@titlepage{%
  \expandafter\expandafter\expandafter\lx@seg@block
    \expandafter\expandafter\expandafter{\expandafter\lx@seg@names\expandafter}\expandafter{\lx@seg@address}%
  \ifx\lx@seg@email\@empty\else\expandafter\lx@seg@mail\expandafter{\lx@seg@email}\fi
  \global\let\lx@seg@names\@empty\global\let\lx@seg@address\@empty\global\let\lx@seg@email\@empty}
\let\lx@seg@maketitle\maketitle
\def\maketitle{\lx@seg@titlepage\lx@seg@maketitle}
\AddToHook{env/abstract/before}{\lx@seg@titlepage}
\AtEndDocument{\lx@seg@titlepage}"
  );
});
