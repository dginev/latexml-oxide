## Rows

v0.8.2:

  - FRENCHRAW — [binding] read the real `french.ldf`, as Perl does, instead of `french_ldf.rs`'s hand-written lines. A
    trial over 70 French papers has as few Errors; missing are the captions, item labels, active guillemets and
    `\frenchsetup` (2503.17701). First `\input french3.ldf` must not count as a versioned `french.ldf`
    (`find_file_fallback`; Perl strips only `.sty`, `.cls` or a typed name, Package.pm:2191-2199). It also cures the space
    before `;:!?` missing in footnotes and `\item[a:]`, under `[french,shorthands=off]`, and in a first French text
    that is a `\foreignlanguage`; 2

## Notes

  - babel-french's switches of the space before `;:!?` hold since FRENCHOFF (2106.14417 ended in a Fatal).
  - `\frenchsetup{AutoSpacePunctuation=false}` is still read and dropped (in none of 70 French papers).
  - A `\chardef` token, `\ldots`, `\_` and `\ding` start a paragraph since FRENCHOFF (KPE-1649).
  - `\hspace`, `\phantom`, `\vphantom`, `\smash`, `\footnote`, `\-`, `\,` and `\^{}` still start no paragraph where TeX does.
