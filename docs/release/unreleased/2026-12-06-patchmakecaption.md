  - **IEEEtran's `\@makecaption` is the class's own**, by class mode: a document's or ieeecolor's
    `\patchcmd\@makecaption` finds what it searches for and no longer runs its failure branch; `technote` clears
    `conference`, and under caption a package's direct `\@makecaption` call (xtab) takes caption's separator.
