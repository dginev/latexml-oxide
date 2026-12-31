## Rows

v0.8.2:

  - AMSPPTPROTECTEMPTY — `\let\protect\empty` (label.def's shape) under `\documentstyle{amsppt}` with `\_` or `\$`: a
    Fatal (on 0.8.0 too), pdftex clean: the LaTeX pool's robust wrappers run the document's `\protect` and call
    themselves. Cure: when the AMS pool arrives on a loaded LaTeX pool, every wrapper `\X` is let back to its `\X␣`, as
    `amstex.rs` does for `\-`. Minimal input: `\input amstex \documentstyle{amsppt} \let\protect\empty \document a\_b
    \$5 after \enddocument`; 2
  - AMSLATEXNAMESLATE — as in Perl: an AMS pool that arrives after the document's own definitions (`\input amstex` below
    them) replaces those of names only LaTeX's amsmath has, `\eqref`, `\And`, `\substack`, `\genfrac`, `\lvert`,
    `\square`, `\mathbb`, … (pdftex keeps them; `\[` and `\]` are kept). No paper known (47 of the census read). Minimal
    input: `\def\eqref#1{(#1)} \input amstex \eqref{a} \bye`; 1
  - NEGTHICKTEXT — as in Perl (latex_constructs.pool.ltxml:2472): `\negthickspace` in text prints a U+2004 space where
    TeX kerns back (amstex.tex:316, latex.ltx's `\tmspace`); `\negmedspace` prints nothing. Minimal input: `a\negthickspace
    b`; site `sect07.rs` `define_negative_tmspaces`; 1

## Notes

- The wrapper test is `latex_bootstrap.pool_loaded` (set as the LaTeX pool is entered), not `LaTeX.pool_loaded`, set
  after the pool's body has run: that one would take the wrapper from the pool's own 96 robust definitions.
