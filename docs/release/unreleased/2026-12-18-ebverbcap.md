  - **A biblatex `.bbl` verbatim field is read raw, as biblatex reads it, and a caption's list copy reads nothing after
    it.** A doi holding `\{_}` no longer errs, a url keeps what follows a `%`, a split url is joined; and
    `\caption\textbf{…}` under caption.sty no longer errs from its list copy, which LaTeX only writes.
