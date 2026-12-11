  - **An overpic figure shows its image under its labels**: the image of an `overpic` environment, and any graphic
    put in a picture inside a box (`\put(…){\mbox{\includegraphics…}}`, `\fbox`, `\usebox`), is drawn in the HTML.
    Before, the browser drew only the labels. A picture label mixing text with bold text or a formula
    (`\put(…){A \textbf{B}}`, `\put(…){y = $x$}`) now shows all its parts on one line, as in the PDF (a `\parbox` in
    it still breaks at its width), scaled, rotated and stacked labels included, and a `\\` inside a label no longer
    breaks it, as in the PDF, and a coloured label (`\color{white}`) keeps its colour instead of turning black.
    Text typed in a picture outside any `\put` appears at the picture's lower-left corner, not at its top.
    `\usepackage[abs]{overpic}` (and `permil`) now sets how every overpic reads its coordinates, and `\setOverpic` is
    available (it reports a key it does not know); before, labels of an `abs` document landed far from their image.
    The overpic keys `percent`, `abs`, `unit=` and the like in an environment's options no longer raise "unknown
    KeyVals key" warnings. Guards: `perfect_kernel_batchoverpicsvg`.
