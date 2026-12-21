## Closes

  - NOROOTREST — classified on rc2: 18 of run 423's 42 "no root element" Fatals already convert; the preamble
    `\include` (2506.15424) and oup's headed `\keywords` (2611.28383) are fixed here; the rest are the rows below or
    faithful (math0202133's e-TeX `\endinput`), WRONGMAIN (math0507272, 1205.0913) belongs to MAINNOBEGIN

## Rows

LONG_TAIL:

  - INCLUDEPAR — [digestion] a document `\include` ends no paragraph: latex.ltx:9592,9615,9618 `\clearpage` before
    and after the file, ours (sect11.rs `\include`) and Perl's (`Input`) none. Minimal:
    `Before words.\include{bj}After words.` with `bj.tex` "Chapter words.": pdflatex three pages; ours
    `<p>Before words.Chapter words.` (words glued). SHARED; synthetic, corpus count not taken; 1
  - CBINCLUDE — [binding] chapterbib_sty.rs:32's own `\include` reads the name as written, past the kernel's
    braced/blank-padded name handling (KNOWN_PERL_ERRORS 1151): `\usepackage{chapterbib}` + `\include{{./chap}}` →
    `Error:missing_file:{./chap}`, the chapter dropped; pdflatex prints "Chapter words.". chapterbib.sty:27-29 wraps
    the kernel's (`\cb@include`), so its preamble branch (sect11.rs) is missed too; 1
  - IFPDFELSEOPEN — [expansion] `\begin{document}` in the open `\else` of an `\ifpdf` with no `\fi` (1204.1104,
    1311.5023, 1801.03637): arXiv built them with `latex` (DVI), pdflatex skips the document, our PDF default does
    too (Fatal); Perl converts them. DG 2026-12-20: no lexical DVI switch (arXiv's mode is not knowable in advance;
    normal documents must not break) until a reliable signal of arXiv's mode exists; 3
  - DOCINPKG — [digestion] the document body inside the paper's own `.sty`/`.cls` (2509.23811, 2607.25359; pdflatex 0
    `!`): Perl's `loadTeXDefinitions` drops what the load digests (Package.pm:2382-2390) and `\end{document}`'s
    gullet flush leaves "Mouth is unexpectedly already closed" (Gullet.pm:93-102); ours the same (content.rs
    `load_tex_definitions`, gullet.rs). SHARED, HARD; 2
  - DIAGEXPIRY — [expansion] an inlined copy of Paul Taylor's `diagrams` past its expiry date `\endinput`s the main
    file (1004.2278, 1808.04366, 2003.03619, alg-geom9606013); pdflatex today ends the same way, ours and Perl too.
    Faithful; an era emulation is out of scope (DG 2026-12-20, the IFPDFELSEOPEN ruling); 1
  - LEGACY209LONG — [expansion] an unclosed `\title{`/`\author{` with a blank line inside was recovered by LaTeX
    2.09's non-`\long` macros (hep-th9311135, hep-th9305103); today's `\long` `\title` (latex.ltx:17212) makes
    pdflatex stop too ("File ended while scanning use of \title"), ours the same. Faithful; an era emulation is out of
    scope (DG 2026-12-20, the IFPDFELSEOPEN ruling); 1
  - ENGINECOND — [expansion] an author's unclosed or engine conditional skips the document under our engine choice:
    2611.36393 (`\iflatexml…\else`, no `\fi`), 2605.19748 (`\ifXeTeX`, a xelatex paper), q-bio0602019 (fails under
    modern `latex` too); pdflatex ends the same way. Faithful; an arXiv-mode emulation is out of scope (DG 2026-12-20,
    the IFPDFELSEOPEN ruling); 1
  - NOROOTSINGLES — [expansion] unrooted "no root element" Fatals: hep-ph0211222 (raw pst-text/pst-3d, conditional
    imbalance in pgfmath), 2304.03810 (`\pgfsyssoftpath@coord` undefined), 2412.03588 (`\iffalse` from a `figure` and
    `\caption*` inside `\title`); provisional; 3
  - OUPKWHEAD — [post] a `scheme="keywords"` classification shows its heading from `@scheme`, lowercase "keywords"
    (LaTeXML-structure-xhtml.xsl:238-240), and its XML `name` is the generic "Classification: " (author_macros.rs:710),
    where the oup class prints "Keywords" (bare `\keywords` and `[Keywords]` alike; Perl the same);
    `class-bindings/oup_keywords_heading_option.tex`; 1
