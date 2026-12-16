## Rows

Filed from the bulk ar5iv resync of 2026-12-16: every open ar5iv issue's paper regenerated on main 03d2208b811 and synced after an
automatic gate (status, Errors, Fatals, strict scan, strict render, word loss: none worse), then the most-improved issues checked 1:1
against their PDFs (agent_reports AR5IVCHK10, AR5IVCHK11, BULKHOLD). Each row below was observed on that main build, except
ITEMTAGLINEHEIGHT (from issue #1209, main 74f8d6c69db).

v0.8.1:

  - FMSHAREDLINE — [frontmatter] `\author{A and B \\ \emph{based on …} \\ C \\ \texttt{a@x, b@y}}` (with `\\~\\` spacers): the
    italic line is printed twice, as an "Affiliation" under each of A and B, where the PDF prints it once; `b@y` sits under B and
    `a@x` on a separate nameless creator (2106.10165 preface/title.tex:5-9, ar5iv issue 297; trigger not reproduced minimally); 2
  - FMCOMMAORG — [frontmatter] `\author[*,1]{Gemini Team, Google\footnote{…}}` (googledeepmind.cls) becomes two creators, "Gemini
    Team" and "Google", with the footnote text as Google's affiliation; the PDF prints one line "Gemini Team, Google¹" (2312.11805,
    ar5iv issue 483, kept open for it); the TEAMAUTH family (TEAMGROUP); 2
  - ALGXRETURNEND — [binding] algpseudocodex in its noEnd style: `\While{c}\State a\EndWhile\Return b` puts the `\Return` on the last
    `\State`'s line, where the PDF starts a new line after the loop; the `\Require` label's width is not kept, so its text overprints
    it (2405.03553 Algorithm 1, ar5iv issue 513); 2
  - EEPICTPIC — [post] eepic's `\path`, `\arc`, `\ellipse`, `\dashline` draw through tpic `\special`s (`pa`, `fp`, `ip`, `da`,
    `dt`, `ar`, `ia`, `sh`, `pn`, `bk`) that we drop with only `Info:ignored:special`, so every eepic drawing is empty — a silent
    loss that replaced the undefined-macro Errors once picins/epic loaded (math/0606318 S3.fig1, S6.Ex3/Ex4; ar5iv issue 182).
    Fix: interpret the tpic specials into the picture's SVG, or bind eepic's drawing commands. Suspected minimal
    `\usepackage{epic,eepic}…\begin{picture}(100,100)\path(0,0)(100,100)\end{picture}` (not yet reproduced); 3
  - MINIPAGECENTERAR5IV — [css] a minipage in a `\centering` figure has its text centred line by line on ar5iv, where LaTeX's
    `\@parboxrestore` justifies it: the `ltx_minipage` inherits `text-align:center` from the `ltx_align_center` paragraph;
    LaTeXML.css resets `.ltx_minipage{text-align:justify}` but ar5iv.css 0.9.6 does not (`.ltx_minipage{max-width:100%;
    display:inline-block}`). Fix: add the reset to ar5iv.css's `.ltx_minipage`, not overriding `.ltx_minipage.ltx_align_center`
    until BLOCKCOLLAPSEALIGN (parked I694 branch) lands (2203.07814 S1.F2, A5.F7; A6.F14 judged by its markup; ar5iv issue 268); 2
  - LISTINGFONTSIZE — [css] a listing whose source sets a small font (`\scriptsize`, 70 %) renders at about 8 px on ar5iv:
    ar5iv.css `.ltx_listing .ltx_listingline{font-size:.7rem}` compounds the 70 % on the inner `ltx_text` spans (2203.07814
    "Example Input/Output"; ar5iv issue 268); 1
  - LIPICSCCS — [frontmatter] lipics-v2021: `\ccsdesc` entries lose their "→" and the "2012 ACM Subject Classification" heading, and
    "Related Version" sits behind one of twelve † notes (1912.06110, ar5iv issue 75; the `\acknowledgements` placement is
    LIPICSACKPOS); 2
  - RESTATELABEL — [binding] thm-restate's `\begin{theorem}[label=…,restate=…]` loses the `label=` key, so every `\ref` to such a
    theorem shows its key ("LABEL:thm:recog"; 69 references in 1912.06110, ar5iv issue 75); a plain `\label{}` resolves. Cause
    unconfirmed: the key is read by latex_constructs `thmtools_use_keys` and labelled by the `thmt_local_label` head hook, so
    suspect the `restate=` path or lipics' `thm-restate` class option. The RESTATEKEY family; 2
  - MINTEDLINENOS — [binding] minted's `linenos` must map to listings' `numbers=left`, not a warned no-op: 2112.05682 (ar5iv issue
    193) refers to "lines 54-55" of a listing that shows no line numbers. The MINTEDKEYSWARN family; its shipped minted frozencache
    holds the highlighting (ISSUE670); 1
  - ITEMTAGLINEHEIGHT — [css] a list item's number (`span.ltx_tag_item`) sits outside the item's paragraph (`p.ltx_p`), so a site
    stylesheet's `.ltx_p{line-height:1.5em}` raises every number above its text's baseline (issue #1209; reproduced with the
    reporter's additional.css; both `div.ltx_page_main{line-height:1.5em}` and `.ltx_item>.ltx_tag{line-height:1.5em}` fix it).
    Fix: make LaTeXML.css's item tag share its first line's line box; 1

## Notes

  - BIBLISTRES (docs/SYNC_STATUS.md): AASTeX 7 sets emulateapj's `\def\@biblabel#1{\relax}` too (TL aastex701.cls:7947), and the label
    is now `(n)` since #1324 (1310.5776 emulateapj, astro-ph/0410239 aastex).
  - OVERPICSCALE (2026-12-16-ar5ivchecks.md): under `[abs]`, `width=\linewidth` fills a 458-unit frame but `\put(385,…)` lands at
    532.7 (×1.38) (2406.16860 S2.F2, ar5iv 560).
  - FOOTMARKDIMEN (2026-12-11-ar5ivaudit.md): still open after the resync — every sidenote of 2004.05631 carries its offset
    ("3.22636pt14 †"; ar5iv issue 333).
  - SCALEBOXTIKZCLIP (2026-12-11-ar5ivaudit.md): also 2402.15332 S2.F1 (ar5iv 461): the box (51.6 px) is shorter than its picture
    (81.5 px), and ar5iv.css's `overflow:hidden` crops the bottom row.
  - STAMPWORKTREE (tooling): a dev build's banner revision lags HEAD in any checkout (latexml_oxide/build.rs:36-45, no VCS
    rerun-if-changed by design); audits that compare builds set `LATEXML_GIT_SHA`.
