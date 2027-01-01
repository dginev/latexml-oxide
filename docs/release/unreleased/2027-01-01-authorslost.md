  - **Every author of a title-page table is kept** (a regression) when a note in the table breaks its line with `\\`; a
    `\makecell` in a later row of the table raises no Error and keeps its first line.
  - **IEEEtran reads the branch of a conditional in `\author` that `\maketitle` takes**: names, affiliations and e-mails show again.
