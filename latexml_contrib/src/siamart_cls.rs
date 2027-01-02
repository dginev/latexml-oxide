//! Stub binding for SIAM siamart-family classes (siamart, siamart220329, ...).
//!
//! Activated via prefix-match: any class name starting with "siamart" routes
//! here. Defines the high-level macros papers use (\newsiamthm, \newsiamremark,
//! \headers, \dedicatory) on top of OmniBus's article-like behaviour.
use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};
use latexml_package::prelude::*;

use crate::{
  shipped_class::{class_option_given, shipped_class_label, shipped_class_text},
  siam_numbering::numbered_by_section,
};

LoadDefinitions!({
  // (the binding's name, siamart or siamonline, for its title block below)
  let class = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
  LoadClass!("OmniBus");
  // siamart220329.cls:1116-1121: the headings of `{keywords}`, here, and of the codes' environments below, which
  // `{@abssec}` ends with a period
  DefMacro!("\\lx@keywords@name", "Key words.\\lx@nobreakspace");
  // siamonline220329.cls:508-528 (2408.02805): `\maketitle` marks the title block's notes in `\fnsymbol` and resets the
  // counter after it.
  latexml_package::engine::latex_constructs::declare_fnsymbol_title_block(&class, None)?;
  // siamart220329.cls L58 (siamart250211.cls:64): \RequirePackage[leqno]{amsmath}
  // — SIAM numbers equations on the left (DIVERGENCES #336; 2605.02838).
  RequirePackage!("amsmath", options => vec!["leqno".to_string()]);
  RequirePackage!("amsthm");
  // Many siamart papers pre-define colors in their macros.tex before
  // their own `\usepackage{xcolor}`. Defensive xcolor load matches Perl
  // behaviour. Witness 2405.17955 (EPCID).
  // Eager xcolor preload removed for Perl parity: it makes a later document
  // xcolor[table] load a no-op, so colortbl/array never load and array m{}/b{}
  // columns break (Unrecognized tabular template -> Extra alignment tab). The
  // document loads xcolor itself; color/definecolor stay via hyperref->color.
  // See ifacconf_cls.rs and SYNC_STATUS (eager-xcolor cluster).
  // siamart220329 L1361: \RequirePackage{algorithm}.
  RequirePackage!("algorithm");
  RequirePackage!("url");
  // siamart220329 L1285: \RequirePackage{hyperref}[6.83] (unconditional).
  // Mirror so papers using \hidelinks/\href/\hypersetup don't error.
  // hyperref MUST come before cleveref (cleveref errors out otherwise).
  // Witness 2407.00765 (siamart220329 with `[hidelinks,…]` class option).
  RequirePackage!("hyperref");
  // siamart220329 L1371: \RequirePackage[capitalize,nameinlink]{cleveref}.
  // Loaded AFTER hyperref to satisfy cleveref's ordering check.
  // Witness 2501.11060 (Error:latex:cleveref must be loaded after hyperref!).
  RequirePackage!("cleveref");
  // siamonline220329 L1676: \RequirePackage[mathlines]{lineno}.
  RequirePackage!("lineno");
  // ifpdf is auto-loaded inside epstopdf; our binding triggers
  // \ifpdf usage during epstopdf raw-load, so preload it here.
  RequirePackage!("ifpdf");
  RawTeX!(
    r"\newtheorem{theorem}{Theorem}
\newtheorem{lemma}[theorem]{Lemma}
\newtheorem{corollary}[theorem]{Corollary}
\newtheorem{proposition}[theorem]{Proposition}
\newtheorem{definition}[theorem]{Definition}"
  );

  // siamart250211.cls:609, 970, 989, 1369, 1553-1555: the `supplement` option prefixes every number ("SM1.1"), then
  // :1637-1660 numbers within the section what no `one…num` option numbers through (2602.18134, 2303.07307, 1910.10841).
  if class_option_given("supplement")? {
    RawTeX!(
      r"\def\siamprelabel{SM}\renewcommand\thesection{\siamprelabel\arabic{section}}
\renewcommand\theequation{\siamprelabel\arabic{equation}}\renewcommand\thetable{\siamprelabel\arabic{table}}
\renewcommand\thefigure{\siamprelabel\arabic{figure}}\renewcommand\thealgorithm{\siamprelabel\arabic{algorithm}}
\renewcommand\thetheorem{\siamprelabel\arabic{theorem}}"
    );
  }
  let copy = shipped_class_text(&class)?;
  for (counter, option) in [
    ("equation", "oneeqnum"),
    ("table", "onetabnum"),
    ("figure", "onefignum"),
    ("algorithm", "onealgnum"),
    ("theorem", "onethmnum"),
  ] {
    if numbered_by_section(copy.as_deref(), counter, option)? {
      raw_tex(&s!(r"\numberwithin{{{counter}}}{{section}}"))?;
    }
  }

  // \newsiamthm{name}{title}, \newsiamremark{name}{title}: siamart220329 L1452,
  // L1469. Both reduce to `\newtheorem{name}[theorem]{title}`; the theoremstyle
  // tweaks are visual and don't affect XML.
  DefMacro!("\\newsiamthm{}{}", r"\newtheorem{#1}[theorem]{#2}");
  DefMacro!("\\newsiamremark{}{}", r"\newtheorem{#1}[theorem]{#2}");

  // siamart frontmatter primitives. Round-34 surpass-Perl: preserve
  // \dedicatory, \fundingsource, and \funding as author-typed
  // frontmatter notes (the funding text is often a real funding
  // statement worth keeping). \headers{left}{right} → running-head
  // text, preserve as ltx:note.
  DefMacro!(
    "\\headers{}{}",
    "\\@add@frontmatter{ltx:note}[role=runningheads]{#1 / #2}"
  );
  DefMacro!(
    "\\dedicatory{}",
    "\\@add@frontmatter{ltx:note}[role=dedicatory]{#1}"
  );
  DefMacro!(
    "\\fundingsource{}",
    "\\@add@frontmatter{ltx:note}[role=funding-source]{#1}"
  );
  // siamart220329.cls:1266 loads xr-hyper, whose `\externaldocument[][nocite]{ex_supplement}` (the SIAM template's
  // article ↔ supplement idiom) imports the other document's labels from its `.aux` (xr_sty.rs; a file name with `_`
  // stays Semiverbatim, witness 2402.12241).
  RequirePackage!("xr-hyper");
  // siamart220329 L1130: \funding{...} writes a marked line in the
  // titlepage. Preserve as a frontmatter ltx:acknowledgements via
  // \@add@frontmatter so the element lands at top-level no matter
  // where the macro is invoked. Papers commonly nest \funding{...}
  // inside \thanks{...} (which is rendered as ltx:note); an inline
  // DefConstructor of ltx:acknowledgements there fires
  // Error:malformed:ltx:acknowledgements isn't allowed in <ltx:note>.
  // Witness 2311.08549.
  DefMacro!(
    "\\funding{}",
    "\\@add@frontmatter{ltx:acknowledgements}[name=Funding]{#1}"
  );
  // {MSCcodes} env — siamart220329 L743 wraps content in an "@abssec"
  // (frontmatter section). Mirror as keywords-like classification block.
  DefEnvironment!(
    "{MSCcodes}",
    "<ltx:classification name='MSC codes. ' scheme='MSC'>#body</ltx:classification>"
  );

  // {AMS} env — siamart190516 L742 same pattern (AMS subject
  // classification). Some older SIAM templates use {AMS} instead of
  // {MSCcodes}. Witness 2306.11286, 2306.13351 (siamart190516).
  // (siamart.cls `\AMSname`; two copies of siamonline190516.cls add "(2020)": 2108.06375, 2301.12996)
  let label = shipped_class_label(&class, "AMS subject classifications")?;
  RawTeX!(&s!(
    r"\def\AMSname{{{}}}",
    label.as_deref().unwrap_or("AMS subject classifications")
  ));
  DefEnvironment!(
    "{AMS}",
    "<ltx:classification name='#name' scheme='AMS'>#body</ltx:classification>",
    properties => sub[_args] {
      Ok(stored_map!("name" => s!("{}. ", digest_text(Tokens!(T_CS!("\\AMSname")))?.to_attribute())))
    }
  );

  // {@abssec}{title} — siamonline190516.cls L810 (`\newenvironment{@abssec}[1]`):
  // a titled frontmatter paragraph (`#1.` bold heading, then body). The
  // public abstract/keywords/AMS/keyword envs wrap it, but papers also
  // use `\begin{@abssec}{Author Information…}…\end{@abssec}` directly.
  // `\begin{@abssec}` resolves via `\csname @abssec\endcsname`, so it
  // works regardless of `@` catcode. siamonline190516.cls is reported
  // missing-file in Perl (24 undefined-macro errors there); our siamart
  // binding covers everything else, so defining this env makes the
  // conversion clean. `{@doisec}` (L820) is the same shape with a
  // trailing rule. Witness 2005.11911 (`\documentclass{siamonline190516}`).
  // Use `inline-logical-block` (Misc.class) rather than `ltx:para`:
  // papers place `\begin{@abssec}` inside frontmatter note contexts
  // (e.g. an author/acknowledgements block already wrapped in
  // `ltx:note`), where a block `ltx:para` is rejected
  // (`malformed:ltx:para isn't allowed in <ltx:note>`). Misc.class is
  // accepted in both inline and block positions.
  DefEnvironment!(
    "{@abssec}{}",
    "<ltx:inline-logical-block class='ltx_abssec'><ltx:text font='bold'>#1. </ltx:text>#body</ltx:inline-logical-block>"
  );
  DefEnvironment!(
    "{@doisec}{}",
    "<ltx:inline-logical-block class='ltx_doisec'><ltx:text font='bold'>#1. </ltx:text>#body</ltx:inline-logical-block>"
  );
  // What every siamart/siamonline release papers ship defines (1116 to 251216; 2006.12120's siamart220329.cls, as the
  // 169 siamart and 55 siamonline copies have it) and papers call (run 347: 31+19 siamart and 26 siamonline papers), a
  // copy without one leaving it to the paper (`DefinitionOrigin::Fallback`):
  // - :1426 `\proofbox`, the proofs' hollow box (`\theoremsymbol{\proofbox}`, 1805.01916; 30 papers);
  // - :491-498 `\slugger{journal}{year}{vol}{no}{pages}`, the title page's slug line, page furniture (1311.2828;
  //   13 papers); :517-522 `\siamprelabel` (`SM` under the `supplement` option), the supplement's label prefix;
  // - :749 `{DOI}` "DOI." (1901.02925; 11+19 papers), :747 `{AM}` "AMS subject classification" (1801.00197), :744
  //   `{MSCcode}` "MSC code" (2101.02911), :746 `{ACM}` (2006.12120), as `{MSCcodes}` and `{AMS}`;
  // - :710-718 `{romannum}`, `{remunerate}`, lists numbered (i), (ii)… and 1., 2.… (1902.07263, 1601.00044);
  // - :924-930 `\appendixnotitle`, an appendix numbered but untitled (1703.08345);
  // - siamonline250211.cls :837 `{Code}` "Code repository" (10 copies, 2306.16314, 2509.14771), siamonline :550
  //   `\dedication{text}`, a dedication under the title (2210.02418).
  {
    let _class = OriginGuard::new(DefinitionOrigin::Fallback);
    let supplement = class_option_given("supplement")?;
    RawTeX!(if supplement {
      r"\def\siamprelabel{SM}\def\siampretitle{Supplementary Materials: }"
    } else {
      r"\def\siamprelabel{}\def\siampretitle{}"
    });
    Let!("\\proofbox", "\\openbox");
    RawTeX!(
      r"\def\slugger#1#2#3#4#5{}
\newcommand\DOIname{DOI\@}
\newenvironment{DOI}{\begin{@doisec}{\DOIname}}{\end{@doisec}}
\newcounter{rmnum}
\newenvironment{romannum}{\begin{list}{{\upshape (\roman{rmnum})}}{\usecounter{rmnum}}}{\end{list}}
\newcounter{muni}
\newenvironment{remunerate}{\begin{list}{{\upshape \arabic{muni}.}}{\usecounter{muni}}}{\end{list}}
\newcommand{\appendixnotitle}{\section{}}
\newcommand\codelink{Code repository\@}
\newenvironment{Code}{\begin{@abssec}{\codelink}}{\end{@abssec}}"
    );
    DefEnvironment!(
      "{AM}",
      "<ltx:classification name='AMS subject classification. ' scheme='AMS'>#body</ltx:classification>"
    );
    DefEnvironment!(
      "{MSCcode}",
      "<ltx:classification name='MSC code. ' scheme='MSC'>#body</ltx:classification>"
    );
    DefEnvironment!(
      "{ACM}",
      "<ltx:classification scheme='ACM'>#body</ltx:classification>"
    );
    DefMacro!(
      "\\dedication{}",
      "\\@add@frontmatter{ltx:note}[role=dedication]{#1}"
    );
  }
});
