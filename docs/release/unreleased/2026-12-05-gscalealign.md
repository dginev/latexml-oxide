  - **A scaled, resized, rotated or reflected box in an alignment cell keeps the cell whole.** An `&` that a macro reads
    again inside `\scalebox`, `\resizebox`, `\rotatebox`, `\reflectbox` or scalerel's `\scaleobj`/`\scaleto`/`\scalerel`
    no longer ends the cell around the box, as in pdflatex, so the box's matrices and the cell's other content are kept.
