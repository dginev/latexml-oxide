  - **An undefined `\if…` command no longer swallows the rest of its file** when nothing after its first use closes it
    (an `\ifthenelse` or `\iftoggle` used without its package): it is reported as undefined and the text after it is
    kept, as TeX keeps it, instead of being skipped as a false conditional; so is one `\expandafter` expands. Where
    that first use is closed, the command is read as a false conditional from then on, as before.
