  - **A refused class environment's own commands work under a LaTeX 2.09 `\begin`.** A class that replaces `\begin`
    with 2.09's (rcdcom.sty) left its bibliography's `\volume`, `\page` and `\no` undefined (4-5 errors per paper); the
    open environments are now read from TeX's `\@currenvir` too.
