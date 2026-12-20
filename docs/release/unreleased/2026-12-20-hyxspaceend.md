  - **A cited label ending in an accent no longer errs under hyperref.** hyperref's citation link ends the label
    with `\Hy@xspace@end`, which a label's last `\c` takes as its argument ("K¸" as in pdflatex); without hyperref,
    or under a `\bibcite` defined after it, TeX's errors stay. xspace's `\xspaceaddexceptions` now takes effect.
