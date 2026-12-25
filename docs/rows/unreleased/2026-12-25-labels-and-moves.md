## Rows

v0.8.1:

  - BLXBIBROUTE — [bibliography] a biblatex paper that ships its `.bib` but no `.bbl` gets our own order and labels
    where biber follows the style: 100 of 142 such papers since 2511 (2603.03174 `[BR22]` for our `[2]`, 2608.08079,
    2603.09495). Sorting and label templates read from biblatex.def and the style's options, on the `.bst` interpreter's
    database. DG 2026-12-25: in v0.8.1 only if clean by 2027-01-03, else v0.8.2; 5
  - SCRIPTMINFF — [html] Firefox shrinks no index and no fraction part below 8pt; ar5iv.css states the sizes in `ic`,
    LaTeXML.css does not yet; 1
  - HSSRULE — [layout] a `\rule` between negative `\hspace`s is drawn in the wrong place (Young diagrams, 2402.04500);
    with HSSBOX; 1

v0.8.2:

  - MARPALIC — replace libmarpa's LGPL C in marpa (`marpa_obs.[ch]`, GNU obstack, LGPL-2.1+, incl. PERFJ's modified
    `c/marpa_obs.c` overlay; `marpa_avl`/`marpa_tavl`, libavl, LGPL-3.0+) with MIT code, release libmarpa-asf-sys, then
    drop `deny.toml`'s per-crate exception (DG 2026-11-15 "exception now, rewrite later"; license field fixed in 0.3.1);
    with it the fork's pre-existing `cargo fmt` drift in 6 files (PERFJc) — post-v0.8.0; 5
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
  - SQLITESTORE — (DG 2026-11-24) harden and productize the SQLite store that issue 995 introduced
    (`latexml_post/src/sqlite_store.rs`, `resource_cache.rs`) into the one shared cache layer, following Perl
    latexmlpost's `LaTeXML.cache` (names stay the same across a reconversion of the same file): safe for parallel
    threads in one process (a connection per thread or a small pool; no connection in a static, since the LSP forks) and
    for many processes where appropriate. Uses: (a) the resource-name cache per destination (as issue 995 ships it); (b)
    the image-conversion cache's metadata, host-wide: an indexed table replaces the `.dims` sidecars and the per-insert
    prune walk (LRU by last use, atomic claims so concurrent conversions do not convert one image twice), while the
    converted images stay content-addressed files (with GFXHARDLINK's copy delivery; GCACHECHURN, FLEETR); (c) consider
    the format-dump cache's index (FMTCACHE-PRUNE). Schema versions with migration; one failure policy (a cache problem
    is a Warning and an in-memory fallback, never a Fatal); guards for N threads × M processes; per-image cost measured
    (≤ +0.5 % per document). Design decisions from the 2026-11-24 adversarial review (GEMINI.md in the kit): a
    normalized `LaTeXML-oxide.cache` schema (`resources` + `counters` + `kv` for Perl's generic cache only, a
    `user_version` bump with migration; retires the `|` delimiter, orphaned `.svg` claims, stale rows); for the image
    index no SQLite lease rows (kernel `flock` per key if duplicate conversions prove worth it), read-only hits with a
    coarse best-effort LRU touch, generation-tagged blob names against the prune race; no connection in a
    `static`/`thread_local!` (a pool per post session, opened after any fork); the format-dump cache stays files +
    `flock` (no `rusqlite` in `latexml_core`; recommendation, DG to confirm); one open layer shared with `ObjectDB`
    (with RENDERDBRO); 5
  - ISSUE683 — issue #683 (xworld21): an external SVG sized in em/ex should use `NOMINAL_FONT_SIZE`. The `<?latexml
    nominal-font-size?>` PI ships (`core_interface.rs` ~:719-734); post never reads it (`util/image.rs` `svg_len_px`
    gives `None` for em/ex; `svg.rs` `to_px` uses `em * 10`). Design request; the reporter asked to hold (2026-08-18);
    v0.8.1+; 3
  - FRAMEMERGE — [document] a coloured box alone in a sized, raised or framed box paints the whole outer box; fancybox's
    frames nest in one element: 5 of 3,323 papers with such a box (2103.01544, 2407.14159, 2101.11428, 2410.01374,
    2607.11029). `NON_MERGEABLE_ATTRIBUTES` (document.rs): `backgroundcolor` where the outer element has a width, frame
    or padding; 2
  - LABELSCOPE — [kernel] `\@currentlabel` and the step's serial are global here where LaTeX's are local: a step is
    forgotten after a list, an equation, a `\todo` or a numbered `\footnote`
    (`\refstepcounter{s}\begin{itemize}…\end{itemize}\section*{X}\label{a}`); after LABELANCHOR; 2
  - LABELHOLDER — [kernel] a step inside one of our constructors names its holder by its event, not by the element that
    is open; after LABELANCHOR; 2
  - LABELCURRENT — [kernel] an author-set `\@currentlabel`, and a `\label` in an unnumbered holder
    (`\section*{Ack}\label`): TeX prints the text in force; after LABELANCHOR; 1
  - GECKOGAP — [html] Firefox adds 0.167em where an invisible operator stands beside an upright identifier
    (`2\,\mathrm{V}`); a stylesheet rule for multi-letter `mi` or an `<mspace>` cures it; 1
  - SIXTIMES — [math] siunitx writes the gap between number and unit, and between units, as an `<mtext>` no-break space
    though the tree holds a product; `2\,\mathrm{V}` gives `<mo lspace="0.17em">` with U+2062, W3C's form for units.
    Same form for siunitx after GECKOGAP (in Firefox it would be 0.34-0.40em wide today); 2
  - DECIMALALIGN — [tables] numbers of siunitx `S` and dcolumn `D` columns do not line up at the decimal marker: `S`
    cells are `align="left"` (Perl alike), `D` cells `text-align:"."`, which no browser implements (1308.6282 Table 1,
    2510.05040; `S` columns in about 0.5 % of all papers). `S` cells take `char:` too and the page states each cell's
    missing digits; 3
  - NAMELESSAY — [bibliography] biblatex: an author-year label of an entry without a name is a bare number (2004.07999,
    2506.20530); `citestyle` given after `style` is not read (2605.21024); 2
  - BLXKEYSONLY — [bibliography] biblatex citations without a `\printbibliography` print their keys (2502.15608);
    `filter=`, `check=`, `segment=`, `\newrefcontext`, entry sets and `related` are not read; 2
  - ANIMATEPANELS — [binding] an `\animategraphics` in a figure claims the whole line, so animations side by side are
    stacked; TeX's box is as wide as a frame (1904.01293; 8 of 35,942 papers use it); 1
  - PTEPHYSILENT — [frontmatter] ptephy_v1's first-page line ("Published by Oxford University Press", "Open Access …",
    ptephy_v1.cls:363-364) is dropped without a Warning (276 papers; 1610.06306, 1403.0174, 1704.06407); decide with
    EPTCSNOTE's rule for a class's own text; 1
  - NOTEMARKRUN — [notes] TeX sets a note's mark by running the class's `\@makefnmark`; ours sets it by its own rule and
    `note_script_mark.rs` only reads that macro's body to see a mark set in math (2205.12811). Run it, its ink the
    note's mark: `{^{a}}` and a class's own sizes and brackets come with it; 2
  - FBOXFRAMECLASS — [layout] `\setlength{\fboxrule}{0pt}` still prints a frame (2401.11605 Figs 1, 2; ar5iv 508); 1
  - TWOCOLFIGHALF — [figures] figures of a two-column page use half the page's width (2203.07814); 1

LONG_TAIL:

  - MEMSTOPTAIL — [robustness] after the memory stop a streaming run grew by another 520 MB before its partial file was
    written, and the hard limit ended it without output: once in six macOS runs of
    `115_streaming_cli::streaming_flag_is_byte_identical_and_fatal_contract_holds`, never on Linux; 1
  - MATHSIZEFAMFF — [html] Firefox drops a `mathsize` on a letter with its own font family (hep-th0407277); emit it on
    an `<mstyle>` around the letter; 1
  - FMCALLPLAIN — [frontmatter] an affiliation whose text holds a superscript after `\\` is written as plain text, its
    mark lost, with a Warning (2310.14601, 1 of 616 papers); 1

## Closes

  - BOXEDIMG (#1588)
  - MARPALIC (v0.8.1) — moves to v0.8.2: DG 2026-12-25
  - UNSAFE937 (v0.8.1) — moves to v0.8.2: DG 2026-12-25
  - SQLITESTORE (v0.8.1) — moves to v0.8.2: DG 2026-12-25
  - ISSUE683 (v0.8.1) — moves to v0.8.2: DG 2026-12-25
  - FRAMEMERGE (v0.8.1) — moves to v0.8.2: 5 of 3,323 papers
  - LABELSCOPE (LONG_TAIL) — moves to v0.8.2: a step of LABELANCHOR's model

## Notes

- mcite.sty's `\cite{lesk,*adams}` drops the starred entry from the list at 0 errors (no paper yet).
- `\rotatebox{45}{\llap{x}}` runs up and right from its point; TeX sets it down and left (HSSBOX: the side of a lap).
- `\noalign{\centerline{x}}` measures 5.56pt, TeX 120pt.
- "Cited by" names no place for `\bibentry` (48 of 30,000 papers).
- 2511.16727 loads `blocklatexml`: its author stops LaTeXML until 2027-01-01; our stop is right.
- 2611.28907's own `\iflatexml` branch holds an unescaped `%`: its Fatal is the paper's.
- COLNEURIPS: about 550 of 36,000 papers ship a NeurIPS style.
- PAGEOVERFLOW: mostly cured by ar5iv.css 0.9.13; left: long inline formulas (17 of 131 pages), `.ltx_flex_break`.
- Synthetic: `{\catcode`\^=12 ^^41}` prints `A`, pdflatex `^^41` (Perl alike).
- Synthetic: `\appto\textbf{}\textbf{y}` gives 2 Errors, pdflatex none.
- biblatex under our own markup needs a real `\spacefactor` first (tex.web section 1034).
