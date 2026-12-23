# tools/

Utility scripts for development, triage, sandbox sweeps, kernel-dump
generation, schema work, and porting audits. Most are bash; a few are
Python or Perl. Run from the repo root unless noted.

## Skills (`.claude/skills/`) — the workflows these scripts plug into

Project skills capture the *judgement* around the scripts (what verdict to
trust, what trap to avoid); the scripts do the mechanical work. Invoke a skill
with `/<name>` or let it surface by description.

| Skill | When | Key scripts |
|---|---|---|
| `canvas-triage` | "Is this paper a genuine Rust bug or parity with Perl?" | `parity_check.sh`, `triage_failure.sh`, `first_error.sh` |
| `min-repro` | Reduce a confirmed failure to a minimal `.tex`/fixture | `bisect_repro.sh`, `first_error.sh` |
| `perl-port` | Faithfully translate/fix a binding from the Perl source | `audit_def_parity.py`, `audit_attrs.sh`, `audit_locked.sh` |
| `perf-check` | Measure performance / pick a profile / avoid settled dead-ends | `perf_compare.py`, `perf_phase_summary.py`, `run_perf_corpus.sh` |

## Quick lookup

| I want to … | Use |
|---|---|
| Classify Rust vs Perl on one paper | `parity_check.sh <arxiv_id>` |
| Triage a failing paper (test profile, backtrace) | `triage_failure.sh <arxiv_id>` |
| Bisect to a minimum repro | `bisect_repro.sh <arxiv_id> [canary]` |
| Extract first-error class from a log | `first_error.sh <paper.log>` |
| Run a stage sweep across N papers | `benchmark_canvas.sh --input-dir <dir> --stage N --stage-size 10000` |
| Aggregate stage-sweep results to TSV | `parity_stats.sh <stage_dir>` |
| Generate kernel dumps for ambient TL | `make_formats.sh` |
| Compile RNC → RNG schema | `compileschema.sh` |
| Generate HTML docs for a schema | `generate-scholarly-schema-docs --schema FOO.rnc --output DIR` |
| Run tests against TL2023 (CI parity) | `test_with_tl2023.sh` |
| Lint Claude Code memory tree | `claude_check_memory.py` |

## Categories

### Triage (paired with skills `canvas-triage`, `min-repro`)

- **`parity_check.sh`** — primary triage. Per-paper verdict: BOTH CLEAN /
  OUT-OF-SCOPE / REAL_REGRESSION / PERL_REGRESSION / Perl-capped / Perl-timeout.
  Reads `SANDBOX_DIR`; respects `TIMEOUT_SECS=180`.
- **`triage_failure.sh`** — phase-2 single-paper triage under test profile
  with `RUST_BACKTRACE=full`. `KEEP_TMP=1` preserves the extracted dir.
- **`bisect_repro.sh`** — coarse window-bisection from the first-error line,
  given an arxiv_id and optional canary pattern.
- **`first_error.sh`** — first non-cascade error class from a paper log,
  with source context.

### Sandbox sweeps (cortex_worker + post-sweep analysis)

- **`benchmark_canvas.sh`** — Phase-1 stage sweep. Auto-builds release
  `cortex_worker`; staged, resumable, structured logging. Tune
  `--workers`, `--timeout`, `MAX_RAM_KB` per machine.
- **`parity_stats.sh`** — TSV-emitting Rust-vs-Perl delta + verdict per
  paper from a completed stage directory.

### Build / setup

- **`make_formats.sh`** — generate versioned kernel dumps
  (`resources/dumps/{plain,latex}.YYYY.dump.txt` + `texlive.YYYY.version`).
  TL year detected via `kpsewhich -var-value=SELFAUTOPARENT` with
  `pdflatex --version` fallback. Run after checkout, TL upgrade, or
  whenever post-`\dump` engine state changes.
- **`compileschema.sh`** — RNC → RNG via `trang`, producing
  `latexml_core/resources/RelaxNG/LaTeXML.model`. (That tree lives inside
  `latexml_core`, not at the workspace root: `cargo package` cannot follow a `../`
  path, so each embedded tree moved into the crate that embeds it — see
  `docs/release/CRATES_IO_PUBLISH.md` B3b.)
- **`generate-scholarly-schema-docs`** — standalone HTML schema-doc
  tree (trang + `genschema_oxide` + `latexml_oxide --split`).

### Perl-porting audits (one-shot per binding migration; paired with skill `perl-port`)

- **`audit_attrs.sh`** — Perl→Rust attribute parity sweep
  (locked / bounded / scope / requireMath / robust).
