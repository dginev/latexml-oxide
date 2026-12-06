## Notes

- CREFLABELPAGE: our `\label` under cleveref is the binding's (cleveref_sty.rs, as Perl cleveref.sty.ltxml:20-30), so
  cleveref's own (cleveref.sty:66-80), which recomputes `\cref@result` for `page`, never runs:
  in section 2, `\subsection{S}\label{s}\xdef\p{\cref@result}` gives `[2]`, pdflatex `[]` (repro
  `cleveref_prefix_article_sections_equation`, L).
- REFSTEPARG: the kernel's steps pass the counter's name where latex.ltx passes the step's own argument, so cleveref's
  `\@tempa` (and `\cref@currentlabel`'s type) is `figure`, `enumii`, `thm` where pdflatex's `\meaning\@tempa` shows
  `\@captype`, `\@listctr`, `\@oparg{…}`; the prefixes agree (repros `cleveref_prefix_report_floats_theorem`,
  `cleveref_prefix_enumerate_levels`, `cleveref_prefix_subfigure`). Visible in the type: an aliascnt sibling
  (`\newaliascnt{lem}{thm}`) has `[lem]` in pdflatex, `[thm]` in ours (a `\newtheorem{prop}[thm]` is `[thm]` in both);
  base the same, and our `\cref` does not read it.
- CREFRESULTHYPER: with hyperref, `\cref@result` read inside a theorem body is `[1]` in ours and `[]` in pdflatex, which
  overwrites it before that point; the aux prefixes agree (scratch state, as CREFLABELPAGE).
- LISTCTRCAT: `\@listctr` and `\@enumctr` (dialect.rs `begin_itemize`) are other characters; latex.ltx makes
  `\@listctr` the `\usecounter` argument (`\@enumctr` for an enumerate, :16048, :16061) and `\@enumctr` `enum` in
  letters with an other-character roman numeral (:16057); no `\ifx` reader found.
- PHANTOMSUBLABEL: `\phantomsubcaption\label{sb}` in a figure: `\cref{sb}` gives "fig. 1", pdflatex "fig. 1b" (the
  label takes the figure, not the sub-float; base the same; repro `cleveref_prefix_phantomsubcaption`).
- CREFSORTCOMPRESS (row) can now read the prefixes: `\cref@currentlabel` carries pdflatex's for kernel steps.

- REFSTEPAT: a counter name with `@` (`\newcounter{my@c}[section]`) misses its `\cl@` list on a direct `\refstepcounter`
  from `\makeatletter` code: the items and step names make `@` other where TeX keeps the source's catcodes (base same).

## Closes

- REFSTEPCAT: the kernel's steps (`ref_step_counter_planned`, `\lx@refstepcounter`, `\lx@stepcounter@within`,
  `step_float_counter`, `\phantomsubcaption`) hand on the counter's name in letters (guard
  `perfect_kernel_batchrefstepcat::kernel_steps_pass_the_counter_name_in_letters`; the `cleveref_prefix_*` rows pinned
  to pdflatex in `perfect_kernel_batchcrefprefix`); replaces note CREFPREFIX-CAT.
