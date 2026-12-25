## Rows

LONG_TAIL:

  - MAKEBOXIMG — [boxes] the image of `\makebox[\linewidth][c]{\includegraphics…}` or a `\framebox` with a width stands at the
    left of its box (1808.06649 Figure 4.1; 2401.03693): ar5iv.css sets `.ltx_graphics` as a block. Fix: `ltx_centering` on it as the box is
    built (sect12.rs), as `\lx@adjbox@center@images` does for `adjustbox{center}`; 1

## Notes

  - Under a default that reads `\Gin@nat@width`, `[scale=0.5]` or a size after `angle` is 10pt wide in pdflatex (graphics.sty:113);
    ours takes the image as scaled. Settled, not to be "fixed".
  - `\epsfig{file=…,width=\maxwidth}` stays 0 wide (pdflatex 345x173): `\psfig` reads its keys by itself (epsfig_sty.rs). No paper met.
  - `[width=5cm,angle=90,angle=90]` is 142x71 in pdflatex, 71x142 in ours: the converter applies one turn. Synthetic.
  - A size of `\includegraphics` is walked over the key list in graphicx's order (`graphicx_sty/sizes.rs`); graphicx's nested
    boxes cannot be used as they are, for the converter reads one size and one turn.
  - ar5iv.css stretches an `ltx_img_landscape` image alone in its row past its stated width (2307.09713 Figure 4 c, d, whose
    aspect ratio is now the PDF's).
  - LWID has one more witness, 2108.07232: its 24 images in tabularx `X` cells (`\hsize`) go from 463 to 626 px until it lands.
  - Synthetic and open, the converter's side: `[bb=0 0 300 300,clip,width=4cm]` on a PNG is 114x57 (pdflatex 114x114), the old
    form `[0,0][300,300]` 602x301 (301x301).
  - `[width=]` says nothing; pdflatex reports "Missing number".
  - adjustbox's `pagecenter`, `pageinner`, `pageouter` & co. (`\pagecenterbox`) state no alignment yet; as before.
  - `adjustbox{right}` states `align="right"`, but an image in it stays at the left under ar5iv.css, and two
    images in a centred box stand one above the other (`.ltx_graphics` is a block there): the stylesheet's.
  - `\vspace{1cm*2}` prints "*2" and `\vspace{1cm+2cm}` "+2cm": `\vspace` reads its length as `\vskip` does; latex.ltx:9361 has `\setlength` there. Synthetic.
  - calc: `\setlength\Q{\R*\real{0.5}}` keeps the stretch of `\R`, which calc.sty:235 drops; `\let\LP=+ … 1cm\LP 2cm` is an Error. Synthetic.
  - `\makebox[4cm]{\colorbox{yellow}{x}}` colours all 4cm, the PDF only the x: a lone inner text merged into its parent, as in Perl. Synthetic.
  - `adjustbox{inner}` and `{outer}` under `twoside` go by our own page count, which can be a page off the PDF's.
  - Two images in an `adjustbox{center}` in a figure are stretched by ar5iv.css to the figure's width, now that no box hides them. No paper met.
  - calc: `/\real{0}` divides by 1 in silence; `4cm{{+1cm}}` is read as `4cm+1cm` where pdflatex reports the `+`.
  - The primitives `\multiply` and `\divide` do not check TeX's range (numeric_ops.rs keeps headroom for pgf's intermediate values); calc's `*` and `/` do.

## Closes

  - GINNATWIDTH (guards `guard_rows::graphics_post`, `guard_rows::captions_floats`)
  - GINWIDTH in part: the `\setkeys{Gin}` half; `\hsize` in a tabularx `X` cell stays open (row LWID)
