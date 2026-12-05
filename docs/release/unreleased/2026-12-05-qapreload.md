  - **quantumarticle, aa, AAS, ICML and MNRAS load xcolor as their class does**, without `table`, so colortbl and
    array no longer load ahead of ltxgrid, whose tabulars now set without errors (alignment: row LTXUTILTAB); a later
    `[table]` still loads colortbl. Guard `a_quantumarticle_copy_with_ltxgrid_sets_its_tabular`.
