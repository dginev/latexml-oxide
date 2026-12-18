## Rows

EEPICTPIC's residuals (tpic specials, latexml_engine `tpic.rs`; eepic_sty.rs; OD #1313).

LONG_TAIL:

  - EMLINES — [post] emlines `em:` specials (`em:point`, `em:line`, `em:linewidth`, `em:moveto`/`em:lineto`) stay
    `Info:ignored:special`, so their drawings are lost; dvisvgm draws them. math0104090 (4,066 `em:point`, 2,033
    `em:line`); 2 papers in the census `all` sample. Minimal: `\special{em:point 1}\special{em:point 2}\special{em:line
    1,2}` between two `\put`s; 2
  - TPICTX — [post] tpic's `tx` (texture) stays an Info, and a level-less `sh` is always gray 0.5. dvips (-R2): `tx`
    sets the shade a following level-less `sh` fills with, gray 1 − set bits / total bits (`tx 0f0f0f0f` then `sh`:
    `0.500 setgray`), and a level-less `sh` otherwise reuses the last level (`sh 0.3`, then `sh`: `0.700 setgray`
    both); so eepic's `\texture{…}\shade\path…` is filled at the wrong gray. dvisvgm fills `tx` gray 0.5. Minimal: in a
    picture, `\special{sh 0.3}` + a closed `pa` path + `fp`, then `\special{sh}` + another (pdflatex 0 `!`); no
    witness yet; 0
  - EEPICDASHDOT — [post] eepic's `\@dashline` (its `\dashline[stretch]{len}[dotgap]`, its `\@drawline` with a
    negative stretch — `\drawline[-20]` is `\@dashline[60]{10pt}`, eepic.sty:213-226 — and epic's `{dashjoin}` through
    eepic's `\jput`, eepic.sty:96) is tpic's plain dashed line (`da len`, dash = gap): the stretch (dash count) and the
    dot gap (each dash dotted) are not drawn as eepic packs its dash boxes. dvips: `\drawline[-20](0,0)(200,50)` 17
    dashes of 9.4pt every 12.3pt, `\drawline[-50]` 11 every 19.7pt; ours both a 10pt dash and a 10pt gap. Minimal
    `\dashline{8}[2](0,90)(60,90)` (eepic draws dotted dashes); synthetic; 0
  - TPICMATH — [math] a tpic special in math (`$a\special{pa 0 0}\special{pa 100 0}\special{fp}b$`) is an Info, its
    drawing dropped, but the formula's `tex=` keeps the `\special{…}` (the constructor reverts to `\special`), where
    the base's `tex=` is `ab`; so does a state-only op (`$x\special{pn 8}y$`, base `xy`). Synthetic; 1
  - TPICOUTSIDE — [post] a tpic special outside any picture is an Info and draws nothing (as the base and Perl): in a
    paragraph, an `\fbox`, a footnote, a cell (`Before \special{pa 0 0}\special{pa 300 0}\special{fp}after.`), dvips
    draws the line from where the special stands. Unblocked by ZEROPICPAINT (#1369), which paints a zero-size
    picture: place it as `insert_drawing` does in a `\put` box (a zero-size
    picture closed at once, the text after it in place; nothing opened on a vertical list) and mind a special after
    `\leavevmode` before the paragraph's text, absorbed before our paragraph opens. Synthetic; 3
  - NOALIGNWHATSIT — [alignment] a `\noalign` holding only whatsits is dropped by the alignment: `\begin{tabular}{|c|}
    x\\ \noalign{\special{pa 0 0}\special{pa 3000 0}\special{fp}}\hline y\\ \end{tabular}` logs nothing, where the
    base gave 3 `Info:ignored:special` (its Info fired at digestion, the tpic constructor acts at absorption);
    `\noalign{\hbox{zzz}…}` is kept and drawn. Synthetic; 3
  - PICSTROKESCALE — [post] a picture's `stroke-width` is a number of points while its coordinates are px at 100 to
    the inch, so every picture stroke is drawn 72.27/100 of its width against its geometry (about 28 % thin):
    `\allinethickness{4pt}` over a 100pt `\path` is `stroke-width="3.975"` over 138.4 px (2.87 %), dvips `33
    setlinewidth` over 830.4 dots (3.97 %); the kernel's `\linethickness{4pt}` over a 72.27pt `\line` is
    `stroke-width="4"` over `points="0,0 100,0"`. Perl-origin: `ptValue(\@wholewidth)` beside px points
    (latex_constructs.pool.ltxml:4932, :5000), a KNOWN_PERL_ERRORS candidate; tpic follows the kernel, so one
    post-processing fix serves every picture. Synthetic; 2
  - PICRULEOFFSET — [post] a rule in a picture (latex.ltx's `\@hline`/`\@vline` behind a raw style's `\line`, a `\rule`
    in a `\put`) is an HTML rule in a `foreignObject` that does not sit where TeX sets it (eepic's `\@hline`: about 7 px
    high and 3.7 % short, CSS pt against picture px), so it does not meet the picture's lines. eepic's `\line` no longer
    makes one (eepic_sty.rs). Minimal: `\put(0,0){\line(1,1){50}}\put(0,0){\rule{100pt}{0.4pt}}\put(100,0){\rule{0.4pt}
    {50pt}}` in a 1pt-unit picture (pdflatex 0 `!`; the rules render as a stub and a thick bar off the line's ends);
    synthetic; 1
  - EPICMATRIXPUT — [picture] epic's `\matrixput` places each copy by `\raise\hbox to 0pt{\hskip…}`, which no element
    records, so 457 of 1005.2071's 690 circles sit in zero-size pictures at their box's origin, unpainted. Needs the
    `\raise`/`\hskip` offsets as a `transform` (or epic's grid as `\put`s). 1005.2071; 2

v0.8.2:

  - SAVEBOXPAR — [picture] PERL-ORIGIN: blank lines in a picture's `\savebox{\b}(w,h)[bl]{…}` split its content into
    `ltx:p`s, where TeX ignores `\par` in restricted horizontal mode (tex.web §1094, §1096 `end_graf`): Perl's `\hbox`
    in a vertical capture opens an `ltx:p` (TeX_Box.pool.ltxml:342-353) and its `\par` closes it whatever the mode
    (TeX_Paragraph.pool.ltxml:103-113), and Perl drops the content silently. Each `\put` there becomes a zero-size
    picture of its own. 0811.0075 Diagram 3 (two eepic `\line` vectors sat in the sloped box's sized picture until
    EEPICTPIC made them kernel lines, so base ≠ head there), 2306.05032. Minimal: `\begin{picture}(100,100)
    \newsavebox{\zb}\savebox{\zb}(100,100)[bl]{` blank line `\put(0,0){\line(1,1){40}}` blank line
    `}\put(0,0){\usebox{\zb}}\end{picture}` (pdflatex 0 `!`). Fix: an `lx@hbox@list` frame value beside
    `lx@vbox@list`, set for restricted horizontal mode in `predigest_box_contents_in_mode`, and `\lx@normal@par` a
    no-op inside it, keeping the `\par` reversion; about 1-2 of 500 savebox/sbox users; 2
  - MAKEBOXPICOUTSIDE — [schema] the picture-mode `\makebox(60,20)[l]{…}` outside a picture leaves the `ltx:picture` it
    opens open, so the text after it nests inside the picture (Perl drops that text); the LINEOUTSIDEPICTURE family and
    the same fix (close the zero-size picture at once where the insertion point holds text). Synthetic; 3
  - LINEOUTSIDEPICTURE — [schema] the kernel's `\line` (and its drawing siblings) outside a picture auto-opens an
    `ltx:picture` and leaves it open, so the following text goes into it: `Text\footnote{Note \line(1,0){10} the
    rest.} more. And in text \line(1,0){10} the tail.` puts "the rest." in a new `<p><picture>…<text>` in the note
    and "the tail." in the picture's `<text>`. Perl 0.8.8 does the same (PARITY; a KNOWN_PERL_ERRORS candidate). Fix:
    tpic.rs `insert_drawing`'s placement (a zero-size picture closed at once where the insertion point holds text,
    nothing opened where it does not) applied to the kernel's drawing constructors. Under eepic too, since its `\line`
    is the kernel's (eepic_sty.rs): `Text \line(1,0){10} the tail.` was an eepic rule in the text and is now a picture
    holding "the tail."; with no `(`, `\line{\hfil x}` is the kernel's Warning, where eepic's macro gave an Error
    (pdflatex 2 `!`). Synthetic; 3

## Closes

- EEPICTPIC (eepic's `\path`, `\arc`, `\ellipse`, `\dashline` drew through tpic `\special`s we dropped with
  `Info:ignored:special`, every eepic picture empty: math/0606318, 1611.00763, math0104090, 0811.0075, ar5iv issue 182;
  OD #1313, KPE #1470; guards `perfect_kernel_batcheepictpic::*`)
- ZEROPICPAINT (an outer picture of zero width or height is painted in Chrome; closed by #1369, OD #1314)
