## Rows

v0.8.2:

  - OVERLAYCOPYOPTIONS — [bindings] a copy read after its binding loses the options it gives its base:
    `\LoadClass[twocolumn]{elsart}` in `elsart9.cls` is a repeat of a loaded class, `\if@twocolumn` false, no Warning (0.8.0
    the same). Fix: hand them to the binding as `\PassOptionsToClass` before the route loads it; 1

  - OVERLAYBASETEXT — [bindings] a binding that reads the paper's text to choose a meaning (`shipped_class_text`, about 45
    files) gets the overlay's text on the copy route, not the base's: under `\LoadClass{elsart}` + restated `\address`, `\d` stays
    the dot-under accent where every shipped `elsart.cls` makes it the differential (`elsart_support_sty.rs:50-68`;
    `$\int x\d x$`; 0.8.0 the same). Repro `loader/overlay_of_elsart_keeps_its_differential_red`. Fix: a text that loads the bound
    class stands for the shipped base's own text. No paper seen; 1
  - OVERLAYREWORDS — [bindings] a two-line wrapper that rewords its base (`\LoadClass{elsart}\renewcommand\Elproofname{Beweis}`
    + a new `ack` heading) is a copy by "half of its own names" and the binding's words stay, no Error (0.8.0 the same).
    Repro `loader/overlay_rewording_its_base_red`. Fix to weigh: a copy only where a restated body calls a name nobody
    defines. No paper seen; 1

LONG_TAIL:

  - OVERLAYLEAK — [bindings] a small overlay of a base TeX Live lacks that redefines one of the binding's names among six
    of its own or more stays read as itself and errs: `\LoadClass{elsart}` + `\def\address#1{\real@refstepcounter{address}
    \beg@elem\proc@elem{address}{#1}}` + six `\newcommand`s, 3 Errors, no address (0.8.0: the address, the class's own
    commands undefined). "One name makes a copy" would re-route the 450 or so elsart3 and elsart4 papers. No paper seen; 1
  - OVERLAYKEPTNAMES — [diagnostics] the "keeps LaTeXML's definition" Info lists internal names, `\lx@raw@opt@arg` and
    `\default@ds`, for a copy with `\DeclareOption*` (`state.rs` `note_copy_provides_assignment`; 1412.3469, 1705.10699); 1
  - OVERLAYTREEBASE — [bindings] seven papers whose file loads a base TeX Live has are worse than on 0.8.0, causes not
    read: 1804.10527 (article_custom.cls, `\usetocstyle`), 2602.06348 (jmlrXiv.cls), 2607.03631 (llncsstandalone.cls),
    2611.19505 and 2611.21904 (natbib1.sty, `\NAT@@open`), 1104.2211 (mybeamer2.cls), 1102.4270 (aalongtable.sty); 7

## Notes

- OVERLAYBASE: first bad merge pull request 1491 (OD 1560), whose first test was "it loads the bound file".
- The two other elsart overlays counted worse than 0.8.0 are not: 1109.1007 (elsart4.cls) has 2,152 words against 92 and
  0 Errors, 0909.3592 (elsart3.cls) differs by one word.
- "A year of it" is no verdict on a file that loads its base: `elsart41.cls` (44 papers) is a class of its own by its
  names, 4 of 37.
- A file that defines nothing is judged by the shipped files it loads, the base itself left out: `\LoadClass{elsart}
  \input{elsovl.sty}` with the restated commands in `elsovl.sty` is a copy (3 Errors before, 0 now).
- Matrix (6 ways to load x 5 bases x shipped or not x 5 additions x 4 declarations, and 18 cells of iccv.sty; 1,218
  cells, pdflatex 0 `!` in all): cells with Errors 72 before, none now; bases TeX Live has: XML identical.

- COPYLISTLABELS has one more witness: cond-mat0702510 (`elsart5.cls:742` numbers (i), (ii); ours 1., 2., its text cites "Option iii)").
- An overlay over `IEEEconf` is judged by its names although TeX Live has `IEEEconf.cls`: the binding is `ieeeconf.cls` and
  `tree_file` asks for that spelling (read, not run). A one-line wrapper over an author-modified `elsart.cls` leaves that file's own
  commands undefined, before and after.

## Closes

- OVERLAYBASE — a shipped file that loads the file its binding is for is a class of its own by that alone only where TeX
  Live has the bound file or our binding reads the paper's own (iccv.sty: 2208.04766, 2108.06925 unchanged); else its names
  decide (`own_file::loads_its_base`, by text and by declaration: OD 1560).
  Witnesses cond-mat0605226 (27 Errors to 0, 6 of its 8 contacts back), cond-mat0605515 (23 to 0), cond-mat0609758 (19 to 0); 40
  papers of the run. Guards: the rows of `loader/overlay_restating_a_class_tex_live_lacks`,
  `overlay_restating_a_class_the_paper_ships`, `overlay_declaring_the_class_it_restates`,
  `overlay_that_inputs_the_class_it_restates`, `overlay_with_cr_line_ends_restating_its_base`; controls
  `overlay_that_adds_to_a_class_tex_live_lacks_CONTROL`, `overlay_with_a_year_in_its_name_loads_its_base_CONTROL`,
  `overlay_declaring_another_and_adding_to_its_base_CONTROL`, `overlay_of_latex_names_beside_its_shipped_base_CONTROL`,
  `overlay_of_a_base_its_binding_reads_CONTROL`, `overlay_of_a_base_read_as_requested_CONTROL`;
  the log's verdict `perfect_kernel_batchownfile::an_overlay_of_a_base_tex_live_lacks_is_judged_by_its_names`.
