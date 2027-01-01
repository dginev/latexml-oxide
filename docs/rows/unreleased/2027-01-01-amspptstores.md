## Rows

v0.8.2:

  - AMSPPTSHAREDAFFIL — [frontmatter] a shared `\affil` or a `\translator` before paired `\address` and `\email` lines sends
    them all to the last author; without it they pair. 0.8.0 alike. Minimal input: `\author Ann Smith and Bob Jones\endauthor
    \affil U\endaffil \address One\endaddress \address Two\endaddress` under `\documentstyle{amsppt}` (math9903027). The same
    for a document's own braced `\address` or `\curraddr` beside our `\email`: the pairing counts our own `\address` alone, not
    `\addresscount@`; and stored addresses go to our `\translator` when it ran before; 2
  - AMSPPTOWNWORDS — [binding] a word a document adds in its copy of `\title`, `\author`, `\affil` or `\address` is dropped, silently:
    `\redefine\affil#1\endaffil{\global\setbox\affilbox@\vbox{\tenpoint\raggedcenter@ Dept. #1\endgraf}}` gives no "Dept." (loose body
    text beside 2 Errors before). Cure: no copy where the definition holds letters amsppt's own has not. No paper seen; 1
  - AMSPPTLATEADDRESS — [binding] a document's own braced `\address` after `\endtopmatter` is lost, silently; TeX prints it at the end
    (`\enddocument@text`, amsppt.sty:1106-1116). Cure: `\lx@amsppt@hand@over` at `\enddocument` too. 0.8.0 alike; no paper seen; 1
  - TOPFIRSTLETTER — [digestion] the first letter of a paragraph right after the top matter stands outside the font the
    paragraph starts in: `\endtopmatter {\vskip1pc\eightpoint\it Zone two\endgraf} \document` gives a roman "Z",
    the next paragraph glued on: the document is still in its preamble there, where `\par` does nothing (`tex_paragraph.rs`;
    q-alg9506007, quant-ph9904025). Cured inside a document's own `\endtopmatter` (`\lx@amsppt@in@document`); 1
  - FRONTFONTENGINE — [frontmatter] a waiting front matter is digested in the font in force there (`place.rs:663` opens a group
    and sets no font): `article` without `\maketitle`, last line `\hfill\fin 2` with `\font\fin=lasy8`, loses title and author;
    cured for amsppt alone. No paper seen; 2
  - AMSPPTOWNTITLEARG — [binding] an own `\def\title#1{\centerline{\bf #1}}` under `\documentstyle{amsppt}` is refused by our lock, so
    ours reads to the file's end (2 Errors, no title; tex 0). No paper seen; 1
  - AMSPPTREFSTITLE — [binding] `\Refs\nofrills{Own title}` (amsppt.sty:862) is titled "References", the author's title an entry of
    its own. No paper seen; 1
  - AMSTEXACTIVEAT — [binding] AMS-TeX makes `@` active after its load (amstex.tex:1804); ours leaves it a letter or an
    other (math0312174, 1912.13329, 1208.0320, math0301258); 2
  - AMSPPTOWNLOGO — [binding] text a document adds through its own `\inslogo@`, `\logo@` or `\enddocument@text` is not printed.
    `\catcode`\@=11 \def\inslogo@{\line{Journal 8}}` before `\topmatter`. Synthetic; 1
  - EMPTYMETAHEADING — [xslt] a `classification` with neither scheme nor name makes an empty `<h6>`
    (`LaTeXML-structure-xhtml.xsl:285`, no test there as `ltx:keywords` has at :253; math0312500); 1
  - AMSPPTCOPIES (extends the row) — `\ifsyntax@` is defined now (1403.3323: 2 Errors to 1, quant-ph9904025: 16 to 15);
    `\bigsize@`, `\dotsspace@` and the font families of a copied `\tenpoint` are left; 1

## Notes

- A document's copy of an amsppt setter gives way to ours at `\topmatter` when it fills amsppt's store and reads amsppt's
  argument, `#1\end…` (`copies_amsppt`). Any other stays the document's, as `\subjclass`, `\date`, `\thanks` and `\keywords`
  always do; what it stores is handed over in the document's words.

## Closes

- AMSPPTREFSFONT: `\Refs` opens its own group and roman font; the 8pt size is not shown. Guard: the rows of
  amstex/amsppt_font_left_on_reaches_no_head_block_or_reference.
- AMSPPTREFTEXTS (found in review, no row): `\eds` prints "eds." and `\page` "p.". Guard: the row of
  amstex/amsppt_reference_texts_end_with_their_reference.
- TAILLOSSM6M9, item M6 (the amsppt internals): a copy of the field commands over `\makerefbox` keeps the document. Guard: the
  rows of amstex/amsppt_own_fields_over_makerefbox.
