  - **fontenc defines the NFSS font name of the codes in force (fontenc.sty:116).** After `\usepackage[T1]{fontenc}`,
    a preamble `\fontname\csname\f@encoding/…` no longer errs and `\font@name` names the new encoding's font. Guard
    rows `unicode-catcodes/fontenc_picks_up_the_nfss_font*.tex`, `fontenc_pending_family_*.tex`, `fontenc_stale_*.tex`.
