  - **Text in a font encoding without a map keeps its characters, and Vietnamese (T5) has its map.** `Ơn Ấn "x" a<b>`
    printed `n ´n ”x” a¡b¿`; in notes under IL2, T5, L7x or QX `\%`, `\&` and `\i` vanished. A default text symbol prints
    its own encoding's glyph (`\j`, `\textlegacydagger`), and `\'`, `\``, `\=` compose in a tcolorbox. Guards `unicode-catcodes/`.
