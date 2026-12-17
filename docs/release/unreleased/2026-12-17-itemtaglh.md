  - **List labels on their item's first line**: an itemize or enumerate label now shares the baseline of its item's
    first line when a site stylesheet sets a line-height on `.ltx_p` (issue #1209: the reporter's
    `.ltx_p{line-height:1.5em}` raised every number 3 px above its text), and, with no site stylesheet, when that first
    line is taller than the text (a formula, a footnote mark, a framed box, a larger font, an inline box: the label
    moves down about 2-10 px, toward where TeX sets it; nothing else moves). Nested lists, custom labels and
    right-to-left pages too; a label before a display, or before an empty box or an empty hyperref anchor and a display
    (`\item \mbox{} \[…\]`, `\item \hypertarget{x}{} \begin{align}`), keeps a line of its own. Browsers without CSS
    `baseline-source` (Safari and other WebKit browsers at this writing) keep the previous layout. Guards
    `cluster_cli::browser_render_item_tags` (Chrome and Firefox) and
    `witnessed_css_delta::item_tag_first_baseline_delta_stays_present`.
