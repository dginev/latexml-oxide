## Rows

v0.8.1:

  - MATHSIZE — [post] a formula in small text outside a sized text element (`{\scriptsize\begin{tabular}…$x^2$…`, a
    TikZ node with `font=\scriptsize`) gets `mathsize` on every symbol: exponents and fractions then do not shrink,
    brackets stay at full size. Silent; Perl the same (MathML.pm:281). 2112.05664 Figure 2 (ar5iv 60); 13-35 % of the
    papers of our comparison sets; 5
  - LASYMAP — [fontmap] the family `lasy` (encoding U) has no glyph map: smfart's French guillemets print "((" and "))"
    (math0406476), an arrow head prints ")" (2112.02721, ar5iv 166). Perl the same; 90 of 10,574 papers name it; 1
  - PICMAKEBOXDEPTH — [kernel] a picture label with depth sits too low: `\@imakepicbox` ends in `\kern\z@`
    (latex.ltx:16112-16127), so the baseline is at bottom + depth. Perl the same; `picture` + `\makebox` 1,559 papers; 2
  - TURNMATH — [math] a mirrored or turned symbol loses its turn, so the meaning is reversed with no message: `a
    \mathrel{\reflectbox{$\in$}} B` prints a ∈ B, `\cev` prints →. `cleanup_xmtext` (`math_cleanup.rs:329`) unwraps the box
    and drops the angle; Perl the same (TeX_Math.pool.ltxml:255). 422 of ~37,000 papers; 2006.01613 (ar5iv 393). Goes
    first in batch SCALEBOXMATH; 3
