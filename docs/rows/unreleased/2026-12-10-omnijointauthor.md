## Rows

Placement by the row-inflow rule (SYNC_STATUS.md:105, DG 2026-12-09): "a residual joins v0.8.1 only as a regression
(against the previous main: any visible output, `tex=` included, or an Error count where TeX errs), a silent loss or
wrong visible content (words, numbers, labels or references that differ from the PDF's) with a corpus witness, an
approach-breaker, a carve-out above or a pick DG names; a synthetic-only silent loss goes to the v0.8.2 list; every
other residual goes to the v0.8.2 list, or to LONG_TAIL when synthetic-only or under ~200 articles." None of these
loses a word or is a regression against main: each is an owner the batch leaves at main's reading.

v0.8.2:

  - JOINTPILE — [frontmatter] two or more unlabelled affiliations (or addresses) after one `\author` call naming several
    on one line stay on its last name (OD #1283 `share_call_lines` moves only a single one; the grid,
    `distribute_upfront`, parts a pile only of N·m in period): kapproc `\author{Ann Able, Bob Baker, and Cy Cole}
    \affil{Univ X}\affil{Univ Y}` prints both lines under the whole line (pdflatex 0 `!`), Cy Cole holds both; amsart's
    `\email{}` then three `\address`/`\email` pairs (1302.1274,
    `perfect_kernel_batchfms2a2r4::an_empty_entry_is_in_todays_pile`) the same. Options: every name each line (the
    ruling read literally), or a pile one per name in order when its count is the names' (the grid with the empty entry
    dropped). Reach not measured; 3
  - JOINTEMAILNOTE — [frontmatter] an `\email` of one address that spells no name, after one `\author` call naming
    several on one line, stays the last name's (Perl's `api:annotate:last`), though the class prints it once under the
    whole line: kapproc `\author{Ann Able, Bob Baker, and Cy Cole}\affil{Univ X}\email{office@x.org}` (repro
    class-bindings/kapproc/kapproc_joint_author_affil_email.tex, guard
    `perfect_kernel_batchomnijointauthor::joint_author_unspelled_email_stays_the_last_names`); amsart, aastex, aastex6,
    aas_support's `\authoremail`, revtex4-2 the same. Target: a document-level `ltx:note role="email"` (OD #1063), never
    a nameless creator (FMNAMELESS, DG 2026-11-27) — `insert::unclaimed_block_notes` is switched on only by the
    whole-document flag `\lx@names@unclaimed@notes`, so it needs a per-item route first. Witnesses 1110.4868,
    1910.08220, 2001.07138, 2109.10467, astro-ph9803258; 3
  - MARKEDBLOBSHARE — [frontmatter] one unlabelled affiliation or address after a joint `\author` line whose lines carry
    marks of their own (`Univ X \\ $^*$Univ Y`, `(1) Univ X \\ (2) Univ Y`) stays whole on the last name (the fail-safe
    of OD #1283, `resolver/lines.rs` `lines_marked`); the PDF prints each marked line for the names showing its mark and
    an unmarked first line for every name (FIDELITY_CHARTER §4 R1). Fix: cut the entry by its marks, and by hand-printed
    `(n)`/`n)` line labels (which no Mark event reads today), before sharing its unmarked first line. Witnesses
    cond-mat0105187, cond-mat0502211 (jltp), astro-ph0309439 (kapproc); guard
    `perfect_kernel_batchomnijointauthor::an_entry_with_marks_of_its_own_is_not_shared`. The fail-safe also keeps a mark
    that labels nothing whole (`\affil{Calle 5 N$^\circ$ 62, Bogota}` stays the last name's), as does any superscript in
    the text (`Lab for $^{3}$He Research`) or a line led by a parenthesised word (`(SA) Italy`); only a line-leading
    number keeps an entry whole, so quant-ph0408146's mid-line "(1)…(2)…" is still shared; 3
  - COMMANAME — [frontmatter] ws-ijmpd's `\author{Xing Hu, Li}` (a `Given, Family` name written with a comma) is two
    creators, "Xing Hu" and "Li"; the PDF prints one author. Pre-existing; OD #1283 now gives the call's address to both
    halves. Witness 1603.00224. Reach not measured; 3
  - JHOFFRESPELL — [frontmatter] an e-mail whose local part is an initial plus the start of the surname
    (`jhoff@math.brown.edu` for Jeff Hoffstein) is not matched to its author by `respell_emails`, so it stays where
    Perl's rule put it (1110.4868, the same on main). Reach not measured; 1

LONG_TAIL:

  - TWOCALLSAFFIL — [frontmatter] `\author{Ann Able}\author{Bob Baker}\affil{Univ X}` under kapproc/OmniBus gives Univ X
    to Bob Baker alone; kapproc.cls:905-933 prints both names, then the affiliation under both (pdflatex 0 `!`), and
    aastex's `annotate=run` already shares it (aas_support_sty.rs). Outside OD #1283's line (one call); fix shape:
    OmniBus's `\affil`/`\affiliation` text path declares `annotate=run` as the in-place setters do
    (frontmatter_stores.rs `IN_PLACE_CONTACT_SETTERS`), whose marked-line interplay needs its own rows (a leading-mark
    `\affil{$^1$…}` with `annotate=run` records a run that a later unmarked `\affil` continues over a mark-answered
    name). Synthetic-only (no corpus witness), so LONG_TAIL; 3
  - MARKEDHAND2 — [frontmatter] `lines_marked` (resolver/lines.rs) misses two hand-numbering shapes, so the entry is
    shared whole instead of kept: `\affil{1. Univ X\\ 2. Univ Y}` (a digits-only label and a period) and `\affil{(1)Univ
    X\\ (2)Univ Y}` (no space after the parenthesis) — kapproc probes n06 and n08 of the OMNIJOINTAUTHOR r1 review,
    pdflatex 0 `!`, the PDF printing each line for its mark. Fix: accept a digits-only label followed by `.` and a
    blank, and `(N)` with digits inside with or without a blank. Synthetic-only; 1
  - KAPAFFILBRACKET — [binding] under kapproc, OmniBus's `\affil{[1] Univ X\\ [2] Univ Y}` reads `[2]` as `\\`'s
    optional skip ("Illegal unit of measure") and drops it, where kapproc.cls:933 `\let\\ \chapskip` prints "[2] Univ Y"
    (pdflatex 0 `!`). A lost word, synthetic-only; 1
  - JOINTCURR — [frontmatter] amsart's `\curraddr` and `\urladdr` (and any other unlabelled contact role of the call)
    after `\author{Ann Able and Bob Baker}\address{Univ X}` stay Bob Baker's while OD #1283 gives the `\address` to
    both names; amsart prints all three lines as one block for the call (pdflatex 0 `!`; probe r13 of the
    OMNIJOINTAUTHOR review). Fix: share every unlabelled contact role of the call's block with the `\address`
    (`share_call_lines`' role filter). Synthetic-only; 1

Notes for the FMNAMELESS sweep (pre-existing nameless creators, not made by this batch):

  - IEEEtran `\IEEEauthorblockN{Ann Able, Bob Baker}\IEEEauthorblockA{Univ X\\ office@x.org}`: the address is a
    creator of its own on main (probe r10 of the OMNIJOINTAUTHOR review).
  - iopart's joint `\author{A. Bal and C. Cole}\address{…}\ead{zq1@kit.edu}`: `zq1@` is the author block's creator
    (`perfect_kernel_batch78f::iopart_author_groups_own_their_ead`).

## Closes

- OMNIJOINTAUTHOR
