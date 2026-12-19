  - **minted listings follow the minted version a paper loads.** Where minted 2 and minted 3 behave differently, a
    listing now behaves as the loaded version does, read from its date: with `autogobble` and a `firstline` cut, minted
    3 keeps the indent the whole code shares (minted 2 removes the shown lines' own), and a minted 2 `\newminted`
    environment reports options written on its `\begin` line as an error, as minted 2 does, where minted 3 applies them.
    `firstline=\fl` given by a macro now cuts where the macro says. Text after a minted environment's `\begin` line is
    reported as fancyvrb reports it, an error, not listings' warning.
