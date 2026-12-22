//! The Error boundary, both sides, in one table (EB1; the user 2026-11-11: "red/green TDD on minimal tests that
//! captured desired Error raising cases as well as safe cases"). A row is a construct where TeX or Perl errs, or its
//! safe twin where pdflatex is clean; each names its oracle (pdflatex `!` lines, Perl's errors on this host) and pins
//! our exact counts, the diagnostics that make them and whole elements. The staged rule (2026-10-11): where Perl
//! reports, its severity; where only TeX errs, a Warning if the recovery is semantic, else an Error.
use latexml::util::test::{assert_element, convert_files_with, rng_error_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// One boundary row: name, oracle, document, the files on disk beside it (name, content), (errors, warnings), the
/// first lines of the diagnostics that make the count (each as often as it occurs), and the whole elements (tag,
/// `xml:id` — or an attribute `name="value"`, or "" for the first of the tag —, element).
type Row = (
  &'static str,
  &'static str,
  &'static str,
  &'static [(&'static str, &'static str)],
  (usize, usize),
  &'static [&'static str],
  &'static [(&'static str, &'static str, &'static str)],
);

const CHAPTERLESS: &str = "Warning:undefined:\\chapter The class defines no \\chapter, so TeX stops here with an undefined \
                           control sequence; LaTeXML's \\chapter is used";

const CH1: &str = r#"<chapter inlist="toc" xml:id="Ch1"><tags><tag>Chapter 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Chapter 1</tag></tags><title><tag close=" ">Chapter 1</tag>Intro</title><toctitle><tag close=" ">1</tag>Intro</toctitle><para xml:id="Ch1.p1"><p xml:id="Ch1.p1.1">Text.</p></para></chapter>"#;

const PREFACE: &str = r#"<chapter xml:id="Chx1"><title>Preface</title><para xml:id="Chx1.p1"><p xml:id="Chx1.p1.1">Text.</p></para></chapter>"#;

const IFPDF: &str = r"\documentclass{article}
\usepackage[final]{graphicx}
\usepackage{lineno}
\let\ifpdf\relax
\def\lnk#1{\iftrue\ifpdf[pdf #1]\else[dvi #1]\fi\fi}
\begin{document}
See \lnk{x}.
\end{document}";

const IFPDF_SAFE: &str = r"\documentclass{article}
\usepackage[final]{graphicx}

\let\ifpdf\relax
\def\lnk#1{\iftrue\ifpdf[pdf #1]\else[dvi #1]\fi\fi}
\begin{document}
See \lnk{x}.
\end{document}";

const SEE_PDF: &str = r#"<p xml:id="p1.1">See [pdf x].</p>"#;

const REFS: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibunits_chapterbib/refs.bib");

const CALC_WIDTHOF: &str = "Warning:unexpected:\\widthof pgf's parser (TL 2025) rejects calc's `\\widthof'; calc's value is used, as pgf before 3.0.1 computed it";

const TCB_TITLE: &str =
  r##"<p xml:id="p1.pic1.1.1"><text color="#FFFFFF" xml:id="p1.pic1.1.1.1">Prompt</text></p>"##;

const TCB_LINE_40: &str = r##"<p xml:id="p1.pic1.2.40"><text color="#000000" xml:id="p1.pic1.2.40.1">Line <rule height="450.0pt" width="1.0pt"/></text></p>"##;

const TCB_ARITHMETIC: &str = "Error:expected:<number> Arithmetic overflow.";

const TCB_DIMENSION: &str = "Error:expected:<dimen> Dimension too large.";

const AFTER_OVERFLOW: &str = r#"<p xml:id="p2.1">After: 0.0pt.</p>"#;

const SBX2_THANKS_BOLD: &str = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line"><title>T</title><creator role="author"><personname>Ann Able</personname><contact name="Affiliation: " role="affiliation">Univ A</contact></creator><creator before="  " role="author"><personname>Bob Baker</personname><contact name="Affiliation: " role="affiliation"><text font="bold" xml:id="id1">Univ B</text></contact></creator><para xml:id="p1"><p xml:id="p1.1">Hi.</p></para></document>"#;

const SBX2_THANKS_GROUP: &str = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line"><title>T</title><creator role="author"><personname>Ann Lee</personname><contact name="Affiliation: " role="affiliation">Ann Lee <text font="typewriter" fontsize="90%" xml:id="id1">al@itu.dk</text></contact></creator><creator before="  " role="author"><personname>Bob Roe</personname><contact name="Affiliation: " role="affiliation">Bob Roe <text font="typewriter" fontsize="90%" xml:id="id2">br@itu.dk</text> are with the IT-University.</contact></creator><para xml:id="p1"><p xml:id="p1.1">Hi.</p></para></document>"#;

const SBX2_THANKS_TABLE: &str = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line"><title>T</title><creator role="author"><personname>Ann Able</personname><contact name="Affiliation: " role="affiliation">Univ A</contact></creator><creator before="  " role="author"><personname>Bob Baker</personname><contact name="Affiliation: " role="affiliation">Univ B</contact></creator><para xml:id="p1"><p xml:id="p1.1">Hi.</p></para></document>"#;

const SBX2_THANKS_TABLE_MORE: &str = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line"><title>T</title><creator role="author"><personname>Ann Able</personname><contact name="Affiliation: " role="affiliation">Univ A</contact></creator><creator before="  " role="author"><personname>Bob Baker</personname><contact name="Affiliation: " role="affiliation">Univ B more</contact></creator><para xml:id="p1"><p xml:id="p1.1">Hi.</p></para></document>"#;

const SBX2_ANN_UNIV_A: &str = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line"><title>T</title><creator role="author"><personname>Ann Lee</personname><contact class="ltx_author_line" name="Affiliation: " role="affiliation">Univ A</contact></creator><para xml:id="p1"><p xml:id="p1.1">Hi.</p></para></document>"#;

const SBX2_LLNCS: &str = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line"><title>T</title><creator role="author"><personname>Ann Lee</personname><contact name="Affiliation: " role="affiliation">Amazon</contact></creator><creator before="  " role="author"><personname>Bob Roe</personname><contact name="Affiliation: " role="affiliation">UW</contact></creator><para xml:id="p1"><p xml:id="p1.1">Hi.</p></para></document>"#;

const APACITE_FULL: &str = r#"<p xml:id="p1.1">A <cite class="ltx_citemacro_cite">(<bibref bibrefs="a" separator=";" show="FullAuthorsPhrase1{}{}Year" yyseparator=","><bibrefphrase>, </bibrefphrase></bibref>)</cite>. B <cite class="ltx_citemacro_citep"><bibref bibrefs="a" separator=";" show="FullAuthorsPhrase1{}{}Year" yyseparator=","><bibrefphrase>, </bibrefphrase></bibref></cite>. C <cite class="ltx_citemacro_citet"><bibref bibrefs="a" separator=";" show="FullAuthors Phrase1{}{}YearPhrase2" yyseparator=","><bibrefphrase>(</bibrefphrase><bibrefphrase>)</bibrefphrase></bibref></cite>. D <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a" separator=";" show="FullAuthors" yyseparator=","/></cite>. E <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a" separator=";" show="FullAuthors" yyseparator=","/></cite>. F <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a" separator=";" show="Authors" yyseparator=","/></cite>. G <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a" separator=";" show="Authors" yyseparator=","/></cite>. H <cite class="ltx_citemacro_cite">(e.g., <bibref bibrefs="a" separator=";" show="FullAuthorsPhrase1{}{}Year" yyseparator=","><bibrefphrase>, </bibrefphrase></bibref>, p. 5)</cite>.</p>"#;

const APACITE_NATBIBAPA: &str = r#"<p xml:id="p1.1">A <ERROR class="undefined" xml:id="p1.1.1">\fullcite</ERROR>a. C <ERROR class="undefined" xml:id="p1.1.2">\fullciteA</ERROR>a. F <ERROR class="undefined" xml:id="p1.1.3">\citeauthorNP</ERROR>a.</p>"#;

const QMARK: &str = "Error:undefined:\\qmark The token T_CS[\\qmark] is not defined.";

const SA_GOBBLE_EOF: &str = "Error:expected:\\begin{document} the standalone sub-file ended while its preamble was \
                             skipped, before its \\begin{document}";
const NOTPRERR: &str = "Error:latex:\\GenericError LaTeX Error: Can be used only in preamble         See the LaTeX \
                        manual or LaTeX Companion for explanation.         Your command was ignored.";

