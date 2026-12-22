//! ifacconf.cls (IFAC conference proceedings): the papers ship the class (it is not in TeX Live) and it is read raw.
//! It is built from Elsevier's esl.dtx, as elsart.cls is, and keeps its author block (ifacconf.cls:960-974, :1123-1213,
//! v3.2ModD), which is the elsart binding's here (`define_author_block`): an address is the contact of the authors who
//! name its label. Its lack of elsart.cls's `\ead` and `\corauth` stays TeX's error. Perl has no binding: one creator
//! "[" (KNOWN_PERL_ERRORS #1528).
//!
//! Nothing the class does not load is required here: an eager hyperref bound `\url` to its verbatim reader, so a `.bbl`'s
//! `\providecommand{\url}[1]{...}` and a nested `\url{\url{...}}` cascaded (38 errors, Perl 0). Witness
//! arXiv:1611.06249.
//!
//! NOTE (eager-xcolor cluster — referenced from the other journal `*_cls.rs`):
//! do **not** eagerly `RequirePackage("xcolor")` from a class binding when Perl
//! ships none. Preloading xcolor means a later document-level
//! `\usepackage[table]{xcolor}` (or any `\usepackage[<opts>]{xcolor}`) sees
//! xcolor as already-loaded and silently drops its options — so the `table`
//! option never fires `\RequirePackage{colortbl}`, `array` is never pulled, and
//! `m{<frac>\textwidth}` / `b{}` column types become "Unrecognized tabular
//! template" → cascading "Extra alignment tab" errors. The document loads
//! xcolor itself when it needs it (with the right options). Witness
//! arXiv:2004.03970 (`\usepackage[table]{xcolor}` + `m{0.10\textwidth}` table →
//! 8 errors in Rust, 0 in Perl). The same lesson applies to any eager
//! `RequirePackage` of a package Perl leaves to the document.
use latexml_package::{
  package::elsart_support_core_sty::{self, define_author_block, els_no_author_lists},
  prelude::*,
};

use crate::shipped_class::{RawRead, class_code, read_raw, shipped_class_text};

const IFACCONF: RawRead = RawRead {
  shipped: true,
  ..RawRead::new("ifacconf", "cls")
};

/// The elsart binding's frontmatter conventions, under this binding's own `\author` (OXIDIZED_DESIGN_DIVERGENCES #837).
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "ifacconf",
  binding: "ifacconf.cls",
  cite: "ifacconf.cls:960-974, :1123-1213 (v3.2ModD); OD #948",
  ..elsart_support_core_sty::FRONTMATTER_CONVENTIONS
};

/// How esl.dtx's `\author`, `\address` and `\thanks` begin, after `\def`, without white space.
const AUTHOR_BLOCK: &[&str] = &[
  r"\author{\@ifnextchar[{\author@optarg}{\author@optarg[]}}",
  r"\author@optarg[#1]#2{\stepcounter{author}\beg@elem\@for\@tempa:=#1\do{\expandafter\add@thanksref\expandafter{\@tempa}}\report@elt{author}\proc@elem{author}{#2}",
  r"\address{\@ifstar{\address@star}{\@ifnextchar[{\address@optarg}{\address@noptarg}}}",
  r"\address@optarg[#1]#2{\real@refstepcounter{address}\beg@elem\report@elt{address}\proc@elem{address}{#2}",
  r"\address@noptarg#1{\real@refstepcounter{address}\beg@elem\proc@elem{address}{#1}",
  r"\address@star#1{\beg@elem\proc@elem{address}{#1}",
  r"\thanks{\@ifnextchar[{\@tempswatrue\thanks@optarg}{\@tempswafalse\thanks@optarg[]}}",
];

/// Does `text`, a copy of the class, define each command of [`AUTHOR_BLOCK`] as there, and nowhere else otherwise?
fn has_elsart_author_block(text: &str) -> bool {
  let code: String = class_code(text)
    .chars()
    .filter(|c| !c.is_whitespace())
    .collect();
  AUTHOR_BLOCK.iter().all(|expected| {
    let cs = expected.split(['{', '[', '#']).next().unwrap_or_default();
    let is_whole =
      |rest: &str| !rest[cs.len()..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '@');
    let mut definitions = code
      .match_indices(cs)
      .filter(|(at, _)| {
        let before = code[..*at].trim_end_matches(['{', '*']);
        ["\\def", "\\gdef", "command"]
          .iter()
          .any(|definer| before.ends_with(definer))
      })
      .map(|(at, _)| &code[at..])
      .filter(|rest| is_whole(rest))
      .peekable();
    definitions.peek().is_some() && definitions.all(|rest| rest.starts_with(expected))
  })
}

LoadDefinitions!({
  // (a copy with another author block keeps its own, read raw; with no copy OmniBus stands in for the rest)
  if !read_raw(&IFACCONF)? {
    NewCounter!("address");
  } else if !shipped_class_text("ifacconf")?.is_some_and(|text| has_elsart_author_block(&text)) {
    return Ok(());
  }
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  Let!("\\lx@ifacconf@class@address", "\\address");
  define_author_block()?;
  // A labelled `\address` is the authors' who list its label; one no author lists prints where the class sets it. An
  // unlabelled or starred one, set under the list with no mark (:1204-1213), is every author's before it: 1804.02261,
  // 2409.02408 (without labels, those since the address before: `\lx@els@shared`).
  Let!("\\lx@ifacconf@address", "\\address");
  DefMacro!("\\address OptionalMatch:* OptionalSemiverbatim {}", sub[(star, label, text)] {
    let key = label.as_ref().map(ToString::to_string).unwrap_or_default();
    let key = key.trim();
    let head = if star.is_some() || key.is_empty() {
      mouth::tokenize_internal(
        r"\lx@els@shared{\lx@add@contact[role=address,annotate=all]}{\lx@ifacconf@address}")
    } else if els_no_author_lists(key) {
      mouth::tokenize_internal(TeXString::assembled(s!(r"\lx@ifacconf@class@address[{key}]")))
    } else {
      // (the class's counter, which marks the addresses it prints)
      mouth::tokenize_internal(TeXString::assembled(
        s!(r"\stepcounter{{address}}\lx@ifacconf@address[{key}]")))
    };
    Ok(Tokens!(head, T_BEGIN!(), text, T_END!()))
  });
  // (a `\thanks` no `\thanksref` names prints at the page foot, :970-973: the document's note, OD #1063)
  RawTeX!(r"\lx@names@unclaimed@notes");
});
