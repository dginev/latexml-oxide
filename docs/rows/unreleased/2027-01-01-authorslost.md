## Rows

v0.8.1:

  - EMAILBESIDENAME — [frontmatter] an address that ends one box of a title page goes to the first name of the box beside it, whose
    own goes to the name before: the line reader ends a line at `\\` only (`resolver/lines.rs:1638`, `resolver/blocks.rs`
    `owner:only-author`, `owner:elimination`); 0.8.0 too (2504.14368, 2608.07323, 2609.13477, 2507.16782, 2608.20172). An address
    before a gap and a name belongs to the names row above. Repro
    `sectioning-frontmatter/author_address_ending_a_box_beside_a_name_red`; 2
  - LATERROWNAME — [frontmatter] an unmarked name in a later row of an author table is printed as an affiliation of the author above
    (2601.12493 Ismail Ben Ayed, 2504.14368 Julia Stoyanovich, 2609.13477 Heiner Stuckenschmidt); 0.8.0 does so or loses it; cause
    not searched; 2
  - TABULARJUNK — [frontmatter] a table that opens the first cell of the author table, with a mark, gives the name "tabularcAnn Able"
    since #1757; any token read between `\@@tabular[..]{..}` and `\lx@begin@alignment` does it. No paper in 1,427 title pages.
    Places: `field_notes.rs` `note_environment`, `content.rs` `past_open_environment`. Repro
    `sectioning-frontmatter/author_nested_table_opening_a_cell_red`; 2

v0.8.2:

  - AUTHORIFTHENELSE — [binding] IEEEtran's `\author{\ifthenelse{…}{<blocks>}{names}}`, `\iftoggle`, a `{comment}` around the blocks
    and a macro of two arguments still read the names as an affiliation, and print the dead branch's "Anon" as a false author,
    silently, in 0.8.0 too; 2
  - APIHELDERR — [frontmatter] an undefined command in the test of a conditional that opens a marked list raises no Error, on main too:
    `\IEEEauthorblockA{\ifnum 2=\badcs 1 \IEEEauthorrefmark{1}X\else \IEEEauthorrefmark{1}Univ A \\ \IEEEauthorrefmark{2}Univ B\fi}`.
    The emitter cuts the list past its conditional, and the net for held Errors (`reading.rs` `HeldUndefined`) hears author blocks,
    not API calls; no paper known; 1

## Closes

- P28C — a names block in a branch not taken no longer chooses IEEEtran's block route. Guards: the rows of
  `sectioning-frontmatter/ieeetran_author_blind_conditional{,_in_a_macro}_red`.
