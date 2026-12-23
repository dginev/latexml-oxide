## Rows

The v0.8.1 rows are batches whose plans were corrected by tests from real papers; each has a brief and red files.

v0.8.1:

  - THMRAW — [binding] a document or a style that uses amsthm's internals (`\@thm`, `\@begintheorem`, `\thmhead`, ntheorem's `\@thm`) loses
    its headings or numbers; 3
  - HBOXSCRIPT — [engine] a text box in a script starts at the script's size (`stomach.rs` `hbox_font_in_math`; Perl too), TeX at the
    text's (tex.web §1076): `x_{\mbox{max}}` is 7pt for 10, `z_{\mbox{$\scriptstyle y$}}` 5pt for 7 since #1477. An `\mbox` or
    `\hbox` stands straight in a script in about 1.6 % of papers. A size switch in the formula changes the box's font, `\text`, `\eqref`
    and `\emph` keep following the script; takes HBOXINSCRIPT and BOXSIZESWITCH; 4
  - GLYPHWIDTH — [engine] a measured math character takes the size of the first font table that holds its Unicode character: `\to` 5.0pt
    for 10.0, `\cdots` 7.5 for 13.3, an accent without its letter (`\hat{AB}` 5.6 for 15.6); 62 of 264 commands; Perl alike; 3
  - TUFTE1 — [margin] issue 1027: geometry's `marginparwidth`, the measure and emptiness of `\marginpar`, chapters after a class's own
    `\frontmatter` or `\mainmatter` (1905.05241, 2505.15023, 2512.12049, 1510.08532); 3
  - TUFTE2 — [binding] issue 1027: tufte-book and tufte-handout: side notes, captions with an offset, `\thanks`, margin figures; after
    TUFTE1; 4

v0.8.2:

  - ENVMATRIX — [binding] a document's own `\env@matrix[1]` or `\env@cases` is ignored and `[cc|c]` prints as math, silently (Rust and
    Perl); about 9 papers use what they define; 3
  - RENEWQUOTE — [kernel] `\renewenvironment{quote}{QOPEN }{ QCLOSE}` (also quotation, verse, `\RenewDocumentEnvironment`) keeps our
    environment and drops the author's added words silently; layout only in the papers found (2305.05654, 1410.2022, 2509.07669).
    LOOPENG's rule for environments is the one it needs; 2
  - METRICSLOT — [engine] the width of a character is looked up by its Unicode value, not by its slot in the font TeX uses; after
    GLYPHWIDTH; 3
  - MATRIXMEASURE — [engine] a node or box around `cases` measures 5.3pt wide for TeX's 24.5, around `pmatrix` 10.5 for 35.2; 2
  - DOTSACCENTSIZE — [engine] `\ldots`, `\cdots`, `\vdots`, `\textbullet` all measure 7.0+2.0pt (TeX 1.06+0, 4.44+0, 15.06+0, 4.37+0);
    `\hat` and `\tilde` add no height (1709.00744, math-ph0403035, 1212.2608, 1912.00500); 1
  - SUBSTACKSIZE — [engine] `\substack` and `smallmatrix` are 7pt at every text size (`base_xmath.rs` 0.7 × the default size): TeX 5pt in
    `\scriptsize`, 10pt in `\Large`; 3 of 2,451 papers; 1
  - SMALLFLOOR — [engine] third-level and label scripts in 7-8pt text are 3.3-4pt, TeX 5pt (1909.01257, 1910.07936); 1
  - ACCENTWORD — [post] an accent whose character is unknown prints its role name "OVERACCENT" on the page (`F_{\mathaccent"7016 {S}}`,
    math0112286, 29 times; Perl prints the macron); 1
  - GFXVALIGN — [graphics] `\includegraphics[valign=c]` (adjustbox's `export`) is ignored: the image stands 23px too high (2407.11130,
    2502.09132); 1
  - YTABCENTER — [picture] ytableau with `centertableaux` draws cells at wrong places by negative kerns (55 papers load ytableau); 1
  - SVGLEFTOVER — [post] a document converted twice in its own directory reads the first run's image as its source: 321.2pt, then 240.9pt
    for an image from the TeX tree; a local EPS is replaced by its own raster. Never take a file our own run wrote as a source; 1
  - GREEKLGR — [fonts] LGR's final sigma and transliterated `\textgreek{logos}` (1312.0896, 2405.12206); 3
  - DESCBEFORE — [binding] enumitem's `before={\renewcommand\makelabel…}` on a description list is ignored and its colon lost
    (1703.00124, 2411.00367, 2507.08573); 1
  - WNCYSHA — [fonts] `{U}{wncy}` slot "58, the Tate-Shafarevich Ш, prints U+FFFD in 18 papers (1505.07947); `{OT2}{wncyr}` is right.
    MATHGLYPH may take it; 1
  - INCLUDEMP — [layout] geometry's `includemp` changes the text width in TeX (5 of 8,319 geometry papers); 2
  - TODOWIDTH — [binding] todonotes' `\todo` is set 229.9pt wide, TeX 52.1pt; 1
  - ACMMARGINFIG — [binding] acmart's `sigchi-a` margin images are 0pt wide, TeX 170pt (1905.03640); 1
  - PREAMBLECAPTION — [kernel] a document's `\renewcommand\@makecaption` in the preamble is ignored, silently; 1

