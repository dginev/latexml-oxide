  - **Scientific Word's tcilatex.tex defines its `\Q…` fractions, `\stackunder` and `\Sb … \endSb`** where each was an
    undefined-command error: `\QATOP{n}{2}`, `\QATOPD\{ . {a}{b}`, `\QDABOVE{1pt}{a}{b}` are the file's `\atop`,
    `\…withdelims` and `\above` fractions whatever was loaded first; `\stackunder`, `\sum\Sb j=1 \\ j\neq i \endSb`
    (a two-row script), `\overarrow` and `\underarrow` only when no AMS package (amsmath, amstex, amsgen) came before
    `\input{tcilatex}` and the paper's own copy loads no amsmath, as the file's guard decides, so an author's later
    `\newcommand` of these names stands.
  - **An AMS package a class or package binding loads where the original does not counts as not loaded**, as in TeX:
    after `\documentclass{spie}` (and the other classes whose binding loads amsmath for papers that use it unloaded),
    `\usepackage{amsthm}`, `\documentclass{llncs}` or `\usepackage[all]{xy}`, `\@ifpackageloaded{amsgen}` (and amstext,
    amsbsy, amsopn) is false until the document loads one, so tcilatex.tex's guard reads what TeX loaded.
