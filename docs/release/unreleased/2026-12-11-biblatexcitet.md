  - **A textual biblatex citation prints its label**: under an alphabetic style, `\textcite{k}` and natbib=true's
    `\citet{k}` print "Sterling and Harper [SH21]" instead of "Sterling and Harper []", and an entry with a
    `shorthand` prints it under a numeric style too, "Univalent Foundations Program [HoTT]". A numbered entry and an
    author-year citation are unchanged. Guards: `perfect_kernel_batchbiblatexcitet`.
