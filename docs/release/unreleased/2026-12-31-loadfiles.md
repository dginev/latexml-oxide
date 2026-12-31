  - **A class that loads babel gets its language back**: a class asking for `frenchb`, `austrian`, `naustrian` or another
    old language name has its French or German headings and dates again, not an Error and English ones, and the commands
    of the files a class reads are no longer replaced by a document's `\providecommand` (regressions against 0.8.0).
