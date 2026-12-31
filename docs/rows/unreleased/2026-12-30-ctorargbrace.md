## Rows

Under v0.8.2:

  - CTORARGBRACE2 — stage 2 of the unmatched-`}` rule, shapes that still read past the `}` TeX stops at: (a) key-value
    optional arguments (`OptionalKeyVals`, which does not pass through `read_optional_delimited`): `{\rotatebox[a} b]{0}{c}`,
    `{\lstinline[a} b]|c|`, enumitem's `{\begin{enumerate}[a} b]` give 0 Errors and a Warning for an unknown key
    (repro `parameter-conditional/optional_keyvals_end_at_an_unmatched_brace`, RED), and `OptionalBalanced`, which has a
    reader of its own; (b) `Until:`/`XUntil` arguments of constructors; (c) an undelimited argument meeting `}`
    (`$\frac{a}}$`); (d) a `[` still open where an argument already grabbed ends (`\footnote{a \makebox[b}`): TeX 1 Error,
    ours a Warning and `b` printed. `Optional`, `OptionalPosition`, `OptionalAngled`, `OptionalSemiverbatim`,
    `OptionalUndigested` and `OptionalInScriptStyle` are done; weight S.
  - OPTPARRULE — a blank line inside an optional argument: pdflatex ends a non-`\long` reader there ("Paragraph ended
    before \@item was complete": `\item[a⏎⏎b]`, `\caption[a⏎⏎b]{c}`, `\usepackage[a4paper,⏎⏎margin=1in]{geometry}`); ours
    keeps the text with 0 Errors (OD #1607). Awaits a ruling: the abandoned call can be a package load or a heading; weight S.
  - PEEKEOF — `\item` or `\\` as the last token of a file read by the primitive (`\let\priminput\@@input`,
    `\priminput file [LABEL] text`): TeX's `\futurelet` peek sees the parent file's `[` and takes the label; ours stops at
    the file's end and prints `[LABEL]` as text (0 Errors). LaTeX's `\input{file}` is right: its file hooks follow the file;
    weight XS.
  - ABANDONEMPTY — a constructor abandoned by its optional argument whose begin code had run (`\makebox`, `\footnote`,
    `\bibitem`, an environment's `\begin`) is completed with empty arguments: an empty box, a footnote mark or an empty
    bibliography item stands where pdflatex prints nothing (after an abandoned `\hvFloat[` an empty numbered caption);
    `\rule` and `{minipage}` add a "Missing number" Warning; weight XS.
  - USEPKGBODY — `{\usepackage[a} b]{c}` after `\begin{document}`: pdflatex gives 1 error and prints "[a b]c"; ours 3
    Errors and `[a` lost, because the body front of `\usepackage` still reads its arguments (before the batch: 1 Error,
    none of it printed, a group left open); weight XS.

## Notes

- An optional argument left open at the end of an `\input` file now ends there, as in TeX: "File ended while scanning use of"
  and its text dropped (tex.web §338), or "Paragraph ended before" at a `\par` before the end, the text from the `\par` on
  kept. It read on into the parent file to the first `]`.

## Closes

- CTORARGBRACE (stage 1) — the optional argument of a constructor or primitive ends at an unmatched `}`:
  `gullet::read_optional_delimited`, the mark `local_assignments::abandon_current_call`, the abandoned call in
  `Constructor` and `Primitive::invoke_primitive` (OD #1607, KPE #1718). Witness 2304.05394. Guards: the rows of
  `parameter-conditional/optional_argument_*` and `index-bib/bib_field_cuts_an_optional_argument`.
- OPTARG395 (`docs/LONG_TAIL.md`) — stale: `{\oc[a}]b}` after `\newcommand\oc[2][d]{}` gives TeX's Errors before this batch too.
