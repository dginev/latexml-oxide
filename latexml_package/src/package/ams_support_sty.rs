use latexml_core::{
  common::font::defsize,
  definition::origin::{DefinitionOrigin, OriginGuard},
};

use crate::prelude::*;

/// amsart.cls:350 — 10pt is the default size: `\@typesizes`, the sizes `\@xsetfontsize` picks from, unless a size
/// option already set them.
#[rustfmt::skip]
pub fn ams_size_default() -> Result<()> {
  raw_tex(r"\@ifundefined{@typesizes}{\def\@typesizes{\or{5}{6}\or{6}{7}\or{7}{8}\or{8}{10}\or{9}{11}\or{10}{12}\or{\@xipt}{13}\or{\@xiipt}{14}\or{\@xivpt}{17}\or{\@xviipt}{20}\or{\@xxpt}{24}}}{}")
}

/// amsart.cls/amsbook.cls/amsproc.cls:258-296 (the three classes' option blocks are the same): each size option sets
/// `\@mainsize`, `\@ptsize` and `\@typesizes`. Declared by the class bindings, as the classes declare them, so a class
/// loaded with a size (`\LoadClass[12pt]{amsart}`) sets it; ams_support declares them as no-ops (Perl
/// ams_support.sty.ltxml:31-39), as a package's `ProcessOptions` would run the document's size option again after the
/// class settled its own (and over a non-AMS class's `\@ptsize`).
#[rustfmt::skip]
pub fn declare_ams_size_options() -> Result<()> {
  // amsart.cls:169-170
  raw_tex(r"\providecommand{\@mainsize}{10}\providecommand{\@ptsize}{0}")?;
  ams_size_default()?;
  DeclareOption!("8pt", "\\def\\@mainsize{8}\\def\\@ptsize{8}\\def\\@typesizes{\\or{5}{6}\\or{5}{6}\\or{5}{6}\\or{6}{7}\\or{7}{8}\\or{8}{10}\\or{9}{11}\\or{10}{12}\\or{\\@xipt}{13}\\or{\\@xiipt}{14}\\or{\\@xivpt}{17}}");
  DeclareOption!("9pt", "\\def\\@mainsize{9}\\def\\@ptsize{9}\\def\\@typesizes{\\or{5}{6}\\or{5}{6}\\or{6}{7}\\or{7}{8}\\or{8}{10}\\or{9}{11}\\or{10}{12}\\or{\\@xipt}{13}\\or{\\@xiipt}{14}\\or{\\@xivpt}{17}\\or{\\@xviipt}{20}}");
  DeclareOption!("10pt", "\\def\\@mainsize{10}\\def\\@ptsize{0}\\def\\@typesizes{\\or{5}{6}\\or{6}{7}\\or{7}{8}\\or{8}{10}\\or{9}{11}\\or{10}{12}\\or{\\@xipt}{13}\\or{\\@xiipt}{14}\\or{\\@xivpt}{17}\\or{\\@xviipt}{20}\\or{\\@xxpt}{24}}");
  DeclareOption!("11pt", "\\def\\@mainsize{11}\\def\\@ptsize{1}\\def\\@typesizes{\\or{6}{7}\\or{7}{8}\\or{8}{10}\\or{9}{11}\\or{10}{12}\\or{\\@xipt}{13}\\or{\\@xiipt}{14}\\or{\\@xivpt}{17}\\or{\\@xviipt}{20}\\or{\\@xxpt}{24}\\or{\\@xxvpt}{30}}");
  DeclareOption!("12pt", "\\def\\@mainsize{12}\\def\\@ptsize{2}\\def\\@typesizes{\\or{7}{8}\\or{8}{10}\\or{9}{11}\\or{10}{12}\\or{\\@xipt}{13}\\or{\\@xiipt}{14}\\or{\\@xivpt}{17}\\or{\\@xviipt}{20}\\or{\\@xxpt}{24}\\or{\\@xxvpt}{30}\\or{\\@xxvpt}{30}}");
  Ok(())
}

/// Under `\documentstyle` an AMS class's compatibility tail lets `\proof` to `\relax` (amsart.cls:1917-1921,
/// amsproc.cls:1857, amsbook.cls:1870), so amsthm's binding defines no `{proof}` (amsthm_sty.rs). Called by the AMS
/// class bindings before they load ams_support, which amsaddr and the `\curraddr`/`\subjclass` autoloads load too.
pub fn mark_ams_class_compatibility() {
  if lookup_bool("2.09_COMPATIBILITY") {
    AssignValue!("amsthm.sty:ams_class_compatibility" => true, Some(Scope::Global));
  }
}

/// The class's real `\normalsize` (`declare_class_normal_size`), from the size option's `\@mainsize`
/// (amsart.cls:258-296): 8, 9, 10, `\@xipt` 10.95 for 11, `\@xiipt` 12. Called after the base class's own.
pub fn declare_ams_normal_size() -> Result<()> {
  let main = Expand!(T_CS!("\\@mainsize")).to_string();
  engine::latex_constructs::declare_class_normal_size(match main.trim() {
    "11" => Some(10.95),
    size => size.parse().ok(),
  });
  Ok(())
}

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own):
/// amsart: `\and` prints "and", in an `\address` too (`\address{Einstein Institute … \and Rutgers}`, 1712.02568).
/// Reaches a binding only while its `\author` at the call is still this binding's (the key is
/// `ledger::author_binding`): ams_core's amsart, amsproc and amsbook, amsaddr. Not lmcs: its own `\author` calls
/// `\lx@add@author`, so the observer records no author block (2306.08266, 2108.06944, 2402.09138). OmniBus loads this
/// binding lazily — its `\subjclass` autoload (omnibus_cls.rs:820), or the ambient `\curraddr` one (tex.rs:314) — so it
/// is reached only when that load comes before `\author`; otherwise OmniBus is inst_support's.
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "ams",
  binding: "ams_support.sty",
  and_word: true,
  // (their title pages print `\authors`, never `\@author`: amsart.cls:460-476, :638, :815-817; amsproc.cls:613,
  // :752-754; amsbook.cls:1356 — a document's tail on `\@author` prints nowhere, FX27b)
  title_page: FmTitlePageDecl {
    author: FmAuthorPage::Own(&["amsart.cls", "amsproc.cls", "amsbook.cls"]),
    // (their `\maketitle` runs `\@maketitle`: a document's own is the page in force, TP1b)
    maketitle_runs: &[
      ("amsart.cls", FmMaketitleRuns::Always, "amsart.cls:600-610"),
      (
        "amsproc.cls",
        FmMaketitleRuns::Always,
        "amsproc.cls:576-586",
      ),
      (
        "amsbook.cls",
        FmMaketitleRuns::Always,
        "amsbook.cls:1334-1337",
      ),
    ],
    ..FM_KERNEL_CONVENTIONS.title_page
  },
  // (the second family: 0.38 % unclassified over 2,903 census papers, a seeded classified sample 33 of 34 right, none
  // wrong — SYNC "FM S2b next family: ams_support", int110l)
  cite: "amsart.cls:599 `\\def\\and`; Perl ams_support.sty.ltxml:94 `\\lx@author@conj`; 1712.02568",
  ..FM_KERNEL_CONVENTIONS
};

