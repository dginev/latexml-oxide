  - **A caption in a box in a picture goes to its figure; the picture stays whole.** A `\caption` closing a minipage
    in a picture's `\put`, `\makebox(w,h)` or `\framebox(w,h)` was moved out of the drawing to the figure, leaving
    the insertion point there: each `\makebox` reported `Attempt to close </ltx:g>, which isn't open`, and the next
    `\put` landed in a second picture after the caption, with no message. The caption still becomes the figure's own,
    after the picture (after the text, for a picture set inside a paragraph or beside text in a box: a known gap), but
    the insertion point stays in the drawing, so the picture stays whole; it moves only when
    it alone is moved, to a float of its type holding no other caption. Otherwise (text after the caption in the box,
    the picture in a minipage, the figure's own `\caption`, a `\subcaption` or a `\captionof` of another type, two
    captioned boxes in one picture) it stays in its box as a numbered figure panel, where Perl keeps it, two captions
    keeping two numbers in source order. The move of a caption out of a rotated or scaled box, or a TikZ node, to its
    float (OXIDIZED_DESIGN_DIVERGENCES #529) is unchanged. Guards
    `perfect_kernel_batchpiccap::{caption_in_a_picture_box_moves_to_its_float, caption_in_a_picture_box_refusals}`.
