## Rows

Residuals of MATHKLUDGEHINT; each is the same on its base (MAIN1337).

v0.8.2:

  - MSPACEATOMSPACE — [post] an `<mspace>` beside an operator does not take the atom spacing TeX puts there: after a
    Bin (`⋆`) Perl widens the next `<mspace>` by the medium space (Post/MathML.pm:1221-1263 `adjust_pair`, the
    `m:mspace` arm: `width="2.222em"`), ours stays `2em`; and the `::` of `\tau::\star` takes `rspace="0.278em"` here,
    none in Perl. Repro `tools/perfect_kernel/repros/math-parse/wide_space_in_an_unparsed_formula.tex` R1 (and a
    trailing `\qquad`, `\[\Sigma\vdash\Gamma;\Sigma\vdash\tau::\star\qquad\]`); cosmetic; 1
  - NOPLACESPACE — [post, SHARED] a space under 10pt between two items neither of which is an `<mo>` is dropped in a
    formula that does not parse, with Perl's Info "No place to set spacing" (Post/MathML.pm:1278-1284, the same):
    `\[\Sigma\vdash\Gamma\hskip9pt\Gamma;\Sigma\vdash\tau::\star\]` (R4 of the repro above) runs "ΓΓ" together; the
    pages served before #1337 (1808.02010 S8.F6.m13 T-TyApp, a 9.25pt mathpartir gap after an `<mi>`). Candidates: an
    `<mspace>` for the padding where neither side can carry it, or `<mpadded>` on the item. Also ar5iv issue 372
    (2210.00758 Fig. 1: `\mathbf{unpack}~u~\mathbf{as}` shows "unpackuas"; supersedes rows MATHTILDE and
    UNPARSEDSPACE, awaiting a ruling on the two roots); 1
  - SCRIPTQQUADPARSE — [math, parked] `\[x_{\Sigma\vdash\Gamma\qquad\Gamma;\Sigma\vdash\tau::\star}\]` does not parse
    here (Warning unparsed_math), Perl parses it (the subscript a list, a 1.64em `<mspace>`); the gap now shows on both
    (repro `math-parse/wide_space_in_a_failed_argument.tex` A); 1

  - XMHINTORPHANID — [core] a kept `XMHint` (a wide space's PUNCT in a formula that does not parse, and already on base in a
    parsed one, `\[a=b\qquad c=d\]`) carries an `xml:id` nothing references, which Perl's output lacks; the orphan-id strip in
    `latexml_oxide/src/core_interface.rs` ≈2718-2733 covers `XMTok` only. Not emitted in HTML; strip it on `XMHint` too; 1
  - CASESQQUAD — [math, parked] a trailing `\qquad` in a cases cell (`f(x)=\begin{cases}1,&x>0\qquad\\0,&\text{else}\end{cases}`)
    leaves neither a hint nor padding here; Perl keeps a PUNCT hint (REV_MATHKLUDGEHINT P8); 1
  - SETBUILDERQUAD — [math, parked] `\[\{x : x>0,\quad x<1\}\]` does not parse here; Perl parses it (REV_MATHKLUDGEHINT P4); 1

## Closes

  - MATHKLUDGEHINT (older than #1337, which made it visible in mathpartir; ar5iv issues 87 and 370): a space of 10pt or more, a virtual PUNCT
    (MathParser.pm:476-487), was lost in a formula or argument that does not parse, so mathpartir's `\hskip\mpr@sep`
    premises ran together (1808.02010 S8.F6.m3 WF-Val, S8.F6.m8 T-Lam, S8.F7 K-Π/K-∀; 2210.05420 S4.SS1). The hint
    that becomes the PUNCT stays in the tree (`filter_hints_beside`), as Perl's `parse_kludge` re-filters the list and
    appends it (:530-566); guards `perfect_kernel_batchmathkludgehint`.
