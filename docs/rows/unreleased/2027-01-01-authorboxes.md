## Rows

v0.8.1:

  - LATERROWNAME — [frontmatter] (replaces the row of 2027-01-01-authorslost; names in later rows are authors now) of two people stacked
    in ONE box the second is read as an affiliation of the first, and the address goes to the first (2512.08264: Shreya Aravind
    Shastry under Kavitha Jayaram). In plain lines a font of its own tells the second name; inside a table cell a change of font is no
    evidence (`resolver/labels.rs` `later_line_is_names`); 2
  - AUTHANDREADER — [frontmatter] (replaces the row's text) the author reader reads boxes side by side or stacked as `\and` does; the
    token pre-pass on a raw `\@author` (`split_side_by_side_tabulars`, pinned in `perfect_kernel_batche0`) can go once `\break`
    between two boxes is a line there too (`author_gdef_break_between_tabulars_is_a_line`); 1
  - AUTHBOXCHECK — [frontmatter] the content check says words are missing that are placed, where two boxes side by side end in the same
    school: its reading of the block ends a line at `\and` and not at a box (`resolver/placed.rs` `ink_texts`; 2505.13819, 2512.08264).
    Three `tabular` boxes "Ann Able\\University of Washington", "Bob Baker\\…", "Cat Cole\\…" with `\hspace{1cm}` between: 1 Warning,
    with `\and` none. Cure: end the line at the starts and ends of `lines::box_columns` there; 1

v0.8.2:

  - AUTHSOLEADDRESS — [frontmatter] an address no name spells, under the only author of an `\and` column or a box, goes to no one: the
    candidates of an address line are all creators of the block so far, where FIDELITY_CHARTER section 4 says "the group's only
    author". `\author{Ann Able\\Univ A \and Bob Baker\\Univ B\\q2@b.edu}`: `q2@b.edu` on a nameless creator; 2
  - AUTHCOLUMNWORDS — [frontmatter] an `\and` column holding a date or a company's name makes an author of it:
    `\author{Ann Able \and Bob Baker \and January 2024}`, `\and Google Brain`; found by probe, no witness paper; 1
  - AUTHBOXREST — [frontmatter] rows of boxes still read as before, or written whole: a box opens with a name `reads_as_names` refuses
    ("Jose Manuel de la Chica Rodriguez", 2602.14606; "Suhas"; "Jian (Jack) Li"); an address holds a box
    (`\texttt{ann@a.uni\hbox{-}stuttgart.de}`, 2602.18459); acmart's `\author` with boxes in the cells of a table (one creator, no
    Warning); the school below the boxes is a box of two lines set by the people's own
    command; text beside a box on its line; lines parted by `\endgraf`, which the
    observer reads as nothing, glue their words ("Ann AbleUniversity"); 2

## Closes

- EMAILBESIDENAME — two boxes of an author block with no ink between them are columns. Guards: the rows of
  `sectioning-frontmatter/author_address_ending_a_box_beside_a_name_red` and `author_boxes_*`.
