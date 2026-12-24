  - **French punctuation follows babel-french's switches.** `\NoAutoSpacing`, `\NoAutoSpaceBeforeFDP` and `\shorthandoff`
    hold, also after `\selectlanguage{french}`, and typewriter text gets no automatic space: `\texttt{a:b}` prints "a:b".
  - **A character command starts a paragraph**: `\&`, `\%`, `\_`, `\ldots` and `\ding` at the start of a paragraph open it, as in TeX.
