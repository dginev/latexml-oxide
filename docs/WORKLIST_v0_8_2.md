# v0.8.2 worklist

The tasks of v0.8.2, by theme, in the order the themes are taken (the plan: [`MASTER_PLAN.md`](MASTER_PLAN.md) §3). Not started before
v0.8.1 ships (DG 2026-11-28), except what the master plan names. The rules of [`SYNC_STATUS.md`](SYNC_STATUS.md) hold here: a row is
`  - ID — [tag] task; weight` (easy 1, medium 3, hard 5; a row without a number is not yet weighed), a solved row is deleted by its
pull request's fragment in `rows/unreleased/`. Within a theme the rows stand in the order they were filed; the first rows of each
theme are the older, ranked ones. A new row is appended to the last section and is given its theme at the next pass
(`kit/rowcount.py` counts; the themes were assigned on 2026-12-30).

## 1. Macro faces

A bound name has the macro LaTeX has (`\meaning`, etoolbox, command hooks, `\@saveprimitive`, `\ifx` flags, robust commands), built only when asked; and the audit of the `@` internals a binding defines. The head of v0.8.2 (DG 2026-12-30): MACROFACE first, ATINTERNALS second; the parked hooks batch (PRETOWRAP) waits for it.

  - MACROFACE — [expansion] one core service gives the macro LaTeX has under a bound name (`\N␣` with its parameter
    text), built lazily when `\meaning`, etoolbox, a command hook or `\@saveprimitive` asks; ordinary conversions
    byte-identical; an OD entry. Head of v0.8.2 (DG 2026-12-30, queue 120; QA51-QA53). Starts from the parked hooks
    branch `pk/PRETOWRAPm` (its `parameter_macro` stays, `leading_arity` goes); `ADV_ABSTRACTIONS`, `ADV_HOOKSTORE`; 5
  - ATINTERNALS — [binding] the signature audit extends from public names to the `@` internals a binding itself
    defines (the `\hyper@normalise` class; DG 2026-12-30, queue 121): kind, prefixes, parameter text and
    expandability against pdflatex, per binding file (`kit/sigcensus.py --binding`). First run, hyperref: 167
    names, 35 differ (19 in parameter text); candidates, not verdicts; `SIGCENSUS_HYPERREF`, `ADV_ABSTRACTIONS`; 3
  - PRETOWRAP — [expansion] etoolbox's `\appto`/`\preto` family and `\pretocmd`/`\apptocmd` on a binding that takes
    arguments: LaTeX's top-level macro takes none, ours does, so the hook scans into the `}` or is lost (29 papers
    and LOSTBIBHOOKREG; `RC_FULLRUN_BRACE` 2). Parked after four rounds: branch `pk/PRETOWRAPm` with its guards
    and the rows of its fragment (APPTOAFTERGUESS, APPTOMIDOPT, HOOKCLEVERHYPER, XPATCHPLAININNER, …); MACROFACE
    replaces its machinery; `ADV_HOOKSTORE`, `REV_PRETOWRAP_r4`; 5
  - QA48 — LaTeXML's own hooks onto LaTeX3 hooks (after QA47B); 5
  - QA51 — Macro faces: the `\meaning` census (sized: 241 macros read as primitives, 276 other bodies); 3
  - QA52 — Our reply to BM's "What do you think?" on macro faces; 1
  - QA53 — Macro faces in the definers, subsystem by subsystem, an A/B each, proposed upstream; 5
  - SHIT — `\shortintertext` reverts as `\intertext` (mathtools `\let`; the macro-face design); 1
  - DEFINERLIST — one shared, public list of LaTeX and TeX definers in `latexml_engine`, read by meaning, for
    `icml_support_sty.rs` `NOT_COPIED` and `frontmatter_stores.rs`'s private `WRITERS`, `COMMAND_DEFINERS` and its
    setter reader's lists (the DATEICML writer's option (a)); 1
  - LOCKSIDEFX — one principled rule for what a refused definition defines on the side (an `advisor` design study):
    the definition lock (D1; OD #482, #500, #568) refuses a paper's redefinition of a kernel or binding command, and
    with it the helpers or counts that redefinition sets — mlbib/astron/ACM `\citeauthoryear` inside their own `\cite`
    (per-shape rule `label_macros_from_refused_cite`, OD #88; PR #958, REGFIX-F), amsppt copies' self-redefining
    `\title` (outer accepted, inner refused: an endless recursion; REGFIX-D), a replay's local change to an existing
    switch (REPLAYSWITCH). (bullsrsl's author count was not this: the kernel's store overwrote the class's own
    `\@author` helper, REGFIXG.) Replace the per-shape rules with one mechanism; 5
  - AMSDEPOSIT — amsart's `\@settitle`, `\@setdate`, `\@setsubjclass`, `\@setkeywords`, `\@adminfootnotes`,
    `\@setcopyright`, `\@maketitle@hook`, `\@cleartopmattertags`, `\thanks@warning`, `\@setcontribs` are undefined in
    `ams_core_cls.rs` (Perl's neither), so a document's own `\@maketitle`/`\maketitle` deposit that calls them is
    dropped with an Info ("raised 4 error(s)"); in REGFIXX's 200-paper census ~128 redefinitions call `\@settitle`, ~70
    `\@setdate`, 84 `\@maketitle@hook`. Defining them faithfully changes output (an empty `\@date` gives "Date: ."):
    (a) define + A/B the deposit population, (b) define but keep the deposit dropped while the frontmatter owns the
    fields, (c) leave — DG ruling; 3
  - PATCHCMDCATCODE — `\patchcmd` rescans and rebuilds a body under the style-file catcode table (`tokenize_internal`,
    etoolbox_sty.rs `\patchcmd` closure); TeX's `\etb@ifscanable`/`\etb@patchcmd@scantoks` (etoolbox.sty:1219-1234,
    :1373-1379) use the current catcodes with `@` a letter. So a patch TeX makes is refused where a character's catcode
    differs (`\catcode`\_=12`, ngerman `"`, babel french `:` inside the document); base applied it but rebuilt the body
    wrongly. Our `\ifpatchable` (raw `\etb@ifscanable`) says yes there. Probes `scratch_revMEANINGPROTECT3/t/q10.tex`; 1
  - APPTOTEXTBF — `\appto\textbf{[A]}`: 5 Errors and the rest of the document lost (base the same); our `\textbf` is a
    macro taking arguments, TeX's the robust `\protect \textbf␣`. Probe `scratch_revMEANINGPROTECT3/t/q7.tex`; 1
  - APPTOCITEHYPERREF — `\appto\cite{[C]}` under hyperref prints "[]" (the citation lost); pdflatex "[1, C]" (base the
    same). Probe `scratch_revMEANINGPROTECT3/t/q9.tex`; 1
  - PRETOLOCKEDINFO — `\preto\section{[S]}`, `\preto\footnote{[F]}` are dropped under "Info:ignore … Ignoring
    redefinition" with no Warning, so the loss is not counted (base the same); pdflatex prints the hook. Probe
    `scratch_revMEANINGPROTECT3/t/q9.tex`; 1
  - PRETOLABELFATAL — `\preto\label{[L]}` ends in `Fatal:Stomach:Recursion` (base the same; pdflatex 2 errors):
    `\appto`/`\preto` have no `\ifdefmacro` test, so a non-robust binding is wrapped into a self-call. Probe
    `scratch_MEANINGPROTECT/r3/lk.tex`; 1
  - XAPPTOCMDARGS — `\xapptocmd` with a nonempty hook on a robust binding that takes arguments (`\mbox`, or `\frac`
    after `\xpretocmd`): TeX appends to `\N␣`'s body; ours warns and takes the failure branch. RED
    `package-bindings/xpatch_appends_to_a_robust_inner_red`; 1
  - IFXFLAGS — `\ifx` ignores `\long` and `\protected` (and `\outer`) where tex.web distinguishes them:
    `\def\a{x}\protected\def\c{x}` compare equal (probe: pdflatex "AC:FALSE. AD:FALSE.", ours "AC:TRUE. AD:TRUE."); Perl
    `Expandable::equals` the same (the note IFXPROTECTED, folded here); needs its own A/B; 2
  - NTHMSTAREND — [binding] ntheorem's `lem*` shares `\endlem` (ntheorem.sty:762-763), so a later `\apptocmd{\endlem}{
    EW}` shows in `lem*` too (pdflatex "Star. EW"); ours drops EW, `lem*` having its own end; base the same; 1
  - MATHGIVENIDENTITY — [expansion] a kernel math symbol is a math primitive with a number, not a `\mathchardef`:
    `\meaning\partial` is not `\mathchar"140`, and `\mathchardef\x="140 \ifx\partial\x Y\else N\fi` prints N
    (pdflatex Y). amsmath.sty:318-322 tests `\meaning\coprod` against `\mathchar"` to decide whether to redefine the
    big operators (our amsmath binding reads `is_expandable` instead, amsmath_sty.rs). Synthetic; 5
  - QA47R — the kernel hooks' residuals (#856, #862, #869; QAB1, revQAB2b; QA47RA closed the DefEnvironment begin hooks'
    `\@currenvir` and `\@currenvline`, OD #1242; their end-side frame was QA47RE, OD #1248): the label hook runs after
    the label is recorded (`macro-state/label_hook_sets_the_reference_text_red`; not an ordering matter: our `\ref`
    prints the step's tags, never `\@currentlabel`, so it waits on the author-set `\@currentlabel` mechanism,
    `lists/item_label_sets_currentlabel_in_a_nested_list_red`, deferred 2026-10-20); `\emph` calls no `\selectfont`
    (`selectfont_hook_on_emph_red`); the kernel abstract never applies article's `\small`
    (`abstract_begin_hook_size_under_the_class_small_red`); a begin hook's typeset text joins the abstract's first word
    where amsart/revtex4-2/elsarticle print it before the title (`frontmatter_api.rs:606-615`;
    `macro-state/amsart_abstract_begin_hook_text_before_the_title_red`); cost: initialize_all at `\begin{document}`
    (latex.ltx:15360) — every body `\UseHook` re-initializes (0.7M instructions; content.rs hooks 1-3M each), the unused
    undeclared one-time hook's clear code (OD #1048), 2,000 `\IfHookEmptyTF{label}` under cleveref +25.7 % (TeX's own
    cost); NIT `sect13.rs:1154-1156` `hook_use_tokens` re-checks the store; 3
  - CLEVEREFLABELSAVE — [binding] cleveref_sty.rs saves `\label` when the package loads (:14, :263-266) where
    cleveref.sty :66-67 saves it at `\begin{document}`, so a preamble `\renewcommand\label` after
    `\usepackage{cleveref}` is lost:
    `\usepackage{cleveref}\let\oldlabel\label\renewcommand\label[1]{\oldlabel{#1}[L:#1]}` … `\section{S}\label{a}` —
    pdflatex prints "[L:a]", ours drops it; Perl the same (cleveref.sty.ltxml:21, a KNOWN_PERL_ERRORS candidate); fix:
    save inside the begin-document `Let`; 1
  - INTOPNUMBER — [expansion] `\int` and `\oint` are primitives here, where LaTeX makes them robust macros
    (`\protect\int `; plain TeX `\intop\nolimits`, fontmath.ltx:261 for `\oint`): `\number\int` is 0 + Warning (pdflatex
    0 + "Missing number"), and `\edef\int{\mathchar\number\int}` `$\int x$` loops into Fatal:Timeout:Recursion, since
    `\int` stays in its own body (pdflatex 1 error, Γ∫x); `\oint` the same
    (`\edef\oint{\mathchar\number\oint}$\oint x$`). `\braceld`, `\bracelu`, `\bracerd`, `\braceru`, `\mathdollar`,
    `\mathparagraph`, `\mathsection` (DefPrimitives, sect13.rs) the same: `\number\braceld` 0 (pdflatex 890); 3
  - AFTERPAGEIEEE — [binding] IEEEtran's `\appendix` runs no `cmd/appendix/before` hook, so a float that waits in `\afterpage` is set inside the
    appendix, not before it; 1
  - SAVEDCITE — [binding] `\let\oldcite\cite` before natbib keeps the kernel's `\cite`, so an own `\cite` over it prints
    "[[1]]" (pdflatex "[1]"; `\LetLtxMacro` and `\NewCommandCopy` alike): our `\let` copies the body, OXIDIZED_DESIGN #315.
    No paper of 226 whose class or style saves `\cite` shows it; 1
  - ENVHOOKORDER — [engine] the text of `\AtBeginEnvironment{equation}` comes after that of `\pretocmd\equation`; pdflatex prints the hook's first
    (`\AtBeginEnvironment{equation}{\hbox{EQ.}}\pretocmd{\equation}{Ee.}{}{}`); 1
  - HYPERURLDISPATCH — `\url`, `\href`, `\nolinkurl` read their address directly and take parameters, where hyperref's
    are parameterless dispatchers through `\hyper@normalise`: a document's own `\hyper@normalise` does not reach them
    and a `\preto\url` would meet HYPERNORM's fault. Minimal input: `\let\old\hyper@normalise
    \def\hyper@normalise#1#2{\old#1{#2/tail}}` then `\url{http://a.b/d~e}`: pdflatex links `http://a.b/d~e/tail`,
    we link `http://a.b/d~e`. No witness paper; weight S; 1
  - HYPERACTIVEOUTER — a class's own outer `\hyper@normalise` that gives an active character a meaning before
    `\hyper@n@rmalise` (`\catcode`\|=\active \def|{PIPE}`): the address reader sets its own catcodes
    (`latexml_engine/src/hyper_url.rs`), so `a|b` stays where pdflatex prints "aPIPEb". No witness paper; weight S; 1
  - OVLAMSNATIVE — [amsmath] `\overline\mathcal{A}`, `\overline\frac{a}{b}`, `\overline\mathrm{AB}` under amsmath are
    `\overline{\mathcal{}}{A}` again (0 Errors; Perl the same with 1 Error): amsmath.sty:398 reads `\mathcal` alone as
    the argument and pdflatex raises 6-7 `!` per formula; content is kept (TeX's own recovered reading), only the
    Error is missing. Also before `\text`, `\sqrt`, `\hat`, `\operatorname`, `\mathbb`, `\boldsymbol`, `\textbf`.
    None of the eight witnesses of the unbraced field has the shape under amsmath; reach not measured; 0
  - OVLRENEW — [kernel] a document's own `\overline` is refused by the kernel lock (Perl TeX_Math.pool.ltxml:989
    `locked => 1`; `Info:ignore:\overline`), with or without amsmath, before and after this change: `\renewcommand`,
    `\let\overline\bar`, `\def\overline#1{…}`, `\DeclareRobustCommand`, `\RenewDocumentCommand`, and the save-and-wrap
    idiom `\let\old\overline \def\overline#1{\old{\mathbf{#1}}}`. pdflatex honours all six (a bold x, a `\bar`
    accent, bold under a bar), ours sets the plain bar; 0
  - OVLEDEF — [amsmath] a plain `\edef\t{$\overline\X$}` under amsmath lines only the first symbol of `\X`: a
    `\DeclareRobustCommand` expands in `\edef` (`\protect\@@overline{X_1}`), our `protected` `\overline` does not.
    The same holds for every binding that ports `\DeclareRobustCommand` as `protected`. Unchanged by this batch; 0
  - DOCTHENFILEHOOK — [expansion] guard for the hooks work: a document's `\appto`/`\preto` on `\maketitle` followed by
    a later-loaded package's hook on it must print each once and in order ("DMT PMT"); the parked branch's last
    round printed the document's twice (memoir: out of order); files `v4.tex`, `v8.tex` of `REV_PRETOWRAP_r4`; 1
  - DOCCMDTHENFILEHOOK — [expansion] the same doubling with `\apptocmd`/`\pretocmd`: a document's hook on `\maketitle`
    followed by a package file's prints the document's hook twice where pdflatex prints each once;
    `REV_PRETOWRAP_r4`; 1
  - FILEHOOKLOCKED — [expansion] a class or package file's `\preto`/`\appto` on a name the lock keeps from it
    (`\preto\subsection`, `\preto\footnote`, `\preto\cite`, `\appto\endequation` in a `.sty`) is not made, under
    "Info:ignore"; pdflatex runs the hook. Fix: the title-page reader and the lock's records read a joined hook; 1
  - HOOKTITLEARG — [frontmatter] a hook on `\title` or `\author`, whose binding `[]{}` is not LaTeX's `\title␣#1`:
    article + xpatch with memoir's idiom (`\xpretocmd\title{\begingroup\let\footnote\@gobble}{}{}` and
    `\xapptocmd\title{…\protected@xdef\thetitle{#1}…}{}{}`), then "Body [\thetitle]": pdflatex 0 errors and
    "[Tword]", ours both hooks fail and 1 Error. Fix: the binding as the face `\protect\title␣` over `\title␣#1`,
    which also retires `memoir_cls.rs`'s own `\thetitle` wrapper; first guard of MACROFACE; 1
  - PATCHCMDLOCKED — [expansion] `\patchcmd` on a locked macro that holds the search text (`\pretocmd\section{[S]}{}{}`
    then `\patchcmd\section{[S]}{[Z]}{\ok}{\no}`) runs `\ok` while the lock refuses the patched macro under
    "Info:ignore": pdflatex prints "[Z]", ours "[S]"; 1
  - HOOKSTARHEAD — [expansion] `\preto\section{[S]}`: pdflatex prints "[S]" before "References" and "Contents" too,
    `\section*` headings in article.cls; our bibliography and TOC headings call no `\section`; 1
  - HOOKHASHARG — [expansion] `\apptocmd{\thebibliography}{(#1)}{S}{F}`, `\pretocmd{\addcontentsline}{[#1]}{S}{F}`: a
    hook holding `#` on a binding that reads its arguments itself takes the failure branch where pdflatex says S
    and prints the argument; 1
  - APPTOLENIENT — [expansion] `\appto\thebibliography{\small}` is an error in pdflatex (a macro with a parameter);
    ours appends after the argument with no diagnostic. `\appto\label{(X)}` then `\label{e}`: pdflatex 2 errors,
    ours none, "X)e" printed. `\preto\newcounter{X}`: pdflatex 6 errors, ours none and the hook lost. Cure: one
    diagnostic in the `\appto`/`\preto` path for a binding whose macro has parameters, with its own comparison; 1
  - HOOKBINDINGINTERNAL — [expansion] a hook on `\newcounter` or `\@xdblfloat` does not run when our own bindings do
    the work (the counters of article and amsart, amsthm's `\newtheorem`, `figure*`): pdflatex runs it each time;
    fix: those bindings call the public name; 1
  - IFPATCHABLESTARBINDING — [expansion] `\ifpatchable*{\label}{y}{n}` and `\ifdefmacro{\label}{y}{n}` say "n" for a
    constructor where pdflatex says "y"; 1
  - APPTOTITLEVALUE — [frontmatter] `\appto\@title{ X}` after `\title{T}`: pdflatex prints "TX" in the title, ours "T"
    (the frontmatter does not read `\@title` back); 1

## 2. Validation

The `latexml_validator` crate (VAL*), the schema model, and every row whose defect is output a schema or an HTML checker refuses. Second, so that every later theme is checked by it. VALCORE and VALHTML are v0.8.1 rows.

*The validation framework (DG 2026-12-23): one Rust crate and executable, `latexml_validator`, checks every format we write — LaTeXML XML, HTML, XHTML with EPUB pages, and JATS — in place of the Nu checker, jing and trang. No work on it in this repository before v0.8.1 ships. SCHEMAMODEL belongs to it. Design, measurements and rulings: [`release/VALIDATION_FRAMEWORK_PLAN.md`](release/VALIDATION_FRAMEWORK_PLAN.md).*

  - VALCRATE — the crate joins the workspace with its schemas, tests, licences and docs; ar5iv-editor's branch
    `schema-only-validation` waits for it; 3
  - VALXML — ID and IDREF checks for XML; the guards (`rng_error_count`, `cluster_schema.rs`), CI and
    `tools/perfect_kernel/validate.sh` use the crate instead of jing, with unchanged counts; 3
  - VALCLI — `--validate`/`--novalidate` for the XML and the output, on the tree in memory, in place of the stub
    `PostDocument::validate`; off by default (DG 2026-12-23; Perl's is on); needs the engine published on crates.io; 3
  - VALXHTML — the XHTML grammar (the HTML one with `div` for the HTML5 elements) and the EPUB navigation; 2
  - VALJATS — the newest official JATS schema (DG 2026-12-23; 1.4 today), then the stylesheet's defects: nine of nine papers are invalid, each with a
    `<title>` directly in `<body>`; `--format=jats` is CLIFORMATS; 5
  - EPUBR — EPUB residuals (#840, issue 807; Perl the same): a document without sections has no navigation document, which epubcheck rejects (`epub/no_sections_no_nav_red`); CI does not run epubcheck yet; 1
  - XMAPPNS — namespace-less math elements in core's live DOM: PERFK's round-trip inventory found 12,054 elements (XMApp, presumably from the math parser) in 31/50 papers that land in the ltx namespace only via the serialize→reparse, so an `ltx:XMApp` query on the live DOM misses them (latent; root-cause first; I802R's no-namespace XMTok RED `math-parse/unparsed_script_token_outside_ltx_namespace_red` is the same family); 3
  - MAKEBOXPICOUTSIDE — [schema] the picture-mode `\makebox(60,20)[l]{…}` outside a picture leaves the `ltx:picture` it
    opens open, so the text after it nests inside the picture (Perl drops that text); the LINEOUTSIDEPICTURE family and
    the same fix (close the zero-size picture at once where the insertion point holds text). Synthetic; 3
  - LINEOUTSIDEPICTURE — [schema] the kernel's `\line` (and its drawing siblings) outside a picture auto-opens an
    `ltx:picture` and leaves it open, so the following text goes into it: `Text\footnote{Note \line(1,0){10} the
    rest.} more. And in text \line(1,0){10} the tail.` puts "the rest." in a new `<p><picture>…<text>` in the note
    and "the tail." in the picture's `<text>`. Perl 0.8.8 does the same (PARITY; a KNOWN_PERL_ERRORS candidate). Fix:
    tpic.rs `insert_drawing`'s placement (a zero-size picture closed at once where the insertion point holds text,
    nothing opened where it does not) applied to the kernel's drawing constructors. Under eepic too, since its `\line`
    is the kernel's (eepic_sty.rs): `Text \line(1,0){10} the tail.` was an eepic rule in the text and is now a picture
    holding "the tail."; with no `(`, `\line{\hfil x}` is the kernel's Warning, where eepic's macro gave an Error
    (pdflatex 2 `!`). Synthetic; 3
  - QA19 — the schema-extension inventory for BM (PR #874 merged, with QA85): two schema changes with no OD entry — abstract/acknowledgements `Labelled.attributes` (from the arXiv fork, `8d9189f7e46`) and `role_side` (planned internal, `docs/math/MATH_PARSE_RESIDUALS.md`) — and S9's, decided after the OD rewrite (SCHEMA_EXTENSIONS.md lists them); the compiled `LaTeXML.model` still lacks `role_side` on `XMHint`/`XMRef` (checked on main 2026-11-23) though the `.rnc`/`.rng` have it: recompile or explain (QA1985b; ODDOC-B2); 1
  - COMPILESCHEMA (tooling) — `tools/compileschema.sh` stage 2 (`--dump-model`) reloads the committed `LaTeXML.model`
    instead of compiling the `.rng`, so a schema change does not reach the model (S14's model line was hand-edited).
    Check: widen any `.rnc`, run the script, `--dump-model` shows the element unchanged; 3
  - SCHEMAMODEL — a Rust tool that generates `LaTeXML.model` from the `.rng` schema, with a drift guard (DG 2026-11-26),
    the first milestone of a Rust RelaxNG and validation toolbox: rnc → rng, rng → model, and HTML-dialect validation in
    place of the W3C validator; 2
  - FATALSALVAGE-SECTIONINMATH — an unfinished cell, then `\section` with no non-math box between, puts the `<section>` inside
    `<XMath>`. Words kept, but the output is schema-invalid. Not guarded (repro `r1.tex` in the writer's scratch, to rebuild); 1
  - INSERTXML-PREFIX — [schema] (issue 1034's review, pre-existing) an `insertXML` chunk whose element has a prefixed
    namespace (`<h:span xmlns:h="http://www.w3.org/1999/xhtml">`) gives `Error:malformed`, the element lands in
    `example.com/namespace1` and its attributes are lost: `model.rs` ~:781 `get_foreign_node_qname` maps only a default
    namespace, where Perl's `getNodeQName` maps by URI. Attributes are keyed by qualified name since INSERTXML (OD
    #1186); elements still need the same URI map; 3
  - MATHHREF — #1662: `href` on `mi`/`mn`/`mo`; `\href` around an expression loses the link; 2
  - UNITSNOID — #1676: units written without an id: plain TeX `\proclaim` and `\beginsection` (DG: they get ids), beamer
    frames and blocks, `{acronym}`, elsart `{cv*}`, text before the first `\bibitem`; 3
  - NOSUCHELEMENTS — #1684: `\hyperimage` and `\htmlclear` write elements the schema does not have; 1
  - RDFAPREFIXBUG — #1686: `\lxRDFaPrefix` raises "BUG: Tried to push_value into an unsupported Stored field"; 1
  - CLONEDARIA — #1693: copied nodes lose namespaced attributes: icons in the contents list and bibliography have no
    `role` or `aria-label`; 2
  - PGFPATHDATA — #1696: pgf/TikZ writes invalid SVG path data; 2
  - NESTEDSVGFO — #1697: a picture inside a picture's `foreignObject` loses its `svg` element; 2
  - STYLEPROPS — #1700: `--svg-text-size` lacks the `ltx` prefix; six `--ltx-*` properties are written and read by no
    bundled CSS; 1
  - DUPIDS — #1701: a styled equation number copied with its id; pgf pattern, symbol and clip-path ids restart in each
    picture; 3

## 3. Math: the named exceptions

MENC (`menclose` leaves MathML Core, issue #1661, DG 2026-12-30) and ARYMATHROW. Every other math row is parked in the last section.

  - MENC — #1661: `<m:menclose>` for `\not`, `\cancel`, `\slashed`, `\boxed` and `\fbox`/`\framebox` in math
    (`\[\fbox{$\chi \equiv \chi$} \qquad x\]` → `notation="box">`, no box in Chrome; Perl identical; 1808.02010's
    judgment header); Core has no replacement, so a rendering and golden change on its own branch (DG 2026-12-30: v0.8.2); 5
  - ARYMATHROW (DG 2026-11-26: a named exception to the math park) — a math `array` keeps an empty `XMRow` at every
    `\hline`/`\hdashline` (Perl keeps every inner row of a math alignment, Alignment.pm:768-769), and its `tex=` shows
    `\hdashline\cr`; text tables prune it. RED `alignment-bindings/math_array_rule_keeps_an_empty_row_red.tex` (found by
    the arydshln port, upstream PR 2889's expected output has it too). The same cause opens an empty row at a
    `\noalign{\vskip…}` (AmS-TeX's `\vspace`) in `matrix`/`cases`/`align` (Gemini NOALIGNROW.1): `normalize_prune_rows`
    (`alignment/normalize.rs` ~:527-532) keeps every inner row of a math alignment, pseudorows included; one condition
    (`!is_pseudo`) prunes the skippable `\noalign` rows, moving their rules and space to the neighbours, while an
    author's empty row and a `\noalign` with content stay. Reach by Gemini's sample of 2,500: a math-env `\hline` 57
    (2.3 %), a math-env `\noalign` skip 16 (0.6 %). Many goldens move (`arydshln.xml`, `perfect_kernel_batchw4`); 2

## 4. Diagnostics and reliability

Fatal salvage, the severity and count of Errors and Warnings, time budgets, differences between streamed and eager runs, residual triage of corpus runs.

  - G — Run 336's open residuals (the arXiv success-rate task); 5
  - A3 — arXiv html_feedback classes (HF1-HF15); 3
  - A4 — The full arXiv fidelity audit (user 2026-10-10: last); 5
  - STRM2 — streamed-vs-eager differences under a forced switch (pre-existing; STRM): ids order (1705.02293, 2507.13358), whitespace (1005.3879, 2206.03430), footnote split (2010.06608), `toc` inlist (1907.01464), `\quad` reversion (2509.09797); and unforced: 2308.04512 streams under the production `--max-memory=8192` (PDFCMP 2026-11-15: RSS 2.09 → 0.97 GB, CPU 28.1 → 24.4 s) and its HTML differs from the eager run in 186 lines (proof ids S2.SS7.2 → S2.SS7.1, footnote class `ltx_role_footnotemark`, +26 W/E lines); the eager→streaming switch rate in production to measure; `finalize_context_font` DRY with `finalize_rec` (revSTRM); 5
  - QA75 — eyeball review of rendered HTML (a short look folded into SWEEP before the merge: QA75S, 2026-11-13 — LOGO1 and MEM1 fixed, the minor patterns QA75M) — DG 2026-11-12; 3
  - MISSN — "Missing number, treated as zero" is a Warning where pdflatex errs (Perl Gullet.pm:904 `Warn('expected', '<number>', …)`, its Dimension :972 and Glue :1047 siblings; pre-existing, revQAB4): an Error-boundary batch, census first (WIN1R's asmejour `\arabic*` and FNMK's `ifnum_missing_number_inserts_equals_red` raise the same message); 3
  - RHODRRES — (RHODR re-review, post-merge) the end-of-digestion stash check covers `digest_internal` only
    (`core_interface.rs:2153-2157`): its callers then differ — `converter.rs:981-996` salvages, `bib_session.rs:300-302`
    loses the bibliography with `Error:bibliography:convert`, `lsp_server/unix.rs:643` logs and falls back — and the
    CLI's `digest_adaptive` (`:1984-2083`) has no end check (the build's first `check_timeout` raises it); one rule for
    both loops. Streaming does not end the rewrites: `apply_rewrite_rules` returns `Ok` per fragment, so later fragments
    and the spine still run every rule (latch a flag, or narrow OD #1028 to eager mode). A dropped stash should not be
    marked printed (`:631`, `:1786` use `take_stashed_fatal`; use `set_aside_stashed_fatal`). A Rhai math matcher
    returning only `name`/`role` drops the merged token's `meaning` (Perl keeps `meaning="equals"` on `≔`;
    `MathLigatureOptions` cannot tell absent from undef) — keep ours or copy Perl? After a getter's Fatal the step goes
    on, so twoget prints 2 `Fatal:` lines where Perl prints 1; 2
  - REVGRIDWARN — REVTeX twocolumn grid Warning wording; 1
  - LUAERRSEV — a document Lua chunk's runtime error is an Info (`pdftex.rs:118-123`, `luacode_sty.rs:64`) while lualatex stops
    with rc=1; LUAEXEC2 escalates only a chunk that carried a sandbox refusal. Decide whether every chunk runtime error is an
    Error (texlua lacks LuaTeX's node/font libraries, so measure the Error flood on the manual sweep first); 1
  - ISSUE47 — issue #47: accurate LaTeX linting (feature, long-term; with issue 92's diagnostics); 5
  - SUPPCLASSTREE — (run-423 mechanism study; needs a DG decision) 9 of 80 sampled erroring papers (11 % [6-20], about
    363 papers [194-645]) have as first Error a class or package missing from TL 2025 and from the source. Decide on a
    census, then possibly a supplementary tree of arXiv-only classes and packages for the fleet; 3
  - ATOPSALVAGE — `$a + {n \atop k \lxmbf}$` and the `\binom` shape lose the numerator in a Fatal salvage (pdflatex
    prints n over k); the `\binom` repro pins it as PARTIAL; 1
  - SALVAGE-ALIGN-REVERSION — a math alignment cut short by the Fatal (`pmatrix`, `cases`, `split`) reverts as
    `\begin{cases}\end{cases}` with no cells in its `tex` (1903.08357 gains 6 `\begin{split}\end{split}`; base the
    same on a plain salvage); 1
  - SALVFORMULA-REVERT — the salvage's inline-formula wrapper (`constructor::salvaged_formula`) reverts as an opening
    `$` with no closing one (empty trailer), seen in an enclosing formula's `tex` (1903.08357, 6 attributes, all in
    a region an earlier error garbled); an empty `reversion` would drop the construct's TeX instead, so the wrapper
    needs a matching trailer; 1
  - FATALSWALLOW-REST — an escalated Fatal is still dropped where the caller returns no `Result`: the register `From`
    impls (`register.rs:361/:385/:414`), `findnodes` (`xml.rs:343/:378`), `model.rs:622`, the `\wd` getter
    (`tex_box.rs:1714`), pgfmath (`pgfmath_code_tex.rs:290/:463/:885/:2194`), tcolorbox, xkeyval, xcolor and three
    `converter.rs` sites; an Error looped past the cap through `\pgfmathparse` or a register cast keeps running. Fix:
    a latched-Fatal re-raise at the next token read (`read_internal_token_checked`), outside speculative scopes; 1
  - WARNSTORM — a Warning in a loop has no cap: `\newcount\c \def\x{\c=\relax\x}\x` writes about 3.2 million identical
    "Missing number, treated as zero" Warnings (a 603 MB log in 170 s) until the deadline, base and head alike; TeX counts it as an error
    and stops at 100; 1
  - IGNOREFATALKEY — (FATALSWALLOW delta review, suspected by reading) `log_fatal` records a Fatal's key as printed
    even inside a diagnostics-ignoring scope (`tex_math.rs:2504`, `latex_constructs/mod.rs:6277`, `:6341`,
    `expl3_sty.rs:153`), where nothing prints; a later identical real Fatal is then not printed and the status can
    read below 3. Fix: under `diagnostics_ignored()`, tally and return without recording (as `mute_errors_after_fatal`,
    `error.rs:773`); guard a unit test; 1
  - ERRCAP395 — an already-erroring paper whose §395 incidents add TeX's two Errors each crosses the 100-error cap and
    ends in `Fatal:TooManyErrors:MaxLimit(100)`, losing the rest: cs0308004 (33 → 101 Errors, words 9043 → 4877;
    `\DefineShortVerb{\#}` before the backend loads, l3backend-dvips.def:1028), 2104.00462 (22 → 101, 8352 → 5837;
    spreadtab's braced cell). TeX dies on both too (`latex`/pdflatex, no PDF): head is TeX here. Open for DG: content
    after TeX's cap (a salvage) against the cap's parity. `RC_RUNAWAY395_CAP_2026-12-05.md`; 2
  - TEXTSYMSHAPE-DUPWARN — [diagnostics] a text symbol in math inside a section title or a caption (`\section{A $\o$}`)
    now warns "invalid in math mode" twice: `\@inmathwarn` fires on both digestions (the title and its TOC copy), where
    pdflatex warns once unless it typesets a `\tableofcontents`/`\listoffigures`; in `align*` pdflatex warns twice and
    we warn once. The XML is unchanged. Probes `scratch_revTEXTSYMSHAPE/`. The same for any Error or Warning raised in a
    section title, caption or counter label (`\thefootnote`, an enumitem label), raised again by each copy digested
    (TITLEDIAGDUP), and arabtex's utf8 transliteration Warning (ARABTEXWARNDUP); 1
  - SINGLEERR423 — [diagnostics] run 423's single-Error clusters not yet classified (papers; live witnesses):
    `\twocolumn@sw` under revtex4 (60; 1405.6823, 2006.13061), `\lst@InstallKeywords` (50; 1610.06067, 2303.00793,
    2507.21685), `\cellcolor` under acmart (69; 1804.08822, 2306.02270), `\geometry` under cas-dc and mnras (50;
    1506.09024 mnras, 2505.15825 cas-dc), `\xspace` (70; 1805.00329, 2406.03148) and `\sep` (68;
    cond-mat0201344, 1407.2277; 2603.20409 now clean) under revtex4-1, `<ltx:rule>` in `<ltx:listing>` (about 60),
    substitutefont.sty absent from TL (60); classify each against pdflatex; 3
  - INITSUPPRESS — [diagnostics] without `LATEXML_INIT_DEBUG`, `--init` suppresses the undefined/unexpected Error
    classes (`ini_tex.rs` sets `SUPPRESS_UNDEFINED/UNEXPECTED_ERRORS`), so a user `--init` of a broken file exits 0
    and dumps the bad name (`\def\kept{yes}\undefinedzz`: exit 0, E=0, `\undefinedzz` in the dump; with the flag exit
    1, E=1; pdftex -ini "! Undefined control sequence", rc 1), and the new Errors-exit-1 rule depends on the flag for
    these two classes. Decide whether the exit code counts the suppressed classes or the CLI says they are hidden. The
    release and auto-build paths count everything (init); 1
  - AUTOBUILDSTDERR — [diagnostics] a runtime format auto-build that fails prints its 101 `Error:` lines and the
    `Fatal:TooManyErrors` line on the conversion's stderr next to "Conversion complete", so a reader grepping stderr
    takes a successful conversion for a failed one (base printed 533,271 Errors there). Prefix or fold the build's
    messages, keeping each counted (init); 1
  - DOCSTYLEOPTSILENT — [diagnostics] a `\documentstyle` option that is neither the class's nor a file the tree or the
    paper has (a missing `.sty`) logs only `Info:unexpected:<option>` "Unexpected option '<option>' passed via
    \documentstyle" (latex_constructs/sect01.rs:606, as Perl's `\compat@loadpackages`, latex_constructs.pool.ltxml),
    where TeX errs: latex209.def:125 `\RequirePackage\@unusedoptionlist` gives "File `epsbox.sty' not found" (pdflatex 3
    `!` on `\documentstyle[epsbox,12pt]{article}` without the file). So a 2.09 paper's missing style is in no
    `missing_file` report: four of the five EPSBOX witnesses (cond-mat0409673, cond-mat9906231, cond-mat9807340,
    astro-ph0001273) logged none before the binding. Options: a `Warning:missing_file` as a missing `\usepackage` gets
    (recommended: the paper converts on); keep the Info. Reach: every 2.09 paper naming an unbound, unshipped style; 1
  - ENDDOCOPENENV — [diagnostics] (moved from LONG_TAIL.md's notes) an environment open at `\end{document}` is a Warning
    ("Attempt to end document with open groups, environments or conditionals", latex_constructs/sect02.rs:780, as Perl's
    latex_constructs.pool.ltxml:385) where LaTeX's `\@checkend` errs "\begin{picture} on input line 4 ended by
    \end{document}". With it a silent loss passes clean: a `\qbezier` missing its third pair whose picture ends by a
    macro, `\newcommand\ep{\end{picture}}` then `\ep\ B. (3,4) C.`, has TeX's unexpanded gap scan cross `\ep` (so does
    ours: OD #1285) and swallow "\ep\ B. "; pdflatex 3 `!`, ours 0 Errors and 1 Warning, "B." lost and "C." inside the
    picture (REV_QBEZIERSEP r1 c04). Any environment left open; through the gap scan it is QBEZENDEXP's regression
    (v0.8.1). Synthetic here; 2
  - STREAMBUILDLOOP (from STREAMLOOPFATAL r2) — [probe] a loop raised during a fragment's or the eager build (not its
    digestion) has no probe; the build arms' latch take and token-budget renewal are verified by reading only
    (OD #1326); 1
  - ENDDOCBOXGROUP — [diagnostics] a box group left open at `\end{document}`:
    `\newenvironment{mypic}{\picture(40,20)}{\endpicture}`, `\mypic …` never ended: pdflatex 2 `!` ("Missing }
    inserted" per box at the `\clearpage`), ours ENDDOCOPENENV's Warning; synthetic; 1
  - FATALSALVAGE-TEXTINMATH — (RED row of `a_digestion_fatal_closes_each_unfinished_construct`) `Before $a \text{ if } b \lxmbf c$
    after.` splits the formula at `\text`, because Perl's `isMath` is false for `\text`/`\mbox`/`\hbox`. No words lost; 1
  - FATALSALVAGE-KEYVALFATAL — (pre-existing) a Fatal inside a non-last argument's keyval value invents its value as text
    (`\mbox{\rotatebox[origin=c\lxmbf]{90}{…}}` prints a "c"): the `clear_pending_list_closers` path (constructor.rs:444)
    joins "its text as it is". RED; 1
  - FATALSALVAGE-LSPGUARD — the LSP warm fork no longer caches a preamble that ended in a Fatal (`lsp_server/unix.rs`
    `run_warm`); argued from the code, no guard (no LSP test harness); 1
  - SALVAGEINLINE — in a formula a digestion Fatal leaves, a finished `\text`, `\mbox` or `\vbox` is handed out of the formula
    (`$a = \text{if } b \mbox{and also} c \lxmbf$` gives `[M:a=] if b and also c`) — on DIGCELLCOL and HANDBACKBLOCK alike, where main
    writes no XML at all for these probes (HANDBACKBLOCK round-1 review, `scratch_rev_hb1/p/b1.tex`, 2026-11-28); the text is kept, the
    formula loses it; 1
  - SALVAGETEXATTR — a salvaged formula's `tex=` shows macro internals: `\genfrac{\left(}[2.0pt]…` drops the numerator; 1306.1933 shows
    `\intertext@\Let@\halign{…\@lign…}` — the reversion of a construct closed by the salvage reads its expansion, not the author's
    source (HANDBACKBLOCK round-1 review, `scratch_rev_hb1/p/d1.tex`); 1
  - NOTEX-L3COLORLEAK — [diagnostics] with no TeX tree, raw expl3 colour reaches the missing backend through `\use:c`,
    which is silent, so its argument is typeset: `Before \ExplSyntaxOn \color_select:n {red} \ExplSyntaxOff after.`
    gives "Before 1.0 0.0 0.0after." (pdflatex "Before after."), now with 0 Warnings (NOTEX-L3BACKEND removed the only
    one). Fix: a counted Warning the first time a backend command is used without a backend; 1
  - LINTTARGET — [diagnostics] `tools/lint.sh` run with `CARGO_TARGET_DIR` set still leaves a 4.8 GB `target/` in the
    worktree (seen 3× on 2026-12-11: CLASSCITESTYLE, MPRBREAKS, LEQNOCELL); some sub-step builds without the variable.
    Find the step and pass the target dir through; 1
  - XYSIZE4364 — [diagnostics] 2410.23965's `\xymatrix` at l.4343-4364 (entries `\cC\Bigl(\bigl[{\sf sup}\{…\},
    {\sf inf}\{…\}\bigr]^\circ\Bigr)` across lines) gives 2 `Error:expected:<dimen> Dimension too large` at l.4364;
    pdflatex 0 `!`. On main too, no `\ ` in the matrix; not rooted; 2
  - TIMEHARD — [mixed] lpretex.sty's own unit system under our `equation` (math0412287, math0306435); nath's active
    backquote (2511.15558); 2
  - FATALHARD — [mixed] Fatal papers whose cure is HARD: amsmath's alignment internals patched by the author (2409.05228),
    arydshln's cell patches, jmlr2e copies, forest's `content=` images (2405.15719), a source that decrypts itself
    (2609.30073), catcode changes inside `align*` (1701.04526), mathenv's column specification (0905.3117); 3
  - RESTARTMUTE — [streaming] LOW: when the CLI refuses the rerun after a memory stop (the released memory is still above
    the fuse), its `Error:streaming:restart` is never printed: the Fatal before it mutes later Errors
    (`resource_fatal_latched`, error.rs `errors_ignored_after_fatal`); 1
  - WATERMARKFATAL — [streaming] LOW: a build stopped at the restart watermark prints `Fatal:Timeout:StreamingRestart`
    where `stomach.rs` documents an Info; 1
  - TWOFATALS — [streaming] LOW: a streamed run whose digestion and then its build both reach the memory limit logs the
    Fatal twice; 1
  - ARRAYBOXDISPLAY — [errors] `$$…$$` in a `\parbox` in a math `array` cell is read as two empty formulas: 1 Error, pdflatex
    clean (`$\begin{array}{c}\parbox{1in}{c $$d_1$$ e}\end{array}$`); `\lx@dollar@in@hbox@math` is the pattern; 1
  - NOMENCLALIGN — [errors] `\nomenclature{$F$}{f & g}` in an `align` with a `\\` in a second entry: 12 Errors and the rest of
    the align lost; pdflatex clean while the list is not printed; 1
  - REGSINGLES — 13 papers of the 0.8.0 list without a cause: 1006.3446, 1711.11025, 1901.10414, 2007.09944, 2010.08631, 2011.04684,
    2107.00457, 2212.12779, 2408.03605, 2412.20920, 2504.20240, 2510.08734, 2601.06570; 3
  - TIMEBUDGETPACE — [reliability] the time budget reckons 80 to 135 µs per element whatever the host's pace: on a loaded
    host 2501.00690, 2512.15029, 2104.11857 (one run in three each) and 2008.09862 (two in three) stop math parsing and still
    run into the limit, as 2204.05240 and four more did as XML at a load of 138. The other way, 0810.4373 needs 27 µs per
    element: replayed on a host 1.3 times slower it stops at 30 % of its formulas, though it would end at 133 s. And the
    first formulas can project too much for the rest: 2603.12258 stops with 12 % read at limits of 107 and 118 s, though it
    ends in 90 s, and 2308.09670 in one run of three at 180 s (152 s). Under a
    28-fold comparison run 2209.15194 stopped at 51 s with 7,867 of 11,055 formulas left, though both builds end it in 103 s side
    by side; 2003.14184 was saved there and lost by both beside other work. Scale both figures by the pace of a phase already
    timed; 2
  - TIMEBUDGETXMLPOST — [reliability] XML output that is post-processed (`--post`, `--embed`, `--pmml`) keeps the time an HTML
    page needs: 2611.22008 at 60 s stops with 8,957 of 13,296 formulas unparsed, though it ends at 40 to 43 s. Keep the
    finalize share plus a measured figure where no stylesheet applies. And the counts of spilled formulas stay after a stop
    at the memory fuse (`core_interface.rs`, the cheap partial), so a `.bib` read next is budgeted as the whole paper (by
    reading, no paper); 2
  - WINCRASHSEV (Windows) — a render worker that crashes on Windows ends with an exit code (an NTSTATUS such as 0xC0000005), which
    the parent reports as an `Info` ("exited (code N)"), where a Unix signal death is a `Warning`. Treat NTSTATUS crash codes (>=
    0xC0000000) as a crash Warning; guard `120_midscale_streaming` expects the Warning on Unix only; 1
  - WORKERERRBASE — a render worker counts errors from 0, while the serial render's cap also counts the core phase's errors, so a
    document near its cap can latch `TooManyErrors` serially but not in parallel: pass the parent's error count as a baseline in
    the `RenderManifest`; 1
  - FATALSALVAGE-HANDBACK-B — (HANDBACKBLOCK 2026-11-28, three rounds: in a formula a digestion Fatal leaves, a box ends a
    paragraph only if it is a `\par` or a display — `display_math`, `\lx@begin@display@math`, an `ALIGNMENT_IS_DISPLAY` alignment —
    or a group holding one; a finished construct stays whole with every argument; the rest follows the formula in source order, a
    vertical list keeps its own (OD #251; guards: the HANDBACKBLOCK rows of
    `fatal_salvages_partial_document::a_digestion_fatal_closes_each_unfinished_construct`); fixed 2512.02946 and 1903.08357 (0
    blocks in Math, E 233 against 0.8.0's 236)) leftovers:
    - (a) a FINISHED formula holding a display or paragraphs stays whole: cond-mat9807003 keeps 8 eqnarrays inside finished nested
      formulas (0.8.0 lacks them entirely; prose and Errors equal), 1512.04051 4, 1601.05984 5, 1306.1933 6 `para` in
      `inline-logical-block` (these three keep more prose than 0.8.0); minimal `$a$ and $c, words \begin{equation}x\end{equation} $
      inside a pending construct`. Splitting at the display (a whatsit clone per part) moved nothing on cond-mat9807003.
    - (b) an unfinished box splits at its own `\par`, which TeX ignores in a restricted box (§1094): RED
      `a_par_in_an_unfinished_hbox_in_math_stays_in_the_formula_red` (`$b=\sqrt{\hbox{root\par words \lxmbf}}$`); not splitting it
      moved 1306.1933's swallowed paragraphs into the formula. Proposed rule: a restricted level keeps its `\par` up to its first
      vertical material and is split there (§1090 `head_for_vmode`, `off_save`).
    - (c) a multline holding the Fatal loses its rows: a salvaged `\@@AmS@multline` builds nothing (its after-digest reads `#body`);
      `\begin{multline} a\\ b \lxmbf\end{multline}` an empty formula on every binary.
    - (d) the text a stray `$` opens before the paragraph end stays as bare text inside an aligned `<equation>`, which the HTML drops
      (the reviewer's g1/g2: "Lead words" in the XML, 0 in the HTML; rows `:658`, `:679`, `:806` pin that shape) — carry the whole
      between-`$` text past the formula as the `\vbox` case does.
    - (e) known escapes, not seen as a paragraph end: algorithm2e's `\lx@algo@par`, bindings that let `\par` to `\relax`/`\save@par`.
    - (f) judge salvage A/Bs by prose words: the A/B words column counts each math letter (2203.12624: 43,932 -> 38,869 with 0 letters
      lost; in the SALVAGECLOSE census 1204.1953 −4.5 % and 1903.08357 −3.1 % keep every character — 48,617 alphanumerics on both
      sides for 1903.08357 — where main moves runaway-math letters into prose);
    - (g) a salvaged array left in a sectioning element: 1204.1953 ends with 18 `XMArray isn't allowed in <ltx:subsection>` /
      `<ltx:section>` malformed Errors after its Fatal (reported, not silent); 5
  - FA5ERRCAP — [diagnostics] more than 100 alt-only icons in one document reach the Error cap (`Fatal:TooManyErrors`) and the
    rest of the document is cut off; pdflatex errs per use and completes (its count resets per paragraph). DG to rule: accept (the
    cap is Perl's) or one Error per icon name plus a counting Warning; 1
  - PGRE — [diagnostics] pgfmath's parse-failure Error (EB1, held by PGR1): fires on 3 pdflatex-clean papers by three mechanisms
    (1612.06541 tikz-cd anchors under its shipped pgf 3.0.0; 2006.16998 `\d` in `\pgfextra`; 2208.01735 collectcell +
    `\IfDecimal`); leftover text dropped silently until then. A 2026-12-23 check found 1612.06541 and 2208.01735 clean and
    2006.16998 left (not re-converted for this edit); 3
  - QBEZENDEXP — [diagnostics] regression from QBEZIERSEP (OD #1285): a `\qbezier` missing its third pair whose
    environment ends by expansion is crossed by the unexpanded gap scan, as TeX's is, and the text before the next `(`
    goes with it, as in TeX; but the picture left open is then only ENDDOCOPENENV's Warning, so the Error count drops
    where TeX errs. `\newcommand\ep{\end{picture}}`, `A \begin{picture}(40,20) \qbezier(0,0)(20,10) \ep\ B. (3,4)
    C.`: pdflatex 3 `!`, prints "A"; base 1 Error, text kept; head 0 Errors and 1 Warning, "B." lost, "C." inside the
    picture (REV_QBEZIERSEP r1 c04). `\newenvironment{mypic}{\picture(40,20)}{\endpicture}`, `\mypic …
    \qbezier(0,0)(20,10) \endmypic\ B. (3,4) C.`: pdflatex 2 `!`, base 3 Errors, head 0 Errors (r2 e05). Fix route:
    ENDDOCOPENENV's Error (an unexpanded scan cannot see the end). Synthetic. Checked 2026-12-23: ENDDOCOPENENV's
    Error would cure it; 2
  - DIGFATAL-CLOSE — (DIGFATAL residual) a digestion Fatal now closes each pending level as its construct would (OD #251;
    DIGFATALCLOSE): footnotes (with a `\par`, display or list inside), authors, lists, item and description labels, math,
    abstracts, tabular cells and the caption (DIGCAP: the printed caption, number included, made from the kernel's copy of its
    text in the number's font, OD #1185; a `[short]`, listings' title and algorithm2e's procedure keep the hidden entry and the
    Warning, which counts the body without its number) — guard rows in `fatal_salvages_partial_document`. A float a Fatal leaves
    open runs its own end hooks (FLOATSALV: its number, id, list entry and the label after its caption; a minipage or `\parbox`
    claims its own caption). Left: with no hooked environment around the Fatal the build reads its leftover state; a `\label` in
    an unfinished non-float environment, or two `\subcaption`s in one minipage whose float caption is never reached, land on
    `<document>` (RED `rhai-bindings/digest_fatal_after_two_subcaptions_in_a_minipage_red`: the two labels name the float even
    without the Fatal, which numbers it only at its caption); a nested `table*` under a recursion Fatal keeps its outer floats
    untagged (2509.17030); suspected, unprobed: a second `Fatal:` after a streaming timeout, Rhai end hooks (and Rhai
    `after_digest_body` hooks, which now run on salvage too) reading the input left after the Fatal; the salvage-close hook has no
    Rhai setter; the salvaged text keeps the list entry's fonts (caption.sty `font=`, subcaption's size reach only the number); a
    `\label` inside the caption text, which `\@@@hack@caption@` moves after it, keeps the base path; a Fatal in a `[short]` shows
    no caption where TeX prints the long text; listings `caption={[Toc x]{}}` keeps the `[` in its counted text; a Fatal in an
    algorithm2e procedure name drops a word uncounted, and one in a longtable caption gives 2 Errors and an `ltx:tag` in `<td>`; a
    formula or a footnote inside an item label is flattened to text (`x+`, `Lafn`; base the same; REDs
    `digest_fatal_in_a_{formula,footnote}_in_an_item_label_red`); a closed `{array}`'s `tex=` loses its body; one paper gains an
    empty 73pt picture (dg-ga9409002); a Fatal in a section title or a `\thanks` (REDs
    `digest_fatal_in_a_{section_title,thanks}_red`); 2
  - FATALSALVAGE-HANDBACK — (FATALSALVAGE round 2 2026-11-27) a box the math-closer split hands back is placed by its mode, not by
    what it builds:
    - a bare `<XMText>` in a `<para>` (2203.12624);
    - math-only `XMApp`/`XMHint` boxes in a `<para>` give Malformed Errors (1903.08357: E 240 vs main 236, words ≥ main);
    - an opened salvaged formula's atoms are dropped outside math (2205.15376: −300 words vs int, +168 vs main).
    Proposed rule (writer's (a)): keep math-only boxes inside the closed formula; open only salvaged math-only constructs, never a
    formula. A third round needs DG's go. Checked 2026-12-23: 1903.08357 and 2203.12624 convert without an Error;
    pdflatex fails on 2205.15376 too; 2
  - SALVAGE-SILENT-MALFORMED — [diagnostics] (SALVMATH reviews) a Fatal salvage can still insert schema-invalid elements
    with no Error: a `\frac` `XMApp` directly in `<para>` after `\rulebox` (1903.08357 `S6.I9.ix1.p2`, base and head
    alike), a stray `\left(`, a `<tag>` in `\section` math; "fail toward flagging" asks for a `malformed` Error wherever
    the salvage inserts an element the schema rejects (changes error counts corpus-wide: needs its own A/B); 2
  - TIMEBUDGETIMG — [reliability] image conversion can run into `--timeout` after math parsing (2210.06397: 360 of 365 s). Of 25,734
    papers with graphics it is the only one over 40 s; a fixed reserve would cut seven whole papers; 3
  - TOKLOCLINT — [diagnostics] `cargo clippy -p latexml_core --features token-locators -- -D warnings` has 7 lints
    (6 unnecessary qualifications, one collapsible `if`): nothing builds the feature; `NEXT_TESTTIDY`; 1
  - TOKENLOCFEAT — [diagnostics] `T_CS!` tests `#[cfg(feature = "token-locators")]` inside `macro_rules`, so in the
    calling crate: the macro should call a function of latexml_core that fills the field; then one CI step
    `cargo check --workspace --features latexml/token-locators`; `NEXT_TESTTIDY`; 1
  - SKIPLOG — [diagnostics] 45 `eprintln!("SKIP …")` sites in 35 test files do not write the skip log: move
    `skip`/`skip_log_path` down to `latexml_core::util` and re-export, so unit tests of core, post, package and
    contrib can call it; `NEXT_TESTTIDY`; 1
  - ERRORCAPBYPASS — [diagnostics] 2302.01757 logs 502 Errors before its Fatal: some Errors pass the 100-Error stop;
    which ones is not known; `RC_SINGLES2`; 1
  - SALVAGEFLOOR — [diagnostics] a loop or capacity Fatal in the body keeps nothing: 40 paragraphs and then
    `\def\w{a \w}\w` give a 39-byte page (`Stomach:Recursion` drops the innermost list, which is the body;
    `Timeout:Recursion`, the pushback and token limits keep nothing by design). Keep the body up to the last finished
    paragraph for every limit Fatal, after letting the loop's tokens to `\relax` as Perl's `hardYankProcessing` does
    (`Error.pm:330-334`), under a small build budget; witness for the budget 2605.25400. Takes the loop part of
    FATALSHRUNK and SALVAGEGIANT; `ADV10_FAILURE` step 1; needs DG's ruling before the cut-off, else here; 5
  - ERRCAPPAR — [diagnostics] the 100-Error cap is a document total (Perl's); TeX's count resets at every paragraph
    (tex.web:1786-1789, :21183). 150 paragraphs with one stray `}` each: pdflatex 150 errors and a 4-page PDF, ours a
    Fatal at 101 and the last 49 paragraphs lost. tikz papers already run with a cap of 1,000 (`tikz_sty.rs:45-46`).
    Proposed: per-paragraph count, document ceiling 1,000, same-message cap keyed on position; an OD entry; answers
    FA5ERRCAP and ERRCAP395; needs DG's ruling and SALVAGEFLOOR first (1302.1281 keeps less at end of input than at
    the Fatal); `ADV10_FAILURE` step 2; 5
  - TIMEDIGEST — [reliability] a time limit reached while reading leaves an empty page, where Perl keeps what it has
    read; needs a ruling; 2

## 5. Kernel: expansion and digestion

TeX and LaTeX kernel semantics: expansion, catcodes and characters, registers, groups, modes, paragraphs, environments, argument readers.

  - QA76 — the upstream-issues survey's post-merge rows (done 2026-11-14: `agent_reports/report_QA76.tsv`, repros `scratch_QA76/min/`; 314 open, 60 run: 45 fixed in oxide (7 only under raw loading), 12 same as Perl, 1 oxide-worse; #2263 llncs keywords and #711 apacite `\fullcite` are QA76A, PR #871 merged): upstream #2714 `\ExplSyntaxOn` across `\begin{document}` — sect02.rs:356-368 forces `\ExplSyntaxOff` at `\begin{document}` where latex.ltx:18364-18378 restores per file (E=7 vs Perl/pdflatex 0; 0 of 442 census users; RED `m2714a.tex`); #2417 listings `morestring=[b]` `\lstinline!B!` prints "BB" (invented, ≤12k); #2674 thmtools `sharenumber=`+`numberlike=` (≈230); #2084 combelow raw (≈1k); #2371 siunitx `\micro` invisible times (cosmetic); #2096 amsart `\thanks` → acknowledgements (markup); #1763 block content in `\marginpar`; 3
  - QA26R — QA26's residuals (#854; QAB8): `\addvspace` is a no-op (`paragraph-mode/addvspace_between_paragraphs_takes_the_larger_red`); two `\vspace`s in a paragraph end it at the first (`paragraph-mode/two_vspaces_in_a_paragraph_stay_in_it_red`); a mid-paragraph `\vspace` splits the paragraph where TeX keeps one (Perl too; ~2 % of papers; its own mechanism); 3
  - TLY — A target TeX Live year per conversion (with QA05: the kernel-version switch and `\@ifundefined` per year,
    QA05/QA06). Legacy-TL witnesses, where TL 2025 pdflatex fails at the same first error: 1303.3255 (ar5iv #183;
    scrbase "\CurrentOption loop detected", puclassicthesis.cls:99), 1404.3143 (ar5iv #597; icmart.cls:1282-1285 patches
    `\[` by matching a `$`); also row SCICITEREF (2209.13209); 5
  - KC — Kernel capability program K20-K23, C3/C6/C7; 5
  - MS — TeX's math-group recovery, items (1)-(5); 3
  - LOADFMT — the strict-`LoadFormat` audit's live residual: a ~72-CS Perl-only long tail (the 58 "misc atomics" + the investigate bucket, minus the ported `\bib@*` family; [`archive/PERL_LOADFORMAT_AUDIT.md`](archive/PERL_LOADFORMAT_AUDIT.md)) — demand-driven, bounded by the corpus success gate, not a release blocker; 3
  - CNTE — counter readers' leniency where pdflatex errs: `\newcounter{foo}[nosuch]`, `\setcounter{chapter}` in article, `\addtocounter{zzz}` (pdflatex 4 `!`; ours 0 E 5 W) (revGA1d); `\bibitem` does not step enumiv (`bibitem_steps_the_list_counter_red`); cleveref + varioref FIXED by VREFCLEV (OD #1144); 3
  - F1 — Per-encoding text commands, the residual; 3
  - REGW — the core register lookup could Warn on an undefined CS once the kernel's optional-register probes use the quiet lookup (a Warning there added geometry `\Gm@tw` Warnings to 27 of 200 papers; #843, OD #1036); 1
  - IFUNDEFCS — (ruling needed) `\lx@ifundefined` reads its name with `Expand!` (as Perl's
    Base_Utility.pool.ltxml:23-31), where TeX's `\csname` stops at an unexpandable `\let` with "Missing \endcsname
    inserted" (`gullet.rs` `read_cs_name_inner` raises it); reading it as `\csname` does turns runaway loops (CCJNL397's
    author `\fmt` + `\@ifundefined`) into an honest Error, a divergence from Perl's deep recursion; since #924 such a
    loop ends in one counted `Fatal:Timeout:Recursion`; 3
  - VERBARGR — `\verb` in arguments after #922/#924: where a binding pushes an argument back without its braces
    (`\multicolumn`, `\textbf`) the verb scan still runs to the line's end — `\multicolumn{2}{l}{x \verb+a+ y}\\ c & d`
    (an extra `&`), `Pre \textbf{\verb|x| y} post.` (4 Errors, text moved); astro-ph0108286 keeps its text: end the verb
    where the pushback runs out, or push it back with braces (VERBARG-NOBRACE); `\mbox{\verb|m| after}` pdflatex 1
    Error, ours 0 (VERB-MBOX); a `\verb` in a bigfoot minipage footnote pdflatex 5 `!`, ours 0, the leniency of
    fancyvrb's `\VerbatimFootnotes` (BIGFOOTMINIPAGE; defer); 3
  - TILDEFN — a `~` in a file name becomes `\lx@NBSP` (`latexml_engine/src/plain_constructs.rs:472` overrides latex.ltx's `~`, which is a literal `~` inside `\csname`, latex.ltx:9413-9419, and in file names, :19727-19730); `\input{a~1/child/body}` / `\subimport*{…/a~1/…}` → `Error:missing_file:a\lx@NBSP1/…` where pdflatex reads the file (Perl errs too); fix: define `~` per latex.ltx (protected; literal inside `\csname`) and have `\lx@set@path`/`\lx@append@path` use `gullet::expand_as_csname_text` — changes Linux output (`gullet.rs:3794` maps `\lx@NBSP` to U+00A0 in label names, CLUSTER-NBSP) — SHARED, MED (found by the Windows triage: 8.3 short names carry `~`); 3
  - STARTALIGNGRP — `\start@align` under a document's renewed `{alignat}` ended by its own `\math@cr\black@\totwidth@
    \egroup\egroup` (eqndefns-left: 2601.10843, 2602.04048): Fatal Recursion → 3 Errors, still an empty document; open
    the alignment in a group a plain `\egroup` closes (repro alignment/start_align_under_redressed_alignat). rc2 2026-11-23: no longer Fatal, but 2601.10843 keeps 1,328 of pdflatex's 15,212 words (63 Errors). Deferred, decided by difficulty (DG 2026-11-23); Reach (census 2026-11-24): 3/30k ≈ 279 papers; 3
  - INLSCAN — OD #1079's rule (an inline constructor that sets authored text starts the paragraph, #909) is applied by a
    scan that cannot see imperative (`sub`-bodied) constructors or ones opening with a non-inline element: a follow-up
    scan for full coverage; algorithmic/algorithmicx's `\hfill` stand-ins do not enter horizontal mode as TeX's `\hfill`
    does (ALGHFILL; no loss seen); 3
  - PHANTOMPAR — (Perl-shared) `\phantom{Y} starts here.` / `\vphantom{Z} starts here.` glue the next word where TeX
    starts the paragraph (latex.ltx:15617 `\leavevmode@ifvmode`), and `enter_horizontal` alone would drop a paragraph a
    phantom alone holds (`isSpace` whatsits in `repack_paragraph`, Perl `repackHorizontal`): (a) `\phantom`/`\vphantom`
    dispatch like `\hphantom`, a restricted-horizontal text branch with enter_horizontal (the code of the 2004.10048,
    2605.21158 witnesses), or (b) the repack keeps a paragraph whose only content is a phantom box; RED
    `paragraph-mode/phantom_starts_the_paragraph`; 3
  - ENDDOCRES — `\end{document}`'s residuals (REGFIXJ): an environment open at the end is Perl's Warning where TeX's
    `\@badend` errs (ENDBADEND; the standing rule says Error: count the corpus first); `enddocument/info` and
    `\AtEndAfterFileList` never run, nor a package's (non-top-level) late-hook code (ENDINFOHOOK); raw ltxgrid's
    output-routine messages (`\do@output@MVL`/`\do@output@cclv`) never fire (LTXGRIDMSG, LTXGRIDOUTPUT; 2401.03827:
    empty `ltx:p`s at the end, the document's own afterlastpage/afteraux code dropped; option: a no-output stand-in in a
    binding); a hook that detokenizes the grabbed tail prints `“lx@enddocument@tail` where pdflatex prints
    `“@kernel@after@enddocument` (ENDTAILNAME; name the slot after latex.ltx:15258's); a hook that drops what it grabbed
    before `\@checkend` drops `\lx@enddocument@tail` with it, so its `\clearpage` adds a `<pagination>` (ENDTAILDROP;
    synthetic, repro `expansion-primitives/enddocument_hook_scan_drops_the_tail.tex`, OD #1107); `\deadcycles\z@` before
    `\@@end` would let ~40 papers' `\patchcmd\enddocument{\deadcycles}` (quantumarticle.cls, cedram.cls) succeed
    (DEADCYCLES; its own A/B); 3
  - ESCAPECAT — no token carries `Catcode::ESCAPE`, so tests on it are dead: `siunitx_sty.rs:488` never adds Perl's
    `T_SPACE` after a matched control sequence (siunitx.sty.ltxml:207; fix with a `\num` A/B, `tex=` spacing moves);
    `amsmath_sty.rs:1105`/`:1114` redundant, `tex_character.rs:232`, `latexml_sty/mod.rs:199` unreachable arms; 1
  - ROUTESCAN (after REGTAILC) — `converter.rs::begins_document_in_pdf_branch` (OD #1154) misses a switch right after
    any control word (`\makeatother⏎\ifpdf⏎\begin{document}`, likely IEEEtran's `\IEEEoverridecommandlockouts⏎
    \ifCLASSINFOpdf`): block only after definers and prefixes (`\newif`, `\let`, `\def`…, `\global`, `\expandafter`,
    `\providecommand`/`\newcommand`); `uncommented_code` does not strip comment.sty `comment` environments, so a
    `\begin{comment}\ifpdf\end{comment}` flips the route (also the figure cue, `has_latex_cue`); two nested unclosed true
    conditionals before `\begin{document}` give `Error:expected:\fi` + Fatal where pdflatex typesets with two
    "incomplete" warnings (pre-existing). Probes `tmp/rv/route/t07, t08, t15`; 3
  - YARGDEFCOUNT — (INTW5 review P1, pre-existing) `\@yargdef` parses its count as a string where latex.ltx:1281 uses
    `\number #3` (`sect08.rs:129-131`): `\@yargdef\fh\@ne{\numargs}{(#1#2)}` gives 2 Errors ("#1/#2 should never reach
    Stomach") and `J[(12)mn]`, pdflatex `J[(mn)]` clean. Reachable from raw callers that pass a macro count
    (etoolbox.sty:81, elsarticle.cls:609, biditools.sty:631, mhsetup.sty:163, tocbasic.sty:2006); 1
  - LISTSHORT-REVTEXBIBARG — [kernel] (LISTSHORT leftover: `\list`, `\usecounter`, `\@mklab` not `\long`, OD #1173, KPE #1348)
    revtex4's `thebibliography` argument is required (revtex4.cls:5549), so in TeX a bare `\list` after `\begin{thebibliography}`
    is consumed as it. Our kernel reads the argument only when braced (Perl latex_constructs.pool.ltxml:4010-4016), so 1310.5566
    keeps 1 Error where pdflatex gives 0. Fix in the revtex4 binding or the kernel, with an A/B over classes whose argument is
    optional. Repro `tools/perfect_kernel/repros/list-structure/list_argument_ended_by_a_paragraph_in_a_bibliography.tex`; 1
  - LISTSHORT-ITEMPAR — [kernel] (LISTSHORT leftover: `\list`, `\usecounter`, `\@mklab` not `\long`, OD #1173, KPE #1348) TeX's
    `\@item[#1]` is not `\long`, so `\item[a\par b]` errs in pdflatex, while our `\item` constructor probably reads on (suspected,
    not run); compare OPTPARRULE; 1
  - CSNAMEDEF — `\cref@{thm}{Theorem}` leaves a `\def` between `\csname` and `\endcsname` (apris.cls + cleveref), the cascade
    that starts both EOFRUNAWAY witnesses' end-of-input runaways (2511.11682, 2510.17429). Root-cause vs Perl and pdflatex; 1
  - CARETUTF8-INVALID — invalid caret-encoded UTF-8 is not pdflatex's reading (OXIDIZED_DESIGN_DIVERGENCES #1176's
    residuals): with the kernel's utf8 alone `a^^80b` keeps a hidden U+0080 and 0 Errors (pdflatex 1, `Invalid UTF-8
    byte "80`); an incomplete sequence (`13^^e2^^80x`) gives 3 Errors and prints the bytes (pdflatex 2, bytes dropped);
    after `\catcode"E2=12` a run is still joined (pdflatex errs 3 times); a continuation `^^` written with another
    catcode-7 character is not joined. No corpus witness (reviewer probes); 3
  - INSERTXML-CLONE — (issue 1034's review, suspected) `append_clone` (`document.rs` ~:7480) re-creates an element through
    `open_element_internal`, so a clone of an `insertXML` chunk (the math main-fork XMText clone, `base_xmath.rs` ~:1777; XMRef/
    XMDual copies) drops the empty attributes the original keeps; route it through `set_copied_attribute`; 1
  - RENEWUNDEF — (PGF1007 residual, Perl parity) `\renewcommand\foo{x}` on an undefined (or `\relax`) `\foo` gives 0
    Errors where pdflatex says "Command \foo undefined", and a second `\newcommand\foo` gives an Info where pdflatex
    errs "already defined". Perl the same (`\renewcommand` has no check, Engine/latex_constructs.pool.ltxml:2537-2539;
    `\newcommand` gives an Info, :2526). Our hypothesis, unmeasured: an Error risks false positives both ways — a
    binding that lacks a class's command (`\renewcommand`) or predefines one (`\newcommand`). Needs a census and a
    ruling (the Error policy says Error where TeX errs); now also reached by biblatex's document-wide `\true`/`\false`
    (BLXBBLSCOPE); 3
  - CHARSILENT — (CHARNONBMP review) where pdflatex reports "Bad character code", these stay silent: `\char` of a negative
    code, a surrogate or a code past U+10FFFF; an unused `\chardef` above 255 (pdfTeX errs at the definition,
    tex.web:22911); `\accent` above 255; the `\catcode`/`\lccode`/`\uccode`/`\sfcode`/`\mathcode`/`\delcode` indices above
    255. A census and the Error policy decide each; 3
  - ENDXREDEF-BOTHSIDES — a style that redefines both `\X` (`\def\table{\@float{table}}`, `\renewenvironment`) and
    `\endX` still loses its `\endX` work, as in Perl; the census finds 2,947 of 15k papers redefining both sides, mostly
    in bound classes, so a fix needs its own A/B; 2
  - ATITEMLOOP — `\@item` loops into a document or class `\item` that calls it, a Fatal on base too: a `\list{}{}`
    whose body does `\def\item{\@noitemargtrue\@item[]}` (cupbook.cls:1719's shape), a trivlist that defines `\item`
    after it opens, and a top-level `\@item` call. Perl's pool:1297 `DefMacro('\@item','\item')` ("Hopefully no
    circles") is the cause. Fix: `\@item` is the innermost list's item command, recorded at `begin_itemize`
    (latex.ltx:15964-15979); a no-bracket item keeps its default label and number (`\@noitemargtrue`,
    :16021-16025); outside every list, `\par` plus an Error where TeX says "Lonely \item" (:9016). Same root: a
    document `\item` defined inside a list, with a trivlist nested in it, prints "X, x" where pdflatex prints
    "X (x)". No arXiv witness. Probes `scratch_TRIVLISTITEM/r2/` c08, c09, c12, p07; 2
  - TXTSYMUNAVAIL — with `[LAE,T1]{fontenc}`, an Arabic letter in T1 text is dropped silently (`\TextSymbolUnavailable`
    is a no-op in sect08.rs) where pdflatex errs "Command \dal unavailable in encoding T1"; SHARED with Perl; 1
  - PROTUCHAR — `\DeclareUnicodeCharacter` defines an unprotected active character (sect08.rs; Perl the same), where
    utf8.def:178-188 makes the lead byte `\protected`: `\edef\x{د}` gives `\?\dal` (pdflatex `د`); PERL-ORIGIN; reach
    unmeasured (2003.09520 now bypasses it through the arabtex binding); 3
  - C0CATCODE — our LaTeX format keeps catcodes 1-31 (but tab, ^^J, ^^M) at 12 where latex.ltx:22184-22189 makes them
    13, so a C0 byte in a document without inputenc prints as its OT1 glyph (`^^H` → Φ) with no diagnostic, where
    pdflatex errs and drops it; `\DeclareUnicodeCharacter` therefore counts a C0 control of catcode 12 as active
    (KPE #1386's interim exception, RED `unicode-catcodes/declare_unicode_c0_made_other_errs_red`). Fix: the format's
    catcodes as latex.ltx sets them, with its own A/B (dropped glyphs, new Errors, a dump change); OD #1137 names it.
    Probes `scratch_revINPUTENCDECL/pr/p16_c0_noraw.tex`, `p9`, `p10`; 1
  - DECLUNIGROUP — `{\DeclareUnicodeCharacter{0008}{X}}` then `A^^HB` gives 1 Error and "AB" (ours and Perl, whose
    `DefMacroI` is local, latex_constructs.pool.ltxml:5885); pdflatex 0 errors, "AXB" (utf8.def:217-220 `\gdef`).
    PERL-ORIGIN; repro `scratch_rcUNICTRL3/rep/group.tex`; 1
  - BOX395 (replaces the row) — stand-ins where TeX has none, or none where it has one: `\item[\foo]` 4 Errors against
    pdflatex's 2; run-in headings (latex.ltx:17268-17270, :17313) and titlesec's starred heading under `\titleformat`
    take the stand-in where TeX errs (pdflatex 6, ours 2, text kept); a titlesec format or before-code whose last macro
    takes TeX's `\ifhmode` or `\kern` (pdflatex 2-4), and a number ending in a macro TeX reads at a `}`
    (an unprotected one in `\refstepcounter`'s `\protected@edef`, latex.ltx:14963; a `\thefootnote` in its mark's box;
    float.sty's caption), are 0 here, text kept; no-width
    `\makebox{}`/`\framebox{}`/`\fbox{}` give 0 where pdflatex has 2. Titlesec's numberless title also loses a written
    last space that its `#4{#8}\kern\z@\ttl@strut\@@par` (titlesec.sty:754-755, :777-778) keeps. Named in OD-1219; 2
  - PGFINVIS-HIDE — `\pgfsys@begininvisible` now takes no argument, as in pgf, but shows the material pdflatex hides
    (talk.cls:279, :293, :309 hide this way too). Open: how hidden text spans a node's interrupted picture
    (`\pgfinterruptpicture` sets `\pgfpicturefalse`, pgfcorescopes.code.tex:756). Guard row
    `pgfsys_invisible_takes_no_argument`; witness 2012.04400; 3
  - TABACCNEST — a nested `\a` accent, ``\a`{\a'{u}}``, renders "`ú" (a spacing grave) in body text and frontmatter
    alike, where ``\`{\'{u}}`` gives "ú̀"; engine-wide, not frontmatter; 2
  - C1BYTEACTIVE-a — under `[utf8]`, `\def <8E>{\'e}` with no `\catcode` line errs `expected:<cs>` and prints
    "caf<U+008E>", where pdflatex reads the byte utf8.def:174-190 already made active and prints "café": nothing marks
    the byte as the document's before the `\def` reads it (mouth.rs `utf8_c1_byte_is_owned`, OD #481's C1BYTEACTIVE
    addendum). RED `unicode-catcodes/utf8_c1_byte_def_without_catcode_red`; 1
  - C1BYTEACTIVE-b — an owned C1 byte and a U+008E of a UTF-8 line are one `T_ACTIVE(U+008E)` with one meaning:
    `\DeclareUnicodeCharacter{008E}{X}`, `\catcode`\<8E>=13 \def <8E>{\'e}`, then `caf<8E>` and a UTF-8 `<C2 8E>x`
    give 0 errors, "café and éx." (the declaration lost), pdflatex "café and Xx." (base 1 Error, "Xx"); with no
    declaration the UTF-8 character prints "é" where pdflatex errs "not set up"; a declaration and a `\catcode` with
    no `\def` print "X" for the byte where pdflatex errs "Invalid UTF-8 byte". Fix needs a route-distinct token or
    meaning (an `\lx@` name must not reach `tex=` or reversion). RED
    `unicode-catcodes/utf8_c1_owned_byte_and_declared_code_point_red`; 2
  - DEFMACROSPACE — a string-body `DefMacro!` drops its body's leading and trailing spaces: authblk `X\Authand Y` gives
    "XandY" (pdflatex "X and Y"); audit `\Authand`, `\Authands`, `\bysame`, jair `\And`/`\AND`, omnibus `\sur`; 2
  - PGFKEYSNATIVENOEXP (P3, RUST-ONLY) — [expansion] the native pgfkeys key names (pgfkeys_code_tex.rs
    `key_text(&Expand!(…))`) are not read by `\csname`'s reader, so `\pgfkeys{/u/k\noexpand\foo/.initial=W}` keeps
    `\foo` in the key and W is never found, silently: ours 0 Errors, "[V] [] [] []"; pdflatex 1 `!`, "[V] [W] [] [W]",
    as ours with `LATEXML_PGFKEYS_NATIVE=0` and Perl. Repro `tikz-pgf/pgfkeys_native_noexpand_in_a_key_name_red.tex`.
    Synthetic; 1
  - PXDIMEN — [expansion] (D4 FRACTION) `\pdfpxdimen` reads 0.0pt where pdfTeX gives 1.00375pt (1 bp), and our `px` is a
    fixed 1 bp where pdfTeX reads it from the register: `\pdfpxdimen=2pt \dimen0=1px` gives 2.0pt in pdfTeX, 1.00374pt
    here. The engine's output `pxValue` (pgf, xy, pstricks, picture) converts at DPI 100. Target: the register set at 1
    bp and `px` read from it; output px at 96 per inch, as OD #1189's hints; 3
  - SECTMINIPAGE — [digestion] a `\section*` in a `minipage` begun in vertical mode becomes `<section
    class="ltx_minipage">` and swallows the text after it (no ICML needed; base the same). Probe `scratch_ICMLAPPTITLE/`
    k02; 1
  - ACKFLOAT — [digestion] a `{figure}`/`{table}` inside an acknowledgements environment closes the element (the
    float's closing `float_to_element`, sect09.rs, meets an auto-closing element), where pdflatex floats it and runs
    the ack on; the text after it leaves the acknowledgements, the end now warns (OD #1275). Option: a non-closing
    float out of any auto-closing frontmatter container, as from `ltx:abstract`. Witness 1904.01687 (two
    `{marginfigure}`s in acmart `{acks}`) (float placement); 1
  - CAPTWOINBOX — [digestion] two captions in one boxed minipage or cell minipage become one float holding both
    labels: repros captions-floats/two_captions_and_a_noindent_note_in_an_hbox_minipage (pdflatex "See Tables 1 and
    2", both in the list of tables; the twin without `\noindent`: "See Tables 2 and 2", one entry) and
    two_captions_and_a_noindent_note_in_a_tabular_cell_minipage (the Panel route: one figure panel `S0.F2` holding both
    captions and both labels). The `\noindent` shapes keep Perl's Errors (the last unwrap declines a box with two
    numbered captions; guard
    `perfect_kernel_batchcapinblock::two_captions_and_a_noindent_note_in_an_hbox_minipage`); the twins are silent.
    Fix: split the box's content at each caption into its own float or panel; 3
  - IFSTUBPERUSE — [expansion] an undefined `\ifX`'s reading is decided at its first use and stands: a first use its
    input closes makes it `\iffalse`, so a later use nothing closes skips the rest of its file (`First use \ifdraft
    Draft\else Final\fi{} closed. Second use \ifdraft unclosed words. Tail words kept.` keeps nothing after "Second
    use"; pdflatex keeps it all; review probe q10second.tex), likewise a first use closed in an `\edef`, `\message`
    or `\expanded` text, then a bare unclosed use (`\edef\x{\ifXk A\else B\fi}` … `\ifXk Later bare use unclosed
    words.` stops after the bare use; round-1 review probe b5later.tex). The kept `\iffalse` also counts as an opener
    in every later skip, where TeX's `pass_text` (tex.web §494, `cur_cmd=if_test`) passes an undefined name by.
    Decide per use, the name staying undefined (OD #1269 residual): the tex.web audit's stronger option, a stub
    "undecided" until it is expanded, whose `invoke` runs the dry run from the live skip's own start (it also settles
    IFSTUBCELLHEAD); content loss, the defect IFSTUBRUNOFF fixes, at a second use; 2
  - IFSTUBTEXTFONT — [expansion] a closer from the surrounding command's own code closes the name: `\textit{\ifB
    italic words}` (latex.ltx `#1\check@icr\expandafter\egroup\fi`) skips the argument's words and the `\egroup`, and
    the font runs on (review probe q9wrap.tex: P2 and P6, `\textit` and `\textsc`, lose their words); only TeX's
    reading of the name fixes it; 2
  - IFSKIPOUTER — [expansion] an `\outer` macro in skipped text ends TeX's skip with "Incomplete \iffalse" and a
    frozen `\fi` (tex.web §336 `check_outer_validity`), and the macro is read again; ours and Perl pass it and skip on
    (`\outer\def\outerx{O}` … `Start \iffalse a \outerx b \fi c.`: pdflatex "Start Ob c." with 2 `!`, ours
    "Start c." with no Error); synthetic; 1
  - ACKPARBREAK — [digestion] paragraph breaks inside an acknowledgements environment run together (`Text
    one.\n\nText two.` gives "Text one.\nText two."; Perl too; pdflatex separate paragraphs); the frontmatter-item
    path gets `<break/>` for the same input (#766), the environment path nothing. Make them `<break/>` as in #766,
    keeping `p` out (acknowledgements). The default path of acmart `{acks}` and revtex4-2 `{acknowledgments}`
    (review probes: E=0, pdflatex two paragraphs, 0 `!`); 3
  - INPUTRELAX — [expansion] an `\input` met while scanning `\input`'s file name is expanded, where TeX inserts
    `\relax` and ends the name (tex.web:7807-7809 `name_in_progress` → `insert_relax`): `X \input a.tex\input b.tex Y`
    (pdflatex 0 `!`, "X AAA BBB Y") gives 1 Error `missing_file:a.texBBB` and "X Y"; Perl the same (KNOWN_PERL_ERRORS
    #1428). Witness cs0603122 (`\input boxedeps.tex\input epsf.tex`): on BOXEDEPS 1 Error, from
    `\SetRokickiEPSFSpecial` expanded during the name scan before boxedeps is loaded, and its 3 graphics kept; reach
    not measured; 3
  - ATOPHMODE — [digestion] a generalized fraction in horizontal mode (`Text {a \atop b} here.`; siblings `\over`,
    `\above`, `\…withdelims`, `\choose`, the `\lx@generalized@over` path) opens math silently and swallows the rest of
    the paragraph into a Math (`tex="a \atop bhere."`), 0 Errors, where pdflatex gives 3 "Missing $ inserted";
    pre-existing; a kernel construct, reach not measured; 3
  - FLOATINLINE — [digestion] run 423's `<ltx:float> isn't allowed in <ltx:inline-block>`: 3 of 3 sampled still err on
    the 2026-12-10 binary (1110.3898, 1202.1692, 1509.08764; ADV_NEXTBATCH16 §4); not probed against pdflatex, not
    rooted, the cluster not counted; 3
  - ARITHOVERFLOW — [digestion] `\multiply` and `\divide` never raise "Arithmetic overflow" and store the out-of-range
    value (tex_registers.rs:133-170; Perl-origin, TeX_Registers.pool.ltxml:111-125): `\A=10000pt \multiply\A 1024` gives
    10240000.0pt and an integer `\count255` 4000000000, which err only when scanned later ("Dimension too large");
    tex.web §1236/§1240 (`mult_and_add`, `x_over_n`) err "Arithmetic overflow" on an overflow or a division by 0 and
    leave the register unchanged. Repro scratch_rcQCIRCUIT/r3/m1.tex (pdflatex 3 × "Arithmetic overflow"). Fix: checked
    int, dimen and glue arithmetic, the Error, no `set_value`, still `after_assignment()`; a KNOWN_PERL_ERRORS entry.
    Cures no paper (TeX errs on them too); 1
  - HEADINGMODE — [kernel] after a sectioning heading our mode is horizontal where pdflatex's and Perl's is vertical:
    `\section{S}\ifvmode V\else H\fi` → pdflatex and Perl "V", ours "H". The same holds after `\section*`,
    `\paragraph` and `\label`. Rust-only. It lasts only until the next `\par`: `\section{T}\par\ifvmode…` and a blank
    line after the heading give "V" as pdflatex (`\noindent` after the heading gives "H" in both). The common
    `\section{S}\vspace{-2mm}Text` shape converts as main cbb4cba440f, the same text as pdflatex. A macro that tests the mode
    right after a heading (`\ifvmode`, `\ifhmode`) takes the wrong branch; `\moveright` keeps Perl's markup there only
    because of the paragraph branch of OD #1291. No witness; reach unmeasured (the census cannot tell a heading
    followed by a mode-testing macro inside package macros). First probe: the MODE our sectioning constructor leaves
    behind; 1
  - SECTNAMETITLE — [kernel] a section title composes `\<type>name`, which LaTeX's `\@sect` never prints
    (`\lx@format@title@@` → `\lx@fnum@@`, Perl Base_Utility.pool.ltxml:1098-1104, Perl the same):
    `\def\sectionname{Sec}` gives the title "Sec 1 Intro" where pdflatex prints "1 Intro" (review f10), and a
    self-naming `\def\sectionname{\sf\sectionname}` errs once at the title where pdflatex is clean (f02; `report`'s
    `\section` f12). Invented visible content; no corpus witness. Synthetic; 2
  - MATHSCRIPTSIZE — [digestion] script-size boxes measure at text size: `\underset{long}{X}` 140.4pt vs TeX 88.65pt, a
    `\scriptstyle` run 119.5pt vs 88.65pt; 0810.1785's entry 483.8pt vs 280.5pt. Re-measure first: since XYSTACKSIZER
    (OD #1328) an `\xymatrix` cell's `\underset{<30 letters>}{X}` and `\scriptstyle` run are TeX's 124.3385pt (the
    run already was), and 0810.1785 converts with 0 Errors; 2
  - NATBIBOPTCLASH — [kernel] `\documentclass{aastex701}` + `\usepackage[sort]{natbib}`: pdflatex raises "Option
    clash for package natbib" (an Error) and keeps the class's unsorted order; ours applies `sort` silently (the
    binding's natbib already loaded with other options). Minimal input: those two lines and `\citep{z,a}`; 2
  - OBEYSPMISS — [digestion] an obeyed space read as unbreakable where pdflatex breaks (`obeyed_space_breaks`,
    fail-safe; OXIDIZED_DESIGN_DIVERGENCES #1298): a kern followed by glue (`\def\@xobeysp{\kern1pt\ }`), `\hskip`
    after a penalty (`\nobreak\hskip1pt\penalty0`), a command whose arguments are not a group (`\hbox to 0pt{}\space`),
    a conditional (`\iftrue\space\fi`), a macro with parameters (`\@firstofone\space`); no such package seen; 1
  - OBEYSPGLUECMD — [digestion] the opposite direction, marked breakable where pdflatex overflows (worse than a miss):
    `obeyed_space_breaks` reads a command that adds glue or removes items as one item: `\nobreak\hfil\space`,
    `\nobreak\hfill\ `, `\nobreak\hspace{.5em}\space`, `\nobreak\unskip\ `, `\ignorespaces\space`,
    `\nobreak\color{red}\space` (pdflatex Overfull 117-337pt each); no TeX Live 2025 package sets `\@xobeysp` so. Fix:
    `\hfil`/`\hfill`/`\hss`/`\hfilneg` as glue by meaning, `\unskip`/`\unpenalty`/`\unkern`/`\ignorespaces` stop as no
    break, or fail-safe: any other parameterless unexpandable command reads as no break (`\mbox{}` stays an item);
    probes scratch_revOFW1/v/a01-a11, agent_reports/REV_OVERFLOWWRAP_r1_2026-12-11.md S1; 1
  - EMPTYMBOXTEXT — [digestion] an empty `\mbox{}` is an empty `<ltx:text xml:id=…/>`: spverbatim makes one per space
    (`a<text xml:id="p1.1.1"/> b`), an empty span per space in the HTML; 1
  - MATHEM — [kernel, SHARED] an `em` in a script-style numerator is measured from the style-scaled font
    (Perl `State.pm:735` `getEMWidth` of the current font; `state.rs` `convert_unit`), where TeX takes `quad` of the
    text font whatever the style: a `\qquad` in a text-style `\frac`'s numerator is 20.00003pt in pdflatex, 16.38895pt
    here; under `\scriptsize`, `\[\begin{array}{l}\frac{a \qquad b}{c}\end{array}\]` gives 9.8pt, below the parser's
    10pt PUNCT threshold (MathParser.pm:415), so `a` takes it as `rpadding`. Global, HIGH risk; mathpartir rules no
    longer hit it (MPRLAYOUT sets them in display style); 2
  - HBOXTEXFONT — [kernel] the `tex=` of an `\hbox` drops the font commands inside it: `$x\hbox{\textsc{Nm}}$` →
    `x\hbox{{Nm}}`, every named mathpartir rule `\hbox{\small\small{Nm}}`; the XML keeps the font (`font="smallcaps"
    fontsize="90%"`) (review probe `scratch_revMPRLAYOUT/p/c1.tex`); 1
  - XMHINTORPHANID — [core] a kept `XMHint` (a wide space's PUNCT in a formula that does not parse, and already on base in a
    parsed one, `\[a=b\qquad c=d\]`) carries an `xml:id` nothing references, which Perl's output lacks; the orphan-id strip in
    `latexml_oxide/src/core_interface.rs` ≈2718-2733 covers `XMTok` only. Not emitted in HTML; strip it on `XMHint` too; 1
  - PICFONTEM — [core] (b) a top-level pgf or xy picture keeps main's px (0.865x the PDF at ar5iv's 16px body) where
    the class's real `\normalsize` is unknown or a binding size of 12pt or more (also where the preamble amends the
    binding's `\normalsize`, `\g@addto@macro\normalsize{…}`: the binding's 10pt stands for the class's size,
    range-checked): REVTeX (society defaults, `preprint` 12pt), mnras (9pt, `referee` 12pt), acmart (9pt/10pt),
    elsarticle, an unknown class, standalone; `[12pt]` article and amsart, whose binding sets labels at 10pt, so a
    label-dominated picture's right divisor is 10, a coordinate picture's 12 (KPE #1454 table). Witnesses 2005.06257,
    2605.14706, 2305.15790, 1912.12070, 2112.06925; 2
  - ATTRLIG — [kernel] a tag's text `close=" -- "` shows "--" where the PDF has "–": TeX ligatures are not applied in
    attribute strings (`Digested::to_attribute`); minimal `\DeclareCaptionLabelSeparator{d}{ -- }`,
    `\captionsetup{labelsep=d}`; 1
  - ILLEGALPARAMNUM — [expansion] a `#n` in a definition's body above its parameter count is TeX's "Illegal parameter
    number in definition" (tex.web §479), read as `##` and printed; ours substitutes nothing, 0 Errors:
    `\def\q#1{[#1|#2]}\q x` pdflatex 2 `!`, "[x—2]", ours "[x—]". Census: a `##1` in a `\newcommand` body works
    for us only because we halve it there, so the fix breaks `omnibus_cls.rs:418-419`
    `\AtBeginDocument{\providecommand{\dgr}[1]{##1}}` (pdflatex `\meaning\dgr` is `\long macro:#1->##1`, and
    `A\dgr{x}B` 1 `!` and "A1B"; ours also lacks the `\long`); 1
  - ZCRAWSTEP — [kernel] a `\label` after a raw `\refstepcounter` of a counter that makes no element names the
    enclosing section: `\newcounter{problem}`, `\newenvironment{problem}{\par\refstepcounter{problem}}{\par}`, then
    `\section{A}\section{B}\begin{problem}\label{pr:a}X\end{problem} \ref{pr:a}` prints "2" (pdflatex "1"); with
    `\label{sec:b}` on the section and `\zcRefTypeSetup{problem}` names, `\zcref{pr:a}` prints "section 2" (pdflatex
    "problem 1"), the section keeping its own names (OD #1309; review probe z8). Perl not checked; synthetic; 0
  - FNOPTLABEL — [kernel] a `\label` right after `\footnote[<n>]{…}` names the note's number, though
    `\footnote[<n>]` steps no counter (latex.ltx:17652-17657 `\@xfootnote`): `\section{A}X\footnote[7]{S}\label{after}
    \ref{after} \zcref{after}` prints "7 section 7" (pdflatex "1 section 1"); after an earlier
    `\footnote` (review probe z20) it prints "section 1", as pdflatex. Perl not checked; synthetic; 0
  - FILEHOOK2X — [kernel] a binding whose inner raw load handles the options runs `file/<pkg>.sty/after` hook code
    twice; pdflatex runs it once: `\AddToHook{file/imakeidx.sty/after}{\typeout{H}}\usepackage{imakeidx}` prints H twice
    (MAIN1353 and ZREFCLEVER r3; refstyle the same; zref-clever on ZREFCLEVER, the first run before the binding's
    definitions). `content.rs` `input_definitions_impl` fires `use_load_hooks(…, "file/after")` (:1610) for the inner
    load and for the outer one. Options: fire the file hooks for the outer load only, after the binding (the binding is
    the package's emulation); or drop `handleoptions` from inner loads whose outer load handles them. The zref-clever
    guards read their versions' files beside the document and stand either way; synthetic; 0
  - L3NEWDUP — [kernel] a second `\tl_new:N` of a tl never set gives no Error: `\ExplSyntaxOn \tl_new:N \l__x_tl
    \tl_new:N \l__x_tl \ExplSyntaxOff` E=0, pdflatex "! LaTeX Error: Control sequence \l__x_tl already defined." (after
    a `\tl_set:Nn` ours errs too). Suspected: the `\__kernel_chk_if_free_cs:N` override
    (latex_constructs_rust_only.rs:1391-1403) asks `\lx@if@pooldefined`, and a fresh tl is `\cs_gset_eq:NN #1
    \c_empty_tl`, a copy of a dump-owned definition, and then likely every declarator that copies a kernel constant
    (`\c_empty_seq`, `\c_false_bool`, …). Unconfirmed; synthetic; 0
  - ZCOPTIONCLASH — [kernel] a second load of a package with new options gives no "Option clash" Error:
    `\usepackage{zref-clever}` then `\RequirePackage[nameinlink]{zref-clever}` E=0, pdflatex "! LaTeX Error: Option
    clash for package zref-clever." Likely every package (latex.ltx `\@onefilewithoptions`' `\@if@ptions` check);
    synthetic; 0
  - RUNFATALLATCH — [kernel] pre-existing (the earlier `errors > 0 → discard` path did the same): a resource Fatal
    that is not a runaway limit (the deadline, the memory budget), caught inside a title-page run (`sect05.rs`
    `TitleRunStart`) that then returns `Ok`, is dropped with the run's diagnostics, but `restore_diagnostic_gates` (error.rs:537-560)
    leaves `RESOURCE_FATAL_SEEN` set, so every later Error is muted until the budget fires again at the next check
    (review REV_FATALBACKSTOP_r1 Q1, by reading; no pdflatex-valid probe). Fix shape: restore the latch with the hold's
    discard, or keep such a Fatal; synthetic; 1
  - PANELOVERLAYPAIR — [kernel] two overlays on one row of a panel figure
    (`\centering\begin{picture}(0,0)…\end{picture}\begin{picture}(40,30)…\end{picture}\begin{picture}(0,0)…\end{picture}\begin{picture}(60,30)…\end{picture}`):
    the core's panel merge (`arrange_panels`, latex_constructs/mod.rs) wraps the first labels picture with the SECOND
    drawing in one `ltx:block ltx_figure_panel`, and leaves the first drawing a bare item, so the second drawing
    starts at the first box's right edge and the first sits at the row's edge; TeX overlays each drawing on the box
    after it. No corpus witness measured; 2
  - FINISHFATALDOC (from STREAMLOOPFATAL's final review) — [engine] a Fatal raised while a kept document's rewrites
    or math parsing run discards the whole document (0 bytes, streamed and eager), where the partial was already
    built: a loop that both the body and a `\lxDeclare[replace=…]` re-enter, streamed under the token limit, wrote
    1,830 bytes on main and writes 0 now; a rewrite's loop alone writes 0 on both; fix: keep what was built, or fall
    back to the partial output, when the finishing phases raise; same class: a constructor's after-build digestion,
    math-parse semantics that expand (`get_xmarg_id`); synthetic; 1
  - IFLIMITSPENT (from STREAMLOOPFATAL's final review) — [engine] the finishing phases refresh the conditional limit
    only when the Fatal's category is `IfLimit` (`core_interface.rs`), the token limit whenever it is spent: a Rhai
    binding that catches `Timeout:IfLimit` and raises its own Fatal leaves the conditional limit spent, and the first
    conditional of the finishing phases raises it again (`conditional.rs` `if_limit`); fix: test spent-ness
    (`if_limit() > 0 && if_count() >= if_limit()`); suspected by reading, not probed; 1
  - KPBBVW — [kernel] a symbol-font alphabet decodes through its encoding's map, not its family's: kpfonts'
    `\mathbb{v}`/`\mathbb{w}` read msbm's ⪸/⪷ where jkpsyb draws ⪷/⪸ (`U_jkpsyb` is reached by `\DeclareMathSymbol`
    only); fix: the alphabet decodes through the declared family's map when one exists; 1
  - MATHCHARUNDEF — [kernel] an undefined class token in `\DeclareMathSymbol{\bot}{\undefinedclassxx}{symbols}{"3F}` is
    silent here (read as class 7), where pdflatex stops with `! Undefined control sequence` because `\mathchar@type`'s
    `\ifodd 2#11` expands it (latex.ltx:13701-13718); pre-existing (base gave no class); synthetic; 1
  - PICVBOXLISTENV — [engine] a paragraph in an environment inside a picture's `\vbox` keeps `nowrap`: `center`
    (a `\trivlist`, lines `\hsize` wide) takes one line where pdflatex takes three. The environment is a box item of
    the `\vbox` (`tex_box.rs` `note_paragraph_width`) because a `\list`'s lines are `\linewidth` less its margins
    (`quote`: one line in pdflatex, `\linewidth` unchanged by `\hsize`), and the paragraph records `\hsize` only.
    Fix site: `repack_paragraph` records the `\parshape` line width. Repro
    `graphics-post/picture_vbox_list_environment_wraps_red`; 0
  - BXJSKANJICS — [catcode] after a bxjs class, `\西暦\today` (manual §7.2, the kanji name of `\Seireki`) errs
    `Error:undefined: T_CS[\西暦]`; pdflatex defines and reads it as `\^^e8` + octets (3 `!`, CJK fonts not set up);
    no arXiv witness yet; 1
  - ACKENDPAR — [kernel] the bindings' acknowledgements end (`end_acknowledgements`, latex_constructs sect04.rs) ends
    no paragraph, where revtex's end is `\par` (revtex4-2.cls:6586-6588): with the begin redefined to a skip
    (openjournal.cls:716-717; 2605.05203, 2606.17270) the text after `\end{acknowledgements}` joins the thanks' `ltx:p`,
    where pdflatex starts a new paragraph (repro `revtex_redefined_begin_end_passes`). Options: (a) revtex's
    `\endacknowledgments` a macro `\par` + the constructor; (b) the same in every binding's end; the same join after an early-closed
    aa/svjour3 acknowledgements (aa.cls:945 `\endtrivlist`; synthetic); 1
  - ACKREDEFMID — [kernel] `\def\acknowledgments{\par}` after a normal `{acknowledgments}` (revtex4-2): the second
    end finds the first element and gives `Warning:malformed … <ltx:para> closed the acknowledgements`, where pdflatex
    is silent; words kept. A group-local "this begin opened one" flag set by each of the 11 bindings' begins would
    decide it exactly. No corpus witness; 1
  - LTXPOOLGROUP — [kernel] a LaTeX pool loaded inside a group (no preload: a trigger such as `\makeatletter`, or a
    braced `\input{x}`, between `\begingroup`/`{` and its end) loses the pool's local definitions at the group's end
    (`\@@input`, `\define@newfont`, `\try@load@fontshape`, the `\lx@enddocument@…` hooks): `\begingroup\makeatletter
    \endgroup\documentclass{article}\begin{document}Text.\end{document}` E=11 where pdflatex has 0 `!`; a plain document
    with the ar5iv preload, `{\input{inc} one.}{\input{inc} two.}\bye`, E=1 (`\@@input`) where pdftex has 0. The eager
    load (tex.rs's triggers, tex_file_io.rs's braced `\input`) runs in the open group and nothing hoists it to global;
    guard `perfect_kernel_batchmscountlatex::latex_pool_loaded_in_a_group_does_not_panic` pins the 11. The seam also
    reads a group-local value: `{\countdef\mscount=26 \input{x}}\documentclass{article}` leaves `\mscount` =
    `\count25` (pdflatex: undefined), `{\let\+\relax \input{x}}\documentclass{article}` leaves `\+` = `\tabalign`; 3
  - PLUSORIGIN — [kernel] the seam's `\+` retraction has no origin test (`\mscount`'s has): with no preload,
    `\def\+{\tabalign}\documentclass{article}\begin{document}\ifdefined\+ D\else U\fi\end{document}` prints U where
    pdflatex prints D. Fix: the same plain-layer origin test as `\mscount`; 1
  - LAZYPOOLREG — [kernel] a lazy pool load resets registers set before it: `\input plaindefs` (`\countdef\mscount=25
    \advance\count25 by 3`) before `\documentclass`, no preload, prints "Defined 0." where pdflatex prints "Defined
    3.": the latex dump's global value record overwrites `\count25` (with the ar5iv preload it is right); 2
  - NODUMPMSCOUNT — [kernel] under `LATEXML_NODUMP=1` the raw base branch never defines plain's `\mscount`:
    `Text. \ifx\mscount\undefined Undefined.\else Defined.\fi \bye` prints Undefined where pdftex prints Defined; 1
  - ISOLATEDARGLOOP (P2, SHARED) — [expansion] a self-recursive macro reading past an isolated argument's end (`A
    \footnote{\nm neff} B` with `\def\nm#1{\ifx#1\empty …\else\expandafter\nm\fi}`) gets an empty argument every round
    and loops to `Fatal:Timeout:Recursion`; Perl 101 Errors + Fatal; pdflatex 1 `!` ("Paragraph ended before \nm was
    complete"), the call dropped (tex.web §395-396). Restart from the local branch `parked/ISOARGLOOP-r1` (4ab85beac9d:
    a repeat is a later call, `Gullet::call_serial`; gates passed, A/B 0 of 207 changed). Its blocker
    (ISOARGLOOP-NESTCALL): a call made from another call's body that reads input before it misses is taken for a repeat,
    `\def\mb#1#2{[#1#2]}` + `A \footnote{x\mb\mb} B` gives main 0 Errors "x[[]]", the branch 1 Error "x["; fix shape: a
    repeat also needs a call that read nothing before its miss. Residual rows in that branch's
    `docs/rows/unreleased/2026-12-20-isoargloop.md` (WRAPPER, LONGCOUNT, FIRSTMISS-EMPTYBODY, TRUEEND-MULTIPARAM);
    reviews `agent_reports/REV_ISOARGLOOP_2026-12-20.md`, probes `agent_reports/parked_ISOARGLOOP_probes.tgz`. Repro
    `expansion-primitives/isolated_argument_end_recursive_macro_red.tex`; witnesses as FMCUTREADER; 3
  - RIGHTFIELDDROP — [digestion] after `\right`'s inserted `}` in a constructor's math argument, the author's `}` ends the
    argument and the binding drops what follows it, where TeX's `}` closes the math field and keeps it:
    `$\overline{\left(a{b\right)c}d}e$` (pdflatex 2 `!`, `d` kept after the bar; main 1 Error, 1 Warning, `d` lost); the same
    with `\mathop{…}`, `\operatorname{…}` and the `{x \right]} y` form (`$\overline{\left[ {x \right]} y}+z$`); for
    the macro `\underbrace{…}_x` TeX likely keeps `y` under the brace (not `\showbox`-checked). The math field closing
    as TeX's is the fix (the foreign-frame deletion is off in math: it widened `\sqrt`/accent scope). Perl not run,
    MODERATE; synthetic (LOOP423C4 reviews r3 r01/r05/r08/r09, r4 v03/v04/v06); 3
  - DEFER — label forms deferred too (DG 2026-11-15): typeset where printed through `defer_print` (stomach.rs:2778, :2828), one rule for every deferred form (index, glossary, bibitem, label); retires #748's `\ensuremath` retry and the 2026-10-02 option A (#418) — post-cutoff, MED, with an A/B (#778, #845 shapes); 3
  - ARAB — \arabic etc. on an undefined counter (DG ruling); 1
  - SVA — SV-A: \csname via \ifincsname; 3
  - INTWCASE — (INTWIDTH #4a, Gemini 2026-11-25, CONFIRMED) `\lccode`/`\uccode`/`\sfcode` keep 16 bits
    (`tex_character.rs:265,273,282` cast `i64 as u16`): `\lowercase{𐐀}` gives `Ш` (U+10400 → U+0400), a non-BMP case map
    is silently rewritten; hold the full code point; 1
  - INTWHOSTILE — (INTWIDTH #4b/#5/#6, hostile-only, CONFIRMED) out-of-range codes and integer edges pass silently where
    TeX errs: `$\mathchar"18041$` dropped with no message (`tex_math.rs:986,1020,1045,1071,1118`, "Bad mathchar" in
    TeX); `\endlinechar` as `i16` wraps 65536+13 → 13 (`mouth.rs:1847`) and `^^` casts via `i16`/`u8`
    (`mouth.rs:1134-1136`); `numeric_ops.rs:170-179,221-230` add/subtract skip TeX's `\maxdimen`/2^31 overflow checks
    (shared with Perl; SIGFPE CONTRADICTED — Rust panics, `divideround` makes d positive). Raise TeX's error and clamp,
    never wrap; 3
  - TABBINGKILL — (TABBINGA reviews; row R: a silent loss, Perl-shared: latex_constructs.pool.ltxml:3575, ours `mod.rs` ~:8730) `\kill`, `\pushtabs`, `\poptabs` are global `\DeclareRobustCommand`s in latex.ltx
    (:16532-16547) that `\tabbing` never rebinds, but `tabbing_bindings` rebinds them, overriding an author's redefinition
    (`\renewcommand\kill{K}` loses "a b K" silently); 30k census: one `\kill` redefinition, none with tabbing; needs a saved kernel
    copy to compare against; RED repro lands with TABBINGA; 1
  - ISSUE1134-PICBODY — [digestion] a `{picture}` directly in a picture's body runs `\everypar` twice (pdflatex once);
    decide the enclosing mode before `begin_mode` (dialect.rs:1719-1735); 1
  - ISSUE1134-VSPACE — [digestion] `\end{picture}` then `\vspace` with no blank line loses the next paragraph's skip;
    images split by `\vspace` inside a `{center}` stay two stacked boxes where TeX keeps one line; 1
  - ISSUE1134-VBOX — [digestion] `\includegraphics{a}\par\hbox{code}\includegraphics{b}` gives one `<p>` holding `code`
    and B; TeX sets two lines (needs a paragraph-start mark, tex.web `new_graf`); 1
  - ENDXREDEF-COPY — [digestion] a raw `\endX` that reaches its float closer through a copy
    (`\let\my@endfloat\end@float`, `\def\endtable{\par Note words.\my@endfloat}`) keeps the built-in end, so "Note
    words." is lost with 0 messages (pdflatex prints it): the closers are matched by name (sect01.rs `raw_float_end`,
    `FLOAT_CLOSERS`), which also raised the token-spelling pin 8 → 9. Fix: match the body's tokens by meaning
    (`x_equals` against the kernel closers), `\let` each match to the built-in end, drop the pin raise and the
    `state.rs` `pub`. No witness; probe `scratch_revENDXREDEF/q9_copy.tex`; 1
  - ENDXREDEF-ENDSTEPS — [digestion] the built-in end the closer is let to bundles TeX's three end steps (close the
    float box, run the end hook, `\endgroup`): code after the closer runs outside the environment's group
    (`\def\endtable{\end@float\def\foo{LEAK}}` gives "LEAK", pdflatex "ORIG"), and an `env/table/end` hook prints after
    the notes where pdflatex prints it before. No census family does either. Probes `scratch_revENDXREDEF/q1_leak.tex`,
    `q8_hook.tex`; 1
  - IFFONTCHARID — [expansion] `\iffontchar` reads its font as one unexpanded token (etex.rs): `\iffontchar\textfont5`A
    Y\fi` typesets "‘A Y", pdflatex "Y"; route via read_font_ident, keeping `\font`'s fontspec file; 1
  - QA47REM — [digestion] `\AtBeginEnvironment{equation}{\begingroup}` + `\AtEndEnvironment{equation}{\endgroup}`:
    `endgroup`'s "Missing $" recovery loops, 101 errors, a Fatal, "After." lost (pdflatex 5, Perl 1; RED
    `macro-state/environment_begin_hook_group_around_a_math_environment_red`); 3
  - LISTCMDOPEN-SAMEEND — [digestion] `\begin{itemize}\item A.\itemize\item B.\end{itemize}\item Gamma.\end{itemize}
    After.`: "Gamma." and "After." share one paragraph and 2 Errors (no "Lonely \item"); pdflatex 3 errors, two
    paragraphs: the erring `\end{itemize}` runs no `\endlist` `\par` here (review probe q01; main kept Gamma as item 2,
    clean); 1
  - LISTCMDOPEN-HOOKOPEN — [digestion] `\AddToHook{env/quote/end}{\begin{center}Cee.}` with a bare `\itemize` open in
    the quote: "Cee." twice (E=1 W=1); pdflatex 2 `!`, "Cee." once; base once. The end constructor reads the hooks-ran
    flag on the innermost environment frame (center's), not Y's (dialect.rs `environment_end_hooks_ran`; probe e07); 1
  - BAFENCEFRAME — [digestion] a fence delimiter that leaves a group open (`\Left{L}{\bgroup}`) keeps the conversion in
    math mode: the rest of the document is lost into one unparsed formula (pdflatex errs twice, then prints it). Fix:
    restore the frame depth in `left_delimiter_glyph` before `end_mode` (TeX's "Missing } inserted"); also
    `\begingroup`; 1
  - TOKCOUNTPERL — [expansion] (a Fatal new since TOKLIMFLOOR) our token count runs ~3× Perl's, and latexml.sty's
    `tokenlimit` is now kept as given, so a limit between the two counts Fatals where Perl converts:
    `\usepackage[tokenlimit=200000]{latexml}`, `Hi.` → ours 1 `Fatal:Timeout:TokenLimit` (~596k tokens), Perl 0; ours
    also restarts the count at the option, Perl does not; 1
  - KERNELPARBOXRESTORE — [kernel] the kernel's `\parbox` and `{minipage}` lack `\@parboxrestore`'s `\let\par\@@par`
    (latex.ltx:16272-16288), and its tabular and array lack `\@array`'s `\def\par{\ifnum\currentgrouptype=6 \else
    \@@par\fi}` (:16577), so a `\par` rebound outside (mathpartir's `\MathparBindings`) keeps its meaning inside
    them; the mathpartir binding stands in (`\lx@mpr@par` is `\@@par` in a paragraph of a box in a rule, and in
    restricted horizontal mode under any vertical box or alignment, where it is nothing — wider than TeX: rows
    MPRPARVBOX, MPRSTACKARRAY; 2604.09165 `\dbox`; repro
    `mathpartir_mathpar_par_restored`). Fix: port the `\let`s into the kernel's boxes and alignments (pool code, dump
    rebuild + A/B); then `\lx@mpr@par` becomes `\mpr@andcr` everywhere, and `\par` in an `{array}` cell of a rule errs
    "Missing $ inserted" as in TeX (ours space). Repro: `{\let\par\relax \parbox{3cm}{a\par b}}` (pdflatex: a and b
    on two lines; ours one paragraph "ab"; `{minipage}` the same); 2
  - OVERPICLINEWIDTH — [engine] an `abs`-mode overpic sized `width=\linewidth` under a class that widens the text
    block with geometry (2406.16860's cambrian.cls, `margin=1in`: 450pt) gets our 345pt `\linewidth`, so its labels,
    placed in points, run past the smaller image (Figure 2's `\put(385,4)`). Not root-caused past the width; 1
  - PICSTRAYTEXT — [engine] text typed in a picture outside any `\put` opens an `ltx:text` that stays open: a later
    `\put(100,30){a}` becomes a nested `ltx:picture` inside it, and the next picture after `\qquad` is nested in it
    too (drawn inside the stray text's `foreignObject`, off its place). Repro
    `graphics-post/picture_stray_text_swallows_later_puts_red.tex` (RED); 2
  - PICBREAKBOXSIZE — [engine] a `\\` inside a `\scalebox` in a label (`\put(…){A \scalebox{0.8}{x\\y}}`) is dropped
    in the HTML ("A xy", as pdflatex), but the scaled box keeps the two-line `height`/`depth` the engine computed, so
    under LaTeXML.css "xy" sits a line below "A". Fix site: `\\` in restricted horizontal mode adds no line to the box's
    size (engine); 0
  - PICSIBLINGSPACE — [core] the space between two font runs of one `\put` (`\put(…){\textbf{(1)} Hashing}`) is dropped
    by the document (Document.pm:747-749 `openText` drops whitespace where the `ltx:g` takes no text), so the joined
    runs read "(1)Hashing" where pdflatex sets "(1) Hashing" (2201.05989 Fig. 3, five labels). A leading space
    (`\put(8,-3){ \small …}`) is TeX-visible too (it shifts the label). Fix shape: keep a space in a picture group as a
    font run (`<ltx:text> </ltx:text>`); golden churn. Perl-origin; 2
  - MINTEDUNDATEDCOPY — [kernel] a paper's `minted.sty` copy that provides no date reads as `\fmtversion` (a binding's
    `\ver@`, `mark_version`), so the dispatch binds minted 3, where LaTeX's empty `\ver@minted.sty` reads as oldest
    (minted 2). 0 census papers; 1
  - NOTMATHALPHANAME — [kernel] a text font switch in math warns naming the family's default, not the command:
    `$a \ttfamily b$` gives `Warning:unexpected:\ttdefault Command "\\ttdefault" invalid in math mode`, pdflatex
    "LaTeX Error: Command \ttfamily invalid in math mode" (latex.ltx `\not@math@alphabet`). Now reached by a
    `\mintinline` in math (2105.01632, 2 Warnings; pdflatex 2 Errors). Pre-existing (MAIN1362 alike); 1
  - RAWTITLEWIDTH — [kernel] a raw class's own `\@maketitle` remainder set in the body reads the two-column
    column, not the text width `\twocolumn[\@maketitle]` sets: 2005.05288 (osajnl, geometry) two `\rule{\linewidth}`
    and a copyright `\parbox{\linewidth}` in `adjustwidth{24pt}{24pt}`, pdflatex 476.3pt, MAIN1394 297.0pt, now
    202.1pt; `set_title_block_width` (place.rs:580) covers the frontmatter flush only; decorative content; 1
  - CONDMAT0306456 — [kernel] cond-mat/0306456 (revtex3): figures sized `1.2\linewidth` inside `{multicols}` went
    550px → 267px with the multicol column; not checked against the PDF; 1
  - MULTICOLTEXT — [kernel] paragraphs of text in a `{multicols}` in a float are set one a row at the float's line,
    where multicol flows them over its columns (two short paragraphs side by side in pdflatex), as is one paragraph of
    `\\` lines that multicol balances over the columns (2007.00596 S5.F6: PCA beside SCA in the PDF, stacked here); repro
    captions-floats/multicols_of_one_panel_in_a_float_ends_no_row F2, F4; 1
  - MULTICOLNESTOVER — [kernel] a `{multicols}{2}` whose two panels fit, around a nested `{multicols}{2}` of three
    panels: the inner start marker is skipped (the outer fits) but the inner's `\par`s still break rows: rows
    `[A B] / C / D`, where pdflatex sets `A | B D / C` and base one panel a row (reading order kept). Fix:
    `columns_hold_their_panels` returns false for an outer one holding an inner one that does not fit
    (REV_MULTICOLGEOM_r3 S1, probe q2.tex F2); synthetic; 1
  - MULTICOLLINES — [kernel] several panels a line over the columns: four `0.45\linewidth` panels in
    `{multicols}{2}` are one row in pdflatex (multicol fills by lines), two rows here (base the same); synthetic; 1
  - PICSTROKEPT — [engine] a picture line's `stroke-width` is the engine's `\@wholewidth` in pt as a bare number
    (`0.4`, Perl `picProperties` ptValue, latex_constructs.pool.ltxml:4932), read in the drawing's 100-dpi pixels: 0.38
    px where TeX's 0.4pt is 0.53 px at 96 dpi (0.40 before PICSVG; Perl draws 0.4 user units, also too thin). svg.rs
    cannot convert it: axodraw and xy write their bare `stroke-width` in px, sect13, tpic and makecell in pt, diagbox
    its key's text (`0.4` by default). Fix site: the pt writers write px (or a `pt` svg.rs converts), with goldens; 0
  - PREAMBLEREG — [kernel] the preamble's line registers: `\columnwidth` 345pt, `\linewidth` 433.62pt, `\hsize`
    469.755pt where pdflatex has 0pt/0pt/0pt until `\begin{document}` (article; IEEEtran alike); pre-existing; 1
  - TEXTCIRCLED — [digestion] (issue 1137; DG 2026-12-02: deferred, unclear without more discussion) `\textcircled` with
    markup or more than one character: ours turns `\textcircled{\textbf{a}}` into ⓐ and drops its bold or colour without
    a word (`sect13.rs:1369-1396` builds a plain box), and `\textcircled{$\mathbb{R}$}` or `{ab}` print their source
    plus U+20DD, as Perl does (KPE #361); pdflatex draws the content inside one ring. Options: the ring around the
    digested content (`<ltx:text framed="circle">` and a CSS rule), or a single-character fix with a counted Warning; 3
  - DEPOSITFIELDSHAPE — [kernel] the title-page deposit and replay empty a kernel field to `\@empty`, erasing the
    class setter's own shape: ismir.sty:353 `\def\title#1{\gdef\@title{{#1}}}` and :155 `\uppercase\@title` meet `\par`,
    "Expected opening '{'", and the deposit is dropped (Info "deposit dropped 1 error"; no content lost in ismir).
    Fix plan: `note_replay_records` records a kernel field's empty shape (`{Alpha Title}` → `{}`) and
    `\lx@replay@records` assigns it where the part is not found (sect05.rs:1357-1416); guard RC r4 shape, 0 E, no Info.
    Witnesses 2110.09127, 2205.05448; ~700 ismir clones; 1
  - XYFOOTBOX — [kernel] a `\footnote` inside a box measures as the line width: `\setbox0\hbox{a\footnote{bbb}}`
    gives 345pt (Perl 350pt, the same wrong width), TeX 9.49pt; `note_size_in_line` (latex_constructs/mod.rs:466) is
    likely overridden by a width that `inline_internal_vertical` sets (unverified). In an `\xymatrix` entry it overflows
    xy's ×100 step: 2301.08335 (W@max 529.5pt, TeX 119.7pt), 2009.12041; 2
  - CTRLSPACESKIP — [kernel] `\ ` ignores a nonzero `\spaceskip` in text and math, where TeX's `append_normal_space`
    uses it (tex.web §1041): `\spaceskip=5pt $a\ b$` 12.91pt, pdflatex 14.58pt; same in text mode. Synthetic; 1
  - FONTSPACE — [kernel] `\ ` measures a space the text font lacks or scales otherwise: `{\scshape $a\ b$}` 3.33pt,
    pdflatex 3.78pt (cmcsc10); `{\Huge $a\ b$}` 9.93pt, pdflatex 7.51pt; an OML text font 3.33pt, pdflatex 0pt
    (cmmi has no interword space). Synthetic; 2
  - UNMAPPEDENCWARN — [kernel] text set in an encoding with no font map is read as OT1, told only by
    `Info:missing_font_encoding` (`decoding_encoding`, tex_fonts.rs), so a wrong glyph is uncounted. One Warning per
    unmapped encoding that sets text, `U` excepted, and not a second one where its family already warns
    (`nfss_selected_font`, sect13.rs). Reach: chess LSB/LSF/LSI 588/120/37 papers, IL2 92, mTT 61, LO1 41, LS1 32; 2
  - TEXTCMDREDEF — [kernel] `\DeclareTextCommand` leaves a class's `\def\d`, `\def\c` or `\def\b` in place where
    latex.ltx:9848 redefines it (`text_command_may_define`, sect08.rs; `\DeclareTextAccent` does redefine): after
    `\def\d#1{D#1}\def\c#1{C#1}` and `[T5]{fontenc}`, `\d a \c c` prints `ạ ç` in pdflatex, `Da Cc` here; T2A alike.
    So does the kernel's own accent (TEXTCMDACCENT): `\DeclareTextCommand{\=}{T1}[1]{<#1>}` prints `ā` for `<a>`, and
    `bia\l o\=czerwony` under `[MeX]{polski}` `białoc̄zerwony` for `biało-czerwony` (0907.3132 loads polski, not run); 2
  - LSTCAP — [expansion] a loop cap's false positive on a listing (2305.15486); 1
  - MATCHLEADS — [expansion] 2604.13452 `\DeclareMathOperator*{\\argmax}`, 1408.1718 two-argument `\bibliographystyle`; 1
  - IMG-CVPRSUPP — [engine] after CVPR's `\maketitlesupplementary` an image of `width=\textwidth` states 2.095 of its line,
    so its figure grows from 660 to 1168 px where about 569 is right: 2310.16074 Fig. 8; 2
  - VSPACEINPAR — [kernel] `\vspace` inside a paragraph is a `\vadjust` (latex.ltx:9361-9370); ours and Perl's ends the
    paragraph, so "One \vspace{1cm} two" is two paragraphs, and `\let\par\smallskip` never ends (1005.0600, 1101.2803).
    Touches every `\vspace`: needs its own comparison run; `\bigskip\hrule` must hold (`sect12.rs:426-436`); 3
  - BARETHEOREM — [kernel] a theorem used as a command and never ended nests the next one inside it (2505.08321); 2
  - MAKEUPPERSIZE — [expansion] `\MakeUppercase{\small x}` with a size command built on `\@setfontsize` runs to the
    pushback limit; TL 2025's pdflatex loops too, older kernels do not; 2
  - LABELBEFORECAP — [kernel] a `\label` before its `\caption` prints the previous number in TeX; ours names the figure's own
    (2503.05842 and six more): kept, needs a ruling as an exception; 1
  - RESIZEBOXPANELS — [digestion] four subfigures inside a `\resizebox` lose their grid and 44 images stack in one column;
    side finding of ar5iv issue 493 (1705.07115 Appendices C-D); 2
  - ISSUE1134-DECLFLUSH — [digestion] (issue 1134; DG 2026-12-04 "narrow + row") group the lines of a
    `\raggedright`/`\raggedleft` declaration in the XML as the environments' lines are, so several boxes on one declared
    line in a minipage, `\parbox` or `p{}` cell stay one line (LaTeXML.css stacks them; TeX one line); RED probes in
    `scratch_revISSUE1134css/`; 2
  - PICLINEPAR — [kernel] adjacent pictures join one line (OD #1323) only in an `ltx:p` or a float's body, since in an
    `ltx:para` (`{center}`, `{quote}`), a minipage's `ltx:block` or a `\parbox`'s `ltx:inline-block` a `\par` between
    them leaves no mark (Perl's XML the same) and TeX sets them on two lines (`\begin{center}\PA` blank line
    `\PB\end{center}`; repro `graphics-post/picture_line_par_scope`). An overlay there still draws its drawing over the
    text above: 1712.02271 figure2 (five overlays in minipages), 1011.3705 (17, each in a `\resizebox`/`\scalebox`'s
    `ltx:inline-block`), hep-th0604065 figures 1, 3, 4, 8-10 (the same). Options: (a) the core records a `\par` that
    ends a paragraph of only inline pictures in such a container as a marked `ltx:break`, as `arrange_panels` does (an
    OD; the join then extends to those parents); (b) join in an LR box's `ltx:inline-block` too, where TeX's `\par` does
    nothing (tex.web §1096 `end_graf` acts in `hmode` only), told from a `\parbox`'s by more than its element name.
    Census, also: pictures opening a paragraph land in its `ltx:para` before its `ltx:p` (`\PZ\PA{} middle \PY\PB`:
    `<para><picture Z/><picture A/><p>middle Y B</p></para>`), so an overlay opening running text is drawn on a line
    above it. Not joined either, and like base: `\break` or `\penalty-10000` between two pictures leaves no mark (in an
    `ltx:p` they join, inline and uncentred as base; in a figure `arrange_panels` makes them one 2-column row), and
    pictures in a `tabular` cell (out of scope); also inside a float the core drops the space TeX puts between two
    pictures (`\PZ{} \PA` sets Z flush with A, TeX 3.3pt left) and `arrange_panels` splits `\PA\ \PB` / `\PA{} \PB` into
    panels where TeX keeps one line; 3
  - ENDENVBOX — [kernel] TeX inserts the missing `}` when an environment ends inside an open box; ours leaves the box open and
    the sections after it are lost, with one Error (1811.10950; 11 of 41 sampled papers with that Error have fewer sections
    than their source); Perl alike; HARD; 3
  - EDEFXARROW — [engine] `\newcommand\m{$x\xrightarrow{a}y$}\edef\z{\m}` ends in Fatal PushbackLimit; pdflatex errs too (101
    errors) but ends; synthetic; the limit stays; 1
  - BMTABBINGDISPLAY — [engine] `$\bm{x$ $$ {y} $$ $z}$` on a `tabbing` line or in a one-line caption gives a display; TeX sets y
    as text; synthetic; 1
  - CKPTLIST — [kernel] `\cl@@ckpt` lists only `page` where LaTeX lists every counter (asl.cls's `\savecounters@`, 0705.0395); the first
    value must be set before the first counter; 2
  - ENVHALFLOCK — [kernel] the lock refuses `\def\eqnarray` but lets `\let\endeqnarray` pass, so half a redefinition stands (1905.10562:
    26 Errors; 1 of 1,087 papers); 2
  - ENDBODY — [kernel] an `\end` replaced by LaTeX's own body: ours shares neither the group nor `\@currenvir` with `\begin` (math0002042: 41
    Errors); 2
  - CHAPTERLOCK — [kernel] 2607.15091's own `\chapter` resets `\thechapter`; our lock on `\chapter` keeps it out, and about 140 references
    print I for 2 (belongs to AUTHORLOCK's ruling); 1
  - CAPTIONLABELDEPTH — [kernel] a minipage that ends in `\caption{…}\label{…}` states the caption line's depth (1.9pt)
    where TeX's is 0pt: the `\label` keeps `\endminipage`'s `\unskip` from the caption's last skip; 1
  - SMASHSIZE — [kernel] a `\smash` keeps its content's size for TeX's own readers (`\ht`, row heights): `\smash{\tikz…}`
    states 14.4+14.4pt where TeX has 0+0; Perl the same. amsmath's `\smash[b]{x}` also measures its `b`: 10.6pt wide for
    5.3. A picture's `\makebox` places it as TeX does, but not inside a `\scalebox`, `\fbox` or minipage.
    Zero it only with its readers sorted: `convert_foreign` hangs a picture's formula by that size; 2
  - LABELFRAC — [engine] a fraction in a label that stands in a script or inline fraction is 7pt, TeX 5pt:
    `a_{\overset{\frac{p}{q}}{B}}`. A direct child of an accent inherits its size, so its `scriptlevel` must not shrink `drawn`
    (`sizes.rs` `Place::child`, `Place::inside`); right before MATHSIZE; no use in 7,765 papers with label commands; 1
  - INNERSTYLE — [engine] a style the XML does not record: inline `\cfrac{1}{1+x}` is drawn at 7pt, TeX 10pt (`\displaystyle`, amsmath.sty
    `\cfrac`), `\sqrt[\scriptstyle 3]{x}`'s index at 5pt, TeX 7pt, `x_{\underbrace{a+b}_c}`'s a, b at 7pt, TeX 10pt; 2
  - TITLECASE — [expansion] `\text_titlecase:n {élan~vital}` prints "ÉLan" on the 2023 formats, "élaN" on 2022, where pdflatex
    prints "Élan" (`\MakeTitlecase` is right on every year): our l3text overrides (`latex_constructs_rust_only.rs`, the
    block under `\__text_codepoint_process:nN`) name the 2025 internals. Fix: an override per layout, or the old
    internals' own. No paper of the census reaches it; 3
  - ENDCLEARPAGE — [digestion] a `\clearpage` in `\AtEndDocument` with nothing after it leaves a `<pagination>` where TeX
    ships no page: every pgf document on TeX Live 2022 (pgfutil-latex.def:93), and on every year memoir (memoir.cls:12038),
    frontiersFPHY.cls and compositio.cls papers. Minimal: `\AtEndDocument{\clearpage}` after text `a`. Fix, ready in
    agent_reports/OLDTLKERNEL_item10_ENDCLEARPAGE.patch: `\lx@newpage@mark` notes that the hooks run, and
    `\lx@finalize@document` drops such a mark while it is the document's last leaf (`\AtEndDocument{\clearpage\section*{Last}}`
    keeps it). It moves four expectations that pin a trailing page break: `perfect_kernel_batch56`'s
    `changepage_under_memoir_keeps_memoirs` and `changetext_under_memoir_halves_the_two_column_line`,
    `perfect_kernel_batch72b::a_second_documentclass_keeps_the_first_class_chapters` and
    `perfect_kernel_batchregfixj::enddocument_hook_scans_the_kernel_tail`. Markup only, no
    word: 5 of 103 papers of OLDTLKERNEL's sample; 1
  - RENEWQUOTE — [kernel] `\renewenvironment{quote}{QOPEN }{ QCLOSE}` (also quotation, verse, `\RenewDocumentEnvironment`) keeps our
    environment and drops the author's added words silently; layout only in the papers found (2305.05654, 1410.2022, 2509.07669).
    LOOPENG's rule for environments is the one it needs; 2
  - METRICSLOT — [engine] the width of a character is looked up by its Unicode value, not by its slot in the font TeX uses; after
    GLYPHWIDTH; 3
  - MATRIXMEASURE — [engine] a node or box around `cases` measures 5.3pt wide for TeX's 24.5, around `pmatrix` 10.5 for 35.2; 2
  - DOTSACCENTSIZE — [engine] `\ldots`, `\cdots`, `\vdots`, `\textbullet` all measure 7.0+2.0pt (TeX 1.06+0, 4.44+0, 15.06+0, 4.37+0) (1709.00744,
    math-ph0403035, 1212.2608, 1912.00500); 1
  - SUBSTACKSIZE — [engine] `\substack` and `smallmatrix` are 7pt at every text size (`base_xmath.rs` 0.7 × the default size): TeX
    5pt in `\scriptsize`, 6pt in `\footnotesize`, 8pt in `\large`, 10pt in `\Large`; 3 of 2,451 papers; 1
  - SMALLFLOOR — [engine] third-level and label scripts in 7-8pt text are 3.3-4pt, TeX 5pt (1909.01257, 1910.07936); 1
  - PREAMBLECAPTION — [kernel] a document's `\renewcommand\@makecaption` in the preamble is ignored, silently; 1
  - NOTEATPARSTART — [digestion] a paragraph that starts with a `\footnote` has its note in front of it, on a line of its own:
    `\footnote{Start.} Text.` in article. `\lx@begin@line` (sect03.rs) before `\lx@note` cures it, as it does for
    `\@footnotemark\@footnotetext`; not taken in TUFTE2, as it changes every such paper; 2
  - NOTEBOXWIDTH — [digestion] a `\footnote` after text, or `\@footnotemark\@footnotetext` anywhere, in a `p{…}` cell or a
    `\vbox{\hsize=3cm …}` measures the box at the text width (357pt where TeX has 97.4); a `\resizebox` then scales it wrong; 1
  - CAPCOLORSPLIT — [digestion] a coloured box the Home route empties:
    `\colorbox{yellow}{\begin{minipage}{5cm}\caption{Cap.}\label{t1}\begin{tabular}{c}cell\end{tabular}\par
    \noindent Note text.\end{minipage}}` in a table (pdflatex 0 `!`, one yellow 5 cm rectangle) gives on CAPINBLOCK
    0 Errors and the colour split per moved element — a full-width yellow caption, a yellow table over its cell only, a
    yellow note, unpainted gaps, an empty first panel — and the List of Tables entry painted too (`backgroundcolor` on
    the toccaption; LaTeXML.css:936-938, :998); MAINDEC09d keeps Perl's verdict (3 Errors, one painted minipage). A
    regression for the `\noindent` shape (the twin without it does the same on MAINDEC09d); adjustbox `bgcolor=` alike.
    The decline's paint test reads `backgroundcolor` on the elements up the climb, but `\colorbox`'s colour is merged
    from the font after the decision. Fix: decline also when the box's material carries a background colour (read from
    the box's font), or carry one colour region to the float; 3
  - CYCLEPERSISTREST — (CYCLEPERSIST 2026-11-27: the stomach's box-cycle Fatal comes only after a hold — 50,000 boxes for an
    exact repeat, 2,000,000 tokens when only register values move; OD #538; witnesses 0805.0686, 0808.1477, 1812.11491, math0609583,
    2210.07754) four leftovers, no paper known (its papers are NULLPAR, v0.8.1):
    - (b) a loop that stays in the gullet and moves a counter (`\loop\advance\n1 \ifnum\n>0 \repeat`) still runs to the deadline: the
      same hold could apply to the gullet's guard.
    - (c) finite repeated data longer than 50k boxes past the 50k activation point still reads as a loop
      (`perfect_kernel_batch108b`'s fixture was doubled to 32,768 words to keep its path covered);
    - (d) a finite EXACT repeat with a window of 11–32 boxes past ~100k boxes (a 12-box row
      expanded 9,000 times, no counter) converts on 0.8.0 but ends in the cycle Fatal on int (CYCLEWIN's window 32) and after
      CYCLEPERSIST — kept as a recorded bound unless a real paper shows it (round 1's control population);
    - (e) a counter-moving runaway with a window over 10 boxes is not caught (round 1 limits the moving class to ≤ 10 so a
      finite counter loop never Fatals where 0.8.0 converts it); it runs to the box cap or the deadline, as in 0.8.0; 2
  - CLASSNAMES — [kernel] a raw class's own `\newcommand` of `\labelitemi`, `\descriptionlabel`, `\figurename`, `\tablename` or
    `\abstractname` is ignored, as `\labelenumi` was: the kernel defines them, LaTeX leaves them to the class (synthetic: pdflatex
    "Pic 1", ours "Figure 1"). The stand-in origin of `sect06.rs` is the mechanism; `\labelitemi{$\m@th\bullet$}` would turn the
    bullet into math in many papers, so it needs a ruling; 2
  - AUXASKED — [engine] a preamble that places its floats only if `\r@<label>` is defined (2611.41502's `\@ifundefined{r@fig:pull}`, a second-run
    test) loses 8 captioned floats and a table without a caption, since we read no `.aux`; pdflatex loses them in its first run too; 2
  - AFTERPAGECHAP — [approximation] in a book class a chapter turns one page of what waits in `\afterpage`, in the PDF often two (`openright`): a
    figure held for page 9 is 3.1 in chapter 3, 1.1 in the PDF; 1
  - MINIPAGEINNER — [engine] `\ifinner` is false in a `minipage` (true in `\parbox`), so a heading there turns a page of `\afterpage`; 1
  - WARNFLOOD — [engine] a Warning has no limit, where TeX stops at 100 errors and ours at 500 equal Errors in a row:
    `\loop\d=x pt \advance\n1 \ifnum\n<3000 \repeat` writes 3,000 "Missing number" Warnings ("Illegal unit" is one too); a
    forest style that appends to itself wrote 805,978 (165 MB of log) before its Fatal; 2
  - AMSBINDINGNUMBERS — [expansion] a symbol the amssymb binding defines has no number: `\usepackage{amssymb}\number\square` is 0 + Warning
    (pdflatex 1027), and `\edef\square{\mathchar\number\square\noexpand\!}` still loops into Fatal:Timeout:Recursion; no paper found; 3
  - ITEMTHELABEL — [kernel] `\item[\labelenumi]`, `\item[\theenumi]` or `\item[\@itemlabel]` in a plain `enumerate` prints "." where
    pdflatex prints "1.": `ref_step_item_counter` empties `\the<counter>` as Perl does (`binding/counter/dialect.rs`); 1
  - GERMANTODAY — [locale] `\usepackage[germanb]{babel}` prints `\today` in English; 1
  - CJKGBBYTES — [unicode] `{CJK}{GB}`, `{GBK}` and `{Bg5}` with real bytes print Latin-1 letters and say nothing
    (1607.00157, 1002.2039, 1607.07940, 1509.06686: Chinese names): the two-byte readers need a table of the encoding, which
    no crate here has. Minimal: `\begin{CJK*}{GB}{gbsn}^^d6^^d0^^ce^^c4\end{CJK*}` is 中文; pinned as is by
    `wrongfix_cjk_gb_name_bytes_are_no_mark` (`H. Chen (³»¶)`); Perl gives `Error:undefined:{CJK*}`; `lexer.rs:317`; #1086
    fixed the mark read and the lost ")" (the guard's comment says CJKGB); 2
  - CAPTWO — [kernel] two main captions in one float: both labels name the last number (KNOWN_PERL_ERRORS #396; 1906.05996,
    1910.02034, 2501.14271, 2406.07546, 2407.03746). A caption would need to make a panel of its own; 2
  - INLINEPANEL — [digestion] a captioned minipage after ink or `\ ` on its line is an inline box, so its caption is
    hoisted out and its label names the float: `x \begin{minipage}…\subcaption{A}\label{a}` prints "1" for "1a"; 2
  - BIBENVWRAP — [kernel] `\RenewDocumentEnvironment{thebibliography}` over the kernel's saved pair, in a group of its own
    (`{adjustwidth}`): "`\begin{adjustwidth}` ended by `\end{thebibliography}`" (2610.38972, its last Error); 1
  - NULLPARREST — [engine] left of NULLPAR, no paper: a paragraph whose indent box was taken back still gives a line;
    `{\noindent}\par` and `\noindent\hfill\par` leave a box for `\lastbox`; `\prevgraf` after a display says 1 for 4;
    1
  - FLUSHINCENTERING — [engine] a `{flushleft}` or `{flushright}` inside a float's `\centering` is centred, TeX sets
    it at its side: the notes under a table (63 of 35,942 papers: 1109.0388); inside `{center}` it is right
    (`ALIGNING_CAPTURE`); 2
  - CENTERTHENRAGGED — [engine] in a float's minipage, `\centering A\par{\raggedright B\par}C` loses the centring of A
    and C; 1
  - LABELHOLDER — [kernel] a step inside one of our constructors names its holder by its event, not by the element that
    is open; after LABELANCHOR; 2
  - LABELCURRENT — [kernel] an author-set `\@currentlabel`, and a `\label` in an unnumbered holder
    (`\section*{Ack}\label`): TeX prints the text in force; after LABELANCHOR; 1
  - HOOKORIGIN — [engine] a document's `\AtBeginDocument{\renewcommand{\text}…}` is refused as a style's hook code is; pdflatex runs it.
    Record who added each hook's code; 1
  - NODEPARTABLE — [kernel] a second paragraph that holds a table, in a node or a tcolorbox, is measured about five times too high and
    notes no leading (`text width` node of two paragraphs, the second a `tabular`: 206 px); 2
  - PICSPACE — [kernel] a space between a font run or formula and the next piece of a `\put` is lost, the group holding no bare text
    (`\put(0,0){\textbf{a} $x$}` reads "ax"; 2209.01771 Fig. 4); a piece after a `\circle` or `\line` in one `\put` stands at its origin; 1
  - AMSLASTROW — [kernel] the row after a last `\\` of `aligned`, `gathered` or `cases` is measured, its row strut on it, where TeX starts
    none (`$\begin{aligned}a&=b\\ \end{aligned}$`: pdflatex 8.5+3.5pt, ours 16+11pt; `array`, `matrix` right), so a node around it is
    a row too tall (ar5iv issue 465, 2003.02320 Fig. 4 "company = LATAM"); 1
  - PICTUREBASE — [kernel] faults of `{picture}` labels and boxed lines that main has too: `\linebreak` and `\break` end no measured line
    (`\parbox{100pt}{one\linebreak two}` 6.2pt, TeX 16.3pt; Perl alike); a `\parbox` in a `\put` is drawn at line-height 1 under
    ar5iv.css (`\put(100,50){\parbox{80pt}{words … that wrap}}` in an 11pt paper: 14.6 px pitch, TeX 18); `\leavevmode` alone on a line under
    `\raggedright` is no line (`one\\\leavevmode\\two` 16.3pt, TeX 28.3pt); `one\\\vspace{5pt}\\two` 21.3pt, TeX 33.3pt; a paragraph of `~` alone in a node is no line
    (`\node[text width=3cm,align=center]{one\\~\\two}` 23pt, TeX 35pt; `one\par~\par two` alike; its width cannot tell it, for the empty
    paragraph that opens a node has one too), nor is a `~` line printed under `\centering`; `\shortstack`
    is not centred and 15.6pt from line to line (TeX 11.3pt); `\savebox\b(60,20)[r]{…}` loses its position; `\oval(…)[t]` is drawn whole; a
    rotated `\makebox(0,0)` stands too far right (1302.2132 Fig. 3); `\rput` labels are left-aligned;a display in a box is measured without its
    text around it (`\parbox{100pt}{\[x\]\\ y}` 18.2pt, TeX 57.9pt); `{flushleft}` in a `\parbox` loses 20pt; 3
  - MARKERLEADING — [kernel] the marker of an item whose lines have two leadings (`\item third {\footnotesize\par …}` in a double-spaced
    box) stands 3-6 px too high: it takes the shared leading, not its first line's; 1
  - EDEFKEEPSUNDEF — [expansion] `\edef\z{[\foo]}\newcommand\foo{F}\z` prints `[F]`, where pdflatex prints `[]`: TeX's `\edef` discards the undefined name (tex.web §370), ours keeps it for its mark. Synthetic (review probes g01, f02); 1
  - ADDTOUNDEF — [expansion] `\lst\g@addto@macro\lst{L}\lst` loses "L", which pdflatex prints; Perl alike. Synthetic (review probe a05); 1
  - UNLESSNOTIF — [expansion] `\unless` before an undefined name that its input never closes (`\unless\ifzz` with no `\fi`, `\unless\undefinedname … \fi`) skips the text up to the next `\fi` or the end of the file; pdflatex says "You can't use \unless before …" and keeps it. As before this fix. Synthetic (review probes a02, a03); 1
  - VMRESERVE — [engine] mimalloc reserves address space in steps of 1 to 2 GB that depend on the threads' timing: 2.3 to
    6.2 GB for the same 520 MB in use (0907.1044), so a run under `ulimit -v` can end in a false `Fatal:oom`. Set the
    arena reserve when the program starts; `MIMALLOC_ARENA_RESERVE=262144` keeps it at 3.2 to 3.7 GB; 1
  - ANCHORRESIDUE — [kernel] own steps still without their number: in a proof's title or a theorem's note
    (`\begin{proof}[Proof of \refstepcounter{r}\ther\label{a}]`), a second hand-made caption in one float, item text after a
    step in the item's brackets, a second step in a picture outside its text, a TikZ node of plain words;
    `\noalign{\label{b}}` makes an empty table row; an empty picture with a label states a text size; 2
  - LABELLASTSTEP — [kernel] a label where no element took the last step gets no or another number than TeX's
    `\@currentlabel`: after `\section*` in a numbered document, after `\item[…]` in a description, after the
    bibliography (empty; TeX the last step's), before `\caption` (ours the figure's, TeX the section's); a step inside
    `\savebox`, or in a `\caption` with a short form, puts later numbers off; 2
  - RULEBOX — [digestion] a glyph or frame drawn from `\vbox{\hrule\hbox{\vrule…\vrule}\hrule}` loses its skips and struts in
    HTML: the d'Alembertian square renders as stray dashes, a hand-built `\QED` box shows its rules a line away; ar5iv
    issues 207 (gr-qc/0412095), 316 (math/0504396); also amsthm.sty:422\'s `\openbox`
    (`\hbox to W{\hfil\vrule\vbox to H{\hrule width w\vfil\hrule}\vrule\hfil}`): the running-height `\vrule`s become dots
    and the `\vbox to` height is lost; 2
  - TOKENPARAMBRACE — a DefMacro's `Token` parameter takes a `}` silently where TeX's undelimited parameter raises the
    §395 error and puts the brace back (`latexml_engine/src/base_parameter_types.rs:647-665`); with a later parameter one
    brace and the surrounding group are lost.
    Perl's `Token` reads the same way, so a design question, not a port fault. Minimal input:
    `\edef\b{B\unexpanded\expandafter{\X}}\def\after{ok}` with `DefMacro!("\\X Token {}", …)`
    (red before HYPERNORM); needs an audit of the DefMacros with a
    `Token` parameter that rely on taking `}`; weight M; 3
  - MATHFIELDSTART — [kernel] a math field that cannot start (tex.web §1151-1153, §403: TeX says `Missing { inserted`
    and takes the rest of the formula as the field). `MathField` (`tex_math.rs`) and `digest_live_argument`
    (`base_parameter_types.rs`) take one token, or invoke it alone in a bounded frame: an empty bar or operator, silently,
    or an Error and the text after the formula lost. Wanted: an Error where TeX errs, content kept. Probes (study
    RC_OVLMACRO): p10 `\mathop\ymwirk` (E=3, tail lost), p16 `\mathord\ymwirk`, p19 `\mathrel\ymwirk`, p24
    `\widehat\ymwirk` (E=2, tail lost), p20 without amsmath `\overline\ygrp` (`\begingroup\bf S\endgroup`: E=1, tail
    lost), q2 `\mathop\X_n` with `\X` = `\rm lim` (`\mathop{\rm}lim_{n}`), and the no-amsmath `\overline\macro` shapes
    pinned in `math-parse/overline_of_an_unbraced_macro_without_amsmath.tex` (`\overline{}S_{Y,}`, `\overline{T}_{Y}`,
    pdflatex 4 `!`)
    (math-ph0109030's shape without amsmath); witness 1806.00468 (2 TeX errors become a Fatal since #1593;
    `RC_FULLRUN_CASCADE` E); 1
  - NOEXPANDSTICKY — [kernel] the `\noexpand` mark lasts one read in TeX (tex.web §358) and survives with us through a
    delimited argument and the peeks of `\futurelet`, `\@ifnextchar`, `\@ifstar`: `\def\foo{FOO}\long\def\upto#1\stop{#1}`
    then `\expandafter\upto\noexpand\foo x\stop` prints `FOOx` in pdflatex and `x` in ours (the word is lost; before
    this batch too). Since OD #1603 the `\par` form loses its paragraph end. Cure: strip the mark where the token is
    stored or put back, as `unread_scanned` does for number scans; 2
  - STOPINNERMODE — [engine] `\@@end` (`sect13.rs` `end_the_job`) tells a vertical box by the frame's `INNER_BOX` sign, which a
    `{minipage}` and a float do not carry (`stomach.rs` `begin_mode_opt` frameless modes): a `\stop` there still ends the job
    silently where TeX refuses it and goes on; in an `l` cell, an `\hbox` in a `\vbox` and a formula in a footnote it raises
    TeX's Error and then ends the job, where TeX inserts the `}` or `$` and re-reads `\end` in the enclosing mode (`\footnote{B
    $x+\stop y$ two.} Gamma`: pdflatex keeps every word); plain TeX's `\end` (`tex_job.rs` `\lx@end@document`) ends in any
    mode; repro `expansion-primitives/stop_in_a_table_cell_or_a_minipage_still_ends_the_job.tex`; 1
  - CAPTIONSTOPTWICE — [engine] a refused `\end` inside `\caption` is reported once per digestion of the caption (2 Errors);
    LONG_TAIL weight; 0
  - CTORARGBRACE2 — stage 2 of the unmatched-`}` rule, shapes that still read past the `}` TeX stops at: (a) key-value
    optional arguments (`OptionalKeyVals`, which does not pass through `read_optional_delimited`): `{\rotatebox[a} b]{0}{c}`,
    `{\lstinline[a} b]|c|`, enumitem's `{\begin{enumerate}[a} b]` give 0 Errors and a Warning for an unknown key
    (repro `parameter-conditional/optional_keyvals_end_at_an_unmatched_brace`, RED), and `OptionalBalanced`, which has a
    reader of its own; (b) `Until:`/`XUntil` arguments of constructors; (c) an undelimited argument meeting `}`
    (`$\frac{a}}$`); (d) a `[` still open where an argument already grabbed ends (`\footnote{a \makebox[b}`): TeX 1 Error,
    ours a Warning and `b` printed. `Optional`, `OptionalPosition`, `OptionalAngled`, `OptionalSemiverbatim`,
    `OptionalUndigested` and `OptionalInScriptStyle` are done; weight S; 1
  - OPTPARRULE — a blank line inside an optional argument: pdflatex ends a non-`\long` reader there ("Paragraph ended
    before \@item was complete": `\item[a⏎⏎b]`, `\caption[a⏎⏎b]{c}`, `\usepackage[a4paper,⏎⏎margin=1in]{geometry}`); ours
    keeps the text with 0 Errors (OD #1607). Awaits a ruling: the abandoned call can be a package load or a heading; weight S; 1
  - PEEKEOF — `\item` or `\\` as the last token of a file read by the primitive (`\let\priminput\@@input`,
    `\priminput file [LABEL] text`): TeX's `\futurelet` peek sees the parent file's `[` and takes the label; ours stops at
    the file's end and prints `[LABEL]` as text (0 Errors). LaTeX's `\input{file}` is right: its file hooks follow the file;
    weight XS; 1
  - ABANDONEMPTY — a constructor abandoned by its optional argument whose begin code had run (`\makebox`, `\footnote`,
    `\bibitem`, an environment's `\begin`) is completed with empty arguments: an empty box, a footnote mark or an empty
    bibliography item stands where pdflatex prints nothing (after an abandoned `\hvFloat[` an empty numbered caption);
    `\rule` and `{minipage}` add a "Missing number" Warning; weight XS; 1
  - USEPKGBODY — `{\usepackage[a} b]{c}` after `\begin{document}`: pdflatex gives 1 error and prints "[a b]c"; ours 3
    Errors and `[a` lost, because the body front of `\usepackage` still reads its arguments (before the batch: 1 Error,
    none of it printed, a group left open); weight XS; 1
  - BOXDEPTHGLUE — [digestion] glue or a kern after the last box of a vertical list moves that box's depth into the
    height (VBOXGLUEDEPTH): the `listed_skip` fix (`font.rs`) again, together with `\end{minipage}` removing one
    closing skip (latex.ltx:16329-16331; a closing `\vspace` and `\kern` kept); guards = the table of `REV_GNF2`; 3
  - VBOXVADJUSTDEPTH — [digestion] `\setbox0\vbox{\hsize 2cm text g\vadjust{\kern0pt}\par}` and
    `…\par\addvspace{0pt}}`: 6.15pt, 1.94pt; pdflatex 8.10pt, 0pt; `REV_GNF2`; 1
  - VBOXPARFILNULL — [digestion] `\vbox{\hsize 2cm text g\par\vfil\null}`: 6.15pt, 1.94pt; pdflatex 18.15pt, 0pt;
    `REV_GNF2`; 1
  - VBOXDISPLAYENV — [digestion] `\vbox{\hsize 2cm \begin{center}cg\end{center}}`: 4.31pt, 1.94pt; pdflatex 26.25pt,
    0pt; `itemize` and `\[x_g\]` likewise; `REV_GNF2`; 1
  - MINIPAGEENDSKIP — [digestion] a minipage that ends in `\vskip 3pt` (`mg\par\vskip 3pt`): 9.25pt, 0pt; pdflatex
    4.31pt, 1.94pt; cured with BOXDEPTHGLUE; `REV_GNF2`; 1
  - MINIPAGETABFIL — [digestion] `\begin{minipage}[b]{2cm}mg\begin{tabular}{l}tg\end{tabular}\par\vfil\end{minipage}`:
    28.3pt, 3.5pt; pdflatex 8.5pt, 3.5pt; `REV_GNF2`; 1
  - RULESIZE — [digestion] a box of rules is measured with a `\baselineskip` beside every `\hrule`
    (`\vbox{\hbox{a}\hrule\hbox{b}\hrule\hbox{c}}` 52.3pt, TeX 16.4; tex.web §679, §1056) and each `\hrule` in a
    frame is drawn as a dash of the text line. Sizes done on branch `rulesize-saved`; left: the page must tell an
    `\hrule` from a `\rule` by a mark the engine writes (2508.05997 Fig. 1); RULEBOX reads these sizes;
    `NEXT_RULESIZE`, `REV_RULESIZEr5`; 3
  - VBOXSTRETCH — [digestion] a `\vbox` stretched to its height as a picture label is set at the box's bottom:
    `\put(0,0){\vbox to 40pt{\vfil\hbox{F}\vfil}}` F 15pt too low. `tex_box::vlist_glue::drawn_shift` gives the
    move; the label's content is bottom-aligned in its `foreignObject`. Same family: a negative `\vskip` or `\kern`
    before the first box of a label (12pt too low), a `\kern` after the last (3pt); 1
  - VBOXBESIDE — [digestion] text beside a `\vbox` of assigned height in one label shares the box's top:
    `\put(0,0){E\vbox to 0pt{\hbox{F}\hbox{G}\hbox{H}\vss}}` sets E 28pt too low; HTML sets both on one line box;
    the box needs its own vertical offset from the same numbers; 1
  - LASTSKIPFILL — [digestion] `\lastskip` after a fill reads `0.0pt`: `\setbox0\vbox{\hbox{a}\vss\xdef\N{\the\lastskip}}\N`
    (pdflatex `0.0pt plus 1.0fil minus 1.0fil`); the register returns a dimension; 1
  - VBOXRULE — [digestion] a rule in a `\vbox` counts as a line: `\setbox0\vbox{\hbox{P}\hrule height 2pt}\the\ht0` is
    18.83pt, pdflatex 8.83pt; as a label P stands 11pt too high; with RULESIZE; 1
  - BOXMAXDEPTH — [digestion] `\setbox0\vbox{\boxmaxdepth 1pt\hbox{g}}\the\ht0,\the\dp0` is 4.31pt, 1.94pt; pdflatex
    5.25pt, 1.0pt (tex.web §668's clamp is not applied); 1
  - VBOXGLUEDEPTH — [digestion] glue or a kern after the last box of a vertical list moves that box's depth into the
    height (tex.web §668-§671): `\setbox0\vbox{\hbox{g}\vss}\the\ht0,\the\dp0` is 4.31pt, 1.94pt; pdflatex 6.25pt,
    0pt. A fix in `listed_skip` was right on 37 of 45 shapes and taken back: it needs `\end{minipage}`'s
    `\par\unskip` with it (BOXDEPTHGLUE); 1
  - LABELMIDGLUE — [digestion] glue between two boxes of a label is not set (`drawn_shift` moves the first and last
    piece only): `\put(0,0){\vbox to 0pt{\hbox{L}\vss\hbox{M}}}` draws L 19pt too high (TeX: M over L); 1
  - LABELPARLAST — [digestion] paragraph text as a label's last line stands 1.9pt low, its strut depth taken as
    drawn: `\put(0,0){\vbox to 0pt{\vss\hsize 20pt Q\par}}`; 1
  - PARBOXRESTOREPAR — [digestion] `\@parboxrestore`'s `\let\par\@@par` in `\parbox`/minipage is not made, so a
    redefined `\par` reaches the box (file `a36`); `PLAN_PICTUREPAR`; 1
  - FOOTNOTEPARJOINED — [digestion] `\footnote{a\par b}` joins its two paragraphs (file `a40`); `PLAN_PICTUREPAR`; 1
  - TEXTCMDOVERGLYPH — [expansion] a document's own `\ProvideTextCommand{\DJ}{OT1}{[own DJ]}` or
    `\DeclareTextCommand{\th}{OT1}{[own th]}` loses to the built-in glyph: pdflatex prints "[own DJ]oković, [own th]orn",
    ours "Đoković, þorn" with 0 errors, as Perl (`text_command_may_define`, sect08.rs, keeps a defined `\DJ`). Seen in the
    shapes of 2501.00574, 2503.02787, 1910.04982; 1

## 6. Frontmatter

Title, authors, affiliations, marks and notes, abstract, keywords, dates, MSC, title pages, the frontmatter engine and its scorer.

  - QA61 — Unknown classes' title-page stores as frontmatter items — DG 2026-11-15: **D1, a labelled pubnote** (`<ltx:pubnote name="Course: ">MATH 410</ltx:pubnote>`, the centred body line removed; title/author stores under other names kept out of pubnotes — SelfArx `\PaperTitle`, smj, Epigenetics, ametsocV6.1 `\authors`; glued labels, fundam's DOI before `\publyear`, 2006.07415; HTML visibility through PNOTEA's titleless head block, #881); the batch in flight (study `agent_reports/report_QA61D.md`, 58 of 2,929 raw-class papers, ≈5.4k arXiv); 3
  - NETGUARD — the 98c title-note guard `a_title_note_register_only_the_class_abstract_prints_is_a_note` and its two siblings were
    deleted in DEL1 (`08d96cc7604`): the repro `net_title_note_register_printed_only_by_the_class_abstract_is_a_note.tex` is
    unguarded and its header's 1 Warning is 0 on main; OD #953's Guards paragraph still names the deleted tests. Re-guard it (or
    re-state the header) and fix the OD list (SR4 root-causer 2026-11-26); 1
  - P6TA — the token address readers (`line_addresses` at affiliations.rs:120/558/603, `run_in_author_order`, kind.rs's `prints_addresses_only` / `line_addresses`) onto the reading: give the emitter's per-item events to `\lx@frontmatter@itemkinded` (P6f's open item); 3
  - P6E2G — a guard row for P6e2's note path (Wiley `\corres{…\email{…}}` after two names: a raw `ltx:note` holding `\email`; 8 corpus witnesses, no synthetic row; revP6e2 finding 2); 1
  - GRPA — an unmarked name inside a mark-led row takes its group's affiliation by the declared convention (1405.2400; revMLN1, the charter's step 3); 1
  - P4bQ2 — `${\mathrm ^{1}}$` marks (erroneous TeX; pdflatex 4 `!` prints the 1): our recovery prints no superscript, so the API Cut finds no requested entry (RED `api_cut_erroneous_mathrm_marks_red`; cond-mat0206329) (P4b2); 1
  - FNRR — the rehearsal reads a printing definition's later use (the true signal behind FNR1's gate; `author_note_macro_resets_an_existing_counter_red`; the replay writes a note from a printing call's expansion with its markup: 2604.20516) (FNR1, FNR1c); 3
  - IEMP — a minipage's optional argument leaks into IEEEtran affiliations ("t].44", 1901.06399; invented text; int162a too; reach to measure) (P4fC); 1
  - P4B4R — P4b4's post-merge parts (P4b4C): Group A's other readers (`kind.rs:111/237`, `frontmatter_api.rs:935`, `authblk_sty.rs:485`, `relocate.rs:1409/1449/1626`; DRY, no shape found), Group B (what the names request: `place.rs:478/259`, `ijcai.rs:533`, `old_reader/marks.rs:148`, `frontmatter_fields.rs:641` → `queued_author_marks`; byte-identity), Group D (REVTeX "after the comma", hep-ph0301204), Group E (`MARK_SWITCHES`/`leading_line_label` read typed numbers: a typed-label event), `events/lexer.rs:529`'s stale `requested_labels` (the rehearsal memo), P4b2b's rendering residuals (math-wrapped symbol marks, two symbols before a number reordered, 2509.08362's plain-text name); 5
  - P4FNS — llncs.cls:391 `\let\footnotesize\small` missing from the binding (PDF 9pt, ours 80 %; Perl the same → KPE when fixed; `llncs_footnotesize_is_small_red`); 1
  - IEGNM — a co-author's name written inside `\IEEEmembership{…}` (2507.19818) sits in the grade's contact: make it its own creator (`ieee_membership_holding_a_coauthor_name_red`; CL167); 1
  - UPCS — `\uppercase` over the last group's `\IEEEmembership` keeps its lowercase; an earlier group's prints uppercase with a counted markup Warning (2402.07183; `ieee_membership_inside_uppercase_keeps_lowercase_red`; CL167); 1
  - P28B — P2-8b's block-call fact (the whole IEEEtran `\author` one block the reading cuts; the grid rule in the reading; the
    binding's ~820 lines of token passes moved) (`agent_reports/2026-11-12_P28b_report.md` options B/C); 5
  - TRUTH — the bars' truth set (every paper the frozen scorer flags + ~500 it passes, two independent agent reads from the PDF
    and source, disagreements to DG) (DG 2026-11-12); the per-bundle bars stay: content kept or counted, no paper worse; 5
  - HOLD4 — the fresh holdout v4 read once, 98/98 per creator and per paper — after TRUTH (DG 2026-11-12); the holdout stays
    sealed until then; 3
  - P6R — P6's rest: the declared cut `cut_list` and P4b2's cost gate `may_open_with_mark` out of the moved directories (e0's MOVED_CUT_KIND_CODE_LINES, OLD_READER_EXPORTS, TOKEN_READS fall), further compaction (P6S) — DG 2026-11-12: P6 closes at P6f; + LST0's plan (`2026-11-13_LST0_report.md`; its 18 kind-deciding F/D lists are the special-casing debt): P6R1 name annotations by the binding's declaration (lists NAME_ANNOTATIONS, PRINTED_IN_PLACE, FRONTMATTER_SETTERS, MARK_NOTE/NOTE/NOTE_TEXT_COMMANDS), P6R2 font commands by `declared_font` (with P6S D3/P6c), P6R3 breaks/spacing by meaning, P6R4 symbols/accents by glyph; 3
  - TAILN — a name ending in a bare accent command (`A.~Pompo\v`, 0705.2788) falls to the plain-text path and loses its no-break space, counted (PMK1's `tail_call`; CL165); `tail_call` on an operand (`authblk_mark_macro_ending_in_let_operand_red`) (revPMK1); 1
  - R3T — tlp.cls `\maketitle` leaves a group open (2606.10056; R3's residual); Reach (census 2026-11-24): 5/30k ≈ 465 papers; 1
  - S2610 — 2610.06709: the `\footnotetext` dagger, sideways scroll at ≤ 700px, a `<p>` in a transformed box's `<span>`; 1
  - LOSTFR — LOSTF's residuals (#866): the pazh/astl `*` mark written as an e-mail contact "*" (`sectioning-frontmatter/mark_then_store_email_read_by_a_refused_abstract_red`; the observer reads the rerouted setter as the class's `\email`; reach ~880); astl address notes all go to the block's last name instead of following the marks (1206.0451 Khabibullin's "1" unanswered); `author_and_on_behalf_of_teams_red` (1002.4968), `rmaa_altaffiltext_marks_red`, `ptephy_author_given_twice_keeps_the_last_red`; `class-bindings/vmsta/vmsta_first_name_without_surname_red.tex`'s engines line is stale; 3
  - GENMARK — (post-run; DG 2026-11-17: "the square bracket fencing in [a] … may look unpleasant to a reader. Would it be easier to compute this in a binding and annotate this as an attribute, so that XSLT knows what value to pick?") Move mark generation upstream: one engine function in the frontmatter insert pass collects every provided mark (today's XSLT the `printed` node set of `f:generated-mark` (formerly the key the `printed` node set of `f:generated-mark`; since XSLTKEY it holds only what a bracketed-letter lookup can hit — a lookup without brackets must bring back the legend-opening and bracket-stripped alternatives of e130fb1c3f4) set: note marks, tags, superscripts, legend openings) and picks the first glyph of a pleasant series no provided mark uses (`∗ † ‡ § ¶ ‖`, then doubled, letters last); a binding may DECLARE its class's series (llncs ⋆, the document's `\@fnsymbol`) — micro declares, global computes; written as the shared note's `mark` with a generated flag (`class="ltx_mark_generated"`), the XSLT rendering it verbatim; PAGEGEN's fallback reuses it. Hairy: the engine must see legends in body/\date/tables; `mark` then holds provided and generated values; 5
  - PUBNOTEMARK — (DG 2026-11-17, OD #1069) a title note carries no `mark`: `.ltx_pubnotes` hides every title note behind one handle (ⓘ since #1069; Perl a CSS †), where the PDF prints each note's own mark (1612.03574's title ∗, 2605.10496's affiliation-line ‡ whose `\thanks` lands in the title's notes) or, unmarked, its text (#1063). Record the printed mark on `ltx:pubnote` as on a creator's note, render it as the note's handle (`ltx_note_mark`), an unmarked one in the open; then drop the `.ltx_pubnotes:before` handle in LaTeXML.css and ar5iv-css. Guard to flip: `xslt::witnessed_css_delta::title_pubnote_content_stays_collapsed`.; 3
  - ACHEMSO-CALLS — the API's `annotate=` counts creators, not author calls: an `\alsoaffiliation` (or an `\email`) after `\author{Ann Able and Bob Baker}` reaches the last name only (RED row `fmmarks_achemso_alsoaffiliation_after_a_two_name_author_red`; 2209.04586, 1810.01505, 2008.03381 show it for the e-mail); an `annotate=` by author call; 3
  - PAGEGEN — the page's fallback glyph for a markless body note (`LaTeXML-meta-xhtml.xsl` note-mark, Perl's `†`, :429) is a mark the conversion generates; DG 2026-11-17: generated marks never equal a provided mark (author-, class- or package-printed). Where the document prints a provided `†`, the fallback must take `f:generated-mark`'s unique glyph instead (one check, the `printed` node set of `f:generated-mark`); after CONNFIX lands (same XSLT); red/green rows; 3
  - AUTOREFBACK — (HYPERPROV, OD #588) under the ar5iv first-use provide, an `\autoref` to a target numbered before the
    paper's first `\autoref` shows the target's title, or its enclosing unit's (an equation reads as its section's title),
    not hyperref's "Equation 1": 2 of 74 autorefs on 4 witnesses (0803.2070 `#Ch0.E1`, 1010.2520 `#S2.SS1`). Options: an
    eager internal tag formatter at preload (an autoref tag on every target of every paper) or a post-processor fallback
    to `typerefnum`. Post-release; 3
  - PLACEACK — `\acknowledgments` inside an open float keeps its Error (cond-mat0108156); the float-out of OD #1099 in the
    acknowledgements constructor would fix it; 1
  - PLACET3 — an abstract that swallows the main matter (math0006149's unbalanced `\abstract{`, 1108.5171's brace-less `\abstract`
    with no heading, hep-th0110297) keeps its theorems as `ltx:theorem`, each with its "isn't allowed in <ltx:abstract>" Error (OD
    #1097, DG 2026-11-20); ABSFIX (#934, merged) ends such an abstract after its paragraph (DG ruling), which moves those theorems
    to the body. Repros `block-model/theorem_in_unended_abstract{,_group}`; 3
  - ABSOWNDEF — a document's own `\long\def\abstract{…}` is refused by the kernel lock (as Perl,
    latex_constructs.pool.ltxml:1150), so 1209.6193's abstract swallows the body; DG 2026-11-20: keep the lock; 1
  - ABS-ENV-OPEN — a `\begin{abstract}` never ended keeps the whole paper with its theorems and its Error
    (cond-mat9410055); net B covers command forms only; 3
  - IEEEROUTE-ABBREV — an IEEE affiliation note with "St."/"Univ." + capital, or a "D.S. Name" sentence start, keeps the whole note unrouted; 2011.08553 (probe p2).; 1
  - IEEEROUTE-CUTLIST — the content check does not read a note's routed contacts as one printed text (B3 cleared via B2c only).; 1
  - IEEEROUTE-PARTIAL — (REVIEEEB S2) 2204.03507: Torrisi's "also with INSTM" is routed while his main note "A and B, are with …" stays whole; fix: leave an author's "also with" note whole when an earlier note of his stayed whole, or accept the comma.; 1
  - SPCONF-BLOCKEMAIL — e-mail lines inside spconf's `\address` keep the whole block one unowned note: any
    `Line::Addresses` returns the block whole (`date_legend.rs:657-659`, the fail-safe of c9b7845ce4d; placing them
    needs an owner rule stricter than `listed_address_owners`, which misread 1802.09371's "Aline, Roumy"). Reach
    (measured 2026-11-26, Gemini REACH2, checked): 20 of 154 spconf papers in 30k, all 20 defective, ≈ 1.9k
    (1108.4168, 1411.0283, 1710.10574, 1802.09371, 1810.08135, 2102.09114, 2407.20176; 1909.01754 also has 0 creators); 3
  - DATELEG-LEGEND — (DATELEGb) the legend-note rescue was CUT: 1507.08926, 2508.05506, 2404.15649, 2602.04557 keep their legend notes unrescued.; 3
  - DATEICML-COPY — a paper's icml copy that edits `\icmlEqualContribution` is not followed: the binding's own
    text becomes the starred names' note (RED `package-bindings/icml_copy_equal_contribution_text_is_the_copys_red`;
    2305.19982, 2402.12048; about 10 of 294 icml papers); 1
  - MLSYSNOCREATOR — an mlsys paper emits 0 creators (2601.11589); 3
  - SETCOPY-FLAG — (OD #1078) a store the class's replayed setter changed, handed whole to a frozen setter copy (`\orig@author{\toc@authors}`), reads as no events of the copy's block: each name is written as plain text with the per-name Warning "a name its events don't spell" (names correct, markup lost): tocbase 1811.06821 ×3, 1811.11810 ×3, 1904.05269 ×5, 1905.07135 ×4, 2311.03341 ×4; `setter_copy/tocbase_shape.tex` pins W=3 (`perfect_kernel_batchsetcopy::a_copy_in_an_end_code_takes_the_class_list_once`); fix: the copy's call reads the store's digested names as its own events; Reach (census 2026-11-24): 3/30k ≈ 279 papers; 3
  - SEPTEXT — mark separators `;`/space are not read; with the `\lx@sup@request@affiliation` digestion-path record and authblk `\author[1,*,\textdagger]` † landing on the block.; 3
  - MARKGONEXT — the reading side's `mark_goes_next` (`lines.rs`) still uses source distance where the emitter decides by TeX gap widths (nearer name, tie → next; DG ruling); converge later.; 3
  - UNMARKEDDUP — identical unmarked author-note copies print twice; wait for a real witness on the int head (2602.18802 is already marked); the exact fix is identity (issue #893 Option A idref), not text.; 3
  - OWNLEGGLYPH — an own-legend `\thanks` printing another counter's glyph is not kept by its author (b6; 12 corpus papers; pre-existing; OD #1068).; 3
  - COMBLEG — a note that legends several of the names' marks should be the block's note (whole text, every carrier's mark linked, margin/after the block), never under one author nor split ("Correspondence to: qw281@" follows the ‡ clause but is Wei's); ‡ unlinked today; low priority, reach unmeasured (census 30k).; 3
  - DOCROLES — OD #1063's document-level notes: dates (and other roles) shown behind a role census; role=altaffiliation is not in `f:document-note-shown` (post-merge).; 3
  - P1-LOGOS — (stretch, DG run 391) 2610.22523's `#p1` is left holding only the logo images once its affiliations are extracted — delete a paragraph emptied by extraction (or one of graphics only that the class's title block owned).; 1
  - QA61-STORES — QA61 D1 post-merge: (a) K11's `store_lines` readers keep the top-level-line hole (RED `table_store_in_a_top_level_line_with_another_value_red`; base leaves "E-mail: , tel. 555"); (b) `\lx@replay@records` for K11's handed stores (`note_store_handed`) takes a label's first match; (c) RED `offtable_store_moved_leaves_the_rest_of_its_line_a_paragraph_red` ("(corresponding author)" left a paragraph); D2/D3 (unlabelled printed stores; keywords/classification as `ltx:keywords`/`ltx:classification`) await rulings.; 3
  - BLOCKPLACE-DECL — BLOCKDECL's residual REDs (the under-the-names notes bmvc2k, bytedance_seed, wlpeerj and sn-jnl declare, OD
    #1074; a document-level `contribution`/`present-address` note shows as a line, #1063):
    `snjnl_present_address_line_keeps_its_heading_red` (the class's "Present Address:" heading, sn-jnl and WileyNJD per version;
    2504.05630), `snjnl_unmarked_note_before_any_name_above_present_address_red`, `wlpeerj_corrauthor_second_creator_red`,
    `bytedance_marks_link_names_and_lines_red` (labels and marks lost: 2506.15211, 2511.06346); 1
  - AUTART-RESIDUAL — (BLOCKPLACE-AUTART landed 2026-11-27, pk/AUTART: the names line's separators dropped through the
    separator query `separators_only`; `\thanks[label]` linked as elsart's; guard
    `perfect_kernel_batchblockplace::autart_names_line_and_thanks_labels`) left: the keys of `\author[a,fn1]` request no note
    and `\corauth[label]` reads no label (autart.cls:1109, :912-913; RED
    `autart_author_key_and_corauth_labels_request_their_notes_red`; 0 of 23 census papers); a mark typed after a name call
    (RED `autart_mark_typed_after_a_name_call_red`, 1307.6041, 2410.23435); `\ead[url]` (RED `autart_ead_url_option_red`);
    an unrequested labelled `\thanks` holds the nameless block creator (2008.08913, 2212.04396, 2406.13374, 2410.23435,
    2511.15034; FIDELITY_CHARTER's block-creator rule, the review's recommendation; the PDF prints an unmarked note); 1
  - AAAILABEL — AAAILABEL's residuals (aaai's labelled `\affiliations` lines through the displaced-setter route, whose only row is
    `affiliations`: `DISPLACED_ONLY_SETTERS`, the lpor2014 stopgap; an unread piece goes alone to the block, `addresses:block`,
    `_unread`; cost +1.85 % on aaai papers accepted, DG). REDs: `aaailabel_closing_line_led_by_an_untagged_word_is_the_blocks_red`
    (an `Internet:`-led closing line goes to the last label's carrier),
    `k11_institute_store_numbered_in_the_page_foot_goes_to_every_author_red` (pre-existing: K11 cannot see `\and` numbers a page
    foot prints; the real lpor2014 shape reaches the displaced route), routed lines drop their `\label`s (`p/t17`, `p/t18`), the
    one-left elimination row, the nested-brace title-page Warning pair (2412.03107), a lone address under one label keeps its
    comma (`p/t20`), and the single-cutter item (the route hands its list to `entry_calls` once that learns "an unread `@` line
    continues no entry"); 2
  - TITLENOTELAST — no binding: sig-alternate/acm_proc_article-sp title note order; 1003.2281 (70 census papers).; 3
  - JASAPACS — no binding: JASA PACS notes; 0803.0204 (4 papers).; Reach (census 2026-11-24): 3/30k ≈ 279 papers; 1
  - ICMLSTY — the bundled icml sty notice text (INVDAG row; detail not given beyond the ID); icml `*` marks collide with LaTeXML.css's blue "*" author-notes trigger (S3).; 1
  - TITLE-NOTE-SPACE — the title's pubnotes span sits inside `<h1>` with no whitespace before it, so the heading text (copy/search/accessible name) reads "ActionsThe work of…" (1207.6084); add a space, or lift title notes out of the h1 as the `_meta` pubnotes are (html_feedback#6886).; 1
  - PNOTEAR — revPNOTEA: DRY `LaTeXML-structure-xhtml.xsl:710-728` (titleless head block) with `maketitle`'s tail (:472-498) as one named template; a titleless document's never-printed `\date{\today}` shows the conversion date (1504.03307, 2510.21368; titled-without-`\maketitle` the same); 1112.0709's two `role="journal"` pubnotes (`\jname` + raw IAU-TrA header); a titleless `--splitat=section` document shows "Date:" on every page and links the root as `TEMPORARY_DOCUMENT_ID` (base the same).; 3
  - FMLISTNOTE — REGFIX residual (revREGBINDb): plain (non-`\footnotetext`) text in a class's title-page list is typeset as a body
    paragraph after the frontmatter, where pdflatex prints it in the title block and FIDELITY_CHARTER.md:168 puts unclaimed title-page
    text at the block as an `ltx:note` (2606.06621 "contributed equally", 2605.22682's preprint box, elsarticle's cnf line; minimal
    acmart `\g@addto@macro\@authornotes{Plain text.}`). Fix: route it through `hand_net_stores`' block note
    (frontmatter_stores.rs:5617); a note holding `\par`/`\vbox` material is the design step. Content kept (formerly lost with an Error).; 3
  - REHEARSER — REGREHEARSE residuals: a line-broken ORCID iD (`orcid.org/0000-0002-⏎9546-4195`) keeps the line end as a glyph
    (2503.20847: an honest 3-word missing + 3-word excess Warning) and its surnames' case (PDF fidelity); five creators sharing one iD
    in different spellings warn 6 lost words (synthetic, `revREGREHEARSE/p2/c.tex`: placed links count once per target). LOSTA's two
    rehearsals without `author_markup_begin` stand.; 3
  - TITLEPAGEALIGN (after ACMTEASER) — a cover `wrap_as_titlepage` synthesizes still demotes a centred `logical-block`
    to `block` (`normalize_titlepage_layout_children`, #244), so its paragraphs lose `align`, while a real
    `{titlepage}` now keeps the logical-block (S14). Make the synthesized path keep it; needs its own A/B; 3
  - MSCINFER-AMSPPT — amsppt keeps one global `\lx@ppt@year`: a second topmatter re-stamps the first classification
    after its Info was logged (RED `sectioning-frontmatter/amsppt_msc_edition_two_topmatters_share_one_year_red`), and
    two `\subjclass` in one topmatter are both kept where TeX prints the last; one year macro per call; 1
  - MSCINFER-COUNT — when the class keeps the author's renewed label, the whole label is passed as the print, so
    `note_info_counted` counts its words as accounted-for losses though they still print (it could mask a real
    lost-word Warning); count nothing when the name is kept, and say in the Info that only the scheme follows; 1
  - MSCINFER-RENEW — a `\subjclassname` renewed after the call names what `\maketitle` prints, but the scheme keeps the
    call's edition (RED `msc_edition_renewed_after_the_call_names_the_scheme_red`, 0811.1789); 1
  - TEAMGROUP — (DG 2026-11-27: plain in v0.8.0, marker in 0.8.1) a team author (`R Core Team`, `the GAPS Team`, an enumerated
    collaboration; TEAMAUTH) is a plain `creator role="author"` whose personname is the team's name, so `LaTeXML-jats.xsl:214-231` and
    `LaTeXML-tei.xsl:225-243` split it on spaces (`<surname>Team</surname><given-names>R Core</given-names>`). Mark it
    `class="ltx_group"` on the creator (schema-valid: `LaTeXML-common.rnc:79`; no visual change) and emit JATS
    `<contrib contrib-type="author"><collab>`, TEI `<orgName>`; consider `typeof="schema:Organization"` via the rdfa-subject mode
    (suppressed in EPUB3, `LaTeXML-epub3.xsl:56-60`) — Gemini TEAMAUTH.2, XSLT/schema citations verified; A/B the JATS/TEI outputs; 2
  - TEAMLISTEDBLOCK — (TEAMAUTH final gate, Gemini TEAMAUTH.29, verified) `\author{Ann Able, Bob Baker and the XYZ Team \\
    $^{1}$and the ABC Team}` promotes the XYZ Team, while `and the ABC Team` stays the nameless affiliation creator the 0.8.0-rc6
    reading already makes. That is half of a run, against "a run promotes all or none". Nothing is lost and W is 0/0. Cause:
    `resolver/enumeration.rs` `listed_on` (~:425-428) scans the enumerated creators' affiliations, not `enumerated.block`'s.
    Fix: follow the block affiliations, so the run is kept whole or promoted whole. RED row in `perfect_kernel_batchteamauth`.
    Synthetic only; 1
  - TEAMD1WRITER — (TEAMAUTH round 4c, open question 2) a promoted team that shares a call holding another item (revtex4-2
    `\author{Bob Baker and the CMS Collaboration}\affiliation{CERN\thanks{E-mail: p2@x.org}}`) has the call written once per
    holder by the XML writer, and the inner item lands outside both, so it is lost.
    - 0.8.0 keeps the unpromoted reading through a reading-level rule (`enumeration.rs` `call_items`/`alone`: no team copies a call
      that holds another item). It is not caught by construction.
    - The rule holds back 2 real promotions (1012.1660, astro-ph0403682).
    - The same mechanism writes a shared `\affiliation{CERN\footnotemark}`'s mark into both creators: the same ink twice, no loss
      (reviewer TEAMSHAREDMARK).
    - Fix: the writer places a shared call's inner items once (with the first holder, or as the call's own note); then drop
      `alone` and recover the 2 papers.
    - Gemini ran 60 D1-class probes: no bypass, and a non-e-mail `\thanks` stays one `<pubnote>`; 2
  - TEAMCONTACTORDER — 2608.21611: under the promotion one person's affiliation and ORCID contacts swap order (nothing lost;
    advisor, final gate). Keep the person's contact order from the unpromoted reading; 1
  - TEAMAUTH-RESIDUALS — the final gate's small items:
    - add the e-mail case (`… \\ $^{2}$CERN, team@example.org` gives the address to the person) to RED `author_team_own_column_line_under_red`;
    - one charter sentence on "after two names": `A, B, Team1 and Team2` gives 4 authors but `A, Team1 and Team2` keeps the
      unpromoted reading;
    - the picks' doc wording (`perfect_kernel_batchteamauth.rs` ~:2242: one pick is red only against rc6);
    - rename `Readings::rc6` / `keep(rc6)` and charter rule 7's "rc6" to a lasting name (`baseline`);
    - define `\lx@collaboration@on/off` once (now in `revtex4_support_sty.rs`, `elsart_support_core_sty.rs`, `quantumarticle_cls.rs`).
    Reports: `agent_reports/2026-11-27_TEAMAUTH_finalship_review.md`, `ADV_TEAMAUTH_FINAL_2026-11-27.md`; 1
  - FMWITNESS-REDS — (FMWITNESS bank 2026-11-27: 51 green author-segmentation witness rows in
    `perfect_kernel_batchfmwitness::author_segmentation_witnesses`, 12 `sectioning-frontmatter/fmw_*_red.tex`) DG 2026-11-27 for
    0.8.1: a comma-joined department group after several names (`Ann Able, Bob Baker, Theory Group \\ CERN, Geneva`) is the shared
    affiliation of EVERY name on the line (rc6 gives it to the last name; the bank pins rc6 until then — flip
    `art_comma_company_group` / `art_group_then_address_next_line` with the fix); a parenthesised institution after a name
    (`Ann Able (Univ A)`) is that name's affiliation (`fmw_*paren*_red`). The other REDs: one-line marked list (Bob's mark `2,1`),
    1407.0386 group name split, 1311.7305 family 2 Warnings on clean input, 2308.10076 amsart shared address on the last name,
    2211.09822 AASTeX `\email` before every `\author` → nameless creator, 2103.09929 elsarticle unlabelled `\address`, 1605.04039
    compsoc note mark, llncs `\and Speech Group, CERN`, 2010.08109 svjour3 names before `\at`, 1105.1742/1205.6912 iopart shared
    address, hep-th0406174 note marks + 2 Warnings; 3
  - ABSNAME-RESIDUAL — (ABSNAME landed 2026-11-27: a renewed name's glue never prints its TeX spelling; `\par`/raw `\vskip` after a
    word is a space, OD #1170, KPE #1346) a second vertical item adds a second space (`Sum\vskip2pt\vskip3pt mary` → `"Sum  mary"`,
    caption `:\par\vskip3pt` → `close=":  "`; invisible in HTML); `\par Summary` → `" Summary"`; `\noindent\vskip2pt Abstract` →
    `"\noindent Abstract"` — scan the list from its end and add `" "` only when the last printing item is not blank
    (`tex_glue.rs` `list_has_text`). Same helper: it calls `to_attribute()` on list items at every `\vskip` outside vertical mode,
    and a whatsit without an `attributeForm` goes through `Display` → `revert().unwrap()` (whatsit.rs:319), so a reversion error
    there panics (suspected, no witness; the unwrap itself is pre-existing for every attribute); +5.4 % instructions on 900
    `\vskip`s in `\mbox`es (TeX-invalid input); review `agent_reports/2026-11-27_ABSNAME_rereview2.md`; 1
  - FMNAMELESS-RESIDUAL — (FMNAMELESS 2026-11-27, DG's ruling on Gemini FMNAMELESS.2, OD #1063, KPE #1350)
    - Migration: the #805/#901 shared-institute line (1103.2027) and #805's orphans are still nameless creators where no route
      declares `\lx@names@unclaimed@notes`. Making the declaration the default retires the switch (v0.8.1 row by the ruling).
    - Tie-break: 2109.05257's `kj21.choi@` is spelled by two Chois, so it becomes an e-mail note (guard
      `aaailabel_closing_email_line_no_name_spells_is_a_document_note`).
    - Split line: 2511.21717's line holding two marked e-mails stays one note, though one of them spells author Ning Yang.
    - Mis-read affiliation: 2407.14164 reads "Nina Markl" as Eddie's affiliation (catalog repro
      `aaailabel_unrequested_label_line_is_a_document_note`).
    - 2410.23435: a hand-typed `$^1$` answers the thanks number (RED `autart_mark_typed_after_a_name_call_red`).
    - IEEEtran `\IEEEauthorblockN{Ann Able, Bob Baker}\IEEEauthorblockA{Univ X\\ office@x.org}`: the address is a
      creator of its own on main (probe r10 of the OMNIJOINTAUTHOR review).
    - iopart's joint `\author{A. Bal and C. Cole}\address{…}\ead{zq1@kit.edu}`: `zq1@` is the author block's creator
      (`perfect_kernel_batch78f::iopart_author_groups_own_their_ead`).
    - Guard nit: `aaai_affiliations_rows` checks each note's role and text, not its position (a line after the last creator and
      before the abstract; a thanks after the abstract). JATS `<fn>` carries no `fn-type` (reviewed: the tag set names none of
      these roles); 2
  - SBX419A-MARKUP — the title-page entry-markup test (`markup_defined_anew`/`presentation_only`, frontmatter_stores.rs)
    still keeps the class's text where int before it routed, on shapes no corpus paper shows: `\let\url\nolinkurl` counts
    (dropping the link is the same kind of change as the exempt `\let\href\@secondoftwo`); a `\let` to an undefined
    command counts; a package command defined globally and rebound to `\relax` on the title page (siunitx `\num` +
    `{\let\num\relax\@affiliations}`) is exempt, so `\num *` routed outside errs (`Not matched in \num`); `read_in_scope`
    counts a target whose own body holds the store and ignores `\bgroup`/`\egroup`; `title_page_readers` sees direct
    readers only (a `{\def\num{\bf}\printaffiliations}` wrapper whose callee prints the store is missed); 1
  - MELBA-AFFMARK — melba.cls's `\affiliations{\num 1 Lab One\\ \num 2 Lab Two}` stays the class's bold-numbered
    paragraph (0.8.0's output); reading `\num N` as an entry mark would give each `\aff{N}` author its own affiliation
    (melba.cls:267, :289-290); 3
  - LETTITLEPRUNED — calling `\title` through a `\let` copy stamps `ltx_pruned_first` on the empty paragraph that
    `\twocolumn[…]` opens (`prune_empty_para`, helpers.rs:38; Perl TeX_Paragraph.pool.ltxml:170), where Perl and a
    by-name `\title` do not; inside a section it would mark the first paragraph. Probe `scratch_revICMLAPPTITLE/m/`; 1
  - COVEREMPTYMAKETITLE — the cover rule (OD #1225) reads "a `\maketitle` ran", not "the title block printed": with
    `\renewcommand{\maketitle}{}`, a notice `{titlepage}` and `\maketitle`, pdflatex prints only the notice; the HTML
    shows the title and author beside it (base hid them). The gate wants the kernel flush's own print; reword the
    `cover_order.rs` comment with it. Probe `scratch_revCOVER/p/p02_empty_maketitle.tex`; 1
  - COVERELSFRONT — elsarticle's `{frontmatter}` beside a notice `{titlepage}` still hides the title block:
    `\end{frontmatter}` runs no kernel `\maketitle`, so OD #1225 never classes the cover; pdflatex prints title, author
    and address after the cover. Probe `scratch_revCOVER/p/p07_elsarticle_cover.tex`; 1
  - SVJ3INST — svjour3's trailing `\at` in `\institute` meets `\inst`: 2 Errors more than pdflatex and a line break in
    the affiliation (svjour3.cls is not in TeX Live). RED pin
    `perfect_kernel_batch66h::svjour3_doubled_at_left_in_text_closes_once`; 1
  - FMSUPCOMMA — `\author{Gus Pe\~n$^,$\footnotemark[3]}` drops the superscript comma pdflatex prints ("Peñ,‡")
    with no Warning; same on base, plain accents too; 1
  - FMFNMARKSCRIPT — acmart `\author{Ann Able\footnotemark$^1$ \and Bob Baker$^2$}` gives `<note mark="1" …>` where
    pdflatex prints "∗1". Same on MAINDEC07. No witness; 1
  - LIPICSMULTIMARK — lipics-v2019's `\author{Fr\'ed\'eric Blanqui$^{1,2}$ \and …}{$^1$ INRIA \and $^2$ LSV …}{}{}{}`
    gives Blanqui only INRIA (pdflatex prints both marks); witness 1906.11649; 1
  - TITLINGFNMARK — titling on a title page under an emptied `\@makefnmark`: titling's `\maketitle` sets its own
    `\@makefnmark` (titling.sty:122-123), so pdflatex prints "Ann Able1 Bob Baker2"; we write both notes unmarked (the
    fail-safe, `enter_title_page_marks` declares no hook): `\documentclass{report}\usepackage{titling}
    \makeatletter\renewcommand\@makefnmark{}\makeatother` + two `\thanks`; 1
  - SIAMPROCTP — siamproceedings' `titlepage` `\maketitle` (siamproceedings.sty:153-176) prints the arabic in force
    ("Ann Able1 Bob Baker2"); its binding declares no marks, so both notes are unmarked. RED
    `mtreduceb_siamproceedings_titlepage_marks_unknown` (was under TITLEPAGEMARKS); 1
  - TPTHANKSBODY — a `\thanks` outside `\maketitle` (a `{titlepage}` environment of its own, report): pdflatex prints
    its mark "Ann Able1", steps the counter (the body's first note 2) and never prints its text; we keep the text as
    an unmarked pubnote and step nothing (the body's note 1). Pre-existing:
    `\begin{titlepage}Ann Able\thanks{Ann note.}\end{titlepage} Body\footnote{Body note.}`; 1
  - TITLINGCONT — titling's `\continuousmarks` (titling.sty:63-64, :140 `\@bscontmark`) is a no-op in its binding and
    the kernel's reset after the title always runs: report + titling + `\continuousmarks` + two `\thanks`, pdflatex
    numbers the body's first note 3, we number it 1 (the title marks 1 2 right). Pre-existing; 1
  - FNMARKNAME — a title page's `\@makefnmark` is read for the name `\@thefnmark` (`reaches_the_fnmark`,
    `latex_constructs/mod.rs`), not for a print: a chain that only tests it (`\def\mycheck{\ifx\@thefnmark\@empty\fi}`)
    or prints it under a false switch (`\ifshowmarks…\@thefnmark\fi`) is marked 1 2 where pdflatex prints no mark
    (the top-level `\ifshowmarks` case since the title-page read began). `read_marks_part`'s `prints_the_mark` has the
    same blindness and does not walk a `\renewcommand\@makefnmark{\mymark}` body. No TL class or witness shows it; 1
  - FMSUBSCRIPTNAME — an acmart name ending on a formula holding a subscript and a superscript, `\author{Ann
    Able$^{1}_{a}$ \and Bob Baker$^{2}$}`, prints "Ann Able_a^1" (pdflatex 0 errors); ours writes `<personname>Ann
    Able</personname>` with both scripts gone, no Warning, and her affiliations unmatched (both INRIA and LSV); Bob gets
    an invented `<note mark="2" role="footnotemark"/>` and both affiliations too, where pdflatex matches his `$^2$` to
    LSV alone; `Bob Baker$_{b}^{2}$` reads as "Bakerb" (2 content-check Warnings). The `\(…\)` spelling alike
    (`creator_cut_name_ending_on_a_parenthesized_formula`). Same on MAINDEC07. RED
    `sectioning-frontmatter/creator_cut_name_ending_on_a_formula_scripted_twice`. No witness; 1
  - FMBOLDSUP — `\author{\textbf{$^2$Di Mu\"u}}` is read as an affiliation on an empty creator: the author's name is
    shown as an affiliation, the creator has none (pdflatex "²Di Muü" as the author). No witness; 1
  - DEADAUTHOR — an `\author{…}` after IEEEtran's `\maketitle` is digested: IEEEtran's `\author` only stores
    (IEEEtran.cls:4886) and its `\maketitle` relaxes itself (cls:4784), so pdflatex never typesets it (0 `!`). Ours adds
    a second creator the PDF does not print (with its affiliation); Perl puts the name in the body and the affiliation
    on the first author. 2505.22454's second `\author` holds a typo: both raise `Error:undefined:\KGCOE`
    (HHLClassification.tex:81), PARITY on the Error only; 1
  - FMICONINNAME — [frontmatter] an icon in an author name line becomes name text (the icon lost); pdflatex prints the
    icon; 1
  - ICMLTITLEAFTERMAKE — [frontmatter] an `\icmltitle` that runs after `\maketitle` (whose cleanup lets `\title` to
    `\relax`, sect05.rs:1714) lands as a plain paragraph, not a heading; pdflatex prints both title blocks with 0
    errors. The binding should also emit the heading once `\title` is no longer the kernel's. No witness (none of the
    138 A/B papers has this order); probe `scratch_revICMLAPPTITLE/e/`; 1
  - JAUMSEMAILCONTACT — [frontmatter] a jaums-type class's `\email` and `\url` append to its end-of-paper store
    (`\addresses`, jaums.cls:493-494), so they print in the class's end tabular and are no creator's contacts, where
    Perl/OmniBus makes `\email` a contact. Input: `\documentclass{jaums}` (or the stand-in in
    `sectioning-frontmatter/raw_class_address_opening_a_store_is_a_contact_the_store_kept.tex`), `\author{Ann
    Able}\address{Univ A\\ Graz}\email{ann@a.org}\author{Bob Baker}\address{Univ B, Wien}`
    `\email{bob@b.org}\url{http://b.org/}`; witnesses 0708.3763, 2012.08010, 1107.1010; 2
  - DSOWNADDRESS — [frontmatter] a `\documentstyle` paper that defines its own `\address`
    (`\def\address#1{\begin{center}{\it #1}\end{center}}`) gets its affiliation as an unowned centred italic block
    outside `<creator>` once its options are all bound: before EPSBOX the unbound `epsbox` option loaded OmniBus
    provide-only (`\compat@loadpackages`, latex_constructs/sect01.rs:617-624; Perl loads it whole,
    latex_constructs.pool.ltxml:148-151), whose locked `\address` ignored the paper's macro and made a `<contact
    role="address">`. The text is kept word for word (markup only, SYNC_STATUS.md:105). gr-qc9912103, gr-qc9912121 (A/B
    EPSBOXr0, 2 of 183 changed papers); fix shape: the frontmatter engine reads a paper-defined `\address` after a
    recognised `\author` as an address. Reach not measured; 3
  - JOINTPILE — [frontmatter] two or more unlabelled affiliations (or addresses) after one `\author` call naming several
    on one line stay on its last name (OD #1283 `share_call_lines` moves only a single one; the grid,
    `distribute_upfront`, parts a pile only of N·m in period): kapproc `\author{Ann Able, Bob Baker, and Cy Cole}
    \affil{Univ X}\affil{Univ Y}` prints both lines under the whole line (pdflatex 0 `!`), Cy Cole holds both; amsart's
    `\email{}` then three `\address`/`\email` pairs (1302.1274,
    `perfect_kernel_batchfms2a2r4::an_empty_entry_is_in_todays_pile`) the same. Options: every name each line (the
    ruling read literally), or a pile one per name in order when its count is the names' (the grid with the empty entry
    dropped). Reach not measured; 3
  - JOINTEMAILNOTE — [frontmatter] an `\email` of one address that spells no name, after one `\author` call naming
    several on one line, stays the last name's (Perl's `api:annotate:last`), though the class prints it once under the
    whole line: kapproc `\author{Ann Able, Bob Baker, and Cy Cole}\affil{Univ X}\email{office@x.org}` (repro
    class-bindings/kapproc/kapproc_joint_author_affil_email.tex, guard
    `perfect_kernel_batchomnijointauthor::joint_author_unspelled_email_stays_the_last_names`); amsart, aastex, aastex6,
    aas_support's `\authoremail`, revtex4-2 the same. Target: a document-level `ltx:note role="email"` (OD #1063), never
    a nameless creator (FMNAMELESS, DG 2026-11-27) — `insert::unclaimed_block_notes` is switched on only by the
    whole-document flag `\lx@names@unclaimed@notes`, so it needs a per-item route first. Witnesses 1110.4868,
    1910.08220, 2001.07138, 2109.10467, astro-ph9803258; 3
  - MARKEDBLOBSHARE — [frontmatter] one unlabelled affiliation or address after a joint `\author` line whose lines carry
    marks of their own (`Univ X \\ $^*$Univ Y`, `(1) Univ X \\ (2) Univ Y`) stays whole on the last name (the fail-safe
    of OD #1283, `resolver/lines.rs` `lines_marked`); the PDF prints each marked line for the names showing its mark and
    an unmarked first line for every name (FIDELITY_CHARTER §4 R1). Fix: cut the entry by its marks, and by hand-printed
    `(n)`/`n)` line labels (which no Mark event reads today), before sharing its unmarked first line. Witnesses
    cond-mat0105187, cond-mat0502211 (jltp), astro-ph0309439 (kapproc); guard
    `perfect_kernel_batchomnijointauthor::an_entry_with_marks_of_its_own_is_not_shared`. The fail-safe also keeps a mark
    that labels nothing whole (`\affil{Calle 5 N$^\circ$ 62, Bogota}` stays the last name's), as does any superscript in
    the text (`Lab for $^{3}$He Research`) or a line led by a parenthesised word (`(SA) Italy`); only a line-leading
    number keeps an entry whole, so quant-ph0408146's mid-line "(1)…(2)…" is still shared; 3
  - COMMANAME — [frontmatter] ws-ijmpd's `\author{Xing Hu, Li}` (a `Given, Family` name written with a comma) is two
    creators, "Xing Hu" and "Li"; the PDF prints one author. Pre-existing; OD #1283 now gives the call's address to both
    halves. Witness 1603.00224. Reach not measured; 3
  - JHOFFRESPELL — [frontmatter] an e-mail whose local part is an initial plus the start of the surname
    (`jhoff@math.brown.edu` for Jeff Hoffstein) is not matched to its author by `respell_emails`, so it stays where
    Perl's rule put it (1110.4868, the same on main). Reach not measured; 1
  - LIPICSDOIABSTRACT — [frontmatter] lipics-v2021 prints the event DOI ("Digital Object Identifier 10.4230/LIPIcs.…")
    at its `{abstract}`'s end (lipics-v2021.cls:437-442), testing `\hideLIPIcs` there; the binding keeps it where a
    `\maketitle` ran and tests the hide flag at the document's end: `\documentclass{lipics-v2021}…\EventAcronym{CX}
    \EventYear{2020}\ArticleNo{3}\begin{document}\begin{abstract}A.\end{abstract}` keeps no DOI (no `\maketitle`);
    `…\maketitle Body.` keeps one the PDF does not print (no `{abstract}`); `…\maketitle\begin{abstract}A.\end{abstract}
    \hideLIPIcs` drops the one the PDF prints; synthetic; 1
  - LIPICSFOOTSPELL — [frontmatter] the binding finds the copy's footer by the literal needles
    `\let\@oddfoot\copyrightline` and `\def\copyrightline{` (lipics_cls.rs:426-431), so a copy spelling them
    `\let\@oddfoot = \copyrightline`, `\let \@oddfoot\copyrightline` or `\newcommand\copyrightline{…}` gets no block,
    losing the holder, licence, series and publisher lines the PDF prints; all 124 census copies use the literal
    spellings; fix: `class_code_lets(text, "\\@oddfoot", "\\copyrightline")` (shipped_class.rs), and `\newcommand*?` for
    the body; synthetic; 1
  - LIPICSEVENTLOGO — [frontmatter] `\EventLogo{file}` (the event's logo the class sets in the footer's corner,
    lipics-v2021.cls:136-141) is stored and not shown; witnesses 1802.10566, 2212.02345, 2303.00109 (3 of the 131
    lipics/oasics census papers); fix if wanted: an `\includegraphics` line in the `copyright` pubnote; 1
  - LEADINTEAM — [frontmatter] a lead-in whose next line is a collaboration or an institution
    (`\author{A and B \\ in collaboration with \\ the ATLAS Collaboration}`) stays the names' affiliation, the team
    their `collaboration` contact; the PDF prints the team as the lead-in's object; no witness yet; LONG_TAIL; 1
  - LEADINROLE — [frontmatter] a "by" lead-in naming no appendix (`\author{A \\ Communicated by B}`, 1009.1929;
    "Translation and notes by", 1506.06624; "Project suggested by", 2011.01162) keeps its old reading, the line and
    the name the authors' affiliation; the PDF prints B as an editor, translator or mentor, no author; needs a ruling
    (a creator with another role, or the line kept); 2
  - LEADINCONJMID — [frontmatter] amsart counts `\author` commands for its ", "/" and ", not names, so a lead-in inside
    an `\author` that is not the last one moves the conjunction too early: `\author{Ann Able}\author{Cat Cole\\ with an
    appendix by Bob Baker}\author{Dan Dorn}` gives Cat Cole " and " where the PDF prints "Ann Able, Cat Cole / with an
    appendix by Bob Baker, and Dan Dorn" (place.rs `num >= p - 1`); fix: a lead-in ends the names row only when no
    creator of the role follows its names; synthetic; 1
  - LEADINARTICLECONJ — [frontmatter] on article the conjunction is `\qquad` (latex_constructs.pool.ltxml:1079-1080), so
    `\author{Ann Able and Cat Cole \\ with an appendix by Bob Baker and Dan Dorn}` prints "Bob Baker  Dan Dorn" with em
    spaces where the PDF prints "Bob Baker and Dan Dorn" (the names row itself loses its "and" the same way, as Perl);
    fix: the names after a lead-in on its own line carry their printed separator as `_printedbefore`; synthetic; 1
  - LEADINCASE — [frontmatter] title-case "Joint Work With Bob Baker" ("Joint Work" reads as a name before the
    introducer) and a parenthesised amsart lead-in `(with an appendix by Bob Baker)` stay affiliations where the PDF
    prints them under the names; same as base; synthetic; 1
  - LEADINORG — [frontmatter] an organisation whose name reads as a person's after an accepted lead-in becomes an author
    (`\author{A and B \\ in collaboration with Max Planck}`; a bare `\author{A \\ Univ A \\ with Goldman Sachs}`):
    `reads_as_names` cannot tell the two; RED repros `fmw_leadin_organisation_after_collaboration_red`,
    `fmw_leadin_bare_with_company_red`; also "Research collaboration with Goldman Sachs", "Industry collaboration with
    Morgan Stanley"; no witness yet; LONG_TAIL; 1
  - LEADINITALIC — [frontmatter] a lead-in's `before` is plain text, so an italic lead-in (`\emph{based on research in
    collaboration with}`, 2106.10165) renders upright; the markup of the lead-in is lost, its words kept; 1
  - AUTHROWFONT — [frontmatter] article's `\author` is a `tabular` (latex.ltx `\maketitle`), each `\\` row and `\and`
    a new cell, so an unscoped switch ends there; ours carries it on: `Bob Baker\\ \em Univ D\\ Lab E` gives "Lab E"
    italic (pdflatex upright; base the same), `… \em Univ D \and Cy Cole` an italic "Cy Cole". Since EMIT,
    `\itshape Dee Dunn\\ {\em Univ G}` reads "Univ G" upright (pdflatex italic; base italic only by the toggle EMIT
    removed), as do `\em …\\`, `\it …\\` and `\sl`/`\slshape` rows (LaTeX's `\em` tests the slant): 0 of 7,803
    article `\author` blocks without authblk have the shape, 45 have the one EMIT fixes (REV_SMALLREGR); synthetic; 2
  - REVTEXAFFILEM — [frontmatter] revtex4-2 `\affiliation{{\em Univ R}, Town}`: pdflatex sets "Univ R" upright and
    ", Town" italic (revtex sets affiliations italic, so `\em` toggles back), ours the reverse; base the same;
    synthetic; 1
  - ABSGDEFSTORE — [frontmatter] a class `{abstract}` begin code's `\gdef` that the document prints comes out empty:
    `\renewenvironment{abstract}{\gdef\absname{Summary}\small\trivlist\item[…]}{\endtrivlist}` + "called \absname."
    prints "called ." where pdflatex (0 `!`) prints "called Summary." (review RC2T3 part C P1, p2/absnop.tex): the
    replay's store rule (OD #482, `defined_stores` put back empty) takes a class macro for a frontmatter store. Silent
    content loss; TL sapthesis, yathesis, hepthesis, unifith, shtthesis, stb-thesis, usthesis, pittetd gdef in their
    abstract code (review). Same on base; 2
  - REFUSEDBIBDEFS — [frontmatter] a refused class environment's local redefinitions of commands already defined do
    not apply (OD #647 fills only undefined names): rcdj.cls:676-692's bibliography `\author`, `\title`, `\journal`,
    `\year` reach the kernel's, so the last cited author becomes the creator on all 5 rcdj papers (0.8.0: an empty
    creator) and `\journal` adds 7-21 false Journal notes; rcdj's two-argument `\authors` (the real authors) is lost
    on 0.8.0 and main alike. nlin0503018, nlin0302062, nlin0502027; RC_XYNLINVOL_2026-12-20; HARD; 3
  - CJKBOXLINE — [frontmatter] an authblk `\author[1]{\begin{minipage}…Ann Able (\begin{CJK*}…\end{CJK*})\endgraf
    \texttt{ann@x.org}\end{minipage}}`: pdflatex prints the address on a line under the name, ours drops its
    `class="ltx_author_line"` (base had it, from the `\par` the old `{CJK*}` made); the minipage's `\endgraf` is no
    line break of the block (repro
    `class-bindings/author_one_block/authblk_minipage_cjk_name_cut_at_the_parenthesis_red`); 1
  - FMMACROENV — [frontmatter] `\begin` redefined as a macro (atbeginend's and openjournal.cls's shape) around a
    `\newenvironment` inside `\author`: `Error:unexpected:\lx@frontmatterhere Attempt to close boxing group` and an
    open-group Warning, where pdflatex and Perl give none ("Bonny Y. Wang (Wang)1"); the declaration replay
    (emit.rs `declaration_cuts`) counts brace groups, not `\begin`'s `\begingroup` (repro
    `sectioning-frontmatter/author_begin_macro_newenvironment_red`). MED, frontmatter engine; 1
  - SMB1 — Separator meaning B1: engine snapshot; 3
  - SMB2 — Separator meaning B2: contrib helper; 3
  - SMB3 — Separator meaning B3: emitter `before` from the ink; 3
  - SR3 — SR3: the block note keeps _net on the creator route (floor + Warning; SR1 open c); 1
  - P4ENV — an environment's size (`\begin{footnotesize}`, 2506.05954) on no piece of the list it spans (`revtex_affiliation_footnotesize_env_size_lost_red`); 1
  - GAPC — a shown gap mark loses its trailing comma (0704.2093; CL168); 1
  - GAPS — `$^{1,*,**}$` after a name shows `1,∗`, the `∗∗` (the corresponding-author note's) not shown (1507.03321; CL168); 1
  - MSCINFER-LATER — the MSC edition follows the codes (OD #1168) only for the amsart family and amsppt; elsarticle
    `\MSC` (its name "MSC: " drops the year it prints; 1405.7537), svjour `\subclass` "(2000)", informs, compositio
    and iopart `\ams` still print their own year unchecked: each needs its label-year fix through `\lx@msc@infer`; 2
  - COVERNOTEHELD — [frontmatter] a title note printed by the cover now prints twice: the cover's own text already holds
    it (a hand-typed copy, or `\thanks{…}\par\@thanks` in one group, where our `\thanks` keeps the note in a local
    `\def`), or the note belongs to a preamble `\title` that no `\maketitle` ever printed (the PDF shows none). The
    engine has to say which notes the cover printed. Probes `scratch_revPNOTE2/q07.tex`, `q02.tex`, `q05.tex`; 1
  - AGUKPLATE — [frontmatter] agujournal2019 `{keypoints}` after the body began (after a `\section`) goes to the
    frontmatter at the head, where pdflatex prints it in the body (probe kp_after_section; base kept it in place); the
    text before and after it joins into one paragraph. Of 1,039 corpus papers using `{keypoints}`, 3 put it after a
    `\section*`, all still on the title page, where the move loses nothing. Repro
    `class-bindings/agujournal2019_keypoints_after_the_body_began_red`; 1
  - AUTHHSPACENAME — [frontmatter] `\textbf{Yisu Zong \hspace{1cm} Jinjie Shi}` in a tabular author block: two creators,
    but `Warning:unexpected:frontmatter` "writes "Yisu Zong" as its plain text … a name its events don't spell"
    (main alike with the kernel `\author`); 2608.05442, repro `author_gdef_without_author_call_red`; reached by 143 of
    the 700 papers AUTHGDEF changes; 2
  - AUTHANDREADER — [frontmatter] the tabular-as-`\and` rule (`\makebox{\hfill tabular \hfill tabular \hfill}`,
    latex.ltx:17219-17222) and a `\break` between tabulars as a line run only on the raw `\@author` hand-off
    (`split_side_by_side_tabulars`, a token pre-pass: +13 TOKEN_READS, perfect_kernel_batche0 pin 558); the kernel
    `\author` with the same value gives one creator, "Delta Writer" a note. Fix: move both into the author reader's
    separator events and drop the pre-pass. RED repro `author_and_kernel_side_by_side_tabulars_red`. Same reader, two
    more shapes (main and the kernel `\author` alike): stacked author blocks — `\end{tabular}\break\begin{tabular}`,
    `\newline`, `\\[2pt]`, `\par`, `\hfill\break` — give one creator with the second name in an affiliation and a
    `Warning:unexpected:frontmatter` (each block its own author in pdflatex: `\gdef\@author{\begin{tabular}{c}Beta
    Author\\ Gamma University\end{tabular}\break\begin{tabular}{c}Delta Writer\\ Epsilon Institute\end{tabular}}`);
    `~~~~` between side-by-side tabulars (`~` a protected `\nobreakspace`, latex.ltx:9411-9419, no name to match) is
    one creator (the hand-off reads `\vspace` there as a `\vadjust` since r2; the kernel `\author` does not); 2
  - AUTHPLACEHOLDERAPPEND — [frontmatter] a document's `\g@addto@macro\@author{\\ Beta Author}` onto a class's
    placeholder default (`\def\@author{Anonymous Authors\\ Paper under double-blind review}`, no `\author` call)
    hands the whole value: one creator "Anonymous Authors", affiliations "Paper under double-blind review" and "Beta
    Author", 0 W (AUTHGDEF r1 and r2 alike: "Beta" is the document's word and no loaded file's); MAIN1407 no creator
    and `Warning:frontmatter:unclaimed`. A per-token source (the `token-locators` build's `Token::loc`, token.rs:317)
    would hand "Beta Author" alone. Same shape: a class's `\AtBeginDocument{\xdef\@author{Anonymous
    Submission\noexpand\\ Paper ID \paperid}}` with the document's `\def\paperid{4321}` gives the creator "Anonymous
    Submission", affiliation "Paper ID 4321" (keeping only words with a letter would stop this one). Synthetic; 1
  - AUTHOWNSTYWORDS — [frontmatter] a raw `\@author` whose every word an own-directory `.sty` also writes is not handed
    on (0 creators and a Warning, as MAIN1407): the placeholder gate drops the words of every loaded non-document file.
    Trigger: a `.sty` with `\newcommand\noteB[1]{{[Ann Lee: #1]}}`, `\newcommand\noteC[1]{{[Bob Li: #1]}}`,
    `\newcommand\affil{Lunar University}` and the document's `\twoauthors{Ann Lee}{Lunar University}{Bob Li}{Lunar
    University}` (pdflatex: two authors). CJK names suspected (each Han character a word), not probed. Synthetic; 1
  - ABSTOCQUOTE — [frontmatter] `\begin{abstract}Abs.\begin{quote}\tableofcontents\end{quote}\end{abstract}`: the TOC
    goes after the abstract (`float_out_of_frontmatter`) and leaves an empty `ltx:quote` in it, where pdflatex sets the
    contents inside the quote inside the abstract (0 `!`); main and REGTAILST the same; 1
  - ABSQUOTESUBSEC — [frontmatter] a brace-less `\abstract Abs.\begin{quote}\subsection*{Sub}\end{quote}more abs.
    \section{Intro}`: `Error:malformed` `<ltx:subsection>` in `<ltx:quote>` (main 2 Errors, REGTAILST 1; pdflatex 0 `!`);
    the abstract is in an `ltx:_Capture_`, across which `close_quotes_blocking` does not close the quote, and the
    quote's block bridge takes run-in units only (OD #678); 1
  - ABSMULTIHOOK — [frontmatter] every `\abstract{…}` and brace-less `\abstract` queues a `\maybe@end@abstract` in
    `\lx@startsection@hook` and none is removed, so the first copy clears ABSSTARHEAD's one-shot flag and a later copy
    ends the abstract: `\abstract{First.}` then `\abstract{\section*{Abstract} Second.}` gives no abstract and 1 Error
    (main the same; pdflatex 0 `!`). Clearing the flag where the abstract ends, not in the hook, keeps it; 1
  - ABSAPPXSTAR — [frontmatter] after `\appendix`, `\begin{abstract}\section*{Resumo} Texto.\end{abstract}` makes the
    heading an `ltx:appendix`, which the abstract's sectional-block bridge does not take: the abstract closes silently,
    "Abstract" is lost and the next paragraph merges (main the same; pdflatex 0 `!`).
    `sectioning_unit_lands_in_a_block` (document.rs) stopping at `ltx:abstract` would keep it; 1
  - ABSTWOCMD — [frontmatter] of two `\abstract{…}` in an article without `\maketitle`, the first one's text is lost
    (a later command-form abstract replaces an unflushed earlier one); pdflatex prints both; 1
  - ABSSTRUCT — [frontmatter] a structured abstract (`\begin{abstract}\section*{Background} … \section*{Methods} …`)
    keeps only its first starred heading (ABSSTARHEAD); the second, after text, closes the abstract as the 2026-10-18
    rule says, where pdflatex prints all inside; awaiting DG (queue item 6); 1
  - ESPCRCLISTBREAK — [frontmatter] LOW: hep-lat0209111's authors after a `\\` in the list ("G. Schierholz …, and H. Stüben")
    become an affiliation of every author, and their two addresses stand on a nameless creator, as before; 1
  - DMTCSORPHANLINE — [frontmatter] LOW: an institution broken over two lines of `\affiliation`, every author marked 1
    (1804.05105: "Department of Mathematical Sciences\\ Sharif University of Technology"), leaves its second line, which
    the class numbers 2, on a nameless creator; 1
  - DMTCSMARKSEP — [frontmatter] LOW: `\affiliationmark{1;2}`, `{1 2}` or `{1~2}` beside another author's `{2}` leaves
    that author without the line, with no Warning; 0 of 120 papers; 1
  - DMTCSORDINAL — [frontmatter] LOW: "5$^{th}$ Avenue" in an `\affiliation` line gives two false frontmatter Warnings; 1
  - DMTCSNAMEMARK — [frontmatter] LOW: a macro that prints a name and its mark gives the name "Bob2"; 1
  - EMAILTRAILSEP — [frontmatter] LOW: an entry e-mail typed `\url{a@x},` is read as `,` and lost with no Warning when the
    group's e-mails and authors differ in number (`resolver/post.rs:2009`): kluwer with three authors marked 1 and
    `\institute{$^{1}$ Univ One, Oslo\\ email: \url{qq@x.org},\\ email: \url{ww@y.org}}`; llncs keeps both; 1
  - SOLAEMAILORDER — [frontmatter] LOW: 2202.13838's three e-mails on one author come out in another order than printed
    (jajj55, jj, jdotjavaraiah for jajj55, jdotjavaraiah, jj); 1
  - DUPADDRCHECK — [frontmatter] two addresses alike but for their e-mails (`\address[a]{Dept (e-mail: x)}`,
    `\address[b]{Dept (e-mail: y)}`), each placed on its author, raise "Frontmatter content check: … words … missing" with nothing
    missing; elsart too, 35 of 600 ifacconf papers have such a pair (1804.02261, 2412.10522, 2504.07309). An e-mail list in math braces
    (`$\left\{\right.$a, b$\left.\right\}$@x`, 2607.25463) raises a false "more often" and "missing" pair too; 2
  - IFACTYPEDMARKS — [frontmatter] ifacconf names marked by hand (`\author{A$^{*,**}$}`) over labelled addresses no `\author[…]`
    lists: the class numbers them *, **, ***, but the addresses stay where the raw class prints them (2202.13938, 2209.07252,
    2211.05613, 2011.13184, 2312.14030: 5 of 600 papers), and there with †, § for the class's own `\@fnsymbol` (**, ****;
    ifacconf.cls:1654; 2504.07309); 2
  - IFACLOCALMACRO — [frontmatter] a macro defined inside ifacconf's `{frontmatter}` (`\newcommand{\uni}{…}`) is undefined, or
    has its outer value, in an address or a `\thanks`: they are digested after the raw environment's group. Flushing at
    `\endfrontmatter` cures it but gives every title-page element the environment's `\centering`; 0 of 597 papers; 1
  - CORRESMAILTWICE — [frontmatter] LOW: a title-page `\corres{Name \email{…}}` without a mark gives a false content-check
    Warning, "1 … addresses appear … more often than the author blocks print them" (2506.14995, 2305.06482, 2511.23135);
    the e-mail stands once; 1
  - STARRUN — [frontmatter] LOW: the engine gives a note `label={*}` to a name marked `**` (article,
    `\lx@annotate@frontmatter`); the Wiley `\corres` names its authors instead; synthetic; 1
  - CORRESLASTMAIL — [frontmatter] LOW: the e-mail of an unmarked `\corres` goes to the last author where its spelling matches
    no name (1709.08526), even when the line names one author (42 papers of the Wiley population, 103 before); 1
  - ADDRESSMAIL — [frontmatter] LOW: an e-mail in a shared `\address` that matches no name makes a creator without a name
    (2404.18924; elsarticle alike, rule OD #956); 1
  - DEGREEAUTHOR — [frontmatter] LOW: `\author[1]{Julia C. Thome, B.A.*}` makes an author of the degree (`Ph.D.` does not),
    on base too; a `\corres` line under its mark stays on the page (2402.12576), as under `Debski, B.*` (2410.20685); 1
  - MARKSEP — [frontmatter] LOW: a separator typed with a name's mark stays in it: `{\textsuperscript{,*}\orcid{…}}` is
    the mark ",*" (2511.23135), `$^{*,}$` "∗," (2406.06228); 1
  - SELFTITLEMARK — [frontmatter] the title's marks run the author's `\thefootnote`, which sets a footnote and so itself,
    where the class resets `\thefootnote` in `\maketitle` (siuro250211.cls:445; 2611.38461); 1
  - UTF8SLICEAUDIT — [frontmatter] (crash carve-out: a possible panic) a read-only audit of the `str` slices at a
    constant byte index (`&s[..4]`, `&s[1..]`; about 125 sites outside tests) for a multi-byte character at that index:
    the FINDFILEUTF8 sweep cleared every slice at another string's `len()` and every `split_at` (a prefix of the same
    string, or ASCII counted in bytes), not these. Audited safe (FINDFILEUTF8 review, behind an ASCII `starts_with` or a
    token slice): make_index.rs:1392, crossref.rs:1331/1341, make_bibliography.rs:4452, relocate.rs:875,
    email_block_calls.rs:754, title_code.rs:203, graphics.rs:2989. `speaks_for_after_notes` (collaborations.rs:236)
    slices `text` at a prefix of its full `to_lowercase()`, safe only because no `SPEAKS_FOR` phrase holds a `k` (U+212A
    KELVIN SIGN lowercases to ASCII `k`). Tagged `[frontmatter]`: the one fragile site found is the frontmatter
    reader's, over author-written names and affiliations; reach unmeasured.
    Moved 2026-12-22: 0 such panics in run 423 (2.8 M papers); 1
  - AUTHMINIPAGE — [frontmatter] minipages side by side in `\author` put the second author into the first one's affiliation, with a
    Warning (2512.08264's shape); 1
  - TITLEBLOCK2 — [frontmatter] a second contribution's title and authors print as loose text (2208.12250); 1
  - RAWCLASSTITLE — [frontmatter] a class read as itself that sets its own title page prints its placeholders where our `\title`
    keeps the text: 1706.03530's page now prints article-hermes.cls's "Titre de l'article A définir par la commande \title" and
    "ABSTRACT. A définir par la commande \abstract", which the PDF lacks (Errors 10 to 0 since OWNFILE); or its authors as one
    line (2107.13407's article-arxiv.cls, 7 creators; 1808.09392's aamm.cls, 1 of 3); 2
  - SPECFLOOR — [frontmatter] a speculative `\@maketitle` run (sect05.rs ~:5741-5880) pops a stack frame below its own
    start, its rollback fails (state.rs ~:7065-7080, "could not be undone (its groups changed)") and its held errors are
    committed: memoir `\preauthor{\begin{center}\begin{tabular}[t]{c}}` + `\postauthor{\end{tabular}\end{center}}` around
    `\begin{titlingpage}\maketitle\end{titlingpage}` gives 4 Errors (`\end{center}` "Can't close environment center"),
    `\begingroup\maketitle\endgroup` with the tabular alone 2; pdflatex 0 `!`. Fix shape: a floor for speculative runs in
    `pop_stack_frame`. Catalog repro `sectioning-frontmatter/memoir_preauthor_center_speculative_maketitle_red.tex`;
    witness 1101.1702; 1
  - MORIONDFIELDENV — [frontmatter] an environment closed inside a frontmatter field: moriond.sty:13-26 appends
    `\author`/`\address` to `\@aabuffer`, and `\address{Some University \ec}` (`\def\ec{\end{center}}`) closes a
    document-level `\bc` opened before `\author`; stored as a field, the `\end{center}` runs inside the field's box
    ("Attempt to end mode internal_vertical"), 1 Error; pdflatex 0 `!`. Witness hep-ex0405035 (its own moriond.sty; a
    self-contained mimic of the buffer does not reproduce, so no repro is committed); 1
  - TUFTEOWNTITLE — [frontmatter] a document that prints `\thanklesstitle` on a title page of its own shows the title twice (1709.06005); 1
  - BREAKGLUE — [frontmatter] a `\break` in a title joins two words: `for\Huge\break General` is "forGeneral" (1611.00685); 1
  - PRECLASSLOCK-SETTER — [frontmatter] (SALTA2 review 7a and S3: regressions from #1112, accepted with OD #1195) an
    author's setter defined before the class misbehaves now that the lock yields. `\def\title#1{\gdef\mytitle{#1}}` then
    `\documentclass{article}\begin{document}\title{Z}\mytitle` gives 1 Error, `\mytitle` undefined, as Perl (base 0,
    pdflatex "Z"); `\makeatletter\def\title#1{\gdef\@title{PRE: #1}}\makeatother\title{X}` before
    `\documentclass{article}\author{Ann}\begin{document}\maketitle` loses the title with 1 Warning (base
    `<title>X</title>`, pdflatex "PRE: X"; reach 0 of 10k); RED repros
    `macro-state/preclass_lock_setter_internal_after_the_class_red.tex`,
    `macro-state/preclass_lock_setter_called_before_the_class_red.tex`. Cause (SALTA2 review): the restore at the class
    discards the refusal records the base kept; direction: record the refusal per binding consumer; 3
  - OMNT-RESIDUAL — (OMNT landed 2026-11-27: `serves_document_class`, OD #851, guard `perfect_kernel_batchomnt`) left:
    CREATORNOTEORDER, a creator's mark-only note placed before its thanks note (pdflatex: source order; RED
    `creator_notes_keep_their_source_order_red`; 2609.04243 under scrartcl); OMNTSETTLE, the class-load check declines the
    title block for a class-level `\thefootnote`, `\let\thanks\footnote` or a latex.ltx-bodied `\thanks` where pdflatex
    still prints fnsymbol marks (no glyph, the safe side; RED `raw_class_thefootnote_outside_maketitle_keeps_fnsymbol_marks_red`);
    siamonline220329's own `\@fnsymbol` (7 = `\#`, siamonline220329.cls:506-510) vs latex.ltx's (7 = `**`, latex.ltx:10224),
    suspected, no witness; the other `is_document_class` readers (llncs, revtex4*, aastex, svjour/svjour3, iopart, ieeeconf,
    the two-column check) to `serves_document_class` in their own batch with an A/B; one `\fnsymbol` ∥ vs `\@fnsymbol` ‖
    table (1612.04529's 6th mark); `note_document_class_binding` (`ledger.rs:566`) duplicating `stand_in_copy_request`
    (`content.rs:2646`); RED
    `raw_class_own_maketitle_fnsymbol_marks_red` (dmtcs is cured: `dmtcs_body_footnotes_roman_after_maketitle`); 1803.08102's perpage `\c@pchk@footnote` warnings now reached; 3
  - I783P — #783's post-merge author lines (revI783, revI783F; pre-existing unless noted): aistats address rows — Eve East's "Univ E" unclassed while Ann's "Univ A" is classed (77o), a shared one-column aistats address unclassed while two-column ones are; REDs `author_lines_783_center_first_line_red`, `author_lines_783_list_by_order_email_red`, `author_lines_783_declined_email_red`, `author_lines_783_ieee_authorblock_red` (IEEEtran `\IEEEauthorblockA` lines behind the pop-up); 0708.2995's author block shows the Fax line before the e-mail and drops the word "email:"; math0111266's second author "Moreno-Frías, M.A." stays a contact line, not a creator, and "F.J." loses its final dot (base the same); `cluster_cli::browser_render_author_lines` is opt-in (SKIP unless node + playwright-core + Chrome; `LATEXML_BROWSER_TESTS`), so CI enforces only its CSS-string and XML halves; 3
  - UNCW — wordless `\thanks` notes rendered (keyed by their place, as a picture's note), after measuring their real reach (UNC: lexically ≤ ~1,500 arXiv, most expanding to words); 3
  - FMPOST1 — [frontmatter] ASTERISKGLYPH (out of the shared-note campaign's scope, DG 2026-11-16): `Ann Able*\thanks{X}`
    (batchpure guard): pdflatex text `*` then math `∗`; we write the mark-only note `∗` and the counter note `*` (code points
    swapped; both asterisks, one charter key).; 1
  - FMPOST2 — [frontmatter] SCALEBOXGAP (out of the shared-note campaign's scope, DG 2026-11-16): 2412.20504's title
    `\def\RETAKE{R\scalebox{0.8}{E}T\scalebox{0.8}{A}K\scalebox{0.8}{E}}`: pdflatex "RETAKE"; we render "R ET AK E" (inter-box
    gaps).; 3
  - FMPOST3 — [frontmatter] REVALTWARN (out of the shared-note campaign's scope, DG 2026-11-16):
    `fmmarks_revtex_altaffiliation_then_shared_thanks_red`: a spurious content-check Warning for "Univ B" (printed as Ann's
    altaffiliation and the others' affiliation).; 1
  - FMPOST4 — [frontmatter] MARKLEDCELL (out of the shared-note campaign's scope, DG 2026-11-16): `Ann\thanks{X} \and
    \footnotemark[1]Bob Baker` (`ne2i_bare_mark_opening_a_cell_writes_the_block_whole`): pdflatex Bob a name with ∗; we read Bob
    as an affiliation (as at the base).; 3
  - FMPOST5 — [frontmatter] FILL0PT (out of the shared-note campaign's scope, DG 2026-11-16):
    `fmmarks_mark_then_hfill_before_next_red`: a mark beside `\hfill` in a kernel `\and` segment is 0pt-wide only on the class's
    own `\maketitle` (article.cls:181-183); undecided today, waits on T1/SHAUTO. A 2026-12-23 check called it cured; not confirmed
    on main; 3
  - FMPOST6 — [frontmatter] REFMIXSPELL (out of the shared-note campaign's scope, DG 2026-11-16):
    `\IEEEauthorblockN{Ann\IEEEauthorrefmark{1}\IEEEauthorrefmark{2}, Bob\authorrefmark{1}}\IEEEauthorblockA{\authorrefmark{1}Univ
    A}` (revPUREc q1, synthetic): Ann loses Univ A (relocation by mixed spellings; pre-existing). A 2026-12-23 check called it
    cured; MAIN1720 still gives Ann a mark-only note `*,†` and Univ A to Bob alone; 3
  - FMPOST7 — [frontmatter] EMPTYEMPH (out of the shared-note campaign's scope, DG 2026-11-16): a copy cut from
    `\emph{$^{\diamond}$}` leaves an empty `<emph/>` (`drop_emptied_wrappers` handles `text`/`ref` only; cosmetic).; 1
  - FMPOST8 — [frontmatter] ORCIDINNAME (out of the shared-note campaign's scope, DG 2026-11-16): `Ann Able\orcidlink{…}`: the
    `<ref class="ltx_orcid">` sits inside `<personname>`; decide whether an ORCID link is name ink or a contact (P2 of revPURE,
    the raw `\lx@orcidlink{…}` in its `href`/`title`, is gone on main, MRM's `\orcid` with batch WILEYLABEL).; 3
  - FMPOST9 — [frontmatter] SEPONCE (out of the shared-note campaign's scope, DG 2026-11-16): two notes with bodies under one mark
    on one author both render the mark (dropping either loses a link); SEPMULT — footmisc `multiple`'s `\multfootsep` commas are
    not known to the engine.; 3
  - FMPOST10 — [frontmatter] ENDNOTEMARK (silent loss) (out of the shared-note campaign's scope, DG 2026-11-16): 1703.08733: every
    author's `\endnotemark` is missing with no Warning and Efim Zelmanov gets the mark ",,1" (pdflatex "1,2"-style endnote marks
    per author). A 2026-12-23 check called it cured; not confirmed on main; 3
  - FMPOST11 — [frontmatter] AFFILLEGEND (silent loss) (out of the shared-note campaign's scope, DG 2026-11-16): 2201.10988:
    `\affil[$\dag$]{These authors have contributed equally}` appears nowhere in the XML, 0 Warnings; 2606.17809's `\affil[
    ]{\textsuperscript{\textdagger}…}` legend goes to the block, not the names. A 2026-12-23 check called it cured; not confirmed
    on main; 3
  - FMPOST12 — [frontmatter] MARKPAIRS (out of the shared-note campaign's scope, DG 2026-11-16): between names:
    `\textsuperscript{\footnotemark[1]}\footnotemark[2]` gives ∗ to Ann (pdflatex prints it 4pt from Bob) and counts † lost; `Ann
    Able\footnotemark[1] and \qquad \footnotemark[2] \ Bob` counts † lost (revSHGNEXTb, pre-existing, counted).; 3
  - FMPOST13 — [frontmatter] TABCELLAMP (out of the shared-note campaign's scope, DG 2026-11-16): the rehearsal does not read `&`
    cell ends for a `\thefootnote` declaration's scope (MARKSAFEb).; 1
  - FMPOST14 — [frontmatter] SPCONFADDR (out of the shared-note campaign's scope, DG 2026-11-16): 2602.18802: spconf's `\address`
    becomes a document-level `note role="address"`, so the names' `1/2/3` labels are mark-only notes nothing answers. A 2026-12-23
    check called it cured; not confirmed on main; 3
  - FMPOST15 — [frontmatter] CLUMPED (out of the shared-note campaign's scope, DG 2026-11-16): 2511.10879: all authors merged into
    one creator (names, e-mails, `<break/>`s) plus 1 jing error, pre-existing on every binary. A 2026-12-23 check gave it to
    CLASSTITLES (v0.8.1); 3
  - FMPOST16 — [frontmatter] CSSBASE (out of the shared-note campaign's scope, DG 2026-11-16): ar5iv-css: an author block without
    marked notes falls back to the centred layout and its name rows lose the baseline alignment (1807.01940 after MARKSAFEb); an
    IEEE conference 3-author block overflows at 375 px (pre-existing).; 1
  - FMPOST17 — [frontmatter] REVTITLETHANKS (out of the shared-note campaign's scope, DG 2026-11-16): REVTeX title `\thanks`
    contacts are not rendered on the page (FMRG; XML has them). A 2026-12-23 check called it cured; not confirmed on main; 1
  - FMPOST18 — [frontmatter] SHAUTO/T1 (out of the shared-note campaign's scope, DG 2026-11-16): unbound classes' title glyphs
    (geophysics 2006.10886 and 2403.07393, scrartcl 2406.03281, mnras-like hooks) and `\NewCommandCopy` /
    `\global\let\maketitle\relax` wrappers (`fmmarks_own_maketitle_relax_red`, `maketitle_newcommandcopy_wrapper_red`): measure
    from the class's own `\maketitle` replay (T1); after DG's sandbox review. A 2026-12-23 check gave it to CLASSTITLES (v0.8.1);
    3
  - DEPOSITERRDROP — [frontmatter] an Error raised inside a raw class's `\@maketitle` (an alt-only icon, `\faIcon{nosuch}`) drops
    the whole title-page deposit with only an Info line, its words and the Error lost (`run_title_page_deposit`,
    sect05.rs:5819-5830); pdflatex errs once and prints it. Same gate: the `\maketitle` replay, class-setter replays; 1
  - I802R — [post] #802's follow-ups (#865): ~44 whole-document predicate XPaths in latexml_post (`document.rs:1450/1458/1634`,
    `math_processor.rs:209`, `crossref.rs:1863,2079`) and frontmatter `insert.rs`/`relocate.rs` each fail past libxml2's 10M
    node-set cap — reuse `xml::descendant_or_self_elements` / `Document::find_elements`; a no-namespace script XMTok keeps an
    unreferenced id (`math-parse/unparsed_script_token_outside_ltx_namespace_red`); kit `probe.sh` counts only `^Fatal:` at line
    start and passes no `--timeout` (a wallclock Fatal after "(Finalizing..." went uncounted). A 73 MB core XML ends in
    `Fatal:oom:alloc_failed` without a page; 3
  - P4LR — P4b4a's list-cut residuals: a `tabular`'s `\affmark` rows keep the base's owners, Ann all three lines
    (`llncs_institute_macro_marks_tabular_rows_red`); `\textcolor{blue}{$^1$A, $^2$B}`'s second entry loses its colour
    (`llncs_institute_marks_in_textcolor_second_entry_color_red`, S2); 2608.21425's `nancyzhzhai@` e-mail loses its size
    (`llncs_institute_parbox_email_line_keeps_size_red`, the emitter's address cut); Reach (census 2026-11-24): 11/30k ≈
    1023 papers. Checked 2026-12-23: The fix is written and reviewed on the branch `parked/P4LR-r2`; 3
  - P4CRN — P4cR1's residuals: a name's mark in a box with a space lost uncounted
    (`ieee_name_mark_in_spaced_box_lost_uncounted_red`), an unmatched e-mail address on a nameless creator when local
    parts run out of name order (`ieee_email_run_unmatched_address_nameless_red`, 2409.10792, 2410.09414; a ruling
    first), `unanswered_mark_lost`'s wording for a `ref:` mark (revP4cR1). Checked 2026-12-23: A name's mark is cured;
    left is the unmatched e-mail; 3
  - ECRCFURNITURE — [frontmatter] under the ecrc binding the page-head words (`\journalname`, `\runauth`, `\jid`,
    `\jnltitlelogo`) leave with no count (1404.3714: 23 words, 1408.5384: 17, 2003.04565: 16), where the copy path
    counts them (`unclaimed_store`): one Warning per store, as the copy path's, or the page-furniture element; 1
  - RAWCOPERNICUS — [frontmatter] copernicus.cls:493 throws `\received`, `\revised` and `\accepted` away without the
    logo file, as the PDF shows, but FIDELITY_CHARTER §2 keeps authored text: a raw setter that discards its argument
    should hand it to the frontmatter under OmniBus's date roles (1401.8205; about 411 papers of the class); 3
  - BAREABSDEFS — [frontmatter] a definition made in a brace-less `\abstract` is dropped at its end (hep-th9511001,
    Fatal); 2
  - JMLRADDRFIRST — [frontmatter] jmlr2e: an `\addr` typed before the `\name`s it stands over (`\addr U \\ \name A \\ \name B`)
    is a contact of no author (synthetic); 1
  - JMLRANDNAMES — [frontmatter] jmlr2e: in `\name A \and B \\ \name C \\ \addr U`, C is an affiliation (synthetic); 1
  - JMLRMAILDOMAINS — [frontmatter] jmlr2e: an e-mail of several hosts, `\email user@\{a.org, b.org\}`, is cut at its comma
    into authors (2207.07825); 1
  - GEOMSHEAD — [frontmatter] geophysics' `\ms{…}` and "Running head: …", which the manuscript form prints, are not in the
    output (2402.11313); 1
  - LATETITLE — [frontmatter] bullsrsl: a `\title` or `\author` after `\maketitle` enters the title page, where TeX prints
    nothing (synthetic); 1
  - COVERAND — [frontmatter] `\and` in a class's or a document's printing `\author` on a cover prints the word "and" (TeX: a
    new column of the tabular it stands in, an error outside one); 1
  - COVERCHAIN — [frontmatter] inside a cover, `\let\oldauthor\author` over a printing `\author`, then a new `\author` that calls
    it, prints nothing (TeX: the old print and the new one's); 1
  - COVERADDTO — [frontmatter] `\g@addto@macro\titlepage{HEADER}`, and the same on `\endtitlepage`, is ignored on a cover: no
    header, and a footnote counter set back there is not (body note 2, TeX 1); 1
  - COVERTHANKS — [frontmatter] a `\thanks` in a cover's plain text becomes a pubnote without a mark and is not counted (body
    note 1, TeX 2); 1
  - COVERCLOSEREOPEN — [frontmatter] a printing `\author` on a cover that ends the group its call stands in and prints after it runs
    twice (5 errors, a line of the cover lost; no paper known): count it as run when its undo is refused; 1
  - COVERAMSTHANKS — [frontmatter] amsart's `\thanks` in a title or author printed on a cover steps the footnote number (body note 3,
    TeX 2) and shows a mark: only a `\thanks` that steps it in its class should; 1
  - COVERTWOTITLES — [frontmatter] on the second cover with a title, a bare `\footnotemark` in the author misses its text; 1
  - COVEROWNMAKETITLE — [frontmatter] a document's `\renewcommand\maketitle` holding a `{titlepage}` with `\title` and `\author` makes no
    title and no creator; 1
  - FMFIELDEND — [frontmatter] a call that reads to the end of its field is covered to that end (FMCUTREADER part 1). About 10 of
    3,600 papers change, in capitals, italics or a link; needs `block_names` to cut names by tokens in the same batch; 3
  - ABSHEADTWICE — [frontmatter] an own `\maketitle` that prints the abstract leaves a second, empty heading (2201.07245); 1
  - MAILDOTS — [frontmatter] an e-mail address whose dots are a macro loses them or falls apart (math/0411343); 1
  - MARKINBOLD — [frontmatter] `\textbf{Jason Wei$^*$}` loses its mark (2210.11416); 1
  - FOOTNOTECOUNTIN — [frontmatter] a `\footnotemark` read inside a `\footnote` or `\footnotetext` steps the counter before the
    note takes its number: `\footnote{A\footnotemark{}}` numbers the inner mark 1 and the note 2, TeX 2 and 1;
    `\footnotemark\footnotetext{A \footnotemark}` prints text 2 for TeX's 1. Synthetic; 1
  - TITLEUNUSEDPAGE — [frontmatter] an `\@maketitle` that the class's own `\maketitle` never calls is printed, with its counters
    (`\def\@maketitle{UNUSED}\def\maketitle{\@title}`); TeX prints none of it. Synthetic; 1
  - AUTHORLISTLONG — [frontmatter, design, DG] hundreds of authors, each with every affiliation, fill twenty screens before the
    abstract (2203.17187: 347 authors, 20,683 px; an open ar5iv issue): a compact list above a certain length?; 1
  - SETTERBOXES — [frontmatter] a class's box filled by `\title`/`\author` one macro down prints title and names a
    second time, and one filled in the setter itself is emptied with its other words, a masthead line, without a
    message; a rule must tell the call's words from the class's; repros
    `sectioning-frontmatter/replay_title_and_name_boxes_filled_one_macro_down`,
    `replay_box_without_the_calls_text_stays`; a masthead box an `\abstract{…}` fills beside its own is emptied;
    constructed; 2
  - PTEPHYSILENT — [frontmatter] ptephy_v1's first-page line ("Published by Oxford University Press", "Open Access …",
    ptephy_v1.cls:363-364) is dropped without a Warning (276 papers; 1610.06306, 1403.0174, 1704.06407); decide with
    EPTCSNOTE's rule for a class's own text; 1
  - CITEDTITLEREST — [frontmatter] What is left of a class's own title page (OXIDIZED_DESIGN_DIVERGENCES #265), all from
    review, no paper known: (1) a title cited beside a block that takes arguments (`\@maketitle{…}`) prints empty, as
    beside amsart's own block; one path for blocks with and without arguments; (2) a `\thanks` set in the block makes
    two notes; (3) `\ifx\@title\@empty Untitled work` in the block prints; (4) a name `\protected@xdef`ed beside the
    block counts as undefined and drops that text; (5) `\uppercase{…\gdef\UC{\@title}}` ahead of the block prints the
    title again; 2
  - AUTHBLKSYMBOLKEY — [frontmatter] authblk's `\author[1,\dag]{…}` and `\affil[\dag]{…}` (also `$\dag$`,
    `\textdagger`): the entry lands on a nameless author, in every build; `*` as the key works. 12 census papers, e.g.
    1907.04541; 2605.07567 was right in 0.8.0 only because the entry's e-mails named its authors; 1
  - ABSTRACTENDLOCK — [frontmatter] `\abstract` is locked, `\endabstract` is not (sect01.rs): with `\def\abstract{\begin{center}…}` the begin is ignored and the author's end runs. 30 sampled papers save `\endabstract`, none lost text; 1
  - ELSLATETITLE — [frontmatter] elsarticle prints `\title{T \foo}` with a `\foo` defined after `{frontmatter}` as "T F", pdflatex "T": the title is digested late. Synthetic (review probe c04); 1
  - DROPPEDGDEF — [frontmatter] `\def\@maketitle{\foo\gdef\foo{X}…}`: the title page's trial run is dropped with its Error, its `\gdef` stays, so the Error for the undefined `\foo` is never shown. Synthetic (review probe b01); 1
  - ABSTRACTEARLY — [frontmatter] `{abstract}` in the preamble (acmart, ejpecp, cc) is digested where it stands, so a command
    defined after it, before `\begin{document}`, is undefined there (1 Error, a mark); `\title` and `\author` wait for
    `\maketitle`. About 90 of 141 papers with a use before the definition look like this; 2
  - EPTCSTWOLINES — [frontmatter] EPTCS names on two lines before one `\institute` (`A, B,\\ C, D \institute{X}`, 2105.06332 = ar5iv
    350): only the last line's authors get the affiliation. A line ending in a comma goes on (`read_cell`, eptcs_cls.rs); 1
  - COPYDEFAULTPRINTED — [frontmatter] a class copy's default of a field other than title, author and date is shown
    though the class's title page prints none (2606.10622: "© 0000, (copyright holder)"); one question for every
    field, with `\ifx\@empty\X` read as live (`frontmatter/queue.rs hand_copy_frontmatter_defaults`); 2
  - FMCUTREADER — [frontmatter] agn_authors.sty's reader calls itself for each author (`\knownauthors`, `:43`, `:69-90`), and
    the frontmatter scan loses one of them; repros `sectioning-frontmatter/frontmatter_cut_recursive_reader_red.tex` and
    `frontmatter_cut_delimited_reader_red.tex`; 1912.08447, 2008.11631, 2406.19914; part 1 is FMFIELDEND; HARD; 3
  - ACMANONACKS — [ruling] acmart `[anonymous]` leaves `{acks}` out of the PDF (acmart.cls `\if@ACM@anonymous`); ours
    shows it. Keep, or leave out as the class does; 1
  - FMLATELANG — [frontmatter] frontmatter given after `\maketitle` is digested in the language of the document's end:
    llncs `[ngerman,english]{babel}` with a later `\selectlanguage{ngerman}` heads English keywords in German and
    marks the abstract `xml:lang="de"` (0 of 690 llncs papers; llncs's own heading is read at the call). Save
    `\languagename` where a late entry is queued (frontmatter/queue.rs), restore it in `digest_queued_entry`; 1
  - LLNCSTWOKEYWORDS — [frontmatter] of two `\keywords` in llncs (German, then English) the first is lost; 1
  - ACKSINBOX — [frontmatter] acmart's `{acks}` in a table cell or a float is an Error ("not allowed"), as is REVTeX's
    `{acknowledgments}` in the abstract; pdflatex builds both; 1
  - STOPINABSTRACT — [frontmatter] `\stop` inside `{abstract}` with no `\maketitle` gives an empty document on every build
    (pdflatex prints the abstract up to it): the open abstract is dropped when the input ends in it; 1
  - CHAPTERHEADSTORE — a paper's store printed only by its own `\@makechapterhead` (`\def\maketitle{\chapter{\@title}}`,
    the head prints `\@date`, `\@address`, …) is lost with 0 errors: our `\chapter` never runs the paper's head and the
    replayed `\maketitle` reaches it through ours. Perl not run; `\abstract` alone is covered (ABSTRACTORPHAN). Minimal:
    `\documentclass{book}` + `\long\def\address#1{\gdef\my@address{#1}}` + that `\maketitle` and a head printing `\my@address`; 3
  - ABSTRACTWORD — `\newcommand\abstract{abstract nonsense}` used as a word drops the words, and its second use opens an
    abstract that swallows the rest of the paragraph, 0 errors (article on main already, book since LOSTTEXT6). Red:
    `sectioning-frontmatter/paper_abstract_word_macro_is_its_words_red.tex`; 3
  - ABSTRACTOWNHEAD — a paper's own abstract heading other than "Abstract" ("Summary", "Overview") is not printed, and an
    abstract printed in place (inside a chapter) is hoisted to the front (article and report on main already, book and
    scrbook since LOSTTEXT6). Red: `sectioning-frontmatter/paper_abstract_environment_printing_in_place_under_book.tex`; 3
  - ABSTRACTNEVER — a stored abstract nobody prints (`\long\def\abstract#1{\gdef\@abstract{#1}}`, no reader) is emitted
    as the abstract; pdflatex prints nothing (article on main already, book since LOSTTEXT6). Red:
    `sectioning-frontmatter/paper_abstract_store_nobody_prints_red.tex`; 2
  - EADURLLIST — elsarticle and cas-dc print every `\ead[…]{…}` under "URL:", also `\ead[email]{x@y}`, `\ead[]{x@y}` and
    `\ead[label1]{x@y}`; ours are e-mails when the switch says so or the address is one (old elsart's reading, and what a
    reader expects): decide whether to follow the PDF's list; repro `class-bindings/elsarticle_ead_optional_is_a_switch`; 1
  - URLNOSCHEME — `\ead[url]{www.x.org}` gives a relative `href="www.x.org"` (before this batch too); 1
  - KEYWORDINNERENV — an environment that reads its own body inside elsarticle's `{keyword}` (environ's `\NewEnviron`,
    `comment`'s `\excludecomment`): 1-2 Errors and a keyword lost or leaked where pdflatex is clean; fix with
    KEYWORDNOEND (the reader must step over inner environments); 1
  - OPENMOSSAFFIL — [frontmatter] openmoss.cls: `\affil`, `\authormark`, `\authornote` are not read; 2606.07639 prints
    "Affiliation: [" twice, the institutions as text, and loses its legend ("Project Leader", "Core
    Contributor"); 1
  - HANDTITLERULE — [frontmatter] a title the document prints itself (no `\maketitle`) is recognised only when no
    `\hrule` stands over it: with `\toptitlebar` the abstract comes out above the title
    (`frontmatter/titlepage_layout.rs`; red file `red_tests/HANDTITLERULE`; 2208.14580, 2106.10529; mlsys20xx.sty
    in 9 papers and about 15 ICML workshop styles under names no binding has); 1
  - ABSTRACTINPUT — [frontmatter] a heading inside an environment inside the abstract whose `\end` lies in a file
    `\input` after the heading gives 2 Errors and moves the abstract's tail (Rust-only; Perl clean); the cure (an
    `\input` ahead makes the look-ahead undecided) keeps a never-closed abstract open; reach unknown; DG queue 90;
    `RC_AUDIT_C6C8C9`; 3
  - KLUWEROPENING — [frontmatter] crckapb (Kluwer proceedings: `\begin{opening}\title…\author…\institute…\end{opening}`,
    no `\maketitle`): every author name is lost with 0 Errors and no frontmatter Warning (cond-mat0007279, astro-ph0005479,
    cond-mat0210125, gr-qc9803005; the same on 0.8.0; 7 of the 30k census draw). The class re-lets `\author` to an
    accumulating store inside `\opening` (crckapb.sty:1216-1222, :1267) and sets the names in a box (:1340); the unclaimed-
    store check runs only where a title page is made (`title_page_check.rs:470-475`). First a root cause (the refused
    `\chapter` or the box), then the check at `\end{document}` for a document with no title page; `ADV10_FRONT` probe 2; 3
  - AUMK — answered marks hidden on both sides: the kernel `\author` whose own lines answer its names' marks (`kernel_author_lines_answered_marks_hidden_red`, as Perl), its authblk sibling (`authblk_author_line_answers_one_mark_red`), authblk's own `\author[1]`/`\affil[1]` generated marks dropped (`authblk_labelled_marks_dropped_red`, as Perl) (P4b2b, revP4b2b); llncs `\inst` names whose marks a macro prints hide the institute's marks too (`llncs_inst_names_macro_marked_institute_marks_hidden_red`; P4b4a: 1803.02579, 2201.04974, and CL166's seven: 0807.2091, hep-th0502229, 2412.12966, 0706.0112, 0803.2400, 0808.1862, 2508.08560's name marks); 3
  - TITLEPAGENEWCMDSLIDES — [frontmatter] a class over `slides` whose `\maketitle` `\newcommand`s `\@maketitle` still
    loses its page (0.8.0 kept it; `Warning:frontmatter:unclaimed_store`): slides.cls defines no `\@maketitle` at all,
    and its binding records nothing. Fix: a record of `slides_cls.rs` that `no_title_block_here` reads. No paper seen; 1

## 7. Bibliography and cross-references

Citations (natbib, biblatex, amsrefs, .bst), bibliography lists, labels and `\ref`/cleveref/zref, the counters behind references, indexes.

  - A2 — Fidelity audit round 2: the title-`\cite` tooltip (12); 1
  - BSTN — `elsarticle-num` has no row in `lookup_bibstyle_params`: its list alphabetical where pdflatex lists by citation (`index-bib/elsarticle_num_lists_by_citation_red`; revGA3); 1
  - JURS — post's numeric gate: an author-year list under an unsorted `.bst` stays alphabetical (`index-bib/jurunsrt_lists_by_citation_red`; drop the gate); 1
  - BURL — `style_prints_urls`, post's last bibstyle-name list (fence pin 5): the engine writes the url fact on the node (GA3); 1
  - LBIB — the kernel `\bibitem` label path by `\NAT@ifcmd`: read whether `\@lbibitem` hands `#1` to `\bibcite` or runs it (`index-bib/lbibitem_parses_its_label_red`; GA5: acl2012/2015 refute the meaning test); 3
  - ACLB — acl's `\@lbibitem` prints a `[label]` at the entry where pdflatex prints none, Perl too (`index-bib/acl_lbibitem_prints_no_label_red`); 1
  - PBLX — post's `biblatex`-prefix test in `make_bibliography.rs`, uncounted by F1 (a post-crate fence); the easy `\ver@` debts `dgruyter_sty.rs:27`, `njdnatbib_sty.rs:59`, `ws_rv_har_sty.rs:22` → `class_loaded`, and `\lx@record@provided` (a query's `\relax` stops the version being recorded) (F14); 1
  - FRAG — Fragid parity open items 1-4; 3
  - R6 — `Collector::rescan` for generated backmatter; 3
  - HYPREFSTEPRES — (HYPREFSTEP review, pre-existing) a `\label` after a bare or typed `\refstepcounter{myc}` under
    cleveref attaches to the last labelled object ("lemma 1", pdflatex "mything 1"/"mything 2";
    `package-bindings/cleveref_label_after_bare_refstepcounter_red.tex`); our `hyperref/fixcleveref` plug wraps only
    `\cref@old@refstepcounter`, where hyperref's sits on the kernel's `refstepcounter` socket and also covers
    `\@kernel@refstepcounter` callers (`\@thm`, latex.ltx:17197; `\H@refstepcounter`), hidden today by the cleveref
    binding's native label typing; 2
  - CREFOLDPLUG — (ruling needed) our plug sets the label data for every cleveref copy, where pdflatex's first aid works
    only for v0.21.4 and stops on an undefined `\firstaid@cref@updatelabeldata` for any other
    (latex2e-first-aid-for-external-files.ltx:194, 238-247; v0.19 with hyperref first: pdflatex 2 `!`, ours 0 Errors; OD
    #1100): an unrecorded surpass under the "Error where TeX errs" rule; 1
  - CURCTRA — aliascnt: `\@currentcounter` gets the root counter (`thm`) where latex.ltx gives the alias (`lem`) (`latexml_core/src/binding/counter/dialect.rs:1150-1162`: when `is_counter_alias(ctype)`, define from `ctype`; pdflatex `[a:thm][b:lem]`, ours `[a:thm][b:thm]`); llncs `\@spothm` same path; readers zref-counter and zref-clever's type; NITs: `ExplodeText!` makes `@` catcode other where `\edef` keeps it a letter (`\ifx` on `ALG@line`-like names), the repro headers cite unbtex.cls:485-493 where the `\AddToHook{label}` is at :495 (revCURCTR); 1
  - IDXSTARPART — an index entry inside a `\chapter*` of a book with parts reads its locator as "Part I" (Perl alike;
    Nasser workflow check 2026-11-25, drained repro `idx_unnumbered_chapter_tag`); 1
  - BIBLISTRES — (BIBITEMLABEL2 review, all pre-existing; base the same or worse) thebibliography residuals: asl
    citations print their keys ("[Ku:Book]" where the PDF prints "[Woo10A]"; 1005.4193, 0907.5495, 2108.03574) and a
    custom `\my@lbibitem` writing `\bibcite` leaves its cites unresolved (1211.3435 "[Oseledets]", PDF "[Os]");
    emulateapj's `\def\@biblabel#1{\relax}` entries get [1], [2] where the PDF prints none (1503.02542); mnras prints
    labels 1/2/3 and "[1]" cites where the PDF has none and "(1)"; a bare `\item` after natbib's `\bibitem` is [2],
    pdflatex [1]; math in a tag label is upright text and `\color` in it is lost (1609.04957, 2402.14816; lists alike);
    a bibblock keeps the label's trailing space where `\@item` ends in `\ignorespaces`; 2108.03574 gains stray
    asl-internal entries; 1
  - FOOTINBIB — REVTeX 4.1/4.2 with aps/aip/sor/aapm and numeric citations moves footnotes into the bibliography (`footinbib`,
    default on: aps4-1.rtx:612, aps4-2.rtx:649; `\make@footnote@endnote` revtex4-1.cls:7231-7239 makes `\footnote` a `\cite{Note<n>}`);
    Perl ignores the option (revtex4-1.cls.ltxml:27), so the text is printed TWICE — a footnote and the `.bbl`'s Note entry
    (PERL-ORIGIN, silent). ~207/30k (1512.02132). DG to choose: follow TeX (the footnote becomes a cite of its note) or keep the
    footnote and drop the Note bibitem; fix plan in `agent_reports/BRIEF_RC_FOOTINBIB_2026-11-27.md`'s root-causer report (MED; only
    when the bibliography comes from the `.bbl`). RED `class-bindings/revtex_footinbib_prints_a_footnote_once_red`; 3
  - NATBIBRES — residuals of the natbib apalike-label fix (OD #1161; review 2026-11-24). (a) An authoryear label with an
    empty author, `\bibitem[, 1998]{l}`, prints the key as the author: "(l, 1998)" / "l (1998)", where pdflatex prints "(, 1998)" /
    "(1998)". It is the general fallback for an entry with no authors; synthetic, with no corpus witness; RED repro first.
    (b) A `(year)` label with no closing `)` at depth 0 repeats the year text as the full authors (`rest_idx` stays after the
    `(`); Perl writes no full authors there. Read from the code, not probed. (c) `[{Maes}(1995)]` keeps its braces on the
    author and year, where TeX strips them; nothing visible; 1
  - COUNTERCHAIN-ADDTORESET — [xref] (COUNTERCHAIN leftover, OD #1174, KPE #1349) aliasctr's `\@addtoreset` alias-following is not
    ported; 1
  - COUNTERCHAIN-JMLRTHEO — [xref] (COUNTERCHAIN leftover, OD #1174, KPE #1349) a paper-local jmlr2e.sty copy's
    `\newcounter{theo}` is not read by the binding, so `numberlike=theo` warns (2105.04240, 2107.02579). Options: keep the honest
    Warning (copy routing decides), or the binding defines `theo`; 1
  - COUNTERCHAIN-IFDEFINABLE — [xref] (COUNTERCHAIN leftover, OD #1174, KPE #1349) `\@ifdefinable` on an existing `\count`
    register passes where pdflatex errs "Command \c@lemma already defined"; minimal input thmtools + aliascnt +
    `\newaliascnt{lemma}{theorem}\newtheorem{lemma}[lemma]{L}`. Kernel; compare the v0.8.1 row IFDEFINABLENEVERASKED first; 1
  - COUNTERCHAIN-RAWSTEP — [xref] (COUNTERCHAIN leftover, OD #1174, KPE #1349) 1809.01129's `appendixlemma` steps with a raw
    `\refstepcounter{lemmacnt}\label`, which lands on the section (main the same); 1
  - SBX419A-O2 — a bib field the `.bst` never prints but LaTeXML digests as TeX still errs on a control character where
    pdflatex is clean: `eprint` (`\bib@field@default@eprint` → `\bib@@field{ltx:bib-links}`; `eprint={2001.0<U+0002>12}`
    under plain.bst: pdflatex 0 E, ours 1 E) and a `\url{…}` inside `howpublished`/`note` (bibtex.rs `copy_balanced_group`).
    Extend OXIDIZED_DESIGN_DIVERGENCES #1177's Cc drop to fields read as TeX that no `.bst` prints, or keep the Error; 1
  - BIBTITLE-C0 — a C0 control in a bib `title` (U+0002) gives 0 Errors and prints Θ (OT1 slot 2) where pdflatex errs
    ("Unicode character ^^B"); older than OXIDIZED_DESIGN_DIVERGENCES #1177, which leaves non-identifier fields to TeX; 1
  - NATBIBPOSTNOTE — (THEAPA review, 2026-11-28) natbib textual citations repeat a post-note on every key: `\citet[p.~5]{a,b}` →
    "Smith et al. (2001, p. 5); Roe (1999, p. 5)" where pdflatex prints "Smith et al. (2001); Roe (1999, p. 5)"; Perl the same
    (KPE #1358); theapa's `\citeA[q]{a,b}` inherits it; census the shape before ranking; 1
  - LONGNAMESFIRST — (THEAPA review) natbib's `longnamesfirst` is a no-op (`natbib_sty.rs` :614): the first citation of a key
    should print the full author list (fixes theapa's first-cite full names, apacite and natbib together); census first; 3
  - THEAPAAND — (THEAPA review; Gemini THEAPA.1, verified by the writer) theapa/apacite textual citations (`\citeA`, `\citeS`,
    `\citeauthor`) print the bibliography label's "&" where pdflatex prints "and" (theapa.sty:259/305/347 `\def\BBA{\BBAB}`): the
    author label is built once, in the bibliography. Options: (a) a textual-author variant on the entry, (b) re-read it at the
    citation; OD #1182 records it; 3
  - AMSREFSLABELS — amsrefs label styles are ignored: the package's `[alphabetic]`, a starred list's `labels=` and `prefix=`
    (pdflatex "[Doe00]", "[B2]"; ours "[1]", "[2]"; `alphabetic`/`shortalphabetic` at amsrefs.sty:1113, :1121; 1410.4173; the
    `06_cluster_bibliography` amsrefs fixture, whose comment still names AMSREFSALPHA); map them to the bibliography's citation
    style and add a label prefix to the HTML bibliography step (a medium batch with a census; 2402.14969 loads `[alphabetic]` and
    overrides it with `labels={numeric}`); 2
  - CITEAYSEP — (CITEEMPTYKEY review r2) a hand-set natbib aysep outside `()[]{}<>,;` leaks into a key-less cite in the
    post XML, JATS, TEI and HTML: `\setcitestyle{aysep={:}}` then `\citep{}` gives "(: )", `\citep[see][p.~2]{}`
    "(see : , p.~2)" (pdflatex "()", "(see , p. 2)"; base matched in the post XML). No TeX Live style sets such an
    aysep. Fix: natbib's binding passes an empty aysep phrase when the key list is blank (natbib.sty prints it only
    inside its key loop); 1
  - CITEDELIMNOTE — (CITEEMPTYKEY review r2) a key-less cite whose note is only delimiters or equals a custom
    separator is emptied: `\citep[][;]{}`, `[][()]`, and `\citep[][and]{}` under `citesep={ and }` (pdflatex
    "(, ;)", "(, and)"; base kept them in the post XML). Fix in the binding, which knows whether a note was given; 1
  - CITEKERNELEMPTY — `\cite[p.~2]{}` prints "[, p. 2]" with no message; pdflatex prints "[?, p. 2]" and warns
    "Citation `' undefined"; `\cite{}` is empty where pdflatex prints "[?]"; 1
  - AMSREFSDUPKEY — a `\bib` key given twice keeps one entry silently (E=0 W=0), at the first copy's position with the
    last copy's data; TeX prints both and warns `Duplicate \bib key`. Probe
    `scratch_revAMSREFSORDER/src/p09_dupkey.tex`; 1
  - NAMECREFEMPTY — `\namecref{f}` of a target whose type name typesets nothing shows "1 C" in the HTML (post
    crossref.rs:878-900 title-chain fallback) where pdflatex prints nothing; base the same. Probes
    `scratch_revCREFTAGDEFER/p/v_emptyerr.tex`, `w_empty.tex`; 1
  - HARVARDCITE — (DG 2026-12-05: a row, no new binding now) under harvard.sty (and the iucr/iucrjournals classes
    that load it) every citation prints its raw key with 0 Errors: harvard.sty loads raw and its `\harvarditem` gives
    keyless bibitems; Perl has no binding either. Witnesses 2504.07452, 2505.20965, 1705.06121, 1707.09045, 2012.04247,
    2209.09581 (39-66 citations lost each); reach about 12 of 30k. A thin binding would sit on natbib's reader
    (`agent_reports/ADV_NEXTBATCH5_2026-12-05.md` pick 4); 2
  - IJCAIRAWCLASS — a paper's own class that `\RequirePackage{ijcai21}` with the paper's ijcai21.sty beside it reads
    the raw style: every citation prints "?" with "Citation undefined" Warnings, where pdflatex prints "Linke et al.
    [2019]" (base the same). Probe `scratch_revIJCAICITEFORM/p/r4c_class.tex` with `p/myijcai.cls`; 1
  - IJCAIBIBLABEL — the bibliography labels read "Linke et al. (2019)" (or "Linke and Ady [2020]" under `named`) where
    IJCAI's `\@biblabel` prints "[Linke and Ady, 2020]" (ijcai21.sty:317); 2505.14566. Fix in natbib's `\NAT@wrout`.
    Probes `scratch_revIJCAICITEFORM/p/r1_forms.tex`, `p3/r3_named.tex`; 1
  - NATBIBRENEWCITET — a document's `\renewcommand{\citet}` under natbib is dropped with only an Info where pdflatex
    prints the document's definition (natbib's lock; the analogue of BLXOWNCITET). Probe
    `scratch_revIJCAICITEFORM/p/r4a_nonijcai.tex`; 1
  - BLXCITETMULTI — a textual citation's final conjunction (biblatex.def:115-121 `\textcitedelim`): `\textcite{k,m}`,
    `\citet{k,m}`, `\textcites{k}{m}` in every style print "Adams [1], Brown [2]" where pdflatex prints "Adams [1] and
    Brown [2]", and ", and" before the last of three or more. The non-final "," is given (repros
    `index-bib/biblatex_textcitedelim_alphabetic.tex`, `biblatex_textcites_authoryear.tex`); the "and" needs a
    final-separator attribute the post processor does not have. Also the verbose styles' ";" case (biblatex.def:115-121
    switches to ";" when the language has `\finalandsemicolon` and a cited name list has more than two names):
    `\textcite{q,m,n}` under verbose, q with three authors, pdflatex "Evans, Fox, and Gold; Brown and Dean; and Cole",
    ours ",". Pre-existing; 1
  - BLXTEXTCITESNONAY — under numeric or alphabetic, `\textcites{k}{m}{n}` prints "[1, 2, 3]" without the names;
    pdflatex prints "Adams [1], Brown and Dean [2], and Cole [3]". Content loss, pre-existing; 1
  - BLXMAXCITENAMES — under authoryear a three-author `\textcite` prints "Evans et al. (2004)" where pdflatex prints
    "Evans, Fox, and Gold (2004)" (maxcitenames). Content loss, pre-existing; 1
  - BLXDELIMFMTUSE — a document's `\DeclareDelimFormat` for `nameyeardelim`, `finalnamedelim` or `postnotedelim` is
    now defined but never printed: pdflatex "Brown & Dean, 2002: p. 3", ours "Brown and Dean, 2002, p. 3".
    Pre-existing; 1
  - BLXCHICAGOAD — `style=chicago-authordate` renders numeric labels "[1; 2]" where pdflatex prints "Adams; Brown and
    Dean". Pre-existing; 1
  - CREFSORTCOMPRESS — a `\cref` list keeps the document's order and every number: `\cref{fig:c,fig:a,fig:b}` prints
    "figs. 3, 1 and 2" where cleveref (default `sort`, `compress`, cleveref.sty:3794-3797) prints "figs. 1 to 3", and
    `\cref{fig:b,fig:a}` "figs. 2 and 1" for "figs. 1 and 2", and a repeated label is printed twice (`\Cref{eq:a,eq:a}`
    "Equations (1) and (1)" for "Equation (1)"); needs the targets' counter values and prefixes at `settle_cref_lists`
    (sect11.rs); `\cref@currentlabel` now carries pdflatex's prefixes for the kernel steps (REFSTEPCAT); 1
  - CREFCONJFONT — a list over two types whose conjunctions are not text (`\renewcommand\crefpairgroupconjunction{
    \textbf{with} }` after `\begin{document}`, then `\cref{eq:a,fig:a}`) is not grouped, "eqs. (1) and 1" where
    cleveref prints "eq. (1) with fig. 1" (`settle_cref_lists` reads a conjunction's text from its definition); and in
    a list of one type the reference after a font conjunction lands inside the font's `ltx:text`; base the same; 1
  - CREFMATHLIST — a list over two types in math (`$a\overset{\cref{eq:a,fig:a}}{=}b$`) prints "eqs. (1) and 1" where
    cleveref prints "eq. (1) and fig. 1": `cref_multi` groups no list in math; base the same; 1
  - CREFSAMETYPE — `\crefname{table}{fig.}{figs.}` + `\Crefname{table}{Figure}{Figures}`, then `\cref{fig:a,tab:a}`
    prints "figs. 1 and 1" where cleveref prints "fig. 1 and fig. 1": cleveref compares the types' `\cref` formats
    (`\cref@isrefsametype`, cleveref.sty:527-559), `record_cref_types` (sect11.rs) their names; base the same; 1
  - CREFTHMSHARED — `\newtheorem{lemma}[theorem]{Lemma}`: `\cref{lem:a}` prints "lemma 2" where cleveref prints "theorem 2"
    (the shared counter's type), so `\cref{thm:a,lem:a}` prints "theorem 1 and lemma 2" for "theorems 1 and 2"; base
    "theorems 1 and 2" by the first type only. Repro `zref_clever_kinds_matrix.tex` row Rlem (RED); the guard's comments say
    CREFSHARED; 1
  - CREFAPPENDIXTYPE — `\appendix\section{App}\label{app:a}`: `\cref{app:a}` prints "appendix A" where TL 2025 pdflatex
    prints "section A" (cleveref.sty:176-225's `\refstepcounter` patch no longer takes), so `\cref{sec:a,app:a}` prints
    "section 1 and appendix A" for "sections 1 and A" (base "sections 1 and A", by the first type only). Repro
    `zref_clever_kinds_matrix.tex` row Rapp (RED); the guard's comments say CREFAPPENDIX
    (`perfect_kernel_batchzrefclever.rs:423`, `zref_clever_kinds_matrix.tex:22`); 1
  - SCICITEREF — legacy-TL (2209.13209): TL 2025 nameref.sty:352-359 redeclares `\Ref` at begin-document (hyperref
    ≥ 2022-05-13), so a paper's `\def\Ref{Ref.~}` after hyperref is lost and `\Ref \citenum{a}` takes `\citenum` as
    its label; pdflatex TL 2025 errs too (11 `!` on the repro), the author's PDF predates it. Repro (needs the
    paper's own scicite.sty beside it; TL has none): `\documentclass{article}\usepackage{scicite}
    \usepackage{hyperref}\def\Ref{Ref.~}\begin{document}See \Ref \citenum{a}.\begin{thebibliography}{9}\bibitem{a}
    A.\end{thebibliography}\end{document}`; fix: a year-conditioned nameref, not a scicite patch; 2
  - PAGEREFREFNUM — [xref] (issue 1253) `\pageref` prints the target's refnum, not its page: `\begin{equation} a
    \tag{$\ast$}\label{e} \end{equation} \pageref{e}` gives "∗" (the base and Perl "∗ ‣ 1"; the core writes the same
    `<ref labelref>` as `\ref`); pdflatex prints the page, "1". Pre-existing; every `\pageref` takes this path; 1
  - YESNUMLABEL — [xref] (pre-existing; now also `{eqalignno*}`) `\yesnumber[x]\label{k}` makes `\ref{k}` print `x`,
    where equations.sty's `\@yesnumber` sets `\theequation` only inside `\make@eqnnum` and `\@currentlabel` keeps the
    counter: `\begin{eqnarray*} a&=&b\\ c&=&d \yesnumber[**]\label{s}\\ e&=&f \yesnumber\label{t}\end{eqnarray*}`
    `\ref{s}, \ref{t}`: pdflatex "1, 1", ours "**, 1" (`\lx@equation@settag` hands the label the hard tag);
    unmeasured; 1
  - SHOWNREFNUM — [xref] (issue 1253) a `\ref` to a target that steps no counter prints its shown tag and its parent's
    number: an itemize item ("• ‣ 1"), an `\item[+]` or `\item[$\ast$]` in any list ("+ ‣ 1"); pdflatex prints
    `\@currentlabel`, the enclosing number alone ("1"). Same in Perl. Scan marks the entry `refnum:shown` (OD #1267);
    options: print the parent's content alone (faithful; `\item[(a)]\label` then prints "1" where ours and Perl print
    "(a)"), or keep. enumitem's itemize labels (`[label=$\diamond$]`, `itemize*`, `\setlist[itemize]`, a
    `\newlist{…}{itemize}`) alike ("⋄ ‣ 1"). Repro row F of `cross-references/symbol_reference_prints_its_tag_alone`,
    `cross-references/itemize_label_reference_keeps_the_enclosing_number`; unmeasured; 1
  - TAGEMPTYREFNUM — [xref] (issue 1253) `\tag{}` emits no `role="refnum"` tag, so `\ref` prints the shown "()" and
    the parent's number ("() ‣ 1", `\eqref` "(() ‣ 1)"); pdflatex "" and "()". Same in Perl; unmeasured; 1
  - TAGRULEREF — [xref] (issue 1253) `\tag{\rule{1ex}{1ex}}`: Scan stores a tag whose markup has no text as empty text
    (scan.rs `has_markup`; Perl keeps the node, Scan.pm:269), so `\ref` prints the parent's "1"; pdflatex prints the
    rule; unmeasured; 1
  - NAVREFTEXT — [xref] (issue 1253) a split page's next/previous link to a section whose title has no letter or
    digit prints the title alone ("†"), where the base and Perl print "† ‣ 2 +"; the tooltip "In 2 +" keeps the
    context (OD #1267). No TeX counterpart; keep, or restore the parent context for `rel` links only. Repro
    `cross-references/symbol_title_in_the_contents_and_navigation`; unmeasured; 1
  - LISTCTRSYMREF — [xref] (issue 1253) a `\list` with `\usecounter` steps its counter, but Scan's itemize rule (OD
    #1267) cannot see it: `\newcounter{foo}\renewcommand\thefoo{\fnsymbol{foo}}`, then
    `\begin{list}{\thefoo}{\usecounter{foo}}\item a\label{l}` and `\ref{l}` print "* ‣ 1" (base and Perl the same);
    pdflatex prints "∗". The fix needs an engine-side marker of the counter `RefStepItemCounter` stepped;
    unmeasured; 1
  - YEARLETTERMERGE — [natbib] a same-author year-letter run after another year of that author is not merged:
    `\usepackage{natbib}` `\citep{k04,k08a,k08b}` (Knebe 2004, 2008a, 2008b) prints "(Knebe et al., 2004, 2008a,
    2008b)" where natbib's year merge gives "(Knebe et al., 2004, 2008a,b)" (pdflatex; 1006.0775). Minimal input: three author-year
    `\bibitem`s of one author, years 2004, 2008{\natexlab{a}}, 2008{\natexlab{b}}, cited together; 2
  - NATBIB — #123 (DG 2026-11-15): faithful to pdflatex's decision boundary — the citation mode decided ONCE, as early as our stages allow, and recorded as metadata (an XML attribute or a processing instruction) where post-processing needs it; replaces the per-cite post-pass (crossref.rs:2182 `make_bibcite`) — post-cutoff code target; 3
  - RB1h — RB1's hyperref condition; 1
  - NOFILESCITEAFTER — [xref] under `\nofiles`, a label cited after its `\bibitem` is expanded at the `\cite` (OD
    #1212), so a macro that died with the `.bbl`'s group errs there (`\etalchar` defined in a `{\small …}` group;
    `\def\etal` inside `thebibliography`, cited again in an appendix) and a macro redefined in between prints the new
    text with no message (`\yr` changed after the `\bibitem`: "Ding(1999)" where the entry says "Ding(2002)"); pdflatex
    prints "?" and 0 errors. Fix: still expand at the `\bibitem`, leaving unexpanded any command undefined there. No
    corpus reach (6 of the 8 census `\nofiles` papers with macro labels byte-identical). Probes `scratch_revRUN423C/p/`
    r08, q02, q04; 1
  - PRINTLISTPANEL — [xref] (PRINTCONTENTS review R2-B1) a float whose caption sits in a minipage inside a tabular cell
    (the side-by-side layout) never joins `\printlist`: the panel's open-list record is dropped before
    `adopt_box_caption` sets its `inlist` (`titletoc_sty.rs` ~:94-108); pdflatex lists both captions. Fix: pass the
    pending mark up until an element that can hold a caption has its `inlist`; probe
    `scratch_revPRINTCONTENTS2/q/s4_tabular.tex`; 1
  - BAENUMREF — [xref] `\label` in a `\BAenum` row: `\ref` prints nothing, the number is lost (the row carries none);
    pdflatex "Row 1."; 1
  - CITELABELS — [xref] CITEWIDTH's second part: the real labels, with compressed ranges, once `\b@<key>` is filled; 3
  - SHOWONLYREFS — [xref] mathtools' `showonlyrefs` and autonum: rows no reference names still take numbers; 3
  - BLXBBLGROUP — [index-bib] biblatex reads the `.bbl` data in `\blx@bblinput`'s group and prints the entries outside
    it; ours prints them inside, so a local setting there (or `{\small\printbibliography}`) reaches the entries; synthetic; 1
  - BIBCITEWRITER — [xref] a paper's own `\@lbibitem` of any other shape: run the writer itself to learn its record; 2
  - BIBCITESWITCH — [xref] trust a switch the source never sets after `\begin{document}`: cs0501032's `\ifConf` list and
    its `.bbl` disagree, and 16 citations print "?" where TeX prints the `.bbl`'s label; 1
  - BIBCITEOWNHEAD — [xref] a paper's own `\newcommand\bi[2]{\bibitem[#1]{#2}}`: `\bi{X}{a}` after `\bibitem[Old]{a}`
    prints "Old" with no Warning, pdflatex "X"; synthetic; 1
  - SUBTABLEINFIG — [xref] a `{subtable}` in a `{figure}` counts as a table: where the two numbers differ, the next figure
    is one too high (TeX 1, ours 2); 1
  - APPXREFNAME — [xref] new_tlp.cls:289 and svepjc3.clo:321 put the name in `\thesection`: `\ref` prints "Appendix A",
    ours "A" (2401.16124, 2203.00467); 1
  - MKTITLELABEL — [xref] a `\label` right after `\maketitle` in svmult: TeX the chapter number, ours none (synthetic); 0
  - BIBCEUNDERSCORE — [bib] a `.bbl` title's `\ce{YBa2Cu3O_{6+$\delta$}}` reaches mhchem as `O\_{6+$\delta$}` (the field's `_`
    made data, OD #74), so mhchem's script is lost and the `$` errs. Minimal: a biblatex `\field{title}` with it; fix: no
    `_` escape in `\ce`'s argument. Witness 2412.14534 (2 Errors); 1
  - SUBDIRNATBIB — [xref] `\usepackage{sty/natbib}` with a shipped natbib prints "?" for every citation; pdflatex prints them; 2
  - CHICAGOCITE — [bib] chicago.sty and apalike.sty print "[Brill 1992, Brill 1994]", pdflatex "(Brill 1992; Brill 1994)";
    about 25 in 30,000 papers; not diagnosed; 1
  - TUFTECITECOUNT — [xref] a `\cite` that is a numbered margin note in the PDF is an inline citation in ours, and later notes number 1 to 3 low (2608.03496); 1
  - CITESEAM — [bib] outside natbib the lock belongs on `\@citex`, not on `\cite`: a style's own `\cite` then runs as
    TeX and each command prints its own form of the label; simulated on 28 papers 6 better, 17 equal, 5 worse
    (1106.6088 0908.0813 1703.08365 1312.2098 cond-mat0011295); hostile tests before a design; 5
  - STARTTOCENTRY — [xref] `\addcontentsline{<ext>}{<type>}{…}` outside a float marks the enclosing unit
    `inlist="<ext>"` (Perl latex_constructs.pool.ltxml:756, sect04.rs), so a list only `\addcontentsline` fills would
    list the sections: tocloft's `\newlistof` (`\listofexample` with `\addcontentsline{exp}{example}{…}`; pdflatex "1
    First example 1") stays absent (OXIDIZED_DESIGN_DIVERGENCES #1241), memoir's `\newlistof` with
    `\addcontentsline{exa}` lists the chapter (`inlist="toc exa"`, base too), and a manual
    `\addcontentsline{lof}{figure}{A manual entry}` outside a float puts the section "1 Intro" in the kernel's
    `\listoffigures` (base too; pdflatex "A manual entry"). STARTTOC widens it: float.sty's, newfloat's, tocbasic's and
    a raw class's float lists, now listed, show the section in place of a manual entry (RED
    `package-bindings/float_list_manual_entry_names_its_section_red.tex`; pdflatex "9 Manual prog entry"). Fix: mark the
    node only when it is a `<type>` (the sectional unit for `toc`, a float of that type) and give a non-unit entry its
    own list item, then list every `\@starttoc` ext; no witness; 3
  - STARTTOCWARN — [xref] a `\@starttoc{<ext>}` the gate declines drops its list with no Warning: tocloft
    `\newlistof{example}{exp}{Examples}`, two `\addcontentsline{exp}…` and `\listofexample` print the heading only,
    where pdflatex lists both entries; emit a Warning, then do STARTTOCENTRY; 1
  - COVERLABELUNTITLED — [references] on a cover without a title, a `\label` in an author's note has no target (TeX "note 1"); 1
  - AAAILEFTCITE — [citations] aaai18.sty's `\leftcite` and `\rightcite` are ignored: `[Bellman 1957]` (1710.10044); 1
  - SCRINDEXTYPE — [index] raw scrindex.sty: 96 "Index type `default' undefined" Errors (1303.3255); 1
  - BLXETALDOT — [bibliography] `\citeauthor{x}.` prints "et al..", biblatex drops the second full stop (`\addperiod`, `\isdot`);
    4 of 725 papers; `red_tests/PAGEONE/bibpagenote/citeauthor_et_al_full_stop`; 1
  - BLXVOLCITE — [bibliography] biblatex's `\volcite`, `\pvolcite`, `\volcites`, `\avolcite`, `\notecite`, `\pnotecite`, `\citeurl` and
    `\citedate` are undefined, `\mcite` too under `mcite=true`; 20 of 725 census papers name one. "vol. 2, p. 5" needs
    the `volcitenote` format (biblatex.def:485-488); 1
  - BLXNOBST — [bib] harvard.sty has no binding: its papers with a `.bib` and no `.bbl` show an empty list and `?` for every
    citation; multibib's `\citesup` and `\citemain` lists are not kept apart (red files in BIBALPHA's set); 2
  - MEMOIRPANELS — [references] memoir's `\subbottom` and `\subtop` (`\@memsubfloat`, memoir.cls:6328) make no numbered element, so `\ref`
    prints "5.2" for "5.2(a)"; memoir's own `\MakeFramed` centres its body (article with framed.sty does not). 4 of 35,942 papers use
    `\subbottom`. Both first, then changepage's `{adjustwidth}` for memoir up to 3.9.1 too (0812.2309, `class-bindings/memoir_adjustwidth_star_is_not_a_list`):
    today its one-item list hides both faults (1312.5351, 1312.3903); 1
  - FIGLABELSUB — [refs] a `\label` after a blank line, below a caption and sub-floats without one, is the last sub-float's: the number is right, the
    link goes to `S4.T3.tab2` for `S4.T3` (2603.23853); 1
  - BIBPERCENTENTRY — [bib] `%@article{…}` in a `.bib` is an entry for BibTeX, which has no comments; ours is missing
    (2605.05986); 1
  - BSTTEXT — [bib] stage 2 of the `.bst` interpreter: the style's own text for an entry read from a `.bib`, with no-ink
    macros that carry each field and person into the markup (LaTeXML pull request 1955; DG 2026-12-24). Stage 1, the
    list's members, order and labels, is done (OXIDIZED_DESIGN_DIVERGENCES #116); its strings know their entry, field and
    name part (`bibtex/bst/string.rs` `Span`); witness 2605.16562; 5
  - BIBSERIESNUMBER — [bibliography] a `.bib` book or proceedings loses "number 77 in LNCS" and its title is set in
    lower case: one table of fields (`make_bibliography.rs`) where the `.bst` decides (LaTeXML issues 802, 468); with
    BSTTEXT; 2
  - LABELSHORT — [bibliography] a style whose own `\@citex` completes each citation label (`\csname
    b@\@citeb\endcsname{1}`, asa1.sty:475-494): the label alone is too short for its `\citeauthoryear`, 101 Errors and
    a Fatal (1709.09321); no other of 5,893 papers with `\@citex`. Cured by CITESEAM, which lets the style's `\@citex`
    run; 1
  - NAMELESSAY — [bibliography] biblatex: an author-year label of an entry without a name is a bare number (2004.07999,
    2506.20530); `citestyle` given after `style` is not read (2605.21024); 2
  - BLXKEYSONLY — [bibliography] biblatex citations without a `\printbibliography` print their keys (2502.15608);
    `filter=`, `check=`, `segment=`, `\newrefcontext`, entry sets and `related` are not read; 2
  - BBLIFEXISTS — [bibliography] `\InputIfFileExists{\jobname.bbl}` in a document's macro prints no list where only the `.bib` is there; 1
  - BLXBACKENDBIBTEX — [bibliography] `backend=bibtex` or `bibtex8` with a `.bib` alone keeps Perl's order and `[1]`; biblatex.bst sorts
    and labels there by rules of its own (15 of 385 papers with a `.bib` only: 2507.05285, 2511.06436); 3
  - BLXREFSECTIONS — [bibliography] only the document's first list is biber's: a second refsection or a second `\newrefcontext`
    keeps the first's order, and `labelprefix` is not printed (13 of the same 385: 2402.10901, 2601.21499); `index-bib/blx_two_refsections`; 3
  - BLXBBLLETTERS — [bibliography] with a shipped `.bbl`, a citation by name is ours, not biblatex's: a work by three authors is
    "Hall et al. (2020)" where the PDF has "Hall, Ives, and Young (2020)" (`maxcitenames` is 3; up to 50 of 548 papers with a
    biblatex `.bbl` cite such works by name: 1910.12658, 2203.05593), and a letter after the year is not its `extradate` (13 of
    260 papers: 2302.14784). Hand `labelname` over from the `.bbl` as from biber's evaluator; 2
  - BLXSOURCEMAP — [bibliography] `\DeclareSourcemap` is not read (15 of 385 papers; it moves 4 entries of 2603.06413, in the other
    papers read it drops fields); 2
  - BLXKEYCASE — [bibliography] biber's keys differ by case: `\cite{Smith2020}\cite{smith2020}` lists one work and leaves the
    other as a raw key with a Warning; 1
  - BLXKEYIDS — [bibliography] a key that `ids={…}` gives is not found by its citation, which prints the key with a Warning; 1
  - BLXGLOB — [bibliography] `\addbibresource[glob]{bib/*.bib}` finds no file: no list at all, and each citation prints its key
    with a Warning (biblatex manual, 3.8.1); 1
  - BLXPRINTFILTER — [bibliography] `\printbibliography[type=…,keyword=…]` prints every work of a `.bib` under the first heading
    and nothing under the next; 2
  - BLXNAMELESSLABEL — [bibliography] an entry without a name in an author-year list, or without a year, is `[8]`, where the PDF
    prints its title and year, or "Quinn n.d.[a]" (2506.20530, 2603.03340); 1
  - BLXNAMEDELIM — [bibliography] how a citation joins and picks its names is not read from the document:
    `\DeclareDelimFormat{finalnamedelim}` (6 of 322 papers with a citation by name), a redefined `\finalandcomma` (2),
    `\DeclareNameAlias{labelname}`; `\citeauthor*` (1) and `\citet*` print all names with our rules; 2
  - BIBSECTIONNUMBER — [bib] natbib's `\renewcommand\bibsection{\section{\refname}}` (natbib.sty:1043-1059) numbers the list in TeX; ours and Perl's take the title's text, so the list has no number (1401.6981) and later sections are one low; about 10 of 36,000 papers. Do it with HEADNUMOWN: geophysics.cls stars its own `\section` (:370; 1907.11048, 2006.10886 print no number); not in back matter; once for a list that headings interrupt; `\newpage` before the unit too. Files `red_tests/BIBSECTIONNUMBER`; 2
  - NATFULLERR — [bib] an Error in natbib's long author list is raised though TeX typesets that list only in `\citet*` or under `longnamesfirst` (2606.14896: `Mu\'\tilde{n}oz`): defer it to the citations that show it, as `\lx@tag@intags@held` (tags_refnums.rs) does for a `\label`; it needs the same keyed by the bibliography entry; 1
  - THEINDEXTWOCOLUMN — [index] the classes' `\theindex` runs `\twocolumn[…]`, ours (sect11.rs) does not: a file that opens `{multicols}` in its own `\twocolumn` and closes it in `\endtheindex` gets "Can't close environment" (2606.18364); 1
  - BIBFIELDCUTTWICE — [bib] an argument a `.bib` field cuts at the same place twice gives one Warning and then two Errors (gullet.rs `note_cut_bib_argument` compares locators, which are alike for every string); OD #1335 says a `.bib` adds no Error (2606.14896's neighbour, synthetic); 1
  - BLXCLEARFIELD — [bibliography] `\clearfield`/`\clearlist` in `\AtEveryBibitem` do nothing, so a field the paper
    drops prints (2403.18032 `pubstate`; 7 of 725 biblatex papers clear `language` and have one; ~35 bundles use
    `\clearfield`); 2
  - BLXLANGID — [bibliography] `autolang=other`/`langname` does not switch to an entry's `langid` (1902.10327: Russian
    strings on English entries); 1
  - BLXOWNLBX — [bibliography] `\DeclareLanguageMapping` is a no-op: a paper's own `.lbx` and american-apa's strings
    are not read (2503.10232, 2508.02300); 1
  - BLXOWNFORMAT — [bibliography] a document's `\DeclareFieldFormat{type|version|pubstate}` and
    `\ExecuteBibliographyOptions{clearlang=false}` are ignored (2308.13412); an `@article`'s `version` never prints
    (standard.bbx:41); 1
  - BIBLANGUAGE — [bibliography] a plain BibTeX paper's `language` field prints "(english)", which IEEEtran and the
    plain family never print (2603.05547; Perl too); together with the ruling on `annotation`; 1
  - UNCAPTIONEDFLOATLABEL — [labels] `\refstepcounter{c}` before a `{figure}` without a caption whose body holds the
    `\label`: `\ref` prints the enclosing number, pdflatex the step's; 0.8.0 the same; 1
  - REVTEXCONTROL — [bib] REVTeX writes `@CONTROL{REVTEX42Control}` and `@CONTROL{apsrev42Control,…,title="0"}` into a `.bib` of its own and cites both (`longbibliography`, revtex4-2.cls); our run of apsrev4-2.bst has neither, so it takes the style for one that prints no titles (2602.10008, 2603.07852, 2607.12533): cite the two with their options; 1
  - BIBCONCATSPACE — [bib] `title = "Models of " # name` prints "Models ofname", as in Perl: `parse_string` (pre_bibtex.rs; BibTeX.pm:272-273) trims each piece, bibtex(1) the joined value; 1
  - INDEXENCAP — #1689: index encapsulators `|(style`, `|)style`, `|\see{…}` become font classes; 2
  - SECTINLABELREF — [references] a `\label` inside a starred unit inside an `\item[…]` label (`\item[Term
    \parbox{3cm}{\subsection*{Sub2}\label{l3}Text.}]`): `\ref{l3}` prints the item's whole label, a heading inside the
    link, where pdflatex prints the enclosing number. The reference falls back to the nearest tagged ancestor, whose tag
    holds the target; the same in a `\tag` or a theorem name; 1
  - THEOREMSPACECOUNTER — the counter of `\newtheorem{main theorem}{…}` is `main.theorem` (Perl's rename), so
    `\setcounter{main theorem}{7}`, `\addtocounter`, `\arabic` and `\value` with the spaced name find no counter (2
    Warnings; the next theorem is "4" where pdflatex prints "8"): the counter API applies the same rename; 1
  - CREFSIBLINGNAME — `\crefname{main theorem}{Main Thm}{…}` then `\cref` to a theorem that shares that counter
    (`\newtheorem{b c}[main theorem]{BC}`): pdflatex prints "Main Thm 2", ours "BC 2"; not checked whether names
    without a space do the same; 1
  - BIBGUARDCITATION — [xref] a paper's guarded `\bibliography` prints no list when its guard is set by the paper's own
    `\citation` in the `.aux` (2103.04456; Perl alike; `aux_record.rs::note_citation`); repro `r/t5.tex` of
    `RC_LOSTBIB` A2; 1
  - EQNARRAYSTARLABEL — [xref] a `\label` in an empty `eqnarray*`: pdflatex resolves the `\ref`, ours leaves it
    unresolved (file `t/e18`); `PLAN_EQNARRAYEMPTY`; 1
  - ETOCLOCALTOP — [xref] `\localtableofcontents` under a starred heading lists units only when the level was raised
    (`\etoctoccontentsline{part}`, `\etocsetlocaltop`, `\addcontentsline{toc}{part}`); else the PDF's list is
    empty (2609.28684); the whole document listed: 2606.14150, 2606.14813; also `resume*=x` loses the series'
    `before` code; 1
  - BIBFIELDROWS — [post] a `.bib` entry's fields that the paper's style prints and our list omits, with 0 Errors and 0
    Warnings: `organization` of an `@inproceedings` (the Google Scholar export shape) and `eid` of an article (its only
    locator when `pages` is absent) under plainnat, also `chapter`, `number` beside `series`, and biblatex's `issue`,
    `journalsubtitle`, `version`; the same on 0.8.0. Of 240 sampled `.bib`-only papers 80 cite an entry with
    `organization=`, and `.bib`-only is 47 % of the 2026 census papers. Format rows in `make_bibliography.rs`; classify
    against Perl first; takes BIBSERIESNUMBER with it; `ADV10_BIB` step 1 (main session's probe: both words absent); 3

## 8. Alignments and tables

`\halign` and the tabular machinery, array/longtable/collcell rows and cells, amsmath display alignments and their numbering.

  - GA6 — cell padding by template spelling in five copies (`alignment.rs`, `normalize.rs`, `tex_tables.rs`; GA0 finding 8; `kernel-alignment/halign_hfil_template_pads_its_left_red`); 3
  - GEQB — (SUSPECTED) `tex_math.rs` EqnoTag predigest checks the stop set inside a braced tag where Perl reads it balanced (revGA5); 1
  - GA4N — `\@tabularcr`, `\@arraycr`, `\LT@tabularcr` one meaning (`\lx@alignment@newline`): `\noalign` through a macro (`noalign_tabularcr_through_a_macro_red`) and a kernel tabular's `\hline\noalign\@arraycr` (pdflatex 10 errors, ours 0: `noalign_arraycr_in_a_kernel_tabular_red`) — give each row end its own meaning, collcell's test a meaning family (GA4, revGA4); 3
  - GA4C — a longtable caption row's other content: keep it as its own row and skip the column template in the caption's `\multicolumn` cell (LT@mcol), replacing GA4b's text-comparison exclusion (`longtable_caption_then_a_nested_tabular_red`, `longtable_caption_takes_the_column_template_font_red`; 1903.09068, 1009.4206); 3
  - TUZK — an overflow `&` grows a column (Perl Alignment.pm:137-143) where TeX §792 ends the row, the cascade an Error per extra `&`; `\@nolnerr` silent (SHARED; tuzuk; ROW0A); 3
  - RBXA — booktabs rules add no spacing to the alignment height (Perl the same, booktabs.sty.ltxml:23-39): resized tables 62 % > 10 % short (RED `booktabs_rules_add_their_spacing_to_the_table_height_red`; `2026-11-13_RBX0_report.md`); 2
  - LWID — `\linewidth` residuals (#836, issue 778, OD #42): a tabularx `X` cell's width, which needs the X width computed (`kernel-alignment/tabularx_x_cell_linewidth_red`); `\linewidth` inside list items (`lists/list_item_linewidth_red`); 3
  - C2FAITHFUL — #917's fallback for an alignment reverted while it is absorbed (`Whatsit::revert` try_borrows, Warning
    `unexpected:self_referential_alignment`) reverts from the definition, so the math's `tex`/alttext lose the inner
    alignment's cells: 1901.06584 reads `{T_{\Sigma,\vtop{\lxSVG@halign}}}` (an internal macro in a reversion), Perl
    `\vtop{\halign{#\cr$\vtop{\halign{#\cr L\crcr}}$\crcr}}`; release the borrow while `be_absorbed_mut` absorbs the
    cells (`mem::take` the rows, restore after); minimal `\begin{tikzpicture}\node
    {$\ooalign{$\ooalign{L}$}$};\end{tikzpicture}`. With it OOALIGNSVG: a nested `\ooalign` in tikz node math leaves
    `svg:g` open inside `ltx:XMath` (2 Errors an occurrence, 1901.06584's 57; Perl ~2 others, `svg:g` in `ltx:block`); 3
  - EQNSPANRESID (#972 residual, OXIDIZED_DESIGN_DIVERGENCES #1135) — in the span form (a display in a `p{}` cell, `\parbox`,
    minipage or note) `colspan`/`rowspan` do not span: an `\intertext` splits the column grid, and a `leqno` tag cell (`rowspan`)
    covers only row 1, shifting rows 2+ one column left (minimal: `align` with `leqno` in a minipage); a `::before` table-cell on
    the following rows is a cheap fix. Also an inline text blockarray with fences: its fence cell (`span.ltx_rowspan`,
    `position:absolute`, LaTeXML.css:480-481) misaligns the rows; no words lost; 1
  - LTFILLCAP — a longtable caption pdflatex prints only on continuation pages still shows when the group that is
    shown has none: a `\caption` only in `\endhead` with an uncaptioned `\endfirsthead`, or a `\endfoot` caption
    with an uncaptioned `\endlastfoot`, gives "Table 2: …" where a one-page pdflatex table has no caption
    (`longtable_sty.rs` ~150-169, the fill-in from another group; base and Perl alike). Fill in only when the shown
    group is absent, not when it is present without a caption. Found by the FILL1 review and Gemini Neon (R3,
    2026-11-25); probe `lt2.tex` tables 2 and 3; 1
  - HALIGNREVERT — no guard reaches an alignment reverted during its own absorption (`self_referential_alignment`,
    tex_tables.rs ~933-941; the old panic-recovery path, whatsit.rs ~355-362): a shape that still does is owed (OD #1167
    Residual); 1
  - CELLLEADSPACE — a leading `&\quad g` with no operator after it still loses its `\quad`: an author space is applied
    only between two row neighbours (`presentation.rs` `adjust_pair`); 1
  - EQNOALT — every `\eqno`/`\leqno` tag that is math has an `ltx:Math` with no `tex=`, so its HTML `<math>` has no alttext
    (Perl the same: `add_body_TeX` reads a `body` the `\lx@eqno` whatsit lacks; ours tex_math.rs:921-946, :1956-1961). Surpass
    (accessibility; math parked — DG): give the whatsit its digested `#1` as body. RED `math-parse/eqno_tag_math_carries_its_tex_red`;
    1803.09981; 1
  - SPANNED-RESIDUAL — (SPANNED landed 2026-11-27: `\bordermatrix` omits the cells its bracket rowspan covers, OD #1171, KPE #1347)
    pre-existing, base and Perl the same or worse: a `\noalign` straight after the label row (`\cr\noalign{\smallskip}`) becomes row 1,
    so both fences land in it and every data cell shifts right (`plain_constructs.rs` ~:524-547; put the fences on the first real data
    row); a data row longer than row 1 puts its extra cell after the `)` where TeX prints it inside (layout only; Perl drops it); KPE
    #1347's colspan shape loses `b` and `d` in Perl, not only `b`; none in the 169 A/B `\bordermatrix` formulas; review
    `agent_reports/2026-11-27_SPANNED_review.md`; 1
  - BORDERFENCE — (Gemini SPANNED.2, verified 2026-11-27) a `\bordermatrix`'s parentheses are a static `<mpadded>` strut
    (~12.2pt a row: 97.6pt for `rowspan="8"` in 1909.09038), not a stretch, so a tall matrix outgrows them: rows below the
    strut hang outside (Chrome 38/82 fences >10px short, Firefox 58/82 — Firefox rows ~12 % taller; 1308.0068's row `C` in
    Firefox); MathML Core stretches an `<mo>` only within its `mrow`, not across a `rowspan`, so size the strut from the
    rows' measured heights or draw the fences as a stretched column; pre-existing; 1
  - SUBSTACKROBUST-SETSTACK — (SUBSTACKROBUST leftover: `\substack`, `\cfrac`, `\MultiIntegral` robust as
    amsmath.sty:1059/:912/:662 declare them; KNOWN_PERL_ERRORS #1351) [binding] setstack loaded after amsmath: our
    `setstack_sty.rs:23` quietly replaces amsmath's robust `\substack` and `{subarray}`, where TeX's `\newcommand` reports
    "Command \substack already defined" and keeps the robust form — give setstack's definitions `\newcommand` semantics (define
    only what is still undefined); an `\xymatrix` cell opening with `\substack` then still errs (not pdflatex-clean, so no RED); 1
  - SUBSTACKROBUST-CFRACGUARD — (SUBSTACKROBUST leftover: `\substack`, `\cfrac`, `\MultiIntegral` robust as
    amsmath.sty:1059/:912/:662 declare them; KNOWN_PERL_ERRORS #1351) [tests] the guard
    `perfect_kernel_batch71a::cfrac_is_robust_in_a_protected_edef` asserts the `tex=` list and two substrings only; an
    `assert_element` on the `\cfrac` Math's `XMath` would guard the fraction's structure (its sibling guard:
    `perfect_kernel_batch81::an_xymatrix_cell_may_open_with_substack`); 1
  - SUBSTACKTEX — a `\substack{a\\b}` formula's `tex=` reverts to `\begin{subarray}{c}a\\b\end{subarray}`, not the `\substack{…}` the
    author wrote: the subarray's own reversion is used (before and after SUBSTACKROBUST, which made `\substack`, `\cfrac` and
    `\MultiIntegral` robust as amsmath.sty:1059/:912/:662 declare them; KNOWN_PERL_ERRORS #1351; witness 2508.07005). A reversion change
    for every `\substack` formula — its own batch, with an A/B over `\substack` users; 1
  - BADELIMSCAN — a blkarray delimiter that is not one: `\Left{L}{a}` draws a stretchy "a" fence where TeX says
    "Missing delimiter" and prints "La"; `\Left{L}{\hfil}` names `\vrule`, not `\hfil`, as the Warning's object. Scan as
    tex.web §1160 (skip blanks and `\relax`, test the first token's delcode); 1
  - BASTRUTFLOOR — the fence's strut floor reads the font at the end of the document (12pt under `\footnotesize`
    where TeX gives 9.5pt, ~18pt under `\Large`), and counts a `\BAhhline`/`\cline` pseudo-row (`rep2`: TeX's block
    24.4pt, ours 36pt); `\arraystretch` does not scale it; 1
  - COLLCELLSUPERTAB — a supertabular's `\@currenvir` is `table` (supertabular_sty.rs `\@supertabular@start` opens
    `\begin{table}`), so `\end{supertabular}` never ends a collcell-collected last cell: `{cC} d & f \\ g & h
    \end{supertabular}` gives 1 Error and `[h` (pdflatex clean, "[h]"; base `[h` silently). Fix: give the body TeX's
    `\@currenvir`; audit deluxetable_sty.rs, float_sty.rs, aas_support_sty.rs, emulateapj_cls.rs. RED
    `alignment-bindings/collcell_supertabular_last_cell_at_end_supertabular_red`; 1
  - COLLCELLPAIR — the same-name rule (OD #1220) cannot pair an own-name `\end` hidden in a macro
    (`\newcommand\stoptab{\end{tabular}}` in a nested `tabular`) or an own-name `\begin` that opens no table
    (`\string\begin{tabular}`): the collected cell runs to the end of input with an Error where pdflatex is clean
    (base lost the `]` silently). Probes `scratch_COLLCELLEND/r2/m/m02*`,
    `scratch_revCOLLCELLEND2/p/r13_string_begin.tex`; 1
  - EQDD-REOPENLABEL — a `\label` in an `{equation}` reopened after a `$$ … $$` intertext names the wrong number: TeX's
    `\@currentlabel` (empty after `\mathdisplay`'s `\global\let\df@label\@empty`, amsmath.sty:2800) gives `()` or `(??)`
    where ours shows `(S0.Ex3)` unsectioned (base `(1)`) or the next equation's number. Probes
    `scratch_revEQDDEMPTYNUM/q/q01.tex`, `q18.tex`, `scratch_revEQDDEMPTYNUM2/q/r05.tex`, `r09.tex`; 1
  - EQDD-TAGINV — after a nested display, amsmath's push inverts `\iftag@` (amsmath.sty:2905), so a later `\tag`/`\tag*`
    in the outer equation raises "Multiple \tag" and pdflatex prints the number; ours prints the tag and every later
    equation is one below pdflatex. Probes `scratch_revEQDDEMPTYNUM3/q/s11.tex` D, `s03.tex` C; 1
  - EQDD-NESTALIGN — an `{align}`/`{gather}`/`{multline}`/`eqnarray` in an `{equation}`'s `\parbox` drops the outer
    number, and a `\[` in an align cell drops row 2's (1) (base the same; pdflatex prints them). Probes
    `scratch_revEQDDEMPTYNUM3/q/s05.tex`, `s06.tex`; 1
  - BOXREREADAMP — amsmath's `\boxed`, math `\underline` and `\textbf` in math digest a read `{}` at the cell's
    alignment count, so an `&` a macro re-reads in it ends the cell (pdflatex 0; Rust 11 Errors per box, Perl 35 for
    the three; KNOWN_PERL_ERRORS #931); fix: `HBoxPlain` where the real definition sets the argument in braces. RED
    `kernel-alignment/math_box_argument_reread_ampersand_red`; 1
  - SPANREVERT — [alignment] a math-array cell's `tex=` after `\sp@n`/`\psspan` shows `\lx@intercol` and an unbalanced
    `\hbox{` (its `}` comes after `\end{array}`), 2503.06763; 1
  - ALIGNAXISFONT — [alignment] a middle-aligned tabular's axis comes from the font current at its first measurement
    (`normalize.rs:1043-1061`, as Perl `Alignment.pm:632-636`), not the tabular's own font as in TeX:
    `\resizebox{6cm}{!}{{\footnotesize\T}}` gives ht/dp 86.7/60.8pt against TeX's 84.1/63.4 (so a stated height scales
    wrong); also `\begin{small}\T\end{small}` inside `\resizebox`, a size switch after the tabular,
    `\sbox\B{\footnotesize\T}` (16.75/11.75 against 16.25/12.25), `\makebox[\width]`, `\raisebox{-.5\height}`,
    adjustbox; Perl shares it. Fix: record `axis_font_size` in `Alignment::new` (OD + KPE); 2
  - NOALIGNSPACE — [alignment] `\noalign{\vspace{…}}` between rows: in a math `{array}` it becomes an empty `XMRow`
    (`\[\begin{array}{cc} x & y \\ \noalign{\vspace{\fill}} z & w\end{array}\]` reads
    `text="Array[[x, y], [], [z, w]]"`, its `tex=` reverting the space to `\vskip 0.0pt plus 1.0fill\cr`); in a text
    tabular the space is dropped, where `\\[2pt]` becomes `cssstyle="padding-bottom: 2.0pt"` on the cells above.
    pdflatex 0 `!`, space only. tabularht's `\interrowspace` is one; unmeasured; 1
  - TCISBCR — [alignment] `\\[dim]` and `\vspace` inside `\Sb … \endSb` (the shared `amstex::define_multilimits`, amstex
    too): `$\sum\Sb i \\[2pt] j \endSb w$` / `$\sum\Sb i \\ \vspace{3pt} j \endSb v$` — TeX's `\Let@` makes `\\` a
    `\cr`, so "[2pt]" is typeset at row 2's start and `\vspace` is a 3pt `\noalign` (0 `!`); ours takes "[2pt]" as row
    spacing (the text lost) and makes `\vspace` an empty row, `Array[[i], [], [j]]`; synthetic only; 1
  - SUBARRAYHEIGHT — [alignment] an amsmath `{subarray}` measures taller than TeX's: under `\underset` in
    `\scalebox{1.0}{$\underset{\begin{subarray}{l}91\\ 78\\ 13\end{subarray}}{676767}=…$}` the box is 31.2pt deep,
    pdflatex 18.59pt (the subarray about 28.5pt total, TeX's 15.93pt; `\setbox` it
    to see, as a scaled box in a formula states no size since OXIDIZED_DESIGN_DIVERGENCES #1543); 1
  - TABLECOM-RESIDUAL — (TABLECOM landed 2026-11-27, KPE #1345) the bare-command form `\table … \tablecomments{X} \endtable`
    loses X (the end hook hangs on `\end{table}` only, Package.pm:1945; the real `.sty` adds the printing to `\endtable` itself,
    deluxetable.sty:105-106) — base the same, no corpus witness; with float.sty's `[H]` pdflatex prints that table's note at the
    next table's end, we print it in its own table (kept either way); REDs `emulateapj_deluxetable_notes_order_red` (emulateapj's
    in-deluxetable `\gdef` keeps the last note, References first) and `aastex_float_footnote_is_a_minipage_footnote_red` (a
    float's `\footnote` is a minipage footnote in AASTeX 6+, 2409.15669); 1
  - BAENUMCLINE — [alignment] a kernel `\cline` row in a `\BAenum` blockarray is not counted (pdflatex 1 3 4, ours 1 2
    3): its own `\omit…\cr` row (latex.ltx:16737-16749) meets blkarray's `\everycr`. Fix: inside a blockarray `\cline`
    counts a rule row before the load-time copy; check hhline, booktabs `\cmidrule`, arydshln `\cdashline`; 1
  - FUPC — (DG 2026-11-20) `$$` inside a display (branch `fix/fupc-display-dollar-followups`, `39321db12b4`, reviewed NO-SHIP): it
    reopens the display its opener opened (a bare `\equation` and aliases too) and carries `\tag`, `\nonumber` and `\label` to the
    second display. On main (TAGDOLLAR, content): `\lx@retract@eqnno`/`retract_equation` (`sect07.rs` ~163-165) drop the first
    half's tag — `\begin{equation*} d=e \tag{S} $$ $$ =f \end{equation*}` loses (S) with 0 Warnings, `{equation} a=b \tag{T} $$ $$
    =c` numbers (1), and the `\label` stays on the first half; `$$` inside the other `before_equation` displays still closes
    `{equation}` (REG929-ENVS, Perl too: `{multline*}`, whose `tex` reads `a$$$$b` where pdflatex prints "ab", aa/mn2e
    eqnarray-likes, IEEEeqnarray; general fix: `before_equation` records the display its caller opens, read by
    `\lx@begin@fake@intertext`), and a bare `{\equation x=1 $$ $$ y=2 \endequation}` gives 1 Error (pdflatex 0). DG ruling (b): an
    untagged amsmath label prints the equation's number where TeX's `\ref` is empty — record an OD divergence. The fix round:
    labels kept when a retraction is never reopened; the token-spelling ratchet (`latex_constructs/mod.rs` 224→225, `sect07.rs`
    29→30); corrected KPE #1295 / OD #1091 wording. Residuals: `\[ a $$ $$ c \tag{3}\]` (pdflatex errs "\tag not allowed here"),
    `{displaymath}` with `$$ $$` (1 Error, pdflatex 0); 3
  - SSEQDIMEN — [alignment] five sseq papers still raise "Dimension too large" (1307.8310, 1405.4672, 1511.08064,
    1806.06709, 1507.08115); not rooted past "sseq on xy"; 5
  - XYNICEFRAC — [alignment] `\nicefrac` in an `\xymatrix` entry: xy's entry reader meets the expansion and reports
    `No \codeof\thematrixCOORD@@ (is "2,2")`, then `\else`/`\fi` errors (0704.0778: 36 Errors, 4 of them dimen;
    1701.00027); not the sizer; 2
  - SPANKWPEEK — [alignment] a `\span` read by a keyword scan or a `\futurelet` peek in an `\omit`ted math-`array`
    cell closes the cell's text box: `\def\x{A}$\begin{array}{ccc} \omit a\def\x{B}\hskip 1pt\span\omit plus 2pt
    [\x] & y\end{array}$` (or `\newcommand\foo[1][x]{#1}` then `\foo\span\omit [\x]`) prints "[A]", pdflatex "[B]"
    (tex.web §791 keeps the cell's group); `tex=` shows `}\hbox{`; 3
  - MATRIXOMITTEXT — [alignment] amsmath's `matrix` is `\array{*\c@MaxMatrixCols c}` (amsmath.sty:1073), so an
    `\omit`ted cell is text in pdflatex, but stays math in ours: `$\begin{matrix} \omit ab & c\end{matrix}$` reads
    `a * b`; 1
  - INTERCOLTEX — [alignment] a `\span` out of an `\omit`ted math-`array` cell shows the internal `\lx@intercol` in
    `tex=`: `$\begin{array}{ccc} \omit a\span b & c\end{array}$` gives `\hbox{a}\lx@intercol\hfil b&c`; 1
  - SPANNOEXPANDOMIT — [alignment] `\def\fo{\omit}` then `\omit a\def\x{B}\span\noexpand\fo [\x]` in a math `array`:
    pdflatex "Misplaced \omit" (the `\omit` comes after §791's look) and "[B]"; ours 0 errors and "[A]"; 1
  - NUMCASESCR — [alignment] cases.sty's `{numcases}`: a row ended by a raw `\cr` still takes a number (TeX 2, ours 3); 1
  - CENTERAFTER — [alignment] `\centering` in a column (`>{\centering}p{2cm}`, 7 of 400 papers with a table, or
    `m{2cm}<{\centering}`) takes `ltx_centering` off the table under the float's own `\centering`: `ALIGNING_NODE` holds one
    node, the cell's replaces the float's (latex_constructs/mod.rs:3070; latex_constructs.pool.ltxml:1229, the same). Our
    stylesheets centre a float's table anyway. With `<{…}` the cells are not centred either, which pdflatex does; with
    array, and with mdwtab since FATCOL (2104.13182); 2
  - AASDNEST — [alignment] an environment with `\\` in an AASTeX `D` cell (`\begin{tabular}{c}1\\2\end{tabular}`): the reader
    stops at the inner `\\`, 5 Errors and the next cell one column early (10 Errors and lost rows before FATCOL);
    pdflatex sets it; no paper known. Count `\begin` against `\end` in `\aas@start@D@column`; 1
  - TRIMHALF — [alignment] `>{\color{red}}c` in a math array leaves `[rgb]{1,0,0}` in the formula's `tex=`:
    `trim_column_template`'s first loop trims half of a macro with its arguments; 1
  - XYDIMENREST — [alignment] two xy papers with "Dimension too large", not rooted: 1104.3607 (Fatal, 101; `\save +<…>`
    corollas, not the ×100 step), 1307.0064 (Fatal, 70 plus 31 "Number too big"; sseq on xy); pdflatex 0 `!` on both.
    Checked 2026-12-23: 1307.0064 converts without an Error; 1104.3607 needs DOCPTSIZE; 2
  - BRACECRSILENT — [alignment] a `\\` read inside a braced group of an amsmath cell is dropped silently where TeX errs
    ("Missing } inserted", tex.web §1128 `align_error`): `\begin{align} \frac{a \\ b}{c} &= d \\ e &= f \end{align}` 0
    Errors, 0 Warnings since OD #1266 (was 14; pdflatex 101, Perl 9), the fraction and both rows kept; `{a \\ b}` in
    `align` 0 Errors before and after (pdflatex 4); `{array}` cell 0 (pdflatex 20). A `\cr` there errs (`\frac{a \cr
    b}{c}` in an array: 3 Errors; pdflatex 101). Fix: raise TeX's Error at a `\\` met at a nonzero align count; 1
  - AMSSPLITOPENRECOVER — [alignment] a `{split}` begin/end mismatch inside align/gather (a `\split` symbol in a cell,
    or `\renewenvironment{split}`) leaves `\insplit@`'s alignment open to the end of input: later words dropped (counted
    by a Warning), later displays swallowed; pdflatex errs (101 `!`; 26 `!` with a PDF for the renew case) but keeps the
    damage to the align; base kept the text (review probes sym, renv); 1
  - ARYDSHLNPATCH — [alignment] a paper that redefines `\@array` with arydshln's internals ends in a Fatal (1401.3628
    2010.15373); 2
  - TABULARYFIT — [alignment] a `tabulary` whose cells fit is as wide as the width it states, TeX as its content (tabulary.sty
    `\TY@checkmin`): `{300pt}{LL}` with `a&b` 300pt, TeX 35; 1
  - ATGAP — [alignment] a stated space between two columns shows as one cell's padding below 9pt and as both cells' from there on: `r@{\hskip8mm}c`
    has 16px, the PDF 30 (2504.05952; Perl 8px); 1
  - EXTRACOLSEP — [alignment] `\extracolsep{4pt}` adds nothing to the columns after it: `{l@{\extracolsep{4pt}}lll}` 57pt, TeX 69; 1
  - MATHROWLEAK — [tables] a `\rowcolor` in an array, or after a table's last `\\`, is never cleared: the text of the
    next rows and of the next table's first row takes it (2110.06084 green column heads, 2410.08415 grey behind the
    symbols; Perl alike). colortbl clears it at every row's end (colortbl.sty:118); 1
  - CELLVLINE — [alignment] `\vline` inside a cell draws nothing (LaTeXML issue 2631); 100 of 30,000 papers use it; 1
  - DECIMALALIGN — [tables] numbers of siunitx `S` and dcolumn `D` columns do not line up at the decimal marker: `S`
    cells are `align="left"` (Perl alike), `D` cells `text-align:"."`, which no browser implements (1308.6282 Table 1,
    2510.05040; `S` columns in about 0.5 % of all papers). `S` cells take `char:` too and the page states each cell's
    missing digits; 3
  - TABBINGLEFT — [alignment] `one\'left` in `{tabbing}` sets `one` against the text after it, not at the left of the
    stop (latex.ltx:16523-16531 `\@tablab`): `one\'left` prints "oneleft"; Perl the same. clrscode3e sets its line
    numbers with it, so they touch the first word (1412.0193, 1708.05281), and gr-qc0304018 every line of its contents; 1
  - TABBINGERR — [alignment] no Error for a `\pushtabs` still open at `\end{tabbing}` (latex.ltx:16482 `\@badpoptabs`) or
    a `\>` past the last stop (:16483 `\@badtab`); the stops end there. pdflatex reports both; 1
  - TEMPLATEFIRSTIF — [alignment] an undefined `\ifX` first used in a column template is never named in an Error (two other Errors, both branches' columns; pdflatex says "Undefined control sequence"); first used as `\bar`'s argument under amsmath it takes the prose after the formula into it. As before this fix. Synthetic (review probes b08, d01); 1
  - CELLTEMPLATECS — a cell that starts with the column template's own command loses it: `tex_tables.rs` compares the template's
    `pre` piece by token, its `post` whole; 1
  - RAISEMULTIROW — `\raisebox{4pt}{\multirow{2}{*}{x}}` is 10.94pt high, TeX's 4.0pt: the raise measures the cell, whose
    `\multirow` TeX sets in a box of no height; 1
  - MULTICOLHASH — a `\multicolumn` cell holding `\def\x##1{…}` is right LaTeX (latex.ltx:16603-16605
    `\def\@sharp{#3}` halves the `##`); we and Perl splice the cell in-line (`latexml_engine/src/tex_tables.rs:780`,
    TeX_Tables.pool.ltxml:693-702) and keep `##`: 8 Errors, "X(#1,#2)Y" for pdflatex's "X(3,4)Y". Minimal input:
    `\begin{tabular}{cc}\multicolumn{2}{c}{\def\emline##1##2{(##1,##2)}X\emline{3}{4}Y}\\a&b\end{tabular}`.
    Witnesses hep-ph/9505259, hep-ph/9611416, hep-ph/9709421; weight S; 1
  - BLOCKARRAYGATHERED — `blockarray`/`block` inside `gathered` inside `equation*`: 8 Errors
    (`unexpected:\@end@gathered` in a `\vcenter`), seen once the class loads (2112.09933); not root-caused; weight S; 1
  - OPENALIGN3 — [alignments] 1709.02346, 2512.04755, 2304.12827 end with an alignment still open after Errors of their
    own, outside any float and with no `\widthof`: unstudied, not this mechanism; 3
  - TABULARCRARRAY — under array.sty a text `tabular` ends its rows with `\@arraycr` too (array.sty:234, in `\@array`); ours
    lets `\\` to `\@tabularcr` (`latex_constructs/mod.rs` `tabular_bindings`), so polytable's text form loses a row's text:
    `\begin{ptboxed}\column{A}{l}\>[A] a \\ \>[A] c \end{ptboxed}` gives "c c" and 1 error ("Missing } inserted") where
    pdflatex prints "a c"; one row is clean. The math form is POLYTABLE (closed); 3
  - ARRAYCRSIBLINGS — amsmath's `matrix` family and `cases` (amsmath.sty `\env@matrix`, `\env@cases` call `\array`) follow a
    re-let `\@arraycr` in TeX and not here (`\def\mycr{Q\origcr}\let\@arraycr\mycr`: pdflatex prints "aQ b", ours "a b").
    No paper seen; candidate; 1
  - NATHSTRUTROW — nath.sty:3002-3014's own row end (`\crcr <strut> \cr`) now runs in `array`: each row is followed by an
    empty separator row and each last cell gains an absent CLOSE with a strut box, as TeX sets them (`\arrayrowsep` high),
    a small gap on the page; 0709.4185, same errors and words on both builds. It also reads no `[dim]` (NATHARRAYOPT); 1
  - NATHARRAYOPT — under nath `\\[2pt]` in an `array` gives 22 errors, no row and loses the text after the display, since
    `array` runs nath's own row end (before: 0 errors, 3 rows). That row end takes no optional argument, so `[2pt]` is
    cell content as in TeX, which prints "[2pt]a3", and a bracket in a nath cell fails (NATHARRAYDELIM, the root). No
    paper seen. Red: `alignment/nath_array_row_end_optional_argument_red.tex`; 2
  - NATHARRAYDELIM — under nath (read raw) a bracket or parenthesis in an `array` cell gives 22 errors, 0 rows and loses the
    text after it, on main too; pdflatex clean. Red: `alignment/nath_array_cell_delimiter_red.tex`; 3
  - ARRAYCRKERNELWRAP — a re-let `\@arraycr` that prints something and then runs a copy of latex.ltx's own
    (`\def\@arraycr{Q\kernelcopy}`) keeps our row end, so its rows are right and its "Q" is not printed, as before the batch;
    pdflatex prints it. A closed `${\ifnum1=1 Q}\fi$` in the re-let is taken for the opener too. No paper seen; the
    fourth array of `alignment/array_row_end_kernel_arraycr_copy_alone_in_a_group.tex`; 1
  - ARRAYCRKERNELHIDDEN — a copy of latex.ltx's `\@arraycr` is recognised by reading stored bodies: with a space or
    `\relax` between its `$` and `{`, the `$` behind a macro or a `\let`, or the copy behind `\csname` or a token register,
    `array` runs it: 5 errors, 2 of 6 rows and the text after the array lost (before the batch: clean). pdflatex clean. No
    paper seen. Red: `alignment/array_row_end_kernel_arraycr_copy_hidden_red.tex`; 2
  - ARRAYCRKERNELDEEP — the same loss for a copy reached only after more than 128 control sequences are named in the
    bodies read on the way (the walk's cost bound). No paper seen; 1
  - ALIGNOPENEOF — [alignment] an alignment open at the end of input drops its material, where TeX's `off_save`
    inserts "Missing \cr" and keeps it (tex.web:20659, 21655; `tex_tables.rs:1646`, `:1871-1897`); also the cell-loop
    site, `$` and environment frames (stage 2 of `do_endv`). RED repro
    `alignment_open_at_end_of_input_drops_its_text_red.tex`; an `equation` left open drops its tail with no
    warning; needs an OD; `RC_ALIGN1709`, `ADV_OFFSAVE` stage 2; 5
  - BEGINGROUPINBOX — [digestion] a `\begingroup` left open in the `\centerline` of a figure stays open: TeX closes it at the
    box's `}` (tex.web §1064-1065, `off_save`); ours, 0.8.0 and Perl keep it past `\end{figure}`, so
    `\centerline{X \begingroup\def\x{LEAK} b}` leaves `\x` defined. With xy under `[german]{babel}` (`\ar (10,0)="id"`, its `"`
    active) it is a Fatal (0907.5283). Closing the `\begingroup` alone does not cure that one. `ADV_OFFSAVE` stage 1; 3
  - ENVTABULARROWCOLORS — [binding] a paper that wraps the environment (`\let\oldtabular\tabular` …
    `\renewenvironment{tabular}{\rowcolors{1}{a}{b}\oldtabular}{\endoldtabular}`) gets no stripes and no message; pdflatex
    stripes its tables. No paper read; 1
  - ROWCOLORMIDCELL — [diagnostics] `a&\rowcolor{c}b\\` is an Error in pdflatex ("Misplaced \noalign"); ours colours the row
    in silence; 1
  - PCOLACCENTS — [alignment] a `p`, `X` or `\multirow` cell in a `tabular` on a `tabbing` line keeps tabbing's `` \` ``,
    `\'`, `\=`, `\-` (latex.ltx:16755 `\@startpbox` restores them): `\begin{tabular}{p{30mm}l}caf\'{e} L\={a}o & b\end{tabular}`
    there is 2 Errors and "cafe L ao", with one column 0 Errors and "cafe"; m cells too. Left out of SINGLES7:
    `tex_tables.rs` was held by three open batches. Fix: a primitive over `sect12::restore_accents_in_parbox` called by
    `\lx@restore@interline`. Repro `kernel-alignment/tabbing_p_column_accents_red`; no paper known; 1

## 9. Structure, notes and lists

Sectioning and numbering, footnote series and marks, lists and enumitem, tables of contents and lists of floats.

  - ETOCR — etoc (#830, issue 760): relative depth (`package-bindings/etoc_relative_depth_red`), `\etocsettocstyle` headings (`etoc_settocstyle_heading_red`); 1
  - MFTITLE — (from MANYFOOT) a series note in the title block: `\title{T\footnoteB{x}}` becomes a `<pubnote>`, so the
    series counter does not step and the body's series marks run one short (pdflatex 1, then 2); a series note in
    `\author` becomes a `\thanks` and shifts the article's own marks (Bob's `\thanks` "‡" where pdflatex prints "†").
    The frontmatter honours `\@mpfn`, or series notes get a name it treats as a note but not the title's own. Repro
    `manyfoot_series_note_in_title_block_red.tex`; 1
  - MFNUMERAL — (from MANYFOOT; NCCNUMERAL) a given numeral mark is printed through the main `\thefootnote`
    (`numbered_footnote_mark`, `latex_constructs/mod.rs`): under `\fnsymbol` a series text marked 1 shows "∗" and
    nccfoots' `\Footnotetext{5}` shows "¶". It needs a kernel route for "a mark given, not a number", and for a series
    whether the class's `\@makefntext` prints `\@makefnmark` (2609.01974: nimeart.cls:2209 `\let\@makefntext\noindent`;
    a first attempt invented a "0" mark there). Repros `manyfoot_series_numeral_marks_under_fnsymbol_red.tex`,
    `nccfoots_given_numeral_mark_under_fnsymbol_red.tex`; 1
  - MFMATHMARK — a footnote text whose mark is set in math keeps the mark's TeX source as `mark` and gets no `<tags>`
    (`mark="$\dagger$"`, the page shows "$\dagger$" where pdflatex shows "†"); kernel-wide and Perl alike
    (`\renewcommand\thefootnote{$\dagger$}`, nccfoots' `\Footnote{$\dagger$}`). (a) deluxetable's `shown_mark` in
    `make_note_tags` (a Perl divergence, KPE entry) or (b) `<tags>` for `\lx@notetext` built from its mark. Repro
    `footnotetext_math_mark_shows_its_source_red.tex`; 1
  - MFTOCSTEP — (MANYFOOT2 review, pre-existing) a series `\footnotemark<X>` in a `\caption` or section title steps the
    series counter twice: `\lx@toc@copy@neutralize` neutralizes only the kernel's note constructors, so manyfoot's
    `\MFL@makemark` `\stepcounter` runs again in the toc copy ("Cap2" over a toccaption "Cap1"; since MANYFOOT the next
    `\footnotetextA` is marked "2"); pdflatex "Figure 1: Cap1", "1 SERIES-CAP". Any package mark macro that steps a
    counter in a moving argument; needs a `_red.tex`; 1
  - MFMARKSUP — (MANYFOOT2 review, base alike) a series `\footnotemark<X>` prints a plain baseline "1" (the kernel's
    `\@footnotemark`) where the PDF sets a superscript, and nothing links it to its series text; 1
  - FNMARKDOUBLE — when raw code prints the in-text mark before a footnotetext note, the HTML shows the mark twice:
    `\usepackage{nccfoots} … Alpha\Footnote{*}{Starred note.}` gives `Alpha<sup>*</sup>` and the note's own
    `ltx_note_mark` "*"; manyfoot's `\footnotemark<X>` + `\footnotetext<X>` alike. Same on MAINDEC07 (plain-text
    mark then). No witness; 1
  - ENITDESCLEAK — inside a keyed `{description}`/`description*`, a document's own `\descriptionlabel{…}` call gets the
    key's format (pdflatex: the document's, CMBX10), and a mid-list `\renewcommand\descriptionlabel` replaces the list's
    label (pdflatex keeps the `\makelabel` fixed at the list's start, CMBXTI10; ours sans upright, the base sans
    italic): `\descriptionlabel` is the list's `\makelabel` because the kernel's `{description}` item calls
    `\descriptionlabel` (`ref_step_item_counter`); fix there, calling `\makelabel` for a `@desc` item too; repro
    `list-structure/enumitem_description_label_call_red`. Shapes: a call in the item text,
    `\item[\descriptionlabel{…}]`, the TeX.SE `\inlineitem` snippet, `\setlist[description]{font=…}` plus a call, and
    under amsart with `[font=\normalfont\itshape]` the italic carries on into the text after the call. Worse than the
    base, but no TeX Live package or class calls `\descriptionlabel` in an item, and of 938 census papers loading
    enumitem and naming it, 2 call it (both `\inlineitem`), neither in a keyed description; 1
  - ENITNESTBAREREF — a `\ref` to a bare description item nested under a labelled item reads the parent item's
    label ("Outer"); pdflatex gives the enclosing counter ("2"); keyed or key-free, the same on the base; 1
  - STARTTOCLOA — algorithm2e's float carries no `inlist="loa"`, so its `\listofalgorithms` (now a `<TOC lists="loa">`)
    is empty in HTML; `\minitoc` (minitoc.sty's own `.mtc<N>` files, no `\@starttoc`) prints nothing. No witness; 2
  - CFTHOOKTOC — tocloft's `\cfttocprehook`/`\cfttocposthook` text is dropped: the binding puts back the kernel's
    `\tableofcontents` (tocloft_sty.rs), which runs no `\@starttoc`; pdflatex prints it, no Warning on either side
    (`\renewcommand{\cfttocprehook}{Before.}\tableofcontents`). Same on base; 1
  - NEWFLOATLISTOF — newfloat's `\listof<type>s` after `\DeclareFloatingEnvironment` is undefined (`\listofdiagrams`,
    E=1, base too); newfloat.sty:101-103 defines `\listof<type>`/`\listof<type>s` (`\newfloat@listof`, :132-147: the
    kernel's `\listoffigures` with `\ext@figure` swapped). Not bound; 1
  - STARTTOCMEMOIR — under memoir a raw `\@starttoc{<ext>}` lists nothing: memoir.cls:7121 renews `\@starttoc` raw,
    without `\lx@starttoc@list` (a newfloat `\listof` there: pdflatex "Diagrams 1.1 A diagram caption", ours no
    list; base the same). Pre-existing content loss; 1
  - FRONTSECNUM — [numbering] a section in the front matter prints "0.1" in TeX (chapter 0), no number here; every book with sections
    before its first chapter; 1
  - ITEMTHEBLANK (needs a ruling) — `\item[…]` lets `\the<ctr>` be empty (Perl latex_constructs.pool.ltxml:1390), so
    `\item[(\theenumi)] B\label{y}` prints "()" and "See ." where TeX prints "(1)" and "See 1."; `\item[\fnum@fc]` gives
    "Fig. :" (TeX "Fig. 1:"); a nested list reusing the counter labels its inner item "Fig. 0:" (TeX "Fig. 1:"). Keep
    Perl's design or blank only when the tag does not mention the counter; 3
  - BOXEDFLOATLABEL — [structure] `\label` after `\caption` in an `lrbox` that a `figure` sets later (1912.01249's `delayed`) lands on the document
    or the section, not on the figure: 8 of the paper's 11 labels; the captions' numbers are right; 2
  - TITLERUNS — [numbering] IEEEtran and ieeeconf copies typeset the title more than once, so a teaser figure counts twice in the
    PDF ("Fig. 1", then "Fig. 3": 2309.06440, 2109.13160). Ours counts it once; for a ruling; 1
  - SUBNUMCASESREF — [numbering] `\ref` to the `\label` in cases.sty's `{subnumcases}{\label{h}…}` prints 5b for TeX's 5
    (1804.08508, 11 labels); 1
  - FARNOTESPILL — [notes] a `\footnotetext` far from its `\footnotemark` stays unpaired, without a message, once a
    large document is written in pieces; `--streaming=false` pairs them, so the output differs; 2
  - MAKELABELDEFAULT — [lists] a list's `\makelabel` formats `\item[x]` only, not the default label (LaTeXML issue
    2473); 1
  - THMNONAME — [theorems] a theorem with an empty name and a note prints "1Exercise name." for "1 (Exercise name)."
    (LaTeXML issue 2515); 1
  - NOTEMARKRUN — [notes] TeX sets a note's mark by running the class's `\@makefnmark`; ours sets it by its own rule and
    `note_script_mark.rs` only reads that macro's body to see a mark set in math (2205.12811). Run it, its ink the
    note's mark: `{^{a}}` and a class's own sizes and brackets come with it; 2
  - KOMABACK — [sectioning] in scrbook a chapter after `\backmatter` is numbered; scrbook.cls leaves it without a number; 1
  - FLOATFOOT — [numbering] in REVTeX, emulateapj and AASTeX a footnote inside a float takes a page number, so every later footnote is one
    too high (PDF 1, a, 2; ours and Perl's 1, 2, 3; about 100 papers of the census); 2
  - LABELCOPYTOC — [contents] a numbered `\subsection` in a label copy keeps `inlist="toc"` and a number of its own, so
    `\tableofcontents` lists it twice ("1.1 Sub 1.2 Sub 1.2 Later" for pdflatex's "1.1 Sub / 1.2 Later"); the `<item>`
    takes `inlist="toc"` from an `\addcontentsline` in the copy. As before this batch; 1
  - APPENDIXINLABEL — [sectioning] `\section*` after `\appendix` inside a label's `\parbox`: 2 Errors "`ltx:appendix`
    isn't allowed in `ltx:block`" (pdflatex 0; 0 outside a label). As before this batch; 1

## 10. Bindings

One package or class binding each: missing commands, options, copies shipped with a paper, raw against bound loading, the Rhai binding API.

  - QA44 — Thin the remaining bindings family by family (raw package + semantic overrides); 5
  - QA63 — XeTeX / LuaTeX emulation modules by the intended engine; 5
  - MHCHEM-BM — the mhchem binding (stage 1 merged as #850, DG's tentative A0 markup) awaits Bruce Miller's feedback and refinements; stage 2 (MHCHEM4): arrows, `+` between species, bonds, amounts, the charge's meaning, MathML intent annotations on the presentation branches (DG 2026-11-14); a braced `{\mathop…}` typed as Op; signs in script style keep Core's Bin/Rel/Punct space (MSPC's `script_style_rel_has_no_thick_space_red`); 3
  - PSFR — psfrag replacements rendered into the figure (after PSF1's Warning); 5
  - DTLR — DTL1d's REDs: `\multiply` overflow keeps the register (`multiply_overflow_keeps_the_register_red`), pgfmath function results clamped silently (`pgfmath_function_overflow_clamped_silently_red`), acmart loads setspace outside `manuscript` (`acmart_setspace_only_in_manuscript_red`, 2409.07148; Perl the same) (DTL1d); 3
  - DTLX — DTL1d's counted pre-existing overflows (varwidth → VARW): a subscript-only math box of height 0 (2503.14426; Perl too; HARD), pgfplots `y expr` (2407.10017), xymatrix/tikz shapes (1409.3605, 0704.0778, 2409.07148, 2408.05806, 2411.12316), 1103.1294's cap (TooManyErrors sooner; nicefrac in xymatrix) (CL164); CX171 (`2026-11-13_CX171_report.md`): 2606.14412 (IEEEtran + circuitikz: 55 E, pdflatex 0 `!`; QA11A, PR #872 merged: 55 → 0; a `bending` start tip on a degenerate bezier — the native `\pgfmathreciprocal@` (pgfmath_code_tex.rs:2623) reads its divisor as 0 where TeX has 22.76184, pgflibrarycurvilinear.code.tex:98; 4-line repro scratch_CX171/r/m1.tex: Rust 64 E, Perl 4 E, pdflatex 0), 2605.31088 (pgfplots log axis `declare function` at small x, 4 E); 5
  - CMPJR — cmpj residuals: renamed copies (cmpj2e, cmp2em: 0903.4566, cond-mat0511115) stay raw with "?"; txfonts `\re@DeclareMathSymbol` undefined; `\refaddr{nokey}` prints a dangling `\ref` where pdflatex prints "?" (CMPJ1; REDs `cmpj_renamed_copy_refaddr_prints_question_marks_red`, `txfonts_re_declaremathsymbol_undefined_red`); the address list's residuals — a group across items loses the number and bold, counted (`cmpj_address_list_group_across_items_red`), a tagged `\item[a]` keeps the list whole, counted (`cmpj_address_list_tagged_item_kept_whole_red`), `\ukrainianpart`'s second title page's names hold the first page's addresses (`cmpj_ukrainianpart_addresses_of_the_second_title_red`, 1212.6367, pre-existing), an item copied onto several names repeats its `labels=` and the HTML links go to the last copy (CMPJ2/3, revCMPJ); Reach (census 2026-11-24): 12/30k ≈ 1116 papers; 3
  - BEAMSLIDE — beamer's faithful Perl frame model (`ltx:slide` in `ltx:slidesequence`, Perl `beamer.cls.ltxml`) in place of the document-top frontmatter fallback for `\titlepage`/`\maketitle` in a frame (`beamer_cls.rs` `\titlepage`; P12's follow-up, `perfect_kernel/archive/PLANS_DONE_PHASE56_2026-09-27.md`; witnesses beamerthemecelestia demos, beamerthemeNord, beamertheme-simpleplus).
    Direction (owner ruling 2026-12-10): Perl omits the beamer HTML deliverable on purpose; a slideshow layer (the
    faithful `ltx:slide` model, then an embedded CSS+JS presentation mode) is a later surpass-Perl goal, not v0.8.1;
    deferred with all beamer work until the slide-output stage; 5
  - RHAIR — Rhai residuals (#829, #849, #860; OD #1030, #1031, #1035): `#tags` in a text-level template (`rhai-bindings/tags_in_text_red`); a gullet-only one-argument macro (`gullet_only_on_one_arg_macro_red`); `IfCondition` on an argument-taking conditional with too few arguments is silent where Perl dies (#849); `fontdecode_encoding_ignores_family_map_red`, `stringify_dimension_red`, `trimmedcommalist_trailing_comma_red` (CHEAT3b, #860); the `Invocation` error stub; `counter_value`'s Warning on an undefined counter (the imperative constructor's space and `afterDigest`'s `($stomach, $whatsit)` are green: #909 OD #1079, #908); 3
  - RHAIPOLR — the Rhai polish's residuals (#906, #908, #914): the locator walk ends an all-sourceless walk on the
    innermost mouth and gives none for a sourceless mouth alone, where Perl keeps the last mouth examined, the
    outermost, and prints its `String; line …` (`gullet.rs` `get_locator_opt`/`get_locator_from_start`,
    Gullet.pm:150-157; message text only; RHAILOCWALK); a TeX-level message raised by a `.rhai` binding's `RawTeX` names
    no binding file, where Perl's `Mouth::Binding` gives `at slp.sty.ltxml; line 2` (Mouth/Binding.pm:42-49; open a
    binding mouth while a `.rhai` file loads; RHAIRAWLOC); Perl stops after an initialization error, we go on
    (RHAIINITABORT); deprecated-alias Warnings and the option-key Error name the `.rhai` file but no line (no call
    context at the registrations; RHAIDEPLINE); `\usepackage{misn}` may load a bare `misn.rhai` (a class request too):
    accept only `<name>.sty.rhai`/`.cls.rhai`, or log an Info naming the file (RHAIBARE, unverified); two bindings with
    byte-identical source share one AST (`SCRIPT_CACHE` keyed by source), so one deprecation Warning for both
    (RHAIHOOKSRC); 3
  - RHAIDEPREM — (issue 716, kept open with this list 2026-11-27; DG 2026-11-18: the shims stay through 0.8.0 and go in the release
    after) remove the Rhai deprecated aliases:
    - the 25 `**Deprecated**` rows of `latexml_contrib/src/script_bindings/API.md`, `mod.rs` `DEPRECATED_ALIASES`;
    - engine.rs `whatsit()`, argString/propertyString, document.getProperty(ies), assign_value/assign_global/lookup_value;
    - the old closure arities (`afterDigest: |whatsit|`, `properties: |x|`), the string comparisons, the Number-to-int bridge.
    The guards flip from "warns" to "unknown function"; regenerate API.md and CHEATSHEET.md, mark RHAI_BINDINGS_GUIDE.md's migration
    table "removed in 0.8.1", and add a CHANGELOG BREAKING line. RED `gullet_only_on_one_arg_macro_red` turns green. On demand: the 15
    calls CHEATSHEET.md lists as missing. Close 716 when the removal lands; 2
  - NICEO — nicematrix: 2206.12224's second trailing key list (`package-bindings/nicematrix_second_trailing_options_red`); NiceArray's `tex=` reverts to `\left.\begin{array}…\right.` and drops `\Block` (pre-existing) (#839, issue 736); 1
  - IMPFC — import: a filecontents file under an import directory (`package-bindings/import_filecontents_file_under_an_import_dir_red`; #830, issue 772); 1
  - BABELINPUT — (LTXOWN review, pre-existing) `\input babel.def` in a LaTeX document with no copy raises 9 Errors
    (`\bbl@trace`, `\bbl@ifshorthand`, `\bbl@bidimode` …) where pdflatex has 0; and aa.cls with
    `\usepackage[english]{babel}` (1004.1914) gets no document `xml:lang` where a plain article gets `en`; 1
  - ALGOVINTAGE — old shipped algorithm2e copies (#920; synthetic unless named): release 1.16's `ruled` test reads
    `\algostyle` at load (`algorithm2e_sty.rs` ~359-362), so a later `\restylealgo{ruled}` closes ": " where pdflatex
    prints "Algorithm 1 …" (decide at caption time); a 2003/10/10 copy under `french` prints `##1:` without
    `\algocf@typo`, ours " : "; old copies' `\ifalgocf@procnumbered` / "Boolean algocf@func undefined" (0810.3203,
    0911.2801); prooftrees' bare `\forest … \endforest` is still a stub, its trees not drawn, one counted Warning
    (2606.20837, 2412.10588; a forest batch); 3
  - CLUSTFIXR — run 397's Error clusters' leftovers (#921-#923): `\documentstyle[PASJadd]{PASJ95}`'s `\draft`
    (PASJadd.sty:46; astro-ph0003107, astro-ph0002344; ~10 census papers): a small PASJadd binding or the shipped files
    read raw; pasj00's `\Published{}` (pasj00.cls:113; 0712.0877, astro-ph0701328) → `\lx@add@date[role=published]` with
    its own A/B; the `\@part` lock (`latex_constructs_rust_only.rs:146`, for KOMA) refuses jpp.sty:608-609's
    `\gdef\@part{0}`, a stored number (astro-ph0207068; ATPARTLOCK); astro-ph0107268 picks the dvips l3 backend where a
    minimal psfig file picks pdftex (DVIPSBACKEND; bisect); an old aipproc `\author{A, B, and C}` with many names gives
    `merged_creators` (astro-ph0011502, astro-ph0604126; AIPPROC-MERGED, frontmatter splitting); COPERNICUSINTRO is its
    own v0.8.1 row (DG 2026-12-09); 3
  - PERPAGE — (from MANYFOOT) `\usepackage{perpage}\MakePerPage{footnote}` warns "`\c@pchk@footnote` is not a register"
    at every step: perpage.sty:68-75 makes `\c@pchk@<ctr>` a macro that LaTeX's `\@stpelt` runs, and our `\stepcounter`
    resets by register (Perl's `ResetCounter` alike). (a) a perpage binding with `\MakePerPage`/`\MakeSorted` as counter
    no-ops, as footmisc's `perpage` option; or (b) a kernel reset that runs a macro `\c@` the way `\@stpelt` does. Repro
    `perpage_make_per_page_reset_red.tex`; census 16 perpage, 14 `\MakePerPage` per 30k; 1
  - BINDFID — the long-term binding standard (DG 2026-11-20: "we *eventually* want very principled and complete
    bindings for each .cls and .sty that requires non-trivial semantic mapping … incrementally, as our sprints allow,
    while working on improving arXiv's fidelity and satisfying user reports"): a binding that stands in for a real file
    reproduces the file's observable effects — the files it loads or marks loaded (thmtools' four subpackages), where
    each command is legal (amsfonts' `\newsymbol` is a body-legal `\global\mathchardef`, not the preamble-only
    `\DeclareMathSymbol`), each macro's shape (a stored value vs a macro with parameters: EDP's `\@subjclass`), the
    definitions of the mode it runs in (amstex.sty under `\documentstyle` has no `\matrix@check`), and its own package
    loads with their options (natbib from elsarticle/acmart/jmlr/jheppub; no invented loads, as cvpr's was). A binding
    that reuses another binding's definitions calls them as Rust code and never loads a file the real one does not load
    (DG 2026-11-21: "reuse as Rust code, without the side effects of declaring auxiliary package and class bindings as
    loaded"; Perl's emulateapj.cls → emulateapj.sty and svjour3 → svjour shortcuts read 1305.6912's and 2110.05134's
    shipped copies; REGFIXH), while every file the real one loads itself is loaded as a real load, with its options and
    a shipped copy read (DG: "we still want to faithfully load LaTeX dependencies that the original packages and classes
    load themselves"). Witnesses:
    the v0.8.0 regression check (PR #958 and the REGFIX-D/E batches, ~430 papers). Steps: extend
    `tools/perfect_kernel/binding_conformance.sh` to compare a binding's loaded-file marks and preamble-only commands
    with the real file's; then audit the bindings in order of arXiv reach; 5
  - RESTATEKEY — thm-restate residuals: the `restate=` key's `\x*` prints the first number where pdflatex reads the
    last from the `.aux`; `restate=` on a wrapper environment unprobed; 2609.31596's `\renewcommand{\thecorollary}
    {\ref*{#1}.#2}` ignored (theorem numbering, "Corollary 9" for pdflatex's "8.1"); 1
  - BINDRES — the binding fixes' residuals (REGFIXH, REGFIXI, REGFIXK, REGFIXL): no harvard binding (HARVARDCITE; Perl
    none; 17 IUCr papers; 2504.07452's `\citeasnoun` prints a bold "?", "[]" before every bibblock, keyless bibitems;
    2505.20965; option: a thin binding routing `\citeasnoun`/`\citeyear` to the kernel cite); emulateapj's `\textwidth`
    is 345pt where emulateapj.cls:334-335 sets 7.1in and `\columnsep` 0.3125in (EMULATEAPJWIDTH; 1612.09425's f1:
    pdflatex ≈231pt, ours 155pt; 0812.1578; its own A/B, it moves every emulateapj paper's widths); `[epj]{svjour2}`
    papers never get the EPJ panel page (SVJOUREPJPANEL; hep-ph0608235; svjour_cls.rs:82 `is_document_class("svjour")`);
    BINDFID's audit list: aas_support (aas_macros, deluxetable), svproc (aas_macros), paspconf (aaspp), emulateapj's
    base class aastex (the real one is REVTeX), sv_support's unconditional natbib (svjour3.cls:68 only under its
    option); `\meaning\text` shows `\lx@text` where pdflatex shows `\protect \text ` (OD #1104; robust needs the lock to
    hold the inner `\text␣`, OD #568); `\bibitem[\lab]` with an argument-taking `\lab` (BIBLABELARG; pdflatex 2 errors,
    we 0 and cite `[L]`; mnras's `\citeauthoryear` label: pdflatex 2 errors, one per `\write`, we 1;
    `$\frac\text{a}{b}$`: pdflatex 37 errors, we 0 with `tex="\frac{\text{}}{a}{b}"`); ulem's `\ul` runs through an
    `\end{…}`/`\endgroup` at its depth and past a closing `$`, and a cell-end-closed line loses the cell's right border
    (pdflatex fatal; RED repros under `loader/ulem_declaration_*`), and a document's own underline macro through
    `\useunder` in a `\multicolumn` still errs; breakurl's `\burl` URLs print as sans text without a link, as pdflatex's
    `.bbl` fallback since REGFIXU (2403.06633; a binding `\burl` = `\url` would be a surpass); 3
  - BABELTILDE (pre-existing, Perl too) — under babel, `x~y` gives "x y" with an ASCII space: babel's `~` shorthand
    `\leavevmode\nobreak\ ` (babel.sty:1504) digests its `\ ` to a plain space and the no-break is lost; TeX prints a no-break
    space (U+00A0). The default labels end in U+00A0 since MANFM2 (OD #1136); body text does not; 1
  - ACRONOLIST — acronym's `nolist` prints no list (acronym.sty:79, :261-293); Perl's and our `{acronym}` always emit a visible
    glossary (`acronym_sty.rs` sets `\ifAC@nolist`, never tests it): 2504.20545 lists 32 entries its PDF never shows (PERL-ORIGIN).
    ~52/30k. EASY: under `nolist` the entries become Meta `ltx:glossarydefinition` (`\ac` keeps its text), no list — DG (the
    charter's "generated content follows Perl"). `printonlyused` (8/30k) deferred: post lists only referenced entries but reads
    other roles and sorts. RED `package-bindings/acronym_nolist_prints_no_list_red`; 2
  - CCGLYPH — (Gemini ICONGLYPH.2, verified: `fc-list ':charset=1f16d'` = 0 here) ccicons' Unicode 13 CC icons (U+1F10D-1F10F,
    U+1F16D-1F16F) render as tofu on a stock Ubuntu in Chrome and Firefox under LaTeXML.css and ar5iv.css (fonts-noto-core's
    old Noto Sans Symbols 2 lacks them); ⊜ ☡ ⧉ ◜◝◞◟ ◡ render. Options for DG: ar5iv-fonts imports Noto Sans Symbols 2 (online
    ar5iv only) or an embedded OFL 6-glyph subset with `unicode-range` (both stacks, offline) — embedded per the
    self-contained-binary rule; 1
  - XARGSCOUNT — (INTW5 review, KPE #1336) xargs declarators do not go through `latex_arg_count`, so a bad count there
    is not checked (Error + clamp 0..9) like every kernel declarator; read the count as a number
    (`package-bindings/xargs_argument_count_unparsed_red.tex`); 1
  - MATHTOOLSX0 — (INTW5 leftover) `\DeclarePairedDelimiterX\ci[0]{(}{)}{i}` then `$\ci$`: `mathtools_sty.rs` `n.max(1)`
    reads an argument the command does not take (the closing `$`: Missing $ inserted, unparsed math), and mathtools's
    own "Macro need 1 or more arguments" is not raised (pdflatex 1 `!`, "(i)"; Perl 0 errors, "(i)");
    `package-bindings/mathtools_paired_delimiter_x_zero_arguments_red.tex`; 1
  - LIPICSV2024-DECL — (LIPICSRESTATE 2026-11-28: the lipics binding loads thm-restate where the paper's shipped copy declares
    `\DeclareOption{thm-restate}` — lipics-v2019 from v2.2 (2019/07/19) on, 9 of 63 shipped copies, not v2.0 (1811.04136) — and
    with no copy as the document asks; guards `perfect_kernel_batch66h::{lipics_v2019_ignores_thm_restate,
    lipics_v2019_copy_declares_thm_restate, lipics_v2019_without_a_copy_honours_thm_restate}`) lipics-v2024's own option list is
    unverified: no shipped copy in the census or CorTeX; check the first one seen; 1
  - QEDSYMBOL — (issue 1033's writer, 2026-11-28) amsthm ignores an author's `\renewcommand{\qedsymbol}{…}`: ∎ is printed where
    pdflatex prints ■ or "QED"; Perl the same (`amsthm.sty.ltxml:132` `\let`s `\qedsymbol` to `\qed`). 337 of 35,942 papers
    redefine it (a source scan). Repro
    `package-bindings/amsthm_redefined_qedsymbol_is_ignored_red.tex` (lands with PR #1039). Fix: `\qedsymbol` a macro defaulting to
    `\openbox`, `\qed` reads it, and in math only a redefined symbol is wrapped in `\hbox`. Mind that the binding `\let`s `\openbox` to
    `\qed` too (`amsthm.sty.ltxml:133`), giving ∎ where pdflatex's default `\openbox` is □, so the default glyph needs its own
    decision; own A/B; 3
  - TITLEFMTNORMALFONT — `\titleformat{\chapter}{\normalfont\huge}…` (mythesis.cls:43-44, 1204.1953) prints a literal `\normalfont`
    at each chapter title on 0.8.0 and main (the titlesec path); reach unknown — census before choosing row R or LONG_TAIL; 3
  - AMSPPTCLASSPI — (AMSPPTMAT review; row R: reach unknown — of the 5,200 amsppt papers (CorTeX) at least 2,602 name `\documentstyle` (those that also use the matrix family), the class route's share not censused; the PI is invisible in HTML) `\documentstyle{amsppt}` alone (the class route; `tex_job.rs` ~:210-216 returns `Tokens!()`)
    emits no `<?latexml class="amsppt" amstex="true"?>` where Perl does (TeX.pool.ltxml:60-65); now cheap since AmSTeX's
    `\documentstyle` survives the pool load (OD #1179); 1
  - COPYREQUIREPKG — (E2, 2604.16007; DG decision #9 pending) a shipped class copy that adds a `\RequirePackage` beyond what our
    binding loads (acmart.cls v2.14:673 `\RequirePackage{cleveref}`) loses it, since the binding wins over the copy
    (FIDELITY_CHARTER:283-288): `\Cref` undefined, 57 Errors (Perl 94, the same cause), pdflatex clean; recommendation: honour a
    copy's extra `\RequirePackage` lines as part of the copy-routing design (COPYTHENREAL), not per class; 3
  - RHAISTRBODY-NOPACK — (RHAISTRBODY review, pre-existing) `expandable.rs` ~:808 couples the balance check to
    `nopack_parameters`, so a Tokens body given `nopackParameters` explicitly skips the Fatal Perl still raises
    (Expandable.pm:33-35); 1
  - RHAIDEFMACROTOKENS — (Rhai API gap) `DefMacro("\\x", Tokens([...]))` is "Function not found: DefMacro (string, Tokens)", where
    Perl's `DefMacro` takes a Tokens body (Package.pm) and our `DefMacroI` does; add the overload (one name, one meaning across
    Perl, the Rust macro and Rhai); 1
  - PGFTAN90 — (PGF259 review, pre-existing) pgf's `tan` is sin × `reciprocal`(cos) (pgfmathfunctions.trigonometric.code.tex:188-200),
    so pdflatex prints tan(90) = 1.0, after `! Package PGF Math Error: … 1/0.0` and `! Arithmetic overflow` (pgf 3.1.11a);
    ours uses f64 `tan` and clamps to 16383.99998 with `Error:pgfmath:overflow`. Fix (keeping an Error):
    `pgfmath_divide(sin, cos)`, after checking byte identity on pgfplots papers (f64 `tan` and sin/cos may differ in the last
    digit); census first; 1
  - SIUNITSDOC — (ODR7 delta review and DOCS1202 review, older doc errors) `siunits_sty.rs`'s `//!` doc (:3-7) says Perl
    leaves `\metre`, `\meter`, `\second` and `\kilo` undefined, and its #565 text says `$221\usk\meter$` loses its unit;
    both false: Perl renders all four (SIunits' own commands, `\addunit`, `\usk`, …, stay undefined) and gives
    `tex="221\usk\mathrm{m}"` with only `Error:undefined:\usk`, where pdflatex prints "221 m" (the "shim's `\relax`"
    wording at :28 is about our own siunitx binding and stays); the catalog cell for #565 carries the same claim;
    correct both; 1
  - AMSTOCINTERNALS — amsppt.sty:477 `\toc@` is still undefined (1306.2002); a raw copy of
    :444-498 made 1306.2002 Fatal (Document:Malformed, empty output), mechanism not isolated (a plain
    `\setbox0\vbox\bgroup…\egroup` from a macro converts as pdftex does); take the repro from label.def's
    `\@contents@` path; 1
  - AMSVERTCLOSE — (AMSTEXWAT) label.def's figure/caption code closes a group our `\midinsert`/caption opened in another
    mode ("Attempt to close a group that switched to mode vertical", `\@tempa` undefined; 0902.2281, 0907.1809
    tripods.tex:1169-1172); not root-caused; 2
  - LABELDEF-XY — (AMSTEXWAT) a raw `\input xypic` under AMS-TeX ends `Fatal:TooManyErrors` (`\xylet`, `\xydef`,
    `\stripRCS` undefined at xyidioms.tex:58 / xy.tex:118; 1803.00535); 1
  - AMSPPTCOPIES — (AMSTEXWAT census) papers copying amsppt's `\tenpoint` body hit amsppt.sty:157-183 internals
    (`\ifsyntax@`, `\bigsize@`, `\dotsspace@`; 1403.3323, math0011129 Fatal, q-alg9709001); 1
  - EMOJICP — sweep the symbol tables for other default-emoji code points (emoji-data.txt) that need U+FE0E, as
    `\medcirc`/`\medbullet` now carry; 1
  - PJABEGIN — (RUN423EQSTAR5 residual, `agent_reports/RC_RUN423EQSTAR5_2026-12-04.md`) 1109.1381's raw `pja00.cls`:260-268
    redefines `\begin` as the kernel's `\csname #1\endcsname`, so an environment opened by its `\name` form sets no
    `current_environment` and `\end{name}` errs (5 Errors; Perl the same on an inline copy; prior art KPE #1148); HARD; 2
  - WRAPNAMEDOC — a bare capture of `\document` (a body naming the constructor, e.g. standalone.cls's own wrapper,
    `\appto\document`, xcomment's) is not run as the document's wrapper, so its text is lost ("Body." where pdflatex
    prints "XBody."); Perl the same. Option C+ makes it a one-line change, but it changes every standalone-class
    document (72 census papers) and achemso's appended `\maketitle` (74): its own A/B first; 2
  - STANDALONEENDWRAP — under the standalone class an `\enddocument` wrapper's text is lost (pdflatex "Body.POST"); 1
  - SUBFILEENDWRAP — a sub-file's `\end{document}` runs the main document's own `\enddocument` even with no `\document`
    wrapper, losing the text after it; base the same; 1
  - SUBFILESPACE — `\subfile` splits the paragraph and drops the space after the sub-file's text ("SUBMain"); base the
    same; 1
  - MAKEFRAMEDSTYLE — an author's `\MakeFramed` environment is a block with no frame (DG 2026-12-04): read the shape of
    the author's `\FrameCommand` without typesetting it (`\colorbox` → background colour, a leading `\vrule` → left bar,
    `\fbox`/`\fcolorbox` → rectangle). Witnesses 2107.08761 (knitr chunks, background), 2309.06771 (`\fbox`), 2003.04755
    (bar), 2510.25953 (iau abstract); the same reader could serve a renewed `{leftbar}` (2407.16522); 2
  - NICEBLOCK-SUBGRID — `\Block{3-3}{\begin{bmatrix}…\\…\end{bmatrix}…}` (2405.21060): the sub-grid test counts the
    `\\` inside the body's own `bmatrix` as block lines and wraps the body in a 1×1 `array`; content is right, with
    one extra Array level in `text=`. Fix: count only `\\` outside `\begin…\end`; 1
  - HDOTSFOR-OPTS — `\Hdotsfor[color=red]{2}` and `\Hdotsfor{2}[color=red]` put the option text into the matrix
    (pdflatex prints none): `\Hdotsfor`/`\Vdotsfor` read no option slot (nicematrix.sty:5148, :5233, argspec
    `m m O{} E{_^:}`). Fix: the same `OptionalBalanced` reader as `\Cdots`; 1
  - ARABTEXVERB — [binding] two `\verb` gaps under arabtex: (a) alatex.sty:34-41 replaces `\verb`, so under arabtex an
    inline `\verb|a%b|` is `<text font="typewriter">` instead of the binding's `<verbatim>` (the text is kept, the
    markup lost); the fix restores the kernel's `\verb` as ARABTEXBEGIN restores `\begin`/`\end`, and flips the row of
    `arabtex_utf8_wrapper_environment_ends_at_its_end.tex` that pins the typewriter text; synthetic; (b) `\verb` or a
    `verbatim` inside an `arabtext` body under utf8: the body is read ahead, so a `%` starts a comment before `\verb`
    sees it; text after it is lost and a literal `\end{document}` can print (TeX errs "Illegal arabic command: \verb"
    too). Probes `scratch_revARABTEXBIND2/p/a02*`, `a03*`, `a06*`; 2
  - TCBKEEPCAP — tcolorbox `listing remove caption=false` loses the listings caption ("Listing 1: KeptCap" in the PDF,
    nowhere in ours) and the next plain listing is numbered 1 where pdflatex numbers it 2 (base the same). Probe
    `scratch_revLSTDEINIT/p/q2_tcb.tex`; 1
  - GLSSUBNAME — a sub-entry's name is printed in the list under glossaries' default `list` style, which pdflatex does
    not print. Same on MAINDEC07. No witness; 1
  - PGFLITTEXT — a literal's own text is not kept: `\pgfmathparse{(1.500)}` pdflatex 1.500, ours 1.5; `.5` .5, ours
    0.5; `frac(626.10)` 0.10, ours 0.1 (round.code.tex:83-105 splits the operand's text). `sqrt`, `pi`, `e`, `int`,
    `frac` and a declared function keep theirs; 6 of the oracle's 8 mismatches; 2
  - PGFLOGTINY — `ln`/`log2`/`log10` of an operand below 1sp: pgf errs and runs its series on 0
    (`log2(0.0000061)` pdflatex -15.7878), ours the f64 log (-17.32275), no Error; 2 of the oracle's 8; 1
  - PGFSETLEN — `\pgfmathsetlength{\dimen0}{…}` typesets the expression and sets another register (base too); 1
  - PGFTRIGRAD — `trig format=rad` is ignored by the natives: `sin(1)` pdflatex 0.84143, ours 0.01746; 1
  - PGFVECLENOVF — `veclen(12000,12000)`: pdflatex 11.3136 with "Arithmetic overflow" (its `\multiply` wraps), ours
    16383.99998; 1
  - PGFUSERUNITS — a declared function's body that parses a unit (`\pgfmathdeclarefunction{q}{1}{\pgfmathparse{
    sqrt(#1)}}`, `q(16pt)`) declares units for the outer parse (pdflatex 4.00000, ours 4.00000 with units, base the
    same); the body's group ends them in pgf, while pgfplots' bar width (2110.14597) relies on ours. Drawn geometry
    moves: `({q(16pt)},0)` is 113.81097pt in pdflatex, 4.0pt in ours; 2
  - PGFUSEREMPTY — `g()` of a 0-argument declared function: pdflatex empty, ours its value (base too); 1
  - PGFRADIX — `hex`, `Hex`, `oct`, `bin` print the decimal: `hex(2150)` gives 2150.0, pdflatex 866 (base too); 1
  - PGFFACTOVF — `factorial(8)`: pdflatex 13440.0 (its own overflow wrap), ours 16383.99998 (base too); 1
  - LTXUTILTAB — ltxutil's `\switch@tabular` path (ltxutil.sty:921-1031, `\@array@ltx`/`\@tabclassz@ltx`, taken when
    array is unloaded): `\documentclass{article}\usepackage{ltxgrid}` + `\begin{tabular}{|c|c|}a&b\\\end{tabular}`
    gives 0 Errors but a `<tabular class="ltx_markedasmath" vattach="bottom">` with `align="right"` cells and the `|`
    rules as `<rule>` inside them; pdflatex centres them (Perl, which does not raw-load ltxgrid, gives `border="l r"`).
    2502.03242's two `|c|…|` tabulars take this path since QAPRELOAD: 176 cells right where the base, with its 183
    Errors, had 160 centred; 2
  - QAONECOL — quantumarticle.cls:344-351 loads ltxgrid in twocolumn mode (its default) and defines `\twocolumn` and
    `\onecolumn` through `\twocolumngrid`/`\onecolumngrid`; the binding (as Perl) does not, so a paper's own
    `\usepackage{ltxgrid}` undefines them (ltxgrid.sty:1356, :1419): 2510.09575 2 `undefined` Errors at `\onecolumn`
    and `\twocolumn`, pdflatex 0. Loading ltxgrid in the binding takes every quantumarticle paper through LTXUTILTAB
    first; 2
  - GLSXUNSRTLINK — (issue 1208, named in its closing reply) glossaries-extra's
    `\printunsrtglossary`/`\printunsrtglossaries` lists every entry, but `\gls{ERP}` is not linked to its `\glstarget`
    anchor `glo..ERP`; pdflatex links it. Repro: `\usepackage[abbreviations]{glossaries-extra}`,
    `\newabbreviation{ERP}{ERP}{…}`, `\gls{ERP}`, `\printunsrtglossaries`. No witness; 1
  - AGUOLDKP — [binding] the unbound AGU classes read raw (agujournal, agujournal2018, agujournalarxiv, agujournal2025)
    set `{keypoints}` as a starred heading over a body `itemize` and `\correspondingauthor` as a footnote: words kept,
    no frontmatter note (agujournal2019's binding, AGUKEYPOINTS). 1802.08867 (agujournal), 1802.07556, 1807.03239,
    2002.03473 (agujournal2018), 1702.02881 (agujournalarxiv), 2604.13291 (agujournal2025); 2
  - LSTCOLUMNINTERNALS — [binding] listings' `\lst@column@fixed`, `@flexible`, `@fullflexible`, `@spaceflexible`
    (listings.sty:627-660) are undefined in our binding (Perl's too, listings.sty.ltxml): a style naming one, as
    `commentstyle={\lst@column@fullflexible\color{teal}}` does, errs once (pdflatex 0); the binding models no column
    boxing, so empty macros are its faithful form. Witnesses 2312.13828, 1411.7188, 1511.04380; 1
  - ASLINANY — [binding] asl.cls's own amsmath copy (asl.cls:2430) tests `\ifinany@`, which our `{equation*}` never
    sets: `\begin{split}` there errs "won't work here" (0705.0395, 4 Errors; pdflatex no split error); 2
  - LTERRSEV-AA — [binding] (LTERRSEV, DG 2026-12-02) longtable's `\LT@err` stays an Info (OD #1197) until no paper gets
    a false Error. aa.cls's wrappers (#1130) and aalongtable.sty are done (AALONGEXT: a file that loads the file it
    declares is that file's extension, read raw, OD #731 rules 0 and 12). Left, LTCHECKFREE: a paper's own longtable
    copy without the column check, declared longtable, still meets the binding's check, so the Error gives a false Error
    there (astro-ph0411798's mytable.sty, longtable v4.10 with `\if@twocolumn\LT@err` commented out; pdflatex 0; REDs
    `own_copy/longtable_copy_without_the_check_red.tex`, `longtable_shipped_without_the_check_red.tex`). The fix would
    let such a copy keep its own `\longtable` (OD #731 rule 1): a design call for DG. Then raise `\LT@err` as
    longtable.sty:47 does, after an A/B with 0 false Errors; 2
  - IJCAINATBIBRESET (RED) — [binding] natbib's `\reset@natbib@cites` re-installs its `\citename` at every `\bibitem`
    while ijcai borrows natbib, so a document's own `\citename` inside a bibliography entry errs (2 errors; pdflatex 0).
    Repro `package-bindings/ijcai_document_citename_inside_a_bibitem.tex`; theapa_sty.rs:100-104 has the same family
    (1708.02153); aclap, colacl and fullname borrow natbib the same way (ACLAP); 1
  - NOSKIPRESET — [binding] (LTCHECKFREE; DG 2026-12-04 interim, normal ranking) clear `\if@noskipsec` at
    `\begin{document}` (latex.ltx:9509), add fancyvrb's vertical-mode `\par` (fancyvrb.sty:646), restore
    longtable.sty:93 in the binding's `\longtable` and remove OD #1202's stock keep; witnesses
    `paragraph-mode/noskipsec_reset_by_document_red.tex`, a changed copy keeping the :93 line (empty paragraph before
    each table); 3
  - SELINPUT — [binding] selinput.sty:52-101 tests encodings through inputenc's byte machinery and errs once (88 papers,
    run 423; text right for UTF-8 sources; pdflatex 0 `!`). Fix (RAWBIND2 part 2): a binding picking the encoding
    natively from the mapping's bytes. Witnesses 1901.03618, 1901.08989, 1903.09609; 3
  - LSTTITLECAPTION — [binding] a listing with both `title={T}` and `caption=…` loses "T"; pdflatex prints it over the
    listing and puts the caption only in the list of listings (r0 and r1 the same); 1
  - EQALIGNTWOREFS — [binding] equations.sty's `{eqaligntwo}` (raw `\halign` in one equation) puts every row's
    `\label` on that equation with no number: `\ref` prints nothing where pdflatex prints "1, 2"; the EQALIGNNO
    eqnarray build over four columns is the likely fix (binding numbering); 1
  - AIPPROCIFTHEN — [binding] aipproc's binding, as Perl's, loads no ifthen: hep-ex0402009 typesets both
    `\ifthenelse` branches, 52 "Attempt to end mode math" Errors from the unused branch's `$\rho\$` typo
    (beauty_vub_proceedings.tex:737). The class is not in TL 2025; 1
  - IFSTUBPSTPOLAR — [binding] pst-plot's `\ifPst@polarplot` (pst-plot.tex:935
    `\define@boolkey[psset]{pst-plot}[Pst@]{polarplot}`) is undefined under our pstricks binding: 1 Error, first met
    in an `\edef` whose text closes it, so the false branch is read (1809.02037, 2309.05048: 1 Error each); 1
  - VERSIONEDLOCALSTY — [binding] the versioned-package fallback reads TL's mathtools for a paper's own
    mymathtools.sty (2207.12807: `\DeclareTermOperator`'s `\ifteTm` undefined), not the paper's file; 1
  - LTCAPMID — [binding] (issue 1250; LTCAPORDER folded in) a body `\caption` written between body rows is set at the
    tabular's nearer edge (the shown head's rows and the body rows before it against the body rows after it and the
    shown foot's, a tie at the top), where pdflatex prints it between those rows (LTCAPORDER's `A & B\\
    \endfirsthead 1 & 2\\ \caption{Body cap}\\ 3 & 4\\`: ours after the tabular, one row off; Perl `HEAD_CAPTIONS ||
    CAPTIONS`, longtable.sty.ltxml:51; ours `longtable_sty.rs` after_digest); a caption cannot sit in a tabular row
    (OD #1187, #1268); no words lost. A row that shows ink but no text (only a `\rule`, `\mbox{}` or an empty
    `\parbox`) is not counted, so such a caption can land one row off too; 1
  - LTLEADHEAD — [binding] (issue 1250) a body caption written right after a head group, captioned or not (`A & B\\
    \endhead \caption{First row}\\ 1 & 2\\`; `\caption{H}\\ A & B\\ \endhead \caption*{note}\\ 1 & 2\\`), is set
    before the tabular, above the head row A B, where pdflatex prints it between the head and the body; no words
    lost; 1
  - SUBPREAMBLEGLOBAL — [binding] (issue 1251) under `\usepackage[subpreambles|sort|print]{standalone}` pdflatex
    gobbles a sub-file's preamble, writes it to `\jobname.sta` and on the next run executes it in the parent's
    `\AtBeginDocument`, globally (standalone.sty:558-574): a sub-file's `\standalonetrue` flips the parent's
    `\ifstandalone`, two sub-files' same-named `\newcommand`s clash; `print` also drops the sub-file's body
    (:669-675). Ours runs each preamble in place, scoped to the sub-file (DG 2026-12-09), and keeps the body; guards
    `perfect_kernel_batchissue1251` (its `[subpreambles]`/`[sort]` rows) and the #311 guards. The shape a user meets:
    a parent that uses, after the `\input`, a macro only the sub-file's preamble defines — pdflatex (two runs) 0 `!`,
    ours 1 Error `undefined`; 1
  - SUBFILESPREAMBLE — [binding] subfiles.sty:92 (`\long\def\documentclass##1\begin##2`) skips a sub-file's preamble;
    ours runs it (`subfiles_sty.rs:16-28`), the leniency the issue 1251 fix removed for standalone. Needs a census of
    subfiles users before a fix; 1
  - SVJOURCLOMORE — [binding] svjour journal options no binding answers keep the class's Error and `\stop`:
    `invmat` (math0503642, math0611089), `manmat` (0807.0619); unseen in the error population: `epjST`, `epj-spec`,
    `epjCONF`, `webconf`, `epj-ND`, `jog`, `arma`; 3
  - SVJOURCLO3 — [binding] a paper's svjour3.cls copy with `[global]`, `[epj]` or `[cmp]` and no
    `svglobal.clo`/`svepj.clo`/`svcmp.clo` finds the binding, so it skips its own `svglov3.clo` fallback
    (svjour3.cls:118-131), which TeX reads (1406.4364; minimal: a svjour3.cls copy with `[global]` or `[epj]` and
    svglov3.clo beside it, Warning 1 → 0); 2
  - PAPERTEXTWIDTH — [binding] `\textwidth` from the paper: geometry's and layaureo's (pdflatex 420pt, ours 390pt on
    `[a4paper,12pt]` + layaureo), extarticle 14pt (430pt, ours 345pt), amsart (360pt, ours 345pt), IEEEtran (516pt,
    ours 345pt), revtex4-2 (510pt, ours 345pt); the last three with no option (`\the\textwidth` in an empty
    document, pdflatex 0 `!`). Mechanism: class/package page geometry; 2
  - STANDALONENOBEGINEOF — [binding] (issue 1251) a standalone sub-file with no `\begin{document}` leaves the sub-file
    bracket open (`standalone_sty.rs` ~183-190, the end-of-file branch): its `\Let` of `\end{document}` to
    `\@standalone@end@input` stays, so the parent's `\end{document}` never runs `\enddocument` and its
    `\AtEndDocument` output (endfloat's deferred figures alike) is lost. Parent `\AtEndDocument{ENDHOOK}`,
    `\input` of `\documentclass{article}\usepackage{xspace}Sub text.`: pdflatex 1 `!` and ENDHOOK printed; ours 1
    Error and no ENDHOOK (base 0 Errors, also no ENDHOOK). Pre-existing; fix: close the bracket on that path; 1
  - EQNOPTARG — [binding] equations.sty's `\begin{equation}[$G$]` (header item 8): 2 Errors, "[G]" kept in the
    formula; pdflatex errs too in a 2025 compat run, no oracle (binding argument reading); unmeasured; 1
  - DOCSTYLEOPTS — [binding] `\documentstyle[pkg]{<binding>}` drops its options when the class binding does not call
    `ProcessOptions` (46 bindings call `LoadClass!("OmniBus")` without it): `\documentstyle[psfig]{sagej}` +
    `\psfig{file=x.ps}` gives "\psfig undefined", where LaTeX 2.09 compatibility loads psfig.sty (Perl
    latex_constructs.pool.ltxml:94-153 `\compat@loadpackages` loads only the options the class left unused). Fix: one
    kernel rule, a class binding that processes no options leaves them all unused (kapproc's binding calls
    `ProcessOptions!()` itself, astro-ph0306553). Reach not measured; 3
  - AMSTHMCOPYSTYLE — [binding] a raw class that inlines amsthm (OD #1279) keeps the copy's `\theoremstyle`
    (amsthm.sty:59, a `\newcommand` over the `\theoremstyle` autoload trigger, which `is_definable_latex` admits while
    its `:autoload` flag is set, even after amsthm loaded) and `\th@definition`/`\th@remark`, so
    `\theoremstyle{definition}` leaves the binding's theorems with plain style: a definition's body italic where
    pdflatex and Perl set it upright (math0612455 "Definition 2.1"); typography only (charter §5); the stale trigger is
    general: after `\usepackage{amsthm}` a class or the document's `\newcommand{\theoremstyle}` replaces the binding's
    where Perl's `isDefinableLaTeX` ignores it (`\usepackage{amsfonts}\newcommand{\mathbb}[1]{BB#1}` then `$\mathbb{R}$`
    gives BBR with 0 Errors, where LaTeX errs "already defined" and keeps its own); fix: `tex::unfired_autoload_package`
    in `is_definable_latex`; repro `class-bindings/amsthm_inlined/copy_newtheorem_forms.tex`; symptom: the copy's
    `\theoremstyle` stores its style name, which `frontmatter:unclaimed_store` reports as a lost word (2101.04481,
    fcaa-var.cls: "not in the output: defi"; `\newtheoremstyle{defi}…\theoremstyle{defi}\maketitle` after a class
    carrying amsthm's code warns on the previous main too; one more Warning in 18 of the 96 extra-class A/B papers); 2
  - GINCOLLIDE — [binding] the boxedeps binding loads graphicx, which boxedeps.tex does not, so a paper's own
    `\newcommand{\includegraphics}[1]{[#1]}` after `\input boxedeps` is passed over in silence and the figure is
    graphicx's (pdflatex 0 `!`, "[X2.eps]"). Synthetic; no popBOXEDEPS paper redefines a graphicx name; 1
  - IJCAIBLANKCITE — [binding] IJCAI's blank `\cite{ }` (pdflatex with ijcai20.sty "[?]" and a Warning; `\cite{}` "[]",
    none) prints nothing and does not warn; synthetic silent loss; 1
  - BEGINONLYENV — [binding] an environment a binding defines only as `\begin{name}` (about 50: `lstlisting`, `minted`,
    `forest`, `dmath`, `NoHyper` …), or whose `\name` form does not open the frame `\end{name}` closes, is invisible to
    a copy of latex.ltx's `\begin` (`\@ifundefined{#1}…\csname #1\endcsname`): a preamble's own copy,
    `\protected\def\begin#1{\@ifundefined{#1}{…}{…\csname #1\endcsname}…\begingroup\let\end\a@l@end…}`, then
    `\begin{figure}\caption{A caption.}\end{figure}` gives 1 Error "Can't close environment figure" and 1 Warning
    (pdflatex 0 `!`; the same with `\let\a@l@end\end` and no arabtex). arabtex's own copy (alatex.sty:113-120) is
    answered by its binding since ARABTEXBEGIN. Witness 2510.12845 (295 errors, its preamble patches `\begin` for
    arabtex; unchanged by ARABTEXBEGIN); reach not measured; 3
  - KAPAFFILBRACKET — [binding] under kapproc, OmniBus's `\affil{[1] Univ X\\ [2] Univ Y}` reads `[2]` as `\\`'s
    optional skip ("Illegal unit of measure") and drops it, where kapproc.cls:933 `\let\\ \chapskip` prints "[2] Univ Y"
    (pdflatex 0 `!`). A lost word, synthetic-only; 1
  - ALGXBOXNUM — [binding] algorithmicx: a box after a `\State` (a minipage holding `\State`s) loses the printed line
    numbers 2:, 3: with 0 Errors: `open_algorithmicx_line` (algorithmicx_sty.rs:182) walks out through the box to the
    open line and inserts `<break/>` (repro scratch_rcLISTBLK/r/a2.tex; pdflatex prints them). A synthetic-only silent
    loss (no corpus witness: such papers raise no Error). The walk is deliberate for algpseudocodex's `\Statex`
    (`perfect_kernel_batch54::statex_continues_the_open_line_box`), so a fix keeps `\item[]` a break; a box before the
    first `\State` (r/a5.tex) errs in pdflatex too (`Missing number`, `\ALG@currentblock@1`); 5
  - BEAMERONSLIDESPEC — [binding] `\onslide<3->` prints its specification as text ("¡3-¿ This imp…" in 1307.1503, 3
    times; `Z(\onslide<2->{OS} Y \onslide<3> W)` reads "Z(¡2-¿OS Y ¡3¿ W)"): the binding defines `\onslide` with no
    parameters (`def_macro_noop`), where beamerbaseoverlay.sty's `\onslide` reads an optional `*`/`+` and the
    `<overlay>`; pdflatex prints no spec. Fix shape: consume them as `\only` does, and drop the material its mode hides
    (BEAMERUNCOVERMODE); deferred with all beamer work until the slide-output stage (owner ruling 2026-12-10); 1
  - BEAMERONLYSPACE — [binding] `\only<beamer>{OB} X` reads "OBX": the `\only` binding's trailing `OptionalAngled`
    (the `\only{…}<spec>` form) skips the space while looking for a spec; pdflatex 0 `!` "OB X". `\alt` has the same
    tail, and ordinary overlays join too: `\only<2->{Aa} \only<-3>{Bb}` reads "AaBb", pdflatex "Aa Bb"; 1
  - VERBENVEOF — [binding] a listings or minted body whose end never comes reads silently to the end of the file: a
    `\newminted` environment wrapped without `\VerbatimEnvironment` (`\newminted{cpp}{}`,
    `\newenvironment{plain}{\begin{cppcode}}{\end{cppcode}}`, `\begin{plain}…\end{plain} Text.`) waits for a literal
    `\end{cppcode}`; pdflatex `[draft]`: Fatal "File ended while scanning use of \FancyVerbGetLine"; ours 0 Errors,
    "\end{plain}", "Text." and "\end{document}" as code lines (ENDDOCOPENENV hides it). Fix shape:
    `listings_read_raw_lines` raises an Error when the input ends before its end line. Synthetic; 2
  - XYWIDECELL — [binding] a plain `\xymatrix` whose cells are `\shortstack{\hfill\txt{…}\\ … \begin{tabular}…}`
    errs 8 × `Dimension too large.` (1402.7117, MonowallsPhases.tex:527-599, inside `\resizebox`), pdflatex 0 such
    errors. Not root-caused; first probe: the measured `\Wcol@<j>` of a `\shortstack` holding `\hfill`; 1
  - AASEMULATEAPJ6 — [binding] an emulateapj paper that also ships a 6.x `aastex.cls` gets the edit marks defined (the
    binding loads as `aastex` and `aastex_cls.rs` `bundled_aastex_is_6_plus()`, :56-57 and :145, finds the shipped 6.x
    copy), so the paper's own `\newcommand{\deleted}[1]{\sout{#1}}` is ignored and `A \deleted{DELW} B.` reads "A  B."
    where pdflatex (0 `!`) prints "A DELW B." struck out (review probe q14, 2212.02441's `aastex.cls` beside it). No
    census paper has both conditions. Fix shape: skip `define_edit_marks` when the document class is emulateapj, as
    `restore_fig_family` does for the `\fig` family; synthetic; 1
  - URLEAGERPROVIDE — [binding] under the ar5iv preload `\url`/`\href` (and with them url.sty) are still defined at
    `\begin{document}` when undefined (OD #588), where every other preload family (`\texorpdfstring`, hyperref's user
    commands, atbegshi) is provided on first use; papers built since arXiv's Submission 1.5 (2025) had no hyperref and
    `\href` undefined. Witnesses: OD #588's elsarticle-num `.bbl` `\path` papers 2605.07373, 2605.08166, 2605.12003
    (harmless today). First use for url.sty's names alone was tried and parked (`pk/URLDOIPROV` `ac0d0d7784f`): 6 of
    200 sampled `\doi` papers lost 18-150 words, and a natbib `\doi` with `_` errs; 2
  - URLSTANDINPROVENANCE — [binding] bindings that load url.sty where the original does not (`aa_support_sty.rs`,
    `apacite`) keep the Error on the Springer `.bbl` `\doi` runaway, where AutoTeX's rebuild without hyperref took the
    plain branch; svmult is done (KPE 1744). Replaces the row of this name; 1
  - AUTOREFCYCLE — [binding] the autoref name check (`names_itself`, an alias walk) does not see two loops that
    pdflatex survives unless an `\autoref` prints the name, and that are Fatal here at the first target: (a) a
    longer body naming a self-naming name, `\renewcommand{\sectionautorefname}{\sf \sectionautorefname}
    \renewcommand{\subsectionautorefname}{\sf\sectionautorefname}` (Fatal Stomach:MemoryBudget); (b) a conditional
    whose taken branch names itself, `\def\subsectionautorefname{\ifx\foo\undefined\sf\subsectionautorefname\else
    Sub\fi}` (Fatal Timeout:PushbackLimit, review q19); (c) suspected, unprobed: a self-mention in an expanding
    conditional's test (`\def\x{\if\x aA\fi}`) counts as inside the conditional; and a `\let` to a conditional in a
    name's body (`\let\myif\iftrue`, review P1, pre-existing) opens a conditional depth, so a later self-mention
    counts as conditional. (a) needs the walk to follow every
    unconditional macro of a body, (b)-(c) a runtime bound on the held tag's digestion. Synthetic; 2
  - AUTOREFDELIM — [binding] a delimited autoref name, `\def\equationautorefname~#1\@empty\@empty\null{Eq. (#1)}`,
    which hyperref's `~<number>\null` feeds, prints "Eq. ( )1" in the autoref tag. Synthetic; 1
  - VARBIGTRIANGLE — [binding] `$\varbigtriangleup$` prints a "4" NUMBER (`meaning="4"`) and
    `$\varbigtriangledown$` a "5" (fontmath.ltx:268 `{symbols}{"34}`, decoded through reference_math_slots.rs:518
    `r("OMS", 0x34)`; pdflatex △ and ▽). Wrong visible content, no corpus witness found; 1
  - MULTILABELDISPLAY — [binding] amsmath's "Multiple \label's" is not raised in `{equation}`, `{gather}` or
    `{multline}` (two `\label`s before the display's tag: amsmath keeps the second, the first is `??`); ours keeps both,
    0 Errors. Repro: `\begin{equation} a \label{x}\label{y} \end{equation}\begin{gather} a \label{u}\label{v} \\ b
    \end{gather}\begin{multline} a \label{p} \\ b \label{q} \end{multline}` (pdflatex 3 `!`, x u p `??`); 1
  - YTABCOLOR — [binding] raw ytableau Young diagrams render as loose bars ~730 px past the page edge; ar5iv issue 597
    (1404.3143); 2
  - HARVMACSEC — [binding] harvmac `\newsec`/`\subsec`/`\appendix` print bold run-in paragraphs: no ltx:section, no
    heading or TOC entry (side finding of the closed ar5iv issue 43, hep-th/0510046); 2
  - PTPTEXAMSMATH — [binding] OmniBus's fallback loads amsmath under ptptex, so plain `\pmatrix` raises amsmath's
    "Old form" Error (~12 papers); 1
  - CONSTANTSENDJOB — [binding] constants_sty.rs lacks constants.sty:138-164's `\AtEndDocument{…\deadcycles\z@\@@end}`
    (32 of ENDDOCOPENENV's 167 papers); no output change while ENDDOCOPENENV stays a Warning, a prerequisite for
    making it an Error; 1
  - MDPIISPREPRINTS — [binding] mdpi_cls.rs:444 hard-codes `\isPreprints{}{}` to #2, where mdpi.cls:171-175 tests
    `\@journal`; witness 2602.15083; 1
  - MDPIPARACOL — [binding] mdpi_cls.rs:126-131 opens `\begin{paracol}` at `\AfterEndPreamble` whenever the copy
    contains one, though prev.cls:846-852 opens it only under Supfile (6 papers; witness 2103.04132); 1
  - SNJNLAPPENDICES — [binding] sn-jnl + the appendix package: a bare `\appendices` leaves oldappendices open
    (sn-jnl.cls:1416-1432); witness 2209.05899; not rooted; 1
  - AUTHORTABCR — [binding] nle.cls:553-558's author@tabular, with its brace hacks, is left open (20 of ENDDOCOPENENV's
    167; witnesses 2109.11389, 1803.01707); not rooted; 1
  - REVTEXENDFLOATS — [binding] revtex4[endfloats] leaves figures nested open; witness physics0207116; not minimized; 1
  - NATBIBNUMLABEL — [binding] natbib's numbers-mode bibliography label ignores `\bibnumfmt` (the kernel's `\@biblabel`,
    `[#1]`, at begin document, natbib.sty:623-626):
    `\usepackage{natbib}\setcitestyle{numbers}` lists "(1)" (the citation's round brackets) and `[super]` lists "1",
    where pdflatex lists "[1]" in both. Repros `index-bib/natexlab_setcitestyle_numbers_prints_no_letter`,
    `index-bib/natexlab_super_prints_no_letter` (their guards assert the entry's block, not the label); 2
  - NATBIBSUPERBRACKETS — [binding] `\usepackage{natbib}\bibpunct{[}{]}{,}{s}{}{,}` then `See\cite{a1}`: pdflatex
    prints "See [1] ." with the bracketed number superscript, ours "See 1" without brackets; synthetic; 1
  - SUBEQGROUPTAG (widens the row) — also with one `{equation}` under `\notag`, `\nonumber` or `\tag*{}` (28 cells of
    the display grid; 6 papers, mostly with `{equation*}`); Perl too; 1
  - MPRSOFTWRAP — the stub joins the pieces of one row by `\hskip\mpr@sep` (2em), not `\quad`; 1
  - CLASSNATBIBOPTS — [binding] a class binding loads natbib with fewer options than the class, whose choice varies by
    version or option: pnas-new.cls `[numbers,sort&compress]` (1612.08995's :148) or `[numbers,sort&compress,merge,round]`
    (2002.07301's :157, 2606.13799's :180), pnas_new_cls.rs:77 plain; openmoss.cls:62 `[numbers, sort&compress]`
    (2605.12090), openmoss_cls.rs:32 plain; ceurart.cls:2898 `[numbers]` (2212.08130), ceurart_cls.rs:62 plain;
    arximspdf.cls:1458-1461 `[comma]` under `nameyear`, else `[square,comma,numbers,openbib,sort&compress]`
    (0704.1778), arximspdf_cls.rs:57 plain; mdpi.cls:240 `[sort&compress,sectionbib]` and :267-271 a per-journal
    `\bibpunct` (2003.10420; 0912.1688's :86, :112 `\bibpunct{[}{]}{,}{n}{}{}`), mdpi_cls.rs:66 plain; achemso.cls:1396-1398
    `numbers` with `super` or `round` by journal, achemso_cls.rs:79 `sort&compress` only (its comment); the paper's
    copy decides where the versions differ (`shipped_class::class_code_contains`). Minimal input:
    `\documentclass{pnas-new}` with a paper's copy, `\cite{a,b}` and two key-only `\bibitem`s (no class in TeX Live:
    pdflatex only against a paper's copy); 3
  - CLASSCITEOPTSTYLE — [binding] the class picks its citation style from a journal option or layout at
    `\begin{document}`: aipproc.cls:946-955 `\AtBeginDocument{\citestyle{\csname AIP \AIPcitestyleselect citestyle\endcsname}}`
    with :1028-1033 `\bibstyle@arlonum` (superscript numbers) and `\bibstyle@aipproc` ("[1]") (0705.1061), aipproc_cls.rs:70
    plain; myimsart.cls:140-144 `aihp` `\PassOptionsToPackage{numbers,sort&compress}{natbib}` (1401.3408), imsart_cls.rs
    none; sn-jnl.cls:1656-1713 numbers or author-year per reference style (1802.08831), sn_jnl_cls.rs:206 plain (its
    comment); MRM.cls:2441-2442 `[numbers,super]{NJDnatbib}` under `AMA` (2202.01479), mrm_cls.rs:21-22 none;
    WileyNJD-v1.cls:3256, :3747 `\@citestyle` (1511.08547). Minimal input: per class, its option and a two-key `\cite`; 3
  - MN2ENOUSENATBIB — [binding] mn2e without `usenatbib` (the class's own `\cite`, mn2e.cls:1369 `\def\@cite#1#2{(#1…)}`, :1399; no natbib)
    prints "(Han et al.(2022a))" in pdflatex (0711.3034's copy); ours "[Han et al.(2022a)]". Minimal input:
    `\documentclass{mn2e}`, `\cite{h1}` with `\bibitem[Han {\em et~al.\/}(2022{\natexlab{a}})]{h1}`; 2
  - EMULATEAPJPRESORT — [binding] emulateapj copies before 7/8/2003 (their changelog: "7/8/3: redefine NAT@sort@cites
    after loding revtex4 to prevent citations from being sorted"; astro-ph/0310062's copy :123-124) keep REVTeX's
    `sort&compress`: pdflatex sorts "[1–3] and [1, 3]", ours keeps the source order "[1, 2, 3] and [3, 1]" (a stand-in
    copy without `\def\NAT@sort{0}`; no corpus copy of that age checked). Fix shape: sorting on too where the copy
    loads revtex4 without `\def\NAT@sort{0}` (aastex_cls.rs, `class_code_contains`); compression is already on there
    and stays on: both flags on; 2
  - EMULATEAPJFLAGSPELL — [binding] aastex_cls.rs `class_code_contains` reads the flags only as the literal
    `\def\NAT@sort{0}` / `\def\NAT@cmprs{0}`: `\def\NAT@cmprs {0}` (pdflatex "[1, 2, 3]", ours "[1–3]"), `\gdef`, `{\z@}`,
    `\let\NAT@cmprs\z@`, `\renewcommand` are missed. No real copy writes them otherwise (synthetic). Fix: a regex as
    `class_code_lets`, `\\g?def\s*\\NAT@cmprs\s*\{\s*(?:0|\\z@)\s*\}`; agent_reports/REV_CLASSCITESTYLE_r1_2026-12-11.md S1; 1
  - MN2EREFNAME — [binding] real mn2e.cls never loads article and never defines `\refname` outside `usenatbib`
    (0711.3034's copy :1184-1185, :1207): `\renewcommand\refname{Bibliography}` errs "Command \refname undefined" in
    pdflatex and the heading stays REFERENCES; ours 0 errors and "Bibliography"; a bare `\refname` in text is an
    undefined control sequence there, ours prints it. Cause: the binding loads article (next to MN2ENOUSENATBIB); 1
  - GEOMNOOPTS — [binding] geometry loaded without options after fullpage leaves pictures at 345pt where pdflatex
    gives geometry's default layout, 430.00462pt; the same on main; 1
  - EBPROOFBIND — [binding] ebproof is raw-loaded: its rule is an `<ltx:rule>` in a paragraph whose line box makes a
    tall gap between rule and conclusion (ebproof.sty:57-81), and its names and conclusion inherit centring; a
    binding that sets `\infer` / `\hypo` as fractions is HARD. Witness 2210.00758 S1.F1 (its own
    `ebproof-rules.sty`); 476 corpus papers raw-load ebproof; Perl: 3 Errors, no rules; 1
  - MPRNAMEBASELINE — [binding, css] a named rule sits lower than an unnamed one in Chrome: its bottom-attached
    label array is an `<mtable>`, which MathML Core centres on the math axis (MathML Core §3.5.1; the table takes only
    global attributes), where TeX's `\vbox` has the baseline of its last box, the rule (mathpartir.sty:307-311). In a
    `{mathpar}` row the bar of `App` is about 10px below its unnamed neighbour's; inline, `In p/q`'s bar is below the
    axis (review probe `scratch_revMPRLAYOUT/p/d1.tex`, `hh.png` vs `d1pdf-1.png`; 1808.02010 S6.F3). Candidates: an
    `<mpadded>` with depth or `voffset` around the table, or CSS on `mtable[vattach=bottom]`, measured with
    `kit/css_measure.mjs`; 1
  - MPRTEXGROUP — [binding] a rule after a style switch in the same formula has a `tex=` that does not revert the
    rule's hidden group: `\[\scriptstyle x + \inferrule{a}{b} + y\]` → `\scriptstyle x+\displaystyle\frac{…}+y`, which
    re-rendered sets `+y` in display style; the XML is right (y at 70%) (review probe `p/b1.tex`); 1
  - MPRVDOTS — [binding] (MPRSTUB residual) `\inferrule*`'s `vdots` (mathpartir.sty:371) and `vcenter` (:373) keys and
    `\mprset`'s layout keys (`flushleft`, `center`, the fraction forms, `vskip`) are read and ignored; 1
  - MPRANDSKIPBODY — [binding] an `andskip` (or `\mpr@and`/`\mpr@andcr`) changed inside a `{mathpar}` body does not reach the
    gaps between its rules: `split_formula` (mathpartir_sty.rs:237-242) re-digests `\mpr@andcr` after the formula's group has
    closed, so the restored outer value is read (pdflatex: `\mprset{andskip=5em}` in the body gives 58pt a→c; ours 2em). Fix:
    push the digested break item itself instead of re-digesting. Pre-existing; repro `scratch_revMPRLAYOUTr1/p/m5.tex`; 1
  - MPREVERYMATH — [binding] a rule's `\everymath={\displaystyle}` (mathpartir.sty:298) is not emulated: a `$…$` in an
    `\mbox` of a premise stays in text style (`\inferrule{\mbox{$\sum_i x$}}{c}`: pdflatex sets the limits below, ours
    `mathstyle="text"` beside); 1
  - LLNCSVEC — [binding] `\vec` under llncs + amsmath: our binding's bold `\vec` (llncs_cls.rs:72) is TeX Live's llncs.cls:394
    `\DeclareRobustCommand\vec`, which amsmath cannot redefine ("Unable to redefine math accent \vec", amsmath.sty:760-792); a
    paper's own older llncs.cls with a plain `\def\vec` gets amsmath's arrow accent instead (2210.05420 ships llncs.cls:377, its PDF
    shows S⃗ at S4.SS3.p4.m1). FIDELITY_CHARTER rules this (a copy shipped under the binding's own name overrides nothing,
    :284-289), so ours is the ruled output, equal to pdflatex on TL's class; open only if DG reopens it (the union-of-versions
    clause, :293); 1
  - LSTCOMMENTFONT — [binding] a listing's comments render in a proportional font where the PDF keeps the listing's monospace
    (2203.13474 Fig. 3 `commentstyle`); check basicstyle inheritance into commentstyle; 1
  - INLINETIKZSCALE — [binding] inline TikZ/tikz-cd pictures in math render at ~70 % of text size and two hang below the line
    (2210.05420 Thmdefinition10.p1.m6, Thmdefinition13.p1.m4; 2202.07329 (1∗2)); 1
  - LLNCSCENTPREM — [binding] 2210.05420 S4.SS3.p4.2 centres premises the PDF stacks flush left; 1
  - CAPSEPFONT — [binding] caption's `font=` is not applied to the separator: caption_sty.rs (~1823-1850) applies it to
    the label and the text only, where `\caption@applyfont` (caption3.sty:1686) covers the separator too; under
    `font=small` the label and text are 90 % around a 100 % bar (2406.16860); 1
  - SUBCAPLABELSEP — [binding] subcaption ignores `\captionsetup[sub]{labelsep=pipe}`: its tag writes `close=" "`
    where the PDF shows "(a) | Sub q." (the bar is lost); 1
  - BABELFONTDEFAULT — [binding] a family switch defined before `\babelfont` (`\newcommand\fooxfamily{\itshape}
    \babelfont{foox}{TeX Gyre Termes}`) errs in xelatex (`\fooxdefault` undefined, xebabel.def's `\bbl@font@set`)
    and is silent here (OXIDIZED_DESIGN_DIVERGENCES #1304); synthetic; 0
  - BABELLUAONLY — [binding] `\babelprehyphenation`, `\babelposthyphenation`, `\babelpatterns` and
    `\babelcharproperty` (babel.sty:2166-2170) keep babel's "only in LuaLaTeX" Error and print their arguments, as
    xelatex and pdflatex do; a LuaLaTeX paper reads them cleanly. Not counted in run 423; 1
  - UCSUNASSIGNED — [binding] ucs's `\unichar` of an unassigned or private-use code (`\unichar{888}` U+0378,
    `\unichar{57344}` U+E000) prints the character; pdflatex with ucs errs "Unknown Unicode character 888 = U+0378,
    possibly declared in uni-3.def" and prints "[U+0378]". Deciding it needs uni-*.def's coverage, not a Unicode
    category test (OXIDIZED_DESIGN_DIVERGENCES #1305); synthetic; 0
  - UCSMATHTEXT — [binding] ucs's `\unichar{94}` in math (`$\unichar{94}x$`, ucs then `[utf8x]{inputenc}`) is
    `\textasciicircum`, which reads silently in math here and in Perl (latex_constructs.pool.ltxml:5368); pdflatex
    errs 3 `!` ("Please use \mathaccent", "Command \textasciicircum invalid in math mode") and prints "ˆx". Pinned
    by `perfect_kernel_batchloadfix4::ucs_unichar_is_decimal`'s math row; synthetic; 0
  - ZREFSORT — [binding] zref-clever's `sort`, `comp` and `range` are not modelled (OXIDIZED_DESIGN_DIVERGENCES
    #1309; a list names each run of one type once, in the order given): `\zcref{sec:b,sec:a}` pdflatex "sections 1 and
    2", ours "sections 2 and 1"; `\zcref{sec:a,sec:b,sec:c}` "sections 1 to 3", ours "sections 1, 2 and 3"; 2604.12359
    "Table 3 and Figures 3 to 5", ours "Table 3 and Figures 3, 4 and 5". Needs sort keys (`zc@cntval`, `zc@enclval`) in
    post's `settle_zcref_runs`, with cleveref's own grouping and compression (same OD entry's cleveref "not modelled").
    Repro `cross-references/zref_clever_sort_compress_group.tex` (RED); 2601.16039 (47 multi-label), 2604.09135 (12); 2
  - ZLABELREF — [binding] zref-user's `\zlabel{x}` makes a zref label only, no LaTeXML label, so `\zcref{x}` and
    `\zref{x}` to it stay unresolved (`LABEL:x`). Minimal: `\usepackage{zref-clever}` then `\section{A}\zlabel{z}See
    \zcref{z}.` (pdflatex "See section 1."); census `--cs zlabel` 13 papers; 1
  - ZCFNTEXT — [binding] a label in a `\footnotetext` gets no zref-clever names: the text note has no `ltx:tags` when
    the label puts them on (its mark's note has them), so `X\footnotemark\footnotetext{T\label{fn:b}} \zcref{fn:b}`
    prints "2" (pdflatex "footnote 2"; `\@currentcounter` is right there); synthetic; 0
  - ZCLSTLABEL — [binding] a listing's `label=` is set before its counter steps (listings_sty.rs puts the `\label`
    first in the float's body; listings.sty:1641 labels after `\refstepcounter{lstlisting}`), so zref-clever's type is
    the section's: `\begin{lstlisting}[caption={Lst},label={lst}]` then `\zcref{lst}` prints "section 1" (pdflatex
    "listing 1"; `\ref`, `\autoref`, `\cref` are right). Repro `cross-references/zref_clever_kinds_matrix.tex` row
    Rlst (RED); synthetic; 0
  - AUTOREFUNNUM — [binding] `\autoref` to a label after an unnumbered `\paragraph` prints "subsection 1.1" (pdflatex
    "section 1.1"); MAIN1348 too. Repro `zref_clever_kinds_matrix.tex` row Rpar (RED); synthetic; 0
  - MPFNNAME — [binding] `\autoref` and `\cref` to a minipage footnote print "footnote a" (pdflatex "section a", "??
    a": neither package names `mpfootnote`); MAIN1348 too; ours reads better, a divergence to record or keep. Repro
    `zref_clever_kinds_matrix.tex` row Rmpfn (RED); synthetic; 0
  - ZCALIASSTEP — [binding] a type registered as an alias but stepped through its base counter is named after itself:
    `\newaliascnt{lemma}{theorem}\newtheorem{lemma}[theorem]{Lemma}` (aliascnt's documented idiom is `[lemma]`) gives
    `\zcref` "lemma 2" where pdflatex prints "theorem 2" (`\autoref` "2" vs "Theorem 2", MAIN1348 too). The
    `\newtheorem{x}[y]` branch (latex_constructs/mod.rs) keeps `counter_alias` set; clearing it needs thm-autoref.sty:40
    (`\protected@edef\thmt@sibling{\thmt@envname}`) ported first, or thmtools siblings lose their names; synthetic; 0
  - ZCPRE04 — [binding] zref-clever before 0.4.0 (0.1.0-alpha-0.3.6; TeX Live 2021, 2022, 2023 as first
    released) has no `labelhook`, so the binding steps aside (OD #1309, DG 2026-12-17): `\zcref` of a `\label` prints
    "??" as pdflatex does, but of a `\zlabel` "??" where pdflatex prints "section 1" (`\section{A}\zlabel{sec:a} See
    \zcref{sec:a}.` with 0.3.6's `.sty` beside it; the same as MAIN1348, and row ZLABELREF on 0.4+); synthetic; 0
  - KEYTHMSTORE — [binding] keytheorems' `store*=<label>` under `[store-sets-label]` makes no LaTeXML label, and its
    restatement prints `??`: 2601.16039 (`\begin{thm}[store*=thm:mainS,…]`; `\zcref{thm:mainS}` now `LABEL:thm:mainS`, 21
    references, 8 `??` restatements); 1
  - ZCDATEMISMATCH — [binding] the zref-clever dispatch trusts the `\ProvidesExplPackage` date (DG 2026-12-17, no
    probing; OD #1309): a copy whose date names a different range than its code takes that range's label code, so
    a real 0.4.3 dated 2025-01-01, a 0.5.x back-dated into 0.4's range (2024-01-01), or a development snapshot dated
    ahead of its code gives
    `Error:undefined:\l__lxzcref_variant_tl` once per label where pdflatex prints its names. Repro
    `cross-references/zref_clever_date_mismatch/` (our stand-in, RED); synthetic; 0
  - FREESTANDINGUNITS — [binding] a free-standing siunitx unit prints nothing: `\usepackage{siunitx}
    \sisetup{free-standing-units=true}` then `Length 5\,\metre{}` gives "Length 5 " (TL 2025 pdflatex "5 m"), and
    `\usepackage[freestanding]{hepunits}` then `125\,\GeV` "125 ". `six_enable_unit_macros` lets `\metre` to
    `\lx@six@metre`, whose `\lx@six@unitobject` outside a unit argument is siunitx_sty.rs:3328's empty primitive; Perl's
    later DefMacro for it (siunitx.sty.ltxml:1212-1217) typesets `\mathrm{<presentation>}`; 0 counted; 1
  - HEPUNITS2ERA — [binding] a paper of the hepunits 2.0 era with no option and no siunitx before it now reads 1.1.1
    beside 2.0.0 (OD #1307): its own `\newcommand{\GeV}` after hepunits is refused (the kernel's Info) and the package's
    unit stays, and SIunits' commands (`\metre`, `\usk`) are defined. Not counted: the bundle A/B is the census; 0
  - SIUNITSTEXTSTYLEWARN — [binding] `\usepackage[textstyle]{SIunits}` then `\unit{3.5}{\metre\usk\reciprocal\second}`
    warns "\mathrm should only appear in math mode" (pdflatex 0 `!`, "3.5 m s−1"); hepunits 1.1.1 passes `textstyle` by
    default, so its papers' `\unit` with SIunits' `\reciprocal` meet it too; synthetic; 0
  - SIUNITSUNIT — [binding] SIunits loaded alone keeps Perl's `\let\unit\SI` and `\sisetup{parse-numbers = false}`
    (siunits_sty.rs:41-43, Perl SIunits.sty.ltxml): `\usepackage[textstyle]{SIunits}` then `\unit{$\sqrt{2}$}{\metre}`
    prints nothing and errs "Attempt to end mode math" (pdflatex 0 `!`, "√2 m"); SIunits.sty:113's own `\unit` is bound
    now (`\lx@siunits@quantity`, hepunits 1.x) and would replace it, at the cost of siunitx's number-times-unit
    structure in default style (needs its own A/B over SIunits papers); its parse setting reaches a later siunitx's
    `\num{5e4}` ("5e4", where pdflatex refuses siunitx after SIunits, 3 `!`); synthetic; 0
  - HEPUNITSUNBRACED — [binding] in hepunits' era-unknown reading (OD #1307) `\unit{5}\GeV end` is siunitx's
    one-argument `\unit` and a free `\GeV`: "5GeVend", where pdflatex with hepunits 1.1.1 prints "5 GeVend"
    (SIunits.sty:113 takes `\GeV` as its second argument); content kept, the quantity skip lost; an option only 1.x
    declares, or SIunits loaded first, reads it right; synthetic; 0
  - UNITNODIGIT — [binding] in hepunits' era-unknown reading (OD #1307) SIunits' `\unit{<number>}{<unit>}` is taken only
    where the first argument holds a digit token (DG 2026-12-17), so a quantity whose number has none is read the 2.0
    way: `\unit{x}{\metre}` gives a math "x" then the text "m" ("xm"), `\unit{\mbox{few}}{\GeV}` "fewGeV", a number made
    by expansion (`\mass`, `\the\n`: `\newcommand\mass{125}` … `\unit{\mass}{\GeV}`) "125GeV", the quantity skip and the
    unit's meaning lost (pdflatex with hepunits 1.1.1 0 `!`: "x m", "few GeV", "125 GeV"; TL 2025 pdflatex 3 `!`: "x",
    "few", "125"); content kept; repro `package-bindings/hepunits_unit_symbolic_quantity.tex`; synthetic; 0
  - UNITSCRIPTNUMBER — [binding] in hepunits' era-unknown reading (OD #1307) a superscript or subscript token outside
    `$…$`, `\(…\)` in `\unit`'s first argument means a unit (DG 2026-12-17: 1.1.1's default `textstyle` rejects it), so
    1.x's `notextstyle` given as a class option, which proves no era, with a bare number misreads:
    `\documentclass[notextstyle]{article}` … `\unit{10^{3}}{\GeV}` gives "10³GeV" in two Maths, the quantity skip lost
    (pdflatex with hepunits 1.1.1 0 `!`, "10³ GeV"); content kept; synthetic; 0
  - UNITENSUREMATH — [binding] in hepunits' era-unknown reading (OD #1307) math made by a macro (`\ensuremath`) is no
    math shift to the script scan, so `\unit{\ensuremath{10^{3}}}{\GeV}` is read as a unit then text: "10³" a Math and
    "GeV" text, 0 Errors, the quantity skip lost (pdflatex with hepunits 1.1.1 0 `!`, "10³ GeV"; TL 2025 1 `!`, "10³";
    main 1 Error, `\ERROR` for the unit); content kept; synthetic; 0
  - UNITACTIVESCRIPT — [binding] in hepunits' era-unknown reading (OD #1307) underscore.sty's active `_` (catcode 13, a
    macro, not a script) is no script to the scan, so `\usepackage{underscore}` … `\unit{m_{1}} {for $x>0$}` is SIunits'
    quantity: "m_1" as text and the group as its unit, "for" a Math, "x¿0", 0 Errors, which is 1.1.1's own output (its
    pdflatex 0 `!`, "m 1 f orx¿0"); main and TL 2025 (0 `!`) give "m1 for x > 0", the formula kept; needs a digit in a
    subscript then a `{` group; synthetic; 0
  - UNITACTIVELET — [binding] in hepunits' era-unknown reading (OD #1307) an active character `\let` to `^` (or `$`) is
    no script (or math shift) to the scan, which matches only a control sequence by meaning: ``\catcode`\!=\active
    \let!=^`` … `\unit{km/s!2} {for $x>0$}` gives 1 Error ("Script ^ can only appear in math mode") and loses the
    formula, where main and TL 2025 (0 `!`) give "km/s2 for x > 0"; fix: match `Catcode::ACTIVE` in the same arm;
    synthetic; 0
  - UNITMACROSCRIPT — [binding] in hepunits' era-unknown reading (OD #1307) a macro whose body holds a script
    (`\protected\def\P{^}`, `\newcommand\sq{^{2}}`) is no script to the scan, so `\unit{10\sq}{\GeV}` is SIunits'
    quantity and prints "10^2 GeV" with a raw caret (2 Errors; main 1 Error); TeX errs in both eras (TL 2025 4 `!`,
    1.1.1 101 `!`), so every reading errs; synthetic; 0
  - SIUNITSNOQSK — [binding] SIunits' `\no@qsk` (SIunits.sty:116-123, before `\degree`, `\arcminute`, `\arcsecond`) is
    empty in siunits_sty.rs, so hepunits 1.x's `\unit{90}{\degree}` prints "90 °" where pdflatex with 1.1.1 prints "90°"
    (`\@inunitcommandtrue` and `\one` not bound); synthetic; 0
  - SIUNITSEMANTICS — [binding] SIunits' `\unit` (`\lx@siunits@quantity`) is typeset text, number and unit with no unit
    annotation; the units.sty binding's `\lx@units@assertunits` (Perl units.sty.ltxml:38-52: role `ID`, class
    `ltx_unit`) is the pattern to follow; math is parked; 0
  - NUMRANGEPHRASE — [binding] siunitx's `\numrange{60}{5e4}` prints "605×10⁴", the range phrase lost, default ("to") or
    given (`range-phrase = --`); TL 2025 pdflatex "60 to 5 × 10⁴" / "60–5 × 10⁴" (2608.25790's tables); 1
  - XSPACEICR — [binding] note: `\newcommand{\foo}{Foo\xspace}` then `\textbf{\foo}x` prints "Foo x", pdflatex "Foox":
    TeX's `\xspace` sees the `\check@icr` of `\textbf`'s end (an exception), the binding reads past the box; same on
    main; 0
  - ACMCCSARROW — [binding] PERL-ORIGIN: acmart's `\ccsdesc[500]{Theory of computation~Logic}` is
    `\lx@add@pubnote[role=ccs,name={CCS:~}]{#2}` (Perl acmart.cls.ltxml:151, ours acmart_cls.rs:400), the class's `~`
    digested as a space: "CCS: Theory of computation Logic", where pdflatex prints "CCS Concepts: • Theory of
    computation → Logic." (acmart.cls:1920-1943, which groups the entries by their top level). Fix shape: the lipics
    split-and-join (`lipics_cls.rs` `ccs_levels`) plus acmart's grouping; at most 679 of the 30k sample (the census also
    counts shipped `acmart.cls` copies); 3
  - MAKEBOX00TOP — [binding] a `\makebox(0,0){…}` in running text, outside any picture, becomes a 67.65px-wide svg
    where TeX's box takes no room, the text after it is drawn inside that svg as an `svg:text`, and a `\color` in it
    is lost: `c\makebox(0,0){\color{red}\rule{40pt}{2pt}}d` (pdflatex "cd" touching, the red rule over them; ours
    a black rule, "c", a gap, "d"; MAIN1362 and after ZEROPICPAINT alike). Synthetic (no corpus witness measured), not
    classified against Perl; 1
  - ABXCOMPOSITES — [binding] mathabx `\odiv`/`\bigodiv` print ÷+U+20DD and `\boxcirc`/`\bigboxcirc` ∘+U+20DE, where
    Unicode has U+2A38 (unicode-math `\odiv`) and U+29C7 (`\boxcircle`); `\boxslash`/`\boxbackslash` carry no role where
    mathabx declares them `\mathbin` (Perl the same); minimal: `\usepackage{mathabx}` `$a\odiv b\boxcirc c$`;
    synthetic; 1
  - SYCUNSPELLED — [binding] the 22 symbolsC glyphs the txfonts binding has no spelling for (the arrow-building bars
    1/4/6/122, the solid and vertical multimaps 20-22/149-152, `\varparallelinv` 10-12, `\VvDash`, `\openJoin`,
    `\opentimes`, `\nplus`, `\dashleftrightarrow`, `\Wr`, `\sqcupplus`, `\sqcapplus`) still print U+FFFD through the
    font; fix: a spelling per glyph checked by rendering, in the binding and the multichar table alike; witness
    2206.07470; 1
  - BINDALPHENC — [binding] a binding's own alphabet (amsfonts' `\mathbb`, `\mathfrak`) nested in an encoded alphabet
    keeps the outer encoding (`\mathbbb{\mathfrak{x}}` under a `\DeclareMathAlphabet`'d msbm); fix: `encoding => ""` on
    the binding alphabets, as on the kernel's (sect07.rs); 1
  - BOLDSYMFAM — [binding] amsbsy's `\boldsymbol`/`\pmb` inside an alphabet keep its family and shape, where the
    argument's new math list resets `\fam` (amsbsy.sty:28-37): `\mathbb{\boldsymbol{R}}` is a bold blackboard R
    (amsfonts) or bold upright R (mathdesign), `\mathrm{\boldsymbol{x}}` upright, pdflatex all bold italic; Perl alike;
    under mathdesign and kpfonts this regresses main, where `\mathbb{\boldsymbol{R}}` was bold italic only because
    main's `\mathbb` did nothing there (pdflatex CharterBT-BoldItalic); fix: the bold constructor resets the math font,
    bold, with digits upright; 1
  - XARROWPAD — [binding] the x-arrows (`\lx@long@arrow`) measure as arrow and labels side by side; TeX's `\ext@arrow`
    (amsmath.sty:1012-1025) is as wide as the larger of the arrow and each label plus its `\mkern` pad, whose digits
    differ (amsmath `\xrightarrow` 0359: 14mu; mathtools `\xRightarrow` 0055; extarrows 0099) and do not reach
    `\lx@long@arrow` (mathtools' `\xRightarrow` family, `mathtools_sty.rs` ~:417-497, are separate constructors that sum
    too): one label is 1.40pt too wide (`\xrightarrow{abcdefghij}` 53.22389pt, TeX 51.81961pt; an `\xrightarrow{f}` cell
    18.46pt, TeX 17.06pt), two labels sum (92.67006pt), the bare arrow's cell is 13.78pt, TeX 16.0pt (cell widths
    include xy's 6pt object margin). A stacked sizer without the pad measures up to 6.37pt under TeX (dropped in
    XYSTACKSIZER review). Repro `package-bindings/xymatrix_stacked_cell_widths`; 1
  - AMSTEXSTACKSIZE — [binding] amstex's `\overset … \to {}` and `\underset … \to {}` (amstex.tex:977-984, the same
    `\mathop{\kern\z@#2}\limits`) still measure as their parts side by side (amstex.rs:458-467); the sizer of OD #1328
    applies, with the script digested at text size; 1
  - PGFREMAINDER — [binding] pgfmath silently drops what its grammar cannot read, the partial value kept; pgf errs there
    ("Unknown operator", "Unknown function", "Missing number") and so does Perl (pgfparse,
    pgfmath.code.tex.ltxml:376-383): `\pgfmathparse{2*3;}`, `zork(1)`, `2*3)*` (repro
    `pgfmath_unread_remainder_errs_red`, pdflatex 3 `!`, ours 0). Its Error needs the grammar to read first pgfplots'
    FPU number format (`0Y0.0e0]`) and macro operands (`\arrayij{…}`; 2101.09075, 12 of its 15 at `\arrayij`), named
    values (`center`, 2409.07148) and collectcell inputs (`max(min(…- C-G)…)`, 2011.09192, 2208.01735; 2208.01735 is
    pdflatex-clean): PGFFIX's Error added 72 Errors on these 4 of 1,050 pgfmath A/B papers (+1 2409.07148, +48
    2011.09192, +8 2208.01735, +15 2101.09075), every one a grammar gap. Also silent where pgf errs: a `]` in a later
    argument reduces pgf's `,` collect (`2-min(1,1+2]*5)`, pdflatex 2 `!`; `2-max(1,min(3,1+2]*5))`), a `)` in an array
    (`{1,2*3)*5}[1]`); and a top-level `,` after a closed call, which pgf concatenates cleanly (`2-max(1+2)*5,1)` pgf
    `-13.01`, ours `-13.0`); 3
  - PGFARRAYSPLIT — [binding] inside an array literal, `split_top_commas` (pgfmath_code_tex.rs, the element pre-pass
    before the grammar; `split_ternary` counts the same way) counts every `)`, `]`, `}` as one closer, so a stray `]` in
    a function call splits the element wrongly: `{1,max(2+3]*2,1),3}[1]` pdflatex 10.0, main 5.0, ours 1.0;
    `{1,(2+3]*2),3}[2]` pdflatex 3, ours 0 with an Error where pdflatex is clean (PGFFIX review r3); fix: count `(`/`)`
    and `[`/`]` separately and never below 0, so the split follows the grammar's precedences; synthetic; 1
  - EXPONENTIALLET — [binding] physics.sty:348 `\let\exponential\exp` keeps the kernel's plain operator, so
    `\exponential[2](x)` prints "exp[2](x)" with no argument read; ours is `\lx@physics@operatorP`, an `\opbraces`
    reading of `[2]` (`\determinant`, `\Probability` alike); synthetic; 1
  - LATEXMLDPIPRELOAD — [binding] under `--preload=ar5iv.sty` a document's `\usepackage[dpi=150]{latexml}` is ignored
    (latexml.sty is loaded already; LaTeX would say "Option clash"), so the picture and images stay at the default
    DPI. Repro `graphics-post/picture_dpi_option_one_basis` converted with the ar5iv preload; 0
  - BXWAREKIOCTETS — [binding] bxwareki.sty:155, :193 build its era names from octets with `\lccode` and
    `\lowercase{\noexpand~}`, one octet a token, where we read a character as one: in a bxjs class `\Wareki\today`
    errs 9 times `Error:undefined: T_ACTIVE[ä]` and kin (pdflatex 5 `!`, its CJK fonts not set up), `\jayear` 5
    (pdflatex 2); the date's era branch in `\bxjs@today` is the same octets; no arXiv witness yet; 1
  - BBLVERBBRACE — [binding] a `.bbl` verbatim field with an unbalanced brace (`\verb http://x.org/a}b`) errs twice
    (pdflatex 0 `!`, biblatex `\detokenize`s it): its value is written into the BibTeX entry rebuilt from the record
    (`url = {…}`); biber cannot write one from a `.bib`, whose values balance every brace; MAIN1399 errs too. The same
    re-reading as BibTeX drops a balanced value's braces (`\verb http://x.org/\u{v}w` → href `…/\uvw`) and a doi's
    `\{_}` becomes `_` in its id and href (pdflatex prints `\{_}`); pre-existing; 3
  - BBLLVERB — [binding] biblatex's verbatim lists, `\lverb{key}` … `\endlverb` (biblatex.sty:7900, :9022-9023), have
    no binding; the default data model has none (blx-dm.def:616-624), only a custom `\DeclareDatamodelFields`; 1
  - TTLFSTYLE — [binding] titlesec's load-time `\ttlf@<sec>` has an empty style where the class's `\@startsection`
    call is not ours to read (the kernel's `\section` carries none): pdflatex's `\normalfont\Large\bfseries`
    (article), `\normalfont\small\bfseries` (revtex4-2.cls:6628-6670); a read-back format loses the class font; 1
  - TTLFOPTS — [binding] titlesec's font options (`bf`, `sf`, `big`, `raggedright`, …; titlesec.sty:1579-1628
    `\ttl@fonts`/`\ttl@sizes`/`\ttl@fil`) are not read: neither the headings nor the `\ttlf@<sec>` record take them; 1
  - TTLSREC — [binding] `\titlespacing` is a no-op, so `\ttls@<sec>` (titlesec.sty:646-658) keeps the load-time
    fallback `{\z@}{\z@}{*3}{*2}{\z@}`; a document reading it back sees no change (none seen); 1
  - CJKUSERCMDS — [binding, CJK] CJK.txt user commands the binding lacks: `\CJKglue`, `\CJKchar`, `\CJKtolerance`,
    `\CJKbold`, `\CJKnormal`, `\CJKlatinchar`, `\CJKhanja`, `\CJKhangulchar`, `\CJKcaption`, `\CJKCJKchar`,
    `\CJKverbatim`, `\CJKuppercase`, `\CJK(no)hwkatakana`, `\CJKkern`, `\CJKinput`, `\CJKinclude`, `\CJKhangul`,
    `\CJKboldshift`; 1
  - CJKSTARSPACE — [binding, CJK] `{CJK*}` keeps the spaces and newlines after a CJK character, which CJK.sty swallows
    there (CJK.txt:259-263; `\CJKnospace` the same inside `{CJK}`): `\begin{CJK*}{UTF8}{gbsn}中文 x 中文<newline>
    end\end{CJK*}` pdflatex "中文x 中文end", ours "中文 x 中文 end" (base alike): a Chinese line broken over source lines
    keeps a space at each break. Fix: the byte-mouth CJK character skips the spaces after it while
    the `\CJKnospace` mode is on; 2
  - CJKEVERYPAR — [binding, CJK] a `{CJK}` whose body is empty or starts with vertical material (`\section`, a float)
    starts a paragraph and runs `\everypar` at `\begin`, where TeX starts none (`enter_horizontal`; the body's first
    material should start it): `\everypar{\stepcounter{pc}}` then an empty `{CJK}` and one around a figure, pdflatex
    "Count: 0.", ours 2 (repro `boxes-groups/cjk_env_empty_body_starts_no_paragraph_red`). Fix: a modeless environment
    body keeps its outer mode (the kernel route, 152 of 276 `DefEnvironment!`s are modeless); 1
  - I694 — tcolorbox: flow-content boxes as a semantic CSS block in HTML where the fixed-geometry SVG overflows (issue
    #694; the largest ar5iv blocker, AR5IVTALLY 2026-12-12; design `agent_reports/ADV_I694_2026-12-12.md`). Restart from
    the local branch `parked/I694-r5` (50bd76c6449; gates passed, A/B 0 worse) and ar5iv-css `feat/tcolorbox-flow-block`
    (18143d8, local). Round-5 blocker (`agent_reports/REV_I694r5_2026-12-20.md` B1): a float whose `\caption` sits in a
    flowing box loses its numbered id, labels and list entry (S2.T2 becomes S2.fig1); repros
    `agent_reports/I694_v082_repros/`; the tcolorbox manual census `agent_reports/TCBMANUAL_2026-12-20.md` (invisible
    parts kept drawn, `after=\hfill` rows, `lower separated=false`); 5
  - QA11 — the native pgf/l3fp inventory's rest (done 2026-11-14: `agent_reports/report_QA11.tsv`, probes `scratch_QA11/`; l3fp native 0/72k mismatches and pgfkeys 0/33 KEEP, raw pgfkeys +5.6…+16.9 %; pgfmath 34/90 differ from pdflatex, 29 Perl-origin; Root A — expandable closures run inside TeX's optional-space scan after a unit, tex.web:8869, 2606.14412's 55 false E, repros `scratch_QA11/rc/rc.tex`, `rc2.tex` — is QA11A, PR #872 merged): Root B, a dimen register above `\maxdimen` raises no "Dimension too large" (gullet.rs:4719-4734 skips tex.web:8870-8872's attach_sign check; `scratch_QA11/k1/k3.tex`; Perl the same; an Error-boundary batch, census first); DROP-FOR-RAW after an A/B: `\pgfsetdash` (pgfsys_latexml_def.rs:996), `\pgfmathsincos`, candidate `\pgfmath@smuggleone`; native pgfmath misses TeX's Errors on `123456789/1000000`, `-1e5/10`, `1/0` (OD #259), `"a"=="a"` — fold into OD #1012; 3
  - QA43 — the binding-retirement census's rest (done 2026-11-14: `agent_reports/report_QA43.tsv`, probes `scratch_QA43/`; of 434 `*_sty.rs`, 173 keep (markup), 94 `DefMacro` copies (86 already raw-load), 60 stubs (41 with no TL 2025 raw file), 1 perf shim; 40 probed; the 16 RETIRE-SAFE kept — times 5101 users, mathrsfs 4426, xspace 3652, balance, placeins, lmodern, stfloats, helvet, fullpage, eucal, courier, indentfirst, euscript, etex, afterpage, overpic 376; raw better for xspace before `\footnote`, eucal/euscript, overpic; each binding ≈7-18M instructions on a ≈1.0G floor, 0.7-1.8 % — DG 2026-11-15 deferred their retirement until after the release, to revisit with real-paper cost measurements): 11 NEEDS-WORK — raw geometry `Error:unexpected:\fi` after "detected driver: pdftex" (8.3k users; `scratch_QA43/probes/geometry/raw2`, pdflatex clean; a kernel gap if a paper ever raw-loads geometry), microtype `\MT@setup@*` undefined, fancyhdr/textcase/footmisc/newtxtext cost; the newtxtext binding leaves `\textsu`/`\textlf`/`\textosf` undefined; 3
  - THMEDPSRES — REGFIX-E's residuals (PR #960): fixed (thm-listof's filters, edpsmath's keywords, the MSC edition,
    1704.06431's self-stepping item label) but for three REDs: `lists/item_label_label_after_its_counter_step_red`,
    `lists/item_label_sets_currentlabel_in_a_nested_list_red`,
    `package-bindings/thmtools_onlynamedtheorems_lists_named_only_red`; 1
  - ICONFONTS-RESIDUAL — (ICONFONTS landed 2026-11-27: ccicons + manfnt glyph maps, OD #645) a U-family character is measured
    from the glyph it maps to, not the font's TFM (`\textdbend` raised 10.3pt vs TeX 11pt; RED
    `fonts-nfss/u_family_char_metrics_are_not_its_tfm_red`); plain `\font` with `lcircle` may drop `\char` with no Warning
    (suspected, as manfnt did); ccicons' EU/JP non-commercial icons print the dollar form 🄏 (no Unicode €/¥ forms);
    deferred from ICONFONTS: academicons (`\aiOrcid` → "˙"; 1/30k prints an icon; a binding mapping orcid to
    `\lx@orcidlogo`; 2505.06393's shipped XeLaTeX academicons losing an `\href` iD in `\affil`); eulerpx `\sum` → "X"
    (2501.18458, RED `fonts-nfss/eulerpx_sum_reads_as_its_slot_letter_red`, ~480); the DINGBAT Warning does not check
    a per-family `{enc}_{family}_fontmap` (sect13.rs ~:2624; no family hits it today); 3
  - THMTOOLSSIBLING — (REGTAILD review; row R: a diagnostic regression — an Error became a Warning where pdflatex errs) a theorem counter thmtools cannot find is a Warning where TeX errs: amsthm + thmtools
    `\declaretheorem[sibling=\relax]{theorem}` gives 0 Errors, 1 Warning and "Theorem 1" (main before REGTAILD: 1 Error); pdflatex
    stops at its 100-error cap with no PDF (aliasctr `\@nocounterr` the second error); a robust `sibling=\mythm` the same, and the Warning stringifies the name (`\protectlemma`);
    the Warning is `thmtools_sty.rs` ~:84-91's choice (witness 2107.02579). A robust `numberwithin=\mysec` hides pdflatex's 1 error
    likewise (the number matches). Probes `scratch_revregtaild/r1/p/` c12, t6, t1; no corpus witness (REACH5: 0 of 155 counter-key users in ~60k papers name an undefined counter);
    RED `macro-state/thmtools_unknown_sibling_errs_red.tex`; the faithful Error waits on COUNTERCHAIN-JMLRTHEO (v0.8.2; the repro's comment says COUNTERCHAIN-RESIDUAL) defining
    `theo`, else 2107.02579 and 2105.04240 gain false Errors; 1
  - NATNOTEBRACKET — [binding] (APAYEAR review; row R: a silent loss) a citation note holding a braced `]` is cut:
    `natbib_invocation` (natbib_sty.rs:236) re-wraps the note in `[...]` without braces, for apacite, theapa and every
    other caller; the probe's only message is `Warning:expected:ids Missing Entry` for its absent bibliography entry,
    and nothing reports the cut; synthetic. With the note braced, apacite's natbibemu `\cite` can be bound protected, as
    apacite.sty:883 declares it (THEAPAROBUST review); bound protected before that, `\usepackage[natbibemu]{apacite}`
    with `\protected@edef\y{\cite[{see \citep{a,b}}]{c}}` and `[\y]` prints raw `\@@bibref` text. Narrower than written
    (pdflatex check 2026-12-04): TeX keeps the braced `]` only in the two-note form, so only that form is our loss; 1
  - SELFGUARDRELOAD — [binding] a bound file that guards its own reload still re-runs its binding on a second `\input`,
    and the re-run replaces the document's later definitions:
    `\usepackage{verbatim}\renewenvironment{comment}{[}{]}\input verbatim.sty` then `A\begin{comment}x\end{comment}B.`
    gives "A" (pdflatex and Perl "A[x]B."); wrapfig the same. Also oberdiek (ltxcmds, kvoptions, refcount, pdfcol,
    epstopdf), pstricks.tex. Fix as INPUTGUARD did for amsppt: each binding mirrors its file's guard, verbatim and
    wrapfig first (probes `scratch_revINPUTGUARD/p/` c1, c3); a loader-level declared guard only once three or more
    bindings repeat it; 2
  - DTORDINALFC — [binding] `\usepackage{datetime}\usepackage{fmtcount}` prints one fmtcount Warning ("\ordinal already
    defined use \FCordinal instead") pdflatex does not, since datetime.sty:44 has already loaded fmtcount; datetime's
    fallback `\ordinalnum` also hides fmtcount's, so `\ordinal{section}[f]` prints "3rd[f]" (base the same). Fix: define
    the fallbacks only when fmtcount is not loaded, and undo them in a `package/fmtcount/before` hook (TL 2020+, test
    `\AddToHook`). Probe `scratch_revBINDS3r2/r08_hook.tex`; 1 of 221 census datetime papers; 1
  - BLXOWNCITET — [binding] under biblatex without natbib, a document's own `\newcommand{\citet}` prints "( )" with no
    message where pdflatex prints the document's text; the binding's `\citet` is locked. No witness; 1
  - LT-ENDCONTENT — [binding] (LTCHECKFREE) a longtable.sty copy whose `\endlongtable` adds visible material is set with
    the binding's `\endlongtable`, dropping it (pdflatex prints it); 1
  - LT-SHIPPED-OWNS — [binding] (LTCHECKFREE) with the paper's own longtable.sty, a stand-in copy read later that
    redefines a longtable name (`\setlongtables`) keeps LaTeXML's definition (pdflatex: the copy's text); 1
  - CHANGESFINAL — [binding] (was CHANGESDRAFT; DG 2026-12-05: draft-mode `\deleted` text and remarks stay dropped) the
    changes binding prints `\comment`'s text under `[final]`, where pdflatex prints nothing (Perl's binding the same,
    ar5iv-bindings `changes.sty.ltxml:24-28`); 1
  - CITEMULTIDELIM — [binding] a textual citation merging same-author entries separates their labels with `,` where
    the style's `\multicitedelim` is `\addsemicolon\space` (biblatex.def:97; only the numeric .cbx files renew it to
    a comma, numeric.cbx:6; alphabetic.cbx:23-25 sets it between same-hash entries): `style=alphabetic`,
    `\textcite{sh,sh2}` of two Sterling–Harper 2021 entries gives pdflatex "Sterling and Harper [SH21a; SH21b]", ours
    "[SH21a, SH21b]" (main "[, ]", both links empty). The bibref's `yyseparator` is natbib's `,`; numeric is right
    ("[3, 4]"). Option: biblatex_sty.rs's textual bibref takes `\multicitedelim` as its `yyseparator`; 1
  - BLXSORTCOMPRESS — [binding] biblatex citations ignore `sortcites` and `numeric-comp` compression: `style=numeric-comp`,
    `\cite{sh3,ang,sh,sh2}` pdflatex "[1, 3–5]", ours "[5, 1, 3, 4]"; `\textcite{sh,sh2,sh3}` "[3–5]" vs "[3, 4, 5]";
    `style=alphabetic,sortcites` "[Ang+21; SH21a; SH21b; SH21c]" vs input order. The biblatex bibref lacks the
    `ltx_cite_sort`/`ltx_cite_compress` classes sect11.rs gives natbib and cite. Repro: the BIBLATEXCITET review's
    `p/n1.tex`, `p/a1.tex`. Same on main; 2
  - BLXLABELPREFIX — [binding] (suspected) `given_label` (make_bibliography.rs:3808) builds shorthand or
    labelalpha+extraalpha but not the `labelprefix` alphabetic.cbx:16 / numeric.cbx:17 print before the label; confirm with
    `\newrefcontext[labelprefix=A]` + `\printbibliography` against pdflatex; 1
  - BLXAUTHORTITLETEXTCITE — [binding] under `style=authortitle`/`verbose`, `\textcite` takes the numeric form ("Knuth
    [2, MFbook]", biblatex_sty.rs:1347 `!blx_is_authoryear()`) where pdflatex prints "Knuth (TeXbook) and Knuth (MFbook)"; 1
  - MPRPARVBOX — [binding] `\begin{mathpar}\inferrule{a}{b} \and \vbox{\hbox{cc\par dd}}\end{mathpar}` (also `\vtop`,
    `\vcenter`): pdflatex "cc dd" 2 em apart; ours two paragraphs (base too). `par_restored()` counts any vertical
    frame, where TeX restores `\par` only under `\@parboxrestore` (`\parbox`, `{minipage}`, p cells, footnotes). Closes
    with KERNELPARBOXRESTORE; 1
  - MINTEDCACHEOUTDIR — [binding] minted 2's `outputdir=` prefixes its cache path (minted2.sty:80-81, :507); the cache
    reader ignores it (minted 3 rejects the option, minted.sty:259-269). One census paper sets it, in a finalizecache
    variant only (2407.05040); 1
  - MINTEDCACHELASTNUM — [binding] a coloured cache listing does not record its last line number, so a following
    listing with `firstnumber=last` counts from the listing before it (listings sets `LISTINGS_LAST_NUMBER` only in
    its scanner). One cache-shipping census paper uses `firstnumber`; 1
  - MINTEDCACHEESCAPE — [binding] a display whose cached body carries TeX that Pygments passed through unescaped (a
    `mathescape` or `texcomments` comment's `$…$`, an `escapeinside` pair) keeps the listings path, its escape typeset
    but without Pygments' colours; a `\mintinline` under `texcomments`, `mathescape` or a non-empty `escapeinside` does
    so even with no escape in it (all 39 snippets of 2105.13151, `\setminted[prolog]{…mathescape…}`). Colouring around
    the escape needs the comment's TeX digested inside the cached body. 2105.01632, 2409.09376, 2105.13151; 3
  - LSTLINECUTNUMBER — [binding] the listings scanner tests `firstline`/`lastline` against the printed number, which
    starts at `firstnumber`, not against the source line (listings.sty:1557-1567, :1841-1842 `\lst@lineno`): a
    three-line `\begin{lstlisting}[firstnumber=10,lastline=2,numbers=left]` shows no line where pdflatex shows two, and
    `[firstnumber=5,firstline=2]` shows line 1 too (base the same; a minted listing with these keys takes that path); 1
  - MINTEDMATHTWIN — [binding] two listings with the same code, the first plain and the second under `mathescape`, share
    one cache key (`$a^2$` and `\PYGZdl{}a\PYGZca{}2\PYGZdl{}` read alike), and `find_body` tests only the body it
    picks (minted_frozencache.rs `find_body`), so the second shows `$a^2$` as coloured code where pdflatex typesets
    a² (base: math); the same can come from a stale hash-named minted 3 body; fix: decline when any body under the
    key passes TeX; minimal: `\begin{minted}{python}x = 1 # cost $a^2$\end{minted}` then the same under
    `[mathescape]`, with both cached bodies; synthetic; 1
  - MINTEDAUTOGOBBLE — [binding] `autogobble` (minted2.sty:920 `\minted@autogobble`; latexminted's `textwrap.dedent`,
    command_highlight.py:353-354) is not in the cache key, so an indented `autogobble` listing misses its dedented
    body and goes uncoloured (colour only; text right); suspected, not converted; 0
  - ALGXLABELZERO — [binding] a `\label` on an algorithmicx line before any numbered one keeps its line, where
    pdflatex's `\ref` prints "0" (`\@currentlabel` is `\theALG@line` at 0, algorithmicx.sty:77): on a `\Statex` line
    (`\begin{algorithmic}[1]\Statex b\label{s}\State z\end{algorithmic}\ref{s}`) `\ref` prints the line's id
    "algx1.l0"; on a `\Require x\label{r}` line (tagged, no `refnum`) it prints the tag, "Require:"; no witness; 1
  - ALGXCOMMENTTAIL — [binding] text after algpseudocodex's right `\Comment` on the same line renders before the
    comment: the comment is `float:right` and the text stays in the flow ("a x … ▷ more"), where pdflatex sets "▷
    morex" flush right, the text after the comment (overfull; `\EndFor\EndWhile\color{red}\Comment{more} x` in repro
    `listings-algorithms/algpseudocodex_comment_after_hidden_end_stays_on_its_line`); the general float model of the
    comment, pre-existing; no witness; 1
  - ALGXRESTOREMARK — [binding] a listing that opens on a hidden end (after `\algrestore`) followed by a mark only
    (`\algrestore{s}\EndWhile\hypertarget{t}{}\State z`) keeps an untagged line for the anchor, a blank line in HTML
    where the PDF sets none: no line above in that listing to join (`fold_into_previous_line`); MAIN1359 raised
    "Error:malformed:ltx:anchor isn't allowed in ltx:listing" there; carrying the marks to the next line would close
    it; no witness; 1
  - ALGXZEROHEIGHTDRAW — [binding] a drawing shorter than a text line after a hidden end (zero height, or thin ink such
    as `\hypertarget{t}{\rule{2cm}{1pt}}`, which moves the next line by about 1pt in the PDF)
    (`\EndWhile\begin{picture}(100,0)\put(0,0){\line(1,0){100}}\end{picture}\State z`) keeps an untagged line of
    its own, a blank `min-height:1em` line in HTML (LaTeXML.css:478), where pdflatex takes no space and draws the rule
    at the hidden line's baseline; `weigh` tests the height only of a picture that
    draws nothing (`draws_nothing`, `has_height`); MAIN1359 set it beside the line above; no witness; 1
  - ALGXSOULEMPTY — [binding] an empty soul `\hl{}` / `\ul{}` after a hidden end (`framed="underline"`) counts as ink,
    so it keeps a blank untagged line, where pdflatex takes no space; `weigh` should count `framed` as ink only for the
    values that draw a box (`rectangle`, the edge/circle values) and weigh `underline`/`overline` by their content
    (`\uline{}`, `\st{}`, `\so{}` the same check); no witness; 1
  - ALGXMARGINPAR — [binding] a `\marginpar` after a hidden end (`ltx:note role="margin"`) gets an untagged line with
    its † mark, where pdflatex sets the note in the margin on the line above's baseline and takes no space; weigh it as
    a mark (a footnote mark stays ink: it prints on its own line in the PDF); no witness; 1
  - MINTEDBEGINLINEOPTS — [binding] minted 3 reads a `[…]` after `\begin{minted}{<lexer>}` on the same line as options
    (`\FV@Environment`'s `\@ifnextchar[`, fancyvrb.sty:93-98, for fvextra's `VerbatimBuffer`): `\begin{minted}{python}
    [linenos]` numbers its lines in pdflatex; ours drops the options without a message (minted 2 errs, as ours).
    Synthetic, no A/B paper; 1
  - MINTEDSTEPNUMBER — [binding] fancyvrb's `stepnumber=n` numbers the lines whose number is a multiple of n
    (fancyvrb.sty:1049), listings every n-th from the first; minted's `stepnumber` is dropped unless
    `stepnumberfromfirst` (listings' reading): `\begin{minted}[linenos,stepnumber=2]{python}` over four lines numbers
    1 2 3 4, pdflatex 2 and 4. Fix shape: a fancyvrb counting mode in listings' `lst_do_number`; 1
  - MINTEDNUMBERBLANK — [binding] fancyvrb's `numberblanklines=false` leaves a blank line uncounted
    (fancyvrb.sty:1028-1038), listings counts it; dropped: `[linenos,numberblanklines=false]` over `a = 1`, a blank
    line, `b = 2` numbers 1 2 3, pdflatex 1, none, 2. Same fix as MINTEDSTEPNUMBER; 1
  - MINTEDLABELKEY — [binding] fancyvrb's `label={Code}` prints "Code" in the top rule of a `frame=lines`/`single`
    listing (fancyvrb.sty:833); dropped, as listings' `label` is a `\label`: `[frame=lines,label={Code}]` prints
    "a = 1", pdflatex "Code a = 1". Fix shape: map it to listings' `title`, with fancyvrb's `[top]bottom` form; 1
  - MINTEDLSTSETBG — [binding] a document's `\lstset{backgroundcolor=\color{yellow}}` colours the first listing after
    it, a minted one included, and no listing after that: `LISTINGS_BACKGROUND` is global and cleared at its first use
    (listings_sty.rs `\lst@@@set@background`); pdflatex colours every `{lstlisting}` and no minted listing
    (lstmisc.sty:1358 `\def\lst@bkgcolor{#1}`, local). Fix shape: the background as a scoped listings key, then
    `backgroundcolor={}` in `MINTED_LST_RESET`; 2
  - MINTDISPLAY — [binding] `\mint{python}|x = 1|` is a one-line display in minted (numbered under `linenos`), an
    inline `\lstinline` here: `\setminted{linenos} A \mint{python}|x = 1| B` prints "A x = 1 B" in one paragraph,
    pdflatex "A", a displayed "1 x = 1", "B"; 1
  - MINTINLINEBG — [binding] an inline minted snippet's `bgcolor` (`\mintinline[bgcolor=yellow]`, `\setmintedinline`,
    `\mint[…]`) is not drawn: listings keeps a background in a global the next display listing takes, so the inline
    path sets none (`minted_options_as_listings`); pdflatex fills the snippet. Perl's `\lstinline` draws none either
    (listings.sty.ltxml:965-966 `\lst@@@set@background` skips `LISTINGS_INLINE`). Fix shape: a background on the inline
    `ltx_lstlisting` text, with MINTEDLSTSETBG's scoped background; 1
  - MINTEDHIGHLIGHTLINES — [binding] fvextra's `highlightlines={2}` (and `highlightcolor`) shades the listed lines;
    dropped: `\begin{minted}[highlightlines={2}]{python}` over two lines prints no shade, pdflatex line 2 on a yellow
    band (fvextra.sty `highlightlines`). Fix shape: a class or background on the listed `ltx_listingline`s; 1
  - MINTEDFORMATCOM — [binding] fancyvrb's `formatcom=\color{red}` runs before the listing (fancyvrb.sty:605), so its
    font or colour applies to every line; dropped (2602.03777's `formatcom=\shellfgcolor`). Fix shape: run it in the
    listing's group, as listings' `basicstyle`; 1
  - MINTEDSPACECOLOR — [binding] fvextra's `space=`, `spacecolor=` and `tabcolor=` (fvextra.sty:2168-2184) change the
    visible-space and tab symbols under `showspaces`/`showtabs`; dropped, listings' ␣ printed. Synthetic; 1
  - MINTEDREFLABEL — [binding] fancyvrb's `reflabel=<key>` labels the listing for `\pageref`; dropped, so
    `[reflabel=code1]` then `See page \pageref{code1}.` gives an empty `<ref labelref="LABEL:code1"/>`, pdflatex
    "See page 1.". Synthetic; 1
  - MINTEDPREPROCMATH — [binding] a C preprocessor line is a comment to Pygments (`Comment.Preproc`), so `mathescape`
    draws its `$…$`; listings marks only the directive keyword, so the `$` stays code under `lx@pygments`:
    `\begin{minted}[mathescape]{c}` over `#define K $k$` prints `$k$`, pygmentize `\PY{c+cp}{define K $k$}` (k math;
    MAIN1353 drew it). Fix shape: under `lx@pygments`, the rest of a directive line reads its escapes as a comment.
    Synthetic; 1
  - MINTINLINEPYG — [binding] minted's style macros (`\PYG`, `\PYGZdq`, …) are defined for a display's escape only, so
    pasted Pygments output in a `\mintinline`/`\mint` escape is undefined: `\mintinline[escapeinside=||]{python}{x =
    |\PYGZdq{}| + 1}` gives an Error and prints `\PYGZdq`; Pygments prints `x = " + 1`. Fix shape:
    `\minted@styledeffallback` in the inline listing's group as in the display's. Synthetic; 1
  - LSTTEXCLSPACE — [binding] under listings' `texcl` (and minted's `texcomments`) the space after the comment
    character is dropped: `\begin{lstlisting}[language=Python,texcl]` over `x = 1 # $\gamma$ \textbf{b}` prints
    `#γ b`, pdflatex `# γ b` (as Pygments' `\PYZsh{} $\gamma$`); Perl alike. Synthetic; 1
  - MINTEDMATHUNBALANCED — [binding] an unbalanced `$` in a `mathescape` comment opens math that runs past the line
    end and eats the next line: `\begin{minted}[mathescape]{python}` over `x = 1 # costs $5` and `y = 2 # and $z$`
    gives one line `x = 1 # costs [M:5y=2#and]z` and 2 Errors; Pygments keeps the math in the line's `\PY` group, so
    the next line stays. Pre-existing (MAIN1353 alike). Synthetic; 1
  - HALLOWEENTEXATTR — [binding] halloweenmath's `\ghost` (and its siblings) put their internals
    (`\lx@pic@polyline`, `\mathchoice` branches) in `tex=`, where BM's reversion rule wants the user's macro
    (2411.16612: 62 on MAIN1353, 79 with minted escapes run). Fix shape: a halloweenmath binding reverting its
    user-level commands; 1
  - MINTEDFIRSTAFTERLAST — [binding] `firstline` past `lastline`: fancyvrb prints from `firstline` on, listings
    nothing: `\begin{minted}[firstline=3,lastline=2]{python}` over three lines prints none, pdflatex the third.
    Synthetic; 1
  - MINTEDCACHELANG — [binding] a minted display drawn from a `_minted/` frozencache has no `ltx_lst_language_<lang>`
    class (`class="ltx_lstlisting"`), where the uncached listing has it. Pre-existing; 1
  - LIPICSCLEVEREF — [binding] lipics_cls.rs loads cleveref unconditionally, where lipics-v2021.cls (1912.06110's copy
    :187, :1090-1091; the binding cites another version's :1113) loads it only under the `cleveref` class option:
    `\documentclass{lipics-v2021}` + `\cref{a}` is undefined in pdflatex, resolved by us (witness 2606.01187, the
    binding's comment, which keeps it because Perl gets cleveref from its dependency scan of the shipped class); 1
  - NAMEREFTHMNOTE — [binding] `\nameref` to a noted theorem prints the title's note with its parentheses and period:
    `\usepackage{amsthm,hyperref}\newtheorem{theorem}{Theorem}` … `\begin{theorem}[Main]\label{a}A.\end{theorem} See
    \nameref{a}.` — pdflatex "See Main.", ours "See (Main)..", same on MAIN1353. Without a note ours prints ".", amsthm
    nothing (nameref.sty:276-290), and the kernel's theorem names its section (:266-272 reads a note only). Repro
    `package-bindings/theorem_end_mark_and_named_references_red`; 1
  - AMSBOOKTWOCOL — [binding] amsbook's `twocolumn` option is a no-op (amsbook_cls.rs), so without a page package its
    page stays one column at 345pt where pdflatex gives two of 175pt of 360pt (amsbook.cls's `\@twocolumntrue`, as
    amsart's); with `[margin=1in]{geometry}` ours is pdflatex's 229.8775pt; 1
  - GEOMRESTORECOLS — [binding] `\restoregeometry` and `\loadgeometry` restore geometry's page but not the saved
    `\if@twocolumn` and `\columnsep` (geometry.sty:107, :114 `\Gm@save`): a one-column document's `\twocolumn` then
    `\restoregeometry` is one column at 469.75502pt in pdflatex, ours two of 229.8775pt; 1
  - MULTICOLFLOATWARN — [binding] a float inside `{multicols}`: pdflatex warns "Floats and marginpars not allowed
    inside `multicols' environment" and drops it, ours keeps it, set at the column's registers, silently; multicol's
    "May not work with the twocolumn option" warning is not emitted either (probe: `\begin{figure}` in a
    `{multicols}{2}` of an article); 1
  - MULTICOLHEADING — [binding] `{multicols}{n}[heading]` in a float: 2 `Error:malformed` (`ltx:para` in
    `ltx:figure` / `ltx:p`), base = head = Perl (2 errors). Perl's template (multicol.sty.ltxml:22, :27)
    `<ltx:para><ltx:p>#2</ltx:p><ltx:para>` opens a second `ltx:para` instead of closing the first (KNOWN_PERL_ERRORS
    #150 covers only the section heading's double `</ltx:p>`); fix: close the paragraph, extend the KPE; 1
  - MULTICOLRL — [binding] multicol's documented `\RLmulticolcolumns` / `\LRmulticolcolumns` are undefined: 2
    Errors (base, head, Perl), pdflatex clean; 1
  - AASABS478 — [binding] the AASTeX classic abstract (aastex631.cls:897-902, aastex701.cls:2342-2348: `\hsize = 478pt`
    outside `modern`; `[twocolumn]{aastex631}` pdflatex 478.0/513.117/478.0 for `\linewidth`/`\columnwidth`/`\hsize`,
    ours 513.117 since REVTeX's abstract declaration is inherited); 2
  - TXWDQUANT — [binding] quantumarticle's page (geometry `margin=2cm,bottom=3cm` in two columns, 3cm in one,
    quantumarticle.cls:282-284, `\columnsep` 20pt :913): TL 2025's pdflatex stops at the class's begindocument hook
    rule, so no oracle; ours 345pt with `Info:page:twocolumn`; aastex7.cls (not in TL 2025) likewise undeclared; 1
  - TXWDRV40 — [binding] REVTeX 4.0 `twocolumn`: pdflatex's body reads `\columnwidth` = `\textwidth` (510/510pt; 468
    at 12pt), ours the declared column (246pt, 229pt), since TWOCOLPAGE; cause not read; 1
  - MHCHEM — a semantic mhchem binding (DG 2026-11-13: deferred, planned; Perl ships none; stage 1 merged as #850, its rest MHCHEM-BM; #837 prescripts and #838 arrow heads fixed the raw path's isotopes and `<=>`): option (a) of study `agent_reports/2026-11-13_MHCHEM0_report.md` —
    a thin binding over mhchem's output layer (`\__mhchem_output_coreFive:nnnnnnn`, mhchem.sty:2774; amounts, `+`, arrows, bonds), keeping its parser:
    element tokens (the run split on `[A-Z][a-z]*`, mhchem keeps "MoO" one slot), `mmultiscripts` for isotope/count/charge (charge lifted to the
    formula, minus U+2212), arrows as relations, one `<math>` per `\ce`; ~0.9 % of arXiv (~13k papers; 6,268 calls in the 30k census: 53 % counted
    formulas, 14 % isotope prescripts, 7 % charges); raw path costs ~0.22 s per `\ce` (148 → 34.8 s) — a perf item first; issue comments #824/#825
    record the detail; 5
  - XYREFWIDTH — [binding] `\cite`, `\cref` and `\multirow` inside a boxed `tabular` measure wider than TeX's text, Perl
    alike: `\fbox{\begin{tabular}{c}Weight systems on\\Chord diagrams \cref{aa}\end{tabular}}` 178.97pt (Perl 181.30pt,
    TeX 130.63pt); keeps 1908.00042 (14 Errors) and 1912.10425 (4 dimen Errors) overflowing after XYSIZERS; 2
  - ENCMAPS2 — [binding] font maps for IL2 (92 papers), L7x (14), LCY and OT6, from il2enc.def, l7xenc.def, lcyenc.def and
    ot6enc.def, as `t4_fontmap.rs`; until then their own letters print OT1's glyph or are dropped. Under
    `[IL2]{fontenc}` and `[czech]{babel}` `\uv{cz}` prints „cz“ in pdflatex, `cz` here: `\clqq` (slot 254) goes with a Warning,
    `\crqq` (il2enc.def:144, `\char255`) silently; 3
  - VNTEXT5 — [binding] `\usepackage{vntex}` (and its input-encoding options) does not select T5: vntex_sty.rs, written
    when TeX Live had no vntex.sty, loads t5enc.def's commands only, so `Ơn Ấn` prints `n ´n`; `[T5]{fontenc}` and
    `[utf8]{vietnam}` are right. Fix: load the real vntex.sty where it is found. RED
    `unicode-catcodes/vntex_selects_t5_red`; 2
  - CLASSBASEEXTRA — [class] aastex5, SNmult, svmono, svmult and atlasdoc load a base class theirs does not; 1
  - WILEYOWNNAMES — [binding] LOW: the Wiley bindings define `\DOI`, `\papertype`, `\runningheads`, `\artmonth` and eight more
    names no copy of the class read defines, so a paper's own `\newcommand{\DOI}[1]{doi:#1}` is ignored and its text
    leaves the paragraph for a note; synthetic (0 witnesses looked for); 1
  - CNAMEGROUP — [binding] LOW: `\cname` is a group, the class's is not: a `\def` in it does not reach `\cyear`; synthetic; 1
  - CORRESNOSUP — [binding] LOW: a mark set in math without `^` (`$*$ \email{…}`, `$\dagger$`) opens no `\corres` line: the
    text stays on the page, each e-mail on its author (1904.09127, 2011.06944); 1
  - CORRESSHAREDSTAR — [binding] LOW: a `\corres` line naming two of four starred authors is the note of all four, as the
    page's `*` reads (2505.03896: two are starred for equal contribution); 1
  - CORRESDEF — [binding] LOW: a `\def` in one `\corres` line does not reach the next line's note; synthetic; 1
  - ONEADDRESS — [binding] LOW: the one unkeyed `\address` under several authors stays on the last; the PDF prints it for all
    (1712.09144, 1908.05398); 1
  - ACROTOOLTIP — [binding] an acronym's pdf `tooltip` prints as a note mark before its plural s (2412.08690); 1
  - AAV8ORDER — [binding] aa v8+ `[twocolumn,onecolumn]` without `referee`: pdflatex two columns of 256.0748pt in
    523.5307pt (aa.cls v8.3 :75-82 declares `onecolumn` first, the unstarred `\ProcessOptions` :154 runs them in that
    order, geometry gets `\aa@column` :193; v8.1 1403.1122, v8.3 1510.07016, v9.4 2609.02726), ours one column
    (aa_cls.rs `last_class_option`), main 345pt; v7 is one column in pdflatex; OD #1197's "two-column unless
    `onecolumn`" is wrong for this shape; pre-existing; 1
  - THMTOOLSHOOKNUM — [binding] with thmtools' autoref hook pasted, `\cref` prints "lemma 1.2" and the restated lemma is
    2.1, pdflatex "theorem 1.2" and 2.2; 1
  - BABELENGDATE — [binding] `\selectlanguage{american}` after british keeps british's `\today`; 1
  - LSTFIRSTNUM — [binding] listings' `firstnumber`: `last` after `\setcounter{lstnumber}{50}` (TeX 50, ours 7), a macro
    (`firstnumber=\themy`: TeX 12, ours 1), `last` after a `print=false` listing (TeX 1, ours 3); 1
  - LSTRANGEMARK — [binding] listings' `linerange={start-stop}` with text markers shows the whole listing; 3
  - LSTEMPTYLINES — [binding] listings' `emptylines=1` is ignored; 1
  - OMNICHAPLST — [class] a listing in an unknown class that uses `\chapter` is 1, 2, 3: `\c@chapter` exists only from the
    first `\chapter`, after the listings hook ran; LABELCLS; 1
  - UCSDECIMAL — [binding] ucs's `\DeclareUnicodeCharacter{<decimal>}` is read as hexadecimal (contrib `ucs_sty.rs`): another
    character is declared, with 4 Errors (2203.11836, 2211.15517, 2406.11400), 1 (2102.11488) or none (1211.6341); 1
  - NEWUNICHARNAME — [package] a `\newunicodechar` character inside a `\csname` runs its replacement. Synthetic; 0
  - NICECUSTOM — [binding] nicematrix's `custom-line={command=X, ccommand=Y, letter=L}` defines no command and no column
    letter (nicematrix.sty:6710); `\DoubleRule`, its manual's example, is a fixed name. 2401.06240 (1 Error), 2502.17625; 1
  - NICENOTE — [binding] `{NiceTabular}`'s keys `caption=`, `short-caption=`, `label=` and `tabularnote=` and its
    `{TabularNote}` lose their words without an Error (nicematrix.sty:1182-1200); 1
  - XCOLORTABLE — [binding] xcolor's `\rowcolors` exists without the option `table` (`xcolor_sty.rs`), where TeX leaves the
    name to the document: a `\newcommand{\rowcolors}` is ignored; and ours leaves the space after it in the cell (colortbl
    ends it with `\ignorespaces`): 38.17pt for 34.83pt, 2609.01437; 1
  - DIAGBOXCALC — [binding] diagbox's lengths are calc expressions (diagbox.sty:46-88): `width=2cm+6pt` drops the `+6pt`; 1
  - ADJBOXSIZE — [bindings] adjustbox's `width=`, `height=`, `angle=` (`\adjustbox`, the environment, `\adjustimage`) reach
    no box, as in Perl: `\adjustbox{width=\linewidth}{…}` of a 580pt tabular writes `xscale="1"`
    (`\resizebox{\linewidth}{!}{…}` gives 0.5948); `max width=`, `scale=` and `\resizebox` scale right;
    `{adjustbox}{width=\textwidth}` around a wide table is a common idiom, reach to be measured by a census; witnesses of
    the former row ADJBOXWIDTH: 2304.14646 and the `\subcaptionbox` case (LONG_TAIL notes); 3
  - ANYSIZE — [bindings] `anysize`'s `\marginsize` sets no `\textheight`: a box resized to 0.1 of it states 0.202 for 0.1831; 1
  - PMBTEXT — [binding] `\pmb{$y$}` and `\pmb{word}` in text are valid (amsbsy.sty `\pmb@@`), but `\pmb` is `\let` to `\boldsymbol`:
    a Warning naming `\boldsymbol`, y medium; Perl the same; synthetic; 1
  - BMACCENT — [binding] bm.pdf's `$\bm{\hat}{a}$` (a bold hat on a medium a) and `$\bm\sqrtsign{abc}$`: the command loses the argument
    behind the brace, an empty hat beside a, no root sign, without a Warning; pdflatex 0 errors; synthetic; 2
  - REVTEXBM — [binding] RevTeX 4-1/4-2 without bm: `\bm $x$` in text gives 1 Error and bold text behind it, pdflatex 0 errors
    (revtex4-2.cls `\REV@bm` takes the `$`, then `\bm` is `\relax`); synthetic, no paper in the 15 checked; 1
  - BMBOXFONT — [binding] a formula in a box in a bold formula (`\bm{$a\hbox{$n$}$}`): n medium, pdflatex bold (bm.sty:254-259 sets
    `\boldmath` in the group); without a diagnostic; synthetic; 1
  - BMDOLLARSPLIT — [binding] a display whose two dollars come from different macros in `\bm` (`\newcommand\om{$}`,
    `\newcommand\dd{\om\om x\om\om}`, `A \bm{\dd $y$} b.`; `\newcommand\m[1]{$#1$}`, `\bm{\m{\m{x}} $y$}`): pdflatex 0 errors and a
    display; ours bold text without a diagnostic, or 2-4 Errors; these macros err outside `\bm`; synthetic, 0 of 60 papers; 1
  - NICELABELCELL — [binding] `{NiceTabular}`'s second option group and nicematrix's label cells and diagonal nodes; in one commit with
    NICENOTE, since the group alone would hide the notes (2206.12224, 2404.03434); 2
  - BEAMERTMPLOPT — [binding] `\setbeamertemplate{footline}[frame number]` prints "frame number]" (every TeX Live, 0 errors):
    `def_macro_noop("\\setbeamertemplate{}{}")` (beamer_cls.rs) reads the `[` as its second argument, where
    beamerbasetemplates.sty:92-111 reads an option, then the arguments its `\defbeamertemplate` declares; the verbatim
    `\beamertemplate…` setters pass `[…]` too; 1
  - SVMULTLNDEPTH — [binding] svmultln.cls:354 sets `secnumdepth` 2: a `\subsubsection` has no number, ours "1.1.1.1"
    (2206.03237); the dependency load of article.cls resets the 3; 1
  - ALGO2EBESIDE — [binding] algorithm.sty's or siamart's `{algorithm}` beside `[algo2e]{algorithm2e}` shares one counter: TeX 3.1, 5.1
    (2401.04783), 2.1, 3.1, 4.1 (1812.03871; ours 1, 2, 3), 1, 2, 3 (1911.09016; ours 4.1, 6.1, 7.1); a document that then renews
    `\thealgorithm` with its section counts through (synthetic; new with this batch); 1
  - ALGOCFNAME — [binding] algorithm2e's own counter name `algocf` is not read: `\renewcommand{\thealgocf}`, `\setcounter{algocf}`,
    `\numberwithin{algocf}{section}` have no effect (2009.06170 S1 to S4, 2403.14765 S1, 2208.10521 A1, 2603.18654 4 to 6, 1803.03622,
    1803.04452, 1409.1881); 2
  - SVMULTEDITCHAP — [binding] an edited svmult.cls that blanks `\thechapter`: TeX 1, ours 1.1 (2403.07875; kin 1907.09236); 2
  - MKTITLECTR — [binding] `\def\maketitle{\oldmt\setcounter{equation}{5}}` in llncs, svproc, svmult: TeX 6, ours 1 (synthetic); 0
  - PSTRPUTREF — [pstricks] `\rput[b](x,y){…}` ignores its reference point: the box is always centred on the point; 2
  - FLOATROWSUBCAP — [binding] floatrow's `\floatbox` / `\capbeside` with two `\subfloat`s, or its caption before an object
    of sub-floats: 3 Errors (`ltx:toccaption`, `ltx:caption`, `ltx:logical-block` in `ltx:block`) and an unplaced
    caption. The layout's nested vertical boxes (floatrow.sty:363-418) reach the block planner as one block. Red files
    `red_tests/REGBIND/captions-floats/attack_floatbox_caption_first.tex`, `floatrow_capbeside_with_two_subfloats.tex`; witness
    1811.08751 (39 Errors); 1
  - TBLRBREAKTOKEN — [binding] tabularray: a macro that matches a literal `\\` in a cell's braces (`\def\s#1\\#2\relax`,
    `\seq_set_split:Nnn … {\\}`) no longer finds it: `tblr_mark_breaks` has renamed it (0 -> 1 Error, words lost; pdflatex
    0). No paper of 152. Fix: name the row-ending `\\` instead and leave the cell's own. Red file
    `red_tests/TBLRBREAK/tblr_literal_break_in_a_cell_macro.tex`; 1
  - ENVMATRIX — [binding] a document's own `\env@matrix[1]` or `\env@cases` is ignored and `[cc|c]` prints as math, silently (Rust and
    Perl); about 9 papers use what they define; 3
  - DESCBEFORE — [binding] enumitem's `before={\renewcommand\makelabel…}` on a description list is ignored and its colon lost
    (1703.00124, 2411.00367, 2507.08573); 1
  - TODOWIDTH — [binding] todonotes' `\todo` is set 229.9pt wide, TeX 52.1pt; 1
  - ACMMARGINFIG — [binding] acmart's `sigchi-a` margin images are 0pt wide, TeX 170pt (1905.03640); 1
  - AMSRUNIN — [binding] amsppt's `\Runinitem … \roster\runinitem` (amsppt.sty:752-782) is undefined: one Error, its text kept; no paper of
    the 238 with `\proclaim` uses it; 1
  - OWNSMALLTL — [binding] on a TeX tree without physics.sty a paper's own myphysics.sty counts as a copy (no original to compare)
    and its text is lost without an Error; 1
  - TCBLISTINGOPTS — [binding] `\newtcblisting{ta}{listing only,listing options={numbers=left,escapechar=!}}`: `listing options`
    has no effect. No line numbers (2507.15339, 2604.15994, 2605.27124), escapes printed as code (2410.08792, 2608.24545),
    `mathescape` not read (2602.20323); 2
  - LSTINPUTSPLIT — [binding] a listing opened in an `\input` file and closed in the parent ends with the file (now an Error; the
    parent's lines are prose), where pdflatex sets one listing. `read_raw_line` stops at the end of the file. Synthetic; 1
  - LSTPERCENTEND — [binding] a `%` in an escape or a `texcl` comment hides the rest of its line, an `\end{lstlisting}` there too;
    ours ends the listing (`a // b % \end{lstlisting}` under `texcl`). Synthetic; 1
  - LSTRANGEESCSPAN — [binding] an escape over two lines, one of them left out by `lastline` or `linerange`: ours shows lines
    pdflatex drops, or drops ones it shows. Synthetic; 1
  - SPLITIDXPREAMBLE — [binding] splitidx's `\setindexpreamble[<shortcut>]{…}` and `\extendtheindex{…}{…}{…}{…}` text is not
    printed: no `theindex` environment is run for an `ltx:index`. Minimal: `\usepackage[makeindex]{splitidx}`
    `\setindexpreamble{Numbers are pages.}` … `\printindex`. Synthetic; 1
  - SHOWIDXNOPRINT — [binding] showidx with `\makeindex` and `\index{…}` but no `\printindex`: pdflatex prints the words in the
    margin; ours has neither words nor marks, since the marks go when no index is printed. Synthetic; 1
  - REVTEXARTICLE — [binding] moved here from v0.8.1: of eleven suspected papers one changes, 1601.00042 (ar5iv issue 221). Any class that
    never loads article (or book, IEEEtran, revtex4) but whose binding does answers `\@ifclassloaded{article}` with yes; 2
  - MATRIXCHECK — [binding] amsmath's `\matrix@check` (`amsmath_sty.rs`) refuses `cases`, `matrix` and `pmatrix` used by their original
    plain meanings, which it accepts (0902.0020); with ENVMATRIX; 1
  - TODOMEASURE — [binding] a `\todo` is set at 229.9pt where TeX has `\marginparwidth` (52.1pt); it does not go through
    `\marginpar`; 1
  - XSTRINGBLX — [binding] era: biblatex before 3.12 loaded xstring by default (biblatex CHANGES.md:526), so 2016-2018-era
    papers call `\StrChar` & co. without loading xstring; TL 2025 pdflatex fails the same way (`\StrChar` undefined), the
    arXiv PDF shows the output. Witness 1811.01740 (ar5iv issue 38, Fig. 4 PLRU tree bits). DG 2026-12-11: an era-gated
    load (our biblatex binding loads xstring for papers of that era), built on the legacy-TeX-Live year mechanism; a row
    until that exists; 1
  - NESTEDEQNOAMS — [binding] without amsmath, a labelled `{equation}` in a `\parbox` inside a labelled `{equation}` loses
    the outer equation's tag and id (`eq:outer` lands on `<document>`); #1195's save/restore of
    EQUATION_NUMBERING/EQUATIONROW_TAGS runs only under amsmath (sect07.rs:74/91). pdflatex: inner 2, outer ref 1. Repro
    (article, no amsmath): `\begin{equation} a=b \quad \parbox{6em}{\begin{equation}\label{eq:inner}c=d\end{equation}}
    \label{eq:outer} \end{equation} See \ref{eq:inner} and \ref{eq:outer}.`; 1
  - ACMARTMARGIN — [binding] an acmart `sigchi-a` margin image is `width=0.0pt` (TeX 170pt): the binding hands geometry
    the paper size only, and its `marginfigure` takes the column's width. 1905.03640 (2 images). Red file
    `captions-floats/acmart_margin_figure_is_as_wide_as_the_margin_red`; 1
  - AMSPPTRESRES — (AMSPPTRES: each `\ref` field digested as `\makerefbox` boxes it; math0610862 101 Errors + Fatal → 2 Errors,
    +1,985 words; math0205237 +2,144) residuals: a copy's additions over amsppt are lost (math0610862 `\Refst`, `\subrefhead`;
    1003.5377 `\SecondPage`; RED `amstex/amstex_copy_additions_are_kept_red`); amsppt's self-redefining `\title` stays refused, 1
    Error with every word kept where TeX prints "[T:Hello]" (RED `amstex/amstex_self_redefining_title_runs_red`; LOCKSIDEFX);
    post-merge REDs from the round-2 review, all synthetic (0 of the 182 `\endref` papers): a blank line inside a field glues its
    rest to the next field in an invented untagged bibitem, and one before `\moreref` splits the translation off
    (`amstex/amsppt_blank_line_inside_a_field_red`; fix: a marker with no field open ends the paragraph, as `\makerefbox`'s
    `\endgraf`, amsppt.sty:956); `\endref` inside a box (`amstex/amsppt_endref_inside_a_box_red`); a kern-only field
    (`\by\kern3em`) is dropped with its comma, where TeX prints blank width (PDF-only); cost ~30k instructions per reference
    (math0610862 +0.24 %; four per-reference group assignments, a Rust primitive would take them); Reach (census 2026-11-24):
    38/30k ≈ 3534 papers. math0205237 and math0610862 print `[??]` for each citation: their own macros write and read the `.aux`;
    3
  - RUN423SINGLES — [binding] (RUN423WORSE §2.8, rechecked on main `2a6f4cf022e` by
    `agent_reports/RC_RUN423SINGLES_2026-12-03.md`; row R: regressions, one paper each, base MAIN935 0 errors; R423FIX
    fixed (A) 2101.01603 collcell in `\multicolumn`, (B) 2109.07098 hyperref under active `<`/`>`, (D) math0210278
    AmS-TeX `\comment`, (F) 1708.02153 theapa's `\citename`) left: (E) 2303.14209, a jpp `\abstract{` brace group
    spanning the document (pre-existing, surfaced by #987; defer); not yet rooted: 2006.09862 (`\cref@currentprefix`
    recursion, Perl the same), 2411.03096 (XMArg with open text, math); closed as not Rust regressions: 2402.04763,
    1508.01879, 2107.01629, 1811.01111 (pdflatex errs at the same place) and 1304.3687 (the base lost every
    `\include{{…}}` chapter; main's 2 errors are newly reached xy-pic code); fixed since: 1704.06338 (#1193), 2010.06061
    (#1200), 2012.13078 (#1186, #1190; main-binary probe 2026-12-05); clean on main `41a19f45a27` (2026-12-05, not
    bisected): 2205.07691 (`\def` of an active Latin-1 character). Checked 2026-12-23: Three causes: an `\abstract{…}`
    that holds a `\section`; cleveref shipped under a misspelt name; a picture `\makebox` outside a picture (rows
    MAKEBOXPICOUTSIDE, MAKEBOX00TOP; papers 2411.03096, 1910.07611); 3
  - JMLR2ECOPY — [binding] a changed copy of jmlr2e.sty is not read (2105.04240 2601.06173 2608.08101); 2
  - COPYADDS — [bindings] what a paper's changed copy of a bound TeX Live file adds is never read (2504.21023
    2502.04210, Fatal; 1010.1213 2311.02695 1909.05635 astro-ph9611186): read the copy after the binding, only for
    names that both TeX Live's file and the binding lack; 3
  - CLASSLEADS — [binding] classes and macros not traced yet: PoS loaded by path (2109.02977), degruyter-journal-a
    (1010.0291), jasatex (0808.0798); 1
  - HEADNUMOWN — [class] a refused redefinition of `\section`, `\subsection` or `\subsubsection` keeps a number the PDF does not have:
    1207.2285 (11 of 32 headings). Of 145 papers that redefine them two would change (1207.2285 to the PDF's; hep-th9704032 would lose
    three it prints from an own counter); the switch is `HEADINGS_NUMBERED_AS_REDEFINED` (`state.rs`); 2
  - PARNUMOWN — [class] a `\paragraph` redefined as `\subsubsection` (2208.14129) or with an own counter has no number where the PDF prints
    that heading's or counter's; 1
  - IEEEENUM — [class] enumerate labels of IEEEtran ("1)", "a)", "i)", "A)") and Kluwer are article's: 2111.09950; 1
  - IEEETITLESEC — [class] `\titleformat*{\paragraph}` under IEEEtran gives "I-0a" for "a)" (synthetic); 1
  - ESENUM — [babel] spanish's own enumerate labels and references of the lower levels are article's (synthetic); 1
  - HYPCAPIF — [binding] `\@capstartfalse` is undefined with hypcap loaded (2611.41502: `\floatcounter` sets it globally): 1 Error, pdflatex 0; 1
  - BACKREFSETUP — [binding] `\backrefsetup{disable}` is undefined (2611.28697, cvpr.sty): 1 Error, pdflatex 0; 1
  - NEWFLOATWITHIN — [binding] newfloat's `\SetupFloatingEnvironment{listing}{within=section}` in the body changes no number (2011.14989:
    "13" for "S.1"); 1
  - JGCCEQSECTION — [binding] jgcc.cls numbers equations within sections (2.1), ours through the paper (1): 2002.11920; 1
  - WSIJGMMPRESET — [binding] ws-ijgmmp.cls:596 restarts the equations in each section and prints the number alone
    (`\@addtoreset{equation}{section}`), ours run on: 13 of 34 labels of 2008.05415; 1
  - AASTEX60FLOATS — [binding] aastex6.cls 6.0 restarts and letters its appendix figures and tables (A1), ours go on (13):
    1605.06136, 2005.03045, 1601.05101; 17 papers of the census ship it; 1
  - BIBURLWRAPPED — [binding] `url={\mbox{https://…}}` (2607.19773), `{\text{…}}` (2611.18003) and `{{\scriptsize \url{…}}}` (2512.22347) keep
    the command in the link; `doi` takes it off; 1
  - MULTIRPUT — [binding] `\multirput(0,0)(1,0){3}{x}` prints ")(1,0)3x": our no-op takes `[]{}{}{}{}` where pst-code-put.tex
    reads `[ref]{rot}(x,y)(dx,dy){n}{stuff}`; 1
  - GASTEXNAME — [package] gastex's `[name=A1,ignore]` keys are lost (`\define@cmdkeys[]{gastex}{name}`, an empty prefix), so
    `\gusepicture{A1}` is an Error and the picture stands where it is defined, not in its figure (1902.08149, 15 Errors); 1
  - PSSCALEBOX — [binding] `\psscalebox{.6}{…}` does not scale: 113.8pt where latex has 68.3pt; vaucanson-g.sty:14 makes it
    `\scalebox`, so its figures come out 1/0.6 too wide (1505.04019 Figs. 1-2). The width it should add is a space after the
    box, so a name in `\makebox[0pt]` stands at its circle's left edge (0906.2477 Fig. 1); 1
  - PSTPDFMULTIPS — [binding] with a pst-pdf pictures file, a bare `\multips` or `\nput` outside a picture shifts the page count by
    one: `\multips(0,0)(1,1){3}{\psframebox{t}}` steps it 0 times, pdflatex 1; `\nput` 1, pdflatex 0; 1
  - PGFPLOTREF — [binding] `\ref` to a pgfplots plot label prints the figure's number, TeX the line's sample (2305.05665 S4.F6);
    `refstyle=` in a legend entry logs an undefined reference (1705.07115 S1.F2); 1
  - EMULATECOLS — [binding] emulateapj.sty's first `\section` opens the `multicols` the paper closes; the binding's does not, so
    `\end{multicols}` is reported twice where it was once (astro-ph9605026, astro-ph9606098; no word changes); 1
  - CLEVLABEL — [binding] a `\label` the document redefines in `\AtBeginDocument` after cleveref is lost: our cleveref binding sets its
    own last (`cleveref_sty.rs:194`; 2402.12078, 1912.01914; lipics loads cleveref); 1
  - AMSSYMBIND — [binding] amssym.def and amssym.tex, plain TeX's AMS fonts (541 of 124,863 papers), are read raw, as in Perl: `\Bbb P` loses its
    TeX source, `\Vdash` its meaning, 1,404 Warnings. Bindings over amsfonts and amssymb were tried and taken back: `\Bbb` must be a command
    of its own, not a macro over `\mathbb` (`\def\mathbb{\Bbb}` loops, 1103.5366), amssym.tex must read amssym.def, and only the names
    amssym.def defines may change (hep-th0609179; math0509604's `{\bf Q}` became a relation sign); 2
  - LANLEQNO — [binding] equations lose their printed numbers under our lanlmac.tex binding (hep-th0602060, 1207.4878); 1
  - GERMANSTYDATE — [binding] german.sty or ngerman.sty, then `\selectlanguage{english}\today` prints the German date;
    pdflatex "23rd December 2026" (the `.sty`'s own `\dateenglish`, ngerman.sty:490); synthetic; 1
  - AUTONUMLABEL — [binding] under autonum a referenced `\[ a=b \label{x}\]` is a numbered equation (pdflatex "(1)"); ours has no number; 1
  - GADDTOTH — [binding] `\g@addto@macro` on `\th@plain`, `\th@definition`, `\th@remark` or a `\newtheoremstyle` style replaces the code (a
    closure, with a Warning): `\th@remark` loses its italic head, `\th@definition` and `\th@remark` their upright body, a declared style both
    fonts, its punctuation and head format. `define_style_command` can give `\th@<style>` a token body that calls the closure; 1
  - EMSPERIOD — [binding] ems-journal.sty:1063 tests `\thmnote` in the punctuation; the period after a note is bold in the PDF, medium in
    ours (2608.21960, 2410.21031); 1
  - HEADTAGIF — [binding] a theorem has no `<tag>` where its head format holds more than `\thmname{…}\thmnumber{…}` before `\thmnote`: one that
    goes through `\ifthenelse` (2301.01872), sets a space, `~`, brace or box around the pieces or has no `\thmnote` (1804.06840, 2106.15861,
    2601.13072, 2405.20211), thmtools' `swapnumber` and `margin`; the printed head is right; 1
  - SIAMTHMSTYLE — [binding] siamart loads ntheorem, its binding amsthm: under `\theoremstyle{definition}`, which ntheorem does not have, the
    body is upright, italic in the PDF (1612.04529; 5 of 77 census papers have the call). A borrow (`require_package_borrowed`) cures it but
    then the class's `\newtheorem{proof}` numbers the proofs, so `{proof}` must stay the binding's; 1
  - NATSCALEBOX — [binding] a natural-size vector figure states its size in em of its line (graphicx_sty.rs, #562), so inside a
    `\resizebox` or `\scalebox`, whose factor comes from TeX's box, it is drawn at the page's 16 px for TeX's 10pt (13.28 px), 1.2
    times its box: `\resizebox{4cm}{!}{\includegraphics{fig}}` 182 px for 151. Px hints there, as EMIMGPIC wants in a picture; 1
  - FLOATROWBOX — [package-bindings] two `\ffigbox` in a `floatrow`, and `\ttabbox` in a figure: floatrow's `\vbox`es are no
    boxes `begin_caption_box` knows, so the labels name the outer float, and with a `subfloatrow` the sub-figures
    count as figures 3 and 4 for 2a and 2b (1702.04225, 2007.00280, 2103.16229, 2309.16519,
    2310.15055, 1509.01572). RED `captions-floats/floatrow_boxes_own_their_captions_red`; 2
  - SUBCAPCMDS — [package-bindings] subcaption's `\subcaptionlistentry` and `\subcaptiontext` are undefined (1 Error each), and
    caption's `\captionbox` leaves its label on the outer float, as FLOATROWBOX; 1
  - SUBCAPSTAR — [package-bindings] `\caption*` in a sub-float and `\subcaption*` print at normal size, not in subcaption's
    small font; 0
  - SUBFIGCONT — [package-bindings] a `\ContinuedFloat` float with its caption first restarts subfig's letters: `\@ccflag`,
    subfig.sty:564-590; 0
  - SUPERTABLABEL — [package-bindings] a `\label` after supertabular's `\topcaption` stands before the table's element and
    names the previous table (2603.08400); 1
  - NATNMFMT — [binding] natbib's name format `\NAT@nmfmt` is not read: a paper's `\citepos` (`\def\NAT@nmfmt##1{{\NAT@up##1's}}`
    before `\NAT@citetp`) prints "Knuth (1984)" for pdflatex's "Knuth's (1984)" (2105.06268's `\citepos`; red test
    `natbib_citex_called_by_a_documents_own_command`, its A); 2
  - PROOFROWEND — [binding] proof.sty's `\infer{A}{\array{c} B \\ C\endarray}`, or a macro for such an array, is split at the inner
    array's `\\` (`proof_sty.rs` `\lx@proof@split@and` counts braces only; in TeX the inner `\halign` takes it): 8 Errors, and
    the next cause of 1911.00268's Fatal; 1
  - NATNOCITEPREAMBLE — [binding] natbib drops a `\nocite{*}` of the preamble; ours lists the whole `.bib` (2511.11952:
    164 entries for 79); 1
  - BIBOPTIONSLATE — [binding] `\biboptions{sort&compress}` after the citations is not applied: "[1, 2, 3, 4]" for
    "[1–4]" (2610.12721); 1
  - FRENCHRAW — [binding] read the real `french.ldf`, as Perl does, instead of `french_ldf.rs`'s hand-written lines. A
    trial over 70 French papers has as few Errors; missing are the captions, item labels, active guillemets and
    `\frenchsetup` (2503.17701). First `\input french3.ldf` must not count as a versioned `french.ldf`
    (`find_file_fallback`; Perl strips only `.sty`, `.cls` or a typed name, Package.pm:2191-2199). It also cures the space
    before `;:!?` missing in footnotes and `\item[a:]`, under `[french,shorthands=off]`, and in a first French text
    that is a `\foreignlanguage`; 2
  - SIXTHENSIUNITS — [binding] SIunits loaded after siunitx takes `\num`'s place: `\num{1.5(2)e3}` prints `1.5(2)e3`, unformatted; 1
  - SIXTBLRCOLUMN — [binding] a tabularray `S` column (`\UseTblrLibrary{siunitx}`) prints its numbers as plain text, neither rounded nor
    a formula; 1
  - SIXMARKERBRACKETS — [binding] a separate uncertainty with `output-exponent-marker` prints without its brackets: `1.5±0.2e3`,
    pdflatex `(1.5 ± 0.2)e3`; `\num[output-exponent-marker=E,uncertainty-mode=separate]{1.2(3)e4}` prints `1.2±0.3E4` for `(1.2 ±
    0.3)E4`, content `<cn type="float">1.2(3)E4</cn>`; 1
  - SIXMATHINNUMBER — [binding] `\SI{$10$}{\metre}` prints nothing, with Errors, on every build (MAIN1556 too); 1
  - SIXCELLREFUSED — [binding] a refused number that opens a braced `S` cell (`{\num{x}}`, `{\SI{1.2.3}{\metre}}`) prints without its
    Error: the test for `\bfseries text` cells also sees the cell's own `\num` (`version3/input.rs`, clear
    `\l__siunitx_table_before_tl` before the cell's text prints); pdflatex 1 Error; 1
  - SIXNESTEDGROUP — [binding] a group inside a number's opening group leaks its last tokens as in pdflatex: `\num{{1{,}5}e3}` prints
    a stray "5"; no paper of 1,872 opens a number so; 1
  - SIXOWNMARKERS — [binding] the brace rule of numbers knows `.`, `,` and `(` only: `\num[input-decimal-markers={:}]{1:{55}}` is one
    Error for pdflatex's 1.55; no paper sampled sets such a marker; 1
  - NEWFLOATSUB — [package-bindings] a `\DeclareFloatingEnvironment` type gets no sub-type of its own
    (subcaption.sty:238 `\ForEachCaptionType{\subcaption@DeclareType{#1}}`), so its `{subfigure}`, `\subfloat` and
    `\subcaptionbox` count in the figure and its own caption reads "Scheme 0" (pdflatex "Scheme 1");
    `\DeclareCaptionSubType{scheme}` cures it; 0
  - APACITEPRE — [binding] apacite's `\citeauthor<e.g.,>{k}` and `\citeyear<…>{k}` lose names and years (LaTeXML issue
    711); 1
  - SSEQDRAW — [binding] spectralsequences' diagrams (`{sseqpage}`, `\printpage`) are not drawn, a Warning each: the
    package's two-pass reader in expl3 is not interpreted (2306.05393 has 15, 2411.09223 2, 2206.11747 1; the package
    is rare); HARD; 3
  - SCALEBOXPIC — [binding] a pgf drawing states its size in em (`pgfsys_latexml_def.rs:71`), its `\scalebox` or
    `\resizebox` in pt, so under LaTeXML.css it is drawn 1.2 times its box, over the lines round it: 799x198 px in 673x165
    (2308.09539), 435x293 in 368x244 (2606.01861), 160x164 in 135x137 (2504.03059); 2
  - LINEPAGECOPYPKG — [binding] a package binding served for the paper's edited copy misses the page the copy sets: doublespace.sty with
    `\textwidth=17cm` after geometry (2103.10486: 38.197em stated, TeX 44.173em); 1
  - TABLEFONTCLASSES — [binding] classes that set tables smaller than ours do: mnras `\fstyle@table` `\small` (mnras.cls:1545-1550; figures
    too, :1561), aa `\@floatboxreset` `\small` for tables (aa.cls v8 :1716-1723), mdpi `\tabular` `\small` or `\tablesize` (mdpi.cls 2017
    :1380-1386), which the binding only stores; 2
  - NEURIPSLEADING — [binding] neurips declares no `\normalsize` of its style (`\@setfontsize\normalsize\@xpt\@xipt`): `\baselineskip` is
    12pt, TeX's 10.95pt; 1
  - GEOMTOPBREAK — [binding] a style's begin-document `\newgeometry` (arxiv.sty) writes a page break before the first text where the
    preamble left something that prints nothing (glossary entries, an undefined command's mark), a 2rem gap at the top; TeX's
    `\clearpage` starts no page there: 1910.07622, 2103.16981 (2 of 60 arxiv.sty papers); 1
  - QUANTUMLTXGRID — [binding] a quantumarticle paper that loads ltxgrid is one column of the text width, TeX's two (2010.09070); 1
  - ANIMATEPANELS — [binding] an `\animategraphics` in a figure claims the whole line, so animations side by side are
    stacked; TeX's box is as wide as a frame (1904.01293; 8 of 35,942 papers use it); 1
  - LSTWRITEFILE — [binding] listings' `writefile` aspect (`\lst@RequireAspects{writefile}`,
    `\lst@BeginAlsoWriteFile`, `\lst@EndWriteFile`) is not bound: siunitx's own manual, whose examples are written out
    and read back, stops at the first one (582 words); 2
  - SUBEQAUTHOR — [binding] a document's `{subequations}` rewritten with counters keeps our numbers, `1a` for its `1A` (1506.03731, 1304.5202,
    2504.20273; red file `attack_subequations_pair_of_the_author.tex`). Ours makes no markup of its own there, so it could run amsmath's
    counter macros (amsmath.sty:1312-1326) and leave `\theequation` to the document; 1
  - BAREFORMSUB — [binding] `gather`, `flalign`, `alignat`, `multline` have no lock and no `\begin{X}` of their own: a document's
    `\def\gather{…}` as a word takes the environment along. `def_macro_environment` covers them; 1
  - LISTINLIST — [binding] a document's list that runs another list of ours keeps our label: with
    `\renewenvironment{itemize}{\begin{enumerate}}{\end{enumerate}}` we print "• a" for "1. a"; a style's `\let` beside a saved copy too; 2
  - DISPLAYBYBRACKET — [binding] `\renewenvironment{equation}{\[}{\]}` prints a number that TeX does not; around a `{note}`, 2 Errors
    (no paper found in 6,000); 1
  - LETRAWEQNARRAY — [binding] a class's `\let\eqnarray` to `\halign` code of its own (ltxutil.sty:407) gives 2 Errors and a table (no
    paper runs it); 1
  - RAISEINPUT — [binding] `\raisebox` in a `\put` loses its raise (`\put(0,40){\raisebox{5pt}{\rule{20pt}{2pt}}}`: a group with a
    `y` and no transform, 5pt low); 1
  - KERNATPUT — [binding] a kern at the start of a `\put` is lost (`\put(220,40){\kern10pt\rule{10pt}{2pt}}`: the rule stands at 220); 1
  - OVERPICGRID — [binding] overpic: `{Overpic}` is undefined (1 Error) and the option `grid` draws nothing; 1
  - SUBFILELOADED — [packages] Two standalone sub-files with `subpreambles` that load the same package: the second finds it marked loaded and its commands gone with the first's group (2202.06749, Fatal; 1 of 35,942 sources has two such sub-files); pdflatex loads the union in the main preamble. Hoist the package whole, as a pgf library is (OD #65); 2
  - PROOFSUBHEAD — [amsthm] the text after a proof that holds a sub-heading joins its last paragraph ("∎With B."), a new line in
    the PDF: `\begin{proof}one\subparagraph*{Dir} last words\end{proof}`, `\noindent With B.` (2409.02833); 1
  - BYTEDANCELATIN — [babel] the bytedance_seed.cls binding always loads babel's latin, which makes `"` active: tikz-cd cannot read `"x"` (2605.00182, whose copy loads english only); 1
  - BLXENTRYSET — [binding] a biblatex entry set prints an entry of its own without its members (`\set`, `\inset` are
    no-ops, biblatex_sty.rs:3973-3982): with `skipbib=true` on the members (biber's `.bbl` since 2.18) their text is
    lost (2211.08945's Altarelli and Mele, erratum included), otherwise they stand as extra entries (2007.14701); the
    options `subentry`, `subentrycomp` give 10 Errors for undefined toggles (biblatex's examples 31, 32; 6 of 725
    papers name them); `\defbibentryset` is undefined (1 Error) and its arguments are printed; 2
  - BLXBYSECTION — [binding] undefined: `\bibbysection`, `\bibbysegment`, `\DeclareSortTranslit`, `\translit`,
    `\assignrefcontext…`, `\printdelim` (7 papers, all inside a `\renewbibmacro` we do not run), and
    `\printbiblist{shorthand}` prints no list (1 paper, 2510.17778); 2
  - BLXPATENT — [binding] a patent's `type` and `location` keys (`patent`, `countryde`) are not printed through the
    strings, "2 edition" for "2nd ed." (biblatex.def:592-640); 1 paper; 1
  - CAPOFHOST — [binding] `\captionof{figure}` opens the document's own `{figure}` (caption_sty.rs `\@captionof@`,
    Perl's wrapper), whose code runs: endfloat's in apa6 reads the rest of the document away (2512.16489; 6 of 30,000
    papers have both), a renewed `{figure}` prints its additions twice. caption.sty:389-391 only sets the type. Plan:
    `\captionof` sets the type and runs `\caption`, which already opens a float of its type where it stands in none
    (sect09.rs `open_caption_float`); the list `VERBATIM_BODY_ENVS` goes. Such a caption is also 5pt short in a
    measured box. Try the plan on real papers first (`\captionof` is in 1.8 % of papers); 3
  - ENVMATHSTUB — [binding] our stub of `envmath.sty` has no `{EqSystem*}`: 1303.4635 ends in a Fatal (3 papers ship the
    file). `mathenv.sty`, by the same author, is read raw; try that first; 1
  - QUANTUMTOCLESS — [binding] `quantumarticle.cls`:751 defines `\tocless`, our binding does not (1 Error, 9 papers); 1
  - JMLRTHM — [binding] the contributed jmlr2e binding defines `{theorem}`, `{definition}` … (`jmlr2e_sty.rs:164-172`) where
    the paper's own jmlr2e.sty has them commented out: the paper's `\newenvironment{definition}` is ignored and its
    counter never steps (403 references wrong in 2107.02579, 219 in 2105.04240). Such a name gives way when the shipped
    copy does not declare it; 1
  - COPYCOUNTERS — [class copies] a binding whose own code restates article's default still overrides the copy:
    `\numberwithin{equation}{section}` in an informs or iopart copy numbers (1), the PDF (I.1); a copy that adds a dot to
    `\thesection` beside a binding's own `\theequation` gives (1..1) (synthetic; an aastex61 copy "11" for 1.1); starred appendix equations print
    "(.4)", the PDF "(A.4)" (1312.4366, on main "(.39)"); synthetic only: `\def\theequation` local to a group of a
    ws-rv9x6 copy counts as given (`CopyProvidesRecord::given`), and a style copy's `\theequation` beats the class
    copy's later one; 2
  - COPYLISTLABELS — [class copies] a class copy's list labels stay the binding's (ruling 2026-10-21; a question): lipics
    prints "a." for our "(a)", interact "(1)", IEEE copies "1)" (62 of 1,545 papers with copies); a copy's
    `\newcommand\labelenumi` (2008.05415) and `\labelitemi` (0705.1240, 1902.11263) need a rule of their own; 2
  - FRSETUPLABELS — [babel] with French the main language `\frenchsetup{StandardLists=true}` and `{ItemLabeli=…}` are
    ignored: ours prints dashes where pdflatex prints bullets; 1
  - PAGEREGSOWN — [binding] classes that set their own page over article's (amsart, amsbook, IEEEtran, revtex4-2, acmart,
    mnras, beamer) carry article's head, foot, margins and `\textheight` (IEEEtran 550pt, TeX 696pt; IEEEconf's head and
    foot, 0 in TeX). `\resizebox` states no share of a length marked as not TeX's, `\includegraphics[height=…\textheight]`
    does (2607.23633 F1 0.749, TeX 0.842; 2601.16039 F12); `\marginparwidth` is article's 65pt, unmarked (IEEEtran 20,
    revtex4-2 30, mnras 48; the AMS classes' 90 is right); `a4`/`a4wide` under revtex4-2 or mnras, where TeX errs on
    `\@ptsize`, set 203pt for the class's 246; extproc at 14pt has a `\textheight` of 458pt (TeX 643); 2
  - HYLATEHOOK — `\Hy@AtBeginDocument{…}` after `\begin{document}` is silent where pdflatex errs once
    (`Undefined control sequence \Hy@AtBeginDocumentHook`); weight S; 1
  - IOSCOLOR — `Can't find color named '['`: 45 Errors in 2309.17333 once its class loads; not root-caused; weight S; 1
  - MODERNCVHEADER — #1683: moderncv's header markup (the decision on its classes is open); 2
  - SIUV2N1 — a product or quotient as an item of a list or range (`\SIlist{64 x 64;32 x 32}{\metre}`,
    `\numlist{1/9;1/8;1/7}`) is still siunitx's Error; version 2 prints `64 × 64 m and 32 × 32 m`. Dropping `!
    \l_lxs_item_bool` in `\lxs_if_split:n` (`version3/input.rs`) alone gives 10 Errors: the compound path
    (`version3/compounds.rs`) expects one parsed number for an item. Repro `siunitx_v3_refused_items_of_a_list.tex` pins
    today's Errors; 1
  - SIUV2T1E — a letter of a word read as a number in an `S` header after a command (`Computation \ time`): version 2
    reads the cell as text, we keep siunitx's Error; `\lxs_refused:N` passes only a cell whose first token is a command.
    Version 2 errs on `Method`, `Tame`, `ab cde` and `km\,se` and not on `ab\ time`, `\bfseries Method`; its rule was not
    derived. Repro `siunitx_v3_ignored_tokens_are_no_number.tex` (2 Errors, version 2 has 1); 3
  - SIUV2P3 — a number with a power of ten states no value on its product: `\num{2e30}` is `text="2E30"` in Perl (`XMApp
    meaning="2E30"`, siunitx.sty.ltxml:611), `2 * power@(10, 30)` in ours; version 2 prints `2 × 10³⁰`. `[meaning=…]` on
    the `\lx@apply` of `\lxs_infix:nnnn`'s content (`version3/duals.rs`) changes the formula's `text` to `2E30` but the
    attribute is not on the `XMApp` of the final XML: the dual's content application is replaced when the dual is
    resolved. With a marker and an uncertainty the number's content is a float that is not one:
    `\num[output-exponent-marker=E]{-2.5(3)e-7}` has `<cn type="float">-2.5(3)E-7</cn>` (Perl: `times(uncertain(-2.5,
    0.3), power(10, -7))`); 3
  - SIUFOOTREF — `\footref` in an `S` cell: 2 Errors under version 2 and 3 alike (`version2.rs` `read_si_cell` reads the
    cell with expansion); minimal input `\begin{tabular}{S} 9.6(1)\footref{a} \\ \end{tabular}`; version 2 in pdflatex
    prints `9.6(1)??` (the reference unresolved on the first run) with no error; 1
  - SIUMDWTAB — `mdwtab` loaded with siunitx: an `S` column gives "Missing argument Until:\siunitx_cell_end:"; minimal
    input `\usepackage{mdwtab,siunitx}` with `\begin{tabular}{l S S}`; pdflatex is clean; 1
  - SIUN3 — `\SI{1\dots 2}{meV}`: version 2 prints `1 . . . 2 meV` with no error, we err. `\SIlist{1;\pi}{\metre}` prints
    `1 m and π m`; with `\protect\pi` version 2 itself errs ("Invalid token '\protect'") and prints `1 m and`; 1
  - SIUFRACTION — the option `fraction=nice` is "key unknown". It is version 1's: version 2 raises "Version 1 option
    'fraction' detected" and prints the unit (`\si[per-mode=fraction,fraction=nice]{\metre\per\second}` a fraction m/s);
    under `version-1-compatibility` no error; 1
  - SIUPISYMBOL — `\num{\pi}`, `\num{1.\pi e+3}`: the symbol carries no `meaning`, the exponent after a symbol is not read
    (P5); 1
  - SIUV2PERMID — `\si{\metre\per\milli\squared\second}`: version 2 prints `m ms⁻²`; version 3 in pdflatex (no error) and
    ours read `power@(meter, 2) * power@(millisecond, - 1)`, silently: no refusal of siunitx's to hook. At position 0 the
    same power moves (`\milli\squared\metre` is mm²); 1
  - SIUV2SCRIPTSYM — `^\circ` in a literal unit reads `compose`, `_\odot` reads `direct-product` (`\SI{258}{^\circ{}}` is
    `258 * ^compose`, `\si{M_\odot}` `M _ direct-product`): the kernel's meanings of the two symbols; version 2 prints
    `258 ◦`, `M⊙`; 1
  - SIUNAMES — the names `uncertain` (bracket form `1.23(4)` and ± form, both reaching Content MathML as `<csymbol
    cd="latexml">`) and `arcdegree` (`\ang` only; `\unit{\degree}` stays `degree`) follow Perl's binding
    (siunitx.sty.ltxml:538, 548, 137) and wait for the owner's word: the kernel's `\pm` is `plus-or-minus` and
    `aas_support.sty.ltxml:520-522` names an astronomer's angle `degree`; 3
  - SIUINNERMEANING — the inner token of a prefixed `\celsius`, `\percent`, `\degree`, `\angstrom`, `\arcminute` or
    `\arcsecond` keeps a `meaning` (Perl: a name only); harmless under the outer `XMApp meaning=… class=ltx_unit`. One
    mechanism for the six tokens, in the `\lx@unit` construct, keyed on the outer `XMApp` carrying a meaning, not on a
    name; 1
  - SIUV2PORTLAG — our version-2 reader lags Perl's head: `uncertain` 54 times and a value `meaning` 43 times in Perl's
    `si.xml`, 0 in ours; `output-exponent-marker` is ignored under `[=v2]`; 3
  - SIUMARKNEG — `\num[output-exponent-marker=E,bracket-negative-numbers]{-2e5}`: pdflatex prints `(2E5)`, ours `(2)E5`;
    so before this batch; 1
  - SIUMARKITALIC — the marker token is `font="italic"` (`<mi>E</mi>`, italic in MathML Core), as Perl's; siunitx sets
    numbers upright. Suspected, not confirmed by a `pdffonts` or `\showbox` run; 1
  - SIUDUPSILENT — a repeated power, qualifier, special or `\per` is overwritten with no line in the conversion log at
    default verbosity (the `\msg_info` of `version3/input.rs`), as version 2 gave none; 1
  - SIUMARKAPI — an expl3 caller's `\siunitx_number_output:NN` (a number in pieces around a marker token) with
    `output-exponent-marker=E` prints the marker through siunitx's own code (siunitx.sty:2754) with no enclosing dual:
    `times(2, power(E, 5))` whose `E` is `<csymbol cd="latexml">10</csymbol>`, where a `<cn>` belongs. A dual of its own
    would be merged into the ink (compactXMDual). No document command of siunitx gives it: `\num`, `\qty`, `\complexnum`,
    ranges, products, lists, `\ang` and S cells have none; 3
  - BRAKETOPTBAR — `\Set{\hyperref[a|b]{x} | x>0}` is cut at the bar of the optional argument (0 errors, the set read wrongly;
    pdflatex 0 `!`): the scan knows `\tikz`'s options only, a rule by the command's own parameters is not written; 1
  - COLORBOXUSEBOX — `\colorbox{yellow}{\usebox{\bx}}` has no `backgroundcolor` (`\colorbox{yellow}{plain}` has): the
    box of a renewed `{verbatim}` (cise-like.sty, 1010.4891, 1102.1523) is not yellow; pdflatex colours both. Old,
    silent; candidate, light; 1
  - EMPHEQENVTEXATTR — an environment split over empheq's `left=`/`right=` leaves `\begin{aligned} \end{aligned}` in
    the first cell's `tex=` (the half ended in its own box), and the cell's `A=\left\{\right.` stays unparsed, as
    EMPHEQLBRW's empty fence; light; 1
  - EMPHEQDISPLAYHEIGHT — `\EmphEqdisplayheight` and `\EmphEqdisplaydepth` (empheq manual, "Scaling material
    yourself": `left={\parbox[c][\EmphEqdisplayheight+\EmphEqdisplaydepth][t]{2.5cm}{…}}`) are undefined: 2 Errors
    where pdflatex has none; old; light; 1
  - EMPHEQWRAPENV — empheq `left={S=\begin{sys}}` where the document's `{sys}` itself opens `\left\{\begin{aligned}`: 18
    Errors (the binding ends `{aligned}` and the `\left`, then `\end{sys}` ends them again), pdflatex 0; wanted: end
    only what `left=` itself began. Debt repro `package-bindings/empheq_left_opens_a_documents_environment_DEBT`;
    synthetic; 3
  - EMPHEQHALFCELLS — `left={R\left\{\begin{aligned} u&}, right={ \\ v& \end{aligned}\right.}` (a cell split over
    the two halves): 1 Error (stray `&`), pdflatex 0; text kept; synthetic, light; 1
  - DOCMUTEFIRSTSUBFILES — [binding] `\usepackage{docmute,subfiles}` (docmute first), then `\input` of a file with its
    own `\documentclass`: no `env/document/*` hook runs for it; the subfiles binding takes `\documentclass` at
    load (`subfiles_sty.rs`) where subfiles.sty takes it only inside `\subfile`'s group (:126-131); 1
  - SUBFILEORDER — [binding] a sub-file that `\input`s a standalone file prints the inner file's end hooks before the
    text after it, pdflatex after (the inner `\end{document}` uses up subfiles' renewed `\end`); 1
  - XYSETUPAMSTEX — [binding] our AMS-TeX defines `\AtEndDocument`, so xy's own `\xysetup@@` deferrals are never
    flushed in an AMS-TeX document; `RC_XYDRIVER`; 1
  - WILEYUNITS — [binding] `\DeclareSIUnit` called in a stand-in's copy adds to siunitx's own store
    (`\l_siunitx_unit_symbolic_seq`); `note_copy_provides_assignment` (`state.rs`) takes that for a redefinition
    of a name of ours and puts the old value back: 1 Error (2606.11947). An expl3 variable (`\l_…`, `\g_…`) holds
    a package's data and is not owned; `NEXT_SMALLFIX11`; 1
  - COPYNUMBERWITHIN — [binding] `\numberwithin{equation}{section}` in a class copy is ignored where the binding loads
    article ((1) for TeX's (1.1)): the counter branch asks `stand_in_meanings`, which holds the base class's names
    too; ask `binding_owns(token)` there and in `copy_provides_keeps_counter`; only author-edited copies;
    `NEXT_SMALLFIX11`; 1
  - PSCUSTOMPATH — [binding] `\pscustom`'s path commands (`\newpath`, `\moveto`, `\lineto`, `\curveto`, `\closepath`
    and the `r` forms) draw nothing; they should make ONE `ltx:path`; 3 real users seen; `PLAN_PICTUREPAR`; 3
  - BLXLISTITEMTAIL — [binding] a biblatex list item other than the last ending in an argument macro eats the "a" of
    the joining "and": "Alpha Pressnd Beta House", silent (file `s21`); `PLAN_BLXFIELDTAIL`; 1
  - BLXUSERFORMATS — [binding] `\DeclareFieldFormat`, `\AtEveryBibitem`, `\clearfield`, `\DeclareNameFormat` and
    drivers of a document are not applied by the biblatex binding; `PLAN_BLXFIELDTAIL`; 3
  - LSTESCAPEPCTVERB — [binding] `(*@\verb|x_y%|@*)` in a listing merges two lines and prints the delimiters, 0
    Errors: `escapes.rs` `escape_close` treats every `%` as a comment; a regression since #1496; with LSTESCAPE
    if it is one condition; `PLAN_LSTESCAPE`; 1
  - LSTESCAPEBEGINENV — [binding] `escapebegin=\begin{itshape}, escapeend=\end{itshape}`: 6 Errors where pdflatex is
    clean (5 on 0.8.0); `PLAN_LSTESCAPE`; 1
  - AMSREFSINVERTED — [binding] amsrefs `inverted={yes}` on a name is not honoured (needs `make_bibliography.rs`);
    only if CASCADE2 leaves it; `PLAN_CASCADE2`; 1
  - ARYDSHLNFIRSTLAST — [binding] arydshln's `\firsthdashline` and `\lasthdashline` are undefined in our binding;
    `PLAN_CELLHEADPEEK`; 1
  - AASDATASETCATALOG — the older classes' `\dataset[id]{name}` (`aas_support_sty.rs`, beside `\objectname`) still
    prints "name (catalog id)" and digests the id; aastex701's own `\dataset` (a link) is right. Same treatment as
    AASOBJECTCATALOG wanted; 1
  - BUSSPROOFS — [binding] `bussproofs.sty` is read raw: premises, rule and conclusion stand beside each other instead
    of over each other when their widths differ, `\doubleLine` is two half lines in a row (2205.00680 App. A.6; 37
    of 30,000 papers). `\AxiomC` … `\QuinaryInfC` build the tree `proof_sty.rs`' `\infer` makes; red file
    `red_tests/BUSSPROOFS/package-bindings/derivations_of_bussproofs.tex`; 3
  - VERBATIMSIZE — [binding] a size set in a redefined `\@verbatim` is ignored; `{alltt}` reached as `\alltt …
    \endalltt` has no typewriter font; verbatim.sty's own `\verbatim@processline` prints an extra numbered line;
    `\verbatiminput` drops a leading blank line; 1
  - ADJUSTTPT — [binding] `adjustbox` with `width=` does not scale a `threeparttable` (2108.04016), unless HSSBOX
    cures it; 1
  - TLYBINDINGREQUIRE — [binding] a binding's `RequirePackage` that the package gained after the paper's year: the
    pdfpages binding loads etoolbox since #1519 (as pdfpages.sty of TeX Live 2025), so a paper's own
    `\newcommand{\undef}` is refused and etoolbox's `\undef` runs in an `align` cell (1709.02346, 1709.00744);
    TeX Live 2025 fails too; a facet of TLY; `RC_ALIGN1709`; 1
  - PUENCERA — [binding] a document's `\i`, `\H`, `\ae`… defined before `\usepackage{hyperref}` survives, where hyperref's
    puenc.def redeclares it as a PU text command (`\def\i2{\frac{i}{2}}` then `Luc\'\i a`: ours "Luc\́frac{i}{2}a", pdflatex
    "Lucía"); Perl the same. Era-dependent: hyperref loads puenc.def only under `unicode=true` from 6.80f (2010-02-21,
    ChangeLog.txt:1092) until 2021-02-04 (:390, unicode true by default), so the redeclaration is right only for 2021+
    hyperref or an explicit `unicode` / `pdfencoding=unicode|auto`. DG 2026-12-20: gate on the paper's era
    (`state::source_date_epoch`, cf. util/msc.rs): 2021+ or an explicit option applies it, an unknown date keeps the
    document's definition; v0.8.2 if the gate does not fit v0.8.1. Witnesses 1709.02761 (2017,
    `\renewcommand{\H}{\ensuremath{\mathrm{H}}}` before hyperref: an ungated fix gains 2 Errors), 2102.02847 (Feb 2021, era
    ambiguous; 1 Error). Code (ungated) on branch `parked/REGTAILST-M2`; 3

## 11. Figures, graphics and pictures

Floats and captions, sub-figures, the figure model (panel and column shares), `\includegraphics`, picture/pgf/TikZ/xy/PSTricks drawings.

  - QA32 — Semantic SVG drawings: tikz-cd and xymatrix nodes and connectors labelled; 5
  - QA37 — Side-by-side figures (C1): BM's sibling figures vs ruling 57g (DG: deferred, "requires care"); 3
  - CAPJ — caption justification (#834, issue 787, OD #1024): sub-captions (`captions-floats/subcaption_justification_and_skip_red`); `centerlast`/`centerfirst`; a justification through a user macro or raw glue — read the digested body, not its spelling (`caption_justification_through_a_macro_red`, `caption_justification_by_glue_red`); a short multi-line caption under singlelinecheck (`caption_singlelinecheck_short_multiline_red`); 3
  - MUTOOLPCT — a `%` anywhere in the destination path is read by mutool's `-o` as its pattern (`pct%20draft` → `%20d`): every vector SVG, page 1 too, silently falls to pdftocairo (pre-existing; revMUTOOLFIX); fix: run mutool with `current_dir` = the private temp dir, `-o page%d.svg`, an absolute `source` — post-cutoff; 1
  - YTABNODE — a Young diagram set in a pgf node renders as the running-text diagram, boxes 21.86×25.32 against
    pdflatex's 15.53×15.6, so 2509.03390 Figs. 1–2 and 1909.01257 Fig. 1.2 overlap their labels (content kept; OD
    #1167); owned by the ytableau binding batch; 2
  - YTABMATRIX — (RAWDEFR root cause, 2026-11-23) ytableau's `\ydiagram` inside a pgf matrix cell (`tikzcd`, `\matrix[matrix of math nodes]`) closes `svg:g` while the `\vtop` capture block is still open (ytableau.sty:190-206 `\vtop{\iffalse}\fi` … `\iffalse{\fi}` around an inner `\halign`): `\begin{tikzcd} \ydiagram{1} & B \end{tikzcd}` gives 2 Errors on rc2, pdflatex clean; a plain node, a tabular cell, `\vcenter` are clean. Witness 1502.07025 (123 × `svg:g isn't allowed in <ltx:equation>`). Start from `pgfsys_latexml_def.rs`'s matrix cell build; Reach (census 2026-11-24): 12/30k ≈ 1116 papers; 3
  - GFXTRIM-RESIDUAL — after GFXTRIM (OD #337): `.postscript` still has no type properties (`graphics.rs` ~:374, and the
    density reader's own extension list ~:2182, while ~:430 accepts it), so it is cropped at 72 dpi and a byte-identical
    `.eps` in the same document inherits that output file (review probe `scratch_revGFXTRIM/`; one shared `drawn` predicate
    for both lists); pdftocairo is called without `-cropbox` (~:2332, and the SVG path ~:1841), so where mutool is missing a
    PDF whose CropBox differs from its MediaBox renders the MediaBox and every crop is offset (MediaBox `[0 0 216 108]`,
    CropBox `[108 0 216 108]`); `holds_output` (~:1580) still recomputes the density for the cache key; found by
    RENDERCMP: `trim` WITHOUT `clip` on a drawn source (1906.03291 S4.F6: HTML 5.23 vs the PDF's 4.41, the image cut to
    the TeX box, dropping the panels' bottom frame lines) and `width`+`totalheight` figures (2311.07621: three at 0.67 in
    the HTML vs 0.98 in the PDF, 0.94 natural); 2
  - SUBTYPEAS — subcaption treats a sub-float as `sub\@captype` and caption's hook steps `\@captype` (subcaption.sty:97-106,
    caption.sty:642): a `{subtable}` in a figure or a `{subfigure}` in a table is the OUTER float's sub-float. Ours steps or labels
    from the inner type's counter: a wrong sub-label, the wrong counter, subcaption's Warning missing (2310.08672's appendix figures
    still 8→10 after FIGNUM); a sub-table in a sub-figure after a table with sub-tables joins that table's ids ("(c)"). REDs
    `captions-floats/subtable_in_a_figure_is_a_subfigure_red`, `…/subtable_in_a_subfigure_after_a_table_with_subtables_red`; 0 of
    2,313 subcaption papers carry the nested shape; 1
  - MISSINGGRAPHIC — (D4 UNITS review) `\includegraphics{nosuch}`: pdflatex errs "File `nosuch' not found" (graphics.sty:238-241);
    we raise no Error, only post's `Warning:expected:source No graphic source found; skipping`. Perl not checked. A census
    of arXiv papers with a missing graphic decides the reach, and a ruling the status impact (each such paper would turn
    from warning to error); 3
  - EPSGZ — (D4 UNITS) a gzipped PostScript graphic (`.eps.gz`, dvips.def's stock rule and one of its
    `\Gin@extensions`, dvips.def:202-210; pdftex.def has none, so pdflatex needs a user rule and shell escape) is not
    converted: ImageMagick hands the gzip bytes to Ghostscript, which fails, so the figure is lost,
    counted by `Error:imageprocessing:failed_to_convert` and an `ltx_missing_image` (before and after D4 UNITS; probe
    `\includegraphics{f.eps.gz}` with `f.eps.bb`). Fix: decompress before the content sniff (the head is then
    PostScript) and size from the rule's `.bb`; census of old papers first; 3
  - RESIZEBOXLINE — (D4 2a review) `\resizebox{\linewidth}{!}{…}` around a graphic or a TikZ picture states no
    `panelline` (counted as inexact) where TeX's line is 1: the scaled box's width is the line by construction; 1
  - CAPTIONOFGRID — (D4 2a review, pre-existing) a `\captionof{figure}` figure gets no grid markup at all, so FIGURE_MODEL's
    later batches cannot size its panels (perfect-kernel int74); 3
  - CREFTWOCAP — two captions of different types in one minipage (`\caption` then `\captionof{table}`) make one panel
    own both `ltx:tags`: `\cref{fa}` to the figure prints "tab. 1" (pdflatex "fig. 1"), and two figure captions there
    print one number for both labels; the panel split, `tie_held_tags` and the post's name pick must change together.
    Probes `scratch_revDELTA1205/A/a9c_clean.tex`, `a5_two_captions.tex`; base the same; 1
  - SUBCAPLIST395 — subcaption's caption makes a `<toccaption>` copy TeX never writes (subcaption.sty:220 `list=0`),
    and the copy's last macro meets its `}`: `\usepackage{subcaption}\def\foo#1{[#1|]}`, `\caption{sub \foo}` in a
    `subfigure` gives 2 Errors where pdflatex has 0 and drops the copy's macro output; `\subcaptionbox{Boxed \foo}`
    gives 4 against pdflatex's 2. Fix: honour caption's `list=` (no list copy, or a stand-in copy); 2
  - SAVEBOXPAR — [picture] PERL-ORIGIN: blank lines in a picture's `\savebox{\b}(w,h)[bl]{…}` split its content into
    `ltx:p`s, where TeX ignores `\par` in restricted horizontal mode (tex.web §1094, §1096 `end_graf`): Perl's `\hbox`
    in a vertical capture opens an `ltx:p` (TeX_Box.pool.ltxml:342-353) and its `\par` closes it whatever the mode
    (TeX_Paragraph.pool.ltxml:103-113), and Perl drops the content silently. Each `\put` there becomes a zero-size
    picture of its own. 0811.0075 Diagram 3 (two eepic `\line` vectors sat in the sloped box's sized picture until
    EEPICTPIC made them kernel lines, so base ≠ head there), 2306.05032. Minimal: `\begin{picture}(100,100)
    \newsavebox{\zb}\savebox{\zb}(100,100)[bl]{` blank line `\put(0,0){\line(1,1){40}}` blank line
    `}\put(0,0){\usebox{\zb}}\end{picture}` (pdflatex 0 `!`). Fix: an `lx@hbox@list` frame value beside
    `lx@vbox@list`, set for restricted horizontal mode in `predigest_box_contents_in_mode`, and `\lx@normal@par` a
    no-op inside it, keeping the `\par` reversion; about 1-2 of 500 savebox/sbox users; 2
  - PICVBOXLRBOX — [engine+post] a paragraph in a picture's `\vbox` holding a box of its own (`\mbox`, `\makebox`,
    `\fbox`, `\raisebox`, `\hbox`, `\textsuperscript`, `\footnotemark`) keeps the whole paragraph `nowrap` on one line;
    pdflatex sets `\vbox{\hsize=60pt Words \mbox{mbox} that should break}` in 2 lines (3 with `\textbf{… \hbox{hb} …}`);
    the same as base. Fix: record the paragraph's width and put `nowrap` on the small box's own span (siblings:
    `\parbox`/minipage in the line, `\colorbox`); REV_PICSVG_r3 probes `rhm.tex`, `misc.tex`; 0
  - FOC1 — FOC1: 0-wide foreignObject (\rlap in a node) browser render check; CSS nowrap if text breaks (DTL1a Q7); 1
  - GFXCROPLEVER — (DG 2026-11-26: GFXTRIM's crop cost accepted, "lever later") render only the `trim`/`viewport` region
    of a drawn source (mutool's / pdftocairo's own clip box at the same density) instead of rendering the whole page and
    cropping it in ImageMagick; reclaims the +7.85 % GFXTRIM added on 2011.13011 (the crop-heavy witness); output
    byte-identical to GFXTRIM's is the bar; 2
  - OVERPICRASTER — [post/css] an overpic image that is a raster (PNG/JPEG) shows at its render's own pixel size under
    ar5iv.css's `width:auto;height:auto`, not at the picture's: 2405.00666 Figure 10's panels 113x85 px in 81x61 px
    pictures, so neighbouring panels overlap. The general raster row: repro
    `graphics-post/raster_render_keeps_its_density_size_red.tex` (RED, post-merge); 1
  - PGFPLINTERP — [picture] pgfplots `shader=interp` surfaces (24 of 1,381 sampled pgfplots papers); HARD; 2
  - PICTEXDRAW — [picture] PiCTeX drawings (25 papers); HARD; 2
  - XYTURN — [pictures] LOW: an arrow that turns, ``\ar `u[r] `[r] [r]``, is a slanted line with detached arcs; pdflatex and
    Perl draw it round. 7 of 186 papers with curved arrows (1009.1125); 2
  - XYCURVEMACRO — [pictures] LOW: `\curve{…}` draws nothing (xy_sty.rs:126 swallows its argument), Perl draws it
    (cs0605128); with it, a curved `\ar@2{->}` or `\ar@3{->}` is one line, in Perl too; 2
  - RAWXFLOAT — [floats] LOW: a box a document puts on `\@currlist` itself (its own `\@next\@currbox\@freelist` …
    `\@cons`) loses its text with one Error, "Float(s) lost", and `\@xfloat{figure}[t]` … `\end@float` loses it with
    another; pdflatex prints both, in the output routine `\penalty-10003` calls; no paper known; repro
    `captions-floats/document_built_float_is_an_error`; 1
  - FTYPEFIG — [floats] LOW: `\ftype@figure` and `\ftype@table` (article.cls 1 and 2) are undefined under our article, so a
    raw `\@xfloat{figure}` warns "Missing number"; no paper known; 1
  - COLREVTEXGRID — [figure model] REVTeX's `\maketitle` and `\end{widetext}` turn a one-column region back to two columns
    (revtex4-1.cls:2644, :7435); here the page stays in one, so `\linewidth` and `panelline` follow it and the column is
    only withheld (`note_twocolumn_grid`; 1307.5202, 2103.12765). Turn the registers as TeX does; 3
  - COLEAPJGRID — [figure model] emulateapj's first `\section` (it runs `\maketitle`), `{thebibliography}` and
    `{references}` turn the grid (emulateapj.cls:658, :803-829): after a `\widetext` or `\onecolumngrid` before one, a
    float states 51.312 where TeX has 24.527; its one-column `\appendix` and the end of `{references}` are withheld
    only; 0
  - COLBOXGRID — [figure model] a grid turn in a box: `{widetext}` in a float clears the mark of a page not tracked
    (`note_twocolumn_grid`; emulateapj's floats after `\appendix` then state 24.527 for 51.312), `{minipage}` is no box
    here (`INNER_BOX`) while `{list}` is, the reverse of TeX's `\ifinner`, and `\onecolumngrid … \twocolumngrid` in one
    float withholds the later ones; no paper in 4,400; 0
  - COLWIDTHRESET — [figure model] `\usepackage[margin=1in]{geometry}` then `\setlength\textwidth{345pt}`, the class's own
    width to the point, states geometry's 46.976 for 34.5; `[12pt,3p]{elsarticle}` with 390pt alike. The register does
    not show it was set again; 0
  - COLREVTEXONECOLUMN — [figure model] REVTeX undefines `\onecolumn` and `\twocolumn` (revtex4-1.cls:4428): pdflatex
    errs, here no error and a column of 51; 0
  - COLREVTEXPAGE — [figure model] other REVTeX pages with a wrong column: `[revtex4]{emulateapj}` before `\maketitle`,
    `[onecolumn,twocolumn]{revtex4}`, a style read by a `\string~` path (2405.18926); 1
  - COLSTARLINE — [figure model] `panelline` (on main too) of a `figure*` in revtex4 before `\maketitle` or right after a
    REVTeX grid turn is 2.073 for TeX's 1, under `[lengthcheck,preprint]` 1 for 2.044, near a `{turnpage}` too; 0
  - SVGCOLLAPSE — [picture] `collapse_svg_group` step 3 (`tex_box.rs:716-736`) moves every hoisted group again at each
    level: half of 2605.19500's time (Rust-only), ~4 s in 2102.07648, ~3 s in 2604.02939, under 1 s elsewhere in the 300
    slowest TikZ papers. Design: batch the hoisted run in `\lxSVG@closescope` (`pgfsys_latexml_def.rs:1623`), ~100 lines,
    the tree unchanged; deferring to the outermost close is a dead end. Easy second one: `\lxSVG@drawpath@unclipped` looks
    up the inherited stroke and fill at every path (:886-900); 3
  - PDFODDFILES — [graphics] three synthetic PDFs measured wrongly: an empty first `/Kids`, an attachment dictionary over
    1,024 bytes, an encrypted page tree; none in 6,662 PDFs; 1
  - OVALTHICK — [picture] an `\oval`'s corners stay thin after `\linethickness`; an unknown pict2e option means `original`;
    eepic loads although bxeepic set its `\ver@`; synthetic; 1
  - XYPATHDIGITS — [picture] xy path numbers carry 15 decimals where Perl rounds to 2; changes every xy page; 1
  - XYMATRIXINOBJ — [pictures] an `\xymatrix` or `\xygraph` in an `\xy` object, without an `\xy` of its own, has its entries
    side by side and its arrows elsewhere: `\xy (0,0)*{\xymatrix{p\ar[r]&q}};(40,0)*{r}\endxy`; synthetic; 2
  - XYBARETEXT — [pictures] text an `\xy` holds without a drop gets a `foreignObject` of no size and hangs 9-13px low:
    `a\xy\relax w\endxy b`; `\fontdimen22\textfont2` is 2.5pt at every size (TeX 3.0pt at 12pt), Perl alike; synthetic; 1
  - XYLTXPICTURE — [pictures] a LaTeX `picture` in an `\xy` object loses its lines in HTML and runs its texts together (the XML
    keeps `ltx:line`): `\xy (0,0)*{\begin{picture}(100,50)\put(0,20){w}\put(50,20){x}\put(0,0){\line(1,0){100}}\end{picture}};(40,0)*{r}\endxy`; synthetic; 2
  - XYSHAPEMOD — [pictures] `*[@!30]{BCD}` turns 90 degrees, not 30, and `*[red]{A}` after
    `\newxycolor{red}{1 0 0 rgb}` is black, with an Error; synthetic; 2
  - FOLDSPACE — [figure model] a line break after `\resizebox{\textwidth}{!}{` is a space beside the drawing: the box states its share, its content none (2605.16860, 2601.18925, 2203.16889); 2
  - PICTEXTWIDTH — [figure model] a TikZ picture whose nodes hold text states no share at its natural size or in a `\scalebox`: our text widths are not TeX's (`\sqrt` 8pt narrow); 2008.12632, 2504.19663; 2
  - FONTMETRICS — [figure model] em, ex and spaces in Times and other non-CM families are CM's: no share is stated (2202.03884 S3.F2), nor by a drawing beside a space in a `\scalebox` (2110.05313 S4.F1, exact at 0.9); `\includegraphics[width=30ex]` or a `{minipage}{30ex}` still states 0.374 for 0.391, and boxes are sized by it; 5
  - TEXTHEIGHT — [figure model] `\textheight` is 550pt under every class, paper and size: no share of it is stated but in the standard classes at 10pt on letter paper; 3
  - TEXTWIDTHFONT — [figure model] a length from a font whose metrics are not ours counts as exact after `\edef\w{\the\z}`, `\pgfmathsetlength`, `\pgfmathsetlengthmacro` or `\pgfmathsetmacro` (0.376 for 0.3925), and in a font named by `\font\x=ptmr8t` or `\DeclareFixedFont` (`\resizebox{30ex}`: 0.374 for 0.3914); so do a formula's width (`\settowidth` of a `\sqrt`: 0.273 for 0.297), the `\wd` of a table (0.163 for 0.151), a `\shortstack` (0.148 for 0.134), a drawing with words or `[x=1ex]` (0.147 for 0.136) and a box or glue of `30ex` (0.374 for 0.391) in Times, and `\parindent` in a float (15pt, TeX's 0); a `{@{}l@{}}` table measures too wide in every font (0.145 for 0.128); 3
  - FOLDROTATED — [figure model] a scaled box inside a `\rotatebox` is not asked by all-or-none: its neighbour folds (166 px) beside its unscaled 289 px at 1400 px under ar5iv.css; 2
  - FLOATTWONUM — [captions] two `\caption`s in one float keep one number (KNOWN_PERL_ERRORS #396; 2004.14180; 12 of 1,003 papers have the
    shape); each caption needs a panel of its own with its content; HARD; 5
  - FEYNPICT — [pictures] feynmf's and feynmp's `{fmfgraph}` prints a note "(Feynman diagram, WxH)"; 10 of 76 papers ship the drawn file,
    the others need MetaPost at conversion time (0807.1434, 1003.5820); about 65 of 30,000 papers; HARD; 5
  - XYCIRCLEOBJ — [pictures] an object as `\xycircle`'s line is one dotted circle; TeX sets copies of it around the circle
    (xycurve.tex:2522-2562): `\xy (0,0)*\xycircle<20pt>{++\dir{<}}\endxy`, `{\dir{-}}`; Perl alike, synthetic; 1
  - PAGECOPIES2 — [figure model] a paper's own copy of another class states its page by the same one line in the binding
    (`take_page_of_copy`): 354 of 365 measured papers right (epl2, siamltex, ws-*, jfm, lipics). It would be wrong for sn-jnl, PoS, JHEP,
    JHEP3, agutexSI2019 and WileyASNA, whose copies choose their size or columns by what our base class has set already (`\@ptsize`);
    those that say `\LoadClass[twocolumn]` may be right by now (`copy_loads_class`): measure again; 2
  - NODETWOPICS — [tikz] two pictures side by side in one node are drawn over each other (both at x = 0), and `A\Pic B` in
    a node breaks its line; 2
  - GFXVALIGN — [graphics] `\includegraphics[valign=c]` (adjustbox's `export`) is ignored: the image stands 23px too high (2407.11130,
    2502.09132); 1
  - YTABCENTER — [picture] ytableau with `centertableaux` draws cells at wrong places by negative kerns (55 papers load ytableau); 1
  - UNCLIPPEDWINDOW — [figures] `bb`, `viewport` or `trim` without `clip`: TeX prints the whole drawing at the window's scale, over the
    text around it; ours, as Perl, keeps the whole drawing in the window's box (wrong scale) for `bb`, and cuts for `trim` and
    `viewport` (`graphics-post/unclipped_trim_keeps_the_picture`). 69 of the 427 figures found wrong, in 23 of 178 papers:
    hep-th0310124 (a corner of a page, blank), hep-th0611027, 1012.1145, 1208.5133, 1301.6898, hep-ph9801378, astro-ph0601014; 3
  - BBONRASTER — [figures] `bb=` with `clip` on a PNG or JPEG is not cut (cond-mat0607230: six figures, whole today); 1
  - GINCLIP — [figures] `\setkeys{Gin}{clip}` before `\includegraphics[bb=…]` is not seen (TeX's box 100x50, ours the whole file);
    `\adjincludegraphics[bb=…,clip]` shows the whole file too (that one not run in TeX); 1
  - IMGPAGESIZE — [graphics] an image with `page=2` is measured from page 1 of its file (16 of 10,574 papers with
    `page=` name a page of another size); 2
  - SHORTSTACKPITCH — [picture] a `\shortstack` in a TikZ node has TeX's size but the page's line pitch, so its lines overprint the
    object above it (2511.21509 Fig. 1: gear icons over "Test", "Model"); belongs to TIKZNODETEXT part 2; 1
  - NODEMEASURE — [picture] text measured otherwise than TeX's: `\fontfamily{ptm}` too wide (111.6pt, TeX 95.4: a false line in
    2609.33213 Fig. 1), `\\[3pt]` in a `text width=` node not counted (15.67, TeX 17.17), `neurips_2025` keeps article's strut
    (2411.09238: +19pt per table); browser text wraps where TeX's does not, so a card's contents run over it (2609.33213 Fig. 1:
    "R_θ = Kr_θ" under the "∇_θ" label); two `\parbox`es side by side in one node print on top of each other; 1
  - STATEDHEIGHTNEST — [picture] a box with a stated height inside a `text width=` node, a table or `\fbox` in a node, or a
    tcolorbox is measured at that height but not drawn at it: `\node[text width=4cm]{\begin{minipage}[c][2cm][c]…` shows its
    text at the top; one of 125 papers with a tcolorbox and a stated height; 1
  - PSTLABELPLACE — [graphics] a pst-node label stands in the line beside its nodes, or in a picture at the current point beside
    its other labels, not on its arrow: the place needs the nodes' boxes, which only the page knows (1608.07260, 1212.5853).
    What the picture sets at that point itself lies over the labels: `\rnode{Q}{Q}\naput{qa}R`, `\uput` in 1608.07260 Fig. 2,
    and the text after a label in a `\parbox` of a picture (0903.1585, math9506225); 3
  - PSCURVESVG — [graphics] `\pscurve` and `\psgrid` are not drawn in the page: svg.rs has no `ltx:curve` or `ltx:grid`
    (Perl neither); 1
  - PSPICFLOW — [graphics] text that simply follows on in a `{pspicture}`, `\rnode{A}{\psframebox{1}} \rnode{B}{\psframebox{2}}`,
    is stacked at the picture's origin, where TeX sets it as a line (1804.07348 Figs. 1-2); 2
  - PSTFNODELINE — [graphics] `\fnode{Y}` in running text, outside a picture, draws no frame and takes the rest of the line into an
    svg, as `\rput` does there; 1
  - PSDOUBLELINE — [graphics] `doubleline=true` draws one line where latex draws two (`\cnode[doubleline=true]`); 1
  - PSDOTSTYLE — [graphics] every `\psdot` is a small filled circle in the page: svg.rs `convert_dots` reads no `dotstyle`
    (`o`, `square`, `x`) or `dotscale`, nor does Perl's (astro-ph0208533 Fig. 4's open circles); 1
  - PSAXESRAW — [graphics] pst-plot's curves (`\psplot`, `\listplot`, `\parametricplot`), the ticks of `\psaxes`, the frame of
    `axesstyle=frame` and the circles of `axesstyle=polar` are PostScript and are not drawn: the axes, their labels and titles are; 2
  - PSCLIPCUSTOM — [graphics] a `\psclip` whose path is `\pscustom{…}` or `\psccurve` does not clip; latex clips both; 1
  - PSRPUTROT — [graphics] `\rput{45}(1,1){x}` and `\uput{…}[r]{45}(…)` place their body but do not turn it; latex does; 1
  - GINPAGEVALUE — [graphics] `\includegraphics[page=\value{pg}]{f.pdf}` writes an empty `page=` and has the size of page 1;
    pdflatex takes the page of the counter; 1
  - PSINKOUTSIDE — [graphics] PostScript ink outside `%%BoundingBox` is cut, dvips prints it: 1001.1015 Figs 2-9 lose the axes'
    minus signs. 22 of 1,500 papers with figures have more than 5bp of ink outside; some boxes are deliberate crops; 3
  - CAPINBOX — [figures] a figure whose one minipage holds all its sub-figures becomes that minipage, so the main caption
    under it takes the minipage's width (1508.05918 Fig. 3; `{subfigure}`s in a minipage the same); 3
  - CAPNODE — [graphics-tikz] a `\subcaption` in a minipage in a TikZ node numbers the figure, not a panel (2110.08325); 1
  - FIGROWCONTAINER — [figures] one row container per TeX row instead of `.ltx_flex_break`s (FIGURE_MODEL.md 5.4); 1
  - FIGTRUEBREAKER — [figures] a row takes boxes until one overflows; TeX weighs all the lines of a paragraph together
    (tex.web §829-§875). For a ruling: `.45 .25 .31 .7` of `\linewidth`, `\hspace{.02\linewidth}` between, not centred, is
    1 + 2 + 1 boxes in TeX, ours 2 + 2. 2 of 1,900 random lines, no figure of 74 papers; 1
  - FIGMIXEDLINE — [figures] a line of images and words (`\raisebox{…}{$\rightarrow$}` between them) is a paragraph, no row
    (2508.16693, 2111.01073 Fig. 3); 1
  - FIGRAGGEDEND — [figures] a `\par` or `\vskip` between two lines of images in a `\raggedright` minipage is lost: the
    lines run into one (repro shape `\begin{minipage}{\linewidth}\raggedright A\par B\vskip3pt C\end{minipage}`); 1
  - PANELROWS — [figures] rows of sub-floats unlike the PDF's for other reasons than their widths: 1712.06061
    S6.F5/F6, 2008.06630 A3.T4, 2206.01851 S5.F2, 2207.11876 S4.T2, 2402.03655 S3.F2, 2404.06856 S2.F1, 2411.17237
    S3.T2 (words set in Times measured in Computer Modern, 10 to 25 % wide), 2606.24649 S4.F5, 2607.06309 S3.F1, and
    with stated widths 2109.00445 S4.F12, 2212.08483 S2.F1, 2402.05535 S8.F8; 1
  - IMGOPENSPAR — [images] an image that opens a paragraph stands outside its `<p>` (LaTeXML issue 2792): the text
    goes to the next line and an icon can grow to 400 px; 2
  - FLOATSTYLECAP — [floats] float.sty's style decides where the caption stands (`plain`, `boxed`: below the body, `plaintop`,
    `ruled`: above; float.sty:92-102, :143-163; also for `\captionof{algorithm}`); ours, as Perl, stays where the source has it
    (1911.05953 Tables 1, 2; 2301.12995). `boxed` loses its colon too, "Algorithm 1 A" for "Algorithm 1: A" (float.sty:140;
    2306.09542). 1,700 papers mention `\newfloat`, 372 `\restylefloat` (mentions, not wrong pages). Repro
    `captions-floats/float_style_decides_the_caption_side_red`; 1
  - GEOMCOPYNOEM — [figure model] sn-jnl (`\normalsize` 10bp) and quantumarticle (its size1x.clo) state their floats' lines and
    panels' shares but no `panelcolumn`: the bindings declare no body size, so its em is not known (2602.18130, 2302.00599); 2
  - ISSUE683 — issue #683 (xworld21): an external SVG sized in em/ex should use `NOMINAL_FONT_SIZE`. The `<?latexml
    nominal-font-size?>` PI ships (`core_interface.rs` ~:719-734); post never reads it (`util/image.rs` `svg_len_px`
    gives `None` for em/ex; `svg.rs` `to_px` uses `em * 10`). Design request; the reporter asked to hold (2026-08-18);
    v0.8.1+; 3
  - TWOCOLFIGHALF — [figures] figures of a two-column page use half the page's width (2203.07814); 1
  - EAPJPREPRINT — [figure model] an `emulateapj.cls` copy under `preprint` is one column in TeX and two here (1005.5169: plots
    104.2pt wide where TeX has 218.1pt); 1
  - PAGECOPYLATE — [figure model] a page the copy sets in `\AtBeginDocument` or its `\maketitle` is not seen:
    `\AtBeginDocument{\twocolumn}` or `\twocolumn[…]` in `\maketitle` over a 420pt text states 42 where TeX has 20;
    `\onecolumn` after a `\textwidth`, `\columnwidth` and `\normalsize` there too (no paper among 635); nor is the
    document's own `\AtBeginDocument{\renewcommand\normalsize…}`, or a `\PassOptionsToClass{12pt}{article}` before
    `\documentclass`. Withhold the page when the copy defers code that touches it, as svjour does by hand for
    `epjCONF`; 1
  - MN2EGEOMPAPER — [figure model] mn2e under a geometry call that names the paper states no column: `[a4paper]{mn2e}` with
    `margin=0.8in` is 25.438 in TeX, `[a4paper,margin=1in]{geometry}` 23.832 (1506.01031); 1
  - AASLONGABSTRACT — [figure model] AASTeX 5.2's `longabstract` turns the page after the title (aastex.cls:331-342, a title the
    first `\section` prints where the paper has no `\maketitle`), ours at `\begin{document}`: a float before the title states the
    half column (no paper known with the option); 1
  - FIGPARBOXROW — [figures] a float whose images state absolute widths on a page that is not TeX's (six 10.7mm images a
    line in a `\parbox`) states no line, so ar5iv.css blows each image up to the box: 259px each, the figure 3,395px high;
    2006.06676 S2.F2; 1
  - GRAPHTRIMBRACE — [graphics] `trim=0 0 {.1\textwidth} 0` and `trim=0 0 \mylen{} 0` (a braced length, a register) are read as
    two lengths, so the image is not trimmed; pdflatex trims it; 1
  - FIGRAISEDIMAGE — [figures] of images of one width in a paragraph, one with words on its line states no share and the others
    do, so under LaTeXML.css it is drawn up to 1.7 times smaller; 2204.12080 Sx4.F5 (`\raisebox` and "(b)"); treat them alike; 1
  - FIGTWOCAPTIONS — [figures] two captioned minipages in one `table` state no line, and their wide tables overlap under
    LaTeXML.css, as before; synthetic (review probe `scr`); 1
  - FIGTABLESHARES — [figures] images in a table in a figure get their share of the line (`note_stated_widths_in` never enters
    a cell): at most 94 of 208 such figures, 119 if a starred figure takes the page's column where the page is unknown (a
    question); plan in ATTACK_FIGTABLES_2026-12-26. The table half of the closed row AR5IVFOIMG (2110.02178 A6.F14, A7.F17); 3
  - FIGXCELL — [figures] `\linewidth` in a `tabularx` X cell is the whole line, in TeX the column's; 1
  - BOXROWSHARE — [figures] one share rule for every kind of panel in a box's row (text, formula, image, table), on one
    flex container per TeX row (with FIGROWCONTAINER; FIGURE_MODEL.md 5.4 / TABLES); the table rule of XSLTPANEL then
    only scrolls. Today an overfull row (0.485 + 0.52 of the box, one line in TeX; 1603.07142 Table 1's shape) stacks
    at 1280 px for two text, two formula and two image minipages and stands in a row only for tables; an image row in
    a `\makebox[0pt]` shows no image under `LaTeXML.css`. With it: a box narrower than 0.125 of its line that holds
    content is counted as a sliver (`panel_rows.rs:597`, :923); a stacked panel table with a stated width
    (`tabularx`, `tabular*`) is set at its natural width (350 px in Chrome, 410 px in Firefox for TeX's 221 px at a
    390 px window); below 40rem a row of tables that would fit is stacked; a row of table minipages in a `\parbox`
    inside `\fbox` is stacked where TeX sets a row; a `\parbox{\textwidth}` in a float keeps its 460 px on a phone; 2
  - PANELVALIGN — [figures] a panel's `[t]`/`[c]`/`[b]` is not in the row: a folded table says `vattach="middle"` for
    all three, an image panel nothing, and the sheets set every row alike (a table cell at the middle, every other
    panel at the top under `LaTeXML.css` and at the bottom under ar5iv.css) where TeX follows the letter; 1
  - ACMARTONECOL — acmart's one-column formats have a 360pt line (acmsmall 395.82, manuscript 430, acmlarge 452.3); 1
  - OVALRADIUS — `\oval`'s default corner radius is 40pt; LaTeX's largest circle is 40pt across, pict2e's `\maxovalrad` 20pt; 1
  - XYCOLORLOST — xy colours are lost: `\usepackage[all,color]{xy}` with `*[red]{A}`, `**[green]\dir{-}` gives black where
    pdflatex prints the colours and Perl gives `color="#FF0000"` and `stroke="#00FF00"` (Rust-only, silent). Not cured by XYDRIVER, whose
    `\lx@xy@coloron` now runs `\xystandardcolors@`: the loss is past the colour names (`\xylocalColor@`, `\lx@xy@usecolor`
    or the style toks, `xylatexml_tex.rs`); 3
  - XYALIGNNARROW — `\begin{align}\xymatrix{A\ar[dd]\\B\\C} &= 1\end{align}`: on a 390px screen the picture's cell is
    0px wide and the matrix vanishes (Chrome and Firefox, ar5iv.css 0.9.14); pdflatex shows it left of `= 1`. The same
    before XYDRIVER; 3
  - XYTIPSLU — `\SelectTips{lu}{12}`: pdflatex draws filled triangle heads; ours not yet looked at (candidate); 3
  - SVGKERNSIBLING — a kern in an SVG box opens a `svg:g` inside the last kern's group instead of a sibling with the summed
    offset (tex.web §619-§629), and a box's width does not advance (`tex_kern.rs:26-41`): raw dot curves nest hundreds
    deep and draw half the curve as a vertical line. No longer reached by xy pictures (XYDRIVER); 3
  - DEEPTREE2 — two papers still end in `Fatal:post:convert` for depth: 2609.21508 (441 nested TikZ `clip-path` groups
    from 13 `\clip`) and 1410.8542 (175 nested `ltx_nestedsvg` xy groups); 3
  - STATEDLENREPLAY — [figures] a stated length that holds a measured text under or beside an operator on lengths
    (calc's `\maxof`, `\minof`, `\ratio`) is not evaluated at the class's real geometry: the text's part is not additive
    there, so the float's rows fall back to the line before the panel rule and its box is no line box. Minimal inputs,
    with `[margin=1in]{geometry}`: three `width=.3\linewidth` images with `\hspace{\maxof{\widthof{xx}}{.1\linewidth}}`
    or `\hspace{\widthof{xx}*\ratio{\linewidth}{100pt}}` between (no panel widths); with `[margin=2in]`:
    `\makebox[\maxof{\widthof{x}}{\linewidth}][c]{…two sub-floats…}` then a small one (three in a row for pdflatex's
    two and one). Two more shapes take the same cure: a measured text that itself reads the line
    (`\makebox[\widthof{\rule{.97\linewidth}{1pt}}]` under `[margin=2in]`: a break before the small panel that pdflatex
    does not set), and a rest whose line-relative part changes after the first reading
    (`\hspace{\widthof{xx}+.02\linewidth*\value{cc}}` then `\setcounter{cc}{5}` in the float). Keeping each text's
    measured value at its first reading would make them exact; 1
  - FLOATROWTEXTBOX — [figures] in a figure, an image, then `\makebox[\widthof{…}][c]{--}`, then an image give
    `panelcols="1"` and a break where pdflatex sets one line; and a 10pt absolute image among `.3\linewidth` panels
    gives three columns where pdflatex breaks. Both as before this batch; 1
  - STATEDLENFIRSTREAD — [figures] a length that holds a measured text is evaluated at its first reading a different
    number of times than TeX does: `\parbox` twice for once, `minipage` and `\includegraphics[width=]` once for twice
    (a counter stepped in the text shows it; outside floats too). As before this batch; 1
  - CAPTIONOFHOOKS — `\AtBeginEnvironment{figure}{HOOKINK}` prints its text in a `\captionof{figure}`; pdflatex prints
    none, `\captionof` opening no environment (caption.sty:391). Old, silent. The `before`/`after` hooks no longer
    run there (Perl runs them); `begin`/`end` still do, also `\AddToHook{env/X/begin}`. Debt repro
    `captions-floats/captionof_runs_the_figures_hooks_DEBT`; 1
  - CAPTIONOFCENTER — a `\captionof` caption inside a figure under `\centering` has no `ltx_centering` (pdflatex
    centres it); the hosted figure carries `align="center"`, so the page still centres it. Main had the class only
    under a renewed wrapper that ran twice; light; 1
  - TFFRAME — `\pstree{\Tf}{…}`: the root's frame is not drawn (the node is an empty zero-width text); the tree's other
    nodes and lines are. The row `pstnode_input_twice_tree_tf` pins today's form; 1
  - IMGINTENT — image sizing keeps the source's width intent (issue #721): the batches left and their state are in
    `parity/FIGURE_MODEL.md` §7 (LINE-PAGE on `pk/D4LINEPAGE`, FRACTION-FOLD, FRACTION-INLINE, then ROWS, PANELS, CSS,
    ALIGN, ROTATE); too large to finish before rc3: what does not land moves to v0.8.2 with this row; 5
  - WINPDFFALLBACK — on Windows with ImageMagick and Ghostscript but neither mutool nor pdftocairo, a PDF over the SVG
    threshold is left unconverted (no `imagesrc`): the `magick`/`gs` fallback after `convert_pdf_via_pdftocairo`
    (`latexml_post/src/graphics.rs`) is the only path left, and no test exercises it there. Windows CI
    46148119295 showed it in `a_vector_render_is_cropped_at_its_density`, whose PDF rows now SKIP visibly without a PDF
    rasterizer; a Windows run with the fallback's own log is the first step; 1
  - OVERPICNEGPUT — [binding] an overpic `\put` at negative y followed by `\vspace` reserves no space below the picture, so the
    labels overprint the caption (1611.08097 S5.F2 Domain/Basis/Signal rows, S7.F3 "heat kernel"). Minimal:
    `\begin{overpic}[width=\linewidth]{x}\put(0,-9){Basis}\end{overpic}\vspace{10mm}\caption{c}`. ar5iv issue 361. (Merges
    PUTBELOWSPACE.); 2
  - FIGUNEQUALROW — [figures] a box or `\mbox` of images of unequal sizes, or in rows of unequal counts, owns no row until
    both stylesheets read `--ltx-panel-width`: LaTeXML.css does (:1258-1284), ar5iv.css waits for its release and the
    bump of `tools/ar5iv-css.pin` (0.9.14; FIGURE_MODEL.md §5.3, §7 batch 5). Then drop `Rows::keep_their_scale`
    (`latex_constructs/panel_rows.rs:939`) and the two inline styles of `base-styling`; 1106.0319 Figs 3-12, 1310.5623
    Fig. 4; 1
  - FIGSCALEDROW — [figures] a line of scaled or turned boxes (`\resizebox{w}{!}{\rotatebox{90}{…}}`) stays a paragraph
    (`line_pieces`, `panel_rows.rs:615`, :658): one that does not fold keeps its transform, whose offsets a `max-width`
    on a cell's image breaks. LaTeXML.css exempts images under `.ltx_transformed_inner` (:218); the row can be made once
    ar5iv.css does too (its release and the pin's bump) (1207.2455 Fig. 3). So does a lone
    `\resizebox{\hsize}{!}{A B C}` in a float with no exact line, which does not fold (2602.19755 Figs 3, 4, aa.cls); 1
  - PSFILEORIGIN — [picture] a `psfile=` special inside a picture is not placed as dvips' special.pro places it: size 0
    as TeX, moved by `hoffset + llx*hscale`, `voffset + lly*vscale` (bp), with `angle=` the rotated box's corner
    (`\lx@special@graphics`, `tex_file_io.rs`); outside a picture nothing changes (OD #1282's sentence narrows to running
    text; was PICCAPSPILL); 1
  - TIKZMARK — [binding] `remember picture,overlay` with tikzmark `pic cs:` coordinates collapses into a stray picture
    below the table instead of boxes around its cells; ar5iv issue 234 (2008.02215); 3
  - PICAUTO — [digestion] a bare picture command outside `{picture}` (`\noindent\line(1,0){200}\\`) auto-opens an
    `ltx:picture` that swallows the rest of the paragraph (8 stacked foreignObjects); TeX's `\line` there is `\@hline`'s
    `\vrule`; SHARED; ar5iv issues 180 (1011.3840), 443 (2312.14226: the whole title becomes an SVG). With PICAFTERIMG:
    an auto-opened picture takes only picture elements, an object that advances ends it, and the label right after an
    image is placed on it (OD #1323's `picture_line` rule, whose own witnesses must not move); work in progress on `pk/PICAUTO` (another
    session), stopped 2026-12-26, unbuilt; 2

## 12. Listings and verbatim

listings, minted, fancyvrb, verbatim readers, the line structure of algorithm packages.

  - QA75M — QA75S's minor patterns (`2026-11-13_QA75S_report.md`, gallery scratch_QA75S/gallery/): code listings one paragraph per line (the tabularray, thmtools, nicematrix docs), ACM boilerplate above the authors (2605.07722, 2403.05668), stray † marks and the running head in the body (2311.07985, 2407.08541), achemso citations glued to the word before (2606.06771), biblatex.tex's title lacks "Version 3.21"; 3
  - VERBR — verbatim CSS residuals (#844): a `numbers=left` line number overlaps the code (`listings-algorithms/fancyvrb_numbers_left_overlap_the_code_red`); a breaklines first line indented twice (fvextra's negative `\hspace` missing from the HTML); a breaklines Verbatim in a minipage in a `tabular` widens the page (pre-existing); `display: contents` on the id-bearing wrapper may remove an `#id` link's scroll target (suspected, unprobed); 2605.00468 widens a phone page through a fixed-width tcolorbox SVG; an xleftmargin Verbatim in a minipage or p-cell loses the margin from its second line on (#855, issue 853; I853); lstlisting's xleftmargin not rendered (Perl parity); 3
  - ISSUE670 — issue #670: minted Tier-2, pygmentize highlighting (surpass-Perl, shell-escape tooling); design and DG
    ruling first; 5
  - LSTBREAKCOUNT — `lst_block_size` (listings_sty.rs ~:783) counts a `breaklines` display listing's lines as
    `ceil(natural width / linewidth)`, ignoring word-boundary breaks and continuation indents: about one line short
    (120pt minipage: pdflatex 84pt, ours 60pt). Probes `scratch_revLSTSIZER/p/d2.tex`-`d5.tex`; 1
  - LSTHOOKS — code added with `\lst@AddToHook{Init}` or `{DeInit}` is dropped: the binding runs none of listings'
    hooks. `\lst@AddToHook{DeInit}{ZZH}` + three display listings: pdflatex prints ZZH 3 times, we print it 0 times; 2
  - LSTTCBRAW — commands made by `\newtcbinputlisting` (`tcblistingscore_code_tex.rs:261`) and tcolorbox's
    `\dispExample`, `\dispListing`, `\tcbusetemplisting` call the unbracketed `lst_process_display`, so a
    `\g@addto@macro\lst@DeInit{ZZD}` hook's text is dropped after them (pdflatex prints it once each, as they read back
    with `\lstinputlisting`); `\tcbinputlisting` itself is bracketed. Once bracketed they need the write-file aspect
    check too; 1
  - LSTTEENEST — a tcolorbox `listing file` box inside an open listings target (`\lst@BeginAlsoWriteFile{\jobname.x}`,
    a `\newtcblisting{tl}{listing only, listing file=\jobname.lf}` box "boxed", an `lstlisting` "inside",
    `\lst@EndWriteFile`, an `lstlisting` "after", with `\lstloadaspects{writefile}` and
    `\g@addto@macro\lst@DeInit{ZZD}`): pdflatex prints "boxed Two. inside Three. after ZZDFour.", we print
    "boxed ZZD Two. inside ZZD Three. after ZZD Four." — the tee and the target share one state
    (`\lxlstbeginwritefile`, `lst_writefile_open`, `\lx@lst@EndWriteFile`), so the tee's end clears the target; and an
    `\lstinputlisting{\jobname.x}` after the target ends shows an empty listing where pdflatex shows "boxed inside"
    (pre-existing). Fix: the tee gets its own state, or saves and restores the target's; 1
  - LSTWFLEAK — an `\lstnewenvironment` whose start code opens a target it never ends
    (`{\lst@BeginWriteFile{\jobname.wf}}{}`) hides every later listing: `LST@WF@file` is global where listings'
    `\lst@MProcessListing` let is group-local. pdflatex errs once ("`\begin{wf}` ended by `\end{document}`") and shows
    the second listing; we give 0 errors and drop it. Pre-existing; 1
  - LSTINLINEEOL — an `\lstinline` with no closing delimiter is not ended at the end of its line: in a paragraph
    pdflatex errs "lstinline ended by EOL" and prints "A abcB", we give 0 errors and take `B\end{document}` into the
    code; in an `l` cell we drop the rest of the document. Pre-existing; 1
  - ALGO2ECTR — [algorithms] algorithm2e's counter is named `algorithm`, so its `algosection` renumbers algorithm.sty's: 1911.09016 "4.1"
    for the PDF's "1", 1812.03871 "1" for "2.1"; a `[section]{algorithm}` loaded before `[algo2e]{algorithm2e}` loses its section;
    both floats in one document share a counter; so does a `\newtheorem{algorithm}` before or after algorithm2e; 1
  - ALGNUMS — [algorithms] 2405.20211: algorithm, theorem and equation numbers unlike the PDF's ("1.1" there, ours "1"); not traced; 1
  - NORESETCOUNT — [listings] algorithm2e's lines go on under `noresetcount` and for a float `{algorithm}` beside `[algo2e]`, and
    `\setcounter{AlgoLine}` in the body counts; ours start at 1 (1311.7635 61 labels, 2312.16253 41, 2012.03692 16); 2
  - PROCCAPTION — [listings] a `\label` after a procedure's closing caption names the procedure, ours the last line
    (algorithm2e.sty:2418; 2406.03922, 2207.07916); 1
  - ALGXTHENCOPY — [algorithms] `\usepackage{algorithmicx}` and then a paper's own `algorithmic.sty` that loads algcompatible: the binding returns early and
    `\STATE` is undefined, 7 Errors (pdflatex 0; no paper seen); 1
  - ALGNONLKERNEL — [listings] `\textbf`, `\texttt` and the kernel's other eight text-font commands open their group before the paragraph
    (sect13.rs; latex.ltx:9914 `\hmode@bgroup` starts it first), so an `\everypar` that ends itself runs inside the group. algorithm2e_sty.rs
    corrects it for a listing (`\lx@algo@linestarters`), to be dropped with the kernel's own fix; 1
  - ALGBLANKLINE — [listings] algorithm2e: a `\;` on an empty line under `\DontPrintSemicolon` is a numbered blank line in the PDF; ours
    drops it and the later numbers are lower (`A\; \; B\;`; 2607.08151, 2503.13751, a comment's own `\;`). After a list the PDF numbers no more lines of
    the group (`\@doendpe` empties `\everypar`; 2409.10235), ours does. A one-shot `\nonl` before `~{\textbf{x}}`, `\,{…}`, `\verb` or `\parbox` still
    takes the next number too (no such line in the papers read); 1
  - ALGINITHOOK — [listings] algorithm2e: `\g@addto@macro{\@algocf@init}{\SetKwInOut{Parameter}{Parameters}}` is never run, so `\Parameter`
    is undefined (2512.16386: 1 Error, and every number one high); 1
  - LISTINGPAREND — [listings, engine] In a step of an algorithm a paragraph end (`\hrule`, a blank line, a display) is one mechanism in TeX; ours has one for each. Let `note_aligned_line_end` serve an open `ltx:listingline`, with LISTINGPARBETWEEN; algorithm2e then numbers the text after a mid-line `\hrule` as TeX does (synthetic; REV_SMALLFIX6 b05); 2
  - MINTEDLSTSET — [listings] an undefined `backgroundcolor` in `\lstset` reaches minted, which is drawn through listings: its Error is repeated for each block, where TeX never runs it (2605.08604); 1
  - VERBOWNREADER — a verbatim read by the document's own delimited reader inside a wrapper
    (`\begin{quote}\@verbatim\@vobeyspaces\@mycode`, `\@mycode` ending at `\end{mycode}`): 3 Errors and the rest of the
    paper lost, pdflatex 0 (Perl 4 errors); old. A general form lets `\end` close a verbatim open in the current frame,
    whoever read it. Debt repro `macro-state/verbatim_own_reader_in_a_wrapper_DEBT`; synthetic; 3
  - VERBRUNAWAYINPUT — an unterminated `\verbatim` inside an `\input` file drops the rest of that file and keeps only
    the parent's rest in the verbatim; pdflatex rejects the input; old; light; 1
  - MINTEDESCAPEUNKNOWNLANG — [binding] in a minted language listings has no definition for (a Pygments lexer listings
    lacks: `pasp`, `coq`), no comment is known, so `mathescape`'s `$…$` in a comment prints as code: 2308.02944's
    `#query digit(0, 4). % $\mathbb{P}($digit(1, 4)$)$` (5 formulas MAIN1353 drew with listings' reading, which made
    2402.14485's Coq `Commute $0 -=> … $0)` math and an Error). Fix shape: comment delimiters for the Pygments lexers
    arXiv uses, or the frozencache's `\PYG{c…}` spans; 2

## 13. Layout, boxes and fonts

Box sizes and placement, font selection and metrics, size files, lengths, page geometry as measured.

  - QA27 — Lengths in em of the parent: the gradual migration after the sizing CSS; 3
  - VWLD — varwidth measurement residuals: lists/displays/`\hfill` inside a varwidth (`varwidth_lists_and_displays_measure_red`), a leading `\color` keeps the given width, an inline box beside text, `\fcolorbox`/`\colorbox` measures, inline math no-wrap in a `p{}` cell (2502.13537), cryptocode text cells ~7-10 % wide (VARW, VARWb; REDs `varwidth_display_draws_at_given_width_red`, `varwidth_colour_at_its_start_keeps_the_given_width_red`, `varwidth_inline_box_beside_text_measures_the_line_red`, `varwidth_cell_beside_overflowing_math_header_red`, `colour_boxes_measure_their_frame_red`, `cryptocode_text_cells_measure_wide_red`); 3
  - CSS — the sizing CSS (QA27: BM's em-of-parent lengths as input) (DG 2026-11-12); + RBXB — the stock LaTeXML.css transform
    model lays resized tables over their captions (79 % of resizebox+tabular papers with the stock CSS, 0 with ar5iv.css;
    witnesses 2606.15594, scratch_RBX0/m/fl.tex; `2026-11-13_RBX0_report.md`); 3
  - FONT — Font-selection chain residuals 1-17; 5
  - LEAD805 — #805's rest (closed 2026-11-15; PR 883 fixed the rule fillers): box/char fillers keep an `ltx:text class="ltx_leader"` wrapper (target: the class on the box's own element, no wrapper), and a vertical-box leader lands inside the next paragraph (REDs `leaders_vertical_box_starts_no_paragraph_red`, `leaders_box_filler_repeats_red`) — post-cutoff; the brucemiller 2882 patch offer waits with the UP items for BM's confirmation (DG 2026-11-15); 3
  - PDFSTRGAPS — hyperref PDF strings against pdfinfo: `\cite[p.~3]{k}` → `[cite][k, p. 3]`, `\footnote[3]{n}` →
    `3]n`, `\hspace{1em}` → `1em`, `\textcolor{red}` keeps `red`, `\fontsize{9}{10}` → `910`, `\raisebox{1pt}` keeps
    `1pt`; no "Token not allowed in a PDF string" Warnings (OD #824); a plain `\edef` of `\xrightarrow` still Fatal
    (pdflatex 3 `!`; KNOWN_PERL_ERRORS #1302); a macro used in hyperref's package options before its `\newcommand`
    stays an ERROR stub; 3
  - FONTIDENTLET — `read_font_ident` tests a family or `\font` by `defined_as`, spelling first (Perl Token.pm:338), so a
    re-`\let` `\textfont`/`\font` is still read by its name where tex.web §577 reads its meaning:
    `{\let\textfont\tenx \the\fontdimen6\textfont 0}` pdflatex `12.00003pt0`, we `10.00003pt`; `{\let\font\nullfont
    \the\fontdimen6\font}` pdflatex `0.0pt`, we `10.00003pt` (FONTIDENT review, both int and 0.8.0). The same holds for
    every `defined_as` against a primitive a document may redefine; RED repro first; 3
  - NULLFONTSKEW — after "Missing font identifier" the fallback reads `\the\skewchar\foo` (`\let\foo=a`) as `0` where
    pdflatex prints `-1`, the null font's `\skewchar` (tex.web §577 `back_error`, `null_font`); 1
  - TEXTFONTPRESET — `\textfont0`/`\textfont1` are preset where LaTeX sets them lazily: in the preamble `\fontdimen6
    \textfont0` gives 10pt (pdflatex 0.0pt) and `\fontname\textfont1` `cmmi10` (pdflatex `nullfont`); `\fontname` of a
    scaled font leaves out `at 12.0pt` (FONTIDENT review); 1
  - CITEWIDTH — (THEAPA review) the class name of `\lx@@cite[citep]` seems to count toward a box's estimated width: 2304.11127's
    `\resizebox` scale moves 0.7175 → 0.7241 when `citep` becomes `cite` (5.56pt, one cmr10 "p"); 1
  - FONTENCUSEFONT — fontenc should apply `\usefont{\encodingdefault}{\familydefault}{\seriesdefault}{\shapedefault}`
    as fontenc.sty:116 does: a pending family, series, shape or size before `\usepackage[T1]{fontenc}` stays pending
    in ours where TeX resets it (or applies the size). Evidence probes `scratch_revFONTENCPICK_r3/tex/q09`, `f08`,
    `f15`, `f17`, `scratch_revFONTENCPICK_r4/tex/r01`, `r04`, `r05`, `r08`, `r09` (a pending `\fontsize{12}{14}`:
    `\font@name` is the 12pt name while `\the\font` stays 10pt); once it lands, `pickup_font`'s `define` split can go; 2
  - FONTENCTFM — the `\T1/…` names load cmr10/cmbx10 where pdflatex loads ecrm1000/ecbx1000 (and ecrm1200 → cmr10):
    `\usepackage[T1]{fontenc}` then `\fontname\font`; 1
  - BOXFOOTNOTEWD — `\setbox0\hbox{a\footnote{plain text}}` measures 345pt; pdflatex 9.49pt (the note's text is
    measured as if it stayed in the box). Probe `scratch_revLSTSIZER/p/fn.tex`; 1
  - SIZECLO — one mechanism for a class's size-file registers, merging four QA14K4 notes: MPW, `\marginparwidth` 0pt in
    every class (`\linewidth` in a `\marginpar` 345pt, pdflatex 65pt; size1x.clo:139-190 not ported, latex.ltx:17603 not
    applied); FNBS, the size commands set no `\baselineskip` (`\@setfontsize`'s leading: 12pt in a `\footnote`, pdflatex
    9.5pt, and in an 11pt body, 13.6pt); TXHT, `\textheight` set neither per size (11pt: 550pt, pdflatex 541.4pt) nor by
    geometry's `textheight=` (569.05511pt), and the body's `\vsize` follows; CLSPI, a class binding's `\parindent` is
    not the class's, still open after #1231 (IEEEtran and revtex4-2 15pt, pdflatex 10pt; acmart 12pt, pdflatex 10pt,
    acmart.cls:778-785; beamer and moderncv 0pt in pdflatex); 2
  - CJKGLYPHWIDTH — [fonts] a CJK character in a box measures 7.5pt where the CJK fonts set it full width (10pt at
    10pt): `\setbox0\hbox{\begin{CJK}{UTF8}{min}取\end{CJK}}\the\wd0` pdflatex 10.0pt, ours 7.5pt (base alike), so
    boxes and tikz nodes over CJK words (1608.00293's dependency trees) are narrower than the PDF's; 1
  - TXWDGEO1 — [design] a one-column class under geometry: the flow is the class's page (OD #99), now its real one
    (`[onecolumn]{IEEEtran}` + `margin=1in` 516pt), where pdflatex sets geometry's 469.75502pt; a ruling on OD #99 in
    one column; 1
  - CMSIZES — [fonts] em, ex and spaces at `\huge` (cmr17), `\Large` (cmr12), 7.5pt, `\bfseries\itshape` (cmbxti10) and `\scshape` (cmcsc10) are another design's (1em at `\huge`: 20.74pt for 19.02pt), and `\Huge` is Perl's 29.8pt for 24.88pt: no share is stated, right ones among them (30ex at `\Large`: 0.54); EC fonts at 10.95pt still state theirs, 0.6 % off; 3
  - TTTIE — [fonts] `~` in `\ttfamily` is 3.33pt wide, TeX's 5.25pt: a scaled pair with one states 0.170 for 0.1726; 1
  - CHESSMAP — [fonts] skak's three chess encodings have no glyph map, so `\showboard` prints "rmblkans / opopopop"; easytable's shogi grid
    is torn (ar5iv issue 237, 1911.08265); 10 of 35,942 papers; 3
  - CLEARPAGEPAR — [layout] `\clearpage` and `\cleardoublepage` do not end the paragraph: `one\clearpage two` prints "onetwo"
    (latex.ltx:20414-20429; `sect12.rs`); Perl alike; 2
  - GREEKLGR — [fonts] LGR's final sigma and transliterated `\textgreek{logos}` (1312.0896, 2405.12206); 3
  - WNCYSHA — [fonts] `{U}{wncy}` slot "58, the Tate-Shafarevich Ш, prints U+FFFD in 18 papers (1505.07947); `{OT2}{wncyr}` is right.
    MATHGLYPH may take it; 1
  - INCLUDEMP — [layout] geometry's `includemp` changes the text width in TeX (5 of 8,319 geometry papers); 2
  - MARGINCOLUMN — [layout] a page with notes in the margin keeps no column for them below 96rem: the note opens on demand; wider text
    beside a narrow note column is a design question for tufte and similar classes (issue 1027); 2
  - EMPTYBOXSHELL — [document] a float in `\scalebox` climbs out and leaves an empty box of its height (1705.07115); 1
  - ADDVSPACE — [boxes] `\addvspace` is a no-op (sect12.rs:450), so a measured box lacks it: a tcolorbox after text in a minipage
    misses its before-skip (TeX 40.76pt, ours 31.16; 2402.03310 `S3.SS3.p2.pic1` 148.9pt, ours 134.7). Needs latex.ltx:9321's rule
    (the larger of `\lastskip` and its own), the end of the paragraph and an `\if@minipage` that a paragraph turns off; prints nothing; 2
  - VBOXPACK — [boxes] vertical boxes packed otherwise than TeX's: `\vcenter` is let to `\vbox` (`\vcenter to20pt` 20+0pt, TeX
    12.5+7.5; `\vcenter{\xymatrix…}` 6.94+41.77, TeX 26.86+21.86), `\hrule` between boxes gets interline glue (28.31pt, TeX 11.65),
    `\smash` around a matrix keeps its size, `\nointerlineskip` acts twice after `\lastbox` (8.61pt, TeX 16.31), `{subfigure}`'s
    `[height]` is not read, `\subcaption` in `subfigure[t]` is 22pt too deep; 1
  - COVERBOXWRAP — [layout] a line `\hbox to\hsize{\hskip123mm\hbox{…}}` on a cover breaks "CERN-EP/99-120" over two lines and
    leaves "CERN-" outside a phone's window (hep-ex9909044; hep-ex0009010 "CERN-" / "EP/2000-118", "August 28," / "2000";
    hep-ex0001016, hep-ex0603022; the XML is right, stylesheet); 1
  - COVERWIDE — [layout] 1006.5322's cover is 623 px wide in a 390 px window: glas.sty's own 16 cm box, now printed; 1
  - BOXCENTRED — [boxes] an `\hbox` line of a `\vbox` inherits the centring of the paragraph around the box (2210.00758 Fig. 1);
    TeX sets it at the box's left; with HSSBOX; 1
  - RESIZEDSUBFIG — [layout] sub-figures inside `\resizebox`: images wider than their panels cover each other, a grid of 44
    images becomes one column (1705.07115 S5.F5, A2.F8); 2
  - MAKEBOXOVERFULL — [layout] content wider than `\makebox[\textwidth][c]` starts at the left edge (2212.04612 F2), and a
    paragraph after such a box stands beside it (2211.09760 F3); 1
  - AMSTINY — [typography] amsart's `\tiny` is 6pt (amsart.cls:196, entry 2 of `\@typesizes`), ours is the kernel's 5pt; 1
  - SCALEDPANELS — [layout] `\resizebox{\textwidth}{!}{\subfloat…\subfloat…}` or `{adjustbox}`: the sub-figures move out of the scaled
    box, which stays as an empty panel above them and keeps its height under LaTeXML.css (1911.05953 Fig. 8: 233pt; 13 of 3,661 papers
    with `\resizebox` and figures: 2509.22093, 1902.05392, 2211.15299); drop the emptied box (CAPPANELEMPTY in LONG_TAIL is its caption form); 2
  - NOTEALONE — [layout] a note alone after `\noindent` (`\noindent\def\thefootnote{}\footnotetext{…}`, 2310.12571) gets a
    paragraph of its own and a "†" the source does not ask for; its text is all there; 1
  - RAISEDINMATH — [boxes] a `\raisebox{-34pt}{…}` with an image or drawing in a displayed formula reserves no depth, so the next
    paragraph is printed over its lower part (a plain `\includegraphics` too); 1309.0330 S3.Ex44, S3.Ex55, 0909.3495 S3.Ex7-9; 1
  - ZEROBOXLEFTCUT — [layout] what `\makebox[0pt]` or `\llap` sets left of the page's edge is cut off in the browser
    (1508.00510 App. D, 2505.02224); 1
  - FRAMEMERGE — [document] a coloured box alone in a sized, raised or framed box paints the whole outer box; fancybox's
    frames nest in one element: 5 of 3,323 papers with such a box (2103.01544, 2407.14159, 2101.11428, 2410.01374,
    2607.11029). `NON_MERGEABLE_ATTRIBUTES` (document.rs): `backgroundcolor` where the outer element has a width, frame
    or padding; 2
  - FBOXFRAMECLASS — [layout] `\setlength{\fboxrule}{0pt}` still prints a frame (2401.11605 Figs 1, 2; ar5iv 508); 1
  - TBLRHEIGHT — [layout] the height of a tabularray table misses its row padding: a `talltblr` with a caption is
    77.9/76.9pt in TeX, 52.9/32.4 here, a plain `tblr` row 16pt for our 12; 2
  - HEADOVERLINE — [layout] 2602.08274 draws a heading over the line above it in Chrome; cause not known; 1
  - FAMILYMETRICS — [sizing] text in a family other than Computer Modern is measured with Computer Modern's widths: under acmart
    (Libertine) "Piedras Rojas" is 60.7pt for TeX's 54.5, `$\frac{d}{6\cdot1}+\frac{1-d}{6}$` 41.8 for 37.6, so a drawing's labels
    run past a frame of fixed width (2003.02320 Fig. 25). TeX reads the family's `.fd` and its TFM (seen in CITEWIDTH's tables
    too: a Times document measured in cmr10); 3
  - DISPLAYINBOX — [layout] what a box holds is measured short: displays, headings, `{center}`, `{quote}` without their spaces above and
    below, a display's rows and the text around it as one line, a `{…}` group in vertical mode as one line, a `[c]` box with one item
    not centred; lists are too high (their `\itemsep`, enumitem's keys). The rule: an environment without a box stands in the list
    around it as its own items (latex.ltx `\addvspace`, tex.web §679), as `{verbatim}`'s lines do. TeX's height alone does not make a
    frame fit its text on the page (78 of 223 frames still run out): decide first whether the page draws simple frames itself
    (2607.20926 A1.F17: two table rows below the border, its code block without the spaces); 3
  - CODELINEBREAK — [layout] a line of `{alltt}` or verbatim.sty's `{verbatim}` wider than its box is measured as two or three
    lines, where TeX's obeyed space `\leavevmode\nobreak\ ` never breaks (2503.23989, 75-115 px of empty frame): a space after a
    `\nobreak`, and a tie, are no breakpoint (tex.web §866) in `compute_boxes_size_words`; `{spverbatim}` counts one line too many,
    an empty `{alltt}` is `<code>`, EPUB and JATS print the newline that begins a `<pre>`; 2
  - PAGEBEFORECLASS — [layout] `\paperheight=20cm` before `\documentclass` stays, where the class file sets the paper again
    (`\textheight` 322pt, TeX 550); fancyhdr's `\headwidth` is 0pt (TeX the text's width); 1
  - EMUAPJPAGE — [layout] `\documentstyle[emulateapj]{article}` keeps half of article's 345pt for a column where the style
    sets 251pt, so 9cm figures state 1.53 of the line for 1.02 (astro-ph0011559, astro-ph0004358, astro-ph0208437; 15 of
    30,000 papers); the file is in no TeX Live, so the shipped copy's `\textwidth` and `\columnsep` are to be read.
    `aaspp4` alike, whose height is article's (astro-ph9712060: `height=.9\textheight` 495pt before PAGEREGS, 475pt now); 2
  - COLORBOXSETBOX — `\setbox1=\hbox{\colorbox{red}{x}}` measures without `\fboxsep`; 1
  - VBOXRULEWIDTH — `\vbox{\hrule width 30pt \hbox{x}}` measures the text, not the rule; 1
  - BOXPLACE — [document] where a box stands is not how its text is aligned; floatrow's wrap width; 2
  - VCENTER — [math] `\vcenter` is a `\vbox` (Perl alike; 1 % of papers use it themselves): diagrams in equations stand half their height too
    high, fences around them come out twice too tall, hand-made relations fall apart; 5
  - TIPATHENENC — [fonts] tipa loaded before an encoding file loses its starred and stacked accents in running text, silently:
    `\usepackage{tipa}\usepackage[T2A,T1]{fontenc}` (T5 and babel's vietnamese too; LGR loses only `\=`) prints `*́a` for
    `\textipa{\'*a}`; pdflatex right. `[T1]{fontenc}` after tipa is fine. By reading: `\DeclareTextAccent` (`sect08.rs`
    :538-546) sets the accent back to the native one, tipa's wrapper gone. On main too; no paper known; 1
  - HSSBOX — [digestion] a box narrower than its content records its alignment and that it overflows; takes RULEBOX, both
    rows of that id (WORKLIST_v0_8_2.md: the d'Alembertian square and a `\QED` box, ar5iv issues 207, 316; LONG_TAIL.md:
    amsthm's `\openbox`); with it HSSRULE: a `\rule` between negative `\hspace`s is drawn in the wrong place (Young
    diagrams, 2402.04500); branch `pk/HSSBOX` (another session; 7 commits, last moved 2026-12-26, no pull request); 2

## 14. Post-processing, HTML and CSS

Post-processing, XSLT, split pages, HTML markup, the rules of LaTeXML.css and ar5iv.css, EPUB, differences between browsers.

  - QA66 — Each Error's site marked in the output (`ltx:ERROR`), designed with BM; 3
  - CSSPORT — The ar5iv-css port: PR #54 merged 2026-11-05; the mirror of latexml-oxide's later `LaTeXML.css` fixes in ar5iv-css #55, #56 (#841's aligned columns), #57 (#844's verbatim, display runs, ORCID), open; 3
  - PGTTL — the page `<title>` fallback reads a title's math as raw text (pre-existing; found reviewing the UnicodeMath PR): `crossref.rs` `generate_document_title`, used when the root has no `xml:id`, takes the first `//ltx:title` through `get_text_content_node` (`get_content`), so a document without `\title` that opens with `\section{On $x^2$, $a_{i+1}$}` gets `<title>1On x 2 , a + i 1</title>`, where Perl `generateDocumentTile` (CrossRef.pm:811-812) calls `getTextContent`, which honours the tag's `close` and reads an `ltx:Math` through `unicodemath`: `1 On 𝑥², 𝑎_{𝑖+1}` (vendored Perl latexmlc, 2026-11-19) — route it through `value_text`'s element path (`scan::title_node_text` plus the whitespace collapse); every untitled single-page HTML whose first heading has math; 1
  - I783C — the author-note pop-up's CSS (revI783G; mirror into ar5iv-css): `LaTeXML.css:125` `contain:inline-size` + `overflow-wrap:anywhere` squeeze a long note into a narrow card (36 px × 696 px, words split; `scratch_revI783G/longname_li.png`) — add `min-width:min(16em,90vw)` to the hovered note (introduced, content kept); `:121-129` the hover sits on the inline `.ltx_author_notes`, so a 1-3 px gap closes the notes for a slow pointer (main loses the pop-up over 19-48 px) — hover on `.ltx_creator`, drop the vertical margin; pre-existing: no `tabindex`/`:focus-within` (keyboard and touch cannot open a note); 2507.06016 in Firefox at 375 px overlaps names before hover (main the same, the old pop-up path); 1
  - XHTMLEXT — `--format=xhtml` without `--dest` gives `out_extension` "xml", not "xhtml" (`post.rs:1225-1234`; Perl
    `Config.pm` L408-420; GEMINI_ARCHIVE_2026-11-25.md L316, L347-348); 1
  - CSSHL-scroll — copying at an off-screen margin note gives no hint (the shared-copy highlight, fix/shared-note-copy-highlight 466a511ac51; ar5iv-css c9b1e99).; 1
  - SCANFLAGS-SUBTREE (nit) — in release builds the per-page index/bibliography flags come from Scan's own walk (the XPath probe
    is a `debug_assert`); Scan does not descend `ltx:Math`, `ltx:rawhtml`, `ltx:navigation`, `ltx:bibentry`, so an
    `ltx:bibliography`/empty `ltx:index` under one would skip MakeBibliography/MakeIndex on that page. No witness; document the
    limit by `last_page_placeholders` or fall back to the XPath; 1
  - LOCALREPLACE-ANCHOR (doc nit) — `rewrite.rs:806-813`: under the opt-in `local_replace`, a closure that moves the anchor
    sibling leaves the inserted nodes at the parent's end. None of the four opted-in rules touches siblings; one line in the
    `local_replace` doc; 1
  - SPLITDOMNS — the whole-DOM split (`latexml_post/src/split.rs`) loses a page's non-`ltx` namespaces: xy-pic's svg
    inside math raises `malformed:namespace` Warnings (1502.06095: 344, 1609.07593: 1,377 under `--splitat=section`)
    and 2606.28974 loses an `aria-hidden`; the streamed split, the default for split runs since OXIDIZED_DESIGN_DIVERGENCES
    #1133, gives the unsplit pages. Reached now only with `LATEXML_POST_STREAM_SPLIT=0` and the streamed split's
    fallbacks (a late navigation, resource, root date or `<?latexml?>` PI; a nested `ltx:resource`); 2
  - PARTUP — a split `\part` book's chapter pages carry no `up` link to their part page, which Perl's carries
    (pre-existing, seen while pruning the head links, OXIDIZED_DESIGN_DIVERGENCES #1134); 2
  - SPLITFIXR — SPLITFIX's residuals after SPLITFIX2 (pages named in document order on both paths, a climbing
    `labelrelative` name resolved lexically, messages relative to the destination; KNOWN_PERL_ERRORS #1329 names the
    split trigger; witness 1502.05726): (d′) under EPUB the outside-the-destination Error still prints the sandbox
    `/tmp/.tmpXXXX/OPS` as the directory: print it in the package's frame (`OPS`), not by making the sandbox the site
    directory as Perl's archive mode does (`LaTeXML.pm` L206/L210), which would move the boundary to the sandbox root;
    (f) SPLITCASE: on a case-insensitive filesystem `\label{Intro}`/`\label{intro}` still collide (the issued-path
    key is case-sensitive; unprobed); (g) SPLITRELDOTS: `\label{sec:../../x}` under `labelrelative` gives
    `out/sec/x.html`, Perl `out/x.html` (the name is collapsed before the parent's is stripped; links resolve);
    (i) 1801.04036 under `--splitnaming=label`: whole-DOM W=1548 (1531 `malformed:namespace`) vs streamed W=17 (base
    alike); (j) `\label{..}` is flagged as climbing though its page `out/S1/...html` climbs nowhere (harmless; the
    `...html` name is Perl's `pathname_make` too); (k) Perl 0.8.8 stalls past 200 s on `--splitpath='//ltx:p |
    //ltx:p/ltx:text'` after its default-ID conflict Warning (a suspected Perl hang, unconfirmed). The index and
    bibliography pages go through the namer (checked; no per-letter pages exist); 2
  - NOTETAGSWS — a footnote pop-up's text starts with an extra space: the core XML is re-parsed before post (the spill
    handoff) and the indentation inside `<ltx:tags>` survives `xsl:preserve-space elements="ltx:note"`
    (`LaTeXML-meta-xhtml.xsl:37`); Perl's own two-step `latexmlpost` on the same XML does the same, only `latexmlc`'s
    in-memory path avoids it. `<xsl:strip-space elements="ltx:tags"/>` (tag elements only); every footnote's HTML
    changes; 1
  - WIDETABLELEFT — base CSS: a centred table wider than the screen starts past the page's left edge, where no scroll
    reaches (issue 972's longtable 17 px at 375 px, 1805.00336 126 px, 2001.07938 220 px; RED
    `block-model/wide_longtable_past_the_left_edge_red`, from 0.8.0-rc6's GROWBASE review); 1
  - FLEXCELLGROW — base CSS: a minipage figure panel in `.ltx_flex_cell` grows to its display but the flex cell does not,
    so a wide display overprints the neighbour panel's caption (pre-existing, not a Grow regression; the flex cell holding
    such a box needs `min-width:min-content`; GROWBASE review probe `fig.tex`); 1
  - ROOTTOCSPLIT (pre-existing) — a split root page's run TOC comes out as several `<nav class="ltx_TOC">` lists (Preface / Pt1 /
    Pt2) where Perl has one; both split paths, before and after SPLITPARENT; 1
  - PANELOVERFLOW — (ar5iv.css) an image in a `\parbox` inside a minipage/subfigure panel renders at its natural size over the
    next panel: the generic `.ltx_img_*{width:auto}` checks two ancestor levels for a flex cell and outranks the panel rule
    (specificity 0,3,2 vs 0,2,0), and the parbox stays fixed-width (hep-ex0703011: 9 images; 9/206 calibration papers exposed). Shared
    with Perl; the converter is right. Tested patch `/home/deyan/data/pk_wt/scratch_rcOVERFLOW/fix/ar5iv.css` — an ar5iv-css PR
    with IMGCAP320 and the scalebox exemption, DG reviews CSS; 2
  - IMGCAP320 — ar5iv.css `width:auto` on `.ltx_img_*` overrides an image's width attribute, and `.ltx_img_portrait`'s caps do
    not bind at 320 px, so a figure wider than the viewport escapes it (found by RENDERCMP RC4: 1104.1174 S3.F3.g1, 40 px;
    2506.20899 S4.F7.g1, BRK_DOC_OVERFLOW); an ar5iv-css change (mirror rule), DG reviews CSS; 1
  - SPLITFROMID — (issue 1032's writer) `latexml_post/src/scan.rs` `in_page_id` lacks Perl's `split_from_id` fallback (Scan.pm:191
    strips the id of the document a page was split from); our streamed pages never set `split_from_id`, so porting the fallback
    alone would make the two split paths disagree. It matters only when an id carries the root's prefix but not the page's (a root
    with its own `xml:id`); port it together with `split_from_id` on streamed pages once a witness appears; 1
  - XMLRECOVERSILENT — XML input is parsed in recover mode with libxml2's diagnostics discarded, so what libxml2 drops
    is lost with no Warning or Error: past its entity-amplification limit (200,000 references to a one-character
    entity keep 47,619 on libxml2 2.15, and the rest of the document goes), after a malformed entity
    (`<!ENTITY lt2 "p&#60;q">`: `x &lt2; y &foo; z` gives "x p y  z", every later reference lost), after an undeclared
    reference under an internal-subset-only DOCTYPE (a fatal error there: later references lost), an undeclared
    reference in an attribute value (dropped at parse), and an external entity referenced in an attribute value (a
    fatal error on libxml2 2.15: the reference and every later one lost, 0 W/E/F; on libxml2 2.9 the attribute keeps
    the reference and our attribute Warning fires). Fix: report the parse's collected diagnostics (the libxml
    crate collects them under `no_error`) as an Error, and perhaps our own expansion budget (expanded bytes ≤ max(1 MB,
    5 × input)); base the same; guard to update `cluster_cli::whatsinout::xml_input_billion_laughs_stays_bounded`
    (today 0 W/E/F, an empty paragraph); 2
  - FAICONMATH — [post] (FAICONS review S1) a FontAwesome icon in math loses its `role`/`aria-label` on the MathML
    `<mtext>`, and an icon in bare math is italic where pdflatex prints it upright (1801.09225; `$a\faCheck b$`); 1
  - SCRIPTARRAYFF — [post] (issue 1254) Firefox keeps its default 1ex row spacing between the rows of a scriptstyle
    array (OD #1041 writes no `rowspacing`): a `smallmatrix`'s rows stand 1.56 em apart (Playwright Firefox 1532;
    pdflatex 0.64 em, Chrome 0.63 em), a `\substack`'s 0.79 em (pdflatex 0.62 em). Options: `rowspacing="0pt"` on
    `ltx_scriptstyle_array` tables only (measured: the smallmatrix 1.13 em, the `\substack` unchanged; the rest is
    its cells' full-size line), or accept. Also in Firefox under LaTeXML.css, a smallmatrix whose cell is taller than
    a line (`\frac`, a nested table) stands about 1.1 px taller than before issue 1254 (`line-height:1` on a row
    taller than its strut); layout only; 1
  - LTCAPGAP — [post] (issue 1250) no space between a table and a caption under it: the bundled CSS gives
    `.ltx_table` and `.ltx_figure` the same rules (ltx-book.css:47-48, :54-57, likewise ltx-article.css and
    ltx-report.css; LaTeXML.css none) and no `.ltx_caption` margin in either, so a figure has no caption gap of its
    own to copy. Fix: a top margin on the caption after the table's content, a bare `.ltx_tabular` or the
    inline-block wrapping it (2008.12009), and its ar5iv-css mirror; measure with `kit/css_measure.mjs`; 1
  - BOXEDEPSNEGTRIM — [post] a negative graphicx trim with `width` or `height` is clamped to the image's edge, not
    padded with blank as pdfTeX does, and the cropped image is stretched to the size, so its ink is larger than the
    PDF's: `\includegraphics[trim=-66bp 0 76bp 0,width=100pt]{f.eps}` (BoundingBox 0 0 200 100) shows the ink at
    0.80 where pdflatex has 0.524 (util/image.rs `graphicx_crop_rect`). For boxedeps's own shape (a slide or a written
    negative trim on the forced axis) the binding keeps the ink at TeX's scale since BOXEDEPS r2 (clamped trim +
    `scale=` from the bounding box), but the forced box loses its blank margin until post pads a negative trim (a
    100pt forced width shows a 65pt image); reach unmeasured; 3
  - IMGCASE — [post] two figures whose names differ only by case (`X.eps`, `x.eps`) collide on a case-insensitive file
    system, for any graphicx figure (BOXEDEPS r0 review; not reproduced on this host's case-sensitive file system); 1
  - EMPTYTOKUNKNOWN — [post] a math token with no text and no role prints its default role as text: `<mi>UNKNOWN</mi>`,
    where Perl prints the token's `name`, else its `meaning`, else its own `role` attribute, else nothing (MathML.pm:708-714,
    `$role` is the attribute, never a default), in red. presentation.rs `pmml_token_inner` defaults the role to
    `UNKNOWN` before the fallback reads it, and reads `meaning` before `name`. No producer left after BLKFENCEUNK
    (an emptied fence strut was the one witness: 2310.17416); probe a token emptied by a binding's `\lx@…` constructor; 1
  - PICSYMBASELINE — [post] a LaTeX `picture` inside a formula is a bare svg in its mtext with no `vertical-align`
    (the SVG pass makes it after math; Perl the same): picture-made symbols sit on the line by their box bottom, not
    their baseline. 1505.02579 (a picture in a formula's `menclose notation="updiagonalstrike"`): 2 INLINEDROP on main
    and here, its HTML byte-identical; 21 of 2001.07488's 22 INLINEDROP were INLINETIKZBASE's mechanism (one left: a
    picture in a subscript, on its line). Synthetic:
    `$f:\begin{picture}(20,10)\put(0,0){\line(1,0){20}}\end{picture}$`; 2
  - CITEACCESS — [post] a numeric citation group `[2, 3]` is one `<cite>` of bare number links with no accessible name
    for each reference; ar5iv issue 95 asks for screen-reader-friendly citations; v0.8.2 by DG's ruling (2026-12-11); 2
  - NATBIBBIBNUMSTYLE — [post] a `.bib` database and no `.bbl`: the post stage lays the list out author-year, with the
    same-author-year letter ("Ahmad et al. (2025a)", `\citeyear` "2025b"), when the bibliography's `citestyle` is not
    `numbers` although natbib cites by number: `[super]` (`citestyle="super"`, which Perl MakeBibliography.pm:481 also
    reads as author-year) and a preamble `\setcitestyle{numbers}` followed by a body `\bibliographystyle{plainnat}`
    (`CITE_STYLE` reset to authoryear while `\ifNAT@numbers` stays true). pdflatex + bibtex number the list "[1]" and
    print "2025". Minimal input: `\usepackage[super]{natbib}` … `\citeyear{a2}` `\bibliographystyle{plainnat}`
    `\bibliography{rb}` with two entries of the same authors and year; synthetic; 1
  - LSTBREAKINDENT — [css] a wrapped `breaklines` listing line starts its continuation at the margin; listings indents
    it by `breakindent` (20pt, lstmisc.sty), and `breakatwhitespace` (tcblatex) still breaks inside a long word in the
    HTML (`overflow-wrap:anywhere`); cosmetic; 1
  - CMYKCACHEPIN — [post] a pdftocairo that fails once on a CMYK figure (the 15 s timeout under load) leaves mutool's
    CMYK SVG in the graphics cache, so the figure takes the PNG path (with an Info) on every run until the entry ages
    out, though pdftocairo would now succeed; reach unmeasured; 3
  - MUTOOLDECODE — [post] mutool 1.27 passes gray and RGB DCT images through to the SVG and ignores a non-identity
    `/Decode`, so the image is inverted (gray `/Decode [1 0]`: SVG JPEG 223…32 where `mutool draw` gives 32…223; RGB
    `/Decode [1 0 1 0 1 0]` (223,0,32) for (32,255,223)); pdftocairo is right, and the CMYKSVG check reads only the
    component count. Pre-existing; reach unmeasured (pdfTeX never writes such a `/Decode`); 3
  - INLINEBLOCKALIGN — [css, SHARED, needs DG] `.ltx_inline-block` inherits `text-align:center` from a centred
    paragraph or figure (LaTeXML.css:279-280 sets none; ar5iv.css neither), where the lines of TeX's `\vbox` and
    `\parbox` are flush left: `\begin{center}x \vbox{\hbox{\textsc{Name}}\hbox{a much longer second line of text}}
    y\end{center}` (scratch `vb1.tex`; Perl identical XML). A rule `.ltx_inline-block{text-align:left}` (narrower:
    not `.ltx_minipage`, `.ltx_parbox`) in LaTeXML.css and ar5iv-css, after a render A/B over a figure-heavy
    population; 2210.00758 S1.F1 (`rend/eb_compare_css.png`); 1
  - MTABLEALIGN — [post, SHARED] `<mtable align="baseline-1">` (and `baseline1`) for a bottom- (top-) attached array
    is not MathML Core (§3.5.1: `<mtable>` takes only global attributes), so Chrome ignores it; Perl the same
    (Post/MathML.pm:439-440, upstream #2875, ported in UPS1). Drop it or carry the attachment another way
    (MPRNAMEBASELINE); 1
  - MSPACEATOMSPACE — [post] an `<mspace>` beside an operator does not take the atom spacing TeX puts there: after a
    Bin (`⋆`) Perl widens the next `<mspace>` by the medium space (Post/MathML.pm:1221-1263 `adjust_pair`, the
    `m:mspace` arm: `width="2.222em"`), ours stays `2em`; and the `::` of `\tau::\star` takes `rspace="0.278em"` here,
    none in Perl. Repro `tools/perfect_kernel/repros/math-parse/wide_space_in_an_unparsed_formula.tex` R1 (and a
    trailing `\qquad`, `\[\Sigma\vdash\Gamma;\Sigma\vdash\tau::\star\qquad\]`); cosmetic; 1
  - OVERLAYPOS — [post] a `remember picture,overlay` TikZ picture is placed at LaTeXML's remember-picture x, at least 84pt
    right of TeX's (2102.08207 page 28: the overlay offset `matrix(1 0 0 1 713.96 0)` = 516pt where TeX's mark sits at most
    431.5pt from the left margin; the mark also lands one line below its listing line). Pre-existing; root em draws that
    coordinate at true scale, so the ∎ sits 46.3em from its text (main 43.5em, PDF 37.2em; REV_SVGPXEM_r4); 3
  - FOLABELWIDTH — [post] a pgf node label in a foreignObject is narrower in Chrome than our width estimate, and the
    leftover lands before the arrow: 2202.07329's node "⟦A▷B⟧(W_A B)" is fo `width="107.54"` (7.1em at 10.95pt, 77.7pt)
    where pdflatex sets the label 73.92pt and Chrome draws it 76.89 px against a 98.19 px fo (STIX, MathML spacing, none
    of TeX's null delimiters); ar5iv.css keeps the content at the fo's left. Perl worse (`--ltx-fo-width:26.01em`). Em
    sizing scales the gap, does not remove it. Repro `scratch_INLINETIKZ/w2/r2.tex`; 1
  - CLASSIFNAMEXSLT — [post] the classification template shows `@scheme` before `@name`
    (LaTeXML-structure-xhtml.xsl:239-240; Perl's the same, :226-241), so lmcs's
    `<classification name="2012 ACM CCS" scheme="ccs">` (lmcs_cls.rs:143) is headed "ccs" in the HTML. Options: prefer
    `@name` (a divergence from Perl's XSLT, every classification), or lmcs passes its heading as the scheme, as the
    lipics binding now does; 1
  - ZEROPICWRAP — [css] ZEROPICPAINT's 1px floor sits on the svg, so it fights each container's auto margins one case at
    a time (OD #1314) and grows a panel cell by 1px, which wraps two zero pictures in a `\centering` panel figure's cell
    (133/267px under LaTeXML.css) or a zero picture between two `minipage` panels (68px under ar5iv.css); no corpus
    witness of either wrap. Fix: wrap the floored svg in a zero-size box, `<span class="{the svg's classes}
    ltx_picture_zero" style="display:inline-block;width:{w}px;height:{h}px"><svg width/height floored to 1.00, no class,
    style="display:block;margin-right:{w-floored}px">`, the inner `<g transform>` as Perl writes it (the inner
    `margin-right` keeps right-to-left text exact). The inner svg is never positioned, floated or a flex item (an
    absolutely positioned one covered the labels picture after it). The span loses three rules that select the svg, to
    be mirrored onto `.ltx_picture_zero`: LaTeXML.css:834 `.ltx_centering{display:block;margin:auto}` (the inline
    `display` wins; unmirrored 409px), ar5iv.css `.ltx_para>svg:only-child{…;margin:auto;display:block}` (416px),
    ar5iv.css `svg{z-index:var(--z-below)}` (the drawing paints over the text, 1104.2983 S1.F1 in Firefox). Measured by
    the ZEROPICPAINT advisor on the 67 changed papers: wrapper + the mirrors 0.00px in 67/67 (Chrome) and 66/67
    (Firefox, the 2606.23979 noise) under both sheets, and 0.00 on both probes; the shipped design ≤ 1px on 67, 65, 66
    and 64 of 67 by the advisor's measure and 67, 64, 66 and 65 by round 3's corpus check (LaTeXML.css Chrome, Firefox;
    ar5iv.css Chrome, Firefox; Firefox noise moves between the columns), each exception listed in OD #1314. Needs an
    ar5iv-css release and pin bump (DG); with it `svg.rs` returns to Perl's sizes and `atom_box_parts`'s give-back goes; 3
  - PICLINERUNS — [xslt] `picture_line` (LaTeXML-picture-xhtml.xsl) selects a run's members by counting the parent's
    nodes after its first picture, so a paragraph of N runs costs N times its length: one paragraph of 500 / 1500
    two-picture runs takes 1.501G / 2.536G instructions:u on MAIN1375, 2.050G / 6.909G with the join (the 3000-picture
    run 2.496G, 2.718G). An `xsl:key` on the stop before the run measured 1.679G / 3.512G but 24.96G on the long run:
    libxml2 collects a whole axis for `axis::node()[p][1]` (xpath.c:9979-10000, 10309), early exit only for a bare
    `[n]`. Options: (a) a depth-capped walk over `[1]` steps, the count only past the cap; (b) mark run starts in
    `svg.rs` (Rust, linear) for the XSLT. No real paper measured near it; 2
  - AR5IVHIDDENBEFORE — [css] other printed words in a creator's `before` that ar5iv's
    `.ltx_author_before{display:none}` hides with the separators, suspected by reading, not rendered: the amsppt byline
    "by" (`amsppt_sty.rs:132`, `[before={by }]`) and a sectional unit's author label (`latex_constructs/sect05.rs:1067`,
    RecipeBook's "Author: "); confirm on an amsppt byline paper (alg-geom9305006) with ar5iv.css, then mark them as
    LEADINAR5IV marks a lead-in; 1
  - HINTSCRIPTPT — [post] a `pt` space inside a script is written as text-size `em`, which MathML scales again
    (PHANTOMSCRIPTEM's sibling): `$x_{a\hspace{5pt}b}$` gives `<mo lspace="0.500em">` (3.5pt drawn), as Perl does;
    `mu` spaces are right; 1
  - PHANTOMROOTIDX — [post] a phantom in a root's index (`\sqrt[\phantom{b\,c}d]{x}`) is divided by the script scale
    once (1.186em, ~5.9pt drawn) where MathML Core raises an `mroot` index's math-depth by 2 and TeX sets it in
    scriptscript (7.64pt): the index needs `ScriptScript` (presentation.rs `phantom_spacing_as_width`); base 0.830em;
    synthetic; 1
  - QA22 — Page furniture kept as metadata (QA22/QA23, census done): element designed with BM, implemented; 5
  - ANCHORLINKCOLOR — [post] a link inside coloured text shows the browser's link colour, not the text's: no LaTeXML.css
    rule colours `a` inside `[style*="--ltx-fg-color:"]`, so `{\color{red}\hypertarget{r}{see \ref{y}}}` (now a span
    around the moved text) shows a blue "1" where base's link carried the colour; pdflatex without colorlinks prints it
    red. Fix: `a { color: inherit }` there, mirrored in ar5iv-css; verify in a browser; 1
  - PSRPUTSIZE — [post] a pstricks `\rput`/`\uput` group carries no `innerwidth`/`innerheight`, so its label's
    `foreignObject` takes the 1pt fallback: the label starts at the point instead of centring on it (`\rput(2.5,1.5){A
    \textbf{B} $x^2$ tail}`); the no-wrap span keeps it on one line. Fix site: pstricks_support's `\rput` box records its
    size; mechanism (RC_PICSVG): `\lx@ps@put` opens the `<ltx:g>` before its body is digested and `\lx@ps@put@end`
    records no size and drops the refpoint (default centre), so the label starts at the point; Perl the same
    (pstricks_support.sty.ltxml:884-891, a 1.38 px `foreignObject`); a fix goes beyond Perl (OD entry); 1
  - PICMATHTEXTOVERLAP — [post] sibling text and formula in one group each go to the group's origin: `\makebox(0,0){$x$
    text}`'s `Math` and `ltx:text`, `\put(…){$x$ math first}`, pstricks `\uput[0](3,0.5){\emph{up} put}` (the `emph`
    and "put" drawn on one another). Repro `graphics-axodraw/picture_label_mixed_text_and_math.tex`; fix site: svg.rs,
    a group's run of non-picture children as one `foreignObject`; 2
  - PICBREAKHFIL — [post] a `\\` in a label's `\hbox` is `\@gnewline` (`\unskip … \nobreak\hfil\break`,
    latex.ltx:9262): its `\hfil` stretches in a box set wider than its text, `\framebox(100,20){Line1\\Line2}` and
    `\makebox[100pt][l]{mL\\mR}` spread the two words across the box in pdflatex; we drop the break and print them
    joined ("Line1Line2"). Option: where the dropped break's box has a `width`, keep a stretch gap. No corpus witness
    among 3,516 `\put` papers (review p1.tex P2, P17); 1
  - PICLABELNITS — [post] (N1) an `\hbox{a\\b}` inside a `\vbox` in a label keeps its break (TeX prints "ab"):
    the walk never re-enters `\hbox` mode below a vertical box; (N2) a `\verb` in a label can still wrap
    (`code.ltx_verbatim{white-space:pre-wrap}` in both stylesheets overrides the inherited nowrap); 1
  - PICMINIPAGEAR5IV — [css] a `minipage` in a picture label (`\put(…){M \begin{minipage}[t]{50pt}…\end{minipage}}`)
    stays on one line under ar5iv.css (LaTeXML.css breaks it at 50pt, as pdflatex); its `foreignObject` is 458 px wide
    (the `\put` group's `innerwidth` is `\linewidth`, see the r1 SYNC note). Not root-caused past that; 0
  - PICMAKEBOXSPREAD — [post] `\makebox[W][s]{Ess Tee}` in a picture (`align="justified"`) starts at the point,
    the words not spread across W as pdflatex sets them (`\hbox to W` with the interword glue stretched). Option:
    `textLength`=W with `lengthAdjust="spacing"` on the `svg:text` (stretches letter spacing too in Chrome; browser
    check needed). Synthetic; 1
  - ALGXUNTAGGEDCOL — [css] an unnumbered algorithmicx line (a `\Statex` line, the text after a hidden `\End…`) has no
    `ltx_tag_listingline`, so under ar5iv.css 0.9.6 (`.ltx_tag_listingline` inline-block `width:1.3rem`, `.3rem`
    margin and padding) its code starts about 1.9rem left of the numbered lines' code, where the PDF aligns it under
    them (`\While{c}\State a\EndWhile\Return b` with algpseudocode `[noend]`: "return b" under "while"). Fix in the
    stylesheet (a left padding for an untagged line in a numbered listing), with ALGXREQUIREWIDTH
    and ar5iv-css PR 88 (the width); 2405.03553 Algorithms 1 and 2; 1
  - INLINEMATHBREAK — [post] a long inline formula is one `<math>` that the browser never breaks (MathML Core has no line breaking),
    so it runs 1416 px past the column where TeX breaks it after a relation or binary operator (1808.02010 S4.I7.i1.p1.1, ar5iv
    issue 87; the same paper's mathpar displays are fixed by MPRBREAKS). Options: split at top-level relations/operators into
    several `<math>` with the TeX penalties (`\relpenalty`, `\binoppenalty`), or CSS wrapping of the inline-block; a design
    question for DG before any code (Merges INLINEMATHWIDE: S4.I7.i1.p1.1, right edge 1,416 px; the page scrolls 136 px;
    unchanged by MPRLAYOUT, checked 2026-12-12.); 5
  - IMGPHONE — [post] at 40rem or less an image set directly in a float keeps its px hint: the ruled model draws a
    `0.5\linewidth` plot 179 px wide on a 390 px phone (2203.08174 Fig. 2.2), smaller than in print. Waits for the
    owner: a floor at the image's print width, or the model as it is; 2
  - SOLEFIG-FULLBOX — [post] a figure whose content is a `{minipage}{\linewidth}` keeps its px hint (184 px, 331 without the
    minipage): the box is the whole line, so the fraction would hold; synthetic; 1
  - EPUBTITLEBREAK — [epub] a `\\` in the title joins two words in `dc:title`; 1
  - PANELPARBOXIMG — [post] images in a figure panel's `\parbox` (2 × 6 `\includegraphics[width=10.7mm]` joined by
    `\hfill`) grow to the panel width and stack, one per line, losing the grid (rendered with ar5iv.css 0.9.6; whether
    the fix is ours or ar5iv-css's is open); ar5iv issue 116 (2006.06676 Fig. 2c); 2
  - MINIPAGESQUEEZE — [post] side-by-side minipages (0.8 + 0.2`\linewidth`) in a list item: the right one shrinks to 16 px
    and its 118 px SVG becomes a sliver; ar5iv issue 181 (1411.6363); 2
  - SCALEBOXFO — [post] after PICFOLABEL (#1325), in script and scriptscript sizes only, suspected (AR5IVCHK5): `\scalebox{.7}`
    around a TikZ node scales the circle but not the foreignObject letter, which sits high (2001.07488 circled L/R in subscripts,
    ar5iv issue 30). Trigger `$X_{\tikz[baseline=(c.base)]\node[circle,draw,inner sep=.3pt](c){\scalebox{.7}{\tiny$\mathsf
    L$}};}$`; 1
  - MAKEBOXROTLABEL — [post] overpic's rotated label ("m items", `\rotatebox`) renders horizontal (1611.08097 S9.F4). ar5iv issue 361; 1
  - ZEROPICBARE — [xslt] a zero picture alone on its line of a panel row (`\\` before or after it, no picture beside
    it) is a bare flex item, which the browser sets at the edge of the 100% `ltx_flex_break`'s line, not at the middle
    where `\centering` puts it (hep-ph0106212 S4.F5, S4.F6: the "(a)"/"(b)" labels at x 812, not 443; 1011.3705
    ThmExa7.fig1 at x 75). Fix: a picture run alone on a row line becomes a cell of its own
    (`ltx_flex_cell ltx_flex_size_1`, `build_subfigure`); `svg.rs` `panel_row_line` then sees no flex item; 2
  - XYBLOCKCENTRE — [css] an `\xy` object beside a `\txt{one\\ longer second line\\ two}` or a `minipage` holding a display is
    not centred on the block: `\xy (0,0)*{\begin{minipage}{3cm}words\[x=y\]more\end{minipage}};(40,0)*{r}\endxy`; synthetic; 2
  - XYPARBOXNOTE — [css] the mark of a `\footnote` in a `\parbox` object stands far right of its word:
    `\xy (0,0)*{\parbox{3cm}{word\footnote{the note} more}};(40,0)*{r}\endxy`; synthetic; 1
  - SCALESTACK — [css] `$\scalebox{0.7}{\shortstack{one\\two}}$` stands on its first line, TeX's on its last; 0
  - SPACESTRUTBOX — [css] space beside an invisible strut in a scaled box loses its width:
    `$a\scalebox{0.5}{\vphantom{X}\hspace{1cm}}b$` has no gap (TeX and MAIN1453: 14.2pt); 0
  - TEXTPHANTOMSHOWN — [css] `$a\scalebox{0.5}{\phantom{XXXX}}b$` prints the X's under LaTeXML.css; 0
  - PICRAISE — [post] `\put(x,y){\raisebox{8pt}{gg}}` in a picture is drawn unraised: post drops the `y` of the
    `<ltx:g y="8pt">`, and `\pic@raisebox` states the unraised size (sect13.rs; it needs `\raisebox`'s sizer). Fix both at
    once: with the sizer alone a `\makebox` around it moves the label wrongly. 23 of 1,323 papers with `picture` and
    `\raisebox`: hep-ph0003289, math-ph0211067, 1808.00088, 1605.07806; 2
  - PICMATHLOW — [post] a formula label in a picture (`$P_{i-1}$`) is drawn about 3.75px low under LaTeXML.css, from its
    `foreignObject`; before PICDEPTH too; 2
  - ACCENTWORD — [post] an accent whose character is unknown prints its role name "OVERACCENT" on the page (`F_{\mathaccent"7016 {S}}`,
    math0112286, 29 times; Perl prints the macron); 1
  - SVGLEFTOVER — [post] a document converted twice in its own directory reads the first run's image as its source: 321.2pt, then 240.9pt
    for an image from the TeX tree; a local EPS is replaced by its own raster. Never take a file our own run wrote as a source; 1
  - INSTALLRETRY — [post] on Windows `Staged::install` (`writer.rs`) does not try a refused rename again, so several
    processes that write one stylesheet into a folder may warn; `graphics.rs` `copy_file`'s failure is silent and the image
    keeps its source path. By reading (review of WINCOPY); 2
  - NOTENOID — [html] on the plain command line a `\marginpar` has no `xml:id`, so its note gets no button and opens only under a
    pointer; with the ar5iv profile every note has one; 1
  - MISSINGREFEMPTY — [post] a `\ref` to an undefined label renders empty ("(§ )") where pdflatex prints "??"
    (2505.01658); 1
  - TAGMINIPAGEBOX — [post] a `\tag{…}` holding `minipage[b][0pt][b]` boxes (each an empty labelled `{equation}` under
    `\usetagform{emptyTag}`) prints its numbers raised above the parentheses and comma, "( 2 , 3 )" over two lines, where
    the PDF prints "(2, 3)" on the line. Witness 2206.00364 (ar5iv issue 410, paper.tex:146-155; the references themselves
    resolve since #1195). Also the refs' tooltips read "In 4 Equation 4 4 , 5 Equation 5 5 …" (the tag's inner equations'
    text); 1
  - TUFTEMARGINCOL — [css] a tufte margin figure stands in the text column, centred, at the margin's width (144pt). A real
    margin column needs a grid with a second column in both stylesheets, the notes open in it, and a rule for narrow
    screens; `ltx_marginfigure`/`ltx_margintable` are the hooks; 5
  - NOTEMATHMARK — [post] `{\renewcommand\thefootnote{$\dagger$}\footnote{x}}` shows its mark twice in HTML, "† †"; 1
  - XSLTDEPTH — [post] about 340 nested elements end in an XSLT Fatal without a page (1611.01815 2206.11991
    1207.0069), as in Perl: fewer template levels per element, never a higher limit; 3
  - SITEHREF — [post] a link to a page with `#`, `?` or `%` in its file name, or `:` in its first part, is dead: CrossRef escapes only
    a space and non-ASCII letters (`a b#c?e%41.html` gives `href="a%20b#c?e%41.html"`); main has it with `--split`; 1
  - EPUBXREF — [post] two EPUBs that share a `--dbfile` link to each other's pages (`b.xhtml#S1`), which are not in their own package; 1
  - NOMENSITE — [post] the nomenclature entries of several documents of a site share the keys `GLOSSARY:nomenclature:nomencl.N`, so a
    printed list keeps its own document's and drops others without a Warning: `site_db/view.rs` `settle` should name them per
    document, the `key` in the stored phrases too; explicit `glossaries` labels stay shared; 2
  - SITETYPENAME — [post] `\cref` and `\autoref` to another document of a site print that document's words for the type ("section 2"
    where this document says `\crefname{section}{Sect.}{Sects.}`), and a `\cref` list over two documents is not grouped ("Sect. 1 and
    section 2", TeX "Sects. 1 and 2"; 2508.18808 has 74 `\cref` into two others). The reading document's names must reach post, and
    `settle_cref_lists` (core) move there; without cleveref in the other document only the number is printed, and without hyperref there `\autoref` to an equation
    prints "1 One", the section's title (TeX "Equation 1.1"); 2
  - XRCOPYNUMBER — [post] without `--dbfile`, a label the document holds itself and an `.aux` holds too prints the `.aux` number in
    the contents (9) and the page's in the heading (2): `settle_copies` runs only in a site; 1
  - BIBLINEAGE — [post] a name's Jr part is not in the printed entry: `Smith, Jr., John` gives "John Smith" (bibtex "John Smith, Jr."), and
    `de\,Vries, Cor P.` of 2603.21727 loses its surname; 1
  - NEGSCRIPT — [post] a `\!` after a script takes the space of an operator beside it, no more (2605.01755 `l_i\!\Bigl(`,
    `x_i\!\!\!\!=y_i`); it belongs outside the script. One at the edge of a list is dropped too (`\!x`, `-\!x`), in
    papers of 499 first/last: a display or an aligned cell 39/28, an array's cell 22/6, prose 11/12, a script 29/7, a
    fraction 4/3, a radical 4/1, under a bar 6/3; mostly 1.67pt; 1
  - CDOTNORM — [post] `\|\cdot\|` sets the dot without space; the PDF has 0.222em on each side, as for any sign between
    two ordinary symbols (1312.0020, 2309.15953); 1
  - EPSBLUR — [post] an EPS (or a PDF drawn as a PNG) is rendered at its natural size and enlarged by the page: 2212.03497 Fig. 1, a
    97 bp wide EPS shown 666 px wide, is blurred, and since POSTIMG it is no longer replaced by the author's SVG twin (which showed
    other content, cut). Render at the display size; RED `graphics-post/raster_render_keeps_its_density_size_red.tex`; 1
  - SPECIALDPI — [post] `\special{psfile=x.eps}` shown by an `x.jpg` that states 1 dpi (cond-mat0201163) is now 268 px, not 19,296, but
    no Warning says its resolution was ignored: the engine, which gives it, never measures such a graphic; 1
  - SVGFIRSTTURN — [post] `\includesvg[angle=90]{x}` and `\includegraphics[trim=…]{x.svg}` show the SVG unturned and uncut inside a turned or
    cut box; `Graphics::frame_svg`, which cuts and turns a stand-in, could draw them too; 1
  - FIGCENTERLINECSS — [css] images straight in an `ltx_inline-block` (a `\centerline{\vbox{\hbox{A B}\hbox{A B}}}` grid) are stacked by ar5iv.css, whose
    `.ltx_graphics` is a block; LaTeXML.css sets them in rows, as the XML has them (0812.3162 Fig. 2: 3 rows of 2 drawn as 6 rows); 1
  - FIGROWNARROW — [css] a row of seven small images is wider than a 390 px window and does not wrap (2605.25426 Fig. 8);
    `\scalebox`ed photos drawn too large overlap in their row (2307.12917 Fig. 4); 1
  - EPUBCREATORS — [epub] the package file names no `dc:creator` (LaTeXML issue 1947; `manifest/epub.rs`); 1
  - PARBOXTEXTCENTRED — [css] LaTeXML.css centres the lines of a centred `\parbox` or `{screen}`, TeX justifies them;
    ar5iv.css is right for a `\parbox` (2308.02720; with BOXPLACE); 1
  - ITEMBOXTITLE — [post] ascmac's `{itembox}` title is an `ltx:note role="itembox-title"`, which HTML hides behind a
    `†` mark; the PDF prints it on the frame (2401.10137 Fig. 3 and 5, 2402.10627, 2502.04706). In a display formula
    two titles stand together after it; 1
  - LONEPANELSIZE — [css] the last panel of a gallery with a short last row is drawn larger than its equals, though each states the same
    `panelwidth`: its cell is `ltx_flex_size_1`, and neither ar5iv.css nor LaTeXML.css sizes a gallery's panels by `--ltx-panel-width`.
    Any class: three `0.2\textwidth` subfigures in `[twocolumn]{article}` or IEEEtran; 2602.18130 Fig. 3 (the PDF: two and one,
    equal); 2
  - CITESIZE — [post] a `<bibref>` in a smaller text carries no size: in an 8bp sn-jnl table the brackets of `[31]` shrink, its number does
    not (2305.07366 Table 2; any class's `\footnotesize` table); 1
  - GECKOGAP — [html] Firefox adds 0.167em where an invisible operator stands beside an upright identifier
    (`2\,\mathrm{V}`); a stylesheet rule for multi-letter `mi` or an `<mspace>` cures it; 1
  - NOTEMARKMATH — [post] a note whose mark is a formula shows it twice in the page: `\def\thefootnote{$\dagger$}` gives the button "† †",
    `$^{a}b$` gives "b a ba" (the text of the `ltx:Math` and of its MathML are both taken); a lone script, `$^{\dagger}$`, is right; 1
  - SPANCOLSPAN — [xslt] a table written as `<span>`s (in a note, or in a font command with text beside its box) loses the
    columns a cell spans, as CSS tables have no `colspan`: the next cell slides left. A `{tabbing}` in a `\parbox` in
    `\emph` loses its indents (hep-ph0006035 is written so, but right), as does any `\multicolumn` there; write the
    columns passed as empty cells (LaTeXML-tabular-xhtml.xsl:155-161); 1
  - FIGCELLTABLEFONT — [css] ar5iv.css drops the scale of a `\resizebox`ed table but keeps the font its source states
    (`\fontsize`, 2.49 times the text), so the table is wider than its panel; 2110.02178 S2.F3, S4.F6; 1
  - FIGWRAPLIST — [css] under LaTeXML.css a list beside a wrap float overprints the float's image; 2102.06571 S1.F1; 1
  - FIGPICPAIR — [css] a `{picture}` that holds an image, beside a plain image: on a phone the picture shrinks to the column and
    its neighbour does not (358 and 126px at 390; the PDF sets two equal boxes); 1304.1807 S3.F4; 1
  - FIGNARROWMATH — [css] a formula wider than its narrow panel above 40rem makes the figure scroll by 24px under ar5iv.css
    (`minipage` of .1); 1805.05344 S5.F10; 1
  - FIGCUTABOVE — [css] a mark set 36px above a table of a figure by a negative kern is cut by the figure's scroller under
    ar5iv.css; 2211.14308 A9.F3; 1
  - FIGPREVIEWEDGE — [css] a note's hover preview at the foot of the window covers a mark there (a click then misses), is cut at
    the top when longer than the window, and stands by its mark inside a kept transform; 1
  - FIGTRANSFORMABOVE — [css] under LaTeXML.css a table with a kept transform (`\resizebox`) stands above its float and
    overprints what precedes it or its caption, as before; 2006.06676 S4.F11, 2006.14978 A8.T8, 2609.34318 S5.T1, 2307.05784
    Table 6; 2
  - FIGSCALEDTABLEUP — [css] under LaTeXML.css a scaled table of images stands above its figure (7 of 193); see
    FIGTRANSFORMABOVE; 1
  - ALGNUMBERALONE — [post] a formula wider than the row it stands in drops below its step's number and indentation: about 10
    of 1,000 numbered steps at 390 px, and in wrapped floats at 1280 (1605.07571 line 5, 2004.14180 line 6); cure: the
    number and the leading spaces in one element outside the line's flow; 1
  - ALGNUMBERAWAY — [post] five numbers stand away from their steps at every width (1710.11098), and an `lstlisting` inside
    a step stands beside it, not below; 1
  - ALIGNCHARCLASS — [html] a dcolumn cell's `align="char:±"` is the schema's value (`LaTeXML-tabular.rnc:124`) and the
    stylesheet reads the character from it (`LaTeXML-tabular-xhtml.xsl:165-167`), but `LaTeXML-common.xsl:575`
    `f:class-pref('ltx_align_',@align)` writes `ltx_align_char:±` or two tokens: there it should be `ltx_align_char`
    for a value starting `char:`; schema audit; 1
  - CLASSPREFAUXCLEAN — [html] the stylesheet's `f:class-pref-aux` (`LaTeXML-common.xsl:175-190`, called at :566-587 and
    `LaTeXML-webpage-xhtml.xsl:609-647`) prefixes an attribute value verbatim: `lists="toc@chapters@1"` (titletoc's
    partial lists, `titletoc_sty.rs:128-134`, matched by name against `inlist`), a glossary type
    (`glossaries_sty.rs:556`) and `role="label=e1"` are legitimate XML values and give `ltx_list_toc@chapters@1`,
    `ltx_role_label=e1`. The function should keep letters and digits as `cleaners::class_token` does (XSLT 1.0: a
    `translate()` over ASCII punctuation); schema audit, issues 1687/1688; 2
  - UNDEFINEDCLASS — [html] `class="undefined"` on `ltx:ERROR` (`state.rs:2287`, `document.rs:8246`; Perl `State.pm:550`) →
    `ltx_undefined` (#1664: an undefined macro in math text gives `mtext class="undefined"`); read by `titlepage_layout.rs:200`
    and `frontmatter/observer/emitter/dom.rs:203`; a wide golden move that waits for the owner; 2
  - LSTLANGCLASS — [html] `ltx_lst_language_<lang>` (`listings_sty.rs`) takes a minted lexer string verbatim
    (`problog.py:ProbLogLexer -x` gives two tokens): through `class_token`; schema audit; 1
  - CANCELCSS — [css] no sheet selects `ltx_cancel_up` / `ltx_cancel_down`: a struck text shows the browser's level
    line-through for `\cancel`, `\bcancel` and `\xcancel` alike (as before the rename; the math half is MENC); 1
  - MUTOOLPNG — [post] `cmyk_jpeg_pdf_svg_carries_no_cmyk_jpeg` (`latexml_post/src/graphics.rs`): mutool 1.25.1
    writes the CMYK JPEG as PNG; assert only where a JPEG is kept, else skip visibly; `NEXT_TESTTIDY`; 1
  - FIGFIXEDROW — [css] a row of images of fixed widths states no column, so the images stack on a phone (1003.5820
    Figs. 6, 7); 1
  - FIGSAMEPDF — [post] one PDF included at several sizes is shown at one size (`width="294"` drawn about 59 px
    wide); cause not found; 1
  - FIGODDLAST — [css] an odd last image under a row of two stands at twice the others' size (1902.04931 Fig. 4,
    2206.05901, 2101.04647); 1
  - FRAMETHEOREM — [css] a `{theorem}` or `{proof}` in a drawn frame runs into the text around it; HSSBOX first; 1
  - ALGIMAGEPHONE — [css] an image beside an algorithm in one figure does not show at 390 px under ar5iv.css; 1
  - LXMLCSSPHONEROW — [css] LaTeXML.css's phone rules treat a scaled image (`.ltx_transformed_outer`) as a thing that
    cannot shrink, so rows of them break (1801.09240 S2.F4, 2202.03884 S3.F2), and its galleries divide lengths a
    browser may not divide (`@property`, as ar5iv-css #136); 1
  - FIGCSSREST — [css] ar5iv.css: a 4 mm icon in a `p`/`m`/`X` column fills the column; labels over images misplaced
    (1906.04707 S5.F10); a caption formula leaves one panel alone on a phone (1506.05333 S2.F1); an image wider
    than its panel is squeezed (1902.01922 S2.F1); a matrix's `min-width` holds in print; 3

## 15. Input, loader and command line

Command-line options, file lookup and the loader, paths, caches and temporary files, the Lua bridge, render workers, Windows I/O.

  - AT — AutoTeX emulation (the main file, supplements); 5
  - SHIPPEDPKGSCAN — dependency scans still made before a copy is read: `shipped_class.rs` `require_shipped_packages`
    (~213, it chooses the binding's defaults) and `require_package`'s after a raw read (content.rs ~4215, a near no-op
    by the executed-set gate ~4828). Perl never scans a file it reads (Package.pm:2696, :2732); sn-jnl and optica follow
    TeX's order since REGFIXU (OD #1130); 3
  - FUPA — (DG 2026-11-20) the loader follow-ups of #945 and #947. A user `.rhai` for a name reached on the provides route
    (PROVROUTE: the paper ships `mylipics.cls` with `\ProvidesClass{lipics-v2021}`) still has the renamed copy read after it
    (`loading_for_a_provides_route`, `content.rs`, never asks `state::local_binding_file`); `\IfFileExists{mypkg.sty}` with only a
    user `mypkg.sty.rhai` answers false (`binding_counts_as_file`), where Perl's `FindFile` finds any `.ltxml` in the search
    paths; `DeferredNote` state unit tests (an empty load, log then decline, `catch_unwind` inside a printed and an unprinted
    note, silenced notes); a dispatcher that logs and then declines leaves a phantom `(Loading X... )` (Perl's `FindFile` runs
    before `ProgressSpinup`); a `.tex` binding's note names the raw file (`(Loading epsf.tex... )`); 3
  - MSCINFER-DATE — arXiv single-file sources arrive undated (an unzip-restored "no time" entry reads as 1980 and is
    dropped below 1991, `source_date.rs`), so the era rule seldom applies and the corpus takes DG's oldest-edition
    fallback (2026-11-26): math9909024 → 1991, hep-th0307062 → 1991 (its era's 2000), 1504.02453 → 2000 (its era's
    2010); `source_date` should treat a 1980 zip entry as undated rather than rely on the 1991 floor; 2
  - OPTGUARDS — (same) exhaustive option transfers (no `..Default::default()` between option structs) and a
    `cluster_cli` effect table with one row per `--long` option or a named exemption; 3
  - OPTPREFIX — (same) Getopt::Long's unique-prefix abbreviations (`--destin` for `--destination`) through clap's
    `infer_long_args`; 1
  - OPTMISSING — Perl options we reject (probe 2026-11-24: `latexml_oxide --<name>` → "unexpected argument", 49 names
    with negations), by group. Post toggles: `--crossref`, `--scan`, `--index`, `--permutedindex`, `--splitindex`,
    `--splitbibliography`, `--validate`, `--omitdoctype`, `--graphicsmap`, `--svg`, `--pictureimages`, `--mathimages`,
    `--mathsvg`, `--mathimagemagnification`, `--linelength`, `--parallelmath`, `--openmath`/`--om`. Input and output:
    `--bibliography`, `--tex`, `--box`, `--output` (Perl's alias of `--dest`), `--parse=<grammar>`, `--profile`
    (latexmlc's presets), `--VERSION`. Persistent object DB: `--dbfile`, `--prescan` (on demand, DG 2026-11-24).
    latexmls's daemon options (`--mode`, `--port`, `--address`, `--expire`, `--autoflush`, `--cache_key`, `--base`):
    out of scope (our server is the LSP), say so in the docs. Decide per group: wire, alias, or reject with a pointer; 5
  - CLIFORMATS — `--format`: the core's `OutputFormat::TeX`/`Box` (`converter.rs:983-1006`) is unreachable from the
    CLI (Perl's `--tex`/`--box`; a `.tex`/`.box` `--dest` makes Perl infer the format, where we write XML into
    `o.tex`); html4 and jats (their sheets are embedded, `xslt.rs:1006-1015`); `--xml` and `--format` are not
    last-wins; 3
  - CLIPOSTDEF — an explicit `--post` turns pMML on for non-HTML formats (latexmlpost's default, not latexmlc's), and
    `--split` implies post (Perl's splitxml writes the split XML without post): align with Perl or record each in OD
    (OD #1093's math-format model stays, DG 2026-11-24); 1
  - CLIPATHPI — `--path`: we never emit `<?latexml searchpaths?>` (`INCLUDE_PATH_PIS` set at `state.rs:912`, never read)
    and post's `PostDocument` gets only the source directory, so post-time lookups (graphics, bibliographies) ignore
    `--path`, which Perl passes on; 3
  - LSPOPTS — `--server` (the LSP) silently ignores every other option (`--preload`, `--path`, `--nocomments`, …):
    honour the conversion options in the server's per-document settings, or reject them as a usage error; 3
  - CLINITS — small CLI items: `--source` silently wins over positionals (warn); several positionals join into one
    document (Rust-only; document it); telemetry's `timeout_s` is always 0 (`telemetry.rs:143`, `set_timeout_s` never
    called) and its `git_sha` (from `latexml_core/build.rs`) can differ from `--version`'s revision;
    `resolve_max_memory` runs three times (its Debug line twice under `-v`); `--inputencoding` survives `utf8.def`
    here (`utf8_def.rs:297-300`) where Perl's resets it (low impact); 3
  - CLITIMEOUTGRACE — (CHECKTIMEOUT review; DG D-32 shipped the timing dependence documented) the `latexml_oxide` CLI arms its
    watchdog (`latexml_oxide.rs` ~:1240) before archive unpacking and engine startup and sets the cooperative deadline after them
    (~:1556), so its timeout ends in the graceful `Fatal:Timeout:Convert` (exit 1) only when startup took under about a 100 ms poll,
    else in the watchdog's exit 124. Fix: record the arm instant and pass it to the cooperative deadline; the exit code a caller
    sees changes (DG call). Also: the graceful path writes an XML holding only the declaration, the text before the loop lost; 2
  - DUMPCODEGENSKIP — (ODR6 open question 5) `dump_codegen.rs` keeps the old, broader skip list (codegen path only);
    align it with `dump_reader.rs`'s five; 1
  - INCSTYSKIPDROP — (WRCLINC #1125, infrastructure) drop the dump apply's `INCLUDE_STYLES` and
    `INTERPRETING_DEFINITIONS` skips (OD #449) once every dump in use is rebuilt after v0.8.1 ships: the user format
    cache is keyed by the executable's SHA-256 and release dumps are built by their own code, so only a hand-set
    `LATEXML_DUMP_DIR` (the fleet, `tenv.sh`) or a checkout's `resources/dumps` (never rebuilt on its own; the fleet
    checkout's) can still hold an older dump; 1
  - NOTEX-L3BACKEND-ERA — [io] the backend-load gate (`latex_constructs/sect02.rs`) knows only the file names expl3 has
    used since 2020-09 (`l3backend-pdftex.def`, `l3backend-dvips.def`); on an older tree (TL 2019, Ubuntu 20.04's) PDF
    mode loaded `l3backend-pdfmode.def`, so the gate would skip a load the tree can serve and expl3 colour/PDF code
    would err. Fix: gate on a tree being present at all (`find_file("expl3-code.tex")`, as `expl3_layer()` checks), or
    also accept `l3backend-pdfmode.def`. Suspected, no pre-2020-09 tree on this host; CI's oldest (TL 2021) and the
    embedded dump window postdate it; 1
  - WINSRCDIRSEP — [io] on Windows an `\includegraphics` raster's "too small image resolution ignored" Warning spells
    its path with `\` and the long name (`C:\Users\runneradmin\…\a.png`), a `\pdfximage` one with `/`
    (`C:/Users/…/x.png`): `SOURCEDIRECTORY` is `pathname::canonicalize(request).parent()` without
    `pathname::canonical` (core_interface.rs:1231-1242, :1287), and image.rs:1557 `resolve_candidate` joins with
    `PathBuf::join`, not `pathname::concat` (pathname.rs:787). Only the message's spelling differs (sizes and the
    once-per-file key agree); the PATHAPI rule is `/` at the string layer. Fix shape: `canonical` the source directory
    and `concat` the candidate, checking Linux `./` paths (the `Gin_image_read:` key) stay byte-identical. CI Windows
    log 2026-12-10, perfect_kernel_batchimgonedpi; 1
  - PGFSHIPPED — [loader] a paper shipping its own pgf 1.18 (2007): our `\use@@tikzlibrary` (tikz_sty.rs, Perl
    tikz.sty.ltxml:36-56) loads TL 2025's `tikzlibrary<lib>` before the shipped `pgflibrarytikz<lib>`
    (tikz.code.tex:3594-3609 of the shipped copy), so `\usepgfmodule`/`\tikzset` are undefined on the old core and
    "Dimension too large" follows (0801.4037, pgflibrarydecorations.shapes.code.tex:402; none of pdflatex's 9 `!` from
    pgf). One paper in the scan; LONG_TAIL candidate; 1
  - RAWS — On-disk raw-class dependency-scan RED; 1
  - PARANOIDPATHROOT — [io] (confinement review) under `--paranoid-input --path=X`, a source directory whose main file
    links into X is `Fatal:invalid:no_tex_source` although X is a root: main-file detection judges against the source
    folder only (OXIDIZED_DESIGN_DIVERGENCES #1183's wording). Align detection with the conversion's roots, or keep the
    safe side — DG; 1
  - PARANOIDLINT — [io] (confinement review) widen `tools/lint_fs_reads.sh`'s patterns to the spellings the round-4b
    review listed (method references, `PathBuf::` and aliased paths, UFCS `<…>::`, raw identifiers, `.is_symlink()`, a
    one-line `#[cfg(test)]` module, compiled `src/**/tests/`), each with a bite test; 0 live sites; 1
  - RENDERPID — `render_workers.rs` (the first-death kill) and `try_kill_registered_children` kill by raw pid: between the drain
    thread's `wait()` and `is_finished()` the pid is free and could be reused (a microsecond window, now on every abandoned
    fleet); signal through a pidfd opened at spawn. Also a child whose drain thread fails to spawn is killed and dropped unwaited,
    a zombie until the parent exits; 1
  - ENVCONSIST — the environment-variable inventory (docs/ENVIRONMENT.md) found inconsistent parsing: six flag conventions
    (presence: `LATEXML_NODUMP=0` still skips the dumps; exactly `1`; `1|true|yes`; `0` disables; clap bool;
    `LATEXML_POST_STREAM_SPLIT` any-non-0 forces on); `SOURCE_DATE_EPOCH` parsed as i64 (`tex_job.rs:17`, `identity.rs:64`) and
    u64 (`bin/latexml_oxide.rs:1829,2148`, `epub.rs:583`); `NO_COLOR` empty counts as set (`logger.rs:32`); uncached hot-path
    reads (`LATEXML_MARPA_ASF_AUDIT` 6× per ambiguous formula, `parser.rs:2534-2863`; `LXML_TRACE_NODE_BOXES` per child,
    `document.rs:5509`); no-op `rerun-if-env-changed` for run-time dump variables (`latexml_engine/build.rs:326-328`); two git-sha
    inputs (`LATEXML_GIT_SHA` vs `LATEXML_GIT_SHA_OVERRIDE`); cache-home resolution differs (`graphics_cache.rs:157` has no
    `USERPROFILE` fallback); `LATEXML_RENDER_JOBS` ≥ 2 outside the `latexml_oxide` binary re-execs `current_exe()` as a render
    worker that only that binary serves (`render_workers.rs:493,611`; inferred, not run); `KPSEWHICH` not honoured by our own
    kpsewhich probes (`pathname.rs:377,412`). Stale docs: PERFORMANCE.md says `LATEXML_TELEMETRY_OUT` truncates (it appends),
    `graphics.rs:1422` says 100 dpi (120). One convention per kind, documented in ENVIRONMENT.md; 1
  - CIMACNET — [io] (CIFILTER review, pre-existing) `.github/workflows/CI.yml` ~:86-88 and ~:912-913 call the
    `main`-push macOS run the net that catches what a PR's narrow filter let through, "at most one merge late". It is
    not: the workflow's `cancel-in-progress` group cancels a `main` run when the next merge lands, and the next run's
    path filter diffs only that newer merge, so after a docs-only second merge (a `main` push runs macOS for any other
    change) the first merge's macOS check waits for the daily `schedule` run. Fix: say so in both comments, or diff a
    `main` push against the last commit whose macOS run completed; 1
  - PATHAPI — (DG 2026-11-25, v0.8.1 only; main/v0.8.0 takes no refactor) one pathname API used everywhere, so a path bug is fixed
    in one file: helpers sized to the business needs and to Perl `Util/Pathname.pm`'s 25 operations (ours has 47 public functions,
    while ~24 `canonicalize(`, 3 `std::path::absolute`, 3 `current_dir()`, ~90 `.parent()` and ~210 `Path::new(` sit outside
    `pathname.rs`); two path families, lexical by default and resolved only for containment and identity, never compared across
    (the rc3 Windows 8.3 and rc4 macOS symlink bugs, KPE #1334); a raw-path-op ratchet test (counts outside `pathname.rs` only
    fall); migration by business area in byte-identical batches. Design study: `agent_reports/2026-11-25_PATHAPI_design_study.md`.
    Absorbs UTILDRY's path part and PATHFAMILY; 5
  - UTILDRY — shared helpers live in `latexml_core::util` and the whole workspace reuses them (DG ruling and standing
    refactor permission, 2026-11-24); paths first, through `util::pathname`. Rule: a path comparison takes both sides
    from one family, lexical vs lexical (Perl's naming and relative-URL semantics) or resolved vs resolved (where bytes
    land), never a fallback across them (`canonicalize(x).map_or_else(|_| absolute(x), …)`). Witness: the rc3 Windows
    release guards, fixed by `pathname::is_contained_resolved` in `Graphics::resolves_inside_site_or_dest`, guard
    `batchfix995_paths_spelled_through_a_link_keep_their_names`; on Unix `getcwd()` resolves links, so only absolute
    paths spelled through a link reproduce the class, and Windows tests run on PRs only as `cargo check`. Backlog:
    Gemini's U1–U3 study (GEMINI_ARCHIVE_2026-11-25.md L1309-1414): real-vs-lexical sites (`content.rs` 332/2502/2759,
    `title_page_check.rs` 1561-1591, `xslt.rs` 461/613/915, `post.rs` 952 `--sitedirectory`), Windows separator and
    drive-letter sites (`graphics_sty.rs` 633, `svg_sty.rs` 214, 12 `rsplit('/')` basenames), then byte-identical
    DRY steps (`radix`, hex, whitespace collapse, `Staged` into `util::fs`, XML escaping, number formatting), A/B-gated
    where output can move. Each path fix needs a red test first (Windows CI dispatch or a Unix link test). Done on int: F4, the drive-letter sites (`graphics_sty.rs`, `svg_sty.rs` ask
    `pathname::is_absolute`; guard `perfect_kernel_batch79g::an_absolute_graphics_path_is_searched_as_written`, red only
    on Windows). Next (Gemini 2026-11-25 06:59): `converter.rs:399` `outside_the_tree` misses `C:/…` and drive-relative
    `C:foo` on Windows (one `pathname` helper testing `Component::Prefix | RootDir | ParentDir`), `xslt.rs:664`
    (defensive); 3
  - LUAERRSEV2 — answer C modules, network libraries and `package.loadlib` with lualatex `-no-shell-escape`'s values and a `W`
    frame (`loadlib` → no value; `require` of a C module/network library → `false, msg`; `luatex-core.lua` L195-200); decide how
    `G` engine gaps rank once chunk runtime errors are ruled; and a chunk with a `W` then an uncaught `D` logs two Errors (the `D`
    and the escalation) — skip the escalation when a `D` already flags the chunk; 1
  - CORTEXPOOL — `cortex_worker --pool-size` threads are pericortex `thread::spawn` threads (≈2 MiB stack, not the
    256 MiB of `cortex_worker.rs:~1855`, and without its 5M pushback thread-local, :~1858); `--limit` counts per
    thread (N × limit tasks per process); `--path` is appended after the source directory though its help says
    prepended (`cortex_worker.rs:384-385`), and post gets no search paths. The fleet runs pool 1, so no fleet effect; 3
  - NODUMPPOSTWARN — [io] (test portability, found 2026-11-29) without `LATEXML_DUMP_DIR` and the gates' TeX Live env,
    `perfect_kernel_batch56::biber_bib_percent_comments_keep_the_entry` fails: its post step (`--whatsin=xml`) warns
    `Binding-load re-entrance for 'LaTeX.pool'`; it passes with TL 2025 and the prebuilt dumps. Decide whether the
    no-dump path really re-enters LaTeX.pool (a defect) or the test needs the dump env (skip it visibly otherwise); 1
  - MINTLGUARDS — [io] (MWESKIP writer and review, portability) many class and package guards load packages a minimal
    TeX Live (scheme-basic) lacks without declaring a requirement, so they fail rather than skip there (DG's
    portable-tests rule). Find them with a one-off run on a scheme-basic container, or a minimal-TeX-Live CI job, and
    give each a `check_requirements` skip; 3
  - MWESKIPROWS — [io] (MWESKIP review) a multi-row guard table skips whole without mwe (fmmarks `PURE` 21 rows with 1
    needing mwe; psf1 `ROWS` 8 with 1; gemini's animate; paranoidin's multi-part tests); a per-row `needs` skip keeps
    the other rows running on a minimal TeX Live; the `#[ignore]`d RED twin (`perfect_kernel_batchfmmarks.rs:1420`) runs
    the PURE table unguarded (review N4); 1
  - SUBPKGSIBLING — [loader] a package loaded by one standalone child is undefined for its sibling (`_loaded` is global, the
    macros die with the child's group): 5 Fatals (2605.07736, 2504.14380, 2312.12547, 2611.25850, 2512.08749); 137 sampled
    papers use `standalone`; touches OXIDIZED_DESIGN #65; 3
  - CLASSPREFIX — [loader] a class answered by a binding with a shorter name (`aamm` by `aa`, `spieman` by `spie`) keeps
    that binding when its own file fails the identity test; 2
  - PSJUNKHEAD — [io] (D4 UNITS advisor check, a narrow regression of D4 UNITS) a PostScript file whose first byte is a
    Ctrl-D (`\004%!PS`, as Windows printer drivers write) is not recognised by `image::graphic_content`
    (`is_postscript_head`): under a name post does not know (`figx.pstex` with `\DeclareGraphicsRule{.pstex}{eps}{*}{}`,
    `scale=0.5`, a 200x100 bp box) the `<img>` is 222x112 where base gave 167x84 and the box is 133x67; under `.eps` the
    extension fallback is right (134x67). Pre-existing beside it: a junk-led `.eps` (a Ctrl-D or blank lines first) has
    an engine box of 0pt on base and head, where `\Gread@eps` scans every line for its `%%BoundingBox`
    (graphics.sty:365-399). Fix both together: accept a leading Ctrl-D in `is_postscript_head` and read the box as
    `\Gread@eps` does; synthetic (no witness); 3
  - OWNEXACT — [loader] a paper's own file that declares the very name of the TeX Live file our binding is for is still answered by the
    binding: `\ProvidesPackage{units}` with 28 commands, none of units.sty's, 101 Errors and a Fatal (1507.01872, 1210.0342, 0802.3014,
    math0107004); names alone cannot tell it, a genuine old biblatex.sty shares none either (1405.2249, 1306.4853); 5
  - MAINSUPPBBL — [io] 1411.4334 converts its supplement, the only one of the tied files with a `.bbl`; 1
  - FIFOSTY — [io] a FIFO named like a requested `.sty` holds the conversion until its timeout; 1
  - OWNFILEREST — [io] shapes no scanned paper has (6,579 files): the main-file pick skips every `\input` after a
    `\begin{comment}` or `{verbatim}` that a definition or a `\verb` holds, and ends a `{comment}` at an `\end{comment}` inside
    a line (`main_tex/ties.rs` `split_unread`); `SI.tex` beside `manuscript.tex` wins when its title does not say what it is
    (`drop_supplements`); a class that loads the bound file through a shipped base, or only between `\iffalse` and `\fi`,
    counts as a copy (`own_file.rs`). Probes in REV_OWNFILEr1; 1
  - CLIREFUSE — [cli] accepted here, refused by Perl (Config.pm:489-513, 550): `--split` without `--dest`, an unknown destination
    extension; checked although unused: `--splitnaming` and `--splitat` under `--nopost`; graphics stay on without a destination; 1
  - WINEXIT (Windows) — `watchdog::exit_now` is `_exit` on Unix only; on Windows it is `std::process::exit`, which runs
    thread-local destructors and flushes stdout, the hazard `_exit` avoids on Unix (libxml2's `.fini_array` under a running render
    thread, ELF-specific). A breach under a stuck thread could hang a Windows run. `TerminateProcess(GetCurrentProcess(), code)`
    is the equivalent (windows-sys, at the OS boundary); guard `watchdog::tests::a_breach_ends_the_process_without_exit_handlers`
    checks the destructor only on Unix; 1
  - TEMPSWEEP (DG 2026-11-22) — an abandoned render fleet leaves pid-tagged staging temps in the output: the stop-at-first-death
    loop (`render_workers.rs:682`, `kill_pid(pid, false)`) SIGKILLs the other workers mid- graphics, so they never remove their
    registered paths and their mutool/pdftocairo/gs children survive. Probe: a 73-page `--split` with 9,000 math copies in section
    1 and 10 tikz PDFs per later section, `--max-memory=1400`, graphics cache off: 6 hidden
    `..f_N_0.tmp.<pid>.5.svg.<pid>-3.mutool_svg/` dirs; the base before #973 left 0; pages byte-identical. Fix: workers as
    process-group leaders (`CommandExt::process_group(0)`) killed as a group, a parent sweep of the killed pids' staging names on
    abandon (output and graphics cache; matcher built from `unique_staging_tag`), and `install_panic_sweep` before the worker-mode
    return (`bin/latexml_oxide.rs:799/803`, maxperf `panic=abort`). Supersedes GFXTEMPS' "lever" line; ImageMagick's PNG `date:*`
    chunks make raster bytes differ run to run (was GFXTEMPS); 2
  - TMPFILESREST — the intermediate-files inventory's defects (2026-11-24, from an Explore sweep; verify each before fixing; the
    page is `docs/INTERMEDIATE_FILES.md`): (c) never pruned: the unpacked embedded dumps
    (`$TMPDIR/latexml-oxide-dumps-<hash>-<uid>/`, one per build) and the Lua preludes (one per hash), beside FMTCACHE-PRUNE's
    format cache; (d) name races: the embedded dumps' `.tmp.<pid>` is shared by a process's threads and opened truncating
    (`embedded_dumps.rs:200-218`), the post handoff is named by pid only (`post.rs:~692`; two in-process conversions into one
    directory collide), `.fonts.eps` by nanoseconds only (`postscript_fonts.rs:205`), and the format build's `set_current_dir`
    moves every thread's relative paths (`format_dumps.rs:527`, `:557`); (f) the source directory is written (streaming spill, the
    writability probe, Lua `io.open`), against the note at `virtual_files.rs:7-9`; (g) final outputs are written in place, not
    staged (`pack.rs:82`, `:142`; `writer.rs:~410`), so a crash leaves a truncated output (no paper known for any; (a), (b), (e)
    were LOGFILE, #1642); 3
  - DIRPKGTWICE — [loader] `\usepackage{style/pkg}` leaves `\ver@pkg.sty` undefined (latex.ltx:18481-18486 sets both names),
    so a later `\RequirePackage{pkg}` reads the file again: 115 Errors for a forest.sty copy in a folder with
    `[linguistics]`; no census paper; 2
  - SUBPREPKG — [loader] under standalone's `[subpreambles=true]` a package that one sub-file loads is gone in the next
    (2202.06749, Fatal; six of 30,000 papers use the option); 2
  - OWNCITEAUX — [loader] a paper's own `cite.sty` that prints `\csname b@key\endcsname`, which TeX fills from the `.aux`, prints "?"
    (astro-ph0502317, 178 Warnings; its 22 `\cite` links stay); 1
  - PARANOIDDOTS — [io] (confinement review) a source named through `..` that leads back under the working directory
    (`--paranoid-input ./cw/../l3/one.tex`, or `../w/l3/one.tex` from `w`) gives `Error:missing_file` and an empty page;
    without the flag `../w/l3/one.tex` converts; 1
  - SERVERPARANOID — [cli] (confinement review) `latexml_oxide --server --paranoid-input` ignores the flag without saying
    so (`bin/latexml_oxide.rs`, the server starts before the confinement is set up); 1
  - RHAIFILECONTENTS — [io] (confinement review) not confined, or confined with `--path=.`, a `.rhai` the document itself
    writes (`filecontents*`, `\openout`) is chosen as the binding and fails: `Error loading binding … No such file`; 1
  - CWDSCRIPTHIDES — [io] (confinement review) confined, a `pa.sty.rhai` in a working directory that is not a folder of
    the conversion hides the TeX tree's script of that name (kpathsea finds `.` first): only `Warning:missing_file` for
    `pa`; a relative `--preload=o2/z.sty` given in such a directory is not named either; 1
  - LUAORPHAN — [Lua bridge] a texlua child outlives a converter ended by SIGKILL (the kernel's OOM killer) until its
    running chunk ends; the socket's end stops an idle one. `PR_SET_PDEATHSIG` needs `pre_exec`, which is `unsafe`; 1
  - LUAOSBOX — [Lua bridge] defence in depth (OD #1081): an operating-system sandbox of the texlua child: Linux Landlock
    (read texmf and the source, write the job directory) + seccomp (no execve/fork/socket), a macOS sandbox-exec
    profile, a Windows Job object (no child processes) + a restricted token; 5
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
  - RESETSIBLINGS — [daemon] per-conversion stores that no reset clears, by reading: `common/font/coverage.rs`
    `COVERAGE_CACHE`, `FONT_INDEX`, `FAMILY_INDEX` (path-keyed: stale only when two papers ship different fonts at one
    path) and `stomach.rs` `PARAGRAPH_COUNT`. Confirm with two conversions on one thread; 1
  - INPUTINGROUP — a bound file first `\input` inside a group in a package: `\begingroup\input pst-node.tex \endgroup`
    then `\usepackage{pst-node}` (or a second `\input pst-node.tex`) and `\fnode`, `\cnode`, `\ncline`. latex 0 `!` (the
    file's own guard is local, so TeX reads it again after the group); ours 3 Errors `undefined`, before PSTNODETWICE
    too: our loaded flag is global while the raw definitions are local. No paper known; 1
  - RELOADABLEONCE — a binding whose inner raw read is reloadable (pgfkeys.code.tex, pgfmath.code.tex) reads its raw file
    once since PSTNODETWICE where TeX reads it at every `\input` from a package: a document's OWN file of that name that
    counts its reads prints 1 where latex prints 2. TeX Live's real files give byte-identical output. No paper known; 1
  - OWNBOUNDNAME — a document's own `epsf.tex`, `pst-node.tex` or `harvmac.tex` holding text, `\input` in the body, is
    never read: the binding answers for the name, where latex prints the file each time (Perl alike; before
    PSTNODETWICE too). From a package an own `mssymb.tex` or `xypic.tex` is likewise never read. No paper known; 1
  - DUMPTIMEOUT — [io] `a_dump_built_from_another_tree_is_not_used` (`dump_gate_init.rs`) needs a limit that follows
    the measured build time; `NEXT_TESTTIDY`; 1
  - UNDECL8BITENC — [io] a non-UTF-8 source with no inputenc decodes its bytes as Latin-1, not as the current font
    encoding's slots (babel russian → T2A, whose 0xC0-0xFF order is cp1251), so a cp1251 article is mojibake; TL 2025
    pdflatex stops on it ("Invalid UTF-8 byte"), TeX of the paper's era printed Cyrillic; ar5iv issue 91 (1412.6757); 2

## 16. Performance and memory

Instruction-count and memory levers with byte-identical output.

  - ARENANITS — (FIX1011 review nits, post-merge) `latexml_oxide.rs:665/936` a caught-and-recovered panic leaves
    `PANIC_LINE` set, so a later `resume_unwind` from another thread would log the earlier panic (not reachable today:
    the only `resume_unwind`, `xslt.rs:176`, re-raises on the hooked thread) — use it only when its reason equals the
    payload's; `:1716` clones the core log for the whole post phase (move it in, take it back) and leaves a gap between
    `Converter::flush_log` and the arming; `:1245` a panic with an archive `--dest` writes `<stem>.latexml.log` beside
    the zip where a normal run packs it; `content.rs:3476` a non-mapping `lx_content_files` (a cached dump from
    2026-11-04..14) makes `content_files()` silently empty; 1
  - MATHDEADLINE — (#1127 perf measurement, tooling) the math parser's wall-clock budgets (parser.rs: the tree sample's
    2 s pruned-only budget, the ASF 5 s deadline) make instruction counts vary by ±7 % run to run on papers whose
    enumeration is cut; only the in-process `set_parse_deadlines_override` pins them; add a measurement switch so
    perf A/Bs are deterministic; 1
  - URLDRYREADCOST — [perf] OD #1287's `delimiter_ahead` (`gullet.rs:4556-4589`) dry-reads the rest of the input
    file for every never-closed url, now uncapped by the 100-Error stop: 1512.08409 5.25 G instructions:u against
    3.91 G with its `.bbl` forced to the plain branch (+34 %); remember "not found from here" per delimiter and
    input source; 2
  - AUTC — hep-ph0301204 +0.60 % (a 1,000-name probe +4.6 %): the cost of emitting the gap marks AUT1 keeps — make a shown mark's emission cheaper (AUT1b); 1
  - 0c — Noticed in the perf work: `source3` output depends on RSS, `SASnRdisplay`, pgfmath's f64 functions, a Timeout's 39-byte XML; 1
  - I790P — revI790A (issue #790, PR #876 merged): `keep_point_out_of` + the `text_run_font` walk cost +0.13 % on 0710.4421 — a text-node discard could compare with the point instead of walking (the replace-node coalesce and trailing-whitespace sites); 1
  - SPINEG — the streamed spine's math parse builds its own grammar (`latexml_oxide/src/core_interface.rs:657` `MathParser::default()`) instead of sharing PERFA's per-conversion `math_grammar` (:886) — one more grammar build per streamed conversion, ≈0.02 % (revPERFA) — DG 2026-11-15: post-cutoff, low priority ("maybe we won't need that improvement at all"); 1
  - ARENAF2 — the string arena's F2: our own safe never-moving store (0 unsafe) in place of string-interner's BufferBackend; DG 2026-11-15 chose R+ now (ARENAR + ARENARb: unsafe in arena.rs 10 → 1, lends borrow the arena, an Rc<str> overflow page) and F2 later, measured per document on small papers (advisor #2: 2604.01119 makes 5.4 M arena entries in 0.58 s, so +1 ns/entry ≈ +0.9 %); 3
  - MODELWC — `model.rs:1034` `namespace_wildcard_sym` interns its `ns:*` probe (`arena::pin`, called at :1000/:1122 on every tag-frame miss), growing the arena permanently; `arena::get` answers the same in production, since a never-interned key has no frame — the test helper `wildcard()` (:1288-1290) expects `Some` for an uninterned wildcard and changes with it (pre-existing; ARENARb's item 7 covered only `set_allows`' probes, revARENARb); 1
  - POSTLTX — `latexml_post/src/document.rs:100` `is_ltx` wraps a Namespace and builds an owned href per call → `with_namespace_href` as the sibling sites do (:1035/:1066/:1087) (revMEMC, pre-existing) — post-cutoff; 1
  - XWALKRO — core `xml::descendant_or_self_elements` (`latexml_core/src/common/xml.rs:416`, behind `Document::find_elements`, PR 865) wraps a registered Node per element; test on RoNodes and wrap only the matches, as PERFD did in post (`latexml_post/src/document.rs` ~:340-430) (left by PERFD and PERFG; XML runs too); 1
  - XSLTKEYc — (DG 2026-11-17: "Accept, row R") the author-note XSLT still costs 2405.13379 +1.00 % and 1706.03762 +0.59 % instructions vs main (PERFAUDIT basis: REGFIX vs the #895 head, html5 production recipe; 38/40 docs within +0.5 %, median −0.08 %, p90 +0.46 %): the note templates' own work and the per-note `use` of `f:creator-note`, chiefly kind O's scan of a note's text for its opening glyph (about half of 2405.13379's excess is outside the stylesheets). Options: compute a note's opening glyph once when the XML is built (an attribute), or look it up only within the note's own block. Also `f:glyph-elsewhere`'s third key makes 8 walks under the root's non-excluded children (~2M on 1706.03762): lazy like the `printed` node set, since it is read only when a shared mark's glyph may print elsewhere. WISDOM #105 has the method.; 3
  - PERFBR — mimalloc override (PERFB, branch `perf/mimalloc-override` 092c6abd1a2) dropped for 0.8.0 (DG 2026-11-15), to revisit
    since the node-registry lever changes locality: PERFBs (60 papers, ar5iv recipe) wall −1.30 % total / −4.23 % median, cycles
    +0.26 % weighted, RSS −1.29 %, gain in sub-second papers; book790 +2.8 % cycles (mimalloc's libxml2 placement, BIGDOC);
    2309.12794 +8.7 % wall; if revisited: `cfg(all(target_os="linux", not(sanitize="address")))` (ASan blocker), the #790 guard →
    ASan is the Linux check (06_cluster_math.rs:348-363 perturb child, STABILITY_WITNESSES.md:583 caveat), `util/heap.rs` "whole
    heap" under jemalloc, recalibrate cortex_worker's RLIMIT_AS constants (cortex_worker.rs:1035/:1047); 3
  - MEMR — MEM1's levers not taken (`agent_reports/report_MEM1.md`): L13 marpa-asf `Rc<RefCell<Node>>` per step (b250 1.0 %, typical 0.16 %; hard), L14 append_tree attribute HashMap (document.rs:8408-8411, b250 0.26 %), L17 decode_qname Strings (model.rs:916/925/926, b250 0.15 %; MEMC's try reverted), L16 get_tag_action_list Vec (b250 0.11 %), L15 revert `tokens.clone()` (2308 0.11 %; hard), L4c/L4d/L4f (0.06-0.08 % each; L4d = `Rc<Font>`); the clippy allocation-lint inventory never run — post-cutoff, by reach; 3
  - FLEETR — FLEETTMP's residuals (revFLEETTMPb; pre-existing or test-only): `.dims` sidecars whose entry is gone are never reclaimed — prune skips every `.dims` name (`latexml_post/src/graphics_cache.rs`); let it drop a `.dims` with no entry (the fleet cache already holds some); `leased_archive_dirs` (`latexml_oxide/tests/cortex_worker_exit_reports.rs:~249-257`) counts only dirs still holding `<TASK_ID>.zip` — assert `task_dirs(slot).is_empty()` before the respawn instead; the exit-sweep marker check has ~1 s of margin (pericortex's fixed 1 s respawn backoff) and fails loudly if a nextest thread stalls longer; pericortex: create the `cortex_task` TempDir after the lease and stop SIGKILLing idle children (`worker.rs:216`, `harness.rs:686-708`, a crate release); 3
  - GCACHECHURN — (DG 2026-11-18: not the source of the fleet's speed; an optional perf lever) the graphics cache
    (`latexml_post/src/graphics_cache.rs`, LRU cap `LATEXML_GRAPHICS_CACHE_MAX_MB`, default 2048) turns over in ~1.2 min
    at fleet rate and 0.2 % of its entries are hit again (an insertion no longer walks the cache: GFXHARDLINK's usage
    tally walks it only past the cap and prunes to 90 %): measure off (`LATEXML_GRAPHICS_CACHE_OFF=1`) vs 2 GB vs 50 GB on ~200 papers and set the fleet's by
    throughput, output byte-identical; 1
  - SPLITFREE — follow-ups of SPLITLEAK (fixed for 0.8.0-rc2, DG 2026-11-21: `Split::process_pages` frees each page's
    source subtree once copied, `PostDocument::discard_subtree`; a page holding an `ltx:navigation` stays, as the nav may
    use its namespaces; guards `112_fragment_yield::split_pages_leave_no_c_heap_residue`,
    `::split_keeps_pages_whose_namespaces_a_navigation_uses`): (a) the other `remove_nodes` callers that never reuse
    the node — `PostDocument::unwrap_node`, CrossRef `settle_cref_conjunctions`, the external-ref children
    (`crossref.rs` ~1923), `make_bibliography`'s bibentries and empty biblists (check moved vs copied first), svg's
    `drawn`; (b) `malloc_trim(0)` after Split as its own lever (C-free 954 MB vs 8 MB streaming at n1600, C-live 29 MB
    both); (c) with `--input xml`, Split's copies drop a nav's prefixed namespace and a page redeclaring the default
    namespace comes out `<default:section xmlns:default=…>` (base too, cosmetic, foreign XML only); 3
  - SPILLKEEP — render workers keep their spilled pages (`remove_spilled: false`) until post ends, since the serial fallback
    re-renders the whole document: ~+2.7 GB of disk on issue 777's whole book. Freeing a finished worker's pages needs a fallback
    that re-renders only the failed ranges (`render_workers.rs` `parallel_render`'s fold); 1
  - SPILLSEG — output can depend on where the streaming core spills: issue 777's 2,400-problem slice at `--max-memory=3700` (RSS ≈
    the 925 MB watermark) wraps `\date` in an extra `<span id="id2" class="ltx_text">` when pass 1 stages 7 segments instead of 5;
    pinning `LATEXML_SPILL_AT_MIB` makes two builds agree. Find the yield-point dependence (an id counter or a frame crossing a
    segment boundary); 2
  - ALLOCOPTS (portable, DG 2026-11-22) — the fleet's children get `MALLOC_ARENA_MAX=2` and `MIMALLOC_ARENA_RESERVE=128MiB` by
    environment (PR fix/worker-malloc-arenas). The `latexml_oxide` CLI sets no address-space limit and does not need them
    (2605.22454: VmPeak 4.7-5.8 -> 2.1-2.4 GB, resident 472-479 MB either way, HTML byte-identical); under a user's `ulimit -v`
    they help the same way. Setting them from inside the binaries (glibc `mallopt(M_ARENA_MAX)`, mimalloc `mi_option_set`) needs a
    design for macOS and Windows too; a small `unsafe` at that boundary is acceptable if truly needed; 1
  - WORKERAS-RECAL — `cortex_worker.rs` `FRESH_ADDRESS_SPACE_KB`, `ADDRESS_SPACE_HEADROOM_KB`, `RECYCLE_ADDRESS_SPACE_KB`
    (:1046-1062) were measured on mimalloc 3.3.2; re-measure a fresh child's address space and the recycle point under mimalloc
    3.7.3 with the new allocator settings (a peak seen level or lower: 1508.00510, 2.81 -> 2.12 GB); 1
  - RENDERDBRO — (DG 2026-11-24: v0.8.1, measured first) write the parallel render's ObjectDB snapshot
    (`LaTeXML-render.db` after the issue 995 PR; `render_workers.rs:~504`) with `journal_mode=OFF` and open it
    `immutable=1` in the workers, with the planned lazy read-only attach; it stays a file separate from
    `LaTeXML-oxide.cache` (a per-run read-only snapshot in the private spill directory vs a persistent read-write
    name table in the destination; Perl keeps ObjectDB and `LaTeXML.cache` apart too); 3
  - TEAMPERF — 2507.12374 (revtex4-2, 1,771 authors, output identical) costs +0.52 % (advisor) / +0.58 % (main session)
    instructions:u with TEAMAUTH, over the +0.5 % bar. DG 2026-11-27 accepted it for 0.8.0 with this row. Seven other papers measured
    +0.08 % to +0.38 %. Lever: skip the second (unpromoted) resolve when no line holds a team word, or reuse more of the first
    resolve's work; 1
  - PERFSPREAD081 — after FONTIDENT, int's equal-output residual over 0.8.0 is +0.20-0.30 % on the expl3 manuals
    (tabularray, functional, uantwerpenexam-example2, numerica-plus): the per-register-read `cycle_guard::note_value` fold
    (`gullet.rs`, CYCLEWIN) and the stashed-Fatal check per step (RHODR), ~0.1-0.15 % by the profile; levers measured by
    Gemini (INT2MAIN-PERF.1): `VALUE_SALT` out of `LocalKey::with`, the `Error!` gate's three flags folded; 1
  - PERFLAYOUT — the int binary's instruction count reacts to memory layout far more than 0.8.0's: on pst-calendar-doc
    (equal output) a 3 KB environment variable moves it +0.05 % to +0.50 % (0.8.0: 0.003 %), moving one latex dump entry
    (`\tex_pdffontattr:D`, now a `\pdffontattr` alias) moves it 0.13-0.25 %, and int vs 0.8.0 reads +0.25 % quiet on 4
    cores, +0.37 % on one core, +0.69 % in a 32-job sweep. Profile a symbolized int build under two environment sizes
    to find the address-sensitive path; measurement in the kit's PERF_INT2MAIN_final_2026-11-28 report. Narrowed
    (Gemini Neon, measured): with ASLR off runs repeat to 0.002 % (no `getrandom`/`RandomState`); a 3 KB environment
    variable shifts `branches:u` with `instructions:u` (real branch-executing work, not counter skid); not mimalloc's
    purge; the swing is in latexml_oxide/libc. Recipe: `setarch -R`, two env sizes on opposite plateaus,
    `perf record -e branches:u` + `perf diff` by symbol on a `--profile bench` build; 3
  - ITEMLABELPERF — [perf] a speculative label copy (OD #1250) costs ~215k instructions (+6.69 % on 2000
    `\item[\textbf{…}]`; real papers +0.05-0.09 %); profile first (`kit/perf_profile.sh`, symbolized build). Candidates:
    `save_diagnostic_gates`' clone of the report maps (`common/error.rs` ~543), one speculative run per `\lx@tags` (not
    for description); the journal levers (state.rs ~6981-6988, ~1176-1181) are bounded small; 3
  - FLATSPILL — [document] a document without sections never spills to disk (1111.1264, 2203.11836); 1
  - PGFSURF — [perf] pgfplots surfaces cost 3.3 ms a cell: 8 papers run out of time (2407.16774, 2307.09212, 2609.08966,
    2611.24333, 2405.01094, 1905.07288, 2311.16467, 2610.36609); a native shading path; 3
  - NOTXPATH — [perf] every `\not` searches the whole document for its reference (`math_common.rs:796`): 2211.07462 with
    937 `\slashed`, 2407.13649; an index of `idref` values; 1
  - CMYKPNGSIZE — [perf] #1333 converts CMYK JPEGs to PNG; 1611.08097's bundle grows 4.45 → 6.97 MB. Consider re-encoding to RGB JPEG
    at the source quality to keep page weight. ar5iv issue 361; 1
  - BIBCITESCAN — [perf] the scan for the entries' heads tokenizes the main file a second time (+1.00 % instructions on
    1304.1996; only documents that ask for `\b@<key>`); 1
  - CEILAS — [memory] the watchdog's ceiling ignores the soft address-space limit (`watchdog.rs` `effective_memory_bytes`): under
    `ulimit -v` alone the engine plans for the host's memory, never streams, and dies at the limit; 1
  - GROUPSEAM — [memory] one brace group around the whole body keeps a document from being spilled to disk (0804.2001, 0804.2002,
    0804.2004); HARD; 2
  - SEEDPIECES — [memory] the part digested before a run switches to streaming is spilled as one piece (2211.11776); 1
  - DUMPTRIM — [perf] measure an init without a dump (`LATEXML_NODUMP`) against the trimmed dump; 1
  - NODEBOXMEM — [perf] `node_box_removal.rs` keeps one count per open level, ≈ 20 bytes per box and level: 8,000 words, each in its own
    ungrouped `\color` in one paragraph, went from 79 s at 2.65 GB to a MemoryBudget Fatal at 8 GB (synthetic; no paper of 326).
    Bound the boxes counted in all levels together, and scan without a count beyond it; 2
  - DEBUGLOOPOOM — [perf] at `-v -v` a long plain loop (~730M tokens or more) ends in `Fatal:oom:alloc_failed` (a 6.5 GB
    allocation) where the default verbosity converts it in 91 MB: something accumulates per token or per progress step
    at Debug level; base the same (a plain-TeX `\loop` of 9.5M iterations, ~114 tokens each, at `-v -v`); 1
  - ARENAQUAD — (FIX1011 residual, pre-existing) the issue-1011 pattern — `lookup_string(K)` + push + `assign_value(K,
    String)` — interns a fresh copy of a whole list per call (`Stored::from(String)`, `store.rs:720`), so the
    never-freed arena grows with the square of the list. LTLABEL: `longtable_sty.rs:292-303` re-interns the space-joined
    label list at each `\label` in one longtable (30 MB at 2,000 labelled rows, ~750 MB at 10,000; synthetic witness).
    FMACC: per-author accumulators `ELS_AUTHORS` (`elsart_support_core_sty.rs:147`), `NAME_LABEL_MARKS` and
    `note_labels` (`authblk_sty.rs:370,486`), `AUTHOR_KEYS` (`frontmatter_stores.rs:8631`) — a few MB at ~1,000 authors
    (Gemini: 45-90 MB at 3,000). Fix: the mapping-or-list change `note_content_file` got (PR 1015). Checked
    2026-12-23: 6,000 labelled longtable rows peak at 1,136 MB, 261 MB without labels; 3
  - SERSTREAMUNSPLIT — an unsplit run and `--nopost` output still build the whole core XML as one String
    (`Document::serialize_to_string`, `converter.rs` `serialize_result`); the same sink (`serialize_to_file`) could write
    them to `--dest` or to post's file input. Witness: any unsplit document past ~1 GiB of core XML (issue 777's whole
    book unsplit); 2
  - FMPL — the frontmatter perf levers (FMPERF 2026-11-13; after AAS1 the >1,000-author AASTeX papers stay +7.3 / +8.3 % vs the
    2026-10-31 audit: the author blocks' rehearsals ≈0.33 G, `emit_commands` ≈0.53 G diffuse, entry digestion +0.3 G; P23's ~25M
    gap); 3
  - XDEFP — a PERF lever (post-cutoff): our 1.45-1.75× excess over pdflatex on `\xdef`/`\cs_gset_nopar:Npx` with `\unexpanded` copies — `Tokens::pack_parameters` looks up a meaning per CS and goes through a VecDeque, and parameterless macro bodies are copied onto the pushback where TeX's back_list is O(1) (tex.web §323); HOOKINITb profile `/home/deyan/data/pk_wt/scratch_HOOKINITb/prof/`; options: a single-pass pack_parameters, a cheaper `\unexpanded` copy, a design study for shared token lists on the pushback (also OD #326's 5M pushback limit); 3
  - COREPOST — R9, the core→post in-memory handoff (PERFK stopped, nothing landed; probe 9af0496b2ae "NOT FOR INTEGRATION" on
    `perf2/core-post-handoff`): DG's design rule (2026-11-15) is to keep both paths, serializing for core XML without post and
    passing the document object when post runs; the reparse normalizes 1.31M indentation text nodes, attribute order (27 % of
    elements), 28 text merges, circuitikzmanual's `xmlns:xlink` stored as a plain attribute, encoding NULL vs UTF-8, and the
    streaming spill placeholders need the string; in-memory normalization costs ~60 % of serialize+parse → best case ~0.5-1 %
    typical; needs an ordered attribute visitor + non-registering text creation in rust-libxml, and a DG ruling on post's
    `fallback()` echoing the core XML as the .html on a post failure (Perl: undef); 5
  - BIGDOCR — BIGDOC's large-document levers (book790): `node_boxes` kept after build (~2 GB of the Rust side, document.rs:102; Perl the same); a failing formula's transient parse spike (one 73-lexeme formula 3.86 → 6.72 → 3.86 GB in 1.5 s; PERFI cut book790's peak to 4.5-4.6 GB; math parked); CLI-only skip of end-of-run frees ≤ 2.1 % (not the fleet: cortex_worker reuses its process, cortex_worker.rs:1004-1030); 3
  - POSTRESID — after the core, ~190 MB of C heap stays live into post (pass B 12.69 s vs 11.26 s on a clean heap at
    n1600): core nodes unlinked and never freed, ~98 KB a subsection (heaptrack, n100: `insert_math_token` ~52 %, the
    amsmath rearrangement `ams_rearrangeable_bindings`/`equationgroup_join_cols` ~15 %, `tex_math`, `sect07`,
    `mark_xmnode_visibility`; first suspect `latexml_math_parser/src/parser.rs` ~2190); constant: kpathsea's file
    database 12.9 MB, the XSLT cache 5 MB. CORELEAK (0.8.0-rc2) frees the MathFork's `_Capture_` cells and the folded
    XMHints (core orphans 1,402 roots → 2 on the n100 book); left: a constant `rewrite.rs` Replace residue (2 roots),
    and eqnarray leaves 4 stale `node_boxes` entries per environment, which the streaming backstop sweeps
    (`perfect_kernel_gemini::eqnarray_stale_node_boxes_are_swept`); 2
  - RENDERFLEETBIG — a render worker decodes the whole render database at attach: its peak is ~42 MB + 4.85 × the db (measured on
    issue 777's k600/k2400 slices; the estimate is `64 MiB + 6 × db`, `render_workers.rs` `worker_estimate_bytes`). On issue 777's
    whole book (115,519 pages, db ≈ 600 MB) one worker needs ~3.7 GB, so under `--max-memory=8192` with the parent at ~4.3 GB the
    fleet affords 0 workers and the pages render serially. Lever: attach the db lazily (point lookups per page), so a worker's
    footprint follows its page range; an `ObjectDB` redesign — measure k2400 and the whole book before and after; 2
  - CURVEISECT — [performance] pgf's intersections of curves are bisected in raw macros, 0.13 s each (2610.32589 has
    1,472 and runs out of time); 3
  - SPILLSPACE — [segments] a document built in parts loses the space between styled runs of a reference cut twice
    (`splice_segment_text`), prints an empty first reference for a `.bbl` that opens with definitions (`spill_closed_subtrees`) and
    repeats `\thanks` when the cut falls inside `\maketitle`; 2206.01599, 2402.15081, 2407.01630; 2
  - XPROPSBOX — `XProps` grew 392 → 416 bytes: box the cold field (math is parked); 1
  - SECTIONSQUADRATIC — [perf] time quadratic in the number of top-level sectional units (children of `ltx:document`,
    the Building phase; about 4 s at 8,000 sections; older than 0.8.0); the function is not named: one unstripped
    build and callgrind on `sec_1000.tex`, `sec_2000.tex` of `RC_SMOKE2`; 1
  - TEXTAPPEND — [post] appending to one text node is quadratic in its bytes: libxml2 keeps no length and builds a new
    string per append (`document.rs:4026,4033` -> `xmlNodeAddContentLen`). One paragraph of 8,000 / 16,000 / 32,000 plain
    words costs 1.69 / 2.84 / 6.20 G instructions on main (growth ratio 2.9; linear is 2). No paper known. A Rust-side
    buffer for the open text node, flushed when it closes, byte-identical; `ADV10_PERF` fact 9; 2
  - PERF — the perf + RAM pass, remaining levers (task 346) — DG 2026-11-12: after the merge (each bundle's cost bar ≤ +0.5 % blocks slowdowns); RAM witness 2605.17422 (4.04 GB peak RSS; Fatal:oom at the fleet worker's address-space limit in runs 368 and 375); 5
  - CORTEXEAGER — (DG 2026-11-25: keep for now) `cortex_worker` converts eager-first and reruns under streaming only
    on a memory stop at the restart watermark, where the CLI streams from the start when the source projects over the
    fuse (`resolve_streaming`, `projected_source_bytes` in `streaming_restart.rs`): the eager pass costs 46 s, 37 %, on
    NLCT (CORTEXRSS round 1). With it: the worker's box-cap and fuse Fatals say "raise that ceiling" where its watchdog
    line names `--max-rss-mb` (record the flag's name beside `MEMORY_CEILING_MIB`, `stomach.rs`; CORTEXRSS review); 3

## 17. Tests and docs

Guards and the test harness, the repro suite, the OD and KNOWN_PERL_ERRORS registries.

  - KPEDUP — KNOWN_PERL_ERRORS numbers 80-86 are used twice (`parity/KNOWN_PERL_ERRORS.md`: entries 80-86 once from `pdfcol.sty` (80) and again from `\define@cmdkey` (80)), a pre-existing registry defect `next_entry_numbers.sh` surfaced (#846's body): renumber the later set to free numbers and carry every inbound `KPE #8x` reference; 1
  - EBN — EB1's nits: the calc Warning's wording when calc is not loaded; the ifpdf Error row's message; the DTL1 row's whole `<para>`; one jing process per row; 1
  - ODDB — docs and dead code (ODDOC-B, ODDOC-B2, revQA1985): `tools/fontmap_drift.py:56-67`'s slot-94/126 "Bruce's accents" allowlist is dead (61c made them ASCII) — remove; stale comments at `float_description.rs:84` ("read Undigested"), `latexml_math_parser/src/grammar/builder.rs:2123` ((∂_t∇)·u) and `latexml_core/src/binding/content.rs:1089-1098` (says `.ltxml_loaded` is not set, then sets it); constructor `font='#x'` pairs ignored for the whatsit's `font` property (constructable.rs:214, replacement.rs:796; Perl Document.pm:1834 applies them; probe glossaries/amsrefs `font='#titlefont'`); `next_entry_numbers.sh` cannot see `kit/od_reservations.txt` (#1051) and counts MATH in the OD pool though MATH runs its own sequence (#63); for the OD PRs: OD #887, OD:5004, :21249 and :21538 cite `arrange_panels_and_breaks` at the stale Perl range 3229-3349 (now L3236-3356); 1
  - IEEEROUTE-OWNERCHECK — (revIEEEROUTEb) no post-placement check that each routed IEEE contact sits on its creator (correct by construction today); witness 2106.02811.; 1
  - TEAMGUARDOUTPUT — `emit::Checks::worse` compares counts, not identities, so a promotion that heals one nameless creator while
    losing a different word could pass (advisor, final gate; none built). Add an output-level creator comparison (the written
    creators' names and contacts against the unpromoted reading's). Pairs with TEAMD1WRITER; 2
  - TESTTEXTFOLD — (TESTHARDEN1 round 2, deferred) the 84b `text` helper still reads markup by its own rule; folding it
    into `markup_text` moves 131 `cluster_package_guards` expectations (`<sup>1</sup>Univ` reads `1Univ`, U+2003 not
    collapsed; largest: 94b 12, 104c 8, ieeeroute 7, c1 7, 97f 6). Needs a ruling on whether a mark/text boundary reads
    as a space; also `markup_text` parses `<script>`/`<style>` content as markup (skip to the close tag); 3
  - TESTHARDEN2 — (TESTHARDEN burn-down) 76 guards still assert with prefix-ambiguous `contains("<tag")` (`<note` also
    matches `<notes`); move each to the whole-element helpers in `util/test.rs` with the shadow hook
    (`LATEXML_TEST_SHADOW`) showing 0 flips; 3
  - KPE119HEAD — KNOWN_PERL_ERRORS #119: a wrapped line starting `# BUT collapse whitespace!` renders as a top-level
    heading mid-entry; re-wrap or indent it; 1
  - GUARDROWS-TYPO — (GUARDROWS review) guard-row typos still read as prose and drop their check silently: a misspelt
    `row` (`% rw:`, `% raw:`, `% r0w:`), two typos at once (`% row; hass`), a Unicode dash (`% row—has`), ``% row.`x` ``;
    catch them only where prose stays prose (re-scan the repros); 1
  - ODFRAG-NITS — (ODFRAG review NITs 4-6) `registries::preview` drops `prepare_fold`'s problems; `entry_problems` misses
    setext headings (text over `---`) and 1-3-space-indented ones; `link_targets` toggles fences on ``` only, not `~~~`;
    docs/README's OD row says the file "ends with the catalog", no longer true; `od_anchors.sh` (ODR7 delta review):
    the empty-registry message cannot fire for KNOWN_PERL_ERRORS or OXIDIZED_DESIGN_DIVERGENCES (its counts include
    the unreleased `KPE-*.md`/`OD-*.md` files and the math file's "formerly OD #N" lines), the catalog heading count is
    a prefix grep (`## Bindings beyond Perl's trees` passes), and the doubled-heading message says "(missing, renamed
    or demoted?)"; 1
  - ODCATCLASS — (ODR7 review) the "Bindings beyond Perl's tree" rows whose package Perl binds: #81 amsmath, #118
    amsrefs, #160 OmniBus, #279 algorithm2e, #410 tcolorbox (Perl reads it raw), #504 REVTeX 3, #565 SIunits, #608
    hyperref/url (borderline #512, #493, #904, #975). The review's probes found each adds constructs Perl's binding
    lacks; #504 comes closest to changing Perl's own output: declaring REVTeX 3's options stops `\compat@loadpackages`
    from loading OmniBus (which Perl loads for an option with no `.sty`), so section numbers ("II.1" against "II A 1")
    and author groups differ from Perl on such papers — decide whether #504 is a divergence entry; 1
  - ODHEADINGS — (ODR7 review, pre-existing) OD entries render as subsections of the section before them:
    `### 90.`–`### 1102.` under "Known Upstream Perl Issues (brief)", `### 1103.` onward after the catalog; the release
    fold appends at the end, so the last section absorbs new entries; and OD line 12 still says the catalog table is "at
    the end". Smallest durable fix: a "continued" heading after each index section; 1
  - ODSPLITCITES — (ODR7 round 2) about 30 `OD #N` / `KPE #N` citations across the tree break over a line, so neither
    `od_anchors.sh` nor `git grep` sees them; join them; 1
  - OD23LOADHYPH — (ODR6 review) OD #23 still gives the old `loadhyph-*` reason for skipping `_loaded`; OD #449 records
    the measured one (the luatex/xetex personas, the shipped-expl3 guard); align OD #23; 1
  - KEYVALUNKNOWNWARN — [docs] the kernel raises Perl's Info for an unknown key (KeyVals.pm:371) to a Warning outside the
    `Frontmatter` keyset (`keyvals.rs:300-326`, 1410.8171) with no OD entry; record it in its own PR; 1
  - ZCGUARDGAPS — [tests] the `zref_clever_kinds_matrix` guard skips its RED cells instead of pinning their current
    value, and split output's settled navigation titles (`--split`) have no guard; 0
  - FIXTURELICENCE — [tests] review the kept third-party copies among the fixtures (iopart.cls, jheppub.sty, jinstpub.sty, the pos.sty and imsart.sty `filecontents` blocks, `authblk_affil_copy/abcopy.cls`, 22 partial copies with a notice, ~54 self-described excerpts, the inherited `tests/structure/acro.tex` and `tests/theorem/amstheorem.tex`; inventory `agent_reports/2026-12-17_inventory_VENDOREDTEX.md`): keep, rewrite as a stand-in, or move to `background/vendored-fixtures/`; 3
  - HG2 — HG2: 182 DEL1-kept guards + a no-content-assertion fence; 3
  - T2 — Test API stage 2: 37 test files still spawn binaries; 3
  - T1 — the repro suite move (`tools/perfect_kernel/repros`, 1,469 files → `latexml_oxide/tests/repros` header-contract trials;
    drain `tools/`; memory `project_repro_suite_move`) (DG 2026-11-12); 3
  - TESTTMPLEAK — tests leak temp dirs: `latexml_post/src/graphics_cache.rs:807` makes a `gcache-shared-<nanos>` per
    test process (one per test under nextest; 12,427 found on the dev host) and never removes it;
    `latexml_core/src/common/model.rs` `schema_primary_ns_becomes_default_document_namespace` (~:1508) lacks its
    siblings' `remove_dir_all` (1,622 `lxo652out_*`): a per-run dir keyed on `NEXTEST_RUN_ID` (or self-cleaning of stale
    ones) and the missing remove; 1
  - GUARDC — the guards as table rows with one shared helper set (`cluster_package_guards` 177k lines, ~32 per test; `convert_clean` ×48, `convert_counted` ×32): −40..−60k lines and CI time (the visible skip done in #826: `util::test::Requirements`, one `skip()`; `2026-11-13_REPO0_report.md`); 3
  - ABSBRACEDPERL — [KPE candidate] Perl hits a deep-recursion Fatal on `\abstract{\section*{A} text}`; record in
    KNOWN_PERL_ERRORS if confirmed on a current Perl; 0
  - HEALTHYAB — a standing healthy-paper A/B before each bundle merge or fleet swap: a fixed, holdout-free sample
    stratified over all arXiv years (~10k, `kit/pop.py`), base vs candidate on the error-free rate, content kept,
    semantic markup and byte identity. The 2605/2606 sandbox reruns cover only 2026 idioms and a batch's own A/B only
    its construct; the v0.8.0 regressions sat in older idioms (1990s AMS-TeX, amsppt copies, sig-alternate, easytable)
    and only the full run caught them; 3
  - RENDERCMP — the HTML-against-PDF comparer flags falsely on 43 % of 206 papers (word detectors, small figure shots,
    flattened-EPS pairing): fix those, then five whitelist candidates for DG; tool in the kit (`kit/rendercmp/`),
    history in the reports `2026-11-26_RC{1,2,3}_*`; 3

## 18. Release and infrastructure

CI, dependencies and licences, toolchain, TeX Live distribution, upstream and BM correspondence, repository refactors.

  - QA28 — BM's question on our animation-frame / RDFa example clarified; 1
  - QA79 — LaTeXML 0.9 as the reference on its release: oracle re-baselined, parity re-run; 3
  - QA81 — A latexml-oxide home page (Sammy in the logo); 3
  - QA86 — A principled organization shared by both implementations, proposed to BM; 3
  - QA80 — the upstream LaTeXML patches (8 prepared: QA08, QA30, QA35, QA36, QA39, QA50, QA56, QA62; `/home/deyan/data/pk_wt/latexml_upstream`, `~/data/pk_agents/main/upstream_patches/`; summary e-mailed to BM 2026-11-12) — HELD: BM asked us to wait; none submitted; each goes upstream at BM's go and DG's OK; no merge gate (DG 2026-11-12); 3
  - QA92 — the reply owed to BM (Q3.9, Q4.6, Q3.13; QA02's rest awaited from BM) — any time, no merge gate (DG 2026-11-12); 1
  - QA84 — comment compaction across the crates (DG 2026-11-15: "it can wait"); in latexml_core 4.8k lines sit in 6+-line comment
    blocks (BM's "short comments"): the narrative to OD entries, every witness id kept (`2026-11-13_CORE0_report.md`; was CMTLEN);
    5
  - CLEAN — workspace cleanup (keep-list to DG) (DG 2026-11-12); 1
  - REPOTRIM — the repository's local-only files out of the tree (DG 2026-11-13: "keep all repro files in the repository … The
    process and session history is likely not useful and can be local-only"): process and session docs (`docs/archive` session
    logs, `docs/perfect_kernel` archive and worklists, dated audits, ≈22.2k lines), `bin/ab_audit` + `bin/binding_audit` (5.7k),
    `tools/perfect_kernel` scripts and tsv with local paths (3.9k), `docs/parity/*_AT_EMIT2.tsv` (0.8k) → out of tree on this
    machine; every repro and NOTES.md stays (`2026-11-13_REPO0_report.md`); 3
  - CORERES — latexml_core residue (`2026-11-13_CORE0_report.md`): uncalled `dump_frame_bindings` (stomach.rs), `merge_selected_font` (content.rs; sect13.rs:2568's stale comment), `memory_fatal_seen` (watchdog.rs; check MEMORY_FATAL_SEEN's reader first); cache `LXML_TRACE_NODE_BOXES` / `LATEXML_EXPL_TRACE`; arena.rs `first_bytes` aliasing → through `with`; one frame-id counter (`NEXT_FRAME_ID` / `FRAME_SERIAL`); 2
  - ODDC — ODDOC-C's rest (revODDOCC): STANDIN members 592 597 605 614 734 735 741 986 and #731's ~500-line body not merged; #216's closed-form `\pgfmathpointintersectionoflineandarc` is a WORKAROUND — principled: TeX-exact trig, so pgf's bisection terminates (zx-calculus, 2201.09268); 13 merged entries carry no "ex-#N" marker on the bullet holding their text (#20 40 41 87 310 323 338 340 516 1035; #732/733/736/744 named in text) — code cites of #87 (bibunits_sty.rs:125, 06_cluster_bibliography.rs:502) and #41 (cluster_xslt_split.rs:149) reach the primary but no labelled bullet; the LOCK/REPLAY one-rule restatement (ruling 8, state.rs:5715-5824) for an ODDOC-E docs pass; 1
  - ODDD — ODDOC-D's code residuals, after DG's Q1-Q5: one Kind pass + one Link chain (#805/#954), K11 → #767 (ruling 9) (the spelling splits under #993 stay: DG 2026-11-15, ODDOC-D Q1, generic binding utilities); 5
  - RATCHETS-1117 — (DG 2026-11-17: "Accept raises, row R to lower"; and "I am not even sure if we have meaningful refactors towards managing digested data, given that your work found it natural to work on the token level. It is something to consider and rationalize, but possibly after the release") Three release branches raised the token-read/spelling ratchets: MTREDUCEE `latex_constructs/mod.rs` spellings 199 → 219 and two state keys (`lx_title_marks_read_closed`/`_declared`), DATELEG `frontmatter (rest)` reads 37 → 52 (the `\@date` store), IEEEROUTE `ieeetran_cls.rs` reads 104 → 125 (the `\thanks` sentences). After the run: classify every token-read site as necessary (the datum exists only as tokens: a macro's stored body, an undigested store) or avoidable (a decision on spelling where TeX reads a meaning, or a digested/event view exists), lower the avoidable ones, and reword the ratchets to tell the two apart.; 5
  - TLPROTO — (issue 1106, DG 2026-12-02: after v0.8.1 is finalized) bring latexml-oxide into TeX Live's source tree
    and annual release (a `texk/` directory, as bibtool's dev/bibtool commit, on a `dev/…` branch of
    git.texlive.info), so its formats are built from the exact TeX and LaTeX that TeX Live ships; 5
  - CI32BIT — [ci] nothing in CI builds a 32-bit target, so a new `usize` constant or literal above `u32::MAX` (or a
    `1 << 32` shift on `usize`) anywhere in the workspace breaks wasm32/i686 builds with every gate green; the guard
    `gullet::token_limit_tests::token_limits_and_counts_past_u32_max_are_exact` pins only the token-count types. A job:
    `cargo check -p latexml_core --lib --target i686-unknown-linux-gnu` (the cheapest that pins the issue; the workspace
    `--all-targets` check is wider). Setup the writer's local run lacked: `dpkg --add-architecture i386 && apt-get
    update`, `gcc-multilib`, `libxml2-dev:i386` (+ `libkpathsea-dev:i386`, or `--no-default-features` on
    `latexml_core`), `PKG_CONFIG_ALLOW_CROSS=1`, `PKG_CONFIG_PATH=/usr/lib/i386-linux-gnu/pkgconfig`; prove the recipe on
    a throwaway branch first. Cadence awaits DG (weekly + main pushes recommended); 1
  - NOTEX — a machine without TeX Live (OXIDIZED_DESIGN_DIVERGENCES #1095; CI `notex` + `tools/notex_smoke.sh`): the test suite is a TeX Live suite by design — without TeX it fails 2883/8468 (2026-11-19, docker `latexml-notex:check`), all on files only TeX Live has (hyperref's raw keyval/kvoptions/… in 989, expl3 220, revtex4-2.cls's `\@FMN@list` 175, listings' language files, tikz, babel); a visible skip policy is open if wanted. Rust-only: `\usepackage{array}` warns `missing_file:expl3` there (array_sty.rs's `\ExplSyntaxOn` blocks fire the expl3 autoload; Perl's binding has none). The kpathsea crate's own one-time stderr notice (0.3.4 lib.rs:433-434) stays: rust-kpathsea is a general-purpose crate, not latexml-oxide's (DG 2026-11-19).; 3
  - CI — CI under 30 minutes on `main` (workflow edits, a PR tier) and CIPERF's rest (DG 2026-11-12): TC0's test-cost levers (in-process for the non-CLI spawns, eager = streaming checked once per repro, batch68d's per-name `kpsewhich` loops, the long-pole tests, table-driven guards); CITLIMAGE (DG 2026-11-18: held after the numbers) — the Linux shards and asan in `ghcr.io/tkw1536/texlive-docker:<year>` instead of apt's Ubuntu TeX Live: a healthy apt install takes 76-210 s per shard, the image ~4-6 min (scheme-full with docs and sources, ~17 GB; a job-level `container:` runs out of disk, release-dumps.yml:150-171), a speedup only with a slim tag; if apt stalls persist after #907/#915, cache the `.deb`s in actions/cache first; 5
  - PUSHPIPE — `git push` with its output redirected to a file sometimes exits 141 (SIGPIPE) right after the pre-push
    lint's "all checks passed", and nothing reaches the remote; a plain retry succeeds: find the pipe that closes early
    in `.githooks/pre-push` or `tools/lint.sh`; 1
  - CHRONO — (DG 2026-11-18: not replaced for 0.8.0) `chrono` is unmaintained (RUSTSEC-2026-0543, chronotope/chrono#1768, no CVE,
    "no safe upgrade"), ignored with its reason in `deny.toml`; a direct dependency of latexml and latexml_engine for the local
    date/time (`identity.rs`, `source_date.rs`, `tex_job.rs`, `pdftex.rs`) and also reached through `pericortex` 0.2.9 (cortex
    feature, `logger.rs` `chrono::Local`), so the ignore goes only once both are replaced. Replacement: `jiff` (thread-safe local
    zone from TZ / /etc/localtime; never `time`'s `current_local_offset`, which refuses in a multi-threaded process → silent UTC);
    a trial (chore/deps080, not landed) measured, on the distribution recipe, Linux 120 → 120 crates (−chrono −iana-time-zone,
    +jiff +jiff-core), Windows +3 (bundled tzdb), macOS −1; note jiff hours are `i8` (`60 * hour` must widen) and
    `\pdffilemoddate` needs its own `±hh'mm'` formatter, and jiff's `Timestamp` holds years −9999..9999 only; with it PDFMODZ —
    `\pdffilemoddate` at UTC offset 0 gives `D:…+00'00'` where pdfTeX (utils.c `makepdftime`) writes `D:…Z` (`pdftex.rs:351-364`;
    trigger `TZ=UTC`, `\pdffilemoddate{x.tex}`); 3
  - RUSTONLY — load-bearing tools move to Rust (DG 2026-11-26: "tools can survive as python if they are exploratory, but
    long-term we really want to be Rust-only"): `tools/*.py` holds 10 scripts; port the ones CI, release or the guards
    depend on first; 1
  - ISSUE715 — issue #715 (xworld21): telling Perl LaTeXML, latexml-oxide, TeX and the XSLT apart from inside a
    document. The reporter is decoupling his post-processing first (2026-08-22); answer with what exists today; 1
  - AR5IVISTTL — ar5ivist runs Ubuntu 24.04's TeX Live 2023; ar5iv's fleet runs 2025. A TL 2025 base is decided by an
    A/B of the two images on ~100 papers from 2025-26 (missing_file and error counts); arm64 needs a TL 2025 image
    other than the amd64-only `texlive-docker:2025`; 1
  - WINCI-LABEL — (PR #1037's review, documented in the workflow) the top-level `paths` filter gates every `pull_request` event, so
    the `ci:windows` label does nothing on a PR that touches no listed file; and adding an unrelated label re-runs (and cancels) a
    matching PR's Windows run. Run the label path from its own trigger, and key the concurrency group so a label event cannot
    cancel a run in flight; 1
  - FILESPLIT — [code] no behaviour change (DG 2026-12-22, low priority): split `latexml_engine/src/latex_constructs/mod.rs`
    (12,696 lines, 364 functions) into topic submodules that `mod.rs` re-exports, so no caller changes: title and
    `\maketitle` marks, equation rows and numbers, theorems, floats and page registers, panels, index and bibliography,
    environment hooks, `\verb` and boxes. One pull request per topic, moves only, when no open batch touches the file. Then
    the other files over 2,000 lines, largest first: 70 outside the tests, 16 over 5,000 (`font/standard_metrics.rs` is a
    data table and stays). Until then a new mechanism gets its own submodule; 5
  - SEGVTEST — rare memory corruption in test processes (glibc; `#[global_allocator]` is set only in the `bin/*.rs`) and once in a
    release binary. Seen: 4 crash-signal gate runs of ~121 between 2026-11-23 and 2026-11-27, 0 of the 484 before (p ≈ 0.002): two
    SIGSEGV on 2026-11-24 (`114_streaming_complex streaming_matches_eager_on_complex`;
    `perfect_kernel_batchfmmarks::achemso_pieces_no_author_holds_are_unlinked_notes`, dying in `l3backend-pdftex.def`) and two
    glibc aborts on 2026-11-26 ("malloc(): unaligned tcache chunk detected" in
    `perfect_kernel_batch65r::elsarticle_layouts_set_geometry_text_width`; "free(): chunks in smallbin corrupted" in
    `perfect_kernel_batch56::byte_mouth_declare_unicode_character_defines_u8_names`); the same wild-jump form in mimalloc builds
    (1502.06095 on 2026-11-21; 2026-11-23 10:49; 2026-11-26 16:59) and one release-binary crash in 8.57 M comparison runs
    (1108.3676, 2026-12-17: in mimalloc's free list a freed 8-byte block held the text `height`). Kernel records: the achemso
    fault reads through an empty-Vec pointer (8) with a non-zero length in `invoke_token`'s `result.clear()`
    (`latexml_core/src/stomach.rs:4390`), a state the function cannot reach; the streaming one returns to 0x15e (a live stack slot
    overwritten on the one running thread). So something writes where it should not, on either allocator. Since then: 0 crashes in
    the 120 full test runs kept from 2026-12-18 to 2026-12-22, 0 segfaults in run 423 (2.8 M papers) and 0 in sandbox run 413
    (30,079 papers). Dead ends, one line each: valgrind memcheck on both SIGSEGV tests (0 errors, 4 runs); 160 `malloc.perturb`
    runs and 18 traced full-suite loops; 0 of 400 standalone repeats of the achemso test; AddressSanitizer on the four witnesses
    ×50 and `cluster_package_guards` twice (~16k processes, silent); today's tree against #1000's runtime changes reverted, 0 of
    109,548 processes each (at ~3.7e-6 per process ~1e6 per arm are needed); a rust-libxml 0.3.24 arm does not build (36 calls
    need 0.3.26's `Node::with_name`); DRAM ruled out (EDAC 0 corrected, 0 uncorrected in 45 days, no MCE); the allocator ruled
    out; rust-libxml 0.3.25 is not proven the start (a crash came ~7 h before it reached the host); both crashing trees hold #1000
    (rustix) and libxml 0.3.26. Suspected (inferred): a write the tools treat as valid — a stale pointer into re-mapped memory (a
    dead thread's stack, a stacker segment), uninstrumented C (libxml2, kpathsea, libmarpa) or a race. The gates keep cores since
    2026-11-27 (`ulimit -c unlimited` around nextest; apport, `/var/crash`). Next: read the next crash's core; a build with
    mimalloc's `secure` or `debug` feature to name the writer; then ThreadSanitizer on the witnesses and the streaming test; a
    bisect only after; 5
  - DEPS080 — the dependency review's rest (DG 2026-11-17): study `agent_reports/2026-11-18_DEPS080_dependency_review.md` §4-5.
    DONE (chore/deps080): A2 deny.toml notes (the distribution binary ships rhai/smartstring; chrono is direct and via
    pericortex), A4 `once_cell` → `std::sync::LazyLock` (direct dep dropped from 5 manifests). LEFT: A1 marpa fork on `bindgen
    0.73` or pre-generated bindings, publish libmarpa-asf-sys 0.3.2 (−4-5 build crates); A3 refresh the fleet checkout's stale
    lock at the next fleet rebuild (clears the libmarpa-asf-sys license-exception warning); A5 clap `default-features = false` (~6
    crates; CLI help loses colour and "did you mean" — needs DG); A6 size levers in our code (`build_model` as data, DEP-15
    outlining of the top `load_definitions`); CHRONO is its own row; 3
  - MARPALIC — replace libmarpa's LGPL C in marpa (`marpa_obs.[ch]`, GNU obstack, LGPL-2.1+, incl. PERFJ's modified
    `c/marpa_obs.c` overlay; `marpa_avl`/`marpa_tavl`, libavl, LGPL-3.0+) with MIT code, release libmarpa-asf-sys, then
    drop `deny.toml`'s per-crate exception (DG 2026-11-15 "exception now, rewrite later"; license field fixed in 0.3.1);
    with it the fork's pre-existing `cargo fmt` drift in 6 files (PERFJc) — post-v0.8.0; 5
  - UNSAFE937 — (DG 2026-11-20) move away from `unsafe` per issue #937: 110 sites at #935 (~89 shipped, ~21 test-only), almost all
    at OS/C-library boundaries; target ≤ 15 shipped, 0 test-only; every PR byte-identical on a fleet A/B and showing no slowdown
    (user and kernel instructions, task-clock and `strace -c` counts, base vs candidate; DG 2026-11-25). State after phases 0, 1,
    3, 5 and step 1 of 2 (PR 1000, UNSAFE5, UNSAFE6, UNSAFE7): the ratchet stands at 65 keywords, 62 blocks. Left: phase 2
    `malloc_trim` (UNSAFE937.2, a fleet measurement first) and the test-only `mallinfo2` in `tests/112_fragment_yield.rs` (a
    `c_heap_bytes` would take it, 65 → 64; phase 6); phase 4 libxslt (2 shipped; rust-libxslt 0.1.6 `set_max_depth`, publish
    approved after both SHIPs, D-18); phase 6 (signal handlers, macOS 4 / Windows 9 queries, `_exit`, script bindings 4, tests 29
    + test-utils 5). Kept with contracts: `getrusage`, `sysconf(_SC_PHYS_PAGES)`, `TEXMFROOT` (libkpathsea reads `environ`;
    written before a second thread unless a library host resolves before `init_kpathsea()`), `fork`, `pre_exec`. Known trade-off,
    kept (Gemini R4, 2026-11-25): the cortex worker's signal handler relies on `OnceLock::get` being one acquire load
    (`exit_report.rs:212`), and a replacement needs a new `unsafe`; its "re-check on a toolchain bump" has no trigger; 5
  - AR5IV — ar5iv tracker: every open issue (146 on 2026-12-30) has a row or a verdict; a close only after the
    reporter's complaint is checked in the rendered page (the strict check); detail `perfect_kernel/OPEN_ROWS.md` § AR5IV; 3
  - WINSTORE — (DG 2026-11-18, issue 775) the Windows binary ships unsigned: SignPath Foundation declined our free-signing application (re-apply once in heavy mainstream use) and paid signing is out (DG 2026-11-16). Plan: a Microsoft Store MSIX package (Microsoft signs it at certification; registration is free) with a `windows.appExecutionAlias` so `latexml_oxide` runs from any terminal, built in `release.yml` from the same executable as the Releases zip; the publisher (arXiv or DG) is decided with the Store account; the code signing policy then names the signed channel. Still open on the issue: whether the reporter saw SmartScreen, Smart App Control or a Defender detection — post-v0.8.0 (0.8.x); 3

## 19. Math (parked)

Math parsing, MathML output and math spacing: parked (DG) except the named exceptions above; state in `math/MATH_PARSER_AND_ASF.md`.

  - QA20 — Open/close vertical bars (VERTBAR read as MIDBAR): a math RED row (math parked); 1
  - QA73 — `ELIDEOP` renamed to an elision role, together with Perl; 1
  - BD — A `\DeclareBoldMathCommand` delimiter after `\left` (1205.4484, RED); Reach (census 2026-11-24): 3/30k ≈ 279 papers; 3
  - R7 — Presentation-MathML F5 linebreaker (port or drop); 5
  - MATHAB — A/B analysis: skip parsed-math-only changes when the `tex=` attributes are equal — the math parser's limits are wall-clock, 25 of int171a's 81 changed papers flipped under load (`2026-11-13_CL171b_report.md`); 1
  - MSPC — math spacing (#841; OD #1032, #1033, both to offer upstream): `\mathbin{/}` and `\bigm/` lose their class in digestion (tex_math.rs:1194 → :2694), so no space where TeX gives medium or thick (`math-parse/mathbin_slash_keeps_binary_space_red`); the spacing walk (presentation.rs `adjust_pair`) ignores script style, `x^{a\mathrel{\star}b}` 0.278 em where TeX has none (`math-parse/script_style_rel_has_no_thick_space_red`); 3
  - PRESC — prescripts (#837, issue 824): a trailing float script after a prescripted factor, a prescripted bare OPFUNCTION (`scripted_factor_l11`), `{}^*x` (`math-parse/{trailing_float_script_after_a_prescripted_factor,prescript_on_a_bare_opfunction,prescript_star_on_a_bare_identifier}_red`); 3
  - GRMLINT — the math grammar builder (`init_grammar`) shares the stack-frame lint `allow` with the converter; splitting them (#832); 1
  - MCSS — carry an author's row spacing (and other layout MathML Core dropped) through CSS instead of the unsupported MathML 3 `rowspacing` attribute; `\arraystretch{0.8}` writes a negative `rowspacing="-2.0pt"` today (DG 2026-11-14, PR #848 follow-up; low priority; after the cutoff); 3
  - MML729 — MathML Ord spacing (deferred past the cutoff, DG 2026-11-14; branch `fix/mathml-ord-spacing`): the lone-operator rule (a lone top-level `$\pm$` spaced as infix) and the ∇/¬/∀/∃/set-builder `\mid`/`a\|b`/`\colon` spacing (the walk types ∇, ¬, `\mid` by LaTeXML's role where TeX's class differs) await Bruce (QA94); `${}\pm{}$` empty-Ord evidence; `aligned`'s `&-x` prefix minus (medmuskip in TeX); REDs `math-parse/nabla_cdot_is_a_binary_operation_red` (on main; extended on the branch) and, on the branch only, `math-parse/lone_sign_is_an_ord.tex` cases, `sign_after_absent_operand_red.tex`; 3
  - NULLDELIMPOS (after NULLDELIM, pre-existing since #373) — the fence retry (`balance_null_delimiters`) puts the
    stand-in for TeX's null delimiter at the formula's edge, not where the `.` stood, so `w\left.x\right)` reads
    `delimited-)@(w*x)` (the meaning spans `w`) and `\{x\mid x\left(y\right.\}` becomes `{ x | x ( y } )`, which
    fails to parse; when the retry still fails, its inserted nodes are unlinked but not freed (one small leak per such
    formula). Fix: place the stand-in at the null delimiter's `XMHint`; 3
  - EMPTYFENCE (low) — 1,269 empty, id-less OPEN/CLOSE tokens remain in a 635-paper sample from another mechanism (an
    absolute value inside `split`, 0803.0204; an aligned dual's content branch, `tests/parse/opfunction_arguments.xml`
    :1069 `|z_i|`); none is drawn (content side only). Find their source and drop or fill them; 1
  - CHROMEGATHER (post-0.8.0) — Chrome sizes a `display="block"` `<math>` to its ink alone, so `gather*` rows sit 11-13
    px apart (no line strut), inside or outside a cell; Firefox gives 19-21 px. Options: a minimum line height on
    equation cells holding block math, or `display="inline"` for per-row math in equation tables; 1
  - ISSUE80 — issue #80: space XMHints as elided arguments (math, parked); 3
  - EMPTYGROUPUNARY — (issue 991 review, pre-existing; math parked) `${}-b$` drops the `{}` and makes the `−` unary (no
    space); TeX's empty group is an Ord atom, so the `−` is a binary operator with \medmuskip on each side; 3
  - NOTEMARKXMATH — a note mark taken from a formula tag reads the XMath tokens and the MathML text together:
    2509.25166's marks read "∗ † ∗†"; `\renewcommand\thefootnote{\ensuremath{=1}}` gives "= 1 =1"; Perl's `note-mark`
    template does the same (shared); 3
  - TEXTOPCHROME — Chrome sets `\text{x}+\text{y}` tight (`\frac{\text{TP}}{\text{TP}+\text{FP}}`): Chrome 158 gives
    `<mtext>x</mtext><mo>+</mo><mtext>y</mtext>` 0px each side, 3.55px when either neighbour is not an `mtext`; MathJax
    3.2.2 spaces it. Only a sibling that is not space-like fixes it; the Math WG is narrowing `mtext` space-likeness.
    Measure reach first; 3
  - PHANTOMMID-Q1 — two operators around a phantom keep the padding reading: `$f(x)+\phantom{g(x)}+h(x)$` (an absent-
    operand dual needs a lexing change; OD #1141 residual); 1
  - PHANTOMMID-Q2 — a formula that fails to parse keeps its phantoms as padding (`$\left.\vphantom{\frac{a}{b}}\right|_{0}$`
    is unparsed with or without the phantom); 1
  - PHANTOMMID-S — `$f\vphantom{X}(x)$` gets no strut: the only free slot is before the opening parenthesis, where a sibling
    would change the parenthesis's MathML form; 1
  - PHANTOMONESIDE — an empty group on one side of a phantom's relation (`\phantom{{}=}b`) spaces both sides in MathML:
    13.33pt where TeX gives 10.56pt (0.8.0 also 13.33pt); zero the space on the side without the empty group; 1
  - KLUDGEXMATH — (#1127's residual; math park: needs a DG exception like issue 1101's) the end-of-formula pass kludges
    a failed formula (XMath) only when an OPEN/CLOSE is a direct child or an array sits beside a token, where Perl
    kludges every failed formula (MathParser.pm:373-376); the rest keep loose scripts on empty bases
    (`$\cdot\cdot x_{i}$`); the change would move 564 of 2,766 unparsed formulas in 37 of #1127's 71 changed A/B
    papers; 2
  - KLUDGETEXT — (#1127 review Q3, math park) `text=` is the parser's reading, made before the kludge, where Perl's
    comes after it, so one failed cell reads `provesReg@()Var@()` at top level and `(proves ^ Reg) _ Var` nested; the
    batch57 guard pins `J@(i * j)@()` where Perl reads `J _ (i * j)`; its own A/B; 1
  - CHARMATHROLE — (CHARNONBMP review; math parked) a kept `\char"27E6` in math gets `role="UNKNOWN"` (Perl the same), so
    `⟦ … ⟧` does not read as a fence (2608.07362, 25 times by the CHARNONBMP report); give `\char` above 255 in math the
    Unicode math properties a text `\chardef` already gets; 3
  - NUMCTLSPACE — [math] control spaces before a number merge into the number token (`XMTok role="NUMBER"` text
    "  2", `<mn>  2</mn>`), where after a number `3\ \ ` gives `<XMHint name="quad">`. Trigger (pdflatex 0 `!`):
    `\begin{tabular}{|c|c|} $\ \ 2$ & $y\ \ 2$\\ \end{tabular}` and `$\ \ 2$ middle $\ \ 4$`.
    main 9701d298bba | BLKFENCEUNK | Perl: at a cell's or paragraph's left edge `2` | `  2` | `2`; mid-formula `  2` | `  2` | `  2`
    (the edge trim hid it on main and Perl; OXIDIZED_DESIGN_DIVERGENCES #1294). 1912.00362 `&\ \ \ \ 2\mathbb{E}`:
    `<mn>2</mn>` → `<mn>    2</mn>`. Fix in number-token formation (the spaces become a hint, as after a number), not
    in the trim; 2
  - LONEVERTBARCOND — [math] an unmatched `\left| … \right.` holding an array in a cell (`s, ss \left|\begin{array}{l}…
    \end{array}\right.`) is unparsed in Rust where Perl reads a conditional (`|` MODIFIEROP, LaTeXML MathGrammar:261-263); the
    grammar has no rule for a lone LEFT_STRETCHY_VERTBAR (latexml_math_parser/src/grammar/builder.rs:79-92). Surfaced by #1317 (the
    bar was `Γ` before). Witness 1505.04726 (213 formulas); repro: `\mathcode`\|=\mid` then
    `\[\left\{\begin{array}{l} s, ss \left|\begin{array}{l} a \\ b \end{array}\right. \end{array}\right\}\]`; math parked (no
    ar5iv issue); 2
  - STMARYNAME — [math] stmaryrd symbols with no Unicode code point (`\curlyveedownarrow`, `\curlyveeuparrow`, …) go through
    `\lx@nounicode` and print their name (Perl stmaryrd.sty.ltxml:46 the same); ar5iv issue 299 (2210.08663) shows the name 50 times.
    DG 2026-12-11: compose a stand-in rendering from the parts Unicode has; 1
  - RPADITIMES — [math, SHARED] the `rpadding` a narrow space leaves on a token is dropped before an inferred
    invisible times: the pmml spacing walk gives the `<mo>⁢</mo>` no lspace (Perl MathML.pm:344-348, :1229 the
    same). Repro: the MATHEM `\scriptsize` array above (scratch `sp3.tex`: `C₁` and `Γ` run together); "ℂ₁Cat" in
    2210.08663 (`\,\,\textrm{Cat}`, scratch `sp2.tex`); 2
  - MPRPARSE — [math, parked] premises now 2em apart as PUNCT hints still leave unparsed formulas where one premise
    ends in a postfix arrow: 1808.02010 `⟦p_i v̄⟧(σ)↑ \quad σ, e →^γ_Q …` (one more unparsed_math, five more
    ambiguous_math there, one more ambiguous_math in 2210.08663); `Γ ⊢ a₁ : C₁ ⟨2em⟩ Γ ⊢ a₂ : C₂` reads
    `fragments@(C₁, Γ)` inside one colon chain; 1
  - SCRIPTQQUADPARSE — [math, parked] `\[x_{\Sigma\vdash\Gamma\qquad\Gamma;\Sigma\vdash\tau::\star}\]` does not parse
    here (Warning unparsed_math), Perl parses it (the subscript a list, a 1.64em `<mspace>`); the gap now shows on both
    (repro `math-parse/wide_space_in_a_failed_argument.tex` A); 1
  - CASESQQUAD — [math, parked] a trailing `\qquad` in a cases cell (`f(x)=\begin{cases}1,&x>0\qquad\\0,&\text{else}\end{cases}`)
    leaves neither a hint nor padding here; Perl keeps a PUNCT hint (REV_MATHKLUDGEHINT P8); 1
  - SETBUILDERQUAD — [math, parked] `\[\{x : x>0,\quad x<1\}\]` does not parse here; Perl parses it (REV_MATHKLUDGEHINT P4); 1
  - UBRACEROW — [math] an `align*` row whose `\underbrace{…}_{\begin{subarray}{c}=x\\ \text{(by Lemma)}\end{subarray}}` does not
    parse lays its underbrace labels out beside the row, and the row runs past the column (2309.05340 S5.EGx9 Ex40, ar5iv issue
    399). Trigger: `\begin{align*}t&=\sum\limits_{v=i+1}^{n}\ \ \sum\limits_{w=i}^{v-1}\underbrace{\left(i+1\Longrightarrow v\right)
    \left(i\Longrightarrow w\right)}_{\begin{subarray}{c}=x\\ \text{(by Lemma)}\end{subarray}}+…\end{align*}`; settled: not a
    font-size issue, a plain `\underbrace{…}_{subarray}` parses; 2
  - MATHRMSCRIPTW — [math] an upright (`\mathrm`) run in script style measures 0.95× TeX's width:
    `\setbox0\hbox{$\scriptstyle\mathrm{def}$}` is 10.45145pt, TeX 11.01048pt (math-italic `$\scriptstyle def$` is
    exact, 12.64107pt); seen as `\stackrel{\mathrm{def}}{=}` 10.45 vs 11.01pt after XYSTACKSIZER (its sizer takes the
    wider part correctly); a font-metrics question, not the sizer (XYSTACKSIZER review r2); 1
  - MPRCONCL-QUAD — (from the ICONFONTS review) MPRCONCL's `\\` → `\quad` in an `\inferrule` conclusion leaves
    `X \longmapsto \quad Y` unparsed by the math parser (1712.01800: +1 unparsed formula per such conclusion, content kept);
    math is parked — the parser should treat `\quad` after a relation as space; 1
  - BAFENCEREST — [math] what follows or replaces the delimiter in a `\Left`/`\Right` fence is dropped: `\Left{L}{(x}`
    loses the `x` with no Warning (pdflatex prints "L(x"); `\Left{}{x}` warns "Missing delimiter" but loses the `x`
    pdflatex prints. Fix: `tex_math::left_delimiter_glyph` returns the leftover, set beside the fence as the label's
    text; 1
  - ABSORBFONT — [math] math `tex=` reversions and spacing paddings take the font in force when the math is built, after
    the end of input, not when it was digested: a size change before `\end{document}` turns every earlier math `\quad` /
    `\qquad` into `\hskip 10.00002pt` / `\hskip 20.00003pt` (gluing the next letter: `ptb`) and rescales `\,` padding.
    `\documentclass{article}\usepackage{amsmath}\begin{document} Text $a\qquad b\quad c$ and \[ x \qquad y \]
    \footnotesize end \end{document}` → `tex="a\hskip 20.00003ptb\hskip 10.00002ptc"`; Perl the same. Witness:
    2008.11631 (`\footnotesize` before `\printbibliography`; 74 `\qquad` → 0, `rpadding` 1.7pt → 1.3pt once OD #1266
    removed the error groups that used to undo the size); 2
  - MATHTAIL — 2106.09072 (PDFCMP X/P1 34.6; PDFX1): math parse = 96.6 % of instructions (`--nomathparse` 129.3 G → 4.4 G); one merged
    eqnarray (S2.E19, src l.191-196, ~24 |·| pairs, ~224 lexemes, 20,003 and-nodes) samples up to 5000 trees, once for the three bar
    depths (`semantics/bar_depth.rs`, Perl MathParser.pm:813-836), still `ltx_math_unparsed`; the ASF second chance misses by 3
    and-nodes (`ASF_SECOND_CHANCE_AND_NODE_LIMIT` 20_000, parser.rs:287/:2655); control 2107.00424 tree iterator 1.6 % self — math
    parked: data-structure levers first (cheaper build/prune per tree: sampling is 17-33 % of 2310.08196 and 2501.00690, both still
    over 180 s; a tree's evaluation writes ids and roles), any threshold change only by DG ruling (it changes output); reach: count
    papers with > 1 s in tree iteration from a sweep's PARSE_AUDIT — post-cutoff; 5
  - ISSUE585 — issue #585 (nasser1): `\bar`'s `<mo>¯</mo>` looks small. Parity with Perl (`math_common.pool.ltxml`
    :522-523 non-stretchy; ours `math_common.rs` ~:944); the size is the browser's math font (w3c/mathml-core#254). DG
    2026-08-16: await MathML Core; 1
  - SPACESCALE — [math] the parser's space classes are absolute points read as if every font were 10pt (Perl
    MathParser.pm:415 `$HINT_PUNCT_THRESHOLD = 10.0`, "\quad or bigger becomes punctuation"; MathML.pm:383 divides pt by
    10, "Assuming 10pt font!!!!"), while the widths are font-relative: `$x=1\quad y=2$` is two formulas in body text but
    one chain x = 1·y = 2 in `\small` (9.3pt) or `\footnotesize` (8.5pt). Measure each space in quads of the formula's
    own text font (threshold 1 quad; Perl's ladder in quads, `\ ` half a quad) and convert MathML widths by the formula's
    own size; reach first (a lone `\quad` separator inside \small/\footnotesize/\scriptsize: tables, footnotes,
    captions), then A/B, goldens, and a rendered check in browsers that spacing looks right (DG 2026-12-21: attempt and
    evaluate, v0.8.2 only); 3
  - REVQUAD — [math] `{\small $x=1\quad y=2$}` reverts its `\quad` as `tex="x=1\hskip 9.24994pty=2"` (body text:
    `x=1\quad y=2`): the hint's reversion is its width, not the command. Synthetic; 2
  - AMSSUMMACRO — [math] amsmath makes `\sum` a macro (amsmath.sty:338-339), ours is a primitive (OXIDIZED_DESIGN #1100),
    so `\xdef\sum{…\sum…}` never ends (1305.0453); touches every big operator; 2
  - AMSBODY — [math] amsmath reads a display's whole body before it runs it (amsmath.sty:1412-1434); ours reads it live, so
    a catcode change inside the body takes effect, and csquotes' `\@disablequotes` never runs (2202.13253, 2405.19095); an author macro that opens or ends
    a display inside the body is met too late (`pfqc`, `amsbody`, `cdq3`, `mdig2` in the REDPREP tests); 5
  - SCRIPTHBOX — [math] an `\hbox` in a script or under `\scriptstyle` sets its own formula at script size: `$x^{\hbox{$c$}}$`
    has c at 7pt, pdflatex 10pt; synthetic; 2
  - KLUDGEGROW — [math] LOW: each reading of a failed `)+)(` before an array adds an invisible times to it
    (`$\sqrt{\hbox{on $)+)(\begin{array}{c}c\end{array}$}}$`, one more in each enclosing formula, up to three); Perl leaves
    it as it stands; repro `math-parse/nested_formulas_are_read_once` row H; 1
  - NESTUNPARSED — [math] LOW: a nested formula that failed to parse is flagged `ltx_math_unparsed` only when no enclosing
    parse copied it (`failed_xmath_ids` knows it by node); Perl flags it wherever it stands (MathParser.pm:300-303); repro
    `math-parse/nested_formulas_are_read_once` row C; 1
  - MATHRERUN — [math] LOW: a memory stop in math parsing keeps the document with formulas unparsed, although a rerun
    under `--streaming` can sometimes read them all (12 sections of a 1,500-term sum at `--max-memory=1600`); 1
  - BOXSIZESWITCH — [math] a transformed box under a size switch that gives a script's size is enlarged to the text size:
    `\sqrt{\mbox{\scriptsize\reflectbox{R}}}` 10pt (TeX 7, MAIN1453 7), `\overset{\mbox{\tiny\scalebox{1.2}{ab}}}{=}` 12pt
    (TeX 6, MAIN1453 5), `\binom{a}{\reflectbox{\tiny R}}` 7.1pt (TeX 5); under `\text{\normalsize …}` in a script it stays
    7pt (TeX 10, MAIN1453 7). RED repro `boxes-groups/size_switch_around_a_box_in_a_formula`; 0
  - SCRIPTFRACBOX — [math] a box in a fraction in a script: `x^{\frac{\scalebox{0.8}{$n$}}{c}}` 5.7pt (TeX 8), mirrored 7.1 (10); 0
  - SCRIPTTFRAC — [math] `\tfrac` in a script is drawn at 10pt (TeX 7), a 0.8 box in it at 11.4 (TeX 8); a box in a
    nested `\cfrac` is enlarged twice: `\cfrac{1}{\cfrac{\reflectbox{R}}{a}}` 14.3pt (TeX and MAIN1453 10); 0
  - SCRIPTBOXBESIDE — [math] a box beside text in a script: `x_{\mbox{u \scalebox{0.8}{$p$}}}` u 7pt, p 3.9pt (TeX 10, 8); 0
  - NOTMIRROR — [math] `a\not\mathrel{\reflectbox{$\in$}}b` loses its slash; 0
  - SCALEFBOX — [math] `$\scalebox{0.7}{\fbox{$x$}}$` loses its frame; 0
  - TURNEDPARWIDTH — [math] a turned `\parbox` of three lines states 18.9pt where TeX's takes 34, and overlaps the text beside; 0
  - RAISEDFORMULABOX — [math] `\raisebox{-.5\height}{image}` in a formula stands right but reserves no space (22 papers); 2
  - MEMOIRPMOD — [math] the kernel's and amsmath's `\pmod` body is `{\rm mod}` (math_common.rs:1419,
    amsmath_sty.rs:2292); memoir makes `\rm` an Error, LaTeX's `\pmod` uses `\operator@font`. Minimal: memoir,
    `$a\pmod b$`: pdflatex 0, ours 1 Error. Witness math0003117 (3 Errors); 1
  - EQNOOVER — [math] `$$a\eqno x_1\over y_2$$` without braces takes the display's end with the denominator: the number and the text
    after it are lost with no message (synthetic; none in 150 papers with `\eqno`; as before this batch); 1
  - MATHCHARDEFFAM — [math] a class-7 `\mathchardef` takes the family of its definition, not of its use: closed by this batch; 3
  - ALPHAINFAMILY — [math] `{\fam\symsfx a\mathrm{b}\mathbf{c}}`: a math alphabet inside a family in force does not take its letters: one sans name `abc`
    (pdflatex cmss10 a, cmr10 b, cmbx10 c); no paper found; 1
  - PARBOXMATHWRAP — [math] a `\parbox`, `minipage` or `\vbox` in a formula never wraps: a 2cm `\parbox` over a brace is one line of 76px, two in the
    PDF (1304.1952 Eq. 25); two such labels under neighbouring braces run into each other; 1
  - DISPLAYMATHOWN — [math] `{displaymath}` runs a package's own `\[` (oz.sty; 1710.03352, 8 Errors); 1
  - AMSMATCOLSEP — [math] amsmath's `matrix`, `pmatrix` and `cases` measure 10pt too narrow: a `pmatrix` 25pt, TeX 35; 1
  - PSTLABELMATH — [math] a node label inside a formula is read as a factor: `z=w\naput{q}` gives `text="z = w * q"`; 1
  - PSMATRIXTEX — [math] the `tex=` of a formula's `{psmatrix}` shows its `\halign` internals (`\begingroup\global\advance\pscol
    by \@ne…`) in place of the environment; 1
  - BRACEDOPORD — [math] a braced operator alone (`{\cdot}`, `{+}`) is an Ord in TeX, without an operator's spaces: mhchem's
    `\,{\cdot}\,` stands 0.392em from its neighbours where TeX has 0.167em on each side; 1
  - HRULESOURCE — [math source] `$\begin{array}{c}a\\\noalign{\hrule height 2pt}b\end{array}$` has `\hrule height=2.0pt`
    in `tex=`, which TeX refuses ("Missing number"): a rule's specification takes no `=` (tex.web §463); synthetic; 1
  - SIXTIMES — [math] siunitx writes the gap between number and unit, and between units, as an `<mtext>` no-break space
    though the tree holds a product; `2\,\mathrm{V}` gives `<mo lspace="0.17em">` with U+2062, W3C's form for units.
    Same form for siunitx after GECKOGAP (in Firefox it would be 0.34-0.40em wide today); 2
  - NUMEDGESPACE — [math] a space before a number goes into the number (`x=\ 2`, `\,0.5`: `base_xmath.rs`:849-866, Perl
    Base_XMath.pool.ltxml:513-518) and HTML drops a plain one: 645 of 1,341 such spaces, in 101 of 499 papers
    (1110.3839, 1811.08282, 1503.02603). Count a space into the number only when a digit or a separator stands further
    left; it changes what the parser sees (6 XML goldens, 12 tokens), so it needs a parse A/B; 1
  - EMPTYORD — [math] a written group leaves no trace in the XMath: `R={}&x` (25 of 1,500 papers with `align`: 2001.10150, 2507.10032,
    2309.05923) loses the space TeX sets before the empty Ord, `$=b$` keeps one TeX has only in `{}=b`. amsmath's own `{}` before a second
    cell too: `R=&-x` (46 of 859 papers: 2107.01775, 2103.06092, 1612.04382) has the relation's 2.78pt for TeX's 4.44 around the minus.
    Setting it there needs what the XMath lacks: `{-}x` (2508.17139), `\left.-x\right)`, `\binom`, `\qty(…)`, `\neg` have other
    classes. In `aligned` and `split`, `a={}&b` is 9.98pt for TeX's 13.33 (2609.31064; in `align` the cell's padding hides it).
    Record the group, and `\left.`, as `\mbox{}` is recorded; 1
  - MARKEDRELSPACE — [math] a space beside a marked relation is added to the relation's own: `a\;\overset{x}{=}\;b` is 23.91pt for TeX's
    18.89: the parser sets an invisible times on both sides, which takes class space and `\;`, and the `=` draws its own
    beside it; subtract that in `adjust_pair`'s invisible-operator branch, or read `\overset{x}{=}` as a relation; 1
  - RELGLUE — [math] `\colon`, `\implies`, `\impliedby` and `\iff` lack the glue their definitions hold (amsmath `\mskip6mu`,
    `\;` on both sides; `math_common.rs`:888, `amsmath_sty.rs`:2328, as Perl), so before an `&` in `aligned` they stand 2 to
    14pt too narrow: 2304.03539, 2211.09194, 2109.05369 (9 of 741 papers); 1
  - MARKEDBIN — [math] Chrome gives a `+` or `−` with a script or a mark (`a+_nb`, 11.55pt for TeX's 17.67; `\overset{x}{+}`)
    no class space, Firefox does; write it as `lspace` and `rspace`. `a\mathbin{\;\circ\;}\;b` keeps one of its two spaces.
    One function from an XMath item to its TeX class, for boxes too (`\mathrel{\raise1pt\hbox{$x=$}}`, 1106.1903), would
    replace `with_class_of_nucleus`, `item_atom_type` and the drawn `_role`; 2
  - ARRAYCELLEND — [math] the author's space at the end of an `array` cell (`{r}` `x\quad`: 10.00pt in TeX, 0 here and in Perl), and an `@{\hskip 2mm}` (2604.21795), is dropped:
    `rspaces` holds it together with the template's `@{…}` and `\arraycolsep`, which the page's column gap stands for (issue 695's
    guard). `\lx@column@trimright` (`tex_tables/cell_end.rs`) sees where the author's ends and could mark it; 1
  - ATOPLINETHICKNESS — #1663: `mfrac linethickness` holds font-wrapped TeX for `\atop` under a `\fam` font; 1
  - OVERLINEFISAFE — [math] `\overline`, `\overrightarrow`, `\overleftarrow`, `\boxed`, `\d`, `\b` read `#1` inside
    their own `\ifmmode` (`tex_math.rs:1803-1810`; Perl `TeX_Math.pool.ltxml:989`), so `$a\iftrue\overline{AB\fi}b$`
    is 2 Errors for pdflatex's 0. Choose the branch first, read nothing; four files, no dump change; no paper
    known (0 of 53 census candidates); an OD and a KNOWN_PERL_ERRORS number when taken; `PLAN_OVERLINEFISAFE`; 1
  - VCENTERAXIS — [math] `$\vcenter{\hbox{g}}$`: 4.31pt, 1.94pt; pdflatex 5.63pt, 0.62pt (the box is not centred on
    the axis); with VCENTER and VCENTERFILL; `REV_GNF2`; 1
  - VCENTERFILL — [math] `\setbox0\hbox{$\vcenter{\vfil\hbox{A}\vfil\hbox{B}}$}\the\ht0,\the\dp0` is 18.83pt, 0pt;
    pdflatex 11.92pt, 6.92pt; 1
  - EQGROUPEMPTYLEFT — [math] an `ltx:equationgroup` with no child node at all and no labels stays in the document
    (an empty `eqnarray`, `align`/`gather` holding only `\\`); remove it at the end of `rearrange_eqnarray` and
    its amsmath twins, never a group holding only an `\intertext` or a label; `PLAN_EQNARRAYEMPTY`; 1
  - MATHCHARDEFLOCKED — a `\mathchardef\prime="0279` in a PACKAGE or class is refused by the lock and leaves `\prime`
    with no output: every prime of the document vanishes (`tex="A"`), Perl alike. The document's own is its prime
    since SINGLES5. Minimal: a package holding that line, then `$A'$`. Witness hep-ex0603022 (`psmath_old.sty:136`); 1
  - SMASHHEIGHT — [math] `\smash{\bar X}` keeps its height, 8.21 for 0pt; 1
  - BRACEEMPTY — [math] `\overbrace{\hspace{14mm}}` in a node: the MathML drops the space, a tiny brace stands in a
    right-sized box (1510.03434 Figure 11, 3 of 825 papers); 1
  - LAPINMATH — [math] `\rlap`/`\llap` in a formula is `<mpadded width="0.0pt">` without a side; 7 of 14 uses looked
    at stand in math; 1
  - UPPERCASEMATHFIELD — [math] `\MakeUppercase{g $\overline\X$}` gives `\overline{X}_{1}`; pdflatex leaves the math
    alone and lines X_1 (file `u1.tex` item g of `REV_OVLAMS`); 1
  - MATHNEWLINE — [math] `\\` inside inline `$…$` is dropped silently, joining the neighbours into one row (pdflatex
    breaks the line); SHARED with Perl; ar5iv issue 458 (2302.09133 Algorithm 1, one 4,070 px line); 2

## Unsorted (rows folded since the last theme pass)

  - IFDEFINABLENEVERASKED — `\newlength`, `\newcounter` and `\newfont` never ask `\@ifdefinable` (latex.ltx:10252, :10124, :14097):
    they define over a defined name with 0 errors where LaTeX errs (as Perl), and leave a pending
    `\let\@ifdefinable\@rc@ifdefinable` (exercise.sty:844 `\renewcounter`) for the next `\newcommand`. elsarticle's `\newproof`
    refusal (`elsarticle_cls.rs:160`) and `\providecommand` of an undefined name decide in Rust under a document's own
    `\@ifdefinable`, which is not asked. `\newtheorem` under it asks only for a name the document declared before, and with an
    empty definition, so the first declaration stays: `\newtheorem{lem}[thm]{Lemma}\newtheorem{thm}{Satz}\newtheorem{cor}{C}[section]`
    under a macro that records and grants: pdflatex asks `\lem \thm \cor` and prints "Satz 1", ours asks `\thm` and prints
    "Theorem 1"; 3
  - EMPHEQKEYVALERR — [diagnostics] where TeX itself reads a formula's bracket as the option
    (`\usepackage[overload]{empheq}`, `\begin{equation}[a,b) \ni t`, and `\[[a,b)\ni t\]` under `overload2`) pdflatex
    stops with `! Package keyval Error: a undefined.`; ours warns (`unknown KeyVals key 'a'`) and loses the text up to
    the next `]` with 0 Errors. An Error is due where keyval errs, in our keyval reader generally; small
  - EMPHEQOLDMULTLINE — [binding] `\usepackage[overload,oldmultline]{empheq}` without `overload2` leaves `multline`
    amsmath's own (empheq.sty:1044-1066); ours overloads it always (`empheq_sty.rs` `OVERLOADED`), so a direct
    `\begin{multline}[…]` reads an option there. No paper known; small
  - EMPHEQAMSENV — [binding] the manual's originals `\begin{AmSalign}` … `\end{AmSalign}` (empheq.pdf §2.2.2) are not
    defined: `Error:undefined:{AmSalign}` and the rows set as text. No paper looked for; small
  - EMPHEQCLOSEBRACKET — [binding] under `overload`, `\[` is re-pointed to `equation*` and `\]` is not
    (empheq.sty:1039 redeclares both): `\renewcommand{\[}{\begin{equation}}\renewcommand{\]}{\end{equation}}` before
    `\usepackage[overload]{empheq}`, then `\[ a=b \] Mid. \[ [c,d] \]`, gives 2 Errors (formulas right; pdflatex 0).
    No paper known among those that declare `overload`; small
  - EMPHEQUSEREQSTAR — [binding] a document's own `\renewenvironment{equation*}` after `\usepackage[overload]{empheq}`
    is ignored for `\[ \]` and `\begin{equation*}` (pdflatex uses it); same on main; small
  - EMPHEQBRACKETLATE — [binding] `\renewcommand{\[}{\begin{equation}}` in the preamble after empheq: pdflatex is
    unnumbered (empheq overrides at `\begin{document}`), ours numbered; same on main (OD #646's timing); small
  - EMPHEQLETBRACKET — [binding] `\let\oldbl\[` before empheq, then `\oldbl [c,d] \oldbr`: pdflatex prints `[c,d]`,
    ours reads it as the option and loses it with 2 Warnings; same on main; small
  - PLAINLANGBINDING — `\input german.sty`, `\input ngermanb.sty` or `\input francais.sty` in a plain TeX document: the
    language binding runs without the LaTeX format (7-20 Errors: `\providecommand`, `\bbl@main@language` undefined) and
    `"a` stays unconverted, where pdftex prints the umlaut with 0 errors; Rust-vs-Perl not classified; weight: low
  - PLAINBABELDEFAT — a bare `\input babel.def` or `\input plain.def` with `@` of catcode 12: TeX leaves the file at
    babel.def:35-36 (`\ifx\ldf@quit\@undefined` reads as `\ifx\ldf @`), 0 errors, nothing loaded; our binding reads the
    whole file with `@` a letter and raises TeX's `\bbl@opt@layout` Error (1 Error, the text unaffected); weight: low
  - PLAINSTUBNAMES — `\languagename` (`tex_hyphenation.rs`), `\@ifundefined`, `\OptionNotUsed`, `\@addtofilelist` and
    `\@unknownoptionerror` are defined in our plain base, where plain.tex, Perl's TeX.pool and TeX leave them
    undefined; babel.def:701, :1187 and german.sty:47 probe the first two; no paper seen to depend on it; weight: low
  - PLAINLANGATTR — `\input spanish.sty` in a plain document puts `xml:lang` after the paragraph's first letter and
    drops it on a `\noindent` paragraph (pre-existing, exposed by the rows of this batch); weight: low
  - AMSPPTLATEXNAMES — a `\documentstyle{amsppt}` document is not routed as plain and has the LaTeX format's
    `\AtBeginDocument`, so a file that probes the name says LaTeX where pdftex says plain (pre-existing); weight: low
  - MINILTXURLTT — `\input miniltx \input url.sty` then `\url{…}` in a plain document gives 1 Error (undefined
    `\ttfamily`) where pdftex is clean (pre-existing, same on main); weight: low
  - AR5IVCSSHISTORY — an `ar5iv.css` an earlier release wrote into a reused output folder is kept as the user's own
    (with the `Info:resource:` line) instead of being refreshed: `tools/bundled_hashes.py` reads the release tags, and
    no tag holds the bundled `ar5iv.css` (its bytes are fetched at release time from the ar5iv-css release pinned in
    `tools/ar5iv-css.pin`, behind a banner `latexml_post/build.rs` writes). Cure: a second input to the script, the
    banner + file of each pinned ar5iv-css release (needs the network or a vendored list of digests).
  - CSSCRLF — an earlier release's copy that the user's tools re-encoded (CRLF line ends, a byte order mark) is in no
    list and is kept as the user's, with the Info (our own Windows builds write LF, `.gitattributes` `eol=lf`). Probes:
    0.8.0's `LaTeXML.css` through `sed 's/$/\r/'`, or behind `\xef\xbb\xbf`, in the destination: kept, 1 Info.
  - CSSDEVBUILD — a sheet written by a build between two tags (the fleet, an ar5iv resync folder) is in no list: once
    that sheet changes again the old copy is kept as the user's, with the Info. The list holds release tags only.
  - CSSDESTOVERWRITE — pre-existing, the same before this batch: a user's file found on the search path, or named by
    `--css=<path>`, overwrites a different file of that name in the destination without a message (Perl copies only
    when the source is newer). Probes: `--css=/abs/mine.css` over a different `out/mine.css`; a user's
    `LaTeXML-blue.css` next to the `.tex` over a different one in the destination.
  - CSSLINKOUTWARN — pre-existing Warning beside the new Info: with the destination the source folder and
    `LaTeXML.css` there a link to the user's sheet outside it, the log says `Warning:unexpected … resolves outside …;
    not used` and then the Info that the same file "is used as it is" (the link is kept; the status reads 1 warning).
  - CSSHUGE — a very large file under a bundled name in the destination is read whole to be judged (`writer::held`,
    the regular-file arm and the link arm): a sparse 3 GB `LaTeXML.css` costs 3 s and 3.3 GB, a 20 GB one ends in
    `Fatal:oom:alloc_failed`, where the release before this change kept the file and converted. Cure: a size bound
    before either read (no release's bundled file is near 1 MB; a larger file is the user's, kept with the Info).
  - CSSLISTLAG — between a commit that changes a bundled sheet and the next regeneration of the digest list (forced
    before a tag by `bundled_hashes.py --check`), a build from main does not know the latest release's own copy and
    keeps it as the user's, with the Info. Release binaries are not affected. Cure: regenerate the list in the pull
    request that changes a sheet (a line in RELEASING, or the check at pull-request time, which needs the tags).
  - CSSLINKUNREADABLE — an unconfined link under a bundled name whose target the conversion cannot read (mode 000) is
    replaced by this binary's file with no message; the confined case says so with one Info. The target is untouched.
  - AASNOTEINTABLE — [diagnostics] under aastex701 a `\tablenotetext` typed inside a `tabular` or among a
    deluxetable's data errs in pdflatex with or without `\\` ("Missing \endgroup inserted", 101 `!`: aastex701.cls:11967
    sets it as a `\vskip…\vrule` block); ours keeps the note silently, before and after TABLENOTECR. Minimal:
    `\documentclass{aastex701}` … `\begin{tabular}{cc} a & b \\ \tablenotetext{a}{x} c & d \\ \end{tabular}`. Open
    question: silent (content kept) or an Error where pdflatex errs; 1
  - CELLGROUPKEY — [alignment] `group_cell` (`alignment/template.rs`) is applied to every `Template::add_column` caller
    once array.sty is loaded (`\d@llarbegin` defined), not to templates that are array.sty's: columns built by
    cases.sty, IEEEtrantools, numprint, tabu and nicematrix get the group and its `\relax` whenever array.sty happens
    to be loaded, and blkarray's own `!{}` (`blkarray_sty.rs`) has no `\relax`. No paper seen; 1
  - ATEXPRMACROARGS — [alignment] `@{\two}` or `!{\two}` with a two-argument `\two` that boxes its arguments, under
    array.sty: pdflatex errs (101 `!`: the macro takes `\relax` and `\d@llarend`), ours is 0 Errors after CELLRELAX (1
    before). Minimal: `\newcommand\two[2]{\mbox{#1}\mbox{#2}}` … `\begin{tabular}{l@{\two}c!{\two}r} a & b & c\\
    \end{tabular}`. With a `\two` that does not box (`[#1|#2]`) the table is valid and ours now matches the PDF; 1
  - WCOLUMNENDMACRO — [alignment] a boxing two-argument macro at the end of a `w{c}{1cm}` cell reads `\textonly@unskip
    \d@llarend` in TeX (array.sty:463-474: the `\relax` follows the box's end) and errs there (pdflatex 2 `!`); ours
    hands it `\relax`: 0 Errors after CELLRELAX, 1 before. Minimal: `\newcommand\two[2]{\mbox{#1}\mbox{#2}}` …
    `\begin{tabular}{w{c}{1cm}c} a\two & b \\ \end{tabular}`. With a `\two` that does not box the table is valid; 1
  - DIAGBOXLASTCELL — [alignment] `x & y & \diagbox \\ \hline` (array + diagbox, the macro in a row's LAST cell
    with no arguments): pdflatex 0 errors (the macro takes `\\` and `\hline` as its arguments, set in its inner
    tabular); ours 1 Error "\noalign cannot be used here" (`tex_tables.rs`), on 0.8.0, before and after CELLRELAX. No
    paper seen; 1
  - RELAXDIGESTCOST — [performance] a `\relax` digested in a cell costs about 2,950 instructions (measured through
    CELLRELAX's per-cell token); a no-op token should cost a fraction of that. Find where the cell list pays for it
    before another per-cell token (`pcol_prefix_argument_takes_relax`) doubles the cost; 1
  - STARCAPTIONKOMA — `\caption*{X}` in a figure under a KOMA class with the caption package gives a caption `[` and mangled
    panel text. Without kao.sty that is TeX today (pdflatex on TeX Live 2025 prints "X]X": tocbasic.sty:1463-1468 passes
    `[{#2}]` to `\caption*`, which takes no optional argument). Under a paper's kao.sty it is a gap against the oracle: the
    paper-year build (pdflatex on the 2023 tree) prints the clean unnumbered caption, ours the mangled one (scrbook +
    kao.sty, one `\caption*` figure and one plain; `REV_KAOCAPTION` probe `q8_starred`). Under `book` both are clean.
    2608.11246 has one use, in a longtable (another path); no witness of the figure shape. A lead, not looked into.
  - AMSTEXINLINEPRIME — a document that pastes amstex.tex into its own text defines
    `\def\prime{{\null\prime@\null}}`, which now wins as in TeX: every prime glyph is kept, as `{\null ′ \null}`, which
    the math parser does not read as a prime (more `unparsed_math` Warnings; math parsing is parked). Witnesses
    math0112286, math0303323, math0512251; the same code in a separate file our amstex binding answers is untouched; 3
  - PRIMEATBEGINDOCUMENT — `\AtBeginDocument{\def\prime{T}}` in the preamble is refused (hook code runs under the
    files' lock, as for `\text` and `\tag`, OD 1589) where pdflatex prints T; no paper seen; 1
  - AASAMPINBRACES — in an AASTeX table cell a `&` inside a braced argument (`\textbf{\object[IN&1]{X}}`,
    `\textbf{a&b}`'s shape) still ends the cell: the class makes `&` active in its tables (aastex701.cls :8849), so
    pdflatex is clean; ours 8 Errors before SINGLES5 and 7 after (the id read by `\textbf` first); no paper seen; 1
  - ACRODEFEMPTYSHORT — `\acrodef{GPU}[]{graphics unit}`: TeX prints an empty short form ("graphics unit ()"), ours
    the key ("GPU"), before and after SINGLES5 (`\if\relax\detokenize{#2}\relax` in `\newacro`); no paper seen; 1
  - MAINFILEWRAPPER — [io] a `\pdfoutput=1` cover or an `\includepdf` wrapper wins the pdf tie-break, and a body holding
    only `\nocite`/`\bibliography` is a document like any other (shared with Perl; 1803.07519, 1710.11487, 1802.06274,
    1805.05206, 1010.3330); the rule "a body that prints nothing loses" waits for the owner's ruling; 2
  - MAINFILESEVERAL — [io] several numbered top-level documents (a cover, the paper, an erratum) are arXiv's joined PDF;
    ours converts the first only (2202.08381); belongs with issue 1680; 3
  - MAINFILE17 — [io] main-file picks no rule covers yet: the pdf marker picks a secondary document, an extensionless
    `\includegraphics` of a shipped pdf being no marker (shared with Perl; 2305.01922, 1908.05205, 2201.10413); a cover
    letter wins the alphabet (1901.08771); a paper titled "Appendix: …" loses to a class template (2006.06500);
    `arxiv.tex` reading a large `main.tex` (2406.14703); 2
  - MAINFILELAXINPUT — [io] an absent `\input` TeX reads inside a group is not counted, so the broken candidate stays
    and converts with 1-2 Errors where a whole document stands beside it: `\resizebox{\textwidth}{!}{\input{nowhere}}`,
    `\AtBeginDocument{\input{nowhere}}`, `\newcommand{\readit}{\input{nowhere}}` then `\readit`, `{\input{nowhere}}`
    (synthetic; no paper found). Counting plain groups is rejected: "no control word precedes" cannot tell a plain
    group from a second argument (`\parbox{3cm}{\input{x}}`), and would not cover the `\resizebox` shape; 3
  - MAINFILEIFDEF — [io] etoolbox's `\ifdef\foo{a}{b}` (no `\fi`) reads as an open conditional, so an absent
    `\input{nowhere}` after it is not counted and the broken candidate stays with 1 Error (synthetic; no paper found); 3
  - UNKNOWNBASEOWNNAME — [bindings] under a class whose base class the scan cannot name, no pool name is LaTeXML's
    alone, so a document's own `\newcommand` of a name our binding has is refused silently, as on 0.8.0. Confirmed under
    standalone, ctexart, scrarticle, tudscrartcl, powersem and tudscrdoc: `\documentclass{standalone}` + `\newcommand{\bibname}{Own bibname}`
    … `\bibname.` prints "Bibliography." (pdflatex "Own bibname.", 0 `!`; before LOADCLASSCOMPUTED "Own bibname.").
    Unaffected: scrartcl, scrbook, scrreprt, scrreport, ctexbook, memoir, and every `\renewcommand`. About 84 of TeX Live
    2025's 655 `tex/latex` classes are of the kind. Fix: resolve "not known" from the base classes actually loaded at run
    time (`note_base_class`). No paper seen: 0 of 62 converted change; 1
  - LOADCLASSNOTALOAD — [bindings] a `\LoadClass` that is only named, where the scan does not see it, still makes a
    literal-base class "not known" (the cost of UNKNOWNBASEOWNNAME): in the text of a command not named like a message
    command (a class's own `\lx@complain{do not \LoadClass twice}`, `\detokenize{\LoadClass}`), and in a branch another
    conditional than a literal `\iffalse` skips (`\iftrue\else\LoadClass{\lx@nobase}\fi`). A `\noexpand\LoadClass` or
    `\protect\LoadClass` outside a message stays a load on purpose (the macro built runs it). No TeX Live class and no
    paper seen; 1
  - LOADCLASSREADASNAMED — [bindings] the reverse: a literal `\LoadClass{article}` that TeX runs is taken as only named
    after `\ifx…\iffalse` or `\unless\iffalse`, or as the argument of a macro named like a message command
    (`\def\onwarning#1{#1}\onwarning{\LoadClass{article}}`), so article's names count as LaTeXML's alone and mdwlist
    under such a class gives 1 Error (`undefined:\me@err`; pdflatex 0 `!`, 0 Errors before LOADCLASSCOMPUTED). Fix:
    `files_read` lets `only_named()` silence a load by a macro or of no known name, never a literal one. None in the
    5,174 class files of papers that load a class, nor in TeX Live 2025; 1
  - CTEXARTCHAPTERNAME — [bindings] `\documentclass[fontset=none]{ctexart}` + `\newcommand{\chaptername}{Own}` …
    `\chaptername.` prints "Chapter." (pdflatex "Own.", 0 `!`); before and after LOADCLASSCOMPUTED alike. No paper seen; 1
  - LOADCLASSLITERALMISSING — [bindings] a literal `\LoadClass{name}` whose file is neither installed nor shipped is
    skipped and the class's code still counts as all known (`files_read`); a macro's value of that kind (hcletter.cls:106
    `scrlettr`) leaves it unknown. No paper seen; 1
  - BAMULTICOLUMNTEX — [markup] blkarray's `\BAmulticolumn{2}{c}{n}` puts `\lx@intercol\hfil n\hfil\lx@intercol` into
    `tex=` (pdflatex 0 errors; before and after LETPEEK); 1
  - TITLEPAGEIFUNDEFINED — [frontmatter] two tests of the name still find our `\@maketitle` under `report`, where LaTeX
    has none, and the class's page is lost (0.8.0 lost both too): `\ifx\@maketitle\@undefined` or `\ifdefined` in the
    class's `\maketitle` (the replay makes the name `\relax`, not undefined: `title_page_replay_tokens`, sect05.rs), and
    `\@ifundefined{@maketitle}` as the class loads (the kernel's predefinition stands). No paper seen; 1
  - TITLEPAGENEWCMDTWICE — [frontmatter] a `\maketitle` run twice whose body `\newcommand`s `\@maketitle` in a group:
    pdflatex prints both pages whole; ours prints a labelled store's line ("Dissertation Committee: …") for the first
    only, and nothing of a second page set in `{titlepage}`, as with `\def\@maketitle` (0.8.0 too). No paper seen; 1
  - TITLEPAGEDEPOSITNOTRUN — [frontmatter] a class's `\@maketitle` that LaTeX's title-page `\maketitle` never runs
    (report.cls:175-207) is printed: `\LoadClass{report}\def\@supervisor{Prof. Carol}\newcommand\@maketitle{Supervised
    by \@supervisor}` with LaTeX's `\maketitle` (pdflatex 0 errors, no such line); `\def` since 0.8.0, `\newcommand`
    with OD 1631. Fix: the deposit (`has_title_block`, sect05.rs) asks what `own_maketitle()` asks. No paper seen (54 read); 1
  - TITLEPAGEREPLAYTWICE — [frontmatter] a class's own `\@maketitle` page and then LaTeX's saved `\maketitle` prints the
    own page twice over `report` (once in 0.8.0): `\let\oldmaketitle\maketitle\renewcommand\maketitle{\def\@maketitle{…}
    \@maketitle\oldmaketitle}`. Fix: `\lx@replay@maketitle` (sect05.rs) runs nothing where LaTeX has no block; 1
  - TITLEPAGETITLING — [frontmatter] `titling_sty.rs:99` always defines `\@maketitle`; titling.sty only without the
    title page (`:116`, `:166`), so a class's `\newcommand\@maketitle` over `report` with titling is lost (0.8.0 kept it); 1
  - CLASSFLAGDEFINED — [expansion] a flag that a class's `\maketitle` sets (`\def\flagx{IN}`) reads as defined before
    `\maketitle` runs: `\ifx\flagx\undefined` is false (0.8.0 too; cause not traced); 1
  - GULLETFORLISTFALSEPOSITIVE — [diagnostics] `\@for` over a macro list of 20,000 items ends in
    `Fatal:Timeout:Recursion`, a window of 2 tokens (0.8.0 too); pdflatex is clean; 1
  - WARNINGFLOODCAP — [diagnostics] nothing bounds repeated Warnings (2509.22524's loop: 764,431, a 154 MB log, before
    UNDEFSTUBID). Perl has `MAX_WARNINGS`, unset by default (`Common/Error.pm:378-391`, `Fatal('too_many_warnings')`); 1
  - NATBIBOPENHOOK — [binding] a paper prepends to natbib's `\NAT@@open` ("Knuth's (1984)"): undefined in ours, one
    Error each in 2611.19505 and 2611.21904, no text lost; the hook runs once per author in natbib and once per citation in
    ours, so a patched hook needs a citation written key by key; `HOSTILE_SINGLES9` A holds the plan; 3
  - PRO12ADRESSTWICE — [frontmatter] pro12's `\adress` runs twice and its notes are dropped, 4 papers;
    `RC3_FMNOTEDROP` F3 (medium to hard, shared emitter); 2
  - REPLAYDROPNOTES — [frontmatter] a replayed `\maketitle` whose result is discarded takes the title page's notes
    with it, 13 papers; `RC3_FMNOTEDROP` F4 (hard); 3
  - EMAILHREFTAIL — [bindings] `\email{{\tt a}\href{mailto:a}}` (REVTeX 4-1: 1105.2533, 1212.3250, 1403.7538) and
    svjour3's `\email\href{mailto:x}{x}` (2504.21506; `sv_support_sty.rs:207-214` takes `\href` alone as the address):
    2 to 4 Errors, pdflatex 0 `!`; `RC2_PROBEL` C1, C3; 1
  - BBLFIELDTAILHREF — [bibliography] a field of a biblatex `.bbl` that ends in `\href{u}` with its text missing: TeX
    takes the format's `\isdot` or the unit's end as the text and prints nothing (biblatex.sty:4618-4630,
    biblatex.def:567), ours is an Error; 12 papers; needs DG's word on what the page shows; `RC2_PROBEL`; 1
  - CITEKEYCARETS — [input] `^^` notation in a `\cite` key swallows the rest of the paper: the key is read with `^` as
    "other", so `^^%` is not reduced and its `%` starts a comment (math9902024; Perl `Core/State.pm:587-598` the same,
    a KNOWN_PERL_ERRORS entry is due); `RC3_UNDEF153` D2; 1
  - AXODRAWVARIANT — [pictures] a paper's own `axodraw_3.sty` gives 27 commands a trailing width argument; our binding
    keeps stock axodraw's shorter forms and prints the widths as text (nucl-th0408034, nucl-th0412041); read the arity
    from the shipped copy; `RC3_PICARGLEAK` A; 1
  - PSCONTINENTALPOINT — [pstricks] `{0,25}` is 0.25 (TeX's continental decimal point); our length reader stops at the
    comma, so the radius is 0 and ",25" is printed (1807.08463; the radius as in Perl); EASY; `RC3_PICARGLEAK` B; 1
  - PSARROWSKEYTEXT — [pstricks] pstricks takes any argument between the options and the `(` as `arrows=…` key text
    (pstricks-arrows.tex:18-28), ours only one that looks like arrows, so `\psline[…]{->, arrowsize=5pt}(…)` prints it
    and loses the arrow size (1907.00817; Perl `pstricks_support.sty.ltxml:126-133` the same); `RC3_PICARGLEAK` C; 1
  - FEYNMANTEX — [pictures] five papers (cond-mat, hep-ph) `\input feynman`, a file TeX Live no longer has: its
    arguments are printed as text; joins the deferred Feynman family of `DEFERRED_FAMILIES.md`; `RC3_PICARGLEAK` D; 1
  - AMSMATHREDRAW — [loader] a paper that ships amsmath 2.13 under another name (`amsmathred.sty`, 2003.08153; 2
    census papers) reads it raw, and raw `split` inside `equation` breaks: 47 Errors; `RC3_BODYLOSS` B; 1
  - PSTPLOTPUTLEGACY — [legacy TeX] today's pst-plot loads pstricks-add, whose `\Put` replaces the author's own
    `\newcommand{\Put}` (1603.08937, 3 Errors): pdflatex on TeX Live 2025 fails alike, arXiv's tree did not; a
    paper-year question; `RC3_BODYLOSS` B4; 1
  - OSUDISSERT96 — [frontmatter] `osudissert96-mods.sty:749-826` keeps the title page in a `\@maketitle` that
    `\maketitle` itself defines by `\newcommand`: what batch TITLEPAGENEWCMD does not cure of it; 13 papers;
    `RC3_TITLELOSS` L1; 1
  - QEDBOXEMPTYSPAN — [markup] every svmult theorem ends with an empty float-right span where no end mark is due
    (`ntheorem_sty.rs:147`); the old page's `$\square$` there was wrong (2104.01973); EASY; `RC3_FORMULAFALL`; 1
  - FORMULASINSVG — [tools] `kit/fullrun/diff.py` does not count formulas inside an `<svg>`, so labels that moved into
    a drawing read as lost: 2,268 papers, 101,317 formulas of the last run; `RC3_FORMULAFALL`; 1
  - XETEXCHARCLASSLOOP — [diagnostics] gloss-korean.ldf:637-668 loops on `\XeTeXcharclass` without end where the
    primitives are undefined: 1.42 million Warnings, a 306 MB log, 6.4 GB (2509.22524, `compiler: xelatex`); 0.8.0
    stopped after 0.8 s; the undefined-name part is batch UNDEFSTUBID's, the persona is DG's question; `RC3_OOM22` M2;
    2
  - FLEETOOMLARGE — [memory] ten papers of 1.2 to 6.6 MB of TeX (up to 115,353 formulas, 185 MB of XML) meet the
    worker's 5632 MiB address-space limit (`cortex_worker.rs:203`); they convert under 8.9 GB; a larger limit for them
    or less memory in post-processing; `RC3_OOM22` M3; 2
  - MAINFILEWRAPPERDOC — [input] 15 papers of the last run are converted from a wrapper or conference template with
    its own `\begin{document}` whose body `\input`s the complete paper: a driver's veto should not hold over a file
    that has `\documentclass` and `\begin{document}` itself; needs DG's word; `RC3_GENERICERR` B; 2
  - AFTERASSIGNBINDINGFRAMES — [assignments] a token pending from `\afterassignment` is lost or moved when a group
    opens before the assignment (`\afterassignment\x\bgroup\count0=1`): TeX keeps one global slot (tex.web §1269),
    Perl and ours one per frame; two designs failed because assignments inside our own bindings then fire it early; 10
    papers with 1 → 6 Errors since 0.8.0 (hep-ph0101132's `\dojournal`); parked with its rows in
    `scratch_PARKED_AFTERASSIGN/r2`; `ADV_AFTERASSIGN`, queue 203; 3
  - AFTERASSIGNINPUT — [assignments] `\afterassignment\x` followed by `\input{f}` fires inside the file name:
    `missing_file:[FIRED]f`, the file and the token lost; `\savebox0{a}` loses the token; no group is needed; no paper
    seen; `2026-12-31_payload_AFTERASSIGNGLOBAL_r2`; 1
  - ZREFCOUNTERPROP — [references] `\zref[counter]{a}` prints `??` (pdflatex "section"); `HOSTILE_ITEMIDCOUNTER`
    `h15`; 1
  - ITEMREFMARK — [references] a `\ref` to an item of `{itemize}` prints "• ‣ 1", pdflatex "1";
    `HOSTILE_ITEMIDCOUNTER` `h12`. So does an item of its own label in an `{enumerate}`, which steps nothing in TeX
    (latex.ltx:15979 `\@item`) and so names the item before it: `\item A \item[] B \label{x}` prints the section's number
    for "1", `\item[y] B \label{x}` prints "y"; no Warning; 1
  - POSTALLOCFATAL — [post, memory] libxml2 allocates from the C library: with no address space left it returns NULL
    and the subtree is dropped (`latexml_post/src/document.rs:1460`, `:1516`), exit 0, formulas left as TeX text;
    rust-libxml answers `Ok` for a failed attribute or text. Reach in the last full run: one status-3 page. Cure needs
    a rust-libxml release (queue 210); guard = a switch that fails the Nth allocation; `RC3_POSTALLOC_2026-12-31`; 2
    (v0.8.2 until DG answers)
  - XSLTUNKNOWNERROR — [post] "XSLT transformation failed: Unknown error": 39 papers of the last full run, 17 of them
    convert alone; cause not known; `RC3_POSTALLOC_2026-12-31`; 2
  - POSTXMATHEARLY — [post, memory] Perl removes the `XMath` as each formula is done (`Post.pm:393`), ours at the end
    (`latexml_post/src/math_processor.rs:307`): a possible saving of memory on formula-heavy papers, not measured; 1
  - TASKSLABELORDER — [lists] `\begin{tasks}(2)\task a\task b\end{tasks}` puts each label after its body in XML and
    HTML text ("a a) b b)"; pdflatex "a) a b) b"), base alike; look at the rendered page before filing;
    `REV_ITEMIDCOUNTER`; 1
  - ANCHORCELL — [tables] a regression against 0.8.0: `\hypertarget{HA}{}` or `\index{x}` alone in a cell or row of
    `@{}l@{}` loses its anchor or entry, so `\hyperlink{HA}{…}` has no `href`, no Warning; widens KNOWN_PERL_ERRORS
    625; 0 hits in 919 and 1,500 papers; 1
  - COLORBOXSWATCH — [tables] `\colorbox{red}{\hspace{1cm}}` (or `{}`, `\strut`, `~` inside) in a cell loses its
    colour, alone in a row the row; Perl too; `isSkippable` looks into the `\hbox`; 1 hit in 1,500 papers; 1
  - EQNROWINK (corrects the row) — not `equationgroup_join_rows`: the cells are already empty when it runs. Also lost: a row
    holding only `\footnotemark`, with its number. Same repro; 1
  - ROWCOLORLAST — [tables] `\\ \rowcolor{red}\end{tabularx}` without a last `\\`: the painted row is lost; in
    `tabular` the colour lands on the row above; 1
  - INKPREDICATE — [tables] one answer to "does this draw?" for `holds_ink` (normalize.rs) and `first_ink`
    (`util_text.rs:321`): the template reading (`prints_only_arguments`, `util_text.rs:640`) moved into core,
    closure-built constructors declaring that they draw or only mark a place; replaces the list `DRAWN` and covers
    SIZELESSINK's marks; `MATRIX_ROWINK` section (c); 3
  - DOENDV — [alignment] a tab or `\cr` read while a box opened in the cell is open closes it with one Error (tex.web
    §1131; 2304.12827 loses text since #1542). Moved from v0.8.1: 40 papers have false cell ends on main, which it
    turns into lost text. Round 2 is planned in `MATRIX_DOENDV` section 4: the debt of an inserted closer lasts for
    the alignment, an unowed right brace at the cell frame is deleted, a progress guard at `stomach.rs:1843`, `\fbox`
    counts two braces (`sect12.rs:690`), a bound on the salvage. `t/z6.tex` (`multline*`: `a \\ b & \egroup c`) is 101
    Errors + Fatal on main; 4
  - FBOXBRACES — [boxes] `\fbox` and `\colorbox` count one brace where latex.ltx:16186 has two, so
    `\fbox{\parbox{2cm}{a & b}}` in a cell is 5 Errors with text lost, pdflatex 1 ("Misplaced alignment tab");
    `sect12.rs:690`, `color_sty.rs:639`; step 4 of DOENDV, can go alone; 1
  - BREQNTEXTDOLLAR — [binding] `$…$` in breqn's `{dmath}` errs twice a pair, pdflatex 0: `define_dmath`
    (`breqn_sty.rs:42`) lacks `\lx@math@in@hbox`; witnesses 2008.09561, 2505.00001 (28 Errors); 1
  - TAGBEFOREBRACE — [amsmath] `\tag0{$B_4$}`: amsmath.sty:2777 drops what stands before the brace;
    `read_commands_before_brace` (`amsmath_sty.rs:3557`) stops at it; Perl too; witness 2405.05404; 1
  - YFONTSINMATH — [binding] yfonts' `\textfrak{…$_2$…}` in math errs (yfonts.sty:116 is `\DeclareTextFontCommand`;
    `yfonts_sty.rs:28-31` a bare group); witness 1902.08439; 1
  - DISPLAYENDBRACE — [math] a `{` or `\begingroup` left open at a display environment's `\end` puts the rest of the
    paper in the formula (`\begin{equation} R = M_{F_{(l+2)} \end{equation}`: pdflatex 2, ours 7; kernel `\[` right);
    4 of 378,710 papers, cond-mat9407056 (101 Errors + Fatal → 13); plan `PLAN_DISPLAYENV` 5b item 5; 2
  - FRAMELABELTOPLINE — [drawings] a `\fcolorbox` or `\framebox` label in a `picture` shows its top rule only beside
    the text (the text's box paints over it) and its right rule only at the text's height: 1403.4069 Figures 9 and 11,
    both browsers, 0.8.0 to main; 1
  - TEXCOLUMNLETTER — [alignment] the `tex=` of a formula drops a cell whose whole text is the letter of its `b{…}` or
    `m{…}` column: `$u=\begin{tabular}{b{1mm}b{1mm}} x & b \end{tabular}$` (array.sty) keeps `x&\end{tabular}`; `p{…}` is
    right, the cell itself is kept. `trim_column_template` (`tex_tables.rs`) takes the letter for the template's. On
    0.8.0 too. Synthetic, from the shape of math0310457's `b{1mm}` tables; 1
  - SIZELESSINK — [tables] alone in an `@{}l@{}` cell, what draws at no size of ours still loses its row (0.8.0 and Perl
    keep the first; pdflatex prints all): a rule in a box of no size (`\vbox to 0pt{\hrule width 10pt height 1pt\vss}`,
    `\hbox to 9pt{\hrulefill}`: `tex_box.rs` records no width for it), and marks around blank content (`\underline`,
    `\uline`, `\sout`, `\overline`, `\boxed`, `\cancel`, `\sqrt{\ }`), a `\colorbox{red}{\phantom{XX}}` at `\fboxsep=0pt`.
    `holds_ink` knows neither a rule's stated size nor a background. No paper in 919; 1

  - PARSCAN — [perf] every vertical-mode `\par` scans its box list backwards (`last_own_index`, `stomach.rs`; a second scan
    since #1575): quadratic for TeX-as-program papers, time-limit Fatal (2503.24187, 34,584 words; the only known paper). A
    private `BoxList` with a tail memo; byte-identical output, instruction counts before and after. In `stomach.rs` and
    `tex_paragraph.rs`: never open beside GROUPDEPTHLIMIT, CYCLEMOUTHPOS, EQNARRAYEMPTY or PICTUREPAR; `RC_FILELOOKUPCOST`,
    `PLAN_PARSCAN`, `BRIEF_PARSCAN`; 3
  - TABTEMPLBRACE — [alignment] latex.ltx:16652-16675 wraps every l/c/r column of the kernel tabular in braces, so a cell's
    stray `}` … `{` pair is forgiven; ours lacks the `}` token in the v-part: all text after the table lost (1212.2151; Perl
    alike). Site `tabular_bindings` (`latex_constructs/mod.rs`), not under array.sty. After DOENDV
    (`tex_tables.rs`) and CELLRELAX (`alignment/template.rs`); `latex_constructs/mod.rs` is shared with FOOTMARKSCAN,
    UNICHARPROTECT and ABSTRACTSTORERULE; needs the full comparison and a perf check; `PLAN_TABTEMPLBRACE`,
    `BRIEF_TABTEMPLBRACE`; 3
  - FMSUPERSEDED — [frontmatter] `\author{\outauthor}` whose expansion reaches `\@author`, then the real `\author`:
    `group_cut.rs:45` indexes block 1 with block 2's positions and panics (2408.00859; since #1481). With it the
    net must not hand on a store that cannot be typeset where the note is digested (jasatex `\AU@grp`). Needs its
    hostile set (2104.04331, 1712.00617); `RC_FULLRUN_PANIC` M2, `RC_CASCADE2` U5; 3
  - SHORTSTACKCR — [alignment] `\shortstack{a\cr b}` or `\tabularnewline` in a stack inside an array.sty cell: latex.ltx
    reads the body in an `\ialign`; ours rebinds only `\\`, so the `\cr` ends the outer cell: 6 Errors since #1542
    (2407.01793; 2 papers). Older and wider than that: in a kernel `p{}` column (also tabularx `X`, `align*`, `array`,
    `cases`, `pmatrix` per `ADV10_ALIGN` fact 6) the stack's `\cr` costs 8 Errors and all text after the table, on 0.8.0 too
    (pdflatex clean). Plan: the stack also rebinds `\cr`, `\crcr` and `\tabularnewline` to its row end (`sect13.rs:260-274`)
    and every alignment takes `\cr` back at its begin (`tex_tables.rs`: after DOENDV); DG to rule between that and a real
    `\halign` for the stack; `RC2_ENDGROUP` B2, `PLAN_CELLGROUP3`; brief to write; 3
  - CYCLEINPUT — [diagnostics] a box loop over an `\input` file's equal lines is called a cycle:
    `\setbox0\hbox{\input{eqh}}` with 40,000 lines of `a\hbox{}b\hbox{}%` ends in `Fatal:Stomach:Recursion` (a 4-box window
    held for 50,176 boxes) where pdflatex is clean, base and head alike; a Mouth token's file position reaches the gullet's
    fingerprint (`gullet.rs:1837-1840`) but not the stomach's span salts. Fix: feed every file read's position into the span
    history, or sample the current Mouth line once the guard is active; no arXiv witness; 1
  - DOCSTYLECLSFIRST — [io] `\documentstyle{X}` takes the `.sty` binding and the paper's `X.sty` although the paper
    ships `X.cls` (latex.ltx:18622-18624, latex209.def:143-154): cond-mat9805272; `tex_job.rs`
    `\lx@documentstyle@impl`; needs a population first; `RC_SINGLES` C; 3
  - ADDITIONINMACRO — [binding] a `\let\path` inside a macro body of tikz's files counts as "tikz defines `\path`", so
    the document's `\newcommand{\path}` is refused and every "path" of the text is read as verbatim (1 paper).
    `binding/additions.rs` `defines` must not count definitions inside macro bodies; needs a comparison;
    `RC_SINGLES2` J; 3
  - BIBCITEWRAPPED — [xref] `\b@<key>` holds `\lx@bibcite@label{key}{label}` where LaTeX's holds the label; a paper's
    own author-year splitter runs away to `\par` and the rest of the paragraph is lost (gr-qc0006032; since
    #1456). `\b@<key>` expands in one step to the label; touches #1456's guards. After BIBCITEBOUND (same file);
    `RC_SINGLES3` O; 3
  - PICNEST — [digestion] text in a picture, then `\put`, opens a picture inside the text (`find_insertion_point`
    tries an auto-opened intermediate first; Perl alike): 38-69 pictures deep, `Fatal:post:convert` since #1335
    (9 papers). A rule keyed on fractional openability, eight guards; every insertion passes there: only with a
    clean full comparison. `RC_FULLRUN_POST` G1, `ADV_DEEPTREE`; 5
  - ABSTRACTSTORERULE — [frontmatter] the general rule that replaces the name `abstract` in `additions.rs` `KEPT`: a paper's
    definition that only STORES (its body assigns and typesets nothing) does not take the name of an element-printing
    addition; one that prints in place does. The definers must pass the body (`latex_constructs/mod.rs` ~:308, `state.rs`
    ~:6944, `defs/general.rs` ~:58). Its own batch; closes ABSTRACTWORD, ABSTRACTOWNHEAD and ABSTRACTNEVER where the class
    has no abstract; 5
  - AASDDATADECIMALS — `\decimals` written after `\startdata` in a deluxetable: the class only sets a flag there and no
    cell is split (aastex701.cls:12024); ours splits the `D` cells from that row on, the same text in two cells. Also
    emulateapj, whose class has no `D` column: ours splits. Markup only; small
  - ACRONYMEMPTYTEXT — `{\small \acro{A}{…} \acro{B}{…}}` round entries leaves an empty `<text/>` in the open phrase;
    markup only; small
  - ACRONYMIGNORESPACES — a space after `\acro{K}{long}` is printed where acronym.sty:347 ends in `\ignorespaces`
    (`\acro{D}{Delta} \emph{emph}`: pdflatex "Deltaemph", ours "Delta emph"); small
  - ACRONYMITEMPARA — a blank line inside an `\item`'s text in `{acronym}` is a line break in one `definition` phrase,
    where pdflatex sets two paragraphs; no word lost; small
  - ACRONYMPRINTONLYUSED — `[printonlyused]`: an `\acro` entry never used is still listed (pdflatex leaves it out);
    older than the list change; small
  - ARABTEXGROUPMODE — four arabtex papers end with group or mode Errors of another cause: 2212.06468, 2310.14819,
    2606.13218 (`\endgroup` "Attempt to close non-boxing group" and `\endlx@list`), 2608.13580 (`\hbox` "Attempt to end
    mode restricted_horizontal"); the same before and after SINGLES4; 2
  - ARABTEXUTFHANDBACK — in utf8 Arabic text the binding gives a `_` or `^` back to LaTeX (the script Error) in
    `\LR{…}`, `<…>`, `\footnote` and `\marginpar`, the hand-backs of the manual probed against pdflatex. Silent where
    pdflatex errs: any command or environment arabtex itself rejects there ("Illegal arabic command": `figure` with
    `\caption{a_b}`, `\parbox`, `\section`, `itemize`, `tabular`, `minipage`, `\setbox`), and text inside math inside
    the Arabic text (`$\text{a_b}$`, `$\mbox{c_d}$`: pdflatex "Missing $", ours 0 Errors, the formula unchanged); 1
  - ARABTEXUTFTRANSLIT — under `\setcode{utf8}` arabtex transliterates the ASCII in Arabic text (utfcode.sty:37-72):
    digits print as Arabic-Indic digits, `word` as ورد, `_` as a filled box and `^` as an Arabic glyph; ours prints each
    as typed (with ARABTEXRAW); 1
  - ENUMITEMNEWLISTGROUP — `{\newlist{glist}{enumerate}{1}}` then `\begin{glist}` outside the group: TeX 3 errors
    (the environment is local), ours 1 Error ("The environment {glist} is not defined"), the item's text kept; the
    same before SINGLES4; 1
  - ENUMITEMUNKNOWNTYPE — `\newlist{x}{nosuchtype}{2}`: enumitem.sty:1736 raises "Unknown list type" (pdflatex 1
    error), ours is silent, before and after SINGLES4; 1
  - FOOTNOTELOCKED — a document's own `\def\footnote#1{[#1]}`, `\let\footnote\textbf` or `\renewcommand\footnote`
    is refused by the lock (`sect03.rs`, `locked => true`): standard notes where pdflatex prints the document's form.
    Older than SINGLES4; to check against the charter's lock rules before any work; 1
  - MULTIBBLOWNCITE — a paper's own `\renewcommand\cite[1]{[MINE #1]}` after `\usepackage{multibbl}` is refused under the
    kernel's `\cite` lock, and the binding's `\cite` then reads `[note]{list}{keys}` from a one-argument call: 4 Errors and
    the next token lost (`\cite{ka} $x_1$`; pdflatex: "[MINE ka] x1"). No paper known; natbib's unlock
    (`natbib_sty.rs` `\cite:locked`) is the model; small
  - NEWTXNOTARG — newtxmath.sty:2995-3004 and newpxmath.sty:2548-2557 define a one-argument `\not` without the `\ifx`
    chain; ours keeps the kernel's atom there, so `\not{\step}` with a one-argument `\step` is 8 Errors where TeX has 4
    (no paper seen); 1
  - NOTAMPERSAND — `a \not&= b` in `align` under txfonts: pdflatex 12 errors (the one-argument `\not` takes the `&`),
    ours 0 Errors, before and after SINGLES4; 1
  - NOTNEGSPACE — `\not\!\!E_T` and `\not{\!E}` are read as the slash applied to the negative space
    (`not@(negthinspace) * E`), with and without txfonts, before and after SINGLES4; 1
  - THMTOOLSREFNAMENULL — `\declaretheorem[refname={theorem,theorems},Refname={Theorem,Theorems}]{thm}` puts an
    uncounted `<ERROR class="undefined">\null</ERROR>` in the `autorefcap` tag (same on main); small
  - TXFONTSNOTLOOKUP — txfonts.sty:1049-1058 (and newtxmath.sty:2995, newpxmath.sty:2548) look up `\not<name>`, then
    `\n<name>`, before drawing a slash: `\not u` prints ν, `\not e` ≠, `\not i` ∋ in the PDF, ours a struck letter. Not
    bound: the lookups would rename almost every negated relation, and our `\n…` table has defects to fix first
    (`\nleq` means "not-less-than-nor-greater-than"; PLAN_SINGLES4 lists four more); 2
  - TXFONTSNOTODD — under txfonts and pxfonts `\not` now reads one argument as TeX does, so where TeX's own output is
    garbage or an error ours follows it, without a message in all but one: `\not{\!\!E}_T` (TeX prints "E=≠T"),
    `\not\hspace{-3pt}p` (TeX 2 errors, "−3ptp"), `\not\frac{1}{2}` ("12" after an empty fraction), `\not\text{R}`,
    `\not\mathcal{R}`, `\not\mathbf{R}`, `\not\operatorname{R}` (the command takes the `\fi`), `{a\not}=b` (TeX 6
    errors, ours 6). The one with a message TeX lacks: `\not\overline{AB}` (pdflatex 0 errors, a rule over nothing and
    then "AB") is 2 Errors and an `\lx@text@overline` in `tex=`, 0 Errors before SINGLES4 (row OVERLINEFISAFE). None in
    the 70 papers converted; a Warning for an argument that is a command with arguments is the open question; 1
  - UNICODEMATHPRIME — under unicode-math a preamble `\renewcommand\prime{T}` is now the meaning of `'` and `^\prime`
    (`f^{T}`), where lualatex prints the prime: unicode-math sets `\prime` again at `\begin{document}` and its `'` does
    not go through `\prime` (derived from lualatex's output). The unicode-math binding should set its `\prime` there.
    Minimal: `\usepackage{unicode-math}\renewcommand\prime{T}\begin{document}$f'$ $f^\prime$ $f''$`; no paper seen; 1
  - TINYSOLUNDEFINED — 2512.04755 main.tex:145 `\TINYSOL` is undefined with us though the paper's `defs.tex:154`
    defines it (1 Error; not investigated, no minimal input yet). Weight low.
  - TABULARNEWLINEINCASES — `\tabularnewline` inside amsmath `cases` is `Error:unexpected:& Extra alignment tab`
    (pdflatex clean; before and after LETPEEK): `\[ f = \begin{cases} a & \text{if $Z$} \tabularnewline c &
    \text{otherwise} \end{cases} \]`. Witness 2512.04755 appendix.tex:3669. Weight low.
  - STALELETCOMMANDS — [expansion] the same before `align` with a prime where one kernel command that peeks stands
    between: `\section`, `\section*`, `\cite`, `\footnote`, `\item`, `\\` in text, `\emph`, `\textbf`, `\hspace*`,
    `\vspace`, a theorem with `[n]` (pdflatex 0, ours 2 Errors each). No paper seen. Fix: declare each after
    `\meaning\@let@token` in pdflatex; never `\ref`, `\title`, `\textcolor`, natbib, cleveref, which peek nothing. With no
    peek between, `align`, `split`, `gather`, `eqnarray`, `\matrix` and `\halign` err in pdflatex too; 1
  - LLNCSURLPROVIDE — [binding] llncs defines `\url` at its load, llncs.cls:899 at `\begin{document}` and only where it
    is undefined: an author's `\providecommand\url[1]{[#1]}` or `\newcommand\url` loses (no Error). Fix: svmult's hook
    (`svmult_cls.rs`); 1
  - BACKENDCODES — [loader] a paper that makes `<` active in the preamble lets the expl3 backend file the kernel
    reads at `\begin{document}` run away: the page is empty, Fatal, in 0.8.0 too (Persian and Arabic papers
    2012.11204, 2206.04503; pdflatex of TeX Live 2025 fails the same way, arXiv's tree of the paper's year does not).
    The kernel's own file is read under the format's character codes (`sect02.rs`); queue 214; 1
  - OLDEXPL3NAMES — [binding] papers that ship a package calling old expl3 internals: 2010.13675 (October 2020
    `mathcommand.sty`, `\__xparse_check_definable:nNT`, 19,949 words), 1303.3705 and 1305.2825 (an old l3keys);
    pdflatex 2025 stops too. The few old names mapped to today's, or TeX Live's copy read: queue 215; 1
  - UNDERLINEEMPTYDISPLAY — [math] `\underline{$$B}` in text: pdflatex sets the argument in an `\hbox`, where `$$` is
    an empty formula, 0 Errors; ours 2 Errors. Witness hep-th0110088; 1
  - BIBACCENTROW — [xref] an accent in a bibliography field takes a `\\` that the recovery made into a table entry
    (1605.01318); `RC_WORSE_BUILD`; 1
  - CENTERINGSPLIT — [alignment] `\centering` before `{split}` in a table cell (2104.08258, 2412.15658; also in
    0.8.0), unless AMSLABELRULE cures it; `RC_WORSE_BUILD`; 1
  - XYITALICPAREN — [sizing] a closing parenthesis after an italic letter in an xy label is measured 0.78pt too wide
    (1604.06411, `f)`); `RC_WORSE_GRAPHICS`; 1
  - ABSTRACTSTOREPRINT — [frontmatter] a class whose `\@maketitle` prints its own abstract store (AEA.cls:667, :704)
    prints the default text "Your abstract here, please." beside the abstract the binding read; the same in 0.8.0
    (1905.02956, 1 census paper); 1
  - AATABLEFOOT — aa's `\tablefoot{…}` is an unnumbered "Notes." block under the
    table (aa.cls:1784-1793; v9.3 :1724-1733, 2605.00988's copy), each `\tablefoottext` after its "(a)" mark; ours is a
    numbered `\footnote` with those notes nested in it (OD 1327) that steps the footnote counter (`aa_support_sty.rs`,
    Perl's `aa_support.sty.ltxml:228-230`), so
    the body's notes after a table count too high, and under `\fnsymbol` the tenth errs. 369 census papers; the markup
    needs a ruling. Witnesses 1712.04796, 2605.00988; 2
  - ECAIAUTHORFOOTNOTE — ecai.cls:415-425 renews `\footnote[mark]` inside `\author` to print the mark as given; the
    binding (`latexml_contrib/src/ecai_cls.rs`) has no footnote handling, and the note is text in the creator. Witness
    2306.12654; 1
  - ELSARTFRONTMATTERGROUP — elsart's `{frontmatter}` opens no group here (`elsart_support_core_sty.rs`, Perl's
    `elsart_support_core.sty.ltxml:28-29`), so a `\renewcommand\thefootnote` inside it stays in force and the body's
    notes are `*`, `†` where the PDF has 1, 2. Witness astro-ph0412126; the bare `\frontmatter` form's witnesses to
    re-convert: 1111.1604, 2007.04268, 1309.1731; 1
  - EVERYDISPLAYREADER — prbplug.sty:424-426 puts a macro delimited by `$$` in `\everydisplay` and makes `\equation` a
    list with no display math; our locked `{equation}` fires `\everydisplay`, and the macro reads to the paragraph's
    end ("Paragraph ended before \@displaysetup was complete"). Witness cond-mat0204316; 2
  - MISSINGSIZEFILES — a raw class whose size file no current TeX tree has (siam10.clo of CMSLATEX.cls, aps10.sty of
    reviewtex.sty) leaves latex.ltx's placeholder `\normalsize`; pdflatex stops on the same file. Shipping stand-ins
    needs a ruling. Witnesses cond-mat0012229, 1203.6123; 1
  - SOURCEBOOKFRONTMATTERCHAPTER — sourcebook.cls:459-460 steps the chapter counter in `\@makechapterhead`, after
    `\frontmatter` too; our locked `\chapter` never runs the class's head, so the resets on `chapter` are missed.
    Witness hep-ex0106056; 1
  - MNSTYFNSYMBOLCOPY — an mn.sty read through a stub mn.cls is taken as the mn binding's stand-in copy, whose
    `\@fnsymbol` (mn.sty:1630-1633) is kept to the copy's own code while its `\thefootnote` is the document's: the
    marks come from LaTeX's table of nine, "Counter too large" past it. Needs a ruling on stand-in copies. Witness
    1104.5093; 1
  - IOPARTNOTESYMBOLS — iopart.cls:297-310 prints every note mark as `\fnsymbol{footnote}`, whatever `\thefootnote` is,
    from its own table († ‡ § ‖ ¶ + * ♯ ††); the binding prints LaTeX's `\thefootnote` (1, 2, or * † under `\fnsymbol`),
    as Perl's. The numbers agree, the glyphs do not; in a minipage the class repeats one symbol. All papers with notes
    of the class's 345 in the census change; 1
  - MNAPPENDIXFIRSTSECTION — [bindings] mn, mn2e, mnras: with no `\section` before `\appendix`, the appendix's first `\section`
    does not go back to numbers (mn2e.cls:606-615): `X\footnote{a}\appendix\section{Q}Y\footnote{b}` ⋆ †, pdflatex ⋆ 1.
    `\lx@begin@appendix` takes `\section` without the class's wrapper (`declare_notes_by_symbol`); no paper seen; 1
  - BIBUNITSTYLE — [bindings] a bibunits unit's list takes one global style: `\bibliographystyle{unsrt}`, unit,
    `\bibliographystyle{alpha}`, unit gives unsrt for both where bu1.aux, bu2.aux have unsrt and alpha (`aux_record.rs`
    `note_style`); no paper seen; 2
  - BIBUNITMAINLIST — [bindings] with units and a main `\bibliography`, the main list repeats the units' entries (3 for
    pdflatex's 1); no paper seen; 1
  - DMTCSOWNMAKETITLE — [bindings] a document's own `\renewcommand\maketitle` under dmtcs-episciences still turns the notes to
    (i) (`\lx@maketitle@body` runs all the same); no paper seen; 1
  - MNSECTSTY — [bindings] sectsty over an mn copy replaces its `\section`, so the notes stay ⋆ † ‡; ours number them; 1
  - DISPLAYAMSBRACKET — amsmath's `\[` is `{equation*}` around a real `$$` (amsmath.sty `\mathdisplay`), here an
    environment's display with no `DISPLAY_FORMULA` mark: a single `$` ends TeX's display and leaves the environment's
    group open, ours ignores it; a `\[` whose `\]` is lost reads the rest of the document as one display. Cases (amsmath
    loaded; pdflatex `!` / ours): `\[a$ b\]` 4 / 1; `\[ a $b$ c \]` 2 / 2; `\def\eat#1{}` + `\[ a = b,\eat\] that is,
    words $c$ more.` 3 / 6; `\[ a = b$ following text.` 2 / 5; `\[ a = b $$ following text.` 1 / 0. Sketch: `\[` marks
    the environment's frame with its own flag (as `\lx@display@in@hbox` in fleqn_sty.rs) and `\lx@dollar@default` ends
    that environment at a single `$`; an author's `{equation*}` carries no flag. Nine formula
    shapes in 25 contexts (paragraph, lists, note, caption, heading, boxes, cells, `\bibitem`, title, four classes): of
    the 23 cells that still lose words after KRN28 (77 before), 13 are this shape, 7 table cells (DISPLAYPCELL and
    `l` cells), 2 `\title`, 1 DISPLAYBIBITEM. `{equation}a+b$ text` loses the rest of the document too. RED repro
    `expansion-primitives/display_environment_single_dollar_red`. Deferred: in 378,710 logs (every 8th paper) no author's
    lone `$` ends a display environment, and the rule would cut three valid equations (1309.7763, 2008.09561, 2505.00001:
    `$…$` in an `\hbox` display); it needs the number kept and the author's `\end` owed.
  - PROGRAMSTYBAR — program.sty makes `|` active in math (a variable name up to the next `|`), so `$d|_p$` reads to the
    line's end and the formulas after it cascade: `\usepackage{amsmath,program}` + `$d|_p$ …` + `\[a(d,p) \le
    b(d|_p).\]` 7 Errors, pdflatex 9 (it errs too: "Variable name ended by end of line"). Witness 2304.12827 (233
    Errors, 232 after KRN28; not a display rule). First check arXiv's own log for the paper.
  - DISPLAYSTOPEND — the other commands of tex.web §1046 (`mmode+stop`, `vskip`, `hrule`, `un_vbox`, `valign`) do not
    insert the `$` that ends a formula; `\par`, an environment's end, an input's end and a display opener do (KRN28).
    `$$ a = b \vskip 3pt c $$` 0 Errors, the display whole (pdflatex 4); `\input amstex` + `\document $$ a=b
    \enddocument` 1 Error "Closing tag ltx:document whose open descendents do not auto-close" (pdftex 2: the pair), the
    fourth Error of `perfect_kernel_batch66e::amstex_tag_argument_errors`. LaTeX's `\end{document}` is reached through
    its `\par`.
  - DISPLAYBIBEND — `\begin{thebibliography}` met in an open formula nests `<bibliography>` in `<XMath>`: it builds its
    section without `\@startsection`, and no test by meaning tells it from `\begin{minipage}`, which a display may hold.
    `$$ a = b ⏎⏎ c = d $$` + `\begin{thebibliography}…` 6 Errors, pdflatex 7, main 0 before KRN28 (the blank line did
    not end the display). RED repro `expansion-primitives/display_stray_at_a_bibliography`.
  - DISPLAYBIBITEM — a `$$` left open in a `\bibitem` is not ended by the next `\bibitem`: the items up to the next blank
    line become math (`\bibitem{a} One $$a+b text` + `\bibitem{b} …`: 5 Errors, 7 before KRN28; pdflatex keeps them).
  - DISPLAYBIBFIELD — in a biber entry a display with a lone `$` inside `\emph{…}` or `\footnote{…}` of a value (`$$a+b$ in
    $x$ and $$c$ more` in a note) breaks the entry's end: 10 to 14 Errors, "Attempt to end mode restricted_horizontal",
    the text after the bibliography lost from its next display on; before KRN28 too; pdflatex 2 to 3, all printed.
  - DISPLAYENVINBOX — `\end{align}` or `\end{eqnarray}` over an open `$$` or `\[` in `center`, a list item or a theorem
    loses the paragraph after it (4 to 6 Errors; before KRN28 too; pdflatex keeps the words); `$$a+b\endequation mid`,
    also through a `\let`, is not ended (2 Errors, "mid" lost; pdflatex 0).
  - CAPTIONINFORMULA — a `\caption` met in an open formula is digested in it, the formula ending only at `\end{figure}`:
    `\begin{figure} $ a = b` + `\caption{C}\end{figure}` has the figure and the caption right (1 Error, pdflatex 1) and
    `\lx@tag`, `\lx@@caption`, `\@@toccaption` in the formula's `tex`, as on main. TeX's `\@caption` runs `\par` first.
  - DISPLAYENVHEAD — a heading in an open environment's display (`\begin{equation} a = b + c + d` + `\section{Next}`,
    amsmath's `\[` too) ends it with 0 Errors and loses its last box, the "d" (pdflatex 3): `\@startsection`'s old
    `end_mode`, kept where `insert_dollar_sign` does not reach (sect04.rs). As on main; `$`, `$$` and kernel `\[` are
    cured (KRN28).
  - DISPLAYENVPAR — a blank line in a display TeX ends there and ours keeps, 0 Errors, as on main: `{displaymath}`
    (pdflatex 3), `$$` in a `p{}` cell (4), plain `\eqalign`/`\matrix`/`\pmatrix` with a blank row (pdftex 8).
    `\displaylines` with a blank row loses its first row (`$$\displaylines{a=b\cr ⏎⏎ c=d\cr}$$`: pdftex 7, ours 5, no
    `a=b` in the XML).
  - DISPLAYPCELL — a `$$` display in a `p{}` cell carries no `DISPLAY_FORMULA` mark (unmarked inside alignments), so a
    single `$` there is still ignored: `\begin{tabular}{p{4cm}} cell $$c$ d text \end{tabular}` 2 Errors, pdflatex 1.
    RED repro `expansion-primitives/display_single_dollar_in_a_p_cell`.
  - INLINEPFEND — an open `$` in an environment whose end code is a macro around a binding's end command (amsart's
    `{pf}`, `\newenvironment{pf}{\proof}{\endproof}`): `\begin{pf} one $ a = b \end{pf} Next words.` keeps the QED and the words
    after it in the formula and the proof (1 Error, as on main; pdflatex 2, the proof closed). Looking into the macro
    cut formulas at a `\\` where the end code is `\\` (refused in review; control row
    `formula_line_break_in_an_environment_ending_with_one_kept`).
  - FOLDEDTEXTAMSPPT — amsppt's `\foldedtext\foldedwidth{…}{…}` is undefined, so a valid `$` in its text errs "Missing $
    closing display math." (math0309133, math0403255, math0611396: 60 Errors); a binding row of its own.
  - INDEXTWOARG — a two-argument `\index{symbols}{rho@$\rho$}` inside `\[…\]` reads its second argument as a display
    group, each `$` an Error (math0612850, 76 of 83 Errors). Cross-reference: KRN-33 (`\phantom{$$}`, hep-th0005133).
  - OVERLAYCOPYOPTIONS — [bindings] a copy read after its binding loses the options it gives its base:
    `\LoadClass[twocolumn]{elsart}` in `elsart9.cls` is a repeat of a loaded class, `\if@twocolumn` false, no Warning (0.8.0
    the same). Fix: hand them to the binding as `\PassOptionsToClass` before the route loads it; 1
  - OVERLAYBASETEXT — [bindings] a binding that reads the paper's text to choose a meaning (`shipped_class_text`, about 45
    files) gets the overlay's text on the copy route, not the base's: under `\LoadClass{elsart}` + restated `\address`, `\d` stays
    the dot-under accent where every shipped `elsart.cls` makes it the differential (`elsart_support_sty.rs:50-68`;
    `$\int x\d x$`; 0.8.0 the same). Repro `loader/overlay_of_elsart_keeps_its_differential_red`. Fix: a text that loads the bound
    class stands for the shipped base's own text. No paper seen; 1
  - OVERLAYREWORDS — [bindings] a two-line wrapper that rewords its base (`\LoadClass{elsart}\renewcommand\Elproofname{Beweis}`
    + a new `ack` heading) is a copy by "half of its own names" and the binding's words stay, no Error (0.8.0 the same).
    Repro `loader/overlay_rewording_its_base_red`. Fix to weigh: a copy only where a restated body calls a name nobody
    defines. No paper seen; 1
  - AMSPPTPROTECTEMPTY — `\let\protect\empty` (label.def's shape) under `\documentstyle{amsppt}` with `\_` or `\$`: a
    Fatal (on 0.8.0 too), pdftex clean: the LaTeX pool's robust wrappers run the document's `\protect` and call
    themselves. Cure: when the AMS pool arrives on a loaded LaTeX pool, every wrapper `\X` is let back to its `\X␣`, as
    `amstex.rs` does for `\-`. Minimal input: `\input amstex \documentstyle{amsppt} \let\protect\empty \document a\_b
    \$5 after \enddocument`; 2
  - AMSLATEXNAMESLATE — as in Perl: an AMS pool that arrives after the document's own definitions (`\input amstex` below
    them) replaces those of names only LaTeX's amsmath has, `\eqref`, `\And`, `\substack`, `\genfrac`, `\lvert`,
    `\square`, `\mathbb`, … (pdftex keeps them; `\[` and `\]` are kept). No paper known (47 of the census read). Minimal
    input: `\def\eqref#1{(#1)} \input amstex \eqref{a} \bye`; 1
  - AMSPPTOWNBRACKETS — the `\documentstyle{amsppt}` twin of the kept `\[`: `\def\[{\left [}\def\]{\right ]}` above
    `\input amstex \documentstyle{amsppt}` gives way to the amsmath binding's `\[` (1 Error, an equation in the formula;
    0.8.0 too; pdftex clean), the LaTeX pool having a `\[` of its own there. Cure: keep a `\[` whose definition is the
    document's (`get_origin()`) in `amstex.rs`, tried and green. No paper known; 1
  - NEGTHICKTEXT — as in Perl (latex_constructs.pool.ltxml:2472): `\negthickspace` in text prints a U+2004 space where
    TeX kerns back (amstex.tex:316, latex.ltx's `\tmspace`); `\negmedspace` prints nothing. Minimal input:
    `a\negthickspace b`; site `sect07.rs` `define_negative_tmspaces`; 1
  - PLAINPROTECTBODY — as in Perl (TeX_Math.pool.ltxml:989-991, math_common.pool.ltxml:543-544, :655): the bodies of
    `\underline`, `\overline`, `\overrightarrow`, `\overleftarrow` and `\hphantom` begin with `\protect`, so in a plain
    document whose own `\protect` is `\noexpand` they err (3 Errors, on 0.8.0 too; pdftex clean). `\underbar`, which
    runs `\underline`, errs with them since OD 1636 (0 → 3 Errors), and the rest of its paragraph goes into a formula.
    No paper known (18 plain papers naming `\protect` read, none moves). Minimal input: `\def\protect{\noexpand} \underbar{a} after
    more words \bye`; 1
  - ALIGNPLAINAUTO — `\align a&=b\\ c&=d\endalign` in a plain document without `\input amstex` loads the amsmath binding
    but no LaTeX pool: 8 Errors (`\@equationgroup@numbering` undefined; 0.8.0 the same). pdftex errs too, `\align` being
    undefined there; 1
  - BOXEDINTEXTAMSTEX — `\boxed{y}` in the text of an AMS-TeX document warns that `\fboxsep` is not a register (0.8.0
    too; the frame is kept), and in a box inside a formula, `$x\hbox{\boxed{c}}$`, the frame is lost, in LaTeX too;
    pdftex frames both. Site `amsmath_sty.rs` `\boxed@text`; 1
  - CLASSNOTEROLE — [frontmatter] a class's own "* Corresponding author" note, alone in the emptied author cell of its title
    block, stands as a footnote below the title block, not on the creator it marks (Science China classes, 104 papers;
    2309.07117). Fix: a title-block note after `\@author` handed to `write_role_notes` (`frontmatter/insert.rs`), its creator
    found by the e-mail in it; 1
  - CLASSNOTEEMAILHELD — [frontmatter] the same note reads "(email: )", or is a bare "Email:" (2506.11521, 2303.11117), as
    the deposit holds `\@authoremail` empty; the e-mail is the creator's contact. As 0.8.0. A note of such a store alone
    (`\footnote{\@address}`) is a mark with no text (no paper seen). Fix: the label goes with the
    held store, or the note reads the store; 1
  - CLASSCONTRIBUTIONSHELD — [frontmatter] SCIS2025.cls:266, SCIS2019.cls:240 `\dag\@contributions` in that note is lost
    (`Warning:frontmatter:unclaimed_store`; pdflatex prints it, 0.8.0 lost it): the class's refused `\author` never sets
    its `\@onlyoneauthor`, so its title block takes the one-author branch; with it set, the sentence is there. Witness
    2303.11117. Fix: what the refused `\author` sets beside `\@author` is replayed (`frontmatter_stores.rs`); 1
  - MAKETITLEBODYNOTE — [frontmatter] a `\maketitle` that sets a note itself, beside its `\@maketitle` or with none, loses it:
    the replay gobbles `\thanks` and its copies there (`\let\footnote\thanks … \@author\footnote{…}\@thanks`; pdflatex
    prints it, 0.8.0 lost it), as does one whose `\@maketitle` takes an argument. Fix: a live `\thanks` in the whole replay,
    its doubles measured first (`title_cited_*`). Lost there too, the cause not found: `\footnote[0]{Communicated by …}`
    (amsa.cls:100, 1810.05437), `\footnotetext[0]` (ijimai_article.cls:239, 2412.10710); 1
  - BLOCKTHANKSTWICE — [frontmatter] a `\thanks` written out in the title block is a queued entry, not typeset there: with a
    store of the document in it (`\thanks{\@fund}`) the store is handed on again, and a block measured in a box first
    queues it twice; its text is read past the block, so a macro local to it is undefined (1 Error). pdflatex prints one;
    0.8.0 the same but for the measured one. No paper seen. Fix: set it in place, as a copy of it is; 1
  - STORETWICENOTE — [frontmatter] a class macro that stores a field and forwards it (`\def\TTL#1{\gdef\@TTL{#1}\title{#1}}`, epl2.cls,
    gsp.cls), with a note in it: the note is written twice, from the frontmatter and from the title block that prints the store
    (pdflatex once). A class that copies `\thanks` inside its `\@maketitle`, or not at all, did so before too. No paper seen.
    Fix: a store that equals a claimed field sets no note of its own in the block; 1
  - EMPTYFORMULAMARK — [notes] a `\thefootnote` that is an empty formula (`\ensuremath{\ifcase\value{footnote}\or *\fi}` at 0) is
    written `mark="$$"` and shown on the page (2312.11547); pdflatex prints no mark. Fix: an empty formula is no mark; 1
  - ITEMEMPTYLABELHEADING — [document] a heading as the first thing in `\item[]` of a list that ends is "isn't allowed in
    <ltx:item>" (1 Error, content and order kept); after a labelled `\item` it is an inline sectional block, 0 Errors.
    Witnesses 1802.01334 (1), 2505.09041 (5), 2303.11450 (1), 2205.05054 (4); 0.8.0 the same, pdflatex 0; 1
  - ITEMAFTERLISTCLOSED — [document] in a list never ended, an `\item` after a heading is "isn't allowed in
    <ltx:section>", 1 Error each: the heading closed the list. pdflatex 0. New with LISTEND for a class's `\list` (0
    before), as before for the kernel's bare `\itemize`; an ended list is right. `\itemize \item a \section{B} \item c`. None
    of 11,264 papers with such lists. Fix: close only when no `\item` of the same list follows; 1
  - ROSTERVBOX — [bindings] `U \vbox{\roster\item k} W`: W starts a paragraph of its own where TeX goes on in the line. Fix:
    `\lx@amsppt@roster@group@ends` leaves horizontal mode only for a roster opened in the box's own list. No paper seen; 1
  - FOOTNOTEPARAGRAPH — [document] a `\paragraph{…}` in a `\footnote` is 1 Error, content kept (0.8.0 the same, pdflatex 0). No
    paper seen; 1
  - IFPROTECTEDMACRO — [expansion] `\if` and `\ifcat` do not expand a `\protected` macro (TeX does, tex.web §506; Perl does
    not, TeX_Logic.pool.ltxml:42-50): `\protected\def\p{C}\if\p C` is false, and since UNICHARPROTECT so is `\if ℂC` with `ℂ`
    declared as `C`. `ExpandedIfToken` (`tex_logic.rs`) reading with `Some(true)` cures it, but first every `\protected` body of
    ours must begin as LaTeX's: `\if\relax#1\relax` on `{\itshape see}` then prints "itsee" (`\not@math@alphabet` begins with
    `\relax`, latex.ltx:14076), `\if#1\empty` on `\textbf{x}` takes the other branch (`\hmode@bgroup`, :9914), and `\url` and
    `\enquote` err after `\if#1\relax`. No paper seen in 440; 2
  - LISTCOPYLT — [bindings] `\lx@longtable@caption@nostar[]{}` (`longtable_sty.rs`) and `\lstlisting@makecaption[]{}`
    (`listings_sty.rs`) hand an empty `[short]` on for none, so `\caption{Using \mm}` in a longtable, whose write errs in pdflatex, is as silent
    as `\caption[]{…}`, whose text is not written. Fix: tell the two apart (`\@dblarg`, as the kernel's `\caption`); 1
  - CAPSTANDINS — [kernel] a caption that ends in a robust command of two arguments, `\caption{One \ts}` with
    `\ts` = `(#1,#2)` under hyperref: pdflatex 0 errors, "One (,)"; ours 2, the visible text "One": `\lx@format@caption@@`
    (`sect09.rs`) puts one `\lx@empty`, `complete_list_copy` one for each argument lacked. Synthetic; 1
  - LISTCOPYCOND — [kernel] an `\addcontentsline` that writes only under a condition (`\ifshow…\fi`, or only for `toc`): the
    copy's last macro errs twice where pdflatex, writing nothing, has none; only running the command would tell. Synthetic; 2
  - LISTCOPYFRAGILE — [kernel] a fragile command that is a constructor of ours (`\footnote`, `\footnotetext`, `\bm`,
    `\boldsymbol`, `\makecell`), last in a `[short]` and without its argument, errs in pdflatex's write; ours is silent, as 0.8.0,
    the words kept (`\section{A \bm}`: 2 Warnings, one for each reading). Synthetic; 1
  - LISTCOPYSTEP — [kernel] a list copy that is digested runs a global step again: `\section{Task \ex} Then \ex{}` with
    `\ex` = `\stepcounter{q}Q\arabic{q}#1` ends in Q3 where TeX has Q2 (0.8.0 the same; also `\section{Task \ex{}}`, before
    LISTCOPY too). Fix: a copy keeps none of the global steps of its reading. Synthetic; 2
  - TOCFOOTNOTE — [post] a contents entry made from a title with a `\footnote` shows the mark and the note's text:
    `\tableofcontents\section{Foot\footnote{note text} of ()}` under hyperref gives "1 Foot11 1 note text of ()" (0.8.0 the
    same; no `<toctitle>` where it equals the title, Perl latex_constructs.pool.ltxml:639-640). Fix: strip notes there; 1
  - LISTCOPYTITLE — [bindings] `\begin{lstlisting}[title={A \ro}]` with a robust `\ro` of one argument: pdflatex 0 errors, ours
    2, 0.8.0 the same. Synthetic; 1
  - MAKETITLERELAX — [frontmatter] under a class whose `\maketitle` is `\relax` after its first use, a supplement that sets
    `\title` and `\author` again REPLACES the paper's title and authors, silently (0.8.0 the same); 2511.13049. Site
    `\lx@maketitle@cleanup` (`sect05.rs`); `HOSTILE_CLASSGAPS`; take it first; 2
  - AUTHORVALUES — [frontmatter] an author item made again after its counter moved on gives a wrong or lost name, note,
    affiliation or link, silently (`\newcount\c … \nm{\the\c} \and \advance\c by1`; 0.8.0 the same, Perl right). Cure:
    replay the register values each item was read with, for every item or none, only when the block assigned to a register;
    never `\c@footnote`. 0.13 % of papers change a count in `\author`, none seen wrong; `HOSTILE_AUTHORLOOP`; 3
  - EMPTYBODYLABEL — [frontmatter] an empty macro reads as "no body" (`frontmatter_stores.rs` `parameterless_body`, four
    sites, and its copy in `sect06.rs`): an emptied keywords or received-date label prints the default; `HOSTILE_CLASSGAPS`; 1
  - AUTHORRECORD — [frontmatter] a class whose `\@author` is a two-argument record (REVTeX's derivatives without a header)
    loses its affiliations when read raw; `RC_AUOPR`; hard; 3
  - LIPICSONEWORDNAMES — [frontmatter] one-word, small-letter and long names joined by " and " under lipics are one creator;
    `HOSTILE_AUTHORPARTS`; 1
  - ESPCRCMARKJR — [frontmatter] under espcrc2 an address letter before "Jr." or "(deceased)" stands in the name;
    `HOSTILE_AUTHORPARTS`; 1
  - STACKCOMPANY — [frontmatter] a company or a university without an institution word in a `\shortstack` under an author is
    a name; `HOSTILE_AUTHORPARTS`; 1
  - CLASSCOPYLOADS — [loader] a shipped copy of elsarticle, IEEEtran, acmart, jmlr, llncs, revtex4-2 or aastex that ADDS a
    package is not followed (0.8.0 and Perl the same): 2408.14312 12 Errors, 2606.02634 87, 2209.07509, 2412.14970, 2511.03011,
    2604.13031, 2403.05206, 2507.01293, 2201.07349; `HOSTILE_OPTIONSPASSED`, `HOSTILE_BINDGAPS`; 3
  - REVTEXNATBIBCLASH — [bindings] `[authoryear]{natbib}` after revtex4-2: LaTeX reports an option clash and stays numeric,
    ours applies the option; `HOSTILE_OPTIONSPASSED`; 1
  - ICMLPR — [bindings] icml2026's option `[pr]` redefines `\twocolumn` (icml2026.sty:830-832); ours does not (2609.28654,
    2602.20159); `HOSTILE_CLASSGAPS`; 1
  - EPTCSWRAP — [bindings] eptcs with a wrapped `\maketitle` puts the names on the copyright line (1404.6602);
    `HOSTILE_CLASSGAPS`; 1
  - QUASITABLE — [bindings] `{quasitable}` in `{multicols}` under the old REVTeX (hep-lat9810034); `HOSTILE_CLASSGAPS`; 1
  - MEMOIRENUM — [bindings] an `{enumerate}[(i)]` under memoir without the enumerate package prints `[(i)]`;
    `HOSTILE_BINDGAPS`; 1
  - BLXUNPRINTED — [bibliography] a field of a biblatex `.bbl` that the driver does not print (`publisher` of an article, a
    name past the printed count) is shown or errs; 3 papers; `HOSTILE_BIBCUT` 7; 2
  - NATBIBSHORTCUT — [bibliography] an accent cut in natbib's short label or year is an Error though the citation never
    prints it (28 of 80 cells); plan in `HOSTILE_BIBCUT` 4-6; 2
  - BYTESREADTWICE — [encoding] beside CJK, CJKutf8 or kotex a run of U+0080-U+00FF that is valid UTF-8 is joined, finished
    letters and ties too: `4 \AA~thick` prints "4 Šthick", `\og été\fg{}` loses its quote, silently (0.8.0 the same;
    2504.17034, 2507.03948). Only raw input bytes may be joined (`Document::open_text_internal`, `Tokens::fmt`);
    `HOSTILE_CJKBYTES`; 3
  - PATCHCMDHASH — [bindings] `\patchcmd` takes a search text that holds `##`; etoolbox refuses it (etoolbox.sty:1249-1262),
    and our `\ifpatchable` says no: `\def\A{\def\inn##1{x##1}\inn}\patchcmd{\A}{x##1}{w##1}{ok}{fail}` is "fail" in LaTeX, "ok"
    here (0.8.0 the same). Two lines in `etoolbox_sty.rs`; run 2509.11321 with them, whose patch acts today;
    `REV_RESCANBODY`; 1
  - CLASSSTRETCH — [sizing] a class's own line stretch (REVTeX preprint and 12pt, elsarticle `review`, IEEEtran draft, JHEP
    and PoS 1.1) is always 1 here; `HOSTILE_BASELINERESET`; 2
  - ROWCOLORSCOLUMN — [tables] `\rowcolors` over `\columncolor` shows the column's colour, colortbl the row's (Perl as ours);
    `HOSTILE_OPTIONSPASSED`; 1
  - COLNUMBER — [tables] `\col@number` is not set by `{multicols}` and `\onecolumn` as latex.ltx and multicol.sty do;
    `HOSTILE_CLASSGAPS`; 1
  - CAPTIONKERNELNAMES — [bindings] `[caption=false]{subfig}` and floatrow load caption3 alone, but every caption.sty command
    exists here, so a paper's own `\phantomcaption`, `\captionof` or `\nextfloat` is dropped with an Info and its words are
    lost (0.8.0 the same; 0 of 1,204 papers); `HOSTILE_PHANTOMSUBFIG` 13; 2
  - EQNOWNEND — [engine] a document's `\equation`/`\endequation` that wraps ours and ends by TeX's `$$` or `\]` is not run:
    `\begin{equation}` stays ours, as on 0.8.0, so what the wrapper adds is lost: a number the document prints only for
    labelled equations stands at every one (pdflatex (1), none, (2); ours (1), (2), (3)), a `{displaymath}` made of
    `\begin{equation}` has none, and an `{equation}` renewed with an optional argument sets its `[x]` in the formula.
    Cure: in the code `\end{X}` runs, `$$` ends our display, the number following `\eqno`
    (`\lx@eDM@in@equation`, `latex_constructs/mod.rs`; `\lx@end@display@math` let to `\lx@env@bare@end@equation` ends every
    loop, but prints the number twice). Witnesses math0001176, math0205305, math0410058, math0601531, math0611499,
    math9912101; 3
  - MPSVIRTUALFONTS — [graphics] a MetaPost figure whose labels are in a virtual font shows none of them (0905.3137,
    0909.0252, 1404.4757); `HOSTILE_GFXKEYS`; 2
  - EPSFIGKEYS — [graphics] `\psfig` and `\epsfig` never reach the walk of the size keys, so a doubled or scaled size differs
    from graphicx's; `HOSTILE_GFXKEYS`; 1
  - ZREFCLEVERLISTING — [refs] zref-clever before 2024 names a listing by a `\zlabel` in listings' `PreInit` hook
    (zref-clever.sty 2023:5659), which we do not run: "See ??." for "See listing 1."; TeX Live 2022, 2023;
    `RC_OLDTLGUARDS2` A10; 1
  - AUTHORMARKNOAUTHBLK — [frontmatter] `\author[1]{Ann Able}\author[2]{Bob Baker}` without authblk keeps only Bob Baker,
    with no Error; pdflatex prints both names and 1 error (Perl as ours); `RC_OLDTLGUARDS2`; 2
  - SUBFLOATINDRAWING — a sub-float that shows something, in a drawing: `\matrix{\node{\begin{subfigure}{2cm}A\caption{One}
    \end{subfigure}};\\};` (also `\subfloat`, `\subcaptionbox`, a node with `\\` and `align`) puts the cells' `svg:g` in an
    `ltx:block`, 2-3 Errors and nothing drawn; in a plain node, a groupplot node, a `ylabel` or a `\put` the panel leaves
    the drawing, which stays empty (0 Errors, 0.8.0 alike; Perl 2 Errors on the matrix). A shown sub-float belongs inside
    its own cell. `\subcaption` in a `text width` node: `\ref` prints 1 for 1a. Phantoms in a node or a cell are done
    (`captions-floats/phantom_subcaptions_in_the_cells_of_a_tikz_matrix`); 3
  - PICTUREBODYREFNUM — a counter stepped in a TikZ picture's body, outside a node, has an empty number: in
    `\begin{tikzpicture}\phantomsubcaption\label{a}\node{X};\end{tikzpicture}` the panel has no `refnum` and `\ref{a}`
    prints 1 for 1a (also `\subcaptionlistentry`, `\captionlistentry`, a pgfplots `axis`, a `scope`, and
    `\refstepcounter{equation}\label{e}`), 0 Errors, 0.8.0 alike. The tags are digested under pgf's `\nullfont`, which drops
    text; not that alone (`{\nullfont\phantomsubcaption…}` outside a picture is right). Witness 2404.12080 Fig. 3; 2
  - PHANTOMNOFLOAT — two phantoms in a drawing in a `center` or `\marginpar` with `\captionsetup{type=figure}`: the first label
    goes to the picture, the second to the document without a number (pdflatex 1a, 1b); 1
  - PHANTOMSINSUBFIGURE — several `\phantomsubcaption\label`s in one `{subfigure}`: every label names the panel's last
    number ("1c, 1c, 1c"; pdflatex 1a, 1b, 1c; 0.8.0 alike), the residual of KNOWN_PERL_ERRORS #386. Witnesses 1910.12692,
    2307.12991, 2608.26734 (12c three times), 2605.28276; 2
  - CAPTION3OWNNAMES — `[caption=false]{subfig}` and floatrow load caption3 only, but every command of caption.sty exists
    here: a document's own `\phantomcaption`, `\captionof` or `\nextfloat` is refused with an Info, its words are lost and
    the figure numbers shift (Figure 3 for 1; pdflatex keeps the document's; 0.8.0 alike; in none of 1204 papers read). `\captionwidth` and
    `\captionindent` are not caption.sty's at all; 2
  - STALELETOTHERS — [expansion] after a tab mark a list peeked, the first primed cell of an environment whose own binding
    reads its options still ends early: `tabulary`, `tabu`, `xltabular` (14 Errors, the text after lost), `supertabular`,
    `blockarray`, `pNiceMatrix`, physics' `\mqty`, `IEEEeqnarray`, `IEEEeqnarraybox`, and `align` first in a theorem (2-4
    Errors each); pdflatex 0, 0.8.0 0. No paper seen. Fix: `\lx@let@tabarray@peek` or a `\let` in each, after
    `\meaning\@let@token` in pdflatex; 1
  - TESTOPTLETDEFINERS — [expansion] optional readers LaTeX lets and ours does not: etoolbox's `\newrobustcmd`, an active
    character's `\newcommand"[1][]`, a direct `\@xargdef`, an xargs macro with a second optional argument, mathtools'
    `\newcases` and `\newgathered` (2-3 Errors each before `align` with a prime; pdflatex 0, 0.8.0 0). No paper seen.
    Fix: give each its `\@protected@testopt` call (`TestoptCall`), and `end_declarator_read` to the last two; 1
  - PEEKCONDITIONAL — [expansion] a macro that looks with `\@ifnextchar` just before `\if…`, `\else` or `\fi` leaves that token in
    `\@let@token` (sect13.rs `let_peeked_token`), and a branch skipped later that names it (`\futurelet\@let@token\chk` in
    `\ifdraft…\fi`) ends early or never: 1 Error, the text after lost; pdflatex 0, 0.8.0 the same. No paper seen. Fix: the
    clause of `let_optional_peek`, or the lets our `\textbf` and `\section` lack (STALELETCOMMANDS); 1
  - BABELNOLANGTWICE — [diagnostics] a class that asks babel, as the main language, for one that does not exist
    (`\RequirePackage[english,nosuchlanguage]{babel}`) gets "Unknown option" and then "You haven't defined the language";
    pdflatex and the same line in the document only the first (0.8.0: 1). `babel_sty.rs` makes `\l@nosuchlanguage`
    itself, which no file defines, so `\@ifundefined` calls it free. Fix: that name counts as babel's. No paper seen; 1
  - GERMANBENGLISH — [bindings] `[english,germanb]{babel}`, from a class or the document, prints the English date and
    "Abstract" where pdflatex prints "31. Dezember 2026" and "Zusammenfassung" (0.8.0 the same): `german_sty.rs` aliases
    `\l@germanb` only, not `\captionsgermanb` and `\dategermanb`, which germanb.ldf:54-59 lets to German's at
    `\begin{document}`. 1010.4065 loads it; 1
  - BABELCLASSOPTIONMAIN — [bindings] `\documentclass[english,acadian]{article}\usepackage{babel}` (`swissgerman` alike) stays
    English, `\foreignlanguage` right; pdflatex prints French ("Résumé"; 0.8.0 the same). Under `ngerman` and `frenchb` it is right;
    the same options given to `\usepackage` too. Site to check: `babel_sty.rs` where `\opt@babel.sty` is empty; 1
  - HERMESRESUME — [content] `hermes-journal.cls`'s own `\maketitle` prints `\resume{…}`, `\motscles{…}` and `\keywords{…}`; ours
    keeps the English `\abstract{…}` only, so the French abstract and both keyword lines are lost (0.8.0 the same). The kept one is
    named "Résumé" for the PDF's "ABSTRACT.". Witnesses 1602.06136, 2004.06080; 2
  - PATCHCMDOPTIONAL — with MACROFACE: a macro with an optional argument is `\@protected@testopt\cs\\cs{…}` in LaTeX, so
    etoolbox's `\patchcmd` takes its failure branch and only xpatch, or a patch of `\\cs`, reaches the body. Ours patches
    the body for all three (as 0.8.0 and Perl), and a patch of `\\cs` has no effect on the call. Since RESCANBODY this
    holds for a body with `\@ifundefined` too, which failed before by chance. Refusing the outer patch needs
    `xpatch_sty.rs`'s commands to patch the body themselves and the patch of `\\cs` to act: a paper that tries `\cs`
    first and then `\\cs` would lose its patch otherwise. No paper seen; 2
  - PATCHCMDBINDINGTEST — with MACROFACE: a binding's macro holds LaTeXML's own test `\lx@ifundefined`, so
    `\patchcmd{\HyRef@autopagerefname}{\@ifundefined}…` misses where TeX and 0.8.0 patch. No paper seen; 1
  - IFPATCHABLEPERCENT — `\ifpatchable` (and `\pretocmd`, `\apptocmd`, `\robustify`) on a body with a `%` of category 12:
    the rescan never closes, 1 Error and a Fatal with an empty page; pdflatex prints 1 error, says no and goes on (0.8.0
    as ours). No paper seen; 1
  - ROWNUMRUNSON — [tables] colortbl's count `\rownum` runs on from one table to the next under one `\rowcolors`, and
    past hidden rows (a `\cmidrule`, tabularx's trial settings, a deluxetable's head, a `\substack`), one more per table (colortbl.sty:234,
    :261); ours, as Perl's, counts each table from 1, so a second table's stripes can be swapped:
    `\rowcolors{1}{red}{blue}` before two 2-row tables starts the second blue in TeX, red here. xcolor's `table` the
    same, 0.8.0 too; 1
  - STRIPEOVERCOL — [tables] `\rowcolors` over `\columncolor`: the cell shows the column's colour where TeX shows the
    stripe (Perl the same), also in the colortbl manual's own example (its row 13, a `\multicolumn` with a
    `\columncolor`); a `\rowcolor` over `\columncolor` is right; 1
  - MATRIXSTRIPE — [tables] amsmath's `pmatrix`, its siblings and `cases` are `\array`s in TeX, so a `\rowcolors` in
    force stripes them; ours leaves them plain (0.8.0 too); an `array` is striped; 1
  - ROWCOLORSRULES — [tables] `\rowcolors*[\hline]{3}{…}{…}` rules only the striped rows (colortbl.sty:252-257), ours
    every row; and the rule before the first row is missing in `longtable`, `tabularx`, `tabular*` and `array`
    (`\@tabular@before` runs for `tabular` alone); 1
  - PAGECOLORTEX — [math] the `tex=` of an `array` writes `\cellcolor{red}`, and a template's `\columncolor{red}`, as
    `\pagecolor{red}` in the cell (0.8.0 too); 1
  - BLXCITELOCKED — [binding] biblatex's citation commands are `locked` in LaTeXML's binding (`biblatex_sty.rs`; a mechanism
    of ours that keeps a class's or paper's layout code from replacing a semantic command), so a paper's own
    `\renewcommand{\cite}[1]{X\oldcite{#1}}` after `\usepackage{biblatex}` is dropped, with no Error; biblatex allows it.
    16 of 42 cells of 7 commands by 6 redefinitions differ from pdflatex so. natbib's names were unlocked by OD 1577; the
    same here needs biblatex's names over private ones; 2
  - KLUPUBLICCITEAUTHOR — [binding] kluwer.cls:2143-2145 builds `\inlinecite` and `\opencite` from its public `\citeauthor`
    and `\citeyear`, so a paper's own `\renewcommand{\citeauthor}` shows in them; LaTeXML's call natbib's code. Written as
    the class does, two keys read "Doe; Roe (2001; 2002)" and a `[p. 3]` is lost to the brackets. No paper seen; 2
  - ACMCITEAYEAR — [binding] acmart's `\citeA{k}` prints "Doe [2001]" (acmart.cls:654-656, a natbib citation with the author
    in the text); LaTeXML's is `\citeauthor`, "Doe" (Perl's acmart.cls.ltxml alike). No paper read; 1
  - ACMNATBIBFALSE — [binding] under `\documentclass[natbib=false]{acmart}` the class loads no natbib and `\cite{k}` is
    LaTeX's "[2]"; the binding's early natbib prints "(2)" for `\cite` and `\shortcite`. With
    `\usepackage[natbib=true]{biblatex}` after it, numeric, `\shortcite{k}` prints "(2001)" for "[1]" (acmart.cls:657-660); 1
  - BYTEDANCECITEAS — [binding] bytedance_seed.cls:57's `\citeas{k}` is bibentry's `\bibentry{k}`, the whole entry in the
    text; LaTeXML's prints "[1]" (`bytedance_seed_cls.rs`). No paper read; 1
  - REVTEXAPSAUTHORYEAR — [binding] `\documentclass[aps,prb,author-year]{revtex4-2}` with a `\bibitem[Doe(2001)]{k}`: pdflatex
    prints numbers ("1"), LaTeXML "Doe, 2001", as 0.8.0; synthetic; 1
  - BLXCITESTYCOMPRESS — [binding] biblatex loaded after cite.sty: LaTeXML's numeric citations keep cite.sty's ranges,
    "[1–3]", where biblatex prints "[1, 2, 3]"; no paper read; 1
  - MRMCITENRAISED — [binding] MRM.cls:3199-3204's `\citen{k}` sets the number on the line (`\setcitestyle{numbers}` in a
    group), LaTeXML's raises it as `\cite` does (`mrm_cls.rs`); 1
  - EQNOWNENDCOND — [engine] the same `$$` in the live branch of a condition whose other branch is our end
    (`\def\endequation{\ifq$$\else\oldendequation\fi}`, `\qtrue`): Fatal PushbackLimit since #1608, clean on 0.8.0; no
    static reading decides it, EQNOWNEND's cure does. The same Fatal for `\eqno\hbox{\@eqnnum}\expandafter$\expandafter$` and
    for a `$$` in a token register (`\the\toks0`). No paper seen; 3
  - EQNOWNENDHIDDEN — [engine] an end of ours that no reading of the text finds (`\the\w@t`, `\csname w@#1\endcsname`,
    `\csname\ifvmode$$\else w@f\fi\endcsname`) beside a dead `$$` or a cleared `\endX`: `\begin{X}` stays ours and the
    wrapper's words are lost without a message, where 0.8.0 printed them. EQNOWNEND's cure; no paper seen; 1
  - BRACKETOWNDISPLAY — [engine] `\renewenvironment{equation}{Pre. \[}{\]Post. }` (`{displaymath}` too, with and without
    amsmath): `\begin{X}` stays ours, "Pre." and "Post." are lost and `{equation}` has a number; 0.8.0 alike. 2507.10301
    renews `{displaymath}` so, for a size only; `begins_display` names nothing for `\[`; 1
  - EQNOWNENDDIRECT — [engine] the same commands without `\begin`: `{\equation a=b \endequation}` is 1 Error ("Can't close
    environment equation"), the number text in the formula and the next one (1) again; clean on 0.8.0. An environment
    `{eq}` over the saved `\equation` errs alike, on 0.8.0 too, and an `{equation}` made of `\begin{displaymath}` that ends
    by `$$` is 2 Errors (0.8.0: none, a number too many). EQNOWNEND's cure; no paper seen; 3
  - DOLLARSOWNEND — [engine] the other half: `\def\equation{$$…}` with `\endequation` running the saved one of ours is 2
    Errors ("Can't close environment"), the second display lost, since #1608; clean on 0.8.0 and in pdflatex, where
    `\endequation` only prints the number and closes by `$$`. No paper seen; 1
  - GATHEROWNEND — [bindings] amsmath's `{gather}` and `{multline}` have no `\begin{X}` of their own (`amsmath_sty.rs`; Perl's
    alike), so a document's `\gather` over a saved copy with `\endgather` ending in `\egroup$$` is 4 Errors, as on 0.8.0,
    a `{multline}`'s following words lost. Cure: `def_macro_environment`, as `{align}`; no paper seen; 2
  - NATCUTPRINTED — [bibliography] a cut accent (`Luki{\'}c`) in a natbib label's short authors or year raises our two Errors
    also where no citation prints that part (`\citeyear`, `\citet*`, a `numbers` citation, `\nocite`), and the accent is lost:
    0804.0004, 0909.0957. TeX typesets the part once per citation that prints it. Fix: `authors`, `year` and `refnum` each
    digested as data of its own, the Error raised at `\@@bibref`, from its `show` argument, after the list too
    (`defer_print`, `sect11.rs`), one list per key and form; row NATFULLSTAR is the same rule for the full authors. A PASJ
    label's `\cite` form does it too, with the full authors pasj01.cls never prints (1604.05427, one cut); 2
  - BLXCUTUNPRINTED — [bibliography] the same in a biber `.bbl` field the style never prints: a `publisher` of an `article`
    (2110.11771, 2510.14502), a name past `maxbibnames` (2506.13460). A printed field errs in TeX and keeps its Errors
    (OD 1335). Fix: those two cases only, once `maxbibnames` is applied; 2
  - BLXDOIVERB — [bibliography] a `\verb` in a biblatex `.bbl`'s `doi` gives "\verb illegal in argument" (TeX 0 `!`, 0.8.0
    none): biblatex hands the field over as characters, amsrefs (where TeX errs) as TeX, and `identifier_in_markup` cannot
    tell them apart. No paper seen. Fix: `biblatex_sty.rs` marks a `\verb{…}` field's value as characters; 2
  - CUTDEPTH — [bibliography] a cut accent more than 10 groups below the field's first cut is lost: `A{\'}b` and then
    `\textbf{Luki{\'}c}` in two nested `tabular`s gives "Lukic", in a natbib label with 2 Errors (0.8.0 kept it;
    MAIN1751 loses it too). No paper seen. Fix: a count of the groups the macro itself puts back, not of all; 3
  - URLWORDS — [bibliography] `url={\textit{Available at:} \url{http://x.org/a}}` links, and the words before the `\url`
    leave the page (0.8.0 printed them, with a dead link); of `\texttt{http://x.org/a} \url{http://y.org/b}` the first
    address too. No paper seen. Fix: the words kept beside the link; 3
  - URLSIM — [bibliography] a `url` that starts with its address and holds a character command is a dead link, spelled as it
    stands: `http://www.ics.uci.edu/$\sim$mlearn/MLRepository.html` (1905.11528), `$\_$` (2403.16732), `{\textless}`
    (2303.17724); 39 fields in 23 of 18,534 papers, 0.8.0 alike. TeX prints the spelling, so a live link goes beyond it. The
    reader has it right behind `{\tt …}`; `url_in_markup` stops at `!opens_with_command`, which only its `\url`/`\href` arm
    needs (2609.25574 loses "MathNet:" else); 1
  - DOIBOX — [bibliography] `doi={\texttt{10.1000/\mbox{ab}}}`, also with `\hbox`, `\emph` or `\underline` inside, keeps its
    spelling and has no link (0.8.0 alike, right on MAIN1751). No paper seen. Fix: these on the no-operand line of
    `prints_nothing` (`bibtex/identifier.rs`); 1
  - DOILOSSYFATAL — [bibliography] `doi={\texttt{10.1000/a\ce{b}c}}` ends in a Fatal (0.8.0 too, not on MAIN1751), as with
    `\num`, `\SI`, `\qty`, `\ang`, `\over`: the spelling goes to a `Semiverbatim` handler that expands it. pdflatex 0 `!`.
    No paper seen; 2
  - NATLABELMHCHEM — [bibliography] `\bibitem[A(2001)$\ce${La}$ end]{k}` runs to the time limit (Fatal, 0.8.0 too; TeX 0
    `!`), no `}` cut. No paper seen; 3
  - TTLMARGINAFTER — titlesec's `leftmargin` after-code runs in `\@svsechd` at the next paragraph (titlesec.sty:893-897),
    where a last macro takes a token of that paragraph's start; ours sets it in the title, whose `}` it meets: 2 Errors,
    its text lost, where pdflatex prints it for a macro that places its argument (and errs for `\textbf`). Minimal input:
    `\newcommand\one[1]{(#1)}\titleformat{\section}[leftmargin]{\bfseries}{\thesection}{1em}{}[\one]`; 1
  - CREFENDXSPACE — [xref] a cleveref format of the document's in which the number is followed by no exception of `\xspace`'s
    (`\creflabelformat{equation}{#2[#1]#3}`; without hyperref also the format's end, `\crefformat{section}{\S#2#1#3}`), and a
    number ending in `\xspace`: pdflatex prints "eq. [1 ]", "§I .", ours "eq. [1]", "§I."; 0.8.0 alike. So do, under
    hyperref, the forms that are no links (`\ref*`, `\vref` without cleveref, `implicit=false`), as one refnum serves both. No paper seen; 1
  - LSTOUTERLITERAL — [listings] `\foo`…`\endfoo` typed in an `itemize` ends at a literal `\end{itemize}` in the code (2
    Errors; pdflatex prints it): the cost of OD 1643; minimal input
    `\lstnewenvironment{foo}{}{}\begin{itemize}\item a⏎\foo⏎\end{itemize}⏎\endfoo\end{itemize}`; no paper seen; 1
  - LSTENVINENV — [listings] `\newenvironment{w}{\begin{minipage}{5cm}\foo}{\endfoo\end{minipage}}`: `\end{w}` does not
    end the listing, which goes on to the next `\end{foo}` (0 Errors, the prose between is code) or to the end of the file (1
    Error); `\newenvironment{w}{\begin{center}\lstlisting}{\endlstlisting\end{center}}` too, 1 Error and its prose kept on
    0.8.0. pdflatex gives no PDF. Fix: end at the `\end` of any environment open around it, or an Error; no paper seen; 1
  - LSTARABCOMMENT — [docs] `arabtex_sty.rs:57-58` names `lstlisting` as an environment a binding defines only as
    `\begin{name}`; it is a command now (the kernel's `\begin` stays for the others); 1
  - READERNOCMDSHOWEXPL — [bindings] showexpl's `{LTXexample}` is `\begin{LTXexample}` with no `\LTXexample`
    (showexpl.sty has both), so a copy or a hook finds nothing (`showexpl_sty.rs:108`); no paper seen; 1
  - READERNOCMDMINTED — [bindings] minted's `{minted}` has `\endminted` and no `\minted`: `\let\orig\minted` copies
    nothing (`minted_sty.rs`); no paper seen; 1
  - READERNOCMDHTML — [bindings] html.sty's `{rawhtml}` and `{htmlonly}` have no `\rawhtml`, `\htmlonly`
    (`html_sty.rs:67`, `:80`); html.sty is not on this host; no paper seen; 1
  - READERNOCMDTOCENTRY — [bindings] achemso's `{tocentry}` is skipped as raw lines and has no `\tocentry`
    (`achemso_cls.rs`, on purpose: 2606.08929); no paper seen that copies it; 1
  - READERNOCMDBEAMER — [bindings] beamer's `{semiverbatim}` is undefined here (environment and command); pdflatex has
    `\semiverbatim`; no paper seen; 1
  - CLASSCOPYRECORD — [frontmatter] a raw class that keeps `\@author` as a two-argument record (`{name}{notes}`,
    jasatex.cls:4141-4172) loses its affiliations: our locked `\author` stores the bare name (`sect05.rs:1314`), the replay of the
    class's `\maketitle` errs and is dropped, a Warning only. Repro `sectioning-frontmatter/net_store_of_class_operators_is_no_note`
    (pdflatex prints both affiliations); its other stores keep their words (`net_store_keeps_the_words_beside_a_class_operator`). Fix: keep the class's record and its cleared value for the class's code. No paper known
    beside the REVTeX copies closed here; 1
  - CLASSCOPYWRAP — [bindings] a renamed class loaded by another raw class (`\LoadClassWithOptions{jasatex}` in a three-line
    wrapper) is still read raw, 1 Error and no affiliation: inside a raw file only a declaration routes a load
    (`content.rs` `by_declaration_only`, OD 1560). Fix: let a header that names the class count there too. No paper seen; 1
  - CLASSCOPYNOHEADER — [bindings] a renamed REVTeX, elsarticle or IEEEtran class without its docstrip header, or with another
    class's, is read raw and loses its affiliations (matrix: 40 cells of 660). Fix to weigh: compare such a class with every bound
    class of TeX Live that defines its front matter commands; reach not measured; 1
  - NETPRUNE — [frontmatter] the unclaimed-text net's notes are pruned no more: the emitter drops their `_net` key
    (`emit.rs` `routing_key`), so `insert.rs` `keep_unclaimed_net_notes` finds none, and a word below its floor or an e-mail line
    stays a note, uncounted. RED repro `sectioning-frontmatter/net_shaped_store_email_line_is_a_contact_red`; any raw class. Fix: keep
    the key, as `_unread` is, and compare the papers of 98c and 105a; 1
  - CLASSCOPYTITLEPART — [bindings] a renamed copy that adds a line to the title page in another command than `…maketitle` loses it:
    `Journal of X` in amsart's `\@settitle` or `\@setabstracta` prints in the PDF and not on the page. Fix: compare every command the
    title page reaches (`own_file.rs`). No paper seen; 1
  - CLASSCOPYRESET — [bindings] a renamed copy's `\theequation` stands and its `\@addtoreset{equation}{section}` does not: the
    first equation of section II is "II.2" for "II.1" (`copy_number_forms_stand` cannot find `\cl@section`'s list in the
    text). Fix: where `\the<ctr>` stands, the copy's additions to a `\cl@…` stand too; guard with two sections. No paper seen; 1
  - CLASSCOPYSCAN — [perf] a renamed copy's text and its original's are scanned up to four times for each number form
    (`gives_form`), 0.4 G instructions for a REVTeX copy (0808.2590 +21 %). Fix: collect both files' forms once; 1
  - CLASSCOPYDATENAME — [bindings] a copy of amsart that sets `\datename{Submitted:}` prints "Date:", and its own `\PII` beside a
    `\publname` is lost (`\@serieslogo` is set in a document hook, which is not run). No paper seen; 1
  - CLASSSTRETCHDEFAULT — [bindings] a class's own stretch other than 1 is not set: REVTeX `preprint` and `12pt` 1.5
    (aps12pt4-2.rtx:116), elsarticle `review` 1.5, IEEEtran draft modes 1.5 and `\CLASSINPUTbaselinestretch`, mnras `referee` 1.5
    and `doublespacing` 2, acmart manuscript 1.25, JHEP and PoS 1.1, achemso 1.655, ut-thesis 1.25. With the value put in by hand, 2 of 24 such papers change
    (2304.12856, 1810.06314), in the size of scaled boxes; 2
  - SELECTFONTSTRETCH — [kernel] `\renewcommand{\baselinestretch}{1.5}\selectfont` leaves the leading at 12pt, pdflatex 18pt:
    latex.ltx:12555 compares `\f@linespread` with the stretch, ours does not; 1
  - PRECLASSSTRETCHLOADERS — [bindings] a stretch set before a class whose real file loads article or reads size1x.clo while our
    binding stands on article's or OmniBus (elsarticle, llncs, amsldoc, moderncv, quantumarticle, spie, jmlr, kluwer, achemso,
    oup-authoring-template, standalone): LaTeX reads the size file under it, so a preamble's `\baselineskip` is still
    stretched, `\textheight` follows it, and a stretch of 0 is an Error (elsarticle). Our bindings drop it first, as for the
    classes without a size file (REVTeX, amsart). The document's line height is right either way; no paper seen; 2
  - SLIDESPRECLASSSTRETCH — [bindings] slides.cls:207 ends a stretch set before the class; ours keeps it; no paper seen; 1
  - DRCUNDEFINEDNAME — [kernel] `\DeclareRobustCommand{\x{2}}` with `\x` undefined or `\relax`: LaTeX also prints "2" where it stands
    (latex.ltx:1387 `\ifx\@undefined#1`, `\ifx\relax#1`), ours does not; so too `{!{b}}` for an active `!`; no paper seen; 1
  - AUTHORCOUNTREPLAY — [frontmatter] LaTeXML digests an author item again at the flush, when a register its tokens
    read has moved on: names, notes, affiliations and link targets take a later value, mostly with no Error
    (`\global\ac=1 \csname n\the\ac\endcsname \and \global\advance\ac by 1 …` prints Ann, Bob, Bob for Ann, Bob, Cy;
    `\thanks{Grant \the\ac}` every note the last one; `\href{…/\the\ac}` one address for all). In 0.8.0 too; Perl
    right on the notes. In a block holding a conditional AUTHORLOOP writes a name, an affiliation or a contact as its
    text where its own check of the flush finds another value, its markup lost (`author_item_number_beside_a_test`); a
    note keeps its tokens there, and a block with no conditional is not checked. Cure: give
    each item the register VALUES its first token saw, not its expansion, which breaks a step inside the item
    (`author_note_number_stepped_by_its_name_CONTROL`). It needs a log of count, dimen, skip and token assignments
    beside `journal_touch_assignment` (`state.rs`); the replay for every item of the block or none; `\c@footnote` left
    out (its own route, `counter_moved`); notes, affiliations and hrefs as well as names. Witness 2101.04763 (a
    dangling mark); 3
  - AUTHORCOUNTAFTER — [frontmatter] a counter the author block steps is short after it: "By \theau\ authors." gives
    2, 0 or 1 for 3, as the rehearsal is rolled back and an item written as text steps nothing. In 0.8.0 too; no paper
    seen; 2
  - AUTHORLOOPARGUMENT — [frontmatter] an author loop whose macro takes an argument (`\whiledo`, `\@for`,
    `\forcsvlist`, `\pr{\the\numexpr#1+1}`) gives every name one span: one creator holds them all, or the first is
    lost. In 0.8.0 too; needs a span per turn of the loop body; no paper seen; 3
  - AUTHORANDINNAME — [frontmatter] `\ann\and` keeps the "and" in the name ("Ann Able and") when `\ann` ends in
    `\xspace` or is an `\ifcase`. In 0.8.0 too; Perl right on `\xspace`; no paper seen; 1
  - AUTHBLKLAZYAUTHOR — [bindings] authblk expands `\author{\nm{\the\ac}}` at the call; ours reads it at `\maketitle`,
    so each author prints the last value (Bob Cole twice for Ann Able, Bob Cole). In 0.8.0 too; no paper seen; 2
  - RESCANEXPL — `\tl_rescan:nn{}{a^^Jb}` loses its `^^J` (TeX keeps the character): LaTeXML's own `\__tl_set_rescan:nNN`
    (`latex_constructs_rust_only.rs`) opens `Mouth::new(&text, None)`, cut at every LF and CR. One line there,
    `Mouth::pseudo_file(&text, mouth::newline_char())`, which then must keep a `\ ` at the text's end as now
    (`tl_rescan_of_a_text_ending_in_a_control_space`); the raw expl3 code, through `\scantokens`, is right. A space at
    the end is lost too (`\tl_rescan:nn{}{x }`). 0.8.0 the same, no paper seen; 1
  - SCANTOKENSCR — `\scantokens` while `\newlinechar` and `\endlinechar` both name a character (LaTeX's default) still cuts at
    every LF and CR, as Perl's: TeX drops what follows a character 13 of category 5 and typesets one of category 12. TeX's
    rule there needs `cprotect_sty.rs` to set `\newlinechar` to 13, as cprotect.sty's `\CPT@Write` does. So does a text that
    switches `\endlinechar` off itself (`\newlinechar=10 \scantokens{\endlinechar=-1 x^^Jy\ ^^Jz}`): TeX ends the line at
    `^^J` and reads `\csname\endcsname` for the `\ `. No paper seen; 1
  - VERBRESTENDLINE — the rest of a line after `\end{verbatim}` ends with the `\endlinechar` in force, not the one the line was
    read with (`mouth.rs`, `restore_line_rest`): `{\endlinechar=-1 \begin{verbatim}v\end{verbatim}w\ ` at a line's end is an
    undefined `\csname\endcsname` where pdflatex sets a space (0.8.0 lost the space, no Error). Cure: keep the line's own end
    when the raw reader takes it; also the other callers of `gullet::restore_raw_line_rest`. No paper seen; 1
  - SILENTWRONGREF — [xref] amsmath labels that print a wrong number with no Error (equation before is 51, section 2;
    TeX / ours), as in 0.8.0: a `\notag` row of `{gather}` (2 / 52); `{multline*}` or `{multline}` with `\notag`, then
    `{align}` (52 / 2), then `{equation}` (`??` / 2); `x\label{a}\nonumber\\` closing `{align}` (52 / 2); two labels in one
    `{equation}` (an Error and `??` / 52, 52); fleqn, an untagged `\[` (`??` / 2); `{align*}` in a revtex footnote, then
    `{align}` (`??` / 52). `HOSTILE_AMSLABELRULE` section 2; 3
  - NCCEQNARRAY — [binding] nccmath's `{eqnarray}` is amsmath's row code (nccmath.sty:389-418): it takes the waiting label.
    `{align}` with a label on its last `\notag` row, then `{eqnarray}`, then a labelled `{align}`: 1 Error, pdflatex 0.
    Witnesses 2310.06972, 2211.09069, 2312.10116. `\slabel` in its rows prints the
    next row's number (3 for 2); 1
  - REVFNLABEL — [xref] REVTeX sets a `\footnote` in the bibliography, so an `{align*}`'s label in it does not wait for the
    next display of the text: 1 Error, pdflatex 0. Witnesses 1610.02972, 2105.06720, 1711.03289, 2307.06278; 1
  - ASLCLSALIGN — [binding] asl.cls holds its own copy of amsmath, which runs raw: `{align}` labels print 55, 2 for 52,
    53, 0 Errors, 0.8.0 the same (11 papers ship it); 1
  - SLABELMARKUP — [xref] `\renewcommand{\thesubequation}{\theequation\textit{\alph{subequation}}}`: `\slabel` in an
    `{align}` finds no equation of that text and names the row below (2 / 3), as before; so with a tie, `--` or `$'$` in the
    number (elsarticle's `\appendix` with `\theequation` = `\thesection.\arabic{equation}`). No paper seen; 1
  - BREQNROWNUMBER — [xref] a row of `{align}` or `{gather}` that holds a `{dmath*}` in a box loses its number and its
    label (`??` for 1; 2111.04697: 19 formulas, 19 Errors, 0.8.0 the section's letter). The box's `{equation*}` replaces the
    row's tags (`breqn_sty.rs` `define_dmath`, sect07.rs `{equation*}`). With it, breqn's display must not empty the
    waiting label (amsmath_sty.rs `label_kept` leaves the whole package out today); 1
  - AMSTEX1NOTAGLAST — [xref] AMS-LaTeX 1.x steps the number before the row: a label on the last `\notag` row prints the next
    number (53 / 52), one before `\tag` the number (52 / the tag), one in `{multline*}` nothing (empty / 2); 0.8.0 the
    same; 1
  - SUBEQNARRAYLABEL — [binding] `\label` in `{subeqnarray}` names the whole group (subeqnarray.sty's manual: `\label` beside
    `\slabel`); ours names its row, 52a for 52; 0.8.0 the same. `\slabel` on a last `\nonumber` row: 52a for 52b,
    after the display the group for the next letter. Repro `cross-references/display_labels_still_wrong.tex`; 1
  - DFLABELDIGEST — [xref] the count of displays that empty the waiting label moves when a display is built, not when it is
    read: `\savebox{\bb}{\parbox{3cm}{\[ q \]}}` before an `{align}` and `\usebox{\bb}` in its row after a waiting label
    give `??`, `??` for 1, 2 (right before AMSLABELRULE). None in 12,439 papers scanned. Cure: count in
    `ams_mathdisplay_begin`, the count on the `\label` whatsit and the row's end; 1
  - MATHDISPLAYOUTER — [xref] `outer_mathdisplay` takes a `$$` display or a `{multline}` for `{equation}`: an `{align*}`, a `\[` and
    an `{align}` in a `\parbox` of one print 1, 3 for `??`. Cure: mark the displays that run `\mathdisplay@push`; 1
  - NTHMROWNUMBER — [xref] ntheorem `[thmmarks]`: a `{gather}` row that holds a minipage with `\[` loses its number (its label
    prints the section's 2 for 5), as before; BREQNROWNUMBER's family; 1
  - SUBNUMCASESAFTER — [xref] `\slabel` after `{subnumcases}` prints the section's 2 for the group's 6, as before. No paper
    seen; 1
  - MATHENVAMS — [binding] mathenv's `\nonumber` (mathenv.sty:189) leaves amsmath's rows numbered: `{align}` under it
    prints 52, 53 where ours has `??`, 52 and an Error; 1
  - VERBTABULARYEOL — [bindings] `\verb|a⏎b|` in a `tabulary` or `xltabular` cell errs "\verb ended by end of line" and
    loses the code after it; both packages let `\verb` to `\TX@verb` (tabulary.sty:62, xltabular.sty:29), as our
    `tabularx` and `tabu` do; minimal input `\begin{tabulary}{8cm}{lL}a & \verb|b⏎c| \\\end{tabulary}`; no paper seen; 1
  - LSTINARGCONTROLSYMBOL — [listings] in an argument `\lstinline` prints a control symbol as its character (listings.pdf
    §5, `\footnote{\lstinline!protected\ \ spaces!}`): pdflatex "x_y" and "\{}%" for `\emph{\lstinline!x\_y! \lstinline!\\\{\}\%!}`,
    ours and 0.8.0 keep each backslash ("x\_y"); wrong code, no message; papers not counted; 1
  - LSTINARGLEADSPACE — [listings] `\emph{x\lstinline| qa|y}` prints "x qa" where pdflatex prints "xqa": listings drops a space
    at the start of a listing in an argument, ours only a line end there. As before; 1
  - CAPTIONPASSEDLATE — [bindings] `\PassOptionsToPackage{font=it}{caption}` between `[caption=false]{subfig}` and
    `\usepackage{caption}` has no effect; pdflatex sets italics. `apply_repeat_options` (`binding/content.rs`) takes
    `\opt@caption.sty` for options already run, though this load is the first (`first_load_due`). As before; 1
  - CAPTIONSTYLEOWN — [bindings] `\DeclareCaptionStyle{ms}{labelsep=endash}\captionsetup{style=ms}`: the style is not applied
    (":" for "–"), as before. `\DeclareCaptionStyle` stands in 233 of 35,942 papers, most in shipped style files; 1
  - EXECOPTIONSNIL — [engine] `\ExecuteOptions` while `\CurrentOption` is `\@nil` (after geometry loads): TeX errs there and
    leaves it empty (latex.ltx:18615 stops at the first `\@nil`); ours gives `\@nil` back and errs at the next use, or not at
    all. And a request for a package the real class had loaded (natbib under revtex4-2) empties the macro, TeX keeps it: the
    comment in `apply_new_options_on_reload` says "is the load", it "may be". No paper seen; 1
  - EPTCSEMAILFONTSIZE — [bindings] eptcs: `\email{\fontsize{8}{9}\selectfont a@b.c}` in `\author` is an undefined `\@nil` Error at
    `\maketitle`; pdflatex none. `\small` there is right. Not `\CurrentOption`'s `\@nil`. Site: `eptcs_cls.rs:59`
    (`\lx@address@urlfont`); the reader that errs is not found. Witness 1506.03556 (0 Errors on 0.8.0,
    though this small case errs there too); 1
  - MEMENUMOPT — [bindings] memoir without the enumerate package: `\begin{enumerate}[(i)]` prints "[(i)]" and numbers 1., 2.,
    on 0.8.0 too; pdflatex gives (i), (ii) and "See i" (memoir has enumerate's argument itself, `\EmulatedPackage{enumerate}`).
    Our `{enumerate}` is the kernel's there. Cure: memoir's binding takes our enumerate binding. No paper counted; 1
  - MEMEMULATED — [bindings] memoir's emulated packages, one by one (never the whole list as loaded, KNOWN_PERL_ERRORS 668
    and OD 605): with ccaption `\legend` is a numbered caption and the next figure one too high; with titleref a title is its
    number; with tocloft `\listoffigures*` prints a "*"; `abstract` (1 Error) and `index` (3 Errors), read raw, err where
    pdflatex does not. `\DisemulatePackage{X}` must still load X; 5
  - MEMTHANKSMARK — [bindings] memoir's title `\thanks` note has no mark, where pdflatex prints ∗ (memoir.cls:2501
    `\thanksmarkseries{fnsymbol}`), with and without titling, on 0.8.0 too: memoir's binding declares no title marks
    (`declare_fnsymbol_title_block`). `\thanksmarkseries{arabic}` and `{alph}` lose the mark too (TeX 1 2 3, a b c).
    `package-bindings/titling_under_memoir_sets_no_title_page`; 1
  - TUFTEEMPTYCAP — [bindings] a tufte `{figure}` with an empty caption, or with two, takes a number for each: pdflatex sets
    the last stored caption only, and none where it is empty (tufte-common.def:1207-1213, :1267), so later figures are one or
    two too high; 0.8.0 alike. A float of the document's own on `{@tufte@float}` is right. RED
    `captions-floats/tufte_figure_with_an_empty_or_a_second_caption`; 1
  - TUFTESTARCAP — [bindings] `\caption*` in a tufte `{figure}`, `{figure*}`, `{table}` or `{table*}` with the caption package
    loaded: the class's own `\caption` knows no star (tufte-common.def:1247), so pdflatex prints "Figure 1: *" and the text in
    the float; ours is an unnumbered caption, and later figures are one too low; 0.8.0 alike. Without the package, and in
    `{marginfigure}`, as TeX. RED `captions-floats/tufte_starred_caption_with_the_caption_package_is_numbered`; 1
  - TUFTEFLOATLEFTOPEN — [bindings] in a tufte class, a plain `\@float` of the paper that closes with a group still open in it
    (pdflatex: 1 error, then right): later figures with `\caption[short][offset]` print "[" as the caption, as on 0.8.0. The
    `\let\lx@tufte@begin@float\relax` lives as long as the float's frame. Cure: no `\let`; `\lx@tufte@begin@figure` skips only
    its two `\global\let`s inside another float. Beside it: `\lx@tufte@latex@caption` needs a default. No paper seen; 1
  - OWNFLOATSUBCAP — [engine] a float type made by hand (`\newcounter{scheme}`, `\@float{scheme}`) whose body holds a
    `{subfigure}` with a caption prints "Scheme 0"; 0.8.0 printed "Scheme 1". pdflatex prints "Scheme 1" after one error of
    caption's ("Undefined counter `subscheme'"). Under tufte's `{@tufte@float}` the same; 1
  - AMSTHMNOFONT — [bindings] a style the document writes without a font (`\def\th@bare{\thm@headpunct{!}}`) has an italic
    body: amsthm's `\@thm` sets `\normalfont` first (amsthm.sty:131), our declaration starts from the kernel's `\itshape`
    (`raw_theorem::begin_theorem_style`); 0.8.0 alike. No paper seen; 1
  - AMSTHMSTYLEUSE — [bindings] a style is run as its theorem is declared, where amsthm runs it at each use (amsthm.sty:130-141):
    a style that calls an undefined command is 1 Error for a theorem the paper never uses (`\def\th@newremark{\th@remark…}`
    under an imsart.sty that undefines `\th@remark`, 2608.23480, clean on 0.8.0); pdflatex has none. Used, both err.
    `\thm@style{x}\newtheorem{…}` before `\newtheoremstyle{x}`: TeX uses the later style ("Hh 1:"),
    ours has a bold head and an upright body; 1
  - PSYLABELPOS — [graphics] today's pst-plot with `\psaxes[ylabelPos=right]` sets the y labels 10pt too far left (6.5pt from
    the axis, latex 16.5pt; 0.8.0 printed none). Site: the `\or` of `\lx@pst@vlabel`, `pst_plot_tex.rs`. No paper seen; 1
  - EQNLASTEMPTY — [math] `\begin{eqnarray}a&=&b\\\end{eqnarray}`: latex.ltx numbers the empty last row (2); ours steps the
    counter and prints no (2), with or without nccmath, 0.8.0 alike; AMSEMPTYLASTROW is the same for `{align}`. Site:
    `rearrange_eqnarray`; 1
  - NCCINTERTEXT — [math] nccmath's `{eqnarray}` takes `\intertext` (nccmath.sty:395; ours 2 to 4 Errors, the text inside the
    formula), and its `\intertext[<skip>]{…}` in `{gather}` puts `3pt]{…}` into the formula; 0.8.0 alike. 2 of 147 nccmath
    papers use `\intertext`, none in `{eqnarray}`; 1
  - SPILLTEXTWRAP — [streaming] 2302.12135: a debug build wraps the title page's affiliations in `<text>`, the release builds
    do not. The logs differ only in where the body first spills to disk (after 7,526 or 7,529 pieces), so the markup seems
    to hang on the memory in use; cause not proven; 1
  - PICTURELINEXSLT — [perf] `picture_line` (`LaTeXML-picture-xhtml.xsl:51`, since #1386) counts a picture's siblings for
    each picture directly in a figure: of a figure of 2,000 the transform costs 30.2 G instructions, 18.7 G with it
    passed by. The rest is quadratic in 0.8.0 too (18.0 G), its cause not looked for. The line's pictures could be found
    once, by a key. No paper seen; `PERF_PICTEXXSLTMATCH`, second finding; 2
  - PICDARKDOT — [css] on a dark page each dot of a PiCTeX curve set by `\circle*` stands 5 px right of its place
    and 5 px above it, and a curve of 183 dots makes its figure 92 px taller (Chrome; Firefox 78): since the class
    `ltx_picture` is on every drawing of a float (1211.2024: 74,432, 7 in 0.8.0), ar5iv.css's dark
    `svg.ltx_picture { padding:.33rem }` pads each dot. On a light page the dots stand as in 0.8.0. Cure in ar5iv.css:
    no padding in a box 0pt wide. The curve itself is PICTEXDRAW's, its dots strewn over lines, as in 0.8.0; 1
  - PICWORDLINE — [figure model] a small picture of a float beside words is still taken for a drawing where it opens the
    line (it stands before the `ltx:p`, `FIGURE_MODEL.md` §7 FRACTION-INLINE: a share of the line too) or where the
    words are in a `\textbf` (`is_float_drawing`, `svg.rs`, does not enter it). Only the class and the share; the words
    and pictures are right. RED `captions-floats/pictures_that_open_a_line_of_words_red`; 1
  - LTINFLOATNUMBER — [kernel] a longtable without a caption, or ltablex's `{tabularx}`, in a captioned float gives the float's
    `\ref` its own hidden number (longtable.sty:115 steps in its group): 2508.03892 refers six times to "Table 1" for 2,
    2411.11637 to 2 for 1. `merge_float` (latex_constructs/mod.rs) moves the inner `ltx:tags` beside the float's. Fix: drop
    them where the float has its own. Repro `captions-floats/longtable_in_a_captioned_table_takes_its_number_red`; 1
  - LISTLINES — [post] the list of figures or tables has no line for a float's second caption, repeats the float's line for
    each captionless longtable in it, and lists `\caption[]{x}` as "x" (latex.ltx:17401-17405; `latexml_post/src/scan.rs`
    takes the first `ltx:toccaption`, `longtable_sty.rs` sets `inlist='lot'` always). After CAPTWO; with LTEMPTYOPT and
    LTLOT-NUANCES. Repro `captions-floats/lists_have_one_line_per_caption_red`; 2
  - ENUMRESUMEKEYS — [bindings] enumitem's `resume*`, `resume*=x` and a bare series name go on with the number and lose the
    saved keys (enumitem.sty:985-1020, :1130-1142): 2110.10756 prints "4." for "(A4)", 2305.04751 "3)" for "(CG3)", labels
    and references. Fix: `enumitem_sty.rs` saves the list's keys at its end and sets them before the next list's. Repro
    `list-structure/enumitem_resume_star_and_series_red`; 1
  - IEEELISTLABELS — [bindings] IEEEtran's item labels "1)", "a)", "i)", "A)" (IEEEtran.cls:1993-2002) print as article's
    "1.", "(a)", "i.", "A.": 2003.07333, 2504.12877, 1710.03381. 797 of 35,942 papers have an `{enumerate}` under
    IEEEtran, 499 of them without a list package. Fix: the four `\labelenum…` in `ieeetran_cls.rs`; goldens move. Repro
    `class-bindings/ieeetran_list_labels_and_theorem_heads_red`; 1
  - CLASSTHMHEAD — [bindings] a class's own theorem head loses its punctuation: IEEEtran "Theorem 1:" (IEEEtran.cls:5585-5590,
    "." under `compsoc`; 1110.0084), elsarticle "Theorem 1." (elsarticle.cls:1193-1199), mnras (mnras.cls:986-990).
    `{description}` too: revtex4-1, revtex4-2 (revtex4-2.cls:6505), emulateapj and smfart write "Aa:", ours "Aa"; acmart
    writes "Aa" (acmart.cls:1086), ours "Aa:". Repro as IEEELISTLABELS; 1
  - LEQNOSIDE — [kernel] a display's `\leqno` number stands on the right; TeX sets it on the left (tex.web section 1204). Perl the
    same (`\leqno` is `\let` to `\eqno`, TeX_Math.pool.ltxml:1266). The reverse too: `\eqno(7)` under a `leqno` class option or
    amsart stands on the left, in TeX on the right. 0803.1937 "(A)", "(C)". 1,323 papers mention `\leqno`; under amsart its side
    is right (1505.00038). Fix: the number carries its own side. Repro
    `cross-references/leqno_number_stands_on_the_left_red`; 1
  - QEDEQNUMBER — [bindings] `\qedhere` in a numbered `{equation}` prints "∎ (9)", the mark in the formula; amsthm sets it under the
    number at the margin (amsthm.sty:330-341), and under `leqno` at the right end of the formula's line: 2104.02465. Perl the
    same. Not to copy: with `\tag{x}` amsthm prints the equation's number for the tag. Repro `package-bindings/theorem_end_mark_and_named_references_red`; 1
  - AUTHORTABLEMACROS — [frontmatter] an author table of the paper's own `\maketitle` with two columns (`{cc}`, names parted by
    `&`): false `&` and `\omit` Errors, both affiliations at the last author; in 0.8.0 too. No paper seen; 2
  - AUTHORLINESCOPE — [frontmatter] a definition, a flag or a size set in one line of the author block acts in the other lines
    and in `\date`, where LaTeX's table keeps it in its cell; in 0.8.0 too. No paper seen; 2
  - AUTHORCELLBANG — [frontmatter] `\multicolumn{1}{!{x}c!{y}}{Univ A}` (array's `!{}`) in an author line prints "xc!y" and
    loses the text; right in a body table; in 0.8.0 too. No paper seen; 1
  - AUTHOROWNTABFONT — [frontmatter] the italics of a `\multicolumn` cell in the author's own `{tabular}` inside `\author` are
    lost with a Warning; 0.8.0 right. No paper seen; 1
  - AUTHORCELLTWO — [frontmatter] a paper's macro that prints two `\multicolumn` cells (`\two{Univ A}{City}`) gives the first
    affiliation twice, with an `\omit` Error; 0.8.0 has the words right, the Error too. Cure: an item cut inside a macro's
    body needs the macro expanded first (`emitter/cells.rs`). `\two{Ann Able}{Univ A} \and …` puts the affiliation into the
    name. Repro `author_macro_of_two_multicolumn_cells`; no paper seen; 2
  - AUTHORMAILMATH — [frontmatter] a formula after an address (`ann@a.org $\alpha$`) becomes a note of the author, with a
    Warning, with or without a cell; in 0.8.0 too. Repro `author_mail_beside_a_formula`; 2
  - AUTHORTABLEINCELL — [frontmatter] a tabular of the author's own inside a `\multicolumn` cell stands in the name, with an
    `\omit` Error; in 0.8.0 too. Repro `author_own_tabular_in_a_multicolumn_cell`; no paper seen; 2
  - AUTHORENTRYFONTS — [frontmatter] an affiliation in two font groups (`{\bf Univ A}, {\it City}`) or with a note in its
    middle (`\textit{Univ A}\thanks{Grant}, Paris`) is written as plain text with a Warning, with or without a cell; in
    0.8.0 too. Repro `author_entry_of_two_font_groups`; 2
  - ALIGNEDNOTEROW — [math] a note in a later row of an `{aligned}` that is alone in its display is printed by the first:
    `rearrange_lone_ams_aligned` (`amsmath_sty.rs`) leaves every note before the rows of the group it makes, so the row
    is not in the XML. 2502.11323 (row 4 of 4). The like for a middle row of three or more joined `{eqnarray}` rows,
    printed by the last. Repro `cross-references/display_note_of_a_later_row`; 1
  - EQNOLABEL — [xref] `$$ a=b \eqno(7)\label{h} $$`: `\ref{h}` prints "(7)", pdflatex the section's number, as `\eqno` sets
    no `\@currentlabel`. `\lx@eqno` (`tex_math.rs`) gives the display tags, which the reference reads; Perl too. 20 cells;
    hep-th0012173, hep-th9804008. Needs a ruling: ours is kinder to the reader; 1
  - QEDEMPHEQ — [binding] `\qedhere` in `{empheq}`: in `{empheq}{align}` our number stays beside the QED, where TeX
    replaces it (`\@currenvir` is `empheq` there), and the page shows a QED where TeX loses it (also in `{split}`).
    57 cells; 10 papers load empheq and use `\qedhere`, none found wrong; 1
  - INTERTEXTLABELERR — [xref] a labelled `{equation*}` in an `\intertext`, a labelled row after it and a labelled `{align}` after
    that: a false "Multiple \label's" Error, pdflatex none; with `{displaymath}` there too now. No paper seen; 1
  - XARGSLONG — [macros] `\newcommandx\x[1]{…}` (xargs) records no `\long`: patched by etoolbox it stops at a blank line of
    its argument, 2 Errors, pdflatex 0. 0.8.0 alike; no paper seen; 1
  - XYCELLLABEL — [math] a `\label` at the head of an `\xymatrix` cell: xy's own `\halign` (`xymatrix.tex:120`) looks for an
    `\omit` by expansion, and our `\label` opens into `\lx@hidden@noalign{…}`: 4 Errors (1209.0937; Perl 0). A `\protected`
    `\label` cures it and breaks 0705.3752, where `\label{…}` heads an `align` cell before `^{I\!}{E…}` and the formula must
    be parsed through it; protected only in `\xymatrix`, `{align}` beside it still has 4. For the family of labels in
    displays. Repros `c16.tex`, `c16s.tex` of the study HOSTILE_KERNGAPS; 2
  - TBLRCENTERING — [tables] `\centering`, `\raggedright` and their like in the last column of a `{tblr}` swallow the row's end
    without an Error: `\begin{tblr}{ll}Ka & \centering ab \\ Kb & cd \\ \end{tblr}` is one row, pdflatex two (tabularray cuts
    the rows before a cell runs, so a cell cannot change the `\\`). 0.8.0 the same. 51 of 35,942 papers use `{tblr}`; 1
  - TITLECRLATE — [frontmatter] a title or date whose paper redefines `\\` after `\title` still runs the paper's: the
    field is queued at `\title` with LaTeX's `\\` only if it is another by then. Cure: the reset in
    `digest_frontmatter_item` (`frontmatter/queue_digest.rs`) for the title, subtitle and date, and the queued one
    dropped. The queue's content cannot always carry it: `date_legend_calls` compares it to `\@date`. KOMA's `\subtitle`
    takes no `\lx@add@subtitle` and has the same fault. No paper; RED repro
    `sectioning-frontmatter/title_cr_redefined_after_the_title`; 1
  - AFFILCR — [frontmatter] a REVTeX affiliation in a paper that redefines `\\` runs the paper's, where REVTeX sets its
    own (revtex4-1.cls:2900); so do REVTeX's and IEEEtran's headings. No paper; RED repro
    `sectioning-frontmatter/revtex_affiliation_breaks_at_latexs_cr`; 2
  - ENDHTEST — `\ifx\endtable\float@endH` inside an `[H]` float says "not H" where float.sty says "H": `\end<type>` keeps
    our own meaning in an `[H]` float. No Error, no paper; 2
  - JABBRVACCENT — `\JournalTitle{What{\'}s …}` raises 2 Errors: our `jabbrv` stub (`latexml_contrib/src/jabbrv_sty.rs`)
    returns its argument, the package reads an accent as characters. 2507.13068, of 121 papers that load jabbrv; 2
  - AUTHORBOXHSPACE — [frontmatter] an `\hspace` inside a box of an author's name (`\stackengine`) is read as a gap
    between names: "Nguyễ" and "n". In body text it is right. 2507.16081; 2
  - TITLECRCLASS — [frontmatter] a class that sets its title outside a `center` prints it with the paper's own `\\`:
    nature.cls:61, cas-sc, artikel3, hitec, kluwer, tufte-handout, tufte-book. `\def\\#1{[X#1]}\title{TiA \\ {TiB}}` is
    "TiA [XTiB]" there; ours breaks the line in every class since KNOWNCAUSEB (until then it ran the paper's in every
    class, wrong in the other 24 tried). One reset at `\title` cannot serve both: with TITLECRLATE's move the class can be
    asked. No paper seen; 1
  - SIPHRASEMIX — a siunitx range phrase with both `\GetTranslation` and a command that tests for a star gives 9 Errors
    (pdflatex none): the layer knows siunitx's default phrase by that command's name (`siunitx_sty/version3/compounds.rs`);
    compare it with the default itself. No paper seen; 1
  - BLOCKTRIAL — [frontmatter] a class's title block that meets an Error in our trial run counts as printing nothing: a store the
    block reads as data (a column specification, a length) doubles the author block (2602.06105: 3 Errors, 0.8.0 right), and a value
    with an undefined command drops the block with a Warning only (no paper in 7,990). Since #1611. `HOSTILE_BLOCKTRIAL`,
    `RC_AUTHORTWICE` (2026-12-31); 2
  - SELFALIGNROOT — [alignment] a cell whose template opens the same alignment again is caught by a repeat count, not by the walk that
    sees it; the walk guard is written and tested (branch `pk/SELFALIGN-parked`), held back because no paper is known and the branch
    costs up to 0.28 % more instructions. Report `2026-12-31_payload_SELFALIGN`; 1
  - AUTHORLINESTATE — [frontmatter] a definition or a flag set in one author line acts in the next, where TeX keeps it in its cell, and
    a document's own `\multicolumn` with four arguments loses the fourth there. 0.8.0 alike; no paper seen; 1
