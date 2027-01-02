## Rows

v0.8.2:

  - EXPLPEEKLOOP — [expansion] `\text_expand:n{a\foo b}` never ends where `\foo` peeks by `\@ifnextchar`, `\@ifstar`,
    `\@testopt`, `\nocite` or an amsthm or enumitem closure: in the `\exp:w` number scan `\expandafter` leaves such a macro as it is
    (`tex_macro.rs`, `gullet::scan_stops_at_futurelet_peek`) and `one_step_in_a_scan` has an answer only for a `\newcommand` option, so
    expl3 reads it again for ever. pdflatex errs there 5 to 7 times. Plan: one step of a peeking closure gives a private
    `\protected` copy that still peeks (beside `private_copy`, `native.rs`), each of `\nocite`, `\pushQED`, `\popQED` acting once;
    controls `ifnextchar_scans::*`, 2405.08971, 2608.04607. Or: run `\lx@text@keep@peeks` (`sect13.rs`), which keeps such a command
    whole for a case command with keys alone, for every expl3 text function. No paper known; 2
  - TEXPARCOPY — [kernel] `\tex_par:D`, `\para_raw_end:` and `\RawParEnd` share `\par`'s meaning here: `\ifx\tex_par:D\par` is true (TeX:
    false), `\ifx\par\para_end:` false (TeX: true), and a `\let` copy of the three is read as the macro. Cure: a constructor of its
    own for the primitive in `latex_constructs/mod.rs`. No paper known; 1
  - CASEMAPPING — [expansion] `\DeclareUppercaseMapping{"61}{Q}` and its two sisters do nothing (`sect08.rs`, locked): `\MakeUppercase{a}`
    is A for TeX's Q, with keys too. Without keys two more forms of usrguide's section 7 differ: `\DeclareTitlecaseExclusions{of}`
    `\MakeTitlecase{of mice}` is "Of mice" (TeX "of mice"), and the equivalent of a plain macro is used where TeX expands the macro
    (`case_expand_equivalent`, `mod.rs`). No paper known; 2
  - PLAINEXPL3 — [loader] `\input expl3-generic` in plain TeX: 1 Error, `\tex_input:D` undefined, and "l3backend-pdftex.def" printed on the
    page; pdftex clean. No paper known; 1

## Notes

- `\robustify\includegraphics` (etoolbox) no longer reads the first letter of `[width=…]` as the file name: the command is
  `\protected`, as in graphics.sty.

## Closes

- EXPLPARLOOP — expl3's text functions end at a paragraph end, a graphic, a `\hyperref` and `\@centercr` (OD 1603).
- IFPARPRIMITIVE — `\tex_par:D`, `\para_raw_end:` and `\RawParEnd` are primitives by name; left: TEXPARCOPY.
- CASELOCALEKEY — `\MakeUppercase`, `\MakeLowercase` and `\MakeTitlecase` with keys run LaTeX's own command (OD 308).
