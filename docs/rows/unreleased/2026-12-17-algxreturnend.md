## Closes

  - ALGXRETURNEND, its first half (algpseudocodex/algpseudocode noEnd: `\While{c}\State a\EndWhile\Return b` put the
    `\Return` on the last `\State`'s line; 2405.03553 Algorithm 1, ar5iv issue 513). The `\Require` overprint half is
    the row ALGXREQUIREWIDTH below.
  - ALGXENDCOMMENT, filed by this pull request's first round and fixed in it: algpseudocodex's right `\Comment` after a
    hidden `\End…` continues the line above (`resume_line_before_empty_hidden_end`; repro
    `listings-algorithms/algpseudocodex_comment_after_hidden_end_stays_on_its_line`).

## Rows

v0.8.1:

  - ALGXREQUIREWIDTH — [css] an algorithmicx line's label wider than a number (`\Require`, `\Ensure`, a user `\Input`
    as `\item[…]`) overprints its code on ar5iv: ar5iv.css 0.9.6 `.ltx_listing .ltx_tag_listingline{width:1.3rem}`
    (ar5iv-css `css/ar5iv.css:3028`) clips the unbreakable bold "Require:", where latex.ltx:16034 (`\@item`) widens the
    label box; our XML and LaTeXML.css are right. Fix: `min-width:1.3rem` (checked in headless Chrome), an ar5iv-css
    release and a `tools/ar5iv-css.pin` bump, with DG (2405.03553 Algorithm 1, ar5iv issue 513); 2
  - ALGXUNTAGGEDCOL — [css] an unnumbered algorithmicx line (a `\Statex` line, the text after a hidden `\End…`) has no
    `ltx_tag_listingline`, so under ar5iv.css 0.9.6 (`.ltx_tag_listingline` inline-block `width:1.3rem`, `.3rem`
    margin and padding) its code starts about 1.9rem left of the numbered lines' code, where the PDF aligns it under
    them (`\While{c}\State a\EndWhile\Return b` with algpseudocode `[noend]`: "return b" under "while"). Fix in the
    stylesheet (a left padding for an untagged line in a numbered listing), with ALGXREQUIREWIDTH
    and ar5iv-css PR 88 (the width); 2405.03553 Algorithms 1 and 2; 1
  - ALGXLABELZERO — [binding] a `\label` on an algorithmicx line before any numbered one keeps its line, where
    pdflatex's `\ref` prints "0" (`\@currentlabel` is `\theALG@line` at 0, algorithmicx.sty:77): on a `\Statex` line
    (`\begin{algorithmic}[1]\Statex b\label{s}\State z\end{algorithmic}\ref{s}`) `\ref` prints the line's id
    "algx1.l0"; on a `\Require x\label{r}` line (tagged, no `refnum`) it prints the tag, "Require:"; no witness; 1
  - ALGXCOMMENTTAIL — [binding] text after algpseudocodex's right `\Comment` on the same line renders before the
    comment: the comment is `float:right` and the text stays in the flow ("a x … ▷ more"), where pdflatex sets "▷
    morex" flush right, the text after the comment (overfull; `\EndFor\EndWhile\color{red}\Comment{more} x` in repro
    `listings-algorithms/algpseudocodex_comment_after_hidden_end_stays_on_its_line`); the general float model of the
    comment, pre-existing; no witness; 1
  - ALGXRESTOREMARK — [binding] a listing that opens on a hidden end (after `\algrestore`) followed by a mark only
    (`\algrestore{s}\EndWhile\hypertarget{t}{}\State z`) keeps an untagged line for the anchor, a blank line in HTML
    where the PDF sets none: no line above in that listing to join (`fold_into_previous_line`); MAIN1359 raised
    "Error:malformed:ltx:anchor isn't allowed in ltx:listing" there; carrying the marks to the next line would close
    it; no witness; 1
  - ALGXZEROHEIGHTDRAW — [binding] a drawing shorter than a text line after a hidden end (zero height, or thin ink such
    as `\hypertarget{t}{\rule{2cm}{1pt}}`, which moves the next line by about 1pt in the PDF)
    (`\EndWhile\begin{picture}(100,0)\put(0,0){\line(1,0){100}}\end{picture}\State z`) keeps an untagged line of
    its own, a blank `min-height:1em` line in HTML (LaTeXML.css:478), where pdflatex takes no space and draws the rule
    at the hidden line's baseline; `weigh` tests the height only of a picture that
    draws nothing (`draws_nothing`, `has_height`); MAIN1359 set it beside the line above; no witness; 1
  - ALGXSOULEMPTY — [binding] an empty soul `\hl{}` / `\ul{}` after a hidden end (`framed="underline"`) counts as ink,
    so it keeps a blank untagged line, where pdflatex takes no space; `weigh` should count `framed` as ink only for the
    values that draw a box (`rectangle`, the edge/circle values) and weigh `underline`/`overline` by their content
    (`\uline{}`, `\st{}`, `\so{}` the same check); no witness; 1
  - ALGXMARGINPAR — [binding] a `\marginpar` after a hidden end (`ltx:note role="margin"`) gets an untagged line with
    its † mark, where pdflatex sets the note in the margin on the line above's baseline and takes no space; weigh it as
    a mark (a footnote mark stays ink: it prints on its own line in the PDF); no witness; 1
