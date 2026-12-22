//! theapa.sty (v3.0, 1997/06/03; not in TeX Live, shipped by the JAIR template's papers) — APA citations.
//!
//! The paper's copy, read raw, had its `\DeclareRobustCommand{\cite}` (theapa.sty:122) refused under the kernel's
//! locked `\cite` (OXIDIZED_DESIGN_DIVERGENCES #88), which read `\cite<see e.g.,>{a,b}`'s `<` as the key (2201.03916: 3
//! `Error:unexpected:_`; Perl, which has no binding and reads no copy, the same), and its other forms printed "? (?)".
//! They are bound onto natbib's private copies as apacite's are (apacite_sty.rs `angled_delegate`); the `.bbl` label
//! `\BCAY{full}{short}{year}`, `\BCAY` being defined below, is natbib's `\citeauthoryear` (natbib_sty.rs `bcay_label`;
//! 2304.11127).
//! The punctuation and label strings are the package's own TeX. At a first citation theapa prints the full authors
//! (`flag@key`); here, as under apacite, the short ones. OXIDIZED_DESIGN_DIVERGENCES #1182.
use latexml_package::{
  package::natbib_sty::{DATE_PLACE_KEPT, keep_date_place, natbib_invocation},
  prelude::*,
};

use crate::apacite_sty::angled_delegate;

/// A theapa form `\<form> <pre> [post] {keys}` (theapa.sty:122-133, 175-186: `\@ifnextchar<`, then `\@cite<#1>`'s
/// `\@ifnextchar[`) as natbib's `cs`, its keys separated by `\BBC`.
fn angled(cs: &str, full: bool, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let pre: Option<Tokens> = it.next().unwrap().into();
  let post: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  let citation = angled_delegate(cs, full, None, pre, post, keys);
  Ok(separated(T_CS!("\\BBC"), citation))
}

/// A theapa form `\<form> [post] {keys}` (theapa.sty:227-239, 359-363: a lone `[note]` is the post-note) as natbib's
/// `cs`, its keys separated by commas.
fn bracketed(cs: &str, full: bool, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let post: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  let star = full.then(|| Tokens::new(vec![T_OTHER!("*")]));
  Ok(commas(natbib_invocation(cs, star, None, post, keys)))
}

/// A citation whose keys are separated by ", ", as theapa's textual and year forms print them (theapa.sty:258
/// `\BBCP,\ `, :346, :377, :407 `{,\ }`).
fn commas(citation: Tokens) -> Tokens { separated(T_OTHER!(","), citation) }

/// A citation whose keys are separated by `sep`: natbib's separator, set in a group around it, as each theapa form
/// prints its own between the keys; a citation in its notes sets its own (`\citeA[see \cite{a,b}]{c}`, "…; …").
fn separated(sep: Token, citation: Tokens) -> Tokens {
  // The separator braced: a bare `\BBC` would expand in place inside an `\edef` and leave its space before the citation.
  let mut out = vec![
    T_CS!("\\begingroup"),
    T_CS!("\\lx@theapa@sep"),
    T_BEGIN!(),
    sep,
    T_END!(),
  ];
  out.extend(citation.unlist());
  out.push(T_CS!("\\endgroup"));
  Tokens::new(out)
}

/// `\citeS[post]{keys}`, "Author1's (Year1), …, AuthorN's (YearN, post)" (theapa.sty:273-318): natbib has no possessive
/// citation, so each key is its `\citeauthor` and `'s` before its `\citeyearpar`, the post-note on the last.
fn possessive(full: bool, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let post: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  let keys = keys.unlist();
  let keys: Vec<Vec<Token>> = keys
    .split(|t| *t == T_OTHER!(","))
    .map(|key| {
      let key = key.iter().skip_while(|t| **t == T_SPACE!());
      let mut key: Vec<Token> = key.copied().collect();
      while key.last() == Some(&T_SPACE!()) {
        key.pop();
      }
      key
    })
    .filter(|key| !key.is_empty())
    .collect();
  let star = || full.then(|| Tokens::new(vec![T_OTHER!("*")]));
  let mut out = Vec::new();
  let last = keys.len().saturating_sub(1);
  for (i, key) in keys.into_iter().enumerate() {
    if i > 0 {
      out.extend([T_OTHER!(","), T_SPACE!()]);
    }
    let key = Tokens::new(key);
    out.extend(
      natbib_invocation("\\lx@natbib@citeauthor", star(), None, None, key.clone()).unlist(),
    );
    out.extend([T_OTHER!("'"), T_LETTER!("s"), T_SPACE!()]);
    let note = if i == last { post.clone() } else { None };
    out.extend(natbib_invocation("\\lx@natbib@citeyearpar", None, None, note, key).unlist());
  }
  Ok(Tokens::new(out))
}

