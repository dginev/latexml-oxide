  - **`\patchcmd` patches a macro whose body holds `\@ifundefined` again** (algorithm2e, subdepth, cleveref; a regression
    against 0.8.0). A `\@ifundefined` in the replacement, an `\index` entry or a `D` column's output mark is also kept as
    the document wrote it, no longer LaTeXML's internal `\lx@ifundefined`.
