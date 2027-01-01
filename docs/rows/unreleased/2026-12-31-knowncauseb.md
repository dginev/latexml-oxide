## Rows

v0.8.1:

  - VERBCHAR — a verbatim in a paper that makes `\char` a word raises 2 Errors each (`after_digest_verbatim`,
    `latex_constructs/mod.rs`, PR 830, typesets an active `'` and `` ` `` for every verbatim; `\do@noligs` uses `\char`);
    TeX does so only for a quote that is printed. Cure: only when a body line holds one of the two, upquote's case
    (PR 801) kept. 2102.10481; RED repro `string-mouth/verbatim_under_a_redefined_char`; 0.8.0 right; batch KNOWNCAUSEA; 1
  - REVTEXVERB — `\verb` in an address of REVTeX's own `\url` or `\href` raises an Error each and leaves
    `\@internal@text@verb` in the page and the link; REVTeX reads the address with `\` a character (revtex4-1.cls:1959-1968),
    with hyperref loaded it errs as we do. 1004.0115, 1605.00413, 1803.07933, 1803.09977: 0 Errors on a trial build in
    which `normalise_hyper_url` (`hyper_url.rs`) let `\verb` be `\relax` unless hyperref is loaded. The engine may not
    name a package (`batche0::shared_code_names_no_package`), so the REVTeX binding must say it: a flag set after
    `unmark_loaded("hyperref.sty")` (`revtex4_support_sty.rs`), cleared where `hyperref_sty.rs` loads. Inside an argument
    (`\footnote`) pdflatex errs and the trial did not. RED repro `class-bindings/revtex_verb_in_an_address`. 0.8.0 right; batch BINDGAPS4; 1
  - TITLECRPRINT — [diagnostics] a title whose `\\` is LaTeX's again gives a false Warning `frontmatter:unclaimed` where the
    paper's `\\` prints a word: `\def\\{WORD }\title{TiA \\ TiB}`, page right, 1 Warning (base and 0.8.0 none). LaTeXML
    checks a title page against a stand-in of LaTeX's (`sect05.rs`, `title_page_print_tokens`), which has no `center`, so
    the paper's `\\` runs there. Cure: `\let\\\@normalcr` in its title and date, as article.cls:240-251. Batch
    KNOWNCAUSEA. No paper seen; 1

v0.8.2:

  - TITLECRLATE — [frontmatter] a title or date whose paper redefines `\\` after `\title` still runs the paper's: the
    field is queued at `\title` with LaTeX's `\\` only if it is another by then. Cure: the reset in
    `digest_frontmatter_item` (`frontmatter/queue_digest.rs`) for the title, subtitle and date, and the queued one
    dropped. The queue's content cannot always carry it: `date_legend_calls` compares it to `\@date`. KOMA's `\subtitle`
    takes no `\lx@add@subtitle` and has the same fault. No paper; RED repro
    `sectioning-frontmatter/title_cr_redefined_after_the_title`; 1
  - AFFILCR — [frontmatter] a REVTeX affiliation in a paper that redefines `\\` runs the paper's, where REVTeX sets its
    own (revtex4-1.cls:2900); so do REVTeX's and IEEEtran's headings. No paper; RED repro
    `sectioning-frontmatter/revtex_affiliation_breaks_at_latexs_cr`; 2
  - ENDHTEST — `\ifx\endtable\float@endH` inside an `[H]` float says "not H" where float.sty says "H": `\end<type>` keeps
    our own meaning in an `[H]` float. No Error, no paper; 2
  - JABBRVACCENT — `\JournalTitle{What{\'}s …}` raises 2 Errors: our `jabbrv` stub (`latexml_contrib/src/jabbrv_sty.rs`)
    returns its argument, the package reads an accent as characters. 2507.13068, of 121 papers that load jabbrv; 2
  - AUTHORBOXHSPACE — [frontmatter] an `\hspace` inside a box of an author's name (`\stackengine`) is read as a gap
    between names: "Nguyễ" and "n". In body text it is right. 2507.16081; 2
  - TITLECRCLASS — [frontmatter] a class that sets its title outside a `center` prints it with the paper's own `\\`:
    nature.cls:61, cas-sc, artikel3, hitec, kluwer, tufte-handout, tufte-book. `\def\\#1{[X#1]}\title{TiA \\ {TiB}}` is
    "TiA [XTiB]" there; ours breaks the line in every class since KNOWNCAUSEB (until then it ran the paper's in every
    class, wrong in the other 24 tried). One reset at `\title` cannot serve both: with TITLECRLATE's move the class can be
    asked. No paper seen; 1
  - SIPHRASEMIX — a siunitx range phrase with both `\GetTranslation` and a command that tests for a star gives 9 Errors
    (pdflatex none): the layer knows siunitx's default phrase by that command's name (`siunitx_sty/version3/compounds.rs`);
    compare it with the default itself. No paper seen; 1

## Notes

- A cleveref format of the document's is raised for a label only from the nearest numbered node up: an `equation*` in an
  item is the item's for LaTeX too. Looking at the label's own node alone would lose that Error
  (`cleveref_item_format_printed_errs_CONTROL`).

## Closes

- SIRANGEPHRASE (batch SCELLDIRECT's fragment; its repro `siunitx_range_open_phrase_runs_as_it_comes` turns green here).
