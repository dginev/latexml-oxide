  - **A document that wraps a `\document` already captured once** (standalone.cls's or xcomment's capture, wrapped
    again) no longer loops to a `PushbackLimit` Fatal: `\document` is a macro, as in LaTeX, so the capture holds the
    constructor, and the wrapper's text and the body are kept as pdflatex prints them.
