use crate::{acknowledgements::headed_by, prelude::*};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: quantumarticle.cls.ltxml — Quantum Journal
  // See https://github.com/quantum-journal/quantum-journal

  LoadClass!("article");
  // quantumarticle.cls:282-284 `\RequirePackage[margin=…,bottom=3cm]{geometry}`, 2cm or 3cm by column count (:232 two
  // by default), on A4 where no paper is named (:236-241), then `\@blacklistpackage{geometry}`: papers adjust it with
  // `\geometry`/`\newgeometry` (30 of run 353 with them undefined: 1612.06828, 1701.03135, 1712.01826).
  let twocolumn = last_class_option(&["onecolumn", "twocolumn"]) != Some("onecolumn");
  if last_class_option(&["a4paper", "a5paper", "b5paper", "letterpaper", "legalpaper", "executivepaper"]).is_none() {
    RawTeX!(r"\setlength\paperheight{297mm}\setlength\paperwidth{210mm}");
  }
  RawTeX!(r"\setlength\columnsep{20pt}");
  RawTeX!(if twocolumn { r"\global\@twocolumntrue" } else { r"\global\@twocolumnfalse" });
  geometry_sty::set_page(if twocolumn { "margin=2cm,bottom=3cm" } else { "margin=3cm,bottom=3cm" })?;
  state_class_page();
  // (the blacklist's `\usepackage` skips a document's geometry load and its options silently, :256-278)
  AssignValue!("geometry.sty_repeat_clash" => false, Scope::Global);
  AssignValue!("geometry.sty_keyval_setter" => "\\@gobble", Scope::Global);
  // quantumarticle.cls:197-205: a REVTeX journal option turns on its REVTeX compatibility. That provides the REVTeX
  // front-matter commands, which it does not print (:1462-1471, at `\begin{document}`, so a document's own stays its
  // own), and the journal abbreviations of REVTeX's `.rtx` files (:1429-1460). What `\pacs` and `\preprint` discard is
  // kept as metadata only, not displayed: each `\pacs`'s codes as RDFa `dcterms:subject` (every call, beside the
  // author's own `pdfkeywords`), `\preprint`'s report number as RDFa `dcterms:identifier`. Witnesses 1705.03968,
  // 1709.01098 (`\pacs`), 2006.05524, 2212.01355 (`\preprint`).
  for option in ["aps", "pra", "prb", "pre", "prl", "prx", "aip"] {
    DeclareOption!(option, { AssignValue!("quantumarticle_revtex_compat" => true); });
  }
  // quantumarticle.cls:155-168 the `amsfonts`, `amssymb` (alias `amssymbol`) and `amsmath` options, which load those
  // packages (:1416-1424); papers given them write `\lesssim`, `\geqslant`, `\varnothing` (31 of run 353 with amssymb's
  // commands undefined: 1802.10344, 1907.05950, 1909.11817). Perl's binding declares none (KNOWN_PERL_ERRORS #698).
  for (option, package) in [
    ("amsfonts", "amsfonts"), ("amssymb", "amssymb"), ("amssymbol", "amssymb"), ("amsmath", "amsmath"),
  ] {
    DeclareOption!(option, { AssignValue!(&s!("quantumarticle_load_{package}") => true); });
  }
  ProcessOptions!();
  if lookup_bool("quantumarticle_revtex_compat") {
    RawTeX!(r"\providecommand{\ao}{Appl.\  Opt.}
\providecommand{\ap}{Appl.\  Phys.}
\providecommand{\apl}{Appl.\ Phys.\ Lett.}
\providecommand{\apj}{Astrophys.\ J.}
\providecommand{\bell}{Bell Syst.\ Tech.\ J.}
\providecommand{\jqe}{IEEE J.\ Quantum Electron.}
\providecommand{\assp}{IEEE Trans.\ Acoust.\ Speech Signal Process.}
\providecommand{\aprop}{IEEE Trans.\ Antennas Propag.}
\providecommand{\mtt}{IEEE Trans.\ Microwave Theory Tech.}
\providecommand{\iovs}{Invest.\ Ophthalmol.\ Vis.\ Sci.}
\providecommand{\jcp}{J.\ Chem.\ Phys.}
\providecommand{\jmo}{J.\ Mod.\ Opt.}
\providecommand{\josa}{J.\ Opt.\ Soc.\ Am.}
\providecommand{\josaa}{J.\ Opt.\ Soc.\ Am.\ A}
\providecommand{\josab}{J.\ Opt.\ Soc.\ Am.\ B}
\providecommand{\jpp}{J.\ Phys.\ (Paris)}
\providecommand{\nat}{Nature (London)}
\providecommand{\oc}{Opt.\ Commun.}
\providecommand{\ol}{Opt.\ Lett.}
\providecommand{\pl}{Phys.\ Lett.}
\providecommand{\pra}{Phys.\ Rev.\ A}
\providecommand{\prb}{Phys.\ Rev.\ B}
\providecommand{\prc}{Phys.\ Rev.\ C}
\providecommand{\prd}{Phys.\ Rev.\ D}
\providecommand{\pre}{Phys.\ Rev.\ E}
\providecommand{\prl}{Phys.\ Rev.\ Lett.}
\providecommand{\rmp}{Rev.\ Mod.\ Phys.}
\providecommand{\pspie}{Proc.\ Soc.\ Photo-Opt.\ Instrum.\ Eng.}
\providecommand{\sjqe}{Sov.\ J.\ Quantum Electron.}
\providecommand{\vr}{Vision Res.}
\AtBeginDocument{\providecommand{\pacs}[1]{\lx@add@frontmatter{ltx:rdf}[property=dcterms:subject]{#1}}%
\providecommand{\preprint}[1]{\lx@add@frontmatter{ltx:rdf}[property=dcterms:identifier]{#1}}\providecommand{\volumeyear}[1]{}%
\providecommand{\volumenumber}[1]{}\providecommand{\issuenumber}[1]{}\providecommand{\eid}[1]{}%
\providecommand{\startpage}[1]{}\def\endpage#1{\gdef\@endpage{#1}}}");
    // :1426-1429, 1474-1495: the compatibility passes natbib `numbers,sort&compress` (a document's own
    // `\usepackage{natbib}` gets them too) and at the end of the preamble loads it, unless the document loaded natbib or
    // biblatex itself, providing REVTeX's `\textcite` and `\onlinecite` on it (1705.03968). Its `plainnat` default for a
    // `\bibliography` with no `\bibliographystyle` (:1488) names the `.bst` BibTeX runs.
    assign_value("lx@implicit@bibstyle", pin("plainnat"), Some(Scope::Global));
    pass_options("natbib", "sty", vec!["numbers".to_string(), "sort&compress".to_string()])?;
    DefPrimitive!("\\lx@quantumarticle@natbib", {
      if !package_loaded("natbib") && !package_loaded("biblatex") {
        RequirePackage!("natbib");
      }
    });
    RawTeX!(r"\AtBeginDocument{\lx@quantumarticle@natbib
\providecommand\textcite[1]{\citet{#1}}\providecommand\onlinecite[1]{\cite{#1}}}");
  }

  for package in ["amsfonts", "amssymb", "amsmath"] {
    if lookup_bool(&s!("quantumarticle_load_{package}")) {
      RequirePackage!(package);
    }
  }
  // quantumarticle.cls:1508-1512 `\PassOptionsToPackage{font={small,sf}}{caption}` and `\AtEndPreamble{\RequirePackage
  // {caption}}`: `\captionof`, `\captionsetup` (29 of run 353 with them undefined: 1910.03969, 1711.07279,
  // 1812.02144), loaded at the class's own hook, the end of the preamble: etoolbox's `\AtEndPreamble` is
  // `\AddToHook{begindocument/before}` (etoolbox.sty:1743, etoolbox_sty.rs), which runs before the `\AtBeginDocument`
  // code, the hyperref below among it; the caption font is not rendered. etoolbox is the class's own
  // (quantumarticle.cls:27 `\RequirePackage{etoolbox}`).
  RequirePackage!("etoolbox");
  DefPrimitive!("\\lx@quantumarticle@caption", {
    if !package_loaded("caption") {
      RequirePackage!("caption");
    }
  });
  RawTeX!(r"\AtEndPreamble{\lx@quantumarticle@caption}");
  // quantumarticle.cls:1392-1394: hyperref, loaded at `\begin{document}` (after the compatibility's natbib).
  DefPrimitive!("\\lx@quantumarticle@hyperref", {
    if !package_loaded("hyperref") {
      RequirePackage!("hyperref");
    }
  });
  RawTeX!(r"\AtBeginDocument{\lx@quantumarticle@hyperref}");
  // :1396-1400, after it: with natbib (and no doi package) the class's `\doi` — a link to doi.org showing "DOI: <doi>",
  // the DOI `\detokenize`d. Before, the `.bbl`'s fallback `\def\doi#1{\burlalt{doi:#1}…}` (its `\ifx\csname
  // doi\endcsname\relax`) typeset `10.1007/978-3-540-27821-4_23`, a math error (1902.03164). The shown DOI is in the
  // identity encoding (`\lx@address@textfont`): an address is the author's, not the accident of the OT1 font, which prints
  // its `_` as a dot accent (user ruling 2026-10-11).
  RawTeX!(
    r"\AtBeginDocument{\@ifpackageloaded{natbib}{\@ifpackageloaded{doi}{}{\providecommand{\doi}[1]{}\renewcommand{\doi}[1]{\href{https://doi.org/\detokenize{#1}}{DOI: \lx@address@textfont{\detokenize{#1}}}}}}{}}"
  );
  RequirePackage!("bbm");
  // quantumarticle.cls:337 (Perl :25) loads xcolor without `table`: a preloaded colortbl brings array in before a
  // paper's copy loads ltxgrid, whose ltxutil then breaks every tabular (2502.03242, 2603.11285, 2510.09575). A later
  // `[table]` still loads colortbl (`\lx@repeat@xcolor@table`).
  RequirePackage!("xcolor", options => vec!["dvipsnames".to_string()]);

  // Note: This seems similar to revtex4; should we just require revtex4_support ?
  // \author[labels]{name}   One \author per author
  // If label given, the corresponding affiliation from \affil is attached
  // otherwise, \author should be followed by \affiliation  (Perl PR #2767)
  DefMacro!("\\author[]{}",    "\\lx@add@creator[role=author,annotations={#1}]{#2}");
  DefMacro!("\\affiliation{}", "\\lx@add@contact[annotate=new,role=affiliation]{#1}");
  DefMacro!("\\affil OptionalSemiverbatim {}",
    "\\lx@add@contact[role=affiliation,annotate={\\ifx.#1.new\\else 1\\fi},label={#1}]{#2}");
  // \address provides address for previous \author
  DefMacro!("\\address{}", "\\lx@add@contact[annotate=new,role=address]{#1}");
  // These add contacts to most recent author
  // The optional arguments here are a sort of prefix to the footnote (NOT label!)
  // quantumarticle.cls:1220-1225 `\href{mailto:#2}{#2}`, `\href{#2}{#2}`: in the current font (no corpus `_`
  // witness)
  DefMacro!("\\email[Default:\\lx@contact@email@name] Semiverbatim:typeset",    "\\lx@add@contact[role=email,name={#1}]{\\lx@address@textfont{#2}}");
  DefMacro!("\\homepage[Default:\\lx@contact@url@name] Semiverbatim", "\\lx@add@contact[role=url,name={#1}]{\\lx@address@textfont{#2}}");
  DefMacro!("\\thanks[Default:\\lx@contact@thanks@name]{}",              "\\lx@add@contact[role=thanks,name={#1}]{#2}");
  DefMacro!("\\orcid[]{}",               "\\lx@add@orcid[name={#1}]{#2}");

  // (its block marked a collaboration's when digested, as revtex's `\collaboration`: one group's name, no list)
  DefMacro!("\\collaboration{}", "\\lx@collaboration@on\\author{#1}\\lx@collaboration@off");
  DefPrimitive!("\\lx@collaboration@on", sub[_args] {
    assign_value("lx_author_collaboration", true, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@collaboration@off", sub[_args] {
    assign_value("lx_author_collaboration", false, Some(Scope::Global));
  });
  DefMacro!("\\altaffiliation[Default:\\lx@contact@affiliation@name]{}", "\\lx@add@contact[annotate=new,role=affiliation,name={#1}]{#2}");

  RawTeX!("\\DeclareRobustCommand\\openone{\\mathbbm{1}}");
  RawTeX!("\\definecolor{quantumviolet}{HTML}{53257F}");
  RawTeX!("\\definecolor{quantumgray}{HTML}{555555}");
  RawTeX!("\\DeclareRobustCommand{\\Quantum}{Quantum}");

  RawTeX!("\\newenvironment{widetext}{}{}");

  // \onecolumngrid / \twocolumngrid — REVTeX column-switching primitives
  // that quantumarticle.cls L348-349 wraps. Defined via raw cls L4448 in
  // REVTeX but our quantumarticle binding skips that load. No visual
  // effect in HTML/XML; stub as no-op.
  // Witness 2406.00091: `\onecolumngrid \section*{APPENDIX}`.
  def_macro_noop("\\onecolumngrid")?;
  def_macro_noop("\\twocolumngrid")?;
  // quantumarticle.cls L1412-1414: \keywords{x} stores in \@keywords.
  // Render as classification block to preserve the metadata.
  DefMacro!("\\keywords{}",
    "\\lx@add@classification[scheme=keywords,name={\\lx@keywords@name}]{#1}");
  // some elsearticle style commands?  (Perl PR #2767)
  DefMacro!("\\ead[]{}", "\\email{#1}"); // Strictly if #1=url, should be homepage.

  // quantumarticle is REVTeX-based and inherits the REVTeX
  // \acknowledgments / \acknowledgements bare-command pattern
  // (NO \begin/\end). Driver: 2512.01858 (`\acknowledgments` on its
  // own line with no explicit close, body followed by
  // `\bibliography{...}`). Mirror revtex4_support_sty.rs:79-98 so
  // the bare form opens <ltx:acknowledgements> and the bibliography
  // / end of document auto-closes it. `\endacknowledgments` closes it when still open, and passes with a Warning
  // when a bibliography or sectional unit closed it already (OD #1275).
  // ltx:acknowledgements Tag (autoClose + inlist=toc) is global — set in
  // latex_constructs.rs (arXiv-fork 23771504 removed the binding-local copies).
  DefConstructor!("\\acknowledgments", "<ltx:acknowledgements name='#name'>",
    properties => { headed_by(T_CS!("\\acknowledgmentsname")) });
  DefConstructor!("\\endacknowledgments", sub[document, _whatsit, _props] {
    engine::latex_constructs::end_acknowledgements(document, "acknowledgments")?;
  });
  DefMacro!("\\acknowledgmentsname", "Acknowledgments");
  // quantumarticle.cls:1500 `\newenvironment{acknowledgements}{\section*{Acknowledgements}}{}`: a word of its own, not
  // `\acknowledgments`'s (:820; 1810.05092 beside 2210.01098).
  DefConstructor!("\\acknowledgements", "<ltx:acknowledgements name='#name'>",
    properties => { headed_by(Tokenize!("Acknowledgements")) });
  Let!("\\endacknowledgements", "\\endacknowledgments");
  // quantumarticle.cls:1266-1279: at `\begin{document}` the class loads tikz when installed (`\IfFileExists`, :1266),
  // for its title-page logo; tikz brings graphicx (pgfcore.sty:10), which papers then use without loading it
  // (`\includegraphics` undefined, 2110.03913). The xstring it loads there too (:1270, :933) serves only its own
  // date check and title URL code, which this binding does not run. Perl's binding (quantumarticle.cls.ltxml) loads
  // neither.
  RawTeX!(r"\AtBeginDocument{\IfFileExists{tikz.sty}{\RequirePackage{tikz}\usetikzlibrary{calc}}{}}");
  // quantumarticle.cls:22 `\def\quantumarticleversion{6.1}` (quantum-template).
  DefMacro!("\\quantumarticleversion", "6.1");
});
