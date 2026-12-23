## Rows

v0.8.2:

  - PARBOXMATHWRAP — [math] a `\parbox`, `minipage` or `\vbox` in a formula never wraps: a 2cm `\parbox` over a brace is one line of 76px, two in the
    PDF (1304.1952 Eq. 25); two such labels under neighbouring braces run into each other; 1

LONG_TAIL:

  - SUBSCRIPTINSCRIPT — [engine] `\textsubscript` or `\textsuperscript` in a box of a script is drawn at 8.3pt, the browser's
    `<sub>` of the text's 10pt; TeX 7pt (`\fontsize\sf@size`); outside math the same 8.3 for 7 (2210.06162); 1
  - NFSSINFORMULA — [engine] `$\usefont{OT1}{cmss}{bx}{n}\mbox{a}$`, `\fontfamily{cmtt}\selectfont` and plain's `$\bf\hbox{a}$` in a formula do not
    change the box's family or weight; 1
  - THIRDLEVELSIZE — [post] `x_{\text{a$y_{\mbox{b$z_{\text{c}}$}}$}}` draws c at 3.75pt, TeX 5: no size is stated at the third level; 1
  - CFRACTEXT — [math] `\cfrac{\mbox{a}}{\text{b}}` draws b at 7pt, TeX 10; 1

## Notes

- `1ex` and `1em` in a script are measured in the script's math font; TeX reads `\font`, the text font: `x_{\rule{1ex}{1ex}}` is 3.0pt, TeX 4.3.
- Firefox draws no script below 6.7pt, so a text box in a third-level script, `x_{y_{z_{\mbox{q}}}}`, is 13.3pt there (Chrome 10).
- `\boxed`, `\tagform@` in a script are 7pt for 10; `\text{\cite{…}}` there 10 for 7 (the parts INNERSTYLE does not have).
- `x_{\small\text{b}}` is 9pt, TeX 7 (`\text` reads the math sizes of the formula's end); `$\footnotesize\mbox{b}x$` draws x at 8pt, TeX 10.
- `\scaleto{…}{5pt}` in a script is 7pt, TeX 5.7: the binding does not measure its object.

## Closes

  - HBOXSCRIPT, HBOXINSCRIPT, SCRIPTHBOX, BOXSIZESWITCH (KNOWN_PERL_ERRORS #1596; 1609.02787, 1701.01386, 1110.4868). Guard repros
    `boxes-groups/*_in_a_script*`, `boxes-groups/attack_*`
