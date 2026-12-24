# Rows whose batch is merged, 2026-12-24

What each batch left is in its own fragment.

## Rows

v0.8.2:

  - BSTTEXT — [bib] stage 2 of the `.bst` interpreter: the style's own text, with no-ink macros that carry each `.bib` field
    and person into the markup (LaTeXML pull request 1955; DG 2026-12-24); 5
  - BLXNOBST — [bib] harvard.sty has no binding: its papers with a `.bib` and no `.bbl` show an empty list and `?` for every
    citation; multibib's `\citesup` and `\citemain` lists are not kept apart (red files in BIBALPHA's set); 2

LONG_TAIL:

  - CENTREDPICTURE — [css] a centred picture alone in a `p{}` cell, or two pictures on one centred line of a minipage, stand
    at the left under LaTeXML.css; a display formula in a `text width` node pushes the text below it out of the frame; 1

## Closes

  - FATNEST1 (merged, #1543)
  - FATNEST2 (merged, #1519)
  - MATHSAMPLE (merged, #1515)
  - CLASSTITLES (merged, #1518)
  - POSTIMG (merged, #1546)
