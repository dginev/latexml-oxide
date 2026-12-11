## Rows

Residuals found by BIBLATEXCITET's probes; each is the same on main (MAIN1211) unless the row says otherwise.

v0.8.1:

  - CITEMULTIDELIM — [binding] a textual citation merging same-author entries separates their labels with `,` where
    the style's `\multicitedelim` is `\addsemicolon\space` (biblatex.def:97; only the numeric .cbx files renew it to
    a comma, numeric.cbx:6; alphabetic.cbx:23-25 sets it between same-hash entries): `style=alphabetic`,
    `\textcite{sh,sh2}` of two Sterling–Harper 2021 entries gives pdflatex "Sterling and Harper [SH21a; SH21b]", ours
    "[SH21a, SH21b]" (main "[, ]", both links empty). The bibref's `yyseparator` is natbib's `,`; numeric is right
    ("[3, 4]"). Option: biblatex_sty.rs's textual bibref takes `\multicitedelim` as its `yyseparator`; 1
  - BIBLATEXNOBBLALPHA — [binding] with no `.bbl`, a biblatex `style=alphabetic` bibliography is numbered: the list
    and every citation print `[1]`, `[2]` where pdflatex + biber print `[Ang+21]`, `[SH21]` (`\cite` and `\textcite`
    agree with each other; a `shorthand` entry prints `[HoTT]`). Repro: `\usepackage[backend=biber,style=alphabetic]
    {biblatex}\addbibresource{r.bib}` with no `t.bbl`, `\textcite{sh}; \cite{sh}` and `\printbibliography`.
    Witnesses 2302.07029, 2609.15539 (root-cause report). Option: the `.bib` route computes biber's labelalpha
    (`make_alpha_label` is Perl's BibTeX `alpha`, not biber's template); 2

  - BLXSORTCOMPRESS — [binding] biblatex citations ignore `sortcites` and `numeric-comp` compression: `style=numeric-comp`,
    `\cite{sh3,ang,sh,sh2}` pdflatex "[1, 3–5]", ours "[5, 1, 3, 4]"; `\textcite{sh,sh2,sh3}` "[3–5]" vs "[3, 4, 5]";
    `style=alphabetic,sortcites` "[Ang+21; SH21a; SH21b; SH21c]" vs input order. The biblatex bibref lacks the
    `ltx_cite_sort`/`ltx_cite_compress` classes sect11.rs gives natbib and cite. Repro: the BIBLATEXCITET review's
    `p/n1.tex`, `p/a1.tex`. Same on main; 2
  - BLXLABELPREFIX — [binding] (suspected) `given_label` (make_bibliography.rs:3808) builds shorthand or
    labelalpha+extraalpha but not the `labelprefix` alphabetic.cbx:16 / numeric.cbx:17 print before the label; confirm with
    `\newrefcontext[labelprefix=A]` + `\printbibliography` against pdflatex; 1
  - BLXAUTHORTITLETEXTCITE — [binding] under `style=authortitle`/`verbose`, `\textcite` takes the numeric form ("Knuth
    [2, MFbook]", biblatex_sty.rs:1347 `!blx_is_authoryear()`) where pdflatex prints "Knuth (TeXbook) and Knuth (MFbook)"; 1

LONG_TAIL:

  - BLXAYSHORTHAND — [binding] under `style=authoryear` an entry's `shorthand` replaces the year in a citation
    (authoryear.cbx:11-19, :49-50 `cite:shorthand`): `\textcite{hott}` pdflatex "Univalent Foundations Program
    (HoTT)", ours "(2013)". Synthetic; 1
  - BLXAYCITEDELIM — [binding] under `style=authoryear`, `\cite{sh}` prints "Sterling and Harper, 2021a" where
    pdflatex prints "Sterling and Harper 2021a" (`nameyeardelim` a space), and `\textcite{sh,sh2}` merges into
    "Sterling and Harper (2021a, b)" where pdflatex prints "Sterling and Harper (2021a) and Sterling and Harper
    (2021b)". Synthetic; 1

## Closes

  - BIBLATEXCITET (new: a textual biblatex citation of a labelled entry prints its label; OXIDIZED_DESIGN_DIVERGENCES
    #786; guards `perfect_kernel_batchbiblatexcitet`)
  - BLXTEXTCITEALPHALABEL (the same defect, found by an earlier review: "Adams []" under `style=alphabetic`)
