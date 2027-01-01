## Rows

v0.8.2:

  - VERBTABULARYEOL — [bindings] `\verb|a⏎b|` in a `tabulary` or `xltabular` cell errs "\verb ended by end of line" and
    loses the code after it; both packages let `\verb` to `\TX@verb` (tabulary.sty:62, xltabular.sty:29), as our
    `tabularx` and `tabu` do; minimal input `\begin{tabulary}{8cm}{lL}a & \verb|b⏎c| \\\end{tabulary}`; no paper seen; 1
  - LSTINARGCONTROLSYMBOL — [listings] in an argument `\lstinline` prints a control symbol as its character (listings.pdf
    §5, `\footnote{\lstinline!protected\ \ spaces!}`): pdflatex "x_y" and "\{}%" for `\emph{\lstinline!x\_y! \lstinline!\\\{\}\%!}`,
    ours and 0.8.0 keep each backslash ("x\_y"); wrong code, no message; papers not counted; 1

## Notes

  - LSTINLINEEOLCOLLECTED: a line end is a space for `\lstinline` where TeX has read the text as an argument (amsmath,
    tabularx, tabulary, tabu, xltabular; `\mbox`, whose argument ours digests from the file), and listings' Error where
    it reads the file (a paragraph, `\hbox`, `tabular`, `equation`, `aligned`). `listings_sty.rs` `lst_body_is_collected`. Left: a `%` in a listing in such a body is a
    comment to TeX (`\begin{align*}a &= \lstinline{b % c⏎d}\end{align*}`), code to ours; no paper seen.
  - `{lstinline}` typed with its code on lines of its own and no delimiter is an Error, as in TeX (the code's first
    character is the delimiter); no use of `\begin{lstinline}` in the 2,252 listings papers of the census.
  - Keys listings pads (listings.sty:377-379, :386): `escapeinside` is the only one ours reads; `keywordcommentsemicolon`,
    `frameshape`, `basewidth` and `spread` are stored with no reader.

## Closes

- LSTINLINEENV — `\begin{lstinline}` runs the command (2601.12813: 101 Errors and a Fatal to 0; the row's 2612.17342 is not in the local copy).
- LSTESCAPEINSIDEONEARG — a lone `escapeinside=!` installs no escape and clears the one before it (2510.12702).
