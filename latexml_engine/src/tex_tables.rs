//! TeX Tables
//!
//! Core TeX Implementation for LaTeXML

use std::{
  cell::{RefCell, RefMut},
  collections::VecDeque,
  ops::Range,
};

use latexml_core::{
  alignment::{
    AlignmentSteps, EndedRow, HALIGN_CELLS, MULTICOLUMN_OMITS, RowGlue, RowsFrame,
    holds_preserved_box, is_column_rule_token, is_fill, read_alignment_template,
    template::TemplateConfig,
  },
  common::font::{self, delimiter, vlist::InterlineSkips},
};

use crate::prelude::*;

mod cell_end;
mod row_boxes;
pub(crate) use row_boxes::row_boxes;

/// Whether an `\omit`ted cell of `alignment` is boxed as text (tex.web §789: `\omit` drops the u/v template, so the
/// cell is restricted horizontal): where the cells' math is their template's `$`, an amsmath alignment
/// (`template_math`, amsmath_sty.rs) or an `array` (`math_cells_template`, latex.ltx `\@arrayclassz`
/// `$\relax\@sharp$`, sect10.rs `math_array_bindings`).
fn omit_cell_is_text(alignment: &Alignment) -> bool {
  ["template_math", "math_cells_template"].iter().any(|key| {
    matches!(
      alignment.get_property(key).as_deref(),
      Some(Stored::Bool(true))
    )
  })
}

/// The alignment property of an alignment set without `\halign` in TeX: latex.ltx's `tabbing` builds each line from
/// boxes (`\@startline`, `\@stopline`, `\@addfield`) and never executes `\halign`, so a document's `\halign` macro
/// does not run for it (`run_halign_redefinition_prelude`). Every other alignment `\lx@begin@alignment` starts reaches
/// `\halign` in TeX.
pub const ALIGNMENT_WITHOUT_HALIGN: &str = "without_halign";

/// Material a document's `\halign` macro typesets before the primitive is an error in a display alignment
/// (`run_halign_redefinition_prelude`).
pub use latexml_core::alignment::ALIGNMENT_IS_DISPLAY;

/// Whether `token` means the `\halign` primitive, under whatever name a package saved it (cryptocode.sty:950
/// `\let\@pc@halign\halign`): a constructor declared `halign_primitive`, the primitive itself or a binding's stand-in
/// that takes its place — in a pgf picture's own body its SVG matrix `\lxSVG@halign` (`\lxSVG@installcommands` lets
/// `\halign` to it, pgfsys_latexml_def.rs; Perl pgfsys-latexml.def L59). A pseudocode in a TikZ node saves the primitive:
/// the node's text has it back (`\lxSVG@uninstallcommands`; witness 2107.05054).
fn means_halign_primitive(token: &Token) -> bool {
  with_meaning(
    token,
    |meaning| matches!(meaning, Some(Stored::Constructor(c)) if c.halign_primitive),
  )
}

/// Whether the alignment being started (its bindings ran before `\lx@begin@alignment`) carries the boolean `key`.
fn alignment_property(key: &str) -> bool {
  lookup_alignment().is_some_and(|alignment| {
    alignment.alignment_cell().is_some_and(|cell| {
      matches!(
        cell.borrow().get_property(key).as_deref(),
        Some(Stored::Bool(true))
      )
    })
  })
}

