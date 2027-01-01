- **A heading the paper redefines without a title keeps its label and its text**: after
  `\renewcommand{\subsection}{\par\refstepcounter{subsection}…}` the label's key or the next letter became the title and
  references to it dangled; it is now an element with its number, its `[optional]` text as title and its label.
