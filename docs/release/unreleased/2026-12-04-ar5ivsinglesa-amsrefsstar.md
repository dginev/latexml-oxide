  - **An amsrefs `\begin{biblist}*{labels={numeric}}` keeps its bibliography**: the key list after the star was a
    bibliography item of its own, which hid every `\bib` entry from the HTML. Repro
    `index-bib/amsrefs_biblist_star_setup_keys`; KNOWN_PERL_ERRORS #1382.
