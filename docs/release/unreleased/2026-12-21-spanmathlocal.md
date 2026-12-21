  - **A local assignment in a spanned `\omit` cell of a math `array` lasts until the cell ends.** A `\span\omit` joins
    the next column to the cell's text box, as TeX keeps the cell's group, so pst-node's `\psspan n` spans n columns.
    Guard rows in `kernel-alignment/local_assignment_survives_span_in_math_cell.tex` and its siblings.
