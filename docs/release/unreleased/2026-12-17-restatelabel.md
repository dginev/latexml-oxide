  - **A theorem's thmtools `label=` key keeps its label under cleveref**: `\begin{theorem}[label=a]` (with `name=`,
    `restate=`, under `\newtheorem` or `\declaretheorem`) writes thm-kv's literal `\label{a}`, which cleveref's
    `\label[type]` reads as TeX does. The theorem was labelled `LABEL:` and every reference to it dangled; a key with `_`
    was also an Error. lipics-v2021 with `thm-restate` is covered too. Guard
    `perfect_kernel_batchrestatelabel::thmtools_label_key_under_cleveref_labels_the_theorem`.
