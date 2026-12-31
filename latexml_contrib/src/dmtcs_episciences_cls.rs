//! Stub for dmtcs-episciences.cls (Discrete Mathematics & Theoretical
//! Computer Science journal class, Episciences platform).
//!
//! The raw cls preamble has font/page-layout machinery and conditional
//! `\@firsthead` formatting (real `\publicationdata` builds running
//! headers via tikz). Mid-load fails before reaching the publication
//! macros, leaving `\publicationdata`, `\papertype`, `\fundinginfo`,
//! `\accepted` undefined. Witness 2309.05874, 2309.12265.
use std::collections::HashSet;

use latexml_package::prelude::*;

/// The marks of one kind in an author list: whether there are any, and whether one names a line of the affiliations.
#[derive(Default, Clone, Copy)]
struct Marks {
  any:   bool,
  names: bool,
}

/// The marks in `list` that `\affiliationmark` makes and those typed as superscripts, the notes' `$L^2$` aside; one
/// names a line by its number, up to `lines`, or may do so: by a macro's argument, a macro of its own, a `\ref`.
fn read_marks(list: &[Token], lines: usize) -> (Marks, Marks) {
  let (mut asked, mut typed) = (Marks::default(), Marks::default());
  let mut at = 0;
  while let Some(t) = list.get(at) {
    let is = |cs: &str| x_equals(t, &T_CS!(cs));
    let by_command = is("\\lx@dmtcs@affiliationmark");
    if by_command || t.get_catcode() == Catcode::SUPER || is("\\textsuperscript") {
      let (mark, end) = tokens_read_argument(list, at + 1);
      let unread = |t: &Token| {
        t.get_catcode() == Catcode::ARG || *t == T_CS!("\\ref") || own_macro(t).is_some()
      };
      // (a command ends a word: `{\bf 1}`)
      let names = mark.iter().any(unread)
        || mark
          .split(|t| t.get_catcode().is_active_or_cs())
          .any(|words| {
            Tokens::new(words.to_vec())
              .to_string()
              .split(|c: char| !c.is_alphanumeric())
              .any(|word| word.parse().is_ok_and(|n: usize| (1..=lines).contains(&n)))
          });
      let marks = if by_command { &mut asked } else { &mut typed };
      marks.any = true;
      marks.names |= names;
      at = end;
    } else if is("\\thanks") || is("\\footnote") {
      at = tokens_read_argument(list, at + 1).1;
    } else {
      at += 1;
    }
  }
  (asked, typed)
}

/// The body of `t`, a macro the document or a file of its made.
fn own_macro(t: &Token) -> Option<Tokens> {
  match lookup_meaning(t) {
    Some(Stored::Expandable(defn)) if !defn.get_origin().is_latexml_owned() => {
      match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => Some(body.clone()),
        _ => None,
      }
    },
    _ => None,
  }
}

/// The bodies of the own macros that `list` names, and of those these name.
fn macro_bodies(list: &[Token]) -> Vec<Token> {
  let mut bodies = Vec::new();
  let mut seen: HashSet<Token> = HashSet::new();
  let mut todo = list.to_vec();
  while let Some(t) = todo.pop() {
    if t.get_catcode().is_active_or_cs()
      && seen.insert(t)
      && let Some(body) = own_macro(&t)
    {
      todo.extend_from_slice(body.unlist_ref());
      bodies.extend(body.unlist());
    }
  }
  bodies
}

