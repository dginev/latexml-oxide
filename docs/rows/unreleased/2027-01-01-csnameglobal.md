## Rows

v0.8.2:

  - CSNAMEGLOBALDEFS — [expansion] under `\globaldefs=1` the `\relax` of an unknown `\csname` name, and of `\value` of an unknown
    counter, is global; in TeX it is local (tex.web §372, §1214). No paper seen. `assign_internal` (`state.rs`) turns every local
    scope into a global one there: the cure needs a scope the override leaves alone that still keeps the bookkeeping of names.
    Repro `expansion-primitives/csname_relax_under_globaldefs_red.tex`; 2
  - VALUEONESTEP — [expansion] `\expandafter\ifx\value{nosuch}\relax 1\else 2\fi` gives 1, pdflatex 2: `\value` is
    `\csname c@#1\endcsname` there, which needs two expansions; ours gives the register in one (Perl too). Synthetic; 1
  - NRCTITLEAND — [frontmatter] the title block of nrc1 and nrc2, replayed, prints ",, and" without the names, and the addresses
    stand in a float, not as each author's contacts (0.8.0 too): 2006.01224, 2101.11011, 1807.04658, physics0506173,
    quant-ph0410110, physics0612195, 1501.05682; `sectioning-frontmatter/nrc_title_page_keeps_names_and_addresses.tex`; 2
  - CLASSEMAILNAME — [frontmatter] a class's own `\email` that keeps its address as `\expandafter\gdef\csname k@em\the\n\endcsname{#1}`,
    `\n` stepped in its `\author`: the name is unknown in `\maketitle` and after it, where pdflatex prints the address (0.8.0 too).
    With a name without `\the\n` it is kept. The author's contact keeps the address. Synthetic; 2

## Closes

- CSNAMEGLOBAL: `tex_macro.rs` `\csname`, `sect08.rs` `\value`; repros
  `expansion-primitives/{csname_relax_is_local_under_global,csname_keeps_the_waiting_prefix_CONTROL}`,
  `sectioning-frontmatter/{class_counter_made_under_global_keeps_its_value,nrc_title_page_keeps_names_and_addresses}`.
