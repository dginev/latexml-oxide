## Rows

v0.8.2:

  - TITLECASE — [expansion] `\text_titlecase:n {élan~vital}` prints "ÉLan" on the 2023 formats, "élaN" on 2022, where pdflatex
    prints "Élan" (`\MakeTitlecase` is right on every year): our l3text overrides (`latex_constructs_rust_only.rs`, the
    block under `\__text_codepoint_process:nN`) name the 2025 internals. Fix: an override per layout, or the old
    internals' own. No paper of the census reaches it; 3

  - ENDCLEARPAGE — [digestion] a `\clearpage` in `\AtEndDocument` with nothing after it leaves a `<pagination>` where TeX
    ships no page: every pgf document on TeX Live 2022 (pgfutil-latex.def:93), and on every year memoir (memoir.cls:12038),
    frontiersFPHY.cls and compositio.cls papers. Minimal: `\AtEndDocument{\clearpage}` after text `a`. Fix, ready in
    agent_reports/OLDTLKERNEL_item10_ENDCLEARPAGE.patch: `\lx@newpage@mark` notes that the hooks run, and
    `\lx@finalize@document` drops such a mark while it is the document's last leaf (`\AtEndDocument{\clearpage\section*{Last}}`
    keeps it). It moves four expectations that pin a trailing page break: `perfect_kernel_batch56`'s
    `changepage_under_memoir_keeps_memoirs` and `changetext_under_memoir_halves_the_two_column_line`,
    `perfect_kernel_batch72b::a_second_documentclass_keeps_the_first_class_chapters` and
    `perfect_kernel_batchregfixj::enddocument_hook_scans_the_kernel_tail`. Markup only, no
    word: 5 of 103 papers of OLDTLKERNEL's sample; 1

## Notes

  - `tools/old_texlive_names.txt` lists the kernel and expl3 names the 2022 or 2023 formats lack; regenerate it with
    `tools/old_texlive_names.py` when the newest TeX Live year changes (the guard `old_texlive_names` reads it).
