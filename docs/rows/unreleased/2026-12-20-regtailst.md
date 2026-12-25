## Rows

The two `\end{center}` clusters of REGTAIL that REGTAILST leaves (root causes in its RC report), its abstract residuals
and the hyperref PU-encoding fix it set aside; each is the same on main fb25df859f2.

v0.8.1:

  - SPECFLOOR — [frontmatter] a speculative `\@maketitle` run (sect05.rs ~:5741-5880) pops a stack frame below its own
    start, its rollback fails (state.rs ~:7065-7080, "could not be undone (its groups changed)") and its held errors are
    committed: memoir `\preauthor{\begin{center}\begin{tabular}[t]{c}}` + `\postauthor{\end{tabular}\end{center}}` around
    `\begin{titlingpage}\maketitle\end{titlingpage}` gives 4 Errors (`\end{center}` "Can't close environment center"),
    `\begingroup\maketitle\endgroup` with the tabular alone 2; pdflatex 0 `!`. Fix shape: a floor for speculative runs in
    `pop_stack_frame`. Catalog repro `sectioning-frontmatter/memoir_preauthor_center_speculative_maketitle_red.tex`;
    witness 1101.1702; 1
  - MORIONDFIELDENV — [frontmatter] an environment closed inside a frontmatter field: moriond.sty:13-26 appends
    `\author`/`\address` to `\@aabuffer`, and `\address{Some University \ec}` (`\def\ec{\end{center}}`) closes a
    document-level `\bc` opened before `\author`; stored as a field, the `\end{center}` runs inside the field's box
    ("Attempt to end mode internal_vertical"), 1 Error; pdflatex 0 `!`. Witness hep-ex0405035 (its own moriond.sty;
    a self-contained mimic of the buffer does not reproduce, so no repro is committed); 1

  - PUENCERA — [packages] a document's `\i`, `\H`, `\ae`… defined before `\usepackage{hyperref}` survives, where hyperref's
    puenc.def redeclares it as a PU text command (`\def\i2{\frac{i}{2}}` then `Luc\'\i a`: ours "Luc\́frac{i}{2}a",
    pdflatex "Lucía"); Perl the same. Era-dependent: hyperref loads puenc.def only under `unicode=true` from 6.80f
    (2010-02-21, ChangeLog.txt:1092) until 2021-02-04 (:390, unicode true by default), so the redeclaration is right only
    for 2021+ hyperref or an explicit `unicode` / `pdfencoding=unicode|auto`. DG 2026-12-20: gate on the paper's era
    (`state::source_date_epoch`, cf. util/msc.rs): 2021+ or an explicit option applies it, an unknown date keeps the
    document's definition; v0.8.2 if the gate does not fit v0.8.1. Witnesses
    1709.02761 (2017, `\renewcommand{\H}{\ensuremath{\mathrm{H}}}` before hyperref: an ungated fix gains 2 Errors),
    2102.02847 (Feb 2021, era ambiguous; 1 Error). Code (ungated) on branch `parked/REGTAILST-M2`; 3

v0.8.2:

  - ABSTOCQUOTE — [frontmatter] `\begin{abstract}Abs.\begin{quote}\tableofcontents\end{quote}\end{abstract}`: the TOC
    goes after the abstract (`float_out_of_frontmatter`) and leaves an empty `ltx:quote` in it, where pdflatex sets the
    contents inside the quote inside the abstract (0 `!`); main and REGTAILST the same; 1
  - ABSQUOTESUBSEC — [frontmatter] a brace-less `\abstract Abs.\begin{quote}\subsection*{Sub}\end{quote}more abs.
    \section{Intro}`: `Error:malformed` `<ltx:subsection>` in `<ltx:quote>` (main 2 Errors, REGTAILST 1; pdflatex 0 `!`);
    the abstract is in an `ltx:_Capture_`, across which `close_quotes_blocking` does not close the quote, and the
    quote's block bridge takes run-in units only (OD #678); 1
  - ABSMULTIHOOK — [frontmatter] every `\abstract{…}` and brace-less `\abstract` queues a `\maybe@end@abstract` in
    `\lx@startsection@hook` and none is removed, so the first copy clears ABSSTARHEAD's one-shot flag and a later copy
    ends the abstract: `\abstract{First.}` then `\abstract{\section*{Abstract} Second.}` gives no abstract and 1 Error
    (main the same; pdflatex 0 `!`). Clearing the flag where the abstract ends, not in the hook, keeps it; 1
  - ABSAPPXSTAR — [frontmatter] after `\appendix`, `\begin{abstract}\section*{Resumo} Texto.\end{abstract}` makes the
    heading an `ltx:appendix`, which the abstract's sectional-block bridge does not take: the abstract closes silently,
    "Abstract" is lost and the next paragraph merges (main the same; pdflatex 0 `!`).
    `sectioning_unit_lands_in_a_block` (document.rs) stopping at `ltx:abstract` would keep it; 1
  - ABSTWOCMD — [frontmatter] of two `\abstract{…}` in an article without `\maketitle`, the first one's text is lost
    (a later command-form abstract replaces an unflushed earlier one); pdflatex prints both; 1
  - ABSSTRUCT — [frontmatter] a structured abstract (`\begin{abstract}\section*{Background} … \section*{Methods} …`)
    keeps only its first starred heading (ABSSTARHEAD); the second, after text, closes the abstract as the 2026-10-18
    rule says, where pdflatex prints all inside; awaiting DG (queue item 6); 1
  - ABSBRACEDPERL — [KPE candidate] Perl hits a deep-recursion Fatal on `\abstract{\section*{A} text}`; record in
    KNOWN_PERL_ERRORS if confirmed on a current Perl; 0

## Closes

- ABSSTARHEAD (DG 2026-12-20: a starred heading that is an abstract's first content stays inside it with its text, in
  an `ltx:inline-sectional-block`; an unstarred `\section`, or any heading after text, still closes it; repros
  sectioning-frontmatter/abstract_starred_first_heading_stays_in_the_abstract.tex,
  abstract_unstarred_first_section_closes_the_abstract.tex)
