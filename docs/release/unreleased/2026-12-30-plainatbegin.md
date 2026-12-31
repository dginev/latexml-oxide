- **A plain TeX document that reads babel's files keeps its text** (`\input plainenc` of cyrplain, a language file by
  `\input`): `\AtBeginDocument` is no longer defined in a plain document, so files that tell LaTeX from plain by that
  name take their plain branch; a plain document that calls the name itself gets TeX's undefined-command Error.
