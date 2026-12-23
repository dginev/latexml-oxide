//! bullsrsl.cls (Bulletin de la SRSL, not in TeX Live), read raw. `\author[<keys>]{First}{Family}` is one author
//! (bullsrsl.cls:326-465), `\affiliation[n]{…}` the institute `affil` keys number (:485-582), `\correspondance` the
//! `corresponding` ones' address (:475). 2405.12817, 2609.13955, 2401.09046, 2212.02950.
use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

use crate::vtex_authors::{braced, id_chars, key_value, keyval_pairs};

const BULLSRSL: RawRead = RawRead {
  shipped: true,
  ..RawRead::new("bullsrsl", "cls")
};

/// The labels of the two notes the class prints under the institutes (:656-664 `^{\S}`, :772-783 `^{\ast}`).
const COFIRST: &str = "cofirst";
const CORRESPONDING: &str = "corresponding";

/// Whether an author's `key` is set: given bare or as `true` (:290-292).
fn is_set(pairs: &[(String, Vec<Token>)], key: &str) -> bool {
  key_value(pairs, key).is_some_and(|value| {
    let value = Tokens::new(value).to_string();
    value.is_empty() || value == "true"
  })
}

/// `#1`'s addresses, the class printing the list as typed (`a@x; b@y`, 2302.02166).
fn listed_addresses(list: Tokens) -> Vec<Vec<Token>> {
  split_tokens(list, vec![T_OTHER!(";").into(), T_OTHER!(",").into()])
    .into_iter()
    .filter(|address| {
      address
        .unlist_ref()
        .iter()
        .any(|t| t.get_catcode() != Catcode::SPACE)
    })
    .map(Tokens::unlist)
    .collect()
}

LoadDefinitions!({
  if !read_raw(&BULLSRSL)? {
    return Ok(());
  }
  // The class's counters go on: its `{authorcontributions}` and `\orcidsname` read the number of authors (:895, :958).
  DefMacro!("\\author[]{}{}", sub[(keys, first, family)] {
    let pairs = keys.as_ref().map(keyval_pairs).unwrap_or_default();
    let mut labels = id_chars(&key_value(&pairs, "affil").unwrap_or_default());
    let mut out = TokenizeInternal!("\\stepcounter{BSRSL@nb@authors}").unlist();
    let mut request = |label: &str| {
      if !labels.is_empty() {
        labels.push(T_OTHER!(","));
      }
      labels.extend(Explode!(label));
    };
    if is_set(&pairs, "cofirst") {
      request(COFIRST);
      out.extend(TokenizeInternal!("\\stepcounter{BSRSL@nb@cofirst}").unlist());
    }
    if is_set(&pairs, "corresponding") {
      let nth = lookup_int("lx_bsrsl_corresponding") + 1;
      assign_value("lx_bsrsl_corresponding", Stored::Int(nth), Some(Scope::Global));
      request(&s!("{CORRESPONDING}{nth}"));
      out.extend(TokenizeInternal!("\\stepcounter{BSRSL@nb@corraut}").unlist());
    }
    out.extend(TokenizeInternal!("\\lx@add@creator[role=author,annotations=").unlist());
    out.extend(braced(&labels));
    out.push(T_OTHER!("]"));
    let mut name = first.unlist();
    name.push(T_SPACE!());
    name.extend(family.unlist());
    out.extend(braced(&name));
    Ok(Tokens::new(out))
  });
  // (:772-783) "Corresponding author(s):", one address for each such author: the one it spells (2609.13955 gives them the
  // other way round), else in their order; one such author's are all his (2311.05619). A single author has no mark:
  // "Correspondance to:" (:743-749). Given at `\maketitle`, the names known.
  DefMacro!("\\lx@bsrsl@correspondents{}", sub[(list)] {
    let marked = lookup_int("lx_bsrsl_corresponding");
    let mut out: Vec<Token> = Vec::new();
    for nth in 1..=marked {
      let call = s!("\\lx@add@thanks[label={CORRESPONDING}{nth}]{{\\lx@bsrsl@corresponding}}");
      out.extend(mouth::tokenize_internal(TeXString::assembled(call)).unlist());
    }
    let op = if marked > 1 {
      "\\lx@email@line@owned{\\lx@bsrsl@emails}"
    } else {
      "\\lx@bsrsl@emails"
    };
    out.extend(TokenizeInternal!(op).unlist());
    out.extend(braced(list.unlist_ref()));
    Ok(Tokens::new(out))
  });
  DefMacro!("\\lx@bsrsl@emails{}", sub[(list)] {
    let addresses = listed_addresses(list);
    let marked = lookup_int("lx_bsrsl_corresponding");
    let mut out: Vec<Token> = Vec::new();
    for (i, address) in addresses.iter().enumerate() {
      let owners: Vec<i64> = if addresses.len() as i64 == marked {
        vec![i as i64 + 1]
      } else {
        (1..=marked).collect()
      };
      let attrs = if owners.is_empty() {
        vec!["annotate=run,name={\\lx@bsrsl@correspondence}".to_string()]
      } else {
        owners.iter().map(|nth| s!("label={CORRESPONDING}{nth}")).collect()
      };
      for attr in attrs {
        let call = s!("\\lx@add@email[{attr}]");
        out.extend(mouth::tokenize_internal(TeXString::assembled(call)).unlist());
        out.extend(braced(address));
      }
    }
    Ok(Tokens::new(out))
  });
  // `\date` prints nothing (:643); `\maketitle` ends itself (:611), so a template's second one adds nothing (2610.10364).
  RawTeX!(
    r"\def\affiliation{\stepcounter{BSRSL@nb@affils}\lx@bsrsl@affiliation}
\newcommand\lx@bsrsl@affiliation[2][]{\if\relax\detokenize{#1}\relax
    \lx@add@affiliation[annotate=all]{#2}\else\lx@add@contact[role=affiliation,label={#1}]{#2}\fi}
\def\date#1{}
\def\lx@bsrsl@correspondence{\ifthenelse{\boolean{BSRSL@french}}{Correspondance \`a : }{Correspondance to: }}
\def\lx@bsrsl@corresponding{\ifthenelse{\boolean{BSRSL@french}}{Auteur correspondant}{Corresponding author}}
\let\lx@bsrsl@mail\@empty
\def\correspondance#1{\gdef\lx@bsrsl@mail{#1}}
\let\lx@bsrsl@maketitle\maketitle
\def\maketitle{\ifx\lx@bsrsl@mail\@empty\else\expandafter\lx@bsrsl@correspondents\expandafter{\lx@bsrsl@mail}\fi
  \ifthenelse{\value{BSRSL@nb@cofirst}>0}%
    {\lx@add@thanks[label=cofirst]{\ifthenelse{\boolean{BSRSL@french}}{Co-premiers auteurs}{Co-first authors}}}{}%
  \lx@bsrsl@maketitle\global\let\maketitle\relax}"
  );
  // (all its title page prints is given above: the class's own `\maketitle` is not run for the rest)
  Let!("\\lx@dropped@maketitle", "\\relax");
});
