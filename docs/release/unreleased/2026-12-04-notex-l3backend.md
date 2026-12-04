  - **With no TeX tree, a conversion is Warning-free.** `\begin{document}` skips the expl3 backend load when its
    `l3backend-<driver>.def` cannot be found (an Info says so), not warning `missing_file:l3backend-pdftex`; with a
    tree the output is unchanged. `tools/artifact_check.sh notex` fails on a hello or expl3 Warning.
