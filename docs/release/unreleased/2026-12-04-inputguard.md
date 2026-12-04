  - **A second `\input amsppt.sty` stops at amsppt's own reload guard**, so the document's definitions made since are
    kept, as in TeX; files without such a guard are still read again. OXIDIZED_DESIGN_DIVERGENCES #1208; guard rows
    `package-bindings/input_of_a_loaded_binding_keeps_the_documents_definitions.tex`.
