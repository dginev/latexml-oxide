## Rows

v0.8.1:

  - CAPCOLORSPLIT — [digestion] a coloured box the Home route empties:
    `\colorbox{yellow}{\begin{minipage}{5cm}\caption{Cap.}\label{t1}\begin{tabular}{c}cell\end{tabular}\par\noindent
    Note text.\end{minipage}}` in a table (pdflatex 0 `!`, one yellow 5 cm rectangle) gives on CAPINBLOCK 0 Errors and
    the colour split per moved element — a full-width yellow caption, a yellow table over its cell only, a yellow note,
    unpainted gaps, an empty first panel — and the List of Tables entry painted too (`backgroundcolor` on the
    toccaption; LaTeXML.css:936-938, :998); MAINDEC09d keeps Perl's verdict (3 Errors, one painted minipage). A
    regression for the `\noindent` shape (the twin without it does the same on MAINDEC09d); adjustbox `bgcolor=` alike.
    The decline's paint test reads `backgroundcolor` on the elements up the climb, but `\colorbox`'s colour is merged
    from the font after the decision. Fix: decline also when the box's material carries a background colour (read from
    the box's font), or carry one colour region to the float; 3

v0.8.2:

  - CAPTWOINBOX — [digestion] two captions in one boxed minipage or cell minipage become one float holding both labels:
    repros captions-floats/two_captions_and_a_noindent_note_in_an_hbox_minipage (pdflatex "See Tables 1 and 2", both in
    the list of tables; the twin without `\noindent`: "See Tables 2 and 2", one entry) and
    two_captions_and_a_noindent_note_in_a_tabular_cell_minipage (the Panel route: one figure panel `S0.F2`
    holding both captions and both labels). The
    `\noindent` shapes keep Perl's Errors (the last unwrap declines a box with two numbered captions; guard
    `perfect_kernel_batchcapinblock::two_captions_and_a_noindent_note_in_an_hbox_minipage`); the twins are silent. Fix:
    split the box's content at each caption into its own float or panel; 3

LONG_TAIL:

  - CAPFRAMEEMPTY — [digestion] the move of a box's content to its float (`plan_placement`'s Home, block_insertion.rs)
    empties the frame around the box: `\begin{table}\fbox{\begin{minipage}{5cm}\caption{Framed.}\label{fb}\begin{tabular}{c}c\end{tabular}\par
    Note fb.\end{minipage}}\end{table}` (pdflatex 0 `!`, all framed) leaves `<text framed="rectangle"
    cssstyle="padding:3.0pt"/>` empty (a bordered square) and the content after it unframed, 0 Errors, on MAINDEC09d
    and CAPINBLOCK alike (also with no note, caption + tabular only). The `\noindent` shape keeps Perl's verdict (3
    Errors, content framed; guard `perfect_kernel_batchcapinblock::noindent_note_beside_a_caption_in_an_fbox_minipage`).
    Not v0.8.1: pre-existing, no words lost, synthetic only. Fix: carry the frame to the moved content, or the Panel
    route; 3
  - CAPTIKZLEAVE — [digestion] a TikZ node minipage that opens with its caption, `\node at (2,1)
    {\begin{minipage}{3cm}\caption{Cap q.}\label{fq}\par Inside text.\end{minipage}};` in a figure: "Inside text."
    moves out of the drawing to after the `ltx:picture`, 0 Errors, on MAINDEC09d and CAPINBLOCK alike
    (`climb_crosses_drawing` lets a pgf caption climb, 2008.05535). The `\noindent` shape keeps Perl's verdict (3 Errors,
    the text in the node; guard `perfect_kernel_batchcapinblock::caption_first_noindent_text_in_a_tikz_node_minipage`).
    Not v0.8.1: pre-existing, no words lost, synthetic only. Fix: Home never moves non-caption content across a
    drawing; 3
  - CAPMIDORDER — [digestion] a caption in the middle of a boxed minipage moves after the box's trailing content:
    `\hbox to \hsize{\hss\begin{minipage}[t]{5cm}\noindent Before text.\caption{Cap mid.}\label{tm}\par\noindent More
    after.\end{minipage}\hss}` in a table gives "Before text. More after." then the caption (pdflatex: source order);
    MAINDEC09d and CAPINBLOCK alike, twin too. Not v0.8.1: pre-existing, no words lost,
    synthetic only (as CAPTIKZLEAVE); 3
  - CAPFLOATBLOCK — [digestion] a float holding an `ltx:block` of `Para.class` content beside its caption (the
    CAPINBLOCK census's cluster B, 51 papers: 2004.14960, 1811.08751, 1410.3314, 2310.12571, 2402.17043, 2005.13654,
    0707.2558; overlaps FLT-12 1404.0027, 2108.03515); 3
  - CAPSVGG — [digestion] a caption beside `svg:g` drawing content in one box (cluster C: 1703.06327, 253 Errors;
    2410.22798); the Home route does not cross the drawing; 3
  - CAPLISTINGLINE — [digestion] a caption in a box inside a `ltx:listingline` (`[break, para, caption]`; 4 papers:
    0812.4293, 2210.04312, 2506.04194, 2607.08677); 3
  - CAPNOCONTEXT — [diagnostics] the `malformed:_CaptureBlock_` warning of a caption box with no context in its message
    (12 papers: cond-mat0511175, 2006.04079, 1806.02704, 1904.12595); triage which box each is; 1
  - CAPINSECT — [digestion] inline sectioning beside a caption in a boxed minipage (1703.03459 `\paragraph`s,
    2609.22868 `\section`s; repro captions-floats/paragraph_beside_a_caption_in_an_hbox_minipage): E=4 in Perl and ours,
    the table should hold its caption and the `\paragraph` go after the box; 3

## Notes

- CAPPANELEMPTY: an `\hbox` or adjustbox the Home route empties leaves an empty `figure_panel` `<p><text/></p>` in its
  float, which also tags the float `ltx_panels_gallery` (guards `perfect_kernel_batchcapinblock::noindent_note_beside_a_caption_in_an_hbox_minipage`).
- CAPQUOTE: a `{quote}` around a boxed captioned minipage loses its content to the float (the 62zd leak), twin and
  `\noindent` shape alike.
- CAPIDPREFIX: ids in an unwrapped note keep the removed para's prefix (`S0.T1.p1.m1` after `S0.T1.p1` is gone); no id
  is duplicated (KNOWN_PERL_ERRORS #553's unwrap).
