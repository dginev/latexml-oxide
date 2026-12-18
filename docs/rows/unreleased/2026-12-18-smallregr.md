## Rows

v0.8.2:

  - HINTSCRIPTPT — [post] a `pt` space inside a script is written as text-size `em`, which MathML scales again
    (PHANTOMSCRIPTEM's sibling): `$x_{a\hspace{5pt}b}$` gives `<mo lspace="0.500em">` (3.5pt drawn), as Perl does;
    `mu` spaces are right; 1
  - EXPONENTIALLET — [binding] physics.sty:348 `\let\exponential\exp` keeps the kernel's plain operator, so
    `\exponential[2](x)` prints "exp[2](x)" with no argument read; ours is `\lx@physics@operatorP`, an `\opbraces`
    reading of `[2]` (`\determinant`, `\Probability` alike); synthetic; 1
  - ENDDOCBOXGROUP — [diagnostics] a box group left open at `\end{document}`:
    `\newenvironment{mypic}{\picture(40,20)}{\endpicture}`, `\mypic …` never ended: pdflatex 2 `!` ("Missing }
    inserted" per box at the `\clearpage`), ours ENDDOCOPENENV's Warning; synthetic; 1
  - AUTHROWFONT — [frontmatter] article's `\author` is a `tabular` (latex.ltx `\maketitle`), each `\\` row and `\and`
    a new cell, so an unscoped switch ends there; ours carries it on: `Bob Baker\\ \em Univ D\\ Lab E` gives "Lab E"
    italic (pdflatex upright; base the same), `… \em Univ D \and Cy Cole` an italic "Cy Cole". Since EMIT,
    `\itshape Dee Dunn\\ {\em Univ G}` reads "Univ G" upright (pdflatex italic; base italic only by the toggle EMIT
    removed), as do `\em …\\`, `\it …\\` and `\sl`/`\slshape` rows (LaTeX's `\em` tests the slant): 0 of 7,803
    article `\author` blocks without authblk have the shape, 45 have the one EMIT fixes (REV_SMALLREGR); synthetic; 2
  - REVTEXAFFILEM — [frontmatter] revtex4-2 `\affiliation{{\em Univ R}, Town}`: pdflatex sets "Univ R" upright and
    ", Town" italic (revtex sets affiliations italic, so `\em` toggles back), ours the reverse; base the same;
    synthetic; 1
  - PHANTOMROOTIDX — [post] a phantom in a root's index (`\sqrt[\phantom{b\,c}d]{x}`) is divided by the script scale
    once (1.186em, ~5.9pt drawn) where MathML Core raises an `mroot` index's math-depth by 2 and TeX sets it in
    scriptscript (7.64pt): the index needs `ScriptScript` (presentation.rs `phantom_spacing_as_width`); base 0.830em;
    synthetic; 1

## Notes

  - QBEZENDEXP, ENDDOCOPENENV (both stay open, a ruling and a corpus A/B of their own): as an Error naming the
    innermost environment (`\@checkend{document}`, latex.ltx:15394, `\@badend` :8984; a group or conditional left open
    alone stays the Warning, tex.web §1335) QBEZENDEXP gets 1 Error `\begin{picture} on input line 3 ended by
    \end{document}` (pdflatex 3 `!`; "B." is lost in TeX too, pdflatex prints only "A"); the change flips ~19 guards
    pinning the Warning (`batch65c` ×7, `batch54` ×3, `64y`, `65i`, `65n`, `74b`, `98d`, `regfixj`, `lstescapeleak` ×2,
    `minteddispatch`).

## Closes

- PHANTOMSCRIPTEM
- PHYSEXPNEST, PHYSEXPBRACKET (physics' `\exp`, `\det`, `\Pr` read a `[…]` as their fenced `\opbraces` argument,
  physics.sty:290, no power; `phys_read_opbraces_arg`, OXIDIZED_DESIGN_DIVERGENCES #1263; guard
  `perfect_kernel_batchsmallregr::batchsmallregr_physics_opbraces_fences_its_bracket_argument`)
- EMIT (an author line's run is digested in the font where the writer's cut of it starts, before its own switches:
  `events::lead_fonts`, `Event::lead_font`, `emitter::Field::group_switches`; guard
  `perfect_kernel_batchsmallregr::batchsmallregr_author_line_em_affiliation_keeps_its_italic`)
