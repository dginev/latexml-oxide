  - **Figure files and lists that repeat a line thousands of times** (matplotlib's PGF output, R's tikzDevice, an
    `\input` on every line) are converted to the end; they no longer stop with "Infinite digestion loop"; nor does
    a long argument that repeats two characters or a siunitx number with a large exponent, late in a long document.
