## Notes

- LSTLANGUNDEF: an undefined `language=` raises no Error (pdflatex errs); an unknown dialect falls back to the dialect-free language.
- LSTFIRSTLAST: `firstnumber=last` after a 3-line listing numbers from 3; pdflatex from 4.
- LSTILLEGALTYPE: an illegal delimiter type (`[ib]`, `[si]`) is read silently; `[im]`/`[idb]` are not invisible.
- LSTHTMLKW: an HTML keyword is styled outside a tag; pdflatex styles it only inside one.
- LSTALIAS: `\lstalias` does nothing, so an aliased language prints unstyled.

## Closes

- LSTLANGDELIM, LSTINVIS, LSTDELEXACT, LSTDELDELIM
