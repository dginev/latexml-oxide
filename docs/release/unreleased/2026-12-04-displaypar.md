  - **A display does not run a document's own `\par`.** A display opened in a paragraph ran a redefined `\par`, so a
    `\par` that closes a group closed the display's (2 Errors at amsmath's `\]`); it now ends the paragraph as TeX
    does. Guard rows `package-bindings/amsmath_display_under_a_redefined_par.tex`.
