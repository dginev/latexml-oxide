  - **Plain TeX and AMS-TeX documents keep their own short names**: `\let\<\negthickspace` or an active `|` let to
    `\mathstrut` no longer ends the conversion (a regression against 0.8.0); a document's own `\[` and `\]` outlive a
    later `\input amstex`; AMS-TeX's `\medspace` and `\thickspace` are defined.
