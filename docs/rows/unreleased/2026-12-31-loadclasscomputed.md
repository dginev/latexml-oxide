## Rows

v0.8.2:

  - UNKNOWNBASEOWNNAME — [bindings] under a class whose base class the scan cannot name, no pool name is LaTeXML's
    alone, so a document's own `\newcommand` of a name our binding has is refused silently, as on 0.8.0. Confirmed under
    standalone, ctexart, scrarticle, tudscrartcl, powersem and tudscrdoc: `\documentclass{standalone}` + `\newcommand{\bibname}{Own bibname}`
    … `\bibname.` prints "Bibliography." (pdflatex "Own bibname.", 0 `!`; before LOADCLASSCOMPUTED "Own bibname.").
    Unaffected: scrartcl, scrbook, scrreprt, scrreport, ctexbook, memoir, and every `\renewcommand`. About 84 of TeX Live
    2025's 655 `tex/latex` classes are of the kind. Fix: resolve "not known" from the base classes actually loaded at run
    time (`note_base_class`). No paper seen: 0 of 62 converted change; 1
  - LOADCLASSNOTALOAD — [bindings] a `\LoadClass` that is only named, where the scan does not see it, still makes a
    literal-base class "not known" (the cost of UNKNOWNBASEOWNNAME): in the text of a command not named like a message
    command (a class's own `\lx@complain{do not \LoadClass twice}`, `\detokenize{\LoadClass}`), and in a branch another
    conditional than a literal `\iffalse` skips (`\iftrue\else\LoadClass{\lx@nobase}\fi`). A `\noexpand\LoadClass` or
    `\protect\LoadClass` outside a message stays a load on purpose (the macro built runs it). No TeX Live class and no
    paper seen; 1
  - LOADCLASSREADASNAMED — [bindings] the reverse: a literal `\LoadClass{article}` that TeX runs is taken as only named
    after `\ifx…\iffalse` or `\unless\iffalse`, or as the argument of a macro named like a message command
    (`\def\onwarning#1{#1}\onwarning{\LoadClass{article}}`), so article's names count as LaTeXML's alone and mdwlist
    under such a class gives 1 Error (`undefined:\me@err`; pdflatex 0 `!`, 0 Errors before LOADCLASSCOMPUTED). Fix:
    `files_read` lets `only_named()` silence a load by a macro or of no known name, never a literal one. None in the
    5,174 class files of papers that load a class, nor in TeX Live 2025; 1
  - CTEXARTCHAPTERNAME — [bindings] `\documentclass[fontset=none]{ctexart}` + `\newcommand{\chaptername}{Own}` …
    `\chaptername.` prints "Chapter." (pdflatex "Own.", 0 `!`); before and after LOADCLASSCOMPUTED alike. No paper seen; 1
  - LOADCLASSLITERALMISSING — [bindings] a literal `\LoadClass{name}` whose file is neither installed nor shipped is
    skipped and the class's code still counts as all known (`files_read`); a macro's value of that kind (hcletter.cls:106
    `scrlettr`) leaves it unknown. No paper seen; 1

## Notes

- LOADCLASSCOMPUTED is a regression of pull request 1553 (OD 1571); 0.8.0 has no such Error.
- Reach, TeX Live 2025 `tex/latex` (655 classes): 23 classes now have a base class followed through a macro (emulateapj:
  revtex4-1 and revtex4; tufte-handout: article; tufte-book: book; nlctdoc: six; proposal and reporting: report and
  article); about 84 have a base class not known, by their own `\LoadClass` or that of a base they load (ctexbook,
  standalone, minimart, scrletter).
- Under emulateapj the names of revtex4-1 and revtex4 stop being LaTeXML's alone, as under a literal
  `\documentclass{revtex4-1}` (`kit/class_names.py emulateapj`: names pdflatex defines that `\@ifundefined` called
  undefined 377 -> 1; names of ours pdflatex lacks that yield to the document 1,465 -> 684): `\renewenvironment{quote}` keeps our `quote` element there too, and a `.bbl`'s
  `\providecommand\doibase` under a paper's emulateapj derivative keeps the binding's resolver (2411.07509).
- A `\LoadClass` only named is no load (`Structure::only_named`): the argument of `\string`, `\meaning` or `\show`, the
  name a `\newcommand`-like definer defines, the text of a message command or of `\DoNotIndex` (combine.cls:214,
  scrfontsizes.sty:96, koma-script-source-doc.cls), and a literal `\iffalse`'s branch that its own `\else` or `\fi` ends.
- An alternative base class holds its names too: with `\def\lxb{article}\DeclareOption{book}{\def\lxb{book}}` …
  `\LoadClass{\lxb}` and no option given, book's names are not LaTeXML's alone ("may read"), so a document's
  `\newcommand{\bibname}` is refused there (pdflatex takes it); the same for a value redefined before the load.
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
  `class-bindings/named_load_class_is_no_load`,
  `class-bindings/computed_base_class_names_are_defined`, `unknown_base_class_names_are_defined`,
  `mdwlist_compact_description_under_emulateapj`, `mdwlist_compact_description_under_tufte_handout`; controls
  `emulateapj_document_redefines_base_names_CONTROL`, `article_document_defines_bibname_CONTROL`.
