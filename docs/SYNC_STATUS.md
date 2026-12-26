# Engine Sync Status — Active Worklist

> **DO NOT downgrade Errors to cheat the task.** If Perl LaTeXML converts a paper
> without a downgrade, the Rust translation must match by improving the core
> engine — never by silencing diagnostics. New downgrades require explicit proof
> Perl emits the same severity on the SAME paper, else they hide a real gap.
> (User directive 2026-05-15.) Always classify with `latexml --verbose`, never
> `--quiet` (which hides Perl's `Error:` lines); cross-check pathological inputs
> with `pdflatex`.

## How to read this file

**Start at "The task list" below (row R): DG's campaign order, then the worklist.** It is the single entry for the work
lists (DG 2026-11-12: "We should have a single point of entry for work lists"). Everything after it is supporting detail.

- **The task list (row R)**: every open task, one line each; first, always. Its v0.8.1 list (at most 1,000 points, DG
  2026-12-11) is the worklist; [`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) holds the rest, untouched until v0.8.1 ships.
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

*Last compaction: 2026-12-26 — 340 row fragments folded, the v0.8.2 list moved to [`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md), the status history and the frozen list of
Rust error fixes to [`archive/SYNC_SESSIONS_2026-12.md`](archive/SYNC_SESSIONS_2026-12.md).*

---

## The task list — start here (row R, the post-merge worklist)

- **The goal:** [`GOAL_v_0_8_1.md`](GOAL_v_0_8_1.md), with the plan to 0.8.1-rc3 and the final release. One pull request per task against `main`.
- **Where it stands (2026-12-26):** 0.8.0 is released (2026-11-28); 0.8.1-rc1 (2026-12-10) and 0.8.1-rc2 (2026-12-20) are prereleases. A full arXiv
  run on `main` `871a28e0b` (#1635) started on 2026-12-26; its regressions are patched before rc3 (about 2027-01-06).
- **The BM Q&A rows** (QA01-QA93, `~/data/pk_agents/main/bruce_qa/ACTIONS.md`, which keeps each row's text and evidence; status and rank live here) are all catalogued: the open ones are the QA lines below (QA60 site 8 as SR4/SR5, QA27 within CSS, QA75's rest as QA75 and QA75M); their pre-merge work done (QA41 → RV1 and PSF1, QA46/QA47 → QA47A, QA60 site 2 → TP3, QA75's short look, the eight upstream patches QA08, QA35, QA36, QA39, QA50, QA56, QA62 and the Perl sides of QA30 and QA45 — submitted as QA80; QA92 awaits QA02's rest); not listed — 28 done (QA01, QA02, QA03, QA07, QA09, QA10, QA12, QA13, QA18, QA25, QA30, QA31, QA33, QA34, QA40, QA42, QA45, QA54, QA55, QA59, QA67, QA70, QA71, QA82, QA83, QA87, QA89, QA93) and 10 that need no work (QA04, QA16, QA21, QA38, QA49, QA65, QA68, QA72, QA74, QA78: confirmed or noted).
- **Detail per row:** the batch reports in `~/data/pk_agents/main/agent_reports/`, the BM Q&A rows in the Q&A tracker, each deferred finding's `_red.tex` (`moves:` names its row), the moved SYNC rows' detail in [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md) "Post-merge rows moved from SYNC_STATUS (SYNC3)" under the same id. DG's pragmatic bar (2026-11-12) still sorts new findings: regressions and high-frequency / high-impact gaps first, new edge cases into this list.

  **The worklist — v0.8.1** (counts are computed by `kit/rowcount.py` outside the repository and never kept here (DG 2026-12-04); DG's patch-release budget is at most 1,000 points (2026-12-11; ≈ 500 under D-30 before) with no separate cap on hard items). Row R (525 items; 1,102 points plus 84 for the 36 items weighted on 2026-11-28 = 1,186) was split in its own order: v0.8.1 keeps the carve-out classes — regressions (12 items, 27 points), silent losses (48, 107), user-reported issues (8, 18), ar5iv open issues (4, 14), and security, crash (the Fatal-salvage family included), performance and infrastructure items (114, 258) — and then row R's first 37 other items (76 points, through QA47R); the other 302 items (686 points) are the ranked [v0.8.2 worklist](#v082-worklist--ranked-untouched-until-v081-ships-dg-2026-11-28) below, untouched until v0.8.1 ships (the per-item classes: `~/data/pk_agents/main/agent_reports/ROWRSPLIT_class_2026-11-28.tsv`). Counted as the `  - ID` bullets from here to the `---` before the v0.8.2 heading, a trailing `; N` the weight; the arXiv long tail — items under 200 articles or synthetic-only — is in [`LONG_TAIL.md`](LONG_TAIL.md), v0.8.2+; residual rule (DG 2026-11-28): a review residual under ~200 articles or

  synthetic-only goes straight to LONG_TAIL.md, while row R keeps at any reach ar5iv open issues, regressions, silent losses and
  approach-breakers, user issues, and security, crash, performance and infrastructure items — a new item of those classes (approach-breakers included) joins v0.8.1, any other the v0.8.2 list. Row inflow (DG 2026-12-09) restates this for review and writer residuals: a residual joins v0.8.1 only as a regression (against the previous main: any visible output, `tex=` included, or an Error count where TeX errs), a silent loss or wrong visible content (words, numbers, labels or references that differ from the PDF's) with a corpus witness, an approach-breaker, a carve-out above or a pick DG names; a synthetic-only silent loss goes to the v0.8.2 list; every other residual goes to the v0.8.2 list, or to LONG_TAIL when synthetic-only or under ~200 articles. An Error/Warning count, markup, attributes, a message's wording or punctuation alone (a caption separator) is not content. Every row added or moved from 2026-12-09 carries one mechanism tag right after its dash, the class of the mechanism that would fix it: `[binding]`, `[expansion]`, `[digestion]`, `[alignment]`, `[math]`, `[frontmatter]`, `[xref]`, `[schema]`, `[post]`, `[diagnostics]`, `[io]`, `[css]` (a stylesheet rule, ours or ar5iv's) or `[perf]`. Before the v0.8.1 publish, a mechanism-analysis pass groups the open rows by their tag, looking for one fix that clears many (DG 2026-12-09). Each item: id — [tag] task; weight — easy 1, medium 3, hard 5):

  - REL — A release; 3
  - AUMK — answered marks hidden on both sides: the kernel `\author` whose own lines answer its names' marks (`kernel_author_lines_answered_marks_hidden_red`, as Perl), its authblk sibling (`authblk_author_line_answers_one_mark_red`), authblk's own `\author[1]`/`\affil[1]` generated marks dropped (`authblk_labelled_marks_dropped_red`, as Perl) (P4b2b, revP4b2b); llncs `\inst` names whose marks a macro prints hide the institute's marks too (`llncs_inst_names_macro_marked_institute_marks_hidden_red`; P4b4a: 1803.02579, 2201.04974, and CL166's seven: 0807.2091, hep-th0502229, 2412.12966, 0706.0112, 0803.2400, 0808.1862, 2508.08560's name marks); 3
  - PERF — the perf + RAM pass, remaining levers (#346) — DG 2026-11-12: after the merge (each bundle's cost bar ≤ +0.5 % blocks slowdowns); RAM witness 2605.17422 (4.04 GB peak RSS; Fatal:oom at the fleet worker's address-space limit in runs 368 and 375); 5
  - ARXIV — L7, the full arXiv rerun on the merged head (stream G; ~2.96M papers, ~3 days; the last complete one run 397, November 2026, on the cutoff; run 336, 2026-10-10, before it) — DG 2026-11-12: after the merge, from main; its new Error/Fatal clusters classified into this list; 5
  - AR5IV — ar5iv tracker residuals: the close-out list, #472/#556 Rust-only, the unclassified four; 3

  *Folded 2026-11-15 (ROWR1): the 2026-11-14/15 reviews and studies, and the merged PRs' residuals:*

  *Folded 2026-11-15 (PERFFOLD): the perf pass's residuals (int/perf, rust-libxml 0.3.24, libmarpa-asf-sys 0.3.1, PDFCMP):*

  - IMGINTENT — after v0.8.0, a dedicated sprint (DG 2026-11-20: "addressing the full challenge and complexity, and
    testing against the full diversity of arXiv"): image sizing that keeps the source's width intent (issue #721,
    ar5iv#83). Today `width=7in`, `0.8\linewidth`, a length register and a macro all reach the XML as pt
    (`options="width=505.89pt"`) and the HTML as a px `width`; LaTeXML.css caps every image to its minipage
    (`.ltx_minipage > .ltx_graphics{max-width:100%}`, as Perl) and ar5iv makes nested landscape images fluid
    (`width:auto`), so #721's 7in image in a `.5\textwidth` minipage shrinks where PDF and tex4ht keep 7in. Goal:
    relative widths (fractions of `\linewidth`/`\textwidth`/`\columnwidth`/`\hsize`) scale with their box, absolute
    ones keep their size capped only by the reading column and the screen, natural size (no width) stays fluid.
    Work: (1) classify while the width's dimension is evaluated (literal and macro widths; a length register already
    holds a plain length, so it keeps today's cap), on every sizing path (`width`/`height`/`totalheight`/`scale`,
    `\resizebox`, `\scalebox`, `\epsfig`/`\psfig`/`\epsfxsize`; `latexml_core/src/util/image.rs`), marked by a class
    on `ltx:graphics` (OD record; Perl marks none); (2) CSS in LaTeXML.css (local delta, offered upstream) and ar5iv-css:
    the box cap and ar5iv's fluid rule exempt absolute images, everything is fluid again below the reading width, and
    side-by-side panels never overlap (exempt only a box alone on its row, or take the row from the float panel grid,
    task #360); (3) test against all of arXiv: count the images whose rendering changes (stated width > box; alone on
    its row vs side by side; narrow screen), then a visual A/B over a sample stratified by class, column layout,
    subfigure grids, tables and natural-size rasters; acceptance bar: no new overlap or overflow. Risks: misread
    registers, panel overlap, phone overflow, two-stylesheet specificity. Witness: #721's MWE. Also: a relative width paired with an absolute height (no keepaspectratio) must
    keep TeX's aspect — today only the width rescales (1905.06981: HTML 1.21, PDF 1.81, the image 1.82).
    Progress (D4, `parity/FIGURE_MODEL.md` §7): batch 1 UNITS landed — natural size is TeX's (a raster's pixels at its
    stated density, else `\pdfimageresolution`, 72 dpi; a JPEG's density as pdfTeX reads it), px hints at 96 per inch
    (OD #1188, #1189), a PDF or PostScript figure under any name decided by its content, a TeX-tree name in
    `\Gin@extensions` order (KNOWN_PERL_ERRORS #1362). Batch 2a LINE-REL landed (#1098, OD #1190): `panelline` only
    through a wholly relative chain; a starred float, a line a list moves and an absolute width state none, counted in
    one `Info:figure:panelline` line; `panelrows`/`panelspan` retired. Batch 2b LINE-PAGE is parked on branch
    `pk/D4LINEPAGE` until its page record and class x option probe matrix (FIGURE_MODEL §7), which also carry starred
    floats (multicol `figure*`, two-column geometry, tufte's raw `figure*`, a class's own wide `figure*`), lines moved
    after the float opens (`{adjustwidth}`, KOMA `addmargin`, a raw `\list`), `panelwidth` in `{adjustwidth}` (0.386 vs
    TeX 0.389), mnras `referee` (one column under a two-column binding), a redefined `\normalsize`, the bindings with no
    TL class file (ieeeconf, REVTeX 3, mn2e, AASTeX, svjour, svjour3) and an `[H]` float in a relative minipage.
    `panelfill`/`panelwidth` stay on a float whose line is withheld (#885's rule), for FRACTION to settle. FRACTION is
    split by mechanism: 3a FRACTION-REL (exact `panelwidth` on every sized thing; landed as #1115, OD #1190, residuals
    D4FRAC-* in LONG_TAIL.md; it also closed two 2a gaps — a plain data tabular makes a float's chain "not stated",
    Gemini PR5AUDIT.1, and `\psfig`/`\epsfbox` with an absolute width get `panelline="1"`), 3b FRACTION-FOLD (R11, the
    `picture` `viewBox`, PXDIMEN), 3c FRACTION-INLINE (rule 11, R7); R6 and `\textheight` move to 2b. Then ROWS (#193),
    PANELS, CSS, ALIGN, ROTATE; 5
  - WINSTORE — (DG 2026-11-18, issue 775) the Windows binary ships unsigned: SignPath Foundation declined our free-signing application (re-apply once in heavy mainstream use) and paid signing is out (DG 2026-11-16). Plan: a Microsoft Store MSIX package (Microsoft signs it at certification; registration is free) with a `windows.appExecutionAlias` so `latexml_oxide` runs from any terminal, built in `release.yml` from the same executable as the Releases zip; the publisher (arXiv or DG) is decided with the Store account; the code signing policy then names the signed channel. Still open on the issue: whether the reporter saw SmartScreen, Smart App Control or a Defender detection — post-v0.8.0 (0.8.x); 3

  - HEALTHYAB — a standing healthy-paper A/B before each bundle merge or fleet swap: a fixed, holdout-free sample
    stratified over all arXiv years (~10k, `kit/pop.py`), base vs candidate on the error-free rate, content kept,
    semantic markup and byte identity. The 2605/2606 sandbox reruns cover only 2026 idioms and a batch's own A/B only
    its construct; the v0.8.0 regressions sat in older idioms (1990s AMS-TeX, amsppt copies, sig-alternate, easytable)
    and only the full run caught them; 3
  - LOGONBREACH (post-0.8.0) — on a wall-clock or memory breach the CLI writes no `--log` file (0.7.6 too): the
    watchdog thread cannot flush the converting thread's `LOG_BUFFER`. Options: open `--log` up front and mirror into
    it (`set_log_mirror`, as cortex harness children do; costs a write per log append, measure), or a one-line stub
    log from the hook; 2
  - *Open GitHub issues without a task line of their own (pointers, 2026-11-23):*
  *Folded 2026-11-24 (CLIAUDIT, CACHEAUDIT): the command-line options audit (every option traced to its algorithm; the easy fixes are the CLI-wiring PR) and the post-processing cache audit (SQLite only for small keyed metadata shared across processes or runs — the resource cache, `LaTeXML-oxide.cache`, in the issue 995 PR; blob caches stay content-addressed files; memos stay maps):*

  - CORTEXEAGER — (DG 2026-11-25: keep for now) `cortex_worker` converts eager-first and reruns under streaming only
    on a memory stop at the restart watermark, where the CLI streams from the start when the source projects over the
    fuse (`streaming_restart.rs:76`): the eager pass costs 46 s, 37 %, on NLCT (CORTEXRSS round 1). With it: the worker's
    box-cap and fuse Fatals say "raise that ceiling" where its watchdog line names `--max-rss-mb` (record the flag's
    name beside `MEMORY_CEILING_MIB` in `arm_memory_fuse`, CORTEXRSS review); 3
  - RENDERCMP — (DG 2026-11-26 request) render our HTML with the bundled ar5iv.css in a pinned headless Chrome and compare it
    per OBJECT with the author's PDF (figures by aspect ratio and edges, leaked TeX, lost punctuation, font-aware glyphs,
    frontmatter containment), never by page pixels. DG: arXiv's own PDF (cached locally) is the truth, local pdflatex only
    for SyncTeX locations; a pinned Chrome for Testing build; report-only (ar5iv triage, base-vs-head A/B deltas) until the
    false-flag rate is measured on ~200 papers; systematic differences (section-number period, author-year bibitem tags,
    biblatex links) whitelisted and listed for rulings. Study `agent_reports/ADV_RENDERCMP_2026-11-26.md` (prototype flagged
    #220, #408, #127, #419 at the right object; 8 false flags on 5 clean papers from two named mechanisms). Batches: RC1
    render (DevTools pipe client), RC2 pdf (stext tokens, drawing-operator regions, validity check), RC3 compare, RC4 A/B
    hook — in the shared kit, NOT in this repository (DG 2026-11-26: development comparison tools are not checked in at
    present). RC1 (renderer: Chrome for Testing 158 pinned, 14 pages × 3 byte-identical), RC2 (arXiv PDF cache,
    155/155 graphics paired by PDF operators, identity-confirmed) and RC3 (detectors: all 4 known defects + 2 new real
    ones flagged, 1 false flag on the clean set; figure-aspect threshold 0.95 %, DG) landed in `kit/rendercmp/`
    (reports `agent_reports/2026-11-26_RC{1,2,3}_*.md`). RC4, the base-vs-head hook (`kit/rendercmp/ab_render.sh`; flags
    gained/lost per paper, FIG_* keyed on the graphic file), validated on GFXTRIM's 202 papers: every byte-identical paper
    kept its flags, 196 flags lost on the 32 changed, 4 gained (2 true, 2 false). Left: `pair.py` orders graphics stacked in
    side-by-side subfigure minipages by row (the false FIG_CONTENT, 2609.10908 S5.F8) — fixed (RC5, container by container);
    the calibration (206 papers, 1,139 flags, 56 checked by eye: 22 true, 24 false, 10 whitelist) puts the false share at
    43 %: the words detectors (math glued to text in the PDF's words), figure content on shots under ~160 px and PDF
    version skew, flattened-EPS pairing; those first, then five whitelist candidates for DG; 3

  - WINPDFFALLBACK — on Windows with ImageMagick and Ghostscript but neither mutool nor pdftocairo, a PDF over the SVG
    threshold is left unconverted (no `imagesrc`): the `magick`/`gs` fallback after `convert_pdf_via_pdftocairo`
    (`latexml_post/src/graphics.rs`) is the only path left, and no test exercises it there. Windows CI
    46148119295 showed it in `a_vector_render_is_cropped_at_its_density`, whose PDF rows now SKIP visibly without a PDF
    rasterizer; a Windows run with the fallback's own log is the first step; 1

  - ACLSAMEAUTHOR — [binding] two works of one author in one aclap/colacl/fullname `\cite`: cmp-lg9704011's
    `\cite{BrillSimpleRule,BrillAdvances,BrillCLArticle}` prints "(Brill, 1992; 1994; 1995)", where aclap.sty:146-151
    prints each label whole, "(Brill, 1992; Brill, 1994; Brill, 1995)" (synthetic `\cite{Beaven:a,Beaven:b}`: pdflatex
    "(Beaven, 1992a; Beaven, 1992b)", ours "(Beaven, 1992a; b)"); the post-processor folds same-author years for every
    show naming authors and a year (`crossref.rs` `checkdups`, Perl CrossRef.pm:563), natbib's compression, which no
    `show` can switch off; two fixes: a bibref attribute (schema + post) saying "no folding", or binding-only, one
    `bibref` per key inside the parentheses joined by "; " with the note after the last (`checkdups` folds only within
    one `bibref`); 3
  - CRATESTABLE — (a release step; REV_RELPREP081 P2) the publish table of
    docs/release/CRATES_IO_PUBLISH.md:27-36 still lists the 0.8.0 line: refresh it at the 0.8.1 promotion with the new
    sibling versions; 1
  - UNDECL8BITENC — [io] a non-UTF-8 source with no inputenc decodes its bytes as Latin-1, not as the current font
    encoding's slots (babel russian → T2A, whose 0xC0-0xFF order is cp1251), so a cp1251 article is mojibake; TL 2025
    pdflatex stops on it ("Invalid UTF-8 byte"), TeX of the paper's era printed Cyrillic; ar5iv issue 91 (1412.6757); 2
  - PICAUTO — [digestion] a bare picture command outside `{picture}` (`\noindent\line(1,0){200}\\`) auto-opens an
    `ltx:picture` that swallows the rest of the paragraph (8 stacked foreignObjects); TeX's `\line` there is `\@hline`'s
    `\vrule`; SHARED; ar5iv issues 180 (1011.3840), 443 (2312.14226: the whole title becomes an SVG); 2
  - TIKZMARK — [binding] `remember picture,overlay` with tikzmark `pic cs:` coordinates collapses into a stray picture
    below the table instead of boxes around its cells; ar5iv issue 234 (2008.02215); 3
  - MATHNEWLINE — [math] `\\` inside inline `$…$` is dropped silently, joining the neighbours into one row (pdflatex
    breaks the line); SHARED with Perl; ar5iv issue 458 (2302.09133 Algorithm 1, one 4,070 px line); 2
  - ARSCSSMINFONT — [post] a `\tiny` table is `font-size:50%` (faithful) and unreadable on screen; add a minimum
    font size below 0.7em, measured on real pages, to ar5iv.css only (DG 2026-12-11: "0.7em maybe too large"); ar5iv
    issue 163; 1
  - JMLRHEADINGNOTES — [frontmatter] jmlr2e's `\jmlrheading` shows as "† † heading: 22 2021 1- 2/21;Revised …" notes (2102.03324,
    2003.00982, 2210.07893); 3
  - MTEXTIDDROP — [post] an `ltx:` subtree copied into `m:mtext` loses every id (`rebuild_text_subtree_with_doc`,
    latexml_post/src/mathml/mod.rs:1276; Perl keeps them, suffixed, via cloneNode 'nest' and uniquifyID, Post/MathML.pm:1067-1073,
    Post.pm:1256-1271): a labelled equation in a `\parbox` inside `$…$` has its label missing and its display math empty; still so
    after PR 1320. Repro (article): `Text $a=b\quad\parbox{6em}{\begin{equation}\label{eq:inner}c=d\end{equation}}$ more. See
    \ref{eq:inner}.`; 2
  - AR5IVFOIMG — [css] panel-image sizing rules (ar5iv.css :2207-2213, :2308-2320, descendant combinators) reach
    images inside a panel's table cells / SVG foreignObject and throw away their width/height (2201.05989 Fig. 1, ar5iv
    issue 57: 94×79
    insets paint 744×626; 1703.01909). Fix verified: `:not(:is(.ltx_td,.ltx_th,foreignObject) *)`;
    agent_reports/2026-12-11_rootcause_FOIMGSIZE.md; 1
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
  - QA14K3 — [binding] acmart's two-column formats are one column until `\maketitle` (acmart.cls:2464-2486; pdflatex
    sigconf 506.295pt before, the abstract, printed after it at :2331, 241.14749pt); ours the column from the class on.
    Switching at `\maketitle` moved the teaser's `panelline` (`perfect_kernel_batchd4line`) and the panel rows of a
    sigconf float before `\maketitle` (`perfect_kernel_batch79f::each_class_declares_its_page`); RED repro
    class-bindings/acmart_one_column_until_maketitle; 1
  - PUENCERA — [packages] a document's `\i`, `\H`, `\ae`… defined before `\usepackage{hyperref}` survives, where hyperref's
    puenc.def redeclares it as a PU text command (`\def\i2{\frac{i}{2}}` then `Luc\'\i a`: ours "Luc\́frac{i}{2}a",
    pdflatex "Lucía"); Perl the same. Era-dependent: hyperref loads puenc.def only under `unicode=true` from 6.80f
    (2010-02-21, ChangeLog.txt:1092) until 2021-02-04 (:390, unicode true by default), so the redeclaration is right only
    for 2021+ hyperref or an explicit `unicode` / `pdfencoding=unicode|auto`. DG 2026-12-20: gate on the paper's era
    (`state::source_date_epoch`, cf. util/msc.rs): 2021+ or an explicit option applies it, an unknown date keeps the
    document's definition; v0.8.2 if the gate does not fit v0.8.1. Witnesses
    1709.02761 (2017, `\renewcommand{\H}{\ensuremath{\mathrm{H}}}` before hyperref: an ungated fix gains 2 Errors),
    2102.02847 (Feb 2021, era ambiguous; 1 Error). Code (ungated) on branch `parked/REGTAILST-M2`; 3
  - NOTELISTS — [perf] three quadratic steps: footnote marks (4,000 pairs 16 s), nested lists, sections; 2
  - HSSBOX — [document] a box narrower than its content records its alignment and that it overflows; takes RULEBOX; 2
  - BOXPLACE — [document] where a box stands is not how its text is aligned; floatrow's wrap width; 2
  - PICTRIO — [picture] PSFILEORIGIN, PICAUTO with PICAFTERIMG, OVERPICNEGPUT; 2
  - RAISEWD — [digestion] `\raise` and `\moveleft` keep a box's assigned `\wd`, `\ht`, `\dp` (tex.web §653); 2
  - CAPMEMO — [xref] an alias of `\label` after a caption (`\Crefname`d floats lose their number), memoize, and pdfTeX's
    `\pdfmdfivesum`/`\pdfescapestring` reading expanded text: 2 Fatals (2606.06529, 2605.03102); 2
  - OVALPART — [picture] `\oval(w,h)[t]` draws the whole oval, Perl alike (about 0.1 % of papers); in batch PICTRIO; 1
  - NATHBIND — [binding] nath.sty: 4 papers, all Fatal (1402.0613, 1206.0321, 0709.4185, 2511.15558); in batch SMALLBIND; 2
  - BIBCITEBOUND — [binding] the next batch on `\b@<key>`: a writer of its own shape whose binding vouches for it, PASJ
    (pasj01.cls:1619-1645 `{author}{year}`; 2311.01721, 1108.5982, 1201.5075) and mnras_cite.sty:37 / general_cite's
    `\bibitem[A<Y>]` (astro-ph0003324, 0806.2232, 0911.1888), still prints "?"; takes PASJCITE; 3
  - VCENTER — [math] `\vcenter` is a `\vbox` (Perl alike; 1 % of papers use it themselves): diagrams in equations stand half their height too
    high, fences around them come out twice too tall, hand-made relations fall apart; 5
  - GLYPHWIDTH — [engine] a measured math character takes the size of the first font table that holds its Unicode character: `\to` 5.0pt
    for 10.0, `\cdots` 7.5 for 13.3; 62 of 264 commands; Perl alike; the accents are done (GLYPHACCENT); 3
  - TIMEDIGEST — [reliability] a time limit reached while reading leaves an empty page, where Perl keeps what it has
    read; needs a ruling; 2
  - LOGFILE — [io] a run that is stopped by a signal leaves its unpacked archive, and two runs of one name share a
    log; with LOGONBREACH; 2
  - FIGUNEQUALROW — [figures] a box or `\mbox` of images of unequal sizes, or in rows of unequal counts, owns no row until the
    stylesheets read `--ltx-panel-width` (FIGURE_MODEL.md §7 batch 5): then drop `Rows::keep_their_scale`
    (`latex_constructs/panel_rows.rs`) and the two inline styles of `base-styling`; 1106.0319 Figs 3-12, 1310.5623 Fig. 4; 1
  - FIGSCALEDROW — [figures] a line of scaled or turned boxes (`\resizebox{w}{!}{\rotatebox{90}{…}}`) stays a paragraph
    (`line_pieces`): one that does not fold keeps its transform, whose offsets LaTeXML.css's `max-width` on a cell's image
    breaks. A sheet that exempts images under `.ltx_transformed_inner` lets the row be made (1207.2455 Fig. 3). So does a
    lone `\resizebox{\hsize}{!}{A B C}` in a float with no exact line, which does not fold (2602.19755 Figs 3, 4, aa.cls); 1
  - EASYTABLESEM — [binding] easytable's `{TAB}` and easybmat's `{BMAT}` rebuild their table from the cells they take
    off an `\halign`, so the output is boxes in lines, as TeX's, and no `<tabular>`: no rows or columns for a screen
    reader, columns that wander (main kept one table, its cells run together and rules through them, twice). A binding
    that reads `{columns}{rows}` and the body as an `array` gives the table and its rules. All seven of 35,942 census
    papers that use them: 0705.0608, 1312.5696, 1807.01378, 1902.04999, 1908.01030, 2110.15173, 2407.08218; 3
  - HSSRULE — [layout] a `\rule` between negative `\hspace`s is drawn in the wrong place (Young diagrams, 2402.04500);
    with HSSBOX; 1

---
  - SUBFILEINPREAMBLE — [binding] a `\subfile` in the main preamble whose subfile has its own `\begin{document}` …
    `\end{document}` (`\subfile{sections/a}` before `\begin{document}`; review q2) empties the document: ours
    `<document/>`, pdflatex "Main: XCMDTEXT." (subfiles.sty skips the subfile's preamble and its `\end{document}` is an
    `\endinput`). The fake `\begin{document}`/`\end{document}` are armed only at the main `\begin{document}`
    (`\lx@subfiles@setup`), so the subfile's run the real ones; same on main; 2

## Silent-loss inventory — blocks the 98 % claim (user 2026-10-18)

Moved 2026-11-09 (SYNC1b) to its own living worklist, [`perfect_kernel/SILENT_LOSS_INVENTORY.md`](perfect_kernel/SILENT_LOSS_INVENTORY.md): 226 rows, 220 of them open (the rest closed, accepted or no action), one `###` section per row. A "SYNC row" citation of an inventory row (the numbered items #5-#27, the frontmatter residuals, 108b, Z14, the int153a flip row, "Before the flip", "Open residuals lifted from landed rows") resolves there by the same title.

## Current status

The regression baseline for the campaign's sandbox rerun (row R step 3) is cortex runs 375/376 on `2a1fa68d95`, the pushed final tree (2605: F 9 / E 875;
2606: F 15 / E 863; `archive/SYNC_SESSIONS_2026-11.md` bundle int171a, CORTEX2); the last complete arXiv run is 336 (2026-10-10). The perfect-kernel
scoreboard ([`PERFECT_KERNEL_2026-11-13.md`](archive/PERFECT_KERNEL_2026-11-13.md), sweeps of the 2,374 TL manuals) and the per-batch arXiv A/B
measured the program; the cortex reruns of sandboxes 2605/2606 (runs 325-328, 2026-10-04) and run 329's validations are in
`archive/SYNC_SESSIONS_2026-10.md`; the last full sandbox rerun before them (2026-08-02, 60,505 docs) in
`archive/SYNC_SESSIONS_2026-09.md`.

---

## Standing policies & method

### Methodology & the cortex cross-join
- Working method: **re-triage LARGE-error papers** (the single-error tail is exhausted) → bisect the doc to the trigger line → verify Perl with `--verbose` → fix the divergence.
- Cortex API: `http://127.0.0.1:8000/api`. Endpoints: `/api/reports/<corpus>/oxidized-tex-to-html/<severity>` and `/api/corpus/<corpus>/tex_to_html/document/<id>`.

### CSS themes — `ar5iv.css` vs `LaTeXML.css`
- `ar5iv.css` is actively developed (`~/git/ar5iv-css`). Base `LaTeXML.css` starts from upstream Perl LaTeXML's default theme (synced with upstream master in #844).
- **A measured defect against the PDF is fixed in `LaTeXML.css` (DG 2026-11-14)**, mirrored into ar5iv-css, recorded in OD and offered upstream to `brucemiller/LaTeXML`.
- `ar5iv.css` is actively developed (`~/git/ar5iv-css`). Base `LaTeXML.css` follows upstream Perl LaTeXML's default theme; a defect measured against the PDF is fixed locally as a commented `latexml-oxide local delta` (recorded in OD, guarded by `witnessed_css_delta`), mirrored into ar5iv.css where ar5iv shows it, and offered upstream to `brucemiller/LaTeXML` (DG 2026-11-14).
- Sizing intent gap (witness #721, ar5iv#83): the post-v0.8.0 sprint IMGINTENT in row R.

### Algorithm Markup + CSS Unification (0.7.7 Target)
- Part 2 landed (line numbers, captions, CSS mirrors).
- Shared markup class: Assign every algorithm listing a shared marker class (regardless of surrounding env) so one generic CSS rule targets it in both `LaTeXML.css` and `ar5iv.css`. Details in [`parity/ALGORITHM_RENDERING.md`](parity/ALGORITHM_RENDERING.md).

### CLI options policy (Option-C) + `validate()`
- Wire only options whose engine feature works end-to-end; strict clap parser (no accept-and-warn stubs).
- `--validate`: a stub today (`PostDocument::validate`); row VALCLI wires it with our own validator, so it needs no RelaxNG bindings in `rust-libxml`.

---

## Parked families — pointers to dedicated docs

| family | doc |
|---|---|
| Environment markup class (`ltx_env_<name>`) | [`parity/ENV_MARKUP_DESIGN.md`](parity/ENV_MARKUP_DESIGN.md) (Phase 2 / Post-Release) |
| Beyond-Perl performance levers (BP-1…BP-6) | [`performance/BEYOND_PERL_LEVERS.md`](performance/BEYOND_PERL_LEVERS.md) |
| Content-MathML & math parser gaps | [`math/CONTENT_MATHML_GAPS.md`](math/CONTENT_MATHML_GAPS.md) |
| Deep deferred families (`.bst`, xy-pic, etc.) | [`parity/DEFERRED_FAMILIES.md`](parity/DEFERRED_FAMILIES.md) |
| Stage 4 WASM bring-up plan | [`release/WASM_COMPATIBILITY_PLAN.md`](release/WASM_COMPATIBILITY_PLAN.md) |
| Streaming core DOM design | [`archive/STREAMING_CORE_DESIGN_2026-07-29.md`](archive/STREAMING_CORE_DESIGN_2026-07-29.md) |
| Two-pass streaming split | [`archive/STREAMING_POST_DESIGN_2026-07-06.md`](archive/STREAMING_POST_DESIGN_2026-07-06.md) |
| Multi-document streaming post-join | [`performance/MULTIDOC_JOIN.md`](performance/MULTIDOC_JOIN.md) |

---

## Reference & stable notes

- **SVG picture path:** `<ltx:picture>` is converted on the live page DOM by `latexml_post::svg::SVG` (the faithful `SVG.pm` port) before MathML/XSLT — Perl's chain order — since batch 56bz (2026-09-17); the former regex fragment table + post-XSLT placeholder splice in `post.rs` is deleted. The libxml2 `PostDocument` use-after-free that kept the DOM port benched was fixed by the idcache relinking in `PostDocument::drop` (#480) on libxml 0.3.21; `crossref.rs`'s live-DOM `replace_node` was the production precedent. Guards `cluster_xslt_split::picture_svg_on_the_live_dom::*`.
- **Picture `\unitlength` sizing:** Inkscape `.pdf_tex` pictures ignore `\unitlength` during core `{picture}` sizing, producing degenerate (sub-pixel) outer SVGs; the picture-nested figure still renders because the XSLT emits it inside an `overflow="visible"` `<foreignObject>` at its own size (the former string-path `DEGENERATE_SVG_PX` special case went with batch 56bz). The core-side `\unitlength` gap is open.
- **Primitive layer:** Audited faithful (2026-06-20); core arithmetic, glue, conditionals, and token tables match Perl byte-for-byte.
