  - **A character code above 255 keeps its character.** `\char"20AC`, `\symbol{"E9D9}` or a `\chardef` of such a code
    printed nothing under the default (pdfTeX) persona, as in Perl; it now prints the Unicode character, as XeTeX and
    LuaTeX do, with a Warning naming the code where pdfTeX reports "Bad character code". Under the XeTeX and LuaTeX
    personas a `\chardef` of such a code printed the wrong character (its low byte); it prints the code point too.
    Guards: `perfect_kernel_batchcharnonbmp`, `guard_rows::unicode_catcodes`.
