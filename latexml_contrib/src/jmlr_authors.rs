//! jmlr2e.sty's `\author`: `\name`, `\email`, `\addr` are font switches (jmlr2e.sty:269-274), so the names over one
//! `\addr` share it, where the kernel reads a row for one author (1201.0490, 1702.07694, 2009.07660, 2404.01832,
//! 2511.10879).
use latexml_engine::base_utilities::{prints_marks_alone, prints_nothing};
use latexml_package::prelude::*;

use crate::vtex_authors::braced;

/// `block` with the `\hfill` its font switch starts with (jmlr2e.sty:270) before each `\email` that has an address:
/// `\name Zhengyuan Zhou\email zzhou@…` (2103.04550, 1604.06518). Other text (`\email ann at x dot org`) would read as one
/// more author after such a gap, a list of hosts still does (2207.07825, row JMLRMAILDOMAINS): a space, where none stands.
pub(crate) fn parted_emails(block: &Tokens) -> Tokens {
  let ends = ["\\\\", "\\name", "\\addr", "\\AND", "\\And", "\\and"].map(|cs| T_CS!(cs));
  let tokens = block.unlist_ref();
  let mut out: Vec<Token> = Vec::with_capacity(tokens.len() + 4);
  for (i, &t) in tokens.iter().enumerate() {
    if t == T_CS!("\\email") {
      let mut text = tokens[i + 1..].iter().take_while(|t| !ends.contains(t));
      let address = text.any(|t| t.with_str(|s| s == "@"));
      if address {
        out.push(T_CS!("\\hfill"));
      } else if out
        .iter()
        .rev()
        .map(Token::get_catcode)
        .find(|cc| !matches!(cc, Catcode::BEGIN | Catcode::CS))
        .is_some_and(|cc| cc != Catcode::SPACE)
      {
        out.push(T_SPACE!());
      }
    }
    out.push(t);
  }
  Tokens::new(out)
}

/// The frontmatter calls of an author block in which names share an address: one for each part `\name` and `\addr` start,
/// an e-mail a line of its part. `None` where every row has one `\name`: the kernel's reading.
pub(crate) fn shared_rows(block: &Tokens) -> Option<Tokens> {
  const AUTHOR: &str = "\\lx@add@authors@append";
  const ADDRESS: &str = "\\lx@add@affiliation@shared[annotate=run]";
  let (name, addr) = (T_CS!("\\name"), T_CS!("\\addr"));
  let row_ends = [T_CS!("\\AND"), T_CS!("\\And"), T_CS!("\\and")];
  let empty = |text: &[Token]| prints_nothing(&Tokens::new(text.to_vec()));
  let mut parts: Vec<(&str, Vec<Token>)> = vec![(AUTHOR, Vec::new())];
  let (mut depth, mut names, mut shared) = (0usize, 0usize, false);
  for t in block.unlist_ref() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ => {},
    }
    let (part, text) = parts.last_mut()?;
    if depth == 0 && row_ends.contains(t) {
      names = 0;
      parts.push((AUTHOR, Vec::new()));
    } else if depth == 0 && *t == name {
      names += 1;
      shared |= names > 1;
      // (what stands before a row's first `\name`, a font, is the name's)
      if names > 1 || *part == ADDRESS {
        parts.push((AUTHOR, Vec::new()));
      }
    } else if depth == 0 && *t == addr {
      // (an `\AND` between a name and its address, 2106.06524)
      shared |= names == 0 && *part == AUTHOR && empty(text);
      if *part == AUTHOR && prints_marks_alone(text) {
        // (`\name $^\clubsuit$ \addr Corresponding author.`: the mark is the address line's, 2305.12056)
        *part = ADDRESS;
      } else {
        parts.push((ADDRESS, Vec::new()));
      }
    } else {
      text.push(*t);
    }
  }
  shared.then(|| {
    let mut calls =
      TokenizeInternal!("\\lx@clear@creators[role=author]\\lx@clear@frontmatter{ltx:contact}")
        .unlist();
    for (call, text) in parts.iter().filter(|(_, text)| !empty(text)) {
      calls.extend(mouth::tokenize_internal(*call).unlist());
      calls.extend(braced(text));
    }
    Tokens::new(calls)
  })
}
