## Rows

v0.8.2:

  - AUXPROTSTYLE — a class whose `\bibliographystyle` writes `\bibstyle{…}` with `\protected@write`: the style is not read, one
    Warning. sect13.rs `\protected@write` writes a text that holds `\newlabel` only; let it write one that holds `\bibstyle` too.
    No paper seen. Repro index-bib/style_written_by_protected_write_red; 1
  - NATPUNCTLATE — natbib's `\bibstyle@<style>` punctuation reaches the citations after `\bibliographystyle` only: with the
    style beside the list, `\citet` prints "Zed (2001)" for plainnat's "Zed [2001]" (the `.aux` is read at
    `\begin{document}`, natbib.sty:232, :292-302). The kernel's command and a class's own alike, 0.8.0 alike. A
    class's own command that writes in braces in the body loses it altogether: `\bibpunct` is `\gdef` in natbib.sty:292-302, local
    in natbib_sty.rs:1326; 2

## Closes

  - BIBCONCATSPACE — the pieces of a `#` value keep their spaces. Guards: index-bib/bst_joined_pieces_keep_their_spaces,
    `pre_bibtex::tests::value_concat_with_hash`. KNOWN_PERL_ERRORS 1771.