/// Run a document's `\halign` redefinition where an alignment the binding builds would reach `\halign` in TeX: the
/// `before_digest` of `\lx@begin@alignment`, whose boxes go before the alignment.
///
/// amsmath's alignment environments and every `\ialign`-based one (latex.ltx `\@array`, plain `\ialign` =
/// `\everycr{}\tabskip\z@skip\halign`, `\eqalign`, `\matrix`, `\oalign`, longtable, eqnarray, amscd, blkarray,
/// IEEEtrantools) execute the token `\halign`, so in TeX a macro `\halign` runs first and the primitive it ends with
/// starts the alignment. Our bindings build those alignments in Rust (`\lx@begin@alignment`), so the macro's
/// expansion is digested here, in the group the alignment starts in (TeX's: its definitions last as long), and its
/// final primitive is the alignment already being built. `tabbing` never reaches `\halign`
/// ([`ALIGNMENT_WITHOUT_HALIGN`]). Only the conservative shape is run: a parameterless macro whose expansion ends with
/// the primitive (under any name); one that never reaches it, reaches it only through another macro, or reaches it
/// mid-expansion is not run at all.
///
/// Material the expansion typesets precedes the alignment, as on TeX's list. In display math TeX errs instead ("Improper
/// \halign inside $$'s", tex.web §774) and deletes it: there it is a Warning and dropped.
///
/// cryptocode.sty:950-957 (and its `mode=text` branch :760-770) redefines `\halign` inside `\pseudocode` to bind
/// `\@pc@lb` to the alignment's `\\` and `\\` to its line-numbering wrapper: without the prelude every line after the
/// first lost its number and `mode=text` erred `undefined:\@pc@lb` (witnesses 1804.05141, 2106.03626, 2107.06049,
/// 2108.04600, 2202.07253, 2410.11134). Repro kernel-alignment/cryptocode_halign_redefinition_numbers_lines; guards
/// `perfect_kernel_batch76a`. OXIDIZED_DESIGN_DIVERGENCES #760.
fn run_halign_redefinition_prelude() -> Result<Vec<Digested>> {
  let halign = T_CS!("\\halign");
  let Some(Stored::Expandable(defn)) = lookup_meaning(&halign) else {
    return Ok(Vec::new());
  };
  if defn.get_num_args() != 0 || !matches!(defn.get_expansion(), Some(ExpansionBody::Tokens(_))) {
    return Ok(Vec::new());
  }
  if alignment_property(ALIGNMENT_WITHOUT_HALIGN) {
    return Ok(Vec::new());
  }
  let mut expansion = defn.invoke(false)?.unlist();
  while expansion
    .last()
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    expansion.pop();
  }
  match expansion.pop() {
    Some(last) if means_halign_primitive(&last) => {},
    _ => return Ok(Vec::new()),
  }
  if expansion.iter().any(means_halign_primitive) {
    return Ok(Vec::new());
  }
  let material = digest(Tokens::new(expansion))?;
  if material.is_skippable() {
    return Ok(Vec::new());
  }
  if alignment_property(ALIGNMENT_IS_DISPLAY) {
    Warn!(
      "unexpected",
      "\\halign",
      format!(
        "Improper \\halign inside $$'s: the redefined \\halign typeset material before its display alignment, which \
         is deleted: {}",
        material.untex().unwrap_or_default()
      )
    );
    return Ok(Vec::new());
  }
  Ok(vec![material])
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Tables Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  //----------------------------------------------------------------------
  DefParameterType!(AlignmentTemplate, sub[_inner, _extra] {
    read_alignment_template()
  });

  // This is where ALL alignments start & finish
  // This creates the object representing the entire alignment!
  // NOTE: Perl does NOT have SkipSpaces here. Adding it causes handle_template
  // to fire for the outer alignment during parameter parsing, corrupting the token stream
  // when \begin{aligned} is nested inside \begin{align}.
  DefConstructor!("\\lx@begin@alignment", "#alignment",
    reversion => sub[whatsit,_args] {
      match whatsit.get_property("alignment").as_deref() { Some(Stored::Digested(alignment)) => {
        if let DigestedData::Alignment(data) = alignment.data() {
          // Use try_borrow: nested array inside a delimited expression
          // (e.g. `\left( \begin{array}{ccc} ... \end{array} \right)`)
          // can call this reversion while the alignment data is still
          // mutably borrowed by an enclosing handler. Panicking on a
          // RefCell conflict crashes the whole paper (~32 wp5 papers).
          // Fall back to empty tokens — reversion is only used for `tex=`
          // attribute serialization, so a missing reversion just yields
          // an empty tex attribute, not a broken document.
          // Witness 2111.11149.
          match data.try_borrow() {
            Ok(d) => d.revert(),
            Err(_) => Ok(Tokens!()),
          }
        } else {
          Ok(Tokens!())
        }
      } _ => {
        Ok(Tokens!())
      }}},
    sizer => "#alignment",
    before_digest => sub { run_halign_redefinition_prelude() },
    after_digest => sub[whatsit] {
      bgroup();
      // the `\everycr{}` of the `\ialign` the LaTeX/plain macro this alignment stands for starts with (latex.ltx:631,
      // `\@array` :16573; plain.tex `\ialign`), in the alignment's group: an `\halign` nested in a cell finds it
      // empty (repro kernel-alignment/everycr_cleared_in_a_bound_alignment, the rev78b review's finding 2)
      AssignRegister!("\\lx@frozen@everycr", RegisterValue::Tokens(Tokens!()));
      if let Some(alignment) = lookup_alignment() {
        // latex.ltx:16580 `\@array`: `\lineskip\z@skip \baselineskip\z@skip` in the alignment's own group, for
        // a LaTeX table's body (array.sty:231-232, longtable.sty:191 alike; its bindings mark the alignment
        // `zero_interline` after reading the strut, plain `\halign` keeps them). A p cell, `\parbox` and minipage
        // restore them (`\@arrayparboxrestore`, :16272-16287). colortbl's `\ifdim\baselineskip=\z@\noalign\fi{`
        // (colortbl.sty:158, :163; tabu.sty:2159) tells the space between rows and an l/c/r cell from a p cell or the
        // text outside by it. Repro kernel-alignment/colortbl_noalign_idiom.
        let zero_interline = alignment.alignment_cell().is_some_and(|cell| {
          matches!(cell.borrow().get_property("zero_interline").as_deref(), Some(Stored::Bool(true)))
        });
        if zero_interline {
          AssignRegister!("\\lineskip", Glue::default().into());
          AssignRegister!("\\baselineskip", Glue::default().into());
          if let Some(cell) = alignment.alignment_cell() {
            set_arstrutbox(cell.borrow().row_glue.strut);
          }
        }
        whatsit.set_property("alignment", Stored::Digested(alignment));
        digest_alignment_body(whatsit, false)?;
      }
      egroup()?;
    }
  );

  // Seems odd to need both end markers here...
  DefMacro!("\\lx@end@alignment", r"\lx@hidden@crcr\lx@close@alignment");
  // Perl TeX_Tables.pool.ltxml:45 `sub { }`: returns nothing, so no box reverts to the name.
  DefPrimitive!("\\lx@close@alignment", {});

  // & gives an error except within the right context
  // (which should redefine it!)
  // In the cascade of a misplaced `\noalign`/`\omit`/`\span` it is a Warning: Perl lets `&` to `\relax` there
  // (TeX_Tables.pool:120-135), see `report_misplaced_alignment` (astro-ph0407419, a pasj00 table read outside any
  // alignment). Decided where it is digested, reported where it is constructed (Perl's construction-time error).
  DefConstructor!("&", sub[_document, _args, props] {
    if props.get("misplaced_cascade").is_some() {
      Warn!("unexpected", "&", "Stray alignment \"&\" (in the cascade of a misplaced alignment command above)");
    } else {
      Error!("unexpected", "&", "Stray alignment \"&\"");
    }
  },
  after_digest => sub[whatsit] {
    if lookup_bool(MISPLACED_ALIGNMENT) {
      whatsit.set_property("misplaced_cascade", Stored::Bool(true));
    }
    Ok(Vec::new())
  });

  Tag!("ltx:td", after_close => sub[doc, node] { doc.trim_node_whitespace(node)?; });

  //----------------------------------------------------------------------
  // Primitive column types;
  // This is really LaTeX, but the mechanisms are used behind-the-scenes here, too.
  DefColumnType!("|", {
    with_building_template(|template| {
      template.add_between_column(vec![T_CS!("\\vrule"), T_CS!("\\relax")])
    });
  });
  // Perl: l/c/r column types do NOT set `align` explicitly.
  // Alignment is derived from \hfil fills during extractAlignmentColumn:
  //   \hfil after  → left,  \hfil before+after → center,  \hfil before → right
  fn text_column(template: &mut Template, fill_before: bool, fill_after: bool) {
    let fill = |wanted: bool| wanted.then(|| Tokens!(T_CS!("\\hfil")));
    template.add_column(Cell {
      before: fill(fill_before),
      after: fill(fill_after),
      ..Cell::default()
    })
  }
  DefColumnType!("l", {
    with_building_template(|template| text_column(template, false, true));
  });
  DefColumnType!("c", {
    with_building_template(|template| text_column(template, true, true));
  });
  DefColumnType!("r", {
    with_building_template(|template| text_column(template, true, false));
  });

  // Perl TeX_Tables L69-74: p{Dimension} builds the cell as a *VBox* via
  // `\lx@tabular@p t {width} { … }` → `<ltx:inline-block>` (VBoxContents, digested
  // in internal_vertical mode), so text auto-opens `<p>` and block content (lists,
  // etc.) nests directly. Replaces the earlier Rust `\vtop{\hbox to <w>\relax{…}}`
  // divergence whose `\hbox`-opened `ltx:p` cell-container (with `_noautoclose`)
  // rejected block content (1510.07685: `\begin{itemize}` in a `p{}` cell →
  // malformed `<ltx:itemize> isn't allowed in <ltx:p>`). The `\hsize`-aware vbox
  // paragraph wrap (box-model fix `7545e07fd6`) now sizes these cells correctly,
  // so this faithful form no longer mis-sizes (was the blocker on 1610.00974).
  // before => Tokens(\lx@tabular@p, T_LETTER('t'), {, <width>, }, {); after => }
  // The width stays tokens until a cell of the column is typeset, as in TeX: the preamble keeps `\@startpbox{#1}` and
  // the cell runs its `\setlength\hsize{#1}` (latex.ltx:16755; array.sty:189-191, :387-389). Perl reads a Dimension
  // here (TeX_Tables.pool.ltxml:69-74), so a width that does not scan erred even in a column no row reaches
  // (2606.15832: `{|cc|ccc|c|p|}`, 6 cells per row; pdflatex clean). OXIDIZED_DESIGN_DIVERGENCES #437.
  DefColumnType!("p{}", sub[(width)] {
    let mut before = vec![T_CS!("\\lx@tabular@p"), T_LETTER!("t"), T_BEGIN!()];
    before.extend(width.unlist());
    before.push(T_END!());
    before.push(T_BEGIN!());
    with_building_template(|template| template.add_column(Cell {
      before: Some(Tokens::new(before)),
      after: Some(Tokens!(T_END!())),
      align: Some(Align::Justify),
      vattach: Some("top".to_string()),
      ..Cell::default()}));
  });

  // Perl TeX_Tables L76-80: the paragraph cell as a *VBox* (a real paragraph) emitting `width=` on an
  // `<ltx:inline-block>`. Every `p{}` cell takes it, a `\multicolumn` over a `p{}` column too (`\lx@alignment@multicolumn`
  // splices it as Perl does; the earlier `\vtop{\hbox to <w>…}` form and its multicolumn-only rewrite are gone,
  // 1610.00974).
  // The interline values a vertical box's lines are set with (latex.ltx:16284-16286, the part of
  // `\\@arrayparboxrestore` that `\\@array`'s zero `\\lineskip`/`\\baselineskip` concerns, `\\lx@begin@alignment`):
  // a p cell (`\\@startpbox`, :16755), tabularx's X and tabulary's columns, `\\parbox` and minipage set them back. So
  // does `\\everypar{}` (:16279) here, `\\parbox`'s and minipage's: an enclosing paragraph's `\\everypar` stays out of
  // the box (`perfect_kernel_batchm3::a_box_restore_clears_everypar`).
  // Repro kernel-alignment/colortbl_noalign_idiom. And `\let\par\@@par` (:16275) over a longtable's empty `\par`.
  DefPrimitive!("\\lx@array@keeps@interline", {
    assign_value("lx@array@keeps@interline", Stored::Bool(true), None);
  });
  DefMacro!(
    "\\lx@restore@interline",
    "\\ifx\\par\\@empty\\let\\par\\@@par\\fi\\lineskip\\normallineskip\\lineskiplimit\\normallineskiplimit\\baselineskip\\normalbaselineskip"
  );
  // `\\@arrayparboxrestore`'s `\\linewidth\\hsize`, `\\@totalleftmargin\\z@`, `\\parindent\\z@` and `\\parskip\\z@skip`
  // (latex.ltx:16278-16281): `width=\\linewidth` in the cell is the column's (issue 778; Perl sets `\\hsize` alone,
  // TeX_Tables.pool.ltxml:76), a list's `\\parsep` not its paragraphs' skip. m and b cells too (array_sty.rs).
  // Repro kernel-alignment/paragraph_cell_linewidth_is_the_column_width.
  DefMacro!(
    "\\lx@tabular@p{}{}",
    "\\setlength\\hsize{#2}\\linewidth\\hsize\\@totalleftmargin\\z@\\parindent\\z@\\parskip\\z@skip\\everypar{}\
      \\lx@restore@interline\\lx@tabular@p@{#1}{\\the\\hsize}"
  );
  DefConstructor!("\\lx@tabular@p@ Position {Dimension} VBoxContents",
  sub[document, args, props] {
    let body = args[2].as_ref().unwrap();
    if body.is_empty()? { return Ok(()); }
    let mut attr = string_map!();
    if let Some(w) = props.get("width") { attr.insert("width".to_string(), w.to_string()); }
    if let Some(v) = props.get("vattach") { attr.insert("vattach".to_string(), v.to_string()); }
    insert_block(document, body, attr)?;
  },
  sizer => sub[whatsit] { paragraph_cell_size(whatsit) }, reversion => "#3",
  properties => sub[args] {
    let attachment = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let width = args[1].as_ref().map(|w| w.to_attribute()).unwrap_or_default();
    Ok(stored_map!("width" => width, "vattach" => translate_attachment(&attachment)))
  },
  // The cell's paragraph box, which a row span may cover when it is empty (`Digested::is_empty_paragraph_cell`,
  // alignment/normalize.rs): Perl's `isSkippable` (Alignment.pm:513-517) cannot look into this constructor, so a
  // `\multirow` above an empty p cell was truncated to one row ("covers non-empty cells"; KNOWN_PERL_ERRORS #1015;
  // witnesses 2602.22000 A1.T3/T4, 2605.23257). Otherwise the empty p cell stays the content it is in Perl (its
  // `align`, an all-empty row kept). Guard `perfect_kernel_batch78a::multirow_in_a_paragraph_column_spans_its_rows`.
  after_digest => sub[whatsit] {
    whatsit.set_property("paragraph_cell_body", whatsit.get_arg(3).cloned());
    if let Some(alignment) = lookup_alignment()
      && let Some(alignment) = alignment.alignment_cell()
    {
      let (height, depth) = alignment.borrow().row_glue.strut;
      whatsit.set_property("strut_height", Stored::Dimension(Dimension::new(height)));
      whatsit.set_property("strut_depth", Stored::Dimension(Dimension::new(depth)));
    }
  });

  DefColumnType!("*{Number}{}", sub[(n,pattern)] {
    let mut tks = Vec::new();
    for _ in 1 ..= n.value_of() {
      tks.extend_from_slice(pattern.unlist_ref());
    }
    tks
  });

  // Perl TeX_Tables L81-86: @{} disables intercolumn before and after
  DefColumnType!("@{}", sub[(filler)] {
    with_building_template(|template| {
      let t = template;
      t.disable_intercolumn();
      t.add_between_column(filler.unlist());
      t.disable_intercolumn();
    }); });

  //======================================================================
  // Table Line endings
  //----------------------------------------------------------------------
  // \cr               c  is a visible command which ends one row in a table.
  // \crcr             c  is an alternate to \cr.
  // \everycr          pt holds tokens inserted after every \cr or nonredundent \crcr.
  //\tabskip          pg is optional glue put between columns in a table.
  DefConstructor!("\\cr", "\n");
  DefConstructor!("\\crcr", "\n");
  // tex.web §339 `frozen_cr`: the `\cr` TeX inserts when a file ends inside an alignment's preamble, whatever
  // `\cr` means by then (gullet.rs `recover_at_file_end`).
  Let!("\\lx@frozen@cr", "\\cr");
  // These are useful for reversion of higher-level macros that use alignment
  // internally, but don't use explicit &,\cr in the user markup
  DefConstructor!("\\lx@hidden@cr",    "\n", alias => "");
  DefConstructor!("\\lx@hidden@crcr",  "\n", alias => "");
  DefConstructor!("\\lx@hidden@align", "",   alias => "");

  DefRegister!("\\everycr", Tokens!());
  // tex.web §774/§799 `begin_token_list(every_cr, …)`: the alignment inserts the `\everycr` slot, whatever the name
  // `\everycr` means by then — tabu.sty:1362 `\let\everycr\tabu@noeverycr` (a macro) around its `\ialign`, colortbl.sty
  // :116-117 `\let\CT@everycr\everycr \newtoks\everycr`. [`insert_everycr`] reads this name.
  Let!("\\lx@frozen@everycr", "\\everycr");
  DefRegister!("\\tabskip", Glue!("0"));

  //======================================================================
  // Aligment exceptions
  //----------------------------------------------------------------------
  // \noalign          c  inserts vertical mode material after a \cr in a table.
  // \omit             c  is used in the body of a table to change an entry's template from the one
  // in the preamble. \span             c  combines adjacent entries in a table into a single
  // entry.
  // A misplaced `\noalign` is tex.web §1126 `any_mode(no_align)` → §1129 `no_align_error`: report "Misplaced
  // \noalign" and carry on ("I'll ignore this case"). No meaning changes; the `{…}` (or `\bgroup…\egroup`) that
  // follows is an ordinary group, its material typeset where it stands (pdflatex: `Text \noalign{visible words}
  // end.` reads "Text visible words end."). The group's first token is `\lx@noalign@misplaced@mark`, so inside that
  // body no rule marker borders a row (`alignment_to_rule`: TeX's `\hrule` in a cell errors and draws nothing; a
  // stray `\hline`/`\cline` used to stack `border="bbbb…"`, 2306.10087, 2511.12320); the real `{` primitive opens
  // the group, so math `tex=` keeps its braces (`a{b+c}d`). Perl TeX_Tables.pool:120-127 opens a `bgroup` it never
  // closes with `\let`s of `&`/`\noalign`/`\omit`/`\span` to `\relax` inside, silencing every later misplaced
  // `\noalign`/`\omit`/`\span` until that group ends (KPE #191's `\omit`/`\span` case). Dead end: consuming the body
  // unread (to keep a `bgroup` balanced, REG-1 / math0403005) dropped its text. Guards:
  // `perfect_kernel_batch65::{misplaced_noalign_leaves_span_alone, misplaced_noalign_body_is_typeset,
  // stray_hline_in_a_paragraph_is_one_error, misplaced_commands_are_each_reported,
  // misplaced_hline_in_a_cell_draws_no_rule, misplaced_noalign_in_math_keeps_its_braces}`.
  DefPrimitive!("\\noalign", {
    report_misplaced_alignment("\\noalign")?;
    // Spaces before the group are typeset as they come. §1129 reads nothing more: the brace is opened on the next
    // `main_control` pass (§1063 `non_math(left_brace)`: `new_save_level(simple_group)`; §1150 `mmode+left_brace`),
    // for a left brace by meaning (`cur_cmd=left_brace`, so `\bgroup` too); it gets the mark as its group's first token.
    // A macro that expands to a brace is not looked through, so its body is not marked (a rule in it borders a row).
    let mut ahead = Vec::new();
    while let Some(t) = read_token()? {
      let space = t.get_catcode() == Catcode::SPACE;
      let brace = !space && is_left_brace(&t);
      ahead.push(t);
      if brace {
        ahead.push(T_CS!("\\lx@noalign@misplaced@mark"));
      }
      if !space {
        break;
      }
    }
    unread(Tokens::new(ahead));
  });
  // The first token of a misplaced `\noalign`'s group: marks the body (locally) so no rule marker in it borders a row.
  DefPrimitive!("\\lx@noalign@misplaced@mark", {
    assign_value("lx@noalign@misplaced", Stored::Bool(true), None);
  });
  // A misplaced `\omit` is tex.web §1129 `omit_error`, a misplaced `\span` §1127-1128 `align_error`: report and
  // continue, no group. Perl TeX_Tables.pool:128-135 opens a `bgroup` it never
  // closes (with `\let`s to `\relax` inside it) — the group then swallows the
  // next `}` and every enclosing frame drifts by one (nicematrix manual:
  // `\multicolumn` = `\omit…` in a measurement pass off any alignment leaked
  // +2 frames per use, ending in a `\Body` runaway to EoF; KPE #191). A
  // live alignment never reaches these primitives (`\lx@alignment@multicolumn`
  // / `omit_column`). Guard:
  // `perfect_kernel_batch54::misplaced_omit_does_not_open_a_group`.
  DefPrimitive!("\\omit", {
    report_misplaced_alignment("\\omit")?;
  });
  DefPrimitive!("\\span", {
    report_misplaced_alignment("\\span")?;
  });
  // The frozen `\span` of the alignment machinery (user ruling 2026-10-11): `\multicolumn`
  // (`\lx@alignment@multicolumn`), `\multispan` and latex.ltx's `\sp@n` span their columns with this copy of the
  // primitive (a `Primitive` with cs `\span`, so `gullet::is_column_end` takes it for `\span`), which a document's
  // `\def\span{\mathrm{span}}` cannot reach. TeX and Perl use `\span` itself: there the redefinition breaks every
  // `\multicolumn` ("Misplaced \omit", latex.ltx:16603/16749/16753). See `frozen_span`.
  Let!("\\lx@span", "\\span");
  // Expands to nothing after `report_redefined_span`: the token-bodied users of `\lx@span` (latex.ltx's `\sp@n`,
  // overridden in latex_constructs_rust_only.rs) report the clash through it.
  DefMacro!("\\lx@span@check", sub[_args] {
    report_redefined_span();
    Vec::<Token>::new()
  });

  //======================================================================
  // Horizontal alignments
  //----------------------------------------------------------------------
  // \halign           c  begins the horizontal alignment of material (i.e., makes a table
  // containing rows).

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Now, for \halign itself
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // See \lxX@noalign for some \noalign cases
  // See \lx@alignment@multicolumn for cases of \span,\omit
  // See alignmentBindings for default bindings
  // But also see others for different handling of (eg) open@row, etc.
  // Probably we have to handle these cases by more generic default code
  // and appropriate tweaks of alignment data????

  // Algorithm:
  //   open@alignment
  //     Loop while read_column
  //======================================================================

  // Perl TeX_Tables L159-184: \halign BoxSpecification
  DefConstructor!("\\halign BoxSpecification", "#alignment",
  halign_primitive => true,
  reversion => sub[whatsit, _args] { alignment_primitive_reversion(whatsit, T_CS!("\\halign")) },
  bounded => true,
  leave_horizontal => true,
  sizer => sub[whatsit] {
    match whatsit.get_property("alignment").as_deref() { Some(Stored::Digested(alignment_d)) => {
      let (w, h, d, _, _, _) = alignment_d.clone().get_size(None)?;
      Ok((w, h, d))
    } _ => {
      Ok((Dimension::default(), Dimension::default(), Dimension::default()))
    }}
  },
  // An `\halign` command ends the paragraph (tex.web §1094-1095 `head_for_vmode`); one `\lastbox` took is a box
  // (`TAKEN_AS_BOX`).
  before_construct => sub[document, whatsit] {
    if !whatsit.get_property_bool(TAKEN_AS_BOX) {
      document.maybe_close_element("ltx:p")?;
      // (and the line of an aligning environment, before and after it: OXIDIZED_DESIGN_DIVERGENCES #1200)
      note_aligned_line_end(document, "env")?;
    }
  },
  after_construct => sub[document, whatsit] {
    if !whatsit.get_property_bool(TAKEN_AS_BOX) {
      note_aligned_line_end(document, "env")?;
    }
  },
  after_digest => sub[whatsit] {
    halign_after_digest(whatsit, HashMap::default(), |template, xml_attrs| {
      alignment_bindings(template, String::new(), SymHashMap::default(), xml_attrs);
      // Mark as \halign — first column CAN get ltx_nopad_l (unlike LaTeX
      // tabular). with_value avoids the Stored::clone on the Digested
      // variant; the inner Rc<Digested> + RefCell<Alignment> mutation
      // still works fine through the borrow.
      with_value("Alignment", |v| {
        if let Some(Stored::Digested(d)) = v
          && let DigestedData::Alignment(alignment) = d.data() {
            alignment.borrow_mut().is_halign = true;
            alignment.borrow_mut().row_glue.joins_list = true;
          }
      });
    })?;
  });

  def_macro_noop("\\lx@alignment@row@before")?;
  def_macro_noop("\\lx@alignment@row@after")?;
  def_macro_noop("\\lx@alignment@column@before")?;
  def_macro_noop("\\lx@alignment@column@after")?;

  //======================================================================
  // Vertical alignments
  //----------------------------------------------------------------------
  // \valign           c  begins the vertical alignment of material (i.e., makes a table containing
  // columns).

  // TeX §768-812: `\valign<box spec>{<alignment>}` sets each line its `\cr` ends as a column of the table, its
  // `&`-separated entries stacked from the top, each built in internal vertical mode and packed as a vbox (§785
  // `init_span`, §796 `fin_col`). The body is read as `\halign`'s is (`halign_after_digest`, its `{` found as §403
  // `scan_left_brace`, `\valign\relax{…}` too), each template column inside a `\vbox`, and the lines read are turned
  // into the table's columns (`Alignment::transpose`). It is horizontal material: in vertical mode it starts a
  // paragraph (§1090 `vmode+valign`: `back_to_hmode`), so it closes none. Perl's `DefMacro('\valign','')`
  // (TeX_Tables.pool.ltxml:555) leaves the template in the stream, whose bare `#` reaches the stomach — fancyvrb.sty:570
  // `\FancyVerbTab` = `\valign{\vfil##\vfil\cr…}`, one error per displayed `Verbatim` line with a tab under `showtabs`
  // (pygmentex_demo, KPE #142); consuming the body unread dropped its entries and, for a body closed by `\egroup`
  // (an environment's begin `\valign\bgroup…\cr`, its end `\crcr\egroup`), the rest of the file: 2502.06786's teaser
  // figure with its caption and label ("File ended while scanning text of \valign"). Guards
  // `perfect_kernel_batch54::valign_swallows_its_alignment`, `perfect_kernel_batch79w::valign_*`.
  DefConstructor!("\\valign BoxSpecification", "#alignment",
  reversion => sub[whatsit, _args] { alignment_primitive_reversion(whatsit, T_CS!("\\valign")) },
  bounded => true,
  sizer => sub[whatsit] {
    match whatsit.get_property("alignment").as_deref() { Some(Stored::Digested(alignment_d)) => {
      let (w, h, d, _, _, _) = alignment_d.clone().get_size(None)?;
      Ok((w, h, d))
    } _ => {
      Ok((Dimension::default(), Dimension::default(), Dimension::default()))
    }}
  },
  after_digest => sub[whatsit] {
    halign_after_digest(whatsit, HashMap::default(), |mut template, xml_attrs| {
      let in_vbox = |cell: &mut Cell| {
        let mut before = vec![T_CS!("\\vbox"), T_CS!("\\bgroup")];
        before.extend(cell.before.take().map(Tokens::unlist).unwrap_or_default());
        cell.before = Some(Tokens::new(before));
        let mut after = cell.after.take().map(Tokens::unlist).unwrap_or_default();
        after.push(T_CS!("\\egroup"));
        cell.after = Some(Tokens::new(after));
      };
      template.get_columns_mut().iter_mut().for_each(in_vbox);
      template.get_repeated_mut().iter_mut().for_each(in_vbox);
      alignment_bindings(template, String::new(), SymHashMap::default(), xml_attrs);
    })?;
    if let Some(Stored::Digested(alignment_d)) = whatsit.get_property("alignment").as_deref()
      && let DigestedData::Alignment(alignment) = alignment_d.data() {
        alignment.borrow_mut().transpose();
      }
  });

  // VERY tricky (and mostly Wrong).
  // The issue is for \\ to look ahead for * and [],
  // Eventually we'll expand into \cr (which should be preceded by the RHS of the template)
  // BUT it should NOT trigger the template if it bumps into a &
  // which happens when the 1st column of an alignment is empty.
  // In proper LaTeX this is inhibited by a curious construct
  //   {\ifnum0='}
  // and possibly by proper tracking of a Master Counter !?!?!?
  // But we're not there (yet)

  // This is the internal macro for \\[dim] used by LaTeX for various arrays, tabular, etc
  DefMacro!("\\lx@alignment@newline", {
    alignment_newline_then(true, &[])?
  });
  // However, the above will skip spaces --AND a newline! -- looking for [],
  // which is kinda weird in math, since there may be a reasonable math [ in the 1st column!
  // AMS kindly avoids that, by using a special version of \\
  DefMacro!("\\lx@alignment@newline@noskip", {
    alignment_newline_then(false, &[])?
  });
  // These are the markers that produce \\ in the reversion,
  // and (eventually will) add vertical space to the row!
  DefConstructor!("\\lx@alignment@newline@marker", "",
    reversion => Tokens!(T_CS!("\\\\"), T_CR!()));
  // AND add the spacing to the alignment!!!
  DefConstructor!("\\lx@alignment@newline@markertall {Dimension}", "",
  after_digest => sub[whatsit] {
  if let Some(alignment) = lookup_alignment()
    && let Some(cell) = alignment.alignment_cell()
  {
    let mut alignment_mut = cell.borrow_mut();
    // No current row to attach the `\\[dim]` spacing to (the marker fired
    // before any row started, or after the rows were finalized). Skip rather
    // than panic on `current_row_mut().unwrap()` (tikz-cd 1905.02617).
    if let Some(current_row) = alignment_mut.current_row_mut() {
      let padding = if let Some(arg) = whatsit.get_arg(1) {
        if let DigestedData::RegisterValue(RegisterValue::Dimension(v)) = arg.data() {
          *v
        } else { Dimension::new(0) }
      } else { Dimension::new(0) };
      current_row.set_padding(padding);
    }
  }},
  reversion => sub[whatsit,_args] {
    let arg_reverted = whatsit.get_arg(1)
      .map(|a| a.revert())
      .unwrap_or_else(|| Ok(Tokens!()))?;
    Ok(Tokens!(T_CS!("\\\\"), T_OTHER!("["), arg_reverted, T_OTHER!("]"), T_CR!()))
  });

  // Perl: \lx@intercol is our replacement for LaTeX's \@acol for intercolumn space
  def_macro_noop("\\lx@intercol")?;
  // Perl: Candidates for binding \lx@intercol for LaTeX tabular or math arrays
  DefConstructor!("\\lx@text@intercol", sub[document, _args, props] {
    if let Some(width) = props.get("width") {
      let dim: Option<Dimension> = width.into();
      if let Some(d) = dim {
        // The whatsit's OWN font — see tex_glue::dimension_to_spaces.
        let font = match props.get("font") {
          Some(Stored::Font(f)) => Some(Rc::clone(f)),
          _ => None,
        };
        let s = crate::tex_glue::dimension_to_spaces(d, font.as_deref());
        if !s.is_empty() {
          document.absorb_string(&s, &SymHashMap::default())?;
        }
      }
    }
  },
  reversion => Tokens!(T_CS!("\\lx@intercol")),
  properties => {
    stored_map!("width" => column_gap("\\tabcolsep").unwrap_or_default(), "isSpace" => true)
  });
  DefConstructor!("\\lx@math@intercol", "",
  reversion => Tokens!(T_CS!("\\lx@intercol")),
  properties => {
    stored_map!("width" => column_gap("\\arraycolsep").unwrap_or_default(), "isSpace" => true)
  });

  //======================================================================
  // Various decorations within alignments, rules, headers, etc

  // Like \noalign, takes an arg; handled within alignment processing.
  // But doesn't create a pseudo-row (??? Or does it?; is it still needed?)
  DefConstructor!("\\lx@hidden@noalign{}", "#1",
    reversion  => "",
    properties =>  sub[args] {
      // Sometimes, we're smuggling stuff that needs to be carried into the XML.
      // (`alignmentNoalign`: material between rows, which the next cell carries, as `\rowcolor`'s, and which stays
      // with its row when the cell's content moves: latexml_core alignment/normalize.rs `normalize_upward_spans`)
      let mut props = stored_map!("alignmentSkippable" => true, "alignmentNoalign" => true);
      // Check if any arg (or child of a List arg) has alignmentPreserve.
      // This propagates the property from e.g. \label (inside a List) to the
      // \lx@hidden@noalign whatsit, so the alignment absorption code knows
      // to absorb this whatsit even in skippable cells.
      'outer: for v in args.iter().flatten() {
        if v.get_property("alignmentPreserve").is_some() {
          props.insert("alignmentPreserve", Stored::Bool(true));
          break;
        }
        // Also check children of List args
        for child in v.unlist_ref() {
          if child.get_property_bool("alignmentPreserve") {
            props.insert("alignmentPreserve", Stored::Bool(true));
            break 'outer;
          }
        }
      }
      Ok(props) });

  // NOTE: this engine override gets clobbered by the dump-load (latex.dump.txt's
  // M-line for `\hline` is the latex.ltx macro form `\noalign{\ifnum0=`}\fi
  // \hrule\@height\arrayrulewidth\futurelet\reserved@a\@xhline`). The override
  // is re-applied at the end of `latex_constructs.rs::load_definitions` so the
  // engine version wins post-dump. Recovers ~50 tabular-using tests.
  DefMacro!("\\hline", "\\noalign{\\@@alignment@hline}");
  DefConstructor!("\\@@alignment@hline", "",
    after_digest => sub[whatsit] {
      if let Some(alignment_stored) = alignment_to_rule() {
        let mut alignment = alignment_stored.alignment_cell().unwrap().borrow_mut();
        alignment.add_line("t", Vec::new());
        note_rule_width(whatsit, &mut alignment);
      }
    },
    properties =>  { Ok(stored_map!("isHorizontalRule" => true, NOALIGN_MACRO => true))},
    sizer      => sub[whatsit] { rule_size(whatsit) }, alias => "\\hline");

  // Perl: DefMacroI('\lx@alignment@begin@heading', undef, sub { ... in_tabular_head = 1 })
  DefMacro!("\\lx@alignment@begin@heading", {
    if let Some(alignment_stored) = lookup_alignment() {
      alignment_stored
        .alignment_cell()
        .unwrap()
        .borrow_mut()
        .set_in_tabular_head();
    }
  });
  // Perl: DefMacroI('\lx@alignment@end@heading', undef, sub { ... in_tabular_head = 0 })
  DefMacro!("\\lx@alignment@end@heading", {
    if let Some(alignment_stored) = lookup_alignment() {
      alignment_stored
        .alignment_cell()
        .unwrap()
        .borrow_mut()
        .unset_in_tabular_head();
    }
  });
  // Deprecated aliases (Base_Deprecated.pool.ltxml)
  Let!("\\@tabular@begin@heading", "\\lx@alignment@begin@heading");
  Let!("\\@tabular@end@heading", "\\lx@alignment@end@heading");

  // Rust-only: the current cell's content overprints the cells to its right, as an `\rlap` does (`\lefteqn`,
  // latex.ltx:15800): at normalization the empty cells after it join its span, and a cell with content keeps its
  // column (`Cell::overprint`, OXIDIZED_DESIGN_DIVERGENCES #556). The argument is a class for the cell (empty for
  // none), which its column's element carries.
  DefPrimitive!("\\lx@alignment@cell@overprint Semiverbatim", sub[(class)] {
    let class = class.to_string();
    if let Some(alignment_stored) = lookup_alignment()
      && let Some(data) = alignment_stored.alignment_cell()
      && let Some(cell) = data.borrow_mut().current_column()
    {
      cell.overprint = true;
      if !class.trim().is_empty() {
        cell.class = Some(match cell.class.take() {
          Some(old) => s!("{old} {}", class.trim()),
          None => class.trim().to_string(),
        });
      }
    }
  });

  //======================================================================
  // Multicolumn support
  // Perl: DefRegisterI('\lx@alignment@ncolumns', undef, Dimension(0), getter => sub { ... })
  DefRegister!("\\lx@alignment@ncolumns", Number::new(0),
    getter => {
      match lookup_alignment() { Some(alignment_stored) => {
        let data = alignment_stored.alignment_cell().unwrap();
        let borrowed = data.borrow();
        Number::new(borrowed.get_template().get_columns().len() as i64)
      } _ => {
        Number::new(0)
      }}
    }
  );
  // Perl: DefRegisterI('\lx@alignment@column', undef, Dimension(0), getter => sub { ... })
  DefRegister!("\\lx@alignment@column", Number::new(0),
    getter => {
      match lookup_alignment() { Some(alignment_stored) => {
        let data = alignment_stored.alignment_cell().unwrap();
        let borrowed = data.borrow();
        Number::new(borrowed.current_column_number() as i64)
      } _ => {
        Number::new(0)
      }}
    }
  );

  // Perl: DefMacro('\lx@alignment@multicolumn {Number} AlignmentTemplate {}', sub { ... }), the first of Perl's two
  // definitions (TeX_Tables.pool.ltxml:693-702): \omit + (span-1) × (\span \omit) + the column's before tokens + body +
  // its after tokens, the template spliced in-line since it is used once. Perl overrides it with :704-713
  // (`\lx@alignment@altcolumn{template}\relax body`, which `replaceColumn`s the cell's template); the port keeps the
  // splice (OXIDIZED_DESIGN_DIVERGENCES #474, #559).
  DefMacro!("\\lx@alignment@multicolumn {Number} AlignmentTemplate {}", sub[(span, template, body)] {
    let n = span.value_of();
    let column = template.get_columns().first();
    // First part, like \multispan
    let mut tks = vec![T_CS!("\\omit")];
    for _ in 1..n {
      tks.push(frozen_span());
      tks.push(T_CS!("\\omit"));
    }
    // latex.ltx:16603-16607 sets the cell in a group of its own (`\multispan{#1}\begingroup … \@preamble\hbox{}
    // \endgroup`), so what it lets locally ends before the row's `\\`: a `\centering` in the cell
    // (`\multicolumn{12}{c}{\centering …} \\[-22pt]`, 1511.05496; pdflatex 0 errors) lets `\\` to `\@centercr` only
    // inside it. The row end is what that group protects here, so `\\` is saved and put back after the cell; a whole
    // group would also end the alignment state the cell reads at its close (`\centering`'s, the cell's `align`).
    tks.extend([T_CS!("\\let"), T_CS!("\\lx@multicolumn@cr"), T_CS!("\\\\")]);
    // A paragraph column (`p{}`, array.sty `m{}`/`b{}`, tabularx `X`, tabulary `J`: `align=Justify`) boxes the cell, and
    // an embedded `\\` of a `\multicolumn` cell is a line break in that box, not the row end: `\let\\\lx@newline` (and
    // `\tabularnewline`, so an `\arraybackslash` in the prefix keeps that recovery: pdflatex reads that `\\` as
    // `\@tabularcr` too, array.sty:247 / latex.ltx:16576: "Missing \endgroup inserted") inside the box group the
    // before tokens opened, ahead of the column's `>{…}` tokens (`Cell::prefix_at`), so a prefix macro that takes
    // arguments takes the `\ignorespaces` and the body as in TeX, not the `\let`. In TeX that `\\` is `\@tabularcr`,
    // whose `\cr` lands inside the omitted span's `\vtop` group ("Missing } inserted": latex.ltx `\multicolumn` splices
    // the whole `\@preamble` after `\omit`), unless a `\centering`/`\raggedright` in the cell has let `\\` to
    // `\@centercr`, the line break this recovery gives (1610.00974, the former #1 corpus fatal; Perl makes a new row of
    // the rest, OXIDIZED_DESIGN_DIVERGENCES #559). A binding, not a rewrite of the body's brace-depth-0 `\\` tokens: an
    // environment is no brace group, so the rewrite also turned the row ends of a nested `\begin{tabular}…\end{tabular}`
    // (or of a `pmatrix`, `cases`, `aligned`) into line breaks; its rows collapsed into one, its `&` overflowed and a
    // following `\hline` was a misplaced `\noalign` (2607.14806, 2010.13561, 1808.05579). A nested alignment lets `\\`
    // to its own row end (latex_constructs/sect10.rs:177 `\@tabularcr`, :579 the math `\\`), as in TeX. The column's
    // own box tokens are spliced as Perl splices them: the `\lx@tabular@p` form of `p{}`/`m{}`/`b{}`, or the `\vtop{` of
    // `X` (1805.01525: `\multicolumn{1}{L{5cm}}` over `m{}`).
    // latex.ltx `\multicolumn` builds the cell from its own `\@mkpream`, so the cell runs a preamble's cell start too
    // (colortbl.sty:35's `\CT@everycr{}`, the row colour): `\lx@alignment@column@before`, which `\omit` dropped here
    // (Perl TeX_Tables.pool.ltxml:693-713 drops it; issue 1131, KNOWN_PERL_ERRORS #1368).
    tks.push(T_CS!("\\lx@alignment@column@before"));
    if let Some(col) = column
      && let Some(before) = &col.before {
        let mut before = before.unlist_ref().clone();
        if col.align == Some(Align::Justify) {
          let at = col.prefix_at.unwrap_or(before.len()).min(before.len());
          before.splice(at..at, [
            T_CS!("\\let"), T_CS!("\\\\"), T_CS!("\\lx@newline"),
            T_CS!("\\let"), T_CS!("\\tabularnewline"), T_CS!("\\lx@newline"),
          ]);
        }
        // beforeCellUnlist: reorder $ and \hfil (move \hfil before $)
        tks.extend(before_cell_unlist(before));
      }
    // In TeX an `\omit`ted cell is restricted horizontal mode: the math of an amsmath alignment's cells comes from its
    // template's `$` (`template_math`, amsmath_sty.rs), so the spanned cell of an `aligned` is text and a `$f_0(x)$` in
    // it a formula (1808.07192 `&\min &\multicolumn{2}{l}{$f_0(x)$}`; Perl keeps the cell math, its `$` opened text
    // and the scripts erred: KNOWN_PERL_ERRORS #662). An array's `\multicolumn` re-inserts its `$` (latex.ltx
    // `\@arrayclassz`), so its cells stay math. Guard: `perfect_kernel_batch66l::multicolumn_in_aligned_is_text`.
    let text_cell = lookup_alignment().is_some_and(|alignment| {
      alignment.alignment_cell().is_some_and(|cell| {
        // the `\omit`s above are this cell's: the cell-head peek leaves the cell to this body (an array's keeps its
        // math, an amsmath one is boxed here)
        cell.borrow_mut().get_properties_mut().insert(MULTICOLUMN_OMITS, Stored::Int(n.max(1)));
        matches!(cell.borrow().get_property("template_math").as_deref(), Some(Stored::Bool(true)))
      })
    });
    if text_cell {
      tks.extend([T_CS!("\\hbox"), T_BEGIN!()]);
    }
    tks.extend(body.unlist_ref().iter().copied());
    if text_cell {
      tks.push(T_END!());
    }
    // The cell's group ends after the column's `<{…}` part, before the type's fills and the rules (`Cell::suffix_at`;
    // array.sty:146-148 `\d@llarend`): collcell's `\collectcell…\endcollectcell` collects the body up to its
    // `\endcollectcell`, not the marker (2101.01603), and ulem's `\ul` leaves the cell's fills and borders to the cell
    // (2312.12023).
    let after = column.and_then(|col| col.after.as_ref().map(|after| (after, col.suffix_at)));
    let (own, rest) = match after {
      Some((after, suffix_at)) => {
        let after = after.unlist_ref();
        after.split_at(suffix_at.unwrap_or(0).min(after.len()))
      },
      None => (&[][..], &[][..]),
    };
    // afterCellUnlist: reorder $ and \hfil (move \hfil after $)
    tks.extend(after_cell_unlist(own.to_vec()));
    tks.push(T_CS!("\\lx@alignment@multicolumn@end"));
    tks.extend(after_cell_unlist(rest.to_vec()));
    tks.push(T_CS!("\\lx@alignment@column@after"));
    tks.extend([T_CS!("\\let"), T_CS!("\\\\"), T_CS!("\\lx@multicolumn@cr")]);
    // latex.ltx:16607: a space after the `\multicolumn` is none of the cell's (2310.05051, 2205.15360, 2105.02436)
    tks.push(T_CS!("\\ignorespaces"));
    Ok(Tokens::new(tks))
  });

  // Where array.sty closes the group around a `\multicolumn` cell (array.sty:146-148 `\d@llarend`, after the column's
  // `<{…}` part and before `\do@row@strut\hfil`): the cell's `\aftergroup` tokens are read there, and a declaration
  // that lasts to the group's end ends (ulem's `\ul`; 2312.12023). A column with no `<{…}` keeps the old place, after
  // `\lx@column@trimright` only (latex.ltx:16664-16676, whose `{…}` also holds the fills).
  DefPrimitive!("\\lx@alignment@multicolumn@end", {
    if unsave_current_cell()? {
      Let!("\\lx@multicolumn@cr", "\\\\"); // the row's own again
    }
  });
  // The same end of a template's own cell (core `Alignment::get_column_after`).
  DefPrimitive!("\\lx@alignment@cell@unsave", {
    unsave_current_cell()?;
  });

  // The end of a paragraph cell's open paragraph (tex.web §1096 `end_graf`: nothing in vertical mode), where the cell's
  // `\baselineskip` still holds; its box (§1085) would end it after the group (core `group_cell`).
  DefPrimitive!("\\lx@alignment@cell@endgraf", {
    leave_horizontal_internal();
  });

  DefConditional!("\\if@in@lx@alignment", { lookup_alignment().is_some() });

  // TODO:
  // DefPrimitive('\@alignment@bindings AlignmentTemplate []', sub {
  //     my ($stomach, $template, $mode) = @_;
  //     alignmentBindings($template, $mode); });

  // This removes trailing whitespace from the current digested list.
  // It is useful as the 1st thing in the rhs template of things like {tabular}.
  // But note that \halign does NOT remove this trailing space!
  DefPrimitive!("\\lx@column@trimright", {
    cell_end::trim_cell_end()?;
    Ok(Vec::new())
  });
});

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// And the general alignment processing.
// If the Template is appropriately constructed, either by \halign or various \begin{tabular}
// the body of the alignment is processed the same way.

