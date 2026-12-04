## Rows

- v0.8.1:
  - DTORDINALFC — `\usepackage{datetime}\usepackage{fmtcount}` prints one fmtcount Warning ("\ordinal already defined
    use \FCordinal instead") pdflatex does not, since datetime.sty:44 has already loaded fmtcount; datetime's fallback
    `\ordinalnum` also hides fmtcount's, so `\ordinal{section}[f]` prints "3rd[f]" (base the same). Fix: define the
    fallbacks only when fmtcount is not loaded, and undo them in a `package/fmtcount/before` hook (TL 2020+, test
    `\AddToHook`). Probe `scratch_revBINDS3r2/r08_hook.tex`; 1 of 221 census datetime papers; 1
  - BLXOWNCITET — under biblatex without natbib, a document's own `\newcommand{\citet}` prints "( )" with no message
    where pdflatex prints the document's text; the binding's `\citet` is locked. No witness; 1
  - BLXCITEALIAS — `\defcitealias`, `\citetalias`, `\citepalias` (blx-natbib.def:57-80) are undefined under
    `natbib=true`. Not probed on the corpus; 1
- v0.8.2:
  - EMOJICP — sweep the symbol tables for other default-emoji code points (emoji-data.txt) that need U+FE0E, as
    `\medcirc`/`\medbullet` now carry; 1

## Notes

- BINDS3-NEWCMD: `\newcommand` over a binding's math symbol (or `\ordinal` after datetime) is ignored with an Info
  where LaTeX errs "already defined"; Perl the same (latex_constructs.pool.ltxml:2525-2531).
- BINDS3-PREFIXOP: `x_0 : \medcirc X` leaves one formula unparsed (2307.09497): TeX's rule that turns a binary operator
  into an ordinary symbol after a relation is missing for every operator (math parked).
- BINDS3-NATBIBTRUE: under `natbib=true`, a preamble `\providecommand{\Citep}` or `\newcommand{\Citet}` wins in ours
  where blx-natbib.def defines it at load time; base the same.

## Closes

- AR5IVOPEN items 218, 369 (`\medcirc`), 373 (capitalised natbib cites); REGTAIL's `\ordinal` item; OPEN_ROWS BIB-2
