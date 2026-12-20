# latexml-oxide 0.8.1: the full list of changes

The release summary will be the `## [0.8.1]` section of [`CHANGELOG.md`](../../CHANGELOG.md). This file keeps every
entry the release's pull requests wrote, with its guard tests and design references (`OXIDIZED_DESIGN_DIVERGENCES #N`
is [`docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md`](../parity/OXIDIZED_DESIGN_DIVERGENCES.md)). A pull request does not
edit this file: it adds its entry as a new file in [`unreleased/`](unreleased/), a path no other pull request touches,
and each release preparation folds those files in here as a counted `### 0.8.1-rcN` group
([`RELEASING.md`](RELEASING.md) step 2). `### Earlier entries` holds the entries written here before that rule.

## Changes

### 0.8.1-rc1
<!-- 200 entries -->

  - **Figures placed by a dvips `\special{psfile=…}`**: the file name or option written last is now read, so
    `\special{hscale=50 vscale=50 psfile=f.eps}` shows its figure and a last `vscale`, `angle` or offset applies; a
    `psfile=` special with no file name is a Warning. Spaces around `=` are read as dvips reads them, a value
    such as `hscale=50,vscale=40` is its leading number, and a `psfile=` inside PostScript code
    (`\special{ps: …}`) no longer makes a graphic. A `hoffset` or `voffset` no longer crops the figure or adds a blank
    margin (dvips only moves the figure).

  - **An affiliation under a line of several authors is each one's**: after one `\author{Ann Able, Bob Baker, and Cy
    Cole}` (or `Ann Able and Bob Baker`), the `\affil`, `\affiliation` or `\address` set under it belongs to every
    name on that line, as the PDF prints it, no longer to the last name alone (kapproc, the generic OmniBus class,
    amsart, iopart, IEEEtran). One that prints marks of its own on its lines stays with the last name. A list of one
    e-mail address per author under such a line, `\email{a@x.org, b@x.org}`, goes to the authors in order (kapproc,
    amsart, aastex, aastex6, `\authoremail`, revtex4-2, acmart); a single address still goes to the author it spells,
    else to the last name.

  - **A file name with a non-ASCII character no longer stops the conversion**: a class option such as `journal，11pt` (a
    full-width comma), which babel looks up as `babel-journal，11pt.tex`, or `\IfFileExists{amsmaté.sty}` is simply not
    found, as in pdflatex, where the match against the compiled bindings panicked and left an empty document.

  - **epsbox.sty's figures are kept** (the ASCII JTeX figure macros; not in TeX Live, no Perl binding; loaded by
    `\usepackage{epsbox}`, a `\documentstyle[…,epsbox]` option or `\input epsbox.sty`): `\epsfile{file=…}` with its
    keys `width`, `height`, `scale`, `hscale`, `vscale` and `aspect`, `\psbox[…]{…}` and `\postscriptbox{w}{h}{…}` /
    `(w,h){…}` are `\includegraphics` at the size epsbox computes from the keys and the file's bounding box;
    `\psdraft` and `\psfull` do nothing. A copy the paper ships, which places each figure by a jdvi2kps `\special`, is
    read after the binding, whose commands it keeps. Witnesses cond-mat0409673 (1 Error, 0 figures → 0, 6),
    cond-mat9906231 (1, 0 → 0, 7), cond-mat9807340 (1, 0 → 0, 7), astro-ph0001273 (1, 0 → 0, 10), 0710.5209 (1, 0 →
    0, 1); guards `perfect_kernel_batchepsbox` and the `epsbox_*` row of `guard_rows::package_bindings`.

  - **Under arabtex, `comment`, `lstlisting`, `verbatim*` and `filecontents*` convert as without it**: a `comment` body
    took the rest of the paper with no error and `lstlisting` was undefined; arabtex's own `\end` now serves only its
    Arabic environments. Guards: the `guard_rows::package_bindings` rows of `package-bindings/arabtex_*.tex`.

  - **Theorems and proofs in classes that carry their own copy of amsthm**: a class that inlines amsthm (icmart,
    emsprocart, irmaems, icm2010, ap-jnmp and the World Scientific classes) now loads the amsthm binding first, so its
    theorems and proofs are `ltx:theorem` and `ltx:proof`, numbered as in the PDF, and a `\ref` to a theorem prints
    the theorem's number instead of its section's.

  - **The 1994-2000 ACL and COLING styles cite as their papers print**: under `aclap`, `colacl`, `eaclap` and `colap`
    (in no TeX tree), the acl.bst label `\bibitem[\protect\citename{Chen and Lee}1994]{key}` gives the entry's
    authors and year where it was an undefined-command error, the `\citename` argument taken whole, commas and all
    ("Marcus, Santorini, and Marcinkiewicz", 1993). `\cite` prints "(Arnold et al., 1988; Beaven, 1992a)",
    `\shortcite` "(1992a)" and `\newcite` "Chen and Lee (1994)", each with its optional note after the year, `\And` and
    `\AND` separate the authors, and `{thesourcebibliography}` is a second bibliography, "Sources of Attested
    Examples". With a paper's own copy of the style, these forms hold over the copy's, whose `\newcite` printed "?)".
    fullname.sty's `\cite`, `\shortcite` and `\namecite` read the same labels. A `\cite{}` or `\shortcite{}` with no
    key, which cites nothing, is a Warning, as LaTeX's "Citation ` ' undefined".

  - **tipa's extIPA diacritics and phonetic text**: extraipa's `\spreadlips{s}`, `\bibridge{t}`, `\partvoiceless{z}` …
    are Unicode's combining marks (s͍ t̪͆ ₍z̥₎), `\textipa` is a text tagged `und-fonipa`, and the T3 letters tipa
    left without a character (ɿ ʅ ʮ ʯ ʹ, the ejective ʼ, ꞓ ≠) print, as LaTeXML PR 2896 maps them.

  - **Scientific Word's tcilatex.tex defines its `\Q…` fractions, `\stackunder` and `\Sb … \endSb`** where each was an
    undefined-command error: `\QATOP{n}{2}`, `\QATOPD\{ . {a}{b}`, `\QDABOVE{1pt}{a}{b}` are the file's `\atop`,
    `\…withdelims` and `\above` fractions whatever was loaded first; `\stackunder`, `\sum\Sb j=1 \\ j\neq i \endSb`
    (a two-row script), `\overarrow` and `\underarrow` only when no AMS package (amsmath, amstex, amsgen) came before
    `\input{tcilatex}` and the paper's own copy loads no amsmath, as the file's guard decides, so an author's later
    `\newcommand` of these names stands. A paper's own tcilatex.tex, with no AMS package before it, is read to its end,
    as in TeX: its `{multiline}` note is typeset and no conditional is left open.
  - **An AMS package a class or package binding loads where the original does not counts as not loaded**, as in TeX:
    after `\documentclass{spie}` (and the other classes whose binding loads amsmath for papers that use it unloaded),
    `\usepackage{amsthm}`, `\documentclass{llncs}` or `\usepackage[all]{xy}`, `\@ifpackageloaded{amsgen}` (and amstext,
    amsbsy, amsopn) is false until the document loads one, so tcilatex.tex's guard reads what TeX loaded.
    A document's own `\usepackage{amsmath}` then loads them as TeX does, over what came between: after `\usepackage{bm}`,
    `\boldsymbol` is amsbsy's (the formula's source keeps `\boldsymbol`), and amsopn's `\log` replaces an earlier
    `\renewcommand{\log}`.

  - **A paper's own svjour.cls copy, under any name, no longer stops at "No valid journal specified in option
    list"** when the journal option file it asks for (`svepj.clo`, `svcmp.clo`, `svglobal.clo`) is not shipped: the
    class is read to its end; a shipped option file is read as before.

  - **tabularht's environments and row spaces convert** as the tables they extend; loading the package no longer
    raises Errors or prints PostScript text in tables.
  - **Old copernicus class copies print "Introduction", "Conclusions"** and their other English section names.

  - **physics' optional arguments pair nested brackets**, as LaTeX's own argument reader does: `\Tr[\fat[\ell]{h}]`,
    `\Pr[A[B]C]`, `\sin[a[b]](x)` and `\dv[\fat[2]{n}]{f}{x}` keep their whole argument; brackets that never pair
    before the paragraph ends give TeX's Error and keep their text.

  - **physics' `\trace`, `\Trace`, `\rank`, `\erf` and `\Residue` are plain operators**, as the package declares them:
    `\trace(\rho &(F+G))` in an `align` no longer errs; `\tr`, `\Tr`, `\Res` fence a `{…}`, `[…]` or `(…)` argument
    as physics' `\opbraces` does, and are the plain operators under `notrig`.

  - **Kluwer's proceedings class kapproc.cls has a binding**: `\articletitle[short]{…}` is the document's title and
    `\articlesubtitle` its subtitle; `{chapthebibliography}` and `{chapreferences}` are the bibliography, and
    `\chapbblname` with `\chapbibliography` reads the named `.bbl`; `\letteredcaption` numbers figures and tables
    1a, 1b as the class does; `\sidebyside` sets two panels; `\chapappendix` and `\appendix{title}` head "Appendix:
    title" and letter the equations, figures and tables after them (A.1); the figure and table tags read "Figure 1"
    and "Table 1" as the class prints them; the acknowledgments are headed "Acknowledgments", and "Acknowledgment"
    for `\acknowledgment`, as the class heads them; `\ion{H}{1}` prints "H I" and enumerate labels carry no
    period, as the class prints them; `\sphline`, `{tablenotes}`, `\sectionequationnumber` and the title
    block's fonts work, a `\documentstyle[psfig]{kapproc}` loads its style options, and the bibliography-style and
    running-head switches are accepted. A paper that ships the class keeps the binding's markup; its copy adds only
    the commands the binding lacks.

  - **`--init=latex.ltx` builds on a TeX Live tree whose `glyphtounicode.tex` inputs `glyphtounicode-cmex`** (issue
    1277): `\pdftexrevision` is the tree's pdfTeX revision (1.40.28 on TeX Live 2025, 1.40.29 on 2026), as
    `\pdftexbanner` says, so latex.ltx reads the file by `\input` as pdfTeX does; expl3's engine version string is the
    tree's too. `\meaning` of either shows its text (`macro:->28`).
  - **A format build that errs no longer runs away** (issue 1277): `--init` stops at the error cap of 100, as Perl does,
    and a build that ends in a fatal error writes no format and leaves an existing one in place. A build with errors
    still writes its format, and exits nonzero.

  - **A `smallmatrix`, `{subarray}` and `\substack` set their rows close to TeX's in Chrome; Firefox keeps its own row
    gap** (issue 1254): their `<mtable>` carries the class `ltx_scriptstyle_array` (also mathtools' and physics' small
    matrices and AMS-TeX's `\Sb`), which the bundled stylesheet gives 0.15ex of vertical cell padding in place of the
    browser's 0.5ex; a table nested in such a cell keeps its own row height; residual in row R SCRIPTARRAYFF.

  - **A reference to a symbol tag prints the tag alone**, as `\ref` does in TeX: `\tag{+}`, `\tag{$\ast$}`, a
    `\fnsymbol` footnote or a `\textbullet` enumerate item gives "(+)", "∗", "*", "•", not "(+ ‣ 1)"; a contents entry,
    `\nameref` or navigation link to a title of symbols (`\subsection*{$\dagger$}`) prints "†" alone (issue 1253).

  - **A standalone sub-file's preamble is skipped on every route (issue 1251).** `\input`, `\include`, `\import` and
    `\subimport` skip it as standalone.sty does: a sub-file's `\standalonetrue`, title or packages no longer reach the
    main document; under `subpreambles`/`sort`/`print` it runs, scoped to it. OXIDIZED_DESIGN_DIVERGENCES #463.

  - **A longtable caption written after the rows is under the table** (issue 1250), as pdflatex prints it; one before
    the rows, or in a head or foot group, stays where it was, and one between rows goes to the nearer edge. Guard rows
    `alignment-bindings/longtable_end_caption_follows_the_table.tex` and siblings.

  - **An undefined `\if…` command no longer swallows the rest of its file** when nothing after its first use closes it
    (an `\ifthenelse` or `\iftoggle` used without its package): it is reported as undefined and the text after it is
    kept, as TeX keeps it, instead of being skipped as a false conditional; so is one `\expandafter` expands. Where
    that first use is closed, the command is read as a false conditional from then on, as before.

  - **An `&` inside a fraction's argument in an alignment cell is a character**, as in TeX: `\frac{\partial\ifx&#1&…}`
    in an `align` no longer ends the column and loses the fraction, and `\tfrac`, `\genfrac` or an amscd arrow label in
    an array cell keep the argument they lost without a word.

  - **An alt-only FontAwesome name reports its error, as pdflatex does.** `\faPencil`, `\faIcon{pencil}` and the 15
    other names whose free fonts hold only an `-alt` form raise the package's "icon … was not found" Error and still
    print the `-alt` icon.

  - **equations.sty's `{eqalignno}` and `{eqalignno*}` convert**: each row is an equation with its own number and
    label, `\nonumber` and `\yesnumber` work, and `{subequations}` numbers the rows 1a, 1b, …; they were undefined
    alignment internals and stray `&` Errors.

  - **enumitem's description `style=nextline` and `style=multiline` are laid out**: the list carries the class
    `ltx_description_nextline` or `ltx_description_multiline`, and the bundled stylesheet starts the item text at the
    list's indent, a `nextline` label wider than the indent on its own line, a `multiline` label wrapped inside it,
    its words whole up to half the list's width (issue 1210).
  - **A list nested in an enumitem list with `leftmargin=` keeps its own default indent** in the bundled stylesheet,
    instead of taking the outer list's margin again.

  - **Elsevier's ecrc.sty without its file.** Its setters (`\journalname`, `\runauth`, `\jid`, `\dochead`, …) store as
    the style does, `\dochead`'s line becomes a frontmatter note and `\CopyrightLine` the copyright statement (one
    with `\copyrightyear`'s), and a copy the paper ships is read in the binding's place, its stores reaching the
    frontmatter as a raw package's do. Guards: `package-bindings/ecrc_*.tex` rows, `batchecrcstub_*`.

  - **Format cache and token limits.** Under `HOME=/` (`docker run --user`) the format cache goes to the temp dir,
    no longer failing; latexml.sty's `tokenlimit` holds past later file opens, as in Perl; a non-numeric
    `LATEXML_TOKEN_LIMIT` counts as unset. Guard: `batchclismall_tokenlimit_option_holds_past_an_input`, two unit tests.

  - **A `\noindent` note beside a caption in a boxed minipage is placed like the same box without `\noindent`**: in an
    `\hbox` (bioinfo's `\processtable`), an `{adjustbox}`, a `\raisebox` or a TikZ node the table or figure holds its
    caption, and captioned minipages in a tabular's cells are separately numbered figure panels, each with its own label
    — they had stayed in an invalid block with three Errors per box.

  - **boxedeps.tex's figures are kept**, in LaTeX and plain TeX (`\input boxedeps`, `\input BoxedEPS.tex`,
    `\input BoxedEPSF.tex`, `\usepackage{boxedeps}`; not in TeX Live, no Perl binding): `\BoxedEPSF{file scaled N}`
    (`scaled` also after a line break, never inside a brace group), `\BoxedArt` and the top- and bottom-aligned
    forms are `\includegraphics` with the scale in thousandths, `\ForceWidth`/`\ForceHeight` (and `\ForceOn`) its `width`/`height`, the trims its
    `trim` (moved by `\hSlide`/`\vSlide` over the scale, as boxedeps moves the ink; a window past the figure's
    edge on the forced side stops there, the figure at the forced size's scale), `\SetEPSFDirectory` the file's
    prefix and `\SetDefaultEPSFScale` the default scale; `\EmulateRokicki` gives epsf's `\epsfbox` and `\epsfxsize`, and
    the 24 driver setters and the frame switches do nothing. A copy the paper ships is read after the binding, whose
    commands it keeps, so a copy set to the epsf or OzTeX driver no longer loses every figure in silence. Witnesses
    cond-mat0001390 (5 Errors, 0 figures → 0, 3), hep-ph0401210 (4, 0 → 0, 6), math9806089 (13, 0 → 9, 51), math0010095
    (its shipped BoxedEPS.sty: 0 → 6 figures), gr-qc0105081 (9, 0 → 0, 77), hep-ex9412002 (13, 0 → 2, 6),
    astro-ph9707336 (its 1991 BoxedEPSF.tex: 5 figures `xscale=0` → their forced width); guards
    `perfect_kernel_batchboxedeps` and the `boxedeps_*` rows of `guard_rows::package_bindings`.

  - **blkarray: a `blockarray`'s own preamble delimiters fence its rows, in math and in text (a text blockarray's cells
    are text, as a `tabular`'s); a fence every row of its block spans keeps its label; `\BAenum` numbers the rows.**

  - **A paper option sets the paper size.** article's, report's, book's, amsart's, IEEEtran's and geometry's paper
    options set `\paperwidth`/`\paperheight` as LaTeX does, geometry keeping landscape as geometry.sty does; acmart
    sets its format's paper, and a style's own geometry options after a binding loaded geometry set the paper (layaureo
    no longer errs); hyperref keeps `\HyOrg@appendix`, and realboxes' `\Rotatebox` rotates. Guards:
    `perfect_kernel_batchbindgaps3`.

  - **Class copies that inline amsthm 2.20 keep their `{proof}` and `\qedsymbol`.** `\[` carries the `$$` LaTeX
    keeps for amsthm's patch of it, so the patch no longer reads on and swallows the class's following definitions up
    to the next paragraph break (icmart, emsprocart, irmaems, icm2010 and other 2004-2016 classes); a display's
    markup is unchanged.
  - **A cell's `\aftergroup` material no longer aborts the conversion.** A box built from a table or alignment
    cell's `\aftergroup` list — amsthm's `\qedhere` square in an `align*` row, a `\lefteqn` — read the alignment
    while the cell's end still held it, and the conversion stopped with a panic; it now converts with the cells whole.

  - **A quote, a list or a display equation in an acknowledgements environment stays inside the acknowledgements**, and
    the environment's end no longer errs when a `\section*`, a bibliography or a figure inside it closed them; a Warning
    names what did.

  - **sn-jnl tables keep their rows: a `>{\raggedleft}p{…}` last column's `\\` ends the row, as the class's own
    `\raggedleft` and `\raggedright` leave it.**

  - **pst-node's `\psspan` spans its columns**: under pst-all it no longer loops until the conversion stops, and with
    pst-node alone it is defined.

  - **physics' `\opbraces`, `\trigbraces` and `\fbraces` are defined**: an operator a document wraps in them
    (`\DeclareDocumentCommand\sgn{}{\opbraces{\operatorname{sgn}}}`) applies to its argument instead of an error.

  - **IEEEtran's `\@makecaption` is the class's own**, by class mode: a document's or ieeecolor's
    `\patchcmd\@makecaption` no longer runs its failure branch; `technote` clears `conference`; under caption, xtab's
    direct `\@makecaption` takes caption's separator.

  - **MRM's abstract sets its `\section{Purpose}` headings as run-in bold labels, as the class does, and takes its
    `[Summary]` heading as its name; the body's sections are numbered from 1 again.**

  - **A listings style that names a listings internal converts without `\makeatletter`.** As in listings, `\lstset`,
    the style and language definers, `\lstinputlisting` and listing environments read their options with `@` a letter
    and `=` other, so `\lstset{basicstyle=\lst@ifdisplaystyle\small\fi}` no longer errs and sets displays small.

  - **`\ifcsname` ends its name at the first token that is not a character, as e-TeX does**: a `\fi` in the name is
    an Error and the document goes on, where it looped to a Fatal error, and a `\relax` is an Error, where it was
    skipped silently; `\unless\ifcsname` alike. A `\noexpand`ed command ends a `\csname` name too and is read again.

  - **A wrapped figure or table in a quote or a footnote converts without errors, and wrapfig's in an abstract too.**
    wrapfig's, picins', floatflt's, floatfig's and JHEP's wrap floats follow an abstract, or the paragraph that holds a
    quote, as a figure does; in a footnote or a cell they stay in place, as LaTeX sets them (a `{wrapstuff}` outside an
    abstract). OD #1254.

  - **A document's own `\split` no longer breaks `{split}` inside `align` or `gather`.** As in amsmath, these displays
    use amsmath's split whatever the document made of `\split`; a recursive redefinition there had ended the
    conversion with no output, a symbol definition had given dozens of errors.

  - **AGU's key points keep their list and heading.** agujournal2019's `{keypoints}` is a highlights note, "Key
    Points:" over its items, and the corresponding-author note keeps its "Corresponding author:" label.

  - **XML input keeps the text of its DTD's entities**: they are expanded at parse, and a split run carries them too; an external entity is never read, and its text, like an undeclared entity's, is lost with one Warning per entity name. Guards `cluster_cli::whatsinout::xml_input_*`.
  - **The core XML keeps two attributes that share a local name** (`lang` and `xml:lang`, `id` and `xml:id`), each with its own value; only a non-namespaced `_` attribute is stripped as bookkeeping. Guard `document::attribute_qnames`.

  - **A title page's `\thanks` notes carry the marks it prints**: report, book and `[titlepage]` article mark them in
    the `\thefootnote` in force as `\maketitle` begins (arabic, a preamble's `\fnsymbol`), titling's series after it,
    where the `\@makefnmark` in force prints the mark, itself or through a macro it calls (scrextend's).
    Guard `perfect_kernel_batchfmmarks::notes_are_marked_only_where_the_class_prints_marks`.

  - **thmtools and fancyref internals are defined.** thmtools provides thm-patch's `\thmt@original@newtheorem` (so
    create-theorem after thmtools defines its theorems), and varioref provides `\@vpageref`, so fancyref's
    `\fref`/`\Fref` print "Section 1" with no error or stray label text.

  - **A theorem's start and end run as in LaTeX** (`\newtheorem`, amsthm, ntheorem, thmtools, llncs/sv, a class's own):
    `\lem` and `\endlem` are macros that `\begin{lem}` and `\end{lem}` run, so a wrapper over a captured start no longer
    loops to a `PushbackLimit` Fatal, and a wrapper, an etoolbox patch or a command hook of either keeps its text.

  - **A class's or package's raw `\@starttoc` list is kept**: a `\tableofcontents` or list of floats ending in
    `\@starttoc{<ext>}` (book.cls's shape, KOMA's `\listoftoc`, the AMS classes' titled form) and float's `\listof` now
    give their list, not only a heading. Guard rows `starttoc_lists_where_it_is_called`,
    `starttoc_lists_only_what_floats_fill`.

  - **`\showthe` reads its whole operand, as `\the` does, and typesets nothing: `x\showthe\count0 y` gives "xy", the
    value "> 1." goes to the log, or to an open `\showstream`.**

  - **A paper's own old `pgfrcs.code.tex` no longer breaks TeX Live's pgf**: the pgfrcs binding takes all three
    `\Provides…RCS` call forms, as TeX Live's file does. Guard
    `perfect_kernel_batchrunaway395::old_pgfrcs_copy_takes_tl_call_forms`.
  - **`\pgfsys@begininvisible`/`\pgfsys@endinvisible` take no argument**, as in pgf: a tikz node hidden through
    `execute at begin node` keeps its picture and the rest of the document; the hidden text shows. Guard row
    `pgfsys_invisible_takes_no_argument`.
  - **A heading's title ends as LaTeX's paragraph end does**: under LaTeX's own headings a last space (an xspace
    macro's, a written one) goes, and a caption.sty caption's last macro keeps its text and leaves no last space.
    Guard rows `heading_title_ends_at_a_paragraph_end`,
    `caption_sty_text_ends_before_a_token`, `subcaption_text_ends_before_a_token`, `titlesec_title_keeps_a_users_empty`.

  - **The kernel's counter steps hand on the counter's name as LaTeX does**, in letters: cleveref's prefix (which
    counters a number lives within) is now right after sections, equations, captions and theorems, and a package
    comparing a counter's name with `\ifx` matches. Guard `perfect_kernel_batchrefstepcat`.

  - **A `\read` or `\readline` loop over a file's equal lines is no box cycle**: each line read is input progress to the
    cycle guards, so 9,000 equal lines no longer end in `Fatal:Stomach:Recursion`; reading past the end still does.
    Guards `perfect_kernel_batchcyclepersist::a_read_loop_over_equal_lines_is_no_cycle` and its counted sibling.

  - **quantumarticle, aa, AAS, ICML and MNRAS load xcolor as their class does**, without `table`, so colortbl and
    array no longer load ahead of ltxgrid, whose tabulars now set without errors (alignment: row LTXUTILTAB); a later
    `[table]` still loads colortbl. Guard `a_quantumarticle_copy_with_ltxgrid_sets_its_tabular`.

  - **A begin hook may leave a group open for its end hook**: `\AtBeginEnvironment{thm}{\begin{samepage}}` with
    `\AtEndEnvironment{thm}{\end{samepage}}` (or a `\begingroup`/`\endgroup` pair) converts without errors; the
    environment's mode belongs to the environment's own group. The end hook's code after its `\egroup` is kept, and a
    hook may hold a text environment of its own (`\begin{center}` … `\end{center}`): it converts without errors and
    keeps its text, though that environment's own formatting is not applied yet. Guard `guard_rows::macro_state`.

  - **`\ShowHook` and expl3's `\iow_show:n` no longer err: pdfTeX's `\showstream` is defined, and `\show` and
    `\showtokens` write to the open stream it names.**
  - **A `\textfont`/`\scriptfont`/`\scriptscriptfont` value is expanded first, as TeX reads it:
    `\textfont9=\csname textfont\endcsname 1` no longer prints the "1"; a `\protected` macro naming a font gives the
    font there and to `\fontdimen`, `\hyphenchar`, `\skewchar` and `\fontname`.**
  - **A document that redefines `\showstream`, `\everyeof` or `\errhelp` no longer gets a Warning at each use, and a
    `\scantokens` under `\def\everyeof{…}` no longer aborts the conversion; the values set before the redefinition
    still apply, as in pdfTeX.**
  - **`\fontcharwd`, `\fontcharht`, `\fontchardp` and `\fontcharic` read their font as TeX does: `\textfont5` or an
    implicit space before the font no longer prints the character code, and the null font measures 0pt.**
  - **An undefined control sequence before a font identifier is reported and dropped, as in TeX, no longer typeset.**

  - **An environment's begin hooks read its own name**: `\AddToHook{env/X/begin}` and etoolbox's `\AtBeginEnvironment`
    see `\@currenvir` as `X`, and `\begin` sets `\@currenvline` (" on input line N"), as LaTeX does; `\inputlineno` in
    an `\AtBeginDocument` or environment hook, a `\footnote` or a `\caption` gives its line (it gave 0), also inside
    `\scantokens`, where it is the pseudo-file's own line. Guard `perfect_kernel_batchqa47ra`.

  - **`\parindent` is the class's size file's** (15pt, 17pt, 1.5em; 1em in two columns; the extsizes classes' 8pt to
    20pt sizes too; amsart's 12pt, amsproc's and amsbook's 18pt), zero in every paragraph box (p cells,
    tabularx/tabulary columns, minipage), and `\vsize` is `\textheight` after `\begin{document}`, as in LaTeX.
    KNOWN_PERL_ERRORS #1401.

  - **enumitem's `font` and `format` keys style the label as enumitem does**: a description's label stays bold with the
    key's font added, the later of the two keys wins, and a bare `\item` in an enumitem description list gets no
    invented number or empty label.

  - **pgfmath computes on scaled points, as pgf does**: every operand and result is rounded to sp and every function is
    pgf's own algorithm, so its values are pdflatex's in all but 8 of 4,000 sampled expressions (`int(100*sin(30))` is
    50, `500/3.3` 151.51501, `sqrt(2)` 1.41421) and an overflow is TeX's `\maxdimen` with its Error; a tikz anchor whose
    corners cancel no longer overflows. KNOWN_PERL_ERRORS #1391.

  - **A line of only blanks with no catcode-5 end-of-line character yields no token**, as in TeX: a tab-only line under
    `\endlinechar=-1` read as a space (a pgfplots table repeated its last point per such line), and under expl3's
    ignored `\endlinechar` a `\read` ran on into the next line. KNOWN_PERL_ERRORS #1387.

  - **`\meaning` of a kernel command LaTeX makes robust** (`\hat`, `\emph`, …) prints `macro:->\protect \hat  `, and
    etoolbox/xpatch hooks on it run as in LaTeX where they looped before; a later `\patchcmd` on it is refused as in
    LaTeX. Guards `perfect_kernel_batchmeaningprotect::*`.

  - **A `\\` in a longtable caption is a line break**, as longtable's caption box makes it: a starred caption holding
    one no longer ends the row in a `p{}` column, losing the table and the text after it.

  - **An inline listing is as wide as its code.** A measured `\lstinline` no longer counts each identifier's class name
    as text (about 76pt too wide each, enough to overflow an `\xymatrix` cell), and a `breaklines` display listing is
    not counted several lines too tall. Guard `package-bindings/lstinline_box_is_as_wide_as_its_code.tex`.

  - **A display listing runs listings' `\lst@Init`/`\lst@DeInit`, so a document's hook on either takes effect.**
    `lstlisting`, `\lstinputlisting` and `\lstnewenvironment` now run them as the inline listing does: text added to
    `\lst@DeInit` follows each listing, as in pdflatex. OXIDIZED_DESIGN_DIVERGENCES #1240.

  - **An `\lstinline` runs a document's copy of listings' `\lst@DeInit` cleanly**: the internals it calls are defined
    as the binding's model of listings makes them, and a display listing keeps its caption beside the new empty
    `\lst@MakeCaption`. Guards `guard_rows::package_bindings` (`listings_document_deinit_runs_the_listings_internals`).

  - **A link target inside a link no longer breaks the link.** A `\hypertarget` in a caption or section title, copied
    into the list of figures, the table of contents or a `\nameref`, or written inside a `\hyperlink`, a glossary link
    or an `\email`, is now a span, not a link inside a link, and keeps the id other links point
    to. A `\hypertarget` around a `\ref`, a citation, a glossary term or another target is now a point before its
    text, as in hyperref, and the text keeps its font and colour.

  - **An environment's end also ends a list opened by its command form inside it**
    (`\begin{claim}\enumerate\item a\end{claim}`), as in LaTeX: no error, the environment's end hooks print in the
    list's last item, and the text after the environment follows it. Guard `guard_rows::boxes_groups`.

  - **A raw class's address that opens the class's end-of-paper table stays the author's contact** (jaums): the class's
    code also runs on an empty line, so its e-mails and URLs print in its table and the end-of-paper errors are gone.
    Guards: `sectioning-frontmatter` guard rows.

  - **A list label or `\tag` acts once**: a counter step, `\thanks`, margin note, `\hypertarget` or error in an
    `\item[…]` or `\tag{…}` label, nested in a table or box too, no longer acts again in its cross-reference text; a
    reference form that errs where its label did not is a counted Warning.

  - **A footnote in a list item's label is made once.** The item's cross-reference text re-read the label, so a second,
    hidden footnote took the next number and the label, and `\footref` pointed at it (issue #1211). Its `\label` and
    `\index` act once too. Repro `cross-references/footnote_in_an_item_label_is_made_once.tex`.
    The same holds for a note in an amsmath `\tag{…}` or a `\bibitem[…]` label.
  - **`\footref` under hyperref is the kernel's footnote mark, not a bare `\ref`**: a superscript, as pdflatex
    prints it.

  - **A glossary reference links to its entry in the glossary or acronym list** (issue #1208): `\gls`, `\glspl`,
    `\Gls`, `\acrshort`, `\acrlong`, `\acrfull` and `\glslink` become links, also into another page of a split
    document, as in LaTeXML. Guards `perfect_kernel_batchissue1208::*`.

  - **`\DeclareUnicodeCharacter` follows `utf8.def` on every input route**: a control character declared under kotex or
    CJK works, `\UseRawInputEncoding` runs, and a code point below U+0080 whose character is not active errs, where it
    rewrote every `A` of `{0041}`. Repros in `unicode-catcodes/`.

  - **Under the IJCAI styles, `\cite` prints "[Author, Year]" and `\shortcite` "[Year]"**, as IJCAI's PDF does, not
    natbib's "Author (Year)"; a document's own `\citet` or `\citep` is kept. OXIDIZED_DESIGN_DIVERGENCES #1224; repros
    `package-bindings/ijcai_cite_shortcite_bracketed_forms`, `ijcai_document_citet_citep_over_ijcai_forms`.

  - **A scaled, resized, rotated or reflected box in an alignment cell keeps the cell whole.** An `&` that a macro reads
    again inside `\scalebox`, `\resizebox`, `\rotatebox`, `\reflectbox` or scalerel's `\scaleobj`/`\scaleto`/`\scalerel`
    no longer ends the cell around the box, as in pdflatex, so the box's matrices and the cell's other content are kept.

  - **fontenc defines the NFSS font name of the codes in force (fontenc.sty:116).** After `\usepackage[T1]{fontenc}`,
    a preamble `\fontname\csname\f@encoding/…` no longer errs and `\font@name` names the new encoding's font. Guard
    rows `unicode-catcodes/fontenc_picks_up_the_nfss_font*.tex`, `fontenc_pending_family_*.tex`, `fontenc_stale_*.tex`.

  - **`\footref` prints its footnote's mark as a superscript**, as LaTeX does: the kernel's `\@makefnmark`
    (latex.ltx) now stands, as in Perl, where a stub printed the bare reference; marks printed through it (nccfoots'
    `\Footnotemark`) are superscripts too (issue #1211). Guard row `footref_prints_the_kernel_superscript_mark`.

  - **A float's width registers are its package's**: a wrapfigure keeps the page's `\columnwidth` (its panels their
    share of its line), a sideways float's `\textwidth`/`\columnwidth`/`\linewidth` are `\textheight` (its graphics as
    wide as pdflatex draws them), a floatflt float's `\hsize` is its width. Guards `perfect_kernel_batchfltw`.

  - **A note's pop-up is readable in dark mode**: footnote, author-note and title-note pop-ups take the dark page's
    colours; before, their white box held the page's white text and looked empty (issue 1207).

  - **A Fatal raised in a conditional ends the run**, as in Perl; a loop used to print it millions of times. Each
    Fatal line prints once per conversion, and a conditional or expansion left by an error takes its `\if` frame and
    current token with it (Perl's `local`). Guards: the `parameter-conditional` rows and two core unit tests.

  - **FontAwesome icons render out of the box.** The HTML links Font Awesome's stylesheet, icons get the web font's solid, regular or brand class, and the Unicode stand-in is drawn by LaTeXML.css only where that stylesheet does not load: one glyph either way, also in `\emph`, `\href` and math (a `\boxed` icon keeps its frame), and a `\phantom` icon stays blank; other formats keep the stand-in as text and link no Font Awesome stylesheet (OD #1249).
  - **`--nodefaultresources` keeps a remote stylesheet a binding requires and drops a document's own remote resources**; EPUB output links none. `RequireResource!` takes Perl's `type`, `media` and `content` options, and reports any other as Perl does.

  - **fontawesome5's icons read a star and a style as the package does.** `\faFile*` prints the `-alt` icon (no
    literal `*`, the space after it kept), `\faStyle{regular}` sets the style for the icons after it in its group,
    `\faStar[]` prints the regular outline and `\faFile*[a[b]c]` reads its nested style, as pdflatex; an icon the
    package does not have (`\faStar*`) is its "icon not found" Error. OD #1244.
  - **A fontawesome5 icon is as wide as its glyph.** Its box is measured from the icon's slot in the font's TFM at the
    current size (`\faIcon*[regular]{file}` 7.5pt, `\faStar` 11.25pt, as pdflatex), not from its name, so a
    `\resizebox`ed table holding icons is scaled from their true widths. A `\par` or an unmatched `}` inside an icon's
    `[style]` ends the command with TeX's Error instead of reading on to a later `]`. OD #1244.

  - **An amsmath `{equation}` whose `$$ … $$` intertext holds a `\[ … \]`, `{equation*}` or `{displaymath}` prints no
    number after it**, as pdflatex (amsmath.sty:2819, :2943); plain text, or one of those displays nested in the
    equation's own math, keeps it. OD #1226; repro `package-bindings/amsmath_intertext_display_clears_equation_number`.

  - **empheq's `left=` before a `\multicolumn` or a rule**: an `{empheq}` (or an overloaded AMS environment) whose first
    row opens with `\multicolumn`, `\hline` or `\noalign` no longer errs; `left` opens the first cell after a leading
    rule, or the spanned cell's content. Guard row `package-bindings/empheq_left_before_multicolumn.tex`.

  - **empheq's `left=` and `right=` are each digested on their own, outside the alignment**: a tab a macro supplies is
    one Error, not a cell end; a matrix keeps its tabs; `\\` breaks a line and ends no row; a `\bf` in `left` no longer
    sets the display bold, in the `{equation}` form too. TeX sets `left`, the display and `right` as one formula, so a
    `\left` in `left` and its `\right` in `right` stay unpaired here: one "Extra \right." Error, as before. Guard rows
    `package-bindings/empheq_left_*` (`macro_tab_before_multicolumn`, `inner_alignment_before_multicolumn`,
    `box_first_row`), `empheq_right_box`, `empheq_equation_left_box`, `empheq_left_right_fence_pair_red`; guard
    `perfect_kernel_batchempheqlefttab::empheq_box_error_is_located_in_the_file`.
  - **A message raised while a footnote, a heading, an `\AtBeginDocument` hook or `\scantokens` is digested names its
    line in the file, as Perl does**, where it said `at Anonymous String.`; so does one raised in a `.rhai` binding's
    constructor argument. A box's source-map locator is unchanged. Guard
    `perfect_kernel_batchempheqlefttab::a_digested_argument_error_names_its_file_line`.

  - **A float cut short by a fatal error ends as it would have.** It keeps its centring, a sideways table is still
    turned, the label after a cut caption still names the float, and a subfig sub-float keeps its caption, number and
    label. Guards `fatal_salvages_partial_document::a_digestion_fatal_closes_each_unfinished_construct`.

  - **A cleveref type name (`\crefname`) raises its errors only where a reference prints it**, as pdflatex does, not
    at every labelled object or minipage panel; hyperref's `\autoref` name in a panel, once lost, now errs there too.
    Repros `cross-references/cleveref_type_name_errors_wait_for_a_reference` and its siblings.

  - **cleveref's counter prefix is computed natively (perf).** `\cref@constructprefix`, which every `\refstepcounter`
    runs under cleveref, answers without its TeX loop where cleveref's macros are 0.21.4's own (a paper's edited copy runs its macros) (OD #1243): 8 % fewer instructions on a
    cleveref paper, 42 % on 2,000 nested counter steps, output identical. Guard `perfect_kernel_batchcrefprefix`.

  - **A `\cref` list over targets of different types names each type**, as cleveref does ("fig. 1 and table 1", not
    "figs. 1 and 1"), and raises a later type's held name errors. Repro
    `cross-references/cleveref_mixed_type_list_groups_by_type`.

  - **An author list cut at its `\and`s keeps each name's formulas whole.** A name ending or opening on a formula's
    superscript or on math (`Bob Baker$^{2}$`, `\(^{2}\)`, `$^{1}$Ann Able`, `Ann \(\mathcal{A}\)`) no longer ends
    inside math, which gave an Error per name.
    Guards: the `creator_cut_*` rows in `sectioning-frontmatter`.

  - **A title page beside a printed title no longer hides it**: a `{titlepage}` that does not print the title and
    every author, beside `\maketitle`, leaves the title, authors and date shown.

  - **A collcell cell ends at the end of its table, as collcell ends it**: a collected last cell with no `\\` no longer
    takes in the rest of the document, a `\\` inside a nested `array` or `minipage` no longer ends the cell, and a
    `tabular` nested in a collected `tabular` cell stays in the cell, where TeX stops.

  - **A C1 byte under `[utf8]` that the document makes its own** (`\catcode` then `\def` or `\newcommand`, as legacy
    Mac Roman sources do) stays the active character utf8.def makes it, so the document's definition prints instead of
    an error and a control character. `\newcommand` defines any active character, as LaTeX does; `\renewcommand` and
    `\providecommand` ask about its control symbol, as LaTeX does.

  - **A biblatex document keeps its own `\true`, `\false`, `\missing` and `\keyalias`.** biblatex's `.bbl` commands
    exist only while the `.bbl` is read, and under `natbib=true` `\defcitealias`, `\citetalias` and `\citepalias` print
    the alias. A bibliography entry's fields and the list's title use the document's own macros (a `\name` or `\cnt` of
    the document no longer loses words). Several keys of a `\cite`, `\parencite` or `\autocite` are separated by the
    `\multicitedelim` in force, the style's (alphabetic `[Ada01; Bro02]`, numeric `[1, 2]`) or the document's own
    (`\renewcommand*`, `\def`, `\DeclareDelimFormat`); a `\textcite`'s or `\citet`'s by a comma, as biblatex's
    `\textcitedelim` (the final "and" before the last key is not given yet). Guards
    `index-bib/biblatex_document_true_false_in_math.tex`, `biblatex_natbib_citealias.tex`,
    `biblatex_bbl_fields_use_document_macros.tex`, `biblatex_multicitedelim_alphabetic.tex`,
    `biblatex_multicitedelim_document.tex`, `biblatex_multicitedelim_declaredelimformat.tex`,
    `biblatex_textcitedelim_alphabetic.tex`, `biblatex_textcites_authoryear.tex`.

  - **An author name ending in an accent written with `\a` (`Ba\a`{u}`, `Berg\a'e`) keeps its accented letter**, as
    LaTeX's `\a'` is `\'`, written once with a footnote mark after it; it no longer raises three Errors. Guard rows
    `emit_tabacckludge_accent_keeps_its_operand`, `emit_tabacckludge_accent_before_a_mark_written_once`.

  - **arabtex keeps Unicode Arabic text, in reading order.** Under `\setcode{utf8}`, `\RL`, `\R`, `\<…>` and the
    `arabtext` environments print their characters in logical order inside the paragraph, without the errors LAE's
    font encoding caused or the reversed letters. Guards: `guard_rows::package_bindings` (`arabtex_utf8_*`).

  - **amsrefs' `\bib` entries print in the order they are written**, numbered as the PDF numbers them, instead of
    sorted by author; a `.bib` is still sorted as its style says.

  - **A `{trivlist}` keeps a document's own `\item`**, which was replaced by the list's item so its arguments printed as
    text; it now runs, and a copied `\olditem` or a call of `\@item` makes the list's items with their labels. Guards
    `perfect_kernel_batch61::{trivlist_keeps_a_documents_own_item, trivlist_kept_item_calls_at_item}`.

  - **`\o`, `\OE`, `\ss` and the other text symbols test as one character in `\if`.** stringstrings' `\substring`
    kept its letters and `\getaword` no longer stopped the conversion; `$\o$` warns as LaTeX does.
    OXIDIZED_DESIGN_DIVERGENCES #1211; repro `unicode-catcodes/text_symbol_is_one_token_while_typesetting`.

  - **A document that wraps a `\document` already captured once** (standalone.cls's or xcomment's capture, wrapped
    again) no longer loops to a `PushbackLimit` Fatal: `\document` is a macro, as in LaTeX, so the capture holds the
    constructor, and the wrapper's text and the body are kept as pdflatex prints them.

  - **changes' `\setremarkmarkup`, removed in changes v4, reads its argument and prints nothing.** A paper written
    for changes v3 no longer stops on it or leaks its template. Repro
    `package-bindings/changes_setremarkmarkup_reads_its_argument`.

  - **A math construct cut short by a Fatal after a `\text` in its formula keeps every argument** (`\sqrt[3]`'s index,
    `\frac`'s numerator), as a formula of its own in a paragraph, `gather` row or `align`/`eqnarray` cell; it kept only
    its last argument, as text. Guards: `rhai-bindings/digest_fatal_in_a_*` rows, `fatal_salvages_partial_document`.

  - **A macro argument that meets a closing `}` is TeX's error**, a `\par`-delimited one ends at TeX's inserted `\par`,
    and boxes, headings and captions keep their text. Guard rows `argument_meets_an_extra_brace`,
    `par_delimited_argument_meets_an_extra_brace`, `box_argument_ends_before_a_token`.

  - **Under `\nofiles` a `\bibitem` label is no longer expanded for the `.aux`**, as LaTeX writes none: an uncited
    `\bibitem[Ding {\etal}(2002)]` with `\etal` undefined gave an Error pdflatex does not. Guard row
    `index-bib/nofiles_bibitem_label_not_written_astro-ph0207376.tex`.

  - **titletoc's partial tables of contents print** (ar5iv issue 429): `\printcontents` and `\printlist` list the
    entries of their `\startcontents`/`\startlist` instance, where they printed nothing. Guard rows in
    `package-bindings/titletoc_printcontents_*.tex` and `titletoc_printlist_lists_its_floats.tex`.

  - **A title page that stands for the title shows the title's notes.** The HTML hid them with the title, so a
    collaboration's `\thanks` (cernphprep's `\Collaboration`) was lost; they now close the cover, once. Guard
    `perfect_kernel_batch74b::titlepage_standing_for_the_title_prints_its_pubnotes`.

  - **picins has a binding**: `\parpic` is a figure floated to its side, holding its `\piccaption`, as wide as a width
    it is given. Before, both were undefined: the picture sat inline, its options left as text, its caption a loose
    line. Papers that ship their own picins.sty get the binding too, as Perl's loader prefers a binding.

  - **With no TeX tree, a conversion is Warning-free.** `\begin{document}` skips the expl3 backend load when its
    `l3backend-<driver>.def` cannot be found (an Info says so), not warning `missing_file:l3backend-pdftex`; with a
    tree the output is unchanged. `tools/artifact_check.sh notex` fails on a hello or expl3 Warning.

  - **nicematrix's `\Block`, `\RowStyle`, `\Hline` and `\Cdots` family read nested and repeated `[…]` options**, and
    `{NiceMatrixBlock}` its options after a space, as nicematrix does: `\Block[fill=[RGB]{243,240,255}]{2-2}{A}`
    printed "]2-2" in the matrix. Guard `package-bindings/nicematrix_options_nest_brackets`.

  - **mathpartir's `\inferrule*[right=R]` names its rule R: its options are read as keys.** `left`/`Left`/`LEFT` name
    it before, `right`/`Right`/`RIGHT` after, `lab`/`Lab` label it; layout keys and blank values print nothing.
    Packages may call mathpartir's own `\mpr@inferrule`. Guard `package-bindings/mathpartir_starred_keyval_label_red`.

  - **An author's own framed.sty environment, built on `\MakeFramed`, is a block of its own**; its text no longer runs
    into the paragraph around it (ar5iv issue 269). The block is classed `ltx_MakeFramed`; the author's frame or
    shading is not drawn.

  - **A list of figures or tables keeps each caption's citations, math and markup**, with the number's space, as Perl
    does: an entry read "1Cap ( , ) end." for `\caption{Cap \citep{a,b} end.}`. Guard
    `doc_changes_index::list_entries_keep_caption_citations_and_math`.

  - **A second `\input amsppt.sty` stops at amsppt's own reload guard**, so the document's definitions made since are
    kept, as in TeX; files without such a guard are still read again. OXIDIZED_DESIGN_DIVERGENCES #1208; guard rows
    `package-bindings/input_of_a_loaded_binding_keeps_the_documents_definitions.tex`.

  - **A document's own `\citename` under the ijcai style stands**, as with pdflatex: the binding borrows natbib, which
    no IJCAI style loads, so its `\citename` no longer swallows the paragraph (ar5iv issue 249). Repros
    `package-bindings/ijcai_*.tex`.

  - **A later `\icmltitle` is a heading where it stands.** An ICML paper's `\icmltitle{Appendix}` was lost or replaced
    the paper's title; the first `\icmltitle` stays the title and each later one is an unnumbered heading, as the ICML
    styles print it. Guard rows `package-bindings/icml_later_title_is_an_unnumbered_heading.tex`.

  - **A FontAwesome icon shows its Unicode twin and is announced as an image named after it.** `\faCheck` prints
    ✓, `\faAngry` 😠 and `\faStar[regular]` ☆; an icon with no twin is named in one Warning. OXIDIZED_DESIGN_DIVERGENCES
    #1217; repros `package-bindings/fontawesome5_icons_carry_their_glyph`, `fontawesome_icons_carry_their_glyph`.

  - **Under amsmath, `$$ \[ … \] $$` inside an `{equation}` converts without errors.** The bracketed display is an
    unnumbered `{equation*}` between the two `$$`; the emptied outer equation still shows its number, which pdflatex
    leaves out. OXIDIZED_DESIGN_DIVERGENCES #1091; repro `package-bindings/amsmath_dollar_dollar_brackets_in_equation`.

  - **A style's own end of a table or figure runs.** A raw style whose `\endtable` prints its table notes before
    `\end@float` (newpasp, the ASP and AAS v4 styles) lost them silently; they now print in their table. Guard rows
    `captions-floats/redefined_endtable_runs_at_end_of_table_red.tex`.

  - **A display does not run a document's own `\par`.** A display opened in a paragraph ran a redefined `\par`, so a
    `\par` that closes a group closed the display's (2 Errors at amsmath's `\]`); it now ends the paragraph as TeX
    does. Guard rows `package-bindings/amsmath_display_under_a_redefined_par.tex`.

  - **A citation with no key keeps its notes** (`\citep[Courtesy:][NASA]{}`), and `\citetext{priv. comm.}` prints;
    both vanished from HTML. A bare `\citep{}` still prints nothing. Guard
    `bibref_show::key_less_citations_keep_their_notes`.

  - **A document may define `\width`, `\height`, `\depth` and `\totalheight`**, which were refused and printed "0pt";
    `\resizebox{2\width}{!}{…}` measures its box and `\resizebox*` its total height, as graphics.sty does
    (OXIDIZED_DESIGN_DIVERGENCES #1215; rows `boxes-groups/box_size_names_*`, `resizebox_*`).

  - **A blkarray `block` keeps its delimiters.** `(` `)` `[` `]` `\{` `\}` and `\Left`/`\Right` with their labels
    were dropped; each is now a stretchy fence in a column of its own, its cell spanning the block's rows, as
    `\bordermatrix` draws its parentheses. A `block*` ignores its delimiters with a warning each, a `.` delimiter
    draws no fence beside its label, and a `block` nested in a fenced one brackets each part apart, as blkarray does.
    A fence alone in a cell no longer leaves its formula unparsed, `\bordermatrix`'s included.

  - **txfonts, pxfonts, newtxmath and newpxmath define `\medcirc` and `\medbullet`**, binary operators (U+26AA,
    U+26AB, in text presentation).
  - **biblatex defines `\Citet`, `\Citep`, `\Citealt`, `\Citealp`, `\citefullauthor`, `\Citefullauthor` and
    `\citetext`** where the document has not.
  - **datetime defines fmtcount's `\ordinal`**: `\ordinal{DAY}` prints "16th".

  - **llncs's theorem starts `\@Thm` and `\@spthm` are defined**: a paper's own environment over them (a restated
    lemma) keeps its head, as pdflatex prints it. Repro `class-bindings/llncs_thm_restated_by_the_paper`;
    KNOWN_PERL_ERRORS #1383.

  - **An amsrefs `\begin{biblist}*{labels={numeric}}` keeps its bibliography**: the key list after the star was a
    bibliography item of its own, which hid every `\bib` entry from the HTML. Repro
    `index-bib/amsrefs_biblist_star_setup_keys`; KNOWN_PERL_ERRORS #1382.

  - **amsppt's size hooks, footnote count, fixed fonts and head internals are defined.** `\addto\tenpoint{…}`,
    `\the\footmarkcount@`, `\adjustfootnotemark`, `\eightrm`, `\penaltyandskip@` and `\subheadfont@` work as in
    amsppt.sty. Guard rows in `amstex/amsppt_size_hooks_and_footnote_count.tex` and its head-internals sibling.

  - **A theapa document keeps its own `\citename`.** The theapa binding loads natbib internally, which also defined
    natbib's bibliography-label macros (`\citename`, `\citeauthoryear`, `\astroncite`), which theapa.sty does not
    define; a document's own `\newcommand{\citename}` was then ignored and each use read on past its paragraph. The
    binding now leaves those names undefined, unless the document loaded natbib first; natbib's `\bibitem` still
    reads them in the bibliography. Guard `perfect_kernel_batchr423fix::theapa_leaves_citename_to_the_document`.

  - **hyperref loads under a document's active `<` or `>`.** The hyperref binding's own TeX code was read with the
    document's catcodes, so a document that made `<`, `>` or `-` active before `\usepackage{hyperref}` broke the
    binding's control-sequence names, with errors at the load and the rest of the document lost. The binding now reads
    its code that spells those characters under hyperref's own catcodes (`\Hy@SetCatcodes`) and gives the document its
    catcodes back. Guard
    `perfect_kernel_batchr423fix::hyperref_code_reads_under_its_own_catcodes`.

  - **A collcell column keeps its `\multicolumn` cells.** In a `\multicolumn` cell over a column built with collcell
    (`>{\collectcell\cmd}…<{\endcollectcell}`), an internal end-of-cell marker stood between the cell's text and the
    column's `<{…}` part, so `\collectcell` passed it to the user's command, which then failed on it. The marker now
    follows the `<{…}` part, where array.sty's and latex.ltx's cell group ends. Guard
    `perfect_kernel_batchr423fix::collcell_multicolumn_collects_to_endcollectcell`.

  - **AmS-TeX's `\comment` ends at the first `\endcomment`.** A comment ended only at a line that was exactly
    `\endcomment`, so `\endcomment %` was skipped and the text up to the next such line was lost without a word, as in
    Perl LaTeXML. It now ends at the first line containing `\endcomment`, the rest of `\comment`'s own line included,
    as amstex.tex reads it. Recorded in OXIDIZED_DESIGN_DIVERGENCES #1203 and KNOWN_PERL_ERRORS #1372. Guard
    `perfect_kernel_batchr423fix::amstex_comment_ends_at_first_endcomment_in_a_line`.

  - **A paper's own longtable.sty keeps its own `longtable` environment, and longtable's "not in 1-column mode" check is
    an Error, as longtable.sty raises it.** Only a copy the paper ships counts, never TeX Live's own file. Guards
    `perfect_kernel_batchltcheckfree::*`, `perfect_kernel_batchlterrsev::*`.

  - **listings follows TeX on `language=`, invisible comments and the delete keys.** A new `language=` (`language={}`
    too) drops every delimiter but an escape; an invisible comment prints only its escapes, no line breaks; a delete
    key with a delimiter deletes only that whole entry, and `deletedelim`, `delim=` and `tag=` are read.

  - **A lone `\vdots` keeps its place in a matrix or an alignment (issue 1146).** `\vdots` had no size, so a cell
    holding only `\vdots` counted as empty: a matrix cell (`pmatrix`, `bmatrix`, `smallmatrix`, `cases`, `\substack`)
    came out blank, a `gather`, `align`, `eqnarray` or `aligned` row holding only `\vdots` was dropped with its
    equation number, and a `\vdots` column of a `@{}`-spaced `array` or `tabular` disappeared, all without a warning.
    `\vdots` now has the size of its ⋮ character, as in Perl LaTeXML, and a text `\vdots`, a vertical box in TeX, no
    longer runs `\everypar` before it; the kernel's text `\dots` (without amsmath) now runs `\everypar` when it starts
    a paragraph, as in pdfLaTeX.
    Guards `perfect_kernel_batchissue1146::{vdots_alone_in_a_cell_keeps_its_size, vdots_runs_no_everypar}`.

  - **AMS-TeX macro files that read amsppt's internals no longer loop.** The bindings define the amstex.tex and
    amsppt.sty utilities such files test (`\eat@`, `\true@`, `\notempty`, the environment stack, `\itembox@`), and
    `\tenpoint`/`\eightpoint` make their font switches through `\textonlyfont@`, as amsppt.sty does.

  - **A `\write` to a closed stream reaches the log; `localrawstyles` holds after a raw package load.** `\closeout`
    left a value that the next `\write` to the same stream took for a file name, so
    `\immediate\closeout\x \immediate\write\x{…}` wrote its text to an in-memory file named `false` instead of the
    terminal and the log, as TeX does. `\closeout` and `\closein` now clear the stream, as Perl LaTeXML's do, and
    `\write` writes to a file only for an open stream. Under latexml.sty's `localrawstyles`, the first local package
    read raw switched raw loading on for TeX Live packages too, so a later package without a binding was read from the
    TeX tree; the raw load now puts the setting back as it found it, and such a package is skipped with a
    `missing_file` warning before and after. Recorded in OXIDIZED_DESIGN_DIVERGENCES #449. Guards
    `perfect_kernel_batchwrclinc::{write_to_a_closed_stream_goes_to_the_log,
    write_to_a_stale_false_stream_goes_to_the_log, localrawstyles_refuses_a_tex_live_package_after_a_raw_load}`.

  - **The rustdoc site deploys through GitHub Pages' artifact flow, and the `gh-pages` branch that carried its history
    is retired (issue 1124).** Each deploy committed the rendered docs to a `gh-pages` branch and never deleted old
    files, so the branch held every past version of the site, including rustdoc's hash-named search-index shards and the
    docs of crates since renamed, and it made up most of a clone's size. `rustdoc.yml` now uploads `target/doc` as a
    Pages artifact and deploys it, so the site serves exactly the current docs, and its root page leads to the `latexml`
    crate's docs.

  - **`multicols` sets its column count.** Inside a `multicols` environment, `\col@number` now holds the
    environment's column count, as multicol does: a count below 2 is raised to 2 with multicol's Warning, one above 20
    capped at 20 with its Error, and the count is restored at `\end{multicols}`. Code that reads it sees the columns,
    so a longtable inside `multicols` now logs longtable's "not in 1-column mode" message, as it does in a two-column
    document. OXIDIZED_DESIGN_DIVERGENCES #1197; guards `perfect_kernel_batchlterrsev::*`.

  - **A&A long tables are set in one column; AASTeX 5.x `preprint2` is two-column.** aa.cls's `\longtab`, `\longtabL`,
    `\onllongtab`, `\onllongtabL` and the `{longtab}` environment set their table between `\onecolumn` and `\twocolumn`,
    as every version of the class does, and the aa binding is two-column unless `onecolumn` or `referee` is given, as
    the class is: inside a wrapped table `\if@twocolumn` is false and longtable logs no "not in 1-column mode" message,
    while a document's own `\if@twocolumn` branches take pdflatex's side. The tables keep their numbers. Those the class
    sets later (v8.1's `{longtab}` after the references, v9's `\longtab` at the end) put back the columns they found, so
    a `onecolumn` or `referee` document stays one-column after them; with a paper's aa.cls of v9 or later,
    `\longtab{N}{…}` is read as v9.1 reads it. AASTeX 5.x's `preprint2` (and `aas2pp4`) sets `\if@twocolumn`, and its
    `\appendix` is one-column, so a longtable in its two-column body logs longtable's message, as pdflatex errs there.
    OXIDIZED_DESIGN_DIVERGENCES #1197; guards `perfect_kernel_batchlterraa::*`.

  - **Brackets in a math cell or a scaled formula that does not parse keep their text size** (fixes issue 1101). When a
    cell of an alignment (`gathered`, `aligned`, `split`, `array`, `cases`) or a formula in a box such as `\scalebox`
    could not be parsed, its `\left[`…`\right]` brackets stood in the same MathML row as the cell's tallest item, and
    browsers stretched them to that height; a subscript in it was drawn on an empty base. Such a cell or formula now
    gets the fallback layout LaTeXML gives a formula that does not parse: each bracketed run is its own row, each loose
    script sits on its base, and a box such as `\scalebox` around it is kept. Guards:
    `perfect_kernel_batchkludge1101::{failed_alignment_cell_is_kludged, failed_cell_and_wrap_fence_their_brackets,
    failed_wrap_in_a_parsed_formula_is_kludged, kludge_keeps_an_authors_wrap,
    kludge_puts_both_floating_scripts_before_their_base}`.

  - **cmll's linear-logic symbols are their glyphs (issue 1136).** cmll.sty sets its symbols in `U/cmllr` (`U/cmllss`,
    `U/eull` under its `ss` and `euler` options), a font with no map, so every one printed U+FFFD (Perl: undefined).
    They now decode through the font's own glyphs: ⅋ (`\invamp`, `\parr`, and large for `\biginvamp`), ↓ ↑ ↕ (the
    shifts), ⁐ ⌢ ≍ ⌣ (the coherence relations), a large & (`\bigwith`), ⧟, ⫫ (`\Bot`, `\Perp`) and ⟜. `\simbot`,
    `\simperp` and the negated multimaps have no Unicode character and stay U+FFFD, under one Warning that names the
    slot. Guard `perfect_kernel_batchissue1136::cmll_symbols_are_their_glyphs`.

  - **An undefined macro in math keeps its `ltx_ERROR` class (issue 1132).** In MathML an undefined control sequence
    was a plain `<mtext class="undefined">`, so the stylesheets' `ltx_ERROR` rule, which marks it in text, never
    reached it. It is now Perl's `<merror class="ltx_ERROR undefined"><mtext>\xyz</mtext></merror>` (merror is in
    MathML Core), without the class doubled as Perl's HTML has it; content MathML's `<ci>` holds the same `merror`, as
    Perl's. Guard `perfect_kernel_batchissue1132::undefined_macro_in_math_is_an_merror`; KNOWN_PERL_ERRORS #1369.

  - **A table colour in a nested tabular colours its own cell or row (issue 1131).** `\cellcolor`, `\columncolor` and
    `\rowcolor` in a tabular inside a tabular coloured the outer cell or row holding it (upstream LaTeXML issue 2797);
    they now colour the nearest one, as pdflatex does, and in a math array its cell. A `\rowcolors` in force outside a
    cell, a `\multicolumn` cell included, no longer colours the rows of a tabular nested in it, as in pdflatex, while
    one issued in that cell does; a `\rowcolor` now reaches the text of a `\multicolumn` cell as of any other cell.
    KNOWN_PERL_ERRORS #1368. Guards `perfect_kernel_batchissue1131::{nested_tabular_colours_its_own_cell_and_row,
    rowcolors_cycle_stops_at_a_cell, rowcolors_cycle_stops_at_a_multicolumn_cell}`.

  - **Several images or tables in a `center` are set on one line.** The boxes and text between two line ends of a
    `{center}`, `{flushleft}` or `{flushright}` are one aligned, unindented paragraph, as LaTeX sets them; a nested one
    keeps its lines and alignment; a lone flush image or table sits at its margin. OXIDIZED_DESIGN_DIVERGENCES #1200.

  - **A listing's strings and comments are read as listings reads them (issue #1133).** In Ada, Matlab, Octave,
    Scilab and Comsol a quote after a letter, a digit or one of `)`, `]`, `.`, `}` is code, as the `[m]` string type
    reads it: Ada's `Time'Min` and Matlab's transpose `A'` no longer open a string that colours the rest of the
    listing. A string or comment the listing ends inside no longer gets a closing delimiter the source lacks. `[bd]`
    and `[db]` strings keep `\"` and `""` inside; `[f]` comments (Fortran 77) open only in their column. A
    language built on another (C++ on C, Fortran 95 on Fortran 77) selects its base first and keeps its own keywords
    and comments, a new `language=` drops the previous language's strings and comments, and `deletestring`,
    `deletecomment`, `string=` and `comment=` delete as listings does: strings and comments only, never a styled
    `moredelim`. An escape character that also opens a string or a comment escapes wherever listings lets it.
    Guards: `perfect_kernel_batchissue1133`.

  - **A float that a Fatal error left unfinished keeps its number, its list entry and its label.** When a Fatal stops
    digestion inside a figure or table after its caption, the kept float now has its number (its `<tags>`), its id,
    its List of Figures or Tables entry, and the `\label` after the caption; before, the float had none of them and the
    label named the whole document, so a `\ref` to it pointed nowhere. Any float environment a binding defines with
    `\end` hooks (wrapfig, rotating, sidecap, subcaption, the float package) gets them the same way, and a sub-float
    closes before the float holding it, each in its own group. A captioned minipage or `\parbox` the error left
    unfinished inside such a float keeps its own caption's number and label, and the float keeps its own. Guard:
    `fatal_salvages_partial_document::a_digestion_fatal_closes_each_unfinished_construct`.

  - **Content wider than its figure or table stays in scroll reach (issue 1135).** The class stylesheets centre a
    float's content with a column flexbox, and content wider than the float, such as a long tabular in a figure
    without `\centering`, an equation or a `verbatim` block, was centred too: its left part spilled off the left
    edge of the page, where no scrollbar reaches. The rule now reads `align-items: safe center`, so such content
    starts at the float's left edge and extends to the right, where the page scrolls to it, as TeX sets an overfull
    box; content that fits stays centred, and a browser without `safe` keeps the plain `center`.
    OXIDIZED_DESIGN_DIVERGENCES #1199; guards `browser_render_float_overflow::wide_float_child_stays_in_scroll_reach`
    and `witnessed_css_delta::float_safe_center_delta_stays_present`.

  - **A shipped file that loads the very package or class it declares is read as that file's extension.** A paper's
    `.sty` that declares itself a bound package (`\ProvidesPackage{longtable}`) and loads it (`\RequirePackage`,
    `\RequirePackageWithOptions` or `\usepackage` of that name), or a `.cls` that declares a bound class and loads it
    (`\LoadClass`, `\LoadClassWithOptions`), is now read raw under its own name, as TeX reads it: its load loads the
    binding, and its later definitions stand for the document. It was read as the binding's stand-in copy, whose
    redefinitions of the binding's commands held only inside its own code. A&A's `aalongtable.sty` now sets its long
    tables in one column from the first one on, with a page break, and no longer logs longtable's "not in 1-column
    mode" check; a wrapper that defers `\RequirePackageWithOptions` of the package it declares to `\AtEndOfPackage`
    now loads that package, where its commands were undefined. A load in a message's text (after `\protect`,
    `\string`, `\token_to_str:N` or `\cs_to_str:N`) or after the file's own `\endinput` does not count; a load after a
    load guard's `\endinput` inside a conditional, a load written over several lines, and one an `\edef` makes with
    `\noexpand` do. A `.cls` that `\RequirePackage`s the name it declares loads a package, so it stays a copy.
    longtable's "not in 1-column mode" check stayed an Info here: a paper's own longtable copy without the check,
    declared longtable under another name, still got the binding's check, where an Error would be false (see the next
    entry on a paper's own longtable).
    (OXIDIZED_DESIGN_DIVERGENCES #731 rules 0 and 12, #1118, #1197; guards `perfect_kernel_batchaalongext::*`.)

  - **An A&A v9 `\longtab{…}` or `\longtab[…]{…}` keeps its body's declarations to itself.** A `\footnotesize`, a
    `\def` or a flag set in the table's body no longer holds for the rest of the document, as aa.cls sets the body at
    the document's end; the paragraphs after the table keep the document's size. (OXIDIZED_DESIGN_DIVERGENCES #1197;
    guard `perfect_kernel_batchaalongext::aa_v9_longtab_body_is_grouped`.)

  - **A teaser set in a centred group of an older vgtc class joins the title page without an error.** The 2006 vgtc
    class prints its teaser inside the `{center}` group of its title, after the affiliation, so the teaser's figure
    stands in a logical block beside the affiliation and the graphics. Moving that block into the title page made it a
    plain block, which cannot hold a figure, and each figure in it (the teaser's, and each of its sub-figures) gave an
    `Error:malformed`. The block now keeps its kind there, as the title page allows, with its figures, graphics and
    caption, after the authors and before the abstract. Guard:
    `perfect_kernel_batchtitlefig::an_in_place_figure_in_the_title_block_joins_the_continued_title_page`.

  - **A theapa citation stored by `\protected@edef` stays whole and reads its punctuation where it is used.** theapa
    declares every citation form robust, and the binding now protects them. A `\citeA[see \cite{a,b}]{c}` stored this
    way gave three errors and raw text; it now prints the citation whole, "Smith et al. (2003, see (Smith et al., 2001;
    Roe, 1999))" when the works were cited before (at a first citation pdflatex prints the full authors, OD #1182). A
    stored citation now uses the separator set by `\citepunct` where it is printed, not where it was
    stored. Guard: `perfect_kernel_batchtheapa::theapa_nested_citations_keep_their_separators`.

  - **A document's own definition made before its class declaration goes through; the binding is back at the class
    (DG ruling D-49).** Under the arXiv preload the LaTeX format is loaded before the first line, as pdflatex has it,
    so a locked kernel command (`\LaTeX`, `\TeX`, `\section`, `\title`, …) refused a definition the document made
    before `\documentclass`. A header that defines and runs its own `\LaTeX` there
    (`\def\LaTeX{\let\Begin\begin\let\End\end\let\salta\relax}\LaTeX`) left `\salta`, `\Begin` and `\End` undefined,
    and those papers ended at too many errors. Before the class declaration a lock now yields to the document's own
    definition; the binding it displaces is kept aside and put back at `\documentclass` or `\documentstyle` (at
    `\begin{document}` when there is none), with one `Info:lock` line per name. A value such as
    `\def\title{On Widgets}` keeps standing past the class, as before, also after `\let\title\undefined`; a definition
    local to a group ends with its group, and a document's `\let` before the class stands. A preamble definition after
    the class, and a definition a package file makes, stay refused as before. Recorded as
    OXIDIZED_DESIGN_DIVERGENCES #1195.

  - **A confined conversion reads a figure in its source whatever characters its name holds.** An archive input or a
    `--paranoid-input` run refused a figure inside the source whose name holds `>`, `;`, `$`, `|`, `<` or `` ` ``
    (`Error:refused_file`, the image lost); such a name is now judged by where it lies, as every other name is. Only a
    name with a NUL, CR or LF is refused for its spelling, and the engine never asks kpathsea for a name led by `-`.
    The image converters take a relative source name led by `./`, so a file named `-o.pdf` or `|x.pdf` is read as a
    file, not as an option or an ImageMagick pipe, and an image whose name begins with a `:`-holding segment
    (`png:c.pdf`) is linked as `./png:c.svg`, which no browser reads as a URL scheme. Guards
    `perfect_kernel_batchparanoidin::batchparanoidin_missing_and_inside_names_keep_their_outcome`, `latexml_core`
    `util::pathname::tests::confinement_judges_a_name_by_where_it_lies`, `latexml_post`
    `graphics::tests::a_relative_source_reaches_the_converters_as_a_file`.

  - **Four package regressions of the last arXiv run.** A REVTeX 3 document with the `amsmath` option
    (`\documentstyle[aps,amsmath]{revtex}`) closes each `\[ … \]` display again, where it erred "Can't close
    environment equation*". A control character in the full-author part of a natbib `\bibitem[...]` label, which a
    `\citet` never prints, is dropped with a Warning instead of raising "Unicode character … not set up for use with
    LaTeX" (the short part, printed at a citation, still errs, as in pdflatex). manyfoot's series command no longer
    calls `\footnote`, so a document's `\let\footnote\footnoteA` converts instead of looping to a timeout.
    `\hypersetup{pdfauthor={\author}}` and amsart's `pdftitle={\title}` leave the frontmatter alone, where the
    expanded PDF string ran the author machinery and raised up to a hundred errors. Guards
    `perfect_kernel_batchreg423a::{revtex3_display_brackets_pair_under_amsmath,
    natbib_full_author_control_character_dropped, manyfoot_series_survives_footnote_let,
    pdf_string_gobbles_frontmatter_setters}`.

  - **A phantom in a box beside a script keeps every formula's references whole.** A box of a math phantom and a
    script on an empty base (`\hbox{$\phantom{\big|}{}^{F}$}X`, `\raisebox{…}{$\vphantom{\prod}{}^{v}$}`) became an
    XMDual its formula's grammar could not read: the formula stayed unparsed, and where the fallback attached the script
    it kept the dual's reference without its target (`Warning:expected:node`, then `Error:expected:id` in
    post-processing). Such a script now stands in the formula as it did in v0.8.0, read the same way; its phantom is drawn
    at the edge of the list or beside an item, and becomes spacing after an operator or in a formula that does not
    parse, as in v0.8.0. Guard `perfect_kernel_batchphantom::phantom_beside_a_boxed_script_keeps_its_ids`.

  - **A binding Perl lacks is documented in its own module (OD ruling 6).** The rule, witnesses, guards and source
    references of each entry in OXIDIZED_DESIGN_DIVERGENCES' "Bindings beyond Perl's tree" now live in the binding
    module's `//!` doc comment, each ending with its `(OD #N)`; the catalog keeps its table and the numbered stubs.
    sn-jnl's entry (OD #1066) has its table row, and OD #1080, a front-end default rather than a binding, is a full
    entry under its number. `od_anchors.sh` resolves a catalog stub against the table's rows, and fails with a message
    when the table cannot be read or a row has no stub.

  - **A TeX input whose name holds `` ` ``, `$`, `;`, `|`, `<`, `>` or `"` is found as pdflatex finds it.** The file
    finder took such a name for missing before looking for it, so `\input{a>b/part}`, `\IfFileExists`, `\include`,
    `\verbatiminput` and `\usepackage{a>b}` lost a file pdflatex reads (Perl reads it too, but for the raw `.sty`).
    The name is now looked for like any other: in the source and `--path` directories, then by kpathsea, which
    expands a `$TEXMFDIST` in it as pdflatex does. A confined conversion (an archive, `--paranoid-input`) reads such a
    name inside its source too, and still never asks kpathsea for a name holding these characters. A `|`-led name is
    a file's name, as in pdflatex without shell escape (`\input{|touch x}` reads the file `|touch x.tex`), and nothing
    runs. A name holding a NUL, CR or LF is still never looked for. `\IfFileExists`, `\InputIfFileExists` and
    `\input` drop a name's quotes and then the blanks around it, as latex.ltx does (`\IfFileExists{" x.tex"}` finds
    `x.tex`). Guards
    `perfect_kernel_batchnastyfind::batchnastyfind_odd_character_names_are_found_as_pdflatex_finds_them`,
    `perfect_kernel_batchnastyfind::batchnastyfind_confined_odd_names_run_nothing_and_stay_in_the_roots`.

  - **IEEEtran's `onecolumn` reads one column, and a two-column REVTeX longtable is quiet.** IEEEtran's binding kept
    `\if@twocolumn` true in every layout; it now follows the class: true under `twocolumn` (the default), false under
    `onecolumn` and under `peerreview` until `\IEEEpeerreviewmaketitle`, so a document's own `\if@twocolumn` branches
    take pdflatex's side. A document's redefined `\twocolumn` adds its block under `peerreview` only at
    `\IEEEpeerreviewmaketitle`, and never under `onecolumn`, as in pdflatex. REVTeX 4.0, 4.1 and 4.2 put their own
    `\longtable` in force at `\begin{document}`, without longtable's one-column check, so a two-column REVTeX document's
    longtable no longer logs "longtable not in 1-column mode"; the table converts as before. AASTeX 5.x, built on
    article, keeps longtable's check. OXIDIZED_DESIGN_DIVERGENCES #1197; guards `perfect_kernel_batchlterrpre::*`.

  - **A package's "are we in the body?" test reads yes in the body.** `\begin{document}` now lets `\document` to
    `\@notprerr` as LaTeX does, so `\ifx\@onlypreamble\document` (the kernel's own `\nocite`, and raw packages copying
    it) is true after `\begin{document}`. A raw apacite-derived citation package re-queued its `\nocite` on the
    begin-document hook forever, so every author-year citation timed out the conversion; the conversion now
    completes (with no `.aux`, the raw citation shows LaTeX's undefined-citation mark, as in Perl). A body
    `\aliasshorthand` of babel now raises babel's Error, as pdflatex does. A preamble `\enddocument` wrapper still
    runs when the body changes `\document`, and a sub-file's `\begin{document}` no longer runs the main
    document's `\document`.
    Guard: `perfect_kernel_batchjovdoc`.

  - **A bibliography label whose macro hands off to its package's own citation code keeps its authors and year, without
    errors.** A class or package whose own `\cite` the kernel replaces no longer makes its bibliography labels raise
    "undefined" errors when its label macro hands off to the package's own citation code (jovcite, an apacite-derived
    package): the label holds every author and the year, though not the package's own "(Smith, 2000)" form. An entry
    cited inside a group or a footnote before the bibliography now takes its reference text from that citation's label
    form rather than the form in force at the bibliography.

  - **A file that ends a table row may be followed by a rule.** A table whose rows come from `\input{rows}`, the file
    ending its last row with `\\`, often puts `\hline` (or booktabs' `\midrule`, or `\cline`) right after the
    `\input`. LaTeX since its 2020-10 release leaves its own bookkeeping after the file, which makes that rule
    misplaced; LaTeX before then did not, and these tables were written for it. When no file hook is set, the
    bookkeeping now happens as the file ends: the table keeps its rows only, with the rule where the author put it,
    and no error. A rule misplaced for another reason (the file starts with `\hline`, or ends inside a row) is still an
    error. Inside the file and after it, `\CurrentFile` holds the file's name as text, so a name with `_` no longer
    errs. Guard: `perfect_kernel_batchinputhline::input_ending_a_row_leaves_the_rule_at_the_rows_start`.

  - **A raster stating a resolution too small for its size is set at 72 dpi.** A PNG or JPEG whose file states a
    resolution too small for its pixels, at most one dot per inch for every 226 pixels (1 dpi on a 300-pixel-wide
    image), is now set at `\pdfimageresolution`, 72 dpi by default, with pdflatex's warning "too small image resolution
    ignored", as pdflatex sets it; it was set at its stated resolution, so a 300-pixel image stating 1 dpi came out
    300 inches wide, 28800 pixels in the HTML. A file stating a resolution on one axis only now gets the same warning,
    and a file included more than once is warned about once, as pdflatex does, unless a later inclusion changes its
    `interpolate` or `decodearray`. Guards:
    `perfect_kernel_batchimgonedpi::batchimgonedpi_too_small_resolution_is_ignored_with_its_warning` and
    `latexml_post` `graphics::tests::a_too_small_resolution_is_read_at_72_dpi`.

  - **A second bibliography after one whose first entry loaded natbib converts.** Under a class read with the generic
    class support and loading no natbib, an entry labelled `[\protect\citeauthoryear{…}{…}{…}]` loads natbib inside its
    list; natbib's `\bibitem` was undone at the end of that list, so the next list's first entry looped until the
    conversion timed out, as in Perl. A package LaTeXML loads on demand inside a group (an autoload, or the late natbib
    load) now keeps every meaning it changed there, not only the ones it added; an author's own `{\usepackage{…}}` still
    loses the package, as in pdflatex.
    Guards: `perfect_kernel_batchhoistre`, `state::reentrancy_tests::package_load_hoist_takes_a_rebound_meaning`.

  - **Each sized thing of a float whose line is exact states its width as a fraction of its line.** In a float that
    carries `panelline`, every display graphic, box of a declared width (whatever it holds) and missing image of a
    stated width now carries `panelwidth`: its width over the line of the nearest sub-float owning a row of panels,
    else of the float (a `0.9\linewidth` graphic in a `0.48\linewidth` sub-figure is 0.432), a float of one graphic
    included. Everywhere else in a sized float the attribute is no longer written: a float without an exact line
    loses its panels' widths and fill (their row classes and `panelcols` stay); a picture, and a scaled, resized or
    rotated box of graphics with everything in it, state none, and the log counts each in one
    `Info:figure:panelwidth` line (a minipage or `\parbox` holding only such a box states its own declared width).
    A graphic beside words or math states none and is not counted. A float of text or tabulars alone, or whose only
    graphics sit beside words, keeps its row widths as before. A data
    `tabular` beside a graphic, or in a `wraptable`, no longer withholds its float's line; `\psfig` widths are read
    as stated, so on a two-column page a row of `\psfig` panels is set against the real column (two panels that fit
    it now share one row), and an `\epsfbox` sized by `\epsfxsize` states none. OXIDIZED_DESIGN_DIVERGENCES #1190;
    guards `perfect_kernel_batchd4fracrel::*`.

  - **An old apacite bibliography keeps its years; a citation in a theapa note keeps its "; ".** A pre-2012 apacite
    `.bbl` labels its entries `\BCAY{full}{short}{year}`, which only theapa documents read with the year, so an apacite
    paper's citations printed "(Bond & DePaulo, )"; every package defining `\BCAY` gives the label that meaning, and its
    citations now print "(Bond & DePaulo, 2006)", as theapa's do. A `\cite` in the note of theapa's `\citeA`,
    `\citeyear` or `\citeyearR` separated its keys with the enclosing form's ", "; each form now sets its own separator,
    `\cite`'s from `\BBC` (so `\citepunct` changes it too), as pdflatex prints. KNOWN_PERL_ERRORS #1363; guards
    `perfect_kernel_batch56::apacite_old_bbl_keeps_its_declared_italics`,
    `perfect_kernel_batchtheapa::theapa_nested_citations_keep_their_separators`.

  - **AMS-TeX documents keep their multi-line limits, their terminal messages and their format line.** An AMS-TeX
    `\Sb … \endSb` (or `\Sp`, or the environment `\begin{Sb} … \end{Sb}` of AMS-LaTeX 1.x) now reads as a subscript
    (superscript) holding a stack of rows, as amstex.tex sets it. Before, it was read as a fraction over the rest of the
    formula, and inside an `align` the line break between its rows ended the alignment's row, with up to a hundred
    errors. The terminal write `\W@` and the version line `\CR@`, which macro files pasted after `\input amstex` call,
    are defined. A first line `%&amstex` now loads the AMS-TeX format, as pdftex does, so a document that relies on it
    without `\input amstex` converts. Guards: `perfect_kernel_batchamstexw::batchamstexw_sb_is_a_script_of_its_own`,
    `…::batchamstexw_w_at_writes_to_the_terminal`, `…::batchamstexw_format_line_loads_amstex`.

  - **A starred titlesec heading keeps its format's before-code.** titlesec sets a numberless title (starred, or
    past `secnumdepth`) with the same format as a numbered one, only without the number: the before-code that takes
    the title (`\MakeUppercase`, brackets, a font, an `explicit` `#1.`) now applies to it, as the after-code already
    did; the keyed `\titleformat{name=\section,numberless}` form sets such titles with a format of their own. Keys
    are read in order as keyval and titlesec read them (a repeated `numberless` or `page` key combines as titlesec
    combines it); `page=odd` is the one-sided format and `page=even` is ignored. Guard rows
    `sectioning-frontmatter/titlesec_{,explicit_}numberless_title_takes_the_before_code`,
    `sectioning-frontmatter/titlesec_numberless_key_formats_the_unnumbered_title`,
    `sectioning-frontmatter/titlesec_keyed_page_and_keyval_keys`, `sectioning-frontmatter/titlesec_keyed_value_spellings`,
    `sectioning-frontmatter/titlesec_format_parameter_without_explicit`.

  - **etoolbox's `\robustify` inside a table cell no longer breaks the table.** Robustifying a macro with parameters
    in a cell ended the column early and left the macro undefined, and `\ifpatchable` closed the cell's group. Guards:
    the `package-bindings` guard rows.

  - **An unresolved reference shows its label key, as Perl does.** A `\ref` (or `\pageref`, `\eqref`, `\autoref`,
    `\nameref`, `\cref`) to a label no element holds printed nothing ("See Theorem ."); it now prints the label key
    (`LABEL:nosuch`), marked `broken="1"` in the XML, beside the missing-label warning. A reference with its own text
    keeps it. Guard `perfect_kernel_batch79g::an_unresolved_ref_shows_its_label_key`.

  - **calc's names inside a pgfmath expression raise an Error.** `\widthof`, `\heightof`, `\depthof`, `\maxof`,
    `\minof`, `\real` and `\ratio` in `\pgfmathparse`, `\pgfmathsetlength`, a TikZ coordinate or a TikZ length key now
    raise an Error instead of a Warning. TeX Live 2025's pgf errs there too (a TeX "Missing number", usually a PGF
    Math "Unknown operator/function") and computes 0 or a partial value; the value here stays calc's, so the figure
    keeps the geometry its author saw. A document's own `\ratio` or `\real` macro still reads as the document
    defines it. Guards: the `error_boundary` rows. 0.8.1-rc2 makes it a Warning again, as in 0.8.0.
  - **A document's own `\real` or `\ratio` stands beside calc.** calc now `\let`s `\real` and `\ratio` to `\relax`
    only when they are undefined, as calc.sty does. A later `\newcommand\real{\mathbb{R}}` or `\newcommand\ratio{0.2}`
    therefore takes effect instead of being ignored, and calc still reads `*\real{…}` and `*\ratio{…}{…}` in
    `\setlength`. Guard: `perfect_kernel_batchpgf1007::batchpgf1007_calc_real_ratio_yield`.

  - **A longtable `\caption` in the table's body after its first caption is kept as a further caption of the table, and a head or foot with several captions keeps them all, in order; a later head or foot replaces an earlier one of the same kind, and a head hidden by `\endfirsthead` or a foot hidden by `\endlastfoot` adds no caption.**

  - **Inserted XML keeps its namespaced attributes.** An element a binding inserts with `insertXML` keeps its `xml:lang`
    and `xlink:href` (dropped, or kept as a bare `href`, before), as in Perl; an `ltx:` element inserted where the schema
    forbids it (a paragraph in a paragraph) now warns. Guards: the `rhai-bindings` guard rows.

  - **After a Fatal, later Errors are ignored, as in Perl.** Once any Fatal is printed, the Errors raised while the
    conversion unwinds and builds what it kept are dropped (Perl's `IGNORE_ERRORS`); before, they were dropped only
    after a resource Fatal or the error cap, so a recursion Fatal could be followed by dozens of `Attempt to end mode`
    Errors. Every Error raised before the Fatal still prints, including one an `\autoref` name raises, unless the
    error cap or a resource Fatal latched (an Error deferred to the build is then dropped, as before). The Fatal, the status
    and the kept text are unchanged; Warnings still print; a Fatal a script binding catches still lets later Errors
    print. Guard: `perfect_kernel_batchdigfatalmute`.

  - **A Fatal error inside a caption's text keeps the printed caption, with its number, from the words read before it.**

  - **A raster graphic is as large as pdfTeX sets it.** A PNG or JPEG included at its natural size is now its pixels at
    the resolution the file states, or at 72 dpi where it states none, as pdflatex sets it; it was read at 100 dpi
    whatever the file said, so a 200-pixel PNG without a resolution came out at 72 % of its printed width. A width or
    height given for a raster is now kept exactly, where it could come out up to 0.4 % short, and `trim=` and `viewport=`
    shrink the box as pdflatex does. A JPEG's resolution is read as pdflatex reads it, from a JFIF or an Exif header
    at its start, an implausibly large one ignored with pdflatex's warning, and `\pdfimageresolution` sets the
    resolution of a raster that states none (the box only: its pixel size in the HTML still reads such a raster at 72
    dpi). This changes the boxes and panel rows built around such graphics. Guards:
    `perfect_kernel_batchd4units::batchd4units_raster_box_is_its_pixels_at_their_density` and
    `perfect_kernel_batchd4units::batchd4units_jpeg_density_and_pdfimageresolution`.
  - **Image sizes in the HTML use the CSS inch.** The pixel width and height written for a graphic are now the size
    TeX sets it at, at 96 pixels to the inch, the CSS inch, in place of 100. A graphic given a width in the source
    is about 4 % smaller in pixels than before, and a raster at its natural size takes its own resolution into account,
    so a 1-inch figure is 96 pixels whatever its file. A PDF or PostScript figure under another file name, such as
    xfig's `.pstex`, is recognised by its content and sized like a `.pdf` or `.eps`. A `dpi=` option of `latexml.sty`
    still sets another basis. Guards: `latexml_post` `graphics::tests::one_inch_is_96_px_whatever_the_source`,
    `graphics::tests::a_drawn_source_is_read_at_its_render_density_whatever_its_name` and
    `graphics::tests::apply_graphicx_transforms_matrix`.
  - **A graphic from the TeX installation is the file pdflatex uses.** An image named without an extension and found
    in the TeX installation, such as mwe's `example-image`, is now the first file in the order of the graphics
    extensions, as pdflatex takes it: its PDF rather than the PNG beside it, so it has pdflatex's size. Guard:
    `perfect_kernel_batchd4units::batchd4units_texmf_name_takes_the_first_gin_extension`.

  - **A float holding a graphic states its line only where it is wholly relative to it.** A figure of one graphic or
    a box of graphics, and a wrap float of a declared width, now carry `panelline` (the float's line as a fraction of
    the running-text column) as a float of panels did, but only where it is exact: the float is set at the column and
    every width in it, a wrap float's own width included, is a multiple of its line (`width=0.5\linewidth`,
    `{0.4\textwidth}` in one column). An absolute width, a natural size, a picture, a `tabular` of panels, a
    starred float (`figure*`, `table*`) and a float whose line a list moves (`{adjustwidth}`, an itemize) state none,
    on any page; such a float keeps today's rendering and the log counts it in one
    `Info:figure:panelline` line. Floats of text or tabulars alone, and margin floats, carry nothing. The unused
    `panelrows` and `panelspan` attributes and their `--ltx-panel-rows` / `--ltx-panel-span` properties are retired from
    the schema, the converter and the XSLT. OXIDIZED_DESIGN_DIVERGENCES #1190; guards `perfect_kernel_batchd4line::*`.

  - **A character code above 255 keeps its character.** `\char"20AC` or `\symbol{"E9D9}` printed nothing under the
    default (pdfTeX) persona, as in Perl, and a `\chardef` of such a code printed the wrong character (its low byte)
    under every persona; both now print the Unicode character, as XeTeX and LuaTeX do, with a Warning under the pdfTeX
    persona naming the code where pdfTeX reports "Bad character code". A negative `\chardef`, which printed its wrapped
    byte, now prints nothing, as Perl does.
    Guards: `perfect_kernel_batchcharnonbmp`, `guard_rows::unicode_catcodes`.

  - **A new OXIDIZED_DESIGN_DIVERGENCES or KNOWN_PERL_ERRORS entry is its own file, so pull requests from the same
    base merge cleanly (DG ruling D-38).** Every fix appended its entries at the end of the two numbered registries,
    so each merge left the other open pull requests in conflict. An entry is now a new file,
    `docs/parity/unreleased/OD-<N>.md` or `KPE-<N>.md`, holding the entry as it will stand in its registry, under a
    number the main session reserved; two pull requests taking one number add the same path, so the second to merge
    conflicts. The release fold (`LATEXML_FOLD_CHANGES`) appends the files to their registry in number order and
    removes them, refusing before it writes anything when a number is already a heading in any OD file or in
    KNOWN_PERL_ERRORS.md; `next_entry_numbers.sh` and `od_anchors.sh` read the files, and `check_rc_reuse.sh` accepts a
    promotion's fold of them. The stale "Next free number" lines are gone. Guards
    `docs_tree::registries::{unreleased_registry_entries_are_well_formed, no_entry_number_is_defined_twice,
    the_registry_fold_appends_entries_in_number_order}`, a fragment case in `next_entry_numbers_test.sh` and one in the
    reuse self-test; procedure in `RELEASING.md` step 2.

  - **A caption in a box in a picture goes to its figure; the picture stays whole.** A `\caption` closing a minipage
    in a picture's `\put`, `\makebox(w,h)` or `\framebox(w,h)` was moved out of the drawing to the figure, leaving
    the insertion point there: each `\makebox` reported `Attempt to close </ltx:g>, which isn't open`, and the next
    `\put` landed in a second picture after the caption, with no message. The caption still becomes the figure's own,
    after the picture (after the text, for a picture set inside a paragraph or beside text in a box: a known gap), but
    the insertion point stays in the drawing, so the picture stays whole; it moves only when
    it alone is moved, to a float of its type holding no other caption. Otherwise (text after the caption in the box,
    the picture in a minipage, the figure's own `\caption`, a `\subcaption` or a `\captionof` of another type, two
    captioned boxes in one picture) it stays in its box as a numbered figure panel, where Perl keeps it, two captions
    keeping two numbers in source order. The move of a caption out of a rotated or scaled box, or a TikZ node, to its
    float (OXIDIZED_DESIGN_DIVERGENCES #529) is unchanged. Guards
    `perfect_kernel_batchpiccap::{caption_in_a_picture_box_moves_to_its_float, caption_in_a_picture_box_refusals}`.

  - **`cargo install latexml` installs two binaries, `latexml_oxide` and `latexmlmath_oxide` (DG ruling D-36).**
    0.8.0 also installed `genschema_oxide`, and its crates.io page listed `ab_audit`, `binding_audit` and
    `cortex_worker` too (crates.io lists every `[[bin]]`, whatever its `required-features`). The four developer
    binaries are now left out of the published package and install from a checkout with the new `extended-install`
    feature (`test-utils` + `cortex`); `genschema_oxide` joins the audits behind `test-utils`, which the workspace's
    tests and clippy keep enabling, so CI still builds it (rustdoc, like the audits', no longer covers it).

  - **An archive conversion reads only from its roots, and `--paranoid-input` confines a `.tex` file or a source
    directory the same way.** A confined conversion reads its source directory, the whole destination and site
    directories, the `--path` directories and the TeX installation (kpathsea's `$TEXMF` trees and `OSFONTDIR`); a file
    kpathsea finds through a search path set in the environment (`TEXINPUTS`, `BIBINPUTS`, every other variable of its
    format table) is held to the same roots. A file a document names outside them, by `../` or an absolute path, is
    refused with one `Error:refused_file` per name read:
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

  - **A pull request's changelog entry is its own file, so pull requests from the same base merge cleanly (DG ruling
    D-38).** Every pull request inserted its entry at the top of `CHANGES_v0.8.1.md`'s list, so each merge left the
    other open pull requests in conflict, to be merged again and to run CI again. An entry is now a new file in
    `docs/release/unreleased/` (`<YYYY-MM-DD>-<branch>.md`, the entry as it will stand in the list), a path no other
    pull request touches; each release preparation folds the files into `CHANGES_vX.Y.Z.md` as a counted
    `### X.Y.Z-rcN` group, and `tools/check_rc_reuse.sh` accepts the promotion's fold, so a fold there keeps the
    release candidate's binaries. The entries written before stay as `### Earlier entries`. Guards
    `docs_tree::changelog::{unreleased_entries_are_well_formed, each_changes_group_states_its_entry_count,
    the_fold_adds_a_counted_group_above_the_others}` and the reuse self-test's two fold cases; procedure in
    `RELEASING.md` step 2.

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
    ubuntu-22.04's TeX Live 2021). The release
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

