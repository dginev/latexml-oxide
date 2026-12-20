  - **A cited label ending in an accent no longer errs under hyperref.** hyperref's citation link ends the label
    with `\Hy@xspace@end`, which a label's last `\c` or `\'` takes as its argument: the citation prints "K¸" as
    pdflatex does, instead of two errors and a lost accent; without hyperref TeX's errors stay.
