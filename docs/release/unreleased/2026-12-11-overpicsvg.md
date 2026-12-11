  - **An overpic figure shows its image under its labels**: the image of an `overpic` environment, and any graphic
    put in a picture inside a box (`\put(…){\mbox{\includegraphics…}}`, `\fbox`, `\usebox`), is drawn in the HTML.
    Before, the browser drew only the labels. A picture label mixing text with bold text or a formula
    (`\put(…){A \textbf{B}}`, `\put(…){y = $x$}`) now shows all its parts, and a coloured label (`\color{white}`) keeps
    its colour instead of turning black. `\usepackage[abs]{overpic}` (and `permil`) now sets how every overpic reads its
    coordinates, and `\setOverpic` is available; before, labels of an `abs` document landed far from their image. The
    overpic keys `percent`, `abs`, `unit=` and the like in an environment's options no longer raise "unknown KeyVals
    key" warnings. Guards: `perfect_kernel_batchoverpicsvg`.
