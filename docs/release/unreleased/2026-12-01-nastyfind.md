  - **A TeX input whose name holds `` ` ``, `$`, `;`, `|`, `<`, `>` or `"` is found as pdflatex finds it.** The file
    finder took such a name for missing before looking for it, so `\input{a>b/part}`, `\IfFileExists`, `\include`,
    `\verbatiminput` and `\usepackage{a>b}` lost a file pdflatex reads (Perl too, but for the raw `.sty`). The name
    is now looked for like any other: in the source and `--path` directories, then by kpathsea, which expands a
    `$TEXMFDIST` in it as pdflatex does; a confined conversion still never asks kpathsea for a name holding these
    characters. A `|`-led name is a file's name, as in pdflatex without shell escape (`\input{|touch x}` reads the file
    `|touch x.tex`), and nothing runs. A name holding a NUL, CR or LF is still never looked for.
    `\IfFileExists{"name"}` drops the quotes, as latex.ltx does. Guards
    `perfect_kernel_batchnastyfind::batchnastyfind_odd_character_names_are_found_as_pdflatex_finds_them`,
    `perfect_kernel_batchnastyfind::batchnastyfind_confined_odd_names_run_nothing_and_stay_in_the_roots`.
