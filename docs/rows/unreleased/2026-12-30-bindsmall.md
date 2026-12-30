## Rows

v0.8.2:

  - EADLABELEMAIL — `\ead[label=e1]{three@x.org}` under elsarticle or cas-dc is a URL in the PDF ("URL: three@x.org"); the
    binding now says `role=url`, and the frontmatter emitter re-reads a URL contact whose text is an e-mail address as an
    e-mail, in plain type with a Warning ("writes … as its plain text", as `\ead[url]{three@x.org}` before): decide the
    role (URL as printed, or e-mail by the address) and keep the typewriter type; repro
    `class-bindings/elsarticle_ead_optional_is_a_switch` (its `warnings 1`). elsarticle prints `\ead[email]{…}` and
    `\ead[]{…}` under "URL:" too; ours are e-mails (old elsart's reading); 1

LONG_TAIL:

  - ELSARTNOTEBIB — old elsart's `\note{…}` is an `ltx:note` (`elsart_support_sty.rs`); in elsart.cls v2.18 `\note` is
    `\item[]` of the bibliography, with no argument; needs witnesses (`class-bindings/elsart_note_stays_a_note_CONTROL`); XS
  - ACKINBIB-OTHERS — acknowledgements written inside `{thebibliography}` end the bibliography only under REVTeX;
    acmart, quantumarticle, achemso and jmlr also begin theirs with a `\section*` (26 other bindings not surveyed: their
    classes are not on the host); XS
  - KEYWORDNOEND — elsarticle `\begin{keyword}` with no `\end{keyword}` (`…\begin{keyword}Category theory.\end{abstract}
    \end{frontmatter}\section{I}Body`): the reader stops at `\end{document}` with one Error, the body still lost (as before);
    a stop at the `\end` of an environment the keywords did not open would keep it; XS
  - THEOREMSPACECOUNTER — the counter of `\newtheorem{p q}{PQ}` is `p.q` (Perl's rename), so `\arabic{p q}` and
    `\setcounter{p q}{3}` find no counter (pdflatex prints the number); XS
  - ACKBEFOREBIBITEM — REVTeX `\acknowledgments` before the first `\bibitem` of `{thebibliography}` (pdflatex errs once)
    leaves an empty titled bibliography before the acknowledgements; XS

## Notes

- A theorem's `counter_for_type` entry is cleared by a declaration with its own counter only when the counter bears the
  theorem's name; a renamed counter (`main theorem` → `main.theorem`) keeps it, as Perl.
- REVTeX's `\acknowledgments` runs the kernel's heading-in-bibliography rule (OD #653) and closes the bibliography itself:
  the schema admits `ltx:acknowledgements` there, so nothing else would.
- The elsarticle keyword reader knows `\end` by meaning (`native::own_name`), and stops at `\end{document}` or the end of
  input with `Error:expected:\@keyword@cut`.

## Closes

- THEOREMNAMESPACE (v0.8.1) — guards `cross-references/theorem_name_with_space{,_amsthm,_thmtools}`
- BINDSMALL4 (v0.8.1) — guards `class-bindings/oup_unlist_items`, `index-bib/revtex_acknowledgments_{after,between}_bibitems`,
  `class-bindings/elsarticle_note_is_undefined`, `class-bindings/{elsarticle,cas}_ead_optional_is_a_switch`
