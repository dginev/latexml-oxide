  - **apxproof's appendix titles each group of deferred proofs "Proofs for Section N (title)"**, as the PDF does; the
    headings were missing and every deferred proof followed the last section of the body (issue 1328).
  - **apxproof's appendix keeps characters declared with `\DeclareUnicodeCharacter`** as written, so a deferred proof
    or a `toappendix` block no longer shows "ensuremath" as text, loses the space after a character such as `→`, or
    loses its body to errors (issue 1328).
