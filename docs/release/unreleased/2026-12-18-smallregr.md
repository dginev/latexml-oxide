  - **A phantom's width inside a subscript or superscript is drawn at TeX's size**: a phantom holding spacing
    (`x_{\phantom{b\,c}d}`) was drawn about 30 % narrower in a script, 50 % in a second-level script.
  - **physics' `\exp[…]`, `\det[…]`, `\Pr[…]` read the bracket as their argument**: `\exp[2](x)` was read as
    exp squared applied to x; physics prints `exp[2](x)`, the bracket fencing the argument (`\sin[2](x)` is still sin
    squared).
  - **An author's affiliation line written `{\em …}` keeps its italic**: `\author{Ann Smith\\ {\em Some University}}`
    gave an upright affiliation, the `\em` applied twice.
