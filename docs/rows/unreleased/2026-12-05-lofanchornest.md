## Rows

v0.8.1:

  - ANCHORLINKCOLOR — a link inside coloured text shows the browser's link colour, not the text's: no LaTeXML.css rule
    colours `a` inside `[style*="--ltx-fg-color:"]`, so `{\color{red}\hypertarget{r}{see \ref{y}}}` (now a span around
    the moved text) shows a blue "1" where base's link carried the colour; pdflatex without colorlinks prints it red.
    Fix: `a { color: inherit }` there, mirrored in ar5iv-css; verify in a browser; 1

## Notes

- TOCCAPID: `\caption{C \protect\hypertarget{tg}{T}}`: the hidden toccaption copy takes id `tg`, the caption `tga`, so
  `\hyperlink{tg}` reaches no HTML id (base too; also `\section[short]{…}`).
- ANCHORPERLXML: Perl's XML for `\hypertarget{x}{see \ref{y}}` (also `\cite`, `\textbf{…\ref}`) still gives `<a>` in
  `<a>`; an `ltx:anchor` descendant predicate fixes it at +0.25-0.29 %.
- CONTACTANCHORID: a `\hypertarget` in amsart's `\email`/`\urladdr` gets id `ma`/`ua`, so `\hyperlink{m}` leads nowhere
  (sibling of TOCCAPID).
- GLSINLINK: `\hyperlink{z}{to \gls{term}}` puts the glossary link's `<a>` inside the ref's `<a>` (base the same).
- HYPERLINKMISSINGWARN: `\hyperlink{s2}{…}` to a mere `\label{s2}` gives 0 warnings; pdflatex warns "name{s2} has been
  referenced but does not exist", Perl "Missing DB Entry for ID: s2".
- HYPERTARGETPOINT: hyperref (hyperref.sty:4805-4810) puts every `\hypertarget` as a point before its text; ours
  wraps text holding no link. Decide if all become points (keeping font and colour).
- ITEMHYPERTARGETSPACE: `\item {\small \hypertarget{l}{see \ref{y}}} rest` drops the space before "rest" (Perl and
  base the same; pdflatex keeps it).
- REFINMATHITALIC: `$x=\ref{y}$` sets the number italic; pdflatex sets the `\ref` digit upright (math parked).

## Closes

- LOFANCHORNEST
- OPEN_ROWS FRAG's `strip_ref_display_fragids` item ("narrow to IDs absent from the ObjectDB"), already removed from
  OPEN_ROWS in this branch: CrossRef now strips only its own copies.
