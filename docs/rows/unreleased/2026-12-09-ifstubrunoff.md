## Rows

v0.8.1:

  - IFSTUBPERUSE — [expansion] an undefined `\ifX`'s reading is decided at its first use and stands: a first use its
    input closes makes it `\iffalse`, so a later use nothing closes skips the rest of its file (`First use \ifdraft
    Draft\else Final\fi{} closed. Second use \ifdraft unclosed words. Tail words kept.` keeps nothing after "Second
    use"; pdflatex keeps it all; review probe q10second.tex), likewise a first use closed in an `\edef`, `\message`
    or `\expanded` text, then a bare unclosed use (`\edef\x{\ifXk A\else B\fi}` … `\ifXk Later bare use unclosed
    words.` stops after the bare use; round-1 review probe b5later.tex). The kept `\iffalse` also counts as an opener
    in every later skip, where TeX's `pass_text` (tex.web §494, `cur_cmd=if_test`) passes an undefined name by.
    Decide per use, the name staying undefined (OD #1269 residual): the tex.web audit's stronger option, a stub
    "undecided" until it is expanded, whose `invoke` runs the dry run from the live skip's own start (it also settles
    IFSTUBCELLHEAD); content loss, the defect IFSTUBRUNOFF fixes, at a second use; 2

v0.8.2:

  - IFSKIPOUTER — [expansion] an `\outer` macro in skipped text ends TeX's skip with "Incomplete \iffalse" and a
    frozen `\fi` (tex.web §336 `check_outer_validity`), and the macro is read again; ours and Perl pass it and skip on
    (`\outer\def\outerx{O}` … `Start \iffalse a \outerx b \fi c.`: pdflatex "Start Ob c." with 2 `!`, ours
    "Start c." with no Error); synthetic; 1
  - IFSTUBTEXTFONT — [expansion] a closer from the surrounding command's own code closes the name: `\textit{\ifB
    italic words}` (latex.ltx `#1\check@icr\expandafter\egroup\fi`) skips the argument's words and the `\egroup`, and
    the font runs on (review probe q9wrap.tex: P2 and P6, `\textit` and `\textsc`, lose their words); only TeX's
    reading of the name fixes it; 2
  - AIPPROCIFTHEN — [binding] aipproc's binding, as Perl's, loads no ifthen: hep-ex0402009 typesets both `\ifthenelse`
    branches, 52 "Attempt to end mode math" Errors from the unused branch's `$\rho\$` typo
    (beauty_vub_proceedings.tex:737). The class is not in TL 2025; 1
  - IFSTUBPSTPOLAR — [binding] pst-plot's `\ifPst@polarplot` (pst-plot.tex:935
    `\define@boolkey[psset]{pst-plot}[Pst@]{polarplot}`) is undefined under our pstricks binding: 1 Error, first met
    in an `\edef` whose text closes it, so the false branch is read (1809.02037, 2309.05048: 1 Error each); 1
  - TABLEFOOTNOTEXIFTHEN — [binding] our tablefootnote binding loads no xifthen (tablefootnote.sty:52
    `\RequirePackage{xifthen}`); 2509.20986's recovered text errs on it (101 Errors, the TooManyErrors Fatal, once
    IFSTUBRUNOFF keeps the text); pdflatex 0 `!`; 1
  - VERSIONEDLOCALSTY — [binding] the versioned-package fallback reads TL's mathtools for a paper's own mymathtools.sty
    (2207.12807: `\DeclareTermOperator`'s `\ifteTm` undefined), not the paper's file; 1
  - GEOMETRYINTERNALS — [binding] our geometry binding lacks `\ifGm@includemp`, `\ifGm@includehead`,
    `\ifGm@includefoot`, `\ifGm@layout`, `\ifGm@pass` and `\Gm@initnewgm`, which tudscrbook.cls patches
    (2105.10246: 6 undefined names of its 9 Errors); 1

## Notes

- IFSTUBCLOSED (stub reading): an undefined `\ifX` its input closes keeps Perl's `\newif` reading (`\ifdraft A\else
  B\fi` gives "B" with 1 Error; TeX "A B" with 3), also where the closer belongs to other code, and in an `\edef`'s
  text (`\edef\v{\ifX A\else B\fi}` gives "B"; TeX "AB" with 3 `!`) (OD #1269).
- IFSTUBVPART (stub reading): the dry run of the skip reads what the skip reads at a column end, from the function
  `handle_template` uses (`gullet::column_end_tokens`): the current column's v-part only, none for an omitted cell,
  counted level by level (repros `undefined_if_unclosed_by_another_columns_v_part`, `…_by_a_balanced_v_part`,
  `…_in_a_multicolumn_cell`).
- IFSTUBCELLHEAD (stub reading, safe direction): a name at a cell's first token is decided while the cell start peeks
  for `\omit` (tex_tables.rs), before its column starts: the dry run starts at the count between cells, without the
  u-part and the `before-column` marker the skip starts after, so a closer in that column's v-part is not seen and the
  name is TeX's undefined control sequence, as pdflatex reads it (`\begin{tabular}{c<{\fi}c} \ifcelly a & b`:
  "a" kept, each row's `\fi` a stray; repro `undefined_if_unclosed_in_a_cell`). No text is lost; IFSTUBPERUSE's
  decision at first expansion would see the closer.
- IFSTUBCOST (performance): each unclosed name reads its input to the file's end once: 1000 unclosed names in 1 MB cost
  32.6 G instructions against 2.5 G (review measurement), capped by the Error limit. The dry run stops undecided, as
  "open", at 4M tokens or the conversion's deadline.
- IFSTUBSELFCHECK (diagnostics): the next if-frame after a name is predicted closed, its use, carries the note; a skip
  of it that falls off the end anyway raises `Error:internal:\ifX` beside "conditional fell off end" (unit test
  `definition::conditional::tests::a_stub_predicted_closed_whose_skip_runs_off_is_an_internal_error`). Nothing is
  restored; no probe makes it fire now that a name `\expandafter` expands is not stubbed `\iffalse` (it fired on the
  round-3 review's `\expandafter\swap\ifXs\fi`, repro `undefined_if_under_expandafter` P1).
- IFSKIPMOUTHS (Perl parity): the skip stops at the end of every mouth, a constructor argument's too, where TeX's
  `get_next` crosses token-list ends and stops only at a file's end; the dry run stops where the skip does.
- IFSTUBHELD (stub reading): `StubSite::Held` (a held frontmatter name) is reached by no input found; every probe's
  stub is made at the Input site (round-1 p21 trace).
- IFSTUBSTOMACH (stub reading): the Stomach's undefined `\if…` stub (`invoke_token_undefined`) shares the test, but no
  input found reaches it (`\noexpand\ifX` is `\relax`, no stub).
- The A/B's three new TooManyErrors Fatals (2302.00761, 1511.02087, 2509.20986) and 1511.04790, 2207.12807: the
  recovered text errs on gaps outside this mechanism: versionPO.sty missing (2302.00761: `\ifnotes{…}{…}` loads
  packages inside a group, as TeX reads it), ametsoc2col.sty / ametsoc.sty missing (1511.02087, 1511.04790: no
  natbib, amsmath, ifthen), tablefootnote's binding loading no xifthen (2509.20986, tablefootnote.sty:52; pdflatex 0
  `!`), the versioned-package fallback reading mathtools for the paper's own mymathtools.sty (2207.12807,
  `\DeclareTermOperator`'s `\ifteTm`). 2105.10246's 6 undefined `\ifGm@…`/`\Gm@initnewgm`: our geometry binding lacks
  `\ifGm@includemp`, `\ifGm@includehead`, `\ifGm@includefoot`, `\ifGm@layout`, `\ifGm@pass` and `\Gm@initnewgm`
  (it defines `\ifGm@lset`… `\ifGm@thset`; Perl's binding none).

LONG_TAIL:

  - IFSKIPCELLEND — [alignment] a false conditional's skip reads past the end of its cell: TeX's v-template ends with
    the outer `\endtemplate` (tex.web §780, §789), so a skip at align_state 0 never crosses a cell end (§342, §357,
    §336: the current v-part closes it, or "Incomplete \iffalse" and a frozen `\fi`); ours puts in the v-part, counts
    1000000 and reads on to the end of the file (`\begin{tabular}{cc} a\iffalse b & c \\ d & e \end{tabular}
    After words.` keeps nothing, 2 Errors 1 Warning; pdflatex keeps "a", "c", "d e" and "After words.", with
    "Incomplete \iffalse" and "Missing \endgroup inserted"); content loss, synthetic only, pre-existing; 3
  - IFSKIPEOF — [diagnostics] a skip that reaches its file's end: TeX gives "Incomplete \iffalse", inserts a frozen
    `\fi` (§336) and the conditional ends, so a later `\fi` is "Extra \fi"; ours says "conditional fell off end" and
    leaves the if-frame on the stack, which the later `\fi` closes (`\input` of a file ending `Sub \iffalse sub
    words`, then `middle \fi c.`: the same text, 1 Error where pdflatex has 2 `!`); synthetic, an Error count; 1
  - IFSKIPEXTRAOR — [diagnostics] a level-1 `\or` of an `\if` in skipped text: TeX gives "Extra \or" and skips on
    (tex.web §500); ours is silent (`\iffalse a\or b\fi`); synthetic, an Error count; 1

## Closes

- IFSTUBCROSSNAME: for a name read from the input, the dry run counts every undefined `\if…` name as a conditional
  (`gullet::read_next_conditional_in`, dry only). The skip it predicts would pass such a name and close on its `\fi`;
  counted, it errs toward "open", which runs no skip, so a later `\newif` defines the name before it is read. There an
  opener more can only turn "closed" into "open" (the skip ends at the dry run's closer or before). In a balanced text
  the name is closed only if a second dry run, counting only real conditionals and the name, closes it too: an opener
  more could move the closer out of a group, where it ends the `\iffalse` re-read inside it, and an opener less closes
  on a name a `\newif` after the text defines (repro `undefined_if_closed_in_an_edef_beside_another`). A name a later
  `\newif` defines no longer closes an earlier unclosed one (`\ifthenelse` in the preamble, then `\newif\ifdraft` and `\ifdraft
  draft\fi` in the body kept nothing before "paragraph kept."; repro `undefined_if_unclosed_but_for_a_later_newif`).
- WIN1R's item "an undefined `\if…` recovery swallows the rest": the stub is the undefined control sequence where the
  input never closes it (OD #1269); `parameter-conditional/undefined_if_name_swallows_the_rest_red.tex` now has rows.
