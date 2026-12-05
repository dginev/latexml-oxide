# Deep deferred families — parked work

> Lifted out of `docs/SYNC_STATUS.md` on 2026-07-25. Large or shared-machinery
> items, each needing a dedicated session. Parked deliberately: read the entry
> before starting, several carry explicit "do NOT start" directives.

## Deferred by the difficulty rule (user 2026-10-28)

The user's rule for questions that waited on a ruling: easy, pragmatic improvements are in scope; high-difficulty
recovery cases are recorded here with their witnesses. Each OPEN_ROWS row named below says so in its status.

- **Hand-typeset title pages with no `\author`** — the frontmatter scorer's largest bucket: 178 of 2,578 sample
  papers (6.9 %; `article` 119 of 842) print their authors in a `center`/`titlepage` block or a macro of their own,
  so no creator is made (Perl the same). Needs a new capability — recognising a typeset title block, best from TeX's
  own output (OPEN_ROWS design row "title-page line membership from the speculative title-page run", task #367).
  Witnesses 1705.02941, 1010.5721, 1707.06242 (a paper's own `\authors{…}`), 1103.2069, 1710.03652, 1105.3169,
  1803.08128, 1109.1681.
- **Names stacked under names with no line between** (85a residual, OD #900): `Ann Able \\ Bob Baker \\ Univ X`
  stays lines of the first author, as Perl reads it. Nothing in the text tells a stacked run of names from a name over
  a name-shaped institution, so it needs the labelling study (`../archive/AUTHOR_BLOCK_LABELING_DESIGN_2026-10-28.md`, not built). Witness
  1702.07694 (Peter I. Frazier, Shane G. Henderson); RED `author_block_stacked_names_each_a_creator`.
- **adassconf's typesetting `\author`** called once per author keeps only the last call (astro-ph0101447); the class
  prints each name at its call, so recovery needs the calls collected in order rather than the kernel store.
- **An abstract set before `\maketitle` whose class prints title-page pieces above it** (17 sample papers, the
  frontmatter scorer's out-of-order class; `agent_reports/2026-10-28_rc_order.md` G-B): the abstract's source position
  is before the deposit, but the class's `\@maketitle` prints address, then abstract (sibgrapi.sty:65-81,
  w-art.cls:711-764, ifacconf.cls:983-1059), so placement alone cannot recover the order — it needs the class's own
  print point for the abstract (the deposit expanding the nulled abstract store into a marker), K11 on raw `.sty`
  loads (cesj `\institute`, sibgrapi) and accumulating stores (w-art's `\g@addto@macro` `\address`). Witnesses
  0710.1854 (sibgrapi), 0910.5837, quant-ph0606237 (w-art), 1310.6133 (icrc2013), 1602.05576, 2508.18432 (ar-1col),
  2109.10941, 2406.03764 (putex), 2303.16316 (jheppubmodnew), 2406.16374 (lrec-coling2024), 2501.06929 (SCITEPRESS),
  2509.01217 (melba), 2603.12634 (tea), math0408149 (gtart_h), physics0510010 (cesj), 1309.1610, 2104.15006
  (ifacconf), 0806.3855 (an: `\@maketitle` prints `\@keywords` before `{\@abstract}`, an.cls:717-721; Perl drops
  both), astro-ph0607079 (SolarPhysics: the `{opening}` abstract is a store, printed after `\@title`
  `\@authorsandinstitutes` `\@date`, SolarPhysics.cls:901-908, :949-952; Perl drops the title page; root-cause
  `agent_reports/2026-10-30_rc_abs5.md`). Nothing is lost; the pieces are body text after the abstract. Witness TODO (user 2026-10-28: deferred,
  kept tracked): 2403.15998 (ifacconf, a late abstract) — `\open@fm` (ifacconf.cls:984-1070) sets the title-page
  deposit, the abstract's marker and the keywords in one block, so 86g's cover rule fails safe and leaves it as is; an
  ifacconf binding (24 of 30k papers) would fix it and 1309.1610, 2104.15006 together.
- **Abstracts a class stores or queues** (86i residuals; OD #154, #903). Since 86i every abstract printed where it
  stands is kept, as the vendored Perl keeps it; three shapes remain where the class does not print where it stands,
  and four of the late placement (d)-(g):
  - (a) **Stored abstracts: one extra, unprinted.** A class whose `{abstract}` stores its text for `\maketitle` or
    `\end{frontmatter}` prints only the last; we keep each (Perl too). Witnesses 2108.09753, 2412.03249 (elsarticle
    `\absbox`; 2108.09753's extra one shows its acronyms empty, "controlled by a ()", as they are defined after it),
    2406.04383 (ceurart writes `{abstract}` to a file with `\verbatimwrite`); two `{abstract}`s before `\maketitle` in
    amsart or revtex (`rc_abstract2` probes `p01_amsart2`, `p06_revtex`: pdflatex prints "B" only, we give A and B).
    The converse, q02: article's `\abstract{A}` then `{abstract}B` gives B only, where pdflatex prints both (the
    command-form dequeue cannot tell it from sn-jnl's store, 2305.00493). The same family: an abstract a binding adds
    after `\maketitle` with `\lx@add@frontmatter{ltx:abstract}` and no marker (rmaa's hand-off, oup's
    `\otherabstract`, which those classes print only inside `\maketitle`) has no source position, so no late marker
    places it: it stays right after the late abstract before it, carried along when that one moves (86i r3 review
    probe q9, r3 probe m4: behind the second's cover line, where pdflatex prints it after the next line or the body),
    or with the first in the head run, ahead of the cover lines (repro `late_empty_abstract_then_markerless_abstract`);
    late abstracts keep their source order either way (OD #903). Proposed fix: a per-binding
    `FmConventions` field, "stores its abstract until `\maketitle`/`\end{frontmatter}`", under which a later one
    replaces the stored one; it needs a class-by-class audit.
  - (b) **P1: a repeated queued `\lx@add@abstract` after `\maketitle` loses the printed ones before it.** A class whose
    `\abstract{…}` (`\renewcommand{\abstract}[1]{\begin{quote}…#1\end{quote}}`) prints in place keeps only the last of
    several after `\maketitle` (Perl, the base and 86i alike): `\lx@clear@frontmatter{ltx:abstract}` is Perl's
    dequeue, which empties the queue filled after `\maketitle`'s flush and ignores the name (`queue.rs`
    `dequeue_front_matter`). Review probes o7, o8 (86i r2). Differently named entries collide too, CONFIRMED: a
    queued `\lx@add@frontmatter{ltx:abstract}[name=Other]` after `\maketitle` is lost at the next `{abstract}` (86i r3
    probes m1, m2; Perl the same). The reverse shape: a queued `\lx@add@abstract` between two `{abstract}`s is
    removed by the later one's `\lx@clear@frontmatter` (86i r4 writer probe x2: `{abstract}` Env first, Cover two,
    `\lx@add@abstract{Queued second}`, Cover three, `{abstract}` Env third — pdflatex prints all three, we lose the
    queued one; int117a also loses Env first). No corpus witness.
  - (c) **P2: an empty `{abstract}` loses its printed heading.** pdflatex prints "Abstract" over nothing; we add no
    element (the base too; Perl keeps an empty one). Review probes o1, o4, q09 (86i). No content lost.
  - (d) **Keywords given after any late abstract but the last follow the last, and a carry can take them past later
    cover lines.** The frontmatter orders all keywords after every abstract in the head, so they ride with the run of
    whichever late abstract moves last. IEEEtran, after `\maketitle`: `Cover one`, `{abstract}First`,
    `{IEEEkeywords}kwone`, `Cover two`, `{abstract}Second`, `Cover three`, `{abstract}Third` — pdflatex prints "Index
    Terms—kwone" after the first; we give it after the third (repro
    `late_abstracts_keywords_after_the_first_follow_the_last`, 86i r4 review probe n2; o2g, keywords after the
    second, the same). With a refused move, `{abstract}`+`{IEEEkeywords}kwone`, `Cover two`, `{abstract}Second`, body
    prose, `{abstract}Third`+`{IEEEkeywords}kwthree`: Second's move carries Third and both keywords, so kwone lands
    past "Cover two" (repro `late_abstracts_keywords_carried_past_a_cover_line`, probe n10; 86i r3 put kwthree on
    the wrong side of the same line instead). 86i r2-r4 alike; int117a lost the earlier abstracts. Not a regression,
    no corpus witness. Fix direction: place keywords in the head by their source position relative to the late
    abstracts, so each late abstract's run holds only its own; the carry is not the problem.
  - (e) **A late abstract after a `{titlepage}` environment lands ahead of it** (readability: visible content
    reordered). article, after `\maketitle`: `{titlepage}` holding Cover one, `{abstract}First`, Cover two,
    `{abstract}Second`; then Cover three, `{abstract}Third` — we give Third, the titlepage, Cover three; pdflatex
    prints Third after Cover three. Repro `late_abstract_after_a_titlepage_environment_lands_ahead_of_it` (86i r4
    review probe n3); int117a, 86i r3 and r4 alike. No corpus witness.
  - (f) **An `{abstract}` inside a section or an appendix becomes a plain paragraph** with no "Abstract" heading;
    pdflatex prints the heading. The text is kept. Repro `abstract_inside_an_appendix_section_loses_its_heading` (86i
    r4 review probes n1, n6 — the latter after three carried late abstracts); int117a, 86i r3 and r4 alike. No corpus
    witness.
  - (g) **amsart keywords and subjclass given before `\maketitle` come out after the last late abstract**, where
    pdflatex prints them in the first page's footnote (`\@adminfootnotes`, amsart.cls:655-658). Repro
    `amsart_keywords_before_maketitle_set_after_late_abstracts` (86i r4 review probe n9); int117a, 86i r3 and r4
    alike. No content lost; no corpus witness.
- **Pathological authoring** (user 2026-11-01: "pathologically bad authoring markup, where recovery is impossible
  without breaking the more frequent cases … catalog such pathological cases and defer them"). Each case is the
  markup, why recovering it would break the frequent well-formed case, and its witness. No recovery is added. Each
  gets a RED repro once one is written. The frontmatter scorer excludes a witness here only for its lost-words shapes;
  every other violation still counts.
  - Prose typed in math: `\author{Shaomin Chen\\ $On~behalf~of~E949~Collaboration$}`. The remark prints as math
    italic letters. Reading math letters as words or a collaboration remark would re-read every formula in a title or
    a name line. The XML keeps the math, so the text is not lost. Witness hep-ex0409064.
  - A circled letter as an at-sign: `ajentzen\textcircled{\texttt{a}}cuhk.edu.cn`. Taking `\textcircled{a}` for `@`
    would turn every circled-letter mark into an e-mail separator. The text is kept as printed. Witness 2302.03286.
  - An accent command plus a combining accent on one letter: `Alle\'́e`, a source typo printing a doubled acute.
    Witness 1908.06645.
  - An unbalanced `\hspace{` in the author line swallows the next author. Perl reads it the same way; reported by the
    dev lost-words census and not yet reproduced. Witness 1605.04229.
  - Marks inside an e-mail template's domain: `$\{$name.surname$\}$ @ $^1$polytechnique.edu, $^2$inria.fr`. Reading
    a mark after an `@` as the domain's label would cut every address whose domain a footnote mark follows. The line is
    kept as printed. Witness 2009.04283; RED `sectioning-frontmatter/cut_acmart_template_address_line_red` (batch 100b).
- **FM-14** a class setter that builds the kernel's `\@author` from its stores (jfpc.cls:188-191; 1503.05530).
- **FM-15** vmsta 2018+ `\author@optarg` names made by `\csname`; a replayed `\maketitle` prints the author line
  and the e-mail line twice (1806.03850, 1810.09667, 2012.03249).
- **BIB-5** citation commands a paper redefines through `\@citex`/`\@lbibitem` against the locked `\cite` (6 papers);
  front-matter fields a class never typesets (revtex `\thanks` in `\author`, aastex running heads).
- **BIB-9** MathSciNet `MRREVIEWER` macros and Perl's MathReview synthesis (6 papers).
- **KRN-7** eqnarray REDs (`alignment/eqnarray_cr_row_column_count`, `lefteqn_overprint_keeps_template_material`,
  `eqnarray_side_content_only_cell`); the proposed rule — size never decides dropping content, only
  `Digested::is_skippable` — stands as the direction.
- **KRN-15** `\item[]` excluded from the OD #189 item bridge (2606.00118).
- **KRN-17** `\unvbox`/`\lastbox` residuals of OD #637 (awaiting R6; `boxes-groups/unvbox_lastbox_peel_loop`;
  math0301370's `diagrams` loops).
- **KRN-40** K9 Stage 1 frame ownership and Stage 2 (L 126, B 38 papers), and the study's six questions.
- **REF-6** cleveref formats that compute or make an object at the reference (typesetting them needs post to run
  TeX), range compression and late format settings.

## Deep deferred families (parked — large or shared; dedicated sessions)

- **Native `.bst` interpretation — DEFERRED (pending plan, ~a few months out; do NOT
  start work that requires reading `.bst`).** arXiv's bibliography convention is codified
  in `ar5iv.sty`: LaTeXML prefers a ready-made `.bbl` and, only if none is present,
  interprets the `.bib` itself into XML internally (its own `MakeBibliography` conventions).
  In production this is a non-issue — arXiv's AutoTeX runs `bibtex`, so a `.bbl` is present
  and the conversion reproduces the PDF. The gap only appears when a conversion sees
  `.bib` + `.bst` but **no** `.bbl` (e.g. a standalone/manual run that skips `bibtex`):
  the `.bib`-direct fallback cannot reproduce the document's `.bst` output, because we do
  not read `.bst` yet. **Witness: arXiv:2605.16562** (LNCS, `splncs04.bst`). With a
  `bibtex`-generated `main.bbl` present, the bibliography matches the PDF exactly — PDF sort
  order, inline `\url`/`\doi` links, no "External Links:" label, corporate author rendered
  "W3C Math Working Group". Without the `.bbl`, the `.bib`-direct path still diverges from
  the PDF in ways that genuinely require the `.bst` (DEFERRED): LaTeXML's own alphabetical
  sort (different order from splncs04), "External Links:" prefixes instead of inline links,
  and DOI shown as bare text (`10.48550/...`) rather than a `https://doi.org/...` link.
  These are inherent to synthesising a bibliography from `.bib` without the `.bst`, not
  formatting bugs. **Resolution:** until native `.bst` interpretation lands, rely on
  `bibtex`/AutoTeX producing the `.bbl` (production already does); no latexml-oxide change.
  To reproduce: `latex main && bibtex main`, add `main.bbl` to the source, re-convert →
  matches PDF; remove it → diverges as above.
  NOTE: two *native-pipeline* bib bugs surfaced by the same witness were genuine and have
  been FIXED (they did NOT need `.bst`): (1) the duplicate Note/External-Links bibblock
  (`8ffca54713`); (2) brace-protected corporate authors mis-split into initials
  ("{W3C Math Working Group}" → "W. M. W. Group") and the `@inproceedings` `booktitle`
  dropped to a "See ," artifact — both from the simplified `.bib` parser
  (`convert_bib_file_to_xml`) and the lightweight XPath matcher in `document.rs`
  (value-less `[@attr]` predicate treated as always-true; `split('/')` fragmenting a
  predicate's `../`). Fixed: corporate-author detection in `parse_bib_authors`, and a
  bracket-aware / existence-checking `findnodes_by_traversal`.
  **Stale identifiers, kept for the record:** `convert_bib_file_to_xml` and
  `parse_bib_authors` no longer exist — the whole simplified `.bib` parser was
  deleted 2026-07-26 when a raw `.bib` became a recursive engine conversion
  ([`BIBLIOGRAPHY_WORKLIST.md`](BIBLIOGRAPHY_WORKLIST.md) re-port item 1), so
  name splitting is now `bibtex.rs`'s port of `BibTeX.pool`. `findnodes_by_traversal`
  was replaced by real XPath in batch 56jd (`findnodes_foreign`, DIVERGENCES #307);
  this witness's bibliography is unchanged by it (13 items identical, without the `.bbl`). **No named guard survives for the corporate-author half**
  (`grep` for "corporate" / "W3C Math Working Group" across the tests returns
  nothing), so re-verify it on this witness before relying on it.

- **`Fatal:Stomach:Recursion` (43 cortex Rust-service fatals) — TRIAGED 2026-06-28,
  mostly SHARED / Rust-better; ~1 Rust-only over-fatal DEFERRED (deep core).** Two
  guards in `stomach.rs`: the box-cycle "Infinite digestion loop" (9 papers,
  stomach.rs:1040) and the token-stack-depth "Excessive recursion(?)" (28 pkg-loading
  + 6 box/thm, stomach.rs:1343, `MAXSTACK=200`). **Same-host Perl parity on an 11-paper
  sample: ~10/11 SHARED** — the box-cycle/digloop papers (1906.06902, 1810.02304,
  1911.00254, 1911.11563, 2605.27339) **HANG in Perl 50–94 s** while Rust fail-fasts in
  <1 s via the guard (**Rust strictly better**); others (1809.00641, 2103.12717,
  1409.4048, 2011.08422) fail in BOTH. **1804.01117 (svjour3) was thought Rust-only but
  is actually SHARED — see the corrected deep-dive below (Perl `--includestyles` hits the
  identical readBalanced failure).** Crucially the limit
  **matches Perl exactly** (`Stomach.pm:159 $MAXSTACK=200`, identical guard at L175) —
  so it is NOT a mis-set cap; do NOT raise `MAXSTACK` (diverges from Perl and lets genuine
  infinite recursion run). The guard is doing its job — this category is a Rust **stability
  win**, not a bug cluster.
  **DEEP-DIVE of the lone Rust-only case 1804.01117 (2026-06-28): it is NOT a
  stomach-accounting bug — it is a tikz/pgf cascade.** Full stack capture: the top ~170
  frames are `{ \bgroup { \bgroup …` piled up by **`\pgffor@expand@list`** (pgffor's
  `\foreach`), immediately after `Error:pushback_limit:Timeout … loading binding for
  'tikz.sty'`. Rust fails to load the `tikz.sty` binding (pushback-limit), leaving
  `\foreach` in a broken state that floods the digestion stack → `Stomach:Recursion`;
  Perl loads tikz fine and never gets there. (The earlier "Rust digests packages deeper"
  hypothesis was WRONG.) Minimal `\usepackage{tikz}`, the full preamble package set, and
  `tikz`+`\foreach` in the body all load CLEANLY — the binding-load pushback only triggers
  under the paper's specific complex state. **FULLY ROOT-CAUSED 2026-06-28 (a 2nd deep
  dive) — it is NOT tikz/pgf either; it is a Rust `read_balanced` bug in xint.** The
  trigger is **`--preload=ar5iv.sty` + `xintexpr` (loaded before pgfmath/tikz)**. ar5iv
  (INCLUDE_STYLES) RAW-loads xint; `xintexpr`'s load of its built-in float functions
  (`\xintdeffloatfunc`, e.g. xinttrig's `@sind`) runs `\xintexprSafeCatcodes` (a
  `\begingroup`) then `\XINT_NewFloatFunc`/`\XINT_NewExpr` (xintexpr.sty:4721) whose
  body-compilation does a balanced read that goes UNBALANCED ("readBalanced ran out of
  input in an unbalanced state" + "Attempt to close boxing group").
  **✅ SURPASS-PERL LANDED 2026-06-28: 1804.01117 now converts FULLY under
  `--preload=ar5iv.sty` (0 Error/Fatal, 423 KB HTML, renders cleanly with `--css=ar5iv.css
  --nodefaultresources --path=~/git/ar5iv-css/css`; 463 native MathML nodes, 0 degraded
  body nodes). Perl LaTeXML still DEGRADES to a 459-byte error stub here** (`latexml
  --includestyles` → 26 errors, the IDENTICAL `readBalanced ran out` at xinttrig.sty:350),
  so this is a genuine beyond-Perl win. The chain: ar5iv (INCLUDE_STYLES) raw-loads xint;
  `xintexpr` does `\edef\X{\scantokens{...}}` where `\scantokens` opens an autoclose
  "Anonymous String" mouth MID-`\edef`-body and the `\edef`'s closing `}` is in the PARENT
  file. The fix is two-part, both faithful to tex.web `get_next`/`get_x_token` §362-365:
  (1) **`read_balanced` now CROSSES autoclose mouths** (gullet.rs `None =>` arm: close the
  exhausted autoclose mouth and resume the parent instead of `break`-ing unbalanced — the
  same crossing `read_x_token` already does; dump-neutral, suite 1491/0). This kills the
  `\xintexprSafeCatcodes` `\begingroup` leak → no "Attempt to close boxing group" → no
  TokenLimit cascade. DELIBERATE divergence from Perl (Gullet.pm:466 `last`s here and so
  also fails this input). (2) the prior-committed transient-`\noexpand` arg-capture decode +
  per-token `\special_relax` family + native `\Ucharcat` (see
  [[ucharcat-char-generate-noexpand-2026-06-28]]) which eliminated the `\XINT_expr_var_!`
  expr-compiler cascade.
  **Residual (HARMLESS, package-load-time only): 112 `Warning:expected:<number>` during
  xinttrig's `\xintdeffloatfunc` compilation** (56× `\the` seeing `$`, 56× `\romannumeral`
  seeing the f-stop `\special_relax\XINTusefunc`, all inside the "Anonymous String"
  scantokens mouth). xint's compiled expression token-stream is slightly MISALIGNED vs real
  xint, so a number scan lands on the f-stop. **Zero body impact** — this paper only
  `\usepackage{xintexpr}` and never evaluates an expression in the body. Full xint
  expression *evaluation* fidelity (so a real `\xintthefloatexpr sind(30)` computes the
  correct value, not just "doesn't crash") is a deeper, separate surpass layer — **parked**.
  **LONG-TERM FIDELITY FOLLOW-UP (user-flagged 2026-06-28):** the ar5iv rendering is a fair,
  successful conversion but not yet pixel-perfect — improve the *fidelity* of **subfigures
  and listings (reflow)**. Tracked here as a long-term task (not a correctness bug; the page
  is far better than the prior broken/Fatal state). Repro + full bisection history in
  `docs/reproducers/xintexpr_pgfmath_ar5iv_pushback.tex`. The Stomach:Recursion category
  itself still has **zero genuine stomach bugs**.

- **1610.00974 step-3 (global p{}→VBox) + cluster-B — ✅ LANDED 2026-06-22, NO
  LONGER DEFERRED.** See "Landed this session" above. p{}/m{}/b{} columns now build
  the cell as Perl's `\lx@tabular@p` inline-block (VBoxContents); p/m/b `<td>`
  `align="left"`; **cluster-B FULLY RESOLVED**; fixes 1510.07685. Commits
  `f65b80c1c2` / `eb978df5a9` / `1867f17da9` (+ box-model `7545e07fd6`). NOTE: Perl
  has no collcell binding and does not raw-load `collcell.sty` (`notex=1`), so its
  `\collectcell` is undefined (use verbose Perl: `--quiet` hid the errors); ours binds
  collcell (`latexml_contrib/src/collcell_sty.rs`, since batch 53), a scanner that
  ends a cell at a row end or at its environment's end as collcell.sty does.
- **`expected:id` cmml dangling-XMRef tail** — MathFork/split content-arm xml:id
  duplication; the last live `expected:id` class. See
  `../archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md`. **★ CANONICAL WITNESS FIXED AT THE ROOT
  (2026-06-26q, LANDED on `class-b-xmref`):** the grammar rule `statements punct
  statement vertbar statements => vertbar_modifier_listlhs` makes a comma-list left
  of a conditional bar parse (`a,b|c` → `list@(a, conditional@(b,c))`, Perl-exact),
  so the witness's aligned `\Pr(s_A,s_B|\Omega)` arg parses → refs RESOLVE, dual
  PRESERVED. cb_repro & full witness `2311.01600` → 0 danglers; suite 1470/0; also
  fixes the standalone `a,b|c` aside. **RESIDUAL CHARACTERIZED (2026-06-26r):** the
  fix closed the "No node found"/DANGLING sub-case (canonical witness). The
  DOMINANT remaining `warning/expected/id` cortex cluster (**370 tasks**) is a
  DISTINCT class — `Missing idref on ltx:XMRef … _xmkey is `` ` (keyless XMRef, no
  idref, document.rs:3238), NOT a dangling idref — Rust-only (0704.2334 Rust 2 /
  Perl 0), from `\quad`/`\;`-separated **formulae/lists** with function-fence
  applies; context-dependent; root = `formulae_apply` content ref whose key never
  reaches the presentation item's top node (structure captured 2026-06-26t: a
  `formulae@` dual with a trailing bare `XMRef _xmkey=XM291` and no presentation
  top carrying XM291; the extend path doesn't clone `right`, so it's a subtler
  nested-relation/`\lx@dual` interaction). **SEVERITY: content-MathML QUALITY gap,
  NOT corruption** — the keyless ref has no idref so the prune sweep skips it; it
  survives with the faithful `Missing idref` Warn, schema-valid, no content dropped.
  Lower-priority cMML-polish item for the deferred math-fork session; the two
  higher-severity sub-classes (Class-B dangling + content-corruption) are FIXED.
  **★ COMMON SUB-CAUSE FIXED (2026-06-26v):** the keyless bare ref is a
  distribute-dual extend interaction — `distribute_list_relation` makes a
  `formulae`-content dual with a relation-`Apply` (non-Wrap) presentation; the
  formulae/list extend paths then push a content ref but silently skip the non-Wrap
  presentation → bare ref. Fix = gate the extend on a Wrap presentation (fall
  through to a fresh dual otherwise). Witnesses 0704.2334/0705.0790/0707.1173 →
  0 Missing-idref; suite 1471/0; regression `cluster_formulae_distribute_no_bare_ref`.
  PARTIAL: 0707.1339 still emits 2 (a different sub-cause). **QUANTIFIED 2026-06-22 (pre-fix): this WAS the
  #1 remaining Rust-only divergence** — `warning/expected/id` is **1005 cortex
  tasks** ("Cannot find a node with xml:id='S…E…m1.N'" from
  `latexml_math_parser/src/parser.rs:2840`; math-node ids, so genuinely the
  content-arm/MathFork XMRef cluster). It's a large Rust-only WARNING excess vs
  Perl (e.g. 0704.3530 Rust 152 vs Perl 9 warnings) — NOT parity. The prime
  candidate for the deferred content-MathML dedicated session; do NOT pick at it
  piecemeal (user directive). **FULLY DIAGNOSED + DE-RISKED 2026-06-26** (branch
  `class-b-xmref`, research-only, no code): same-host confirmed (0803.3810 Rust 51
  vs Perl 0), exact 6-dangler witness `2311.01600` (now `/data/arxiv/2311/`),
  Perl's target tree captured, a ~15s repro, and ALL peripheral fixes (clone/move/
  `.mf`/combos) empirically RULED OUT — the sole fix is the core post-parse
  preserving the structural XMArg ids (it rebuilds a fresh result tree → fresh
  per-row `{group}X.m1.*` ids, stranding the build-time `{group}.m1.*` refs). The
  re-id is in a distributed parse/install path (the `parser.rs:1354` reinstall is
  NOT it). **PIN SHARPENED 2026-06-26 (notes 2026-06-26i/j) — full end-to-end
  runtime trace; exact unrecord site identified by backtrace.** The danglers are
  the `\Pr` (physics-pkg `I_dual`) CONTENT-arm arg refs; the arg material is still
  present (ref merely dangles → any prune/drop is content loss, RULED OUT as a
  cheat). The arg XMArg (`_xmkey="1"`, `xml:id`) is **swallowed by the
  `parse_single` reparse of its ancestor presentation XMWrap** (`unrecord_node_ids`
  ← `parser.rs:1501`), NOT parse_rec'd standalone — so the working `parse_rec`
  id-transfer (`:1136-1196`, which heals the sibling dual args keys 2,3,5,6,7,8)
  never applies. RULED OUT (all empirically): prune/drop, `XProps` xml:id capture
  (dual not ingested via `From<&Node>`), `_xmkey` re-resolution + remap (parser
  REGENERATES keys; `XM::Arg` drops the build key). LANDMINE: the reparse
  orphan-detection (`:1502-1528`) is dead-code via the `@xml:id` namespace footgun;
  naively fixing it ACTIVATES a content-losing `__LOSTNODE__` drop. Two viable fix
  designs (key-carrying `XM::Arg` + re-point handler; OR cross-recursion old↔new
  `_xmkey` snapshot) with failure modes in the design doc. **DEFINITIVE ROOT
  (2026-06-26k, proven vs Perl source):** the ASF-vs-RecDescent node-identity
  divergence — Perl `parse_rec` returns an array-tree EMBEDDING the real parsed
  child nodes, so `appendTree` preserves their `xml:id`; Rust's ASF `into_xmath`
  REBUILDS fresh nodes (XM::Apply), so a re-materialized (non-`XM::Lexeme`)
  referenced target loses its id and the content XMRef strands. Faithful fix =
  identity-preserving `into_xmath` for non-leaf referenced nodes (reuse the input
  DOM node, like the leaf `XM::Lexeme` arm); LOSTNODES re-point is the pragmatic
  alternative. **TRIGGER ISOLATED (2026-06-26l):** the dangler is a downstream
  symptom of a CONTEXT-DEPENDENT **parse FAILURE** of the `\Pr` argument
  (`s_A,s_B|Ω_{len=k}` → `parse_single` returns `None`), so the `parse_rec` id-transfer
  (which heals the args that DO parse) never runs and the ancestor reparse strands the
  ref. Confirmed: the SAME arg parses standalone (0 danglers) — only the paper's
  preamble makes it fail in-context. Two fix axes (both dedicated-session): (A)
  parse-coverage (make the in-context arg parse; relates to the open VERTBAR/comma-list
  asides); (B) failure-robust id preservation via reused-leaf correspondence
  (`record_replacement(oldXMArgId, newTopId)` re-point, content-preserving). Precise
  repro + ruled-out approaches in `../archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md`
  (2026-06-26a–o). The dedicated session = fix axis A or B + full math-fixture/corpus
  validation. **PARTIAL FIX LANDED (2026-06-26o, `class-b-xmref`):** an
  operand-protection guard in `prune_dangling_split_xmrefs` stops the broad `^S\d+`
  sweep from DROPPING `\Pr` content-arm arg refs (which emitted a malformed
  `apply(probability)` = silent content loss for section-numbered aligned `\Pr`);
  it now PRESERVES the arg (dangling, closer to Perl). 1469/0, clippy clean, does
  NOT re-flood wp3, regression test `cluster_xmref_pr_arg_not_dropped`. Does NOT
  make refs resolve — that is still the dedicated session (the leaf-LCA re-point,
  design B, works mechanically but collapses the dual; the faithful fix needs a
  CONTENT-branch arg copy, Perl's `.mf` scheme, via `rearrange_lone_ams_aligned`).
  **ROOT CAUSE + EXACT FIX FOUND (2026-06-26p) — AXIS A now recommended.** Bisected:
  only `\Pr(a,b|c)` (comma-list-LHS conditional) dangles; `\Pr(x)/\Pr(a|b)/\Pr(a,b)`
  resolve. The grammar's lone VERTBAR-modifier rule is `statement vertbar statements`
  (single LHS, `builder.rs:447`), so `a,b|c` doesn't parse → arg fails → ref strands.
  ONE-LINE fix `statements vertbar statements` TESTED: standalone `a,b|c` parses
  (fixes the open VERTBAR aside), witness → 0 danglers, refs **RESOLVE**, dual
  PRESERVED (faithful, = Perl's path). BUT regresses abs-value (`a|a|` →
  `conditional@(a,a)` not `a*|a|`; abs-value-vs-conditional ambiguity defeats
  `prefer_fewer_conditionals`). Reverted. Targeted fix = a `comma_statements`
  nonterminal (≥1 comma, not subsumed by `statements`) so the rule fires only on
  genuine lists, OR a pruning tweak — dedicated math-parser session. Axis A produces
  the genuinely-correct tree; preferred over the deep rearrange materialization.
  **Residual (re-verified 2026-09-27; record `../archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md`):** keyless
  `Missing idref` on `0803.3810` (51, cortex 2026-08-25 — not the distribute-extend root) and `0707.1339` (2;
  `\[{}^{++}_{bkg}\]` → 2 bare `<XMRef/>`, Perl 0). Fenced `P(a,b|c)` diverges (Rust `conditional@(open-interval(a,b),c)`,
  Perl `open-interval(a,conditional(b,c))`). No longer warning (0 dangling-ref lines, cortex 2026-08-25): `2207.08945`,
  `2306.04445`, `2307.02913`; `2311.01600` S7.E46 is a deep mis-parse (`XMWrap rule="Anything,"`, archived §3b), not a ref gap.
  Deep half: rearrange clones + no `.mf` suffix (amsmath_sty.rs:2052-2067); broad sweep (document.rs:5080) deletable once refs resolve.
- **expl3 `\ExplSyntaxOff` catcode restore (latent, no live witness)** — xparse_sty.rs:22-23, expl3_sty.rs:242-243,
  l3keys2e_sty.rs:12-13, mhsetup_sty.rs:33-34 hardcode a global `:`→OTHER/`_`→SUB after their raw loads — wrong when the
  caller is itself expl3 (spath3 via `\usetikzlibrary{knots}`: 0 `unexpected:_` today). Real fix = complete
  `\ExplSyntaxOff` restore + complete expl3-code.tex codepoint load (L33074-33245 dangles a `\group_begin:`; NODUMP masks it
  via `IgnoreDiagnosticsScope`, #651). Dead ends (each broke `glossary_test` 108→1 lines or 2203.05327 78→459): per-package
  `_`/`:` save/restore, force-LETTER, skipping the codepoint data files. Record `../archive/EXPL3_CATCODE_GAP_2026-06-08.md`.
- **xy-pic `svg:path` / curve cluster** (1501.03690) — shifted-arrows `svg:path`
  in `ltx:text`; mode-frame cascade root.

**SHARED (both engines fail — match Perl; do NOT "fix" by downgrading):**
- **1804.01117 xint raw-load** — both raw-load xint and fail (plain: both stub,
  byte-identical). The Rust stack-overflow crash is FIXED (gullet `stack_guard`,
  configurable via `latexml_core::stack_guard`). Deep xint emulation parked.
- **mode-frame auto-close cluster** (1611.04940, 2009.05630, 1702.06692,
  1702.02037) — a theorem env opened via its bare begin-command with no matching
  `\end…` leaks the mode-switch frame; Perl `Stomach.pm:343-376` errors
  identically. A graceful auto-close would *surpass* Perl (beyond-parity R&D).

---
