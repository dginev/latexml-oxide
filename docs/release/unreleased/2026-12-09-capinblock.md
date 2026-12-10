  - **A `\noindent` note beside a caption in a boxed minipage is placed like the same box without `\noindent`**: in an
    `\hbox` (bioinfo's `\processtable`), an `{adjustbox}`, a `\raisebox` or a TikZ node the table or figure holds its
    caption, and captioned minipages in a tabular's cells are separately numbered figure panels, each with its own label
    — they had stayed in an invalid block with three Errors per box.
