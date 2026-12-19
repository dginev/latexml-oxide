  - **Text after a hidden block end starts its own line in algorithmicx listings**: in the noEnd style (algpseudocode
    `[noend]`, algpseudocodex's default, `\algtext*{EndWhile}`) `\EndWhile\Return b` puts "return b" on an unnumbered
    line of its own, as the PDF does; it was appended to the loop's last line. A hidden end followed only by a
    `\color`, an `\hspace` in a `\textcolor`, a `\tikzmark`, an empty `\hypertarget{t}{}` or an `\index` mark still
    leaves no line: the marks join the line above (a `\hyperlink` to the anchor still resolves), and algpseudocodex's
    right-aligned `\Comment` right after one stays on the line above, as tabto sets it. A `\hypertarget` holding
    text, a formula or a rule, a framed box (`\fbox{}`), a rule and a `picture` with a height keep their own line,
    as in the PDF. A `\label` on a line without a number (after a hidden end, or on a `\Statex` line) now refers to
    the last numbered line before it, so `\ref` prints that number instead of an internal id. Guards
    `perfect_kernel_batchalgxreturnend::*`.
