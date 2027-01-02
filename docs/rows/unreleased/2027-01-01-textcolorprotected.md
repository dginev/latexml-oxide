## Rows

v0.8.2:

  - PROTECTEDIF (replaces the row: the whole rule, with its traps) — [kernel] TeX expands a protected macro in `\if`, `\ifcat`
    (tex.web §506), where a keyword and where the relation of an `\ifnum` is read (§407, §503; `base_parameter_types.rs:715`); ours
    only one whose body begins with `\protect`. So `\if\pa aY\else N\fi` is N, and `\if\relax#1\relax` drops `\textdegree`, `\{`,
    `\vert`, `\sin`, the bold of `\bm`, the bar of `\overline`, the link of `\href`. Opening all that TeX's own text defines was
    built (patch kept by the main session, PATCH_PROTECTEDIF_2027-01-01.patch) and failed on: `\itshape`, `\upshape`, `\slshape`,
    `\scshape`, whose bodies are ours (`latex_constructs_rust_only.rs:1052`) and print "it", "n"; `\enquote` and any `\@ifstar` or
    `\@ifnextchar` head, run on into `\begingroup` (2 or 3 Errors); `\newrobustcmd\R{\ensuremath{x}}` in `\if\R a` (Y, pdflatex N);
    a paper's command around `\href{u}{x}` (prints "ux"); a walk `\if\relax#1` over a list, without end where the command is put
    back, and a test with it first, read twice. Cure: each body as TeX has it. Repro
    `expansion-primitives/if_leaves_a_protected_macro_closed.tex` (RED); no paper known; 2
  - PROTECTEDREADERS — [binding] (a) an address behind a protected command other than `\textcolor` and `\colorbox`: what the
    command's body builds or links is lost (`\NewDocumentCommand\nd{m}` around a `url`, `\href{https://doi.org/#1}{#2}` as
    `10.1000/xPaper`, an archive link, a host `\pre/s123`). Opening every command that only expands was built (patch kept by the
    main session, PATCH_PROTECTEDADDRESS_2027-01-01.patch) and failed on: an `isbn`, `issn` or `pii` printed as its link's address;
    a command that calls itself in a `doi`, a Fatal; a second link in the body, taken for the address; added text (`URL: #1`). Order
    to build: 1. a field but `doi` and `url` closed, as now; 2. read open, and take a `\url` or `\href` with no text before it; 3.
    else read closed, kept only if nothing is lost or stands beside it and it is a whole address or `10.NNNN/…`; 4. else the open
    reading, if it gives an address or a DOI; 5. else as now. Traps for step 3, bare but wrong when read closed: `2000.01` of a
    prefixing command, `/s123`, `10.1000/xPaper`, the archive link. (b) a plain `\newcommand` around `\href` in an `isbn` prints the
    address (0.8.0: the number); (c) a plain `\def` that calls itself in a `doi` is a Fatal and takes the list; (d)
    `\newcommand\w[1]{\penalty0 \url{#1}}` in a `doi` links `0`. (e) readers that stop at a protected macro where TeX typesets it:
    IEEEtran's author blocks (`ieeetran_cls.rs:1467`), elsarticle's `\end{keyword}` inside such a command
    (`elsart_support_core_sty.rs:830`), a class copy's
    hooks (`own_file.rs:801`). Repro `index-bib/bib_address_behind_a_protected_command.tex` (RED); no paper known; 2
  - ROBUSTATCELLHEAD — [binding] relsize's `\textsmaller`, `\textlarger`, `\textscale`, yfonts' `\textfrak`, `\textswab`,
    `\textgoth`, `\textinit` and biblatex's `\mkbibemph`, `\mkbibbold` are plain macros here, robust or protected in their packages:
    `\textsmaller &` at a cell's head gives 4 Errors. Cure: `robust => true` (biblatex: `protected => true`); of 129 papers that use
    one, none has it; 1
  - OVERARROWHEAD — [kernel] `\overrightarrow` and `\overleftarrow` read their argument when an `\if` opens them, where LaTeX's are
    wrappers without one: `\if.\next\else.\fi` before such an arrow loses the stop ("b" for "b."). Cure: a wrapper without
    arguments, as in latex.ltx; no paper known; 1
  - IEEEAUTHORSINACOMMAND — [frontmatter] IEEEtran author blocks inside a command's argument
    (`\author{\textcolor{red}{\IEEEauthorblockN{Ann}\IEEEauthorblockA{MIT}}\and\textcolor{red}{…}}`, or a `\newcommand` around
    them) lose the first address and give the second to the first author, 0.8.0 alike, with 3 Warnings; no paper known; 1

## Notes

- As the second operand of an `\if` or `\ifcat` `\colorbox` leaves no "Ω" (the `\voidb@x` its `\leavevmode` drops into the text)
  where pdflatex prints one.
- A paper's own protected command whose body begins with `\protect` is opened in an address too: one that calls itself there
  (`\protected\def\w#1{\protect\w{#1}}`) is a Fatal, one that links an `isbn` prints the address. No paper known (row
  PROTECTEDREADERS).
- `\if\relax\op{x}\relax` with `\newcommand\op[2][z]{#2}` in the body is F here, garbage in pdflatex (`\@testopt`'s `\let` ends the
  test): no target.

## Closes

- TEXTCOLORPROTECTED — guards: the rows of the repros this pull request adds.
