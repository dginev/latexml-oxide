  - **beamer skips another mode's lines, and the `handout` and `trans` options set the mode**: a `\mode<article>`
    without a braced body (also with its `<article>` on the next line, and the old `\article`, `\presentation` and
    `\common` switches) now skips the source lines up to a line that is just `\mode` (or `\mode*`, one of those
    switches, or `\begin{document}`/`\end{document}`), as beamer does. A theme's block for another mode no longer runs
    in a presentation: beamer-theme-albi 2.0 no longer gives "Command '\Albiotherlogoslist' already defined". The class
    options `handout` and `trans` set the mode that `\mode<…>`, `\only<…>` and `\alt<…>` are read for, as beamer reads
    them. Under `[handout]`, a `\mode<handout>` block is kept and a `\mode<beamer>` one skipped, and
    `\alt<handout>{a}{b}` gives `a`. `\only<handout:0>{…}` now hides its text only under `[handout]`, and `\only<0>{…}`
    hides it in a presentation. An unknown theme option is dropped without a warning, as in beamer.
