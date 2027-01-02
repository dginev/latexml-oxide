  - **A paragraph end in one of LaTeX3's text commands (`\text_expand:n`) no longer costs the page** (a regression: no output at the
    time limit), nor does a graphic, a `\hyperref` or algorithmic's `\\`; `\includegraphics` and `\hyperref` are protected, as in LaTeX.
  - **`\MakeUppercase[locale=tr]{…}` and its sisters follow their keys** `lang`, `locale` and `words`, as in LaTeX.
