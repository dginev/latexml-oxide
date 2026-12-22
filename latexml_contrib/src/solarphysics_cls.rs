//! solarphysics.cls (Solar Physics, Springer; SolarPhysics.cls its older name): a copy of kluwer.cls the papers ship,
//! read raw, with VTeX's spr-sola-addons.sty after it. Its `{opening}` stores the title block for its own page
//! (:679-711), so the document had no title and no creator (2010.10167, 1603.04555, 1707.05971, 1210.6691, 1202.3601,
//! 1203.1018): here the setters are the frontmatter's, kluwer_cls's and vtex_authors' shared; the rest stays the raw read.
use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

use crate::vtex_authors::{
  braced, key_value, keyed_address, keyed_creator, keyval_pairs, listed_emails, requested_ids,
};

const SOLARPHYSICS: RawRead = RawRead {
  shipped: true,
  ..RawRead::new("solarphysics", "cls")
};

/// A list's `\sep`s, the class's separator of the names (spr-sola-addons.sty:208 `\authorsize`), as `\and`s; one closing
/// a name's group follows it (`\surname{Alha\sep}`, 0909.5538).
fn separate_names(names: Vec<Token>) -> Vec<Token> {
  let sep = T_CS!("\\sep");
  let mut out: Vec<Token> = Vec::with_capacity(names.len());
  let mut held = false;
  for t in names {
    if t == sep {
      held = true;
      continue;
    }
    if held && t.get_catcode() != Catcode::END {
      out.push(T_CS!("\\and"));
      held = false;
    }
    out.push(t);
  }
  out
}

/// An `\institute` with its e-mails, `\url{a@x}` or `\href{mailto:a@x}{a@x}` and the label word before it, on lines of
/// their own (typed in the address's text: 1210.6691, 1205.3150, 1411.0850); a separator that ends such a line goes, for
/// the entry would read `,` as its address (1601.04390, 1104.2246, 1509.07089, 2101.03918, 2202.13838).
fn email_lines(text: Vec<Token>) -> Vec<Token> {
  let line_break = T_CS!("\\\\");
  let is_space = |t: &Token| {
    t.get_catcode() == Catcode::SPACE || [T_CS!("\\ "), T_CS!("\\\r"), T_ACTIVE!('~')].contains(t)
  };
  let is_separator = |t: &Token| is_space(t) || *t == T_OTHER!(",") || *t == T_OTHER!(";");
  let unseparated = |out: &mut Vec<Token>| {
    while out.last().is_some_and(is_separator) {
      out.pop();
    }
  };
  let mut out: Vec<Token> = Vec::with_capacity(text.len() + 4);
  // (after an e-mail and its spaces and commas: `\url{a@x}, \url{b@x}` is one line, 1212.2914)
  let mut listed = false;
  let mut at = 0;
  while let Some(t) = text.get(at) {
    let (address, mut end) = tokens_read_argument(&text, at + 1);
    let href = *t == T_CS!("\\href");
    if (*t == T_CS!("\\url") || href) && address.contains(&T_OTHER!("@")) {
      if href {
        end = tokens_read_argument(&text, end).1;
      }
      if !listed {
        let ink = out
          .iter()
          .rposition(|t| !is_space(t))
          .map_or(0, |last| last + 1);
        let word = out[..ink]
          .iter()
          .rposition(is_space)
          .map_or(0, |space| space + 1);
        let label = Tokens::new(out[word..ink].to_vec())
          .to_string()
          .to_lowercase()
          .replace('-', "");
        // (another label, `A.C. Birch:` 1211.6886, is on a line of its own already)
        let start = if label.trim_end_matches(':').ends_with("mail") {
          Some(word)
        } else if label.ends_with(':') {
          None
        } else {
          Some(ink)
        };
        if let Some(start) = start
          && out[..start]
            .iter()
            .rfind(|t| !is_space(t))
            .is_some_and(|t| *t != line_break)
        {
          out.insert(start, line_break);
        }
      }
      out.extend_from_slice(&text[at..end]);
      listed = true;
      at = end;
      continue;
    }
    if listed && !is_separator(t) {
      listed = false;
      unseparated(&mut out);
      // (`\url{a@x}\\email:` without a space is read as one word, its `email:` left in the address)
      out.push(T_SPACE!());
      if *t != line_break {
        out.push(line_break);
      }
    }
    out.push(*t);
    at += 1;
  }
  if listed {
    unseparated(&mut out);
  }
  out
}

