## Notes

- LTCAPBREAK: `\lx@longtable@caption@` (longtable_sty.rs) digests the caption with `\\` let to `\@normalcr`, as
  `\LT@makecaption`'s `\parbox` (longtable.sty:475-476, latex.ltx:16288); a starred caption's `\\` in a `p{}`
  column had ended the caption's row (`alignment_newline_then` saw no cell group), in an `l` column it gave a raw
  newline. Guard `guard_rows::alignment_bindings` (`longtable_caption_line_break_is_no_row_end`,
  `longtable_caption_line_break_under_caption`).
- LTCAPBREAKEMU: emulateapj + longtable `\tablecaption` (deluxetable_sty.rs → `\lx@longtable@caption`) errs in pdflatex
  (15 `!`, with or without a `\\`), so the same path there has no oracle row.

- LTLOTCR: longtable writes a list entry with `\\` let to `\space` (longtable.sty:464; `\\[3pt]` prints "[3pt]");
  ours keeps a `<break/>` in the `toccaption` (base the same).

## Closes

- LTCAPBREAK
- REGTAIL: drop 2307.08421 from the "`\endgroup` later in the log" list (fixed by LTCAPBREAK: 12 errors → 0).
