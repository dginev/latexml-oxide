## Rows

v0.8.1:

  - DCBOLDCELL — [binding] regression since 0.8.0, in `dcolumn_sty.rs:107-133`: a cell macro that closes its `D` column by hand
    (`\relax\ifmmode$\egroup\fi\bfseries\DC@{.}{.}{1.4}`) ends the page there: 101 Errors "Missing $ inserted" and a Fatal; TeX
    prints the bold number and the rest. 2302.01757 loses 12,000 of 42,000 words (its 502 Errors of ERRORCAPBYPASS are these); 1
  - QEDAMSTHMFIRST — [binding] regression since 0.8.0: with amsthm loaded before amsmath, `\qedhere` in `{align}` or `{split}`
    takes the equation's number away: all later numbers are one too low and its `\ref` prints "LABEL:x". TeX keeps the number:
    amsthm.sty:308 asks for amsmath when amsthm is read. Cure: ask the same in `\qedhere`, `amsthm_sty.rs:263`. Of 819 papers
    with `\qedhere`, one has the order (2105.08709), unharmed; 1
  - OLDNATBIBCOPY — [binding] regression since 0.8.0: a shipped old natbib (7.0a) under another name, then
    `\bibliographystyle{plain}` in the text: a false Error "Can be used only in preamble", "[],n," printed above the list,
    labels "(1)" for "[1]". The copy lets `\bibstyle` to `\@gobble` at begin document; ours still runs its `\bibstyle@plain`.
    1708.05789; 1
  - THMENDMARK — [kernel] a paper's own `\@endtheorem` is never run, so the end mark it prints is lost without a message:
    `\def\@endtheorem{\hfill$\square$\endtrivlist}`. 1505.02579 loses 70 of 84 marks (ar5iv issue 29), 2105.01680 46 of 60,
    2511.17451 all 12; 0.8.0 alike. Cure: as OPEN_ROWS' etna entry, the theorem's end asks the paper's `\@endtheorem`; 2
  - AMSREFSTHEBIB — [bibliography] `\bib` directly in `{thebibliography}` (amsrefs) is sorted by name, where TeX keeps the
    author's order: every number in the text can be wrong ("Z [2], A [1]" for "Z [1], A [2]"); 425 papers (1406.7857, 1103.5457).
    In math/0309478 the whole list is lost, with 3 Errors ("<ltx:bibitem> isn't allowed in <ltx:bib-title>"); 0.8.0 alike.
    Cure: the first `\bib` of a list marks it as an amsrefs list, whatever opened it; 2
  - AMSREFSGIVENFULL — [bibliography] amsrefs prints given names whole unless the option `initials` or `abbrev` is set, and
    ignores `\bibliographystyle`; ours shows "J. Serre" where a style is named, and whole names under `abbrev` with a style
    (2506.14033, 2203.02813). Cure: `style_given_name_form` in `make_bibliography.rs` reads the option; 2
  - AMSREFSTEXTQ — [binding] regression since 0.8.0: a paper's own `\newcommand{\q}` after amsrefs is refused, because we read
    today's `textcmds`, which has a `\q`; Errors 0 → 19, 22 → 69, 6 → 91 (math0506303, math0407312, math0701267). arXiv's own
    PDF prints the paper's. Cure: the paper's `\newcommand` wins, in `amsrefs_sty.rs`; 1
  - AMSREFSYCITE — [binding] `\ycite`, `\ycites`, `\citeauthor`, `\citeauthory`, `\fullcite`, `\fullocite` of amsrefs are
    undefined; with the default option each gives "[1]" (twelve papers, 0705.0140, 1211.2120); 1
  - AMSREFSCOMPOUNDREST — [binding] leftovers of the compound fields: the `booktitle`, series and volume of a
    `collection.article` or `proceedings.article` entry itself are not printed and not reported ("Te. pp. 1–2." for "Te, Be,
    2001, pp. 1–2"; 0.8.0 alike; 220 amsrefs papers name one of the types; cure: `entry_fields` prints them as incollection,
    amsrefs.sty:513-520); no Warning where a repeated field drops a different
    value, as TeX gives (0809.3482); an article's own `series` beside a `conference` costs it its journal; "Evc," ends an
    entry whose event is its last field; 1

