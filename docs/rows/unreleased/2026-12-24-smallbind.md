## Rows

LONG_TAIL:

  - NATALIASSORT — [bib] under natbib's `[sort]` the keys of `\citetalias{b,a}` stay as written: their numbers are known in the
    post stage, which sorts inside one `ltx:bibref` only (1609.08395, astro-ph0407559); 1
  - ACLLATERCITE — [binding] acl2010, acl2012 and naaclhlt2016 set "(A, 2008; B, 2011)" with their own `\@citex` and `\@cite`
    over the kernel's `\cite`, ours prints "[A, 2008, B, 2011]" (1506.04334, 1601.06068, 1706.00374); CITELEAF's option D; 2
  - KLUWERCITE — [binding] kluwer.cls's `\cite{b1,b2}` prints "(Brill, 1992; Brill, 1994)" (its :2127-2129), ours
    "(Brill, 1992, 1994)" with natbib's comma. Synthetic; no change in 30 census papers; 1
  - SUPERCITEPALIAS — [bib] under natbib's `super` style `\citepalias` is raised in pdflatex, ours stands on the line, and its
    note prints ", p. 2" for " p. 2". Synthetic; 1
  - ACRONYMOPTIONS — [binding] acronym's `nolist` still prints the list and `printonlyused` the unused entries. Synthetic; 1
  - OVERLAYACCENTS — [math] `\middlebar`, `\middleslash` and `\strokethrough` of fdsymbol and MnSymbol stand above their letter,
    in TeX they go through it. Perhaps the combining character in the letter's own token. Synthetic; 1

## Closes

  - OLDFORMOPEN, NATALIASLIST, ACLSAMEAUTHOR, REGRES (its two true parts)
