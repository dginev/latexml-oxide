  - **hyperref loads under a document's active `<` or `>`.** The hyperref binding's own TeX code was read with the
    document's catcodes, so a document that made `<`, `>` or `-` active before `\usepackage{hyperref}` broke the
    binding's control-sequence names, with errors at the load and the rest of the document lost. The binding now reads
    its code that spells those characters under hyperref's own catcodes (`\Hy@SetCatcodes`) and gives the document its
    catcodes back. Guard
    `perfect_kernel_batchr423fix::hyperref_code_reads_under_its_own_catcodes`.
