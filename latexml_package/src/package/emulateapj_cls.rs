use latexml_core::alignment::template::BorderSpec;

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: emulateapj.cls.ltxml — Seems to be equivalent to aastex.
  // Perl `LoadClass('aastex', withoptions => 1)` forwards the current class
  // options; Rust's `load_class_with_options` (latexml_core::binding::content)
  // reads `class_options` from state and passes them through. Previous
  // `load_class("aastex", Vec::new(), ...)` silently dropped the user's
  // `\documentclass[...]{emulateapj}` options before they reached aastex.
  LoadClass!("aastex", withoptions => true);
  // Outside a deluxetable `\tablecomments`/`\tablerefs` print where they stand (emulateapj.cls:1569-1570; 1310.5776,
  // KNOWN_PERL_ERRORS #1345), where AASTeX 5 keeps them for the table's end (deluxetable_sty.rs).
  RawTeX!(r"\lx@deluxe@inplacetrue");
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`), over the AASTeX
  // binding's withdrawn one: emulateapj.cls:334-335 `\textwidth=7.1in`, `\columnsep=0.3125in`, as pdflatex gives it —
  // 513.117pt in two 245.267pt columns, one column under `onecolumn` (:81-82, the later declared of the two;
  // `preprint`, `apjl`, `iop` and the size options alike). `\onecolumngrid` regions follow (revtex4_support_sty.rs).
  declare_panel_page(
    245.26653,
    513.11743,
    last_declared_class_option(&["twocolumn", "onecolumn"]) != Some("onecolumn"),
  )?;
  declare_panel_body_size(10.0);
  RequireResource!("ltx-apj.css");
  // emulateapj.cls loads no emulateapj.sty (the AASTeX 4/5 `\documentstyle[emulateapj]{aastex}` option, not in TeX Live),
  // so its commands are defined here without that file's load (Perl emulateapj.cls.ltxml:26 `RequirePackage('emulateapj')`,
  // KNOWN_PERL_ERRORS #1300): `\@ifpackageloaded{emulateapj}` is false, and the paper's own emulateapj.sty is never
  // read (1305.6912's, truncated: "ran out of input"). epsf is the class's (emulateapj.cls:206).
  RequirePackage!("epsf");
  emulateapj_sty::emulateapj_definitions()?;
  aas_support_sty::define_plots_of_aastex6()?;
  // emulateapj's `\footnotemark[n]` and `\footnotetext[n]` print n itself (emulateapj.cls:558-571 `\@thefnmark{#1}`;
  // in the front matter `\altaffilmark{#1}`/`\altaffiltext{#1}`, :491-494), not the front-matter symbol of the REVTeX
  // class under it (revtex4.cls:5020-5022, the title block's marks the REVTeX binding declares): the title block's marks
  // are the counter's arabic value — `\author{… D. Clowe \footnotemark[2]}` with `\footnotetext[2]{Sloan Fellow}`
  // prints "D. Clowe 2" and "2 Sloan Fellow", one mark (1111.4983). Guard
  // `perfect_kernel_batchfms2a2::emulateapj_title_marks_print_the_given_number`.
  DefMacro!("\\lx@title@thefootnote", "\\@arabic\\c@footnote");
  // emulateapj.cls is a revtex4 class of its own (:165-167 `\LoadClass…{\@revtex@cls}`), not an AASTeX version: it has
  // no AASTeX 6 `\fig` family or `\gridline` (which the aastex binding defines for a 6+ class only, aastex_cls.rs), so a
  // paper's own `\fig` is its own (astro-ph/0503342 `\newcommand{\fig}`; KNOWN_PERL_ERRORS #557). The 5.x
  // `\subsubsubsection`/`\supportfrom` stay, the family's union (user 2026-10-10).
  // A `\fig` the paper defines before `\documentclass` stays its own (1002.3626 astro-ph0511141; 1301.6182's
  // emulateapj-rtx4).
  aastex_cls::restore_fig_family();
  // …nor AASTeX 5.x's `{plate}` (emulateapj.cls defines none; aastex_cls.rs `undefine_plate`).
  aastex_cls::undefine_plate();
  // …and unlocked: a lock on an undefined `\fig` would refuse the paper's own (64f review r3) — the lock emulateapj_sty.rs
  // sets on a `\fig` it found defined, which a 6+ `aastex.cls` the paper ships leaves (aastex_cls.rs).
  assign_value("\\fig:locked", Stored::None, Some(Scope::Global));
  // emulateapj's deluxetable is a longtable opened at the environment's `\begin` (emulateapj.cls:1430-1460, `{table*}`
  // and `{longtable*}` :1464-1495), not AASTeX's table whose data `\startdata#1\enddata` holds (aastex701.cls:11384,
  // deluxetable_sty.rs): `\tablehead` (:1329-1345) sets its heading rows in the table, the rows after it are rows with
  // or without a `\startdata`, which ends the row in progress and makes the rows since the head the (continuation)
  // heading (:1324 `\kill…\endhead`; 1605.03270, 2002.02307), and `\enddata` only ends the last row (:1497
  // `\def\enddata{\\[\lastrowheight@]…}`), so rows after it are rows too and a second one is harmless. Here the data
  // opens at `\tablehead` or `\startdata`, whichever comes first, and closes at the environment's end (with the rule
  // `\tablehead`'s `\endfoot` sets, :1344-1345), so the `\tablecaption`/`\tablewidth` set before them (stored, :1294,
  // :1359) stay out of it as before. Perl's AASTeX table (deluxetable.sty.ltxml:35-43)
  // left a head's `\\ \cline`, the rows of a table without `\startdata`, and the rows after `\enddata` out of the
  // alignment (1411.3719, 1909.11243, 1002.1848, 1902.00588; 1506.07185, 1705.08932: a table ended without `\enddata`;
  // KNOWN_PERL_ERRORS #665, #874). Guard: `perfect_kernel_batch68y::emulateapj_deluxetable_is_open_from_its_head`.
  // emulateapj's mark is text, `\tablenotemark{#1}` (:1424-1427) and `\footnotetext[#1]` outside a table (:1319), not
  // AASTeX's math (aas_support_sty.rs); in the table the notes are kept for its end (:1424-1427 `\DT@p@ftn`), as the
  // `\tablecomments`/`\tablerefs` lists are (:1436-1437, deluxetable_sty.rs), so a row holding only them (after the
  // last `\enddata`) is an empty row, dropped. A `\label` there is the table's (`\@currentlabel`, the caption's), kept
  // for the end too, so it makes no row either.
  DefMacro!("\\tablenotetext{}{}", "\\lx@deluxe@tablenotetext{#1}{#2}");
  DefMacro!("\\lx@eapj@tablenotetext{}{}", r"\g@addto@macro\tblnote@list{\lx@deluxe@tablenotetext{#1}{#2}}");
  DefMacro!("\\lx@eapj@label{}",
    r"\iflx@deluxetable@data\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
{\g@addto@macro\lx@eapj@labels{\lx@eapj@saved@label{#1}}}{\lx@eapj@saved@label{#1}}");
  // The class's `\tablehead`, `\startdata` and `\enddata` are its own, global (:1324, :1329, :1497): a document's
  // redefinition stands (1102.2440's two-argument copy of `\tablehead`), and in a `{longtable}` of the document's own
  // they are its rows too (1810.10130: `\tablehead` is longtable code, :1329-1345), the head ending the row the
  // `\tablecaption` and `\tabletypesize` before it are in (the class's `\kill`).
  RequirePackage!("longtable"); // emulateapj.cls:192 (REVTeX's support has loaded it already)
  RawTeX!(r"\newif\iflx@eapj@deluxetable");
  // A deluxetable begun inside another (left open by a bare `\tablenotemark` taking the `}` that closed it, 1704.06321,
  // or a stray `\[` in a `\colhead`, 1204.1969) is a float in a float: its `{table}` is in the outer one's minipage, so
  // LaTeX's `\@xfloat` finds `\ifinner` and raises `\@parmoderr` "Not in outer par mode" with `\@floatpenalty\z@`
  // (latex.ltx:17440-17441), and `\end@float` (:17501-17505) then never adds the inner box anywhere: pdflatex drops
  // the inner table ("You've lost some text"). Here it is kept, as Perl and 67int17b keep it (its content is the
  // author's): the inner table opens inside the outer's bindings, which stay: the
  // outer's `\label` is already the table's (`\lx@eapj@label`), and saving it again as the original made `\label`
  // call itself for ever (an IfLimit Fatal).
  DefMacro!("\\lx@eapj@begin@deluxetable",
    r"\iflx@eapj@deluxetable\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi{\@parmoderr}
{\lx@eapj@deluxetabletrue\global\lx@deluxetable@datafalse\lx@eapj@head@forget
\let\tablenotetext\lx@eapj@tablenotetext\let\lx@eapj@saved@label\label\let\label\lx@eapj@label\gdef\lx@eapj@labels{}}");
  DefMacro!("\\lx@eapj@open@data",
    r"\iflx@deluxetable@data\expandafter\@gobble\else\expandafter\@firstofone\fi
{\lx@deluxe@print@caption\global\lx@deluxetable@datatrue\bgroup\@deluxetable@bindings\@@deluxetabular\lx@begin@alignment
\hline\hline}");
  DefMacro!("\\lx@eapj@head{}", r"\lx@alignment@begin@heading#1\\\hline\lx@alignment@end@heading");
  // The rows the head ends with (`\noalign`, between rows), and the rows after them that a `\startdata` makes the
  // heading: the `\kill…\endhead` of :1324 (see `\startdata` below).
  DefPrimitive!("\\lx@eapj@head@rows", {
    if let Some(alignment) = lookup_alignment()
      && let Some(data) = alignment.alignment_cell() {
        let rows = data.borrow().rows().len();
        assign_value("lx@eapj@head@rows", Stored::Int(rows as i64), Some(Scope::Global));
      }
  });
  DefPrimitive!("\\lx@eapj@head@forget", {
    assign_value("lx@eapj@head@rows", Stored::None, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@eapj@head@extend", {
    if let Some(Stored::Int(head)) = lookup_value("lx@eapj@head@rows") {
      assign_value("lx@eapj@head@rows", Stored::None, Some(Scope::Global));
      if let Some(alignment) = lookup_alignment()
        && let Some(data) = alignment.alignment_cell() {
          let mut al = data.borrow_mut();
          // The rows since the head, without the last: the pseudo-row of this `\noalign`, the current row. They go
          // back in place, so the row indices stay.
          let mut rows = Vec::new();
          while al.rows().len() > head as usize && let Some(row) = al.remove_row() {
            rows.push(row);
          }
          rows.reverse();
          let last = rows.len().saturating_sub(1);
          for row in rows.iter_mut().take(last) {
            // A row with content is a heading row; an empty one (the `\\` after the head) and a rule between them
            // (`\cline`) are on the first page in no TeX table (a continuation head is not), so they are emptied
            // into pseudo-rows without rules, which the alignment's normalization drops.
            let empty = row.is_pseudo()
              || row.get_columns().iter().all(|col| col.boxes.as_ref().is_none_or(Digested::is_skippable));
            for col in row.get_columns_mut() {
              if empty {
                col.border.clear();
                col.boxes = None;
              } else {
                col.thead_in_column = true;
              }
            }
            if empty {
              row.set_pseudo();
            }
          }
          // With heading rows promoted, the head's own rule (`#1\\\hline`, a pseudo-row ending the head) goes under
          // the last of them, above the first data row, where TeX's first page has it (the promoted rows are not on
          // it; 1605.03270 Table 1, OD #663): it moves to the last row, this `\noalign`'s, whose rules the
          // normalization gives the next row.
          let promoted = rows[..last].iter().any(|row| !row.is_pseudo());
          if promoted && let Some(current) = rows.last_mut() {
            let mut rules = Vec::new();
            while al.rows().back().is_some_and(|row| row.is_pseudo()) && let Some(mut rule) = al.remove_row() {
              for (col, target) in rule.get_columns_mut().iter_mut().zip(current.get_columns_mut().iter_mut()) {
                let top: String = col.border.chars().filter(|c| matches!(c, 't' | 'T')).collect();
                target.add_border(
                  &top,
                  col.border_color_at(BorderSpec::Top),
                  col.border_dashed_at(BorderSpec::Top),
                );
                col.border.retain(|c| !matches!(c, 't' | 'T'));
              }
              rules.push(rule);
            }
            rules.reverse();
            al.append_rows(rules);
          }
          al.append_rows(rows);
        }
    }
  });
  DefMacro!("\\tablehead{}",
    r"\iflx@eapj@deluxetable\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
{\lx@eapj@open@data\lx@eapj@head{#1}\noalign{\lx@eapj@head@rows}}
{\ifx\kill\lx@longtable@kill\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
  {\crcr\lx@eapj@head{#1}}{\def\@deluxetable@header{\lx@eapj@head{#1}}}}");
  // `\startdata` (:1324) is `\kill\caption{…}\endhead\hline\endfoot` in every table (`\tablehead`'s
  // `\@table@not@headedfalse` is set in the cell its own `\kill` ends, so the switch is back to true): it ends the row
  // in progress, and the rows since the head become the table's (continuation) heading. Here it opens the data of a
  // table without a head, and after a head ends the row in progress — kept, it is the author's second head line
  // (1605.03270 `\tablehead{…}\\ \colhead{} & \colhead{Name} & …` with no `\\`; TeX measures it and prints it on no
  // page) — and makes the rows since the head heading rows, without the empty ones (2002.02307). Guard:
  // `perfect_kernel_batch68y::emulateapj_startdata_ends_the_head`.
  DefMacro!("\\startdata", r"\iflx@eapj@deluxetable\expandafter\lx@eapj@startdata\fi");
  DefMacro!("\\lx@eapj@startdata",
    r"\iflx@deluxetable@data\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
{\crcr\noalign{\lx@eapj@head@extend}}{\lx@eapj@open@data}");
  // `\tablecaption` (:1294) stores the caption (`\gdef\@tablecaption`, never emptied) and the head prints the store,
  // numbered, empty or not: `\tablehead`'s and `\startdata`'s `\caption{\\ \@tablecaption}` (:1325, :1333; 1010.4329's
  // copy :1217-1218/:1249/:1257), here where the data opens (`\lx@eapj@open@data`, deluxetable_sty.rs
  // `\lx@deluxe@print@caption`), before the tabular, so a table without a caption of its own prints the last one again,
  // as pdflatex (OXIDIZED_DESIGN_DIVERGENCES #740). One given in the data, after the head, is stored for the next table
  // and kept for this table's end, unnumbered — the table's numbered caption when the head printed an empty store
  // (OXIDIZED_DESIGN_DIVERGENCES #664; e2: `\tablehead{…}` `\tablecaption{…\label{t1}}`; 1104.2619). In a `{longtable}` of the document's own the `\tablehead` prints it too, numbered
  // (1810.10130), while the longtable has no caption.
  DefMacro!("\\lx@deluxe@longtable@caption{}", r"\gdef\lx@deluxe@caption{#1}\caption{#1}");
  // (its `\crcr` in a macro: in the text `\iflx@deluxetable@data` skips it would end a longtable's cell, tex.web §342;
  // the copies papers ship have `\def\enddata{\relax}`; 1405.7003, 1204.0028)
  DefMacro!("\\lx@eapj@enddata", r"\crcr");
  DefMacro!("\\enddata", r"\iflx@deluxetable@data\expandafter\lx@eapj@enddata\fi");
  DefMacro!("\\lx@eapj@end@deluxetable",
    r"\iflx@deluxetable@data\expandafter\@firstofone\else\expandafter\@gobble\fi
{\crcr\hline\global\lx@deluxetable@datafalse\lx@end@alignment\@end@deluxetabular\egroup}\lx@eapj@labels
\lx@deluxe@pending@caption\spew@tblnotes");
  DefMacro!("\\deluxetable{}",
    r"\set@deluxetable@template{#1}\def\@deluxetable@header{}\lx@eapj@begin@deluxetable\lx@deluxe@begin{table}");
  DefMacro!(T_CS!("\\deluxetable*"), "{}",
    r"\set@deluxetable@template{#1}\def\@deluxetable@header{}\lx@eapj@begin@deluxetable\lx@deluxe@begin{table*}");
  DefMacro!("\\enddeluxetable", r"\lx@eapj@end@deluxetable\end{table}");
  DefMacro!(T_CS!("\\enddeluxetable*"), None, r"\lx@eapj@end@deluxetable\end{table*}");
  // emulateapj loads REVTeX 4.1 when it is installed (emulateapj.cls:76-78, :151-167; copies since 11/10/2009, 1601.00007's
  // too), whose `\email`/`\homepage` set the address with `\href`, in the current font (revtex4-1.cls:1959-1961,
  // 2383-2391): roman, as pdflatex prints them (CMR8, also under `[revtex4]`), not AASTeX 5.x's `\tt` or REVTeX 4.0's
  // `\url` that the aastex binding it loads installs. The `_` is kept (user ruling 2026-10-11).
  DefMacro!("\\email[]{}", "\\lx@add@email{\\lx@address@textfont{#2}}");
  DefMacro!("\\homepage[Default:\\lx@contact@url@name] Semiverbatim", "\\lx@add@url[name={#1}]{\\lx@address@textfont{#2}}");
  // emulateapj.cls's `{appendix}` (TL 2025, :744-797; its begin code is the `\appendix` a paper calls): the
  // sections "A", the equations "A1" (aastex's `\lx@begin@appendix`, aas_support_sty.rs), and with `[appendixfloats]` (:128-131)
  // the figures and tables numbered within each appendix, "A1" (zeroed by each appendix section, :785), the running
  // numbers restored at the environment's end (:791-795). The copies without the option number them as their own
  // appendix code does, so the paper's copy decides: those that zero the counters (an uncommented
  // `\setcounter{figure}{0}`: 11/26/04 to 08/13/06, three of four 6/22/04 copies and one of 01/26/10, 17 of 98 census
  // copies; 0704.2079, 0801.1670, 2008.05143) number them "A1", "B1" always; those that do not (05/14/03 to
  // 06/22/04, most 6/22/04 copies zeroing; 16 census copies: 0803.1491, 0709.1471, astro-ph0508218) put the
  // letter before the running number, "A2", "B3", with no reset (pdflatex with 0709.1471's copy). Perl's emulateapj
  // binding leaves the figures and tables in the running numbers (2609.30392: figures 19, 20 where the PDF prints B1,
  // C1): KNOWN_PERL_ERRORS #1098. Guards `perfect_kernel_batch78q::{appendix_counters_emulateapj_appendixfloats,
  // appendix_counters_follow_the_paper_s_copy}`.
  RawTeX!(r"\newif\if@number@appendix@floats\@ifclasswith{emulateapj}{appendixfloats}{\@number@appendix@floatstrue}{}
\newif\if@letter@appendix@floats\newcounter{remember@figure@num}\newcounter{remember@table@num}");
  if let Some(text) = crate::shipped_class::shipped_class_text("emulateapj")?
    .filter(|text| !crate::shipped_class::class_code_contains(text, "appendixfloats"))
  {
    if crate::shipped_class::class_code_contains(&text, "\\setcounter{figure}{0}") {
      RawTeX!(r"\@number@appendix@floatstrue");
    } else {
      RawTeX!(r"\@letter@appendix@floatstrue");
    }
  }
  // `{references}` ends with `\onecolumngrid` (emulateapj.cls:818), which ours does not: no column is known after it
  // (astro-ph0506086, 1605.00665; guard `perfect_kernel_batchcolknown::a_revtex_page_not_tracked_states_no_column`).
  RawTeX!(r"\let\lx@eapj@endreferences\endreferences
\def\endreferences{\lx@eapj@endreferences\iflx@page@twocolumn\lx@column@untracked\fi}");
  // (a two-column page turns to one here unless `twocolappendix`, emulateapj.cls:751-754: 1402.2686, 1210.1850)
  RawTeX!(r"\@ifclasswith{emulateapj}{twocolappendix}{\let\lx@eapj@appendix@column\relax}{\let\lx@eapj@appendix@column\lx@panel@page@onecolumn}
\def\appendix{\iflx@page@twocolumn\lx@eapj@appendix@column\fi\lx@begin@appendix\setcounter{section}{0}\setcounter{subsection}{0}\setcounter{equation}{0}%
  \setcounter{remember@figure@num}{\c@figure}\setcounter{remember@table@num}{\c@table}\def\thesection{\Alph{section}}%
  \if@number@appendix@floats\setcounter{figure}{0}\setcounter{table}{0}%
  \def\thefigure{\thesection\@arabic\c@figure}\def\thetable{\thesection\@arabic\c@table}%
  \@addtoreset{figure}{section}\@addtoreset{table}{section}\fi
  \if@letter@appendix@floats\def\thefigure{\thesection\@arabic\c@figure}\def\thetable{\thesection\@arabic\c@table}\fi}
\def\endappendix{\if@number@appendix@floats
  \setcounter{figure}{\c@remember@figure@num}\setcounter{table}{\c@remember@table@num}\fi}");
});
