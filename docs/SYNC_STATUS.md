# Engine Sync Status — Active Worklist

> **DO NOT downgrade Errors to cheat the task.** If Perl LaTeXML converts a paper
> without a downgrade, the Rust translation must match by improving the core
> engine — never by silencing diagnostics. New downgrades require explicit proof
> Perl emits the same severity on the SAME paper, else they hide a real gap.
> (User directive 2026-05-15.) Always classify with `latexml --verbose`, never
> `--quiet` (which hides Perl's `Error:` lines); cross-check pathological inputs
> with `pdflatex`.

## How to read this file

**Start at the master plan, then "The task list" below (row R).** The plan orders the work; this file is the single
entry for the rows themselves (DG 2026-11-12: "We should have a single point of entry for work lists"). Everything
after the list is supporting detail.

- **The plan**: [`MASTER_PLAN.md`](MASTER_PLAN.md) — the schedule, the order in which rows are taken, the release bar,
  the method; it names rows by id and this file holds their text.
- **The task list (row R)**: every open v0.8.1 task, one row each;
  [`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) holds the v0.8.2 rows by theme, untouched until v0.8.1 ships.
- **The arXiv long tail (v0.8.2+)**: [`LONG_TAIL.md`](LONG_TAIL.md) — every task affecting fewer than 200 arXiv
  articles, or synthetic-only (DG 2026-11-23); out of scope for v0.8.0 and v0.8.1.
- **Open-row detail**: [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md) — the post-merge rows' detail under
  the same ids ("Post-merge rows moved from SYNC_STATUS (SYNC3)") and the older open rows.
- **Silent-loss inventory**: open losses of authored content or markup with 0 errors (blocks the 98 % claim); its own doc since 2026-11-09, [`perfect_kernel/SILENT_LOSS_INVENTORY.md`](perfect_kernel/SILENT_LOSS_INVENTORY.md).
- **Rust error fixes** up to 2026-12-04 (frozen): [`archive/SYNC_SESSIONS_2026-12.md`](archive/SYNC_SESSIONS_2026-12.md); read before filing a defect as Perl's.
- **Current status**: where the corpus measures live.
- **Standing policies**: rules on *how* to fix (CLI flags, stubs, divergences).
- **Parked families**, **Reference**: pointers to dedicated docs; stable facts.
- **Closed history**: the month's `archive/SYNC_SESSIONS_YYYY-MM.md` — the landed bundles, the closed rows, the batch
  and integration narratives (63a–79b and int51–int73 in [`archive/SYNC_SESSIONS_2026-10.md`](archive/SYNC_SESSIONS_2026-10.md) § "Moved 2026-10-23").

Rules that keep this file honest and mergeable:

1. **Verify a status label before acting on it, and before deleting it.** Check the **named guard test** in the tree,
   or `gh issue view <N>` / `gh pr view <N>`. **SHA-ancestry does not work**: the repo squash-merges, so a branch SHA
   quoted here is never an ancestor of `main`.
2. **One row, one `###` section, one fact per bullet line**, so two edits to different facts merge cleanly. No table
   row longer than ~300 characters.
3. **Writers never edit this file.** A pull request's new rows and notes travel as one fragment file in
   [`rows/unreleased/`](rows/unreleased/), named after its branch: `## Rows` holds `  - ID — task; weight` lines and
   the list each joins (v0.8.1, v0.8.2 or LONG_TAIL), `## Notes` one-line notes, `## Closes` the ids it closes. The
   main session folds the fragments into this file, `WORKLIST_v0_8_2.md` and `LONG_TAIL.md`, then deletes them (DG 2026-12-04).
4. **This is the brief actionable list; landed work leaves.** A closed row is deleted; the pull request that closed it
   is its record, with no archive copy (DG 2026-12-04).
5. **Keep it under ~120 KB.** When a section outgrows ~100 lines it has become its own subject: give it a doc under
   `docs/` and leave a one-line pointer.
6. **Compaction moves only closed history.** An open row stays whole and live (here or in its own doc); only its closed
   facts may go to the archive (SYNC1c, 2026-11-09).
7. **`OD #N` must resolve.** `tools/lint.sh` fails on an `OD #N` citation with no entry or entry file; a number reserved
   for a branch that has not landed is written `OD N`.
8. **Admission bar (DG 2026-12-04).** A new row needs a regression, a content loss, a Fatal or an arXiv witness; any
   other finding is a one-line note of 200 characters or fewer, with no weight. A question for DG goes to DG, not to a row.
9. **No counts in headers.** Counts are computed by `kit/rowcount.py` outside the repository and never kept here (DG 2026-12-04).

*Last compaction: 2026-12-30 — the fragments of 34 merged pull requests folded; the v0.8.1 list put in its order of work (groups A-H, [`MASTER_PLAN.md`](MASTER_PLAN.md) §2.3) with a row for every queued task; the v0.8.2 list sectioned by theme. Before it, 2026-12-26 — 340 row fragments folded, the v0.8.2 list moved to [`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md), the status history and the frozen list of
Rust error fixes to [`archive/SYNC_SESSIONS_2026-12.md`](archive/SYNC_SESSIONS_2026-12.md).*

---

## The task list — start here (row R, the post-merge worklist)

- **The plan:** [`MASTER_PLAN.md`](MASTER_PLAN.md): the schedule to 0.8.1-rc3 and the final release, and the order in which the rows below are taken. One pull request per task against `main`.
- **Where it stands:** the dates, the schedule and the order of work are in the master plan, not here.
- **The BM Q&A rows** (QA01-QA93; text and evidence in the Q&A tracker outside the repository, status and rank here) are
  all catalogued: the open ones are the QA rows of the three lists.
- **Detail per row:** each deferred finding's `_red.tex` (`moves:` names its row), and the moved rows' detail in
  [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md) under the same id.
- **Which list a new row joins (DG 2026-11-28, 2026-12-09):** v0.8.1 takes, at any reach, a regression (against the
  previous `main`: any visible output, `tex=` included, or an Error count where TeX errs), a silent loss or wrong
  visible content with a corpus witness, a Fatal, what breaks an approach, an open ar5iv or user issue, a security,
  crash, performance or infrastructure item, and a pick DG names. Everything else joins the v0.8.2 list, or
  `LONG_TAIL.md` when it reaches fewer than 200 papers or is synthetic only. An Error or Warning count, markup,
  attributes or a message's wording alone is not content.
- **Tags:** a row carries one mechanism tag after its dash, the class of the mechanism that would fix it: `[binding]`,
  `[expansion]`, `[digestion]`, `[alignment]`, `[math]`, `[frontmatter]`, `[xref]`, `[schema]`, `[post]`,
  `[diagnostics]`, `[io]`, `[css]` or `[perf]` (DG 2026-12-09). A row that closes a GitHub issue names it as `#N`.

  **The worklist — v0.8.1** (at most 1,000 points, DG 2026-12-11; each item: id — [tag] task; weight — easy 1, medium 3,

  hard 5 (2 on older rows); counted as the `  - ID` bullets from here to the next `---`; the groups A-H are the order of work,
  explained in [`MASTER_PLAN.md`](MASTER_PLAN.md) §2.3):

  *A. In review or held: an open batch owns each (the other batches in flight are the open pull requests, `gh pr list`;
  their rows arrive with their fragments):*

  - KRN28 — [math] a single `$` inside a `$$`/`\[` display ends it as TeX does (tex.web §1197), only on the display's
    own frame; 7 Errors for pdflatex's 1; takes 2304.12827 under the Error cap; `tex_math.rs`; `PLAN_KRN28`; 3

  *B. Regressions and Fatals, in this order: a writer takes the next one whose files are free; a row names its brief, or
  says "brief to write":*

  - STALELET — [expansion] a stale column end in `\@let@token` ends an alignment's cell at the first primed formula:
    gastex.sty's top-level `\@ifnextchar&` (:313-318) leaves `&` there, and our definers do not let over it as LaTeX's
    do: 39 papers, 584 Errors since 0.8.0 (math0410050), Rust-only. Cure: `\newcommand`, `\renewcommand`,
    `\providecommand`, `\DeclareRobustCommand`, `\newenvironment` and `\renewenvironment` leave `\@let@token` as `{`
    once their arguments are read (latex.ltx:1229-1261): one local let in `declared_prefix()` (`sect08.rs`); emulated:
    39 of 39 papers at 0 Errors, 185 others byte-identical. NOT "every optional read lets the peeked token": refused in
    review (`\citep` and `\cref` do not peek in LaTeX; it broke `\protected@edef` over `\title`), parked on
    `pk/READERLET-parked`. Minimal input (pdflatex 0 errors, ours 3): `\usepackage{amsmath}\makeatletter
    \def\gas@gobble#1{}\def\gasset#1{\gas@set#1,&}\def\gas@set#1=#2,{\@ifnextchar&{\gas@gobble}{\gas@set}}
    \gasset{Nw=5,Nh=5}\makeatother\begin{document}\section{One}\begin{align*} v'(t) &= T'_a \end{align*}`;
    `RC3_READERLET`, `BRIEF_READERLET`; 2
  - GROUPDEPTHLIMIT — [digestion] no bound on open groups: a loop that only opens groups (`\begingroup`, `\begin{env}`) dies
    of memory after 5-11 s at 5-6.6 GB, where TeX stops at 255 (tex.web §274). Fatal at 10,000 open groups (DG 2026-12-30,
    queue 130; OD 1622) in `state.rs::push_frame`, raised through the stomach's stash; deepest valid file 250 frames. In
    `stomach.rs`: never open beside PARSCAN, CYCLEMOUTHPOS or PICTUREPAR; `PLAN_GROUPDEPTHLIMIT`, `BRIEF_GROUPDEPTHLIMIT`; 3
  - SELFCALLENV — [digestion] IEEEtran's `{LaTeXdescription}` is written as `\begin{description}`, so a paper's
    `\let\description\LaTeXdescription` calls itself through `own_environment.rs::copies_another`: Fatal by memory
    since #1608 (2102.08340; 1 of 24 sampled papers). The class's own `\let` plus a narrow self-call conjunct;
    the general bound is GROUPDEPTHLIMIT; `RC_LOOPEQOOM`, `PLAN_SELFCALLENV`, `BRIEF_SELFCALLENV`; 3
  - CAPTIONHOISTENV — [post] #1674: a `\caption` inside an environment in a float (`figure > quote > center > picture,
    \caption`) leaves an inner figure in the quote and the float without its caption; the `eqnarray` cell case is
    later; `BRIEF_CAPTIONQUOTE`; 2
  - EQNARRAYEMPTY — [digestion] #1671: an `eqnarray` with an empty body deletes the display before it (Perl-origin;
    0802.3762); the stylesheet side of #1672 landed in #1713; `PLAN_EQNARRAYEMPTY` (M1); 2
  - EQGROUPPAR — [digestion] #1672: a blank line inside an open equation group closes it, so the rest of the group is a
    second table (Perl-origin; no text lost); also a `\par` or a skip of 4pt or more after `\begin{subequations}`
    (quant-ph0007111; `PLAN_EQNARRAYEMPTY` M3); 2
  - SINGLES1 — [binding] four mechanisms, one paper each but MDWTABSICOL: titlesec `hang` sets label and separator in
    one box (101 Errors + Fatal); a 2.09 class file's `\@obsoletefile` hands its options on (0909.4399: 18,882 →
    32,620 words); siunitx `S` columns under mdwtab (MDWTABSICOL: 7 papers, 2 Fatal, 2608.04189; `RC2_AMP` group 4);
    svmult defines `\url` only if nobody did. `PLAN_SINGLES1`, `BRIEF_SINGLES1`; 3
  - FOOTMARKSCAN — [expansion] `footnote_number_digits` (`latex_constructs/mod.rs`) fully expands the mark's `[…]` to
    see whether it is a number; after an unclosed `\tablefootmark{` that is the rest of the document and loops:
    Fatal since #1351 (1212.2151). Read it with the reader `tex_footnote_number` uses, output-neutral elsewhere
    (5,312 census papers pass here). Not beside UNICHARPROTECT or TABTEMPLBRACE; `PLAN_FOOTMARKSCAN`; 3
  - SINGLES2 — [binding] four regressions, one or two papers each: a paper's old fvextra lacks the readers minted
    calls (since #1362); `\\` or `&` inside `( )` in a proof.sty `\infer` premise (since #1542); AMS-TeX's prime
    is plain's `\pr@m@s` (since #1591); an AMS-TeX style's own `\align` hands over to `\align@`, absent from our
    pool (since #1608; math0101270). `RC_SINGLES2`, `PLAN_SINGLES2`, `BRIEF_SINGLES2`; 3
  - CASCADE2 — [binding] amsrefs `key={value}*{aux}` (rkeyval.sty:44-50) is not read by `parse_amsrefs_keyvals`
    (`bibtex.rs`): the entry unbalances, 101 Errors + Fatal since #1607 (2210.06595; 3 papers, 232 uses); read the
    group as the value's auxiliary properties, honour `inverted`. Not beside BLXFIELDTAIL; `PLAN_CASCADE2`; 1
  - BLXFIELDTAIL — [binding] a `.bbl` field is digested as a bare `{value}`; a value ending in an argument-taking
    macro meets the group's `}`: two Errors a field since #1201, then the cap (2310.03011: 1,823 → 58 entries,
    17,432 words; ≤ 725 biblatex census papers). One protected tail by (entry type, field) in `biblatex_sty.rs`,
    `bibtex.rs`. Not beside CASCADE2; `RC_REMOVEFIRSTDOT`, `PLAN_BLXFIELDTAIL`, `BRIEF_BLXFIELDTAIL`; 3
  - LSTESCAPE — [binding] listings escapes: the escape's mouth has no line end, so a fancyvrb environment in it
    scans for ever (2 Fatals since #1496, 2410.12375; a mouth property in `mouth.rs`, never a catcode);
    `\begin{lstinline}` is `\lstinline` (words lost; Perl alike); a one-argument `escapeinside=!` loses every `!`
    (2510.12702). With LSTSHORTESCAPE. `RC_LOOPG`, `PLAN_LSTESCAPE`, `BRIEF_LSTESCAPE`; 3
  - LSTSHORTESCAPE — [binding] a `\lstMakeShortInline` character inside an escape of a listing (`escapechar=^`,
    `^\cbox{@cps[Unit]}^` with `@` the short character) starts an inline listing here; in LaTeX it prints the character
    (pdflatex: 0 errors, "@cps[Unit]"). Before LSTINLINECS the text was wrong silently (the `@` lost, an internal name
    and a stray `}` printed); now it is wrong with one Error ("Argument of \lst@temp has an extra }"). Rule (`PLAN_LSTESCAPE` item 3, which found
    the fix first written here wrong): inside an environment's escape `@` is a letter and `=` other (listings.sty:404,
    :2206), the other short-inline characters stay active; part of batch LSTESCAPE; witness 1803.10228; 1
  - CYCLEMOUTHPOS — [digestion] two false loops: the stomach's cycle guard takes thousands of equal lines for a loop
    (FINITEREPEAT, CYCLEINPUT; 2212.12207) — fold the positions of every Mouth into its span salts; the gullet's guard takes
    a 200-token argument of period 2 for one (2105.14066, 2111.01722) — `cycle_guard.rs::detect` `need(w)`. In `gullet.rs`
    and `stomach.rs` (never open beside GROUPDEPTHLIMIT, PARSCAN or PICTUREPAR);
    `PLAN_CYCLEMOUTHPOS`, `PLAN_CYCLEGUARDW2`; 3
  - FINITEREPEAT — [diagnostics] a picture with thousands of identical path lines (matplotlib, tikzDevice) ends in "Infinite
    digestion loop" (2212.12207, 2412.12807, 2110.10556, 2610.13704): the guard sees equal tokens and not that each comes
    from a later line, as the macro guard does (OD #538). Its fix is CYCLEMOUTHPOS; 2
  - PICTUREPAR — [digestion] #1698: a blank line inside a `picture` set inline in a paragraph splits the drawing in two
    (shared with Perl; 1503.05306: two drawings in 32 fragments); `PLAN_PICTUREPAR` (a frame mark `lx@hbox@list` and a
    clause excluding `DISPLAY_BOUND` frames; after EQNARRAYEMPTY, same file `tex_paragraph.rs`; also `stomach.rs`: never
    open beside GROUPDEPTHLIMIT, CYCLEMOUTHPOS or PARSCAN); 2
  - PSCUSTOMBODY — [binding] #1699: the body of `\pscustom` is dropped without a message (Rust-only); the `wmf:` special is
    empty in the PDF too; one Warning per `\pscustom` (`PLAN_PICTUREPAR`); 2
  - UNICHARPROTECT — [expansion] a character declared by `\DeclareUnicodeCharacter` is an ordinary macro (`sect08.rs`),
    `\protected` in LaTeX (utf8.def:157-193): siunitx's `°` → `\degree` → `°` loops (3 papers, 34,639 words;
    2112.05804). The flag AND the case-mapping site (`latex_constructs/mod.rs` `active_char_kept`) in one pull
    request, else Cyrillic `\MakeUppercase` regresses (2102.07551). `RC_DEGREEDECL`, `PLAN_UNICHARPROTECT`; 3
  - FLOATCENTER — [schema] a box built inside a capture (`{center}`, `\parbox`) inside a float is judged against the
    capture, so a minipage of sub-floats becomes `logical-block`: invalid `ltx:block` (3 Errors) or panels cut
    from their sub-captions silently; since #1556 (2008.11713). One filter in `block_insertion.rs::insert_block_as`;
    it switches a common figure shape's markup: judge on rendered pages. `PLAN_FLOATCENTER`, `BRIEF_FLOATCENTER`; 3
  - PSTNODEBAREINPUT — [binding] an extension-less `\input pst-node` met while definitions are read takes the raw file past
    our binding, and the later `\usepackage{pst-node}` loads nothing: `\@ifpackageloaded{pst-node}` is false where latex
    says true, `\lx@pst@fnode` is undefined and an `\ncput` label has the raw zero-width form, with no Error (0.8.0 alike).
    Eleven TeX Live generic files input it so (pst-solides3d, pst-mirror, pst-rputover, pst-jtree, pst-cie, pstricks-add,
    pst-bspline, pst-bezier, pndraw, pst-magneticfield, pst-solarsystem); Perl tries `<name>.tex` first for a type-less
    request (Package.pm:2096-2097). Suspected site: `content.rs` `input()`, the plain content branch, which hands
    `input_definitions` the bare name. Minimal: `\usepackage{pst-solides3d}\usepackage{pst-node}` against
    `\usepackage{pst-node}` alone (the plan's `d13_solides_then_node`, `d13c_node_only_CONTROL`); 1
  - AMSREFSCOMPOUND — [binding] amsrefs compound fields (`book={title={…}, editor={…}}`, `conference`, `translation`,
    `reprint`) stay one raw `bib-data`, none of their words printed (Perl alike): 65 of 268 amsrefs papers. A
    recursive key-list parse in `amsrefs_sty.rs`, print rows in `make_bibliography.rs`. v0.8.1 by DG 2026-12-30;
    after CASCADE2 (same loop); `PLAN_AMSREFSCOMPOUND`; 3
  - ARABTEXUTFNOTEARG — in utf8 Arabic text `\footnote\cs` or `\marginpar\cs` with an unbraced one-token argument is
    read to the next `{` (`arabtex_sty.rs`, the `##1##{` wrapper): `\def\fn{note}` … `في \footnote\fn من` in `RLtext`
    is 1 Error and a lost paragraph break where pdflatex and main have none; inside `\RL{…}` the note is lost. Fix:
    `\@ifnextchar[` and an undelimited argument. No paper among the 15 converted; 1

  *C. Studied, brief to write (regressions, Fatals and lost text first):*

  - LOSTBIBHOOKREG — [binding] a paper's guarded `\bibliography` prints no list when its guard is fed by
    `\preto{\cite}{\stepcounter{…}}`: the hook on the locked `\cite` is lost, and since #1608 the document's own
    `\bibliography` stands, whose guard reads 0 (2302.09992: 30 entries; Perl prints the list). `\preto`/`\appto`
    open no window on a call-owning locked binding (`etoolbox_sty/join.rs`); the full cure is PRETOWRAP (v0.8.2):
    a narrow one here or a ruling to wait; `RC_LOSTBIB` A1; 3
  - FATALSHRUNK — [diagnostics] papers Fatal in both full runs whose page is now empty: 10 of 18 convert on 31 Dec (the
    eight plain TeX papers in Russian keep one Error that TeX has too). Left: `\arab@insert` in arabxetex papers
    (2012.11204, 2206.04503), an old l3keys the paper ships (1303.3705, 1305.2825), an old xparse (2010.13675), a lone
    `$` (math0103239), 99 Errors and the time limit (math0304384), 1807.06490; `BRIEF_RC_FATAL2ND`; 2
  - NEVERREACHEDFALSE — [diagnostics] a 180 s limit met in digestion says `\begin{document}` was never reached, which
    is false, and nothing is salvaged (2408.05811, 2603.23669); with TIMEDIGEST; `RC_FULLRUN_POST`; 1
  - VCLSABSTRACT — [frontmatter] `vc.cls`: `\renewenvironment{abstract}{\Collect@Body…}` before `\begin{document}`
    loses the document root (2405.19056, was 4,978 words); `RC_FULLRUN_POST`; 3
  - IMSARTPROOFITEM — [binding] `replay_class_environment_begin("proof")` (`sect05.rs`, called from `amsthm_sty.rs`)
    runs imsart.sty's `\trivlist\item[…]` for its effects and keeps the meanings but no counter values, so an
    `\item` in a proof steps a nameless counter: 0 → 135 Errors against 0.8.0 (2606.00181). Keep `\item` out of
    the replay (`keep_out`); `NEXT_SMALLFIX11`; 1
  - LOOPEQ — [digestion] a document's `\endequation` ending in `$$`: inside our `{equation}` the `$$` runs
    `\end{equation}` again (`sect07.rs:361-378`, `own_environment.rs`): 6 papers Fatal since #1608. Check first
    whether SELFCALLENV's rule covers it; `RC_FULLRUN_LOOP` B; 3
  - LOOPCITE — [binding] cite loops: kluwer's `\inlinecite` = `\citet` over borrowed natbib while the paper says
    `\def\citet{\inlinecite}` (2 papers since #1562; 0711.4475; use natbib's private leaves; audit solarphysics,
    kapproc, crckapb); biblatex saves the `\cite` in force, an icml binding's being `\citep{#1}` (6 papers since
    #1614; 2503.13570; a private copy of the kernel `\cite`). `RC_FULLRUN_LOOP` C, D; `RC_FULLRUN_TIME` B; 1
  - AMSPPTREFSFONT — [binding] amsppt's `\Refs` opens a group and runs `\refsfont@` (amsppt.sty:856, 870); ours keeps
    a font leaked from the body, so every reference is garbled since #1582 (math0404177). Whether the 8pt size may
    show on every amsppt reference needs DG; `RC_LOSTBIB` B; 1
  - NATHBIND — [binding] nath.sty has no binding: five papers end in a Fatal (1402.0613, 1206.0321, 0709.4185,
    2511.15558, nlin0401014); 2511.15558's is our array cells ignoring a redefined `\@arrayclassz`; plan: a binding on
    amsmath (a 20-line stand-in gave 0 Errors on three witnesses); `RC_NATHBIND`; 3
  - CAPMEMO — [binding] memoize.sty read raw: `\pdf@draftmode` and `\pdf@system` (pdftexcmds) are undefined, 1,000
    Errors and a Fatal (2605.03102, 766 pictures); three parts in one batch: the pdftexcmds names, seven
    `XGeneralText` readers in `pdftex.rs`, memoize bound to `nomemoize.sty`; `RC_CAPMEMO`; 2
  - JMLRHEADINGNOTES — [frontmatter] `\jmlrheading` shows as "† † heading: 22 2021 1- 2/21;Revised …" notes (2102.03324,
    2003.00982, 2210.07893); three definitions write that `ltx:note[role=heading]`: jmlr2e's (`jmlr2e_sty.rs:62-65`),
    jmlr.cls's (`jmlr_cls.rs:146-149`) and jmlr2e's `\ewrlheading` (`jmlr2e_sty.rs:74-77`; its binding's witness
    1802.03976); one fix for the three; newer `jmlr2e.sty` copies give
    `\jmlrheading` seven arguments where we read six, so the author list becomes the first body paragraph; three shapes
    wait for DG (queue 86); `RC_JMLRHEADINGNOTES`; 3
  - BIBCITEBOUND — [binding] the next batch on `\b@<key>`: a writer of its own shape whose binding vouches for it, PASJ
    (pasj01.cls:1619-1645 `{author}{year}`; 2311.01721, 1108.5982, 1201.5075) and mnras_cite.sty:37 / general_cite's
    `\bibitem[A<Y>]` (astro-ph0003324, 0806.2232, 0911.1888), still prints "?"; takes PASJCITE; 3
  - TIKZMARK — [binding] `remember picture,overlay` with tikzmark `pic cs:` coordinates collapses into a stray picture
    below the table instead of boxes around its cells; ar5iv issue 234 (2008.02215); 3
  - COLORBRACKET — [binding] the raw `pagecolor.sty` gives `\pagecolor` one argument, and our colour bindings set a
    background through the user-level `\pagecolor[model]{spec}`: an Error per coloured cell, a black cell and
    `gray].8` as text (2309.17333: 45 cells; 2 papers; Perl alike). An internal alias for the bindings' own calls
    and a locator on the Error (`color_sty.rs:371`); `RC_COLORBRACKET`, `BRIEF_COLORBRACKET`; 1
  - EQNNUMARGS — [math] imsart-family `\eqntext` redefines `\@eqnnum` with two arguments that eat latex.ltx's
    `\stepcounter{equation}` after it (latex.ltx:15795); ours has nothing after it: 10 Errors (1 paper).
    `sect07.rs:807`; `RC_SINGLES2` L; 3
  - MAKETITLETHEFOOTNOTE — [frontmatter] a refused class `\maketitle` loses its closing `\renewcommand\thefootnote`:
    symbol marks for notes 1-13, and `Counter too large` since #1555 (1609.04982; Taylor & Francis classes, 41
    census papers); also `mark="$\star$"` as TeX source in an attribute. `RC_SINGLES3` Q; 3
  - EMPHEQLEFTLABEL — [binding] a `\label` in empheq's `left=` is taken as row 1's: `Multiple \label's`, the label
    lost (2412.14002); `empheq_sty.rs`; `RC_SINGLES3` R; 1
  - PICTEXFLOATWALK — [perf] the figure model's walk at a float's close (`annotate_float_line` → `sized_things` →
    `holds_words`) does an attribute lookup per node over PiCTeX's thousands: 2 papers at the time limit, 34,456
    words (1211.2024; since #1115); the time varies 15-180 s on one binary. Measure on the bench build first;
    `RC_TIME2`; 3
  - IOPLPPT — [binding] no binding for the `ioplppt` class (`\eqnobysec`, `\submitted`, `\review`, `\Or`, `\ii`,
    `\fref`, `\sref`, `\eref`): 23 census papers (hep-ph9602260, 30,547 words); build on `iopart_cls.rs`;
    `RC_SINGLES`; 3
  - HREFRENEW — [binding] a paper's own renewed `\href` is refused under the ar5iv preload (1910.03865; old, not a
    regression); repro `t/href2.tex` of `RC_LOSTTEXT`; 1
  - AUTONUMBRACKET — [binding] a paper's `\def\[#1\]{\begin{align}#1\end{align}}` followed by autonum: our binding
    re-makes `\[` as `equation*` at begin-document (`autonum_sty.rs:35`), so each `&` errs and the rows collapse
    (10 papers, 1912.07104; since #1403). Undecided: pdflatex errs on the minimal file in one pass; run it twice
    (autonum.sty:358-366 picks `align` from the aux file) and on one whole witness first; `RC2_AMP` group 3; 1
  - VALCORE — [post] #1659, #1660: only MathML Core in formulas (DG 2026-12-30: v0.8.1). Table attributes become classes and
    two custom properties, `mathvariant` other than `normal` on a one-letter `mi` becomes a class or Plane 1 text;
    LaTeXML.css and ar5iv-css get the rules first (0709.3722, 1411.7813); `align` on `mtable` stays until MTABLEALIGN. With
    it: a matrix or `cases` nested in `split` has no column gap in Chrome today (descendant selector on
    `columnspacing="0pt"`); 5
  - VALHTML — [post] #1668, #1669, #1666: no block element inside a `<span>` or `mtext`: Perl's `$context` protocol
    completed for the five templates that ignore it (1801.09686, 1303.6710, 2301.03290); stage 1 before the freeze; 3
  - INTERTEXTPARS — [post] #1670: `\intertext` holding two paragraphs keeps the first only; the hoist takes every child
    node. Whether the text becomes blocks between two tables is DG's (the span-table model); 2
  - MAINFILEPICK — [io] #1680: a macro or fragment file is converted in place of the paper (three causes: two shared with
    Perl, one ours); needs a pick-diff over a population before it lands; 3
  - EMPTYINPUTINFO — [diagnostics] #1681: an input with no content converts clean (DG 2026-12-30) and says so in one Info; 1
  - C1CHARS — [io] #1695: bytes 0x80-0x9F of an undeclared 8-bit input reach the page as C1 control characters (Rust-only
    for raw bytes; Perl writes a space; `mouth.rs` `decode_char`); parent question UNDECL8BITENC; 2
  - UNDECL8BITENC — [io] a non-UTF-8 source with no inputenc decodes its bytes as Latin-1, not as the current font
    encoding's slots (babel russian → T2A, whose 0xC0-0xFF order is cp1251), so a cp1251 article is mojibake; TL 2025
    pdflatex stops on it ("Invalid UTF-8 byte"), TeX of the paper's era printed Cyrillic; ar5iv issue 91 (1412.6757); 2

  *D. To study first (classes of the full run nobody has explained):*

  - RC2UNSTUDIED — [alignment] groups the `&` and `\endgroup` studies left unstudied: minted escapes (5 papers,
    2106.02623), `` \` `` and `\tabfill` in tabbing (6), siunitx `\qtyrange` under revtex4-2 (2), usenix
    `\origlstlisting` (2), frame `\lx@@cite` in a cell (5; 1811.00141 half shrunk), frame `\bgroup` (4), `\subfile`
    frames (3; SUBFILEENDWRAP?), nine `\lx@hidden@cr` frames, twelve singles; `RC2_AMP` (d), `RC2_ENDGROUP` (d); 3
  - FULLRUNCASCADE2ND — [digestion] unstudied groups of the 98 cascade papers: `MathField` taking one expanded token
    where TeX opens a group (1806.00468; since #1593; MATHFIELDSTART); "readBalanced ran out of input" (3 papers,
    #1605-#1607); two `listingline` papers (#1559/#1560); an `S`-cell paper MDWTABSICOL does not explain
    (2104.00241); six `\endgroup` papers; 43 already Fatal before #1387; `RC_FULLRUN_CASCADE`; 3
  - FULLRUNERRMSG2ND — [binding] unstudied Error classes of the full run: `Counter too large` in iopart, aa, sn-jnl,
    mn, dmtcs-episciences (Taylor & Francis is MAKETITLETHEFOOTNOTE); `latex:amsmath` (59 papers); siunitx `N/N`
    (5); `\bibliographystyle` with `natbib2.sty` (1708.05789); two `\documentclass` files and no `00README`
    (2402.11337); raw `babel.def` `\BabelText` (1602.05228); `RC_FULLRUN_ERRMSG`, `RC_FULLRUN_ARGS`; 3
  - FULLRUNLOOP2ND — [digestion] loop Fatals of the full run still there on 0.8.1-dev (31 Dec; the nine `\fi` pushback
    papers and the four PSTricks ones convert): "Token list limit" (2112.05804, 2112.05631, 2601.02609, clean in
    November), tcolorbox digestion loops (2410.12375, 2501.08120), 1807.06490; neither Fatal names a source line or
    prints under `LATEXML_DEBUG_FATAL`; `BRIEF_RC_FATAL2ND`; 3
  - FULLRUNTIME2ND — [perf] time Fatals of the full run not placed: nine papers that need 116-127 s on an idle core;
    `RC_FULLRUN_TIME`, `RC_TIME2` (1010.0161 is cured by #1719; `\x@protect` is ROBUSTFORMAT, 0812.1376 SVGNEST); 2
  - FULLRUNPOST2ND — [post] `Fatal:post` papers of the full run, all still there on 31 Dec: 441 nested TikZ clip groups
    (2609.21508), 175 `ltx_nestedsvg` groups (1410.8542; SVGNEST), axodraw's own `\Line` with a width argument against
    our 4-argument binding (nucl-th0412041), the memory limit (2309.06371, 1710.10343), 2,695 formulas past the time
    limit (0908.1393); a net for depth is queue 93; `RC_FULLRUN_POST`, `ADV_DEEPTREE`; 3
  - TAILLOSSM6M9 — [binding] four located causes of a lost document tail: amsppt internals (3 papers), a shipped
    `thmbox.sty`, a shipped `prbplug.sty` using `\everydisplay`, a listing with `(*@ @*)` escapes; `RC_TAILLOSS`
    M6-M9; 3
  - LOSTRESTFRONT — [frontmatter] frontmatter text nobody claims after the full run: 34 papers, 1,136 words, four
    families named in the report; also unread 1107.1176 (1,059 words), 1704.00424, 2209.08673 and 40 unclassified
    papers (2,792 words); `RC_LOSTREST`; 3
  - OLDTLGUARDS2 — [diagnostics] "TeX Live compatibility" fails on 2022-2024:
    `biblatex_numeric_after_a_binding_that_loads_natbib` (2022, 2023), `lists_follow_their_style_a_to_m`, `captions_floats`,
    `a_class_passes_its_own_keys_to_geometry` (2022), `class_bindings` (2023), `cross_references`, `macro_state`,
    `sectioning_frontmatter` (2022, 2023), `aastex6_author_subsubsubsection` (2022-2024),
    `streaming_matches_eager_on_complex` (2024); two entries of the known list pass again; 3

  *E. Older rows nobody holds:*

  - AUMK — answered marks hidden on both sides: the kernel `\author` whose own lines answer its names' marks (`kernel_author_lines_answered_marks_hidden_red`, as Perl), its authblk sibling (`authblk_author_line_answers_one_mark_red`), authblk's own `\author[1]`/`\affil[1]` generated marks dropped (`authblk_labelled_marks_dropped_red`, as Perl) (P4b2b, revP4b2b); llncs `\inst` names whose marks a macro prints hide the institute's marks too (`llncs_inst_names_macro_marked_institute_marks_hidden_red`; P4b4a: 1803.02579, 2201.04974, and CL166's seven: 0807.2091, hep-th0502229, 2412.12966, 0706.0112, 0803.2400, 0808.1862, 2508.08560's name marks); 3
  - PERF — the perf + RAM pass, remaining levers (task 346) — DG 2026-11-12: after the merge (each bundle's cost bar ≤ +0.5 % blocks slowdowns); RAM witness 2605.17422 (4.04 GB peak RSS; Fatal:oom at the fleet worker's address-space limit in runs 368 and 375); 5
  - AR5IV — ar5iv tracker: every open issue (146 on 2026-12-30) has a row or a verdict; a close only after the
    reporter's complaint is checked in the rendered page (the strict check); detail `perfect_kernel/OPEN_ROWS.md` § AR5IV; 3
  - IMGINTENT — image sizing keeps the source's width intent (issue #721): the batches left and their state are in
    `parity/FIGURE_MODEL.md` §7 (LINE-PAGE on `pk/D4LINEPAGE`, FRACTION-FOLD, FRACTION-INLINE, then ROWS, PANELS, CSS,
    ALIGN, ROTATE); too large to finish before rc3: what does not land moves to v0.8.2 with this row; 5
  - WINSTORE — (DG 2026-11-18, issue 775) the Windows binary ships unsigned: SignPath Foundation declined our free-signing application (re-apply once in heavy mainstream use) and paid signing is out (DG 2026-11-16). Plan: a Microsoft Store MSIX package (Microsoft signs it at certification; registration is free) with a `windows.appExecutionAlias` so `latexml_oxide` runs from any terminal, built in `release.yml` from the same executable as the Releases zip; the publisher (arXiv or DG) is decided with the Store account; the code signing policy then names the signed channel. Still open on the issue: whether the reporter saw SmartScreen, Smart App Control or a Defender detection — post-v0.8.0 (0.8.x); 3
  - HEALTHYAB — a standing healthy-paper A/B before each bundle merge or fleet swap: a fixed, holdout-free sample
    stratified over all arXiv years (~10k, `kit/pop.py`), base vs candidate on the error-free rate, content kept,
    semantic markup and byte identity. The 2605/2606 sandbox reruns cover only 2026 idioms and a batch's own A/B only
    its construct; the v0.8.0 regressions sat in older idioms (1990s AMS-TeX, amsppt copies, sig-alternate, easytable)
    and only the full run caught them; 3
  - CORTEXEAGER — (DG 2026-11-25: keep for now) `cortex_worker` converts eager-first and reruns under streaming only
    on a memory stop at the restart watermark, where the CLI streams from the start when the source projects over the
    fuse (`resolve_streaming`, `projected_source_bytes` in `streaming_restart.rs`): the eager pass costs 46 s, 37 %, on
    NLCT (CORTEXRSS round 1). With it: the worker's box-cap and fuse Fatals say "raise that ceiling" where its watchdog
    line names `--max-rss-mb` (record the flag's name beside `MEMORY_CEILING_MIB`, `stomach.rs`; CORTEXRSS review); 3
  - RENDERCMP — the HTML-against-PDF comparer flags falsely on 43 % of 206 papers (word detectors, small figure shots,
    flattened-EPS pairing): fix those, then five whitelist candidates for DG; tool in the kit (`kit/rendercmp/`),
    history in the reports `2026-11-26_RC{1,2,3}_*`; 3
  - WINPDFFALLBACK — on Windows with ImageMagick and Ghostscript but neither mutool nor pdftocairo, a PDF over the SVG
    threshold is left unconverted (no `imagesrc`): the `magick`/`gs` fallback after `convert_pdf_via_pdftocairo`
    (`latexml_post/src/graphics.rs`) is the only path left, and no test exercises it there. Windows CI
    46148119295 showed it in `a_vector_render_is_cropped_at_its_density`, whose PDF rows now SKIP visibly without a PDF
    rasterizer; a Windows run with the fallback's own log is the first step; 1
  - MATHNEWLINE — [math] `\\` inside inline `$…$` is dropped silently, joining the neighbours into one row (pdflatex
    breaks the line); SHARED with Perl; ar5iv issue 458 (2302.09133 Algorithm 1, one 4,070 px line); 2
  - ARSCSSMINFONT — [css] a `\tiny` table is `font-size:50%` (article's; A&A's is 8pt, aa.cls:481, 1611.02036, and 46
    bound classes differ: DOCPTSIZE) and unreadable on screen. The engine half is done: every relative size is also
    `--ltx-font-scale` (OD #1333). Left: a minimum font size below 0.7em, measured on real pages, in ar5iv.css only
    (DG 2026-12-11: "0.7em maybe too large"; 0.6rem measured with ar5iv-css 0.9.8), DG's word on the floor, the
    ar5iv-css release and the bump of `tools/ar5iv-css.pin` (0.9.14); ar5iv issue 163; 1
  - OVERPICNEGPUT — [binding] an overpic `\put` at negative y followed by `\vspace` reserves no space below the picture, so the
    labels overprint the caption (1611.08097 S5.F2 Domain/Basis/Signal rows, S7.F3 "heat kernel"). Minimal:
    `\begin{overpic}[width=\linewidth]{x}\put(0,-9){Basis}\end{overpic}\vspace{10mm}\caption{c}`. ar5iv issue 361. (Merges
    PUTBELOWSPACE.); 2
  - LISTINGFONTSIZE — [css] a listing whose source sets a small font (`\scriptsize`, 70 %) renders at about 8 px on ar5iv:
    ar5iv.css `.ltx_listing .ltx_listingline{font-size:.7rem}` compounds the 70 % on the inner `ltx_text` spans (2203.07814
    "Example Input/Output"; ar5iv issue 268); 1
  - MINTEDESCAPEUNKNOWNLANG — [binding] in a minted language listings has no definition for (a Pygments lexer listings
    lacks: `pasp`, `coq`), no comment is known, so `mathescape`'s `$…$` in a comment prints as code: 2308.02944's
    `#query digit(0, 4). % $\mathbb{P}($digit(1, 4)$)$` (5 formulas MAIN1353 drew with listings' reading, which made
    2402.14485's Coq `Commute $0 -=> … $0)` math and an Error). Fix shape: comment delimiters for the Pygments lexers
    arXiv uses, or the frozencache's `\PYG{c…}` spans; 2
  - PUENCERA — [binding] a document's `\i`, `\H`, `\ae`… defined before `\usepackage{hyperref}` survives, where hyperref's
    puenc.def redeclares it as a PU text command (`\def\i2{\frac{i}{2}}` then `Luc\'\i a`: ours "Luc\́frac{i}{2}a", pdflatex
    "Lucía"); Perl the same. Era-dependent: hyperref loads puenc.def only under `unicode=true` from 6.80f (2010-02-21,
    ChangeLog.txt:1092) until 2021-02-04 (:390, unicode true by default), so the redeclaration is right only for 2021+
    hyperref or an explicit `unicode` / `pdfencoding=unicode|auto`. DG 2026-12-20: gate on the paper's era
    (`state::source_date_epoch`, cf. util/msc.rs): 2021+ or an explicit option applies it, an unknown date keeps the
    document's definition; v0.8.2 if the gate does not fit v0.8.1. Witnesses 1709.02761 (2017,
    `\renewcommand{\H}{\ensuremath{\mathrm{H}}}` before hyperref: an ungated fix gains 2 Errors), 2102.02847 (Feb 2021, era
    ambiguous; 1 Error). Code (ungated) on branch `parked/REGTAILST-M2`; 3
  - BOXPLACE — [document] where a box stands is not how its text is aligned; floatrow's wrap width; 2
  - VCENTER — [math] `\vcenter` is a `\vbox` (Perl alike; 1 % of papers use it themselves): diagrams in equations stand half their height too
    high, fences around them come out twice too tall, hand-made relations fall apart; 5
  - TIMEDIGEST — [reliability] a time limit reached while reading leaves an empty page, where Perl keeps what it has
    read; needs a ruling; 2
  - FIGUNEQUALROW — [figures] a box or `\mbox` of images of unequal sizes, or in rows of unequal counts, owns no row until
    both stylesheets read `--ltx-panel-width`: LaTeXML.css does (:1258-1284), ar5iv.css waits for its release and the
    bump of `tools/ar5iv-css.pin` (0.9.14; FIGURE_MODEL.md §5.3, §7 batch 5). Then drop `Rows::keep_their_scale`
    (`latex_constructs/panel_rows.rs:939`) and the two inline styles of `base-styling`; 1106.0319 Figs 3-12, 1310.5623
    Fig. 4; 1
  - FIGSCALEDROW — [figures] a line of scaled or turned boxes (`\resizebox{w}{!}{\rotatebox{90}{…}}`) stays a paragraph
    (`line_pieces`, `panel_rows.rs:615`, :658): one that does not fold keeps its transform, whose offsets a `max-width`
    on a cell's image breaks. LaTeXML.css exempts images under `.ltx_transformed_inner` (:218); the row can be made once
    ar5iv.css does too (its release and the pin's bump) (1207.2455 Fig. 3). So does a lone
    `\resizebox{\hsize}{!}{A B C}` in a float with no exact line, which does not fold (2602.19755 Figs 3, 4, aa.cls); 1
  - TEXTCMDOVERGLYPH — [expansion] a document's own `\ProvideTextCommand{\DJ}{OT1}{[own DJ]}` or
    `\DeclareTextCommand{\th}{OT1}{[own th]}` loses to the built-in glyph: pdflatex prints "[own DJ]oković, [own th]orn",
    ours "Đoković, þorn" with 0 errors, as Perl (`text_command_may_define`, sect08.rs, keeps a defined `\DJ`). Seen in the
    shapes of 2501.00574, 2503.02787, 1910.04982; 1
  - PSFILEORIGIN — [picture] a `psfile=` special inside a picture is not placed as dvips' special.pro places it: size 0
    as TeX, moved by `hoffset + llx*hscale`, `voffset + lly*vscale` (bp), with `angle=` the rotated box's corner
    (`\lx@special@graphics`, `tex_file_io.rs`); outside a picture nothing changes (OD #1282's sentence narrows to running
    text; was PICCAPSPILL); 1

  *F. Held by another session (do not start; ask DG before taking one over):*

  - HSSBOX — [digestion] a box narrower than its content records its alignment and that it overflows; takes RULEBOX, both
    rows of that id (WORKLIST_v0_8_2.md: the d'Alembertian square and a `\QED` box, ar5iv issues 207, 316; LONG_TAIL.md:
    amsthm's `\openbox`); with it HSSRULE: a `\rule` between negative `\hspace`s is drawn in the wrong place (Young
    diagrams, 2402.04500); branch `pk/HSSBOX` (another session; 7 commits, last moved 2026-12-26, no pull request); 2
  - PICAUTO — [digestion] a bare picture command outside `{picture}` (`\noindent\line(1,0){200}\\`) auto-opens an
    `ltx:picture` that swallows the rest of the paragraph (8 stacked foreignObjects); TeX's `\line` there is `\@hline`'s
    `\vrule`; SHARED; ar5iv issues 180 (1011.3840), 443 (2312.14226: the whole title becomes an SVG). With PICAFTERIMG:
    an auto-opened picture takes only picture elements, an object that advances ends it, and the label right after an
    image is placed on it (OD #1323's `picture_line` rule, whose own witnesses must not move); work in progress on `pk/PICAUTO` (another
    session), stopped 2026-12-26, unbuilt; 2
  - GLYPHWIDTH — [engine] a measured math character takes the size of the first font table that holds its Unicode character: `\to` 5.0pt
    for 10.0, `\cdots` 7.5 for 13.3; 62 of 264 commands; Perl alike; the accents are done (GLYPHACCENT); 3

  *G. The release:*

  - ARXIV — the full arXiv rerun on the rc3 head (about 2.96M papers, about 3 days; needs DG's go, DG 2026-12-30: one
    more full run before rc3, after the last shared-mechanism merge); the last complete one is of 2026-12-26 on
    871a28e0b; its new Error and Fatal clusters are classified into this list; 5
  - REL — a release: the steps of `docs/release/RELEASING.md`; at the 0.8.1 promotion refresh the publish table of
    `docs/release/CRATES_IO_PUBLISH.md:27-36` (it still lists the 0.8.0 line) with the new sibling versions; 3

  *H. Last, if rc3 has room (DG 2026-12-30); else to v0.8.2 with their plans:*

  - FIGADJUSTKEYS — [binding] `\includegraphics[width=.95\linewidth,left]` (adjustbox's keys): the stated width is
    lost when the key list holds `left`/`right`, so sub-figure images are drawn at their natural size (ar5iv
    1910.06711 Figure 1: 218 px for about 395). Re-convert on main first; end of the list (DG 2026-12-30); 1
  - SUBFILESCLASSMAIN — [binding] `\documentclass[main.tex]{subfiles}` as the top-level file does not read the main
    file's preamble (`subfiles_cls.rs` uses OmniBus): every preamble macro and package is missing (2604.07242: 101
    Errors and a Fatal, never good; the one known paper, 0 of 47 census papers; Perl raises an Error by design). LAST
    in this list (DG 2026-12-30); to v0.8.2 with its plan if rc3 has no room; two questions for DG open (a missing
    main file; the main file's title); `PLAN_SUBFILESCLASSMAIN`; 3
  - CELLGROUPREST — [alignment] 13 papers still end a cell group badly after CELLRELAX and TABLENOTECR, each unchanged
    by both (same XML before and after): 1204.0028 (6 Errors), 1404.6546 (Fatal; 50 Errors on 0.8.0), 2104.14025 (67;
    a siunitx `S` table whose frame is `\lx@hidden@cr`), 2302.00761 (Fatal; 4 Errors on 0.8.0), 2601.00820 (Fatal; `S`
    table), 2603.14649 (19), astro-ph0403463 (Fatal), 0902.3958 (375), 1102.2782 (Fatal), 2402.09595 (Fatal, 1001),
    2211.11139 (13), 2304.01357 (21), 2305.17753 (18). All but the two marked are 0 Errors on 0.8.0 (astro-ph0403463: 1),
    and ten have fewer words than there (2402.09595: 15,351 for 176,008). Second mechanisms, not root-caused;
    `PLAN_CELLGROUP3` §4 (its 2102.05079 and 2601.13302 are clean on main); 3
  - TITLEPAGENEWCMDRAWCLASS — [frontmatter] `\newcommand{\@maketitle}` of a class read raw with no binding is refused as
    "already defined" though no file defined it: every author and affiliation lost, 0 Errors, no Warning (hep-ph0503292,
    `cjpsuppl.cls:199`); inside `\maketitle` over ucthesis, boek, rapport3 and slides a regression against 0.8.0. Fix:
    `title_page_reading::no_title_block_here` also where no class binding serves the class (batch READERLET); 2
  - FMNOTELABEL — [frontmatter] a `\label` inside an author's footnote drops the note (Paoluzzi and Zimmermann's
    shared note in the study's `a01`); 2 papers; the emitting branch of `frontmatter_api.rs:1551-1557` shows how the
    label is registered; `RC3_FMNOTEDROP` F1; 1
  - LSTINPUTCAPTION — [listings] `\lstinputlisting[caption={…long…},label=…]{f}`: "Argument of \lstinputlisting has an
    extra }", 7 Errors and 624 listing lines lost (2611.31924); not root-caused; with LSTESCAPE; `RC3_LISTFALL`; 1
  - OVERLAYBASE — [binding] a paper's class that loads a class we bind and TeX Live lacks (`elsart5.cls` over
    `elsart`) is read raw over a binding without the real class's internals: 40 papers lose their addresses, 23-27
    Errors each, since #1491 (cond-mat0605226). "It loads the bound file" is a verdict only where TeX Live has that
    file; else the names test decides (`own_file.rs`, `content.rs`); `BRIEF_OVERLAYBASE`; 3
  - ROBUSTFORMAT — [expansion] a plain TeX or AMS-TeX document gets LaTeX's robust wrappers since #1593, so
    `\let\<\negthickspace` ends in an undefined `\x@protect` and a Fatal (hep-th9311040, nlin0010018); no wrapper
    while the format is not LaTeX (`dialect.rs`); with it `\medspace` and `\[` of the AMS-TeX pool;
    `BRIEF_ROBUSTFORMAT`; 3
  - SVGNEST — [post] a picture nested in a picture's text builds its page again (regression against 0.8.0);
    `LaTeXML-picture-xhtml.xsl`, `latexml_post/src/svg.rs`; `BRIEF_SVGNEST`; 2
  - CLASSTHANKSREPLAY — [frontmatter] a class that writes its own title-block footnote ("* Corresponding author
    (email: …)") loses it in the title-page replay: 104 papers of the Science China family, one more loses
    `\contributions` (suspected #1611); `sect05.rs`, `cited_title.rs`; `BRIEF_CLASSTHANKSREPLAY`; 3
  - TITLEFNMARKS — [frontmatter] after a class's own `\maketitle` the body's footnotes carry the marks `\maketitle`
    leaves in force; `sect05.rs`, after CLASSTHANKSREPLAY; `BRIEF_TITLEFNMARKS`; 3
  - SINGLES6 — [binding] four small corrections: plain TeX's `\proclaim` lost its period, the jmlr binding loads
    algorithm2e where the paper's class does not, `\cprotect` with a braced command, `\thmt@original@<env>` under
    thmtools; `BRIEF_SINGLES6`; 3
  - SINGLES8 — [binding] five regressions of one binding each: `\mag` and `[paper]` under aa without a class file (62
    papers), Solar Physics' `\sep` in `\institute`, `amams.sty`'s restated `\align`, collcell without etoolbox;
    `amstex.rs` after ROBUSTFORMAT; `BRIEF_SINGLES8` (the first replaces row AAGEOM, `RC_FULLRUN_BRACE` 3); 3
  - SINGLES9 — [binding] natbib's `\ifNAT@par` starts true (a document's own citation command loses its parentheses),
    a paper's patch of llncs' `\tableofcontents` and that class's "Table of Contents", `pst-key`; `llncs_cls.rs` after
    SINGLES1; `BRIEF_SINGLES9`; 3

---

## Silent-loss inventory — blocks the 98 % claim (user 2026-10-18)

Moved 2026-11-09 (SYNC1b) to its own living worklist, [`perfect_kernel/SILENT_LOSS_INVENTORY.md`](perfect_kernel/SILENT_LOSS_INVENTORY.md): one `###` section per row, each with its `State:` line. A "SYNC row" citation of an inventory row (the numbered items #5-#27, the frontmatter residuals, 108b, Z14, the int153a flip row, "Before the flip", "Open residuals lifted from landed rows") resolves there by the same title.

## Current status

The last two complete arXiv runs are those of 2026-11-30 (`427e6ac8095`, the code of v0.8.0) and of 2026-12-26
(`871a28e0b`, pull request 1635); the second was compared with the first paper by paper, and what got worse is patched
as v0.8.1 rows ([`MASTER_PLAN.md`](MASTER_PLAN.md) section 2). Earlier baselines (cortex runs 336, 375/376, 397, the
sandbox reruns of 2605/2606, the perfect-kernel scoreboard over the TeX Live manuals) are in
[`archive/SYNC_SESSIONS_2026-10.md`](archive/SYNC_SESSIONS_2026-10.md),
[`archive/SYNC_SESSIONS_2026-11.md`](archive/SYNC_SESSIONS_2026-11.md) and
[`archive/PERFECT_KERNEL_2026-11-13.md`](archive/PERFECT_KERNEL_2026-11-13.md).

Four counts mislead when two runs are compared: an undefined command may also be `<mtext class="undefined">` on the
older side; notes were counted by `ltx_note_outer` alone; listings fell because line ranges are now obeyed; formulas
inside an `<svg>` are not counted (row FORMULASINSVG).

---

## Standing policies & method

### Methodology & the cortex cross-join
- Working method: compare each new full arXiv run with the last one paper by paper; classify what got worse (`canvas-triage`: genuine Rust defect or parity with Perl), reduce it (`min-repro`), fix it faithfully (`perl-port`); then the clusters of the schema audit (issue #1658).
- Cortex API: `http://127.0.0.1:8000/api`. Endpoints: `/api/reports/<corpus>/oxidized-tex-to-html/<severity>` and `/api/corpus/<corpus>/tex_to_html/document/<id>`.

### CSS themes — `ar5iv.css` vs `LaTeXML.css`
- `ar5iv.css` is actively developed (`~/git/ar5iv-css`). Base `LaTeXML.css` follows upstream Perl LaTeXML's default theme; a defect measured against the PDF is fixed locally as a commented `latexml-oxide local delta` (recorded in OD, guarded by `witnessed_css_delta`), mirrored into ar5iv.css where ar5iv shows it, and offered upstream to `brucemiller/LaTeXML` (DG 2026-11-14).
- Release builds bundle the ar5iv-css release named in `tools/ar5iv-css.pin`. Sizing intent (issue #721): row IMGINTENT.

### Algorithm markup
- algorithmicx/algpseudocode is closed (OD #1593). algorithm2e has open items: the position of `\Comment*[r]`, a ruled caption at the top, `\ref` to a line, and the shared marker class below.
- Shared marker class: give every algorithm listing a shared marker class (regardless of surrounding env) so one generic CSS rule targets it in both `LaTeXML.css` and `ar5iv.css`. Details in [`parity/ALGORITHM_RENDERING.md`](parity/ALGORITHM_RENDERING.md).

### CLI options policy and `--validate`
- Wire only options whose engine feature works end-to-end; strict clap parser (no accept-and-warn stubs).
- `--validate`: a stub today (`PostDocument::validate`); row VALCLI wires it with our own validator, so it needs no RelaxNG bindings in `rust-libxml` (plan: [`release/VALIDATION_FRAMEWORK_PLAN.md`](release/VALIDATION_FRAMEWORK_PLAN.md), step 3).

---

## Parked families — pointers to dedicated docs

| family | doc |
|---|---|
| Environment markup class (`ltx_env_<name>`) | [`parity/ENV_MARKUP_DESIGN.md`](parity/ENV_MARKUP_DESIGN.md) |
| Beyond-Perl performance levers (BP-1…BP-6) | [`performance/BEYOND_PERL_LEVERS.md`](performance/BEYOND_PERL_LEVERS.md) |
| Content-MathML & math parser gaps | [`math/CONTENT_MATHML_GAPS.md`](math/CONTENT_MATHML_GAPS.md) |
| Deep deferred families (`.bst`, xy-pic, etc.) | [`parity/DEFERRED_FAMILIES.md`](parity/DEFERRED_FAMILIES.md) |
| WASM bring-up plan (not scheduled) | [`release/WASM_COMPATIBILITY_PLAN.md`](release/WASM_COMPATIBILITY_PLAN.md) |
| Streaming core DOM design (landed; the archived design) | [`archive/STREAMING_CORE_DESIGN_2026-07-29.md`](archive/STREAMING_CORE_DESIGN_2026-07-29.md) |
| Two-pass streaming split (landed; the archived design) | [`archive/STREAMING_POST_DESIGN_2026-07-06.md`](archive/STREAMING_POST_DESIGN_2026-07-06.md) |
| Multi-document streaming post-join | [`performance/MULTIDOC_JOIN.md`](performance/MULTIDOC_JOIN.md) |

---

## Reference & stable notes

- **SVG picture path:** `<ltx:picture>` is converted on the live page DOM by `latexml_post::svg::SVG` (the faithful `SVG.pm` port) before MathML/XSLT — Perl's chain order — since batch 56bz (2026-09-17); the former regex fragment table + post-XSLT placeholder splice in `post.rs` is deleted. The libxml2 `PostDocument` use-after-free that kept the DOM port benched was fixed by the idcache relinking in `PostDocument::drop` (#480) on libxml 0.3.21; `crossref.rs`'s live-DOM `replace_node` was the production precedent. Guards `cluster_xslt_split::picture_svg_on_the_live_dom::*`.
- **Picture `\unitlength` sizing:** Inkscape `.pdf_tex` pictures ignore `\unitlength` during core `{picture}` sizing, producing degenerate (sub-pixel) outer SVGs; the picture-nested figure still renders because the XSLT emits it inside an `overflow="visible"` `<foreignObject>` at its own size (the former string-path `DEGENERATE_SVG_PX` special case went with batch 56bz). The core-side `\unitlength` gap is open.
- **Primitive layer:** audited faithful on 2026-06-20 (a snapshot: core arithmetic, glue, conditionals and token tables matched Perl byte for byte); later engine fixes are in the changelog.
