# TITLENOTES (2026-12-25)

## Rows

v0.8.2:

  - CITEDTITLEREST — [frontmatter] What is left of a class's own title page (OXIDIZED_DESIGN_DIVERGENCES #265), all from
    review, no paper known: (1) a title cited beside a block that takes arguments (`\@maketitle{…}`) prints empty, as
    beside amsart's own block; one path for blocks with and without arguments; (2) a `\thanks` set in the block makes
    two notes; (3) `\ifx\@title\@empty Untitled work` in the block prints; (4) a name `\protected@xdef`ed beside the
    block counts as undefined and drops that text; (5) `\uppercase{…\gdef\UC{\@title}}` ahead of the block prints the
    title again; 2

## Closes

  - EPTCSNOTE (`class-bindings/eptcs_foot_notes_are_frontmatter_notes`, 1412.8543, 2205.04545, 1402.6782, 0907.4547)
  - ISMIRTITLE (`sectioning-frontmatter/title_cited_beside_the_class_title_block`, 2208.08706, 2410.19193)
