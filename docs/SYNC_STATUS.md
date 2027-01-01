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
  visible content with a corpus witness, a Fatal, what breaks an approach, an open user issue, a security,
  crash, performance or infrastructure item, and a pick DG names. Everything else joins the v0.8.2 list, or
  `LONG_TAIL.md` when it reaches fewer than 200 papers or is synthetic only. An Error or Warning count, markup,
  attributes or a message's wording alone is not content.
- **Tags:** a row carries one mechanism tag after its dash, the class of the mechanism that would fix it: `[binding]`,
  `[expansion]`, `[digestion]`, `[alignment]`, `[math]`, `[frontmatter]`, `[xref]`, `[schema]`, `[post]`,
  `[diagnostics]`, `[io]`, `[css]` or `[perf]` (DG 2026-12-09). A row that closes a GitHub issue names it as `#N`.

  **The worklist — v0.8.1** (at most 1,000 points, DG 2026-12-11; each item: id — [tag] task; weight — easy 1, medium 3,

  hard 5 (2 on older rows); counted as the `  - ID` bullets from here to the next `---`; the groups A-H are the order of work,
  explained in [`MASTER_PLAN.md`](MASTER_PLAN.md) §2.3):

  *A. In review or held: none has a row of its own here. The batches in flight are the open pull requests (`gh pr list`);
  the rows they close go with their fragments:*

  *B. Regressions and Fatals, in this order: a writer takes the next one whose files are free; a row names its brief, or
  says "brief to write":*

  - HEADNOARG — [expansion] a heading redefined without a title argument (`\renewcommand{\subsection}{…}`) takes `\label` or
    the next letter as its title (11 papers; with it LOCKEDSECTREDEF); `RC_WORSE_BUILD`, `RC_WORSE_TEXT` E, attack
    `HOSTILE_LETROBUST` §3; after GROUPDEPTHLIMIT; `BRIEF_HEADNOARG`; 3
  - BASELINERESET — [sizing] `\baselineskip` and `\lineskip` after a class's size file are not what the class set, so
    a drawing's lines vanish or a division by 0 follows (5 papers, physics0310057); `RC_WORSE_GRAPHICS`,
    `BRIEF_BASELINERESET`; 3
  - OPTIONSPASSED — [loader] `\PassOptionsToPackage` for a package our binding loaded early is lost: `\cellcolor`
    undefined under aastex62 (11 papers, 1906.05287); after CURROPTION; `RC_WORSE_GRAPHICS`, `BRIEF_OPTIONSPASSED`;
    1
  - FRONTDISPLAY — [frontmatter] a displayed formula, a list or a heading inside `\title`, `\abstract` or `\address`
    is an Error at `\maketitle` (34 papers, hep-ph0205172); `RC_WORSE_BUILD`,
    `BRIEF_FRONTDISPLAY`; 5
  - CURROPTION — [loader] `\CurrentOption` is never emptied after a class or package has read its options (5 papers;
    CURRENTOPTIONKEPT); `RC_WORSE_PREAMBLE` 5, `BRIEF_CURROPTION`; 1
  - BIBCUT — [xref] bibliography data TeX never prints raises Errors: two cut accents in one natbib label (10
    papers), an uncited label (2), an unused biblatex field (3), `\verb` in an address (8, amsrefs GAP entries);
    `RC_WORSE_TEXT` B, C, K, L, `BRIEF_BIBCUT`; 1
  - STANDIN — [binding] where the source sets a token after an argument, a command standing last in it errs or takes
    the wrong text: titlesec labels, `\p@…` forms (2203.14214 prints "2." for "2.A"), letterspace, Springer `\email`,
    list labels (16 papers); `RC_WORSE_TEXT` F, G, M, O, Q, `BRIEF_STANDIN`; 3
  - MATHACCENT — [math] accents.sty copies expand amsmath's `\grave␣`, which has no parameter there (4 papers);
    accents with an empty argument (2); the math alphabets of LaTeX 2.09 as switches (3); after
    AMSLABELRULE; `RC_WORSE_TEXT` H, I, J, `BRIEF_MATHACCENT`; 1
  - BINDGAPS — [binding] ten small binding gaps, two of which lose letters: CJK's reader over a declared `[latin9]`
    (1907.11459), GB bytes read as UTF-8 (1205.1808), thmtools styles (7), jmlr2e and 2.09 amsart `{proof}` (7),
    memoir's emulated packages (5), mnras copy, ucs, newtxmath, SIunitx (3 each), `\the<length>` made a macro,
    `\arraystretch` with an argument; `RC_WORSE_PREAMBLE`, `BRIEF_BINDGAPS`; 3
  - GFXKEYS — [binding] sizes in `\includegraphics` keys that calc refuses and TeX reads (18 papers,
    astro-ph0302276), `.pst`, `.mps` and prolog figures; `RC_WORSE_GRAPHICS`, `BRIEF_GFXKEYS`; 3
  - CLASSGAPS — [binding] single names and rules missing in eptcs (`\publicationstatus`, 11), aa longtable (9),
    pst-plot copies (5), mnras, icml, nccmath (27 papers); `RC_WORSE_GRAPHICS`, `BRIEF_CLASSGAPS`; 3
  - AUTHORPARTS — [frontmatter] an author split or merged in lipics, espcrc, jmlr and kapproc (23 papers,
    1807.04837); `RC_WORSE_BUILD`, `BRIEF_AUTHORPARTS`; 3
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
  - FOOTMARKSCAN — [expansion] `footnote_number_digits` (`latex_constructs/mod.rs`) fully expands the mark's `[…]` to
    see whether it is a number; after an unclosed `\tablefootmark{` that is the rest of the document and loops:
    Fatal since #1351 (1212.2151). Read it with the reader `tex_footnote_number` uses, output-neutral elsewhere
    (5,312 census papers pass here). Not beside TABTEMPLBRACE; `PLAN_FOOTMARKSCAN`; 3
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
    empty in the PDF too; one Warning per `\pscustom` (`PLAN_PICTUREPAR`); plan `PLAN_SINGLES13`; 2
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
    `\usepackage{pst-node}` alone (the plan's `d13_solides_then_node`, `d13c_node_only_CONTROL`); plan `PLAN_SINGLES13`; 1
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
    a narrow one here or a ruling to wait; `RC_LOSTBIB` A1; plan `PLAN_SINGLES13`; 3
  - FATALSHRUNK — [diagnostics] papers Fatal in both full runs whose page is now empty: 10 of 18 convert on 31 Dec.
    Left: `\arab@insert` in arabxetex papers (2012.11204, 2206.04503: row BACKENDCODES), an old l3keys or xparse the
    paper ships (1303.3705, 1305.2825, 2010.13675: OLDEXPL3NAMES), a lone `$` (math0103239), 99 Errors and the time
    limit (math0304384); `RC_FATAL2ND`; 2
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
  - COLORBRACKET — [binding] the raw `pagecolor.sty` gives `\pagecolor` one argument, and our colour bindings set a
    background through the user-level `\pagecolor[model]{spec}`: an Error per coloured cell, a black cell and
    `gray].8` as text (2309.17333: 45 cells; 2 papers; Perl alike). An internal alias for the bindings' own calls
    and a locator on the Error (`color_sty.rs:371`); `RC_COLORBRACKET`, `BRIEF_COLORBRACKET`; 1
  - EQNNUMARGS — [math] imsart-family `\eqntext` redefines `\@eqnnum` with two arguments that eat latex.ltx's
    `\stepcounter{equation}` after it (latex.ltx:15795); ours has nothing after it: 10 Errors (1 paper).
    `sect07.rs:807`; `RC_SINGLES2` L; plan `PLAN_SINGLES13`; 3
  - MAKETITLETHEFOOTNOTE — [frontmatter] a refused class `\maketitle` loses its closing `\renewcommand\thefootnote`:
    symbol marks for notes 1-13, and `Counter too large` since #1555 (1609.04982; Taylor & Francis classes, 41
    census papers); also `mark="$\star$"` as TeX source in an attribute. `RC_SINGLES3` Q; 3
  - EMPHEQLEFTLABEL — [binding] a `\label` in empheq's `left=` is taken as row 1's: `Multiple \label's`, the label
    lost (2412.14002); `empheq_sty.rs`; `RC_SINGLES3` R; 1
  - IOPLPPT — [binding] no binding for the `ioplppt` class (`\eqnobysec`, `\submitted`, `\review`, `\Or`, `\ii`,
    `\fref`, `\sref`, `\eref`): 23 census papers (hep-ph9602260, 30,547 words); build on `iopart_cls.rs`;
    `RC_SINGLES`; plan `PLAN_SINGLES13`; 3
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
    node. Whether the text becomes blocks between two tables is DG's (the span-table model); plan `PLAN_SINGLES13`; 2
  - MAINFILEPICK — [io] #1680: a macro or fragment file is converted in place of the paper (three causes: two shared with
    Perl, one ours); needs a pick-diff over a population before it lands; plan `PLAN_SINGLES13`; 3
  - EMPTYINPUTINFO — [diagnostics] #1681: an input with no content converts clean (DG 2026-12-30) and says so in one Info;
    plan `PLAN_SINGLES13`; 1
  - C1CHARS — [io] #1695: bytes 0x80-0x9F of an undeclared 8-bit input reach the page as C1 control characters (Rust-only
    for raw bytes; Perl writes a space; `mouth.rs` `decode_char`); parent question UNDECL8BITENC; plan `PLAN_SINGLES13`; 2
  - PROVIDERSCRATCH — [binding] a `\providecommand` loop that keeps its own scratch name goes Fatal (1807.06490,
    1612.06332); `RC_FATAL2ND`, brief SINGLES14; 1
  - AUOPR — [binding] jasatex.cls and `\AU@opr` (32 papers, physics0611022; TeX's first Error is "Extra \endgroup" in
    31); `RC_GONEWORSE` U5, brief to write; 1
  - TEXTBFBRACE — [binding] "Argument of \textbf has an extra }" in informs `{proof}` and others (25 papers,
    1810.09062); `RC_FULLRUN_BRACE` 2.4c, brief to write; 1

  *D. To study first (classes of the full run nobody has explained):*

  - RC2UNSTUDIED — [alignment] what the four RC_WORSE studies of 31 December left of the `&`, cascade and message
    classes: minted escapes (7 papers, 2106.02623), `\subfile` in a group (3, 2307.09552), `` \` `` and `\tabfill` in
    tabbing (6), usenix `\origlstlisting` (2; LSTESCAPE), "readBalanced ran out of input" (3, #1605-#1607), raw
    `babel.def` `\BabelText` (1602.05228); `RC2_AMP` (d), `RC_FULLRUN_CASCADE`, `RC_FULLRUN_ERRMSG`, `MAP_WORSE` §3;
    1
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

  *E. The easy ar5iv issues already studied (DG 2026-12-31; done in ar5iv-css 0.9.18; every other open ar5iv issue is
  v0.8.2, row AR5IV of [`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md)):*

  - AR5IVCSSPIN — [css] `tools/ar5iv-css.pin` goes to ar5iv-css 0.9.18 (with VALCORE's stylesheet change); ar5iv
    issues 163 and 268 close after the rc3 regeneration, each checked in the live page; 1

  *F. Held by another session (do not start; ask DG before taking one over):*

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
  - CELLGROUPREST — [alignment] the last of the 13 papers after SINGLES7: 1204.0028, a `longtable` that holds the
    deluxetable commands (`\tablecaption`, `\tablehead` of two rows, `\startdata`, `\enddata`), 6 Errors "close boxing
    group"; pdflatex has none there (`apjfonts` stubbed). A small table of the same commands converts clean: the trigger is
    not found. The other five have 0 Errors on main. Study `RC3_CELLGROUPREST`; 1
  - FMNOTELABEL — [frontmatter] a `\label` inside an author's footnote drops the note (Paoluzzi and Zimmermann's
    shared note in the study's `a01`); 2 papers; the emitting branch of `frontmatter_api.rs:1551-1557` shows how the
    label is registered; `RC3_FMNOTEDROP` F1; 1
  - SVGNEST — [post] a picture nested in a picture's text builds its page again (regression against 0.8.0);
    `LaTeXML-picture-xhtml.xsl`, `latexml_post/src/svg.rs`; `BRIEF_SVGNEST`; 2
  - TITLEFNMARKS — [frontmatter] after a class's own `\maketitle` the body's footnotes carry the marks `\maketitle`
    leaves in force; `sect05.rs`; `BRIEF_TITLEFNMARKS`; 3
  - SINGLES6 — [binding] four small corrections: plain TeX's `\proclaim` lost its period, the jmlr binding loads
    algorithm2e where the paper's class does not, `\cprotect` with a braced command, `\thmt@original@<env>` under
    thmtools; `BRIEF_SINGLES6`; 3
  - SINGLES8 — [binding] five regressions of one binding each: `\mag` and `[paper]` under aa without a class file (62
    papers), Solar Physics' `\sep` in `\institute`, `amams.sty`'s restated `\align`, collcell without etoolbox;
    `BRIEF_SINGLES8` (the first replaces row AAGEOM, `RC_FULLRUN_BRACE` 3); 3
  - SINGLES9 — [binding] natbib's `\ifNAT@par` starts true (a document's own citation command loses its parentheses),
    a paper's patch of llncs' `\tableofcontents` and that class's "Table of Contents", `pst-key`; `BRIEF_SINGLES9`; 3
  - NEWTABLEBREAK — [binding] astro-ph0403463 (Fatal, the 100-Error cap): `\newcommand\newtablebreak{\cr\ptable@@split}`
    calls an emulateapj5 internal we lack; after the `\cr` 99 "Extra alignment tab '&'" and 2,128 words lost (0.8.0: 1
    Error); 2
  - QTYBIDHOUR — [binding] 1404.6546 (Fatal, the cap; 50 Errors on 0.8.0): the paper's `\qty\bidhour` meets siunitx's
    `\qty` ("Invalid number '_{…}'"), then math ends out of order; 2
  - TABULARNOTCLOSED — [alignment] 2302.00761 (Fatal, the cap): the `tabular` of `jf_1.tex:370-387` does not close and
    every later table nests in it; 0.8.0 kept 4 words of the paper, main 14,046. Smallest input not found; 2
  - DOCSTYLEOPTIFUNDEFINED — [loader] under `\documentstyle[epsfig]{article}` `\@ifundefined{includegraphics}` and
    `\@ifundefined{epsfig}` answer "undefined", though both work (a regression against 0.8.0; `\usepackage{epsfig}` is
    right): `\lx@tex@ifundefined` does not count a style option's package as read. `\@ifundefined{epsfig}{\def\epsfig…}{}`
    then replaces the figure, and `\providecommand{\includegraphics}` the package's command (that one on 0.8.0 too).
    Cause, by reading: `\compat@loadpackages` runs inside the class load (`tex_job.rs`), where `note_package_asked`
    (`additions.rs:185`) records nothing. 34 census papers test such a name; 8 converted, none loses a figure; 1
  - TITLESECNOSTRUTS — [binding] `\nostruts` in a titlesec format is undefined, 1 Error; pdflatex 0: a no-op line in
    `titlesec_sty.rs`; 1
  - PSPLOTFILESPECIAL — psfig and old epsfig copies read raw draw a figure given an `angle=` (0 too) by
    `\special{ps: plotfile f1.eps }` between `ps::[begin] … startTexFig` and `ps::[end] endTexFig` (epsfig v1.20
    `\psfig@start`); our `\special` (`latexml_engine/src/tex_file_io.rs`) passes it over with an Info, so the figure is
    lost with no Error (0.8.0 read the copy as epsfig and kept it). Witness astro-ph0306259 (its 4 Errors gone since
    SINGLES11, the graphic still missing); 1
  - OWNENDDOCUMENTOPEN — [engine] a class's own `\enddocument` ending in `\@@end` (tADP2e.cls:1222) runs in place of
    `\lx@finalize@document` (sect01.rs `user_enddocument`; sect13.rs `end_the_job`), so what the document ended inside of is
    never recorded (OD 542): a kernel `\itemize` left open keeps every later section and the bibliography, with no "end
    inside a group" Warning. Witness cond-mat0606771: Fatal, 101 Errors, 71,186 words for 0.8.0's 83,098 and 0 Errors;
    pdflatex 0. Minimal: `\documentclass{tADP2e}`, `\itemize \item a \section{B}`, a bibliography (2 Errors). Fix: `\@@end`
    records the open groups as the finalizer does (`end_inside_groups`); 1
  - CASELOCALEKEY — [expansion] `\MakeUppercase[locale=el]{άλφα}` (LaTeX's key, latex.ltx:22342-22366) ignores the key: since
    UNICHARPROTECT it prints `΄ΑΛΦΑ`, pdflatex and the build before `ΑΛΦΑ`; babel's Greek is right. `words=all` is ignored too. Fix:
    `sect13.rs`'s three `\lx@Make…case@robust` set `{__kernel}`'s keys and let `\BCPdata` answer them. No paper seen; 1
  - DISPLAYMATHTAG — [math] `\tag` in `{displaymath}` under amsmath prints nothing (lost text, 0 Errors, 0.8.0 the same):
    2003.05642's `(3)`, 1810.07972's three `\qedhere`; 2 of 35,942 papers. It is `\[` (latex.ltx `\def\displaymath{\[}`),
    amsmath's `{equation*}`; ours has no `#tags` and no `before_equation` (sect07.rs `{displaymath}`). Repro
    `cross-references/display_labels_still_wrong.tex` dm1; 1
  - AMSTEX1GATHERSLABEL — [xref] `\slabel` in a `{gather}` row under AMS-LaTeX 1.x names the row above, no Error (1, 2 for 2,
    3; right before AMSLABELRULE): amstex.sty 1.x steps the number before the row (:1391, :1400), and `{gather}` gets no
    `\label` redirect, so `\lx@subequation@label`'s test misses it. Cure: where `amsmath_sty.rs` skips
    `let_display_label()` for `at_once`, a local `Let \lx@subequation@label = \label`. None in 35,942 papers; 1
  - MINTINLINEEOL — [bindings] `\mintinline{c}{int a_b;⏎ c_d}` over a line end in a paragraph or a `tabular` cell: 2 to 4 false
    Errors and the code after the line end as prose; 0.8.0 had none, pdflatex none (fvextra.sty:520-547 never makes `^^M`
    active, minted's rule is not listings'). `minted_lstinline` (`minted_sty.rs:736`) hands the code to `\lstinline`. None of
    28 census papers with `\mintinline` has it; 1
  - LSTINLINECOLLECTEDLEFT — [bindings] `\lstinline` over a line end is still a false Error in `\begin{empheq}{equation}`
    (empheq.sty:101 `\collect@body`), in `tabularx` under ltablex (ltablex.sty:161), in `longtabu` (tabu.sty:2044) and in a
    paper's environment around `\tabulary` or `\xltabular`: let `\verb` to `\TX@verb` in those bindings, as the packages do
    (VERBTABULARYEOL closes with it). None in 150 papers; 1
  - BICAPTIONSECOND — [bindings] `\usepackage{bicaption}` with `\bicaption{First words}{Second words}` keeps the first caption
    only, no message (lost text, as before). `\bicaption` stands in 13 of 35,942 papers, one loads the package; 1
  - AUTHORCELLNOALIGN — [frontmatter] a `\multicolumn` cell of an author line after `\noalign{\smallskip}`, `\tabularnewline`
    or `\cr` is not known as a cell (tex.web §785 lets `\noalign` stand before `\omit`): a false `\omit` Error, and "Univ A"
    lost where a note or another line follows. Input: `\author{Ann Able \tabularnewline \multicolumn{1}{c}{\textit{Univ A}}
    \tabularnewline Paris}`. 0.8.0 right; no paper seen. Cure (`field_notes.rs` `at_a_row_start`, `rehearsal.rs`
    `cell_ends`): a `\noalign` group prints nothing, both commands end a row, and every `\omit` is recorded with a flag "at a
    row's start", which alone silences the Error. With it: `field_notes`'s pin in `perfect_kernel_batche0.rs` names `\omit`
    too; 2
  - ENVNAMEDEFINERS — [theorems] a theorem or float defined with a line end in its name (`\newtheorem{a⏎b}{AB}`, `\newfloat`)
    is undefined at `\begin{a⏎b}`, whose name is read as TeX reads it (the line end a space) since KERNGAPS; before, both
    kept the line end. `\declaretheorem`, `\newtcbtheorem`'s counter and `\AtBeginEnvironment` were wrong before too. Cure:
    every definer reads its name through `environment_name` (`latex_constructs_rust_only.rs`). None in 19,468 papers; 1
  - VERBCHAR — a verbatim in a paper that makes `\char` a word raises 2 Errors each (`after_digest_verbatim`,
    `latex_constructs/mod.rs`, PR 830, typesets an active `'` and `` ` `` for every verbatim; `\do@noligs` uses `\char`);
    TeX does so only for a quote that is printed. Cure: only when a body line holds one of the two, upquote's case
    (PR 801) kept. 2102.10481; RED repro `string-mouth/verbatim_under_a_redefined_char`; 0.8.0 right; batch KNOWNCAUSEA; 1
  - REVTEXVERB — `\verb` in an address of REVTeX's own `\url` or `\href` raises an Error each and leaves
    `\@internal@text@verb` in the page and the link; REVTeX reads the address with `\` a character (revtex4-1.cls:1959-1968),
    with hyperref loaded it errs as we do. 1004.0115, 1605.00413, 1803.07933, 1803.09977: 0 Errors on a trial build in
    which `normalise_hyper_url` (`hyper_url.rs`) let `\verb` be `\relax` unless hyperref is loaded. The engine may not
    name a package (`batche0::shared_code_names_no_package`), so the REVTeX binding must say it: a flag set after
    `unmark_loaded("hyperref.sty")` (`revtex4_support_sty.rs`), cleared where `hyperref_sty.rs` loads. Inside an argument
    (`\footnote`) pdflatex errs and the trial did not. RED repro `class-bindings/revtex_verb_in_an_address`. 0.8.0 right; batch BINDGAPS4; 1
  - TITLECRPRINT — [diagnostics] a title whose `\\` is LaTeX's again gives a false Warning `frontmatter:unclaimed` where the
    paper's `\\` prints a word: `\def\\{WORD }\title{TiA \\ TiB}`, page right, 1 Warning (base and 0.8.0 none). LaTeXML
    checks a title page against a stand-in of LaTeX's (`sect05.rs`, `title_page_print_tokens`), which has no `center`, so
    the paper's `\\` runs there. Cure: `\let\\\@normalcr` in its title and date, as article.cls:240-251. Batch
    KNOWNCAUSEA. No paper seen; 1
  - SIAMSIZEFILE — [binding] a SIAM class copy that reads `siam10.clo`, `siam11.clo` or `siam12.clo` finds no such file in TeX Live:
    `\normalsize` is then undefined ("`\normalsize` undefined" of the full run). Fall back to `size1x.clo`. 1303.0681, 1308.5760,
    1806.10750, 1910.08220; batch SINGLES14, item E; 1
  - BOXEDEPSSPECIAL — [binding] the epsf/OzTeX driver special `\special{PSfile=f.eps llx=0 lly=0 urx=200 ury=100
    rwi=900}` (boxedeps.tex:879-899 `\SetepsfEPSFSpecial`, also `\SetOzTeXEPSFSpecial`, `\SetDirectTeXEPSFSpecial`,
    `\SetCMacTeXEPSFSpecial`) makes no graphic, only `Info:ignored:special`: a copy of boxedeps.tex or epsfig the binding does
    not answer loses its figures in silence (0.8.0 kept an epsfig copy's). Fix: read `PSfile=` as `psfile=` already is, `rwi`/`rhi`
    its size in tenths of bp; with PSPLOTFILESPECIAL; `RC_PSSPECIAL`; 1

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
