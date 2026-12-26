## Rows

v0.8.2:

  - BLXBACKENDBIBTEX — [bibliography] `backend=bibtex` or `bibtex8` with a `.bib` alone keeps Perl's order and `[1]`; biblatex.bst sorts
    and labels there by rules of its own (15 of 385 papers with a `.bib` only: 2507.05285, 2511.06436); 3
  - BLXREFSECTIONS — [bibliography] only the document's first list is biber's: a second refsection or a second `\newrefcontext`
    keeps the first's order, and `labelprefix` is not printed (13 of the same 385: 2402.10901, 2601.21499); `index-bib/blx_two_refsections`; 3
  - BLXBBLLETTERS — [bibliography] with a shipped `.bbl`, a citation by name is ours, not biblatex's: a work by three authors is
    "Hall et al. (2020)" where the PDF has "Hall, Ives, and Young (2020)" (`maxcitenames` is 3; up to 50 of 548 papers with a
    biblatex `.bbl` cite such works by name: 1910.12658, 2203.05593), and a letter after the year is not its `extradate` (13 of
    260 papers: 2302.14784). Hand `labelname` over from the `.bbl` as from biber's evaluator; 2
  - BLXSOURCEMAP — [bibliography] `\DeclareSourcemap` is not read (15 of 385 papers; it moves 4 entries of 2603.06413, in the other
    papers read it drops fields); 2
  - BLXKEYCASE — [bibliography] biber's keys differ by case: `\cite{Smith2020}\cite{smith2020}` lists one work and leaves the
    other as a raw key with a Warning; 1
  - BLXKEYIDS — [bibliography] a key that `ids={…}` gives is not found by its citation, which prints the key with a Warning; 1
  - BLXGLOB — [bibliography] `\addbibresource[glob]{bib/*.bib}` finds no file: no list at all, and each citation prints its key
    with a Warning (biblatex manual, 3.8.1); 1
  - BLXPRINTFILTER — [bibliography] `\printbibliography[type=…,keyword=…]` prints every work of a `.bib` under the first heading
    and nothing under the next; 2
  - BLXNAMELESSLABEL — [bibliography] an entry without a name in an author-year list, or without a year, is `[8]`, where the PDF
    prints its title and year, or "Quinn n.d.[a]" (2506.20530, 2603.03340); 1
  - BLXNAMEDELIM — [bibliography] how a citation joins and picks its names is not read from the document:
    `\DeclareDelimFormat{finalnamedelim}` (6 of 322 papers with a citation by name), a redefined `\finalandcomma` (2),
    `\DeclareNameAlias{labelname}`; `\citeauthor*` (1) and `\citet*` print all names with our rules; 2

LONG_TAIL:

  - BLXBYTEFIELD — [bibliography] under kotexutf or CJK an accented letter of a `.bib` field is read as a byte: `note={São note}` prints
    "S⮮ote", with or without biblatex; 1
  - BLXCONDDECL — [bibliography] a declaration inside a test in a style file is not seen: ieee-alphabetic.cbx sets
    `maxalphanames=4` in `\ifcsdef{blx@backend}` (2 labels of 2204.10708); 1
  - BLXHEADCITE — [bibliography] a work cited only by a `\fullcite` in a running head is not listed, as the head is never set
    (2109.08539); 1
  - BLXBCFREST — [bibliography] what no paper of 793 needs is not read: `\citecount`, xdata, `\DeclareUniquenameTemplate`, the
    padding, case, `varwidth` and `\namessep` of labels, `\DeclareSortTranslit`, a decade `date={193X}`;
    the order is Unicode's root one, not `sortlocale`'s; 1
  - BLXBIBERQUIRK — [bibliography] two readings of biber's we do not copy: `\^{\i}` keeps its dotless i and sorts apart from an i
    (2512.18230), and "yang, lin", all in lower case, has no family name and sorts by "lin" (2606.19883); 1
  - BLXPOSTONLY — [bibliography] a list made from a saved XML (`--whatsin=xml`) has Perl's order and `[1]`: the XML holds no
    record of the options; write them on `ltx:bibliography`; 1
  - BLXCITEREST — [bibliography] citations that no paper of 322 needs: the year of a label is ours (`date={2018-13}` is "n.d." in
    the PDF, `2019/2020` prints "2019c"), `shorthand={KIM}` in an author-year style, `\citeauthor{x}.` after "et al." prints two
    full stops, a `\cite` in `\foreignlanguage` takes that language's words (biblatex only follows `\selectlanguage`), a list
    in Greek babel under pdflatex reads element names as Greek letters (25 Errors, as before); 1

## Notes

  - BLXBIBROUTE: scored against biber's own `.bbl`: the order is right in 363 of 369 study papers, 276 of 282 fresh ones and 76 of 76 drawn blind, the
    labels in 55 of 56 and 52 of 52 alphabetic lists. Papers with a `.bbl` that is read or without biblatex are unchanged.
  - NAMELESSAY keeps its first half: the citation style is read wherever it is given (2605.21024 prints `[Lur18]`).

## Closes

  - BLXBIBROUTE (OXIDIZED_DESIGN_DIVERGENCES #1590; guards `lists_follow_their_style` with `index-bib/blx_*`, `biber::tests`)
  - BIBLATEXNOBBLALPHA (2302.07029, 2609.15539): the same
  - BLSN: `index-bib/blx_sorting_none_lists_by_citation`
