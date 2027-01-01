//! apacite.sty (TL 2025 apacite.sty v6.03) — APA citations and reference lists.
//!
//! Two layers, as the package has them:
//! * the reference-list formatting layer — every macro apacite.bst writes into a `.bbl`
//!   (`\APACrefYearMonthDay`, `\APACjournalVolNumPages`, `\BPGS`, `\BCnt`, `{APACrefURL}`, …)
//!   and the strings they print — is the package's own TeX, run verbatim (`RawTeX!` blocks
//!   below, each citing its apacite.sty lines);
//! * the citation layer (`\cite<pre>[post]{keys}`, `\citeA`, `\citeNP`, …) is a semantic
//!   binding onto natbib's `\cite`: natbib_sty.rs `\lx@NAT@parselabel` splits the bibitem label
//!   `\citeauthoryear{full}{short}{year}` and digests its apacite macros (`\APACyear`,
//!   `\APACexlab{\BCnt{1}}`, `\BBA`, `\BOthers`, `\APACciteatitle`, …) into the `ltx:tags` the
//!   post-processor cites from.
//!
//! Perl ships no apacite binding: its default run leaves every macro undefined, and
//! `--includestyles` raw-loads apacite.sty, whose own `\cite`, `\@lbibitem` and
//! `\thebibliography` (apacite.sty:259-470, 1152-1242) leave every citation unresolved.
//!
//! Three details differ from the raw package, none with reference-list text:
//! - the `\hbox{}` after each abbreviation (`Vol.\hbox{}`, `pp.\hbox{}`, `et al.\hbox{}`, apacite.sty:2068-2156) is
//!   dropped: it only resets the space factor (texbook.tex:4464-4466), which the XML does not carry, and would add an
//!   empty `<ltx:text xml:id>` under `ids`;
//! - `\Bem` is `\emph` before a brace (apacite.sty:1519) and the declaration `\em` otherwise, so a pre-2012 `.bbl`'s
//!   `{\Bem Journal}` (theapa.sty:69 `\let\Bem\itshape`) italicizes its group, where today's apacite would italicize
//!   one letter;
//! - `\nocitemeta` sets its flag at once instead of writing it to the `.aux` for the next run (:1137-1149): the
//!   asterisk prints when the call precedes the bibliography.
//!
//! Guards `perfect_kernel_batch56::{apacite_bem_reads_both_forms, apacite_old_bbl_keeps_its_declared_italics,
//! apacite_bbl_formats_like_pdflatex}`. (OD #342)
use latexml_package::{
  package::natbib_sty::{DATE_PLACE_KEPT, keep_date_place, natbib_invocation},
  prelude::*,
};

/// An apacite citation form `\<form> [pre] <pre> [post] {keys}` (the signature below) as the natbib command `cs` over the
/// notes as read: a `[post]` given goes on with the pre-note before it (`[pre][post]`); a `<pre>` alone is the pre-note
/// before an empty post-note (`[pre][]`); a lone `[note]` stays a lone one, which natbib reads as the post-note
/// (apacite's `\@cite<>[note]`, apacite.sty:313-327). Both pre-note slots given (`[a]<b>`, no spelling of either
/// package) are joined. A `full` form lists every author: natbib's starred one.
/// `cs` is natbib's private copy (`\lx@natbib@citet`, …), never the user-level name: apacite.sty:277-401 builds every form
/// on its own internals, so agujournal2018.cls:1140-1143's `\let\cite\shortcite \let\citep\cite \let\citet\citeA` is no
/// cycle (1909.02387, 2212.08776; OXIDIZED_DESIGN_DIVERGENCES #1100).
fn apacite_delegate(cs: &str, full: bool, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let bracket_pre: Option<Tokens> = it.next().unwrap().into();
  let angled_pre: Option<Tokens> = it.next().unwrap().into();
  let post: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  Ok(angled_delegate(
    cs,
    full,
    bracket_pre,
    angled_pre,
    post,
    keys,
  ))
}

/// `apacite_delegate` over its arguments as read; theapa.sty's `\cite<pre>[post]{keys}` (theapa_sty.rs) has no
/// `bracket_pre` slot.
pub(crate) fn angled_delegate(
  cs: &str,
  full: bool,
  bracket_pre: Option<Tokens>,
  angled_pre: Option<Tokens>,
  post: Option<Tokens>,
  keys: Tokens,
) -> Tokens {
  let angled = angled_pre.is_some();
  let pre = match (bracket_pre, angled_pre) {
    (Some(a), Some(b)) => Some(Tokens::new([a.unlist(), b.unlist()].concat())),
    (a, b) => a.or(b),
  };
  let post = if angled {
    Some(post.unwrap_or_default())
  } else {
    post
  };
  let star = full.then(|| Tokens::new(vec![T_OTHER!("*")]));
  natbib_invocation(cs, star, pre, post, keys)
}

/// [`apacite_delegate`] of a form that prints the pre-note before the author or the bare year (apacite.sty:470-477
/// `\@@cite`): "see Smith (2001, p. 5)", where natbib's `\citet` has it in the parentheses and its `\citeauthor` and
/// `\citeyear` drop it.
fn note_first(cs: &str, full: bool, mut args: Vec<ArgWrap>) -> Result<Tokens> {
  let (bracket_pre, angled_pre, post): (Option<Tokens>, Option<Tokens>, Option<Tokens>) = (
    args.remove(0).into(),
    args.remove(0).into(),
    args.remove(0).into(),
  );
  let keys: Tokens = args.remove(0).into();
  // (a lone `[note]` is the post-note)
  let lone = angled_pre.is_none() && post.is_none();
  let (post, pre) = if lone {
    (bracket_pre, None)
  } else {
    (
      post,
      Some(Tokens!(
        bracket_pre.unwrap_or_default(),
        angled_pre.unwrap_or_default()
      )),
    )
  };
  let mut tokens = Vec::new();
  if let Some(pre) = pre.filter(|pre| !pre.is_empty()) {
    tokens.extend([T_BEGIN!(), T_CS!("\\ignorespaces")]);
    tokens.extend(pre.unlist());
    tokens.extend([T_SPACE!(), T_END!()]);
  }
  let star = full.then(|| Tokens!(T_OTHER!("*")));
  tokens.extend(natbib_invocation(cs, star, post, None, keys).unlist());
  Ok(Tokens::new(tokens))
}

