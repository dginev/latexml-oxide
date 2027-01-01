## Rows

v0.8.2:

  - PKGCOPYREAD — [bindings] a renamed package with a line added, moved or removed, or a date only its run can tell, is read after
    its binding, and 13 of the 342 bound packages are not made for that: mdframed 17 Errors (`\lx@graphics@if@epstopdf@driver` on
    the page), ntheorem 10, calc 6 ("reserves the command name `\widthof`"), changes 5, datetime and xwatermark 3, etoc and textcase
    2, amsrefs, listings and mathtools 1; german and ngerman print `=‘” ”`. Read raw alone they gave 0 (ntheorem 1); pdflatex gives
    0. caption gives 21 and rotfloat 2 either way. A copy with the same code lines in the same order is not read (OD 1560), unless a
    byte-order mark, tabs for blanks or an `\endinput` at the end of a code line hides it. One paper: math0604085's
    amsrefs.altered.sty, with lines changed (4 Errors, 0.8.0 too). Fix to weigh: read only the copy's own definitions, which
    `own_file.rs` can tell; 2
  - PKGCOPYBESIDE — [bindings] where a renamed copy and the paper's own file of the original's name are both loaded, only one is
    read, TeX reads both: copy first, a command of the other is undefined (1 Error for 10 of 12 packages tried, 0 in 0.8.0); the
    paper's file first, the copy's environments are (algorithmic: 5 Errors, the listing lost), as in 0.8.0 and for a copy with more lines
    added than it kept. Fix: a later request for the paper's own file still reads that file. No paper among the 8,459 that ship a `.sty`; 1
  - PKGCOPYGAP — [bindings] commands a package defines and our binding lacks: acronym's `\Aclua` (1 Error), stix's `\checkmark` and `\yen`
    (2), newverbs' `\collectverb`; pdflatex sets them, 0.8.0's bindings lack them too. A verbatim renamed copy had them while it was
    read after the binding and now lacks them, as the package's own name does: for 55 of the 342 bound packages the reading had defined a
    command more (an upper bound: siunitx's `\decid` is none of TeX's either). Fix: the bindings gain the commands; for copies,
    PKGCOPYREAD's reading of definitions alone fills them. None of the 5 census papers with such a copy uses one; 2
  - PKGCOPYTEXT — [bindings] what a renamed package itself changes in a command or text the binding owns is not seen, without a sign:
    appendix.sty with `\appendixpagename` "Supplementary Material" prints "Appendix", where the raw reading and 0.8.0 had the PDF's text;
    amsmath's with `\def\tagform@#1{\maketag@@@{[#1]}}` prints "(1)" for "[1]"; a command it defines in its own `\AtBeginDocument` is
    undefined (1 Error, also where the raw reading had none). A line it removed is not seen either: amsthm's without the `\itshape` of
    `\th@plain` sets its theorems italic, TeX and the raw reading upright. The declaration route does the same (OD 731 rules 2 and 5).
    Fix: let a `\…name` text or a form defined on a line of the copy's own stand, as 1768 lets `\the<ctr>` (`state.rs`
    `copy_number_forms_stand`); a removal needs the two definitions compared. No paper seen; 1
  - PKGCOPYACCENT — [bindings] an amsmath copy read after its binding (PKGCOPYREAD) warns 11 times "Unable to redefine math accent \hat":
    amsmath.sty:756-796 looks for `\mathaccent` in the accent's `\meaning`, which our accents lack; TeX is silent. An old copy's raw
    reading gave the same 11 (0906.5255, 1306.1933), a copy of TeX Live's current file none. Fix: give the copy's read a `\meaning` that
    holds it, or decline `\set@mathaccent`; 3
  - PKGCOPYQUERY — [bindings] `\@ifpackageloaded{longtable}` is true after a renamed copy; LaTeX knows the copy's name alone
    (latex.ltx:18481-18486). Our own bindings ask the same question for the binding (`caption` for longtable, `elsart` for natbib),
    so the mark cannot just go. Fix: our bindings ask `load_recorded`, the mark stays the requested name's; also for copies known by
    their declaration. No paper seen; 1
  - PKGCOPYPASSED — [bindings] options passed to a copy's own name (`\PassOptionsToPackage{numbers}{mynatbib}`, or by a package that
    loads it) do not reach the binding, silently: author-year citations for the PDF's numbers; the load's own options do. The
    declaration route does the same. Fix, with OPTIONSPASSED: the route in `content.rs` hands over `opt@<copy>` too. No paper seen; 1

  - NTHMSTDNUMBER — [binding] `\usepackage[standard]{ntheorem}`: a `\newtheorem{thm}{Theorem}` of the document loses its number
    ("Theorem (Note)" for "Theorem 1 (Note)") and each theorem ends in □ or ■, which pdflatex prints only under `[thmmarks]`: the
    style and symbol ntheorem.std sets last stay in force (`ntheorem_sty.rs`). 0.8.0 the same. No paper searched; 1

LONG_TAIL:

  - PKGCOPYSOURCE — [bindings] a package made of another's source without saying it is that file is read raw: fabntheorem.sty
    (ntheorem, 0912.5438, 143 Errors; 127 under ntheorem's binding), and one whose header is gone (a longtable: 30 Errors). Taking
    the source line for a name would lose jovcite.sty's own words ("Available from", 2410.17019). Fix to weigh: compare by lines with
    the source's package, and let PKGCOPYTEXT's own lines stand first; 1

## Notes

- PKGHEADER: 8,462 census papers ship a `.sty`. In 22 the route by header is open to one (it says it is another bound package, does not
  declare its name, and half its lines are that one's); 17 take it, and gr-qc0303091, outside the census. The
  bmvc2k_natbib.sty (23 papers) and NJDnatbib.sty papers, whose bindings answer already, are unchanged.
- All 342 bound packages whose header names themselves, renamed without another change, give the Errors and words of the original's own
  name (two with LaTeX's Warning that the file declares another name); 265 gave the same Errors, Warnings and words before PKGHEADER.
- No census paper loads a renamed class through a class of its own; the probe (REVTeX 4 under `\LoadClassWithOptions`) gets its
  affiliation.

## Closes

- CLASSCOPYWRAP (of CLASSCOPY's fragment): a renamed class that another class loads goes by its header. Guard
  `perfect_kernel_batchpkgheader::a_renamed_class_a_class_loads_keeps_its_affiliation`.
- pulongtable.sty (1501.03461), mywsamsmath.sty (gr-qc0303091): 87 Errors to 0; ctextemp_natbib.sty (1303.0681): its citations; poormath.sty,
  amsmathred.sty (hep-th0607027, 1306.1933, 1510.03229): their equation numbers. Guards `perfect_kernel_batchpkgheader`.
- ctextemp_siamltex.cls, a class whose header follows CTeX's stamp: 1806.10750 8 Errors to 0, 1810.06705 14 to 0.
