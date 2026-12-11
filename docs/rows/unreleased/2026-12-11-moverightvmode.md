## Closes

  - MOVERIGHTVMODE (new): `\moveleft`/`\moveright` in a vertical box are vertical-mode commands (sizer `width(p)+s`, no
    paragraph, a line each in a vertical box's list), and in a box or math TeX's "You can't use" Error (OD #1291,
    KPE #1439; guards `perfect_kernel_batchmoverightvmode`). The "Dimension too large" Errors in 13 papers go to 0
    (1007.4105, 1307.8289, math0210463, …).
  - XYWIDECOL (note, not closed): at least 13 of its 72 papers were this (math0210463, 1007.4105, 1103.1456, 1103.3437,
    1108.1172, 1211.3349, 1302.0319, 1307.8289, 1404.1036, 1501.05250, 1703.10321, 1802.09253, 1805.04065: 0 Errors
    now).
  - LONG_TAIL MOVELEFTEVERYPAR (narrowed, not closed): in a vertical box the moved box fires no `\everypar`
    (`\vbox{\everypar{\textbf{E}}\moveleft 1pt\hbox{a}}` → "a", as pdflatex prints). In the main vertical list the
    command keeps Perl's paragraph and our `\everypar` (OD #148): `{\everypar{\textbf{E}}\moveleft 1pt\hbox{a}\par}`
    still gives a bold E, and pdflatex prints "a". The row's text should say "main vertical list".

## Rows

Residuals found by MOVERIGHTVMODE's probes and review. Each is the same on main (main cbb4cba440f) unless the row says
otherwise.

v0.8.2:

  - HEADINGMODE — [kernel] after a sectioning heading our mode is horizontal where pdflatex's and Perl's is vertical:
    `\section{S}\ifvmode V\else H\fi` → pdflatex and Perl "V", ours "H". The same holds after `\section*`,
    `\paragraph` and `\label`. Rust-only. It lasts only until the next `\par`: `\section{T}\par\ifvmode…` and a blank
    line after the heading give "V" as pdflatex (`\noindent` after the heading gives "H" in both). The common
    `\section{S}\vspace{-2mm}Text` shape converts as main cbb4cba440f, the same text as pdflatex. A macro that tests the mode
    right after a heading (`\ifvmode`, `\ifhmode`) takes the wrong branch; `\moveright` keeps Perl's markup there only
    because of the paragraph branch of OD #1291. No witness; reach unmeasured (the census cannot tell a heading
    followed by a mode-testing macro inside package macros). First probe: the MODE our sectioning constructor leaves
    behind; 1

LONG_TAIL:

  - XYSTARMEASURE — [binding] `\[\xymatrix{*+{A}&*+{B}}\]` gives 4 "Missing number (Dimension)" Warnings: `\Wcol@N` is
    undefined in `\Wcol@in` (xymatrix.tex:216). pdflatex gives 0. The 3×3 of 1007.4105 gives 32, and the columns of
    `*`-object diagrams are set 0 wide (1007.4105 head pitch 41.5pt vs PDF 73.1pt); 2
  - VCENTERSPLIT — [kernel] `\usepackage[vcentermath]{youngtab}` … `\setbox0\hbox{$\yng(3,2)$}\the\ht0,\the\dp0`:
    pdflatex 13.73332pt,8.73332pt, ours 22.46664pt,0.0pt. The `\vcenter` is not split about the math axis inside an
    `\hbox`, and the xy row pitch follows (46.97 vs 52.47pt); 2
  - VCENTERBINSPACE — [math] `$\vcenter{\hbox{x}}\otimes\vcenter{\hbox{x}}$` measures 18.33pt, pdflatex 22.78pt: there
    is no medium space around a binary operator between two `\vcenter` atoms; 1
  - RAISEVMODE — [kernel] `Para.\n\n\raise 2pt\hbox{up} after.`: pdflatex errs "You can't use `\raise' in vertical
    mode" (tex.web §1048 `vmode+vmove`); ours and Perl start a paragraph, 0 Errors. The same primitive shape as OD
    #1291, but it needs the same mode care: Error only where our mode is TeX's. Shared with Perl; 1
  - FOOTNOTEMODE — [kernel] `Text\footnote{\moveright 5pt\hbox{fn}}`: pdflatex gives 1 Error (footnote text is
    horizontal after `\@makefntext`'s mark), ours gives 0 (our footnote body is a vertical box), shared with Perl.
    Since MOVERIGHTVMODE the word after the box fuses with it too: `\footnote{\moveright 5pt\hbox{FN} more}` gives
    `FN</text>more`, main cbb4cba440f `FN</text> more`, pdflatex "5ptFN more" (one line, after its Error); the same in a
    minipage's footnote (VMOVENOLINE's mechanism); 1
  - INSERTMODE — [kernel] outside the title page, `\insert\footins{…}` reads its body as a group of the current
    paragraph. TeX reads it in internal vertical mode (tex.web §1099), so `\insert\footins{\moveright 5pt\hbox{IN}}`
    sets "IN" in the paragraph where TeX puts a box in the footnote insert. Guard
    `moveright_in_insert_is_set_in_place` pins the no-Error markup; 1
  - AFTERDISPLAYMODE — [kernel] after display math the paragraph resumes in TeX (`Text\[x\]\ifvmode V\else H\fi` →
    pdflatex "H"); ours and Perl say "V". So `Text\[x\]\moveright 5pt\hbox{AD}` gives pdflatex 1 Error and ours 0.
    Shared with Perl. Inside a vertical box the line splits too, since MOVERIGHTVMODE:
    `\vbox{\hsize=5cm Text\[x\]\moveright 5pt\hbox{AD} more}` gives pdflatex 1 Error and "5ptAD more" on one line, ours
    0 Errors and two `ltx:p` ("AD", then "more"; main cbb4cba440f one `ltx:p`, "AD</text> more"); 1
  - VMODEBOXFOLLOW — [kernel] `\hbox{ab} more text here.` in vertical mode: TeX sets the box as a line, then starts a
    new paragraph at "more". Ours (and Perl) put the text in the box's `ltx:p` with no space: "abmore text here." The
    words run together (review probe v01). The main-list `\moveright` keeps Perl's space only because it opens the
    paragraph; 2
  - VMOVENOLINE — [kernel] in a `\marginpar`, `\vadjust`, `\noalign` or footnote body our mode is a vertical box's, so
    OD #1291's vertical branch runs, but no `_CaptureBlock_` opens the line element: the word after the moved box
    joins it. `Text\marginpar{\moveright 5pt\hbox{MG} more} after.` gives `MG</text>more`, main cbb4cba440f `MG</text> more`;
    pdflatex sets "MG" and "more" on two lines (`\vadjust`: `VA</text>more`, `\noalign`: `NA</text>more`, 0 Errors
    everywhere). New with MOVERIGHTVMODE. Repro
    `tools/perfect_kernel/repros/boxes-groups/moveright_in_a_vertical_body_ends_its_line_red.tex`. Fix: end the line
    after a moved box set in vertical mode where no `_CaptureBlock_` exists (the next text a new `ltx:p`), or fall back
    to the paragraph path in those bodies. The space before the word is skipped at digestion, in vertical mode, before
    the document node exists, so the choice cannot wait for the node; 2
  - CAPTIONERRTWICE — [kernel] an Error inside `\caption` is reported twice:
    `\begin{figure}\caption{A \mbox{\moveright 5pt\hbox{CA}}}\end{figure}` gives ours 2 Errors and pdflatex 1 (latex.ltx
    `\@makecaption` reuses its `\sbox` when the caption fits). The caption text is digested twice. New with this batch's
    Error; the double digestion is pre-existing; 1
