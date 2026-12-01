  - **A theapa citation stored by `\protected@edef` stays whole and reads its punctuation where it is used.** theapa
    declares every citation form robust, and the binding now protects them. A `\citeA[see \cite{a,b}]{c}` stored this
    way gave three errors and raw text; it now prints the citation whole, "Smith et al. (2003, see (Smith et al., 2001;
    Roe, 1999))" when the works were cited before (at a first citation pdflatex prints the full authors, OD #1182). A
    stored citation now uses the separator set by `\citepunct` where it is printed, not where it was
    stored. Guard: `perfect_kernel_batchtheapa::theapa_nested_citations_keep_their_separators`.
