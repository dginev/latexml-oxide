# Perfect-kernel topical repro corpus

Minimal, self-contained `.tex` reproductions of perfect-kernel failures, grouped
by the *mechanism* they exercise (not by package), so one topic can be worked
to green at a time and re-checked as a unit. Run a topic with
`tools/perfect_kernel/repros.sh <topic>`; see `repros.sh --help`.

This directory is deliberately outside `latexml_oxide/tests/` — a `.tex` under a
fixture root without a golden `.xml` silently passes. A repro that turns green
gets a guard (`% row:` lines in its header, "Guard rows" below, when one conversion
checked by counts and fragments suffices; else a Rust test in `cluster_package_guards/`)
and STAYS here as a topic regression check — except a green `math-parse/` repro
whose guard only asserts whole `<Math>` elements: it moves into a grouped golden
pair `latexml_oxide/tests/parse/<phenomenon>.tex` + `.xml` (one `\section` per
former repro, headed `% formerly repro math-parse/<name>`), its guard retires, and
`perfect_kernel_batch57::parse_groups_are_warning_free` (list the group there) keeps it free of
warnings. A guard that keeps an override, a warning count or HTML/MathML keeps its
repro here, unless it converts its grouped golden file itself and pins that file's
warnings by count (`tests/parse/sampled_readings.tex`, whose rows must enumerate more
than ten readings: `perfect_kernel_batch57::sampled_readings_match_asf`).

## File conventions

One repro per file, ≤ ~20 lines, `article` class unless the class is the subject,
raw-load preload assumed (`[rawstyles,rawclasses]latexml.sty`; add
`% preload: [luatex,rawstyles,rawclasses]latexml.sty` for a LuaTeX-oracle doc).
The header comment block is machine-read by `repros.sh`:

```latex
% witness: numerica/numerica (numerica.tex:898)     <- corpus doc + line
% oracle:  pdflatex 0 errors                        <- the ground truth
% engines: rust=6 perl=6 (2026-09-03)               <- last measured
% expect:  0 errors; cell Math contains XMTok 0.125 <- 0 errors + ONE structural check
% status:  RED                                      <- RED | GREEN | CONTROL
```

