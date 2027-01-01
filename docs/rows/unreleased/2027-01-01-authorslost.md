## Rows

v0.8.1:

  - IFCUTINLIST — [frontmatter] `\IEEEauthorblockA{$^1$Univ A \\ $^2$Univ B \\ \if\sw1 E-mail: a@b.c} \else … \fi`: the cut of a
    marked list takes the `\if` out (`frontmatter_api.rs:130`, `group_steps.rs` `branches_taken`; #1481) though its `\fi` is past
    the list: two Errors and the branch not taken is printed; 0.8.0 right (2606.17718). Cure: no cut where a conditional's `\fi` is
    not in the list. Repro `sectioning-frontmatter/ieeetran_affiliation_block_closed_in_a_branch_red`; 1
  - TABULARJUNK — [frontmatter] a table that opens the first cell of the author table, with a mark, gives the name "tabularcAnn Able"
    since #1757; any token read between `\@@tabular[..]{..}` and `\lx@begin@alignment` does it. No paper in 1,427 title pages.
    Places: `field_notes.rs` `note_environment`, `content.rs` `past_open_environment`. Repro
    `sectioning-frontmatter/author_nested_table_opening_a_cell_red`; 2
  - NOTETABNEWLINE — [kernel] `\thanks{a \tabularnewline b}` in an author table written whole raises "Attempt to close non-boxing
    group": the note constructors (`latex_constructs/sect03.rs`) bind `\\` alone, and `\tabularnewline` is `\relax` in a `\thanks`
    (latex.ltx:16589). `\author{\begin{tabular}{cc}Ann & \begin{tabular}{c}Bob\thanks{a \tabularnewline b}\end{tabular}\end{tabular}}`
    with array; 0.8.0 had no Error; no paper known; 1

v0.8.2:

  - AUTHORIFTHENELSE — [binding] IEEEtran's `\author{\ifthenelse{…}{<blocks>}{names}}`, `\iftoggle`, a `{comment}` around the blocks
    and a macro of two arguments still read the names as an affiliation, silently, in 0.8.0 too; 2

## Closes

- P28C — a names block in a branch not taken no longer chooses IEEEtran's block route. Guards: the rows of
  `sectioning-frontmatter/ieeetran_author_blind_conditional{,_in_a_macro}_red`.
