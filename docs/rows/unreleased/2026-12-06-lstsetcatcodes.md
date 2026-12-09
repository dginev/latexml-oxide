## Rows

v0.8.1:

  - LSTKVEOF — a listings key list cut off by the end of a file (`\begin{lstlisting}[caption=x,` last in an `\input`
    file; also `\lstset{…`, `\lstinputlisting[…`) gives 101 Errors, `Fatal:TooManyErrors`, the rest of the document
    lost; pdflatex reports the runaway and keeps it (repro
    `listings-algorithms/lstlisting_options_cut_off_by_the_end_of_a_file_red.tex`, RED); 2
  - LSTALIAS — `\lstalias` is a no-op: `\lstalias{mypy}{Python}` with `language=mypy` styles no keyword and warns
    nothing (pdflatex styles `def`, `return`); 1
  - LSTINLINEESCAPE — `\lstinline[escapeinside={(*}{*)}]|mail (*\textbf{esc}*) x|` escapes here; pdflatex prints the
    delimiters and the TeX as code ("mail (*\textbf{esc}*) x"); 1 — LONG_TAIL
  - LSTKVSECONDEQUALS — an unbraced `\lstset{caption=A = B}` captions "A = B"; keyval.sty's `\KV@split` keeps the
    text between the first two `=` (pdflatex "Listing 1: A"); 1 — LONG_TAIL

  - LSTWRITEFILEHOOK — a listing diverted to a file (`\lst@BeginWriteFile`, lstmisc.sty:44-62) runs `\lst@Init`
    without listings' DisplayStyle hook (listings.sty:2212-2221 runs it first), so a document's copy of `\lst@Init`
    takes the text branch there (base the same; no corpus paper); 1 — LONG_TAIL
  - LSTTITLECAPTION — a listing with both `title={T}` and `caption=…` loses "T"; pdflatex prints it over the listing
    and puts the caption only in the list of listings (r0 and r1 the same); 1 — LONG_TAIL

v0.8.2:

  - LSTCOLUMNINTERNALS — listings' `\lst@column@fixed`, `@flexible`, `@fullflexible`, `@spaceflexible`
    (listings.sty:627-660) are undefined in our binding (Perl's too, listings.sty.ltxml): a style naming one, as
    `commentstyle={\lst@column@fullflexible\color{teal}}` does, errs once (pdflatex 0); the binding models no column
    boxing, so empty macros are its faithful form. Witnesses 2312.13828, 1411.7188, 1511.04380; 1

## Notes

- LSTENVBODYCATCODES — `(*\lst@ifdisplaystyle D\else T\fi*)` escaped in a `lstlisting`: 3 Errors; pdflatex "D" (the
  env keeps `\lst@setcatcodes` to its `\end`, listings.sty:2206-2218).
- LSTNUMBERSTYLE — the binding applies no `numberstyle` (Perl neither): `numbers=left,numberstyle=\tiny` gives the
  line number at the text size; pdflatex tiny.
- TCBNEWLISTINGSTYLE — a `\newtcblisting` body gets no `listing style=tcblatex` default (`\ttfamily\small`): text
  size, not typewriter; `tcblisting` is right (base the same).

## Closes

- LSTSETCATCODES: `\lstset`, `\lstdefinestyle`, `\lstdefinelanguage`, `\lstinputlisting` and each
  `\lstnewenvironment` environment read their arguments under `\lst@setcatcodes` (OD #1262, KPE #1416); guard
  `guard_rows::listings_algorithms` (the `listings-algorithms/` repros `lstset_reads_its_keys_with_at_a_letter.tex`,
  `lstdefinestyle_and_lstdefinelanguage_read_their_keys_with_at_a_letter.tex`,
  `lstlisting_lstinputlisting_and_lstnewenvironment_read_their_options_with_at_a_letter.tex`,
  `listings_key_lists_read_with_equals_other_under_babel_turkish.tex`).
- LSTDISPLAYSTYLE (opened by this branch's first round): a display listing runs listings' DisplayStyle hook, an inline
  one its TextStyle hook, before `\lst@Init`, so `\lst@ifdisplaystyle` takes the listing's branch (OD #1262); guard
  rows of `lst_ifdisplaystyle_follows_each_entry_point.tex`,
  `lst_ifdisplaystyle_in_an_environment_class_style_and_escape.tex`, `lst_ifdisplaystyle_in_a_tcblisting.tex` and the
  re-pinned display rows above; `regress_2605_clusters::lst_ifdisplaystyle_is_defined_and_true_in_a_display`.
