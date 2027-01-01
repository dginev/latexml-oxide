//! mn2e_support.sty — MNRAS (Monthly Notices of the Royal Astronomical Society) support
//! Perl: mn2e_support.sty.ltxml — 252 lines
use crate::prelude::*;

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own): the MNRAS family's
/// `\author` (mn2e.cls, mnras.cls, mn.cls: this file's, below) holds the names with their marks and, after `\\`, the
/// marked address lines (`$^{1}$Dept…`) — the kernel's reading. `written`: the observer's writer writes the family's
/// creators (brief 95b, OD #942: 0810.2791; a paper whose reading it cannot apply keeps today's output).
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "mn2e",
  binding: "mn2e_support.sty",
  // (mnras.cls's `\maketitle` runs `\@maketitle`: mnras.cls:1055-1062; a document's own is the page in force, TP1b)
  title_page: FmTitlePageDecl {
    maketitle_runs: &[("mnras.cls", FmMaketitleRuns::Always, "mnras.cls:1055-1062")],
    ..FM_KERNEL_CONVENTIONS.title_page
  },
  cite: "mnras.cls:1072-1079 (`\\newauthor`: the one author tabular); OD #942 (0810.2791)",
  ..FM_KERNEL_CONVENTIONS
};

#[rustfmt::skip]
LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  engine::latex_constructs::declare_double_floats_centred();
  // Dependencies — Perl mn2e_support.sty.ltxml L18-23 conditionally loads
  // only dcolumn/natbib/graphicx based on the matching option flags.
  // NOTE: Perl does NOT load amsmath even when @useAMS is set — the
  // raw-TeX `\if@useAMS\RequirePackage{amsmath,amssymb}\fi` from the .cls
  // is DELIBERATELY bypassed. Loading amsmath makes `\cases` route through
  // the amsmath `\lx@ams@cases@` constructor (DigestedBody — no explicit
  // `\lx@end@alignment` close), whereas the base `\cases` from
  // Base_XMath (`\lx@gen@plain@cases`) wraps the body with
  // `\lx@end@alignment` which provides the clean termination.
  // Regression path: paper 1112.6246 (`giersz_rv1.tex`, mn2e class)
  // cascades 10001 mode-leak errors if amsmath is loaded here.
  if lookup_int("@usedcolumn") != 0 {
    RequirePackage!("dcolumn");
  }
  if lookup_int("@usenatbib") != 0 {
    RequirePackage!("natbib");
  }
  if lookup_int("@usegraphicx") != 0 {
    RequirePackage!("graphicx");
  }

  // Frontmatter — Perl mn2e_support.sty.ltxml (PR #2767)
  // The class's refused `\title` runs first for its side effects, as under the kernel's (sect05.rs `\title`,
  // OXIDIZED_DESIGN #482: the cvpr template's `\thetitle`; no witness of this binding's own).
  DefMacro!("\\title[]{}",
    r"\lx@replay@class@setter{title}{#1}{#2}\gdef\@shorttitle{#1}\gdef\@title{#2}\if\relax\detokenize{#1}\relax\else\lx@add@toctitle{#1}\fi\lx@add@title{#2}");
  DefMacro!("\\author[]{}", "\\def\\@author{#2}\\lx@mn@authors{#2}", locked => true);
  // mnras.cls:1072-1079: `\newauthor` starts a new row of the one author tabular, the addresses printed after all the
  // rows: within `\author` it separates two names as a comma does, not two author groups (Perl's
  // mn2e_support.sty.ltxml:33 makes it empty, so the names around it were one author; 2401.11878, 2409.07518)
  DefMacro!("\\lx@mn@authors{}", sub[(names)] {
    let mut list: Vec<Token> = Vec::new();
    for t in names.unlist() {
      if t == T_CS!("\\newauthor") {
        list.extend([T_OTHER!(","), T_SPACE!()]);
      } else {
        list.push(t);
      }
    }
    Ok(Invocation!(T_CS!("\\lx@add@authors"), vec![Some(Tokens::new(list))]))
  });
  def_macro_noop("\\newauthor")?;
  // mn2e.cls:1072-1080 (astro-ph0702128's copy): `\journal` replaces the head line "Mon. Not. R. Astron. Soc.
  // {\bf V}, pages (year)", `\volume` its bold number — no label (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921).
  DefMacro!("\\journal{}", "\\lx@add@pubnote[role=journal,name={}]{#1}");
  DefMacro!("\\volume{}", "\\lx@add@pubnote[role=volume,name={}]{#1}");
  DefMacro!("\\pubyear{}", "\\lx@add@pubnote[role=pubyear]{#1}");
  DefMacro!("\\microfiche{}", "\\lx@add@pubnote[role=microfiche]{#1}");
  DefMacro!("\\pagerange{}", "\\lx@add@pubnote[role=pages]{#1}");

  // Editorial queries — Perl L42-46
  DefConstructor!("\\BSLquery{}", "<ltx:note role='query'>#1</ltx:note>", sizer => sub[_whatsit] { Ok(out_of_line_size()) });
  DefConstructor!("\\aquery{}", "<ltx:note role='query'>#1</ltx:note>", sizer => sub[_whatsit] { Ok(out_of_line_size()) });
  DefConstructor!("\\tquery{}", "<ltx:note role='query'>#1</ltx:note>", sizer => sub[_whatsit] { Ok(out_of_line_size()) });
  DefEnvironment!("{query}", "<ltx:note role='query'>#body</ltx:note>",
    mode => "internal_vertical");
  DefConstructor!("\\authorquery{}{}", "<ltx:note role='query'>#1: #2</ltx:note>", sizer => sub[_whatsit] { Ok(out_of_line_size()) });

  // Perl (PR #2767): Keywords is an environment!
  // (\nokeywords no-op is defined further below in this file.)
  DefMacro!("\\keywords", "\\lx@begin@keywords");
  DefMacro!("\\endkeywords", "\\lx@end@keywords");
  // The begin half reads the body up to its end (`\lx@begin@keywords`), so the pair is locked against the class and
  // package files (`:locked@files`, as the kernel minipage's, sect12.rs): mn2e-breakabs.sty:87-95 (shipped by MNRAS
  // papers) redefines `\endkeywords` alone as mn2e.cls:1004-1012's `\endlist`, which then met no list (1403.3615,
  // 1607.03149), and a file redefining both halves (`\renewenvironment{keywords}{\begin{list}…}{\end{list}}`) would
  // have its begin half taken and its end half refused. mn2e.cls:992 `\ifSFB@keywords`, which that package's end half
  // and `\nokeywords` set and read. Guards `perfect_kernel_batch66b::mn2e_*`.
  AssignValue!("\\keywords:locked@files" => true, Some(Scope::Global));
  AssignValue!("\\endkeywords:locked@files" => true, Some(Scope::Global));
  RawTeX!(r"\newif\ifSFB@keywords");

  // Perl L186: `\bsp` is a no-op DefMacro (not DefConstructor).
  def_macro_noop("\\bsp")?;

  // Math shortcuts — Perl mn2e_support.sty.ltxml L131-145.
  // Perl binds these directly via DefMath, NOT by aliasing to amssymb
  // CSes — mn2e_support is intentionally amssymb-free (see top-of-file
  // comment on the dropped amsmath/amssymb RequirePackage). Aliasing
  // \la → \lesssim leaves \la dangling whenever a paper doesn't load
  // amssymb separately (sandbox 0911.3798, ~21 papers).
  DefMath!("\\la", "\u{2272}", role => "RELOP",
    meaning => "less-than-or-similar-to");
  DefMath!("\\ga", "\u{2273}", role => "RELOP",
    meaning => "greater-than-or-similar-to");
  DefMath!("\\getsto", "\u{21C6}", role => "ARROW");
  DefMacro!("\\sun", "\u{2609}");
  DefMacro!("\\degr", "\u{00B0}");
  DefMacro!("\\arcmin", "\u{2032}");
  DefMacro!("\\arcsec", "\u{2033}");
  // Perl mn2e_support.sty.ltxml L106-109,113: \fd/\fh/\fm/\fs/\fp use \aas@fstack.
  // \aas@fstack wraps in \ensuremath so it works in both text and math contexts.
  DefMacro!("\\fd", "\\aas@fstack{d}");
  DefMacro!("\\fh", "\\aas@fstack{h}");
  DefMacro!("\\fm", "\\aas@fstack{m}");
  DefMacro!("\\fs", "\\aas@fstack{s}");
  DefMacro!("\\fp", "\\aas@fstack{p}");
  // Perl: mn2e_support.sty.ltxml — degree/arcmin/arcsec using \aas@fstack
  DefMacro!("\\fdg", "\\aas@fstack{\\circ}");
  DefMacro!("\\farcm", "\\aas@fstack{\\prime}");
  DefMacro!("\\farcs", "\\aas@fstack{\\prime\\prime}");
  // No `\ion`: mn2e.cls (v2.2, TL's doc/latex/mnras/LEGACY/mn2e.cls, every copy papers ship) defines none, so an
  // author's `\newcommand{\ion}` is the document's (a binding's definition would make it a no-op,
  // latex_constructs.pool.ltxml:2512-2525 isDefinableLaTeX). mnras.cls:488 has it (mnras_cls.rs). Perl
  // mn2e_support.sty.ltxml:147 defines it for every class of the family (KNOWN_PERL_ERRORS #940). Witnesses 0908.0351,
  // 1112.1796, astro-ph0501147, 0909.3906, 1206.2419; guard `perfect_kernel_batch71a::mn2e_author_ion_wins`.

  // Journal abbreviations (\mnras, \nat, \apj, \prd, ...) are NOT defined
  // in Perl mn2e_support.sty.ltxml. They live in aas_macros.sty.ltxml
  // (ported to aas_macros_sty.rs) where they wrap via \ref@jnl{...}.

  // Bold Greek — Perl L66-97. `\mn@boldsymbol` is a self-contained
  // DefConstructor in Perl (L66): `'#1', bounded => 1, requireMath => 1,
  // font => { forcebold => 1 }`. The earlier Rust port routed via
  // `\boldsymbol{#1}` (DefMacro alias), but mn2e_support is intentionally
  // amsmath/amsbsy-free (see top-of-file comment) so `\boldsymbol` is
  // undefined and the alias errors out the moment any `\b<greek>` shortcut
  // is used. Sandbox 100k stage 1 sample (round-18): astro-ph0001132
  // `\documentstyle{mn}` paper failed conversion with
  // `Error:undefined:\boldsymbol`. Round-18 fix: faithful DefConstructor
  // mirror of Perl L66.
  DefConstructor!("\\mn@boldsymbol{}", "#1",
    bounded => true, require_math => true,
    font => {forcebold => true});
  DefMacro!("\\balpha", "\\mn@boldsymbol{\\alpha}");
  DefMacro!("\\bbeta", "\\mn@boldsymbol{\\beta}");
  DefMacro!("\\bgamma", "\\mn@boldsymbol{\\gamma}");
  DefMacro!("\\bdelta", "\\mn@boldsymbol{\\delta}");
  DefMacro!("\\bepsilon", "\\mn@boldsymbol{\\epsilon}");
  DefMacro!("\\bzeta", "\\mn@boldsymbol{\\zeta}");
  DefMacro!("\\boldeta", "\\mn@boldsymbol{\\eta}");
  DefMacro!("\\btheta", "\\mn@boldsymbol{\\theta}");
  DefMacro!("\\biota", "\\mn@boldsymbol{\\iota}");
  DefMacro!("\\bkappa", "\\mn@boldsymbol{\\kappa}");
  DefMacro!("\\blambda", "\\mn@boldsymbol{\\lambda}");
  DefMacro!("\\bmu", "\\mn@boldsymbol{\\mu}");
  DefMacro!("\\bnu", "\\mn@boldsymbol{\\nu}");
  DefMacro!("\\bxi", "\\mn@boldsymbol{\\xi}");
  DefMacro!("\\bpi", "\\mn@boldsymbol{\\pi}");
  DefMacro!("\\brho", "\\mn@boldsymbol{\\rho}");
  DefMacro!("\\bsigma", "\\mn@boldsymbol{\\sigma}");
  DefMacro!("\\btau", "\\mn@boldsymbol{\\tau}");
  DefMacro!("\\bupsilon", "\\mn@boldsymbol{\\upsilon}");
  DefMacro!("\\bphi", "\\mn@boldsymbol{\\phi}");
  DefMacro!("\\bchi", "\\mn@boldsymbol{\\chi}");
  DefMacro!("\\bpsi", "\\mn@boldsymbol{\\psi}");
  DefMacro!("\\bomega", "\\mn@boldsymbol{\\omega}");
  // Perl L90-95: bold variant-Greek
  DefMacro!("\\bvarepsilon", "\\mn@boldsymbol{\\varepsilon}");
  DefMacro!("\\bvartheta", "\\mn@boldsymbol{\\vartheta}");
  DefMacro!("\\bvarrho", "\\mn@boldsymbol{\\varrho}");
  DefMacro!("\\bvarsigma", "\\mn@boldsymbol{\\varsigma}");
  DefMacro!("\\bvarphi", "\\mn@boldsymbol{\\varphi}");
  DefMacro!("\\bvarpi", "\\mn@boldsymbol{\\varpi}");

  // Degree fractions — Perl L101-117: constructor + macro form (semantic POSTFIX XMApp)
  // `$.\!\!^{#1}$` (aastex701.cls:8237): the symbol is a superscript, of its size (astro-ph0406112); Perl reads `{}`.
  DefConstructor!("\\aas@@fstack InScriptStyle",
    "<ltx:XMApp role='POSTFIX'><ltx:XMTok role='SUPERSCRIPTOP' scriptpos='#scriptpos'/><ltx:XMTok>.</ltx:XMTok><ltx:XMWrap>#1</ltx:XMWrap></ltx:XMApp>",
    mode => "math", bounded => true,
    properties => sub[_args] {
      let script_level = lookup_int("script_level");
      Ok(stored_map!("scriptpos" => s!("mid{}", script_level)))
    });
  DefMacro!("\\aas@fstack{}", "\\ensuremath{\\aas@@fstack{#1}}");

  // Math relations — Perl L131-149
  DefMath!("\\sol", "\u{2A9D}", role => "RELOP", meaning => "similar-to-or-less-than");
  DefMath!("\\sog", "\u{2A9E}", role => "RELOP", meaning => "similar-to-or-greater-than");
  DefMath!("\\lse", "\u{2A8D}", role => "RELOP", meaning => "less-than-or-similar-to-or-equal");
  DefMath!("\\gse", "\u{2A8E}", role => "RELOP", meaning => "greater-than-or-similar-to-or-equal");
  DefMath!("\\leogr", "\u{2276}", role => "RELOP", meaning => "less-than-or-greater-than");
  DefMath!("\\grole", "\u{2277}", role => "RELOP", meaning => "greater-than-or-less-than");
  DefMath!("\\loa", "\u{2A85}", role => "RELOP", meaning => "less-than-or-approximately-equals");
  DefMath!("\\goa", "\u{2A86}", role => "RELOP", meaning => "greater-than-or-approximately-equals");
  DefMath!("\\lid", "\u{2266}", role => "RELOP", meaning => "less-than-or-equals");
  DefMath!("\\gid", "\u{2267}", role => "RELOP", meaning => "greater-than-or-equals");
  DefMath!("\\leqslant", "\u{2A7D}", role => "RELOP", meaning => "less-than-or-equals");
  DefMath!("\\geqslant", "\u{2A7E}", role => "RELOP", meaning => "greater-than-or-equals");
  DefMath!("\\cor", "\u{2258}", role => "RELOP", meaning => "corresonds-to");
  DefPrimitive!("\\micron", "\u{00B5}m");

  // Perl L122-125: quod erat demonstrandum marker, sized as mn2e.cls:410 `\hbox{\rlap{$\sqcap$}$\sqcup$}` (a glyph
  // box), so a cell or `\mbox` holding only it is not dropped as empty (Perl Alignment.pm:458-470).
  DefConstructor!("\\squareforqed",
    "?#isMath(<ltx:XMTok role='PUNCT'>\u{220E}</ltx:XMTok>)(\u{220E})",
    properties => sub[_args] { Ok(engine::latex_constructs::hbox_qed_properties()) },
    sizer => sub[whatsit] { Ok(engine::latex_constructs::sqcup_qed_size(whatsit)) });
  Let!("\\sq", "\\squareforqed");
  Let!("\\proofbox", "\\squareforqed");

  // Perl L128-129: astronomical symbols
  DefPrimitive!("\\diameter", "\u{2300}");
  DefPrimitive!("\\earth", "\u{2295}");

  // Perl L162-165: pre-AMS aliases
  Let!("\\oldle", "\\le");
  Let!("\\oldleq", "\\leq");
  Let!("\\oldge", "\\ge");
  Let!("\\oldgeq", "\\geq");

  // Font macros — Perl L153-161
  DefMacro!("\\rmn{}", "\\mathrm{#1}");
  DefMacro!("\\romn{}", "\\mathrm{#1}");
  DefMacro!("\\itl{}", "\\mathit{#1}");
  DefMacro!("\\bld{}", "\\mathbf{#1}");
  DefMacro!("\\textbfit{}", "\\textbf{\\textit{#1}}");
  DefMacro!("\\textbfss{}", "\\textbf{\\textsf{#1}}");
  DefMacro!("\\mathbfit{}", "\\textbf{\\textit{#1}}");
  DefMacro!("\\mathbfss{}", "\\textbf{\\textsf{#1}}");
  DefMacro!("\\bmath{}", "\\mn@boldsymbol{#1}");

  Let!("\\upi", "\\pi");
  Let!("\\umu", "\\mu");
  Let!("\\upartial", "\\partial");

  // Table/proof — Perl L174-192
  // mnras.cls:1605 `\contcaption{<text>}`: "Table 1 – continued <text>" (:1578, `\if@cont`)
  crate::continued_caption::define_continued_caption()?;
  DefMacro!("\\contcaption{}", r"\lx@contcaption{-- {\it continued} #1}");
  DefMacro!("\\proofname", "Proof");
  // Perl mn2e_support.sty.ltxml L177-181: \begin{proof} → <ltx:proof>.
  // mn2e papers commonly use \begin{proof}...\end{proof} without
  // loading amsthm — mn2e provides its own proof environment.
  // Witness: 1402.1373 (stage 16 RUST-REGRESSION).
  DefEnvironment!("{proof}",
    "<ltx:proof><ltx:title>#title</ltx:title>#body</ltx:proof>",
    properties => sub[_args] {
      let title = Expand!(Tokens!(T_CS!("\\proofname"))).to_string();
      Ok(stored_map!("title" => title))
    },
    // mn2e.cls:864 and mnras.cls:993 `\proof` is a `\trivlist`: it runs `\@trivlist`'s additions.
    before_digest => { run_trivlist_hook()?; trivlist_registers()?; }
  );
  DefEnvironment!("{lquote}", "<ltx:quote>#body</ltx:quote>");

  def_macro_noop("\\loadboldmathitalic")?;
  def_macro_noop("\\loadboldgreek")?;
  def_macro_noop("\\fixfootnotes")?;
  def_macro_noop("\\nokeywords")?;
  DefMacro!("\\bibtitle", "References");
  DefMacro!("\\bibheadtitle", "REFERENCES");
  def_macro_identity("\\makeRLlabel{}")?;
  def_macro_identity("\\makeRRlabel{}")?;
  def_macro_identity("\\makenewlabel{}")?;
  def_macro_identity("\\boxit{}")?;
  DefRegister!("\\smallindent" => Glue!("1.5em"));
  Let!("\\fullhline", "\\hline");
  DefMacro!("\\sevensize", "\\small");
  def_macro_noop("\\plate")?;

  // Perl L57-62: equation numbering schemes
  DefMacro!("\\eqsecnum",
    "\\@addtoreset{equation}{section}\\def\\theequation{\\arabic{section}.\\arabic{equation}}");
  DefMacro!("\\eqsubsecnum",
    "\\@addtoreset{equation}{subsection}\\def\\theequation{\\arabic{subsection}.\\arabic{equation}}");

  // Perl L204-205: utility macros
  DefMacro!("\\hexnumber{}", sub[(n)] {
    let n = n.to_string().trim().parse::<i64>().unwrap_or(0);
    Ok(Tokens!(T_OTHER!(format!("{:x}", n))))
  });
  DefMacro!("\\mathch{}{}", "\\ensuremath{#2}");

  Let!("\\@internalcite", "\\cite");
  DefMacro!("\\shortcite", "\\lx@class@cite");
  def_macro_identity("\\citename{}")?;

  // Perl mn2e_support.sty.ltxml L212-245: "Redefine equations (bizarrely)
  // to allow $ within" — rebind T_MATH inside display math so a literal
  // `$` becomes a no-op, not an attempt to close math. MN (Monthly
  // Notices) papers routinely write idioms like
  //   T_0 =\, $HJD$\, 2453195.2859 \pm 0.0003
  // inside `\begin{equation} … \end{equation}` where `$HJD$` is a
  // text-escape to typeset "HJD" in roman. Without the override, Rust
  // raised Error:expected:$ Missing $ closing display math at every
  // occurrence. Matches the identical port in aa_support_sty.
  use crate::engine::latex_constructs::{
    after_equation, before_equation, clear_carried_label, prepare_equation_counter, prepare_latex_equation_counter,
  };
  // (as the kernel's, they empty amsmath's `\df@label`, `\mathdisplay` amsmath.sty:2800: a label an `{align*}`
  // left waits no further; witness 1408.4895, aadmbook taking the aa binding)
  DefEnvironment!(
    "{equation}",
    "<ltx:equation xml:id='#id'>#tags<ltx:Math mode='display'><ltx:XMath>#body</ltx:XMath></ltx:Math></ltx:equation>",
    mode => "display_math",
    before_digest => {
      // LaTeX's numbering: a `\nonumber` removes the number only where amsmath is loaded (OXIDIZED_DESIGN_DIVERGENCES #865;
      // witnesses 1210.2963, astro-ph0503435, astro-ph9901366).
      prepare_latex_equation_counter();
      before_equation()?;
      Let!(T_MATH!(), "\\lx@dollar@in@mathmode");
    },
    after_digest_body => sub[whatsit] {
      after_equation(Some(whatsit))?;
    },
    after_construct => sub[_document, _whatsit] { clear_carried_label(); },
    locked => true);
  DefEnvironment!(
    "{equation*}",
    "<ltx:equation xml:id='#id'>#tags<ltx:Math mode='display'><ltx:XMath>#body</ltx:XMath></ltx:Math></ltx:equation>",
    mode => "display_math",
    before_digest => {
      prepare_equation_counter(stored_map!("preset" => true));
      before_equation()?;
      Let!(T_MATH!(), "\\lx@dollar@in@mathmode");
    },
    after_digest_body => sub[whatsit] {
      after_equation(Some(whatsit))?;
    },
    after_construct => sub[_document, _whatsit] { clear_carried_label(); },
    locked => true);

  // Perl mn2e_support.sty.ltxml L200-201 — declare two boolean ifs that
  // mn2e papers test against later. \ifCUPmtlplainloaded gates a CUP
  // plain-mode branch, \iffirstta gates the first-table-author flag.
  // Sandbox astro-ph0207632 + astro-ph9807011 + astro-ph9909211 +
  // astro-ph9907099 hit `\ifCUPmtlplainloaded` undefined.
  RawTeX!(r"\newif\ifCUPmtlplainloaded");
  RawTeX!(r"\newif\iffirstta");

  // mn2e.cls:690-704 (v2.2, every copy papers ship; 0705.0429's), mnras.cls:818-833 (TL 2025 v3.2, every copy alike)
  // `\appendix`: the appendix sections "A", their subsections "A1", and the equations, figures and tables numbered
  // within each appendix, "A1" (reset by each appendix section). The kernel's `\appendix` (article_cls.rs
  // `\lx@begin@appendix`) runs first for the `ltx:appendix` units. Perl's mn2e/mnras bindings leave the kernel's (equation 4,
  // figure 2; 2608.17430: figures 12, 13, 14 where the PDF prints B1, C1, C2): KNOWN_PERL_ERRORS #1098. Guard
  // `perfect_kernel_batch78q::appendix_counters_mn_family`.
  RawTeX!(r"\newif\ifSFB@appendix
\def\appendix{\lx@begin@appendix\par\SFB@appendixtrue
 \@addtoreset{equation}{section}\@addtoreset{table}{section}\@addtoreset{figure}{section}%
 \setcounter{section}{0}\setcounter{equation}{0}\setcounter{figure}{0}\setcounter{table}{0}%
 \def\thesection{\Alph{section}}\renewcommand\thesubsection{\thesection\arabic{subsection}}%
 \renewcommand\theequation{\thesection\arabic{equation}}%
 \renewcommand\thefigure{\thesection\@arabic\c@figure}\renewcommand\thetable{\thesection\@arabic\c@table}}");
});

