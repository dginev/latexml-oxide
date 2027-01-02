//! Stub for oup-authoring-template.cls (Oxford University Press journal template).
//!
//! User-bundled OUP class with many metadata setters and font/layout
//! configuration. Provide content-preserving stubs for the user-facing
//! metadata so author content reaches the XML output.
//!
//! Witness: 2503.21884 (\\journaltitle, \\DOI, \\access, ...).
use latexml_package::{
  float_description::{define_float_description, float_description_tokens},
  prelude::*,
};

use crate::shipped_class::{class_code_contains, class_option_given, shipped_class_text};

LoadDefinitions!({
  LoadClass!("OmniBus");
  RequirePackage!("amsmath");
  RequirePackage!("amssymb");
  RequirePackage!("xcolor");
  RequirePackage!("graphicx");
  RequirePackage!("hyperref");
  RequirePackage!("array");
  RequirePackage!("caption");
  // oup.cls:137 `\RequirePackage[figuresright]{rotating}` — `sidewaystable`
  // must exist for its `\caption` (oup-authoring-template). Guard:
  // `perfect_kernel_batch54::class_stubs_require_their_float_packages`.
  RequirePackage!("rotating");

  // OUP-specific metadata setters — preserve content.
  DefMacro!(
    "\\journaltitle{}",
    "\\@add@frontmatter{ltx:note}[role=journal]{#1}"
  );
  DefMacro!("\\DOI{}", "\\@add@frontmatter{ltx:note}[role=doi]{#1}");
  DefMacro!(
    "\\access{}",
    "\\@add@frontmatter{ltx:note}[role=access]{#1}"
  );
  DefMacro!(
    "\\copyrightyear{}",
    "\\@add@frontmatter{ltx:note}[role=copyright-year]{#1}"
  );
  DefMacro!(
    "\\copyrightstatement{}",
    "\\@add@frontmatter{ltx:note}[role=copyright]{#1}"
  );
  DefMacro!("\\pubyear{}", "\\@add@frontmatter{ltx:note}[role=year]{#1}");
  DefMacro!(
    "\\appnotes{}",
    "\\@add@frontmatter{ltx:note}[role=appnotes]{#1}"
  );
  // Line numbers cite the vendor TL2025 tree (/usr/local/texlive/2025), not
  // the distro copy. oup-authoring-template.cls:810 `\def\authormark##1{\gdef\leftmark{##1}}`:
  // a running-head setter, no output — the earlier `\textsuperscript{#1}`
  // typeset "Author Name et al." as a leading `<para>` before the title.
  DefMacro!("\\authormark{}", "");
  // cls:1145 `\def\corresp{\@@corresp}` → `\newcommand{\@@corresp}[2][]`: an
  // optional mark then the text; the one-arg stub took `[` as the argument
  // and leaked `$\ast$]Corresponding author…` into the body.
  DefMacro!(
    "\\corresp[]{}",
    "\\@add@frontmatter{ltx:note}[role=corresponding]{#2}"
  );
  DefMacro!(
    "\\firstpage{}",
    "\\@add@frontmatter{ltx:note}[role=firstpage]{#1}"
  );
  DefMacro!(
    "\\titlemark{}",
    "\\@add@frontmatter{ltx:note}[role=titlemark]{#1}"
  );
  DefMacro!(
    "\\runninghead{}",
    "\\@add@frontmatter{ltx:note}[role=runninghead]{#1}"
  );
  // cls:1085-1087 `\def\received#1#2#3`: a day/month-switch/year triple
  // (`\myswitch`, cls:1059, maps the month number to its name when the raw
  // class is loaded; the number stands in otherwise).
  DefMacro!(
    "\\received{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=received]{#1 \\ifdefined\\myswitch\\myswitch{#2}\\else#2\\fi\\ #3}"
  );
  // cls:1085-1087 `\def\revised#1#2#3`: a day/month-switch/year triple.
  DefMacro!(
    "\\revised{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=revised]{#1 \\ifdefined\\myswitch\\myswitch{#2}\\else#2\\fi\\ #3}"
  );
  // cls:1085-1087 `\def\accepted#1#2#3`: a day/month-switch/year triple.
  DefMacro!(
    "\\accepted{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=accepted]{#1 \\ifdefined\\myswitch\\myswitch{#2}\\else#2\\fi\\ #3}"
  );
  DefMacro!(
    "\\editor{}",
    "\\@add@frontmatter{ltx:note}[role=editor]{#1}"
  );
  // oup-authoring-template.cls:1137-1142 `\address` collects `\@address`, :1494 prints it under the names (2512.03760):
  // OD #1074.
  DefMacro!("\\address[]{}", "\\lx@names@note{address}{#2}");
  // 2611.28383's copy :1229 `\newcommand\keywords[2][Keywords]`: each call prints its list under its heading (TL 2025's
  // :1091 `\def\keywords#1`, under "Key words:"); OmniBus's took the `[` for a bare {keywords} environment (a Fatal).
  // The class's own default written out, `[Keywords]`, is the bare form.
  // (:1098-1106 "Key words:", and "KEYWORDS:" under `traditional`; 2611.28383's copy prints its "Keywords")
  let shipped = shipped_class_text("oup-authoring-template")?;
  let heading = if shipped
    .as_deref()
    .is_some_and(|text| class_code_contains(text, r"\newcommand\keywords[2][Keywords]"))
  {
    "Keywords:"
  } else if class_option_given("traditional")? {
    "KEYWORDS:"
  } else {
    "Key words:"
  };
  RawTeX!(&s!(r"\def\lx@oup@keywords@name{{{heading}}}"));
  RawTeX!(
    r"\def\keywords{\@ifnextchar[\lx@oup@keywords{\lx@add@classification[scheme=keywords,name={\lx@oup@keywords@name~}]}}
\def\lx@oup@keywords@default{Keywords}
\def\lx@oup@keywords[#1]#2{\def\lx@oup@keywords@head{#1}%
  \ifx\lx@oup@keywords@head\lx@oup@keywords@default\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
  {\lx@add@classification[scheme=keywords,name={\lx@oup@keywords@name~}]{#2}}{\lx@add@classification[name={#1}]{#2}}}"
  );
  // oup-authoring-template.cls:39 `\newif\if@numbib \@numbibtrue` (2407.13283's copy; TL 2025's :39 the same), the
  // numbered-references switch a paper sets (3 papers of the inventory).
  RawTeX!(r"\newif\if@numbib\@numbibtrue");
  // oup-authoring-template.cls:1054 (TL 2025; 2312.04714's copy :1034) `\vol{N}`, the volume the running head
  // prints (45 papers of the inventory: 2104.15079, 2204.11994, 2206.08262).
  DefMacro!("\\vol{}", "\\@add@frontmatter{ltx:note}[role=volume]{#1}");
  // :1117-1119 `\boxedtext{text}`, a boxed statement under the abstract, headed "Key Messages" (TL 2025, 14 of the
  // sampled copies) or "Significance statement" (2312.04714's :1107, 7 copies; 18 papers: 2306.17210); the newer
  // copies take the heading as a first argument, `\boxedtext{heading}{text}` (2604.25257's :1271-1272, 44 of the 65
  // sampled copies). The heading leads the note's text, bold, as the box prints it.
  let has = |needle: &str| {
    shipped
      .as_deref()
      .is_some_and(|text| class_code_contains(text, needle))
  };
  if has("\\newcommand{\\@@boxedtext}[2]") {
    RawTeX!(r"\def\boxedtext#1#2{\@add@frontmatter{ltx:note}[role=boxedtext]{\textbf{#1} #2}}");
  } else {
    let heading = if has("\\textbf{Significance statement}\\par#1") {
      "Significance statement"
    } else {
      "Key Messages"
    };
    raw_tex(&format!(
      r"\def\boxedtext#1{{\@add@frontmatter{{ltx:note}}[role=boxedtext]{{\textbf{{{heading}}} #1}}}}"
    ))?;
  }
  // :143-150 the sans-serif font switches the class's headings use, which papers call (`\sffamilyfont`,
  // `\sffamilyfontbold`: 2505.18036).
  RawTeX!(
    r"\def\sffamilyfont{\sffamily}\def\sffamilyfontitalic{\sffamily\itshape\selectfont}
\def\sffamilyfontbold{\sffamily\bfseries\selectfont}\def\sffamilyfontbolditalic{\sffamily\bfseries\itshape\selectfont}
\def\sffamilyfontcn{\sffamily\fontseries{m}\fontshape{n}\selectfont}\def\sffamilyfontcnitalic{\sffamily\fontseries{m}\fontshape{it}\selectfont}
\def\sffamilyfontcnbold{\sffamily\bfseries\selectfont}\def\sffamilyfontcnbolditalic{\sffamily\fontseries{b}\fontshape{it}\selectfont}"
  );
  // :1676-1720 `\secsize`, `\subsecsize`, `\subsubsecsize` (TL 2025's copy; 2606.05448's :1660-1700), the heading
  // fonts, bold in each of the class's styles (2 papers: 2309.05250); their sizes and colours are print layout.
  RawTeX!(r"\def\secsize{\bfseries}\def\subsecsize{\bfseries}\def\subsubsecsize{\bfseries}");
  // :813 `\ps@opening`, the first page's style `\maketitle` selects (:1178), which documents extend (2606.29739
  // `\g@addto@macro\ps@opening`; OD #1036): empty, its head and foot are print layout.
  def_macro_noop("\\ps@opening")?;
  // Commands newer copies add (TL 2025's, of 2022, has neither): defined where the paper's copy has them, so a paper
  // whose copy does not can define its own. 2602.07066's copy :1232 `\otherabstract[heading]{text}`, a further
  // abstract under its own heading (5 papers), and :1935 `\figalttext[short]{long}`, a figure's alternative text,
  // which the class drops (`\relax`; 4 papers: 2608.22901, 2608.14294, 2609.06413) and which is kept as the image's
  // description, as acmart's `\Description` is (float_description.rs; OXIDIZED_DESIGN_DIVERGENCES #604).
  if let Some(text) = shipped.as_deref() {
    if class_code_contains(text, "\\newcommand\\otherabstract[2]") {
      RawTeX!(
        r"\newcommand\otherabstract[2][Other abstract heading]{\@add@frontmatter{ltx:abstract}[name={#1}]{#2}}"
      );
    }
    if class_code_contains(text, "\\newcommand\\figalttext[2]") {
      define_float_description("\\figalttext")?;
      DefMacro!("\\figalttext[]{}", sub[(short, long)] {
        Ok(float_description_tokens(short.as_ref(), &long))
      });
    }
  }
  // SetCrop/SetTrim/SetBleed are layout configs — gobble.
  def_macro_noop("\\SetCrop{}{}")?;
  def_macro_noop("\\SetTrim{}{}")?;
  def_macro_noop("\\SetBleed{}{}")?;
  // oup-authoring-template.cls:2733 `\DeclareRobustCommand\ORCID[1]{…\href
  // {https://orcid.org/#1}{\XeTeXLinkBox{…\pic{orcidlogo}…}}}`: the link with
  // the id as its text (the logo picture is out of scope).
  DefMacro!("\\ORCID{}", "\\href{https://orcid.org/#1}{#1}");

  // oup-authoring-template.cls, TL 2025's copy :2423-2435 (2102.02669's :2390-2400): required packages;
  // `\RequirePackage{multirow}` (TL 2025 :2426, 2102.02669 :2391; 39 papers of run 353 with `\multirow` undefined:
  // 2102.02669, 2104.08961, 2206.08262), `{url}` (:2428, :2393), `{mathrsfs}` (:2430, :2395).
  RequirePackage!("multirow");
  RequirePackage!("url");
  RequirePackage!("mathrsfs");
  RequirePackage!("booktabs");
  RequirePackage!("algorithm");
  RequirePackage!("algorithmicx");
  RequirePackage!("algpseudocode");
  RequirePackage!("listings");
  RequirePackage!("appendix");

  // Table rules and notes
  Let!("\\botrule", "\\bottomrule");
  DefMacro!("\\tablenotes[]", "\\begin{itemize}");
  DefMacro!("\\endtablenotes", "\\end{itemize}");

  // Organization address fields (oup-authoring-template.cls:1120-1127)
  DefMacro!("\\orgdiv{}", "#1");
  DefMacro!("\\orgname{}", "#1");
  DefMacro!("\\orgaddress{}", "#1");
  DefMacro!("\\street{}", "#1");
  DefMacro!("\\postcode{}", "#1");
  DefMacro!("\\state{}", "#1");
  DefMacro!("\\country{}", "#1");

  // {unlist} is the class's own unlabelled hanging list (oup-authoring-template.cls:2098-2106), so each `\item` is an
  // item and `\item[x]` keeps its label. Repro class-bindings/oup_unlist_items.
  RawTeX!(
    r"\newenvironment{unlist}{\begin{list}{}{\setlength{\labelwidth}{\z@}\setlength{\labelsep}{\z@}%
  \setlength{\topsep}{\medskipamount}\setlength{\itemsep}{3\p@}\setlength{\leftmargin}{2em}%
  \setlength{\itemindent}{-2em}}}{\end{list}}"
  );
  // (oup-authoring-template.cls:2303)
  DefEnvironment!(
    "{biography}{}{}",
    "<ltx:note role='biography'>#1 #2#body</ltx:note>",
    before_digest => {
      DefMacro!("\\author{}", "{\\bfseries #1\\enspace}");
    },
    mode => "internal_vertical"
  );

  // Predefined theorem styles (oup-authoring-template.cls:2370-2410)
  RequirePackage!("amsthm");
  Let!("\\th@thmstyleone", "\\th@plain");
  Let!("\\th@thmstyletwo", "\\th@plain");
  Let!("\\th@thmstylethree", "\\th@definition");
  Let!("\\th@thmstylefour", "\\th@remark");
});
