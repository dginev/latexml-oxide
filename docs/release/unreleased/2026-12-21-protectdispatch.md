  - **An accent of another font encoding in a moving argument no longer loses the document.** tipa's `\textpolhook{a}` or
    textalpha's Greek accents in `\bibitem[…]`, `\section`, `\caption` or `\typeout` expanded to themselves forever; they
    now wait there as LaTeX's do, and print where the argument is typeset.
