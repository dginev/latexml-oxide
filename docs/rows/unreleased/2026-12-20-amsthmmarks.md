## Rows

LONG_TAIL:

  - AMSTHMDIRECTMARK — [binding] a signature-routed class (OD #1279) whose `{proof}` end code prints `\qedsymbol`
    itself, not through `\qed`, ends in the binding's ∎ (the proof end prints the pushed `\qed`, DG 2026-12-20) where
    pdflatex prints the class's mark: repro `class-bindings/amsthm_inlined/copy_proof_is_the_bindings.tex`
    (proofcopy.cls `\providecommand{\qedsymbol}{QED}`; guard `copy_proof_is_the_bindings` pins ∎). The real classes
    (asl, nyjm, univzil, icmart, ap-jnmp) go through `\qed`. Synthetic; 1
  - RULEBOX — [layout] a `\hbox to W{\hfil\vrule\vbox to H{\hrule width w\vfil\hrule}\vrule\hfil}` box (amsthm.sty:422's
    `\openbox`) renders as stray strokes where pdflatex draws □: the running-height `\vrule`s become .4pt dots and the
    `\vbox to` height is lost (`<inline-block>` of two 1px rules). Pre-existing; repro: an `article` with that box in
    text. Any class or document drawing its own box; 1
  - AMSTHMTEXTSQUARE — [binding] a routed class whose amsthm copy lacks `\textsquare` (asl.cls; amsthm.sty:427 has it):
    the document's `\newcommand{\textsquare}{TS}` is refused by the routed binding's `Let!(\textsquare, \qed)` where
    pdflatex prints "TS": `\documentclass{asl}` + that `\newcommand` + `\textsquare`. Synthetic; 1
  - AMSTHMMATHQED — [math] in a routed class (nyjm.cls:1665/1697, icmart.cls:1163/1195, univzil) a math `\qed` goes
    to the binding's `\mathqed` (∎) while the proof end prints the class's mark; admitting the class's `\mathqed`
    (`\quad\hbox{\qedsymbol}`) costs a math parse (a trailing `\quad\hbox{…}` → `fragments`, 1404.5236): needs the math
    parser to read a trailing spaced box mark as punctuation first (math parked). Repro
    `class-bindings/amsthm_inlined/copy_mathqed_is_the_bindings.tex` (pdflatex □ □; ours ∎ □). Likewise a class's text
    mark the document puts at a display's end (asl `\qedsymbol` = `\mbox{$\dashv$}` after `\hspace*`, 2108.03574
    oldchap4.tex:2917): ⊣ as in the PDF, but the formula goes unparsed where main's ∎ parsed (`\documentclass{asl}`
    `\[ a=b.\hspace*{.6cm}\qedsymbol \]`). 1410.0062, 1404.5236, 2108.03574; 2

## Closes

  - AMSTHMCOPYQED — a signature-routed class's own `\newcommand`/`\providecommand` of `\qedsymbol`, `\qed`,
    `\textsquare` defines it while the class is read (`state::SignatureRoutedRead`), unless the mark takes parameters or
    holds a `\par`: 0705.0395 and 2312.05929 end in ⊣, 1410.0062 and math0511496 in □ (1209.0223 keeps its
    document's own `\def\qed`, □). Guards `perfect_kernel_batchamsthmmarks::*`,
    `perfect_kernel_batchamsthmmarkup::copy_qedsymbol_is_the_copys`.
