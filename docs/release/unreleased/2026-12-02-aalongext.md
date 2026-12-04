  - **A shipped file that loads the very package or class it declares is read as that file's extension.** A paper's
    `.sty` that declares itself a bound package (`\ProvidesPackage{longtable}`) and loads it (`\RequirePackage`,
    `\RequirePackageWithOptions` or `\usepackage` of that name), or a `.cls` that declares a bound class and loads it
    (`\LoadClass`, `\LoadClassWithOptions`), is now read raw under its own name, as TeX reads it: its load loads the
    binding, and its later definitions stand for the document. It was read as the binding's stand-in copy, whose
    redefinitions of the binding's commands held only inside its own code. A&A's `aalongtable.sty` now sets its long
    tables in one column from the first one on, with a page break, and no longer logs longtable's "not in 1-column
    mode" check; a wrapper that defers `\RequirePackageWithOptions` of the package it declares to `\AtEndOfPackage`
    now loads that package, where its commands were undefined. A load in a message's text (after `\protect`,
    `\string`, `\token_to_str:N` or `\cs_to_str:N`) or after the file's own `\endinput` does not count; a load after a
    load guard's `\endinput` inside a conditional, a load written over several lines, and one an `\edef` makes with
    `\noexpand` do. A `.cls` that `\RequirePackage`s the name it declares loads a package, so it stays a copy.
    longtable's "not in 1-column mode" check stayed an Info here: a paper's own longtable copy without the check,
    declared longtable under another name, still got the binding's check, where an Error would be false (see the next
    entry on a paper's own longtable).
    (OXIDIZED_DESIGN_DIVERGENCES #731 rules 0 and 12, #1118, #1197; guards `perfect_kernel_batchaalongext::*`.)

  - **An A&A v9 `\longtab{…}` or `\longtab[…]{…}` keeps its body's declarations to itself.** A `\footnotesize`, a
    `\def` or a flag set in the table's body no longer holds for the rest of the document, as aa.cls sets the body at
    the document's end; the paragraphs after the table keep the document's size. (OXIDIZED_DESIGN_DIVERGENCES #1197;
    guard `perfect_kernel_batchaalongext::aa_v9_longtab_body_is_grouped`.)