LoadDefinitions!({
  // Base on OmniBus, NOT article: Perl ships no dmtcs binding and falls back to
  // OmniBus, which provides the generic journal frontmatter (`\received`,
  // `\revised`, `\acknowledgements`/`\acknowledgments`, …). Basing on plain
  // `article` left those undefined where Perl (OmniBus) is clean. The
  // dmtcs-specific setters below are defined AFTER and override OmniBus.
  // Witness 1904.12329 (`\received{}`/`\revised{}`/`\acknowledgements`).
  LoadClass!("OmniBus");
  // dmtcs-episciences.cls:304-316 (1601.03710): `\maketitle` marks the title block's notes in `\fnsymbol` and resets the
  // counter after it.
  latexml_package::engine::latex_constructs::declare_fnsymbol_title_block(
    "dmtcs-episciences",
    None,
  )?;
  // (:290, the notes before the title in symbols; :317, after that reset, the body's "(i)", "(ii)": 1404.7458,
  // 1507.00691, 2003.04912, 2106.03587, 2202.07697, 2307.11057)
  RawTeX!(r"\renewcommand\thefootnote{\fnsymbol{footnote}}");
  AddToMacro!(
    "\\lx@maketitle@body",
    r"\renewcommand\thefootnote{(\roman{footnote})}"
  );
  // dmtcs-episciences.cls loads no amsmath (1904.05533's, 2209.09223's copies): amsmath's commands for papers that use
  // them unloaded, its "Old form" error once the paper loads it; the paper's copy decides
  // (`amsmath_sty::require_amsmath_beyond_original`, KNOWN_PERL_ERRORS #993).
  amsmath_sty::require_amsmath_beyond_original(
    latexml_package::shipped_class::shipped_copy_loads("cls", "amsmath")?,
    &[],
  )?;
  RequirePackage!("amsthm");
  RequirePackage!("amssymb");
  RequirePackage!("graphicx");
  RequirePackage!("hyperref");

  // \publicationdata{volume}{year}{issue}{doi}{dates}{accepted} —
  // 6-arg setter for running headers. Preserve as frontmatter note.
  DefMacro!(
    "\\publicationdata{}{}{}{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=dmtcs-publicationdata]{Volume #1 (#2), \\##3, doi:#4}"
  );
  // \papertype{T} — single-arg paper-type marker (Article/Editorial/…).
  DefMacro!(
    "\\papertype{}",
    "\\@add@frontmatter{ltx:note}[role=papertype]{#1}"
  );
  // \fundinginfo{text} — funding statement.
  DefMacro!(
    "\\fundinginfo{}",
    "\\@add@frontmatter{ltx:note}[role=funding]{#1}"
  );
  // \accepted{date} — accepted-date setter.
  DefMacro!(
    "\\accepted{}",
    "\\@add@frontmatter{ltx:note}[role=accepted]{Accepted: #1}"
  );
  // \processdates / \endprocessdates — internal parser hooks; no-op.
  def_macro_noop("\\processdates")?;
  def_macro_noop("\\endprocessdates")?;
  def_macro_noop("\\getinfo")?;

  // dmtcs-episciences.cls:224 stores the affiliations, which `\@maketitle` (:345-350) prints as a list numbered at each
  // `\\`; `\affiliationmark{1,2}` (:202) prints the numbers beside a name (1805.08043, 2001.01190, 2110.08943,
  // 2202.01678, 2205.14680, 1810.10099, 2402.10676; 2403.03614). Without any, the affiliations are every author's.
  DefMacro!(
    "\\affiliationmark{}",
    "\\lx@request@frontmatter@annotation[affiliation]{#1}"
  );
  // (the class's meaning, which `read_marks` reads, not a document's own `\affiliationmark`)
  Let!("\\lx@dmtcs@affiliationmark", "\\affiliationmark");
  DefMacro!(
    "\\affiliation{}",
    "\\gdef\\@affil{#1}\\lx@dmtcs@affiliations"
  );
  // (OmniBus's `\author`; the affiliations queued under the names, whichever of the two the paper gives first)
  DefMacro!(
    "\\author[]{}",
    "\\gdef\\lx@dmtcs@names{#2}\\lx@add@author@split{#2}\\lx@author@trailing\\lx@dmtcs@affiliations"
  );
  DefMacro!("\\lx@dmtcs@affiliations", sub[_args] {
    let body = |cs: &str| -> Result<Option<Tokens>> {
      Ok(lookup_definition(&T_CS!(cs))?.and_then(|defn| match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => Some(body.clone()),
        _ => None,
      }))
    };
    let (Some(authors), Some(list)) = (body("\\lx@dmtcs@names")?, body("\\@affil")?) else {
      return Ok(Tokens::default());
    };
    let entries = split_tokens(list.clone(), vec![T_CS!("\\\\").into()]);
    let authors = authors.unlist_ref();
    let (asked, typed) = read_marks(authors, entries.len());
    let (asked_in, typed_in) = read_marks(&macro_bodies(authors), entries.len());
    // (the class prints the list whatever the marks are, :340-350: marks that name no line are as none, unless a line
    // begins with a mark of its own, `$^a$ Univ One`)
    let own = entries.iter().any(|entry| {
      let first = entry.unlist_ref().iter().find(|t| {
        !matches!(t.get_catcode(), Catcode::SPACE | Catcode::BEGIN | Catcode::END | Catcode::MATH)
      });
      first.is_some_and(|t| t.get_catcode() == Catcode::SUPER || *t == T_CS!("\\textsuperscript"))
    });
    let placed = |typed: Marks, inner: Marks| typed.names || inner.names || (own && typed.any);
    let asked = placed(asked, asked_in);
    let mut out = TokenizeInternal!("\\lx@clear@frontmatter{ltx:contact}[role=affiliation]").unlist();
    if !asked && placed(typed, typed_in) {
      // (marks typed by hand name the numbers the list prints)
      out.extend(TokenizeInternal!("\\lx@add@affiliation@marked[annotate=all]").unlist());
      out.push(T_BEGIN!());
      for (n, entry) in entries.into_iter().enumerate() {
        if n > 0 {
          out.push(T_CS!("\\\\"));
        }
        out.extend(TokenizeInternal!(TeXString::assembled(s!("\\textsuperscript{{{}}}", n + 1))).unlist());
        out.extend(entry.unlist());
      }
      out.push(T_END!());
      return Ok(Tokens::new(out));
    }
    out.extend(if asked {
      TokenizeInternal!("\\lx@splitting@by@meaning{\\lx@add@contact[role=affiliation,labelseq=affiliation]}{\\\\}").unlist()
    } else {
      TokenizeInternal!("\\lx@splitting@by@meaning{\\lx@add@contact[role=affiliation,annotate=all]}{\\\\}").unlist()
    });
    out.push(T_BEGIN!());
    out.extend(list.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // \keywords{text} — L311: stores keywords (`\gdef\@keywords{#1}`).
  // Preserve as frontmatter keywords.
  DefMacro!("\\keywords{}", "\\@add@frontmatter{ltx:keywords}{#1}");
  // dmtcs-episciences.cls (1211.0978's copy :225-236, as 115 of 120 sampled):
  // `\publicationdetails{volume}{year}{issue}{number}{id}` sets the first page's head, "DMTCS vol. <volume>:<issue>,
  // <year>, #<number>", linked to the volume's page, and the copyright line with its license (:231-235): the reference
  // and the license, as pubnotes. (Under the
  // class's `ojs` option a four-argument form (:56-70) replaces it; no sampled paper passes `ojs`.) The number sets of
  // the class, :483-487. Run 340: 113 of 120 sampled papers call `\publicationdetails` (~320 first errors; 1211.0978).
  // The id (#5) is only the head's link target, no printed text: the binding's declared drop, so the title-page check
  // wants none of it (OXIDIZED_DESIGN_DIVERGENCES #953 "106t").
  DefMacro!(
    "\\publicationdetails{}{}{}{}{}",
    "\\lx@add@pubnote[role=journalref]{DMTCS vol. #1:#3, #2, \\##4}\
     \\lx@add@copyright{#2 by the author(s)}\
     \\lx@add@pubnote[role=license]{Distributed under a Creative Commons Attribution 4.0 International License}",
    drops => [5]
  );
  RawTeX!(
    r"\newcommand{\reals}{\ensuremath{\mathbb R}}\newcommand{\rationals}{\ensuremath{\mathbb Q}}
\newcommand{\naturals}{\ensuremath{\mathbb N}}\newcommand{\integers}{\ensuremath{\mathbb Z}}
\newcommand{\complexes}{\ensuremath{\mathbb C}}\newcommand{\primes}{\ensuremath{\mathbb P}}"
  );
});
