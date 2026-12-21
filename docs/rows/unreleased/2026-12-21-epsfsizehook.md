## Rows

LONG_TAIL:

  - EPSFGETBB — [binding] epsf_sty.rs makes `\epsfgetbb` a no-op and defines no `\epsfllx`/`\epsflly`/`\epsfurx`/
    `\epsfury` nor a user-callable `\epsfsetsize`, which epsf.tex (:316-368, :512) and its manual document ("use
    \epsfgetbb{file}; the corners are saved in \epsfllx …"). Repro: `\input epsf \epsfgetbb{t.eps}
    BB=\epsfurx/\epsfury \bye` (t.eps `%%BoundingBox: 0 0 100 50`): 2 Errors (undefined), pdftex "BB=100/50"; 1
  - EPSFBOXWD — [binding] the box of `\epsfbox` is not the graphic's size: `\def\epsfsize#1#2{0.5#1}
    \setbox0\hbox{\epsfbox{t.eps}}\the\wd0` gives 37.83344pt (the same with `\epsfxsize=1.5cm`), pdftex 50.18692pt
    (42.67912pt); the same on MAIN1425; 1
  - EPSFNOEXT — [binding] `\epsfbox{t}` (no extension) finds `t.eps` and its box, where epsf.tex's `\openin` finds no
    file ("Could not open file", 1 `!`) and takes 72 72 540 720 (the hook's `#1` 468bp); TeX errs, so not chased; 1
