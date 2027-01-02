//! Stub for jmlr.cls and clear2025.cls family.
use latexml_package::prelude::*;

/// jmlr.cls:337 makes `\addr` a font switch, so the text of a braced `{\addr One}` ends with its group: the end marker
/// before that group's `}` ends the `Until:` read there (2409.18592, 2006.01035, 2101.03606, 2305.08723), where it read
/// past the block's own marker to the end of the file.
fn end_braced_addr(body: Tokens) -> Tokens {
  let addr = T_CS!("\\addr");
  let mut out = Vec::new();
  let mut groups: Vec<bool> = Vec::new();
  for t in body.unlist() {
    match t.get_catcode() {
      Catcode::BEGIN => groups.push(false),
      Catcode::END => {
        if groups.pop() == Some(true) {
          out.push(T_CS!("\\lx@jmlr@endaddr"));
        }
      },
      _ if t == addr => {
        if let Some(has_addr) = groups.last_mut() {
          *has_addr = true;
        }
      },
      _ => {},
    }
    out.push(t);
  }
  Tokens::new(out)
}

LoadDefinitions!({
  LoadClass!("OmniBus");
  // jmlr.cls:46: a paper can rely on its calc (OXIDIZED_DESIGN #317).
  RequirePackage!("calc");
  RequirePackage!("amsmath");
  RequirePackage!("amsthm");
  // jmlrutils.sty:445-448 `{\par\noindent{\bfseries\upshape \proofname\ }}`, no optional argument (2609.34643)
  DefMacro!(
    "\\proof",
    r"\@proof[{\normalfont\bfseries\proofname}\@gobbletwo]"
  );
  RequirePackage!("amssymb");
  RequirePackage!("hyperref");
  RequirePackage!("natbib");
  // jmlr.cls:178 `\bibliographystyle{plainnat}`: the first in the `.aux`, so a document's own is refused.
  latexml_engine::aux_record::note_style("plainnat");
  // (jmlr.cls:150 `\RequirePackage{natbib}`: the class's own load, so a document's `\usepackage[numbers]{natbib}` is
  // LaTeX's "Option clash", its options dropped — binding/content.rs `apply_new_options_on_reload`)
  if crate::shipped_class::shipped_copy_makes_load("cls", &[r"\RequirePackage{natbib}"])? {
    record_load_as_the_files_own("natbib.sty");
  }
  // jmlr.cls:150-154 `\RequirePackage{graphicx}`, `{url}`, `\PassOptionsToPackage{x11names}{xcolor}`
  // `\RequirePackage{xcolor}`: papers colour with `\textcolor`/`\definecolor` without loading xcolor (21 of run 353
  // with them undefined: 1902.03035, 2010.02010, 2107.03212). Perl, with no binding, loads it through OmniBus's scan of
  // the class (Package.pm:2776-2813). It was once left out because a document's later `\usepackage[table]{xcolor}` was
  // then a no-op; a repeat load now applies its new options (content.rs `apply_new_options_on_reload`, xcolor_sty.rs
  // `\ds@table`, witness 2605.00310).
  RequirePackage!("graphicx");
  RequirePackage!("url");
  RequirePackage!("xcolor", options => vec![s!("x11names")]);
  // jmlr.cls:155-156 — the class's algorithm floats; without them
  // `{algorithm2e}` is undefined and its `\caption` cascades to "outside any
  // known float" (pmlr-sample). Guard:
  // `perfect_kernel_batch54::class_stubs_require_their_float_packages`.
  // Not where the paper's copy leaves the load out to use algorithmicx, whose `\For` it replaces (1811.11925, 1912.04862,
  // 2108.09264, 2111.07564, 2302.14412, 2602.06348). A load in a branch counts; one in another shipped file does not.
  if crate::shipped_class::shipped_class_loads_or("jmlr", "algorithm2e", true)? {
    RequirePackage!("algorithm2e", options => vec!["algo2e".to_string(), "ruled".to_string()]);
  }
  // jmlr.cls:246-247 — title helpers (pmlr-sample's `\title{…\titlebreak…}`).
  RawTeX!(r"\newcommand*{\titlebreak}{\newline}\newcommand*{\titletag}[1]{}");
  // jmlr.cls loads jmlrutils.sty (raw-loadable here): `\subfigure`/`\subtable`,
  // `\subfigref`/`\subtabref`, `\includeteximage`, `\jmlrminsubcaptionwidth`,
  // the `\floatconts` family, `enumerate*` (pmlr-sample). Guard:
  // `perfect_kernel_batch54::jmlr_has_the_jmlrutils_surface`. Its copies use the class's xkeyval (:45; 2602.06348).
  RequirePackage!("xkeyval");
  RequirePackage!("jmlrutils");
  // jmlr.cls:743-745 `\artchapter` (`\ClassError{jmlr}{Chapters not permitted in articles}`) with `\let\chapter
  // \artchapter`, and :950-959 `\jmlrbookcommands`' `\bookchapter`: the class has a `\chapter`, so a package's
  // `\@ifundefined{chapter}` takes the chapter branch, as in TeX (OXIDIZED_DESIGN #179 (a)). An article's call, which
  // TeX refuses with the class's error, is LaTeXML's chapter with that error's text as its one Warning (OD #734, the
  // OD #721 precedent). The class's chapter counter (:732) is made at the call, as the stand-in's
  // (`kernel_chapter_with_warning` marks it; `has_chapter_counter` ignores it), so the class's appendix is lettered by
  // section, as jmlr.cls:720-729 `\artappendix` (`\let\appendix\artappendix`): "Appendix A", not "Appendix 1.A".
  DefMacro!("\\chapter", {
    kernel_chapter_with_warning(
      "latex",
      "Class jmlr Error: Chapters not permitted in articles; LaTeXML's \\chapter is used",
    )
  });

  // Author block. jmlr.cls L259/374-449:
  //   \author[short]{ \Name{N1} \Email{E1} \\ \Name{N2} \Email{E2}
  //                    \\ \addr Affiliation }
  // The `\Name`/`\Email`/`\addr` sub-macros carry the structure. The generic
  // \and/comma author splitter mis-reads it — it crams every \Name into a
  // single <personname> and splits the affiliation's commas into phantom
  // authors ("Oxford", "UK"). So when the body uses \Name, digest it directly
  // into structured creators (each \Name → ltx:creator/ltx:personname, \Email →
  // ltx:contact[role=email], the trailing \addr block → ltx:contact
  // [role=affiliation]); otherwise fall back to the standard \author splitter.
  // Beyond-Perl (Perl ships no jmlr binding). Witness 2410.16138, 2409.07012.
  let_i(&T_CS!("\\lx@jmlr@core@author"), &T_CS!("\\author"), None);
  DefMacro!("\\author[]{}", sub[(short, body)] {
    if body.to_string().contains("\\Name") {
      Ok(Invocation!(T_CS!("\\lx@jmlr@structauthor"), vec![Some(end_braced_addr(body))]))
    } else {
      Ok(Invocation!(T_CS!("\\lx@jmlr@core@author"), vec![short, Some(body)]))
    }
  });
  // Digest the structured body in a group so the row separators (\\, \and, \AND)
  // collapse to spaces; a sentinel is appended so a trailing \addr can capture
  // the (shared) affiliation up to it.
  // `\addr` scans to the sentinel only inside that group; elsewhere it is
  // jmlr.cls:344's empty `\newcommand{\addr}{}` (:337 gives it meaning only
  // while the author block is typeset). An `\addr` outside the block — a class
  // wrapper such as `\coltauthor` left undefined — ran to the end of the
  // document (arXiv 2605.25859, `Fatal:Mouth:EoF`).
  DefMacro!(
    "\\lx@jmlr@structauthor{}",
    "\\begingroup\\def\\\\{ }\\def\\and{ }\\def\\AND{ }\\let\\addr\\lx@jmlr@addr#1\\lx@jmlr@endaddr\\endgroup"
  );
  DefMacro!("\\Name[]{}", "\\lx@add@creator[role=author]{#2}");
  // jmlr.cls:447 `{\@email #1}`, the address in the current family's small capitals; the binding keeps the current
  // font, not the small capitals (2101.03309)
  DefMacro!("\\Email{}", "\\lx@add@email{\\lx@address@textfont{#1}}");
  DefMacro!(
    "\\lx@jmlr@addr Until:\\lx@jmlr@endaddr",
    "\\lx@add@affiliation{#1}"
  );
  def_macro_noop("\\addr")?;
  def_macro_noop("\\lx@jmlr@endaddr")?;
  // jmlr.cls \nametag{tag} appends a marker (typically a \thanks) next to an
  // author name inside \Name{... \nametag{\thanks{...}}}. Render its content
  // inline so the wrapped \thanks becomes a note; without this the control
  // word leaks as literal `\nametag`. Witness 2410.16138.
  DefMacro!("\\nametag{}", "#1");
  // \IncludeName{firstname}{lastname} — author name parts in JMLR
  // bibliography. Preserve as ltx:note (rare in main paper body).
  DefMacro!(
    "\\IncludeName{}{}",
    "\\@add@frontmatter{ltx:note}[role=name]{#1 #2}"
  );
  // (a space; a `" "` string body would tokenize as an empty line, `\par`: KNOWN_PERL_ERRORS #984)
  DefMacro!(T_CS!("\\And"), None, Tokens!(T_SPACE!()));
  // jmlr.cls:595 `\newcommand{\acks}[1]{\section*{Acknowledgments}#1}`: the acknowledgments under the heading the
  // class prints (the binding wrote the slug "acknowledgments-disclosure-of-funding", which the XSLT printed). Guard
  // `perfect_kernel_batch78c::jmlr_acknowledgements_carry_the_printed_heading`.
  DefConstructor!(
    "\\acks{}",
    "<ltx:acknowledgements name='Acknowledgments'>#1</ltx:acknowledgements>"
  );
  DefMacro!("\\clearauthor{}", "\\author{#1}");

  // Frontmatter / pagination ceremony — preserve as ltx:note.
  DefMacro!(
    "\\jmlrheading{}{}{}{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=heading]{#1 #2 #3 #4 #5 #6}"
  );
  DefMacro!(
    "\\jmlrvolume{}",
    "\\@add@frontmatter{ltx:note}[role=volume]{#1}"
  );
  // jmlr.cls:551-556: the issue and the page range, printed with the volume in the title footnote (`\@titlefoot`,
  // :492-521; witness 2605.20066, nesy2026.cls:41).
  DefMacro!(
    "\\jmlrissue{}",
    "\\@add@frontmatter{ltx:note}[role=issue]{#1}"
  );
  DefMacro!(
    "\\jmlrpages{}",
    "\\@add@frontmatter{ltx:note}[role=pages]{#1}"
  );
  // JMLR frontmatter — preserve author-typed metadata as ltx:note so
  // it reaches the XML (content-preserving). Year/page/workshop/dates
  // are short scalars but the editor list is real prose authors care
  // about; gobbling drops attribution.
  DefMacro!(
    "\\jmlryear{}",
    "\\@add@frontmatter{ltx:note}[role=year]{#1}"
  );
  DefMacro!(
    "\\jmlrworkshop{}",
    "\\@add@frontmatter{ltx:note}[role=workshop]{#1}"
  );
  DefMacro!(
    "\\jmlrsubmitted{}",
    "\\@add@frontmatter{ltx:note}[role=submitted]{#1}"
  );
  DefMacro!(
    "\\jmlrpublished{}",
    "\\@add@frontmatter{ltx:note}[role=published]{#1}"
  );
  DefMacro!(
    "\\jmlrproceedings{}{}",
    "\\@add@frontmatter{ltx:note}[role=proceedings]{#1: #2}"
  );
  DefMacro!(
    "\\editor{}",
    "\\@add@frontmatter{ltx:note}[role=editor]{#1}"
  );
  DefMacro!(
    "\\editors{}",
    "\\@add@frontmatter{ltx:note}[role=editors]{#1}"
  );
  def_macro_noop("\\firstpageno{}")?;

  // {keywords} env.
  DefEnvironment!(
    "{keywords}",
    "<ltx:classification name='Keywords: ' scheme='keywords'>#body</ltx:classification>"
  );

  // jmlrcombine helpers used in tables / floats.
  // jmlrutils.sty:166-185: `\floatconts{label}{caption}{contents}` dispatches
  // on `\@captype` — tables caption first, figures contents first,
  // algorithms between rules. The former `#3` body dropped the caption.
  RawTeX!(
    r"\newcommand{\floatconts}[3]{\@ifundefined{\@captype conts}{\tableconts{#1}{#2}{#3}}{\csname\@captype conts\endcsname{#1}{#2}{#3}}}
\providecommand{\tableconts}[3]{#2\label{#1}\vskip\baselineskip{\centering #3\par}}
\newcommand{\figureconts}[3]{{\centering #3\par}\vskip\baselineskip#2\label{#1}}
\newcommand{\algocfconts}[3]{\jmlralgorule\par\smallskip#2\label{#1}\jmlralgorule\par\smallskip#3\jmlralgorule}
\providecommand{\jmlralgorule}{\noindent\rule{\linewidth}{0.4pt}}"
  );
  // jmlrutils.sty:116-165 (read above) defines the reference helpers: `\tableref{tab:a}` is "Table 1" through
  // `\objectref`, a list "Tables 1 and 2". Stand-ins here (`\tableref{}` → `#1`) printed the label key as text
  // (2507.03899: "tab:raw_perf", its `_` an error) and lost the name. jmlrutils has no `\propositionref`, so none
  // here either: a stand-in overrode the author's own `\newcommand{\propositionref}`. Witness 2409.07012
  // (`\sectionref`).

  // jmlrutils theorem-style configuration helpers (gobble silently —
  // we don't replicate the punctuation/spacing). Witness: 2502.19625
  // (\theorempostheader{:}).
  def_macro_noop("\\theorempostheader{}")?;
  def_macro_noop("\\theoremheader{}")?;
  def_macro_noop("\\theoremsep{}")?;
  def_macro_noop("\\theoremprework{}")?;
  def_macro_noop("\\theorempostwork{}")?;
  def_macro_noop("\\theorembodyfont{}")?;
  def_macro_noop("\\theoremheaderfont{}")?;
  def_macro_noop("\\definetheoremstyle{}{}")?;
  def_macro_noop("\\settheoremtag{}")?;

  // Theorem-likes.
  RawTeX!(
    r"\newtheorem{theorem}{Theorem}
\newtheorem{lemma}[theorem]{Lemma}
\newtheorem{corollary}[theorem]{Corollary}
\newtheorem{proposition}[theorem]{Proposition}
\newtheorem{definition}[theorem]{Definition}
\newtheorem{example}[theorem]{Example}
\newtheorem{remark}[theorem]{Remark}"
  );
  // jmlr.cls:593-594 table struts (pmlr-sample).
  DefMacro!("\\abovestrut{}", "\\rule[0in]{0in}{#1}\\ignorespaces");
  DefMacro!("\\belowstrut{}", "\\rule[-#1]{0in}{#1}\\ignorespaces");
  // The ML4H copy of jmlr.cls (:83-142; 2609.00435, 02754, 12277, 12365, 13062, 13454, 18134, 24877) adds its track
  // machinery: `\mlhtrack{proceedings|findings|demo|perspective}` and the `\ifmlh…` switches a paper tests. Its
  // `\AtBeginDocument` "no track" error banner (:131-141) is left out, so a plain jmlr paper is unaffected; the empty
  // track sets `\@jmlrproceedings`, which this binding does not otherwise define.
  RawTeX!(
    r"\newif\ifmlhproceedings\newif\ifmlhfindings\newif\ifmlhdemo\newif\ifmlhperspective\newif\ifmlhunspecified
\newif\ifmlhanonymous\newif\ifmlhneedsstatements\newif\ifmlhneedspmlr\newif\ifmlh@trackset
\newcommand*{\mlhtrackname}{\textcolor{red}{[no track set]}}
\newcommand*{\mlhpagelimit}{\textbf{[no track set]}}
\newcommand*{\mlhtrack}[1]{\mlh@tracksettrue
  \def\mlh@@arg{#1}\def\mlh@@empty{}%
  \def\mlh@@proc{proceedings}\def\mlh@@find{findings}\def\mlh@@demo{demo}\def\mlh@@persp{perspective}%
  \ifx\mlh@@arg\mlh@@empty
    \mlhunspecifiedtrue
    \renewcommand*{\mlhtrackname}{Unspecified Track}\renewcommand*{\mlhpagelimit}{unknown page limit}%
    \def\@jmlrproceedings{{\color{red}\bfseries ML4H 2026: please specify the submission track}}%
  \else\ifx\mlh@@arg\mlh@@proc
    \mlhproceedingstrue \mlhanonymoustrue \mlhneedsstatementstrue \mlhneedspmlrtrue
    \renewcommand*{\mlhtrackname}{Proceedings Track}%
    \renewcommand*{\mlhpagelimit}{up to 8 pages at submission (excluding references and appendices). If your submission is accepted, you will be allowed 1 additional content page for the camera-ready version}%
  \else\ifx\mlh@@arg\mlh@@find
    \mlhfindingstrue \mlhanonymoustrue \mlhneedsstatementstrue
    \renewcommand*{\mlhtrackname}{Findings Track}%
    \renewcommand*{\mlhpagelimit}{up to 4 pages at submission (excluding references and appendices). Additional information not critical for understanding the work can be included in an appendix without penalty}%
  \else\ifx\mlh@@arg\mlh@@demo
    \mlhdemotrue
    \renewcommand*{\mlhtrackname}{Demo Track}%
    \renewcommand*{\mlhpagelimit}{up to 2 pages at submission (excluding references and appendices)}%
  \else\ifx\mlh@@arg\mlh@@persp
    \mlhperspectivetrue \mlhneedspmlrtrue
    \renewcommand*{\mlhtrackname}{Perspective Track}\renewcommand*{\mlhpagelimit}{no fixed page limit}%
  \else
    \ClassError{jmlr}{Unknown ML4H track '#1'.\MessageBreak Use one of: proceedings, findings, demo, perspective}{}%
    \mlh@tracksetfalse
  \fi\fi\fi\fi\fi}"
  );
});
