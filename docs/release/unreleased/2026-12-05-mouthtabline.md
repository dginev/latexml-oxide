  - **A line of only blanks with no catcode-5 end-of-line character yields no token**, as in TeX: a tab-only line under
    `\endlinechar=-1` read as a space (a pgfplots table repeated its last point per such line), and under expl3's
    ignored `\endlinechar` a `\read` ran on into the next line. KNOWN_PERL_ERRORS #1387.
