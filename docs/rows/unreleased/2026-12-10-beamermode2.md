## Rows

Placement by the row-inflow rule (SYNC_STATUS.md:115, DG 2026-12-09): BEAMERONSLIDESPEC is wrong visible content with
a corpus witness, so v0.8.1; the others are synthetic-only (no corpus witness among the 27 arXiv beamer papers,
`cortex_witnesses.sh beamer_cls.rs`): BEAMERONLYSPACE, which joins two words, to the v0.8.2 list, the rest to LONG_TAIL.
Each was found by this batch's probes and is the same on main.

v0.8.1:

  - BEAMERONSLIDESPEC — [binding] `\onslide<3->` prints its specification as text ("¡3-¿ This imp…" in 1307.1503, 3
    times; `Z(\onslide<2->{OS} Y \onslide<3> W)` reads "Z(¡2-¿OS Y ¡3¿ W)"): the binding defines `\onslide` with no
    parameters (`def_macro_noop`), where beamerbaseoverlay.sty's `\onslide` reads an optional `*`/`+` and the
    `<overlay>`; pdflatex prints no spec. Fix shape: consume them as `\only` does, and drop the material its mode hides
    (BEAMERUNCOVERMODE); 1

v0.8.2:

  - BEAMERONLYSPACE — [binding] `\only<beamer>{OB} X` reads "OBX": the `\only` binding's trailing `OptionalAngled`
    (the `\only{…}<spec>` form) skips the space while looking for a spec; pdflatex 0 `!` "OB X". `\alt` has the same
    tail, and ordinary overlays join too: `\only<2->{Aa} \only<-3>{Bb}` reads "AaBb", pdflatex "Aa Bb" (REV_BEAMERMODE
    P2); 1

LONG_TAIL:

  - BEAMERMODEINFRAME — [binding] inside a frame, beamer's `\mode<spec>` for a mode the presentation does not match
    drops the material up to the next `\mode` (beamerbaseframe.sty:87 lets `\beamer@startcomment` be
    `\beamer@startcommentinframe`, which boxes it); the binding keeps it: `\begin{frame}One \mode<article> Two
    \mode<all> Three\end{frame}` reads "One Two Three", pdflatex 0 `!` "One Three" (repro
    beamer-modes/mode_article_in_frame_is_kept_red.tex; under `[handout]` the same with `\mode<beamer>`). Fix shape:
    the in-frame branch of `\lx@beamer@switchmode` drops the material up to the next `\mode`, which it now keeps; 3
  - BEAMERFRAMESPEC — [binding] `\begin{frame}<spec>` prints its specification as text ("¡beamer¿F2") and keeps a frame
    its mode hides (`<handout:0>` and `<beamer>` under `[handout]`); pdflatex 0 `!` prints neither. The binding's frame
    reads no overlay specification. The corpus uses (1105.6286, 1111.6823, 1307.1503) sit in `\AtBeginSection`, whose
    hook prints nothing here; 3
  - BEAMERUNCOVERMODE — [binding] `\uncover<spec>`, `\visible<spec>` and `\temporal<spec>` read their material
    whatever the spec's mode: under `[handout]`, `\uncover<beamer>{UB}` and `\visible<handout:0>{VH}` print, where
    pdflatex 0 `!` leaves both invisible, and `\temporal<beamer>{TB}{TD}{TA}` prints "TD", pdflatex "TA". Fix shape:
    `beamer_mode_spec_applies` as `\only`/`\alt` use it (OD #1286); 1
  - KEYVALCSKEY — [binding] keyval's `\setkeys{fam}{\macro,…}` looks the key up as the literal `\macro`, where
    keyval.sty:36-39 `\csname\KV@prefix\@tempa\endcsname` expands it to the key it names: under the `handout` option,
    beamerswitch's `\handoutlayout` (beamerswitch.cls:272 `\pgfpagesuselayout{1 by 1}[\beamerswitch@handoutpaper,…]`)
    gives a Warning "unknown KeyVals key '\beamerswitch@handoutpaper'" where pdflatex 0 `!` sets `a4paper`; 1
  - BEAMERSLIDEZERO — [binding] `beamer_mode_spec_applies` (beamer_cls.rs, OD #1286) hides only an overlay written
    exactly `0`; beamer hides any overlay that resolves to slide 0 alone: `\only<0-0>{Vv}` prints "Vv", pdflatex 0 `!`
    prints nothing (REV_BEAMERMODE N1). `<.>` before any `+` and a `<+(-k)>` clamped to 0 are the same mechanism,
    unprobed. Fix shape: resolve the overlay to its slide set before comparing; 1
  - BEAMERMODESTAR — [binding] `\mode*` and the class option `ignorenonframetext` do nothing: text outside frames
    ("Outside one.") prints, where pdflatex prints only the frames (REV_BEAMERMODE P1); Perl has the same TODO
    (beamer.cls.ltxml `\beamer@modeoutsideframe`); 1
  - BEAMERPAPERSIZE — [binding] under `[handout]`, beamerswitch's `\handoutlayout` runs pgfpages, which Warns
    "driver pgfsys-latexml.def does not support papersize"; pdflatex's pgfsys-pdftex.def sets it silently. A Warning
    only, no content (REV_BEAMERMODE N6); 1

## Closes

- BEAMERMODESKIP (and the `[handout]` regression its line skip had: a `\mode<handout>` block is kept again under
  `[handout]`, OD #1286)
