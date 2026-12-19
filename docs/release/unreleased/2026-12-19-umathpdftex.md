  - **pdfTeX's engine probes no longer find XeTeX's math-code primitives.** `\Umathcode`, `\Umathcharnumdef` and
    their siblings exist only under the `luatex`/`xetex` persona or once unicode-math or fontspec is loaded, so a
    package testing `\ifx\Umathcharnumdef\@undefined` (amsmath and its copies) takes its pdfTeX branch, as pdflatex
    does.
