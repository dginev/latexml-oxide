## Rows

Residuals found by REGTAILFM's probes; each is the same on main 24cb901038d.

LONG_TAIL:

  - CCCSELFEMAIL — [frontmatter] a class whose title-page macro defines its contact command itself before it prints a
    rerouted setter's store (`\def\maketitle{\def\saved@title{\def\email####1{\unskip\\E-mail: {####1}}…\the\@afflist}}`)
    is read by the title page's own e-mail reading (`own_email_properties`): `\affiliation{Univ A, Town\email{ann@a.org}}`
    gives affiliation "Univ A" and e-mail "Townann@a.org" (pdflatex: "Univ A, Town", "E-mail: ann@a.org"), 0 errors.
    Catalog repro `sectioning-frontmatter/contact_store_printer_defines_the_command.tex` (RED); no paper known; 1

## Notes

  - REGTAIL: the `\@metaauthor` 5 (snapshotmfo.cls: 2404.01190, 2403.06344, 2407.16648, 2405.13709, 2408.09294) and
    `\email` 4 (cccconf.cls: 1504.04240, 1505.00430, 2506.09623, 1905.10118) clusters are fixed by REGTAILFM (each 1 → 0
    errors), so 190 → 181 of the 192 still err; NOLTAAUTHOR stays open.
