## Rows

- v0.8.2:
  - CITEAYSEP — (CITEEMPTYKEY review r2) a hand-set natbib aysep outside `()[]{}<>,;` leaks into a key-less cite in the
    post XML, JATS, TEI and HTML: `\setcitestyle{aysep={:}}` then `\citep{}` gives "(: )", `\citep[see][p.~2]{}`
    "(see : , p.~2)" (pdflatex "()", "(see , p. 2)"; base matched in the post XML). No TeX Live style sets such an
    aysep. Fix: natbib's binding passes an empty aysep phrase when the key list is blank (natbib.sty prints it only
    inside its key loop); 1
  - CITEDELIMNOTE — (CITEEMPTYKEY review r2) a key-less cite whose note is only delimiters or equals a custom
    separator is emptied: `\citep[][;]{}`, `[][()]`, and `\citep[][and]{}` under `citesep={ and }` (pdflatex
    "(, ;)", "(, and)"; base kept them in the post XML). Fix in the binding, which knows whether a note was given; 1
  - CITEKERNELEMPTY — `\cite[p.~2]{}` prints "[, p. 2]" with no message; pdflatex prints "[?, p. 2]" and warns
    "Citation `' undefined"; `\cite{}` is empty where pdflatex prints "[?]"; 1

## Notes

- CITEEMPTYBIBLATEX: biblatex's key-less `\textcite[a][b]{}` keeps its notes, "(a , b)", where pdflatex prints
  "<empty citation>" (the charter's keep-the-authored-text rule; OD-1216).
- CITEEMPTYNUMBERS: numbers-mode `\citet{}` prints nothing where pdflatex prints a stray "]".
- CITEEMPTYSUPER: super-mode `\citep[see][p.~2]{}` gives "see  p. 2" with two spaces (HTML collapses them).
- CITEEMPTYSTAR: `\citep[][*]{}` gives "(, *)" where pdflatex prints "(*)", as base.
