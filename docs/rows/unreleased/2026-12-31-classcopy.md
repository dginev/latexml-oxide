## Rows

v0.8.2:

  - CLASSCOPYRECORD — [frontmatter] a raw class that keeps `\@author` as a two-argument record (`{name}{notes}`,
    jasatex.cls:4141-4172) loses its affiliations: our locked `\author` stores the bare name (`sect05.rs:1314`), the replay of the
    class's `\maketitle` errs and is dropped, a Warning only. Repro `sectioning-frontmatter/net_store_of_class_operators_is_no_note`
    (pdflatex prints both affiliations). Fix: keep the class's record and its cleared value for the class's code. No paper known
    beside the REVTeX copies closed here; 1
  - CLASSCOPYWRAP — [bindings] a renamed class loaded by another raw class (`\LoadClassWithOptions{jasatex}` in a three-line
    wrapper) is still read raw, 1 Error and no affiliation: inside a raw file only a declaration routes a load
    (`content.rs` `by_declaration_only`, OD 1560). Fix: let a header that names the class count there too. No paper seen; 1
  - CLASSCOPYNOHEADER — [bindings] a renamed REVTeX, elsarticle or IEEEtran class without its docstrip header, or with another
    class's, is read raw and loses its affiliations (matrix: 40 cells of 660). Fix to weigh: compare such a class with every bound
    class of TeX Live that defines its front matter commands; reach not measured; 1

LONG_TAIL:

  - CLASSCOPYOWNPAGE — [bindings] a renamed class that sets its own title page is read as itself, so a REVTeX one keeps the raw
    reading's losses (m-elsarticle.cls, 0905.0819, loses its address), while a copy that declares the bound name loses the words its
    title page adds ("Journal of X", 0.8.0 the same). Fix: the copy route prints what the copy's `\@maketitle` adds; 1

## Notes

- CLASSCOPY: 35,942 census papers ship 1,858 class files with no binding by name or declaration (581 more by one or the other);
  the headers of 41 name a class we bind, and 18 of them (4 jasatex.cls) are now read as that class: none of their pages is
  worse. Header options (`classes.dtx (with options:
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
