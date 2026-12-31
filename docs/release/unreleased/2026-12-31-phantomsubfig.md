  - **A TikZ drawing whose cells or nodes hold a `\phantomsubcaption` is drawn again**, and `\ref` to a panel marked in a minipage or
    a box prints its letter (1a, not 1). A paper's own `\phantomsubcaption` no longer shifts the figure numbers, and `hvfloat`
    brings `{subfigure}` with it.
