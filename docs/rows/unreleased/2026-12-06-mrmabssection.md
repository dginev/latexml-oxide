## Rows

v0.8.1:

  - MRMABSSECTION — MRM's `\abstract[Summary]{… \section{Purpose} …}`: 3 Errors `malformed:ltx:section`, the template's
    sections nested in the abstract, the body numbered from 5 (MRM.cls:1573-1589); 2506.14995, 2202.01479, 2409.04353,
    2511.23135, 2608.27212; 5

## Notes

- MRMCORRESEMAIL: `\corres{Ann Able \email{ann@a.org}}` under MRM gives 1 Warning `unexpected:frontmatter` (the address
  counted against the author block; base the same).
- WILEYABSSECTION: a WileyNJD-v2 abstract holding `\section{…}` (no `\@abssection` there) still nests sections, 3
  Errors (KNOWN_PERL_ERRORS #979's shape; base the same; no copy for pdflatex).
- MRMABSLABEL: `\label{s:purp}` after an MRM abstract's `\section{Purpose}` shows `LABEL:s:purp` in the HTML and warns
  `expected:ids`; pdflatex's `\ref` prints nothing (base the same).
- MRMABSLETCOMMENT: a copy's `\let\section%` / `%note` / `\@abssection` is not read as the `\let` (3 Errors, as base;
  pdflatex 0); RED repro `class_abstract/mrm_let_comment_line/`.
- MRMABSUSETIME: under a copy the loader refuses, the class's macros come only at `\abstract`: a grouped redefinition
  then, or none at all, leaves `\@@abssection` undefined (1 Error; pdflatex 0).

## Closes

- MRMABSSECTION: MRM's binding reads `\abstract` under the class's `\let\section\@abssection`, its heading the name (OD
  #1257; guards `perfect_kernel_batchmrmabssection::*`, repros `class_abstract/mrm_*`); the five witnesses 3 → 0 Errors.
- MRMABSCOPYUNREAD: an MRM copy the loader does not read left `\@abssection` undefined; the binding defines the class's
  three when `\abstract` runs, each globally and only while undefined (OD #1257; guard rows
  `mrm_abstract_section_refused_copy`, `mrm_abstract_grouped`, `mrm_abstract_paper_abssection`).
