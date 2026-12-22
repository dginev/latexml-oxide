//! spconf.sty — the ICASSP frontmatter package (loaded on top of `\documentclass{article}`), whose
//! conventions INTERSPEECH2021-2023.sty share (bound in `interspeech_sty`, which loads this binding).
//!
//! Both define the single-argument conference convention
//!   `\name{Author1$^1$, Author2$^2$, …}`  `\address{$^1$Inst … $^2$ …}`
//!   `\email{…}`
//! (spconf.sty L170-172, INTERSPEECH2021.sty L171-173). With no binding the
//! raw `.sty` `\def\name#1{\gdef\@name{…}}` merely stashes the names and
//! article's structural `\maketitle` never emits them → zero creators (witness
//! 2309.14838, 2405.13379, 2605.10272). Route `\name` through the standard
//! author machinery so the comma/superscript-marked list becomes structured
//! creators; its `\address` lines are their affiliations (OD #1073), its `\email` a frontmatter note.
//!
//! The same file's `keywords` block (the "Index Terms" list) is a bare
//! `\def\keywords`/`\def\endkeywords` pair, so `\begin{keywords}` found no
//! environment at all — the single largest `undefined` cluster in the sandbox
//! corpora (94 papers in sandbox-arxiv-2605, 49 in 2606; witnesses 2605.00480,
//! 2605.00698, 2605.00721, 2605.01187). See the `\keywords` binding below.
//!
//! `keywords` (spconf.sty L211-214, `\def\keywords{\vspace{.5em}{\bfseries\textit{Index Terms}---\,\relax}}`,
//! `\def\endkeywords{\par}`) is `\lx@begin@keywords[name={\spconf@keywordsname:~}]` … `\lx@end@keywords`, a `\def` pair
//! as in the `.sty`, so the two macros called directly work too; the label rides in `@name` and the XSLT renders it as
//! the block's `<h6 class="ltx_title ltx_title_keywords">`. This follows Perl's own `IEEEtran.cls.ltxml` L147-148 for
//! the same markup (spconf's section is "adapted from IEEEtrans", IEEEtran.cls L5286-5288
//! `\textit{\IEEEkeywordsname}---`). `\keywords{a, b}` (legal: `\keywords` takes no argument) is peeked for and goes to
//! a one-argument form, as Perl's `IEEEtran.cls.ltxml` L398-404 `\keywords@onearg`; routed to the opener it would scan
//! to EOF. `\twoauthors{names1} {affil1}{names2}{affil2}` (L183-190) is `\author{#1 \\ #2 \and #3 \\ #4}`.
//!
//! The binding is registered unconditionally, not gated on `INCLUDE_STYLES` as `arxiv_sty.rs` is: Perl 0.8.8
//! (2605.00480) errs 4 times bare (`\name`, `\address`, `\ninept`, `{keywords}`) and 0 times under `--includestyles`,
//! where the block lands in the body as bold-italic "Index Terms—…" with no `ltx:keywords`, and either way gives no
//! `<creator>` and no `<keywords>`: the locked `\maketitle` ignores spconf's `\def\maketitle`
//! (`Info:ignore:\maketitle:locked`). 142 of the 143 `{keywords}` papers ship a byte-identical `spconf.sty`;
//! `\twoauthors` adds 3. Measured, bare and `--preload=ar5iv.sty` alike: 2605.00480, 2605.00698, 2605.00721, 2605.18923
//! 1 → 0 errors, 2605.05692 and 2605.26747 2 → 0, 2605.01187 2 → 1 (residual `undefined:\bstctlcite`, unrelated).
//! Guards `06_cluster_frontmatter::frontmatter_spconf_keywords`, `frontmatter_spconf_keywords_braced`,
//! `frontmatter_spconf_twoauthors` (via `convert_to_xml_contrib_clean`). (OD #82)
use latexml_package::{
  engine::latex_constructs::{BoundMaketitle, declare_package_title_marks},
  prelude::*,
};