/// The reversion of an `\halign` or `\valign`: the primitive, its box specification, the template and the rows; the SVG
/// matrix `\lxSVG@halign` reverts as `\halign` too (Perl pgfsys-latexml.def.ltxml:899-904).
pub fn alignment_primitive_reversion(whatsit: &Whatsit, primitive: Token) -> Result<Tokens> {
  let mut tks = vec![primitive];
  if let Some(spec) = whatsit.get_arg(1) {
    tks.extend(spec.revert()?.unlist());
  }
  tks.push(T_BEGIN!());
  if let Some(Stored::Tokens(template_tks)) = whatsit.get_property("template_tokens").as_deref() {
    tks.extend_from_slice(template_tks.unlist_ref());
  }
  tks.push(T_CS!("\\cr"));
  if let Some(Stored::Digested(alignment_d)) = whatsit.get_property("alignment").as_deref()
    && let DigestedData::Alignment(data) = alignment_d.data()
  {
    // Mid-absorption the alignment is mutably borrowed; counted as `Whatsit::revert` counts it (1901.06584).
    match data.try_borrow() {
      Ok(d) => tks.extend(d.revert()?.unlist()),
      Err(_) => Warn!(
        "unexpected",
        "self_referential_alignment",
        "Reverting an alignment during its own absorption; its cells are not in the reversion"
      ),
    }
  }
  tks.push(T_END!());
  Ok(Tokens::new(tks))
}

/// The `\halign` after-digest shared by the tabular primitive (above) and the
/// SVG matrix variant (`\lxSVG@halign`, pgfsys_latexml_def.rs): the
/// restricted-horizontal mode frame, the template parse, the `to` width, the
/// caller's alignment bindings, the body digest, and the align-state balance
/// for a `{` opener (tex.web §347: only a catcode-1 `{` is masked by the
/// gullet, so only that opener is unmasked here — a `\halign\bgroup`, pgf's
/// matrices, must not be). ONE implementation: the SVG copy once kept an
/// unconditional decrement after the tabular one gained this guard (batch
/// 54), and every tikz-cd inside an amsmath cell left the cell's math open.
pub fn halign_after_digest(
  whatsit: &mut Whatsit,
  mut xml_attrs: HashMap<String, String>,
  bind: impl FnOnce(Template, HashMap<String, String>),
) -> Result<()> {
  whatsit.set_property("mode", Stored::from("internal_vertical"));
  begin_mode("restricted_horizontal")?;
  let template = parse_halign_template(whatsit)?;
  // Get width from BoxSpecification 'to' key
  let width_attr: Option<String> = {
    let spec = whatsit.get_arg(1);
    if let Some(ArgWrap::Dimension(w)) = GetKeyVal!(spec, "to") {
      Some(w.to_attribute())
    } else {
      None
    }
  };
  if let Some(w) = width_attr {
    xml_attrs.insert(String::from("width"), w);
  }
  bind(template, xml_attrs);
  digest_alignment_body(whatsit, true)?;
  end_mode("restricted_horizontal")?;
  // Balance the opening `{` OUTSIDE of the masking of ALIGN_STATE — only
  // when the opener WAS a `{` character (see `parse_halign_template`).
  if matches!(
    whatsit.get_property("halign_brace_opener").as_deref(),
    Some(Stored::Bool(true))
  ) {
    decrement_align_group_count();
  }
  Ok(())
}

/// Whether the LaTeX table being bound zeroes its interline values (latex.ltx:16580 `\@array`, marking the alignment
/// `zero_interline` for `\lx@begin@alignment`). tabularray's `tblr` is set as a `\tabular`/`array` but builds its own
/// alignment, which keeps them (pdflatex: 12pt in a `tblr` cell, `\\[\baselineskip]` a 12pt gap): its mapping marks the
/// next table with `\lx@array@keeps@interline`, consumed here so a table nested in its cells zeroes again. Repro
/// kernel-alignment/tblr_keeps_its_interline_values.
pub fn array_zeroes_interline() -> bool {
  if lookup_bool("lx@array@keeps@interline") {
    assign_value("lx@array@keeps@interline", Stored::Bool(false), None);
    false
  } else {
    true
  }
}

/// The row strut of a LaTeX alignment: `\@array` builds `\@arstrutbox` from `\strutbox` (latex.ltx:16567-16570; the
/// `\arraystretch` factor is the `rowsep` attribute), and amsmath's matrices and `cases` are `\array`s, `aligned`'s
/// rows carry `\strut@` (amsmath.sty:714-718, :1073-1076, :1121-1126), so a table or matrix nested in a cell, where
/// `\baselineskip` is zero, keeps its rows' height. `\baselineskip` (Perl's `alignmentBindings` strut) when `\strutbox` is void or a class made
/// it something other than a box register (jlreq).
pub fn array_strut() -> Option<Stored> {
  let (height, depth) = strut_dimensions();
  Some(Stored::Dimension(Dimension::new(height + depth)))
}

