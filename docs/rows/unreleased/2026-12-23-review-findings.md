## Rows

v0.8.1:

  - STDINREAD — [cli] `latexml_oxide - < t.tex` ends with `Error:missing_file:-` and an empty document (0.8.0 too); Perl's `latexml -` and
    `latexmlc -` convert standard input. With SITEDB2, the same file; 1

v0.8.2:

  - REVTEXARTICLE — [binding] moved here from v0.8.1: of eleven suspected papers one changes, 1601.00042 (ar5iv issue 221). Any class that
    never loads article (or book, IEEEtran, revtex4) but whose binding does answers `\@ifclassloaded{article}` with yes; 2
  - MATRIXCHECK — [binding] amsmath's `\matrix@check` (`amsmath_sty.rs`) refuses `cases`, `matrix` and `pmatrix` used by their original
    plain meanings, which it accepts (0902.0020); with ENVMATRIX; 1
  - MARGINCOLUMN — [layout] a page with notes in the margin keeps no column for them below 96rem: the note opens on demand; wider text
    beside a narrow note column is a design question for tufte and similar classes (issue 1027); 2
  - NOTENOID — [html] on the plain command line a `\marginpar` has no `xml:id`, so its note gets no button and opens only under a
    pointer; with the ar5iv profile every note has one; 1
  - CLIREFUSE — [cli] accepted here, refused by Perl (Config.pm:489-513, 550): `--split` without `--dest`, an unknown destination
    extension; checked although unused: `--splitnaming` and `--splitat` under `--nopost`; graphics stay on without a destination; 1
  - FRONTSECNUM — [numbering] a section in the front matter prints "0.1" in TeX (chapter 0), no number here; every book with sections
    before its first chapter; 1

LONG_TAIL:

  - ESPCRC2OPT — [binding] `espcrc2` as a `\documentstyle` option may be taken for article's page (hep-lat9709114; not rooted); 1
  - LUAIFABS — [engine] a compatibility line for LuaTeX (`\ifdefined\ifpdfabsnum\else\let\ifpdfabsnum\ifabsnum\fi` between fontspec
    and unicode-math) ends in a Fatal under our pdfTeX persona; no paper found; 1
  - RESIZENEG — [graphics] `\resizebox{!}{-1cm}{abc}` gives the wrong box; no paper found; 1

## Closes

  - REVTEXARTICLE (v0.8.1) — moves to v0.8.2: one paper changes

## Notes

- UNCLIPPEDWINDOW: 9 of the 11 PDF figures of 1804.03292 are blank from it; also 0708.2995 and hep-th0310124.
- CLIPOSTDEF: `--mathtex` and `--keepXMath` alone do not start post-processing either.
- CLIFORMATS: `--embed` loses to `--whatsout` and to a `.zip` destination in any order.
- CLIPATHPI: the worker's `--path` never reaches post-processing.
- LSPOPTS: a `--server` conversion writes its images into the working directory.
- `[english,persian]` on TeX Live 2025 gives no `xml:lang`; `lscape` with scrhack warns falsely "Cannot patch \landscape".
- 1201.0490: one Error, `\@editor` undefined (jmlr2e).
- 2209.06877 ends in a Fatal (27 Errors); cause not known.
- `\cref` with `capitalize` in siamart: 2510.26465.
- AMS-TeX without amsppt: `\proclaim` is undefined in TeX, here it acts as plain TeX's.
- calc's `(\ifa 3pt\relax\else 4pt\fi)*2` and `\afterassignment` before `\setlength` differ from TeX; no paper found.
