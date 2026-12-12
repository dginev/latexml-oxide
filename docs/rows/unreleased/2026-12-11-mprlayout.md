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
  - MPRNAMEBASELINE — [binding, css] a named rule sits lower than an unnamed one in Chrome: its bottom-attached
    label array is an `<mtable>`, which MathML Core centres on the math axis (MathML Core §3.5.1; the table takes only
    global attributes), where TeX's `\vbox` has the baseline of its last box, the rule (mathpartir.sty:307-311). In a
    `{mathpar}` row the bar of `App` is about 10px below its unnamed neighbour's; inline, `In p/q`'s bar is below the
    axis (review probe `scratch_revMPRLAYOUT/p/d1.tex`, `hh.png` vs `d1pdf-1.png`; 1808.02010 S6.F3). Candidates: an
    `<mpadded>` with depth or `voffset` around the table, or CSS on `mtable[vattach=bottom]`, measured with
    `kit/css_measure.mjs`; 1
  - MTABLEALIGN — [post, SHARED] `<mtable align="baseline-1">` (and `baseline1`) for a bottom- (top-) attached array
    is not MathML Core (§3.5.1: `<mtable>` takes only global attributes), so Chrome ignores it; Perl the same
    (Post/MathML.pm:439-440, upstream #2875, ported in UPS1). Drop it or carry the attachment another way
    (MPRNAMEBASELINE); 1
  - HBOXTEXFONT — [kernel] the `tex=` of an `\hbox` drops the font commands inside it: `$x\hbox{\textsc{Nm}}$` →
    `x\hbox{{Nm}}`, every named mathpartir rule `\hbox{\small\small{Nm}}`; the XML keeps the font (`font="smallcaps"
    fontsize="90%"`) (review probe `scratch_revMPRLAYOUT/p/c1.tex`); 1
  - MPRTEXGROUP — [binding] a rule after a style switch in the same formula has a `tex=` that does not revert the
    rule's hidden group: `\[\scriptstyle x + \inferrule{a}{b} + y\]` → `\scriptstyle x+\displaystyle\frac{…}+y`, which
    re-rendered sets `+y` in display style; the XML is right (y at 70%) (review probe `p/b1.tex`); 1
  - MPRVDOTS — [binding] (MPRSTUB residual) `\inferrule*`'s `vdots` (mathpartir.sty:371) and `vcenter` (:373) keys and
    `\mprset`'s layout keys (`flushleft`, `center`, the fraction forms, `vskip`) are read and ignored; 1
  - MPRANDSKIPBODY — [binding] an `andskip` (or `\mpr@and`/`\mpr@andcr`) changed inside a `{mathpar}` body does not reach the
    gaps between its rules: `split_formula` (mathpartir_sty.rs:237-242) re-digests `\mpr@andcr` after the formula's group has
    closed, so the restored outer value is read (pdflatex: `\mprset{andskip=5em}` in the body gives 58pt a→c; ours 2em). Fix:
    push the digested break item itself instead of re-digesting. Pre-existing; repro `scratch_revMPRLAYOUTr1/p/m5.tex`; 1
  - KEYVALUNKNOWNWARN — [docs] the kernel raises Perl's Info for an unknown key (KeyVals.pm:371) to a Warning outside the
    `Frontmatter` keyset (`keyvals.rs:300-326`, 1410.8171) with no OD entry; record it in its own PR; 1
  - MPREVERYMATH — [binding] a rule's `\everymath={\displaystyle}` (mathpartir.sty:298) is not emulated: a `$…$` in an
    `\mbox` of a premise stays in text style (`\inferrule{\mbox{$\sum_i x$}}{c}`: pdflatex sets the limits below, ours
    `mathstyle="text"` beside); 1

Notes for existing rows:

  - MENC — also `\fbox`/`\framebox` in math (`\[\fbox{$\chi \equiv \chi$} \qquad x\]` → `\framebox` → `<m:menclose
    notation="box">`, no box in Chrome; Perl identical; 1808.02010's judgment header; scratch `fb1.tex`).
  - MPRSTUB — the "premises joined by `\quad`" text is outdated: `\\` pieces are `\hskip\mpr@sep` (2em) apart.
  - MPRSOFTWRAP — the stub joins the pieces of one row by `\hskip\mpr@sep` (2em), not `\quad`.

## Closes

  - MPRSTACKARRAY (rows `2026-12-11-mprbreaks.md`), widened by this change to every named rule's label array: the
    stub's own arrays mark their cells (`\lx@mpr@cell`) and `par_restored` skips them, so `\par` in an `\mbox` of a
    named rule or of stacked rows in a `{mathpar}` is `\mpr@andcr`, "aa  bb", while a document's `{array}` still
    restores it ("aabb"); guard `perfect_kernel_batchmprlayout::mathpartir_own_arrays_keep_par`.
  - MPRLAYOUT (2210.08663 S2.F3, 1808.02010 S6.F3; ar5iv issues reopened for visual fidelity): a rule is
    `\hbox{$\displaystyle{#1\mpr@over #2}$}` (mathpartir.sty:244-245) with `\mpr@item`s `\hskip\mpr@sep` apart
    (:176-177, :201-211), a named rule `\vbox{\hbox{\DefTirName{#1}}\box0}` (:307-311) through the hooks of :411-421;
    guards `perfect_kernel_batchmprlayout`.
