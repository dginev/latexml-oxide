# Open rows — detail for the SYNC_STATUS worklist

Living worklist (no date in the name): the open-row detail sections moved verbatim from `docs/SYNC_STATUS.md` on
2026-10-23 (rule 3 there: a section past ~100 lines is its own doc). Start at SYNC_STATUS "The task list" (row R); a row
here is open unless its status says otherwise; when a row closes, delete it here and note it in the month's
`docs/archive/SYNC_SESSIONS_YYYY-MM.md`.

### Corpus Triage Quick Wins
- **AMS-TeX papers read through their own amams.sty: the errors left are our emulation's** (RUST-ONLY, opened 78i r2;
  Perl never reads the style, KPE #1051; `tex` converts math9906120 clean). Since 78i (OD #825) the Annals style is
  read raw and the papers have their content (the 78i bullet's word counts); what errs is our AMS-TeX
  display emulation under the style's own machinery. math9906120: 102 Errors and Fatal:TooManyErrors from
  JohanssonArchive.tex:250 on — 43 "Use \Bbb only in math" and 43 "Script ^/_ can only appear in math mode", after
  the `\@@multline`/`\tag` errors at :250 where amams's `\everydisplay{\lookforbreak}` (amams.sty:585-590: the
  display read to its closing `$$` as a macro argument, split at `\splitmath`) meets amstex's `\multline`.
  math9806089: 13 (no longer Fatal) — 9 from amams's `\split` (lines 3979, 4444) over amstex.tex internals the AmSTeX
  pool does not have (`\ifinany@`, `\next`, `\@end@split`, two stray `&`), 4 from boxedeps.tex, which neither the
  paper nor TeX Live ships (harness). math0101270: 8 — `\scriptsize` undefined from our amsmath binding's
  `\smallmatrix` (`style=\scriptsize`, amsmath_sty.rs:560; Zagier.tex:811, plain has no `\scriptsize`) and 7
  "Missing sub/superscript argument" in expanded strings (not root-caused). math0402285: 0 (78i r2: the kernel tests
  with `\lx@ifdefined`, which amams.sty:1099's three-argument `\ifdefined` cannot reach). Fix shape: amstex.tex's
  display layer (`\multline`, `\split`, `\ifinany@`) as tex.web reads it under a document `\everydisplay`.
- **mn_thesis.cls is bound as `mn` (the prefix alternate)** (72b review finding 1): 0909.2812's mn_thesis.cls:36
  loads mnphd.cls, whose :22 `\LoadClass{report}`; pdflatex 0 errors, six chapters. The class loader's prefix fallback
  (Perl Package.pm:2700-2716, the same alternate there) picks `mn` (MNRAS) by name for both, so the thesis gets MNRAS's
  frontmatter guesses and 12 Errors for the thesis class's own macros (`\adviser`, `\graduationdate`, `\makecopyright`,
  `{dedication}`, `\doublespacing`…); its chapters come from report, which the dependency scan of the shipped classes
  loads (72b r2: no chapterless Warning). Options for the main session: a prefix alternate only where the shipped class
  declares that class (`\ProvidesClass`/`\LoadClass` of it), else OmniBus; or read such a class raw under `rawclasses`.
  Classification: SHARED with Perl.
- **jmlrbook's chapters get jmlr's article Warning** (72b review r2 finding 8): jmlrbook.cls:277-279 redefines
  `\LoadClass` so combine's inner class is jmlr, then `\jmlrbookcommands` (jmlr.cls:950-959) switches `\chapter` to
  `\bookchapter`: a jmlrbook chapter is legitimate. jmlr_cls.rs answers the class and its `\chapter` is always the
  article's `\artchapter` stand-in (OXIDIZED_DESIGN #735), so each jmlrbook document with chapters gets one false
  "Class jmlr Error: Chapters not permitted in articles" Warning; the chapters themselves convert. `\jmlrbookcommands`
  (jmlr.cls:950-956) also makes `\appendix` the book's `\bookappendix` (:936-949: `\thechapter` `\@Alph`, chapter and
  section counters reset), which letters the appendix chapters ("Appendix A"), where ours is jmlr's article
  `\artappendix` (:720-729), lettering sections within the last chapter (72b review r3 finding 5). Fix: a jmlrbook
  binding (or jmlr_cls.rs keyed on the requested class) that runs the book commands: `\chapter` the kernel's, no
  Warning, `\appendix` lettering chapters. No arXiv witness counted yet. Classification: RUST-ONLY (Perl has no jmlr
  binding).
- **A `\documentclass` in the body is not "Can be used only in preamble"** (72b review r3 finding 3, probe
  rev72b/r3/dc2): latex.ltx:18621 `\@onlypreamble\documentclass` (and :18625 for `\documentstyle`) makes a body call
  `\@notprerr`, pdflatex 1 error "LaTeX Error: Can be used only in preamble."; ours raises none (0 Errors) and, as TeX,
  loads no class (the first class's chapters kept, OXIDIZED_DESIGN #179; a second one in the preamble is latex.ltx:18618
  `\@twoclasseserror`). Perl errs here: its `\documentclass` has `beforeDigest => onlyPreamble('\documentclass')`
  (latex_constructs.pool.ltxml:75, :155-160, "The current command '\documentclass' can only appear in the preamble"),
  which sect01.rs's `\documentclass` lacks (`latex_constructs::only_preamble` exists, mod.rs). Fix: the same
  `before_digest`, a one-line port (it adds one Error to every merged-file paper with a body `\documentclass`).
  Classification: RUST-ONLY.
- **combine's `book`/`report`/`memoir` option is ignored** (72b review r2 finding 8): combine.cls:85-88 picks the
  inner class (`\c@lclass`, default article, :29), but combine_cls.rs:11 always loads article, so under
  `\documentclass[book]{combine}` `\chapter` is undefined and a chapter reads #734's stand-in with the chapterless
  Warning, where TeX has book's chapters. Fix: load the option's class (`LoadClass!` of `book`/`report`/`memoir`),
  as combine.cls does. Witness 2310.14794 (combine, article). Classification: RUST-ONLY. FIXED 77v: combine_cls.rs
  declares combine's options, passes the others to `\c@lclass` and loads it (`colclass=` too); guard
  `perfect_kernel_batch77v::combine_book_option_loads_book`.
