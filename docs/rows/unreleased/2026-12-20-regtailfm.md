## Rows

Residuals found by REGTAILFM's probes; each is the same on main 24cb901038d.

LONG_TAIL:

  - CCCSELFEMAIL — [frontmatter] a class whose title-page macro defines its contact command itself before it prints a
    rerouted setter's store (`\def\maketitle{\def\saved@title{\def\email####1{\unskip\\E-mail: {####1}}…\the\@afflist}}`)
    is read by the title page's own e-mail reading (`own_email_properties`): `\affiliation{Univ A, Town\email{ann@a.org}}`
    gives affiliation "Univ A" and e-mail "Townann@a.org" (pdflatex: "Univ A, Town", "E-mail: ann@a.org"), 0 errors.
    Catalog repro `sectioning-frontmatter/contact_store_printer_defines_the_command.tex` (RED); no paper known; 1
  - KERNELANDCORP — [frontmatter] the kernel's author-list reader cuts an organisation or a firm at " and ": article
    `\author{The Climate and Energy Group}` gives creator "The Climate" + collaboration "Energy Group",
    `\author{Smith and Sons Ltd.}` creator "Smith" + affiliation "Sons Ltd."; pdflatex prints each as one line, 0 errors.
    acmart's `\author` gates "and" on the name reading (OD 1509); the kernel reader does not. Synthetic; 1
  - REPLAYDEFEARLY — [frontmatter] a locked class `\author` whose body defines a macro is replayed where `\author` is
    first set, so the definition exists before the document calls `\author`: class `\renewcommand\author[1]{\gdef
    \@author{#1}\let\@metaauthor\@author\def\authsent{S}}`, body `A:[\ifdefined\authsent D\else U\fi] \author{Ann Able}`
    prints "A:[D]"; pdflatex "A:[U]". Synthetic; 1
  - REPLAYSIZE — [frontmatter] the same replay's size switch does not reach the text after the call: a class `\author`
    body ending in `\small`, then `\author{Ann Able}[\f@size]` prints "[10]"; pdflatex "[9]". Synthetic; 1
  - REPLAYCSNEWIF — [frontmatter] a locked class `\author` body that makes its switch through `\csname`
    (`\expandafter\newif\csname ifsnap@x\endcsname\snap@xtrue`) is not replayed: a later `[\ifsnap@x X\else Y\fi]`
    gives Error:undefined:\ifsnap@x and "[Y]"; pdflatex 0 errors, "[X]". The literal `\newif\ifsnap@x` form is
    replayed (REGTAILFM). Synthetic; 1
  - REPLAYREPEAT — [frontmatter] two calls of a locked class `\author` that sets `\let\@metaauthor\@author`
    (`\author{Ann Able}\author{Bob Baker}`): ours 2 creators and `\@metaauthor` "Ann Able"; pdflatex prints only "Bob
    Baker" and `\@metaauthor` "Bob Baker", 0 errors both. Synthetic; 1
  - ACMARTAMPNAMES — [frontmatter] acmart `\author{Ann Able \& Bob Baker}` stays one creator with
    Error:frontmatter:merged_creators; pdflatex "Ann Able & Bob Baker", 0 errors. Option: `\&` between two names parts
    them as "and" does (OD 1509). Synthetic; 1
  - STOREPRINTERUNCALLED — [frontmatter] a contact store's printer that no class macro calls is taken as the
    document's call, called or not: cccconf-like class whose `\keywords` defines `\email` before `\saved@title`, plus
    an unused `\def\shorttitle{\saved@title}` → `\affiliation{Univ A, Town\email{ann@a.org}}` gives
    Error:undefined:\email; pdflatex 0 errors ("E-mail: ann@a.org"). Fail-safe (main the same); a fix needs the
    document's calls of the class's macros. Same shape: an ungrouped definition one printer makes stays in force for
    a later printer the document calls (`\keywords` then `\printaffs`): ours 1 Error, pdflatex 0. Synthetic; 1
  - STOREPRINTERGROUPS — [frontmatter] the store-printer search (`scoped_definition_of`, `store_printer_definition`)
    takes only brace groups as groups and checks scope once per macro: `\def\keywords#1{\begingroup\def\email##1{…}%
    \endgroup\saved@title …}` (or `\bgroup`…`\egroup`), and `\def\keywords#1{{\def\email##1{…}\the\@afflist}\printaff
    …}` with `\def\printaff{\the\@afflist}`, give 0 Errors and an "E-mail:" contact where pdflatex and main give
    `! Undefined control sequence` (1 Error). Fix: count `\begingroup`/`\endgroup` and `\bgroup`/`\egroup` by meaning;
    check every call site of a printer. Synthetic; 1
  - STOREPRINTERLET — [frontmatter] a printer that defines the command by `\let` (`{\global\let\email\kwemail}`) or
    under `\globaldefs=1` is not seen as defining it: ours 1 Error, pdflatex 0 (`is_definer` has no `\let`). Synthetic; 1
  - STOREPRINTERCOND — [frontmatter] a definition inside a true `\if` branch of a printer counts as absent (fail-safe by
    design): ours 1 Error, pdflatex 0. Synthetic; 1
  - A06MACRONAME — [frontmatter] acmart `\newcommand\bob{Bob Baker}\author{Ann Able and \bob}`: one creator and
    `Error:frontmatter:merged_creators` (main the same), pdflatex two names; the "and" gate reads the raw argument, so a
    macro name is not counted. Synthetic; 1

## Notes

  - REGTAIL: the `\@metaauthor` 5 (snapshotmfo.cls: 2404.01190, 2403.06344, 2407.16648, 2405.13709, 2408.09294) and
    `\email` 4 (cccconf.cls: 1504.04240, 1505.00430, 2506.09623, 1905.10118) clusters are fixed by REGTAILFM (each 1 → 0
    errors), so 190 → 181 of the 192 still err; NOLTAAUTHOR stays open.
