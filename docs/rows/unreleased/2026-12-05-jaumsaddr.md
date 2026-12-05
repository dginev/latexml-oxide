## Rows

- v0.8.1:
  - JAUMSEMAILCONTACT (RED) — a jaums-type class's `\email` and `\url` append to its end-of-paper store
    (`\addresses`, jaums.cls:493-494), so they print in the class's end tabular and are no creator's contacts, where
    Perl/OmniBus makes `\email` a contact. Input: `\documentclass{jaums}` (or the stand-in in
    `sectioning-frontmatter/raw_class_address_opening_a_store_is_a_contact_the_store_kept.tex`),
    `\author{Ann Able}\address{Univ A\\ Graz}\email{ann@a.org}\author{Bob Baker}\address{Univ B, Wien}`
    `\email{bob@b.org}\url{http://b.org/}`;
    witnesses 0708.3763, 2012.08010, 1107.1010; 2
  - STOREBRACKETSPELLING (NIT) — `store_structure_setters` finds a store's opener by spelling (`STORE_BRACKETS`:
    `\begin`/`\end`, `\begingroup`/`\endgroup`, `\bgroup`/`\egroup`), so a store opened with `\tabular`/`\endtabular`
    or a `\let` copy of `\begin` keeps base's two end-of-paper errors. No witness; 1
  - JAUMSINPLACELOCAL — a rerouted `\address` that prints its line where it is called and also opens a tabular in its
    end-of-paper store (an in-place sibling of jaums) runs no empty call (OD #1227), so the store's `\end{tabular}`
    errs as on base (2 errors; pdflatex 0, "Address: Univ Graz" and the e-mail in the class's table). Setting the
    empty call in a dropped box loses the class code's local assignments (a local `\def` append, a `\newif` flag:
    4 errors, the e-mails lost); a fix needs a call that drops its typeset output without a group. RED
    `sectioning-frontmatter/raw_class_address_printed_in_place_opening_a_store_red`. No witness; 1

## Notes

- JAUMSRUNIN: a run-in-shaped setter that prints `#1` and appends `\begin{tabular}#1` to a store is not rerouted on
  either side; it stays the class's line, with 0 errors. No witness.

## Closes

- REGTAIL's jaums `\@end@tabular`/`\endgroup` entries (0708.3763, 2012.08010, 1107.1010): 0 errors, each address its
  creator's contact (OD #1227).
