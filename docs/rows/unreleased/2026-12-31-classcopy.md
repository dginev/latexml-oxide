## Rows

v0.8.2:

  - CLASSCOPYRECORD — [frontmatter] a raw class that keeps `\@author` as a two-argument record (`{name}{notes}`,
    jasatex.cls:4141-4172) loses its affiliations: our locked `\author` stores the bare name (`sect05.rs:1314`), the replay of the
    class's `\maketitle` errs and is dropped, a Warning only. Repro `sectioning-frontmatter/net_store_of_class_operators_is_no_note`
    (pdflatex prints both affiliations); its other stores keep their words (`net_store_keeps_the_words_beside_a_class_operator`). Fix: keep the class's record and its cleared value for the class's code. No paper known
    beside the REVTeX copies closed here; 1
  - CLASSCOPYWRAP — [bindings] a renamed class loaded by another raw class (`\LoadClassWithOptions{jasatex}` in a three-line
    wrapper) is still read raw, 1 Error and no affiliation: inside a raw file only a declaration routes a load
    (`content.rs` `by_declaration_only`, OD 1560). Fix: let a header that names the class count there too. No paper seen; 1
  - CLASSCOPYNOHEADER — [bindings] a renamed REVTeX, elsarticle or IEEEtran class without its docstrip header, or with another
    class's, is read raw and loses its affiliations (matrix: 40 cells of 660). Fix to weigh: compare such a class with every bound
    class of TeX Live that defines its front matter commands; reach not measured; 1

  - NETPRUNE — [frontmatter] the unclaimed-text net's notes are pruned no more: the emitter drops their `_net` key
    (`emit.rs` `routing_key`), so `insert.rs` `keep_unclaimed_net_notes` finds none, and a word below its floor or an e-mail line
    stays a note, uncounted. RED repro `sectioning-frontmatter/net_shaped_store_email_line_is_a_contact_red`; any raw class. Fix: keep
    the key, as `_unread` is, and compare the papers of 98c and 105a; 1
  - CLASSCOPYTITLEPART — [bindings] a renamed copy that adds a line to the title page in another command than `…maketitle` loses it:
    `Journal of X` in amsart's `\@settitle` or `\@setabstracta` prints in the PDF and not on the page. Fix: compare every command the
    title page reaches (`own_file.rs`). No paper seen; 1
  - CLASSCOPYRESET — [bindings] a renamed copy's `\theequation` stands and its `\@addtoreset{equation}{section}` does not: the
    first equation of section II is "II.2" for "II.1" (`copy_number_forms_stand` cannot find `\cl@section`'s list in the
    text). Fix: where `\the<ctr>` stands, the copy's additions to a `\cl@…` stand too; guard with two sections. No paper seen; 1
  - CLASSCOPYSCAN — [perf] a renamed copy's text and its original's are scanned up to four times for each number form
    (`gives_form`), 0.4 G instructions for a REVTeX copy (0808.2590 +21 %). Fix: collect both files' forms once; 1
  - CLASSCOPYDATENAME — [bindings] a copy of amsart that sets `\datename{Submitted:}` prints "Date:", and its own `\PII` beside a
    `\publname` is lost (`\@serieslogo` is set in a document hook, which is not run). No paper seen; 1

LONG_TAIL:

  - CLASSCOPYHOOKTEXT — [bindings] a renamed copy's document hooks are found by the text of its file, not by running it: one in a
    branch the class does not take (`\ifsupcite\AtBeginDocument{\bibpunct{\unskip}{}{,}{s}{}{,}}\fi`) or after `\endinput` sets
    superscripts the PDF lacks; one set by a macro the class calls, in an option's code or in a file the hook inputs is not
    seen. Cure, with less code: note the hook's tokens where the run refuses them (`at_document_hook` in `sect02.rs`,
    `\lx@copy@provides@AddToHook`, `\g@addto@macro` in `sect05.rs`) and delete `begin_document_code`. No renamed copy of 15,118
    papers does this; 1
  - CLASSCOPYOWNPAGE — [bindings] a renamed class that sets its own title page is read as itself, so a REVTeX one keeps the raw
    reading's losses (m-elsarticle.cls, 0905.0819, loses its address), while a copy that declares the bound name loses the words its
    title page adds ("Journal of X", 0.8.0 the same). Fix: the copy route prints what the copy's `\@maketitle` adds; 1

## Notes

- CLASSCOPY: 35,942 census papers ship 1,858 class files with no binding by name or declaration (581 more by one or the other);
  the headers of 41 name a class we bind, and 18 of them (4 jasatex.cls) are now read as that class. Counted against
  the raw reading over the 32 JASA papers and bioeng.cls's: as many "II.A" references (347); citations superscript (948 of 1,010; 58 are
  `\onlinecite`'s, on-line in the PDF too, and 4 endnotes, footnotes now); 88 affiliations and 42 e-mail addresses for 0 and 1; 0 Errors
  for 34. No placeholder copyright or code in 6 amsart copies. Header options (`classes.dtx (with options:
  `article')`) are no candidate: of 36 such files that share half their lines with article, report or book, 35 set a title page of
  their own.
- No line test where TeX Live lacks the named class (elsart, jfm, siamltex, lipics): its names decide (OD 1560), and an edit inside
  its `\@maketitle` goes unseen (matrix: 4 cells lose the class's own line).
- The words "Acknowledgments" and "List of Figures" that leave the jasatex pages are the heading of `<acknowledgements name=…>`
  and an empty list the class prints under `preprint`, which the PDF does not show.

## Closes

- jasatex.cls (32 papers of the last arXiv run, 1009.5642, 1207.5618) and bioeng.cls (q-bio0509014): 34 Errors to 0, 88 affiliations and 41
  e-mail addresses back, the nameless extra creators gone. Guards `perfect_kernel_batchclasscopy`, the rows of
  `loader/class_whose_header_names_a_class_tex_live_lacks`, `sectioning-frontmatter/net_store_of_class_operators_is_no_note`.