/// `\strutbox`'s height and depth, or .7 and .3 of `\baselineskip` ([`array_strut`]).
pub fn strut_dimensions() -> (i64, i64) {
  let baselineskip = || {
    let skip = register_sp("\\baselineskip");
    (skip * 7 / 10, skip * 3 / 10)
  };
  if lookup_register_definition(&T_CS!("\\strutbox")).is_none() {
    return baselineskip();
  }
  let strutbox = register_sp("\\strutbox");
  let dimension = |cs: &str| {
    lookup_register(cs, vec![ArgWrap::Number(Number(strutbox))])
      .ok()
      .flatten()
      .map_or(0, |value| value.value_of())
  };
  match (dimension("\\ht"), dimension("\\dp")) {
    (0, 0) => baselineskip(),
    strut => strut,
  }
}

/// The size of a paragraph cell: its first line is as high as the row's strut and its last as deep (array.sty:194-201
/// `\everypar`, `\@finalstrut`; latex.ltx:16756).
fn paragraph_cell_size(whatsit: &Whatsit) -> Result<(Dimension, Dimension, Dimension)> {
  let Some(body) = whatsit.get_arg(3) else {
    return Ok(Default::default());
  };
  let (width, height, depth, ..) = body.clone().get_size(None)?;
  let strut = |key: &str| match whatsit.get_property(key).as_deref() {
    Some(Stored::Dimension(size)) => size.value_of(),
    _ => 0,
  };
  let mut lines = Vec::new();
  lookup_font()
    .unwrap_or_default()
    .vertical_items(&body.unlist(), 0, false, &mut lines, &mut 0)?;
  let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
    return Ok((width, height, depth));
  };
  let mut above = if first.is_line() {
    (strut("strut_height") - first.height).max(0)
  } else {
    0
  };
  let mut below = if last.is_line() {
    (strut("strut_depth") - last.depth).max(0)
  } else {
    0
  };
  if lines.len() > 1 && whatsit.get_property_string("vattach") == "middle" {
    above = (above + below) / 2;
    below = above;
  }
  Ok((
    width,
    Dimension::new(height.value_of() + above),
    Dimension::new(depth.value_of() + below),
  ))
}

/// `\setbox\@arstrutbox\hbox{\vrule …\@width\z@}` of `\@array` (latex.ltx:16567-16570, array.sty `\@array`): an empty box of
/// that size, which sets nothing. Perl allocates it only; sphinxlatextables.sty:599-605 divides by its height.
/// 2304.06226, 2512.16645.
fn set_arstrutbox((height, depth): (i64, i64)) {
  let Some(number) = lookup_register_quiet("\\@arstrutbox") else {
    return;
  };
  let mut strut = List::new(Vec::new());
  strut.set_property("mode", "restricted_horizontal");
  strut.set_width(Dimension::default());
  strut.set_height(Dimension::new(height));
  strut.set_depth(Dimension::new(depth));
  assign_value(
    &s!("box{}", number.value_of()),
    Stored::Digested(strut.into()),
    Some(Scope::Local),
  );
}

/// The space on either side of a column, `\tabcolsep` or `\arraycolsep`: `\hskip\tabcolsep` reads it also where the
/// document made the name a macro, `\renewcommand{\tabcolsep}{3pt}` (2207.09132, KNOWN_PERL_ERRORS #1678).
pub fn column_gap(cs: &str) -> Option<Dimension> {
  match lookup_register_quiet(cs) {
    Some(gap) => Some(Dimension::from(&gap)),
    None => lookup_dimension_cs(cs, true),
  }
}

/// The value of the register `cs` in sp; 0 when it is none.
fn register_sp(cs: &str) -> i64 { lookup_register_quiet(cs).map_or(0, |value| value.value_of()) }

/// The interline values in force, each raised by `jot` (`\openup`, latex.ltx:15565), or `\normalbaselines`'s.
fn interline_skips(normal: bool, jot: i64) -> InterlineSkips {
  let skip = |cs: &str| register_sp(cs) + jot;
  if normal {
    InterlineSkips {
      baselineskip:  skip("\\normalbaselineskip"),
      lineskip:      Some(skip("\\normallineskip")),
      lineskiplimit: Some(skip("\\normallineskiplimit")),
    }
  } else {
    InterlineSkips {
      baselineskip:  skip("\\baselineskip"),
      lineskip:      Some(skip("\\lineskip")),
      lineskiplimit: Some(skip("\\lineskiplimit")),
    }
  }
}

/// What sets an alignment's rows in TeX, for how they stand on its vertical list ([`RowGlue`]).
#[derive(Clone, Copy, Debug)]
pub enum RowsSetBy {
  /// `\halign` in the interline values in force, with no strut.
  Halign,
  /// LaTeX's `\@array`: rows that touch, an `\@arstrutbox` in each (latex.ltx:16567, array.sty:217).
  Array,
  /// amsmath's `cases`: an `\@array` under `\def\arraystretch{1.2}` (amsmath.sty:1121).
  Cases,
  /// `\openup\jot`, as amsmath's `aligned` and displays and plain's `\eqalign` do, with a strut in each row or none.
  Opened { strut: bool },
  /// `\normalbaselines`: plain's `\cases`, and the matrices in their frame.
  Normal { frame: Option<RowsFrame> },
  /// amsmath's `smallmatrix` (amsmath.sty:1062).
  SmallMatrix,
  /// amsmath's `\substack` and `subarray` (amsmath.sty:1036).
  Subarray,
  /// These interline values, as `\oalign`'s.
  Skips(InterlineSkips),
}

pub fn row_glue(rows: RowsSetBy) -> RowGlue {
  let font = lookup_font().unwrap_or_default();
  // (the text size, in a script too: `\ex@` and the `\fontdimen`s below are the surrounding text's)
  let style = font.get_mathstyle().map_or("text", |style| style.as_ref());
  let k = delimiter::design_scale(font.get_size().unwrap_or_else(font::defsize), style);
  let pt = |x: f64| Dimension::new_f64(x * k * 65536.0).value_of();
  // `\lineskiplimit\lineskip`
  let limited = |baselineskip: i64, lineskip: i64| InterlineSkips {
    baselineskip,
    lineskip: Some(lineskip),
    lineskiplimit: Some(lineskip),
  };
  let mut glue = RowGlue {
    axis: Some(font.math_axis()),
    font_size: font.get_size(),
    ..RowGlue::default()
  };
  match rows {
    RowsSetBy::Halign => glue.interline = interline_skips(false, 0),
    RowsSetBy::Array | RowsSetBy::Cases => {
      let (height, depth) = strut_dimensions();
      let stretch = if matches!(rows, RowsSetBy::Cases) {
        1.2
      } else {
        // (none in plain AmSTeX, whose `\matrix` rows are as far apart)
        let arraystretch = T_CS!("\\arraystretch");
        let factor = if is_defined_token(&arraystretch) {
          do_expand(arraystretch)
            .map(|factor| factor.to_string())
            .unwrap_or_default()
        } else {
          String::new()
        };
        factor.trim().parse::<f64>().unwrap_or(1.0)
      };
      let stretched = |x: i64| (x as f64 * stretch) as i64;
      glue.strut = (
        stretched(height + register_sp("\\extrarowheight")),
        stretched(depth),
      );
      glue.skip_deepens_strut = true;
    },
    RowsSetBy::Opened { strut } => {
      let jot = lookup_dimension_cs("\\jot", true).map_or(0, |jot| jot.value_of());
      glue.interline = interline_skips(false, jot);
      if strut {
        glue.strut = strut_dimensions();
      }
    },
    RowsSetBy::Normal { frame } => {
      glue.interline = interline_skips(true, 0);
      glue.frame = frame;
    },
    // (its `\ex@` is 1pt at 10pt)
    RowsSetBy::SmallMatrix => glue.interline = limited(pt(6.0), pt(1.5)),
    RowsSetBy::Subarray => {
      glue.interline = limited(
        delimiter::mathsy(10, 1, k) + delimiter::mathsy(12, 1, k),
        3 * delimiter::amsmath_script_rule(k),
      );
    },
    RowsSetBy::Skips(interline) => glue.interline = interline,
  }
  glue
}

/// Sets the current alignment's [`RowGlue`], for a binding whose macro sets its rows otherwise than its bindings say.
pub fn set_row_glue(rows: RowsSetBy) {
  let glue = row_glue(rows);
  if let Some(alignment) = lookup_alignment()
    && let Some(alignment) = alignment.alignment_cell()
  {
    alignment.borrow_mut().row_glue = glue;
  }
}

/// The state value holding the thickness of the next `\hline`'s rule, for a macro that draws through it (booktabs,
/// `\Xhline`); without one it is `\arrayrulewidth` thick.
const RULE_WIDTH: &str = "lx@alignment@rule@width";

/// The state value set where `\hline\hline` leaves a whole `\doublerulesep` between its rules (array.sty:458).
pub const HLINES_KEEP_RULE: &str = "lx@hlines@keep@rule";

/// The state value holding whether a binding's `\shortstack` stands for a `tabular` (diagbox's heads).
pub const STACKED_AS_TABULAR: &str = "lx@shortstack@tabular";

pub fn set_next_rule_width(width: Dimension) {
  assign_value(RULE_WIDTH, Stored::Dimension(width), Some(Scope::Global));
}

/// Whether the current alignment has no row open: where a macro may [`add_row_skip`] or [`set_next_rule_width`].
pub fn between_rows() -> bool {
  lookup_alignment().is_some_and(|alignment| {
    alignment
      .alignment_cell()
      .and_then(|cell| cell.try_borrow().ok())
      .is_some_and(|alignment| !alignment.is_in_row() && !alignment.is_in_column())
  })
}

/// A `\vskip` between the current alignment's rows, for a macro whose binding leaves it out of the output.
pub fn add_row_skip(skip: Dimension) {
  if let Some(alignment) = lookup_alignment()
    && let Some(alignment) = alignment.alignment_cell()
  {
    alignment.borrow_mut().add_row_skip(skip);
  }
}

/// Notes the thickness of a rule constructor `\hline` stands for on its whatsit, for [`rule_size`], and marks its
/// row in `alignment` ([`Alignment::note_hline`]).
pub fn note_rule_width(whatsit: &mut Whatsit, alignment: &mut Alignment) {
  let width = register_sp("\\arrayrulewidth");
  let width = if let Some(Stored::Dimension(width)) = lookup_value(RULE_WIDTH) {
    assign_value(RULE_WIDTH, Stored::None, Some(Scope::Global));
    width
  } else {
    // latex.ltx:16732-16733; array.sty:458 leaves the second `\vskip` out
    let between = if lookup_bool(HLINES_KEEP_RULE) {
      0
    } else {
      width
    };
    alignment.note_hline(Dimension::new(register_sp("\\doublerulesep") - between));
    Dimension::new(width)
  };
  whatsit.set_property("rule_width", Stored::Dimension(width));
}

pub fn rule_size(whatsit: &Whatsit) -> Result<(Dimension, Dimension, Dimension)> {
  let width = match whatsit.get_property("rule_width").as_deref() {
    Some(Stored::Dimension(width)) => *width,
    _ => Dimension::default(),
  };
  Ok((Dimension::default(), width, Dimension::default()))
}

/// A new alignment's rows run no row hook of an enclosing one: an `\halign`, `{array}` or `tikzcd` in an `{eqnarray}`
/// or `align` row inherited `\eqnarray@row@before` and stepped the equation once per inner row (1601.02132; Perl alike,
/// KNOWN_PERL_ERRORS #518). Every alignment's bindings call this after `assign_alignment`; the numbered displays
/// (eqnarray, amsmath, cases) set their hooks afterwards. The hooks are local to the enclosing cell, so the outer
/// alignment's later rows still run its own.
pub fn clear_alignment_row_hooks() {
  let_i(
    &T_CS!("\\lx@alignment@row@before"),
    &T_CS!("\\lx@empty"),
    None,
  );
  let_i(
    &T_CS!("\\lx@alignment@row@after"),
    &T_CS!("\\lx@empty"),
    None,
  );
}

pub fn alignment_bindings(
  template: Template,
  mode: String,
  properties: SymHashMap<Stored>,
  xml_attributes: HashMap<String, String>,
) {
  let mode = if mode.is_empty() {
    lookup_string_from_sym(pin!("MODE"))
  } else {
    mode
  };
  // A new alignment's own `\hline`s rule its rows, even inside a misplaced `\noalign`'s body.
  assign_value("lx@noalign@misplaced", Stored::Bool(false), None);
  // ... and its own misplaced commands start no cascade of an outer one ([`report_misplaced_alignment`]).
  assign_value(MISPLACED_ALIGNMENT, Stored::Bool(false), None);
  let is_math = mode.ends_with("math");
  let (container, rowtype, coltype) = if is_math {
    ("ltx:XMArray", "ltx:XMRow", "ltx:XMCell")
  } else {
    ("ltx:tabular", "ltx:tr", "ltx:td")
  };
  // Perl alignmentBindings L254: $properties{strut} = LookupRegister('\baselineskip'), a height for every row; TeX's
  // `\halign` has none (KNOWN_PERL_ERRORS #1578), and a caller's `strut` says its rows are `\@array`'s.
  let rows = if properties.contains_key("strut") {
    RowsSetBy::Array
  } else {
    RowsSetBy::Halign
  };
  let mut alignment = Alignment::new(AlignmentConfig {
    template: Some(template),
    open_container: Rc::new(|document, props| {
      document
        .open_element(container, Some(props), None)
        .map(Some)
    }),
    close_container: Rc::new(|document| document.close_element(container)),
    open_row: Rc::new(|document, props| {
      let str_props: HashMap<String, String> =
        props.into_iter().map(|(k, v)| (k, v.to_string())).collect();
      document
        .open_element(rowtype, Some(str_props), None)
        .and(Ok(()))
    }),
    close_row: Rc::new(|document| document.close_element(rowtype)),
    open_column: Rc::new(|document, props| {
      document.open_element(coltype, Some(props), None).map(Some)
    }),
    close_column: Rc::new(|document| document.close_element(coltype)),
    is_math,
    properties,
    xml_attributes,
  });
  alignment.row_glue = row_glue(rows);
  assign_alignment(alignment, None);
  clear_alignment_row_hooks();
  // Debug("Halign $alignment: New " . $template->show) if $LaTeXML::DEBUG{halign};
  // The re-let of `$` below is LaTeXML's device for its cells; TeX never rebinds `$`. The caller's `$` is kept beside
  // it, so an alignment whose bindings run before its group opens (`\array`, `\@array`, `\tabular`) gives it back
  // when that group closes (`restore_dollar_outside_alignment`).
  if let Ok(Some(dollar)) = lookup_definition_stored(&T_MATH!()) {
    assign_meaning(&T_CS!("\\lx@dollar@outside@alignment"), dollar, None);
  }
  let_i(
    &T_MATH!(),
    &if is_math {
      T_CS!("\\lx@dollar@in@mathmode")
    } else {
      T_CS!("\\lx@dollar@in@textmode")
    },
    None,
  );
}

/// Gives `$` back the meaning it had where the alignment's bindings ran, once the alignment's group has closed.
/// `\array`'s bindings run in the enclosing group, before `\@@array` opens its own (Perl latex_constructs.pool.ltxml:3755
/// alike), so without an environment group around it the math-cell `$` outlived the array: makecell's math branch
/// `\hbox{$\array…\endarray$}` (makecell.sty:131-133) then opened a text box at its closing `$` (pdflatex clean;
/// Perl errs too, KNOWN_PERL_ERRORS #462; witness 2606.05500).
///
/// Contract: the caller is the closer of an alignment whose bindings ran in the scope this restore lands in (bindings
/// before the alignment's `bgroup`, as `\tabular`, `\array`, longtable, IEEEtran, delarray and blkarray do). The saved
/// value is never cleared, so a closer whose opener bound inside its own group would pick up an enclosing alignment's
/// save here.
pub fn restore_dollar_outside_alignment() {
  let saved = T_CS!("\\lx@dollar@outside@alignment");
  if lookup_meaning(&saved).is_some() {
    let_i(&T_MATH!(), &saved, None);
  }
}

/// Puts the `\everycr` list in front of the next token, as tex.web §774 `init_align` does once the preamble is read
/// and §799 `fin_row` after every row a `\cr` or a nonredundant `\crcr` ends (never after a `\noalign`'s material,
/// §1133, nor at a redundant `\crcr`, which `align_peek` §785 skips). The list is the value current then, in the
/// alignment's group: an `\everycr` a cell sets locally has ended with the cell (§791 `fin_col`'s `unsave`).
fn insert_everycr() {
  let Some(register) = lookup_register_definition(&T_CS!("\\lx@frozen@everycr")) else {
    return;
  };
  if let Some(RegisterValue::Tokens(tokens)) = register.value_of(Vec::new())
    && !tokens.is_empty()
  {
    unread(tokens);
  }
}

/// Property of a command that only a macro opening its own `\noalign` calls, and that reverts as that macro (`\hline`).
pub const NOALIGN_MACRO: &str = "noalignMacro";

/// The source of a `\noalign`'s `material`, which reverts as `source`: nothing where it set nothing (colortbl's
/// `\everycr`), the command itself for a [`NOALIGN_MACRO`], else `\noalign{…}`.
fn revert_noalign(material: &Digested, source: Tokens) -> Vec<Token> {
  let mut tokens = source.unlist();
  let own_noalign = material.get_property_bool(NOALIGN_MACRO)
    || (material.unlist_ref().iter()).any(|part| part.get_property_bool(NOALIGN_MACRO));
  if !tokens.is_empty() && !own_noalign {
    tokens.splice(0..0, [T_CS!("\\noalign"), T_BEGIN!()]);
    tokens.push(T_END!());
  }
  tokens
}

/// Ends the group of the cell being read (`AlignmentSteps::unsave_cell`).
fn unsave_current_cell() -> Result<bool> {
  match lookup_alignment().as_ref().and_then(|a| a.alignment_cell()) {
    Some(cell) => cell.unsave_cell(),
    None => Ok(false),
  }
}

/// Bound on an alignment's own frame, TeX's `align_group` around its rows (tex.web §774), for `\currentgrouptype`.
pub const ALIGN_GROUP: &str = "lx@align@group";

