## Notes

- A semiverbatim argument is a key, an address or a file name, whose shorthands are characters, or `Semiverbatim:typeset`, an
  argument its command prints, whose shorthands keep their meaning (KPE #1646). A new reader of an e-mail or a name takes the second.
- `|` under `\MakeShortVerb{\|}` in a key inside an argument is an error in pdflatex, as is a shorthand in cleveref's `\cref` or, with
  babel loaded first, in natbib's keys: no row.
- math/0003013 keeps 12 dangling references: their labels are only in `\newlabel` lines of a shipped `yuri.aux` it `\input`s.

## Closes

  - ACTIVEKEY and BABELREFOPT — a key inside an argument, a caption or a title keeps the shorthand characters as written: 0 dangling
    references of these in 1912.07718 (147 before), 2301.09118 (19), 1705.06114 (12), 0902.2684 (5), 0912.5413 (4), math/0003013 (2),
    1509.00247 (1); 1009.5668 converts (a Fatal before). Repros `cross-references/shorthand_*`.
