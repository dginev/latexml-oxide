## Rows

v0.8.2:

  - UNKNOWNBASEOWNNAME — [bindings] under a class whose base class the scan cannot name (85 of TeX Live 2025's 655
    `tex/latex` classes: standalone, subfiles, the ctex and scrarticle families, cweb, combine, jmlrbook) no pool name is
    LaTeXML's alone, so a document's own definition of one is refused silently, as on 0.8.0. Minimal, with a class that
    is `\def\lx@load#1{\LoadClass{#1}}\lx@load{article}`: `\newcommand{\bibname}{Own bibname}` … `\bibname` prints
    "Bibliography" (pdflatex "Own bibname", 0 `!`; before LOADCLASSCOMPUTED "Own bibname"). A class our engine reads raw
    could record its base at run time (`note_base_class`). No paper seen: 0 of 20 standalone and subfiles papers change; 1
  - LOADCLASSLITERALMISSING — [bindings] a literal `\LoadClass{name}` whose file is neither installed nor shipped is
    skipped and the class's code still counts as all known (`files_read`); a macro's value of that kind (hcletter.cls:106
    `scrlettr`) leaves it unknown. No paper seen; 1

## Notes

- LOADCLASSCOMPUTED is a regression of pull request 1553 (OD 1571); 0.8.0 has no such Error.
- Reach, TeX Live 2025 `tex/latex` (655 classes): 23 classes now have a base class followed through a macro (emulateapj:
  revtex4-1 and revtex4; tufte-handout: article; tufte-book: book; nlctdoc: six; proposal and reporting: report and
  article); 85 have a base class not known, by their own `\LoadClass` or that of a base they load (ctexbook,
  standalone, minimart, scrletter).
- Under emulateapj the names of revtex4-1 and revtex4 stop being LaTeXML's alone, as under a literal
  `\documentclass{revtex4-1}` (`kit/class_names.py emulateapj`: names pdflatex defines that `\@ifundefined` called
  undefined 377 -> 1; names of ours pdflatex lacks that yield to the document 1,465 -> 684): `\renewenvironment{quote}` keeps our `quote` element there too, and a `.bbl`'s
  `\providecommand\doibase` under a paper's emulateapj derivative keeps the binding's resolver (2411.07509).
- Not seen by the scan: a base class named by `\csname`, by an argument or by an `\expandafter` chain, a value set by
  a setter that is no `\def`-like definer (`\tl_set:Nn`, `\define@cmdkey`), by a document or by a file not read: each is
  "not known". An `\input` by a macro is not followed; a package by a macro only where its load is recorded.
- The study's 129 pdflatex errors under tufte-handout did not reproduce: `mdwlist_compact_description_under_tufte_handout`
  is 0 `!` in TeX Live 2025.

## Closes

- LOADCLASSCOMPUTED — the scan for names only LaTeXML has (`latexml_core/src/binding/additions.rs`) reads a base class
  named by a macro: `\LoadClass[…]{\@revtex@cls}` is followed for every literal value the class's files give the macro,
  whichever file has the loader (tufte-common.def:250, the name from tufte-handout.cls:7), each as a file TeX may read.
  Any other `\LoadClass` or `\LoadClassWithOptions` (an argument, `\expandafter`, `\csname`, a `\let` copy), a value that
  is no literal name, no value, or a value naming no file leaves the class as one whose file is not found: no pool name
  is LaTeXML's alone. Packages and `\input`s by a computed name leave the answer as it was (article.cls:113).
  Witnesses 1106.5509, 2108.13418, 1512.05471: 39 of 39 papers with `undefined:\me@err` (mdwlist.sty:117) are 0 Errors,
  no word changed. Guards: `additions::tests::a_base_class_named_by_a_macro_is_read_or_unknown` and the rows of
  `class-bindings/computed_base_class_names_are_defined`, `unknown_base_class_names_are_defined`,
  `mdwlist_compact_description_under_emulateapj`, `mdwlist_compact_description_under_tufte_handout`; controls
  `emulateapj_document_redefines_base_names_CONTROL`, `article_document_defines_bibname_CONTROL`.
