  - **Inserted XML keeps its namespaced attributes.** An element a binding inserts with `insertXML` keeps its `xml:lang`
    and `xlink:href` (dropped, or kept as a bare `href`, before), as in Perl; an `ltx:` element inserted where the schema
    forbids it (a paragraph in a paragraph) now warns. Guards: the `rhai-bindings` guard rows.
