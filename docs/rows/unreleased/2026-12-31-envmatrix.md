## Rows

v0.8.2:

  - LTINFLOATNUMBER — [kernel] a longtable without a caption, or ltablex's `{tabularx}`, in a captioned float gives the float's
    `\ref` its own hidden number (longtable.sty:115 steps in its group): 2508.03892 refers six times to "Table 1" for 2,
    2411.11637 to 2 for 1. `merge_float` (latex_constructs/mod.rs) moves the inner `ltx:tags` beside the float's. Fix: drop
    them where the float has its own. Repro `captions-floats/longtable_in_a_captioned_table_takes_its_number_red`; 1
  - LISTLINES — [post] the list of figures or tables has no line for a float's second caption, repeats the float's line for
    each captionless longtable in it, and lists `\caption[]{x}` as "x" (latex.ltx:17401-17405; `latexml_post/src/scan.rs`
    takes the first `ltx:toccaption`, `longtable_sty.rs` sets `inlist='lot'` always). After CAPTWO; with LTEMPTYOPT and
    LTLOT-NUANCES. Repro `captions-floats/lists_have_one_line_per_caption_red`; 2
  - ENUMRESUMEKEYS — [bindings] enumitem's `resume*`, `resume*=x` and a bare series name go on with the number and lose the
    saved keys (enumitem.sty:985-1020, :1130-1142): 2110.10756 prints "4." for "(A4)", 2305.04751 "3)" for "(CG3)", labels
    and references. Fix: `enumitem_sty.rs` saves the list's keys at its end and sets them before the next list's. Repro
    `list-structure/enumitem_resume_star_and_series_red`; 1
  - IEEELISTLABELS — [bindings] IEEEtran's item labels "1)", "a)", "i)", "A)" (IEEEtran.cls:1993-2002) print as article's
    "1.", "(a)", "i.", "A.": 2003.07333, 2504.12877, 1710.03381. 797 of 35,942 papers have an `{enumerate}` under
    IEEEtran, 499 of them without a list package. Fix: the four `\labelenum…` in `ieeetran_cls.rs`; goldens move. Repro
    `class-bindings/ieeetran_list_labels_and_theorem_heads_red`; 1
  - CLASSTHMHEAD — [bindings] a class's own theorem head loses its punctuation: IEEEtran "Theorem 1:" (IEEEtran.cls:5585-5590,
    "." under `compsoc`; 1110.0084), elsarticle "Theorem 1." (elsarticle.cls:1193-1199), mnras (mnras.cls:986-990).
    `{description}` too: revtex4-1, revtex4-2 (revtex4-2.cls:6505), emulateapj and smfart write "Aa:", ours "Aa"; acmart
    writes "Aa" (acmart.cls:1086), ours "Aa:". Repro as IEEELISTLABELS; 1
  - LEQNOSIDE — [kernel] a display's `\leqno` number stands on the right; TeX sets it on the left (tex.web section 1204). Perl the
    same (`\leqno` is `\let` to `\eqno`, TeX_Math.pool.ltxml:1266). The reverse too: `\eqno(7)` under a `leqno` class option or
    amsart stands on the left, in TeX on the right. 0803.1937 "(A)", "(C)". 1,323 papers mention `\leqno`; under amsart its side
    is right (1505.00038). Fix: the number carries its own side. Repro
    `cross-references/leqno_number_stands_on_the_left_red`; 1
  - QEDEQNUMBER — [bindings] `\qedhere` in a numbered `{equation}` prints "∎ (9)", the mark in the formula; amsthm sets it under the
    number at the margin (amsthm.sty:330-341), and under `leqno` at the right end of the formula's line: 2104.02465. Perl the
    same. Not to copy: with `\tag{x}` amsthm prints the equation's number for the tag. Repro `package-bindings/theorem_end_mark_and_named_references_red`; 1

## Notes

- XTABCAPTION: xtab is read raw, so its caption is a paragraph and the list of tables shows the section; no paper seen. Repro
  `captions-floats/xtab_caption_is_a_caption_red`; cure: supertabular's binding.
- QEDEMPHEQ: in `{empheq}{align}` a `\qedhere` row keeps its number and every later equation is one too high (`amsthm_sty.rs`
  reads `\@currenvir`, "empheq" there). None of the 10 papers that have both nests them.
- CREFCASE, a question for DG: `\cref` prints "Theorem 1" where cleveref prints "theorem 1" for a `\newtheorem` name
  (cleveref.sty:2986-3009); OD #131 states ours. 2101.03845.
- EQNOLABEL, a question for DG: `$$…\eqno(7)\label{h}$$` and `\ref{h}`: ours "(7)", TeX the section's number (`\eqno` sets
  no label). hep-th0012173 and hep-th9804008 write such labels, and refer to none.
