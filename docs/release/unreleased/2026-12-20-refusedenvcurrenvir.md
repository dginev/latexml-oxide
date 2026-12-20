  - **A refused class environment's own commands work under a LaTeX 2.09 `\begin`.** A class that replaces `\begin`
    with 2.09's (rcdcom.sty) left its bibliography's `\volume`, `\page` and `\no` undefined; the open environments
    are now read from TeX's `\@currenvir` too, and the innermost one's definition wins, as in TeX.
