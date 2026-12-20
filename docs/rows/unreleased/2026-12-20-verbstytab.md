## Rows

LONG_TAIL:

  - VERBREADFILELEAD — [binding] verbatim.sty's `\verbatim@readfile` under a user's own `\@verbatim` (outside
    `<ltx:verbatim>`) drops a line's leading spaces and tabs: `\begingroup\@verbatim\frenchspacing\@vobeyspaces
    \verbatim@readfile{f}\endgroup` with a line `<TAB>r`: pdflatex " r", ours "r" (a leading space alike, base alike;
    base printed `Ψr`). `\verbatiminput` alike drops the first line's leading spaces: a file `␣␣lead` / `<TAB>tab` gives
    `lead` where pdflatex keeps `  lead` (later lines and the starred form keep theirs; base alike): the first line's
    spaces reach vertical mode, where TeX's active `\@xobeysp` does `\leavevmode` first. Synthetic; 1
  - VERBREADFILEFOUND — [binding] a user's redefined `\verbatim@readfile` receives the name as typed (`[sub/f2.txt]`),
    where `\verbatiminput` passes `\@filef@und` (pdflatex `["sub/f2.txt" ]`, verbatim.sty:212-214); opening the file
    works either way (verbatim_sty.rs:254). Synthetic; 1
  - VERBTABKERNEL — [kernel] the kernel `\verb` drops a tab: `\verb|u<TAB>v|` → `uv`, `\verb*|p<TAB>q r|` → `pq␣r`;
    pdflatex and Perl `u v`, `p␣q␣r` (RUST-ONLY; base alike). Synthetic; 1
  - MOREVERBSPACE — [binding] moreverb's `{listing}`/`{verbatimtab}` drop a line's plain spaces
    (`\verbatim@tabexpand#1` skips the space tokens the binding reads, where TeX's are active): `x y<TAB>z` → `xy`+6
    U+00A0+`z`, pdflatex `x y      z`; `{verbatimtab}` without `[n]` adds a paragraph `'`, and each line is its own
    `<para>`; `{listing}` numbers an empty line 1 first. Perl: no moreverb binding, not run; base alike. Synthetic; 1
  - VERBSTARCOPYEND — [binding] a class's copy of verbatim.sty's `{verbatim*}` ending in `\endverbatim` raises
    `Error:malformed:ltx:verbatim` (`\lx@verbatim@` never opened); pdflatex clean; base alike (its `␣` is right).
    Synthetic; 1
  - VERBLTXMLRELOAD — [loader] a binding loads again on `\input{x.sty}` / `\InputIfFileExists{x.sty}{}{}` after
    `\usepackage{x}` (log "Loading x_sty.rs" twice); Perl skips a loaded binding (Package.pm:2328-2330 `_loaded`).
    Class risk for every binding that wraps a command through a saved `\let`: the reload saves its own wrapper, which
    then calls itself (verbatim_sty.rs now saves once; candidates glossaries_sty.rs:133/:191 `\@gls@link`/`\glsadd`,
    cleveref_sty.rs:15 `\label`, fvextra_sty.rs:45 `\FancyVerbFormatLine`, not probed). A reload also overwrites the
    user's changes made between the loads: `\usepackage{verbatim}\makeatletter\def\verbatim@font{\normalfont\sffamily}
    \every@verbatim={\small}\input{verbatim.sty}\makeatother` then `{verbatim}` gives typewriter where pdflatex sets 9pt
    sans (verbatim.sty:43 `\@ifundefined{verbatim@@@}{}{\endinput}` stops the reload; base alike). Fix options: the
    loader marks a binding loaded, as Perl; or a whole-binding load-once test modelled on verbatim.sty:43. Synthetic; 1
  - VERBSTARARG — [binding] `{verbatim*}` inside `\fbox{…}` (an argument) raises no Error and prints
    `Ωa␣bΩ\end{verbatim*}\lx@empty}␣B` plus the rest of the document into the framed verbatim; pdflatex 15 `!`
    ("Not allowed in LR mode", then a Fatal); base alike. Synthetic; 1
  - VERBSTYOLDFMT — [binding] (suspected) a format before LaTeX 2023-11 (no `\@vobeytabs`, tab catcode 10 outside
    `\dospecials`) is not reachable on this host's TeX Live; the tab path there (`explode_verbatim_line`'s fallback, a
    space) is unprobed against that era's pdflatex. Synthetic; 1

## Closes

- VERBSTYTAB (a tab in verbatim.sty's readers follows its catcode, latex.ltx:15430-15434 `\@vobeytabs`: a space in
  `{verbatim}`, `␣` under `\@setupverbvisiblespace`, moreverb's written tabs and tab stops; 1605.07330 Ψ 11 → 0,
  1307.1223 3 → 0; `\verbatiminput` reads its file after its setup, verbatim.sty:207-217, so with moreverb `r<TAB>s` →
  `rs` as pdflatex; a second load of the binding changes nothing; guards `perfect_kernel_batchverbstytab`)
