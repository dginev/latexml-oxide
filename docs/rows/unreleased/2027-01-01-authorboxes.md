## Rows

v0.8.1:

  - LATERROWNAME — [frontmatter] (replaces the row of 2027-01-01-authorslost; names in later rows are authors now) of two people
    stacked in ONE box the second is read as an affiliation of the first, and the address goes to the first (2512.08264: Shreya
    Aravind Shastry under Kavitha Jayaram, her repeated school line dropped with a counted Warning, two of three addresses on a
    nameless creator; `[Ann Able\\Bob Baker][Google Brain\\Mountain View]`, where 0.8.0 had Bob). In plain
    lines a font of its own tells the second name; inside a table cell a change of font is no evidence (`resolver/labels.rs`
    `later_line_is_names`); 2
  - AUTHANDREADER — [frontmatter] (replaces the row's text) the author reader reads boxes side by side or stacked as `\and` does;
    the token pre-pass on a raw `\@author` (`split_side_by_side_tabulars`, pinned in `perfect_kernel_batche0`) can go once
    `\break` between two boxes is a line there too (`author_gdef_break_between_tabulars_is_a_line`); 1
  - AUTHBOXMIDDLE — [frontmatter] (for the batch AUTHORGRIDS) boxes side by side below a line of addresses, a department or a
    school are read through, as 0.8.0 does: the people above hold the lines of both boxes, run together ("ETH Zurich Switzerland
    Inria Paris"), and people in the boxes are lost unless an address in each box spells its name. `Ann Able, Bob Baker\\
    ann@x.edu\\ [ETH Zurich\\Switzerland][Inria Paris\\France]` (places) and `Ann Able\\ Univ X\\ [Bob Baker\\Univ Y][Carl
    Cole\\Univ Z]` (people) differ in words alone. Boxes that open the block, or stand under boxes of people who have their
    schools, stay columns whatever they hold: `[ETH Zurich\\Switzerland][Inria Paris\\France]` is two authors. Files: E03, D13,
    A12, D05, D06 of `scratch_KC_chk/gem/r18`, `p_pyr`, `p_pyr2` of `scratch_REV_AUTHORBOXES/h5`; 2

v0.8.2:

  - AUTHBOXDEPT — [frontmatter] below boxes side by side, a name-like line with a line after it is read as a further author when
    it has a font of its own or a blank line before it, as before AUTHORBOXES: below `[Ann Able\\Univ X][Bob Baker\\Univ Y]`,
    `\textit{Machine Learning}\\ University of Z` or `\textit{Google Brain}\\ Mountain View` (plain, `Machine Learning\\
    University of Z` is right). So is the lone box `[Computer Science\\MIT]` below people who have addresses only, and a box of a
    company or a place beside people's. No paper seen among 551 with boxes of authors; 2
  - AUTHFONTALONE — [frontmatter] a name alone below the boxes, set like the names above and the last line of the block, is
    everyone's line: `[\textbf{Ann Able}\\Univ X][\textbf{Bob Baker}\\Univ Y]\\ \textbf{Carl Cole}`, where 0.8.0 had the author.
    The events say that a font changed and not which; cure: compare it with the names' font. No paper known; 2
  - AUTHBOXUNDERTOWN — [frontmatter] people in boxes below an author whose last address line reads as a name are his affiliations:
    `Ann Able\\ Stanford University\\ Palo Alto\\ [Bob Baker\\Univ Y][Carl Cole\\Univ Z]`, 0.8.0 alike; 1
  - AUTHDEPTAND — [frontmatter] a department of two name-like pieces printed once under a name is two authors: `Ann Able\\
    Electrical Engineering and Computer Science\\ MIT`, 0.8.0 alike (repeated under two names it is right); 2
  - AUTHREPEATFONT — [frontmatter] a name-like line of one piece in a font of its own, printed under two names, is an author
    each time; one of two pieces makes two each time where it is printed twice in one column, or in two columns with a mark, a
    note, a blank line or a last comma of its own (`Digital Business and Software Engineering$^1$`), and with an `\and` in
    llncs: `\textbf{Ann Able}\\ Univ X\\ \textit{Santa Barbara} \and \textbf{Bob Baker}\\ Univ Y\\ \textit{Santa Barbara}`,
    0.8.0 alike; two people of one name look the same. Two people printed together under two names (`Carl Cole and Dan Davis`
    below Ann and below Bob) are an affiliation, 0.8.0 has them as authors. No paper in 33,150 sources; 1
  - AUTHCSNAMEAT — [frontmatter] `\csname f@size\endcsname` inside `\author` is an Error ("`\let` should not appear between
    \csname and \endcsname"), pdflatex clean; on main too; no paper known; 1
  - AUTHSOLEADDRESS — [frontmatter] an address no name spells, under the only author of an `\and` column or a box, goes to no one:
    the candidates of an address line are all creators of the block so far, where FIDELITY_CHARTER section 4 says "the group's
    only author". `\author{Ann Able\\Univ A \and Bob Baker\\Univ B\\q2@b.edu}`: `q2@b.edu` on a nameless creator; 2
  - AUTHCOLUMNWORDS — [frontmatter] an `\and` column holding a date or a company's name makes an author of it: `\author{Ann Able
    \and Bob Baker \and January 2024}`, `\and Google Brain`; a box beside a person does the same ("Corresponding Author", "Equal
    Contribution", "Physical Review", "In Memoriam", "Key Words", "Personal Data"); found by probe, no witness paper; 1
  - AUTHLOCALDEF — [frontmatter] a macro defined inside `\author` loses its words where the block is cut into authors, with `\and`
    and with boxes: `\author{Ann Able\\ \def\x{Foo}University of \x \and Bob Baker\\ Univ B}` gives "University of"; with
    `\gdef\x{Foo}` before two boxes and `\x` below them the whole block's text stands in an affiliation. Counted Warnings; no
    witness paper; 2
  - AUTHBOXREST — [frontmatter] rows of boxes still read as before, or written whole: a box opens with a name `reads_as_names`
    refuses ("Jose Manuel de la Chica Rodriguez", 2602.14606; "Suhas"; "Jian (Jack) Li"; "Abdullah al-Rashid"; a Chinese or
    Korean name of one word); an address holds a box (`\texttt{ann@a.uni\hbox{-}stuttgart.de}`, 2602.18459), the whole block
    then one creator's name; acmart's `\author` with boxes in the cells of a table (one creator, no Warning); the school below
    the boxes is a box of two lines set by the people's own command; text before the first box on its line; a word between two
    boxes ends the affiliation before it ("Univ X and": `lines_of` could drop a last `Sep(Word)` where a box opens); a plainly
    set name below the boxes is everyone's affiliation though the address after it spells him, which then stands on a nameless
    creator; in llncs an `\and` between a line below the boxes and a further author (`[Ann Able\\Univ X][Bob Baker\\Univ Y]\\
    Carl Cole\\ Univ Z \and Dan Davis\\ Univ W`: no Dan Davis); lines parted by `\endgraf`, which the observer reads as nothing,
    glue their words ("Ann AbleUniversity"); 2

## Notes

- AUTHHSPACENAME (v0.8.2) has a second trigger: names set by `\makecell` in boxes give the same Warning ("a name its events don't
  spell") and lose their inner markup, the names are right (2505.13819, four Warnings).

## Closes

- EMAILBESIDENAME — two boxes of an author block with no ink between them are columns. Guards: the rows of
  `sectioning-frontmatter/author_address_ending_a_box_beside_a_name_red` and `author_boxes_*`.
- AUTHBOXCHECK — the content check ends a line at a box as at `\and` (`resolver/placed.rs` `ink_texts`; 2505.13819, 2512.08264).
  Guards: `warnings 0` of `sectioning-frontmatter/author_boxes_rows_answered_by_their_schools` and
  `author_line_repeated_under_two_names`.
