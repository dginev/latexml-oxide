## Rows

The two `\end{center}` clusters of REGTAIL that REGTAILST leaves (root causes in its RC report); each is the same on
main fb25df859f2.

v0.8.1:

  - SPECFLOOR — [frontmatter] a speculative `\@maketitle` run (sect05.rs ~:5741-5880) pops a stack frame below its own
    start, its rollback fails (state.rs ~:7065-7080, "could not be undone (its groups changed)") and its held errors are
    committed: memoir `\preauthor{\begin{center}\begin{tabular}[t]{c}}` + `\postauthor{\end{tabular}\end{center}}` around
    `\begin{titlingpage}\maketitle\end{titlingpage}` gives 4 Errors (`\end{center}` "Can't close environment center"),
    `\begingroup\maketitle\endgroup` with the tabular alone 2; pdflatex 0 `!`. Fix shape: a floor for speculative runs in
    `pop_stack_frame`. Catalog repro `sectioning-frontmatter/memoir_preauthor_center_speculative_maketitle_red.tex`;
    witness 1101.1702; 1
  - MORIONDFIELDENV — [frontmatter] an environment closed inside a frontmatter field: moriond.sty:13-26 appends
    `\author`/`\address` to `\@aabuffer`, and `\address{Some University \ec}` (`\def\ec{\end{center}}`) closes a
    document-level `\bc` opened before `\author`; stored as a field, the `\end{center}` runs inside the field's box
    ("Attempt to end mode internal_vertical"), 1 Error; pdflatex 0 `!`. Witness hep-ex0405035 (its own moriond.sty;
    a self-contained mimic of the buffer does not reproduce, so no repro is committed); 1
