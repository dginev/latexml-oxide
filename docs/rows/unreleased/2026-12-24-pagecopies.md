## Rows

v0.8.2:

  - PAGECOPIES2 — [figure model] a paper's own copy of another class states its page by the same one line in the binding
    (`take_page_of_copy`): 354 of 365 measured papers right (epl2, siamltex, ws-*, jfm, lipics). It would be wrong for sn-jnl, PoS, JHEP,
    JHEP3, agutexSI2019 and WileyASNA, whose copies choose their size or columns by what our base class has set already (`\@ptsize`);
    those that say `\LoadClass[twocolumn]` may be right by now (`copy_loads_class`): measure again; 2
  - EAPJPREPRINT — [figure model] an `emulateapj.cls` copy under `preprint` is one column in TeX and two here (1005.5169: plots
    104.2pt wide where TeX has 218.1pt); 1
  - PAGECOPYLATE — [figure model] a page the copy sets in `\AtBeginDocument` or its `\maketitle` is not seen:
    `\AtBeginDocument{\twocolumn}` or `\twocolumn[…]` in `\maketitle` over a 420pt text states 42 where TeX has 20;
    `\onecolumn` after a `\textwidth`, `\columnwidth` and `\normalsize` there too (no paper among 635); nor is the
    document's own `\AtBeginDocument{\renewcommand\normalsize…}`, or a `\PassOptionsToClass{12pt}{article}` before
    `\documentclass`. Withhold the page when the copy defers code that touches it, as svjour does by hand for
    `epjCONF`; 1
  - MN2EGEOMPAPER — [figure model] mn2e under a geometry call that names the paper states no column: `[a4paper]{mn2e}` with
    `margin=0.8in` is 25.438 in TeX, `[a4paper,margin=1in]{geometry}` 23.832 (1506.01031); 1
  - AASLONGABSTRACT — [figure model] AASTeX 5.2's `longabstract` turns the page after the title (aastex.cls:331-342, a title the
    first `\section` prints where the paper has no `\maketitle`), ours at `\begin{document}`: a float before the title states the
    half column (no paper known with the option); 1

## Notes

  - aa without a copy stays withheld: its version is not known, and v4 to v7 have other columns than v8 on.
  - svjour under `epj` states its page; `epjCONF` and `webconf` turn to two columns in their own `\maketitle` (0912.3665) and state none.
  - A width that a macro or register holds, changed inside one figure (`\def\w{.3}…\def\w{.6}`), states no share: the float reads its
    widths again where it ends.
  - mn2e, which sets no paper, states no page under geometry, nor where geometry's own text width would tell it (`total=`, 1210.3591;
    `totalwidth=`, 1903.10110).
  - A copy of AASTeX 6 or later under the name `aastex.cls`, and one beside emulateapj, is not read: its page is the binding's.

## Closes

  - CLSOPTSPACE; LINEPAGECOPY for the seven classes, the others in PAGECOPIES2.
