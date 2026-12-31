  - **An `\item` of an unnumbered list steps no counter the document can see**: a list inside a floatrow box no longer
    raises "No counter '@itemi' defined", and a document's own wrapper of `\refstepcounter` sees LaTeX's steps only.
