## Rows

LONG_TAIL:

  - WRAPTEXERR — TeX's own errors for a float where it cannot go are not emitted (Perl the same): `\@parmoderr` "Not in
    outer par mode" (latex.ltx:9010) for a kernel `{figure}` in an `l` cell (pdflatex 3 `!`, 0 Errors) and "Float(s)
    lost" in a `\footnote` (note FIGINNOTELOST); a `{wrapfigure}` in an `l` cell (pdflatex 16 `!`; set in place, 0
    Errors); floatflt's "Something's wrong--perhaps a missing \item" in a `{quote}` or an article `{abstract}`
    (floatflt.sty:178-180; pdflatex 2 and 1 `!`, 0 Errors). Fix: TeX's error at the source (the float's begin, in
    inner mode or a list), not a schema error as a stand-in. Probes FLOATINNOTE p04, p04c, p07, review s09; 1
  - FLOATUPSIBLINGS — algorithm2e's `{algorithm}` (algorithm2e_sty.rs ~406) and the aas plate floats
    (aas_support_sty.rs ~437, ~445) have no `^^` float-up marker: in a `{quote}` "`<ltx:float>` isn't allowed in
    `<ltx:quote>`" where pdflatex is clean (review probe t01: 0 `!`, 1 Error). Fix: the kernel floats' `^^` (OD #1254);
    1
  - WRAPABSPLACE — a wrap float in an `{abstract}` floats out after it (OD #1254): pdflatex keeps 2604.11706's revtex4-2
    graphical abstract inside the abstract, its first lines wrapped around it; a frontmatter container takes no
    `ltx:inline-logical-block` (OD #689), so keeping it there needs a frontmatter ruling (asked). A wrap float in a
    `\footnote` of an abstract floats out of both (TeX: in the note). A `{wrapstuff}` in an abstract gives 1 Error and
    schema-invalid output (base the same; review r1 probe a09). Repro
    `captions-floats/wrapfigure_opening_a_revtex_abstract`; 1
  - WRAPLISTINBOX — a wrap float in a list inside a box (a `{quote}` in a `\parbox`, a `p{}` cell or a `\footnote`) is
    kept in the list; wrapfig tests the list first (`\WF@floathand`, wrapfig.sty:94-101: `\par` is not `\@@par`) and
    forces it to float out of the list, before `\ifinner` (pdflatex: after the quote; base as head). Review r1 probes
    a13, a14, writer q24; 1
  - IFINNERMODE — the kernel `\ifinner` is true in a footnote's paragraph (TeX: false) and false at the start of a
    `{minipage}` (TeX: true); review r1 probe b01; 1

## Notes

- FIGINNOTELOST: a kernel `{figure}` in a `\footnote` gives 0 Errors (floated out); pdflatex "Float(s) lost", Perl 1
  Error.
- WRAPLISTHEAD: a wrap float before a list's first `\item` now goes after the list's paragraph, not in a phantom
  `ltx:item` (OD #1254).
- FLOATLATEINPARA: a `{figure}[h]` in a `{quote}` lands after the whole paragraph, past later quotes; TeX sets it in
  place.

## Closes

- FLOATINNOTE: the wrap floats (wrapfig, picins, floatflt, floatfig, JHEP's) carry the kernel floats' `^^` float-up
  marker and leave an `{abstract}` or a `{quote}` with 0 Errors; one begun in a box (`\ifinner`: a `\footnote`, a cell)
  is set in place, in an `ltx:inline-logical-block` where the box holds no float (`Document::set_in_place`; OD #1254;
  guards `perfect_kernel_batchfloatinnote::*`).
- WRAPFLOATCOND (filed in this batch's first round): `{wrapfloat}` carries `^^` at the head of each branch; wrapstuff's
  `{wrapstuff}` is set in place, in a quote too, as pdflatex sets it (not in an abstract: WRAPABSPLACE) (guard
  `perfect_kernel_batchfloatinnote::batchfloatinnote_conditional_wrap_floats_leave_a_quote_or_stay`).
