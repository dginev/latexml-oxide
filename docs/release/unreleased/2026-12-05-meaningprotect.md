  - **`\meaning` of a kernel command LaTeX makes robust** (`\hat`, `\emph`, …) prints `macro:->\protect \hat  `, and
    etoolbox/xpatch hooks on it run as in LaTeX where they looped before; a later `\patchcmd` on it is refused as in
    LaTeX. Guards `perfect_kernel_batchmeaningprotect::*`.