const BOUNDARY: &[Row] = &[
  // --- `\chapter` (SVC, OD #734, #735). TeX errs (and Perl, where named): one Warning (user 2026-11-11) ---
  (
    "article \\chapter",
    "pdflatex 1 `!` (Undefined control sequence); Perl 1 error (undefined:\\thechapter, KNOWN_PERL_ERRORS #962)",
    "\\documentclass{article}\n\\begin{document}\n\\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 1),
    &[CHAPTERLESS],
    &[("chapter", "Ch1", CH1)],
  ),
  (
    "article \\chapter* (repro sectioning-frontmatter/chapter_star_in_a_chapterless_class)",
    "pdflatex 1 `!` (Undefined control sequence); Perl 0 errors (its \\chapter* reads no \\thechapter)",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/chapter_star_in_a_chapterless_class.tex"
    ),
    &[],
    (0, 1),
    &[CHAPTERLESS],
    &[("chapter", "Chx1", PREFACE)],
  ),
  (
    "jmlr article \\chapter (OD #735)",
    "pdflatex 1 `!` (Class jmlr Error: Chapters not permitted in articles); Perl 1 error (undefined:\\pt@size, no jmlr \
     binding)",
    "\\documentclass{jmlr}\n\\begin{document}\n\\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 1),
    &[
      "Warning:latex:\\chapter Class jmlr Error: Chapters not permitted in articles; LaTeXML's \\chapter is used",
    ],
    &[(
      "chapter",
      "Ch1",
      r#"<chapter inlist="toc" xml:id="Ch1"><tags><tag>Chapter 1</tag><tag role="autoref">chapter 1<text xml:id="Ch1.1"/></tag><tag role="refnum">1</tag><tag role="typerefnum">Chapter 1</tag></tags><title><tag close=" ">Chapter 1</tag>Intro</title><toctitle><tag close=" ">1</tag>Intro</toctitle><para xml:id="Ch1.p1"><p xml:id="Ch1.p1.1">Text.</p></para></chapter>"#,
    )],
  ),
  // --- `\chapter`, safe side: pdflatex clean, 0 errors ---
  (
    "report \\chapter",
    "pdflatex 0 `!`; Perl 0 errors",
    "\\documentclass{report}\n\\begin{document}\n\\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("chapter", "Ch1", CH1)],
  ),
  (
    "book \\chapter",
    "pdflatex 0 `!`; Perl 0 errors",
    "\\documentclass{book}\n\\begin{document}\n\\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("chapter", "Ch1", CH1)],
  ),
  (
    "report \\chapter*",
    "pdflatex 0 `!`; Perl 0 errors",
    "\\documentclass{report}\n\\begin{document}\n\\chapter*{Preface}\nText.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("chapter", "Chx1", PREFACE)],
  ),
  (
    "amsbook \\chapter",
    "pdflatex 0 `!`; Perl 0 errors",
    "\\documentclass{amsbook}\n\\begin{document}\n\\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("chapter", "Ch1", CH1)],
  ),
  (
    "scrbook \\chapter (a binding that provides \\chapter; memoir's is RED for its own Warning, repro \
     sectioning-frontmatter/memoir_first_load_warns_misdefined_iffirstamp_red)",
    "pdflatex 0 `!`; Perl 0 errors (10 warnings, no scrbook binding)",
    "\\documentclass{scrbook}\n\\begin{document}\n\\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("chapter", "Ch1", CH1)],
  ),
  (
    "article with the document's own \\newcommand\\chapter",
    "pdflatex 0 `!`, \"Intro\" in bold; Perl 1 error (its locked kernel \\chapter refuses the document's, \
     undefined:\\thechapter)",
    "\\documentclass{article}\n\\newcommand\\chapter[1]{\\par\\noindent\\textbf{#1}\\par}\n\\begin{document}\n\
     \\chapter{Intro}\nText.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[(
      "para",
      "p1",
      r#"<para class="ltx_noindent" xml:id="p1"><p xml:id="p1.1"><text font="bold" xml:id="p1.1.1">Intro</text></p></para>"#,
    )],
  ),
  (
    "a shipped raw class over report, answered by the prefix alternate `mn` (repro \
     sectioning-frontmatter/chapter_in_a_class_a_prefix_binding_answers_warns; 0909.2812's shape)",
    "pdflatex 0 `!`, \"Chapter 1 Intro\"; Perl 0 errors (it loads the shipped class)",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/chapter_in_a_class_a_prefix_binding_answers_warns.tex"
    ),
    // On disk, as the witness ships them (and as a pdflatex run of the repro leaves them): its filecontents* then
    // writes nothing. From filecontents* alone, the dependency scan reads the cached lxphd.cls and loads report, so
    // `\chapter` is defined and only the missing_file Warning remains (a separate asymmetry, SVCb report).
    &[
      (
        "lxphd.cls",
        "\\NeedsTeXFormat{LaTeX2e}\n\\ProvidesClass{lxphd}\n\\LoadClass{report}\n",
      ),
      (
        "mn_lxthesis.cls",
        "\\NeedsTeXFormat{LaTeX2e}\n\\ProvidesClass{mn_lxthesis}\n\\LoadClass{lxphd}\n",
      ),
    ],
    (0, 2),
    &[
      "Warning:missing_file:mn_lxthesis Can't find binding for class mn_lxthesis (using mn)",
      "Warning:undefined:\\chapter The binding answering class mn_lxthesis defines no \\chapter; LaTeXML's \\chapter is used",
    ],
    &[("chapter", "Ch1", CH1)],
  ),
  // --- RC1306 (1306.0471, JINST): a document's `\let\ifpdf\relax` holds when no package reloads iftex at
  // `\begin{document}` (lineno loads kvoptions, lineno.sty:264-265, leaving `\@curroptions` empty, so epstopdf-base
  // skips pdftexcmds → iftex; KNOWN_PERL_ERRORS #487); then `\iftrue\ifpdf…\else…\fi\fi` has a stray `\fi` ---
  (
    "a disabled \\ifpdf under lineno",
    "pdflatex 1 `!` (Extra \\fi); Perl 1 error",
    IFPDF,
    &[],
    (1, 0),
    &[],
    &[("p", "p1.1", SEE_PDF)],
  ),
  (
    "a disabled \\ifpdf without lineno (iftex resets it)",
    "pdflatex 0 `!`; Perl 1 error",
    IFPDF_SAFE,
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", SEE_PDF)],
  ),
  // --- Out of TeX's range (OD #519): TeX errs and holds its bound or 0, not the author's value, so an Error by rule (3);
  // each bound itself reads silently (DTL1d; DTL1's dimension row is the error side of 2010.05701's tikzscale overflow) ---
  (
    "\\dimen0=20000pt (repro graphics-tikz/pgfmath_dimension_too_large_still_reported)",
    "pdflatex 1 `!` (Dimension too large), [16383.99998pt]; Perl 0 errors, [20000.0pt]",
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_dimension_too_large_still_reported.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:<dimen> Dimension too large."],
    &[("p", "p1.1", r#"<p xml:id="p1.1">[16383.99998pt]</p>"#)],
  ),
  (
    "\\count255=3000000000 (repro expansion-primitives/out_of_range_number_errs)",
    "pdflatex 1 `!` (Number too big), [2147483647]; Perl 0 errors, [3000000000]",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/out_of_range_number_errs.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:<number> Number too big."],
    &[("p", "p1.1", r#"<p xml:id="p1.1">A=[2147483647]</p>"#)],
  ),
  (
    "\\numexpr past 2^31-1 (repro expansion-primitives/numexpr_overflow_errs)",
    "pdflatex 1 `!` (Arithmetic overflow), [0]; Perl 0 errors, [2147483648]",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/numexpr_overflow_errs.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:<number> Arithmetic overflow."],
    &[("p", "p1.1", r#"<p xml:id="p1.1">A=[0]</p>"#)],
  ),
  (
    "\\dimexpr past \\maxdimen (repro expansion-primitives/dimexpr_overflow_errs)",
    "pdflatex 1 `!` (Arithmetic overflow), [0.0pt]; Perl 0 errors, [32766.0pt]",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/dimexpr_overflow_errs.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:<number> Arithmetic overflow."],
    &[("p", "p1.1", r#"<p xml:id="p1.1">A=[0.0pt]</p>"#)],
  ),
  // --- A box's own measure where it is ours (DG 2026-11-13): a `breakable` tcolorbox set as one box (Perl
  // tcolorbox.sty.ltxml:21) passes \maxdimen where TeX breaks it, a Warning naming the box; a box of its own
  // unbreakable, also one inside the breakable one, keeps TeX's Error (2605.05949 2605.19136 2605.24941 2605.28003
  // 2605.30434 2606.07718) ---
  (
    "breakable tcolorbox past \\maxdimen (repro package-bindings/tcolorbox_breakable_box_overflow_warns)",
    "pdflatex 0 `!` (the box broken over 40 pages); Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/tcolorbox_breakable_box_overflow_warns.tex"
    ),
    &[],
    (0, 1),
    &["Warning:expected:<number> Arithmetic overflow."],
    &[
      ("p", "p1.pic1.1.1", TCB_TITLE),
      ("p", "p1.pic1.2.40", TCB_LINE_40),
      ("p", "p2.1", r#"<p xml:id="p2.1">After.</p>"#),
    ],
  ),
  (
    "unbreakable tcolorbox past \\maxdimen after \\tcbset{breakable} (repro \
     package-bindings/tcolorbox_unbreakable_box_overflow_errs)",
    "pdflatex 9 `!` (3 Arithmetic overflow, 6 Dimension too large); Perl 8 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/tcolorbox_unbreakable_box_overflow_errs.tex"
    ),
    &[],
    (5, 0),
    &[
      TCB_ARITHMETIC,
      TCB_ARITHMETIC,
      TCB_DIMENSION,
      TCB_DIMENSION,
      TCB_DIMENSION,
    ],
    &[("p", "p1.pic1.2.40", TCB_LINE_40)],
  ),
  (
    "tcolorbox past \\maxdimen inside a breakable one (repro \
     package-bindings/tcolorbox_box_inside_a_breakable_box_overflow_errs)",
    "pdflatex 9 `!` (3 Arithmetic overflow, 6 Dimension too large); Perl 8 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/tcolorbox_box_inside_a_breakable_box_overflow_errs.tex"
    ),
    &[],
    (5, 0),
    &[
      TCB_ARITHMETIC,
      TCB_ARITHMETIC,
      TCB_DIMENSION,
      TCB_DIMENSION,
      TCB_DIMENSION,
    ],
    &[(
      "p",
      "p1.pic1.p1.pic1.2.40",
      r#"<p xml:id="p1.pic1.p1.pic1.2.40">Line <rule height="450.0pt" width="1.0pt"/></p>"#,
    )],
  ),
  // tcolorbox's command form opens no group (tcolorbox.sty:1150): the measure's flag ends with the measure, so the
  // author's overflow after the box keeps TeX's Error (review revSBX1 B1)
  (
    "an overflow after a breakable tcolorbox's command form (repro \
     package-bindings/tcolorbox_command_form_box_then_overflow_errs)",
    "pdflatex 1 `!` (Arithmetic overflow, the \\dimexpr after the box); Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/tcolorbox_command_form_box_then_overflow_errs.tex"
    ),
    &[],
    (1, 0),
    &[TCB_ARITHMETIC],
    &[
      (
        "p",
        "p1.pic1.2.1",
        r##"<p xml:id="p1.pic1.2.1"><text color="#000000" xml:id="p1.pic1.2.1.1">A short note.</text></p>"##,
      ),
      ("p", "p2.1", AFTER_OVERFLOW),
    ],
  ),
  (
    "breakable tcolorbox's command form past \\maxdimen, then an overflow after it (repro \
     package-bindings/tcolorbox_command_form_breakable_box_overflow_then_overflow)",
    "pdflatex 1 `!` (Arithmetic overflow, the \\dimexpr after the box; the box broken over pages); Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/tcolorbox_command_form_breakable_box_overflow_then_overflow.tex"
    ),
    &[],
    (1, 1),
    &[
      "Warning:expected:<number> Arithmetic overflow.",
      TCB_ARITHMETIC,
    ],
    &[
      ("p", "p1.pic1.1.1", TCB_TITLE),
      ("p", "p1.pic1.2.40", TCB_LINE_40),
      ("p", "p2.1", AFTER_OVERFLOW),
    ],
  ),
  // A tcolorbox before 3.x has no breakable flag (2.80, shipped by 1606.02242): its boxes are not breakable, no Error.
  (
    "tcolorbox 2.80's box, no \\iftcb@isbreakable (repro package-bindings/tcolorbox_before_3_has_no_breakable_flag)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/tcolorbox_before_3_has_no_breakable_flag.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1.1.1", r#"<p xml:id="p1.1.1.1">Boxed text.</p>"#)],
  ),
  (
    "TeX's bounds as constants and e-TeX results (repro expansion-primitives/out_of_range_bounds_are_clean)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/out_of_range_bounds_are_clean.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">[2147483647]\n[16383.99998pt]\n[16383.99998pt]\n[2147483647]\n[16383.99997pt]</p>",
    )],
  ),
  (
    "a pgfmath result past 16383.99998 (repro graphics-tikz/pgfmath_overflow_errs)",
    "pdflatex 1 `!` (Dimension too large), [16383.99998pt]; Perl 1 error (pgfmath:overflow), [16383.99998pt]",
    include_str!("../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_overflow_errs.tex"),
    &[],
    (1, 0),
    &["Error:pgfmath:overflow Dimension too large: 20000.0"],
    &[("p", "p1.1", r#"<p xml:id="p1.1">[16383.99998pt]</p>"#)],
  ),
  (
    "pgfmath at its bound (`\\maxdimen` too: tikzpingus), and past it as a plain number (pgf's own number path)",
    "pdflatex 0 `!`, [16383.99998] [-16383.99998] [16382.0] [20000] [16383.99998] [-16383.99998]; Perl 0 errors",
    "\\documentclass{article}\n\\usepackage{pgf}\n\\begin{document}\n\\pgfmathparse{16383.99998}[\\pgfmathresult] \
     \\pgfmathparse{-16383.99998}[\\pgfmathresult] \\pgfmathparse{8191*2}[\\pgfmathresult] \
     \\pgfmathparse{20000}[\\pgfmathresult] \\pgfmathparse{\\maxdimen}[\\pgfmathresult] \
     \\pgfmathparse{-\\maxdimen}[\\pgfmathresult]\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      r#"<p xml:id="p1.1">[16383.99998] [-16383.99998] [16382.0] [20000] [16383.99998] [-16383.99998]</p>"#,
    )],
  ),
  // --- pgfmath: the overflow test on the dimension TeX holds (2^30−1 sp after rounding), none on the fpu's floats
  // (DTL1h; 1811.10950, 2109.14286, the manuals ddphonism, tikzbrickfigurines-doc) ---
  (
    "pgfmath's `16383.99999pt` is \\maxdimen; the fpu's sums are floats (repro \
     graphics-tikz/pgfmath_maxdimen_spelling_and_fpu_in_range)",
    "pdflatex 0 `!`, [16383.99998] [-16383.99998] [-16383.99998] [16383.99998], [16,761] [18,765]; Perl 14 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_maxdimen_spelling_and_fpu_in_range.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[
      (
        "p",
        "p1.1",
        "<p xml:id=\"p1.1\">[16383.99998] [-16383.99998]\n[-16383.99998] [16383.99998]</p>",
      ),
      (
        "p",
        "p3.1",
        r#"<p xml:id="p3.1">[<Math mode="inline" tex="16{,}761" text="16761" xml:id="p3.m1"><XMath xml:id="p3.m1.1"><XMTok meaning="16761" role="NUMBER">16,761</XMTok></XMath></Math>] [<Math mode="inline" tex="18{,}765" text="18765" xml:id="p3.m2"><XMath xml:id="p3.m2.1"><XMTok meaning="18765" role="NUMBER">18,765</XMTok></XMath></Math>]</p>"#,
      ),
    ],
  ),
  (
    "pgfmath past \\maxdimen: a literal, a sum, each unit'd operand, the fpu's unit'd operand (repro \
     graphics-tikz/pgfmath_past_maxdimen_errs)",
    "pdflatex 7 `!` (Dimension too large), [16383.99998] [16383.99998] [6383.99998] [16383.99998] [16,384][16,384] \
     [−20,000]; Perl 5 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_past_maxdimen_errs.tex"
    ),
    &[],
    (7, 0),
    &[
      "Error:pgfmath:overflow Dimension too large: 16384. Input was: 16383.999993pt",
      "Error:pgfmath:overflow Dimension too large: 16761.0",
      "Error:pgfmath:overflow Dimension too large: 20000. Input was: 20000pt",
      "Error:pgfmath:overflow Dimension too large: 20000. Input was: 20000pt",
      "Error:pgfmath:overflow Dimension too large: 20000. Input was: 20000pt",
      "Error:pgfmath:overflow Dimension too large: 16384.99998",
      "Error:expected:<dimen> Dimension too large.",
    ],
    &[
      (
        "p",
        "p1.1",
        r#"<p xml:id="p1.1">[16383.99998] [16383.99998]</p>"#,
      ),
      (
        "p",
        "p2.1",
        r#"<p xml:id="p2.1">[6383.99998] [16383.99998]</p>"#,
      ),
      (
        "p",
        "p3.1",
        r#"<p xml:id="p3.1">[<Math mode="inline" tex="16{,}384" text="16384" xml:id="p3.m1"><XMath xml:id="p3.m1.1"><XMTok meaning="16384" role="NUMBER">16,384</XMTok></XMath></Math>][<Math mode="inline" tex="16{,}384" text="16384" xml:id="p3.m2"><XMath xml:id="p3.m2.1"><XMTok meaning="16384" role="NUMBER">16,384</XMTok></XMath></Math>] [<Math mode="inline" tex="-20{,}000" text="- 20000" xml:id="p3.m3"><XMath xml:id="p3.m3.1"><XMApp xml:id="p3.m3.1.1"><XMTok meaning="minus" role="ADDOP">-</XMTok><XMTok meaning="20000" role="NUMBER">20,000</XMTok></XMApp></XMath></Math>]</p>"#,
      ),
    ],
  ),
  // --- bibunits' `\putbib` reads `\@startbibunitorrelax`, undefined before the first unit (bibunits.sty:251-256,
  // 324-325): an Error by rule (3), the cite dangling (revBU1b PE1); a unit's `plain` sorts no citation (GA3) ---
  (
    "\\putbib outside every unit (repro index-bib/bibunits_chapterbib/bibunits_putbib_outside_every_unit_errs)",
    "pdflatex 1 `!` (Undefined control sequence), \"Main [?]\"; Perl 0 errors 0 warnings",
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/bibunits_chapterbib/bibunits_putbib_outside_every_unit_errs.tex"
    ),
    &[("refs.bib", REFS)],
    (1, 0),
    &[
      "Error:undefined:\\@startbibunitorrelax bibunits' \\putbib outside every unit: TeX stops on the undefined \
       \\@startbibunitorrelax",
    ],
    &[
      (
        "para",
        "p1",
        r#"<para xml:id="p1"><p xml:id="p1.1">Main <cite class="ltx_citemacro_cite">[<bibref bibrefs="alpha" separator="," yyseparator=","/>]</cite>.</p></para>"#,
      ),
      (
        "para",
        "p3",
        r#"<para xml:id="p3"><p xml:id="p3.1">Two <cite class="ltx_citemacro_cite">[<bibref bibrefs="beta" inlist="bu2" separator="," yyseparator=","/>]</cite>.</p></para>"#,
      ),
    ],
  ),
  (
    "\\putbib in a unit and after it (`\\relax` from the unit's start on)",
    "pdflatex 0 `!`, \"One [?]. After the unit.\"; Perl 0 errors 0 warnings",
    "\\documentclass{article}\n\\usepackage{bibunits}\n\\begin{document}\n\\begin{bibunit}[plain]\nOne \\cite{alpha}.\n\
     \\putbib[refs]\n\\end{bibunit}\nAfter the unit.\n\\putbib[refs]\n\\end{document}\n",
    &[("refs.bib", REFS)],
    (0, 0),
    &[],
    &[
      (
        "para",
        "p1",
        r#"<para xml:id="p1"><p xml:id="p1.1">One <cite class="ltx_citemacro_cite">[<bibref bibrefs="alpha" inlist="bu1" separator="," yyseparator=","/>]</cite>.</p></para>"#,
      ),
      (
        "bibliography",
        "biba",
        r#"<bibliography citestyle="numbers" files="refs" inlist="toc" lists="bu1" xml:id="biba"><title>References</title></bibliography>"#,
      ),
    ],
  ),
  (
    "\\putbib before the first \\section unit, then in it (`\\bibliographyunit[\\section]`, the `\\@bibunit` start)",
    "pdflatex 1 `!` (Undefined control sequence), at the first \\putbib; Perl 0 errors 0 warnings",
    "\\documentclass{article}\n\\usepackage{bibunits}\n\\begin{document}\n\\bibliographyunit[\\section]\nBefore \
     \\cite{alpha}.\n\\putbib[refs]\n\\section{One}\nOne \\cite{beta}.\n\\putbib[refs]\n\\end{document}\n",
    &[("refs.bib", REFS)],
    (1, 0),
    &[
      "Error:undefined:\\@startbibunitorrelax bibunits' \\putbib outside every unit: TeX stops on the undefined \
       \\@startbibunitorrelax",
    ],
    &[(
      "para",
      "S1.p1",
      r#"<para xml:id="S1.p1"><p xml:id="S1.p1.1">One <cite class="ltx_citemacro_cite">[<bibref bibrefs="beta" inlist="bu1" separator="," yyseparator=","/>]</cite>.</p></para>"#,
    )],
  ),
  // --- pgfmath: calc's names, which pgf `\let`s for a parse (pgfmathparser.code.tex:124-130) after its edef expanded
  // the argument (:54), and TL 2025's pgf errs on: a Warning per parse, calc's value kept (OD #1007, DG 2026-12-20,
  // 1411.2639); a user's `\ratio` is a safe twin in `batchdtl1_pgfmath_rows` (pgfmath_expands_before_calc_lets) ---
  (
    "pgfmath calc names (repro graphics-tikz/pgfmath_calc_names_err)",
    "pdflatex each paragraph alone [0][0] (9 `!`), [0.0pt] (4), [0][0] (9); Perl 0 errors 0 warnings, [10.56][21.12] \
     [10.56pt] [6.0][5.0]",
    include_str!("../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_calc_names_err.tex"),
    &[],
    (0, 5),
    &[
      CALC_WIDTHOF,
      CALC_WIDTHOF,
      CALC_WIDTHOF,
      "Warning:unexpected:\\maxof pgf's parser (TL 2025) rejects calc's `\\maxof'; calc's value is used, as pgf before 3.0.1 computed it",
      "Warning:unexpected:\\real pgf's parser (TL 2025) rejects calc's `\\real'; calc's value is used, as pgf before 3.0.1 computed it",
    ],
    &[
      ("p", "p1.1", r#"<p xml:id="p1.1">[21.1112][21.1112]</p>"#),
      ("p", "p2.1", r#"<p xml:id="p2.1">[21.1112pt]</p>"#),
      ("p", "p3.1", r#"<p xml:id="p3.1">[6.0][5.0]</p>"#),
    ],
  ),
  (
    "pgfmath calc name without calc: undefined, then the Warning and calc's value (repro \
     graphics-tikz/pgfmath_calc_names_without_calc_err)",
    "pdflatex 4 `!` (2 Undefined control sequence, 2 Unknown function), [0] [0]; Perl 0 errors 0 warnings, [10.56] [10.56]",
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_calc_names_without_calc_err.tex"
    ),
    &[],
    (1, 2),
    &[
      "Error:undefined:\\widthof The token T_CS[\\widthof] is not defined.",
      CALC_WIDTHOF,
      CALC_WIDTHOF,
    ],
    &[
      ("p", "p1.1", r#"<p xml:id="p1.1">[21.1112]</p>"#),
      ("p", "p2.1", r#"<p xml:id="p2.1">[21.1112]</p>"#),
    ],
  ),
  (
    "pgfmath's own width() and max() beside calc's \\widthof in \\setlength",
    "pdflatex 0 `!`, [21.1112][6.0] [21.1112pt]; Perl 0 errors, 1 warning (calc's `\\widthof` in \\setlength)",
    "\\documentclass{article}\n\\usepackage{calc}\n\\usepackage{pgf}\n\\newdimen\\mydim\n\\begin{document}\n\
     \\pgfmathparse{2*width(\"xx\")}[\\pgfmathresult]\\pgfmathsetmacro\\g{max(1,3)*2}[\\g]\n\n\
     \\setlength\\mydim{\\widthof{xx}*2}[\\the\\mydim]\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[
      ("p", "p1.1", r#"<p xml:id="p1.1">[21.1112][6.0]</p>"#),
      ("p", "p2.1", r#"<p xml:id="p2.1">[21.1112pt]</p>"#),
    ],
  ),
  // --- SBX2: frontmatter pieces cut whole (`content::Field::whole`; a table's line, `Field::past_open_environment`), a replaced author never digested
  // (`reading::superseded`), float.sty's `float@type` counter. A row's element by `xml:id`, an attribute, or "" the
  // first of its tag ---
  (
    "a `$^n$` list in `\\thanks` ending in `\\textbf{…}` (repro sectioning-frontmatter/thanks_mark_list_last_entry_ends_in_a_braced_command)",
    "pdflatex 0 `!`; Perl 0 errors 0 warnings",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/thanks_mark_list_last_entry_ends_in_a_braced_command.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("document", "", SBX2_THANKS_BOLD)],
  ),
  (
    "a group in `\\thanks` holding two `$^n$` entries (repro sectioning-frontmatter/thanks_mark_list_group_holds_two_entries)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/thanks_mark_list_group_holds_two_entries.tex"
    ),
    &[],
    (0, 1),
    &[
      "Warning:unexpected:frontmatter Frontmatter content check: 1 words the author blocks print are missing from the \
       placed frontmatter: and.",
    ],
    &[("document", "", SBX2_THANKS_GROUP)],
  ),
  (
    "a `\\newtcbox` command in `\\author` takes its argument (repro sectioning-frontmatter/author_box_command_takes_its_argument)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/author_box_command_takes_its_argument.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[
      (
        "ref",
        "href=\"https://a.org/\"",
        r##"<ref class="ltx_href" color="#000000" href="https://a.org/">Website</ref>"##,
      ),
      (
        "ref",
        "href=\"https://b.org/\"",
        r##"<ref class="ltx_href" color="#000000" href="https://b.org/">Code</ref>"##,
      ),
    ],
  ),
  (
    "a `$^n$` list in `\\thanks` as a table's lines: each piece its line (revSBX2 B1) (repro sectioning-frontmatter/thanks_mark_list_in_a_tabular_one_line_each)",
    "pdflatex 0 `!`; Perl not run",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/thanks_mark_list_in_a_tabular_one_line_each.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("document", "", SBX2_THANKS_TABLE)],
  ),
  (
    "the table's opening frame covers an `@{}` column spec (repro sectioning-frontmatter/thanks_mark_list_in_a_tabular_column_spec_at)",
    "pdflatex 0 `!`; Perl not run",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/thanks_mark_list_in_a_tabular_column_spec_at.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("document", "", SBX2_THANKS_TABLE)],
  ),
  (
    "both entries on one table line: the last piece ends before `\\end{tabular}` (repro sectioning-frontmatter/thanks_mark_list_in_a_tabular_one_line)",
    "pdflatex 0 `!`; Perl not run",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/thanks_mark_list_in_a_tabular_one_line.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("document", "", SBX2_THANKS_TABLE)],
  ),
  (
    "a piece holding the table's `\\end` and text after it: the counted text path (repro sectioning-frontmatter/thanks_mark_list_in_a_tabular_text_after)",
    "pdflatex 0 `!`; Perl not run",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/thanks_mark_list_in_a_tabular_text_after.tex"
    ),
    &[],
    (0, 1),
    &[
      "Warning:unexpected:frontmatter The frontmatter emitter writes \"Univ B more\" as its plain text, its markup lost: \
       span letters differ",
    ],
    &[("document", "", SBX2_THANKS_TABLE_MORE)],
  ),
  (
    "a replaced `\\author` with undefined `\\name`, `\\email` (repro sectioning-frontmatter/author_replaced_template_never_digested)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/author_replaced_template_never_digested.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("document", "", SBX2_ANN_UNIV_A)],
  ),
  (
    "llncs: a template `\\author` of `\\IEEEauthorblockN`s replaced (2605.25890)",
    "pdflatex 0 `!`; Perl 0 errors",
    "\\documentclass{llncs}\n\\title{T}\n\\author{\\IEEEauthorblockN{}\\IEEEauthorblockA{\\textit{Amazon}\\\\ a@b.com} \
     \\and \\IEEEauthorblockN{}\\IEEEauthorblockA{\\textit{UW}\\\\ c@d.edu}}\n\\author{Ann Lee\\inst{1} \\and Bob \
     Roe\\inst{2}}\n\\institute{Amazon \\and UW}\n\\begin{document}\n\\maketitle\nHi.\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("document", "", SBX2_LLNCS)],
  ),
  (
    "the replacing `\\author`'s own undefined `\\foo` still errs",
    "pdflatex 1 `!` (Undefined control sequence); Perl 1 error (undefined:\\foo)",
    "\\documentclass{article}\n\\title{T}\n\\author{\\name Ann Lee \\email a@b.edu}\n\\author{Ann Lee \\\\ Univ A \
     \\foo}\n\\begin{document}\n\\maketitle\nHi.\n\\end{document}\n",
    &[],
    (1, 0),
    &["Error:undefined:\\foo The token T_CS[\\foo] is not defined."],
    &[("document", "", SBX2_ANN_UNIV_A)],
  ),
  (
    "float.sty's `\\c@float@type` read by a document (repro package-bindings/float_type_counter)",
    "pdflatex 0 `!`, \"Type 8.\"; Perl 3 errors (undefined:\\c@float@type, \\the\\c@float@type, \\thefloat@type)",
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/float_type_counter.tex"),
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", r#"<p xml:id="p1.1">Type 8.</p>"#)],
  ),
  // --- apacite's cite forms (upstream brucemiller/LaTeXML#711): the full ones and `\citeauthorNP`, `\shortciteauthorA`
  // are defined in classic mode (safe side); `\fullciteauthorNP`, which apacite.sty only names in its mask lists, and
  // the classic forms under `natbibapa` stay undefined ---
  (
    "apacite full cites (repro package-bindings/apacite_full_cites)",
    "pdflatex 0 `!`; Perl 9 errors (no apacite binding: every cite undefined)",
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/apacite_full_cites.tex"),
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", APACITE_FULL)],
  ),
  (
    "apacite `\\fullciteauthorNP` (repro package-bindings/apacite_fullciteauthorNP_is_undefined)",
    "pdflatex 1 `!` (Undefined control sequence); Perl 1 error (undefined:\\fullciteauthorNP)",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/apacite_fullciteauthorNP_is_undefined.tex"
    ),
    &[],
    (1, 0),
    &["Error:undefined:\\fullciteauthorNP The token T_CS[\\fullciteauthorNP] is not defined."],
    &[(
      "p",
      "p1.1",
      r#"<p xml:id="p1.1">A <ERROR class="undefined" xml:id="p1.1.1">\fullciteauthorNP</ERROR>a.</p>"#,
    )],
  ),
  (
    "apacite[natbibapa] full cites (repro package-bindings/apacite_natbibapa_full_cites_are_undefined)",
    "pdflatex 3 `!` (Undefined control sequence: classic mode only, apacite.sty:258-584); Perl 5 errors (these \
     three, \\BBA, \\BOthers)",
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/apacite_natbibapa_full_cites_are_undefined.tex"
    ),
    &[],
    (3, 0),
    &[
      "Error:undefined:\\fullcite The token T_CS[\\fullcite] is not defined.",
      "Error:undefined:\\fullciteA The token T_CS[\\fullciteA] is not defined.",
      "Error:undefined:\\citeauthorNP The token T_CS[\\citeauthorNP] is not defined.",
    ],
    &[("p", "p1.1", APACITE_NATBIBAPA)],
  ),
  // --- latex.ltx's `\@preamblecmds` (QA90, OD #226): in the body each listed command is `\@notprerr`, Perl's loaders
  // Error and then load (DG ruling (b), 2026-11-15) ---
  (
    "preamble-only commands in the body (repro loader/preamble_only_commands_in_the_body)",
    "pdflatex 7 `!` (4 Can be used only in preamble, 3 Undefined control sequence); Perl 2 errors \
     (unexpected:\\usepackage, \\documentclass)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/preamble_only_commands_in_the_body.tex"
    ),
    &[],
    (5, 0),
    &[NOTPRERR, NOTPRERR, NOTPRERR, NOTPRERR, QMARK],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">Before.\n<ERROR class=\"undefined\" xml:id=\"p1.1.1\">\\qmark</ERROR>OT1Q\nAfter <ERROR \
       class=\"undefined\" xml:id=\"p1.1.2\">\\qmark</ERROR> .</p>",
    )],
  ),
  (
    "a preamble-only command is \\@notprerr (repro loader/preamble_only_command_is_notprerr; TL manual ltnews)",
    "pdflatex 0 `!`, \"preamble-only: yes yes\"; Perl 0 errors, \"no no\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/preamble_only_command_is_notprerr.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">preamble-only: yes yes</p>")],
  ),
  (
    "a document's \\@onlypreamble macro (repro loader/document_onlypreamble_macro_in_the_body)",
    "pdflatex 1 `!` (Can be used only in preamble), \"Text .\"; Perl 0 errors, \"Text M.\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/document_onlypreamble_macro_in_the_body.tex"
    ),
    &[],
    (1, 0),
    &[NOTPRERR],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">Text .</p>")],
  ),
  (
    "a body \\includeonly (repro loader/includeonly_in_the_body)",
    "pdflatex 1 `!` (Can be used only in preamble), \"Main. ca Chapter A text. Chapter B text.\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/includeonly_in_the_body/includeonly_in_the_body.tex"
    ),
    &[
      (
        "ca.tex",
        include_str!("../../../tools/perfect_kernel/repros/loader/includeonly_in_the_body/ca.tex"),
      ),
      (
        "cb.tex",
        include_str!("../../../tools/perfect_kernel/repros/loader/includeonly_in_the_body/cb.tex"),
      ),
    ],
    (1, 0),
    &[NOTPRERR],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">Main.\nca\nChapter A text.\n\nChapter B text.</p>",
    )],
  ),
  (
    "a package read in the body (repro loader/body_package_reads_preamble_commands)",
    "pdflatex 2 `!` (Can be used only in preamble: \\usepackage; Undefined control sequence), \"rawopt Opt: . After: \
     yes yes.\"; Perl 1 error (unexpected:\\usepackage)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/body_package_reads_preamble_commands/body_package_reads_preamble_commands.tex"
    ),
    &[(
      "rawopt.sty",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/body_package_reads_preamble_commands/rawopt.sty"
      ),
    )],
    (1, 0),
    &[NOTPRERR],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">Opt: x-end. After: yes yes.</p>",
    )],
  ),
  (
    "a locked preamble-only command redefined in the body (repro \
     loader/locked_preamble_command_redefined_in_the_body; 2606.22730, red on CUT999: 2 errors, \"y 10.1/x\")",
    "pdflatex 1 `!` (Can be used only in preamble), \"x 10.1/a y doi: 10.1/x\"; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/locked_preamble_command_redefined_in_the_body.tex"
    ),
    &[
      (
        "imsart.cls",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/imsart.cls"
        ),
      ),
      (
        "imsart.sty",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/imsart.sty"
        ),
      ),
    ],
    (1, 0),
    &[NOTPRERR],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">x 10.1/a\n\ny doi: <ref class=\"ltx_nolink ltx_Url\" href=\"10.1/x\">10.1/x</ref></p>",
    )],
  ),
  (
    "a body load after the body redefined a preamble-only command (repro \
     loader/locked_preamble_command_redefined_in_the_body/locked_preamble_command_survives_a_body_load; red on CUT999: \
     2 errors, \"y 10.1/x loaded\")",
    "pdflatex 2 `!` (Can be used only in preamble: \\usepackage; Undefined control sequence), \"x lockpkg y doi: \
     10.1/x\"; Perl 1 error (unexpected:\\usepackage)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/locked_preamble_command_survives_a_body_load.tex"
    ),
    &[
      (
        "imsart.cls",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/imsart.cls"
        ),
      ),
      (
        "imsart.sty",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/imsart.sty"
        ),
      ),
      (
        "lockpkg.sty",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/lockpkg.sty"
        ),
      ),
    ],
    (1, 0),
    &[NOTPRERR],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">x\n\ny doi: <ref class=\"ltx_nolink ltx_Url\" href=\"10.1/x\">10.1/x</ref> loaded</p>",
    )],
  ),
  (
    "a binding's lock round-trips through a body load (repro \
     loader/locked_preamble_command_redefined_in_the_body/locked_preamble_command_round_trip_through_a_body_load; red \
     on CUT999: 5 errors, \"c w d v\")",
    "pdflatex 5 `!` (Can be used only in preamble: 3 \\usepackage; Undefined control sequence: \\savedoi, \\foo), \"a \
     doipkg savedoipkg b in-epkg c D:w doipkg d D:v\"; Perl 3 errors (unexpected:\\usepackage, --includestyles)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/locked_preamble_command_round_trip_through_a_body_load.tex"
    ),
    &[
      (
        "imsart.cls",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/imsart.cls"
        ),
      ),
      (
        "imsart.sty",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/imsart.sty"
        ),
      ),
      (
        "doipkg.sty",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/doipkg.sty"
        ),
      ),
      (
        "savedoipkg.sty",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/locked_preamble_command_redefined_in_the_body/savedoipkg.sty"
        ),
      ),
    ],
    (3, 0),
    &[NOTPRERR, NOTPRERR, NOTPRERR],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">a\nb <ref href=\"https://doi.org/in-epkg\">in-epkg</ref> FOO\nc D:w\nd D:v</p>",
    )],
  ),
  (
    "a standalone sub-file's preamble is skipped, latex.ltx's preamble commands closed after it (repro \
     loader/standalone_preamble; issue 1251)",
    "pdflatex 0 `!` (standalone.sty skips the preamble), \"Main. Sub text. After yes yes.\"; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/standalone_preamble/standalone_preamble_reads_preamble_commands.tex"
    ),
    &[(
      "sab.tex",
      include_str!("../../../tools/perfect_kernel/repros/loader/standalone_preamble/sab.tex"),
    )],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">Main.\n\n\n\nSub text.\n\n\nAfter yes yes.</p>",
    )],
  ),
  (
    "a standalone sub-file with no \\begin{document} is gobbled whole, an Error (repro \
     loader/standalone_subfile_without_begin_document; revREGCDE2 C, red on aef337b2747: \"After no no.\"; issue \
     1251, red on MAINDEC09c: 0 errors, \"Sub text.\")",
    "pdflatex 1 `!` (File ended while scanning use of \\sa@gobble), \"Main. After yes yes.\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/standalone_subfile_without_begin_document/standalone_subfile_without_begin_document.tex"
    ),
    &[(
      "sac.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/standalone_subfile_without_begin_document/sac.tex"
      ),
    )],
    (1, 0),
    &[SA_GOBBLE_EOF],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">Main. After yes yes.</p>")],
  ),
  (
    "a second \\begin{document} (repro loader/second_begin_document_is_preamble_only)",
    "pdflatex 1 `!` (Can be used only in preamble); Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/second_begin_document_is_preamble_only.tex"
    ),
    &[],
    (1, 0),
    &[NOTPRERR],
    &[(
      "para",
      "p1",
      "<para xml:id=\"p1\"><p xml:id=\"p1.1\">First.</p><p xml:id=\"p1.2\">Second.</p></para>",
    )],
  ),
  (
    "under an unknown class (repro loader/preamble_only_commands_under_an_unknown_class)",
    "pdflatex stops at the missing class; with one present 2 `!` (Can be used only in preamble), \"More []\"; \
     Perl 1 error (unexpected:\\usepackage)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/preamble_only_commands_under_an_unknown_class.tex"
    ),
    &[],
    (2, 1),
    &[NOTPRERR, NOTPRERR],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">Body.\nMore [].</p>")],
  ),
  (
    "under an unknown class, in the preamble",
    "pdflatex stops at the missing class; with one present 0 `!`; Perl 0 errors",
    "\\documentclass{nosuchclass}\n\\usepackage{xspace}\n\\listfiles\n\\begin{document}\nBody\\xspace.\n\\end{document}\n",
    &[],
    (0, 1),
    &[],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">Body.</p>")],
  ),
  (
    "a body package's \\@onlypreamble (repro loader/body_package_onlypreamble)",
    "pdflatex 1 `!` (Can be used only in preamble), \"A:DOC. B:DOC.\"; Perl 1 error (unexpected:\\usepackage), \
     \"A:PRE. B:PRE.\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/body_package_onlypreamble/body_package_onlypreamble_keeps_the_list_closed.tex"
    ),
    &[(
      "onlyp.sty",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/body_package_onlypreamble/onlyp.sty"
      ),
    )],
    (1, 0),
    &[NOTPRERR],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">A:DOC.\nB:DOC.</p>")],
  ),
  (
    "a subfile's preamble (repro loader/subfile_preamble)",
    "pdflatex 0 `!` (subfiles.sty skips the preamble), \"Main. Sub text. End: yes.\"; Perl 1 error \
     (unexpected:\\usepackage)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/subfile_preamble/subfile_preamble_runs_as_a_preamble.tex"
    ),
    &[(
      "sub.tex",
      include_str!("../../../tools/perfect_kernel/repros/loader/subfile_preamble/sub.tex"),
    )],
    (0, 0),
    &[],
    &[(
      "para",
      "p1",
      "<para xml:id=\"p1\"><p xml:id=\"p1.1\">Main.</p><p xml:id=\"p1.2\">Sub text.\nEnd: yes.</p></para>",
    )],
  ),
  (
    "a subfile with no \\begin{document} (repro loader/subfile_without_begin_document; red on aef337b2747: \"End: no.\")",
    "pdflatex 1 `!` (File ended while scanning use of \\documentclass), \"Main. End: yes.\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/subfile_without_begin_document/subfile_without_begin_document.tex"
    ),
    &[(
      "subc.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/subfile_without_begin_document/subc.tex"
      ),
    )],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">Main.\nSub text.\n\nEnd: yes.</p>",
    )],
  ),
  (
    "preamble-only commands in the preamble (repro loader/preamble_only_commands_in_the_preamble)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/preamble_only_commands_in_the_preamble.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">After Q  done.</p>")],
  ),
  (
    "a negative argument count (repro macro-state/newcommand_negative_argument_count; red on 9fa31b9a7ad: \
     Fatal:oom:alloc_failed)",
    "pdflatex 4 `!` (You already have nine parameters, then a runaway); Perl 0 errors, \"A[x] B\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/newcommand_negative_argument_count.tex"
    ),
    &[],
    (1, 0),
    &[NINE_M1],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">A[x] B</p>")],
  ),
  (
    "an argument count above nine (repro macro-state/newcommand_argument_count_above_nine; red on 9fa31b9a7ad: \
     0 errors, ten arguments)",
    "pdflatex 4 `!` (You already have nine parameters, then a runaway); Perl 0 errors, \"A[(ai)] B\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/newcommand_argument_count_above_nine.tex"
    ),
    &[],
    (1, 0),
    &["Error:misdefined:[10] You already have nine parameters"],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">A[(ai)j] B</p>")],
  ),
  (
    "nine arguments, with and without an optional one (repro macro-state/newcommand_nine_arguments)",
    "pdflatex 0 `!`; Perl 0 errors",
    include_str!("../../../tools/perfect_kernel/repros/macro-state/newcommand_nine_arguments.tex"),
    &[],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">A[(ai)] B[(oi)] C[(pi)]</p>",
    )],
  ),
  (
    "every declarator's argument count at [-1] (repro macro-state/argument_count_out_of_range_every_declarator; red \
     on 9fa31b9a7ad: Fatal:oom:alloc_failed)",
    "pdflatex 18 `!` (one You already have nine parameters per declarator, mathtools's two); Perl 0 errors, \
     \"A[abcdeFghl] B[(i)z] C[k]\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/argument_count_out_of_range_every_declarator.tex"
    ),
    &[],
    (13, 0),
    EVERY_DECLARATOR_AT_MINUS_ONE,
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">A[abcdeFghl] B[<Math mode=\"inline\" tex=\"(i)\" text=\"i\" xml:id=\"p1.m1\"><XMath \
       xml:id=\"p1.m1.2\"><XMDual xml:id=\"p1.m1.2.1\"><XMRef idref=\"p1.m1.1\" xml:id=\"p1.m1.2.1.1\"/><XMWrap \
       xml:id=\"p1.m1.2.1.2\"><XMTok role=\"OPEN\" stretchy=\"false\">(</XMTok><XMTok font=\"italic\" \
       role=\"UNKNOWN\" xml:id=\"p1.m1.1\">i</XMTok><XMTok role=\"CLOSE\" stretchy=\"false\">)</XMTok></XMWrap>\
       </XMDual></XMath></Math>]\nC[<tabular vattach=\"middle\" xml:id=\"p1.1.1\"><tbody><tr \
       xml:id=\"p1.1.1.1\"><td align=\"center\" xml:id=\"p1.1.1.1.1\">k</td></tr></tbody></tabular>]</p>",
    )],
  ),
  // --- A delimited argument run off the TRUE end of input: Perl's put-back (DG 2026-11-26, EOFPUTBACK). Perl errs ---
  (
    "Until: miss at the true end (repro expansion-primitives/until_true_end_puts_back)",
    "pdflatex 2 `!` (File ended while scanning use of \\x; Emergency stop), no PDF; Perl 1 error (Missing argument \
     Until:\\stop), \"before []after\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/until_true_end_puts_back.tex"
    ),
    &[],
    (1, 0),
    &[UNTIL_STOP],
    &[("p", "p1.1", r#"<p xml:id="p1.1">before []after</p>"#)],
  ),
  (
    "Until: miss at the true end, the call inside a group (repro \
     expansion-primitives/until_true_end_puts_back_in_a_group)",
    "pdflatex 2 `!` (File ended while scanning use of \\x; Emergency stop), no PDF; Perl 1 error (Missing argument \
     Until:\\stop), \"before <bold>[]after</bold> more\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/until_true_end_puts_back_in_a_group.tex"
    ),
    &[],
    (1, 0),
    &[UNTIL_STOP],
    &[(
      "p",
      "p1.1",
      r#"<p xml:id="p1.1">before <text font="bold" xml:id="p1.1.1">[]after</text> more</p>"#,
    )],
  ),
  (
    "Until: miss at the true end, the put-back read by the next delimiter (repro \
     expansion-primitives/until_eof_fatal)",
    "pdflatex 1 `!` (File ended while scanning use of \\grab); Perl 1 error (Missing argument Until:,), \"[]\"",
    include_str!("../../../tools/perfect_kernel/repros/expansion-primitives/until_eof_fatal.tex"),
    &[],
    (1, 0),
    &["Error:expected:Until: Missing argument Until:, at end of input"],
    &[("p", "p1.1", r#"<p xml:id="p1.1">[]</p>"#)],
  ),
  (
    "Until: miss at the true end, a `\\long` macro across paragraphs (repro \
     parameter-conditional/delimited_argument_at_end_of_input_keeps_the_text_before; the Mouth:EoF shape of the \
     CorTeX Fatals hep-th9308151, 1911.06585, astro-ph0012068, math-ph0012031, a Fatal before EOFPUTBACK)",
    "pdflatex 2 `!` (File ended while scanning use of \\grab; Emergency stop), no PDF; Perl 1 error, the three \
     paragraphs",
    include_str!(
      "../../../tools/perfect_kernel/repros/parameter-conditional/delimited_argument_at_end_of_input_keeps_the_text_before.tex"
    ),
    &[],
    (1, 0),
    &[UNTIL_STOP],
    &[
      (
        "para",
        "p2",
        r#"<para xml:id="p2"><p xml:id="p2.1">Before []after.</p></para>"#,
      ),
      (
        "para",
        "p3",
        r#"<para xml:id="p3"><p xml:id="p3.1">Second paragraph.</p></para>"#,
      ),
    ],
  ),
  // --- the same delimited calls, safe side: the delimiter comes, pdflatex clean ---
  (
    "Until: delimiter found, in a group too (repro expansion-primitives/until_true_end_safe)",
    "pdflatex 0 `!`, \"before [after] more [in] end\"; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/until_true_end_safe.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      r#"<p xml:id="p1.1">before [after] more <text font="bold" xml:id="p1.1.1">[in]</text> end</p>"#,
    )],
  ),
  // --- every required reader that runs out at the true end errs as Perl's (Parameter.pm:93-97; EOFPUTBACK fix 1) ---
  (
    "`{}` misses at the true end, a self-recursive scanner's re-request abandoned (repro \
     expansion-primitives/undelimited_true_end_recursive_scanner; pgf's `\\pgfutil@switch@@` shape; EOFRUNAWAY)",
    "pdflatex 3 `!` (File ended while scanning use of \\swend; Emergency stop), no PDF; Perl 101 errors (99 \
     \"Missing argument {}\", 1 Until:\\mark, 1 Until:\\stop) and Fatal:too_many_errors:100",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/undelimited_true_end_recursive_scanner.tex"
    ),
    &[],
    (4, 0),
    &[
      r"Error:expected:Until: Missing argument Until:\mark at end of input",
      r"Error:expected:Until: Missing argument Until:\stop at end of input",
      "Error:expected:{} Missing argument {} at end of input",
      r"Error:expected:\par File ended while scanning use of \sw",
    ],
    &[("p", "p1.1", r#"<p xml:id="p1.1">before d</p>"#)],
  ),
  (
    "a primitive's `Token` missed at the true end (repro expansion-primitives/token_true_end_single_miss)",
    "pdflatex 2 `!` (*** job aborted, no legal \\end found; Emergency stop), no PDF; Perl 1 error \"Missing \
     argument Token\", \"before after \"",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/token_true_end_single_miss.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:Token Missing argument Token at end of input"],
    &[("p", "p1.1", r#"<p xml:id="p1.1">before after </p>"#)],
  ),
  // --- the readers built on `read_arg` that run out at the true end: `gullet::read_required_arg` (TRUEENDREADERS) ---
  (
    "`Semiverbatim` (`\\label`) missed at the true end (repro expansion-primitives/required_reader_true_end_errs)",
    "pdflatex 3 `!` (File ended while scanning use of \\label; Emergency stop), no PDF; Perl 7 errors, the first \
     \"Missing argument Semiverbatim\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/required_reader_true_end_errs.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:Semiverbatim Missing argument Semiverbatim at end of input"],
    &[("p", "p1.1", "<p xml:id=\"p1.1\">before text\n</p>")],
  ),
  (
    "`Undigested` (`\\section`'s title) missed at the true end (repro \
     expansion-primitives/undigested_reader_true_end_errs)",
    "pdflatex 2 `!` (Emergency stop, no legal \\end found), no PDF; Perl 1 error \"Missing argument Undigested\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/undigested_reader_true_end_errs.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:Undigested Missing argument Undigested at end of input"],
    &[
      ("p", "p1.1", r#"<p xml:id="p1.1">before text</p>"#),
      ("title", "", r#"<title><tag close=" ">1</tag></title>"#),
    ],
  ),
  (
    "`HBoxArgContents` (`\\mbox`) missed at the true end (repro expansion-primitives/box_reader_true_end_errs)",
    "pdflatex 3 `!` (File ended while scanning use of \\mbox; Emergency stop), no PDF; Perl 1 error \"Missing \
     argument {}\"",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/box_reader_true_end_errs.tex"
    ),
    &[],
    (1, 0),
    &["Error:expected:HBoxArgContents Missing argument HBoxArgContents at end of input"],
    &[(
      "p",
      "p1.1",
      "<p xml:id=\"p1.1\">before text\n<text xml:id=\"p1.1.1\"/></p>",
    )],
  ),
  // --- the same `{}` and `Token` readers, safe side: every argument present, pdflatex clean ---
  (
    "`{}` and `Token` arguments present (repro expansion-primitives/undelimited_and_token_arguments_present_safe)",
    "pdflatex 0 `!`, \"before [abcd] x after\"; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/undelimited_and_token_arguments_present_safe.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", r#"<p xml:id="p1.1">before [abcd] x after</p>"#)],
  ),
  (
    "`Semiverbatim`, `Undigested`, `HBoxArgContents`, `SanitizedVerbatim` arguments present (repro \
     expansion-primitives/required_readers_arguments_present_safe)",
    "pdflatex 0 `!`, \"before text ?? [?] box\", section 1 \"Sec\"; Perl 0 errors",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/required_readers_arguments_present_safe.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[
      (
        "p",
        "p1.1",
        r#"<p xml:id="p1.1">before text  <ref labelref="LABEL:a"/> <cite class="ltx_citemacro_cite">[<bibref bibrefs="x" separator="," yyseparator=","/>]</cite> <text xml:id="p1.1.1">box</text></p>"#,
      ),
      ("title", "", r#"<title><tag close=" ">1</tag>Sec</title>"#),
    ],
  ),
  (
    "`\\label` and `\\mbox` ending an index phrase, an isolated mouth's end: quiet (repro \
     expansion-primitives/required_readers_isolated_end_safe)",
    "pdflatex 0 `!` (the phrase is only written to the .idx), \"before text more\"; Perl 2 errors (\"Missing \
     argument Semiverbatim\", \"Missing argument {}\") TeX does not raise",
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/required_readers_isolated_end_safe.tex"
    ),
    &[],
    (0, 0),
    &[],
    &[(
      "p",
      "p1.1",
      r#"<p xml:id="p1.1">before <indexmark><indexphrase key="a">a</indexphrase></indexmark> text <indexmark><indexphrase key="b">b<text xml:id="p1.1.1"/></indexphrase></indexmark> more</p>"#,
    )],
  ),
  // --- an alignment open at the end of input: its last cell's dropped text is counted (EOFPUTBACK fix 2; the drop
  // itself stays RED, so the pinned cell `p1.1.1.2.2` is empty) ---
  (
    "an alignment open at the end of input drops its last cell, counted (RED \
     alignment-bindings/alignment_open_at_end_of_input_drops_its_text_red)",
    "pdflatex 2 `!` (*** job aborted, no legal \\end found; Emergency stop), no PDF; Perl drops the text too \
     (with `\\end{document}`: 4 errors + 1 warning)",
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/alignment_open_at_end_of_input_drops_its_text_red.tex"
    ),
    &[],
    (1, 1),
    &[
      r"Error:unexpected:\@@tabular Attempt to end mode restricted_horizontal",
      "Warning:unexpected:alignment An alignment still open at the end of input drops its last cell's text, 5 \
       word(s): d after one after two",
    ],
    &[(
      "tr",
      "p1.1.1.2",
      r#"<tr xml:id="p1.1.1.2"><td align="center" xml:id="p1.1.1.2.1">c</td><td xml:id="p1.1.1.2.2"/></tr>"#,
    )],
  ),
  // --- under `\documentstyle` a redefinition of a defined command (OD #1319): one whose body would expand into the
  // command is dropped with a Warning (only TeX errs, Perl loops; the recovery, the command kept, is LaTeX's) ---
  (
    "2.09 compatibility: \\newcommand{\\mathbb} through amsfonts' \\Bbb, dropped (LOOP423C1)",
    "pdflatex 1 `!` (Command \\mathbb already defined), a blackboard R; Perl loops in \\mathbb to the Fatal",
    "\\documentstyle[amsfonts]{article}\n\\newcommand{\\mathbb}[1]{\\Bbb{#1}}\n\\begin{document}\n$\\mathbb{R}$\n\
     \\end{document}\n",
    &[],
    (0, 1),
    &[
      r"Warning:ignore:\mathbb Ignoring redefinition (\newcommand) of \mathbb: through \Bbb it would expand into itself",
    ],
    &[(
      "XMTok",
      "font=\"blackboard\"",
      r#"<XMTok font="blackboard" role="UNKNOWN">R</XMTok>"#,
    )],
  ),
  (
    "2.09 compatibility: \\newcommand{\\fod} that does not loop replaces it, quiet (Perl's bypass; LOOP423C1)",
    "pdflatex 1 `!` (Command \\fod already defined), \"d4\"; Perl replaces it, \"dy\"",
    "\\documentstyle{article}\n\\def\\fod{4}\n\\newcommand{\\fod}{y}\n\\begin{document}\nd\\fod\n\\end{document}\n",
    &[],
    (0, 0),
    &[],
    &[("p", "p1.1", r#"<p xml:id="p1.1">dy</p>"#)],
  ),
];

const UNTIL_STOP: &str = r"Error:expected:Until: Missing argument Until:\stop at end of input";

const NINE_M1: &str = "Error:misdefined:[-1] You already have nine parameters";

/// `\newcommand*`, `\newcommand…[-2][d]`, `\renewcommand`, `\providecommand`, `\DeclareRobustCommand`,
/// `\newenvironment`, `\renewenvironment`, `\newrobustcmd`, `\newcommandtwoopt`, `\DeclarePairedDelimiterX`,
/// `\lstnewenvironment`, `\newcolumntype`, `\DeclareTextCommand`: one Error each.
const EVERY_DECLARATOR_AT_MINUS_ONE: &[&str] = &[
  NINE_M1,
  "Error:misdefined:[-2] You already have nine parameters",
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
  NINE_M1,
];

/// Every row converted once, in-process: the exact counts, each named diagnostic as often as listed, a schema-valid
/// document and the whole elements.
#[test]
fn perfect_kernel_error_boundary() {
  for (name, oracle, tex, files, (errors, warnings), messages, elements) in BOUNDARY {
    let (log, xml) = convert_files_with(tex, files, Some("ar5iv.sty"));
    assert_eq!(error_count(&log), *errors, "{name} ({oracle}):\n{log}");
    assert_eq!(warning_count(&log), *warnings, "{name} ({oracle}):\n{log}");
    for message in *messages {
      let wanted = messages.iter().filter(|m| *m == message).count();
      let found = log.lines().filter(|line| line == message).count();
      assert_eq!(found, wanted, "{name}: {message}:\n{log}");
    }
    if let Some(lines) = rng_error_count(&xml) {
      assert_eq!(lines, 0, "{name}: schema:\n{xml}");
    }
    for (tag, id, element) in *elements {
      let attr = match *id {
        "" => None,
        id if id.contains('=') => Some(id.to_string()),
        id => Some(format!("xml:id=\"{id}\"")),
      };
      assert_element(
        &xml,
        tag,
        attr
          .as_slice()
          .iter()
          .map(String::as_str)
          .collect::<Vec<_>>()
          .as_slice(),
        element,
      );
    }
  }
}
