## Rows

v0.8.1:

  - LSTINLINEENV — [listings] our `\begin{lstinline}` reads raw lines (Perl's too); listings has no such environment, so
    LaTeX's `\begin` runs `\lstinline`. With `[language=C]` everything after it is lost, in a table cell the source is
    printed (2612.17342: 2 Errors). Plan: `PLAN_LSTESCAPE_2026-12-30.md` §2 (drop the reader, `b01`-`b09`); 1

v0.8.2:

  - LSTOUTERLITERAL — [listings] `\foo`…`\endfoo` typed in an `itemize` ends at a literal `\end{itemize}` in the code (2
    Errors; pdflatex prints it): the cost of OD 1643; minimal input
    `\lstnewenvironment{foo}{}{}\begin{itemize}\item a⏎\foo⏎\end{itemize}⏎\endfoo\end{itemize}`; no paper seen; 1
  - LSTENVINENV — [listings] `\newenvironment{w}{\begin{minipage}{5cm}\foo}{\endfoo\end{minipage}}`: `\end{w}` does not
    end the listing, which goes on to the next `\end{foo}` (0 Errors, the prose between is code) or to the end of the file (1
    Error); `\newenvironment{w}{\begin{center}\lstlisting}{\endlstlisting\end{center}}` too, 1 Error and its prose kept on
    0.8.0. pdflatex gives no PDF. Fix: end at the `\end` of any environment open around it, or an Error; no paper seen; 1
  - LSTARABCOMMENT — [docs] `arabtex_sty.rs:57-58` names `lstlisting` as an environment a binding defines only as
    `\begin{name}`; it is a command now (the kernel's `\begin` stays for the others); 1
  - READERNOCMDSHOWEXPL — [bindings] showexpl's `{LTXexample}` is `\begin{LTXexample}` with no `\LTXexample`
    (showexpl.sty has both), so a copy or a hook finds nothing (`showexpl_sty.rs:108`); no paper seen; 1
  - READERNOCMDMINTED — [bindings] minted's `{minted}` has `\endminted` and no `\minted`: `\let\orig\minted` copies
    nothing (`minted_sty.rs`); no paper seen; 1
  - READERNOCMDHTML — [bindings] html.sty's `{rawhtml}` and `{htmlonly}` have no `\rawhtml`, `\htmlonly`
    (`html_sty.rs:67`, `:80`); html.sty is not on this host; no paper seen; 1
  - READERNOCMDTOCENTRY — [bindings] achemso's `{tocentry}` is skipped as raw lines and has no `\tocentry`
    (`achemso_cls.rs`, on purpose: 2606.08929); no paper seen that copies it; 1
  - READERNOCMDBEAMER — [bindings] beamer's `{semiverbatim}` is undefined here (environment and command); pdflatex has
    `\semiverbatim`; no paper seen; 1

## Notes

  - LSTCOMMAND: in listings.sty `\end<name>` of a renewed listing environment is redefined in its group (:2218), so the end
    code of `\renewenvironment{lstlisting}{\orig}{\endorig WORDS}` never runs, in TeX or here.

## Closes

- LSTINPUTCAPTION — not the caption: `\pretocmd{\lstinputlisting}` (etoolbox) expands the command once, and ours read its
  arguments in that expansion (2611.31924: 7 Errors, 624 listing lines back).
