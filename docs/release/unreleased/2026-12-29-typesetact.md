  - **Typeset semiverbatim arguments keep babel shorthands at top level**: `Parameter::setup_catcodes` and
    `Parameter::digest` now keep active characters live via `begin_semiverbatim_typeset` for `Semiverbatim:typeset`
    variants (while still neutralizing `SPECIALS` and `extraspecials`), fixing top-level `\email` and similar calls.