v0.8.2:

  - NAMEREFHOOK — [xref] `\nameref` shows the target's title and ignores the name that `\NR@gettitle` recorded
    (nameref.sty:189-192; nothing reads `\@currentlabelname` at the `\label`): `\section{One}`, `\NR@gettitle{Foo}\label{t}`,
    `\nameref{t}` prints "One" for "Foo". 1807.06490 (39 references); 1
  - CAPSKIPCUT — [css] `\usepackage[belowskip=-12pt]{caption}` and a figure whose picture stands in a `{tabular}`: the caption
    gets `margin-bottom:-12.0pt` and the figure `overflow:auto hidden` (ar5iv.css), so the caption's last line is cut in half.
    2109.15302 Fig. 3; at most 224 papers (a negative skip below captions, 34 by `\captionsetup`); 0.8.0 alike; 1
  - ACROTARGETNAME — [binding] an acronym in a link target's name, `\hypertarget{key\acs{fpm}}{}`: 2 Errors "Argument of \acsa
    has an extra }", TeX none (0.8.0: a Fatal, no page). 2506.02907, 30 Errors: its ar-1col.cls:970 `\entry` does it; 1
  - REFINSUPER — [html] `$^{\ref{x}}$` prints an italic number, made small twice (`<sup>` and 70 %); TeX upright, small once.
    1211.4726; 52 papers have the shape; 0.8.0 alike; 1
  - EMPTYABSHEAD — [frontmatter] `\begin{abstract}\end{abstract}` with the text after it shows no heading "Abstract"; TeX prints
    it. 1204.5221; 55 papers have an empty abstract; 0.8.0 alike; 1
  - AMSREFSINITIALSFORM — [bibliography] the form of initials under amsrefs' `initials`: "J.-P. Serre", "L.S.", a name without a
    comma; 1
  - AMSREFSAUTHORYEAR — [bibliography] the `author-year` style of amsrefs puts the surname first; ours does not (65 papers); 1

LONG_TAIL:

  - BIBENTRYNOBBL — [binding] `\nobibliography{x}` with a `.bib` and no `.bbl`: `\bibentry{k}` prints nothing (a Warning) and
    the page shows a reference list TeX does not print. 59 papers use `\bibentry`, none of them this way; 1
  - SUBREFCAPITAL — [binding] subfigure.sty's `\Subref{b}` is undefined (1 Error, "\Subrefb" printed); TeX "(b)". No paper; 1
  - UNITEARLIERX — [math] units.sty's `\unit[7]{eV$_{ee}$}` after `$x_1$` marks the earlier formula's `x` as a unit
    (`class="ltx_unit"`); nothing to see on the page. No paper seen; 1
  - AABABELLANG — [binding] class `aa` with `\usepackage[ngerman]{babel}` prints `M"uller` and an English date, no message:
    `aa_support_sty.rs:141` loads babel without the option first. 12 other classes are right. Of 305 aa papers that load babel
    (most in their aa.cls), none is in German; 1
  - WIDTHOFPANEL (beside STATEDLENREPLAY) — `\makebox[\widthof{xx}][c]{--}` between two images of a figure: the images stand one
    below the other, in TeX on one line. 6 of the 15 papers with `\makebox[\widthof` looked at, none so; 1
  - NOENDDOC — [diagnostics] a file that is cut short, without `\end{document}`, converts without a word; TeX says "job aborted,
    no legal \end found". No paper confirmed; 1
  - PATCHDOUBLEHASH — [binding] `\patchcmd\foo{[##1]}{(##1)}{}{failed}` succeeds ("(Z)"); in TeX it fails ("[Z] failed"). No
    paper; 1

## Notes

- NATBIBNUMLABEL also from a `.bib`: `\setcitestyle{numbers}` with `\bibliographystyle{plainnat}` labels the list "Able and
  Baker [2012]" where TeX prints "[1]", so "[26]" in the text finds no entry (2608.06250; 0.8.0 alike).
- SILENTWRONGREF also: a `\ref` to a `\label` in a `\notag` `{multline}` with no number before it prints "S0.Ex1", TeX "??"; no
  message.
- ERRORCAPBYPASS: the Errors that pass the stop in 2302.01757 are 501 times "Missing $ inserted", from DCBOLDCELL. Still open
  why: the small input of that row stops at 101.
