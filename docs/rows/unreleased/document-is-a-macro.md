## Rows

- v0.8.1:
  - THMPREWRAP — a `\newtheorem` environment captured by one expansion and wrapped again loops to a Fatal (the
    `\begin{document}` shape before STANDALONEPREWRAP); the fix is the same macro form for the theorem's start command,
    with its own A/B. RED repro `class-bindings/newtheorem_wrapped_over_a_captured_start_red.tex`; no corpus witness; 1
- v0.8.2:
  - WRAPNAMEDOC — a bare capture of `\document` (a body naming the constructor, e.g. standalone.cls's own wrapper,
    `\appto\document`, xcomment's) is not run as the document's wrapper, so its text is lost ("Body." where pdflatex
    prints "XBody."); Perl the same. Option C+ makes it a one-line change, but it changes every standalone-class
    document (72 census papers) and achemso's appended `\maketitle` (74): its own A/B first; 2
  - STANDALONEENDWRAP — under the standalone class an `\enddocument` wrapper's text is lost (pdflatex "Body.POST"); 1
  - SUBFILEENDWRAP — a sub-file's `\end{document}` runs the main document's own `\enddocument` even with no `\document`
    wrapper, losing the text after it; base the same; 1
  - SUBFILESPACE — `\subfile` splits the paragraph and drops the space after the sub-file's text ("SUBMain"); base the
    same; 1

## Notes

- TWOCLASSES: a second `\documentclass` in the preamble loads the class with 0 errors; pdflatex errs and loads
  nothing (latex.ltx:18615-18619); Perl the same.
- ETBDOCORDER / ETBPATCHDOC / ETBDOCCOPY: etoolbox on `\document` — `\apptocmd` code runs before the `\AtBeginDocument`
  hooks (TeX after), `\patchcmd{\document}` fails, `\apptocmd` on a `\let` copy fails; base the same.
- MEANINGDOC: `\meaning\document` prints `\protected macro:->\lx@begin@document` and `\ifdefprotected{\document}` is
  true (LaTeX false); `protected` keeps `\edef`/`\write` as base. No binding or TL 2025 file compares it.
- CMDDOCHOOK: `\AddToHook{cmd/document/...}` no longer warns "takes no generic hook"; the output was and is the same,
  and pdflatex is silent and runs no hook code either.

## Closes

- STANDALONEPREWRAP (and its review rows WRAPREADER, SELFRESTOREWRAP, DIRECTPREWRAP, BODYPREWRAP)
