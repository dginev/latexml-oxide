  - **A listings or minted escape that leaves a group open no longer takes the line ends and paragraph breaks from
    the rest of the document; the colour and the csquotes errors remain (MINTEDESCVERBQUOTES)**: the escape's
    text is read with no line ends of its own instead of under a temporary `\endlinechar=-1`, which an open group
    (a csquotes `"` in an `escapeinside` escape) kept for the rest of the document. Line ends made no spaces, blank
    lines made no paragraph break, and every later minted listing lost its first line. Guards
    `perfect_kernel_batchlstescapeleak::*`.
