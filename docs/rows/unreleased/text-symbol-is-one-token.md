## Rows

- v0.8.1:
  - TEXTSYMSHAPE-DUPWARN — a text symbol in math inside a section title or a caption (`\section{A $\o$}`) now warns
    "invalid in math mode" twice: `\@inmathwarn` fires on both digestions (the title and its TOC copy), where pdflatex
    warns once unless it typesets a `\tableofcontents`/`\listoffigures`; in `align*` pdflatex warns twice and we warn
    once. The XML is unchanged. Probes `scratch_revTEXTSYMSHAPE/`; 1

## Notes

- TEXTSYMSHAPE-AA: `\AA`/`\aa` stay robust primitives where latex.ltx:564-565 defines macros (`\r A`): `\if\AA D` and `\protected@edef` differ from pdflatex; no witness.
- TEXTSYMSHAPE-IJ: on the no-dump branch only, `\i`/`\j` keep `\protect \i␣` (plain_base.rs), so `\if\i D` is true (pdflatex false).
- TEXTSYMSHAPE-OT1L: under OT1, `\L`/`\l` are `\DeclareTextCommand` composites (ot1enc.def:90-93); `\if\L D` differs from pdflatex.
- TEXTSYMSHAPE-STR: `\expandafter\string\o` prints `\@current@cmd` where pdflatex prints `\T1-cmd`; cosmetic.
- TEXTSYMSHAPE-OT1GLYPHS: under OT1, `\th`, `\TH`, `\dh`, `\ng`, `\dj` print where pdflatex errors (Perl the same).
- TEXTSYMSHAPE-NOEXPAND: `\MakeUppercase{\noexpand\o}` gives ø where pdflatex gives Ø (base the same).

## Closes

- MIDDLENAMESUBSTR