/// Digest an alignment's body, row by row. `runs_everycr`: the alignment is the `\halign` primitive's (tex.web
/// §768-812), which inserts `\everycr` (`insert_everycr`) after its preamble and after every row. An alignment a
/// binding builds (`\lx@begin@alignment`) stands for a LaTeX/plain macro that starts its `\halign` with an `\everycr`
/// of its own — `\ialign`'s `\everycr{}` (latex.ltx:631, `\@array` :16573), array.sty's and longtable's tagging hooks,
/// amsmath's `\displ@y` spacing — whose rows the binding already builds, so it runs none.
///
/// Before (Perl alike, TeX_Tables.pool.ltxml:109 only stores the register): no alignment ran it, so lamstex's
/// `\newCD` (math0005042), which counts a diagram's rows with `\everycr{\noalign{\global\advance\rowcount@\@ne…}}`,
/// counted none and built its `\ifcase` size lists empty. KNOWN_PERL_ERRORS #1019. Repro
/// kernel-alignment/everycr_runs_after_every_cr; guards `perfect_kernel_batch78b`.
pub fn digest_alignment_body(whatsit: &mut Whatsit, runs_everycr: bool) -> Result<()> {
  assign_frame_value(ALIGN_GROUP, true); // (both callers have just opened that frame)
  // Now read & digest the body.
  // Note that the body MUST end with a \cr, and that we've made Special Arrangments
  // with \alignment@cr to recognize the end of the \halign
  local_align_group_count(0);
  let alignment_stored = match lookup_alignment() {
    Some(alignment) => alignment,
    _ => {
      Error!(
        "missing",
        "alignment",
        "There is no open alignment structure here"
      );
      return Ok(());
    },
  };
  local_reading_alignment(&alignment_stored);
  whatsit.set_property("alignment", Stored::Digested(alignment_stored.clone()));
  if runs_everycr {
    if let Some(cell) = alignment_stored.alignment_cell() {
      cell.borrow_mut().set_property(HALIGN_CELLS, true);
    }
    insert_everycr(); // tex.web §774: the preamble's `\cr`
  }

  // Debug!("Halign {}: BODY Processing...",alignment) if $LaTeXML::DEBUG{halign};
  // tex.web §774: the preamble ends with `align_peek`, as a `\cr` does; a `\crcr` right after it begins no row.
  let mut lastwascr = true;
  let mut blank_row = true;
  let mut reversion: Vec<Token> = Vec::new();
  let mut creversion: Vec<Token> = Vec::new();
  // the field-ledger serials of the row-end markers the body consumes (core `document::FIELD_TAKEN_PROPERTY`)
  let mut field_taken: Vec<u32> = Vec::new();
  let alignment_cell = alignment_stored.alignment_cell().unwrap();
  loop {
    let mark = pending_list_mark();
    let (cell_opt, next, vtype, hidden) = match digest_alignment_column(alignment_cell, lastwascr) {
      Ok(column) => column,
      Err(e) => {
        // (a Fatal inside a cell: the cell takes what it digested, OD #251; its groups stay, as every frame a Fatal leaves;
        // a math alignment's cell keeps its leading math, the rest joins the enclosing list, 2203.12624). The frames
        // left are the innermost cell's, so the cell's column and mode are the ones its alignment kept from the cell's
        // frame; a cell with no column is handed back, never dropped (2508.07005, 1903.08357)
        let alignment = alignment_stored.clone();
        let (math_cells, in_math) = {
          let alignment = alignment_cell.borrow();
          (alignment.is_math(), alignment.cell_in_math())
        };
        close_pending_list_as(mark, math_cells || in_math, move |mut boxes| {
          let rest = if math_cells {
            split_off_after_leading_math(&mut boxes)
          } else {
            Vec::new()
          };
          let mut list = List::new(boxes);
          list.mode = Some(if in_math {
            TexMode::Math
          } else {
            TexMode::Text
          });
          let cell: Digested = list.into();
          let closed = alignment.alignment_cell().is_some_and(|alignment| {
            matches!(
              extract_alignment_column(alignment.borrow_mut(), cell.clone(), true),
              Ok(Some(_))
            )
          });
          if closed {
            rest
          } else {
            std::iter::once(cell).chain(rest).collect()
          }
        });
        return Err(e);
      },
    };
    //     Debug("Halign $alignment: BODY got CELL"
    //         . "[" . $alignment->currentRowNumber . "," . $alignment->currentColumnNumber . "]"
    //         . ToString($cell) . " ended at " . Stringify($next)) if $LaTeXML::DEBUG{halign};

    let noalign = vtype.as_deref() == Some("noalign");
    if let Some(cell) = cell_opt {
      let source = trim_column_template(alignment_cell.borrow_mut(), p_revert(cell.clone())?);
      blank_row = blank_row && source.is_empty() && !holds_preserved_box(&cell);
      let csource = trim_column_template(alignment_cell.borrow_mut(), c_revert(cell.clone())?);
      if noalign {
        reversion.extend(revert_noalign(&cell, source));
        creversion.extend(revert_noalign(&cell, csource));
      } else {
        reversion.extend(source.unlist());
        creversion.extend(csource.unlist());
      }
      extract_alignment_column(alignment_cell.borrow_mut(), cell, false)?;
    } else {
      // Debug("Halign $alignment: BODY DONE!") if $LaTeXML::DEBUG{halign};
      break;
    }
    lastwascr = false;
    // Perl L319-320: $next->defined_as(T_END) — recognizes \egroup as alignment end; any catcode-2 character
    // ends it too (tex.web §1068), as `scan_left_brace` opens it on any catcode-1 character (60j)
    let next_is_end = next.as_ref().map(is_right_brace).unwrap_or(false)
      || next == Some(T_CS!("\\lx@close@alignment"));
    if (vtype.is_none() || vtype.as_ref().unwrap().is_empty()) && (next.is_none() || next_is_end) {
      // End of alignment
      alignment_cell.end_row()?;
      break;
    } else if vtype.as_deref() == Some("align") {
      alignment_cell.end_column()?;
      alignment_cell.borrow_mut().column_ended();
      if !hidden {
        reversion.push(next.unwrap()); // and record the &
        creversion.push(next.unwrap()); // and record the &
      }
    } else if vtype.as_deref() == Some("insert") {
      alignment_cell.end_column()?;
    } else if matches!(vtype.as_deref(), Some("cr" | "crcr" | "noalign")) {
      // (read before the row ends: an `\halign` cell's `\aftergroup` tokens then stand in front of the next one)
      let row_end = if hidden && vtype.as_deref() == Some("cr") {
        Some(read_arg(ExpansionLevel::Off)?)
      } else {
        None
      };
      alignment_cell.end_row()?;
      // A binding's request for the row just ended (`RowDisposition`: longtable's `\kill` and caption row, witness
      // 2010.09763), taken after the row end has closed its column boxes (no locked-frame Fatal).
      alignment_cell.borrow_mut().dispose_ended_row();
      if !noalign {
        alignment_cell.borrow_mut().ended_row = EndedRow {
          raw_cr: !hidden,
          blank:  blank_row,
        };
      }
      blank_row = true;
      if noalign {
        // (the `\cr` is ours: the material ends no row, tex.web §1133)
      } else if !hidden {
        reversion.push(next.unwrap());
        creversion.push(next.unwrap());
      } else if let Some(arg_toks) = row_end {
        let arg = digest(arg_toks)?;
        // the row's end marker is the alignment's, never absorbed: a field value's `\\` (`\author{A \\ B}` set in a
        // `tabular`) is taken by the print's structure once the alignment is shown (core
        // `document::field_ink_taken_serials`, OXIDIZED_DESIGN #715)
        document::field_ink_taken_serials(&arg, &mut field_taken);
        reversion.extend(p_revert(arg.clone())?.unlist());
        creversion.extend(c_revert(arg)?.unlist());
      }
      alignment_cell.borrow_mut().note_row_source(reversion.len());
      // tex.web §799 `fin_row`: a `\cr` or nonredundant `\crcr` ended the row; a `\noalign`'s material ends none.
      if runs_everycr && !noalign {
        insert_everycr();
      }
      lastwascr = true;
    } else if let Some(next_tok) = next {
      // Note, in case next is \crcr
      Error!("unexpected", next_tok, s!("Column ended with {next_tok}"));
    }
  }
  alignment_cell.end_row()?;
  {
    let borrowed = alignment_cell.borrow();
    let n_rows = borrowed.rows().len();
    let n_cols = borrowed
      .rows()
      .iter()
      .map(|r| r.get_columns().len())
      .max()
      .unwrap_or(0);
    assign_value(
      "LAST_ALIGNMENT_ROWS",
      Stored::Int(n_rows as i64),
      Some(Scope::Global),
    );
    assign_value(
      "LAST_ALIGNMENT_COLS",
      Stored::Int(n_cols as i64),
      Some(Scope::Global),
    );
  }
  alignment_cell.borrow_mut().note_row_source(reversion.len());
  alignment_cell
    .borrow_mut()
    .set_reversion(Tokens!(reversion));
  alignment_cell
    .borrow_mut()
    .set_content_reversion(Tokens!(creversion));
  //   Debug("Halign $alignment: BODY DONE!\n"
  //       . "=> " . join(',', map { Stringify($_); } @reversion)) if $LaTeXML::DEBUG{halign};
  if !field_taken.is_empty() {
    whatsit.set_property(
      document::FIELD_TAKEN_PROPERTY,
      Stored::VecDequeStored(
        field_taken
          .into_iter()
          .map(|s| Stored::Int(i64::from(s)))
          .collect(),
      ),
    );
  }
  expire_align_group_count();
  expire_reading_alignment();
  Ok(())
}

// Read & digest an alignment column's data,
// accommodating the current template and any special cs's
// Returns the column's digested boxes, the ending token, and it's alignment type.
type DigestedColumn = Result<(Option<Digested>, Option<Token>, Option<String>, bool)>;
/// The alignment's inter-row mode for the cell-head peek (tex.web §15510
/// `align_peek` runs in the -vmode `init_align` §15350 entered), restored
/// on drop so every exit path of the peek loop leaves `MODE` as it was.
/// The cell-head peek's mode override (tex.web §15510 `align_peek` runs in
/// the alignment's -vmode, before `init_row` §15532). `MODE` is frame-local
/// (`begin_mode` binds it in the box's own frame), so the override and its
/// restore MUST happen in the SAME save frame: a restore issued inside the
/// cell group that `start_column` opens dies with that group and leaves the
/// rest of the row in internal vertical mode (spaces before `&`/`\\` kept
/// in `tex=`, diagbox cells measured at the full text width — the 40_math /
/// 53_alignment / 65_graphics goldens). The peek therefore ends the override
/// BEFORE any row/cell group opens (`\omit` re-enters after its row group).
struct AlignPeekMode(String);
impl AlignPeekMode {
  fn enter() -> Self {
    let saved = lookup_string_from_sym(pin!("MODE"));
    assign_frame_value_sym(pin!("MODE"), "internal_vertical");
    AlignPeekMode(saved)
  }
}
impl Drop for AlignPeekMode {
  fn drop(&mut self) { assign_frame_value_sym(pin!("MODE"), self.0.clone()); }
}

