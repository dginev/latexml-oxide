  - **Labelled blocks and raw markup inside math text boxes keep their IDs and resolved labels**: an `ltx:` subtree
    cloned into `<m:mtext>` (such as a labelled equation in a `\parbox` inside inline math) now registers its targets
    during scanning so `\ref` resolves its number, and preserves uniquified `xml:id`/`fragid` attributes (matching Perl
    LaTeXML's `cloneNode 'nest'`).
