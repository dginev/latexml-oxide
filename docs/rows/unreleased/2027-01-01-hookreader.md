## Rows

v0.8.2:

  - COPYHOOKFORMS — [bindings] the document hook of a renamed copy is read for the citation and number formats the copy states, not run
    (OD 1560), and the reader makes no assignment, so 14 of 29 hook shapes tried come out otherwise than in TeX. Missed:
    `\renewcommand\thex{…}` without braces round the name, `\renewcommand*` and `\DeclareRobustCommand` with or without,
    `\edef`, `\protected@edef`, `\let\thex\form`, `\csname the\@tempb\endcsname`, `\g@addto@macro`, `\@whilenum`,
    a `\loop` whose step is in a macro, a `\do` list, a file the hook inputs. Wrong: the other branch after a `\newif` switch or
    `\setcounter` of the hook, a `\def` local to a group or a box. What follows a `\@for` whose body sets a form is lost too, with a note at Info. Making only the assignments met directly is no cure:
    a `\loop` whose step is in a macro then never ends and loses the formats after it. RED
    `loader/hook_forms_still_missed_red.tex`; no paper seen, 7,840 with a renamed copy looked at; 1
  - UNDONERUN — [engine] the run that is undone stands three times with the same steps (journal, held diagnostics, mark, frames closed,
    rollback, the rule for a resource Fatal): `stomach::digest_speculatively`, `own_file.rs` `formats_set_by`, `sect05.rs`
    `speculative_run_read`. One function that takes a closure; no change on any page; 1
  - CIMTOC — [contrib] cimart.cls prints its table of contents by default (`\iftoc\tableofcontents` in its `\AtBeginDocument`), our
    binding gives none. Witness 2605.23799; 1
