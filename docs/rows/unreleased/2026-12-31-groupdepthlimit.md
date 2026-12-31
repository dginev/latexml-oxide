## Rows

v0.8.1:

  - CELLREADSON — [digestion] a group loop bare in a table cell logs `Fatal:Timeout:GroupLimit` and still runs out of
    memory: the cell loop of `digest_alignment_column` (`latexml_engine/src/tex_tables.rs`) never raises a stashed Fatal,
    as the list, box, `\noalign` and file loops do since #1379. The same gap makes `digest_if_it_ends` and
    `digest_speculatively` (`stomach.rs`) take a run ended by one for a whole one: a glossary field that opens groups and
    is never printed ends the document. Fix, verified on a copy: `stomach::check_timeout_reading` made public and called
    at the three places. Repros `boxes-groups/group_loop_in_a_cell_red`, `index-bib/glossary_field_opening_groups_bare_red`; 1

LONG_TAIL:

  - AUTHORGROUPLOOP — [frontmatter] a group loop in `\author` runs to the time limit, here and before the group limit: the
    observer's `GroupNotes::heard` (`observer/group_steps.rs`) compares every open frame at each token, each by a walk over
    the frames (`value_in_frame`), 2,900 groups in 12 s. No paper seen; 1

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
  and `index-bib/glossary_field_opening_groups_without_end`, `perfect_kernel_batchgroupdepthlimit`.
