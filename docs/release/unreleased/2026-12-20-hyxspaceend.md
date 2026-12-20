  - **A cited label ending in an accent no longer errs under hyperref.** hyperref's citation link ends the label
    with `\Hy@xspace@end`, which a label's last `\c` reads ("K¸" as in pdflatex); without hyperref's `\bibcite` at
    `\begin{document}`, TeX's errors stay. xspace's `\xspaceaddexceptions` takes effect.
