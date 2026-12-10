  - **Under arabtex, `comment`, `lstlisting`, `verbatim*` and `filecontents*` convert as without it**: a `comment` body
    took the rest of the paper with no error and `lstlisting` was undefined; arabtex's own `\end` now serves only its
    Arabic environments. Guards: the `guard_rows::package_bindings` rows of `package-bindings/arabtex_*.tex`.
