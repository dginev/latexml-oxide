  - **Theorems in a Theory and Applications of Categories (`tac`) paper are numbered as the journal's PDF numbers
    them**: tac.cls sets each theorem, definition or remark as a subsection heading, so it takes the next subsection
    number ("1.2. Definition."), and the subsections after it count it; after `\thirdleveltheorems` theorems are
    subsubsections ("1.1.2"), after `\firstleveltheorems` theorems are sections and remarks subsubsections. A paper's
    own `\newtheorem` follows the same rule, its shared-counter and numbered-within arguments ignored as tac.cls ignores
    them, and a switch re-numbers the theorems declared before it. Theorems were numbered on their own counters
    ("Definition 2"), so every theorem number, every reference to one and every later subsection number differed from
    the PDF. `\firstleveltheorems` is now defined. Guards: `perfect_kernel_batchtacthmnum`.
