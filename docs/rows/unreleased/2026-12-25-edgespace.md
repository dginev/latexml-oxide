## Rows

v0.8.2:

  - NUMEDGESPACE — [math] a space before a number goes into the number (`x=\ 2`, `\,0.5`: `base_xmath.rs`:849-866, Perl
    Base_XMath.pool.ltxml:513-518) and HTML drops a plain one: 645 of 1,341 such spaces, in 101 of 499 papers
    (1110.3839, 1811.08282, 1503.02603). Count a space into the number only when a digit or a separator stands further
    left; it changes what the parser sees (6 XML goldens, 12 tokens), so it needs a parse A/B; 1
  - EMPTYORD — [math] a written group leaves no trace in the XMath: `R={}&x` (25 of 1,500 papers with `align`: 2001.10150, 2507.10032,
    2309.05923) loses the space TeX sets before the empty Ord, `$=b$` keeps one TeX has only in `{}=b`. amsmath's own `{}` before a second
    cell too: `R=&-x` (46 of 859 papers: 2107.01775, 2103.06092, 1612.04382) has the relation's 2.78pt for TeX's 4.44 around the minus.
    Setting it there needs what the XMath lacks: `{-}x` (2508.17139), `\left.-x\right)`, `\binom`, `\qty(…)`, `\neg` have other
    classes. In `aligned` and `split`, `a={}&b` is 9.98pt for TeX's 13.33 (2609.31064; in `align` the cell's padding hides it).
    Record the group, and `\left.`, as `\mbox{}` is recorded; 1
  - MARKEDRELSPACE — [math] a space beside a marked relation is added to the relation's own: `a\;\overset{x}{=}\;b` is 23.91pt for TeX's
    18.89: the parser sets an invisible times on both sides, which takes class space and `\;`, and the `=` draws its own
    beside it; subtract that in `adjust_pair`'s invisible-operator branch, or read `\overset{x}{=}` as a relation; 1
  - RELGLUE — [math] `\colon`, `\implies`, `\impliedby` and `\iff` lack the glue their definitions hold (amsmath `\mskip6mu`,
    `\;` on both sides; `math_common.rs`:888, `amsmath_sty.rs`:2328, as Perl), so before an `&` in `aligned` they stand 2 to
    14pt too narrow: 2304.03539, 2211.09194, 2109.05369 (9 of 741 papers); 1
  - MARKEDBIN — [math] Chrome gives a `+` or `−` with a script or a mark (`a+_nb`, 11.55pt for TeX's 17.67; `\overset{x}{+}`)
    no class space, Firefox does; write it as `lspace` and `rspace`. `a\mathbin{\;\circ\;}\;b` keeps one of its two spaces.
    One function from an XMath item to its TeX class, for boxes too (`\mathrel{\raise1pt\hbox{$x=$}}`, 1106.1903), would
    replace `with_class_of_nucleus`, `item_atom_type` and the drawn `_role`; 2
  - ARRAYCELLEND — [math] the author's space at the end of an `array` cell (`{r}` `x\quad`: 10.00pt in TeX, 0 here and in Perl), and an `@{\hskip 2mm}` (2604.21795), is dropped:
    `rspaces` holds it together with the template's `@{…}` and `\arraycolsep`, which the page's column gap stands for (issue 695's
    guard). `\lx@column@trimright` (`tex_tables/cell_end.rs`) sees where the author's ends and could mark it; 1

## Notes

- EDGESPACE: `latexml_post/src/mathml/edges.rs` notes the space at the edges of each list on the walk, takes the dictionary's from
  an operator there, and `boxes::set_noted_spaces` writes the `<mspace>`s last. A nucleus under a mark and an `\operatorname`'s are walked
  as lists (`walk_nucleus`). An absorbed operator's two spaces go to the operands beside it
  (`latexml_math_parser/src/parser/absorbed.rs`).
- PAGEOVERFLOW (`2026-12-11-ar5ivaudit.md`), add 2211.15594 (5.2.33): a display's trailing blank ends at the column's edge in TeX, which
  repacks a display wider than the line to exactly the line (tex.web §1201).
