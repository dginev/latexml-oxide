//! cimento.cls (Il Nuovo Cimento, Società Italiana di Fisica): the papers ship the class (it is not in TeX Live) —
//! or a renamed copy (`cimento_modif.cls`, 2203.13736), which the prefix fallback answers with this binding — and it is
//! read raw, with what the kernel's frontmatter needs of it. A paper whose source lacks the class falls to OmniBus, with
//! the loader's missing-file Warning.
use latexml_core::stomach::digest_speculatively;
use latexml_package::{
  engine::base_utilities::{reading_author_fields, reread_author_body_at_flush, set_label_ref},
  prelude::*,
};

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

/// What `\instlist` was given, until the title block is made.
const INSTITUTES: &str = "lx_cimento_institutes";
/// While it is set the kernel queues and records no front matter (`frontmatter_frozen_for_replay`).
const FROZEN: &str = "lx_replaying_class_setter";
/// Whether a `\from` ran.
const FROM_RAN: &str = "lx_cimento_from_ran";
/// Whether [`names_set`] read the names, an `\instlist` among them.
const NAMES_SET: &str = "lx_cimento_names_set";

/// The marks of names and institutes, cimento.cls:885-898: `\from{k}` prints the number of the institute `\inst{k}`
/// labels, which `\instlist` gives after the names, so it is a deferred label (`set_label_ref`); read raw, each name's
/// mark was the paper's title (2606.29204, 1306.4792, 0711.2584). Not under `varenna`, which prints no institute.
/// `\instlist` only stores (:897 `\gdef\@institute@`): `\inst` is `\item{}` until a `\from` has run (:889-895), and the
/// title block sets the names first, so the list is cut when the front matter is made (1505.00637).
fn institute_marks() -> Result<()> {
  DefMacro!(
    "\\from{}",
    "\\lx@request@frontmatter@annotation{\\lx@label@ref{cimento:#1}}\\lx@cimento@from@ran"
  );
  DefPrimitive!("\\lx@cimento@from@ran", {
    assign_value(FROM_RAN, true, Some(Scope::Global));
  });
  RawTeX!(r"\gdef\@institute@{}");
  // (one in an `\author`'s argument runs as the names are set, 2309.14694: `names_set` has read it before)
  DefMacro!("\\instlist{}", sub[(list)] {
    if !reading_author_fields() {
      return Ok(Invocation!(T_CS!("\\lx@cimento@instlist"), vec![Some(list)]));
    }
    if lookup_bool(NAMES_SET) { Ok(Tokens!()) } else { institutes(list, true) }
  });
  DefPrimitive!("\\lx@cimento@instlist{}", sub[(list)] {
    assign_value(INSTITUTES, Stored::Tokens(list), Some(Scope::Global));
    reread_author_body_at_flush(Some(Tokens!(T_CS!("\\lx@cimento@institutes"))));
  });
  DefMacro!("\\lx@cimento@institutes", sub[_args] {
    let (list, labelled) = names_set()?;
    remove_value(INSTITUTES);
    list.map_or(Ok(Tokens!()), |list| institutes(list, labelled))
  });
  reread_author_body_at_flush(Some(Tokens!(T_CS!("\\lx@cimento@institutes"))));
  Ok(())
}

/// The institutes of an `\instlist{list}`, each a contact, its number the one `\from`'s mark asks for where they are
/// `labelled`.
fn institutes(list: Tokens, labelled: bool) -> Result<Tokens> {
  let mut pieces = split_tokens(list, vec![SplitDelim::Token(T_CS!("\\inst"))]).into_iter();
  // (what stands before the first `\inst`, a `\small`, is that one's; a list without one is one institute)
  let mut before = pieces.next().unwrap_or_default();
  let mut institutes: Vec<Tokens> = Vec::new();
  for piece in pieces {
    let text = if labelled {
      let (key, text) = leading_argument(piece);
      set_label_ref(&s!("cimento:{key}"), &(institutes.len() + 1).to_string());
      text
    } else {
      piece
    };
    institutes.push(Tokens::new(
      [std::mem::take(&mut before).unlist(), text.unlist()].concat(),
    ));
  }
  if institutes.is_empty() && !before.is_empty() {
    institutes.push(before);
  }
  let mut calls = Vec::new();
  for text in institutes {
    calls.extend(
      TokenizeInternal!("\\lx@add@contact[role=affiliation,labelseq=affiliation]").unlist(),
    );
    calls.push(T_BEGIN!());
    calls.extend(text.unlist());
    calls.push(T_END!());
  }
  Ok(Tokens::new(calls))
}

/// The `\instlist` in force once the title, subtitle and names queued now are set, one in them the last, and whether a
/// `\from` ran by then: read in a run undone after it. Where none can be made the list stored is read as labelled, as
/// nearly every paper writes it.
fn names_set() -> Result<(Option<Tokens>, bool)> {
  let stored = || match lookup_value(INSTITUTES) {
    Some(Stored::Tokens(list)) => Some(list),
    _ => None,
  };
  let fields: Vec<Token> = with_value("frontmatter_raw", |queue| match queue {
    Some(Stored::FrontmatterRaw(queue)) => queue
      .iter()
      .filter(|(tag, ..)| matches!(tag.as_str(), "ltx:title" | "ltx:subtitle" | "ltx:creator"))
      .flat_map(|(_, _, call)| call.unlist_ref().iter().copied())
      .collect(),
    _ => Vec::new(),
  });
  // (the front matter frozen, as in every such run: a name's `\thanks` is recorded once)
  let frozen = lookup_bool(FROZEN);
  assign_value(FROZEN, true, Some(Scope::Global));
  let run = digest_speculatively(Tokens::new(fields), |_| (stored(), lookup_bool(FROM_RAN)));
  assign_value(FROZEN, frozen, Some(Scope::Global));
  let read = run?.and_then(|run| run.read);
  assign_value(NAMES_SET, read.is_some(), Some(Scope::Global));
  Ok(read.unwrap_or_else(|| (stored(), true)))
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
