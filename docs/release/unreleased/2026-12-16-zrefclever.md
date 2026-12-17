  - **zref-clever references resolve**: `\zcref` printed `??` for every reference, since zref's label data comes only
    from a second LaTeX run; it now prints the target's type and number ("section 1", "Equation (1)", "Table 3 and
    Figures 3, 4 and 5"), forward references included, honouring `\zcsetup`, `\zcRefTypeSetup`, the language files
    and the `S`, `cap`, `nocap`, `noname`, `noref` options; a list names each run of one type once; `\zcpageref` prints
    the same as `\zcref` (no pages). A label after a float's caption that follows its subfigures, or in a footnote, is
    the float's or the footnote's, as `\@currentcounter` is set there now; a theorem sharing another's counter through
    thmtools or aliascnt is named by its own type ("definition 2"). A list copied into the table of contents, the list
    of figures or a `\nameref` reads as it does in the text. Sorting and range compression are not done
    yet (OD #1309; issue 1343). Guards `perfect_kernel_batchzrefclever`.
