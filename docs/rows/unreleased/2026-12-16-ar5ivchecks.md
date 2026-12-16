## Rows

Filed from the ar5iv per-issue checks of 2026-12-11/12 (agent_reports AR5IVCHK4-AR5IVCHK8, AR5IVTALLY) and the
MATHKLUDGEHINT/TCBLST A/Bs. Witness ids are the papers the checks rendered against their PDFs.

v0.8.1:

  - AR5IVFOIMG — [ar5iv-css] v0.8.1 companion: panel-image sizing rules (ar5iv.css :2207-2213, :2308-2320, descendant combinators) reach
    images inside a panel's table cells / SVG foreignObject and throw away their width/height (2201.05989 Fig. 1, ar5iv issue 57: 94×79
    insets paint 744×626; 1703.01909). Fix verified: `:not(:is(.ltx_td,.ltx_th,foreignObject) *)`; agent_reports/2026-12-11_rootcause_FOIMGSIZE.md; 1
  - AR5IVTDLANDSCAPE — [ar5iv-css] a landscape \includegraphics in a plain tabular cell renders at natural width (693×390 vs 135×76):
    `width:auto;height:auto;max-width:100%` has no definite width in an auto table; count first; 1
  - CMYKCACHEPIN — [post] a CMYK PDF figure whose pdftocairo redraw failed once (15 s timeout under load) keeps mutool's SVG in the graphics
    cache, so the PNG path is taken until the entry ages out; colours right, output depends on cache history; agent_reports/REV_CMYKSVG; 1
  - CMYKPNGSIZE — [post, perf] #1333 converts CMYK JPEGs to PNG; 1611.08097's bundle grows 4.45 → 6.97 MB. Consider re-encoding to RGB JPEG
    at the source quality to keep page weight. ar5iv issue 361; 1
  - CREFDIEUDONNE — [binding] `\cref{a,b,c,d}` to dieudonne.sty paragraph nodes reads "Sections 1, 1, 1 and 1" where pdflatex has
    "(1∗5) through (1∗8)" (2202.07329 p.3); also "U₁where", "constructor(−,−)" missing spaces in its `record … where` display; 1
  - FIGROWWRAP293 — [layout] subfigure rows wrap 3+1 / 4+1 where the PDF keeps one row (2211.09760 S4.F3, A7.F43-46). ar5iv issue 293; 2
  - GINWIDTH — [binding] two width routes graphicx and tabularx give an image that ours ignores, so the images keep their natural
    size and the table runs 1365 px wide where the PDF fits the column (2108.07232, ar5iv issue 259):
    `\setkeys{Gin}{width=\hsize}` sets the default width of every later `\includegraphics` (graphicx_sty.rs:47 stores the Gin keys
    but nothing reads them), and inside a tabularx `X` cell `\hsize` is the column's width, not `\textwidth` (tabularx_sty.rs:30;
    Perl tabularx.sty.ltxml:33; tabularx.sty:90-129). Land the two together (either alone does not move the witness). Trigger:
    `\setkeys{Gin}{width=3cm}\includegraphics{img}` (pdflatex 85.35826pt wide; ours natural) and
    `\begin{tabularx}{\textwidth}{lXXXX}a&\includegraphics[width=\hsize]{img}&…\end{tabularx}`; 3
  - IMGSQUAREAUTO — [css, DG] `ltx_img_square` images render at intrinsic size (744×626) despite `width=94 height=79`; ar5iv.css
    `.ltx_img_square{…width:auto}` plus a rule dropping the height (not isolated) (2201.05989 S0.F1 zoomed panels cover columns 3-6). ar5iv
    issue 57; needs an ar5iv-css PR (DG reviews CSS); 1
  - INLINEMATHBREAK — [post] a long inline formula is one `<math>` that the browser never breaks (MathML Core has no line breaking),
    so it runs 1416 px past the column where TeX breaks it after a relation or binary operator (1808.02010 S4.I7.i1.p1.1, ar5iv
    issue 87; the same paper's mathpar displays are fixed by MPRBREAKS). Options: split at top-level relations/operators into
    several `<math>` with the TeX penalties (`\relpenalty`, `\binoppenalty`), or CSS wrapping of the inline-block; a design
    question for DG before any code (Merges INLINEMATHWIDE: S4.I7.i1.p1.1, right edge 1,416 px; the page scrolls 136 px; unchanged by MPRLAYOUT, checked 2026-12-12.); 5
  - INLINETIKZSCALE — [binding/post] inline TikZ/tikz-cd pictures in math render at ~70 % of text size and two hang below the line
    (2210.05420 Thmdefinition10.p1.m6, Thmdefinition13.p1.m4; 2202.07329 (1∗2)); 1
  - LINTTARGET — [tooling] `tools/lint.sh` run with `CARGO_TARGET_DIR` set still leaves a 4.8 GB `target/` in the
    worktree (seen 3× on 2026-12-11: CLASSCITESTYLE, MPRBREAKS, LEQNOCELL); some sub-step builds without the variable.
    Find the step and pass the target dir through; 1
  - LLNCSCENTPREM — [binding] 2210.05420 S4.SS3.p4.2 centres premises the PDF stacks flush left; 1
  - LLNCSVEC — [binding] under llncs + amsmath `\vec{S}` renders bold S with no arrow (2210.05420 S4.SS3.p4.m1, ar5iv issue 370); PDF S⃗;
    llncs custvec `\vec` should yield to amsmath's later definition; trigger `\documentclass{llncs}\usepackage{amsmath}$\vec{S}$`; 1
  - LSTBREAKINDENT — [post/CSS] a listings `breaklines=true` continuation line has no hanging indent (`breakindent`, default 20pt,
    lstmisc.sty); ar5iv-css #86 wraps the line flush left; 2203.13474 Fig. 3; 1
  - LSTCOMMENTFONT — [binding] a listing's comments render in a proportional font where the PDF keeps the listing's monospace
    (2203.13474 Fig. 3 `commentstyle`); check basicstyle inheritance into commentstyle; 1
  - LSTLINEBGRD — [binding] lstlinebgrd's per-line background (`linebackgroundcolor`) is dropped: 2203.13474 Fig. 3 (ar5iv issue 130)
    has a green `num = "100"` line and a red `num = 100` line in the PDF, none in ours; 1
  - MAKEBOXNOWRAP — [css] DG decision (queue item 23): `\makebox[\textwidth]{…}` rows wrap in the browser; TeX never breaks an hbox
    (2211.09760 Figs. 3, 43-46); CSS nowrap verified; risk horizontal scroll; 2
  - MAKEBOXROTLABEL — [post] overpic's rotated label ("m items", `\rotatebox`) renders horizontal (1611.08097 S9.F4). ar5iv issue 361; 1
  - MATHPARSENONDET — [math parser, stability] 2511.22419 converts with 155 or 156 unparsed formulas on the SAME binary
    (two consecutive runs, 2026-12-12; one formula in a 166.7pt box flips `ltx_math_unparsed`/`ltx_Math`), with no deadline or
    budget message: a nondeterministic math parse. Find the source (iteration order of a hashed structure, a time budget);
    seen in the TCBLST A/B as a spurious "changed" paper; 2
  - MUTOOLDECODE — [post] mutool passes gray/RGB DCT images into the SVG unchanged and ignores a non-identity /Decode → inverted (gray
    /Decode [1 0], RGB [1 0 1 0 1 0]); pdftocairo right; reach unmeasured (pdfTeX never writes it); probes scratch_revCMYK/p2; 1
  - NATEMPTYYEAR — [binding] a natbib author-year citation of an entry with an empty year prints the separator with
    nothing after it: `\bibitem[Foundation()]{x}` + `\citep{x}` under `[square,authoryear]` gives "[Foundation, ]" where
    pdflatex prints "[Foundation]" (2211.09760, ar5iv issue 293; strict_scan EMPTYCITE). natbib.sty's \NAT@citex tests
    the year before the separator; find where our binding drops that test; 1
  - OVERPICNEGPUT — [binding, layout] an overpic `\put` at negative y followed by `\vspace` reserves no space below the picture, so the
    labels overprint the caption (1611.08097 S5.F2 Domain/Basis/Signal rows, S7.F3 "heat kernel"). Minimal:
    `\begin{overpic}[width=\linewidth]{x}\put(0,-9){Basis}\end{overpic}\vspace{10mm}\caption{c}`. ar5iv issue 361. (Merges PUTBELOWSPACE.); 2
  - OVERPICSCALE — [binding] `overpic[scale=s]`: the <object> is natural bp×s as px while the picture frame is in px → labels off
    (2001.10058 S5.F6, ar5iv issue 307); `width=` agrees; 1
  - PICLABELFONT — [ar5iv-css + post, DG queue 24] ar5iv.css `svg text, svg .ltx_foreignobject_content{font-size:var(--svg-text-size)}`
    beats the SVG font-size attribute (`\small` → 90 % dropped) and ignores the class size; 1
  - PICLABELSIZE — [post, svg] LaTeX `picture` SVGs (svg.rs) draw at 1 pt = 1 px while their `svg:text` labels carry no font-size and
    take the page font (~13.9 px in ar5iv), so labels are ~1.6-1.7× too large against the drawing and run past panel edges: 2003.04321
    S2.F4 ("20 Mpc" 46 px on a 151 px panel), S5.F20; 2201.05989 S2.F3/S5.F8 (step labels overprint); 2211.09760 S0.F1 (tikz matrix lines
    7.7 px apart for 8 pt text). The picture-mode sibling of SVGPXEM (pgf/xy em sizing): size the picture SVG in em of its font, or give
    labels the picture's own font size. ar5iv issues 28, 57, 293; 2
  - PICMAKEBOXFO — [post, svg] `\put(x,y){\makebox[0pt]{<math or coloured text>}}` becomes a foreignObject span with `ltx_align_center`
    and `--ltx-box-width:0.0pt`; centring cannot centre content wider than its box, so the label starts at the point (2003.04321 S4.F9
    "L = 16" shows only "L", the rest white on white; Figs. 21/22). #1335's anchoring covers only svg:text runs. Minimal:
    `\begin{picture}(100,40)\put(50,10){\makebox[0pt]{$L=16$}}\end{picture}`. ar5iv issue 28. (Merges PICMAKEBOXMATH: the plain-text case is fixed by PICLABELS; needs the natural width or a CSS centring rule in the 0-wide foreignObject, browser-tested.); 2
  - PICSVGDPI — [post, RUST-ONLY] the engine writes picture coordinates at 100 dpi (numeric_ops.rs:146-150, = Perl), latexml_post/src/svg.rs:23
    sizes the canvas and foreignObjects at 96 (to_px :616; Perl Post/SVG.pm:71-73 uses Image::DPI 100): a 200pt `\line` overruns its 200pt
    canvas by 4.2 % and overpic labels shift outward. Fix with the nested-graphic sizing (convert_foreign sizes a picture-nested
    ltx:graphics from the enclosing g's innerwidth/innerheight); golden churn on every picture. agent_reports/2026-12-11_rootcause_OVERPICLABELS.md A; 2
  - SCALEBOXFO — [post] `\scalebox{.7}` around a TikZ node in a subscript scales the circle but not the foreignObject letter (2001.07488
    circled L/R in subscripts, ar5iv issue 30); 1

  - AR5IVBRPERSON — [ar5iv-css] `span.ltx_personname>.ltx_break+.ltx_break{display:none}` hides every `<br>` after the first
    in an author block (`+` skips the text nodes between them), so a multi-line author/affiliation block runs together
    (1907.09358 JAIR title block, ar5iv issue 7); secondary: the jair binding puts all authors and the address in one
    `ltx_personname`. Needs an ar5iv-css PR (DG reviews CSS); 1
  - FOOTREFSUP — [kernel, RUST-ONLY] `\footref{f}` prints its number on the baseline as a plain link; pdflatex and Perl set it
    as a superscript mark (latex.ltx:17702 `\footref` → `\@footnotemark`; Perl gives `B<sup><ref labelref="LABEL:f"/></sup>`).
    Trigger: `\documentclass{article}\begin{document}A\footnote{x\label{f}} B\footref{f}\end{document}` (pdflatex "A¹ B¹").
    1907.09358 S4.SS1.SSS2.Px1.p1 (12 marks), ar5iv issue 7 (AR5IVCHK9); 1
  - HDOTSFORROW — [post/css] a matrix row holding only `\hdotsfor` collapses to the dots' height (ar5iv.css `mtd{padding:.1rem}`,
    no `rowspacing`/strut on the `<mtable>`), so the dots overlap the row above (math/9902004 Theorem 21, S3.Ex5.m1; ar5iv issue
    400; the PDF draws one dotted row). Trigger guess `$$\begin{pmatrix}a&b\\c&d\\\hdotsfor2\\e&f\end{pmatrix}$$`; 1
  - REVTEXARTICLE — [binding, PERL-ORIGIN] the revtex4-1 binding loads `article` (Perl revtex4-1.cls.ltxml:56, revtex4_1_cls.rs:131;
    the real class has no `\LoadClass`), so `\@ifclassloaded{article}` is true under revtex/AIAA and a paper that picks its
    title block by class takes the article branch (1601.00042: mixed-case title upper-cased, affiliations lost; ar5iv issue
    221). Trigger: `\documentclass{revtex4-1}\makeatletter\begin{document}\@ifclassloaded{article}{A}{N}\end{document}`
    (Perl A, pdflatex N). Load article's machinery without stamping `\ver@article.cls`; MED risk (revtex papers that probe); 2
  - UNDERLINECSS — [ar5iv-css] `ltx_underline` has no rule in the pinned ar5iv.css 0.9.6, so `\underline{…}` in text shows
    nothing where a caption says "underlined" (2405.04517 S4.T1). One rule in ar5iv-css (DG reviews CSS); 1

v0.8.2:

  - ALIGNLINEGLUE — [kernel] v0.8.2: alignment rows stack by height+depth+padding (normalize.rs:986-1010, Perl Alignment.pm:603-614); TeX
    adds §679 interline glue (tex.web:13315-13325). Multi-line TikZ `align=left` nodes overprint (2211.09760 Fig. 1, ar5iv issue 293:
    node 41.57pt in pdflatex, ours 30.66pt). Fix + scope per agent_reports/2026-12-11_rootcause_TIKZNOTEROWS.md A2; 5
  - MPRROWSKIP — [binding] v0.8.2: inside `\inferrule`, `\\[2pt]` (no space) — mathpartir prints "[2pt]", our stub
    skips it as a row-spacing argument (base too); known red repro `mathpartir_row_break_spacing_red`. Fix: drop the
    skip (option a), with an A/B over `\\[` users. Same class as the B3 bracket loss fixed in MPRBREAKS r2; 2

Parked (math, DG 2026-12-02):

  - UBRACEROW — [math] an `align*` row whose `\underbrace{…}_{\begin{subarray}{c}=x\\ \text{(by Lemma)}\end{subarray}}` does not
    parse lays its underbrace labels out beside the row, and the row runs past the column (2309.05340 S5.EGx9 Ex40, ar5iv issue
    399). Trigger: `\begin{align*}t&=\sum\limits_{v=i+1}^{n}\ \ \sum\limits_{w=i}^{v-1}\underbrace{\left(i+1\Longrightarrow v\right)
    \left(i\Longrightarrow w\right)}_{\begin{subarray}{c}=x\\ \text{(by Lemma)}\end{subarray}}+…\end{align*}`; settled: not a
    font-size issue, a plain `\underbrace{…}_{subarray}` parses; 2
