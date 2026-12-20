  - **A malformed `.bib` field no longer raises TeX errors**: a document whose `.bib` we read without a `.bbl` gets its
    bibliography with no Error from the fields' contents. A Google Scholar title's `$$` that TeX never closes
    (`$$$\backslash$Lambda $$`) is an empty formula and text, not a display, while a real `$$x^2$$` stays a display, and
    a field such as `G{\"}unther` or a one-argument `\href{url}}` keeps its entry whole and logs a Warning naming the
    entry. The same text in the document or in a shipped `.bbl` still errs, as pdflatex does. Guards in
    `06_cluster_bibliography` (`bib_field_*`).
