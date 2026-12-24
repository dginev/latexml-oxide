## Closes

  - TIKZNODETEXT, NODEALIGNCENTER (OXIDIZED_DESIGN_DIVERGENCES #1576; rows `graphics-tikz/tikz_text_width_cent*`,
    `tikz_centred_node_marks_its_paragraphs_only`)
  - TIKZNODEWRAP, TIKZFOFIT (guard `cluster_cli::browser_render_pictures::a_one_line_node_text_does_not_wrap`; SHORTSTACKPITCH stays open)

## Rows

LONG_TAIL:

  - ALIGNGROUPEND — [boxes] `\centering` or `\raggedright` in a group that ends before its paragraph does nothing in TeX: `{\centering x}`
    alone in a minipage or a `text width` node stands at the left, `{\raggedright x}` in an `align=center` node is centred; we (and Perl)
    apply the switch; 1
  - CENTREDLIST — [boxes] `{center}` and `\centering` mark a list `ltx_centering`, so its items are centred in the page; TeX sets them at the
    left (latex.ltx:15888 `\@trivlist`). Perl the same; TikZ nodes do it right (`tikz_sty.rs` `centre_node_paragraphs`); 1
  - CENTRELOST — [boxes] an inner `{\raggedright …\par}` takes the centring of the whole box: in a minipage with `\centering aa … {\raggedright
    cc\par}dd` neither `aa` nor `dd` is centred (`apply_aligning_context`, latex_constructs/mod.rs, clears the one saved context); 1

## Notes

  - TIKZNODETEXT: sseqdrawing, braids, witharrows and TikZ's graphdrawing run `\tikz@text@action` in node code of their own, where a
    centred `text width` is not marked.
  - NODEBOXINMINI: an `\fbox`, `\mbox` or `\shortstack` inside a minipage in a drawing breaks its one line; `\multirow{2}{2cm}{…}` and
    `tblr` cells with a width in a node stay on one line (probes; both as before).
  - 2604.03614: the lines of a small-font `\\` node stand too far apart and leave the box (as before).
  - A centred picture alone in a `p{…}` cell (`\begin{tabular}{p{6cm}}\centering \tikz…`) stands at the left of the cell under LaTeXML.css, as before.
  - Two pictures on one line of a centred minipage (`\tikz… \tikz…`) stay side by side but start at the left, as before.
  - A display formula in a `text width` node pushes the text below it out of the frame, as before.
