  - **A reference prints the number of what its label names**: a theorem a paper declares over its class's or over aliascnt's
    counter, a starred heading or an `\item[…]` after `\refstepcounter`, a float numbered without `\caption`, an ntheorem
    theorem without a printed number; `\ref` to an unnumbered lemma prints its section's number, not "Lemma Lemma".
  - **A label after a footnote** names the section or theorem around it, not the footnote.
  - **Theorem numbers restart** where a paper declares its class's theorem again `[section]`, and a theorem named by a macro
    has its number and heading.
  - **A drawn bullet** as an enumitem list's label no longer fails in a list inside it, and `{subappendices}` keeps
    `\counterwithout` and `\setthesubsection`.
