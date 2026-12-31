# SYNC_STATUS history moved in December 2026

## Status paragraphs, 2026-11-13 to 2026-12-20 (moved 2026-12-26)

- **The campaign (DG 2026-11-14), in order:** (1) finish latexml-oxide's open PRs and issues and ALL the Bruce Q&A residuals (the QA lines below); (2) a cutoff commit — output-changing merges freeze; (3) rerun the 2605/2606 cortex sandboxes and review regressions against runs 375/376; (4) reconvert the whole arXiv corpus in cortex (ARXIV); (5) sync to ar5iv.
- **The goal now (DG 2026-11-23): [`MASTER_PLAN.md`](../MASTER_PLAN.md) (the former goal page, since 2026-12-30 part of the master plan).** Two timelines: v0.8.0 final on `main` by 2026-11-30 (small reviewed fixes only: regressions, crashes, rc2 and rc3 tester reports); everything else in this list landed on `int/towards_v0_8_1`, which merged into `main` 2026-11-28; from there each task is its own PR against `main`. Each task ends fixed, ruled or moved (the goal page defines each).
- **Where it stands (2026-12-20):** **0.8.1-rc2** is cut from main after #1401 (a `{CJK}` environment's text stays in its line, with
  its own A/B); its first tag failed one Windows guard on TeX Live 2026's newer ccicons, made portable before the re-tag. Before it, every cortex sandbox
  was reconverted and the all-years A/B against the published 0.8.0 (popT3) was run; each regression they showed is fixed
  (#1403, #1404, #1405) or ruled (a document's `\subsection` redefinition that reaches `\@startsection` stays locked:
  row LOCKEDSECTREDEF, after rc2). Footnote marks open their notes as native popovers, without script (#1354, a
  contributor's pull request), and release builds bundle ar5iv.css 0.9.9. The release-prep pull request folds 109
  changelog entry files and 114 OD/KPE entry files; the full gates and the popT3 health A/B run on its head.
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
- **The merge (closed):** the perfect-kernel goal met on the final tree `803ce550a6`, merged into main on 2026-11-13 as `6df4632fb1` (a regular merge, DG 2026-11-13). The verdict's basis and the deferred list with each ruling: [`archive/PERFECT_KERNEL_2026-11-13.md`](PERFECT_KERNEL_2026-11-13.md) "Close status"; the pre-merge table, its counters and the road's conclusions: [`archive/SYNC_SESSIONS_2026-11.md`](SYNC_SESSIONS_2026-11.md) "Moved from SYNC_STATUS by the 2026-11-14 post-merge reorg".
- **Done since the merge (2026-11-14/15):** PRs #826 #831 #832 #812 (portable tests, CI lint, environment writes before the first thread), #833 (WIN1), #828 #830 #834 #835 #836 #839 #840 #813 #821 #842 #844 (issues 736 760 772 773 778 785 787 794 795 803 806 807 782 …), #837 #838 #841 (issues 755 789 809 824's isotopes), #829 #843 (Rhai and the binding macros: issues 791 792 796 825), #846, #827, #800; 32 issues closed (`gh issue list --state closed`). Lines closed here: WIN1 (#833), CORERES's pathname.rs `TEXMFROOT` write (verified before the prewarm spawn and allowlisted by `tools/lint_env_writes.sh`, #812/#831), GUARDC's visible skip (#826). Each PR's recorded residual is a line below (WIN1R, RHAIR … GRMLINT). **2026-11-14/15:** #845 (the upstream sync, UPSYNC), #847 #848 #852 #855 #864 #865 (issues 808, 695, 810/475, 853, 857, 802), #849 #860 (Rhai round H, the cheat sheet), #850 (mhchem stage 1), #854 #856 #858 #859 #862 #867 #869 (Bruce Q&A QA26, QA47B, QA24/QA58/QA64, QA91 + DEPN, QA90), #866 (LOSTF), #868 (amsppt), #870 (ODR10's two hooks), #851 #861 #863 (docs, CI); lines closed: UPSYNC, QA24, QA26, QA47B, QA58, QA64, QA90, QA91, DEPN — their residuals are IFGEO, QA26R, QA47R, QA58R, QA90R, QA91R. **DG's 2026-11-15 docs rulings, applied by ODDOC-E (docs/dg-rulings-1115):** BIB — recorded as they stand, what the `.bib` session supplies (#72's url.sty, #78's catalog line, 62zr's MathSciNet macros, bibtex.rs:3044) a bullet of #58, #73 amended by #74; OD #615 — TeX wins, llncs's "X 11" (KPE #1111; the 2026-10-16 "X 1.1" ruling retired); CLAUDE.md — the Key Concepts row `LaTeXML::Package` → `latexml_core::binding` + `latexml_package` (ORGANIZATION.md:15, :74); ODDOC-D Q1 — #993 restated as today's code (the bindings' `split_tokens`/`\lx@splitting` cut by spelling, generic binding utilities; RED `article_author_tail_let_and_stays_a_row_red` stays); Q3 — old #916 retired (inked notes' drops accepted, the seven `kernel_thanks_*_red` `status: RETIRED`, #981); Q4 — CLSFM's 19 rows for bindings Perl lacks moved from #460 to "Bindings beyond Perl's tree" (#460 keeps svjour3, elsarticle/cas, quantumarticle/ptephy, REVTeX 2.1, AASTeX); Q5 — #918's bullet in #911 states #924's amendment. **2026-11-15/16 (the pre-cutoff close):** #885 (the perf pass: typical papers −10.4 % instructions, the issue-790 book −18 %, output byte-identical; the string arena made lend-sound; libxml 0.3.24 and libmarpa-asf-sys 0.3.1 from crates.io), #886 (mutool's page ≥ 2 SVG and the SVG cache salt; MUTOOLTMP), #887 (NOTCANCEL), #888 (FLEETTMP: no temporary file outlives a conversion in the fleet), and the Windows-suite PR (`fix/windows-suite`: the Windows full suite green, TL 2026's subcaption first aid and `\caption@subtypehook`; brief `release/WINDOWS_SUITE_TRIAGE_2026-11-16.md`); lines closed: NOTCANCEL, MUTOOLTMP; the cutoff follows these.

*Last compaction: 2026-11-14 (DOCSPM, after the merge) — row R became the post-merge worklist: the pre-merge table (GOAL, MPR), its counters, the road's conclusions and the done WIN1 section moved to [`archive/SYNC_SESSIONS_2026-11.md`](SYNC_SESSIONS_2026-11.md); the PRs of 2026-11-14 added their residual lines. Before it, 2026-11-12 (SYNC3): the ranked rows folded into row R (detail in [`perfect_kernel/OPEN_ROWS.md`](../perfect_kernel/OPEN_ROWS.md) "Post-merge rows moved from SYNC_STATUS (SYNC3)"); the closed rows (0, 0b, R8, XP, R3, R4), the old index table and row R's history in [`archive/SYNC_SESSIONS_2026-11.md`](SYNC_SESSIONS_2026-11.md#moved-from-sync_status-by-the-2026-11-12-compaction-sync3), with the earlier compactions' log.*

## Rust Error Fixes

Frozen 2026-12-04: no new entries (DG). A fix's record is its pull request and its changelog fragment.

Rust-only defects (a port that diverged from the Perl it translates, not a Perl-origin defect), each with its
KNOWN_PERL_ERRORS cross-reference when one applies. Perl-origin defects go to `parity/KNOWN_PERL_ERRORS.md`.

Each entry's body (defect, cause, fix, guards, witnesses) is verbatim in [`archive/SYNC_SESSIONS_2026-11.md`](SYNC_SESSIONS_2026-11.md#moved-from-sync_status-by-the-2026-11-09-compaction-sync1) "From \"Rust Error Fixes\"". Titles here:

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
