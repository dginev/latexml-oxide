## Rows

Filed by the LIPICS18AUTHOR batch (lipics-v2018's five-part `\author`); each observed on its branch. v0.8.1's two
from the ar5iv resync of 2026-12-18, observed on main (MAIN1368).

v0.8.1:

  - LIPICSMETAMARKS — [frontmatter] the lipics binding (`lipics_cls.rs` :237-245, :396-436; Perl has no lipics binding)
    files `\EventEditors`, `\EventLongTitle`, `\EventShortTitle`, `\EventAcronym`, `\EventYear`, `\EventDate`,
    `\EventLocation`, `\SeriesVolume`, `\ArticleNo`, `\Copyright` and `\authorrunning` as `ltx:note[role=…]`, which the
    HTML shows as a row of 11 bare † marks under the funding notes, each a hover popup ("event-shorttitle: ICALP 2021");
    the PDF prints them in the first page's footer (`\copyrightline`, 1912.06110's lipics-v2021.cls:133-160) and the
    running heads. Witness 1912.06110 (ar5iv issue 75).
    Options: one labelled pubnote block (as the related version, #1367), or drop the page furniture; needs DG's
    ruling; 2
  - AR5IVAUTHNOTE — [css] an author whose notes hold an affiliation and then a note contact
    (`span.ltx_contact.ltx_role_affiliation` + `span.ltx_contact.ltx_role_note`) renders both on one line ("Google See
    Contributions and Acknowledgments section …"): ar5iv.css 0.9.6 hides the contact names in author notes and breaks
    only affiliation+affiliation and orcid+affiliation (`span.ltx_role_affiliation:not(.ltx_note) +
    span.ltx_role_affiliation:not(.ltx_note)`, :529-534). Witness 2312.11805 (ar5iv issue 483). Fix candidate in
    ar5iv-css: `.ltx_author_notes span.ltx_contact + span.ltx_role_note {display: block}`; 1

## Notes

- LIPICS18NAMEFN: lipics-v2018 `\author{A\footnote{x}}{U}{}{}{G}` prints "A12"; ours a "Note:" contact and funding 1.
  Synthetic only.
- LIPICS18NOCOPY: `\documentclass{lipics-v2018}` with no shipped copy keeps LaTeX's `\author`. 0 of the census's 7.

## Closes

- LIPICS18AUTHOR (a lipics class copy that defines the five-part `\def\author#1#2#3#4#5` — lipics-v2018 and its renamed
  copies lipics-v2018-adapted, lipics_arxiv, and renamed lipics-v2019-style copies such as mylipics2019 (1904.07216) —
  has the binding's five-part `\author`, the affiliations, emails and ORCIDs contacts; lipics-v2018's funding the
  author's footnote numbered from 1, the body's footnotes going on from it; a renamed copy that declares lipics-v2019's
  `anonymous` option honours it; guards `perfect_kernel_batchlipics18author::{lipics_v2018_copy_author_reads_five_parts,
  lipics_v2019_style_copy_author_funding_note, lipics_v2019_style_copy_anonymous_option}`)
