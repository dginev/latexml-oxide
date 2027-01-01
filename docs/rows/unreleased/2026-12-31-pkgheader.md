## Rows

v0.8.2:

  - PKGCOPYTEXT — [bindings] what a renamed package itself changes in a command the binding owns is not seen: amsmath's with
    `\def\tagform@#1{\maketag@@@{[#1]}}` prints "(1)" for the PDF's "[1]", and a command it defines in its own `\AtBeginDocument` is
    undefined (1 Error, also where the raw reading had none). The declaration route does the same (OD 731 rules 2 and 5). Fix: let a text or form on a line of the copy's
    own stand, as 1768 lets `\the<ctr>` (`state.rs` `copy_number_forms_stand`). No paper seen; 1
  - PKGCOPYACCENT — [bindings] an amsmath copy read after the binding warns 11 times "Unable to redefine math accent \hat": amsmath.sty
    :756-796 looks for `\mathaccent` in the accent's `\meaning`, which our accents lack; TeX is silent. The raw reading gave the
    same 11 (0906.5255, 1306.1933). Fix: give the copy's read a `\meaning` that holds it, or decline `\set@mathaccent`; 3
  - PKGCOPYQUERY — [bindings] `\@ifpackageloaded{longtable}` is true after a renamed copy; LaTeX knows the copy's name alone
    (latex.ltx:18481-18486). Our own bindings ask the same question for the binding (`caption` for longtable, `elsart` for natbib),
    so the mark cannot just go. Fix: our bindings ask `load_recorded`, the mark stays the requested name's; also for copies known by
    their declaration. No paper seen; 1
  - PKGCOPYPASSED — [bindings] options passed to a copy's own name (`\PassOptionsToPackage{numbers}{mynatbib}`, or by a package that
    loads it) do not reach the binding, silently: author-year citations for the PDF's numbers; the load's own options do. The
    declaration route does the same. Fix, with OPTIONSPASSED: the route in `content.rs` hands over `opt@<copy>` too. No paper seen; 1

LONG_TAIL:

  - PKGCOPYSOURCE — [bindings] a package made of another's source without saying it is that file is read raw: fabntheorem.sty
    (ntheorem, 0912.5438, 143 Errors; 127 under ntheorem's binding), and one whose header is gone (a longtable: 30 Errors). Taking
    the source line for a name would lose jovcite.sty's own words ("Available from", 2410.17019). Fix to weigh: compare by lines with
    the source's package, and let PKGCOPYTEXT's own lines stand first; 1

## Notes

- PKGHEADER: 8,462 census papers ship a `.sty`; 70 have one whose header says it is another package we bind and that does not
  declare its name; 44 of them share half its lines. Of 103 papers converted, 18 take the new route (gr-qc0303091 is outside
  the census) and 10 pages change (0906.5255 in its formulas' TeX only). The bmvc2k_natbib.sty and NJDnatbib.sty papers, whose
  bindings answer already, are unchanged.
- No census paper loads a renamed class through a class of its own; the probe (REVTeX 4 under `\LoadClassWithOptions`) gets its
  affiliation.

## Closes

- CLASSCOPYWRAP (of CLASSCOPY's fragment): a renamed class that another class loads goes by its header. Guard
  `perfect_kernel_batchpkgheader::a_renamed_class_a_class_loads_keeps_its_affiliation`.
- pulongtable.sty (1501.03461), mywsamsmath.sty (gr-qc0303091): 87 Errors to 0; ctextemp_natbib.sty (1303.0681): its citations; poormath.sty,
  amsmathred.sty (hep-th0607027, 1306.1933, 1510.03229): their equation numbers. Guards `perfect_kernel_batchpkgheader`.
