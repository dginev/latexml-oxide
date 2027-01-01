  - **LaTeX text inside a code listing keeps its line ends** (`escapeinside`, `escapechar`): a fancyvrb environment in it is set as
    text, where the page stopped in "Infinite digestion loop" (a regression). In a listing environment `@` is a letter in such text,
    as in listings: no false error beside `\lstMakeShortInline@`.
