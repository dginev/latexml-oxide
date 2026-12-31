## Rows

Under v0.8.2:

  - SUBFLOATINDRAWING — a sub-float that shows something, in a drawing: `\matrix{\node{\begin{subfigure}{2cm}A\caption{One}
    \end{subfigure}};\\};` (also `\subfloat`, `\subcaptionbox`, a node with `\\` and `align`) puts the cells' `svg:g` in an
    `ltx:block`, 2-3 Errors and nothing drawn; in a plain node, a groupplot node, a `ylabel` or a `\put` the panel leaves
    the drawing, which stays empty (0 Errors, 0.8.0 alike; Perl 2 Errors on the matrix). A shown sub-float belongs inside
    its own cell. `\subcaption` in a `text width` node: `\ref` prints 1 for 1a. Phantoms in a node or a cell are done
    (`captions-floats/phantom_subcaptions_in_the_cells_of_a_tikz_matrix`); 3
  - PICTUREBODYREFNUM — a counter stepped in a TikZ picture's body, outside a node, has an empty number: in
    `\begin{tikzpicture}\phantomsubcaption\label{a}\node{X};\end{tikzpicture}` the panel has no `refnum` and `\ref{a}`
    prints 1 for 1a (also `\subcaptionlistentry`, `\captionlistentry`, a pgfplots `axis`, a `scope`, and
    `\refstepcounter{equation}\label{e}`), 0 Errors, 0.8.0 alike. The tags are digested under pgf's `\nullfont`, which drops
    text; not that alone (`{\nullfont\phantomsubcaption…}` outside a picture is right). Witness 2404.12080 Fig. 3; 2
  - PHANTOMNOFLOAT — two phantoms in a drawing in a `center` or `\marginpar` with `\captionsetup{type=figure}`: the first label
    goes to the picture, the second to the document without a number (pdflatex 1a, 1b); 1
  - PHANTOMSINSUBFIGURE — several `\phantomsubcaption\label`s in one `{subfigure}`: every label names the panel's last
    number ("1c, 1c, 1c"; pdflatex 1a, 1b, 1c; 0.8.0 alike), the residual of KNOWN_PERL_ERRORS #386. Witnesses 1910.12692,
    2307.12991, 2608.26734 (12c three times), 2605.28276; 2
  - CAPTION3OWNNAMES — `[caption=false]{subfig}` and floatrow load caption3 only, but every command of caption.sty exists
    here: a document's own `\phantomcaption`, `\captionof` or `\nextfloat` is refused with an Info, its words are lost and
    the figure numbers shift (Figure 3 for 1; pdflatex keeps the document's; 0.8.0 alike; in none of 1204 papers read). `\captionwidth` and
    `\captionindent` are not caption.sty's at all; 2

## Notes

- A `\phantomcaption` of the figure's own type before its `\caption` (Figure 1, then 2 in the PDF): the label of the first prints 2, two main captions in one float (KNOWN_PERL_ERRORS #396).
- `\subref` prints "(1a)" for "(a)" in the drawings of 1701.04375 and 2002.00813: repro `captions-floats/subref_prints_the_letter`.
- floatrow's `{subfloatrow}` without subcaption: `\ref` to a panel prints the main counter (3 where the PDF has 1 and 2), as in 0.8.0.

## Closes

- PHANTOMSUBFIG — the cells of a drawing with a `\phantomsubcaption` are drawn, a minipage with one is its panel, and a
  paper's own `\phantomsubcaption` is the paper's when subcaption is not loaded. The row's 2102.05067 (floatrow after a
  repeated `\usepackage{caption}`) is another cause, batch LOADFILES.
- SUBCAPLIST — `\subcaptionlistentry` and `\subcaptiontext` are bound, and a sub-caption's
  `\captionlistentry` numbers its panel as `\phantomcaption` does, in the text and in a node (not in a picture's body: row
  PICTUREBODYREFNUM) (`captions-floats/subcaptiontext_and_subcaptionlistentry`).
