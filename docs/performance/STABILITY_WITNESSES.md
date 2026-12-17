# Stability & Optimization Witnesses

> **Living worklist** (not a dated snapshot). Tracks specific arXiv papers that
> are valuable witnesses for *reliability* (timeout / OOM / panic / hang) and
> *performance* (wall-time, peak RSS) — as distinct from plain correctness
> errors (which live in `SYNC_STATUS.md`). Goal per user directive (2026-05-29):
> *"improve in ALL aspects … find root causes, develop careful best-practice
> solutions, be faithful to the original Perl LaTeXML."*
>
> Re-measure with the **current `--release` binary** before acting — sweep
> failure records are often stale. Classify each witness Rust-only vs SHARED by
> gating against Perl (`--path=$HOME/git/ar5iv-bindings/bindings
> --preload=ar5iv.sty`), measuring **both** wall-time and peak RSS
> (`/usr/bin/time -v`).

## Cluster A — peak RSS in post-processing on large-math documents (PRIMARY)

**Symptom.** Documents with thousands of math elements complete correctly
single-threaded but consume **1.4–3 GB peak RSS** during post-processing
(MathML[Presentation] + MathML[Content] generation, then XSLT). Under the
parallel canvas sweep (8–20 workers × 2–3 GB), this exhausts RAM → the worker is
OOM-killed (recorded as `FATAL_134` "out of memory") or exceeds the 120 s
worker timeout under memory pressure (recorded as `TIMEOUT`). The engine
(digestion) itself finishes cleanly — the cost is entirely post-processing.

**Witnesses** (current release binary, `--timeout 0`, single-threaded):

| Paper | maths | wall | peak RSS | status | sweep record |
|-------|------:|-----:|---------:|--------|--------------|
| 1901.10171 | 18829 | 49 s | **3.06 GB** | clean | stage_77 TIMEOUT |
| 1906.06650 |  3751 | 68 s | **2.89 GB** | clean (143 warn) | stage_80 TIMEOUT |
| 1905.00087 |  5297 | 57 s | **2.54 GB** | clean (1 warn) | stage_79 TIMEOUT |
| 1810.11713 |  4389 | 51 s | **2.39 GB** | clean | stage_75 TIMEOUT |
| 1902.03551 |  6122 | 36 s | 1.42 GB | clean (311 warn) | stage_77 TIMEOUT |
| 1902.05175 |  3870 | 20 s | 2.90 GB | clean (now) | stage_78 FATAL_134 (was OOM) |

**Root-cause hypotheses (to confirm — needs Perl RSS baseline, in flight):**
1. **XSLT input duplication.** `latexml_post/src/xslt.rs:286` does
   `doc.get_document().dup()` (`xmlCopyDoc`, full DOM deep-copy) before
   `transform`, because the libxslt-crate `transform()` consumes its source by
   value. On a multi-GB DOM this transiently *doubles* peak RSS. Perl's
   `LaTeXML::Post::XSLT` (`XSLT.pm:79`) passes `$doc->getDocument` directly to
   `transform` — no pre-copy. **Candidate fix:** avoid the deep dup (transform a
   moved/borrowed handle, or free the source tree before the result is
   serialized). Must stay faithful: Perl keeps the original doc alive only
   because libxslt copies internally; verify the crate's ownership model first.
2. **MathML duplication.** Both pMML and cMML are generated for every math
   (XMDual content+presentation), so a 18829-math doc holds ~2× the math node
   count of the source. Check whether Perl prunes/shares more aggressively, or
   whether we retain the parsed XMath alongside both MathML branches.
3. **`xsltMaxDepth` not set.** Perl sets `XML::LibXSLT->max_depth(1000)`
   (`XSLT.pm:48`); our binding leaves libxslt's default (3000). This is about
   recursion *depth*, not breadth RSS, so it won't fix this cluster — **but it
   is a faithful, independent stability port** (prevents runaway-recursion OOM
   on pathological nesting where Perl aborts gracefully). `libxslt-0.1.3`
   exposes `xsltMaxDepth` as a raw mutable static (`bindings.rs:15`); set it
   once alongside `register_exslt()`.

**Decision rule.** If Perl's peak RSS on these is ≪ Rust's, it's a Rust-only
memory bug → fix hypotheses 1/2. If Perl is comparable (2–3 GB), the docs are
inherently heavy → the OOM is sweep RAM-contention, addressed by worker-count /
per-worker-RSS-cap config (not an engine bug), though hypothesis 1 still helps.

### RESOLVED 2026-05-29 — memory is SHARED-inherent; Rust massively faster

Perl baseline (`/usr/bin/time -v`, same main, 600 s cap):

| Paper | Rust time / RSS | Perl time / RSS | verdict |
|-------|-----------------|-----------------|---------|
| 1810.11713 | 51 s / 2.39 GB | **>600 s (TIMEOUT) / 2.03 GB** | Rust >11× faster; RSS comparable |
| 1902.03551 | 36 s / 1.42 GB | 319 s / **1.43 GB** | Rust ~9× faster; RSS **identical** |

So the peak RSS (~2–2.4 GB) is **SHARED / inherent to the document size** (an
18829-math DOM held as source + pMML + cMML + HTML result), NOT a Rust-only
bug — Perl holds a comparable tree and is **far slower** (couldn't finish
1810.11713 in 10 minutes; Rust did it in 51 s). **The sweep `TIMEOUT`/`FATAL_134`
records on this cluster are therefore RAM-contention / wall-budget artifacts of
running many ~2.4 GB papers concurrently under a 120 s cap — not an engine
defect.** Engine verdict: healthy and surpassing Perl on these.

**Landed (faithful, verified `cargo test` rc=0, identical output):**
- **`xsltMaxDepth = 1000`** (hypothesis 3) — faithful port of Perl
  `XML::LibXSLT->max_depth(1000)`; graceful abort instead of stack-overflow OOM
  on pathological recursion. `latexml_post/src/xslt.rs`. Effective in the
  statically linked (`LIBXSLT_STATIC`) release binaries only since 2026-09-26:
  until then the write went through `dlsym`, which does not see a statically
  linked global, so they ran at libxslt's 3000 (WISDOM #56).
