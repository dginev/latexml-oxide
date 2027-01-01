## Rows

v0.8.1:

  - MINTINLINEEOL — [bindings] `\mintinline{c}{int a_b;⏎ c_d}` over a line end in a paragraph or a `tabular` cell: 2 to 4 false
    Errors and the code after the line end as prose; 0.8.0 had none, pdflatex none (fvextra.sty:520-547 never makes `^^M`
    active, minted's rule is not listings'). `minted_lstinline` (`minted_sty.rs:736`) hands the code to `\lstinline`. None of
    28 census papers with `\mintinline` has it; 1
  - LSTINLINECOLLECTEDLEFT — [bindings] `\lstinline` over a line end is still a false Error in `\begin{empheq}{equation}`
    (empheq.sty:101 `\collect@body`), in `tabularx` under ltablex (ltablex.sty:161), in `longtabu` (tabu.sty:2044) and in a
    paper's environment around `\tabulary` or `\xltabular`: let `\verb` to `\TX@verb` in those bindings, as the packages do
    (VERBTABULARYEOL closes with it). None in 150 papers; 1

v0.8.2:

  - VERBTABULARYEOL — [bindings] `\verb|a⏎b|` in a `tabulary` or `xltabular` cell errs "\verb ended by end of line" and
    loses the code after it; both packages let `\verb` to `\TX@verb` (tabulary.sty:62, xltabular.sty:29), as our
    `tabularx` and `tabu` do; minimal input `\begin{tabulary}{8cm}{lL}a & \verb|b⏎c| \\\end{tabulary}`; no paper seen; 1
  - LSTINARGCONTROLSYMBOL — [listings] in an argument `\lstinline` prints a control symbol as its character (listings.pdf
    §5, `\footnote{\lstinline!protected\ \ spaces!}`): pdflatex "x_y" and "\{}%" for `\emph{\lstinline!x\_y! \lstinline!\\\{\}\%!}`,
    ours and 0.8.0 keep each backslash ("x\_y"); wrong code, no message; papers not counted; 1

  - LSTINARGLEADSPACE — [listings] `\emph{x\lstinline| qa|y}` prints "x qa" where pdflatex prints "xqa": listings drops a space
    at the start of a listing in an argument, ours only a line end there. As before; 1

## Notes

  - LSTINLINEEOLCOLLECTED: a line end is a space for `\lstinline` where TeX has read the text as an argument (amsmath,
    tabularx, tabulary, tabu, xltabular; `\mbox`, whose argument ours digests from the file), and listings' Error where
    it reads the file (a paragraph, `\hbox`, `tabular`, `equation`, `aligned`). `listings_sty.rs` `lst_body_is_collected`.
    Left: LSTINLINECOLLECTEDLEFT, MINTINLINEEOL; a `%` in a listing in such a body is a comment to TeX
    (`\begin{align*}a &= \lstinline{b % c⏎d}\end{align*}`), code to ours; a file read by `\input` inside such a body prints
    its listing whole where TeX errs. No paper seen.
  - `{lstinline}`: the first character after `\begin{lstinline}` is the delimiter, as in TeX: code typed on lines of its own gives
    an Error, or loses characters without a message (`qa qb qc` prints "ab qc"). No use in the 2,252 listings papers of the census.
  - Keys listings pads (listings.sty:377-379, :386): `escapeinside` is the only one ours reads; `keywordcommentsemicolon`,
    `frameshape`, `basewidth` and `spread` are stored with no reader.

## Closes

- LSTINLINEENV — `\begin{lstinline}` runs the command (2601.12813: 101 Errors and a Fatal to 0; the row's 2612.17342 is not in the local copy).
- LSTESCAPEINSIDEONEARG — a lone `escapeinside=!` installs no escape and clears the one before it (2510.12702).
