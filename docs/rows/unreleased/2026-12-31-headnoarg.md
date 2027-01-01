## Rows

v0.8.1:

  - HEADNOARGBRANCH — [expansion] a by-hand heading that steps its counter in both branches of a conditional
    (`\renewcommand\subsection[1][]{\ifx\relax#1\relax\refstepcounter{subsection}…\else\refstepcounter{subsection}…\fi}`) is stepped
    twice, and a later `\subsection{P}` reads 1.5 for 1.3 (1.3 on 0.8.0, which lost the labels of the headings themselves). None in 12,005
    papers. Fix: `numbered_by_hand` (`heading_number.rs`) drops the other conditional steps of the counter that numbers the element; 1

LONG_TAIL:

  - HEADNOARGPEEK — [expansion] a heading whose optional argument the paper reads by hand, `\def\subsection{\@ifnextchar[{\x}{\x[]}}`
    with `\def\x[#1]{…}`, still takes the `\label` or the next letter as its title: the reader of refused definitions
    (`heading_number.rs`, `Titled::enter`) follows undelimited parameters only. Synthetic; repro
    `macro-state/heading_without_a_title_still_wrong` (ka, kb); 1
  - HEADNOARGIDIOM — [expansion] the same after `\expandafter\@firstofone\fi` in the definition, whose argument stands behind
    the `\fi` (kf of that repro). Synthetic; 1
  - HEADNOARGBRACE — [expansion] a braced use of a heading whose definition takes no title, `\subsection{\em Remark.} Text`,
    makes the braces its title, where TeX sets them as text after the number, and steps the heading's own counter where the
    definition steps another: LaTeXML's lock owns braced calls. 1010.3446, math0701479; 1
  - LOCKEDSECTREDEF (addition) — what a definition that numbers its heading by hand does besides, `\setcounter{equation}{4}`
    or a word it prints ("Definition 1.3."), or a `\def` or a size it sets, is not taken over (kc, ke of that repro); one that
    steps no counter runs as written now, where no braces follow; 3
  - HEADNOARGOPT — [expansion] the optional argument of a redefined heading that is a sentinel, a length or a label's key
    (`[1][NONE]` tested with `\equal`, `[1][3pt]` in `\vskip #1`, `[1][]` in `\label{#1}`) is printed as its title, and that
    label is lost; the reader (`heading_number.rs`, `Titled::enter`) would have to follow what the body does with `#1`.
    Synthetic; 1
  - HEADPATCHARG — [expansion] `\patchcmd{\subsection}{#1}{\emph{#1}}` after `\renewcommand\subsection[1]{…#1…}` fails where TeX
    patches: the kept heading has no parameters, its text a name in place of `#1` (`state::heading_arguments`). As on
    0.8.0. Synthetic; 1
  - HEADNOARGOWNDEF — [expansion] a by-hand heading that defines a command and calls it with text still following,
    `\def\tmpx{\thesubsection}…\tmpx\ `, reads as on 0.8.0 (label lost, the next letter its title). Synthetic; 1
  - HEADAPPENDARG — [expansion] `\apptocmd\subsection{X}{}{}` after `\renewcommand\subsection[1]{…#1…}` loses the title to the
    paragraph, "1.1 X Append T." for "1.1. Append.X T."; 0.8.0 the same. Synthetic; 1
  - HEADPATCHCLASS — [binding] `\patchcmd{\section}{\scshape}…` on a class's own heading fails, our call of `\@startsection` has other
    text. 2609.36585 (2 Errors of its class), 2405.05404 silently; 1

## Closes

- HEADNOARG.
- The LONG_TAIL line "After `\let\subsection\S`, a redefinition without a parameter that reaches no `\@startsection` still puts
  the heading back": the definition runs now (`macro-state/heading_without_a_title_in_every_use`, `…_read_through_code`).
