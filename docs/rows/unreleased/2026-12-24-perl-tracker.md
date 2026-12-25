## Closes

  - NULLPAR (cured with `\lastbox`, #1575: 0805.0686, 0808.1477, math0609583 and 1812.11491 end without a Fatal)

## Rows

v0.8.2:

  - BIBSERIESNUMBER — [bibliography] a `.bib` book or proceedings loses "number 77 in LNCS" and its title is set in
    lower case: one table of fields (`make_bibliography.rs`) where the `.bst` decides (LaTeXML issues 802, 468); with
    BSTTEXT; 2
  - IMGOPENSPAR — [images] an image that opens a paragraph stands outside its `<p>` (LaTeXML issue 2792): the text
    goes to the next line and an icon can grow to 400 px; 2
  - FARNOTESPILL — [notes] a `\footnotetext` far from its `\footnotemark` stays unpaired, without a message, once a
    large document is written in pieces; `--streaming=false` pairs them, so the output differs; 2
  - APACITEPRE — [binding] apacite's `\citeauthor<e.g.,>{k}` and `\citeyear<…>{k}` lose names and years (LaTeXML issue
    711); 1
  - TABBINGPLUS — [alignment] `\+` in `{tabbing}` does not indent the next lines (LaTeXML issue 2284): our
    `\@tabbing@newline` leaves out `\@tabbing@start@tabs`; 108 of 30,000 papers use `{tabbing}`; with TABSTOPS; 1
  - CELLVLINE — [alignment] `\vline` inside a cell draws nothing (LaTeXML issue 2631); 100 of 30,000 papers use it; 1
  - EPUBCREATORS — [epub] the package file names no `dc:creator` (LaTeXML issue 1947; `manifest/epub.rs`); 1
  - MAKELABELDEFAULT — [lists] a list's `\makelabel` formats `\item[x]` only, not the default label (LaTeXML issue
    2473); 1
  - THMNONAME — [theorems] a theorem with an empty name and a note prints "1Exercise name." for "1 (Exercise name)."
    (LaTeXML issue 2515); 1
  - FLOATSTYLECAP — [floats] float.sty's style decides where the caption stands (plain: below the body, ruled: above,
    also for `\captionof{algorithm}`); ours stays where the source has it (1911.05953 Tables 1, 2; 2301.12995); 1
  - ZEROBOXLEFTCUT — [layout] what `\makebox[0pt]` or `\llap` sets left of the page's edge is cut off in the browser
    (1508.00510 App. D, 2505.02224); 1
  - NULLPARREST — [engine] left of NULLPAR, no paper: a paragraph whose indent box was taken back still gives a line;
    `{\noindent}\par` and `\noindent\hfill\par` leave a box for `\lastbox`; `\prevgraf` after a display says 1 for 4;
    1

LONG_TAIL:

  - VERSEOPT — [binding] verse.sty's `\begin{verse}[5cm]` and `\\!` (LaTeXML issue 2647; one paper); 1
  - EXAMPOINTS — [binding] the exam class's "(5 points)" (LaTeXML issue 2703; no paper); 1
  - AUTHORFAMILYFIRST — [frontmatter] `\author{Smith, Joe \and …}` makes one person of family and given name (LaTeXML
    issues 1648, 2251); a judgement call; 1

## Notes

  - Looks only, LaTeXML's tracker: `multline`'s number stands at the middle line (2840); the number of a row that
    joins an unnumbered one in `eqnarray` stands between the two (2394); REVTeX's section heads keep their case
    (2261); `align` with an empty column stands close together (2727); `$\mathcal{A}$` measures as `$A$` (2690).
  - A number for a row of an aligned formula could be tied to it by `aria-labelledby` (LaTeXML issues 2050, 2627).
  - A drawing could take `alt`, `actualtext` and `artifact` as `\includegraphics` does (LaTeXML issue 2809).
  - TeX's default black alone should become `currentColor` (LaTeXML issues 1541, 2726, 2872).
  - `doc-biblioref` on citations and self-links on headings are asked for in LaTeXML issues 2066, 2370, 2663.
  - "Cited by" and "External Links" are fixed English (LaTeXML issues 803, 804).
  - mcite.sty's `\cite{lesk,*adams}` drops the starred entry without an Error; no paper found yet.
  - `\noalign{\centerline{x}}` measures 5.56pt, TeX 120pt.
  - 2511.16727 loads `blocklatexml`, by which its author stops LaTeXML until 2027-01-01: our stop is right.
  - 2611.28907's own `\iflatexml` branch has an unescaped `%`: the author's slip.
