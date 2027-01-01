## Rows

LONG_TAIL:

  - REFUSEDBODYTEST — [expansion] a name a refused body sets (the definition lock, `state::stand_in_for_refused_targets`) still
    answers `\ifx`, `\ifdefined` and `\ifcsname` as defined before the refused command is called, `\@ifundefined` too in the document
    (a `\def`'s store), and a `\let`'s target `\@ifundefined` as undefined after it: nothing records that a command without a
    replay (`\enumerate`, `\section`, `\cite`) was called. Synthetic; repro `macro-state/names_a_refused_body_sets_asked_in_the_body`; 2
  - REFUSEDBODYVALUE — [expansion] the store of such a command prints nothing where TeX prints what the body set
    (`\def\aDef{D}`). Synthetic; the same repro (s1, s2); 2
  - REFUSEDBODYFORMS — [expansion] `\chardef`, `\mathchardef`, `\countdef`, `\newcommand`, `\providecommand`, `\@namedef` and
    `\csname…\endcsname` targets of such a body stay undefined, with an Error where they are used, and so does a `\let`'s whose
    source is defined after the refused definition: a package's `\def\enumerate{\let\kk\later\chardef\ja=65 …\@olde}\def\later{L}`,
    then `\item \kk \ja` (pdflatex "LA"). Synthetic; 1
  - REVTEXEXTRAROW — [binding] under revtex4, revtex4-1, revtex4-2 and emulateapj `\extrarowheight` is defined without array (our
    bindings load it), free in TeX. `\documentclass{revtex4-2}` with `\ifdefined\extrarowheight`. No paper known; 1

## Notes

- 2205.01473 has `\extrarowheight` from array, through `xcolor[table]`; the kernel's register was never needed for it.

## Closes

None. VERBCHAR and TITLECRPRINT name this batch as theirs; its brief did not hold them, and they stay open.
