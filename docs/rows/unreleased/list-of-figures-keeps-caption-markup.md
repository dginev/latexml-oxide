## Rows

- v0.8.1:
  - CITEEMPTYKEY — a natbib citation with an empty key drops whole, notes included, with no message:
    `\citep[see][p.~2]{}` gives "Text ." where pdflatex prints "(see , p. 2)" (Perl the same). Witness 2405.17989
    `chap1.tex:178` (`\citep[Courtesy:][NASA, public domain]{}`, in its captions and their list entries); 1
  - LOFANCHORNEST — a `\hypertarget` in a caption (or a section title) puts an `<a name>` inside the list-of-figures
    (or TOC) entry's link, and a browser ends the outer link there; no text is lost. Perl the same by construction
    (LaTeXML-inline-xhtml.xsl:286; ref-in-ref is already a span at :267). Fix: an `ltx:ref//ltx:anchor` template
    that emits a span, with an OD entry. Probe `scratch_revLOFCITE/a_inner.tex` figure 2; 1

## Notes

- HYPERLINKDANGLE: a `\hyperlink` to a `\hypertarget` in a caption dangles: the core gives the id `tg` to the hidden list-entry copy and `tga` to the visible caption (base the same).
- LOFSIBLINGS: `anchor_handler` (scan.rs, Perl Scan.pm:353), `note_handler` and the declaration description still store flattened text where Perl stores the cleaned copy; not probed.
- LOFFOOTNOTE: a `\protect\footnote` in a caption is dropped from its list entry (Perl carries it); the core's list copy has no note.
- LOFSUBNUM: a subcaption list entry is numbered "a " where Perl prints "(a) " (core side).
- LOFFLOATLISTOF: float.sty's `\listof{algo}{…}` makes no list, in Perl either.
- NAMEREFDOT: a `\nameref` keeps the title's final period, which nameref.sty:69-76 strips; Perl the same.

## Closes

- LOFCITE
