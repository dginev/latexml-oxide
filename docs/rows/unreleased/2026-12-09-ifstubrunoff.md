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
  text (`\edef\v{\ifX A\else B\fi}` gives "B"; TeX "AB" with 3 `!`) (OD #1269). In a balanced text it stays only for
  an undefined `\if…` name whose closer comes before any other undefined `\if…` name: the innermost of a nest,
  `\edef\z{\ifX a\ifY b\fi\fi}` gives "a" with 3 Errors, `\ifY` closed by its own `\fi` skipping "b" (TeX "ab" with 4
  `!`; round-5 probe r05, repro `undefined_if_closed_in_an_edef_beside_another` P6); `\edef\z{\ifX a\ifY b\ifZ
  c\fi\fi}` gives "ab" with 4 Errors, "c" lost to `\ifZ` (TeX "abc" with 5 `!`; r13); and each name of a sequence,
  `\edef\z{\ifX a\fi\ifY b\fi}` and `\edef\z{\ifX a\fi{\ifY b\fi}}` give no text with 2 Errors (TeX "ab" with 4 `!`;
  round-6 review probes b5, b11).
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
  restored. It fires on IFSTUBSCANNER's `\romannumeral` shape (`\expandafter\swap\romannumeral-`0\ifXs\fi{A}{B}`,
  review probe a13), as it did on the round-3 review's `\expandafter\swap\ifXs\fi` before a name `\expandafter` expands
  was made the `<ltx:ERROR/>` stub (repro `undefined_if_under_expandafter` P1).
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

  - IFSKIPOUTER — [expansion] an `\outer` macro in skipped text ends TeX's skip with "Incomplete \iffalse" and a
    frozen `\fi` (tex.web §336 `check_outer_validity`), and the macro is read again; ours and Perl pass it and skip on
    (`\outer\def\outerx{O}` … `Start \iffalse a \outerx b \fi c.`: pdflatex "Start Ob c." with 2 `!`, ours
    "Start c." with no Error); synthetic; 1
  - IFSTUBSCANNER — [expansion] a name a scanner reads inside a balanced text (a number, an optional space,
    `\csname`, a conditional's test) takes the input's site, `StubSite::Input` (gullet.rs `read_x_token_undefined`),
    whose dry run has no brace limit: a closer past the text's brace closes it, and the skip reads on to the end of
    the document (`\edef\x{\number\ifXa 7} Mid \fi\x{} end words.` keeps only the text before it, "readBalanced ran
    out of input"; pdflatex "Mid 7 end words." and the rest, 2 `!`; `\csname rel\ifXb ax\endcsname} Mid \fi` alike;
    `\edef\x{\number\ifXa 7{\fi}x}` gives "x Mid 0 end words." and "Attempt to close a group", pdflatex "Mid 7x end
    words."; review probes a10, a11, a1). A scanner under `\expandafter` gets the stub token back unexpanded (Perl
    Gullet.pm:417-419, gullet.rs `read_x_token`), so the skip starts where the token is next read, past the held
    token (`\def\swap#1#2{#2#1}` … `\expandafter\swap\romannumeral-`0\ifXs\fi{A}{B} Rest words.` keeps only the text
    before it, with IFSTUBSELFCHECK's `Error:internal`; pdflatex "BA Rest words.", 2 `!`; a13); `\count255=\ifXt
    7\fi\relax` gives 0 with "Missing number", TeX 7 (a14), the same root. Options: a thread-local depth counter while
    `read_balanced` expands, passing `in_balanced_text` at the Input site (an RAII guard for unwinding; fixes a1, a10,
    a11); for a conditional stub, unread it and expand it in place in `read_x_token` (tex.web §367, §370 order;
    fixes a13, an OD since Perl returns the token); IFSTUBPERUSE. Synthetic only; 2
  - UNLESSNONCOND — [expansion] `\unless` before a token that is not an `\if…` conditional (an undefined `\ifX`; any
    other takes the same branch) makes a false conditional, whose skip reads to the end of the file (etex.rs `\unless`,
    as Perl eTeX.pool.ltxml:338-346): `\unless\ifXu Alpha words.` keeps nothing after it, with 2 Errors (Perl's
    "\unless should not be followed by …" and the skip's). TeX gives "You can't use `\unless' before …", backs the
    token up and keeps everything (pdftex.web:38660-38669, eTeX's "Negate a boolean conditional"; pdflatex "Alpha
    words. After words kept.", 2 `!`; review probe a15). Synthetic only; 1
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
  - IFSTUBELSEFI — [expansion] in a balanced text, a name whose dry run closes at an `\else` before another undefined
    `\if…` name keeps the `\iffalse` reading, and the other name's own closed skip then takes the `\fi` the first
    needs (`\edef\z{\ifXf a\else b\ifYf c\fi}`: "b", 2 Errors and the Warning "Attempt to end document with open
    groups, environments or conditionals"; pdflatex "abc", 4 `!`; round-6 review probe b6). Option: when the closer is
    an `\else`, run the dry run on to its `\fi` and apply `met_undefined` over that span. Second form, the other name
    already stubbed: `\edef\v{\ifYq q}\edef\z{\ifXq a\else b\ifYq c\fi}` gives "b", `\ifYq`'s ERROR, "c" (2 Errors, no
    Warning; pdflatex "abc", 5 `!`; round-7 review probe e8); the same option covers it. Synthetic only; 2
  - IFSTUBRETIRED — [expansion] a stubbed `\if…` name `\def`ed only inside a group loses `is_error_stub` for good:
    `install_definition` clears `<cs>:error@stub` at global scope even for a local `\def` (state.rs:1797-1801), so
    after the group the name has its `<ltx:ERROR/>` stub back but the dry run no longer counts it as undefined, and
    another name closes on its `\fi`: `\edef\v{\ifYq q}{\def\ifYq{Y}}\edef\z{\ifXq a\ifYq b\fi}` gives "Mid end."
    (pdflatex "Mid ab end.", 4 `!`); at the input site `{\def\ifYr{Y}}Body \ifXr a\ifYr b\fi c` gives "Body c"
    (pdflatex "Body abc"). Fix: clear the flag at the definition's own scope, after the `locked` refusal (a refused
    redefinition clears it today); leave `\let` alone (clearing it there sends `\let\ifYq\relax` back to the closed
    reading). Round-7 review probes e1, e4 (`scratch_revIFSTUBr7/tex/`). Synthetic only; 1

## Closes

- IFSTUBCROSSNAME: for a name read from the input, the dry run counts every undefined `\if…` name as a conditional
  (`gullet::read_next_conditional_in`, dry only), one `state::is_error_stub` reports included (stubbed as `<ltx:ERROR/>`
  and not `\def`ed since; TeX still reads it as undefined; repro `undefined_if_closed_in_an_edef_beside_another` P7,
  P8). The skip it predicts would pass such a name and close on its `\fi`; counted, it errs toward "open", which runs no
  skip, so a later `\newif` defines the name before it is read. There an opener more can only turn "closed" into "open"
  (the skip ends at the dry run's closer or before). In a balanced text the dry run counts only real conditionals and
  the name, as an opener more could move the closer out of a group, where it ends the `\iffalse` re-read inside it; and
  a closer met after another undefined `\if…` name leaves the name open: the closer the live skip would use may belong
  to that name's text, and TeX gives that `\fi` to neither name, both being undefined when the text expands (repro
  `undefined_if_closed_in_an_edef_beside_another`). A name a later `\newif` defines no longer closes an earlier unclosed
  one (`\ifthenelse` in the preamble, then `\newif\ifdraft` and `\ifdraft draft\fi` in the body kept nothing before
  "paragraph kept."; repro `undefined_if_unclosed_but_for_a_later_newif`).
- WIN1R's item "an undefined `\if…` recovery swallows the rest": the stub is the undefined control sequence where the
  input never closes it (OD #1269); `parameter-conditional/undefined_if_name_swallows_the_rest_red.tex` now has rows.
