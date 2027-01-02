  - **Papers with `prbplug.sty` convert to the end**, equations, sections and references included: `\everydisplay` runs where TeX
    opens a display, not in a paper's own `{equation}` or `{displaymath}` that opens none, nor again in AMS-TeX's `\multline`. Under an
    `\everymath`, the signs of `\farcs` and `\fs` (aa, mnras) stay raised.
