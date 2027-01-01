## Rows

v0.8.2:

  - RESCANEXPL — `\tl_rescan:nn{}{a^^Jb}` loses its `^^J` (TeX keeps the character): LaTeXML's own `\__tl_set_rescan:nNN`
    (`latex_constructs_rust_only.rs`) opens `Mouth::new(&text, None)`, cut at every LF and CR. One line there,
    `Mouth::pseudo_file(&text, mouth::newline_char())`, which then must keep a `\ ` at the text's end as now
    (`tl_rescan_of_a_text_ending_in_a_control_space`); the raw expl3 code, through `\scantokens`, is right. A space at
    the end is lost too (`\tl_rescan:nn{}{x }`). 0.8.0 the same, no paper seen; 1
  - SCANTOKENSCR — `\scantokens` while `\newlinechar` and `\endlinechar` both name a character (LaTeX's default) still cuts at
    every LF and CR, as Perl's: TeX drops what follows a character 13 of category 5 and typesets one of category 12. TeX's
    rule there needs `cprotect_sty.rs` to set `\newlinechar` to 13, as cprotect.sty's `\CPT@Write` does. So does a text that
    switches `\endlinechar` off itself (`\newlinechar=10 \scantokens{\endlinechar=-1 x^^Jy\ ^^Jz}`): TeX ends the line at
    `^^J` and reads `\csname\endcsname` for the `\ `. No paper seen; 1
  - VERBRESTENDLINE — the rest of a line after `\end{verbatim}` ends with the `\endlinechar` in force, not the one the line was
    read with (`mouth.rs`, `restore_line_rest`): `{\endlinechar=-1 \begin{verbatim}v\end{verbatim}w\ ` at a line's end is an
    undefined `\csname\endcsname` where pdflatex sets a space (0.8.0 lost the space, no Error). Cure: keep the line's own end
    when the raw reader takes it; also the other callers of `gullet::restore_raw_line_rest`. No paper seen; 1

## Notes

- PATCHCMDCATCODE: `\ifpatchable`, `\pretocmd` and `\apptocmd` now say yes, as TeX, for a `^^M` or `^^J` whose category is the
  same at the definition and at the patch but not the usual one; the native `\patchcmd` still refuses it (it reads under the
  style-file table: now `mouth::rescan_at_letter`). A loop "patch while patchable" over such a body
  (a `^^J` of category 11, say) no longer ends: Fatal at the time limit, no page, where both said no before and pdflatex ends.
  No paper known; the cure is one category table for both.
- PATCHCMDOPTIONAL: holds for a body with a `^^J` too, which failed before by chance (11 of 2,387 matrix cells).
- IFPATCHABLEPERCENT: a body with a character 13 of category 5 would run into the same Fatal; `Mouth::pseudo_file` ends the
  line there and keeps the rest, so the answer is no, as TeX's.

## Closes

- RESCANLINES — a text read again keeps its `^^J` and `^^M` where the package switched `\newlinechar` or `\endlinechar` off:
  `Mouth::pseudo_file` (eTeX's `pseudo_start`), used by `\scantokens` and the native `\patchcmd`. Witnesses 2611.06084,
  2512.05878. Guards: the rows of `package-bindings/etoolbox_patches_a_body_with_a_line_feed`,
  `package-bindings/etoolbox_patch_while_patchable_ends_with_a_line_feed`,
  `expansion-primitives/scantokens_cuts_its_text_at_newlinechar`,
  `package-bindings/listings_escape_ending_in_a_control_space`,
  `expansion-primitives/tl_rescan_of_a_text_ending_in_a_control_space` and two controls.
- A `\ ` that ends a listings escape (`(*@x\ @*)`, `mathescape`, `texcl`, minted; 1206.5648, 2009.03286, 2505.04528) or an
  expl3 `\tl_rescan:nn` (`\ch{H2O\ }`) keeps its space, lost since 0.8.0 at least: `Mouth`'s `cut_from_a_line`.
