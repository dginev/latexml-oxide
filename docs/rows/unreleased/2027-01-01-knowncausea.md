## Rows

LONG_TAIL:

  - REFUSEDBODYTEST — [expansion] a name a `\def` in a refused body sets (the definition lock, `state::stand_in_for_refused_targets`)
    answers `\ifx`, `\ifdefined` and `\ifcsname` as defined before the refused command is called, `\@ifundefined` too in the
    document, so a preamble default is lost: `\def\title#1{\gdef\Short{#1}}\ifx\Short\undefined\def\Short{fallback}\fi`, then `\Short`
    (pdflatex "fallback", ours and 0.8.0 nothing). A `\let`'s target answers as undefined, also after the call until it is used:
    nothing records that a command without a replay (`\enumerate`, `\section`, `\cite`) was called. Synthetic; repro
    `macro-state/names_a_refused_body_sets_asked_in_the_body`; 2
  - REFUSEDBODYNOTE — [expansion] the name a refused `\title`, `\author`, `\section` or `\abstract{…}` binds by `\let` for its own
    argument prints itself and its text, with an Error pdflatex has not; imsart.sty:1950's `\title{…\support{…}}` needs its `\title` run
    (the note in the title). 2307.09257, 2204.02726; repro `macro-state/lets_of_a_refused_command`; 2
  - REFUSEDBODYVALUE — [expansion] the store of such a command prints nothing where TeX prints what the body set
    (`\def\aDef{D}`; the same repro, s1, s2). The same where a begin code copies such a store
    (`\def\loc{L}\let\aLoc\loc`, then `\aLoc`: pdflatex "L", ours nothing, without an Error), and for an `\edef`'s target. And a
    `\let`'s target in an environment takes its source's meaning at the first use, not at the `\begin`: `\def\sS{four}` between
    the two gives "four" (pdflatex "three"). A name that refused bodies give two meanings keeps its Error and its text, as in 0.8.0
    (`\let\hint\keep` in one branch, `\let\hint\@gobble` in the other; `\enumerate` and `\itemize` nested). Synthetic; 2
  - REFUSEDBODYFORMS — [expansion] `\chardef`, `\mathchardef`, `\countdef`, `\newcommand`, `\providecommand`, `\@namedef` and
    `\csname…\endcsname` targets of such a body stay undefined, with an Error where they are used: a package's
    `\def\enumerate{\chardef\ja=65 \@olde}`, then `\item \ja` (pdflatex "A"). A switch its `\let` copies is counted in skipped text
    (`\iffalse\ifT …\fi\fi`) only once it has been used. A `\global\let`'s target used after its environment, and a `\let`'s in
    `{abstract}`, `\renewenvironment{itemize}{\let…}`, `\DeclareRobustCommand\enumerate{\let…}`, a renamed environment built on
    `\enumerate…\endenumerate` and a bare `\enumerate…\endenumerate`, keep their Error. Synthetic; 1
  - REVTEXEXTRAROW — [binding] under revtex4, revtex4-1, revtex4-2 and emulateapj `\extrarowheight` is defined without array (our
    bindings load it), free in TeX. `\documentclass{revtex4-2}` with `\ifdefined\extrarowheight`. No paper known; 1

## Notes

- 2205.01473 has `\extrarowheight` from array, through `xcolor[table]`; the kernel's register was never needed for it.

## Closes

None. VERBCHAR and TITLECRPRINT name this batch as theirs; its brief did not hold them, and they stay open.
