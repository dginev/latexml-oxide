## Rows

Residuals found by BLXCITEFORMS's probes; each is the same on main (MAIN1368).

LONG_TAIL:

  - BLXCITETITLEQUOTE — [binding] biblatex `\citetitle{k}` of an article prints its title bare where pdflatex quotes it,
    "“First Things”" (biblatex.def:2527 `\printfield[citetitle]{labeltitle}`, standard.bbx's `citetitle` format
    `\mkbibquote` for an article, `\mkbibemph` for a book); every style. Repro
    `index-bib/biblatex_citeyear_prints_the_year_numeric.tex` (third paragraph); 1
  - NATBIBCOLLAPSENOTE — [post] natbib's numeric collapse (OD #123 `force_numeric`, `crossref.rs` ~:2854-2880) drops a
    citation's postnote: `\citet[p.~3]{a}` of a plain `\bibitem{a}` prints "1", pdflatex "(author?) [1, p. 3]"
    (author-year mode: "[1]" vs "(author?) (1, p. 3)"); the collapse ignores the bibref's phrases, so the note's words
    are lost. Same on main; 3
  - BLXSUPERCITEFALLBACK — [binding] `\supercite` in a style that does not declare it falls back to `\cite` silently,
    where biblatex warns "'\supercite' not defined by citation style. Falling back to '\cite'" (biblatex.sty:1490-1494);
    `\supercites` there is a biblatex Error in pdflatex (25 `!`), ours the `\cite` fallback with no diagnostic; 1
  - BLXFIELDNAMELESS — [post] the field cites of an entry with no name or field outside the numeric path:
    `\citeauthor{web}` prints "3" (pdflatex nothing), an author-year `\citetitle{web}`/`\citeyear{web}` prints a bare
    "3" (pdflatex "Web Page"), and `\citeyearpar{web}` prints "(3)" (pdflatex "()"); repro the BLXCITEFORMS reviews'
    `e_authoryear`/`d_numeric`; 1

## Closes

  - BLXCITESNOTE (biblatex `\cites` and its siblings keep every citation's notes and the list's `(pre)(post)`;
    KNOWN_PERL_ERRORS #1477; guards `perfect_kernel_batchblxciteforms::{numeric_cites_keep_every_citation_s_notes,
    authoryear_cites_read_the_list_s_notes}`)
  - BIBLXCITEYEAR (biblatex `\citeyear` prints the year in every style, as `\citetitle`, `\citeyearpar` and `\citefield`
    their field; KNOWN_PERL_ERRORS #1477; guard `perfect_kernel_batchblxciteforms::numeric_citeyear_prints_the_year`)
