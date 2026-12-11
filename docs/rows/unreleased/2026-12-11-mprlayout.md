## Rows

v0.8.2:

  - MATHEM — [kernel, SHARED] an `em` in a script-style numerator is measured from the style-scaled font
    (Perl `State.pm:735` `getEMWidth` of the current font; `state.rs` `convert_unit`), where TeX takes `quad` of the
    text font whatever the style: a `\qquad` in a text-style `\frac`'s numerator is 20.00003pt in pdflatex, 16.38895pt
    here; under `\scriptsize`, `\[\begin{array}{l}\frac{a \qquad b}{c}\end{array}\]` gives 9.8pt, below the parser's
    10pt PUNCT threshold (MathParser.pm:415), so `a` takes it as `rpadding`. Global, HIGH risk; mathpartir rules no
    longer hit it (MPRLAYOUT sets them in display style); 2
  - RPADITIMES — [math, SHARED] the `rpadding` a narrow space leaves on a token is dropped before an inferred
    invisible times: the pmml spacing walk gives the `<mo>⁢</mo>` no lspace (Perl MathML.pm:344-348, :1229 the
    same). Repro: the MATHEM `\scriptsize` array above (scratch `sp3.tex`: `C₁` and `Γ` run together); "ℂ₁Cat" in
    2210.08663 (`\,\,\textrm{Cat}`, scratch `sp2.tex`); 2
  - EBPROOFBIND — [binding] ebproof is raw-loaded: its rule is an `<ltx:rule>` in a paragraph whose line box makes a
    tall gap between rule and conclusion (ebproof.sty:57-81), and its names and conclusion inherit centring; a
    binding that sets `\infer` / `\hypo` as fractions is HARD. Witness 2210.00758 S1.F1 (its own
    `ebproof-rules.sty`); 476 corpus papers raw-load ebproof; Perl: 3 Errors, no rules; 1
  - INLINEBLOCKALIGN — [css, SHARED, needs DG] `.ltx_inline-block` inherits `text-align:center` from a centred
    paragraph or figure (LaTeXML.css:279-280 sets none; ar5iv.css neither), where the lines of TeX's `\vbox` and
    `\parbox` are flush left: `\begin{center}x \vbox{\hbox{\textsc{Name}}\hbox{a much longer second line of text}}
    y\end{center}` (scratch `vb1.tex`; Perl identical XML). A rule `.ltx_inline-block{text-align:left}` (narrower:
    not `.ltx_minipage`, `.ltx_parbox`) in LaTeXML.css and ar5iv-css, after a render A/B over a figure-heavy
    population; 2210.00758 S1.F1 (`rend/eb_compare_css.png`); 1
  - MPRPARSE — [math, parked] premises now 2em apart as PUNCT hints still leave unparsed formulas where one premise
    ends in a postfix arrow: 1808.02010 `⟦p_i v̄⟧(σ)↑ \quad σ, e →^γ_Q …` (one more unparsed_math, five more
    ambiguous_math there, one more ambiguous_math in 2210.08663); `Γ ⊢ a₁ : C₁ ⟨2em⟩ Γ ⊢ a₂ : C₂` reads
    `fragments@(C₁, Γ)` inside one colon chain; 1
  - MPREMPTYBAR — [binding] (MPRSTUB residual, unchanged) `\inferrule{}{C}` draws a fraction bar where mathpartir
    draws none (mathpartir.sty:299-303 `\ifx \empty \@test`: an empty, not blank, premise or conclusion sets the other
    side alone); `\inferrule{ }{C}` keeps its bar; 1

Notes for existing rows:

  - MENC — also `\fbox`/`\framebox` in math (`\[\fbox{$\chi \equiv \chi$} \qquad x\]` → `\framebox` → `<m:menclose
    notation="box">`, no box in Chrome; Perl identical; 1808.02010's judgment header; scratch `fb1.tex`).
  - MPRSTUB — the "premises joined by `\quad`" text is outdated: `\\` pieces are `\hskip\mpr@sep` (2em) apart.
  - MPRSOFTWRAP — the stub joins the pieces of one row by `\hskip\mpr@sep` (2em), not `\quad`.

## Closes

  - MPRLAYOUT (2210.08663 S2.F3, 1808.02010 S6.F3; ar5iv issues reopened for visual fidelity): a rule is
    `\hbox{$\displaystyle{#1\mpr@over #2}$}` (mathpartir.sty:244-245, :298) with `\mpr@item`s `\hskip\mpr@sep` apart
    (:176-177, :201-211), a named rule `\vbox{\hbox{\DefTirName{#1}}\box0}` (:307-311) through the hooks of :411-421;
    guards `perfect_kernel_batchmprlayout`.
