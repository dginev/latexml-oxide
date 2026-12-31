## Rows

v0.8.2:

  - BABELNOLANGTWICE — [diagnostics] a class that asks babel, as the main language, for one that does not exist
    (`\RequirePackage[english,nosuchlanguage]{babel}`) gets "Unknown option" and then "You haven't defined the language";
    pdflatex and the same line in the document only the first (0.8.0: 1). `babel_sty.rs` makes `\l@nosuchlanguage`
    itself, which no file defines, so `\@ifundefined` calls it free. Fix: that name counts as babel's. No paper seen; 1
  - GERMANBENGLISH — [bindings] `[english,germanb]{babel}`, from a class or the document, prints the English date and
    "Abstract" where pdflatex prints "31. Dezember 2026" and "Zusammenfassung" (0.8.0 the same): `german_sty.rs` aliases
    `\l@germanb` only, not `\captionsgermanb` and `\dategermanb`, which germanb.ldf:54-59 lets to German's at
    `\begin{document}`. 1010.4065 loads it; 1
  - BABELCLASSOPTIONMAIN — [bindings] `\documentclass[english,acadian]{article}\usepackage{babel}` (`swissgerman` alike) stays
    English, `\foreignlanguage` right; pdflatex prints French ("Résumé"; 0.8.0 the same). Under `ngerman` and `frenchb` it is right;
    the same options given to `\usepackage` too. Site to check: `babel_sty.rs` where `\opt@babel.sty` is empty; 1

  - HERMESRESUME — [content] `hermes-journal.cls`'s own `\maketitle` prints `\resume{…}`, `\motscles{…}` and `\keywords{…}`; ours
    keeps the English `\abstract{…}` only, so the French abstract and both keyword lines are lost (0.8.0 the same). The kept one is
    named "Résumé" for the PDF's "ABSTRACT.". Witnesses 1602.06136, 2004.06080; 2

LONG_TAIL:

  - BABELPROVIDEMAINLANG — [bindings] `\babelprovide[import,main]{acadian}` (`ngerman` alike): the words are French, but
    the document says `xml:lang="en"` and each paragraph carries the language (0.8.0 the same); 1
  - IAFABSTRACTWORD — [bindings] iaf.cls:87 prints "Abstract" literally under `[frenchb]`, ours "Résumé" from
    `\abstractname`, as on 0.8.0, so an English abstract is headed "Résumé" (1209.5664, 1305.1060, 1401.4144); 3
  - PACKAGEBINDINGEXTRA — [bindings] a name the binding of a package the document loads adds does not yield to the document:
    `\usepackage[english,french]{babel}\providecommand{\xspace}{XS}` prints a space for pdflatex's "XS" (`french_ldf.rs`
    loads xspace.sty, french.ldf does not). From a class it is right (OD 1571 covers the class's bindings only). No
    paper seen; 1

  - CLASSNAMEINBRANCH — [loader] over elsarticle a document's `\newcommand{\volume}` is dropped in silence where a package its
    class names literally has `\volume` only in a false branch (TeX "ADDR(Rome)", ours and 0.8.0 "Rome"); and a raw package's own
    `\newcommand{\volume}` is refused by our lock (TeX "PKG(Rome)", ours "ADDR(Rome)"). No paper seen; 1

## Notes

- LOADFILES: first bad merge pull request 1553 (OD 1571).
- The headings of `[english,frenchb]` are French, as on 0.8.0 and as `french_ldf.rs` says on purpose. TeX Live 2025 prints
  English ones: its `frenchb.ldf` (babel-french 3.7a, May 2025) no longer reads french.ldf. The papers' own PDFs are French:
  "Références" in 1107.1992, 1209.5664 and 1505.06324, "Résumé" in 0705.2938.
- If TeX Live drops `frenchb.ldf` (it warns that it may), no file defines `\l@frenchb` and the Error of a class's
  `[frenchb]` is back, as pdflatex will then have one.

## Closes

- LOADFILES, its language part (`\CurrentOption` is CURROPTION's) — a file a raw file asks for while a class loads joins the code
  read for the class, with the packages' question narrowed to what TeX defines as it reads (`additions.rs`
  `note_read_for_class`, `defines_now`; OD 1571). 34 papers from 1 Error to 0, eight of them with French headings of the PDF back
  (0705.2938, 1107.1992, 1505.06324). Guards: the rows of `loader/class_reads_a_language_file_by_a_computed_name`,
  `class_reads_a_language_file_through_another`, `class_hook_reads_a_language_file`,
  `class_language_file_keeps_its_commands`, `class_loads_packages_by_its_own_command`; controls
  `class_language_leaves_other_names_free_CONTROL`, `class_package_leaves_a_name_undefined_CONTROL`; the unit test `binding::additions::tests::a_mention_is_no_definition`.
