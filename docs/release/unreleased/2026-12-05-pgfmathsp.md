  - **pgfmath computes on scaled points, as pgf does**: every operand and result is rounded to sp and every function is
    pgf's own algorithm, so its values are pdflatex's in all but 8 of 4,000 sampled expressions (`int(100*sin(30))` is
    50, `500/3.3` 151.51501, `sqrt(2)` 1.41421) and an overflow is TeX's `\maxdimen` with its Error; a tikz anchor whose
    corners cancel no longer overflows. KNOWN_PERL_ERRORS #1391.
