  - **AAS journals cite in the order written**: AASTeX and emulateapj papers print `\citep{z,a1,bg}` as "(Zed 2020;
    Ahmad et al. 2025a; Brown & Green 2019)", and numbered citations as "[3, 1]", with natbib's sorting off as the
    classes set it; before, the citations were sorted into the bibliography's order. An emulateapj copy from before
    2009 still compresses a run of numbers, "[1–3]", as it does in LaTeX. Guards:
    `perfect_kernel_batchclasscitestyle::{aas_citations_keep_source_order, aas_old_emulateapj_copy_keeps_compression}`.
  - **JFM papers cite author-year**: a Journal of Fluid Mechanics paper (`jfm` class) that loads
    `\usepackage[numbers]{natbib}` cites "Han et al. (2022a)", as the class makes it at the start of the document,
    where it cited by number and lost the year letter. Guard:
    `perfect_kernel_batchclasscitestyle::jfm_class_cites_authoryear_over_numbers`.
  - **mn2e citations print no comma before the year**: `\documentclass[usenatbib]{mn2e}` cites "(Han et al. 2022a)",
    as the class sets it, where it printed natbib's default "(Han et al., 2022a)"; an mn2e bibliography is headed
    "REFERENCES", as the class heads it, with or without `usenatbib`. Guard:
    `perfect_kernel_batchclasscitestyle::mn2e_usenatbib_citation_punctuation`.
