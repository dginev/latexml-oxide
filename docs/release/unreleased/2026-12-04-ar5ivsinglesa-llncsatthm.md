  - **llncs's theorem starts `\@Thm` and `\@spthm` are defined**: a paper's own environment over them (a restated
    lemma) keeps its head, as pdflatex prints it. Repro `class-bindings/llncs_thm_restated_by_the_paper`;
    KNOWN_PERL_ERRORS #1383.
