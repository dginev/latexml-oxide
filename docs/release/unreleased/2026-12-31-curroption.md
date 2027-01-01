  - **`\CurrentOption` is empty again when the next package loads and after `\ProcessOptions`**, as in LaTeX: a class that
    loads geometry and then another package no longer gives an undefined-command Error.
    `\usepackage{caption}` after `[caption=false]{subfig}` or floatrow now sets the captions ("Fig. 1: …" for "Fig. 1. …").