- **`dup()` → Rc `clone()`** (hypothesis 1) — drops the transform-time deep DOM
  copy; measured **−120–130 MB/paper** (3.06→2.93, 2.89→2.76, 2.54→2.42 GB) with
  byte-identical output. `latexml_post/src/xslt.rs`.

**Remaining (optional, would SURPASS Perl — not a parity gap):** hypothesis 2
(pMML+cMML duplication) is the bulk of the ~2.4 GB. Perl also keeps both
branches, so trimming it is a beyond-Perl optimization, not a bug fix; defer
unless the heavy-doc OOM tail justifies it. The operational mitigation for the
sweep is per-worker RSS budgeting / fewer concurrent workers on the heavy tail
(see [[feedback_worker_sweep_parallelism]]).

**Concrete next-step (needs a focused session + real heap profiling).** Don't
guess at the 2.4 GB — measure it. Recommended: run one witness (e.g.
1902.05175, 3870 maths, 2.9 GB) under `heaptrack` (or valgrind massif) on the
release binary, and read the peak-RSS allocation tree. Likely suspects to
confirm/refute, in order: (a) the pre-XSLT document still carrying all source
`ltx:XMath` trees alongside both MathML branches (3× math node count fed to
XSLT) — check whether our XMath unlink (`latexml_post/src/mathml/mod.rs:1213`)
fires for every math and matches Perl's keep/drop policy (Perl associates the
generated node with the source XMath but the default non-parallel path does not
retain XMath in the serialized HTML); (b) the core `arena` string interner
retaining every interned string for the whole run; (c) libxml DOM overhead per
node. Only after the profile identifies the dominant allocator should a fix be
attempted — and it must stay faithful (match Perl's XMath retention semantics,
not merely prune to save bytes).

## Cluster B — xy-pic via raw `\@@input xypic` (SHARED, not memory)

1810.09054, 1903.02279 were recorded as TIMEOUT but the **current** binary fails
them fast (~1.2 s, ~128 MB) in digestion with ~109 xy-pic errors
(`\xymatrix`/`\xyrequire`/`\lx@xy@*`/`\frm@*` undefined). These load xy via
`\csname@@input\endcsname xypic` — **SHARED**: Perl also fails (`\xyoption`/`\ar`
undefined + closed-mouth, see `SYNC_STATUS.md` 2026-05-29 re-mine). Not a memory
witness; tracked here only to explain the stale TIMEOUT records.

### Witness 1402.1906 — large amsbook + xypic, never_completed (2026-06-26)

26k-line `amsbook` with `xypic`/`emlines`/`psboxit`, 14841 maths. cortex
`Status:conversion` = **never_completed_with_retries** (exceeds the 240 s lease);
fatal in BOTH the pre- and post-`parity-followups` 10k runs (NOT a regression).
Perl = **error** (so genuinely Rust-worse). Local maxperf-cortex standalone: the
**core** finishes ~108 s (14841 Maths) then **XSLT** runs >150 s (killed ~260 s).
An OUTLIER vs Cluster A — slow for its math count (1901.10171 has MORE maths,
18829, in 49 s TOTAL), so it is NOT pure node-count: the combination of xypic
(Cluster B core cost) + a very large book DOM + the dual pMML/cMML XSLT
(hypothesis 2) compounds. The dup() lever (hypothesis 1) is already fixed, so the
XSLT cost here is inherent transform time, not the deep-copy. Deferred to a
dedicated perf session (xypic core + XSLT/MathML-doubling); deep, low-breadth.

## Cluster C — engine-phase slowness (RESOLVED — not a hang)

1810.05230 (stage_75 TIMEOUT) was recorded hung in the **Building** (engine)
phase. Current release binary: **completes in 47 s / 0.81 GB / clean** (86
warnings). It was debug-profile + sweep-contention slowness under the 120 s cap,
not an engine hot loop. No fix needed.

## OOM witness 1902.05175 (RESOLVED — contention, not a bug)

The one fresh-stage `FATAL_134` (recorded "out of memory" during post/XSLT):
current release binary **completes in 19.8 s / 2.90 GB / clean**. The 2.90 GB is
the inherent large-doc peak (Cluster A); the OOM was parallel RAM-contention in
the sweep, not an engine defect.

**Net:** the entire fresh-stage (75-81) hard-fail bucket is either SHARED-heavy
(resource contention on inherently-large docs — Rust faster than Perl, comparable
RSS) or SHARED-error (xy-pic via `\@@input`). No genuine Rust-only engine defect
remains in it. Engine + post-processor verdict: healthy.

## Cluster D — custom plain-TeX `\line`/picture width-loop (SHARED hang; Rust aborts gracefully)

**Witnesses:** `math0102053`, `math0102089`, `math0212126` (all `canvas_3_failures_
sandbox/all_failures.txt`, originally classified OOM). All are plain-TeX papers
(`\magnification`, no documentclass) that **inline their own copy of the LaTeX
`picture`/`\line` code** under private names — `\droite`/`\@sline`/`\@whiledim`
(math0102053 L123-158). The diagonal-line routine `\@sline` draws a sloped line by
repeating a line-font glyph box:

```
\setbox\@linechar\hbox{\@linefnt\@getlinechar(\@xarg,\@yyarg)}%   % \@linefnt = linew10
\@whiledim \@clnwd <\@linelen \do {... \advance\@clnwd \wd\@linechar}%
```

The loop advances `\@clnwd` by `\wd\@linechar` each turn. **LaTeXML is not a
typesetter**: it does not compute real TFM box metrics for an `\hbox{\font <char>}`,
so `\wd\@linechar` is **0** → `\@clnwd` never grows → the `\@whiledim` loop never
terminates, appending boxes until memory is exhausted. (`linew10.tfm`/`line10.tfm`
DO exist in texmf, but neither engine reads glyph widths from them — this is a
shared architectural limit, not a missing-font issue. The
`Info:fontmap:line Couldn't find fontmap for 'line'` line is a downstream symptom.)

