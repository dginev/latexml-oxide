## Rows

- v0.8.1:
  - AMSREFSORDER — (AR5IVSINGLES-A review) amsrefs prints its `\bib` entries in source order, but our bibliography
    step sorts them, so citations show the wrong numbers: 2402.14969 (pdflatex Dieudonné [4], Cossec [5]; head swaps
    them, and every citation of the two); 1
- v0.8.2:
  - AMSREFSLABELS — amsrefs label styles are ignored: the package's `[alphabetic]`, a starred list's `labels=` and
    `prefix=` (pdflatex "[Doe00]", "[B2]"; ours "[1]", "[2]"); map them to the bibliography's citation style and add a
    label prefix to the HTML bibliography step (a medium batch with a census; 2402.14969 loads `[alphabetic]` and
    overrides it with `labels={numeric}`); 2

## Notes

- AMSREFSIFSTAR: the starred list's reader skips spaces before `*`, where amsgen's `\@ifstar` (amsart) does not:
  `[\resetbiblist{9}] *{prefix={B}}` gives pdflatex 1 error and "*prefix=B", ours reads the keys silently.
- AMSREFSNOERR: a blank line before `*`, or an unbraced key value, gives 0 errors where pdflatex errs.
- LLNCSITEMLABEL: `\label` after `\item[tag]` refers to the tag text, not the number (as the kernel's `\@thm`).
- LLNCSHEADSTOP: llncs class theorem heads lack the full stop pdflatex prints.
- SPRINGERTHM: svjour3, svmult and svproc bindings lack the same `\@Thm`/`\@spthm` family (no witness found).
