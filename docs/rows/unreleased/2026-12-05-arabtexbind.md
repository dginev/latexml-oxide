## Rows

- v0.8.2:
  - ARABTEXVERB — `\verb` or a `verbatim` inside an `arabtext` body under utf8: the body is read ahead, so a `%` starts a
    comment before `\verb` sees it; text after it is lost and a literal `\end{document}` can print (TeX errs "Illegal
    arabic command: \verb" too). Probes `scratch_revARABTEXBIND2/p/a02*`, `a03*`, `a06*`; 1
  - TXTSYMUNAVAIL — with `[LAE,T1]{fontenc}`, an Arabic letter in T1 text is dropped silently (`\TextSymbolUnavailable`
    is a no-op in sect08.rs) where pdflatex errs "Command \dal unavailable in encoding T1"; SHARED with Perl; 1
  - PROTUCHAR — `\DeclareUnicodeCharacter` defines an unprotected active character (sect08.rs; Perl the same), where
    utf8.def:178-188 makes the lead byte `\protected`: `\edef\x{د}` gives `\?\dal` (pdflatex `د`); PERL-ORIGIN; reach
    unmeasured (2003.09520 now bypasses it through the arabtex binding); 3
- LONG_TAIL:
  - ARABTEXRAW — arabtex without utf8 (`\setcode{arabtex}` transliteration, 8-bit scanners) still prints xnsh glyph slots
    in visual order; with ARABTEXTRANSUTF8 (`\transtrue`/`\arabfalse` and ASCII inside `\RL` under utf8, 2212.06468) it
    needs a transliteration-to-Unicode table; 5

## Notes

- ARABTEXWARNDUP: the utf8 transliteration Warning fires twice in a section title or caption (its toc/lof copy).
- ARABTEXARABMODE: `\begin{center}` or a nested `arabtext` inside `arabtext` is accepted where TeX errs.
- ARABTEXLT: a `<` inside a nested argument of `\RL`/`arabtext` (`\mbox{x<y>z}`) is still read as a Roman insertion.
- ENDDOCOPENENV: an environment open at `\end{document}` gives a Warning where LaTeX errs "\begin{x} ended by \end{document}".