#[rustfmt::skip]
LoadDefinitions!({
  // The addons' `\author[<keys>]{…}` names one author (spr-sola-addons.sty:199-200), its ids the `\address`es'
  // (:209-279); without keys it may be the class's list, `\author{A.~\surname{Able}$^{1}$\sep B.~\surname{Baker}$^{2}$}`.
  DefMacro!("\\author[]{}", sub[(keys, names)] {
    let Some(keys) = keys else {
      let mut out = vec![T_CS!("\\lx@add@authors@append")];
      out.extend(braced(&separate_names(names.unlist())));
      return Ok(Tokens::new(out));
    };
    let pairs = keyval_pairs(&keys);
    let mut out = keyed_creator(
      requested_ids(&pairs),
      "\\let\\sep\\relax\\def\\inits#1{}\\def\\fnm#1{#1}\\def\\lnm#1{#1}\\def\\snm#1{#1}",
      names,
    );
    for address in listed_emails(&pairs) {
      out.push(T_CS!("\\lx@add@email"));
      out.extend(braced(&address));
    }
    Ok(Tokens::new(out))
  });
  // :318-331: an address without an `id` is printed unmarked, for the authors before it (1603.04555).
  DefMacro!("\\address[]{}", sub[(keys, text)] {
    let id = keys.as_ref().map(keyval_pairs).and_then(|pairs| key_value(&pairs, "id"));
    Ok(match id {
      Some(id) => Tokens::new(keyed_address(&id, "", text)),
      None => {
        let mut out = TokenizeInternal!("\\lx@add@contact[role=affiliation,annotate=run]").unlist();
        out.extend(braced(text.unlist_ref()));
        Tokens::new(out)
      },
    })
  });
  // solarphysics.cls:740-742 `\institute@`: of the authors since the last one, or its lines of the authors they mark
  DefMacro!("\\institute{}", sub[(text)] {
    let mut out = TokenizeInternal!("\\lx@add@affiliation@shared[annotate=run]").unlist();
    out.extend(braced(&email_lines(text.unlist())));
    Ok(Tokens::new(out))
  });
  DefMacro!("\\email{}", "\\lx@add@email{#1}");
  DefMacro!("\\orcid{}", "\\lx@add@orcid{#1}");
  // The setters above and the kernel's, kept over the raw read (solaheader.sty's `\date`, 1211.6886) and over the
  // addons' at `\begin{document}`, which read the abstract for their own title page (:538-567); the default volume and
  // year are the running head's.
  RawTeX!(
    r"\def\lx@sola@each#1{#1\title#1\author#1\address#1\institute#1\email#1\orcid#1\date#1\maketitle#1\abstract#1\endabstract}
\def\lx@sola@keep#1{\expandafter\let\csname lx@sola\string#1\endcsname#1}
\def\lx@sola@set#1{\expandafter\let\expandafter#1\csname lx@sola\string#1\endcsname}
\lx@sola@each\lx@sola@keep"
  );
  if !read_raw(&SOLARPHYSICS)? {
    return Ok(());
  }
  RawTeX!(crate::kluwer_cls::TITLE_BLOCK);
  // spr-sola-addons.sty:571-579 prints `\copyright@text`, its © included, under the authors ("© Springer ••••"; blank in
  // some papers; "Version: … \\ © Springer", 1802.00760).
  RawTeX!(
    r"\def\lx@sola@copyright{\ifx\copyright@text\@undefined\else\ifx\copyright@text\@empty\else
  \lx@add@date[role=copyright,name={}]{\copyright@text}\fi\fi}
\lx@sola@each\lx@sola@set\def\opening{}\def\endopening{\lx@sola@copyright\maketitle}
\AtBeginDocument{\lx@sola@each\lx@sola@set
  \expandafter\let\csname pseudo@abstract\endcsname\@undefined
  \let\@maketitle\@empty\let\@volume\relax\let\@pubyear\relax}"
  );
});
