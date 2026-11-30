# latexml-oxide 0.8.1: the full list of changes

The release summary will be the `## [0.8.1]` section of [`CHANGELOG.md`](../../CHANGELOG.md). This file keeps every
entry the release's pull requests wrote, with its guard tests and design references (`OXIDIZED_DESIGN_DIVERGENCES #N`
is [`docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md`](../parity/OXIDIZED_DESIGN_DIVERGENCES.md)). A pull request does not
edit this file: it adds its entry as a new file in [`unreleased/`](unreleased/), a path no other pull request touches,
and each release preparation folds those files in here as a counted `### 0.8.1-rcN` group
([`RELEASING.md`](RELEASING.md) step 2). `### Earlier entries` holds the entries written here before that rule.

## Changes

### Earlier entries
<!-- 76 entries -->

  - **A Rhai string-body macro may hold one brace of a pair.** `DefMacro("\\lb", "{")` ended the conversion with
    `Fatal:misdefined` (an unbalanced expansion); Perl checks the balance only of a macro whose body is already
    tokens (`Core/Definition/Expandable.pm`), and our own string-body `DefMacro!` never checked it, so a Rhai string
    body is now tokenized and its parameters packed, unchecked — through `DefMacro` (plain and option bag),
    `DefMacroI` (a string, or a single Token, which Perl wraps unchecked) and `DeclareOption` with a string body.
    Guard `script_bindings::tests::string_body_macro_is_packed_without_a_balance_check`.

  - **pgfmath's `reciprocal`, `sec`, `cosec` and `cot` divide by zero as pgf does.** A zero divisor gave the
    port's epsilon quotient (clamped to 16383.99998); pgf divides with TeX's `\divide`, which leaves the
    dividend, so `reciprocal(0)`, `cosec(0)` and `cot(0)` are 1, as pdflatex prints them, with the zero-divisor
    Warning `divide` already gave. A divisor counts as zero when it rounds to 0 sp, as pgf's length divisor does,
    so `5/0.000001` is 5.0, `mod(5,0.000001)` is 5.0, `sec(90)` is 1.0 and `cot(180)` is -1.0, where each clamped
    to 16383.99998 with an `Error:pgfmath:overflow` (`mod`: about 0) before; the fpu library's division divides
    floats, so there only 0 is zero. OXIDIZED_DESIGN_DIVERGENCES #259; guard
    `perfect_kernel_batch56::pgfmath_division_by_zero_returns_the_dividend`.

  - **latexml-oxide builds on stable Rust; nightly stays supported (issue 143, DG ruling D-34).** `rust-toolchain.toml`
    pins an exact stable (1.100.1; a PR running both toolchains bumps it), and `cargo install latexml` needs no `+nightly`. The engine's per-thread roots are `thread_local!`
    slots holding a leaked value (`thread_root!`, `thread_static!`), so nothing drops at thread exit, as with the
    `#[thread_local]` attribute before; access is a pointer load, and the shipped `maxperf` binary built on stable is as
    fast as nightly's or faster. The cost: each thread that runs the engine leaves ≈ 7.7 KB of these boxes behind when it
    exits (they used to live in the thread's TLS block). `latexml::api` reuses its worker threads (below), so a
    long-running embedder keeps one set per parked worker (at most one per core) and one per worker that has exited. Stable has no `set_alloc_error_hook`, so both binaries' global allocator is a
    wrapper (`alloc_hook::HookedAlloc`) that hands a null allocation to the same allocation-failure hook (the same
    `Fatal:oom:alloc_failed` line, exit 137); a fallible allocation (std's `fs::read`) now ends there too instead of
    returning an error. `.cargo/config.toml` replaces nightly's `-Zplt=yes` with `-Crelro-level=partial
    -Clink-arg=-Wl,-z,now`: the same direct calls, a PIE with full RELRO, on both toolchains. Nightly is opt-in
    (`cargo +nightly nightly-build`, `nightly-test`, `nightly-clippy`, adding the parallel rustc frontend,
    `-Zunstable-options --jobs-frontend=8`) and gives the fastest local builds; formatting (`cargo +nightly fmt`), miri
    and the ASan job stay on nightly. CI runs on stable, plus nightly clippy and rustdoc per pull request and the
    nightly test suite on `main`, weekly and on demand (`nightly-lint` and `nightly-test` report and do not block a merge or
    a release; miri and the ASan job exist only on nightly and stay required, on a floating nightly as before, or on
    the release's own nightly when it pins one); a release builds on the exact stable it resolves and records it
    in `BUILD-INPUTS` (or on the nightly the repository variable `RELEASE_TOOLCHAIN` names, with one frontend thread).
    Minimum supported Rust version (MSRV): 1.100 (stable); nightly also supported (`rust-version` in every crate).
    The nightly aliases work from any directory of the workspace; `tools/lint.sh` skips formatting visibly where no
    nightly rustfmt is installed (and fails under `LINT_STRICT`); `tools/check_rc_reuse.sh --resolve-nightly` stays
    beside `--resolve-stable [<X.Y.Z>]`. The out-of-memory line's debugger hint names `latexml_core::watchdog::alloc_failed`, the frame every allocation
    failure passes. For embedders of `latexml_core`: `GULLET` and `STOMACH` are reached through `gullet_root()` and
    `stomach_root()`, and `REPORT`, `MODEL` and the `TOKEN_*` constants are `ThreadRoot` handles that deref to this
    thread's value; `rust-toolchain.toml` lists no rustfmt (formatting is `cargo +nightly fmt` only). No output
    change. Guards `unsafe_sites_ratchet::unsafe_sites_only_fall`,
    `cortex_worker_exit_reports::an_allocation_past_rlimit_as_is_reported_as_fatal_oom`,
    `cortex_worker_exit_reports::an_allocation_past_rlimit_as_exits_137_through_the_hook`; `tools/release_alloc_check.sh`
    checks each shipped Linux binary is a PIE with full RELRO and direct calls.

  - **The library API reuses its worker threads; a long-lived host no longer grows per call.** `latexml::api`'s
    `convert_to_xml`/`convert_to_html`/`convert_to_html_with` ran each call on a new 256 MiB-stack thread, and the
    engine's per-thread roots, which no thread exit frees, stayed behind: 36.4 MB of heap per call (measured over 300
    calls, 0.8.0 and this branch alike; RSS +13.7 MB per call). Calls now take an idle worker from a pool or start one,
    so calls from several threads still convert in parallel; after each call the worker's engine is reset (heap flat
    over 300 calls). The pool is bounded: at most one idle worker per available core stays parked (~39 MB of reset
    engine each), and idle workers exit after 5 s without a call, all but the newest: one stays parked, so a caller
    converting less often than that reuses it instead of starting (and retiring) a worker per call. A worker that
    exits — beyond the cap, idle below a newer one, or after a panicking call, which returns `Err` — first empties its
    engine to zero capacity (`latexml_core::shrink_thread_engine`, new): it leaves ~10 KB of heap behind (the roots'
    boxes and the States' top undo frames; the cycle guards' rings are now allocated at their first push) where it
    left 36.5 MB (measured, release). A process's first ~8 engine threads also each leave ~0.3 MB of regex match
    caches, which the `regex` crate's pool keeps process-wide for later threads (eight stripes, refilled only under
    concurrency), not per thread. The embedded dump's decompressed text, leaked once per thread that loaded it, is now leaked once per process. The call blocks;
    an async caller wraps it in `spawn_blocking`. `latexml_core::reset_thread_engine` rebuilds the roots in the new
    arena and returns whether the thread may convert again (`latexml_core::init_thread_engine` first makes that so).
    Two per-thread counters that outlived a conversion now restart with each one, so a persistent worker
    (`cortex_worker`, the API's) matches the CLI: Content MathML's share ids on a formula with no ancestor id
    (`sh<n>`, now per document, as Perl's idcache probe) and the Rhai closure-macro names (`\CODE(n)`, a new
    `latexml_contrib::reset_conversion_state` called at each session's start); that reset also clears the minted
    cache index, so a reused worker never reads entries of a `_minted/` directory pdflatex has since rewritten. Guards
    `api::tests::a_reused_worker_converts_as_a_fresh_one`, `api::tests::sequential_calls_reuse_their_workers`,
    `api::tests::a_panicked_worker_is_not_reused`, `api::tests::an_idle_worker_exits_after_the_timeout`,
    `api::tests::the_idle_workers_are_capped`, `api::tests::panicking_calls_do_not_grow_the_host`,
    `api::tests::a_sporadic_caller_keeps_one_worker`, `latexml_post` `tests::content_share_ids_restart_per_document`.

  - **A choice key no longer leaks its choice strings.** xkeyval choice keys (`\define@choicekey`) and Rhai
    `DefKeyVal` choices leaked their choice strings once per definition; `KeyvalConfig.choices` and the
    choice definer now own them (`Vec<String>`; an embedder that builds a `KeyvalConfig` passes `String`s). No output
    change.

  - **`insertXML` keeps empty attributes on HTML and other non-LaTeXML elements (issue 1034).** Raw HTML a binding
    inserts with `insertXML` lost `disabled=""`, `hidden=""`, `alt=""` and every other empty attribute, as Perl's
    `setAttribute` drops them; on an element outside the LaTeXML namespace they are now kept, in the XML and in the
    HTML. LaTeXML elements still drop them. OXIDIZED_DESIGN_DIVERGENCES #1184; guard
    `30_script_bindings::insert_xml_keeps_empty_attributes_outside_the_ltx_namespace`.

  - **The timeout check reads no clock on its hot path.** `stomach::check_timeout` read `Instant::now` (a vDSO
    `clock_gettime`) on every call. A running watchdog now keeps a coarse clock, published at its 100 ms poll and as the
    cooperative deadline passes, so the check reads two atomics and a thread-local, and the exact clock only once the
    coarse one reads past the deadline. Where the two deadlines coincide (`cortex_worker`, the LSP server's conversion
    child) the watchdog gives the check a full poll before its breach, after a format build run off the clock too, so a
    conversion that keeps checking still ends in the graceful `Fatal:Timeout:Convert`; one blocked for longer than a
    poll still meets the watchdog's exit 124. The `latexml_oxide` CLI arms its watchdog before engine startup and sets
    the cooperative deadline after it, so its timeout now ends in that graceful Fatal (exit 1) when startup took less
    than about a poll, and in the watchdog's `Fatal:timeout:wallclock` (exit 124) when it took longer (a very large
    archive); before, it was almost always exit 124. Without a watchdog (the LSP server's in-process path, tests,
    embedders) it reads the exact clock on every call, as before; the five callers that poll rarely (post-processing's
    per-page and per-phase checks, the render workers' spawn check and 10 Hz wait) read the exact clock even under a
    watchdog (`check_timeout_now`).
    Output byte-identical; user instructions −0.58 % on pst-calendar-doc, −0.25 to −0.39 % on three arXiv papers. Guards
    `watchdog::tests::the_cooperative_check_fires_on_the_watchdog_clock`,
    `stomach::memory_cap_tests::check_timeout_now_stops_on_its_first_call_past_the_deadline`.

  - **A QED symbol in math takes the text font (issue 1033).** amsthm's `\qedhere` in a display or alignment, and
    `\qed` in inline math, gave a math-italic ∎; amsthm sets the symbol in an `\hbox`, so it now takes the surrounding
    text font (upright in a proof, italic in a theorem) and stays the formula's trailing punctuation. The classes that
    box their QED the same (IEEEtran's `\IEEEQEDhere`, svjour3, aa, llncs, mn2e) likewise. Guards
    `perfect_kernel_batch65z::{amsthm,class}_qed_in_math_takes_the_hbox_text_font`; OXIDIZED_DESIGN_DIVERGENCES #1178.

  - **A copied binary reuses its formats; the format cache is pruned** (issue 1023). The format cache keyed a binary
    by its size and modification time, so the same binary run from a second path built its formats again, and two
    different builds an mtime-normalising packager gave one time and size could share a cache directory. The key is
    now the executable's SHA-256, computed once per file and remembered in the cache. A cache directory of another
    build or TeX tree unused for 30 days is removed (the three last used are kept, and one a running process holds is
    not touched); only a directory named as a cache key and holding nothing but the cache's own files is ever removed.
    The cache's lock and stamp files are opened following no link and waiting on no FIFO.
    `LATEXML_FORMAT_CACHE` still places the cache. OXIDIZED_DESIGN_DIVERGENCES #449; guards
    `format_dumps::tests::{a_copied_binary_keeps_its_cache_key, builds_of_one_size_and_time_have_their_own_cache_keys,
    an_unreadable_executable_keeps_a_cache_key, latexml_format_cache_places_the_cache,
    only_cache_keys_name_cache_directories, caches_unused_for_a_month_are_pruned,
    only_the_caches_own_directories_are_pruned, a_locked_cache_is_not_pruned, a_cache_in_use_is_not_pruned,
    a_cache_whose_use_cannot_be_read_is_not_pruned,
    an_unstamped_cache_read_lately_is_not_pruned, the_cache_is_pruned_once_a_day, links_in_the_base_are_not_followed,
    fifos_and_links_in_the_cache_directory_are_not_opened, a_file_put_in_a_cache_being_pruned_stays}`.

  - **`--splitnaming=label` gives labelled elements their label as `id`.** With `label` or `labelrelative` naming, a
    labelled section, equation, figure, item and the like takes its first `\label` as its HTML `id` and as the
    fragment of every link to it (`sec_second.html#eq:one`), relative to its page's label, as Perl does
    (`Post/Scan.pm` `inPageID`); 0.8.0 changed only the page names. The default `id` naming is unchanged. Issue
    #1032; guard `cluster_xslt_split::split_label_naming_takes_fragment_ids_from_labels`.

  - **Three bindings follow their packages (REGTAIL residue).** Under amsthm a `\newtheorem` counter argument of `\relax`
    (thmtools' `numberwithin=\relax`) names no counter, as amsthm.sty:94/:114's `\ifx\relax#2\relax` decides; sidecap's
    `SCfigure`/`SCtable` are the kernel's floats, not a class's own `\figure` (sidecap.sty:225); mathtools' paired
    delimiters are robust commands (mathtools.sty:905/:983). OXIDIZED_DESIGN_DIVERGENCES #1156, KNOWN_PERL_ERRORS #1328,
    #1354; guards `perfect_kernel_batchregtaild::*`.

  - **theapa's citations are citations.** The JAIR template's theapa.sty (`\cite<see e.g.,>[p.~5]{a,b}`, `\citeA`,
    `\citeR`, `\citeS`, `\citeyear`, …) has a binding: each form is one linked citation, its `<pre>` the pre-note,
    where the locked `\cite` read `<` as the key (three errors in a paper) and every other form printed "? (?)". The
    bibliography label `\BCAY{full}{short}{year}` of theapa's `.bbl` gives the entry its year and full authors, so its
    citations print "(Smith et al., 2001)"; `\citeA{a,b}` and `\citeyear{a,b}` separate their keys with ", " as theapa
    does. OXIDIZED_DESIGN_DIVERGENCES #1182; guards `perfect_kernel_batchtheapa::{theapa_forms_are_natbib_citations,
    theapa_bcay_label_is_citeauthoryear, theapa_citation_shapes, theapa_list_separators,
    theapa_shipped_copy_changes_nothing}`.

  - **Figures convert in containers.** Where `latexml_oxide` is a container's entrypoint it runs as PID 1, and every
    image converter it started (mutool, pdftocairo, ImageMagick) exited at once with status 127, so each PDF or EPS
    figure failed with `Error:imageprocessing:failed_to_convert` and no image: the published 0.8.0 CLI image included,
    and `cortex_worker` run standalone in a container (its default `--harness` mode converts in child processes and
    was not affected). The converter's check that it has not been orphaned now compares its parent with the process
    that started it instead of with PID 1 (which also catches an orphan a subreaper adopts). For 0.8.0 images,
    `docker run --init` (Compose `init: true`) avoids it.

  - **`tabbing` keeps a document's line end and `\a`.** Inside `tabbing`, `\\` is now the kernel's `\@tabcr`, as
    in LaTeX, so a document that saves it (`\let\oldtabcr\@tabcr`) or redefines it to number its lines converts: the
    saved copy erred about `\@itemfudge` and left a group open, which could unbalance the math of the rest of the
    paper, and the line numbers were dropped. As in LaTeX, `\\ *` now takes the `*` as its star rather than
    printing it, and `\\**` prints the second `*`. A document's own `\a` (`\def\a{\alpha}`) is no longer replaced by the
    tabbing accent command inside `tabbing`; the kernel's `\a=o`, `\a'e` still accent. KNOWN_PERL_ERRORS #1355;
    guards `perfect_kernel_batchtabbinga::{tabbing_line_end_is_the_kernels_tabcr, tabbing_keeps_an_authors_a}`.

  - **Math phantoms keep their content.** `\phantom`, `\hphantom` and `\vphantom` in math are a box of their
    argument, drawn as MathML `<mphantom>` where they stand: `\sqrt{\phantom{x}}` is an x-wide empty radical, a
    `$\phantom{x}$` alone is a formula, a matrix cell's `\phantom{-}1` stays aligned, and `\mathstrut` is
    `\vphantom(`. Perl kept only a phantom's sizes and dropped it when it stood alone in a slot or at a row's edge
    (KNOWN_PERL_ERRORS #1316); 0.8.0 filled such a slot with an invisible placeholder. A phantom beside other material
    keeps its declared height and depth, and `\hphantom` has none. OXIDIZED_DESIGN_DIVERGENCES #1141, #1155; guards
    `perfect_kernel_batchphantom::{phantom_alone_in_a_slot_is_its_presentation, phantom_at_a_list_edge_keeps_its_place,
    phantom_alone_is_a_formula, phantom_is_presentation_only_in_the_core, phantom_beside_a_quad_is_padding,
    phantom_of_several_items_is_kludged, mathstrut_is_a_vphantom_of_a_parenthesis,
    wrapped_item_beside_a_phantom_keeps_its_role}`, `perfect_kernel_batchregtailc::{phantom_keeps_its_height_among_siblings,
    xy_circled_phantom_object_converts}`.

  - **A math phantom between two items is drawn where it stands.** `\left(\vphantom{\int}x\right)` now draws the strut
    beside x, so the fences grow to an integral's height, and `a\vphantom{\frac12}b`, `a+\phantom{xyz}b` or
    `\sqrt{a\phantom{x}b}` keep the phantom's box (`<mpadded width="0pt"><mphantom>…`, `<mphantom>`) where its width
    was padding before, as in Perl: in a fence's row beside its neighbour, beside an operand in an `<mrow>` (an
    `<XMArg>` the content MathML, OpenMath and `text=` read as the operand). Between two operators, before an opening
    parenthesis, and in a formula that fails to parse it stays the padding it was. A phantom of a lone operator
    (`\vphantom{\int}`, `\phantom{=}`, `\mathstrut`), at an edge too, gives that operator no spacing and no stretch, as
    TeX's box of it, where browsers spaced it around the phantom's zero width; a sized delimiter (`\vphantom{\Bigl(}`)
    keeps its size and lets the fences around it grow. An empty group beside a phantom's operator is TeX's Ord, so the
    alignment idiom `&\phantom{{}={}} z` keeps the relation's spaces and lines up with the row above; a phantom with
    spacing inside (`\phantom{b\,c}`) takes TeX's width of its box; a phantom of spacing alone stays that spacing.
    OXIDIZED_DESIGN_DIVERGENCES #1141; guards `perfect_kernel_batchphantom::{phantom_between_items_in_a_row_is_its_sibling,
    phantom_beside_an_operand_joins_it_in_an_xmarg, phantom_of_a_lone_operator_is_unspaced,
    phantom_without_a_place_stays_padding, phantom_of_an_operator_between_empty_groups_keeps_its_spacing,
    phantom_with_spacing_inside_takes_its_tex_width, phantom_of_a_styled_operator_is_unspaced,
    phantom_of_a_sized_delimiter_lets_the_fences_grow}`.

  - **IEEEtran: a `{` after `\appendix` opens a group, as in the class.** IEEEtran's `\appendix` reads only its
    optional title, but the binding's look-ahead for the `\section` that titles the appendix read a following group
    as an argument: an unclosed `\appendix{` ran to the end of the file (5 Errors, the appendix and its subsections
    lost) and a `\verb` inside a closed group erred. The look-ahead now only checks for an empty group; any other
    group stays a plain group after the "Appendix" heading. OXIDIZED_DESIGN_DIVERGENCES #793; guard
    `perfect_kernel_batchieeeappx::ieeetran_appendix_brace_opens_a_plain_group`.

  - **acmart's teaser and in-place title-block figures stand where `\maketitle` prints them.** acmart's
    `teaserfigure` follows the title and authors and comes before the abstract and keywords (under sigchi-a, before
    the authors), where Perl put it first in the document (KNOWN_PERL_ERRORS #1319). A figure LaTeX sets in place between `\maketitle` and a
    later abstract (`\captionof`, `[H]`, the vgtc and egpubl teasers) joins the continued title page ahead of the
    abstract, in the PDF's order; a float that really floats stays in the body. A title page may now hold a figure,
    table, float or logical block (schema extension S14, `docs/parity/SCHEMA_EXTENSIONS.md`), and a stranded title
    page holding a float among other material is unwrapped around it, its other parts title-page paragraphs. OXIDIZED_DESIGN_DIVERGENCES #1146,
    #1149; guards `perfect_kernel_batchacmteaser::{acmart_teaserfigure_stands_where_maketitle_prints_it,
    a_float_in_a_titlepage_stays_in_it, a_centred_cover_holding_a_float_is_a_logical_block,
    a_stranded_titlepage_holding_a_float_is_unwrapped}`,
    `perfect_kernel_batchtitlefig::an_in_place_figure_in_the_title_block_joins_the_continued_title_page`,
    `cluster_cli::split_release_core_after_bib::acmart_teaser_before_abstract_and_keywords`.

  - **pdfTeX's primitives read their operands as pdfTeX does, and the font queries answer.** `\pdfobj`, `\pdfannot`,
    `\pdfdest` and the actions read their operands as pdftex.web does, one optional space included (so
    `A\pdf_object_new:n{x}B` is "AB"), and pdfTeX's operand complaints are Errors that name the primitive ("action type
    missing", "identifier type missing", "destination type missing", "Color stack action is missing", an invalid font
    identifier). A token that is no font gives TeX's "Missing font identifier" Error; `\pdffontname`,
    `\pdffontobjnum` and `\pdffontsize` return values (Perl: nothing), `\fontname\nullfont` is "nullfont", and
    `\DeclareFixedFont` selects its font, so a table set in such a font comes out at its declared size
    (KNOWN_PERL_ERRORS #1312, #1315). The font-identifier test reads a token's meaning once per call, so it no
    longer slows expl3 documents, which read many font arguments. OXIDIZED_DESIGN_DIVERGENCES #1081; guards
    `perfect_kernel_batchpdfprim::batchpdfprim_pdftex_operand_readers`,
    `perfect_kernel_batche0::kernel_token_spellings_only_fall`.

  - **URLs under babel keep their characters; utf8 control characters err as in pdflatex.** A babel shorthand
    (ngerman `"o`, spanish, slovak, dutch) in a `\url` or `\href` inside a footnote is its literal character. After
    `[utf8]{inputenc}`, a control character U+0001–U+0008, U+000B, U+000E–U+001F or U+0080–U+009F gives pdflatex's
    "Unicode character … not set up for use with LaTeX" Error and is dropped, while a `\DeclareUnicodeCharacter` made before inputenc (or before a
    later `\inputencoding{utf8}`) keeps its meaning; inputenc also activates 0x1F and 0x7F. A `.bbl`'s stored
    abstract, keywords or contents is data, never typeset, so it raises no Error; a control character in a
    bibliography identifier (`doi`, `url`, `isbn` …) that the `.bst` may never print is dropped with a Warning
    (OXIDIZED_DESIGN_DIVERGENCES #1177); a character bibtex writes as caret bytes (`13^^e2^^80^^9318`) reads as the
    one character pdflatex prints, "13–18" (0.8.0 printed the bytes; OXIDIZED_DESIGN_DIVERGENCES #1176); and an xargs
    optional argument with no `[` puts back the spaces it skipped (KNOWN_PERL_ERRORS #1304, #1308, #1309). OXIDIZED_DESIGN_DIVERGENCES #1137;
    guards `perfect_kernel_batchencurl::{href_german_shorthand_in_a_footnote_is_its_character,
    url_readers_set_babel_safe_actives, utf8_control_character_errs_and_is_dropped,
    utf8_c1_declared_and_byte_line_keep_their_text, inputenc_activates_unit_separator_and_delete,
    xargs_later_optional_puts_spaces_back, utf8_declared_before_inputenc_keeps_its_meaning,
    bbl_abstract_c1_is_stored_data}`.

  - **A paper's wrapper around a TeX Live file reads the real file where TeX does.** A wrapper that loads the file it
    stands in for again from inside (`\RequirePackageWithOptions`, `\LoadClassWithOptions`) gets TeX Live's file
    read at that point, a deferred wrapper load is read after the real file, and a class that declares imsart reads
    the paper's own imsart.sty. `\ProvidesPackage`/`\ProvidesClass` record the version under the requested name, and
    a different declared name gives LaTeX's "You have requested …, but the … provides …" as a Warning; a
    `\ProvidesPackage{foo}` read by a preamble `\input` marks foo as loaded, as Perl does (KNOWN_PERL_ERRORS #1307).
    OXIDIZED_DESIGN_DIVERGENCES #1118, #1131; guards
    `perfect_kernel_batchcopyroute::{class_wrapper_with_options_reads_the_class,
    wrapper_renewing_a_command_reads_the_file, deferred_wrapper_load_reads_the_file,
    deferred_class_wrapper_load_reads_the_class, class_declaring_imsart_reads_the_papers_imsart,
    misdeclared_files_stay_their_own}`.

  - **An amsppt document converted without `--preload` keeps AMS-TeX's `\matrix`, `\pmatrix` and `\cases`.** An
    `\input amstex` + `\documentstyle{amsppt}` document, read as LaTeX, loaded the LaTeX pool in the middle of the
    AmSTeX pool (the amsfonts binding's `\DeclareSymbolFont`), after amsmath's, and LaTeX's `\matrix{…}` forms
    replaced the `\matrix … \endmatrix` family: the rows ran out of the arrays with an Error each. The LaTeX pool now
    loads before the AmSTeX pool, as the arXiv preload already had it (output with `--preload=ar5iv.sty` unchanged);
    such a document's `\documentstyle` is again AMS-TeX's. OXIDIZED_DESIGN_DIVERGENCES #1179; guard
    `perfect_kernel_batchamspptmat::amsppt_matrix_without_preload`.

  - **A paper's old copy of babel or expl3 no longer breaks the format.** While the LaTeX format holds babel.sty,
    babel.def, expl3.sty, xparse.sty or l3keys2e.sty, the TeX tree's file is read in place of a paper's shipped copy,
    so an old babel 3.9 or 2012 expl3 copy no longer ends in a recursion Fatal; each skipped copy is a
    `Warning:shipped_copy:<file>`, and a byte-identical copy is read silently. Under `LATEXML_NODUMP`, or a legacy dump
    whose format lacks the module, the copy is still read. OXIDIZED_DESIGN_DIVERGENCES #1142; guards
    `perfect_kernel_batchltxown::{a_shipped_babel_3_9l_is_not_read, shipped_expl3_xparse_l3keys2e_are_not_read,
    a_copy_identical_to_the_trees_is_read_silently}`.

  - **Eleven long-tail fixes.** A document that wraps a `\newtheorem` start and redefines `\endX` closes the theorem
    (OXIDIZED_DESIGN_DIVERGENCES #497); `\centering`, `\raggedright` and `\raggedleft` are robust, so siunitx `S` cells
    holding them convert (KNOWN_PERL_ERRORS #139); `\mathchoice` is sized by its current style's branch only, as TeX
    does (OXIDIZED_DESIGN_DIVERGENCES #1152, KNOWN_PERL_ERRORS #1321); siunitx's `detect-weight`/`-family`/`-shape` carry the text's font onto a
    number, and an `S` cell's `\pm` is the sign (OXIDIZED_DESIGN_DIVERGENCES #1153, KNOWN_PERL_ERRORS #1326); `\include{{./x}}` finds its file
    (KNOWN_PERL_ERRORS #1323); amsgen defines `\RIfM@` (Perl spelled it `\RifM@`, KNOWN_PERL_ERRORS #1324); breqn
    resets `^`/`_` to their script catcodes at load; a tipa accented letter in math is boxed; a list labelled by the
    author's own `\fnum@<counter>` no longer expands into itself (KNOWN_PERL_ERRORS #1325); a main file whose
    `\begin{document}` sits in an unclosed `\ifpdf` branch converts as a pdflatex document (OXIDIZED_DESIGN_DIVERGENCES #1154). Guards in
    `perfect_kernel_batchregtaila`, `perfect_kernel_batchregtailb`, `perfect_kernel_batchregtailc` (one per fix, e.g.
    `mathchoice_sizes_only_its_style_branch`, `amsgen_defines_rifm`,
    `unclosed_pdf_switch_around_the_document_is_pdflatex`).

  - **rust-libxml 0.3.28.** The wrapper's soundness round: `set_name` leaves alone the node types libxml2 before
    2.13 would not rename (declarations and the like), `set_content` on a processing instruction, comment or CDATA
    section keeps their children, and linking under an attribute or a DTD is refused; latexml-oxide does none of
    these. On a 2,000-paper sample its HTML is byte-identical to 0.3.27's, and instructions are unchanged.

  - **The lipics binding honours `thm-restate` only where the class declares it.** lipics-v2021 declares it, and
    lipics-v2019 from v2.2 (2019/07/19) on; v2.0 ignores it, so the binding now reads the paper's copy (without one, it
    honours the option as the document asks): under `autoref` v2.0's theorem siblings stay aliascnt aliases of
    `theorem`'s counter and the copy's `\aliascntresetthe{lemma}` holds, while a v2.2 copy keeps its restatements
    numbered as their originals (2007.09340).
    Guards `perfect_kernel_batch66h::{lipics_v2019_ignores_thm_restate, lipics_v2019_copy_declares_thm_restate,
    lipics_v2019_without_a_copy_honours_thm_restate}`.

  - **`\substack`, `\cfrac` and `\MultiIntegral` are robust, as amsmath declares them.** An `\xymatrix` cell opening
    with `\substack{a \\ b}` keeps its `\\` inside the subarray: the alignment's look-ahead for `\omit` stops at the
    command's `\protect`, where it expanded the plain macro and the `\\`, xymatrix's `\cr`, ended the cell and left a
    group open that every later alignment nested in. `\cfrac` in a
    `\protected@edef` stays as written instead of expanding without end. Perl's binding uses plain macros
    (KNOWN_PERL_ERRORS #1351). Guards `perfect_kernel_batch81::an_xymatrix_cell_may_open_with_substack`,
    `perfect_kernel_batch71a::cfrac_is_robust_in_a_protected_edef`.

  - **The box-cycle guard sees loops of 11 to 32 boxes, and a period ends in a Fatal only once it has held.** A digestion
    loop whose window is 11 to 32 boxes and whose input repeats exactly (`\def\x{abcdefghijk\x}`) is now the cycle
    Fatal instead of running to the box-list cap. A period Fatals only after it has held for 50,000 boxes when its
    input repeats register values and all (2210.07754's pgfplots table, which repeats one row, keeps its plot), and
    for 2,000,000 tokens read when only a moving counter differs, the latter only in a window of at most 10 boxes, as
    before: a finite counter `\loop` past the 50,000-box activation that ends within the hold (`\loop
    abcdefghi…\ifnum\n<6000 \repeat`) now ends clear, and Paul Taylor's inline diagram macros (0805.0686, 0808.1477,
    1812.11491, math0609583) still stop with their content kept, a little later. A finite exact repeat of 11 to 32
    boxes that outlasts the activation plus the 50,000-box hold now ends in the cycle Fatal where 0.8.0 converted it.
    OXIDIZED_DESIGN_DIVERGENCES #538; guards
    `perfect_kernel_batchcyclewin::{an_eleven_box_digestion_loop_is_a_cycle_fatal, a_finite_counter_loop_of_boxes_is_no_cycle}`,
    `perfect_kernel_batchcyclepersist::{a_runaway_counter_loop_of_boxes_is_a_cycle_fatal, a_plot_of_repeated_rows_is_no_cycle,
    a_finite_twelve_box_counter_loop_is_no_cycle}`.

  - **A stray `\list` before a blank line no longer swallows the bibliography.** LaTeX's `\list`, `\usecounter` and
    `\@mklab` are not `\long`, so a blank line read as an argument ends the call with TeX's "Paragraph ended before
    \list was complete"; a `\list` left after `\begin{thebibliography}` opened a list that every entry nested in
    (1310.5566). Perl nests the same way (KNOWN_PERL_ERRORS #1348). OXIDIZED_DESIGN_DIVERGENCES #1173; guard
    `perfect_kernel_batchlistshort::list_macro_arguments_end_at_a_paragraph`.

  - **Release checks name the format a shipped binary loads.** On every release leg, and in
    `release-platform-check.yml` on a published binary, `tools/artifact_check.sh <binary> notex` hides TeX from the
    binary and requires it to load its embedded format dump (on the release legs, the decompressed bytes matching the run's
    `resources/dumps`; reported in `release-platform-check.yml`) and to convert `hello.tex`, `tools/notex_smoke.sh`'s article and an expl3/ltcmd/hook document
    clean; it then runs `tools/release_smoke.sh`. The Linux legs add `tex`: the format built for the runner's TeX Live
    into a fresh cache, then loaded by a raw-xparse document with no "Mismatched LaTeX support files" (report-only on
    ubuntu-22.04's TeX Live 2021). The no-TeX hello's `missing_file:l3backend-pdftex` Warning is reported, not yet
    gated (row NOTEX-L3BACKEND, pinned by `perfect_kernel_batchrelwf0::notex_dump_backend_load_warns`). The release
    comments that said a no-TeX artifact runs on the no-dump branch now say it loads the embedded dump, and
    `tools/notex_smoke.sh` accepts an artifact's kpathsea backend line.

  - **A theorem numbered with a theorem that shares a counter steps the shared counter, as pdflatex does.** thmtools'
    `\declaretheorem[sibling=definition]{remark}` over `[sibling=equation]{definition}` (and a `\newtheorem{X}[Y]` after
    thmtools, or over an aliascnt alias) stepped an undefined counter: two Warnings per theorem, "Remark 1" where
    pdflatex prints "Remark 2", the equations behind it one short, and its label on the document (2009.11843,
    1809.01129). Under thmtools a numbered theorem with a sibling now shares the sibling's counter as thm-autoref
    aliases it, and `\autoref` names each theorem `\newtheorem` or `\declaretheorem` declares by its heading ("Lemma
    2", where it printed "2"; an llncs/sv `\spnewtheorem`, which thmtools does not patch, keeps its counter's name); a theorem sharing a counter no `\c@` names (a
    `\newtheorem` over such a type without thmtools, a thmtools sibling with no counter) is one Warning, where pdflatex
    errs. Perl misnumbers them too (OXIDIZED_DESIGN_DIVERGENCES #1174, KNOWN_PERL_ERRORS #1349). Guards
    `perfect_kernel_batchcounterchain::{thmtools_sibling_of_a_sibling_shares_its_counter,
    newtheorem_over_an_aliascnt_alias_steps_its_root, theorem_sharing_a_counter_no_c_names_warns,
    thmtools_unnumbered_theorem_takes_no_sibling, spnewtheorem_after_thmtools_is_not_patched}`.

  - **A `\bordermatrix`'s MathML lines its cells up under their column labels**: the rows below the first no longer
    carry the two empty cells its parentheses already span, which pushed every later cell one column right in a
    browser. Perl's own post skips such cells, and so loses real cells after a `\multirow` in a math array; ours keeps
    them. OXIDIZED_DESIGN_DIVERGENCES #1171, KNOWN_PERL_ERRORS #1347; guard
    `perfect_kernel_batchspanned::math_rowspan_covered_cells_are_omitted_once`.

  - **A glossary's descriptions end with its period.** glossaries' list styles print `\glspostdescription` after each
    entry's description — a period, unless `nopostdot` is given to the package or the `\printglossary` call (the
    default of glossaries-extra, whose `postdot` restores it for the styles that print it) — and the glossary list
    printed none. Each listed description, an empty one too, now ends with it, digested where the glossary is printed:
    a renewed `\glspostdescription` (`;`, `\textbf{!}`, or empty) prints as renewed; a style prints it where its
    `\glossentry` calls it, directly or through a helper (`tree*`, glossaries-extra's stylemods, glossary-longextra),
    and one that prints none (`long3col`, glosmathtools' styles) adds none; an entry whose description holds
    `\nopostdesc` or `\glsxtrnopostpunc` (every `\longnewglossaryentry`) keeps none. A `style=` that is undefined, or
    errs while applied, now raises its Error, as pdflatex does. ar5iv issue 419. OXIDIZED_DESIGN_DIVERGENCES #1180;
    guard `perfect_kernel_batchglspostdot::glossary_descriptions_end_with_the_post_description`.

  - **dingbat.sty's symbols are their glyphs.** Its `ark` and `dingbat` fonts have glyph maps, so `\checkmark` is ✓,
    `\anchor` ⚓, `\eye` 👁 and the hands, pencils and thumbs their Unicode characters, where each printed an OT1 letter
    (`\checkmark` as "D", 2303.10475, ar5iv #408). A font family that TeX has, in an encoding no glyph map reaches, is
    now a Warning, as any text set in it is read as OT1 (OXIDIZED_DESIGN_DIVERGENCES #645). Guards
    `cluster_fontmap::dingbat_family_maps`.

  - **`\tablecomments` and `\tablerefs` outside a deluxetable print where their class prints them.** Their text was
    kept for the next deluxetable, so in a plain `{table}` it was lost with no message, or printed in the next
    deluxetable before that table's own note. Now emulateapj and AASTeX 6+ print it where it stands (emulateapj.cls,
    aastex701.cls), and AASTeX 5 and the standalone deluxetable.sty at the end of its `{table}` or of the next one
    (aastex.cls 5.x, deluxetable.sty) (1310.5776, ar5iv #637; KNOWN_PERL_ERRORS #1345). Guard
    `perfect_kernel_batch68y::tablecomments_print_where_each_class_prints_them`.

  - **ccicons and manfnt print their symbols.** The Creative Commons icons are their Unicode CC symbols (`\ccby` is
    🅭 🅯, where it printed "Γ Δ", 2602.07369), and manfnt's dangerous bend is ☡, both through manfnt.sty's `\dbend` (it
    printed "¨") and through plain's `\font\manual=manfnt` (`\char127` printed nothing, 1012.0265); the cubes stand in
    as ⧉ and the METAFONT logo's slots are its letters. Neither family warns any longer (OXIDIZED_DESIGN_DIVERGENCES
    #645). Guards `cluster_fontmap::dingbat_family_maps`.

  - **A frontmatter name with spacing in it is the text pdflatex prints, not its TeX spelling.** A renewed
    `\abstractname{\large\bfseries Abstract\vspace*{6pt}}` (sigsam.sty) gave `name="Abstract\vskip6.0pt"`, and
    `\textit{Abstract.}\hskip1em` (arxstspdf.cls) `Abstract.\quad`. Every value a frontmatter call or a default name
    digests now takes its attribute form, as Perl's `toAttribute` (an `\hskip` its spaces), and in an attribute
    `\vspace` is nothing, `\par` (also the paragraph end a raw `\vskip` makes) a space and `\kern` its spaces (1607.06945, 1502.02294, 1312.7183;
    OXIDIZED_DESIGN_DIVERGENCES #1170, KNOWN_PERL_ERRORS #1346). Guard
    `perfect_kernel_batchabsname::frontmatter_name_spacing_is_its_attribute_form`.

  - **After a digestion Fatal, an unfinished construct is closed as its own.** The salvage of the boxes digested
    before a Fatal spliced an unfinished construct's text into the running paragraph: a footnote's words fused with
    the sentence, an `\author{…}` became a body paragraph, a formula became italic text, a list left rootless items
    (schema-invalid output) and a table lost its finished rows. Each pending box list now closes as the construct that
    opened it would: a constructor's last argument or its body as its whatsit (the note, the list, the formula, the
    environment), an alignment's cell as its cell, a frontmatter entry as its entry, placed as the document's end would
    place it; a construct that closes nothing of its own (an `\item` whose label the Fatal is in) leaves its text in
    place. A cell of a table that holds the unfinished table keeps its own column and mode, and a cell with no column
    is kept. Sections, paragraphs, lists and displays that an unfinished construct inside a formula took in follow the
    formula in the text, in source order; a finished construct in it stays whole, every argument kept (a finished formula
    holding a display or paragraphs, and an unfinished box's own `\par`, are not split yet: RED
    `a_par_in_an_unfinished_hbox_in_math_stays_in_the_formula_red`). The run stays Fatal; a
    section title, a `\thanks` inside `\author` and a caption are not closed as their own
    yet: a caption's text stays in its list entry, which the HTML does not show, counted by a Warning (REDs
    `rhai-bindings/digest_fatal_in_a_section_title_red`, `…_in_a_thanks_red`, `…_in_a_caption_red`,
    `…_in_a_caption_outside_a_float_red`; OXIDIZED_DESIGN_DIVERGENCES #251). Guard
    `fatal_salvages_partial_document::a_digestion_fatal_closes_each_unfinished_construct`.

  - **An unfinished formula closed after a Fatal keeps only its own math; what follows it is kept.** A formula left
    open by a stray `$` or an unfinished `multlined` cell took in the eqnarray, sections and appendices after it, where
    the formula dropped them; it now keeps the math up to the first non-math box and the rest goes back to the page in
    order, a box the Fatal closed as the text it was digesting (never its options or keyvals). Text that was digested
    inside the open formula still comes back as math (italic, unspaced). The build of what a `Fatal:TooManyErrors` kept no longer stops at its first (muted) Error ("build stopped
    early"; 2203.12624, cond-mat9807003; OXIDIZED_DESIGN_DIVERGENCES #251). Guards
    `fatal_salvages_partial_document::{a_digestion_fatal_closes_each_unfinished_construct,
    a_too_many_errors_fatal_in_unfinished_math_keeps_what_follows}`.

  - **A sub-float nested in another steps its float's number once, as caption.sty does.** A `{subfigure}` opened
    inside a `{subfigure}`, the first sub-float of its figure, stepped the figure counter a second time, so the figure
    and every later one were numbered one too high (2502.06601, 2308.06714, 2403.16442, 2008.08136); a `{subtable}`
    inside a `{subfigure}` stepped the table counter (KNOWN_PERL_ERRORS #324). Guard
    `caption_subtype_hook::nested_subfigure_steps_figure_once`.

  - **mathpartir's `\inferrule` lays out its conclusion's `\\`-separated pieces side by side, as it does the
    premises.** A conclusion's `\\` went raw into the stub's `\frac`; in a `p{}` table cell it ended the row with the
    math open, and the rest of the document piled into one unclosed cell (1706.02701, a proof table, its closing
    paragraph and the bibliography). A `\\` inside a group or an environment (a premise's unbraced `array`, which the
    stub used to split) stays that environment's row break. Guard
    `perfect_kernel_batch69a::mathpartir_splits_only_its_own_row_breaks`.

  - **A PDF figure converted to SVG at an author's size shows at that size under any stylesheet.** The SVG file kept
    the converter's size and only the `<object>` carried the requested one, which a stylesheet sizing the object
    `auto` (ar5iv.css) overrides, so `\includegraphics[height=170pt]` showed at the PDF's own size and labels a
    `{picture}` puts over the figure fell beside it (1605.07806, 2403.09205, 1104.5392, 1509.02249, 1601.05000). A
    scaled render's root now carries the display size, its `viewBox` kept, stretched only where graphicx scales x and
    y apart, and each size is a file of its own (the first keeps the figure's name unless converted in place, the
    others take `xN`), as
    LaTeXML's Perl original scales its PNG to the size; a negative scale keeps the natural render
    (OXIDIZED_DESIGN_DIVERGENCES #1034). Converting in place again reads the author's PDF, not the SVG the earlier run
    wrote beside it, so the names, sizes and crops stay those of the first run (OXIDIZED_DESIGN_DIVERGENCES #1157). Guards `latexml_post
    graphics::tests::{a_sized_vector_render_carries_its_display_size, a_figure_converted_in_place_again_reads_the_authors_source}`.

  - **KOMA-Script, versioned SIAM and dmtcs title notes print their fnsymbol marks and step the footnote counter, as the
    classes do.** A binding now answers for the class it actually serves — its own name, the request a versioned or prefix
    fallback answered with it (`siamltex1213`, `siamonline220329`), or the base a raw class file `\LoadClass`es while leaving
    the title block alone — so `scrartcl`/`scrarticle`, `scrreprt`, `scrbook`, `siamart`/`siamonline` and `dmtcs-episciences`
    title notes are marked ∗, †, ‡ … where they were unmarked or arabic, and `\footremember`/`\footrecall` keep their notes
    (OXIDIZED_DESIGN_DIVERGENCES #851). Guard `perfect_kernel_batchomnt`.

  - **autart's title page keeps no stray separators and no split `\thanks`.** The ", ", "and" and `\and` a template
    types between and after its `\author` and `\ead` calls, which autart.cls prints between the names, were text after
    the creators; they are now dropped as the names line's separators, while any other text there stays
    (1610.05434, 2602.06569). `\thanks[label]{…}` reads its label, so the note is the title's or the author's whose
    `\thanksref` names it, as elsart's binding links them, where the `[` was a note and the label and text ran into the
    title page, and `\thanksref` printed the key (2505.13064, 1105.0629); an unlabelled `\thanks` stays a document
    note. Guard `perfect_kernel_batchblockplace::autart_names_line_and_thanks_labels`.

  - **A `trim`/`viewport` crop of a rasterized PDF, EPS or PS keeps the region the PDF shows.** The crop was cut at
    72 pixels per inch whatever density the figure was rendered at, so at the default 120 dpi a `trim` removed 60 %
    of what it asked for, and a large figure rendered at the 2048-pixel cap (26 dpi for a 5669 bp page) lost 2.8 times
    too much (ar5iv issue 220, 2011.13011). It is now cut at the render density, the same value the render and its cache
    key use; a PNG or JPEG keeps its own resolution (OXIDIZED_DESIGN_DIVERGENCES #337). Guard
    `latexml_post graphics::tests::a_vector_render_is_cropped_at_its_density`.

  - **A delimited argument that runs off the end of the document no longer ends the conversion (`Fatal:Mouth:EoF`).**
    As in LaTeXML's Perl original, the tokens read go back to the input, the miss is an Error ("Missing argument
    Until:…") and the macro runs on an empty argument, so the text after the call is kept. A plain `{}` argument
    and a token argument that find no input left at the end of the document are Errors too ("Missing argument {}",
    "Missing argument Token"), and so is every other required argument (a `\label`, `\ref`, `\cite`, `\section` or
    `\mbox` argument: "Missing argument Semiverbatim", "Missing argument Undigested", "Missing argument
    HBoxArgContents"), which then runs on an empty argument as in Perl. A scanner that calls itself again
    after the miss (ifthen's `\ifthenelse` scanner, LaTeX's `\@for` loop, an open fancyvrb `{VerbatimOut}`, l3prg's map
    break over an undefined prop, a macro whose other arguments are undelimited, one whose re-reads double the
    put-back) no longer repeats the Error to the error cap: once it asks again with no less input left, the call
    is abandoned with TeX's "File ended while scanning use of …" (later ones with an Info) and the text put back is
    read on — except a `\futurelet` peek loop (it ends in `Fatal:Timeout:Recursion`). An alignment left open to the end of the
    input still drops its last cell's text, as the Perl original does, and a Warning now counts it ("An alignment
    still open at the end of input drops its last cell's text, N word(s): …"). Guards
    `error_boundary::perfect_kernel_error_boundary` (the `Until:`, `{}`, `Token`, `Semiverbatim`, `Undigested`,
    `HBoxArgContents` and open-alignment rows),
    `perfect_kernel_batch48::until_miss_at_true_eof_fancyvrb_loop_is_abandoned`,
    `perfect_kernel_batch52::until_miss_at_eof_l3prg_loop_is_abandoned`,
    `perfect_kernel_batcheofrunaway::true_end_rerequest_is_abandoned`.

  - **Four bindings no longer read a delimited argument to the end of the file (`Fatal:Mouth:EoF`).** algpseudocodex
    loads algorithmicx and its own `pseudocodex` language, as the package does, with its keywords and blocks, so a
    nested `\Call` no longer runs ifthen's `\equal` loop off the end and its commands no longer give way to
    algpseudocode's (2512.12052); amsppt's `\subheading` takes an optional `\nofrills` and one undelimited argument
    (1412.5856, alg-geom9709005; KNOWN_PERL_ERRORS #1344); longtable's `\longtable` carries the real body's prefix and
    an `\LT@output` is defined, so the "longtable in twocolumn" preamble patch finds the `\LT@err` and `\@outputpage`s
    it splits at (1409.6572), and a two-column document's longtable logs longtable.sty's Error as an Info, the table
    kept; jmlr's `\addr` text ends at the `}` of `{\addr …}` (2409.18592). Guard
    `perfect_kernel_batcheofbind::eofbind_rows`.

  - **bmvc2k's institutions, bytedance_seed's affiliation and contribution lists, wlpeerj's affiliation and
    corresponding e-mail lines and sn-jnl's present address sit under the names, before the abstract, where each class
    prints them.** They were notes after the abstract, Perl's place for every note; each binding now declares them under
    the names (`\lx@names@note`), wlpeerj's e-mail after the affiliations whatever the order of the calls, and
    bytedance_seed's correspondence line, printed after the abstract, stays there (1507.06535, 2506.15211, 2007.11779;
    OXIDIZED_DESIGN_DIVERGENCES #1074). On the page, a contribution or present-address note with no mark shows its text
    as a line, where it was a lone `†` (bytedance_seed, elife's `\contrib`, 2311.00616; #1063). Guard
    `perfect_kernel_batchblockplace::a_block_contact_note_sits_under_the_names`.

  - **A Fatal during digestion keeps the text digested before it; the run stays Fatal.** A delimited argument that
    runs off the end of the input (`Fatal:Mouth:EoF`), an unbalanced definition (`Stomach:Misdefined`), a parameter or
    group Fatal, or a binding's own `Fatal()` wrote a 39-byte document, because a `document` environment is one
    body; the boxes of every level pending at the Fatal are now built, and the input after it stays unread (each
    closed as its construct would, the entry above). The loop and resource guards are excluded: `Timeout:Recursion` and the input-level limit keep nothing
    (2605.25400), the stomach's runaway guards drop the runaway level, and the resource Fatals still end the run where
    they fire (OXIDIZED_DESIGN_DIVERGENCES #251). Guards:
    `fatal_salvages_partial_document::a_digestion_fatal_keeps_the_text_before_it`,
    `30_script_bindings::a_rhai_fatal_is_logged_once`.

  - **arydshln's dashed rules are drawn dashed.** A translation of upstream LaTeXML PR 2889 by Christopher Smolen:
    `\hdashline`, `\firsthdashline`, `\lasthdashline`, `\cdashline{a-b}` and the `:` and `;{dash/gap}` column rules
    are borders of the cells they rule, as `\hline`, `\cline` and `|` are, and each dashed side also gets the class
    `ltx_border_<side>_dashed`, which LaTeXML.css draws dashed (a side with a solid rule too stays solid). A `c`
    column before `:` is centred (was right-aligned, its cell a header guess), a leading `:` is the first column's
    left border with no gap left as text, a math array's `tex=` is its source (it held `\lx@add@cssclass`), and
    colortbl's `\arrayrulecolor` colours the dashed rules and is no longer undone when arydshln loads after colortbl
    (1909.02323's grey rules); `\dashgapcolor` and `\nodashgapcolor` exist, as in the package, only under colortbl;
    `\xleaders` stays TeX's after arydshln, and the binding is no longer reported as a stub
    (OXIDIZED_DESIGN_DIVERGENCES #1025, KNOWN_PERL_ERRORS #291). Guards
    `perfect_kernel_batcharydshln::{arydshln_dashed_borders_reach_the_html, arydshln_colortbl_rows}`, the
    `contrib/arydshln` golden.

  - **icml's notice legends are the notes of the names that show their mark.**
    `\printAffiliationsAndNotice{\icmlEqualContribution}` gave a note no author held, and each `equal` author an empty
    mark-only `*`; now each such author holds the legend as a note marked `*` ("Equal contribution"). Each legend of
    the notice (`\icmlEqualContribution, \icmlProjectLead`) goes to the names whose `\icmlsetsymbol` mark it opens with,
    one naming an institution too ("†Work done during internship at AWS AI", 2310.02777), one of a symbol holding a TeX
    special too (`\icmlsetsymbol{interns}{\#}`, 2306.03504). A notice holding a mark no `\icmlsetsymbol` label
    printed, a second mark the cut cannot reach (after `\quad`, `\\` or `\protect`, in a group, in math), or a
    conditional, an assignment or a footnote, stays whole, as before. `\icmlEqualContribution` ends with the space
    every icml20xx.sty gives it ("Equal contribution First", 2502.09860). 2602.04557, 1904.07793 (the
    corresponding author's e-mail kept), 2106.09776 (OXIDIZED_DESIGN_DIVERGENCES #1063, #954). Guards
    `perfect_kernel_batchdateicml::{icml_notice_legends_are_the_marked_names_notes, icml_notice_read_by_meaning}`.

  - **AAAI's `\affiliations` lines are the authors' affiliations.** aaai21-aaai2027's `\affiliations` redefines itself
    as its store, `\affiliations_`, which the raw class's title page prints; its lines stayed a block under the names.
    Each line now goes to the names whose marks request its label, an unlabelled institution to every author, as do
    the lines of a raw file's plain `\affiliations` store its title page prints (rlj.sty: 2605.26012); under
    `[submission]`, whose title page prints no affiliation, nothing moves. For every raw class whose title page prints
    such a store (aaai, rstransa, iau, alta, eph; caosp's numbered `\institute` entries stay as they were): a closing
    line of e-mails after the last label is the whole block's, not that label's — each address to the name it spells,
    else one per author in order where the spelled ones agree, else the block's, a lone address without its list's
    comma — unless the lines put each label's e-mails under it; a line (a document macro's text too) printing a list
    of addresses the reader cannot read is the author block's line as it prints, the rest still the authors'; an
    address inside a line of other words stays with its entry.
    2501.02471, 2511.12066, 2212.00442, 2508.05165, 2404.14949, 2511.11817, 2511.02997; 2211.16869, 2212.12190,
    2408.10349, 2412.03107 (OXIDIZED_DESIGN_DIVERGENCES #767, formerly #955). A raw class's
    affiliation store that no author carries (naverlabseurope.cls's `\affiliations` beside its own `\authors`,
    2408.05088) is counted in `Warning:frontmatter:unclaimed_store` instead of dropped silently. Guards
    `perfect_kernel_batchaaailabel::aaai_affiliations_rows`, `perfect_kernel_batch108b::a_store_of_a_refused_replay_is_counted`.
  - **An archive conversion reads only from its roots, and `--paranoid-input` confines a `.tex` file or a source
    directory the same way.** A confined conversion reads its source directory, the whole destination and site
    directories, the `--path` directories and the TeX installation (kpathsea's `$TEXMF` trees and `OSFONTDIR`). A file
    a document names outside them, by `../` or an absolute path, is refused with one `Error:refused_file` per name read:
    `\input`, `\include`, `\InputIfFileExists`, `\verbatiminput`, `\lstinputlisting`, `\VerbatimInput`,
    `\includegraphics`, `\includesvg`, `.bib` files and biblatex resources, `\import`/`\subimport`, `\usepackage`,
    `\documentclass`, `\pdfmdfivesum`, and document Lua's reads; a test of whether a file exists (`\IfFileExists`,
    `\openin`, `\pdffilesize`, l3file's `\file_if_exist:nTF`, Lua's `kpse.find_file`) is refused with a Warning and
    takes its not-found branch. A name that names no file is missing, as before (document Lua judges a name by its
    spelling, so it refuses every outside name, existing or not), and an image name such as `/fig.pdf`
    is looked for under each `\graphicspath` directory as TeX looks for it. A `literal:` input reads the TeX
    installation as a file does. A `\graphicspath` or `\input@path` directory outside the roots is dropped with a
    Warning; the working directory answers no bare name unless it is a root. Every `cortex_worker` job is confined. A
    `--dest=out.html` in a directory holding other files lets the document read them (docs/release/SAFETY.md).
    Document Lua is held to the roots by allowlist: every texlua function that reads a named file checks the name
    before it opens it, and every other C function not known to name no file is refused. A resource the document
    asks post to copy (`\lxRequireResource`) is held to the roots too. A symbolic link in a `--paranoid-input` folder is
    followed only to a file inside it, a name with a `..` part is judged where the system opens it, links followed,
    and a `.tex` input's folder stands in for the working directory, so a run started elsewhere is clean. A
    conversion that is not confined is unchanged, `.//x` and `./../x` aside: in every conversion, `.//x` (and
    `././/x`) is read as TeX reads it, `./x` (KNOWN_PERL_ERRORS #1343; OXIDIZED_DESIGN_DIVERGENCES #1183), and
    `./../../x` is the file two levels up, as TeX and Perl read it. Guards
    `perfect_kernel_batchparanoidin::*`, `cortex_worker_untrusted_bindings::cortex_worker_reads_only_from_the_papers_roots`,
    `latexml_core` `util::pathname::tests::confinement_follows_its_guard`.
  - **A line of the author block no name claims is a note of the document, not a nameless author.** AAAI's closing
    e-mail lines no name spells (2109.05257, 2508.16571), its lines of addresses
    the reader cannot read (2511.21717), its affiliations marked after their text (2501.02471) and autart's
    `\thanks[footnoteinfo]` no `\thanksref` marks (2008.08913) were the contacts of an author with no name;
    each is now an `ltx:note` of the document's of its role, a line under the names (an e-mail line where it prints an
    `@` under no label of its own, not an "Affiliation:"), a thanks where an unlabelled `\thanks` sits. JATS and TEI
    write the document's notes as the article's author notes (`<author-notes>`, `<notesStmt>`), no longer as body text
    (OXIDIZED_DESIGN_DIVERGENCES #1063, #767; KNOWN_PERL_ERRORS #1350). Guards
    `perfect_kernel_batchaaailabel::aaai_affiliations_rows`, `integration::document_notes_are_author_notes_not_body_text`.

  - **The MSC edition of an AMS class's or amsppt's `\subjclass` follows its codes.** The call's year, or the
    author's own `\subjclassname` (or amsppt `\subjclassyear`) that the class discards, stands when every code is in
    that edition; codes that fit one edition name it; a printed year the codes refute gives the edition current at the
    source's date, or the nearest one that fits (undated, the oldest). The name and the scheme follow, the scheme alone
    where the class prints the author's own label (`\subjclass[2011]` after a renewal); each correction is an
    `Info:frontmatter:msc_edition`, each code in no edition an `Info:frontmatter:msc_unknown_code`. The table is the
    full list of MSC1991, 2000, 2010 and 2020 codes (identifiers only, with attribution). 1501.02464: 2020 → 2010 (its
    renewal); 0904.0450: 2020 → 2000; 2111.04526: 2010 → 2020 (57K12); 1204.4468: 2000 → 2010; dg-ga9604003:
    2020 → 1991 (OXIDIZED_DESIGN_DIVERGENCES #1168). Guard `perfect_kernel_batchmscinfer::mscinfer_rows`.

  - **An AMS class's `\subjclass` sets `\subjclassname` at the call, as amsart.cls does.** Each call names its
    edition's "Mathematics Subject Classification", over a `\subjclassname` the preamble renewed, which the class never
    prints (1501.02464 and 2503.20773 named the renewal's year); an edition the class does not know (`\subjclass[]`,
    `\subjclass[1985]`) keeps the name in force with the class's Warning "Unknown edition (…)" (1001.1600,
    1601.08172). A renewal after the call is still the name `\maketitle` prints (0811.1789). KNOWN_PERL_ERRORS #1341;
    guard `perfect_kernel_batchthmedpsres::thmedpsres_rows`.

  - **An `\halign` in a TikZ node's text or formula is set as outside a picture: a Young diagram or an `\ooalign`
    symbol in a tikz-cd cell or label keeps its place.** Inside a picture `\halign` was the SVG matrix everywhere, so
    ytableau's `\vtop{…\halign…}` or an `\ooalign` in a node's text opened SVG groups in the node's content: the
    formula lost the alignment, or closed early with malformed-markup Errors (2604.27868 reached the error limit, a
    Fatal, and lost more than half its text).
    Text leaving a picture (`\pgfinterruptpicture`: nodes, labels, pins, edge nodes, node parts, `\pgftext`) now has
    TeX's `\halign` back, as tikz uninstalls its own commands there; tikz's `align=` lines and pgf matrices keep the SVG
    matrix, and `\lxSVG@halign` reverts as `\halign`. 1502.07025: 147 Errors → 1; 1901.06584: 57 → 0; 2604.27868: 1001
    Errors and a Fatal → 0; 2409.06632: 28 → 0; 2409.04903: 20 → 0 (OXIDIZED_DESIGN_DIVERGENCES #1167,
    KNOWN_PERL_ERRORS #1340). Guards `perfect_kernel_batchhalignint::text_leaving_a_picture_sets_halign_as_tex`,
    `perfect_kernel_batchpanic397::a_nested_ooalign_in_node_math_reverts`.

  - **thmtools' list filters, edpsmath's keywords, amsart's default MSC edition, and an `\item[…]` label that steps
    its own counter.** Under thmtools, thm-listof's `\showtheorems`, `\ignoretheorems`, `\onlynamedtheorems` and
    `\setlisttheoremstyle` are defined and `\listoftheorems[…]` reads its keys (`ignoreall`, `show`, `ignore`,
    `showall`, `onlynamed`, `title`), so a list holds only the theorems it names (2408.09583's "List of Models" listed
    every theorem); `\onlynamedtheorems` lists the whole set, with a Warning. edpsmath's `\keywords` (EDP Sciences,
    shipped with the paper) is the frontmatter's keywords, named "Keywords and phrases.": they were a footnote of the
    body (1901.04804) or, under `[proc]`, which prints none, lost silently (1110.0287; FIDELITY_CHARTER §2). Under the
    AMS classes a `\subjclass` without a year names the 2020 edition, as amsart.cls does, at each call (was 1991, or
    the year an earlier call gave; KNOWN_PERL_ERRORS #1337). `\item[\refstepcounter{\@listctr}…]`, which made its
    tags from itself without end, converts (1704.06431: `Fatal:Stomach:Recursion`, now 0 errors; KNOWN_PERL_ERRORS
    #1338). Guard: `perfect_kernel_batchthmedpsres::thmedpsres_rows`.

  - **A list's `\linewidth` is its line, as LaTeX sets it.** `\list` and every environment that is a list in LaTeX
    (itemize, enumerate, description, quote, quotation, verse, changepage's `{adjustwidth}`) now set latex.ltx's list
    registers: `\leftmargin` from `\@list<depth>`, the line narrowed by both margins, `\@totalleftmargin`; the standard
    classes set `\leftmargini`..`\leftmarginvi`, `\labelsep` and `\labelwidth` (article.cls:322-339) in ems of their
    size, and a center, theorem or proof clears the margins. Before, every margin was 0pt (as in Perl), so a
    `width=\linewidth` graphic in a list was 7-20 % too wide, and MDPI's `{adjustwidth}{-\extralength}{0cm}`
    full-width figures kept the text's width (`\extralength` is now the class's 4.61cm). A footnote, a float, a
    minipage or a `p` cell inside a list sets its own line; panels in an `{adjustwidth}` share its line (2405.20768,
    2408.06972); enumitem's stated `leftmargin`/`rightmargin` and its `wide` are read; a label's leading glue nets
    against `\labelsep`, as LaTeX's `\@item` cancels it (a syntax.sty grammar's tags open with no space, 2605.07451);
    a footnote's or a `p` cell's paragraphs in a list are unspaced; an enumitem `wide` list has no left margin,
    and a blank `\item[~]` label is dropped as an `\item[]`'s. A description label's opening `\hspace\labelsep` is the skip that nets away, its own `~` or
    `\quad` kept, and an itemize or enumerate nested in a description labels with its own label, not the
    description's bold one (a paralist `{compactenum}`, 1406.1992). `\list` resets `\makelabel` after the class's
    `\@list<depth>`, as LaTeX's does: a class that sets it there (tlp.cls) no longer gives every bullet and number a
    zero-width box, a kernel `\list` inside a description is not bold
    (2206.12224's `\item[-]`), a document's own two-argument `\makelabel` no longer reaches list items, and an
    enumitem `\newlist{…}{description}` list without a `font`/`format` key is bold.
    Guard `perfect_kernel_batchqa14k2::list_registers_set_the_line_width` (OXIDIZED_DESIGN_DIVERGENCES #29).

  - **Rhai bindings: a register getter's or a `fontTest`'s `Fatal()` stops the conversion, a rewrite's keeps the
    document, and ligature code may assign values.** A getter's Fatal was logged but dropped (the register read unset
    and the whole document was built), and so was a `fontTest`'s Fatal raised while a `\footnote` closed the text before
    it; each is now raised, printed once, by the core step after it, as Perl dies there: in digestion or the build it
    stops the conversion; in a `DefRewrite` rule it ends the rewrites, and the document is post-processed with status 3
    (a rule's own `Fatal()` lost the whole document to an extra `Error:document:convert`). A `fontTest` or a
    math-ligature matcher that assigns (`AssignValue`, `DefLigature`, `DefMathLigature`) panicked ("RefCell already
    borrowed", "checkin_value should only be called after checkout_value") and lost the document
    (OXIDIZED_DESIGN_DIVERGENCES #1028). Two changes reach every conversion: a logged Fatal from any rewrite rule,
    native or Rhai, now keeps the document, and the math ligatures retry every remaining matcher after a match, as Perl
    does (`Document.pm:1174-1183`). Without a script binding, the output measured byte-identical (the four
    `docs/examples` fixtures, 2103.04797, math0211159), at most +0.06 % instructions. Guards:
    `30_script_bindings::a_rhai_fatal_is_logged_once`, `perfect_kernel_batchw3rd::rhai_thin_wrappers`.

  - **Tests: guards read whole elements.** The shared test helpers (`latexml_oxide/src/util/test.rs`) gain
    `xml_elements`, `element_count`, `assert_all_elements`, `assert_no_element` and `markup_text`, which match an
    attribute at its start (`id="p1"` is not `xml:id="p1"`), skip comments, CDATA and processing instructions, and read
    an element whole; `assert_no_element` also fails on a matching start tag left open. Listing guards pin whole
    `<listingline>` elements. `LATEXML_TEST_SHADOW=<absolute dir>` logs every `xml_element` call that disagrees with the
    new reading (0 on the whole suite) and fails when it cannot write. No conversion output changes.

  - **amsppt (AMS-TeX preprint) references keep their fields.** Each `\ref` field is digested as amsppt's `\makerefbox`
    boxes it, so field macros that assign (math0610862's `\noOf`) no longer misfire: math0610862 and math0205237 no
    longer end in `Fatal:TooManyErrors` (101 Errors → 2; +1,985 and +2,144 words), and math9204232's 5 references are
    back. A field that prints only a rule (`\bysame`) is kept; a `\ref` left open is closed by its next `\par`, `\ref`
    or `\endRefs` with AMS-TeX's Error and every field kept; `\newline` in a reference is a line break; a field marker
    inside a group the field opened no longer invents a picture; the `\paper` italic no longer leaks over the journal
    and year. Guards: `perfect_kernel_batchamsppt`.

  - **hyperref keeps the kernel's `\refstepcounter` on a format from 2024-11-01, as hyperref.sty does, and sets
    cleveref's label data through its `hyperref/fixcleveref` plug.** A document's
    `\let\H@refstepcounter\refstepcounter` no longer loops (2609.30372: a `Timeout:Recursion` Fatal, now no Fatal);
    with cleveref loaded before hyperref only cleveref's own load-order Error remains, as in pdflatex (1811.08194,
    1909.08399), and its typed `\refstepcounter[thm]{myc}` no longer prints `thm]myc`. Such documents now run cleveref's
    own `\refstepcounter`, as pdflatex does (1811.08194: +7.3 % instructions, the cost the other load order already
    paid). Guard: `perfect_kernel_batchloopfix::hyperref_leaves_refstepcounter_to_the_kernel`.

  - **Fewer `unsafe` blocks (issue 937, phase 2 step 1).** The glibc heap statistics (`mallinfo2`) and mimalloc's page
    purge (`mi_collect`) are each called from one safe function in `heap_trim.rs` (`c_heap_mb`, `collect_rust_heap`);
    their other call sites are safe code: 69 → 65 `unsafe` keywords. Output byte-identical; instructions and syscalls
    unchanged.

  - **An `\item[label]` in `{thebibliography}` is an entry labelled as written,** as LaTeX prints it (asl.cls author
    groups, backref's `\item[\@biblabel{1}]`, `\item[]`, footnote marks): the label was printed twice ("[1] [[A1]] …")
    and each later entry, and its citations, numbered one too high, as in Perl (KNOWN_PERL_ERRORS #1335). Witnesses
    1005.4193, 0705.0395, 1211.3435, quant-ph0409153 (`\cite{audenaert}` now [25], as the PDF).

  - **manyfoot, nccfoots and bigfoot are bound.** A declared series' `\footnote<X>` is a footnote marked as the series
    prints it (its counter and `\thefootnote<X>` style, `[<n>]`, a minipage too); `\footnotetext<X>` and
    `\Footnotetext<X>{<mark>}` are footnote texts marked as given, never taken for the text of a main `\footnotemark` of
    the same number; bigfoot's series too. The `\endminipage` Warning on every manyfoot or bigfoot load is gone, and
    manyfoot's begin-document definitions (`\MFL@fudgefactor`, `\MFL@paraskip`, `\defaultfootnoterule`) are kept for the
    packages that read them. Witnesses 2511.01971 (an e-mail line in `\author`, lost before), 2609.01974. Guard:
    `footnote_series::footnote_series_rows`.

  - **Identical images keep their own paths.** Two `\includegraphics` of different files with the same bytes each
    link their own file, as Perl does (`Post/Graphics.pm` L289-300), also under `--sitedirectory`; before, both linked
    the first file's path, so a page silently depended on another folder's file. Converted images and generated `xN`
    copies still share one file per content (OXIDIZED_DESIGN_DIVERGENCES #24).

  - **One longtable caption.** A `\caption[]{… (continued)}` in `\endhead` no longer shows as a second caption at the
    table's foot, and a `\endfoot` caption after `\endlastfoot` no longer moves to the head (Perl does both;
    KNOWN_PERL_ERRORS #1333).

  - **`\usepackage[svgpath={figs/}]{svg}` finds its SVGs,** reading the option as svg.sty's `\svgpath{{…}}`
    (svg.sty:546-556). As in pdflatex, the option holds one path: `svgpath={{a/}{b/}}` is not a list.

  - **Split pages no longer overwrite each other or leave the destination.** Under `--splitnaming=label`/
    `labelrelative`, two labels that name the same file (`dup` and `dup/`, `./x` and `x`, or `index` beside
    `index.html`) wrote both pages to one file, losing one (1502.05726 lost two appendix subsections); the second page
    now takes its id (`A1.SS2.html`), with a Warning. A label that would put its page outside the destination
    (`\label{../esc}`) is an Error, and the page is written inside under its id. Under `labelrelative` an unlabelled
    page is named relative to its parent's id, as in LaTeXML (`sec/SS1.html`, was `sec/S1.SS1.html`). One page namer
    serves both split paths (OXIDIZED_DESIGN_DIVERGENCES #1164).

  - **Split pages are named in Perl's order, each page before its children,** on both split paths: when two labels
    give the same file, the earlier page in the document keeps it and the later one takes its id (Perl writes both to
    one file, which keeps the later page). Under `--splitnaming=labelrelative`, a page whose label climbs out of its
    parent's folder (`\label{../up}`) now gets links that resolve. Collision and escape messages print page paths
    relative to the destination, EPUB included, and print a bare destination's directory as `.`.

  - **Eleven fewer `unsafe` sites (issue 937, phases 1 and 3):** the cortex log mirror, the crash-cause record, `getpid`
    and the watchdog's stderr line use safe `rustix` calls; `getrusage` has one call site; `--init` no longer writes
    `LATEXML_INI_MODE` into the process environment (an in-process switch; the variable is still read). 69 `unsafe`
    keywords remain (80 before). Output is byte-identical; user instructions −0.4/−0.5 %, task-clock and system-call
    counts unchanged.

  - **`\graphicspath` and `svgpath` entries that are absolute on Windows (`C:/figs/`) are searched as written.** They
    were recognized by a leading `/`, so a drive-letter entry was joined under the source directory and its figures
    went missing; both now ask `pathname::is_absolute`, Perl's `pathname_is_absolute`. Guard:
    `perfect_kernel_batch79g::an_absolute_graphics_path_is_searched_as_written` (red on Windows).

  - **The graphics cache delivers its images by copy, not hard link, and prunes to 90 % of its cap.** An output image
    edited in place no longer rewrites the cache entry and every other document's copy; an insertion no longer walks
    the whole cache (only past the cap, by a usage tally). Output byte-identical. Guards:
    `graphics_cache::tests::{an_output_edited_in_place_leaves_the_cache_and_its_siblings,
    a_prune_leaves_the_low_water_mark_and_a_later_insertion_walks_nothing}`.

  - **Three fewer `unsafe` sites (issue 937, phase 5):** the `unsafe impl Send/Sync` markers on `State` and `Stored` are
    gone. Output byte-identical. (The `unsafe` counts in these entries are of every `unsafe` keyword in code, as the
    ratchet `unsafe_sites_ratchet::unsafe_sites_only_fall` counts them: 80 → 69 → 65.)

  - **cortex_worker: `--max-rss-mb` sets the cooperative memory fuse and the streaming watermarks for standalone and
    pool workers, as it already did for harness children; `LATEXML_RSS_CAP_BYTES` no longer overrides the flag.** A
    worker's memory messages name `--max-rss-mb`, or no flag, where they advised `--max-memory`, which `cortex_worker`
    does not accept; `tools/benchmark_canvas.sh` passes the fleet child's 5376 MiB. Guards: `cortex_worker`
    `cli_tests::max_rss_mb_sets_the_fuse_and_the_watermarks_in_every_worker_mode`,
    `cortex_worker_untrusted_bindings::a_standalone_workers_max_rss_mb_sets_its_fuse`, `stomach::memory_cap_tests::
    {the_fuse_fatal_names_the_knob_that_set_it, the_box_cap_fatals_name_the_knob_that_set_it}`,
    `watchdog::tests::the_oom_fatal_names_the_knob_that_set_it`.

  - **A Rhai binding's `insertXML` right after text keeps its markup** (#1034, in part). The open text is closed and
    the chunk goes into its element, as at an element point (unchanged there); an element holding only text was lost
    with no message, one with element children gave a NULL-pointer script error. A chunk using a namespace prefix it
    does not declare (`<ltx:emph>` without `xmlns:ltx`) is refused with an `Error:malformed` and inserts nothing,
    where it made a schema-invalid element literally named `ltx:emph`. OXIDIZED_DESIGN_DIVERGENCES #66; guards
    `30_script_bindings::{insert_xml_at_a_text_point_keeps_the_chunk, insert_xml_at_an_element_point_inserts_in_place,
    insert_xml_refuses_an_undeclared_prefix}`.

