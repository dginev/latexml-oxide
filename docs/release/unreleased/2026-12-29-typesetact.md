  - **Typeset semiverbatim arguments keep babel shorthands at top level**: `Semiverbatim:typeset` variants now keep
    active characters live via `begin_semiverbatim_typeset`, preserve active shorthands through pre-expansion until
    digestion (`InertShorthands::preserve`), and match `:typeset` explicitly; `aastex`'s `\@@email` keeps `mailto:` inert.