- **`audit_def_parity.py`** — Perl `Def*` vs Rust `Def*!` macro-kind
  parity counter.
- **`audit_locked.sh`** — `locked=>1` parity.

### Performance (paired with skill `perf-check`)

- **`perf_compare.py`** — paired A/B comparison of two telemetry corpus
  runs (Δwall, Δphase_us).
- **`perf_phase_summary.py`** — per-phase rollups from telemetry JSONL.
- **`run_perf_corpus.sh`** — Tier A serial regression baseline runner.

See `docs/performance/PERFORMANCE.md` for the full perf-track methodology.

### CI parity

- **`test_with_tl2023.sh`** — run the test suite against a TeXLive 2023
  install (matching the sibling canvas-machine).
- **`artifact_check.sh <binary> notex|tex [<sha256>|<dumps dir>]`** — which
  format a shipped binary loads, and clean conversions on it: `notex` hides TeX
  (the embedded dump), `tex` gives a fresh format cache (the format built for the
  tree); both run `release_smoke.sh`. Every release leg and
  `release-platform-check.yml` run it (docs/release/RELEASING.md).
- **`release_dumps.sh pack|verify|loaded`** — the format dumps a release embeds, from the job that builds them
  (`release-dumps.yml`) to those that embed or test them. Its packages: `ci_apt_suite.txt`, read by
  `ci_apt_install.sh @<list>`. Self-test: `release_dumps_test.sh`.
- **`texlive_compat.sh <binary> <year>`** — both `--init` runs clean, then `artifact_check.sh tex`, on the TeX Live on
  `PATH` (`texlive-compat.yml`, which pulls its images with `docker_pull_retry.sh`).
- **`texlive_formats.sh <binary> <year> <dir>`** — the first half of it: the year on `PATH`, and its two formats built clean.
- **`texlive_suite.sh <year> <k>/<n> <archive dir> <out dir>`** — one share of the full test suite on that year, from a
  `cargo nextest archive`; **`texlive_suite_report.py check|write <year> <results dir>`** — its verdicts against the list
  `texlive_compat_known.<year>.txt`, or that list made from them (docs/BUILDING.md).
- **`free_runner_disk.sh`** — removes unused toolchains from a GitHub runner before it pulls a TeX Live image.
- **`release_binary.sh <tag> <target> <dir>`** — a release's binary for one platform, checked and unpacked.
- **`release_assets.sh <tag> <dir>`** — the 17 files a release publishes are there and match the sums their build legs
  took; lists them for the publish step (`release.yml`).
- **`container_smoke.sh cli|worker <image>`** — `docker run` of a published image on a PDF and an EPS figure
  (`docker.yml`).
- **`check_workflows.py [-v]`** — every link between the workflows' jobs: `needs`, `inputs`, `outputs`, artifacts,
  scripts, permissions, one TeX Live setup on Windows. It also evaluates what a release decides: the publishing job's
  and `CI success`'s verdict on every result of every job, for a final, an RC and a rehearsal. Needs PyYAML and
  `jq`. Its red cases, and those of the scripts above but `release_dumps.sh`, are in `release_scripts_test.sh` (run by `lint.sh`).
- **`release_frontend_flags.sh`** — sourced before a release build's
  `cargo build` (`make_release.sh`, the Dockerfile): on a nightly rustc it adds
  `-Zunstable-options --jobs-frontend=1`, a one-thread frontend for a
  reproducible binary; on stable it does nothing.

### AI agent tools (`claude_` prefix)

- **`claude_check_memory.py`** — lint
  `~/.claude/projects/<slug>/memory/` for broken `[[link]]` /
  `(file.md)` refs, orphan files, `MEMORY.md` budget overrun (200
  lines), stale `\cs` claims. Per-contributor; portable across
  machines via auto-derived slug. Run periodically or `--strict` in
  pre-push.

### Reference / one-shot

- **`compile_metrics.pl`** — Bruce Miller's upstream TFM compilation
  tool (Perl). Kept for cross-reference; not used in normal builds.
- **`convert_metrics.pl`** — one-shot converter from Perl
  `StandardMetrics.pm` to Rust `standard_metrics.rs`. Job done;
  preserved for archaeology.

## Conventions

- **`claude_<name>.<ext>`** — tools that only operate on Claude Code
  local state (e.g. memory tree). Sibling machines / human
  contributors don't run these.
- Everything else is general-purpose; both humans and AI agents use
  the same triage / sweep / build tooling.
- Scripts assume they're invoked from the repo root unless their
  header says otherwise.
