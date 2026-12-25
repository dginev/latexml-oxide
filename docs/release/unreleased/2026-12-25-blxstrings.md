  - **biblatex's strings**: an entry's `type`, `pubstate`, `version` and `language` print as in the PDF ("PhD thesis",
    "Tech. rep. 7", "in press", "Version 3.2"), in the document's language, no longer as keys (`phdthesis`); the
    `\bibstring` family works; a report's number no longer names it twice ("Technical report Technical Report 7").
  - **Ordinals**: a reference to a list's item says "11th item", "12th item", no longer "11st item", "12nd item".
  - **Blank `.bib` fields** (`volume = {}`, `url = {}`) print nothing: no "Vol. ," and no link without an address.
