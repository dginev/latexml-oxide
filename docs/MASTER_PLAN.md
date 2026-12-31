# Master plan: v0.8.1 and v0.8.2

One page for planning both releases (DG 2026-12-30). It says what each release must hold, in what order the work is
taken, and where every other list lives. A task is written once, as a row in one of the three work lists; this page
names rows by id and never repeats their text. Where this page disagrees with DG's rulings, `CLAUDE.md`,
[`parity/FIDELITY_CHARTER.md`](parity/FIDELITY_CHARTER.md) or [`parity/OXIDIZED_DESIGN.md`](parity/OXIDIZED_DESIGN.md),
those win and this page is fixed.

## 1. The documents, and what each one holds

- **This page:** the contract, the schedule and the order of work for v0.8.1; the decided head and the themes of v0.8.2.
- **[`SYNC_STATUS.md`](SYNC_STATUS.md):** every open v0.8.1 task, one row each (the list this page orders), then the
  standing policies. Its rules 1-9 govern all three lists.
- **[`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md):** every v0.8.2 task, by theme. It becomes the active list when v0.8.1 ships.
- **[`LONG_TAIL.md`](LONG_TAIL.md):** tasks that reach fewer than 200 arXiv papers or are synthetic only (DG 2026-11-23),
  and the one-line notes of merged pull requests.
- **[`rows/unreleased/`](rows/unreleased/):** the rows a pull request adds or closes, one fragment each, until the main
  session folds them into the three lists.
- **Detail behind rows:** [`perfect_kernel/OPEN_ROWS.md`](perfect_kernel/OPEN_ROWS.md),
  [`perfect_kernel/SILENT_LOSS_INVENTORY.md`](perfect_kernel/SILENT_LOSS_INVENTORY.md),
  [`parity/DEFERRED_FAMILIES.md`](parity/DEFERRED_FAMILIES.md) and the family docs `SYNC_STATUS.md` points to.
- **Records, not plans:** the changelog fragments in [`release/unreleased/`](release/unreleased/), `OXIDIZED_DESIGN.md`
  (deliberate divergences), `KNOWN_PERL_ERRORS.md` (Perl defects), `WISDOM.md` (method). A fix's story is its pull request.
- **Outside the repository:** the session's hand-off notes (what is in flight today), the queue of questions for DG, and
  the agents' reports and briefs. Nothing there is a plan of record: a task that outlives the day becomes a row here.

Counts of rows and points are computed (`kit/rowcount.py`), never written into these pages (DG 2026-12-04).

## 2. v0.8.1

**The assignment (DG 2026-11-23).** Solve every task in the v0.8.1 list of [`SYNC_STATUS.md`](SYNC_STATUS.md), then the
open user-reported issues and pull requests, including every open `dginev/ar5iv` issue whatever its reach (DG
2026-11-28). Work carefully and honestly: every claim backed by a run, every miss named. The list holds at most 1,000
points (DG 2026-12-11). Out of scope: the v0.8.2 list and the long tail.

### 2.1 Schedule

0.8.0 was released on 2026-11-28, 0.8.1-rc1 on 2026-12-10, 0.8.1-rc2 on 2026-12-20.

1. **Full arXiv run** on `main` `871a28e0b`, started 2026-12-26 and complete; compared paper by paper with the run of
   2026-11-30.
2. **Patch what it shows** (now): Fatals first, then lost text, then Errors; beside it the validity defects of the
   schema audit (issue #1658), which DG placed in v0.8.1 on 2026-12-30: what loses content, panics or reports a wrong
   status; then the shared mechanisms by reach; then the MathML Core points (`menclose` is v0.8.2).
3. **2027-01-03: last day for a change to a shared mechanism** (DG 2026-12-25). What is not merged waits for v0.8.2.
   Bindings, stylesheets and reviewed small fixes may follow until rc3.
4. **Fleet update and one more full arXiv run** on the head after the last shared-mechanism merge (DG 2026-12-30: rc3
   is judged on a full run of its own code). ar5iv-css 0.9.16 is deployed with that update. Both wait for DG's go.
5. **0.8.1-rc3, about 2027-01-06**; the date moves with the run, or if the audit's shared mechanisms need it (DG
   2026-12-30). Its checks: the bar below, the all-years comparison on older TeX Lives, the TeX Live manuals census
   and a recount of Fatals.
6. **0.8.1 final, about 2027-01-23**: rc3 with reviewed small fixes only.

### 2.2 Order of work

Regressions and Fatals; then gaps that lose content or reach about 500 papers or more; then what breaks an approach;
then the rest. Easy items fill parallel slots in other files. A new small finding goes to v0.8.2 unless it is a
regression, a Fatal, or reaches widely. A batch of 3 points or fewer that fails its second review moves to v0.8.2,
unless it cures a regression, a Fatal or widely lost content (DG 2026-12-25).

### 2.3 The queue

The open v0.8.1 tasks are the rows of [`SYNC_STATUS.md`](SYNC_STATUS.md), which lists them in the groups below, in this
order. A row is deleted by the pull request that solves it; a task that will not make rc3 moves to
[`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) with its plan, never off the lists.

