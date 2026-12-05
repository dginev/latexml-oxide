## Rows

- v0.8.2:
  - BLXALIASPUNCT — under `natbib=true`, `\citetalias[see][p.~2]{k}` prints "see Paper I, p. 2" and
    `\citepalias[p.~3]{k}` "(Paper I, p. 3)"; pdflatex prints "seePaper I, p. 2" and "(Paper Ip. 3)" (the alias is
    printed outside biblatex's punctuation tracker, blx-natbib.def:66-80). Content equal; decide whether to mirror; 1
  - BLXTEXTCITEALPHALABEL — under `style=alphabetic`, `\textcite{k}` / `natbib=true` `\citet{k}` print an empty
    label, "Adams []", where pdflatex prints "Adams [Ada01]" (`.bib` and `.bbl` routes; the `Number` slot of
    `show="Authors Phrase1NumberPhrase2"` finds no alphabetic label in post, suspected). Content loss, pre-existing;
    rank above the punctuation rows; 1
  - BLXCITETMULTI — a textual citation's final conjunction (biblatex.def:115-121 `\textcitedelim`): `\textcite{k,m}`,
    `\citet{k,m}`, `\textcites{k}{m}` in every style print "Adams [1], Brown [2]" where pdflatex prints "Adams [1] and
    Brown [2]", and ", and" before the last of three or more. The non-final "," is given (repros
    `index-bib/biblatex_textcitedelim_alphabetic.tex`, `biblatex_textcites_authoryear.tex`); the "and" needs a
    final-separator attribute the post processor does not have. Also the verbose styles' ";" case (biblatex.def:115-121
    switches to ";" when the language has `\finalandsemicolon` and a cited name list has more than two names):
    `\textcite{q,m,n}` under verbose, q with three authors, pdflatex "Evans, Fox, and Gold; Brown and Dean; and Cole",
    ours ",". Pre-existing; 1
  - BLXMISSINGONCE — the `missing_entry` Warning is emitted once per `\printbibliography` (three lists, three
    Warnings); biblatex warns once, at the read (confirmed: pdflatex's log has one "could not be found" warning for
    three lists); 1
  - BLXTEXTCITESNONAY — under numeric or alphabetic, `\textcites{k}{m}{n}` prints "[1, 2, 3]" without the names;
    pdflatex prints "Adams [1], Brown and Dean [2], and Cole [3]". Content loss, pre-existing; 1
  - BLXMAXCITENAMES — under authoryear a three-author `\textcite` prints "Evans et al. (2004)" where pdflatex prints
    "Evans, Fox, and Gold (2004)" (maxcitenames). Content loss, pre-existing; 1
  - BLXDELIMFMTUSE — a document's `\DeclareDelimFormat` for `nameyeardelim`, `finalnamedelim` or `postnotedelim` is
    now defined but never printed: pdflatex "Brown & Dean, 2002: p. 3", ours "Brown and Dean, 2002, p. 3".
    Pre-existing; 1
  - BLXCHICAGOAD — `style=chicago-authordate` renders numeric labels "[1; 2]" where pdflatex prints "Adams; Brown and
    Dean". Pre-existing; 1

## Notes

- BLXMCDBBX: a `\multicitedelim` defined in a native style's `.bbx`, or in a `.def`/`.sty` the binding replaces
  (biblatex-archaeology's rgk-*/rgzm-* `.bbx`, biblatex-ms.def, hgbbib.sty), is never read: those files are not loaded,
  and the `.cbx` chain reader reads only `.cbx` files. A raw-loaded file's definition is read at `\begin{document}`
  (chicago-notes.cbx:7740 `\addsemicolon\addspace`).
- BLXTEXTDELIMDOC: a document's own `\textcitedelim` is not read (its biblatex.def body names both `\addsemicolon` and
  `\addcomma` under `\iftextcitepunct`, which the `\multicitedelim` reader cannot decide). Not probed on the corpus.
- AR5IVOPEN: the "listofitems (365 Errors)" cluster is the biblatex binding's document-wide `\true`/`\false`
  (OD #1231), not listofitems. 1811.01740 now gives 36 Errors, no Fatal, all in pdflatex's own error set
  (`\StrChar` without xstring, 148 `!` and a fatal in pdflatex): struck from the cluster.
- RENEWUNDEF: `\renewcommand{\true}{T}` with `\true` undefined (now so under biblatex, as in pdflatex) gives 0
  Errors where pdflatex has 1 ("Command \true undefined"); the kernel's `\renewcommand` never errs on an undefined
  command (`\renewcommand{\foo}{x}` alone the same). Pre-existing.
- BLXBBLLVERB: biblatex.sty:9022-9023 also names `\lverb`/`\endlverb` for the `.bbl` read; the binding defines
  neither. Not probed on the corpus.
- BLXALIASLOC: the "No alias for entry" Warning is located "at Anonymous String" (the alias text is digested from
  the bibref's token list; the logger takes the innermost mouth, `gullet::get_source_location` would give the
  document line) and ends in spaces, as every kernel `\PackageWarning` (its blanked "on input line"). Kernel-wide.

## Closes

- BLXCITEALIAS (`index-bib/biblatex_natbib_citealias.tex`)
- BLXMCDDOC, a document's own `\multicitedelim` (`index-bib/biblatex_multicitedelim_document.tex`,
  `biblatex_multicitedelim_declaredelimformat.tex`)
