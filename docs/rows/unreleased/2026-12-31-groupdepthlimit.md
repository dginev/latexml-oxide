## Rows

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
  and `index-bib/glossary_field_opening_groups_*`, `perfect_kernel_batchgroupdepthlimit`.
- (no row) A cell's reading loop, `digest_if_it_ends` and `digest_speculatively` missed a resource Fatal stashed while they read
  (`check_timeout_reading`); the list, box, `\noalign` and file loops raise it since #1379.
