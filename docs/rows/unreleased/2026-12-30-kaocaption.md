## Rows

Under v0.8.2:

  - STARCAPTIONKOMA — `\caption*{X}` in a figure under a KOMA class with the caption package gives a caption `[` and mangled
    panel text. Without kao.sty that is TeX today (pdflatex on TeX Live 2025 prints "X]X": tocbasic.sty:1463-1468 passes
    `[{#2}]` to `\caption*`, which takes no optional argument). Under a paper's kao.sty it is a gap against the oracle: the
    paper-year build (pdflatex on the 2023 tree) prints the clean unnumbered caption, ours the mangled one (scrbook +
    kao.sty, one `\caption*` figure and one plain; `REV_KAOCAPTION` probe `q8_starred`). Under `book` both are clean.
    2608.11246 has one use, in a longtable (another path); no witness of the figure shape. A lead, not looked into.

## Notes

- `kao.sty` is on `AUTHOR_FILE_STAND_INS` although the binding only wraps the paper's file: the list is what keeps
  `\IfFileExists{kao.sty}` answered by the disk, and `every_binding_outside_tex_live_is_listed` requires one of its lists.
- A `figure` inside a `figure` under kao.sty loops as it did in the paper's year (the inner `\let` copies kao's own
  ltcmd `\caption`): derived from the source, not run; none of the twelve witnesses does it.
- A document's own `\let\oldcaption\caption` + `\RenewDocumentCommand{\caption}` under a KOMA class, without kao.sty,
  still loops, as pdflatex does (no binding is involved; a general change to `\let` of an ltcmd wrapper was rejected).
- marginfix's `\blockmargin`, `\unblockmargin`, `\marginphantom`, `\extendmargin`, `\mparshift` stay the package's own:
  they raise nothing and print nothing without pages.

## Closes

- KAOCAPTION — a paper's own `kao.sty` (kaobook, kaohandt) is read through `kao_sty.rs`: before the raw read a hook chunk
  `lx-kao` on `env/figure/begin` and `env/table/begin`, ruled before `kao`, makes `\caption` a plain macro over a
  `\DeclareCommandCopy` of the current one, so kao's `\let\oldcaption\caption` copies a macro as under the KOMA-Script of
  the papers' years (OD #1626). Witnesses 2309.15446, 2404.00617, 2204.01782, 2209.00616, 2312.14850, 2106.11974,
  2611.08997, 2611.37960, 2507.02970, 2503.03798, 2608.11246, 2607.22917. Guards: the rows of
  `captions-floats/kao_copy_caption_let` and `captions-floats/kao_copy_caption_pretocmd_table`.
- MARGINSKIPLOST — marginfix's `\marginskip`, `\clearmargin`, `\softclearmargin` (marginfix.sty:420-428) feed a list only
  the package's output routine empties; `marginfix_sty.rs` reads the package and makes the three no-ops, so
  `\dumpmargins` finds the list empty. Witnesses 2204.01782, 2404.00617, 2209.00616, 2611.08997, 2507.02970, 2503.03798.
  Guard: the rows of `package-bindings/marginfix_marginskip_no_pages`.
