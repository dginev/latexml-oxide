# Performance Optimization Principles

Repeatable checklist + current lever state. Review before release
milestones, after major features, and during periodic optimisation
passes.

This doc holds the **timeless principles**, the **current open/closed
lever state**, and a dated **Audit log** of periodic passes. The per-paper
empirical campaign log (slowest-100 testbed, hotspot-by-hotspot deltas) lives
in [`ARXIV_PERFORMANCE.md`](ARXIV_PERFORMANCE.md); reliability witnesses
(timeout/OOM/hang) live in [`STABILITY_WITNESSES.md`](STABILITY_WITNESSES.md).
Detailed investigation narratives are in `git log` + commit messages —
this doc keeps outcomes, not sagas.

---

## Principles (the checklist)

### 1. Avoid string allocation on hot paths

Never `.to_string()`, `String::from()`, or `format!()` when the string is
already in the interner arena.

- **String literals**: the `pin!("…")` macro — it is the per-call-site
  `OnceCell<SymStr>` cache (thread-local; first call interns via `pin_static`,
  every later call is a branch+load, no arena access). **Policy (user,
  clarified 2026-07-02): always the faster arena behavior, syntax is
  irrelevant** — so `pin!` for any literal on a path that executes more than
  once. *(The 2026-07-02 audit corrected this doc: an earlier revision
  attributed the OnceCell mechanism to `pin_static` and called `pin!`
  deprecated — backwards. The cached `pin!` landed 2026-04-20,
  `df720961d7`.)*
- **`arena::pin_static("…")`** (zero-copy static intern, per-call arena
  probe) remains for the two places `pin!` doesn't fit: non-literal
  `&'static str` *values* (`pin_static(var)` — a macro can't cache a varying
  input), and genuinely one-shot init (`Lazy` statics, model/state setup)
  where the two are equal-cost.
- **Runtime strings**: `arena::pin(s)`.
- **Comparisons/reads**: `arena::with*` to read an existing `SymStr` without
  re-allocating.

```rust
// BAD                                   // GOOD (hot path)
token.text.to_string() == "endgroup"     token.text == pin!("endgroup")
                                          arena::with(token.text, |s| s == "endgroup")
```

### 2. Minimise `.clone()` — borrow or reorder

Borrow if you can; if lifetimes fight you, shorten the borrow. Cloning a
`Tokens`/`Vec<Token>` is ~40–80 ns/element of pointer-bumping. Inspect via
`.first()` / `.is_some_and(...)` on the borrow, then act on the original.

### 3. Run clippy and study lint neighborhoods

`cargo clippy --workspace -- -W clippy::perf -W clippy::redundant_clone`.
When clippy fires on one site, scan adjacent code — the same author usually
wrote both.

### 4. Minimise math-parser ambiguity

The Marpa grammar produces all valid derivations; for ambiguous math the
parse count is combinatorial, and each surviving parse costs memory+CPU.
Reducing 50 parses → 3 is a 10–20× speedup on math-heavy docs. Tools, in
order of preference:

1. **Grammar rules** — kill ambiguity at recognition time.
2. **Semantic actions returning `Err`** — prune during tree construction
   (reject impossible double-application, mismatched fences, empty operator
   sequences).
3. **`Pragma` rules** — select best parse from survivors (less useful for raw
   speed — all parses complete first — but key for representation quality).

**Massive bocage explosions are a pipeline flaw, not a load to absorb.** When
a convergence cap fires, fix the underlying grammar/action ambiguity; do not
raise the cap. (Memory: `feedback_ambiguity_explosion_is_a_flaw`.)

### 5. External-process discipline (fork-exec is not free)

Every `gs`/`convert`/`mutool`/`pdftocairo`/`kpsewhich`/`pdfcrop` costs 10–50 ms
ambient plus dynamic-linker + font-cache init for `gs`/`convert`. **Coalesce,
dedup, and cache before spawning — not after.** Graphics was the single
largest corpus band (36.5% of wall); in-doc coalescing + persistent on-disk
cache landed (see "Graphics — completed" below). Cache-key contract: include
source-bytes hash + page + DPI + format + render-affecting flags; exclude
timestamps/tmpdir paths; bump a `cache_namespace` constant when fixing a
rendering bug rather than relying on hash invalidation.

`pathname::kpsewhich` lookups are **memoized** (hits AND misses, thread-local,
keyed by the candidate list — landed 2026-07-02): repeated probes of the same
missing asset were a fresh kpathsea probe each time. Mechanism note (audit
correction): this call is the **kpathsea crate**, in-process when libkpathsea
is statically linked (all release/production builds) — NOT a fork-exec; the
subprocess-`kpsewhich` fallback only applies to portable builds without the
linked library (where the memo saves a real 10–20 ms spawn per repeat). The
only true `kpsewhich` *subprocesses* in a conversion binary are one-shot
startup/dumper paths (`dump_paths.rs` year-detect, `ini_tex.rs`).

### 6. No whole-tree `//` / `preceding::` scans inside per-node XSLT templates

**The recurring post-processing perf trap.** An XSLT `<xsl:value-of>` /
`<xsl:if>` whose XPath uses the descendant (`//`) or `preceding::` axis walks
the **entire document tree from the root**, yet runs **once per matched node**
→ O(nodes × tree-size) ≈ **O(n²)**. On a large book/thesis this pins XSLT at
60–150 s. The level/flag being computed is almost always a **document-global
constant** — hoist it into a single `<xsl:variable select="boolean(//…)"/>`
(evaluated once from the root) and reference the variable; or use the
Muenchian `<xsl:key>` method for distinct-by-value dedup. Output-neutral.

Three were found and fixed (all in `latexml_post/resources/XSLT/`, embedded at build time):
- `f:seclev-aux` heading-level (`LaTeXML-structure-xhtml.xsl`) — ARXIV_PERFORMANCE #2.
- `head-keywords` index dedup (`LaTeXML-webpage-xhtml.xsl`, `//…[not(.=preceding::…)]`
  → Muenchian key) — ARXIV_PERFORMANCE #3.
- `maketitle`'s per-title `//ltx:navigation` scan (`LaTeXML-structure-xhtml.xsl`)
  — ARXIV_PERFORMANCE #4.

**Audit conclusion (2026-06-29):** the html5 XSLT path now has **zero** per-node
whole-tree scans (full grep audit). Do not re-investigate XSLT O(n²) on large
docs unless a NEW per-node `//`/`preceding::` scan is added. These are shared
with upstream Perl LaTeXML (Perl keeps the O(n²)) — candidates to upstream.
libxml2 2.16 (Rust) is worse on these than Perl's 2.15.1, so the win is larger
for us. Pin any future XSLT hotspot with `xsltproc --profile` (the `libxslt`
crate's `transform()` doesn't expose profiling).

---

## Phase distribution (190k aggregate, 2026-05-02..03) — SUPERSEDED, historical

> **The canonical budget is now the 60,469-doc 2026-07-10 measurement** in
> [`ARXIV_PERFORMANCE.md`](ARXIV_PERFORMANCE.md) "Corpus-wide phase budget":
> digest 19.7% · math_parse 19.2% · build 18.1% · **xslt 13.2%** · graphics
> **8.9%** · mathml_pres 4.5%. Graphics fell 36.5% → 8.9% after the
> graphics-cache work, so any lever ranked off the table below — notably
> "P1 — graphics (36.5%)" and Principle 5's "graphics was the single largest
> corpus band" — is **mis-ranked**. XSLT is now the most under-exploited band.

10 stages × 10k arXiv docs (189,991 jobs). Sum-of-phases / wall = 97.78%.

| Phase | %wall | mean/job |
|---|---:|---:|
| **graphics** | **36.5%** | 1,047 ms |
| **digest** | **20.3%** | 582 ms |
| **math_parse** | **17.0%** | 488 ms |
| **build** | **11.5%** | 331 ms |
| xslt | 7.2% | 207 ms |
| mathml_pres | 1.8% | 51 ms |
| serialize / post_xml_parse / rewrite | <1% each | |
| crossref / post_scan / mathml_cont / bibliography | <0.5% each | |

Top four bands = 85% of wall. 39.16 M formulae (mean 206/job); 17% over-parse
rate (the math lever). Max RSS 1,692 MB.

**Methodology traps (do not relearn):**
- **Profile with the ar5iv profile.** Production runtimes come from
  `cortex_worker`, which preloads `ar5iv.sty` (changes emulation decisions,
  defines PiCTeX etc.). A bare `latexml_oxide <main>.tex` gives a *false-fast*
  reading (e.g. `math0605199` 0.24 s bare-CLI-bailout vs 160 s real). Use the
  Standing-corpus recipe below.
- **Rank by single-paper telemetry, NOT the cortex `runtimes` report.** The
  fleet report is contention-inflated (RSS pressure, 72-worker scheduling):
  re-measured single-paper, the "90–160 s" witnesses are ~10 s. The phase
  *split* is the actionable signal, not the fleet absolute wall.
- `perf` is locked down on most hosts; profile via `LATEXML_TELEMETRY_OUT`
  phase walls + env-gated `Instant` probes, or `sudo sysctl
  kernel.perf_event_paranoid=-1` where allowed.

---

## Open levers

The canonical corpus phase bands (digest 19.7%, math_parse 19.2%, build 18.1%, xslt 13.2%, graphics 8.9%, mathml 4.5%) and recent raw-kernel sweeps set the active priorities:

> **2026-09-03 source reconciliation:** the ranked static findings and
> implementation handoff are in
> [`PERFORMANCE_AUDIT_2026-09-03.md`](PERFORMANCE_AUDIT_2026-09-03.md).
> The first isolated change is the discarded XMDual serialization; the audit
> also covers its document-wide `idref` scan, the core-to-post output buffer,
> pass-2 per-segment cloning, the whole-DOM split fallback, retained state
> capacity, alternate-format XSLT, and file lookup. Runtime impact is unmeasured
> unless the entry names an existing profile; keep static cost models separate
> from measured percentages.

### P0 — Reading package code raw (measured 2026-12-25, callgrind, base #1585)