/// The natbib names apacite.sty:587-985 defines itself under `natbibemu`.
const NATBIBEMU_COMMANDS: &[&str] = &[
  "\\citep",
  "\\citealp",
  "\\citet",
  "\\citealt",
  "\\citeauthor",
  "\\citefullauthor",
  "\\citeyearpar",
  "\\citeyear",
  "\\citetext",
  "\\Citet",
  "\\Citep",
  "\\Citealt",
  "\\Citealp",
  "\\Citeauthor",
  "\\shortcites",
  "\\defcitealias",
  "\\citetalias",
  "\\citepalias",
  "\\ifciteindex",
  "\\citeindextype",
  "\\citenumfont",
  "\\bibpunct",
  "\\citestyle",
  "\\setcitestyle",
];

LoadDefinitions!({
  // Options (apacite.sty:67-180, defaults :181-182 `\ExecuteOptions{apaciteclassic,…,doi,…}`): `nodoi`
  // (:134-135) drops the DOIs `{APACrefDOI}` holds; the citation mode — `apaciteclassic` (the default), `natbibemu`,
  // `natbibapa`, `nocitation` (:71-110, each clearing the others' flags) — chooses which `\cite` the package defines
  // (below); the others choose layout and the author index, which this binding does not build.
  RawTeX!(r"\newif\if@doi\@doitrue");
  AssignValue!("apacite@citation" => "apaciteclassic");
  for mode in ["apaciteclassic", "natbibemu", "natbibapa", "nocitation"] {
    DeclareOption!(mode, {
      AssignValue!("apacite@citation" => mode);
    });
  }
  DeclareOption!("doi", r"\@doitrue");
  DeclareOption!("nodoi", r"\@doifalse");
  DeclareOption!(None, {});
  ProcessOptions!();
  let mode = lookup_string("apacite@citation");
  // apacite.sty:987-999 loads natbib under `natbibapa` alone; in the other modes its definitions are borrowed for the
  // citations: `\@ifpackageloaded{natbib}` is false and a document's `\newcommand{\citep}{\cite}` stands (2305.00100).
  if mode == "natbibapa" {
    let natbib_before = load_recorded("natbib.sty");
    RequirePackage!("natbib", options => vec!["longnamesfirst".to_string(), "sort".to_string()]);
    if !natbib_before {
      // TeX loads natbib at the package's end (:999-1006): till then the name is undefined, no conditional to the skip of
      // a copy's `\newif\ifciteindex` (:931; 2606.15545's aom.sty).
      RawTeX!(
        r"\let\lx@apac@ifciteindex\ifciteindex \let\ifciteindex\@undefined
\AtEndOfPackage{\let\ifciteindex\lx@apac@ifciteindex}"
      );
    }
  } else {
    let natbib_before = load_recorded("natbib.sty");
    require_package_borrowed("natbib")?;
    // apacite's own `\cite` (:258, :883) is the document's to redefine, as natbib's (1805.05444, 1909.02387).
    AssignValue!("\\cite:locked" => false, Some(Scope::Global));
    AssignValue!("\\cite :locked@files" => false, Some(Scope::Global));
    // The names apacite defines itself (:1150, :1174; `natbibemu`'s :587-985) are its own, no guess that yields.
    claim_borrowed_meanings(&["\\@lbibitem", "\\bibcite", "\\@biblabel"]);
    if mode == "natbibemu" {
      claim_borrowed_meanings(NATBIBEMU_COMMANDS);
    } else if !natbib_before {
      // Undefined, the name is no conditional to TeX's skipping (tex.web §494): an apacite-mod.sty skips its
      // `\newif\ifciteindex` (:931) whole (2405.08237).
      Let!("\\ifciteindex", "\\@undefined");
    }
  }
  // apacite.sty:1199, :1236 `\def\thebibliography`, `\def\endthebibliography`, whatever the options: a definition made before
  // the package (2104.10674's shape) ends there; the kernel's environment stands for apacite's.
  Let!("\\thebibliography", "\\lx@kernel@thebibliography");
  Let!("\\endthebibliography", "\\saved@endthebibliography");
  // (apacite.bst writes every entry a year, `\bibnodate` "n.d." without one, so natbib's own commands print it too)
  keep_date_place(DATE_PLACE_KEPT);
  // apacite-generated .bbl entries routinely contain `\url{...}` even when the user's main
  // .tex doesn't load url. Witness 2205.09172 (cogsci article with apacite-formatted main.bbl).
  RequirePackage!("url");
  // `\doi`: apacite.sty:1812-1816 `\AtBeginDocument{\providecommand{\doi}{\begingroup
  // \urlstyle{APACsame}\Url}}` — the DOI set as a url in the surrounding font (`APACsame`,
  // :1803), with no link; `{APACrefDOI}` prints the `doi:` prefix (`\doiprefix`, :1817-1819).
  // `HyperVerbatim` reads it as `\Url` does (`_`, `~`, `%`, `<…>` literal), and the ASCII
  // encoding keeps OT1/T1 from turning them into accents, as `\UrlFont` does (url_sty.rs,
  // OXIDIZED_DESIGN #144). Witness 2205.09172.
  // A bare `\doi` (no brace) takes its token, as the url-less `\doi[1]` (:1814) does, rather than
  // letting `HyperVerbatim` scan ahead to the next `{`.
  DefMacro!(
    "\\lx@apac@doi",
    "\\@ifnextchar\\bgroup\\lx@apac@doi@verbatim\\lx@apac@doi@token"
  );
  DefMacro!(
    "\\lx@apac@doi@verbatim HyperVerbatim",
    "{\\lx@fontencoding{ASCII}\\selectfont #1}"
  );
  DefMacro!("\\lx@apac@doi@token{}", "#1");

  // The citation-key suffix every flag lookup appends (:1905-1908, :1914, :1943); and
  // `\definemetaflag` (:1122-1136), which `\nocitemeta` (:1137-1149) writes to the `.aux` for
  // the next run — with no `.aux` round trip the flag is set at once, so `\APACinsertmetastar`
  // (:1257-1264) prints the meta-analysis asterisk when `\nocitemeta` precedes the bibliography
  // (after it, pdflatex's second run marks the entry and this does not). The note it defines
  // (`\APAC@metaprenote@…`) is typeset through natbib's `\bibpreamble` (:1835-1850, below).
  // OXIDIZED_DESIGN_DIVERGENCES #342.
  RawTeX!(
    r"%
\@ifundefined{@extra@b@citeb}{\def\@extra@b@citeb{}}{}
\gdef\@extra@binfo{}
\def\APAC@extra@b@citeb{\APAC@curr@aux\APAC@bu\@extra@b@citeb}%
\def\APAC@extra@binfo{\APAC@curr@aux\APAC@bu\@extra@binfo}%
\@ifundefined{APAC@bu}{\def\APAC@bu{}}{}
\@ifundefined{APAC@curr@aux}{\def\APAC@curr@aux{}}{}
\def\definemetaflag#1{%
  \@bsphack
  \expandafter\global\expandafter\def
    \csname APAC@metaprenote@\APAC@extra@b@citeb\endcsname{%
      \APACmetaprenote}%
  \@for\@citeb:=#1\do{%
    \edef\@citeb{\expandafter\@firstofone\@citeb}%
    \@ifundefined{flagmeta@\@citeb\APAC@extra@b@citeb}%
      {\global\expandafter
       \def\csname flagmeta@\@citeb\APAC@extra@b@citeb\endcsname{DUMMY}%
      }%
      {}%
  }%
  \@esphack
}
\def\nocitemeta#1{\nocite{#1}\definemetaflag{#1}}"
  );
  // apacite.sty:1835-1845 (with natbib) and :1221-1225 (without): the list opens with `\bibliographyprenote` and the
  // meta-analysis note, here by the kernel's `\lx@bibliography@preamble`; not ported: `\normalsize` after it (:1846-1848).
  // Guards `perfect_kernel_gemini::bibpreamble_is_printed` (KPE #325), `apacite_classic_leaves_natbib_names_free.tex`.
  RawTeX!(
    r"%
\AtBeginDocument{%
  \let\@oldbibpreamble\bibpreamble
  \def\bibpreamble{%
    \@oldbibpreamble%
    \bibliographytypesize%
    \bibliographyprenote%
    \@ifundefined{APAC@metaprenote@\APAC@extra@b@citeb}%
      {}% skip
      {\csname APAC@metaprenote@\APAC@extra@b@citeb\endcsname}%
  }%
}"
  );
  // The reference-list formatting layer, verbatim: apacite.sty:1243-1522 (`\@connect@with@commas`
  // through `\bibphant`) less `\let\Bem\emph` (:1519, below). Its skips re-allocate the class's
  // `\bibindent` (article.cls:563 `\newdimen`) as apacite's `-\bibleftmargin` (:1507-1516); a
  // `.tex` body's `\setlength{\bibleftmargin}{…}` reads them (witness 2205.09172).
  RawTeX!(
    r"%
\def\@connect@with@commas#1{%
  \def\@comma@space{\unskip, }%
  \let\@connect@string\relax
  \@for\@element@:=#1\do{%
     \ifx\@empty\@element@%
     \else
       \@connect@string\@element@%
       \let\@connect@string\@comma@space
     \fi
  }%
  \let\@connect@string\@undefined
  \let\@comma@space\@undefined
}
\newcommand{\APACmetastar}{\ensuremath{{}^\ast}}
\def\APACinsertmetastar#1{%
  \@for\@citeb:=#1\do{%
    \edef\@citeb{\expandafter\@firstofone\@citeb}%
    \@ifundefined{flagmeta@\@citeb\APAC@extra@b@citeb}%
      {}% skip
      {{\APACmetastar}}%
  }%
}
\newenvironment{APACrefauthors}{%
  \begingroup \APACrefauthstyle
}{\endgroup }
\newcommand{\APACrefYear}[1]{%
  {\BBOP}{#1}{\BBCP}%
}
\newcommand{\APACrefatitle}[2]{#2}
\newcommand{\APACrefbtitle}[2]{\Bem{#2}}
\newcommand{\APACrefaetitle}[2]{[#2]}
\newcommand{\APACrefbetitle}[2]{[#2]}
\newcommand{\APACjournalVolNumPages}[4]{%
  \Bem{#1}%             journal
  \ifx\@empty#2\@empty
  \else
    \unskip, \Bem{#2}%  volume
  \fi
  \ifx\@empty#3\@empty
  \else
    \unskip({#3})%      issue number
  \fi
  \ifx\@empty#4\@empty
  \else
    \unskip, {#4}%      pages
  \fi
}
\DeclareRobustCommand{\APACaddressPublisher}[2]{%
  \ifx\@empty#1\@empty
    \ifx\@empty#2\@empty
    \else
      {#2}%                 publisher
    \fi
  \else
    {#1}%                   address
    \ifx\@empty#2\@empty
    \else
      \unskip: {#2}%        publisher
    \fi
  \fi
}
\let\APACaddressInstitution\APACaddressPublisher
\DeclareRobustCommand{\APACaddressSchool}[2]{%
  \ifx\@empty#2\@empty
    \ifx\@empty#1\@empty
    \else
      {#1}%                 address
    \fi
  \else
    {#2}%                   school
    \ifx\@empty#1\@empty
    \else
      \unskip, {#1}%        address
    \fi
  \fi
}
\DeclareRobustCommand{\APACtypeAddressSchool}[3]{%
  \ifx\@empty#1\@empty
    \ifx\@empty#3\@empty
      \ifx\@empty#2\@empty
      \else
        ({#2})%               address
      \fi
    \else
      ({#3}%                  school
      \ifx\@empty#2\@empty
      \else
        \unskip, {#2}%        address
      \fi
      )%
    \fi
  \else
    ({#1}%                    type
    \ifx\@empty#3\@empty
      \ifx\@empty#2\@empty
      \else
        \unskip, {#2}%        address
      \fi
    \else
      \unskip, {#3}%          school
      \ifx\@empty#2\@empty
      \else
        \unskip, {#2}%        address
      \fi
    \fi
    )%
  \fi
}
\newcommand{\APACaddressPublisherEqAuth}[2]{%
  \ifx\@empty#1\@empty
    {\BAuthor{}}% Publisher formatted as ``Author''
  \else
    {#1\unskip: \BAuthor{}}% Address: Author
  \fi
}
\let\APACaddressInstitutionEqAuth\APACaddressPublisherEqAuth
\let\APAChowpublished\relax
\newenvironment{APACrefURL}[1][]{%
  \ifx\@empty#1\@empty
    \BRetrievedFrom % Retrieved from
  \else
    \BRetrieved{#1}%  Retrieved <date>, from
  \fi
}{}
\newenvironment{APACrefDOI}{%
  \global\let\old@doi\doi
  \if@doi
    \doiprefix
  \else
    \global\let\doi\@gobble
  \fi
  }{\global\let\doi\old@doi }
\newenvironment{APACrefURLmsg}{%
  \BMsgPostedTo
}{}
\newcommand{\APACorigED}[1]{%
  \ifx\@empty#1\@empty
  \else
    \Bby\ {#1}, \BED{}% ``by E. D. Itor (Ed.)''
  \fi
}
\newcommand{\APACorigEDS}[1]{%
  \ifx\@empty#1\@empty
  \else
    \Bby\ {#1}, \BEDS{}% ``by E. D. Itor \& A. N. Other (Eds.)''
  \fi
}
\newcommand{\APACbVolEdTR}[2]{%
  \ifx\@empty#1\@empty
    \ifx\@empty#2\@empty
    \else
      {(#2)}%            (Technical Report No.\ <no>)
    \fi
  \else
    ({#1}%               (2nd ed., Vol.~1
    \ifx\@empty#2\@empty
    \else
      \unskip; {#2}%     ; Technical Report No.\ <no>
    \fi
    )%                   Final parenthesis.
  \fi
}
\newcommand{\APACbVolEdTRpgs}[3]{%
  \ifx\@empty#1\@empty
    \ifx\@empty#2\@empty
      \ifx\@empty#3\@empty
      \else
        {(#3)}%% (pp. 10--30)
      \fi
    \else
      %% (Technical Report No.\ <no>, pp. 10--30)
      (\@connect@with@commas{{#2},{#3}})%
    \fi
  \else
    ({#1}%                  (2nd ed., Vol.~1
    \ifx\@empty#2\@empty
      \ifx\@empty#3\@empty
      \else
        \unskip; {#3}%      ; pp. 10--30
      \fi
    \else
      %%                    ; Technical Report No.\ <no>, pp. 10--30
      \unskip; \@connect@with@commas{{#2},{#3}}%
    \fi
    )%                      Final parenthesis.
  \fi
}
\newcommand{\APACrefnote}[1]{%
  \ifx\@empty#1\@empty
  \else
    ({#1})%
  \fi
}
\newcommand{\APACorigyearnote}[2]{%
  \ifx\@empty#1\@empty
    \APACrefnote{#2}%
  \else
    \ifx\bibnodate#1\@empty
      \APACrefnote{#2}%
    \else
      (\BOWP{} {#1}%
      \ifx\@empty#2\@empty
      \else
        \unskip; {#2}%
      \fi
      )%
    \fi
  \fi
}
\newcommand{\APACorigjournalnote}[6]{%
  (\BREPR{} %          ``(Reprinted from '' (note the space)
  \Bem{#2}%            Journal (should not be empty)
  \ifx\@empty#1\@empty
  \else
    \unskip, {#1}%     , year
  \fi
  \ifx\@empty#3\@empty
  \else
    \unskip, \Bem{#3}% , volume
  \fi
  \ifx\@empty#4\@empty
  \else
    \unskip{[#4]}%     [issue number]
  \fi
  \ifx\@empty#5\@empty
  \else
    \unskip, {#5}%     , pages
  \fi
  \ifx\@empty#6\@empty
  \else
    \unskip; {#6}%     ; note
  \fi
  )%                   Final parenthesis
}
\newcommand{\APACorigbooknote}[9]{%
    %% ``(Reprinted from '' (note the space)
  (\BREPR{} %
    %% Title, edition, volume, pages, editor, year, address: publisher
  \@connect@with@commas{%
    {#3},{#4},{#5},{#6},{#2},{#1},{\APACaddressPublisher{#7}{#8}}%
  }%%
  \ifx\@empty#9\@empty
  \else
    ; #9%%              ; note
  \fi
  )%                    Final parenthesis.
}
\newenvironment{APACrefannotation}{%
  \begin{quotation}\noindent\ignorespaces
}{\end{quotation}}
\newcommand{\BAstyle}{}%
\newcommand{\BAastyle}{}%
\newcommand{\APACrefauthstyle}{}%
\newcommand{\APACciteatitle}[1]{``#1''}
\newcommand{\APACcitebtitle}[1]{{\em #1\/}}
\newcommand{\APACyear}[1]{{#1}}%
\newcommand{\APACexlab}[1]{{#1}}%
\newcounter{BibCnt}
\renewcommand{\theBibCnt}{\alph{BibCnt}}
\DeclareRobustCommand{\BCnt}[1]{\setcounter{BibCnt}{#1}\theBibCnt}
\DeclareRobustCommand{\BCntIP}[1]{\setcounter{BibCnt}{#1}\mbox{-\theBibCnt}}
\DeclareRobustCommand{\BCntND}[1]{\setcounter{BibCnt}{#1}\mbox{-\theBibCnt}}
\let\bibliographytypesize\normalsize
\newcommand{\bibliographyprenote}{}
\newskip{\bibleftmargin}
\newskip{\bibindent}
\newskip{\bibparsep}
\newskip{\bibitemsep}
\newskip{\biblabelsep}
\setlength{\bibleftmargin}{2.5em}
\setlength{\bibindent}{-\bibleftmargin}
\setlength{\bibparsep}{0pt}
\setlength{\bibitemsep}{0pt plus .3pt}
\setlength{\biblabelsep}{0pt}
\let\bibcorporate\relax
\newcommand{\BBA}{\BBAA}% `\&'
\newcommand{\bibnotype}{}
\newcommand{\APACSortNoop}[1]{}
\let\bibphant\APACSortNoop"
  );
  // `\Bem`: apacite.sty:1519 `\let\Bem\emph`, the form every modern `.bbl` reaches through the
  // macros above (`\Bem{#2}`). A pre-2012 apacite.bst `.bbl` writes it as a declaration,
  // `{\Bem Biometrika}`, `{\Bem 63}` (theapa.sty:69 `\let\Bem\itshape`; witness 2304.11127,
  // html_feedback#6489, which ships its own theapa.sty — the guard is the old-`.bbl` fixture
  // `apacite_old_bbl.tex`), where `\emph` would italicize one letter. One binding serves both
  // generations: a brace makes it `\emph`, anything else the declaration `\em` — so an old
  // `{\Bem {IEEE} Transactions}` italicizes "IEEE" only, as today's apacite does.
  // OXIDIZED_DESIGN_DIVERGENCES #342.
  RawTeX!(r"\DeclareRobustCommand{\Bem}{\@ifnextchar\bgroup{\emph}{\em}}");
  RawTeX!(
    r"%
\AtBeginDocument{\providecommand{\doi}{\lx@apac@doi}}
\@ifundefined{doiprefix}{%
  \newcommand{\doiprefix}{doi:\penalty0{}}%
}{}%"
  );
  // The reference-list strings, `\APACmonth` and `\APACrefYearMonthDay`: apacite.sty:2068-2156,
  // less the `\hbox{}` after each abbreviation (`Vol.\hbox{}`, `pp.\hbox{}`, `et al.\hbox{}`):
  // a box only resets the space factor to 1000 (TeXbook ch. 12, texbook.tex:4464-4466; tex.web
  // :20905), so the period is not a sentence end — spacing the XML does not carry, while an
  // empty `\hbox{}` becomes an empty `<ltx:text xml:id>` under `ids` (ar5iv), as in Perl.
  // `\BBAA` is `\&`, not an alignment `&` (witness 2205.09172, 19 "Stray alignment" errors);
  // `\BOthersPeriod` (witness 2005.03899), `\BTR`/`\BNUM` (witness 2205.05718), `\BPG`
  // (witness 2205.09172), `\BEd` (witness 2106.02003).
  RawTeX!(
    r"%
\newcommand{\APACmetaprenote}{%
  References marked with an asterisk indicate studies included in
  the meta-analysis.}
\newcommand{\bibmessage}{Msg}% Message, for internet forums and the like
\newcommand{\bibcomputerprogram}{Computer program}
\newcommand{\bibcomputerprogrammanual}{Computer program manual}
\newcommand{\bibcomputerprogramandmanual}{Computer program and manual}
\newcommand{\bibcomputersoftware}{Computer software}
\newcommand{\bibcomputersoftwaremanual}{Computer software manual}
\newcommand{\bibcomputersoftwareandmanual}{Computer software and manual}
\newcommand{\bibprogramminglanguage}{Programming language}
\newcommand{\bibnodate}{n.d.}% no date
\newcommand{\BIP}{in press}         % in press
\newcommand{\BOthers}[1]{et al.}%       ``and others''
\newcommand{\BOthersPeriod}[1]{et al.}% ``and others.'', with a period
\newcommand{\BIn}{In}                 % for ``In '' editor...
\newcommand{\Bby}{by}                 % for ``by '' editor... (in reprints)
\newcommand{\BED}{Ed.}         % editor
\newcommand{\BEDS}{Eds.}       % editors
\newcommand{\BTRANS}{Trans.}   % translator
\newcommand{\BTRANSS}{Trans.}  % translators
\newcommand{\BTRANSL}{trans.}  % translation, for the year field
\newcommand{\BCHAIR}{Chair}           % chair of symposium
\newcommand{\BCHAIRS}{Chairs}         % chairs
\newcommand{\BVOL}{Vol.}       % volume (of a multi-volume book)
\newcommand{\BVOLS}{Vols.}     % volumes
\newcommand{\BNUM}{No.}        % number (of a technical report)
\newcommand{\BNUMS}{Nos.}      % numbers
\newcommand{\BEd}{ed.}         % edition
\newcommand{\BCHAP}{chap.}     % chapter (for electronic documents)
\newcommand{\BCHAPS}{chap.}    % chapters
\newcommand{\BPG}{p.}          % page
\newcommand{\BPGS}{pp.}        % pages
%% Default technical report type name.
\newcommand{\BTR}{Tech.\ Rep.}
%% Default PhD thesis type name.
\newcommand{\BPhD}{Doctoral dissertation}
%% Default unpublished PhD thesis type name.
\newcommand{\BUPhD}{Unpublished doctoral dissertation}
%% Default master's thesis type name.
\newcommand{\BMTh}{Master's thesis}
%% Default unpublished master's thesis type name.
\newcommand{\BUMTh}{Unpublished master's thesis}
\newcommand{\BAuthor}{Author}% ``Author'' if publisher = author
\newcommand{\BOWP}{Original work published}
\newcommand{\BREPR}{Reprinted from}
\newcommand{\BAvailFrom}{Available from\ }%          Websites; note the space.
%% The argument is the date on which it was last checked.
\newcommand{\BRetrieved}[1]{Retrieved {#1}, from\ }% Websites; note the space.
\newcommand{\BRetrievedFrom}{Retrieved from\ }%      Websites; note the space.
\newcommand{\BMsgPostedTo}{Message posted to\ }%     Messages; note the space.
\newcommand{\BBOP}{(}   % opening parenthesis
\newcommand{\BBCP}{)}   % closing parenthesis
\newcommand{\BBOQ}{}    % opening quote for article title
\newcommand{\BBCQ}{}    % closing quote for article title
\newcommand{\BBAA}{\&}  % between authors in parenthetical cites and ref. list
\newcommand{\BBAB}{and} % between authors in in-text citation
\newcommand{\BAnd}{\&}  % for ``Ed. \& Trans.'' in ref. list
\DeclareRobustCommand{\BPBI}{.~}% Period between initials
\DeclareRobustCommand{\BHBI}{.-}% Hyphen between initials
\newcommand{\BAP}{ }    % after prefix, before first citation
\newcommand{\BBAY}{, }  % between author(s) and year
\newcommand{\BBYY}{, }  % between years of multiple citations with same author
\newcommand{\BBC}{; }   % between cites
\newcommand{\BBN}{, }   % before note
\newcommand{\BCBT}{,}   % comma between authors in ref. list when no. of
                       %% authors = 2
\newcommand{\BCBL}{,}   % comma before last author when no. of authors > 2
\newcommand{\BDBL}{, \dots{} }% dots before last author when no. of authors > 7
\newcommand{\APACmonth}[1]{\ifcase #1\or January\or February\or March\or
    April\or May\or June\or July\or August\or September\or October\or
    November\or December\or Winter\or Spring\or Summer\or Fall\else
    {#1}\fi}
\newcommand{\APACrefYearMonthDay}[3]{%
  {\BBOP}{#1}%           year (+ addendum); should not be empty
  \ifx\@empty#2\@empty
    \ifx\@empty#3\@empty
    \else
      \unskip, {#3}%     day
    \fi
  \else
    \unskip, {#2}%       month
    \ifx\@empty#3\@empty
    \else
      \unskip~{#3}%      day
    \fi
  \fi
  {\BBCP}%               closing parenthesis
}"
  );
  // `\PrintOrdinal{N}` → "Nth": apacite.sty:2157-2196 (condensed). `.bbl` edition fields,
  // `\PrintOrdinal{3}\ \BEd` (witness 2106.02003).
  RawTeX!(
    r"%
\let\@xp\expandafter
\newcommand{\PrintOrdinal}[1]{%
    \afterassignment\print@ordinal
    \count@ 0#1\relax\@nil}
\def\print@ordinal#1#2\@nil{%
    \ifx\relax#1\relax
        \ifnum\count@>\z@ \CardinalNumeric\count@ \else ??th\fi
    \else
        \ifnum \count@>\z@ \number\count@ \fi #1#2\relax
    \fi}
\newcommand{\CardinalNumeric}[1]{%
    \number#1\relax
    \if \ifnum#1<14 \ifnum#1>\thr@@ T\else F\fi \else F\fi Tth%
    \else \@xp\keep@last@digit\@xp#1\number#1\relax
        \ifcase#1th\or st\or nd\or rd\else th\fi
    \fi}
\def\keep@last@digit#1#2{%
    \ifx\relax#2\@xp\@gobbletwo \else #1=#2\relax \fi \keep@last@digit#1}"
  );

  // Hooks with no reference-list text: backref's (apacite.sty:1875-1877, `\PrintBackRefs` is
  // `\@gobble` without backref, :1898), url's line-break tables (:1782), and the author-index
  // `theindex` layouts the `stdindex`/`tocindex`/`emindex`/`ltxemindex` options install
  // (:1586, :1649, :1714, :1741 — no arguments; the index is built by the post-processor).
  def_macro_noop("\\PrintBackRefs{}")?;
  def_macro_noop("\\CurrentBib")?;
  def_macro_noop("\\APACrestorebibitem")?;
  def_macro_noop("\\APACurlBreaks")?;
  def_macro_noop("\\APACstdindex")?;
  def_macro_noop("\\APACtocindex")?;
  def_macro_noop("\\APACemindex")?;
  def_macro_noop("\\APACltxemindex")?;
  // The author-index entries `apacitex.bst`/`apacannx.bst` write into a `.bbl` (`\AX{…}`,
  // `\corporateAX{…}`) gobble without the `index` option (apacite.sty:1583-1584).
  RawTeX!(r"\let\AX\@gobble\let\corporateAX\@gobble");
  // `\APACbibcite{key}{label}` (apacite.sty:1167-1172, the `.aux`'s `\bibcite`, :1173) caches `\b@key`
  // and `\Y@key` for apacite's own `\cite`; natbib's cite resolves from the bibitem tags instead.
  def_macro_noop("\\APACbibcite{}{}")?;
  DefMacro!("\\APAhyperref{}{}", "#2");
  def_macro_identity("\\APACstd{}")?;

  // apacite citation forms (apacite.sty L328+). Delegate to natbib's \cite
  // which we wrapped in natbib_sty.rs. Forms:
  //   \citeA<pre>[post]{key}      — author-only ("Smith")
  //   \citeNP<pre>[post]{key}     — citation without parens
  //   \citeyearNP<pre>[post]{key} — year-only without parens
  // Witness 2407.14158, 2407.18402, 2407.16770 (apacite-using papers).
  //
  // apacite's ANGLE-BRACKET pre-note. apacite.sty L259-311 gives every classic
  // cite form the dispatch `\@ifnextchar< {\@cite} {\@cite<>}`, and L313-327
  // `\def\@cite<#1>{... \@ifnextchar[ {\@@cite<#1>} {\@@cite<#1>[]}}` — so the
  // full apacite citation syntax is
  //   \cite<pre-note>[post-note]{key-list}
  // Without the `<...>` form the kernel/natbib `\cite` takes the single token
  // `<` as its key list: the citation renders as a dangling `[<]`, the REAL
  // keys are never cited (so they are silently absent from the References) and
  // `see>` leaks into the body text. Witness 2605.10951
  // (`\cite<see>{Gangopadhyay02,Ferris25}`, agujournal2019), 2606.16518,
  // 2606.19048, 2606.21531, 2606.24563.
  //
  // `OptionalAngled` (NOT `OptionalMatch:< OptionalUntil:>`): `Until` never
  // checks for the OPENING delimiter, so when no `<` is present it scans to the
  // next `>` anywhere downstream — `\citeA{Smith} and $a > b$` swallowed the
  // cite and the math and reported the key as `b`.
  // The signature `[pre1] OptionalAngled [post]` is UNAMBIGUOUS and so serves
  // both spellings with one prototype: natbib's `[pre][post]` can only ever
  // match `[pre1]…[post]` (the angled slot peeks, sees `[`, and yields nothing),
  // and apacite's `<pre>[post]` can only ever match `OptionalAngled [post]`
  // (the `[pre1]` slot peeks, sees `<`, and yields nothing). The notes go on to
  // natbib as read (`apacite_delegate`): an absent post-note stays absent, so
  // `\cite[p.~5]{k}` is the post-note natbib's swap makes of a lone `[…]` (apacite's
  // `\@cite<>[p.~5]`, apacite.sty:313-327, "(Smith, 2001, p. 5)"), and a `<pre>` alone
  // is a pre-note before an empty post-note. 2002.00730, 2005.00039.
  DefMacro!("\\citeA [] OptionalAngled [] Semiverbatim", sub[args] {
    note_first("\\lx@natbib@citet", false, args)
  });
  DefMacro!("\\citeNP [] OptionalAngled [] Semiverbatim", sub[args] {
    apacite_delegate("\\lx@natbib@citealp", false, args)
  });
  DefMacro!("\\citeyearNP [] OptionalAngled [] Semiverbatim", sub[args] {
    note_first("\\lx@natbib@citeyear", false, args)
  });

  // apacite's `\cite` by citation mode (apacite.sty:71-110). The classic one (`\if@APAC@classic@cite`, :258-267
  // `\def\@BBOP{\BBOP}`, its open parenthesis) is parenthetical with or without notes: natbib's `\cite` in its
  // parenthetical form, which keeps the `cite` class of the macro the author wrote (natbib_sty.rs
  // `\lx@natbib@cite@parenthetical`; natbib's own `\cite{k}` is textual in author-year mode).
  // OXIDIZED_DESIGN_DIVERGENCES #655. `natbibemu` (:587, :883-892) sends `\cite` to `\citep` when a `[` follows and to
  // `\citet` otherwise (starred alike); `natbibapa` (:995-1037) and `nocitation` define no `\cite`, so natbib's own
  // stays (textual without notes, natbib.sty:694-701) — the `[natbibapa]{apacite}` of WileyASNA-v1.cls:2120, the
  // Wiley NJD classes and sn-jnl.cls's `sn-apa` (L1683-1685). Witnesses 2307.11525, 2406.19732.
  if mode == "apaciteclassic" {
    // (:360-368, :435-448; LaTeXML issue 711)
    DefMacro!("\\citeauthor [] OptionalAngled [] Semiverbatim", sub[args] {
      note_first("\\lx@natbib@citeauthor", false, args)
    });
    DefMacro!("\\citeyear [] OptionalAngled [] Semiverbatim", sub[args] {
      apacite_delegate("\\lx@natbib@citeyearpar", false, args)
    });
    DefMacro!("\\cite [] OptionalAngled [] Semiverbatim", sub[args] {
      apacite_delegate("\\lx@natbib@cite@parenthetical", false, args)
    });
    // Classic mode only (apacite.sty:258-584 `\if@APAC@classic@cite`): `\citeauthorNP` and `\shortciteauthorA`
    // (:387-393, :401-407) are `\citeauthor`'s; the full forms (:268-276, :295-303, :335-341, :373-379, :394-400) cite
    // every author (`\citeauthoryear{full}{full}`), natbib's starred ones (upstream #711). apacite defines no
    // `\fullciteauthorNP`, only naming it in its mask lists (:557, :578).
    DefMacro!("\\citeauthorNP [] OptionalAngled [] Semiverbatim", sub[args] {
      note_first("\\lx@natbib@citeauthor", false, args)
    });
    DefMacro!("\\shortciteauthorA [] OptionalAngled [] Semiverbatim", sub[args] {
      note_first("\\lx@natbib@citeauthor", false, args)
    });
    DefMacro!("\\fullcite [] OptionalAngled [] Semiverbatim", sub[args] {
      apacite_delegate("\\lx@natbib@cite@parenthetical", true, args)
    });
    DefMacro!("\\fullciteNP [] OptionalAngled [] Semiverbatim", sub[args] {
      apacite_delegate("\\lx@natbib@citealp", true, args)
    });
    DefMacro!("\\fullciteA [] OptionalAngled [] Semiverbatim", sub[args] {
      note_first("\\lx@natbib@citet", true, args)
    });
    DefMacro!("\\fullciteauthor [] OptionalAngled [] Semiverbatim", sub[args] {
      note_first("\\lx@natbib@citeauthor", true, args)
    });
    DefMacro!("\\fullciteauthorA [] OptionalAngled [] Semiverbatim", sub[args] {
      note_first("\\lx@natbib@citeauthor", true, args)
    });
  } else if mode == "natbibemu" {
    DefMacro!("\\cite OptionalMatch:* [][] Semiverbatim", sub[args] {
      let mut it = args.into_iter();
      let star: Option<Tokens> = it.next().unwrap().into();
      let pre: Option<Tokens> = it.next().unwrap().into();
      let post: Option<Tokens> = it.next().unwrap().into();
      let keys: Tokens = it.next().unwrap().into();
      let cs = if pre.is_some() { "\\lx@natbib@citep" } else { "\\lx@natbib@citet" };
      Ok(natbib_invocation(cs, star, pre, post, keys))
    });
  }
  // apacite "short" cite family (apacite.sty L277-401, the CLASSIC block —
  // distinct from the `\citet`/`\citep` defined only under the `natbibemu`
  // option at L587+). These are abbreviated-author variants of
  // \cite/\citeA/\citeNP/\citeauthor: apacite shortens long author lists to
  // "et al." sooner, but the reference resolves identically, so we delegate
  // to the matching natbib command (same approximation as `\citeNP` above).
  //   \shortcite       — parenthetical          → \citep
  //   \shortciteA      — textual                → \citet
  //   \shortciteNP     — no parentheses         → \citealp
  //   \shortciteauthor — author-only            → \citeauthor
  // Witness 1606.03620 (`\shortciteNP`, via apacdoc's `\DSMshortciteNP`).
  // They take the `<pre-note>` as every classic cite form does (apacite.sty:277-283, :304-310, :342-347, :380-401
  // `\@ifnextchar<`), with `\cite`'s signature above: 1805.05444's `\let\cite\shortcite` then
  // `\cite<e.g.>[]{Rigden_2017}` took `<` as the key and typeset `e.g.>[]{Rigden_2017}`, a math error.
  DefMacro!("\\shortcite [] OptionalAngled [] Semiverbatim", sub[args] {
    apacite_delegate("\\lx@natbib@citep", false, args)
  });
  DefMacro!("\\shortciteA [] OptionalAngled [] Semiverbatim", sub[args] {
    note_first("\\lx@natbib@citet", false, args)
  });
  DefMacro!("\\shortciteNP [] OptionalAngled [] Semiverbatim", sub[args] {
    apacite_delegate("\\lx@natbib@citealp", false, args)
  });
  DefMacro!("\\shortciteauthor [] OptionalAngled [] Semiverbatim", sub[args] {
    note_first("\\lx@natbib@citeauthor", false, args)
  });

  // Old-format compat macros (pre-2012 apacite.bst): the `\bibitem` label uses
  // `\BCAY{full}{short}{year}` and authors are separated with `\BBACOMMA`. Single binding, both
  // versions (LaTeXML design): the MODERN `.bbl` (`\citeauthoryear` + `{APACrefauthors}`) never
  // uses these, so the binding just defines the superset.
  //   * `\def\BCAY##1##2##3{\BCA{##1}{##2}}` (apacite.sty L260) and
  //     `\def\BCA##1##2{{\@BAstyle ##1}}` (L496/854) with `\@BAstyle` empty by
  //     default (L468/818) — i.e. the full author; a `\bibitem` label opening with it
  //     is natbib's `\citeauthoryear` (natbib_sty.rs `bcay_label`; 1407.4240).
  //   * `\BBACOMMA` (older versions) = comma before the `\BBA` ampersand
  //     ("Smith, J.\BBACOMMA\ \BBA\ Doe").
  // Perl ships no apacite binding; Rust surpasses. Related html_feedback#6489
  // (arXiv 2304.11127, multibib + `theapa` `.bbl`: 55×\BCAY / 66×\Bem flood).
  def_macro_noop("\\@BAstyle")?; // author text-style declaration (empty default)
  DefMacro!("\\BCA{}{}", "{\\@BAstyle #1}");
  DefMacro!("\\BCAY{}{}{}", "\\BCA{#1}{#2}");
  DefMacro!("\\BBACOMMA", ",");
});
