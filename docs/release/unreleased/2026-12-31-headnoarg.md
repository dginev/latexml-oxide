  - **A heading the paper redefines without a title keeps its label and its text.** After
    `\renewcommand{\subsection}{\par\refstepcounter{subsection}…}` the label's key or the next letter became the title and
    its references dangled; it now has its number, `[optional]` title and label. `\patchcmd` finds a redefined heading's text.
