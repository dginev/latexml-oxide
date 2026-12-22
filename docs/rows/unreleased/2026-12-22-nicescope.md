## Rows

v0.8.2:

  - NICECUSTOM — [binding] nicematrix's `custom-line={command=X, ccommand=Y, letter=L}` defines no command and no column
    letter (nicematrix.sty:6710); `\DoubleRule`, its manual's example, is a fixed name. 2401.06240 (1 Error), 2502.17625; 1
  - NICENOTE — [binding] `{NiceTabular}`'s keys `caption=`, `short-caption=`, `label=` and `tabularnote=` and its
    `{TabularNote}` lose their words without an Error (nicematrix.sty:1182-1200); 1
  - XCOLORTABLE — [binding] xcolor's `\rowcolors` exists without the option `table` (`xcolor_sty.rs`), where TeX leaves the
    name to the document: a `\newcommand{\rowcolors}` is ignored; and ours leaves the space after it in the cell (colortbl
    ends it with `\ignorespaces`): 38.17pt for 34.83pt, 2609.01437; 1
  - DIAGBOXCALC — [binding] diagbox's lengths are calc expressions (diagbox.sty:46-88): `width=2cm+6pt` drops the `+6pt`; 1

## Notes

  - NICESCOPE left as they are, print layout: `\cline`, `\multicolumn`, `\dotfill`, `\cellcolor` and `\rowcolor` in a body
    are the kernel's and colortbl's; `\OnlyMainNiceMatrix` shows its text in an exterior row or column too.
  - A `\\` that a macro holds in a `\Block` of a column without a width (`\Block{1-1}{\two}` in a `c` column) still ends the
    row: the binding sees no `\\` to build the block's table for. No witness.
  - Text after a `\Block` in a column with a width starts a new line (`\Block{1-1}{Beta} (note)`; TeX and MAIN1458: the
    same line). No paper of 131 shows it.
  - A list with a `\\` in a `\Block` of an `X` column is an error in TeX itself (nicematrix.sty:7316).

## Closes

  - NICESCOPE (`nicematrix_sty.rs` `BODY_COMMANDS`, `block_paragraph`; `diagbox_sty.rs` `DiagboxHeight`; KNOWN_PERL_ERRORS
    #1547). Guard repros `package-bindings/nicematrix_*`, `package-bindings/diagbox_height_*`; witnesses 2504.02415,
    2411.11754, 2403.12771, 2409.12034.