**SHARED, confirmed:** Perl `latexml` on math0102053 runs **unbounded** — measured
71 s → 107 s with RSS climbing 1.1 GB → 1.57 GB, still at the same `line 1405 col 7`,
no termination. **Rust is strictly better:** its `Fatal:Timeout:MemoryBudget` guard
aborts gracefully at RSS 4500 MB (rc=3, one fatal) instead of growing without bound.
This is the correct behavior for an unsatisfiable typesetting loop — neither engine
can render these custom pictures without real box metrics, and the standard LaTeXML
`\line` binding (which sidesteps the loop) is bypassed by the document's private
`\droite`. **Not a Rust-only defect; no parity fix.** A faithful "make it terminate"
fix would require giving `\font`-declared glyph boxes real TFM widths — a beyond-Perl
typesetter feature (Perl hangs identically), high-risk, deferred. The graceful abort
is the right floor.

(The other `all_failures.txt` records re-tested 2026-05-31 on the current binary:
3 `FATAL_139` segfaults → all clean rc=0 (stale transients); `math0104252`/
`math0203082`/`gr-qc0209055`/`gr-qc0301024` OOM/TIMEOUT → all clean rc=0 (stale);
`hep-ph0012156` (12,778 maths) → graceful OOM-abort under 6 GB ulimit, Cluster A
inherent-large-math. No genuine Rust-only defect in the batch.)

## Cluster E — tikz/pgf path-processing memory blowup (✅ FIXED 2026-06-20)

> **ROOT-CAUSED + FIXED 2026-06-20 (`pgfmath_code_tex.rs`, `\pgfmathsetlength`).**
> The blowup is a **non-terminating pgf decoration automaton** (`decorations.text`
> / `text along path`), not "pgf allocates more than Perl". The automaton walks the
> path consuming `width=+.5\wd\pgf@lib@dec@text@box` per state and terminates when a
> state's width exceeds the remaining distance (`switch if … to final`); the
> end-of-text trick sets the box to `\wd=16383pt` for a huge final advance. The move
> is applied via `\pgfmathsetlength\pgf@decorate@distancetomove{\pgf@decorate@width}`
> — where `\pgf@decorate@width` is a **macro** expanding to `+.5\wd\box`. Rust's
> native `\pgfmathsetlength` tested the **raw** first token for the `+` glue/native
> fast-path (which alone can read `\wd<box>`; pgfmath's expression parser returns 0
> for box registers, same as Perl & pdflatex). The raw token was the macro, not `+`,
> so it fell to pgfmath → `\wd`→0 → **move 0 → remaining-distance never decreased →
> infinite loop placing boxes → RSS runaway**. Fix: **expand the argument before the
> `+` test**, so the macro-delivered `+.5\wd\box` takes the native path (pdflatex
> ground truth: `\pgfmathsetlength\d{+.5\wd0}` = 3.75pt = .5×7.5pt). Confirmed
> against all four gate witnesses (no more `MemoryBudget`):
> 1709.07916 8.2s/272MB · 1912.13052 5.4s/759MB · 2004.14791 3.1s/490MB · 1312.6499
> 2.7s/304MB clean · 2110.08101 0.5s/171MB. Suite 1459/0, clippy clean. Minimal
> repros + diagnostic trace tooling in `~/scratch/{rss_1709,pgfmath_box}`. The
> residual per-paper errors (`\smartdiagramset`, `\thref`, `\weight`, …) are
> unrelated missing-macro issues, not the RSS cluster.

The diagnostic record below is retained for context.

