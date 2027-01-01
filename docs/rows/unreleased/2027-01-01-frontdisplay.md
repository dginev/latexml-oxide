## Rows

v0.8.2:

  - FRONTDISPLAYAUTHOR — a display in an author's name where the class sets the author in a paragraph (REVTeX, amsart,
    elsarticle, llncs, svjour, authblk, IEEEtran's journal style, JHEP): `\[x\]` is 1 Error and text (a display under amsmath;
    REVTeX's `\collaboration` too), `$$x$$` text in silence, an empty amsmath `\[ \]` a block in the name; 0.8.0 had the `\[`
    display. Every `ltx:creator` is digested as article's tabular cell, and only the class's binding can say otherwise
    (`set_in_a_paragraph`, queue_digest.rs); article's must stay so (1108.2918). So does a document's own `\@maketitle` with
    `{\@author\par}`. hep-th0303065; RED `sectioning-frontmatter/display_in_an_author_paragraph.tex`; 1
  - FRONTDISPLAYMINIPAGE — a display in a minipage in article's `\author` (legal: the box has a vertical mode of its own) is 1
    Error and text, since the emitter takes the name out of the minipage (emit.rs `\lx@frontmatter@item`) and it is digested
    as the cell's; 0.8.0 had the display. RED `sectioning-frontmatter/display_in_an_author_minipage.tex`; 1
  - FRONTDISPLAYCONF — a display in `\IEEEauthorblockA` of IEEEtran's `conference`, `peerreviewca` and `transmag` styles, a
    tabular cell (IEEEtran.cls:4816-4830): pdflatex 1 to 3 errors, ours none and a display, as 0.8.0. Cure: in
    those styles the text of `\IEEEauthorblockA` itself is no paragraph. Not `FIELD_IN_HBOX` for every `ltx:contact`: a `\thanks`
    becomes contacts too (`route_note`) and is a footnote, whose display stands
    (`sectioning-frontmatter/display_in_an_ieeetran_conference_thanks_CONTROL`); `set_in_a_paragraph` gets the entry's options
    (queue_digest.rs). None in 1,444 papers; 1
  - FRONTDISPLAYCHECK — "Frontmatter content check: … missing" for the word after a display in a `\thanks` of a block of two
    authors (`\author{A, B\thanks{F $$x=1$$ G}}`) or in elsarticle's `\tnotetext`, though the note holds it: the check glues
    "1" and "G" (observer/emitter/mod.rs reads a pubnote by `text_without_marks`, a name by `words_without_marks`). 0.8.0
    alike for `\[`; no paper seen; 1
  - FRONTDISPLAYSHORT — `\title[Images of B\[e\] stars]{…}` is 1 Error where TeX has none, the class never printing that short
    title; a running head is an `\hbox`, so no display is right either. 1011.3391; 1
  - ACMINSTDISPLAY — `$$x$$` in acmart's `\institution{…}` is plain text (pdflatex a display): the argument is digested in a
    text mode of its own, which the field's mark does not reach. 0.8.0 alike, papers not searched; 1
  - EMAILPREFIXSOURCE — REVTeX's `\email[one $$x=1$$ two]{…}` shows the formula's source in the contact's name, `\preprint` in
    the metadata. Papers not searched; 1

## Notes

- `\[words\]` in a title or a date prints the words as math letters, in TeX too ("ExtendedAbstract": 1603.00963, 1204.6096).
- A single `$$` in a title is 2 Errors now (pdflatex 4); it was silent. A display in elsarticle's `\ead` is a display where
  pdflatex's `\emailauthor` runs away.