LONG_TAIL:

  - ENVMATHPKG — [binding] envmath redefines `{equation}[label]`, `{MultiLine}`, `{System}`, `{EqSystem}`; 3 papers load it; 1
  - THMSWAPMACRO — [binding] `\def\thm@swap{S}`, smfthm's and cedram's `\SwapTheoremNumbers`, is ignored: "Théorème 0.1" for
    "0.1. Théorème"; no use in 18 papers that hold the name; 1
  - LOADCLASSOPTS — [binding] a class that declares `twocolumn` empty and then loads article still sets `\if@twocolumn`; 1

## Closes

  - HBOXINSCRIPT — is HBOXSCRIPT, now v0.8.1

## Notes

- LOCKEDSECTREDEF: `\renewcommand\section{\setcounter{equation}{0}\oldsection}` is refused, so equations are not reset per section.
- LOCKEDSECTREDEF: a redefinition that only prints text loses the text (Perl too). Witnesses 0904.4611, 1606.06219.
- PERF: 0.8.0 to #1471, instructions of 11 whole papers: median +1.8 %, from -2.0 % (1903.08850) to +3.1 % (2112.05664, 2101.04560).
- PICRAISE: `\raisebox{0pt}[\height][\depth]` reads both as 0pt (`sect12.rs`).
- PICMATHLOW: `tabular` labels in a picture (Inkscape's text) sit a few px low too.
- INNERSTYLE: also `\boxed` in a script or label, `\sqrt[\textstyle p]{q}`, and `\sqrt[\mbox{q}]{x}` (drawn at 5pt, TeX 10pt).
- Firefox draws no script below 6.7pt, so a full-size box in a third-level script is 13.3pt there.
- `\raise` inside a `\vcenter` gives the same XML as one outside it (TeX: an inner 20pt leaves 10pt); no paper of 3,000.
- `\vcenter` outside math is silent; TeX: "Missing $ inserted"; Perl silent too.
- Limits under any `\mathop` sit 2.7pt too close.
- `\f@size` under `\Huge` is 29.8, TeX 24.88 (Perl's article binding too): with DOCPTSIZE.
- `{\fam2 E_{\rm eff}}` keeps the symbol font; no paper found.
- A loop that peels a vbox with `\lastbox` stops at a display: text, display, text is 3 boxes in TeX, 1 here.
- `\cref{m,l}` on two listings is not sorted; `linerange={3-3,1-1}` prints one range.
- thmtools' `headformat=` other than `swapnumber` turns `\swapnumbers` off.
- `@{}` on both sides of a column measures 6pt too wide.
- A refused `\newcommand` logs an Info where TeX errs.
- The windows-ci workflow has no summary job.
- PANEL, figure model 3c (inline images): parked. An em size for icons gave the panels of one row different scales (2104.02367).
- 3c again: icons in text, captions and cells were right in 684 papers; the figure half waits for ROWS (branch pk/FRACINLINE).
