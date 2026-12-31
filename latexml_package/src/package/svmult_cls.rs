//! svmult.cls, Springer's multi-author book class; also svmono.cls.
//!
//! svmono uses this binding: svmono.cls and svmult.cls are one Springer family (they share their sectioning,
//! `\frontmatter`, `\preface`, `{svgraybox}`, `\svhline`), so svmono documents convert as books here; Perl has no
//! svmono binding and raw-loads the class. Witnesses from the K22 census `\frontmatter` cluster (94 papers: 94 → 26
//! with errors; svmult/svmono family 167 → 14). (OD #512)
use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};

use crate::prelude::*;

pub mod theorems;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: svmult.cls.ltxml
  // svmono, svmult's monograph twin (lib.rs), from the name the binding serves (read before the classes it loads).
  let served = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
  let svmono = served == "svmono";
  // The class this load serves, whose copy the binding reads where versions differ (`\vec`, the running heads): svmono
  // and SNmult papers ship `svmono.cls`/`SNmult.cls`, not `svmult.cls` (review rev79b finding 8).
  let served_class =
    if svmono || served.eq_ignore_ascii_case("SNmult") { served.clone() } else { String::from("svmult") };

  RawTeX!(r"\newif\if@numart\@numarttrue");
  // Generally ignorable options
  for option in [
    "nospthms", "norunningheads", "referee", "oribibl",
    "chaprefs", "footinfo", "openany", "sechang", "deutsch", "francais",
    "natbib",
  ].iter() {
    DeclareOption!(*option, None);
  }
  // svmult.cls:43-63 (v3 to v5.12, svmultln, svmono): how the theorem set is numbered (below). v1.0 (:27-35) has the one
  // reset option `envcountreset`, by section; without it only its `{theorem}` restarts with the chapter (:1239, :1256).
  theorems::declare_theorem_switches()?;
  let v1 = crate::shipped_class::shipped_class_text(&served_class)?
    .is_some_and(|text| crate::shipped_class::class_code_contains(&text, "\\DeclareOption{envcountreset}"));
  if v1 {
    DeclareOption!("envcountreset", "\\lx@svmult@bysection");
    DeclareOption!("envcountresetchap", None);
    DeclareOption!("envcountresetsect", None);
  } else {
    DeclareOption!("envcountresetchap", "\\let\\if@envcntreset\\iftrue");
    DeclareOption!("envcountresetsect", "\\lx@svmult@bysection");
  }
  DeclareOption!("envcountsame", "\\let\\if@envcntsame\\iftrue");
  DeclareOption!("envcountchap", "\\def\\envankh{chapter}\\let\\if@envcntshowhiercnt\\iftrue");
  DeclareOption!("envcountsect", "\\def\\envankh{section}\\let\\if@envcntshowhiercnt\\iftrue\\lx@svmult@bysection");
  // (:63 `\ExecuteOptions{envcountresetchap}`, which svmono.cls:58-90 does not have)
  if !svmono && !v1 {
    RawTeX!(r"\let\if@envcntreset\iftrue");
  }
  // svmult.cls:182-208 (svmono.cls:183-210): `graybox` loads color and framed and sets `{svgraybox}` and
  // `{svtintedbox}` shaded; without it they are a quotation-like list (svmult.cls:822-850).
  DeclareOption!("graybox", { AssignValue!("svmult_graybox" => true); });
  // svmult.cls:112-113 the `\vec` options (below)
  DeclareOption!("vecphys", "\\def\\vec@style{phys}");
  DeclareOption!("vecarrow", "\\def\\vec@style{arrow}");
  // :1034, :1044 the numbering options, which an unstarred or starred `\title` sets again
  DeclareOption!("numart", "\\@numarttrue");
  DeclareOption!("book", "\\@numartfalse");

  // Any other option reads sv<option>.clo (svmultln.cls:157), else goes to the class loaded (here book). svlnbip.clo:222
  // and svifip.clo let every `\title` of the body be the starred one: sections, listings "1", no chapter (1007.0159,
  // 2405.13620, 2206.03237).
  DeclareOption!(None, {
    let option = Expand!(Tokens!(T_CS!("\\CurrentOption"))).to_string();
    if crate::shipped_class::shipped_file_has_code(&s!("sv{option}"), "clo", &[r"\def\title{\@ifstar\s@title\s@title}"]) {
      RawTeX!(r"\AtBeginDocument{\let\title\lx@svmult@numart@title\let\lx@svmult@later@title\lx@svmult@numart@later@title}");
    }
    Digest!("\\PassOptionsToClass{\\CurrentOption}{book}")?;
  });

  ProcessOptions!();
  // Perl svmult.cls.ltxml L34: LoadClass('book', withoptions => 1)
  LoadClass!("book", withoptions => true);
  AssignValue!("chapters_wait_for_main_matter" => false, Scope::Global);
  // svmult.cls:478-484 `\backmatter` keeps its `\@mainmatterfalse` commented out and its `\@chapter` (:592) steps the
  // counter whatever the matter: a back-matter chapter stays numbered ("Chapter 2 Afterword"; 1905.01770's copy), not
  // book's unnumbered one (book_cls.rs, KNOWN_PERL_ERRORS #1016) — Perl's book no-op, as before. svmono.cls:418 sets
  // `\@mainmatterfalse`, but numbers its chapters by `\if@chapnum` too (:478-513, 1704.03069), so only the flag
  // follows the matter. Guards `perfect_kernel_batch78a::{svmult_backmatter_chapters_stay_numbered,
  // svmono_backmatter_leaves_the_main_matter}`.
  //
  // The appendix: svmult.cls:713 (v5.4 2007; v5.5 2018 :720) `\renewcommand\appendix{\par}`, the article appendix of a
  // contributed chapter, resets nothing — the sections count on ("3 Proofs" after "2"; 1808.08417's sections 5, 6 and
  // "Theorem 6.1", 2108.07775's "8 Appendix", 2212.13109's "9 Appendix: Octonions"), so LaTeXML's appendix starts
  // without book's section reset (KNOWN_PERL_ERRORS #1016); its `\backmatter` (:482) `\let\appendix=\bppendix`, the
  // book appendix (:715-732), which resets the chapter and section counters as book's does. svmono.cls:598-608 resets
  // them in every `\appendix`: book's. Guard `perfect_kernel_batch78a::svmult_appendix_keeps_counting_sections`.
  //
  // So the main-matter `\appendix` is that `\par` and nothing else: its sections are the contribution's next ones
  // ("1.2 Proofs" under a `\title`, "2 Proofs" under a `\title*`), not an `ltx:appendix` of LaTeXML's appendix
  // numbering (".2", 1801.05601; KNOWN_PERL_ERRORS #1026). Guard
  // `perfect_kernel_batch78c::svmult_maketitle_numbers_the_contribution`.
  if svmono {
    DefMacro!("\\backmatter", "\\par\\lx@begin@backmatter\\@mainmatterfalse");
  } else {
    // (the book appendix numbers its sections, floats and equations in the appendix chapter, :728-732, whatever a
    // `\title*` said before)
    Let!("\\lx@svmult@book@appendix", "\\appendix");
    DefMacro!("\\lx@svmult@bppendix", "\\lx@svmult@book@appendix\\def\\thesection{\\thechapter.\\@arabic\\c@section}\\lx@svmult@floats{\\thechapter.}");
    DefMacro!("\\appendix", "\\par");
    DefMacro!("\\backmatter", "\\par\\lx@begin@backmatter\\let\\appendix\\lx@svmult@bppendix");
    // (svmultln.cls:542 and the older svmult.cls comment that `\par` out: article's `\appendix`, sections "A"; set at
    // the document, after the copy's `\LoadClass{article}`; 1007.0159)
    if crate::shipped_class::shipped_class_text(&served_class)?.is_some_and(|text| {
      let has = |code: &str| crate::shipped_class::class_code_contains(&text, code);
      has("\\newcommand\\bppendix") && !has("\\renewcommand\\appendix{\\par}")
    }) {
      Let!("\\lx@svmult@book@@appendix", "\\lx@begin@appendix");
      DefPrimitive!("\\lx@svmult@article@appendix", {
        engine::latex_constructs::begin_appendices_within("section", false);
      });
      DefMacro!("\\appendix", "\\par\\lx@begin@appendix\\setcounter{section}{0}\\setcounter{subsection}{0}");
      DefPrimitive!("\\lx@svmult@end@appendices", { end_appendices(); });
      RawTeX!(r"\AtBeginDocument{\let\lx@begin@appendix\lx@svmult@article@appendix}
\let\lx@svmult@chapter@appendix\lx@svmult@bppendix
\def\lx@svmult@bppendix{\lx@svmult@end@appendices\let\lx@begin@appendix\lx@svmult@book@@appendix\lx@svmult@chapter@appendix}");
    }
  }
  // (v5.12, 2024: "As per request email dated 27 Feb 2018", no full stop ends a head; 2509.11693)
  let stop = crate::shipped_class::shipped_class_text(&served_class)?
    .and_then(|text| crate::shipped_class::class_code_argument(&text, "\\def\\@thmcounterend"));
  raw_tex(&s!(r"\def\@thmcounterend{{{}}}", stop.as_deref().unwrap_or(".")))?;
  // `{prob}`, a problem numbered without a caption (svmult.cls:1731, svmono.cls:1521), whose solution is `{sol}` below
  let set = sv_support_sty::theorems::shared_theorem_set("\\rmfamily", "\\bfseries")
    + r"\spn@wtheorem{prob}{\nocaption}{\bfseries}{\rmfamily}";
  theorems::define_theorem_set(&served_class, &set)?;
  if v1 {
    RawTeX!(r"\@addtoreset{theorem}{chapter}");
  }
  RequirePackage!("sv_support");
  // `\vec` (KNOWN_PERL_ERRORS #1143: Perl's binding ignores the options and keeps the kernel's arrow accent): svmult.cls
  // :1015-1030 of 2605.10553's copy (and 8 of the census's 65 copies) redefines it in its begin-document code to the
  // upright bold `\mbox{\boldmath$\mathbf{#1}$}` — "v + ω" in CMBX10 and CMMIB10 — or, with `vecphys`, the bold italic
  // `\mbox{\boldmath$#1$}`; `vecarrow` keeps the accent where its test (`\ifx\vec@style\fig@type`) compares `arrow`
  // with `arrow`, but by `\begin{document}` the class has made `\fig@type` `figure` (:1890), so pdflatex prints the bold
  // italic there too. 37 copies run the same test in the class body, where `\fig@type` is still `arrow` (0812.2480's),
  // and 10 in the hook against a `\vec@type` of their own (2401.17237's): there `vecarrow` is the arrow. 10 older
  // copies define the bold italic alone, no options (1405.1421's). A copy without its own picks the first. Witnesses
  // 2512.18788, hep-ex0701025 (16 of 76 census papers use `\vec`; audit #363).
  {
    let copy = crate::shipped_class::shipped_class_text(&served_class)?;
    let has = |code: &str| {
      copy
        .as_deref()
        .is_some_and(|text| crate::shipped_class::class_code_contains(text, code))
    };
    if has("\\def\\vec#1{\\mathchoice") {
      RawTeX!(r"\def\vec#1{\lx@sv@vec@boldmath{#1}}");
    } else if copy.is_none() || has("\\ifx\\vec@style\\fig@type") || has("\\ifx\\vec@style\\vec@type") {
      let arrow_compares =
        has("\\vec@type") || (copy.is_some() && !has("\\AtBeginDocument{\\ifx\\vec@style\\fig@type"));
      let in_hook = copy.is_none() || has("\\AtBeginDocument{\\ifx\\vec@style");
      let choice = [
        r"\def\lx@sv@vec@type{",
        if arrow_compares { "arrow" } else { "figure" },
        r"}\ifx\vec@style\lx@sv@vec@type\else\@ifundefined{vec@style}",
        r"{\def\vec#1{\ensuremath{\lx@sv@vec@mathbf{#1}}}}{\def\vec#1{\ensuremath{\lx@sv@vec@boldmath{#1}}}}\fi",
      ]
      .concat();
      raw_tex(&if in_hook { s!("\\AtBeginDocument{{{choice}}}") } else { choice })?;
    }
  }
  // svmult.cls:73 `\AtBeginDocument{\@ifundefined{url}{\def\url#1{#1}}{}…`: the class loads no url.sty (Perl's binding
  // does, KNOWN_PERL_ERRORS 1744). One unbraced token is its own text (`{\url https://…}`, 2601.05400; the template's
  // `\url{…/title of subordinate document}` keeps its spaces; `\_` is an underscore, 0812.2829).
  llncs_cls::define_text_url("\\lx@svmult@url@link UnexpandedSemiverbatim")?;
  DefMacro!("\\lx@svmult@url@text{}", "#1");
  DefMacro!("\\lx@svmult@url", sub[_args] {
    let next = read_non_space()?;
    if let Some(next) = next {
      unread_one(next);
    }
    let braced = next.is_some_and(|next| next.get_catcode() == Catcode::BEGIN);
    Ok(Tokens!(T_CS!(if braced { "\\lx@svmult@url@link" } else { "\\lx@svmult@url@text" })))
  });
  RawTeX!(r"\AtBeginDocument{\@ifundefined{url}{\let\url\lx@svmult@url}{}}");
  // svmult.cls v1.0:939/942 (CR line ends), svmultln.cls:1810/1813: `\newtoks\tocauthor`, `\newtoks\toctitle`, the
  // table-of-contents forms of the author and title — token registers, as in llncs (llncs_cls.rs), so
  // `\toctitle{…}` assigns and a bare `\tocauthor\toctitle\maketitle` never eats what follows. Witnesses 0704.1469,
  // astro-ph0103277, astro-ph9905256, gr-qc0307119, 1504.06158 (svmultln).
  DefRegister!("\\tocauthor" => Tokens!());
  DefRegister!("\\toctitle" => Tokens!());

  // \title with optional * to affect numbering (* => numart, none => book): svmult.cls v5.x :2068-2070 `\title*`
  // `\ds@numart`, `\title` `\ds@book`, which set `\if@numart` (:1033-1044, true by default and by the `numart`
  // option), read by `\subfigures` (below).
  // They number the figures, tables and equations too (:1042-1060, svmultln.cls:794-811), under the class's names, which
  // a paper edits (1405.3821's `\ds@numart` numbers the equations by section).
  Let!("\\@takefromreset", "\\@removefromreset");
  RawTeX!(r"\def\ds@numart{\@numarttrue\def\thesection{\arabic{section}}\lx@svmult@floats{}}
\def\ds@book{\@numartfalse\def\thesection{\thechapter.\@arabic\c@section}\@addtoreset{section}{chapter}%
\lx@svmult@floats{\thechapter.}}
\def\lx@svmult@floats#1{\def\thefigure{#1\@arabic\c@figure}\def\thetable{#1\@arabic\c@table}%
\def\theequation{#1\@arabic\c@equation}}");
  if svmono {
    RawTeX!(r"\def\lx@svmult@floats#1{}");
  }
  DefMacro!("\\title OptionalMatch:* {}", "\\if.#1.\\ds@book\\else\\ds@numart\\fi\\lx@add@title{#2}");
  DefMacro!("\\lx@svmult@numart@title OptionalMatch:* {}", "\\ds@numart\\lx@add@title{#2}");
  // svmult.cls:2141-2152: `\maketitle` starts a contribution — the section, figure, table, equation and footnote
  // counters from 0 — and numbers it a chapter under a `\title` (`\refstepcounter{chapter}`, "Chapter 1" and its
  // sections "1.1"), not under a `\title*` (the chapter stepped and stepped back, resetting what it numbers). Its
  // `\thesection` is `\newcounter`'s `\@arabic\c@section` ("1"), which a chapter does not reset ("Chapter 2", "2
  // Notes"), until a `\title` (`\ds@book`, :1044-1053) numbers the sections in the chapter and resets them with it.
  // Perl's binding (svmult.cls.ltxml:40-42) numbers no chapter: "0.1" (1801.05601; KNOWN_PERL_ERRORS #1026).
  if !svmono {
    DefMacro!("\\thesection", "\\@arabic\\c@section");
    RawTeX!(r"\@removefromreset{section}{chapter}");
    RawTeX!(r"\def\lx@svmult@maketitle{\stepcounter{section}\setcounter{section}{0}\setcounter{subsection}{0}%
\setcounter{figure}{0}\setcounter{table}{0}\setcounter{equation}{0}\setcounter{footnote}{0}%
\if@numart\stepcounter{chapter}\addtocounter{chapter}{-1}\else\refstepcounter{chapter}\fi}");
    // (a later contribution's `\title` numbers it too, and prints where it stands, as the kernel's disabled one does)
    DefMacro!("\\lx@svmult@later@title OptionalMatch:* {}", "\\if.#1.\\ds@book\\else\\ds@numart\\fi{#2}");
    DefMacro!("\\lx@svmult@numart@later@title OptionalMatch:* {}", "\\ds@numart{#2}");
    DefPrimitive!("\\lx@svmult@next@maketitle", {
      sv_support_sty::numbering::stays_live("\\maketitle", "\\lx@svmult@maketitle");
      sv_support_sty::numbering::stays_live("\\title", "\\lx@svmult@later@title");
    });
    AddToMacro!("\\lx@maketitle@body", "\\lx@svmult@maketitle\\lx@svmult@next@maketitle");
  }

  //======================================================================
  // Upright greek letters
  DefMath!("\\ualpha", "\u{03B1}", font => { shape => "upright", forceshape => true });
  DefMath!("\\ubeta",  "\u{03B2}", font => { shape => "upright", forceshape => true });
  DefMath!("\\uchi",   "\u{03C7}", font => { shape => "upright", forceshape => true });
  DefMath!("\\udelta", "\u{03B4}", font => { shape => "upright", forceshape => true });
  DefMath!("\\ugamma", "\u{03B3}", font => { shape => "upright", forceshape => true });
  DefMath!("\\umu",    "\u{03BC}", font => { shape => "upright", forceshape => true });
  DefMath!("\\unu",    "\u{03BD}", font => { shape => "upright", forceshape => true });
  DefMath!("\\upi",    "\u{03C0}", font => { shape => "upright", forceshape => true });
  DefMath!("\\utau",   "\u{03C4}", font => { shape => "upright", forceshape => true });

  // svmult.cls:971-981 (svmono.cls and SNmult.cls the same; every census copy) "Springer likes them as italics to depict
  // variables": the capital Greek letters are the math italic's, italic as a Latin letter unless a math alphabet is in
  // force (Perl's binding leaves them upright, KNOWN_PERL_ERRORS #1147). Witnesses 0812.2480, 2401.17237, 2605.10553.
  declare_capital_greek("", Some(LettersClass::Variable))?;
  // The var-Greek letters: svmult.cls:982-993 (v5.x; 0812.2480's, 2401.17237's, 2605.10553's copies) declares them from
  // `operators`, "the upright forms are defined here as \var<Character>", where its capital Greek are `letters`'
  // italics (:971-981; the reverse of amsmath's `\varGamma`). Perl's binding (svmult.cls.ltxml:56-66) makes them
  // italic, which a capital Greek letter's default shape overrode anyway (`Font::specialize`); review rev79b finding 4.
  DefMath!("\\varDelta",   "\u{0394}");
  DefMath!("\\varGamma",   "\u{0393}");
  DefMath!("\\varLambda",  "\u{039B}");
  DefMath!("\\varOmega",   "\u{03A9}");
  DefMath!("\\varPhi",     "\u{03A6}");
  DefMath!("\\varPi",      "\u{03A0}");
  DefMath!("\\varPsi",     "\u{03A8}");
  DefMath!("\\varSigma",   "\u{03A3}");
  DefMath!("\\varTheta",   "\u{0398}");
  DefMath!("\\varUpsilon", "\u{03A5}");
  DefMath!("\\varXi",      "\u{039E}");

  // Blackboard bold letters (identical \bbbX cluster to llncs_cls.rs).
  // Perl: DefPrimitiveI('\bbbc', undef, "\x{2102}");
  // DP audit flags 13 DefPrimitiveI↔DefConstructor mismatches here as
  // structural pattern — see llncs_cls.rs for the shared rationale
  // (Rust's DefConstructor is the idiomatic shape for literal-glyph
  // output with explicit horizontal-mode entry).
  DefConstructor!("\\bbbc",   "\u{2102}",   enter_horizontal => true);
  DefConstructor!("\\bbbf",   "\u{1D53D}",  enter_horizontal => true);
  DefConstructor!("\\bbbh",   "\u{210D}",   enter_horizontal => true);
  DefConstructor!("\\bbbk",   "\u{1D542}",  enter_horizontal => true);
  DefConstructor!("\\bbbm",   "\u{1D544}",  enter_horizontal => true);
  DefConstructor!("\\bbbn",   "\u{2115}",   enter_horizontal => true);
  DefConstructor!("\\bbbone", "\u{1D7D9}",  enter_horizontal => true);
  DefConstructor!("\\bbbp",   "\u{2119}",   enter_horizontal => true);
  DefConstructor!("\\bbbq",   "\u{211A}",   enter_horizontal => true);
  DefConstructor!("\\bbbr",   "\u{211D}",   enter_horizontal => true);
  DefConstructor!("\\bbbs",   "\u{1D54A}",  enter_horizontal => true);
  DefConstructor!("\\bbbt",   "\u{1D54B}",  enter_horizontal => true);
  DefConstructor!("\\bbbz",   "\u{2124}",   enter_horizontal => true);

  // Math operators
  DefMath!("\\getsto", "\u{21C6}", role => "ARROW");
  DefMath!("\\lid",    "\u{2266}", role => "RELOP", meaning => "less-than-or-equals");
  DefMath!("\\gid",    "\u{2267}", role => "RELOP", meaning => "greater-than-or-equals");
  DefMath!("\\grole",  "\u{2277}", role => "RELOP", meaning => "greater-than-or-less-than");
  Let!("\\qedsymbol", "\\qed");

  // Special signs and characters
  DefMacro!("\\D", "\\mathrm{d}");
  DefMacro!("\\E", "\\mathrm{e}");
  Let!("\\eul", "\\E");
  DefMacro!("\\I", "{\\rm i}");
  Let!("\\imag", "\\I");

  // Size and style macros
  DefMacro!("\\partsize",    "\\Large");
  DefMacro!("\\partstyle",   "\\bfseries\\boldmath");
  DefMacro!("\\chapsize",    "\\Large");
  DefMacro!("\\chapstyle",   "\\bfseries\\boldmath");
  DefMacro!("\\secsize",     "\\large");
  DefMacro!("\\secstyle",    "\\bfseries\\boldmath");
  DefMacro!("\\subsecsize",  "\\normalsize");
  DefMacro!("\\subsecstyle", "\\bfseries\\boldmath");
  // svmult.cls:701-710: run-in headings, level-4 `\@startsection`s set bold (italic for the sub form); 1805.00023.
  RawTeX!(r"\newcommand\runinhead{\@startsection{paragraph}{4}{\z@}{-6\p@}{-6\p@}{\normalfont\normalsize\bfseries\boldmath\rightskip=\z@ \@plus 8em\pretolerance=10000 }}
\newcommand\subruninhead{\@startsection{paragraph}{4}{\z@}{-6\p@}{-6\p@}{\normalfont\normalsize\itshape\rightskip=\z@ \@plus 8em\pretolerance=10000 }}");

  def_macro_noop("\\chaptermark{}")?;
  def_macro_noop("\\sectionmark{}")?;
  def_macro_noop("\\subsectionmark{}")?;
  DefMacro!("\\tocauthorstyle",   "\\itshape");
  DefMacro!("\\toctitlestyle",    "\\bfseries");
  DefMacro!("\\tocaftauthskip",   "\\z@");

  // svmult.cls:668 (v5.4 2007 to v5.6 2018; svmono.cls:554 the same): the title is optional, `\prefacename` by
  // default. Perl's `\preface{}` (svmult.cls.ltxml:111) took the next token for it: the bare `\preface` of a blank
  // line titled the chapter `\par` (1001.3294, 1508.02595, svmono).
  DefMacro!("\\prefacename", "Preface");
  RawTeX!(r"\newcommand{\preface}[1][\prefacename]{\chapter*{#1}}");
  // svmult.cls:669-674 (svmono.cls:555-559): the other unnumbered chapters of the front and back matter (1003.4850,
  // 0912.2110).
  DefMacro!("\\forewordname", "Foreword");
  RawTeX!(r"\newcommand{\foreword}[1][\forewordname]{\chapter*{#1}}
\newcommand{\contributors}[1][\contriblistname]{\chapter*{#1}}");
  DefMacro!("\\extrachap{}", "\\chapter*{#1}");
  DefMacro!("\\Extrachap{}", "\\chapter*{#1}");
  // svmult.cls:441-442: the text on the back of a part's title page, plain text here.
  RawTeX!(r"\newenvironment{partbacktext}{}{}");
  // svmult.cls:1296-1298: a rule twice `\arrayrulewidth` thick, the tables' top and bottom rule — a `\hline`.
  // 1511.08212, 1607.05986.
  Let!("\\svhline", "\\hline");
  // svmult.cls:1732-1733 (svmono.cls:1522-1523): `{sol}{<label>}`, the solution of a `{prob}`, headed by the problem's
  // number in bold (1509.02295, 1001.3294).
  // With no caption a reference to a problem is its number alone, not the theorem's "<name> <number>".
  RawTeX!(r"\def\typerefnum@prob{\theprob}
\newcommand{\probref}[1]{\textbf{\ref{#1}} }
\newenvironment{sol}{\par\noindent\probref}{\par}");
  // svmult.cls:182-208, 822-850 (svmono.cls:183-210, 690-719): the gray and tinted boxes — shaded (framed.sty) under
  // `graybox`; otherwise the class warns and sets a quotation-like list. v5.5/v5.6 (2018, svmult.cls:2430-2441)
  // redefine `{svgraybox}` `\AtBeginDocument` on a `\MakeFramed` `{newshaded}` box whatever the options, which
  // needs framed.sty — loaded only under `graybox` — so there a document without it errors in pdflatex (an undefined
  // `\MakeFramed`); the binding keeps the per-option definitions. 0801.0527, 0805.1759, 0808.3224.
  if lookup_bool("svmult_graybox") {
    RequirePackage!("color");
    RequirePackage!("framed");
    RawTeX!(r"\definecolor{shadecolor}{gray}{.85}\definecolor{tintedcolor}{gray}{.80}
\newenvironment{svgraybox}{\begin{shaded}}{\end{shaded}}
\newenvironment{svtintedbox}{\definecolor{shadecolor}{gray}{.80}\begin{shaded}}{\end{shaded}}");
  } else {
    RawTeX!(r#"\newenvironment{svgraybox}{\ClassWarning{Springer-SVMono}{Environment "svgraybox" not available,\MessageBreak
switching over to "quotation" environment;\MessageBreak specify documentclass option "graybox",\MessageBreak
see SVMono documentation -}\begin{quotation}}{\end{quotation}}
\newenvironment{svtintedbox}{\ClassWarning{Springer-SVMono}{Environment "svtintedbox" not available,\MessageBreak
switching over to "quotation" environment;\MessageBreak specify documentclass option "graybox",\MessageBreak
see SVMono documentation -}\begin{quotation}}{\end{quotation}}"#);
  }

  // svmult.cls:321-322, 538-541, 570-571 (svmono.cls:318-319, 424-427): `\motto[<width>]{<text>}` and `\chapauthor
  // {<names>}` store what the next chapter head sets under its title (`\processchapauthor`, `\processmotto` in
  // `\@makechapterhead`, :634-635; a starred head only the motto, `\@makeschapterhead` :649): the
  // chapter's author a creator of that chapter, the motto a quotation in the class's motto font, read through the
  // kernel's `\lx@startsection@afterhook` inside the new chapter (0911.4644, 1112.2297 `\motto`; 1010.1304, 1009.1542
  // `\chapauthor`).
  RawTeX!(r"\newcommand{\mottosize}{\small}\newcommand{\mottostyle}{\itshape\unboldmath\raggedright}
\newdimen\mottowidth
\newcommand\motto[2][77mm]{\setlength{\mottowidth}{#1}\gdef\m@ttotext{#2}}
\newcommand{\chapauthor}[1]{\gdef\ch@pauthor{#1}}
\def\lx@sv@chapterhead{\@ifundefined{ch@pauthor}{}{\lx@sv@chapauthor{\ch@pauthor}\global\let\ch@pauthor\undefined}%
\lx@sv@schapterhead}
\def\lx@sv@schapterhead{\@ifundefined{m@ttotext}{}{\begin{quote}\mottosize\mottostyle\m@ttotext\end{quote}%
\global\let\m@ttotext\undefined}}");
  DefConstructor!("\\lx@sv@chapauthor{}",
    "<ltx:creator role='author'><ltx:personname>#1</ltx:personname></ltx:creator>");
  DefMacro!("\\lx@startsection@afterhook{}{}", sub[(stype, inlist)] {
    Ok(match (stype.to_string().as_str(), inlist.to_string().is_empty()) {
      ("chapter", false) => Tokens!(T_CS!("\\lx@sv@chapterhead")),
      ("chapter", true) => Tokens!(T_CS!("\\lx@sv@schapterhead")),
      _ => Tokens!(),
    })
  });

  DefMacro!("\\propositionname", "Proposition");

  // TOC registers
  DefRegister!("\\tocchpnum"         => Dimension::new(0));
  DefRegister!("\\tocsecnum"         => Dimension!("18pt"));
  DefRegister!("\\tocsectotal"       => Dimension::new(0));
  DefRegister!("\\tocsubsecnum"      => Dimension::new(0));
  DefRegister!("\\tocsubsectotal"    => Dimension::new(0));
  DefRegister!("\\tocsubsubsecnum"   => Dimension::new(0));
  DefRegister!("\\tocsubsubsectotal" => Dimension::new(0));
  DefRegister!("\\tocparanum"        => Dimension::new(0));
  DefRegister!("\\tocparatotal"      => Dimension::new(0));
  DefRegister!("\\tocsubparanum"     => Dimension::new(0));

  def_macro_noop("\\dominitoc")?;
  def_macro_noop("\\calctocindent")?;

  def_macro_noop("\\clearheadinfo")?;
  def_macro_noop("\\clearemptydoublepage")?;
  // Springer Multi-author authors use \orcid for the ORCID identifier. Route
  // through the kernel `\lx@add@orcid` → `ltx:contact[role=orcid]` → clickable
  // orcid.org link + logo icon (vs a bare dagger note). html_feedback#6571.
  // Witness 2408.17087, 2411.17645 (2 svmult papers).
  DefMacro!("\\orcid{}", "\\lx@add@orcid{#1}");

  // What the 2018+ svmult.cls versions add (2605.18420's copy; 82-117 of 120 sampled copies, so a paper whose copy
  // lacks one keeps its own definition: `DefinitionOrigin::Fallback`). Run 340 first errors: `\orcidID` 80 of 120
  // sampled svmult papers, `\ethics` 25, the boxes 5-9 each, `\biblstarthook` 10 (~350 papers; 2605.18420):
  // - `\orcidID{<id>}` (:2192), an author's ORCID (the class prints it as a superscript), as llncs's;
  // - `\ethics{<title>}{<text>}` and `\ethicssubhead` (:2575-2577), the declarations block, small, its title bold;
  // - the titled boxes `{trailer}`, `{questype}`, `{important}`, `{warning}`, `{programcode}`, `{tips}`, `{overview}`,
  //   `{backgroundinformation}`, `{legaltext}` (:2497-2525, `\formtmp`): a shaded title bar, bold, over the text and a
  //   closing rule; the title bold, the text below (the circled marks of three of them, and the colours, dropped);
  // - `\biblstarthook{<text>}` (:2029), typeset under the bibliography's heading, once: through the kernel's
  //   `\lx@bibliography@preamble`, before what natbib's `\bibpreamble` adds there;
  // - `\subsubruninhead` (:754-758), a bold heading (its positive after-skip sets it on a line of its own); `{petit}` (:334), small text; `{refguide}` (:2555), the
  //   guide's sectioning; `\leftcaption`/`\rightcaption` (:1864-1881), captions of figures set side by side, and
  //   `\leftfigure`/`\rightfigure` (:1888-1889) their contents; `\samenumber` (:2024), the next caption keeps the
  //   number.
  {
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    DefMacro!("\\orcidID{}", "\\lx@add@orcid{#1}");
    RawTeX!(
      r"\def\ethicssubhead#1#2{\par\noindent{\bfseries #1}\enspace#2}
\def\ethics#1#2{\bgroup\small\if!#1!\else\par\noindent{\bfseries#1}\enspace\nobreak\fi{\noindent #2\endgraf}\egroup}
\def\lx@sv@box#1{\par\noindent{\bfseries #1}\par}
\newenvironment{trailer}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{questype}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{important}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{warning}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{programcode}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{tips}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{overview}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{backgroundinformation}[1]{\lx@sv@box{#1}}{\par}
\newenvironment{legaltext}[1]{\lx@sv@box{#1}}{\par}
\def\biblstarthook#1{\gdef\biblst@rthook{#1}}
\AtBeginDocument{\let\lx@sv@bibpreamble\lx@bibliography@preamble
  \def\lx@bibliography@preamble{\csname biblst@rthook\endcsname\global\let\biblst@rthook\undefined\lx@sv@bibpreamble}}
\newcommand\subsubruninhead{\@startsection{paragraph}{4}{\z@}{-6\p@}{0.1\p@}{\normalfont\normalsize\bfseries}}
\newenvironment{petit}{\par\small}{\par}
\newenvironment{refguide}{}{}
\def\leftcaption{\caption}\def\rightcaption{\caption}
\newcommand{\leftfigure}[2][l]{#2}\let\rightfigure\leftfigure
\def\samenumber{\addtocounter{\@captype}{-1}}"
    );
  }
  // What every release from v1.0 (1999) to v5.15 defines (0912.1479's v5.4 copy; 80-99 of the 102 copies papers ship;
  // run 347: 48 svmult papers call one), a copy without one leaving it to the paper (`DefinitionOrigin::Fallback`;
  // Perl's binding defines none of it, KNOWN_PERL_ERRORS #812):
  // - :1285 `\let\ts\,`, a thin space (17 papers: 1001.0767, 1405.1421, cond-mat0605750);
  // - :115-116 `\if@runhead`, true unless the `norunningheads` option (v1.x :37-38: false unless `runningheads`), which
  //   papers test (0803.2826, 0808.2157, 0810.2505);
  // - :240-242 `\svparindent` (12pt), :949 `\verbatimindent`, :1756-1758 `\twocaptionwidth{w1}{w2}` (1607.02736,
  //   1804.07860, 1605.01046): layout;
  // - :376 `\mtaddtocont{entry}` and :734 `\hyperhrefextend`, a mini table of contents' line, written to the aux file
  //   (1310.7882, 2311.01874);
  // - :1903-1923 `\subfigures`, after which the figure's captions are numbered as one figure lettered (3a, 3b; :1918-1920
  //   under the chapter's number only in a book-numbered contribution, `\if@numart\else\thechapter.\fi`: an unstarred
  //   `\title`'s, 1.3a — under a chapter numbered, as the book binding's `\thefigure` prefixes one), the counter
  //   restored at the figure's end (:1905 `\def\endfigure{\resetsubfig\end@float}`; 1310.5064, 1411.2805, 1710.10378;
  //   `{subfigures}` around several figures, 2008.12552);
  // - :2307-2310 `{abbrsymblist}[label width]`, the "List of Abbreviations and Symbols" section, a description list
  //   (0810.2505, cond-mat0501076);
  // - :987 `\greeksym{a}`, the letter set in the Symbol font: the Greek letter the font has there, upright (Adobe
  //   Symbol encoding, OXIDIZED_DESIGN #623; 0903.0562, 1111.1183's `\uDelta` `\mbox{\greeksym{D}}`), any other argument in that font;
  // - v1.1 :74 `\micro`, `\mbox{\usefont{U}{eur}{m}{n}\char22}`: Euler's upright Greek mu, U+03BC (astro-ph0108509,
  //   hep-ph0301145);
  // - v5.5 :2392-2402 `\circledmark[colour]{mark}` and `\formtmp{colour}{title}`, the titled boxes' mark and title bar
  //   (their colours dropped, as the boxes' above);
  // - v5.15 :2589-2591 `\Description{text}`, the description of a figure's image, written to a file of them: the
  //   float's description, as acmart's (2602.21993).
  {
    let _class = OriginGuard::new(DefinitionOrigin::Fallback);
    // (v1.x asks for running heads with its option, v5.x asks to drop them with its own)
    let asks_for_runheads = crate::shipped_class::shipped_class_text(&served_class)?
      .is_some_and(|text| crate::shipped_class::class_code_contains(&text, "\\DeclareOption{runningheads}"));
    let runhead = if asks_for_runheads {
      crate::shipped_class::class_option_given("runningheads")?
    } else {
      !crate::shipped_class::class_option_given("norunningheads")?
    };
    RawTeX!(if runhead { r"\let\if@runhead\iftrue" } else { r"\let\if@runhead\iffalse" });
    RawTeX!(
      r"\let\ts\,
\newdimen\svparindent
\setlength{\svparindent}{12\p@}
\newdimen\verbatimindent \verbatimindent\parindent
\def\twocaptionwidth#1#2{\def\first@capwidth{#1}\def\second@capwidth{#2}}
\twocaptionwidth{.46\textwidth}{.46\textwidth}
\newcommand{\mtaddtocont}[1]{\protected@write\@auxout{\let\label\@gobble\let\index\@gobble\let\glossary\@gobble}{\string\@mtwritefile{#1}}}
\def\hyperhrefextend{\ifx\hyper@anchor\@undefined\else{\@currentHref}\fi}
\newcounter{merk}
\def\resetsubfig{\global\let\last@subfig=\undefined}
\def\r@setsubfig{\xdef\last@subfig{\number\value{figure}}\setcounter{figure}{\value{merk}}\setcounter{merk}{0}}
\def\subfigures{\refstepcounter{figure}\@tempcnta=\value{merk}\setcounter{merk}{\value{figure}}\setcounter{figure}{\the\@tempcnta}\def\thefigure{\if@numart\else\ifnum\c@chapter>\z@\thechapter.\fi\fi\@arabic\c@merk\alph{figure}}\let\resetsubfig=\r@setsubfig}
\AddToHook{env/figure/end}{\resetsubfig}
\AddToHook{env/figure*/end}{\resetsubfig}
\def\abbrsymbname{List of Abbreviations and Symbols}
\newenvironment{abbrsymblist}[1][\qquad]{\section*{\abbrsymbname}\begin{description}}{\end{description}}
\newcommand{\micro}{\mbox{\upshape μ}}
\newcommand\circledmark[2][white]{#2}
\def\formtmp#1#2{\lx@sv@box{#2}}"
    );
    DefMacro!("\\greeksym{}", sub[(letter)] {
      let letter: Tokens = letter;
      let text = letter.to_string();
      Ok(match symbol_font_greek(text.trim()) {
        Some(greek) => mouth::tokenize_internal(TeXString::assembled(format!("\\mbox{{\\upshape {greek}}}"))),
        None => {
          let mut tokens = TokenizeInternal!(r"\usefont{U}{psy}{m}{n}").unlist();
          tokens.extend(letter.unlist());
          Tokens::new(tokens)
        },
      })
    });
    crate::float_description::define_float_description("\\Description")?;
    DefMacro!("\\Description{}", sub[(long)] {
      Ok(crate::float_description::float_description_tokens(None, &long))
    });
  }
  // The astronomical journal abbreviations 7 copies paste in (1711.01112, 2002.10370, 1801.09940's svmult_aa.cls).
  crate::shipped_class::provide_shipped_aas_macros("svmult")?;
});

/// The Greek letter the Symbol font (Adobe Symbol encoding, `\usefont{U}{psy}{m}{n}`) has at the ASCII letter
/// `letter`, if it is one.
fn symbol_font_greek(letter: &str) -> Option<char> {
  let mut chars = letter.chars();
  let (Some(c), None) = (chars.next(), chars.next()) else {
    return None;
  };
  const LOWER: &str = "αβχδεφγηιϕκλμνοπθρστυϖωξψζ";
  const UPPER: &str = "ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟΠΘΡΣΤΥςΩΞΨΖ";
  match c {
    'a'..='z' => LOWER.chars().nth(c as usize - 'a' as usize),
    'A'..='Z' => UPPER.chars().nth(c as usize - 'A' as usize),
    _ => None,
  }
}
