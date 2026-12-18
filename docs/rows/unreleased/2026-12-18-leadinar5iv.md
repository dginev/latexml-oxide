## Rows

Residuals of LEADINAR5IV's review (REV_LEADINAR5IV, rendered with ar5iv.css and the companion rule
`.ltx_author_before:has(+ .ltx_creator.ltx_author_leadin)`).

v0.8.2:

  - AR5IVHIDDENBEFORE — [css] other printed words in a creator's `before` that ar5iv's
    `.ltx_author_before{display:none}` hides with the separators, suspected by reading, not rendered: the amsppt byline
    "by" (`amsppt_sty.rs:132`, `[before={by }]`) and a sectional unit's author label (`latex_constructs/sect05.rs:1067`,
    RecipeBook's "Author: "); confirm on an amsppt byline paper (alg-geom9305006) with ar5iv.css, then mark them as
    LEADINAR5IV marks a lead-in; 1
  - LEADINITALIC — [frontmatter] a lead-in's `before` is plain text, so an italic lead-in (`\emph{based on research in
    collaboration with}`, 2106.10165) renders upright; the markup of the lead-in is lost, its words kept; 1

LONG_TAIL:

  - LEADINCOLUMNS — [css] two lead-ins in two `\and` columns (`\author{Ann Able \\ in collaboration with Bob Baker \and
    Cat Cole \\ with an appendix by Dan Dorn}`): on ar5iv the second column's first author (Cat Cole) lands in the first
    lead-in's group, as if a collaborator, because the `\and` separator in its `before` is hidden like ", " and CSS
    cannot tell a column start; still better than main, where both lead-ins vanish; fix: a column-start mark on the
    creator, or close the lead-in's group in the XML; synthetic (`fmw_leadin_class_twice`); 1
