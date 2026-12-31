  - **A character declared with `\DeclareUnicodeCharacter` stays itself in `\edef`, `\write` and a PDF title**, as in LaTeX
    since 2022: siunitx with `°` or `Ω` declared as `\degree` or `\ohm` no longer runs without end, and case changes go by
    the character (`\MakeUppercase`, `\text_uppercase:n`, `\MakeTitlecase`), Greek by the language in force.
