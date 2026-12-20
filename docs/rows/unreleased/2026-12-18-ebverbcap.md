## Rows

v0.8.2:

  - BBLVERBBRACE — [binding] a `.bbl` verbatim field with an unbalanced brace (`\verb http://x.org/a}b`) errs twice
    (pdflatex 0 `!`, biblatex `\detokenize`s it): its value is written into the BibTeX entry rebuilt from the record
    (`url = {…}`); biber cannot write one from a `.bib`, whose values balance every brace; MAIN1399 errs too. The same
    re-reading as BibTeX drops a balanced value's braces (`\verb http://x.org/\u{v}w` → href `…/\uvw`) and a doi's
    `\{_}` becomes `_` in its id and href (pdflatex prints `\{_}`); pre-existing; 3
  - BBLLVERB — [binding] biblatex's verbatim lists, `\lverb{key}` … `\endlverb` (biblatex.sty:7900, :9022-9023), have
    no binding; the default data model has none (blx-dm.def:616-624), only a custom `\DeclareDatamodelFields`; 1

## Notes

  - BOX395 (fold): a kernel caption (no caption.sty) whose argument is a lone command, `\caption\textbf{…}`, is
    pdflatex's 2 `!` (`\textbf` takes `\sbox`'s `\color@endgroup`, latex.ltx `\@makecaption`); ours 0 now, text kept
    (MAIN1399 2, from the list copy). With `\listoftables` pdflatex errs 3 times reading the `.lot`; ours 0. A robust
    last command (`\DeclareRobustCommand\rob[1]`) in the list copy reads the stand-in, `()` in the toccaption. Named
    in OD-1219. BOX395's weight 2 → 3 with this fold.
