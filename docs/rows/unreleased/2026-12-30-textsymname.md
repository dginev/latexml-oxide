## Rows

v0.8.1:

  - TEXTCMDOVERGLYPH — a document's own `\ProvideTextCommand{\DJ}{OT1}{[own DJ]}` or `\DeclareTextCommand{\th}{OT1}{[own th]}` loses
    to the built-in glyph: pdflatex prints "[own DJ]oković, [own th]orn", ours "Đoković, þorn" with 0 errors, as Perl
    (`text_command_may_define`, sect08.rs, keeps a defined `\DJ`). Seen in the shapes of 2501.00574, 2503.02787, 1910.04982; weight low
  - TEXTSYMMEANING — `\edef\Kept{\O}` then `\DeclareRobustCommand{\O}{…}` and `\expandafter\meaning\Kept`: ours prints
    `macro:->\protect \O ` (`robust_wrapper_text`, tex_debugging.rs, reads the private name as `\O`), pdflatex `\char"1F`. The glyph
    itself is typeset right; `\hbar`'s private name has the same property. The private name is reachable by `\csname`:
    `\ifcsname L\space\space\endcsname` is true and `\csname L\space\space\endcsname` prints the glyph (pdflatex: false, nothing);
    weight low
  - IFDEFINABLENEVERASKED — `\newlength`, `\newcounter` and `\newfont` never ask `\@ifdefinable` (latex.ltx:10252, :10124, :14097):
    they define over a defined name with 0 errors where LaTeX errs (as Perl), and leave a pending
    `\let\@ifdefinable\@rc@ifdefinable` (exercise.sty:844 `\renewcounter`) for the next `\newcommand`. elsarticle's `\newproof`
    refusal (`elsarticle_cls.rs:160`) and `\providecommand` of an undefined name decide in Rust under a document's own
    `\@ifdefinable`, which is not asked. `\newtheorem` under it asks only for a name the document declared before, and with an
    empty definition, so the first declaration stays: `\newtheorem{lem}[thm]{Lemma}\newtheorem{thm}{Satz}\newtheorem{cor}{C}[section]`
    under a macro that records and grants: pdflatex asks `\lem \thm \cor` and prints "Satz 1", ours asks `\thm` and prints
    "Theorem 1"; weight low

## Notes

- `\@ifdefinable` in the declarators (`current_ifdefinable`, sect08.rs): the kernel's test is the one `\@@ifdefinable` means
  (latex209.def's replacement included, which sets both); `\@rc@ifdefinable` grants and is consumed by `\new@command`,
  `\new@environment`, `\renew@environment`, `\renew@command`, `\provide@command`, `\declare@robustcommand` and `\newtheorem` (of
  a fresh name too); any other meaning is the document's macro, run with the name and `\lx@define@command` /
  `\lx@define@environment` (gzt.cls:21-28 records names so). For an environment the macro is asked about the begin code alone:
  the end code is defined after it, whatever it answers (`\lx@define@environment@end`; latex.ltx:1324-1331), and
  `\renew@environment` sets `\<name>` to `\relax` before asking (:1320), so a refusal there leaves the environment undefined, as
  in LaTeX (1 Error at its `\begin`; pdflatex 2 `!`). A kernel refusal is unchanged (row NEWENVREFUSEDEND).
  `\renewenvironment{quote}` over the binding's environment is unchanged (the binding's `{quote}` stays, with or without the grant).
  A locked environment (`abstract`, `thebibliography`) is not put to a document's own macro at all, where LaTeX asks it.
- makecmds.sty's `\makecommand` over a defined command was the same silent loss (`\makecommand\foo[1]{NEW #1}` printed the old
  `\foo`); it takes the same cure, as do isov2.cls `\make@command` and glossaries-extra-bib2gls.sty:151.
- babel catalan's `\l.l` prints as `l`, a raised `.`, `l` in three `ltx:text` (no word is split); not changed here.

## Closes

- TEXTSYMNAME — a text symbol's glyph has a private name (`def_text_symbol`, sect08.rs: `private_name`, the name and two spaces,
  where LaTeX has `\<enc>\cs`), so `\DeclareRobustCommand\cs`, which writes `\cs␣`, leaves a copy saved with `\let`, `\edef` or
  `\expandafter` intact (OD #1211 extended, KPE #1719). Witnesses 1903.03431 1301.6502 1011.5349 2312.00101 2012.14143 1803.02902
  1812.05142 2105.14863 2105.02383 1611.02246 1807.05202 1607.04981 2109.15201 2312.07145 2506.13673 2509.02838 2312.06930
  (each a Fatal before, 0 errors now); 2505.05078 and 2605.05840 unchanged. Guards: the rows of
  `unicode-catcodes/{text_symbol_glyph_survives_a_redeclaration,babel_language_file_redeclares_a_text_symbol}`.
- TEXTSYMINNER — the same mechanism (2311.18431: `\let\textl\l` + `\DeclareRobustCommand{\l}{\ifmmode\ell\else\textl\fi}`); its
  Fatal is gone, its 90 `\setlist` Errors are another row.
- NEWCOMMANDIFDEFINABLE — a declaration asks what `\@ifdefinable` means at the call (latex.ltx:1243-1246, :1287-1309, :1324-1331).
  Witnesses 1012.3628 (8 `undefined` Errors → 0), 2604.03694 (1 → 0). Guards: the rows of
  `macro-state/{newcommand_asks_the_current_ifdefinable,new_environment_asks_the_current_ifdefinable,newcommand_asks_a_documents_own_ifdefinable,new_environment_asks_a_documents_own_ifdefinable}`.
