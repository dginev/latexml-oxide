  - **A journal's class built on `elsart` keeps its addresses**: a class or package a paper ships over a base that TeX Live
    no longer has, restating that base's commands, is read after our binding of the base instead of over it: the
    addresses are back and the undefined-command Errors gone, the file's own commands kept (a regression against 0.8.0).
