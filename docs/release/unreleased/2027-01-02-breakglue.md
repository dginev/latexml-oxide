  - **A forced line break keeps the two words around it apart**: `Sydney\break Locked` and `alpha,\linebreak beta` read "Sydney Locked"
    and "alpha, beta", not "SydneyLocked", in plain TeX and AmS-TeX too. A word typed with a hyphen (`mole-\linebreak cular`), Chinese
    or Thai, and a web address or a DOI broken by hand in running text, after a sign or between two `\url` stay whole.
