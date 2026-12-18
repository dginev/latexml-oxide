## Closes

  - NEWENVCOMPAT (under `\documentstyle` a `\newenvironment` over a defined environment replaced it; Perl refuses it
    with `Info:ignore`, latex_constructs.pool.ltxml:2793): `\newenvironment` asks
    `is_definable_latex_without_compatibility`, `is_definable_latex` without the 2.09 bypass, keeping the autoload,
    fallback and stub admits (1907.04260) and the plain-defined-name admit (row NEWENVPLAIN); the 2.09 loop drop
    (OXIDIZED_DESIGN_DIVERGENCES #1319) no longer reaches it. With it, under an AMS class's `\documentstyle` amsthm
    defines no `{proof}` (amsart.cls:1917-1921, amsproc.cls:1857, amsbook.cls:1870 `\let\proof\relax`; the flag
    `amsthm.sty:ams_class_compatibility`, set by the AMS class bindings before they load ams_support, not by
    ams_support, which amsaddr loads too), so a `\documentstyle{amsart}` paper's own
    `\newenvironment{proof}` stays its proof (math0001050, math0407426, math0503559, math9409232, math9906198); a
    bare `\begin{proof}` there is "Environment proof undefined", as in Perl and pdflatex. Under any other
    `\documentstyle` amsthm keeps its proof (amsthm.sty:431), where Perl drops it (KNOWN_PERL_ERRORS #1482). Guards
    `perfect_kernel_batchnewenvcompat::{compat_newenvironment_over_defined_is_refused,
    compat_newenvironment_over_autoload_trigger_defines, compat_newenvironment_proof_under_amsart_defines,
    compat_proof_under_amsthm_option_is_amsthms, compat_proof_borrowed_by_theorem_option,
    compat_proof_after_amsaddr_is_amsthms}`,
    `perfect_kernel_batchloop423c1::compat_provide_drops_its_loop_and_newenvironment_is_refused` (its Warning now
    Perl's Info).

## Rows

LONG_TAIL:

  - NEWENVPLAIN — [kernel] `\newenvironment` over a plain-defined name defines it, where Perl's `IsDefined`
    (Package.pm:330-336; latex_constructs.pool.ltxml:2793) refuses it with `Info:ignore` and LaTeX refuses its `\begin` code ("Command
    \cases already defined"): `\documentclass{article}\newenvironment{cases}{[}{]}` then `A\begin{cases}x\end{cases}B`
    prints "A[x]B" silently (pdflatex 3 "!", Perl `Info:ignore:cases`). `definable_latex`'s plain-origin admit
    (latex_constructs/mod.rs, meant for `\newcommand`'s siblings, Perl `isDefinableLaTeX`) reaches `\newenvironment`;
    names `\cases`, `\matrix`, `\pmatrix`, `\eqalign`. Options: refuse plain-origin names for `\newenvironment` (Perl
    parity), or record the admit as a divergence. Pre-existing under `\documentclass` and `\documentstyle`; 1
  - NEWENVLINEERRS — [kernel] `\newenvironment{line}{[}{]}` then `A\begin{line}x\end{line}B` (the refused name is a
    kernel command with a delimited parameter) gives 4 Errors and 2 Warnings ("Missing { inserted", a `\endgroup` mode
    error, the same `\hbox` "Attempt to end mode restricted_horizontal" twice; TeX's "Use of \line doesn't match its
    definition" as a Warning), not one per cause: pdflatex 2 "!" ("already defined", "doesn't match"), Perl 3. Text
    "AxB" (pdflatex "A]B"). Pre-existing under `\documentclass` (byte-identical on MAIN1375), reached under
    `\documentstyle` since NEWENVCOMPAT; 1
  - NEWENVINFOERR — [kernel] [DG ruling] a refused `\newenvironment` of a defined environment is `Info:ignore`, as in
    Perl (latex_constructs.pool.ltxml:2793), where LaTeX errs ("Command \proof already defined", latex.ltx:1330
    `\new@command`): `\documentclass{article}\usepackage{amsthm}\newenvironment{proof}{[}{]}` (pdflatex 1 "!", ours
    0/0/0). The standing rule (an Error where TeX or Perl errs) and Perl parity disagree. Options: keep Perl's Info;
    raise it to an Error as TeX. Pre-existing under `\documentclass`, reached under `\documentstyle` since
    NEWENVCOMPAT; 1
  - AMSADDRTHM — [binding] amsaddr loads amsthm and amsfonts through ams_support (Perl amsaddr.sty.ltxml
    `RequirePackage('ams_support')`), where amsaddr.sty loads neither: `\documentstyle[amsaddr]{article}` with a
    bare `\begin{proof}Body.\end{proof}` gives amsthm's proof, 0 errors, where pdflatex says "Environment proof
    undefined" (and "Command \email undefined"); the same under `\documentclass`. Options: an amsaddr binding
    porting only amsaddr.sty's own redefinitions (`\author`, `\email`, the address setting), or keep Perl's; 1
