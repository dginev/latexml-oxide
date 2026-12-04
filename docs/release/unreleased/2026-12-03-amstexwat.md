  - **AMS-TeX macro files that read amsppt's internals no longer loop.** The bindings define the amstex.tex and
    amsppt.sty utilities such files test (`\eat@`, `\true@`, `\notempty`, the environment stack, `\itembox@`), and
    `\tenpoint`/`\eightpoint` make their font switches through `\textonlyfont@`, as amsppt.sty does.
