  - **etoolbox patches a macro whose body holds a `^^J`** (cuted, bigfoot; a regression of `\patchcmd` against 0.8.0; new for
    `\ifpatchable`, `\pretocmd`, `\apptocmd`, `\robustify`): `\scantokens` with `\newlinechar` or `\endlinechar` switched off
    now cuts its text into lines as eTeX does. A `\ ` that ends a listings escape or a `\ch{…}` keeps its space.