#[rustfmt::skip]
LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  // Perl: ams_support.sty.ltxml — common support for AMS document classes

  //======================================================================
  // Document structure.

  Let!("\\@xp", "\\expandafter");
  Let!("\\@nx", "\\noexpand");

  // None of the options are vital, I think; deferred.
  // [though loading an unwanted amsfonts (noamsfonts) could be an issue]
  for option in [
    "a4paper", "letterpaper", "landscape", "portrait",
    "oneside", "twoside", "draft", "final", "e-only",
    "titlepage", "notitlepage",
    "openright", "openany", "onecolumn", "twocolumn",
    "nomath", "noamsfonts", "psamsfonts",
    "leqno", "reqno", "centertags", "tbtags", "fleqn",
    "8pt", "9pt", "10pt", "11pt", "12pt",
    "makeidx",
  ].iter() {
    DeclareOption!(*option, None);
  }
  // amsart.cls:169-170, 181-192, 213-219: the size machinery a class built on amsart redefines its size commands with
  // (m2an.cls:241 `\renewcommand\normalsize{\@xsetfontsize\normalsize 6\@adjustvertspacing…}`; 2609.37833, undefined
  // `\@xsetfontsize` then Fatal PushbackLimit). `\@xsetfontsize\cs N` sets `\cs` at the Nth of `\@typesizes`' sizes
  // (normalsize is 6), which the class's size options set (:258-296, `declare_ams_size_options`; 10pt the default, :350).
  RawTeX!(r"\chardef\@currsizeindex=6
\def\@xsetfontsize#1#2{\chardef\@currsizeindex#2\relax
  \edef\@tempa{\@nx\@setfontsize\@nx#1\@xp\ifcase\@xp\@currsizeindex\@typesizes\else{99}{99}\fi}\@tempa}
\def\@adjustvertspacing{\bigskipamount.7\baselineskip plus.7\baselineskip
  \medskipamount\bigskipamount \divide\medskipamount\tw@
  \smallskipamount\medskipamount \divide\smallskipamount\tw@
  \abovedisplayskip\medskipamount \belowdisplayskip \abovedisplayskip
  \abovedisplayshortskip\abovedisplayskip \advance\abovedisplayshortskip-1\abovedisplayskip
  \belowdisplayshortskip\abovedisplayshortskip \advance\belowdisplayshortskip 1\smallskipamount
  \jot\baselineskip \divide\jot 4 \relax}");
  ams_size_default()?;
  ProcessOptions!();

  //======================================================================
  // Font size commands: amsart.cls:171-208's, each a size of its own (Perl's aliases, KNOWN_PERL_ERRORS #1614), unless the
  // class amsaddr brings this binding over has its own: aims.cls:144 `\def\footnotesize{\Small}` ran itself (1007.0902
  // 1311.5138 1702.00362 2004.10961 2211.16085 2403.04707 2501.07693 2603.07588 2207.01804).

  let unset = |cs: &str| !is_defined(cs);
  // amsart.cls:171-181: steps through `\@typesizes`, from the entry nearest the size here, each relative to entry 6, the
  // `\normalsize`, as ours are. Perl's `size => 1/1.2` is a 0.83pt font (ams_support.sty.ltxml:46, KNOWN_PERL_ERRORS #404).
  if unset("\\larger") {
    RawTeX!(r"\newcommand\larger[1][1]{{\def\or##1##2{##1 }\xdef\lx@ams@sizes{\@typesizes}}\lx@ams@larger{#1}{\lx@ams@sizes}}");
    DefPrimitive!("\\lx@ams@larger{}{}", sub[(steps, sizes)] {
      let (steps, sizes) = (Expand!(steps).to_string(), Expand!(sizes).to_string());
      let steps = steps.trim().parse::<i32>().unwrap_or(1);
      let sizes: Vec<f64> = sizes.split_whitespace().filter_map(|size| size.parse().ok()).collect();
      if let (Some(normal), Some(now)) = (sizes.get(5), lookup_font().and_then(|font| font.size)) {
        let away = |size: &f64| (size / normal - now / defsize()).abs();
        let here = (0..sizes.len()).min_by(|&a, &b| away(&sizes[a]).total_cmp(&away(&sizes[b])));
        let there = (here.unwrap_or(5) as i32 + steps).clamp(0, sizes.len() as i32 - 1);
        merge_font(fontmap!(size => sizes[there as usize] / normal * defsize()));
      }
      Ok(Vec::new())
    });
  }
  if unset("\\smaller") { RawTeX!(r"\newcommand\smaller[1][1]{\larger[-#1]}"); }

  // \@xsetfontize
  if unset("\\TINY")  { DefPrimitive!("\\TINY",  None, font => { size => 3 }); }
  if unset("\\Tiny")  { DefPrimitive!("\\Tiny",  None, font => { size => 5 }); }
  if unset("\\SMALL") { DefPrimitive!("\\SMALL", None, font => { size => 7 }); }
  if unset("\\Small") { DefPrimitive!("\\Small", None, font => { size => 8 }); }
  if unset("\\HUGE")  { DefPrimitive!("\\HUGE",  None, font => { size => 29.8 }); }
  Let!("\\upn", "\\textup");

  //======================================================================
  // Sec. 3. The Preamble
  // Included packages
  // amsmath, amsthm,
  // amsfonts (unless noamsfonts)

  RequirePackage!("amsmath");
  // Perl ams_support.sty.ltxml:23 — `RequirePackage('amstex') if LookupValue('2.09_COMPATIBILITY')`.
  // 2.09_COMPATIBILITY is set by `\documentstyle` in tex_job.rs's compat
  // shim. Legacy AMS papers (e.g. alg-geom/9208004, alg-geom/9202004)
  // use `\documentstyle[12pt,verbatim]{amsart}` and rely on the AmS-TeX
  // `\Sb` / `\Sp` substack environments which are only defined by the
  // amstex binding.
  if lookup_bool("2.09_COMPATIBILITY") {
    RequirePackage!("amstex");
  }
  // amsart.cls:41-42 (amsproc.cls, amsbook.cls alike) marks amsthm.sty loaded (`\ver@amsthm.sty`), its theorem code
  // being the class's own; here amsthm's binding stands for it. A document that wants amsthm.sty itself unmarks it
  // (`\expandafter\let\csname ver@amsthm.sty\endcsname\relax`, then `\let\proof\relax…\usepackage{amsthm}`), which
  // the loader honours as LaTeX's `\@ifl@aded` does for this mark only (`amsthm.sty:class_marked`,
  // `state::unmarked_by_document`; user ruling 2026-10-14: no general loader `\ver@` rule; 1510.08833, 2106.07418).
  // Under an AMS class's `\documentstyle` the binding standing for its amsthm defines no `{proof}`
  // (`mark_ams_class_compatibility`, set by the AMS class bindings, not here: amsaddr loads this too).
  RequirePackage!("amsthm");
  AssignValue!("amsthm.sty:class_marked" => true, Some(Scope::Global));
  RequirePackage!("amsfonts");
  RequirePackage!("makeidx");

  // Useful packages:
  // amssymb,
  // amsmidx for multiple-indexes,
  // graphicx,
  // longtable,
  // upref makes references upcase?, upright?
  // xypic,

  //======================================================================
  // Sec. 4. Top Matter
  // FrontMatter:
  // (a class copied from amsart.cls has its stores of these names, `\let\addresses\@empty`, and runs
  // `\addresses\endgroup` at the document's end: they stay its own, as its sizes above; aims.cls, 1007.0902, 2207.01804)
  if unset("\\shorttitle") { DefMacro!("\\shorttitle{}", "\\lx@add@toctitle{#1}"); }
  // Author / address fields — preserve as ltx:note so the strings
  // reach the XML output instead of being gobbled (content-
  // preserving). These are typically the short-form variants
  // already covered by \author / \address from the main flow, but
  // when authors set them explicitly the values are still real
  // metadata.
  if unset("\\shortauthor") {
    DefMacro!("\\shortauthor{}",
      "\\lx@add@frontmatter{ltx:note}[role=shortauthor]{#1}");
  }
  if unset("\\authors") {
    DefMacro!("\\authors{}",
      "\\lx@add@frontmatter{ltx:note}[role=authors]{#1}");
  }
  // Perl `ams_support.sty.ltxml` L82: `DefMacro('\shortauthors{}', Tokens())`
  // — gobble (redundant running head). Match Perl; preserving it errored on a
  // literal `&` in the running head (catcode-4 `&` → stray-`&`). See 0709.4236
  // and aas_support_sty.rs.
  if unset("\\shortauthors") { def_macro_noop("\\shortauthors{}")?; }
  if unset("\\addresses") {
    DefMacro!("\\addresses{}",
      "\\lx@add@frontmatter{ltx:note}[role=addresses]{#1}");
  }
  // The AMS classes replace these setters with amsart's storage (`amsart_author_storage`);
  // without an AMS class (the `\curraddr`/`\subjclass` autoloads) `\author` stores nothing.
  RawTeX!(r"\def\lx@ams@addto@authors#1#2{}");
  // Perl's `\shorttitle{}` setter above stays without an AMS class; amsart.cls:457's `\title` stores the short title
  // in `\shorttitle` itself (`amsart_author_storage`).
  RawTeX!(r"\def\lx@ams@set@shorttitle#1{}");
  DefMacro!("\\publname{}",
    "\\lx@add@frontmatter{ltx:note}[role=publication]{#1}");

  // The class's refused `\title` runs first for its side effects, as under the kernel's (sect05.rs `\title`,
  // OXIDIZED_DESIGN #482: the cvpr template's `\thetitle` under acmart, 2506.01799).
  // amsart.cls:457 (amsbook.cls:436, amsproc.cls:435) `\renewcommand*{\title}`, :551-568 `\def\dedicatory#1`,
  // `\def\keywords#1`, `\def\translator#1`, :555 `\newcommand*\subjclass`: none is `\long`, so a paragraph's end in
  // the argument ends the call, "Paragraph ended before \subjclass was complete" (tex.web §396), and the paragraphs
  // after it stay the document's. A `\subjclass{…: 65N12, 74G65` whose `}` never comes took the rest of the document
  // into the classification, every `\label` with it (2212.11488, 81 of 153 references dangling). Guard
  // `perfect_kernel_batch79m::an_unclosed_subjclass_ends_at_the_paragraph`.
  // amsart.cls:458-459 `\@dblarg`s it, as `\author`: the stored short title (`\lx@ams@set@shorttitle`) is the title
  // when none is given, empty for an explicit `[]`.
  DefMacro!("\\title[]{}", sub[(short, title)] {
    let stored = short.clone().unwrap_or_else(|| title.clone());
    Ok(Invocation!(
      T_CS!("\\lx@ams@title"),
      vec![Some(short.unwrap_or_default()), Some(title), Some(stored)]
    ))
  }, short => true);
  DefMacro!("\\lx@ams@title{}{}{}",
    "\\lx@replay@class@setter{title}{#1}{#2}\\gdef\\@shorttitle{#1}\\lx@ams@set@shorttitle{#3}\\gdef\\@title{#2}\\if\\relax\\detokenize{#1}\\relax\\else\\lx@add@toctitle{#1}\\fi\\lx@add@title{#2}");

  DefMacro!("\\lx@author@sep", ",\\ ");
  DefMacro!("\\lx@author@conj", "\\ and\\ ");   // \@@and

  // \author[shortname]{name} Use one \author per author
  // followed by whatever contact information applies to that author.
  // What to do with shortauthor ?  (Perl PR #2767)
  // amsart's `\author` is `\@dblarg`'d (amsart.cls:460-477): an absent short name is the full
  // one, an explicit `[]` gives none.
  DefMacro!("\\author[]{}", sub[(short, name)] {
    let stored = short.clone().unwrap_or_else(|| name.clone());
    Ok(Invocation!(
      T_CS!("\\lx@ams@author"),
      vec![Some(short.unwrap_or_default()), Some(name), Some(stored)]
    ))
  });
  DefMacro!("\\lx@ams@author{}{}{}",
    "\\def\\@shortauthor{#1}\\def\\@author{#2}\\lx@ams@addto@authors{#3}{#2}\\lx@add@authors@append{#2}");

  DefMacro!("\\datename", None, "\\textit{Date}:");

  DefMacro!("\\@commby", "Communicated by");
  DefMacro!("\\curraddrname", "{\\itshape Current address}");
  DefMacro!("\\emailaddrname", "{\\itshape Email address}");
  DefMacro!("\\urladdrname", "{\\itshape URL}");
  DefMacro!("\\translname", "Translated by");
  DefMacro!("\\keywordsname", None, "Key words and phrases");

  // Various frontmatter creator contact information; attaches to previous \author
  DefMacro!("\\contrib[]{}", "\\lx@add@creator[role=contributor, name={#1}]{#2}");
  DefMacro!("\\commby{}",    "\\lx@add@creator[role=communicator,name={\\@commby~}]{#1}");
  DefMacro!("\\address[Default:\\lx@contact@address@name]{}", "\\lx@add@address[name={#1}]{#2}");
  DefMacro!("\\curraddr[]{}",
    "\\lx@add@contact[role=current_address,name={\\curraddrname\\if\\relax\\detokenize{#1}\\relax\\else{, #1}\\fi:\\ }]{#2}");
  // amsart.cls:538-546 (amsproc.cls:516-524, amsbook.cls:486-494) set the address in `\ttfamily`: an
  // `ann\string_able@a.edu` reads '_' (2101.10462, 2501.04035).
  DefMacro!("\\email[]{}",
    "\\lx@add@email[name={\\emailaddrname\\if\\relax\\detokenize{#1}\\relax\\else{, #1}~\\fi:\\ }]{\\lx@address@urlfont{#2}}");
  DefMacro!("\\urladdr[]{}",
    "\\lx@add@url[name={\\urladdrname\\if\\relax\\detokenize{#1}\\relax\\else{, #1}~\\fi:\\ }]{\\lx@address@urlfont{#2}}");
  DefMacro!("\\lx@ams@dedicatory{}", "\\lx@add@contact[role=dedicatory]{#1}", short => true);
  DefMacro!("\\dedicatory", sub[_args] { post_title_topmatter("\\lx@ams@dedicatory") });
  // amsart's raw `\maketitle` internals, reached when a derivative class
  // redefines `\maketitle`/`\@maketitle` on top of `\LoadClass{amsart}`
  // (resphilosophica.cls:323 `\author@andify\authors`, :358 `\ifx\@empty
  // \@dedicatory`, :259/:364 `\@setabstract`): amsart.cls:803 `\author@andify`
  // (an and-joiner over the captured authors), :552 `\let\@dedicatory\@empty`,
  // :856 `\@setabstract` (typesets the captured abstract). The frontmatter
  // is already emitted by the `\lx@add@*` capture at the declaration sites,
  // so these run inert (RUST-ONLY: Perl's amsart path never reaches the raw
  // layout); the AMS classes replace `\author@andify` with amsart's joiner over
  // their author storage (`amsart_author_storage`). Guard:
  // `perfect_kernel_batch54::amsart_maketitle_internals_are_defined`.
  Let!("\\@dedicatory", "\\@empty");
  DefMacro!("\\author@andify{}", "");
  DefMacro!("\\@setabstract", "");
  DefMacro!("\\dateposted{}",   "\\lx@add@date[role=posted]{#1}");
  DefMacro!("\\translator[]{}", "\\lx@add@translator[name={\\translname~}]{#2}", short => true);
  // (each records that the binding's own setter ran: `amsart_class_internals`'s hand-over of a document's own store)
  DefMacro!(
    "\\lx@ams@keywords{}",
    "\\global\\let\\lx@ams@keywords@given\\@empty\\lx@add@keywords[name={\\keywordsname:~}]{#1}",
    short => true
  );
  DefMacro!("\\keywords", sub[_args] { post_title_topmatter("\\lx@ams@keywords") });

  // \thanks{} ( == ack, not latex's \thanks, not in author)
  // make a throwaway optional argument available for OmniBus use
  // amsart.cls:836 `\@setthanks` prints each `\thanks` in the first-page footnote with no label: a class with no
  // `\thanksname` names it by the role's default, none unless its binding sets one (resphilosophica's
  // "Acknowledgments"; FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921).
  DefMacro!("\\thanks[]{}",
    "\\lx@add@pubnote[role=thanks,name={\\@ifundefined{thanksname}{\\lx@pubnote@thanks@name}{\\thanksname}}]{#2}");

  // Non-standard but makes it easier to create bindings for variations on AMS classes;
  // just redefine this macro
  DefMacro!("\\@subjclassyear", None, "1991");

  DefMacro!("\\subjclassname", None,
    "\\textup{\\@subjclassyear} Mathematics Subject Classification");
  // amsart.cls:781-789 (amsproc.cls, amsbook.cls alike): the name of each MSC edition, which classes built on amsart
  // read: quantumdust.cls:278-286 re-dresses `\subjclass` to warn `\ClassWarning{\@classname}` on an
  // `\@ifundefined{subjclassname@#1}` edition (2606.20943). `\@classname` itself is the class's own (amsart.cls:58-60),
  // set in each class binding.
  RawTeX!(r"\@namedef{subjclassname@1991}{\textup{1991} Mathematics Subject Classification}
\@namedef{subjclassname@2000}{\textup{2000} Mathematics Subject Classification}
\@namedef{subjclassname@2010}{\textup{2010} Mathematics Subject Classification}
\@namedef{subjclassname@2020}{\textup{2020} Mathematics Subject Classification}");
  // Perl ams_support.sty.ltxml:131-137, a pure expansion: `#2`'s tokens go to the frontmatter as read (a string
  // round-trip made 1902.09816's `{\sc AMS Subject Classification:} 06B05` `\scAMS`).
  DefMacro!("\\subjclass", sub[_args] { post_title_topmatter("\\lx@ams@subjclass") });
  // The edition a `\subjclass` without one names: Perl's, the last given, unless the class has its own
  // (`amsart_class_internals`). The name is the `\subjclassname` in force when the frontmatter is made, as amsart
  // prints the one in force at `\maketitle` (amsart.cls:657, :832; 0811.1789 renews it after its `\subjclass`).
  DefMacro!("\\lx@ams@subjclass@edition", None, "\\@subjclassyear");
  // What the call (year, codes) does to `\subjclassname`: here nothing, the name following `\@subjclassyear`; the AMS
  // classes let it to the edition's, or to the one the codes support (`\lx@msc@infer`, `amsart_class_internals`),
  // which then names the scheme.
  DefMacro!("\\lx@ams@subjclass@setname{}{}", "\\let\\lx@msc@edition\\lx@msc@empty");
  DefMacro!("\\lx@ams@subjclass[Default:\\lx@ams@subjclass@edition]{}",
    "\\ifx.#1.\\else\\xdef\\@subjclassyear{#1}\\fi\\lx@ams@subjclass@setname{#1}{#2}\\global\\let\\lx@ams@subjclass@given\\@empty\
     \\lx@msc@year{#1}\\lx@ams@subjclass@add{#2}",
    short => true);
  // amsart prints the last call alone (amsart.cls:555-556); an earlier one, kept here, is named by its own edition.
  DefMacro!("\\lx@ams@subjclass@add{}{}",
    "\\gdef\\lx@ams@subjclass@last{#1}\\lx@add@classification[scheme={#1 Mathematics Subject Classification},\
     name={\\lx@ams@subjclass@label{#1}:~}]{#2}");
  RawTeX!(r"\def\lx@ams@subjclass@label#1{\def\lx@ams@subjclass@this{#1}%
\ifx\lx@ams@subjclass@this\lx@ams@subjclass@last\subjclassname\else#1 Mathematics Subject Classification\fi}");

  // amsart.cls:723-725 `\@setcopyright` prints the copyright only with a year (`\ifx\@empty\copyrightyear\else`; and
  // only with a series logo, `\ifx\@empty\@serieslogo`, which the frontmatter keeps as metadata): a class's
  // `\copyrightinfo{}{}` default (jgcc.cls:397; 2309.03819, 2401.15504) adds none. Perl ams_support.sty.ltxml:139 adds
  // ", " (KNOWN_PERL_ERRORS #959). The one empty-year test, the amsart variant's too (`amsart_class_internals`).
  DefMacro!("\\lx@ams@add@copyright{}{}", "\\if\\relax\\detokenize{#1}\\relax\\else\\lx@add@copyright{#1, #2}\\fi");
  DefMacro!("\\copyrightinfo{}{}", "\\lx@ams@add@copyright{#1}{#2}");

  // amsart.cls:723, :831 (amsbook.cls:554, :1382; amsproc.cls:674, :768) set the copyright and the date, which the
  // frontmatter holds: nothing more where a paper's own page calls them (1912.09347, 2203.07959; math0505518, math0602226).
  def_macro_noop("\\@setcopyright")?;
  def_macro_noop("\\@setdate")?;
  // amsart.cls:1059 (amsbook.cls:838, amsproc.cls:996): what follows a heading's number, made by the heading itself; a
  // paper's own definition is the first, as in the class.
  {
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    def_macro_noop("\\@secnumpunct")?;
  }

  def_macro_noop("\\pagespan{}{}")?; // ?
  // (amsart.cls:123 prints `\@PII` with no label)
  DefMacro!("\\PII{}",  "\\lx@add@classification[scheme=PII,name={}]{#1}");
  DefMacro!("\\ISSN{}", "\\lx@add@classification[scheme=ISSN,name={}]{#1}");

  DefMacro!("\\currentvolume", None, "");
  DefMacro!("\\currentissue", None, "");
  DefMacro!("\\currentmonth", None, "");
  DefMacro!("\\currentyear", None, "");
  DefMacro!("\\volinfo", None, "");
  // amsart.cls:121-143, :680: the first page prints `\volinfo` ("Volume 12, Number 3, March 2024") alone — no label
  // (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921).
  DefMacro!("\\issueinfo{}{}{}{}",
    "\\def\\currentvolume{#1}\\def\\currentissue{#2}\\def\\currentmonth{#3}\\def\\currentyear{#4}\\def\\volinfo{Volume \\currentvolume, Number \\number0\\currentissue, \\currentmonth\\ \\currentyear}\\lx@add@pubnote[role=volume,name={}]{\\volinfo}");

  // abstract otherwise defined in LaTeX.pool
  DefMacro!("\\abstractname", None, "\\textsc{Abstract}");

  //======================================================================
  // Sec. 5. Document Body

  // Mostly normal LaTeX

  // For multiple indexes:
  // \usepackage{amsmidex}
  // \makeindex{name of index file}
  // \makeindex{name of index file}
  //
  // \index{name of index}{index term}   ...
  // \Printindex{name of index}{title of index} ...

  DefMacro!("\\format@title@abstract{}", "#1. ");
  DefMacro!("\\format@title@section{}", "\\lx@tag[][.\\space]{\\thesection}#1");
  DefMacro!("\\format@title@subsection{}", "\\lx@tag[][.\\space]{\\thesubsection}#1");
  DefMacro!("\\format@title@subsubsection{}", "\\lx@tag[][.\\space]{\\thesubsubsection}#1");

  DefMacro!("\\format@title@description{}", "\\lx@tag[][:\\space]{#1}");
  // amsart.cls:933's `\hspace\labelsep` (Perl ams_support:177 drops it), cancelled by the label box.
  DefMacro!("\\descriptionlabel{}", "\\hspace\\labelsep\\normalfont\\bfseries #1:\\space");

  //======================================================================
  // Sec 6. Floating objects: Figures and tables
  // Normal LaTeX

  // For compatibility — Perl ams_support.sty.ltxml L194-200.
  // When 2.09_COMPATIBILITY is set (via \documentstyle), define the
  // LaTeX-2.09-era `pf` / `pf*` environment aliases for `proof`.
  // Sandbox paper 0802.1100 (and similar 2.09-style submissions) uses
  // `\begin{pf}` which isn't in modern amsart; this restores the alias.
  //
  // PERL-FAITHFUL: Perl ONLY provides the `pf` env alias in 2.09 mode.
  // Modern amsart papers that use `\newcommand{\pf}{...}` (e.g.
  // Pfaffian operator) AFTER `\begin{document}` rely on `\pf` being
  // undefined at that point. Pre-providing it via `\AtBeginDocument`
  // (our previous behavior) caused `is_definable_latex` to refuse
  // the user's redefinition, leaving `\pf` as `\begin{@proof}` —
  // which then expanded in `$\pf$` math context and triggered
  // `\itshape`/`\not@math@alphabet@@` cascades (witness 1102.0135,
  // ~100 errors via `\itdefault invalid in math mode` →
  // `\lx@end@inline@math` mode-mismatch loop).
  //
  // Trade-off vs Perl: papers that genuinely use `\begin{pf}` for
  // amsart's proof-alias env will emit one "undefined macro {pf}"
  // error. Perl emits the same error (verified on minimal repro;
  // Perl reports "Conversion complete: 1 error; 1 undefined
  // macro[{pf}]"). Removing our preemptive `\AtBeginDocument` block
  // makes Rust match Perl exactly on both cases.
  if lookup_bool("2.09_COMPATIBILITY") {
    DefMacro!("\\defaultfont", "\\normalfont");
    DefMacro!("\\rom", "\\textup");
    // amsart.cls:1921-1923 (amsbook.cls:1870-1872, amsproc.cls:1857-1859): `pf` is `\@newpf[\proofname]`, the
    // proof's code with no group, so a bare `\pf` never `\endpf`ed leaves no environment open; Perl's
    // `\begin{@proof}` opened a group per `\pf`, left open to the end (math9807091, math9512221; KNOWN_PERL_ERRORS #1435).
    raw_tex(
      "\\newenvironment{pf}{\\@proof[\\proofname]}{\\end@proof}\
       \\newenvironment{pf*}[1]{\\@proof[#1]}{\\end@proof}"
    )?;
  }
  // The same line of the classes relaxes `\proof` and `\endproof`: a bare `\proof` prints nothing (alg-geom9505003,
  // alg-geom9710018, math9902057, 1305.0622), `\begin{proof}` is undefined.
  if lookup_bool("amsthm.sty:ams_class_compatibility") {
    raw_tex(r"\let\proof\relax\let\endproof\relax")?;
  }

  // (The AMS classes' caption format, `\format@title@figure`/`\format@title@table` in Perl's binding here,
  // ams_support.sty.ltxml:192-193, is the classes' own: `ams_class_caption_format`.)

  // Excersise environments ??:
  // xca "must be defined with \theoremstyle{definition} and \newtheorem ???
  // xcb only for monographs, at end of chapter

  //======================================================================
  // Sec 7. Bibliographic References
  // \bibliographicstyle{}  amsplain or amsalpha
  // \bibliography{bibfile}
  // Normal LaTeX

  DefMacro!("\\bysame", " by same author");
  DefMacro!("\\bibsetup", None, "");

  //======================================================================
  // Sec 8 Monograph Formatting:

  // TOC's should be built by latexml... ?
  def_macro_noop("\\tocpart{}{}{}")?;
  def_macro_noop("\\tocchapter{}{}{}")?;
  def_macro_noop("\\tocsection{}{}{}")?;
  def_macro_noop("\\tocsubsection{}{}{}")?;
  def_macro_noop("\\tocsubsubsection{}{}{}")?;
  def_macro_noop("\\tocparagraph{}{}{}")?;
  def_macro_noop("\\tocsubparagraph{}{}{}")?;
  def_macro_noop("\\tocappendix{}{}{}")?;
  DefMacro!("\\contentsnamefont", None, "\\scshape");

  DefMacro!("\\labelenumi", None, "(\\theenumi)");
  DefMacro!("\\labelenumii", None, "(\\theenumii)");
  DefMacro!("\\labelenumiii", None, "(\\theenumiii)");
  DefMacro!("\\labelenumiv", None, "(\\theenumiv)");

  DefRegister!("\\normaltopskip"    => Glue!("10pt"));
  DefRegister!("\\linespacing"      => Dimension::from_str("1pt")?);
  DefRegister!("\\normalparindent"  => Dimension::from_str("12pt")?);
  DefRegister!("\\abovecaptionskip" => Glue!("12pt"));
  DefRegister!("\\belowcaptionskip" => Glue!("12pt"));
  DefRegister!("\\captionindent"    => Glue!("3pc"));
  // amsart.cls:1385, amsbook.cls:1281, amsproc.cls:1321 (read by `reset_float_box`)
  RawTeX!(r"\def\@floatboxreset{\global\@minipagefalse \centering}");
  DefPrimitive!("\\nonbreakingspace", "\u{00A0}");
  DefMacro!("\\fullwidthdisplay", None, "");
  DefRegister!("\\listisep" => Glue::new(0));

  DefMacro!("\\calclayout", None, "");
  DefMacro!("\\indentlabel", None, "");

  //======================================================================
  DefMacro!("\\@True", None, "00");
  DefMacro!("\\@False", None, "01");

  // amsart.cls:63-74 (amsproc.cls, amsbook.cls alike): `\newswitch{<name>}` makes `\?@<name>` the `\@False` (or the
  // optional `[True]`) its tests read, `\setFalse`/`\setTrue` set it. Perl implements them (ams_support.sty.ltxml:
  // 254-258); the earlier port stubbed them as no-ops, so a `\setTrue{toc}` set nothing. The class lines verbatim. The
  // tests over them, `\except`, `\for` and `\forany`, are the classes' own (`amsart_class_internals`).
  RawTeX!(r"\newcommand\newswitch[2][False]{%
  \expandafter\@ifdefinable\csname ?@#2\endcsname{%
    \global\expandafter\let\csname ?@#2\expandafter\endcsname
      \csname @#1\endcsname
  }%
}
\newcommand{\setFalse}[1]{%
  \expandafter\let\csname ?@#1\endcsname\@False
}
\newcommand{\setTrue}[1]{%
  \expandafter\let\csname ?@#1\endcsname\@True
}");

  DefMacro!("\\Mc", None, "Mc");

  // Generated comma and "and" separated lists...
  // \andify, \xandlist, \nxandlist

  //======================================================================

  // \URLhref{url} — hyperref-style URL reference (Round-34 surpass-
  // Perl: was gobbled). Route through our \URL → \@ams@url chain.
  DefMacro!("\\URLhref{}", "\\URL{#1}");
  // \URL — complex catcode manipulation, stubbed as simple macro
  // that delegates to \@ams@url to get the href attribute set (Perl L282-294).
  DefMacro!("\\URL{}", "\\@ams@url{#1}");
  DefConstructor!("\\@ams@url {}",
    "<ltx:ref href='#href'>#1</ltx:ref>",
    enter_horizontal => true,
    properties => sub[args] {
      let url_str = args[0].as_ref().map(|t| t.to_string()).unwrap_or_default();
      Ok(stored_map!("href" => clean_url(&url_str)))
    });

  DefMacro!("\\MR{}", "MR #1");
  // \MRhref{label} — Math Reviews link; preserve as note (the link
  // target encodes the MR id which is genuine reference metadata).
  DefMacro!("\\MRhref{}", "\\lx@add@frontmatter{ltx:note}[role=mr-ref]{#1}");
  // amsbook.cls:1779 / amsart `\markleft{}` — a running-head mark, ignored
  // like `\markright`/`\markboth` (Author_Handbook_Memo).
  def_primitive_noop("\\markleft{}")?;
});

/// amsart's author storage (amscls/amsart.cls:460-477, amsbook.cls the same): `\authors`,
/// `\shortauthors` and `\addresses` are parameterless macros, empty until `\author[#1]{#2}` adds
/// its names, joined by `\and`; a document's `\maketitle` or running head prints them. Perl's
/// ams_support reads an argument (ams_support.sty.ltxml:82-84), gobbling the next token: "Written
/// by \authors\ (…)" lost its text, and 2605.03453's `\authors` inside a tabular swallowed its
/// `\end` (KNOWN_PERL_ERRORS #366). amsart's `\maketitle` keeps `\and` (amsart.cls:599-621), which
/// the kernel title code clears as article's does, so the class empties that step
/// (`\lx@maketitle@clear@and`): a document's own `\renewcommand\and` survives the title too.
/// `\addresses` stays empty: LaTeXML builds the addresses from `\address`. The one-argument setters
/// stay for the classes that call them (aas_support gobbles 0709.4236's `\shortauthors{…&…}`, an
/// aastex paper); here a setter-style call typesets its text, as in pdflatex. Not modelled: amsart's
/// `\maketitle` rewrites `\shortauthors` for the running head (`\andify`, or the short title when
/// empty, amsart.cls:604-606).
pub fn amsart_author_storage() -> Result<()> {
  RequirePackage!("amsgen");
  // amsart.cls:457 (amsbook.cls:436, amsproc.cls:435) `\title[#1]{#2}` does `\gdef\shorttitle{#1}`: `\shorttitle` is
  // the stored text, never a setter, so a `\markboth{\shorttitle}{…}` reads no argument (2605.00173, 2605.00190).
  Let!("\\shorttitle", "\\@empty");
  RawTeX!(r"\def\lx@ams@set@shorttitle#1{\gdef\shorttitle{#1}}");
  Let!("\\authors", "\\@empty");
  Let!("\\shortauthors", "\\@empty");
  Let!("\\addresses", "\\@empty");
  RawTeX!(
    r"\def\lx@ams@addto@authors#1#2{%
  \ifx\@empty\authors\gdef\authors{#2}\else\g@addto@macro\authors{\and#2}\fi
  \@ifnotempty{#1}{\ifx\@empty\shortauthors\gdef\shortauthors{#1}\else\g@addto@macro\shortauthors{\and#1}\fi}}
\let\lx@maketitle@clear@and\relax"
  );
  // amsart's list joiners over that storage (amsart.cls:580-598, :803-807; its `\newcommand`s as
  // `\long\def`, the class having no earlier definition to guard): a derived
  // class prints `\authors` through them (resphilosophica.cls:323 `\author@andify\authors`:
  // "A, B, and C"), where ams_support's inert `\author@andify` left the names run together.
  RawTeX!(
    r"\long\def\xandlist#1#2#3#4{\@andlista{{#1}{#2}{#3}}#4\and\and}
\def\@andlista#1#2\and#3\and{\@andlistc{#2}\@ifnotempty{#3}{%
  \@andlistb#1{#3}}}
\def\@andlistb#1#2#3#4#5\and{%
  \@ifempty{#5}{%
    \@andlistc{#2#4}%
  }{%
    \@andlistc{#1#4}\@andlistb{#1}{#3}{#3}{#5}%
  }}
\let\@andlistc\@iden
\long\def\nxandlist#1#2#3#4{%
  \def\@andlistc##1{\toks@\@xp{\the\toks@##1}}%
  \toks@{\toks@\@emptytoks \@andlista{{#1}{#2}{#3}}}%
  \the\@xp\toks@#4\and\and
  \edef#4{\the\toks@}%
  \let\@andlistc\@iden}
\def\@@and{and}
\long\def\andify{%
  \nxandlist{\unskip, }{\unskip{} \@@and~}{\unskip, \@@and~}}
\def\author@andify{%
  \nxandlist {\unskip ,\penalty-1 \space\ignorespaces}%
    {\unskip {} \@@and~}%
    {\unskip ,\penalty-2 \space \@@and~}%
}"
  );
  Ok(())
}

/// amsart's `\uppercasenonmath` (amscls/amsart.cls:405-426; amsproc.cls:383-404 and
/// amsbook.cls:384-405 identical): uppercases a macro's text in place, leaving its `$…$` and
/// `\(…\)` math as is, for the class's own title code and derived classes' titles and running
/// heads. Neither Perl binding ports it (ams_core.cls.ltxml, ams_support.sty.ltxml), so it was
/// undefined. The class lines verbatim, each `\newcommand` as `\long\def` (the class has no earlier
/// definition to guard); `\Mc`'s `\providecommand` is already in `ams_support`. Not ported: the
/// textcase switch (amsart.cls:427-430, `\altucnm` in place of `\uppercasenonmath` when
/// `\MakeTextUppercase` is defined), whose `\edef#1{\the\toks@}` after `\MakeTextUppercase{\toks@{#1}}`
/// empties the title here (RED repro sectioning-frontmatter/amsart_uppercasenonmath_textcase_keeps_the_title).
pub fn amsart_uppercase_nonmath() -> Result<()> {
  RequirePackage!("amsgen");
  RawTeX!(
    r"\long\def\uppercasenonmath#1{\toks@\@emptytoks
  \@xp\@skipmath\@xp\@empty#1$$%
  \edef#1{{\@nx\protect\@nx\@upprep\the\toks@}}%
}
\long\def\@upprep{%
  \spaceskip1.3\fontdimen2\font plus1.3\fontdimen3\font
  \upchars@}
\long\def\upchars@{%
  \def\ss{SS}\def\i{I}\def\j{J}\def\ae{\AE}\def\oe{\OE}%
  \def\o{\O}\def\aa{\AA}\def\l{\L}\def\Mc{M{\scshape c}}}
\long\def\@skipmath#1$#2${%
  \@xskipmath#1\(\)%
  \@ifnotempty{#2}{\toks@\@xp{\the\toks@$#2$}\@skipmath\@empty}}%
\long\def\@xskipmath#1\(#2\){%
  \uppercase{\toks@\@xp\@xp\@xp{\@xp\the\@xp\toks@#1}}%
  \@ifnotempty{#2}{\toks@\@xp{\the\toks@\(#2\)}\@xskipmath\@empty}}%
"
  );
  Ok(())
}

/// amsart.cls:1386-1410 (amsbook.cls:1282, amsproc.cls:1322) `\@makecaption`: "#1.\enspace #2" for every caption type, a
/// newfloat type's and a listing's as a figure's (`\lx@makecaption`, latex_constructs_rust_only.rs), the `\enspace` a
/// space here; and the fonts it sets them in (amsart.cls:1354-1355), whose `\@captionheadfont` tells caption the class is
/// an AMS one (caption_sty.rs `CAPTION_DEFAULT_LABELSEP`, caption3.sty:1138). The classes' own, so their bindings call
/// it (ams_core_cls.rs, amsbook_cls.rs; lmcs and acmart through amsart), not ams_support, which amsaddr and the
/// `\curraddr`/`\subjclass` autoloads bring to any class: under article the captions keep the kernel's "Figure 1:",
/// "Listing 1:", and under caption "Program 1:" (pdflatex), where Perl's ams_support.sty.ltxml:192-193 gives figures
/// and tables ". " there too (KNOWN_PERL_ERRORS #1140). Guards
/// `perfect_kernel_batch78y::{amsart_newfloat_caption_takes_the_class_format, caption_*, amsaddr_*}`.
pub fn ams_class_caption_format() -> Result<()> {
  DefMacro!("\\@captionheadfont", "\\scshape");
  DefMacro!("\\@captionfont", "\\normalfont");
  DefMacro!("\\lx@makecaption{}{}", "\\lx@tag[][. ]{\\lx@fnum@@{#1}}#2");
  DefMacro!("\\format@title@figure{}", "\\lx@makecaption{figure}{#1}");
  DefMacro!("\\format@title@table{}", "\\lx@makecaption{table}{#1}");
  Ok(())
}

/// The amsart class internals that documents and `.ldf` files call directly (amscls/amsart.cls; amsproc.cls and
/// amsbook.cls carry the same lines), for the three class bindings (ams_core_cls.rs), not the ams_support loads an
/// autoload makes in other classes. The class lines verbatim, a `\newcommand` as `\def`:
/// - :75-96 `\except`, `\for`, `\forany` over the `\newswitch` switches, with the switches the class declares,
///   `runhead` (:305) and `toc`/`lof`/`lot` (:1143-1145): `\section{\for{toc}{<short>}\except{toc}{<long>}}` keeps the
///   long title in the body (run-347 inventory 89 + 73 papers; 1304.2934, 1601.05128, 1912.08145).
/// - :555, :789 the edition a `\subjclass` without one names, 2020 at each call (`\subjclass[2][2020]`), where Perl's
///   binding names 1991, or the year an earlier call gave (ams_support.sty.ltxml:131-136; KNOWN_PERL_ERRORS #1337);
///   :556-562 each call lets `\subjclassname` be its edition's name, over one the preamble renewed (1501.02464,
///   2503.20773), or warns of an unknown edition and keeps it (`\subjclass[]`: 1001.1600, 1601.08172), where Perl's
///   name follows the last year given (KNOWN_PERL_ERRORS #1341); the edition the codes support where they refute the
///   class's (`\lx@msc@infer`, OXIDIZED_DESIGN_DIVERGENCES #1168: 1501.02464's discarded renewal, 0904.0450), the
///   scheme alone where the name kept is the author's (`[2011]` after a renewal).
/// - :554, :564 `\@keywords` and `\@subjclass`, empty: `\keywords` and `\subjclass` give the frontmatter, so a
///   document's own print of them (2510.22858 `\ifx\@keywords\@empty\else…`) prints nothing twice, as `\@dedicatory`;
///   :114 `\@dateposted` and :710-711 `\@PII` alike (memo-l.cls:116-171's abstract-page notes read them: 2412.15928).
///   A document's own `\subjclass` or `\keywords` that stores them as amsart's does (amsart.cls:553-564; 2004.06211:12
///   `\renewcommand*\subjclass[2][2000]{\def\@subjclass{#2}…}`) has them printed by amsart's `\maketitle` (:657-658, a
///   first-page footnote): the `\maketitle` hands a non-empty stored one (a parameterless macro,
///   `\iflx@ams@stored@value`; not edpsmath.cls:326's placeholder taking an argument) to the frontmatter, as the
///   binding's own setter would (`\lx@ams@stored@topmatter`, at `\lx@maketitle@begin`), unless that setter ran
///   (`\lx@ams@subjclass@given`, `\lx@ams@keywords@given`), so a paper using the class's commands is unchanged, nor
///   when the K11 reroute owns a raw class's `\keywords` store (`\iflx@ams@keywords@rerouted`; a class wrapping
///   acmart, which loads amsart). Perl loses them (OXIDIZED_DESIGN_DIVERGENCES #902; 1009.1929 too).
/// - :687-689 `\copyrightinfo{0000}{(copyright holder)}`, the defaults `\copyrightyear`/`\copyrightholder` (2403.17965).
/// - :837, :856-864 `\abstractbox` and `\@setabstract`/`\@setabstracta`, which set a box an abstract-like environment
///   of the document's fills (1512.02361 and 2602.22909 `{abstracts}`, 2303.07306 and 2201.00740 `{acknowledgements}`,
///   all amsart's own `{abstract}` code under another name): `\maketitle` sets it and makes `\@setabstract` `\relax`,
///   so one after the title is set where it ends (`\ifx\@setabstract\relax \@setabstracta \fi`; the acknowledgements).
///   The box `\maketitle` sets is the title page's abstract, as amsart's `{abstract}` fills it: the frontmatter abstract
///   (`<ltx:abstract>`, 1512.02361's English and French abstracts). The kernel `{abstract}` gives the frontmatter and
///   leaves the box void. Before, `\@setabstract` was an empty macro and the box was never set (1512.02361 kept its text
///   only through an Error's recovery, with a stray "=").
/// - :1189-1218, :1240-1241 the contents-line code, `\@tocwrite`/`\@tocwriteb` (2004.14791's own `\chapter`, 1805.00244)
///   and `\l@figure`/`\l@table` (magyar.ldf:1696-1697 patches them; 2503.14638).
/// - :1244 `\@defaultbiblabelstyle`, :1262 `\bibliofont` (2105.14892, 2312.03234).
///
/// Not ported: :320-322 the section names, empty until `\appendix` (1504.08082 `\markboth{\sectionname}…`, a running
/// head): the refnum composition reads a defined `\<counter>name` as the unit's name (base_utilities.rs
/// `\lx@refnum@compose`), so an empty one put a space before every section number.
///
/// Perl's binding defines none of them (ams_core.cls.ltxml, ams_support.sty.ltxml), KNOWN_PERL_ERRORS #721.
pub fn amsart_class_internals() -> Result<()> {
  RequirePackage!("amsgen");
  // Inside a derived class's title-page deposit (`\lx@deposit@maketitle`, sect05.rs) the frontmatter carries the
  // abstract and the class's abstract box reads given and empty (`\lx@dropped@env@stores`): its `\@setabstract`
  // (resphilosophica.cls:259) sets nothing there, where the empty box made an empty paragraph.
  DefConditional!("\\iflx@ams@depositing", {
    lookup_bool("lx_depositing_frontmatter_fields")
  });
  // A raw class's own `\keywords` store is the K11 reroute's (frontmatter_stores.rs `reroute_raw_class_stores`, which
  // records its store name), handed on as the class sets it: not handed over again at the `\maketitle`.
  DefConditional!("\\iflx@ams@keywords@rerouted", {
    lookup_value("lx_store_cs_keywords").is_some_and(|v| !matches!(v, Stored::None))
  });
  // A stored value is a parameterless macro (amsart.cls:553-564 `\def\@subjclass{#2}`); a class's placeholder that takes
  // an argument is not one (edpsmath.cls:326 `\def\@subjclass#1{\@MSSG@SBJCTCLSS}`, which `{\@subjclass}` handed over
  // read `}` as: 2004.12879, 1110.0287, 2603.24523, 1501.03645).
  DefConditional!("\\iflx@ams@stored@value NormalToken", sub[(t)] {
    match lookup_definition(&t) {
      Ok(Some(def)) => {
        def.get_conditional_type().is_none()
          && def.get_parameters().is_none_or(|p| p.get_parameters().is_empty())
          && matches!(def.get_expansion(), Some(ExpansionBody::Tokens(_)))
      },
      _ => false,
    }
  });
  RawTeX!(
    r"\newswitch{}
\DeclareRobustCommand{\except}[1]{%
  \if\csname ?@#1\endcsname \expandafter\@gobble
  \else \expandafter\@firstofone
  \fi
}
\DeclareRobustCommand{\for}[1]{%
  \if\csname ?@#1\endcsname \expandafter\@firstofone
  \else \expandafter\@gobble
  \fi
}
\DeclareRobustCommand{\forany}[1]{%
  \csname for@any@01\endcsname#1,?,\@nil
}
\@namedef{for@any@\@False}#1,{%
  \csname for@any@%
    \csname ?@\zap@space#1 \@empty\endcsname
  \endcsname
}
\@namedef{?@?}{x}
\@namedef{for@any@\@True}#1\@nil#2{#2}
\def\for@any@x{\@car\@gobble}
\newswitch{runhead}
\newswitch{toc}
\newswitch{lof}
\newswitch{lot}
\let\@keywords=\@empty
\let\@subjclass=\@empty
\def\@subjclassyear{2020}
\def\lx@ams@subjclass@edition{2020}
\def\lx@ams@subjclass@yearless{\lx@ams@subjclass@edition}
\def\lx@ams@subjclass@setname#1#2{\def\lx@ams@subjclass@year{#1}\@ifundefined{subjclassname@#1}{%
    \ClassWarning{\@classname}{Unknown edition (#1) of Mathematics
      Subject Classification; using '2020'.}%
    \edef\lx@ams@subjclass@infer{\noexpand\lx@msc@infer{\unexpanded\@xp{\subjclassname}}{#1}{}}%
  }{%
    \edef\lx@ams@subjclass@infer{\noexpand\lx@msc@infer{#1}%
      {\ifx\lx@ams@subjclass@year\lx@ams@subjclass@yearless\else#1\fi}%
      {\ifx\subjclassname\lx@ams@subjclass@let\else\unexpanded\@xp{\subjclassname}\fi}}%
    \@xp\let\@xp\subjclassname\csname subjclassname@#1\endcsname
    \let\lx@ams@subjclass@let\subjclassname
  }%
  \lx@ams@subjclass@infer{#2}%
  \ifx\lx@msc@edition\lx@msc@empty\else\ifx\subjclassname\lx@ams@subjclass@let
    \@xp\let\@xp\subjclassname\csname subjclassname@\lx@msc@edition\endcsname
    \let\lx@ams@subjclass@let\subjclassname
  \fi\fi}
\@xp\let\@xp\subjclassname\csname subjclassname@2020\endcsname
\let\lx@ams@subjclass@let\subjclassname
\let\lx@ams@keywords@given\relax
\let\lx@ams@subjclass@given\relax
\def\lx@ams@stored@topmatter{%
  \ifx\@subjclass\@empty\else\iflx@ams@stored@value\@subjclass\ifx\lx@ams@subjclass@given\@empty\else
    \expandafter\lx@ams@stored@subjclass\expandafter{\@subjclass}%
    \global\let\@subjclass\@empty\fi\fi\fi
  \ifx\@keywords\@empty\else\iflx@ams@stored@value\@keywords\ifx\lx@ams@keywords@given\@empty\else
    \iflx@ams@keywords@rerouted\else
    \expandafter\lx@ams@stored@keywords\expandafter{\@keywords}%
    \global\let\@keywords\@empty\fi\fi\fi\fi}
\def\lx@ams@stored@subjclass#1{\expandafter\lx@ams@stored@subjclass@\expandafter{\subjclassname}{#1}}
\def\lx@ams@stored@subjclass@#1#2{\lx@add@classification[scheme={#1},name={#1:~}]{#2}}
\def\lx@ams@stored@keywords#1{\lx@add@keywords[name={\keywordsname:~}]{#1}}
\let\@dateposted\@empty
\let\@PII\@empty
\def\copyrightyear{0000}\def\copyrightholder{(copyright holder)}
\newbox\abstractbox
\def\@setabstract{\iflx@ams@depositing\else\ifvoid\abstractbox\else
  \lx@add@frontmatter@now{ltx:abstract}{\box\abstractbox}\fi\fi
  \global\let\@setabstract\relax}
\def\@setabstracta{%
  \iflx@ams@depositing\else
  \ifvoid\abstractbox
  \else
    \skip@20\p@ \advance\skip@-\lastskip
    \advance\skip@-\baselineskip \vskip\skip@
    \box\abstractbox
    \prevdepth\z@ % because \abstractbox is a vtop
  \fi\fi
}
\def\@tochangmeasure#1{\sbox\z@{#1}%
  \ifdim\wd\z@>\csname r@tocindent\@toclevel\endcsname\relax
    \@xp\xdef\csname r@tocindent\@toclevel\endcsname{\the\wd\z@}%
  \fi
}
\def\@toclevel{0}
\def\@tocline#1#2#3#4#5#6#7{\relax
  \ifnum #1>\c@tocdepth % then omit
  \else
    \par \addpenalty\@secpenalty\addvspace{#2}%
    \begingroup \hyphenpenalty\@M
    \@ifempty{#4}{%
      \@tempdima\csname r@tocindent\number#1\endcsname\relax
    }{%
      \@tempdima#4\relax
    }%
    \parindent\z@ \leftskip#3\relax \advance\leftskip\@tempdima\relax
    \rightskip\@pnumwidth plus4em \parfillskip-\@pnumwidth
    #5\leavevmode\hskip-\@tempdima #6\nobreak\relax
    \hfil\hbox to\@pnumwidth{\@tocpagenum{#7}}\par
    \nobreak
    \endgroup
  \fi}
\def\@tocpagenum#1{\hss{\mdseries #1}}
\def\@tocwrite#1{\@xp\@tocwriteb\csname toc#1\endcsname{#1}}
\def\@tocwriteb#1#2#3{%
  \begingroup
    \def\@tocline##1##2##3##4##5##6{%
      \ifnum##1>\c@tocdepth
      \else \sbox\z@{##5\let\indentlabel\@tochangmeasure##6}\fi}%
    \csname l@#2\endcsname{#1{\csname#2name\endcsname}{\@secnumber}{}}%
  \endgroup
  \addcontentsline{toc}{#2}%
    {\protect#1{\csname#2name\endcsname}{\@secnumber}{#3}}}
\def\l@figure{\@tocline{0}{3pt plus2pt}{0pt}{1.5pc}{}}
\let\l@table=\l@figure
\def\@defaultbiblabelstyle#1{#1.}
\def\bibliofont{\footnotesize}"
  );
  // amsart.cls:1147-1162 (amsproc.cls:1083, amsbook.cls:1022) `\@starttoc{<ext>}{<title>}`: the list headed `<title>`,
  // the kernel's titled list (sect08.rs `\lx@starttoc@listof`) for the class's heading. The kernel's own lists discard
  // their `\@starttoc`; a class or document calling it (memo-l.cls's `\tableofcontents`: 2412.15928, 2511.16188,
  // 1512.07128) gave the list, then `<title>` as text. The title's `\addcontentsline{toc}` is left out (it would put the
  // enclosing unit in the contents), as amsart's `\let\tableofcontents\relax` (row STARTTOCTWICE).
  RawTeX!(
    r"\def\@starttoc#1#2{\begingroup\setTrue{#1}\makeatletter\lx@starttoc@listof{#1}{#2}\@input{\jobname.#1}%
  \if@filesw\@xp\newwrite\csname tf@#1\endcsname\immediate\@xp\openout\csname tf@#1\endcsname \jobname.#1\relax\fi
  \global\@nobreakfalse\endgroup}"
  );
  // :685-689: `\copyrightinfo` sets the two as well as the copyright.
  DefMacro!(
    "\\copyrightinfo{}{}",
    "\\def\\copyrightyear{#1}\\@ifnotempty{#2}{\\def\\copyrightholder{#2}}\\lx@ams@add@copyright{#1}{#2}"
  );
  // amsart.cls:657-658: `\maketitle` prints the subject classification and keywords the document stored itself.
  AddToMacro!("\\lx@maketitle@begin", "\\lx@ams@stored@topmatter");
  // amsart.cls:645: `\@maketitle` runs `\@setabstract` after the title (here `\lx@maketitle@body`, sect05.rs).
  AddToMacro!("\\lx@maketitle@body", "\\@setabstract");
  Ok(())
}

/// amsart.cls:620-629 `\@cleartopmattertags`: once its `\maketitle` has run, amsart lets `\keywords`, `\subjclass`,
/// `\dedicatory` (and the other topmatter commands) be `\relax`, so pdflatex typesets a later `\keywords{…}` as the
/// text it is and never reads it as an argument. The binding goes on reading it, for its frontmatter markup (ruling
/// 2026-10-25), except where that short argument would run away — a `\par` (tex.web §392 `par_token`) or the end of the
/// look-ahead's input before its closing brace, which pdflatex never meets: there the call is pdflatex's `\relax`, and the
/// group is read as text (2204.07665: `\keywords{\small{ … }` a brace short after a first `\maketitle`; "Paragraph
/// ended before `\keywords` was complete", the two labels inside it lost). After the title our cleanup has let
/// `\maketitle` be `\relax` too, as amsart's does. Guard `perfect_kernel_batch80a::amsart_post_title_keywords_one_brace_short`.
fn post_title_topmatter(setter: &str) -> Result<Tokens> {
  let title_done = x_equals(&T_CS!("\\maketitle"), &T_CS!("\\relax"));
  if title_done && short_argument_runs_away() {
    return Ok(Tokens!());
  }
  Ok(Tokens!(T_CS!(setter)))
}

/// Whether the argument ahead — an optional `[…]`, then a braced group — meets a `\par` before its group closes, or
/// is still open where the look-ahead ends (a bounded peek: nothing is read).
fn short_argument_runs_away() -> bool {
  let mut tokens = peek_upcoming_tokens(120, 48_000, 12_000)
    .filter(|t| t.get_catcode() != Catcode::SPACE)
    .peekable();
  let par = T_CS!("\\par");
  if tokens.peek() == Some(&T_OTHER!("[")) {
    // the optional argument, to its `]` outside braces
    let mut depth = 0usize;
    loop {
      match tokens.next() {
        None => return false,
        Some(t) if t == par => return false,
        Some(t) if t.get_catcode() == Catcode::BEGIN => depth += 1,
        Some(t) if t.get_catcode() == Catcode::END => depth = depth.saturating_sub(1),
        Some(t) if depth == 0 && t == T_OTHER!("]") => break,
        Some(_) => {},
      }
    }
  }
  if !tokens
    .next()
    .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
  {
    return false;
  }
  let mut depth = 1usize;
  for t in tokens {
    if t == par {
      return true;
    }
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => {
        depth -= 1;
        if depth == 0 {
          return false;
        }
      },
      _ => {},
    }
  }
  true
}