pub fn digest_alignment_column(alignment: &RefCell<Alignment>, lastwascr: bool) -> DigestedColumn {
  new_local_box_list();
  let ismath = lookup_bool_sym(pin!("IN_MATH"));
  // Scan for leading \omit, skipping over (& saving) \hline.
  //   Debug("Halign $alignment: COLUMN starting scan "
  //       . "(" . ($ismath ? " math" : " text") . ")") if $LaTeXML::DEBUG{halign};
  // Declared without initializer — Perl resets this to undef at the
  // start of every OUTER iteration (see L742), so the initial value
  // is genuinely dead. The compiler tracks definite-assignment for us.
  let mut last_token: Option<Token>;
  let mut spanning = false;
  loop {
    // Outer loop; collects 1 column (possibly multiple spans) return from within!
    // Scan till we get something NOT \omit, \noalign.
    // Perl TeX_Tables.pool.ltxml L371-396: `$token` is set per readXToken call,
    // so when the gullet returns undef (mouth exhausted), `!$token` triggers
    // the early-return `return (undef, $token, undef, undef);`. In Rust the
    // INNER 1 `while let Some(xtoken) = read()` branch only updates last_token
    // on Some — when read returns None, last_token would stay at its prior
    // value (e.g. a content token from a previous OUTER iteration), the
    // `last_token.is_none()` check below would skip, and we'd re-feed the
    // (column_before, marker, last_token) bundle into an empty gullet,
    // looping infinitely. Reset to None per Perl's per-iteration semantics.
    last_token = None;
    // tex.web §15350 (`init_align`: a display/box `\halign` enters -vmode) and
    // §15510 (`align_peek`): the per-column peek that expands the cell-head
    // token runs in the alignment's INTER-ROW mode, internal vertical;
    // `init_row` §15532 switches to restricted horizontal only afterwards, and
    // `\noalign` material stays in -vmode (§15513). LaTeXML digests the whole
    // body in restricted_horizontal, so a cell-head `\ifhmode\else\expandafter
    // \hbox\fi\bgroup…$…$…\egroup` (abntexto.tex:79-81's active `<…>` in the
    // class's `$$\halign{$#$\cr…}$$`, :727-736) dropped its `\hbox`, its inner
    // `$` became a math END inside the template's math, and the display, the
    // list and the section after it never closed (abntexto 8; Perl 4 — SHARED).
    // The override lives only for the peek: restored on EVERY exit of this
    // loop (`peek_mode`'s Drop, ended before any row/cell group opens). Guard:
    // `perfect_kernel_batch56::alignment_cell_head_peeks_in_internal_vertical_mode`.
    let mut peek_mode = Some(AlignPeekMode::enter());
    let mut label_first = false;
    loop {
      // Between rows a command's argument tail has no place: handed back it
      // would open the next row (`dropping_argument_tails`).
      // The peek stops at a macro that peeks by `\futurelet` (LaTeX's `\@ifnextchar`, a `\newcommand` optional
      // argument): TeX starts the cell there, and its arguments are read inside it (`read_x_token_cell_head`, tex.web
      // §785/§791).
      let between_rows = !alignment.borrow().is_in_row();
      let next = if between_rows {
        dropping_argument_tails(BETWEEN_ALIGNMENT_ROWS, read_x_token_cell_head)?
      } else {
        read_x_token_cell_head()?
      };
      let Some(xtoken) = next else { break };
      last_token = Some(xtoken);
      let token = last_token.as_ref().unwrap();
      // Skip leading space. Skip \par or blank line(?). Or \crcr following a \cr
      // Perl L372-375: `equals` for SPACE/`\par` (literal tokens), but
      // `defined_as` for `\crcr`/`\lx@hidden@crcr` (CS that may be `\let`-aliased).
      if *token == T_SPACE!()
        || *token == T_CS!("\\par")
        || (lastwascr
          && (token.defined_as(&T_CS!("\\crcr")) || token.defined_as(&T_CS!("\\lx@hidden@crcr"))))
      {
      } else if token.defined_as(&T_CS!("\\omit")) {
        // \omit removes template for this column.
        //         Debug("Halign $alignment: OMIT at " . Stringify($token)) if
        // $LaTeXML::DEBUG{halign};
        if !alignment.borrow().is_in_row() {
          // The row group opens here: end the override in the frame that
          // set it and re-enter inside the row's frame (see `AlignPeekMode`).
          drop(peek_mode.take());
          alignment.start_row(false)?;
          peek_mode = Some(AlignPeekMode::enter());
        }
        // tex.web §789: `\omit` drops the u/v template, so in an amsmath alignment or an `array`, whose math is
        // their template's `$` (`omit_cell_is_text`), the cell is restricted horizontal and its `$…$` a formula:
        // its material is boxed as text, as `\lx@alignment@multicolumn` boxes an amsmath body (and keeps an array's
        // math, re-inserting its `$` as latex.ltx `\multicolumn` splices `\@arrayclassz`'s); a `\multicolumn`'s own
        // `\omit`s are its (`MULTICOLUMN_OMITS`). 2306.14299 (`& \omit \hfill $\qquad (-1)^{n} c$` in
        // `aligned`/`split`); guards `perfect_kernel_batch68z::an_omit_cell_of_an_amsmath_alignment_is_text`,
        // `perfect_kernel_batch68z::an_omit_cell_of_an_array_is_text`.
        let multicolumn_omits = alignment.borrow().multicolumn_omits();
        if multicolumn_omits > 0 {
          alignment
            .borrow_mut()
            .get_properties_mut()
            .insert(MULTICOLUMN_OMITS, Stored::Int(multicolumn_omits - 1));
          alignment.borrow_mut().omit_next_column();
        } else if omit_cell_is_text(&alignment.borrow()) {
          alignment.borrow_mut().omit_row_strut();
          alignment.borrow_mut().omit_next_column_as_text();
        } else {
          alignment.borrow_mut().omit_row_strut();
          alignment.borrow_mut().omit_next_column();
        }
      } else if token.defined_as(&T_CS!("\\noalign")) {
        // \puts something in vertical list. Perl L381 uses `defined_as`, so a
        // `\let`-copy of `\noalign` (e.g. expl3's `\tex_noalign:D`, used by the
        // `pseudo` package's per-line init `\noalign`) is recognized here rather
        // than falling through to the primitive's "cannot be used here" error.
        // Debug("Halign $alignment: noalign at " . Stringify($token)) if $LaTeXML::DEBUG{halign};
        // `end_row`/`start_column` change frames: end the override first; the
        // material's own -vmode (§15513) is bound inside its group below.
        drop(peek_mode.take());
        if alignment.borrow().is_in_row() {
          alignment.end_row()?;
        }
        alignment.start_column(true)?;
        alignment.borrow_mut().last_column();
        // tex.web §15513: `\noalign` does `scan_left_brace`, opens the
        // no_align_group, and the material is EXECUTED up to the `}` that
        // closes that group. A token-level pre-scan (`read_arg`) miscounted
        // latex.ltx's `\hline` brace hack — `\noalign{\ifnum0=`}\fi\hrule…}`
        // whose first `}` is a char constant consumed by `\ifnum` at
        // execution — so the body was cut at `\ifnum0=` and the rest leaked
        // into the alignment as cell content (boldline `\hlineB`, any raw
        // rule macro built on the hack; shipunov/boldline-ex-en: "`\@end@tabular`
        // Attempt to close boxing group"; Perl identical, pdflatex clean).
        // The kernel's own `\hline` = `\noalign{\@@alignment@hline}` never
        // hit it. Guard: `perfect_kernel_batch54::noalign_body_is_executed_to_its_group_end`.
        // §785 `align_peek`: `scan_left_brace` — expanded, past spaces and `\relax` (`\noalign\relax{\hrule}`).
        // `\noalign\\` (past spaces and `\relax`, §785): an empty noalign and the row end, "Missing { inserted" unless
        // the `\\` is the kernel text tabular's `\@tabularcr`, whose `{\ifnum0=`}\fi` gives the brace (latex.ltx:16590;
        // 2309.15248). OXIDIZED_DESIGN_DIVERGENCES #514.
        let mut skipped = Vec::new();
        let raw = loop {
          match read_token()? {
            Some(t) if t.get_catcode() == Catcode::SPACE || t.defined_as(&TOKEN_RELAX) => {
              skipped.push(t)
            },
            other => break other,
          }
        };
        let kernel_tabularcr = raw.as_ref().is_some_and(opens_a_brace);
        if let Some(t) = raw {
          unread_one(t);
        }
        for t in skipped.into_iter().rev() {
          unread_one(t);
        }
        let empty_noalign = match read_non_blank_non_relax()? {
          Some(t) => {
            let is_cr = t.defined_as(&T_CS!("\\lx@hidden@cr"));
            unread_one(t);
            is_cr
          },
          None => false,
        };
        if empty_noalign && !kernel_tabularcr {
          Error!("expected", "{", "Missing { inserted");
        }
        let mut body = Vec::new();
        if !empty_noalign {
          scan_left_brace()?;
          // The one-frame reader shape of `predigest_box_contents_in_mode`:
          // execute the material (so `\ifnum0=`}` consumes its char-constant
          // `}` during expansion) and STOP at the `}` that closes the group
          // without invoking it — the alignment's own cell machinery must not
          // see it as a cell end.
          bgroup();
          // tex.web §15513: `\noalign` material runs in -vmode; bound in the
          // group's own frame, so `egroup` below restores the cell mode.
          assign_frame_value_sym(pin!("MODE"), "internal_vertical");
          let level = get_frame_depth();
          new_local_box_list();
          let stashed_before = fatal_stashed();
          loop {
            let next = match get_pending_comment() {
              Some(comment) => Some(comment),
              None => read_x_token(Some(true), false, None)?,
            };
            let Some(token) = next else { break };
            if is_right_brace(&token) && level >= get_frame_depth() {
              break;
            }
            check_timeout()?;
            // (a resource Fatal a binding caught ends it, as its input ended in Perl: `fatal_stashed`)
            if stashed_while_read(stashed_before)? {
              break;
            }
            extend_box_list(invoke_token(&token)?);
            if stashed_while_read(stashed_before)? {
              break;
            }
          }
          body = expire_local_box_list();
          egroup()?;
        }
        // As `digest` does: a single box stands alone (the rule-only
        // `\noalign{\hrule}` becomes the next row's border via that shape).
        let r: Digested = if body.len() == 1 {
          body.pop().unwrap()
        } else {
          List::new(body).into()
        };
        alignment.end_row()?;
        expire_local_box_list();
        // A `\noalign`'s material is digested as a row ended by `\cr`, but it ends no row (vtype `noalign`: no
        // `\everycr` after it, tex.web §1133).
        return Ok((Some(r), Some(T_CS!("\\cr")), some!("noalign"), false)); // Pretend this is a whole
      // row???
      } else if token.defined_as(&T_CS!("\\lx@hidden@noalign")) {
        // \puts something in vertical list. Perl L389 uses `defined_as`.
        //         Debug("Halign $alignment: COLUMN invisible noalign") if $LaTeXML::DEBUG{halign};
        let invoked = invoke_token(token)?;
        label_first |= invoked.iter().any(holds_preserved_box);
        extend_box_list(invoked);
      } else {
        break;
      }
    }
    // The peek is over: back to the cell mode (tex.web `init_row`/`init_col`,
    // §15532/§15560) in the frame that set the override, before the cell
    // group opens below.
    drop(peek_mode.take());
    //     Debug("Halign $alignment: COLUMN end scan at " . Stringify($token)) if
    // $LaTeXML::DEBUG{halign};
    // Perl L395: $token->defined_as(T_END) — recognizes \egroup as column end (any catcode-2 character, §1068)
    // …where a row begins (tex.web §785 `align_peek`). After an `&` the cell begins untested (§791, §788): the brace closes
    // a group of the u-part (1306.3000, tap.tex's `\begincell#\endcell`), or the alignment if that left none open.
    let head_is_brace = last_token.as_ref().is_some_and(is_right_brace);
    // A `\label`, which the peek takes for the row, is a cell's first command in TeX (`\label{a}}{Y`, 1402.1565,
    // 1511.00193).
    let brace_heads_a_later_cell = head_is_brace && (label_first || alignment.borrow().is_in_row());
    let last_is_end = (head_is_brace && !brace_heads_a_later_cell)
      || last_token == Some(T_CS!("\\lx@close@alignment"));
    if last_token.is_none() || last_is_end {
      // Material between the last row and the alignment's end — a `\label` after the final `\\` (`… \\ \label{c}
      // \end{eqnarray*}`, 1206.1393, where `\eqnarray` set `\@currentlabel` and pdflatex resolves it) — has no next
      // cell to carry it: the row above keeps what must reach the document (`alignmentPreserve`), as `\noalign`
      // material after the last row stays in the list after it. Perl drops it (KNOWN_PERL_ERRORS #1182).
      let (trailing, dropped): (Vec<Digested>, Vec<Digested>) = expire_local_box_list()
        .into_iter()
        .partition(|item| item.get_property_bool("alignmentPreserve"));
      // The input ran out inside a cell (pdflatex: "no legal \end found"): its text is dropped, as Perl drops it, and
      // counted (RED alignment_open_at_end_of_input_drops_its_text_red; 2404.16055).
      if last_token.is_none() && dropped.iter().any(typesets_content) {
        let words = ink_words(&dropped);
        let first = words
          .iter()
          .take(8)
          .map(String::as_str)
          .collect::<Vec<_>>()
          .join(" ");
        Warn!(
          "unexpected",
          "alignment",
          s!(
            "An alignment still open at the end of input drops its last cell's text, {} word(s): {first}{}",
            words.len(),
            if words.len() > 8 { " …" } else { "" }
          )
        );
      }
      if !trailing.is_empty()
        && let Some(row) = alignment
          .borrow_mut()
          .rows_mut()
          .iter_mut()
          .rev()
          .find(|row| !row.is_pseudo())
      {
        row.after.extend(trailing);
      }
      return Ok((None, last_token, None, false));
    }
    // Next column, unless spanning (then combine columns)
    if spanning {
      spanning = false;
      alignment.borrow_mut().next_column()?;
    } else {
      alignment.start_column(false)?;
    }
    // An `\omit`ted cell that ends at once (`\omit\span`, latex.ltx `\multispan`; an empty `\omit&`) has nothing to
    // box as text: no empty box for each spanned column.
    if last_token
      .as_ref()
      .is_some_and(|t| is_column_end(t).is_some())
      && let Some(column) = alignment.borrow_mut().current_column()
    {
      column.omit_text_box = false;
    }
    // Push before template,  Marker and put the token back
    let to_unread = Tokens!(
      alignment.borrow_mut().get_column_before(),
      T_MARKER!("before-column"),
      last_token.unwrap()
    );
    // eprintln!("Halign: COLUMN preload at {}", to_unread.stringify());
    unread(to_unread);
    let cell_level = get_boxing_level();
    while let Some(token) = read_x_token(Some(true), false, Some(false))? {
      // (Perl's `Fatal` empties the input, Error.pm:313 `hardYankProcessing`, so its loop ends; ours raises the stashed one)
      check_timeout_reading()?;
      if align_error(&token)? {
        continue;
      }
      if brace_heads_a_later_cell && is_right_brace(&token) && get_boxing_level() == cell_level {
        expire_local_box_list();
        return Ok((None, Some(token), None, false));
      }
      if let Some((_atoken, vtype, hidden)) = is_column_end(&token) {
        if vtype == "span" {
          // next column, but continue accumulating
          // Debug("Halign $alignment: COLUMN span") if $LaTeXML::DEBUG{halign};
          spanning = true;
          break;
        } else {
          // Debug("Halign $alignment: COLUMN ended with " . Stringify($token) . "\n"
          //     . "  => " . ToString(List(@LaTeXML::LIST))) if $LaTeXML::DEBUG{halign};
          alignment
            .borrow_mut()
            .get_properties_mut()
            .remove(MULTICOLUMN_OMITS);
          alignment.finish_cell_group()?;
          let current_list = expire_local_box_list();
          let mut out_list = List::new(current_list);
          out_list.mode = Some(if ismath { TexMode::Math } else { TexMode::Text });
          return Ok((
            Some(out_list.into()),
            Some(token),
            Some(String::from(vtype)),
            hidden,
          ));
        }
      // DG: Note this block is commented out as clippy warned it has the exact identical logic
      // as the "all other cases" else that follows it
      //
      // } else if token == T_CS!("\\lx@hidden@noalign") { //  \puts something in vertical list
      //   // Debug("Halign $alignment: COLUMN invisible noalign") if $LaTeXML::DEBUG{halign};
      //   let invoked = stomach.invoke_token(&token)?;
      //   stomach.box_list.extend(invoked.into_iter());
      } else if lookup_bool_sym(pin!("lx@template@has@braces")) && closes_template_brace(&token) {
        write_template_braces();
      } else {
        // Else, we're getting some actual content for the column
        let invoked = invoke_token(&token)?;
        extend_box_list(invoked);
        // eprintln!("Halign: COLUMN {} ==> {}",token.stringify(),
        // List::new(stomach.box_list.clone()).stringify()); //       if
        // $LaTeXML::DEBUG{halign};
      }
    }
  }
}

/// A column template cut into what [`trim_column_template`] compares: a control sequence with the `{…}` and `[…]` after
/// it, else one token. A group the template leaves open (`\vtop{`) is no argument.
fn template_pieces(tokens: &[Token]) -> Vec<Range<usize>> {
  let step = |t: &Token| match t.get_catcode() {
    Catcode::BEGIN => 1,
    Catcode::END => -1,
    _ => 0,
  };
  let argument_end = |from: usize| -> Option<usize> {
    let first = tokens.get(from)?;
    let bracket = *first == T_OTHER!("[");
    if !bracket && step(first) != 1 {
      return None;
    }
    let mut level = 0;
    for (at, t) in tokens.iter().enumerate().skip(from) {
      level += step(t);
      if level < 0 {
        return None;
      }
      if level == 0 && (!bracket || *t == T_OTHER!("]")) {
        return Some(at + 1);
      }
    }
    None
  };
  let mut pieces = Vec::with_capacity(tokens.len());
  let mut at = 0;
  while at < tokens.len() {
    let mut end = at + 1;
    if tokens[at].get_catcode() == Catcode::CS {
      while let Some(next) = argument_end(end) {
        end = next;
      }
    }
    pieces.push(at..end);
    at = end;
  }
  pieces
}

/// What a `\hspace{3pt}` of a column template comes back as: `\hskip 3.0pt`.
fn template_skip_reversion(piece: &[Token]) -> Option<Vec<Token>> {
  let (command, length) = piece.split_first()?;
  let length = Tokens::from(length.to_vec()).to_string();
  let length = length.trim_matches(['{', '}', ' ']);
  if !command.defined_as(&T_CS!("\\hspace")) || !Dimension::is_spec(length) {
    return None;
  }
  let mut skip = vec![T_CS!("\\hskip")];
  skip.extend(length.parse::<Dimension>().ok()?.revert().ok()?.unlist());
  Some(skip)
}

// This attempts to trim off the column template parts from contents of the full column,
// leaving only the author supplied part for a sensible reversion.
// It's not nearly clever enough, given that macros can be in the template,
// but works surprisingly well so far.
// A better alternative might be based on sneaking some Marker tokens/boxes through
// but they would likely interfere with the macros tehmselves.
// Perl compares token by token, so an argument of a macro that is not in the cell (`D{.}{.}{1}`, `\hspace{3pt}`) ate the
// cell's own `1` or `3` (KNOWN_PERL_ERRORS #1562; astro-ph0610769): a control sequence goes with its arguments.
pub fn trim_column_template(mut alignment: RefMut<Alignment>, tokens: Tokens) -> Tokens {
  if let Some(row) = alignment.current_row()
    && row.is_pseudo()
  {
    return tokens;
  }
  let pre = alignment.get_column_before().unlist();
  let post = alignment.get_column_after().unlist();
  let mut tks_vec = tokens.unlist();
  let mut start = 0;
  for piece in template_pieces(&pre) {
    if piece.len() > 1 && tks_vec.get(start) != Some(&pre[piece.start]) {
      continue;
    }
    for t in &pre[piece] {
      if tks_vec.get(start) == Some(t) {
        start += 1;
      }
    }
  }
  tks_vec.drain(..start);
  for piece in template_pieces(&post).into_iter().rev() {
    if tks_vec.ends_with(&post[piece.clone()]) {
      tks_vec.truncate(tks_vec.len() - piece.len());
    } else if let Some(skip) = template_skip_reversion(&post[piece])
      && tks_vec.ends_with(&skip)
    {
      tks_vec.truncate(tks_vec.len() - skip.len());
    }
  }
  //   Debug("  Trimmed: " . ToString(Tokens(@tokens))) if $LaTeXML::DEBUG{halign};
  Tokens::new(tks_vec)
}
// Given the boxes for an alignment cell,
// extract & remove the various fills and rules from the ends to annotate the cell structure
/// True when a column's `after` template carries real content *after* its
/// trailing fill, so the fill no longer centers the cell.
///
/// The `array`-package `!{<filler>}` (`array.sty` `DefColumnType('!{}')` →
/// `addBetweenColumn`) appends `\lx@intercol <filler> \lx@intercol` past the
/// column's `\hfil`; when `<filler>` is real content (e.g. a math `|`) Perl's
/// back-scan meets it before the fill and leaves the cell right-aligned
/// (dginev#742). A plain `|` rule digests to `\vrule\relax`, which is skippable
/// and must NOT count as defeating — that cell stays centered with a `border`.
/// The skippable set matches [`intercol_reachable_in_before`]'s left-scan.
fn template_after_fill_defeated(after: &Option<Tokens>) -> bool {
  let Some(toks) = after else { return false };
  let toks = toks.unlist_ref();
  // Index of the last fill in the template, read as `has_after_fill` reads it ([`is_fill`]).
  let last_fill = toks.iter().rposition(is_fill);
  let Some(fill_idx) = last_fill else {
    return false;
  };
  toks.iter().skip(fill_idx + 1).any(|tok| {
    let s = tok.to_string();
    !(s == "\\lx@intercol"
      || s.contains("intercol")
      || s == "\\lx@column@trimright"
      || s == "\\relax"
      || s == "\\hfil"
      || s == "\\hfill"
      || s == "\\hskip"
      || s.trim().is_empty()
      || is_column_rule_token(&s))
  })
}

/// The colour a rule box carries for its border (`border_color`: colortbl's `|`), `None` the default ink.
fn rule_border_color(rule: &Digested) -> Option<String> {
  match rule.get_property("border_color").as_deref() {
    Some(Stored::String(color)) => Some(with(*color, str::to_string)),
    _ => None,
  }
}

