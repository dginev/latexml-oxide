  - **A reference name that refers to itself no longer stops the conversion**: a document that redefines a hyperref
    name in terms of itself, such as `\renewcommand{\subsectionautorefname}{\sf \subsectionautorefname}`, converted only
    up to its first subsection, where the conversion ran out of memory; LaTeX never uses that name unless an
    `\autoref` prints it. The same held for a name that stands for such a name (`\renewcommand{\subsectionautorefname}
    {\sectionautorefname}`, a `\let` copy of such a name while the name it copies is unchanged, and an enumerate item's name, which stands for
    `\itemautorefname`), and for two names that stand for each other, followed up to 32 names deep. Now the whole document converts, and each target whose name an
    `\autoref` prints, on which LaTeX never finishes, prints the number alone with one error. A name whose mention of
    itself TeX reads without expanding it (right after `\noexpand`, `\string` or `\meaning`, or as the name a `\def`,
    `\gdef`, `\edef`, `\xdef` or `\let` defines) is printed as before; a mention inside a `\def` body or as `\let`'s
    second operand still counts as naming itself. A caption or title name that names itself (`\figurename`,
    `\chaptername`) is left out of the caption or title with one error where each prints it, and with none for a
    counter that has no caption or title. Guards: `perfect_kernel_batchautorefself`.
