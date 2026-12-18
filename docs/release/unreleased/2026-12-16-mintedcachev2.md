  - **minted listings keep their colours from the cache a paper ships, in either minted layout.** A paper that ships
    minted 2's Pygments cache (`_minted-<jobname>/`, `<style>.pygstyle`, `listing<N>.pygtex`), a cache in its own
    `cachedir`, or one written for a style named with `\usemintedstyle` or `style=`, now shows its code listings and
    `\mintinline` snippets in the colours the PDF has, where only minted 3's `_minted/default.style.minted` was read
    before. Numbered (`linenos`) listings keep their line numbers when coloured. A listing whose `mathescape`,
    `texcomments` or `escapeinside` puts TeX in the code is typeset as before, its math shown as math, without colours;
    an escape character or a `$` that Pygments printed as code stays coloured code. A listing under `gobble` now finds
    its cached body, so it is coloured with the columns minted removed.
