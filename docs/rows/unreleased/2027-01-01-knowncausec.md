## Rows

v0.8.2:

  - MVNAME — [math] `\DeclareMathVersion{chem}` defines no `\mv@chem` (latex.ltx:13083-13090), so chemist's `\mathversion{chem}` says
    "Math version `chem' is not defined": 1707.08434 (42 Errors), 1812.06118 (7), 1704.03424 (3), 1807.01228 (2), 2404.06813 (1). With
    the name defined the Errors go, and chemist's version branch sets its `(`, `)`, `,`, `.` and `/` to slots of an OT1 `letters`
    (chemist.sty:958), which we read as OML: 30 `↼` and 30 `↽` in 1707.08434, and `◃`, `▹`, `♭`, `♯`. First: a kernel family takes the
    font `\SetSymbolFont` gives it in a version other than `normal` (`symbol_fonts.rs`, `LAST_KERNEL_FAMILY`; its two witnesses,
    2406.11942 and 1711.06425, are about `normal`). KNOWN_PERL_ERRORS 927; RED `fonts-nfss/declared_math_version_defines_its_mv_macro`; 2
  - COUNTERLINEEND — [macros] `\newcounter{a⏎b}` is another counter than the one `\setcounter{a b}` sets (`latex_bootstrap.rs`), and a
    `\newtcbtheorem`, `\DeclareFloatingEnvironment`, `\spnewtheorem` or theorem.sty name with a line end still keeps it (under
    theorem.sty `\newtheorem{my⏎thm}{Claim}` is 2 Errors): read it with `defined_name` (`latex_constructs_rust_only.rs`), as
    `\newtheorem` does. No paper seen; RED `macro-state/a_line_end_in_a_name_given_to_a_package_red`; 1

LONG_TAIL:

  - HEADBRANCHDEPTH — [expansion] a by-hand heading below `secnumdepth` that steps its counter in both branches of a conditional
    (`\renewcommand\paragraph[1][]{\ifx\relax#1\relax\refstepcounter{paragraph}…\else\refstepcounter{paragraph}…\fi}`) has no number, and
    a `\ref` to it is empty; TeX 1.5.0.1. Synthetic; `macro-state/heading_without_a_title_still_wrong` (kg); 1
  - HEADIFDEFINED — [expansion] `\ifdefined\nosuch`, the name undefined, in a by-hand heading leaves it without a number, its key in the text (2 Errors each): the reader (`heading_number.rs`, `Titled::read`) stops at a command without a meaning.
    Cure: the name `\ifdefined` tests does not run, as `\ifx`'s two tokens do not. Synthetic; 1
  - HEADSIDESTEPS — [expansion] a by-hand heading numbered by another counter in one branch of a test than in the other
    (`\ifx…\refstepcounter{subsection}\else\refstepcounter{thm}\fi`) takes one of them in both, and a counter stepped beside the
    heading in one branch only, or set to two values, is not stepped or set: no reader of the text knows the branch. Synthetic; 1
  - HEADTWOSTEPS — [expansion] of two steps of a by-hand heading's counter in one branch of a test, or behind `\ifthenelse{…}{\itshape}{}`,
    `\@ifundefined{…}{\itshape}{}` or `\ifdefined\ifbar…\fi`, one is made (x.1, x.2 for TeX's x.2, x.4), as in 0.8.0: their end is not
    known to the reader (`heading_number.rs`, `branched`). Synthetic; 1
  - HEADCHAPTERBYHAND — [expansion] `\renewcommand\chapter{\par\refstepcounter{chapter}\textbf{N} }`, then `\chapter\label{ca}`: no number,
    the key in the text, 2 Errors (0 in 0.8.0, its reference empty). None of 31,895 papers looked at; 1
  - HEADSTEPBYTWO — [expansion] `\addtocounter{subsection}{2}` as a by-hand heading's only step counts one, in 0.8.0 too. Synthetic; 1

## Notes

- In a by-hand heading every step outside a test is made, a test with `\else` or `\or` too; of the steps of one counter that stand in
  one, the last (`if` to `im` of `macro-state/heading_without_a_title_steps_every_counter`). No test command is named, and two tests in a
  row count once too.
- `\newcommandx` without a description of optional arguments has the prefix the last LaTeX declarator left (xargs.sty:221 is a
  bare `\@argdef`), so after a starred declarator it is not `\long`, in TeX too.
- A document's own `\@maketitle` without a `{center}` runs the document's `\\`: its Warning is right
  (`sectioning-frontmatter/title_break_redefined_under_an_own_title_page_CONTROL`).

## Closes

- HEADNOARGBRANCH (`docs/rows/unreleased/2026-12-31-headnoarg.md`).
- ENVNAMEDEFINERS, TITLECRPRINT (`docs/SYNC_STATUS.md`).
- XARGSLONG (`docs/WORKLIST_v0_8_2.md`).