LoadDefinitions!({
  // The text families spconf.sty:120-122 sets (INTERSPEECH2021.sty:75-77 the same), for `text_metrics_known`.
  RawTeX!(
    r"\def\lx@dropped@rmdefault{ptm}\def\lx@dropped@sfdefault{phv}\def\lx@dropped@ttdefault{pcr}"
  );
  // `\name{names}` — the whole author list in one argument. Hand it to `\author`
  // (→ `\lx@add@authors`), which splits the comma / superscript-marked list into
  // individual creators and links their affiliation superscripts.
  DefMacro!("\\name{}", "\\author{#1}");
  // spconf.sty:181 `\def\sthanks#1{\gdef\thefootnote{\fnsymbol{footnote}}\@@savethanks{#1}}`: a `\thanks` marked
  // with a symbol, after a name in `\name` (45 2609 papers, 2609.05884, 2609.09883; "Sangyoun Lee∗", 2208.01916),
  // where spconf's `\maketitle` marks a `\thanks` with none (`\def\thefootnote{}`, :147). Set in the name's field only:
  // its `\maketitle` sets `\thefootnote` back to `\arabic` after the title (:158).
  DefMacro!(
    "\\sthanks{}",
    "\\def\\thefootnote{\\fnsymbol{footnote}}\\thanks{#1}"
  );
  // spconf.sty:145-147 (INTERSPEECH2019-2022.sty:140-142 alike): its `\maketitle`, which pdflatex runs where the binding
  // keeps LaTeXML's, marks a `\thanks` with none, `\def\thefootnote{}` (2110.09738, 2303.02025, 1812.01220): the stand-in
  // copy read after this binding.
  declare_package_title_marks("", BoundMaketitle::Copy(next_copy_provides_id()))?;
  // `\address{affils}` — the affiliation block spconf.sty:165 and INTERSPEECH2021.sty:162-164 print under the names:
  // queued as its note and read at `\maketitle` (`\lx@address@block`), as Interspeech.cls's: each `$^n$` line the
  // affiliation of the names showing mark n, an unmarked block under unmarked names every author's (2405.13379); a
  // line no rule places keeps the note whole (2407.15458, 2203.05882, 1909.01754; OD #1073).
  DefMacro!(
    "\\address{}",
    "\\lx@address@block{\\lx@names@note{address}}{#1}"
  );
  // `\email{…}` (INTERSPEECH20xx.sty:173; spconf.sty has none) stays the e-mail note: its authors are queued only as
  // `\maketitle` runs, after it, so the e-mail line's owner rule (`\lx@email@line@owned`, Interspeech.cls's) has no names
  // to read here (OD #1073, row R). Printed under the names (INTERSPEECH2021.sty:164), it is declared there with the
  // address note above, so the two keep the PDF's order (OD #1074, REVBLOCKPLACEb; 2405.13379).
  DefMacro!("\\email{}", "\\lx@names@note{email}{#1}");
  // `\twoauthors{names1}{affil1}{names2}{affil2}` (spconf.sty L183-190) — the
  // side-by-side two-author title block, typeset as two `tabular`s that
  // overwrite `\@name` and blank `\@address`. Feed the same author machinery
  // as `\name`: `\and` separates the two groups, and within a group the `\\`
  // line after the names is that group's affiliation (`\lx@add@authors`,
  // base_utilities.rs L950-960). Witnesses 2605.05692, 2605.18923, 2605.26747.
  DefMacro!(
    "\\twoauthors{}{}{}{}",
    "\\author{#1 \\\\ #2 \\and #3 \\\\ #4}"
  );
  // The spconf.sty variant most papers ship (2006-2007 Cotton/Braumann revision with two- and three-line author
  // blocks; 80 of the 84 papers using `\secondlinename` define it identically, 2016-2025: 1701.07847, 1710.09338)
  // typesets further lines of names under `\name`, each `{\em #1}\\` (spconf.sty :172 `\def\secondlinename#1{…}`,
  // :165 `\@name \\[-1em] \@secondlinename\\ \@address`); the `\nameplus` copies (15 papers, 1309.1501) and the
  // `\thirdlinename`, `\nameplusplus`, `\secondname` ones do the same. Each line adds its names to the authors
  // `\name` gave (`\lx@add@authors@append`), their superscripts linked to the `\address` block as `\name`'s are.
  DefMacro!("\\secondlinename{}", "\\lx@add@authors@append{#1}");
  DefMacro!("\\thirdlinename{}", "\\lx@add@authors@append{#1}");
  DefMacro!("\\nameplus{}", "\\lx@add@authors@append{#1}");
  DefMacro!("\\nameplusplus{}", "\\lx@add@authors@append{#1}");
  DefMacro!("\\secondname{}", "\\lx@add@authors@append{#1}");
  // `\threeauthors{names1}{affil1}{names2}{affil2}{names3}{affil3}` and the 8-argument `\fourauthors`, `\twoauthors`
  // widened in the same copies (18 of 21 papers define `\threeauthors` with six arguments, 0708.3022; 5 papers
  // `\fourauthors`, 2403.02059): side-by-side `tabular`s replacing `\@name`, read as `\twoauthors` is.
  DefMacro!(
    "\\threeauthors{}{}{}{}{}{}",
    "\\author{#1 \\\\ #2 \\and #3 \\\\ #4 \\and #5 \\\\ #6}"
  );
  DefMacro!(
    "\\fourauthors{}{}{}{}{}{}{}{}",
    "\\author{#1 \\\\ #2 \\and #3 \\\\ #4 \\and #5 \\\\ #6 \\and #7 \\\\ #8}"
  );
  // The "Index Terms" block (spconf.sty L211-214):
  //   \def\keywords{\vspace{.5em}{\bfseries\textit{Index Terms}---\,\relax}}
  //   \def\endkeywords{\par}
  // — a plain-TeX environment pair, not a `\newenvironment`, so
  // `\begin{keywords}` runs `\keywords` and `\end{keywords}` runs
  // `\endkeywords`. Mirror the pair rather than declaring a `DefEnvironment!`,
  // both because that is what the `.sty` does and because it keeps a document
  // that calls the two macros directly (without `\begin`/`\end`) working.
  //
  // spconf.sty says this section was "adapted from IEEEtrans", and IEEEtran.cls
  // L5286-5288 typesets it identically (`\textit{\IEEEkeywordsname}---`). Perl
  // LaTeXML binds that very construct in IEEEtran.cls.ltxml L147-148 as the
  // structured `ltx:keywords` frontmatter, carrying the label in `@name` and
  // normalizing the print-only `---` separator to `:~`. Follow that precedent
  // exactly: the label is metadata (the XSLT renders `@name` as the block's
  // `<h6 class="ltx_title_keywords">` title), not content of the keyword list.
  // Raw-loaded spconf leaves it as inline body text instead — OXIDIZED_DESIGN #82.
  DefMacro!("\\spconf@keywordsname", "Index Terms");
  DefMacro!(
    "\\spconf@begin@keywords",
    "\\lx@begin@keywords[name={\\spconf@keywordsname:~}]"
  );
  // `\keywords` is argument-less in the `.sty`, so `\keywords{a, b}` is also
  // legal there — the group simply typesets after the label. Routed straight to
  // the environment opener, that form has no `\endkeywords` to stop at and
  // `\lx@add@frontmatter@until` scans to EOF, pulling the rest of the document
  // inside `<ltx:keywords>` (loudly — `malformed:ltx:section` and friends — but
  // the body is wrecked, where before it was one undefined error with the text
  // intact). Peek for a `{` and dispatch, exactly as Perl does for the same
  // legacy pair in IEEEtran.cls.ltxml L398-404 (`\keywords@onearg`).
  DefMacro!("\\keywords", sub[_args] {
    if let Some(t) = read_token()? {
      unread(Tokens!(t));
      if t.get_catcode() == Catcode::BEGIN {
        return Ok(Tokens!(T_CS!("\\spconf@keywords@onearg")));
      }
    }
    Ok(Tokens!(T_CS!("\\spconf@begin@keywords")))
  });
  DefMacro!(
    "\\spconf@keywords@onearg{}",
    "\\spconf@begin@keywords #1\\lx@end@keywords"
  );
  DefMacro!("\\endkeywords", "\\lx@end@keywords");
  // spconf uppercases the title; keep LaTeX's `\title` semantics (no forced
  // uppercase — casing is presentational and belongs in CSS).
  DefMacro!("\\ninept", "");
  def_macro_noop("\\copyrightnotice{}")?;
  def_macro_noop("\\toappear{}")?;
});
