  - **A document's own `\split` no longer breaks `{split}` inside `align` or `gather`.** As in amsmath, these displays
    use amsmath's split whatever the document made of `\split`; a recursive redefinition there had ended the
    conversion with no output, a symbol definition had given dozens of errors.
