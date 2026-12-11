## Rows

Placement by the row-inflow rule (SYNC_STATUS.md:115, DG 2026-12-09): each is synthetic-only or under ~200 articles (of
the census's 421 aastex6* papers, 11 write the marks in their own sources, none under `trackchanges`; 32 set
`trackchanges` and write none of them), so LONG_TAIL; AASEMULATEAPJ6, a synthetic silent loss, v0.8.2. Each is the same
on main or new with this batch's tracking branch.

v0.8.2:

  - AASEMULATEAPJ6 — [binding] an emulateapj paper that also ships a 6.x `aastex.cls` gets the edit marks defined (the
    binding loads as `aastex` and `aastex_cls.rs` `bundled_aastex_is_6_plus()`, :56-57 and :145, finds the shipped 6.x
    copy), so the paper's own `\newcommand{\deleted}[1]{\sout{#1}}` is ignored and `A \deleted{DELW} B.` reads "A  B."
    where pdflatex (0 `!`) prints "A DELW B." struck out (review probe q14, 2212.02441's `aastex.cls` beside it). No
    census paper has both conditions. Fix shape: skip `define_edit_marks` when the document class is emulateapj, as
    `restore_fig_family` does for the `\fig` family; synthetic; 1

LONG_TAIL:

  - AASTRACKSTYLE — [binding] under `trackchanges` the marks print in aastex631.cls's wording and fonts (bold, the old
    text of both `\replaced` forms struck out); the paper's own class copy decides in pdflatex: aastex62.cls and
    aastex63.cls strike no old text in `\replaced{old}{new}` without `[id]` (`%\sout` commented out, aastex63.cls:6022),
    aastex62.cls has no bold, aastex6.cls prints `\added[id]{t}` as "(Added: t)" without the id (1701.03034's copy
    :5080); aastex61.cls and aastex62.cls colour the marks red (`\providecolor{trackchange}{rgb}{1,0,0}`, 1903.10014's
    aastex61.cls:5514; aastex62.cls:5678) and set `\explain` in plain `\it` (aastex61.cls:5708-5711, aastex62.cls:5872);
    every copy strikes no text in the bibliography (`\ifbib\let\sout\relax\fi`, aastex63.cls:5919,
    aastex631.cls:6002); aastex63.cls swaps `\citep` & co. for `\specialcite…` in the deleted and replaced text
    (:5839-5841, :5920); under `trackchanges` an `\added` spanning sections leaves an empty `<text>` after its text (no
    visible effect); a 7.x class shipped under the name `aastex.cls` gets the 6.x wording (the version is read from the
    class name). AASTeX 7's `\added` is its own (aastex701.cls:12470-12517). Synthetic (no census paper writes the
    marks under `trackchanges`). Fix shape: read the shipped class copy's block (`shipped_class_text`), or one branch per
    version; 1
  - AASLISTOFCHANGES — [binding] under `trackchanges`, `\listofchanges` prints on a new page a numbered list of every
    mark with its page or line number (aastex63.cls:6055-6088, the marks' `\hypertarget{link<n>}` and `\label{<n>}`,
    :5862-5869); ours prints no list (`def_macro_noop`) and the marks carry no anchor. Synthetic; 3
  - AASCAPTIONEDIT — [binding] in a float caption that fits on one line, aastex63.cls:1866-1872 (`\@makecaption`;
    longtable's :1842-1851 alike) typesets the trial box with `\added`, `\deleted` and `\replaced` `\let` to `\relax`, so
    pdflatex prints the deleted text and both `\replaced` arguments ("Cap ADDCDELC." for `\caption{Cap
    \added{ADDC}\deleted{DELC}.}`); a caption longer than a line applies them, as ours always does. A class quirk
    (meant to stop a second count under `trackchanges`) that depends on the line width; DECLINE (writer and review
    REV_AASREPLACED agree); 1
  - AASEXPLAINPAR — [diagnostics] the class's `\yexplain` is not `\long` (aastex63.cls:6050): `\explain{one\n\ntwo}`
    gives pdflatex 2 `!` ("Paragraph ended before \yexplain was complete") and prints "two"; ours 0 Errors and prints
    nothing. A non-`\long` macro a binding's `RawTeX!` defines reads `\par` in its argument without the Error, where the
    same `\def` in a document errs. Synthetic; 1
  - AASCHANGESPKG — [diagnostics] `\usepackage{changes}` under aastex63 gives pdflatex 7 `!` ("Command \added already
    defined", the class's marks kept: "A ADDW OLDW B." for `\added{ADDW} \deleted{DELW} \replaced{NEWW}{OLDW}`); ours 0
    Errors, changes.sty's definitions win ("A ADDW NEWW B."). Same on main. Synthetic; 1
  - AASTEX7MARKS — [binding] aastex701.cls:12519-12527 and :12540 make `\deleted`, `\replaced` and `\listofchanges`
    an Error followed by `\stop` (`\documentclass[trackchanges]{aastex701}` + `A \deleted{DELW} B.`: pdflatex 2 `!`,
    the page ends at "A"); ours reads `\deleted` and `\replaced` as 6.x does, with 0 Errors (under `trackchanges` in
    aastex631.cls's wording, "(Deleted: DELW)"), and `\listofchanges` prints nothing. The non-tracking `\yadded` gives
    `{#1}`, a group (:12495-12517), ours the bare text. AASTeX 7's own `\added` under `trackchanges` (bold text,
    `[id] text`) is done. Synthetic; 1

## Closes

- AASOLDCLASSMARKS (the four marks are defined only for the AASTeX 6+ classes, `aastex_cls.rs` `aastex6_plus`, which
  counts a paper's own 6+ `aastex.cls` as 6+: 2212.02441, 2309.15027; under emulateapj and AASTeX 5.x a paper's own
  `\newcommand`/`\providecommand` of them stands (except an emulateapj paper shipping a 6.x `aastex.cls`:
  AASEMULATEAPJ6), and an undefined `\added` errs as in pdflatex; guard
  `perfect_kernel_batchaasreplaced::emulateapj_own_edit_marks_stand`)

- AASREPLACED (aas_support_sty.rs's edit marks read with the class's arity, optional `[id]` and non-tracking output;
  the `trackchanges` option sets `\iftrack`; KNOWN_PERL_ERRORS #1436)
