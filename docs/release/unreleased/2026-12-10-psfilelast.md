  - **Figures placed by a dvips `\special{psfile=…}`**: the file name or option written last is now read, so
    `\special{hscale=50 vscale=50 psfile=f.eps}` shows its figure and a last `vscale`, `angle` or offset applies; a
    `psfile=` special with no file name is a Warning. Spaces around `=` are read as dvips reads them, a value
    such as `hscale=50,vscale=40` is its leading number, and a `psfile=` inside PostScript code
    (`\special{ps: …}`) no longer makes a graphic. A `hoffset` or `voffset` no longer crops the figure or adds a blank
    margin (dvips only moves the figure), and an `hsize` written with a unit (`3in`) keeps it.
