  - **A character code above 255 keeps its character.** `\char"20AC` or `\symbol{"E9D9}` printed nothing under the
    default (pdfTeX) persona, as in Perl, and a `\chardef` of such a code printed the wrong character (its low byte)
    under every persona; both now print the Unicode character, as XeTeX and LuaTeX do, with a Warning under the pdfTeX
    persona naming the code where pdfTeX reports "Bad character code". A negative `\chardef`, which printed its wrapped
    byte, now prints nothing, as Perl does.
    Guards: `perfect_kernel_batchcharnonbmp`, `guard_rows::unicode_catcodes`.