- **A. In review or held.** A batch with a branch owns each: it is reviewed, gated, compared and merged before
  anything new starts in its files. DOENDV (a cell's end closes the box TeX closes) is HELD: on papers where main
  already sees a false cell end it turns a few Errors into lost text, so it lands with or after STALELET and
  CELLHEADPEEK and is then measured again on the same papers.
- **B. Regressions and Fatals with a plan or a brief.** A writer takes the next one whose files are free. First the
  alignment regressions the full run showed: STALELET, CELLHEADPEEK, CELLRELAX, TABLENOTECR, SHORTSTACKCR. Then the
  three ratchet lints (RATCHETLINTS3, before rc3, DG 2026-12-30), the decided small bindings (SINGLES5), the bound on
  open groups (GROUPDEPTHLIMIT), and the rest in the list's order. Rows that share a file are never open together:
  EQNARRAYEMPTY before PICTUREPAR, CASCADE2 before AMSREFSCOMPOUND and never beside BLXFIELDTAIL, CELLHEADPEEK
  before TABTEMPLBRACE, CYCLEMOUTHPOS never beside PARSCAN.
- **C. Studied, brief to write.** The cause is known and written up; each needs its plan attacked with real papers,
  then a brief. Regressions, Fatals and lost text first. Six wait for a ruling by DG, named in their rows.
- **D. To study first.** Classes of the last full run that nobody has explained, one row per report, and the guard
  failures on TeX Live 2022-2024. A read-only study each; what it finds becomes rows of B or C, or of v0.8.2.
- **E. Older rows nobody holds.** Taken when a slot is free and nothing of B or C can start; the large ones (PERF,
  IMGINTENT, VCENTER) move to v0.8.2 with whatever has not landed.
- **F. Held by another session.** Not started here.
- **G. The release.** ARXIV (the full run on the rc3 head) and REL, after the cut-off of §2.1.
- **H. Last.** FIGADJUSTKEYS and SUBFILESCLASSMAIN, only if rc3 has room (DG 2026-12-30).

A shared mechanism (the kernel's readers, alignments, groups, the cell template) merges only with a clean paper
comparison and before the cut-off; after it only a binding or a document's own path changes.

### 2.4 What "solved" means

A task ends in exactly one state, recorded in the pull request that closes it; its row is then deleted (DG 2026-12-04):

- **Fixed:** a red/green guard, the fix on `main`, its docs, its witnesses reconverted.
- **Ruled:** parity, out of scope or declined, with DG's words quoted and a witness or `_red.tex` kept.
- **Moved:** to v0.8.2, the long tail or a parked family doc, with its witnesses and the reason.

"All" is the count of open rows with their weight (1 easy, 3 medium, 5 hard) at zero. Report "X of Y remain", never "fixed" by
cluster coverage.

### 2.5 The bar for a release

- On the exact head: `cargo nextest run --workspace` with 0 failed, clippy `-D warnings`, rustdoc, fmt, zero-error `--init` dumps.
- CI green on Linux and macOS, and the Windows full suite by dispatch.
- An all-years comparison on healthy papers: none worse in honest Errors, kept content or semantic markup; every changed
  paper classified.
- Performance: ≤ +0.5 % instructions:u per document, no superlinear cost.
- Docs current: changelog and OD/KPE fragments folded, the work lists, the `README.md` indexes.
- For rc3: the full arXiv run on its own code read (section 2.1, step 4), every paper that got worse classified.
- A reviewer's SHIP, then DG's go.

## 3. v0.8.2

### 3.1 Decided

- **The head is the macro-face service** (row MACROFACE; DG 2026-12-30): one core service gives a bound name the macro
  LaTeX has, built only when `\meaning`, etoolbox, a command hook or `\@saveprimitive` asks, so ordinary conversions
  stay byte-identical. It replaces the hand-built hook machinery: the parked etoolbox-hooks batch (PRETOWRAP and its
  rows) is finished on it, not before it.
- **Then the audit of the `@` internals** a binding itself defines (row ATINTERNALS; DG 2026-12-30), the conformance
  audit extended from public names.
- **The validation framework** (rows VAL*; DG 2026-12-23): one crate and executable, `latexml_validator`, checks every
  format we write in place of the Nu checker; no work on it in this repository before v0.8.1 ships.
- **`menclose` leaves MathML Core** (row MENC, issue #1661; DG 2026-12-30). `mathvariant` gives way to CSS (VALCORE,
  a v0.8.1 row, DG 2026-12-23).
- **Math stays parked** except the named exceptions. **A typed group code** for every frame was proposed and NOT
  approved (DG 2026-12-30): not scheduled, raised again only with a concrete need.

### 3.2 Order of the themes

[`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) holds the rows in these sections, in this order:

1. **Macro faces**, then 2. **Validation** (second, so that every later theme is checked by it), then 3. **the math
   exceptions**.
2. **Diagnostics and reliability** (4): whether a paper yields a page at all. Regressions and Fatals come first here too.
3. **Kernel** (5), **Frontmatter** (6), **Bibliography and cross-references** (7), **Alignments and tables** (8),
   **Structure, notes and lists** (9): shared mechanisms, where one fix reaches many papers; within each, the rows that
   lose content before the rows that change markup.
4. **Bindings** (10), **Figures, graphics and pictures** (11), **Listings and verbatim** (12), **Layout, boxes and
   fonts** (13), **Post-processing, HTML and CSS** (14): one package, one construct or one rule each; taken by reach.
5. **Input, loader and command line** (15), **Performance and memory** (16), **Tests and docs** (17), **Release and
   infrastructure** (18): filled into free slots, since they share no file with the themes above.
6. **Math, parked** (19): last, and only on DG's word.

Within a theme the order is the rule of §2.2. The themes were assigned on 2026-12-30 from each row's text; a row folded
since then waits in the list's last section for the next pass.

### 3.3 Rows DG may pull forward

Some v0.8.2 rows state a reach of 200 papers or more (AMSPPTRESRES, CMPJR, YTABMATRIX, P4LR, whose fix is written and
reviewed on `parked/P4LR-r2`, R3T, RAWCOPERNICUS, SUPPCLASSTREE, SETCOPY-FLAG, STARTALIGNGRP, PTEPHYSILENT,
ENDXREDEF-BOTHSIDES), and four were dated to v0.8.1 in their own text (TEAMGROUP, FMWITNESS-REDS, PATHAPI,
RENDERDBRO). They stay in v0.8.2 until DG names them: the stated reach of an old row is re-measured before it is acted on.

### 3.4 State of the list

About half of the rows carry no mechanism tag and some no weight; a few pairs describe one defect. Each pass over a
theme fixes its rows' form before work starts in it: one row per task, a weight, a witness, the file that would change.

## 4. Method: isolate, test, then fix faithfully (DG 2026-11-23)

1. **Reproduce** on the current binary, same host, verbose. Judge by `Status:conversion` and ANSI-stripped logs.
2. **Isolate** a minimal `.tex` with a control twin that differs by one construct. It counts only if same-host pdflatex runs it with
   0 `!` and the expected text (or the expected `!`). It lives in `tools/perfect_kernel/repros/<family>/` with the standard header.
3. **Classify the origin:** Rust-only, parity with Perl, or Perl and TeX disagreeing. Parity is never absolution; it decides
   where the record goes.
4. **Red test first:** a row in an existing guard table, red at the base. Assert whole elements and exact counts, with safe
   twins on both sides of every boundary.
5. **Fix the general mechanism**, on two axes: Perl LaTeXML's architecture (pipeline, data model, interfaces, file and order of
   definitions) and TeX's algorithms (tex.web §, latex.ltx and the package source by file:line). A divergence from Perl is
   recorded in OD, a Perl defect in KNOWN_PERL_ERRORS.
6. **Green, then widen:** twins byte-identical, every named witness reconverted, a reach-complete comparison when output moves,
   and the changed pages looked at beside the PDF.

## 5. Standards

**Fidelity.** Read the Perl source first. Real TeX decides behaviour, pdflatex and tex.web decide numerics. A report, database
entry or memory is a claim: re-run it. A kernel command newer than the paper calls for a legacy dump, never a special case.

**Priorities.** Content > semantic markup > PDF fidelity; author content is never dropped. Every silent loss is fixed or
raises a diagnostic. A Fatal is fixed with all its siblings by one mechanism.

**Design.** Implement the rule the source has, at Perl LaTeXML's level of abstraction; better abstractions, no special-case
patches (DG 2026-12-25). A flag keyed on one file or package is a smell; a third patch of one shape becomes a shared mechanism.
Bindings precede raw loading and define a macro where its real definer does. One public name means the same in Perl, the
Rust macros and Rhai. The four dump-boundary rules of `CLAUDE.md` hold.

**Code.** No new `unsafe`, no FFI here (wrappers go to rust-libxml). Comments of at most 3 lines plus witnesses, which are never deleted.
The binary reads only the host's TeX from disk; the session's own scripts (the kit) stay outside the repository.

**Tests.** Fixtures have 0 Errors and 0 Warnings unless pinned by count. Guards hold on every TeX Live or skip visibly. The full suite runs
on the committed tree before a comparison. CSS and MathML changes run the browser tests in Chrome and Firefox. A gap that stays open
becomes a `_red.tex` whose `moves:` names its row.

**Performance.** Algorithmic levers with byte-identical output, measured in instructions:u.

**Errors.** Every distinct Warning, Error and Fatal is emitted and counted once. An Error where TeX or Perl errs, unless ruled. A Fatal
stays Fatal; the error limit is not lifted (DG 2026-12-21). A panic is a bug. A severity change needs a census.

**HTML, MathML and CSS.** MathML Core only. `ltx_*` classes are a public contract. A CSS change is mirrored into ar5iv-css, whose releases
wait for DG.

## 6. Process

- **Agents:** at most the number DG set last (8 on 2026-12-30, 4 on 2026-12-24), narrow and timeboxed. Only payload writers
  write, each on its own branch, worktree and cores. A reviewer before every merge, at most 2 fix rounds, then DG with the
  exact scenario.
- **Branches:** at most 8 open (DG 2026-12-22), one mechanism each, about 800 added lines or fewer, no source file shared
  between two open branches. Gates and the paper comparison run one batch at a time.
- **Git:** every change is a pull request from a fresh worktree, merged on green; never commit to `main`, never amend.
- **Issues:** the `resolve-issue` skill; a resolved issue is closed with a reply, anything less needs DG's OK.
- **Safety:** one heavy workload at a time; 8 GB per conversion; arXiv sources only from the local archive in a fresh scratch directory;
  never touch the frontmatter holdout.
- **Public text:** no arXiv regression counts or lists, no private paths. On GitHub `#N` names an issue or a pull request
  only: our own document numbers are written "OD 1211", "KNOWN_PERL_ERRORS 1719" (DG 2026-12-30).
- **Docs:** say it once. Conclusions, not play-by-play; the main session keeps the work lists and this page. A task that
  outlives the day is a row; a question for DG goes to DG; nothing is planned in a file outside this map (section 1).
