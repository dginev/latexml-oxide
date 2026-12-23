## Closes

  - TIPAACCMATH — a text accent runs in a formula as in text. Guards `fonts-nfss/{tipa_accent_in_a_formula,
    tipa_spaces_in_a_formula_CONTROL}`
  - CLIPBOXPST — pstricks's binding defines no `\clipbox`. Guards `package-bindings/{pstricks_leaves_clipbox_to_trimclip,
    clipbox_of_the_document_itself, pstricks_clipbox_of_older_releases}`
  - ADJBOXENVMATH — no `\par` before `{adjustbox}`. Guards `package-bindings/{adjustbox_environment_in_a_formula,
    adjustbox_environment_stays_in_its_line}`
  - ACCENTENSURE, its first half: an accent on an `\ensuremath`, a `\(…\)` or a box stands on the letter in it, and so do
    accents nested over one. Guards `fonts-nfss/{text_accent_on_a_box, nested_accents_over_a_box,
    nested_tipa_accents_over_a_box, accent_before_a_command_that_reads_ahead}`
  - NESTACCENTGUARD — guard `fonts-nfss/nested_accents_over_a_box`: `\~{\^{o}}` is ỗ, no mark of `\'{\=x}` stands alone

## Rows

v0.8.2:

  - ACCENTENSURE keeps `\'{\LaTeX$x$}` and `\'{\ldots$x$}`: the mark lands on the x (`accent_head`: a constructor without
    arguments sets nothing); no paper; 0

LONG_TAIL:

  - ACCENTTWICE — [text] what stands in an accent's argument beside the letter: `\'{e\footnote{n}}` loses the note, and a
    `\stepcounter` in an argument with a box or formula runs three or four times, three more for each accent nested over
    it (`tex_character.rs` digests, then searches; TeX twice for each accent); so an argument that changes its own condition
    (`\iffoo\foofalse\mbox{e}\else\mbox{x}\fi`) gets the other branch's letter; no paper; 0
