## Rows

- v0.8.2:
  - C1BYTEACTIVE-a — under `[utf8]`, `\def <8E>{\'e}` with no `\catcode` line errs `expected:<cs>` and prints
    "caf<U+008E>", where pdflatex reads the byte utf8.def:174-190 already made active and prints "café": nothing marks
    the byte as the document's before the `\def` reads it (mouth.rs `utf8_c1_byte_is_owned`, OD #481's C1BYTEACTIVE
    addendum). RED `unicode-catcodes/utf8_c1_byte_def_without_catcode_red`; 1
  - C1BYTEACTIVE-b — an owned C1 byte and a U+008E of a UTF-8 line are one `T_ACTIVE(U+008E)` with one meaning:
    `\DeclareUnicodeCharacter{008E}{X}`, `\catcode`\<8E>=13 \def <8E>{\'e}`, then `caf<8E>` and a UTF-8 `<C2 8E>x`
    give 0 errors, "café and éx." (the declaration lost), pdflatex "café and Xx." (base 1 Error, "Xx"); with no
    declaration the UTF-8 character prints "é" where pdflatex errs "not set up"; a declaration and a `\catcode` with
    no `\def` print "X" for the byte where pdflatex errs "Invalid UTF-8 byte". Fix needs a route-distinct token or
    meaning (an `\lx@` name must not reach `tex=` or reversion). RED
    `unicode-catcodes/utf8_c1_owned_byte_and_declared_code_point_red`; 2
  - C1BYTEACTIVE-c — a `\catcode`\<8E>=13 \def <8E>{\'e}` before the first `\usepackage[utf8]{inputenc}` (or before
    `\inputencoding{utf8}` while already utf8) is overwritten by our utf8.def reload, which TeX's `[utf8]` skips when
    the format's `\inputencodingname` is utf8 (inputenc.sty:76); no repro yet; 1

## Notes

- C1NOOPCATCODE: under `[utf8]` a no-op reassertion of a C1 catcode (`\edef\x{\catcode142=\the\catcode142}\x`) now
  marks the byte as the document's, so a stray `<8E>` errs (ours "Unicode character (U+008E)", pdflatex "Invalid UTF-8
  byte", 1 `!`) and is dropped, as in pdflatex, where OD #481 kept its Latin-1 text.
