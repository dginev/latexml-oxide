## Rows

v0.8.2:

  - JOINTPILE — [frontmatter] two or more unlabelled affiliations (or addresses) after one `\author` call naming
    several on one line stay on its last name (OD #1283 `share_call_lines` moves only a single one; the grid,
    `distribute_upfront`, parts a pile only of N·m in period): kapproc `\author{Ann Able, Bob Baker, and Cy Cole}
    \affil{Univ X}\affil{Univ Y}` prints both lines under the whole line (pdflatex 0 `!`), Cy Cole holds both; amsart's
    `\email{}` then three `\address`/`\email` pairs (1302.1274, `perfect_kernel_batchfms2a2r4::an_empty_entry_is_in_todays_pile`)
    the same. Options: every name each line (the ruling read literally), or a pile one per name in order when its count
    is the names' (the grid with the empty entry dropped). Reach not measured; 3
  - TWOCALLSAFFIL — [frontmatter] `\author{Ann Able}\author{Bob Baker}\affil{Univ X}` under kapproc/OmniBus gives Univ X
    to Bob Baker alone; kapproc.cls:905-933 prints both names, then the affiliation under both (pdflatex 0 `!`), and
    aastex's `annotate=run` already shares it (aas_support_sty.rs). Outside OD #1283's line (one call); fix shape:
    OmniBus's `\affil`/`\affiliation` text path declares `annotate=run` as the in-place setters do
    (frontmatter_stores.rs `IN_PLACE_CONTACT_SETTERS`), whose marked-line interplay needs its own rows (a leading-mark
    `\affil{$^1$…}` with `annotate=run` records a run that a later unmarked `\affil` continues over a mark-answered
    name). Reach not measured; 3

## Closes

- OMNIJOINTAUTHOR
