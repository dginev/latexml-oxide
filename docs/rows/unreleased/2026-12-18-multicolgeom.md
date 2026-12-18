## Closes

  - QA14K3 (MULTICOLGEOM part, OD #1329): `{multicols}` sets the column (multicol.sty:286-291; 109.75pt in a
    two-column article), a footnote in it the text width; geometry's and fullpage's page is the two-column flow's
    (`[twocolumn]` + `margin=1in` 229.8775pt); a standard class's `{titlepage}` one column (469pt); guards
    `perfect_kernel_batchmulticolgeom::*`
  - GEOMTWOCOLPIC: a picture in a two-column geometry document reads the column (236.84843pt), a `figure*`'s picture
    its line and the column (guard `perfect_kernel_batchfullpagewidth::fullpage_in_two_columns_keeps_the_column_widths`)
  - GEOMRESTORE: `\restoregeometry` re-issues the page as of `\begin{document}`, `\loadgeometry` the one
    `\savegeometry` saved (geometry.sty:1106-1107, :1141-1157): the two-column flow's column (229.8775pt after a
    `\newgeometry{margin=0.5in}`'s 266.0125pt) and a picture's page in one column (469.75502pt after fullpage over
    geometry); guard `perfect_kernel_batchmulticolgeom::restoregeometry_restores_the_page`

## Rows

v0.8.1:

  - QA14K3 — [kernel] after MULTICOLGEOM: a class's `\maketitle` title page (`\if@titlepage`: book's default,
    `[twocolumn,titlepage]{article}`, report, KOMA) sets its title block and abstract in one column (pdflatex
    469/469/469), ours the column (`\columnwidth` 229.5pt); amsart's `\if@titlepage` does not (amsart.cls:647, :866),
    so the flag alone cannot decide it; 1
  - QA14K3 — [binding] acmart's two-column formats are one column until `\maketitle` (acmart.cls:2464-2486; pdflatex
    sigconf 506.295pt before, the abstract, printed after it at :2331, 241.14749pt); ours the column from the class on.
    Switching at `\maketitle` moved the teaser's `panelline` (`perfect_kernel_batchd4line`) and the panel rows of a
    sigconf float before `\maketitle` (`perfect_kernel_batch79f::each_class_declares_its_page`); RED repro
    class-bindings/acmart_one_column_until_maketitle; 1
  - RAWTITLEWIDTH — [kernel] a raw class's own `\@maketitle` remainder set in the body reads the two-column
    column, not the text width `\twocolumn[\@maketitle]` sets: 2005.05288 (osajnl, geometry) two `\rule{\linewidth}`
    and a copyright `\parbox{\linewidth}` in `adjustwidth{24pt}{24pt}`, pdflatex 476.3pt, MAIN1394 297.0pt, now
    202.1pt; `set_title_block_width` (place.rs:580) covers the frontmatter flush only; decorative content; 1
  - AMSBOOKTWOCOL — [binding] amsbook's `twocolumn` option is a no-op (amsbook_cls.rs), so without a page package its
    page stays one column at 345pt where pdflatex gives two of 175pt of 360pt (amsbook.cls's `\@twocolumntrue`, as
    amsart's); with `[margin=1in]{geometry}` ours is pdflatex's 229.8775pt; 1
  - GEOMRESTORECOLS — [binding] `\restoregeometry` and `\loadgeometry` restore geometry's page but not the saved
    `\if@twocolumn` and `\columnsep` (geometry.sty:107, :114 `\Gm@save`): a one-column document's `\twocolumn` then
    `\restoregeometry` is one column at 469.75502pt in pdflatex, ours two of 229.8775pt; 1
  - MULTICOLFLOATWARN — [binding] a float inside `{multicols}`: pdflatex warns "Floats and marginpars not allowed
    inside `multicols' environment" and drops it, ours keeps it, set at the column's registers, silently; multicol's
    "May not work with the twocolumn option" warning is not emitted either (probe: `\begin{figure}` in a
    `{multicols}{2}` of an article); 1
  - CONDMAT0306456 — [kernel] cond-mat/0306456 (revtex3): figures sized `1.2\linewidth` inside `{multicols}` went
    550px → 267px with the multicol column; not checked against the PDF; 1
  - MULTICOLTEXT — [kernel] paragraphs of text in a `{multicols}` in a float are set one a row at the float's line,
    where multicol flows them over its columns (two short paragraphs side by side in pdflatex), as is one paragraph of
    `\\` lines that multicol balances over the columns (2007.00596 S5.F6: PCA beside SCA in the PDF, stacked here); repro
    captions-floats/multicols_of_one_panel_in_a_float_ends_no_row F2, F4; 1
  - MULTICOLNESTOVER — [kernel] a `{multicols}{2}` whose two panels fit, around a nested `{multicols}{2}` of three
    panels: the inner start marker is skipped (the outer fits) but the inner's `\par`s still break rows: rows
    `[A B] / C / D`, where pdflatex sets `A | B D / C` and base one panel a row (reading order kept). Fix:
    `columns_hold_their_panels` returns false for an outer one holding an inner one that does not fit
    (REV_MULTICOLGEOM_r3 S1, probe q2.tex F2); synthetic; 1
  - MULTICOLLINES — [kernel] several panels a line over the columns: four `0.45\linewidth` panels in
    `{multicols}{2}` are one row in pdflatex (multicol fills by lines), two rows here (base the same); synthetic; 1
  - MULTICOLHEADING — [binding] `{multicols}{n}[heading]` in a float: 2 `Error:malformed` (`ltx:para` in
    `ltx:figure` / `ltx:p`), base = head = Perl (2 errors). Perl's template (multicol.sty.ltxml:22, :27)
    `<ltx:para><ltx:p>#2</ltx:p><ltx:para>` opens a second `ltx:para` instead of closing the first (KNOWN_PERL_ERRORS
    #150 covers only the section heading's double `</ltx:p>`); fix: close the paragraph, extend the KPE; 1
  - MULTICOLRL — [binding] multicol's documented `\RLmulticolcolumns` / `\LRmulticolcolumns` are undefined: 2
    Errors (base, head, Perl), pdflatex clean; 1
