  - **pdfTeX's engine probes no longer find XeTeX's math-code primitives.** `\Umathcode` and its siblings exist only
    under the `luatex`/`xetex` persona or once unicode-math or fontspec is loaded, so amsmath and its copies take
    their pdfTeX branch, as pdflatex does.
