## Rows

v0.8.2:

  - ABSGDEFSTORE — [frontmatter] a class `{abstract}` begin code's `\gdef` that the document prints comes out empty:
    `\renewenvironment{abstract}{\gdef\absname{Summary}\small\trivlist\item[…]}{\endtrivlist}` + "called \absname."
    prints "called ." where pdflatex (0 `!`) prints "called Summary." (review RC2T3 part C P1, p2/absnop.tex): the
    replay's store rule (OD #482, `defined_stores` put back empty) takes a class macro for a frontmatter store. Silent
    content loss; TL sapthesis, yathesis, hepthesis, unifith, shtthesis, stb-thesis, usthesis, pittetd gdef in their
    abstract code (review). Same on base; 2

LONG_TAIL:

  - ABSOPTREPLAY — [frontmatter] a class `{abstract}` whose begin code takes an optional parameter is not replayed
    (OD #482: no parameters), so its effects are missing: `[1][Summary]{\gdef\absname{#1}…}` leaves `\absname`
    undefined, 1 Error where pdflatex prints "Summary" (repro
    `sectioning-frontmatter/abstract_class_begin_code_with_optional_parameter_stays_out.tex`, its `errors 1` row
    pins it). Fix shape: hand the call's `[opt]` (or the default) to the replay, as the proof's does (OD #596), with
    ABSGDEFSTORE; 2
  - REPLAYENDENV — [binding] a class proof whose begin code opens an environment its end code closes
    (`{\begin{center}…}{…\end{center}\gdef\pstate{closed}}`) has its end code undone (Info, 3 errors held): the
    reopened `\begingroup` has no `\@currenvir`, so `\end{center}` errs; pdflatex "After: closed", ours "open".
    Synthetic; 1
  - REPLAYENDTAIL — [binding] a class proof's end code ending in a parameterless macro (amsthm's own `\@endpefalse`, a
    `\newif` switch) is taken to read ahead and never replayed, with no Info: `{…\gdef\pstate{open}…}{\endtrivlist
    \gdef\pstate{closed}\@endpefalse}` prints "After: open" where pdflatex prints "closed" (review AMSTHMR2 S1,
    p/endpe.tex, p/vc.tex; `tail_reads_ahead`'s Expandable arm, sect05.rs). Fix shape: look through a parameterless
    tail's expansion (bounded), else an Info. 0 TL classes; synthetic content loss; 1

## Closes

  - AMSTHMCOPYQED's rc2 error (no row of its own: a class copy's `{proof}` refused by the lock never ran its begin
    code, so asl.cls's `\oldqedsymbol` was undefined; guard
    `perfect_kernel_batchamsthmcopyqed::proof_copy_code_runs_for_its_effects`). Row AMSTHMCOPYQED (the class's own
    end marks ⊣/QED/□) stays open.
