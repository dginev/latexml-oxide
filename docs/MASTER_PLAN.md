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
- **Outside the repository** (they name papers): the session's hand-off notes (what is in flight today), the queue of
  questions for DG, and the agents' reports: every study, plan, brief and review is kept as a file in the session's
  `agent_reports/` directory and listed in its `INDEX.md` (`kit/report_index.py` rewrites it; none is deleted, DG
  2026-12-30). A row cites its reports by file name; §3.5 lists the directional studies. Nothing there is a plan of
  record: a task that outlives the day becomes a row here.

Counts of rows and points are computed (`kit/rowcount.py`), never written into these pages (DG 2026-12-04).

## 2. v0.8.1

**The assignment (DG 2026-11-23).** Solve every task in the v0.8.1 list of [`SYNC_STATUS.md`](SYNC_STATUS.md), then the
open user-reported issues and pull requests. Of the open `dginev/ar5iv` issues, those already studied and easy; the rest
are v0.8.2 (DG 2026-12-31, replacing 2026-11-28). Work carefully and honestly: every claim backed by a run, every miss named. The list holds at most 1,000
points (DG 2026-12-11). Out of scope: the v0.8.2 list and the long tail.

### 2.1 Schedule

0.8.0 was released on 2026-11-28, 0.8.1-rc1 on 2026-12-10, 0.8.1-rc2 on 2026-12-20.

1. **Full arXiv run** on `main` `871a28e0b`, started 2026-12-26 and complete; compared paper by paper with the run of
   2026-11-30.
