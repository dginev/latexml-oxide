## Closes

  - WILEYLABEL, its label part, and MRMAUTHLABEL, its label part (`inst_support_sty.rs` `keyed_author_address`: a key of
    `\author[l]` or a mark typed on the name links `\address[l]`; switched on for WileyNJD, WileyASNA and MRM. Guard repros
    `sectioning-frontmatter/wiley_author_keys_name_the_addresses`, `wiley_typed_marks_name_the_addresses`,
    `wiley_author_key_without_an_address`, `wiley_one_address_without_a_key`, `wiley_contribution_line_in_an_address`;
    witnesses 2302.02310, 1804.11014, 2305.06482, 2307.09820, 1705.09846, 2406.06228, 2011.00446, 1712.09144)
  - ORCIDRAWHREF (`wileynjd_cls.rs` `marks_and_orcids`; guard repro `sectioning-frontmatter/mrm_marks_beside_an_orcid`;
    witnesses 2506.14995, 2305.06482, 2509.13644, 2511.23135)

## Rows

v0.8.2:

  - MARKSEP — [frontmatter] LOW: a separator typed with a name's mark stays in it: `{\textsuperscript{,*}\orcid{…}}` is
    the mark ",*" (2511.23135), `$^{*,}$` "∗," (2406.06228); 1
  - ONEADDRESS — [binding] LOW: the one unkeyed `\address` under several authors stays on the last; the PDF prints it for all
    (1712.09144, 1908.05398); 1

## Notes

- `docs/SYNC_STATUS.md:450` (FMPOST8 ORCIDINNAME) says that MRM's `\orcid` keeps the raw TeX in its `href`: no more.
