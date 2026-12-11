  - **Pictures in a document that loads `fullpage` are drawn at fullpage's text width**: inside a `tikzpicture`,
    `pgfpicture` or `tcolorbox`, `\textwidth` and `\linewidth` are the page less fullpage's margins (1in, or 1.5cm with
    the `cm` option; 469.75pt for an 11pt article on letter paper), as `geometry`'s already were. An image sized
    `width=\textwidth` in a TikZ node now has the PDF's size, so notes and arrows placed over it in centimetres land
    where the PDF draws them. The running text keeps the class's width. When both `geometry` and `fullpage` are loaded,
    the last page assignment sets the page: the package loaded last, or a later `\geometry` or `\newgeometry`. In two
    columns, fullpage sets the picture's `\textwidth` and leaves the column's widths as they were.
