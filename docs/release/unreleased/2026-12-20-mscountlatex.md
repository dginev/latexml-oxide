  - **A LaTeX document has no plain `\mscount`, as in latex.ltx.** pst-circ's raw pst-node `\psspan` spans its
    columns instead of looping to "Too many errors"; plain, LaTeX 2.09 and AMS-TeX documents keep their `\mscount` and
    `\+`. Two registers at one address are `\ifx`-equal, as in TeX.