* **Current reality:** the real `geometry.sty` behind a thin layer costs about 44 M instructions over an empty article
  (the binding 40 M, pdflatex 64 M); siunitx 1,692 M (pdflatex 855 M), tikz 793 M (854 M). READFAST (#1594) took the
  first levers: a flat ASCII catcode table, the mouth's line start, the balanced-text loop; −1 to −8.9 % per document.
* **Left, upper bounds for siunitx:** `\listadd`/`\listeadd` appended natively 144 M; hook registration done natively
  223 M (the least certain); a stored image of the package's state 1,460 M (86 %), by 10,400 instructions per dump
  record, but not byte-identical by construction (register numbers, options, packages loaded before): row SIXOPTIMISE.
* A `.sty` beside the document costs about 12 M more than one in the TeX tree: it is pre-scanned as the paper's own.

### P1 — XMDual pruning: discarded serialization, then repeated global lookup

* **Current reality:** the discarded `node_to_string(&dual)` in
  `Document::prune_xmduals` is gone (batch 68p, byte-identical, within noise).
  `collapse_xmdual` renames a dual's references through `Document::idref_index`,
  one `idref -> nodes` walk built on the first collapse that needs it and kept
  current by `remove_node` and `merge_attributes` (issue 802, KNOWN_PERL_ERRORS
  #1248): the per-dual `//*[@idref='<dualid>']`, `O(collapsed_duals *
  document_nodes)` and refused by libxml2 past 10,000,000 nodes, is gone. Guard
  `perfect_kernel_batchi802::collapsed_dual_references_take_the_branch_id`.
  Measured (instructions:u, release, base 5e02406406e): 500 / 1000 / 2000
  paragraphs of the guard's second formula take 23.7 / 78.6 / 259.2 G on the
  base (quadratic) and 6.6 / 12.3 / 23.7 G after (linear); XML byte-identical.

### P2 — Complete streaming across the core-to-post boundary

* **Current reality:** fragmented core conversion and the two-pass streaming
  split front-end are implemented. A split run streams by default
  (OXIDIZED_DESIGN_DIVERGENCES #1133, 2026-11-21): the core spills at 512 MiB of
  growth, and the CLI's core serializes its result straight into a handoff file
  beside the destination, which post's streaming split reads
  (`Document::serialize_to_file`; no document-sized `String`: Nasser's whole
  book died reallocating one to 2 GiB, issue 777). Pages of 64 or more render on min(cores, 8)
  workers. Overrides: `LATEXML_SPILL_AT_MIB`, `LATEXML_POST_STREAM_SPLIT=0`/`1`,
  `LATEXML_POST_STREAM_THRESHOLD`, `LATEXML_RENDER_JOBS=1`. Nasser's
  2,400-problem slice (9,713 pages): peak RSS 3.8-4.9 → 1.35 GB, pages
  byte-identical. Unsplit runs, the library API, `cortex_worker` and the LSP
  still materialize the complete core XML as a `String`
  (`ConversionResponse.result`). Pass 2 also clones the
  conversion-global font map and rewrite rules per segment and constructs an
  unused XML scaffold per fragment. (The math grammar is shared since 2026-11-15:
  audit log, PERFA.)
* **Fix:** the writer-backed serializer exists (`SerializeSink`, the `String`
  API its wrapper) and the CLI's split runs hand their file to post; an unsplit
  run's XML or post input could take the same route. Independently, share immutable pass-2 data, use fragment-local overlays, make
  rewrite diagnostics lazy, and construct fragment fields without `Self::new()`.
* **Boundary:** this attacks very-large-document RSS and segmented pass-2 CPU;
  it is not expected to move ordinary-paper medians. See audit F3/F4.

### P3 — math_parse (19.2% of wall, 17% over-parse)

Every math-heavy witness is now `math_parse`-bound. The over-parse rate is the primary lever; see **Principle 4**, [`MATH_OVERPARSE_DEEP_DIVE_2026-06-30.md`](../archive/MATH_OVERPARSE_DEEP_DIVE_2026-06-30.md) and [`MATH_PARSER_AND_ASF.md`](../math/MATH_PARSER_AND_ASF.md).

* **Landed 2026-06-30 — differential-`d` lexer gating:** Downgrades `XDIFFUNK→UNKNOWN`/`XDIFFID→ID` when the formula has no `INTOP`, removing over-parse on every non-integral `d` (`\frac{dx}{dt}`, subscripts).
* **Landed 2026-10-07 — byte classes as single terminals (marpa-asf 0.4.0):** the grammar is scannerless over the serialized lexemes (`ROLE:content:index `, 18 bytes on average), and marpa-asf compiled `lex_char` (`inverse_string_set`, 252 bytes) and `digit` as an alternative rule per member byte, so every earleme where a class was predicted carried one Earley item per byte. A class is now one terminal, offered with each scanned byte that it holds; `BocageStats` counts a class token as the two nodes the byte rules made, so `HYBRID_AND_NODE_LIMIT` routes every formula as before (large-bocage audit lines identical). Recognizer alone: 2609.30034's 3,502 inputs 25.7 → 12.7 G instructions. Whole conversions: 440 random 2609 papers −11.4% instructions (−0.6 … −19.4% per paper, math-heavy most), 439 byte-identical, the 440th (2609.14580) completing where it timed out.
* **Settled intentional divergence:** `f(x,y)` apply-vs-multiply is intentional divergence #18 (`OXIDIZED_DESIGN_MATH.md` §18; do not re-attempt toward-Perl reverts without explicit user sign-off).
* **Open hot patterns:**
  - **Integrals (largest volume driver):** Step 2 of differential gating — a dedicated in-integral `DIFFOP_D` terminal so `∫(x·d·x)` is never built, pulling `\int … f(x)\,dx` off the legacy fallback path.
  - **Bare `|x|` with ambiguous inner content:** e.g. `|v(x)| ≤ |v(x')|` (625 and-nodes): balanced-pair pre-lexer pass targeting the pairing factor.
  - **`f(x)` over-parse (112 and-nodes; `h(x)=f(x)g(x)` 394):** output settled (#18), but the multiply parse is still built then pruned; a recognition-time UNKNOWN-before-`(` hint keeps the output (the `FencedLettersAreFunctionArguments` pragma is load-bearing). Stale comment `grammar/builder.rs:804-806`: `speculative_prefix_apply` (semantics.rs:1622) never checks MATHPARSER_SPECULATE. Integral figures: `\int_0^1 x\,dx` 432; `\int_0^1 f(x)\,dx` 523 and `\int_a^b…=G(b)-G(a)` 887 hit the legacy fallback.
  - **Content-addressed formula memoization (BP-5):** Hash normalized formula token stream to reuse parse→XMDual→MathML across identical formulae in tables and matrices.

### P4 — Internal TeX counters in `State` (`if_count` / `if_limit`) — LANDED (batch 56db, 2026-09-18)

* **Was:** `Conditional::invoke` called `assign_value_sym::<i64>` with `Scope::Global`, walking every undo frame and performing per-frame hashbrown `remove_entry` (2.4% self-time on digest witnesses), plus the per-assignment `\globaldefs` probe.
* **Fix:** `if_count`/`if_limit` and `absorb_count`/`absorb_limit` are typed `State` fields (`next_if_id()`, `if_limit()`, `next_absorb_id()`, `absorb_limit()`); the general mechanism is *a Perl plain global, or a Value only ever assigned `'global'` and never dumped, becomes a typed State scalar*. `tracingcommands` is excluded: it is a group-scoped count register (TeX_Debugging.pool.ltxml:213-225), so it must keep the Value table. picC −4.4 % instructions.

### P5 — tikz-cd / pgf native digest volume & `Tokens` allocation

* **Current Reality:** tikz-cd and pgf emit thousands of small math formulae (one per cell/arrow/label — up to 6,800+ in a single document). Cost is formula count × (digest + math_parse + build), NOT external graphics.
* **Levers:** (1) reduce per-cell formula count in bindings; (2) lazy `Tokens::Debug`; (3) return `Option<SymStr>` from `lookup_value*` to drop `Cow::Borrowed`; (4) pgfplots `\addplot table` direct Rust bypass.
* *Note on SmallVec:* SmallVec-backed `Tokens` was tried and regressed (struct bloat); do not retry without shrinking `Token` below 8 bytes.

### P6 — Large-document fallback and retained-state memory

* **Whole-DOM split fallback:** `Split::process_pages` repeatedly removes and
  inserts at the front of `Vec`s and runs two ancestor XPath queries per page.
  The streaming front-end avoids this only when its input, destination, union,
  and size gate are eligible. Linearize the eager fallback with a deque/owned
  iterator and direct parent walks (audit F5).
* **State templates:** `STD_STATE` and `STY_STATE` retain the same 131,072-slot
  meaning-table reservation used to absorb the active state's dump. Give the
  templates a lean capacity profile and avoid constructing default maps that
  `State::new` immediately replaces (audit F6).
* **Hard constraint:** retain libxml2 for dynamic `DefRewrite` XPath. The
  fragmented architecture is the implemented solution to the measured DOM
  floor; wholesale DOM replacement remains a settled non-lever.
* **Settled: post XSLT on a large split document is the libraries' cost, not ours.** On the n1600 book
  post-only, the dev build (system libxml2 2.15 / libxslt 1.1.45) spends 10.4 s in `phase_xslt` against 8.6 s for the
  0.8.0-rc1 release binary (static 2.13.5 / 1.1.42, `tools/build_static_libxml.sh`), and 8.8 against 8.6 s with
  `LATEXML_POST_STREAM_SPLIT=1`, whose heap stays small. Measure post XSLT on the release build (2026-11-21, #777).


### P7 — Thermal & Concurrency Budget Limits (`docs/THERMALS.md`)

* **Current Reality:** On dev laptops (Intel hybrid P/E-core CPUs, e.g. i7-12800H), sustained multi-job execution pins temperatures at 95–96 °C with severe CPU clock throttling. Running sweeps alongside tests causes 100% swap exhaustion and hundreds of throttle events per second.
* **Operational Limits:**
  - Standalone sweeps/benchmarks: `JOBS=6..8` maximum (`JOBS=6` is quiet; `JOBS=8` throttles mildly).
  - Sweeps alongside other tasks: `JOBS=4` maximum.
  - Memory ceiling: Keep `JOBS × --max-memory <= 24 GB` to preserve headroom for rust-analyzer (~4 GB) and OS buffers.

### P9 — Frontmatter pipeline (audit [`FRONTMATTER_PERF_AUDIT_2026-10-31.md`](../archive/FRONTMATTER_PERF_AUDIT_2026-10-31.md))

The frontmatter costs 0.68–1.05 % of a median conversion and 0.5–0.9 % of fleet CPU, linear in creators. It is 40.9 % of a
975-author conversion (2103.04797). Levers, each output-neutral and measured alone:
- **Two quadratics:** `relocate_annotations` `held()` (`relocate.rs:335-339`, 3.7 % at 975) and `queued_author_count`
  (`queue_digest.rs:827-834`).
- **One shared index for the post-insertion passes:** today they make ≈12 relative XPath queries per creator. The
  self-check Warnings (96a) ride the same index.
- **Typed keys:** `font_key` (`events/mod.rs:622`) and `policy.rs:142`. Also `get_frontmatter_name` digested once per role.
- **Keyval digestion per API call:** 5.9 % at 975.
- **The API content digested once:** the lexer reads the real digestion's boxes, not a rehearsal's (7.6 % at 975). It is
  gated on identical readings.

**The observer writes nothing on 17 of the 18 measured papers.** Its cost is the ceiling for coordinating its phases:
16.0 % at 975 creators, ≈0.05 % fleet-wide.

### P10 — XPath compiled-expression cache (engine-wide) — LANDED (libxml 0.3.23)

`XPath::findnodes` (`latexml_core/src/common/xml.rs`) reached rust-libxml's `node_evaluate` → `xmlXPathNodeEval`,
which compiles the expression on every call: a document makes 15k–32k calls of only 57–63 distinct expressions. The
cache cannot live in latexml-oxide alone (rust-libxml keeps `Node::wrap` and `Object`'s document private), so
rust-libxml 0.3.23 adds `xpath::Expression` + `Context::*_compiled` (KWARC/rust-libxml#223), and core `XPath` and
`PostDocument` keep a table of compiled expressions (`compiled_xpath`, cap `COMPILED_XPATH_LIMIT` = 1,024; a
non-compiling expression keeps its string evaluation and its Error; open nit (rev96x): nothing is cached for it, so
each call compiles it twice and libxml2 prints its stderr line twice (`\lxRDFa[ancestor::ltx:section[]…`: 2 → 4 lines,
same Errors, same XML) — cache the failure (`Result<Expression, XPathError>` under the cap) and return it). Measured alone (perf stat instructions:u vs
`95c-rel`, 18 audit docs): −0.86 % mean (−0.51 … −1.32 %), XML byte-identical. Measured and NOT taken: post's per-call
`XPathContext` (61 per document — no lever); `get_nodes_as_vec` upgrading the document once per result set (+0.005 %,
noise).

### P11 — `_font` attribute traffic (engine-wide; sized, perf453c) — option 1 LANDED (libxml 0.3.23)

All traffic of the private `_font` attribute cost **3.17 % of instructions pooled** over 16 docs (1.09 % on
1910.01256 … 7.17 % on 2005.08745; 3.78 M calls): libxml2 `xmlGet/Has/SetProp` 1.23 % exact, rust-libxml's
CString/String/xmlFree wrapper 0.87, the font-id parse 0.50 and format 0.17, `Font::to_hashable` on every set 0.39,
the rest ≤0.12 each. Hot callers: `get_node_font` from `open_text` 1.94 %, `set_node_font` from
`open_element_at_with_box` 0.62 %. Options, cleanest first:
1. **LANDED**: keep the attribute, read it in place behind `get_node_font`/`has_node_font`/`get_node_language`
   (`Node::with_attribute(c"_font", str::parse::<u64>)`, rust-libxml#223) — alone −1.18 % mean (−0.52 … −2.49 %);
2. the font id in libxml2's `xmlNode._private` (unused by rust-libxml) behind the Perl-shaped methods, with an explicit
   font copy at the 12 raw attribute-copy sites and at the streaming spill — ≈2.5 %, output at risk at any missed site;
   it would also take the `_private` slot P12's NodeMap lever wants;
3. a pointer-keyed side map — rejected (stale entries on node free/reuse, the `node_boxes` history).
Dead code: `font_match_xpaths` (`common/font.rs:2335-2356`); stale comment `document.rs:1812-1813`.

**P10 + P11 + rust-libxml 0.3.23's wrapper work (#224, #226), as shipped** (perf stat instructions:u, release build
with libxml 0.3.23 from crates.io vs `tip2` on 0.3.22, the 18 audit docs of `perf453b`): **−4.75 % summed, −4.64 %
mean (−3.12 … −6.24 %), XML byte-identical on all 18**; the wrapper work alone −2.83 % summed against the #223 code.

### P12 — rust-libxml wrapper layer after 0.3.23 (sized 2026-10-31 on `int123a-bench`, 6 docs)

The wrapper layer (Rust-side conversions, allocations and node bookkeeping around libxml2) cost ≈6.5 % pooled before
0.3.23; 0.3.23 took the parts inside the crate without an API change (names and short values through a 128-byte stack
copy, single-text values read in place, a `str::from_utf8` fast path, child lists sized once, `get_child_elements`
wrapping elements only). Left, each with its basis (exact call counts × gdb-stepped instructions per call):
* `get_properties` callers that read only names or a count — `namespace_prefixes_in_use` (`document.rs` ~:8744,
  0.51 %), `finalize_rec` (~:1218, 0.51 %; `_`-prefixed names and the count), `append_tree` (~:8171, 0.45 %),
  `serialize_into` (~:2696, 0.24 %): done 2026-11-15 (PERFG, rust-libxml's `RoNode::for_each_property`, below).
* `get_name` behind `get_node_qname` (`common/model.rs:723`) and `collect_named` (`latexml_math_parser/src/util.rs:946`):
  0.72 % of String copies, 2.56 M calls — `get_node_qname` done 2026-11-15 (PERFG); `collect_named` left.
* `Node::_wrap`'s `NodeMap` probe + `Rc` clone on every traversal step (5.27 M hits, 0.48 %): a `_private` back-pointer
  would remove the probe, but collides with P11 option 2 — design decision, not taken. Core's and post's
  `findnodes` answer their common shapes by a `RoNode` walk that wraps only the matches (2026-11-15, PERFD, PERFE);
  `serialize_into`, post's id scan and finalize's child scan walk `RoNode`s (2026-11-15, PERFG).
* `_autoopened` presence tests (`document.rs` ~:3540, ~:3584, `get_attribute("_autoopened").is_some()`) copy the value
  into a `String` only to test it exists: 2.93 M calls, 0.79 % with the wrapper (perf453c basis); `has_attribute` is
  allocation-free on 0.3.23 — a one-lever run, measured alone.
* `set_property` 2.14 % is libxml2's own `xmlSetNsProp` (frees and re-creates the text child): no wrapper lever.
Method: call counts by hardware breakpoints on each wrapper function's out-of-line entry (`perf stat -e
mem:ADDR:x`, ASLR off) cross-checked against an `LD_PRELOAD` count of libxml2's property calls, instructions per call
by gdb single-stepping 150–200 calls, attribution by in-process stack sampling — sampled shares under-count high-IPC
code on AMD (skid), so the figures are counts × stepped instructions.

### P8 — Lower-frequency global scans and lookup allocation

* **Logger stderr writes:** each emitted record costs 2-3 unbuffered `write_all` system calls on stderr (`latexml_core/src/util/logger.rs:449-453`; the `flush()`es at `:307`/`:454` are no-ops on unbuffered stderr) — the lever if render logging must get cheaper: one write per record, or a buffered stderr (review `../archive/CODE_REVIEW_2026-08-03.md`, whose flush attribution this corrects).
* **JATS/TEI:** both alternate stylesheets match paragraphs with
  `preceding::ltx:section`, a potential per-paragraph document scan. Establish
  intended scope, replace with a structural/keyed test, and require
  byte-identical output on scaling fixtures (audit F8).
* **File fallback:** the fallback regexes are `Lazy` now (`content.rs`); lookup
  still clones search paths and scans freshly materialized binding registries
  twice. Use a borrowed path view and prebuilt exact plus lowercase indexes after
  collecting miss-count telemetry (audit F9).

### P13 — Toward one pdflatex pass per paper: avenues, not scheduled (advisor study, 2026-11-15)

DG 2026-11-15: recorded as avenues to explore, not work items. The speed at int/perf (PR 885) is release-acceptable.

**Where we stand.** 32 arXiv papers, the ar5iv HTML recipe, one core, best of 3 (PDFCMP):
- latexml-oxide takes median 0.53 s per paper (mean 1.76 s).
- One pdflatex pass takes 0.40 s (mean 1.20 s); a full pdflatex + bibtex + 2× pdflatex build takes 1.23 s (mean 3.64 s).
- Per paper, that is X/P1 median 1.24 (geomean 1.22) and X/full build 0.41.
- Without the two known outliers the geomean is 1.05: 2106.09072 (row R MATHTAIL) and 2308.04512.
- **rc2 (2026-11-22)**, the maxperf release build of `aba719d08b5`, same set and protocol (core 40): X median 0.48 s CPU
  (mean 1.55); X/P1 median 1.12, geomean 1.14 (0.99 without the outliers); X/full build 0.39 / 0.38. pdflatex's times
  matched within 0.5 %; X fell 0.934× per paper (31 of 32 faster). TeX Live 2025 (updated 2026-02-26): pdfTeX 1.40.28,
  LaTeX2e 2025-11-01. Data: `pdfcmp2/res/rows.tsv` in the session scratch (not kept).

**Where the time goes** (`perf stat -e instructions:u`, release binary):
- **Fixed cost is already lower than pdflatex's.** A trivial article costs 0.97 G instructions (~122 ms) against pdflatex's 1.35 G (~137 ms). With amsmath, amssymb, graphicx and hyperref it is 1.18 G against 2.28 G.
- **The gap is per formula.** A mid-size formula costs ~22 M instructions (~1.6 ms: parse 13.5 M, digest/build 3 M, post 5.7 M) against pdflatex's 0.33 M. The median paper has ~290 formulas.
- **Shares over 30 papers (median / mean):**
  - fixed floor 25 / 28 %, of which kpathsea is 10 / 11 %;
  - math parse 21 / 22 %;
  - post 16 / 19 %;
  - the rest of core ~35 %.

**Avenues.** Per-paper gains are modelled from these shares, never built:
- **kpathsea's `ls-R` build** — about −10.5 % geomean; alone it brings the median paper to ~1.0×.
  - `kpathsea_init_db` parses the 5.6 MB `ls-R` (251k entries) on the first lookup through `Kpaths::new` (`latexml_core/src/util/pathname.rs:237`). That is ~50 ms, 43 % of the fixed floor; one `kpsewhich` lookup takes 40-60 ms, and pdflatex pays the same.
  - Lever: persist the lookup memo (`pathname.rs:1063`) per TeX Live tree, stamped like the dumps, and initialise kpathsea only on a miss. Never persist hits in the paper's own directory, or negative answers.
  - This is not the raw `ls-R` emulation that WISDOM #57 warns against.
  - First step: log every `pathname::kpsewhich` call over ~200 sandbox papers, to count memo hits against novel negatives.
- **A formula memo** (P3's BP-5) — about −5.5 % (math parse −25 %).
  - 101 identical formulas cost linearly today. Repeats are 46 % of formulas by count, 26-29 % by TeX length (median), but only 4-5 % on some papers.
  - It assumes a parse depends only on its lexemes; check `maybe_functions` (`latexml_math_parser/src/parser.rs:605`). Math is parked, so this needs a ruling even when output-identical.
- **One terminal per lexeme** instead of one earleme per byte (P3's remaining lever) — about −3 to −9 % (math parse −15 to −40 %; the advisor lowered its own estimate to −25 %).
  - libmarpa is 48 % of math-parse cycles on cond-mat0505497.
  - It changes the marpa-asf interface, and routing thresholds must be preserved for byte-identity.
  - Adding 18 content bytes cost only ~10k instructions per byte against a 43k average, so the gain is uncertain.
- **XSLT per-node cost** — about −3 % if XSLT drops 30 %.
  - XSLT is 55-64 % of post, ~27k cycles per output MathML element.
  - The O(n²) audit (principle 6) holds; the per-node cost has not been examined. Profile with `xsltproc --profile` first.
- **A binary or parallel dump** — at most −2 to −3 %. Still declined: dump load is now ~13-20 ms, not June's 85 ms (`archive/STARTUP_COST_ANALYSIS_2026-06-21.md`).

The kpathsea memo, the formula memo and one terminal per lexeme together model at −20 % geomean (1.22 → ~0.99). PGO and target-cpu stay closed.


---

## Audit log (periodic passes; newest first)

### 2026-12-25 — reading a character, a line and a list item (READFAST)

Instructions (cachegrind, release), each step on top of the one before, in %:

| step | empty article | geometry | TikZ | siunitx |
|---|---:|---:|---:|---:|
| the ASCII catcodes kept beside their table (`state/catcodes.rs`) | −0.2 | −0.3 | −3.4 | −1.2 |
| the mouth's line as a `Vec<char>`, its early return for ASCII | −0.5 | −0.6 | −5.5 | −1.8 |
| etoolbox's `\appto` and `\preto` family joined natively (`etoolbox_sty/join.rs`) | −0.3 | −0.3 | −0.3 | −4.9 |
| all three | −1.0 | −1.3 | −8.9 | −7.7 |

Ten papers: −0.4 to −5.5 %; the XML of 300 is byte-identical. The kept catcodes have one writer, `CatcodeTable::table_mut`,
which forgets them: never hand out the table past it. Did not pay (under 1 % on every sample): a bit per name `\let` to `#`
for `pack_parameters` (at most −0.4 %), and reading `\endlinechar`'s number in place (at most −0.35 %). In
`get_next_char`, testing the whole `^^` condition at each character instead of the catcode alone cost 0.8 % on TikZ.

### 2026-12-22 — a node's box leaves its parents' lists in one step (NODEBOX)

`Document::remove_node_box` copied and rebuilt the whole list per collapsing `<text>`, n² in a paragraph of n coloured or
sized boxes, nearly always for a box the list does not hold; it now asks a count of the list's boxes and edits the
node's own list in place. 1806.01746: 220 s → 13 s of user time; 16,000 dots in 20 colours: 8.0 s → 0.95 s;
ordinary papers −0.07 to −0.19 % instructions. Output byte-identical. The cost still grows with the open levels (each `\color` outside a
group opens one, and every level's list is asked): 8,000 dots under 300 colours 26.4 s → 1.3 s, 2,400 words each in its own
colour 11.7 s → 2.2 s. A count is kept as long as its list, for about 20 to 25 bytes per box of each list: peak memory
1,495 → 1,602 MB on 1806.01746, 269 → 369 MB on the 300 colours and 342 → 536 MB on the 2,400 words; the worst measured is
2.5 times, and up to 20 % more time where few boxes go (row NODEBOXMEM). Never drop the count of a list still open to save it: a cap of
256 counts made 1,000 such words 6 times slower than the old scan.

### 2026-11-15 — owned names, attribute values and text read only to compare (MEMC, MEM1 lever L12)

Defect (dhat, `agent_reports/report_MEM1.md` L12): rust-libxml's `get_name` / `get_attribute` / `get_content` copy
into a `String` (`c_str_to_string`), and the hot callers only compared, measured or re-appended the copy: element-name
tests in the math parser, the post-processor and core's `document.rs` (`is_ltx_element`, `resolve_xmref`,
`collect_named`, `PostDocument::get_qname`/`is_qname`/`qname_prefix`), `get_attribute(..).is_some()` presence tests
(`open_text_internal`'s `_autoopened`, per character) and `get_attribute(..).as_deref() == Some(..)`, and text content
in `append_tree`, `open_text`/`close_text_internal` (its length), and the per-character `String` of `DefMathLigature`'s matcher (its
`XMTok` content stays an owned read). Fix: the rust-libxml
0.3.24 borrowed reads (copy on the stack): `common::xml::name_is` over `RoNode::with_name`, `with_namespace_href`,
`has_attribute` (the `xmlHasProp` lookup `get_attribute` makes first), `with_attribute(c"..", ..)`, `with_content`.
Measured: instructions:u, best of 3 interleaved, base INTPERF5 `304ec7d5157`, cortex's ar5iv HTML recipe unless xml.
The three commits (names / attributes / text) together: b250 xml / html −0.34 / −0.39 %, 2308.04512 xml / html −0.39 /
−0.17 %, 2604.01119 −0.41 %, amsldoc xml −0.51 %, ten typical papers (popPERFBs.tsv) −0.18 to −0.49 %; alone, names
−0.06 to −0.29 %, attributes +0.04 to −0.24 %, text −0.01 to −0.13 %. Cycles:u moved ±1-10 % between runs on the
shared host, below resolution. Output byte-identical (HTML and every aux file, XML) on all 16 measured runs (base
twice) and on `popMEMC.tsv` (120 papers, 60 controls): raw XML 180/180, HTML recipe 177/180, E/F/W equal; the three
(2409.06317, 2403.20315, 2006.01789) wrote a different number of image files under the A/B's load and are identical
alone, two runs per side. Peak RSS (HTML): book790 4,458,276 → 4,455,864 KB, b1000 1,364,376 → 1,367,620 KB. Dropped: L17 (`decode_qname` borrowing its
localname) −0.01 to −0.08 %; L14's attribute map already reads borrowed (PERFG) and stays owned because
`open_element_at` takes a `HashMap<String, String>`; `generate_id`'s xml:id and `get_xml_id`'s values are kept, not compared.

### 2026-11-15 — the string arena made lend-sound (ARENAR, design R+)

Defect (a soundness fix, not a lever): `arena::with` lent a `&str` from string-interner 0.20 `BufferBackend`'s `Vec<u8>`
while a re-entrant `pin` inside the closure took `&mut *ptr` through a cached raw pointer and could grow, and move,
that `Vec` (a use-after-free; Miri rejected even a nested `with` or `get` under a lend). Fix (`latexml_core/src/common/arena.rs`):
a lend holds a shared `RefCell` borrow; an intern while one is live goes to an overflow page of `Rc<str>` with symbols
from `1 << 31` (the buffer refuses a string that would start at or past 2 GiB; issue 1011 moved the page to the top
2^24 symbols, `u32::MAX - 2^24`, giving the buffer back 0.7.6's ~4 GiB), deduplicated across both tiers (a later
pin outside any lend returns the overflow symbol); outside a lend an intern looks the string up in the buffer, on a
miss on the page, and only then adds it to the buffer (ARENARb: the first version's 256 × 64-bit page filter cost
0.14-0.37 % more instructions). `arena.rs` `unsafe` 10 → 1; `with_copy` folded back into
`with`. Every document overflows: hello-world 1 string, b250 50, 2308.04512 399, siunitx papers 105-139 (the
conversion's end reports the count as a Debug line, `arena:overflow`, not an `Info:` line in every log). Cost,
`instructions:u` best of 3 interleaved against INTPERF5 (`kit/perf_ab_cycles.sh`, `HTML=1 STAT=min`): 2308.04512 +0.24 %, b250 +0.18 %, amsldoc +0.13 %, 2604.01119
+0.07 %, 10 typical papers (`popPERFBs`) −0.35 … +0.14 %; `cycles:u` −5.3 … +2.6 % (within the loaded host's spread).
About 4 instructions per arena call (2308.04512: 95 M lends, 51 M interns, 25 M probes): the `RefCell` borrow every lend
now takes. Output byte-identical: the 14 documents (whole HTML destination) and `popARENAR` (50 siunitx, 39 biblatex, 20
xkeyval/kvoptions, 18 pgfplots, 60 controls) XML 187 / 187 and HTML 187 / 187. Guards: the arena's unit tests
(`lend_survives_interning_many_new_strings`, red under Miri on the old code), run under Stacked and Tree Borrows by
`tools/miri_check.sh`.

Fix round (ARENARb): every lend borrows the arena, an overflow symbol's too (so a `reset` inside any lend panics);
the 2 GiB guard covers `get` and the cold path's buffer probe; the page filter is gone (above); `with` resolves in one
branch (resolving through `text()` and matching its `Text` again cost 0.04-0.21 %); model `set_allows` looks its
probe strings up instead of pinning them. Net against INTPERF's head with ARENAR (ARENARb0), `instructions:u` best of
3 interleaved, `HTML=1 STAT=min`: 2308.04512 −0.48 %, b250 −0.24 %, amsldoc −0.45 %, 2604.01119 −0.39 %, the 10
`popPERFBs` papers −0.22 … −0.52 %; the 14 HTML destinations and `popARENAR` byte-identical. Guards:
`lend_survives_more_new_bytes_than_the_buffer_holds` (native: 1.77 MB interned under a lend, past the buffer's
capacity, and the lent text has not moved; skipped under Miri, where it takes 13 min under Tree Borrows),
`reset_inside_an_overflow_lend_panics`, `model::wildcard_resolution_tests::the_probes_intern_nothing`.

### 2026-11-15 — per-character and serializer allocations (MEMB, MEM1 levers L4a/b/e, L7, L10, L18)

Defects (allocation counts of `agent_reports/report_MEM1.md`): every digested letter paid a `String` in
`font::decode_string`'s result (L4a), a `String` copy of the box's text in `Tbox::be_absorbed` (L4b) and a one-box
`Vec` in `push_onto_node_box`'s flattening (L4e); the serializer ran 3 `replace` passes over every text node and 6 over
every attribute value, each a new `String`, and built each open tag in a `String` of its own (L7); `dump_reader`'s
`url_decode` returned a new `String` for every dump field, ~68k per conversion (L18); `store_setters::setter_definition`
formatted and pinned `"\\{name}"` for each table setter twice per binding load (L10). Fixes: `decode_string` spells into a
reused thread-local buffer and returns its input symbol when the decoding changed nothing; `be_absorbed` reads its text
through the new `arena::with_copy` (copied to the stack when ≤ 64 bytes — the absorbing interns, so the text could not be
read under an `arena::with` borrow, whose buffer a new symbol could move; folded back into `arena::with` by ARENAR); `List::push_boxes` takes an iterator and the
lone box goes in as a slice; `push_escaped_text`/`push_escaped_attr` append in one pass (no replacement contains an
escaped character, so one pass equals the chain with `&` first); `url_decode` returns a `Cow`; the setter probe is `arena::get_suffixed("\\", name)` (a name never interned has no definition).
Guard: `latexml_core` `document::serializer_escape::serializer_escape_matches_sequential_replace` (every 3-piece string
of `& < > " ' \r \t \n`, already-escaped entities and non-ASCII text, against the old `replace` chain).
Measured: instructions:u, best of 3 interleaved, each lever against the commit before it, base INTPERF4 `e4ab916a806`,
cortex's ar5iv HTML recipe unless XML:

| Document | L18 | L10 | L7 | L4a/b/e | all |
|---|---:|---:|---:|---:|---:|
| b250 xml / html | −0.04 / −0.06 % | −0.01 / +0.01 % | −0.93 / −0.65 % | −0.06 / −0.04 % | −1.04 / −0.74 % |
| 2308.04512 xml / html | +0.03 / +0.01 % | +0.16 / +0.15 % | −0.91 / −0.74 % | −0.09 / −0.08 % | −0.81 / −0.66 % |
| 2604.01119 html | −0.11 % | −0.04 % | −0.37 % | −0.62 % | −1.14 % |
| amsldoc xml | −0.18 % | −0.08 % | −0.40 % | −0.72 % | −1.37 % |
| ten typical papers (popPERFBs.tsv) | −0.10 to −0.49 % | +0.05 to −0.37 % | −0.05 to −0.50 % | −0.02 to −0.54 % | −0.69 to −1.07 % |

Peak RSS (HTML, the issue-790 book): +2.8 to +3.9 % (4.35-4.40 → 4.52 GB, two runs each), from mimalloc's delayed,
time-based release of freed pages: with `MIMALLOC_PURGE_DELAY=0` both peak at 4.34 GB, the candidate 1.3 MB (−0.03 %)
lower; no live-memory increase (by the review: mimalloc's page count lower, heaptrack's glibc/libxml2 profile identical,
the half book 4.5 MB lower). Reserving each escape's length first buys no memory and costs 0.2-0.3 % (b250 xml −0.70 %
against −1.03 %, 2308.04512 −0.51 % against −0.69 %), so the escape runs unreserved and the open tag is written in
place. Run-to-run spread ≤ 0.03 % on every document but t_1109.6643 (0.14 %); L10's +0.15 % on 2308.04512 is the build's
code placement, not work (the change only removes a format per setter). Cycles:u moved ±10-19 % between runs of one
binary on the shared host, below resolution for these levers. Output byte-identical on the 16 measured runs (every rep)
and on the A/B population `popMEMB.tsv` (160 papers, 60 controls), raw XML and the HTML recipe with every auxiliary
file; the final build hashes identical (every output file) on b250, 2308.04512, 2604.01119 and the book, XML and HTML.
Left (MEM1, not taken): L4c `tbox.rs` `vec![node]` and L4f `stomach.rs` result `Vec` (return shapes), L4d
`text_run_font`'s `Font` clone (`Rc<Font>` through `open_text`'s eight callers) — each ≤ 0.06-0.08 % by MEM1's estimate.

### 2026-11-15 — the token path's per-token allocations (MEMA, MEM1 levers L1-L3, L5, L6, L8, L9, L19)

Defect: dhat (MEM1, on `e4ab916a806`) found short-lived heap blocks on every digested or read token: a `String` per `MODE` test
(`lookup_string_from_sym(pin!("MODE"))` only to call `ends_with("vertical")`), a temporary `Vec` per piece of
`Tokens!`, a `String` per control sequence read by the Mouth and per `\csname`, a `Vec<u8>` and a fresh `VecDeque<char>`
per source line, a `Vec` and a `String` per `read_keyword` attempt (`read_unit` tries ten units), a `String` per token in
`untex`, and a `Vec<&Parameter>` collected for `.first()`. Fix, one buffer or borrow each:
* **L1** `state::lookup_mode` / `mode_ends_with` / `lookup_string_sym_from_sym` read the stored symbol (compare with
  `pin!("horizontal")`); every hot `MODE`/`BOUND_MODE` test in the stomach, parameters, constructors and the engine.
* **L2, L8, L9** `Tokens!` converts a single piece once and appends several through `TokensPiece`; `untex` spells each
  token in one reused `String`; `Parameters::get_parameters` returns `&[Parameter]`.
* **L3, L5** the Mouth keeps a file (or lazily decoded content) once, with line ranges, refills its `chars` in place,
  spells a control sequence in a Mouth-owned `String`, and collects a comment only when `INCLUDE_COMMENTS` keeps it.
* **L6, L19** `read_keyword` reuses one token buffer and returns the matched `&str`; `read_cs_name` spells the
  name in a thread-local buffer (a nested `\csname` takes an empty one).
Measured (release, best of 3 interleaved, each group against its parent commit; base INTPERF4 `e4ab916a806`; mix
documents XML with ar5iv.sty unless html, typical papers in cortex's HTML recipe), instructions:u Δ %:

| Document | L1 | L2+L8+L9 | L3+L5 | L6+L19 |
|---|---:|---:|---:|---:|
| 2308.04512 xml / html | −0.45 / −0.37 | −1.10 / −0.91 | −0.13 / −0.09 | −0.20 / −0.16 |
| b250, 2604.01119 | −0.10, −0.62 | −0.40, −0.60 | −0.00, −0.35 | +0.02, −0.03 |
| amsldoc, 2010.05701 | −0.58, −0.42 | −0.53, −1.82 | −0.40, −0.33 | −0.01, −0.48 |
| 10 typical (popPERFBs) | −0.12 to −0.67 | −0.22 to −0.75 | +0.07 to −1.61 | −0.02 to −0.13 |

1106.3601 moves ±0.7-5 % between its own runs. cycles:u (best of 3, ten lanes in parallel on the loaded host, ±2-10 %
per run): 2308.04512 html −1.9, −2.3, −2.1, −4.1 %; typical papers −8.1 to +5.7 % per group. Cumulatively the typical
papers lose 0.4-3.1 % of their instructions; L6+L19 clears the 0.3 % bar on 2010.05701 alone. No new guard (no output
change): the suite and the A/B are the check. Output byte-identical on every measured run, on a probe with `--comments`,
a latin1 `\input` file, `\csname`, `calc` and glue keywords, and on 204 arXiv papers (144 using `\csname`, calc, multido, tabu, algorithm2e, glossaries,
caption, babel-french, `\inputencoding`, `\scantokens` or `\obeylines`; 60 controls; `popMEMA.tsv`): raw XML 204/204
and the HTML recipe with every auxiliary file 204/204, E/F/W equal; the base agrees with itself on XML 204/204 and HTML
200/203 (three papers write a different number of image files between two base runs). Peak RSS (html): book790
4,346,352 → 4,301,936 KB, b1000 1,358,180 → 1,355,624 KB, outputs identical.

### 2026-11-15 — libmarpa's obstack chunks: 16 KiB, recycled per thread (PERF2 R8, batch PERFJ)

Defect: libmarpa 8.6.2's `marpa_obs.c` gives every obstack it begins (one per earleme in `marpa_r_earleme_complete`,
one per recognizer, bocage, order and value) a fresh 4 KiB `malloc`, adds a fresh chunk each time one fills, gives an
object over 4 KiB a chunk of its own, and frees every chunk to glibc (4 KiB requests miss its tcache). Counted on b250:
696 k obstacks, 979 k further chunks, 92 k of them oversize. Fix, in `~/git/marpa` (`libmarpa-asf-sys`, branch
`perf/obstack-reuse`; consumed through the root `Cargo.toml`'s TEMP `[patch.crates-io]` until a release):
`marpa_obs.c` is built from the crate's modified copy `libmarpa-sys/c/marpa_obs.c`. Its chunks are 16 KiB (b250: 239 k
further chunks, 7 oversize), and a freed default-size chunk goes onto a per-thread LIFO list of at most 64 (1 MiB) that
the next obstack takes from. The list is a heap struct whose only owner is a pthread key (no `_Thread_local`: macOS frees
that storage in its own key destructor, which may run first); the key's destructor frees it at thread exit and leaves a
static "retired" marker, so a libmarpa call from a later TSD destructor bypasses the cache and allocates nothing that
could leak. Windows and wasm keep plain `malloc`/`free`. Allocation only: no grammar, recognizer or value change.
Each half alone on b250: the cache (4 KiB chunks) −1.23 %, 16 KiB chunks −1.01 %; caps of 64, 128 and 256 chunks measure the same. Guard: the marpa crate's
`tests/obstack_chunk_cache.rs`, reading the test-only `chunk-cache-stats` counters: on 4 threads that exit with full
caches, every result equals the first, the cache serves chunks, fills to its cap and overflows, and objects over 16 KiB
are requested while it holds chunks; a parse from a TSD destructor after the cache's own gets no cache. A cache that
served a wrong-size request fails it (SIGSEGV; heap-buffer-overflow under ASan); the marpa CI runs it under ASan on
Linux and macOS (LeakSanitizer clean on Linux).

Basis: release, `kit/perf_ab_cycles.sh` (base and candidate interleaved, best of 3, one core each); the mix in XML
(`ar5iv.sty`; amsldoc `[rawstyles,rawclasses]latexml.sty`), the book and the typical papers (`ab_66bundle/popPERFBs.tsv`)
in cortex's HTML recipe. The output was byte-identical in every run (XML, or the whole HTML destination directory).
Cycles spread 2-60 % on a shared host; instructions spread ≤ 0.2 %.

| Document | instructions (G) | Δ | cycles (G) | Δ |
|---|---:|---:|---:|---:|
| b500 | 73.291 → 71.727 | −2.13 % | 41.685 → 40.652 | −2.48 % |
| b250 | 37.161 → 36.383 | −2.09 % | 20.428 → 20.038 | −1.91 % |
| the issue-790 book (HTML) | 800.748 → 791.440 | −1.16 % | 480.451 → 473.779 | −1.39 % |
| 2308.04512 | 259.005 → 256.946 | −0.80 % | 100.888 → 97.511 | −3.35 % |
| 10 typical papers (HTML) | | −0.02 to −1.46 % (median −1.0 %) | | −14.6 to +5.9 % |
| amsldoc (control) | 5.743 → 5.698 | −0.77 % | 2.984 → 2.947 | −1.23 % |
| 2010.05701 (control) | 266.987 → 266.978 | −0.00 % | 87.364 → 87.243 | −0.14 % |

The table measured the cache in `_Thread_local` storage; the shipped key-held cache (`pthread_getspecific` per chunk)
re-measured, instructions best of 3: b250 37.174 → 36.459 (−1.92 %), 2308.04512 −0.76 % (XML) and −0.60 % (HTML); the
10 typical papers +0.04 to −1.52 % (one run each), every output byte-identical to the base.
1106.3601 (+2.26 %) stays out: its instructions vary by 2-24 % between runs of one binary (ASF wall deadlines).
Peak RSS (KB, `/usr/bin/time`, cortex's HTML recipe, two runs per side, the shipped 64-chunk cap): the book 6,376,012 /
6,883,068 → 6,833,516 / 6,872,104 (the base alone spreads 0.5 GB), b1000 1,436,040 / 1,415,768 → 1,424,048 / 1,424,988:
within noise, and the HTML byte-identical. A/B (`popPERFI`: 130 math-heavy
papers, 3 witnesses, 60 controls; `AB_XMLSIG=raw`): base against base 0 of 193 changed; base against candidate
0 of 193 changed, E/F/W equal (2311.05131 lost one parse in an earlier run under load: alone, both binaries give the same
XML twice).

### 2026-11-15 — the ASF traversal's readings share their subtrees (PERFI, PERF2 lever R10)

Defect: `MathTraverser` (`latexml_math_parser/src/asf_traverser.rs`) clones each child glade's readings into every
combination its parent tries (the passthrough's `alt.clone()`, `dispatch_action`'s combos), and an XM tree owned its
children (`Box<XM>`, `Vec`), so each clone copied the whole subtree: a formula paid its size times its depth, and every
reading the glade cache holds kept a private copy. Fix (`semantics/tree.rs`): the children of `Operator`, `Args`,
`Dual`, `Wrap`, `Arg` and `Choices` are `Shared<…>`, an `Rc` that a clone shares and a write (`DerefMut` =
`Rc::make_mut`) copies one level first, so each combination's changes stay its own; moves out of a subtree are
`into_inner()` (`Rc::unwrap_or_clone`). Equality, hashing and `Debug` are the value's, as before, so the parse-tree
dedup and the pragmas see the same trees. No grammar, semantics or lexing change (DG 2026-11-15, math PARKED exception).
Guard: `latexml_math_parser` `semantics::tree::tests::a_shared_subtree_takes_writes_privately`.
Measured (release, best of 3 interleaved against INTPERF `95042553f8b`, cortex's ar5iv HTML recipe unless XML):

| Document | instructions:u | cycles:u | peak RSS |
|---|---:|---:|---:|
| t_1109.6643 html | 32.02 → 27.12 G (−15.3 %) | 28.44 → 16.52 G (−41.9 %) | 1.95 → 0.34 GB |
| the issue-790 book html | 795.3 → 764.7 G (−3.8 %) | 572.7 → 475.7 G (−16.9 %) | 6.37-6.87 → 4.53-4.58 GB |
| 1106.3601 html | −1.1 % (its own spread ±2-20 %) | −1.0 % | 428 → 376 MB |
| 2308.04512 html, b1000 html, b250 xml | −0.2 %, −0.03 %, −0.01 % | −0.3 %, −3.5 %, −3.4 % | unchanged |
| controls amsldoc xml, 2010.05701 html | −0.1 %, +0.1 % | −0.2 %, −1.0 % | unchanged |

Nine typical papers (popPERFBs.tsv): instructions −0.95 to +0.12 %; their cycles (1-16 G) move ±10 % between runs either
way. Output byte-identical on the 17 documents (every run) and on 193 arXiv papers (130 with the most math in a 10k
sample, the three witnesses, 60 controls), raw XML and the HTML recipe with every auxiliary file; the base agrees with
itself on all 193 (XML). One HTML run (2607.14668) left eight MuPDF temporary SVGs beside identical outputs under load;
alone, twice, its files are identical.

### 2026-11-15 — one read-only XPath walk for core and post (PERFE, PERF2 levers R1 + R3)

Defect: after PERFD, post still sent its subtree and path shapes to libxml2 (`//ltx:ref//*[@fragid]`, the cref
conjunctions' `contains(concat(' ', @class, ' '), …)`, `descendant::*[@decl_id or @meaning]`, `//*[@xml:id]`), and
core sent all of its own: `Document::finalize`'s `mark_xmnode_visibility` (`//ltx:XMath/*`, then
`descendant-or-self::*[@_pvis or @_cvis]` per formula), prune_xmduals' `findnode`s, `cleanup_scripts`, the XMDual
`after_close_late` (`base_xmath.rs`) and `resolve_xmkeys` (2 + R `descendant::` scans per key attribute and formula,
`parser.rs`); libxml2 builds a node set over every element it passes and rust-libxml wraps every result (PERF2:
`XPath::findnodes` 4.1 % of the mix's instructions, 8.9 % of typical papers' cycles). Fix:
`latexml_core::common::xml_walk::WalkQuery`, used by core `Document::findnodes` / `findnode` (parsed once per
expression, `XPath::walk`) and post `findnodes_at` / `findnode(_at)`. A union of `//STEP`, `//A//STEP`, `//A/STEP`,
`descendant::STEP`, `.//STEP` or `descendant-or-self::STEP` arms, `STEP` being `*` or `ltx:NAME` with one predicate
of top-level `or`/`and` over `@a`, `@xml:a`, `not(@a)`, `not(ancestor::ltx:N)`, `not(ltx:N)` and `contains(…)` over
attributes, `concat` and literals. Matches are tested on `RoNode`s, names and namespaces read borrowed, and only the
matches are wrapped (rust-libxml's additive borrowed reads, `Document::node_from_readonly`, `RoNode::with_name`);
`findnode` stops at the first. `resolve_xmkeys` is one
`descendant::*[@KEY]` walk per key attribute; a key's target is the first non-XMRef carrying it, as before. The walk
answers only where it equals XPath (the same nodes, document order, each once) and declines otherwise: any other
shape; a document with a DTD (default attributes, entity references); a context outside the document's tree (a
foreign `.bib.xml` entry, a detached or null node). It keeps no state between queries.

Basis: `perf stat -e instructions:u,cycles:u`, release, best of 3 interleaved against INTPERF (`95042553f8b`), cores
0-31; HTML in cortex's recipe. Step 1 = the walk shared and post widened (R3); step 2 = core's callers (R1); final =
names and namespaces read borrowed.

| Document | instructions (G) | step 1 | steps 1 + 2 | final |
|---|---:|---:|---:|---:|
| the issue-790 book html | 798.8 | −0.31 % | −4.18 % | −4.18 % |
| b500 xml | 73.3 | −0.01 % | −4.14 % | −4.10 % |
| b1000 html | 208.0 | −0.69 % | −3.59 % | −3.80 % |
| 2308.04512 xml | 259.0 | +0.12 % | −1.31 % | −1.30 % |
| 2308.04512 html | 322.7 | +0.20 % | −0.95 % | −1.26 % |
| 2103.04797 html | 8.1 | −0.15 % | −1.20 % | −1.36 % |
| amsldoc xml (control) | 5.7 | +0.05 % | −2.62 % | −2.65 % |
| 2010.05701 xml (control) | 267.2 | −0.08 % | −0.18 % | −0.19 % |
| 10 typical papers html (`popPERFBs`) | 2.0–32.0 | −0.25 … +0.20 % | −0.60 … −3.42 % | −0.16 … −3.80 %, median −1.79 % |

Cycles could not be measured: CPUs n and n+64 are SMT siblings and the siblings ran another writer's load, so the
base's own cycles varied by up to 143 % between its three runs (instructions ≤ 0.23 %, 1109.6643 2.5 %). Peak RSS
(book html, b1000 html): unchanged (6,883,352 → 6,876,764 KB; b1000 1,417,628–1,427,092 → 1,420,940–1,422,700 KB, three
and two runs). Output: XML, HTML and every auxiliary file byte-identical on the 18 runs above in
all three reps, and on the A/B `popPERFE` (139 papers by `\cref`, `thebibliography`, display math with braces/fractions,
index/glossary packages, plus 60 controls): 0 of 199 changed in XML and in HTML (sha256 over every output file), E/F/W
equal (321/4/2542 XML, 321/4/2559 HTML). Guards (`latexml_core` `common::xml_walk::tests`):
`walk_agrees_with_xpath_on_every_supported_shape` (28 shapes at six contexts — the root, element, document, text and
attribute nodes — against libxml2's answer, with namespaced and no-namespace look-alikes, and `find_first`),
`unsupported_shapes_are_not_claimed_by_the_walk` (incl. a one-argument `concat`, an XPath arity error),
`walk_declines_where_xpath_must_answer` (it replaces PERFD's entity-retrace guard: a DTD document now goes to XPath,
whose answer does not enter entity content), `walk_answers_from_the_live_tree_after_mutation`.

Output changes, all outside arXiv runs (the core never writes a DTD, nor a namespaced `idref`/`labelref`/`fragid`); seen
only on hand-made XML read with `--whatsin=xml`, and documented, not reverted. Cause: the walk tests `@a` with no
namespace (`has_attribute_no_ns`, as XPath's `@a`), where PERFD's walk used `xmlHasProp` (any namespace, plus DTD
default attributes); and a DTD document now goes to XPath. (a) A `<ref o:idref="S1">` is no longer resolved to a link:
`<a href="#S1">` before, `<span class="ltx_ref ltx_ref_self">` now, as Perl `latexmlpost`. (b) A DTD default attribute
(`<!ATTLIST text labelref CDATA "LABEL:sec">`) no longer drives cross-referencing: `--post` XML no longer adds
`idref`/`href`/`title` to every `<text>`, as Perl's XML; the HTML is unchanged. (c) A `<graphics>` inside an internal
entity no longer logs "No graphic source found"; the entity's content is dropped from the HTML before and now, and by
Perl — whose parser expands entities, so Perl agrees on the HTML only, not on the reason. The planned fix (DG, after
the cutoff): XML input expands entities at parse time. (d) Above libxml2's node-set ceiling (10M nodes), a core or
relative query that logged an Error and returned nothing now answers.

Left: rust-libxml 0.3.24 must be released before the `[patch]` path entry can go. Commits `0b1388e9f37..6e0b6ce366b`
need the since-abandoned rust-libxml `perf/readonly-handles` branch; the series is squash-merged.

### 2026-11-15 — borrowed reads through rust-libxml: no wrapper, map or String per node (PERFG, PERF2 R5-R7, PERF1 L4)

Defects: every node a read-only walk met was wrapped as a `Node` (rust-libxml `Node::_wrap`: a `NodeMap` probe, on first
sight an insert and an `Rc` kept until the document drops); `get_properties` copied every attribute into a
`HashMap<String,String>` for callers that read names, a count or each value once; `get_node_qname` copied the name and
the namespace prefix into Strings and spelled `prefix:local` into a third. Fix: additive rust-libxml API (local branch
`perf/borrowed-reads`, consumed through a `[patch.crates-io]` path entry until libxml 0.3.24 is released):
`Node::as_readonly` / `node_from_readonly`, `RoNode::for_each_property(_ns)`, `with_name`, `with_namespace_prefix`,
`with_content`, each borrowing libxml2's strings (checked by `str::from_utf8` before the lossy decoder). Moved: R7
`model::get_node_qname` (via `get_ro_node_qname`, the qname spelled in `arena::pin_qname`'s reused buffer); R6
`serialize_into`, `finalize_rec`'s bookkeeping strip, `append_tree`, `namespace_prefixes_in_use` (the map's keying kept
where it showed: one attribute per local name, the first's qname and the last's value); R5 `serialize_into`, post's
`scan_ids_and_pis` (an element is wrapped only when it has a property named `id` or `xml:id`, `get_xml_id`'s own
condition without a DTD; with a DTD every element is asked) and `finalize_rec`'s child scan (a child is wrapped where
it becomes work).

Basis: release, `perf stat -e instructions:u,cycles:u`, 3 interleaved runs per side on one core (`kit/perf_ab_cycles.sh`),
base `INTPERF` (95042553f8b), the ar5iv recipe for `html`, the 10 papers from `popPERFBs`; instructions vary < 0.1 %
within a pair (up to 0.4 % between sessions, 2010.05701); cycles under the shared host's load vary 5-40 % per run, so only the total's (the minimum of 3) are given:

| Document | R7 | R6 | R5 | total instructions | total cycles |
|---|---:|---:|---:|---:|---:|
| book790 html | −0.92 % | −1.20 % | −1.07 % | 800.9 → 776.0 G, −3.11 % | −5.34 % |
| b1000 html | −0.82 % | −1.44 % | −1.10 % | 208.1 → 201.1 G, −3.35 % | −0.31 % |
| b500 xml | −1.23 % | −1.91 % | −0.67 % | 73.26 → 70.51 G, −3.75 % | −4.08 % |
| 2308.04512 html | −0.51 % | −1.01 % | −0.56 % | 322.7 → 316.1 G, −2.06 % | −1.56 % |
| amsldoc (raw) | −0.62 % | −0.92 % | −0.22 % | 6.250 → 6.146 G, −1.67 % | −4.11 % |
| 10 random papers (html; 8 per lever) | −0.14 … −0.75 % | −0.37 … −1.22 % | −0.12 … −1.25 % | −0.53 … −3.07 % (median −2.06 %) | −0.59 … −8.91 % |
| 2010.05701 (control) | −0.02 % | −0.43 % | +0.46 % | 267.00 → 266.97 G, −0.01 % | −0.11 % |
| circuitikzmanual (control) | −0.18 % | −0.57 % | +0.25 % | 670.3 → 667.1 G, −0.47 % | +3.24 % |

R5 is its walk commit plus `with_name`/`with_content` in `serialize_into` (the `RoNode` copies decode lossily). The
controls' R5 cost is codegen, not the walk: an `instructions:u` profile of 2010.05701 (frame pointers) moves only gullet
symbols (`Parameter::read_with` +0.71, `read_x_token` +0.65, `read_token` −0.51 points), and no document-build symbol
reaches 1.5 % inclusive on either side. Peak RSS (html): b1000 1,419,756 → 1,368,008 KB (−3.6 %), book790 6,883,488 →
6,885,544 KB (its peak is one formula's parse). Output: XML or HTML with every aux file byte-identical on the mix and on
an A/B of 180 arXiv papers (`popPERFG`: 120 of `popPERFB` + 60 controls, ar5iv recipe), E/F/W 417/0/16591 on both; the
base run twice differed on 4 (1203.4558, 2409.06317, 2403.20315, 2006.01789: their image aux files). Guards: the crate's
`tests/borrowed_reads_tests.rs` (each read against its copying accessor; namespaced and same-name properties; a node
created or unlinked mid-walk); the suite's serialization goldens. Left: `xml::descendant_or_self_elements`
(`Document::find_elements`) still wraps every element for its `FnMut(&Node)` predicate, left to the shared read-only walk
(PERFE); a qname memo keyed by libxml2's name pointers (PERF2 R7's second half) was not taken: a name freed and
reallocated would hit a stale entry.

### 2026-11-15 — an unsplit document's page kept resident between post's passes (PERFH, PERF2 R2)

Defect: post's whole-DOM front-end serialized every scanned page to the staging directory and parsed it back for the
MakeIndex and MakeBibliography sweeps and again for the render (`latexml_oxide/src/post.rs`, pass A/B), a staging built
for 40k-page split sites; an unsplit document paid a serialize, a file round trip and one to three parses for nothing.
Perl keeps the document resident (LaTeXML.pm L445, Post.pm L682-686 `setDocument_internal`). Fix: when the run does not
split and libxml2 parsed the page cleanly (rust-libxml `Document::is_well_formed` and `is_ns_valid`, the parser's
`XML_DOC_WELLFORMED`/`XML_DOC_NSVALID`), the page stays in memory as `SpilledPage::resident`, rewrapped as a fresh parse
would return it (`PostDocument::new` over the same libxml document: ids, namespaces, PIs, memos rebuilt; `source` and
`source_directory` from `PostDocument::file_options` of the staging path; `Document::trim_node_cache` drops pass
A's node wrappers). Why that is the reparse's DOM: a clean parse reparses to the same tree, and Scan's only edit is the
root's `xml:id`. A sweep that changes the page still re-parses it, from a string instead of a file, because a
processor's edits can differ from their reparse (adjacent text nodes, an invalid character dropped). A recovered parse,
a split run and the streaming front-end stage on disk as before. Guard:
`117_post_2gib_handoff::resident_page_renders_as_the_disk_staged_one` (index + `.bib` bibliography; the disk path forced
by the test-only `LATEXML_POST_SPILL_PAGE=1`).

Basis: release, production HTML recipe (`--preload=ar5iv.sty --format=html5 --nodefaultresources --pmml --mathtex
--noinvisibletimes`), median of 3 interleaved runs per side (`kit/perf_ab_cycles.sh` `HTML=1 COPYDIR=1`, base INTPERF
`95042553f8b`); every destination directory (HTML and every aux file) byte-identical. Cycles carry the load of three
other writers' runs on the host.

| Document | instructions base → cand (G) | Δ instr | Δ cycles |
|---|---:|---:|---:|
| b1000 | 208.08 → 202.94 | −2.47 % | −3.67 % |
| 2308.04512 | 322.86 → 318.25 | −1.43 % | −2.95 % |
| 2604.01119 | 9.349 → 9.215 | −1.43 % | −3.78 % |
| 2103.04797 | 8.100 → 8.042 | −0.72 % | +4.1 % (noise) |
| amsldoc (control; unsplit too) | 9.138 → 9.002 | −1.49 % | −11 % |
| 2010.05701 (control) | 267.83 → 267.78 | −0.02 % | +0.24 % |
| 10 typical papers (`popPERFBs`) | | −0.38 … −2.03 %, mean −1.32 % | −5.5 … +0.7 % |

Peak RSS: book790 6,880,408-6,882,604 → 6,867,564-6,868,032 KB, b1000 1,421,528-1,421,584 → 1,422,724-1,423,436 KB
(without `trim_node_cache`, b1000 rose 21 MB: the wrapper cache keeps one `Node` per node Scan visited). A/B
(`popPERFH`, production HTML, every output file hashed: 40 `\printindex`/glossary, 80 `\bibliography`, 39
`thebibliography`, 30 `\includegraphics`, 20 footnotes, 19 tabular, 60 controls): 0 of 286 changed, E/F/W equal; the
base against itself first, also 0. ImageMagick stamps each PNG with the clock, so image papers compare only under a fixed
`SOURCE_DATE_EPOCH` (both kit scripts default it).

### 2026-11-15 — four easy levers of PERF2 (R4, R6a, R11, R12; batch PERFF)

Basis for every figure: `instructions:u`, release, best of 3 interleaved on one core (`kit/perf_ab_cycles.sh`, `HTML=1
STAT=min`: cortex's recipe, the whole destination
directory compared), each lever against its parent commit; base INTPERF (`95042553f8b`). Every run byte-identical.
`cycles:u` (best of 5, four lanes on separate cores; 12 parallel runs on the loaded host spread ±5-20 %) per lever
below.
* **R4, rewrites.** `base_xmath`'s thousands-separator rule was registered 4 times, each a whole-document
  `descendant-or-self::ltx:XMTok[…]` XPath (book790: 2.82 s of its 4.37 s of rewrites). Now one rule with the Rust-only
  `RewriteOptions::passes` (`latexml_core/src/rewrite.rs` `Rewrite::invoke`): pass k+1 evaluates the select only on the
  nodes pass k inserted. Identical by construction — no rule runs between the passes, and a merge changes the
  selector's window only for the merged token. b1000 −1.01 % (cycles −3.7 %), book790 −1.55 %, typical −0.01 to −1.05 %
  (2301.03725; cycles −6.2 %).
  Guard: `06_cluster_math::cluster_thousands_separator_us_default`. `\not`'s second registration stays (below).
* **R6a, `get_xml_id`** (`latexml_post/src/document.rs`): the fallback built the whole `get_properties` map for every
  node without an `xml:id`; it now builds it only when `has_property("id")` (`xmlHasProp`, any namespace) finds one, so
  the map's "last `id` wins" is kept. Typical −0.09 to −0.64 %, 2604.01119 −0.30 %, book790 −0.30 %; by cycles within
  noise (+0.1/+0.3 %).
* **R11, graphics hashing** (`graphics_cache::SourceDigest`): the SHA-256 state after a source's bytes gives both the
  dedupe key (was a SipHash read, `JobKey`/`CopyKey` equality only) and, extended by the `RenderKey`, the cache key
  (byte-for-byte the old `hash_key`, so existing cache entries still hit); a convert job carries its planning digest to
  `with_cache_dims`, so a converted source is read once instead of 2 (hit) or 3 (miss) times. 2605.23075 −4.35 %
  (cycles −3.5 %), 2604.01119 −0.30 % (cycles −1.9 %), 2507.16680 −0.31 %, papers with no converted image ±0.04 %.
* **R12, fontmap key memos** (`latexml_core/src/binding/content.rs`): `fontmap_key_syms` and `fontmap_family_key_syms`
  (several probes per decoded glyph; the family one built two `String` keys per probe) answer from their last hit.
  2103.04797 −0.94 % (cycles −0.5 %), 2604.01119 −0.68 %, 2601.13118 −0.61 %, 1704.02085 −0.43 %, the other typical
  −0.07 to −0.36 %.

Peak RSS (html): book790 6,882,084 → 6,888,084 KB, b1000 1,420,684 → 1,427,896 KB. A/B (`popPERFF`: 9 mix witnesses, 40
revtex, 30 elsarticle, 30 subfigure/subcaption, 25 `\not`
users, 60 controls): HTML and every aux file identical on 193 of 193 (one has no main file), raw XML (`rowsig`) on 193
of 193, E/F/W equal.
Not taken: `\not`'s rule runs twice in every LaTeX document because `latex_constructs` force-reloads `plain_constructs`
and `math_common` (Perl `latex_constructs.pool.ltxml` L19-21, L38, which Perl does too), re-pushing math_common's
`DefRewrite` and its three ligatures. The double registration stays, and since NOTCANCEL its second `\not` pass is idle:
both paths of the rule put their operand back by moving it, as Perl's `appendChild` does (`math_common.pool.ltxml:341`,
`:354`). They copied it (`append_tree`), which left a `\not` the pass had selected out of the tree — nested in the cancel
path's operand, or the operand itself on the token path (`\not\not=`) — so the second registration repaired depth 2 only (`$\not\sqrt{\not\sqrt{a\not=b}}$` kept a bare `／`,
a plain `=` and an invisible times; revPERFF). The cancel `XMApp` now takes the `\not`'s box and font (Perl `_box`), so
`$\not\frac{\not\sqrt{a\not=b}}{c}$` keeps Perl's 70 % (it was 49 %). Guards `perfect_kernel_batchnotcancel::*`
(plain TeX, one registration, gives the LaTeX run's `XMath`).

### 2026-11-15 — post's whole-document queries wrap only their matches (PERFD, PERF1 lever L5)

Defect: every whole-document `//NAME[pred]` query post answers by traversal (`PostDocument::findnodes`, ≈20 per HTML
document, one or two per processor) wrapped EVERY node it passed as a `Node` (a `NodeMap` probe and an `Rc` per node):
2/3 of a query (2308.04512: 160 ms of which a read-only walk is 45 ms). Fix (`latexml_post/src/document.rs`
`collect_walk_matches`): the arms are tested on `RoNode`s, then `Node` handles are made only for the children of the
matches' ancestors (the matches and every sibling and text node beside them on the route). Both passes read the live
tree, so no state outlives a query and mutation between queries cannot make one stale; a match the second pass does not
meet on its parent route (an entity's content) is wrapped along the first pass's route; the union guard asserts the
route itself serves every match. Measured by in-process timing of every query: 2308.04512 html 4.36 → 2.13 s, the
issue-790 book html 11.7 → 5.5 s. `instructions:u` (release, best of 3, interleaved against MAIN884): 2308.04512 html
−0.46 %, the book html −0.28 % (best of 5; median −0.63 %), 2103.04797 html −0.31 %, amsldoc html −0.71 %; XML controls
(2010.05701, 1106.3601) within their run-to-run spread (±0.1 %, 1106.3601 ±20 %). Peak RSS unchanged (book html 6.88 GB,
b1000 html 1.43 GB). HTML and every auxiliary file byte-identical on the four and on 200 arXiv papers (140 by bibitems,
Math count and length, 60 controls). Guards: `walk_union_agrees_with_xpath_on_every_supported_shape` (now with nested
and root matches, and `//*`), `walk_retraces_into_entity_content_like_the_reference_walk`,
`walk_answers_from_the_live_tree_after_mutation` (against a future cross-query cache).
A cross-query element index (by name, built once) was not taken: processors insert and remove elements through `Node`
directly, between and inside their queries, and nothing tells the document. Left: the queries outside the walk's
grammar go to libxml2 XPath (`descendant::*[@decl_id or @meaning]`, `//ltx:text[contains(…)]` — both walked since
PERFE, below — and `//ltx:picture[child::…]`, 0.2–0.5 s each on the book); the core's `xml::descendant_or_self_elements`
(`Document::find_elements`, #865) wraps every element the same way.

### 2026-11-15 — a `\global` assignment's walk over the undo frames (PERFC)

Defect: `State::assign_internal`'s `Scope::Global` branch (State.pm:156-168) probed every frame's count table down to the
locked one with a hashbrown `remove`, then removed and re-inserted the key in the last frame and probed the state table
twice; under pgf/TikZ (`\global` register and `\let` assignments in deep groups) that was `remove_entry` 2.0 % +
`assign_internal` self 1.7 % of 2205.15714's instructions. Fix: `AssignmentCount` (a frame's counts for one table) keeps a
256-bit filter of the keys it ever counted, set by every insertion and never cleared, so the walk skips a frame whose bit
is clear; the last frame's count is read and replaced in one `insert`; the state table is probed once. What a later group
end restores is unchanged. Guard: `00_unit_state::global_assignment_undo_frames_restore_at_each_group_end` (red against
three broken variants: the last frame's count dropped, the inner frames' kept, the filter always clear).

Basis: `perf stat -e instructions:u`, release, min of 3 (base) and 2 (candidate) runs (`kit/probe.sh`, `PERF=1`,
`ar5iv.sty`; circuitikzmanual and amsldoc under `[rawstyles,rawclasses]latexml.sty`), XML byte-identical on every run.

| Document | MAIN884 (G) | PERFC (G) | Δ |
|---|---:|---:|---:|
| 2205.15714 | 42.637 | 42.130 | −1.19 % |
| circuitikzmanual | 693.788 | 686.809 | −1.01 % |
| 2010.05701 | 268.736 | 266.927 | −0.67 % |
| 2308.04512 | 284.500 | 282.633 | −0.66 % |
| b250 (control) | 37.133 | 37.168 | +0.09 % |
| amsldoc (control) | 5.739 | 5.741 | +0.03 % |

The empty-table check and the single last-frame probe alone gained 0.03-0.22 %: pgf's frames are rarely empty. The
controls' cost is the frame's larger default (10 × 32 bytes) and the bit set per local assignment. Peak RSS: book790
6,883,732 → 6,884,868 KB, b1000 1,419,424 → 1,421,120 KB. A/B (`popPERFC`: 80 pgfplots/circuitikz, 59 tikzpicture, 60
controls): 0 of 199 changed, E/F/W equal.

### 2026-11-15 — the math grammar built once per streamed conversion (PERF1 L1, batch PERFA)

Defect: `streaming_pass2` (`latexml_oxide/src/core_interface.rs`) made a `MathParser::default()` per spilled segment,
and each ran `init_grammar()` and re-precomputed the whole Marpa grammar (≈60 M instructions; 253 segments on
2308.04512, 442 on circuitikzmanual). Fix: `latexml_math_parser::MathGrammar` holds the grammar precomputed once with
its rule actions (fn items, no captured state) and tree builder (rule-id sets); each segment gets a fresh
`MathParser::with_grammar` (its own warned-formula set, counters, engine) and hands the grammar on with
`MathParser::grammar()`, which returns it only if it passes `try_reset_clone_path`'s trivial parse (a grammar
`reset_engine` rebuilt is handed on). The eager path and the spine keep `MathParser::default()`. Guard:
`cluster_units` `parse::shared_grammar_parses_like_a_fresh_one`.
Measured (release, best of 3 interleaved, `instructions:u`, base MAIN884 ab9e1a4474d; XML byte-identical in every run):
2308.04512 284.50 → 261.11 G (−8.22 %), circuitikzmanual 693.94 → 677.62 G (−2.35 %); unstreamed documents within +0.09 % (the issue-790 book +0.09 %, b1000
+0.04 %, b250 +0.06 %, amsldoc +0.07 %, 2205.15714 −0.01 %; 1106.3601's own spread is ±5 %, ASF second-chance wall
deadlines); peak RSS unchanged. Byte identity: an A/B of 130 math-heavy papers + 59 controls, all forced to stream with
many segments (`LATEXML_STREAMING=true LATEXML_SPILL_AT_MIB=1 LATEXML_SOFT_YIELD_MIN_BOXES=64`), raw XML identical on all 189.
PERF1's L4 (a borrowed attribute walk for `get_properties`' name/count-only callers, P12): done by PERFG (above).

### 2026-11-13 — the AASTeX many-author regression (batch AAS1)

Basis: FMPERF (2026-11-13) measured 1710.09320 (aastex61, 1,108 authors) +13.3 % and 1901.01540 (aastex62, 1,202) +14.4 %
`instructions:u` against the 2026-10-31 audit tip (82adbc1802), the frontmatter alone +1.9 / +2.2 G. Frame-pointer
profiles of both binaries (`kit/perf_profile.sh`, `EVENT=instructions:u PERIOD=3000017`; the default period throttles on
this host) put the growth in `digest_front_matter`: the reading's rehearsals (`read_at_flush`, 0.96 G on 1901.01540, of
it the API calls' 0.67 G, 1,427 `\affiliation` calls over 228 contents), the emitter (`emit_commands`, 0.53 G, diffuse) and
the entries' digestion (+0.33 G over the audit's, `begin_frontmatter_entry_digestion`'s scan the one frame that grew).
Median of 3 interleaved, release, `--preload=ar5iv.sty --nocomments`; each lever against the step before; XML
byte-identical on all five at every step.

| Lever | 1710.09320 | 1901.01540 | 2103.04797 | 2005.08745 | 1507.02068 |
|---|---|---|---|---|---|
| L1 an API call's character-only content rehearsed once per reading (`rehearsal.rs` `rehearse_call`; L2 widens the rule, today's) | −4.36 % | −3.58 % | 0.00 % | +0.02 % | 0.00 % |
| L2 any content whose first run left nothing behind (no diagnostic, conditional, footnote step, definition, environment, queued entry, open group) | −1.15 % | −1.30 % | −6.41 % | +0.03 % | −0.01 % |
| L3 the title-page check's queued records indexed by content (length and hash), not length (`title_page_check.rs` `content_keys`) | +0.01 % | −0.44 % | −0.70 % | −0.11 % | 0.00 % |
| **cumulative** (int169b → AAS1, G) | 10.986 → 10.390 | 13.555 → 12.842 | 7.694 → 7.153 | 12.429 → 12.422 | 5.492 → 5.493 |

Against the audit tip the two AASTeX papers stand at +7.3 % (9.686 → 10.390 G) and +8.3 % (11.859 → 12.842 G). The rest
of the gap, by the profile after L2 (1901.01540): the author blocks' rehearsals (≈0.33 G, every name distinct; of a
rehearsal's fixed cost `install_event_bindings` ≈63 K instructions), `emit_commands` (≈0.53 G, no frame above 0.3 %),
and the entries' digestion (+0.3 G over the audit's, diffuse). Dead end: hashing every candidate content of an invocation
apart (one slice per `{`) was quadratic in a long `\author` command (1507.02068 +0.93 %); the keys fold from the end.

### 2026-11-06 — a native answer for l3fp's doors (pk/P2)

Basis: `perf stat -e instructions:u`, release, `[rawstyles,rawclasses,luatex]latexml.sty` for the `b*` rows (`kit/probe.sh`, `PERF=1`), `run_doc.sh` for the manuals (`kit/perf_docs.sh`), XML byte-identical to base P1 on every row.
`\__fp_parse_operand:Nw` at the shape only `\__fp_parse:n` and `\__fp_parse_o:n` (expl3-code.tex:17313-17339) give it answers with exactly what its run leaves, or runs as defined (OXIDIZED_DESIGN_DIVERGENCES #977). The doors themselves stay macros: that costs 16.7 K instructions a call against a hook on the door (first form, ledger row `P2`), for `\meaning`, `\exp_args:No` and a user's redefinition to stay the format's.

| Document | P1 instructions | a hook on the door | this form | wall, P1 → this (mostly idle cores) |
|---|---:|---:|---:|---:|
| `b1_fp1000` | 69.24 G | 1.64 G | **1.71 G, -97.5 %** | |
| `pgf-interference-en` | 2,155 G | 425 G | **428.6 G, -80.1 %** | 150.2 → 33.6 s |
| `pgf-interference-de` | 2,158 G | 427 G | **429.4 G, -80.1 %** | 151.0 → 33.5 s |

The install and the watch, under `ar5iv.sty`, P1 → this: an empty article 895.93 → 896.14 M (+0.02 %), an article with amsmath 1,081.43 → 1,081.56 M (+0.01 %), `b0_empty` 3,471.7 → 3,469.7 M; `b5_fill1000` no change.

The watch runs per assignment on every paper, and only the same binary on against off shows it (`LATEXML_L3FP_NATIVE=1` against `=0`, as the environment's size moves the count): `b5_fill1000`, 439 K assignments looked at, +16.1 M (+0.14 %) under `ar5iv.sty` and +14.3 M (+0.12 %) under the docs' preload; `hello` +0.02 %. Against P1 the same document reads +0.02 % and -0.09 %, so a build's layout masks it. Of the 16 M, about 12 M is the test (28 instructions an assignment, 1,000,000 `\def`s: 51.8 → 38.9 on against off, with the guard-free read of a name's second and third bytes in `arena::first_bytes`; before it, +21.7 M and +20.9 M) and the rest is one allocation moving the heap: the install's single assignment alone is +13 M, a leaked block of its size alone +7 M. Dead ends, each measured on the empty article: a set of the watched names made at the install, 1.8 M for its scan of the meaning table; a name test on every meaning assignment, 1.1 M, nearly all of it the preload's bindings, so only a document's, a raw file's or a format file's assignment is looked at; a test of its own for the native call on every macro call, 0.27 % of `b0_empty`, so it shares `yields_calls`' (`SpecialCall`); its function pointer in `Expandable`, 0.33 M over 24,000 records, so it is held once.

What is left of `pgf-interference` is its `\fill` and `\colorlet` per pixel. Census (a call is one door): the TeX Live manuals, 971,116 calls in 346 documents, 94.3 % native; a seeded 2,000 arXiv papers using `siunitx`, `xfp`, `l3draw` or `\fp`, 28,171 calls in 52 papers (`ar5iv.sty`'s siunitx binding does not reach l3fp), 97.6 % native in the first form. Top fallbacks on the manuals, each only speed left on the table: `\exp_after:wN` by way of `\exp_args:*` and `\seq_item:Nn` (22.6k), `\arabic` (5.3k), `\box_wd:N` in a `\dim_ratio:nn` (4k), `\pgfkeysvalueof` (5.7k), conditionals `\if_int_compare:w`, `\if:w` (4.4k), `\the` of `\numexpr` (2k), `rand` (1.4k), `em` and `ex` (1.1k). No manual changes an l3fp name. `kit/l3fp_census.py` over logs of `LATEXML_L3FP_TRACE=1` names them with a sample argument.

### 2026-11-06 — interpreter hot paths, the pk/P1 levers

Basis: `perf stat -e instructions:u`, release, the TikZ audit's benchmarks (`~/data/pk_agents/main/tikz_perf/audit/`) under `[rawstyles,rawclasses,luatex]latexml.sty`, XML byte-identical to the base on every row (`kit/perf_lever.sh`, ledger `~/data/pk_agents/main/perf_ledger.tsv`). `b0_empty` loads `pgf-interference` and `pgfplots` and typesets nothing; "article" is a plain article with amsmath under `ar5iv.sty`.

| Lever | fp1000 | fill1000 | addplot500 | b0_empty |
|---|---:|---:|---:|---:|
| Base `d6e175bacb` | 88.94 G | 14.85 G | 31.82 G | 5.19 G |
| P1a a token read tests only what is due at this count (`Gullet::full_read_at`) | -15.8 % | -11.4 % | -14.4 % | -6.7 % |
| P1d `Error` boxed, so a `Result` costs a pointer | -0.7 % | -0.15 % | -0.4 % | 0 |
| P1e a line works out its location only if it warns; `\def` formats no side keys | 0 | -3.8 % | -4.5 % | -13.4 % |
| P1g the `\noexpand` test inlined, its slow paths cold | -2.4 % | -2.1 % | -2.2 % | -0.9 % |
| P1h `read_token`'s usual token apart from its rare cases | -1.3 % | -0.8 % | -0.9 % | -0.5 % |
| P1i an argument's read apart from its rare cases; arguments read in place | -3.1 % | -1.3 % | -1.5 % | -0.6 % |
| P1l `read_x_token`'s rare paths apart | -0.5 % | -0.1 % | -0.2 % | 0 |
| P1m regex literals compiled once (`find_file_fallback`: three per lookup) | -0.2 % | -0.9 % | -0.9 % | -4.7 % |
| **All** | **69.31 G, -22.1 %** | **12.01 G, -19.1 %** | **24.54 G, -22.9 %** | **3.92 G, -24.5 %** |

The article: 1.169 G → 1.080 G, -7.6 %. pgf-interference-en/-de: over 180 s on idle SMT siblings → 154 s with P1a and the since reverted P1b, on cores shared with bundle checks. The base's drift since 59q (`1be2a69de7`), the reason they had crossed the ceiling: fp1000 +6.2 %, fill1000 +12 %, addplot500 +12.8 %, by many small steps (`kit/perf_bisect.sh`, `kit/perf_bisect.py`); the largest single one, `ae89a0a8b0` +4.4 % with `ee3c2c6d9e` -2.5 % after it, is the frontmatter stamp on stored tokens.

**What pays, and why (machine code read with `kit/perf_frames.py`):**
- Work that can't be due. A read tested the token limit, the deadline's period, the cycle guard's window and the debug ring for every token, about 72 instructions; each depends only on the count, so one comparison against a precomputed count stands in for them all.
- Eager work for a rare branch: a formatted location with a regex per input line for an Info that almost never fires, three `format!`s per `\def`, three regex compilations per file lookup.
- **Hot/cold splitting, for functions called per token or per expansion.** The prologue is paid per call. `noexpand_shadowed` rejected a letter behind six pushes; the test is inline at the call sites now. A slow path inline also decides what LLVM will inline: `#[thread_local]` in place of `thread_local!` removed a state check from `is_noexpand_family` and still lost 1.4 %, because the memo's resize code, no longer behind a closure, grew it from 304 to 506 bytes and `noexpand_shadowed`'s inlined test became a call and a second prologue. Keep the slow path out of line and the fast one gains (P1g).

**Dead ends, measured, with why:**
- `\expandafter` expanding its token straight onto the input (tex.web §368), not returning a list: -0.3 %, -0.3 %, -0.7 %, and it changed output, so it was reverted. `invoke_expansion` stamps an expansion's list with the field provenance a raw `\@title` print is told by (`inherit_field_prov`), and with no list the title stayed in the body as well, silently. Guards `perfect_kernel_batchp1`. Other readers of that list are `keyvals.rs:533`, `xkeyval_sty.rs:130` and `latex_constructs/mod.rs:1828`, which consume it, not unread it.
- A pool of macro-argument token buffers: +0.06 %, +0.2 %, +0.5 %. Under mimalloc a pop and push cost what an allocation does; allocation isn't where a macro call's time goes.
- Splitting `read_balanced_with_close`, 11.6 KB with a 344-byte frame: -0.15 %, -0.17 %, -0.05 %. Its prologue is per group and its time per token, on the loop's lines. A hot/cold split doesn't reach a loop.
- A bulk read of unexpanded arguments off the pushback: -0.16 %, +0.08 %, -0.65 %, and +0.46 % loading pgf. Runs between braces average 2.3-2.8 tokens and 30-53 % are empty, so the setup per run eats the savings.

**`-Zplt=yes` (`.cargo/config.toml`; since 2026-11-29 the stable pair `-Crelro-level=partial -Clink-arg=-Wl,-z,now`, which gives the same machine code, below).** 515 K of the binary's 1.04 M call sites loaded their target from the GOT and called through memory, though the target is in the same binary. The flag makes them direct calls. Median of 7 interleaved runs on one core with an idle SMT sibling (`kit/perf_ab_cycles.sh`), same tree, XML identical: cycles fp1000 22.27 G → 21.88 G (-1.75 %), fill1000 4.446 G → 4.379 G (-1.50 %), addplot500 8.423 G → 8.235 G (-2.24 %), a plain article -0.36 %, inside its 1.5-1.8 % spread. Instructions -0.07 to -0.22 %, so this is the indirect call's cost and not less work. It doesn't show in `instructions:u`, and a loaded machine hides it: the first attempt read 8-29 % spreads.

**The direct calls on stable (2026-11-29, D-34).** `-Zplt` is nightly-only. rustc emits calls through the PLT whenever RELRO is not full (`needs_plt`: `plt_by_default || !full_relro`), so `-Crelro-level=partial` turns the PLT on for every call; the linker resolves a PLT call to a local symbol directly, and `-Wl,-z,now` restores BIND_NOW, making the RELRO full again (`readelf -d`: `BIND_NOW`, `FLAGS_1 NOW PIE`; `readelf -lW`: `GNU_RELRO` over `.got`). The STABLE143 spike's `objdump -d -j .text` streams, addresses normalized, are identical to the `-Zplt=yes` build's. The GOT calls that remain (~44 K) sit in the precompiled std/core/alloc, which no flag of ours recompiles. Why a PIE build without either goes through the GOT: rustc's `x86_64-unknown-linux-gnu` target leaves `relax_elf_relocations` off and emits the non-relaxable `R_X86_64_GOTPCREL`, so no linker can relax those calls, and `-Bsymbolic`, a version script or visibility do not help. The parallel rustc frontend (compile speed only; `-Zthreads=8`, deprecated by nightly 1.102 for `-Zunstable-options --jobs-frontend=8`) moved to `.cargo/config.toml`'s nightly aliases, opt-in; a release built on nightly runs one frontend thread (`tools/release_frontend_flags.sh`), as a parallel frontend is not guaranteed to give bit-identical output.

**Against pdflatex, where this leaves us** (task-clock, median of 3 on one quiet core, `ar5iv.sty`, P1 without `-Zplt`; pdflatex writes its PDF too): loading pgf and pgfplots 269 → 295 ms, 1.10×; fill1000 518 → 852 ms, 1.64×; addplot500 638 → 1,665 ms, 2.61×; fp1000 1,515 → 4,358 ms, 2.88×. With the load subtracted: 2.2×, 3.7×, 3.3×. So the goal "pgf/TikZ as fast as pdflatex" isn't met on token-heavy loops. After P1 the interpreter's profile is flat: on fp1000 `read_x_token`, the largest self entry at 12.85 %, has no instruction above 3.3 %; on fill1000 and addplot500 every string-formatting site is under 0.5 %, and every lookup entry under 2 %. The next large gains are native layers for what a document actually loops in.

**Next:** the l3fp loop is a native evaluator's job, not the interpreter's (`pk/P2`). Then pgfplots' arithmetic: addplot500 is the furthest from pdflatex of what stays interpreted.

**The last regression, the title-page check (`pk/R1`).** Of the 50 manuals that slowed between sweeps #149 and #151 (`~/data/pk_agents/main/perf_corpus/regressed/table.txt`, `kit/perf_docs.sh`: 36.94 T at #149, 40.07 T at int141a, 32.09 T on P1), one stayed above #149 on P1: uantwerpenexam-example2, 224.9 G at #149, 203 G before the check, 295 G at 106s (`b16791f753`), 385 G at 108b (`8c3e0b1308`), 322.2 G on P1. `speculative_run` was 47 % of it: `\extrainfo` (100 lines, a raw setter's store, printed by the class's `\maketitle`) was digested by the output, by the print check (22.1 %) and by the third source (24.9 %), 164 million reads a run, as each `\selectlanguage` in it runs the class's `\captionsenglish` or `\captionsdutch`, which reads the language's `.data` file again, a `\regex_match` and a `\prop_gput` per line (`uantwerpenexam.cls:84,:99-104`).
- **A budget, all of the fix.** No run of the check's reads more than 8 M tokens, three such per conversion (`gullet::read_budget`, `check_run_budget`, about a second each): 322.7 G with no budget (`LATEXML_CHECK_READ_BUDGET=0`), 176.9 G with 4 M, 178.9 G with 8 M, by `perf_docs.sh`, the XML byte-identical. So that manual's `\extrainfo` and its title page go unchecked, both named in a `Warning:frontmatter:check_budget`. The worst a document can ask of the check is 24 M reads, about 11 G. On 299 raw-class papers a run reads 487,915 at most, and 1,826,755 all of a paper's; none is stopped, nor any of `popZ01`'s 1,873.
- **Settled: nothing the check wants is skipped.** Leaving an argument to the print's run when the print holds most of the words it spells took 322.2 G to 247.7 G with no budget and nothing once the budget fires (the print and `\extrainfo` both stop at it), and -0.03 to -0.9 % on six other witnesses, the watch's gain included. It lost a word uncounted, a `\thanks` behind a macro (`check_store_thanks_by_alias_is_counted`), and was a spelling read in the frontmatter: removed (OD #953 "R1"). Reducing this manual's check further needs a way to know a run's text without a second digestion (the plan's "digest once").
- **The watch.** `Expandable::may_be_watched` tests inline what the two call watches can see, so a package's macro no longer takes their cold path: -0.2 % jwjournal-demo-en, -0.46 % Scrabble-doc-fr, against P1. They stay on to the end in a document with no `\maketitle`, and against no watch still cost 1.0 % and 0.2 %: the calls they record.
- **The 50 again** (`kit/perf_docs.sh`, s149, P1, R1): 36.94 T, 32.09 T, 31.88 T. uantwerpenexam-example2 0.80× of #149; none above #149 but SASnRdisplay, 1.04×, which is work the document asks for: bisected to 79z (`8eb3ead38d`, +2.4 %, a listings markup style opens its own group) and 80b (`50eebcc647`, +2.1 %, a listings style that is a macro runs, with the token in `\lst@token`), both 2026-10-24. Its one Warning more, an `\ifx` open at `\end{document}`, isn't the check's either and isn't root-caused.

### 2026-10-31 — frontmatter overhead levers (batch 96p)

Basis: the read-only perf audit perf453 (2026-10-31: frontmatter 0.68–1.05 % of a median conversion, 3.5–15.6 % on
many-author papers, every stage linear or better up to 592 creators) and its 15 documents — many-author 2005.08745,
2402.17260, 1707.07081, 2409.19633, 2407.00879, hep-ex0508047, 2201.11593, 1205.2739, 2603.24341, 2006.14918; median
2005.03240, 2504.05250, 1601.01776, 1004.1370, 1812.02463. Measured with `perf stat -e instructions:u` (call graphs do
not work on this host: Zen 5 has no LBR and the binary no frame pointers), release, `--preload=ar5iv.sty --nocomments`,
median of 3 interleaved runs per document on its own core; each lever against the build before it (one lever per run).
Noise floor (base against an identical build): ±0.1 % per document. Every lever leaves the output byte-identical on the
15 documents eager and `--streaming`; the 3,000-paper frontmatter sample (`fm_scorer/sample.txt`; 2,922 convert, 78
have no main file) was compared once cumulatively after L3 and again on the final commit, L5 alone on the documents.

| Lever | Removed | many-author: mean / max gain | median: mean / max | audit upper bound |
|---|---|---|---|---|
| L1 typed font key (`observer/events/mod.rs` `FontKey`) | a `format!("{:?}/{:?}/{:?}/{:?}")` String per text box the event lexer walks, and its clones per name run: the key is the box's `Rc<Font>`, compared by family, series, shape and size | 0.57 % / 1.76 % (1707.07081) | 0.01 % / 0.03 % (noise) | 0.19 % / 0.90 % (`font_key`'s own frames; the key's clones and comparisons in the lexer were outside it) |
| L2 marks recorded by name where they are made (core `Document::insert_mark` / `made_mark`, `made_field_marks`) | the whole-document scans for the cover-title marks (`settle_cover_title_ink`, `drop_cover_title_ink`), the field marks (`settle_field_marks`, `field_ink_runs`) and the abstract markers (`remove_frontmatter_marks`) in a document none of that name was made in: 15/15 documents make no cover-title and no field mark, 1/15 (1812.02463) no abstract marker | 0.02 % / 0.07 % (within noise) | 0.04 % / 0.05 % (within noise) | 0.05–0.65 %, 0.18–0.51 % median — a bound in wall time (gdb time samples of all three scans), not instructions: the walks are memory-bound, so their instruction gain stays inside the noise floor (the end-of-document abstract-marker scan is not skipped, below) |
| L3 post-insertion passes read on demand (`frontmatter/relocate.rs` `HeldAnnotations`, `insert.rs` `show_unanswered_marks`) | `relocate_annotations`' test of an unlabelled annotation against every author's children, once per annotation (annotations × authors × children, each child's text built): each author's values of a kind are read once, again only after the author changed; every author's shown marks (two XPath queries each), read only when an institute labelled by a mark asks; `show_unanswered_marks`' four XPath queries per creator (its personname, its superscripts twice, its `_answers`), read only when a request no entry answers reaches them | 0.18 % / 0.46 % (1707.07081; 2409.19633 0.41 %, 2005.08745 0.29 %) | 0.02 % / 0.03 % | 0.20–1.79 % for all post-insertion passes, the writer's 0–0.74 % included |
| L5 the ledger's queued-author count under the census only (`observer/ledger.rs` `authors_queued`) | `queued_author_count` (a walk of the whole frontmatter queue) at every `\author` call the ledger records, quadratic in the authors; the dump is its only reader and is written under `LATEXML_FM_SHADOW=1` only (DEL4: the count and the census deleted) | 0.02 % / 0.09 % | 0.00 % (noise) | 0.37 % at ~1,000 authors (perf453b) |
| **cumulative** (82adbc1802 → L3) | | **0.73 % / 2.28 %** (1707.07081; 2409.19633 1.11 %, 2603.24341 1.00 %) | **0.05 % / 0.08 %** | |

On the bounds audit's many-author tail (perf453b: 2103.04797, 975 creators, revtex4-1; 1901.01540, 1,202, aastex62;
1710.09320, 1,108, aastex61) L1–L3 together save 6.03 %, 0.53 % and 0.50 %, and L5 0.47 %, 0.44 %, 0.44 % more; the
outputs byte-identical.

**Measured, not taken:**
- The end-of-document abstract-marker scan (`remove_frontmatter_marks`, sect02.rs `\lx@finalize@document`) when the
  flush's sweep removed every marker made before it (14/15 documents): a marker made while the insertion point is in a
  detached subtree (the core has such points, `insert_element`'s hep-th0201062, 1009.0637) and reattached later would
  be missed. Recording the marker nodes instead is unsafe: `remove_node` frees the subtree and a held handle dangles.
- L4, keyvals digested per frontmatter call (`frontmatter_api.rs` `\lx@add@frontmatter@now` `be_digested()` 0.42 %
  [max 0.82 %], `\lx@annotate@frontmatter@now` 0.35 % [1.32 %]): each call's keyvals are digested once, at its `@now`;
  the queueing primitive reads them undigested (`queue.rs` `queue_front_matter`). Repeats are distinct calls with the
  same keyvals: revtex queues a run's shared `\affiliation` once per author of the run (1707.07081: 194 of its 702
  digestions are one affiliation's `role={affiliation},annotate={run}`; 2103.04797: 2,138, 91 of them `\Fermi`'s),
  each its own annotation, content digested per author. The cost per call (~0.2 M instructions on 2103.04797) is
  Perl's `KeyVals::beDigested` ported: the `\setkeys` expansion (`set_keys_expansion`, its `\def`s of the xkeyval
  internals and each key's code, assignments that persist) digested, then each value. Not redundant; reusing a digestion
  across calls would skip those assignments. Left.
- `queue_digest.rs` `get_frontmatter_name` (0.09 % [0.43 %]; ~1.0 % self time at ~1,000 authors, perf453b) digests
  `\lx@<tag>@<role>@name` per call. A cache keyed by the name macro's meaning is not exact: the bindings' bodies end in
  an active `~` (`Affiliation:~`) whose meaning, and what that expands to, is not the name macro's, and the text a
  digestion gives depends on the font encoding (OT1's `<`). Exact needs the meanings of every token the expansion
  reaches and the encoding in the key; left for the frontmatter re-architecture.
- `observer/policy.rs` `declarations_key` (a `format!` per `policy_for` lookup, ~0.05 %): an interned key needs a
  state-value lookup by symbol and a per-conversion memo cleared with `arena::reset`; not worth it at that size.
- A shared post-insertion index (creators in order → personname, contacts, notes, marks; label → nodes; `SymStr`
  keys) for every pass: the passes move, clone, rename and remove what it would index (coalesce, distribute, relocate,
  respell, show, drop, the writer), so each mutation has to go through it; `HeldAnnotations` (L3) is its shape for one
  pass (read once, re-read for the creator a change touched). The next stage.
- The rehearsal's second digestion of the author block (`observer/shadow.rs` → `rehearsal.rs`, perf453): mean 1.26 %,
  max 3.11 % on multi-author revtex, ≤ 0.11 % on median papers. The real digestion and DOM absorb are construction.
- The rest of the insertion chain (`coalesce_empty_creators`, `distribute_upfront_contacts`, `answered_labels`,
  `drop_empty_contacts`, `flag_merged_creators`): one or two whole-document queries each, and one query per creator
  in `coalesce_empty_creators` and `flag_merged_creators` whose answer each uses; ≤ 0.10 % of a conversion apiece in the
  audit's samples.

### 2026-10-16 — pre-rerun tactical pass + memory-fuse audit (batch 68p)

The memory-fuse change the audit proposed (address space against `RLIMIT_AS`) is PARKED, a settled
dead-end: it turns a crash into a named Fatal (both final, retried alike) and cost 0804.1983's
completion (9/9 → 4/9 runs) — `STABILITY_WITNESSES.md` Cluster K. The audit's dominant OOM loop
(`semantic`'s `\lastbox` peel) is fixed in the kernel instead (68q, `\unvbox` splices, §1110).

Basis: the read-only study `~/data/pk_agents/main/agent_reports/2026-10-16_perf_ram_study.md`
(`perf` is blocked on this host, `perf_event_paranoid=4`: gdb stack samples, `telemetry.json`
phases, wall/CPU/max RSS from `wait4`). Measured 67int10b-rel vs the batch, release, `--preload=ar5iv.sty
--nocomments`, A and B back to back on one idle core; every output `cmp`-identical (minus the
generator lines). One mechanism per commit:

| Lever | Witness | before → after |
|---|---|---|
| ObjectDB `Entry::push_new`: a set of the list's Display strings beside the Vec (was a scan formatting every item, O(n²)) | 1702.06564 (html) | 176.1 → 59.7 s; post_scan 109.0 → 0.7 s |
| Title-ink dedup: one preorder walk to the first `ltx:section` (was `//ltx:p[…][not(preceding::ltx:section)…]` at every sectioning command, Principle 6) | 2208.14314, 2108.10297 | 134.2 → 14.0 s (build 123.0 → 2.8), 151.8 → 37.1 s (build 118.7 → 6.9) |
| Math-parse dedup: `XM: Hash` (consistent with its `Eq`) indexes the kept trees (was `Vec::contains`, deep `eq` against every kept tree) | 1509.06364 (29,183 parses), 1203.5809 | 156.7 → 9.5 s, 37.8 → 25.3 s (math_parse 27.2 → 15.2) |
| Root namespace declarations: one walk for every prefix (was one recursion per prefix with a child `Vec` per node) | 8 ordinary gen80 papers × 3, xml | CPU 73.9 → 69.3 s (−6.2 %); gen80 80/80 xml + html identical |
| `prune_xmduals`' discarded `node_to_string` (audit F1) | 2304.10050, 1702.06564, 3 more | within noise |

Max RSS unchanged within 1 % on every witness. Random check: 98 pop67o papers (`shuf
--random-source=<(yes 68)`), all five levers, 24-way: out.html byte-identical, exit codes equal, CPU
323.5 → 286.8 s (−11 %, concurrent, indicative only).

**Not attempted** (the study's (d) list, binding): the `Rewrite::apply_clause` retry (fix the
rust-libxml subtree-namespace cause instead); a C-allocator swap (closed 2026-10-07); Rc-shared `XM`
subtrees for the math-parse spikes; lowering `ASF_SECOND_CHANCE_ALTERNATIVES` (changes output); F3
file-backed core→post; F6; the startup `kpsewhich` spawn; digest runaways and tikzscale (correctness);
Token under 8 bytes (P5).

### 2026-10-07 — random 2609 sample profile (pre-rerun perf pass)

Basis: 40 random 2609 papers (`shuf --random-source=<(yes 62)`), bench binary, `perf stat instructions:u`, and frame-pointer call graphs (`RUSTFLAGS="-Clink-arg=-fuse-ld=mold -Zthreads=8 -Zunstable-options -Cforce-frame-pointers=yes" CARGO_TARGET_DIR=<separate dir> cargo build --profile bench --bin latexml_oxide`, the first three flags restating `.cargo/config.toml` as it was then, since `RUSTFLAGS` replaces it (today: `-Clink-arg=-fuse-ld=mold -Crelro-level=partial -Clink-arg=-Wl,-z,now`, plus the nightly aliases' parallel frontend); then `perf record --call-graph fp`; DWARF unwinding gives empty stacks). A new binary run against the vendor TL builds a format dump into `~/.cache/latexml-oxide/formats/` on its first run (OXIDIZED_DESIGN_DIVERGENCES #449): warm it before measuring, or one paper reads 3 → 212 G instructions.

- **Math parse = 39.1% of instructions** (`--nomathparse`: 727.9 → 443.3 G); 67% on 2609.30034 (1,818 formulas). Within it the libmarpa recognizer dominated (`marpa_r_earleme_complete` + `postdot_items_create` + `bv_scan` ≈ 16% of all self samples) → byte-class terminals (P3).
- **12 mixed papers, inclusive:** math parse 27.9%, digestion (`stomach::digest`) 21%, package loading (`load_definitions`) 27%, post-processing 10% (XSLT 8.7%), `xmlXPathEval` 5.9% spread over many call sites (largest `Rewrite::apply_clause` 1.9% on a math-heavy paper; `cleanup_unreferenced_xmtok_ids`, `set_rdfa_prefixes`, CrossRef ~1% each), graphics converters (mutool, pdftocairo) ~10% of cycles in child processes.
- glibc malloc ~11.5% of self samples: allocator swap measured, no gain (closed levers).

### 2026-09-03 — read-only algorithm and memory audit

Audited the current working tree against the performance, large-document,
streaming, startup, telemetry, and thermal documentation. No code was changed
and no fresh measurements were taken. The ranked findings, cost models,
implementation boundaries, validation matrix, stale-doc reconciliation, and
resume checklist are recorded in
[`PERFORMANCE_AUDIT_2026-09-03.md`](PERFORMANCE_AUDIT_2026-09-03.md).

The immediate next patch is deliberately narrow: remove the unused
`Document::prune_xmduals` subtree serialization and run a same-session,
byte-identical A/B. Keep the subsequent one-pass `idref` index separate. The
largest architectural residual is that fragmented core output is still
materialized as a document-sized `String` before the CLI hands it to post.

### 2026-09-03 — Wave 15 / Batch 54 & WebAssembly audit pass: interner hygiene, macro cycle fast-fail, and thermal budgeting

Investigation during the Wave 15 / Batch 54r sweep series (`perfect_kernel` branch) and the Stage 4 WebAssembly compatibility audit (see [`WASM_COMPATIBILITY_AUDIT_2026-09-03.md`](../release/WASM_COMPATIBILITY_AUDIT_2026-09-03.md)):

1. **`SymHashMap` negative-probe interner pollution — already resolved:**
   The candidate was valid, but the current source already probes with
   `arena::get` before map lookup. Keep this as provenance, not open work.
2. **Macro-cycle fast-fail — already resolved:**
   Duty-cycled gullet/stomach guards are present, and the source-scaled token
   backstop now defaults to 4 billion. The older 1-billion/current-reality text
   was stale; do not implement a second independent ring.
3. **C-FFI decoupling of `marpa-asf` from `latexml_core`:**
   Audited `latexml_core/src/common/error.rs`: `marpa-asf` was pulled into core solely for `impl From<marpa::error::Error> for Error`. Relocating this to `latexml_math_parser` frees `latexml_core`, `latexml_engine`, and `latexml_package` from compiling C Marpa code.
4. **Codehigh LuaTeX O(n²) parser timeout (Batch 54k):**
   `codehigh` package documentation was spinning indefinitely in its Lua parser emulation; falling back to plain verbatim for this path brought the document from 180s timeout to <1s (`86e764fda4`).
5. **Host thermal throttling & memory budget (`docs/THERMALS.md`):**
   Documented host limits on Intel hybrid i7-12800H: running `sweep.sh` (xargs -P 10, up to 6 GB each) concurrently with `cargo nextest -j 8` causes 100% swap fill (8 GB) and severe thermal throttling (700+ throttle events/5s at 96 °C). Established hard operational rules: `JOBS=6..8` alone, `JOBS=4` alongside other tasks; `JOBS × --max-memory <= 24 GB`.

### 2026-10-01 — TikZ/l3fp expansion levers (batch 59a)

Basis: `perf stat -e instructions:u` (load-robust) on the audit's benchmark documents under
`~/data/pk_agents/main/tikz_perf/audit/` (`b1_fp1000` an l3fp pixel loop as in
pgf-interference, `b3_addplot500` one 500-sample `\addplot`, `b5_fill1000` 1,000 TikZ
`\fill`), release builds, `[rawstyles,rawclasses,luatex]`; output XML byte-identical.
Starting point (58q5): pgf-interference-en 220 s, -de 212 s against lualatex 68/67 s;
~25 ns per gullet token read against TeX's 5-7 ns.

| lever | fp1000 | addplot500 | fill1000 |
|---|---|---|---|
| L3 typed `State::if_stack` (Perl edits the Value in place) | −0.3 % | −2.9 % | −2.2 % |
| L5 `CharToken!` through `pin_char` | −1.9 % | −0.3 % | −0.5 % |
| `pin!` caches registered and cleared by `arena::reset` (correctness) + L7 `Optional` by symbol | −0.3 % | −0.2 % | −0.2 % |
| L2a number scan keeps the token in hand (tex.web §440/§448), digits accumulated | −11.9 % | −1.1 % | −1.3 % |
| L4 register keys: interned address, numeric arguments written directly | 0 % | −0.4 % | −0.4 % |
| L4b `has_tex_prefixes` pre-pinned + empty-map fast path | 0 % | −2.4 % | −2.2 % |
| **cumulative** | **−14.1 %** | **−7.0 %** | **−6.7 %** |

Batch 59c (L1, part 1): `Parameter` caches its `OptionalMatch`/`Until` name kind; `substitute_parameters`
drops its body pre-scan — fp1000 −1.6 %, addplot500 −1.2 %, fill1000 −1.0 %. With 59a-59c and the 59b
wheelchart fixes the three TikZ timeouts are under the 180 s ceiling (release, three at once):
pgf-interference-en/-de 220/212 → 166/166 s, wheelchart 210 s Fatal → 118 s (lualatex 68/67/52 s).

Batch 59q (L1, part 2, and an L7 item), measured against 59o5 on the same basis:
- a macro body goes onto the input with its arguments substituted, without building the expansion list
  (`Definition::invoke_onto_input`; `Tokens::substitution_plan`, the body's literal runs and parameter slots
  as tex.web §390 stores `out_param`s, built once per definition; `gullet::unread_substituted` pushes the
  pieces in reverse) — fp1000 −5.3 %, addplot500 −2.5 %, fill1000 −2.0 %;
- `ExpandDepthGuard::enter`'s Fatal moved out of line (`#[cold]`): its message formatting had kept `enter`
  from inlining into every `read_x_token`, a 152-byte frame per read — fp1000 −2.7 %, addplot500 −1.0 %,
  fill1000 −0.6 %.
Cumulative fp1000 90.85 G → 83.77 G instructions (−7.8 %), output byte-identical; pgf-interference-en
164.5 → 156.6 s wall (release, run side by side on separate cores; output byte-identical). Argument reading
(`read_parameter_list`/`read_with`/`read_balanced`, ~12 % of fp1000) is the remaining L1 share: a pstack
buffer needs a reader API that writes into the caller's buffer.

Settled dead ends: an arena-generation check in `pin!` (+4.75 % on fp1000 — `pin!` is too
hot for a second thread-local load); `read_unit` testing internal quantities first plus a
`read_keyword` fast reject (0 %, reverted). Remaining ranked levers (audit report
`~/data/pk_agents/main/agent_reports/2026-10-01_tikz_perf_audit.md`): L1 a TeX `macro_call`
path (pstack argument buffer, substitution straight onto the pushback; est. −12..17 %),
L6 TeX-shaped `\expandafter`; structurally, token lists read by reference
(tex.web `begin_token_list`) — a Gullet-model change awaiting a ruling.

### 2026-08-23 — pre-0.7.6 diagnostic-only audit: eager-Debug! band + ranked backlog

Idle-box pass at `80999906da` (release build with symbols; 82-paper
`~/data/html_regressions/sandbox` corpus — serial sweeps, `perf --call-graph
lbr` on three phase-distinct witnesses, dhat allocation pass, clippy perf
sweep). **Diagnostic only — no code changed.** No regression since 2026-07-29:
`2405.14114` reproduces its post-guard wall (21.1 vs 21.45 s), and none of the
248 commits since added hot-path code (the default HTML5 XSLT still had zero
per-node `//` / `preceding::` scans; JATS/TEI were outside that audit).
Healthy-paper RSS p50 285 MB / max ~1 GB — normal-path
memory is fine. Ranked findings, all output-neutral by construction:

1. **Eager `Debug!` diagnostics — the headline (now Open levers P0).** On
   witness `2304.10050` (6.3 s, build-bound): `node_to_string` of the current
   subtree per text insert / element close ≈ **26%** of total conversion
   (children), plus `<str as Debug>::fmt` 7.1% self, fmt plumbing ~4%, and
   `generate_message!`'s eager `get_location()` → `pathname::split` ~2.6%.
   Cross-witness band: ~6–8% on a typical math paper (`2408.08292`), ~1–2% on
   the token-runaway digest witness (`2405.14114`). Shape is
   quadratic-flavored (each insert re-serializes the growing subtree). dhat
   confirms the memory side: the `open_text`/`open_text_internal` Debug! sites
   are ~440k blocks / ~84 MB churn on a 1.3 s paper (`2402.14207`).
   Token-frequency sites `constructor.rs:305` / `primitive.rs:101` pay one
   format+alloc per primitive invocation.
2. **Global `if_count` per conditional** (~4–5% on digest-heavy papers):
   `Conditional::invoke` → `assign_value_sym::<i64>` Global-assign walks every
   undo frame + per-frame hashbrown `remove_entry` (2.39% self on
   `2405.14114`), plus the per-assignment `\globaldefs` probe
   (`state.rs:841`). Faithful Perl semantics; the typed-`State`-field
   translation for LaTeXML-internal counters is the fix. Done: `if_count`
   (`State::if_count`) and, in 59a, the `if_stack` itself (`State::if_stack`).
3. **`is_noexpand_family` string probe** — still 1.99% self on the digest
   witness; intern-time flag bit (SymStr-indexed bitvec) remains the fix.
4. **libxml2 on glibc malloc ≈ 11.3% self** on `2408.08292` (Rust side is on
   mimalloc). The closed `xmlMemSetup`→mimalloc experiment (2026-07-31) was
   confounded by the soft-yield RSS trigger on the 131 MB streaming witness;
   the ordinary-paper CPU case was never isolated. Re-open candidate with
   segmentation pinned; fork branch `feat-xml-mem-setup` has the wrapper.
5. **DOM/XPath mechanics**: `collect_walk_matches`
   (`latexml_post/document.rs:320`) — the traversal engine for every
   whole-document post query — allocates a `get_child_nodes()` Vec per
   recursion level (2.4% self + allocator share); its sibling
   `collect_split_pages` already uses `get_first_child`/`get_next_sibling`.
   `generate_id` (`document.rs:5931`) runs `ancestor::*[@xml:id][1]` through
   full XPath parse+eval per id-lacking node in `finalize_rec` — a direct
   parent-chain walk is equivalent. `XPath::findnodes` re-parses its
   expression string every call — a compiled-XPath cache would shave all
   repeated sites. `Node::_wrap` 4.3% self and per-FFI `CString` ~0.85% are
   rust-libxml API-shape costs (upstream candidates).
6. **Churn items**: `preload_font_map`/`load_font_map`
   (`content.rs:3507-3528`) re-`format!` the `"{encoding}_fontmap"` key on
   every per-character `decode_string` call — ~1M allocations on the 1.3 s
   dhat paper; memoize the key/Fontmap per encoding. `install_definition`'s
   `s!("{cs}:locked")` per `\def` (also interns a permanent `:locked` twin per
   cs; all writers are `Scope::Global`, so a side-set is the shape).
   `get_search_paths()` materializes `Vec<String>` per file probe.
   `Table = FxHashMap<SymStr, VecDeque<Stored>>` pays a heap VecDeque
   pointer-chase per meaning lookup where an inline-one-binding enum would do.
   Clippy perf sweep: 15 redundant-clone lints in package/engine/contrib/post
   (lib core is clean).

Tooling papercut: `LATEXML_TELEMETRY_OUT` truncates per job
(`File::create` in `write_telemetry_record`) — batch runs keep only the last
record though `perf_phase_summary.py` documents JSONL; switch to append.

Witness commands + full working notes: session scratchpad
`PERF_AUDIT_2026-08-23.md` (reproduce: symbols-kept release build,
`perf record --call-graph lbr`, decode with `perf report --no-inline` — fast,
vs ~15 min with inline resolution; read the `cpu_core` table).

### 2026-07-29 — per-token guard overhead: one-borrow gullet read + duty-cycled cycle guard + pinned hot keys

Fresh idle-box profiling pass (post-fleet), driven by an 82-paper
`~/data/html_regressions` telemetry sweep (release binary; the corpus is
regression-biased — digest 67% of its wall) and `perf` on its slowest
witness **2405.14114** (pgfplots, 23.9 s, 96% digest, 200M+ token stream).
Top self-time: `cycle_guard_checkpoint` **6.07%** + `read_resource_checkpoint`
**4.16%** — the engine's own per-token safety guards costing ~10% of the
conversion — plus per-call `arena::pin` interner traffic ~5% (repeated
keys/paths) and `is_noexpand_family` ~2%.

Three output-neutral changes landed (byte-identical HTML on both witnesses,
suite 1756/0):

1. **One-borrow combined read** (`gullet.rs::read_internal_token_checked`):
   the per-token trio `read_resource_checkpoint` → `read_internal_token` →
   `cycle_guard_checkpoint` (up to three thread-local `RefCell` borrows per
   token) merged into a single `GULLET` borrow shared by all four reader
   loops; limit breaches Fatal via `#[cold]` outlined helpers, messages and
   debug dumps preserved verbatim; a breach still consumes no token.
   `read_balanced` keeps comments in its result via a `CommentSink` param.
2. **Duty-cycled active cycle guard**: above the activation floor the guard
   fingerprints only 2048 of every 16384 tokens (ring reset at each ON-window
   start). A genuine infinite loop is *persistent*, so detection stays
   guaranteed within ~one duty period (~17k tokens — 4 orders of magnitude
   under the 400M token-limit backstop); verified live,
   `\def\y{}\def\x{\y\x}\x` still trips `Fatal:Timeout:Recursion` in 0.6 s.
   A legit huge stream (pgfplots data plots run 200M+ tokens, past even the
   150M graphics floor) stops paying a per-token fingerprint for the whole
   remainder of the run.
3. **Pinned hot keys** (mechanical `pin!`/`_sym` conversions): `Mouth` caches
   `source_sym` at construction so `get_locator`/`get_locator_from_start`
   build `Locator`s with zero interner probes (was: re-pin the source path
   per call — per conditional, per box); `Conditional::invoke` uses
   `pin!`-keyed `lookup_int_sym`/`assign_value_sym` for
   `if_count`/`if_limit`/`tracingcommands`; `after_assignment` →
   `remove_value_sym(pin!("afterAssignment"))`; `assign_internal`'s unscoped
   path probes `get_prefix_sym(pin!("global"))`. New `_sym` siblings:
   `lookup_int_sym`, `remove_value_sym`, `State::get_prefix_sym`,
   `Locator::from_sym`.

**Measured (same-session, interleaved best-of-3, release build):**
2405.14114 **23.85 → 21.45 s (−10.1%)** (borrow-merge+duty-cycle −6.7%,
pinned keys −3.4%), RSS flat ~690 MB, output byte-identical vs the pre-patch
binary; 1911.09517 (math-parse-bound, guard inactive) 5.95 → 5.88 s, output
identical. The 82-paper sweep sum went **192.2 → 185.6 s (−3.4%)** —
indicative only (the before-sweep ran with mild co-load; single run per
paper), with the digest tail carrying the win (2405.14114 −2.3 s, 2405.14573
−1.6 s, 2404.05509 −1.3 s). Post-patch profile confirms: the three former
functions (13.25% combined self-time) are one merged function at 9.01%, and
`get_or_intern` dropped off the >1.2% list.

**Profiling-method notes for this box** (Linux, hybrid P/E-core CPU):
`perf_event_paranoid` is 4 — set to 1 via sudo for the session, restored
after. perf emits TWO event tables (`cpu_atom`/`cpu_core`); the watchdog
thread's 100 ms poll wakeups dominate the tiny `cpu_atom` table (66% of its
samples) — a sampling artifact, not real CPU (`user+sys ≈ wall`); read the
`cpu_core` table. DWARF call-graph decode yields empty user stacks here; use
`--call-graph lbr`. callgrind records the main binary with an empty object
name (all-`???` annotation) on this box — use perf instead.

**Follow-up candidates (profiled, not yet done):**
- `is_noexpand_family` string probe — now the top discretionary residual
  (2.07% post-patch): record a "starts with `\special_relax`" bit per symbol
  at intern time (arena-side bitvec) → bit test.
- `install_definition` allocates + pins `"{cs}:locked"` per `\def`/`\let`
  (~0.7% + churn; Perl pays the same — a side-set of locked syms needs an
  assignment-hook design first).
- `assign_internal` Global-scope undo-frame walk (~4% incl. hashbrown
  `remove_entry` 1.85%) is faithful Perl State semantics (Perl also
  Global-assigns `if_count` per conditional) — a typed `State` field for
  LaTeXML-internal counters would be the "meaningful Rust types" translation
  (done for `if_count` and, in 59a, `if_stack`; the walk itself skips frames
  that never counted the key since 2026-11-15, PERFC).

### 2026-07-06 — CrossRef O(n²)→O(n) on very-large split docs

Post-processing the 40 201-page `index.xml` witness (see
`docs/archive/STREAMING_POST_DESIGN_2026-07-06.md`) was dominated by **CrossRef at
40 min 47 s = 95 % of a 42 min 50 s run**. `CrossRef::process` runs once per
split page, and two per-page passes scanned *global* state — a latent
quadratic exposed only once split fires at 40 k-page scale (huge docs used to
collapse to one page):
- `fill_in_frags` iterated the **whole ObjectDB per page** (an inversion tuned
  for single math-heavy docs). Restored Perl's `//@xml:id` page-node walk,
  keeping the inverted loop only when a page has more id-nodes than the DB.
- `fill_in_relations`→`get_child_page_ids` **rebuilt+scanned a parent's full
  child-page list per sibling**. Memoized it (ObjectDB is read-only for the
  pass) with a position index, so `find_previous/next_page_id` are O(1).

Result (commit `4ec2587993`): CrossRef **40 min 47 s → 6.1 s**, whole run
**42 min 50 s → 2 min 18 s (18.6×)**, **byte-identical** output over all 40 201
pages (`diff -rq` clean) + synthetic 2K/4K docs (SHA-256 match); CrossRef now
scales linearly (67→145 ms for 2× pages). process_chain (per-page
XSLT+MathML+serialize+write, ~2 ms/page, linear) is now the long pole at ~85 s;
peak RSS (~21.6 GB) is unchanged — a memory concern tracked separately.

### 2026-07-02 — fleet-concurrent audit (idle re-baseline deferred)

Run **while the full-arXiv fleet occupied the box** (72 workers, load ~85), so
per the measurement discipline no absolute wall-clock numbers were taken —
scope was static/code checks, artifact checks, and live-fleet observation.

**Live-fleet observation** (corpus `arXiv` 2.82 M docs, `cortex_worker`
maxperf-cortex, one-conversion-per-process; numbers are contention-inflated
fleet context, NOT single-process baselines):
- Throughput **~44 k docs/hr** at 72 workers (normal band; ~44 h to finish).
- Per-doc wall (`runtime_ms`, n = 884,671 finalized): **avg 4.06 s, p50
  2.29 s, p90 9.02 s, p99 24.8 s, max 180 s** (the cortex timeout cap).
- Fatal rate 0.78% of completed; the perf-signal slice: `Timeout:
  PushbackLimit` 1,123, `TokenLimit` 718, `Recursion` 250, `IfLimit` 140
  (runaway guards, ~0.25% of done), `never_completed_with_retries` 1,069.

**Checks & outcomes:**
- **XSLT O(n²) re-audit — HOLDS.** Only XSLT change since the 2026-06-29
  zero-per-node-scan audit is the maketitle memoize fix itself; remaining `//`
  uses are document-global params/variables (verified `classPI`,
  `LaTeXML-common` date, jats/tei doc-level templates).
- **Spawn-site inventory — per design.** All runtime `Command::new` sites are
  the cached/coalesced graphics converters or one-shot startup/dumper
  `kpsewhich`; `line_fontmap`'s tftopl is `#[cfg(test)]`-only. Doc corrections:
  Principle 5's fork-exec claim for image lookups was mis-attributed (the call
  is the in-process kpathsea crate in production builds); the lookup memo
  landed anyway (subprocess-backend builds benefit fully).
- **Self-contained invariant — holds by design** (disk-first in the dev tree,
  embedded fallback for shipped binaries; strace showed the expected dev-tree
  reads of dumps/XSLT/CSS). The definitive rename-away re-verification is
  deferred — the running fleet reads `resources/dumps/` at every worker spawn;
  do not perturb mid-run.
- **Binary size — no drift.** `release/latexml_oxide` 47.1 MB (accepted ~47 MB
  decision, 2026-06-11); `maxperf-cortex/cortex_worker` 52.5 MB.
- **Clippy `-W clippy::perf -W clippy::redundant_clone`** — perf lints clean
  (deny-gated baseline); 7 lib-code redundant clones found: 3 in the
  `count_nested_same_fence` tie-break walk (**fixed** — walk now threads
  `Option<&str>`, killing a per-Apply `String::from` + per-node clones), 3
  cold ones fixed (`content.rs` load guard, `biblatex_sty` label,
  `latexml_sty` replace-tokens), 1 skipped as FP-suspect
  (`latex_constructs.rs:913` — `ctr` is used after the flagged clone; nursery
  lint caution).
- **pin!/pin_static doc correction** (Principle 1): the call-site-cached
  OnceCell mechanism belongs to the `pin!` macro (since 2026-04-20), not
  `pin_static`; an earlier doc revision had it backwards. Trade-off as
  measured from the code: `pin!` = fastest repeated call (branch+load) at the
  cost of a per-site thread-local static; `pin_static` = per-call arena probe,
  no per-site static. **Policy settled 2026-07-02 (user): always the faster
  behavior, irrespective of syntax** — `pin!` for repeated-path literals;
  `pin_static` only for non-literal `&'static str` values and one-shot init
  where the forms are equal-cost. The same-day follow-up sweep converted the
  ~101 literal `pin_static` sites in warm/hot files to `pin!` (per-element
  `Tag!("ltx:*")` compares in `base_xmath`, `get_node_qname`'s literal
  branches, constructor closures across engine/package/contrib); `token.rs`
  `Lazy` statics and state/model init keep `pin_static` (equal-cost
  one-shots). This retires the earlier "sweep pin! → pin_static" direction,
  which rested on the swapped doc text.
- **Commits since 2026-06-27 (81) reviewed for hot-path additions.** One watch
  item: the noexpand redesign (`6ac88769eb`+) put `is_noexpand_family()` — an
  arena `with_str` + short prefix memcmp — inside `meaning_key`, i.e. on the
  per-CS-token meaning-lookup path (×2 probes/token via
  read_x_token/invoke_token). Estimated a few ns/token; include in the
  post-fleet A/B (below). If it shows, the fix direction is a Token flag bit,
  not string checks. Logger inline notes and the ambiguous-math diagnostics
  are gated/cold — fine.

**Landed from this audit:** the `pathname::kpsewhich` thread-local memo
(hits+misses, 4096-entry epoch bound) and the clone/borrow fixes above — all
output-neutral (suite green).

**Deferred follow-ups (post-fleet, idle box):**
1. **Standing-corpus re-baseline** vs the (stale) 2026-04-30 table + paired
   `tools/perf_compare.py` on telemetry runs — the noexpand redesign and the
   June fix wave have never been idle-A/B'd.
2. Rename-away re-verification of the self-contained invariant.
3. The `speculative_prefix_apply` `MATHPARSER_SPECULATE` gate check (already
   under P1 math_parse) — parity first, then cost.

---

## Closed levers (do not reopen without new evidence)

One-line outcomes; detail in `git log` + commit messages.

- **Byte-class terminals in the Marpa math grammar — FIXED (2026-10-07, marpa-asf 0.4.0).** See P3. Settled with it: the recognizer cost is per earleme, not per token boundary (padding the index digits costs ~50k instructions per byte, more than the average byte), so shortening role names or feeding one terminal per lexeme are the remaining levers there (the latter an interface change: semantics read lexeme text).
- **C-library allocator (glibc → mimalloc for libxml2/libmarpa) — NO GAIN, closed (2026-10-07).** glibc malloc/free is ~11.5% of self samples (libxml2 attribute strings, XPath node sets), but `LD_PRELOAD=libmimalloc.so.3` cut instructions only 2.6–3% while cycles rose 5% and task-clock 12% on 2609.30034.
- **`SymHashMap` negative string probes — FIXED in the 2026-09-03 source snapshot.**
  `get`/`get_mut`/`contains_key`/`remove` resolve with non-interning
  `arena::get`, so misses do not grow the thread-local arena. No isolated A/B
  was recorded; retain the invariant and its unit coverage.
- **Eager `Debug!` diagnostics on text-absorption path — FIXED (`80999906da`, 2026-08-23).**
  `Debug!` and `generate_message!` built debug strings and serialized XML subtrees via `node_to_string` before checking verbosity gates. Gating on `debug_record_enabled()` cut `2304.10050` from **6.21 → 2.71 s (−56%)**, and 82-paper sweep from **229.3 → 200.0 s (−12.8%)**, with byte-identical output.
- **FxHash libxml node-cache — FIXED & SHIPPED (2026-07-20).**
  Replaced std SipHash `RandomState` in `rust-libxml`'s `xmlNodePtr → Node` wrapper cache with a dependency-free FxHash pointer hasher. Wall time on node-heavy phases dropped by **~28–30%** (`1510.03361` 19.6→14.1 s; `1805.03265` tikz-cd 22.4→15.7 s). Published in **`libxml 0.3.16`** on crates.io.
- **DOM traversal mechanics — FIXED (2026-08-23).**
  `collect_walk_matches` sibling traversal (`get_first_child` / `get_next_sibling`) eliminated per-recursion-level `Vec<Node>` allocations (~2.4% self-time). `generate_id` parent-chain walk replaced per-call XPath `ancestor::*[@xml:id][1]` evaluation.
- **`is_noexpand_family` and fontmap memos — FIXED (2026-08-23).**
  Arena-indexed symbol vector memos eliminated string scanning on token meaning lookups and font mapping.
  A symbol's index is its arena *byte offset*, so the `is_noexpand_family` memo covers only the first 64 MiB of the
  arena (batch 56kg, WISDOM #86); unbounded it grew with the arena, to 1.5 GB after a long pgf path.
- **UTF-8 SIMD fastpath on `.cls`/`.sty` scan — FIXED (2026-08-18).**
  Replaced grapheme-aware lossy decode with byte-range scan, cutting ~3% CPU during package dependency scans.
- **Graphics pipeline (36.5% → 8.9% wall) — FIXED.**
  In-doc coalescing (`48fd96ac75`), persistent disk cache, vector-SVG fast path (`fig8.pdf` 32.4→0.3 s, ~130×), vector-PDF auto-detect, and worker count bounding (8 workers max).
- **Codehigh LuaTeX O(n²) parser timeout — FIXED (Batch 54k, `86e764fda4`, 2026-09-02).**
  Degraded unsupported codehigh LuaTeX tokenizer path to plain verbatim, eliminating multi-minute timeouts across documentation sweeps.
- **One-Borrow Gullet Checkpoint & Duty-Cycled Cycle Guard — FIXED (2026-07-29).**
  Merged 3 RefCell borrows into 1 in gullet token reading; duty-cycled active cycle guard (2,048 of every 16,384 tokens; 4,096 of every 32,768 since `MAX_WINDOW` 32, OD #538) cut 2405.14114 by −10.1%.
- **CrossRef O(n²) → O(n) on 40k split docs — FIXED (`4ec2587993`, 2026-07-06).**
  Restored page-node walk in `fill_in_frags` and memoized sibling index in `fill_in_relations`; dropped CrossRef on 40,201-page split doc from 40m47s to 6.1s (18.6× whole-run speedup).
- **`build` phase quadratic — FIXED (`335b6b83`, ~20×).** `math0605199`
  44.9 s → 2.1 s. Hoisted `record_node_ids` out of grandchild move loop; build is now linear (~0.8 ms/formula).
- **P1 digest + build (pure-Rust hot path) — CLOSED 2026-05-19.** Residual
  digest cost is structural to TeX semantics, not a translation accident. perf
  floor is the `state.meaning` SwissTable double-probe.
- **dhat allocation sweep — DONE (faithful, output byte-identical).** Cut
  multi-GB of *churn* (allocator pressure / RSS) via `serialize_aux` growing buffer,
  tag action list borrowing, and in-place `fixedformat`/`get_node_qname`.
- **XSLT deep-DOM copy + max-depth — DONE.** `dup()` → `Rc clone()`
  (−120–130 MB/paper); `xsltMaxDepth = 1000` graceful abort vs OOM.
- **PGO / `target-cpu` (v3/native) — NO GAIN, closed.** maxperf is already at
  the fat-LTO + CGU1 ceiling; engine isn't SIMD-amenable (branchy catcode/macro dispatch).
- **Startup dump-parse lever (~50 ms of ~161 ms floor) — declined** as too
  small for release-critical risk; amortized to noise on long papers.
- **`build-std` (panic_abort) — PARKED.** −0.11 MB (0.2%); `.eh_frame` is from
  static C deps (mimalloc/libmarpa/zstd).


---

## Math-parser routing — current state

HYBRID routing by default (`latexml_math_parser/src/parser.rs::parse_marpa`).
One recognizer pass → one bocage; routing branches on
`Bocage::ambiguity_metric()`:

- `metric == 1` (unambiguous, 60–87% of corpus formulae) → ordinary
  `Tree::next()` + `Actions::get_tree`; skips ASF entirely.
- `metric ≥ 2`, and-node count ≤ `HYBRID_AND_NODE_LIMIT` (default 500) → ASF
  traversal (`MathTraverser`), one post-order pass with subtree sharing. The count
  is in byte-rule units: marpa-asf ≥ 0.4 counts a byte-class token (`lex_char`,
  `digit`) as the two nodes the per-byte alternative rules made, so the cap routes
  every formula as before byte classes became terminals. Do not "simplify" that
  normalization away: it moves the cap (3 readings changed in 440 papers without it).
- `metric ≥ 2`, bocage exceeds the cap → libmarpa Tree iterator on the same
  bocage with the six legacy convergence caps. Sidesteps the ASF allocation
  cliff.

The 500-and-node cap exists because downstream consumers can't usefully process
more than a handful of parses; a bigger bocage is a **pipeline-flaw signal**
(tighten the grammar, don't raise the cap). Override:
`LATEXML_MARPA_HYBRID_AND_NODE_LIMIT=N` (`0`/`none` disables).

Escape hatches (divergence debugging only): `LATEXML_MARPA_LEGACY=1` (pure Tree
iteration), `LATEXML_MARPA_ASF_ONLY=1` (pure ASF). Audit knobs:
`LATEXML_MATH_AMBIGUITY_AUDIT=1`, `LATEXML_MARPA_HYBRID_AUDIT_PARITY=1`,
`LATEXML_MARPA_ASF_AUDIT=1`, `MARPA_ASF_STATS=1`.

**ASF gain** is asymptotic (cost ∝ glade count, not tree count): typical arXiv
formulae (5–50 trees) ~2–5×; pathological (hundreds–thousands of trees)
10–87×. HYBRID achieves LEGACY parity (+0.5% on a 100-paper math-bound sample,
n=98 both-OK, zero OOM; the cap fixed 19 OOMs the no-cap hybrid produced).

**Settled negative micro-opts (re-litigate only on new evidence):**
`XM::Lexeme → Rc<str>` ~0%; `MathTraverser::ParseTree = Rc<…>` ~0%; marpa
`HashMap → Vec<Option<_>>` ~3%; marpa glades→Vec ~3%; SmallVec for
`Symch.factorings` +72 MB RAM for ~0 gain (closed). Total Rust-side micro-opt
~6%; HYBRID-routing delivered the ~37% for LEGACY parity. The residual
ASF→LEGACY gap is structural (glade bookkeeping) — further wins are in
libmarpa C-side bocage walking (out of scope). On the recognizer side, byte classes
as terminals (marpa-asf 0.4.0, P3) halved the recognizer.

---

## Build-pipeline (binary perf + size)

The release deliverable is a maximally-performant, smallest `latexml_oxide`
(`maxperf`: opt-3, fat-LTO, CGU=1, panic=abort, stripped,
`--no-default-features --features runtime-bindings`). **Prerequisite for any
`-Z build-std`/codegen lever:** pin the nightly (`rust-toolchain.toml`) so
codegen is reproducible (nightly churn renamed
`panic_immediate_abort` → `-Cpanic=immediate-abort` mid-evaluation once).

**Size is structural, not waste (decision 2026-06-11: accept ~47 MB).** The
binary is ~60,000 small functions (one per `\def`/construct), NOT a few fat
generics: `package + engine + contrib + core ≈ 17 MiB` of attributable binding
code is the cost of porting LaTeXML's whole macro surface to native code.
`[59740 Others] = 26.4 MiB (79% of .text)`. There is no single fat generic to
de-monomorphize → no cheap size lever; the only knobs (drop package coverage;
data-table binding encoding) both fight the project's goals. Dumps gzip to
~870 KB (not the size driver). `runtime-bindings` (rhai) costs +2.23 MB (~4.8%)
— shipping it is the current decision (runtime opt-in, default conversions
unaffected); a lean + `+bindings` two-artifact split is the clean fallback if
size becomes a hard requirement.

Reproduce the size breakdown (symbol-preserving, no-LTO so code stays
attributed to its origin crate):
```
CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=1 \
CARGO_PROFILE_RELEASE_LTO=off \
cargo bloat --release --no-default-features --features runtime-bindings \
  --bin latexml_oxide --crates        # drop --crates, add -n 30 for per-function
```

---

## Standing performance corpus

Idle-serial CLI (no `cortex_worker`), publish-grade binary:

```bash
target/release/latexml_oxide \
  --preload=ar5iv.sty \
  --path=$HOME/git/ar5iv-bindings/bindings \
  --dest=/tmp/out.html --timeout=60 <main.tex>
```

Papers under `data/10k_sandbox/<id>.zip`; `complex/si.tex` in-tree. Helper:
`tools/run_perf_corpus.sh`.

### Baseline (2026-04-30, release) — STALE, re-baseline scheduled

**The 2026-07-02 audit flags this baseline as two months stale** (many engine
changes since, incl. the noexpand redesign — see the audit log). Re-run the
corpus on an idle box after the full-arXiv fleet completes (~2026-07-04) and
record a new dated sub-heading below.

| Paper | Wall | Note |
|---|---:|---|
| `0906.1883` | 0.76s | aa, birkmult |
| `1011.1955` | 3.88s | math-parser bound |
| `1009.1431` | 2.19s | — |
| `1008.4386` | 3.17s | near-threshold |
| `0909.2656` | 2.56s | — |
| `0911.4739` | 2.74s | JHEP |
| `1005.1610` | 4.37s | post/graphics bound |
| `0803.0466` | 2.30s | aa |
| `complex/si.tex` | 1.28s | siunitx-heavy |

**Regression trigger:** any corpus entry drifting **> +15%** wall vs the last
recorded baseline is a regression signal. Record a new dated sub-heading; do
not overwrite history.

**perf signatures:** `1011.1955` (3.78 s, single-core) is math/body-bound — top
symbols `marpa_r_earleme_complete` (7.5%), `postdot_items_create` (6.6%),
`bv_scan`, `marpa_b_new`, `transitive_closure`; `--nomathparse` makes the Marpa
band vanish. `1005.1610` (2.83 s, 3.9 CPUs) is parallel external-graphics-bound
(`gs`/`convert`/zlib in children; Rust-side Marpa <1%).

### Math-bound corpus measurement (HYBRID regression watch)

```bash
# --no-default-features drops runtime-bindings (a default) so the untrusted-input
# worker has no Rhai/command-exec surface (SAFETY.md); also drops test-utils.
cargo build --release --bin cortex_worker --no-default-features --features cortex
tools/benchmark_canvas.sh --input-dir <math-bound-100-zips>/in \
  --output-dir /tmp/out_hybrid --workers 8 --timeout 180
# LEGACY control: prefix with `env LATEXML_MARPA_LEGACY=1`
```
Quiet-host baseline: HYBRID +0.5% vs LEGACY on n=98 both-OK. Re-run on every
meaningful marpa/math-parser change; flag if HYBRID climbs toward LEGACY.

---

## Optimisation acceptance checklist

Before merging a performance change:

1. Release-mode before/after for the standing corpus.
2. One targeted benchmark for the suspected bottleneck.
3. Compare output status + lightweight structural metrics (output-neutrality
   is non-negotiable — a perf change that alters output is a bug; verify with a
   structural diff, not just error counts).
4. Report wall, user/sys CPU, max RSS, phase timings.
5. State the expected workload boundary and any fallback path.
6. Keep the change easy to disable if it relies on a heuristic.

For math-parser changes additionally record: parse-count distribution, total
math-parse time, MathML/XMath count, formulae using a cache path. Review
structural math output on math-heavy fixtures before treating it as a win.

---

## Graphics — completed work (breadcrumbs for regression triage)

- **In-doc coalescing** (`48fd96ac75`) — `Plan::Copy`/`Plan::Convert` key on
  `(SHA-256(content), graphicx_options)` (SipHash until PERFF, whose `SourceDigest` also keys the cache).
  arXiv:2402.01336 1083 nodes → 17 files.
- **Persistent on-disk cache** — SHA-256 of `source‖page‖density‖target-ext` at
  `$XDG_CACHE_HOME/latexml-oxide/graphics/<aa>/<hash>.<ext>` + `.dims` sidecar
  (Perl `LaTeXML.cache` parity). Multi-process safe (tmp+atomic rename,
  copy-on-read — a hard link let an edited output rewrite the entry, GFXHARDLINK — and a `flock` LRU
  that prunes to 90 % of the cap and walks only when a `.usage` tally passes it or an hour after
  the last walk, GCACHECHURN). Warm 9.55→5.07 s on 1909.03909. Overrides:
  `LATEXML_GRAPHICS_CACHE_OFF=1`, `LATEXML_GRAPHICS_CACHE_DIR`,
  `LATEXML_GRAPHICS_CACHE_MAX_MB` (default 2048).
- **Vector-SVG fast path** (#902) — `--graphics-svg-threshold-kb N` bypasses
  ImageMagick for vector PDFs. `fig8.pdf` 32.4→0.3 s (~130×).
- **Vector-PDF auto-detect** — `cortex_worker` ar5iv profile passes
  `graphics_svg_threshold_kb: 0`; routes every PDF ≤500 KiB to SVG, raster-bearing
  ones included (PR 816: labels stay vector, the raster keeps its own resolution;
  measured 2026-11-14 over 673 such arXiv figures, mutool's SVG costs −8 ms CPU
  median per figure and 70 vs 157 MB gzipped against the PNG path). PNG on converter
  failure, timeout or >8 MB output, and where the SVG draws a raster larger than
  its own pixels (OD #1034). Overrides:
  `LATEXML_GRAPHICS_VECTOR_AUTO_OFF=1` or `--graphics-svg-threshold-kb N>0`.
- **Sandbox worker default 20 → 8** — gs/convert fork-exec contention made
  graphics-bound papers 5–10× slower at 20 workers; raise `--workers` only when
  the canvas is known compute-bound.

Output-size regression fixtures: `0809.3849`, `0908.3201`, `1003.0368`,
`0803.4343`, `0907.4282`.

---

## Mini-benchmark: beat 2× pdflatex on `1910.01256` — MET

0.71 s release (full post-processing) vs pdflatex idle ~1.11 s — 3.13× margin
on the 2.22 s gate. Re-measure under the SYNC_STATUS "Acceptance gates" recipe
after any large landing; flag if margin < 1.5×.

## Closed investigations 2026-07-31 (131 MB witness campaign) — do not re-attempt without new conditions

Both measured on `flat_index.tex` at `--max-memory 48000`, maxperf, against the
campaign baseline (32:56 wall / 1942.9 s user, md5 `df589fcfd8…`; full series in
the STREAMING_CORE_DESIGN "PERF CONSOLIDATION" entry).

- **libxml2→mimalloc routing (`xmlMemSetup`): CLOSED — slower, reverted.**
  36:20 (+10%) vs a pre-registered >10%-faster keep bar. Not allocator
  overhead: the routing changed the RSS trajectory and the soft-RSS yield
  trigger feeds on RSS — 1,507 → 1,738,832 yields, 6,050 → 37,945 segments,
  and per-segment overhead ate the win. Peak RSS **−19%** (31.5 → 25.5 GB) is
  real: re-attempt ONLY for a memory-bound target, with segmentation pinned
  (fixed `LATEXML_SPILL_AT_MIB`/floor) so the trigger cannot confound. Fork
  branch `feat-xml-mem-setup` (rust-libxml, unmerged) has the wrapper ready.
- **MathParse ambiguity reduction: CLOSED — no lever exists on this workload.**
  The hybrid dispatch routes by RAW Marpa ambiguity (unambiguous → cheap
  tree-iter, no ASF). On the 19.9 MB witness slice the ASF never executed at
  all (`MARPA_ASF_STATS` snapshot `None` — that IS the measurement); on
  `si.tex` ASF engages but `max_factorings=1`. There is no
  discarded-enumeration pile to prune. MathParse's measured 41% ≈ 1.55 ms per
  formula of recognition + tree build + semantics + FFI: constant-factor
  levers only, no ≥40% single technique in the current architecture.

## Slow-call audit (perfect-kernel corpus) — user directive 2026-09-05

A conversion that takes more than about a minute must be **justified** by its
output: a large, highly structured, content-preserving XML/HTML. Anything else
is a performance root, and a long run that ends in a fatal with no output is
the worst case (time spent, nothing delivered).

Tool: `tools/perfect_kernel/slow_calls.sh <sweep_dir> [threshold_secs=60]` —
one row per slow document with the source size, the XML size, structure counts
(sections, `<Math>`, `<tabular>`, `<figure>`, `<picture>`/`<svg>`), the KB/s
rate and a verdict: `JUSTIFIED` (≥ 25 KB of XML per second, or ≥ 2 MB of
XML), `TIMEOUT` (killed at the cap), else `SUSPECT`. Run it after every sweep
and carry the SUSPECT/TIMEOUT rows into the LEDGER's sweep row as a perf
cluster (root-caused like any other: witness, mechanism, one lever per run).

Sweep #41 baseline (batch 56i release, 300 s cap): 65 calls over 60 s —
17 justified (source3 18 MB at 75 KB/s, circuitikzmanual 12.8 MB at 116 KB/s,
unicodefonttable 15.9 MB at 229 KB/s …), 14 timeouts (tzplot, tutodoc ×2 —
fixed in 56j — spreadtab ×2, pgf-periodictable, pgf-interference ×2,
latexsheet-esmx, kaytannollista-latexia, jpneduenumerate, chemobabel ×2,
bibleref-parse), 34 suspect, of which 21 ran 60–270 s and then died with a
0-byte XML (tikz-network 271 s, wtref-ja 242 s, pgf-spectraPreviewDataLSE
241 s, wheelchart 207 s, glossaries-extra-manual 155 s, datatool-user 144 s,
glossaries-user 144 s, tcolorbox 101 s, Explications_ScratchX 100 s, istgame
88 s, xebaposter, lie-hasse, handout, quran ×2, texnegar ×3, polyglossia,
tikz-among-us, latexbangla, expkv-bundle) and 13 delivered small outputs
slowly (platexcheat ×4 at ~265 s for 250 KB, tabularray 216 s for 1.9 MB,
rulercompass 103 s for 81 KB, tilings, graph35, functional, spath3,
tkz-grapheur-exemples). The 0-byte-fatal group is the first target: those
runs are pure waste.

## OPEN PROGRAM 2026-09-18 — pgf/TikZ throughput: reach pdflatex speed (user directive; the first profile below was UNSYMBOLIZED and proves nothing about flatness)

`tikz-network.tex` (170 TikZ pictures, 0 errors) is the perfect-kernel corpus's
largest sanctioned slow call at ~222 s under the sweep; pdflatex needs 34 s for
the same manual (the intrinsic-cost oracle), so latexml-oxide runs at ~6× native
on real pgf expansion (every `\Vertex` fires ~10 `\tikzset` + `\ifthenelse` +
pgfkeys + a pgf scope, tikz-network.sty:407-520). `perf record` over the full run
(root-causer `~/data/pk_agents/w23/regr85/tikz-network-perf/`, `perf_top40_*`):
Rust engine 84 % self time with **no symbol above 0.7 %** (token inner loop —
`read_cs_name_inner`, `Mouth::open`, `read_dimension`), libxml2 0.08 %, no math
(pictures emit `svg:g`). Not quadratic, not clone churn, not the parser — a diffuse
constant factor; the only engine-wide gains are the sub-1 % token-throughput
items above. The one measurable band, kpsewhich subprocesses at 8–15 %, appears
ONLY when `TEXMF*` is left unpinned (the dual-TL guard, pathname.rs:184, then
forks `kpsewhich` per candidate list — 108 of them always-missing `*.rhai`
binding probes); the sweep pins it (`run_doc.sh:42-46`), so the 222 s is already
the fast path. zx-calculus (191 s) and tkz-grapheur (187 s) are the same family.
**Reopened the same day (user: "We can be as fast").** The "flat profile" was taken on
the stripped `--release` binary — every Rust frame was a hex address, so the
0.7 % ceiling per symbol is an artifact of missing symbols, not evidence of a
diffuse cost. Program: (1) `cargo build --profile bench` (symbols) in its own
`CARGO_TARGET_DIR`; (2) `perf record --call-graph lbr` on one heavy picture
(`~/data/pk_agents/w23/regr85/tikz-network-perf/picC.tex`) and on the manual,
`perf report --no-inline` ranked by self time; (3) one lever per run with
pre-registered bars: tikz-network wall (222 s → target 34 s), picC wall, a
non-TikZ control (a 200-page text manual) unchanged, `perf stat` instructions.
Suspects to rank: token interning/arena pins per `\csname`, `Tokens` clones in
`\pgfmath`/`\pgfkeys` expansion, the pushback/mouth structure, per-token state
lookups (catcode, meaning), `check_timeout` cadence, definition dispatch, the
SVG driver's path building. Tracked in `docs/perfect_kernel/PLANS.md` item 7.

**Symbolized profile (2026-09-18, `~/data/pk_agents/w23/perf_pgf/NOTES.md`).**
picC (one heavy picture): 887 M token reads, 35.8 ns and 632 instructions per
token, IPC 3.17; pdflatex runs 6.07× fewer instructions on the same input — a
document-model constant factor, linear in pictures. Top self time on the manual:
`read_internal_token_checked` 9.9 %, `read_x_token` 5.5 %, `read_balanced_with_close`
4.8 %, `read_arguments` 3.1 %, `substitute_parameters` 3.1 %, `Parameter::read`
2.6 %, `assign_internal` 2.4 % — and a **14 % inclusive `getenv` band**:
`Parameters::read_arguments`/`read_arguments_and_digest` called
`std::env::var("LXML_TRACE_ARGS")` on EVERY macro/primitive/constructor
invocation (the environment lock plus a byte scan of `environ`, longer under the
`TEXMF*` pin). The stripped profile had shown it only as ambient libc.

**Lever 1 landed (batch 56da): the trace switch read once** (`Lazy<Option<String>>`,
parameter.rs — gullet.rs's `TRACE_GROUP_END` idiom). Bars, picC under a loaded
host (`perf stat` instructions are load-independent): 559.5 G → 497.8 G
instructions (−11.0 %), wall 37.9 s → 33.3 s (−12.2 %), XML byte-identical;
tikz-network's manual to be read off sweep 89.

**Lever A landed (batch 56db): `if_count`/`if_limit` are typed `State` fields**
(P4; `State::if_count`, `next_if_id()`/`if_limit()`/`set_if_limit()`). Every
`\if…` paid a Value lookup, an `assign_internal(Global)` — the `\globaldefs`
probe plus the undo-frame walk with a hashbrown `remove_entry` per open group —
and a second, always-missing Value lookup for the limit. Perl assigns `if_count`
`'global'` (Conditional.pm:62) and keeps `$LaTeXML::IF_LIMIT` as a plain global,
so the typed scalars are the same counter; both keys were already dump-skipped.
Bar ≤ 487 G, measured picC 497.8 G → 475.7 G instructions (−4.4 %, `perf stat`,
XML byte-identical, 0 errors).

**Lever B measured and reverted (2026-09-18)**: `noexpand_shadowed` early-out
through the memoized `is_noexpand_family` plus settling the memo at the
producer — picC 475.7 G → 477.4 G instructions (+0.35 %): for the ~all
non-family CS tokens the thread-local memo probe costs more than the
`with_str` prefix scan it replaced; the producer-time memo has no measurable
effect. Correct (reviewed) but not a win; only the B3 shape (a family bit in
`Token`'s padding byte, set at construction) can remove the probe — deferred
with P5.

**Lever C landed (batch 56de): one borrow per scanned brace.** Every `{`/`}`
(tex.web §358 `incr`/`decr(align_state)`) paid a `locals!()` borrow for the
trace's `before` value, a `locals_mut!()` for the bump, and a call into
`trace_align_state` that dereferenced the off-by-default switch — now one
`shift_align_group_count` borrow, the trace read behind the switch. Bar ≤ 468 G,
measured picC 475.7 G → 467.4 G (−1.7 %), XML byte-identical. Not taken: gating
the mutation on `has_reading_alignment()` — the count stack is also pushed
without a reading alignment (`gullet.rs:2524`, the unit test at
`local_assignments.rs:333`), so the symmetric-skip argument does not hold as
stated; revisit only with a tex.web §774-shaped `push_alignment` model.

**Lever D landed (batch 56df): `substitute_parameters` sized to template +
arguments.** The result `Vec` was sized to the template alone, so every
argument-bearing expansion regrew; now the template length plus the sum of the
present arguments' lengths (exact for the single-use body, one regrow for a
reused argument), and a body naming no parameter (`\@gobble`, `\use_none:n`)
keeps the template-only size so an empty result stays allocation-free (the
reviewer's catch: the unguarded bound gave every gobble a malloc/free pair).
Bar ≤ 472 G, measured picC 467.4 G → 465.2 G (−0.5 %, the bar missed by 0.3
points; landed as a byte-identical net positive).

**Lever E landed (batch 56dg): no String per number read.** `read_normal_integer`
stringified every token it read (`Token::to_string()` = arena `with_str` +
`fmt::write` + a heap String) to test for a decimal digit, then dropped the
String on the common internal-quantity path (`\pgf@x`, a count register); now a
non-allocating `with_str` digit peek, the String built only in the decimal arm
(tex.web §440-448 `scan_int` inspects codes, never text). Bar ≤ 458 G, measured
picC 465.2 G → 459.6 G (−1.2 %, bar missed by 0.35 points; byte-identical).

**Round 2 profile (2026-09-18, `~/data/pk_agents/w23/perf_pgf/round2/NOTES.md`,
on the lever-D binary):** 887,136,902 token reads per picC — unchanged by every
lever (they cut cost per token, never the count); document-to-package token ratio
≈ 1:3,000,000, so the cost is the pgf interpreter's macro bodies; pgfmath is
already a native f64 binding. Self-time bands: token I/O ≈ 32 %
(`read_internal_token_checked` 12.5 %, `read_x_token` 6.4 %,
`read_balanced_with_close` 5.7 %), argument read + substitution ≈ 14 %, meaning
resolution ≈ 8-9 % (every CS resolves twice: `read_x_token` then
`stomach::invoke_token`, tex.web §340-341 resolves once), allocator ≈ 7 %,
dispatch ≈ 6 %. Ranked next: (G) resolve each token's meaning once — a
one-slot resolved-definition cache from `read_x_token` to `invoke_token`,
invalidated on meaning assignment; HIGH value, HIGH risk; bar ≤ 452 G. (F) the
no-expand probe as an unchecked per-symbol bitset (`#[thread_local]
UnsafeCell<Vec<u8>>`) — the naive memo route is lever B's dead end, the residual
is the `RefCell` borrow; the per-Token pad-byte bit is REJECTED (Token is Copy,
rebuilt by `T_CS!` and dump replay, so a family-named token off the producer
would misroute in `meaning_key`); MED risk, ≈1.5-2 %. (I) `unread_expansion`'s
manual reverse-push loop as one `extend` — verify LLVM has not fused it; < 0.5 %.

**Lever G measured and reverted (2026-09-18, design
`~/data/pk_agents/w23/perf_pgf/leverG/NOTES.md`)**: the second meaning
resolution costs only 0.72 % of cycles (`lookup_digestable_definition` under
`invoke_token`; the round-2 2-3 % estimate was wrong), and carrying the
resolved `Stored` from `read_x_token` to `invoke_token` on the stack — the
low-risk shape, no cache, no invalidation — measured picC 459.6 G → 466.9 G
(+1.6 %): the `Stored` clone on the read side costs more than the hashbrown
probe it saves (`invoke_token` cloned only `entry.front()`; the read-side
clone runs inside `with_meaning`'s borrow). Dead end; the thread-local-slot
shape was ruled out in the design for a larger invalidation surface with
the same clone.

Cumulative on picC since the program opened: 559.5 G → 459.6 G instructions
(−17.9 %); 4.97× pdflatex's 92.4 G (was 6.07×).

**Direction (user, 2026-09-18):** gains must be algorithmic and strategic;
the gullet, stomach, mouth and document stay ergonomic and idiomatic — no
caches of resolved state, carried meanings, scratch buffers or unsafe cells
(levers B and G, both reverted, were that shape and both measured worse).
The allocator study (`~/data/pk_agents/w23/perf_pgf/alloc/NOTES.md`) confirms
the residual there is ≈ 8 % of cycles, ~5 % of it values that escape (Perl
returns them too) and ≤ 2 % scratch-buffer micro-levers — not pursued.

**Where picC's tokens actually go (`~/data/pk_agents/w23/perf_pgf/token_budget/NOTES.md`,
pdflatex `\tracingmacros` as the oracle, 43.3 M expansions on the one picture):
97.65 % expl3 — datatool v3's CSV parser, which tikz-network's `\Vertices`/`\Edges`
re-run per row (`\DTLloaddb` re-parses the file on every call, `\DTLforeach` re-walks
the db per row, datatool re-types every field each pass); pgf's own layers are
< 2 % (pgfmath 0.6 %, already native; tikz frontend 0.03 %). Rust and pdflatex
expand the same raw bodies the same number of times (SHARED cost; 20.5 token
reads per expansion). So "the pgf case" is the expl3/datatool case, and the
strategic lever is a native datatool database layer — `\DTLloaddb` (CSV → rows,
cached by file), `\DTLforeach`/`\DTLforeachkeyinrow`, `\DTLifeq`, the row getters —
scoped to the used slice, the rest forwarded raw; bar picC ≤ ~30 M token reads.
General expl3 levers that help every expl3-heavy manual: native `\tl_map_function`
/ `\__tl_range_*` (33.8 % of the expl3 expansions) and `\int_eval:n` /
`\int_compare:nNnTF` (27 %). l3regex native is a settled dead end (removed
2026-06-20).

**Corpus weight (`~/data/pk_agents/w23/perf_pgf/token_budget2/NOTES.md`, the
same tally on the other slow manuals and over all 2,374 logs):** tikz-network's
datatool shape is a narrow outlier (21 manuals, 10 % of the pgf wall). The
dominant pattern is the style-heavy tikz diagram, and there the budget is
**pgfkeys dispatch** — zx-calculus 74-79 % of expansions (`\pgfkeyscurrentkey`,
`\pgfkeys@splitter`, `\pgfkeys@spdef`, `\pgfkeys@parse@main`, `\pgfkeys@ifcsname`);
pgfplots/pgf-interference are l3fp (64 %); tabularray is pure l3 tl/prop. 827
manuals load `pgfkeys.code.tex` = 6,057 s = **69 % of the corpus wall** (tcolorbox's
option system is pgfkeys too); estimate 1,500-2,500 s (17-29 %) removable.
pgfmath is already native on both sides; pgfkeys runs 100 % raw in Rust
(`pgfkeys_sty.rs`, a 7-line shim) and in Perl, whose own native engine
(`pgfkeys.code.tex.ltxml:40-544`) is disabled as "not quite right or complete".
**The strategic lever is a native pgfkeys dispatch, Perl-anchored, with the key
tree kept in the raw `\csname` storage so every package that pokes it keeps
working and a raw fallback for the long tail** — design in
`~/data/pk_agents/w23/perf_pgf/pgfkeys_native/NOTES.md`, MEASURED on the Rust
side (bench binary, body-present vs body-absent): the style-heavy ZX circuit is
57.9 % body instructions and a 40-box tcolorbox document 61.6 %, of which the
per-node option dispatch alone is 35 % of a conversion (300 styled nodes with
vs without a 9-key style list: 15.18 G vs 9.85 G). Shape: the
`pgfmath_code_tex.rs` pattern — load the whole raw `pgfkeys.code.tex`, then
override only the hot entry points natively on the SAME `\pgfk@<key>` csname
storage (`\pgfkeys@ifcsname`, `\pgfkeysifdefined`, `\pgfkeysgetvalue`,
`\pgfkeysvalueof`, `\pgfkeyssetvalue`, `\pgfkeyslet` first: slice 0, XML cannot
change; then the `\pgfkeys{}`/`\pgfkeysalso{}`/`\pgfqkeys{}{}` parse+dispatch loop
over `.code`/`.style`/`.default`/`.initial`/`.cd`/store keys with a three-probe raw
fallback — `\ifpgfkeysfilteringisactive`, `\ifpgfkeys@syntax@handlers`,
`\pgfkeys@case@three` rebound — and per-key unknown → raw `\pgfkeys@unknown`:
slice 1; `\pgfkeysdef` family: slice 2). Handlers stay raw (they are keys under
`/handlers/`; the native path invokes their `.@cmd`), so this is strictly more
complete than Perl's abandoned engine (its stubbed filtering/family/syntax
handlers, `pgfkeys.code.tex.ltxml:170/463/522`, run real TeX here). TDD: an
ON/OFF switch and ten ≤15-line fixtures requiring byte-identical core XML; bars
zx_full 25.42 G, tcb_full 18.23 G, keys_heavy 15.18 G, picC unchanged.

**Slice 0 landed (batch 56dk): the eight leaf accessors native**
(`pgfkeys_code_tex.rs`: `\pgfkeys@ifcsname`, `\pgfkeysifdefined`,
`\pgfkeysifassignable`, `\pgfkeysgetvalue`, `\pgfkeyslet`, `\pgfkeyssetvalue`,
`\pgfkeysaddvalue`, `\pgfkeysvalueof`; the raw file loads whole first; values
stored verbatim, parameter-free and unpacked; `\pgfkeysvalueof` `\relax`-defines
an undefined name as `\csname` does — the differential harness caught that one).
Measured, byte-identical XML: zx_full 25.51 G → 23.28 G (−8.7 %), tcb_full
18.31 G → 17.59 G (−3.9 %), keys_heavy 15.23 G → 14.74 G (−3.2 %), picC unchanged
(datatool-bound tripwire). Five fixtures under
`latexml_oxide/tests/cluster_regressions/pgfkeys/` run ON and OFF: the
`LATEXML_PGFKEYS_NATIVE=0` switch (read once at binding load, a development
differential like `LATEXML_POST_STREAM_SPLIT`) keeps the raw accessors, and
the guard requires byte-identical core XML both ways. The review of slice 0
found two more divergences the first fixtures did not reach — `\pgfkeysvalueof`
on an undefined key is the raw file's `\pgfkeys@relax`, never a `\csname`
definition of the key (:193-194), and `\pgfkeysaddvalue` assigns locally
(:125-135) — both fixed and pinned by the extended accessors fixture.

**Slice 1 landed (batch 56dl, corrected in 56dn): the parse-and-dispatch loop
native.** `\pgfkeys{}`, `\pgfkeysalso{}` and `\pgfqkeys{}{}` are macros (as in
the raw file, :320/:589/:607 — a `}` where their list should be is refused like
any macro argument) expanding to internal primitives that put the list FLAT into
the stream as `<items>,\pgfkeys@mainstop` and run one step; the step is a
locked primitive under the raw macro's own name, `\pgfkeys@parse`: it reads one
item up to its top-level `,` (`\pgfkeys@@normal#1,`), resolves it —
`\pgfkeys@unpack`'s key/value split and `\pgfkeys@spdef` space stripping, the
default-path prefix, `\pgfkeyscurrentkey`/`RAW`/`name` and `\pgfkeys@pathtoks`,
the `.@def` default and `\pgfkeysvaluerequired`, cases one/two/three and
`\pgfkeys@unknown`, first-char syntax handlers — and puts back
`\iftrue\iftrue <handler tokens> \fi\fi \pgfkeys@parse` (one `\fi` after an empty key). Every token a handler can see is
raw's: the handler body runs in the main loop, where it may open a box or a
group that later stream tokens close (zx-calculus's `/tikz/on layer/.code=
{\pgfonlayer{#1}\begingroup\aftergroup\endpgfonlayer\aftergroup\endgroup}`,
tikzlibraryzx-calculus.code.tex:2415 — a nested `digest` of the body hit the
end of its mouth inside the `\hbox`, zx_full 0 → 29 errors); a handler that
scans forward sees the real remaining keys (robust-externalize's placeholder
re-scan swept a Rust-side continuation token into a key name, sweep #95
14 → 204 errors); a handler that over-grabs one token takes the inert `\fi`
`\pgfkeys@unpack` leaves (:382-388), not the continuation (the same manual's
`\robExtArgumentList` m-grab, sty:4230, made `/robExt/\lx@pgfkeys@set{@}parse`
and a recursion Fatal). Two earlier shapes were measured and dropped: a braced
`{rest}` argument re-read per item (tcb_full +7 %) and a thread-local slot table
(faithful to nothing a handler can scan). `run_handler` lets `\pgfkeys@code` to
`\relax` when the handler is absent (`\pgfkeysgetvalue`, :175 — a rawstyles pgf
load reaches `\pgfkeys{/pgf/.is family}` before the handlers exist,
pgfsys.code.tex:19; scsnowman-sample 318 → 1,001 errors + Fatal, chuushaku
423 → 994 without it); `\pgfkeys@spdef` strips EVERY leading space as the raw
chain does in this engine (parameter-text-initial space matched against the
run; Perl identical; neoschool's `\newtcolorbox` `, #1` + indented `[`);
filtering (`\ifpgfkeysfilteringisactive`) and a reconfigured case-three
dispatch hand the rest of the list to the raw step body
(`\futurelet\pgfkeys@possiblerelax\pgfkeys@parse@main`, :326), re-checked at
every step. Slice 0's `\pgfkeysvalueof` also learned to keep the raw
`\csname…\endcsname` shape (:194): the stored macro is reached in TWO expansion
steps, which circuitikz's `\unexpandedvalueof` (circuitikz-1.7.2-body.tex:987-998)
counts with a triple `\expandafter` — the one-step native handed its checker
the value's first token and the circuitikz manual a stray `\fi` (sweep #94).
Measured, byte-identical XML ON/OFF (56dn, the raw-stream shape; the slot-table
cut of 56dl read 10.62/13.25/11.90 G — the `\iftrue\iftrue…\fi\fi` and the macro
entry points cost 2-6 %, the price of a stream a handler can scan): zx_full 23.28 G →
**11.29 G (−51.5 %)**, tcb_full 17.59 G → **13.57 G (−22.9 %)**, keys_heavy
14.74 G → **12.10 G (−17.9 %)**, picC 459.6 → 457.6 G (datatool-bound); the
zx-calculus manual 150 → 73 s, the circuitikz manual 74 → 59 s. Cumulative for
the two slices: zx_full −56 %, tcb_full −26 %, keys_heavy −21 %. Fourteen fixtures now run
ON and OFF (`LATEXML_PGFKEYS_TRACE=1` prints one line per dispatched key, the
bisection aid). **Slice 2 landed (batch 56dp): the definition handlers native.** `.code`,
`.style`, `.initial`, `.default` and `.cd` (pgfkeys.code.tex:772, :826, :842,
:852, :994) and `\pgfkeysdef` under them (:648-652) run in Rust and store
exactly what the raw handlers store — `\pgfk@<key>/.@cmd` a `\long` macro with
the parameter text `#1\pgfeov` and a parameter-packed body, `/.@body` the code
verbatim (what `.append style`/`.add code`/`.show code` read back), `.style` as
`.code=\pgfkeysalso{…}` with the nested item's `\pgfkeyscurrentkey`/`name`/
`value` left behind as the raw handler leaves them, the handler's `#1\pgfeov`
argument as `\pgfkeyscurrentvalue` expanded once with one outer group stripped.
A native handler runs only while the handler key still holds the raw file's
definition (a `\let` snapshot `\lx@pgfkeys@raw@<h>` taken at load), so a
package that redefines `/handlers/.code` gets its own. Byte-identical ON/OFF:
zx_full 11.29 → **9.98 G (−11.6 %)**, tcb_full 13.57 → 13.39 G (−1.3 %),
keys_heavy and picC unchanged — the definition-phase lever the histogram
predicted (72 % of zx's dispatches, 23 % of tcb_full's, 4 % of the tcolorbox
manual's); the tcolorbox manual converts identically both ways. Cumulative for
the three slices: zx_full 25.51 → 9.98 G (−61 %), tcb_full 18.31 → 13.39 G
(−27 %), keys_heavy 15.23 → 12.09 G (−21 %). Fifteen fixtures run ON and OFF.

**The non-pgfkeys floor, profiled (2026-09-18, `~/data/pk_agents/w23/perf_pgf/tikzcore/`).**
keys_light (300 tikz nodes, no keys) runs at 8.47 G / 628 ms against pdflatex's
394 ms — about 1.1× at steady state once the one-time kpathsea directory scan
(~30 % of that small run) is set aside: pure TikZ is at parity, because
pdflatex's heaviest per-node layer, pgfmath (46 % of its expansions), is native
here (`pgfmath_code_tex.rs`), pgfsys is native, and the raw residual (pgfcore
soft-path 11 %, tikz@ frontend 3 %) is a fraction of an already-fast
conversion — there is no tikz-core lever. picC (457 G, 5.55× pdflatex) and the
tikz-network manual (2,784 G, 161 s vs 29 s, 5.48×) have self-time profiles
indistinguishable from each other and from a pure token interpreter (42 % token
I/O, 15 % argument reading, 13 % meaning resolution, native pgf 0.0 %, document
0.05 %): they are datatool v3, which splits every CSV line with l3regex
(`datatool.sty:10761-10817`, `\__regex_build_new_state:` 3,630× per two-row
`\Vertices`; 327,113 expansions per call, 60 % expl3 primitives, the public
`\DTL*` 0.1 %) and then walks rows with `\DTLforeach`/`\DTLifeq` cascades
(tikz-network.sty:793-817, :969-997). Perl ships no datatool binding and is as
slow. NEXT levers, ranked: (1) a native datatool CSV load that bypasses the
l3regex split and populates the identical DB store the getters read (`\DTLread`
:12227/:12799 → `\__datatool_load_csv:` :10817; field order, `#`/catcodes in
fields, numeric detection `\@dtl@checknumerical`; HIGH risk, on/off harness on
picC with `count(svg:g)==83`), (2) native `\DTLforeach`/`\DTLforeachkeyinrow`/
`\DTLifeq` over that store (MED); together they are the whole picC/tnman gap.
Porting l3regex natively is the settled dead end above. **Lever (1) landed as batch
56dt** (`datatool_sty.rs`, the design below, byte-identical registers to pdflatex on
17 probe CSVs): picC 458.2 → 423.4 G (−7.6 %), the tikz-network manual 180.6 →
165.5 s (−8.3 %) — the load is ~8 % of the document. **Lever (2) landed as batch
56du**: the walk itself is cheap; 95 % of a `\Vertices` call was `\DTLifeq`
(~20 per row, ~216 M instructions each: `\DTLifnumerical` ×2 through l3fp/l3regex
and two `\text_purify` passes). Native `\DTLifeq`/`\DTLifstringeq` (fp equality
when both operands parse as numbers, else the expanded string forms, folded
under `*`) with the loop left raw: picC 458.1 → **16.3 G (−96 %)**, 28.2 → 1.1 s;
the tikz-network manual 190.7 → **25.0 s** (on/off in one run), pdflatex 34.5 s on
the same host — the directive's headline document is past parity. The raw numeric branch in this engine was also
wrong (`\DTLifeq{5}{5.0}` false); the native follows pdflatex.

**The remaining slow calls, profiled (2026-09-19, `~/data/pk_agents/w23/perf_pgf/slow2/`).**
With tikz-network at pdflatex speed, the eight SUSPECT calls over 60 s were
profiled against pdflatex on the same host: pgf-spectra (90 s) runs at 0.77×
pdflatex's 118 s, tabularray (109 s) against a pdflatex that never finishes
(stuck at page 48 after 21 minutes), circularglyphs 1.4×, tilings 3.4× (62 s vs
18 s, inline), rulercompass and l3kernel source3 without a fair baseline here.
Every profile is the generic token interpreter (`read_internal_token_checked`
8-14 % on top everywhere, token I/O 21-64 %, argument reading 3-12 %, meaning
resolution 7-13 %); pgfmath, pgfsys and pgfkeys natives are cold, and no native
leaf remains — the hot code is the raw pgf-core drawing pipeline itself
(tilings: 63,100 key dispatches, 60 % `.try`, are under 0.5 % of its 1.7 G token
reads). A native `.try` (pgfkeys.code.tex:1024) is faithful and general but
worth under 0.5 % of wall — declined as a perf lever. The two real problems are
blowups, not per-token cost: pgf-PeriodicTable 344 s at 24.8 GB RSS building
282,289 `svg:g` (53 redraws × 118 cells; document/libxml self-time under 0.5 %,
the memory is the retained DOM) and wheelchart timing out at 400 s and 10 GB.
Wheelchart is settled (2026-09-19, DIFFICULT_CASES §D11): multiline `arc data`
under `arc around text` (wheelchart.sty:2938-3105, a per-line `text along path`
decoration walk whose arc-split step degenerates) spins every engine — pdflatex
produces no PDF in 120 s on a 10-line repro and sticks at page 20/56 on the
manual, Perl aborts on 100 l3fp errors in 9 s — and the 10 GB is transient
interpreter working set, not DOM or a leak; the regex at :2347-2351 is ~5 % of
self-time. The periodic table is settled by three batches (LEDGER 56dv-56dx): the
picture-end streaming seam plus the resident-wrapper spill bound the box tree,
a fused eager run restarts under `--streaming` from the CLI, and `remove_node`
now frees what it removes (the libxml fork left every removed subtree as an
orphan — ~5-6 MB per tikz picture, eager and streaming alike, a corpus-wide
memory lever). The manual streams to completion at the 6 GB ceiling (0 fatals,
3,326 pictures, 379 s); under the eager sweep's 420 s cap the fuse-then-restart
sequence still runs long, which is the residual for that one witness. Beyond them the next
general lever is the token itself (`Token` under 8 bytes and the allocator, P5),
which reaches every TikZ, pgf and expl3 document and is HARD.

**Native datatool load — the design (2026-09-18, `~/data/pk_agents/w23/perf_pgf/datatool/`).**
A loaded database is four global registers plus per-key indices, and every
reader is a delimited-macro consumer of them (datatool.sty): `\dtldb@<name>`
(toks, one row body per row: `\db@row@elt@w \db@row@id@w<id>\db@row@id@end@
[\db@col@id@w<i>\db@col@id@end@ \db@col@elt@w<val>\db@col@elt@end@ …]*
\db@row@id@w<id>… \db@row@elt@end@`, :3493/:3516, written :12473, read by
`\@dtl@foreachrow` :6843), `\dtlkeys@<name>` (toks, one column body per column:
`\db@plist@elt@w …col id, key, type, header… \db@plist@elt@end@`, :3465,
written :12336, read by `\dtlforeachkey` :6932), `\dtlrows@<name>` and
`\dtlcols@<name>` (ints, :3543-3544), and `\dtl@ci@<name>@<key>` (the column
index of a key, :12347). So a native load that writes byte-identical register
contents is transparent to every getter, and datatool's own DBTEX-v3 reload
(`\@dtl@reconstruct@data` :12073-12093) is the template: one `gset` of each
toks register, two int sets, one `\csgdef` per key. Measured on picC's 8-row
CSV ×200: the raw `\DTLloaddb` 0.807 s per load, the same database built by
`\DTLnewrow`/`\DTLnewdbentry` 0.637 s — the per-entry store's concat-middle
(:4791) is O(cols²) per row, so a native split that feeds `\DTLnewdbentry`
would win only 21 %; the lever must write the store directly. Parse rules to
reproduce byte-exact: separator `,`/delimiter `"` (:12267/:175), split keeping
spaces then rejoining a separator inside a quoted field (:12730/:12740),
doubled-delimiter unescape (:10800/:10811), surrounding-space trim (:181/:12759),
`csv-content=tex` (tikz-network's default: fields keep document catcodes) vs
`literal` (the six-case `\regex_replace_case_all` + `\tl_set_rescan`,
:12359-12378) vs `no-parse`, `\__datatool_parse:`/`\DTLdatumtype` column typing
(:12541, even under `convert-numbers=false`), blank lines ignored (:12401),
`omitlines`, `noheader`/`headers=`/`keys=` (:12292-12350). Harness:
`LATEXML_DATATOOL_NATIVE=0`, byte-identical XML on picC (`count(//svg:g)==83`)
and a datatool-user sample, plus `\DTLdbLog` (:12822) register dumps identical
on/off; fixtures `fix3.csv` (quoted embedded comma, numeric column, `#` in a
field, a blank line, `omitlines=1`). Perl has no datatool binding (parity-neutral).

The profile of the slice-1 binary (`~/data/pk_agents/w23/perf_pgf/slice2/`)
shows the residual is generic gullet macro machinery serving the RAW handler
bodies plus allocator churn; the dispatch histograms
(`LATEXML_PGFKEYS_TRACE=1`) put the definition handlers at 72 % of zx_full's
16,556 dispatches (`.code` 6,008, `.style` 4,891 — each `.style` a nested
`\pgfkeys{…/.code=\pgfkeysalso{#1}}`), ~50 % of a pgfplots example, 23 % of
tcb_full, and only 4 % of the tcolorbox manual, whose 2.39 M dispatches are 79 %
case one (USE) and 13 % `.try`. Ranked: (1) native `\pgfkeysdef` (:648) with
native `.code` (:772) and `.style` (:826) — the `/.@cmd` macro is `\long` with
parameter text `#1\pgfeov` and a PARAMETER-PACKED body, `/.@body` holds the
value verbatim (:651) and later `.append style`/`.add code`/`.show code`
(:783/:806/:837) read it, `.style` skips the nested `\pgfkeys`; keep
`\pgfkeysedef` (:653) raw first (the `\edef` timing seam); (2) `\pgfkeysdefargs`
(:675) / `\pgfkeysdefnargs` (:727) for the `n args` forms (three slots,
`/.@args` = `{pattern}\pgfeov`, the `/.@@body` indirection :753); (3) `.initial`/
`.default`/`.cd` as thin natives over `\pgfkeyssetvalue`/`\pgfkeysdefaultpath`;
(4) `.append style`/`.add code` deferred. For USE-heavy documents `.try` (:1024, a
full re-dispatch under `\ifpgfkeyssuccess`) is a natural slice 3, and the tikz
path-construction/`\pgfmath`/node-box floor (keys_heavy: 8.6 of 12.1 G is not
pgfkeys at all) outranks every remaining pgfkeys slice. Not lever inputs: chemobabel
(parked, LuaTeX-ja), lie-hasse (runaway TokenLimit after a mode-frame error —
separate bug), wheelchart (MemoryBudget runaway), l3kernel/source3 (memory). Settled dead ends: SmallVec-backed `Tokens` (blocked by
`Token == 8 B`, P5), pooled `Tokens` allocator and a reused `read_balanced`
scratch (both a public `Tokens` API change), lowering `read_balanced`'s cap 16
(net-neutral), LBR call graphs (unsupported on this PMU; use `--call-graph fp`),
and a full `perf report` call graph on the 610 MB bench binary (> 5 min symbol
load; use `-g none` flat self). Beyond these, closing the 6× needs fewer tokens
per picture (pgf binding emitting less) — the harder program.

## Many-author blocks: the names read once (C1, 2026-11-06)

Each contact of an author block read every queued name again (`queued_author_marks`, `queued_name_marks`,
`requesting_authors`), so the block's cost was names × contacts. `frontmatter/queue_reading.rs` reads each entry once and
keeps the reading in the state beside the queue (it is read again when a name's command changes meaning, forgotten when the
queue loses entries). `instructions:u`, `int142a-rel` → `C1-rel`, XML byte-identical: 2103.04797 (975 authors) 11.30 G → 8.14 G
(−28.0 %); 1901.01540 (1,202) 32.16 G → 14.23 G (−55.7 %); 2005.08745 (592, labelled: the Cut left them at once) 12.69 G →
12.70 G (+0.05 %); `hello.tex` 1.0810 G → 1.0812 G (+0.02 %); `b5_fill1000.tex` 11.563 G → 11.562 G. Generated blocks, 600
names: 300 marked `\affiliation`s 21.6 G → 4.4 G, the 20-entry list repeated after every name 175.3 G → 8.0 G. Left, both
synthetic-only so far: `relocate::for_run_names` per `\affiliation` after a long run (9.9 % of the 300 marked calls under
aastex631), `frontmatter_api::cut::place_uncut_copies`'s queue walk per repeated list (15 % of the repeated list, its copies'
`printed_marks_as_marks` reading the queue's marks). Guard `perfect_kernel_batchc1`.
