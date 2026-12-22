## Closes

  - AUTHBIND, its dmtcs part (`dmtcs_episciences_cls.rs`: `\affiliationmark` requests, `\affiliation` one contact a `\\` line,
    numbered as the class prints its list. Guard repros `sectioning-frontmatter/dmtcs_affiliation_marks_name_the_authors`,
    `dmtcs_typed_marks_name_the_affiliations`, `dmtcs_marks_that_name_no_affiliation`,
    `dmtcs_affiliation_marks_in_a_macro`, `dmtcs_marks_in_a_font_switch`,
    `dmtcs_two_authors_share_unmarked_affiliations`,
    the former `dmtcs_two_authors_affiliation_lost_red` of row R CL9's
    residual; witnesses 1805.08043, 2001.01190, 2110.08943, 2202.01678, 2205.14680, 1810.10099, 2402.10676)

## Rows

v0.8.2:

  - DMTCSORPHANLINE — [frontmatter] LOW: an institution broken over two lines of `\affiliation`, every author marked 1
    (1804.05105: "Department of Mathematical Sciences\\ Sharif University of Technology"), leaves its second line, which
    the class numbers 2, on a nameless creator; 1
  - DMTCSMARKSEP — [frontmatter] LOW: `\affiliationmark{1;2}`, `{1 2}` or `{1~2}` beside another author's `{2}` leaves
    that author without the line, with no Warning; 0 of 120 papers; 1
  - DMTCSORDINAL — [frontmatter] LOW: "5$^{th}$ Avenue" in an `\affiliation` line gives two false frontmatter Warnings; 1
  - DMTCSNAMEMARK — [frontmatter] LOW: a macro that prints a name and its mark gives the name "Bob2"; 1

## Notes

- `docs/SYNC_STATUS.md:242` still names `dmtcs_two_authors_affiliation_lost_red`, now
  `dmtcs_two_authors_share_unmarked_affiliations`: drop it there.
