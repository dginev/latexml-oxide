## Rows

v0.8.1:

  - RESCANLINES — [expansion] the other half of RESCANBODY: a `^^J` or a character 13 in a patched body is read as a line
    end, where etoolbox rescans with `\newlinechar` -1 (etoolbox.sty:1219-1234, 1373-1379); in `\patchcmd`'s rescan and in
    `\scantokens` (`latexml_engine/src/etex.rs`), so in `\ifpatchable`, `\pretocmd`, `\apptocmd`, `\robustify`. Witnesses
    2611.06084, 2512.05878; `RC_WORSE_PREAMBLE` 2, `BRIEF_RESCANLINES`; 1

v0.8.2:

  - PATCHCMDOPTIONAL — with MACROFACE: a macro with an optional argument is `\@protected@testopt\cs\\cs{…}` in LaTeX, so
    etoolbox's `\patchcmd` takes its failure branch and only xpatch, or a patch of `\\cs`, reaches the body. Ours patches
    the body for all three (as 0.8.0 and Perl), and a patch of `\\cs` has no effect on the call. Since RESCANBODY this
    holds for a body with `\@ifundefined` too, which failed before by chance. Refusing the outer patch needs
    `xpatch_sty.rs`'s commands to patch the body themselves and the patch of `\\cs` to act: a paper that tries `\cs`
    first and then `\\cs` would lose its patch otherwise. No paper seen; 2
  - PATCHCMDBINDINGTEST — with MACROFACE: a binding's macro holds LaTeXML's own test `\lx@ifundefined`, so
    `\patchcmd{\HyRef@autopagerefname}{\@ifundefined}…` misses where TeX and 0.8.0 patch. No paper seen; 1
  - IFPATCHABLEPERCENT — `\ifpatchable` (and `\pretocmd`, `\apptocmd`, `\robustify`) on a body with a `%` of category 12:
    the rescan never closes, 1 Error and a Fatal with an empty page; pdflatex prints 1 error, says no and goes on (0.8.0
    as ours). No paper seen; 1

## Notes

- PATCHCMDCATCODE: the rescan is now `mouth::reread_at_letter`. More bodies of the row: active `|`, `:`; `^^M` active or other.
- xpatch: `\xpatchcmd` on the document's own `\DeclareRobustCommand` macro takes the failure branch; TeX patches `\cs␣`.
- `D{.}{,}{2}`: the cell 1.2 prints "1,2" and its number has `meaning="12"` (0.8.0 the same).
- Text of the document still read by `tokenize_internal`: tabularray_sty.rs, graphicx_sty.rs, standalone_sty.rs,
  enumitem_sty.rs, pgfmath_code_tex.rs, options (content.rs), `.aux` text (sect11.rs).
- The same through `raw_tex`: shipped lines in mn2e_cls.rs, icml_support_sty.rs. Wrong only for a literal
  `\@ifundefined` of a name only LaTeXML has.

## Closes

- RESCANBODY — `\patchcmd` reads the body, and the text it rebuilds, as the document's: `mouth::reread_at_letter`, not
  `tokenize_internal`, which gives a binding's source LaTeXML's own `\lx@ifundefined`; also `\index` and dcolumn's `D`.
  Its `^^J` half is RESCANLINES. Witnesses 2609.36554, 2507.00617. Guards: the rows of
  `package-bindings/etoolbox_patchcmd_of_a_body_that_tests_a_name` and three more.
