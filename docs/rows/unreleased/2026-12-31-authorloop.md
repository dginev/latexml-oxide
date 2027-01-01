## Rows

v0.8.1:

  - AUTHORCHECKCOMMA — [frontmatter] the check of an author block with a conditional sees only the first part of a text with a
    comma: `\textit{\loc}` with `\loc` = "Paris, France" (`\textit{\today}`) is written without its italics and warns, and a
    value after the comma (`Univ A, Room \thes`) is not checked. No paper in 32,082 scanned. Cure: for a name compare the
    joined inks of the events that share the run, as for a contact (`observer/emitter/ink_check.rs`, `run_of`); 1

v0.8.2:

  - AUTHORCOUNTREPLAY — [frontmatter] LaTeXML digests an author item again at the flush, when a register its tokens
    read has moved on: names, notes, affiliations and link targets take a later value, mostly with no Error
    (`\global\ac=1 \csname n\the\ac\endcsname \and \global\advance\ac by 1 …` prints Ann, Bob, Bob for Ann, Bob, Cy;
    `\thanks{Grant \the\ac}` every note the last one; `\href{…/\the\ac}` one address for all). In 0.8.0 too; Perl
    right on the notes. In a block holding a conditional AUTHORLOOP writes a name, an affiliation or a contact as its
    text where its own check of the flush finds another value, its markup lost (`author_item_number_beside_a_test`); a
    note keeps its tokens there, a value after a comma is not seen (AUTHORCHECKCOMMA) and a block with no conditional is
    not checked. Cure: give
    each item the register VALUES its first token saw, not its expansion, which breaks a step inside the item
    (`author_note_number_stepped_by_its_name_CONTROL`). It needs a log of count, dimen, skip and token assignments
    beside `journal_touch_assignment` (`state.rs`); the replay for every item of the block or none; `\c@footnote` left
    out (its own route, `counter_moved`); notes, affiliations and hrefs as well as names. Witness 2101.04763 (a
    dangling mark); 3
  - AUTHORCOUNTAFTER — [frontmatter] a counter the author block steps is short after it: "By \theau\ authors." gives
    2, 0 or 1 for 3, as the rehearsal is rolled back and an item written as text steps nothing. In 0.8.0 too; no paper
    seen; 2
  - AUTHORLOOPARGUMENT — [frontmatter] an author loop whose macro takes an argument (`\whiledo`, `\@for`,
    `\forcsvlist`, `\pr{\the\numexpr#1+1}`) gives every name one span: one creator holds them all, or the first is
    lost. In 0.8.0 too; needs a span per turn of the loop body; no paper seen; 3
  - AUTHORANDINNAME — [frontmatter] `\ann\and` keeps the "and" in the name ("Ann Able and") when `\ann` ends in
    `\xspace` or is an `\ifcase`. In 0.8.0 too; Perl right on `\xspace`; no paper seen; 1
  - AUTHBLKLAZYAUTHOR — [bindings] authblk expands `\author{\nm{\the\ac}}` at the call; ours reads it at `\maketitle`,
    so each author prints the last value (Bob Cole twice for Ann Able, Bob Cole). In 0.8.0 too; no paper seen; 2

## Notes

- AUTHORLOOP: a name past the fourth level of a macro that calls itself (`UNFOLD_LEVELS`) is written as its text, one
  Warning each; its markup is lost.
- An IEEEtran `\thanks` whose text is a conditional stands on a creator without a name, not among the notes of the
  title (both builds, any spelling of the test). No paper seen.

## Closes

- None.