/// Perl's `extractAlignmentColumn` (TeX_Tables.pool.ltxml:466): `None` where the cell has no column to go in. A cell
/// a Fatal left (`salvaged`) reads its start column and math-ness from its alignment, not from the frames the Fatal
/// left, which are the innermost cell's (OD #251; 2508.07005, 1903.08357, 2512.02946, 2308.08362, 2003.09520).
pub fn extract_alignment_column(
  mut alignment: RefMut<Alignment>,
  in_box: Digested,
  salvaged: bool,
) -> Result<Option<Digested>> {
  let mut boxes = VecDeque::new();
  boxes.extend(in_box.unlist());
  let source = alignment.is_halign.then_some(in_box);
  //Note: $n0,$n1 is a VERY round-about way of tracking the column spanning!
  let (is_math, n0) = if salvaged {
    (alignment.cell_in_math(), alignment.cell_start_column() + 1)
  } else {
    (
      lookup_bool_sym(pin!("IN_MATH")),
      lookup_int("alignmentStartColumn") as usize + 1,
    )
  };
  let n1 = alignment.current_column_number();

  // --- Read phase: extract values from colspec, then drop the borrow ---
  let (initial_align, tabskip_clone, is_omitted, has_before_fill, has_after_fill, old_border);
  let after_fill_defeated;
  {
    let Some(colspec) = alignment.get_column(n0) else {
      return Ok(None);
    };
    initial_align = colspec.align.clone().unwrap_or(Align::Left);
    tabskip_clone = colspec.tabskip;
    is_omitted = colspec.omitted;
    old_border = colspec.border.clone();
    has_before_fill = colspec
      .before
      .as_ref()
      .map(|b| b.unlist_ref().iter().any(is_fill))
      .unwrap_or(false);
    has_after_fill = colspec
      .after
      .as_ref()
      .map(|a| a.unlist_ref().iter().any(is_fill))
      .unwrap_or(false);
    // The trailing `\hfil` is *defeated* when the column's `after` template
    // carries real content after it — the `array`-package `!{|}` appends
    // `\lx@intercol <filler> \lx@intercol` past the fill (e.g. a math `|`),
    // dginev#742. Perl leaves such a cell right-aligned because its back-scan
    // hits that content before the trailing fill. A plain `|` rule
    // (`\vrule\relax`) does NOT defeat it — the rule is skippable and the cell
    // stays centered (Perl `cc|c` → `align="center" border="r"`).
    after_fill_defeated = template_after_fill_defeated(&colspec.after);
  } // colspec borrow dropped

  let mut align = initial_align;
  let mut border = String::new();
  let (mut left_color, mut right_color) = (None, None);
  // A side's rules are dashed when each is (arydshln's `:`, `\lx@adl@vdashrule`).
  let (mut left_dashed, mut right_dashed) = (true, true);
  let mut saveleft = VecDeque::new();
  let mut saveright = VecDeque::new();
  // the space after the rule on this column's left (`after_rule`, below)
  let mut lspaces: Vec<Digested> = alignment
    .get_column(n0)
    .and_then(|column| column.lspaces.take())
    .map(|spaces| spaces.unlist())
    .unwrap_or_default();
  let mut rspaces: Vec<Digested> = Vec::new();
  let mut after_rule: Vec<Digested> = Vec::new();
  // Perl L487-489: lspaces to transfer to previous column when vrule found
  let mut prev_rspaces_transfer: Option<Vec<Digested>> = None;

  // Perl L476-477: add tabskip as spacing text to lspaces
  // Create a Tbox with Unicode space characters directly, rather than
  // going through \hskip digestion (which can produce nbsp via constructor).
  if let Some(skip) = &tabskip_clone
    && skip.value_of() != 0
  {
    let dim = Dimension::new(skip.value_of());
    // DIGEST time: `lookup_font()` already IS this box's font (it is the very
    // font the Tbox below is built with), so the ambient read is correct here.
    let spaces = crate::tex_glue::dimension_to_spaces(dim, None);
    if !spaces.is_empty() {
      let tbox = Tbox {
        text: pin(&spaces),
        font: lookup_font().unwrap_or_default(),
        ..Tbox::default()
      };
      lspaces.push(Digested::from(tbox));
    }
  }
  // Determine expected alignment from template fills, as a fallback for when
  // the trailing fill box is lost during digestion (known issue with nested \hbox groups).
  // A trailing fill *defeated* by inserted `!{}` content (dginev#742) is not a
  // real centering fill — treat it as absent so the fallback does not restore
  // Center over the Perl-faithful Right.
  let effective_after_fill = has_after_fill && !after_fill_defeated;
  let expected_from_template = match (has_before_fill, effective_after_fill) {
    (true, true) => Some(Align::Center),
    (false, true) => Some(Align::Left),
    (true, false) => Some(Align::Right),
    (false, false) => None,
  };
  // The text box of an `\omit` cell (`Alignment::get_column_before`) holds the cell's material: its leading and
  // trailing fill glue are the cell's, read below as the cell's alignment.
  if (n0..=n1.max(n0)).any(|n| {
    alignment
      .get_column(n)
      .is_some_and(|column| column.omit_text_box)
  }) {
    hoist_omit_text_box_fills(&mut boxes);
  }
  // --- Scan phase: peel boxes from both sides ---
  while let Some(front_box) = boxes.pop_front() {
    match front_box.data() {
      DigestedData::List(_) => {
        for fbox in front_box.unlist().into_iter().rev() {
          boxes.push_front(fbox);
        }
      },
      _ if front_box.get_property("isFill").is_some() => {
        align = Align::Right;
        break;
      },
      _ if front_box.get_property("isVerticalRule").is_some() => {
        border.push('l');
        // the rule drawn last is on top: its own colour (colortbl's `|`, colortbl_sty.rs) is the side's
        left_color = rule_border_color(&front_box);
        left_dashed &= front_box.get_property_bool("border_dashed");
        // Perl L487-489: space before | ? move lspaces to previous column's rspaces
        if !lspaces.is_empty() {
          prev_rspaces_transfer = Some(std::mem::take(&mut lspaces));
        }
      },
      // A phantom with a width is the cell's content, as in TeX — not padding, which a column takes at its widest
      // cell's, nor skippable material the peel goes past (a TikZ `align=` line opening with `\phantom` shifted the
      // whole column, 2605.03603).
      _ if is_phantom_with_width(&front_box) => {
        boxes.push_front(front_box);
        break;
      },
      _ if front_box.get_property("isSpace").is_some()
        && front_box.get_property("isVerticalSpace").is_none() =>
      {
        lspaces.push(front_box);
      },
      item
        if front_box.get_property("isHorizontalRule").is_some()
          || front_box.get_property("alignmentSkippable").is_some()
          || matches!(item, DigestedData::Comment(_))
          || front_box.is_empty()?
          || front_box.is_strut() =>
      {
        // in source order, as Perl's `push(@saveleft, …)` (TeX_Tables.pool.ltxml:504): a row head's
        // `\label{}\label{a}` keeps `a` last (2606.01986, 2606.10944)
        saveleft.push_back(front_box)
      },
      _ => {
        boxes.push_front(front_box);
        break;
      },
    }
  }
  while let Some(last_box) = boxes.pop_back() {
    match last_box.data() {
      DigestedData::List(_) => {
        for lbox in last_box.unlist().into_iter() {
          boxes.push_back(lbox);
        }
      },
      _ if last_box.get_property("isFill").is_some() => {
        if align == Align::Right {
          align = Align::Center
        };
        break;
      },
      _ if last_box.get_property("isVerticalRule").is_some() => {
        if !border.contains('r') {
          right_color = rule_border_color(&last_box);
        }
        border.push('r');
        right_dashed &= last_box.get_property_bool("border_dashed");
        // Perl L516 drops the space after a rule, "should save for next column?": it is the next column's
        // (KNOWN_PERL_ERRORS #1591; 2311.14581, 1810.05636).
        after_rule.splice(0..0, std::mem::take(&mut rspaces));
      },
      _ if is_phantom_with_width(&last_box) => {
        boxes.push_back(last_box);
        break;
      },
      _ if last_box.get_property("isSpace").is_some()
        && last_box.get_property("isVerticalSpace").is_none() =>
      {
        rspaces.insert(0, last_box);
      },
      item
        if last_box.get_property("isHorizontalRule").is_some()
          || last_box.get_property("alignmentSkippable").is_some()
          || matches!(item, DigestedData::Comment(_))
          || last_box.is_empty()?
          || last_box.is_strut() =>
      {
        saveright.push_front(last_box);
      },
      _ => {
        boxes.push_back(last_box);
        break;
      },
    }
  }
  // Fallback: if only one fill was found but the template expects two, use template's alignment.
  if !is_omitted
    && let Some(expected) = expected_from_template
    && ((align == Align::Right && expected == Align::Center)
      || (align == Align::Left && expected != Align::Left))
  {
    align = expected;
  }
  // Replacing boxes with the fil padding & vertical rules stripped off
  let mut final_boxes = Vec::from(saveleft);
  final_boxes.extend(boxes);
  final_boxes.extend(saveright);
  let mut boxes_list = List::new(final_boxes);
  boxes_list.mode = Some(if is_math {
    TexMode::Math
  } else {
    TexMode::Text
  });
  let digested_out = Digested::from(boxes_list);

  // --- Write phase: apply to previous column (Perl L487-489) ---
  if let Some(transfer) = prev_rspaces_transfer
    && n0 >= 2
    && let Some(prev_col) = alignment.get_column(n0 - 1)
  {
    // Perl: $$prev{rspaces} = List(($$prev{rspaces} || ()), @lspaces)
    let mut all_rspaces = Vec::new();
    if let Some(existing) = prev_col.rspaces.take() {
      all_rspaces.extend(existing.unlist());
    }
    all_rspaces.extend(transfer);
    prev_col.rspaces = Some(List::new(all_rspaces).into());
  }

  if !after_rule.is_empty() {
    match alignment.get_column(n1.max(n0) + 1) {
      Some(next) => next.lspaces = Some(List::new(after_rule).into()),
      None => rspaces.extend(after_rule),
    }
  }

  // --- Write phase: apply to current column ---
  let in_thead = alignment.is_in_tabular_head();
  {
    let colspec = alignment.get_column(n0).unwrap();
    let is_justify = align == Align::Justify;
    colspec.align = Some(align);
    if !is_justify {
      colspec.width = None;
    }
    colspec.border = old_border;
    let (left, right): (String, String) = border.chars().partition(|c| matches!(c, 'l' | 'L'));
    colspec.add_border(&left, left_color.as_deref(), left_dashed);
    colspec.add_border(&right, right_color.as_deref(), right_dashed);
    colspec.boxes = Some(digested_out.clone());
    colspec.source = source;
    // Perl L526-527: store lspaces/rspaces
    if !lspaces.is_empty() {
      colspec.lspaces = Some(List::new(lspaces).into());
    }
    if !rspaces.is_empty() {
      colspec.rspaces = Some(List::new(rspaces).into());
    }
    colspec.colspan = Some(if n1 >= n0 { n1 - n0 + 1 } else { 1 });
    // Perl L530-534: mark thead columns
    if in_thead {
      colspec.thead_in_column = true;
    }
  }
  // Mark skipped (spanned) columns
  for i in (n0 + 1)..=n1 {
    if let Some(c) = alignment.get_column(i) {
      c.skipped = true;
    }
  }
  Ok(Some(digested_out))
}

// #######
// Support for \\[dim] .... TO BE WORKED OUT!
// NOTE that this does NOT skip spaces before * or []!!!!!
//  As if: \lx@alignment@newline OptionalMatch:* [Dimension]
// Read arguments for \\, namely * and/or [Dimension]
// BUT optionally do it while skipping spaces (latex style) or not (ams style)
// Perl pool:557-571 looks `Alignment` up but never uses it: `\\` outside
// any alignment still reads its `*`/`[dim]` and expands to nothing harmful.
// A former Rust-only `Err` here fired for every `\nl`/`\\` inside a
// not-yet-open table body (aguplus `planotable` collects `\tablehead{… & …}`
// and `\nl` rows before its `\halign` opens — witness aguplus/plano).
/// A `\\` met inside a brace group within an alignment cell — real TeX's
/// `{\ifnum0=`}\fi` guard (latex.ltx:16583-16594 `\@tabularcr`/`\@arraycr`)
/// keeps the `\cr` from ending the row while `align_state ≠ 0`, and pdflatex
/// then reports "Misplaced \cr" for a plain tabular. tabularray reads its
/// body itself and makes such a `\\` a line break INSIDE the cell
/// (ProfSio.sty:2917 `\SetCell{l}{… \\ …}` and `{Consignes\\ \\ …}` cells,
/// ProfSio manuals). Ending the row here instead misread the cell's closing
/// `}` as the alignment's `\egroup` ("Attempt to close non-boxing group",
/// "Attempt to end mode restricted_horizontal", stray `&`) — Perl silently
/// truncates the table. An in-cell break is the faithful reading for
/// tabularray and the benign recovery for a plain tabular. The break is the kernel's
/// `\lx@newline` (what `\\` means outside an alignment, sect01.rs), not `\newline`: a
/// column's `\let\newline\\` (1901.05279's `>{\centering\let\newline\\…}m{…}` type) made
/// `\newline` this very `\\` again, an expansion loop (`Fatal:Timeout:Recursion`). The
/// `*` (no page break, dropped) and `[dim]` were read already: the dimension goes on to the break, and without one a
/// `\relax` keeps `\lx@newline` from reading a later `[…]` of the text (`c\\[2pt] [d]`).
fn in_cell_newline(optional: Option<Tokens>) -> Tokens {
  let mut tokens = vec![T_CS!("\\lx@newline")];
  match optional {
    Some(dimension) => {
      tokens.push(T_OTHER!("["));
      tokens.extend(dimension.unlist());
      tokens.push(T_OTHER!("]"));
    },
    None => tokens.push(T_CS!("\\relax")),
  }
  Tokens::new(tokens)
}

/// True while the reader sits inside a user brace group of the current cell:
/// a small positive `align_group_count`. The template-scanning mask parks the
/// count at 1000000 (tex.web §789's own value) between a `&` and the next
/// column's `before-column` marker, so a `\\` that follows an empty cell
/// (`S & \\`) sees the mask, not a group.
fn inside_cell_group() -> bool {
  let c = align_group_count();
  c > 0 && c < 500_000
}

/// `token` is the `\\` of the kernel's text tabular, whose `\@tabularcr` opens with `{\ifnum0=`}\fi` (latex.ltx:16590):
/// it gives the brace a `\noalign` or a box before it looks for. array.sty's (array.sty:247) gives none.
fn opens_a_brace(token: &Token) -> bool {
  let tabularcr = T_CS!("\\@tabularcr");
  x_equals(token, &tabularcr)
    && !package_loaded("array")
    && lookup_alignment()
      .and_then(|alignment| {
        alignment.alignment_cell().map(|cell| {
          matches!(cell.borrow().get_property("row_end").as_deref(),
          Some(Stored::Token(t)) if *t == tabularcr)
        })
      })
      .unwrap_or(false)
}

/// A box's brace is looked for (tex.web §645) and the row's `\\` is next (past spaces and `\relax`): the brace it opens
/// is the box's, closed before the `\cr`, so the box is empty and the row ends (1712.06366).
pub fn give_the_box_a_row_ends_brace() -> Result<()> {
  let mut skipped = Vec::new();
  while let Some(token) = read_token()? {
    if token.get_catcode() == Catcode::SPACE || token.defined_as(&TOKEN_RELAX) {
      skipped.push(token);
      continue;
    }
    unread_one(token);
    if opens_a_brace(&token) {
      unread(Tokens!(T_BEGIN!(), T_END!()));
    }
    break;
  }
  unread_vec(skipped);
  Ok(())
}

/// The row end `\\[<dim>]` expands to: `\lx@hidden@cr{<marker>}`. The optional
/// length is read here, a `\dimen` as `\@xtabularcr`'s `\ifdim #1>\z@`
/// (latex.ltx:16590-16602) reads it, and what follows it in the brackets is
/// dropped with a warning: the marker sits inside `\lx@hidden@cr`'s argument,
/// whose rest nobody reads (OXIDIZED_DESIGN #317).
fn alignment_newline_tokens(optional: Option<Tokens>) -> Result<Tokens> {
  let mut tokens = vec![T_CS!("\\lx@hidden@cr"), T_BEGIN!()];
  if let Some(opt_tks) = optional {
    // TeX's scan, not calc's: the space goes to `\vskip#1` or `\@tempdima#1` (amsmath.sty:1181-1182
    // `\noalign{\vskip#1\relax}`, latex.ltx's `\@argarraycr`), which calc never evaluates (2606.21036's
    // `\\[-\belowdisplayskip\vspace{-1em}]` under calc).
    let (value, tail) = read_braced(opt_tks, || read_value(RegisterType::Dimension))?;
    drop_argument_tail(&T_CS!("\\\\"), tail, BETWEEN_ALIGNMENT_ROWS);
    tokens.push(T_CS!("\\lx@alignment@newline@markertall"));
    tokens.push(T_BEGIN!());
    tokens.extend(value.revert()?.unlist());
    tokens.push(T_END!());
  } else {
    tokens.push(T_CS!("\\lx@alignment@newline@marker"));
  }
  tokens.push(T_END!());
  Ok(Tokens::new(tokens))
}

/// An alignment's `\\`, expanded: its `*` and `[<dim>]` read with the alignment's tabs disabled (`read_newline_args`,
/// latex.ltx's `{\ifnum0=`}\fi` guard), then the row end, followed by `then` — or, inside a group in a cell, a line break
/// (no row end, no `then`). `\lx@alignment@newline` and `@noskip` follow it with nothing; `{numcases}`'s `\\` with the
/// left-hand side that opens each row (cases_sty.rs).
pub fn alignment_newline_then(skipspaces: bool, then: &[Token]) -> Result<Tokens> {
  let (_star, optional) = read_newline_args(skipspaces)?;
  if inside_cell_group() {
    return Ok(in_cell_newline(optional));
  }
  let mut tokens = alignment_newline_tokens(optional)?.unlist();
  tokens.extend_from_slice(then);
  Ok(Tokens::new(tokens))
}

fn read_newline_args(skipspaces: bool) -> Result<(bool, Option<Tokens>)> {
  local_align_group_count(1000000);
  if skipspaces {
    skip_spaces()?;
  }
  let (mut star, mut optional) = (false, None);
  let mut next_opt = read_token()?;
  if next_opt == Some(T_OTHER!("*")) {
    star = true;
    if skipspaces {
      skip_spaces()?;
    }
    next_opt = read_token()?;
  }
  if next_opt == Some(T_OTHER!("[")) {
    optional = Some(read_until(&Tokens!(T_OTHER!("]")))?.unwrap_or_default());
    next_opt = None;
  }
  if let Some(next) = next_opt {
    unread_one(next);
  }
  expire_align_group_count();
  Ok((star, optional))
}

/// The alignment whose rows a rule marker (`\hline`'s `\@@alignment@hline`, `\cline`, an `\hrule`) borders: the
/// current one, except inside a misplaced `\noalign`'s body, where TeX's `\hrule` errors in the cell and draws nothing
/// (tex.web §1126/§1129; see `\noalign`). A stray `\cline`/`\hline` there used to stack `border="bbbb…"`
/// (2306.10087). Guard: `perfect_kernel_batch65::misplaced_hline_in_a_cell_draws_no_rule`.
pub fn alignment_to_rule() -> Option<Digested> {
  lookup_alignment().filter(|_| !lookup_bool("lx@noalign@misplaced"))
}

/// The columns a `\cline{<spec>}` rules (`1-2`, `1-2,4`; Perl's `\@cline`, latex_constructs.pool.ltxml:3709), as
/// arydshln's `\cdashline` reads them too.
pub fn cline_columns(cols: &str) -> Vec<usize> {
  let mut cols_vec = Vec::new();
  // Cap individual `\cline` range spans to avoid OOM DoS on hostile inputs
  // like `\cline{1-1000000000}`; no real LaTeX table has >10,000 columns.
  const MAX_CLINE_COL: usize = 10_000;
  let push_range = |cols_vec: &mut Vec<usize>, from: Option<usize>, this_num: usize| {
    if let Some(from_num) = from {
      let end = this_num.min(from_num.saturating_add(MAX_CLINE_COL));
      for num_in_range in from_num..=end {
        cols_vec.push(num_in_range);
      }
    } else {
      cols_vec.push(this_num);
    }
  };
  let mut from: Option<usize> = None;
  let mut num = String::new();
  for c_next in cols.chars() {
    match c_next {
      ',' => {
        if !num.is_empty() {
          if let Ok(this_num) = num.parse::<usize>() {
            push_range(&mut cols_vec, from, this_num);
          }
          from = None;
          num.clear();
        }
      },
      '-' => {
        // `\cline{-3}` (no leading number) is malformed but appears in
        // the wild; treat it as `\cline{1-3}` rather than panicking.
        from = Some(num.parse::<usize>().unwrap_or(1));
        num.clear();
      },
      c if c.is_ascii_digit() => num.push(c_next),
      _ => break,
    }
  }
  if !num.is_empty()
    && let Ok(this_num) = num.parse::<usize>()
  {
    push_range(&mut cols_vec, from, this_num);
  }
  cols_vec
}

/// The group-local flag of [`report_misplaced_alignment`]: a misplaced alignment command was reported in this group.
const MISPLACED_ALIGNMENT: &str = "lx@misplaced@alignment";

/// Report a misplaced `\noalign`, `\omit` or `\span` (tex.web §1127-1129 `align_error`/`no_align_error`/`omit_error`;
/// none changes a meaning, as in TeX). The first in a group is an Error; the later ones in that group, and its stray
/// `&`s, are its cascade and Warnings: Perl's recovery reports the first and `\let`s `&`/`\noalign`/`\omit`/`\span` to
/// `\relax` in a group around the rest (TeX_Tables.pool:120-135), so they are silent there; TeX reports each, but its
/// 100-error stop counts one paragraph (tex.web §76, reset by §1096 `end_graf`) and every `\hline`'s `\hrule` ends one,
/// where a document-wide count of 100 (Perl's, `Fatal:TooManyErrors`) made a table read outside any alignment fatal:
/// 107 of run 340's 287 Error→Fatal papers (astro-ph0407419 pasj00 without its class, 1405.2337, 1411.6016; 64ze, with
/// Perl's `\let`s, gave 13 errors on astro-ph0407419; 65b, each an Error, 101 + Fatal). A new alignment clears the
/// flag in its own group ([`alignment_bindings`]); at top level the group is the document body, the flag cleared at
/// `\begin{document}` ([`end_misplaced_alignment_cascade`]). Guards
/// `perfect_kernel_batch65h::{misplaced_alignment_cascade_is_one_error,
/// misplaced_alignment_cascade_ends_with_its_group}`, `perfect_kernel_batch65::misplaced_commands_are_each_reported`.
fn report_misplaced_alignment(cs: &str) -> Result<()> {
  if lookup_bool(MISPLACED_ALIGNMENT) {
    Warn!(
      "unexpected",
      cs,
      format!("{cs} cannot be used here (in the cascade of a misplaced alignment command above)")
    );
  } else {
    Error!("unexpected", cs, format!("{cs} cannot be used here"));
    assign_value(MISPLACED_ALIGNMENT, Stored::Bool(true), None);
  }
  Ok(())
}

