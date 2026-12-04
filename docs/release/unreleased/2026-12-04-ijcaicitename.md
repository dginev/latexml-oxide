  - **A document's own `\citename` under the ijcai style stands**, as with pdflatex: the binding borrows natbib, which
    no IJCAI style loads, so its `\citename` no longer swallows the paragraph (ar5iv issue 249). Repros
    `package-bindings/ijcai_*.tex`.
