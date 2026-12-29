  - **Row-owning `@panelcols` boxes holding tables keep flex-panel layout**: Excluded unframed `@panelcols`
    `ltx:inline-block` elements from the `LaTeXML-structure-xhtml.xsl` table-wrapper override so they route through
    `LaTeXML-misc-xhtml.xsl`'s `box_content`, preserving `ltx_flex_figure` alongside real HTML `<table>`s.
