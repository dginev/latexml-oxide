  - **minted listings are set in typewriter with straight quotes, as minted sets them.** A minted listing, a
    `\mintinline` snippet and a `\mint` line print their code in the typewriter font with straight `'`, `` ` `` and
    `"`, where they were set in the roman font with curly quotes (`x = 'a'` printed `x = ’a’`). The listing's own
    `fontfamily`, `fontsize`, `fontseries`, `fontshape` and `curlyquotes` options, `\setminted`'s and a document's
    `\fvset` apply, so `[fontfamily=helvetica,fontsize=\small]` sets a smaller sans listing and `curlyquotes` curls its
    quotes.
