## Rows

v0.8.2:

  - REVTEXCONTROL — [bib] REVTeX writes `@CONTROL{REVTEX42Control}` and `@CONTROL{apsrev42Control,…,title="0"}` into a `.bib` of its own and cites both (`longbibliography`, revtex4-2.cls); our run of apsrev4-2.bst has neither, so it takes the style for one that prints no titles (2602.10008, 2603.07852, 2607.12533): cite the two with their options; 1
  - BIBCONCATSPACE — [bib] `title = "Models of " # name` prints "Models ofname", as in Perl: `parse_string` (pre_bibtex.rs; BibTeX.pm:272-273) trims each piece, bibtex(1) the joined value; 1

LONG_TAIL:

  - AMSREFSBIBCASE — [bib] a `.bib` read through amsrefs with amsxport prints "Graphs and trees: A survey" in the PDF, ours as entered (`amsrefs_sty.rs` sets `asis`); no paper seen; 0
  - BABELBIBCASE — [bib] babelbib's 25 styles write an article's title twice, `\btxifchangecase{recased}{as entered}`, and the language's file chooses; ours takes the second, which apacite's `\APACrefatitle` typesets. None of 852 papers with a `.bib` and no `.bbl` uses one; 0

## Notes

  - A title of a list made from a `.bib` has the case its style prints it in (`bibtex/bst/titles.rs`, KNOWN_PERL_ERRORS #1692): of 4,203 titles found in the PDFs of 107 papers, 3,358 had the PDF's case before, 4,196 have it now; the other seven match words of the body, not the reference.

## Closes

  - BIBTITLECASE (the style's run hands over each title as it prints it)
