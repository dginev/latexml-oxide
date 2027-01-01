## Rows

LONG_TAIL:

  - AUTHORGROUPLOOP — [frontmatter] a group loop in `\author`, in a `\thanks` there, in amsart's `\address` or in revtex4-2's
    `\affiliation` runs to the time limit, here and before the group limit (`\title`, `\keywords` and the abstract do not):
    the observer's `GroupNotes::heard` (`observer/group_steps.rs`) compares every open frame at each token, each by a walk
    over the frames (`value_in_frame`), 2,900 groups in 12 s. No paper seen; 1
  - DOTSGROUPLOOP — [math] `$a\dots\x b$` with amsmath, `\def\x{\begingroup\x}`, still ends in `Fatal:oom:alloc_failed` with no
    document: the loop of `\lx@math@dots` that reads the following box (`amsmath_sty.rs`) needs `check_timeout_reading()?` as
    its first line, as `script_handler` and `\joinrel` have it. No paper seen; 1
  - TITLEPAGERUNAWAY — [frontmatter] a class `\title` that loops over groups inside `{titlepage}` runs to the memory limit
    (pdflatex stops at 255 groups): `TitleRunStart::ends` (`sect05.rs`) closes the open groups of a trial run only when the
    run returned an error, so the replay loops above the limit. Cure: close them whenever the run met a limit
    (`\renewcommand\title[1]{\gdef\@title{#1}\ifnum\c@page=99 \else\hbox{\loopy}\fi}`). No paper seen; 1

## Notes

- `\loop\begingroup\iftrue\repeat` ends in `Fatal:Timeout:GroupLimit` with the text before it, where the cycle guard's
  `Fatal:Timeout:Recursion` kept nothing (read whole; streamed, it kept the text too); `\def\y{\begingroup a\par\y}` likewise, for the box guard's
  `Fatal:Stomach:Recursion`, with its 10,000 paragraphs.
- BRACEDEPTH200 (LONG_TAIL) stays: 250 nested `{` are still `Fatal:Stomach:Recursion` at `MAXSTACK`. So does OOMSELFCALL:
  its loop opens no groups.
- `boxes-groups/group_loop_of_ieeetran_latexdescription` pins the Fatal of a loop that is ours: SELFCALLENV turns its rows
  into a clean list.

## Closes

- GROUPDEPTHLIMIT — the 10,001st open group is `Fatal:Timeout:GroupLimit` and what was digested before it is kept
  (`latexml_core/src/state.rs`, `push_frame`; OD 1622). Witness 2102.08340. Guards: the rows of `boxes-groups/group_loop_*`
  and `index-bib/glossary_field_*group*`, `perfect_kernel_batchgroupdepthlimit`.
- (no row) A cell's reading loop, `digest_if_it_ends` and `digest_speculatively` missed a resource Fatal stashed while they read
  (`check_timeout_reading`), and so did the loops that read a script or the operand after `\joinrel`; the list, box,
  `\noalign` and file loops end there since #1379, and now also where they are entered with too many groups open (a
  constructor's second argument, `stashed_while_read`).
- (no row) A discarded run left the Fatal of a runaway latched on the exits that did not unlatch it (the title-page check over
  its budget): the document's later Errors were not counted. `restore_diagnostic_gates` owns the latch now; guard
  `a_discarded_scope_restores_the_resource_fatal_latch`.
- (no row) A counter's label whose text run met a limit was digested again in math (`dialect.rs`, 1609.03070): the Fatal was
  lost, or the memory. Such a run is kept; guards `group_loop_in_a_counter_label`, `group_loop_in_an_equation_number`.