**Witness:** `2110.08101` (third-batch canvas, `Fatal:Timeout:MemoryBudget RSS 4500 MB`).
**Differential (2026-06-08, current binary + release):** Perl **completes** (1 error) on the
same paper; Rust blows the 4500 MB RSS cap → RUST-ONLY. The blowup is while digesting
`FIG/Flow_Chart.tikz` (a `pgfcircflow` flowchart) at line 112 — a `\draw[-latex, rounded
corners=10pt] (block4) -- node{…} (com2) |- (block10);` path (the `|-` H-then-V path op).
No `\foreach`/loop in the file (121 lines), so it is not a loop explosion — Rust's pgf path/
coordinate machinery allocates far more than Perl (`arena:strings_allocated 220193` before the
cap). Only ~4 of ~37 `MemoryBudget` fatals are tikz-related (the rest are diverse "regular
`.tex`" blowups, sampled mostly SHARED), so this is a minority cluster. DEFERRED — deep pgf/tikz
internals; needs a focused profile of pgf path-op allocation vs Perl. Sibling of the pgfplots
`symbolic x coords` Rust-only case (SYNC_STATUS.md differential-sweep note).

**More witnesses (2026-06-20, from the 3-sandbox `PERL_VS_RUST_FATAL_ANALYSIS` gate — moved
here from the SYNC_STATUS correctness gate, as these are perf/RSS not correctness):**

| Paper | Perl | Rust | peak RSS | locus (from cortex.log) |
|---|---|---|---|---|
| 1709.07916 | ok   | Fatal MemoryBudget | 4500 MB (cap) | `tikzpicture` in a `figure`, pgfplots `compat` mode |
| 1912.13052 | warn | Fatal MemoryBudget | 4500 MB (cap) | pgf/tikz digestion |
| 2004.14791 | warn | Fatal MemoryBudget | 4500 MB (cap) | pgf/tikz digestion |
| 1312.6499  | warn | Fatal MemoryBudget | 4500 MB (cap) | pgf/tikz (was TokenLimit→MemoryBudget) |

All four hit the **deliberate 4500 MB per-worker RSS fuse** (a fleet-safety mechanism Perl
*lacks* — Perl uses unbounded RAM, so "Perl ok" partly reflects the absence of a cap, not lower
usage). Diagnostic tell on 1709.07916: `gullet:progress 7784` (LOW) with 4.4 GB RSS ⇒ **not** a
token-loop explosion but memory-heavy per-op pgfplots allocation (coordinate/path/plot data),
matching the 2110.08101 path-op profile above. They do **not** reduce to small repros (basic
pgfplots/tikz convert cleanly in both engines). **FIXED 2026-06-20** — see the banner at the
top of this cluster (the `\pgfmathsetlength` expand-before-`+` fix); all four now convert
without `MemoryBudget`. The earlier "deep pgf allocation vs Perl" hypothesis was wrong: it was a
single decoration-automaton non-termination bug.

## Cluster F — xint raw-load runaway native recursion → stack-overflow SIGABRT (✅ FIXED 2026-06-20 — no crash; ✅ fast-fail depth guard 2026-06-30)

> **FAST-FAIL DEPTH GUARD LANDED 2026-06-30 (`gullet.rs`, top of `read_x_token`).**
> The "possible future refinement" flagged below is done: a lean thread-local
> depth counter (`ExpandDepthGuard`, ~30 lines) at the top of `read_x_token`
> bounds expansion-recursion DEPTH (= `read_x_token` re-entrancy, which covers
> every recursion edge — macro invoke, `\csname`/`\number`/`\romannumeral`
> primitive re-expansion, number-argument reading). Past the cap (default
> **12_000**, env `LATEXML_EXPAND_DEPTH_LIMIT`, `0` disables) it raises a graceful
> `Fatal:Timeout:Recursion` in milliseconds instead of grinding to the watchdog /
> RSS fuse. Measured: a self-referential `\csname a\a\endcsname` runaway that
> WITHOUT the guard hit the RSS fuse at **6.5 GB / 1.5 s / exit 137** now Fatals at
> **145 MB / 0.10 s**. Calibration: legit expansion-nesting depth is ~6–20 on real
> docs (t1, si.tex, si.tex+NODUMP raw-loading expl3), so 12_000 is a ~600× margin;
> full suite **1503/0** unchanged (zero false positives). `maybe_grow` (below) stays
> — it grows the stack; this only caps the depth. A lean version was chosen over a
> heavily-instrumented one to keep the gullet hot path readable/cheap.

## (historical) SIGABRT crash fix

> **FIXED 2026-06-20 (`gullet.rs`, `read_x_token` `Outcome::Invoke`).** Wrapped the
> per-expansion `defn.invoke(false)` call in the stack-growth guard (default
> 256 KiB red zone, 8 MiB segment) — the same idiom as the recursive tree walks in
> `document.rs` / the math parser. All three sites now go through the single
> configurable `latexml_core::stack_guard::maybe_grow` (params tunable via
> `LATEXML_STACK_RED_ZONE_BYTES` / `LATEXML_STACK_SEGMENT_BYTES`, or
> `stack_guard::set_*` for a future CLI flag). Every deep gullet-recursion cycle
> passes through this point (~every ≤10 frames, ≪ the red zone), so the native
> stack grows ahead of the recursion. The
> SIGABRT is **gone**: 1804.01117 now exits **124 (graceful wall-clock timeout)**
> instead of **134 (SIGABRT)** — it degrades gracefully like Perl (which fails-soft
> to an empty doc) rather than crashing the process. `maybe_grow` is *transparent*
> (it only provides more stack; it never changes results), so the full suite stays
> **1459/0** and a math-heavy perf spot-check is unchanged (calculus.tex 0.57s,
> aastex631_deluxetable.tex 0.69s). This is a *robustness* win, not a coverage one
> — the paper still doesn't convert (times out, as it does in Perl). A faster
> fail-soft (a Perl-`$MAXSTACK`-style depth-guard that *bails* instead of growing,
> so it doesn't spend the full timeout window) remains a possible future
> refinement, but the crash — the actual defect — is resolved.

The diagnostic record below is retained for context.

**Witness:** `1804.01117` (under the ar5iv profile / `INCLUDE_STYLES=true`, the
cortex path).

**Differential (2026-06-20, matched configs — Perl `--includestyles` ⇔ Rust
`--preload=ar5iv.sty`):** **neither engine converts the paper** — both raw-load
the xint engine (`xintexpr`→…→`xinttrig`) and fail. Perl **fails soft**: 39
errors via its `$MAXSTACK=200` recursion guard (`Core/Stomach.pm:169-178`
`invokeToken` "Excessive recursion(?)"), exits 0 with a **39-byte EMPTY**
`<document/>`. Rust **fails hard**: **stack overflow → SIGABRT (exit 134)**,
overflowing the conversion thread's **256 MB** stack (`latexml_oxide.rs:327`) — so
the recursion is genuinely *runaway* (Perl finishes the same work in 2.74s). The
overflow is in an xint-triggered gullet expansion: repeated
`read_number`/`\the` over `\XINT_expr_var_!` error tokens (xinttrig lines
~9253-9259) then `fatal runtime error: stack overflow, aborting`.

**Not** reproducible from a minimal `\usepackage{xintexpr}` ar5iv repro (that
completes with 8 errors); needs the full-paper tikz+xint cumulative context. NB
this is a *newer* symptom than the prior SYNC_STATUS record (bounded "FATAL at the
100-error cap" + pgffor self-ref) — intervening engine changes shifted it from a
bounded error-cap to an unbounded native recursion.

**Exact recursion cycle (gdb backtrace at SIGSEGV, 2026-06-20).** Period ~10
frames, driven by *number-argument reading* — NOT direct self-reference (so the
existing `expandable.rs` self-ref guard correctly does not fire):

```
read_number (gullet.rs:2018) → read_normal_integer (2062) → read_digits (2529)
  → read_x_token (908) → Expandable::invoke (expandable.rs:139)   [a tex_macro]
    → Parameters::read_arguments (parameter.rs:602) → Parameter::read (328)
      → base_parameter_types Number-reader (base_parameter_types.rs:169)
        → read_number ↺   (also via etex: etex_readexpr etex.rs:51/67/84
                            → read_value gullet.rs:1834 → read_x_token ↺)
```

i.e. an xint number-argument macro whose Number argument is read by expanding the
next number-argument macro, ~25 000 levels deep (×~10 KB/cycle ⇒ ~256 MB). Perl
survives because its `$MAXSTACK=200` `invokeToken` guard fires, Fatals, and is
caught → the 39-byte empty doc; Rust has no equivalent guard on this gullet path.

**Priority: low (reliability hardening, not a parity win)** — fixing the crash
would only make Rust fail-soft (empty doc) like Perl, NOT actually convert the
paper. **Faithful fix:** a Perl-style recursion-depth guard at the
`read_x_token`/`Expandable::invoke` chokepoint (a cheap thread-local depth counter
with an RAII dec — this path is hot, ~350k invokes in si.tex, so keep it a single
`usize` compare) that raises a Fatal-style recoverable error (propagated via the
existing `?`/Result chain, like `stomach::check_timeout`) before the 256 MB
overflow. **The threshold MUST be calibrated corpus-wide, not guessed:** between
the legitimate max expansion-nesting depth across real arXiv (normally ≪ a few
hundred) and the ~25 000 overflow — too low silently false-positive-Fatals a
legitimately deep paper (a coverage regression the 1459-test suite alone won't
catch); too high never prevents the crash (~5–10k is the plausible window). So a
dedicated session should first *measure* the depth distribution over a corpus
slice, then pick the limit, add the guard, and validate against the full suite
**plus** an arXiv slice. The cycle + chokepoint above make the implementation
straightforward; only the calibration is open work. Distinct from Cluster A's
*memory* (RSS-cap) blowups: this is *stack* (recursion-depth) exhaustion.

## Cluster G — vbox `\ht` was `\hsize`-invariant (GENUINE Rust-only) — ✅ FIXED 2026-06-22

**Witness `1707.02464`** (fatal/Timeout/Convert): a custom `\narrow` macro line-fits
a paragraph by shrinking `\hsize` 1pt at a time, looping `\ifdim\ht\tmpbox=\tmpdim
\repeat` — expecting `\ht` to grow as the paragraph wraps to more lines. Rust's vbox
`\ht` did NOT depend on `\hsize`, so the loop never terminated → `Fatal:Timeout` at
the 60s watchdog (Perl 0.8.8 completes in 11.76s, 10 errors). Not env, not parity.

**Root cause:** a FRAME-ORDERING bug in `predigest_box_contents_in_mode`. Rust used
TWO frames (the mode frame + a body-group frame from `invoke_token(T_BEGIN)`); the
body's `}` popped the body-group frame — restoring the OUTER `\hsize` — BEFORE the
repack captured it, so every implicit vbox paragraph wrapped at the outer width. Perl
uses ONE frame: `endMode` repacks (inner `\hsize` still in scope) THEN pops. (The
`\hsize`-aware line-break machinery `compute_boxes_size_lines` was already correct.)

**Fix (`7545e07fd6`), three parts:** (a) for `mode.ends_with("vertical")`, a faithful
port of Perl `readBoxContents` (TeX_Box.pool.ltxml L139-160) — one mode frame, a loop
that STOPS at the matching `}` unprocessed (`level >= get_frame_depth()`), then
`end_mode` repacks-then-pops (captures the inner `\hsize`); hbox/math keep the old
`invoke_token(T_BEGIN)` path. (b) a brace-wrapping `reversion` on `VBoxContents` (the
rebuilt `List::new(boxes)` lost the group `{}` → `\vbox{a}` reverted to `\vbox a`).
(c) `\@@tabular` marks its result box `mode=internal_vertical` (like `\halign`,
tex_tables.rs:312) so a containing `\vbox`/`\vtop`'s repack SKIPS it per-item instead
of wrapping it to `\hsize` (was sizes_test 37→469.75pt) — no content-shape gate
needed. 1707.02464 now completes ~4.8s with 10 errors = local Perl (byte-identical).
Full suite 1467/0; clippy clean. graphrot.xml re-baselined (rotated `\rotatebox` dims
shift, mostly toward Perl, e.g. angle=0 height 32.5→30.0 vs Perl 27.4; pre-existing
font-metric / p{}-port divergences remain).

**Also UNBLOCKS the global p{}→VBox port** (SYNC_STATUS 1610.00974 step-3): the same
`\hsize`-aware wrapping now applies to p{} cells (`\vtop`/VBoxContents). Applying that
port — now viable — is what fixes the p{} block-content correctness bug 1510.07685
(`<ltx:itemize> isn't allowed in <ltx:p>`). The earlier failed attempts (naive loop
regressions, the content-shape gate that re-broke Cluster G) are in git history.


## Cluster H — digest-runaway → fatal after ~100s, 0 formulae — ✅ ALL RESOLVED 2026-07-20

Surfaced by mining the 2605+2606 `telemetry.json` (`ARXIV_PERFORMANCE.md`
"Corpus-wide phase budget 2026-07-10"): the **worst wall-time tail is a reliability
cluster, not a perf one.** Four of the top-8 slowest papers spend 100s+ in the
**digest** phase, emit **zero formulae**, then terminate **fatal** — a pathological
digestion loop that burns ~100s before dying (fatal `mean_wall` 13s vs `no_problem`
4.5s; fatal P99 wall 98s, driven entirely by this population).

**TRIAGED 2026-07-10** (current `--release` binary + same-host Perl 0.8.8, ar5iv
preload, per `canvas-triage`). The four witnesses share the *signature*
(digest-runaway → fatal, 0 formulae) but have **three distinct root causes** — this
is NOT one bug, and NOT a watchdog opportunity:

| Witness | Perl (same host) | Rust root cause | Verdict |
|---|---|---|---|
| `2605.23849` | 52.7s, **3 errors** (does NOT recover — `\@arraycr` is simply undefined in Perl, so it *skips* the construct) | ✅ **FIXED 2026-07-20.** Was: `\kbordermatrix` does `\let\\\@arraycr`, and Rust — unlike Perl — inherits the **real kernel `\@arraycr`** from the latex.ltx dump; its ``align_state`` brace/`$` trick is only valid under a real `\halign`, so it re-opened an inline-math frame the alignment could not balance → `Attempt to close a group that switched to mode math` → `Fatal:Timeout:IfLimit` at ~95–107s, 0 formulae. Fix = retract `\@arraycr` → `\lx@alignment@newline`, mirroring Perl's existing `\@tabularcr` retraction | was GENUINE-RUST-ONLY; **now surpass-Perl**: 1.9s / **0 errors** / 985 formulae vs Perl 52.7s / 3 errors (same 985 Math, 8 XMArray) |
| `2606.21610` | too_many_errors, **1.1s** | ✅ **FIXED 2026-07-20.** Not "expansion past EOF" — a **stale `def_autoload` trigger**: `\documentclass` runs inside the `\IfFileExists` group, so the class's macros pop with the group while `<pkg>.sty_loaded` (global) survives, and the trigger re-emits *itself* silently forever | now **0.203s**, bounded `Fatal:TooManyErrors:MaxLimit(100)` — Perl's verdict, **5× faster** |
| `2605.21013` | too_many_errors, **1.9s** | ✅ **FIXED 2026-07-20 by the same one-line `def_autoload` guard** — it was NOT a separate mechanism from 2606.21610, despite the different limit (IfLimit vs TokenLimit) | measured 43.1s → **0.203s**, same bounded verdict — **~10× faster than Perl** |
| `2606.13482` | rc=124 at **281 s** (timeout-killed) | fatal at **4 s** (was 99 s — also collapsed by the 2026-07-20 `def_autoload` fix; the paper is still unconvertible) | **PARITY** (both pathological; Rust now fails ~70× faster) |

**Verdict — BP-4 (no-progress watchdog) is RETIRED as a "beyond-Perl perf win."** It
would have aborted `2605.23849` (now fixed at the root, and note the premise was
partly mis-stated: Perl does not "convert it cleanly", it skips the construct) → a
strict regression. **All three genuine issues are now FIXED (2026-07-20), and the
"three distinct root causes" reading turned out to be two:** items 1 and 3 were the
same `def_autoload` bug despite presenting at different limits (TokenLimit vs
IfLimit) and from different-looking triggers. Worth remembering — the limit a
runaway trips says nothing about its cause.
1. **Stale `def_autoload` trigger** (2606.21610 *and* 2605.21013) — ✅ **FIXED
   2026-07-20**. The earlier reading ("`\IfFileExists`-before-`\documentclass` →
   expansion spins past EOF in a recovery state") was **wrong**: `\IfFileExists`
   being undefined is incidental, and nothing reads past EOF. What actually happens
   is that its `{…}` arm makes `\documentclass` run **inside a group**, so the
   class's macros pop with the group while `<pkg>.sty_loaded` (assigned globally)
   survives — leaving the autoload trigger as the CS's only definition, re-emitting
   *itself* with no `Error:` (hence never reaching `too_many_errors`). Fix in
   `latexml_engine/src/tex.rs`: when the CS that fired the closure IS the trigger,
   clear it globally and take the bounded undefined path. 42.9s→0.203s and
   43.1s→0.203s, both landing on Perl's own verdict 5–10× faster. Guard
   `tests/100_stale_autoload_no_runaway.rs`. Note this does **not** touch the
   `read_balanced` unbalanced-group family
   ([[ar5iv-only-failure-xint-readbalanced-group-leak]]) — that stays open, it was
   simply never this witness's problem.
2. **`\halign`-in-math cascade** (2605.23849) — ✅ **FIXED 2026-07-20**, and it was
   **not** deep alignment surgery. Full record:
   [`../archive/known_crashes/kbordermatrix_halign_math/`](../archive/known_crashes/kbordermatrix_halign_math/README.md)
   (its reproducer's `kbordermatrix.sty` is local only, `background/vendored-fixtures/`).
   Root: an **inherited-kernel-macro leak**, the `\+`-retraction class — Rust's dump
   carries the real `\@arraycr` (latex.ltx L16583-16585), Perl has no such macro at
   all. Fix = `Let!("\\@arraycr", "\\lx@alignment@newline")` in `latex_constructs.rs`,
   directly beside the `\@tabularcr` retraction Perl already does. Suite 1614/0,
   clippy clean, guard `tests/alignment/arraycr_halign`. Second witness recovered:
   `2605.05194`, 125 errors + Fatal + a 39-byte (empty) document → 0 errors / 422 KB.
   **Two prior hypotheses were both wrong and are recorded so they are not retried:**
   (a) the 2026-07-10 "make `egroup`'s mode-switch recovery degrade like Perl"
   framing — Perl was skipping the construct, not recovering from it; and (b) the
   `\lastbox`/`\unhbox` box-peel repro, a *different* hbox loop that **also loops in
   Perl** (SHARED). The decisive experiment was that hand-expanding `\@arraycr`
   inline is clean in both engines while the macro itself fails.
3. **undefined-cascade → IfLimit** (2605.21013) — ✅ **FIXED by item 1**, not a
   separate mechanism. It was recorded as a distinct "`\ifX` rather than tokens"
   root purely because it tripped IfLimit instead of TokenLimit; the bundled
   `arxiv.cls` reaches the same stale-trigger state. Measured 43.1s → 0.203s by
   the item-1 change alone, with no `\ifX`-specific work.

**Side finding (2026-07-10, NOT the witness fix; later SHIPPED as the one-frame hbox reader, batch 54n, OXIDIZED_DESIGN #188, guard `perfect_kernel_batch54::hbox_reader_is_one_frame`).** Chasing 2605.23849 via
a synthetic `\lastbox` box-peel repro surfaced a *real but orthogonal* faithfulness
divergence: Rust's **hbox** content carries spurious `{`/`}` brace-marker `Box`es that
Perl's `readBoxContents` (TeX_Box.pool.ltxml L181-183) does not — the horizontal path
in `predigest_box_contents_in_mode` shortcuts through `invoke_token(T_BEGIN)` → the `{`
primitive → `digest_next_body`, which invokes the closing `}` and appends its `isEmpty`
T_END marker box, whereas the *vertical* path (and Perl) STOP at `T_END` without
invoking it. **VBox was already migrated off this** (VBoxContents carries a `{}`
`reversion` to compensate); HBox was not. A parallel fix (route horizontal through the
explicit stop-at-`T_END` loop + add the HBoxContents reversion) makes hbox content
byte-match Perl and passes local box tests, but it does **not** fix 2605.23849 (the
witness fails earlier, in `\halign`-in-math) and is a hot-path change needing corpus
output-neutrality validation — so it was reverted then; the one-frame hbox reader shipped it later (batch 54n).
Re-measure with the current binary first (sweep records go stale).

## Cluster I — a `.bib` LIBRARY digested whole → timeout + memory budget — ✅ FIXED 2026-07-27

**Symptom.** `never_completed_with_retries`: the fleet's 60 s lease expires, or
`Fatal:Timeout:MemoryBudget` fires, on a paper whose *body* is unremarkable. The
tell is a huge `.bib` next to a short document.

**Cause.** A `.bib` is a library, not a document. Once a raw `.bib` became a real
conversion (PR #396) instead of a string parse, every entry cost a full
expand/digest/construct cycle — and Perl's `Pre/BibTeX.pm::toTeX` (L110-122),
which we follow, emits `\ProcessBibTeXEntry` for **every** entry in the file.
`anthology.bib` ships **80,576** ACL entries; the citing paper wants **9**.

**Witness `2605.07796`** (`anthology.bib`, 43.6 MB): **112 s / 4.8 GB RSS**,
memory budget tripped, **0 bibentries produced** (the paper loses its whole
bibliography), conversion killed by the 60 s timeout → **10 s / 9 bibentries /
0 errors**, matching what the pre-#396 run produced.

**Breadth.** **59 of the 69** papers in the 2605/2606 sandbox
`never_completed_with_retries` bucket share this shape (median **80,597** entries
each); 10 of them had converted cleanly before #396. 9 of those 10 recover; the
tenth, `2605.16752`, is an unrelated `Fatal:Timeout:TokenLimit` and stays a live
witness.

**Fix.** Digest only the CITED entries plus their `crossref`/`\cite` closure —
what `bibtex(1)` has always done from the `.aux`'s `\citation` records. Design,
faithfulness argument and guards: OXIDIZED_DESIGN **#80**.

**Note for anyone re-measuring an older reliability row here:** an error or cost
attributable to an *uncited* entry disappears with this change. Re-measure rather
than reading a drop as a separate fix.

## Cluster J — start-up `getenv`/`putenv` race in the CLI (GENUINE Rust-only) — ✅ FIXED 2026-09-03

**Witness**: perfect-kernel sweep #35 (release build, 2,374 docs), pstool/pstool:
exit 139 at 1.1 s, `traps: latexml_oxide.s[1711120] general protection fault
ip:7f4b57448806 … in libc.so.6` = `getenv+0x56`; unreproducible in 9 reruns
with the identical command — a race, not a document.

**Cause**: `bin/latexml_oxide.rs` spawned the kpathsea prewarm thread
(`prewarm_kpathsea`) before the `KPSE` handle existed, so that thread ran
`Kpaths::new` → libkpathsea `kpathsea_set_program_name` → `putenv` ×4
(`SELFAUTOLOC`/`DIR`/`PARENT`/`GRANDPARENT`) while the worker thread parsed
options, initialised the logger and stamped the banner — `std::env::var`,
`NO_COLOR`, chrono's `TZ` inside `localtime_r`, all `getenv`. glibc's `putenv`
of a new name reallocates `environ` and frees the old array; `getenv` is
lock-free by contract and walks it. `cortex_worker` had the same shape.

**Fix**: `latexml_core::util::pathname::init_kpathsea()` forces the handle on
the calling thread before either binary spawns its prewarm thread; the prewarm
now only performs read-only lookups (`kpathsea_init_db`). Cost ≈ the two
memoised `kpsewhich` probes (`--version`, `-var-value=SELFAUTOPARENT`), a few
ms, no longer overlapped with option parsing. Library callers (`latexml::api`)
run construction on the single worker thread they spawn; a multi-threaded host
should call `init_kpathsea()` once at start-up before converting concurrently.

**Second writer, `--init` only (fixed 2026-10-14)**: `real_main` set
`LATEXML_INI_MODE` *after* spawning the prewarm thread, whose
`kpathsea_init_format` reads `getenv("TEXMF_kpsewhich")`; `setenv` of the new
name reallocated `environ` under it. Witness: `--init=latex.ltx` exited 139 in
7 of 200 runs on Linux aarch64 (Ubuntu 24.04, TL2023 apt, `ci` profile), gdb
`__GI_getenv` ← `kpathsea_var_expand` ← `kpathsea_init_format` on thread
`kpathsea-prewarm`; it failed `tools/make_formats.sh` and
`dump_gate_init::latex_ltx_init_has_zero_errors`. Fix: the `set_var` moved to
just after `Cli::parse()`, before `init_kpathsea()` and the spawn. Rule: every
environment write in the binaries precedes the prewarm spawn. Since issue #937
Phase 3 `--init` writes no environment at all: `dump_paths::set_ini_mode()` is an
in-process flag (`LATEXML_INI_MODE` is still read).

**Independent witness (PR 823, an external contributor)**: six 2–27 KB documents
converted 90 times each by a shell loop on the 0.7.5 release binary (x86_64 Linux,
glibc 2.39, TL 2023 libkpathsea): 9 SIGSEGV in 540 by default, 0 in 540 with
`LATEXML_NO_KPATHSEA_PREWARM=1`; the core showed the worker thread in
`__GI_getenv("HOME")` on a freed chunk while the prewarm thread was just past
`kpathsea_set_program_name`'s `putenv`s. On the post-fix tree (`862de44e59`,
release build): gdb breakpoints on `putenv`/`setenv`/`unsetenv`/`pthread_create`
show all six writes (`TEXMFROOT`, then the five `putenv`s) on the converting
thread before its first spawn, and 3000 conversions of a small article exited 0
every time; under `--init` with the second-writer fix (PR 812), `LATEXML_INI_MODE`
joins them, still before the first spawn.

**Guard**: `tools/lint_env_writes.sh` (run by `tools/lint.sh`, so by CI's lint job
and the pre-push hook) fails on any `set_var`/`remove_var` or libc
`setenv`/`putenv`/`unsetenv` in the workspace's library and binary sources outside
an allowlist of (file, variable) pairs, each a start-up write that precedes every
spawn or test-only code. The C library's own writes are kept ahead of the spawn
by `init_kpathsea()`'s placement in both binaries.

## Cluster K — fleet runaways reach `RLIMIT_AS` before any memory fuse (`oom:alloc_failed`) — dominant loop FIXED 2026-10-16 (68q); address-space fuse PARKED

**Symptom.** 448 fleet `Fatal:oom:alloc_failed` in the 2026-10-16 study (agent_reports/2026-10-16_perf_ram_study.md),
with only the harness's exit report returned. Standalone (no `RLIMIT_AS`) the same papers end in a located
`Fatal:Timeout:MemoryBudget`.

**Cause.** The harness caps a child at 5632 MiB of address space and sets the cooperative fuse (`LATEXML_RSS_CAP_BYTES`)
and the watchdog's guard to 5376 MiB of **RSS**; the allocators reserve address space 0.5–2.7 GB above what is resident,
so children hit the cap at 4.2–5.1 GB RSS, before either fires. 324 of the 448 load `semantic`: its `\inference`
`\lastbox` peel loop never ended because `\unvbox` returned the box itself (tex.web §1110; KNOWN_PERL_ERRORS #840) —
FIXED by 68q: 1603.01635, 2506.05832, 1401.6227, 1709.02440, 2311.14452, 2205.02590, 1010.5572, 1011.6429, 1104.1738
complete at Status 1 in 1–10 s at fleet caps.

**Settled dead-end: an address-space fuse** (68p item 5, rounds 1-2, branch pk/68p2 e78ea52da6, not landed): firing
256 MiB under `RLIMIT_AS` turns a crash into a named Fatal (1107.2000, 1111.6657, 0804.3328: rc 137 → Status 3) — a
Fatal either way, retried alike by CorTeX — while it cost a paper that completes: 0804.1983 completes 9/9 runs on
e839db2fc3, 4/9 with the fuse (dies in Finalizing on one 195 MiB `Vec<u8>` doubling at the cap; round 1, fusing in
streaming pass 1 too, stopped it 3/3). At the moment the fuse would fire, RSS and VmSize of runaways and of 0804.1983
look alike (RSS 4.1–4.2 GB, VmSize 5.4–5.6 GB), so no threshold separates them. Measured at fleet caps (`ulimit -v
5767168`, `--max-rss-mb 5376`, standalone `cortex_worker`, whose fuse then stayed at the 4.5 GB library default — row R
CORTEXRSS), agent_reports/2026-10-16_68p_review.md and
2026-10-16_68p_r2_report.md.

**Open.** physics0504062: one formula's math-parse spike (RSS 2.5 → 5.2 GB in 0.2 s, ASF traversal) where no
cooperative check polls (math-parse stream, parked). 0804.2004, 0804.2001, 0804.2002 reach the cap after
`streaming:transition`; 1009.2640 `Fatal:Document` "failed to create element" (libxml2 `malloc` at the cap).

## Cluster L — the insertion point freed with a discarded math subtree (GENUINE Rust-only) — FIXED 2026-11-15 (issue #790)

**Witnesses**: 0710.4421 (CLI default, no preload) and the issue #790 book (`crash_sept_4_2026/1.tex`, 3.9 MB): SIGSEGV
(exit 139) every run under `GLIBC_TUNABLES=glibc.malloc.perturb=165`, latent with the default allocator. Minimal:
`$x+\mbox{F$_1$}$ and $\frac{a}{b}$`; sibling `$x+\frac{1{,}000}{2}$ and $\frac{a}{b}$`.

**Cause**: a rewrite parks the insertion point at the match's parent (Perl `Rewrite.pm:132` `setNode($parent)`) and the
text-script rule (`TeX_Math.pool.ltxml:530`) leaves it on an `XMText`; the math parser defers freeing the replaced
children (`MathParser.pm:330` `unbindNode`), and `drain_pending_discards` → `Document::discard_subtree` freed a subtree
still holding `Document.node`; the next formula's `replace_tree_detach` walked up from freed memory. Perl's
`removeNode` (`Document.pm:1783-1792`, "Don't remove insertion point!") never frees the point.

**Fix**: `Document::discard_subtree` moves a point at or inside the subtree to its parent, or to the root element when
the subtree is already detached (`keep_point_out_of`, shared with `replace_tree_detach`), and forgets a cached text run
inside it. Output byte-identical. Guards: `02_unit_replace_tree::discard_subtree_keeps_the_insertion_point_out`;
`06_cluster_math::cluster_discard_keeps_the_insertion_point_out`, which reruns its rows in a child under
`glibc.malloc.perturb=165` on Linux glibc (red on the base: SIGABRT on a `0xa5a5…` pointer).

## Method notes

- Sweep failure logs: `~/data/large_scale_canvas_3/canvas/stage_*/failures/<id>.<KIND>.log`.
  The sweep's actual main file is in the log's `Processing content …/X.tex` line
  (ad-hoc largest-`.tex` picking diverges for multi-file papers).
- Math count is in the log's `MathML[Presentation] … N to process` line.
- Always `/usr/bin/time -v` for RSS; cap wall with `timeout` to stay safe.
