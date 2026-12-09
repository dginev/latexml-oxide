  - **`\ifcsname` ends its name at the first token that is not a character, as e-TeX does**: a `\fi` in the name is
    an Error and the document goes on, where it looped to a Fatal error, and a `\relax` is an Error, where it was
    skipped silently; `\unless\ifcsname` alike. A `\noexpand`ed command ends a `\csname` name too and is read again.
