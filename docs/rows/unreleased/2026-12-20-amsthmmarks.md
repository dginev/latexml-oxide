## Rows

LONG_TAIL:

  - AMSTHMDIRECTMARK — [binding] a signature-routed class (OD #1279) whose `{proof}` end code prints `\qedsymbol`
    itself, not through `\qed`, ends in the binding's ∎ (the proof end prints the pushed `\qed`, DG 2026-12-20) where
    pdflatex prints the class's mark: repro `class-bindings/amsthm_inlined/copy_proof_is_the_bindings.tex`
    (proofcopy.cls `\providecommand{\qedsymbol}{QED}`; guard `copy_proof_is_the_bindings` pins ∎). The real classes
    (asl, nyjm, univzil, icmart, ap-jnmp) go through `\qed`. Synthetic; 1

## Closes

  - AMSTHMCOPYQED — a signature-routed class's own `\newcommand`/`\providecommand` of `\qedsymbol`, `\qed`, `\openbox`,
    `\textsquare` defines it while the class is read (`state::SignatureRoutedRead`), unless the mark takes parameters or
    holds a `\par`: 0705.0395 and 2312.05929 end in ⊣, 1410.0062 and math0511496 in □, math0512035 in icmart's drawn
    box (1209.0223 keeps its document's own `\def\qed`, □). Guards `perfect_kernel_batchamsthmmarks::*`,
    `perfect_kernel_batchamsthmmarkup::copy_qedsymbol_is_the_copys`.