- **A paragraph's trailing whitespace: Perl and Rust split its text into different nodes** (56jy; RED repro `tools/perfect_kernel/repros/block-model/paragraph_trim_text_node_split.tex`): both trim with `s/\s+$//` (all Unicode whitespace; TeX_Paragraph.pool.ltxml:184-196, `document.rs` `trim_node_right_whitespace`) and only the last text node. Perl appends the space after a formula with XML::LibXML `appendChild` (Document.pm:1148-1153), which never merges, and a formula's own text with `appendTextNode` (Document.pm:2123, :2133), which merges into the text before it; Rust's `add_child` (xmlAddChild) merges the space, and `replace_node_as_tree` keeps the formula's text a node of its own. `\item $\,$ ` gives Perl `<p>U+2006</p>` (its golden `t/parse/artefacts.xml`), us `<p/>`; `\item A $\,$\par` Perl `A`, us `A `. `cleanup_Math` runs as the Math element closes in both (Document.pm:1239-1248, tex_math.rs:756), so ordering is not the cause. Cosmetic; a faithful fix appends text without merging, which touches many goldens. Where the trim empties the last text node, Rust frees it and Perl keeps it empty, which Perl's `isVAttached` then counts (KNOWN_PERL_ERRORS #311).
- **Test-suite hygiene (57z)**: the logger echoes through `eprint!` (`logger.rs` `stderr_echo`), so `cargo test` captures every test's log lines with its output (a direct `std::io::stderr()` write bypassed libtest's capture and leaked all of them to the terminal); every passing test that prints `Error:`/`Fatal:` exercises an error path and pins it by count (inventory 2026-09-28: 84 of 3,634 tests; incidental fixture errors removed, loose `> 0`/`contains` checks made exact); the streaming sweeps require each swept fixture to convert error-free (the math sweep has its dispatcher; intentional-error and preload-needing fixtures are excluded); `latexml::util::test::error_count` counts every `Error:<category>:` (`missing_file`, `I/O` were missed). Found by the inventory: LANDED 57aa `expl3/tex_jobname_is_the_jobname` (the dump wrote `\tex_jobname:D`, a `\let` of `\jobname`, by value — empty; now, as Perl's `Lt`, a `\let` copy identical to its source is an alias record re-`\let` at load; copies a preload takes before the job's `\jobname` exists are re-pointed at install, `core_interface::install_jobname`: `\c_sys_jobname_str` is the job name with and without a preload; RUST-ONLY; DUMP_DESIGN "Format"); open: RED `boxes-groups/nicefrac_text_argument_is_text` (nicefrac's parts are text in `\mbox`, the binding digests them in math; PERL-ORIGIN); forest binding gaps `\@escapeifif` (forest.sty:203) and `\forest@file@copy` (:8430), used by forest-index.sty (RUST-ONLY, stub binding), and `\lst@InstallKeywords` (lstmisc.sty:618, lstdoc.sty:178; SHARED) — pinned by `perfect_kernel_batch56::forest_docinput_lstenv_writefile_gobbles_doc_percent`; the parked pTeX-format registers (`\hour`, `\jfam`, `\kanjiskip`, §D9) behind jsarticle/jarticle/otf; tests that still mutate the process env (race under `cargo test`): `117_post_2gib_handoff.rs:82` (`LATEXML_POST_MEM_PARSE_LIMIT`), `118_streaming_split_parity.rs:142-216` (`LATEXML_POST_STREAM_SPLIT`/`_THRESHOLD`), `identity.rs:113` (`SOURCE_DATE_EPOCH`) — migrate to thread-local overrides as `datatool_sty`/`pgfkeys_code_tex::set_native_override`; RED `loader/package_options_keep_protected_macros` (a robust or e-TeX `\protected` macro in a package option is expanded on the option path: pdflatex stores `k=\protect \lxr`, `j=\lxp`; Rust `k=\protect \protectR`, `j=P`; the chinesechess guard `package_options_are_stored_by_protected_xdef` no longer discriminates).
- **simplebnf-doc warns `unexpected:\fatslash … should only appear in math mode`** (sweep #130, 0 → 1; new since sweep #129): stmaryrd's `\fatslash` (loaded `\AtBeginDocument` with `[only,fatslash]`) inside the manual's tcolorbox `example` re-typesetting (`lx-example-1.tmp`); a minimal `bnf` + stmaryrd probe is clean in both builds and Perl, so the trigger is the example's re-read. Likely 57n's requireMath for every DefMath constructor meeting a text-mode re-read; confirm against Perl on the manual before fixing.
- **An index/glossary entry is digested at its mark** — the `&` case LANDED 59k (a literal `&`; KPE #423, DIVERGENCES #411; robustsample 2 → 0; `index/glossary_ampersand_robustglossary` GREEN). Open (ARCHITECTURE_THEMES §4a): TeX only writes the entry and re-reads it at `\printindex`; a phrase inspected after `do_expand_partially` (mod.rs) has lost `\begin`/`\(`, so arrays in index entries stay unhandled.
- **biblatex `editortype` is not the editor's role** (56kc review; RED repro `tools/perfect_kernel/repros/index-bib/biblatex_editortype_role.tex`): every editor prints "(Ed.)" where biber prints "vocalist Billie Holiday" / "Kilo, Karl, comp." (biblatex.def:2875-2892 `editorstrg`). Giving the role in the BibTeX reader (tried in 56kc) broke the author-year label of author-less entries ("(Hitchcock, 2000)" → "(52)", cms-dates-sample; the fallbacks at make_bibliography.rs ~1076/1212/1354/3640 read only `@role='editor'`), changed `.bst` bibliographies, and exploded an undecoded (ctex) `editortype` byte string. Shape: in the biblatex binding, keep the editor for label/sort/head, carry the type separately, from the decoded field value.
- **A template with no column raises "Extra alignment tab" on every row** (56jz root-causer; SHARED with Perl, Alignment.pm:136-145/240): `\begin{tabular}{}` (or `{|}`) gives an error per row start even without `&`; TeX's preamble always has a column (tex.web:15367-15375, "Missing # inserted" :15468), array adds one for an empty preamble with "Empty preamble: `l' used" (array.sty:332, 412). Shape: in `read_alignment_template`, no columns and no repeated columns → one `l` column plus that error. Witnesses platex-tools/plextarray, plextcolortbl (plext's `\begin{tabular}<t>{…}` direction argument, pTeX family, parked).
- **Measured box sizes, K18 step 2** (step 1 landed in 56kj; repro `tools/perfect_kernel/repros/boxes-groups/box_dimensions_measured.tex` GREEN): `\raisebox`'s raise measures the box since 61v, with `yoffset` rendered as `\raise` (KPE #466; repro `boxes-groups/raisebox_raise_measures_the_box.tex` GREEN). A `\makebox` in script math measures its text at the script size (RED repro `boxes-groups/makebox_in_script_math_text_size.tex`, 2605.18608). `\resizebox{\width}{!}{…}` is `xscale="0"` and `\resizebox*` behaves as `\resizebox`: `\Gscale@@box`'s `GraphixDimension` sizes are not yet read with the box set, as 56kl's `TempboxaDimension` are (4 papers). `\includegraphics[height=1em]` measures 10.1178pt (pdflatex 10.00002pt): its size goes through whole pixels at 100 DPI (RED repro `graphics-tikz/includegraphics_size_not_pixel_rounded.tex`). An empty `\raisebox{d}[]{x}` reads 0pt with Missing number where latex.ltx treats it as not given (0 uses; RED repro `boxes-groups/raisebox_empty_height_is_not_given.tex`). `\resizebox{1em}{!}{x}` measures 10.00002pt, Perl's, where pdflatex gives 10.00081pt through graphics.sty's `\Gscale@div`. makecell (`makecell_sty.rs:192-193`), diagbox (`diagbox_sty.rs:288-289`) and rotate.sty's `\rotate[u|f]` (`rotate_sty.rs:43-45`, Perl rotate.sty.ltxml:44-46 stores Dimensions) still store string sizes, which `compute_size_and_cache`'s complete-size bypass (56kq) cannot read, so the box is measured and reports its unrotated content (`fobj_get_size` and `get_width`/`get_height`/`get_depth` read such a String as absent, so the measured size stands, since DTL1b; repro `graphics-tikz/node_string_declared_size_falls_to_measured.tex` GREEN); rotating.sty shares `rotated_properties` and is typed. Still unported from Perl's `computeSizeStore` (Box.pm:266-297): a partly specified size keeping its given parts over the computed ones, and `isEmpty` (`docs/archive/UPSTREAM_SYNC_2767_to_2833_2026-06-26.md` U2/S5). `set_width`/`set_height`/`set_depth` (`latexml_core/src/lib.rs`) write only the declared value, where Perl's `setWidth` etc. (Box.pm:211-230) also update the computed copy, and `fobj_get_size` (`tex_box.rs`) never computes a missing size (Perl `$whatsit->getSize`, TeX_Box.pool.ltxml:410); since DTL1a it reads the declared size before a stored computed one, so a `\ht` assigned after a size was computed sizes the foreignObject (repro `graphics-tikz/node_box_declared_size_over_measured.tex` GREEN). A node without `text width` is still sized by the box inside its text box, as in Perl (RED repro `graphics-tikz/node_inner_box_sizes_foreignobject_red.tex`). Needs a ruling: `\ ` is 0.5em wide (Perl's constant, TeX_Character.pool.ltxml:28-30) where TeX uses the font's interword space (`\spaceskip` if nonzero, tex.web §1041-1044): a node with a control space is 0.167em per `\ ` wider than pdflatex. Also open: a detector for a String-valued size key in `compute_size_and_cache`, and an audit of box constructors without a sizer (79 `sizer =>` sites against 945 `DefConstructor!`). See `docs/perfect_kernel/KERNEL_CAPABILITIES.md` K18.
- **babel-french high punctuation** (residual of Gemini round 13, KPE #383): a space inside a closed group (`{\bfseries gras }?`) stays; a negative skip is removed where TeX removes only one above 1sp.
- **K13 stage-2 findings: open residuals** (57h audit, `tools/perfect_kernel/binding_conformance.sh`; the landed rounds
  57i-57y, 57ad, 57ah, 57aj and Gemini round 13 are verbatim in `perfect_kernel/archive/LEDGER_PHASE57_58_2026-10-02.md`;
  verify each against the real `.sty` before fixing). K13 stage 3 (environments' `\endX`, classes, the allowlist) not started.
  - *setspace/titlesec*: RED `block-model/setspace_display_math_in_doublespace`; titlesec — an alignment switch in the
    before-code aligns an inner `<text>` (#344), a `leftmargin` after-code ends the title where TeX starts the next
    paragraph with it, `explicit` as a global class option unseen, `uppercase` (`\ttl@case`) and the easy-setup options
    (`rm sf tt md bf up it sl sc`, sizes, alignment; manual §2.1) unread, a `page=odd` format is not tried first
    (`\ttl@trylist`, :1462-1471: a later plain or numberless format replaces it, it leaves an earlier numberless one), a titlesec format does not reach `\appendix` sections, under `explicit` a
    `\titleformat*` after a format naming `#1` does not change the font (pdflatex errs on it; OD #785), the ambient
    `@tempswa` a non-`true`/`false` `numberless` value keeps is taken as false, a value braced with a space outside the
    braces keeps its inner spaces in keyval (`page= { odd }`, LONG_TAIL TITLESECSPBRACE), keyval's "No value specified" and
    undefined-key Errors (`name=\section,page`) are not raised, the
    `\tableofcontents` and `thebibliography` titles do not take the `\section*` format;
    `sectioning-frontmatter/unnumbered_section_takes_the_title_font` GREEN 78a (`\@@unnumbered@section` applies
    `\lx@format@title@font@@`, Perl latex_constructs.pool.ltxml:666-670, and titlesec's format without the label,
    `\lx@format@title@numberless@@`, OXIDIZED_DESIGN_DIVERGENCES #785, so tufte's `\begin{fullwidth}` format closes).
  - *floats/captions*: RED `captions-floats/par_breaks_a_panel_row`; GREEN 78o
    `captions-floats/continuedfloat_minipage_subcaption_continues_the_letters` (`\subcaption` pre-steps the float's
    counter as `\caption@subtypehook` does, caption.sty:642; OD #853); under subfig a third continued part keeps the first continuation's sub-float id suffix (`S0.F1a.sf4`
    under `S0.F1b`); `[caption=false]{subfig}` still gets `\caption@ContinuedFloat`'s check; caption's
    `continuedfloat`/`continued<type>` option sets (caption.sty:526-528) unapplied; longtable ignores `\LTcaptype`; floatfig/JHEP
    `floatingfigure`/`floatingtable` and elsart `algorithm` typed without a source; RED `captions-floats/subref_prints_the_letter`;
    `subfloat_sty.rs:29-30` `\fnum@sub…` = `(\thesub…)` gives "((a))" under `labelformat=simple|empty` (2605.01267,
    2605.10017, 2605.05371; subfig's no longer double-wraps, verified on int40c in 78a: `<caption><tag close=" ">(a)</tag>`,
    refnum `1a`; guard `perfect_kernel_gemini` "((a))"); jfm.cls/interact.cls `\doi` setters (KPE #326); the XSLT DOI-pubnote predicate (DIVERGENCES #345) has no
    HTML guard; `\rotcaption*`/`\rotcaptionof` undefined, `\controtcaption` unnumbered (57l); a `\rule{\linewidth}` panel's
    `width="100%"` is unmeasured by the panel rows (57by, 2605.18774; KPE #389).
  - *loader/kernel*: neither the loader nor `\@ifpackageloaded` honours a `\ver@<pkg>.sty` mark (2605.20200; memoir
    `\EmulatedPackage`; honouring it broke 2605.08402's `\listoffigures*` on the 57bu A/B; the loader half retried in
    66m, KPE #668, awaits a ruling); Rust's `\@addtoreset` omits
    Perl's `defCounterID … unless \the<ctr>@ID` (latex_constructs.pool.ltxml:3044; 57ac).
  - *bibliography* (77v): natbib's `\bibpostamble` is typeset where natbib does (in the last entry, before
    `\endlist`: pdflatex "A. Author, Title. Post text.", 64y); KOMA's `\setbibpreamble` without natbib FIXED 77v
    (koma_script.rs, guard `perfect_kernel_batch77v::koma_setbibpreamble_is_printed`); apacite's citation layer is
    apacite's since int17 (`\cite` parenthetical, `\citeA` textual) — open: its first citation lists every author
    ("Author, Brown, & Cole, 2001"; ours "Author et al.") and `\citeyear` prints "(2001)" (ours "2001").
  - *anchors and hooks*: RED `block-model/hyperdef_starts_the_paragraph`, RED
    `block-model/hypertarget_heading_a_paragraph_keeps_the_space` (both shared); math in a new anchor takes ids chained from
    the anchor's (`m.m1`); RED `macro-state/afterendpreamble_code_is_followed_by_ignorespaces` (RUST-ONLY);
    `macro-state/atbegindocument_in_the_body_runs_now` GREEN (`\document` fires its hooks with `\hook_use_once:n`; 57r's
    `\AfterEndPreamble` flag still to drop).
  - *layout and lists*: RED `boxes-groups/rotatebox_starts_the_paragraph` (shared); RED `fonts-nfss/ulem_custom_mark_is_rendered`
    (41 of 30,079 2605 papers; the class mapping is a design call); RED `block-model/noindent_paragraph_in_a_minipage_takes_its_id`
    (same defect as 58g's RED `noindent_paragraph_in_minipage_numbers_inside` — merge the two); ~~RED
    `fonts-nfss/textcircled_of_a_box_circles_its_text`~~ GREEN since 78l (KPE #361); `list-structure/enumitem_ref_clears_the_parent_prefix`
    (enumitem.sty:551-556) GREEN since 77u (verified on int40c in 78a: "(a).i"); RED `list-structure/endtrivlist_after_a_heading_starts_a_paragraph` (61p review; OD #435
    residual); RED `string-mouth/verbatim_sty_starred_shows_visible_spaces` (verbatim.sty's `{verbatim*}` without its
    visible-space setup; SHARED); level-only `\setlist[1]` (re-verify after 57u's KPE #354); `\optc[x]` in a message prints `\optc [x]` (KPE #381
    residual). Settled dead end: a separate counter family for kernel lists fixes the label but changes Perl's ids.
  - *57ah residuals*: svn-multi's keywords are pdflatex's pass-2 `.aux` values; savetrees does not load titlesec/geometry for
    `sections`/`margins`; `\MakeUppercase{\authors}` leaves the kernel `\and`'s " and " lowercase; varioref has no
    per-language range words; RED `sectioning-frontmatter/amsart_uppercasenonmath_textcase_keeps_the_title` (textcase
    `\altucnm`, SHARED); RED `macro-state/kernel_Ref_is_a_capitalised_reference`.
  - *math (PARKED 2026-10-02; verbatim in the archive)*: `math-parse/left_delimiter_outside_the_map` GREEN since 65d
    (golden `tests/parse/left_right_delimiters`), RED `math-parse/differential_needs_its_integrand`, RED
    `math-parse/lxdeclare_matches_a_font_styled_symbol`; the 57ag route-dependence and grammar residuals (2605.11385 S2.E18,
    2605.02221, 2605.30618, `x_1,x_2,x_3\in X`, `\otimes_k E:=F`, `[n]\setminus\cup_k C_k` 71 formulas/12 papers,
    `<r_i>_n^*`, `x^{\prime,}`, `x_{a,\qquad}`, `f(x)+\phantom{g(x)}+h(x)`, `gathered` `vattach`, `ams/mathtools`
    S10.Ex76's `\qquad`, `\sum_k\beta\log\varepsilon_k`, `\max_i\max_j a_{ij}`, `\operatorname*{argmin}_z`); 57ae's
    `\DeclareMathOperator{\Tr}{Tr}` lacks Perl's `name="Tr"`.
  - Kept as is: MnSymbol/fdsymbol `\not` (2605.05506; `\mathrel` wrapping is a dead end: ≠ → `not@(=)`), fontawesome
    `\faicon`, the superset bindings (nameref `\Nameref`, subfigure `\subref` `*`, lineno `\linerefp`); walker limits
    (subfig `\DeclareSubrefFormat`, apacite `\BCAY`, soul `\caps`, eufrak `\mathfrak`).
- **A block box at a paragraph start splits the paragraph** (56kb review; SHARED): `\rule`, `tabular` first in a paragraph (latex.ltx 16361, 16560 start with `\leavevmode`) come out as separate blocks, and the text after them ("et B.") in a paragraph of its own. `\parbox` (16250) fixed in 57d and `minipage` (16306) in 57f (KNOWN_PERL_ERRORS #309, DIVERGENCES #338).
- **Cells at `@{..}`: padding classes** (56jy review; RED repro `tools/perfect_kernel/repros/alignment/column_rule_edge_padding.tex`): `c@{\,}c` marks no `ltx_nopad_l` on the right cell where Perl does; the `@{..}` material itself is dropped (shared with Perl). The arydshln `:` half (a right-aligned first `c` cell keeping the rule's U+2002 U+200A gap) is fixed by ARYDSHLN: the rule is an empty `\lx@adl@vdashrule`.
- **Scanner-status residuals** (batch 56jg, DIVERGENCES #310): commands Rust implements as primitives/constructors (`\setcounter`, `\lstnewenvironment`, `\newtcbinputlisting`) need a primitive-level abort for TeX's matching recovery; `skipping` is not modelled.
- **A file end in a `GeneralText`/`XGeneralText` brace hunt is not an error** (batch 56jj residual, DIVERGENCES #313): `\uppercase`/`\lowercase`/`\detokenize`/`\message`/`\errmessage`/`\mark`/`\marks`/`\special` as a file's last token — pdflatex 2 errors ("File ended while scanning text of \uppercase", "Missing { inserted") and "A abc B", Rust and Perl 0 and "A ABC B". Order: stop setting `matching` around expandable primitives' typed parameters (`Expandable::read_call_arguments`, `definition/expandable.rs:325-340`; `\csname`, `\number`, `\readline`), then let `read_x_token` call `recover_at_file_end` at non-normal status; the brace hunt (`skip_filler`) also runs at the caller's status and skips no `\protected` expansion, where `read_tokens_value` hunts with protected expansion — one hunt for both. Red repro `tools/perfect_kernel/repros/expansion-primitives/uppercase_brace_hunt_file_end.tex`.
- **A braced typed argument's rest: the residuals** (batch 56jr resolved the silent loss, OXIDIZED_DESIGN_DIVERGENCES #317 / KNOWN_PERL_ERRORS #275: the rest re-enters the input after the command, assignments scan by the register's type, calc — loaded in most arXiv papers — evaluates a braced length whole; an undefined control sequence the scan met is discarded, as TeX does, and a rest met between alignment rows is dropped with a warning: the review regressions 2605.25073, 2605.08378, 2605.27476, 2605.25272 are fixed; batch 56ju fixed the TL-manual A/B regressions, each a binding that read less than TeX — multido's Number variable, nicematrix `X[<keys>]`, tabularray `\NewColumnType` and rule options, pstricks angles read whole, `\resizebox` lengths through calc, calc loaded by the pdfcomment/diagbox/animate/savetrees/breqn/jmlr bindings as by their packages, `\DeclareTextAccent`'s stored slot). Open: `\width`/`\height`/`\depth`/`\totalheight` are `0pt` inside `\resizebox` (sect12.rs:184-187, shared with Perl; perfectcut's delimiters get `xscale="0"`); tabularray's `cmd=` key is unapplied; a box or space command's tail comes one step late — `A\hspace{1em\foo}B` gives "A xB" with a warning (pdflatex "Ax B"), inside a `minipage`/`tabular*` body for those; `\vspace` is Perl's `\vskip #2\relax` (latex.ltx:9362-9372 sets `\sp@ce@skip` first); a keyval value's rest (`Parameter::reparse`, keyvals.rs) is still dropped; a column type's rest (`p{3cm\foo}`) is dropped with a warning where TeX typesets it in each cell (2605.19386 `;{1pt/1pt}` under the arydshln stub); a `DigestedBody` constructor's (`\@@tabularx`) comes after the whole body; `\lx@@genfrac`'s `after_digest` (amsmath_sty.rs) reads its numerator after a re-inserted rest. Repros `tools/perfect_kernel/repros/expansion-primitives/braced_*`, guards `braced_quantity_tail::*`.
- **`\ifx` ignores `\protected`/`\long`/`\outer`** (W17 final review, pre-existing; shared with Perl `Core/Definition/Expandable.pm:116-120`): `latexml_core/src/definition/expandable.rs:107-110` `PartialEq` compares only parameters and expansion, where tex.web §507 also compares the command code and eTeX's `protected_token`. `\def\a{x}\protected\def\b{x}\long\def\c{x}` + `\ifx\a\b`, `\ifx\a\c`: pdflatex "FF", Rust and Perl "TT". RED repro `tools/perfect_kernel/repros/macro-state/ifx_ignores_macro_prefixes.tex`. The fix has to keep `x_equals` callers that compare binding copies (`\bibitem`/`\restoring@bibitem`, `\document`/`\lx@orig@document`) equal.
- **`\shipout`/`\setbox` residuals** (batch 56jk, DIVERGENCES #314): `read_box_operand` invokes a non-box operand (`\shipout A` typesets "A", `\shipout\hrule` a rule) where TeX §1084 reports "A <box> was supposed to be here" and backs the token up; a shipped `\hbox` in horizontal mode runs into the surrounding text (emit it as its own unit, as a `\vbox` yields an inline-block); `box_prefix_tokens` (`tex_box.rs`) reads `\everyhbox` before the `\afterassignment` token, where TeX reads the after-token first (§1083 then §1269 back_input; TeXbook p.279) — Perl the same (TeX_Box.pool.ltxml:170-174), a KNOWN_PERL_ERRORS candidate once a pdflatex probe pins it; `repros.sh:63` parses `% status: RED (…) -> GREEN (…)` as RED (98 repros use that form), so their regression check is off.
- **doc.sty's code-line index and the index-list residuals** (batch 56js, DIVERGENCES #318): a dtx manual's index lists only its `\index`-level (usage) entries — doc.sty's `\codeline@wrindex` (doc.sty:855-862), hypdoc's `\HD@codeline@wrindex` (hypdoc.sty:332-343) and l3doc's `\__codedoc_index_page_hc:nn`/`_codeline_hc:nn` (l3doc.cls:1899-1914) write `\indexentry{…}{…}` to `\@indexfile` themselves, which is allocated but never opened, so the text goes to the log (source2e: 44,246 `\indexentry` lines). A `\write` to an index stream could become an `ltx:indexmark` read by the same makeindex reader. Also open: imakeidx documents get no index at all (imakeidx.sty:147-156 redefines `\index` to write the file itself; e.g. assoccnt_doc, atableau); robustglossary's `&`-column `\glossary` entries raise `Stray alignment "&"` at the mark (robustindex/robustsample, 2 errors; pdflatex prints them through its own `\glossaryentry` table; RED repro `tools/perfect_kernel/repros/index/glossary_ampersand_robustglossary.tex`); xindy styles' separators are read as text (makeglos.xdy `:`); `\@SpecialIndexHelper@` keys of control symbols stay garbled (amsldoc `\cn{\\}`). The re-read of the written entry (a `\` plus letters make a control word when `\printindex` inputs the `.ind`) is modelled only for `\string\verb`: amsldoc.cls:99-103's `\string\texttt{#2}` prints `“texttt…` — RED repro `tools/perfect_kernel/repros/index/index_string_command_amsldoc.tex`; one re-read step after the entry's expansion (skipping the absorbed `\@internal@text@verb` arguments) would also fix doc.sty's `\LeftBraceIndex`/`\RightBraceIndex` displays. `\verb*` in an entry shows no visible spaces; under hypdoc the encap style is `hdpindex`/`hdclindex` rather than doc's `usage`/`main`. A list-of-figures entry loses the space after its number (`1Cap`; Perl and pdflatex `1 Cap`): Scan stores `caption`/`toccaption` as text (scan.rs `captioned_handler`), which drops the tag's `close`; storing the `cleanNode` copy as a node, as Perl does, would keep it (repro `index/indexmark_cleaned_from_titles_captions.tex`).
- **FIXED int27 (silent-loss #20) — a `\gls`/`\glsadd` inside display math lists nothing** (batch 56jt residual, DIVERGENCES #320; the location-only reference now goes in an `ltx:text` of the `ltx:equation`, after the formula): the location-only `ltx:glossaryref` of a formula goes to the nearest enclosing level that admits it, after the formula; inline math has its `p`, but `ltx:equation` admits no inline element, so an entry named only in display math (`\begin{equation} \gls{E}=mc^2 \end{equation}`) is missing from the list. `\aftergroup` carries tokens past `$…$`/`\[…\]` (probed), but not safely out of an alignment cell.
- **Fixture exception to the 0-warning rule** (batch 56jt): `stream_a_recall::a_citation_of_another_lists_item_is_missing_here` asserts its one warning, "Missing bibkeys: supp" — the faithful diagnostic (Perl MakeBibliography.pm:342-343; bibtex warns "I didn't find a database entry"), since the key it guards is cited and absent from that bibliography's files by construction.
- **biblatex refsections share one citation list** (batch 56jt residual, KNOWN_PERL_ERRORS #277): each bibliography now reads its own `@files`, but every `\printbibliography` fallback lists every cited key its files hold and warns "Missing bibkeys" for the rest, where biber lists and checks only its refsection's citations (RED repro `index-bib/biblatex_refsections_share_citations.tex`: 2 warnings, Globalentry in the first list); `\printbibliography[section=N]` after the refsections reads the pooled resources (biblatex-apa6-test).
- **babel language tags are lost under the `luatex` profile** (batch 56ji residual): babel loads `luababel.def`, so `xml:lang` is not set; `babel_support_sty.rs:243-254` also forces LGR for Greek (latent). Red repro `tools/perfect_kernel/repros/babel-lang/luababel_language_tag_luatex.tex`.
- **Rust `replace_tree`/`replace_tree_detach` keep the replaced node's box in its parent** (W12 residual, document.rs): Perl's `replaceTree` (Document.pm:2079-2091) runs `removeNode` on the attached old node, so its box leaves the parent's (and each auto-opened ancestor's) box before `appendTree` adds the copy's; Rust's copy-then-detach adds the copy's box without removing the old one. Callers: the math parser (`replace_tree_deferred`), the `svg:foreignObject` cleanup (tex_box.rs). Only `cleanup_math` has Perl's `replaceTree` boxes (`Document::replace_node_as_tree`).
- **A text-only `svg:foreignObject` is not renamed to `svg:text`** (W12 review probe t5, pre-W12): Perl's foreignObject `afterClose` renames it (TeX_Box.pool.ltxml:386-389); the Rust port (tex_box.rs, its comment says it does) has no such branch. A tikz `\node[draw,align=center]{A\\BB}` gives Perl two `<svg:text>` lines, Rust a 10.38×9.46 and a 19.6×9.46 foreignObject, and its cells lack Perl's `ltx_nopad_l` class; `$\phantom{H}$` in a node gives Rust a foreignObject holding nullfont spaces.
- **The foreignObject width override is stale** (W12 review, `latexml_engine/src/tex_box.rs:885-918`): an auto-opened `svg:foreignObject` wrapping a width-bearing `ltx:inline-block` takes that block's `width` attribute in place of its box's width, on the premise "appendNodeBox creates Lists that sum widths incorrectly", which W12 retired (DIVERGENCES #319). It makes `\node[draw]{\fbox{\parbox{2cm}{Hello world}}}` 78.73 px wide (Perl 88.15). Retire it in its own A/B batch.
- **`\node{x $\text{ab}$ y}` is 37.08 px wide, Perl 49.63** (W12 review probe t1, pre-W12): Perl measures an undefined `\text` (no amsmath) as its literal name inside the Math.
- **The pgf shading node `\node{YAY!\pgfuseshading{msh2}}` is 227.16 px wide, Perl 230.62** (unit_tests_by_silviu): Perl keeps a space before the shading picture that pdflatex does not set (`\wd` of `\hbox{YAY!\pgfuseshading{msh2}}` = 123.99pt = "YAY!" 23.61pt + shading 100.38pt); the ~1.7pt Rust still lacks is the Y–A kerns across separate text boxes.
- **Figure panels under `geometry` are measured at the class `\textwidth` but arranged at `\Gm@tw`** (pre-existing; `latex_constructs/mod.rs` `after_float` floatwidth override, OXIDIZED_DESIGN #99): in 2605.03152 (`[margin=1in]{geometry}`, S3.F2) the `0.41\textwidth` subfigures are 141.5pt wide (0.41 × 345pt) against a 469.8pt row. The W12 fixup's panel-row change (KNOWN_PERL_ERRORS #274) turned its rows from 2 | 2 (56jk, pdflatex's layout, reached through Perl's row-width carry-over) into 3 | 1; pdflatex (0.41 × 469.75pt) sets two per row, separated by the source's blank line, which the rows ignore (Perl alike). FIXED (78x, OD #885: the panels' stated widths are taken at the geometry's width too; 2605.03152 S3.F2 2 | 2; guard `perfect_kernel_batch78x::geometry_text_width_sets_the_panel_rows`).
- **A merged number's box is wider than its glyphs** (W12 fixup review, pre-existing): the math ligature's composite box is a math-mode `List` of the merged tokens, which adds ~3mu. `\node{$2.414$}` is a 33.82 px foreignObject (Perl 31.52; pdflatex 22.78pt), `x \put(0,0){$2.414$} y` a 45.74 px picture (Perl 43.43).
- **A declared UTF-8 character is case-changed through its LICR** (batch 56jw residual): pdfTeX's `\MakeUppercase{ά}` keeps the character (its lead octet is `\protected`, utf8.def:180), maps the code point to U+0386 and typesets that LICR, "΄Α"; the case changer expands `ά`'s LICR `\ensuregreek{\acctonos\textalpha}` (lgrenc.dfu:125) and textalpha drops the tonos of `\acctonos`, "Α" (repro `unicode-catcodes/case_change_text_command_escape.tex`). Keeping the declared character and casing its code point (tried in 56jw) gives "΄Α" but loses the accent drop of the Greek locale, which l3text does on code points (`\__text_change_case_upper_el:nnnnn`, expl3-code.tex:37019-): char-list's babel-greek `\TestUppercase` lines lost 20 words (recall 74.9 → 71.6 %). Both belong together: the code-point path with the `el` rules and `\DeclareUppercaseMapping` (a no-op in sect08.rs).
- **Binding closures that assign as they expand: the unflagged rows** (batch 56jw audit, KNOWN_PERL_ERRORS #286): a number scan still runs `\IfFileExists`/`\InputIfFileExists` (sect13.rs, robust in latex.ltx:9667/9710), `\AtEndOfPackage` (sect05.rs), `\ProvidesPackage`/`\ProvidesFile`, `\@startsection` (sect04.rs), the `\e@alloc` allocators, amsthm `\swapnumbers`, paralist `\setdefaultenum`/`\setdefaultitem`, xkeyval `\setrmkeys`/`\key@ifundefined`/`\disable@keys`/`\DeclareOptionX*`, multido `\fpAdd`/`\fpSub`, contrib biblatex `\DeclareCiteCommand`/`\DeclareMultiCiteCommand` and chemnum `\resetcmpd` (tabularray's `\lx@tblr@env`/`\lx@tblr@portrait` set the after-table state and raise the unknown-type/theme errors while expanding — internal, called only from the environment), whose originals reach an unexpandable token before they act. None has a corpus witness; each wants its repro before `peeks_by_futurelet`. ntheorem's `\theoremheaderfont` and siblings are macros where ntheorem.sty:628-634 declares token registers.
- **A constructor template's `?#N` holds for "0"** (W12 review; `latexml_codegen/src/constructable.rs:301-310` `emit_bool`): Perl's conditional is the argument's string (Constructor/Compiler.pm:166), false for "0" and "". `\qbezier`/`\bezier` work around it (DIVERGENCES #316); the generic fix changes many goldens (its own batch).

- **Residuals of batches 57cn–59l** (rc132 schema roots, then the scoreboard batches; LANDED prose verbatim in
  `perfect_kernel/archive/LEDGER_PHASE57_58_2026-10-02.md`, one row per 59 batch in `perfect_kernel/LEDGER.md`). Open:
  - *hyperref anchors* (57cn.1, 57cp, 58i): `\hyper@anchor`/`\hyper@anchorstart`/`\hyper@anchorend` still gobblers
    (hyperref_sty.rs:693; fdudoc.cls:921-922; multibibliography/amsrefs/bibtopicprefix `cite.<key>`); a vertical-mode
    `\Hy@raisedlink{\hypertarget{v}{}}` opens a paragraph (hyperref.sty:2098-2102; tudscrmanual.cls:524, reledmac
    `\edlabel`); an anchor in math loses its name (`$a\hypertarget{m}{}b$`); a stale `\@currentHref` names memoir pagenote
    anchors (`target-star-.3`, ucalgmthesis); glossaries-extra `\printunsrtglossary` re-digests a label's anchor into its
    `typerefnum` (`glo..fooa`); `\Hy@SaveSpaceFactor` family undefined; RED `singletons/anchor_at_paragraph_start_keeps_the_space`. A `\hypertarget` around a block in vertical mode (a `\parbox`, after `\item`, in `quote`/`minipage`/`p{}` cells) puts its destination in the paragraph after the block, one block late (59m, KPE #424: exact placement before it would need a vertical-mode destination, which `\hypertarget{n}{\section{T}}`'s in-title convention rules out).
  - *tabularray* (57cp; `evaluate=`/`expand=` landed 59n): ~~rules (`hlines`, `vlines`, `hline{…}`) are not drawn, so
    an all-empty table is pruned whole~~ (FIXED 78p, OD #855: the rule keys and a rowspec's `|` are cell borders; open:
    the body's `\SetHline`/`\SetHlines`/`\SetVline`/`\SetVlines` stay no-ops, rule widths, dashes and colours are not
    rendered); a math table without a colspec is sized before `evaluate=`/`expand=` run (RED `alignment-bindings/tblr_math_columns_follow_the_expanded_body`); custom `caption-tag`/`caption-sep`
    ("Quadro 2 —", tabularray-abnt); a long/tall table in a captioned `figure`/`subfigure` nests a `table`; document
    templates print as tabularray's own (tblr-extras head, `label=none`); a math table's `tex=` holds the reduction;
    ~~`\SetCell[c=…,r=…]` spans~~ (FIXED 78l, OD #834; `cell{i}{j}={r=…,c=…}` spans open), `rownum`/`colnum`/`rowcount`/`colcount`; `cmd=`/font styles; the LoT line of a caption-less
    long table. Settled (pdflatex errors too): `\caption{\url{…#1}}`, floats in minipages, `{l→}`.
  - *floats/captions*: RED `captions-floats/{two_captions_in_one_float_are_numbered_apart (KPE #396),
    subfig_subfloats_restart_in_each_figure, float_in_a_subfloat_row_keeps_the_parent_number (KPE #395 part),
    captionsetup_type_in_a_figure_minipage, captionless_longtable_is_not_listed, label_after_a_continued_caption,
    label_after_a_caption_with_a_note_names_the_float (SHARED), filecontents_graphic_has_its_size}`, RED `boxes-groups/caption_minipage_in_a_table_cell`; text a `\refstepcounter`
    rebinding typesets is dropped; floatrow — a footnote ignores `\def\@mpfn{mpfootnote}` (floatrow.sty:476-478); a
    `\floatfoot` in a plain `figure`/`table` or a `\DeclareNewFloatType` float is FIXED int27 (the float's end sets the
    pending foot, floatrow_sty.rs `\lx@flrow@plainfoot`; guards `perfect_kernel_batch58::floatrow_floatfoot_in_{plain_figure,
    new_float_type}_keeps_its_text`; the new-type float itself was already kept); a floatbox caption lacks `ltx_centering` and a zero-size `<rule>` follows the body
    (:392); float placements are unchecked (`[!H]`); (a tcolorbox listing's title/number: FIXED 77m, silent-loss #16).
  - *box measurement* (58b-58e; K15/K18): `\vsplit` never splits a paragraph into lines (reledmac
    2-titles_in_line_numbering_with_notes 16 numbered lines vs 28); `\penalty` leaves no item, no interline glue or
    `\splittopskip`; `{x\par y}` measures one line more; `\lastbox` removes any last item; a note counts as a line break,
    plain `\footnote` is measured with its body, a minipage footnote's text is uncounted (DIVERGENCES #391); size10.clo
    leadings whatever the class size; a footnote keeps the surrounding leading; RED `alignment/booktabs_rules_add_their_spacing`;
    RED `boxes-groups/negative_kern_overprints` (2605.14271); 2605.02221's `\rTo{\pi}` sequences now parse as fragments;
    reledmac — `\patchcmd{\endminipage}` fails (reledmac.sty:7643-7654), `\footnote` in `\pstart` splits the line.
  - *fonts* (58f, 58g, 58k, 59d): a raw font's `\fontdimen` reads cmr10's, `\fontcharwd`/`\fontcharht` the undecoded char;
    the lcircle map is unchecked; `\ding` 7.5pt vs 5.71pt; a standard-metric font's missing char (KPE #408); `\f@encoding`
    inside a raw font's group; RED `fonts-nfss/math_char_without_glyph_keeps_its_box` (`t1_guillemet_ligatures` GREEN 60s); a redefined `\everymath` is not run (latex.ltx:10580).
  - *lists*: RED `list-structure/stale_list_counter_reset_gives_I0_ids` (Perl-origin; 2605.04012); a `\list` on the
    enclosing counter inside `\lx@trivlist@setup` gets `i0`; RED `block-model/noindent_paragraph_in_minipage_numbers_inside`
    (2605.21713; same defect as the K13 row's `noindent_paragraph_in_a_minipage_takes_its_id`).
  - *frontmatter* (58m, 58q, 59d-59g): RED `sectioning-frontmatter/{deposit_of_only_punctuation_is_dropped,
    store_default_that_typesets_nothing_leaves_no_element, ijcai_markers_in_an_appending_author}` (the store-timing
    pair GREEN 77i); bfh-ci
    Factsheet/ProjektProposal lose their department (a footer-layer semantic note, kept under the 2026-10-01 ruling);
    `\addresslink`-style marks `\let` to `\textsuperscript` are not author marks; dtk.cls `\Author`; RED
    `singletons/omnibus_alias_shadows_a_local_package`; g-brief (59o, #412): only a serial document's first letter gets
    its sender/addressee (RED `sectioning-frontmatter/gbrief_serial_letters_each_have_their_frontmatter`), a contact
    label's ligatures stay untypeset in `name=` (RED `sectioning-frontmatter/contact_name_label_keeps_its_ligatures`); acmart — the year without `\copyrightyear`/`\acmYear` is the
    conversion's, a document's own `\footnotetextcopyrightpermission` lands in the first paragraph, the cc logo/link and
    `authorversion` statement are unported, an unknown `\setcopyright` is silent.
  - *bibliography and notes*: `\printbibliography[type=…]`/`[check=…]` all print under the first call (biblatex_sty.rs
    `\biblatex@printbibliography`; `~/data/pk_agents/rc132/repro/typed_print.tex`; the biblatex manual's 244 missing
    words); endnotes `\theenmark` = `\theendnote` (PERL-ORIGIN endnotes.sty.ltxml:29; cms-noteref-demo "18" ×18; FIXED 77v,
    KNOWN_PERL_ERRORS #1013); enotez
    `split=section` — a `\chapter` starts a split, a pre-heading mark's `\endnotetext` lists in the mark's split, 0.10d
    internals overridden; biblatex-ext-oa's open-access mark (xsavebox: `boxes-groups/xsavebox_saved_box_prints_its_content` GREEN 78a,
    `\pdfxform`/`\pdfrefxform`, OXIDIZED_DESIGN_DIVERGENCES #788);
    Ruled STAY (D15): biblatex `cite.<n>@<key>` (cms-dates-intro 80, cms-trad-appendix 4) and
    gost `back:` (770) dangling links — the surpass option needs a ruling
    (`~/data/pk_agents/main/agent_reports/2026-10-02_biblatex_idref_rootcause.md`).
  - *kernel*: RED `singletons/register_value_absorbs_as_its_text` (`digested.rs:378`; KPE #403); `macro-state/generic_command_hooks_run`
    GREEN (QA47A: the kernel's begin-document lists run; a binding's `cmd/` hook a counted Warning for the document's code, an Info for a class's or package's; OD #1008), RED
    `macro-state/{command_hook_on_an_optional_argument_command_red, command_hook_on_a_tex_primitive_red}` (post-merge,
    the macro faces); the loader ignores `\ver@<pkg>.sty` (memoir `\EmulatedPackage{setspace}`
    loads the setspace binding; see the K13 row); Perl's open-conditional report at end of input
    (Core.pm:229-233) is unported (the `\end{document}` one landed in 65c, sect02.rs); the raw
    babel `.ldf` load stays parked on the `\mdqoff` note (latexml_package lib.rs).
  - *pgfmath/TikZ* (59a-59c): RED `graphics-tikz/{tikzmath_function_draws, pgfmath_width_of_formatted_text}` (both SHARED);
    `random(m,n)` integer, `.5`/`1.` pass through (DIVERGENCES #404); a missing `:` in a chained ternary is silent;
    `\pgfmathsetlength`'s leftover tokens run outside pgf's group; perf levers L1 and L6 landed (59q) and G4 is
    met since s136 (pgf-interference-en ~170 s alone, 34 s since the native l3fp, `pk/P2`); further levers are optional margin
    (`~/data/pk_agents/main/agent_reports/2026-10-03_g4_pgf_interference_levers.md`).
  - Out of scope (recorded): luatexja `\fontencoding{T1}` prints "T1" (`\luadef` predicate no-ops); biblatex-ext's last
    error, a bibliography inside a tcolorbox (user 2026-10-02); cms-notes-intro (lualatex-unclean).
- **Recall-tail residuals, sweep #130 (rc131; LANDED 57cl-57cm.2 verbatim in the archive)** — golden mismatches are
  curated in `tools/perfect_kernel/golden_reference.tsv` (dinbrief, geradwp, JACoW A4/Letter; `candidate-mismatch` is a
  flag only). Open: RED `graphics-tikz/xml_id_after_a_picture_repeats_its_svg_id` (one-way check); **abntex2cite** (413 missing
  words at s134, the top in-scope S3 doc; -alf 102): `abnt-verbatim-entry` blocks (post, ~+11 %), `\autoref` babel names
  (`\HyLang@DeclareLang`), `reprinted-from`, `conference-*` (abntex2-num.bst:1003-1014), `\hiddenbibitem` (`@hidden`,
  abntex2-num.bst:1379-1390), URL/citation-order rules keyed on the style name (unbtex `unbtex-alf-pt` prints "Link" ×9:
  key them off the `.bst`'s `format.url`/`presort`), and the presentation list (upper-case `alf` author, "e" and ";"
  separators, a multi-key `\citeonline[note]`, authorless entries, `abnt-full-initials=yes`, num "(1)" brackets
  (`\citebrackets`, :213, :232-233), repeated authors (:995-999, :1037-1043), `alf` list labels, note field order, the math
  `tex=` brace group) — repros `~/data/pk_agents/rc131/abntex2/repro/r1–r8`, `review57cm/`; **jacow-collaboration**
  (92.7 %): author continuation lines glued at `\\` (`add_authors_calls`, base_utilities/author_block/dispatch.rs:169-174 = Perl
  Base_Utility.pool.ltxml:702-703, PERL-ORIGIN; keep the delimiter as `<break/>`; `~/data/pk_agents/rc131/repro/author_glue.tex`).
  Ruled out: suanpan-l3's last jing line (a second `\title`/`\maketitle` replaces the first — double `\maketitle` keeps
  the latest title, user 2026-10-01).
- **Frontmatter side findings from 78f / int48** (for FM S2; unchanged from int47a unless stated): 2409.17846's names
  keep a trailing comma before `\orcidlink` ("Qin Tan,", "You Wu,"); an iopart `\author{A and B}\address{…}` gives the
  address to B only (rev78f2 probe i1); IOS (`infor.cls`) `\address` labels `aff.a`–`aff.d` land on the corresponding-author
  note and on the document instead of their affiliations (2406.15038; hidden, no `\ref` uses them; int48 moved
  `aff.b`–`aff.d` from the note to the document and gave the note the step's refnum).

### Perfect-kernel RED repros without a row elsewhere

The open RED repros of `tools/perfect_kernel/repros/` that no other row names; headers re-checked 2026-10-02 (scope:
archive/PERFECT_KERNEL_2026-11-13.md → Scope; a witness whose oracle is unclean is a crash canary). Each row: defect, classification, repro path.

- **Tabular cell braces: a kernel `{tabular}` cell's `}` before a macro argument whose `{` the `&` meets** (RUST-ONLY
  model gap, opened 79y; Perl's templates have no braces either, KPE #908): latex.ltx:16666-16675 `\@tabclassz`
  braces every column, so in pdflatex `p} \textbf{q & r` ends the cell at the `&` (align state 0, tex.web §342) and
  the v-part's `}` ends `\textbf`'s argument (0 errors); with array.sty (`\d@llarbegin` = `\begingroup`) pdflatex
  stops instead ("File ended while scanning use of \textbf"). Our shared template (alignment/template.rs `add_column`)
  carries no cell braces, which is the array.sty reading; the kernel's needs eqnarray's
  `\lx@template@bgroup`/`\lx@template@egroup` on tabular columns when array.sty is not loaded (79y made the argument
  reader close at the egroup). Repro kernel-alignment/tabular_cell_braces_balance_across_the_template.

- **A footnote's numeric `[<n>]` is not marked `\thefootnote`, so symbol marks leave a mark and its text apart**
  (PERL-ORIGIN, KPE #1060; **FIXED 78o**, OD #851): `[n]` prints `\thefootnote` at `n` (read undigested, so
  `[\value{footnote}]` is the counter), article's/report's/book's title block marks in `\@fnsymbol`, its `\thanks` and
  `\footnote` step the counter (78o r2) and it resets the counter, a mark and a text pair by printed mark, else by
  counter value when one is in the title block or neither prints a mark — across the counter reset, by value only
  between notes naming their number and by printed mark unless both are numbered from the counter (78o r3). Witnesses
  2507.05750, 2412.20504, 0903.0014, 2006.14582, 2201.11183, 2111.13260, 2606.03847; guards `perfect_kernel_batch78o`.
  Residuals: the frontmatter digests the fields in the order the preamble set them, so a title `\thanks` set after
  `\author` steps after the authors' (the title's first in pdflatex); a `[<n>]` that is not a number
  (`\footnotemark[$\dagger$]`, pdflatex "Missing number, treated as zero") is printed as given with no diagnostic, as in
  Perl — and stays so (main-session decision 2026-10-22, at 78u's integration: no diagnostic for now, Option 3; the Warning
  first decided false-alarmed). The faithful rule is the open part of this row: warn only when the definition in force is
  LaTeX's counter-setting `\@xfootnotemark`/`\@xfootnotenext`/`\@xfootnote` (the PASJ/emulateapj bindings defining their
  class's versions, aa/arximspdf no longer passing text marks through `\footnotemark[…]`). 78u's census A/B found that 15 of the 19 papers it would warn
  are PASJ papers whose class reads the mark as text (pasj00.cls:2237-2239, pasj01.cls:2308-2310
  `\protected@edef\@thefnmark{#1}`; so do emulateapj.cls:558-570 and ecai.cls:480's author `\footnotemark[\dagger]`),
  which our locked `\footnotemark` does not see, and three binding paths pass text marks through `\footnotemark[…]`
  (aa's `\tablefootmark`, arximspdf's `\freefootnotetext`, a cleveref format's `\lx@therefnum@@`): the Warning is not
  landed, a rule is open (78u report; RED repro package-bindings/footnote_mark_not_a_number_prints_as_given).
  `[\numexpr…]` is a number since 78u (KPE #1135). 0707.3986 is classified, not a residual: RR.sty:141
  `\footnotetext[0]` under RR.sty:445's `\fnsymbol` prints no mark, ours too; its TL 2025 PDF's "0" is pdflatex's
  recovery from RR.sty's own errors (the `\xdef` of the accented theme name, :160-168: "Missing } inserted", "Too many
  }'s" close `\makeRR`'s group early, and `\thefootnote` is article's `\@arabic` again at :477).
- **cleveref's reference forms: the review rev78j3's later items** (RUST-ONLY, 78j's forms, OD #845; no RED repro yet):
  (a) a document multi format's conjunction prints inside the link — the form is whole in the link, pdflatex links only
  `#1`, so 2609.28438's `{ and~(#2#1#3)}` puts " and " inside the second `<a>` ("Problems (P) and (P1)"); (b) internal
  ids shift where a form holds math or a paragraph (2412.09235's math and para ids: the forms in `ltx:tags` take ids
  first), and in a tabular's minipages a label type's tags take their place in insertion order (2609.28438: the tags'
  order in `ltx:tags` and the ids after them shift, the HTML identical); (c) `\eqref` of a `\tag{$\star$}` walks to its parent for context ("⋆ ‣ 1", Perl's `generateRef`, not a
  format issue); (d) a math tag form's alttext reads `{{1}}` (the number passed as one group, `cref_apply_format`'s
  `{{<number>}}`).
- **A cleveref format holding an undefined command raises nothing** (RUST-ONLY, 78j's forms, OD #845; found by rev78j4
  probes n5, g5; no RED repro yet): `cref_text_token` (cleveref_sty.rs) reads a command with no definition as not text,
  so `\crefformat{figure}{#2\undefinedfoo Fig.~#1#3}`, or `#2\color{red}Lem.~#1#3` without xcolor, builds no form and
  each reference prints cleveref's default silently, where pdflatex raises "Undefined control sequence" at every
  reference that prints the format (n5 1, g5 2 for two references). Fix direction: an undefined command is text that
  errs — build the form, its held Error replayed per printing reference.
- **A `\newtheorem{<env>}[<counter>]` checks its counter only at the first `\begin{<env>}`** (SHARED, Perl's
  `\newtheorem` reads the counter lazily; found by rev78o probe a1): pdflatex errs at the definition ("No counter
  'theorem' defined", the environment left undefined). Since acmart makes its theorems `\AtEndPreamble` (78o, OD #854),
  `\documentclass{acmart}\newtheorem{remark}[theorem]{Remark}` is silently "Remark 1.2" on the class's theorem counter
  in ours, an error in pdflatex; with no counter at all (`[foo]`) ours and Perl err at the `\begin{remark}`.
- ~~**algorithm2e's `\Indp`/`\Indm` do not indent the lines after them**~~ (SHARED, binding, pre-existing; found by
  rev78o probe g1): algorithm2e.sty:1626-1629 `\Indp` advances `\leftskip` by `\algoskipindent` until `\Indm` (pdflatex
  "indented;" one level in); ours and Perl set the line at the block's level (int52a the same). **FIXED 78r** (KPE
  #1107): a signed offset in levels that a block saves and restores (r2; r1's push/pop of the blocks' stack set the
  flush-left `\Indm … \KwIn … \Indp` idiom's body a level in, 2102.06989); guards
  `perfect_kernel_batch78r::{algorithm2e_indp_indm_indent_the_lines_between,
  algorithm2e_indm_before_the_input_keeps_the_body_at_the_margin, algorithm2e_indm_in_a_block_ends_with_the_block}`.
- **A body `\footnotetext` pairs with a mark printing the same number far away** (PERL-ORIGIN rule, Perl's
  printed-mark `relocateFootnote`; found by rev78o2): 2509.17784's `\footnotetext[\value{footnote}]{Results are based
  on Gemini 2.0…}` (main.tex:134, "1" since 78o r2 reads `[<n>]` as the counter) moves into the appendix's COAT
  `\protect\footnotemark[1]` (sections/appen_exp.tex:290), where pdflatex prints the text on its own page and the
  appendix mark alone. Int52a left it a text (its mark printed ""). A pairing bounded by position (the nearest mark
  before the text) would be the general fix; open.
- **A title page's literal `\footnotemark[<n>]` copies a body text of the same number** (PERL-ORIGIN, Perl's
  `relocateFootnote` pairs every mark printing the text's mark; found by rev78o2; int52a and 78o r3 alike): report
  (title page) `\author{A\footnotemark[1]}`, body `x\footnotemark{} \footnotetext{two}` — pdflatex "A1" with no
  text, "x1" and "1 two"; ours puts "two" in A's mark and in the body's (duplicated). The literal `[<n>]` keeps its
  pairing across the counter reset on purpose (2505.14146); telling an intended title answer from a body one needs the
  position rule above. Open.
- **The frontmatter observer labels `[\arabic{footnote}]` with the counter before the title's notes** (FM S2a.2;
  found by rev78o2): the printed mark steps with the title's `\thanks` (`\lx@title@footnote@step`, 78o r2), the
  observer's rehearsal evaluates the argument against the unstepped counter, so the two agree for a bare
  `\footnotemark` and a literal `[<n>]` only (OD #851). Fixed in FM S2a.2 (the rehearsal reads `[<n>]` with the steps
  the block's notes made; guard `perfect_kernel_batchfms2a2::footnotemark_number_reads_the_stepped_counter`).
- **amsmath's alignment dimens `\totwidth@`, `\alignsep@` (and `\black@`) are undefined** (SHARED, binding; KPE #1087;
  **FIXED 78o**, amsmath.sty:1309-1317, :1364 in amsmath_sty.rs; 0912.5438 156 → 124 Errors, its tail back). Guard
  `perfect_kernel_batch78o::amsmath_alignment_dimens_totwidth_alignsep_are_defined`.
- **algorithm2e's `noline` blocks never give back their indentation** (SHARED, KPE #1062; **FIXED 78o**, OD #852:
  `\algocf@Noline` pops its level). Guards `perfect_kernel_batch78o::algorithm2e_*`.
- **amsmath displays do not run `\everydisplay`** (SHARED, binding; found by rev78g3, witness 2212.07486): amsmath's
  `{align}`/`{gather}` family start with `$$` (`\start@align`, `\start@gather`), so TeX runs `\everydisplay` (tex.web
  §1145) at every one; the bindings build the display without it (amsmath_sty.rs:443, the `\if@display` note), while
  `\[…\]` and `{equation}` run it (tex_math.rs `begin_mode`). cs839.sty:23-30 resets its `\labelrel` counter `relctr` in
  `\everydisplay`, so in amsmath displays the relation labels keep counting ("r1 r2 r3" for pdflatex's "r1 r1 r1"; Perl
  the same). RED `ams-internals/amsmath_display_runs_everydisplay`.

- **`\halign` never inserts `\everycr`** (SHARED, kernel; found by 78a; **FIXED 78b**, KNOWN_PERL_ERRORS #1019):
  tex.web §774/§799 insert `\everycr` after the preamble's `\cr` and after every row's; tex_tables.rs `insert_everycr` does
  for the `\halign` primitive (binding-built alignments stand for `\ialign`-style macros and run none). It unblocked
  AMS-TeX's active `@` (KNOWN_PERL_ERRORS #1018, landed with it: math0005042 28 errors → 0, no Fatal). Repros
  `kernel-alignment/everycr_*`, `amstex/amstex_active_at_reads_the_arrows` (GREEN); guards `perfect_kernel_batch78b::*`.



- **An svmult volume of several contributions numbers only the first** (GENUINE-RUST-ONLY kernel shape, predates 78c;
  rev78c finding 6, KNOWN_PERL_ERRORS #1026 open): the kernel's `\lx@maketitle@cleanup` (sect05.rs) lets `\title` and
  `\maketitle` be `\relax` after the first `\maketitle`; svmult's (svmult.cls:2141-2152) does not, so each contribution
  is its own chapter. Probe svm1 (`\title{First}`, `\title*{Second}`, `\title{Third}`, each `\maketitle`d): pdflatex
  "1.1, 1.2 | 1, (1) | Chapter 2, 2.1", ours "1.1, 1.2, 1.3, 1.4", the later titles paragraphs ("*SecondB", "ThirdC");
  int43a the same. Not a binding line: several titles in one document need per-contribution titles in the frontmatter
  model (the double-`\maketitle` ruling keeps one title); RULED 2026-10-21: deferred, kept recorded (rare on arXiv).

- **`\cref` to an `\item[…]` of a description inside an enumerate prints no name** (GENUINE-RUST-ONLY since 77u r3, base
  printed the item's own label; review rev77u2 finding 4): the refnum is now the enclosing enumerate item's ("2", KNOWN_PERL_ERRORS
  #1003), but the item's cleveref forms are built for its own list's type (`\lx@make@tags{@desci}`, dialect.rs
  `ref_step_item_counter`), which has no `\crefname`, so `\cref{d}` prints "2" where pdflatex prints "item 2" (cleveref's
  `\cref@currentlabel` keeps the enclosing item's type, as `\@currentlabel` its number). Fix: the `creftype…` tags of an
  `\item[…]` that takes another counter's label are that counter's type (not one line: the role-less and `typerefnum`
  tags stay the item's own). RED `list-structure/cref_to_a_description_item_in_an_enumerate`.

- **etna's `\remark` ends by the class's `\@endtheorem`, which the native `\endtheorem` never runs** (SHARED, Perl 2; 70b
  E4): etna.cls:288-326 defines `\remark` as `{…\@begintheorem…}` (its `}` closes `\@begintheorem`'s `\bgroup`, its
  own `{` stays open) and `\endremark` as `\endtheorem`, i.e. latex.ltx's `\@endtheorem` = the class's
  `\egroup\ignorespacesafterend`; ours is the theorem binding's native end, so the `{` stays open ("\endgroup Attempt
  to close non-boxing group", pdflatex 0). Not local: the fix is a theorem end that consults a class's `\@endtheorem`
  (or the class's `\@begintheorem`/`\@endtheorem` pair as a unit), a theorem-machinery change. Witnesses 2409.06465,
  2603.20879. Repro `boxes-groups/etna_remark_ends_by_class_endtheorem`.
- **acmart's theorems shadow an author's command of the same name** (SHARED, KPE #1086; **FIXED 78o**, OD #854: the
  class's `\AtEndPreamble` + `\@ifundefined` per theorem, `acmthm` read). Witnesses 2510.04987, 2306.01662; guards
  `perfect_kernel_batch78o::acmart_*`.
- **A `$\phantom{$-$}$` toggle in a `{cases}` cell never ends its in-math text** (SHARED, Perl 9; 69c side finding): the author's
  `$`s in a math cell toggle through `\lx@dollar@in@mathmode` (tex_math.rs), whose boxing-level bookkeeping
  (`MATH_ALIGN_$_BEGUN`) loses the text's end across `\phantom`'s argument; 9 Errors and the rest of the display
  mangled (pdflatex 0). Witness 1912.00050 (sigma.cls). Repro `alignment/cases_cell_dollar_phantom_toggle`.
- **2305.03559's clevethm.sty `\setlist[enum#1, 1]{enumerate, label=…}`** (69c side finding): 90 Errors
  "'enum…' is neither a list nor a level" (enumitem_sty.rs:801) for the lists its `\CreateTheoremLists` makes with
  `\newlist`; a plain `\newlist` + `\setlist[name, 1]` in a macro is clean, so the cause is in clevethm.sty's own
  wrappers (its :217/:237 keyval warnings). Not shrunk.
- **amsart's caption takes display math** (SHARED?; 68z C11): amsart.cls `\@makecaption` sets the caption in a `\vbox`
  paragraph, so `$$…$$` there is display math (pdflatex 0 errors); the kernel's `\lx@@caption` digests in text mode
  (latex_constructs/sect09.rs), `$$` is an empty pair and the scripts between err (2 Errors). Needs a display inside
  `ltx:caption` (schema) or an amsart caption mode. Witness 0803.4182. Repro `captions-floats/amsart_caption_display_math`.
- **An `\@ifnextchar`/`\@ifstar`-headed macro at a cell head reads the `&`** (SHARED; 68z review): the cell-head
  look-ahead stops at a `\newcommand` optional-argument macro only (gullet.rs `read_x_token_cell_head`), so
  `\def\nx{\@ifnextchar[{\nxa}{\nxa[d]}}` with `\nx[x] & b1` prints "<x|" / "> b1" (pdflatex "<x|>" / "b1"). Fix:
  stop at every closure that peeks by `\futurelet`, with an opt-out for the `\noalign`-headed bindings (`\cmidrule`,
  `\toprule`) — KNOWN_PERL_ERRORS #880 residual. Repro `kernel-alignment/cell_head_ifnextchar_user_macro_reads_the_tab`.
- **A `\cite` note in display math is set in text** (SHARED, Perl restricted_horizontal; 68z C6): latex.ltx:17798
  `\@cite` keeps the current mode, so `$$ \cite[\text{I}.2.11^\prime]{Mac} $$`'s `^` is a script; `\lx@@cite`
  (latex_constructs/sect11.rs) digests the note in text: 1 Error. Needs a Math in the cite's note. Witness math0402383.
  Repro `index-bib/cite_note_in_display_math`.
- **`\multirow` in a `p{}` column spans no rows** (PERL-ORIGIN; **FIXED 78a**, KNOWN_PERL_ERRORS #1015: the empty p cell
  below counted as content, `isSkippable`, so the span was truncated; a row span now covers a cell holding only a p box
  with a skippable body, the `paragraph_cell_body` property `Digested::is_empty_paragraph_cell` reads; guard
  `perfect_kernel_batch78a::multirow_in_a_paragraph_column_spans_its_rows`, 2605.23257's table 122.9 → 62.3pt): the `p{0mm}` cell gets no `rowspan` where the `c`-column copy gets `rowspan="2"`, so the rotated label inflates its row (2605.23257 S5.T4 169.5pt vs pdflatex 116.2; A2.T7). Both bindings put `rowspan` on the alignment lookup's current column (`multirow_sty.rs:18-45`), which misses inside a p cell's box. Repro `alignment-bindings/multirow_in_p_column_spans.tex`.
- **`\resizebox` of a zero-size box** (PERL-ORIGIN, K18 step 2 residue): a 0-width box gets `xscale="6553600"` where graphics.sty's `\Gscale@div` reports "Division by 0" and uses 1. Repro `boxes-groups/resizebox_zero_size_division.tex`. (The `pspicture` half landed in 58i, DIVERGENCES #397: `graphics-tikz/pspicture_size_is_typed` GREEN.)
- **`\obeylines` makes the newline an `<ltx:break/>`, not `\par`** (PERL-ORIGIN; OUT OF SCOPE): Perl/Rust let the active `^^M` be `\@break` (`plain_base.rs:467-470`), latex.ltx:575-576 `\obeyedline` (= `\par`), so `\let\par=\cr \obeylines` ends no row. 6 errors, first `Error:unexpected:&`. A faithful fix changes goldens everywhere: ruling needed. Repro `alignment/metre_obeylines_halign.tex`.
- **A `\def` whose parameter text meets `}` swallows text to the next `{`** (SHARED; kernel): tex.web §474-475 inserts "Missing {" and ends the definition at the `}`; `\def … UntilBrace` (`tex_macro.rs:91`) reads on, so storecmd-guide loses two sentences. 2 errors vs pdflatex 6. Repro `expansion-primitives/def_param_text_right_brace_storecmd.tex`.
- **A `\lastbox` loop counts 2 title lines, pdflatex 1** (SHARED): `\lastbox` pops whatever item is last (`tex_box.rs`; Perl TeX_Box.pool.ltxml:596) and paragraphs have no line boxes; needs K15's list tail record. Repro `expansion-primitives/unpenalty_lastbox_sidenotes.tex`.
- **`\keys_set:nn {siunitx}` finds no l3keys module** (SHARED): the binding declares keyval `SIX` keys, so currency.sty:90's raw `\keys_set:nn {siunitx}{round-precision=2}` gets l3keys' unknown-key error (1 `Error:errmessage`; Perl prints it uncounted). Fix: declare the `siunitx` l3keys module over the binding's keys, routed as `\sisetup`. Repro `expl3/l3chk_siunitx_keys_set_l3keys_empty.tex`.
- **chessboard under beamer overlays** (RULED residue, DIFFICULT_CASES §D14, Perl's single-pass overlays kept): since sweep #149 status 2 with 4 errors and no Fatal (two skak `\errmessage mainline`, an `\EatNumberA` runaway, an `\end{frame}` mode error; the document is valid), first `mainline: black, not white, to move (e4)`; in scope. Kept (`accepted_residuals.tsv`: `errors 4`). Repro `expl3/s41msg_chessboard_beamer_only_gamestate.tex`.
- **fourier-orns ornaments print their `futs` slot characters** (SHARED): no `futs` glyph map in `latexml_core/src/common/font.rs`, so the raw preload prints "A 1 B M C U D e". Fix: map `futs` to the Unicode ornaments. Repro `fonts-nfss/fourier_orns_ornaments_are_their_glyphs.tex`.
- **forest-doc's `\DocInput` example: binding gaps** (OUT OF SCOPE, R8b): 3 errors (`\lst@InstallKeywords` SHARED; `\@escapeifif`, `\forest@file@copy` from the forest binding, a native tree since 56iz). Repro `graphics-tikz/forest_docinput_lstenv_optarg_absent.tex`.
- **A raw `\item[…]` label is re-digested for the `typerefnum` tag** (PERL-ORIGIN, latex_constructs.pool.ltxml:1384-1386): `\typerefnum@<counter>` digests `Revert($tag)`, so `\item[\n]` gives `Error:undefined:\n` and `\item[\(]` opens math. 5 and 2 errors (Perl 61 and 43). Fix: build the typerefnum from the formatted tag. Repros `index-bib/item_tag_makelabel_typerefnum.tex`, `index-bib/item_tag_math_cascade_downstream.tex`.
- **An `lstlisting` in a `\parbox` argument is dropped** (CONTROL; RUST-ONLY; not silent since 64zf — it raises 1 Error, silent-loss #27): the pre-tokenized argument puts the body on the begin line, which the reader drops; an empty `<listing/>` (pdflatex 7 errors, no PDF). Needs a diagnostic only when the reader's source is a pre-tokenized argument. Repro `kernel-alignment/pcol_lstlisting_parbox_CONTROL.tex`.
- **`\RequirePackage` inside a group raises no error** (OUT OF SCOPE): pdflatex says "Loading a class or package in a group" (latex.ltx:18699-18704) and loses `{multicols}` at the group's end; Rust loses it silently. Fix: the group-level check in `\RequirePackage`/`\usepackage` (`latex_constructs/sect05.rs:180`). Repro `loader/multicols_afterpackage_group.tex`.
- **A product before a big operator stays unparsed** (RUST-ONLY): `a\cdot b\sum_i c_i`, `\frac1n\sum_i x_i\cdot\frac1m\sum_j y_j` — 4 `Warning:unparsed_math`; Perl parses all four. Not root-caused (the wide/narrow big-operator pragma or a missing `term mulop term bigop_application` path); a bare OPFUNCTION as the MulOp's right operand alike (`a\cdot\log\sum_i x_i`, `a\cdot\mathbb{E}\sum_i X_i`; Perl (a·log)·∑…, 57cf review), and `a/b\sum_i x_i`, `a\times b\int f\,dx`. Repro `math-parse/product_before_a_big_operator.tex`.
- **An `\index` phrase is re-tokenized live** (SHARED; with the `&` glossary row above): SanitizedVerbatim (`base_parameter_types.rs:692-716`) re-tokenizes `\index`'s argument with normal catcodes, so `\index{a\def{b}c}` runs `\def` at the mark (1 error). Repro `string-mouth/index_phrase_primitive_retokenize.tex`.
- **An \item inside {framed}** (RUST-ONLY shape; GREEN on errors): the boxed `\item` keeps the outer numbering (`S0.I1.i2`) but sits in a framed `<itemize>` inside item 1's paragraph, not as the list's own second `<item>` (Perl: 2 `Error:malformed:ltx:item`). Ruling needed on the shape: a framed sibling item or the nested framed list. Repro `boxes-groups/mal_item_framed_capture.tex` (colorframed-doc, OUT OF SCOPE).
- **hyperref's PDF information values are recorded unexpanded** (SHARED, Perl hyperref.sty.ltxml:133 `ToString`):
  **FIXED 78i** (OD #824, KPE #1050; 1210.7805): the text keys are expanded as `\pdfstringdef` expands them when
  `\hypersetup` sets them, `\thanks` and the note commands gobbled, the text recorded; GREEN
  `sectioning-frontmatter/hyperref_pdfinfo_expands_macros`, `…/hyperref_pdfinfo_drops_notes_and_markup`. Still open:
  an AASTeX 7 address recorded as `schema:email` metadata (`\email{\url{…}}` → `content="\url{…}"`; RED
  `sectioning-frontmatter/aastex7_email_markup_recorded_as_text`, OXIDIZED_DESIGN_DIVERGENCES #479).
- **`\boldsymbol{… $ and $ …}` leaves the math open** (RUST-ONLY; 2110.01778): amsbsy.sty:28-34 typesets the argument
  in `\hbox{$…$}`, so the inner `$…$` is text; ours closes the outer math at the inner `$` and the math runs to
  `\end{document}`. RED `boxes-groups/boldsymbol_text_dollars_inside_math`.
- **hyperref's `\hyperpage`/`\hyperindexformat` are unbound** (SHARED; 1703.08480): a hyperref `.ind`
  (`\hyperindexformat{\see{X}}{20}`) leaks a `{` group and leaves `{theindex}` open. RED
  `index/hyperref_hyperindexformat_see_in_theindex`.
- **An alignment left open at `\end{document}` drops its last cell's content** (SHARED, low priority; 65c review
  probes r16 `c & d` → `<td/>`, r21 `c&=d` loses `=d`): invalid input (pdflatex prints nothing); no repro.
- **A plain `\\` in a `\multicolumn` paragraph cell is recovered with no Warning** (RUST-ONLY diagnostic; Perl ends
  the outer row, KPE #626): without a `\centering`/`\raggedright` in the cell, `\\` is `\@tabularcr`, whose `\cr`
  lands inside the omitted span's `\vtop` group: pdflatex 101 errors, the first "Missing } inserted", no PDF. Ours
  (65p, OXIDIZED_DESIGN_DIVERGENCES #559) makes it the line break the legal `\centering` case gives, 0 errors and 0
  warnings; it wants one Warning. Telling the cases apart needs `\centering`/`\raggedright`/`\raggedleft` to
  `\let\\\@centercr` as latex.ltx does (Perl's do not either), and the Warning must also come from the
  `\tabularnewline` let: a `>{\raggedright\arraybackslash}` prefix makes `\\` the same `\@tabularcr` error.
  RED `kernel-alignment/multicolumn_pcol_plain_newline_unwarned`.
- **A `>{…}` prefix macro of a paragraph column takes the wrong arguments** (SHARED; synthetic, 65p review probe q6):
  `\newcommand\two[2]{[#1|#2]}` with `>{\two}p{3cm}` reads `[|x]y`, pdflatex `[|]xy`: array.sty:106-110
  `\insert@pcolumn` puts `\relax` before `\ignorespaces` for `p`/`m`/`b`, `Template::add_column` appends only the
  `\insert@column` `\ignorespaces` (array.sty:97-101); and a `\multicolumn{2}{>{\two}l}{gh}` reads `[|g]h`, pdflatex
  `[|gh]` (array.sty:267-278 reads the body as one `\@sharp`). RED `kernel-alignment/pcol_prefix_argument_takes_relax`.
- **A formula holding only a space ends the paragraph's `--`/`---` ligatures** (RUST-ONLY; 67w side finding, Perl
  0.8.8 and pdflatex ligature every line): after `500$\,$hPa` (the formula written as a space) the rest of the
  paragraph keeps `1989--2008`; `$x$` does not do it. WileyNJD-v2's `\uns` (`\ifmmode\,\else$\,$\fi`, 2208.08472) is
  the witness. **FIXED 78a**: the text libxml merged into the formula's space node left the parent current, so no close
  ligated it; that node is now current (document.rs `open_text_internal`, as Perl's `setNode`), and the binding's `\uns`
  is the class's again. Guard `perfect_kernel_batch78a::text_after_a_space_only_formula_is_ligatured` (repro
  `fonts-nfss/ligature_after_space_only_formula` GREEN).
- **bibentry's `\nobibliography*` builds the bibliography where it is called** (RUST-ONLY shape: Perl 0.8.8 does not
  load bibentry — Error undefined `\nobibliography`; 68s review finding 3): bibentry.sty `\BR@nobib` reads the `.bbl`
  inside a group with `{thebibliography}` redefined to record entries only; ours builds a full `<ltx:bibliography>`
  at the call, and bibentry's `\AtEndDocument` Warning says no `\bibliography` followed. 2010.07703
  (texpreamble.tex:820, in the preamble) gets its 806 bibitems at the head of the XML, before the cover minipage,
  instead of under `\part{Listings and Bibliography}` (thesis.tex:458-480); the title-ink dedup passes over a
  bibliography ahead of the cover as a workaround (`leading_centered_paragraphs`, OXIDIZED_DESIGN_DIVERGENCES #146).
  RED `index-bib/nobibliography_star_prints_nothing`. **FIXED 78k** (OD #830, KPE #1059): a bibentry binding
  (latexml_contrib bibentry_sty.rs) reads the `.bbl` in store mode, so `\nobibliography*` builds no list and
  `\bibentry` prints the stored entry; guard `perfect_kernel_batch78k::nobibliography_star_prints_nothing`. The
  `leading_centered_paragraphs` workaround (OD #146) stays (base_utilities.rs, not touched in 78k).
- **memoir's `{adjustwidth}`/`{adjustwidth*}` are tagless one-item lists** (RUST-ONLY shape: memoir raw-loaded; Perl
  0.8.8 has no memoir binding, OmniBus; 68s review finding 2): memoir.cls:11267-11297 builds the margin-moving list,
  so a cover set in it is `<itemize><item>` without a tag, and the title-ink dedup, which never enters a list, keeps
  0812.2309's cover copy (article.tex:120-143, `\calccentering` + `{adjustwidth*}`): its title shows on both
  covers plus the structured `<h1>`. Fix in the binding: the transparent body of
  `latexml_contrib/src/changepage_sty.rs` (`{adjustwidth}`/`{adjustwidth*}`, OXIDIZED_DESIGN_DIVERGENCES #341), today
  defined only when changepage is loaded. RED `class-bindings/memoir_adjustwidth_star_is_not_a_list`.
- **sn-jnl's swapped `\href{text}{url}` without the `pdflatex` option** (RUST-ONLY by OXIDIZED_DESIGN_DIVERGENCES #654,
  68w r2): sn-jnl.cls:1462-1467 makes `\href` breakurl's `\burlalt` (first argument shown, second linked); the binding
  keeps hyperref's order, which 10 of 12 sampled papers write (2405.04967, 2207.12959, 2603.09685), so the template's
  `\href{here.}{https://…/Datasets_-_RMSC/…}` (2401.05832) shows its URL as the link text, 2 `Error:unexpected:_`.
  Needs a ruling: keep it (hyperref's reading, as pdflatex with `[pdflatex]` errs), or a per-call reading of which
  argument is the URL (a text test, against the 2026-10-16 principled-first rule). RED
  `class-bindings/sn_jnl_href_swapped_order`.
- **thm-restate's `restate=` key in a theorem's optional argument** (RUST-ONLY gap of 68w's thmtools keys; 2108.11527,
  2602.09462 −243 words of key text): thm-restate.sty's `restate=<name>` (the theorem stored for `\<name>` /
  `\<name>*` later) is not one of the keys `thmtools_use_keys` reads (`label`, `name`, `continues`), so the argument is
  the note: "(restate=…)" in the title, the restated copy undefined. FIXED 77v: the key stores the theorem as
  `{restatable}` does (KNOWN_PERL_ERRORS #1006; repro package-bindings/thmtools_restate_key, guard
  `perfect_kernel_batch77v::thmtools_restate_key`).
- **`\ifinner` is false in a display's array cell** (SHARED, Perl the same; 77k review Q3): an array cell's math is a
  formula of its own, so TeX's `\ifinner` is true there, inside `\[…\]` too (pdflatex "aI"; tex.web §1138-1145); we
  and Perl report false ("aD"). `\ifmmode` false at a cell's first token is TeX's own (it expands that token looking for
  `\omit` before inserting the template; Perl says true there). Effect: pstricks sets a box in a display's array cell
  in `\displaystyle` where pdflatex uses `\textstyle` (KPE #989 `\lx@ps@mathflag`). Fix: the alignment cell's math
  mode is the inline one. RED `kernel-alignment/ifinner_in_a_display_array_cell`.
- **A `}` meeting a formula a macro opened inside a unit ends the formula** (RUST-ONLY kernel recovery; 77k r2 review
  finding 1): TeX deletes the brace (tex.web §1069 `extra_right_brace`) and the macro's own `$` closes the formula;
  our OD #553 rule (`formula_ends_with_its_unit`, stomach.rs ~:3542-3565) ends the formula at the unit's `}` and reads
  the brace again, so the groups after it are off by one — `$\psframebox{$q$}$ after text.` gives 7 errors and
  " after text." as math, where latex gives 2 errors and text. Fix: delete the brace (TeX's branch) when the formula
  was opened by a macro that supplies its own closing `$` (e.g. a flag `\lx@ps@mathbox` binds and the `deleted` test
  reads). Reach: none in 115,456 zips. RED `boxes-groups/extra_brace_meeting_a_macro_formula_ends_it`; the guard
  `perfect_kernel_batch77k::pstricks_math_box_keeps_its_group` pins the count only. Related NITs (77k r2 review
  2-3): the inner formula of an unwrapped pstricks box keeps `tex="\textstyle{…}"` (KPE #989's inserted style);
  REVTeX 3 prints every `\preprint` where aps.sty v3.0:961-965 / v3.1:965-968 keep only the last
  (`\def\@preprint` each call; cond-mat9601115, 2 of 305 preprint-style papers, base the same).
- **A document-level `\def\@abstract{…}` read only by a refused class `\maketitle` is no `ltx:abstract`** (residual by
  user ruling 2026-10-19; HF14, 2609.12818): the document sets the class's store itself, so no setter call reaches K11
  (class setters only) or OD #767's off-table rule (a setter the document calls); the text survives inside the
  title page's tcolorbox picture (Perl drops it). Not rerouted — K11 stays class-setters only.
- **blkarray side labels dropped** (RUST-ONLY binding gap, base too; 77k review probe b3): `\Left{label}{delim}` and
  `\Right{delim}{label}` in a block's preamble (blkarray.sty:1998-2003) print their label beside the block's bracket;
  the binding drops delimiters and labels alike (OD #771), so "M" and "N" are lost with 0 errors. Needs a place for a
  label spanning the block's rows (a cell of its own beside them, or an annotation of the rows). RED
  `alignment-bindings/blkarray_block_side_labels_are_dropped`.
- **espcrc's `\address[<key>]` / `\addressmark[<key>]` do not link an author to the keyed address** (RUST-ONLY binding
  gap, rev78s; Perl prints the key, KPE #1122): espcrc1.sty:159-162 marks the author with the `\address[<key>]` named, and
  espcrc_sty.rs reads and drops both keys, so the marked authors have no `<contact>` where the PDF ties each to its
  address (astro-ph0207534, hep-ph0610439; hep-lat0409072 the witness of the key no longer printed). Next: store
  key → address at `\address[<key>]` and attach that contact at `\addressmark[<key>]`. No repro yet (review probe
  `rev78s/p/r_espcrc_addressmark_key.tex`).
- **wrapfig's `\float@restyle` hook is not ported** (RUST-ONLY, rare; rev78s): wrapfig.sty:286-298 hooks float.sty's
  `\float@restyle`, so a `\restylefloat{<type>}` after wrapfig makes `wrap<type>` for a type declared before it; here
  only `\newfloat` makes it (float_sty.rs) and `\restylefloat` is a no-op (float_sty.rs:11). Found reviewing the
  `wrap<type>` hook of 2411.16612; reach unmeasured. No repro yet.
- **Header re-grades pending**: `luatex-profile/xetexprobe_xevlna_shared` needs `% preload: [xetex]` (then libertinus-otf.sty:215 `\XeTeXtracingfonts` undefined is a new RED); `luatex-profile/babelmodifier_greek_polutoniko` drops its `[luatex]` line (lualatex fails too; pdfTeX 0 errors); `luatex-profile/zugferdtabular_loop` needs the witness's `unit=hour`; `graphics-tikz/calc_scbox_babel_frozen_bang_stale_oracle` becomes CONTROL.

### Fidelity audit round 2 (2026-10-08) — findings and their state

The second audit of "successful" run-336 conversions (80 papers, seed 337, on 63h5; notes
`~/data/pk_agents/main/scratch_356a0c47/fidelity2/notes.txt`, audit.tsv): authors right in 65/69 (round 1: 52/73).
Each class is a silent content or markup loss unless marked otherwise; each landed fix has a repro under
`tools/perfect_kernel/repros/` and a guard in `perfect_kernel_batch63`. Open rows are the worklist (row **A2**). Its landed frontmatter rows (1, 2, 2b, 5-7, 9, 10, 13-16) are in `../archive/SYNC_SESSIONS_2026-11.md`
(moved 2026-11-08); row 15 keeps its residual here.

| # | finding | witnesses | state | next step |
|---|---|---|---|---|
| 3 | eqnarray/align row holding only `\label` dropped with its number | 1011.4399, 1305.3072, hep-th9412215, hep-ph0208046 | **DONE 63j** (KPE #526) | nit: a kept eqnarray row takes a following unnumbered `&=&` row as its continuation |
| 4 | `\ref` (and `\eqref`/`\autoref`/`\cref`/`\nameref`) in a section title empty in the TOC and `title=` tooltips (RUST-ONLY) | 1011.3492, 1111.3672 | **DONE 63k** (fillInTitle port) | residual: a `\cite` in a title reads empty in tooltips (row 12) |
| 8 | algorithmic `\REQUIRE`/`\ENSURE` labels replaced by "0:" | 2201.01230 | **DONE 63j** (KPE #527; algpseudocode too) | residuals: `\ref` to a labelled line prints the label (algpseudocodex's label FIXED 77s) |
| 11 | sectsty `\subsectionfont{…\textit}` applies the font to the first letter only (presentation) | 1508.01140 | **FIXED** (verified on int40c in 78a: `\subsectionfont{\normalfont\textit}` sets the whole numbered title italic; the starred half 78a, OD #785) | sectsty font hooks take the whole title |
| 12 | a `\cite` in a section title reads empty in tooltips (63k residual) | — | **OPEN**, low | tooltip text of a nested bibref without double-counting missing-citation warnings |
| 15 | `$(a)$Department …` marked affiliation lines — the residual (FIXED 77t, OD #52(p); the row verbatim in `../archive/SYNC_SESSIONS_2026-11.md`) | 1011.0516 | **OPEN** (residual) | the speaker's `\speaker{Etsuko Itou}$^a$` mark after the command requests for no creator (Osaka not on her), its e-mail on the shared creator |
| 16 | llncs `\author{A\\Univ\\\email{x}}` reads "Univ" as a person — the residual (FIXED 77t, OD #792; the row verbatim in `../archive/SYNC_SESSIONS_2026-11.md`) | review probe (rv63k/llncs1) | **OPEN** (residual) | an unmarked `\institute` with no `\inst` requests stays on the block's shared creator (as before 77t) |
| 17 | newer vmsta copies (`style/vmsta.cls`, `\fnms` name parts) print `\thanksref{cor1}` keys in the names | 1805.02511, 1810.09681, 1912.07948, 2001.02487 | **OPEN** (77t residual; unchanged from the base; 78e made these copies' e-mails and addresses the authors' contacts, OD #802, the key stays) | the class defect rank 92 fixed for entics: `\thanksref` naming its `\thanks[key]` note in these copies (elsart_support_core's frontmatter interface, as entics_cls.rs) |
| 18 | llncs `\author{Ann Able\\ University of X\\ Stanford, CA 94305}`: the address line with no institution word reads as names, creators "Stanford" and "CA 94305" | review probe rev77t/L5 | **OPEN** (77t residual; as on the base) | an address line under an affiliation line goes on with it, not as names |
| 19 | a class numbering its `\institute` entries (llncs's `\institutename`, preprint.cls) with `\institute` before `\author`: the entries annotate every author (`annotate=all`), the numbers unread | the rev77t review | **OPEN** (77t residual) | `class_numbered_institutes` reads the queued authors' marks, none queued yet: number the entries for the authors still to come |
| 20 | an llncs `\author` line printing a link under the names (`\texttt{\href{https://3dlg-hcvc.github.io/EgoFun3D/}{…}}`) reads as a name: a creator holding the URL text | 2604.11038 | **OPEN** (77t r2 residual; as on the base) | a link line under llncs names a URL contact of the row, as the marked block places one (`url_contact_call`) |

### Open rows from the main-stream handoff register (drained 2026-10-17)

The main stream's `~/data/pk_agents/main/HANDOFF.md` was drained here and deleted (user 2026-10-17). The inventory is
in `agent_reports/2026-10-17_handoff_audit.md` and `.tsv`, with the original line numbers. Each row is open unless it
says otherwise.

**Rulings to apply (user 2026-10-17)**
- **Box family stage R6, ADOPTED as its own batch.** An `\hbox` in vertical mode becomes its own line:
  `<p>C1</p><p>C2</p>`, then a separate "After" paragraph, with no logical-block wrapper
  (agent_reports/2026-10-02_box_family_design.md:38-44; KPE #432).
  - The batch needs an A/B (high breadth).
  - It unblocks the queued R1 vertical splice (KPE #434, "elsewhere it needs R6").
- **68f's scan-only `\ver@` skip, CONFIRMED** (OD #605). The dependency scan skips a package that the class's own setup
  already marked loaded. This is distinct from the general loader `\ver@` rule, rejected 2026-10-14. Witness: 2201.11056
  (OOM → 5 E); 0 of 30 sn-jnl net papers worse.
- **66u (K9 row F, author tabular-break split; approved 2026-10-14).** 8 review rounds, never landed (pk/66u at
  1b7360cc1e; worktree ~/data/pk_wt/66u; `briefs/66u_r9.md` never launched).
  - Ruling: re-measure r8 on head. If it rebases cleanly, run a fresh r9 writer before FM S2.
  - Otherwise park it here, keeping the branch.
- **#260 / H1, RESOLVED.** The binding always wins over a shipped copy of a TeX Live file. 68c Part A
  (`shipped_file_is_another_package`) is not landed, and branch pk/68c-loader (a02f9cbecc) is deleted. Author-file
  stand-ins read their copy provide-only (72a, OD #731).

**Kernel**
- **`\stop` is `\let` to `\endinput`** (latex_constructs/sect13.rs:868): the rest of the line is kept and the job
  continues. Perl closes the mouth (`closeMouth(1)`, latex_constructs.pool.ltxml:5750), and latex.ltx:15343 ends the job.
  - RUST-ONLY, LOW. Witness: elzcards (out of scope; `\PKGERROR` then `\stop`,
    agent_reports/2026-10-02_elzcards_geometry_rootcause.md:13-14).
  - Also open from that report: the kernel paper-size swap under `landscape`.
- **`LATEXML_NODUMP=1` broke every guard** in the gates env on 64h4 and 64qb (`Warning:recursion:LaTeX.pool`,
  `\AddToHook`/`\NewDocumentCommand` undefined; agent_reports/2026-10-10_payload_64qb.md:186-190).
  - FIXED for the root causes (OXIDIZED_DESIGN_DIVERGENCES #1095, guard
    `dump_gate_init::nodump_latex_branch_converts_healthily`): the kernel autoload loads the format with no
    catalogue, the base carries what our constructs call, hyperref's store waits for `\NewDocumentCommand`.
  - Still open: the whole suite cannot run under NODUMP where TeX Live is. Every conversion raw-loads
    expl3-code.tex (2.6 min at opt-level 0): before the fix, 26 tests finished in 24 min and 19 failed, on
    `\if@ignore` (229 lines), `\@stpelt`, hyperref's store (`\NewDocumentCommand` …, ~50 each; all fixed) and on
    `Error:misdefined:#` (1094) and `Error:expected:<variable>` (328), not yet re-checked on the fix; every NODUMP
    conversion also warns `recursion:LaTeX.pool` and `expl3:raw-load`, which warning-count guards count (2026-11-19).
- **`\newcommand{\span}` gives only an Info, and `\DeclareMathOperator{\span}` is silent,** where LaTeX's `\@notdefinable`
  errs.
  - Populations: 385 `\def`, 215 `\renewcommand`, 39 `\newcommand`, 39 `\DeclareMathOperator`, 10 `\let`,
    8 `\providecommand` (scratch_65b/main_q1/span_forms.tsv).
  - Apply the 2026-10-11 TeX-only-error ruling: a Warning where the recovery keeps good markup.
- **`\lefteqn` ending a cell** should end at the cell end rather than by look-ahead (68z r2).
- **Before fixing rc_struct3 X2,** audit which plain-only registers the LaTeX format carries
  (agent_reports/2026-10-17_rc_struct3.md).
- **Cooperative deadline grace:** write partial output on a `Fatal:Timeout:Convert` instead of none (65f r3 option).
  PAYLOAD.
- **`%!PS`-header detection for the PDF/DVI figure cue,** and pstricks under plain TeX and under expl3 (65f open;
  math0305287, math0111222).

**Bindings**
- **Missing-file scan of arXiv-only gaps** (scratch_356a0c47/rawcls_main/missing_all.tsv): sw20lart 260, ioplppt 205
  (191 E/F; a binding candidate), thmsupp, mncite, aip, ichep, fbssuppl, qcdparis, npbproc. ptptex 827 is tracked at
  its own row.
- **jinstpub.sty** (JINST; not in TL) across `\keywords`/`\affiliation`/`\includegraphics`: about 600 papers
  (agent_reports/2026-10-14_undefined_cs_attribution.md). H1 applies: grow a binding from a released version if one
  exists. **FIXED 78e** (OD #801): the undefined commands were gone on int45a (0 Errors on 2006.05543, 2303.10224), the
  frontmatter still raw (affiliations an itemize, the e-mail a paragraph); latexml_contrib jinstpub_sty.rs is jheppub's
  binding with JINST's extras, from the 2015 and 2020 releases the corpus ships (23 of the 30,000-paper sample); its
  e-mails go to the authors they spell, not by position (78e r2).
- **68j r2 residuals.**
  - newtxmath keeps txfonts names that TL 2025 newtxmath.sty lacks (`\coloneqq`, `\eqqcolon`, `\mathcent`, clockwise
    integrals). This is pre-existing and Perl-shared: a leniency vs pdflatex.
  - The mathtools binding's `\coloneq` is ≔, while mathtools.sty:508 makes it ':-' (`\MATHT@colondash`). Perl is the
    same (mathtools.sty.ltxml:729).
  - newtxmath then pxfonts loses `\varmathbb`.
- **svjour3:** an unmarked `\institute` adds an extra empty creator (68k; pre-existing, sv_support).
- **Design question (67l):** centralize the shipped-copy algorithm scan in the loader (beyond Perl). The reviewer's
  recommendation was not recorded; this is now adjacent to 72a's copy reader.
- **2609.14043:** tikz-timing's `tikztimingtable` gives "No shape named timing@dstart/dend", then `\p`/`\x`/`\draw`
  undefined at :390, then EoF (a deep package; low).
- **2609.07018 (amsart):** `\widetilde\clock`, with `\def\clock{\begin{tikzpicture}…\end{tikzpicture}}` inside a tikz node
  (main.tex:18278-18283), gives a boxing-group mismatch and an undefined `\endscope`. amsmath's `\mathaccentV` takes the
  accentee as a braced macro argument (pdflatex is fine). Not bisected.

**Bibliography**
- **64zf stage 2** (the remaining Error/Fatal classes):
  - the kernel's lonely `\bibitem` (KPE #595);
  - AAS keyless `\reference`, silent;
  - the natbib author-year incompatibility message (0906.4717);
  - the missing `\item`;
  - natbib's soft egroup.
- **64x r7 follow-ups:**
  - AAS label fidelity per class and cite mode (AASTeX6+/emulateapj numeric `[N]` vs unlabelled entries);
  - citations to unlabelled entries;
  - the AAS `\references` title;
  - ACM sigconf numeric shown as author-year under ar5iv (FIXED 78c, `\citestyle{acmnumeric}`: `[N]` with
    `show="Number"`; re-verified on int45a by the sel78d study).
- **64u ruling-4 check, DONE.** The `\address` cluster (765 run-336 papers): 38 of 40 sampled ship no
  opex3/ol2/osajnl2, and TL 2025 lacks them. pdflatex on 1210.7592 gives "File opex3.sty not found", then an emergency
  stop. Papers that ship the style (0901.2165, 0901.2997, 0707.0735, 0901.2793) raw-load clean, and we already log
  `Warning:missing_file`, so there is no generic change.

**Alignments and floats (REDs to file)**
- **Longtable caption rows (65h r2) — re-probed int27:** the `\multicolumn{3}{c}{\caption{…}}\\` and one-column `{l}`
  shapes keep every word (the caption's row holds nothing else; pdflatex errs "Misplaced \noalign" on the
  `\multicolumn` one, ours stays silent — parity residual). FIXED int27: `x & \caption{…}\\` lost the cell before the
  caption with 0 errors; the row now keeps it, with LaTeX's "Misplaced \noalign" (longtable_sty.rs
  `\lx@longtable@caption@row`; guard `perfect_kernel_batch65h::longtable_caption_after_a_cell_keeps_the_cell`, repro
  captions-floats/longtable_caption_after_a_cell_keeps_the_cell). Open: the pasj fallback `\caption[N]` writes N as
  the toccaption.
- **1310.1926:** the emulateapj head line lands in tbody (68y r2).

**Frontmatter (re-probe each on head first; check against FM S2/S5)**
- **Fidelity round-1 residuals** (scratch_356a0c47/fidelity/audit.tsv):
  - amsrefs source-order numbering.
- **Singletons:**
  - (a) subcaption `{subfigure}` sets no `\linewidth`, so `\includegraphics[width=\linewidth]` gives 345pt. SHARED;
    subcaption.sty:70, 99; 2407.02944, html_feedback #6128; repro scratch_59s/listings_issues/repro/subfiglw.tex.
  - (b) The author splitter cuts a `\\` inside `\begin{center}` in `\author` (2609.17357).
  - (c) Alt text from a digested acmart `\Description` lacks the `` ligature (KPE #535 residual).
  - (d) A dangling author mark with no affiliation is dropped silently (Perl too;
    `\author{\bfseries Ann\textsuperscript{1}}`). 47 JMLR-sample papers keep `@` in a personname, plus other shapes.
  - (e) `\newcommand{\tab}{&}` in an author tabular gives a tabular personname on every binary (unpinned).
  - (f) revtex's `\altaffiliation` ends a group's run (FM S2b r3 PDF draw, 2026-10-25): `\author{S. V. Dubonos}
    \altaffiliation[Also at: ]{…}\author{A. K. Geim}\affiliation{Manchester}` (cond-mat0209262) — revtex4-2.cls's
    `\affiliation` files every pending author (`\move@AU`), Dubonos and Geim, but the alt contact's role is
    `affiliation` too (Perl revtex4_support.sty.ltxml:61), so `annotate=run` stops at Dubonos, who loses Manchester.
    Same writer off and on. FIXED 80x: role `altaffiliation`, attached to the author last given (revtex4-2.cls:2420
    `\@AF@join`), as aastex's binding has it. CSS review (end of goal): ar5iv.css's `.ltx_role_affiliation` rules
    (ar5iv.css:403-426, the breakout and the spacing between consecutive affiliations) do not cover
    `.ltx_role_altaffiliation`, which aastex already emits.
  - (g) A duplicate `xml:id` inside a formula: 2007.15460's `S6.E23.m3.10` appears twice (writer off and on alike; seen
    in the FM S2b default census, 2026-10-25). Duplicate or suffixed ids are a symptom (user rule 2026-10-25): root-cause
    the math construction that builds the node twice. Math is parked; RED finding only.
  - (h) Every hyperref document's autoref tags hold an empty `<text xml:id="S1.1"/>` (`<tag role="autoref">section
    1<text xml:id="S1.1"/></tag>`, `Theorem 1<text xml:id="Thmtheorem1.1"/>`): the trailing `\null` (`\hbox{}`) of
    `\lx@autorefnum@@` digests to an empty text box (seen fixing 81b, 2026-10-25). Running it as `\relax` instead
    drops the element but renumbers the ids after it (a theorem's title `Thmproof1.2` → `Thmproof1.1`): 121 package
    guards and most hyperref papers change. Junk markup; a batch of its own, with the A/B, not a ride-along.
  - (f) cs0204041 loads the hyperref binding twice through a local myHyperref.sty.
- **59p class sweep** (scratch_59p/cls/, 299 classes). M3 S5 (in-place display) may subsume both:
  - (a) webquiz: a deposit dropped for showing nothing loses its paragraph end, so `\AtBeginDocument` text and the
    document's emptied `\maketitle` center run into "Body text." in one `<p>`. In pdflatex the center ends the paragraph.
  - (b) tudaleaflet: a kept replay of bullets and rules with every field emptied, because a bullet counts as ink.
- **2301.13443 tmlr.sty:** `\name … \\ \email\vspace{2pt} … \\\vspace{2pt} \addr $^{1}$Texas A\&M…` — the `\addr`
  institutions become creators (pre-existing). The repro needs the paper's tmlr.sty. PAYLOAD.

**Listings**
- **2605.03143:** 1 of 2 leading spaces is lost before an `@\tikzmark{…}@` listings escape. Mechanism unknown
  (scratch_59s/listings_issues/2605.03143). PAYLOAD.

**Sweep #148/#149 side findings (re-probe each)**
- **(a) Converter internals in Math `tex=`:** `\lxSVG@transformcm` / `\lxSVG@begingroup@{transform=matrix(…)}` leak in
  the mhchem and zx-calculus manuals (s148).
- **(b) Dimensions leak as text** in 7 s148 manuals: fncychap "24pt 28pt", pgfornament-han-doc, latexcheat-esmx,
  pldocverb, biblatex-gb7714-2015, nathguide, floatrow-rus. 5 are genuine per P0 r5.
- **(c) `\divide` by 0:** mathfam256, scsnowman-sample, bxbase-ja and chemobabel gained
  `Error:misdefined:0 Illegal \divide by 0` from s147 to s148.
- **(d) Inline-block widths:** pgf-interference has 8 inline-block widths going 1225.2pt → 0pt in s149.
- None of these was checked in agent_reports/2026-10-11_sweep149_triage.md.

**Repro harness (input for row T1)**
- **33 GREEN repros fail their `% expect:`** in the 2026-10-02 expectation check
  (`~/data/pk_agents/main/scratch_repro_sweep/{expect_all.tsv,green_fails.txt,red_meets.txt}`):
  - babel poly/sysengine junk before Latin;
  - blx_printbibliography_sbl/datainherit without `<bibliography>`;
  - blx_citechain `\citeshorthand` empty;
  - clefval `\csname` value;
  - isomath `\vectorsymbol` not Math;
  - pgfmath stray "1.0";
  - beamer size9/colorbox/`circle]`;
  - labelformat without tag;
  - ryethesis without titlepage;
  - ejpecp logo math;
  - kotex U+02D9;
  - ctex `\draw_linewidth:n`;
  - montex ₮;
  - picture_direct_tcolorbox;
  - examdesign "True".
- **5 RED repros meet their line:**
  - math-parse differential_needs_its_integrand and product_before_a_big_operator;
  - calc_scbox, multicols_afterpackage and xetexprobe_xevlna, which are SHARED pins and become CONTROL.
- **`tools/perfect_kernel/repros.sh`** `errs()`/`first()` read the class with `[A-Za-z_/]+`, so `Error:I/O:` counts
  (fixed 2026-10-17).

**Stability (STABILITY_WITNESSES.md watch list)**
- **Unreproduced segfault:** 2310.12904, once, in the 65e r3 review.
- **Intermittent SEGFAULT under host load:** 64zf-rel on couleurs-fr-doc-prefix, the 65a binary on eigo. Standalone
  reruns are clean.

**Queued studies (main-session queue, 2026-10-17)**
- **70c:** done on pk/70c (OXIDIZED_DESIGN_DIVERGENCES #750; the 70c bullet below).
- **rc_harness:** re-open every "discount" or "harness limit" row: mnras→atbegshi 63, bull-ppt 98, mathalfa 25, the
  rc_struct2/3/4 harness papers, and row G's clusters.
  - User ruling 2026-10-17: TL 2025 build failure means skip the PDF checks only; there is no discount.
  - So row G's "Faithful (pdflatex errs too)" clusters are targets: ctex fandol 107, l3backend twice 71, acro `class`
    52, `\DeclareMathOperator{\free_var}` 155, `\verb` misuse 183, JINST.cls under TL 2025 39.
  - So are mathalpha's old names `\mathbcal`/`\mathbscr` (25 papers; mathalpha.sty:1107 defines them only under
    `oldbold`).
  - Each needs a check of the XML content against the `.tex`.
- **rc_struct5 kernel batch (Z1 V1 C2 K2 D3 D4) and structure batch (K1 A1 G1 F1)**
  (agent_reports/2026-10-17_rc_struct5.md). Main-session rulings:
  - S1: pgfplots `shader=interp` declares the driver capability honestly, so pgfplots takes its own flat-shading
    fallback.
  - G2: glossaries emits definitions for used entries only, as `\printglossary` prints.
  - H2: epsbox — obtain the original source first, else a row.
  - F1: an `[H]` algorithm in an inline box follows the P1 precedent (`ltx:inline-logical-block` around the float).
- **rc_struct6** (briefs/rc_struct6.md; scratch_356a0c47/proj98/rc6_papers.tsv): the largest sole-cause clusters of
  the int20 residual. `_` 59, `\errmessage` 29, `&` 27, Match 23, `\noalign` 21, section 22, `}` 16.
- **patchcmd study** (briefs/patchcmd_study.md; user idea `\lx@patched@<name>`; covers rc_struct5 E1).
- **First-mechanism cascade study:** `\endgroup` 131 any / 5 sole, `\lx@begin@alignment` 54, TooManyErrors 46,
  `misdefined:#` 33 (int19 census).
- **physics `\fbraces`/`\lparen`/`\rparen`** (physics.sty:158, :31-32; witness 2005.03021): the int20 open (d) row.

### Breakage residuals (SYNC row "Complete breakage at 100 %")

The papers the breakage sweeps (brk81, brk86, brk89, brk94, brk96, brk100, brk102; `scratch_356a0c47/brk<NN>/`) left with a missing image or a
dangling `\ref`/`\cite` that pdflatex resolves, once the fixes of 79g–80d landed. Each row: witness, cause, state.

| # | Row | Status |
|---|---|---|
| — | 2201.04974 (cernall.sty + cernyrep.cls, raw): `\institute{\naff{X}{…}…}` is rerouted to the affiliation API (frontmatter_stores.rs), so its rows (`\refstepcounter{affiliation}\label{aff:X}$^{\arabic{affiliation}}$&#2\\`) are digested out of the class's `longtable`: one "Stray alignment" error, the `\label`s land on no element (25 `\aff{X}` = `$^{\ref{aff:X}}$` dangling), the affiliations form an author-less creator, and a mark after the separating comma (`Ann One,\aff{A} Bob Two`) joins the next author's name. Repro: a 10-line raw class with that `\naff` and `\@maketitle` printing `\@institute` in a `tabular` (pdflatex "Ann One,1 Bob Two2", the numbered list). 2 of 35,942 census papers use `\naff` | open, FM S2 (from brk94) |
| — | 2408.09583: 13 errors from its standalone sub-preambles `\input{../../preamble/preamble}`, read against the main directory (standalone's `\input@path` is the sub-file's; OD #63) | open (from 80c) |
| — | math-ph0209020: jfa.sty's `nummer` list does `\let\label\bemlabel` in each `\item`, an aux-only `\newlabel` write (3 of 300 sampled `\newlabel` users write it from their own `.tex`) | open, low (from 79j) |
| — | 0705.0608: easyeqn's `{EQA}` loses its `\label` and number, even alone (2 census papers) | open (from 79u) |
| — | 2410.10450: `\renewcommand{\description}{…}` used as a value in math; OD #500 keeps an environment's begin macro locked | awaits a ruling (from 79u) |
| — | A kernel command newer than the paper refuses the paper's own `\newcommand` of it, as pdflatex 2025 does ("Command … already defined"; the arXiv PDF was made with the kernel of its day): 1012.2852, 1102.2873 and 1307.5170 (latex.ltx:14983 `\NewDocumentCommand\Ref`, a 2010–2013 `\newcommand{\Ref}`; 1307.5170's `\Ref` = `\Phi` in `$\Ref$` takes the closing `$`, 37 errors, two section labels past them lost), 1308.3100 (latex.ltx:16409 `\DeclareRobustCommand\clap[1]` against the 2013 paper's `\newcommand{\clap}{\mbox{$ curl \mkern -23mu / \ $}}`: the kernel's one-argument `\clap` takes the `}` of `\stackrel{\circ}{\clap}`, 97 errors and a Fatal; 1 of the 70 census `\clap` users defines it so, 21 more `\def`/`\renewcommand` it and are fine); RULED 2026-10-25: no `\newcommand` exception — such papers are converted, long term, in a compatibility mode for the TeX Live of their year, from legacy-TL dumps (`docs/parity/DUMP_DESIGN.md` per-TL-year model) | ruled: legacy-TL compatibility mode (from 79w; brk96/brk104 witnesses) |
| — | tikz-timing's `\value{tikztimingtrans}` in an `\edef` before `\newcounter` warns "Counter … not defined": latex.ltx's `\value` is `\csname c@#1\endcsname`, which defines it `\relax`, where ours warns and makes it a register (warning only, no breakage) | open, low (from 79x) |
| — | 1506.05333: no breakage left (79k); its 620 errors come from the shipped pgf 3.0.1a copies meeting our pgfkeys (an E/F item, 1 paper) | open, E/F (from 79s) |
| — | subfig's `\subref` shows the sub-float's refnum ("1a") where subfig prints its `sub@` entry ("(a)", starred "a"): the link resolves (80d, KPE #1172), the text form differs; subcaption's and subfigure's `\subref` share it | open, low (from 80d) |
| — | the brk94 tail (2,000 fresh papers on int94a, `scratch_356a0c47/brk94/`: 61 with breakage), read in full: `classify.py` called 3 OURS (2408.09583, fixed 80c; 2004.00833 and 2507.01293 a stale `.bbl`), 9 ABSENT (a file not shipped) and 49 UNDEF — no `\label`/`\bibitem` of that key written in the source, which a label a macro makes looks like too. Ours among the UNDEF, fixed: subfig `\subref` (1802.05913, 2304.09615) and ctable (1706.01884) in 80d, cleveref's braced comma (2304.09155) and subeqnarray's `\slabel` (1612.09273) in 80f; 2201.04974 above. Not ours: the cited or referenced key is in no `\bibitem`/`\label` the document reads (typos `\cite{MS}` beside `MSj`, `DLZ` beside `DLZ12`, a full-width comma in a `\cite`, a `\label` on a commented-out line, `\hyperref[probMLPS]` with no such label), and the six mn2e page ranges whose `\label{lastpage}` the source never writes. Left: `\pageref{LastPage}` (1010.4352, 2511.10879) — lastpage.sty writes `LastPage`, Perl's lastpage.sty.ltxml and ours label `lastpage` at the end, and a page number has no target in HTML (page furniture); a generic capture of raw packages' aux-only `\newlabel` writes would cover the next subeqnarray-like case (math-ph0209020's jfa.sty is one) | open, low (from brk94) |
| — | the brk96 tail (2,000 fresh papers on int96a, `scratch_356a0c47/brk96/`: 59 with breakage; 12 OURS, 45 UNDEF, 2 ABSENT). Fixed: longtable labels and autonum (80g: 1905.00606, 2203.12360, 2211.06081), `\newlabel` records and theoremref (80h: 2503.03625, 1608.05314, 2608.10941, 1004.2872, 0902.1427, 1211.4329), acronym `[smaller]`/`\acro` (80i: 1806.02261), caption's `\captionbox` over a class's box (80i: 2303.09686), nicematrix's `\tabularnote[label]` (80i: 2602.00629, 54 errors and every section after the table → 0), `\pdfstrcmp` on shown token lists (80j: 2006.14937's datatool Fatal), a binding's guessed theorem that refused the document's `\newcommand` (80k: 2606.17122, Fatal 101 errors → 0), a longtable's macro-built label key (80k: 1703.09144, 17 dangling → 0), a `\cref` list held in an expl3 sequence (80k: 2108.04620, 12 dangling → 0). Not ours: 1102.2873 and 1308.3100 (a kernel command newer than the paper, the row above), 1811.07195 (no `\label{Principal}` in the source), 1210.0342 (pretex `units.sty`, ruling H1), 1207.2995 (`\pageref{last@page}`, page furniture), 1806.02261's `carpenter2016stan` (stale `.bbl`). Open: 2202.08157 solarphysics.cls renews `tabular*`/`\tabular`/`\endtabular` at `\begin{document}`, where our `\tabular`/`\endtabular` are locked and `tabular*` is not (Perl alike), leaving a mismatched pair (1 census paper); theoremref's `\thnameref` prints "?THM?" (its record needs theoremref's `\@thm` patch; 1 census paper); 2605.27097: siunitx + etextools under `--preload=ar5iv.sty` give "Expected opening '{'" at `\begin{document}` (`\usepackage{translations}\usepackage{etextools}` with the preload reproduces, etextools' `\DeclareCmdListParser\listloop{|}` replaces etoolbox's `\forlistloop` with its own `\forlistloop\list\do{…}` syntax, which translations' `\AtBeginDocument` `\dolistloop` then misreads — pdflatex errs alike on translations + etextools (101 errors), and is clean on siunitx + etextools only because its dictionary list is empty, where the preload's is not; pre-existing on int96a, hidden while autonum was raw-loaded; 5 census papers — 3 etextools, 2 autonum + siunitx; package conflict, low); 1406.0089: the paper's `\newcommand{\part}{\mathrm{part}}` is refused because our pool defines `\part` (siamltex.cls defines none; pdflatex accepts it), so its `\ref`s to the math macro's labels dangle — 1 of the 4,056 census `\part` users | open (from brk96) |
| — | the brk100 tail (2,000 fresh papers on int100c, `scratch_356a0c47/brk100/`: 78 with breakage; 17 papers with OURS keys, 101 UNDEF, 45 ABSENT — every missing image a file not shipped, every dangling cite a key no `\bibitem` holds). Fixed (80l): siunitx's unit commands are its own (2409.01115's `\tikzmath{\yb = .6;}`, 1,001 errors → 0, KPE #1181), aa.cls v9.1's `\longtab[opt]{body}` keeps its body (1811.02197's three tables, 3 dangling → 0), a `\label` after an eqnarray's last row (1206.1393, KPE #1182). Not ours: 0802.3014 (pretex `units.sty`, H1), 1601.01592 and 1404.1288 (`last@page`/`LastPage`, page furniture), 2206.03178 and 2312.13303 (their appendices' `\input` is commented out: `classify.py` read the commented line), 2010.15725 (`\externaldocument{supp}` without supp.aux). Open: the Fatal papers, whose \refs dangle past the stop — 1109.4916 (`\else`/`\fi` with no conditional, line 861), 1309.7562 (Missing `}` then 99 Missing `$`, tertiaryCS.tex:263), 1611.01788 (a pgf load error at pgf line 14, `\pgfkeys@firstoftwo` undefined), 2105.05071 (`\tikzmath` `function`/`for`/`integer` in abrc.tex: "File ended while scanning use of `\tikz@math@@getmeaning`"), 2106.15861 (tikz keys `/tikz/diagram`, `/tikz/objects` unknown), 2111.06645 (a readBalanced run-out in an anonymous string), 1501.04517 (71 `_`/26 `^` errors); 2009.11389 (a minted v2 frozen cache, `_minted-main/listing3.pygtex`, whose `\inputminted` source is not shipped: the `escapeinside` `\label{lln:eot_tapa}` only in the cache) | open (from brk100) |
| — | the brk102 tail (2,000 fresh papers on int101a, `scratch_356a0c47/brk102/`: 71 with breakage; 9 papers with OURS keys, 124 UNDEF, 6 ABSENT — the missing images files not shipped, the dangling cites keys no `\bibitem` holds; `classify.py` now follows the main file's `\input`/`\include`/`\import` closure, NOTREAD for a label only in a file it does not read, and strips `comment` environments and `\iffalse…\fi`). Fixed 80p (KPE #1187): 1502.00944 — a document redefines a `\newtheorem` environment's start macro (`\let\@nameuniq\nameuniq \def\nameuniq{\@nameuniq … \label{nameuniq}}`); LaTeX's `\begin{nameuniq}` calls `\nameuniq`, ours runs the theorem environment and never the redefinition, so the label is lost (needs `\begin{X}` to go through a document-redefined `\X`); 1504.08100 FIXED 80n (KPE #1183: a column end met while a false branch is skipped ends the cell); 1811.08580 — amsart's `\address{\textsuperscript{1\label{1}}…}`: amsart typesets the stored addresses at the end, where the labels run, ours drops a `\label` in stored address text; 1012.2852 (a kernel command newer than the paper, above). Error papers, labels past their errors: 0709.4185 (`\errmessage` unmatched right delimiter, 92), 1203.4722 (readBalanced run-out, 10), 1707.08163 (Extra `\right`, 10), 1211.3143 and 1710.02796 (Fatal: extra `&`, `_` in text) | open (from brk102) |
| — | the brk106 tail (1,200 fresh papers on int102a, `scratch_356a0c47/brk106/`: 38 with breakage; 6 papers with OURS keys). Fixed 80o: 1707.09045 (iucr.cls's `\hcaption`, latexml_contrib iucr_cls.rs: 0 captions → 13). Dismissed: 2402.06576 (stale `.bbl`, ruling list). 2204.07665: the paper calls `\maketitle` twice (lines 68, 83) and writes `\keywords{\small{ … }` with one `}` short after the first; amsart's `\maketitle` lets the topmatter commands `\relax` (`\@cleartopmattertags`, amsart.cls:620-629: `\keywords`, `\subjclass`, `\address`, `\email`, `\maketitle` …), so pdflatex typesets a stray open group as body text with no error and keeps `eqn:First`/`jmp1`; ours keeps `\keywords` a frontmatter reader after `\maketitle` (keywords markup for the common post-title placement), whose short argument runs into the `\par` (1 error, the two labels inside it lost). FIXED 80q (ruling 2026-10-25: keyword markup wins, error-free where pdflatex is; KPE #1188): such a call whose short argument would run into a `\par` takes pdflatex's `\relax` reading. Fixed 80p: 2509.20478 (`\begin{X}` follows a document-redefined `\X` of a `\newtheorem` environment, KPE #1187: 4 errors → 0, 5 dangling → 0, the four restatements back), 2305.01517 (amsmath's `\collect@body`, KPE #1186: 101 errors and a Fatal → 0), gr-qc9505014 (`\everypar` ahead of a horizontal command, tex.web §1090: 101 errors and a Fatal → 33, 0 dangling; residual 31 `ltx:p` in `ltx:XMArg` from its Maple `maplelatex` blocks, and the unshipped psfig.sty's `\psrotatefirst`) | open (from brk106) |
| — | the brk104 tail (1,200 fresh papers on int101a, `scratch_356a0c47/brk104/`: 44 with breakage; 5 papers with OURS keys). Fixed 80n: 1504.08100 (brk102; KPE #1183), 2305.16369 (`\maketitle` calls a redefined `\twocolumn`, KPE #1184), 2607.15705 (acronym's protected commands in an `S` cell, KPE #1185). Dismissed: 2306.09209 (the shipped `.bbl` lacks `Leung1978Gaussian`: its `.bib` entry reads `@article{Leung1978Gaussian ,`; stale-`.bbl` ruling), 1307.5170 (`\Ref`, the kernel-newer row above). FIXED 80r: 2510.17333 — under the ar5iv preload the shipped dgruyter.sty (no binding) was read raw and its copy of array.sty's `\@array` plus `\let\@@array\@array` (dgruyter.sty:2003-2046) took over our `\@array`'s `\@@array`; latexml_contrib dgruyter_sty.rs is now a stand-in (`AUTHOR_FILE_STAND_INS`), so the copy's definitions of the pool's names hold only inside its own code (OD #731): 274 errors → 0, 0 dangling; as its `\maketitle` is then the kernel's, the binding declares dgruyter's title-page frontmatter (subtitle, keywords, classification, dated history with dgruyter's labels, communication, dedication, DOI). Residual (TLY-adjacent, DRY): K11's store rerouting (frontmatter_stores.rs `reroute_raw_class_stores`, fired by `\lx@class@loaded@raw` after a raw `.cls`) does not run after a raw `.sty` or a stand-in's copy, so this mapping is hand-written; firing it there would cover a journal style never seen before | open (from brk104) |
| — | An `\xymatrix` entry that opens with `\xy` (`$\xymatrix{\xy *{a} \endxy}$`): 10 errors ("Didn't expect `\else`/`\fi`"), pdflatex 0; `\xy *{a} \endxy` alone and `$\xymatrix{\hbox{\xy *{a} \endxy}}$` are clean. The cell-head look-ahead expands our `\xy` wrapper (xy_sty.rs `\if\inxy@\lx@xy@svgnested\else\lx@xy@svg\fi\lx@xy@original`) inside xymatrix's raw `\halign` and the conditional it opens is lost before its `\else`; a macro opening with `\ifmmode`/`\ifx` at a cell head is fine. Witness 1109.4916 (brk100: `\xymatrix@C=40pt{\xy … **\crv{…}…\endxy}`, an IfLimit Fatal; also in the ams census); `\crv` in 7 of the random 30k. Narrowed 2026-10-26: a raw `\halign` cell keeps a conditional the cell-head peek left open (`\halign{#\cr \if TF\relax\else\hbox{a}\fi x\cr}` and the `\if TT`, `\ifx`, `\iffalse` variants: 0 errors), so the loss is in xymatrix's entry path, where `\inxy@` reads T and the wrapper's `\lx@xy@svgnested` (a `Digested` argument) meets the `\else`. FIXED 82f: the wrapper opens with `\relax`, as its `\endxy` does (the peek stops there; 1109.4916 and 1611.07444 0 errors) | fixed (82f) |
| — | A paper that ships its own old pgf tree (pgf.sty, pgfkeys.code.tex, pgfsys/pgfcore `.code.tex` beside the main file: 1405.2249, 1701.01314, 1602.06284, 1611.01788 — the `\tikzmath` A/B set's four worst, 140–1,001 errors; 17 census papers ship pgf.sty): pdflatex reads the shipped copies throughout, consistent among themselves; here the pgf bindings' raw loads (`InputDefinitions!("pgf"…)`, `"pgfkeys.code"`) find the paper's copies first, so the old pgfsys meets our native pgfkeys, written to the modern contract — `\pgfkeys@firstoftwo` undefined at pgfsys.code.tex:16, "Paragraph ended before `\next` was complete" at pgf.sty:14. A binding wins over a shipped namesake (ruling 2026-10-17 H1), but here its raw TL files are the binding too, and their own `\input`s resolve to the paper's copies: it needs a file-resolution rule (the pgf family's files from the installed tree). Low: ≈150 papers arXiv-wide | open (from the int101a A/B) |
| — | The ams shadow census's Fatals (3,000 seeded amsart/amsproc/amsbook papers on int110h, `fms_ams/c110on`, 2026-10-25): 14 of 2,973 converted. Fixed 81b: 1501.00090 (an author's `\def\null0{…}` run in every `\section`'s autoref tag). Fixed 82c: 2002.09653 (an xargs optional-argument command expanded inside ifthen's `\xdef`). The other 12 Fatal the same on int90a (none a regression, none the shadow's): pushback-limit loops 1108.5964 (pdflatex on TL 2025 dies too, "TeX capacity exceeded": the 2022 kernel's `\__hook_toplevel class/amsart/after` replaces amsart's token-register `\markboth` with `\mark_insert:nn`, which expands svn.sty's self-referencing `\SVNDate` — the paper is of TL 2011, the legacy-TL ruling's ground, SYNC TLY), 1301.4518 (fixed 82d, a LaTeX picture inside PiCTeX), 2006.16998 (CJK characters made `\def`-like author macros, `定苯#1(#2){node…}`, 128 errors before it: a cascade); conditional-limit loops 1109.4916, 1611.07444 (both fixed 82f, an xymatrix cell opening with `\xy`); too many errors 1309.7562 (fixed 82g, a display's `$$` over an open group), 1312.5793 (fixed 82h, `\newcommand{\cs[5]}`), 2309.17381 (fixed 82i, `\pdftexbanner`; 42 errors of other kinds left), hep-th9403189 and math9406229 (AMS-LaTeX 1.x papers: `\begin{Sb}` in an `align*`, an environment amsmath 2.0 dropped, so TL 2025's pdflatex errs too — the legacy-TL ruling's ground); 2309.12794 out of memory (fixed 82j, `\usepackage{graphics/graphicx}` raw over our graphics binding); 1111.1264 a LibXML abort (rc 134; int90a "failed to create element td"): its 168,163 lines are tables of 8,595 lattices, the first 60,000 lines alone 5.9 GB RSS for 102,585 cells (≈ 57 KB a cell, 72 s), so the whole passes the 8 GB cap and libxml2's allocation fails, then the process aborts instead of ending on the Fatal — a memory lever for the pre-rerun pass (task #346) | open, E/F |

### Archived-narrative residuals (digest 2026-10-23)

The open items the batch and integration narratives 63a–int73 named ("Residual:", "Open:", RED repros, "follow-up", rulings
awaited) when they moved to [`archive/SYNC_SESSIONS_2026-10.md`](../archive/SYNC_SESSIONS_2026-10.md) § "Moved 2026-10-23": 464
extracted, 292 still open (74 fixed later, 78 covered by a live row, 10 accepted by a ruling, 10 not open items), merged
by mechanism into the rows below; each status names its source batch and digest tag. Math rows are listed, not worked
(parked, user directive 2026-10-02). Rows that awaited a ruling (FM-6, FM-13, FM-14, FM-15, FM-24, FM-31, BIB-5, BIB-9, KRN-7,
KRN-15, KRN-17, KRN-28, KRN-40, CLS-36, REF-6) were decided 2026-10-28 by the user's difficulty rule: easy, pragmatic
improvements in scope, high-difficulty recovery deferred with witnesses (`../parity/DEFERRED_FAMILIES.md`). Keyword-mined: an item stated without any open-item word can be missing.


#### Frontmatter / FM S2

| # | Row | Status |
|---|---|---|
| — | `$^{*}$` the kernel shows itself (keepsup, an e-mail line) keeps ASCII `*` where pdflatex prints `∗`; `settle_name_marks` (base_utilities/frontmatter/insert.rs, OD #1061). Witness 1910.00401 (probe hb) | open (from 65e; digest FM-1) |
| — | titling `\theauthor` empty under llncs, acmart, elsarticle, svjour3, aastex: their `\author` stores no `\@author` and calls no slot. RED `package-bindings/titling_setter_llncs` | open (from 65z; digest FM-2) |
| — | authblk internals papers' `\affil` copies read are not kept (`\AB@las`, `\AB@au@str`, `\AB@thenote`), and an `\affil` copy's extra text (an `\email` written to `\AB@affillist`) is not in the frontmatter | open (from 65z; digest FM-3) |
| — | IEEEtran author pre-scan: the empty affiliation contacts (2606.17718; `ieeetran_authorrowbreak_leaves_no_empty_affiliation`) are dropped since 83b (an empty contact is no contact); still RED `sectioning-frontmatter/authblk_ieeemembership_after_comma_affiliation_twice` (IEEEtran + authblk) | open, part fixed 83b (from 66f, 62zt, 62zk; digest FM-4) |
| — | a `\par` in a frontmatter note pulls the formula after it into the styled text before it (`\lx@add@frontmatter{ltx:note}{{\bfseries Head:}\par\noindent $x$ -- v}` → `<text font="bold">Head:<Math/></text>`); kluwer's "Nomenclature:" heading (kluwer.cls:958-960) run in. RED `sectioning-frontmatter/frontmatter_note_par_then_math` | open (from 67y; digest FM-5) |
| — | a creator's fuzzy name label keeps the commas of its shown marks (`Simon Lepage1,2` → `fuzzy:Simon_Lepage1` + a stray `2` that requests a shared mark's affiliation): 2508.03934 (David Picard loses LIGM), jheppub 1912.00557, svjour3 1810.10167; base_utilities/defs/author_macros.rs, Perl Base_Utility.pool.ltxml:870-876; needs one rule (shown marks as the requests for labelled affiliations) — **ruling pending**. RED `class-bindings/gretsi_v13_shared_mark_affiliation`; quality ledger rank 93 | decided 2026-10-28 by the difficulty rule (user): IN SCOPE — shown marks are the requests for labelled affiliations (from 68k, 77t (93); digest FM-6) |
| — | the kernel's cautious name split keeps as one creator a names line holding `\footnotemark` (math0211283, math0301047, math0304096, math0405036), `,\ \&\ ` separators (math0408166, math0410384) or a `\footnotetext` in the list (0711.1928 + 6) | open (from 68r; digest FM-7) |
| — | AMS-TeX author block: `\thanks…\endthanks` inside `\author` is garbled ("Ann Oneartially supported." + a note "P"); `\footnote""{…}` is a "”" note and a paragraph (math0207223); an `\hbox`/`\vtop` author layout gives `<p>`s inside the personname (cond-mat9911046) | open (from 68r; digest FM-8) |
| — | a mark after a comma and a space (`\author{S. G. Claudepierre, \altaffilmark{1,2} S. R. Elkington, …}`) goes to the next name (kernel author split). Witness 1010.3998 (aguplus) | open (from 68x; digest FM-9) |
| — | fms1 residual missed lifts r7, r8, r14, r15 (finding 6, OD #715); `\hypersetup{pdftitle=\@title}` records RDF `dcterms:title` as the literal `\@title`, and our `\pdfstringdef` is a `\gdef`, so a copy made before `\maketitle` empties the store (Perl the same) | open (from fms1; digest FM-10) |
| — | cmfne.cls (2210.02246): an empty `<para class="ltx_align_left"><p><text xoffset="36.0pt"/>` before the TOC since 74a — the class's `\@maketitle` finds `\abstractbox` non-void after the begin-code replay (cmfne.cls:777-791); no content lost, root cause open (low, one paper) | open (from 74a (d); digest FM-11) |
| — | a class `\gdef\Title{#1}` stored by a refused `\title` and printed by the document renders empty (int26 review probe p2; re-measure since the replay runs the setter before filing as silent loss) | open (from int26; digest FM-12) |
| — | a heading below section level inside an abstract stays inside it (OD #755's ruling covers section level only) — **needs a ruling** | decided 2026-10-28 by the difficulty rule (user): ACCEPTED as is — a heading below section level inside an abstract stays inside it (from int26; digest FM-13) |
| — | a class setter that stores into the kernel's `\@author` (jfpc.cls:188-191 builds `\def\@author` from its stores, 1503.05530) — **ruling needed** before the 75a generic off-table-store follow-up | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 75a; digest FM-14) |
| — | vmsta 2018+ `\author@optarg` records each author under a `\csname`-made name and its list holds names, so #759's "holds the argument" test misses it; once #757 replays its `\maketitle` the author line, a duplicate of the creators and the e-mail line twice print (1806.03850, 1810.09667, 2012.03249) — **NEEDS A RULING**; vmsta2's local `\author` redefinitions under the lock (deferred, 1 paper) | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 75a (e), 62zj; digest FM-15) |
| — | in a labelled block a name whose only mark is a footnote symbol continues the line before it (`Bob Baker$^{2}$\quad Cat Cole$^{\S}$`, base too); a comma-only mark between two names leaves one creator (1312.1414's shape) — FM S2b | open (from 78m; digest FM-16) |
| — | iopart_support/jpconf routing: an `\address` of an unmarked block goes to the last author (1110.0674), an e-mail no name spells to a nameless creator (1309.7930, 1510.00572, 1609.09832, 2111.06834), a `\boldsymbol` in a mark (2010.05094) or a `\label` in an `\address` (2211.03667) leaves the mark unanswered | open (from 78m; digest FM-17) |
| — | `\fnsymbol` (Perl's table) prints "∥" where `\@fnsymbol` prints "‖" for 6 (output; the FM S2a.2 r7 lexer reads both) | open (from 78o; digest FM-18) |
| — | siamltex1213 (a raw class) marks its title as body | open (from 78o; digest FM-19) |
| — | e-mail placement residuals: an `\ead` inside an `\address` takes the address's labels (1205.6797, 1607.05491); name keys drop `\l`/`ø` (2212.09776 `inalecz@`, 2205.06148) and read no split surname (1911.06133 `ledou@` for Le Doussal); an address spelling two authors equally goes by order or to the block (1710.06069 `sjkim0305@`, 2607.04241) | open (from 78f; digest FM-20) |
| — | OD #809 residual: notes apart from the names get no counter number (probes a2, a4b) | open (from 78f r3; digest FM-21) |
| — | unanswered-label order after a note mark (OD #881); the decided Warning for a non-number `[<n>]` is not landed — 15 of its 19 census papers are PASJ papers whose class reads the mark as text, the counter-definition rule is open (row 596, 78u report) | open (from 78u; digest FM-22) |
| — | sig-alternate `\alignauthor` gaps — the residual (the rehearsals' four held errors fixed by Z14, 1102.4021 0 errors with the switch off and on (`LATEXML_FM_EMIT=2`, since deleted) on MV1; 1611.03298, 2208.01741 by the same mechanism, not reconverted; the row verbatim in [`../archive/SYNC_SESSIONS_2026-11.md`](../archive/SYNC_SESSIONS_2026-11.md)): 1609.00045's first `\affaddr` line joins the last name; names parted only by spaces and marks stay one creator (1608.06253) (DIVERGENCES #445) | open (from FM S2a.1, 62m) |
| — | hand-written line labels (`1-`, `1.`) stay unread — **pending a user ruling** (0903.2366, 2303.09899; astro-ph0202139's `1. Chester F. Carlson Center …` under `Joel H. Kastner$^1$`, read since 82s as an unmarked line, every name's of the run, as today's) | decided 2026-10-28 by the difficulty rule (user): IN SCOPE — a hand-written `1.`/`1-` at an address line's start is its label (from FM S2a.2 r3; digest FM-24) |
| — | **output losses found by the shadow** (not fixed, shadow only): an ORCID link set in a name's superscript is lost (`Zhiyuan Yao$^{\orcidlink{…}}$`, 2208.11385); a `\thanks` inside `\vphantom` after a block's last address is lost (2406.07529) | open (from FM S2a.2 r5/r6; digest FM-25) |
| — | shadow residuals: jpconf's `\footnote[<n>]` sets the counter where the rehearsal's binding does not; a homepage no name's spelling reaches stays in its note (1401.0489 `~laci`); name edge glyphs the split leaves (0806.2911 `∥`, 0907.1243 `⋄`, 2311.00652 `|`, 2407.21626 `:`, 2511.07187 `--`, 2511.18580 `⋅`); classes of 1607.07280, 1911.11496; r9: 1903.06934's nested `\IEEEauthorblockA` entry read whole as one affiliation where today's has the nested calls apart; 1910.01401's ORCID printed beside the name and in its note (the shadow's two copies; today's one, in the block); 1607.00911's `\href{mailto: edremets@…}{* edremets@…}` line an e-mail the owner chain reads among the row above only (the block's; the PDF's `*` on Dremetsika) | open (from FM S2a.2 r7/r8/r9; digest FM-26) |
| — | llncs: a `\texttt{ann@x.org, bob@x.org}` line under the names makes two creators (L8); an `\inst` list's line under the names is a creator (L11) | open (from 77t; digest FM-27) |
| — | **design row — the resolver's annotation model** (user question 2026-10-26): an entry shared by N names is N `Assoc` copies (`attach(owner: Option<usize>, …)`, resolver/mod.rs; `places` tracks the copies), and an owner is one creator or the block — "every name of the run/column", the title (82m) and a collaboration are expanded to creators or forced into the block, and each layout shape is its own path (`row_above`, `run_above` 82r, `entries_of`, `trailing_entries`, the grid). Proposed: an entry id and an owner set (creators, run, column, block, title, named group), expanded to per-creator copies only at the XML boundary; the comparator compares entries with their owner sets. The **group-level labels' markup is ruled** (user 2026-11-01, FIDELITY_CHARTER §4): a per-author `contact role="collaboration"`, aastex's `\collaboration` — FIXED in today's reader 97d (OD #946): `(The Nearby Supernova Factory)` under all names (1511.01102) each name's, `J.~Zapatero$^{5}$ (The MAGIC Collaboration), …` (0910.4381) the 144 names' before it; the reading (resolver/lines.rs `is_collaboration`) still reads a listed team as an author. The owner-set model stays open. After the aas gate | open, design (from 82r; markup ruled 2026-11-01) |
| — | **written-family writer gaps** (82w, guards say so via `tuples_held`): today's one contact not cut at a `{\,\!}^{2}` mark (fms2a2r4 `spacing_before_a_mark_parts_the_entries`, 2112.13115 shape); r5 `group_lines_and_an_institutions_address` (names differ; the re-part declines an institution read inside one personname, amsart's `Cat Cole, Pforzheim …` — 94a r2, OD #928); the re-part's residuals (94a r2): the old reader parts `[for the C and D groups]` at its "and" (square brackets; the reading does not, so the re-part declines); (94a r3, declined on doubt, today's kept) a full name before an institution word made no item (`John Hopkins, Johns Hopkins University`, `Ann Able, Max Planck Institute`: person or place, the page does not say), a name holding an `\orcidlink` or `\href` not re-parted (the cut name keeps the link the reading makes a contact: 2502.11619's honest merged_creators Error), a reading e-mail item today's joins with other text (2609.25685, its merged_creators Error); a line under the name opening "for the … Collaboration" across `\\` is an affiliation (`Ann Able\\ for the ATLAS Collaboration \and Bob Baker`; 1502.03246's own line is the name's remark); legend lines no `classify_thanks` word names (`‡ Project Leader.`, `⋄ Work completed during an internship …`, 2606.01230) are written as the marked names' affiliations, not notes; 2109.05016's reading keeps `Charles University` a creator (today's three such creators, now one); 2111.14566's joined address list is every author's (its marks unanswered); an in-name `\affiliation{…}` line of addresses alone stays in the made affiliation (2107.11510, asme2e); one unmarked `\affil{…}` inside `\author` under three names is the last name's (`owner:adjacent`, 2508.18432; today's put it in that name); llncs's `\footnotetext` after `\maketitle`, the name's note by its mark (r5 `a_footnotemark_inside_a_mark_is_its_own`, 2404.09857; written family since 92c): today's note sits outside every creator, which no operation moves; the kernel family's (93a, OD #925): the creators' names the old reader parted otherwise where the reading does not refine them or what it builds does not read as the reading (`declined: the creators' names`; the re-part, 94a OD #928, writes the rest — 1909.05311, 2609.32870 written; left 2405.08158, 1602.05576, 1304.1574), an entry a line under it continues or whose mark trails it, not cut (`plan::cut_block_lines` takes one-line entries opened by their mark; 0910.1372, 2306.05363), a `\footnotetext` note today's leaves outside the creators (2504.14717); the lexer/resolver guards of kernel shapes run under `batchfms2a1::reading_only`. The paper keeps today's XML | open (from 82w) |
| — | frontmatter test audit (user 2026-10-26; `audit_fm_repros.tsv` in the job tmp): of 878 frontmatter repro guards 69 PARTIAL, 4 WEAK, 22 GREEN repros without a guard, 4 guards pinning other than their `% expect:` (`author_svjour3_and_piece_splits` a nameless 4th creator; 77p `author_email_sequence_*` stale expects under R10; 58 `marked_store_affiliations_without_author_marks` unasserted) — the observer guards' 11 PARTIAL are fixed (49dc1b6597) and every written-family guard checks the XML (82w) | open (task #391) |
| — | an unlabelled line of addresses beside text that reads as no institution (`Corresponding author: ann@x.org`) keeps its addresses alone in the reading (`place_line_contacts`); an institution line beside its address keeps its text since 82s | open, low (from 82s) |
| — | `\author{A (1) and B (2)}` with parenthesised marks stays one creator | open (from 67b; digest FM-28) |
| — | per-author marked-affiliation linking still open: revtex all `\author`s then `$^{a}$`-marked `\affiliation`s (2011.01984, 2301.08449; OD #459) and OD #459's open REDs (shared-label names on own lines, unanswered labels, "and"-joined marked names, name-shaped affiliations at an `\and` group's head, stacked unmarked names, amsart `\address` after a split `\author`, glued initials) | open (from 63g, 63e; digest FM-29) |
| — | RED `sectioning-frontmatter/affiliation_line_inner_superscript_is_its_text`; svjour3 REDs `svjour3_name_only_piece_shares_the_next_institute`, `author_svjour3_mbox_list_splits` (`author_collaboration_name_with_and_stays_one` GREEN since TEAMAUTH, a row of `perfect_kernel_batchteamauth`); svjour3's empty creator for an unmarked `\institute` with several authors (sv_support) | open (from 63i, 63h, 68k; digest FM-30) |
| — | TEAMAUTH: a team in its own `\and` column with a line under it stays rc6's affiliation on the persons — `\author{Ann Able \\ CERN \and the GAPS Team \\ Fermilab}` one creator, `\author{Ann Able \and Bob Baker \and R Core Team \\ CERN}` the team and CERN both persons' (rule 7 keeps CERN off the persons' column); RED `author_team_own_column_line_under_red` (review shipreview4b S2; equal to rc6) | open, v0.8.1 |
| — | neurips: a camera-ready workshop paper's workshop name is not output (no venue note of the binding's own; DIVERGENCES #448) — **a workshop-only note awaits a ruling** | decided 2026-10-28 by the difficulty rule (user): IN SCOPE — a workshop paper's workshop name is a venue note (from 62s; digest FM-31) |
| — | a raw `_` in an e-mail (`\lx@add@email`) prints OT1's dot accent (catcode-12 `_` in roman OT1; classes setting the address with url.sty/typewriter/T1 need the binding to say so); math-mode `^`/`_` in 2609.13401 | open (from 62t; digest FM-32) |
| — | `\thanks` legends: RED `thanks_with_several_legends_goes_to_each_legends_authors` (2609.39576); RED `author_symbol_legend_line_links_its_starred_author` (a `$^*$Corresponding author` line continues the affiliation before it — `rewrite_symbol_superscripts` makes the `$^*$` visible before the split; Perl links it); RED `author_concatenated_digit_marks_link_each_affiliation` (`$^{23}$` for affiliations 2 and 3, 2609.37343) | open (from 62zq, 62zp; digest FM-33) |
| — | a block-wide `{center}` followed by more tokens (`\begin{center}Ann \and Bob\end{center}\thanks{…}`) is not unwrapped, its authors kept together | open (from 62zt; digest FM-34) |
| — | raw-loaded copernicus.cls drops `\affil` and its equal-contribution note (typeset only by its non-replayed `\maketitle`, `\citati@nbyarticlenumber`): 2609.05557, 07363, 08383, 12496, 13482, 17175, 21633, 36077 | open (from 62za; digest FM-35) |
| — | revtex supplement: with no heading and no bibliography before the supplement the seal (`seal_digested_frontmatter`, queue_digest.rs) never runs, so a second `{abstract}` replaces the first (synthetic, no reach in 6,000) | open, low (from silent-loss #9; digest FM-36) |
| — | a store that IS handed on reads as empty in the deposit: ptptex/jpsj2 `\@ifundefined{@recdate}{}{(Received\space\@recdate)}` (jpsj2.cls:740-741) leaves an orphan "(Received )" paragraph beside `<date role="received">` (0708.3877, 1203.5392) | open (from silent-loss #23b; digest FM-37) |
| — | pnas-new `\theabstract` (the class's stored abstract; 2602.21299 reprints it) | open (from 68k; digest FM-38) |
| — | inst_support: a second `\author` keeps both (accumulating; pdflatex atlasdoc keeps the last); aamas 1702.08222 E 4 → 6 (`\alignauthor` tabular in `\author`); a copy's `\cal` (svjour3.cls:1145, aamas2017.cls:646) is `font="caligraphic"` L in XML but ℒ in MathML | open (from 72a (h)(u); digest FM-39) |
| — | cjs-rcs `{englishabstract}` (2608.13762) not kept | open (from 68w; digest FM-40) |

#### Floats / panels / graphics

| # | Row | Status |
|---|---|---|
| — | figure-panel wrap for refused caption hoists (task #193): the panel figure inside a `\scalebox`'s `ltx:inline-block` stays schema-invalid (2 jing lines); labels/numbers GREEN 78o (`subcaption_labels_in_scaled_panels_stay_on_their_panels`, OD #853) | open (from 65a; digest FLT-1) |
| — | sectioning units in floats: RED `sectioning-frontmatter/unnumbered_unit_in_float_pins_the_float_id` (Ax1.F1 for A1.F1); RED `sectioning-frontmatter/chapter_star_in_float_is_an_inline_block` (`malformed:ltx:chapter` in report) | open (from 66f; digest FLT-2) |
| — | quote containment: RED `sectioning-frontmatter/subsection_in_quote_in_proof`; a display unit in a quote inside a theorem/proof closes the theorem too (heading, text and proof tail leave it; OD #678); amsrefs `{bibdiv}` in a quote errs (not placed by `adjust_backmatter_element`); a quote holding a bibliography or heading inside a list item or outside its minipage errs | open (from 69a; digest FLT-3) |
| — | the climb's stops are per-tag (list, alignment, float): a box in a `quote` still leaks — the lift moves the insertion point past the open quote and the text after the box escapes it. RED `boxes-groups/bibliography_in_minipage_in_quote_keeps_the_quote`; Perl `floatToElement` restores the insertion point (likely single rule; xebaposter/juradiss hoists must keep working, own A/B) | open (from 62zd; digest FLT-4) |
| — | tabularray `talltblr` caption set at the float's `\hsize`, so a talltblr beside another table is a row of its own (OD #769 residual; `perfect_kernel_batch57::tabularray_tall_table_in_a_*`) | open (from 77k; digest FLT-5) |
| — | subfigure.sty `\subfigure[]{CCC}` drops its "(a)"; a minipage with two `\subcaption`s numbers no panel; RED `captions-floats/subcaption_before_caption_numbers_its_figure` (sub-figures captioned before the figure's `\caption` read "0a"/the previous figure's number; pdflatex "1a") | open (from 77s, 78o, 62zg; digest FLT-6) |
| — | hhline: the guard's `thead` is the header heuristic's — `\hhline{|=|…}` after a header row loses its `<thead>` as `\hline\hline` does (1706.03044, 2207.13493); an `\hhline` longer than the row is silent where pdflatex errs (KPE #1024) | open (from 78c; digest FLT-7) |
| — | 2603.09495's TikZ figure 0.5 % shorter than read raw (226.5 → 225.3pt; caption box label format), 2103.15405 rotated figure `innerdepth` 26.0 → 23.8pt (rev78e finding 11) | open, low (from 78e; digest FLT-8) |
| — | tabularray: a guessed header row depends on the drawn borders (2206.04438 7 → 3 tables); `halign` and inner keys unrendered (`\multicolumn` dropped rules: 2408.02133, 2403.06461); `cell{i}{j}={r=,c=}` spans, `\SetCells`, a row span over a non-empty cell below, a math table's `tex=` after a span | open (from 78p, 78l; digest FLT-9) |
| — | trimclip's PGF fall-back under `[dvipdfmx]`/`[dvipdf]`: adjustbox ships tc-pdftex/dvips/xetex/luatex only, so `\clipbox` becomes an `ltx:picture` (svg:clipPath, text in foreignObject) where pdftex/dvips give `ltx:text` (68h review finding 8) | open (from 68h; digest FLT-10) |
| — | panel-grid evaluation limits: a width macro defined in a group inside the float, a register set in a region of another column setting, `keepaspectratio` with both keys, `\resizebox{!}{h}` (78x residuals) | open (from silent-loss panel grid; digest FLT-11) |
| — | 1404.0027 and 2108.03515 keep a `caption`/`toccaption`/`para` in `ltx:block` error (a figure's) | open (from 74a; digest FLT-12) |
| — | `\multirow{3}{*}{\textsc{X}}` under a size change nests its fonts differently (2509.09853, rendering unchanged) | open, low (from 69a; digest FLT-13) |

#### Numbering / refs / captions

| # | Row | Status |
|---|---|---|
| — | RED `package-bindings/hypertarget_math_anchor_keeps_its_id`: a math anchor's `xml:id` is generated, so `\hyperlink` dangles and the anchor parses as an operand | open (from 66f; digest REF-1) |
| — | autart's caption period sits outside the bold (autart.cls:568-569 `{\bfseries #1.}`) | open (from 67l; digest REF-2) |
| — | 69b's `\lx@robustify@ltxprotect` does not cover `\robustify{\ref}` (a constructor has no `CODE(`/`Stored[` in its `\meaning`): 2205.09799 2 Errors | open (from 70a R1; digest REF-3) |
| — | a heading's `[short]` toc title digests at the heading and raises its errors there (2304.03934, 1 Error; pdflatex 0). Faithful design not built: expand at the heading as `\addcontentsline` → `\protected@write` does, then `defer_print("toc", …)` resolved by every printed contents; `\caption[short]`'s lof copy the same shape | open (from 73b (b); digest REF-4) |
| — | cleveref: a name wrapped in `\text{…}` gives no creftype tag (`\Crefname{figure}{\text{Fig.}}`; 2206.03535's `\cref{fig}` no name); a `\crefformat` for a type with no `\crefname` not modelled (bare number for "prob. (1)"); `\label[type]` in amsmath `align` drops the type with a Warning and gives it to the display in `split` (pdflatex "??") | open (from int35, 77s; digest REF-5) |
| — | cleveref range/list forms: `\crefrangeformat`/`\Crefrangeformat`, `\labelcrefmultiformat`, grouping and range compression of a `\cref` list; a format that computes or makes an object keeps cleveref's default (**ruling question**: typesetting formats at the reference needs post to run TeX); a section after `\appendix` is our "appendix" type where TL 2025's cleveref keeps "section" in `article`; a `\creflabelformat`/`\crefformat`/`\crefmultiformat` set after its target is not seen; a format closing several groups it did not open raises one Error (pdflatex one per `}`) | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 78j; digest REF-6) |
| — | `\label` right after a `$$…$$` in a caption labels the display, not the float (Perl the same); a preamble `\@captype` definition makes every `\captionof` outside floats take that type's options (no corpus case) | open, low (from 77k, 77s; digest REF-7) |
| — | lipics-v2021 `labelformat=boxed`: an algorithm2e caption takes caption's format (rule box, "1 Title") where pdflatex prints algorithm2e's "Algorithm 1 Title" — the word "Algorithm" lost (2002.11064, 1809.08822, 1811.06803) | open (from 77s; digest REF-8) |
| — | OD #784 residual: any `caption3` load before a document's `\usepackage{caption}` keeps the copy's caption. RED `class-bindings/jfm_caption/jfm_copy_caption_package_after_subfig_without_caption` | open (from 78a; digest REF-9) |
| — | appendix refs: a `\ref` to an `\appendix*` appendix prints "Appendix" where pdflatex prints nothing (KPE #1027); OD #793 residual: an IEEEtran `\appendix` followed by a non-printing command or a float | open (from 78d; digest REF-10) |
| — | supertabular's `\tablecaption{…}\label{…}` before the table names the enclosing unit (the binding steps `table` at the table, not at `\tablecaption`; 2103.17127, wrong before and after) | open (from 78p; digest REF-11) |
| — | thm-restate residuals: after a `{restatable}` a `\<name>*` before a later `\<name>` prints the original's number (pdflatex the `.aux`'s); a `{restatable*}`'s equations number on the current counter; a `{restatable*}` no `\<name>` follows prints an empty missing-label reference with a Warning (pdflatex "??") | open (from 78i; digest REF-12) |
| — | footnote symbol machinery: `\setfnsymbol`/`\DefineFNsymbols` stay no-ops (5 of 30k); footmisc `[symbol]` marks from 10 on follow our radix `\fnsymbol`, `perpage` not emulated (KPE #1057; 0807.1434); a `.bib`-only paper's `\bibentry` prints nothing and warns (2512.12049, tufte-book) | open (from 78k, 65z; digest REF-13) |
| — | jfm's appendix `\section*` keeps the equation count ("A 2" for pdflatex's "A 1", jfm.cls:303): the locked `\section` refuses the binding's re-wrap; pinned by `perfect_kernel_batch78q::jfm_section_star_zeroes_equations` | open (from 78q; digest REF-14) |
| — | 78q pre-existing numbering residuals, each its own row: labels after no counter step (`\label{lastpage}`, labels in prose); aipproc `{ltxtable}` label on the section (0810.5501); an unnumbered target's `\ref` text is its title where pdflatex prints nothing (LaTeXML's crossref form); old svjour "Appendix 1" (1109.2662); aa.cls v4.03's "A1" (not followed); report's and article's double-`\appendix` numbering | open (from 78q; digest REF-15) |
| — | a tcolorbox box whose listing numbers its lines keeps the label on the numbered first line (its line number printed) | open (from 78g; digest REF-16) |
| — | algorithm2e: `\Indpp`/`\Indmm` (0.5em) and `\Indentp` not read, a negative offset at the algorithm's level is the margin; `\nlset{text}` lines take no reference form; a labelled line's id is made at its close (out of order); `renumber_algo_lines` restarts each listing at 1 where a paper continues the count (1311.7635); a `\label` after a `\subfigure{…}` group names the figure (pdflatex the section) | open (from 78r, 78t; digest REF-17) |
| — | a `\label` on a `\yesnumber[x]` row names "x" (LaTeX's names the next number) | open (from 78s; digest REF-18) |
| — | tocbibind: `\tocsection` numbers `\tocfile`'s heading in a class without chapters (pdflatex "1 List of Algorithms"; the bibliography's number is OD #620's residual) | open (from 68i; digest REF-19) |
| — | caption residuals: sub-captions keep their packages' formats (general keys do not reach them); `\captionof{subfigure}` in a minipage reads the caption as the sub-figure's width (2002.04564); `\captionsetup[longtable]` not read; `\caption*` takes no font and no text format; a `\DeclareCaptionSubType` after subcaption makes no `{sub<type>}` environment (subcaption.sty:109-111) | open (from 68h; digest REF-20) |
| — | R7 of the rawclasses regression study: caption machinery from class hooks (7 papers; agent_reports/2026-10-15_rc_rawcls_regressions.md) | open (from 67v; digest REF-21) |
| — | RED `\caption[<number>]` (62l) | open (from 62l; digest REF-22) |
| — | class caption residuals of 78y: IEEEtran's `captionsoff` (captions kept) and caption sizes; ieeetaes/ieeeaerospace/ieeeojcsys/smc_ieeeconf take IEEEtran's format unverified; acmcp untested; float.sty's plain-style text after a stray space without caption (Perl float.sty.ltxml:52) | open (from silent-loss caption-separator row; digest REF-23) |
| — | `\@makecaption` from a paper's own hangcaption.sty (interact 2208.03568, svjour3 1702.06262: G1) | open (from 68k; digest REF-24) |
| — | 78s residuals: 2411.16612's apxproof headings (R12); a float.sty float's `autoref` tag under hyperref holds an empty `<text>` (base too); under floatrow a float.sty listing's tag closes with a space (2206.08452, PDF "Listing 1:"); raw minitoc's end-document hints leave an empty `ltx_noindent` paragraph (2512.16676) | open (from 78s; digest REF-25) |
| — | algorithm lines: `{quote}`/`{center}`/`{flushleft}` end no algorithm line (the text after them stays on their line); a statement inside `\href` breaks inside the link (`ltx:ref` does not auto-close) | open (from 62d/62e; digest REF-26) |

#### Bibliography

| # | Row | Status |
|---|---|---|
| — | a `.bbl` call of a raw class's `\doi` adds a second DOI pubnote (1710.01977) | open (from 65m; digest BIB-1) |
| — | RED `package-bindings/biblatex_natbib_capitalized_cite_commands` (`\Citet` undefined; blx-natbib.def:49) | open (from 66f; digest BIB-2) |
| — | a deluxetable inside `thebibliography` (0908.4271, 12 → 13; the 68y review's bibitem-in-td class) | open (from 68z; digest BIB-3) |
| — | 70c bibitem-label rows: (a) pasj01's own `\@lbibitem` (pasj01.cls:1600-1628 author/year parse) not emulated — its display tag typesets a `\citeauthoryear` label (1801.05986, 1610.05396); (c) the bibliography XSLT shows a refnum when no role-less tag exists (mn2e/mnras cited entry shows its label in HTML; a 4-line patch in `tags_refnums.rs` exists but diverges from Perl's `removeEmptyElement`); (d) `\@lbibitem`'s `\write` expansion not run (an undefined command in an uncited label loses its Error); (e) acmlarge.cls:1054-1058's `\citeauthoryear` inside its own `\cite` never runs under our locked `\cite` (1710.09074, 1508.03599, 1 Error each); (f) html.sty `\htmlcite` builds its `ltx:bibref` without `cite_prints_keys` | open (from 70c; digest BIB-4) |
| — | **rulings needed** (77j study): bibliography/citation commands a paper redefines through `\@citex`/`\@lbibitem` and the Rust-only locked `\cite` (6 papers); front-matter fields the class never typesets (revtex `\thanks` in `\author`, aastex running heads) | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 77j; digest BIB-5) |
| — | OD #786 residuals: labeltitle, nameless `\citeauthor` | open (from 78a; digest BIB-6) |
| — | natbib's "(author?)" for a textual citation of an entry without authors | open (from 78j; digest BIB-7) |
| — | RED `sectioning-frontmatter/bibitems_in_a_list_keep_the_lists_settings`: what the list sets before its first `\bibitem` is undone with the list's group | open (from 62zn; digest BIB-8) |
| — | MathSciNet: `MRREVIEWER` macros (6 papers) and Perl's MathReview synthesis digesting the reviewer (the always-on stub retracted 2026-07-27, latex_constructs_rust_only.rs) — **NEEDS A RULING** | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 62zj, 62za; digest BIB-9) |
| — | RED `index-bib/ifbibmacroundef_knows_the_standard_bibmacros`: the binding's `\ifbibmacroundef` always answers undefined, so acmauthoryear.bbx prints a "bibmacro missing" warning pdflatex does not (2609.32652, 58 papers in 2609) | open (from 62zi; digest BIB-10) |
| — | bib parts end with "." where TeX prints ";" (a `\moreref` part's), and "Sci.." doubles the period (68r review comparison, not root-caused) | open (from 68r; digest BIB-11) |

#### Kernel / TeX primitives

| # | Row | Status |
|---|---|---|
| — | RED `sectioning-frontmatter/section_title_errors_reported_twice`: the toc digestion re-raises the heading's diagnostics (shared with Perl) | open (from 64zf; digest KRN-1) |
| — | RED `loader/plain_input_defining_documentstyle_routes_plain` (hep-lat9301012; compile_route CLASS_IN_USE) | open (from 64zf; digest KRN-2) |
| — | setspace group-end diagnostics: REDs `boxes-groups/{lrbox_doublespace_group_end, abstract_begingroup_doublespace_group_end}` (under-report) and `{plain_group_around_itemize_doublespace, doublespace_end_in_a_nested_plain_group}` (over-report, errs toward flagging by decision) | open (from 64zf; digest KRN-3) |
| — | RED `boxes-groups/right_inside_an_argument_drops_the_argument` (`\left`/`\right` K20 family, OD #530) | open (from 65d; digest KRN-4) |
| — | still Fatal on their own regained content (upstream defects not reduced): 1211.3050 (`align`s left open, Configurations.tex:288, ObtainingConf.tex:1207), 2210.11107 (stray `&` of a tabular left open, main_arxiv.tex:2979) | open, low (from 65i; digest KRN-5) |
| — | known gap: the template reader expands a column type and does not run it, so a rewrite assigning `\@temptokena` and ending in `\NC@find` (array.sty:372-379) leaves `Unrecognized tabular template` warnings; pinned by `kernel-alignment/column_rewrite_reads_temptokena_empty` (3 Warnings) | open, low (from 65i; digest KRN-6) |
| — | eqnarray REDs: `alignment/eqnarray_cr_row_column_count` (a raw `\cr` skips `\@@eqncr`; TeX counts on into "Too many columns", we as Perl count afresh); `alignment/lefteqn_overprint_keeps_template_material` (`\multicolumn{1}{l}` drops column 1's `@{…}`/`|`, TeX's `\rlap` keeps them); `alignment/eqnarray_side_content_only_cell` (KPE #625: a cell holding only an `\index`/anchor measures < 1pt and is never absorbed; a row join drops a floated indexmark) — **rule proposed for the main session**: size never decides dropping content, only `Digested::is_skippable` | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 65o; digest KRN-7) |
| — | raw alignment code calling array's internals: `\col@sep`, `\@acol`, `\NC@list`, `\extratabsurround` (raw eqnarray.sty, ltxutil.sty, dgruyter), then the rest of `\@mkpream` (`\prepnext@tok`, `\@classx`, `\@classz`, `\d@llarbegin`, `\NC@do`) undefined | open (from 65z; digest KRN-8) |
| — | `\@itemlabel` is still the kernel no-op | closed (ML1, QA45): `\list` keeps its label in `\@itemlabel` and the locked `\@trivlist` makes it the items' label, so a class's own `\list` (memoir.cls:4580) labels its items; guard `perfect_kernel_batch56::list_labels_come_from_itemlabel` (from 65z; digest KRN-9) |
| — | 1905.04581's own `\begin{paracol}` after pgfplots figures raises paracol's `\ifinner` "Not in outer par mode" (2 errors; a mode left inner upstream, not reduced) | open (from 66c; digest KRN-10) |
| — | run-340 Fatal origins round 2 still open (`run340/fatal/fatal_rootcauses.md`): R7 xargs robustness (~21), R8 `\enddocument` tail (~21), R11 qbordermatrix IfLimit, R14-R16 singletons — re-measure on head | open (from 66d; digest KRN-11) |
| — | AMS-TeX: RED `amstex/amstex_pictex_sb_newline` (`\Sb … \\ … \endSb` after `\input pictex`; 1012.3760 E 101 + TooManyErrors); RED `amstex/amstex_align_intertext`; RED `amstex/amstex_align_unclosed_at_enddocument` (open row's last cells dropped silently); RED `amstex/amstex_display_unclosed_at_enddocument` (`\enddocument` in the formula's `tex`); `$$\gather … \tag 1\\ … \endgather$$` keeps both tags on one equation (gathered not split into rows) | open (from 66e; digest KRN-12) |
| — | AMS-TeX `\tag` edges: an unbraced inner alignment in a row tag (`\tag 1\matrix a\cr b\endmatrix\\`) stops at the inner `\cr` and errs; `\let~\\` does not end a row tag (`amstex_tag_row_end`'s `Catcode::CS` gate); a `\par` in `$$\align … \endalign$$` raises no "Paragraph ended before \align was complete" | open, low (from 66e; digest KRN-13) |
| — | RED `fonts-nfss/mathversion_normal_restores_the_normal_version`; RED `fonts-nfss/declared_math_version_defines_its_mv_macro` (70b held the fix: with `\mv@chem` defined, chemist's `\mathversion{chem}` (:899-909) changes); mathastext: a declared math version changes no font (sect13.rs `\mathversion`) | open (from 66f, 70b, 68c; digest KRN-14) |
| — | `\item[]` excluded from the OD #189 item bridge (2606.00118) — **awaits a ruling** | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 66f N10; digest KRN-15) |
| — | RED `boxes-groups/easybmat_lastbox_alignment_rows`: easybmat's `\@easy@buildbox` peels the `\halign`'s rows with `\lastbox` after `\unvbox`; our alignment is one whatsit, not TeX's row hboxes (§799) → 2 `malformed` per BMAT (sigma 0907.2394 0 → 8; run-367 C7, 2 papers) | open (from 68q, runs 366/367 C7; digest KRN-16) |
| — | `\unvbox`/`\lastbox` residuals: OD #637 (a box on the main vertical list / in a float, note, minipage, mode-setting env, `\vadjust`/`\insert`, math goes back whole) **awaiting R6 and a ruling**; `boxes-groups/unvbox_lastbox_peel_loop` p1 RED (R7: no interline glue, pinned `[1:h,2:h,3]`); raw Paul Taylor `diagrams` loops — our `end_graf` keeps a line where TeX's paragraph is null (§1096), so `\reformatmatrix`'s `\lastbox` loop keeps finding an hbox (math0301370, probe scratch_68q/wm03/d2.tex) | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 68q; digest KRN-17) |
| — | proof.sty premise row `tex=` reads `\\[t]u` (re-read as a row skip); after a `\\` outside amsmath displays LaTeX's `\@xarraycr` skips spaces before `[` (latex.ltx:16585) where we keep ` [t]` as text (no content lost) | open, low (from 77r; digest KRN-18) |
| — | 1603.09649 (`\input{\Ref{…}}`, pdflatex 121 errors + PDF) ends in Fatal Timeout:Recursion: after the l3 expandable error the l3hook file-hook code re-enters it (`\__hook_prop_gput_labeled_cleanup`); 101 errors vs pdflatex 7 on `\documentclass{article}\newcommand{\Ref}[1]{#1}\input{\Ref{foo_def}}` | open (from 77r; digest KRN-19) |
| — | RED `macro-state/counter_alias_macro_to_register` (`\newcommand*{\c@thmlemma}{\c@theorem}`, math0701082's own theorem.sty) | open (from 68c; digest KRN-20) |
| — | 1902.02884 times out since 65n (math-group recovery at partie_geometrique.tex:6430 `\begin{remark}`: "Missing $ inserted", nine "Missing \endgroup inserted", then a stall; stomach.rs `insert_dollar_sign`/`off_save_closer`, tex_math.rs `end_math_or_defer`) | open (from run 351; digest KRN-21) |
| — | kernel `\DeclareSymbolFont` makes `\sym<name>` a `\let` to `\z@` (sect08.rs) where latex.ltx's `\new@mathgroup` allocates a `\chardef` family (`\the\symupright`: 0.0pt vs 4) | open (from 67q; digest KRN-22) |
| — | RED `alignment/ieeeeqnarray_rule_rows_keep_rules_and_numbers` (KPE #710 residual: in `{IEEEeqnarray}` a rule row keeps its number but not its rule, a separator row is removed with its number) — ruled 2026-10-15: rows stay numbered with their rules, kernel-wide for the eqnarray family, batch "68e" with its own A/B (never run) | open, ruled (from 67x; digest KRN-23) |
| — | RED `math-parse/quad_tex_after_a_later_size_change`: a font-size change after a formula rewrites its `tex=` (`$a\quad b$` then `\footnotesize` → `tex="a\hskip 10.00002ptb"`); amsart's `\bibliofont` triggers it (2105.14892, 2307.14222, 2609.15658, 2312.03234) | open (from 67y; digest KRN-24) |
| — | U symbol font of another family stays undecoded (no U map: 2306.04672 `\shuffle`, stmaryrd `\boxslash`; OD #645) | open (from 68v; digest KRN-25) |
| — | `pmatrix`/`cases`/IEEEeqnarraybox `\omit` cells still math (KNOWN_PERL_ERRORS #662 residual) | open (from 68z; digest KRN-26) |
| — | L2 `\endlist` tests "an `internal_vertical` frame open", not "a list open": a stray `\endlist` in a minipage/figure ends that frame (then `\end{minipage}` errs; pdflatex none); needs a list-frame name (KPE #898) | open (from 69b (a); digest KRN-27) |
| — | **coupled E3 change (own A/B)**: read the token after a display's closing `$` under the enclosing mode AND recover as tex.web §1197 (finish the display, `back_error`) for every "Missing $ closing display math." — RED residual `expansion-primitives/display_closing_dollar_read_in_the_enclosing_mode` (`$$y=2$\ifmmode$\fi G`), guard `perfect_kernel_batch69b::display_closing_dollar_enclosing_mode_residual`; alg-geom9411003 (64 → 3) and 2304.12827 (977 → 202, +9k words) return with it; also the 69b (b) recovery ruling | decided 2026-10-28 by the difficulty rule (user): IN SCOPE — its own batch and A/B (the content it returns: 2304.12827 +9k words) (from int19, 69b (b); digest KRN-28) |
| — | a cell ending inside a mode-switching constructor's argument (`\textbf{$\bgroup\let\\=\crcr\egroup$}` in an `{align}` cell; pdflatex 30 errors) leaves that constructor's frames open past the alignment, so the rest of the document errs | open (from int19; digest KRN-29) |
| — | a cell with a net stray `}` (`a} &=& b`) leaves the alignment count at −1 and unravels (pdflatex 1, before 2, now 17; §1127 `align_error` not modelled) | open (from 69c; digest KRN-30) |
| — | cond-mat9806166 72 → 81: the kernel `{subequations}` with a plain `\pmatrix{d\cr s\cr}` in an `equation` breaks the display (A1 adds "Missing } inserted" at the `\cr`; jpsj.sty's own `\subequations` the same) | open (from int20 (a); digest KRN-31) |
| — | revtex4/differ.tex 8 → 9 (int20 net): docs.sty `\cmd\documentstyle` writes `\index{documentstyle=\string\cmd…}`; fix is the index write/re-read order (expand before the re-read) | open (from int20 (b); digest KRN-32) |
| — | `$$` in restricted horizontal mode (tex.web §1138, `\mbox{\[…}`, 1508.07482) dropped: MODE is restricted_horizontal where TeX is not (a beamer frame, a stale `\lx@tag` or in-math-text frame left by an earlier error: 1301.0681 0 → 4, 1111.0674 244 → 313, 2312.14898, 2406.05750) — needs a box-level test | open (from 73b (a); digest KRN-33) |
| — | encodings: T4's own quote/guillemet ligatures (fcr10.tfm: `,,`, `<<`/`>>` reversed) not modelled; T3 glyphs Unicode lacks print nothing with a Warning (hooktop, Celtic palatalization, tone-letter parts outside tone.sty, Viby/left-hooktop long letters, `\textoverw`); a box accent (`\sups`, `\Upperaccent` `b` form) keeps t3enc.def's stacked boxes; a T3 accent in a formula loses its mark (`$\textsubring{n}$`); a T3 accent over a math group or `\\` prints TeX source (apply_accent should mark only a character run); a combining-mark slot with no letter before it attaches to the preceding space (2604.00122); `{\accent19\selectfont\'e}` gives é́; `\textdoublebaresh` bars as rules without a Warning | open, low (from 77u, 77x; digest KRN-34) |
| — | 1711.05227 55 → 58 errors: the `\thmrelevance*` replay at proofs.tex:45 inside a math frame left open at :23 and an alignment open since magic.tex:150-155 | open, low (from 78i; digest KRN-35) |
| — | a `\ref` keeps its reversion, a structured formula or `\scalebox` its source in `tex=` | open, low (from 78l; digest KRN-36) |
| — | pdflatex's `\@xnthm` "Command `\theX' already defined" warning for a `\newtheorem` over a shared counter is not emitted | open, low (from 77v; digest KRN-37) |
| — | Row B: a preamble `\begingroup` around `\begin{document}` (~38 papers, 1 Error, content kept): faithful unwinding pops the document frame and the author's group beneath it, then re-establishes the document frame (latex.ltx:9490) | open (from 66x; digest KRN-38) |
| — | §1046 math-token-reopens-math not done (66i draft parked: over 1,235 papers errors 9,542 → 8,361, Fatals 40 → 32, but 20 papers lost > 1 % words where an earlier wrong-mode bug puts a script in text — 2104.00361 `\scalebox{1}{$b_1$}` in `\substack`; root-causer report 2026-10-14_k1_wordloss_triggers.md); left in hep-th9402135: `$\bull$` with a blank line in `\bull`'s body (as pdflatex), `\References` non-long `\par` errors | open, parked (from 66w, 66h K1; digest KRN-39) |
| — | K9 Stage 1 general frame-ownership rule and Stage 2 (L 126, B 38 papers) and the study's six ruling questions | decided 2026-10-28 by the difficulty rule (user): DEFERRED (DEFERRED_FAMILIES.md "Deferred by the difficulty rule") (from 66t, 66r; digest KRN-40) |
| — | `\endgroup` report residuals E2, E7, E10, E11 (E3 = 66o); `\endgroup` study R2 diagrams stub body read raw in a cell (~51; a binding since 67d — re-measure), R4/R5 singletons | open (from 66m, 66c; digest KRN-41) |
| — | a mid-paragraph `\footnote` or `\marginpar` in a measured `\vbox` counts as two lines (parameter digester's mode repair repacks the line; `notes_measure_as_their_mark` case 3 pinned at 18.83pt; shared, KPE #663) | open, low (from 66l; digest KRN-42) |
| — | RED `alignment/start_align_under_redressed_alignat` (K6, 2601.10843, 2602.04048): `\start@align` must open the alignment in a group whose `\egroup` ends it, with `\black@`/`\totwidth@` (amsmath.sty:1364/:1316) defined — the 66h r1 binding-alignment attempt turned the Fatal into an Error over the same truncated document and was reverted | open (from 66h; digest KRN-43) |
| — | 1309.7562's `$$` meeting an open `{` (13 Errors on every binary, pdflatex 1) | open (from 66h; digest KRN-44) |
| — | 2609.13328's `\def\year{\pdfprimitive\year}` (ieeeaccess `\def\year#1` workaround) loops — `\pdfprimitive` is `#1` (pdftex.rs:611, Perl pdfTeX.pool.ltxml:208); faithful needs the engine's primitive meanings kept in State past the TeX pools (deferred, one paper) | open, low (from 62y; digest KRN-45) |
| — | side risk: any genuine `\@ifnextchar` autoload in a plain document still replaces the document's macros through the dump apply | open (from 62f; digest KRN-46) |
| — | `{fmffile}` opened in the preamble and closed in the body is an environment-nesting error (hep-ph0206138) | open, low (from 65z; digest KRN-47) |
| — | babel's `[english]` turns `~` into a plain space: babel.def's `~` shorthand reaches `\lx@NBSP` as `\normal@char~` but sets a space (every non-breaking space of 2609.08425; base the same) | open (from 72a (d); digest KRN-48) |
| — | `{filecontents}` named `\jobname`/`\jobname.tex` under `[overwrite]` (latex.ltx:19005-19021 "Trying to overwrite `\jobname.tex'") and the "Writing or overwriting file" Warning under `[force]`/`[overwrite]` not modelled | open, low (from 77s; digest KRN-49) |

#### Class / package bindings

| # | Row | Status |
|---|---|---|
| — | RED `babel-lang/shorthandoff_quote_in_english_is_no_shorthand` (under-report) | open (from 64zf; digest CLS-1) |
| — | 65k first errors that are not stub gaps: lmcs's `\titlecomment` under `\documentclass{LMCS}` (upper-case name, no binding: 1103.0510) (tabu's `|[width]` rule spec, 1907.07986: done in TABU2) | open (from 65k; digest CLS-2) |
| — | jfm `\oneappendix` keeps the appendix letter / its title (78q) | open (from 65v, 78q; digest CLS-3) |
| — | a `\Cr` before its `\Cl` prints LaTeX's first-run "C^st ??" with a warning (no `.aux` round trip; 1307.4858) | open, low (from 65y; digest CLS-4) |
| — | `\usepackage{arabtex}` sets the whole body italic (its `\all@wcmd` font wrappers; pdflatex cmr10) — RED follow-up not filed yet. Witnesses 2105.08579, 2201.05363 | open (from 66c; digest CLS-5) |
| — | R12 shipped core-file copies (run-340 Fatal origins) — re-measure | open (from 66d; digest CLS-6) |
| — | 2605/2606 report items still open: C3 nomencl glossary in a float (66j "still open"); C8 bigfoot listing in a footnote | open (from 66f, 66j; digest CLS-7) |
| — | Paul Taylor diagrams: pullback corners (`\SEpbk`, a visible ⌟; CSS-placed corner proposed for the end-of-goal CSS review), `\HonV`/`\VonH` draw nothing; `eqno=`, `\diagraminline`, the dotted `.` not implemented; a vertical arrow's left label leaves its cell unparsed (`ltx_math_unparsed`, as amscd's `@VfVV`) | open (from 67d; digest CLS-8) |
| — | 67j residuals: plain TeX's `\settabs\+` under the LaTeX route (alg-geom9410018, hep-th9306053); amsppt internals papers copy (`\textonlyfont@`, `\ifsyntax@`, `\eightrm`: funct-an9706006, math0002200); imsart `{supplement}` without imsart.sty (1602.02055) | open (from 67j; digest CLS-9) |
| — | loader: a nested dependency scan reads as "no copy" (`content.rs::require_dependencies_filtered` returns `false` under its re-entrancy guard, so ICML forces the pair over a shipped copy loaded from an unbound class's scan); the pnas-new, siamltex and icml2019 raw-read paths have no guard | open (from 67l; digest CLS-10) |
| — | emulateapj deluxetable begun inside an open one's `\startdata` (1704.06321's shape): the inner table's first `\colhead` is lost and the alignment cascades (10 errors; repro `class-bindings/emulateapj_deluxetable_in_deluxetable`, RED part — header status line reads GREEN, check the RED half); begun before it, the inner `\tablecaption` replaces the outer's stored caption | open (from 77r C6 / 68y; digest CLS-11) |
| — | 1102.2440 copies emulateapj's longtable `\tablehead` (`\@table@not@headedfalse`, `\kill`, `\endfirsthead`) into its preamble, which a deluxetable does not run (16 errors) | open (from 68y; digest CLS-12) |
| — | wasysym `\textwasy`/`\wasyfamily` text is the raw letters, not the wasy glyphs | open (from 68c; digest CLS-13) |
| — | theorem/proof head fonts: jmlr2e's claimed `{proof}` is amsthm's italic "Proof." ∎ where jmlr2e prints bold "Proof" ■; the proof head's font and punctuation are the binding's, not the class's (isamms.cls small caps, smfart's " — "); informs3/4 `\TheoremHeaderFont`/`\ExampleHeaderFont` do not reach the heads (informs3.cls:1810-1845; theorem_sty.rs keeps one global `\theorem@headerfont`) and informs3's `\mdseries\scshape` head font (:1857-1859); the amsthm binding ignores a `\newtheoremstyle` head spec (lmcs `thmC` drops the note's parentheses) | open (from 68c, 67s, 67z, 62t; digest CLS-14) |
| — | stix and amsmath `\make@display@tag` internals not started (`\collect@body` landed: amsmath_sty.rs `\lx@ams@collect@body`) | open (from 68c; digest CLS-15) |
| — | sn-jnl with no shipped copy loads none of the class's packages (rotating…) | open (from 67z; digest CLS-16) |
| — | arximspdf's own `{aligned}` (:1209) | open (from 67z, 68k; digest CLS-17) |
| — | tac: theorems stay theorem environments (the class's are `\subsection` headings); under tac + amsthm the binding's amsthm keeps tac's non-refusing `\newtheorem` (amsthm_sty.rs:18; amsthm.sty:77 restores a refusing one); theorem.sty's binding `\newtheorem` refuses nothing; tac numbers every theorem on one `\subsection` sequence ("0.1. Proposition") while the binding uses each declaration's counter (2407.21129); a tac theorem's `\autoref` tag has no type name (" 1") | open (from 68a, 77v; digest CLS-18) |
| — | WileyNJD v2/v5 `\xleftrightarrow` via amsmath's `\ext@arrow` renders as → | open (from 67w; digest CLS-19) |
| — | `\citen` under nic-series.cls (5) and `\documentstyle[…jltp]{article}` (2) left undefined after the rawclasses lever | open, low (from 68v; digest CLS-20) |
| — | 72a stand-in copy residuals: 2506.08397's `sort` the only non-subset (per-binding calls left open); (n) latex.ltx's two-`\LoadClass` Error (:18800, `\@twoloadclasserror` :18938-18942) not emulated — a document's own second `\LoadClass` still loads the class (scr2 probe Fatal); (o) where the slot still fires: Perl's svmult binding loads book where svmult.cls/svmono.cls `\LoadClass{article}` (numbering "0.1" vs "1"), daj's binding emulates tocbase (not in TL) over article; (r) `atlasdoc_cls::main_class` keys on the copy's version, not on the class its `\LoadClass` names (no witness) | open (from 72a; digest CLS-21) |
| — | 2508.01496 (KOMA): appendix chapter "Appendix A" where the PDF has "Appendix" — book's `no_number_chapters` would unnumber it but not reset counters within it as KOMA ≥3.15 does (scrbook.cls:5590-5600; 16 appendix figures off by one) | open (from 72a; digest CLS-22) |
| — | (s) siamart 1703.08345 `hypdvips: Wrong hyperref driver` (siamart.cls:1269-1272 `\ifpdf` false under `\pdfoutput=0`, K6 ruling, while the hyperref driver was pdftex's): `\Hy@driver` follows the output mode, `\Hy@PutCatalog` defined (SYNC_STATUS Rust Error Fixes "101a"; 14 cortex 2605/2606 papers, 2605.04427, 2606.08053) | FIXED (101a; from 72a; digest CLS-23) |
| — | siunitx: 2607.19972's `:` uncertainty divide (siunitx.sty:780-800); 2511.08682's 15 "expected to find complex number" | open (from 71a; digest CLS-24) |
| — | cimento.cls `\PACSes`/`\instlist` for papers not shipping the class (1012.2907, 1208.1260, 0907.0634) fall to OmniBus — a stand-in port of cimento's frontmatter needed; also the stand-in licence audit could not locate the sources of three reduced models (cimento's author list, aip-cp, neurips_2026) | open (from 73a, 78g; digest CLS-25) |
| — | a standalone raw class's own `\chapter` body is LaTeXML's chapter (the lock, as Perl), where TeX typesets the class's | open, low (from 72b; digest CLS-26) |
| — | RED: a Fortran listing line that is a comment (`C(i) = …` with `language=Fortran`, 1106.5908) ends with a stray "C" pdflatex does not print (base too): `\lstset{escapechar=\%,language=Fortran}` + `  C(i) = val(j) * %B(col\verb._.idx(j))%` | open (from 73b (d); digest CLS-27) |
| — | fleqn siblings: extarticle, extreport, extbook, memoir, aastex701 and other classes `\input{fleqn.clo}` for `fleqn` but only article/report/book/slides/sigma/iopart/pasj are wired to `fleqn_clo` | open (from 73b (e); digest CLS-28) |
| — | bm: the split sees only top-level `$`; a `$` inside a braced subgroup of a `\bm` argument (bm.sty:252-256, `\mathchoice\hbox`) gets no in-hbox treatment | open (from 73b (f); digest CLS-29) |
| — | cryptocode's measuring pass sums amsmath's `\maxcolumn@widths`, which the binding leaves empty — one `Warning:expected:<number>` per pseudocode without `width=` | open, low (from 76a; digest CLS-30) |
| — | svmult: figure/table/equation numbering under `\title*`, `\ds@numart`'s `\@takefromreset`, stays book's (KPE #1026) | open (from 78c; digest CLS-31) |
| — | todonotes: `\todo`'s `author=` name, printed before the text, is not kept; 2602.24285 +1 Error from its `\if\todo[…]{…` comment hack (pdflatex's `\todo` peeks by `\futurelet`, its `\if` true) | open (from 77v, 68i; digest CLS-32) |
| — | blkarray's own `>{…}`/`<{…}` preamble tokens read only where array is loaded | open (from 68b; digest CLS-33) |
| — | amsthm's `\QED@stack`/`\math@qedhere`: a document's own `\qedhere` over amsthm's token stack needs the QED stack as amsthm's macro, not the binding's native one (1801.02767, 1710.02246, 1809.07440, 1908.10510, 1908.03268) | open (from 68b; digest CLS-34) |
| — | option-list rows (68h re-reviews): subfig passes a key's value unexpanded where subfig.sty:217/:220 `\edef` it (latent; OD #617); a stored `\ProcessOptions` list drops `\protect` before a robust/optional-argument command (pdflatex `[beta=\protect \textbf {x}]`); caption v1 keywords given by a `\protected` macro (pdflatex bold label) or a `\DeclareRobustCommand` (pdflatex 2 errors, ours 0); ltkeys' `\ProcessKeyOptions` sees an expanded option list (`\textsc {Y}Bob` vs `\textsc {Y}\nm`; content.rs `pass_options`/`option_argument_tokens`) | open (from 68h; digest CLS-35) |
| — | a local `my<binding>.sty` loads the binding instead (content.rs `find_file_fallback`, Perl Package.pm:2186-2221 `rw|my|preprint` prefix; `\usepackage{mypgf}` → pgf, the local `\showmypgf` undefined; SHARED) — **ruling needed**: keep Perl's binding-wins order (1206.0536 mysvjour3 → svjour3, astro-ph0005021) or prefer the document's own file | decided 2026-10-28 by the difficulty rule (user): ACCEPTED as is — Perl's binding-wins order stays (from 68h; digest CLS-36) |
| — | 68u still open: thcc.sty:81-91 `\th@ccproof` (theorem.sty's binding does not run a raw style's `\@begintheorem`: cc's proofs are numbered theorems "Proof 1", pdflatex "Proof.", 14 papers; RED `class-bindings/cc_proof_style_unnumbered_thcc`); smfart/nrc/letter/saj.sty addresses stay class-typeset body text (semantic only); a plain-locked name a file `\let`-clears and redefines (eulerpx.sty:130-132 `\mathscr`: 2311.14793, 2501.10505, 2510.26876, 1 Error each, pdflatex 0; would extend OD #569) | open (from 68u; digest CLS-37) |
| — | 66l residuals: `\opt@` string re-tokenized (2407.02071); ytableau after `\omit` (2308.07459); two xy-pic gaps (1012.0388, 1103.1294); eqnarray.sty `\eqnnum`/`\yesnumber`, fleqn and `[pos]` not modelled | open (from 66l; digest CLS-38) |
| — | RED `loader/etextools_translations_begin_document` (2606.06323's second error, etextools + translations at `\begin{document}`) | open (from 66j; digest CLS-39) |
| — | thm-restate does not load thmtools' `\declaretheorem` (2606.01187) — verify on head | open (from 62t; digest CLS-40) |
| — | GENERALIZATION: class bindings hand-copy their class's package list, which drifts by class version and drops options (fairmeta's `[numbers,sort&compress]{natbib}`); the general form — every class binding scanning its class file — stays open | open (from 62t, 62zc; digest CLS-41) |
| — | informs: 2609.28451's own informs3 copy comments out `\ECSwitch`'s `\ECHowTheorems` call (:2753), so `\ECHowTheorems` undefined is ours alone; the `THkey`/`EXkey` theorem styles (head = optional argument alone) revert to plain with a warning (21433, 28451) | open (from 62zk; digest CLS-42) |
| — | an apa7 binding (`\authorsnames`/`\authorsaffiliations`/`\authornote`/`\addORCIDlink`; 4 papers) | open (from 62zj; digest CLS-43) |
| — | REDs `list-structure/enumitem_declares_labelindent`, `sectioning-frontmatter/ieeekeywords_redefined_with_quotation_in_one_column` | open (from 62zj; digest CLS-44) |
| — | the IEEEojcsys binding maps `\authornote` to `role=authornote` and `\receiveddate` to a note and lacks the other setters (not checked against IEEEojcsys.cls) | open (from 62zj; digest CLS-45) |
| — | RED `singletons/lstinline_in_text_reverts_as_written`: `\text{\lstinline|w|}`'s `tex=` carries the listing's internal setup macros | open (from 62zg; digest CLS-46) |
| — | acmart's teaser rewrite (acmart_cls.rs `\lx@relocate@teaser`) never matches (the abstract precedes the teaser; moving it would break the schema) — retire or rethink | open (from 62za; digest CLS-47) |
| — | aastex: a `\colhead` over a `D` column covers its integer half only (the class spans both, :12027-12028 `\CheckNumberAndSwitch`; no witness), and the class's `d` (:12011) hidden pair prints as `D` (as Perl) | open, low (from 62x; digest CLS-48) |
| — | tcolorbox listing residuals (OD #768; reach 0 each): `blend into=listings`, `before title=`, `attach title to upper` not captured; `adjusted title`'s `\vphantom` a hidden span with width; a `text only` listing still shows its code; comment modes' comment not typeset (tcolorbox_sty.rs ~:103-123); a `text only` `\newtcbinputlisting` drops its `label=`; `listing remove caption=false` with a listings caption loses the box title (listings_sty.rs ~:2519-2526); `{ O{} s m }` with `*` reads the star as the mandatory argument (tcolorbox_sty.rs ~:562-564); a listing environment's executed text runs into the next paragraph (`\lx@lstenv@body`) | open, low (from silent-loss #16; digest CLS-49) |
| — | 72a (b) a shipped file of the stood-in name that is another file (hep-ph9609379's diagrams.sty, 2411.02780's annotate-equations.sty as equations.sty) is not read at all, where TeX reads it raw; (c) extras defined inside an owned body stay unreachable (neurips `\TEST` 2406.07381, `\ADDRESS` 1909.08174; spconf's `\thetitle` from its `\title` wrapper, 2311.11306) | open (from 72a; digest CLS-50) |
| — | `{dgroup*}`'s options are read and dropped (a `label` names the first equation in pdflatex, `\grp@setnumber` :1794; no witness); our amsmath binding never defines `\iffirstchoice@` (amstext.sty:43; no witness since 77q) | open, low (from 68b; digest CLS-51) |
| — | 78a standard-class derivative residuals (synthetic, no corpus paper): a copy's size commands do not yield (binding primitives; `\small` 75 % vs pdflatex 91.7 %, rev77w3 probe5); a copy's `\newcounter{figure}[subsection]` finer than the binding's id scope gives suffixed ids (`S1.F1a`, probe6) | open, low (from silent-loss "standard-class derivatives"; digest CLS-52) |
| — | A shipped copy's one-line extra definitions its binding lacks (jmlr2e `{assumption}`, spconf `\names`, aa `\jaavso`, aastex `\acceptjournal`, JHEP3 `\mathph`, wiley one-copy names; ~200 corpus uses): rulings 2026-10-17 (the binding wins; grow it from real released versions) and 2026-10-21 (a copy supplies only its binding's declared text names) leave no copy route — add each to its binding where a released version defines it; a private edit stays unsupported | open (from 68a/68c/68k/67w; digest C107/C126/C128/C426) |

#### Math (parked — user directive 2026-10-02; listed, not for the worklist)

| # | Row | Status |
|---|---|---|
| — | math readings of ambiguous formulas flip between builds with no input change (2205.06656, 2503.00718, 1708.09355; also the int29 "math-parse nondeterminism") | parked (from 65b; digest MATH-1) |
| — | the parser does not pair `⦀` fences (RED `math-parse/fourier_vert_fences`) | parked (from 65y; digest MATH-2) |
| — | empheq: a cell opening with the empty fence `\left\{\right.` is not parsed — KNOWN GAP pinned by `batch68v_empheq_lbrace_empty_fence_known_gap` (7 warnings) | parked (from 68v; digest MATH-3) |
| — | `\left\{ … \right.` around a text tabular stays unparsed math with a Warning; an unused glossary entry's unparsable formula still warns from the math parse (2104.09252) | parked (from 78p; digest MATH-4) |
| — | `\argmax` (`\mathop{\rm arg\,max}`, `\operatorname*{arg\,max}`) parses as "arg × max" | parked (from 62zk; digest MATH-5) |
| — | `\underaccent{$\text{.}$}` (deferred) | parked (from 62zg (H); digest MATH-6) |
| — | two adjacent sized bars of different sizes merge into one `‖` (`\Bigl\lvert\bigl\lvert y…`; RED `math-parse/sized_bars_do_not_merge_into_a_norm`); `\reDeclarePairedDelimiterInnerWrapper` writes wrappers the X forms do not read | parked (from 62z; digest MATH-7) |

#### Fleet / infra / perf

| # | Row | Status |
|---|---|---|
| — | under a watchdog sharing the deadline, the gullet's cooperative `Fatal:Timeout:Convert` and the watchdog race: a run may end in the cooperative Fatal with its XML or the watchdog's with none (OD #538; grace: task #205) | open (from 65f; digest OPS-1) |
| — | libmarpa `marpa_g_new` aborts on allocation failure with no Fatal line (SIGABRT) — fix in the marpa-asf fork: an overridable OOM hook → `Fatal:oom:alloc_failed` | open (from runs 346/347; digest OPS-2) |
| — | memory/CPU outliers: a 2.7-3.1 GB peak RSS for 4-10 s papers (runs 346/347); math0701165 +30 % CPU, +1.13 GB (4.87 GB peak) since 67d converts its diagrams; 1410.2418, 2311.11318, 2402.17444 still out of memory (no semantic.sty), math0301370 OOM → Timeout:Convert; 2605.12601 at the 180 s timeout (62w) | open (from runs 346/347, run 351, 68q, 62w; digest OPS-3) |
| — | a hook whose sweep itself fails to allocate exits without finishing it (67m exit reports) | open, low (from 67m; digest OPS-4) |
| — | measure the respawn cost of the 3 GiB child recycle on the next rerun (spawn count and wall time vs run 353) | open (from 67o; digest OPS-5) |
| — | fleet ops: journald drops ~1M lines per 30 s (every child streams its whole log); `/opt/cortex-scratch` holds 565,483 leaked `cortex_task*` input trees (434 GB since 2026-07) — **awaiting a user-approved cleanup** | open, user (from run 351; digest OPS-6) |
| — | temp-tree residuals (62zh): the page-render children (`LATEXML_RENDER_JOBS` > 1, off by default) have no watchdog and are not killed by the parent's watchdog exit (orphans over a deleted spill); a harness SIGKILL (cortex_worker.rs), cgroup/systemd-oomd kill or a `panic = "abort"` maxperf panic still leaves the trees — a per-slot `TMPDIR` wiped on respawn would cover these; the graphics-cache unit tests leave one `gcache-shared-<nanos>` dir per test process (graphics_cache.rs `static`) | open (from 62zh; digest OPS-7) |
| — | pericortex 0.2.8 `harness.rs:642-670`'s unresponsive-worker watchdog SIGKILLs IDLE workers (a 60 s idle poll uses under one clock tick, so the tick count never advances; seen 2026-10-19 09:41Z) — respawn churn while the fleet is idle; upstream fix: arm the watchdog only while a task is leased | open, upstream (from runs 366/367 side finding; digest OPS-8) |
| — | Verify on head ("fixed later" inferred by the digest, not stated): amsthm vs a document's own `{proof}` (67ps); svmult `\subfigures` (68k); math0012150 active `@` (78b); R9 `\H@refstepcounter` (77r); standalone sub-preamble (int29 r3); 0706.4029 amsgen check (int32); latex209 `\usepackage` trap (int20); nomencl `$` in an equation (73a) | open (digest C010/C033/C047/C052/C067/C097/C169/C176) |
| — | Repro headers that disagree with the record: `macro-state/declare_math_alphabet_scopes_its_argument` says RED though OD #823 is FIXED 78i; `class-bindings/emulateapj_deluxetable_in_deluxetable` GREEN while 77r calls a part RED; `alignment/tabularcalc_pcell_ifnum_cr` GREEN for the witness shape, SILENT for 64zf's — re-run and fix the headers | open (digest ambiguity 3) |

## Post-merge rows moved from SYNC_STATUS (SYNC3, 2026-11-12)

Moved whole from `docs/SYNC_STATUS.md` when its ranked rows folded into row R's task list (DG 2026-11-12: one entry for the work lists; regressions and high-frequency / high-impact gaps before the merge, newly found edge cases after it). Each is one line of row R's "After the merge" list under the same id (the former secondary sections now headed FONT, FRAG, S2610, OLDRES, AR5IV). Open unless a line says otherwise.

### 0c — Noticed during the performance work, no fix yet.

- **Noticed during the performance work, no fix yet.** `source3` output depends on RSS (`--max-memory=8192` gives two hashes on the base, `</p>` closing newlines, W 65 vs 61; the native evaluator isn't involved).
- `SASnRdisplay` is 1.04× from listings 79z/80b and gains a Warning nobody has root-caused.
- pgfmath's native functions are f64 by Perl's design (`pgfmath.code.tex.ltxml:182-218`): 65 of 549 exact against pdflatex, 22 of 54 boundary probes differ, and 11 `int`/`floor`/`ceil` probes land on another integer (`int(100*sin(30))` 50 vs 49, `floor(log2(8))` 2 vs 3);
- no paper is known to depend on it, and a study waits for one.
- **Post-release (user 2026-11-06):** a Timeout's 39-byte XML and `run_doc.sh`'s outer `timeout`;
- no work on timeout cases before the release.
- State: open
- Size: S each
- Detail: `performance/PERFORMANCE.md`

### G — Run 336

- **Open: TRIAGED; open residuals below.** The row whole and live but for its "Fixed in 64p" and "Fixed in 64u" facts, which are in [`archive/SYNC_SESSIONS_2026-11.md`](../archive/SYNC_SESSIONS_2026-11.md#moved-from-sync_status-by-the-2026-11-09-compaction-sync1) "Row G".
- **Run 336** (full arXiv, 2,947,191 papers; 62zu `c0e4393f39` to 2026-10-07 16:35Z, then `9569ca27a7`) — COMPLETE 2026-10-10 07:10Z; vs run 306 (snapshot 2026-09-17): error 12.86 % → 6.32 %, fatal 0.87 % → 0.27 %; 203,366 papers out of error, 20,570 out of fatal; 16,827 worse into error/fatal; no_problem → warning 290,846 (the warning-visibility shift); E/F rerun **run 338** (e57be39640, complete 2026-10-12): of run 336's 186,160 error / 8,019 fatal, 42,143 left error and 2,509 left fatal (corpus error 6.32 % → 4.89 %, fatal 0.27 % → 0.19 %); 142 error → fatal to triage; **run 340** (E/F rerun on 1bd0c44f59: 64zf + 65b + 65c, complete 2026-10-12 15:19Z): of run 338's 144,214 error / 5,652 fatal, 2,282 left error and 305 left fatal (corpus error 141,799, fatal 5,634); 287 error → fatal — 204 TooManyErrors (107 = longtable undefined under aa/pasj00/emulateapj, a 65b regression, batch 65h), 59 cortex never_completed (dispatcher lease clock started at batch fetch, fixed in CorTeX a5bbbee5, not yet deployed), 18 PushbackLimit; **runs 344/345** (E/F rerun on f1811254dc: 66b-66e, complete 2026-10-14 05:04Z): corpus error 141,799 → 105,835 (3.62 %), fatal 5,634 → 4,625 (0.158 %), OK + warning 96.22 % of 2,922,325; error → OK 5,966, error → warning 30,248, fatal → OK 81, fatal → warning 678, fatal → error 544; 294 error → fatal, of which a local reconversion confirms 118 (Fatal on 66e1, Error on 64zf: TooManyErrors 68, Mouth EoF 24, Recursion 14, PushbackLimit 9; `~/data/pk_agents/main/ef344/fatal118.tsv`) and the rest are fleet artifacts (OOM under host memory pressure, timeouts)
- State:
  - **TRIAGED** (2026-10-10): 1,571 clusters of the 16,827 (`~/data/pk_agents/main/run336/worse_306_336.tsv`, `agent_reports/2026-10-10_run336_*`, `_rc336_*`).
  - On head already clean: CCSXML EOF (64d), imageprocessing (AppArmor), most `never_completed`.
  - Faithful (pdflatex errs too, `\errmessage` an Error since 56g): ctex fandol 107, l3backend twice 71, acro `class` 52, `\DeclareMathOperator{\free_var}` 155, `\verb` misuse 183, JINST.cls under TL 2025 39 — NOT discounted (user 2026-10-17: TL 2025 build failure = skip PDF checks only), targets of the queued rc_harness study.
  - Fixed in 64h (~2,500 papers): `\hyper@makecurrent` patchable 129 (with the kernel's `\theH<counter>` names, OD #480), `pdftex` option / PostScript-only K6 cue 47, CJK stray bytes 746 + byte-mouth `.bib` 4, tcilatex `\thechapter` 537 + plain `\input #1` 2, aipproc `\tablehead` ~428, elsart wrappers 367, algorithmicx nested listings 134, spverbatim 107, nomencl prefix 12, `\diaghead` pair.
  - Fixed in 64k (OD #482): raw classes' refused `\author`/`\abstract` replayed for their flags, stores kept the kernel's (JINST/JHEP/CECS 340, iosart2x 71), the Foundation Compositio family (224) and JINST/CECS bindings (semantic contacts, keywords, MSC, dates; no second title page), each reading the class file the document asked for (a path-prefixed `JINST-Sample-files/JINST`, a renamed `JINST_mod`) — A/B over 2,918 papers (64h4 → 64k16, the 238 the email rounds touch re-run on the final 64k22): with errors 809 → 252, with Fatals 72 → 2, no creator or abstract lost; a labelled email line of a marked author block is now its author's contact, or the block's (OD #52(m); addresses on several authors 66 → 4).
  - Open: the 31 renamed JHEP3 copies (QCEMDA, AKRSX, jhepLike…) need a class route by content; `blkarray` `\begin{block}{[…]c}` raises `\else` errors (2112.09933, reached once its frontmatter stopped failing); a Semiverbatim URL contact's `~` prints as the OT1 tilde accent `˜` (`\urladdr{…/~y}`, Perl the same; RED sectioning-frontmatter/url_contact_keeps_tilde).
  - Fixed in 64qb (KPE #563-567, OD #483): paspconf bound to aaspp (+ its Q&A, `\deg`, keywords as RDFa) and RevTeX 3's keyless `\reference` (~860), a caption2 binding (843), amsmath's `\macc@` chain with `\skewchar` a font register (817), `\tablebreak` ends the row (38), `\sidecaption[pos]` (186), jmlr2e `\keywords{}` (7), `Digested::to_attribute` ported (a skip in an attribute is its spaces, not `\enskip` text; Perl List/Whatsit `toAttribute`); A/B 332 papers: with errors 301 → 37, none worse.
  - Still open in 64p's fixed fact (the fixed rest archived with it): its REDs (RED: a class end printing text after its list prints it before the entries; a class bibliography built on `{enumerate}` leaves a group open — both synthetic; OD #484, KPE #569); a document's `\mathaccentV` accent (21; its `tex` attribute now reads `\mathaccent 28766{G}` where 62d's named reading gave a `.bbl`'s `\hat{G}` — a `\mathaccentV` reversion is open).
  - RED: keyval runs a key given no value that has no default with an empty value (keyval.sty:52-56 errors and skips it; csquotes `[english]` loops, 5; `macro-state/keyval_bare_key_without_default`).
  - Fixed in 64qa (KPE #570-573, OD #485): World Scientific `\body`/`\bodymatter` and table rules (ws-procs9x6, ws-procs961x669, ws-rv9x6; ~1,078), iopart `\ioptwocol` (1,058), revtex `\rev@citealpnum` (1,023), svmult `\toctitle`/`\tocauthor` (960), mdpi `\history`/`\changeurlcolor` (765), WileyNJD `\state` (701), the ptephy author block (204 → 27 papers with errors), quantumarticle tikz (61 → 4).
  - Open: epsfig `\epsfbox` a no-op (KPE #574, its own batch with an A/B); mdpi's other history fields gated by status like `\history` (display-toggle rule); the ws classes' packages (rotating, dcolumn, url, chapterbib, cite[super,nospace]: bindings load what the class loads).
  - Fixed in 64s (OD #486, KPE #575): ar5iv's `\today` is the paper's source date (the newest TeX source entry time of its zip/tar), `\relax` only for an undated bundle; ptapap's `\today` parse 95 (1801.05985), `<date>` filled on 43 of 60 sampled `\today` papers; open: ptapap `\let\oldfnum@figure=\fnum@figure` undefined (92 papers).
  - Fixed in 64ra (KPE #576-581, OD #487-491): `$$` is display math in IEEEtran `{IEEEproof}`, lineno `{linenomath}`/`{linenumbers*}`, OmniBus `{frontmatter}` and autart `{pf}` (macros as the classes define them, not boxed DefEnvironments; ~1,600 IEEEproof, ~110 linenomath, ~200 frontmatter, ~90 autart papers), IEEEproof titled by its optional argument with IEEEtran's own QED switch (`\IEEEQEDhere`/`\IEEEQEDoff`/new `\IEEEQEDhereeqn`, one tag "∎(1)"), the class QED symbols sized as their boxes so a cell holding only the QED is kept, and `\IEEEeqnarray`/`IEEEeqnarraybox` columns built from the IEEEtrantools column table (≤1k papers); A/B: IEEEproof 60 → 1 papers with errors, linenomath 40 → 3, `\endlinenomath` 30 → 1, frontmatter 39 → 12, autart 26 → 4, IEEEeqnarray 80 → 8, 30 extra-tab eqnarray papers byte-identical.
  - IEEEtrantools' own IEEEproof/QED commands for non-IEEEtran classes landed in 67x (`block-model/ieeetrantools_ieeeproof_any_class` GREEN); open:, IEEEeqnarray `[decl]`/struts (its rule rows landed in 67x), 64 more mode-less `"#body"` DefEnvironments (census in `agent_reports/2026-10-10_payload_64ra.md`).
  - Fixed in 64w (OD #492): an axodraw v1 binding (not in TL; 1,507 papers with `\Text` undefined, 149 as the first error) evaluating v1's PostScript procedures (gluons, photons, arcs, arrows, blobs, boxes, ovals, curves, axes; PostScript-arithmetic arguments over dvips-header constants) into the picture model, `\Text` at `\unitlength`s unscaled, colordvi loaded as the colordvi-aware v1 does; it also answers papers shipping their own axodraw.sty (drawn now, errors equal), while axodraw2 (raw TL file, kept off the versioned fallback) and axodraw4j stay raw.
  - A/B vs e1ec58c24e: 149 witnesses with errors 149 → 10, errors 872 → 94; 63 shipping, 16 axodraw4j, 8 axodraw2 papers unchanged in errors and warnings.
  - Port gap closed alongside: the SVG of an `ltx:arc` keeps its stroke attributes, as SVG.pm `convertArc` copies them (L385-387) — every arc, pstricks' `\psarc` too, had been invisible.
  - Open RED: a picture label mixing text and math overprints in the SVG (graphics-axodraw/picture_label_mixed_text_and_math, hep-ph0509118); a math label in a `\vcenter{\hbox{picture}}` is a bare `<msub>` without `<math>` (graphics-axodraw/picture_math_label_in_vcenter_box); `\hspace*` before a picture is dropped (graphics-axodraw/picture_after_hspace_star); colordvi's `\Red{…}` sets no color (fonts-nfss/colordvi_named_text_color); an article `\author` block's second name after `\\[12pt]` is read as an affiliation (sectioning-frontmatter/article_author_block_second_author_after_spaced_break, gr-qc9906006; GREEN since 85a, OD #900).
  - No generic fallback for a missing `\usepackage` (user ruling 2026-10-10).
  - Open: under `\documentstyle[aps]{revtex}` the OmniBus overlay gives an `\author{A and B}` group's address to B only (RED `revtex3_omnibus_author_group_address`; ruling asked); `\documentstyle[l-aa]{article}`; marks that are a paper's own macros (1201.5125).
  - Fixed in 64y (OD #497-499, KPE #583-585): an environment frame closed by `}`/`\endgroup` (M1, ≈2,060 run-336 papers) ends as tex.web §1064 `off_save` does, the diagnostic following the group kind the begin code leaves (none | semi_simple | box; 71 environments audited); 17/17 witnesses clean (139 → 0 errors), 150 of the cluster 141 → 82 erroring (1172 → 642); 0 regressions over 300 random + 100 theorem/list-heavy + 70 reviewer papers; REVTeX 3 figure list entries (cond-mat9607130 1 → 0) and natbib `\bibpostamble` (2009.08029 1 → 0).
  - RED follow-ups in `boxes-groups/`: `atbegin_hook_group_above_env_frame` (2001.02707), `bare_theorem_ended_by_enclosing_end`, `amsthm_bare_proof_closed_by_brace`/`amsthm_proof_closed_by_endgroup` (the proof is a constructor, so a group closer silently swallows the document), `footnote_bare_quote`, `macro_env_ended_by_inner_bare_end`, `bare_doublespace_closed_by_brace` (2310.08233, setspace's no-op bare `\doublespace`); 2106.02397's float.sty binding no-op `\float@end` under floatrow; `osa,floats` REVTeX 3 figures.
  - Fixed in 64zb (OD #500): a locked binding owns its calls (D1, superseding the arity rule below) — a document's parameterless redefinition of a binding with a braced signature is the meaning for every use without an argument (pgffor `\foreach \i/\text`, `\@for\text:=`, `\def\title{…}` as a value), a `{`/`[`/`*` call still runs the binding (kept as `\lx@locked@<cs>`), a redefinition with parameters (robust and ltcmd forms included) stays refused, `@` names and 0-parameter readers stay absolute; A/B vs 8542e1b1a5: M5 cluster 369 papers errors 11,882 → 2,500 (140 fewer, 125 to zero, none more), census 314/320 identical, restyle 100/100, random 298/300 (2 fewer errors); witnesses 2405.18512 45 → 0, 1406.2544 31 → 0, 1511.05179 1 → 0.
  - Accepted residual: an unbraced parameterless forwarder runs the author's code (`\mathcal C` after `\def\mathcal{\mathscr}`; 1806.09639, 1904.10871 `\sqrt` hack).
  - RED: `macro-state/m5_locked_name_in_expansion_only_context` (`\lx@locked@<cs>` in `\meaning`/`\typeout`), `sectioning-frontmatter/paragraph_title_trailing_gobbler_open_group` (2604.23335, pre-existing); m5_e2/m5_d2 deferred (rulings 4/5).
  - Fixed in 64zc (OD #501-503, KPE #586): an email or web address keeps its `_` and `~` in the font its class sets it in — typewriter (`\lx@address@urlfont`: REVTeX 4.0, AASTeX 5.x, amsart/amsproc/amsbook, llncs, JHEP, jheppub, iopart, aa, elsarticle, cas, imsart) or roman (`\lx@address@textfont`, user ruling 2026-10-11: REVTeX 4.1/4.2, AASTeX 6+, emulateapj, svjour3/svmult, quantumarticle, jmlr, pasj00, ptephy), the author block's contacts made of a class's `\email` call too, `\~{}` in a typewriter address a `~` of its run, the link of a split address its whole text, `\i`/`\j` kept in the ASCII encoding (1001.1076 "aiwen˙fan"; RED `url_contact_keeps_tilde` green); A/B vs 64u over 175 sampled underscore-email papers (7 months of run 336), 100 random and 31 review papers: no Error/Fatal/Warning count changes, papers with a `˙` email/url contact 60 → 0, every XML change on those sets on an email/url contact (font, or `˙`/`˜`/`ˆ` → `_`/`~`/`^`), no address left split into a one-character link.
  - Beyond contacts, the accent of an empty letter is the current font's (OD #503): 6 of 13 sampled `\~{}` papers change in the body, each a run joined or a typewriter `~` (1001.1367, 1001.1793, 1301.6104, 1301.6221, 1901.07113, 2101.11048).
  - Open: a binding's Semiverbatim address freezes `$`/`^`, so an address's math prints as text and its link holds the `$`s (RED `sectioning-frontmatter/semiverbatim_address_freezes_math`; 1601.02576, 1601.02586, 1601.00888; Perl the same, the class of KPE #515); hyperref's `\url{http://x.org/\'{\i}}` prints the accent's expansion in its text and link (RED `sectioning-frontmatter/url_accent_command_leaks_expansion`).
  - Fixed in 64zd (OD #504-505, KPE #574 fixed, #587): REVTeX 3's own options declared in revtex3_support (revtex.sty v3.0/v3.1 `\ds@` and the distribution's option files; `eqsecnum`, `preprint`, `osa`), its numbering as aps.sty ("II A", "II A 1", appendix "A 1", A1, an unnumbered appendix stepping the counter; seg A-1, rmp "II.A") and marked author lists split (OD #52(n): `\cite`, math surnames, "by", bare asterisks); `\compat@loadpackages` loads OmniBus provide-only (`ProvideOnlyGuard`: every binding definition during the load — OmniBus's and the bindings it requires — declines a name defined before it, environments whole, article not re-run, `extends` wrappers such as its `\bibitem` install anyway, TeX `\def`/`\let` untouched); bindings for the 2.09 option styles OmniBus used to stand in for: World Scientific `sprocl`/`mprocl`/`stwol` (appending `\author`/`\address`, `\abstracts`) and AASTeX substyles `aas2pp4`/`aaspptwo`/`apjpt4`/`aj_pt4` → aaspp (AASTeX 3's `{planotable}` ending its own data, astro-ph9502038); author lists (OD #52(n)): glued initials before capitals surnames (`M.CACCIA`), a doubled `\& and` separator, a name line with a `\thanks` between affiliations opening the next author when the block's first names carry one (hep-lat9404004); sprocl addresses led by an author's mark go to that author; AASTeX's obsolete `\authoremail` before `\author` the email of the author it spells, not a creator of its own (astro-ph9803018); packages OmniBus requires under provide-only are unmarked when it ends, so a later `\usepackage` loads them whole; epsfig `\epsfbox` includes its graphic; aas `{references}` titled; A/B against 44ff2ac956 (64zc) over 150 REVTeX 3, 40 REVTeX 2 `{instit}`, 149 other-class missing-option papers, 400 more option-stratified and 46 of the bound style families in `agent_reports/2026-10-10_payload_64zd.md`.
  - Open: marked affiliations then an unmarked group's: the unmarked one reaches the marked authors too (RED `sectioning-frontmatter/marked_affiliations_then_unmarked_group_leaks`; revtex4 the same); an article author block's plain name line between plain affiliation lines stays an affiliation (RED `sectioning-frontmatter/article_plain_name_line_between_affiliations`); `\input` of a binding in a group a second time finds its definitions gone (RED `loader/input_binding_in_group_twice`, cond-mat9610182; TeX re-reads, Perl the same; low priority); hep-th9707026's glued `Sahng-kyoon.Yoo` list stays one creator; the ws classes' psfig/epsfig load (RED `singletons/ws_procs_psfig`, now unblocked by KPE #574).
  - Fixed in 64x (OD #506-511, KPE #588-597): titlepage `{centering}`; natbib `\bibitem` outside any list reports Lonely `\item` (Perl's `malformed:ltx:bibitem`, once per `\bibitem`; 1108.2593 40 Errors kept, structure recovered) and among a list's own items keeps its place (1411.7266 10 → 0); implicit-bibliography headings absorbed or untitled (no contents entry); biblist reopen with the phantom prune and emptied-list sweep at the bibliography's and document's close (147 → 6 phantoms over 127 papers, the 6 holding figure panels); only a TeX `\item`/`\bibitem` steps the counter (ACM `.bbl`-preamble ids now `bib.bibN`, user ruling); a `.bbl` bibliography after an implicit one prints again (KPE #596); AMS-TeX `\end`/`\predefine`; `\endabstract` locked against files; jheppub `\abstract`; PoS without JHEP journal macros + `\pos`.
  - A/B 127 papers vs 8c7ed11a23: Errors 1986 → 1276, none above base, every drop a shape pdflatex prints cleanly (`scratch_64x/ab/drops10.txt`).
  - Accepted residual: 2205.07302 keeps its words but loses its `\enquote` marks as `<ERROR>` (KPE #589, RED index-bib/bibitem_list_local_definition, deferred to K21).
  - Open RED: kernel `\bibitem` in the body silent (KPE #595; Warning per ruling, batch 64zf stage 2); natbib `\bibitem` among an enumerate's items (cond-mat0003103, 1 Error; K21); a paragraph after a lonely natbib `\bibitem` with no heading between becomes a keyless entry (pdflatex: a paragraph; RED index-bib/natbib_lonely_bibitem_then_paragraph).
  - Fixed in 64ze (OD #512-517, KPE #598-599; K22 census binding gaps): natbib entry interface (`\BibitemOpen`/`\BibitemShut`/`\bibinfo`/`\bibfield`; 80 → 2 papers with errors; a lonely bibliography spends no `\BibitemShut` stop); svmult/svmono (`{svgraybox}`, `\svhline`, `{prob}`/`{sol}`, `\motto`/`\chapauthor` via the after-heading hook, svmono as a book; 167 → 14); aipproc `\pacs`; svjour `\preprint`; interact/World Scientific `\bm`; IEEEAerospace; quantumarticle hyperref + REVTeX compatibility (PACS/preprint as RDFa, natbib numbers; 46 → 5); elsarticle bare `\frontmatter`; mn2e abbreviations per shipped copy (217 → 77); kernel: fallbacks yield to the author's shipped files, `\noalign\\` (2309.15248).
  - A/B 1,530 documents vs e57be39640: no rises, 679 papers fewer with errors.
  - Open: pasj00/PASJ95 absent-class emulation (~190 papers; own batch); quantumarticle `plainnat` default; svmult 2018 info boxes; RED `noalign_let_tabularcr`, `svmult_frontmatter_chapter_numbered`, `aipproc_nested_pacs` (0709.4622).
  - Queued from the run-336 Error/Fatal ranking (`agent_reports/2026-10-10_run336_error_fatal_ranking.md`, triage `rc_undefA`/`rc_undefB`/`rc_struct`): 64q binding gaps behind first-error undefined commands (ws `\bodymatter` ~1,078, iopart `\ioptwocol` ~1,058, revtex4 `\rev@citealpnum` ~1,023, svmult `\toctitle` ~786, mdpi `\history` ~765, paspconf ~860, caption2 ~843, amsmath `\macc@` ~817, WileyNJD `\state` ~701, ptephy ~204); 64r roots behind stray `&`/`_`/`^` (`\lefteqn` as a 3-column span ≤2.2k, `$$` in boxed binding environments ≤1.7k, `IEEEeqnarray` column spec ≤1k, redefined `\span`, a braced amsmath body, `\tablebreak`, `\sidecaption`, jmlr2e `\keywords`).
  - 64l pgfkeys native dispatch (~17), 64m ar5iv preload loads the format early (`\salta`, 84), 64n alignment cell-head peek (61), 64o delimited argument past an unmatched `}` (Fatal → Error), 64p loops (`\renewenvironment` lock 132, `\tag`/`\theequation` 76, `\let` wrapper 33, `\mathaccentV` 21, keyval 5).
  - Ruled 2026-10-10 (queued 64t-64w): `&` as text in stored-but-untypeset metadata, bindings for l-aa/laa, epl2, OSA opex3/ol2/osajnl2 and REVTeX 2 `{instit}` (plus a generic raw-loading improvement), `\left`/`\right`/`\middle` unexpandable (62 IfLimit in xymatrix), an axodraw v1 SVG binding (1,507).
  - Ruled later 2026-10-10: an environment frame closed by a plain `}`/`\endgroup` recovers as tex.web `off_save` does (M1, ~2,060, unparked: 64y); a locked binding yields only to a redefinition with a different number of mandatory arguments, after minimal repros show the rule well-founded (forwarding 0-argument redefinitions such as `\renewcommand\section{\@startsection…}` excluded; M5, ~160); a heading between `\bibitem`s is an inline sectional block inside the one bibliography (~750); a missing `\usepackage` file gets no OmniBus fallback, only `Warning:missing_file` (pdflatex fails too: 1210.7592 `opex3.sty` not found; shipped copies raw-load); REVTeX 3.0's real options declared in revtex3_support; an implicitly opened bibliography takes a preceding heading-like line as its title, else none (no `\refname`)
- Size: program
- Detail: [`PERFECT_KERNEL_2026-11-13.md`](../archive/PERFECT_KERNEL_2026-11-13.md) close status

### KC — Kernel capability program

- **Kernel capability program** (user 2026-10-11): the open gaps grouped by the missing mechanism behind several of them — K24 one audited A/B comparator (P0), K20 gullet expansion fidelity (four tex.web algorithms: column ends by command code, `\left`/`\middle`/`\right` primitives, §395 extra `}`, peeking macros as one unexpandable step; absorbs queued 64n/64o/64v), K21 environments as TeX does them (`Streamed` vs `Captured`; absorbs the `#body` audit), K22 binding provenance and ownership (FileIdentity, owned sets, corpus-copy audit; version drift and author-shipped copies), K23 the author-block event model;
- next tier C3 placement policy (11,012 `malformed:` first errors), C6 content-aware emptiness, C7 string values for attributes
- State: **ORDERED**: K24 LANDED (`ab_audit`, p0 `1e47551e6c`); manual sweep #149 → K20 G4 → G2 → G3 → G1 → K21, K22's read-only census/audit in parallel → K23 shadow mode
- Size: program
- Detail: [`perfect_kernel/KERNEL_CAPABILITIES.md`](KERNEL_CAPABILITIES.md) K20–K24; evidence [`KERNEL_CAPABILITY_GAPS_2026-10-11.md`](KERNEL_CAPABILITY_GAPS_2026-10-11.md)

### MS — TeX's math-group recovery

- **TeX's math-group recovery** (main session 2026-10-12, task #204) — **65n landed for inline formulas outside alignments** (OD #553): a math shift meeting a `{`/`\begingroup` group opened in the formula inserts its closer and ends the formula there (§1193 + §1064-1065; 2007.11971 13 → 1 errors, 179 → 0 run-together runs, text words 5,268 → 9,865), a `\par` or a DefEnvironment's end in it is "Missing $ inserted" (§1046-1047), a `}` at its math shift ends it when it closes a construct digested as a unit (a box body, an argument digested on its own — content first by main-session decision: `\mbox{$x} after` keeps "after" as text where pdflatex swallows it into the box) and is deleted otherwise (a plain `{…}` group included, as TeX: `{\bf $x} y$ after.` keeps "after." text), one Error "Extra }, or forgotten $" either way (§1069; 1710.02165 29 → 21);
- display math stays tolerant of `\par` (no §1047, by decision);
- since 66w (user ruling 2026-10-14) the `\par` keeps an inline formula open when a math-only token precedes the next `$` (a formula split by a blank line, Perl's content; hep-th9402135).
- REDs dollar_closes_open_script_group, par_in_inline_math_inserts_dollar, stray_brace_then_dollar_keeps_text GREEN.
- **Open**: (1) a formula in an alignment keeps the old recoveries — a cell's `$` may be its template's (math9805003's undefined `{Sb}` in an `align*` lost the alignment when its row `$` closed the `\begingroup`);
- an author's cell formula needs the template's `$` told from the author's (RED paragraph-mode/cell_end_in_inline_math_inserts_dollar; 1210.0368 and 1907.09124, whose deferrals sit in alignments, unchanged);
- run 363 added 1906.07043 (iopart + breqn, which loads amsmath: the "Old form `\cases`" error left `$x>l_0$` inside `{equation}`'s alignment, where a lone `$` does not end the display as §1197 "Display math should end with $$" does — 101 Errors + TooManyErrors where pdflatex gives 9 and a PDF; since 77q the old form is Plain TeX's `\cases` after the error, 1 Error, KNOWN_PERL_ERRORS #993);
- (2) display math has no §1047 (a blank line in `equation` is common), so its stray `}` keeps 65a's inserted `$` (f2 `\[ x } y \]`, a13);
- (3) DONE: boxes-groups/mbox_math_stray_brace_ends_box_not_math GREEN by the unit-construct rule (round 3; round 2's "partner outside" rule lost a1/a2/a16, reverted);
- its residual, a forgotten `$` in a plain group (`Before {\bf see $x} more text.`) runs "more text." as math to the `\par`, as pdflatex — possible refinement by `$`-parity in the rest of the paragraph (odd: delete; even: end at the `}`) (RED paragraph-mode/forgotten_dollar_in_a_plain_group_keeps_the_text);
- (4) the `}`-meets-`\left`-group deletion in inline formulas (65d round 7, h1/d2/e1-e4) is unblocked by (§1065 at `$`) and not done (RED paragraph-mode/brace_meeting_left_group_in_inline_math_is_deleted);
- (5) hep-lat9811036 / nucl-th0401019 run text together from another open construct, not this one
- State: **PARTLY DONE 65n**; (1) next
- Size: M
- Detail: OD #553, #530; `agent_reports/2026-10-12_payload_65n.md`, `_65d.md` rounds 5-7

### BD — A `\DeclareBoldMathCommand` delimiter after `\left`/`\right`

- **A `\DeclareBoldMathCommand` delimiter after `\left`/`\right`** (65j round 3 review): bm.sty's `\bm@define` (:307-316) `\xdef`s `\blangle` to a bold `\delimiter` (`\bm@delimiter`, :416), so `\DeclareBoldMathCommand\blangle{\langle}` then `$\left\blangle x\right\rangle$` is a stretchy bold ⟨ in pdflatex (0 errors);
- ours defines `\blangle` as `\bm{\langle}`, a constructor `\left`'s delimiter scan cannot read: Warning "Missing delimiter (. inserted)" (naming `\bm` on the 65 bundle, `\lx@bm@bold` on 65j), a null `\left` and a non-stretchy bold ⟨ after it.
- Witness 1205.4484 (`\boldlangle`/`\boldrangle`/`\boldlvert`/`\boldrvert`).
- RED `boxes-groups/bm_declared_bold_delimiter_after_left`
- State: **OPEN**, RED only
- Size: S-M
- Detail: OD #544; `agent_reports/2026-10-12_payload_65j.md` round 3

### A2 — Fidelity audit round 2 residuals

- **Fidelity audit round 2 residuals** (silent content/markup losses in "successful" run-336 papers): only the title-`\cite` tooltip (12, low) remains
- State:
  - **OPEN** (12 only);
  - re-read 2026-10-25: entics `\thanksref{ALL}` (10), `$(a)$` marks (15) and the llncs check (16) FIXED 77t, sectsty (11) FIXED 78a;
  - 63j-63m landed 10 classes (63m: group affiliations 14, names past `\\` 13);
  - acmart comma list (2b) 63x (KPE #549), an.cls `\abstract{}` (9) 77b ([silent-loss](SILENT_LOSS_INVENTORY.md) #23)
- Size: small
- Detail: §"Fidelity audit round 2"

### A3 — arXiv html_feedback subgoal

- **arXiv html_feedback subgoal** (user 2026-10-08): 5,970 reader reports → 4,819 papers → 44 problem classes;
- each class verified on head, persisting defects ranked HF1-HF13 — tcolorbox listings one line high (HF1, 37 papers; root-caused: the listings block has no sizer), merged authors of the report set (HF2, 118), binding gaps vs shipped classes (HF3), acmart `\Description` raw TeX and labels on its hidden note (HF4), box font sizes (HF5), deferred typesetting (HF6), error clusters (HF7), pgf text anchors vs amstext (HF11), `\includestandalone` and TikZ residuals (HF12), table pruning (HF13)
- State:
  - **OPEN**;
  - baseline sweep + 4 classes verified (raw-latex-leak 12/15 fixed, tcolorbox 6 fixed + 5 viewer, tikz 6 fixed + 1 viewer, table 10 fixed + 3 viewer, of 15 each);
  - 63m landed HF2 shapes;
  - 63n landed HF1 (listing sizes) and HF4 (`\Description` digested, labels on the float);
  - **refresh 2026-10-19** (user: continue this work under the quality focus): 51 new reports, 33 papers re-converted on int31a — conference-template frontmatter persists (HF14: aero.cls, aistats2027, iclr2027; title from the first heading, merged or missing creators);
  - **refresh 2026-10-21** (HF15): 7 reports (#7162-#7168), 5 papers — 2 fixed on head, 2 fixed with a residual, classes C1 (webofc side caption, FIXED 78e) and C2 (a subfigure panel keeps the page's `\linewidth`, 78d)
- Size: medium each
- Detail: [`perfect_kernel/HTML_FEEDBACK.md`](HTML_FEEDBACK.md)

### A4 — Full arXiv fidelity audit

- **Full arXiv fidelity audit** (user 2026-10-10): a high-performance Rust analysis script over the whole arXiv conversion output for silent content/markup losses (empty frontmatter elements, words lost against the source, ERROR nodes, unparsed-math ratio, misplaced elements), ranked into fix classes — A2's method at corpus scale
- State: **QUEUED, LAST**: after the run-336 Error/Fatal subgoal and the queued payloads reach diminishing returns
- Size: large
- Detail: —

### G1 — Run-329 open residuals

- **Run-329 open residuals** — 17 PushbackLimit Fatals (csvsimple + siunitx `S`), TooManyErrors / never_completed, the `gullet.rs` `handle_template` latent panic, the runtime-bindings `.rhai` fallback, amsppt-as-plain, `.aux` re-read, eplain, calc's `!`, singles
- State: **NEXT** (arXiv success-rate task)
- Size: medium each
- Detail: [archive](../archive/SYNC_SESSIONS_2026-10.md) §"Run-329 and sandbox open residuals (61r-62f, 2026-10-04)"

### D1 — Rulings

- **Rulings**: RULED 2026-10-04 — implement tex.web §392 `\par` in a non-`\long` argument (1001.1670) and restore Perl's `Error:malformed` for DIVERGENCES #189 (prerex section-in-figure): 62g landed (#189: 7 in-scope manuals now report it — biblatex, keytheorems-doc, pdfmarginpar, phonrule-doc, prerex, srdp-mathematik, zx-calculus — so G1 counts 7), 62h landed (§392, DIVERGENCES #442 / KPE #472-473).
- Still pending: `\obeylines` `^^M`;
- `{framed}` item shape;
- biblatex `cite.<n>@<key>` surpass anchors (D15);
- R7 port-or-drop
- State: RULING
- Size: small-medium
- Detail: rows cited

### T2 — Test API stage 2

- **Test API stage 2**: 37 test files still spawn binaries (`Command::new`; cluster_cli 33, cluster_xslt_split 13 …) → the in-process convert API;
- five `[[bin]]`s remain
- State: **OPEN** (stage 1 landed 61a)
- Size: medium
- Detail: `~/data/pk_agents/main/agent_reports/` (61a)

### CI — After the merge into `main`, not before (user 2026-11-06).

- **After the merge into `main`, not before (user 2026-11-06).** **CI under 30 minutes** (user 2026-10-22): the suite is 7,000 tests (≈3.8× v0.7.6's ~1,835, whose last full `main` CI took 22-23 min on the 4-vCPU runner, 2026-08-23) and `perfect_kernel` pushes do not run CI.
- **No CI-workflow edits or PRs until the user's November measurements; localhost measurements only.** Localhost baseline (int64a gates, 32 cores, test profile): 118 s wall, 53.5 core-min;
- p50 0.28 s, p90 0.90 s, p99 2.58 s;
- 17 tests over 10 s = 498 s (15 %: the two `114_streaming_cluster_regressions` shards 72/70 s, `dump_gate_init` 50/26/24 s, `batch68d` census 50/33 s);
- `cluster_package_guards` 4,474 tests / 2,613 s (81 %).
- A release trivial-article conversion takes 0.11 s / 140 MB;
- one guard test run alone in the test profile costs a flat 0.17 s / 107 MB whichever guard it is (three measured), so ≈7,000 × 0.17 s ≈ 1,190 of the 3,208 core-s (≈37 %) is per-process fixed cost (nextest runs each test as its own process).
- Options to measure, cheapest first: (1) shard the full suite over parallel runners (`cargo nextest archive` once, `--partition hash:k/N`);
- (2) a PR tier (fast unit + changed-area guards) with the full suite on `main`/release;
- (3) the per-conversion fixed cost (process start, dump load, post) and the >10 s tail;
- (4) the `ci` profile's opt levels for the workspace crates (the 2026-08 measurement: test CPU 88 → 23.8 min for +46 s build)
- State: **OPEN** — localhost study
- Size: medium
- Detail: memory `project_ci_time_budget_2026_10_22`

### TLY — A target TeX Live year per conversion

- **A target TeX Live year per conversion** (user 2026-10-25, long-term): what a paper finds depends on the TeX Live of its day, and today every answer is the ambient year's.
- Three facets, one missing input (the paper's year → its TL year, bounded by the dumps shipped; never newer than the ambient dump, `project_no_forward_time_machine_dump_oracle`): (1) **kernel** — a command newer than the paper refuses the paper's own definition (`\Ref`, `\clap`: 1307.5170, 1012.2852, 1102.2873, 1308.3100);
- ruled 2026-10-25: legacy-TL compatibility mode from that year's dump, no `\newcommand` exception;
- (2) **file presence** — `latexml_core/src/binding/author_files.rs` is year-blind: `FORMER_TEX_LIVE` answers `\IfFileExists` as present in every year (its doc comments hold the years, from the TL 2007-2024 file lists), a binding for a file TeX Live added later counts as present for a paper older than the file, and `AUTHOR_FILE_STAND_INS` holds only never-in-TL files;
- each binding needs its file's TL year range, read against the target year (`binding_counts_as_file`);
- (3) **binding behaviour** — a class or package whose versions differ by year (the family rule: one binding, union of features, dispatch only on conflict).
- Dump selection today: `dump_paths` prefers the ambient year, else the most recent (`docs/parity/DUMP_DESIGN.md`)
- State: **OPEN**, design (needs the year source: submission date vs a CLI flag)
- Size: family
- Detail: this row

### AT — AutoTeX emulation

- **AutoTeX emulation** (user 2026-10-25, queued near the end, a task of its own): arXiv-specific damage from emulating AutoTeX — (1) the wrong main `.tex` file converted, the whole document wrong;
- (2) an article with a supplement ("multiple top-level `.tex` files"), which classic arXiv turns into one PDF each and concatenates in the order AutoTeX's file-type guessing gives.
- The official arXiv PDFs guide the expected behaviour;
- the arXiv/html_feedback issues labelled `autotex` are the test harness (data `~/data/html_feedback/`).
- Related: a supplement is a second document whose frontmatter does not replace the main one's
- State: **QUEUED** (near the end)
- Size: family
- Detail: this row

### F1 — Per-encoding text commands

- **Per-encoding text commands**: textcomp's symbols now dispatch on the encoding (62r, KPE #489; repro `fonts-nfss/textmu_follows_the_encoding` GREEN).
- Residual: the kernel letters keep Perl's definedness gate (a T1 fontmap slot shared by `\DH`/`\DJ`), and `\<E>-cmd` chains ignore `\cf@encoding`
- State: **PARTIAL**
- Size: medium
- Detail: "FONT — Font-Selection Chain Residuals" below

### F2 — Small RED repros

- Small RED repros: ~~hyperref pdfinfo values expanded as by `\pdfstringdef`~~ (FIXED 78i, OD #824);
- `\vadjust` queue scoped to its list (60k, TeX nest; low return);
- the rest under §"Perfect-kernel RED repros"
- State: **OPEN**, safe now
- Size: small each
- Detail: §Perfect-kernel RED repros

### R8b — forest.sty full support

- **forest.sty full support** (side goal, user 2026-09-05; heavily used on arXiv) — native semantic tree since 56iz (nested inline lists, labels as TeX, node keys; DIVERGENCES #302);
- open: drawing/layout fidelity
- State: **OPEN**, recorded
- Size: large
- Detail: [`perfect_kernel/DIFFICULT_CASES.md` §D10](DIFFICULT_CASES.md)

### R6 — `Collector::rescan` Refactor for Generated Backmatter

- **`Collector::rescan` Refactor for Generated Backmatter**
- State: **OPEN**; `Scan` owns `ObjectDB` by value; generated backmatter lacks full relations/labels
- Size: medium
- Detail: the "Detail" bullet below (moved from SYNC_STATUS "Open items")

- Detail (moved from SYNC_STATUS "Open items"):
- **Symptom:** Generated subtrees (Bibliographies, Indexes, Glossaries) lose ObjectDB relations, labels, and fragids because `Scan` owns `ObjectDB` by value (`latexml_post/src/scan.rs:49`) and cannot rescan generated nodes.
- **Resolution:** Refactor `Scan` to borrow or take/restore `ObjectDB`, enabling clean rescanning of generated nodes and removing fragile ad-hoc registrations.

### R7 — Presentation-MathML **F5** Linebreaker

- Presentation-MathML **F5** Linebreaker
- State: **OPEN**, full linebreaker feature gap needing a port-or-drop scope decision
- Size: family
- Detail: the "Detail" bullet below (moved from SYNC_STATUS "Open items")

- Detail (moved from SYNC_STATUS "Open items"):
- **Status:** The only remaining pMML gap from the MathML line audit (F17 is closed). A full linebreaker algorithm gap requiring a port-or-drop scope decision before coding.

### R3T — tlp.cls `\maketitle` leaves a group open (R3's residual)

- Side finding of R3b, open: a Rust-only `Warning:unexpected:\end{document} … inside a group at level 1` (2606.10056; content intact; suspect the locked `\maketitle` replaying tlp.cls:519-536 `\@ifnextchar [{\m@ketitleone}…` through `\lx@deposit@maketitle`). R3 itself closed; its record in `archive/SYNC_SESSIONS_2026-11.md` "Moved from SYNC_STATUS by the 2026-11-12 compaction (SYNC3)".

### S2610 — Seen on 2610.06709, not investigated (carried from the CorTeX session's report, 2026-11-05)
- A `\footnotetext` note ("Senior coauthors") carries a stray dagger above its rule in the wide layout, from `<sup class="ltx_note_mark">†</sup>` on `ltx_role_footnotetext` (`\lx@note` in `sect03.rs`, `LaTeXML-meta-xhtml.xsl:103`: a mark-less note falls back to †). DIVERGENCES line 1740 records the fallback as out of scope.
- The page scrolls sideways at widths of 700px and below (882px of content), the overflow including `figure.ltx_float.ltx_algorithm` and its listing. Markup or CSS: unknown.
- [dginev/ar5iv-css#55](https://github.com/dginev/ar5iv-css/pull/55), open at the time, fixes the wrapped-note stacking by `.ltx_creator`, `.ltx_role_thanks` and their sibling order: keep that structure stable, or update the CSS with it, when note markup changes.

### S2610 (b) — A `<p>` inside a transformed box's `<span>` (open; seen on 2610.06709, not root-caused)
- `\resizebox`-style display math in an appendix prints `<div class="ltx_inline-block ltx_markedasmath ltx_transformed_outer"><span class="ltx_transformed_inner"><p>…`: 4 of the paper's 4 inner spans (`A6.Ex179.1`, `.Ex180.1`, `.Ex183.1`, `.Ex184.1`, on int139c). A `<p>` is not valid inside a `<span>`, and the outer box is already a `<div>`. Perl's output and the reach are unmeasured. Separate from the frontmatter nesting report (batch 108a), whose authors block is well-formed.

### OLDRES — Open residuals of closed rows (R1, R2, R5; details in `archive/SYNC_SESSIONS_2026-09.md`)
- **R1:** the 117-paper `TooManyErrors:MaxLimit(100)` cluster the seeds came from (2026-08-02 rerun) has not been
  re-measured; its seeds `2605.22927`, `2606.11121`, `2606.01136`, `2605.10685` are clean since 56ks3/56kt. The same
  rerun's `Stomach:Recursion` cluster (55 papers, MIXED) had three REAL-by-count witnesses never followed up:
  `2605.17696` (Rust 144 / Perl 56 errors), `2606.05321` (35 / 15), `2606.08524` (94 / 50).
- **sn-jnl (DIVERGENCES #333):** newer class copies (2404+, e.g. 2605.00003 L1280-1321) define `\toprule`/`\midrule`/
  `\botrule`/`\cmidrule` themselves instead of loading booktabs. CLOSED (verified 77v): since 67z (3a3cbdfd01) the
  binding loads booktabs as the class as distributed does (sn_jnl_cls.rs), so the rules are defined without the paper's
  own `\usepackage{booktabs}`; guard `perfect_kernel_batch77v::sn_jnl_table_rules_without_booktabs`.
- **Equation layout (DIVERGENCES #334):** `eqnarray` after a class's `fleqn` + amsmath is flush left in pdflatex, centred
  here (`ltx_fleqn` is document-wide). `document_class_filename` (content.rs) is overwritten by nested class loads, and
  xkeyval's fallback reads it (`xkeyval_sty.rs:1524`). elsarticle's `\ifpreprint` follows elsarticle.cls:112 (`preprint`
  the default, `5p`/`3p`/`1p`/`final` clear it, :71-87) since 62j (verified on int40c in 78a: "PREPRINT"; guard
  `perfect_kernel_batch61::elsarticle_journal_layout_is_the_jtype_macro`).
- **Cropping (DIVERGENCES #337):** `reflect` is not applied; a negative trim (padding) is clamped, as in Perl; anisotropic
  resolutions crop by the x one; the job key holds the full options, so `[trim=X,clip,width=3cm]` and `[…,width=5cm]`
  crop twice into identical files.

### FONT — Font-Selection Chain Residuals
1. **`\cal ABC` collapses to one `<mi>`**: Drops `class="ltx_font_mathcaligraphic"` (Perl emits three `<mi>` elements, Rust one containing `𝒜ℬ𝒞`). Token grouping and class diverge.
2. **`\DeclareTextCommand`/`\ProvideTextCommand` lack encoding-dispatch chain**: `latex_constructs.rs:6525/6544` bind bare `\cs` to first-encoding expansion permanently.
3. **Minor font registration gaps**: `\DeclareTextSymbol` decodes eagerly instead of installing deferred `CharDef`; `\DeclareErrorFont` is a bare no-op where Perl defines argument as `\relax`.
4. ~~A preamble font switch stays in force in the body~~ FIXED 77u (W17, DIVERGENCES #315 addendum): the begin-document constructor runs latex.ltx's `\init@series@setup` (:13902-13920, `\reset@font`, `\mdseries`, `\let\seriesdefault\f@series`) after `\reinstall@nfss@defs`, so a preamble or class-body font switch does not reach the body (guards `perfect_kernel_batch77u::{preamble_font_switch_does_not_reach_the_body, class_body_font_does_not_reach_the_body}`). ~~Residual: `\normalfont` sets `\rmdefault`, not `\familydefault`~~ FIXED 77u r2 (user ruling 2026-10-20, DIVERGENCES #779): `\normalfont`/`\reset@font` are latex.ltx's (:14113-14122, `\encodingdefault`, `\familydefault`, `\seriesdefault`, `\shapedefault`) and the neutral font of notes and tags takes the same defaults, so a `\renewcommand\familydefault{\sfdefault}` document is sans throughout, as its PDF (guards `perfect_kernel_batch77u::{family_default_sets_the_body, family_default_survives_a_preamble_switch}`). Residual: row 6.
5. **`.bib` author names and year are not sans in a sans document** (77u r2/r3): `\renewcommand\familydefault{\sfdefault}` + a `.bib` bibliography — the title and publisher spans are `font="sansserif"` (the session digests in the defaults where `\bibliography` stands, `lx@bibliography@normalfont`), the `ltx_bib_author` and `ltx_bib_year` spans, which the post stage builds, carry no font; pdflatex sets the whole entry in CMSS10. Fixture `latexml_oxide/tests/cluster_regressions/bib_font_defaults_sans_document.tex`; `06_cluster_bibliography::bib_entries_take_the_defaults_where_the_bibliography_stands` asserts the title and publisher only. Open.
6. **`\textnormal` in maths keeps a fixed serif font** (77u r2): `\textnormal@math` (`$\textnormal{x}$` in a `\familydefault{\sfdefault}` document) is serif, pdflatex CMSS10; the text-mode `\textnormal` follows `\familydefault` (OD #779). Open.
7. **A `\familydefault` the font table does not know falls back to serif only in `\normalfont`** (77u r2, kept by the main session): `\lx@normalfont@base` (sect13.rs) puts serif in force before `\normalfont`'s `\selectfont`; elsewhere `\selectfont` keeps the font in force for an unknown family (`{\sffamily\fontfamily{droidserif}\selectfont x}` stays sans). The neutral font of notes and tags (`font_code_named`) reads only a literal or a chain of parameterless macros: opensans.sty's `[default]` (:160-161, `\familydefault` = `\opensansfamily` = `\opensans@family{…}`, "opensans-TLF", not in font.rs's table either) stays serif where pdflatex sets Open Sans. Open.
8. **Math a package makes sans stays serif** (77u r4, review probe sfm; base and r3 alike): sfmath.sty (:329-344,
   `\SetSymbolFont{operators}`, the `SFMath` letters), arev.sty, cmbright.sty (:29-33, the `cmbrm`/`cmbrs` symbol fonts)
   and beamer's default sans math (beamerbasefont.sty:205-222, `\SetSymbolFont{operators}{normal}{OT1}{cmss}…` unless
   `professionalfonts`) set a formula's letters and digits in a sans font (pdflatex `pdffonts` CMSS/HFBR); here the
   letters are `<mi>` italic serif. A formula's token fonts are the
   text default's (OD #780), and none of these bindings declares a sans math version (`\DeclareSymbolFont`/
   `\SetSymbolFont` for `operators`/`letters`). Fix: a binding-level math default (the family of the `operators` and
   `letters` symbol fonts) read where `finalize_rec` resets an `ltx:Math`. Open.
9. **Math glyphs of a raw math-font package's own fonts** (89a residuals; FIXED there: a symbol-font name given by a
   macro, mathdesign — and a kernel or AMS name at its fontmath.ltx/amssymb slot in a font with no map, now the token
   LaTeXML's own binding makes of it, kpfonts, raw newtxsf, eulerpx; newpxmath and newtxmath are bound and untouched;
   OXIDIZED_DESIGN_DIVERGENCES #910, the msam/msbm/cmsy/cmmi map slots KNOWN_PERL_ERRORS #1202). Also open: a raw
   kernel `\mathchardef` LaTeXML keeps prints the low byte of its code (fontmath.ltx:268-269 `\varbigtriangleup`
   `\mathchar"2234` as `4`, `\meaning` `\char"8756`; pdflatex △), and a symbol whose font HAS a map takes the map's
   glyph and the class's role, not the binding's (oz.sty's `U/msa` `\Cap` ⋒ BINOP where kpfonts' is ⋒ ADDOP
   `double-intersection`; a raw OMS `\mid` `|` RELOP), and mdsymbol's `\SetSymbolFont{symbols}{normal}{U}{MdSymbolA}`
   for an already declared font (mdsymbol.sty:383-390) is not modelled: its symbols decode through cmsy's OMS layout
   or print a stand-in (`\Cap` ⊥, `\blacktriangledown` ⊎; 339 of the 402 reference names in a probe), and a binding's
   limits placement is not carried (a redeclared `\sum`/`\bigcup` sets display limits as scripts; no corpus witness;
   RED repro fonts-nfss/redeclared_mathop_takes_display_limits). FIXED 89b (B0, user ruling 2026-10-29): an
   undecodable slot is U+FFFD, never the slot as a wrong ASCII stand-in (`\neq` as `,`, Ω as a newline), and each symbol
   font that loses glyphs says so in one `Warning:missing_font_encoding:<enc>/<family>`, where such a symbol is first
   printed — raised when the document absorbs its box, so a symbol only digested (program.sty's savebox, a
   `\settowidth`, a discarded hold) says nothing (OD #27; guards
   `perfect_kernel_batch89b::*`; 1502.03923, 2402.09138, 2008.13643, 1604.04618, 2307.11186). Open, the text side's
   `\lx@unmapped@text@symbol` (a macro expanding to nothing) still warns at expansion and sets its key there, so a
   text symbol expanded only under a discarded hold or in a box never printed warns or is silenced alike as 89b r1's
   math symbols were (minimal: fonts-nfss/text_symbol_of_an_unmapped_encoding_warns's `XX` preamble, then
   `\sbox0{\textxxa}Hello.` → 1 Warning, pdflatex prints "Hello."); a box of its own would change its expansion. A kernel accent a
   package redeclares at another slot of an undecodable font is U+FFFD over its base since 89b. Before, its token was
   empty and MathML filled it with the accent's `name` (`<mo>hat</mo>`, presentation.rs:1186; Perl MathML.pm:711), and
   an align cell holding only the accent and its base was dropped whole (1902.03183 eq. 9 `\bar{u}`, restored by 89b;
   guard `perfect_kernel_batch89b::undecodable_math_accent_is_fffd_and_warns`): newtxsf's `\hat`/`\bar`/`\tilde`/`\dot` in `lettersA` and `\vec` in `symbols`
   (newtxsf.sty:301-313, :1332), and mathabx's `\widehat`/`\widecheck`. These are 1,093 tokens in 16 papers of pop89a:
   2106.08363, 1808.01384, 2406.11942 and 2607.15091 among them. FIXED 89c (OD #27): a kernel accent (fontmath.ltx's
   thirteen) undecoded in a declared font with no font map is the kernel binding's token for its name, at any slot
   (`reference_accent`, checked by rendering newtxsf, asmeconf, mathabx.dcl copies), and `U/eur` decodes through OML at
   the 111 slots eurm10 shares with cmmi10 (program.sty's `\powersetsymbol` ℘); the 17 it lacks are gaps of the font
   (`U_eur_fontmap_lacks`), where neither a kernel accent nor a kernel symbol decodes by its name (`\vec` "7E, `\star`
   "3F: U+FFFD and the font's Warning, as pdflatex prints nothing), as are msbm's five ("5F, "62-"65: `\Cap` declared
   in `AMSb` at its `AMSa` slot "65; review 89c r2 S1), every mapped `U` family's gaps generated by tftopl
   (`U_FONT_GAPS`, gen_reference_math_slots.py `--u-font-gaps`), while the msam/msbm maps' empty slots that hold a
   glyph with no single character (msbm's negated pairs, msam's `\dabar@`; oz.sty, zed-csp.sty) still decode by name
   (`symbol_font_lacks_slot`); guards `perfect_kernel_batch89c::*`. FIXED 89d
   (OD #27): an over accent LaTeXML's own package bindings define, where every binding defining it makes the same
   token, decodes by its name too (mathabx's `\widecheck` ˇ, 2607.15091 88 tokens; twenty names, generated,
   `\overleftrightarrow` left out as amsmath's and mathabx's bindings disagree, which TeX does not settle: tex.web §738
   `make_math_accent` walks the accent's charlist to the widest successor that fits, so a `\mathaccent` can grow and
   "not stretchy in TeX" is no premise (review 89d r1 open question 2); a name some definition makes other than as
   such an accent is left out too, none today (gen_reference_math_slots.py `binding_definitions_otherwise`); guard
   `perfect_kernel_batch89d::package_accent_decodes_by_its_name`). Open: a letter
   `\DeclareMathSymbol` puts in an upright font is italic (`\DeclareMathSymbol{\myA}{\mathalpha}{operators}{"41}` →
   `font="italic"` A, pdflatex upright; Euler's α alike; deferred: styling, no content lost; RED repro
   fonts-nfss/declare_math_symbol_letter_in_an_upright_font_is_upright); a raw `\mathaccent` in a family with no font
   map is an empty `<XMTok/>` with no Warning, on int120a and 89c alike (newtxsf, `$\mathaccent\numexpr"7000+
   \symlettersA*256+223\relax{x}$` → pdflatex x̂; OD #27 covers only `\Declare*`; deferred; RED repro
   fonts-nfss/raw_mathaccent_in_an_unmapped_family_is_counted); mdsymbol's `\widehat`/`\widetilde` in its
   `largesymbols` (`U/MdSymbolE` "72/"78) decode through cmex's OMX map as ⎷ and ↑, and its `\vec` at "84 — outside
   cmex's slots — is U+FFFD with the `OMX/cmex` Warning (the `\SetSymbolFont` gap above). Open, each a slot
   `\DeclareMathSymbol` declares in a font with no map, now U+FFFD and counted: (B3, HARD, deferred) the layout from the TFM's
   coding scheme: `U/fsy`'s `zplmr7t` says "TEX TEXT" (OT1) and `zplmr7m` "TEX MATH ITALIC" (OML), trustworthy only for
   those two strings — msam10/msbm10/esint10 claim false ones (heppennames2.sty:117-151 via cms-tdr.cls:167;
   2307.11186 147 tokens, 2507.13469; minimal: `\DeclareFontFamily{U}{fsy}{}\DeclareFontShape{U}{fsy}{m}{n}{<->s*[1.0]zplmr7t}{}`
   `\DeclareSymbolFont{ugrfr}{U}{fsy}{m}{n}\DeclareMathSymbol{\Uplambda}{\mathord}{ugrfr}{"03}` → pdflatex Λ, ours U+FFFD);
   package data, a binding row each: esvect's `\vv` (`\fldr`/`\montraita` are arrow fragments, no Unicode; esvect.sty:28-29,
   1502.03923), cmll's `U/cmllr` table (⅋ `\invamp` at 0, cmll.sty:32/87; 2402.09138), kpfonts' `symbolsC` (150
   symbols at txfonts' `symbolsC` slots, no `txsyc` table to share; `\neq` at 44).
10. **A mapped font's gaps are recorded only for the `U` families** (89c r3, review 89c r2 S1 "same pattern"; no
   witness): a reference name declared at a slot whose map entry is empty decodes by its name (#910) unless the slot is
   a recorded gap (`symbol_font_lacks_slot`), and gaps are recorded, from tftopl, only for `U/msa`, `U/msb` and `U/eur`
   (u_fontmap.rs `U_FONT_GAPS`). The same holds for every other encoding map with empty slots at a reference slot:
   OMX "75-"77 and "7A-"7D (cmex10 has glyphs there, the kernel's `\braceld`…`\braceru`, so no gaps for cmex, but an
   OMX font of another family may lack them), TS1's gaps (a TS1 family without the full set), and OML families other
   than cmm/eur (a font lacking cmmi's slots). The general mechanism: read the actual TFM's character info at conversion
   time for any mapped symbol font (any encoding, cm included) — a slot the font in force lacks is a gap, U+FFFD with
   "has no character at slot" — in place of the static table. Deferred: no TeX Live package or corpus paper declares a
   reference name at such a slot (review 89c r2 scan); minimal:
   `\usepackage{amsfonts}\DeclareMathSymbol{\Cap}{\mathbin}{AMSb}{"65}` `$a\Cap b$` (fixed by the table, the shape
   the general mechanism would cover for any font). ~~The generator's `U_FAMILIES` font list is typed by hand~~ FIXED
   89d (review 89c r3 N1): it reads each `u<family>.fd`'s `\DeclareFontShape` fonts through kpsewhich and stops on a
   difference from `U_FAMILIES`, takes the TL year from `tftopl --version`, and stops with a message on a TFM with no
   characters.
11. ~~**bbold's map is encoding-wide, so it decodes every unmapped `U` family**~~ FIXED 89d except the bbm/bbmss
   alias (row 12) (review 89c r3 P1; Perl the
   same, bbold.sty.ltxml:30, KNOWN_PERL_ERRORS #1203; OXIDIZED_DESIGN_DIVERGENCES #914): `bbold_sty.rs` registered
   `U_fontmap`, so beside `\usepackage{bbold}` every `U` font without a map of its own (stmaryrd, mathabx copies,
   newtxsf; and `U/msa`/`U/msb`/`U/eur`, whose u_fontmap.rs never loaded) decoded through the blackboard map, silently
   (`\widehat` 𝕡, 0 Warnings). The map is now bbold's own families' (`U_blackboard`, `U_bbold`), read by `decode`,
   `decode_string`, math characters (`decode_in_font`) and `\usefont{U}{bbold}` without a `U` map; guard
   `perfect_kernel_batch89d::bbold_map_is_its_own_familys`. No other binding registers an encoding map under a shared
   encoding.
12. **bbold's map reaches bbm's and bbmss's fonts through the shared `blackboard` alias** (review 89d r1 S1; the same
   on 89c): font.rs's family table (font.rs:184-186) names `bbm`, `bbold` and `bbmss` alike `blackboard`, the family
   bbold_sty.rs's `U_blackboard` map is keyed to, so beside bbold `{\usefont{U}{bbm}{m}{n}R\char"0B\char"00}` is
   ℝαℾ, where bbm10 (58 characters) has nothing at "0B or "00 and pdflatex prints ℝ alone (four "Missing character"
   lines for bbm10 and bbmss10); without bbold it is RﬀΓ (OT1, row 13). Fix: key the map to the NFSS family before
   font.rs normalises it, and give bbm/bbmss their own tables (tftopl) or their gaps. RED repro
   fonts-nfss/bbold_map_reaches_bbm_through_the_blackboard_alias. Open, a later batch.
13. **Text in a `U` font without a map decodes through OT1, silently** (review 89d r1 open question 1; #645's
   `\lx@fontencoding` fall-back): 2003.08144's fourier-orns `\leafNE` (`{\FourierOrns G}`, `U/futs` "47) prints `G`,
   pdflatex fourier-orns' leaf; minimal `\usepackage{fourier-orns}` `A\leafNE B` → AGB, 0 Warnings. Direction (the
   reviewer's and 89b's math rule, user ruling 2026-10-29): U+FFFD and one Warning per font, unless a table gives the
   glyph. It touches every text `U` font and the `\cf@encoding` dispatch, so its own batch with an A/B. RED repro
   fonts-nfss/text_in_an_unmapped_u_font_is_not_ot1.
14. **The AMS fonts are an encoding to font.rs, so a family change does not leave them and NFSS reports the alias**
   (review 89d r1 P1, P2; the same on 89c): font.rs maps `msa`/`msb` to the encodings `AMSa`/`AMSb`
   (font.rs:190-191), so `{\usefont{U}{msa}{m}{n}A\fontfamily{cmr}\selectfont B}` is ⊐⊳ (pdflatex ⊐B) and
   `{\usefont{U}{msb}{m}{n}R\rmfamily S}` ℝ𝕊 (pdflatex RS), and inside `\usefont{U}{msa}` `\f@encoding` and
   `\cf@encoding` expand to `AMSa` where TeX says `U`. Open.
15. **A raw `\mathchar` in an AMS family, and `U/msb`'s multichar slots** (review 89d r1 P4, P5; the same on 89c):
   `$\mathchar"0\A04$` (amssymb, `\edef\A{\hexnumber@\symAMSa}`) decodes through OT1 as Ξ (pdflatex msam10's ■), and
   `"2\A01` as Δ (pdflatex ⊞); and `U/msb` has no family multichar table, so AMSb's negated pairs (the empty msbm map
   slots holding two-character glyphs) are not reached through it, a sibling of 89d's family multichar reading. Open.
16. **`\Pisymbol{psy}{97}` is an empty box with 0 Warnings** (review 89d r1 P3; Perl the same, pifont.sty.ltxml:21-24):
   pdflatex prints α (Symbol's "61). A silent loss: the box should carry the psy glyph (a `psy` table) or U+FFFD with
   the font's Warning. Open.
17. **(perf) `fontmap_family_key_syms` allocates two `String`s per math character** (review 89d r1 N3, SUSPECTED
   negligible): its memo is keyed by `(String, String)` (content.rs `FONTMAP_FAMILY_KEY_MEMO`, the lookup at
   content.rs:6346), so every decode in a family pays the allocation the R6 audit removed elsewhere; key it by
   `SymStr`. For a perf batch, measured with `perf stat -e instructions:u`.

### FRAG — Fragid Parity Open Items
1. **`associateNode` (Post.pm L508-585) unported**: Generated MathML/OpenMath nodes carry no `xml:id`, so `convertedIDs` and pmml↔cmml parallel cross-linking do not exist.
2. **`in_page_id` lacks `labelids` and `split_from_id` branches**: Affects `--splitnaming=label*`.
3. **`strip_ref_display_fragids`** (crossref.rs:131): Matches `//ltx:ref//*[@fragid]` wholesale; narrow to IDs absent from the ObjectDB.
4. **`make_sub_collection_documents` returns `vec![]`** (collector.rs:141): `--splitindex`/`--splitbibliography` drop entries past first initial.

### AR5IV — ar5iv tracker residuals (frozen sweep: `archive/AR5IV_DIAGNOSTICS_2026-08-14.md`)
- **Close-out pending:** the screened issues (the ~48 already 0-error + the 16 fixed by PR #306) are still OPEN on
  dginev/ar5iv (2026-09-27) but for #503 and #555 (closed 2026-07-19); #546, #550, #598 went 0-error on 2026-07-20; close via a maintainer batch list after an ar5iv redeploy, spot-checking each reported
  symptom — never post unilaterally.
- **Rust-only:** #472 `2311.06609` siamart paper-local `code` env (`list`+`tabbing`+`\mathcode`+`\mynewline`, inline
  `$…$`), 82 vs Perl 39 (the 07-18 reclassification; 17 in the archive's 10×-parallel table); #556 `2508.07407` tikz `calc`-coordinate cloud loop, contained (31 KB salvage;
  `docs/reproducers/tikz_calc_node_recursion_2508.07407.tex`).
- **Unclassified since 2026-07-20:** #520 `2412.06264` 337 `\or` at `\end{document}` (deferred-content `\ifcase` leak);
  `2305.05665` 33 macro-generated `unexpected:_` (not axessibility, not ar5iv-only); #558 `2301.12995` 16
  `\@end@tabular`; #473 `2310.17416` 9 errors after the blkarray binding, whose `block` `(`/`[` sub-region delimiters are
  dropped (blkarray_sty.rs:14-21).
- **Grew since the sweep:** #576 `2511.16624` — 4 → 2 errors after the fairmeta binding, now 9 in cortex 2026-08-26 (8×
  `\noalign`, `{subfigure}` undefined): a new cause, untriaged.
- **Shared, surpass candidate:** `2604.16007` acmart `\@ACM@balancefalse`/`\@ACM@pbalancefalse` undefined (acmart.cls:123
  `\define@boolkey`; neither binding defines them).

### ROW0A — M3: the manuals' remaining regressions (post-merge lines FNTN, GINS, TUZK; moved from SYNC_STATUS "Detail for the live pre-merge rows" at the int171a fold, DG 2026-11-12)

- Row 0 (the TeX Live manuals, every regression addressed before the merge: met at sweep #152, held through #156; its record in the archive's SYNC3 section) leaves only these deferred REDs.
- **M3: the manuals' remaining regressions**, F1-F10 fixed (`perfect_kernel/MANUAL_REGRESSIONS.md`, guards `perfect_kernel_batchm3`).
- **Deferred, each with its evidence:** F11 `\fontname\font` under NFSS (typog-example: `cmr10` vs `LinLibertineT-tlf-t1`, tex_fonts.rs:150, `\projectoutfontname##1-##2-##3` runs away; needs `\font@name` to TFM through `.fd`; `\fontname` in 2,027 census papers);
- `\includegraphics` global vs `\lx@Gin@include` local (graphicx_sty.rs:133, :163; draftfigure);
- tuzuk's 2 Errors vs pdflatex's 1.
- **floatrow-rus is no deadline defect:** a TeX loop in xkeyval's `\XKV@f@r` under a `\the` its own cascade redefined (doc.sty v3 has no `\Describe@Macro`, so `\DescribeMacro{\DeclareNewFloatType}` runs the command; pdflatex stops at the absent picins.sty, l.95).
- `--timeout` stops it (Fatal:Timeout at 20, 30, 170 s);
- the sweep's 124 is run_doc.sh's outer `timeout` of the same length winning the race.
- Open on it: `\def\a}` (KPE #1216, in gullet.rs) and a Timeout's 39-byte XML (`digest_internal`, "not recovering", R35.A).
- Left of F4: an `\item`'s `\everypar` (KPE #1214), tabularx's X, tabulary's columns, wrapfig's body (RED `boxes-groups/everypar_in_tabularx_tabulary_wrapfig_red`).
- **The review's fix round (M3r2):** `lstlisting` declared at `\begin{document}` (KPE #1217; 2405.15073), `\end`'s own test of `\protect` with a siunitx `S` cell's read of it (2505.21533, 2105.06936), the case changer's `\begin`, `\end`, pgfmath's array text (OD #973), tabularray's `preto`, `appto` (OD #976).
- **REDs:** `graphics-tikz/pgfmath_string_and_units_in_arithmetic_red`, `graphics-tikz/pgfmath_string_keeps_protected_commands_red`, `expansion-primitives/afterassignment_through_a_toks_assignment_red` (KPE #1215's sibling, nothing relies on it), `alignment-bindings/tblr_inline_expl_command_in_a_key_red`, `listings-algorithms/listings_numberbychapter_red`.
- **Post-release (user 2026-11-06):** Timeout handling: `run_doc.sh`'s outer `timeout` margin, `status=124` on the Timeout Fatal, `scoreboard.py` and `sweep.sh`'s reading of it, a Timeout's salvage.
- **Left by the re-review (revM3r2P1), synthetic, each a RED repro or an OD #973/#976 line:** `width({"a"})` 0.0 with no Error, a sublist of one number returned as text, a spanned cell's `preto` lost with no Warning, an `S` cell ended by a `\let` copy of `\end`.
- `\end` now loses its meaning too if a spurious message under `\globaldefs` leaves a display `\protect` global (no oracle: pdflatex stops; `\begingroup\globaldefs\@ne\PackageWarning{p}{note}\PackageInfo{p}{n}\endgroup`).
- **Noticed by M3r2, no fix yet:** `xpeekahead`'s lost "something else" lines and `pkginfograb`'s missing paragraph (both match the base, so not M3's), and book-class listings print "Listing 1" where pdflatex prints "Listing 1.1" (`listings_numberbychapter_red`; Perl shares it, a fix changes `xml:id`s).
- State: F1-F10 done, 3 deferred
- Size: S
- Detail: `perfect_kernel/MANUAL_REGRESSIONS.md`

### T1 — Repro suite move (moved from SYNC_STATUS "Detail for the live pre-merge rows" at the int171a fold; DG 2026-11-12: after the merge)

- **Repro suite move**: `tools/perfect_kernel/repros` (1,469 files) → `latexml_oxide/tests/repros` header-contract trials (release CI + `LATEXML_FULL_TESTS=1`);
- drain `tools/`
- State: **OPEN**, not started (user 2026-10-02)
- Size: large
- Detail: memory `project_repro_suite_move`

### ODR — residual lists moved out of OXIDIZED_DESIGN_DIVERGENCES (2026-11-14 rationalization)

Moved verbatim from the OD entries named, which now keep only their rule and point here; each is a line of SYNC row R's
"After the merge" list under the same id. Open unless a line says otherwise.

#### ODR1 — OD #973's pgfmath residuals

**Left, wrong numbers with no Error** (repro graphics-tikz/pgfmath_string_and_units_in_arithmetic_red): a `"` operand inside a formula, `"1"+1` (pgf 2.0, ours 0.0), `("a")`,
`dim("a")`, `"a"==1`, `"a"+"b"`, `max("a",1)`; a unit after an array primary, `{1,2}[0] pt`, `3*{1,2}[1]pt`, `{10,20}[1] mm`, where pgf errs; `({1,2,3})[1]`, `({1,2,3}[1])`
(ours 1, 2; pgf out of bounds); `\nums[1]*\dimexpr 1pt\relax` (pgf 2.0, ours 0.0); `{1+2}*3`, `{2}*3` (grouping skipped; pgf "Missing number"); `{1,2}+1`; `{}` (pgf empty, ours 0.0); `-{1,2}[1]`
(pgf `.`, ours -2.0); `int({"a"}[0])` (pgf `a`, ours 0 and an Error); a macro holding `{1}{2}{3}` is no array to index (pgf `{3}{1}`, out of bounds); an unindexed list as an argument, `ifthenelse(1,{1,2},3)` (pgf `{1}{2}`, ours 1.0);
a user function's array or text argument, `f({"a","b"}[0])` (pgf `a`, ours 0.0 and an Error). **Left, from review revM3r2P1 (pdflatex vs ours):** `width({"a"})`, `height({"Q"})`, `depth({"Q"})` 5.00002, 6.83331, 1.94444 vs 0.0 with no Error (repro graphics-tikz/pgfmath_width_of_a_braced_string_red); a sublist of one number, `{{1},{2}}[0]` 1 vs `{{1}}` (repro graphics-tikz/pgfmath_lone_number_in_a_sublist_red); `{"a"}+1` 1.0 and 2 errors vs 0.0 and none; `{ab}[0]` an Error vs none; `{"{a b} c","d"}[0]` `a b` vs `{a b} c`; `{"a{b c}","d"}[0]` `ab c` vs `a{b c}`; `ifthenelse(1,{"a"},2)` `a` vs 0.0; `ifthenelse(1,"a b",2)` `ab` vs `a b`; `{{{"a"}}}[0]` `{a}` vs `{{{a}}}`; last digits on `1 cm`, `-1cm`, `1in` (73.26999 vs 73.27), `1mm`. **Left, a `\protected` command in a string** (repro graphics-tikz/pgfmath_string_keeps_protected_commands_red): `{"\textbf{A}","b"}[0]` prints A in pgf, whose `\edef` stops
at it; the native parser expands it, text and Errors.

#### ODR2 — OD #976's tabularray `preto`/`appto` residuals

An inline key's `\my_later:n` under `\ExplSyntaxOn` reads as `\my`, `_` (repro
alignment-bindings/tblr_inline_expl_command_in_a_key_red). An inner key's two-argument form, `cell{1}{1}={r=2}{preto=s}`, `cell{1}{1}={c=2}{appto=t}`, loses its span and its text with no Warning: `tblr_cell_styles` reads the value as one key list, and `tblr_keys` finds no key name before its first brace (repro alignment-bindings/tblr_preto_in_a_two_argument_cell_key_red). `\SetCell{preto={},appto={}}` warns of a lost text ''. `\SetTblrInner{cells={preto=n}}` with `Q[preto=p]` prints `npaq`, pdflatex `pnaq`.

#### ODR5 — KNOWN_PERL_ERRORS #1267 (formerly OD #327): box sizes, K18 step 2

- `\raisebox`'s `[height][depth]`. latex.ltx reads them after the box, with `\height` etc. measuring it; here `\height` is a 0pt stub, as in Perl. RED repro `boxes-groups/raisebox_optionals_measure_the_box.tex`.
- `\resizebox{1em}` is 10.00002pt (Perl's); pdflatex's 10.00081pt comes through `\Gscale@div`.
- makecell and diagbox still store string sizes.
