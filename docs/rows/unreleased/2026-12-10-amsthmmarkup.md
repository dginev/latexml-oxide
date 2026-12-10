## Rows

v0.8.2:

  - AMSTHMCOPYSTYLE — [binding] a raw class that inlines amsthm (#1279) keeps the copy's `\theoremstyle` (amsthm.sty:59,
    a `\newcommand` over the `\theoremstyle` autoload trigger, which `is_definable_latex` admits while its `:autoload`
    flag is set, even after amsthm loaded) and `\th@definition`/`\th@remark`, so `\theoremstyle{definition}` leaves the
    binding's theorems with plain style: a definition's body italic where pdflatex and Perl set it upright (math0612455
    "Definition 2.1"); typography only (charter §5); the stale trigger is general: after `\usepackage{amsthm}` a class
    or the document's `\newcommand{\theoremstyle}` replaces the binding's where Perl's `isDefinableLaTeX` ignores it
    (`\usepackage{amsfonts}\newcommand{\mathbb}[1]{BB#1}` then `$\mathbb{R}$` gives BBR with 0 Errors, where LaTeX errs
    "already defined" and keeps its own); fix: `tex::unfired_autoload_package` in
    `is_definable_latex`; repro `class-bindings/amsthm_inlined/copy_newtheorem_forms.tex`; 2

LONG_TAIL:

  - AMSTHMCOPYSTY — [binding] amsthm inlined in a `.sty` the paper ships (ws-rv-thm.sty, slthm.sty, my_proof.sty; 80
    papers of run 423) is not routed to the binding (#1279 routes classes only); Perl's arXiv profile reads such a
    `.sty` raw too (shared), so its theorems are trivlists in both; 1

## Notes

- The copy's end mark is the binding's ∎ (its `\providecommand{\qedsymbol}{QED}` leaves the binding's), as Perl's
  OmniBus route gives; pdflatex prints the copy's own (ap-jnmp.cls, 1209.0223).

## Closes

- AMSTHMEMBEDMARKUP
