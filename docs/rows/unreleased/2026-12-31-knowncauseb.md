## Rows

v0.8.2:

  - VERBCHAR — a verbatim in a paper that makes `\char` a word raises 2 Errors (`after_digest_verbatim`,
    `latex_constructs/mod.rs`, PR 830, typesets an active `'` and `` ` `` for every verbatim; `\do@noligs` uses `\char`);
    TeX does so only for a quote that is printed. Cure: only when a body line holds one of the two, upquote's case
    (PR 801) kept. 2102.10481; RED repro `string-mouth/verbatim_under_a_redefined_char`; `mod.rs` was FLOATWALK's; 1
  - TITLECRLATE — [frontmatter] a title or date whose paper redefines `\\` after `\title` still runs the paper's: the
    field is queued at `\title` with LaTeX's `\\` only if it is another by then. Cure: the reset in
    `digest_frontmatter_item` (`frontmatter/queue_digest.rs`) for the title, subtitle and date, and the queued one
    dropped. The queue's content cannot always carry it: `date_legend_calls` compares it to `\@date`. KOMA's `\subtitle`
    takes no `\lx@add@subtitle` and has the same fault. No paper; RED repro
    `sectioning-frontmatter/title_cr_redefined_after_the_title`; 1
  - AFFILCR — [frontmatter] a REVTeX affiliation in a paper that redefines `\\` runs the paper's, where REVTeX sets its
    own (revtex4-1.cls:2900); so do REVTeX's and IEEEtran's headings. No paper; RED repro
    `sectioning-frontmatter/revtex_affiliation_breaks_at_latexs_cr`; 2
  - REVTEXVERBARG — REVTeX's `\url{…\verb|~|}` inside an argument (`\footnote`) is an error in pdflatex (the characters
    were read before `\url` could change them) and none here: the address reader cannot tell the two apart. Its
    parameter type (`HyperVerbatim`, `base_parameter_types.rs`) could, by where the argument is read from. No paper; 2
  - ENDHTEST — `\ifx\endtable\float@endH` inside an `[H]` float says "not H" where float.sty says "H": `\end<type>` keeps
    our own meaning in an `[H]` float. No Error, no paper; 2
  - JABBRVACCENT — `\JournalTitle{What{\'}s …}` raises 2 Errors: our `jabbrv` stub (`latexml_contrib/src/jabbrv_sty.rs`)
    returns its argument, the package reads an accent as characters. 2507.13068, of 121 papers that load jabbrv; 2
  - AUTHORBOXHSPACE — [frontmatter] an `\hspace` inside a box of an author's name (`\stackengine`) is read as a gap
    between names: "Nguyễ" and "n". In body text it is right. 2507.16081; 2

## Notes

- A cleveref format of the document's is raised for a label only from the nearest numbered node up: an `equation*` in an
  item is the item's for LaTeX too. Looking at the label's own node alone would lose that Error
  (`cleveref_item_format_printed_errs_CONTROL`).
- REVTeX with `\verb` in an address prints and links its characters, `\verb+_+`, as the PDF does. Dropping them would give a
  working link, but is a choice beyond TeX, not taken.

## Closes

- SIRANGEPHRASE (batch SCELLDIRECT's fragment; its repro `siunitx_range_open_phrase_runs_as_it_comes` turns green here).