2. **Patch what it shows** (now): Fatals first, then lost text, then Errors; beside it the validity defects of the
   schema audit (issue #1658), which DG placed in v0.8.1 on 2026-12-30: what loses content, panics or reports a wrong
   status; then the shared mechanisms by reach; then the MathML Core points (`menclose` is v0.8.2).
3. **Finish the v0.8.1 list. No date cuts it** (DG 2027-01-01: "do not move anything now, we are committed"; "rc3 comes
   when we are ready"; this replaces the cut-off of 2027-01-03). Regular regression runs over the two newest months, the
   cortex sandboxes `sandbox-arxiv-2605` and `-2606` (60,505 papers), with a worker built fresh from `main`, compared
   paper by paper with 0.8.0, the last full run and the sandbox run before (DG 2027-01-01). A change to a shared mechanism
   merges once the last such run has been read.
4. **Fleet update and one more full arXiv run** on the head after the last shared-mechanism merge (DG 2026-12-30: rc3
   is judged on a full run of its own code). Both wait for DG's go. Gates and comparisons of binding-level batches may run
   beside it on cores 64-127 under a memory cap (DG 2026-12-31). When it is done the ar5iv installation is updated in full,
   HTML and the newest ar5iv-css together (DG 2026-12-31).
   What merges after the run's head is a binding or a stylesheet with its own paper comparison: rc3 is the run's
   head plus those.
5. **0.8.1-rc3: when the bar of §2.5 is met and the v0.8.1 tasks are finished; no date** (DG 2027-01-01). Its checks: the
   bar, the all-years comparison on older TeX Lives, the TeX Live manuals census and a recount of Fatals.
6. **0.8.1 final**: rc3 with reviewed small fixes only.

### 2.2 Order of work

Regressions and Fatals; then gaps that lose content or reach about 500 papers or more; then what breaks an approach;
then the rest. Easy items fill parallel slots in other files. A new small finding goes to v0.8.2 unless it is a
regression, a Fatal, or reaches widely. A batch of 3 points or fewer that fails its second review moves to v0.8.2,
unless it cures a regression, a Fatal or widely lost content (DG 2026-12-25).

### 2.3 The queue

The open v0.8.1 tasks are the rows of [`SYNC_STATUS.md`](SYNC_STATUS.md), which lists them in the groups below, in this
order. A row is deleted by the pull request that solves it. Nothing on it moves to
[`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) unless DG names it (DG 2027-01-01); no row leaves the lists unsolved.

- **A. In review or held.** A batch with a branch owns each: it is reviewed, gated, compared and merged before
  anything new starts in its files.
- **B. Regressions and Fatals, in the list's order.** A writer takes the next one whose files are free; a row names its
  brief or says that one is to be written. First what changes a shared mechanism, so that the regular runs see it early
  (the bound on open groups, then the causes of the papers that got worse since 0.8.0, from the four studies
  `RC_WORSE_{BUILD,TEXT,GRAPHICS,PREAMBLE}` of 2026-12-31: lost author names and wrong numbers before false Errors), then
  the decided small bindings. Rows that share
  a file are never open together: each row names what it waits for, and the brief's Files line decides.
- **C. Studied, brief to write.** The cause is known and written up; each needs its plan attacked with real papers,
  then a brief. Regressions, Fatals and lost text first. Some wait for a ruling by DG, named in their rows.
- **D. To study first.** Classes of the last full run that nobody has explained, one row per report, and the guard
  failures on TeX Live 2022-2024. A read-only study each; what it finds becomes rows of B or C, or of v0.8.2.
- **E. Easy ar5iv issues already studied** (DG 2026-12-31): the stylesheet rules are out in ar5iv-css 0.9.18; the pin
  follows, and the issues close once the live pages are regenerated.
- **F. Held by another session.** Not started here.
- **G. The release.** ARXIV (the full run on the rc3 head) and REL, after the last shared-mechanism merge (§2.1).
- **H. Last.** FIGADJUSTKEYS and SUBFILESCLASSMAIN (DG 2026-12-30).

A shared mechanism (the kernel's readers, alignments, groups, the cell template) merges only with a clean paper
comparison; after the head of the full run only a binding or a document's own path changes. Before its review it passes
a context matrix (DG 2026-12-31): the shapes of the construct, in every place a document uses them, each cell compared
with pdflatex and with the build before, by markup and words as well as Errors.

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
- For rc3: the full arXiv run on its own code read (section 2.1, step 4), every paper that got worse classified. The bar
  (the main session's figures, told to DG 2027-01-01): no paper that is clean on 0.8.0 loses an author or 100 words, and
  fewer than 300 papers gain an Error where arXiv's own build is clean.
- A reviewer's SHIP, then DG's go.

## 3. v0.8.2

### 3.1 Decided

- **The head is the macro-face service** (row MACROFACE; DG 2026-12-30): one core service gives a bound name the macro
  LaTeX has, built only when `\meaning`, etoolbox, a command hook or `\@saveprimitive` asks, so ordinary conversions
  stay byte-identical. It replaces the hand-built hook machinery: the parked etoolbox-hooks batch (PRETOWRAP and its
  rows) is finished on it, not before it.
- **Then the audit of the `@` internals** a binding itself defines (row ATINTERNALS; DG 2026-12-30), the conformance
  audit extended from public names.
- **The validation framework** (rows VALCRATE, VALXML, VALCLI, VALXHTML, VALJATS; DG 2026-12-23): one crate and
  executable, `latexml_validator`, checks every format we write in place of the Nu checker; no work on it in this
  repository before v0.8.1 ships. The output defects the audit found (VALCORE, VALHTML) are v0.8.1 rows.
- **Accessible output** (issues #1802 EPUB and #1804 HTML, rows ACCESSEPUB and ACCESSHTML): beside the validator, as one
  theme; this placement is the main session's until DG rules on it.
- **`menclose` leaves MathML Core** (row MENC, issue #1661; DG 2026-12-30). `mathvariant` gives way to CSS (VALCORE,
  a v0.8.1 row, DG 2026-12-23).
- **Math stays parked** except the named exceptions. **A typed group code** for every frame was proposed and NOT
  approved (DG 2026-12-30): not scheduled, raised again only with a concrete need.

### 3.2 Order of the themes

[`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) holds the rows in numbered theme sections, taken in the file's order, for
these reasons:

- **Macro faces first** (decided), **validation second**, so that every later theme is checked by it; then the math
  exceptions.
- **Diagnostics and reliability** next: whether a paper yields a page at all. Regressions and Fatals come first here too.
- **The shared mechanisms** (kernel, frontmatter, bibliography and cross-references, alignments and tables, structure):
  one fix reaches many papers; within each, the rows that lose content before the rows that change markup.
- **One package, one construct or one rule each** (bindings, figures, listings, layout, post-processing): taken by reach.
- **Input, performance, tests, release:** filled into free slots, since they share no file with the themes above.
- **Math, parked:** last, and only on DG's word.

Within a theme the order is the rule of §2.2. A row folded since the last theme pass waits in the list's last section.

### 3.3 Rows DG may pull forward

Some v0.8.2 rows state a reach of 200 papers or more (AMSPPTRESRES, CMPJR, YTABMATRIX, P4LR, whose fix is written and
reviewed on `parked/P4LR-r2`, R3T, RAWCOPERNICUS, SUPPCLASSTREE, SETCOPY-FLAG, STARTALIGNGRP, PTEPHYSILENT,
ENDXREDEF-BOTHSIDES), and four were dated to v0.8.1 in their own text (TEAMGROUP, FMWITNESS-REDS, PATHAPI,
RENDERDBRO). They stay in v0.8.2 until DG names them: the stated reach of an old row is re-measured before it is acted on.

### 3.4 State of the list

About half of the rows carry no mechanism tag and some no weight; a few pairs describe one defect. Each pass over a
theme fixes its rows' form before work starts in it: one row per task, a weight, a witness, the file that would change.

### 3.5 Directional studies to reconsider (DG 2026-12-30)

Ten advisor studies were commissioned on 2026-12-30, one per topic, each asking what the approach should be, not how
to fix one defect. DG's ruling: they are recorded and linked here, and acted on (and reconsidered) for v0.8.2; none
reorders the v0.8.1 queue unless DG names it. Each is `ADV10_<TOPIC>_2026-12-30.md` in the reports directory:
recommendation with confidence, options, first three steps, what to stop, its own attempt to refute itself.

| Topic word | The question |
|---|---|
| ALIGN | Perl's template model with TeX's rules listed, or TeX's own cell mechanism; a conformance table for cells |
| REGNET | what stands between a pull request and the full run, so that a rare shape is caught the same day |
| FAILURE | one recovery and limits model: TeX's recovery, a no-progress detector, the Error cap, what a Fatal salvages |
| ERA | papers that built in their own year and fail on today's LaTeX: a general mechanism in place of a binding each |
| OWNERSHIP | who may redefine a bound name, and what `\let`, `\meaning`, patches and hooks then see (macro faces, locks) |
| PERF | the next large gain: an audit of superlinear passes, the shape of the time budget, levers on the mean |
| VALID | where validity is enforced: schema and builder, XSLT, a gate, a typed MathML Core builder |
| BIB | one bibliography model under biblatex `.bbl`, amsrefs and `.bst` output |
| FRONT | frontmatter for unbound classes: more bindings, inference from what a class stores, a declarative table |
| ROAD | what to take and cut before rc3, and how to raise throughput without lowering the bar |

Earlier studies of the same kind stay valid inputs: `ADV_ABSTRACTIONS_2026-12-30.md` (our recent mistakes and the
techniques against them; its entries 120-122 are decided, §3.1), `ADV_HOOKSTORE`, `ADV_OFFSAVE`, `ADV_DEEPTREE`,
`ADV_INLINECONTEXT`, `ADV_MATHTABLECORE`, `ADV_MATHVARIANT`, `ADV_SIUBOTH` (all 2026-12-30) and `ADV_PLAN081_2026-12-20.md`.
`ADV10_SUMMARY_2026-12-30.md` holds each study's recommendation in five lines, its open questions for DG and what the
main session re-ran of it. A defect a study finds on the way becomes a row at once (KLUWEROPENING is the first). When a
study's direction is taken, its first steps become rows of the theme it belongs to, citing the report.

Studies of 2026-12-31, all in the reports directory with that date:

- `ADV_TRAJECTORY` (asked by DG): is the direction sound, or are the core changes destabilizing? Its answer: sound, but a
  nightly run over 100,000-200,000 papers should stand before each further shared change. DG answered its three questions
  on 2027-01-01 (§2.1, steps 3 and 5).
- `ENVMATRIX_A`, `_B`, `_C`: every environment of LaTeX and the common packages in single files beside pdflatex; the guard
  tests of #1780 and 52 rows come from it.
- The papers worse than 0.8.0: `MAP_WORSE2` (which of 2,310 still are), `RC_WORSE3_A`, `_B`, `_C`, `RC_KNOWNCAUSE`,
  `RC_PUSHBACK2602`, `RC_STACKOVER`, `RC_AUTHORTWICE`, `PLAN_CAPTWO`.
- Plans attacked with real papers before their writer: `HOSTILE_BINDGAPS3` to `6`, `HOSTILE_KERNGAPS`,
  `HOSTILE_KNOWNCAUSE_A`, `_B`, `HOSTILE_BLOCKTRIAL`. `PLAN_SINGLES13` holds nine small v0.8.1 tasks.
- `PERF_PICTEXXSLTMATCH`: where the stylesheets spend their time on PiCTeX pages.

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
6. **A context grid for a generic engine rule** (DG 2026-12-31): before the review, small files of the behaviour's shapes in
   every normal context (text, math, cells, headings, notes, lists, arguments, boxes) against pdflatex and the base. A cell
   still wrong the way the red file was means the fix patches a symptom.
7. **Green, then widen:** twins byte-identical, every named witness reconverted, a reach-complete comparison when output moves,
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

**HTML, MathML and CSS.** MathML Core only. `ltx_*` classes are a public contract. A CSS change is mirrored into ar5iv-css, which is
released as often as useful; the live ar5iv pages change only with the regeneration for rc3, HTML and CSS together (DG 2026-12-31).

## 6. Process

- **Agents:** at most 12 at once (DG 2026-12-31), narrow and timeboxed. Only payload writers
  write, each on its own branch, worktree and cores. A reviewer before every merge, at most 2 fix rounds, then DG with the
  exact scenario.
- **Branches:** at most 8 open (DG 2026-12-22), not counting one whose pull request only waits for CI (DG 2026-12-31);
  one mechanism each, about 800 added lines or fewer, no source file shared between two open branches. New work starts
  from the newest `main`, and an open branch takes it in before each fix round and before its full tests (DG 2027-01-01).
  Each branch keeps one running list of its requirements, outside the repository, which every review extends and every
  fix round runs whole (DG 2026-12-31). Gates and the paper comparison run one batch at a time.
- **Git:** every change is a pull request from a fresh worktree, merged on green; never commit to `main`, never amend.
- **Issues:** the `resolve-issue` skill; a resolved issue is closed with a reply and a comment on our own issues needs no
  leave (DG 2026-12-30); any other public action needs DG's OK.
- **Safety:** one heavy workload at a time; 8 GB per conversion; arXiv sources only from the local archive in a fresh scratch directory;
  never touch the frontmatter holdout.
- **Public text:** no arXiv regression counts or lists, no private paths. On GitHub `#N` names an issue or a pull request
  only: our own document numbers are written "OD 1211", "KNOWN_PERL_ERRORS 1719" (DG 2026-12-30).
- **Docs:** say it once. Conclusions, not play-by-play; the main session keeps the work lists and this page. A task that
  outlives the day is a row; a question for DG goes to DG; nothing is planned in a file outside this map (section 1).
