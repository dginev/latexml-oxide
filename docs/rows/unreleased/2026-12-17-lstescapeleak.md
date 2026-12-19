## Rows

Residual of LSTESCAPELEAK (the escape's `\endlinechar` leak fixed; the group the escape opens is not).

LONG_TAIL:

  - MINTEDESCVERBQUOTES — [binding] a minted escape sees csquotes' active `"` (`\MakeOuterQuote{"}`), which opens a
    quote group the escape never closes: "Unbalanced groups" and group-close Errors, and the escape's colour and
    font run on to the end of the document. In TeX the escape is read on fancyvrb's line, after `\@noligs`
    (fancyvrb.sty:379), to which csquotes appends `\@verbatimquotes` (csquotes.sty:2447; also `\FV@CatCodes`,
    :2451-2452), so `"` prints itself. Minimal: repro `minted_escape_open_quote_keeps_the_line_ends_red.tex`
    (pdflatex 0 errors beyond minted's own; ours 6 Errors). Options: run `\@noligs` in minted's listing group
    (faithful, but it also makes `` ` < > , ' - `` active in every minted escape, as TeX does: its own A/B), or
    leave it. listings is not affected the same way: csquotes adds nothing for it, and pdflatex errs on a `"` in an
    lstlisting escape. Witness 2303.07142 (16 Errors); 1

## Notes

- LSTESCAPELEAK: an `\input` inside a listings escape now gives Perl's line ends ("x y"), pdflatex "xy": our catcode 5
  for `^^M` where listings makes it active (13); pre-existing, shared with Perl (OXIDIZED_DESIGN_DIVERGENCES #1320).
