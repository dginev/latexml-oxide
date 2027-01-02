## Rows

v0.8.2:

  - BLXGROUPEDTITLETAIL — [bibliography] a biber field printed inside `\mkbibemph{…}` (`journaltitle`, `booktitle`, `maintitle`,
    `issuetitle`, `title` and `subtitle` of a book, report, misc or online entry) that ends in a macro which puts its argument
    back (`\removefirstdot`) gives 2 Errors, TeX none: 2310.03011's one `journaltitle`. A macro that drops it errs in TeX too. A
    tail there must tell the two apart: biblatex's own `\begingroup … \endgroup` (biblatex.sty:4193) does, but our stomach does
    not recover at the `}` as tex.web §1069 does (4 Errors, the entry's number lost). Under a style or document that prints the
    title plain (phys.bbx:93, ieee.bbx:58, `\DeclareFieldFormat{title}{#1}`; with BLXUSERFORMATS) neither macro errs in TeX.
    Repro `index-bib/biblatex_bbl_field_tail_still_wrong.tex`; 1

LONG_TAIL:

  - BLXUNITENDLAX — [bibliography] laxer than TeX: a bare accent at the end of a biber field whose format has no `\isdot`
    (`howpublished`, `volume`, an article's `title`) errs in pdflatex, `\blx@endunit`'s `\endgroup` standing in the accent's
    box; ours shows the accent with no Error. Laxer too where a style or document sets the field in a group (`\mkbibparens`:
    apa's `number`, an own format of `note`). With it BLXCSQUOTESTITLE. Synthetic; 0
  - BLXUNITENDNAME — [bibliography] a biber field that ends in a bare `\url`, `\index` or `\bibstring` shows the name of our
    command, `lxBibUnitEnd`, on the page (2 to 4 Errors before); pdflatex shows `\isdot` after `\url`, nothing after the other
    two. Synthetic, none of 16,922 values; 0
  - BLXXSPACELATE — [bibliography] xspace loaded in an `\AtBeginDocument` that runs after biblatex's: a note `Word\xspace` keeps a
    blank at its end. Cure: `\lxBibUnitEnd` among the exceptions of `xspace_sty.rs`. Synthetic; 0
  - BLXTWOARGTAIL — [bibliography] a biber `note` ending in a macro of two arguments, or a `version`, `type` or `pubstate` in
    one of one argument, gives 2 Errors, TeX none (`\isdot` and `\blx@endunit` both stand behind a note). Same repro. Synthetic;
    0

## Notes

- BBLFIELDTAILHREF (v0.8.2): the Errors of a field ending in `\href{u}` are gone; the page holds the link without text, as 0.8.0
  had it. What it should show is the part that stays open.
- BLXLISTITEMTAIL (v0.8.2): its file is `index-bib/biblatex_bbl_field_tail_still_wrong.tex`; `\isdot` stands behind each item
  (biblatex.def:617-620). Fix: the tail behind each top-level item where `bib_field_source` writes a list.

## Closes

- BLXFIELDTAIL (v0.8.1).
- BLXFIELDEND (v0.8.2): the same fault.
- BLXJOURNALTITLETAIL (LONG_TAIL): in BLXGROUPEDTITLETAIL.
