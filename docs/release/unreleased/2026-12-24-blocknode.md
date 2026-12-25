  - **Alignment and frames in figures.** A `\noindent` line in a figure's `{center}`, `{flushright}` or minipage keeps
    its alignment, frame and width, and its images keep the rows of the source.
  - **`\vspace` in a box.** In an `\hbox`, a `\mbox` or a TikZ node it adds no height, so the node is as tall as in
    the PDF.
  - **ascmac and arabtex.** An `{itembox}` keeps its title whatever its body begins with, the title's font stays its
    own, and `\setcode` inside `{arabtext}` switches the code of the text after it; both ended papers early.
