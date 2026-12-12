  - **A wide space stays in a formula that does not parse.** A space of 10pt or more between two items (a `\quad`,
    a `\qquad`, mathpartir's `\hskip` between premises) is read as punctuation; when the formula then failed to parse,
    that space was lost and its two sides ran together ("Σ⊢ΓΓ;Σ⊢τ::⋆x∉Γ" in an inference rule's premises). It now
    stays where it stood, a `<mspace>` on the page, in the formula and in a failed argument (a subscript, a numerator),
    as Perl LaTeXML keeps it. Guards: `perfect_kernel_batchmathkludgehint`.
