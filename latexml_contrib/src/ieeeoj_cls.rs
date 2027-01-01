//! Stub for IEEEoj.cls (IEEE Open Journal template).
//!
//! IEEEoj is IEEEtran-derived but uses authblk-style `\author{}`/`\affil{}` for
//! the author/affiliation block. It was previously dispatched to
//! `ieeeaerospace_cls` (IEEEtran + `\acknowledgments`), which omits authblk — so
//! `\affil` was undefined while Perl defines it. Give IEEEoj its OWN binding:
//! ieeeaerospace's provisions (IEEEtran base + `\acknowledgments`) PLUS authblk
//! (which supplies `\affil`/`\affilmark`/`\author`), mirroring the sibling
//! `ieeeojcsys_cls`. Kept separate from `ieeeaerospace_cls` so the IEEE Aerospace
//! conference papers (which use IEEEtran's own author style) are unaffected by
//! authblk's `\author` redefinition. Witness 2203.03906.
//!
//! NOTE: the OJ-family siblings IEEEapm/IEEEtai (still on ieeeaerospace) likely
//! share the same `\affil` gap; route them here too once witnessed.
use latexml_package::prelude::*;

/// The numbers below a section in IEEE's open journals and ieeetj, IEEEtaes: a reference prints the level's own number
/// alone, "A", and a paragraph's heading "a:" (IEEEoj.cls:1613-1618, 1648; 2408.00553), where IEEEtran has "I-A" and
/// "a)".
pub(crate) const OPEN_JOURNAL_NUMBERS: &str = r"\def\thesubsection{\Alph{subsection}}
\def\thesubsubsection{\arabic{subsubsection}}
\def\theparagraph{\alph{paragraph}}
\def\theparagraphdis{\alph{paragraph}:}";

LoadDefinitions!({
  LoadClass!("IEEEtran");
  // (an earlier copy's references are IEEEtran's, "I-A": 2408.06274's :1615-1618; no copy seen has "1)" but under
  // `compsoc`)
  if crate::shipped_class::shipped_class_text("ieeeoj")?.is_some_and(|text| {
    crate::shipped_class::class_code_contains(&text, r"\thesection-\Alph{subsection}")
  }) {
    RawTeX!(r"\def\theparagraphdis{\alph{paragraph}:}");
  } else {
    RawTeX!(OPEN_JOURNAL_NUMBERS);
  }
  // IEEEoj.cls:3183-3186 (2309.03038's copy): `\IEEEauthorrefmark{n}` prints the number, IEEEtran's footnote symbols
  // commented out — the kernel's arabic form of the reference mark (author_macros.rs, OXIDIZED_DESIGN_DIVERGENCES #968).
  Let!("\\lx@author@refmark@symbol", "\\lx@author@refmark@arabic");
  // ieeeoj.cls:1809-1827 (2608.19980's copy) `\@makecaption`: a table's caption "TABLE 1. text" on one line, as a
  // figure's "FIGURE 1. text", in place of IEEEtran's label over the text (ieeetran_cls.rs); caption, when loaded,
  // replaces it (caption_sty.rs). The names and numbers (:1667, 1867-1869): figures "FIGURE", tables arabic, in place of
  // IEEEtran's "Fig." and Roman tables. Guard `perfect_kernel_batch78y::ieeeoj_caption_names`.
  caption_sty::class_makecaption_label("", ". ", false)?;
  RawTeX!(r"\def\thetable{\@arabic\c@table}\def\figurename{FIGURE}");
  RequirePackage!("authblk");
  // ieeeoj.cls:4908 (2608.19980's copy; 2309.03038's :4910) `\usepackage{wrapfig,array}`
  RequirePackage!("array");
  // Mirror ieeeaerospace_cls: IEEE OJ/Aerospace templates define a no-arg
  // `\acknowledgments` opening an unnumbered "Acknowledgments" section.
  DefMacro!("\\acknowledgments", "\\section*{Acknowledgments}");
  // IEEEoj.cls:3447-3451, 3713-3717, 4877: the class's front-matter setters — the author note and the
  // corresponding-author line as notes, the dates and the DOI as the first page prints them (:3457-3458 "Received …;
  // revised …; accepted …; Date of publication …; date of current version …", "Digital Object Identifier 10.1109/…"),
  // a template's "XX Month, XXXX" placeholders included, as pdflatex prints them (2609.01380, 05811, 11359).
  // Each setter keeps its last value, as the class's `\gdef` does (the dates' `\lx@add@date` clears its role too).
  DefMacro!(
    "\\authornote{}",
    "\\lx@clear@frontmatter{ltx:note}[role=note]\\lx@add@frontmatter{ltx:note}[role=note]{#1}"
  );
  DefMacro!(
    "\\corresp{}",
    "\\lx@clear@frontmatter{ltx:note}[role=corresponding]\\lx@add@frontmatter{ltx:note}[role=corresponding]{#1}"
  );
  DefMacro!("\\receiveddate{}", "\\lx@add@date[role=received]{#1}");
  DefMacro!("\\reviseddate{}", "\\lx@add@date[role=revised]{#1}");
  DefMacro!("\\accepteddate{}", "\\lx@add@date[role=accepted]{#1}");
  DefMacro!("\\publisheddate{}", "\\lx@add@date[role=published]{#1}");
  DefMacro!("\\currentdate{}", "\\lx@add@date[role=current]{#1}");
  // Labelled as the class prints it (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #915): IEEEoj.cls:3458 (2503.03013's copy) "Digital Object
  // Identifier 10.1109/…" — not the role's "DOI: ".
  // An empty `\doiinfo{}` (the class's own default) prints no DOI line (IEEEoj.cls:3458 `\ifx\@doiinfo\@empty`; 2609.27083).
  DefMacro!(
    "\\doiinfo{}",
    "\\lx@clear@frontmatter{ltx:pubnote}[role=doi]\\def\\lx@ieee@doi{#1}\\ifx\\lx@ieee@doi\\@empty\\else\\lx@add@pubnote[role=doi,name={Digital Object Identifier~}]{10.1109/#1}\\fi"
  );
  // The names the first page prints them with (IEEEoj.cls:3457; Perl looks a date's name up as `\lx@date@<role>@name`).
  DefMacro!("\\lx@date@published@name", "Date of publication~");
  DefMacro!("\\lx@date@current@name", "Date of current version~");
});
