  - **amsart's `\shorttitle` and a class's name setters read no argument.** Under amsart, amsproc and amsbook,
    `\shorttitle` is the short title `\title` stored (the title itself when no short one is given), so a
    `\markboth{\shorttitle}{\shorttitle}` converts without errors. A class that turns `\abstractname` or
    `\acknowledgmentsname` into a one-argument setter no longer has the abstract or acknowledgements heading read the
    text after it: the abstract keeps the name "Abstract", the acknowledgements no name. Guards in
    `perfect_kernel_batchebamsname`.
