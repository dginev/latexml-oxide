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
  2026-12-11) is the worklist; the ranked **v0.8.2 worklist** after it holds the rest, untouched until v0.8.1 ships.
- **The arXiv long tail (v0.8.2+)**: [`LONG_TAIL.md`](LONG_TAIL.md) — every task affecting fewer than 200 arXiv
  articles, or synthetic-only (DG 2026-11-23); out of scope for v0.8.0 and v0.8.1.
- **Open-row detail**: [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md) — the post-merge rows' detail under
  the same ids ("Post-merge rows moved from SYNC_STATUS (SYNC3)") and the older open rows.
- **Silent-loss inventory**: open losses of authored content or markup with 0 errors (blocks the 98 % claim); its own doc since 2026-11-09, [`perfect_kernel/SILENT_LOSS_INVENTORY.md`](perfect_kernel/SILENT_LOSS_INVENTORY.md).
- **Rust Error Fixes**: Rust-only defects fixed up to 2026-12-04 (with their KNOWN_PERL_ERRORS cross-reference); read before filing a defect as Perl's.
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
   main session folds the fragments into this file and `LONG_TAIL.md`, then deletes them (DG 2026-12-04).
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

*Last compaction: 2026-11-14 (DOCSPM, after the merge) — row R became the post-merge worklist: the pre-merge table (GOAL, MPR), its counters, the road's conclusions and the done WIN1 section moved to [`archive/SYNC_SESSIONS_2026-11.md`](archive/SYNC_SESSIONS_2026-11.md); the PRs of 2026-11-14 added their residual lines. Before it, 2026-11-12 (SYNC3): the ranked rows folded into row R (detail in [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md) "Post-merge rows moved from SYNC_STATUS (SYNC3)"); the closed rows (0, 0b, R8, XP, R3, R4), the old index table and row R's history in [`archive/SYNC_SESSIONS_2026-11.md`](archive/SYNC_SESSIONS_2026-11.md#moved-from-sync_status-by-the-2026-11-12-compaction-sync3), with the earlier compactions' log.*

---

## The task list — start here (row R, the post-merge worklist)

- **The campaign (DG 2026-11-14), in order:** (1) finish latexml-oxide's open PRs and issues and ALL the Bruce Q&A residuals (the QA lines below); (2) a cutoff commit — output-changing merges freeze; (3) rerun the 2605/2606 cortex sandboxes and review regressions against runs 375/376; (4) reconvert the whole arXiv corpus in cortex (ARXIV); (5) sync to ar5iv.
- **The goal now (DG 2026-11-23): [`GOAL_v_0_8_1.md`](GOAL_v_0_8_1.md).** Two timelines: v0.8.0 final on `main` by 2026-11-30 (small reviewed fixes only: regressions, crashes, rc2 and rc3 tester reports); everything else in this list landed on `int/towards_v0_8_1`, which merged into `main` 2026-11-28; from there each task is its own PR against `main`. Each task ends fixed, ruled or moved (the goal page defines each).
- **Where it stands (2026-12-10):** **0.8.1-rc1** is cut from main `74901217f1d` (frozen for the tag, DG 2026-12-10) so
  that external applications can use this cycle's fixes before 0.8.1 final. Its release-prep pull request folds the 178
  changelog entry files (200 entries) and 158 OD/KPE entry files and sets `latexml` 0.8.1-rc1 and the sibling crates'
  new versions: core 0.8.0, engine 0.9.0 and post 0.7.0 by cargo-semver-checks' breaking findings against the published
  crates; math_parser 0.6.0, codegen 0.6.0, package 0.9.0 and contrib 0.7.0 by their public dependency on core 0.8
  (semver-checks found nothing for math_parser, codegen has no library to check, and package and contrib did not build
  for it). It is fast-tracked (DG 2026-12-10): checked by its pull request's CI and the release workflow's Linux, macOS
  and Windows suites; the full local gates and the all-years A/B of the binary against the published 0.8.0 (popT3,
  10,574 papers, 1991-2026) move to rc2. Row R's v0.8.1 list holds 256 open items (553 points; NEXTBATCH16's count on
  `d8a4d15fdef`).
- **Where it stands (2026-11-25):** the full arXiv run on the cutoff is run 397 (November 2026, 98.1 % of 2,962,950
  error-free); its regressions were classified and the clusters our changes caused fixed (#954-#964), the residue in
  row R. **0.8.0-rc1** is published as a prerelease (tag `f7f8120f349`, merged to main as #919). **0.8.0-rc2** is
  tag `f219a9e9d68` (#981), published as a prerelease on 2026-11-23 (release run 45107500545, 17 assets). **0.8.0-rc3**
  is tag `bb903363a6b`, published as a prerelease on 2026-11-25 UTC (release run 45533293760, 17 assets): #987-#1003
  (issue 995's resource cache, the CLI options, the CLI hardening, the cortex worker's runtime-binding refusal, the
  `unsafe` ratchet) and rust-libxml 0.3.27, which removes 0.3.25's 2.1x slowdown on deeply nested TikZ pictures.
  **0.8.0-rc4** is tag `9fa31b9a7ad`, published as a prerelease on 2026-11-25 UTC (release run 45664468839, 17
  assets): #1007 (a journal class's `\jyear{…}` printed as a body paragraph; ar5iv issues 353 and 301), #1008 (issue
  1006: split pages' navigation under `--sitedirectory`) and #1009 (a site directory named through a symbolic link,
  every macOS temporary directory, was refused since rc3; KNOWN_PERL_ERRORS #1334). **0.8.0-rc5** is cut from main on
  2026-11-25: #1012 (a cache closing beside another left `-wal`/`-shm` side files), #1013 (a negative LaTeX argument
  count exhausted memory; non-BMP characters kept), #1015 (issue 1011: books of thousands of `\input`/`\subimport`
  files abort at the string arena's halved ceiling; a crash now leaves its log), #1014 (Windows: the first
  conversion's format build off the `--timeout` clock; figure paths of 260+ characters) and #1016 (release builds
  bundle ar5iv.css; a stylesheet already in the destination is used as-is, OD #1165). It is tag `408aea99958`,
  published as a prerelease on 2026-11-26 UTC (release run 45764381757, 17 assets; platform check 45774240976), with
  #1019 added (a `00README` main file and a stylesheet's copies stay inside their directories). **0.8.0-rc6** is rc5's
  code plus issue 972's Grow in the base LaTeXML.css, the bundled ar5iv-css 0.9.6, the documentation pass (#1020),
  #1026 (issue 1024: the log's `w/@ other` only where `@` is not a letter) and #1028 (a team the author list names is
  an author). It is tag `c3dd8c339fa`, published as a prerelease on 2026-11-28 UTC (release run 46081631197, 17
  assets; platform check 46088182639). **0.8.0** promotes rc6 with no code change (#1030; DG 2026-11-26: a change
  after an RC takes a new RC): tag `b954c9e5162`, published as the latest release on 2026-11-28 UTC (release run
  46096516087, 17 assets, rc6's toolchain and `Cargo.lock` reused; platform check 46100713000); the rc1–rc6 Release
  entries are removed, their tags kept. Before it: the rc1 → rc5 health A/B of the published binaries (10,536
  arXiv papers, 1991–2026) found no content regression and fewer Errors; the 2605 rerun on rc5 (run 417) matched
  rc4's run 415 on all 30,079 papers, and the fleet rebuilt on rc6 then matched run 417 on all 30,079 (run 418).
  rc2 was re-issued on the large-document perf work (DG 2026-11-21): #970 (STRMWARN,
  CORELEAK, POSTPERF, CHAPLINKS, ALLOCTRIM, BIGSPLIT, mimalloc 2.3.2) and SERSTREAM (the core result serialized to
  disk; issue 777's whole book converts, 1,549 s on main 4a5aae128b2 against lualatex's 3,523 s for two passes). Main stays the release line until 0.8.0
  final; the reviewed post-release branches (COPYROUTE, ENCURL) are on `int/towards_v0_8_1`. The ar5iv sync of the run's bundles (every month, then a cache flush) is running.
- **Where it stood (2026-11-18):** the frontmatter campaign merged as PR #895 (`aeda3db4e47`, 2026-11-17; DG's 39-paper
  showcase review in runs 389–392, a 300-paper acceptance A/B, and a performance audit whose XSLT-key cost was cut to
  median −0.08 % / p90 +0.46 % vs main, the residual row R XSLTKEYc). **Cutoff = `aeda3db4e47`** (DG 2026-11-17): the
  fleet runs it, and the 2605/2606 reruns are runs 395/396, compared against 379/380. The Bruce Q&A lines below move to
  after v0.8.0 (DG 2026-11-17: "the 35 Q&A items will be carried to post-release v0.8.0"); they no longer gate steps
  (2)–(4). ar5iv-css 0.9.5 released (cortex serves it).
- **The merge (closed):** the perfect-kernel goal met on the final tree `803ce550a6`, merged into main on 2026-11-13 as `6df4632fb1` (a regular merge, DG 2026-11-13). The verdict's basis and the deferred list with each ruling: [`archive/PERFECT_KERNEL_2026-11-13.md`](archive/PERFECT_KERNEL_2026-11-13.md) "Close status"; the pre-merge table, its counters and the road's conclusions: [`archive/SYNC_SESSIONS_2026-11.md`](archive/SYNC_SESSIONS_2026-11.md) "Moved from SYNC_STATUS by the 2026-11-14 post-merge reorg".
- **Done since the merge (2026-11-14/15):** PRs #826 #831 #832 #812 (portable tests, CI lint, environment writes before the first thread), #833 (WIN1), #828 #830 #834 #835 #836 #839 #840 #813 #821 #842 #844 (issues 736 760 772 773 778 785 787 794 795 803 806 807 782 …), #837 #838 #841 (issues 755 789 809 824's isotopes), #829 #843 (Rhai and the binding macros: issues 791 792 796 825), #846, #827, #800; 32 issues closed (`gh issue list --state closed`). Lines closed here: WIN1 (#833), CORERES's pathname.rs `TEXMFROOT` write (verified before the prewarm spawn and allowlisted by `tools/lint_env_writes.sh`, #812/#831), GUARDC's visible skip (#826). Each PR's recorded residual is a line below (WIN1R, RHAIR … GRMLINT). **2026-11-14/15:** #845 (the upstream sync, UPSYNC), #847 #848 #852 #855 #864 #865 (issues 808, 695, 810/475, 853, 857, 802), #849 #860 (Rhai round H, the cheat sheet), #850 (mhchem stage 1), #854 #856 #858 #859 #862 #867 #869 (Bruce Q&A QA26, QA47B, QA24/QA58/QA64, QA91 + DEPN, QA90), #866 (LOSTF), #868 (amsppt), #870 (ODR10's two hooks), #851 #861 #863 (docs, CI); lines closed: UPSYNC, QA24, QA26, QA47B, QA58, QA64, QA90, QA91, DEPN — their residuals are IFGEO, QA26R, QA47R, QA58R, QA90R, QA91R. **DG's 2026-11-15 docs rulings, applied by ODDOC-E (docs/dg-rulings-1115):** BIB — recorded as they stand, what the `.bib` session supplies (#72's url.sty, #78's catalog line, 62zr's MathSciNet macros, bibtex.rs:3044) a bullet of #58, #73 amended by #74; OD #615 — TeX wins, llncs's "X 11" (KPE #1111; the 2026-10-16 "X 1.1" ruling retired); CLAUDE.md — the Key Concepts row `LaTeXML::Package` → `latexml_core::binding` + `latexml_package` (ORGANIZATION.md:15, :74); ODDOC-D Q1 — #993 restated as today's code (the bindings' `split_tokens`/`\lx@splitting` cut by spelling, generic binding utilities; RED `article_author_tail_let_and_stays_a_row_red` stays); Q3 — old #916 retired (inked notes' drops accepted, the seven `kernel_thanks_*_red` `status: RETIRED`, #981); Q4 — CLSFM's 19 rows for bindings Perl lacks moved from #460 to "Bindings beyond Perl's tree" (#460 keeps svjour3, elsarticle/cas, quantumarticle/ptephy, REVTeX 2.1, AASTeX); Q5 — #918's bullet in #911 states #924's amendment. **2026-11-15/16 (the pre-cutoff close):** #885 (the perf pass: typical papers −10.4 % instructions, the issue-790 book −18 %, output byte-identical; the string arena made lend-sound; libxml 0.3.24 and libmarpa-asf-sys 0.3.1 from crates.io), #886 (mutool's page ≥ 2 SVG and the SVG cache salt; MUTOOLTMP), #887 (NOTCANCEL), #888 (FLEETTMP: no temporary file outlives a conversion in the fleet), and the Windows-suite PR (`fix/windows-suite`: the Windows full suite green, TL 2026's subcaption first aid and `\caption@subtypehook`; brief `release/WINDOWS_SUITE_TRIAGE_2026-11-16.md`); lines closed: NOTCANCEL, MUTOOLTMP; the cutoff follows these.
- **The BM Q&A rows** (QA01-QA93, `~/data/pk_agents/main/bruce_qa/ACTIONS.md`, which keeps each row's text and evidence; status and rank live here) are all catalogued: the open ones are the QA lines below (QA60 site 8 as SR4/SR5, QA27 within CSS, QA75's rest as QA75 and QA75M); their pre-merge work done (QA41 → RV1 and PSF1, QA46/QA47 → QA47A, QA60 site 2 → TP3, QA75's short look, the eight upstream patches QA08, QA35, QA36, QA39, QA50, QA56, QA62 and the Perl sides of QA30 and QA45 — submitted as QA80; QA92 awaits QA02's rest); not listed — 28 done (QA01, QA02, QA03, QA07, QA09, QA10, QA12, QA13, QA18, QA25, QA30, QA31, QA33, QA34, QA40, QA42, QA45, QA54, QA55, QA59, QA67, QA70, QA71, QA82, QA83, QA87, QA89, QA93) and 10 that need no work (QA04, QA16, QA21, QA38, QA49, QA65, QA68, QA72, QA74, QA78: confirmed or noted).
- **Detail per row:** the batch reports in `~/data/pk_agents/main/agent_reports/`, the BM Q&A rows in the Q&A tracker, each deferred finding's `_red.tex` (`moves:` names its row), the moved SYNC rows' detail in [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md) "Post-merge rows moved from SYNC_STATUS (SYNC3)" under the same id. DG's pragmatic bar (2026-11-12) still sorts new findings: regressions and high-frequency / high-impact gaps first, new edge cases into this list.

  **The worklist — v0.8.1** (counts are computed by `kit/rowcount.py` outside the repository and never kept here (DG 2026-12-04); DG's patch-release budget is at most 1,000 points (2026-12-11; ≈ 500 under D-30 before) with no separate cap on hard items). Row R (525 items; 1,102 points plus 84 for the 36 items weighted on 2026-11-28 = 1,186) was split in its own order: v0.8.1 keeps the carve-out classes — regressions (12 items, 27 points), silent losses (48, 107), user-reported issues (8, 18), ar5iv open issues (4, 14), and security, crash (the Fatal-salvage family included), performance and infrastructure items (114, 258) — and then row R's first 37 other items (76 points, through QA47R); the other 302 items (686 points) are the ranked [v0.8.2 worklist](#v082-worklist--ranked-untouched-until-v081-ships-dg-2026-11-28) below, untouched until v0.8.1 ships (the per-item classes: `~/data/pk_agents/main/agent_reports/ROWRSPLIT_class_2026-11-28.tsv`). Counted as the `  - ID` bullets from here to the `---` before the v0.8.2 heading, a trailing `; N` the weight; the arXiv long tail — items under 200 articles or synthetic-only — is in [`LONG_TAIL.md`](LONG_TAIL.md), v0.8.2+; residual rule (DG 2026-11-28): a review residual under ~200 articles or
  synthetic-only goes straight to LONG_TAIL.md, while row R keeps at any reach ar5iv open issues, regressions, silent losses and
  approach-breakers, user issues, and security, crash, performance and infrastructure items — a new item of those classes (approach-breakers included) joins v0.8.1, any other the v0.8.2 list. Row inflow (DG 2026-12-09) restates this for review and writer residuals: a residual joins v0.8.1 only as a regression (against the previous main: any visible output, `tex=` included, or an Error count where TeX errs), a silent loss or wrong visible content (words, numbers, labels or references that differ from the PDF's) with a corpus witness, an approach-breaker, a carve-out above or a pick DG names; a synthetic-only silent loss goes to the v0.8.2 list; every other residual goes to the v0.8.2 list, or to LONG_TAIL when synthetic-only or under ~200 articles. An Error/Warning count, markup, attributes, a message's wording or punctuation alone (a caption separator) is not content. Every row added or moved from 2026-12-09 carries one mechanism tag right after its dash, the class of the mechanism that would fix it: `[binding]`, `[expansion]`, `[digestion]`, `[alignment]`, `[math]`, `[frontmatter]`, `[xref]`, `[schema]`, `[post]`, `[diagnostics]`, `[io]` or `[perf]`. Before the v0.8.1 publish, a mechanism-analysis pass groups the open rows by their tag, looking for one fix that clears many (DG 2026-12-09). Each item: id — [tag] task; weight — easy 1, medium 3, hard 5):


  - DIGFATAL-CLOSE — (DIGFATAL residual) a digestion Fatal now closes each pending level as its construct would (OD
    #251; DIGFATALCLOSE on int): footnotes (with a `\par`, display or list inside), authors, lists, item and description
    labels, math, abstracts, tabular cells and the caption (DIGCAP: the printed caption, number included, made from the
    kernel's copy of its text in the number's font, OD #1185; a `[short]`, listings' title and algorithm2e's procedure
    keep the hidden entry and the Warning, which counts the body without its number) — guard rows in
    `fatal_salvages_partial_document`. A float a Fatal leaves open runs its own end hooks (FLOATSALV: its number, id,
    list entry and the label after its caption; a minipage or `\parbox` claims its own caption). Left: with no hooked
    environment around the Fatal the build reads its leftover state; a `\label` in an unfinished non-float environment,
    or two `\subcaption`s in one minipage whose float caption is never reached, land on `<document>` (RED
    `rhai-bindings/digest_fatal_after_two_subcaptions_in_a_minipage_red`: the two labels name the float even without the
    Fatal, which numbers it only at its caption); a nested `table*` under a recursion Fatal keeps its outer floats
    untagged (2509.17030); suspected, unprobed: a second `Fatal:` after a streaming timeout, Rhai end hooks (and Rhai
    `after_digest_body` hooks, which now run on salvage too) reading the input left after the Fatal; the salvage-close
    hook has no Rhai setter; the salvaged text keeps the list entry's fonts (caption.sty `font=`, subcaption's size
    reach only the number); a `\label` inside the caption text, which `\@@@hack@caption@` moves after it, keeps the base
    path; a Fatal in a `[short]` shows no caption where TeX prints the long text; listings `caption={[Toc x]{}}` keeps
    the `[` in its counted text; a Fatal in an algorithm2e procedure name drops a word uncounted, and one in a longtable
    caption gives 2 Errors and an `ltx:tag` in `<td>`; a formula or a footnote inside an item label is flattened to text
    (`x+`, `Lafn`; base the same; REDs `digest_fatal_in_a_{formula,footnote}_in_an_item_label_red`); a closed
    `{array}`'s `tex=` loses its body; one paper gains an empty 73pt picture (dg-ga9409002); a Fatal in a section title
    or a `\thanks` (REDs `digest_fatal_in_a_{section_title,thanks}_red`); 2
  - DIGFATAL-EOF — (root-caused 2026-11-26) 84 of the 159 CorTeX Fatal papers end in `Fatal:Mouth:EoF`: 81 the Until
    reader (`base_parameter_types.rs:370`), 3 a `\read` from the terminal. EOFBIND landed the four Rust-only binding
    clusters (26 papers, F 26→0, words 89,667→443,511): algpseudocodex defines its own language and blocks, amsppt
    `\subheading` takes `[\nofrills]` and one argument (KPE #1344), longtable's `\longtable` carries the real
    prefix (repro `longtable_patched_at_its_lt_err`), jmlr's end marker goes before the `}` of a group holding
    `\addr`. EOFPUTBACK landed (DG 2026-11-26: at the true end of input a run-off `Until:` argument follows Perl's
    put-back — an Error, the tokens back, no Fatal; the `{}` and token readers err too; the fancyvrb `\FV@Scan` and
    l3prg `\prg_map_break:Nn` loops end at the error cap with Perl's 37 + 64 split; an alignment left open at the end
    drops its last cell's text counted by a Warning; OD #304). Its REDs: `token_true_end_futurelet_loop_red`,
    `alignment_open_at_end_of_input_drops_
    its_text_red`, `umath_primitives_undefined_under_pdftex_red`,
    `until_extra_brace_red`, `stop_ends_the_job_red` (Perl's `\stop` is `closeMouth(1)`). Left: pgfsys `\pgfsys@begininvisible`
    delimited (2-3, MED, needs a design for hidden text across cells); SHARED: PiCTeX `\put` ` at ` (7),
    `\endcaption` (3), nath ` \@nil` (3); FAITHFUL: plain `\\#1pt` stubs (7), old ebproof copies on a removed
    `\__int_value:w` (6+1); amsppt `\endtopmatter` is `\outer` (amsppt.sty:515, TeX §336; HARD: hep-th9210069,
    hep-th9310045, math9504204, nlin0306053); none of the four papers once listed as Perl-recovers-where-we-Fatal Fatals on main any more (2026-11-28):
    2607.19246 0/0 with more words than Perl, astro-ph0012068 SHARED (1 Error, Perl 4), 2501.11844 fixed by IEEEAPPX
    (PR #1045), math0312174 fixed by AMSPPTMAT (PR #1046; its 9 `\enddiagram` Errors are SHARED). EOFBIND REDs: `noskipsec_reset_by_document_red`, amstex midspace,
    `jmlr_braced_addr_marks_shared_red` (2409.18592: Zöllner's FZI), jmlr marks leak; 3
  - TEXTCIRCLED — [digestion] (issue 1137; DG 2026-12-02: deferred, unclear without more discussion) `\textcircled` with
    markup or more than one character: ours turns `\textcircled{\textbf{a}}` into ⓐ and drops its bold or colour without
    a word (`sect13.rs:1369-1396` builds a plain box), and `\textcircled{$\mathbb{R}$}` or `{ab}` print their source
    plus U+20DD, as Perl does (KPE #361); pdflatex draws the content inside one ring. Options: the ring around the
    digested content (`<ltx:text framed="circle">` and a CSS rule), or a single-character fix with a counted Warning; 3
  - DEFER — label forms deferred too (DG 2026-11-15): typeset where printed through `defer_print` (stomach.rs:2778, :2828), one rule for every deferred form (index, glossary, bibitem, label); retires #748's `\ensuremath` retry and the 2026-10-02 option A (#418) — post-cutoff, MED, with an A/B (#778, #845 shapes); 3
  - NATBIB — #123 (DG 2026-11-15): faithful to pdflatex's decision boundary — the citation mode decided ONCE, as early as our stages allow, and recorded as metadata (an XML attribute or a processing instruction) where post-processing needs it; replaces the per-cite post-pass (crossref.rs:2182 `make_bibcite`) — post-cutoff code target; 3
  - PANEL — #885 vs #138's `sole_graphic_width` (latex_constructs/mod.rs:5964) (DG 2026-11-15): wait for #193 — the entries stay separate as today's code; consolidate, retiring #529's and #339's workarounds, when #193 lands; 1
  - CT1b — CT1b; 1
  - CT1d — CT1d; 1
  - HG2 — HG2: 182 DEL1-kept guards + a no-content-assertion fence; 3
  - RB1h — RB1's hyperref condition; 1
  - SMB1 — Separator meaning B1: engine snapshot; 3
  - SMB2 — Separator meaning B2: contrib helper; 3
  - SMB3 — Separator meaning B3: emitter `before` from the ink; 3
  - SR2 — SR2: a marked net note on the author block keeps its marks/markup or routes to the authors (SR1b open a; 2405.12817; pre-existing); 3
  - SR3 — SR3: the block note keeps _net on the creator route (floor + Warning; SR1 open c); 1
  - ARAB — \arabic etc. on an undefined counter (DG ruling); 1
  - FOC1 — FOC1: 0-wide foreignObject (\rlap in a node) browser render check; CSS nowrap if text breaks (DTL1a Q7); 1
  - RAWS — On-disk raw-class dependency-scan RED; 1
  - RAWDEFR — raw `.sty`/`.cls` reading as the default (#910, OD #1080), papers whose output moved: 1502.07025
    (ut-thesis, a local stephenpack.sty, tikz/tikz-cd/ytableau) 123× `malformed:svg:g isn't allowed in <ltx:equation>`,
    21 unmatched `</svg:g>` and `{preliminary}` undefined, errors 7 → 147, though the output under Perl's loading was
    nearly empty (11 words → 37,878; RAWSVGEQ); 1401.8205 (copernicus.cls raw) loses its Received/Revised/Accepted dates
    (RAWCOPERNICUS); 0801.1806 (iaus.cls raw) warns `\end{document}` inside a group (level 1) and drops its `[Author
    (year)]` bibliography labels — check against the PDF (RAWIAUS); from the RAWDEF study: codedoc (a TL manual)
    Fatal:Mouth:Recursion, 2309.07511's ctex a new Error (the fandol fontset unavailable), circularglyphs' TikZ text on
    a path lost, 2312.09266's background.sty notice moved. Root-caused 2026-11-23: none of it reaches the fleet (`--preload=ar5iv.sty` already loads raw; rc2 ar5iv = default counts). RAWIAUS labels: faithful — iaus.cls:1221 `\@biblabel` is empty and the PDF prints none (drop it); its group warning and stray "n" are fixed by MTARG (v0.8.0, OD #265: the deposit and replay of an argument-taking `\@maketitle`; ~1,665 iaus.cls papers, 0801.1806 0 Errors / 4 Warnings). RAWCOPERNICUS: faithful too — copernicus.cls:493 discards `\received` etc. without the logo file, but FIDELITY_CHARTER §2 keeps authored text: a raw setter that discards its argument should hand it to the frontmatter under OmniBus's date roles (`title_page_check.rs` ~:440; HARD, ~411 copernicus papers). 1502.07025: a gain (11 → 37,878 words) whose 147 Errors are YTABMATRIX; 3
  - SVA — SV-A: \csname via \ifincsname; 3
  - QA11 — the native pgf/l3fp inventory's rest (done 2026-11-14: `agent_reports/report_QA11.tsv`, probes `scratch_QA11/`; l3fp native 0/72k mismatches and pgfkeys 0/33 KEEP, raw pgfkeys +5.6…+16.9 %; pgfmath 34/90 differ from pdflatex, 29 Perl-origin; Root A — expandable closures run inside TeX's optional-space scan after a unit, tex.web:8869, 2606.14412's 55 false E, repros `scratch_QA11/rc/rc.tex`, `rc2.tex` — is QA11A, PR #872 merged): Root B, a dimen register above `\maxdimen` raises no "Dimension too large" (gullet.rs:4719-4734 skips tex.web:8870-8872's attach_sign check; `scratch_QA11/k1/k3.tex`; Perl the same; an Error-boundary batch, census first); DROP-FOR-RAW after an A/B: `\pgfsetdash` (pgfsys_latexml_def.rs:996), `\pgfmathsincos`, candidate `\pgfmath@smuggleone`; native pgfmath misses TeX's Errors on `123456789/1000000`, `-1e5/10`, `1/0` (OD #259), `"a"=="a"` — fold into OD #1012; 3
  - QA14K3 — twocolumn/multicols geometry (TWOCOL/MULTICOL): today one 345pt page for every class (Perl's halving, article.cls.ltxml:33, undone at `\begin{document}`, latex_constructs.pool.ltxml:321; ours sect02.rs:144; latex.ltx:9481-9485's `\if@twocolumn` dropped) where pdflatex's `\columnwidth` is 229.5/252/246pt (article/IEEEtran/revtex; ≈346k papers' column images 1.4-1.5× print size, `figure*` 0.67-0.73×; `{multicols}` keeps full width, multicol.sty:286-291, ≈1.25k papers, 2×). DG 2026-11-15: follow TeX's geometry, but "tricky, because of the impedance mismatch between TeX sizing for the PDF output and our expectations of theming and reflowing the HTML output on any device width" (ar5iv.css normalizes image sizes) — post-cutoff, design first: a study of ar5iv.css's normalization and 2-3 designs (e.g. sizes relative to the container, a fraction of `\columnwidth`/`\textwidth`, keeping TeX's proportions without breaking reflow) before any code (`agent_reports/report_QA14.tsv`). Error witnesses (the stricter overflow check, 2026-12-05 `RC_DIMENTOOLARGE` root B): 2604.08953 (E=2), 2412.03297 (E=3), "Dimension too large" from a 345pt `\columnwidth`; 5
  - FLTW — float widths not modelled as `\@xfloat` models them (revQA14A, revQA14Ab; narrowed by FLTW, OD #1236,
    KNOWN_PERL_ERRORS #1399: an `\@xfloat` float's line, a wrap float's `\columnwidth` and its graphics' widths, a
    sideways float's registers and a floatflt float's `\hsize` are pdflatex's). Left: twocolumn
    `figure*`/`table*`/`algorithm*` read 345pt vs `\textwidth` 469pt (`\@xdblfloat`, latex.ltx:17556
    `\linewidth\textwidth`) and a twocolumn wrap float's column (QA14K3's whole-document column); the rest are the
    LONG_TAIL notes FLTWSUBCAPBOX, FLTWXFLOATCALLERS, WRAPZEROWIDTH, WRAPSTUFFWIDTH, FLOATFLTTABWIDTH; 2
  - QA19 — the schema-extension inventory for BM (PR #874 merged, with QA85): two schema changes with no OD entry — abstract/acknowledgements `Labelled.attributes` (from the arXiv fork, `8d9189f7e46`) and `role_side` (planned internal, `docs/math/MATH_PARSE_RESIDUALS.md`) — and S9's, decided after the OD rewrite (SCHEMA_EXTENSIONS.md lists them); the compiled `LaTeXML.model` still lacks `role_side` on `XMHint`/`XMRef` (checked on main 2026-11-23) though the `.rnc`/`.rng` have it: recompile or explain (QA1985b; ODDOC-B2); 1
  - QA22 — Page furniture kept as metadata (QA22/QA23, census done): element designed with BM, implemented; 5
  - QA43 — the binding-retirement census's rest (done 2026-11-14: `agent_reports/report_QA43.tsv`, probes `scratch_QA43/`; of 434 `*_sty.rs`, 173 keep (markup), 94 `DefMacro` copies (86 already raw-load), 60 stubs (41 with no TL 2025 raw file), 1 perf shim; 40 probed; the 16 RETIRE-SAFE kept — times 5101 users, mathrsfs 4426, xspace 3652, balance, placeins, lmodern, stfloats, helvet, fullpage, eucal, courier, indentfirst, euscript, etex, afterpage, overpic 376; raw better for xspace before `\footnote`, eucal/euscript, overpic; each binding ≈7-18M instructions on a ≈1.0G floor, 0.7-1.8 % — DG 2026-11-15 deferred their retirement until after the release, to revisit with real-paper cost measurements): 11 NEEDS-WORK — raw geometry `Error:unexpected:\fi` after "detected driver: pdftex" (8.3k users; `scratch_QA43/probes/geometry/raw2`, pdflatex clean; a kernel gap if a paper ever raw-loads geometry), microtype `\MT@setup@*` undefined, fancyhdr/textcase/footmisc/newtxtext cost; the newtxtext binding leaves `\textsu`/`\textlf`/`\textosf` undefined; 3
  - QA47R — the kernel hooks' residuals (#856, #862, #869; QAB1, revQAB2b; QA47RA closed the DefEnvironment begin hooks'
    `\@currenvir` and `\@currenvline`, OD #1242; their end-side frame was QA47RE, OD #1248): the label hook runs after
    the label is recorded (`macro-state/label_hook_sets_the_reference_text_red`; not an ordering matter: our `\ref`
    prints the step's tags, never `\@currentlabel`, so it waits on the author-set `\@currentlabel` mechanism,
    `lists/item_label_sets_currentlabel_in_a_nested_list_red`, deferred 2026-10-20); `\emph` calls no `\selectfont`
    (`selectfont_hook_on_emph_red`); the kernel abstract never applies article's `\small`
    (`abstract_begin_hook_size_under_the_class_small_red`); a begin hook's typeset text joins the abstract's first word
    where amsart/revtex4-2/elsarticle print it before the title (`frontmatter_api.rs:606-615`;
    `macro-state/amsart_abstract_begin_hook_text_before_the_title_red`); cost: initialize_all at `\begin{document}`
    (latex.ltx:15360) — every body `\UseHook` re-initializes (0.7M instructions; content.rs hooks 1-3M each), the unused
    undeclared one-time hook's clear code (OD #1048), 2,000 `\IfHookEmptyTF{label}` under cleveref +25.7 % (TeX's own
    cost); NIT `sect13.rs:1154-1156` `hook_use_tokens` re-checks the store; 3
  - QA69 — an encoding with no fontmap decodes as OT1 (`tex_fonts.rs:228-261`; SHARED with Perl `TeX_Fonts.pool.ltxml:169-176`), told only by `Info:missing_font_encoding`, so a wrong glyph is uncounted: T5 (≈480 papers; a wrong `"`/`<`/`>`/`|` in ≈240: 2406.15888, 2511.17955, 2605.10376), L7x, IL2 (pdflatex agrees) and U (harmless); below the bar, no shipped map — plan (HARD): derive `<ENC>_fontmap` while `<enc>enc.def` is read (`\DeclareFontEncoding`, sect08.rs:1127), seeded with encguide §3.1's ASCII slots, symbols from bound LICRs or the inverse of `<enc>enc.dfu`, composites by NFC, U excluded (per font); RED `unicode-catcodes/qa69_t5_ascii_slots_red.tex` (pdflatex `an "overrider" a<b>c |x| "<| “q” "<`); 5
  - MHCHEM — a semantic mhchem binding (DG 2026-11-13: deferred, planned; Perl ships none; stage 1 merged as #850, its rest MHCHEM-BM; #837 prescripts and #838 arrow heads fixed the raw path's isotopes and `<=>`): option (a) of study `agent_reports/2026-11-13_MHCHEM0_report.md` —
    a thin binding over mhchem's output layer (`\__mhchem_output_coreFive:nnnnnnn`, mhchem.sty:2774; amounts, `+`, arrows, bonds), keeping its parser:
    element tokens (the run split on `[A-Z][a-z]*`, mhchem keeps "MoO" one slot), `mmultiscripts` for isotope/count/charge (charge lifted to the
    formula, minus U+2212), arrows as relations, one `<math>` per `\ce`; ~0.9 % of arXiv (~13k papers; 6,268 calls in the 30k census: 53 % counted
    formulas, 14 % isotope prescripts, 7 % charges); raw path costs ~0.22 s per `\ce` (148 → 34.8 s) — a perf item first; issue comments #824/#825
    record the detail; 5
  - REL — A release; 3
  - G1 — Run 329's open residuals (PushbackLimit, TooManyErrors, the `handle_template` panic, …); 3
  - T2 — Test API stage 2: 37 test files still spawn binaries; 3
  - PGRE — pgfmath's parse-failure Error (EB1, held by PGR1): fires on 3 pdflatex-clean papers by three mechanisms (1612.06541 tikz-cd anchors under its shipped pgf 3.0.0; 2006.16998 `\d` in `\pgfextra`; 2208.01735 collectcell + `\IfDecimal`); leftover text dropped silently until then; 3
  - AUMK — answered marks hidden on both sides: the kernel `\author` whose own lines answer its names' marks (`kernel_author_lines_answered_marks_hidden_red`, as Perl), its authblk sibling (`authblk_author_line_answers_one_mark_red`), authblk's own `\author[1]`/`\affil[1]` generated marks dropped (`authblk_labelled_marks_dropped_red`, as Perl) (P4b2b, revP4b2b); llncs `\inst` names whose marks a macro prints hide the institute's marks too (`llncs_inst_names_macro_marked_institute_marks_hidden_red`; P4b4a: 1803.02579, 2201.04974, and CL166's seven: 0807.2091, hep-th0502229, 2412.12966, 0706.0112, 0803.2400, 0808.1862, 2508.08560's name marks); 3
  - P4CRN — P4cR1's residuals: a name's mark in a box with a space lost uncounted
    (`ieee_name_mark_in_spaced_box_lost_uncounted_red`), an unmatched e-mail address on a nameless creator when local
    parts run out of name order (`ieee_email_run_unmatched_address_nameless_red`, 2409.10792, 2410.09414; a ruling
    first), `unanswered_mark_lost`'s wording for a `ref:` mark (revP4cR1); 3
  - OMNT-RESIDUAL — (OMNT landed 2026-11-27: `serves_document_class`, OD #851, guard `perfect_kernel_batchomnt`) left:
    CREATORNOTEORDER, a creator's mark-only note placed before its thanks note (pdflatex: source order; RED
    `creator_notes_keep_their_source_order_red`; 2609.04243 under scrartcl); OMNTSETTLE, the class-load check declines the
    title block for a class-level `\thefootnote`, `\let\thanks\footnote` or a latex.ltx-bodied `\thanks` where pdflatex
    still prints fnsymbol marks (no glyph, the safe side; RED `raw_class_thefootnote_outside_maketitle_keeps_fnsymbol_marks_red`);
    siamonline220329's own `\@fnsymbol` (7 = `\#`, siamonline220329.cls:506-510) vs latex.ltx's (7 = `**`, latex.ltx:10224),
    suspected, no witness; the other `is_document_class` readers (llncs, revtex4*, aastex, svjour/svjour3, iopart, ieeeconf,
    the two-column check) to `serves_document_class` in their own batch with an A/B; one `\fnsymbol` ∥ vs `\@fnsymbol` ‖
    table (1612.04529's 6th mark); `note_document_class_binding` (`ledger.rs:566`) duplicating `stand_in_copy_request`
    (`content.rs:2646`); REDs `dmtcs_body_footnotes_roman_after_maketitle_red`, `dmtcs_two_authors_affiliation_lost_red`,
    `raw_class_own_maketitle_fnsymbol_marks_red`; 1803.08102's perpage `\c@pchk@footnote` warnings now reached; 3
  - P4LR — P4b4a's list-cut residuals: a `tabular`'s `\affmark` rows keep the base's owners, Ann all three lines
    (`llncs_institute_macro_marks_tabular_rows_red`); `\textcolor{blue}{$^1$A, $^2$B}`'s second entry loses its colour
    (`llncs_institute_marks_in_textcolor_second_entry_color_red`, S2); 2608.21425's `nancyzhzhai@` e-mail loses its size
    (`llncs_institute_parbox_email_line_keeps_size_red`, the emitter's address cut); Reach (census 2026-11-24): 11/30k ≈
    1023 papers; 3
  - P4ENV — an environment's size (`\begin{footnotesize}`, 2506.05954) on no piece of the list it spans (`revtex_affiliation_footnotesize_env_size_lost_red`); 1
  - UNCW — wordless `\thanks` notes rendered (keyed by their place, as a picture's note), after measuring their real reach (UNC: lexically ≤ ~1,500 arXiv, most expanding to words); 3
  - AUTC — hep-ph0301204 +0.60 % (a 1,000-name probe +4.6 %): the cost of emitting the gap marks AUT1 keeps — make a shown mark's emission cheaper (AUT1b); 1
  - GAPC — a shown gap mark loses its trailing comma (0704.2093; CL168); 1
  - GAPS — `$^{1,*,**}$` after a name shows `1,∗`, the `∗∗` (the corresponding-author note's) not shown (1507.03321; CL168); 1
  - PERF — the perf + RAM pass, remaining levers (#346) — DG 2026-11-12: after the merge (each bundle's cost bar ≤ +0.5 % blocks slowdowns); RAM witness 2605.17422 (4.04 GB peak RSS; Fatal:oom at the fleet worker's address-space limit in runs 368 and 375); 5
  - FMPL — the frontmatter perf levers (FMPERF 2026-11-13; after AAS1 the >1,000-author AASTeX papers stay +7.3 / +8.3 % vs the 2026-10-31 audit: the author blocks' rehearsals ≈0.33 G, `emit_commands` ≈0.53 G diffuse, entry digestion +0.3 G — DG: after the merge; P23's ~25M gap); 3
  - CWDSCAN — (TEAMFUZZ2 helper 2026-11-27) a conversion reads its working directory about 400 times, and each scan is O(files in
    the cwd): in a ~78k-file folder that costs ~6 s of system time per conversion (7.2 s vs 0.35 s in a small folder). A user
    converting inside a large folder pays the same. Next: `strace -c -e trace=getdents64,openat` in a 50k-file dir vs an empty dir
    to find the caller(s) (kpathsea cwd lookups, PR #926's nocase dir cache, or FindFile's local-dir probe), then list the cwd once
    per conversion and invalidate it on our own writes. Bar: byte-identical output, and the large-dir conversion within 5 % of the
    small-dir time; 2
  - T1 — the repro suite move (`tools/perfect_kernel/repros`, 1,469 files → `latexml_oxide/tests/repros` header-contract trials; drain `tools/`; memory `project_repro_suite_move`) — DG 2026-11-12: after the merge; 3
  - ARXIV — L7, the full arXiv rerun on the merged head (stream G; ~2.96M papers, ~3 days; the last complete one run 397, November 2026, on the cutoff; run 336, 2026-10-10, before it) — DG 2026-11-12: after the merge, from main; its new Error/Fatal clusters classified into this list; 5
  - NOTEX — a machine without TeX Live (OXIDIZED_DESIGN_DIVERGENCES #1095; CI `notex` + `tools/notex_smoke.sh`): the test suite is a TeX Live suite by design — without TeX it fails 2883/8468 (2026-11-19, docker `latexml-notex:check`), all on files only TeX Live has (hyperref's raw keyval/kvoptions/… in 989, expl3 220, revtex4-2.cls's `\@FMN@list` 175, listings' language files, tikz, babel); a visible skip policy is open if wanted. Rust-only: `\usepackage{array}` warns `missing_file:expl3` there (array_sty.rs's `\ExplSyntaxOn` blocks fire the expl3 autoload; Perl's binding has none). The kpathsea crate's own one-time stderr notice (0.3.4 lib.rs:433-434) stays: rust-kpathsea is a general-purpose crate, not latexml-oxide's (DG 2026-11-19).; 3
  - CI — CI under 30 minutes on `main` (workflow edits, a PR tier) and CIPERF's rest (DG 2026-11-12): TC0's test-cost levers (in-process for the non-CLI spawns, eager = streaming checked once per repro, batch68d's per-name `kpsewhich` loops, the long-pole tests, table-driven guards); CITLIMAGE (DG 2026-11-18: held after the numbers) — the Linux shards and asan in `ghcr.io/tkw1536/texlive-docker:<year>` instead of apt's Ubuntu TeX Live: a healthy apt install takes 76-210 s per shard, the image ~4-6 min (scheme-full with docs and sources, ~17 GB; a job-level `container:` runs out of disk, release-dumps.yml:150-171), a speedup only with a slim tag; if apt stalls persist after #907/#915, cache the `.deb`s in actions/cache first; 5
  - MACFLAKE — `perfect_kernel_batch56::inline_pictures_in_paragraphs_stay_memory_bounded`, a memory-bound guard, hit
    the 110 s wall clock (`Fatal:timeout:wallclock`) on a macOS shard (run 44309107329) and passed on the next PR: raise
    its timeout, or assert the memory bound without the wall clock; 1
  - PUSHPIPE — `git push` with its output redirected to a file sometimes exits 141 (SIGPIPE) right after the pre-push
    lint's "all checks passed", and nothing reaches the remote; a plain retry succeeds: find the pipe that closes early
    in `.githooks/pre-push` or `tools/lint.sh`; 1
  - TOKLOCLINT — under the `token-locators` feature (ar5iv-editor's build; CI never enables it)
    `latexml_core/src/definition/constructor.rs:49` trips `unused-qualifications` (`crate::token::TokenStart`): drop the
    qualification, and add a CI `cargo check --features token-locators`; 1
  - CORTEXTESTS — cortex_worker's own unit tests (`archive_tests` among them) now run in CI (`--bin cortex_worker`,
    CORTEXRSS) and in the gates (`gates_pk.sh` CORTEX_TESTS); left:
    `cortex_worker.rs` keeps its own `find_main_tex`/`collect_tex_files` (:1158, :1190) beside
    `latexml::main_tex::find_main_tex` — call the library's; 1
  - TESTTMPLEAK — tests leak temp dirs: `latexml_post/src/graphics_cache.rs:807` makes a `gcache-shared-<nanos>` per
    test process (one per test under nextest; 12,427 found on the dev host) and never removes it;
    `latexml_core/src/common/model.rs` `schema_primary_ns_becomes_default_document_namespace` (~:1508) lacks its
    siblings' `remove_dir_all` (1,622 `lxo652out_*`): a per-run dir keyed on `NEXTEST_RUN_ID` (or self-cleaning of stale
    ones) and the missing remove; 1
  - 0c — Noticed in the perf work: `source3` output depends on RSS, `SASnRdisplay`, pgfmath's f64 functions, a Timeout's 39-byte XML; 1
  - AR5IV — ar5iv tracker residuals: the close-out list, #472/#556 Rust-only, the unclassified four; 3
  - STARTTOC — the kernel `\@starttoc` loses any raw list (Perl the same; 29 TL manuals): emit an untitled `<TOC lists=ext>`, audit its callers, offer to Perl (`2026-11-13_TOC0_report.md`); 3
  - EMIT — 0906.2789's `{\em …}` affiliation loses its italic, uncounted (GRP1/LOGO1 lateral; CL171a); 1
  - GUARDC — the guards as table rows with one shared helper set (`cluster_package_guards` 177k lines, ~32 per test; `convert_clean` ×48, `convert_counted` ×32): −40..−60k lines and CI time (the visible skip done in #826: `util::test::Requirements`, one `skip()`; `2026-11-13_REPO0_report.md`); 3

  *Folded 2026-11-15 (ROWR1): the 2026-11-14/15 reviews and studies, and the merged PRs' residuals:*

  - XDEFP — a PERF lever (post-cutoff): our 1.45-1.75× excess over pdflatex on `\xdef`/`\cs_gset_nopar:Npx` with `\unexpanded` copies — `Tokens::pack_parameters` looks up a meaning per CS and goes through a VecDeque, and parameterless macro bodies are copied onto the pushback where TeX's back_list is O(1) (tex.web §323); HOOKINITb profile `/home/deyan/data/pk_wt/scratch_HOOKINITb/prof/`; options: a single-pass pack_parameters, a cheaper `\unexpanded` copy, a design study for shared token lists on the pushback (also OD #326's 5M pushback limit); 3
  - I777 — issue #777 (the slowdown as a document grows): profile the reporter's document now that #802 is in (#865; ISSTRI, `agent_reports/2026-11-14_report_ISSTRI.md`); 3
  - I802R — #802's follow-ups (#865): ~44 whole-document predicate XPaths in latexml_post (`document.rs:1450/1458/1634`, `math_processor.rs:209`, `crossref.rs:1863,2079`) and frontmatter `insert.rs`/`relocate.rs` each fail past libxml2's 10M node-set cap — reuse `xml::descendant_or_self_elements` / `Document::find_elements`; a no-namespace script XMTok keeps an unreferenced id (`math-parse/unparsed_script_token_outside_ltx_namespace_red`); kit `probe.sh` counts only `^Fatal:` at line start and passes no `--timeout` (a wallclock Fatal after "(Finalizing..." went uncounted); 3
  - I857R — #857's residuals (#864): a real-Safari check of ar5iv-css's WebKit rule; a `\bibitem[Smith et al.(2000)]` label with spaces classed numeric (2003.13016) may be spread by justification in WebKit; a nameless biblatex `\textcite` prints "[2]", classed numeric, where the PDF prints "No Author Misc [2]" (OD #786's open gap); natbib `\citet`'s "(author?)" placeholder lost, uncounted (`index-bib/natbib_citet_unknown_author_red`); lrec's `\protect\citename` bibitem loses its `)` (pre-existing); 1
  - I694 — tcolorbox: flow-content boxes degraded to a semantic CSS block in HTML, where the fixed-geometry SVG overflows (issue #694);
    the largest ar5iv blocker (open issues 330 362 392 432 434 467 483 515 532 536 552 565 568 587 595; AR5IVTALLY 2026-12-12).
    DG 2026-12-12: v0.8.1 behind the full A/B; labels via a tcolorbox-specific block or an inline label child, not by widening
    `ltx:block`. Design `agent_reports/ADV_I694_2026-12-12.md`; batch 1 (plain-frame boxes) on `pk/I694`; 3
  - I783P — #783's post-merge author lines (revI783, revI783F; pre-existing unless noted): aistats address rows — Eve East's "Univ E" unclassed while Ann's "Univ A" is classed (77o), a shared one-column aistats address unclassed while two-column ones are; REDs `author_lines_783_center_first_line_red`, `author_lines_783_list_by_order_email_red`, `author_lines_783_declined_email_red`, `author_lines_783_ieee_authorblock_red` (IEEEtran `\IEEEauthorblockA` lines behind the pop-up); 0708.2995's author block shows the Fax line before the e-mail and drops the word "email:"; math0111266's second author "Moreno-Frías, M.A." stays a contact line, not a creator, and "F.J." loses its final dot (base the same); `cluster_cli::browser_render_author_lines` is opt-in (SKIP unless node + playwright-core + Chrome; `LATEXML_BROWSER_TESTS`), so CI enforces only its CSS-string and XML halves; 3
  - I790P — revI790A (issue #790, PR #876 merged): `keep_point_out_of` + the `text_run_font` walk cost +0.13 % on 0710.4421 — a text-node discard could compare with the point instead of walking (the replace-node coalesce and trailing-whitespace sites); 1

  *Folded 2026-11-15 (PERFFOLD): the perf pass's residuals (int/perf, rust-libxml 0.3.24, libmarpa-asf-sys 0.3.1, PDFCMP):*

  - LXOOM — a libxml2 out-of-memory under `--max-memory=8192` aborts the process: 1111.1264 SIGABRTs on base and int/perf alike ("failed to create element td", then every XPath fails; 8 vs 18-19 Errors only because PERFE's walks replaced most XPath calls; no XML written) — it should end in a clean MemoryBudget Fatal (`Stomach:MemoryBudget`, stomach.rs:546) (combined A/B INTPERF5 vs MAIN884, 999/1000 identical) — post-cutoff. 2026-11-23: not reproducible within 180 s (wall-clock Fatal at fragment 2048, RSS 4.4 GB rising). Deferred, decided by difficulty (DG 2026-11-23); 3
  - COREPOST — R9, the core→post in-memory handoff (PERFK stopped, nothing landed; probe 9af0496b2ae "NOT FOR INTEGRATION" on `perf2/core-post-handoff`): DG's design rule (2026-11-15) is to keep both paths, serializing for core XML without post and passing the document object when post runs; the reparse normalizes 1.31M indentation text nodes, attribute order (27 % of elements), 28 text merges, circuitikzmanual's `xmlns:xlink` stored as a plain attribute, encoding NULL vs UTF-8, and the streaming spill placeholders need the string; in-memory normalization costs ~60 % of serialize+parse → best case ~0.5-1 % typical; needs an ordered attribute visitor + non-registering text creation in rust-libxml, and a DG ruling on post's `fallback()` echoing the core XML as the .html on a post failure (Perl: undef) — post-release; 5
  - SPINEG — the streamed spine's math parse builds its own grammar (`latexml_oxide/src/core_interface.rs:657` `MathParser::default()`) instead of sharing PERFA's per-conversion `math_grammar` (:886) — one more grammar build per streamed conversion, ≈0.02 % (revPERFA) — DG 2026-11-15: post-cutoff, low priority ("maybe we won't need that improvement at all"); 1
  - ARENAF2 — the string arena's F2: our own safe never-moving store (0 unsafe) in place of string-interner's BufferBackend; DG 2026-11-15 chose R+ now (ARENAR + ARENARb: unsafe in arena.rs 10 → 1, lends borrow the arena, an Rc<str> overflow page) and F2 later, measured per document on small papers (advisor #2: 2604.01119 makes 5.4 M arena entries in 0.58 s, so +1 ns/entry ≈ +0.9 %); 3
  - MODELWC — `model.rs:1034` `namespace_wildcard_sym` interns its `ns:*` probe (`arena::pin`, called at :1000/:1122 on every tag-frame miss), growing the arena permanently; `arena::get` answers the same in production, since a never-interned key has no frame — the test helper `wildcard()` (:1288-1290) expects `Some` for an uninterned wildcard and changes with it (pre-existing; ARENARb's item 7 covered only `set_allows`' probes, revARENARb); 1
  - POSTLTX — `latexml_post/src/document.rs:100` `is_ltx` wraps a Namespace and builds an owned href per call → `with_namespace_href` as the sibling sites do (:1035/:1066/:1087) (revMEMC, pre-existing) — post-cutoff; 1
  - XWALKRO — core `xml::descendant_or_self_elements` (`latexml_core/src/common/xml.rs:416`, behind `Document::find_elements`, PR 865) wraps a registered Node per element; test on RoNodes and wrap only the matches, as PERFD did in post (`latexml_post/src/document.rs` ~:340-430) (left by PERFD and PERFG; XML runs too); 1
  - RLXF — rust-libxml after 0.3.24 (`~/git/rust-libxml`): a rust-owned node still HELD when its document drops is a use-after-free (documented rule kept, LIBXML24b), and cached unlinked wrappers freed at drop (review B (6), deferred); the documented 120-byte LSan leak (unlinked-node case); `holds_property`'s guarded first-property read could go unguarded (sanity check: the guards cost `walk_node` +0.82/+0.86 %); 14 `cargo doc` warnings in files 0.3.24 did not edit (LIBXML24 open (5), recheck). 0.3.25/0.3.26 (2026-11-23,
    now required) say they fix the first two (a document's drop neutralises its wrappers and frees a rust-owned node;
    an unlinked-and-relinked node keeps its wrapper): re-run the LIBXML24b repro before closing them; 3
  - DEPS080 — before v0.8.0 (DG 2026-11-17): study `agent_reports/2026-11-18_DEPS080_dependency_review.md` §4-5. DONE (chore/deps080): A2 deny.toml notes (the distribution binary ships rhai/smartstring; chrono is direct and via pericortex), A4 `once_cell` → `std::sync::LazyLock` (direct dep dropped from 5 manifests). LEFT: A1 marpa fork on `bindgen 0.73` or pre-generated bindings, publish libmarpa-asf-sys 0.3.2 (−4-5 build crates); A3 refresh the fleet checkout's stale lock at the next fleet rebuild (clears the libmarpa-asf-sys license-exception warning); A5 clap `default-features = false` (~6 crates; CLI help loses colour and "did you mean" — needs DG); A6 size levers in our code (`build_model` as data, DEP-15 outlining of the top `load_definitions`); CHRONO after v0.8.0; 3
  - XSLTKEYc — (DG 2026-11-17: "Accept, row R") the author-note XSLT still costs 2405.13379 +1.00 % and 1706.03762 +0.59 % instructions vs main (PERFAUDIT basis: REGFIX vs the #895 head, html5 production recipe; 38/40 docs within +0.5 %, median −0.08 %, p90 +0.46 %): the note templates' own work and the per-note `use` of `f:creator-note`, chiefly kind O's scan of a note's text for its opening glyph (about half of 2405.13379's excess is outside the stylesheets). Options: compute a note's opening glyph once when the XML is built (an attribute), or look it up only within the note's own block. Also `f:glyph-elsewhere`'s third key makes 8 walks under the root's non-excluded children (~2M on 1706.03762): lazy like the `printed` node set, since it is read only when a shared mark's glyph may print elsewhere. WISDOM #105 has the method.; 3
  - FMTSIGNAL — after a first-run format build, a later SIGTERM/SIGHUP still exits 130, not the true signal status:
    re-exec after the build, or build in a child process (Gemini's CLIHARD review, GEMINI_ARCHIVE_2026-11-25.md L367); 1
  - UNSAFE937 — after v0.8.0 (DG 2026-11-20): move away from `unsafe` per issue #937 — 110 sites at #935 (~89 shipped,
    ~21 test-only), almost all at OS/C-library boundaries. Phases: an unsafe-count ratchet; Unix syscalls → `rustix` (a
    direct dependency since #935; `lsp_server/unix.rs`, `watchdog.rs`, getrusage/flock/geteuid/dup, `process_group(0)`
    for `setsid`); glibc `malloc_trim`/`mallinfo` → the allocator's safe API; no process-env mutation after startup;
    safe libxml/libxslt wrappers upstream in our crates; `unsafe impl Send/Sync`; isolate the rest (signal handlers,
    Windows/macOS queries). Target ≤ 15 shipped, 0 test-only; every PR byte-identical on a fleet A/B and perf-neutral.
    Done: phase 0 and part of 1 (PR 1000), phase 5 on int (UNSAFE5: the 3 `unsafe impl Send/Sync` markers dropped,
    `NO_PROPERTIES` a const empty map; ratchet 80 → 77 blocks, 83 → 80 keywords), phase 1 rest and phase 3 on int
    (UNSAFE6: log mirror, cause record, `getpid`, stderr through rustix; one `getrusage` helper; `--init` writes no
    environment; 80 → 69 keywords, 77 → 66 blocks). Phase 2 step 1 on int (UNSAFE7: `mallinfo2` ×4 and `mi_collect` ×2
    behind `heap_trim::c_heap_mb`/`collect_rust_heap`, one block each; 69 → 65 keywords, 66 → 62 blocks; byte-identical,
    perf-neutral). Left: phase 2 `malloc_trim` (UNSAFE937.2, a fleet measurement first) and the test-only `mallinfo2` in
    `tests/112_fragment_yield.rs` (a `c_heap_bytes` would take it, 65 → 64; phase 6), phase 4 libxslt (2 shipped;
    rust-libxslt 0.1.6 `set_max_depth`, publish approved after both SHIPs, D-18), phase 6 (signal handlers, macOS 4 /
    Windows 9 queries, `_exit`, script bindings 4, tests 29 + test-utils 5); kept with contracts: `getrusage`,
    `sysconf(_SC_PHYS_PAGES)`, `TEXMFROOT` (libkpathsea reads `environ`; written before a second thread unless a library
    host resolves before `init_kpathsea()`), `fork`, `pre_exec`. Every batch shows no slowdown: user and kernel
    instructions, task-clock and `strace -c` counts, base vs candidate (DG 2026-11-25). Known trade-off: the cortex
    worker's signal handler relies on `OnceLock::get` being one acquire load (`exit_report.rs:212`);
    `rust-toolchain.toml` floats on nightly, so its "re-check on a toolchain bump" has no trigger; kept, since a
    replacement needs a new `unsafe` (Gemini R4, 2026-11-25); 5
  - SECR — the Lua sandbox's residuals (#911, #924, #935; OD #1081): carry the Lua protocol over a socket pair
    (`UnixStream::pair()` via `Stdio::from`; `/proc/self/fd/N` cannot reopen a socket, ENXIO), closing the race where a
    chunk reads its own pipe and swallows its refusal record (records are best-effort today); a newline in a refused
    name forges log lines (`Fatal:forged…` at column 0 of the `.latexml.log`; status and counts unaffected): escape
    control characters in `lua_bridge.rs` `shown()`/`error_text()`; a parent SIGKILLed from outside (the kernel's OOM
    killer) orphans a spinning texlua (`PR_SET_PDEATHSIG` needs `pre_exec`); defence in depth (LUAOSBOX): an OS sandbox
    of the texlua child — Linux Landlock (read texmf and the source, write the job dir) + seccomp (no
    execve/fork/socket), a macOS sandbox-exec profile, a Windows Job object (no child processes) + a restricted token; 5
  - PARANOIDTREEVARS — [io] (confinement review) `confinement.rs`: one definition of the installation —
    `kpse_hit_allowed`'s absolute-hit path applies `tex_roots()`'s tree filter (SAFETY.md's operator-trees line); cost
    one kpsewhich, only where they differ; 1
  - PARANOIDPATHROOT — [io] (confinement review) under `--paranoid-input --path=X`, a source directory whose main file
    links into X is `Fatal:invalid:no_tex_source` although X is a root: main-file detection judges against the source
    folder only (OXIDIZED_DESIGN_DIVERGENCES #1183's wording). Align detection with the conversion's roots, or keep the
    safe side — DG; 1
  - PARANOIDLINT — [io] (confinement review) widen `tools/lint_fs_reads.sh`'s patterns to the spellings the round-4b
    review listed (method references, `PathBuf::` and aliased paths, UFCS `<…>::`, raw identifiers, `.is_symlink()`, a
    one-line `#[cfg(test)]` module, compiled `src/**/tests/`), each with a bite test; 0 live sites; 1
  - WINNAMES — [io] (Gemini PARANOIDIN.19) on Windows, judge in the confinement's opener the file-name forms SAFETY.md's
    Windows line leaves out, with a guard run on Windows (PR CI runs no Windows tests: dispatch the full Windows suite);
    the details stay in the main session's notes; 1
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
  - PSJUNKHEAD — [io] (D4 UNITS advisor check, a narrow regression of D4 UNITS) a PostScript file whose first byte is a
    Ctrl-D (`\004%!PS`, as Windows printer drivers write) is not recognised by `image::graphic_content`
    (`is_postscript_head`): under a name post does not know (`figx.pstex` with `\DeclareGraphicsRule{.pstex}{eps}{*}{}`,
    `scale=0.5`, a 200x100 bp box) the `<img>` is 222x112 where base gave 167x84 and the box is 133x67; under `.eps` the
    extension fallback is right (134x67). Pre-existing beside it: a junk-led `.eps` (a Ctrl-D or blank lines first) has
    an engine box of 0pt on base and head, where `\Gread@eps` scans every line for its `%%BoundingBox`
    (graphics.sty:365-399). Fix both together: accept a leading Ctrl-D in `is_postscript_head` and read the box as
    `\Gread@eps` does; synthetic (no witness); 3
  - MRMAUTHLABEL — MRM `\author[1,2]{…}` drops its labels: all three `\address[n]` and an e-mail land on the last
    author, and `\presentaddress` is absent (2506.14995); 3
  - DOTCUT — int's generic cut bug behind AAAI dotted marks (revPRESBXb P2, "high"; RED rows c1/c7/n1/n2/n4/b1g +
    P1-P3); the generic repro `presbxc_dotcut_footnotemark_after_a_period` now gives its expected owners (GREEN on main,
    2026-12-05); 2509.03329 still takes base `\thanks` per use as the fail-safe; 3
  - CJKGB — GB2312 bytes in a name stay mojibake (`wrongfix_cjk_gb_name_bytes_are_no_mark`: `H. Chen (³»¶)`), and CJK GB
    decoding gives no Error where Perl gives `Error:undefined:{CJK*}`; the mark read inside "(…" (`lexer.rs:317`) and
    the lost ")" were fixed by #1086; 3
  - CHRONO — AFTER v0.8.0 (DG 2026-11-18: not replaced for the release). `chrono` is unmaintained (RUSTSEC-2026-0543, chronotope/chrono#1768, no CVE, "no safe upgrade"), ignored with its reason in `deny.toml`; a direct dependency of latexml and latexml_engine for the local date/time (`identity.rs`, `source_date.rs`, `tex_job.rs`, `pdftex.rs`) and also reached through `pericortex` 0.2.9 (cortex feature, `logger.rs` `chrono::Local`), so the ignore goes only once both are replaced. Replacement: `jiff` (thread-safe local zone from TZ / /etc/localtime; never `time`'s `current_local_offset`, which refuses in a multi-threaded process → silent UTC); a trial (chore/deps080, not landed) measured, on the distribution recipe, Linux 120 → 120 crates (−chrono −iana-time-zone, +jiff +jiff-core), Windows +3 (bundled tzdb), macOS −1; note jiff hours are `i8` (`60 * hour` must widen) and `\pdffilemoddate` needs its own `±hh'mm'` formatter, and jiff's `Timestamp` holds years −9999..9999 only; with it PDFMODZ — `\pdffilemoddate` at UTC offset 0 gives `D:…+00'00'` where pdfTeX (utils.c `makepdftime`) writes `D:…Z` (`pdftex.rs:351-364`; trigger `TZ=UTC`, `\pdffilemoddate{x.tex}`); 3
  - WINSTORE — (DG 2026-11-18, issue 775) the Windows binary ships unsigned: SignPath Foundation declined our free-signing application (re-apply once in heavy mainstream use) and paid signing is out (DG 2026-11-16). Plan: a Microsoft Store MSIX package (Microsoft signs it at certification; registration is free) with a `windows.appExecutionAlias` so `latexml_oxide` runs from any terminal, built in `release.yml` from the same executable as the Releases zip; the publisher (arXiv or DG) is decided with the Store account; the code signing policy then names the signed channel. Still open on the issue: whether the reporter saw SmartScreen, Smart App Control or a Defender detection — post-v0.8.0 (0.8.x); 3
  - MARPALIC — replace libmarpa's LGPL C in marpa (`marpa_obs.[ch]`, GNU obstack, LGPL-2.1+, incl. PERFJ's modified `c/marpa_obs.c` overlay; `marpa_avl`/`marpa_tavl`, libavl, LGPL-3.0+) with MIT code, release libmarpa-asf-sys, then drop `deny.toml`'s per-crate exception (DG 2026-11-15 "exception now, rewrite later"; license field fixed in 0.3.1); with it the fork's pre-existing `cargo fmt` drift in 6 files (PERFJc) — post-v0.8.0; 5
  - MATHTAIL — 2106.09072 (PDFCMP X/P1 34.6; PDFX1): math parse = 96.6 % of instructions (`--nomathparse` 129.3 G → 4.4 G); one merged eqnarray (S2.E19, src l.191-196, ~24 |·| pairs, ~224 lexemes, 20,003 and-nodes) runs the tree iterator 3× through the bar-depth retry (`parser.rs:3220-3235`, Perl MathParser.pm:813-836), building 5000 trees whole and pruning them each pass = 4.5 s of 6.7 s, still `ltx_math_unparsed`; the ASF second chance misses by 3 and-nodes (`ASF_SECOND_CHANCE_AND_NODE_LIMIT` 20_000, parser.rs:287/:2655); control 2107.00424 tree iterator 1.6 % self — math parked: data-structure levers first (reuse the enumerated trees across depth retries if the forest is identical, verify; cheaper build/prune per tree), any threshold change only by DG ruling (it changes output); reach: count papers with > 1 s in tree iteration from a sweep's PARSE_AUDIT — post-cutoff; 5
  - PERFBR — mimalloc override (PERFB, branch `perf/mimalloc-override` 092c6abd1a2) DROPPED for this release (DG 2026-11-15), to revisit after round 2 since the node-registry lever changes locality: PERFBs (60 papers, ar5iv recipe) wall −1.30 % total / −4.23 % median, cycles +0.26 % weighted, RSS −1.29 %, gain in sub-second papers; book790 +2.8 % cycles (mimalloc's libxml2 placement, BIGDOC); 2309.12794 +8.7 % wall; if revisited: `cfg(all(target_os="linux", not(sanitize="address")))` (ASan blocker), the #790 guard → ASan is the Linux check (06_cluster_math.rs:348-363 perturb child, STABILITY_WITNESSES.md:583 caveat), `util/heap.rs` "whole heap" under jemalloc, recalibrate cortex_worker's RLIMIT_AS constants (cortex_worker.rs:1035/:1047); 3
  - BIGDOCR — BIGDOC's large-document levers (book790): `node_boxes` kept after build (~2 GB of the Rust side, document.rs:102; Perl the same); a failing formula's transient parse spike (one 73-lexeme formula 3.86 → 6.72 → 3.86 GB in 1.5 s; PERFI cut book790's peak to 4.5-4.6 GB; math parked); CLI-only skip of end-of-run frees ≤ 2.1 % (not the fleet: cortex_worker reuses its process, cortex_worker.rs:1004-1030); 3
  - MEMR — MEM1's levers not taken (`agent_reports/report_MEM1.md`): L13 marpa-asf `Rc<RefCell<Node>>` per step (b250 1.0 %, typical 0.16 %; hard), L14 append_tree attribute HashMap (document.rs:8408-8411, b250 0.26 %), L17 decode_qname Strings (model.rs:916/925/926, b250 0.15 %; MEMC's try reverted), L16 get_tag_action_list Vec (b250 0.11 %), L15 revert `tokens.clone()` (2308 0.11 %; hard), L4c/L4d/L4f (0.06-0.08 % each; L4d = `Rc<Font>`); the clippy allocation-lint inventory never run — post-cutoff, by reach; 3
  - PDFOUT — PDFCMP's unprofiled outliers (32 papers, X/P1 CPU median 1.24, X/PF 0.41; DG 2026-11-15: release-acceptable, perf no longer release-gating): 1609.09534 X/P1 6.5, 1506.03731 5.3 (post, images) — profile both, post-cutoff; 3
  - FLEETR — FLEETTMP's residuals (revFLEETTMPb; pre-existing or test-only): `.dims` sidecars whose entry is gone are never reclaimed — prune skips every `.dims` name (`latexml_post/src/graphics_cache.rs`); let it drop a `.dims` with no entry (the fleet cache already holds some); `leased_archive_dirs` (`latexml_oxide/tests/cortex_worker_exit_reports.rs:~249-257`) counts only dirs still holding `<TASK_ID>.zip` — assert `task_dirs(slot).is_empty()` before the respawn instead; the exit-sweep marker check has ~1 s of margin (pericortex's fixed 1 s respawn backoff) and fails loudly if a nextest thread stalls longer; pericortex: create the `cortex_task` TempDir after the lease and stop SIGKILLing idle children (`worker.rs:216`, `harness.rs:686-708`, a crate release); 3
  - GCACHECHURN — (DG 2026-11-18: not the source of the fleet's speed; an optional perf lever) the graphics cache
    (`latexml_post/src/graphics_cache.rs`, LRU cap `LATEXML_GRAPHICS_CACHE_MAX_MB`, default 2048) turns over in ~1.2 min
    at fleet rate and 0.2 % of its entries are hit again (an insertion no longer walks the cache: GFXHARDLINK's usage
    tally walks it only past the cap and prunes to 90 %): measure off (`LATEXML_GRAPHICS_CACHE_OFF=1`) vs 2 GB vs 50 GB on ~200 papers and set the fleet's by
    throughput, output byte-identical; 1

  - FMPOST — frontmatter marks: tricky cases declared out of scope for the shared-note campaign, post-release (DG
    2026-11-16: "add a red/green TDD test or declare them out of scope with a witness note for later work"). Each line:
    witness → what pdflatex prints / what we output. In-scope items are in `agent_reports/2026-11-16_brief_MARKKEY_R2.md`
    and the MARKBIND branch, not here.
    - FMPOST1 ASTERISKGLYPH — `Ann Able*\thanks{X}` (batchpure guard): pdflatex text `*` then math `∗`; we write the
      mark-only note `∗` and the counter note `*` (code points swapped; both asterisks, one charter key); 1
    - FMPOST2 SCALEBOXGAP — 2412.20504's title `\def\RETAKE{R\scalebox{0.8}{E}T\scalebox{0.8}{A}K\scalebox{0.8}{E}}`:
      pdflatex "RETAKE"; we render "R ET AK E" (inter-box gaps); 3
    - FMPOST3 REVALTWARN — `fmmarks_revtex_altaffiliation_then_shared_thanks_red`: a spurious content-check Warning for
      "Univ B" (printed as Ann's altaffiliation and the others' affiliation); 1
    - FMPOST4 MARKLEDCELL — `Ann\thanks{X} \and \footnotemark[1]Bob Baker` (`ne2i_bare_mark_opening_a_cell_writes_the_block_whole`):
      pdflatex Bob a name with ∗; we read Bob as an affiliation (as at the base); 3
    - FMPOST5 FILL0PT — `fmmarks_mark_then_hfill_before_next_red`: a mark beside `\hfill` in a kernel `\and` segment is
      0pt-wide only on the class's own `\maketitle` (article.cls:181-183); undecided today, waits on T1/SHAUTO; 3
    - FMPOST6 REFMIXSPELL — `\IEEEauthorblockN{Ann\IEEEauthorrefmark{1}\IEEEauthorrefmark{2}, Bob\authorrefmark{1}}\IEEEauthorblockA{\authorrefmark{1}Univ A}`
      (revPUREc q1, synthetic): Ann loses Univ A (relocation by mixed spellings; pre-existing); 3
    - FMPOST7 EMPTYEMPH — a copy cut from `\emph{$^{\diamond}$}` leaves an empty `<emph/>` (`drop_emptied_wrappers`
      handles `text`/`ref` only; cosmetic); 1
    - FMPOST8 ORCIDINNAME — `Ann Able\orcidlink{…}`: the `<ref class="ltx_orcid">` sits inside `<personname>`; decide
      whether an ORCID link is name ink or a contact (P2 of revPURE, the raw `\lx@orcidlink{…}`
      in its `href`/`title`, is gone on main; MRM's `\orcid` keeps it: ORCIDRAWHREF); 3
    - FMPOST9 SEPONCE — two notes with bodies under one mark on one author both render the mark (dropping either loses a
      link); SEPMULT — footmisc `multiple`'s `\multfootsep` commas are not known to the engine; 3
    - FMPOST10 ENDNOTEMARK (silent loss) — 1703.08733: every author's `\endnotemark` is missing with no Warning and Efim
      Zelmanov gets the mark ",,1" (pdflatex "1,2"-style endnote marks per author); 3
    - FMPOST11 AFFILLEGEND (silent loss) — 2201.10988: `\affil[$\dag$]{These authors have contributed equally}` appears
      nowhere in the XML, 0 Warnings; 2606.17809's `\affil[ ]{\textsuperscript{\textdagger}…}` legend goes to the block,
      not the names; 3
    - FMPOST12 MARKPAIRS — between names: `\textsuperscript{\footnotemark[1]}\footnotemark[2]` gives ∗ to Ann (pdflatex
      prints it 4pt from Bob) and counts † lost; `Ann Able\footnotemark[1] and \qquad \footnotemark[2] \ Bob` counts †
      lost (revSHGNEXTb, pre-existing, counted); 3
    - FMPOST13 TABCELLAMP — the rehearsal does not read `&` cell ends for a `\thefootnote` declaration's scope (MARKSAFEb);
      1
    - FMPOST14 SPCONFADDR — 2602.18802: spconf's `\address` becomes a document-level `note role="address"`, so the names'
      `1/2/3` labels are mark-only notes nothing answers; 3
    - FMPOST15 CLUMPED — 2511.10879: all authors merged into one creator (names, e-mails, `<break/>`s) plus 1 jing error,
      pre-existing on every binary; 3
    - FMPOST16 CSSBASE — ar5iv-css: an author block without marked notes falls back to the centred layout and its name
      rows lose the baseline alignment (1807.01940 after MARKSAFEb); an IEEE conference 3-author block overflows at 375 px
      (pre-existing); 1
    - FMPOST17 REVTITLETHANKS — REVTeX title `\thanks` contacts are not rendered on the page (FMRG; XML has them); 1
    - FMPOST18 SHAUTO/T1 — unbound classes' title glyphs (geophysics 2006.10886 and 2403.07393, scrartcl 2406.03281,
      mnras-like hooks) and `\NewCommandCopy` / `\global\let\maketitle\relax` wrappers (`fmmarks_own_maketitle_relax_red`,
      `maketitle_newcommandcopy_wrapper_red`): measure from the class's own `\maketitle` replay (T1); after DG's sandbox
      review; 5
  - HEALTHYAB — a standing healthy-paper A/B before each bundle merge or fleet swap: a fixed, holdout-free sample
    stratified over all arXiv years (~10k, `kit/pop.py`), base vs candidate on the error-free rate, content kept,
    semantic markup and byte identity. The 2605/2606 sandbox reruns cover only 2026 idioms and a batch's own A/B only
    its construct; the v0.8.0 regressions sat in older idioms (1990s AMS-TeX, amsppt copies, sig-alternate, easytable)
    and only the full run caught them; 3
  - FUPC — after rc1 (DG 2026-11-20): `$$` inside a display (branch `fix/fupc-display-dollar-followups`, `39321db12b4`,
    reviewed NO-SHIP): it reopens the display its opener opened (a bare `\equation` and aliases too) and carries `\tag`,
    `\nonumber` and `\label` to the second display. On main (TAGDOLLAR, content): `\lx@retract@eqnno`/`retract_equation`
    (`sect07.rs` ~163-165) drop the first half's tag — `\begin{equation*} d=e \tag{S} $$ $$ =f \end{equation*}` loses
    (S) with 0 Warnings, `{equation} a=b \tag{T} $$ $$ =c` numbers (1), and the `\label` stays on the first half; `$$`
    inside the other `before_equation` displays still closes `{equation}` (REG929-ENVS, Perl too: `{multline*}`, whose
    `tex` reads `a$$$$b` where pdflatex prints "ab", aa/mn2e eqnarray-likes, IEEEeqnarray; general fix:
    `before_equation` records the display its caller opens, read by `\lx@begin@fake@intertext`), and a bare `{\equation
    x=1 $$ $$ y=2 \endequation}` gives 1 Error (pdflatex 0). DG ruling (b): an untagged amsmath label prints the
    equation's number where TeX's `\ref` is empty — record an OD divergence. The fix round: labels kept when a
    retraction is never reopened; the token-spelling ratchet (`latex_constructs/mod.rs` 224→225, `sect07.rs` 29→30);
    corrected KPE #1295 / OD #1091 wording. Residuals: `\[ a $$ $$ c \tag{3}\]` (pdflatex errs "\tag not allowed here"),
    `{displaymath}` with `$$ $$` (1 Error, pdflatex 0); 3
  - FMNOTESHAPES — frontmatter note shapes (synthetic unless named; REGFIXM2, P, S reviews): a list note with several
    marks (`\textsuperscript{1}Univ X\\ \textsuperscript{2}Univ Y` appended to `\@setauthors`; elsarticle's unlabelled
    `\elsaddress`, acmart's `\@authornotes`) loses its marks (`\lx@fm@list@note` is mark-led at one mark only); a
    stranded "by" from a document's `\@setauthors` printing `by \authors`; a `\footnote` in `\@setauthors` nests in a
    note; a mark-led note goes to every creator showing the mark (MARKLEDNOTE; 2610.02789: three copies; OD #1054;
    options: the first creator only, or drop an `\address` a document's emptied `\@setaddresses` never prints); a
    printed `$/\!\!/$` between names dropped with 0 Warnings (FMSEPDROP; 2401.17245; repro
    `sectioning-frontmatter/emitter_parameterless_macro_before_a_skip_keeps_the_name.tex`); `\let\mail\footnote` in
    title code still held undefined (LETFOOTNOTE); an EPL `\inst{2}` in a `\thanks` an italic digit where pdflatex's is
    upright (EPLINSTFONT; `\lx@title@inst` = `\unskip${}^{#1}$`); a raw amsart-based class with its own layout
    `\@setauthors` (ijmart.cls) would print leftover words ("by") as a note (no witness); amsart's `\@setthanks` is
    defined since #964 (guard `perfect_kernel_batchregfixx::amsart_document_setauthors_calls_setthanks`); 3
  - SPLITFREE — follow-ups of SPLITLEAK (fixed for 0.8.0-rc2, DG 2026-11-21: `Split::process_pages` frees each page's
    source subtree once copied, `PostDocument::discard_subtree`; a page holding an `ltx:navigation` stays, as the nav may
    use its namespaces; guards `112_fragment_yield::split_pages_leave_no_c_heap_residue`,
    `::split_keeps_pages_whose_namespaces_a_navigation_uses`): (a) the other `remove_nodes` callers that never reuse
    the node — `PostDocument::unwrap_node`, CrossRef `settle_cref_conjunctions`, the external-ref children
    (`crossref.rs` ~1923), `make_bibliography`'s bibentries and empty biblists (check moved vs copied first), svg's
    `drawn`; (b) `malloc_trim(0)` after Split as its own lever (C-free 954 MB vs 8 MB streaming at n1600, C-live 29 MB
    both); (c) with `--input xml`, Split's copies drop a nav's prefixed namespace and a page redeclaring the default
    namespace comes out `<default:section xmlns:default=…>` (base too, cosmetic, foreign XML only); 3
  - SERSTREAMUNSPLIT — an unsplit run and `--nopost` output still build the whole core XML as one String
    (`Document::serialize_to_string`, `converter.rs` `serialize_result`); the same sink (`serialize_to_file`) could write
    them to `--dest` or to post's file input. Witness: any unsplit document past ~1 GiB of core XML (issue 777's whole
    book unsplit); 2
  - RENDERFLEETBIG (post-0.8.0) — a render worker decodes the whole render database at attach: its peak is ~42 MB +
    4.85 × the db (measured on issue 777's k600/k2400 slices; the estimate is `64 MiB + 6 × db`, `render_workers.rs`
    `worker_estimate_bytes`). On issue 777's whole book (115,519 pages, db ≈ 600 MB) one worker needs ~3.7 GB, so under
    `--max-memory=8192` with the parent at ~4.3 GB the fleet affords 0 workers and the pages render serially. Lever:
    attach the db lazily (point lookups per page), so a worker's footprint follows its page range; an `ObjectDB`
    redesign — measure k2400 and the whole book before and after; 2
  - SPILLKEEP (post-0.8.0) — render workers keep their spilled pages (`remove_spilled: false`) until post ends, since
    the serial fallback re-renders the whole document: ~+2.7 GB of disk on issue 777's whole book. Freeing a finished
    worker's pages needs a fallback that re-renders only the failed ranges (`render_workers.rs` `parallel_render`'s
    fold); 1
  - PANICSWEEP-MAXPERF (verify) — the abort-panic hook that removes the run's registered paths (`install_panic_sweep`,
    `bin/latexml_oxide.rs`) is guarded only through its wiring (test builds unwind; the test runs the hook in a child
    process): one maxperf build with a test-utils post panic, check no `latexml-post-handoff-*` stays; 1
  - RENDERPID (post-0.8.0) — `render_workers.rs` (the first-death kill) and `try_kill_registered_children` kill by raw
    pid: between the drain thread's `wait()` and `is_finished()` the pid is free and could be reused (a microsecond
    window, now on every abandoned fleet); signal through a pidfd opened at spawn. Also a child whose drain thread fails
    to spawn is killed and dropped unwaited, a zombie until the parent exits; 1
  - SPILLSEG (post-0.8.0) — output can depend on where the streaming core spills: issue 777's 2,400-problem slice at
    `--max-memory=3700` (RSS ≈ the 925 MB watermark) wraps `\date` in an extra `<span id="id2" class="ltx_text">` when
    pass 1 stages 7 segments instead of 5; pinning `LATEXML_SPILL_AT_MIB` makes two builds agree. Find the yield-point
    dependence (an id counter or a frame crossing a segment boundary); 2
  - WORKERERRBASE (post-0.8.0) — a render worker counts errors from 0, while the serial render's cap also counts the core
    phase's errors, so a document near its cap can latch `TooManyErrors` serially but not in parallel: pass the
    parent's error count as a baseline in the `RenderManifest`; 1
  - LOGONBREACH (post-0.8.0) — on a wall-clock or memory breach the CLI writes no `--log` file (0.7.6 too): the
    watchdog thread cannot flush the converting thread's `LOG_BUFFER`. Options: open `--log` up front and mirror into
    it (`set_log_mirror`, as cortex harness children do; costs a write per log append, measure), or a one-line stub
    log from the hook; 2
  - COMPILESCHEMA (tooling) — `tools/compileschema.sh` stage 2 (`--dump-model`) reloads the committed `LaTeXML.model`
    instead of compiling the `.rng`, so a schema change does not reach the model (S14's model line was hand-edited).
    Check: widen any `.rnc`, run the script, `--dump-model` shows the element unchanged; 3
  - TEMPSWEEP (after the v0.8.0 tag, DG 2026-11-22) — an abandoned render fleet leaves pid-tagged staging temps in the
    output: the stop-at-first-death loop (`render_workers.rs:682`, `kill_pid(pid, false)`) SIGKILLs the other workers mid-
    graphics, so they never remove their registered paths and their mutool/pdftocairo/gs children survive. Probe: a
    73-page `--split` with 9,000 math copies in section 1 and 10 tikz PDFs per later section, `--max-memory=1400`,
    graphics cache off: 6 hidden `..f_N_0.tmp.<pid>.5.svg.<pid>-3.mutool_svg/` dirs; the base before #973 left 0; pages
    byte-identical. Fix: workers as process-group leaders (`CommandExt::process_group(0)`) killed as a group, a parent
    sweep of the killed pids' staging names on abandon (output and graphics cache; matcher built from
    `unique_staging_tag`), and `install_panic_sweep` before the worker-mode return (`bin/latexml_oxide.rs:799/803`,
    maxperf `panic=abort`). Supersedes GFXTEMPS' "lever" line; ImageMagick's PNG `date:*` chunks make raster bytes differ run to run (was GFXTEMPS); 2
  - ALLOCOPTS (after 0.8.0, portable, DG 2026-11-22) — the fleet's children get `MALLOC_ARENA_MAX=2` and
    `MIMALLOC_ARENA_RESERVE=128MiB` by environment (PR fix/worker-malloc-arenas). The `latexml_oxide` CLI sets no
    address-space limit and does not need them (2605.22454: VmPeak 4.7-5.8 -> 2.1-2.4 GB, resident 472-479 MB either way,
    HTML byte-identical); under a user's `ulimit -v` they help the same way. Setting them from inside the binaries
    (glibc `mallopt(M_ARENA_MAX)`, mimalloc `mi_option_set`) needs a design for macOS and Windows too; a small `unsafe`
    at that boundary is acceptable if truly needed; 1
  - WORKERAS-RECAL (after 0.8.0) — `cortex_worker.rs` `FRESH_ADDRESS_SPACE_KB`, `ADDRESS_SPACE_HEADROOM_KB`,
    `RECYCLE_ADDRESS_SPACE_KB` (:1046-1062) were measured on mimalloc 3.3.2; re-measure a fresh child's address space and
    the recycle point under 2.3.2 with the new allocator settings; 1
  - ENVCONSIST (after 0.8.0) — the environment-variable inventory (docs/ENVIRONMENT.md) found inconsistent parsing: six
    flag conventions (presence: `LATEXML_NODUMP=0` still skips the dumps; exactly `1`; `1|true|yes`; `0` disables; clap
    bool; `LATEXML_POST_STREAM_SPLIT` any-non-0 forces on); `SOURCE_DATE_EPOCH` parsed as i64 (`tex_job.rs:17`,
    `identity.rs:64`) and u64 (`bin/latexml_oxide.rs:1829,2148`, `epub.rs:583`); `NO_COLOR` empty counts as set
    (`logger.rs:32`); uncached hot-path reads (`LATEXML_MARPA_ASF_AUDIT` 6× per ambiguous formula,
    `parser.rs:2534-2863`; `LXML_TRACE_NODE_BOXES` per child, `document.rs:5509`); no-op `rerun-if-env-changed` for
    run-time dump variables (`latexml_engine/build.rs:326-328`); two git-sha inputs (`LATEXML_GIT_SHA` vs
    `LATEXML_GIT_SHA_OVERRIDE`); cache-home resolution differs (`graphics_cache.rs:157` has no `USERPROFILE` fallback);
    `LATEXML_RENDER_JOBS` ≥ 2 outside the `latexml_oxide` binary re-execs `current_exe()` as a render worker that only
    that binary serves (`render_workers.rs:493,611`; inferred, not run); `KPSEWHICH` not honoured by our own kpsewhich
    probes (`pathname.rs:377,412`). Stale docs: PERFORMANCE.md says `LATEXML_TELEMETRY_OUT` truncates (it appends),
    `graphics.rs:1422` says 100 dpi (120). One convention per kind, documented in ENVIRONMENT.md; 1
  - FMTCACHEKEY-RESIDUAL — (issue 1023's fix, OD #449: the format cache keys on the executable's SHA-256, memoised in the private
    `.binaries/`, and prunes only key-named, cache-only directories; lock and stamp files open with `O_NOFOLLOW|O_NONBLOCK`) what is
    left: (a) an execute-only install falls back to the `m<size>.<mtime>` key, which brings back issue 1023's collision when a
    packager normalises mtimes across equal-size builds; (b) off unix the memo's identity is path + size + mtime + creation time, so
    a binary replaced in place with equal size and both times (NTFS creation-time tunnelling) reuses the old digest — accept, or hash
    on every run off unix (+~40 ms); (c) the cache's other reads still follow a link and wait on a FIFO: `.attempts.<kind>` /
    `.failed.<kind>` (`format_dumps.rs` ~:190, :453, :475, :483, :1034; a FIFO as `.failed.latex` with the dumps missing ran past
    `--timeout`), the digest memo (~:664, a 0644 FIFO passes `private_to_user`), and likely the dump header read
    (`dump_paths.rs:526-541`) — the directories are 0700, so only the same user can plant one; one read helper (`O_RDONLY|O_NOFOLLOW|
    O_NONBLOCK`, regular files only) covers them; (d) Windows: the default cache sits under the per-user `%TEMP%`, not `LOCALAPPDATA`
    (Gemini FMTCACHEKEY.2c), a gap only for a shared `LATEXML_FORMAT_CACHE`; 2
  - FMTCACHE-WINPRUNE — [io] Windows never prunes the format cache: `remove_cache` (`latexml_oxide/src/format_dumps.rs`
    ~:978) renames a stale cache directory into the trash while it holds that directory's `.lock` (and `.inuse`) open,
    and Windows will not rename a directory a process has a file open in, so the rename fails and every cache stays.
    `a_cache_in_use_is_not_pruned` also assumes Unix: off Unix `same_file` is `path.is_file()` (~:843), which cannot
    tell a moved `.inuse` from a new one, though if the rename fails (above) the test stops there first — a Windows run
    shows which line fails. The six pruning tests are `#[cfg_attr(not(unix), ignore = …)]` until it is fixed. Options:
    rename the lock file out first, or release the handles and re-check before the rename (that drops the lock across
    the rename, so it needs its own race review); 3
  - CIMACNET — [io] (CIFILTER review, pre-existing) `.github/workflows/CI.yml` ~:86-88 and ~:912-913 call the
    `main`-push macOS run the net that catches what a PR's narrow filter let through, "at most one merge late". It is
    not: the workflow's `cancel-in-progress` group cancels a `main` run when the next merge lands, and the next run's
    path filter diffs only that newer merge, so after a docs-only second merge (a `main` push runs macOS for any other
    change) the first merge's macOS check waits for the daily `schedule` run. Fix: say so in both comments, or diff a
    `main` push against the last commit whose macOS run completed; 1
  - DUMPTRIM (post-0.8.0, DG 2026-11-23) — embed one TeX Live year's formats instead of the 5-year window (2022–2026,
    `parity/DUMP_DESIGN.md` "Distribution"). An embedded format is used only with no TeX tree, or on a tree whose
    `latex.ltx` + `expl3-code.tex` (or `plain.tex`) match its `# source` stamps (DUMP_DESIGN "Tree match",
    OXIDIZED_DESIGN_DIVERGENCES #449); every other tree builds its own once. Measured with the 0.8.0-rc2 Linux binary:
    neither an official-installer TL 2025 last updated 2025-11 nor Ubuntu's `texlive-base 2025.20260124` matched the
    embedded TL2025 (both differ in both files) — first conversion 8.5 s including the build, 0.13 s cached. A year
    costs ~0.55 MB gzipped (latex 534 KB + plain 16 KB) and one pinned-TL container per release. Keep the newest
    frozen year (the no-TeX case); check whether the container image's tree matches an embedded year, else have the
    image build its format at image build time; before dropping all of them, measure the `LATEXML_NODUMP` branch
    (quality, start-up) as the no-TeX fallback. Touches CLAUDE.md's self-contained-binary rule and `INSTALL.md`; 2
  - MIMALLOC3 — back to mimalloc 3.x once `libmimalloc-sys` bundles a release with the 3.3.x heap-corruption fixes
    (≥ 3.5.3; microsoft/mimalloc issues 1287, 1430): 0.8.0-rc2 builds the bundled 2.3.2 (`latexml_oxide/Cargo.toml`
    `v2` feature). Witness: 1502.06095 crashed twice under full-width A/B load (mimalloc's small free list holding a
    Token-shaped value; an indirect call through a corrupted pointer), ~0.3 % of loaded runs, 0 of ~370 quiet runs and 0
    ASan reports on the system allocator; the fleet's only unexplained SIGSEGV in run 397 is 2212.05990 (never
    reproduced). A render worker's later SIGSEGV on 2.3.2 (issue 777's 2,400-problem slice under load; ip in
    the glibc heap) is a different class, fixed by the watchdog ending through `_exit` (#973); the 1502.06095 crash in
    mimalloc's own heap during digestion stays unexplained. Re-measure 3.x against 2.3.2 (instructions, peak RSS, a
    loaded 1502.06095 loop) before switching; 2
  - SEGVTEST — test processes, which run on glibc (`#[global_allocator]` is set only in the `bin/*.rs`), took a SIGSEGV
    twice in a full nextest run (`-j 64`), both on 2026-11-24: 0 in the 471 gate runs before rust-libxml 0.3.25 arrived
    (2026-11-23 18:10), 2 in the 49 since. Witnesses: gates UNSAFE3 (`114_streaming_complex
    streaming_matches_eager_on_complex`, many conversions in one process, libxml 0.3.26) and LIBXML027b on `ee0484cb1ac`
    (`perfect_kernel_batchfmmarks::achemso_pieces_no_author_holds_are_unlinked_notes`: conversions 1 and 2 of the test
    completed, the 3rd died while digesting `l3backend-pdftex.def`; libxml 0.3.27). Both trees hold #1000 (rustix in
    place of raw syscalls) as well as libxml 0.3.26, so either may be the cause. 0 of 400 standalone repeats of the
    achemso test. Kernel records (`journalctl -k`): the achemso fault reads through an empty-Vec pointer (8) with a
    non-zero length in `invoke_token`'s `result.clear()` (`latexml_core/src/stomach.rs:4390`), a state the function
    cannot reach, and the streaming one returns to 0x15e, so a live stack slot was overwritten on the one running
    thread. Not reproduced: valgrind memcheck on both tests (0 errors, 4 runs), 160 `malloc.perturb` stress runs, 18
    traced full-suite loops. Not seen in production: sandbox run 413 (rc3 candidate `d8e0d3c253`, built with its
    gated lock: libxml 0.3.27, #1000; 30,079 papers) had 0 crash fatals, 0 crash-signal worker exits and 0 kernel
    segfaults, and 0 papers worse than run 411 (DG lifted the rc3 block on it, 2026-11-24). The same wild-jump
    form hit an experimental mimalloc build on 1502.06095 on 2026-11-21, before both changes. Open leads: a kernel
    core dump under load (a single flipped bit would mean hardware), CPU boost on/off, and whether nextest's
    256 MiB thread stacks matter. Two glibc heap-integrity aborts followed on 2026-11-26: SIGABRT "malloc(): unaligned
    tcache chunk detected" in `perfect_kernel_batch65r::elsarticle_layouts_set_geometry_text_width` (pk/BLOCKDECL fix
    round 1; 6 plain reruns, 8 under `glibc.malloc.perturb=165` + `MALLOC_CHECK_=3` and the full rerun pass; log
    `scratch_BLOCKDECL/fix1/gates_nextest_run1.log`), and SIGABRT "free(): chunks in smallbin corrupted" in
    `perfect_kernel_batch56::byte_mouth_declare_unicode_character_defines_u8_names` (gates INT081EB on `1f8370df6d4`,
    after `t1.fontmap` loaded). The rate: 4 crash-signal gate runs of the ~121 since 2026-11-23, 0 of the 484 before
    (counted over `gates_nextest_*.log`, ANSI-stripped `SIGABRT|SIGSEGV|SIGBUS` lines; p ≈ 0.002 that the rate did not
    change). HEAPABORT (2026-11-27): AddressSanitizer silent (the four witnesses ×50 and `cluster_package_guards` twice,
    ~16k instrumented processes); a stress comparison of today's tree against #1000's runtime changes reverted came out
    0 of 109,548 processes against 0 of 109,548 — too few at ~3.7e-6 per process to tell them apart (~1e6 per arm
    would). A 0.3.24 arm does not build (36 calls need 0.3.26's `Node::with_name`). Ruled out: DRAM (EDAC 0 corrected,
    0 uncorrected in 45 days, no MCE) and the allocator (mimalloc release binaries die the same way, in its free-list
    pop on a corrupt next pointer: 2026-11-23 10:49 and 2026-11-26 16:59), so something writes where it should not on
    either allocator; libxml 0.3.25 is not proven the start (the 11-23 crash came ~7 h before it reached the host).
    The tools' silence fits a write they treat as valid (a stale pointer into re-mapped memory such as a dead thread's
    stack or a stacker segment, uninstrumented C — libxml2, kpathsea, libmarpa — or a race; inferred). Since 2026-11-27
    the gates keep cores (`ulimit -c unlimited` around nextest; apport keeps unpackaged binaries' cores in `/var/crash`;
    D-18's ruling, never wired before). Next: read the next crash's core; then a ThreadSanitizer build on the witnesses
    and the streaming test; a bisect only after (two nights at the gate's shape); 5
  - PATHAPI — (DG 2026-11-25, v0.8.1 only; main/v0.8.0 takes no refactor) one pathname API used everywhere, so a path
    bug is fixed in one file: helpers sized to the business needs and to Perl `Util/Pathname.pm`'s 25 operations (ours
    has 47 public functions, while ~24 `canonicalize(`, 3 `std::path::absolute`, 3 `current_dir()`, ~90 `.parent()`
    and ~210 `Path::new(` sit outside `pathname.rs`); two path families, lexical by default and resolved only for
    containment and identity, never compared across (the rc3 Windows 8.3 and rc4 macOS symlink bugs, KPE #1334); a
    raw-path-op ratchet test (counts outside `pathname.rs` only fall); migration by business area in byte-identical
    batches. Design study: `agent_reports/2026-11-25_PATHAPI_design_study.md` (advisor, running). Absorbs UTILDRY's path
    part and PATHFAMILY; 5
  - UTILDRY — shared helpers live in `latexml_core::util` and the whole workspace reuses them (DG ruling and standing
    refactor permission, 2026-11-24); paths first, through `util::pathname`. Rule: a path comparison takes both sides
    from one family, lexical vs lexical (Perl's naming and relative-URL semantics) or resolved vs resolved (where bytes
    land), never a fallback across them (`canonicalize(x).map_or_else(|_| absolute(x), …)`). Witness: the rc3 Windows
    release guards, fixed by `pathname::is_contained_resolved` in `Graphics::resolves_inside_site_or_dest`, guard
    `batchfix995_paths_spelled_through_a_link_keep_their_names`; on Unix `getcwd()` resolves links, so only absolute
    paths spelled through a link reproduce the class, and Windows tests run on PRs only as `cargo check`. Backlog:
    Gemini's U1–U3 study (GEMINI_ARCHIVE_2026-11-25.md L1309-1414): real-vs-lexical sites (`content.rs` 332/2502/2759,
    `title_page_check.rs` 1561-1591, `xslt.rs` 461/613/915, `post.rs` 952 `--sitedirectory`), Windows separator and
    drive-letter sites (`graphics_sty.rs` 633, `svg_sty.rs` 214, 12 `rsplit('/')` basenames), then byte-identical
    DRY steps (`radix`, hex, whitespace collapse, `Staged` into `util::fs`, XML escaping, number formatting), A/B-gated
    where output can move. Each path fix needs a red test first (Windows CI dispatch or a Unix link test). Done on int: F4, the drive-letter sites (`graphics_sty.rs`, `svg_sty.rs` ask
    `pathname::is_absolute`; guard `perfect_kernel_batch79g::an_absolute_graphics_path_is_searched_as_written`, red only
    on Windows). Next (Gemini 2026-11-25 06:59): `converter.rs:399` `outside_the_tree` misses `C:/…` and drive-relative
    `C:foo` on Windows (one `pathname` helper testing `Component::Prefix | RootDir | ParentDir`), `xslt.rs:664`
    (defensive); 3
  - PATHFAMILY — `pathname::absolute` is not one path family: it joins a relative path onto `current_dir()`, which the
    OS reports resolved (macOS `/var` is `/private/var`), while an absolute argument stays lexical, against DG's rule
    (2026-11-24: never compare a resolved path with a lexical one). It made #1001's site-directory check refuse a site
    named through a link (KNOWN_PERL_ERRORS #1334; rc4 PR #1009 accepts "inside as written OR inside resolved") and it
    still makes post's site-relative URLs mix the families: from `link/book`, `--sitedirectory=…/link` gives
    `../../link/LaTeXML.css` where `../LaTeXML.css` is meant (rc1 alike). Complete a relative path from the logical
    working directory (`$PWD` when it names the same directory as `current_dir()`, as `pwd -L`; `current_dir()`
    otherwise, e.g. a child started with a working directory), then grep every `absolute(` caller for a comparison with
    a resolved path; drop #1009's resolved fallback only if the rule then holds for programmatic callers too; 3
  - POSTRESID — after the core, ~190 MB of C heap stays live into post (pass B 12.69 s vs 11.26 s on a clean heap at
    n1600): core nodes unlinked and never freed, ~98 KB a subsection (heaptrack, n100: `insert_math_token` ~52 %, the
    amsmath rearrangement `ams_rearrangeable_bindings`/`equationgroup_join_cols` ~15 %, `tex_math`, `sect07`,
    `mark_xmnode_visibility`; first suspect `latexml_math_parser/src/parser.rs` ~2190); constant: kpathsea's file
    database 12.9 MB, the XSLT cache 5 MB. CORELEAK (0.8.0-rc2) frees the MathFork's `_Capture_` cells and the folded
    XMHints (core orphans 1,402 roots → 2 on the n100 book); left: a constant `rewrite.rs` Replace residue (2 roots),
    and eqnarray leaves 4 stale `node_boxes` entries per environment, which the streaming backstop sweeps
    (`perfect_kernel_gemini::eqnarray_stale_node_boxes_are_swept`); 2
  - REGRES — the regression fixes' residuals: fdsymbol's ~165 `symNNN` glyphs, 6 extensible accents (2312.00399
    `\overlinesegment`) and `\ullcorner`/`\ulrcorner`; `\usepackage{amsmath}` after `\documentstyle{amsart}` does not
    restore the old-form error; natbib loaded before `\documentclass{elsarticle}` is only an Info (RED
    `natbib_before_elsarticle`); natbib residual 2405.11676 (imsart-altered
    passes); a binding-defined name silently ignores a document `\newcommand` (no "already defined"
    Error); `\usepackage{amstex}` under LaTeX2e raises no "obsolete" error; fdsymbol + amssymb gives no "already
    defined" errors; papers whose `aaai.sty` is missing (cmp-lg9406010, cmp-lg9704001, cs9811010, cs0003021) keep
    `undefined:\citeauthoryear`, the honest missing-file result (option: a small aaai.sty binding); an unmodified
    renamed natbib.sty after natbib gives pdflatex 80 errors, ours 0 (lenient); natbib's fullauthors tag is typeset
    (2408.03605, Perl too); 3
  - AMSPPTRESRES — (AMSPPTRES done on int: each `\ref` field digested as `\makerefbox` boxes it; math0610862 101 Errors
    + Fatal → 2 Errors, +1,985 words; math0205237 +2,144) residuals: a copy's additions over amsppt are lost
    (math0610862 `\Refst`, `\subrefhead`; 1003.5377 `\SecondPage`; RED `amstex/amstex_copy_additions_are_kept_red`);
    amsppt's self-redefining `\title` stays refused, 1 Error with every word kept where TeX prints "[T:Hello]" (RED
    `amstex/amstex_self_redefining_title_runs_red`; LOCKSIDEFX); post-merge REDs from the round-2 review, all synthetic
    (0 of the 182 `\endref` papers): a blank line inside a field glues its rest to the next field in an invented
    untagged bibitem, and one before `\moreref` splits the translation off
    (`amstex/amsppt_blank_line_inside_a_field_red`; fix: a marker with no field open ends the paragraph, as
    `\makerefbox`'s `\endgraf`, amsppt.sty:956); a blank line after `\ref` gives a bibitem tagged "0"
    (`amstex/amsppt_keyless_ref_is_numbered_red`, Perl the same for keyless refs); `\endref` inside a box
    (`amstex/amsppt_endref_inside_a_box_red`); a kern-only field (`\by\kern3em`) is dropped with its comma, where TeX
    prints blank width (PDF-only); cost ~30k instructions per reference (math0610862 +0.24 %; four per-reference group
    assignments, a Rust primitive would take them); Reach (census 2026-11-24): 38/30k ≈ 3534 papers; 3
  - THMEDPSRES — REGFIX-E's residuals (PR #960): fixed (thm-listof's filters, edpsmath's keywords, the MSC edition,
    1704.06431's self-stepping item label) but for three REDs: `lists/item_label_label_after_its_counter_step_red`,
    `lists/item_label_sets_currentlabel_in_a_nested_list_red`,
    `package-bindings/thmtools_onlynamedtheorems_lists_named_only_red`; 1
  - MSCINFER-LATER — the MSC edition follows the codes (OD #1168) only for the amsart family and amsppt; elsarticle
    `\MSC` (its name "MSC: " drops the year it prints; 1405.7537), svjour `\subclass` "(2000)", informs, compositio
    and iopart `\ams` still print their own year unchecked: each needs its label-year fix through `\lx@msc@infer`; 2
  - SCHEMAMODEL — a Rust tool that generates `LaTeXML.model` from the `.rng` schema, with a drift guard (DG 2026-11-26),
    the first milestone of a Rust RelaxNG and validation toolbox: rnc → rng, rng → model, and HTML-dialect validation in
    place of the W3C validator; 2
  - RUSTONLY — load-bearing tools move to Rust (DG 2026-11-26: "tools can survive as python if they are exploratory, but
    long-term we really want to be Rust-only"): `tools/*.py` holds 10 scripts; port the ones CI, release or the guards
    depend on first; 1
  - ITEMTHEBLANK (needs a ruling) — `\item[…]` lets `\the<ctr>` be empty (Perl latex_constructs.pool.ltxml:1390), so
    `\item[(\theenumi)] B\label{y}` prints "()" and "See ." where TeX prints "(1)" and "See 1."; `\item[\fnum@fc]` gives
    "Fig. :" (TeX "Fig. 1:"); a nested list reusing the counter labels its inner item "Fig. 0:" (TeX "Fig. 1:"). Keep
    Perl's design or blank only when the tag does not mention the counter; 3
  - LUAERRSEV2 (after 0.8.0) — answer C modules, network libraries and `package.loadlib` with lualatex
    `-no-shell-escape`'s values and a `W` frame (`loadlib` → no value; `require` of a C module/network library →
    `false, msg`; `luatex-core.lua` L195-200); decide how `G` engine gaps rank once chunk runtime errors are ruled; and a
    chunk with a `W` then an uncaught `D` logs two Errors (the `D` and the escalation) — skip the escalation when a `D`
    already flags the chunk; 1
  - LUAMKTEX (record, decided) — the Lua sandbox sets `MKTEXTFM`/`MKTEXPK`/`MKTEXMF`/`MKTEXTEX`/`MKTEXFMT`/`MKOCP`/`MKOFM`
    to 0 before kpathsea starts (LUAFONT2): with `MKTEXTFM=1` in the environment, `kpse.find_file` (since SECLUA) and
    `font.read_tfm` ran mktextfm/METAFONT and wrote into `TEXMFVAR`. Stricter than lualatex, which may run mktextfm for a
    missing TFM; fail-safe by choice. State it in SAFETY.md; 1
  - WINEXIT (after 0.8.0, Windows) — `watchdog::exit_now` is `_exit` on Unix only; on Windows it is
    `std::process::exit`, which runs thread-local destructors and flushes stdout, the hazard `_exit` avoids on Unix
    (libxml2's `.fini_array` under a running render thread, ELF-specific). A breach under a stuck thread could hang a
    Windows run. `TerminateProcess(GetCurrentProcess(), code)` is the equivalent (windows-sys, at the OS boundary);
    guard `watchdog::tests::a_breach_ends_the_process_without_exit_handlers` checks the destructor only on Unix; 1
  - WINCRASHSEV (after 0.8.0, Windows) — a render worker that crashes on Windows ends with an exit code (an NTSTATUS such
    as 0xC0000005), which the parent reports as an `Info` ("exited (code N)"), where a Unix signal death is a `Warning`.
    Treat NTSTATUS crash codes (>= 0xC0000000) as a crash Warning; guard `120_midscale_streaming` expects the Warning
    on Unix only; 1
  - *Open GitHub issues without a task line of their own (pointers, 2026-11-23):*
  - ISSUE683 — issue #683 (xworld21): an external SVG sized in em/ex should use `NOMINAL_FONT_SIZE`. The `<?latexml
    nominal-font-size?>` PI ships (`core_interface.rs` ~:719-734); post never reads it (`util/image.rs` `svg_len_px` gives
    `None` for em/ex; `svg.rs` `to_px` uses `em * 10`). Design request; the reporter asked to hold (2026-08-18); v0.8.1+; 3
  - ISSUE585 — issue #585 (nasser1): `\bar`'s `<mo>¯</mo>` looks small. Parity with Perl (`math_common.pool.ltxml`
    :522-523 non-stretchy; ours `math_common.rs` ~:944); the size is the browser's math font (w3c/mathml-core#254). DG
    2026-08-16: await MathML Core; 1
  - ISSUE715 — issue #715 (xworld21): telling Perl LaTeXML, latexml-oxide, TeX and the XSLT apart from inside a
    document. The reporter is decoupling his post-processing first (2026-08-22); answer with what exists today; 1
  *Folded 2026-11-24 (CLIAUDIT, CACHEAUDIT): the command-line options audit (every option traced to its algorithm; the easy fixes are the CLI-wiring PR) and the post-processing cache audit (SQLite only for small keyed metadata shared across processes or runs — the resource cache, `LaTeXML-oxide.cache`, in the issue 995 PR; blob caches stay content-addressed files; memos stay maps):*

  - CORTEXEAGER — (DG 2026-11-25: keep for now) `cortex_worker` converts eager-first and reruns under streaming only
    on a memory stop at the restart watermark, where the CLI streams from the start when the source projects over the
    fuse (`streaming_restart.rs:76`): the eager pass costs 46 s, 37 %, on NLCT (CORTEXRSS round 1). With it: the worker's
    box-cap and fuse Fatals say "raise that ceiling" where its watchdog line names `--max-rss-mb` (record the flag's
    name beside `MEMORY_CEILING_MIB` in `arm_memory_fuse`, CORTEXRSS review); 3
  - CORTEXPOOL — `cortex_worker --pool-size` threads are pericortex `thread::spawn` threads (≈2 MiB stack, not the
    256 MiB of `cortex_worker.rs:~1855`, and without its 5M pushback thread-local, :~1858); `--limit` counts per
    thread (N × limit tasks per process); `--path` is appended after the source directory though its help says
    prepended (`cortex_worker.rs:384-385`), and post gets no search paths. The fleet runs pool 1, so no fleet effect; 3
  - RENDERDBRO — (DG 2026-11-24: v0.8.1, measured first) write the parallel render's ObjectDB snapshot
    (`LaTeXML-render.db` after the issue 995 PR; `render_workers.rs:~504`) with `journal_mode=OFF` and open it
    `immutable=1` in the workers, with the planned lazy read-only attach; it stays a file separate from
    `LaTeXML-oxide.cache` (a per-run read-only snapshot in the private spill directory vs a persistent read-write
    name table in the destination; Perl keeps ObjectDB and `LaTeXML.cache` apart too); 3
  - TMPFILES — the intermediate-files inventory's defects (2026-11-24, from an Explore sweep; verify each before fixing;
    the page is `docs/INTERMEDIATE_FILES.md`): (a) the default log `<stem>.latexml.log` lands in the current directory
    under a fixed name, so two concurrent runs of `main.tex` from one directory collide and the second deletes the
    first's log up front (`latexml_oxide.rs:1047-1053`, `:1188-1193`); (b) Ctrl+C / SIGTERM run no cleanup in a normal
    conversion, and the format build's handler exits 130 without `remove_registered_paths` (`format_dumps.rs:94-104`);
    (c) never pruned: the unpacked embedded dumps (`$TMPDIR/latexml-oxide-dumps-<hash>-<uid>/`, one per build) and the
    Lua preludes (one per hash), beside FMTCACHE-PRUNE's format cache; (d) name races: the embedded dumps'
    `.tmp.<pid>` is shared by a process's threads and opened truncating (`embedded_dumps.rs:200-218`), the post handoff
    is named by pid only (`post.rs:~692`; two in-process conversions into one directory collide), `.fonts.eps` by
    nanoseconds only (`postscript_fonts.rs:205`), and the format build's `set_current_dir` moves every thread's
    relative paths (`format_dumps.rs:527`, `:557`); (e) `.fonts.eps` is not registered with the watchdog's
    remove-on-exit; (f) the source directory is written (streaming spill, the writability probe, Lua `io.open`), against
    the note at `virtual_files.rs:7-9`; (g) final outputs are written in place, not staged (`pack.rs:82`, `:142`;
    `writer.rs:~410`), so a crash leaves a truncated output; 5
  - SQLITESTORE — (DG 2026-11-24) harden and productize the SQLite store that issue 995 introduced
    (`latexml_post/src/sqlite_store.rs`, `resource_cache.rs`) into the one shared cache layer, following Perl
    latexmlpost's `LaTeXML.cache` (names stay the same across a reconversion of the same file): safe for parallel
    threads in one process (a connection per thread or a small pool; no connection in a static, since the LSP forks)
    and for many processes where appropriate. Uses: (a) the resource-name cache per destination (as issue 995 ships
    it); (b) the image-conversion cache's metadata, host-wide: an indexed table replaces the `.dims` sidecars and the
    per-insert prune walk (LRU by last use, atomic claims so concurrent conversions do not convert one image twice),
    while the converted images stay content-addressed files (with GFXHARDLINK's copy delivery; GCACHECHURN, FLEETR);
    (c) consider the format-dump cache's index (FMTCACHE-PRUNE). Schema versions with migration; one failure policy
    (a cache problem is a Warning and an in-memory fallback, never a Fatal); guards for N threads × M processes;
    per-image cost measured (≤ +0.5 % per document). Design decisions from the 2026-11-24 adversarial review (GEMINI.md
    in the kit): a normalized `LaTeXML-oxide.cache` schema (`resources` + `counters` + `kv` for Perl's generic cache only, a
    `user_version` bump with migration; retires the `|` delimiter, orphaned `.svg` claims, stale rows); for the image index no
    SQLite lease rows (kernel `flock` per key if duplicate conversions prove worth it), read-only hits with a coarse
    best-effort LRU touch, generation-tagged blob names against the prune race; no connection in a `static`/`thread_local!`
    (a pool per post session, opened after any fork); the format-dump cache stays files + `flock` (no `rusqlite` in
    `latexml_core`; recommendation, DG to confirm); one open layer shared with `ObjectDB` (with RENDERDBRO); 5
  - AR5IVBUGS — latexml-oxide defects the 2026-11-24 ar5iv issue audits found. Each was seen in ar5iv's cached
    0.7.6 HTML, so re-check it on main before fixing. Every one is silent, against the every-loss-counted rule:
    (a) DONE by NICEBLOCK (#1168: nested `[…]` options read as nicematrix reads them; ar5iv #497, #516); (b) DONE by FAICONS (#1178: an icon carries its Unicode twin and a label; 2401.00905; ar5iv #512); (c) DONE by TABLECOM
    (`\tablecomments` in a plain `table`; 1310.5776, `emulateapj_cls.rs`; ar5iv #637); (d) DONE by BLKFENCE (#1182: a
    block keeps its delimiters; 1811.10792, 2310.17416; ar5iv #638, #473); (e) DONE by MAKEFRAMED (#1171: `\MakeFramed` opens a block; ar5iv #269); (f) DONE by PRINTCONTENTS (#1183: titletoc's partial tables print; 2310.11511; ar5iv #429). Leads from Gemini's study,
    unverified: ACL/COLM parenthetical citations rendering bare, 1908.05686 losing 36 % of its words at 0 errors, empty
    `{forest}`/`tcolorbox` figures (`/home/deyan/data/ar5iv_triage/master_open_witnesses.tsv`). Batch 2 (2026-11-26,
    Gemini `GN_AR5IVBUGS2_2026-11-26.md`, anchors checked): (g) #220 PDF/EPS `trim`+`clip` crop scale — FIXED by GFXTRIM;
    (h) DONE on main (OD #1170: a frontmatter name's `\vspace` is nothing, its `\hskip` its spaces; 1607.06945 prints
    "Abstract"; main-binary probe 2026-11-28) — was: #127 1607.06945: sigsam's `\renewcommand\abstractname{\large\bfseries Abstract\vspace*{6pt}}` prints
    `Abstract\vskip6.0pt` (SHARED with Perl; ~930 papers): `queue_digest.rs:976,986` digest the name to text, so the glue
    reverts — skip glue/kern whatsits, keep `TBox` text and the no-break space (OD #121); (i) DONE by DINGBAT on int (ark/dingbat maps; a family no map reaches is a Warning, OD #645) — was: #408 2303.10475: dingbat.sty's
    `\checkmark` = `\dingbat@sym{'104}` in a U-encoded font with no fontmap → a silent "D" (Rust-only silent wrong glyph,
    ~279 papers; Perl has no dingbat binding and errs): `ark`/`dingbat` fontmaps like `ding_fontmap.rs`, and an unmapped
    U-encoded family a Warning rather than `Info:unexpected` (`sect13.rs` ~:2616-2626; A/B the noise first); (j) → GLSPOSTDOT
    (branch `fix-glossaries-postdot`, in review 2026-11-28; OD #1180 reserved) — #419
    2311.07621: glossaries' `\glspostdescription` period is never printed (SHARED, Perl's binding omits it; ~465 papers): print
    it from `glossaries_sty.rs` `\lx@printglossary` (~:418), honouring `nopostdot` and `\nopostdesc` (a surpass → OD); 5
  - AR5IVOPEN — (DG 2026-11-28: every open dginev/ar5iv issue is in v0.8.1 scope) 378 open on 2026-11-28; on main
    `0fd54d5405a` with ar5iv's flags 336 convert error-free (whether each reporter's fidelity complaint is fixed is
    checked per issue), 24 with Errors, 5 Fatal, 13 site or feature requests; none worse than 0.8.0 (the 29 erring
    re-run on 0.8.0: equal counts). Screen `/home/deyan/data/ar5iv_triage/OPEN378_REPORT_2026-11-28.md`,
    `open378_main081.tsv`. Erring clusters (classify vs pdflatex and Perl first): `Error:unexpected:_` subscript in text
    (8 papers); `Error:malformed:ltx` (4: `g` in a figure, `description` in a bibblock, `text` in an svg listing,
    `XMDual` in a para); TooManyErrors (puclassicthesis/KOMA `\GenericError`: 1303.3255, ar5iv #183, legacy-TL — TL 2025
    pdflatex raises the same scrbase "\CurrentOption loop detected", puclassicthesis.cls:99; see TLY; a
    `\relax`/`\endcsname` storm); `\noalign` in display math → Stomach recursion Fatal; threeparttable `\par`;
    biblatex's document-wide `\true`/`\false`, once read as listofitems (LONG_TAIL AR5IVOPEN-BLX, OD #1231): ar5iv
    #38/#195 (1811.01740) keeps Errors its author's source also gives pdflatex (`\StrChar` without xstring), not fixed;
    ar5iv #364 (1809.04729) keeps caption Errors its author's source also gives pdflatex (floatrow + subcaption
    `\captionof{subfigure}{}`, caption.sty:349: a minimal probe gives pdflatex 10 `!` and ours 10 Errors); quantikz pgf;
    one undefined macro each (polytable `\@Thm`, changes `\setremarkmarkup`, `\Cref`, `\printindex`); ctex `fandol`;
    packaging (2); a ConTeXt source (out of scope). E2 classification (2026-11-28): the `_`-in-text papers — 2311.06609
    → TABBINGA (tabbing `\@tabcr`/`\a`, PR #1047; KPE #1355 reserved), 1308.2118 SHARED with Perl (an
    `\item[\gamma_n(L)]` label re-digested in text for `typerefnum`), 2203.10632 SHARED with pdflatex (TL 2025 quantikz
    2 sets `\meter{$k_0$}` in math), 2604.16007 SHARED with Perl and DG decision #9 (its own acmart.cls v2.14 adds
    `\RequirePackage{cleveref}`; the binding wins over a copy), math0608040 → LONG_TAIL MULTIND; others — 2211.11671
    SHARED with Perl, math9902004 SHARED with pdflatex (KPE #993), 2312.11805 SHARED with Perl (KPE #1357). 1404.3143
    (ar5iv #597): icmart.cls:1282-1285 patches `\[` by matching a `$`; TL 2025 pdflatex fails the same way (5 `!`) and
    ours gives the same chain (4 Errors): legacy-TL (TLY), not our `\[`. Closing: audit each complaint on main's output,
    close per batch with DG's approval once the deploy makes it live (the batch 1/2 procedure); site/feature requests
    are DG's product calls in the ar5iv repository. ar5iv #412 (2210.07893) and #97 (astro-ph9701158, main file
    dsph.tex) convert with 0 Errors and 0 Fatals on main a34ed6708cc (probe 2026-12-04): close each after the next ar5iv
    deploy (DG). ar5iv #29 (1505.02579), #119 (1703.08862), #182 (math0606318), #218 (1110.5865), #369 (2307.09497),
    #249 (1908.06976), #365 (1007.1727, was → PICCAP), #373 (2202.12012) and #80 (2201.03916, was → THEAPA) convert with
    0 Errors and 0 Fatals on main `41a19f45a27` (2026-12-05), with ar5iv's flags and without: close each after the next
    ar5iv deploy (DG); 5
  - GFXCROPLEVER — (DG 2026-11-26: GFXTRIM's crop cost accepted, "lever later") render only the `trim`/`viewport` region
    of a drawn source (mutool's / pdftocairo's own clip box at the same density) instead of rendering the whole page and
    cropping it in ImageMagick; reclaims the +7.85 % GFXTRIM added on 2011.13011 (the crop-heavy witness); output
    byte-identical to GFXTRIM's is the bar; 2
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
  - RENDERFOUND — converter defects the RENDERCMP calibration surfaced (an agent's eye check, each to triage before a fix):
    figures numbered one too high from Figure 3 (2502.06601; root-caused: a nested first sub-float steps the counter twice,
    PERL-ORIGIN, caption.sty steps once — FIGNUM); `\scalebox{0.22}` ignored (1307.3809; root-caused: the converter keeps the scale in XML and HTML, more exactly than Perl's
    0pt box; ar5iv.css turns every `.ltx_inline-block.ltx_transformed_outer` transform off on purpose, `transform:none!important`,
    "until LaTeXML's transform handling matures"; proposed: exempt a transform box whose only content is one graphic, as
    the picture-only box already is — ar5iv-css, DG reviews CSS; 182/30k papers scale a graphic. SCALEBOXEM: inside such a
    box the graphic is sized in em (`graphicx_sty.rs` `w_pt / font_pt`, #562) but the translate in pt, so a 16px em
    misplaces it — size a transformed graphic in pt or translate in em); `width=0.5\textwidth,
    height=5cm` sized by LaTeXML's own `\textwidth`, not the class's (1905.06981; Perl's one-page model, tracked in QA14K3/TXWD,
    RED `ieeetran_textwidth_red`; the aspect distortion → IMGINTENT); converted SVGs lose their text labels and
    are mis-scaled (1605.07806; root-caused: labels kept, the SVG is drawn at its file size, not the target — RUST-ONLY, the PDF→SVG
    path writes the target only on `<object width height>`, which ar5iv.css's `width:auto` overrides; 7 % of calibration papers —
    SVGSCALE writer); an image overflows its 243-px figure onto a neighbour (hep-ex0703011 → PANELOVERFLOW, ar5iv.css); "Latin-1 bytes in the
    bibliography become U+FFFD" REFUTED (1107.2598's own source carries UTF-8 U+FFFD, transcoded before submission; arXiv's
    PDF drops the letters too; Latin-1/9/2, cp1252, ansinew and undeclared Latin-1 all decode right) — FFFDWARN: a Warning for a
    U+FFFD the author typed (`mouth.rs` `decode_bytes`, valid-UTF-8 branch; ~1 % of sources) awaits a ruling, Perl turns it into a
    space with a misleading "input isn't valid" Info (`Core/Mouth/file.pm:72-77`); plain-TeX math without alttext (1803.09981 → EQNOALT: only its `\leqno` tag). RC6's word bags (13 real of 45 flags) add: a proof and the references lost after
    10 Errors (1706.02701; FIXED by MPRCONCL on int — the stub's conclusion `\\`); the author block missing (2608.05442 → AUTHGDEF); revtex footnotes printed again as
    bibliography notes (1512.02132); unused acronyms printed (2504.20545); "a table row doubled" REFUTED (astro-ph0702279: a rotated deluxetable's `\tablerefs` runs off arXiv's page 20, so the
    PDF's visible text lacks words our HTML keeps — a RENDERCMP false flag, `PDF_OFFPAGE` in the kit); table notes
    (astro-ph0108146); "an uncited entry printed" REFUTED (1803.09981: arXiv serves v3, `/data` holds the 2018 source with 10 entries — version
    skew); acmart's CCS block and `\Description` text (2009.11100); 3
  - MPRSTUB — (replaces the row's text; the starred key-value label and `\mpr@inferrule` are fixed here) the
    mathpartir stub's residuals: a `[…]` right after a row break `\\` is dropped with no Warning where mathpartir
    prints it (`\inferrule{a}{c \\[0,1] d}` → pdflatex "c [0, 1]d"; `mathpartir_sty.rs` `dim_close`; RED
    `package-bindings/mathpartir_row_break_spacing_red`); an empty premise or conclusion draws a fraction where
    mathpartir draws no rule (mathpartir.sty:296-301; suspected, 1909.03523); `\\\\` as two `\quad`s (mathpartir: a
    forced new line, :193-196); the parser cannot read `X \quad \sim Y` (math parked), nor premises joined by
    `\quad`: 2011.10618's rules, raw `\mpr@inferrule…` text before this fix, now draw as fractions and leave 28 more
    formulas unparsed; 2
  - TABLECOM-RESIDUAL — (TABLECOM landed 2026-11-27, KPE #1345) the bare-command form `\table … \tablecomments{X} \endtable`
    loses X (the end hook hangs on `\end{table}` only, Package.pm:1945; the real `.sty` adds the printing to `\endtable` itself,
    deluxetable.sty:105-106) — base the same, no corpus witness; with float.sty's `[H]` pdflatex prints that table's note at the
    next table's end, we print it in its own table (kept either way); REDs `emulateapj_deluxetable_notes_order_red` (emulateapj's
    in-deluxetable `\gdef` keeps the last note, References first) and `aastex_float_footnote_is_a_minipage_footnote_red` (a
    float's `\footnote` is a minipage footnote in AASTeX 6+, 2409.15669); 1
  - TEAMPERF — 2507.12374 (revtex4-2, 1,771 authors, output identical) costs +0.52 % (advisor) / +0.58 % (main session)
    instructions:u with TEAMAUTH, over the +0.5 % bar. DG 2026-11-27 accepted it for 0.8.0 with this row. Seven other papers measured
    +0.08 % to +0.38 %. Lever: skip the second (unpromoted) resolve when no line holds a team word, or reuse more of the first
    resolve's work; 1
  - ICONFONTS-RESIDUAL — (ICONFONTS landed 2026-11-27: ccicons + manfnt glyph maps, OD #645) a U-family character is measured
    from the glyph it maps to, not the font's TFM (`\textdbend` raised 10.3pt vs TeX 11pt; RED
    `fonts-nfss/u_family_char_metrics_are_not_its_tfm_red`); plain `\font` with `lcircle` may drop `\char` with no Warning
    (suspected, as manfnt did); ccicons' EU/JP non-commercial icons print the dollar form 🄏 (no Unicode €/¥ forms);
    deferred from ICONFONTS: academicons (`\aiOrcid` → "˙"; 1/30k prints an icon; a binding mapping orcid to
    `\lx@orcidlogo`; 2505.06393's shipped XeLaTeX academicons losing an `\href` iD in `\affil`); eulerpx `\sum` → "X"
    (2501.18458, RED `fonts-nfss/eulerpx_sum_reads_as_its_slot_letter_red`, ~480); the DINGBAT Warning does not check
    a per-family `{enc}_{family}_fontmap` (sect13.rs ~:2624; no family hits it today); 3
  - MPRCONCL-QUAD — (from the ICONFONTS review) MPRCONCL's `\\` → `\quad` in an `\inferrule` conclusion leaves
    `X \longmapsto \quad Y` unparsed by the math parser (1712.01800: +1 unparsed formula per such conclusion, content kept);
    math is parked — the parser should treat `\quad` after a relation as space; 1
  - SVGCOLLAPSE — (DG 2026-11-24: performance, "keep or improve rc2's speed") `collapse_svg_group`
    (`latexml_engine/src/tex_box.rs:525`, `Tag!("svg:g", after_close)` :1202) is quadratic in the depth of a transient
    `svg:g` chain. On arXiv 2605.19500 it makes 46.8 M node moves through a chain 9,642 deep (the final XML is 34 deep),
    about 46.5 M of them in Step 3 (`add_next_sibling` of every already-hoisted trailing group at every level), plus
    per-child attribute `HashMap`s. That cost is inside rc2's 916 G too, so fixing it can beat rc2 on heavy TikZ papers.
    Design (Gemini Neon's sketch, GEMINI_ARCHIVE_2026-11-25.md L812-824; check it against the code first): collapse once
    at the outermost `svg:g` close; the 11 COLLAPSIBLE keys as a bitmask read once per node; a post-order pass whose
    hoisted leading and trailing runs move in O(1) while the masks allow, materialized in the DOM once. Verify the
    premise that nothing between an inner and the outermost close reads the closed groups (`record_svg_ids` at the
    `svg:svg` close, the `svg:foreignObject` cleanup at :1400). A hazard is confirmed in the code: `\lxSVG@closescope`
    (`pgfsys_latexml_def.rs:1528-1532`) closes `svg:g`s until one carries `_scopebegin`, and Step 5 (`tex_box.rs:647`)
    copies `_`-prefixed attributes (`_scopebegin` too) from a merged single child onto the group as it closes. A
    deferred collapse would move where that loop stops, so collapse at once when the closing group's single child
    carries `_scopebegin`, or keep the loop's check on the unmerged child. Bar: byte-identical output on every pgf/TikZ
    witness, plus the instructions:u gain on 2605.19500 and a heavy-picture population; 3
  - ARENAQUAD — (FIX1011 residual, pre-existing) the issue-1011 pattern — `lookup_string(K)` + push + `assign_value(K,
    String)` — interns a fresh copy of a whole list per call (`Stored::from(String)`, `store.rs:720`), so the
    never-freed arena grows with the square of the list. LTLABEL: `longtable_sty.rs:292-303` re-interns the space-joined
    label list at each `\label` in one longtable (30 MB at 2,000 labelled rows, ~750 MB at 10,000; synthetic witness).
    FMACC: per-author accumulators `ELS_AUTHORS` (`elsart_support_core_sty.rs:147`), `NAME_LABEL_MARKS` and
    `note_labels` (`authblk_sty.rs:370,486`), `AUTHOR_KEYS` (`frontmatter_stores.rs:8631`) — a few MB at ~1,000 authors
    (Gemini: 45-90 MB at 3,000). Fix: the mapping-or-list change `note_content_file` got (PR 1015); 3
  - INTWCASE — (INTWIDTH #4a, Gemini 2026-11-25, CONFIRMED) `\lccode`/`\uccode`/`\sfcode` keep 16 bits
    (`tex_character.rs:265,273,282` cast `i64 as u16`): `\lowercase{𐐀}` gives `Ш` (U+10400 → U+0400), a non-BMP case map
    is silently rewritten; hold the full code point; 1
  - INTWHOSTILE — (INTWIDTH #4b/#5/#6, hostile-only, CONFIRMED) out-of-range codes and integer edges pass silently where
    TeX errs: `$\mathchar"18041$` dropped with no message (`tex_math.rs:986,1020,1045,1071,1118`, "Bad mathchar" in
    TeX); `\endlinechar` as `i16` wraps 65536+13 → 13 (`mouth.rs:1847`) and `^^` casts via `i16`/`u8`
    (`mouth.rs:1134-1136`); `numeric_ops.rs:170-179,221-230` add/subtract skip TeX's `\maxdimen`/2^31 overflow checks
    (shared with Perl; SIGFPE CONTRADICTED — Rust panics, `divideround` makes d positive). Raise TeX's error and clamp,
    never wrap; 3

  - WINLONGOUT — (PR #1014 residual, pre-existing) on Windows, `Graphics::reachable_source` gives the converters a short
    alias of a figure whose source path reaches MAX_PATH, but the staged output path (`writer.rs` `staged_path`, `<dest
    dir>/.<stem≤64>.tmp.<pid>.<seq>.<ext>`) is not aliased: a deep destination directory with a short figure name can
    still pass 260 characters, and ImageMagick/mutool/Ghostscript then cannot create the output (rc4 failed the same
    way). Windows CI has no converters, so `a_long_figure_name_converts_as_a_short_one` skips there; render to a
    temp-dir name and install with copy-then-rename when the stage path reaches 260; 1
  - CSSSEARCHROOT — (AR5IVCSS review, pre-existing) `latexml_oxide/src/post.rs:1360-1366` puts the binary's third
    ancestor (exe/../../..) and the cwd on the resource search path, which Perl does not: a stray `ar5iv.css` or
    `CSS/LaTeXML.css` there (for an unpacked release, plausibly `~`) wins over the embedded copy and is copied over a
    user's non-empty destination file. Also: an empty file of a bundled name next to the `.tex` (issue 312's leftover)
    is copied over a non-empty file in a separate destination with 0 Warnings (DG 2026-11-25 left the source→destination
    copy unchanged; record, and revisit with Perl's `pathname_copy` date rule, `Pathname.pm:266`); 1
  - FATALSALVAGE-HANDBACK — (FATALSALVAGE round 2 2026-11-27) a box the math-closer split hands back is placed by its mode, not by
    what it builds:
    - a bare `<XMText>` in a `<para>` (2203.12624);
    - math-only `XMApp`/`XMHint` boxes in a `<para>` give Malformed Errors (1903.08357: E 240 vs main 236, words ≥ main);
    - an opened salvaged formula's atoms are dropped outside math (2205.15376: −300 words vs int, +168 vs main).
    Proposed rule (writer's (a)): keep math-only boxes inside the closed formula; open only salvaged math-only constructs, never a
    formula. A third round needs DG's go; 2
  - FATALSALVAGE-TEXTINMATH — (RED row of `a_digestion_fatal_closes_each_unfinished_construct`) `Before $a \text{ if } b \lxmbf c$
    after.` splits the formula at `\text`, because Perl's `isMath` is false for `\text`/`\mbox`/`\hbox`. No words lost; 1
  - FATALSALVAGE-SECTIONINMATH — an unfinished cell, then `\section` with no non-math box between, puts the `<section>` inside
    `<XMath>`. Words kept, but the output is schema-invalid. Not guarded (repro `r1.tex` in the writer's scratch, to rebuild); 1
  - FATALSALVAGE-KEYVALFATAL — (pre-existing) a Fatal inside a non-last argument's keyval value invents its value as text
    (`\mbox{\rotatebox[origin=c\lxmbf]{90}{…}}` prints a "c"): the `clear_pending_list_closers` path (constructor.rs:444)
    joins "its text as it is". RED; 1
  - FATALSALVAGE-LSPGUARD — the LSP warm fork no longer caches a preamble that ended in a Fatal (`lsp_server/unix.rs`
    `run_warm`); argued from the code, no guard (no LSP test harness); 1
  - DUMPTRIM-PLAIN — (RELWF0 review) on a machine WITH a TeX tree, the embedded plain dump still serves a tree whose
    `plain.tex` stamp matches (Debian TL 2025, likely ubuntu-22.04). DG's DUMPTRIM ruling 1: the embedded format serves only a
    machine whose tree cannot supply it. Make PR-1's runtime change cover plain too; `artifact_check.sh tex`'s format-plain NOTE
    becomes a FAIL then (TODO in the script); 1
  - RELWF — the v0.8.1 release workflow (DG 2026-11-27, 5 rulings; design in the kit's ADV_RELWF081 report). PR-0 is on int
    (`tools/artifact_check.sh notex|tex` in the five release legs and release-platform-check). Open:
    - PR-1 runtime: embedded only without a tree; a cache temp-dir fallback for a read-only HOME; the Docker cli image on on-disk
      dumps;
    - PR-2 workflows: one dumps job on the CI apt tree + SHA256SUMS; the release shards on those bytes; the five TL containers as
      a compatibility gate;
    - PR-3: split `release` into build / verify / publish;
    - PR-4: a PR-CI `notex-format` job;
    - PR-5: FMTCACHEKEY/PRUNE + trigger files (language.dat, hyphen.cfg, firstaid);
    - PR-6: RELEASING.md + the Homebrew formula's `test do`.
    The Windows artifact check first runs at the next RC; 3
  - CYCLEPERSIST-RESIDUAL — (CYCLEPERSIST 2026-11-27: the stomach's box-cycle Fatal comes only after a hold — 50,000 boxes for an
    exact repeat, 2,000,000 tokens when only register values move; OD #538; witnesses 0805.0686, 0808.1477, 1812.11491, math0609583,
    2210.07754) five leftovers:
    - (a) `\lastbox` after `\unhbox` of a `\lastbox`'d `\halign` row takes one box where pdflatex takes two
      (`scratch_intfatalreg/rep4/h2.tex`: pdflatex "Count: 2", ours 1) — a sibling kernel gap, not on its own the cause of Taylor's
      `\reformatmatrix` loop never running dry (that root is still open; Perl loops too).
    - (b) a loop that stays in the gullet and moves a counter (`\loop\advance\n1 \ifnum\n>0 \repeat`) still runs to the deadline: the
      same hold could apply to the gullet's guard.
    - (c) finite repeated data longer than 50k boxes past the 50k activation point still reads as a loop
      (`perfect_kernel_batch108b`'s fixture was doubled to 32,768 words to keep its path covered);
    - (d) a finite EXACT repeat with a window of 11–32 boxes past ~100k boxes (a 12-box row
      expanded 9,000 times, no counter) converts on 0.8.0 but ends in the cycle Fatal on int (CYCLEWIN's window 32) and after
      CYCLEPERSIST — kept as a recorded bound unless a real paper shows it (round 1's control population);
    - (e) a counter-moving runaway with a window over 10 boxes is not caught (round 1 limits the moving class to ≤ 10 so a
      finite counter loop never Fatals where 0.8.0 converts it); it runs to the box cap or the deadline, as in 0.8.0; 3
  - FATALSALVAGE-HANDBACK-B — (HANDBACKBLOCK 2026-11-28, three rounds: in a formula a digestion Fatal leaves, a box ends a
    paragraph only if it is a `\par` or a display — `display_math`, `\lx@begin@display@math`, an `ALIGNMENT_IS_DISPLAY` alignment —
    or a group holding one; a finished construct stays whole with every argument; the rest follows the formula in source order, a
    vertical list keeps its own (OD #251; guards: the HANDBACKBLOCK rows of
    `fatal_salvages_partial_document::a_digestion_fatal_closes_each_unfinished_construct`); fixed 2512.02946 and 1903.08357 (0
    blocks in Math, E 233 against 0.8.0's 236)) leftovers:
    - (a) a FINISHED formula holding a display or paragraphs stays whole: cond-mat9807003 keeps 8 eqnarrays inside finished nested
      formulas (0.8.0 lacks them entirely; prose and Errors equal), 1512.04051 4, 1601.05984 5, 1306.1933 6 `para` in
      `inline-logical-block` (these three keep more prose than 0.8.0); minimal `$a$ and $c, words \begin{equation}x\end{equation} $
      inside a pending construct`. Splitting at the display (a whatsit clone per part) moved nothing on cond-mat9807003.
    - (b) an unfinished box splits at its own `\par`, which TeX ignores in a restricted box (§1094): RED
      `a_par_in_an_unfinished_hbox_in_math_stays_in_the_formula_red` (`$b=\sqrt{\hbox{root\par words \lxmbf}}$`); not splitting it
      moved 1306.1933's swallowed paragraphs into the formula. Proposed rule: a restricted level keeps its `\par` up to its first
      vertical material and is split there (§1090 `head_for_vmode`, `off_save`).
    - (c) a multline holding the Fatal loses its rows: a salvaged `\@@AmS@multline` builds nothing (its after-digest reads `#body`);
      `\begin{multline} a\\ b \lxmbf\end{multline}` an empty formula on every binary.
    - (d) the text a stray `$` opens before the paragraph end stays as bare text inside an aligned `<equation>`, which the HTML drops
      (the reviewer's g1/g2: "Lead words" in the XML, 0 in the HTML; rows `:658`, `:679`, `:806` pin that shape) — carry the whole
      between-`$` text past the formula as the `\vbox` case does.
    - (e) known escapes, not seen as a paragraph end: algorithm2e's `\lx@algo@par`, bindings that let `\par` to `\relax`/`\save@par`.
    - (f) judge salvage A/Bs by prose words: the A/B words column counts each math letter (2203.12624: 43,932 -> 38,869 with 0 letters
      lost; in the SALVAGECLOSE census 1204.1953 −4.5 % and 1903.08357 −3.1 % keep every character — 48,617 alphanumerics on both
      sides for 1903.08357 — where main moves runaway-math letters into prose);
    - (g) a salvaged array left in a sectioning element: 1204.1953 ends with 18 `XMArray isn't allowed in <ltx:subsection>` /
      `<ltx:section>` malformed Errors after its Fatal (reported, not silent); 5
  - SALVAGECLOSE-SILENT — a digestion Fatal's closers (`stomach.rs` `salvage_pending_box_lists`, DIGFATALCLOSE) can drop salvaged
    content with no Warning: on 2508.07005 without SUBSTACKROBUST (an unclosed `\text` group from a non-robust `\substack` in an
    `\xymatrix` cell, every later align nested inside it, a recursion Fatal at `main.tex:1681`) main kept 36,143 words (3,656 boxes
    salvaged), DIGFATALCLOSE 7,585 (654 boxes, 120 constructs closed), DIGCELLCOL 32,573, HANDBACKBLOCK round 0 35,886 — and no binary
    warns about the loss. Bisect the 120 closed constructs on the unpatched witness to the closer that discards; every dropped box must
    be kept or counted by a Warning (root-cause `scratch_xydiag/`, 2026-11-28). Census 2026-11-28 (406 Fatal-ending papers + 100
    controls, main `0fd54d5405a` against 0.8.0): words 3.79M → 5.60M, Fatals 111 better / 0 worse, no paper loses author characters —
    no census paper shows the loss, and the unpatched 2508.07005 is the only known shape (the closer is not yet bisected); 2
  - SALVAGEINLINE — in a formula a digestion Fatal leaves, a finished `\text`, `\mbox` or `\vbox` is handed out of the formula
    (`$a = \text{if } b \mbox{and also} c \lxmbf$` gives `[M:a=] if b and also c`) — on DIGCELLCOL and HANDBACKBLOCK alike, where main
    writes no XML at all for these probes (HANDBACKBLOCK round-1 review, `scratch_rev_hb1/p/b1.tex`, 2026-11-28); the text is kept, the
    formula loses it; 1
  - SALVAGETEXATTR — a salvaged formula's `tex=` shows macro internals: `\genfrac{\left(}[2.0pt]…` drops the numerator; 1306.1933 shows
    `\intertext@\Let@\halign{…\@lign…}` — the reversion of a construct closed by the salvage reads its expansion, not the author's
    source (HANDBACKBLOCK round-1 review, `scratch_rev_hb1/p/d1.tex`); 1
  - EOFRUNAWAY-RESIDUAL — EOFRUNAWAY landed (DG 2026-11-28, round 0): a later call of the same macro missing the same argument at
    the true end with no less input left is TeX's runaway, "File ended while scanning use of", abandoned after one Error, the
    put-back read on (OD #304; `gullet::note_missing_argument`, `Runaway::TrueEnd`; 2511.11682 502→12 Errors, 2510.17429 525→28,
    0.8.0 2 and 19, 0 words on every side; the PushbackLimit growth shape green, `until_true_end_pushback_growth`). Left, REDs in
    `perfect_kernel_batcheofrunaway`: an abandoned call drops the arguments it read, uncounted (`true_end_abandoned_call_keeps_
    what_it_read_red`), and a loop that ends on its own or a macro that redefines itself before it re-misses is taken for a runaway
    (`true_end_loop_that_ends_runs_as_perl_red`: "Xabc" for Perl's "XXXabc"). Round 1 (branch `pk/EOFRUNAWAY-r1wip`, 14b6f2822fa,
    unlanded) tried a give-back of read arguments, a meaning key and a repeat count: each broke a real paper (PiCTeX `\put`
    2210.08081 −11,800 words; ebproof 1904.10386 59→748 Errors; dg-ga9409002, 1904.10035). Needs a rule derived from tex.web §392
    and Perl's put-back before code (advisor first); 1
  - PERFSPREAD081 — after FONTIDENT, int's equal-output residual over 0.8.0 is +0.20-0.30 % on the expl3 manuals
    (tabularray, functional, uantwerpenexam-example2, numerica-plus): the per-register-read `cycle_guard::note_value` fold
    (`gullet.rs`, CYCLEWIN) and the stashed-Fatal check per step (RHODR), ~0.1-0.15 % by the profile; levers measured by
    Gemini (INT2MAIN-PERF.1): `VALUE_SALT` out of `LocalKey::with`, the `Error!` gate's three flags folded; 1
  - WINPDFFALLBACK — on Windows with ImageMagick and Ghostscript but neither mutool nor pdftocairo, a PDF over the SVG
    threshold is left unconverted (no `imagesrc`): the `magick`/`gs` fallback after `convert_pdf_via_pdftocairo`
    (`latexml_post/src/graphics.rs`) is the only path left, and no test exercises it there. Windows CI
    46148119295 showed it in `a_vector_render_is_cropped_at_its_density`, whose PDF rows now SKIP visibly without a PDF
    rasterizer; a Windows run with the fallback's own log is the first step; 1
  - RHAIFORBID — a deployment converting sources it did not write has no way to refuse a `<pkg>.sty.rhai` beside them:
    `LATEXML_DISABLE_SHELL_ESCAPE` blocks only `output()`, and `converter::forbid_runtime_bindings` is `cortex_worker`'s.
    A switch for the CLI is a new option (DG); the ar5ivist image sets `LATEXML_DISABLE_SHELL_ESCAPE=1` meanwhile; 1
  - AR5IVISTTL — ar5ivist runs Ubuntu 24.04's TeX Live 2023; ar5iv's fleet runs 2025. A TL 2025 base is decided by an
    A/B of the two images on ~100 papers from 2025-26 (missing_file and error counts); arm64 needs a TL 2025 image
    other than the amd64-only `texlive-docker:2025`; 1
  - CONTAINERSMOKE — no CI job runs a built image as `docker run` (its entrypoint as PID 1) on a document with a
    figure, so the converters' PID-1 exit (0.8.0 images: every PDF/EPS figure failed, fixed on int) shipped unseen; the
    Dockerfiles' build-time self-tests run under `/bin/sh` and cannot see it. Add a `docker run` of the CLI and worker
    images on a document with a PDF and an EPS figure to `docker.yml`, asserting the PNGs exist; 1
  - PHANTOMSCRIPTEM — a phantom's or hint's em width inside a script is scaled twice (TeX already sized it at script size,
    MathML scales `em` again): `x^{\phantom{a\,b}}y` draws 0.7 px (Chrome) / 2.9 px (Firefox) narrower than 0.8.0's, which
    already lacked the thin space; `x_{\phantom{b\,c}d}` ~5.9pt vs TeX 8.46pt (Gemini PHANTOMMID.9 §5a, reviewer r1 N3).
    Divide by the script scale when writing an em width at script level; RED repro first; 1
  - PERFLAYOUT — the int binary's instruction count reacts to memory layout far more than 0.8.0's: on pst-calendar-doc
    (equal output) a 3 KB environment variable moves it +0.05 % to +0.50 % (0.8.0: 0.003 %), moving one latex dump entry
    (`\tex_pdffontattr:D`, now a `\pdffontattr` alias) moves it 0.13-0.25 %, and int vs 0.8.0 reads +0.25 % quiet on 4
    cores, +0.37 % on one core, +0.69 % in a 32-job sweep. Profile a symbolized int build under two environment sizes
    to find the address-sensitive path; measurement in the kit's PERF_INT2MAIN_final_2026-11-28 report. Narrowed
    (Gemini Neon, measured): with ASLR off runs repeat to 0.002 % (no `getrandom`/`RandomState`); a 3 KB environment
    variable shifts `branches:u` with `instructions:u` (real branch-executing work, not counter skid); not mimalloc's
    purge; the swing is in latexml_oxide/libc. Recipe: `setarch -R`, two env sizes on opposite plateaus,
    `perf record -e branches:u` + `perf diff` by symbol on a `--profile bench` build; 3
  - INSERTXML-PREFIX — [schema] (issue 1034's review, pre-existing) an `insertXML` chunk whose element has a prefixed
    namespace (`<h:span xmlns:h="http://www.w3.org/1999/xhtml">`) gives `Error:malformed`, the element lands in
    `example.com/namespace1` and its attributes are lost: `model.rs` ~:781 `get_foreign_node_qname` maps only a default
    namespace, where Perl's `getNodeQName` maps by URI. Attributes are keyed by qualified name since INSERTXML (OD
    #1186); elements still need the same URI map; 3
  - WINCI-LABEL — (PR #1037's review, documented in the workflow) the top-level `paths` filter gates every `pull_request` event, so
    the `ci:windows` label does nothing on a PR that touches no listed file; and adding an unrelated label re-runs (and cancels) a
    matching PR's Windows run. Run the label path from its own trigger, and key the concurrency group so a label event cannot
    cancel a run in flight; 1
  - REGTAIL — (REGTAILD landed 2026-11-28, PR #1044 `99fc7b7092d`: amsthm's `[\relax]` parent counter names no counter —
    2208.14960 E 902 → 0, 2309.00854, 2409.18804; sidecap's floats are the kernel's — 2006.04669, 1510.03282,
    1511.05217, 2202.13838; mathtools' paired delimiters are robust — 2408.12455, 24 → 0; OD #1156, KPE #1328/#1354.)
    (back from LONG_TAIL 2026-11-28, v0.8.1 plan group A/E: 190 of the 60k sandbox still err, ≈9k if scaled to the
    corpus (a Gemini estimate; the sandbox is recent months only and the 190 spread over ~45 classes); 12 Fatal as of
    run 399) the v0.8.0 regression check's residue after REGFIX M-U (int/regfix6; run 372 → 399, tier 2): of the 497
    papers clean on run 372, 192 still err (343 before that round, 0 newly erring, 12 Fatal), ~45 classes of 2-9:
    `unexpected:\endgroup` 9 (2110.03080, 1907.13475, 2502.02871), `expected:<dimen>` 7 (xy `\ar` labels, 1504.04186,
    1809.00682), `Fatal:oom:alloc_failed` 6, `unexpected:}`/`&` 6 each (ANONSTR), `expected:Match` 5, `\end{center}` 5,
    `\lx@personname` 5 (1207.5684), `toccaption` 5 (solarphysics, svjour3; 1510.03282, 1511.05217), `TooManyErrors` 5,
    `\@metaauthor` 5 (snapshotmfo.cls), `\email` 4 (cccconf.cls), old pgf 1.x trees' `expected:conditional` 4
    (0704.2264, cond-mat0610559), pgfmath overflow (2007.09944, 2201.10213), `\omit`/`\noalign` (2609.04552: the Error
    is the paper's own LaTeXML-only branch, main.tex:89 `\renewcommand{\rowcolor}[2][]{}` before a `\multicolumn`
    (mission_set_block.tex:36), which TeX rejects too; pdflatex takes the `\else` branch, 0 `!`), traced: THEAPABCA,
    NOLTAAUTHOR, IEEEDVI, CREFCAPS, EXPANDCUT, NEURIPSACK, TBLRADJ. From REGFIX G-L still: aastex631 2211.00793.
    Unexplained on rc1 code (T2R): `\@no@sparg`/`\@citea` (2209.13209), 1210.5701 (xy frames, Dimension too large),
    1310.2513 (extraipa), 1701.06055 (`\RIfM@`), 2406.05605 (`\enquote` in a `.bbl`), circuits' wall clock (2506.09686),
    astro-ph0012068, `\rcite` recursion (cond-mat9505034), 2402.13372 (flaky?); Theorems.sty's
    `\newtheorem{\theoremcommand}` (2) Re-tallied on INT081G (2026-11-23): 190 of 192 still err, E 6321 → 5996, 0 worse;
    REGTAILA fixed 5 (1907.13475, 2110.03080, 2203.16677, 2410.11591, 1504.04186), REGTAILC 4 (2105.10205, 2502.09129,
    1210.5701, 2503.14426) and REGTAILB 7 (2406.05605, 2408.05715, 2309.07288, 1701.06055, 2402.13372, 1310.2513,
    cond-mat9505034; archive). Traced, open: `\endgroup` later in the log (2006.02670, 2307.12529, 2604.21274),
    `expected:<dimen>` (2412.03297, 2604.08953, 2609.20331; 1809.00682 is pdflatex-faithful), kluwer's typo'd
    `\bibitem[\protect\citeauthoryear…]` runs natbib's `#3(@)(@)\@nil` to EOF (astro-ph0012068, `kluwer_cls.rs:138`),
    2209.13209 (6 GB pushback after nameref redeclares `\Ref`; likely legacy-TL); clean on main `41a19f45a27`
    (2026-12-05, not bisected): 2410.03560 (`expected:<dimen>`), 2205.09553 (`\relax` in `\csname`), 2507.12047
    (unexplained, `keyvals.rs:313`); 5
  - THMTOOLSSIBLING — (REGTAILD review; row R: a diagnostic regression — an Error became a Warning where pdflatex errs) a theorem counter thmtools cannot find is a Warning where TeX errs: amsthm + thmtools
    `\declaretheorem[sibling=\relax]{theorem}` gives 0 Errors, 1 Warning and "Theorem 1" (main before REGTAILD: 1 Error); pdflatex
    stops at its 100-error cap with no PDF (aliasctr `\@nocounterr` the second error); a robust `sibling=\mythm` the same, and the Warning stringifies the name (`\protectlemma`);
    the Warning is `thmtools_sty.rs` ~:84-91's choice (witness 2107.02579). A robust `numberwithin=\mysec` hides pdflatex's 1 error
    likewise (the number matches). Probes `scratch_revregtaild/r1/p/` c12, t6, t1; no corpus witness (REACH5: 0 of 155 counter-key users in ~60k papers name an undefined counter);
    RED `macro-state/thmtools_unknown_sibling_errs_red.tex`; the faithful Error waits on COUNTERCHAIN-RESIDUAL (v0.8.2) defining
    `theo`, else 2107.02579 and 2105.04240 gain false Errors; 1
  - TABBINGKILL — (TABBINGA reviews; row R: a silent loss, Perl-shared: latex_constructs.pool.ltxml:3575, ours `mod.rs` ~:8730) `\kill`, `\pushtabs`, `\poptabs` are global `\DeclareRobustCommand`s in latex.ltx
    (:16532-16547) that `\tabbing` never rebinds, but `tabbing_bindings` rebinds them, overriding an author's redefinition
    (`\renewcommand\kill{K}` loses "a b K" silently); 30k census: one `\kill` redefinition, none with tabbing; needs a saved kernel
    copy to compare against; RED repro lands with TABBINGA; 1
  - NODUMPPOSTWARN — [io] (test portability, found 2026-11-29) without `LATEXML_DUMP_DIR` and the gates' TeX Live env,
    `perfect_kernel_batch56::biber_bib_percent_comments_keep_the_entry` fails: its post step (`--whatsin=xml`) warns
    `Binding-load re-entrance for 'LaTeX.pool'`; it passes with TL 2025 and the prebuilt dumps. Decide whether the
    no-dump path really re-enters LaTeX.pool (a defect) or the test needs the dump env (skip it visibly otherwise); 1
  - RUN423SINGLES — [binding] (RUN423WORSE §2.8, rechecked on main `2a6f4cf022e` by
    `agent_reports/RC_RUN423SINGLES_2026-12-03.md`; row R: regressions, one paper each, base MAIN935 0 errors; R423FIX
    fixed (A) 2101.01603 collcell in `\multicolumn`, (B) 2109.07098 hyperref under active `<`/`>`, (D) math0210278
    AmS-TeX `\comment`, (F) 1708.02153 theapa's `\citename`) left: (E) 2303.14209, a jpp `\abstract{` brace group
    spanning the document (pre-existing, surfaced by #987; defer); not yet rooted: 2006.09862 (`\cref@currentprefix`
    recursion, Perl the same), 2411.03096 (XMArg with open text, math); closed as not Rust regressions: 2402.04763,
    1508.01879, 2107.01629, 1811.01111 (pdflatex errs at the same place) and 1304.3687 (the base lost every
    `\include{{…}}` chapter; main's 2 errors are newly reached xy-pic code); fixed since: 1704.06338 (#1193), 2010.06061
    (#1200), 2012.13078 (#1186, #1190; main-binary probe 2026-12-05); clean on main `41a19f45a27` (2026-12-05, not
    bisected): 2205.07691 (`\def` of an active Latin-1 character); 3
  - NATNOTEBRACKET — [binding] (APAYEAR review; row R: a silent loss) a citation note holding a braced `]` is cut:
    `natbib_invocation` (natbib_sty.rs:236) re-wraps the note in `[...]` without braces, for apacite, theapa and every
    other caller; the probe's only message is `Warning:expected:ids Missing Entry` for its absent bibliography entry,
    and nothing reports the cut; synthetic. With the note braced, apacite's natbibemu `\cite` can be bound protected, as
    apacite.sty:883 declares it (THEAPAROBUST review); bound protected before that, `\usepackage[natbibemu]{apacite}`
    with `\protected@edef\y{\cite[{see \citep{a,b}}]{c}}` and `[\y]` prints raw `\@@bibref` text. Narrower than written
    (pdflatex check 2026-12-04): TeX keeps the braced `]` only in the two-note form, so only that form is our loss; 1
  - MINTLGUARDS — [io] (MWESKIP writer and review, portability) many class and package guards load packages a minimal
    TeX Live (scheme-basic) lacks without declaring a requirement, so they fail rather than skip there (DG's
    portable-tests rule). Find them with a one-off run on a scheme-basic container, or a minimal-TeX-Live CI job, and
    give each a `check_requirements` skip; 3
  - PRECLASSLOCK-SETTER — [frontmatter] (SALTA2 review 7a and S3: regressions from #1112, accepted with OD #1195) an
    author's setter defined before the class misbehaves now that the lock yields. `\def\title#1{\gdef\mytitle{#1}}` then
    `\documentclass{article}\begin{document}\title{Z}\mytitle` gives 1 Error, `\mytitle` undefined, as Perl (base 0,
    pdflatex "Z"); `\makeatletter\def\title#1{\gdef\@title{PRE: #1}}\makeatother\title{X}` before
    `\documentclass{article}\author{Ann}\begin{document}\maketitle` loses the title with 1 Warning (base
    `<title>X</title>`, pdflatex "PRE: X"; reach 0 of 10k); RED repros
    `macro-state/preclass_lock_setter_internal_after_the_class_red.tex`,
    `macro-state/preclass_lock_setter_called_before_the_class_red.tex`. Cause (SALTA2 review): the restore at the class
    discards the refusal records the base kept; direction: record the refusal per binding consumer; 3
  - MWESKIPROWS — [io] (MWESKIP review) a multi-row guard table skips whole without mwe (fmmarks `PURE` 21 rows with 1
    needing mwe; psf1 `ROWS` 8 with 1; gemini's animate; paranoidin's multi-part tests); a per-row `needs` skip keeps
    the other rows running on a minimal TeX Live; the `#[ignore]`d RED twin (`perfect_kernel_batchfmmarks.rs:1420`) runs
    the PURE table unguarded (review N4); 1

  - SELFGUARDRELOAD — [binding] a bound file that guards its own reload still re-runs its binding on a second `\input`,
    and the re-run replaces the document's later definitions:
    `\usepackage{verbatim}\renewenvironment{comment}{[}{]}\input verbatim.sty` then `A\begin{comment}x\end{comment}B.`
    gives "A" (pdflatex and Perl "A[x]B."); wrapfig the same. Also oberdiek (ltxcmds, kvoptions, refcount, pdfcol,
    epstopdf), pstricks.tex. Fix as INPUTGUARD did for amsppt: each binding mirrors its file's guard, verbatim and
    wrapfig first (probes `scratch_revINPUTGUARD/p/` c1, c3); a loader-level declared guard only once three or more
    bindings repeat it; 2
  - DTORDINALFC — [binding] `\usepackage{datetime}\usepackage{fmtcount}` prints one fmtcount Warning ("\ordinal already
    defined use \FCordinal instead") pdflatex does not, since datetime.sty:44 has already loaded fmtcount; datetime's
    fallback `\ordinalnum` also hides fmtcount's, so `\ordinal{section}[f]` prints "3rd[f]" (base the same). Fix: define
    the fallbacks only when fmtcount is not loaded, and undo them in a `package/fmtcount/before` hook (TL 2020+, test
    `\AddToHook`). Probe `scratch_revBINDS3r2/r08_hook.tex`; 1 of 221 census datetime papers; 1
  - BLXOWNCITET — [binding] under biblatex without natbib, a document's own `\newcommand{\citet}` prints "( )" with no
    message where pdflatex prints the document's text; the binding's `\citet` is locked. No witness; 1
  - ISSUE1134-DECLFLUSH — [digestion] (issue 1134; DG 2026-12-04 "narrow + row") group the lines of a
    `\raggedright`/`\raggedleft` declaration in the XML as the environments' lines are, so several boxes on one declared
    line in a minipage, `\parbox` or `p{}` cell stay one line (LaTeXML.css stacks them; TeX one line); RED probes in
    `scratch_revISSUE1134css/`; 2
  - ISSUE1134-AR5IVCSS — [post] (issue 1134; witness 1212.2548, ar5iv-css#80) in ar5iv.css's layers: an aligned line of
    SVG `<object>` images stays one centred line
    (`.ltx_p:is(.ltx_align_center,.ltx_align_left,.ltx_align_right)>.ltx_graphics {display:inline-block}`), a lone flush
    box sits at its margin; ships with the next ar5iv-css release and pin; 1
  - ISSUE1134-PICBODY — [digestion] a `{picture}` directly in a picture's body runs `\everypar` twice (pdflatex once);
    decide the enclosing mode before `begin_mode` (dialect.rs:1719-1735); 1
  - ISSUE1134-VSPACE — [digestion] `\end{picture}` then `\vspace` with no blank line loses the next paragraph's skip;
    images split by `\vspace` inside a `{center}` stay two stacked boxes where TeX keeps one line; 1
  - ISSUE1134-VBOX — [digestion] `\includegraphics{a}\par\hbox{code}\includegraphics{b}` gives one `<p>` holding `code`
    and B; TeX sets two lines (needs a paragraph-start mark, tex.web `new_graf`); 1
  - LT-ENDCONTENT — [binding] (LTCHECKFREE) a longtable.sty copy whose `\endlongtable` adds visible material is set with
    the binding's `\endlongtable`, dropping it (pdflatex prints it); 1
  - LT-SHIPPED-OWNS — [binding] (LTCHECKFREE) with the paper's own longtable.sty, a stand-in copy read later that
    redefines a longtable name (`\setlongtables`) keeps LaTeXML's definition (pdflatex: the copy's text); 1
  - NOFILESCITEAFTER — [xref] under `\nofiles`, a label cited after its `\bibitem` is expanded at the `\cite` (OD
    #1212), so a macro that died with the `.bbl`'s group errs there (`\etalchar` defined in a `{\small …}` group;
    `\def\etal` inside `thebibliography`, cited again in an appendix) and a macro redefined in between prints the new
    text with no message (`\yr` changed after the `\bibitem`: "Ding(1999)" where the entry says "Ding(2002)"); pdflatex
    prints "?" and 0 errors. Fix: still expand at the `\bibitem`, leaving unexpanded any command undefined there. No
    corpus reach (6 of the 8 census `\nofiles` papers with macro labels byte-identical). Probes `scratch_revRUN423C/p/`
    r08, q02, q04; 1
  - NOTEX-L3COLORLEAK — [diagnostics] with no TeX tree, raw expl3 colour reaches the missing backend through `\use:c`,
    which is silent, so its argument is typeset: `Before \ExplSyntaxOn \color_select:n {red} \ExplSyntaxOff after.`
    gives "Before 1.0 0.0 0.0after." (pdflatex "Before after."), now with 0 Warnings (NOTEX-L3BACKEND removed the only
    one). Fix: a counted Warning the first time a backend command is used without a backend; 1
  - ENDXREDEF-COPY — [digestion] a raw `\endX` that reaches its float closer through a copy
    (`\let\my@endfloat\end@float`, `\def\endtable{\par Note words.\my@endfloat}`) keeps the built-in end, so "Note
    words." is lost with 0 messages (pdflatex prints it): the closers are matched by name (sect01.rs `raw_float_end`,
    `FLOAT_CLOSERS`), which also raised the token-spelling pin 8 → 9. Fix: match the body's tokens by meaning
    (`x_equals` against the kernel closers), `\let` each match to the built-in end, drop the pin raise and the
    `state.rs` `pub`. No witness; probe `scratch_revENDXREDEF/q9_copy.tex`; 1
  - ENDXREDEF-ENDSTEPS — [digestion] the built-in end the closer is let to bundles TeX's three end steps (close the
    float box, run the end hook, `\endgroup`): code after the closer runs outside the environment's group
    (`\def\endtable{\end@float\def\foo{LEAK}}` gives "LEAK", pdflatex "ORIG"), and an `env/table/end` hook prints after
    the notes where pdflatex prints it before. No census family does either. Probes `scratch_revENDXREDEF/q1_leak.tex`,
    `q8_hook.tex`; 1
  - COVERCREATOR — [post] narrowed 2026-12-05 to glas.sty's shape, an `\author` in a `{titlepage}` that stands for the
    title (witness 1006.5322): the stylesheet's skip of `ltx:title` (LaTeXML-structure-xhtml.xsl:359) drops
    `maketitle`'s authors and dates too, so "D.H. Saxon", his affiliation and "On Behalf of the H1 and ZEUS
    collaborations" are in the XML and the PDF's page 1, not in the HTML; Perl the same. `\maketitle` inside
    `{titlepage}`, a hand-set cover and `\author` on the cover keep every printed name in the HTML on main
    `41a19f45a27`. Printing creators needs a duplicate check (many classes print `\author` on the cover and also store
    it). RED repro `sectioning-frontmatter/cover_class_author_prints_in_place`; design: run a
    class's printing `\author` on the cover in place, as OD #629 runs `\title` (extend `titlepage_class_call`);
    classing the cover instead moves the title block below the abstract (1006.5322); 2
  - COVERNOTEHELD — [frontmatter] a title note printed by the cover now prints twice: the cover's own text already holds
    it (a hand-typed copy, or `\thanks{…}\par\@thanks` in one group, where our `\thanks` keeps the note in a local
    `\def`), or the note belongs to a preamble `\title` that no `\maketitle` ever printed (the PDF shows none). The
    engine has to say which notes the cover printed. Probes `scratch_revPNOTE2/q07.tex`, `q02.tex`, `q05.tex`; 1
  - PRINTLISTPANEL — [xref] (PRINTCONTENTS review R2-B1) a float whose caption sits in a minipage inside a tabular cell
    (the side-by-side layout) never joins `\printlist`: the panel's open-list record is dropped before
    `adopt_box_caption` sets its `inlist` (`titletoc_sty.rs` ~:94-108); pdflatex lists both captions. Fix: pass the
    pending mark up until an element that can hold a caption has its `inlist`; probe
    `scratch_revPRINTCONTENTS2/q/s4_tabular.tex`; 1
  - SALVAGE-SILENT-MALFORMED — [diagnostics] (SALVMATH reviews) a Fatal salvage can still insert schema-invalid elements
    with no Error: a `\frac` `XMApp` directly in `<para>` after `\rulebox` (1903.08357 `S6.I9.ix1.p2`, base and head
    alike), a stray `\left(`, a `<tag>` in `\section` math; "fail toward flagging" asks for a `malformed` Error wherever
    the salvage inserts an element the schema rejects (changes error counts corpus-wide: needs its own A/B); 2
  - CHANGESFINAL — [binding] (was CHANGESDRAFT; DG 2026-12-05: draft-mode `\deleted` text and remarks stay dropped) the
    changes binding prints `\comment`'s text under `[final]`, where pdflatex prints nothing (Perl's binding the same,
    ar5iv-bindings `changes.sty.ltxml:24-28`); 1
  - PGFMATHSP — [binding] (DG 2026-12-05: every pgfmath operation, in v0.8.1) our pgfmath computes operands and results
    in f64 where pgfmath's own code works in TeX dimen arithmetic, rounding each value to scaled points; the last digits
    differ and a value near TeX's limit errs in one and not the other. Witness 2609.20331 (`\measure{k} \wire[d]{q}` in
    `{quantikz}`; `RC_DIMENTOOLARGE_2026-12-05.md` root C; Perl-origin). Scope (DG): one DRY Rust helper for all
    operations, pgfmath's accuracy under pdflatex, behaviour checked with minimal pgfmath repros across TeX Live years;
    keep the speed. Parked writer branch `pk/PGFMATHSP` (checkpoint `2f2af7442bd`); 3
  - STARTTOCENTRY — [xref] `\addcontentsline{<ext>}{<type>}{…}` outside a float marks the enclosing unit
    `inlist="<ext>"` (Perl latex_constructs.pool.ltxml:756, sect04.rs), so a list only `\addcontentsline` fills would
    list the sections: tocloft's `\newlistof` (`\listofexample` with `\addcontentsline{exp}{example}{…}`; pdflatex "1
    First example 1") stays absent (OXIDIZED_DESIGN_DIVERGENCES #1241), memoir's `\newlistof` with
    `\addcontentsline{exa}` lists the chapter (`inlist="toc exa"`, base too), and a manual
    `\addcontentsline{lof}{figure}{A manual entry}` outside a float puts the section "1 Intro" in the kernel's
    `\listoffigures` (base too; pdflatex "A manual entry"). STARTTOC widens it: float.sty's, newfloat's, tocbasic's and
    a raw class's float lists, now listed, show the section in place of a manual entry (RED
    `package-bindings/float_list_manual_entry_names_its_section_red.tex`; pdflatex "9 Manual prog entry"). Fix: mark the
    node only when it is a `<type>` (the sectional unit for `toc`, a float of that type) and give a non-unit entry its
    own list item, then list every `\@starttoc` ext; no witness; 3
  - IFFONTCHARID — [expansion] `\iffontchar` reads its font as one unexpanded token (etex.rs): `\iffontchar\textfont5`A
    Y\fi` typesets "‘A Y", pdflatex "Y"; route via read_font_ident, keeping `\font`'s fontspec file; 1
  - QA47REM — [digestion] `\AtBeginEnvironment{equation}{\begingroup}` + `\AtEndEnvironment{equation}{\endgroup}`:
    `endgroup`'s "Missing $" recovery loops, 101 errors, a Fatal, "After." lost (pdflatex 5, Perl 1; RED
    `macro-state/environment_begin_hook_group_around_a_math_environment_red`); 3
  - STARTTOCWARN — [xref] a `\@starttoc{<ext>}` the gate declines drops its list with no Warning: tocloft
    `\newlistof{example}{exp}{Examples}`, two `\addcontentsline{exp}…` and `\listofexample` print the heading only,
    where pdflatex lists both entries; emit a Warning, then do STARTTOCENTRY; 1
  - LISTCMDOPEN-SAMEEND — [digestion] `\begin{itemize}\item A.\itemize\item B.\end{itemize}\item Gamma.\end{itemize}
    After.`: "Gamma." and "After." share one paragraph and 2 Errors (no "Lonely \item"); pdflatex 3 errors, two
    paragraphs: the erring `\end{itemize}` runs no `\endlist` `\par` here (review probe q01; main kept Gamma as item 2,
    clean); 1
  - LISTCMDOPEN-HOOKOPEN — [digestion] `\AddToHook{env/quote/end}{\begin{center}Cee.}` with a bare `\itemize` open in
    the quote: "Cee." twice (E=1 W=1); pdflatex 2 `!`, "Cee." once; base once. The end constructor reads the hooks-ran
    flag on the innermost environment frame (center's), not Y's (dialect.rs `environment_end_hooks_ran`; probe e07); 1
  - ANCHORLINKCOLOR — [post] a link inside coloured text shows the browser's link colour, not the text's: no LaTeXML.css
    rule colours `a` inside `[style*="--ltx-fg-color:"]`, so `{\color{red}\hypertarget{r}{see \ref{y}}}` (now a span
    around the moved text) shows a blue "1" where base's link carried the colour; pdflatex without colorlinks prints it
    red. Fix: `a { color: inherit }` there, mirrored in ar5iv-css; verify in a browser; 1
  - LSTKVEOF — [expansion] a listings key list cut off by the end of a file (`\begin{lstlisting}[caption=x,` last in an
    `\input` file; also `\lstset{…`, `\lstinputlisting[…`) gives 101 Errors, `Fatal:TooManyErrors`, the rest of the
    document lost; pdflatex reports the runaway and keeps it (repro
    `listings-algorithms/lstlisting_options_cut_off_by_the_end_of_a_file_red.tex`, RED); 2
  - SPANMATHLOCAL — [alignment] a local assignment after `\span\omit` in a math `array` cell is lost at the next `\span`
    (tex.web §791 keeps it): `\psspan 4` overruns the row, 60 errors in 2503.06763; RED repro
    `local_assignment_survives_span_in_math_cell_red`; 2
  - PSMATRIXFIGLOSS — [binding] 2503.06763 Figure 13's psmatrix (`\nput`, `\ovalnode*`; source lines 1879-1946) converts
    to its caption only, with no Warning (base the same; not root-caused); 2
  - BAENUMREF — [xref] `\label` in a `\BAenum` row: `\ref` prints nothing, the number is lost (the row carries none);
    pdflatex "Row 1."; 1
  - BAFENCEREST — [math] what follows or replaces the delimiter in a `\Left`/`\Right` fence is dropped: `\Left{L}{(x}`
    loses the `x` with no Warning (pdflatex prints "L(x"); `\Left{}{x}` warns "Missing delimiter" but loses the `x`
    pdflatex prints. Fix: `tex_math::left_delimiter_glyph` returns the leftover, set beside the fence as the label's
    text; 1
  - BAFENCEFRAME — [digestion] a fence delimiter that leaves a group open (`\Left{L}{\bgroup}`) keeps the conversion in
    math mode: the rest of the document is lost into one unparsed formula (pdflatex errs twice, then prints it). Fix:
    restore the frame depth in `left_delimiter_glyph` before `end_mode` (TeX's "Missing } inserted"); also
    `\begingroup`; 1
  - BAENUMCLINE — [alignment] a kernel `\cline` row in a `\BAenum` blockarray is not counted (pdflatex 1 3 4, ours 1 2
    3): its own `\omit…\cr` row (latex.ltx:16737-16749) meets blkarray's `\everycr`. Fix: inside a blockarray `\cline`
    counts a rule row before the load-time copy; check hhline, booktabs `\cmidrule`, arydshln `\cdashline`; 1
  - DEPOSITERRDROP — [frontmatter] an Error raised inside a raw class's `\@maketitle` (an alt-only icon,
    `\faIcon{nosuch}`) drops the whole title-page deposit with only an Info line, its words and the Error lost
    (`run_title_page_deposit`, sect05.rs:5819-5830); pdflatex errs once and prints it. Same gate: the `\maketitle`
    replay, class-setter replays; 1
  - FA5ERRCAP — [diagnostics] more than 100 alt-only icons in one document reach the Error cap (`Fatal:TooManyErrors`)
    and the rest of the document is cut off; pdflatex errs per use and completes (its count resets per paragraph). DG to
    rule: accept (the cap is Perl's) or one Error per icon name plus a counting Warning; 1
  - BRACECRSILENT — [alignment] a `\\` read inside a braced group of an amsmath cell is dropped silently where TeX errs
    ("Missing } inserted", tex.web §1128 `align_error`): `\begin{align} \frac{a \\ b}{c} &= d \\ e &= f \end{align}` 0
    Errors, 0 Warnings since OD #1266 (was 14; pdflatex 101, Perl 9), the fraction and both rows kept; `{a \\ b}` in
    `align` 0 Errors before and after (pdflatex 4); `{array}` cell 0 (pdflatex 20). A `\cr` there errs (`\frac{a \cr
    b}{c}` in an array: 3 Errors; pdflatex 101). Fix: raise TeX's Error at a `\\` met at a nonzero align count; 1
  - ABSORBFONT — [math] math `tex=` reversions and spacing paddings take the font in force when the math is built, after
    the end of input, not when it was digested: a size change before `\end{document}` turns every earlier math `\quad` /
    `\qquad` into `\hskip 10.00002pt` / `\hskip 20.00003pt` (gluing the next letter: `ptb`) and rescales `\,` padding.
    `\documentclass{article}\usepackage{amsmath}\begin{document} Text $a\qquad b\quad c$ and \[ x \qquad y \]
    \footnotesize end \end{document}` → `tex="a\hskip 20.00003ptb\hskip 10.00002ptc"`; Perl the same. Witness:
    2008.11631 (`\footnotesize` before `\printbibliography`; 74 `\qquad` → 0, `rpadding` 1.7pt → 1.3pt once OD #1266
    removed the error groups that used to undo the size); 2
  - FMCUTREADER (P1, RUST-ONLY) — [frontmatter] the frontmatter emitter writes back a cut of a recursive or delimited
    reader whose call ends the field: the call's cover stops at its own position (gullet.rs `field_cover_of`), so the
    name item (emit.rs `block_names`) and the declaration span (`declaration_cuts`; emit.rs:3604, where `content.rs:99`
    `reads_past` judges by static arity) hold `\nm neff` without its `\empty`; the reader reads past the item's `}`
    (Fatal, then ISOLATEDARGLOOP) or reads the wrong name silently ("Patrizio Neffn"), and a self-calling author reader
    under `\author` loses the first author (FMSELFREADER, merged here). Witnesses 1912.08447, 2008.11631, 2406.19914
    (agn_authors.sty `\knownauthors`, :43/:69-90 `\@authors@readnextauthorchar`); repros
    `sectioning-frontmatter/frontmatter_cut_recursive_reader_red.tex`, `frontmatter_cut_delimited_reader_red.tex`
    (pdflatex 0 `!`, "Patrizio Neff"). Fix plan in RC_AGNAUTHORS_2026-12-06 §A; FMSELFREADER's: rehearsal-recorded
    top-level read positions; HARD; 5
  - ISOLATEDARGLOOP (P2, SHARED) — [expansion] a self-recursive macro reading past an isolated argument's end (`A
    \footnote{\nm neff} B` with `\def\nm#1{\ifx#1\empty …\else\expandafter\nm\fi}`) gets an empty argument every round
    and loops to `Fatal:Timeout:Recursion`; Perl 101 Errors + Fatal; pdflatex 1 `!` ("Paragraph ended before \nm was
    complete"), the call dropped (tex.web §395-396). OD #304's repeat-miss rule covers only the end of all input. Repro
    `expansion-primitives/isolated_argument_end_recursive_macro_red.tex`; witnesses as FMCUTREADER; 3
  - TOKCOUNTPERL — [expansion] (a Fatal new since TOKLIMFLOOR) our token count runs ~3× Perl's, and latexml.sty's
    `tokenlimit` is now kept as given, so a limit between the two counts Fatals where Perl converts:
    `\usepackage[tokenlimit=200000]{latexml}`, `Hi.` → ours 1 `Fatal:Timeout:TokenLimit` (~596k tokens), Perl 0; ours
    also restarts the count at the option, Perl does not; 1
  - AMSSPLITOPENRECOVER — [alignment] a `{split}` begin/end mismatch inside align/gather (a `\split` symbol in a cell,
    or `\renewenvironment{split}`) leaves `\insplit@`'s alignment open to the end of input: later words dropped (counted
    by a Warning), later displays swallowed; pdflatex errs (101 `!`; 26 `!` with a PDF for the renew case) but keeps the
    damage to the align; base kept the text (review probes sym, renv); 1
  - AGUKPLATE — [frontmatter] agujournal2019 `{keypoints}` after the body began (after a `\section`) goes to the
    frontmatter at the head, where pdflatex prints it in the body (probe kp_after_section; base kept it in place); the
    text before and after it joins into one paragraph. Of 1,039 corpus papers using `{keypoints}`, 3 put it after a
    `\section*`, all still on the title page, where the move loses nothing. Repro
    `class-bindings/agujournal2019_keypoints_after_the_body_began_red`; 1
  - PHYSEXPNEST — [binding] the nested form of PHYSEXPBRACKET: `$\exp[[a]b](y)$` reads `[[a]b]` as a power, where
    physics.sty:290 fences it (pdflatex "exp[[a]b](y)"); base read no power there, by accident of its first-`]` reading,
    so the paired reading of PHYSOPTNEST (OD #1265) made it a regression; 1
  - ITEMLABELPERF — [perf] a speculative label copy (OD #1250) costs ~215k instructions (+6.69 % on 2000
    `\item[\textbf{…}]`; real papers +0.05-0.09 %); profile first (`kit/perf_profile.sh`, symbolized build). Candidates:
    `save_diagnostic_gates`' clone of the report maps (`common/error.rs` ~543), one speculative run per `\lx@tags` (not
    for description); the journal levers (state.rs ~6981-6988, ~1176-1181) are bounded small; 3
  - MSCOUNTLATEX — [binding] plain's `\mscount` is defined in LaTeX mode (KPE #1413), so a raw pst-node.tex (pst-circ)
    `\psspan` loops to Fatal:TooManyErrors; pdflatex 0 `!`; RED repros `psspan_raw_pst_node_tex_loops_red`,
    `mscount_undefined_in_latex_red`; 2
  - DEBUGLOOPOOM — [perf] at `-v -v` a long plain loop (~730M tokens or more) ends in `Fatal:oom:alloc_failed` (a 6.5 GB
    allocation) where the default verbosity converts it in 91 MB: something accumulates per token or per progress step
    at Debug level; base the same (a plain-TeX `\loop` of 9.5M iterations, ~114 tokens each, at `-v -v`); 1
  - ACKSNAME — [binding] a binding fixes the acknowledgements `name` (rendered as a heading,
    LaTeXML-structure-xhtml.xsl:174-183) where the class has its own: acmart `{acks}` gets "Acknowledgements"
    (`\acknowledgmentsname`, as Perl acmart.cls.ltxml:158) where acmart.cls:3570-3573 prints `\acksname`,
    "Acknowledgments" (and acmart's French/German/Spanish captions); revtex4_support_sty.rs:315 (Perl
    revtex4_support.sty.ltxml:105) defines `\acknowledgmentsname` "Acknowledgements" over revtex4-2.cls:7505's
    "Acknowledgments" (revtex4-1.cls:7484, revtex4.cls:5950 alike), and under `[prl]` (aps4-2.rtx:570
    `\@booleanfalse\acknowledgments@sw`) pdflatex prints no heading while ours still writes the `name` (review probe:
    pdflatex 0 `!`, "Body. Text one. Text two."). Take the name from the class's macro, none where the class prints
    none. aa_support_sty.rs:184 and jheppub_sty.rs:67 (Perl the same) also fix "Acknowledgements"; aa.cls and
    jheppub.sty are not in TL 2025, unchecked. Witness 2402.11895 (guard repro `acks_end_after_section_star_warns`,
    pdftotext "Acknowledgments") (headings); 2
  - CAPCOLORSPLIT — [digestion] a coloured box the Home route empties:
    `\colorbox{yellow}{\begin{minipage}{5cm}\caption{Cap.}\label{t1}\begin{tabular}{c}cell\end{tabular}\par
    \noindent Note text.\end{minipage}}` in a table (pdflatex 0 `!`, one yellow 5 cm rectangle) gives on CAPINBLOCK
    0 Errors and the colour split per moved element — a full-width yellow caption, a yellow table over its cell only, a
    yellow note, unpainted gaps, an empty first panel — and the List of Tables entry painted too (`backgroundcolor` on
    the toccaption; LaTeXML.css:936-938, :998); MAINDEC09d keeps Perl's verdict (3 Errors, one painted minipage). A
    regression for the `\noindent` shape (the twin without it does the same on MAINDEC09d); adjustbox `bgcolor=` alike.
    The decline's paint test reads `backgroundcolor` on the elements up the climb, but `\colorbox`'s colour is merged
    from the font after the decision. Fix: decline also when the box's material carries a background colour (read from
    the box's font), or carry one colour region to the float; 3
  - ECRCDOCHEADCOPY — [binding] with a shipped ecrc.sty copy, `\dochead`'s line above the title is lost with
    `Warning:frontmatter:unclaimed_store` (2001.11110, 2002.05395, 1704.05362: "XXVIIth International Conference …");
    without one the binding keeps it as a `pubnote role=type`. Joins DG's binding-vs-copy design item; 1
  - ECRCFURNITURE — [frontmatter] under the ecrc binding the page-head words (`\journalname`, `\runauth`, `\jid`,
    `\jnltitlelogo`) leave with no count (1404.3714: 23 words, 1408.5384: 17, 2003.04565: 16), where the copy path
    counts them (`unclaimed_store`): one Warning per store, as the copy path's, or the page-furniture element; 1
  - TABLEFOOTNOTEXIFTHEN — [binding] (a Fatal new since IFSTUBRUNOFF) our tablefootnote binding loads no xifthen
    (tablefootnote.sty:52 `\RequirePackage{xifthen}`); 2509.20986's recovered text errs on it (101 Errors, the
    TooManyErrors Fatal, once IFSTUBRUNOFF keeps the text); pdflatex 0 `!`; 1
  - AMSTHMCOPYQED — [binding] a raw class routed to the amsthm binding by its code (OD #1279) loses its own end mark:
    the binding loads first, so the class's `\newcommand{\qedsymbol}` (asl.cls:5200 `\mbox{$\dashv$}`: 0705.0395's 27
    proofs end in ⊣ in the PDF and in the previous main, ∎ now) and `\providecommand{\qedsymbol}{QED}` (icmart,
    math0512035; ap-jnmp, 1209.0223) leave the binding's ∎ (likewise amsthm's own □ in nyjm, 1410.0062's 10 proofs,
    and univzil, math0511496); the same for the copy's `\proofname`, `\openbox`, `\qed` (`Info:ignore`). The charter
    does not admit the copy's names yet: FIDELITY_CHARTER §5 says "A copy may supply only the **text names its binding
    declares** … and only a standard-class derivative (OD #731 rule 13) or a copy routed to a binding by its
    `\Provides` line (rule 14, 1402.7103)"; a signature-routed class is neither. Fix shape, if admitted: the amsthm
    binding declares `\qedsymbol` a text name (`state::declare_copy_text_names`; `\proofname` is a kernel one already)
    and a signature-routed class reads as a routed copy (`reading_a_routed_copy`), its `\qedsymbol` body passing
    `text_body_refusal` (not probed); guards `copy_proof_is_the_bindings` and
    `perfect_kernel_batchamsthmembed::class_copy_inlining_amsthm_defines_proof` then move from ∎ to "QED"; RED
    `perfect_kernel_batchamsthmmarkup::copy_qedsymbol_is_the_copys_red`, repro
    `class-bindings/amsthm_inlined/copy_qedsymbol_is_the_copys.tex`; 1
  - HEPUNITSV1 — [binding] `\usepackage{hepunits}` written for hepunits 1.x loses every unit: TL 2025's hepunits 2.0.0
    (2020/04/10) loads siunitx (:33) and declares its units with `\DeclareSIUnit`, free-standing only under its
    `freestanding` option (:25, :37-39; the prefixed lengths, times and rates under `sicmds`), so siunitx 3.4.14 makes
    each free unit `\protected` and `\ERROR` at `\begin{document}` (siunitx.sty:8369-8378; ours `siunitx_sty.rs`
    `six_command_create`): `$m=125\,\GeV$` prints "m=125", a text unit an `<ERROR>`, one in math `\ERROR` in `tex=`. TL
    2025 pdflatex errs too (17 `!` on the probe); hepunits 1.1.1 (2007/09/27: amsmath, xspace, SIunits at :81-83, each
    unit SIunits' `\addunit` :18, :88-172) prints "125 GeV". `hepunits_sty.rs` is siunitx plus the raw TL file (Perl
    hepunits.sty.ltxml the same; assumed to lose the units silently, KPE #1181, not run). 166 run-423 papers (of the 394
    in the `\ERROR` cluster; 164 dated 2009-2020); witnesses 1104.2893 (31 `<ERROR>`), 1111.2437 (26), 1808.02634 (24),
    1012.5966, 1510.07658, each 0 Errors with the 1.1.1 copy beside it (shipped in 1908.02179, 1202.1391). Fix, two
    routes: (a) without a version-2 option define 1.1.1's commands over `siunits_sty.rs`, still loading siunitx
    (simulated: 5 of 5 clean); (b) version 2 with `freestanding` and `sicmds` forced plus the 1.x-only names
    (`\lumiunits`, `\invcmsqpersec`), where SIunits' `\unit{5}{\GeV}` meets siunitx's one-argument `\unit`. Guards:
    `[noprefixcmds]` leaves `\mm`, `\ns`, `\GeV` undefined as 1.1.1 does (:89, :121, :149), `\eV` defined;
    `[freestanding]` and `\SI{5}{\GeV}` unchanged; a paper's own `\newcommand{\GeV}` errs "already defined" and
    `\providecommand` keeps the package's; 3
  - MAINNOBEGIN — [io] main-file detection picks a `\documentclass` file with no `\begin{document}` while the real
    main sits beside it: `Fatal:Document:Malformed`, 39 bytes of XML. main_tex.rs scores a file 3.0 and stops at its
    first `\documentclass` (:165), so a preamble file with its own `\documentclass` ties with the main, the main's
    later `\input{preamble}` is never a veto, and `drivers` (:174, the files with `\begin{document}`) never holds a
    file that named `\documentclass` first; the tie falls to the `.bbl` filter (:319), the pdf marker, common names and
    the alphabet (the driver veto at :246, 1402.3465, 2503.12837, covers only a class-less driver). Witnesses, picked →
    real: 1710.02427 top-apj.tex → w49b_cloudy.tex, 2501.05096 mac.tex → recreationalweb.tex, 1409.3401
    Header_eng.tex → relative-case-arxiv.tex, 1907.13413 Preamble.tex → Yousef201XCV-I.tex, 1501.01918
    ArticleSettingsEngl.tex → Ehrenfeucht.tex, 1310.8238 abstract.tex → note2575.tex, 2407.16897
    EGauthorGuidelines-eurovis24-full.tex → template.tex (7 of run 423's 42 no-root Fatals; the real main named:
    1710.02427 0 Errors and 8,513 words, 2501.05096 166,019, 1409.3401 18,994, 1907.13413 23,101). Perl assumed the
    same (Pack.pm's scan stops at `\documentclass` too; not re-read). Fix: among the top-score candidates, after the
    `.bbl` filter, when one has an uncommented `\begin{document}` drop those with none (an OD entry beside OD #132).
    Must stay: no candidate with `\begin{document}` (2506.15424, math0507272, alg-geom9606013), a `00README` entry,
    math0202133 (ConTeXt's m-pictex inlined; e-TeX ends the file at its `\endinput`); guards beside
    `driver_vetoes_the_preamble_it_inputs`; 1
  - UTF8XUCS — [binding] `\usepackage[utf8x]{inputenc}` loads no ucs: `\PrerenderUnicode{éÉ}`,
    `\PreloadUnicodePage{4}` and `\SetUnicodeOption{autogenerated}` err and print their argument as text, and
    `\unichar{8364}` its digits; with `\usepackage{ucs}` added the document is clean (ucs_sty.rs:56 binds
    `\PrerenderUnicode` as a no-op). The `utf8x` `.def` entry dispatches to utf8.def's loader
    (latexml_package/src/lib.rs:721-723, after Perl's utf8x.def.ltxml, "a copy of utf8.def.ltxml for now": shared),
    where utf8x.def:62 `\ifx\@nodocument\relax\else\AtEndOfPackage{\RequirePackage{ucs}}\fi` loads ucs; TL 2025
    pdflatex reads no ucs.sty on the probe and errs 4 times (why the hook no longer fires is not rooted). 89 run-423
    papers (`\PrerenderUnicode` undefined); witnesses 0706.2600, 0908.2125, 1305.0499 (a shared template; the paper's
    only Error). Fix: the utf8x route requires the ucs binding at the end of inputenc and defines `\unichar`
    (utf8x.def's own, € for 8364) if ucs does not; a KPE entry. Guards: `[utf8]` loads no ucs; `\usepackage{ucs}`
    first unchanged; 1
  - NOROOTREST — [expansion] run 423's "no root element" Fatals (empty output) whose main file is right: 18 papers by
    the advisor's count (run 423: 42) once MAINNOBEGIN's 7 are out. Most have `\begin{document}` in the picked main and
    an argument reader that runs to the file's end before it (hep-th9305103, 2611.28383 …); three archives hold no
    complete document; math0202133 ends itself under e-TeX. Classify, then salvage what the reader swallowed; mechanism
    not rooted, the tag provisional; 3
  - PARAMSPECFATAL — [expansion] a definition whose parameters are "not in order" stops the conversion with a Fatal,
    where TeX reports "Parameters must be numbered consecutively" and goes on (tex.web §476): 11 run-423 papers;
    2412.11450 (`\in@@`, after a missing `\@lbibitem` argument: root that first), quant-ph0310101 (`\next`),
    1711.06297 still Fatal; 2009.05456, 2102.06311 now Errors only; 3
  - PARSEINTFATAL — [expansion] 2207.03859 ends in `Fatal:Document:Generic(ParseIntError { kind: InvalidDigit })` with
    0 Errors (2 run-423 papers; 2106.15921 clean now): a `ParseIntError` turned into a Document Fatal
    (error.rs:1738; gullet.rs:5361-5374 recovers one such site); not rooted, the tag provisional; 1
  - ADDCHILDNULL — [schema] 2401.10137 (1 run-423 paper) ends in a Fatal `add_child encountered NULL pointer` after
    `<ltx:note> isn't allowed in <#BrokenNode>`; not rooted, the tag provisional; 1
  - BABELFONT — [binding] `\babelfont` raises babel's "only in LuaLaTeX and XeLaTeX" Error (babel.sty:2165, v25.15,
    `\providecommand\babelfont{\bbl@error{only-lua-xe}{}{}{}}`; the real one is in the LuaTeX/XeTeX branch and we
    identify as pdfTeX) and prints its arguments as body text: `\babelfont[punjabi]{rm}[Scale=1.1]{TeX Gyre Termes}`
    starts the body "[punjabi]rm[Scale=1.1]TeX Gyre Termes" (lualatex 0 `!`; Perl 2 Errors and the same text). 110
    run-423 papers, every one numbered 2512 or later (growing); witnesses 2607.24782, 2607.19201, 2605.26114,
    2603.27356, 2608.28924, 2606.05678, 2607.23442, 2606.04964, 2609.10758, 2610.31821, 2605.08600, 2604.22517 (the
    babel Error each one's only Error). Fix: after the raw load `\babelfont[langs]{family}[features]{font}` reads its
    four arguments and does nothing, as `fontspec_sty.rs` treats `\setmainfont` (simulated: 0 Errors on all 12, 1-38
    stray words gone); OD and KPE entries; `\babelprehyphenation`, `\babelposthyphenation` (babel.sty:2166) and
    `\babeladjust{bidi…}` (:3949) not probed; 1
  - LOOP423 — [expansion] run 423's loop Fatals keep an empty document: `Timeout:PushbackLimit` (228 papers; 16 of 23
    sampled still Fatal with a 39-byte document on the 2026-12-10 binary) and `Timeout:Recursion` (106; 6 of 8).
    Sub-clusters: pgfplots "nested axis environments" then the limit (1709.04302, 2410.06382, 2211.11156); a loop right
    at `\begin{document}` (quant-ph0211014, gr-qc0309110, 2611.18145, 2508.18788); amsart/amsbook with a Frontmatter key
    `scheme` (1704.02889, 1910.11719); 2610.37668 digests the whole paper and its `.bbl` before the limit fires in its
    appendix and keeps nothing (R35.A, settled 2026-11-26: a resource Fatal keeps nothing; the 2605.25400 hazard, the
    build re-entering the loop). Mixed mechanisms: cluster and root each first; see G1 for run 329's PushbackLimit
    residuals; 3
  - ACLSAMEAUTHOR — [binding] two works of one author in one aclap/colacl/fullname `\cite`: cmp-lg9704011's
    `\cite{BrillSimpleRule,BrillAdvances,BrillCLArticle}` prints "(Brill, 1992; 1994; 1995)", where aclap.sty:146-151
    prints each label whole, "(Brill, 1992; Brill, 1994; Brill, 1995)" (synthetic `\cite{Beaven:a,Beaven:b}`: pdflatex
    "(Beaven, 1992a; Beaven, 1992b)", ours "(Beaven, 1992a; b)"); the post-processor folds same-author years for every
    show naming authors and a year (`crossref.rs` `checkdups`, Perl CrossRef.pm:563), natbib's compression, which no
    `show` can switch off; two fixes: a bibref attribute (schema + post) saying "no folding", or binding-only, one
    `bibref` per key inside the parentheses joined by "; " with the note after the last (`checkdups` folds only within
    one `bibref`); 3
  - FORESTNARGS — [binding] a forest style with `n args` that appends its own children (`SB/.style n
    args={2}{content=$\frac{#1}{#2}$, if={#1>0}{append={[,SB={0}{#2}]}}{}}` then `[,SB={1}{2}]`) gives one empty
    `ltx_forest_node` and no Warning; pdflatex 0 `!`, nodes 1/2 and 0/2. Rust-only (the forest binding; Perl has none:
    `{forest}` is undefined there and its source leaks as text, 5 errors); a silent loss with a corpus witness:
    1605.07330 Fig. 1 (the Farey tree), seen once ARABTEXBEGIN let its forest environment run; under the forest
    full-support row of OPEN_ROWS.md; 3
  - VERBSTYTAB — [binding] with `\usepackage{verbatim}`, a tab inside `verbatim` prints as Ψ (OT1 slot 9) where pdflatex
    prints a space; with or without arabtex, base and head; Perl prints Ψ too (0 errors), and KPE #165 fixed only the
    kernel's verbatim. Wrong visible content with a corpus witness: 1605.07330 (its Maple appendix); 1
  - UTF8SLICEAUDIT — [frontmatter] (crash carve-out: a possible panic) a read-only audit of the `str` slices at a
    constant byte index (`&s[..4]`, `&s[1..]`; about 125 sites outside tests) for a multi-byte character at that index:
    the FINDFILEUTF8 sweep cleared every slice at another string's `len()` and every `split_at` (a prefix of the same
    string, or ASCII counted in bytes), not these. Audited safe (FINDFILEUTF8 review, behind an ASCII `starts_with` or a
    token slice): make_index.rs:1392, crossref.rs:1331/1341, make_bibliography.rs:4452, relocate.rs:875,
    email_block_calls.rs:754, title_code.rs:203, graphics.rs:2989. `speaks_for_after_notes` (collaborations.rs:236)
    slices `text` at a prefix of its full `to_lowercase()`, safe only because no `SPEAKS_FOR` phrase holds a `k` (U+212A
    KELVIN SIGN lowercases to ASCII `k`). Tagged `[frontmatter]`: the one fragile site found is the frontmatter
    reader's, over author-written names and affiliations; reach unmeasured; 1
  - PSFILEHSIZECLIP — [binding] a `psfile=` special's `hsize`/`vsize` become a scaling `width`/`height` (Perl
    TeX_FileIO.pool.ltxml:225-232; tex_file_io.rs `\lx@special@graphics`), where dvips's `@hsize`/`@vsize` set a clip
    window of that many bp, placed before the offset (special.pro `/@hsize{/hs X/CLIP 1 N}`), and leave the figure's
    scale alone. astro-ph0112082 (all 35 figures `hscale=20 vscale=20 hoffset=-20 voffset=50 hsize=500 vsize=800
    psfile="…"`, shown since PSFILELAST, none before) gets every figure stretched to 500×800 bp (1:1.6), where dvips
    draws NGC1184.ps (a square box) whole at about 79 bp; Perl makes the same mapping
    (`xscale=0.2,yscale=0.2,width=500,height=800`) but never shows these figures (it misses a last `psfile=`); also
    hep-lat9206011 (`hsize=#1 vsize=#1` in `\psfigure`). Reach 2 of the 197 popPSFILELAST papers with a `psfile=`
    special, about 270 on arXiv at the census rate. Fix shape: `hsize`/`vsize` make no `width`/`height` (the figure at
    its scale), the window a graphicx clip when it cuts ink; a unit is not dvips's (`hsize=3in` is `3 @hsize`; kept
    `width=3in` as Perl copies it); 3
  - QBEZENDEXP — [diagnostics] regression from QBEZIERSEP (OD #1285): a `\qbezier` missing its third pair whose
    environment ends by expansion is crossed by the unexpanded gap scan, as TeX's is, and the text before the next `(`
    goes with it, as in TeX; but the picture left open is then only ENDDOCOPENENV's Warning, so the Error count drops
    where TeX errs. `\newcommand\ep{\end{picture}}`, `A \begin{picture}(40,20) \qbezier(0,0)(20,10) \ep\ B. (3,4)
    C.`: pdflatex 3 `!`, prints "A"; base 1 Error, text kept; head 0 Errors and 1 Warning, "B." lost, "C." inside the
    picture (REV_QBEZIERSEP r1 c04). `\newenvironment{mypic}{\picture(40,20)}{\endpicture}`, `\mypic …
    \qbezier(0,0)(20,10) \endmypic\ B. (3,4) C.`: pdflatex 2 `!`, base 3 Errors, head 0 Errors (r2 e05). Fix route:
    ENDDOCOPENENV's Error (an unexpanded scan cannot see the end). Synthetic; 2
  - AASREPLACED — [binding] aastex6*'s edit commands print deleted text: aas_support_sty.rs:86-89 gives `\added`,
    `\replaced`, `\deleted` and `\explain` each `#1`, so `\replaced{old}{new}` prints the old text and then a `{new}`
    group, and `\deleted{x}` prints x, where the class's non-tracking branch (aastex63.cls:5859-6052; `\iftrack` is
    false unless the class option `trackchanges`, :253-254) gives `\added[]{}` its #2, `\deleted` nothing,
    `\replaced[]{}{}` its #3 and `\explain` nothing. Repro scratch_rcNOALIGN/probe2/s1.tex (the paper's aastex63.cls
    beside it): pdflatex 0 `!`, "Text NEWWORD here; ADDWORD and ." and table rows 5/6, 7/8, 9/10; ours 6 Errors
    ("Missing } inserted" at stomach.rs:5104 in the deluxetable, then `\noalign cannot be used here`) and "Text
    OLDWORDNEWWORD here; ADDWORD and DELWORD."; Perl (aas_support.sty.ltxml:52-54: one argument, empty) 6 Errors, "Text
    NEWWORD here;  and ." (ADDWORD lost: a KNOWN_PERL_ERRORS entry with the fix). Source scan: at least 10 of the
    census's 421 aastex6* papers write `\replaced` or `\deleted` (1805.08820, 1902.02820, 2104.11118, 2110.00013,
    2406.14466); 2301.07039 (8 Errors, one of run 423's `\noalign` residuals; RC_NOALIGNREST). aastex 7 errs and stops
    on them (aastex701.cls:12519-12527): not this fix. Keep
    `perfect_kernel_batch68a::{aastex63x_table_and_edit_commands, aastex5_newer_commands_yield}` and
    `80_complex::aastex631_deluxetable_test`; 1
  - XYMEASURE — [binding] xymatrix's `@!` options (`@!0`, `@!`, `@!R`, `@!C`) are ignored by our `\xymatrix@measureit`
    (xylatexml_tex.rs:1374-1414, as Perl's xylatexml.tex.ltxml:1068-1090), which writes `\Hrow@N`, `\Wcol@N`,
    `\H@max`, `\W@max` and `\HW@max` past the hooks the `@!` parser rebinds (xymatrix.tex:236-254, :399-411), so
    `\R@=\xy@cotabs@@\dimen@` (xymatrix.tex:201) overflows: "Dimension too large" in 0711.3845 (4 Errors, pdflatex 0
    `!`; repro scratch_rcQCIRCUIT/r4/w6.tex, shrunk from it) and 0809.2627. 15 papers of run 423's "Dimension too
    large" cluster of 286 (197 with Errors and the 89 TooManyErrors papers that CorTeX's Error report omits;
    RC_QCIRCUITDIMEN, ADV_NEXTBATCH16 §4), which splits into XYMEASURE, QCIRCLEGACY, XYWIDECOL, PGFDIMEN and
    PICTEXDIMEN. Fix in #1310; close this row at the fold after it merges; 1
  - XYWIDECOL — [alignment] xymatrix without `@!` errs "Dimension too large" where pdflatex is clean: our `\Wcol@N`
    column widths pass 327.68pt where TeX's stay below, so xy's ×100 cotangent step overflows; the
    `APPROXIMATED_MEASURE` downgrade (latexml_core/src/common/error.rs:396-415) does not reach widths that enter xy
    through `\Wcol@N` (0810.1785, wide `\underset` entries; 1007.4105, `\young`; 0704.0778). 72 papers of the 286-paper
    cluster (RC_QCIRCUITDIMEN), 7 ending in `Fatal:TooManyErrors` (1103.1294, 1104.3607, 1307.0064, 1312.7155,
    1503.05496, 1507.03634, 2111.02490; pdflatex not run on them), so crash class; not rooted, the tag provisional.
    Next: compare `\Wcol@N` with TeX's `\wd` per entry; 3
  - PGFDIMEN — [expansion] TikZ/pgf/pgfplots papers err "Dimension too large" where pdflatex has none: 1506.02515 (a
    pgfplots axis), 1608.00293 (tikz-dependency `\depedge`), 0801.4037 (decorations.shapes). 70 papers of the 286-paper
    cluster (RC_QCIRCUITDIMEN), 5 ending in `Fatal:TooManyErrors` (2008.04356, 2112.06692, 2401.12327, 2602.19673,
    2604.14869; pdflatex not run on them), so crash class; not rooted, several mechanisms (one probe per witness), the
    tag provisional; 3
  - PICTEXDIMEN — [expansion] PiCTeX and other papers of the 286-paper "Dimension too large" cluster (RC_QCIRCUITDIMEN):
    16 papers (1306.1593, 1404.7265; math-ph0303049 ends in `Fatal:TooManyErrors`, so crash class), and one modern
    qcircuit inside tikzcd (2203.10018); not rooted, the tag provisional; 3
  - NEWMINTEDREPEATBEGIN — [binding] regression from #1309 (ENVTRK2): a `%`-ended `\begin{pythoncode}` line whose next
    line repeats `\begin{pythoncode}` drops that code line (main before #1309 kept it): the content-first override of
    fvextra's `\FVExtraReadOArgBeforeVEnv@iii` (fvextra_sty.rs ~:101-105) tells the `\begin` line from the first body
    line by matching `\begin{<env>}` in the raw line. Synthetic. Fix shape: NEWMINTEDBEGINPOS's (the mouth's line number
    recorded in `@i`, compared in `@iii`); 1
  - ARABTEXSETCODE — [expansion] `\begin{arabtext}\\ \setcode{utf8} \begin{center}\textbf{\large …}` (2312.08032
    document.tex:486-489) cascades into 1,001 errors (530 from `\unp@ck@token`, awrite.sty: 265 `unexpected:}` and 265
    `unexpected:\par`; 471 from `\kill@space`: 235 `expected:Match` and 236 `unexpected:\else`) and the TooManyErrors
    Fatal, keeping 2,398 words; the same on base and head. pdflatex errs 9 times (8 "Loading a class or package in a
    group", 1 "Illegal arabic command: \propagate@doendpe" at the `\end{center}` inside `arabtext`, document.tex:490)
    and writes the whole PDF. arabtex is loaded raw (no binding in Perl or Rust). v0.8.1 as crash class (a TooManyErrors
    Fatal with a corpus witness, as G1), so a fix aims at the Fatal, not at 0 Errors. Reach not measured; 3
  - TOKENLOCFEAT — the `token-locators` feature fails to build when enabled through latexml_package or latexml_contrib:
    `T_CS!` (latexml_core/src/token.rs:720) has `#[cfg(feature = "token-locators")]` inside `macro_rules`, which
    evaluates in the calling crate, and package's `token-locators = ["latexml_core/token-locators"]` turns on core's
    field without engine's feature: `missing field loc` (setup_binding_language.rs:1064). It blocks cargo-semver-checks
    on package and contrib (REV_RELPREP081 P1), which decides the crate versions at a release ("Where it stands" above,
    SYNC_STATUS.md:64-66), so v0.8.1. Fix: forward `latexml_engine/token-locators` from every crate's feature, or make
    the macro feature-independent; row TOKLOCLINT adds the CI check; 1
  - CRATESTABLE — (a release step; REV_RELPREP081 P2) the publish table of
    docs/release/CRATES_IO_PUBLISH.md:27-36 still lists the 0.8.0 line: refresh it at the 0.8.1 promotion with the new
    sibling versions; 1
  - SETMINTEDIGNORED — [binding] `\setminted[<lexer>]{<opts>}` is a no-op (`minted_sty.rs`
    `def_macro_noop("\\setminted[]{}")`), so its keys never reach a listing: 2104.01661's
    `\setminted{escapeinside=||}` leaves `|$\label{line:…}$|` printed as code and three `\ref`s dangling (pdflatex:
    the labels set). Fix shape: `\setminted` stores its keys (per lexer, or for all) and `minted_lst_keys` puts them
    before a listing's own options, as minted.sty's option levels do; 1
  - MINTEDTTFONT — [binding] a minted listing is typeset in the listings default (roman) font with its curly quotes,
    where minted's fancyvrb uses typewriter (`fontfamily=tt`) and straight quotes (fvextra.sty:2239
    `curlyquotes=false`): in any encoding `x = 'a'` and `` z = `q' `` print `x = ’a’` and `z = ‘q’` (pdflatex `[draft]`
    straight `'` and `` ` ``), and under OT1 a code `"` prints as ” too (`print("a b")`: ours `”a b”`) — every
    single-quoted string in a minted Python listing. Pre-existing (MAIN1210 the same). Fix shape:
    `basicstyle=\ttfamily,upquote=true` in `MINTED_LST_RESET` (minted_sty.rs; the listings binding honours `upquote`,
    listings_sty.rs:23-55), re-pinning the minted guards' font attributes. Witnesses: 2105.06361 (14 `’` in its
    minted listings), 2401.13034 (12 `”` for a code `"`), 2405.21060 (2 `’`); 2
---

## v0.8.2 worklist — ranked, untouched until v0.8.1 ships (DG 2026-11-28)

The row R items outside v0.8.1's budget (≈ 500 points when it was split, D-30; at most 1,000 since 2026-12-11), in row R's order: every item that is not a regression, a
silent loss, a user-reported issue, an ar5iv open issue or a security, crash, performance or infrastructure item, after
row R's first 37 such items (through QA47R). Counted like row R (counts are computed by `kit/rowcount.py` outside the repository and never kept here (DG 2026-12-04)); it becomes row R when
v0.8.1 ships. A new finding of those classes, or an approach-breaker, joins v0.8.1; any other lands here.

  - QA61 — Unknown classes' title-page stores as frontmatter items — DG 2026-11-15: **D1, a labelled pubnote** (`<ltx:pubnote name="Course: ">MATH 410</ltx:pubnote>`, the centred body line removed; title/author stores under other names kept out of pubnotes — SelfArx `\PaperTitle`, smj, Epigenetics, ametsocV6.1 `\authors`; glued labels, fundam's DOI before `\publyear`, 2006.07415; HTML visibility through PNOTEA's titleless head block, #881); the batch in flight (study `agent_reports/report_QA61D.md`, 58 of 2,929 raw-class papers, ≈5.4k arXiv); 3
  - QA76 — the upstream-issues survey's post-merge rows (done 2026-11-14: `agent_reports/report_QA76.tsv`, repros `scratch_QA76/min/`; 314 open, 60 run: 45 fixed in oxide (7 only under raw loading), 12 same as Perl, 1 oxide-worse; #2263 llncs keywords and #711 apacite `\fullcite` are QA76A, PR #871 merged): upstream #2714 `\ExplSyntaxOn` across `\begin{document}` — sect02.rs:356-368 forces `\ExplSyntaxOff` at `\begin{document}` where latex.ltx:18364-18378 restores per file (E=7 vs Perl/pdflatex 0; 0 of 442 census users; RED `m2714a.tex`); #2417 listings `morestring=[b]` `\lstinline!B!` prints "BB" (invented, ≤12k); #2674 thmtools `sharenumber=`+`numberlike=` (≈230); #2084 combelow raw (≈1k); #2371 siunitx `\micro` invisible times (cosmetic); #2096 amsart `\thanks` → acknowledgements (markup); #1763 block content in `\marginpar`; 3
  - NETGUARD — the 98c title-note guard `a_title_note_register_only_the_class_abstract_prints_is_a_note` and its
    two siblings were deleted in DEL1 (`08d96cc7604`): the repro
    `net_title_note_register_printed_only_by_the_class_abstract_is_a_note.tex` is unguarded and its header's 1 Warning
    is 0 on int; OD #953's Guards paragraph still names the deleted tests. Re-guard it (or re-state the header) and fix
    the OD list (SR4 root-causer 2026-11-26); 1
  - QA20 — Open/close vertical bars (VERTBAR read as MIDBAR): a math RED row (math parked); 1
  - QA26R — QA26's residuals (#854; QAB8): `\addvspace` is a no-op (`paragraph-mode/addvspace_between_paragraphs_takes_the_larger_red`); two `\vspace`s in a paragraph end it at the first (`paragraph-mode/two_vspaces_in_a_paragraph_stay_in_it_red`); a mid-paragraph `\vspace` splits the paragraph where TeX keeps one (Perl too; ~2 % of papers; its own mechanism); 3
  - QA27 — Lengths in em of the parent: the gradual migration after the sizing CSS; 3
  - QA28 — BM's question on our animation-frame / RDFa example clarified; 1
  - QA32 — Semantic SVG drawings: tikz-cd and xymatrix nodes and connectors labelled; 5
  - QA37 — Side-by-side figures (C1): BM's sibling figures vs ruling 57g (DG: deferred, "requires care"); 3
  - QA44 — Thin the remaining bindings family by family (raw package + semantic overrides); 5
  - QA48 — LaTeXML's own hooks onto LaTeX3 hooks (after QA47B); 5
  - QA51 — Macro faces: the `\meaning` census (sized: 241 macros read as primitives, 276 other bodies); 3
  - QA52 — Our reply to BM's "What do you think?" on macro faces; 1
  - QA53 — Macro faces in the definers, subsystem by subsystem, an A/B each, proposed upstream; 5
  - QA57 — Horizon: one binding language for Perl, compiled Rust and rhai; 1
  - QA63 — XeTeX / LuaTeX emulation modules by the intended engine; 5
  - QA66 — Each Error's site marked in the output (`ltx:ERROR`), designed with BM; 3
  - QA73 — `ELIDEOP` renamed to an elision role, together with Perl; 1
  - QA77 — A Rust bst-driven BibTeX keeping each field's meaning (JATS, RDFa); 5
  - QA79 — LaTeXML 0.9 as the reference on its release: oracle re-baselined, parity re-run; 3
  - QA81 — A latexml-oxide home page (Sammy in the logo); 3
  - QA86 — A principled organization shared by both implementations, proposed to BM; 3
  - QA88 — Horizon: fully idiomatic Rust, the parity ties broken (DG's call); 1
  - P6TA — the token address readers (`line_addresses` at affiliations.rs:120/558/603, `run_in_author_order`, kind.rs's `prints_addresses_only` / `line_addresses`) onto the reading: give the emitter's per-item events to `\lx@frontmatter@itemkinded` (P6f's open item); 3
  - P6E2G — a guard row for P6e2's note path (Wiley `\corres{…\email{…}}` after two names: a raw `ltx:note` holding `\email`; 8 corpus witnesses, no synthetic row; revP6e2 finding 2); 1
  - GRPA — an unmarked name inside a mark-led row takes its group's affiliation by the declared convention (1405.2400; revMLN1, the charter's step 3); 1
  - CSSPORT — The ar5iv-css port: PR #54 merged 2026-11-05; the mirror of latexml-oxide's later `LaTeXML.css` fixes in ar5iv-css #55, #56 (#841's aligned columns), #57 (#844's verbatim, display runs, ORCID), open; 3
  - MHCHEM-BM — the mhchem binding (stage 1 merged as #850, DG's tentative A0 markup) awaits Bruce Miller's feedback and refinements; stage 2 (MHCHEM4): arrows, `+` between species, bonds, amounts, the charge's meaning, MathML intent annotations on the presentation branches (DG 2026-11-14); a braced `{\mathop…}` typed as Op; signs in script style keep Core's Bin/Rel/Punct space (MSPC's `script_style_rel_has_no_thick_space_red`); 3
  - G — Run 336's open residuals (the arXiv success-rate task); 5
  - A2 — Fidelity audit round 2: the title-`\cite` tooltip (12); 1
  - A3 — arXiv html_feedback classes (HF1-HF15); 3
  - A4 — The full arXiv fidelity audit (user 2026-10-10: last); 5
  - AT — AutoTeX emulation (the main file, supplements); 5
  - TLY — A target TeX Live year per conversion (with QA05: the kernel-version switch and `\@ifundefined` per year,
    QA05/QA06). Legacy-TL witnesses, where TL 2025 pdflatex fails at the same first error: 1303.3255 (ar5iv #183;
    scrbase "\CurrentOption loop detected", puclassicthesis.cls:99), 1404.3143 (ar5iv #597; icmart.cls:1282-1285 patches
    `\[` by matching a `$`); also row SCICITEREF (2209.13209); 5
  - KC — Kernel capability program K20-K23, C3/C6/C7; 5
  - MS — TeX's math-group recovery, items (1)-(5); 3
  - BD — A `\DeclareBoldMathCommand` delimiter after `\left` (1205.4484, RED); Reach (census 2026-11-24): 3/30k ≈ 279 papers; 3
  - D1 — Rulings pending: `\obeylines` `^^M`, `{framed}` items, biblatex anchors, R7 port-or-drop; 1
  - SHIT — `\shortintertext` reverts as `\intertext` (mathtools `\let`; the macro-face design); 1
  - PSFR — psfrag replacements rendered into the figure (after PSF1's Warning); 5
  - P4bQ2 — `${\mathrm ^{1}}$` marks (erroneous TeX; pdflatex 4 `!` prints the 1): our recovery prints no superscript, so the API Cut finds no requested entry (RED `api_cut_erroneous_mathrm_marks_red`; cond-mat0206329) (P4b2); 1
  - DTLR — DTL1d's REDs: `\multiply` overflow keeps the register (`multiply_overflow_keeps_the_register_red`), pgfmath function results clamped silently (`pgfmath_function_overflow_clamped_silently_red`), acmart loads setspace outside `manuscript` (`acmart_setspace_only_in_manuscript_red`, 2409.07148; Perl the same) (DTL1d); 3
  - STRM2 — streamed-vs-eager differences under a forced switch (pre-existing; STRM): ids order (1705.02293, 2507.13358), whitespace (1005.3879, 2206.03430), footnote split (2010.06608), `toc` inlist (1907.01464), `\quad` reversion (2509.09797); and unforced: 2308.04512 streams under the production `--max-memory=8192` (PDFCMP 2026-11-15: RSS 2.09 → 0.97 GB, CPU 28.1 → 24.4 s) and its HTML differs from the eager run in 186 lines (proof ids S2.SS7.2 → S2.SS7.1, footnote class `ltx_role_footnotemark`, +26 W/E lines); the eager→streaming switch rate in production to measure; `finalize_context_font` DRY with `finalize_rec` (revSTRM); 5
  - FNRR — the rehearsal reads a printing definition's later use (the true signal behind FNR1's gate; `author_note_macro_resets_an_existing_counter_red`; the replay writes a note from a printing call's expansion with its markup: 2604.20516) (FNR1, FNR1c); 3
  - IEMP — a minipage's optional argument leaks into IEEEtran affiliations ("t].44", 1901.06399; invented text; int162a too; reach to measure) (P4fC); 1
  - DTLX — DTL1d's counted pre-existing overflows (varwidth → VARW): a subscript-only math box of height 0 (2503.14426; Perl too; HARD), pgfplots `y expr` (2407.10017), xymatrix/tikz shapes (1409.3605, 0704.0778, 2409.07148, 2408.05806, 2411.12316), 1103.1294's cap (TooManyErrors sooner; nicefrac in xymatrix) (CL164); CX171 (`2026-11-13_CX171_report.md`): 2606.14412 (IEEEtran + circuitikz: 55 E, pdflatex 0 `!`; QA11A, PR #872 merged: 55 → 0; a `bending` start tip on a degenerate bezier — the native `\pgfmathreciprocal@` (pgfmath_code_tex.rs:2623) reads its divisor as 0 where TeX has 22.76184, pgflibrarycurvilinear.code.tex:98; 4-line repro scratch_CX171/r/m1.tex: Rust 64 E, Perl 4 E, pdflatex 0), 2605.31088 (pgfplots log axis `declare function` at small x, 4 E); 5
  - P4B4R — P4b4's post-merge parts (P4b4C): Group A's other readers (`kind.rs:111/237`, `frontmatter_api.rs:935`, `authblk_sty.rs:485`, `relocate.rs:1409/1449/1626`; DRY, no shape found), Group B (what the names request: `place.rs:478/259`, `ijcai.rs:533`, `old_reader/marks.rs:148`, `frontmatter_fields.rs:641` → `queued_author_marks`; byte-identity), Group D (REVTeX "after the comma", hep-ph0301204), Group E (`MARK_SWITCHES`/`leading_line_label` read typed numbers: a typed-label event), `events/lexer.rs:529`'s stale `requested_labels` (the rehearsal memo), P4b2b's rendering residuals (math-wrapped symbol marks, two symbols before a number reordered, 2509.08362's plain-text name); 5
  - VWLD — varwidth measurement residuals: lists/displays/`\hfill` inside a varwidth (`varwidth_lists_and_displays_measure_red`), a leading `\color` keeps the given width, an inline box beside text, `\fcolorbox`/`\colorbox` measures, inline math no-wrap in a `p{}` cell (2502.13537), cryptocode text cells ~7-10 % wide (VARW, VARWb; REDs `varwidth_display_draws_at_given_width_red`, `varwidth_colour_at_its_start_keeps_the_given_width_red`, `varwidth_inline_box_beside_text_measures_the_line_red`, `varwidth_cell_beside_overflowing_math_header_red`, `colour_boxes_measure_their_frame_red`, `cryptocode_text_cells_measure_wide_red`); 3
  - CMPJR — cmpj residuals: renamed copies (cmpj2e, cmp2em: 0903.4566, cond-mat0511115) stay raw with "?"; txfonts `\re@DeclareMathSymbol` undefined; `\refaddr{nokey}` prints a dangling `\ref` where pdflatex prints "?" (CMPJ1; REDs `cmpj_renamed_copy_refaddr_prints_question_marks_red`, `txfonts_re_declaremathsymbol_undefined_red`); the address list's residuals — a group across items loses the number and bold, counted (`cmpj_address_list_group_across_items_red`), a tagged `\item[a]` keeps the list whole, counted (`cmpj_address_list_tagged_item_kept_whole_red`), `\ukrainianpart`'s second title page's names hold the first page's addresses (`cmpj_ukrainianpart_addresses_of_the_second_title_red`, 1212.6367, pre-existing), an item copied onto several names repeats its `labels=` and the HTML links go to the last copy (CMPJ2/3, revCMPJ); Reach (census 2026-11-24): 12/30k ≈ 1116 papers; 3
  - P4FNS — llncs.cls:391 `\let\footnotesize\small` missing from the binding (PDF 9pt, ours 80 %; Perl the same → KPE when fixed; `llncs_footnotesize_is_small_red`); 1
  - BSTN — `elsarticle-num` has no row in `lookup_bibstyle_params`: its list alphabetical where pdflatex lists by citation (`index-bib/elsarticle_num_lists_by_citation_red`; revGA3); 1
  - BLSN — biblatex `sorting=none` with no shipped `.bbl` lists alphabetically (`index-bib/biblatex_sorting_none_lists_by_citation_red`); 1
  - JURS — post's numeric gate: an author-year list under an unsorted `.bst` stays alphabetical (`index-bib/jurunsrt_lists_by_citation_red`; drop the gate); 1
  - BURL — `style_prints_urls`, post's last bibstyle-name list (fence pin 5): the engine writes the url fact on the node (GA3); 1
  - LBIB — the kernel `\bibitem` label path by `\NAT@ifcmd`: read whether `\@lbibitem` hands `#1` to `\bibcite` or runs it (`index-bib/lbibitem_parses_its_label_red`; GA5: acl2012/2015 refute the meaning test); 3
  - ACLB — acl's `\@lbibitem` prints a `[label]` at the entry where pdflatex prints none, Perl too (`index-bib/acl_lbibitem_prints_no_label_red`); 1
  - GA6 — cell padding by template spelling in five copies (`alignment.rs`, `normalize.rs`, `tex_tables.rs`; GA0 finding 8; `kernel-alignment/halign_hfil_template_pads_its_left_red`); 3
  - GEQB — (SUSPECTED) `tex_math.rs` EqnoTag predigest checks the stop set inside a braced tag where Perl reads it balanced (revGA5); 1
  - GA4N — `\@tabularcr`, `\@arraycr`, `\LT@tabularcr` one meaning (`\lx@alignment@newline`): `\noalign` through a macro (`noalign_tabularcr_through_a_macro_red`) and a kernel tabular's `\hline\noalign\@arraycr` (pdflatex 10 errors, ours 0: `noalign_arraycr_in_a_kernel_tabular_red`) — give each row end its own meaning, collcell's test a meaning family (GA4, revGA4); 3
  - GA4C — a longtable caption row's other content: keep it as its own row and skip the column template in the caption's `\multicolumn` cell (LT@mcol), replacing GA4b's text-comparison exclusion (`longtable_caption_then_a_nested_tabular_red`, `longtable_caption_takes_the_column_template_font_red`; 1903.09068, 1009.4206); 3
  - IEGNM — a co-author's name written inside `\IEEEmembership{…}` (2507.19818) sits in the grade's contact: make it its own creator (`ieee_membership_holding_a_coauthor_name_red`; CL167); 1
  - UPCS — `\uppercase` over the last group's `\IEEEmembership` keeps its lowercase; an earlier group's prints uppercase with a counted markup Warning (2402.07183; `ieee_membership_inside_uppercase_keeps_lowercase_red`; CL167); 1
  - PBLX — post's `biblatex`-prefix test in `make_bibliography.rs`, uncounted by F1 (a post-crate fence); the easy `\ver@` debts `dgruyter_sty.rs:27`, `njdnatbib_sty.rs:59`, `ws_rv_har_sty.rs:22` → `class_loaded`, and `\lx@record@provided` (a query's `\relax` stops the version being recorded) (F14); 1
  - TUZK — an overflow `&` grows a column (Perl Alignment.pm:137-143) where TeX §792 ends the row, the cascade an Error per extra `&`; `\@nolnerr` silent (SHARED; tuzuk; ROW0A); 3
  - P28B — P2-8b's block-call fact (the whole IEEEtran `\author` one block the reading cuts; the grid rule in the reading; the binding's ~820 lines of token passes moved) — DG: after the merge (`agent_reports/2026-11-12_P28b_report.md` options B/C); 5
  - TRUTH — the bars' truth set (every paper the frozen scorer flags + ~500 it passes, two independent agent reads from the PDF and source, disagreements to DG) — DG 2026-11-12: after the merge; the per-bundle bars (content kept or counted; no paper worse) gate the merge; 5
  - HOLD4 — the fresh holdout v4 read once, 98/98 per creator and per paper — DG 2026-11-12: after the merge, after TRUTH; the holdout stays sealed until then; 3
  - P6R — P6's rest: the declared cut `cut_list` and P4b2's cost gate `may_open_with_mark` out of the moved directories (e0's MOVED_CUT_KIND_CODE_LINES, OLD_READER_EXPORTS, TOKEN_READS fall), further compaction (P6S) — DG 2026-11-12: P6 closes at P6f; + LST0's plan (`2026-11-13_LST0_report.md`; its 18 kind-deciding F/D lists are the special-casing debt): P6R1 name annotations by the binding's declaration (lists NAME_ANNOTATIONS, PRINTED_IN_PLACE, FRONTMATTER_SETTERS, MARK_NOTE/NOTE/NOTE_TEXT_COMMANDS), P6R2 font commands by `declared_font` (with P6S D3/P6c), P6R3 breaks/spacing by meaning, P6R4 symbols/accents by glyph; 3
  - QA80 — the upstream LaTeXML patches (8 prepared: QA08, QA30, QA35, QA36, QA39, QA50, QA56, QA62; `/home/deyan/data/pk_wt/latexml_upstream`, `~/data/pk_agents/main/upstream_patches/`; summary e-mailed to BM 2026-11-12) — HELD: BM asked us to wait; none submitted; each goes upstream at BM's go and DG's OK; no merge gate (DG 2026-11-12); 3
  - QA92 — the reply owed to BM (Q3.9, Q4.6, Q3.13; QA02's rest awaited from BM) — any time, no merge gate (DG 2026-11-12); 1
  - CSS — the sizing CSS (QA27: BM's em-of-parent lengths as input) — DG 2026-11-12: after the merge; + RBXB — the stock LaTeXML.css transform model lays resized tables over their captions (79 % of resizebox+tabular papers with the stock CSS, 0 with ar5iv.css; witnesses 2606.15594, scratch_RBX0/m/fl.tex; `2026-11-13_RBX0_report.md`); 3
  - QA84 — comment compaction across the crates — DG 2026-11-12: after the merge (on main); DG 2026-11-15: deferred until after the cutoff ("it can wait"); in latexml_core 4.8k lines sit in 6+-line comment blocks (BM's "short comments"): the narrative to OD entries, every witness id kept (`2026-11-13_CORE0_report.md`; was CMTLEN); 5
  - QA75 — eyeball review of rendered HTML (a short look folded into SWEEP before the merge: QA75S, 2026-11-13 — LOGO1 and MEM1 fixed, the minor patterns QA75M) — DG 2026-11-12; 3
  - CLEAN — workspace cleanup (keep-list to DG) — DG 2026-11-12: after the merge; 1
  - SUPIT — a floating superscript rewritten into text `<sup>` (TeX_Math.pool.ltxml:527-550, every `word$^{2}$` and `Name$^{1}$` mark) takes the math default font: `<sup><text font="italic">2</text></sup>` where pdflatex prints CMR7 upright; Perl-shared (KNOWN_PERL_ERRORS #1235), OD #928's frontmatter residual (`floating_superscript_rewrite_digit_italic_red`; P4b4r Q2; since AUT1 ~30 Frontiers papers' held-name marks too, as their inline twin: `omnibus_author_math_mark_in_the_name_run_is_italic_red`); 1
  - TAILN — a name ending in a bare accent command (`A.~Pompo\v`, 0705.2788) falls to the plain-text path and loses its no-break space, counted (PMK1's `tail_call`; CL165); `tail_call` on an operand (`authblk_mark_macro_ending_in_let_operand_red`) (revPMK1); 1
  - LOADFMT — the strict-`LoadFormat` audit's live residual: a ~72-CS Perl-only long tail (the 58 "misc atomics" + the investigate bucket, minus the ported `\bib@*` family; [`archive/PERL_LOADFORMAT_AUDIT.md`](archive/PERL_LOADFORMAT_AUDIT.md)) — demand-driven, bounded by the corpus success gate, not a release blocker; 3
  - KPEDUP — KNOWN_PERL_ERRORS numbers 80-86 are used twice (`parity/KNOWN_PERL_ERRORS.md`: entries 80-86 once from `pdfcol.sty` (80) and again from `\define@cmdkey` (80)), a pre-existing registry defect `next_entry_numbers.sh` surfaced (#846's body): renumber the later set to free numbers and carry every inbound `KPE #8x` reference; 1
  - BEAMSLIDE — beamer's faithful Perl frame model (`ltx:slide` in `ltx:slidesequence`, Perl `beamer.cls.ltxml`) in place of the document-top frontmatter fallback for `\titlepage`/`\maketitle` in a frame (`beamer_cls.rs` `\titlepage`; P12's follow-up, `perfect_kernel/archive/PLANS_DONE_PHASE56_2026-09-27.md`; witnesses beamerthemecelestia demos, beamerthemeNord, beamertheme-simpleplus).
    Direction (owner ruling 2026-12-10): Perl omits the beamer HTML deliverable on purpose; a slideshow layer (the
    faithful `ltx:slide` model, then an embedded CSS+JS presentation mode) is a later surpass-Perl goal, not v0.8.1;
    deferred with all beamer work until the slide-output stage; 5
  - CNTE — counter readers' leniency where pdflatex errs: `\newcounter{foo}[nosuch]`, `\setcounter{chapter}` in article, `\addtocounter{zzz}` (pdflatex 4 `!`; ours 0 E 5 W) (revGA1d); `\bibitem` does not step enumiv (`bibitem_steps_the_list_counter_red`); cleveref + varioref FIXED by VREFCLEV (OD #1144); 3
  - EBN — EB1's nits: the calc Warning's wording when calc is not loaded; the ifpdf Error row's message; the DTL1 row's whole `<para>`; one jing process per row; 1
  - MENC — `<m:menclose>` still emitted for `\cancel`/`\boxed` (MathML Core removed it; no mechanical replacement: a rendering + golden change on its own branch; deferred by DG 2026-07-30); 3
  - F1 — Per-encoding text commands, the residual; 3
  - FONT — Font-selection chain residuals 1-17; 5
  - FRAG — Fragid parity open items 1-4; 3
  - R6 — `Collector::rescan` for generated backmatter; 3
  - R7 — Presentation-MathML F5 linebreaker (port or drop); 5
  - R8b — forest.sty drawing and layout fidelity; 5
  - R3T — tlp.cls `\maketitle` leaves a group open (2606.10056; R3's residual); Reach (census 2026-11-24): 5/30k ≈ 465 papers; 1
  - S2610 — 2610.06709: the `\footnotetext` dagger, sideways scroll at ≤ 700px, a `<p>` in a transformed box's `<span>`; 1
  - OLDRES — Residuals of closed rows: R1's clusters and witnesses, equation layout (#334), cropping (#337); 1
  - RBXA — booktabs rules add no spacing to the alignment height (Perl the same, booktabs.sty.ltxml:23-39): resized tables 62 % > 10 % short (RED `booktabs_rules_add_their_spacing_to_the_table_height_red`; `2026-11-13_RBX0_report.md`); 2
  - ABLK — authblk `\author[ ]` (a blank mark) given an affiliation the PDF does not print (RED `authblk_blank_mark_author_takes_no_affiliation_red`, 2605.24212; SBX1); 1
  - QA75M — QA75S's minor patterns (`2026-11-13_QA75S_report.md`, gallery scratch_QA75S/gallery/): code listings one paragraph per line (the tabularray, thmtools, nicematrix docs), ACM boilerplate above the authors (2605.07722, 2403.05668), stray † marks and the running head in the body (2311.07985, 2407.08541), achemso citations glued to the word before (2606.06771), biblatex.tex's title lacks "Version 3.21"; 3
  - REPOTRIM — the repository's local-only files out of the tree (DG 2026-11-13: after the merge; "keep all repro files in the repository … The process and session history is likely not useful and can be local-only"): process and session docs (`docs/archive` session logs, `docs/perfect_kernel` archive and worklists, dated audits, ≈22.2k lines), `bin/ab_audit` + `bin/binding_audit` (5.7k), `tools/perfect_kernel` scripts and tsv with local paths (3.9k), `docs/parity/*_AT_EMIT2.tsv` (0.8k) → out of tree on this machine; every repro and NOTES.md stays (`2026-11-13_REPO0_report.md`); 3
  - CORERES — latexml_core residue (`2026-11-13_CORE0_report.md`): uncalled `dump_frame_bindings` (stomach.rs), `merge_selected_font` (content.rs; sect13.rs:2568's stale comment), `memory_fatal_seen` (watchdog.rs; check MEMORY_FATAL_SEEN's reader first); cache `LXML_TRACE_NODE_BOXES` / `LATEXML_EXPL_TRACE`; arena.rs `first_bytes` aliasing → through `with`; one frame-id counter (`NEXT_FRAME_ID` / `FRAME_SERIAL`); 2
  - MATHAB — A/B analysis: skip parsed-math-only changes when the `tex=` attributes are equal — the math parser's limits are wall-clock, 25 of int171a's 81 changed papers flipped under load (`2026-11-13_CL171b_report.md`); 1
  - WIN1R — WIN1's post-merge rows (WIN1 done in #833: the suite green on TL 2025, the distro TL and TL 2026; its TL 2026 install recipe and resolution in `archive/SYNC_SESSIONS_2026-11.md` "WIN1"): biblatex's `\blx@blxinit` hooks never run (sbl's `\lno` …); `\Umathcode` defined under the pdfTeX persona; asmejour's `\arabic*` "Missing number" our Warning, TeX's Error; a fill glue at a box's end prints a space (`boxes-groups/fill_glue_at_box_end_prints_a_space_red`); csvsimple 3.0's l3 code in an siunitx column (`package-bindings/csvsimple_l3/csvsimple_l3_siunitx_column_red`); keytheorems custom `thmstyle` → `\newtheoremstyle`; Verbatim `numbers=left` trailing spaces; `latexml_tests_internal` ignores `golden_variant`; the circuitikz predicate could key on `transistors/rounded caps`; 3
  - RHAIR — Rhai residuals (#829, #849, #860; OD #1030, #1031, #1035): `#tags` in a text-level template (`rhai-bindings/tags_in_text_red`); a gullet-only one-argument macro (`gullet_only_on_one_arg_macro_red`); `IfCondition` on an argument-taking conditional with too few arguments is silent where Perl dies (#849); `fontdecode_encoding_ignores_family_map_red`, `stringify_dimension_red`, `trimmedcommalist_trailing_comma_red` (CHEAT3b, #860); the `Invocation` error stub; `counter_value`'s Warning on an undefined counter (the imperative constructor's space and `afterDigest`'s `($stomach, $whatsit)` are green: #909 OD #1079, #908); 3
  - RHAIPOLR — the Rhai polish's residuals (#906, #908, #914): the locator walk ends an all-sourceless walk on the
    innermost mouth and gives none for a sourceless mouth alone, where Perl keeps the last mouth examined, the
    outermost, and prints its `String; line …` (`gullet.rs` `get_locator_opt`/`get_locator_from_start`,
    Gullet.pm:150-157; message text only; RHAILOCWALK); a TeX-level message raised by a `.rhai` binding's `RawTeX` names
    no binding file, where Perl's `Mouth::Binding` gives `at slp.sty.ltxml; line 2` (Mouth/Binding.pm:42-49; open a
    binding mouth while a `.rhai` file loads; RHAIRAWLOC); Perl stops after an initialization error, we go on
    (RHAIINITABORT); deprecated-alias Warnings and the option-key Error name the `.rhai` file but no line (no call
    context at the registrations; RHAIDEPLINE); `\usepackage{misn}` may load a bare `misn.rhai` (a class request too):
    accept only `<name>.sty.rhai`/`.cls.rhai`, or log an Info naming the file (RHAIBARE, unverified); two bindings with
    byte-identical source share one AST (`SCRIPT_CACHE` keyed by source), so one deprecation Warning for both
    (RHAIHOOKSRC); 3
  - RHAIDEPREM — (issue 716, kept open with this list 2026-11-27; DG 2026-11-18: the shims stay through 0.8.0 and go in the release
    after) remove the Rhai deprecated aliases:
    - the 25 `**Deprecated**` rows of `latexml_contrib/src/script_bindings/API.md`, `mod.rs` `DEPRECATED_ALIASES`;
    - engine.rs `whatsit()`, argString/propertyString, document.getProperty(ies), assign_value/assign_global/lookup_value;
    - the old closure arities (`afterDigest: |whatsit|`, `properties: |x|`), the string comparisons, the Number-to-int bridge.
    The guards flip from "warns" to "unknown function"; regenerate API.md and CHEATSHEET.md, mark RHAI_BINDINGS_GUIDE.md's migration
    table "removed in 0.8.1", and add a CHANGELOG BREAKING line. RED `gullet_only_on_one_arg_macro_red` turns green. On demand: the 15
    calls CHEATSHEET.md lists as missing. Close 716 when the removal lands; 2
  - REGW — the core register lookup could Warn on an undefined CS once the kernel's optional-register probes use the quiet lookup (a Warning there added geometry `\Gm@tw` Warnings to 27 of 200 papers; #843, OD #1036); 1
  - VERBR — verbatim CSS residuals (#844): a `numbers=left` line number overlaps the code (`listings-algorithms/fancyvrb_numbers_left_overlap_the_code_red`); a breaklines first line indented twice (fvextra's negative `\hspace` missing from the HTML); a breaklines Verbatim in a minipage in a `tabular` widens the page (pre-existing); `display: contents` on the id-bearing wrapper may remove an `#id` link's scroll target (suspected, unprobed); 2605.00468 widens a phone page through a fixed-width tcolorbox SVG; an xleftmargin Verbatim in a minipage or p-cell loses the margin from its second line on (#855, issue 853; I853); lstlisting's xleftmargin not rendered (Perl parity); 3
  - NICEO — nicematrix: 2206.12224's second trailing key list (`package-bindings/nicematrix_second_trailing_options_red`); NiceArray's `tex=` reverts to `\left.\begin{array}…\right.` and drops `\Block` (pre-existing) (#839, issue 736); 1
  - MSPC — math spacing (#841; OD #1032, #1033, both to offer upstream): `\mathbin{/}` and `\bigm/` lose their class in digestion (tex_math.rs:1194 → :2694), so no space where TeX gives medium or thick (`math-parse/mathbin_slash_keeps_binary_space_red`); the spacing walk (presentation.rs `adjust_pair`) ignores script style, `x^{a\mathrel{\star}b}` 0.278 em where TeX has none (`math-parse/script_style_rel_has_no_thick_space_red`); 3
  - PRESC — prescripts (#837, issue 824): a trailing float script after a prescripted factor, a prescripted bare OPFUNCTION (`scripted_factor_l11`), `{}^*x` (`math-parse/{trailing_float_script_after_a_prescripted_factor,prescript_on_a_bare_opfunction,prescript_star_on_a_bare_identifier}_red`); 3
  - CAPJ — caption justification (#834, issue 787, OD #1024): sub-captions (`captions-floats/subcaption_justification_and_skip_red`); `centerlast`/`centerfirst`; a justification through a user macro or raw glue — read the digested body, not its spelling (`caption_justification_through_a_macro_red`, `caption_justification_by_glue_red`); a short multi-line caption under singlelinecheck (`caption_singlelinecheck_short_multiline_red`); 3
  - LWID — `\linewidth` residuals (#836, issue 778, OD #42): a tabularx `X` cell's width, which needs the X width computed (`kernel-alignment/tabularx_x_cell_linewidth_red`); `\linewidth` inside list items (`lists/list_item_linewidth_red`); 3
  - TXWD — class text widths (#830): the standard classes' and elsarticle's `twocolumn`, REVTeX's size options (`class-bindings/{standard_class_twocolumn,elsarticle_twocolumn,revtex_size_option}_textwidth_red`); 3 IEEEtran journal: 516pt / 252pt column vs our 345pt for every register (`class-bindings/ieeetran_textwidth_red`, 1905.06981; measured by class: revtex4-2 510, mnras 508, acmart sigconf 506.3, article twocolumn 469, amsart 360; elsarticle and llncs match).; 3
  - ETOCR — etoc (#830, issue 760): relative depth (`package-bindings/etoc_relative_depth_red`), `\etocsettocstyle` headings (`etoc_settocstyle_heading_red`); 1
  - IMPFC — import: a filecontents file under an import directory (`package-bindings/import_filecontents_file_under_an_import_dir_red`; #830, issue 772); 1
  - EPUBR — EPUB residuals (#840, issue 807; Perl the same): a document without sections has no navigation document, which epubcheck rejects (`epub/no_sections_no_nav_red`); CI does not run epubcheck yet; 1
  - GRMLINT — the math grammar builder (`init_grammar`) shares the stack-frame lint `allow` with the converter; splitting them (#832); 1
  - MCSS — carry an author's row spacing (and other layout MathML Core dropped) through CSS instead of the unsupported MathML 3 `rowspacing` attribute; `\arraystretch{0.8}` writes a negative `rowspacing="-2.0pt"` today (DG 2026-11-14, PR #848 follow-up; low priority; after the cutoff); 3

  *Folded 2026-11-15 (ROWR1): the 2026-11-14/15 reviews and studies, and the merged PRs' residuals:*

  - MML729 — MathML Ord spacing (deferred past the cutoff, DG 2026-11-14; branch `fix/mathml-ord-spacing`): the lone-operator rule (a lone top-level `$\pm$` spaced as infix) and the ∇/¬/∀/∃/set-builder `\mid`/`a\|b`/`\colon` spacing (the walk types ∇, ¬, `\mid` by LaTeXML's role where TeX's class differs) await Bruce (QA94); `${}\pm{}$` empty-Ord evidence; `aligned`'s `&-x` prefix minus (medmuskip in TeX); REDs `math-parse/nabla_cdot_is_a_binary_operation_red` (on main; extended on the branch) and, on the branch only, `math-parse/lone_sign_is_an_ord.tex` cases, `sign_after_absent_operand_red.tex`; 3
  - MISSN — "Missing number, treated as zero" is a Warning where pdflatex errs (Perl Gullet.pm:904 `Warn('expected', '<number>', …)`, its Dimension :972 and Glue :1047 siblings; pre-existing, revQAB4): an Error-boundary batch, census first (WIN1R's asmejour `\arabic*` and FNMK's `ifnum_missing_number_inserts_equals_red` raise the same message); 3
  - PGTTL — the page `<title>` fallback reads a title's math as raw text (pre-existing; found reviewing the UnicodeMath PR): `crossref.rs` `generate_document_title`, used when the root has no `xml:id`, takes the first `//ltx:title` through `get_text_content_node` (`get_content`), so a document without `\title` that opens with `\section{On $x^2$, $a_{i+1}$}` gets `<title>1On x 2 , a + i 1</title>`, where Perl `generateDocumentTile` (CrossRef.pm:811-812) calls `getTextContent`, which honours the tag's `close` and reads an `ltx:Math` through `unicodemath`: `1 On 𝑥², 𝑎_{𝑖+1}` (vendored Perl latexmlc, 2026-11-19) — route it through `value_text`'s element path (`scan::title_node_text` plus the whitespace collapse); every untitled single-page HTML whose first heading has math; 1
  - I783C — the author-note pop-up's CSS (revI783G; mirror into ar5iv-css): `LaTeXML.css:125` `contain:inline-size` + `overflow-wrap:anywhere` squeeze a long note into a narrow card (36 px × 696 px, words split; `scratch_revI783G/longname_li.png`) — add `min-width:min(16em,90vw)` to the hovered note (introduced, content kept); `:121-129` the hover sits on the inline `.ltx_author_notes`, so a 1-3 px gap closes the notes for a slow pointer (main loses the pop-up over 19-48 px) — hover on `.ltx_creator`, drop the vertical margin; pre-existing: no `tabindex`/`:focus-within` (keyboard and touch cannot open a note); 2507.06016 in Firefox at 375 px overlaps names before hover (main the same, the old pop-up path); 1
  - LOSTFR — LOSTF's residuals (#866): the pazh/astl `*` mark written as an e-mail contact "*" (`sectioning-frontmatter/mark_then_store_email_read_by_a_refused_abstract_red`; the observer reads the rerouted setter as the class's `\email`; reach ~880); astl address notes all go to the block's last name instead of following the marks (1206.0451 Khabibullin's "1" unanswered); `author_and_on_behalf_of_teams_red` (1002.4968), `rmaa_altaffiltext_marks_red`, `ptephy_author_given_twice_keeps_the_last_red`; `class-bindings/vmsta/vmsta_first_name_without_surname_red.tex`'s engines line is stale; 3
  - RHODRRES — (RHODR re-review, post-merge) the end-of-digestion stash check covers `digest_internal` only
    (`core_interface.rs:2153-2157`): its callers then differ — `converter.rs:981-996` salvages, `bib_session.rs:300-302`
    loses the bibliography with `Error:bibliography:convert`, `lsp_server/unix.rs:643` logs and falls back — and the
    CLI's `digest_adaptive` (`:1984-2083`) has no end check (the build's first `check_timeout` raises it); one rule for
    both loops. Streaming does not end the rewrites: `apply_rewrite_rules` returns `Ok` per fragment, so later fragments
    and the spine still run every rule (latch a flag, or narrow OD #1028 to eager mode). A dropped stash should not be
    marked printed (`:631`, `:1786` use `take_stashed_fatal`; use `set_aside_stashed_fatal`). A Rhai math matcher
    returning only `name`/`role` drops the merged token's `meaning` (Perl keeps `meaning="equals"` on `≔`;
    `MathLigatureOptions` cannot tell absent from undef) — keep ours or copy Perl? After a getter's Fatal the step goes
    on, so twoget prints 2 `Fatal:` lines where Perl prints 1; 2
  - ODDB — docs and dead code (ODDOC-B, ODDOC-B2, revQA1985): `tools/fontmap_drift.py:56-67`'s slot-94/126 "Bruce's accents" allowlist is dead (61c made them ASCII) — remove; stale comments at `float_description.rs:84` ("read Undigested"), `latexml_math_parser/src/grammar/builder.rs:2123` ((∂_t∇)·u) and `latexml_core/src/binding/content.rs:1089-1098` (says `.ltxml_loaded` is not set, then sets it); constructor `font='#x'` pairs ignored for the whatsit's `font` property (constructable.rs:214, replacement.rs:796; Perl Document.pm:1834 applies them; probe glossaries/amsrefs `font='#titlefont'`); `next_entry_numbers.sh` cannot see `kit/od_reservations.txt` (#1051) and counts MATH in the OD pool though MATH runs its own sequence (#63); for the OD PRs: OD #887, OD:5004, :21249 and :21538 cite `arrange_panels_and_breaks` at the stale Perl range 3229-3349 (now L3236-3356); 1
  - ODDC — ODDOC-C's rest (revODDOCC): STANDIN members 592 597 605 614 734 735 741 986 and #731's ~500-line body not merged; #216's closed-form `\pgfmathpointintersectionoflineandarc` is a WORKAROUND — principled: TeX-exact trig, so pgf's bisection terminates (zx-calculus, 2201.09268); 13 merged entries carry no "ex-#N" marker on the bullet holding their text (#20 40 41 87 310 323 338 340 516 1035; #732/733/736/744 named in text) — code cites of #87 (bibunits_sty.rs:125, 06_cluster_bibliography.rs:502) and #41 (cluster_xslt_split.rs:149) reach the primary but no labelled bullet; the LOCK/REPLAY one-rule restatement (ruling 8, state.rs:5715-5824) for an ODDOC-E docs pass; 1
  - ODDD — ODDOC-D's code residuals, after DG's Q1-Q5: one Kind pass + one Link chain (#805/#954), K11 → #767 (ruling 9) (the spelling splits under #993 stay: DG 2026-11-15, ODDOC-D Q1, generic binding utilities); 5

  *Folded 2026-11-15 (PERFFOLD): the perf pass's residuals (int/perf, rust-libxml 0.3.24, libmarpa-asf-sys 0.3.1, PDFCMP):*

  - LEAD805 — #805's rest (closed 2026-11-15; PR 883 fixed the rule fillers): box/char fillers keep an `ltx:text class="ltx_leader"` wrapper (target: the class on the box's own element, no wrapper), and a vertical-box leader lands inside the next paragraph (REDs `leaders_vertical_box_starts_no_paragraph_red`, `leaders_box_filler_repeats_red`) — post-cutoff; the brucemiller 2882 patch offer waits with the UP items for BM's confirmation (DG 2026-11-15); 3
  - XMAPPNS — namespace-less math elements in core's live DOM: PERFK's round-trip inventory found 12,054 elements (XMApp, presumably from the math parser) in 31/50 papers that land in the ltx namespace only via the serialize→reparse, so an `ltx:XMApp` query on the live DOM misses them (latent; root-cause first; I802R's no-namespace XMTok RED `math-parse/unparsed_script_token_outside_ltx_namespace_red` is the same family); 3
  - GENMARK — (post-run; DG 2026-11-17: "the square bracket fencing in [a] … may look unpleasant to a reader. Would it be easier to compute this in a binding and annotate this as an attribute, so that XSLT knows what value to pick?") Move mark generation upstream: one engine function in the frontmatter insert pass collects every provided mark (today's XSLT the `printed` node set of `f:generated-mark` (formerly the key the `printed` node set of `f:generated-mark`; since XSLTKEY it holds only what a bracketed-letter lookup can hit — a lookup without brackets must bring back the legend-opening and bracket-stripped alternatives of e130fb1c3f4) set: note marks, tags, superscripts, legend openings) and picks the first glyph of a pleasant series no provided mark uses (`∗ † ‡ § ¶ ‖`, then doubled, letters last); a binding may DECLARE its class's series (llncs ⋆, the document's `\@fnsymbol`) — micro declares, global computes; written as the shared note's `mark` with a generated flag (`class="ltx_mark_generated"`), the XSLT rendering it verbatim; PAGEGEN's fallback reuses it. Hairy: the engine must see legends in body/\date/tables; `mark` then holds provided and generated values; 5
  - RATCHETS-1117 — (DG 2026-11-17: "Accept raises, row R to lower"; and "I am not even sure if we have meaningful refactors towards managing digested data, given that your work found it natural to work on the token level. It is something to consider and rationalize, but possibly after the release") Three release branches raised the token-read/spelling ratchets: MTREDUCEE `latex_constructs/mod.rs` spellings 199 → 219 and two state keys (`lx_title_marks_read_closed`/`_declared`), DATELEG `frontmatter (rest)` reads 37 → 52 (the `\@date` store), IEEEROUTE `ieeetran_cls.rs` reads 104 → 125 (the `\thanks` sentences). After the run: classify every token-read site as necessary (the datum exists only as tokens: a macro's stored body, an undigested store) or avoidable (a decision on spelling where TeX reads a meaning, or a digested/event view exists), lower the avoidable ones, and reword the ratchets to tell the two apart.; 5
  - PUBNOTEMARK — (DG 2026-11-17, OD #1069) a title note carries no `mark`: `.ltx_pubnotes` hides every title note behind one handle (ⓘ since #1069; Perl a CSS †), where the PDF prints each note's own mark (1612.03574's title ∗, 2605.10496's affiliation-line ‡ whose `\thanks` lands in the title's notes) or, unmarked, its text (#1063). Record the printed mark on `ltx:pubnote` as on a creator's note, render it as the note's handle (`ltx_note_mark`), an unmarked one in the open; then drop the `.ltx_pubnotes:before` handle in LaTeXML.css and ar5iv-css. Guard to flip: `xslt::witnessed_css_delta::title_pubnote_content_stays_collapsed`.; 3
  - ACHEMSO-CALLS — the API's `annotate=` counts creators, not author calls: an `\alsoaffiliation` (or an `\email`) after `\author{Ann Able and Bob Baker}` reaches the last name only (RED row `fmmarks_achemso_alsoaffiliation_after_a_two_name_author_red`; 2209.04586, 1810.01505, 2008.03381 show it for the e-mail); an `annotate=` by author call; 3
  - PAGEGEN — the page's fallback glyph for a markless body note (`LaTeXML-meta-xhtml.xsl` note-mark, Perl's `†`, :429) is a mark the conversion generates; DG 2026-11-17: generated marks never equal a provided mark (author-, class- or package-printed). Where the document prints a provided `†`, the fallback must take `f:generated-mark`'s unique glyph instead (one check, the `printed` node set of `f:generated-mark`); after CONNFIX lands (same XSLT); red/green rows; 3
  - IEEEROUTE-OWNERCHECK — (revIEEEROUTEb) no post-placement check that each routed IEEE contact sits on its creator (correct by construction today); witness 2106.02811.; 1
  - AUTOREFBACK — (HYPERPROV, OD #588) under the ar5iv first-use provide, an `\autoref` to a target numbered before the
    paper's first `\autoref` shows the target's title, or its enclosing unit's (an equation reads as its section's title),
    not hyperref's "Equation 1": 2 of 74 autorefs on 4 witnesses (0803.2070 `#Ch0.E1`, 1010.2520 `#S2.SS1`). Options: an
    eager internal tag formatter at preload (an autoref tag on every target of every paper) or a post-processor fallback
    to `typerefnum`. Post-release; 3
  - BABELINPUT — (LTXOWN review, pre-existing) `\input babel.def` in a LaTeX document with no copy raises 9 Errors
    (`\bbl@trace`, `\bbl@ifshorthand`, `\bbl@bidimode` …) where pdflatex has 0; and aa.cls with
    `\usepackage[english]{babel}` (1004.1914) gets no document `xml:lang` where a plain article gets `en`; 1
  - HYPREFSTEPRES — (HYPREFSTEP review, pre-existing) a `\label` after a bare or typed `\refstepcounter{myc}` under
    cleveref attaches to the last labelled object ("lemma 1", pdflatex "mything 1"/"mything 2";
    `package-bindings/cleveref_label_after_bare_refstepcounter_red.tex`); our `hyperref/fixcleveref` plug wraps only
    `\cref@old@refstepcounter`, where hyperref's sits on the kernel's `refstepcounter` socket and also covers
    `\@kernel@refstepcounter` callers (`\@thm`, latex.ltx:17197; `\H@refstepcounter`), hidden today by the cleveref
    binding's native label typing; 2
  - CREFOLDPLUG — (ruling needed) our plug sets the label data for every cleveref copy, where pdflatex's first aid works
    only for v0.21.4 and stops on an undefined `\firstaid@cref@updatelabeldata` for any other
    (latex2e-first-aid-for-external-files.ltx:194, 238-247; v0.19 with hyperref first: pdflatex 2 `!`, ours 0 Errors; OD
    #1100): an unrecorded surpass under the "Error where TeX errs" rule; 1
  - IFUNDEFCS — (ruling needed) `\lx@ifundefined` reads its name with `Expand!` (as Perl's
    Base_Utility.pool.ltxml:23-31), where TeX's `\csname` stops at an unexpandable `\let` with "Missing \endcsname
    inserted" (`gullet.rs` `read_cs_name_inner` raises it); reading it as `\csname` does turns runaway loops (CCJNL397's
    author `\fmt` + `\@ifundefined`) into an honest Error, a divergence from Perl's deep recursion; since #924 such a
    loop ends in one counted `Fatal:Timeout:Recursion`; 3
  - C2FAITHFUL — #917's fallback for an alignment reverted while it is absorbed (`Whatsit::revert` try_borrows, Warning
    `unexpected:self_referential_alignment`) reverts from the definition, so the math's `tex`/alttext lose the inner
    alignment's cells: 1901.06584 reads `{T_{\Sigma,\vtop{\lxSVG@halign}}}` (an internal macro in a reversion), Perl
    `\vtop{\halign{#\cr$\vtop{\halign{#\cr L\crcr}}$\crcr}}`; release the borrow while `be_absorbed_mut` absorbs the
    cells (`mem::take` the rows, restore after); minimal `\begin{tikzpicture}\node
    {$\ooalign{$\ooalign{L}$}$};\end{tikzpicture}`. With it OOALIGNSVG: a nested `\ooalign` in tikz node math leaves
    `svg:g` open inside `ltx:XMath` (2 Errors an occurrence, 1901.06584's 57; Perl ~2 others, `svg:g` in `ltx:block`); 3
  - ALGOVINTAGE — old shipped algorithm2e copies (#920; synthetic unless named): release 1.16's `ruled` test reads
    `\algostyle` at load (`algorithm2e_sty.rs` ~359-362), so a later `\restylealgo{ruled}` closes ": " where pdflatex
    prints "Algorithm 1 …" (decide at caption time); a 2003/10/10 copy under `french` prints `##1:` without
    `\algocf@typo`, ours " : "; old copies' `\ifalgocf@procnumbered` / "Boolean algocf@func undefined" (0810.3203,
    0911.2801); prooftrees' bare `\forest … \endforest` is still a stub, its trees not drawn, one counted Warning
    (2606.20837, 2412.10588; a forest batch); 3
  - CLUSTFIXR — run 397's Error clusters' leftovers (#921-#923): `\documentstyle[PASJadd]{PASJ95}`'s `\draft`
    (PASJadd.sty:46; astro-ph0003107, astro-ph0002344; ~10 census papers): a small PASJadd binding or the shipped files
    read raw; pasj00's `\Published{}` (pasj00.cls:113; 0712.0877, astro-ph0701328) → `\lx@add@date[role=published]` with
    its own A/B; the `\@part` lock (`latex_constructs_rust_only.rs:146`, for KOMA) refuses jpp.sty:608-609's
    `\gdef\@part{0}`, a stored number (astro-ph0207068; ATPARTLOCK); astro-ph0107268 picks the dvips l3 backend where a
    minimal psfig file picks pdftex (DVIPSBACKEND; bisect); an old aipproc `\author{A, B, and C}` with many names gives
    `merged_creators` (astro-ph0011502, astro-ph0604126; AIPPROC-MERGED, frontmatter splitting); COPERNICUSINTRO is its
    own v0.8.1 row (DG 2026-12-09); 3
  - VERBARGR — `\verb` in arguments after #922/#924: where a binding pushes an argument back without its braces
    (`\multicolumn`, `\textbf`) the verb scan still runs to the line's end — `\multicolumn{2}{l}{x \verb+a+ y}\\ c & d`
    (an extra `&`), `Pre \textbf{\verb|x| y} post.` (4 Errors, text moved); astro-ph0108286 keeps its text: end the verb
    where the pushback runs out, or push it back with braces (VERBARG-NOBRACE); `\mbox{\verb|m| after}` pdflatex 1
    Error, ours 0 (VERB-MBOX); a `\verb` in a bigfoot minipage footnote pdflatex 5 `!`, ours 0, the leniency of
    fancyvrb's `\VerbatimFootnotes` (BIGFOOTMINIPAGE; defer); 3
  - PERPAGE — (from MANYFOOT) `\usepackage{perpage}\MakePerPage{footnote}` warns "`\c@pchk@footnote` is not a register"
    at every step: perpage.sty:68-75 makes `\c@pchk@<ctr>` a macro that LaTeX's `\@stpelt` runs, and our `\stepcounter`
    resets by register (Perl's `ResetCounter` alike). (a) a perpage binding with `\MakePerPage`/`\MakeSorted` as counter
    no-ops, as footmisc's `perpage` option; or (b) a kernel reset that runs a macro `\c@` the way `\@stpelt` does. Repro
    `perpage_make_per_page_reset_red.tex`; census 16 perpage, 14 `\MakePerPage` per 30k; 1
  - MFTITLE — (from MANYFOOT) a series note in the title block: `\title{T\footnoteB{x}}` becomes a `<pubnote>`, so the
    series counter does not step and the body's series marks run one short (pdflatex 1, then 2); a series note in
    `\author` becomes a `\thanks` and shifts the article's own marks (Bob's `\thanks` "‡" where pdflatex prints "†").
    The frontmatter honours `\@mpfn`, or series notes get a name it treats as a note but not the title's own. Repro
    `manyfoot_series_note_in_title_block_red.tex`; 1
  - MFNUMERAL — (from MANYFOOT; NCCNUMERAL) a given numeral mark is printed through the main `\thefootnote`
    (`numbered_footnote_mark`, `latex_constructs/mod.rs`): under `\fnsymbol` a series text marked 1 shows "∗" and
    nccfoots' `\Footnotetext{5}` shows "¶". It needs a kernel route for "a mark given, not a number", and for a series
    whether the class's `\@makefntext` prints `\@makefnmark` (2609.01974: nimeart.cls:2209 `\let\@makefntext\noindent`;
    a first attempt invented a "0" mark there). Repros `manyfoot_series_numeral_marks_under_fnsymbol_red.tex`,
    `nccfoots_given_numeral_mark_under_fnsymbol_red.tex`; 1
  - MFMATHMARK — a footnote text whose mark is set in math keeps the mark's TeX source as `mark` and gets no `<tags>`
    (`mark="$\dagger$"`, the page shows "$\dagger$" where pdflatex shows "†"); kernel-wide and Perl alike
    (`\renewcommand\thefootnote{$\dagger$}`, nccfoots' `\Footnote{$\dagger$}`). (a) deluxetable's `shown_mark` in
    `make_note_tags` (a Perl divergence, KPE entry) or (b) `<tags>` for `\lx@notetext` built from its mark. Repro
    `footnotetext_math_mark_shows_its_source_red.tex`; 1
  - MFTOCSTEP — (MANYFOOT2 review, pre-existing) a series `\footnotemark<X>` in a `\caption` or section title steps the
    series counter twice: `\lx@toc@copy@neutralize` neutralizes only the kernel's note constructors, so manyfoot's
    `\MFL@makemark` `\stepcounter` runs again in the toc copy ("Cap2" over a toccaption "Cap1"; since MANYFOOT the next
    `\footnotetextA` is marked "2"); pdflatex "Figure 1: Cap1", "1 SERIES-CAP". Any package mark macro that steps a
    counter in a moving argument; needs a `_red.tex`; 1
  - MFMARKSUP — (MANYFOOT2 review, base alike) a series `\footnotemark<X>` prints a plain baseline "1" (the kernel's
    `\@footnotemark`) where the PDF sets a superscript, and nothing links it to its series text; 1
  - XHTMLEXT — `--format=xhtml` without `--dest` gives `out_extension` "xml", not "xhtml" (`post.rs:1225-1234`; Perl
    `Config.pm` L408-420; GEMINI_ARCHIVE_2026-11-25.md L316, L347-348); 1
  - NULLDELIMPOS (after NULLDELIM, pre-existing since #373) — the fence retry (`balance_null_delimiters`) puts the
    stand-in for TeX's null delimiter at the formula's edge, not where the `.` stood, so `w\left.x\right)` reads
    `delimited-)@(w*x)` (the meaning spans `w`) and `\{x\mid x\left(y\right.\}` becomes `{ x | x ( y } )`, which
    fails to parse; when the retry still fails, its inserted nodes are unlinked but not freed (one small leak per such
    formula). Fix: place the stand-in at the null delimiter's `XMHint`; 3
  - EMPTYFENCE (low) — 1,269 empty, id-less OPEN/CLOSE tokens remain in a 635-paper sample from another mechanism (an
    absolute value inside `split`, 0803.0204; an aligned dual's content branch, `tests/parse/opfunction_arguments.xml`
    :1069 `|z_i|`); none is drawn (content side only). Find their source and drop or fill them; 1
  - PLACEACK — `\acknowledgments` inside an open float keeps its Error (cond-mat0108156); the float-out of OD #1099 in the
    acknowledgements constructor would fix it; 1
  - PLACET3 — an abstract that swallows the main matter (math0006149's unbalanced `\abstract{`, 1108.5171's brace-less
    `\abstract` with no heading, hep-th0110297) keeps its theorems as `ltx:theorem`, each with its "isn't allowed in
    <ltx:abstract>" Error (OD #1097, DG 2026-11-20); ABSFIX (in progress) ends such an abstract after its paragraph
    (DG ruling), which moves those theorems to the body. Repros `block-model/theorem_in_unended_abstract{,_group}`; 3
  - ABSOWNDEF — a document's own `\long\def\abstract{…}` is refused by the kernel lock (as Perl,
    latex_constructs.pool.ltxml:1150), so 1209.6193's abstract swallows the body; DG 2026-11-20: keep the lock; 1
  - ABS-ENV-OPEN — a `\begin{abstract}` never ended keeps the whole paper with its theorems and its Error
    (cond-mat9410055); net B covers command forms only; 3
  - IEEEROUTE-ABBREV — an IEEE affiliation note with "St."/"Univ." + capital, or a "D.S. Name" sentence start, keeps the whole note unrouted; 2011.08553 (probe p2).; 1
  - IEEEROUTE-CUTLIST — the content check does not read a note's routed contacts as one printed text (B3 cleared via B2c only).; 1
  - IEEEROUTE-PARTIAL — (REVIEEEB S2) 2204.03507: Torrisi's "also with INSTM" is routed while his main note "A and B, are with …" stays whole; fix: leave an author's "also with" note whole when an earlier note of his stayed whole, or accept the comma.; 1
  - SPCONF-BLOCKEMAIL — e-mail lines inside spconf's `\address` keep the whole block one unowned note: any
    `Line::Addresses` returns the block whole (`date_legend.rs:657-659`, the fail-safe of c9b7845ce4d; placing them
    needs an owner rule stricter than `listed_address_owners`, which misread 1802.09371's "Aline, Roumy"). Reach
    (measured 2026-11-26, Gemini REACH2, checked): 20 of 154 spconf papers in 30k, all 20 defective, ≈ 1.9k
    (1108.4168, 1411.0283, 1710.10574, 1802.09371, 1810.08135, 2102.09114, 2407.20176; 1909.01754 also has 0 creators); 3
  - DATELEG-LEGEND — (DATELEGb) the legend-note rescue was CUT: 1507.08926, 2508.05506, 2404.15649, 2602.04557 keep their legend notes unrescued.; 3
  - DATEICML-COPY — a paper's icml copy that edits `\icmlEqualContribution` is not followed: the binding's own
    text becomes the starred names' note (RED `package-bindings/icml_copy_equal_contribution_text_is_the_copys_red`;
    2305.19982, 2402.12048; about 10 of 294 icml papers); 1
  - DEFINERLIST — one shared, public list of LaTeX and TeX definers in `latexml_engine`, read by meaning, for
    `icml_support_sty.rs` `NOT_COPIED` and `frontmatter_stores.rs`'s private `WRITERS`, `COMMAND_DEFINERS` and its
    setter reader's lists (the DATEICML writer's option (a)); 1
  - WILEYCORRES — WileyNJD-v2/WileyASNA/MRM `\corres{*Name, address, \email{…}}` stays a free `note role=corresponding`
    beginning with the typed `*` (1903.08928, 2003.04316, 2102.05937, 2201.01977, 2307.09820, 2412.06516, MRM
    2509.13644; ≈ 1.6k corpus-wide); the binding shape of DATEICML with the glyph as label. DG 2026-11-26: the
    starred author's corresponding note (mark ∗, the typed `*` as its label; the e-mail on that author by spelling),
    on DATEICML's legend mechanism; 1
  - MLSYSNOCREATOR — an mlsys paper emits 0 creators (2601.11589); 3
  - DATEMACRO — DATELEG NOT DONE (the `\@date` store / date macros; detail not given beyond the ID).; 3
  - AUTHORNLABEL — DATELEG NOT DONE (detail not given beyond the ID).; 3
  - SETCOPY-FLAG — (OD #1078) a store the class's replayed setter changed, handed whole to a frozen setter copy (`\orig@author{\toc@authors}`), reads as no events of the copy's block: each name is written as plain text with the per-name Warning "a name its events don't spell" (names correct, markup lost): tocbase 1811.06821 ×3, 1811.11810 ×3, 1904.05269 ×5, 1905.07135 ×4, 2311.03341 ×4; `setter_copy/tocbase_shape.tex` pins W=3 (`perfect_kernel_batchsetcopy::a_copy_in_an_end_code_takes_the_class_list_once`); fix: the copy's call reads the store's digested names as its own events; Reach (census 2026-11-24): 3/30k ≈ 279 papers; 3
  - SEPTEXT — mark separators `;`/space are not read; with the `\lx@sup@request@affiliation` digestion-path record and authblk `\author[1,*,\textdagger]` † landing on the block.; 3
  - MARKGONEXT — the reading side's `mark_goes_next` (`lines.rs`) still uses source distance where the emitter decides by TeX gap widths (nearer name, tie → next; DG ruling); converge later.; 3
  - UNMARKEDDUP — identical unmarked author-note copies print twice; wait for a real witness on the int head (2602.18802 is already marked); the exact fix is identity (issue #893 Option A idref), not text.; 3
  - OWNLEGGLYPH — an own-legend `\thanks` printing another counter's glyph is not kept by its author (b6; 12 corpus papers; pre-existing; OD #1068).; 3
  - COMBLEG — a note that legends several of the names' marks should be the block's note (whole text, every carrier's mark linked, margin/after the block), never under one author nor split ("Correspondence to: qw281@" follows the ‡ clause but is Wei's); ‡ unlinked today; low priority, reach unmeasured (census 30k).; 3
  - DOCROLES — OD #1063's document-level notes: dates (and other roles) shown behind a role census; role=altaffiliation is not in `f:document-note-shown` (post-merge).; 3
  - AUTHBLKINK — (INVDAG S3) authblk ink residual; detail not given beyond the ID.; 1
  - P1-LOGOS — (stretch, DG run 391) 2610.22523's `#p1` is left holding only the logo images once its affiliations are extracted — delete a paragraph emptied by extraction (or one of graphics only that the class's title block owned).; 1
  - QA61-STORES — QA61 D1 post-merge: (a) K11's `store_lines` readers keep the top-level-line hole (RED `table_store_in_a_top_level_line_with_another_value_red`; base leaves "E-mail: , tel. 555"); (b) `\lx@replay@records` for K11's handed stores (`note_store_handed`) takes a label's first match; (c) RED `offtable_store_moved_leaves_the_rest_of_its_line_a_paragraph_red` ("(corresponding author)" left a paragraph); D2/D3 (unlabelled printed stores; keywords/classification as `ltx:keywords`/`ltx:classification`) await rulings.; 3
  - BLOCKPLACE-DECL — (landed 2026-11-26, pk/BLOCKDECL) bmvc2k `\addinstitution`, bytedance_seed `\affiliation` +
    `\contribution`, wlpeerj `\affil` + `\corrauthor`'s e-mail (held to `\maketitle`) and sn-jnl `\presentaddress`
    declare their under-the-names notes (OD #1074); a document-level `contribution`/`present-address` note shows as a
    line (#1063). Residual REDs: `snjnl_present_address_line_keeps_its_heading_red` (the class's "Present Address:"
    heading, sn-jnl and WileyNJD per version; 2504.05630), `snjnl_unmarked_note_before_any_name_above_present_address_red`,
    `wlpeerj_corrauthor_second_creator_red`, `bytedance_marks_link_names_and_lines_red` (labels and marks lost:
    2506.15211, 2511.06346); 1
  - AUTART-RESIDUAL — (BLOCKPLACE-AUTART landed 2026-11-27, pk/AUTART: the names line's separators dropped through the
    separator query `separators_only`; `\thanks[label]` linked as elsart's; guard
    `perfect_kernel_batchblockplace::autart_names_line_and_thanks_labels`) left: the keys of `\author[a,fn1]` request no note
    and `\corauth[label]` reads no label (autart.cls:1109, :912-913; RED
    `autart_author_key_and_corauth_labels_request_their_notes_red`; 0 of 23 census papers); a mark typed after a name call
    (RED `autart_mark_typed_after_a_name_call_red`, 1307.6041, 2410.23435); `\ead[url]` (RED `autart_ead_url_option_red`);
    an unrequested labelled `\thanks` holds the nameless block creator (2008.08913, 2212.04396, 2406.13374, 2410.23435,
    2511.15034; FIDELITY_CHARTER's block-creator rule, the review's recommendation; the PDF prints an unmarked note); 1
  - AAAILABEL — (landed 2026-11-26, pk/AAAILABEL, 4 rounds) aaai's labelled `\affiliations` lines are the marked authors'
    affiliations and contacts (~95 % of modern aaai papers); the displaced-setter route's address rules mirror the API's
    for every class: numbered (`\and`) entries get neither the doubt nor the closing move, an unread piece goes ALONE to the
    block (`addresses:block`, `_unread`), never by bare position (DG, after an advisor study); the `affiliations` row is
    the displaced route's only (`DISPLACED_ONLY_SETTERS`, the lpor2014 stopgap). Cost +1.85 % on aaai papers (accepted, DG).
    Residual REDs: `aaailabel_closing_line_led_by_an_untagged_word_is_the_blocks_red` (an `Internet:`-led closing line goes
    to the last label's carrier), `k11_institute_store_numbered_in_the_page_foot_goes_to_every_author_red` (pre-existing:
    K11 cannot see `\and` numbers a page foot prints; the real lpor2014 shape reaches the displaced route), routed lines
    drop their `\label`s (`p/t17`, `p/t18`), the one-left elimination row, the nested-brace title-page Warning pair
    (2412.03107), a lone address under one label keeps its comma (`p/t20`), and the single-cutter item (the route hands
    its list to `entry_calls` once that learns "an unread `@` line continues no entry"); 2
  - ARYMATHROW (DG 2026-11-26: a named exception to the math park) — a math `array` keeps an empty `XMRow` at every
    `\hline`/`\hdashline` (Perl keeps every inner row of a math alignment, Alignment.pm:768-769), and its `tex=` shows
    `\hdashline\cr`; text tables prune it. RED `alignment-bindings/math_array_rule_keeps_an_empty_row_red.tex` (found by
    the arydshln port, upstream PR 2889's expected output has it too). The same cause opens an empty row at a
    `\noalign{\vskip…}` (AmS-TeX's `\vspace`) in `matrix`/`cases`/`align` (Gemini NOALIGNROW.1): `normalize_prune_rows`
    (`alignment/normalize.rs` ~:527-532) keeps every inner row of a math alignment, pseudorows included; one condition
    (`!is_pseudo`) prunes the skippable `\noalign` rows, moving their rules and space to the neighbours, while an
    author's empty row and a `\noalign` with content stay. Reach by Gemini's sample of 2,500: a math-env `\hline` 57
    (2.3 %), a math-env `\noalign` skip 16 (0.6 %). Many goldens move (`arydshln.xml`, `perfect_kernel_batchw4`); 2
  - TITLENOTELAST — stopped, no binding, post-release: sig-alternate/acm_proc_article-sp title note order; 1003.2281 (70 census papers).; 3
  - JASAPACS — stopped, no binding, post-release: JASA PACS notes; 0803.0204 (4 papers).; Reach (census 2026-11-24): 3/30k ≈ 279 papers; 1
  - REVGRIDWARN — REVTeX twocolumn grid Warning wording; post-release.; 1
  - ICMLSTY — the bundled icml sty notice text (INVDAG row; detail not given beyond the ID); icml `*` marks collide with LaTeXML.css's blue "*" author-notes trigger (S3).; 1
  - TITLE-NOTE-SPACE — the title's pubnotes span sits inside `<h1>` with no whitespace before it, so the heading text (copy/search/accessible name) reads "ActionsThe work of…" (1207.6084); add a space, or lift title notes out of the h1 as the `_meta` pubnotes are (html_feedback#6886).; 1
  - CSSHL-scroll — copying at an off-screen margin note gives no hint (the shared-copy highlight, fix/shared-note-copy-highlight 466a511ac51; ar5iv-css c9b1e99).; 1
  - PNOTEAR — revPNOTEA: DRY `LaTeXML-structure-xhtml.xsl:710-728` (titleless head block) with `maketitle`'s tail (:472-498) as one named template; a titleless document's never-printed `\date{\today}` shows the conversion date (1504.03307, 2510.21368; titled-without-`\maketitle` the same); 1112.0709's two `role="journal"` pubnotes (`\jname` + raw IAU-TrA header); a titleless `--splitat=section` document shows "Date:" on every page and links the root as `TEMPORARY_DOCUMENT_ID` (base the same).; 3
  - TILDEFN — a `~` in a file name becomes `\lx@NBSP` (`latexml_engine/src/plain_constructs.rs:472` overrides latex.ltx's `~`, which is a literal `~` inside `\csname`, latex.ltx:9413-9419, and in file names, :19727-19730); `\input{a~1/child/body}` / `\subimport*{…/a~1/…}` → `Error:missing_file:a\lx@NBSP1/…` where pdflatex reads the file (Perl errs too); fix: define `~` per latex.ltx (protected; literal inside `\csname`) and have `\lx@set@path`/`\lx@append@path` use `gullet::expand_as_csname_text` — changes Linux output (`gullet.rs:3794` maps `\lx@NBSP` to U+00A0 in label names, CLUSTER-NBSP) — SHARED, MED (found by the Windows triage: 8.3 short names carry `~`); 3
  - CURCTRA — aliascnt: `\@currentcounter` gets the root counter (`thm`) where latex.ltx gives the alias (`lem`) (`latexml_core/src/binding/counter/dialect.rs:1150-1162`: when `is_counter_alias(ctype)`, define from `ctype`; pdflatex `[a:thm][b:lem]`, ours `[a:thm][b:thm]`); llncs `\@spothm` same path; readers zref-counter and zref-clever's type; NITs: `ExplodeText!` makes `@` catcode other where `\edef` keeps it a letter (`\ifx` on `ALG@line`-like names), the repro headers cite unbtex.cls:485-493 where the `\AddToHook{label}` is at :495 (revCURCTR); 1
  - FMLISTNOTE — REGFIX residual (revREGBINDb): plain (non-`\footnotetext`) text in a class's title-page list is typeset as a body
    paragraph after the frontmatter, where pdflatex prints it in the title block and FIDELITY_CHARTER.md:168 puts unclaimed title-page
    text at the block as an `ltx:note` (2606.06621 "contributed equally", 2605.22682's preprint box, elsarticle's cnf line; minimal
    acmart `\g@addto@macro\@authornotes{Plain text.}`). Fix: route it through `hand_net_stores`' block note
    (frontmatter_stores.rs:5617); a note holding `\par`/`\vbox` material is the design step. Content kept (formerly lost with an Error).; 3
  - REHEARSER — REGREHEARSE residuals: a line-broken ORCID iD (`orcid.org/0000-0002-⏎9546-4195`) keeps the line end as a glyph
    (2503.20847: an honest 3-word missing + 3-word excess Warning) and its surnames' case (PDF fidelity); five creators sharing one iD
    in different spellings warn 6 lost words (synthetic, `revREGREHEARSE/p2/c.tex`: placed links count once per target). LOSTA's two
    rehearsals without `author_markup_begin` stand.; 3
  - DOIURL — idea, not scheduled (DG 2026-11-16): auto-enrich URL markup that links to a DOI (`doi:` text, `https://doi.org/…`) into
    the DOI link a binding's `\doi` would make; witness 2606.22730 (imsart over OmniBus, whose body `\renewcommand{\doi}` keeps
    the text unlinked, as pdflatex prints it).; 3
  - MUTOOLPCT — a `%` anywhere in the destination path is read by mutool's `-o` as its pattern (`pct%20draft` → `%20d`): every vector SVG, page 1 too, silently falls to pdftocairo (pre-existing; revMUTOOLFIX); fix: run mutool with `current_dir` = the private temp dir, `-o page%d.svg`, an absolute `source` — post-cutoff; 1
  - SVGSIZE — mutool's unitless SVG root size is read as CSS px (`latexml_core/src/util/image.rs:1784`) while pdftocairo's `pt` is 4/3 larger, so an unsized or `scale=`d vector image shows at 595 px for A4 under mutool vs 794 under pdftocairo (since D4 UNITS a
    `width=`/`height=` one is right: `scale=0.5` of a 200x100 bp PDF is 100x50 px under mutool where its box is 133x67) — which converter ran decides the intrinsic size (pre-existing; revMUTOOLFIX P2); decide the intended unit (TeX bp → CSS px at 96/72) and apply it to both — post-cutoff; 3
  - BINDFID — the long-term binding standard (DG 2026-11-20: "we *eventually* want very principled and complete
    bindings for each .cls and .sty that requires non-trivial semantic mapping … incrementally, as our sprints allow,
    while working on improving arXiv's fidelity and satisfying user reports"): a binding that stands in for a real file
    reproduces the file's observable effects — the files it loads or marks loaded (thmtools' four subpackages), where
    each command is legal (amsfonts' `\newsymbol` is a body-legal `\global\mathchardef`, not the preamble-only
    `\DeclareMathSymbol`), each macro's shape (a stored value vs a macro with parameters: EDP's `\@subjclass`), the
    definitions of the mode it runs in (amstex.sty under `\documentstyle` has no `\matrix@check`), and its own package
    loads with their options (natbib from elsarticle/acmart/jmlr/jheppub; no invented loads, as cvpr's was). A binding
    that reuses another binding's definitions calls them as Rust code and never loads a file the real one does not load
    (DG 2026-11-21: "reuse as Rust code, without the side effects of declaring auxiliary package and class bindings as
    loaded"; Perl's emulateapj.cls → emulateapj.sty and svjour3 → svjour shortcuts read 1305.6912's and 2110.05134's
    shipped copies; REGFIXH), while every file the real one loads itself is loaded as a real load, with its options and
    a shipped copy read (DG: "we still want to faithfully load LaTeX dependencies that the original packages and classes
    load themselves"). Witnesses:
    the v0.8.0 regression check (PR #958 and the REGFIX-D/E batches, ~430 papers). Steps: extend
    `tools/perfect_kernel/binding_conformance.sh` to compare a binding's loaded-file marks and preamble-only commands
    with the real file's; then audit the bindings in order of arXiv reach; 5
  - LOCKSIDEFX — one principled rule for what a refused definition defines on the side (an `advisor` design study):
    the definition lock (D1; OD #482, #500, #568) refuses a paper's redefinition of a kernel or binding command, and
    with it the helpers or counts that redefinition sets — mlbib/astron/ACM `\citeauthoryear` inside their own `\cite`
    (per-shape rule `label_macros_from_refused_cite`, OD #88; PR #958, REGFIX-F), amsppt copies' self-redefining
    `\title` (outer accepted, inner refused: an endless recursion; REGFIX-D), a replay's local change to an existing
    switch (REPLAYSWITCH). (bullsrsl's author count was not this: the kernel's store overwrote the class's own
    `\@author` helper, REGFIXG.) Replace the per-shape rules with one mechanism; 5
  - SHIPPEDPKGSCAN — dependency scans still made before a copy is read: `shipped_class.rs` `require_shipped_packages`
    (~213, it chooses the binding's defaults) and `require_package`'s after a raw read (content.rs ~4215, a near no-op
    by the executed-set gate ~4828). Perl never scans a file it reads (Package.pm:2696, :2732); sn-jnl and optica follow
    TeX's order since REGFIXU (OD #1130); 3
  - STARTALIGNGRP — `\start@align` under a document's renewed `{alignat}` ended by its own `\math@cr\black@\totwidth@
    \egroup\egroup` (eqndefns-left: 2601.10843, 2602.04048): Fatal Recursion → 3 Errors, still an empty document; open
    the alignment in a group a plain `\egroup` closes (repro alignment/start_align_under_redressed_alignat). rc2 2026-11-23: no longer Fatal, but 2601.10843 keeps 1,328 of pdflatex's 15,212 words (63 Errors). Deferred, decided by difficulty (DG 2026-11-23); Reach (census 2026-11-24): 3/30k ≈ 279 papers; 3
  - PDFSTRGAPS — hyperref PDF strings against pdfinfo: `\cite[p.~3]{k}` → `[cite][k, p. 3]`, `\footnote[3]{n}` →
    `3]n`, `\hspace{1em}` → `1em`, `\textcolor{red}` keeps `red`, `\fontsize{9}{10}` → `910`, `\raisebox{1pt}` keeps
    `1pt`; no "Token not allowed in a PDF string" Warnings (OD #824); a plain `\edef` of `\xrightarrow` still Fatal
    (pdflatex 3 `!`; KNOWN_PERL_ERRORS #1302); a macro used in hyperref's package options before its `\newcommand`
    stays an ERROR stub; 3
  - INLSCAN — OD #1079's rule (an inline constructor that sets authored text starts the paragraph, #909) is applied by a
    scan that cannot see imperative (`sub`-bodied) constructors or ones opening with a non-inline element: a follow-up
    scan for full coverage; algorithmic/algorithmicx's `\hfill` stand-ins do not enter horizontal mode as TeX's `\hfill`
    does (ALGHFILL; no loss seen); 3
  - PHANTOMPAR — (Perl-shared) `\phantom{Y} starts here.` / `\vphantom{Z} starts here.` glue the next word where TeX
    starts the paragraph (latex.ltx:15617 `\leavevmode@ifvmode`), and `enter_horizontal` alone would drop a paragraph a
    phantom alone holds (`isSpace` whatsits in `repack_paragraph`, Perl `repackHorizontal`): (a) `\phantom`/`\vphantom`
    dispatch like `\hphantom`, a restricted-horizontal text branch with enter_horizontal (the code of the 2004.10048,
    2605.21158 witnesses), or (b) the repack keeps a paragraph whose only content is a phantom box; RED
    `paragraph-mode/phantom_starts_the_paragraph`; 3
  - RESTATEKEY — thm-restate residuals: the `restate=` key's `\x*` prints the first number where pdflatex reads the
    last from the `.aux`; `restate=` on a wrapper environment unprobed; 2609.31596's `\renewcommand{\thecorollary}
    {\ref*{#1}.#2}` ignored (theorem numbering, "Corollary 9" for pdflatex's "8.1"); 1
  - AMSDEPOSIT — amsart's `\@settitle`, `\@setdate`, `\@setsubjclass`, `\@setkeywords`, `\@adminfootnotes`,
    `\@setcopyright`, `\@maketitle@hook`, `\@cleartopmattertags`, `\thanks@warning`, `\@setcontribs` are undefined in
    `ams_core_cls.rs` (Perl's neither), so a document's own `\@maketitle`/`\maketitle` deposit that calls them is
    dropped with an Info ("raised 4 error(s)"); in REGFIXX's 200-paper census ~128 redefinitions call `\@settitle`, ~70
    `\@setdate`, 84 `\@maketitle@hook`. Defining them faithfully changes output (an empty `\@date` gives "Date: ."):
    (a) define + A/B the deposit population, (b) define but keep the deposit dropped while the frontmatter owns the
    fields, (c) leave — DG ruling; 3
  - CHROMEGATHER (post-0.8.0) — Chrome sizes a `display="block"` `<math>` to its ink alone, so `gather*` rows sit 11-13
    px apart (no line strut), inside or outside a cell; Firefox gives 19-21 px. Options: a minimum line height on
    equation cells holding block math, or `display="inline"` for per-row math in equation tables; 1
  - EQNSPANRESID (post-0.8.0, #972 residual, OXIDIZED_DESIGN_DIVERGENCES #1135) — in the span form (a display in a `p{}`
    cell, `\parbox`, minipage or note) `colspan`/`rowspan` do not span: an `\intertext` splits the column grid, and a
    `leqno` tag cell (`rowspan`) covers only row 1, shifting rows 2+ one column left (minimal: `align` with `leqno` in a
    minipage); a `::before` table-cell on the following rows is a cheap fix. Also an inline text blockarray with fences:
    its fence cell (`span.ltx_rowspan`, `position:absolute`, LaTeXML.css:480-481) misaligns the rows; no words lost; 1
  - TITLEPAGEALIGN (after ACMTEASER) — a cover `wrap_as_titlepage` synthesizes still demotes a centred `logical-block`
    to `block` (`normalize_titlepage_layout_children`, #244), so its paragraphs lose `align`, while a real
    `{titlepage}` now keeps the logical-block (S14). Make the synthesized path keep it; needs its own A/B; 3
  - SCANFLAGS-SUBTREE (after 0.8.0, nit) — in release builds the per-page index/bibliography flags come from Scan's own
    walk (the XPath probe is a `debug_assert`); Scan does not descend `ltx:Math`, `ltx:rawhtml`, `ltx:navigation`,
    `ltx:bibentry`, so an `ltx:bibliography`/empty `ltx:index` under one would skip MakeBibliography/MakeIndex on that
    page. No witness; document the limit by `last_page_placeholders` or fall back to the XPath; 1
  - LOCALREPLACE-ANCHOR (after 0.8.0, doc nit) — `rewrite.rs:806-813`: under the opt-in `local_replace`, a closure that
    moves the anchor sibling leaves the inserted nodes at the parent's end. None of the four opted-in rules touches
    siblings; one line in the `local_replace` doc; 1
  - SPLITDOMNS — the whole-DOM split (`latexml_post/src/split.rs`) loses a page's non-`ltx` namespaces: xy-pic's svg
    inside math raises `malformed:namespace` Warnings (1502.06095: 344, 1609.07593: 1,377 under `--splitat=section`)
    and 2606.28974 loses an `aria-hidden`; the streamed split, the default for split runs since OXIDIZED_DESIGN_DIVERGENCES
    #1133, gives the unsplit pages. Reached now only with `LATEXML_POST_STREAM_SPLIT=0` and the streamed split's
    fallbacks (a late navigation, resource, root date or `<?latexml?>` PI; a nested `ltx:resource`); 2
  - PARTUP — a split `\part` book's chapter pages carry no `up` link to their part page, which Perl's carries
    (pre-existing, seen while pruning the head links, OXIDIZED_DESIGN_DIVERGENCES #1134); 2
  - SPLITFIXR — SPLITFIX's residuals after SPLITFIX2 (pages named in document order on both paths, a climbing
    `labelrelative` name resolved lexically, messages relative to the destination; KNOWN_PERL_ERRORS #1329 names the
    split trigger; witness 1502.05726): (d′) under EPUB the outside-the-destination Error still prints the sandbox
    `/tmp/.tmpXXXX/OPS` as the directory: print it in the package's frame (`OPS`), not by making the sandbox the site
    directory as Perl's archive mode does (`LaTeXML.pm` L206/L210), which would move the boundary to the sandbox root;
    (f) SPLITCASE: on a case-insensitive filesystem `\label{Intro}`/`\label{intro}` still collide (the issued-path
    key is case-sensitive; unprobed); (g) SPLITRELDOTS: `\label{sec:../../x}` under `labelrelative` gives
    `out/sec/x.html`, Perl `out/x.html` (the name is collapsed before the parent's is stripped; links resolve);
    (i) 1801.04036 under `--splitnaming=label`: whole-DOM W=1548 (1531 `malformed:namespace`) vs streamed W=17 (base
    alike); (j) `\label{..}` is flagged as climbing though its page `out/S1/...html` climbs nowhere (harmless; the
    `...html` name is Perl's `pathname_make` too); (k) Perl 0.8.8 stalls past 200 s on `--splitpath='//ltx:p |
    //ltx:p/ltx:text'` after its default-ID conflict Warning (a suspected Perl hang, unconfirmed). The index and
    bibliography pages go through the namer (checked; no per-letter pages exist); 2
  - LTFILLCAP — a longtable caption pdflatex prints only on continuation pages still shows when the group that is
    shown has none: a `\caption` only in `\endhead` with an uncaptioned `\endfirsthead`, or a `\endfoot` caption
    with an uncaptioned `\endlastfoot`, gives "Table 2: …" where a one-page pdflatex table has no caption
    (`longtable_sty.rs` ~150-169, the fill-in from another group; base and Perl alike). Fill in only when the shown
    group is absent, not when it is present without a caption. Found by the FILL1 review and Gemini Neon (R3,
    2026-11-25); probe `lt2.tex` tables 2 and 3; 1
  - NOTETAGSWS — a footnote pop-up's text starts with an extra space: the core XML is re-parsed before post (the spill
    handoff) and the indentation inside `<ltx:tags>` survives `xsl:preserve-space elements="ltx:note"`
    (`LaTeXML-meta-xhtml.xsl:37`); Perl's own two-step `latexmlpost` on the same XML does the same, only `latexmlc`'s
    in-memory path avoids it. `<xsl:strip-space elements="ltx:tags"/>` (tag elements only); every footnote's HTML
    changes; 1
  - IDXSTARPART — an index entry inside a `\chapter*` of a book with parts reads its locator as "Part I" (Perl alike;
    Nasser workflow check 2026-11-25, drained repro `idx_unnumbered_chapter_tag`); 1
  - ENDDOCRES — `\end{document}`'s residuals (REGFIXJ): an environment open at the end is Perl's Warning where TeX's
    `\@badend` errs (ENDBADEND; the standing rule says Error: count the corpus first); `enddocument/info` and
    `\AtEndAfterFileList` never run, nor a package's (non-top-level) late-hook code (ENDINFOHOOK); raw ltxgrid's
    output-routine messages (`\do@output@MVL`/`\do@output@cclv`) never fire (LTXGRIDMSG, LTXGRIDOUTPUT; 2401.03827:
    empty `ltx:p`s at the end, the document's own afterlastpage/afteraux code dropped; option: a no-output stand-in in a
    binding); a hook that detokenizes the grabbed tail prints `“lx@enddocument@tail` where pdflatex prints
    `“@kernel@after@enddocument` (ENDTAILNAME; name the slot after latex.ltx:15258's); a hook that drops what it grabbed
    before `\@checkend` drops `\lx@enddocument@tail` with it, so its `\clearpage` adds a `<pagination>` (ENDTAILDROP;
    synthetic, repro `expansion-primitives/enddocument_hook_scan_drops_the_tail.tex`, OD #1107); `\deadcycles\z@` before
    `\@@end` would let ~40 papers' `\patchcmd\enddocument{\deadcycles}` (quantumarticle.cls, cedram.cls) succeed
    (DEADCYCLES; its own A/B); 3
  - BINDRES — the binding fixes' residuals (REGFIXH, REGFIXI, REGFIXK, REGFIXL): no harvard binding (HARVARDCITE; Perl
    none; 17 IUCr papers; 2504.07452's `\citeasnoun` prints a bold "?", "[]" before every bibblock, keyless bibitems;
    2505.20965; option: a thin binding routing `\citeasnoun`/`\citeyear` to the kernel cite); emulateapj's `\textwidth`
    is 345pt where emulateapj.cls:334-335 sets 7.1in and `\columnsep` 0.3125in (EMULATEAPJWIDTH; 1612.09425's f1:
    pdflatex ≈231pt, ours 155pt; 0812.1578; its own A/B, it moves every emulateapj paper's widths); `[epj]{svjour2}`
    papers never get the EPJ panel page (SVJOUREPJPANEL; hep-ph0608235; svjour_cls.rs:82 `is_document_class("svjour")`);
    BINDFID's audit list: aas_support (aas_macros, deluxetable), svproc (aas_macros), paspconf (aaspp), emulateapj's
    base class aastex (the real one is REVTeX), sv_support's unconditional natbib (svjour3.cls:68 only under its
    option); `\meaning\text` shows `\lx@text` where pdflatex shows `\protect \text ` (OD #1104; robust needs the lock to
    hold the inner `\text␣`, OD #568); `\bibitem[\lab]` with an argument-taking `\lab` (BIBLABELARG; pdflatex 2 errors,
    we 0 and cite `[L]`; mnras's `\citeauthoryear` label: pdflatex 2 errors, one per `\write`, we 1;
    `$\frac\text{a}{b}$`: pdflatex 37 errors, we 0 with `tex="\frac{\text{}}{a}{b}"`); ulem's `\ul` runs through an
    `\end{…}`/`\endgroup` at its depth and past a closing `$`, and a cell-end-closed line loses the cell's right border
    (pdflatex fatal; RED repros under `loader/ulem_declaration_*`), and a document's own underline macro through
    `\useunder` in a `\multicolumn` still errs; breakurl's `\burl` URLs print as sans text without a link, as pdflatex's
    `.bbl` fallback since REGFIXU (2403.06633; a binding `\burl` = `\url` would be a surpass); 3
  - BIBLISTRES — (BIBITEMLABEL2 review, all pre-existing; base the same or worse) thebibliography residuals: asl
    citations print their keys ("[Ku:Book]" where the PDF prints "[Woo10A]"; 1005.4193, 0907.5495, 2108.03574) and a
    custom `\my@lbibitem` writing `\bibcite` leaves its cites unresolved (1211.3435 "[Oseledets]", PDF "[Os]");
    emulateapj's `\def\@biblabel#1{\relax}` entries get [1], [2] where the PDF prints none (1503.02542); mnras prints
    labels 1/2/3 and "[1]" cites where the PDF has none and "(1)"; a bare `\item` after natbib's `\bibitem` is [2],
    pdflatex [1]; math in a tag label is upright text and `\color` in it is lost (1609.04957, 2402.14816; lists alike);
    a bibblock keeps the label's trailing space where `\@item` ends in `\ignorespaces`; 2108.03574 gains stray
    asl-internal entries; 1
  - LASTBOXROW — `\lastbox` takes a whole alignment, not its last row (tex.web §1080; rows §799, §810): easytable's
    per-cell peel collapses into one cell holding the whole table, so its rules don't line up; 3
  - FUPA — after rc1 (DG 2026-11-20): the loader follow-ups of #945 and #947. A user `.rhai` for a name reached on the
    provides route (PROVROUTE: the paper ships `mylipics.cls` with `\ProvidesClass{lipics-v2021}`) still has the
    renamed copy read after it (`loading_for_a_provides_route`, `content.rs`, never asks `state::local_binding_file`);
    `\IfFileExists{mypkg.sty}` with only a user `mypkg.sty.rhai` answers false (`binding_counts_as_file`), where Perl's
    `FindFile` finds any `.ltxml` in the search paths; `DeferredNote` state unit tests (an empty load, log then decline,
    `catch_unwind` inside a printed and an unprinted note, silenced notes); a dispatcher that logs and then declines
    leaves a phantom `(Loading X... )` (Perl's `FindFile` runs before `ProgressSpinup`); a `.tex` binding's note names
    the raw file (`(Loading epsf.tex... )`); 3
  - MSCINFER-AMSPPT — amsppt keeps one global `\lx@ppt@year`: a second topmatter re-stamps the first classification
    after its Info was logged (RED `sectioning-frontmatter/amsppt_msc_edition_two_topmatters_share_one_year_red`), and
    two `\subjclass` in one topmatter are both kept where TeX prints the last; one year macro per call; 1
  - MSCINFER-COUNT — when the class keeps the author's renewed label, the whole label is passed as the print, so
    `note_info_counted` counts its words as accounted-for losses though they still print (it could mask a real
    lost-word Warning); count nothing when the name is kept, and say in the Info that only the scheme follows; 1
  - MSCINFER-RENEW — a `\subjclassname` renewed after the call names what `\maketitle` prints, but the scheme keeps the
    call's edition (RED `msc_edition_renewed_after_the_call_names_the_scheme_red`, 0811.1789); 1
  - MSCINFER-DATE — arXiv single-file sources arrive undated (an unzip-restored "no time" entry reads as 1980 and is
    dropped below 1991, `source_date.rs`), so the era rule seldom applies and the corpus takes DG's oldest-edition
    fallback (2026-11-26): math9909024 → 1991, hep-th0307062 → 1991 (its era's 2000), 1504.02453 → 2000 (its era's
    2010); `source_date` should treat a 1980 zip entry as undated rather than rely on the 1991 floor; 2
  - HALIGNREVERT — no guard reaches an alignment reverted during its own absorption (`self_referential_alignment`,
    tex_tables.rs ~933-941; the old panic-recovery path, whatsit.rs ~355-362): a shape that still does is owed (OD #1167
    Residual); 1
  - YTABNODE — a Young diagram set in a pgf node renders as the running-text diagram, boxes 21.86×25.32 against
    pdflatex's 15.53×15.6, so 2509.03390 Figs. 1–2 and 1909.01257 Fig. 1.2 overlap their labels (content kept; OD
    #1167); owned by the ytableau binding batch; 2
  - WIDETABLELEFT — base CSS: a centred table wider than the screen starts past the page's left edge, where no scroll
    reaches (issue 972's longtable 17 px at 375 px, 1805.00336 126 px, 2001.07938 220 px; RED
    `block-model/wide_longtable_past_the_left_edge_red`, from 0.8.0-rc6's GROWBASE review); 1
  - FLEXCELLGROW — base CSS: a minipage figure panel in `.ltx_flex_cell` grows to its display but the flex cell does not,
    so a wide display overprints the neighbour panel's caption (pre-existing, not a Grow regression; the flex cell holding
    such a box needs `min-width:min-content`; GROWBASE review probe `fig.tex`); 1
  - ESCAPECAT — no token carries `Catcode::ESCAPE`, so tests on it are dead: `siunitx_sty.rs:488` never adds Perl's
    `T_SPACE` after a matched control sequence (siunitx.sty.ltxml:207; fix with a `\num` A/B, `tex=` spacing moves);
    `amsmath_sty.rs:1105`/`:1114` redundant, `tex_character.rs:232`, `latexml_sty/mod.rs:199` unreachable arms; 1
  - ROUTESCAN (after REGTAILC) — `converter.rs::begins_document_in_pdf_branch` (OD #1154) misses a switch right after
    any control word (`\makeatother⏎\ifpdf⏎\begin{document}`, likely IEEEtran's `\IEEEoverridecommandlockouts⏎
    \ifCLASSINFOpdf`): block only after definers and prefixes (`\newif`, `\let`, `\def`…, `\global`, `\expandafter`,
    `\providecommand`/`\newcommand`); `uncommented_code` does not strip comment.sty `comment` environments, so a
    `\begin{comment}\ifpdf\end{comment}` flips the route (also the figure cue, `has_latex_cue`); two nested unclosed true
    conditionals before `\begin{document}` give `Error:expected:\fi` + Fatal where pdflatex typesets with two
    "incomplete" warnings (pre-existing). Probes `tmp/rv/route/t07, t08, t15`; 3
  - ROOTTOCSPLIT (after 0.8.0, pre-existing) — a split root page's run TOC comes out as several `<nav class="ltx_TOC">`
    lists (Preface / Pt1 / Pt2) where Perl has one; both split paths, before and after SPLITPARENT; 1
  - LUAERRSEV (after 0.8.0) — a document Lua chunk's runtime error is an Info (`pdftex.rs:118-123`, `luacode_sty.rs:64`)
    while lualatex stops with rc=1; LUAEXEC2 escalates only a chunk that carried a sandbox refusal. Decide whether every
    chunk runtime error is an Error (texlua lacks LuaTeX's node/font libraries, so measure the Error flood on the manual
    sweep first); 1
  - BABELTILDE (after 0.8.0, pre-existing, Perl too) — under babel, `x~y` gives "x y" with an ASCII space: babel's `~`
    shorthand `\leavevmode\nobreak\ ` (babel.sty:1504) digests its `\ ` to a plain space and the no-break is lost; TeX prints
    a no-break space (U+00A0). The default labels end in U+00A0 since MANFM2 (OD #1136); body text does not; 1

  - *Open GitHub issues without a task line of their own (pointers, 2026-11-23):*
  - ISSUE670 — issue #670: minted Tier-2, pygmentize highlighting (surpass-Perl, shell-escape tooling); design and DG
    ruling first; 5
  - ISSUE80 — issue #80: space XMHints as elided arguments (math, parked); 3
  - ISSUE47 — issue #47: accurate LaTeX linting (feature, long-term; with issue 92's diagnostics); 5
  - YTABMATRIX — (RAWDEFR root cause, 2026-11-23) ytableau's `\ydiagram` inside a pgf matrix cell (`tikzcd`, `\matrix[matrix of math nodes]`) closes `svg:g` while the `\vtop` capture block is still open (ytableau.sty:190-206 `\vtop{\iffalse}\fi` … `\iffalse{\fi}` around an inner `\halign`): `\begin{tikzcd} \ydiagram{1} & B \end{tikzcd}` gives 2 Errors on rc2, pdflatex clean; a plain node, a tabular cell, `\vcenter` are clean. Witness 1502.07025 (123 × `svg:g isn't allowed in <ltx:equation>`). Start from `pgfsys_latexml_def.rs`'s matrix cell build; Reach (census 2026-11-24): 12/30k ≈ 1116 papers; 3
  - EMPTYGROUPUNARY — (issue 991 review, pre-existing; math parked) `${}-b$` drops the `{}` and makes the `−` unary (no
    space); TeX's empty group is an Ord atom, so the `−` is a binary operator with \medmuskip on each side; 3
  - NOTEMARKXMATH — a note mark taken from a formula tag reads the XMath tokens and the MathML text together:
    2509.25166's marks read "∗ † ∗†"; `\renewcommand\thefootnote{\ensuremath{=1}}` gives "= 1 =1"; Perl's `note-mark`
    template does the same (shared); 3
  - TEXTOPCHROME — Chrome sets `\text{x}+\text{y}` tight (`\frac{\text{TP}}{\text{TP}+\text{FP}}`): Chrome 158 gives
    `<mtext>x</mtext><mo>+</mo><mtext>y</mtext>` 0px each side, 3.55px when either neighbour is not an `mtext`; MathJax
    3.2.2 spaces it. Only a sibling that is not space-like fixes it; the Math WG is narrowing `mtext` space-likeness.
    Measure reach first; 3
  - CELLLEADSPACE — a leading `&\quad g` with no operator after it still loses its `\quad`: an author space is applied
    only between two row neighbours (`presentation.rs` `adjust_pair`); 1

  *Folded 2026-11-24 (CLIAUDIT, CACHEAUDIT): the command-line options audit (every option traced to its algorithm; the easy fixes are the CLI-wiring PR) and the post-processing cache audit (SQLite only for small keyed metadata shared across processes or runs — the resource cache, `LaTeXML-oxide.cache`, in the issue 995 PR; blob caches stay content-addressed files; memos stay maps):*

  - CONFIGPREP — (CLI audit, advisor; DG 2026-11-24) one `prepare()` porting `Config.pm` `_prepare_options` in
    `latexml_oxide/src/config.rs`, used by the CLI, cortex_worker, the server, `api.rs` and the render children through
    one serialized post plan; output byte-identical; 5
  - OPTGUARDS — (same) exhaustive option transfers (no `..Default::default()` between option structs) and a
    `cluster_cli` effect table with one row per `--long` option or a named exemption; 3
  - OPTPREFIX — (same) Getopt::Long's unique-prefix abbreviations (`--destin` for `--destination`) through clap's
    `infer_long_args`; 1
  - OPTMISSING — Perl options we reject (probe 2026-11-24: `latexml_oxide --<name>` → "unexpected argument", 49 names
    with negations), by group. Post toggles: `--crossref`, `--scan`, `--index`, `--permutedindex`, `--splitindex`,
    `--splitbibliography`, `--validate`, `--omitdoctype`, `--graphicsmap`, `--svg`, `--pictureimages`, `--mathimages`,
    `--mathsvg`, `--mathimagemagnification`, `--linelength`, `--parallelmath`, `--openmath`/`--om`. Input and output:
    `--bibliography`, `--tex`, `--box`, `--output` (Perl's alias of `--dest`), `--parse=<grammar>`, `--profile`
    (latexmlc's presets), `--VERSION`. Persistent object DB: `--dbfile`, `--prescan` (on demand, DG 2026-11-24).
    latexmls's daemon options (`--mode`, `--port`, `--address`, `--expire`, `--autoflush`, `--cache_key`, `--base`):
    out of scope (our server is the LSP), say so in the docs. Decide per group: wire, alias, or reject with a pointer; 5
  - CLIFORMATS — `--format`: the core's `OutputFormat::TeX`/`Box` (`converter.rs:983-1006`) is unreachable from the
    CLI (Perl's `--tex`/`--box`; a `.tex`/`.box` `--dest` makes Perl infer the format, where we write XML into
    `o.tex`); html4 and jats (their sheets are embedded, `xslt.rs:1006-1015`); `--xml` and `--format` are not
    last-wins; 3
  - CLIPOSTDEF — an explicit `--post` turns pMML on for non-HTML formats (latexmlpost's default, not latexmlc's), and
    `--split` implies post (Perl's splitxml writes the split XML without post): align with Perl or record each in OD
    (OD #1093's math-format model stays, DG 2026-11-24); 1
  - CLIPATHPI — `--path`: we never emit `<?latexml searchpaths?>` (`INCLUDE_PATH_PIS` set at `state.rs:912`, never read)
    and post's `PostDocument` gets only the source directory, so post-time lookups (graphics, bibliographies) ignore
    `--path`, which Perl passes on; 3
  - LSPOPTS — `--server` (the LSP) silently ignores every other option (`--preload`, `--path`, `--nocomments`, …):
    honour the conversion options in the server's per-document settings, or reject them as a usage error; 3
  - CLINITS — small CLI items: `--source` silently wins over positionals (warn); several positionals join into one
    document (Rust-only; document it); telemetry's `timeout_s` is always 0 (`telemetry.rs:143`, `set_timeout_s` never
    called) and its `git_sha` (from `latexml_core/build.rs`) can differ from `--version`'s revision;
    `resolve_max_memory` runs three times (its Debug line twice under `-v`); `--inputencoding` survives `utf8.def`
    here (`utf8_def.rs:297-300`) where Perl's resets it (low impact); 3
  - GFXTRIM-RESIDUAL — after GFXTRIM (OD #337): `.postscript` still has no type properties (`graphics.rs` ~:374, and the
    density reader's own extension list ~:2182, while ~:430 accepts it), so it is cropped at 72 dpi and a byte-identical
    `.eps` in the same document inherits that output file (review probe `scratch_revGFXTRIM/`; one shared `drawn` predicate
    for both lists); pdftocairo is called without `-cropbox` (~:2332, and the SVG path ~:1841), so where mutool is missing a
    PDF whose CropBox differs from its MediaBox renders the MediaBox and every crop is offset (MediaBox `[0 0 216 108]`,
    CropBox `[108 0 216 108]`); `holds_output` (~:1580) still recomputes the density for the cache key; found by
    RENDERCMP: `trim` WITHOUT `clip` on a drawn source (1906.03291 S4.F6: HTML 5.23 vs the PDF's 4.41, the image cut to
    the TeX box, dropping the panels' bottom frame lines) and `width`+`totalheight` figures (2311.07621: three at 0.67 in
    the HTML vs 0.98 in the PDF, 0.94 natural); 2
  - SUBTYPEAS — subcaption treats a sub-float as `sub\@captype` and caption's hook steps `\@captype` (subcaption.sty:97-106,
    caption.sty:642): a `{subtable}` in a figure or a `{subfigure}` in a table is the OUTER float's sub-float. Ours steps or labels
    from the inner type's counter: a wrong sub-label, the wrong counter, subcaption's Warning missing (2310.08672's appendix figures
    still 8→10 after FIGNUM); a sub-table in a sub-figure after a table with sub-tables joins that table's ids ("(c)"). REDs
    `captions-floats/subtable_in_a_figure_is_a_subfigure_red`, `…/subtable_in_a_subfigure_after_a_table_with_subtables_red`; 0 of
    2,313 subcaption papers carry the nested shape; 1
  - FOOTINBIB — REVTeX 4.1/4.2 with aps/aip/sor/aapm and numeric citations moves footnotes into the bibliography (`footinbib`,
    default on: aps4-1.rtx:612, aps4-2.rtx:649; `\make@footnote@endnote` revtex4-1.cls:7231-7239 makes `\footnote` a `\cite{Note<n>}`);
    Perl ignores the option (revtex4-1.cls.ltxml:27), so the text is printed TWICE — a footnote and the `.bbl`'s Note entry
    (PERL-ORIGIN, silent). ~207/30k (1512.02132). DG to choose: follow TeX (the footnote becomes a cite of its note) or keep the
    footnote and drop the Note bibitem; fix plan in `agent_reports/BRIEF_RC_FOOTINBIB_2026-11-27.md`'s root-causer report (MED; only
    when the bibliography comes from the `.bbl`). RED `class-bindings/revtex_footinbib_prints_a_footnote_once_red`; 3
  - ACRONOLIST — acronym's `nolist` prints no list (acronym.sty:79, :261-293); Perl's and our `{acronym}` always emit a visible
    glossary (`acronym_sty.rs` sets `\ifAC@nolist`, never tests it): 2504.20545 lists 32 entries its PDF never shows (PERL-ORIGIN).
    ~52/30k. EASY: under `nolist` the entries become Meta `ltx:glossarydefinition` (`\ac` keeps its text), no list — DG (the
    charter's "generated content follows Perl"). `printonlyused` (8/30k) deferred: post lists only referenced entries but reads
    other roles and sorts. RED `package-bindings/acronym_nolist_prints_no_list_red`; 2
  - EQNOALT — every `\eqno`/`\leqno` tag that is math has an `ltx:Math` with no `tex=`, so its HTML `<math>` has no alttext
    (Perl the same: `add_body_TeX` reads a `body` the `\lx@eqno` whatsit lacks; ours tex_math.rs:921-946, :1956-1961). Surpass
    (accessibility; math parked — DG): give the whatsit its digested `#1` as body. RED `math-parse/eqno_tag_math_carries_its_tex_red`;
    1803.09981; 1
  - PANELOVERFLOW — (ar5iv.css) an image in a `\parbox` inside a minipage/subfigure panel renders at its natural size over the
    next panel: the generic `.ltx_img_*{width:auto}` checks two ancestor levels for a flex cell and outranks the panel rule
    (specificity 0,3,2 vs 0,2,0), and the parbox stays fixed-width (hep-ex0703011: 9 images; 9/206 calibration papers exposed). Shared
    with Perl; the converter is right. Tested patch `/home/deyan/data/pk_wt/scratch_rcOVERFLOW/fix/ar5iv.css` — an ar5iv-css PR
    with IMGCAP320 and the scalebox exemption, DG reviews CSS; 2
  - SVGSCALE-RESIDUAL — (SVGSCALE landed 2026-11-27: a sized vector render's SVG root carries its display size; OD #1034, #1157 (7)(10))
    "in place" (`Graphics::beside`, `graphics.rs` ~:1347) means only the figure's own folder: with `\graphicspath{{figs/}}` and the
    output in the document's folder, a rerun with `--nocache` or the cache deleted reads our sized `figs/<stem>.svg` back as every
    figure's source (the natural-size figure 276x138 instead of 216x108; base wrong on other figures) — count any `dirs.search_paths`
    folder as in place; `our_output` (~:1653) relativizes by text while `beside` resolves (`same_file`), so a symlinked dest/source
    keeps base's behaviour (our own render copied, the trim dropped with a Warning) — canonicalize first (macOS `/tmp` →
    `/private/tmp`); an EPS-only figure's `.png` sizes the TeX box on an in-place rerun (`latexml_core` does not read the dest cache;
    RED `graphics-post/inplace_rerun_sizes_by_our_raster_red`); probes `/home/deyan/data/pk_wt/scratch_revSVGSCALE2/`; 1
  - SPANNED-RESIDUAL — (SPANNED landed 2026-11-27: `\bordermatrix` omits the cells its bracket rowspan covers, OD #1171, KPE #1347)
    pre-existing, base and Perl the same or worse: a `\noalign` straight after the label row (`\cr\noalign{\smallskip}`) becomes row 1,
    so both fences land in it and every data cell shifts right (`plain_constructs.rs` ~:524-547; put the fences on the first real data
    row); a data row longer than row 1 puts its extra cell after the `)` where TeX prints it inside (layout only; Perl drops it); KPE
    #1347's colspan shape loses `b` and `d` in Perl, not only `b`; none in the 169 A/B `\bordermatrix` formulas; review
    `agent_reports/2026-11-27_SPANNED_review.md`; 1
  - TEAMGROUP — (DG 2026-11-27: plain in v0.8.0, marker in 0.8.1) a team author (`R Core Team`, `the GAPS Team`, an enumerated
    collaboration; TEAMAUTH) is a plain `creator role="author"` whose personname is the team's name, so `LaTeXML-jats.xsl:214-231` and
    `LaTeXML-tei.xsl:225-243` split it on spaces (`<surname>Team</surname><given-names>R Core</given-names>`). Mark it
    `class="ltx_group"` on the creator (schema-valid: `LaTeXML-common.rnc:79`; no visual change) and emit JATS
    `<contrib contrib-type="author"><collab>`, TEI `<orgName>`; consider `typeof="schema:Organization"` via the rdfa-subject mode
    (suppressed in EPUB3, `LaTeXML-epub3.xsl:56-60`) — Gemini TEAMAUTH.2, XSLT/schema citations verified; A/B the JATS/TEI outputs; 2
  - TEAMLISTEDBLOCK — (TEAMAUTH final gate, Gemini TEAMAUTH.29, verified) `\author{Ann Able, Bob Baker and the XYZ Team \\
    $^{1}$and the ABC Team}` promotes the XYZ Team, while `and the ABC Team` stays the nameless affiliation creator the 0.8.0-rc6
    reading already makes. That is half of a run, against "a run promotes all or none". Nothing is lost and W is 0/0. Cause:
    `resolver/enumeration.rs` `listed_on` (~:425-428) scans the enumerated creators' affiliations, not `enumerated.block`'s.
    Fix: follow the block affiliations, so the run is kept whole or promoted whole. RED row in `perfect_kernel_batchteamauth`.
    Synthetic only; 1
  - TEAMD1WRITER — (TEAMAUTH round 4c, open question 2) a promoted team that shares a call holding another item (revtex4-2
    `\author{Bob Baker and the CMS Collaboration}\affiliation{CERN\thanks{E-mail: p2@x.org}}`) has the call written once per
    holder by the XML writer, and the inner item lands outside both, so it is lost.
    - 0.8.0 keeps the unpromoted reading through a reading-level rule (`enumeration.rs` `call_items`/`alone`: no team copies a call
      that holds another item). It is not caught by construction.
    - The rule holds back 2 real promotions (1012.1660, astro-ph0403682).
    - The same mechanism writes a shared `\affiliation{CERN\footnotemark}`'s mark into both creators: the same ink twice, no loss
      (reviewer TEAMSHAREDMARK).
    - Fix: the writer places a shared call's inner items once (with the first holder, or as the call's own note); then drop
      `alone` and recover the 2 papers.
    - Gemini ran 60 D1-class probes: no bypass, and a non-e-mail `\thanks` stays one `<pubnote>`; 2
  - TEAMGUARDOUTPUT — `emit::Checks::worse` compares counts, not identities, so a promotion that heals one nameless creator while
    losing a different word could pass (advisor, final gate; none built). Add an output-level creator comparison (the written
    creators' names and contacts against the unpromoted reading's). Pairs with TEAMD1WRITER; 2
  - TEAMCONTACTORDER — 2608.21611: under the promotion one person's affiliation and ORCID contacts swap order (nothing lost;
    advisor, final gate). Keep the person's contact order from the unpromoted reading; 1
  - TEAMAUTH-RESIDUALS — the final gate's small items:
    - add the e-mail case (`… \\ $^{2}$CERN, team@example.org` gives the address to the person) to RED `author_team_own_column_line_under_red`;
    - one charter sentence on "after two names": `A, B, Team1 and Team2` gives 4 authors but `A, Team1 and Team2` keeps the
      unpromoted reading;
    - the picks' doc wording (`perfect_kernel_batchteamauth.rs` ~:2242: one pick is red only against rc6);
    - rename `Readings::rc6` / `keep(rc6)` and charter rule 7's "rc6" to a lasting name (`baseline`);
    - define `\lx@collaboration@on/off` once (now in `revtex4_support_sty.rs`, `elsart_support_core_sty.rs`, `quantumarticle_cls.rs`).
    Reports: `agent_reports/2026-11-27_TEAMAUTH_finalship_review.md`, `ADV_TEAMAUTH_FINAL_2026-11-27.md`; 1
  - FMWITNESS-REDS — (FMWITNESS bank 2026-11-27: 51 green author-segmentation witness rows in
    `perfect_kernel_batchfmwitness::author_segmentation_witnesses`, 12 `sectioning-frontmatter/fmw_*_red.tex`) DG 2026-11-27 for
    0.8.1: a comma-joined department group after several names (`Ann Able, Bob Baker, Theory Group \\ CERN, Geneva`) is the shared
    affiliation of EVERY name on the line (rc6 gives it to the last name; the bank pins rc6 until then — flip
    `art_comma_company_group` / `art_group_then_address_next_line` with the fix); a parenthesised institution after a name
    (`Ann Able (Univ A)`) is that name's affiliation (`fmw_*paren*_red`). The other REDs: one-line marked list (Bob's mark `2,1`),
    1407.0386 group name split, 1311.7305 family 2 Warnings on clean input, 2308.10076 amsart shared address on the last name,
    2211.09822 AASTeX `\email` before every `\author` → nameless creator, 2103.09929 elsarticle unlabelled `\address`, 1605.04039
    compsoc note mark, llncs `\and Speech Group, CERN`, 2010.08109 svjour3 names before `\at`, 1105.1742/1205.6912 iopart shared
    address, hep-th0406174 note marks + 2 Warnings; 3
  - ABSNAME-RESIDUAL — (ABSNAME landed 2026-11-27: a renewed name's glue never prints its TeX spelling; `\par`/raw `\vskip` after a
    word is a space, OD #1170, KPE #1346) a second vertical item adds a second space (`Sum\vskip2pt\vskip3pt mary` → `"Sum  mary"`,
    caption `:\par\vskip3pt` → `close=":  "`; invisible in HTML); `\par Summary` → `" Summary"`; `\noindent\vskip2pt Abstract` →
    `"\noindent Abstract"` — scan the list from its end and add `" "` only when the last printing item is not blank
    (`tex_glue.rs` `list_has_text`). Same helper: it calls `to_attribute()` on list items at every `\vskip` outside vertical mode,
    and a whatsit without an `attributeForm` goes through `Display` → `revert().unwrap()` (whatsit.rs:319), so a reversion error
    there panics (suspected, no witness; the unwrap itself is pre-existing for every attribute); +5.4 % instructions on 900
    `\vskip`s in `\mbox`es (TeX-invalid input); review `agent_reports/2026-11-27_ABSNAME_rereview2.md`; 1
  - BORDERFENCE — (Gemini SPANNED.2, verified 2026-11-27) a `\bordermatrix`'s parentheses are a static `<mpadded>` strut
    (~12.2pt a row: 97.6pt for `rowspan="8"` in 1909.09038), not a stretch, so a tall matrix outgrows them: rows below the
    strut hang outside (Chrome 38/82 fences >10px short, Firefox 58/82 — Firefox rows ~12 % taller; 1308.0068's row `C` in
    Firefox); MathML Core stretches an `<mo>` only within its `mrow`, not across a `rowspan`, so size the strut from the
    rows' measured heights or draw the fences as a stretched column; pre-existing; 1
  - CCGLYPH — (Gemini ICONGLYPH.2, verified: `fc-list ':charset=1f16d'` = 0 here) ccicons' Unicode 13 CC icons (U+1F10D-1F10F,
    U+1F16D-1F16F) render as tofu on a stock Ubuntu in Chrome and Firefox under LaTeXML.css and ar5iv.css (fonts-noto-core's
    old Noto Sans Symbols 2 lacks them); ⊜ ☡ ⧉ ◜◝◞◟ ◡ render. Options for DG: ar5iv-fonts imports Noto Sans Symbols 2 (online
    ar5iv only) or an embedded OFL 6-glyph subset with `unicode-range` (both stacks, offline) — embedded per the
    self-contained-binary rule; 1
  - AUTHGDEF — a class/style that fills `\@author` by `\gdef` and prints it from its own `\@maketitle`, with no `\author` call
    (ismir.sty `\oneauthor`; icmc2025, LaurentianThesis.cls): no `ltx:creator`, the words counted by `Warning:frontmatter:unclaimed`;
    Perl the same, silent (PERL-ORIGIN). Fix plan (EASY, MED risk): `hand_offtable_stores` hands a raw `\@author` on as
    `\lx@add@authors@adaptive` when there is no creator and no `\author` call, gated on the title page printing it. ~12/30k
    (≈1.1k arXiv) — above the ~500 bar, below the v0.8.1 frontmatter reopening's 3k: DG. RED
    `sectioning-frontmatter/author_gdef_without_author_call_red`; witnesses 2608.05442, 1805.11526, 2503.11896, 1204.4734,
    2604.28011. FM-14 (DEFERRED_FAMILIES.md:112) looks stale: its jfpc case is handled by `hand_offtable_stores`; 2
  - IMGCAP320 — ar5iv.css `width:auto` on `.ltx_img_*` overrides an image's width attribute, and `.ltx_img_portrait`'s caps do
    not bind at 320 px, so a figure wider than the viewport escapes it (found by RENDERCMP RC4: 1104.1174 S3.F3.g1, 40 px;
    2506.20899 S4.F7.g1, BRK_DOC_OVERFLOW); an ar5iv-css change (mirror rule), DG reviews CSS; 1
  - NATBIBRES — residuals of the natbib apalike-label fix (OD #1161; review 2026-11-24). (a) An authoryear label with an
    empty author, `\bibitem[, 1998]{l}`, prints the key as the author: "(l, 1998)" / "l (1998)", where pdflatex prints "(, 1998)" /
    "(1998)". It is the general fallback for an entry with no authors; synthetic, with no corpus witness; RED repro first.
    (b) A `(year)` label with no closing `)` at depth 0 repeats the year text as the full authors (`rest_idx` stays after the
    `(`); Perl writes no full authors there. Read from the code, not probed. (c) `[{Maes}(1995)]` keeps its braces on the
    author and year, where TeX strips them; nothing visible; 1
  - ARENANITS — (FIX1011 review nits, post-merge) `latexml_oxide.rs:665/936` a caught-and-recovered panic leaves
    `PANIC_LINE` set, so a later `resume_unwind` from another thread would log the earlier panic (not reachable today:
    the only `resume_unwind`, `xslt.rs:176`, re-raises on the hooked thread) — use it only when its reason equals the
    payload's; `:1716` clones the core log for the whole post phase (move it in, take it back) and leaves a gap between
    `Converter::flush_log` and the arming; `:1245` a panic with an archive `--dest` writes `<stem>.latexml.log` beside
    the zip where a normal run packs it; `content.rs:3476` a non-mapping `lx_content_files` (a cached dump from
    2026-11-04..14) makes `content_files()` silently empty; 1
  - YARGDEFCOUNT — (INTW5 review P1, pre-existing) `\@yargdef` parses its count as a string where latex.ltx:1281 uses
    `\number #3` (`sect08.rs:129-131`): `\@yargdef\fh\@ne{\numargs}{(#1#2)}` gives 2 Errors ("#1/#2 should never reach
    Stomach") and `J[(12)mn]`, pdflatex `J[(mn)]` clean. Reachable from raw callers that pass a macro count
    (etoolbox.sty:81, elsarticle.cls:609, biditools.sty:631, mhsetup.sty:163, tocbasic.sty:2006); 1
  - XARGSCOUNT — (INTW5 review, KPE #1336) xargs declarators do not go through `latex_arg_count`, so a bad count there
    is not checked (Error + clamp 0..9) like every kernel declarator; read the count as a number
    (`package-bindings/xargs_argument_count_unparsed_red.tex`); 1
  - MATHTOOLSX0 — (INTW5 leftover) `\DeclarePairedDelimiterX\ci[0]{(}{)}{i}` then `$\ci$`: `mathtools_sty.rs` `n.max(1)`
    reads an argument the command does not take (the closing `$`: Missing $ inserted, unparsed math), and mathtools's
    own "Macro need 1 or more arguments" is not raised (pdflatex 1 `!`, "(i)"; Perl 0 errors, "(i)");
    `package-bindings/mathtools_paired_delimiter_x_zero_arguments_red.tex`; 1
  - TESTTEXTFOLD — (TESTHARDEN1 round 2, deferred) the 84b `text` helper still reads markup by its own rule; folding it
    into `markup_text` moves 131 `cluster_package_guards` expectations (`<sup>1</sup>Univ` reads `1Univ`, U+2003 not
    collapsed; largest: 94b 12, 104c 8, ieeeroute 7, c1 7, 97f 6). Needs a ruling on whether a mark/text boundary reads
    as a space; also `markup_text` parses `<script>`/`<style>` content as markup (skip to the close tag); 3
  - TESTHARDEN2 — (TESTHARDEN burn-down) 76 guards still assert with prefix-ambiguous `contains("<tag")` (`<note` also
    matches `<notes`); move each to the whole-element helpers in `util/test.rs` with the shadow hook
    (`LATEXML_TEST_SHADOW`) showing 0 flips; 3
  - COUNTERCHAIN-RESIDUAL — (COUNTERCHAIN 2026-11-27, OD #1174, KPE #1349)
    - aliasctr's `\@addtoreset` alias-following is not ported.
    - A paper-local jmlr2e.sty copy's `\newcounter{theo}` is not read by the binding, so `numberlike=theo` warns (2105.04240,
      2107.02579). Options: keep the honest Warning (copy routing decides), or the binding defines `theo`.
    - `\@ifdefinable` on an existing `\count` register passes where pdflatex errs "Command \c@lemma already defined"; minimal input
      thmtools + aliascnt + `\newaliascnt{lemma}{theorem}\newtheorem{lemma}[lemma]{L}`. Kernel; deferred.
    - 1809.01129's `appendixlemma` steps with a raw `\refstepcounter{lemmacnt}\label`, which lands on the section (main the same); 1
  - FMNAMELESS-RESIDUAL — (FMNAMELESS 2026-11-27, DG's ruling on Gemini FMNAMELESS.2, OD #1063, KPE #1350)
    - Migration: the #805/#901 shared-institute line (1103.2027) and #805's orphans are still nameless creators where no route
      declares `\lx@names@unclaimed@notes`. Making the declaration the default retires the switch (v0.8.1 row by the ruling).
    - Tie-break: 2109.05257's `kj21.choi@` is spelled by two Chois, so it becomes an e-mail note (guard
      `aaailabel_closing_email_line_no_name_spells_is_a_document_note`).
    - Split line: 2511.21717's line holding two marked e-mails stays one note, though one of them spells author Ning Yang.
    - Mis-read affiliation: 2407.14164 reads "Nina Markl" as Eddie's affiliation (catalog repro
      `aaailabel_unrequested_label_line_is_a_document_note`).
    - 2410.23435: a hand-typed `$^1$` answers the thanks number (RED `autart_mark_typed_after_a_name_call_red`).
    - IEEEtran `\IEEEauthorblockN{Ann Able, Bob Baker}\IEEEauthorblockA{Univ X\\ office@x.org}`: the address is a
      creator of its own on main (probe r10 of the OMNIJOINTAUTHOR review).
    - iopart's joint `\author{A. Bal and C. Cole}\address{…}\ead{zq1@kit.edu}`: `zq1@` is the author block's creator
      (`perfect_kernel_batch78f::iopart_author_groups_own_their_ead`).
    - Guard nit: `aaai_affiliations_rows` checks each note's role and text, not its position (a line after the last creator and
      before the abstract; a thanks after the abstract). JATS `<fn>` carries no `fn-type` (reviewed: the tag set names none of
      these roles); 2
  - LISTSHORT-RESIDUAL — (LISTSHORT on int 2026-11-27: `\list`, `\usecounter`, `\@mklab` not `\long`, OD #1173, KPE #1348;
    reviewer SHIP) two inherited leftovers:
    - (a) revtex4's `thebibliography` argument is required (revtex4.cls:5549), so in TeX a bare `\list` after
      `\begin{thebibliography}` is consumed as it. Our kernel reads the argument only when braced (Perl
      latex_constructs.pool.ltxml:4010-4016), so 1310.5566 keeps 1 Error where pdflatex gives 0. RED row; fix in the revtex4
      binding or the kernel, with an A/B over classes whose argument is optional.
    - (b) TeX's `\@item[#1]` is not `\long`, so `\item[a\par b]` errs in pdflatex, while our `\item` constructor probably reads on
      (suspected, not run).
    Repro `tools/perfect_kernel/repros/list-structure/list_argument_ended_by_a_paragraph_in_a_bibliography.tex` (its `t.tex`
    revtex4 twin is in scratch_int2main_triage/r1310); 1
  - SUBSTACKROBUST-RESIDUAL — (SUBSTACKROBUST 2026-11-28: `\substack`, `\cfrac`, `\MultiIntegral` robust as amsmath.sty:1059/:912/:662
    declare them; KNOWN_PERL_ERRORS #1351; guards `perfect_kernel_batch81::an_xymatrix_cell_may_open_with_substack`,
    `perfect_kernel_batch71a::cfrac_is_robust_in_a_protected_edef`) two leftovers:
    - (a) setstack loaded after amsmath: our `setstack_sty.rs:23` quietly replaces amsmath's robust `\substack` and `{subarray}`, where
      TeX's `\newcommand` reports "Command \substack already defined" and keeps the robust form — give setstack's definitions
      `\newcommand` semantics (define only what is still undefined); an `\xymatrix` cell opening with `\substack` then still errs (not
      pdflatex-clean, so no RED).
    - (b) `cfrac_is_robust_in_a_protected_edef` asserts the `tex=` list and two substrings only; an `assert_element` on the `\cfrac`
      Math's `XMath` would guard the fraction's structure; 1
  - SUBSTACKTEX — a `\substack{a\\b}` formula's `tex=` reverts to `\begin{subarray}{c}a\\b\end{subarray}`, not the `\substack{…}` the
    author wrote: the subarray's own reversion is used (before and after SUBSTACKROBUST, which made `\substack`, `\cfrac` and
    `\MultiIntegral` robust as amsmath.sty:1059/:912/:662 declare them; KNOWN_PERL_ERRORS #1351; witness 2508.07005). A reversion change
    for every `\substack` formula — its own batch, with an A/B over `\substack` users; 1
  - LIPICSV2024-DECL — (LIPICSRESTATE 2026-11-28: the lipics binding loads thm-restate where the paper's shipped copy declares
    `\DeclareOption{thm-restate}` — lipics-v2019 from v2.2 (2019/07/19) on, 9 of 63 shipped copies, not v2.0 (1811.04136) — and
    with no copy as the document asks; guards `perfect_kernel_batch66h::{lipics_v2019_ignores_thm_restate,
    lipics_v2019_copy_declares_thm_restate, lipics_v2019_without_a_copy_honours_thm_restate}`) lipics-v2024's own option list is
    unverified: no shipped copy in the census or CorTeX; check the first one seen; 1
  - CSNAMEDEF — `\cref@{thm}{Theorem}` leaves a `\def` between `\csname` and `\endcsname` (apris.cls + cleveref), the cascade
    that starts both EOFRUNAWAY witnesses' end-of-input runaways (2511.11682, 2510.17429). Root-cause vs Perl and pdflatex; 1
  - FONTIDENTLET — `read_font_ident` tests a family or `\font` by `defined_as`, spelling first (Perl Token.pm:338), so a
    re-`\let` `\textfont`/`\font` is still read by its name where tex.web §577 reads its meaning:
    `{\let\textfont\tenx \the\fontdimen6\textfont 0}` pdflatex `12.00003pt0`, we `10.00003pt`; `{\let\font\nullfont
    \the\fontdimen6\font}` pdflatex `0.0pt`, we `10.00003pt` (FONTIDENT review, both int and 0.8.0). The same holds for
    every `defined_as` against a primitive a document may redefine; RED repro first; 3
  - NULLFONTSKEW — after "Missing font identifier" the fallback reads `\the\skewchar\foo` (`\let\foo=a`) as `0` where
    pdflatex prints `-1`, the null font's `\skewchar` (tex.web §577 `back_error`, `null_font`); 1
  - TEXTFONTPRESET — `\textfont0`/`\textfont1` are preset where LaTeX sets them lazily: in the preamble `\fontdimen6
    \textfont0` gives 10pt (pdflatex 0.0pt) and `\fontname\textfont1` `cmmi10` (pdflatex `nullfont`); `\fontname` of a
    scaled font leaves out `at 12.0pt` (FONTIDENT review); 1
  - PHANTOMMID-Q1 — two operators around a phantom keep the padding reading: `$f(x)+\phantom{g(x)}+h(x)$` (an absent-
    operand dual needs a lexing change; OD #1141 residual); 1
  - PHANTOMMID-Q2 — a formula that fails to parse keeps its phantoms as padding (`$\left.\vphantom{\frac{a}{b}}\right|_{0}$`
    is unparsed with or without the phantom); 1
  - PHANTOMMID-S — `$f\vphantom{X}(x)$` gets no strut: the only free slot is before the opening parenthesis, where a sibling
    would change the parenthesis's MathML form; 1
  - PHANTOMONESIDE — an empty group on one side of a phantom's relation (`\phantom{{}=}b`) spaces both sides in MathML:
    13.33pt where TeX gives 10.56pt (0.8.0 also 13.33pt); zero the space on the side without the empty group; 1
  - CARETUTF8-INVALID — invalid caret-encoded UTF-8 is not pdflatex's reading (OXIDIZED_DESIGN_DIVERGENCES #1176's
    residuals): with the kernel's utf8 alone `a^^80b` keeps a hidden U+0080 and 0 Errors (pdflatex 1, `Invalid UTF-8
    byte "80`); an incomplete sequence (`13^^e2^^80x`) gives 3 Errors and prints the bytes (pdflatex 2, bytes dropped);
    after `\catcode"E2=12` a run is still joined (pdflatex errs 3 times); a continuation `^^` written with another
    catcode-7 character is not joined. No corpus witness (reviewer probes); 3
  - SBX419A-O2 — a bib field the `.bst` never prints but LaTeXML digests as TeX still errs on a control character where
    pdflatex is clean: `eprint` (`\bib@field@default@eprint` → `\bib@@field{ltx:bib-links}`; `eprint={2001.0<U+0002>12}`
    under plain.bst: pdflatex 0 E, ours 1 E) and a `\url{…}` inside `howpublished`/`note` (bibtex.rs `copy_balanced_group`).
    Extend OXIDIZED_DESIGN_DIVERGENCES #1177's Cc drop to fields read as TeX that no `.bst` prints, or keep the Error; 1
  - SBX419A-MARKUP — the title-page entry-markup test (`markup_defined_anew`/`presentation_only`, frontmatter_stores.rs)
    still keeps the class's text where int before it routed, on shapes no corpus paper shows: `\let\url\nolinkurl` counts
    (dropping the link is the same kind of change as the exempt `\let\href\@secondoftwo`); a `\let` to an undefined
    command counts; a package command defined globally and rebound to `\relax` on the title page (siunitx `\num` +
    `{\let\num\relax\@affiliations}`) is exempt, so `\num *` routed outside errs (`Not matched in \num`); `read_in_scope`
    counts a target whose own body holds the store and ignores `\bgroup`/`\egroup`; `title_page_readers` sees direct
    readers only (a `{\def\num{\bf}\printaffiliations}` wrapper whose callee prints the store is missed); 1
  - MELBA-AFFMARK — melba.cls's `\affiliations{\num 1 Lab One\\ \num 2 Lab Two}` stays the class's bold-numbered
    paragraph (0.8.0's output); reading `\num N` as an entry mark would give each `\aff{N}` author its own affiliation
    (melba.cls:267, :289-290); 3
  - BIBTITLE-C0 — a C0 control in a bib `title` (U+0002) gives 0 Errors and prints Θ (OT1 slot 2) where pdflatex errs
    ("Unicode character ^^B"); older than OXIDIZED_DESIGN_DIVERGENCES #1177, which leaves non-identifier fields to TeX; 1
  - QEDSYMBOL — (issue 1033's writer, 2026-11-28) amsthm ignores an author's `\renewcommand{\qedsymbol}{…}`: ∎ is printed where
    pdflatex prints ■ or "QED"; Perl the same (`amsthm.sty.ltxml:132` `\let`s `\qedsymbol` to `\qed`). 781 of a 30k sample mention
    `\qedsymbol` (a mention, not necessarily a redefinition — count redefinitions before ranking). Repro
    `package-bindings/amsthm_redefined_qedsymbol_is_ignored_red.tex` (lands with PR #1039). Fix: `\qedsymbol` a macro defaulting to
    `\openbox`, `\qed` reads it, and in math only a redefined symbol is wrapped in `\hbox`. Mind that the binding `\let`s `\openbox` to
    `\qed` too (`amsthm.sty.ltxml:133`), giving ∎ where pdflatex's default `\openbox` is □, so the default glyph needs its own
    decision; own A/B; 3
  - SPLITFROMID — (issue 1032's writer) `latexml_post/src/scan.rs` `in_page_id` lacks Perl's `split_from_id` fallback (Scan.pm:191
    strips the id of the document a page was split from); our streamed pages never set `split_from_id`, so porting the fallback
    alone would make the two split paths disagree. It matters only when an id carries the root's prefix but not the page's (a root
    with its own `xml:id`); port it together with `split_from_id` on streamed pages once a witness appears; 1
  - TITLEFMTNORMALFONT — `\titleformat{\chapter}{\normalfont\huge}…` (mythesis.cls:43-44, 1204.1953) prints a literal `\normalfont`
    at each chapter title on 0.8.0 and main (the titlesec path); reach unknown — census before choosing row R or LONG_TAIL; 3
  - AMSPPTCLASSPI — (AMSPPTMAT review; row R: reach unknown — of the 5,200 amsppt papers (CorTeX) at least 2,602 name `\documentstyle` (those that also use the matrix family), the class route's share not censused; the PI is invisible in HTML) `\documentstyle{amsppt}` alone (the class route; `tex_job.rs` ~:210-216 returns `Tokens!()`)
    emits no `<?latexml class="amsppt" amstex="true"?>` where Perl does (TeX.pool.ltxml:60-65); now cheap since AmSTeX's
    `\documentstyle` survives the pool load (OD #1179); 1
  - NATBIBPOSTNOTE — (THEAPA review, 2026-11-28) natbib textual citations repeat a post-note on every key: `\citet[p.~5]{a,b}` →
    "Smith et al. (2001, p. 5); Roe (1999, p. 5)" where pdflatex prints "Smith et al. (2001); Roe (1999, p. 5)"; Perl the same
    (KPE #1358); theapa's `\citeA[q]{a,b}` inherits it; census the shape before ranking; 1
  - LONGNAMESFIRST — (THEAPA review) natbib's `longnamesfirst` is a no-op (`natbib_sty.rs` :614): the first citation of a key
    should print the full author list (fixes theapa's first-cite full names, apacite and natbib together); census first; 3
  - COPYREQUIREPKG — (E2, 2604.16007; DG decision #9 pending) a shipped class copy that adds a `\RequirePackage` beyond what our
    binding loads (acmart.cls v2.14:673 `\RequirePackage{cleveref}`) loses it, since the binding wins over the copy
    (FIDELITY_CHARTER:283-288): `\Cref` undefined, 57 Errors (Perl 94, the same cause), pdflatex clean; recommendation: honour a
    copy's extra `\RequirePackage` lines as part of the copy-routing design (COPYTHENREAL), not per class; 3
  - THEAPAAND — (THEAPA review; Gemini THEAPA.1, verified by the writer) theapa/apacite textual citations (`\citeA`, `\citeS`,
    `\citeauthor`) print the bibliography label's "&" where pdflatex prints "and" (theapa.sty:259/305/347 `\def\BBA{\BBAB}`): the
    author label is built once, in the bibliography. Options: (a) a textual-author variant on the entry, (b) re-read it at the
    citation; OD #1182 records it; 3
  - CITEWIDTH — (THEAPA review) the class name of `\lx@@cite[citep]` seems to count toward a box's estimated width: 2304.11127's
    `\resizebox` scale moves 0.7175 → 0.7241 when `citep` becomes `cite` (5.56pt, one cmr10 "p"); 1
  - INSERTXML-CLONE — (issue 1034's review, suspected) `append_clone` (`document.rs` ~:7480) re-creates an element through
    `open_element_internal`, so a clone of an `insertXML` chunk (the math main-fork XMText clone, `base_xmath.rs` ~:1777; XMRef/
    XMDual copies) drops the empty attributes the original keeps; route it through `set_copied_attribute`; 1
  - CLITIMEOUTGRACE — (CHECKTIMEOUT review; DG D-32 shipped the timing dependence documented) the `latexml_oxide` CLI arms its
    watchdog (`latexml_oxide.rs` ~:1240) before archive unpacking and engine startup and sets the cooperative deadline after them
    (~:1556), so its timeout ends in the graceful `Fatal:Timeout:Convert` (exit 1) only when startup took under about a 100 ms poll,
    else in the watchdog's exit 124. Fix: record the arm instant and pass it to the cooperative deadline; the exit code a caller
    sees changes (DG call). Also: the graceful path writes an XML holding only the declaration, the text before the loop lost; 2
  - RHAISTRBODY-NOPACK — (RHAISTRBODY review, pre-existing) `expandable.rs` ~:808 couples the balance check to
    `nopack_parameters`, so a Tokens body given `nopackParameters` explicitly skips the Fatal Perl still raises
    (Expandable.pm:33-35); 1
  - RHAIDEFMACROTOKENS — (Rhai API gap) `DefMacro("\\x", Tokens([...]))` is "Function not found: DefMacro (string, Tokens)", where
    Perl's `DefMacro` takes a Tokens body (Package.pm) and our `DefMacroI` does; add the overload (one name, one meaning across
    Perl, the Rust macro and Rhai); 1
  - PGFTAN90 — (PGF259 review, pre-existing) pgf's `tan` is sin × `reciprocal`(cos) (pgfmathfunctions.trigonometric.code.tex:188-200),
    so pdflatex prints tan(90) = 1.0, after `! Package PGF Math Error: … 1/0.0` and `! Arithmetic overflow` (pgf 3.1.11a);
    ours uses f64 `tan` and clamps to 16383.99998 with `Error:pgfmath:overflow`. Fix (keeping an Error):
    `pgfmath_divide(sin, cos)`, after checking byte identity on pgfplots papers (f64 `tan` and sin/cos may differ in the last
    digit); census first; 1
  - KPE119HEAD — KNOWN_PERL_ERRORS #119: a wrapped line starting `# BUT collapse whitespace!` renders as a top-level
    heading mid-entry; re-wrap or indent it; 1
  - GUARDROWS-TYPO — (GUARDROWS review) guard-row typos still read as prose and drop their check silently: a misspelt
    `row` (`% rw:`, `% raw:`, `% r0w:`), two typos at once (`% row; hass`), a Unicode dash (`% row—has`), ``% row.`x` ``;
    catch them only where prose stays prose (re-scan the repros); 1
  - ODFRAG-NITS — (ODFRAG review NITs 4-6) `registries::preview` drops `prepare_fold`'s problems; `entry_problems` misses
    setext headings (text over `---`) and 1-3-space-indented ones; `link_targets` toggles fences on ``` only, not `~~~`;
    docs/README's OD row says the file "ends with the catalog", no longer true; `od_anchors.sh` (ODR7 delta review):
    the empty-registry message cannot fire for KNOWN_PERL_ERRORS or OXIDIZED_DESIGN_DIVERGENCES (its counts include
    the unreleased `KPE-*.md`/`OD-*.md` files and the math file's "formerly OD #N" lines), the catalog heading count is
    a prefix grep (`## Bindings beyond Perl's trees` passes), and the doubled-heading message says "(missing, renamed
    or demoted?)"; 1
  - ODCATCLASS — (ODR7 review) the "Bindings beyond Perl's tree" rows whose package Perl binds: #81 amsmath, #118
    amsrefs, #160 OmniBus, #279 algorithm2e, #410 tcolorbox (Perl reads it raw), #504 REVTeX 3, #565 SIunits, #608
    hyperref/url (borderline #512, #493, #904, #975). The review's probes found each adds constructs Perl's binding
    lacks; #504 comes closest to changing Perl's own output: declaring REVTeX 3's options stops `\compat@loadpackages`
    from loading OmniBus (which Perl loads for an option with no `.sty`), so section numbers ("II.1" against "II A 1")
    and author groups differ from Perl on such papers — decide whether #504 is a divergence entry; 1
  - ODHEADINGS — (ODR7 review, pre-existing) OD entries render as subsections of the section before them:
    `### 90.`–`### 1102.` under "Known Upstream Perl Issues (brief)", `### 1103.` onward after the catalog; the release
    fold appends at the end, so the last section absorbs new entries; and OD line 12 still says the catalog table is "at
    the end". Smallest durable fix: a "continued" heading after each index section; 1
  - ODSPLITCITES — (ODR7 round 2) about 30 `OD #N` / `KPE #N` citations across the tree break over a line, so neither
    `od_anchors.sh` nor `git grep` sees them; join them; 1
  - SIUNITSDOC — (ODR7 delta review and DOCS1202 review, older doc errors) `siunits_sty.rs`'s `//!` doc (:3-7) says Perl
    leaves `\metre`, `\meter`, `\second` and `\kilo` undefined, and its #565 text says `$221\usk\meter$` loses its unit;
    both false: Perl renders all four (SIunits' own commands, `\addunit`, `\usk`, …, stay undefined) and gives
    `tex="221\usk\mathrm{m}"` with only `Error:undefined:\usk`, where pdflatex prints "221 m" (the "shim's `\relax`"
    wording at :28 is about our own siunitx binding and stays); the catalog cell for #565 carries the same claim;
    correct both; 1
  - DUMPCODEGENSKIP — (ODR6 open question 5) `dump_codegen.rs` keeps the old, broader skip list (codegen path only);
    align it with `dump_reader.rs`'s five; 1
  - OD23LOADHYPH — (ODR6 review) OD #23 still gives the old `loadhyph-*` reason for skipping `_loaded`; OD #449 records
    the measured one (the luatex/xetex personas, the shipped-expl3 guard); align OD #23; 1
  - INCSTYSKIPDROP — (WRCLINC #1125, infrastructure) drop the dump apply's `INCLUDE_STYLES` and
    `INTERPRETING_DEFINITIONS` skips (OD #449) once every dump in use is rebuilt after v0.8.1 ships: the user format
    cache is keyed by the executable's SHA-256 and release dumps are built by their own code, so only a hand-set
    `LATEXML_DUMP_DIR` (the fleet, `tenv.sh`) or a checkout's `resources/dumps` (never rebuilt on its own; the fleet
    checkout's) can still hold an older dump; 1
  - KLUDGEXMATH — (#1127's residual; math park: needs a DG exception like issue 1101's) the end-of-formula pass kludges
    a failed formula (XMath) only when an OPEN/CLOSE is a direct child or an array sits beside a token, where Perl
    kludges every failed formula (MathParser.pm:373-376); the rest keep loose scripts on empty bases
    (`$\cdot\cdot x_{i}$`); the change would move 564 of 2,766 unparsed formulas in 37 of #1127's 71 changed A/B
    papers; 2
  - KLUDGETEXT — (#1127 review Q3, math park) `text=` is the parser's reading, made before the kludge, where Perl's
    comes after it, so one failed cell reads `provesReg@()Var@()` at top level and `(proves ^ Reg) _ Var` nested; the
    batch57 guard pins `J@(i * j)@()` where Perl reads `J _ (i * j)`; its own A/B; 1
  - MATHDEADLINE — (#1127 perf measurement, tooling) the math parser's wall-clock budgets (parser.rs: the tree sample's
    2 s pruned-only budget, the ASF 5 s deadline) make instruction counts vary by ±7 % run to run on papers whose
    enumeration is cut; only the in-process `set_parse_deadlines_override` pins them; add a measurement switch so
    perf A/Bs are deterministic; 1
  - TLPROTO — (issue 1106, DG 2026-12-02: after v0.8.1 is finalized) bring latexml-oxide into TeX Live's source tree
    and annual release (a `texk/` directory, as bibtool's dev/bibtool commit, on a `dev/…` branch of
    git.texlive.info), so its formats are built from the exact TeX and LaTeX that TeX Live ships; 5
  - RENEWUNDEF — (PGF1007 residual, Perl parity) `\renewcommand\foo{x}` on an undefined (or `\relax`) `\foo` gives 0
    Errors where pdflatex says "Command \foo undefined", and a second `\newcommand\foo` gives an Info where pdflatex
    errs "already defined". Perl the same (`\renewcommand` has no check, Engine/latex_constructs.pool.ltxml:2537-2539;
    `\newcommand` gives an Info, :2526). Our hypothesis, unmeasured: an Error risks false positives both ways — a
    binding that lacks a class's command (`\renewcommand`) or predefines one (`\newcommand`). Needs a census and a
    ruling (the Error policy says Error where TeX errs); now also reached by biblatex's document-wide `\true`/`\false`
    (BLXBBLSCOPE); 3
  - MISSINGGRAPHIC — (D4 UNITS review) `\includegraphics{nosuch}`: pdflatex errs "File `nosuch' not found" (graphics.sty:238-241);
    we raise no Error, only post's `Warning:expected:source No graphic source found; skipping`. Perl not checked. A census
    of arXiv papers with a missing graphic decides the reach, and a ruling the status impact (each such paper would turn
    from warning to error); 3
  - EPSGZ — (D4 UNITS) a gzipped PostScript graphic (`.eps.gz`, dvips.def's stock rule and one of its
    `\Gin@extensions`, dvips.def:202-210; pdftex.def has none, so pdflatex needs a user rule and shell escape) is not
    converted: ImageMagick hands the gzip bytes to Ghostscript, which fails, so the figure is lost,
    counted by `Error:imageprocessing:failed_to_convert` and an `ltx_missing_image` (before and after D4 UNITS; probe
    `\includegraphics{f.eps.gz}` with `f.eps.bb`). Fix: decompress before the content sniff (the head is then
    PostScript) and size from the rule's `.bb`; census of old papers first; 3
  - POSTPICK — (D4 UNITS, OD #1188) where several candidates exist (`fig.pdf` beside `fig.png`), the engine sizes the one
    pdfTeX picks (`\Gin@extensions` order) but post renders by desirability (latexml_post `graphics.rs`
    `find_graphic_file`) and hints that file's own size, so the hint can disagree with the box; census of papers shipping
    both, then pick by the engine's choice or hint from the box; 3
  - CHARSILENT — (CHARNONBMP review) where pdflatex reports "Bad character code", these stay silent: `\char` of a negative
    code, a surrogate or a code past U+10FFFF; an unused `\chardef` above 255 (pdfTeX errs at the definition,
    tex.web:22911); `\accent` above 255; the `\catcode`/`\lccode`/`\uccode`/`\sfcode`/`\mathcode`/`\delcode` indices above
    255. A census and the Error policy decide each; 3
  - CHARMATHROLE — (CHARNONBMP review; math parked) a kept `\char"27E6` in math gets `role="UNKNOWN"` (Perl the same), so
    `⟦ … ⟧` does not read as a fence (2608.07362, 25 times by the CHARNONBMP report); give `\char` above 255 in math the
    Unicode math properties a text `\chardef` already gets; 3
  - RESIZEBOXLINE — (D4 2a review) `\resizebox{\linewidth}{!}{…}` around a graphic or a TikZ picture states no
    `panelline` (counted as inexact) where TeX's line is 1: the scaled box's width is the line by construction; 1
  - CAPTIONOFGRID — (D4 2a review, pre-existing) a `\captionof{figure}` figure gets no grid markup at all, so FIGURE_MODEL's
    later batches cannot size its panels (perfect-kernel int74); 3
  - SUPPCLASSTREE — (run-423 mechanism study; needs a DG decision) 9 of 80 sampled erroring papers (11 % [6-20], about
    363 papers [194-645]) have as first Error a class or package missing from TL 2025 and from the source. Decide on a
    census, then possibly a supplementary tree of arXiv-only classes and packages for the fleet; 3
  - ADJBOXWIDTH — (DOCS1201F review; Perl the same) adjustbox's `width=` loses its scale on any content, the macro and
    the `{adjustbox}` environment alike: `\adjustbox{width=\linewidth}{…}` of a 580pt tabular writes `xscale="1"` where
    pdflatex shrinks it to the line (`\resizebox{\linewidth}{!}{…}` gives 0.5948, verified by the main session);
    `max width=`, `scale=` and `\resizebox` scale right. `{adjustbox}{width=\textwidth}` around a wide table is a common
    idiom: measure its reach with a census, then fix the adjustbox binding or collectbox; 3

  - AMSTOCINTERNALS — amsppt.sty:477 `\toc@` is still undefined (1306.2002); a raw copy of
    :444-498 made 1306.2002 Fatal (Document:Malformed, empty output), mechanism not isolated (a plain
    `\setbox0\vbox\bgroup…\egroup` from a macro converts as pdftex does); take the repro from label.def's
    `\@contents@` path; 1
  - AMSVERTCLOSE — (AMSTEXWAT) label.def's figure/caption code closes a group our `\midinsert`/caption opened in another
    mode ("Attempt to close a group that switched to mode vertical", `\@tempa` undefined; 0902.2281, 0907.1809
    tripods.tex:1169-1172); not root-caused; 2
  - LABELDEF-XY — (AMSTEXWAT) a raw `\input xypic` under AMS-TeX ends `Fatal:TooManyErrors` (`\xylet`, `\xydef`,
    `\stripRCS` undefined at xyidioms.tex:58 / xy.tex:118; 1803.00535); 1
  - AMSPPTCOPIES — (AMSTEXWAT census) papers copying amsppt's `\tenpoint` body hit amsppt.sty:157-183 internals
    (`\ifsyntax@`, `\bigsize@`, `\dotsspace@`; 1403.3323, math0011129 Fatal, q-alg9709001); 1
  - EMOJICP — sweep the symbol tables for other default-emoji code points (emoji-data.txt) that need U+FE0E, as
    `\medcirc`/`\medbullet` now carry; 1
  - PJABEGIN — (RUN423EQSTAR5 residual, `agent_reports/RC_RUN423EQSTAR5_2026-12-04.md`) 1109.1381's raw `pja00.cls`:260-268
    redefines `\begin` as the kernel's `\csname #1\endcsname`, so an environment opened by its `\name` form sets no
    `current_environment` and `\end{name}` errs (5 Errors; Perl the same on an inline copy; prior art KPE #1148); HARD; 2
  - WRAPNAMEDOC — a bare capture of `\document` (a body naming the constructor, e.g. standalone.cls's own wrapper,
    `\appto\document`, xcomment's) is not run as the document's wrapper, so its text is lost ("Body." where pdflatex
    prints "XBody."); Perl the same. Option C+ makes it a one-line change, but it changes every standalone-class
    document (72 census papers) and achemso's appended `\maketitle` (74): its own A/B first; 2
  - STANDALONEENDWRAP — under the standalone class an `\enddocument` wrapper's text is lost (pdflatex "Body.POST"); 1
  - SUBFILEENDWRAP — a sub-file's `\end{document}` runs the main document's own `\enddocument` even with no `\document`
    wrapper, losing the text after it; base the same; 1
  - SUBFILESPACE — `\subfile` splits the paragraph and drops the space after the sub-file's text ("SUBMain"); base the
    same; 1
  - LETTITLEPRUNED — calling `\title` through a `\let` copy stamps `ltx_pruned_first` on the empty paragraph that
    `\twocolumn[…]` opens (`prune_empty_para`, helpers.rs:38; Perl TeX_Paragraph.pool.ltxml:170), where Perl and a
    by-name `\title` do not; inside a section it would mark the first paragraph. Probe `scratch_revICMLAPPTITLE/m/`; 1
  - MAKEFRAMEDSTYLE — an author's `\MakeFramed` environment is a block with no frame (DG 2026-12-04): read the shape of
    the author's `\FrameCommand` without typesetting it (`\colorbox` → background colour, a leading `\vrule` → left bar,
    `\fbox`/`\fcolorbox` → rectangle). Witnesses 2107.08761 (knitr chunks, background), 2309.06771 (`\fbox`), 2003.04755
    (bar), 2510.25953 (iau abstract); the same reader could serve a renewed `{leftbar}` (2407.16522); 2
  - NICEBLOCK-SUBGRID — `\Block{3-3}{\begin{bmatrix}…\\…\end{bmatrix}…}` (2405.21060): the sub-grid test counts the
    `\\` inside the body's own `bmatrix` as block lines and wraps the body in a 1×1 `array`; content is right, with
    one extra Array level in `text=`. Fix: count only `\\` outside `\begin…\end`; 1
  - HDOTSFOR-OPTS — `\Hdotsfor[color=red]{2}` and `\Hdotsfor{2}[color=red]` put the option text into the matrix
    (pdflatex prints none): `\Hdotsfor`/`\Vdotsfor` read no option slot (nicematrix.sty:5148, :5233, argspec
    `m m O{} E{_^:}`). Fix: the same `OptionalBalanced` reader as `\Cdots`; 1
  - ENDXREDEF-BOTHSIDES — a style that redefines both `\X` (`\def\table{\@float{table}}`, `\renewenvironment`) and
    `\endX` still loses its `\endX` work, as in Perl; the census finds 2,947 of 15k papers redefining both sides, mostly
    in bound classes, so a fix needs its own A/B; 2
  - ATITEMLOOP — `\@item` loops into a document or class `\item` that calls it, a Fatal on base too: a `\list{}{}`
    whose body does `\def\item{\@noitemargtrue\@item[]}` (cupbook.cls:1719's shape), a trivlist that defines `\item`
    after it opens, and a top-level `\@item` call. Perl's pool:1297 `DefMacro('\@item','\item')` ("Hopefully no
    circles") is the cause. Fix: `\@item` is the innermost list's item command, recorded at `begin_itemize`
    (latex.ltx:15964-15979); a no-bracket item keeps its default label and number (`\@noitemargtrue`,
    :16021-16025); outside every list, `\par` plus an Error where TeX says "Lonely \item" (:9016). Same root: a
    document `\item` defined inside a list, with a trivlist nested in it, prints "X, x" where pdflatex prints
    "X (x)". No arXiv witness. Probes `scratch_TRIVLISTITEM/r2/` c08, c09, c12, p07; 2
  - AMSREFSLABELS — amsrefs label styles are ignored: the package's `[alphabetic]`, a starred list's `labels=` and
    `prefix=` (pdflatex "[Doe00]", "[B2]"; ours "[1]", "[2]"); map them to the bibliography's citation style and add a
    label prefix to the HTML bibliography step (a medium batch with a census; 2402.14969 loads `[alphabetic]` and
    overrides it with `labels={numeric}`); 2
  - BADELIMSCAN — a blkarray delimiter that is not one: `\Left{L}{a}` draws a stretchy "a" fence where TeX says
    "Missing delimiter" and prints "La"; `\Left{L}{\hfil}` names `\vrule`, not `\hfil`, as the Warning's object. Scan as
    tex.web §1160 (skip blanks and `\relax`, test the first token's delcode); 1
  - BASTRUTFLOOR — the fence's strut floor reads the font at the end of the document (12pt under `\footnotesize`
    where TeX gives 9.5pt, ~18pt under `\Large`), and counts a `\BAhhline`/`\cline` pseudo-row (`rep2`: TeX's block
    24.4pt, ours 36pt); `\arraystretch` does not scale it; 1
  - CITEAYSEP — (CITEEMPTYKEY review r2) a hand-set natbib aysep outside `()[]{}<>,;` leaks into a key-less cite in the
    post XML, JATS, TEI and HTML: `\setcitestyle{aysep={:}}` then `\citep{}` gives "(: )", `\citep[see][p.~2]{}`
    "(see : , p.~2)" (pdflatex "()", "(see , p. 2)"; base matched in the post XML). No TeX Live style sets such an
    aysep. Fix: natbib's binding passes an empty aysep phrase when the key list is blank (natbib.sty prints it only
    inside its key loop); 1
  - CITEDELIMNOTE — (CITEEMPTYKEY review r2) a key-less cite whose note is only delimiters or equals a custom
    separator is emptied: `\citep[][;]{}`, `[][()]`, and `\citep[][and]{}` under `citesep={ and }` (pdflatex
    "(, ;)", "(, and)"; base kept them in the post XML). Fix in the binding, which knows whether a note was given; 1
  - CITEKERNELEMPTY — `\cite[p.~2]{}` prints "[, p. 2]" with no message; pdflatex prints "[?, p. 2]" and warns
    "Citation `' undefined"; `\cite{}` is empty where pdflatex prints "[?]"; 1
  - ATOPSALVAGE — `$a + {n \atop k \lxmbf}$` and the `\binom` shape lose the numerator in a Fatal salvage (pdflatex
    prints n over k); the `\binom` repro pins it as PARTIAL; 1
  - SALVAGE-ALIGN-REVERSION — a math alignment cut short by the Fatal (`pmatrix`, `cases`, `split`) reverts as
    `\begin{cases}\end{cases}` with no cells in its `tex` (1903.08357 gains 6 `\begin{split}\end{split}`; base the
    same on a plain salvage); 1
  - SALVFORMULA-REVERT — the salvage's inline-formula wrapper (`constructor::salvaged_formula`) reverts as an opening
    `$` with no closing one (empty trailer), seen in an enclosing formula's `tex` (1903.08357, 6 attributes, all in
    a region an earlier error garbled); an empty `reversion` would drop the construct's TeX instead, so the wrapper
    needs a matching trailer; 1
  - AMSREFSALPHA — amsrefs' `alphabetic`/`shortalphabetic` labels (amsrefs.sty:1113, :1121) print `[n]` where the PDF
    prints `[AB06]`; 1410.4173 and the `06_cluster_bibliography` amsrefs fixture (its comment names this row); 1
  - AMSREFSDUPKEY — a `\bib` key given twice keeps one entry silently (E=0 W=0), at the first copy's position with the
    last copy's data; TeX prints both and warns `Duplicate \bib key`. Probe
    `scratch_revAMSREFSORDER/src/p09_dupkey.tex`; 1
  - ARABTEXVERB — [binding] two `\verb` gaps under arabtex: (a) alatex.sty:34-41 replaces `\verb`, so under arabtex an
    inline `\verb|a%b|` is `<text font="typewriter">` instead of the binding's `<verbatim>` (the text is kept, the
    markup lost); the fix restores the kernel's `\verb` as ARABTEXBEGIN restores `\begin`/`\end`, and flips the row of
    `arabtex_utf8_wrapper_environment_ends_at_its_end.tex` that pins the typewriter text; synthetic; (b) `\verb` or a
    `verbatim` inside an `arabtext` body under utf8: the body is read ahead, so a `%` starts a comment before `\verb`
    sees it; text after it is lost and a literal `\end{document}` can print (TeX errs "Illegal arabic command: \verb"
    too). Probes `scratch_revARABTEXBIND2/p/a02*`, `a03*`, `a06*`; 2
  - TXTSYMUNAVAIL — with `[LAE,T1]{fontenc}`, an Arabic letter in T1 text is dropped silently (`\TextSymbolUnavailable`
    is a no-op in sect08.rs) where pdflatex errs "Command \dal unavailable in encoding T1"; SHARED with Perl; 1
  - PROTUCHAR — `\DeclareUnicodeCharacter` defines an unprotected active character (sect08.rs; Perl the same), where
    utf8.def:178-188 makes the lead byte `\protected`: `\edef\x{د}` gives `\?\dal` (pdflatex `د`); PERL-ORIGIN; reach
    unmeasured (2003.09520 now bypasses it through the arabtex binding); 3
  - COLLCELLSUPERTAB — a supertabular's `\@currenvir` is `table` (supertabular_sty.rs `\@supertabular@start` opens
    `\begin{table}`), so `\end{supertabular}` never ends a collcell-collected last cell: `{cC} d & f \\ g & h
    \end{supertabular}` gives 1 Error and `[h` (pdflatex clean, "[h]"; base `[h` silently). Fix: give the body TeX's
    `\@currenvir`; audit deluxetable_sty.rs, float_sty.rs, aas_support_sty.rs, emulateapj_cls.rs. RED
    `alignment-bindings/collcell_supertabular_last_cell_at_end_supertabular_red`; 1
  - COLLCELLPAIR — the same-name rule (OD #1220) cannot pair an own-name `\end` hidden in a macro
    (`\newcommand\stoptab{\end{tabular}}` in a nested `tabular`) or an own-name `\begin` that opens no table
    (`\string\begin{tabular}`): the collected cell runs to the end of input with an Error where pdflatex is clean
    (base lost the `]` silently). Probes `scratch_COLLCELLEND/r2/m/m02*`,
    `scratch_revCOLLCELLEND2/p/r13_string_begin.tex`; 1
  - COVEREMPTYMAKETITLE — the cover rule (OD #1225) reads "a `\maketitle` ran", not "the title block printed": with
    `\renewcommand{\maketitle}{}`, a notice `{titlepage}` and `\maketitle`, pdflatex prints only the notice; the HTML
    shows the title and author beside it (base hid them). The gate wants the kernel flush's own print; reword the
    `cover_order.rs` comment with it. Probe `scratch_revCOVER/p/p02_empty_maketitle.tex`; 1
  - COVERELSFRONT — elsarticle's `{frontmatter}` beside a notice `{titlepage}` still hides the title block:
    `\end{frontmatter}` runs no kernel `\maketitle`, so OD #1225 never classes the cover; pdflatex prints title, author
    and address after the cover. Probe `scratch_revCOVER/p/p07_elsarticle_cover.tex`; 1
  - CREFTWOCAP — two captions of different types in one minipage (`\caption` then `\captionof{table}`) make one panel
    own both `ltx:tags`: `\cref{fa}` to the figure prints "tab. 1" (pdflatex "fig. 1"), and two figure captions there
    print one number for both labels; the panel split, `tie_held_tags` and the post's name pick must change together.
    Probes `scratch_revDELTA1205/A/a9c_clean.tex`, `a5_two_captions.tex`; base the same; 1
  - NAMECREFEMPTY — `\namecref{f}` of a target whose type name typesets nothing shows "1 C" in the HTML (post
    crossref.rs:878-900 title-chain fallback) where pdflatex prints nothing; base the same. Probes
    `scratch_revCREFTAGDEFER/p/v_emptyerr.tex`, `w_empty.tex`; 1
  - FATALSWALLOW-REST — an escalated Fatal is still dropped where the caller returns no `Result`: the register `From`
    impls (`register.rs:361/:385/:414`), `findnodes` (`xml.rs:343/:378`), `model.rs:622`, the `\wd` getter
    (`tex_box.rs:1714`), pgfmath (`pgfmath_code_tex.rs:290/:463/:885/:2194`), tcolorbox, xkeyval, xcolor and three
    `converter.rs` sites; an Error looped past the cap through `\pgfmathparse` or a register cast keeps running. Fix:
    a latched-Fatal re-raise at the next token read (`read_internal_token_checked`), outside speculative scopes; 1
  - WARNSTORM — a Warning in a loop has no cap: `\newcount\c \def\x{\c=\relax\x}\x` writes about 3.2 million identical
    "Missing number, treated as zero" Warnings (a 603 MB log in 170 s) until the deadline, base and head alike; TeX counts it as an error
    and stops at 100; 1
  - IGNOREFATALKEY — (FATALSWALLOW delta review, suspected by reading) `log_fatal` records a Fatal's key as printed
    even inside a diagnostics-ignoring scope (`tex_math.rs:2504`, `latex_constructs/mod.rs:6277`, `:6341`,
    `expl3_sty.rs:153`), where nothing prints; a later identical real Fatal is then not printed and the status can
    read below 3. Fix: under `diagnostics_ignored()`, tally and return without recording (as `mute_errors_after_fatal`,
    `error.rs:773`); guard a unit test; 1
  - C0CATCODE — our LaTeX format keeps catcodes 1-31 (but tab, ^^J, ^^M) at 12 where latex.ltx:22184-22189 makes them
    13, so a C0 byte in a document without inputenc prints as its OT1 glyph (`^^H` → Φ) with no diagnostic, where
    pdflatex errs and drops it; `\DeclareUnicodeCharacter` therefore counts a C0 control of catcode 12 as active
    (KPE #1386's interim exception, RED `unicode-catcodes/declare_unicode_c0_made_other_errs_red`). Fix: the format's
    catcodes as latex.ltx sets them, with its own A/B (dropped glyphs, new Errors, a dump change); OD #1137 names it.
    Probes `scratch_revINPUTENCDECL/pr/p16_c0_noraw.tex`, `p9`, `p10`; 1
  - DECLUNIGROUP — `{\DeclareUnicodeCharacter{0008}{X}}` then `A^^HB` gives 1 Error and "AB" (ours and Perl, whose
    `DefMacroI` is local, latex_constructs.pool.ltxml:5885); pdflatex 0 errors, "AXB" (utf8.def:217-220 `\gdef`).
    PERL-ORIGIN; repro `scratch_rcUNICTRL3/rep/group.tex`; 1
  - TCBKEEPCAP — tcolorbox `listing remove caption=false` loses the listings caption ("Listing 1: KeptCap" in the PDF,
    nowhere in ours) and the next plain listing is numbered 1 where pdflatex numbers it 2 (base the same). Probe
    `scratch_revLSTDEINIT/p/q2_tcb.tex`; 1
  - CYCLEINPUT — a box loop over an `\input` file's equal lines is called a cycle: `\setbox0\hbox{\input{eqh}}`
    with 40,000 lines of `a\hbox{}b\hbox{}%` ends in `Fatal:Stomach:Recursion` (a 4-box window held for 50,176
    boxes) where pdflatex is clean, base and head alike; a Mouth token's file position reaches the gullet's fingerprint
    (`gullet.rs:1837-1840`) but not the stomach's span salts. Fix: feed every file read's position into the span
    history, or sample the current Mouth line once the guard is active; no arXiv witness; 1
  - HARVARDCITE — (DG 2026-12-05: a row, no new binding now) under harvard.sty (and the iucr/iucrjournals classes
    that load it) every citation prints its raw key with 0 Errors: harvard.sty loads raw and its `\harvarditem` gives
    keyless bibitems; Perl has no binding either. Witnesses 2504.07452, 2505.20965, 1705.06121, 1707.09045, 2012.04247,
    2209.09581 (39-66 citations lost each); reach about 12 of 30k. A thin binding would sit on natbib's reader
    (`agent_reports/ADV_NEXTBATCH5_2026-12-05.md` pick 4); 2
  - EQDD-REOPENLABEL — a `\label` in an `{equation}` reopened after a `$$ … $$` intertext names the wrong number: TeX's
    `\@currentlabel` (empty after `\mathdisplay`'s `\global\let\df@label\@empty`, amsmath.sty:2800) gives `()` or `(??)`
    where ours shows `(S0.Ex3)` unsectioned (base `(1)`) or the next equation's number. Probes
    `scratch_revEQDDEMPTYNUM/q/q01.tex`, `q18.tex`, `scratch_revEQDDEMPTYNUM2/q/r05.tex`, `r09.tex`; 1
  - EQDD-TAGINV — after a nested display, amsmath's push inverts `\iftag@` (amsmath.sty:2905), so a later `\tag`/`\tag*`
    in the outer equation raises "Multiple \tag" and pdflatex prints the number; ours prints the tag and every later
    equation is one below pdflatex. Probes `scratch_revEQDDEMPTYNUM3/q/s11.tex` D, `s03.tex` C; 1
  - EQDD-NESTALIGN — an `{align}`/`{gather}`/`{multline}`/`eqnarray` in an `{equation}`'s `\parbox` drops the outer
    number, and a `\[` in an align cell drops row 2's (1) (base the same; pdflatex prints them). Probes
    `scratch_revEQDDEMPTYNUM3/q/s05.tex`, `s06.tex`; 1
  - FONTENCUSEFONT — fontenc should apply `\usefont{\encodingdefault}{\familydefault}{\seriesdefault}{\shapedefault}`
    as fontenc.sty:116 does: a pending family, series, shape or size before `\usepackage[T1]{fontenc}` stays pending
    in ours where TeX resets it (or applies the size). Evidence probes `scratch_revFONTENCPICK_r3/tex/q09`, `f08`,
    `f15`, `f17`, `scratch_revFONTENCPICK_r4/tex/r01`, `r04`, `r05`, `r08`, `r09` (a pending `\fontsize{12}{14}`:
    `\font@name` is the 12pt name while `\the\font` stays 10pt); once it lands, `pickup_font`'s `define` split can go; 2
  - FONTENCTFM — the `\T1/…` names load cmr10/cmbx10 where pdflatex loads ecrm1000/ecbx1000 (and ecrm1200 → cmr10):
    `\usepackage[T1]{fontenc}` then `\fontname\font`; 1
  - IJCAIRAWCLASS — a paper's own class that `\RequirePackage{ijcai21}` with the paper's ijcai21.sty beside it reads
    the raw style: every citation prints "?" with "Citation undefined" Warnings, where pdflatex prints "Linke et al.
    [2019]" (base the same). Probe `scratch_revIJCAICITEFORM/p/r4c_class.tex` with `p/myijcai.cls`; 1
  - IJCAIBIBLABEL — the bibliography labels read "Linke et al. (2019)" (or "Linke and Ady [2020]" under `named`) where
    IJCAI's `\@biblabel` prints "[Linke and Ady, 2020]" (ijcai21.sty:317); 2505.14566. Fix in natbib's `\NAT@wrout`.
    Probes `scratch_revIJCAICITEFORM/p/r1_forms.tex`, `p3/r3_named.tex`; 1
  - NATBIBRENEWCITET — a document's `\renewcommand{\citet}` under natbib is dropped with only an Info where pdflatex
    prints the document's definition (natbib's lock; the analogue of BLXOWNCITET). Probe
    `scratch_revIJCAICITEFORM/p/r4a_nonijcai.tex`; 1
  - LSTBREAKCOUNT — `lst_block_size` (listings_sty.rs ~:783) counts a `breaklines` display listing's lines as
    `ceil(natural width / linewidth)`, ignoring word-boundary breaks and continuation indents: about one line short
    (120pt minipage: pdflatex 84pt, ours 60pt). Probes `scratch_revLSTSIZER/p/d2.tex`-`d5.tex`; 1
  - BOXFOOTNOTEWD — `\setbox0\hbox{a\footnote{plain text}}` measures 345pt; pdflatex 9.49pt (the note's text is
    measured as if it stayed in the box). Probe `scratch_revLSTSIZER/p/fn.tex`; 1
  - PATCHCMDCATCODE — `\patchcmd` rescans and rebuilds a body under the style-file catcode table (`tokenize_internal`,
    etoolbox_sty.rs `\patchcmd` closure); TeX's `\etb@ifscanable`/`\etb@patchcmd@scantoks` (etoolbox.sty:1219-1234,
    :1373-1379) use the current catcodes with `@` a letter. So a patch TeX makes is refused where a character's catcode
    differs (`\catcode`\_=12`, ngerman `"`, babel french `:` inside the document); base applied it but rebuilt the body
    wrongly. Our `\ifpatchable` (raw `\etb@ifscanable`) says yes there. Probes `scratch_revMEANINGPROTECT3/t/q10.tex`; 1
  - APPTOTEXTBF — `\appto\textbf{[A]}`: 5 Errors and the rest of the document lost (base the same); our `\textbf` is a
    macro taking arguments, TeX's the robust `\protect \textbf␣`. Probe `scratch_revMEANINGPROTECT3/t/q7.tex`; 1
  - APPTOCITEHYPERREF — `\appto\cite{[C]}` under hyperref prints "[]" (the citation lost); pdflatex "[1, C]" (base the
    same). Probe `scratch_revMEANINGPROTECT3/t/q9.tex`; 1
  - PRETOLOCKEDINFO — `\preto\section{[S]}`, `\preto\footnote{[F]}` are dropped under "Info:ignore … Ignoring
    redefinition" with no Warning, so the loss is not counted (base the same); pdflatex prints the hook. Probe
    `scratch_revMEANINGPROTECT3/t/q9.tex`; 1
  - PRETOLABELFATAL — `\preto\label{[L]}` ends in `Fatal:Stomach:Recursion` (base the same; pdflatex 2 errors):
    `\appto`/`\preto` have no `\ifdefmacro` test, so a non-robust binding is wrapped into a self-call. Probe
    `scratch_MEANINGPROTECT/r3/lk.tex`; 1
  - XAPPTOCMDARGS — `\xapptocmd` with a nonempty hook on a robust binding that takes arguments (`\mbox`, or `\frac`
    after `\xpretocmd`): TeX appends to `\N␣`'s body; ours warns and takes the failure branch. RED
    `package-bindings/xpatch_appends_to_a_robust_inner_red`; 1
  - SUBCAPLIST395 — subcaption's caption makes a `<toccaption>` copy TeX never writes (subcaption.sty:220 `list=0`),
    and the copy's last macro meets its `}`: `\usepackage{subcaption}\def\foo#1{[#1|]}`, `\caption{sub \foo}` in a
    `subfigure` gives 2 Errors where pdflatex has 0 and drops the copy's macro output; `\subcaptionbox{Boxed \foo}`
    gives 4 against pdflatex's 2. Fix: honour caption's `list=` (no list copy, or a stand-in copy); 2
  - BOX395 — stand-ins where TeX has none, or none where it has one: `\item[\foo]` 4 Errors against pdflatex's 2;
    run-in headings (latex.ltx:17268-17270, :17313) and titlesec's starred heading under `\titleformat` take the
    stand-in where TeX errs (pdflatex 6, ours 2, text kept); no-width `\makebox{}`/`\framebox{}`/`\fbox{}` give 0
    where pdflatex has 2. Titlesec's numberless title also loses a written last space that its
    `#4{#8}\kern\z@\ttl@strut\@@par` (titlesec.sty:754-755, :777-778) keeps. Named in OD-1219; 2
  - PGFINVIS-HIDE — `\pgfsys@begininvisible` now takes no argument, as in pgf, but shows the material pdflatex hides
    (talk.cls:279, :293, :309 hide this way too). Open: how hidden text spans a node's interrupted picture
    (`\pgfinterruptpicture` sets `\pgfpicturefalse`, pgfcorescopes.code.tex:756). Guard row
    `pgfsys_invisible_takes_no_argument`; witness 2012.04400; 3
  - SIUNITXCHARA — `siunitx_sty.rs:2509` fully expands a unit's text, which runs `\a` after `` \char` `` and meets a
    `}`. RED pin `perfect_kernel_batch77r::siunitx_unit_presentation_keeps_control_words`; 1
  - SVJ3INST — svjour3's trailing `\at` in `\institute` meets `\inst`: 2 Errors more than pdflatex and a line break in
    the affiliation (svjour3.cls is not in TeX Live). RED pin
    `perfect_kernel_batch66h::svjour3_doubled_at_left_in_text_closes_once`; 1
  - ERRCAP395 — an already-erroring paper whose §395 incidents add TeX's two Errors each crosses the 100-error cap and
    ends in `Fatal:TooManyErrors:MaxLimit(100)`, losing the rest: cs0308004 (33 → 101 Errors, words 9043 → 4877;
    `\DefineShortVerb{\#}` before the backend loads, l3backend-dvips.def:1028), 2104.00462 (22 → 101, 8352 → 5837;
    spreadtab's braced cell). TeX dies on both too (`latex`/pdflatex, no PDF): head is TeX here. Open for DG: content
    after TeX's cap (a salvage) against the cap's parity. `RC_RUNAWAY395_CAP_2026-12-05.md`; 2
  - TABACCNEST — a nested `\a` accent, ``\a`{\a'{u}}``, renders "`ú" (a spacing grave) in body text and frontmatter
    alike, where ``\`{\'{u}}`` gives "ú̀"; engine-wide, not frontmatter; 2
  - FMSUPCOMMA — `\author{Gus Pe\~n$^,$\footnotemark[3]}` drops the superscript comma pdflatex prints ("Peñ,‡")
    with no Warning; same on base, plain accents too; 1
  - BLXTEXTCITEALPHALABEL — under `style=alphabetic`, `\textcite{k}` / `natbib=true` `\citet{k}` print an empty
    label, "Adams []", where pdflatex prints "Adams [Ada01]" (`.bib` and `.bbl` routes; the `Number` slot of
    `show="Authors Phrase1NumberPhrase2"` finds no alphabetic label in post, suspected). Content loss, pre-existing;
    rank above the punctuation rows; 1
  - BLXCITETMULTI — a textual citation's final conjunction (biblatex.def:115-121 `\textcitedelim`): `\textcite{k,m}`,
    `\citet{k,m}`, `\textcites{k}{m}` in every style print "Adams [1], Brown [2]" where pdflatex prints "Adams [1] and
    Brown [2]", and ", and" before the last of three or more. The non-final "," is given (repros
    `index-bib/biblatex_textcitedelim_alphabetic.tex`, `biblatex_textcites_authoryear.tex`); the "and" needs a
    final-separator attribute the post processor does not have. Also the verbose styles' ";" case (biblatex.def:115-121
    switches to ";" when the language has `\finalandsemicolon` and a cited name list has more than two names):
    `\textcite{q,m,n}` under verbose, q with three authors, pdflatex "Evans, Fox, and Gold; Brown and Dean; and Cole",
    ours ",". Pre-existing; 1
  - BLXTEXTCITESNONAY — under numeric or alphabetic, `\textcites{k}{m}{n}` prints "[1, 2, 3]" without the names;
    pdflatex prints "Adams [1], Brown and Dean [2], and Cole [3]". Content loss, pre-existing; 1
  - BLXMAXCITENAMES — under authoryear a three-author `\textcite` prints "Evans et al. (2004)" where pdflatex prints
    "Evans, Fox, and Gold (2004)" (maxcitenames). Content loss, pre-existing; 1
  - BLXDELIMFMTUSE — a document's `\DeclareDelimFormat` for `nameyeardelim`, `finalnamedelim` or `postnotedelim` is
    now defined but never printed: pdflatex "Brown & Dean, 2002: p. 3", ours "Brown and Dean, 2002, p. 3".
    Pre-existing; 1
  - BLXCHICAGOAD — `style=chicago-authordate` renders numeric labels "[1; 2]" where pdflatex prints "Adams; Brown and
    Dean". Pre-existing; 1
  - C1BYTEACTIVE-a — under `[utf8]`, `\def <8E>{\'e}` with no `\catcode` line errs `expected:<cs>` and prints
    "caf<U+008E>", where pdflatex reads the byte utf8.def:174-190 already made active and prints "café": nothing marks
    the byte as the document's before the `\def` reads it (mouth.rs `utf8_c1_byte_is_owned`, OD #481's C1BYTEACTIVE
    addendum). RED `unicode-catcodes/utf8_c1_byte_def_without_catcode_red`; 1
  - C1BYTEACTIVE-b — an owned C1 byte and a U+008E of a UTF-8 line are one `T_ACTIVE(U+008E)` with one meaning:
    `\DeclareUnicodeCharacter{008E}{X}`, `\catcode`\<8E>=13 \def <8E>{\'e}`, then `caf<8E>` and a UTF-8 `<C2 8E>x`
    give 0 errors, "café and éx." (the declaration lost), pdflatex "café and Xx." (base 1 Error, "Xx"); with no
    declaration the UTF-8 character prints "é" where pdflatex errs "not set up"; a declaration and a `\catcode` with
    no `\def` print "X" for the byte where pdflatex errs "Invalid UTF-8 byte". Fix needs a route-distinct token or
    meaning (an `\lx@` name must not reach `tex=` or reversion). RED
    `unicode-catcodes/utf8_c1_owned_byte_and_declared_code_point_red`; 2
  - FMFNMARKSCRIPT — acmart `\author{Ann Able\footnotemark$^1$ \and Bob Baker$^2$}` gives `<note mark="1" …>` where
    pdflatex prints "∗1". Same on MAINDEC07. No witness; 1
  - LIPICSMULTIMARK — lipics-v2019's `\author{Fr\'ed\'eric Blanqui$^{1,2}$ \and …}{$^1$ INRIA \and $^2$ LSV …}{}{}{}`
    gives Blanqui only INRIA (pdflatex prints both marks); witness 1906.11649; 1
  - CREFSORTCOMPRESS — a `\cref` list keeps the document's order and every number: `\cref{fig:c,fig:a,fig:b}` prints
    "figs. 3, 1 and 2" where cleveref (default `sort`, `compress`, cleveref.sty:3794-3797) prints "figs. 1 to 3", and
    `\cref{fig:b,fig:a}` "figs. 2 and 1" for "figs. 1 and 2", and a repeated label is printed twice (`\Cref{eq:a,eq:a}`
    "Equations (1) and (1)" for "Equation (1)"); needs the targets' counter values and prefixes at `settle_cref_lists`
    (sect11.rs); `\cref@currentlabel` now carries pdflatex's prefixes for the kernel steps (REFSTEPCAT); 1
  - CREFCONJFONT — a list over two types whose conjunctions are not text (`\renewcommand\crefpairgroupconjunction{
    \textbf{with} }` after `\begin{document}`, then `\cref{eq:a,fig:a}`) is not grouped, "eqs. (1) and 1" where
    cleveref prints "eq. (1) with fig. 1" (`settle_cref_lists` reads a conjunction's text from its definition); and in
    a list of one type the reference after a font conjunction lands inside the font's `ltx:text`; base the same; 1
  - CREFMATHLIST — a list over two types in math (`$a\overset{\cref{eq:a,fig:a}}{=}b$`) prints "eqs. (1) and 1" where
    cleveref prints "eq. (1) and fig. 1": `cref_multi` groups no list in math; base the same; 1
  - CREFSAMETYPE — `\crefname{table}{fig.}{figs.}` + `\Crefname{table}{Figure}{Figures}`, then `\cref{fig:a,tab:a}`
    prints "figs. 1 and 1" where cleveref prints "fig. 1 and fig. 1": cleveref compares the types' `\cref` formats
    (`\cref@isrefsametype`, cleveref.sty:527-559), `record_cref_types` (sect11.rs) their names; base the same; 1
  - CREFTHMSHARED — `\newtheorem{lemma}[theorem]{Lemma}`: `\cref{lem:a}` prints "lemma 2" where cleveref prints
    "theorem 2" (the shared counter's type), so `\cref{thm:a,lem:a}` prints "theorem 1 and lemma 2" for "theorems 1
    and 2"; base "theorems 1 and 2" by the first type only; 1
  - CREFAPPENDIXTYPE — `\appendix\section{App}\label{app:a}`: `\cref{app:a}` prints "appendix A" where TL 2025 pdflatex
    prints "section A" (cleveref.sty:176-225's `\refstepcounter` patch no longer takes), so `\cref{sec:a,app:a}`
    prints "section 1 and appendix A" for "sections 1 and A" (base "sections 1 and A", by the first type only); 1
  - LABELSCOPE — a `\label` that lands on `<document>` without any Fatal: 2512.23008 (a `\label{eq:poisson_b}` inside
    inline `$…$`, main.tex:57) and 2604.25339 (`First`, `footnoteinfo`, in no `.tex` of the archive; their origin is
    unknown). Both were listed under DIGFATAL-CLOSE but reach no Fatal on main; 1
  - FNMARKDOUBLE — when raw code prints the in-text mark before a footnotetext note, the HTML shows the mark twice:
    `\usepackage{nccfoots} … Alpha\Footnote{*}{Starred note.}` gives `Alpha<sup>*</sup>` and the note's own
    `ltx_note_mark` "*"; manyfoot's `\footnotemark<X>` + `\footnotetext<X>` alike. Same on MAINDEC07 (plain-text
    mark then). No witness; 1
  - BOXREREADAMP — amsmath's `\boxed`, math `\underline` and `\textbf` in math digest a read `{}` at the cell's
    alignment count, so an `&` a macro re-reads in it ends the cell (pdflatex 0; Rust 11 Errors per box, Perl 35 for
    the three; KNOWN_PERL_ERRORS #931); fix: `HBoxPlain` where the real definition sets the argument in braces. RED
    `kernel-alignment/math_box_argument_reread_ampersand_red`; 1
  - GLSSUBNAME — a sub-entry's name is printed in the list under glossaries' default `list` style, which pdflatex does
    not print. Same on MAINDEC07. No witness; 1
  - LSTHOOKS — code added with `\lst@AddToHook{Init}` or `{DeInit}` is dropped: the binding runs none of listings'
    hooks. `\lst@AddToHook{DeInit}{ZZH}` + three display listings: pdflatex prints ZZH 3 times, we print it 0 times; 2
  - LSTTCBRAW — commands made by `\newtcbinputlisting` (`tcblistingscore_code_tex.rs:261`) and tcolorbox's
    `\dispExample`, `\dispListing`, `\tcbusetemplisting` call the unbracketed `lst_process_display`, so a
    `\g@addto@macro\lst@DeInit{ZZD}` hook's text is dropped after them (pdflatex prints it once each, as they read back
    with `\lstinputlisting`); `\tcbinputlisting` itself is bracketed. Once bracketed they need the write-file aspect
    check too; 1
  - LSTTEENEST — a tcolorbox `listing file` box inside an open listings target (`\lst@BeginAlsoWriteFile{\jobname.x}`,
    a `\newtcblisting{tl}{listing only, listing file=\jobname.lf}` box "boxed", an `lstlisting` "inside",
    `\lst@EndWriteFile`, an `lstlisting` "after", with `\lstloadaspects{writefile}` and
    `\g@addto@macro\lst@DeInit{ZZD}`): pdflatex prints "boxed Two. inside Three. after ZZDFour.", we print
    "boxed ZZD Two. inside ZZD Three. after ZZD Four." — the tee and the target share one state
    (`\lxlstbeginwritefile`, `lst_writefile_open`, `\lx@lst@EndWriteFile`), so the tee's end clears the target; and an
    `\lstinputlisting{\jobname.x}` after the target ends shows an empty listing where pdflatex shows "boxed inside"
    (pre-existing). Fix: the tee gets its own state, or saves and restores the target's; 1
  - LSTWFLEAK — an `\lstnewenvironment` whose start code opens a target it never ends
    (`{\lst@BeginWriteFile{\jobname.wf}}{}`) hides every later listing: `LST@WF@file` is global where listings'
    `\lst@MProcessListing` let is group-local. pdflatex errs once ("`\begin{wf}` ended by `\end{document}`") and shows
    the second listing; we give 0 errors and drop it. Pre-existing; 1
  - LSTINLINEEOL — an `\lstinline` with no closing delimiter is not ended at the end of its line: in a paragraph
    pdflatex errs "lstinline ended by EOL" and prints "A abcB", we give 0 errors and take `B\end{document}` into the
    code; in an `l` cell we drop the rest of the document. Pre-existing; 1
  - PGFLITTEXT — a literal's own text is not kept: `\pgfmathparse{(1.500)}` pdflatex 1.500, ours 1.5; `.5` .5, ours
    0.5; `frac(626.10)` 0.10, ours 0.1 (round.code.tex:83-105 splits the operand's text). `sqrt`, `pi`, `e`, `int`,
    `frac` and a declared function keep theirs; 6 of the oracle's 8 mismatches; 2
  - PGFLOGTINY — `ln`/`log2`/`log10` of an operand below 1sp: pgf errs and runs its series on 0
    (`log2(0.0000061)` pdflatex -15.7878), ours the f64 log (-17.32275), no Error; 2 of the oracle's 8; 1
  - PGFSETLEN — `\pgfmathsetlength{\dimen0}{…}` typesets the expression and sets another register (base too); 1
  - PGFTRIGRAD — `trig format=rad` is ignored by the natives: `sin(1)` pdflatex 0.84143, ours 0.01746; 1
  - PGFVECLENOVF — `veclen(12000,12000)`: pdflatex 11.3136 with "Arithmetic overflow" (its `\multiply` wraps), ours
    16383.99998; 1
  - PGFUSERUNITS — a declared function's body that parses a unit (`\pgfmathdeclarefunction{q}{1}{\pgfmathparse{
    sqrt(#1)}}`, `q(16pt)`) declares units for the outer parse (pdflatex 4.00000, ours 4.00000 with units, base the
    same); the body's group ends them in pgf, while pgfplots' bar width (2110.14597) relies on ours. Drawn geometry
    moves: `({q(16pt)},0)` is 113.81097pt in pdflatex, 4.0pt in ours; 2
  - PGFUSEREMPTY — `g()` of a 0-argument declared function: pdflatex empty, ours its value (base too); 1
  - PGFRADIX — `hex`, `Hex`, `oct`, `bin` print the decimal: `hex(2150)` gives 2150.0, pdflatex 866 (base too); 1
  - PGFFACTOVF — `factorial(8)`: pdflatex 13440.0 (its own overflow wrap), ours 16383.99998 (base too); 1
  - ENITDESCLEAK — inside a keyed `{description}`/`description*`, a document's own `\descriptionlabel{…}` call gets the
    key's format (pdflatex: the document's, CMBX10), and a mid-list `\renewcommand\descriptionlabel` replaces the list's
    label (pdflatex keeps the `\makelabel` fixed at the list's start, CMBXTI10; ours sans upright, the base sans
    italic): `\descriptionlabel` is the list's `\makelabel` because the kernel's `{description}` item calls
    `\descriptionlabel` (`ref_step_item_counter`); fix there, calling `\makelabel` for a `@desc` item too; repro
    `list-structure/enumitem_description_label_call_red`. Shapes: a call in the item text,
    `\item[\descriptionlabel{…}]`, the TeX.SE `\inlineitem` snippet, `\setlist[description]{font=…}` plus a call, and
    under amsart with `[font=\normalfont\itshape]` the italic carries on into the text after the call. Worse than the
    base, but no TeX Live package or class calls `\descriptionlabel` in an item, and of 938 census papers loading
    enumitem and naming it, 2 call it (both `\inlineitem`), neither in a keyed description; 1
  - ENITNESTBAREREF — a `\ref` to a bare description item nested under a labelled item reads the parent item's
    label ("Outer"); pdflatex gives the enclosing counter ("2"); keyed or key-free, the same on the base; 1
  - LTXUTILTAB — ltxutil's `\switch@tabular` path (ltxutil.sty:921-1031, `\@array@ltx`/`\@tabclassz@ltx`, taken when
    array is unloaded): `\documentclass{article}\usepackage{ltxgrid}` + `\begin{tabular}{|c|c|}a&b\\\end{tabular}`
    gives 0 Errors but a `<tabular class="ltx_markedasmath" vattach="bottom">` with `align="right"` cells and the `|`
    rules as `<rule>` inside them; pdflatex centres them (Perl, which does not raw-load ltxgrid, gives `border="l r"`).
    2502.03242's two `|c|…|` tabulars take this path since QAPRELOAD: 176 cells right where the base, with its 183
    Errors, had 160 centred; 2
  - QAONECOL — quantumarticle.cls:344-351 loads ltxgrid in twocolumn mode (its default) and defines `\twocolumn` and
    `\onecolumn` through `\twocolumngrid`/`\onecolumngrid`; the binding (as Perl) does not, so a paper's own
    `\usepackage{ltxgrid}` undefines them (ltxgrid.sty:1356, :1419): 2510.09575 2 `undefined` Errors at `\onecolumn`
    and `\twocolumn`, pdflatex 0. Loading ltxgrid in the binding takes every quantumarticle paper through LTXUTILTAB
    first; 2
  - STARTTOCLOA — algorithm2e's float carries no `inlist="loa"`, so its `\listofalgorithms` (now a `<TOC lists="loa">`)
    is empty in HTML; `\minitoc` (minitoc.sty's own `.mtc<N>` files, no `\@starttoc`) prints nothing. No witness; 2
  - CFTHOOKTOC — tocloft's `\cfttocprehook`/`\cfttocposthook` text is dropped: the binding puts back the kernel's
    `\tableofcontents` (tocloft_sty.rs), which runs no `\@starttoc`; pdflatex prints it, no Warning on either side
    (`\renewcommand{\cfttocprehook}{Before.}\tableofcontents`). Same on base; 1
  - NEWFLOATLISTOF — newfloat's `\listof<type>s` after `\DeclareFloatingEnvironment` is undefined (`\listofdiagrams`,
    E=1, base too); newfloat.sty:101-103 defines `\listof<type>`/`\listof<type>s` (`\newfloat@listof`, :132-147: the
    kernel's `\listoffigures` with `\ext@figure` swapped). Not bound; 1
  - STARTTOCMEMOIR — under memoir a raw `\@starttoc{<ext>}` lists nothing: memoir.cls:7121 renews `\@starttoc` raw,
    without `\lx@starttoc@list` (a newfloat `\listof` there: pdflatex "Diagrams 1.1 A diagram caption", ours no
    list; base the same). Pre-existing content loss; 1
  - SCICITEREF — legacy-TL (2209.13209): TL 2025 nameref.sty:352-359 redeclares `\Ref` at begin-document (hyperref
    ≥ 2022-05-13), so a paper's `\def\Ref{Ref.~}` after hyperref is lost and `\Ref \citenum{a}` takes `\citenum` as
    its label; pdflatex TL 2025 errs too (11 `!` on the repro), the author's PDF predates it. Repro (needs the
    paper's own scicite.sty beside it; TL has none): `\documentclass{article}\usepackage{scicite}
    \usepackage{hyperref}\def\Ref{Ref.~}\begin{document}See \Ref \citenum{a}.\begin{thebibliography}{9}\bibitem{a}
    A.\end{thebibliography}\end{document}`; fix: a year-conditioned nameref, not a scicite patch; 2
  - SCICITEOOM — Rust-only (2209.13209): the paper's full preamble + its body line 189 exhaust 6 GB where pdflatex
    finishes (with errors); the minimal scicite+hyperref repros give errors, no OOM. Bisect: keep line 189 as the
    body and drop the preamble's packages and definitions one at a time until the peak falls; 2
  - TITLINGFNMARK — titling on a title page under an emptied `\@makefnmark`: titling's `\maketitle` sets its own
    `\@makefnmark` (titling.sty:122-123), so pdflatex prints "Ann Able1 Bob Baker2"; we write both notes unmarked (the
    fail-safe, `enter_title_page_marks` declares no hook): `\documentclass{report}\usepackage{titling}
    \makeatletter\renewcommand\@makefnmark{}\makeatother` + two `\thanks`; 1
  - SIAMPROCTP — siamproceedings' `titlepage` `\maketitle` (siamproceedings.sty:153-176) prints the arabic in force
    ("Ann Able1 Bob Baker2"); its binding declares no marks, so both notes are unmarked. RED
    `mtreduceb_siamproceedings_titlepage_marks_unknown` (was under TITLEPAGEMARKS); 1
  - TPTHANKSBODY — a `\thanks` outside `\maketitle` (a `{titlepage}` environment of its own, report): pdflatex prints
    its mark "Ann Able1", steps the counter (the body's first note 2) and never prints its text; we keep the text as
    an unmarked pubnote and step nothing (the body's note 1). Pre-existing:
    `\begin{titlepage}Ann Able\thanks{Ann note.}\end{titlepage} Body\footnote{Body note.}`; 1
  - TITLINGCONT — titling's `\continuousmarks` (titling.sty:63-64, :140 `\@bscontmark`) is a no-op in its binding and
    the kernel's reset after the title always runs: report + titling + `\continuousmarks` + two `\thanks`, pdflatex
    numbers the body's first note 3, we number it 1 (the title marks 1 2 right). Pre-existing; 1
  - FNMARKNAME — a title page's `\@makefnmark` is read for the name `\@thefnmark` (`reaches_the_fnmark`,
    `latex_constructs/mod.rs`), not for a print: a chain that only tests it (`\def\mycheck{\ifx\@thefnmark\@empty\fi}`)
    or prints it under a false switch (`\ifshowmarks…\@thefnmark\fi`) is marked 1 2 where pdflatex prints no mark
    (the top-level `\ifshowmarks` case since the title-page read began). `read_marks_part`'s `prints_the_mark` has the
    same blindness and does not walk a `\renewcommand\@makefnmark{\mymark}` body. No TL class or witness shows it; 1
  - XMLRECOVERSILENT — XML input is parsed in recover mode with libxml2's diagnostics discarded, so what libxml2 drops
    is lost with no Warning or Error: past its entity-amplification limit (200,000 references to a one-character
    entity keep 47,619 on libxml2 2.15, and the rest of the document goes), after a malformed entity
    (`<!ENTITY lt2 "p&#60;q">`: `x &lt2; y &foo; z` gives "x p y  z", every later reference lost), after an undeclared
    reference under an internal-subset-only DOCTYPE (a fatal error there: later references lost), an undeclared
    reference in an attribute value (dropped at parse), and an external entity referenced in an attribute value (a
    fatal error on libxml2 2.15: the reference and every later one lost, 0 W/E/F; on libxml2 2.9 the attribute keeps
    the reference and our attribute Warning fires). Fix: report the parse's collected diagnostics (the libxml
    crate collects them under `no_error`) as an Error, and perhaps our own expansion budget (expanded bytes ≤ max(1 MB,
    5 × input)); base the same; guard to update `cluster_cli::whatsinout::xml_input_billion_laughs_stays_bounded`
    (today 0 W/E/F, an empty paragraph); 2
  - FMSUBSCRIPTNAME — an acmart name ending on a formula holding a subscript and a superscript, `\author{Ann
    Able$^{1}_{a}$ \and Bob Baker$^{2}$}`, prints "Ann Able_a^1" (pdflatex 0 errors); ours writes `<personname>Ann
    Able</personname>` with both scripts gone, no Warning, and her affiliations unmatched (both INRIA and LSV); Bob gets
    an invented `<note mark="2" role="footnotemark"/>` and both affiliations too, where pdflatex matches his `$^2$` to
    LSV alone; `Bob Baker$_{b}^{2}$` reads as "Bakerb" (2 content-check Warnings). The `\(…\)` spelling alike
    (`creator_cut_name_ending_on_a_parenthesized_formula`). Same on MAINDEC07. RED
    `sectioning-frontmatter/creator_cut_name_ending_on_a_formula_scripted_twice`. No witness; 1
  - GLSXUNSRTLINK — (issue 1208, named in its closing reply) glossaries-extra's
    `\printunsrtglossary`/`\printunsrtglossaries` lists every entry, but `\gls{ERP}` is not linked to its `\glstarget`
    anchor `glo..ERP`; pdflatex links it. Repro: `\usepackage[abbreviations]{glossaries-extra}`,
    `\newabbreviation{ERP}{ERP}{…}`, `\gls{ERP}`, `\printunsrtglossaries`. No witness; 1
  - FMBOLDSUP — `\author{\textbf{$^2$Di Mu\"u}}` is read as an affiliation on an empty creator: the author's name is
    shown as an affiliation, the creator has none (pdflatex "²Di Muü" as the author). No witness; 1
  - EMPHEQLRPAIR — empheq sets `$<left> <display> <right>$` as one formula (empheq.sty:137, :149-174); ours digests
    each side on its own: `left={\left\{}, right={\right.}` gives 1 Error ("Extra \right.") + 3 Warnings (pdflatex 0
    `!`), the fence unpaired (PARTIAL `package-bindings/empheq_left_right_fence_pair_red`, its rows at those counts;
    witness 2502.03917); 2
  - DEADAUTHOR — an `\author{…}` after IEEEtran's `\maketitle` is digested: IEEEtran's `\author` only stores
    (IEEEtran.cls:4886) and its `\maketitle` relaxes itself (cls:4784), so pdflatex never typesets it (0 `!`). Ours adds
    a second creator the PDF does not print (with its affiliation); Perl puts the name in the body and the affiliation
    on the first author. 2505.22454's second `\author` holds a typo: both raise `Error:undefined:\KGCOE`
    (HHLClassification.tex:81), PARITY on the Error only; 1
  - GLSIDSPACE — a glossary entry's id keeps its key's spaces (`id="glo.main.computational graph"`), which HTML forbids
    in an id; the `href`s percent-encode the space (`#glo.main.trainable%20variable`), so browsers still resolve them.
    Witness 2307.12187 (glossaries keys with spaces). Check Perl before choosing a fix (id normalisation vs key
    mapping); 1
  - DEFMACROSPACE — a string-body `DefMacro!` drops its body's leading and trailing spaces: authblk `X\Authand Y` gives
    "XandY" (pdflatex "X and Y"); audit `\Authand`, `\Authands`, `\bysame`, jair `\And`/`\AND`, omnibus `\sur`; 2
  - IFXFLAGS — `\ifx` ignores `\long` and `\protected` (and `\outer`) where tex.web distinguishes them:
    `\def\a{x}\protected\def\c{x}` compare equal (probe: pdflatex "AC:FALSE. AD:FALSE.", ours "AC:TRUE. AD:TRUE."); Perl
    `Expandable::equals` the same (the note IFXPROTECTED, folded here); needs its own A/B; 2
  - SIZECLO — one mechanism for a class's size-file registers, merging four QA14K4 notes: MPW, `\marginparwidth` 0pt in
    every class (`\linewidth` in a `\marginpar` 345pt, pdflatex 65pt; size1x.clo:139-190 not ported, latex.ltx:17603 not
    applied); FNBS, the size commands set no `\baselineskip` (`\@setfontsize`'s leading: 12pt in a `\footnote`, pdflatex
    9.5pt, and in an 11pt body, 13.6pt); TXHT, `\textheight` set neither per size (11pt: 550pt, pdflatex 541.4pt) nor by
    geometry's `textheight=` (569.05511pt), and the body's `\vsize` follows; CLSPI, a class binding's `\parindent` is
    not the class's, still open after #1231 (IEEEtran and revtex4-2 15pt, pdflatex 10pt; acmart 12pt, pdflatex 10pt,
    acmart.cls:778-785; beamer and moderncv 0pt in pdflatex); 2
  - AGUOLDKP — [binding] the unbound AGU classes read raw (agujournal, agujournal2018, agujournalarxiv, agujournal2025)
    set `{keypoints}` as a starred heading over a body `itemize` and `\correspondingauthor` as a footnote: words kept,
    no frontmatter note (agujournal2019's binding, AGUKEYPOINTS). 1802.08867 (agujournal), 1802.07556, 1807.03239,
    2002.03473 (agujournal2018), 1702.02881 (agujournalarxiv), 2604.13291 (agujournal2025); 2
  - LSTCOLUMNINTERNALS — [binding] listings' `\lst@column@fixed`, `@flexible`, `@fullflexible`, `@spaceflexible`
    (listings.sty:627-660) are undefined in our binding (Perl's too, listings.sty.ltxml): a style naming one, as
    `commentstyle={\lst@column@fullflexible\color{teal}}` does, errs once (pdflatex 0); the binding models no column
    boxing, so empty macros are its faithful form. Witnesses 2312.13828, 1411.7188, 1511.04380; 1
  - FMICONINNAME — [frontmatter] an icon in an author name line becomes name text (the icon lost); pdflatex prints the
    icon; 1
  - PGFKEYSNATIVENOEXP (P3, RUST-ONLY) — [expansion] the native pgfkeys key names (pgfkeys_code_tex.rs
    `key_text(&Expand!(…))`) are not read by `\csname`'s reader, so `\pgfkeys{/u/k\noexpand\foo/.initial=W}` keeps
    `\foo` in the key and W is never found, silently: ours 0 Errors, "[V] [] [] []"; pdflatex 1 `!`, "[V] [W] [] [W]",
    as ours with `LATEXML_PGFKEYS_NATIVE=0` and Perl. Repro `tikz-pgf/pgfkeys_native_noexpand_in_a_key_name_red.tex`.
    Synthetic; 1
  - ASLINANY — [binding] asl.cls's own amsmath copy (asl.cls:2430) tests `\ifinany@`, which our `{equation*}` never
    sets: `\begin{split}` there errs "won't work here" (0705.0395, 4 Errors; pdflatex no split error); 2
  - SPANREVERT — [alignment] a math-array cell's `tex=` after `\sp@n`/`\psspan` shows `\lx@intercol` and an unbalanced
    `\hbox{` (its `}` comes after `\end{array}`), 2503.06763; 1
  - LTERRSEV-AA — [binding] (LTERRSEV, DG 2026-12-02) longtable's `\LT@err` stays an Info (OD #1197) until no paper gets
    a false Error. aa.cls's wrappers (#1130) and aalongtable.sty are done (AALONGEXT: a file that loads the file it
    declares is that file's extension, read raw, OD #731 rules 0 and 12). Left, LTCHECKFREE: a paper's own longtable
    copy without the column check, declared longtable, still meets the binding's check, so the Error gives a false Error
    there (astro-ph0411798's mytable.sty, longtable v4.10 with `\if@twocolumn\LT@err` commented out; pdflatex 0; REDs
    `own_copy/longtable_copy_without_the_check_red.tex`, `longtable_shipped_without_the_check_red.tex`). The fix would
    let such a copy keep its own `\longtable` (OD #731 rule 1): a design call for DG. Then raise `\LT@err` as
    longtable.sty:47 does, after an A/B with 0 false Errors; 2
  - PXDIMEN — [expansion] (D4 FRACTION) `\pdfpxdimen` reads 0.0pt where pdfTeX gives 1.00375pt (1 bp), and our `px` is a
    fixed 1 bp where pdfTeX reads it from the register: `\pdfpxdimen=2pt \dimen0=1px` gives 2.0pt in pdfTeX, 1.00374pt
    here. The engine's output `pxValue` (pgf, xy, pstricks, picture) converts at DPI 100. Target: the register set at 1
    bp and `px` read from it; output px at 96 per inch, as OD #1189's hints; 3
  - ICMLTITLEAFTERMAKE — [frontmatter] an `\icmltitle` that runs after `\maketitle` (whose cleanup lets `\title` to
    `\relax`, sect05.rs:1714) lands as a plain paragraph, not a heading; pdflatex prints both title blocks with 0
    errors. The binding should also emit the heading once `\title` is no longer the kernel's. No witness (none of the
    138 A/B papers has this order); probe `scratch_revICMLAPPTITLE/e/`; 1
  - SECTMINIPAGE — [digestion] a `\section*` in a `minipage` begun in vertical mode becomes `<section
    class="ltx_minipage">` and swallows the text after it (no ICML needed; base the same). Probe `scratch_ICMLAPPTITLE/`
    k02; 1
  - IJCAINATBIBRESET (RED) — [binding] natbib's `\reset@natbib@cites` re-installs its `\citename` at every `\bibitem`
    while ijcai borrows natbib, so a document's own `\citename` inside a bibliography entry errs (2 errors; pdflatex 0).
    Repro `package-bindings/ijcai_document_citename_inside_a_bibitem.tex`; theapa_sty.rs:100-104 has the same family
    (1708.02153); aclap, colacl and fullname borrow natbib the same way (ACLAP); 1
  - NOSKIPRESET — [binding] (LTCHECKFREE; DG 2026-12-04 interim, normal ranking) clear `\if@noskipsec` at
    `\begin{document}` (latex.ltx:9509), add fancyvrb's vertical-mode `\par` (fancyvrb.sty:646), restore
    longtable.sty:93 in the binding's `\longtable` and remove OD #1202's stock keep; witnesses
    `paragraph-mode/noskipsec_reset_by_document_red.tex`, a changed copy keeping the :93 line (empty paragraph before
    each table); 3
  - TEXTSYMSHAPE-DUPWARN — [diagnostics] a text symbol in math inside a section title or a caption (`\section{A $\o$}`)
    now warns "invalid in math mode" twice: `\@inmathwarn` fires on both digestions (the title and its TOC copy), where
    pdflatex warns once unless it typesets a `\tableofcontents`/`\listoffigures`; in `align*` pdflatex warns twice and
    we warn once. The XML is unchanged. Probes `scratch_revTEXTSYMSHAPE/`. The same for any Error or Warning raised in a
    section title, caption or counter label (`\thefootnote`, an enumitem label), raised again by each copy digested
    (TITLEDIAGDUP), and arabtex's utf8 transliteration Warning (ARABTEXWARNDUP); 1
  - ALIGNAXISFONT — [alignment] a middle-aligned tabular's axis comes from the font current at its first measurement
    (`normalize.rs:1043-1061`, as Perl `Alignment.pm:632-636`), not the tabular's own font as in TeX:
    `\resizebox{6cm}{!}{{\footnotesize\T}}` gives ht/dp 86.7/60.8pt against TeX's 84.1/63.4 (so a stated height scales
    wrong); also `\begin{small}\T\end{small}` inside `\resizebox`, a size switch after the tabular,
    `\sbox\B{\footnotesize\T}` (16.75/11.75 against 16.25/12.25), `\makebox[\width]`, `\raisebox{-.5\height}`,
    adjustbox; Perl shares it. Fix: record `axis_font_size` in `Alignment::new` (OD + KPE); 2
  - FAICONMATH — [post] (FAICONS review S1) a FontAwesome icon in math loses its `role`/`aria-label` on the MathML
    `<mtext>`, and an icon in bare math is italic where pdflatex prints it upright (1801.09225; `$a\faCheck b$`); 1
  - JAUMSEMAILCONTACT — [frontmatter] a jaums-type class's `\email` and `\url` append to its end-of-paper store
    (`\addresses`, jaums.cls:493-494), so they print in the class's end tabular and are no creator's contacts, where
    Perl/OmniBus makes `\email` a contact. Input: `\documentclass{jaums}` (or the stand-in in
    `sectioning-frontmatter/raw_class_address_opening_a_store_is_a_contact_the_store_kept.tex`), `\author{Ann
    Able}\address{Univ A\\ Graz}\email{ann@a.org}\author{Bob Baker}\address{Univ B, Wien}`
    `\email{bob@b.org}\url{http://b.org/}`; witnesses 0708.3763, 2012.08010, 1107.1010; 2
  - ORCIDRAWHREF — [binding] an ORCID link's `href` and `title` hold raw TeX: MRM's
    `\author[1]{…}{\orcid{0000-0002-9384-8056}}` (2506.14995, MRM-AMA.tex:18) gives
    `href="https://orcid.org/\lx@orcidlink{0000-0002-9384-8056}{\lx@orcidlogo}"` and `title="ORCID \lx@orcidlink{…}"`; a
    plain `\orcidlink{…}` in `\author` is clean; 1
  - SELINPUT — [binding] selinput.sty:52-101 tests encodings through inputenc's byte machinery and errs once (88 papers,
    run 423; text right for UTF-8 sources; pdflatex 0 `!`). Fix (RAWBIND2 part 2): a binding picking the encoding
    natively from the mapping's bytes. Witnesses 1901.03618, 1901.08989, 1903.09609; 3
  - SINGLEERR423 — [diagnostics] run 423's single-Error clusters not yet classified (papers; live witnesses):
    `\twocolumn@sw` under revtex4 (60; 1405.6823, 2006.13061), `\lst@InstallKeywords` (50; 1610.06067, 2303.00793,
    2507.21685), `\cellcolor` under acmart (69; 1804.08822, 2306.02270), `\geometry` under cas-dc and mnras (50;
    1506.09024 mnras, 2505.15825 cas-dc), `\xspace` (70; 1805.00329, 2406.03148) and `\sep` (68;
    cond-mat0201344, 1407.2277; 2603.20409 now clean) under revtex4-1, `<ltx:rule>` in `<ltx:listing>` (about 60),
    substitutefont.sty absent from TL (60); classify each against pdflatex; 3
  - NOTEX-L3BACKEND-ERA — [io] the backend-load gate (`latex_constructs/sect02.rs`) knows only the file names expl3 has
    used since 2020-09 (`l3backend-pdftex.def`, `l3backend-dvips.def`); on an older tree (TL 2019, Ubuntu 20.04's) PDF
    mode loaded `l3backend-pdfmode.def`, so the gate would skip a load the tree can serve and expl3 colour/PDF code
    would err. Fix: gate on a tree being present at all (`find_file("expl3-code.tex")`, as `expl3_layer()` checks), or
    also accept `l3backend-pdfmode.def`. Suspected, no pre-2020-09 tree on this host; CI's oldest (TL 2021) and the
    embedded dump window postdate it; 1
  - LSTTITLECAPTION — [binding] a listing with both `title={T}` and `caption=…` loses "T"; pdflatex prints it over the
    listing and puts the caption only in the list of listings (r0 and r1 the same); 1
  - NTHMSTAREND — [binding] ntheorem's `lem*` shares `\endlem` (ntheorem.sty:762-763), so a later `\apptocmd{\endlem}{
    EW}` shows in `lem*` too (pdflatex "Star. EW"); ours drops EW, `lem*` having its own end; base the same; 1
  - ACKFLOAT — [digestion] a `{figure}`/`{table}` inside an acknowledgements environment closes the element (the
    float's closing `float_to_element`, sect09.rs, meets an auto-closing element), where pdflatex floats it and runs
    the ack on; the text after it leaves the acknowledgements, the end now warns (OD #1275). Option: a non-closing
    float out of any auto-closing frontmatter container, as from `ltx:abstract`. Witness 1904.01687 (two
    `{marginfigure}`s in acmart `{acks}`) (float placement); 1
  - AMSTHMEMBEDAFTERCELL — [alignment] a cell's `\aftergroup` material is set before the alignment, not at the end of
    its cell, and is digested before the cell frame's `unsave`, so cell-local font and colour leak onto it (and onto the
    whole table): `\bfseries a\aftergroup\x & b\aftergroup\y & c` gives pdflatex "aX bY c" (X in CMR10), ours X bold and
    a Y box before the tabular, the tabular wrapped in bold (base the same; Perl puts X at the start of the next cell);
    tex.web §282 runs the tokens after `unsave`. Witness math0511271 (amsthm's `\qedhere` square in `align*` rows lands
    before the display); the lefteqn repro reads `z * Array`. Fix: digest the list at the column end after the cell
    frame's `unsave`; the guards pinning today's ids (`box_rule_after_a_cell`, `lefteqn_after_an_array_cell`, the
    qedhere guard) move with it; batch 54's in-cell reading is then a Perl divergence to record. RED
    `kernel-alignment/aftergroup_material_ends_its_cell_red.tex`; 3
  - CAPTWOINBOX — [digestion] two captions in one boxed minipage or cell minipage become one float holding both
    labels: repros captions-floats/two_captions_and_a_noindent_note_in_an_hbox_minipage (pdflatex "See Tables 1 and
    2", both in the list of tables; the twin without `\noindent`: "See Tables 2 and 2", one entry) and
    two_captions_and_a_noindent_note_in_a_tabular_cell_minipage (the Panel route: one figure panel `S0.F2` holding both
    captions and both labels). The `\noindent` shapes keep Perl's Errors (the last unwrap declines a box with two
    numbered captions; guard
    `perfect_kernel_batchcapinblock::two_captions_and_a_noindent_note_in_an_hbox_minipage`); the twins are silent.
    Fix: split the box's content at each caption into its own float or panel; 3
  - EQALIGNTWOREFS — [binding] equations.sty's `{eqaligntwo}` (raw `\halign` in one equation) puts every row's
    `\label` on that equation with no number: `\ref` prints nothing where pdflatex prints "1, 2"; the EQALIGNNO
    eqnarray build over four columns is the likely fix (binding numbering); 1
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
  - IFSTUBTEXTFONT — [expansion] a closer from the surrounding command's own code closes the name: `\textit{\ifB
    italic words}` (latex.ltx `#1\check@icr\expandafter\egroup\fi`) skips the argument's words and the `\egroup`, and
    the font runs on (review probe q9wrap.tex: P2 and P6, `\textit` and `\textsc`, lose their words); only TeX's
    reading of the name fixes it; 2
  - IFSKIPOUTER — [expansion] an `\outer` macro in skipped text ends TeX's skip with "Incomplete \iffalse" and a
    frozen `\fi` (tex.web §336 `check_outer_validity`), and the macro is read again; ours and Perl pass it and skip on
    (`\outer\def\outerx{O}` … `Start \iffalse a \outerx b \fi c.`: pdflatex "Start Ob c." with 2 `!`, ours
    "Start c." with no Error); synthetic; 1
  - AIPPROCIFTHEN — [binding] aipproc's binding, as Perl's, loads no ifthen: hep-ex0402009 typesets both
    `\ifthenelse` branches, 52 "Attempt to end mode math" Errors from the unused branch's `$\rho\$` typo
    (beauty_vub_proceedings.tex:737). The class is not in TL 2025; 1
  - IFSTUBPSTPOLAR — [binding] pst-plot's `\ifPst@polarplot` (pst-plot.tex:935
    `\define@boolkey[psset]{pst-plot}[Pst@]{polarplot}`) is undefined under our pstricks binding: 1 Error, first met
    in an `\edef` whose text closes it, so the false branch is read (1809.02037, 2309.05048: 1 Error each); 1
  - VERSIONEDLOCALSTY — [binding] the versioned-package fallback reads TL's mathtools for a paper's own
    mymathtools.sty (2207.12807: `\DeclareTermOperator`'s `\ifteTm` undefined), not the paper's file; 1
  - GEOMETRYINTERNALS — [binding] our geometry binding lacks `\ifGm@includemp`, `\ifGm@includehead`,
    `\ifGm@includefoot`, `\ifGm@layout`, `\ifGm@pass` and `\Gm@initnewgm`, which tudscrbook.cls patches
    (2105.10246: 6 undefined names of its 9 Errors; the binding defines `\ifGm@lset`… `\ifGm@thset`, Perl's none); 1
  - LTCAPMID — [binding] (issue 1250; LTCAPORDER folded in) a body `\caption` written between body rows is set at the
    tabular's nearer edge (the shown head's rows and the body rows before it against the body rows after it and the
    shown foot's, a tie at the top), where pdflatex prints it between those rows (LTCAPORDER's `A & B\\
    \endfirsthead 1 & 2\\ \caption{Body cap}\\ 3 & 4\\`: ours after the tabular, one row off; Perl `HEAD_CAPTIONS ||
    CAPTIONS`, longtable.sty.ltxml:51; ours `longtable_sty.rs` after_digest); a caption cannot sit in a tabular row
    (OD #1187, #1268); no words lost. A row that shows ink but no text (only a `\rule`, `\mbox{}` or an empty
    `\parbox`) is not counted, so such a caption can land one row off too; 1
  - LTLEADHEAD — [binding] (issue 1250) a body caption written right after a head group, captioned or not (`A & B\\
    \endhead \caption{First row}\\ 1 & 2\\`; `\caption{H}\\ A & B\\ \endhead \caption*{note}\\ 1 & 2\\`), is set
    before the tabular, above the head row A B, where pdflatex prints it between the head and the body; no words
    lost; 1
  - SUBPREAMBLEGLOBAL — [binding] (issue 1251) under `\usepackage[subpreambles|sort|print]{standalone}` pdflatex
    gobbles a sub-file's preamble, writes it to `\jobname.sta` and on the next run executes it in the parent's
    `\AtBeginDocument`, globally (standalone.sty:558-574): a sub-file's `\standalonetrue` flips the parent's
    `\ifstandalone`, two sub-files' same-named `\newcommand`s clash; `print` also drops the sub-file's body
    (:669-675). Ours runs each preamble in place, scoped to the sub-file (DG 2026-12-09), and keeps the body; guards
    `perfect_kernel_batchissue1251` (its `[subpreambles]`/`[sort]` rows) and the #311 guards. The shape a user meets:
    a parent that uses, after the `\input`, a macro only the sub-file's preamble defines — pdflatex (two runs) 0 `!`,
    ours 1 Error `undefined`; 1
  - SUBFILESPREAMBLE — [binding] subfiles.sty:92 (`\long\def\documentclass##1\begin##2`) skips a sub-file's preamble;
    ours runs it (`subfiles_sty.rs:16-28`), the leniency the issue 1251 fix removed for standalone. Needs a census of
    subfiles users before a fix; 1
  - INITSUPPRESS — [diagnostics] without `LATEXML_INIT_DEBUG`, `--init` suppresses the undefined/unexpected Error
    classes (`ini_tex.rs` sets `SUPPRESS_UNDEFINED/UNEXPECTED_ERRORS`), so a user `--init` of a broken file exits 0
    and dumps the bad name (`\def\kept{yes}\undefinedzz`: exit 0, E=0, `\undefinedzz` in the dump; with the flag exit
    1, E=1; pdftex -ini "! Undefined control sequence", rc 1), and the new Errors-exit-1 rule depends on the flag for
    these two classes. Decide whether the exit code counts the suppressed classes or the CLI says they are hidden. The
    release and auto-build paths count everything (init); 1
  - AUTOBUILDSTDERR — [diagnostics] a runtime format auto-build that fails prints its 101 `Error:` lines and the
    `Fatal:TooManyErrors` line on the conversion's stderr next to "Conversion complete", so a reader grepping stderr
    takes a successful conversion for a failed one (base printed 533,271 Errors there). Prefix or fold the build's
    messages, keeping each counted (init); 1
  - SVJOURCLOMORE — [binding] svjour journal options no binding answers keep the class's Error and `\stop`:
    `invmat` (math0503642, math0611089), `manmat` (0807.0619); unseen in the error population: `epjST`, `epj-spec`,
    `epjCONF`, `webconf`, `epj-ND`, `jog`, `arma`; 3
  - SVJOURCLO3 — [binding] a paper's svjour3.cls copy with `[global]`, `[epj]` or `[cmp]` and no
    `svglobal.clo`/`svepj.clo`/`svcmp.clo` finds the binding, so it skips its own `svglov3.clo` fallback
    (svjour3.cls:118-131), which TeX reads (1406.4364; minimal: a svjour3.cls copy with `[global]` or `[epj]` and
    svglov3.clo beside it, Warning 1 → 0); 2
  - ACKPARBREAK — [digestion] paragraph breaks inside an acknowledgements environment run together (`Text
    one.\n\nText two.` gives "Text one.\nText two."; Perl too; pdflatex separate paragraphs); the frontmatter-item
    path gets `<break/>` for the same input (#766), the environment path nothing. Make them `<break/>` as in #766,
    keeping `p` out (acknowledgements). The default path of acmart `{acks}` and revtex4-2 `{acknowledgments}`
    (review probes: E=0, pdflatex two paragraphs, 0 `!`); 3
  - PAPERTEXTWIDTH — [binding] `\textwidth` from the paper: geometry's and layaureo's (pdflatex 420pt, ours 390pt on
    `[a4paper,12pt]` + layaureo), extarticle 14pt (430pt, ours 345pt), amsart (360pt, ours 345pt), IEEEtran (516pt,
    ours 345pt), revtex4-2 (510pt, ours 345pt); the last three with no option (`\the\textwidth` in an empty
    document, pdflatex 0 `!`). Mechanism: class/package page geometry; 2
  - PAGEREFREFNUM — [xref] (issue 1253) `\pageref` prints the target's refnum, not its page: `\begin{equation} a
    \tag{$\ast$}\label{e} \end{equation} \pageref{e}` gives "∗" (the base and Perl "∗ ‣ 1"; the core writes the same
    `<ref labelref>` as `\ref`); pdflatex prints the page, "1". Pre-existing; every `\pageref` takes this path; 1
  - SCRIPTARRAYFF — [post] (issue 1254) Firefox keeps its default 1ex row spacing between the rows of a scriptstyle
    array (OD #1041 writes no `rowspacing`): a `smallmatrix`'s rows stand 1.56 em apart (Playwright Firefox 1532;
    pdflatex 0.64 em, Chrome 0.63 em), a `\substack`'s 0.79 em (pdflatex 0.62 em). Options: `rowspacing="0pt"` on
    `ltx_scriptstyle_array` tables only (measured: the smallmatrix 1.13 em, the `\substack` unchanged; the rest is
    its cells' full-size line), or accept. Also in Firefox under LaTeXML.css, a smallmatrix whose cell is taller than
    a line (`\frac`, a nested table) stands about 1.1 px taller than before issue 1254 (`line-height:1` on a row
    taller than its strut); layout only; 1
  - LTCAPGAP — [post] (issue 1250) no space between a table and a caption under it: the bundled CSS gives
    `.ltx_table` and `.ltx_figure` the same rules (ltx-book.css:47-48, :54-57, likewise ltx-article.css and
    ltx-report.css; LaTeXML.css none) and no `.ltx_caption` margin in either, so a figure has no caption gap of its
    own to copy. Fix: a top margin on the caption after the table's content, a bare `.ltx_tabular` or the
    inline-block wrapping it (2008.12009), and its ar5iv-css mirror; measure with `kit/css_measure.mjs`; 1
  - STANDALONENOBEGINEOF — [binding] (issue 1251) a standalone sub-file with no `\begin{document}` leaves the sub-file
    bracket open (`standalone_sty.rs` ~183-190, the end-of-file branch): its `\Let` of `\end{document}` to
    `\@standalone@end@input` stays, so the parent's `\end{document}` never runs `\enddocument` and its
    `\AtEndDocument` output (endfloat's deferred figures alike) is lost. Parent `\AtEndDocument{ENDHOOK}`,
    `\input` of `\documentclass{article}\usepackage{xspace}Sub text.`: pdflatex 1 `!` and ENDHOOK printed; ours 1
    Error and no ENDHOOK (base 0 Errors, also no ENDHOOK). Pre-existing; fix: close the bracket on that path; 1
  - NOALIGNSPACE — [alignment] `\noalign{\vspace{…}}` between rows: in a math `{array}` it becomes an empty `XMRow`
    (`\[\begin{array}{cc} x & y \\ \noalign{\vspace{\fill}} z & w\end{array}\]` reads
    `text="Array[[x, y], [], [z, w]]"`, its `tex=` reverting the space to `\vskip 0.0pt plus 1.0fill\cr`); in a text
    tabular the space is dropped, where `\\[2pt]` becomes `cssstyle="padding-bottom: 2.0pt"` on the cells above.
    pdflatex 0 `!`, space only. tabularht's `\interrowspace` is one; unmeasured; 1
  - EQNOPTARG — [binding] equations.sty's `\begin{equation}[$G$]` (header item 8): 2 Errors, "[G]" kept in the
    formula; pdflatex errs too in a 2025 compat run, no oracle (binding argument reading); unmeasured; 1
  - YESNUMLABEL — [xref] (pre-existing; now also `{eqalignno*}`) `\yesnumber[x]\label{k}` makes `\ref{k}` print `x`,
    where equations.sty's `\@yesnumber` sets `\theequation` only inside `\make@eqnnum` and `\@currentlabel` keeps the
    counter: `\begin{eqnarray*} a&=&b\\ c&=&d \yesnumber[**]\label{s}\\ e&=&f \yesnumber\label{t}\end{eqnarray*}`
    `\ref{s}, \ref{t}`: pdflatex "1, 1", ours "**, 1" (`\lx@equation@settag` hands the label the hard tag);
    unmeasured; 1
  - SHOWNREFNUM — [xref] (issue 1253) a `\ref` to a target that steps no counter prints its shown tag and its parent's
    number: an itemize item ("• ‣ 1"), an `\item[+]` or `\item[$\ast$]` in any list ("+ ‣ 1"); pdflatex prints
    `\@currentlabel`, the enclosing number alone ("1"). Same in Perl. Scan marks the entry `refnum:shown` (OD #1267);
    options: print the parent's content alone (faithful; `\item[(a)]\label` then prints "1" where ours and Perl print
    "(a)"), or keep. enumitem's itemize labels (`[label=$\diamond$]`, `itemize*`, `\setlist[itemize]`, a
    `\newlist{…}{itemize}`) alike ("⋄ ‣ 1"). Repro row F of `cross-references/symbol_reference_prints_its_tag_alone`,
    `cross-references/itemize_label_reference_keeps_the_enclosing_number`; unmeasured; 1
  - TAGEMPTYREFNUM — [xref] (issue 1253) `\tag{}` emits no `role="refnum"` tag, so `\ref` prints the shown "()" and
    the parent's number ("() ‣ 1", `\eqref` "(() ‣ 1)"); pdflatex "" and "()". Same in Perl; unmeasured; 1
  - TAGRULEREF — [xref] (issue 1253) `\tag{\rule{1ex}{1ex}}`: Scan stores a tag whose markup has no text as empty text
    (scan.rs `has_markup`; Perl keeps the node, Scan.pm:269), so `\ref` prints the parent's "1"; pdflatex prints the
    rule; unmeasured; 1
  - NAVREFTEXT — [xref] (issue 1253) a split page's next/previous link to a section whose title has no letter or
    digit prints the title alone ("†"), where the base and Perl print "† ‣ 2 +"; the tooltip "In 2 +" keeps the
    context (OD #1267). No TeX counterpart; keep, or restore the parent context for `rel` links only. Repro
    `cross-references/symbol_title_in_the_contents_and_navigation`; unmeasured; 1
  - LISTCTRSYMREF — [xref] (issue 1253) a `\list` with `\usecounter` steps its counter, but Scan's itemize rule (OD
    #1267) cannot see it: `\newcounter{foo}\renewcommand\thefoo{\fnsymbol{foo}}`, then
    `\begin{list}{\thefoo}{\usecounter{foo}}\item a\label{l}` and `\ref{l}` print "* ‣ 1" (base and Perl the same);
    pdflatex prints "∗". The fix needs an engine-side marker of the counter `RefStepItemCounter` stepped;
    unmeasured; 1
  - NESTACCENTGUARD — [digestion] OD #1277 (DG's ruling: a nested text accent stacks both marks on the letter) has no
    guard, so a TeX-faithful change to `apply_accent` (tex_character.rs) setting the outer mark beside the letter would
    pass every test. Add one: `\~{\^{o}}` → U+1ED7, `\'{\=x}` → x carrying both U+0301 and U+0304 (their order is
    NESTACCENTINNER's RED row), and no standalone U+00B4 or U+02DC; 1
  - BOXEDEPSNEGTRIM — [post] a negative graphicx trim with `width` or `height` is clamped to the image's edge, not
    padded with blank as pdfTeX does, and the cropped image is stretched to the size, so its ink is larger than the
    PDF's: `\includegraphics[trim=-66bp 0 76bp 0,width=100pt]{f.eps}` (BoundingBox 0 0 200 100) shows the ink at
    0.80 where pdflatex has 0.524 (util/image.rs `graphicx_crop_rect`). For boxedeps's own shape (a slide or a written
    negative trim on the forced axis) the binding keeps the ink at TeX's scale since BOXEDEPS r2 (clamped trim +
    `scale=` from the bounding box), but the forced box loses its blank margin until post pads a negative trim (a
    100pt forced width shows a 65pt image); reach unmeasured; 3
  - BOXEDEPSSPECIAL — [binding] the epsf/OzTeX driver special `\special{PSfile=f.eps llx=0 lly=0 urx=200 ury=100
    rwi=900}` (boxedeps.tex:879-899 `\SetepsfEPSFSpecial`, also `\SetOzTeXEPSFSpecial`, `\SetDirectTeXEPSFSpecial`,
    `\SetCMacTeXEPSFSpecial`) makes no graphic, only `Info:ignored:special`: a copy of boxedeps.tex the binding does
    not answer (inlined in a preamble, or `\input` under another name) loses its figures in silence. The named routes
    are the binding's since BOXEDEPS (math0408078's copy beside cond-mat0001390 and hep-ph0401210: 0 graphics before).
    Fix shape: the `PSfile=` special read as `psfile=` already is (a graphic, `rwi`/`rhi` its size in tenths of bp); 1
  - INPUTRELAX — [expansion] an `\input` met while scanning `\input`'s file name is expanded, where TeX inserts
    `\relax` and ends the name (tex.web:7807-7809 `name_in_progress` → `insert_relax`): `X \input a.tex\input b.tex Y`
    (pdflatex 0 `!`, "X AAA BBB Y") gives 1 Error `missing_file:a.texBBB` and "X Y"; Perl the same (KNOWN_PERL_ERRORS
    #1428). Witness cs0603122 (`\input boxedeps.tex\input epsf.tex`): on BOXEDEPS 1 Error, from
    `\SetRokickiEPSFSpecial` expanded during the name scan before boxedeps is loaded, and its 3 graphics kept; reach
    not measured; 3
  - DOCSTYLEOPTS — [binding] `\documentstyle[pkg]{<binding>}` drops its options when the class binding does not call
    `ProcessOptions` (46 bindings call `LoadClass!("OmniBus")` without it): `\documentstyle[psfig]{sagej}` +
    `\psfig{file=x.ps}` gives "\psfig undefined", where LaTeX 2.09 compatibility loads psfig.sty (Perl
    latex_constructs.pool.ltxml:94-153 `\compat@loadpackages` loads only the options the class left unused). Fix: one
    kernel rule, a class binding that processes no options leaves them all unused (kapproc's binding calls
    `ProcessOptions!()` itself, astro-ph0306553). Reach not measured; 3
  - AMSTHMCOPYSTYLE — [binding] a raw class that inlines amsthm (OD #1279) keeps the copy's `\theoremstyle`
    (amsthm.sty:59, a `\newcommand` over the `\theoremstyle` autoload trigger, which `is_definable_latex` admits while
    its `:autoload` flag is set, even after amsthm loaded) and `\th@definition`/`\th@remark`, so
    `\theoremstyle{definition}` leaves the binding's theorems with plain style: a definition's body italic where
    pdflatex and Perl set it upright (math0612455 "Definition 2.1"); typography only (charter §5); the stale trigger is
    general: after `\usepackage{amsthm}` a class or the document's `\newcommand{\theoremstyle}` replaces the binding's
    where Perl's `isDefinableLaTeX` ignores it (`\usepackage{amsfonts}\newcommand{\mathbb}[1]{BB#1}` then `$\mathbb{R}$`
    gives BBR with 0 Errors, where LaTeX errs "already defined" and keeps its own); fix: `tex::unfired_autoload_package`
    in `is_definable_latex`; repro `class-bindings/amsthm_inlined/copy_newtheorem_forms.tex`; symptom: the copy's
    `\theoremstyle` stores its style name, which `frontmatter:unclaimed_store` reports as a lost word (2101.04481,
    fcaa-var.cls: "not in the output: defi"; `\newtheoremstyle{defi}…\theoremstyle{defi}\maketitle` after a class
    carrying amsthm's code warns on the previous main too; one more Warning in 18 of the 96 extra-class A/B papers); 2
  - GINCOLLIDE — [binding] the boxedeps binding loads graphicx, which boxedeps.tex does not, so a paper's own
    `\newcommand{\includegraphics}[1]{[#1]}` after `\input boxedeps` is passed over in silence and the figure is
    graphicx's (pdflatex 0 `!`, "[X2.eps]"). Synthetic; no popBOXEDEPS paper redefines a graphicx name; 1
  - IMGCASE — [post] two figures whose names differ only by case (`X.eps`, `x.eps`) collide on a case-insensitive file
    system, for any graphicx figure (BOXEDEPS r0 review; not reproduced on this host's case-sensitive file system); 1
  - TCISBCR — [alignment] `\\[dim]` and `\vspace` inside `\Sb … \endSb` (the shared `amstex::define_multilimits`, amstex
    too): `$\sum\Sb i \\[2pt] j \endSb w$` / `$\sum\Sb i \\ \vspace{3pt} j \endSb v$` — TeX's `\Let@` makes `\\` a
    `\cr`, so "[2pt]" is typeset at row 2's start and `\vspace` is a 3pt `\noalign` (0 `!`); ours takes "[2pt]" as row
    spacing (the text lost) and makes `\vspace` an empty row, `Array[[i], [], [j]]`; synthetic only; 1
  - ATOPHMODE — [digestion] a generalized fraction in horizontal mode (`Text {a \atop b} here.`; siblings `\over`,
    `\above`, `\…withdelims`, `\choose`, the `\lx@generalized@over` path) opens math silently and swallows the rest of
    the paragraph into a Math (`tex="a \atop bhere."`), 0 Errors, where pdflatex gives 3 "Missing $ inserted";
    pre-existing; a kernel construct, reach not measured; 3
  - IJCAIBLANKCITE — [binding] IJCAI's blank `\cite{ }` (pdflatex with ijcai20.sty "[?]" and a Warning; `\cite{}` "[]",
    none) prints nothing and does not warn; synthetic silent loss; 1
  - BEGINONLYENV — [binding] an environment a binding defines only as `\begin{name}` (about 50: `lstlisting`, `minted`,
    `forest`, `dmath`, `NoHyper` …), or whose `\name` form does not open the frame `\end{name}` closes, is invisible to
    a copy of latex.ltx's `\begin` (`\@ifundefined{#1}…\csname #1\endcsname`): a preamble's own copy,
    `\protected\def\begin#1{\@ifundefined{#1}{…}{…\csname #1\endcsname}…\begingroup\let\end\a@l@end…}`, then
    `\begin{figure}\caption{A caption.}\end{figure}` gives 1 Error "Can't close environment figure" and 1 Warning
    (pdflatex 0 `!`; the same with `\let\a@l@end\end` and no arabtex). arabtex's own copy (alatex.sty:113-120) is
    answered by its binding since ARABTEXBEGIN. Witness 2510.12845 (295 errors, its preamble patches `\begin` for
    arabtex; unchanged by ARABTEXBEGIN); reach not measured; 3
  - DOCSTYLEOPTSILENT — [diagnostics] a `\documentstyle` option that is neither the class's nor a file the tree or the
    paper has (a missing `.sty`) logs only `Info:unexpected:<option>` "Unexpected option '<option>' passed via
    \documentstyle" (latex_constructs/sect01.rs:606, as Perl's `\compat@loadpackages`, latex_constructs.pool.ltxml),
    where TeX errs: latex209.def:125 `\RequirePackage\@unusedoptionlist` gives "File `epsbox.sty' not found" (pdflatex 3
    `!` on `\documentstyle[epsbox,12pt]{article}` without the file). So a 2.09 paper's missing style is in no
    `missing_file` report: four of the five EPSBOX witnesses (cond-mat0409673, cond-mat9906231, cond-mat9807340,
    astro-ph0001273) logged none before the binding. Options: a `Warning:missing_file` as a missing `\usepackage` gets
    (recommended: the paper converts on); keep the Info. Reach: every 2.09 paper naming an unbound, unshipped style; 1
  - DSOWNADDRESS — [frontmatter] a `\documentstyle` paper that defines its own `\address`
    (`\def\address#1{\begin{center}{\it #1}\end{center}}`) gets its affiliation as an unowned centred italic block
    outside `<creator>` once its options are all bound: before EPSBOX the unbound `epsbox` option loaded OmniBus
    provide-only (`\compat@loadpackages`, latex_constructs/sect01.rs:617-624; Perl loads it whole,
    latex_constructs.pool.ltxml:148-151), whose locked `\address` ignored the paper's macro and made a `<contact
    role="address">`. The text is kept word for word (markup only, SYNC_STATUS.md:105). gr-qc9912103, gr-qc9912121 (A/B
    EPSBOXr0, 2 of 183 changed papers); fix shape: the frontmatter engine reads a paper-defined `\address` after a
    recognised `\author` as an address. Reach not measured; 3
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
  - KAPAFFILBRACKET — [binding] under kapproc, OmniBus's `\affil{[1] Univ X\\ [2] Univ Y}` reads `[2]` as `\\`'s
    optional skip ("Illegal unit of measure") and drops it, where kapproc.cls:933 `\let\\ \chapskip` prints "[2] Univ Y"
    (pdflatex 0 `!`). A lost word, synthetic-only; 1
  - WINSRCDIRSEP — [io] on Windows an `\includegraphics` raster's "too small image resolution ignored" Warning spells
    its path with `\` and the long name (`C:\Users\runneradmin\…\a.png`), a `\pdfximage` one with `/`
    (`C:/Users/…/x.png`): `SOURCEDIRECTORY` is `pathname::canonicalize(request).parent()` without
    `pathname::canonical` (core_interface.rs:1231-1242, :1287), and image.rs:1557 `resolve_candidate` joins with
    `PathBuf::join`, not `pathname::concat` (pathname.rs:787). Only the message's spelling differs (sizes and the
    once-per-file key agree); the PATHAPI rule is `/` at the string layer. Fix shape: `canonical` the source directory
    and `concat` the candidate, checking Linux `./` paths (the `Gin_image_read:` key) stay byte-identical. CI Windows
    log 2026-12-10, perfect_kernel_batchimgonedpi; 1
  - ENDDOCOPENENV — [diagnostics] (moved from LONG_TAIL.md's notes) an environment open at `\end{document}` is a Warning
    ("Attempt to end document with open groups, environments or conditionals", latex_constructs/sect02.rs:780, as Perl's
    latex_constructs.pool.ltxml:385) where LaTeX's `\@checkend` errs "\begin{picture} on input line 4 ended by
    \end{document}". With it a silent loss passes clean: a `\qbezier` missing its third pair whose picture ends by a
    macro, `\newcommand\ep{\end{picture}}` then `\ep\ B. (3,4) C.`, has TeX's unexpanded gap scan cross `\ep` (so does
    ours: OD #1285) and swallow "\ep\ B. "; pdflatex 3 `!`, ours 0 Errors and 1 Warning, "B." lost and "C." inside the
    picture (REV_QBEZIERSEP r1 c04). Any environment left open; through the gap scan it is QBEZENDEXP's regression
    (v0.8.1). Synthetic here; 2
  - ALGXBOXNUM — [binding] algorithmicx: a box after a `\State` (a minipage holding `\State`s) loses the printed line
    numbers 2:, 3: with 0 Errors: `open_algorithmicx_line` (algorithmicx_sty.rs:182) walks out through the box to the
    open line and inserts `<break/>` (repro scratch_rcLISTBLK/r/a2.tex; pdflatex prints them). A synthetic-only silent
    loss (no corpus witness: such papers raise no Error). The walk is deliberate for algpseudocodex's `\Statex`
    (`perfect_kernel_batch54::statex_continues_the_open_line_box`), so a fix keeps `\item[]` a break; a box before the
    first `\State` (r/a5.tex) errs in pdflatex too (`Missing number`, `\ALG@currentblock@1`); 5
  - FLOATINLINE — [digestion] run 423's `<ltx:float> isn't allowed in <ltx:inline-block>`: 3 of 3 sampled still err on
    the 2026-12-10 binary (1110.3898, 1202.1692, 1509.08764; ADV_NEXTBATCH16 §4); not probed against pdflatex, not
    rooted, the cluster not counted; 3
  - BEAMERONSLIDESPEC — [binding] `\onslide<3->` prints its specification as text ("¡3-¿ This imp…" in 1307.1503, 3
    times; `Z(\onslide<2->{OS} Y \onslide<3> W)` reads "Z(¡2-¿OS Y ¡3¿ W)"): the binding defines `\onslide` with no
    parameters (`def_macro_noop`), where beamerbaseoverlay.sty's `\onslide` reads an optional `*`/`+` and the
    `<overlay>`; pdflatex prints no spec. Fix shape: consume them as `\only` does, and drop the material its mode hides
    (BEAMERUNCOVERMODE); deferred with all beamer work until the slide-output stage (owner ruling 2026-12-10); 1
  - BEAMERONLYSPACE — [binding] `\only<beamer>{OB} X` reads "OBX": the `\only` binding's trailing `OptionalAngled`
    (the `\only{…}<spec>` form) skips the space while looking for a spec; pdflatex 0 `!` "OB X". `\alt` has the same
    tail, and ordinary overlays join too: `\only<2->{Aa} \only<-3>{Bb}` reads "AaBb", pdflatex "Aa Bb"; 1
  - VERBENVEOF — [binding] a listings or minted body whose end never comes reads silently to the end of the file: a
    `\newminted` environment wrapped without `\VerbatimEnvironment` (`\newminted{cpp}{}`,
    `\newenvironment{plain}{\begin{cppcode}}{\end{cppcode}}`, `\begin{plain}…\end{plain} Text.`) waits for a literal
    `\end{cppcode}`; pdflatex `[draft]`: Fatal "File ended while scanning use of \FancyVerbGetLine"; ours 0 Errors,
    "\end{plain}", "Text." and "\end{document}" as code lines (ENDDOCOPENENV hides it). Fix shape:
    `listings_read_raw_lines` raises an Error when the input ends before its end line. Synthetic; 2
  - MINTEDKEYSWARN — [binding] minted's own keys (`linenos`, `fontsize`, `bgcolor`, …) in `\begin{minted}[…]`, and
    since ENVTRK2 in a `\newminted{lang}{opts}`'s options and its `[opts]` and in `\inputminted[…]`/`\newmintedfile`,
    warn "Encountered unknown KeyVals key 'linenos' … not defined in 'LST'" once per key and document: the binding
    feeds them to `\lstset`. pdflatex: valid keys. Witnesses: 2103.00587, 2111.00655 (`linenos`). Fix shape: declare
    minted's keys (minted.sty's option list) as no-ops in the listings substrate; 1
  - INPUTMINTEDOPTS — [binding] `\inputminted[<opts>]{lexer}{file}` (and a `\newmintedfile` command's options) ignores
    its options: `\inputminted[firstline=2]{python}{f.py}` prints both lines of `def f(x):`/`return x`, pdflatex
    `[draft]` only "return x". Passing them to `\lstset` (as `\begin{minted}` does) works for listings keys, but
    tcolorbox's minted engine hands every listing `autogobble` and a `fontsize`, two unknown-key Warnings per document
    (MINTEDKEYSWARN). Fix shape: after MINTEDKEYSWARN, `minted_lst_keys(Some(&lang), opts)` in `\inputminted`; 1
  - NEWMINTOPTS — [binding] a `\newmint`/`\newmintinline` command ignores the definer's `{opts}` and reads a use's
    `[opts]` as the snippet's delimiter: `\newmint{python}{}` then `A \python[escapeinside=!!]|x = 1| B.` reads to the
    end of the file ("escapeinside=!!]|x = 1| B.\end{document}" as text); pdflatex `[draft]` "A x = 1 B."
    (minted.sty:1867- 1886, the use's `[opts]` read by `\FVExtraReadOArgBeforeVArg`). Fix shape: define the command
    with `[1][]` and pass `<opts>,<its own>` to `\lstinline`, as `\newmintedfile` now does. Synthetic; 1
  - MINTEDSHOWSPACESLEAK — [binding] a document's `\lstset{showspaces=true}` (or `showtabs`) reaches every minted
    listing: `a = "a b"` in `{minted}{python}` and `\mintinline{python}{"c d"}` print `a␣=␣"a␣b"` and `"c␣d"`, pdflatex
    `[draft]` plain spaces (only an `{lstlisting}` shows ␣); `MINTED_LST_RESET` resets `showstringspaces` but not
    `showspaces`/`showtabs`, minted's two visible-space keys (minted.sty:976-977, fvextra defaults false). Pre-existing.
    Fix shape: add `showspaces=false,showtabs=false` to the reset and make
    `minted_ignores_the_document_showstringspaces` use `\lstset{showspaces=true}`; 1
  - MINTINLINEOPTS — [binding] `\mint[<opts>]{lang}|…|` and `\mintinline[<opts>]{lang}{…}` drop their options
    (minted_sty.rs ~:267 and ~:283 `_opts`): `\mintinline[showspaces]{python}{"a b"}` prints `"a b"`, pdflatex `"a␣b"`
    (base printed `"a␣b"` only through listings' default string spaces). Fix shape: pass `minted_lst_keys(Some(&lang),
    opts)` into the `\lstinline[…]`; depends on MINTEDKEYSWARN (minted-only keys would warn); synthetic; 1
  - ARITHOVERFLOW — [digestion] `\multiply` and `\divide` never raise "Arithmetic overflow" and store the out-of-range
    value (tex_registers.rs:133-170; Perl-origin, TeX_Registers.pool.ltxml:111-125): `\A=10000pt \multiply\A 1024` gives
    10240000.0pt and an integer `\count255` 4000000000, which err only when scanned later ("Dimension too large");
    tex.web §1236/§1240 (`mult_and_add`, `x_over_n`) err "Arithmetic overflow" on an overflow or a division by 0 and
    leave the register unchanged. Repro scratch_rcQCIRCUIT/r3/m1.tex (pdflatex 3 × "Arithmetic overflow"). Fix: checked
    int, dimen and glue arithmetic, the Error, no `set_value`, still `after_assignment()`; a KNOWN_PERL_ERRORS entry.
    Cures no paper (TeX errs on them too); 1
---
  - SUBFILEINPREAMBLE — [binding] a `\subfile` in the main preamble whose subfile has its own `\begin{document}` …
    `\end{document}` (`\subfile{sections/a}` before `\begin{document}`; review q2) empties the document: ours
    `<document/>`, pdflatex "Main: XCMDTEXT." (subfiles.sty skips the subfile's preamble and its `\end{document}` is an
    `\endinput`). The fake `\begin{document}`/`\end{document}` are armed only at the main `\begin{document}`
    (`\lx@subfiles@setup`), so the subfile's run the real ones; same on main; 2

## Silent-loss inventory — blocks the 98 % claim (user 2026-10-18)

Moved 2026-11-09 (SYNC1b) to its own living worklist, [`perfect_kernel/SILENT_LOSS_INVENTORY.md`](perfect_kernel/SILENT_LOSS_INVENTORY.md): 226 rows, 220 of them open (the rest closed, accepted or no action), one `###` section per row. A "SYNC row" citation of an inventory row (the numbered items #5-#27, the frontmatter residuals, 108b, Z14, the int153a flip row, "Before the flip", "Open residuals lifted from landed rows") resolves there by the same title.

## Rust Error Fixes

Frozen 2026-12-04: no new entries (DG). A fix's record is its pull request and its changelog fragment.

Rust-only defects (a port that diverged from the Perl it translates, not a Perl-origin defect), each with its
KNOWN_PERL_ERRORS cross-reference when one applies. Perl-origin defects go to `parity/KNOWN_PERL_ERRORS.md`.

Each entry's body (defect, cause, fix, guards, witnesses) is verbatim in [`archive/SYNC_SESSIONS_2026-11.md`](archive/SYNC_SESSIONS_2026-11.md#moved-from-sync_status-by-the-2026-11-09-compaction-sync1) "From \"Rust Error Fixes\"". Titles here:

- **A lone `\vdots` keeps its size, so its alignment cell, row or column is no longer pruned as empty (issue 1146; Perl's `sizer`, `math_common.pool.ltxml:469-477`, was dropped in the port; its `enterHorizontal` is not taken, OD #1204; guards `perfect_kernel_batchissue1146::*`)**
- **A `\multicolumn` cell's group ends after its column's `<{…}` part, so collcell's `\collectcell` no longer takes the end marker into the user's command (R423FIX; array.sty:146-148; guard `perfect_kernel_batchr423fix::collcell_multicolumn_collects_to_endcollectcell`)**
- **The hyperref binding reads its own raw TeX under hyperref's `\Hy@SetCatcodes`, so a document's active `<`, `>` or `-` no longer breaks it (R423FIX; hyperref.sty:55-80; guard `perfect_kernel_batchr423fix::hyperref_code_reads_under_its_own_catcodes`)**
- **The theapa binding leaves `\citename`, `\citeauthoryear` and `\astroncite` to the document unless natbib was loaded first (R423FIX; guard `perfect_kernel_batchr423fix::theapa_leaves_citename_to_the_document`)**
- **A Rhai `fontTest` or math-ligature matcher that assigns no longer panics on a held state borrow (RHBOR; `apply_text_ligatures`/`apply_math_ligatures` copy the closures out first, Perl `Document.pm:1174-1183, 1225-1228`)**
- **A `filecontents` capture ends at `\end{<current environment>}` (formerly OD #227)**
- **`{filecontents}` ends at its `\end{…}` anywhere in a line, as LaTeX's does (formerly OD #572)**
- **nicematrix's `\Block{i-j}<tokens>{content}` sets the tokens before the content (Perl: no nicematrix binding) (formerly OD #787)**
- **OD #785's title-font half (a port bug; the OD entry keeps its pointer)**
- **OD #503's font half (a port bug)**
- **OD #468's `content=` half (a port bug)**
- **OD #136's `insert_pi` fix (a port bug)**
- **OD #145's mix-weight fix (a port bug; the entry's text is in `nicematrix_sty.rs`)**
- **OD #493's plain `\matrix` fix (a port bug; the entry's text is in `l_aa_cls.rs`)**
- **An `\xymatrix` cell opening with `\xy` lost the wrapper's conditional (82f)**
- **A display's `$$` deferred past an author's open group (82g)**
- **`\newcommand{\cs[n]}{…}` (82h)**
- **`\pdftexbanner` empty (82i)**
- **A package by its installed path missed its binding (82j)**
- **An xargs optional-argument command expanded outside typesetting (82c)**
- **A LaTeX picture inside PiCTeX kept PiCTeX's `\put` (82d)**
- **hyperref's autoref tag ran the document's `\null` (81b)**
- **A creator's fuzzy name label leaked a mark's comma (80v)**
- **The FM writer left a lone suffixed id (80u)**
- **cleveref `\crefname`/`\Crefname` derivation (77s)**
- **An unnumbered heading's title font (78a)**
- **Text merged into a text node is ligated (78a)**
- **`\halign` inserts `\everycr`; AMS-TeX's active `@` (78b)**
- **thmtools' unnamed theorems (78k)**
- **subfig's `\newsubfloat` was a no-op (78s)**
- **A class copy with classic Mac line ends was one comment (79b)**
- **lamstex arrowheads print as letters** (PERL-ORIGIN, rev78b; OPEN): a `\newCD` diagram's arrowheads and dotted shafts are `\char`s of the lams1-lams5 fonts, which no font map covers, so they print as "w", "h", "ﬂ" (math0005042's pullback diagram).
  - Open: lams1-lams5 font maps (arrowheads and shafts to Unicode arrows and rules) or drop the glyphs.
- **A pgfkeys key that expands to one brace group (79w)**
- **A package's own `\zap@space` around a load (79x)**
- **An argument a template's cell brace closes (79y)**
- **ctable's options after a line end (80d)**
- **caption's `\captionbox` over a class's box (80i)**
- **nicematrix's `\tabularnote[label]` (80i)**
- **A binding's guessed theorem refused the document's `\newcommand` (80k)**
- **The conditional guard's Fatal kept nothing (80k)**
- **hyperref's `\Hy@driver` was `hpdftex` whatever the output mode (101a)**
- **A recovered Fatal left the Stomach's token stack full (int131fix)**
- **The null control sequence's optional-argument internal was `\\` (int131fix)**
- **Split's pages were filed under a parent guessed from the id prefix (SPLITPARENT, #979)**: Scan now takes the parent Split computed (Split.pm:132-133, Scan.pm:99) on both split paths; guard `118_streaming_split_parity::split_pages_navigate_under_the_parent_split_gave_them` (issue 777's book: 9,262 pages).
- **Document Lua's refused program calls gave an Error and no value (LUAEXEC)**: they answer lualatex `-no-shell-escape`'s values with a counted Warning; a chunk failing after one is an Error, as lualatex errs (OD #1081; guards `perfect_kernel_batchseclua::batchluaexec_*`).
- **texlua's `font`/`lang`/`vf` crashed the Lua bridge (LUAFONT)**: a one-font mirror answers through `\iffontchar`, the rest is a counted `Warning:lua:engine` (OD #1081; guards `perfect_kernel_batchluafont::*`).
- **`\pdfextension <kw>` read one token and printed its operands (LUAFONT2)**: every keyword reads pdfTeX's operands (xfakebold-doc 58 leaks → 0; guards `perfect_kernel_batchluafont::batchluafont_pdfextension_*`).
- **An amsart-based class's own `\@setauthors` ran with the names emptied (MANFM)**: the ams bindings run only the document's additions (OD #1036; ijmart/ijmsample 2 Errors → 0; guard `perfect_kernel_batchmanfm::ams_based_class_setauthors_runs_only_the_document_additions`).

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
- `--validate`: STUB today (`latexml_post/src/document.rs:1717`). Requires safe RelaxNG bindings in `rust-libxml` published to crates.io before wiring.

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
