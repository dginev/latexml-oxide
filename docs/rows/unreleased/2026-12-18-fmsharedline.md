## Closes

  - FMSHAREDLINE (a lead-in line under the names, "in collaboration with" / "with an appendix by", is the next creator's
    printed `before`, DG 2026-12-18; FMNAMELESS-RESIDUAL, the witness's unowned e-mail, stays open)

## Rows

v0.8.2:

  - LEADINTEAM — [frontmatter] a lead-in whose next line is a collaboration or an institution
    (`\author{A and B \\ in collaboration with \\ the ATLAS Collaboration}`) stays the names' affiliation, the team
    their `collaboration` contact; the PDF prints the team as the lead-in's object; no witness yet; LONG_TAIL; 1
  - LEADINROLE — [frontmatter] a "by" lead-in naming no appendix (`\author{A \\ Communicated by B}`, 1009.1929;
    "Translation and notes by", 1506.06624; "Project suggested by", 2011.01162) keeps its old reading, the line and
    the name the authors' affiliation; the PDF prints B as an editor, translator or mentor, no author; needs a ruling
    (a creator with another role, or the line kept); 2
  - LEADINCONJMID — [frontmatter] amsart counts `\author` commands for its ", "/" and ", not names, so a lead-in inside
    an `\author` that is not the last one moves the conjunction too early: `\author{Ann Able}\author{Cat Cole\\ with an
    appendix by Bob Baker}\author{Dan Dorn}` gives Cat Cole " and " where the PDF prints "Ann Able, Cat Cole / with an
    appendix by Bob Baker, and Dan Dorn" (place.rs `num >= p - 1`); fix: a lead-in ends the names row only when no
    creator of the role follows its names; synthetic; 1
  - LEADINARTICLECONJ — [frontmatter] on article the conjunction is `\qquad` (latex_constructs.pool.ltxml:1079-1080), so
    `\author{Ann Able and Cat Cole \\ with an appendix by Bob Baker and Dan Dorn}` prints "Bob Baker  Dan Dorn" with em
    spaces where the PDF prints "Bob Baker and Dan Dorn" (the names row itself loses its "and" the same way, as Perl);
    fix: the names after a lead-in on its own line carry their printed separator as `_printedbefore`; synthetic; 1
  - LEADINCASE — [frontmatter] title-case "Joint Work With Bob Baker" ("Joint Work" reads as a name before the
    introducer) and a parenthesised amsart lead-in `(with an appendix by Bob Baker)` stay affiliations where the PDF
    prints them under the names; same as base; synthetic; 1
  - LEADINORG — [frontmatter] an organisation whose name reads as a person's after an accepted lead-in becomes an author
    (`\author{A and B \\ in collaboration with Max Planck}`; a bare `\author{A \\ Univ A \\ with Goldman Sachs}`):
    `reads_as_names` cannot tell the two; RED repros `fmw_leadin_organisation_after_collaboration_red`,
    `fmw_leadin_bare_with_company_red`; also "Research collaboration with Goldman Sachs", "Industry collaboration with
    Morgan Stanley"; no witness yet; LONG_TAIL; 1
