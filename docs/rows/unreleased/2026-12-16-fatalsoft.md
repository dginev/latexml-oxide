## Rows

Residuals found by FATALSOFT's probes and witnesses; each is the same on main (MAIN1344).

v0.8.2:

  - ILLEGALPARAMNUM — [expansion] a `#n` in a definition's body above its parameter count is TeX's "Illegal parameter
    number in definition" (tex.web §479), read as `##` and printed; ours substitutes nothing, 0 Errors:
    `\def\q#1{[#1|#2]}\q x` pdflatex 2 `!`, "[x—2]", ours "[x—]". Census: a `##1` in a `\newcommand` body works
    for us only because we halve it there, so the fix breaks `omnibus_cls.rs:418-419`
    `\AtBeginDocument{\providecommand{\dgr}[1]{##1}}` (pdflatex `\meaning\dgr` is `\long macro:#1->##1`, and
    `A\dgr{x}B` 1 `!` and "A1B"; ours also lacks the `\long`); 1

LONG_TAIL:

  - HYPERBIBITEM — [binding] our hyperref keeps the kernel's `\@bibitem`/`\@lbibitem`, where hyperref.sty makes them
    `\@skiphyperreftrue\H@item…`; a `\xpatchcmd\@bibitem{\item}{…}` (2412.11450) succeeds for us and fails in TeX, and
    our success path runs `\@lbibitem` at the top level: 1 Error ("Missing argument Match:["), pdflatex 0; 1
  - PSTNODEKV — [binding] quant-ph0310101 (its own pst-3dplot.sty and pst-vue3d.sty): pst-node.tex errs from
    `\KV@undefined` on (then "keyval: [ undefined", 41 times) and runs past 100 Errors: 0 words, Fatal (TooManyErrors),
    as before FATALSOFT (where the cascade's `\next` was a ParamSpec Fatal); 3
  - EQSTARTEXTMATH — [digestion] 1711.06297 (IEEEtran) errs "Missing $ inserted" at
    `\begin{equation*}\text{Laser} \rightarrow \ellb …` (formulation.tex:15) and cascades past 1,000 Errors (Fatal
    TooManyErrors; 4,358 words, 2,533 before FATALSOFT ended the cascade's `\expandafter` ParamSpec Fatal); not rooted; 3
  - TUTEXTLEAK — [binding] under `[rawstyles,rawclasses,luatex]latexml.sty` with jlreq a stray "TU" (the encoding name)
    is typeset: `\documentclass[luatex]{jlreq}\begin{document}\section{A}x\end{document}` gives `<p>TU</p>` and the tag
    "TU1"; kksymbols-doc has "TU" before every `\texttt` (126 lines), the PDF none; 3
  - QMEANINGCATCODE — [cosmetic] a parameter token made by `\let` from a catcode-6 character other than `#` prints as
    `#`: `\catcode`\Q=6 \let\S=Q \def\ql\S1{[#1]}` pdflatex `\meaning\ql` `macro:Q1->[Q1]`, ours `macro:#1->[#1]`; 1
  - MATCHFAILDROP — [expansion] after "Use of \rd doesn't match its definition" TeX drops the mismatched token:
    `\def\Q{##}\def\rd\Q1{d}` then `D\rd1`, pdflatex 1 `!` and "D", ours 1 Error and "D1"; 1
  - XARGSILLEGALKEY — [binding] an xargs key outside `1`…`9`, `usedefault` and `addprefix` (`[1][10=b]`, `01=a`, `0=b`)
    is xargs's counted "Illegal key or argument label" Error (`\xargs@check@keys`, xargs.sty:144-155), ours the keyval
    `Warning:undefined` "Encountered unknown KeyVals key" (repro `xargs_count_read_as_a_number`, rows J-L); 1

## Closes

  - PARAMSPECFATAL (parameters not in order are tex.web §476's Error and numbering, not a Fatal; the kernel's `\in@`;
    KNOWN_PERL_ERRORS #1462, #1463; guards `perfect_kernel_batchfatalsoft::{def_parameters_are_numbered_as_tex_numbers_them,
    in_at_reads_one_parameter_after_the_searched_text}`; witnesses 2412.11450, quant-ph0310101, 1711.06297)
  - PARSEINTFATAL (xargs reads its count as `[Number]`: `\newcommandx{\propmap}[1 ]` was a `ParseIntError` Fatal; the
    `From<ParseIntError>`/`From<ParseFloatError>` conversions to a Document Fatal are gone, so a new `str::parse()?` of
    document text does not compile and has to take TeX's recovery (an Error, the value 0); guard
    `perfect_kernel_batchfatalsoft::xargs_count_is_read_as_a_tex_number`; witness 2207.03859)
