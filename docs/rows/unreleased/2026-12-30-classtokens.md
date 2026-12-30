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

## Notes

- CLEANCLASSNAMEUNIFY: two functions are named `clean_class_name`, `cleaners.rs` (ASCII, for `make_index.rs` and rhai
  `CleanClassName`) and a private Unicode one in `latex_constructs/mod.rs`; the latter should call `class_token`.
- CLASSTOKENMARKS: `class_token` drops combining marks that NFC cannot compose (the audit schema's token alphabet is
  letters, digits, `_.:-`); keeping them needs the owner's ruling and a wider schema.
- CANCELTEXTDIRECTION: text `\cancel` is `ltx_cancel_down` where math `\cancel` encloses `updiagonalstrike`, and
  `\bcancel` the reverse (cancel manual: `\cancel` is the forward slash; Perl cancel.sty.ltxml:106-124); kept as inherited.
- SCHEMADOCSCLASS: the schema-docs binding's `schema_*` classes (`latexmlman_sty.rs`, read by `schema_docs.rs` and its
  theme) are that generator's own vocabulary and never reach a conversion: recommended out of scope.
- The audit validator's schema lists the `ltx_` tokens it knows: it has to learn `ltx_makebox`, `ltx_cancel_down` and
  `ltx_cancel_up` (it accepts `ltx_bib_<scheme>` and `ltx_float_<type>` as families).
- algpseudocodex's box colour goes verbatim into `cssstyle` (`border: 3px solid red!50`), an xcolor expression CSS
  cannot read (repro `listings-algorithms/algpseudocodex_box_options_are_class_tokens.tex`).
- `\stop` after a `\ClassError` in a class read raw: `\@@end` does nothing while definitions are read, so the class
  reads on (the Error is reported; pdflatex ends the job with no page), where the old `\endinput` cut the file.

## Closes

  - CLASSTOKENS (issues 1687, 1688: un-prefixed and split class tokens; `cleaners::class_token`; guards
    `06_cluster_bibliography::every_class_token_is_prefixed_and_valid`, `cleaners::tests::class_token_*`, rows of
    `captions-floats/float_type_of_several_words_is_one_class_token.tex` and
    `listings-algorithms/algpseudocodex_box_options_are_class_tokens.tex`)
  - `\stop` (issue 1678; rows of `expansion-primitives/stop_in_a_false_number_test_before_the_class.tex`,
    `stop_in_false_tests_in_the_body.tex`, `stop_in_a_true_number_test_ends_the_job.tex`, `stop_ends_the_job.tex`)
