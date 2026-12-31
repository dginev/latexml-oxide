  - **A plain TeX document that reads babel's files keeps its text.** `\AtBeginDocument` is no longer defined in a plain
    document, so files that tell LaTeX from plain by that name (`\input plainenc`, a language file by `\input`) take
    their plain branch; a plain document that calls the name gets TeX's Error, and before `\documentclass` it is LaTeX's.
