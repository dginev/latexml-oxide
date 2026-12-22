## Rows

LONG_TAIL:

  - BLXNODATE — [binding] a biblatex author-year citation of an entry without a date prints an empty date,
    "(Foundation, )" and "Foundation " for `\parencite{f}` and `\textcite{f}`, where pdflatex prints "(Foundation n.d.)" and
    "Foundation (n.d.)" (authoryear.cbx, `nodate`); apacite's `.bib` route the same (`\bibnodate`); 1
  - NATNOTEONCE — [post] a textual natbib citation of several dated entries prints its postnote for each,
    `\citet[p.~2]{y,x}` "Smith [2001, p. 2]; Jones [1999, p. 2]", where natbib.sty prints it once, after the last; Perl
    does the same; 1
  - CITEWHOLE — [binding] aclap, fullname and kluwer print each entry of a citation whole, "(Smith, 2001; Smith, 2002)"
    (aclap.sty:146-158, kluwer.cls:2127); ours merges the dated entries of one author, "(Smith, 2001; 2002)"; 1
  - EMPTYDATEPARENS — [post] a textual citation that keeps the date's place prints no empty brackets, "Foundation" for "Foundation ()"
    (aclap, fullname, theapa, kluwer, nmbib's `\citeall`, abntex2cite; Perl's empty-bracket test, CrossRef.pm:594-603); 1
  - APANATBIB — [binding] `[natbibapa]{apacite}` prints "(Foundation, )" for `\citep` of a label without a year,
    `\bibitem[Foundation()]{f}`; pdflatex prints "(Foundation)", the commands there being natbib's own; 1

## Closes

  - NATEMPTYYEAR (CrossRef's show walk prints an entry without a year as its name alone, as natbib.sty's `\NAT@citex` does;
    the bindings whose own package prints the date's place say so in the citation, `natbib_sty.rs` `DATE_PLACE_KEPT`;
    KNOWN_PERL_ERRORS #1522; guard `bibref_show.rs::natbib_yearless_entry_prints_its_name_alone`; witnesses 2211.09760,
    1706.05394, 2310.10315, 2304.12479)
