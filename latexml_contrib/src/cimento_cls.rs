//! cimento.cls (Il Nuovo Cimento, Società Italiana di Fisica): the papers ship the class (it is not in TeX Live) —
//! or a renamed copy (`cimento_modif.cls`, 2203.13736), which the prefix fallback answers with this binding — and it is
//! read raw, with what the kernel's frontmatter needs of it. A paper whose source lacks the class falls to OmniBus, with
//! the loader's missing-file Warning.
use latexml_package::{engine::base_utilities::set_label_ref, prelude::*};

const CIMENTO: crate::shipped_class::RawRead = crate::shipped_class::RawRead {
  shipped: true,
  ..crate::shipped_class::RawRead::new("cimento", "cls")
};

LoadDefinitions!({
  if !crate::shipped_class::read_raw(&CIMENTO)? {
    // (no copy: OmniBus; the title block's marks are known all the same, 0907.0634, physics0701340)
    return institute_marks();
  }
  // cimento.cls:746 `\def\ETC{\unskip\unscrunch|}`, inside its `\maketitle`: in an author list (or a title) `\ETC` marks
  // where the running head cuts the list short with "etc." (:766 `\def\ETC{\unskip\ etc.\scrunch|}`), and on the title
  // page it sets the whole list (`\unscrunch|#1|{#1}` over the rest of `\@author@`, which `\author` ends with `|`,
  // :680). The kernel's `\author` and `\title` keep the whole text, so there it is the `\unskip`. A variant's own
  // `\ETC` (:1361, :1679) stands. Witnesses astro-ph0502331 (`\author{K.-I.~Nishikawa\from{ins:x}\ETC, …}`),
  // astro-ph0506233, 1804.04677 (`\title{… physics \ETC\ from …}`).
  RawTeX!(r"\providecommand{\ETC}{\unskip}");
  let varenna = T_CS!("\\ifvarenna");
  if !(has_meaning(&varenna) && if_condition(&varenna)?.unwrap_or(false)) {
    institute_marks()?;
  }
});

/// The marks of names and institutes, cimento.cls:885-898: `\from{k}` prints the number of the institute `\inst{k}`
/// labels, which `\instlist` gives after the names, so it is a deferred label (`set_label_ref`); read raw, each name's
/// mark was the paper's title (2606.29204, 1306.4792, 0711.2584). Not under `varenna`, which prints no institute.
fn institute_marks() -> Result<()> {
  DefMacro!(
    "\\from{}",
    "\\lx@request@frontmatter@annotation{\\lx@label@ref{cimento:#1}}"
  );
  RawTeX!(r"\gdef\@institute@{}");
  DefMacro!("\\instlist{}", sub[(list)] {
    let mut pieces = split_tokens(list, vec![SplitDelim::Token(T_CS!("\\inst"))]).into_iter();
    // (what stands before the first `\inst`, a `\small`, is that one's; a list without one is one institute)
    let mut before = pieces.next().unwrap_or_default();
    let mut institutes: Vec<Tokens> = Vec::new();
    for piece in pieces {
      let (key, text) = leading_argument(piece);
      institutes.push(Tokens::new([std::mem::take(&mut before).unlist(), text.unlist()].concat()));
      set_label_ref(&s!("cimento:{key}"), &institutes.len().to_string());
    }
    if institutes.is_empty() && !before.is_empty() {
      institutes.push(before);
    }
    let mut calls = Vec::new();
    for text in institutes {
      calls.extend(TokenizeInternal!("\\lx@add@contact[role=affiliation,labelseq=affiliation]").unlist());
      calls.push(T_BEGIN!());
      calls.extend(text.unlist());
      calls.push(T_END!());
    }
    Ok(Tokens::new(calls))
  });
  Ok(())
}

/// The first argument of `tokens`, a group or one token, as text, and what follows it.
fn leading_argument(tokens: Tokens) -> (String, Tokens) {
  let mut tokens = tokens.unlist();
  let mut level = 0;
  let end = tokens.iter().position(|t| {
    match t.get_catcode() {
      Catcode::BEGIN => level += 1,
      Catcode::END => level -= 1,
      _ => {},
    }
    level == 0
  });
  let mut rest = tokens.split_off(end.map_or(tokens.len(), |end| end + 1));
  if rest.first() == Some(&T_SPACE!()) {
    rest.remove(0);
  }
  if tokens
    .first()
    .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
  {
    tokens.remove(0);
    tokens.pop();
  }
  (
    Tokens::new(tokens).to_string().trim().to_string(),
    Tokens::new(rest),
  )
}
