  - **Under `\documentstyle`, `\newenvironment` no longer replaces an environment that is already defined**: it is
    refused with an Info, as under `\documentclass` and as in Perl LaTeXML. (LaTeX also refuses the `\begin` code, with
    "Command … already defined", but takes the new `\end` code; LaTeXML keeps both old ones.) The 2.09 compatibility
    mode still lets `\newcommand` replace a defined command, as Perl does. An environment name taken only by LaTeXML's
    autoload of a package (`{align}` before amsmath is loaded), or by a plain TeX command (`cases`), is still the
    author's. Under an AMS class's `\documentstyle` (amsart, amsproc, amsbook) there is no `{proof}`, as the class's own
    compatibility code removes it, so the paper's own `\newenvironment{proof}` is its proof; amsthm loaded under any
    other `\documentstyle` keeps its proof, as in LaTeX, also after amsaddr. Guards
    `perfect_kernel_batchnewenvcompat::*`.
