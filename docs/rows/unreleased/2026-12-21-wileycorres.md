## Closes

  - WILEYCORRES (`wileynjd_cls.rs` `corres_lines`, `corres_owners`: a line of `\corres` that opens with a mark is the note of
    the authors who carry the mark, a run of `*` one mark; where the mark is shared by lines, or by authors and one e-mail
    address, of the author the line names or the address spells; a text not decided so, or naming another author, stays the
    title page's. Guard repros `sectioning-frontmatter/wiley_starred_corres_is_its_authors_note`, `wiley_corres_*`; witnesses
    1903.08928, 2003.04316, 2102.05937, 2201.01977, 2307.09820, 2412.06516, 2509.13644, 1804.11014, 2009.09180, 2011.08630,
    2306.12528, 2104.02404, 2406.11406, 2208.08472, 1803.07834)

## Rows

v0.8.2:

  - CORRESMAILTWICE — [frontmatter] LOW: a title-page `\corres{Name \email{…}}` without a mark gives a false content-check
    Warning, "1 … addresses appear … more often than the author blocks print them" (2506.14995, 2305.06482, 2511.23135);
    the e-mail stands once; 1
  - STARRUN — [frontmatter] LOW: the engine gives a note `label={*}` to a name marked `**` (article,
    `\lx@annotate@frontmatter`); the Wiley `\corres` names its authors instead; synthetic; 1
  - CORRESNOSUP — [binding] LOW: a mark set in math without `^` (`$*$ \email{…}`, `$\dagger$`) opens no `\corres` line: the
    text stays on the page, each e-mail on its author (1904.09127, 2011.06944); 1
  - CORRESLASTMAIL — [frontmatter] LOW: the e-mail of an unmarked `\corres` goes to the last author where its spelling matches
    no name (1709.08526), even when the line names one author (42 papers of the Wiley population, 103 before); 1
  - CORRESSHAREDSTAR — [binding] LOW: a `\corres` line naming two of four starred authors is the note of all four, as the
    page's `*` reads (2505.03896: two are starred for equal contribution); 1
  - ADDRESSMAIL — [frontmatter] LOW: an e-mail in a shared `\address` that matches no name makes a creator without a name
    (2404.18924; elsarticle alike, rule OD #956); 1
  - CORRESDEF — [binding] LOW: a `\def` in one `\corres` line does not reach the next line's note; synthetic; 1
  - DEGREEAUTHOR — [frontmatter] LOW: `\author[1]{Julia C. Thome, B.A.*}` makes an author of the degree (`Ph.D.` does not),
    on base too; a `\corres` line under its mark stays on the page (2402.12576), as under `Debski, B.*` (2410.20685); 1
