## Closes

  - MRMAUTHLABEL, the rest of its title page (`wileynjd_cls.rs` `wiley_title_page`, shared by `mrm_cls.rs`:
    `\presentaddress`, `\jnlcitation`, `\titlemark`, …; guard repros `sectioning-frontmatter/wiley_title_page_{mrm,njdv2,
    njdv5,asna}`, `mrm_orcid_in_the_body_is_a_link`; witnesses
    2506.14995, 2511.23135, 2305.06482)

## Rows

v0.8.2:

  - WILEYOWNNAMES — [binding] LOW: the Wiley bindings define `\DOI`, `\papertype`, `\runningheads`, `\artmonth` and eight more
    names no copy of the class read defines, so a paper's own `\newcommand{\DOI}[1]{doi:#1}` is ignored and its text
    leaves the paragraph for a note; synthetic (0 witnesses looked for); 1
