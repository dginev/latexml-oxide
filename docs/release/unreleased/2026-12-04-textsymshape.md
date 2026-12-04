  - **`\o`, `\OE`, `\ss` and the other text symbols test as one character in `\if`.** stringstrings' `\substring`
    kept its letters and `\getaword` no longer stopped the conversion; `$\o$` warns as LaTeX does.
    OXIDIZED_DESIGN_DIVERGENCES #1211; repro `unicode-catcodes/text_symbol_is_one_token_while_typesetting`.
