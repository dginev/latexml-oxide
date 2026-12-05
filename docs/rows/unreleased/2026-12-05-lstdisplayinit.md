## Rows

- v0.8.2:
  - LSTHOOKS — code added with `\lst@AddToHook{Init}` or `{DeInit}` is dropped: the binding runs none of listings'
    hooks. `\lst@AddToHook{DeInit}{ZZH}` + three display listings: pdflatex prints ZZH 3 times, we print it 0 times; 2
  - LSTTCBRAW — commands made by `\newtcbinputlisting` (`tcblistingscore_code_tex.rs:261`) and tcolorbox's
    `\dispExample`, `\dispListing`, `\tcbusetemplisting` call the unbracketed `lst_process_display`, so a
    `\g@addto@macro\lst@DeInit{ZZD}` hook's text is dropped after them (pdflatex prints it once each, as they read back
    with `\lstinputlisting`); `\tcbinputlisting` itself is bracketed. Once bracketed they need the write-file aspect
    check too; 1
  - LSTTEENEST — a tcolorbox `listing file` box inside an open listings target (`\lst@BeginAlsoWriteFile{\jobname.x}`,
    a `\newtcblisting{tl}{listing only, listing file=\jobname.lf}` box "boxed", an `lstlisting` "inside",
    `\lst@EndWriteFile`, an `lstlisting` "after", with `\lstloadaspects{writefile}` and
    `\g@addto@macro\lst@DeInit{ZZD}`): pdflatex prints "boxed Two. inside Three. after ZZDFour.", we print
    "boxed ZZD Two. inside ZZD Three. after ZZD Four." — the tee and the target share one state
    (`\lxlstbeginwritefile`, `lst_writefile_open`, `\lx@lst@EndWriteFile`), so the tee's end clears the target; and an
    `\lstinputlisting{\jobname.x}` after the target ends shows an empty listing where pdflatex shows "boxed inside"
    (pre-existing). Fix: the tee gets its own state, or saves and restores the target's; 1
  - LSTWFLEAK — an `\lstnewenvironment` whose start code opens a target it never ends
    (`{\lst@BeginWriteFile{\jobname.wf}}{}`) hides every later listing: `LST@WF@file` is global where listings'
    `\lst@MProcessListing` let is group-local. pdflatex errs once ("`\begin{wf}` ended by `\end{document}`") and shows
    the second listing; we give 0 errors and drop it. Pre-existing; 1
  - LSTINLINEEOL — an `\lstinline` with no closing delimiter is not ended at the end of its line: in a paragraph
    pdflatex errs "lstinline ended by EOL" and prints "A abcB", we give 0 errors and take `B\end{document}` into the
    code; in an `l` cell we drop the rest of the document. Pre-existing; 1

## Notes

- LSTBOXIF: the binding's `\lst@boxtrue` is a no-op (so a copied `\lst@Init` opens no box), so a document's own
  `{\lst@boxtrue \lst@ifbox YES\else NO\fi}` prints NO where pdflatex prints YES; fix by keeping listings'
  `\def\lst@boxtrue{\let\lst@ifbox\iftrue}` and turning the box path off inside the listing's group only.
- LSTENDIGNORE: a listing environment's end skips `\lst@doendpe\@ignoretrue` (listings.sty:2218-2219), so
  `\begin{x}a\end{x}` then `B` on the next line reads "] B" where pdflatex reads "]B" (pre-existing).
- LSTWFTEE: an `\lstinputlisting` or `\lstinline` inside an open `\lst@BeginWriteFile` is displayed and not written to
  the file; pdflatex hides it and writes it (pre-existing).
- IFINNERPAR: `\ifinner` is true in horizontal mode inside a `p{}` cell and a `\parbox`, where TeX says false (kernel,
  pre-existing); a copied `\lst@Init` no longer depends on it.

## Closes

- LSTDISPLAYINIT
