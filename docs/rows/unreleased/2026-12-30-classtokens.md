## Rows

v0.8.2:

  - CLASSPREFAUXCLEAN — [html] the stylesheet's `f:class-pref-aux` (`LaTeXML-common.xsl:175-190`, called at :566-587 and
    `LaTeXML-webpage-xhtml.xsl:609-647`) prefixes an attribute value verbatim: `lists="toc@chapters@1"` (titletoc's
    partial lists, `titletoc_sty.rs:128-134`, matched by name against `inlist`), a glossary type
    (`glossaries_sty.rs:556`) and `role="label=e1"` are legitimate XML values and give `ltx_list_toc@chapters@1`,
    `ltx_role_label=e1`. The function should keep letters and digits as `cleaners::class_token` does (XSLT 1.0: a
    `translate()` over ASCII punctuation); schema audit, issues 1687/1688; 2
  - ALIGNCHARCLASS — [html] a dcolumn cell's `align="char:±"` is the schema's value (`LaTeXML-tabular.rnc:124`) and the
    stylesheet reads the character from it (`LaTeXML-tabular-xhtml.xsl:165-167`), but `LaTeXML-common.xsl:575`
    `f:class-pref('ltx_align_',@align)` writes `ltx_align_char:±` or two tokens: there it should be `ltx_align_char`
    for a value starting `char:`; schema audit; 1
  - UNDEFINEDCLASS — [html] `class="undefined"` on `ltx:ERROR` (`state.rs:2287`, `document.rs:8246`; Perl
    `State.pm:550`) → `ltx_undefined`; read by `titlepage_layout.rs:200` and `frontmatter/observer/emitter/dom.rs:203`;
    a wide golden move that waits for the owner; 2
  - LSTLANGCLASS — [html] `ltx_lst_language_<lang>` (`listings_sty.rs`) takes a minted lexer string verbatim
    (`problog.py:ProbLogLexer -x` gives two tokens): through `class_token`; schema audit; 1
  - STOPINNERMODE — [engine] `\@@end` (`sect13.rs` `end_the_job`) tells a vertical box by the frame's `INNER_BOX` sign, which a
    `{minipage}` and a float do not carry (`stomach.rs` `begin_mode_opt` frameless modes): a `\stop` there still ends the job
    silently where TeX refuses it and goes on; in an `l` cell, an `\hbox` in a `\vbox` and a formula in a footnote it raises
    TeX's Error and then ends the job, where TeX inserts the `}` or `$` and re-reads `\end` in the enclosing mode (`\footnote{B
    $x+\stop y$ two.} Gamma`: pdflatex keeps every word); plain TeX's `\end` (`tex_job.rs` `\lx@end@document`) ends in any
    mode; repro `expansion-primitives/stop_in_a_table_cell_or_a_minipage_still_ends_the_job.tex`; 1
  - CANCELCSS — [css] no sheet selects `ltx_cancel_up` / `ltx_cancel_down`: a struck text shows the browser's level
    line-through for `\cancel`, `\bcancel` and `\xcancel` alike (as before the rename; the math half is MENC); 1
  - STOPINABSTRACT — [frontmatter] `\stop` inside `{abstract}` with no `\maketitle` gives an empty document on every build
    (pdflatex prints the abstract up to it): the open abstract is dropped when the input ends in it; 1
  - CAPTIONSTOPTWICE — [engine] a refused `\end` inside `\caption` is reported once per digestion of the caption (2 Errors);
    LONG_TAIL weight; 0

## Notes

- CLEANCLASSNAMEUNIFY: two functions are named `clean_class_name`, `cleaners.rs` (ASCII, for `make_index.rs` and rhai
  `CleanClassName`) and a private Unicode one in `latex_constructs/mod.rs`; the latter should call `class_token`.
- CLASSTOKENMARKS: `class_token` drops combining marks that NFC cannot compose (the audit schema's token alphabet is
  letters, digits, `_.:-`); keeping them needs the owner's ruling and a wider schema.
- SCHEMADOCSCLASS: the schema-docs binding's `schema_*` classes (`latexmlman_sty.rs`, read by `schema_docs.rs` and its
  theme) are that generator's own vocabulary and never reach a conversion: recommended out of scope.
- The audit validator's schema lists the `ltx_` tokens it knows: it has to learn `ltx_makebox`, `ltx_cancel_down` and
  `ltx_cancel_up`, and the families `ltx_algpx_border_<colour>` and `ltx_algpx_<option>` (it accepts `ltx_bib_<scheme>` and
  `ltx_float_<type>` as families).
- algpseudocodex's box colour goes verbatim into `cssstyle` (`border: 3px solid red!50`), an xcolor expression CSS
  cannot read (repro `listings-algorithms/algpseudocodex_box_options_are_class_tokens.tex`).
- `\stop` after a `\ClassError` in a class read raw: `\@@end` does nothing while definitions are read, so the class
  reads on (the Error is reported; pdflatex ends the job with no page), where the old `\endinput` cut the file.

## Closes

  - CLASSTOKENS (issues 1687, 1688: un-prefixed and split class tokens; `cleaners::class_token`; guards
    `06_cluster_bibliography::every_class_token_is_prefixed_and_valid`, `cleaners::tests::class_token_*`, rows of
    `captions-floats/float_type_of_several_words_is_one_class_token.tex` and
    `listings-algorithms/algpseudocodex_box_options_are_class_tokens.tex`)
  - CANCELTEXTDIRECTION (text `\cancel` is `ltx_cancel_up` as its MathML `updiagonalstrike`, `\bcancel` `ltx_cancel_down`;
    golden `fonts/cancels.xml`, `06_cluster_bibliography::every_class_token_is_prefixed_and_valid`)
  - ALGPXBORDERFAMILY (algpseudocodex's colour and free options are `ltx_algpx_border_<colour>`, `ltx_algpx_<option>`, not
    the table rules' `ltx_border_<side>`; rows of `listings-algorithms/algpseudocodex_box_options_are_class_tokens.tex`)
  - `\stop` in a box, a note or a formula (rows of `expansion-primitives/stop_in_a_vertical_box_is_refused.tex`,
    `stop_in_a_formula_ends_the_job_with_an_error.tex`, `stop_in_an_hbox_ends_the_job_with_an_error.tex`)
  - `\stop` (issue 1678; rows of `expansion-primitives/stop_in_a_false_number_test_before_the_class.tex`,
    `stop_in_false_tests_in_the_body.tex`, `stop_in_a_true_number_test_ends_the_job.tex`, `stop_ends_the_job.tex`)
