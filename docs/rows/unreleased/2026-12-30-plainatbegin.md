## Rows

v0.8.2:

  - PLAINLANGBINDING — `\input german.sty`, `\input ngermanb.sty` or `\input francais.sty` in a plain TeX document: the
    language binding runs without the LaTeX format (7-20 Errors: `\providecommand`, `\bbl@main@language` undefined) and
    `"a` stays unconverted, where pdftex prints the umlaut with 0 errors; Rust-vs-Perl not classified; weight: low
  - PLAINBABELDEFAT — a bare `\input babel.def` or `\input plain.def` with `@` of catcode 12: TeX leaves the file at
    babel.def:35-36 (`\ifx\ldf@quit\@undefined` reads as `\ifx\ldf @`), 0 errors, nothing loaded; our binding reads the
    whole file with `@` a letter and raises TeX's `\bbl@opt@layout` Error (1 Error, the text unaffected); weight: low
  - PLAINSTUBNAMES — `\languagename` (`tex_hyphenation.rs`) and `\@ifundefined` are defined in our plain base, where
    plain.tex, Perl's TeX.pool and TeX leave them undefined; babel.def:701, :1187 and german.sty:47 probe them; no
    paper seen to depend on it; weight: low

## Notes

- PLAINATBEGIN leaves one Error on its `\input plainenc` papers, `undefined:\bbl@opt@layout` at `txtbabel.def:40`:
  pdftex of TL 2025 stops at the same token of the same line, so it is TeX's own and is not suppressed.

## Closes

- PLAINATBEGIN — a plain TeX document no longer has `\AtBeginDocument` defined (`latexml_engine/src/tex.rs`; a
  Rust-only stub, OD #536's rule for a seventeenth name), so babel.def:43 and hyphen.cfg:44 take their plain branch.
  Witnesses 1412.7992, 1403.2253, 1810.11005, 1211.2009, 1601.05984, 1701.08017, 1905.01439, 2111.08613. Guards: the
  rows of `loader/plain_atbegindocument_*`, `loader/plain_plainenc_*`, `loader/plain_spanish_sty_*`,
  `loader/plain_hyphen_cfg_idiom_sees_plain.tex`.