/// End the cascade of a misplaced alignment command (`report_misplaced_alignment`) at `\begin{document}`: one in the
/// preamble, where no group closes before the body, does not make the body's first one a Warning.
pub fn end_misplaced_alignment_cascade() {
  assign_value(MISPLACED_ALIGNMENT, Stored::Bool(false), None);
}

/// Report, once per document, that the frozen `\span` stands in for a redefined one: the document's `\span` no longer
/// has the primitive's command code ([`is_column_end`]), so the alignment machinery's own spans (`\multicolumn`,
/// `\multispan`, `\sp@n`; user ruling 2026-10-11) make a recovery TeX does not make (there the author's macro runs and
/// the span breaks: "Misplaced \omit"). Witnesses 1405.2652, 0710.0886, math0409364 (`\span` redefined, `\lefteqn`'s
/// `\multicolumn` in `eqnarray`). Guard: `perfect_kernel_batch65::multicolumn_spans_with_the_frozen_span`.
pub fn report_redefined_span() {
  let redefined = !matches!(is_column_end(&T_CS!("\\span")), Some((_, "span", _)));
  if redefined && !already_reported("lx@frozen@span@reported") {
    Warn!(
      "unexpected",
      "\\span",
      "the document redefines \\span; alignment spans (\\multicolumn, \\multispan) use the primitive (TeX: \
       Misplaced \\omit)"
    );
  }
}

/// The frozen `\span` token, `\lx@span`, for the alignment machinery's own column spans, after
/// [`report_redefined_span`].
pub fn frozen_span() -> Token {
  report_redefined_span();
  T_CS!("\\lx@span")
}

/// True when `t` is a control sequence `\let` to a catcode-PARAM `#` (array.sty's
/// `\@sharp`): tex.web §783 tests the MEANING (`mac_param`) for the template slot.
fn meaning_is_param(t: &Token) -> bool {
  t.get_catcode().is_active_or_cs()
    && matches!(lookup_meaning(t), Some(Stored::Token(m)) if m.get_catcode() == Catcode::PARAM)
}

// Perl TeX_Tables L187-240: Parse an \halign style alignment template from Gullet
pub fn parse_halign_template(whatsit: &mut Whatsit) -> Result<Template> {
  // §774 `init_align`: `scan_spec`, then the `{` as §403 `scan_left_brace` finds it — expanded, past spaces and
  // `\relax` (`\halign\relax{…}`).
  let t = read_non_blank_non_relax()?;
  // tex.web §347: only a `{` CHARACTER moved align_state when it was read
  // (`\bgroup` does not), so only that opener has a `+1` for the after_digest
  // to balance — recorded here, consulted at the decrement. An unconditional
  // decrement drove the OUTER alignment's live count to -1 when a nested
  // `\halign to\linewidth\bgroup` (oz.sty:800 `\z@format`, `op` inside
  // `class`) closed, and the outer's following `\crcr\noalign` was rejected
  // (ozguide). Guard: `perfect_kernel_batch54::nested_halign_bgroup_keeps_the_outer_align_state`.
  let brace_opener = t
    .as_ref()
    .is_some_and(|t| t.get_catcode() == Catcode::BEGIN);
  whatsit.set_property("halign_brace_opener", Stored::Bool(brace_opener));
  // Perl L190: $t->defined_as(T_BEGIN) — checks \let aliases like \bgroup; any catcode-1 character opens it too
  // (§403 `cur_cmd=left_brace`), as the box and `\noalign` openers since 60j.
  if !t.as_ref().is_some_and(is_left_brace) {
    Error!("expected", "\\bgroup", "Missing \\halign box");
    // Put back the token we consumed so it can be handled elsewhere
    if let Some(tok) = t {
      unread(Tokens::from(tok));
    }
    return Ok(Template::default());
  }
  let mut before = true; // true if we're before a # in current column
  let mut pre: Vec<Token> = Vec::new();
  let mut post: Vec<Token> = Vec::new();
  let mut cols: Vec<Cell> = Vec::new();
  let mut repeated = false;
  let mut nonreps: Vec<Cell> = Vec::new();
  let mut tokens: Vec<Token> = Vec::new();
  // Perl L197-198: track tabskip per column
  let mut tabskip = match lookup_register("\\tabskip", Vec::new())? {
    Some(RegisterValue::Glue(g)) => g,
    _ => Glue::new(0),
  };
  let mut nexttabskip = tabskip;
  // Only expand certain things; See TeX book p.238
  local_align_group_count(1000000);
  // tex.web §777 `init_align` scans the preamble at `aligning` status: a file
  // that ends inside it is "File ended while scanning preamble of \halign",
  // and TeX's `\cr}` ends the preamble and the alignment there (§339).
  let aligning = set_scanner_status(ScannerStatus::Aligning, get_current_token());
  loop {
    let t = match read_token()? {
      Some(t) => t,
      None if recover_at_file_end()? == FileEndRecovery::Inserted => continue,
      None => break,
    };
    let cc = t.get_catcode();
    // tex.web §783 `get_preamble_token` dispatches on the command code (`cur_cmd`), like the body's column ends
    // (`gullet::is_column_end`): `\let\myspan\span` expands the next token and `\let\rowEnd=\cr` (an ACTIVE
    // character too: metre's `\obeylines`+`\let\par=\cr` terminator, batch 56bb) ends the preamble, while a
    // `\def\span`/`\def\cr` macro is an ordinary template token, expanded only when the cell is read.
    let column_end = is_column_end(&t).map(|(_, kind, hidden)| (kind, hidden));
    // §783 tests `\tabskip` by command too (`assign_glue`, `tab_skip_code`): a `\let` copy sets it, a macro does not.
    let is_tabskip = t.get_catcode().is_active_or_cs()
      && with_meaning(
        &t,
        |defn| matches!(defn, Some(Stored::Register(r)) if *r.get_cs() == T_CS!("\\tabskip")),
      );
    if is_tabskip {
      // Read the tabskip assignment
      read_keyword(&["="])?;
      nexttabskip = read_glue()?;
    } else if matches!(column_end, Some(("span", _))) {
      // ex-span-ded next token
      let expanded = read_x_token(Some(false), false, None)?;
      if let Some(xt) = expanded {
        unread_one(xt);
      }
    } else if cc == Catcode::PARAM || meaning_is_param(&t) {
      // Found the template's column slot. array.sty's `\@mkpream` builds the
      // template with `\@sharp` (array.sty:97 `\let\@sharp##`, a cs whose
      // MEANING is the `#` placeholder), so a package-assembled `\ialign`
      // (sgame.sty:58, tabularcalc, tabvar, epslatex) carries the slot as that
      // cs; tex.web §783 checks the meaning (`cur_cmd=mac_param`), not the
      // token. Guard: `perfect_kernel_batch54::ialign_template_accepts_the_sharp_placeholder`.
      before = false;
      tokens.push(if cc == Catcode::PARAM { t } else { T_PARAM!() });
    } else if matches!(column_end, Some(("align", _) | ("cr" | "crcr", false))) {
      // End the column
      if before {
        // Leading & means repeated columns
        repeated = true;
        nonreps = std::mem::take(&mut cols);
      } else {
        // Finished column spec; add it
        cols.push(Cell {
          before: if pre.is_empty() {
            None
          } else {
            Some(Tokens::new(before_cell_unlist(std::mem::take(&mut pre))))
          },
          after: if post.is_empty() {
            None
          } else {
            Some(Tokens::new(after_cell_unlist(std::mem::take(&mut post))))
          },
          tabskip: if tabskip.value_of() != 0 {
            Some(tabskip)
          } else {
            None
          },
          tabskip_after: Some(nexttabskip).filter(|skip| skip.value_of() != 0),
          ..Cell::default()
        });
        tabskip = nexttabskip;
        pre.clear();
        post.clear();
        before = true;
      }
      if column_end != Some(("align", false)) {
        break; // \cr or \crcr (explicit or implicit) ends the template
      }
      tokens.push(t);
    } else if before {
      // Other random tokens go into the column's pre-template
      if !pre.is_empty() || cc != Catcode::SPACE {
        pre.push(t);
      }
      tokens.push(t);
    } else {
      // Or the post-template
      if !post.is_empty() || cc != Catcode::SPACE {
        post.push(t);
      }
      tokens.push(t);
    }
  }
  drop(aligning);
  expire_align_group_count();
  // Store the template's token representation for reversion
  let template_tokens = Tokens::new(tokens.clone());
  whatsit.set_property("template_tokens", Stored::Tokens(template_tokens));
  // Now create & return the template object
  let template = if repeated {
    Template::new(TemplateConfig {
      columns: Some(nonreps),
      repeated: cols,
      tokens: Some(tokens),
      ..TemplateConfig::default()
    })
  } else {
    Template::new(TemplateConfig {
      columns: Some(cols),
      tokens: Some(tokens),
      ..TemplateConfig::default()
    })
  };
  Ok(template)
}

// Perl TeX_Tables L735-745: beforeCellUnlist
// Reorder `$ \hfil` → `\hfil $` in template tokens; both by meaning, as Perl's `defined_as` (:762, :774)
fn before_cell_unlist(tokens: Vec<Token>) -> Vec<Token> {
  let mut toks: VecDeque<Token> = tokens.into();
  let mut result = Vec::new();
  while let Some(t) = toks.pop_front() {
    if t.defined_as(&T_MATH!())
      && let Some(hfil) = toks.pop_front_if(|next| next.defined_as(&T_CS!("\\hfil")))
    {
      result.push(hfil); // push \hfil
      toks.push_front(t); // put $ back
      continue;
    }
    result.push(t);
  }
  result
}

// Perl TeX_Tables L747-757: afterCellUnlist
// Reorder `\hfil $` → `$ \hfil` in template tokens (reverse scan)
fn after_cell_unlist(tokens: Vec<Token>) -> Vec<Token> {
  let mut toks: VecDeque<Token> = tokens.into();
  let mut result: VecDeque<Token> = VecDeque::new();
  while let Some(t) = toks.pop_back() {
    if t.defined_as(&T_MATH!())
      && let Some(hfil) = toks.pop_back_if(|prev| prev.defined_as(&T_CS!("\\hfil")))
    {
      result.push_front(hfil); // push \hfil to front
      toks.push_back(t); // put $ back
      continue;
    }
    result.push_front(t);
  }
  result.into()
}

/// tex.web §789: an `\omit` cell is restricted horizontal, its material boxed as text (`Alignment::get_column_before`
/// opens the `\hbox{`, `get_column_after` closes it), but in TeX its fill glue is the cell's, setting the cell flush
/// right or centered (`\omit\hfill $y$`, `\multispan2\hfil … \hfil`, `\omit{\hfill $x$}`: 2306.14299). The box's
/// leading fills (and the spaces before them) go before it and its trailing fills after it, where
/// `extract_alignment_column`'s scan reads the cell's alignment from them, as from an unboxed cell. Only `\hfil` and
/// `\hfill` are fills there (`\hss` leaves no box). Guard
/// `perfect_kernel_batch68z::an_omit_cell_text_box_keeps_the_cell_alignment`.
fn hoist_omit_text_box_fills(boxes: &mut VecDeque<Digested>) {
  let is_hbox = |item: &Digested| match item.data() {
    DigestedData::Whatsit(w) => w
      .try_borrow()
      .is_ok_and(|w| w.get_definition().get_cs_name().as_ref() == "\\hbox"),
    _ => false,
  };
  let is_space = |item: &Digested| {
    item.get_property_bool("isSpace") && !item.get_property_bool("isVerticalSpace")
  };
  let is_fill = |item: &Digested| item.get_property_bool("isFill");
  // The cell's contents, as `\hbox`'s list, the fills cut from its front (`leading`) or back.
  let cut = |item: &Digested, leading: bool| -> Vec<Digested> {
    let DigestedData::Whatsit(w) = item.data() else {
      return Vec::new();
    };
    let Ok(mut w) = w.try_borrow_mut() else {
      return Vec::new();
    };
    let Some(contents) = w.get_arg_mut(2) else {
      return Vec::new();
    };
    // the box's own list, under the lists a group in it leaves (`\omit{\hfill $x$}`: the group's empty `{`/`}`
    // markers stay where they are, for its reversion)
    let mut items: VecDeque<Digested> = contents.unlist().into();
    let mut passed = Vec::new();
    let mut last_fill = 0;
    loop {
      let Some(item) = (if leading {
        items.pop_front()
      } else {
        items.pop_back()
      }) else {
        break;
      };
      if matches!(item.data(), DigestedData::List(_)) {
        let inner = item.unlist();
        if leading {
          for inner in inner.into_iter().rev() {
            items.push_front(inner);
          }
        } else {
          items.extend(inner);
        }
        continue;
      }
      let fill = is_fill(&item);
      let passes = fill || is_space(&item) || item.is_empty().unwrap_or(false);
      passed.push(item);
      if fill {
        last_fill = passed.len();
      } else if !passes {
        break;
      }
    }
    if last_fill == 0 {
      return Vec::new();
    }
    let rest = passed.split_off(last_fill);
    let (mut hoisted, kept): (Vec<Digested>, Vec<Digested>) = passed
      .into_iter()
      .partition(|item| is_fill(item) || is_space(item));
    // what is not hoisted goes back, in order
    for item in kept.into_iter().chain(rest).rev() {
      if leading {
        items.push_front(item);
      } else {
        items.push_back(item);
      }
    }
    if !leading {
      hoisted.reverse();
    }
    let items: Vec<Digested> = items.into();
    let mode = match contents.data() {
      DigestedData::List(list) => list.borrow().mode.clone(),
      _ => None,
    };
    let mut list = List::new(items);
    list.mode = mode;
    *contents = list.into();
    hoisted
  };
  // the box, under the lists the cell's material may be wrapped in
  while let Some(front) = boxes.front()
    && matches!(front.data(), DigestedData::List(_))
  {
    let front = boxes.pop_front().unwrap();
    for item in front.unlist().into_iter().rev() {
      boxes.push_front(item);
    }
  }
  if let Some(front) = boxes.front().cloned()
    && is_hbox(&front)
  {
    for item in cut(&front, true).into_iter().rev() {
      boxes.push_front(item);
    }
  }
  while let Some(back) = boxes.back()
    && matches!(back.data(), DigestedData::List(_))
  {
    let back = boxes.pop_back().unwrap();
    boxes.extend(back.unlist());
  }
  if let Some(back) = boxes.back().cloned()
    && is_hbox(&back)
  {
    boxes.extend(cut(&back, false));
  }
}

/// A box flagged as space with a positive width (tex_box.rs `is_space_flagged_box`: `\phantom`, `\hphantom`):
/// content, not padding. A zero-width one (`\vphantom`, `\mathstrut`) is peeled as before: kept as content it moved a
/// cell's fill alignment and, with it, the header guess; a negative-width phantom (rare) is peeled too.
fn is_phantom_with_width(item: &Digested) -> bool {
  match item.data() {
    DigestedData::Whatsit(w) => w.try_borrow().is_ok_and(|w| {
      crate::tex_box::is_space_flagged_box(&w)
        && matches!(w.get_property("width").as_deref(), Some(Stored::Dimension(width)) if width.value_of() > 0)
    }),
    _ => false,
  }
}

#[cfg(test)]
mod tests {
  use latexml_core::state::{State, StateOptions, set_state};

  use super::*;

  fn setup() {
    // T_CS!, T_MATH! need a thread-local State for string interning.
    set_state(State::new(StateOptions::default()));
  }

  #[test]
  fn before_cell_unlist_reorders_dollar_hfil() {
    setup();
    // `$ \hfil foo` → `\hfil $ foo`
    let input = vec![T_MATH!(), T_CS!("\\hfil"), T_LETTER!("f")];
    let got = before_cell_unlist(input);
    assert_eq!(got, vec![T_CS!("\\hfil"), T_MATH!(), T_LETTER!("f")]);
  }

  #[test]
  fn before_cell_unlist_no_hfil_after_dollar_is_identity() {
    setup();
    let input = vec![T_MATH!(), T_LETTER!("x")];
    let got = before_cell_unlist(input.clone());
    assert_eq!(got, input);
  }

  #[test]
  fn before_cell_unlist_empty_stays_empty() {
    setup();
    assert!(before_cell_unlist(vec![]).is_empty());
  }

  #[test]
  fn before_cell_unlist_hfil_without_dollar_is_identity() {
    setup();
    let input = vec![T_CS!("\\hfil"), T_LETTER!("x")];
    let got = before_cell_unlist(input.clone());
    assert_eq!(got, input);
  }

  #[test]
  fn after_cell_unlist_reorders_hfil_dollar() {
    setup();
    // `foo \hfil $` → `foo $ \hfil`
    let input = vec![T_LETTER!("f"), T_CS!("\\hfil"), T_MATH!()];
    let got = after_cell_unlist(input);
    assert_eq!(got, vec![T_LETTER!("f"), T_MATH!(), T_CS!("\\hfil")]);
  }

  #[test]
  fn after_cell_unlist_no_hfil_before_trailing_dollar_is_identity() {
    setup();
    let input = vec![T_LETTER!("x"), T_MATH!()];
    let got = after_cell_unlist(input.clone());
    assert_eq!(got, input);
  }

  #[test]
  fn after_cell_unlist_empty_stays_empty() {
    setup();
    assert!(after_cell_unlist(vec![]).is_empty());
  }

  #[test]
  fn before_and_after_are_inverses_on_canonical_layout() {
    // Running after then before on the "cell form" returns the "template form",
    // and vice versa. Verify round-trip for the canonical 3-token pattern.
    setup();
    let template = vec![T_MATH!(), T_CS!("\\hfil"), T_LETTER!("x")];
    let cell = before_cell_unlist(template.clone()); // \hfil $ x
    let back = after_cell_unlist(cell); // $ \hfil x
    assert_eq!(back, template);
  }
}
