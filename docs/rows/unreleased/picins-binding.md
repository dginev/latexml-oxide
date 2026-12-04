## Rows

- v0.8.1:
  - FLOATINNOTE — a figure-like float inside a `\footnote`, `{abstract}`, `{quote}` or `{quotation}` errors
    ("`<ltx:figure>` isn't allowed in `<ltx:note>`"), for picins' `\parpic` and wrapfig's `{wrapfigure}` alike;
    pdflatex gives 0 errors; content is kept. A paper shipping picins.sty was at 0 errors when its copy loaded raw.
    Minimal: `Body\footnote{\parpic{\fbox{X}} Note.}`; 1

## Notes

- PICINSWIDTH0: a `\parpic` with no `(w,h)` (every corpus call) gets no figure `width`; picins.sty:136-137 makes it
  the object's natural width, so a long `\piccaption` wraps to the picture in pdflatex but spans the line here.
- PICINSSIDECAP: `\piccaptionside`/`\piccaptiontopside` (picins.sty:84-86) set the caption beside the picture; ours
  sets it below, and a nonzero `(w,h)` narrows it to the picture's width. No corpus user.
- PICINSINFIG: in `\begin{figure}\parpic{…}…\caption{…}\end{figure}` the outer figure takes `float="left"`; a nonzero
  width around a `minipage` holding a `{figure}[H]` comes out at the minipage's width; content kept.
- PICINSCOPYREFUSE: the loader refuses a shipped picins.sty that defines few of the binding's names; real v3.0 copies
  define all 23.
- PICINSMANUAL: the floatrow-rus manual loads picins; its manual-sweep result may move.

## Closes

- the picins `\parpic` item of SYNC_STATUS's unbound-package list (row R)
