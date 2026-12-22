## Rows

LONG_TAIL:

  - EPSFGETBB — [binding] epsf_sty.rs makes `\epsfgetbb` a no-op and defines no `\epsfllx`/`\epsflly`/`\epsfurx`/
    `\epsfury` nor a user-callable `\epsfsetsize`, which epsf.tex (:316-368, :512) and its manual document ("use
    \epsfgetbb{file}; the corners are saved in \epsfllx …"). Repro: `\input epsf \epsfgetbb{t.eps}
    BB=\epsfurx/\epsfury \bye` (t.eps `%%BoundingBox: 0 0 100 50`): 2 Errors (undefined), pdftex "BB=100/50"; 1
  - EPSFBOXWD — [binding] the box of `\epsfbox` is not the graphic's size: `\def\epsfsize#1#2{0.5#1}
    \setbox0\hbox{\epsfbox{t.eps}}\the\wd0` gives 37.83344pt (the same with `\epsfxsize=1.5cm`), pdftex 50.18692pt
    (42.67912pt); the same on MAIN1425. It is the box of the file name: read over the line it gave epsfig panels a
    false `panelwidth` (0.06, 0.132 in physics0209046), so a sized `\epsfbox` is declared unstated instead.
    Text before the graphic still states it: in a `\subfigure`, a hook `{0.5#1 T}` gives `panelwidth="0.081"`, as
    `T\epsfxsize=50.2pt\epsfbox{t.eps}` does on MAIN1425; 1
  - EPSFNOEXT — [binding] `\epsfbox{t}` (no extension) finds `t.eps` and its box, where epsf.tex's `\openin` finds no
    file ("Could not open file", 1 `!`) and takes 72 72 540 720 (the hook's `#1` 468bp); TeX errs, so not chased; 1
  - EPSFSHIPPEDHOOK — [binding] a paper's own epsf.tex whose default hook is edited (`\def\epsfsize#1#2{0.5#1}` at its
    end) is answered by the binding with TL's default, so the scale is lost. Repro: that copy beside `\input epsf.tex
    \epsfbox{t.eps} \bye` (t.eps `%%BoundingBox: 0 0 100 50`): no width, pdftex 50.18692pt; minimal, no witness; 1
  - EPSFIGBBUNITS — [binding] epsfig's `\epsfbox[0 0 2in 1in]{t.eps}` (graphics.sty reads a box corner with a unit):
    `parse_bbox` takes numbers only, so the hook gets the file's own 100.375pt x 50.1875pt, latex 144.54pt x 72.27pt; 1
