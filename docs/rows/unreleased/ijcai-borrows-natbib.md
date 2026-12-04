## Rows

- v0.8.1:
  - IJCAICITEFORM — ijcai's `\cite`/`\shortcite` come from the borrowed natbib, so they print natbib's textual forms
    where IJCAI's styles print `[Author, Year]`/`[Year]`; and `\citet`/`\citep` stay locked during the borrow, so a
    document's own definitions are refused (pdflatex accepts them). Fix: IJCAI's forms (`\bibpunct{[}{]}…`,
    `\cite`→`\citep`, `\shortcite`→`\citeyearpar`), then unlock; an OD entry and an A/B over the ijcai population.
    Witnesses 2107.13646, 2505.14566, 2002.10610; 1
  - IJCAINATBIBRESET (RED) — natbib's `\reset@natbib@cites` re-installs its `\citename` at every `\bibitem` while ijcai
    borrows natbib, so a document's own `\citename` inside a bibliography entry errs (2 errors; pdflatex 0). Repro
    `package-bindings/ijcai_document_citename_inside_a_bibitem.tex`; theapa_sty.rs:100-104 has the same family
    (1708.02153); 1

## Notes

- NATBIBBORROWFAMILY: 36 bindings load natbib with `RequirePackage!` where the real file may not (cvpr, sv_support,
  aa, aipproc, …); each could borrow and claim as ijcai now does, after a census ranks them.
- IJCAIBIBNAME: `\newcommand{\bibname}` is refused on base and head alike, where pdflatex accepts it under article;
  pre-existing, not natbib's.
- IJCAINATBIBFLAG: `\@ifpackageloaded{natbib}` is now false for every ijcai paper, as with the real styles; raw
  multibib is byte-identical, apacite/theapa take their no-natbib branch.

## Closes

- IJCAICITENAME (ar5iv issue 249)
