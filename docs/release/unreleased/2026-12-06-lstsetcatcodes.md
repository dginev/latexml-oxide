  - **A listings style that names a listings internal converts without `\makeatletter`.** As in listings, `\lstset`,
    the style and language definers, `\lstinputlisting` and listing environments read their options with `@` a letter
    and `=` other, so `\lstset{basicstyle=\lst@ifdisplaystyle\small\fi}` no longer errs and sets displays small.
