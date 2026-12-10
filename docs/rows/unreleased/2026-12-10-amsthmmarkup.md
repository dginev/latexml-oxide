## Rows

v0.8.1:

  - AMSTHMCOPYQED — [binding] a raw class routed to the amsthm binding by its code (#1279) loses its own end mark: the
    binding loads first, so the class's `\newcommand{\qedsymbol}` (asl.cls:5200 `\mbox{$\dashv$}`: 0705.0395's 27 proofs
    end in ⊣ in the PDF and in the previous main, ∎ now) and `\providecommand{\qedsymbol}{QED}` (icmart, math0512035;
    ap-jnmp, 1209.0223) leave the binding's ∎ (likewise amsthm's own □ in nyjm, 1410.0062's 10 proofs, and univzil,
    math0511496); the same for the copy's `\proofname`, `\openbox`, `\qed` (`Info:ignore`). Needs a ruling:
    FIDELITY_CHARTER §5 says "A copy may supply only the **text names its binding declares** … and only a standard-class
    derivative (OD #731 rule 13) or a copy routed to a binding by its `\Provides` line (rule 14, 1402.7103)"; a
    signature-routed class is neither. Fix shape, if ruled: the amsthm binding declares `\qedsymbol` a text name
    (`state::declare_copy_text_names`; `\proofname` is a kernel one already) and a signature-routed class reads as a
    routed copy (`reading_a_routed_copy`), its `\qedsymbol` body passing `text_body_refusal` (not probed); guards
    `copy_proof_is_the_bindings` and `perfect_kernel_batchamsthmembed:: class_copy_inlining_amsthm_defines_proof` then
    move from ∎ to "QED"; RED `perfect_kernel_batchamsthmmarkup::copy_qedsymbol_is_the_copys_red`, repro
    `class-bindings/amsthm_inlined/copy_qedsymbol_is_the_copys.tex`; 1

v0.8.2:

  - AMSTHMCOPYSTYLE — [binding] a raw class that inlines amsthm (#1279) keeps the copy's `\theoremstyle` (amsthm.sty:59,
    a `\newcommand` over the `\theoremstyle` autoload trigger, which `is_definable_latex` admits while its `:autoload`
    flag is set, even after amsthm loaded) and `\th@definition`/`\th@remark`, so `\theoremstyle{definition}` leaves the
    binding's theorems with plain style: a definition's body italic where pdflatex and Perl set it upright (math0612455
    "Definition 2.1"); typography only (charter §5); the stale trigger is general: after `\usepackage{amsthm}` a class
    or the document's `\newcommand{\theoremstyle}` replaces the binding's where Perl's `isDefinableLaTeX` ignores it
    (`\usepackage{amsfonts}\newcommand{\mathbb}[1]{BB#1}` then `$\mathbb{R}$` gives BBR with 0 Errors, where LaTeX errs
    "already defined" and keeps its own); fix: `tex::unfired_autoload_package` in `is_definable_latex`; repro
    `class-bindings/amsthm_inlined/copy_newtheorem_forms.tex`; symptom: the copy's `\theoremstyle` stores its style
    name, which `frontmatter:unclaimed_store` reports as a lost word (2101.04481, fcaa-var.cls: "not in the output:
    defi"; `\newtheoremstyle{defi}…\theoremstyle{defi}\maketitle` after a class carrying amsthm's code warns on the
    previous main too; one more Warning in 18 of the 96 extra-class A/B papers); 2

LONG_TAIL:

  - AMSTHMCOPYSTY — [binding] amsthm inlined in a `.sty` the paper ships (ws-rv-thm.sty, slthm.sty, my_proof.sty; 80
    papers of run 423) is not routed to the binding (#1279 routes classes only); Perl's arXiv profile reads such a
    `.sty` raw too (shared), so its theorems are trivlists in both; 1

## Closes

- AMSTHMEMBEDMARKUP
