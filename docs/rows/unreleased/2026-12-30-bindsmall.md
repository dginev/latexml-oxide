## Rows

v0.8.2:

  - EADURLLIST — elsarticle and cas-dc print every `\ead[…]{…}` under "URL:", also `\ead[email]{x@y}`, `\ead[]{x@y}` and
    `\ead[label1]{x@y}`; ours are e-mails when the switch says so or the address is one (old elsart's reading, and what a
    reader expects): decide whether to follow the PDF's list; repro `class-bindings/elsarticle_ead_optional_is_a_switch`; 1
  - THEOREMSPACECOUNTER — the counter of `\newtheorem{main theorem}{…}` is `main.theorem` (Perl's rename), so
    `\setcounter{main theorem}{7}`, `\addtocounter`, `\arabic` and `\value` with the spaced name find no counter (2
    Warnings; the next theorem is "4" where pdflatex prints "8"): the counter API applies the same rename; 1
  - URLNOSCHEME — `\ead[url]{www.x.org}` gives a relative `href="www.x.org"` (before this batch too); 1
  - KEYWORDINNERENV — an environment that reads its own body inside elsarticle's `{keyword}` (environ's `\NewEnviron`,
    `comment`'s `\excludecomment`): 1-2 Errors and a keyword lost or leaked where pdflatex is clean; fix with
    KEYWORDNOEND (the reader must step over inner environments); 1
  - CREFSIBLINGNAME — `\crefname{main theorem}{Main Thm}{…}` then `\cref` to a theorem that shares that counter
    (`\newtheorem{b c}[main theorem]{BC}`): pdflatex prints "Main Thm 2", ours "BC 2"; not checked whether names
    without a space do the same; 1

LONG_TAIL:

  - ELSARTNOTEBIB — old elsart's `\note{…}` is an `ltx:note` (`elsart_support_sty.rs`); in elsart.cls v2.18 `\note` is
    `\item[]` of the bibliography, with no argument, and `\begin{note}` is its `\newtheorem{note}{Note}` (ours: an
    `ltx:note` that swallows the body's first letter); needs witnesses (`class-bindings/elsart_note_stays_a_note_CONTROL`); XS
  - ACKINBIB-OTHERS — acknowledgements written inside `{thebibliography}` end the bibliography only under REVTeX;
    acmart, quantumarticle, achemso and jmlr also begin theirs with a `\section*` (26 other bindings not surveyed: their
    classes are not on the host); XS
  - KEYWORDNOEND — elsarticle `\begin{keyword}` with no `\end{keyword}` (`…\begin{keyword}Category theory.\end{abstract}
    \end{frontmatter}\section{I}Body`): the reader stops at `\end{document}` with one Error, the body still lost (as before);
    a stop at the `\end` of an environment the keywords did not open would keep it; XS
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
