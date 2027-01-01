  - **SIunits loads only what SIunits.sty loads.** A table cell holding `}{` no longer errs, and a document's own `\cancel`,
    `\newcolumntype`, `\colorlet`, `\num` or `S` column is its own; they came from siunitx, which SIunits does not load. A
    document that asks for siunitx as well still gets all of it. crop, hvfloat and pdfcol load the colour package they need.
