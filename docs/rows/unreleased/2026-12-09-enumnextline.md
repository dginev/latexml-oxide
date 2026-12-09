## Notes

- ENUMSTYLEKEYS: `\SetEnumitemKey{x}{style=nextline}` + `[x]`, `\SetEnumitemValue{style}{…}{…}`, `style=\macro`: no
  class (no-ops in enumitem_sty.rs; a macro value is unexpanded); layout only.
- ENUMSTYLEBAD: `[style=]` / `[style=foo]`: pdflatex 1 `!` "Unknown value … for key 'style'" (enumitem.sty:184-186),
  ours 0 Errors; waits on binding `\SetEnumitemValue`.
- ENUMDESCSTAR: `\begin{description*}[style=nextline]` (`inline`): pdflatex 4 `!` "Non standard \item", ours 0 Errors,
  no class (pre-existing).
- ENUMLABELWIDTH: nextline's own-line threshold is TeX's `\labelwidth` (`labelwidth=`, `widest`); the CSS uses the
  list's indent (OD #1264); no `--ltx-desc-labelwidth` yet.
- ENUMNARROW: `leftmargin=6cm` on a 375px viewport leaves the body a thin column: pre-existing for itemize, and
  now for a nextline/multiline description too.
- ENUMMLATOM: `[style=multiline]` `\item[$a_1+…+a_8$]` at 375px: an unbreakable label past half the list overlaps its
  body (no words lost); `overflow-x:auto` makes each math label a 1-3px vertical scroll box.
- ENUMFLUSHNL: `\begin{description}[style=nextline,leftmargin=*]`: class `ltx_leftmargin_flush` is not read by
  LaTeXML.css; the indent stays 5em (enumitem: the widest label's width); layout only.
- ENUMINBOX: a nextline/multiline description in a minipage or a tabular `p{}` cell is a `span.ltx_description`, so
  the `dl.`-keyed layout rules do not apply; layout only.
- ENUMNLURL: a `style=nextline` label that cannot break (`\url{…}`) overflows a 375px page in Chrome (base too);
  `overflow-wrap:anywhere` on the nextline `dt` fits it; Firefox breaks it; layout only.
- ENUMSHRINK: a multiline description inside an `{enumerate}` item: the item's inline-block para shrinks, so the label
  column is ~91px at 820px and a long word splits mid-word (base/r2 overlapped); layout only.
