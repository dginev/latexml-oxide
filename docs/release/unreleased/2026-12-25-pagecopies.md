  - **A paper's own copy of its class** gives its figures their share of the column: aa, mn2e, svjour, svjour3, iopart, ieeeconf and
    AASTeX 5. Column, text width and body size are what the class file leaves, changed by the author or not; one without its size file states none.
    Without a copy these classes, aa apart, take the page the usual copies give.
  - **AASTeX's `\epsscale` and `\plottwo`** are followed: a plot has the size the paper gives it, and two plots share
    a row where TeX sets them on one line. A `{\centering …}` closed before its paragraph ends no longer lets a line end early.
  - **Class options with a space** (`\documentclass[11 pt]{amsart}`, `\ExecuteOptions{11 pt}`) work as in LaTeX, which removes it.
  - **elsarticle's `times`** no longer drops the options after it: `[times,12pt]` is a 12pt paper again.
