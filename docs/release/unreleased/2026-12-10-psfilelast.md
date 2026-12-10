  - **Figures placed by a dvips `\special{psfile=…}`**: the file name or option written last is now read, so
    `\special{hscale=50 vscale=50 psfile=f.eps}` shows its figure and a last `vscale`, `angle` or offset applies; a
    `psfile=` special with no file name is a Warning.
