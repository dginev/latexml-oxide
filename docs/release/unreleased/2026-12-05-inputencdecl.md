  - **`\DeclareUnicodeCharacter` follows `utf8.def` on every input route**: a control character declared under kotex or
    CJK works, `\UseRawInputEncoding` runs, and a code point below U+0080 whose character is not active errs, where it
    rewrote every `A` of `{0041}`. Repros in `unicode-catcodes/`.
