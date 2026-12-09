## Rows

v0.8.1:

  - PATCHMAKECAPTIONFMT — a patched `\@makecaption` (IEEEtran's `\\` → `.~`) does not reach `\caption`, which sets the
    class format through `\lx@makecaption`: pdflatex "TABLE I. T CAPTION" on one line, ours "TABLE I", a break, "T
    caption" (repro `class-bindings/ieeetran_patchcmd_makecaption_finds_the_class_text`); 2
  - IEEECAPTIONSOFF — IEEEtran's `captionsoff` option leaves `\ifCLASSOPTIONcaptionsoff` false (its `DeclareOption` is
    empty), so the class's captionsoff `\@makecaption` (IEEEtran.cls:2800-2807) is not installed and captions are kept
    (a patch of `\\` succeeds where pdflatex's fails); 1 — LONG_TAIL
  - HFILEMPTYTEXT — `\setbox0\hbox{\footnotesize A}\hbox to\hsize{\footnotesize\box0\hfil}` leaves an empty
    `<text/>` after the box's text (base the same; xtab's caption under IEEEtran shows it); 1 — LONG_TAIL
  - IEEECOLORCOPYMAKECAPTION — a paper's own ieeecolor.cls (or IEEEtran.cls) copy keeps the binding's `\@makecaption`
    (the stand-in copy defines it for its own code only), so a patch searches IEEEtran's body, not ieeecolor.cls:2217's
    (`\fontencoding{T1}`, `\color{black}`, `\stupiddouble`); 2107.00296's `{\hbox}` patch is found in both
    (OD #1261); 1 — LONG_TAIL
  - CAPTIONDIRECTTYPE — with caption loaded, xtab's captions outside a float take caption's general separator:
    caption's xtab support types the caption `table` (caption.sty:1391-1411 `\caption@settype`), so
    `\captionsetup[table]{labelsep=period}` + `\topcaption{X}` is "TABLE I. X" in pdflatex, "TABLE I: X" ours; 1 —
    LONG_TAIL
  - CAPTIONDIRECTFONT — a direct `\@makecaption` call under caption (xtab's, a document's own) takes
    caption's label and separator but not its fonts: `\captionsetup{labelfont=bf}` sets pdflatex's "TABLE I:" bold,
    ours upright (caption3.sty:1686 `\caption@applyfont`); 1 — LONG_TAIL
  - CAPTIONCAPTCONTERR — `\usepackage{caption}` with captcont: caption.sty:62-66's `\caption@setincompatible` errs
    ("The captcont package is incompatible…"), pdflatex 1 `!`; ours 0 E (base the same); 1 — LONG_TAIL
  - CAPTIONCLASSDEFAULTSEP — caption's default separator is the class's (caption3.sty:1125-1171: KOMA `\captionformat`,
    memoir `\@contdelim`, beamer); ours is always ": ", so a KOMA/memoir paper with a custom delimiter gets ":" on
    `\caption`, `\captionof` and (since PATCHMAKECAPTION) a direct `\@makecaption`: pdflatex "Table 1 – X"; RED repro
    `captions-floats/caption_direct_makecaption_takes_the_class_default_separator_red`; 1 — LONG_TAIL
  - CAPTIONDIRECTEMPTY — a direct `\@makecaption` under caption keeps the separator with an empty label or text
    (caption3.sty:1673-1683 drops it): ": Unlabelled", "Table 1: " (base the same); RED repro
    `captions-floats/caption_direct_makecaption_empty_label_or_text_drops_the_separator_red`; 1 — LONG_TAIL

## Closes

- PATCHMAKECAPTION: `ieeetran_cls.rs` carries IEEEtran.cls's `\@makecaption` by mode (OD #1261, KPE #1415); guard
  `guard_rows::class_bindings` (repros `class-bindings/ieeetran_patchcmd_makecaption_finds_the_class_text`,
  `ieeetran_compsoc_conference_makecaption_has_no_break`, `ieeetran_xtab_caption_is_the_class_makecaption`,
  `ieeetran_technote_clears_conference`, `ieeetran_caption_direct_makecaption_takes_captions_separator`,
  `ieeetran_caption_direct_makecaption_in_a_float_takes_the_types_separator`,
  `ieeetran_patchcmd_makecaption_after_caption_fails`).
