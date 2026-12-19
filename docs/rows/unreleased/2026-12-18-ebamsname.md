## Closes

  - EXTRABRACE M1 (amsart `\shorttitle` setter) and M6 (a copied class's name setter) of the rc2 regressions.

## Rows

LONG_TAIL:

  - NAMESETTERDEFAULT — [kernel] a heading whose name macro a class made a field setter (cimart.cls:133-143) gets no
    name from `digest_in_group` (the acknowledgements) and `\bibname` for `\refname`, not the binding's own default
    word; a `digest_in_group_or(token, default)` would give each binding's. Synthetic beyond 2606.20584. A name
    reading an undelimited argument after its optional ones (`\renewcommand\refname[1]{Refs#1}`,
    `\abstractname[2][Zf]{#1#2}`, `#1#{`) prints its own output in pdflatex ("Refs", "Sum", "Zf"); ours the default
    ("Bibliography", "Abstract"); review RC2REGR B S1; 1
  - AMSSHORTUPPER — [binding] amsart's `\maketitle` uppercases `\shorttitle` (amsart.cls:604
    `\uppercasenonmath`): pdflatex "[LONG TITLE]" after `\maketitle`, ours "[Long Title]" (review RC2REGR B N1); 1
  - ACKBODYABSORB — [binding] OmniBus `\acknowledgments{We thank X.}` under a cimart copy takes the following
    "Body." into `<acknowledgements>`; pdflatex sets it as body text (guard
    `perfect_kernel_batchebamsname::acknowledgments_name_setter_is_not_read` pins it). 2606.20584; 1
  - AMSNOTITLE — [binding] amsart without `\title` (or `\shorttitle` before it): pdflatex errs "Undefined control
    sequence" and "NO \title GIVEN", ours `\shorttitle` is `\@empty` and converts clean. Synthetic; 0
