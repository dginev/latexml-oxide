  - **A heading the paper redefines without a title keeps its label and its text.** After
    `\renewcommand{\subsection}{\par\refstepcounter{subsection}…}` the label's key or the next letter became the title and
    references to it dangled; it now has its number, its `[optional]` text as title and its label.
