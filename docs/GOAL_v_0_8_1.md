# Goal: v0.8.1

**The assignment (DG 2026-11-23).** Solve every task in row R's v0.8.1 list in [`SYNC_STATUS.md`](SYNC_STATUS.md), then the open
user-reported issues and pull requests, including every open `dginev/ar5iv` issue whatever its reach (DG 2026-11-28).
Work carefully and honestly: every claim backed by a run, every miss named.

Out of scope: [`WORKLIST_v0_8_2.md`](WORKLIST_v0_8_2.md) and [`LONG_TAIL.md`](LONG_TAIL.md) (tasks of fewer than 200 articles, or synthetic
only). v0.8.1 holds at most 1,000 points (DG 2026-12-11).

This page is the contract: the plan, what "solved" means, the bar for a release, the method and the standards. Where it
disagrees with DG's rulings, `CLAUDE.md`, [`parity/FIDELITY_CHARTER.md`](parity/FIDELITY_CHARTER.md) or
[`parity/OXIDIZED_DESIGN.md`](parity/OXIDIZED_DESIGN.md), those win and this page is fixed.

## Plan (2026-12-26)

0.8.0 was released on 2026-11-28, 0.8.1-rc1 on 2026-12-10, 0.8.1-rc2 on 2026-12-20.

1. **Full arXiv run** on `main` `871a28e0b`, started 2026-12-26 (DG), compared paper by paper with the run of 2026-11-30.
2. **Patch its regressions**: Fatals first, then lost text, then Errors. Finish the open branches beside it. No fleet
   change during the run except for a fault that breaks it.
   **Validity defects from the schema audit** (issue #1658, 2026-12-30) are patched in the same step, sorted by this
   page's own rule: (1) what loses content, panics or reports a wrong status; (2) shared mechanisms by reach — classes
   without the `ltx_` prefix, block elements in inline parents, C1 control characters, spans on equation cells; (3) the
   MathML Core points, table attributes and `mathvariant` (DG 2026-12-30: in v0.8.1; `menclose` in v0.8.2). The other
   issues are rows of the v0.8.2 list, each naming its issue. A fix is checked red/green from the issue's TeX file,
   then its page with the audit's validator, then in Chrome and Firefox where markup or CSS moves.
3. **2027-01-03: last day for a change to a shared mechanism** (DG 2026-12-25). What is not merged waits for v0.8.2.
4. **Second fleet update**, then a rerun of the papers with an Error or Fatal and of those that lost text.
5. **0.8.1-rc3, about 2027-01-06**; the date moves if the run shows something serious or the audit's shared
   mechanisms need it (DG 2026-12-30). Its checks start 2026-12-30:
   the bar below, plus the all-years comparison on older TeX Lives, the TeX Live manuals census and a recount of Fatals.
6. **0.8.1 final, about 2027-01-23**: rc3 with reviewed small fixes only.

Order inside the list: regressions and Fatals; then gaps that lose content or reach ≳ 500 papers; then approach-breakers;
then the rest. Easy items fill parallel slots in other files. A new small finding goes to v0.8.2 unless it is a
regression, a Fatal, or reaches widely. A batch of 3 points or fewer that fails its second review moves to v0.8.2, unless
it cures a regression, a Fatal or widely lost content (DG 2026-12-25).

## What "solved" means

A task ends in exactly one state, recorded in the pull request that closes it; its row is then deleted (DG 2026-12-04):

- **Fixed:** a red/green guard, the fix on `main`, its docs, its witnesses reconverted.
- **Ruled:** parity, out of scope or declined, with DG's words quoted and a witness or `_red.tex` kept.
- **Moved:** to v0.8.2, the long tail or a parked family doc, with its witnesses and the reason.

"All" is the count of open rows with their weight (1 easy, 3 medium, 5 hard) at zero. Report "X of Y remain", never "fixed" by
cluster coverage.

## The bar for a release

- On the exact head: `cargo nextest run --workspace` with 0 failed, clippy `-D warnings`, rustdoc, fmt, zero-error `--init` dumps.
- CI green on Linux and macOS, and the Windows full suite by dispatch.
- An all-years comparison on healthy papers: none worse in honest Errors, kept content or semantic markup; every changed
  paper classified.
- Performance: ≤ +0.5 % instructions:u per document, no superlinear cost.
- Docs current: changelog and OD/KPE fragments folded, the work lists, the `README.md` indexes.
- A reviewer's SHIP, then DG's go.

## Method: isolate, test, then fix faithfully (DG 2026-11-23)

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

## Standards

**Fidelity.** Read the Perl source first. Real TeX decides behaviour, pdflatex and tex.web decide numerics. A report, database
entry or memory is a claim: re-run it. A kernel command newer than the paper calls for a legacy dump, never a special case.

**Priorities.** Content > semantic markup > PDF fidelity; author content is never dropped. Every silent loss is fixed or
raises a diagnostic. A Fatal is fixed with all its siblings by one mechanism.

**Design.** Implement the rule the source has, at Perl LaTeXML's level of abstraction; better abstractions, no special-case
patches (DG 2026-12-25). A flag keyed on one file or package is a smell; a third patch of one shape becomes a shared mechanism.
Bindings precede raw loading and define a macro where its real definer does. One public name means the same in Perl, the
Rust macros and Rhai. The four dump-boundary rules of `CLAUDE.md` hold.

**Code.** No new `unsafe`, no FFI here (wrappers go to rust-libxml). Comments of at most 3 lines plus witnesses, which are never deleted. No `.py`
file in the repository. The binary reads only the host's TeX from disk.

**Tests.** Fixtures have 0 Errors and 0 Warnings unless pinned by count. Guards hold on every TeX Live or skip visibly. The full suite runs
on the committed tree before a comparison. CSS and MathML changes run the browser tests in Chrome and Firefox. A gap that stays open
becomes a `_red.tex` whose `moves:` names its row.

**Performance.** Algorithmic levers with byte-identical output, measured in instructions:u.

**Errors.** Every distinct Warning, Error and Fatal is emitted and counted once. An Error where TeX or Perl errs, unless ruled. A Fatal
stays Fatal; the error limit is not lifted (DG 2026-12-21). A panic is a bug. A severity change needs a census.

**HTML, MathML and CSS.** MathML Core only. `ltx_*` classes are a public contract. A CSS change is mirrored into ar5iv-css, whose releases
wait for DG.

## Process

- **Agents:** at most 4 at once (DG 2026-12-24), narrow and timeboxed. Only payload writers write, each on its own branch, worktree and
  cores. A reviewer before every merge, at most 2 fix rounds, then DG with the exact scenario.
- **Branches:** at most 5 open until rc3, one mechanism each, about 800 added lines or fewer.
- **Git:** every change is a pull request from a fresh worktree, merged on green; never commit to `main`, never amend.
- **Issues:** the `resolve-issue` skill; a resolved issue is closed with a reply, anything less needs DG's OK.
- **Safety:** one heavy workload at a time; 8 GB per conversion; arXiv sources only from the local archive in a fresh scratch directory;
  never touch the frontmatter holdout.
- **Public text:** no arXiv regression counts or lists, no private paths.
- **Docs:** say it once. Conclusions, not play-by-play; the main session keeps the work lists.
