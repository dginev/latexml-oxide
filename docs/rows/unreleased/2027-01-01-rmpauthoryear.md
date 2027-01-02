## Rows

v0.8.2:

  - REVTEXRAISEDMARKS — [REVTeX] the numbers of AIP (4-1, 4-2), SOR, AAPM and of `prb` in 4.0 and 4-1 are raised and
    without brackets in the PDF (aip4-2.rtx:744, sor4-2.rtx:646, aapm4-2.rtx:655, aps4-1.rtx:529, aps.rtx:486); ours are
    "[1]". Only the form differs; 2
  - REVTEXAPSPUNCT — [REVTeX] an APS journal's `\bibpunct{[}{]}{,}{n}{}{,}` (aps4-2.rtx:482, aps.rtx:420) leaves no
    comma before the year: after the paper's own `\setcitestyle{authoryear}` the PDF prints "Able 2012", ours "Able,
    2012"; in 4-1 and 4-2 it also runs after `\jobname.rty`, whose own `\bibpunct` stands here. Cure: run it in
    `declare_journal_citations`, which then touches every REVTeX paper (5,900 of the census): its own comparison. No
    paper read; 1
  - NATFORCENUMBERS — natbib prints numbers for the whole document once one `\bibitem` has no author-year label
    (`\NAT@force@numbers`, natbib.sty:966-981, with an Error); ours prints the other entries by author and year, "(Able,
    2012)" for the PDF's "(1)", and the unlabelled ones joined with "," for ";". `article` with natbib alike, and `rmp`
    papers now too; none of the 16 `rmp` papers of the census mixes labelled and unlabelled entries. File
    `natbib_sty.rs`, beside SETCITEOWN; 2
  - TEXTCITEAND — [REVTeX] in 4-1 and 4-2, `\textcite{a,b}` and `\onlinecite{a,b}` print "and" before the last entry,
    numbers included ("1 and 2"); ours print ";" or ",". Witness 1603.06965 (`\textcite`); 1
  - NATBIBCLASH — [REVTeX] `\usepackage[authoryear,round]{natbib}` with `prl` or `prd`, or `[square,comma]` with
    `rmp`, is an option clash, which TeX reports and ignores; ours obeys it. None of the 514 census REVTeX papers that
    load natbib does this: lowest priority; 1
  - REVTEXCOPYJOURNAL — [REVTeX] a whole copy of revtex4-1.cls or revtex4-2.cls under another name, `[aps,rmp]`: the
    copy, read after the binding, finds `\@journal` as the binding's `pra` ("Conflicting journal rmp<>pra",
    revtex4_support_sty.rs `DefMacro!("\\@journal", "pra")`) and sets APS's numbers over the binding's author and
    year. A copy that declares a name of its own was right in 0.8.0, which read it raw, and has printed numbers since
    it is routed to the binding (found on MAIN1822). Second cause, same class: options passed to the copy ahead
    (`\PassOptionsToClass{aps,rmp}{<copy>}`) do not reach the binding (content.rs `original_options`). The census's
    renamed copies (0806.1840, 0808.2590, 1503.07953) give neither; 2
  - REVTEXPAGEOPTIONS — [REVTeX] the page's widths come from the document's options (`given_class_options`,
    `last_class_option` in `revtex4_cls.rs`, `revtex4_1_cls.rs`) also where a class built on REVTeX passes none:
    `\columnwidth` is 246pt (`twocolumn`) or 468pt (`preprint`), pdflatex's 510pt. A picture sized by it is too
    small. Cure: `selected_options`, as the journal now. No paper read; 1

## Notes

- RMPAUTHORYEAR: one function, `revtex4_support_sty::declare_journal_citations`, answers for 4.0, 4-1 and 4-2 from
  society, journal and option. Without a guard, checked against pdflatex: `[prl,rmp]` is `prl` in 4-1 and 4-2 and
  `rmp` in 4.0; `[aip,rmp]` and `[rmp,aip]` are AIP's; `[aip,author-numerical]` and
  `[aip,author-numerical,author-year]` are numbers; `[aapm,mph,author-year]` is numbers; the options are those of
  REVTeX's own file, whatever a class built on it was given; a `\jobname.rty` does not undo the `rmp` journal's marks
  in 4-1 and 4-2, and does in 4.0. `[apsrmp]` prints no PDF.
- NATBIBNUMLABEL also covers `rmp` with entries that have no author-year label: quant-ph0401031 lists "(1)" for the
  PDF's "[1]".

## Closes

- RMPAUTHORYEAR — guards: the repros `index-bib/revtex_rmp_*`, `revtex_4_0_rmp_*`, `revtex_sor_jor_*`, `revtex_aip_*`,
  `revtex_author_year_option_is_aips_alone`, `revtex_under_a_class_*`, `revtex_options_of_load_class_*`,
  `bst_revtex_rmp_list_by_author_and_year`.
- REVTEXAPSAUTHORYEAR — `[aps,prb,author-year]` prints numbers.
- REVTEXJOURNALMARKS — `author-year` without aip or sor, and `jor`; the raised form is REVTEXRAISEDMARKS above.