`CONTROL` marks a shape that pdflatex ALSO rejects (e.g. `${$b$}$`); it must
keep producing an error and documents the boundary of the mechanism.
`RETIRED` marks a RED whose expected output a ruling withdrew (today's output accepted); the file stays while a
guard row reads it (`include_str!`), and `repros.sh` treats it as informational, as RED.

## Local-only third-party files

A whole or large copy of a third-party package or class is not committed (DG 2026-12-17: a partial copy of an LPPL
file is a Derived Work, and several state no licence). It stays at its repository path under the gitignored
`background/vendored-fixtures/` of the main checkout, or under `$LATEXML_VENDORED_FIXTURES`
(`docs/ENVIRONMENT.md`); a guard reads it through `latexml::util::test::vendored_fixtures` and is skipped visibly
where neither is here. A repro header's "the class beside it" names such a file; copy it into the repro's folder to
run the repro with `repros.sh`. The files: `captions-floats/caption3_v18h/caption3.sty`,
`sectioning-frontmatter/{bmcart2017_copy,bmcart_marks_copy}/bmcart.cls`, `sectioning-frontmatter/svproc_copy/svproc.cls`,
`index-bib/mn2e_natbib_copy/natbib_vw.sty` (also read by `stand-in-copies/provides_route/`),
`stand-in-copies/provides_route/{bookcopy,stdderiv}.cls`, `class-bindings/neurips_commented/neurips_2022.sty`,
`class-bindings/neurips_sub/sub/neurips_2022.sty`, `stand-in-copies/ragslab/ragslab.sty` and
`stand-in-copies/aas_macros_after_aastex/aas_macros.sty`.

## Guard rows

A green repro whose guard is one conversion checked by diagnostic counts and XML fragments carries the guard itself,
as `% row:` lines in its header (DG ruling D-35c), instead of a Rust test; `cluster_package_guards/guard_rows.rs` runs
every row of a concern directory listed in its `concerns!` (one test per directory, or per part `p1`, `p2`, … of a
large one) and fails once with every failing row and its failed expectations. A structured oracle (whole elements
compared by a helper, several conversions, other outputs) stays a Rust guard.

```latex
% preload: ar5iv.sty                                  <- the conversion's preload, as repros.sh reads it
% requires: kotex.sty                                 <- header only: files the host tree must have, else skipped visibly
%                                                          (`texlive>=2024`: that year or later; `siunitx.sty+layer`: a siunitx our layer can be laid on;
%                                                          `siunitx.sty:\duration`: one whose text holds that; `siunitx.sty:!\duration`: does not)
% folder:  input_path_parts                           <- header only: a folder beside the repro (text files), written beside it;
%                                                          its name holds no space (name the parent of one that does)
% row:     errors 0                                   <- lines of `Error:<category>:`; also `warnings`, `fatals`
% row:     warnings 0                                 <-   (a class not stated expects 0)
% row:     has `<pubnote role="doi">10.65109/X</pubnote>`   <- the XML holds the fragment
% row:     lacks `role="dedication"`                  <- the XML never holds it
% row:     count 1 `role="doi"`                       <- the XML holds it exactly N times
% row:     page `Figure 2: Two. See b=2;`           <- the HTML page's text holds it
```

`page` reads the text of the HTML page, tags removed: numbers, labels, captions, words and what each `\ref` prints, in the
page's order; what the post-processing warns of counts in `warnings` and `errors` then. Before you pin that order compare it
with the PDF's: TeX moves floats, and `pdftotext` shows neither amsthm's □ (drawn with rules) nor our note popups as ours does.
One row per family of a matrix file (`every_…`, `…_in_every_…`) pins them all, and no id or width.

A row converts the repro in-process (`latexml::util::test::convert_bytes_files_then`: XML, comments off; the concern's `.rhai` bindings, and the `.cls`, `.sty`, `.eps` and `.png` files beside the repro that its code names, written beside it) under its `% preload:`
(`none` for none; no line, the raw preload above). A fragment is the literal text between the line's first and last
backtick, matched against the XML (`page` alone reads the HTML) with its `<!--…-->` comments removed and every whitespace
run collapsed to one space, so it is written collapsed and escaped. A fragment that could never match fails its row:
one that is empty or all whitespace, holds two spaces in a row or any whitespace but a space (a tab, a no-break space:
write it `&#xA0;`, and the XML is read with each one so named),
holds `<!--`, or holds an `&` that begins no `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;` or character reference
(`&#10;`, `&#x2014;`), as the XML escapes a bare `&`; one edge space is legal (`` count 2 `<bibliography ` ``). No XML
fails a row. Warnings count as `warning_count` counts them (a TeX Live obsolescence notice aside).

A row line is a `%` line, indented or not (an indented one reads as one without), whose first word, in any case,
starts with `row` and, past any run of punctuation, digits and whitespace, goes on with a row verb (`% row has`,
`% Rows: errors 0`, `% row1; has`, `% row - has`). For the word `row` alone it is also one followed by a colon
(`% row: hass`) or, past whitespace only, by a backtick or a verb misspelt by one letter in a word of four or more
letters (``% row `x` ``, `% row hass`); after punctuation a backtick is prose (``% row, `Ehsan` ``), as is a
word more than one letter from a verb or shorter than four letters (`% row was`). A row line out of the leading
comment block, not written `% row:` followed by a verb, or with an unknown verb, a bad count or a class counted twice
fails its row, naming the line. Other prose that begins with "row" (`% row-head peek`, `% row lines = …`) and the
`% rows:` sub-case key (no verb after it) are not row lines. A repro holding a row line outside a listed concern fails
`guard_rows::every_row_has_a_runner`.

Name files `<mechanism>_<witness>.tex`; a topic `NOTES.md` holds the root-cause
summary per repro (mechanism with `file:line` into latex.ltx / the `.sty` /
tex.web / Perl, classification RUST-ONLY / SHARED / PERL-ORIGIN, fix site,
dead ends) — conclusions only, the play-by-play stays in the agent transcript.

## Topics

| Topic | Mechanism |
|---|---|
| `list-structure` | list containers and what may stand in them before/between `\item`s — auto-opened items (OXIDIZED_DESIGN #261) |
| `alignment` | `&`/`\\`/`\cr` handling, the per-cell hidden `$` pairing (`\lx@dollar@in@mathmode`), `\halign` templates, column types |
| `boxes-groups` | a box/group opened in one macro and closed in another (`\hbox\bgroup…\egroup`, ulem word boxes, `\begingroup`/`\endgroup` across mode frames), mode-frame errors |
| `index` | `\index` entry writing/expansion (`\protected@write`), makeindex-round-trip packages, `\edef`+`\write` of mode-dependent conditionals |
| `string-mouth` | tokens re-read from a string (`SanitizedVerbatim`, `\scantokens`, `\write`+`\input`, pre-tokenized bodies): lost catcodes, invented EOFs, conditionals cut at a mouth boundary |
| `sectioning-frontmatter` | `\@startsection` seam, `\maketitle`/`\@maketitle`, class-owned `\section`, sectioning inside lists/items |
| `luatex-profile` | LuaTeX-oracle docs under `[luatex]`: engine probes, `\directlua` bridge, Unicode text commands |
| `block-model` | schema content models: what a container admits, and where an inadmissible child goes (quote → `para`/`logical-block`/`sectional-block`, OXIDIZED_DESIGN #271; `Meta.class` out of math text, #272) |
| `expl3` | l3 kernel behaviour under raw load: regex, keys, hooks, `\mode_if_math`, file boundaries |
| `streaming` | streaming-mode bookkeeping (yields, spills, `node_boxes` sweeps); run with `--streaming`, as `repros.sh` runs eager only |
| `split-navigation` | a split site's page tree: the parent Scan files each page under (Split's `upid`), hence its up/prev/next and title chain; run with `--splitat=section --format=html5`, as `repros.sh` writes XML only |
| `kernel-alignment` | kernel `\halign`/`\noalign` behaviour: periodic and non-periodic templates, `\omit`, `\noalign` placement and brace hacks, `\everycr`, longtable page breaks, ragged rows |
| `alignment-ledger` | the per-cell ledger: the hidden `$` pairing and brace groups in a cell, `\\`/`\arraycr` read inside a cell, `&` reached through `\expandafter` |
| `alignment-bindings` | package-level tables (nicematrix `\CodeBefore`/`\CodeAfter`/cell nodes, tabularray, ltablex, listings in a `p` column) |
| `captions-floats` | `\caption` and floats: captions outside or inside boxes, rotated and side floats, subcaptions, class-owned float environments |
| `expansion-primitives` | expansion and assignment primitives: `\everyeof`/`\endinput`/`\noexpand` at input ends, `\afterassignment`, `\ifnum` lookahead, `\csname`, dimension scanning, hooks |
| `parameter-conditional` | macro parameter delimiters and conditionals: delimiter mismatches, `\ifx`/`\fi` balance across boxes, conditionals read in style parameters |
| `macro-state` | definitions and state that outlive (or fail to reach) their scope: catcodes leaking through `\input`, hook order, allocated registers, `\patchcmd` bodies, scoped knowledge |
| `unicode-catcodes` | bytes and catcodes: the byte mouth for 8-bit encodings (T1, cp1251, UTF-8 lead bytes), `\DeclareUnicodeCharacter`, font encodings in force |
| `fonts-nfss` | NFSS state: the preloaded encoding, `\fontsize`/`\selectfont`, a raw class's nominal `\normalsize`, `\f@family`/`\f@series`/`\f@shape` following every text font switch, `\the\font` |
| `loader` | package and class loading: options passed and kept, versions, `\AtEndOfPackage`/hooks, file-name stacks, bindings that call a class's internals, raw loading vs binding |
| `babel-lang` | babel/polyglossia/language options and shorthands under the pdflatex/lualatex oracle |
| `backend-persona` | the engine persona: `\ifpdf`/`\pdfoutput`, pdfTeX/XeTeX/LuaTeX primitives, backend selection, engine-only packages |
| `beamer-stubs` | beamer frames, overlays and mode specs, with the stubs beamer's bindings stand on |
| `index-bib` | bibliographies and citations: `.bib` field formatting, biblatex/biber `.bbl`, bibliography styles |
| `graphics-tikz` | drawing: picture, pstricks, TikZ/pgf keys and nodes, SVG conversion, graphics inclusion |
| `graphics-axodraw` | axodraw v1 Feynman diagrams (the native binding of its PostScript procedures) and the picture labels they place |
| `graphics-tpic` | tpic `\special`s in a picture drawn as picture elements where a DVI driver draws them (eepic, xfig's `fig2dev -L eepic`; `tpic.rs`, OXIDIZED_DESIGN_DIVERGENCES #1313); the oracle is latex + dvips -R2 / dvisvgm, pdflatex draws none |
| `math-parse` | the math parser: its grammar (signs, bigop operands, fences), cells' punctuation, math ligatures, unparsed-math reporting; green shapes live in `latexml_oxide/tests/parse/` (grouped golden pairs) |
| `math-mathml` | the MathML of a formula whose XMath is right: spaces at the edges of a list, and beside a repeated operator (KNOWN_PERL_ERRORS #1684) |
| `amstex` | AMS-TeX documents (`\input amstex`, `\documentstyle{amsppt}`) read under the LaTeX route: plain's `\end`, amstex.tex's own definitions (oracle: the `amstex` format) |
| `class-bindings` | names a class (or a package it loads) defines that its binding must own: the K22 census of shipped class copies against run-336 first errors |
| `package-bindings` | commands and internals a package's real `.sty` defines that its binding must own, because papers (or the raw code they load) call them: run-340 first-error "undefined" names |
| `paragraph-mode` | mode changes at paragraph boundaries: tex.web §1046-1047 `\par`/`\end{X}` in inline math ("Missing $ inserted"), the formula's end around a stray `}`; the glue between two paragraphs (`--ltx-skip-before`, OXIDIZED_DESIGN_DIVERGENCES #1050) |
| `singletons` | one-off package defects whose mechanism has no topic of its own |
| `stub-dependencies` | a stub binding (a package not interpreted raw) loads what the real package loads, option-driven loads included, and defines its public names; class bindings likewise for their classes |
| `stand-in-copies` | a stand-in binding followed by the paper's copy of its file, which only provides: extras, owned names kept, scratch logic, nested loads, deferred hooks (OXIDIZED_DESIGN_DIVERGENCES #731) |
| `cross-references` | `\label`/`\ref`: the object a label names and the number `\ref` prints — a label after a raw `\refstepcounter` (tcolorbox boxes, a `\put`) names the box the step numbers (OXIDIZED_DESIGN_DIVERGENCES #813) |
| `reversion` | what a definer reverts to in `tex=`: the user-level macro, never a `\lx@…` internal — a Perl `sub { }` body leaves no box, an undef body's box reverts its arguments, an internal constructor carries its macro's `alias` |
| `graphics-post` | what a converted graphic's file holds against the size the HTML asks for (`latexml_post` Graphics): a sized vector render's root (OXIDIZED_DESIGN_DIVERGENCES #1034); run with `EXT=html` (`kit/probe.sh`), as `repros.sh` writes XML only; what a figure shows against latex + dvips or pdflatex: `% pixel: <n> <x> <y> <colour>` lines, checked by `kit/pixel.py` |
| `sizing` | what `\wd`, `\ht` and `\dp` of a formula say against pdflatex's: math accents, lines, braces and long arrows (KNOWN_PERL_ERRORS #1694) |
