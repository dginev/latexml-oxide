## Closes

  - PGFPLOTCOLOR (the binding had made pgfkeys' sentinels `\pgfkeys@mainstop` and `\pgfkeysvaluerequired` primitives, so
    `/pgfplots/.search also=/tikz` never ran `/tikz/.unknown`: bare colours, arrow specs and shape names were dropped
    without an error, and "requires a value" errors silenced; pgf's own definitions stand again, as in Perl. Guard repros
    `graphics-tikz/pgfplots_addplot_bare_colour_is_kept`, `pgfplots_cycle_list_colours_are_kept`,
    `pgfkeys_value_required_and_unknown_key_errors`, `pgfkeys_sentinels_under_babel_shorthands`; witnesses 2112.05664,
    1911.05953, 1905.00863, 1705.07115)
