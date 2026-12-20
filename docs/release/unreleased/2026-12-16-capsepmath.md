  - **A caption separator holding math is typeset**: caption's `\DeclareCaptionLabelSeparator{pipe}{ $\vert$ }` with
    `labelsep=pipe` gives "Figure 1 |" with the bar as math, where the tag read "Figure 1 $|$" (likewise `\(…\)`,
    `{\boldmath$…$}`, `\ensuremath`, and any separator part with no attribute form: `\emph`, `\textsuperscript`,
    `\newline`, `\rule`, `\cite`, `\footnote` …; a `\label` in the separator now labels the float, as in TeX); a text
    separator (`colon`, `quad`, `\textbar`) is unchanged, and an empty label (`labelformat=empty`) still has no tag and
    no separator (OD #1303). Guards `perfect_kernel_batchcapsepmath::{caption_separator_holding_math_is_typeset_in_the_tag,
    caption_empty_label_drops_its_typeset_separator}`.
