## Closes

- XYROWDEPTH (an xymatrix row counts its depth, KNOWN_PERL_ERRORS #1580; 2103.15453: 31,074 to 103,748 words, 50 Errors and
  a Fatal to none)
- XYROWHEIGHT (its row heights cover entries of several lines, `@H` and the margin; repro
  `package-bindings/xymatrix_tall_starred_and_sized_entries`). The Fatals of 1312.7155 and 1104.3607 are DOCPTSIZE's

## Notes

- `\mathop{…}\limits_{…}` is 2.67pt less deep than TeX's (8.17pt for 10.83pt; `\underset` is right): `tex_math::script_sizer`
  lacks §751's `big_op_spacing`. Pinned as a known gap in `perfect_kernel_batchxystacksizer`.
