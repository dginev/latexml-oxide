## Notes

  - GLYPHACCENT: accents.sty's `\accentset` measures the accent alone: `\accentset{\star}{M}` 4.10pt wide for 10.79. An
    `\underaccent{\tilde}{A}` has its accent's height above the letter: 9.21 + 0pt for 6.83 + 1.94 (synthetic).
  - GLYPHACCENT: `\overdots`, `\loarrow`, `\roarrow` of revsymb, `\va` of physics (a long arrow where the package sets
    `\vec`) and `\smash{\bar X}` are 2 to 8pt too high (0 of 825 papers in a drawing).
  - GLYPHACCENT: mathtools' `\overbracket` is 2.4pt too low, mathabx's and MnSymbol's own wide accents 0.2 to 4.3pt off in
    height; the widths are the letters' (synthetic).
  - A `\underline` or `\underbar` in text has no 2pt of depth: `\underline{ab}` 0pt deep for 2pt (synthetic).
  - A superscript or both scripts on a box stand too near it (tex.web 756, 759): `$\overline L_\nu^{\times}$` 8.83 + 1.50pt for
    10.69 + 2.47 (2108.11862).
