## Rows

v0.8.1:

  - SETCITEOWN — a class's own `\setcitestyle` (nimeart.cls:306, jfp-epi.cls:375) sets natbib's switches, not our citation style:
    author-year marks where the PDF prints "[1]" (2611.07210), and round brackets around the numbers of 2608.03040. The `.bst` of
    2604.25879 (jfplike) writes no year letter, so "(Ranocha and Ketcheson, 2021)" names two works there, which 0.8.0 told apart
    (2607.01363's "RTCA 2011" too); a `.bib` year "2023a" is cut to "023a" by that style (2604.18593, 2604.18300, 2607.01363): 4 of
    12 such papers of JFP, none of 10 of NIME. 2611.24984 has its letters.
    Cure: `\NAT@@setcites` carries `\ifNAT@numbers`, `\NAT@open`, `\NAT@close` and `\NAT@sep` into our values; its own
    comparison; 2
  - RMPAUTHORYEAR — [REVTeX] `\documentclass[rmp]{revtex4-2}` (4-1, 4.0 alike) cites by author and year in round brackets
    (apsrmp4-2.rtx:235, rmp.rtx:195), ours by number on every build: `revtex4_cls.rs` sets `numbers` for every journal. 2406.19728,
    1810.11473; 16 of 5,934 REVTeX papers. Cure: after natbib loads, `rmp` runs its `\bibpunct{(}{)}{;}{a}{,}{,}` and lets `\cite` to `\citep`; 1

v0.8.2:

  - AUXPROTSTYLE — a class whose `\bibliographystyle` writes `\bibstyle{…}` with `\protected@write`: the style is not read, one
    Warning. sect13.rs `\protected@write` writes a text that holds `\newlabel` only; let it write one that holds `\bibstyle` too.
    No paper seen. Repro index-bib/style_written_by_protected_write_red; 1
  - NATPUNCTLATE — natbib's `\bibstyle@<style>` punctuation reaches the citations after `\bibliographystyle` only: with the
    style beside the list, `\citet` prints "Zed (2001)" for plainnat's "Zed [2001]" (up to 538 of 9,551 natbib papers of
    the census, by their text; the `.aux` is read at
    `\begin{document}`, natbib.sty:232, :292-302). The kernel's command and a class's own alike, 0.8.0 alike. A
    class's own command that writes in braces in the body loses it altogether: `\bibpunct` is `\gdef` in natbib.sty:292-302, local
    in natbib_sty.rs:1326; 2
  - SETCITELIST — `\setcitestyle{numbers}` or a numeric `\bibpunct`, `\bibliographystyle{plainnat}` and a `.bib` or a shipped `.bbl`: the marks are "(1)",
    the list's labels "Abe and Car [2024a]" and `\citeyear` "2024a", 0.8.0 alike; pdflatex "[1]" and "2024". `\NAT@@setcites` is
    empty before the document: natbib.sty:346 lets `\bibstyle` to `\@gobble` there, so the style's `\bibstyle@plainnat` does not
    set author-year again. Needs its own comparison (a numeric style after an author-year `\bibpunct`); 1
  - BIBENTRYBIB — `\bibentry` with a `.bib` and no `.bbl` prints nothing, one Warning ("no stored entry"); pdflatex prints the entry; 2
  - AUXJOBNAME — a main file name with a space (`my paper.tex`): TeX's `\jobname` has quotes, `"my paper"`, ours none, so
    `\openout\@mainaux\jobname.aux` opens another file, and a `\bibstyle` or `\newlabel` written to the `.aux` is not read; 1

## Closes

  - BIBCONCATSPACE — the pieces of a `#` value keep their spaces. Guards: index-bib/bst_joined_pieces_keep_their_spaces,
    `pre_bibtex::tests::value_concat_with_hash`. KNOWN_PERL_ERRORS 1771.