/// The footnotes of mn2e.cls (:1239-1259) and mnras.cls: marked in the class's own `\@fnsymbol`, ⋆ † ‡ § ¶ ‖ ⋆⋆ …, up to
/// the first `\section`, whose `\fixfootnotes` (mn2e.cls:609) numbers them from 1 (1506.01031, 1801.10166, 0705.0429).
/// The mark is set in math (mnras.cls:1513, :1518), so a `\renewcommand\thefootnote{^\arabic{footnote}}` is a raised
/// number (1711.06125, 2510.27678; note_script_mark.rs); our `\hbox` keeps a `\footref`'s number upright, as TeX's is.
/// Perl's bindings keep arabic marks.
pub(crate) fn declare_notes_by_symbol() -> Result<()> {
  // (the glyphs in text as the kernel's `\@fnsymbol` sets them, sect08.rs, so a note's `mark` is the character)
  DefPrimitive!("\\lx@mnras@star", "\u{22C6}");
  RawTeX!(
    r"\def\@fnsymbol#1{\ifcase#1\or\TextOrMath\lx@mnras@star\star\or\TextOrMath\textdagger\dagger
\or\TextOrMath\textdaggerdbl\ddagger\or\TextOrMath\textsection\mathsection\or\TextOrMath\textparagraph\mathparagraph
\or\TextOrMath\textbardbl\|\or\TextOrMath{\lx@mnras@star\lx@mnras@star}{\star\star}\or
\TextOrMath{\textdagger\textdagger}{\dagger\dagger}\or\TextOrMath{\textdaggerdbl\textdaggerdbl}{\ddagger\ddagger}\or
\TextOrMath{\textsection\textsection}{\mathsection\mathsection}\or
\TextOrMath{\textparagraph\textparagraph}{\mathparagraph\mathparagraph}\or\TextOrMath{\textbardbl\textbardbl}{\|\|}\else
***\fi}
\renewcommand\thefootnote{\fnsymbol{footnote}}
\renewcommand\@makefnmark{$\hbox{\@thefnmark}$}
\def\fixfootnotes{\renewcommand\@makefnmark{$^{\hbox{\@thefnmark}}$}\renewcommand\thefootnote{\arabic{footnote}}\setcounter{footnote}{0}}
\newif\if@firstsection\@firstsectiontrue
\let\lx@mnras@section\section
\def\section{\if@firstsection\fixfootnotes\@firstsectionfalse\fi\lx@mnras@section}"
  );
  // The `\maketitle` (mnras.cls:1055-1071, mn2e.cls:926-942) prints the `\thefootnote` in force, the title hook (`latex_constructs::
  // TITLE_THEFOOTNOTE`): "Ann Able⋆", a name's `\footnotemark[2]` and its `\footnotetext[2]` after it "†" (2509.04573's
  // `\footnotemark[3]` "‡"), a preamble's `\arabic` "1", footmisc's "∗" (1905.08754); with no `\maketitle`, none
  // (pdflatex prints no title). Its `\thanks` is LaTeX's, and its `\maketitle` does not set the counter back, so a
  // note before the first `\section` counts on: ⋆ for the title, † next.
  engine::latex_constructs::declare_title_marks_in_force()?;
  engine::latex_constructs::declare_title_footnote_counting(false)
}