LoadDefinitions!({
  let natbib_before = package_loaded("natbib");
  RequirePackage!("natbib");
  // theapa.sty loads no natbib, and the paper's copy defines none of natbib's `.bbl` label forms (natbib.sty:1013-1029):
  // they are left undefined, so a document's own `\newcommand{\citename}` is kept where natbib's `(@)(@)\@nil`-delimited
  // one read on past the paragraph (1708.02153). `\reset@natbib@cites` re-lets them at each `\bibitem` (natbib_sty.rs);
  // a document that loaded natbib first keeps natbib's.
  if !natbib_before {
    Let!("\\citeauthoryear", "\\@undefined");
    Let!("\\astroncite", "\\@undefined");
    Let!("\\citename", "\\@undefined");
  }
  // theapa.sty:41-93, 430-437 verbatim: the citation punctuation, `\citepunct`, `\BBACOMMA`, `\Bem` (a declaration,
  // as the `.bbl`'s `{\Bem Biometrika}` uses it) and the reference-list labels.
  RawTeX!(
    r"\def\BBOP{(}\def\BBAA{\&}\def\BBAB{and}\def\BBAY{, }\def\BBC{; }\def\BBN{, }\def\BBCP{)}\def\BBOQ{}\def\BBCQ{.}
\def\BBA{\BBAA}
\def\citepunct#1#2#3#4#5#6#7#8#9{\def\BBOP{#1}\def\BBAA{#2}\def\BBAB{#3}\def\BBAY{#4}\def\BBC{#5}\def\BBN{#6}%
  \def\BBCP{#7}\def\BBOQ{#8}\def\BBCQ{#9}\def\BBA{\BBAA}}
\def\BBACOMMA{,}
\def\NoCommaBetweenTwoAuthors{\def\BBACOMMA{}}
\let\Bem\itshape
\def\BED{ (Ed.)}\def\BEDS{ (Eds.)}\def\BVOL{Vol.}\def\BNUM{No.}\def\BEd{edition}\def\BPG{p.}\def\BPGS{pp.}%
\def\BCH{chap.}\def\BTR{Tech.\ rep.}
\def\citelabels#1#2#3#4#5#6#7#8#9{\def\BED{#1}\def\BEDS{#2}\def\BVOL{#3}\def\BNUM{#4}\def\BEd{#5}\def\BPG{#6}%
  \def\BPGS{#7}\def\BCH{#8}\def\BTR{#9}}
\newskip\bibleftmargin \bibleftmargin=2.5em
\newskip\bibparsep \bibparsep\z@"
  );

  // The separator as theapa prints it, `\BBC` "; " (theapa.sty:154, :207; `\citepunct`'s fifth argument, :53-58), less
  // the space the post-processor puts after it.
  DefPrimitive!("\\lx@theapa@sep Expanded", sub[(sep)] {
    let mut sep: Vec<Token> = sep.unlist();
    while sep.last() == Some(&T_SPACE!()) {
      sep.pop();
    }
    assign_value("CITE_SEPARATOR", Stored::Tokens(Tokens::new(sep)), None);
    // (theapa.sty:160: `\BBAY` before the year, empty or not, "(Foundation, )")
    keep_date_place(DATE_PLACE_KEPT);
  });

  // `\BCAY` outside a citation, which defines it (theapa.sty:122): `\cite`'s, the first citation's full authors.
  RawTeX!(r"\def\BCAY#1#2#3{\BCA{#1}{#2}}\def\BCA#1#2{#1}");

  // `\cite`, `\fullcite`, `\shortcite` (theapa.sty:122-173): "(pre A, Y; B, Y, post)", parenthetical with or without
  // notes, all one `\@cite` (the `cite` class); `\citeR` and its two (:175-225) the same without the parentheses.
  // 2201.03916. Every form is a `\DeclareRobustCommand` (theapa.sty:122-410), so each is bound protected: a
  // `\protected@edef` stores the call, which reads its notes and `\BBC` where it is used.
  DefMacro!("\\cite OptionalAngled [] Semiverbatim", sub[args] {
    angled("\\lx@natbib@cite@parenthetical", false, args)
  }, protected => true);
  DefMacro!("\\fullcite OptionalAngled [] Semiverbatim", sub[args] {
    angled("\\lx@natbib@cite@parenthetical", true, args)
  }, protected => true);
  DefMacro!("\\shortcite OptionalAngled [] Semiverbatim", sub[args] {
    angled("\\lx@natbib@cite@parenthetical", false, args)
  }, protected => true);
  DefMacro!("\\citeR OptionalAngled [] Semiverbatim", sub[args] {
    angled("\\lx@natbib@citealp", false, args)
  }, protected => true);
  DefMacro!("\\fullciteR OptionalAngled [] Semiverbatim", sub[args] {
    angled("\\lx@natbib@citealp", true, args)
  }, protected => true);
  DefMacro!("\\shortciteR OptionalAngled [] Semiverbatim", sub[args] {
    angled("\\lx@natbib@citealp", false, args)
  }, protected => true);
  // `\citeA` and its two (:227-271): "A (Y), B (Y, post)"; `\citeS` and its two (:273-318): "A's (Y), B's (Y, post)".
  DefMacro!("\\citeA [] Semiverbatim", sub[args] {
    bracketed("\\lx@natbib@citet", false, args)
  }, protected => true);
  DefMacro!("\\fullciteA [] Semiverbatim", sub[args] {
    bracketed("\\lx@natbib@citet", true, args)
  }, protected => true);
  DefMacro!("\\shortciteA [] Semiverbatim", sub[args] {
    bracketed("\\lx@natbib@citet", false, args)
  }, protected => true);
  DefMacro!("\\citeS [] Semiverbatim", sub[args] {
    possessive(false, args)
  }, protected => true);
  DefMacro!("\\fullciteS [] Semiverbatim", sub[args] {
    possessive(true, args)
  }, protected => true);
  DefMacro!("\\shortciteS [] Semiverbatim", sub[args] {
    possessive(false, args)
  }, protected => true);
  // `\citeauthor` and its two (:320-357), no note: "A, B".
  DefMacro!("\\citeauthor Semiverbatim", sub[(keys)] {
    Ok(commas(natbib_invocation("\\lx@natbib@citeauthor", None, None, None, keys)))
  }, protected => true);
  DefMacro!("\\fullciteauthor Semiverbatim", sub[(keys)] {
    let star = Some(Tokens::new(vec![T_OTHER!("*")]));
    Ok(commas(natbib_invocation("\\lx@natbib@citeauthor", star, None, None, keys)))
  }, protected => true);
  DefMacro!("\\shortciteauthor Semiverbatim", sub[(keys)] {
    Ok(commas(natbib_invocation("\\lx@natbib@citeauthor", None, None, None, keys)))
  }, protected => true);
  // `\citeyear` (:359-387), "(Y1, Y2, post)"; `\citeyearR` (:389-410), "Y1, Y2, post"; ", " between the years.
  DefMacro!("\\citeyear [] Semiverbatim", sub[args] {
    bracketed("\\lx@natbib@citeyearpar", false, args)
  }, protected => true);
  DefMacro!("\\citeyearR [] Semiverbatim", sub[args] {
    bracketed("\\lx@natbib@citeyear", false, args)
  }, protected => true);
});
