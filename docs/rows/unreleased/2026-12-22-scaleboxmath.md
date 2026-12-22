## Rows

v0.8.2 (SCALEBOXMATH's review; all but the first are on MAIN1453 too):

  - BOXSIZESWITCH — [math] a transformed box under a size switch that gives a script's size is enlarged to the text size:
    `\sqrt{\mbox{\scriptsize\reflectbox{R}}}` 10pt (TeX 7, MAIN1453 7), `\overset{\mbox{\tiny\scalebox{1.2}{ab}}}{=}` 12pt
    (TeX 6, MAIN1453 5), `\binom{a}{\reflectbox{\tiny R}}` 7.1pt (TeX 5); under `\text{\normalsize …}` in a script it stays
    7pt (TeX 10, MAIN1453 7). RED repro `boxes-groups/size_switch_around_a_box_in_a_formula`; 0
  - SCRIPTFRACBOX — [math] a box in a fraction in a script: `x^{\frac{\scalebox{0.8}{$n$}}{c}}` 5.7pt (TeX 8), mirrored 7.1 (10); 0
  - SCRIPTTFRAC — [math] `\tfrac` in a script is drawn at 10pt (TeX 7), a 0.8 box in it at 11.4 (TeX 8); a box in a
    nested `\cfrac` is enlarged twice: `\cfrac{1}{\cfrac{\reflectbox{R}}{a}}` 14.3pt (TeX and MAIN1453 10); 0
  - SCRIPTBOXBESIDE — [math] a box beside text in a script: `x_{\mbox{u \scalebox{0.8}{$p$}}}` u 7pt, p 3.9pt (TeX 10, 8); 0
  - NOTMIRROR — [math] `a\not\mathrel{\reflectbox{$\in$}}b` loses its slash; 0
  - SCALEFBOX — [math] `$\scalebox{0.7}{\fbox{$x$}}$` loses its frame; 0
  - SCALESTACK — [css] `$\scalebox{0.7}{\shortstack{one\\two}}$` stands on its first line, TeX's on its last; 0
  - SPACESTRUTBOX — [css] space beside an invisible strut in a scaled box loses its width:
    `$a\scalebox{0.5}{\vphantom{X}\hspace{1cm}}b$` has no gap (TeX and MAIN1453: 14.2pt); 0
  - TEXTPHANTOMSHOWN — [css] `$a\scalebox{0.5}{\phantom{XXXX}}b$` prints the X's under LaTeXML.css; 0
  - TURNEDPARWIDTH — [math] a turned `\parbox` of three lines states 18.9pt where TeX's takes 34, and overlaps the text beside; 0

LONG_TAIL:

  - TURNTEXTPLACE — [css] a turned or mirrored box that is a whole formula (`$\cev{v}$`) or stands in text is placed by its
    sizes in pt and its translations, so it stands too high and can overlap its neighbour, where one inside a formula is
    now centred on its place (LaTeXML.css `mtext .ltx_transformed_*`). 2006.01613; 2

## Notes

  - Two unequal positive factors (`\scalebox{0.5}[1]{$V$}`) in a formula are still unwrapped, as in Perl: the glyph is
    full-sized in the scaled width. No witness.
  - `\mathsmaller`/`\mathlarger` are style steps in relsize.sty (b is 7pt in `$a \mathsmaller{b} d$`), ours 83% and 120%.
  - A box in a `\scriptstyle`, a root's index or a part of `\choose` or `\over` keeps the script's size (TeX: 10pt).
  - With amstext a box in a `\DeclareTextFontCommand` command in a script is set at 10pt, TeX's at 7 (its box is unmarked).
  - A `\left(` round a scaled box keeps its text size in Chrome where TeX's grows with the box.
  - `\vec` is measured by its accent (6.5pt), so a turned box round `\vec{AB}` states too small a width.
  - `\rightarrow` and `\to` measure 5.00002pt by 7.14444pt, the size of `\vec`'s accent (cmmi "7E); TeX's 10.00002pt by
    3.66875pt. `\longmapsto` measures 7.5pt, TeX's 16.11119pt.
  - `\rotatebox[units=6.283185]{1.5708}{…}` turns by 1.5708 degrees: `units` (grfguide) is not read. scalerel's
    `\scaleto`, `\stretchto` and `\scaleleftright` keep the object's own size.

## Closes

- SCALEBOXMATH (2026-12-11-ar5ivaudit.md; ar5iv issue 312; OXIDIZED_DESIGN_DIVERGENCES #1543)
