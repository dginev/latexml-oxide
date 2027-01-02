//! amsmath.sty, with the internals Perl's binding leaves undefined.
//!
//! ## `\ext@arrow` and `\arrowfill@`
//!
//! Perl's `amsmath.sty.ltxml` binds the public extensible arrows (`\xrightarrow`, `\xleftarrow`, …) as constructors and
//! never the internals they are built from, `\ext@arrow` (amsmath.sty L1012, `\def\ext@arrow#1#2#3#4#5#6#7`) and
//! `\arrowfill@` (L971, `\def\arrowfill@#1#2#3#4`). Whatever builds its own arrow on them (`extpfeil.sty`'s
//! `\newextarrow`, mathtools' `\xhookrightarrow`, a preamble `\newcommand*{\xfoo}[2][]{\ext@arrow …}`) hits
//! `undefined:\ext@arrow` and `undefined:\arrowfill@` there, its arguments leaking into the math as text.
//!
//! Here `\arrowfill@#1#2#3#4` relates by the arrow's heads #1 and #3, as amsmath.sty:971-976 draws them (`#4#1 …
//! \cleaders #2 … #3`): an end that is exactly `\relbar`/`\Relbar` (the fill) is dropped, two equal ends count once
//! (`\xlongequal` gives one `=`), a head pair TeX composes is one token (↔ ⇔ ⟷ ⟺ ↦), and the style argument #4 is
//! consumed. `\ext@arrow` relates by its fill, set in `\hbox{#5\displaystyle}` as amsmath.sty:1014 does (a fill may
//! open its own `$…$`: halloweenmath.sty:873-882), with the labels as scripts; so mhchem's `\ce{A <=> B}`
//! (mhchem.sty:1251-1254) reads ⇀ over ↽ as pdflatex draws it, not "→→" (2405.01836). Stretchy rendering is not
//! modelled. Residual: a pair outside the compose table, or a `\let` alias of a head, reads as `list@(…)`
//! (`arrowfill/arrowfill_uncomposed_pair_red.tex`).
//!
//! All seven parameters of `\ext@arrow` and all four of `\arrowfill@` are undelimited (`{}`), each a token or a
//! balanced group: read as `Token`, a braced argument spills its closing `}`, which closes the enclosing math group.
//! The braced form is common: `\newextarrow` expands to `\ext@arrow #2{\arrowfill@#3}{##1}{##2}`, and
//! `\newextarrow{\xtwoheadleftarrow}{500{40}}{…}` braces the 40 of the `\mkern` quadruple. Guard
//! `06_cluster_math::cluster_ext_arrow_braced_mkern`.
//!
//! Witnesses 2411.17873 and 2412.00464 (amsmath's own `\ext@arrow 0359\rightarrowfill@…`), 1308.1071 (extpfeil's
//! `\xmapsto`), 2606.01903 (extpfeil's `\xtwoheadleftarrow`: same-host Perl 0.8.8, ar5iv profile, 258 errors with
//! `MAX_ERRORS` lifted, `Fatal:too_many_errors` at 102 under the cap of 100; here 0). (OD #81)
use latexml_core::definition::expandable::let_optional_peek;
use latexml_engine::text_box_args::{follow_nfss_text_size, text_box_properties};

use crate::prelude::*;

mod arrow_fill;
pub(crate) mod intertext;
//**********************************************************************
// See amsldoc
//
// Currently only a random collection of things I (Bruce) need for DLMF chapters.
// Eventually, go through the doc and implement it all.
//**********************************************************************

// amsmath.sty — ~90% ported. Core: operators, text, subequations, matrices,
// align, cfrac, MultiIntegral, options. See SYNC_STATUS for remaining gaps.

/// Perl: amsAlignmentBindings($template, %properties) — amsmath.sty.ltxml lines 107-120
/// Simple alignment bindings for ams environments (no equation rearrangement)
fn ams_alignment_bindings(template: Template, mut xml_attributes: HashMap<String, String>) {
  use crate::engine::tex_tables::{RowsSetBy, alignment_bindings, array_strut, set_row_glue};
  // Its `\label`s are amsmath's `\label@in@display`, made after the cell's group (`hold_raw_refstep_for_display`):
  // an `{aligned}`/`{split}` in an `{equation*}` names the step held at its start (pdflatex 44), a `{multline}`'s none
  // (`\math@cr@@@align`'s display tag only under `\iftag@`, amsmath.sty:1833-1843; review probe rev78g2 al.tex
  // `{multline*}` `??`; repro `cross-references/amsmath_row_label_names_the_display_step.tex`).
  let multline = xml_attributes.get("name").map(String::as_str) == Some("multline");
  if !display_labels_at_once() {
    hold_raw_refstep_for_display(!multline);
    let_display_label();
  }
  if multline {
    let_row_tag();
  }
  // amsmath's rows carry `\strut@`, `\strutbox`'s copy (amsmath.sty:714-718): an `aligned` in a table cell, where
  // `\@array` zeroed `\baselineskip`, keeps its rows' height (KNOWN_PERL_ERRORS #445)
  let mut properties = array_strut()
    .map(|strut| stored_map!("strut" => strut))
    .unwrap_or_default();
  // amsmath's `\halign` preambles make each cell math with their own `$` (amsmath.sty `\aligned@a`, `\gather@`:
  // `$\m@th\displaystyle##$`): a cell whose template `\omit` drops (`\multicolumn`) is text, as an array's is not
  // (its `\multicolumn` re-inserts `$`, latex.ltx `\@arrayclassz`). `\lx@alignment@multicolumn` reads this.
  properties.insert("template_math", Stored::Bool(true));
  // Perl (amsmath.sty.ltxml L111-114):
  //   my $cur_jot = LookupDimension('\jot');
  //   if ($cur_jot && $cur_jot->valueOf != LookupDimension('\lx@default@jot')->valueOf)
  //     { $properties{rowsep} = $cur_jot; }
  //   alignmentBindings($template, 'math', attributes => {%properties});
  // The rowsep is passed via the `attributes` arg, so it must land in
  // `xml_attributes` (the container's XML attributes), NOT the alignment
  // `properties` — only `xml_attributes` reach the openContainer callback. Use
  // LookupDimension (lookup_dimension_cs) so a `\def`-ized `\jot` reads silently.
  if !xml_attributes.contains_key("rowsep") {
    let cur_jot = lookup_dimension_cs("\\jot", false).unwrap_or_default();
    if cur_jot.value_of()
      != lookup_dimension_cs("\\lx@default@jot", false)
        .unwrap_or_default()
        .value_of()
    {
      xml_attributes.insert(String::from("rowsep"), cur_jot.to_string());
    }
  }
  alignment_bindings(template, String::from("math"), properties, xml_attributes);
  set_row_glue(RowsSetBy::Opened { strut: true });
  // Perl: amsAlignmentBindings calls alignmentBindings('math') which sets
  // Let(T_MATH, '\lx@dollar@in@mathmode'). Perl does NOT override it back.
  // The \lx@dollar@in@mathmode handles nested math/text correctly using
  // MATH_ALIGN_$_BEGUN boxing-level tracking.
  let_i(
    &T_CS!("\\\\"),
    &T_CS!("\\lx@alignment@newline@noskip"),
    None,
  );
}

/// amsmath.sty:1187 `\intertext@` (`{gather}` :1568, the align family :1819, and a `{split}` in `{equation}` or `\[`, which
/// `\gather@` sets, :2382-2406) gives the display its `\intertext`; mathtools' (:1451) its `\shortintertext` too.
fn let_intertext() {
  let in_rows = T_CS!("\\@ams@intertext");
  let_i(&T_CS!("\\intertext"), &in_rows, None);
  if lookup_meaning(&T_CS!("\\shortintertext@")).is_some() {
    let_i(
      &T_CS!("\\shortintertext"),
      &T_CS!("\\shortintertext@"),
      None,
    );
  }
}

/// The rows of `{align}`, `{gather}` and `{multline}` read their tag by `\tag@in@align` (amsmath.sty:1566, :1822, :2563);
/// an `{aligned}` or `{split}` keeps its display's.
fn let_row_tag() { let_i(&T_CS!("\\tag"), &T_CS!("\\tag@in@align"), None); }

/// Perl: amsRearrangeableBindings — creates equationgroup/equation/_Capture_ alignment
/// amsmath.sty.ltxml lines 121-147
fn ams_rearrangeable_bindings(
  template: Template,
  mut xml_attributes: HashMap<String, String>,
  redirect_label: bool,
) -> Result<()> {
  // A row's `\label` is amsmath's `\label@in@display` (amsmath.sty:1230-1236), made in the row's tag cell or not at
  // all (:1240-1252), after the cell group a `\refstepcounter` was made in restored `\@currentlabel`
  // (`hold_raw_refstep_for_display`). A `{gather}` makes the display tag on every row (:1621-1627): its labels name
  // the step current where the display starts (`{gather*}` after a step: that step, a step in the cell the section's
  // 7). The align family (`redirect_label`: `{align}`, `{flalign}`, `{alignat}`, starred or not) makes it only under
  // `\iftag@` (:1833-1843): an untagged row's label is the next tagged row's (`\df@label` carried) or none (`??`),
  // never a held step: it waits on the group for the next tagged row (`make_waiting_label`), and past the display's
  // end for the next display's tag (`carry_waiting_label`; review probe rev78g2 al2.tex, repros
  // `cross-references/amsmath_row_label_names_the_display_step.tex`, `cross-references/amsmath_align_*`; witness
  // 2208.01343; OXIDIZED_DESIGN_DIVERGENCES #813).
  let at_once = display_labels_at_once();
  let labels_wait = redirect_label && !at_once;
  // (ntheorem's `[thmmarks]` `\[` is a `$$`, ntheorem.sty:85; breqn's `{dmath}`, our `{equation}`, empties nothing:
  // 2111.04697)
  let label_kept = lookup_bool("ntheorem_thmmarks_option") || package_loaded("breqn");
  if !at_once {
    hold_raw_refstep_for_display(!redirect_label);
    if redirect_label {
      display_labels_wait_for_a_tag();
    } else if !label_kept {
      display_labels_may_be_emptied();
    }
  }
  engine::latex_constructs::set_ams_display_flag();
  let_row_tag();
  let labels_silent = engine::latex_constructs::multiple_labels_silent();
  let empties_df_label = engine::latex_constructs::display_empties_df_label();
  // ntheorem's `[amsmath,thmmarks]` `\endalign` tags the last row (ntheorem_sty.rs): the waiting label is made there.
  let last_row_tagged = redirect_label
    && lookup_bool("ntheorem_amsmath_option")
    && lookup_bool("ntheorem_thmmarks_option");
  // amsmath.sty `\start@align`, `\start@gather`: the `\halign` is the display itself (`$$\halign`).
  let mut properties = SymHashMap::default();
  properties.insert(engine::tex_tables::ALIGNMENT_IS_DISPLAY, Stored::Bool(true));
  // Perl (amsmath.sty.ltxml L123-125):
  //   my $cur_jot = LookupDimension('\jot');
  //   if ($cur_jot && $cur_jot->valueOf != LookupDimension('\lx@default@jot')->valueOf)
  //     { $properties{attributes}{rowsep} = $cur_jot; }
  // i.e. for the rearrangeable envs ({align},{gather}) `\jot`≠default sets the
  // equationgroup's rowsep attribute. (Was missing entirely — Rust emitted no
  // rowsep on align/gather, diverging from Perl.)
  if !xml_attributes.contains_key("rowsep") {
    let cur_jot = lookup_dimension_cs("\\jot", false).unwrap_or_default();
    if cur_jot.value_of()
      != lookup_dimension_cs("\\lx@default@jot", false)
        .unwrap_or_default()
        .value_of()
    {
      xml_attributes.insert(String::from("rowsep"), cur_jot.to_string());
    }
  }
  // Whether the open row is one of the display's: `\eqnarray@row@before` gave it an id; a `\noalign`'s material has none.
  let opened_row = Rc::new(std::cell::Cell::new(true));
  let is_row = Rc::clone(&opened_row);
  // Digest-time group-id mint — same reasoning and ruling as the eqnarray
  // site (`latex_constructs.rs`, OXIDIZED_DESIGN #91): Perl mints at absorb
  // time and stamps every group with the LAST section's prefix.
  let group_id: Option<String> = ref_step_id("@equationgroup")
    .ok()
    .and_then(|props| props.get("id").map(ToString::to_string));
  // Create alignment with equationgroup/equation/_Capture_ hooks
  let mut alignment = Alignment::new(AlignmentConfig {
    template: Some(template),
    open_container: Rc::new(move |document, mut props| {
      if let Some(id) = &group_id {
        props.insert(String::from("xml:id"), id.clone());
      }
      if labels_wait {
        props.insert(
          String::from(engine::latex_constructs::LABELS_WAIT_ATTRIBUTE),
          String::from("true"),
        );
      }
      if label_kept {
        props.insert(String::from(LABEL_KEPT_ATTRIBUTE), String::from("true"));
      }
      if labels_silent {
        props.insert(
          String::from(engine::latex_constructs::LABELS_SILENT_ATTRIBUTE),
          String::from("true"),
        );
      }
      if empties_df_label {
        props.insert(
          String::from(engine::latex_constructs::EMPTIES_DF_LABEL_ATTRIBUTE),
          String::from("true"),
        );
      }
      // Merge xml_attributes into props
      // (attributes passed at creation time)
      let group = document.open_element("ltx:equationgroup", Some(props), None)?;
      engine::latex_constructs::wait_with_carried_label(document)?;
      Ok(Some(group))
    }),
    close_container: Rc::new(move |document| {
      engine::latex_constructs::carry_waiting_label(document, last_row_tagged)?;
      document.close_element("ltx:equationgroup")
    }),
    open_row: Rc::new(move |document, mut props| {
      // Read equation tags from state
      if let Some(Stored::HashStored(eq_props)) = remove_value("EQUATIONROW_PROPS")
        && let Some(id) = eq_props.get("id")
      {
        props.insert(String::from("xml:id"), Stored::from(id.to_string()));
      }
      // Extract tags (Digested) before converting to string props
      let tags_digested = props.remove("tags");
      let mut str_props: HashMap<String, String> =
        props.into_iter().map(|(k, v)| (k, v.to_string())).collect();
      opened_row.set(str_props.contains_key("xml:id") || str_props.contains_key("id"));
      // (the row makes its display tag, even an empty `\tag*{}` whose `ltx:tags` is dropped: `make_waiting_label`)
      if tags_digested.is_some() {
        str_props.insert(
          String::from(engine::latex_constructs::ROW_TAGGED_ATTRIBUTE),
          String::from("true"),
        );
      }
      document.open_element("ltx:equation", Some(str_props), None)?;
      // If we have digested tags, absorb them into the opened element
      if let Some(Stored::Digested(d)) = tags_digested {
        document.absorb(&d, None)?;
      }
      Ok(())
    }),
    close_row: Rc::new(move |document| {
      engine::latex_constructs::make_waiting_label(document, !redirect_label)?;
      let row = document.close_element("ltx:equation")?;
      // (a row that a Fatal cut short has no id either, and stays a row)
      if !is_row.get()
        && !errors_ignored_after_fatal()
        && let Some(mut row) = row.clone()
      {
        intertext::hoist_noalign(document, &mut row, !redirect_label)?;
      }
      Ok(row)
    }),
    open_column: Rc::new(|document, props| {
      document
        .open_element("ltx:_Capture_", Some(props), None)
        .map(Some)
    }),
    close_column: Rc::new(|document| document.close_element("ltx:_Capture_")),
    is_math: true,
    properties,
    xml_attributes,
  });
  alignment.row_glue =
    engine::tex_tables::row_glue(engine::tex_tables::RowsSetBy::Opened { strut: true });
  assign_alignment(alignment, None);
  // NOTE: Perl's amsRearrangeableBindings does NOT set Let(T_MATH, '\lx@dollar@in@mathmode').
  // That letdef is only in alignmentBindings (for {tabular}/{array}/{eqnarray}).
  // For rearrangeable environments ({align},{gather}), the column template already contains
  // literal $ tokens. The $ meaning is left as \lx@dollar@default — the template $ tokens
  // toggle math/text mode via the default mechanism.
  // Adding the letdef here would cause nested \begin{aligned} inside \begin{align} to hang:
  // the after-template $ would run \lx@dollar@in@mathmode while inner frames are still on stack,
  // mismatching MATH_ALIGN_$_BEGUN and opening restricted_horizontal mode instead of closing inline
  // math.
  let_i(
    &T_CS!("\\\\"),
    &T_CS!("\\lx@alignment@newline@noskip"),
    None,
  );
  let_i(
    &T_CS!("\\lx@alignment@row@before"),
    &T_CS!("\\eqnarray@row@before"),
    None,
  );
  let_i(
    &T_CS!("\\lx@alignment@row@after"),
    &T_CS!("\\eqnarray@row@after"),
    None,
  );
  let_intertext();
  // `\label` redirect — applied ONLY to multi-column rearrangeable envs
  // ({align}/{alignat}/{flalign}), NOT single-column {gather}.
  //
  // Perl's `amsRearrangeableBindings` (amsmath.sty.ltxml L120-147) does NOT
  // redirect `\label` at all; only `\@eqnarray@bindings` does. The redirect
  // here is a Rust-only workaround: a multi-column cell whose ONLY content
  // is a `\label` is "skippable" (Rust's `\hfil` contributes no width, unlike
  // Perl's), so the plain `\lx@label` constructor never floats `labels=` onto
  // the parent equation. Routing it through `\lx@hidden@noalign` processes
  // the label at row level so `labels=` survives (witness split.tex's
  // `\label{eq:before}\n&x`).
  //
  // But that same redirect BREAKS single-column {gather}: a `\label` before
  // `\lefteqn` gets swallowed by the column-scan loop as `\lx@hidden@noalign`
  // (never starting the column), so `\lefteqn` is expanded with
  // `\if@in@firstcolumn` still TRUE and emits `\multicolumn{3}` into a 1-column
  // gather -> "Extra alignment tab '&'" (driver 1906.11496). For gather we
  // therefore match Perl exactly (no redirect): the plain `\label` starts the
  // column, so `\lefteqn` takes the `\rlap` branch. gather has no `&`, so the
  // skippable-label-only-cell case the redirect guards against does not arise
  // (a bare `\label\\` row is dropped by both engines anyway).
  if redirect_label {
    let_i(
      &T_CS!("\\lx@eqnarray@save@label"),
      &T_CS!("\\lx@label"),
      Some(Scope::Global),
    );
    let_i(&T_CS!("\\label"), &T_CS!("\\lx@eqnarray@label"), None);
  }
  if at_once {
    // AMS-LaTeX 1.x steps before the row (amstex.sty:1391, :1400): `\slabel` names its own numbered row, as `\label`.
    let_i(
      &T_CS!("\\lx@subequation@label"),
      &T_CS!("\\lx@amstex@row@slabel"),
      None,
    );
  } else {
    let_display_label();
  }
  Ok(())
}

/// The display's `\label` is amsmath's `\label@in@display` (amsmath.sty:1230-1236): `\lx@ams@display@label`, which
/// announces the label it makes (`mark_display_label`) and makes it with the `\label` it replaced
/// (`\lx@ams@display@outer@label`: the kernel's, the `{align}` redirect, cleveref's). Expandable, so a label-only cell
/// is scanned as before. Once per display: an inner one (`{aligned}`) keeps the outer's. Repros
/// `cross-references/amsmath_row_label_names_the_display_step.tex`,
/// `cross-references/amsmath_saved_kernel_label_names_the_cell_step.tex` (witness 2310.19138).
fn let_display_label() {
  let wrapped = matches!(
    (lookup_meaning(&T_CS!("\\label")), lookup_meaning(&T_CS!("\\lx@ams@display@label"))),
    (Some(Stored::Expandable(a)), Some(Stored::Expandable(b))) if Rc::ptr_eq(&a, &b)
  );
  if !wrapped {
    let_i(
      &T_CS!("\\lx@ams@display@outer@label"),
      &T_CS!("\\label"),
      None,
    );
    let_i(&T_CS!("\\label"), &T_CS!("\\lx@ams@display@label"), None);
  }
}

/// Perl: \@ams@gather@bindings — single centered column. amsmath's templates brace their cells
/// (`$\m@th\displaystyle{##}$`: amsmath.sty:1483 `\start@aligned`, 1576 `{gather}`, 2350 `\align@preamble`, 2424
/// `{split}`), here and in `ams_align_bindings`/`ams_aligned_bindings` as tex_box.rs `\lx@template@bgroup`/
/// `\lx@template@egroup`: an `{aligned}` cell whose `{`/`}` balance only across them (`u &= }v+w^{z.`) is one formula,
/// as in pdflatex; `{align}`/`{gather}`/`{split}` collect their bodies as an argument first (amsmath.sty:1412-1434), so
/// only balanced cells reach theirs. Perl's templates have none (KNOWN_PERL_ERRORS #908). Guard
/// `perfect_kernel_batch69c::amsmath_aligned_cell_braces_balance_across_the_template`.
fn ams_gather_bindings() -> Result<()> {
  use latexml_core::alignment::{cell::Cell, template::TemplateConfig};

  let col = Cell {
    before: Some(Tokens::new(vec![
      T_CS!("\\hfil"),
      T_MATH!(),
      T_CS!("\\displaystyle"),
      T_CS!("\\lx@template@bgroup"),
    ])),
    after: Some(Tokens::new(vec![
      T_CS!("\\lx@template@egroup"),
      T_MATH!(),
      T_CS!("\\hfil"),
    ])),
    empty: true,
    ..Cell::default()
  };
  let template = Template::new(TemplateConfig {
    columns: Some(vec![col]),
    ..TemplateConfig::default()
  });
  let mut attrs = HashMap::default();
  attrs.insert(String::from("class"), String::from("ltx_eqn_gather"));
  // amsmath.sty:1565 `\gather@`: `\let\split\insplit@` (see `\insplit@`; our copy of it).
  let_i(&T_CS!("\\split"), &T_CS!("\\lx@ams@insplit"), None);
  // gather is single-column: NO `\label` redirect (Perl-faithful; keeps
  // `\lefteqn` -> `\rlap`). See ams_rearrangeable_bindings.
  ams_rearrangeable_bindings(template, attrs, false)
}

/// Perl: \@ams@align@bindings — repeated pairs of columns
fn ams_align_bindings() -> Result<()> {
  use latexml_core::alignment::{cell::Cell, template::TemplateConfig};

  let col1 = Cell {
    before: Some(Tokens::new(vec![
      T_CS!("\\hfil"),
      T_MATH!(),
      T_CS!("\\displaystyle"),
      T_CS!("\\lx@template@bgroup"),
    ])),
    after: Some(Tokens::new(vec![T_CS!("\\lx@template@egroup"), T_MATH!()])),
    empty: true,
    ..Cell::default()
  };
  let col2 = Cell {
    before: Some(Tokens::new(vec![
      T_MATH!(),
      T_CS!("\\displaystyle"),
      T_CS!("\\lx@template@bgroup"),
    ])),
    after: Some(Tokens::new(vec![
      T_CS!("\\lx@template@egroup"),
      T_MATH!(),
      T_CS!("\\hfil"),
    ])),
    empty: true,
    ..Cell::default()
  };
  let template = Template::new(TemplateConfig {
    repeated: vec![col1, col2],
    ..TemplateConfig::default()
  });
  let mut attrs = HashMap::default();
  attrs.insert(String::from("class"), String::from("ltx_eqn_align"));
  attrs.insert(String::from("colsep"), String::from("0pt"));
  // amsmath.sty:1749 `\start@align`: `\let\split\insplit@` (see `\insplit@`).
  let_i(&T_CS!("\\split"), &T_CS!("\\lx@ams@insplit"), None);
  // `_ord_cells` (internal, never serialized): the columns whose amsmath template sets an empty Ord before the cell
  // (`\displaystyle{{}##}`) — the right cell of each pair in the align family (amsmath.sty:2347-2354
  // `\align@preamble`), `{aligned}`/`{alignedat}` (:1483-1486) and `{split}` (:2424-2425), `"odd"`; every line of a
  // `{multline}` (:2580) or mathtools' `{multlined}`, `"all"`. A leading sign there is binary in TeX; the math parser
  // reads it so where the cell continues the one before it (`latexml_math_parser::util`, `continues_the_cell_before`;
  // issue 991).
  attrs.insert(String::from("_ord_cells"), String::from("odd"));
  // align is multi-column: redirect `\label` to preserve labels= on
  // label-only cells (Rust workaround for skippable cells). See
  // ams_rearrangeable_bindings.
  ams_rearrangeable_bindings(template, attrs, true)
}

/// Perl: \@ams@aligned@bindings — for aligned/alignedat/split within math
fn ams_aligned_bindings() -> Result<()> {
  use latexml_core::alignment::{
    cell::Cell,
    template::{Align, TemplateConfig},
  };

  let col1 = Cell {
    before: Some(Tokens::new(vec![
      T_CS!("\\hfil"),
      T_CS!("\\displaystyle"),
      T_CS!("\\lx@template@bgroup"),
    ])),
    after: Some(Tokens::new(vec![T_CS!("\\lx@template@egroup")])),
    align: Some(Align::Right), // \hfil before → right-aligned
    empty: true,
    ..Cell::default()
  };
  let col2 = Cell {
    before: Some(Tokens::new(vec![
      T_CS!("\\displaystyle"),
      T_CS!("\\lx@template@bgroup"),
    ])),
    after: Some(Tokens::new(vec![
      T_CS!("\\lx@template@egroup"),
      T_CS!("\\hfil"),
    ])),
    align: Some(Align::Left), // \hfil after → left-aligned
    empty: true,
    ..Cell::default()
  };
  let template = Template::new(TemplateConfig {
    repeated: vec![col1, col2],
    ..TemplateConfig::default()
  });
  let mut attrs = HashMap::default();
  attrs.insert(String::from("name"), String::from("aligned"));
  attrs.insert(String::from("colsep"), String::from("0pt"));
  attrs.insert(String::from("_ord_cells"), String::from("odd"));
  ams_alignment_bindings(template, attrs);
  // Perl: DefMacro('\lx@alignment@row@before', '');
  // Perl: DefMacro('\lx@alignment@row@after',  '');
  def_macro(T_CS!("\\lx@alignment@row@before"), None, Tokens!(), None)?;
  def_macro(T_CS!("\\lx@alignment@row@after"), None, Tokens!(), None)?;
  Ok(())
}

/// Set by mathtools (unless `allowspaces`): its environments and its `aligned` read no option after a space.
pub const MH_NOSPACE: &str = "lx@mt@nospace";

/// An optional argument of the commands mathtools declares under `\MaybeMHPrecedingSpacesOff` (mathtools.sty:676,
/// :1044, :1790, :1891-1893; mhsetup.sty:129 `\MH_nospace_ifnextchar:Nnn`): with mathtools, `\begin{aligned} [x]` starts
/// with a bracket (2407.17820, 1811.06324); amsmath's own `aligned` skips the space. The peek leaves the token it saw.
pub fn read_mh_optional() -> Result<Option<Tokens>> {
  let keeps_spaces = lookup_bool(MH_NOSPACE);
  let next = if keeps_spaces {
    read_token()?
  } else {
    read_non_space()?
  };
  if let Some(next) = next {
    let_optional_peek(&next);
    unread_one(next);
    if keeps_spaces && next.get_catcode() == Catcode::SPACE {
      return Ok(None);
    }
  }
  read_optional(None)
}

/// The tokens that open `aligned`/`alignedat` once their optional `opt` is read: amsmath.sty:1441-1456
/// `\ams@start@box` (as TeX, `\lx@ams@start@box`) sorts it into a position or a bracket group the
/// formula starts with, which `\ams@return@opt@arg` puts back as the first cell's material.
fn ams_start_box(opt: Option<Tokens>, open: Vec<Token>) -> Tokens {
  let Some(opt) = opt else {
    return Tokens::new(open);
  };
  let attach = opt.clone();
  let mut tokens = vec![T_CS!("\\lx@ams@start@box"), T_BEGIN!()];
  tokens.extend(opt.unlist());
  tokens.push(T_END!());
  for token in open {
    tokens.push(token);
    if token == T_CS!("\\@ams@aligned@bindings") {
      tokens.extend([T_CS!("\\lx@ams@rows@attach"), T_BEGIN!()]);
      tokens.extend(attach.unlist_ref().iter().copied());
      tokens.push(T_END!());
    }
  }
  tokens.push(T_CS!("\\ams@return@opt@arg"));
  Tokens::new(tokens)
}

LoadDefinitions!({
  // A display's `\label` (`let_display_label`): amsmath's `\label@in@display`, made with the `\label` it replaced
  // (OXIDIZED_DESIGN_DIVERGENCES #813; repro `cross-references/amsmath_row_label_names_the_display_step.tex`, witness
  // 2310.19138).
  DefMacro!("\\lx@ams@display@label", {
    mark_display_label();
    Tokens!(T_CS!("\\lx@ams@display@outer@label"))
  });
  Let!("\\lx@amstex@slabel", "\\lx@subequation@label");
  DefMacro!("\\lx@amstex@row@slabel", {
    let numbered = with_value(
      "EQUATION_NUMBERING",
      |v| matches!(v, Some(Stored::HashStored(n)) if n.get("numbered") == Some(&Stored::Bool(true))),
    );
    Tokens!(T_CS!(if numbered {
      "\\label"
    } else {
      "\\lx@amstex@slabel"
    }))
  });
  // amsmath.sty:1237-1238: `\@arrayparboxrestore` restores `\label` to the kernel's (`\let\label\ltx@label`), so a
  // paragraph box in a display labels at once (`leave_display_for_parbox`; the port's `{minipage}`/`\parbox` call it
  // themselves; review probe rev78g2 nest.tex z5, the z:a row of repro
  // `cross-references/amsmath_row_label_names_the_display_step.tex`).
  DefPrimitive!("\\lx@ams@parbox@label", {
    leave_display_for_parbox();
  });
  // (Not under plain TeX's amstex, which has no `\@arrayparboxrestore`.)
  if lookup_meaning(&T_CS!("\\@arrayparboxrestore")).is_some() {
    RawTeX!(
      r"\toks@\expandafter{\@arrayparboxrestore\lx@ams@parbox@label}\edef\@arrayparboxrestore{\the\toks@}"
    );
  }
  // Package options (Perl L44-57). amsmath.sty:52-57 `\newif\ifctagsplit@`
  // (centertags = true by default) is the switch testmath.tex:1796 pokes
  // directly (`\ctagsplit@true`); tag placement is a render no-op here.
  // Guard: `perfect_kernel_batch54::amsmath_ctagsplit_switch_exists`.
  RawTeX!(r"\newif\ifctagsplit@ \ctagsplit@true");
  DeclareOption!("centertags", None);
  DeclareOption!("tbtags", None);
  DeclareOption!("sumlimits", None);
  DeclareOption!("nosumlimits", None);
  DeclareOption!("intlimits", None);
  DeclareOption!("nointlimits", None);
  // amsmath.sty:49-51: these are amsopn's, passed on, and the default options (:91-92) include `namelimits`, so amsopn
  // always loads with one. Its options then stand in `\@curroptions`, which the pdftex driver's begin-document load
  // reads (graphics_sty.rs, epstopdf-base.sty:151).
  DeclareOption!("namelimits", sub {
    pass_options("amsopn", "sty", vec![s!("namelimits")])?;
  });
  DeclareOption!("nonamelimits", sub {
    pass_options("amsopn", "sty", vec![s!("nonamelimits")])?;
  });
  DeclareOption!("alignedleftspaceyes", None);
  DeclareOption!("alignedleftspaceno", None);
  DeclareOption!("alignedleftspaceyesifneg", None);

  // Perl L53 (#2835): defined here, before ProcessOptions, so the `fleqn`
  // option below can `\Let` it to `\iftrue`. Drives multline's default row
  // alignment (center normally, left under fleqn).
  DefConditional!("\\if@fleqn");
  // amsmath.sty:2794-2812 `\mathdisplay`, the begin of `{equation}`, `{equation*}` and `\[` (amsmath.sty:2913-2951):
  // under `\if@fleqn` the display is `\hbox to\displaywidth\bgroup … $\displaystyle`, so an author's `$` in it
  // ends that math and starts text in the box (tex.web §1193), the next `$` begins math again — `\lx@math@in@hbox`
  // (tex_math.rs). Tested where each display begins, as amsmath does. Witnesses: the rc_struct3 E1 sample (7 papers,
  // agent_reports/2026-10-17_rc_struct3.md); KNOWN_PERL_ERRORS #907. Guard
  // `perfect_kernel_batch69c::dollar_in_an_amsmath_fleqn_display_is_text`.
  // Its `\tag` is amsmath's (amsmath.sty:2799), whatever the document's is (0908.2840, math9711210).
  DefMacro!(
    "\\lx@mathdisplay@hook",
    "\\let\\tag\\tag@in@display\\if@fleqn\\lx@math@in@hbox\\fi"
  );
  // amsmath's `{equation}` is its own (amsmath.sty:2913-2932), whatever a class's fleqn.clo made it (fleqn_sty.rs).
  DefMacro!("\\lx@equation@hook", "\\lx@mathdisplay@hook");
  // So are its names: what a class or the document made of them before is gone, for `\everydisplay` too
  // (`stomach::begin_code`; 1112.5446, 2301.02715, 2509.20212, cond-mat0401064, cond-mat0603063, cond-mat0612053). An
  // `{equation*}` still defined stays in TeX, after an Error (:2941); here amsmath's replaces it, silently. Not where TeX
  // loads no amsmath: in the body (an unknown class's first `{align}` calls for it) or from the AMS-TeX pool.
  if lookup_bool("inPreamble") && do_expand(T_CS!("\\fmtname"))?.to_string() != "AmS-TeX" {
    for (name, meaning) in [
      ("\\equation", environment_start("equation")),
      ("\\endequation", environment_end("equation")),
      ("\\equation*", environment_start("equation*")),
      ("\\endequation*", environment_end("equation*")),
      ("\\lx@dropped@equation", T_CS!("\\relax")),
      ("\\lx@dropped@equation*", T_CS!("\\relax")),
    ] {
      Let!(T_CS!(name), meaning, Scope::Global);
    }
  }
  // DIVERGENCE from Perl (#1091): amsmath.sty:2950-2951, so `\[ … \end{equation*}` and `\begin{equation*} … \]` pair
  // (witnesses math0306159, math0401181, math0508341). Guard `perfect_kernel_batchclustfix3::amsmath_display_brackets`.
  DefMacro!("\\[", "\\begin{equation*}", robust => true);
  DefMacro!("\\]", "\\end{equation*}", robust => true);
  // The cheap intertext (sect07.rs) leaves amsmath's `\[` alone: only `$$` reopens the display (tex.web §1193), so
  // `$$ \[ … \] $$` in `{equation}` is an `{equation*}` in the text (amsmath.sty:2950-2951; OD #1091). Witnesses:
  // 1905.10641, 2106.12904.
  DefMacro!(
    "\\lx@eDM@in@equation",
    "\\lx@retract@eqnno\\lx@begin@fake@intertext\\let\\lx@saved@begin@display@math\\lx@begin@display@math\\let\\lx@begin@display@math\\lx@end@fake@intertext"
  );
  // DIVERGENCE from Perl (#1226): TeX's `$$` ends no `{equation}`, so `\if@eqnsw` holds through it, and the display the
  // second `$$` opens prints a number only where it still holds: an `{equation*}`, `\[`, `{displaymath}` or
  // `{equation}` in the text cleared it (amsmath.sty:2819, :2943; pdflatex prints none for `$$ \[ a=b \] $$`).
  // Witnesses: 1905.10641, 2106.12904.
  DefMacro!(
    "\\lx@fake@intertext@end{}",
    "\\if@eqnsw\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi{\\end{#1}\\global\\@eqnswtrue}{\\end{#1}}\\def\\lx@fake@intertext@env{#1}"
  );
  DefMacro!(
    "\\lx@end@fake@intertext",
    "\\let\\lx@begin@display@math\\lx@saved@begin@display@math\\if@eqnsw\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi{\\begin{\\lx@fake@intertext@env}}{\\begin{\\lx@fake@intertext@env}\\lx@retract@eqnno@reopened}"
  );
  // DIVERGENCE from Perl (#334): amsmath.sty:64 `\newif\if@fleqn` starts
  // false, and amsmath's display environments read only it, so an earlier
  // `fleqn` (article's `fleqn.clo`, fleqn.sty, elsarticle's binding) stops
  // applying to them once amsmath loads, unless amsmath receives `fleqn` too —
  // a global `\documentclass[fleqn]` or its own option. pdflatex centres
  // webofc's equations (2605.12407: `\LoadClass[fleqn]{article}`, then
  // `\RequirePackage[tbtags]{amsmath}`). `eqnarray`, which amsmath leaves
  // alone, stays flush left there; `ltx_fleqn` is document-wide, so it centres.
  assign_mapping("DOCUMENT_CLASSES", "ltx_fleqn", None::<bool>);
  // DIVERGENCE from Perl (#336): likewise amsmath.sty:53 `\newif\iftagsleft@`
  // — a class's own `leqno` (article's `leqno.clo`) no longer sets amsmath's
  // tags; only amsmath's `leqno`, global or passed (amsart.cls:159-162), does.
  assign_mapping("DOCUMENT_CLASSES", "ltx_leqno", None::<bool>);
  // amsmath.sty:649 `\newif\if@display` (set true by amsmath's
  // `\everydisplay`, :650). Read by user/class redefinitions of `\mod`/
  // `\pmod`/`\pod` that copy amsmath's own bodies — gaceta.cls:1666
  // `\addto\es@operators{\renewcommand\mod…\if@display…\else…\fi}`
  // orphaned its `\else`/`\fi` (+ `misdefined:#`) while this was undefined.
  // Witnesses: gaceta plantilla-articulo-suelto / -de-seccion.
  // amsmath.sty:650 sets it in `\everydisplay`. The displays that are an alignment (`$$\halign`) run none here: `{gather}`
  // and the align family set it in `ams_rearrangeable_bindings`, the kernel's `{eqnarray}` with its bindings
  // (2603.29725; readers 1608.05155, 2309.09761, 1006.4169, 2008.12392).
  DefConditional!("\\if@display");
  RawTeX!(r"\everydisplay\expandafter{\the\everydisplay \@displaytrue}");

  // amsmath.sty:54-55 declares `leqno` before `reqno`, and `\ProcessOptions`
  // runs them in that order: a local `reqno` beats a global `leqno`, and
  // amsart's default `leqno` plus `[reqno]` gives right tags (Perl's binding
  // declares `reqno` first; DIVERGENCES #336).
  // amsmath.sty:53 `\newif\iftagsleft@`, set by `leqno`/`reqno` (:54-55); read at :2771 for `\veqno`.
  DefConditional!("\\iftagsleft@");
  DeclareOption!("leqno", {
    assign_mapping("DOCUMENT_CLASSES", "ltx_leqno", Some(Stored::Bool(true)));
    Let!("\\iftagsleft@", "\\iftrue");
  });
  // Perl `ltx_leqno => undef`: remove the class. `Some(Stored::None)` stored
  // the key, so `\documentclass[reqno]{amsart}` read `ltx_leqno` once the
  // options were processed (56ku A/B: 2605.02221).
  DeclareOption!("reqno", {
    assign_mapping("DOCUMENT_CLASSES", "ltx_leqno", None::<bool>);
    Let!("\\iftagsleft@", "\\iffalse");
  });
  DeclareOption!("fleqn", {
    assign_mapping("DOCUMENT_CLASSES", "ltx_fleqn", Some(Stored::Bool(true)));
    Let!("\\if@fleqn", "\\iftrue");
  });

  // amsmath internals \ilimits@ / \slimits@ — set by amsmath's
  // ExecuteOptions{nointlimits,sumlimits,...} (TL amsmath.sty L46-49,
  // L91-93), before its \ProcessOptions so an option handler can override
  // them. We bind amsmath instead of raw-loading, so emulate the
  // default-option assignments here. Used by newpxmath's \int/\sum
  // redefinitions and bare amsmath \int/\sum from the dump (witness
  // 2409.04565: undefined \ilimits@ + \slimits@ via newpxmath).
  Let!("\\ilimits@", "\\nolimits");
  Let!("\\slimits@", "\\displaylimits");

  execute_options(&["namelimits"])?;

  // Perl amsmath.sty.ltxml:61. Without it the options were ignored —
  // `\usepackage[fleqn,leqno]{amsmath}` set neither `ltx_fleqn` nor `ltx_leqno`
  // (2605.06944's copernicus.cls `\RequirePackage[intlimits,fleqn,tbtags]
  // {amsmath}`; 2605.25642's `\documentclass[11pt,fleqn]` `multline`) — and
  // their handlers stayed defined, so a later re-load of a class with `fleqn`
  // applied amsmath's (batch 56kt).
  ProcessOptions!();

  Let!("\\@xp", "\\expandafter");
  Let!("\\@nx", "\\noexpand");

  // amsmath.sty:318-345: \let \bigotimes@/\bigoplus@/etc. \bigotimes/...
  // then \gdef the original to use the @-suffix variant for limits
  // placement. We don't materialize that two-step; alias the @ form
  // straight to the user-visible CS so dump-replay of expansions like
  // `\DOTSB \bigotimes@ \slimits@ _...` resolves. Witnesses 2406.03357, 2406.10662.
  // Only while `\coprod` is still a math character, as amsmath tests: an inlined AmS-TeX
  // `\def\sum{\DOTSB\sum@\slimits@}` would close a loop (math0612243, 0705.4126, math0112238; OD #1100).
  if !matches!(lookup_definition(&T_CS!("\\coprod")), Ok(Some(defn)) if defn.is_expandable()) {
    Let!("\\bigotimes@", "\\bigotimes");
    Let!("\\bigoplus@", "\\bigoplus");
    Let!("\\bigodot@", "\\bigodot");
    Let!("\\bigsqcup@", "\\bigsqcup");
    Let!("\\biguplus@", "\\biguplus");
    Let!("\\bigvee@", "\\bigvee");
    Let!("\\bigwedge@", "\\bigwedge");
    Let!("\\bigcap@", "\\bigcap");
    Let!("\\bigcup@", "\\bigcup");
    Let!("\\coprod@", "\\coprod");
    Let!("\\prod@", "\\prod");
    Let!("\\sum@", "\\sum");
  }
  Let!("\\intop@", "\\intop");
  Let!("\\iintop@", "\\iintop");
  Let!("\\iiintop@", "\\iiintop");
  Let!("\\ointop@", "\\ointop");

  // amsmath L131-138: define-or-provide wrappers conditioned on stix.
  // Default branch (stix not loaded) maps each to its plain counterpart.
  // old-arrows.sty and other amsmath-extending packages call these
  // directly; without the let-aliases they're undefined.
  // Witness: 2405.18268, 2406.00395 (old-arrows).
  Let!("\\ams@newcommand", "\\newcommand");
  Let!("\\ams@renewcommand", "\\renewcommand");
  Let!("\\ams@def", "\\def");
  Let!("\\ams@DeclareRobustCommand", "\\DeclareRobustCommand");

  // sub-packages:
  RequirePackage!("amsbsy");
  RequirePackage!("amstext");
  RequirePackage!("amsopn");

  // Ensure @equationgroup counter exists. Normally defined by class file (e.g. article_cls.rs),
  // but for classes without a binding (jpsj2, etc.) that don't inherit from article,
  // amsmath must provide a fallback. new_counter() is safe to call even if already defined:
  // it skips register creation but still installs \the@equationgroup@ID etc.
  // Matches Perl article.cls.ltxml L85:
  // NewCounter('@equationgroup','document',idprefix=>'EG',idwithin=>'section')
  if lookup_definition(&T_CS!("\\the@equationgroup@ID"))?.is_none() {
    NewCounter!("@equationgroup", "document", idprefix => "EG", idwithin => "section");
  }

  //======================================================================
  // Perl: amsmath.sty.ltxml lines 766-767 — MaxMatrixCols counter
  // caps the number of columns accepted in ams matrix environments.
  // User papers may override via \setcounter{MaxMatrixCols}{N} so the
  // counter must exist at binding-load time even though Rust's matrix
  // code doesn't currently consult it.
  NewCounter!("MaxMatrixCols");
  SetCounter!("MaxMatrixCols", Number::new(10));
  // amsmath.sty:1073-1075 `\env@matrix`, the array set-up the matrix environments
  // start with. The matrices here are built without it, but classes renew it
  // (willowtreebook.cls:66 `\RenewDocumentCommand\env@matrix{O{\arraystretch}}…`),
  // which needs it defined (class census 2026-09-24).
  RawTeX!(
    r"\def\env@matrix{\hskip -\arraycolsep\let\@ifnextchar\new@ifnextchar\array{*\c@MaxMatrixCols c}}"
  );
  // amsmath.sty:1121-1126 `\env@cases`, the same for `{cases}`: a document's `\newenvironment{originalcases}
  // {\env@cases}{\endarray\right.}` (zhlineskip.tex:234) needs its `\left\lbrace`, without which the `\right.` meets
  // the environment's group (65d: tex.web §1064 `off_save`, "Missing \endgroup inserted").
  RawTeX!(
    r"\def\env@cases{\let\@ifnextchar\new@ifnextchar\left\lbrace\def\arraystretch{1.2}\array{@{}l@{\quad}l@{}}}"
  );

  //======================================================================
  // Perl: amsmath.sty.ltxml lines 769-812
  // Matrix environments
  define_ams_matrix_base()?;

  // amsmath.sty:1068-1093 `{matrix}`/`{pmatrix}` (and :1116-1118 `{cases}`) start with `\matrix@check`: the
  // environment when `\@currenvir` names the command, else `\matrix@error` — "Old form `\pmatrix' should be
  // \begin{pmatrix}" — for Plain TeX's `\pmatrix{…\cr…}` (plain.tex:1091-1097). The old form keeps its content as
  // Plain TeX's matrix (`\lx@gen@plain@matrix`, plain_constructs.rs) after the error; Perl's
  // amsmath.sty.ltxml:727, :802, :804 always open an alignment, whose cells then hold the `\cr`s (tex.web §1127,
  // KNOWN_PERL_ERRORS #993; 11 papers of run 367. The 7 that load amsmath keep the error, by ptptex's raw class
  // (ptptex.cls:362): hep-ph0110005, hep-ph9509392, hep-ph9511429, hep-ph9702336, hep-th9908038, nucl-th0305048,
  // hep-th9910005. In 0805.4522 (tcilatex), 1003.3524 (spie), nucl-th0206027 (ws-procs9x6) and quant-ph0607049
  // (ws-ijmpb) only our binding loads amsmath, and the error stays off: `require_amsmath_beyond_original` below.) The
  // dispatch was aa's own (`aa_cls.rs`: astro-ph/0002145, astro-ph9609122, astro-ph9809009, astro-ph9503122,
  // 2609.02726, 2609.04318). Guard `perfect_kernel_batch77q::amsmath_old_form_matrices_keep_their_rows`.
  // `\matrix a&b\\ c&d\endmatrix`, AMS-TeX's form, which amsmath 1.2 set without a word, stays the environment's
  // alignment, `\endmatrix` its end ([`old_form_ends_as_environment`]; math9902004, 1811.10950, math9709214,
  // math9906199, hep-th9710045).
  RawTeX!(
    r"\def\matrix@check#1{\expandafter\ifx\csname\@currenvir\endcsname#1\else\matrix@error#1\expandafter\@gobble\fi}
\def\matrix@error#1{\@amsmath@err{Old form `\string#1' should be \string\begin{\expandafter\@gobble\string#1}}{`\string#1{...}' is old Plain-TeX syntax whose use is ill-advised in LaTeX.}}
\def\lx@ams@matrix@check#1{\expandafter\ifx\csname\@currenvir\endcsname#1\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}"
  );
  DefMacro!("\\lx@ams@old@form DefToken {}{}", sub[(cs, environment, plain)] {
    Ok(if old_form_ends_as_environment(&cs) { environment } else { plain })
  });
  // The matrices and `{cases}` open an `\array{…}` (amsmath.sty:1073-1075, :1121-1126), whose peek (latex.ltx:16563)
  // leaves its `{` in `\@let@token`: a tab mark peeked before them is gone at the first cell.
  DefMacro!(
    "\\matrix",
    r"\lx@ams@matrix@check\matrix
{\let\@let@token\bgroup\lx@ams@matrix{name=matrix,datameaning=matrix}}
{\matrix@error\matrix\lx@ams@old@form\matrix{\lx@ams@matrix{name=matrix,datameaning=matrix}}{\lx@gen@plain@matrix{name=matrix,datameaning=matrix}}}"
  );
  DefMacro!("\\endmatrix", "\\lx@end@ams@matrix");
  DefMacro!(
    "\\pmatrix",
    r"\lx@ams@matrix@check\pmatrix
{\let\@let@token\bgroup\lx@ams@matrix{name=pmatrix,datameaning=matrix,left=\lx@left(,right=\lx@right)}}
{\matrix@error\pmatrix\lx@ams@old@form\pmatrix{\lx@ams@matrix{name=pmatrix,datameaning=matrix,left=\lx@left(,right=\lx@right)}}{\lx@gen@plain@matrix{name=pmatrix,datameaning=matrix,left=\lx@left(,right=\lx@right)}}}"
  );
  DefMacro!("\\endpmatrix", "\\lx@end@ams@matrix");
  DefMacro!(
    "\\bmatrix",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=bmatrix,datameaning=matrix,left=\\lx@left[,right=\\lx@right]}"
  );
  DefMacro!("\\endbmatrix", "\\lx@end@ams@matrix");
  DefMacro!(
    "\\Bmatrix",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=Bmatrix,datameaning=matrix,left=\\lx@left\\lbrace,right=\\lx@right\\rbrace}"
  );
  DefMacro!("\\endBmatrix", "\\lx@end@ams@matrix");
  DefMacro!(
    "\\vmatrix",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=vmatrix,delimitermeaning=determinant,datameaning=matrix,left=\\lx@left|,right=\\lx@right|}"
  );
  DefMacro!("\\endvmatrix", "\\lx@end@ams@matrix");
  DefMacro!(
    "\\Vmatrix",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=Vmatrix,delimitermeaning=norm,datameaning=matrix,left=\\lx@left\\lVert,right=\\lx@right\\rVert}"
  );
  DefMacro!("\\endVmatrix", "\\lx@end@ams@matrix");
  // Perl has a typo: "atameaning" instead of "datameaning". Match Perl to avoid XMDual wrapping. The class (ours,
  // issue 1254, OD #1041): LaTeXML.css sets a scriptstyle array's rows close to TeX's (amsmath.sty `\smallmatrix`,
  // `\subarray`).
  DefMacro!(
    "\\smallmatrix",
    "\\lx@ams@matrix{name=smallmatrix,atameaning=matrix,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}"
  );
  DefMacro!("\\endsmallmatrix", "\\lx@end@ams@matrix");

  //======================================================================
  // Perl: amsmath.sty.ltxml lines 687-721 — cases environments
  DefMacro!(
    "\\lx@ams@cases{}",
    "\\lx@gen@cases@bindings{#1}\\lx@ams@cr@binding\\lx@ams@cases@{#1}\\lx@begin@alignment"
  );
  DefMacro!(
    "\\lx@end@ams@cases",
    "\\lx@hidden@cr{}\\lx@end@alignment\\lx@end@gen@cases"
  );

  DefMacro!(
    "\\cases",
    r"\lx@ams@matrix@check\cases
{\let\@let@token\bgroup\lx@ams@cases{name=cases,meaning=cases,left=\lx@left\lbrace}}
{\matrix@error\cases\lx@ams@old@form\cases{\lx@ams@cases{name=cases,meaning=cases,left=\lx@left\lbrace}}{\lx@gen@plain@cases{meaning=cases,left=\lx@left\lbrace,conditionmode=text,style=\textstyle}}}"
  );
  DefMacro!("\\endcases", "\\lx@end@ams@cases");

  //======================================================================
  // Section 4.2 Math spacing commands
  // \, == \thinspace, \: == \medspace, \; == \thickspace
  // \! == \negthinspace, plus \quad, \qquad, \negmedspace, \negthickspace
  // these are now native to LaTeX (see latex_constructs.rs C.7.7 Spacing,
  // mirroring Perl latex_constructs.pool.ltxml L2498-2525). The amsmath
  // pool no longer redefines them; amsmath.sty:155-175 declares them again over a package loaded before it
  // (tipa.sty:429-458's T3 text accents `\!` `\;` `\:`), so the binding re-asserts the kernel's
  // (witnesses 2603.03017, 2605.00529, 2608.02769).
  latexml_engine::latex_constructs::define_amsmath_tmspace_commands()?;

  // amsmath.sty:178 `\mspace#1{\mskip#1\relax}` reads a mu glue (Perl's MuDimension, amsmath.sty.ltxml:834, drops
  // `plus 1mu`); its box is the glue's width in the style's math unit (tex.web §716), where Perl's sizer gives 0 and
  // the default one measured the text "1.5mu" (witness 2506.12681; OD 1512).
  DefConstructor!("\\mspace{MuGlue}", "<ltx:XMHint name='mspace' width='#1'/>",
  after_digest => sub[whatsit] {
    let skip = match whatsit.get_arg(1).map(|arg| arg.data()) {
      Some(DigestedData::RegisterValue(RegisterValue::MuGlue(mu))) => Some(mu.skip),
      _ => None,
    };
    if let Some(skip) = skip {
      let unit = lookup_font().map_or(0, |font| font.math_mu_width());
      let width = Dimension::new(font::delimiter::mu_mult(skip, unit));
      whatsit.set_property("width", Stored::Dimension(width));
      whatsit.set_property("height", Stored::Dimension(Dimension::default()));
      whatsit.set_property("depth", Stored::Dimension(Dimension::default()));
    }
  });

  // Real amsmath defines `\tmspace#1#2#3` as
  //   \def\tmspace#1#2#3{\ifmmode\mskip#1#2\else\kern#1#3\fi}
  // i.e. math-mode muskip or text-mode kern. Perl's LaTeXML amsmath
  // binding never defines it (it is elsewhere replaced by the expanded
  // equivalents in latex_dump.pool.ltxml), but real source that expands
  // amsmath's `\,` via its original macro path still invokes `\tmspace`
  // directly. We model it as a no-op consumer of its three arguments —
  // the visual spacing is lost, but we avoid a cascade of
  // Error:undefined that trips `_` into subscript-in-text-mode chaos.
  def_macro_noop("\\tmspace{}{}{}")?;

  //======================================================================
  // Section 4.3 Dots
  DefMath!("\\dotsc", "\u{2026}", role => "ID", alias => "\\dotsc");
  DefMath!("\\dotsb", "\u{22EF}", role => "ID", alias => "\\dotsb");
  DefMath!("\\dotsm", "\u{22EF}", role => "ID", alias => "\\dotsm");
  DefMath!("\\dotsi", "\u{22EF}", role => "ID", alias => "\\dotsi");
  DefMath!("\\dotso", "\u{2026}", role => "ID", alias => "\\dotso");

  def_macro_noop("\\DOTSB")?;
  def_macro_noop("\\DOTSI")?;
  def_macro_noop("\\DOTSX")?;
  Let!("\\hdots", "\\lx@ldots");

  // Perl amsmath.sty.ltxml (upstream #2837): `\hdotsfor[]{Number}` spans N
  // alignment columns — expand to N `\hdots` separated by alignment tabs so
  // the dots occupy N cells (previously N `\hdots` piled into ONE cell).
  // The optional argument (visual dot spacing) is ignored, as upstream.
  // Still a gullet-level DefMacro (not a primitive) so `\edef` resolves it.
  DefMacro!("\\hdotsfor [] {Number}", sub[(_opt, n)] {
    let count = n.value_of().max(1) as usize;
    let mut toks: Vec<Token> = Vec::with_capacity(2 * count - 1);
    for i in 0..count {
      if i > 0 {
        toks.push(T_ALIGN!());
      }
      toks.push(T_CS!("\\hdots"));
    }
    Ok(Tokens::new(toks))
  });

  // Perl amsmath L848-860: Smart \dots — peek at following token's role.
  // If ADDOP/BINOP/MULOP/RELOP → use ⋯ (cdots), else → … (ldots)
  // Read the next token, digest it, check its role, then put it back.
  def_primitive(
    T_CS!("\\lx@math@dots"),
    None,
    Some(PrimitiveBody::Closure(Rc::new(|_args: Vec<ArgWrap>| {
      // Read and digest the next box (like Perl's Digested parameter)
      let mut after_boxes = Vec::new();
      while let Some(tok) = read_x_token(Some(false), false, None)? {
        check_timeout_reading()?;
        // A column end (`&`, or the `\cr` a `\\` or the table's end expands to) is not the dots' following box, as
        // Perl's `Digested` parameter stops there: digested here, the next cell (1910.00678) or row (1001.4334) would
        // join this one. It bites where the column's template ends with the cell (`r@{}`, a starred matrix's `r`).
        if is_column_end(&tok).is_some() {
          unread_one(tok);
          break;
        }
        after_boxes = invoke_token(&tok)?;
        if !after_boxes.is_empty() {
          break;
        }
      }
      let after = after_boxes.first();
      let role = after
        .and_then(|d| d.get_property("role"))
        .map(|r| r.to_string())
        .unwrap_or_default();
      let is_binop = matches!(role.as_str(), "ADDOP" | "BINOP" | "MULOP" | "RELOP");
      let ch = if is_binop { "\u{22EF}" } else { "\u{2026}" };
      let font = lookup_font()
        .unwrap()
        .merge(fontmap!(family => "serif", series => "medium", shape => "upright"))
        .specialize(ch);
      let tbox = Tbox::new(
        pin(ch),
        Some(Rc::new(font)),
        None,
        Tokens!(T_CS!("\\dots")),
        stored_map!("mode" => "math", "name" => "dots", "role" => "ID", "isMath" => true),
      );
      let mut result: Vec<Digested> = vec![Digested::from(tbox)];
      result.extend(after_boxes); // put back the digested token
      Ok(result)
    }))),
    PrimitiveOptions {
      scope: Some(Scope::Global),
      ..PrimitiveOptions::default()
    },
  )?;
  // Perl amsmath.sty.ltxml L860 passes `robust => 1` so \dots survives
  // \write/\edef expansion — the math/text dispatch stays frozen rather
  // than being pre-resolved against the wrong mode.
  DefMacro!("\\dots", r"\ifmmode\lx@math@dots\else\lx@ldots\fi",
    scope => Some(Scope::Global), robust => true);

  //======================================================================
  // Section 4.9 Extensible arrows
  // Perl: amsmath.sty.ltxml lines 921-950
  DefConstructor!(
    "\\lx@long@arrow DefToken {} OptionalInScriptStyle InScriptStyle",
    r###"?#3(<ltx:XMApp role='ARROW'><ltx:XMWrap role='UNDERACCENT'>#3</ltx:XMWrap><ltx:XMApp role='ARROW'><ltx:XMWrap role='OVERACCENT'>#4</ltx:XMWrap>#2</ltx:XMApp></ltx:XMApp>)(<ltx:XMApp role='ARROW'><ltx:XMWrap role='OVERACCENT'>#4</ltx:XMWrap>#2</ltx:XMApp>)"###,
    // No stacked sizer: TeX's `\ext@arrow` (amsmath.sty:1012-1025) is as wide as the larger of the arrow and each
    // label plus an `\mkern` pad whose digits differ between amsmath, mathtools and extarrows (row XARROWPAD).
    reversion => sub[_whatsit, args] {
      // Perl: ($cs, ($under ? (T_OTHER('['), Revert($under), T_OTHER(']')) : ()), T_BEGIN, Revert($over), T_END)
      let cs_rev = match &args[0] { Some(inner) => inner.revert()?, None => Tokens!() };
      let under_rev = match &args[2] { Some(inner) => inner.revert()?, None => Tokens!() };
      let over_rev = match &args[3] { Some(inner) => inner.revert()?, None => Tokens!() };
      let mut tks = Vec::new();
      tks.extend(cs_rev.unlist());
      if !under_rev.is_empty() {
        tks.push(T_OTHER!("["));
        tks.extend(under_rev.unlist());
        tks.push(T_OTHER!("]"));
      }
      tks.push(T_BEGIN!());
      tks.extend(over_rev.unlist());
      tks.push(T_END!());
      Ok(Tokens::new(tks))
    }
  );
  // Robust, as amsmath.sty:1027 `\DeclareRobustCommand{\xrightarrow}[2][]` (extarrows.sty:47 `\providecommand`, whose
  // optional argument protects it) keeps `\protect\xrightarrow` in a `\protected@edef`: the body names itself, so an
  // edef re-expanded it without end (natbib `\bibfield`, 2007.15542; Perl the same, KNOWN_PERL_ERRORS #1302). Guard
  // `perfect_kernel_batchregfixo::xrightarrow_in_a_protected_edef`.
  DefMacro!(
    "\\xrightarrow",
    "\\lx@long@arrow{\\xrightarrow}{\\lx@stretchy@rightarrow}",
    robust => true
  );

  // amsmath.sty L1012: `\def\ext@arrow#1#2#3#4#5#6#7` — the internal
  // extension-arrow builder. #1..#4 are the four `\mkern` amounts, #5 the
  // arrow renderer, #6 the below-label, #7 the above-label.
  // amsmath.sty L971: `\def\arrowfill@#1#2#3#4` — the stretchy-arrow renderer.
  // User code calls both directly when defining custom arrows; we don't model
  // stretchy rendering: `\ext@arrow` relates by its fill #5, labels as scripts. The fill is set in an `\hbox`
  // (amsmath.sty:1014): a package fill opens its own `$…$` (halloweenmath.sty:873-882; TL manual halloweenmath-man).
  //
  // EVERY parameter of both is a plain TeX undelimited argument: it reads a
  // single token OR a balanced `{...}` group. Spelling any of them `Token`
  // reads only the opening `{` of a braced argument and spills the remainder
  // (including its closing `}`) back into the stream, where the stray `}`
  // closes the enclosing math group and the rest of the document is swallowed
  // into the leaked `<ltx:XMath>`. So all seven / all four are `{}`.
  //
  // The braced form is what extpfeil.sty's `\newextarrow` generates:
  //   \newcommand*{#1}[2][]{\ext@arrow #2{\arrowfill@#3}{##1}{##2}}
  // with `#2` an mkern quadruple that is NOT always four single digits —
  // `\newextarrow{\xtwoheadleftarrow}{500{40}}{…}` makes #4 the group `{40}`
  // (an mkern amount ≥ 10 has to be braced), and `{\arrowfill@#3}` makes #5 a
  // group whose own first argument may be braced in turn
  // (`\arrowfill@{\mapstochar\relbar}\relbar\rightarrow`).
  // Witnesses: 2411.17873, 2412.00464 (amsmath's own `0359`/`3095` arrows);
  // 1308.1071 (extpfeil `\xmapsto`, arg 5); 2606.01903 and 2606.14212
  // (extpfeil `\xtwoheadleftarrow`/`\xtwoheadrightarrow`, arg 4 — 258 and 3
  // errors in Perl, which has no `\ext@arrow` at all, vs a 1000-error runaway
  // and a 194-error one here).
  DefMacro!(
    "\\ext@arrow {}{}{}{}{}{}{}",
    "{\\mathrel{\\hbox{#5\\displaystyle}}\\@ifnotempty{#7}{^{#7}}\\@ifnotempty{#6}{_{#6}}}"
  );
  // amsmath.sty:971-976 draws `#4#1 … \cleaders #2 … #3`: the heads #1 and #3 are the glyph. An end that is just the
  // fill `\relbar`/`\Relbar` is dropped (both: the fill #2), equal ends count once, and a left/right pair of
  // `\lx@arrowfill@compose` is its one composed arrow. Witnesses 2405.01836 (mhchem `<=>`), 1308.1071 (extpfeil `\xmapsto`).
  // The name's separator is `@`, not `|`: `|` may be active when amsmath loads (ltxguide.cls:142; TL manual moreenum-doc).
  RawTeX!(
    r"\def\lx@arrowfill@relbar{\relbar}\def\lx@arrowfill@Relbar{\Relbar}
\def\lx@arrowfill@end#1{\def\lx@arrowfill@tmp{#1}%
\ifx\lx@arrowfill@tmp\lx@arrowfill@relbar\let\lx@arrowfill@tmp\@empty\fi
\ifx\lx@arrowfill@tmp\lx@arrowfill@Relbar\let\lx@arrowfill@tmp\@empty\fi}
\def\arrowfill@#1#2#3#4{\ensuremath{%
\lx@arrowfill@end{#1}\let\lx@arrowfill@a\lx@arrowfill@tmp\lx@arrowfill@end{#3}\let\lx@arrowfill@b\lx@arrowfill@tmp
\ifx\lx@arrowfill@a\lx@arrowfill@b\let\lx@arrowfill@b\@empty\fi
\ifx\lx@arrowfill@a\@empty\ifx\lx@arrowfill@b\@empty\def\lx@arrowfill@a{#2}\fi\fi
\ifcsname lx@arrowfill@\detokenize{#1}@\detokenize{#3}\endcsname
\csname lx@arrowfill@\detokenize{#1}@\detokenize{#3}\endcsname\else\lx@arrowfill@a\lx@arrowfill@b\fi}}
\def\lx@arrowfill@compose#1#2#3{\expandafter\def\csname lx@arrowfill@\detokenize{#1}@\detokenize{#2}\endcsname{#3}}
\lx@arrowfill@compose\leftarrow\rightarrow\leftrightarrow
\lx@arrowfill@compose\Leftarrow\Rightarrow\Leftrightarrow
\lx@arrowfill@compose\longleftarrow\longrightarrow\longleftrightarrow
\lx@arrowfill@compose\Longleftarrow\Longrightarrow\Longleftrightarrow
\lx@arrowfill@compose{\mapstochar\relbar}\rightarrow\mapsto"
  );
  // amsmath.sty:977-982: each named fill is `\arrowfill@` short of its style #4; a two-headed one keeps its
  // single glyph (↔, ⇔).
  DefMacro!("\\rightarrowfill@ {}", "\\ensuremath{\\rightarrow}");
  DefMacro!("\\leftarrowfill@ {}", "\\ensuremath{\\leftarrow}");
  DefMacro!("\\leftrightarrowfill@ {}", "\\ensuremath{\\leftrightarrow}");
  DefMacro!("\\Rightarrowfill@ {}", "\\ensuremath{\\Rightarrow}");
  DefMacro!("\\Leftarrowfill@ {}", "\\ensuremath{\\Leftarrow}");
  DefMacro!("\\Leftrightarrowfill@ {}", "\\ensuremath{\\Leftrightarrow}");
  DefMacro!(
    "\\xleftarrow",
    "\\lx@long@arrow{\\xleftarrow}{\\lx@stretchy@leftarrow}",
    robust => true
  );
  // extarrows.sty defines \xlongrightarrow/\xlongleftarrow with the
  // same look-and-feel as amsmath's \xrightarrow/\xleftarrow but using
  // a longer arrow base. We don't have a separate stretched-long
  // variant in our font set; reuse the standard arrow rendering.
  // Witnesses 2405.19992, 2406.05043.
  DefMacro!(
    "\\xlongrightarrow",
    "\\lx@long@arrow{\\xlongrightarrow}{\\lx@stretchy@rightarrow}",
    robust => true
  );
  DefMacro!(
    "\\xlongleftarrow",
    "\\lx@long@arrow{\\xlongleftarrow}{\\lx@stretchy@leftarrow}",
    robust => true
  );
  DefMacro!(
    "\\xlongLeftarrow",
    "\\lx@long@arrow{\\xlongLeftarrow}{\\lx@stretchy@Leftarrow}",
    robust => true
  );
  DefMacro!(
    "\\xlongRightarrow",
    "\\lx@long@arrow{\\xlongRightarrow}{\\lx@stretchy@Rightarrow}",
    robust => true
  );
  DefMath!("\\lx@stretchy@leftarrow", "\u{2190}",
    role => "ARROW", stretchy => true, alias => "\\leftarrow");
  DefMath!("\\lx@stretchy@rightarrow", "\u{2192}",
    role => "ARROW", stretchy => true, alias => "\\rightarrow");

  //======================================================================
  // amsmath.sty:110-113 (as amsfonts.sty:36 and exscale.sty:51): the large symbols follow the size of the formula, where
  // the kernel's keep 10pt (omxcmex.fd), so an accent or a rule grows with `\Large` (`font::accent`).
  RawTeX!(
    r"\ifcsname OMX/cmex/m/n\endcsname\DeclareFontShape{OMX}{cmex}{m}{n}{<-8>cmex7<8>cmex8<9>cmex9<10->cmex10}{}\fi"
  );
  // Section 4.10 Over and under arrows
  // Perl: amsmath.sty.ltxml lines 906-915
  // amsmath.sty:985-988 `\ams@renewcommand`s the kernel's two: the arrow stands on the formula, 1pt higher than there.
  DefMath!("\\lx@math@overrightarrow{}", "\u{2192}", operator_role => "OVERACCENT",
    operator_stretchy => true, name => "overrightarrow", alias => "\\overrightarrow");
  DefMath!("\\lx@math@overleftarrow{}", "\u{2190}", operator_role => "OVERACCENT",
    operator_stretchy => true, name => "overleftarrow", alias => "\\overleftarrow");
  DefMath!("\\underrightarrow{}", "\u{2192}",
    operator_role => "UNDERACCENT", operator_stretchy => true);
  DefMath!("\\underleftarrow{}", "\u{2190}",
    operator_role => "UNDERACCENT", operator_stretchy => true);
  DefMath!("\\overleftrightarrow{}", "\u{2194}",
    operator_role => "OVERACCENT", operator_stretchy => true);
  DefMath!("\\underleftrightarrow{}", "\u{2194}",
    operator_role => "UNDERACCENT", operator_stretchy => true);
  // Section 4.10 `\overset`/`\underset`, 4.5 `\dddot`/`\ddddot`, 4.6 `\leftroot`/`\uproot`, 4.13 `\smash`, 7.1
  // `{subarray}`/`\substack`, 7.2 `\sideset` and `\boxed`: the commands setstack.sty copies from amsmath.
  define_ams_setstack_commands()?;
  DefConstructor!(
    "\\overunderset InScriptStyle InScriptStyle {}",
    r###"<ltx:XMApp><ltx:XMWrap role='OVERACCENT'>#1</ltx:XMWrap><ltx:XMApp><ltx:XMWrap role='UNDERACCENT'>#2</ltx:XMWrap><ltx:XMArg>#3</ltx:XMArg></ltx:XMApp></ltx:XMApp>"###,
    // amsmath.sty:919-920 `\mathop{\kern\z@#3}\limits^{#1}_{#2}`.
    sizer => latexml_engine::tex_math::limits_sizer_of(3, Some(1), Some(2))
  );

  //======================================================================
  // Section 4.11 Fractions and related commands

  // Section 4.11.1 The \frac, \dfrac, and \tfrac commands
  DefConstructor!(
    "\\tfrac ScriptStyle ScriptStyle",
    r###"<ltx:XMApp><ltx:XMTok meaning='divide' role='FRACOP' mathstyle='text'/><ltx:XMArg>#1</ltx:XMArg><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>"###,
    // Perl amsmath.sty.ltxml:997, 1003 (`\dfrac`), 1072 (`\lx@@genfrac`): fracSizer, plus TeX's delimiters (OD 1508).
    // Its style is its own (amsmath.sty:312 `\@genfrac`), not the one of a `\binom` or `\over` around it.
    properties => { stored_map!("own_mathstyle" => true) },
    sizer => latexml_engine::tex_math::frac_sizer_of(1, 2, Some("text"))
  );
  DefConstructor!(
    "\\dfrac TextStyle TextStyle",
    r###"<ltx:XMApp><ltx:XMTok meaning='divide' role='FRACOP' mathstyle='display'/><ltx:XMArg>#1</ltx:XMArg><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>"###,
    properties => { stored_map!("own_mathstyle" => true) },
    sizer => latexml_engine::tex_math::frac_sizer_of(1, 2, Some("display"))
  );

  //======================================================================
  // Section 4.11.2 The \binom, \dbinom, and \tbinom commands
  // amsmath.sty:239-241 builds them on `\genfrac`, never on the user-level `\atop`; Perl's amsmath.sty.ltxml:1020-1025
  // uses `\atop`, which a document may redefine (`\renewcommand{\atop}[2]{…}`: its second argument is then the
  // closing brace, KNOWN_PERL_ERRORS #994; 1010.0429, 1209.4365, 1308.4325, 1806.09142, 1904.01263). Here they are the
  // kernel's `\atop` body itself (tex_math.rs), the fraction `\genfrac` gives, which no document's `\atop` reaches —
  // not even one redefined before amsmath loads, which `\@@atop` (:212) then saves (pdflatex: amsgen.sty:27-38's
  // "Unable to properly define \@@atop", not raised here, amsgen_sty.rs; its binomials intact). Guards
  // `perfect_kernel_batch77q::{binom_ignores_a_redefined_atop, binom_ignores_an_atop_redefined_before_amsmath}`.
  DefMath!("\\binom{}{}", r"{\left({{#1}\lx@generalized@over{\atop}{thickness=0pt}{#2}}\right)}",
    meaning => "binomial");
  DefMath!("\\tbinom{}{}", r"{\textstyle\left({{#1}\lx@generalized@over{\atop}{thickness=0pt}{#2}}\right)}",
    meaning => "binomial");
  DefMath!("\\dbinom{}{}", r"{\displaystyle\left({{#1}\lx@generalized@over{\atop}{thickness=0pt}{#2}}\right)}",
    meaning => "binomial");

  //======================================================================
  // amsmath.sty:211-216 saves the six generalized-fraction primitives under
  // `\@@over` … `\@@abovewithdelims`, and :397 `\overline` under `\@@overline` (no witness of its own; the kernel's
  // `\meaning` of them is the primitive, KNOWN_PERL_ERRORS #985) (`\@saveprimitive`, amsgen_sty.rs)
  // BEFORE its `\primfrac` wrappers; a document that
  // restores them (abntexto.tex:187 `\let\over=\@@over`) otherwise unsets
  // `\over`. Perl's amsmath.sty.ltxml omits the block (SHARED); the :227
  // `\renewcommand\over{\primfrac{over}}` warning wrappers stay unported, as
  // in Perl. Guard: `perfect_kernel_batch56::amsmath_saves_fraction_primitives`.
  RawTeX!(
    r"\@saveprimitive\over\@@over \@saveprimitive\atop\@@atop \@saveprimitive\above\@@above
\@saveprimitive\overwithdelims\@@overwithdelims \@saveprimitive\atopwithdelims\@@atopwithdelims
\@saveprimitive\abovewithdelims\@@abovewithdelims
\@saveprimitive\overline\@@overline"
  );
  // amsmath.sty:398 `\DeclareRobustCommand{\overline}[1]{\@@overline{#1}}`: one undelimited argument, unexpanded and
  // braced again, so `\overline\X` lines all of `\X` (math-ph0109030: `\quer\ymwirk`, which starts with `\ifthenelse`),
  // as Perl's kernel `\overline{}` everywhere (TeX_Math.pool.ltxml:989). Locked and protected as the kernel's is.
  DefMacro!("\\overline{}", r"\@@overline{#1}", locked => true, protected => true);
  // amsmath.sty:949-950 `\std@minus`/`\std@equal` (the non-Umathcode branch), read by packages that build
  // extensible arrows on amsmath's internals (halloweenmath.sty:1233). Perl's amsmath.sty.ltxml omits them (SHARED).
  // Guard: `perfect_kernel_batch56::sweep46_single_name_gaps`.
  // `\std@minus`/`\std@equal` as the symbols themselves: our user-facing
  // `\mathcode` register read is not synced with the init glyph store (a
  // `\mathchardef` of `\mathcode`\-` read 0 and rendered Γ), so the faithful
  // `\mathchardef` form waits for that seam.
  DefMath!("\\std@minus", "\u{2212}", role => "ADDOP", meaning => "minus");
  DefMath!("\\std@equal", "=", role => "RELOP", meaning => "equals");
  // amsmath.sty:983/:998 `\overarrow@`/`\underarrow@`
  arrow_fill::define_arrow_accents()?;
  // Section 4.11.3 The \genfrac command
  // Perl: amsmath.sty.ltxml lines 1016-1094
  // \genfrac{open}{close}{thickness}{style}{numerator}{denominator}
  // Robust, as amsmath.sty:244 `\DeclareRobustCommand{\genfrac}[4]`: a scanner that expands its input token by token
  // (xy's matrix-entry reader, xymatrix.tex) meets `\protect\genfrac` and not the body's bare `\if.#1.\else…\fi`, which
  // leaked "Didn't expect a \fi" (0704.1039: 101 Errors, then TooManyErrors and the bibliography lost). Perl's
  // amsmath.sty.ltxml:1032 is a plain macro too (KNOWN_PERL_ERRORS #1115). Guard
  // `perfect_kernel_batch78s::genfrac_in_an_xymatrix_entry`.
  DefMacro!(
    "\\genfrac{}{}{}{}{}{}",
    r"\lx@genfrac{\if.#1.\else\lx@left#1\fi}{\if.#2.\else\lx@right#2\fi}{#3}{#4}{#5}{#6}",
    robust => true
  );
  DefMacro!(
    "\\lx@genfrac{}{}{}{}{}{}",
    r"\if @#3@\if.#4.\lx@@genfrac{#1}{#2}{#5}{#6}\else\lx@@genfrac{#1}{#2}[#4]{#5}{#6}\fi\else\if.#4.\lx@@genfrac{#1}[#3]{#2}{#5}{#6}\else\lx@@genfrac{#1}[#3]{#2}[#4]{#5}{#6}\fi\fi"
  );

  // Perl: DefConstructor('\lx@@genfrac{}[Dimension]{}[Number]', ...)
  // NOTE: Perl reads numer/denom manually in afterDigest with MergeFont in scope.
  // We take 4 formal args; numer/denom are read manually in afterDigest.
  DefConstructor!(
    "\\lx@@genfrac {} [Dimension] {} [Number]",
    // Perl: the middle XMApp is always present; the ?#needXMDual conditionals wrap it in XMDual.
    // The false branch of both conditionals is empty "()" — NOT a duplicate fraction.
    r###"?#needXMDual(<ltx:XMDual><ltx:XMApp><ltx:XMRef _xmkey='#xmkey0'/><ltx:XMRef _xmkey='#xmkey1'/><ltx:XMRef _xmkey='#xmkey2'/></ltx:XMApp><ltx:XMWrap>#open)()<ltx:XMApp><ltx:XMTok _xmkey='#xmkey0' role='#role' meaning='#meaning' mathstyle='#mathstyle' thickness='#thickness'/><ltx:XMArg _xmkey='#xmkey1'>#top</ltx:XMArg><ltx:XMArg _xmkey='#xmkey2'>#bottom</ltx:XMArg></ltx:XMApp>?#needXMDual(#close</ltx:XMWrap></ltx:XMDual>)()"###,
    alias => "\\genfrac",
    sizer => latexml_engine::tex_math::frac_sizer_of_properties("open", "close"),
    after_digest => sub[whatsit] {
      // Clone args upfront to avoid borrow conflicts with set_property
      let open = whatsit.get_arg(1).cloned();
      let thickness = whatsit.get_arg(2).cloned();
      let close = whatsit.get_arg(3).cloned();
      let stylecode_str = whatsit.get_arg(4).map(|a| a.to_attribute());

      let stylecode: Option<i64> = stylecode_str.as_ref().and_then(|s| s.parse::<i64>().ok());
      let mathstyle = match stylecode {
        None => {
          // Perl: LookupValue('font')->getMathstyle
          lookup_font()
            .and_then(|f| f.mathstyle.as_ref().map(|ms| ms.to_string()))
            .unwrap_or_default()
        },
        Some(0) => "display".to_string(),
        Some(1) => "text".to_string(),
        Some(2) => "script".to_string(),
        _ => "scriptscript".to_string(),
      };

      // Perl: $stomach->bgroup; MergeFont(mathstyle => $mathstyle); MergeFont(fraction => 1);
      //         my $numer = Digest($stomach->getGullet->readArg);
      //         my $denom = Digest($stomach->getGullet->readArg);
      // Perl `readArg` with no `$expanded` flag reads raw tokens without
      // expansion (Gullet.pm:732-744) and `Digest` runs them through the
      // stomach. The Rust port previously used `ExpansionLevel::Full`,
      // which forces protected expandables to expand — fatal for the
      // recursive math-wrapper CSes (`\choose`, `\atop`, `\over`, …)
      // that re-expand to themselves inside `\lx@generalized@over{...}`.
      // Driver: 2510.27411 — `\multiset` body uses `\genfrac` and the
      // caller writes `\multiset{{B+N\choose B}}{E_i}`; full expansion
      // of the numerator runs `\choose` → `\choose` → … to OOM.
      // Match Perl: read raw tokens, then digest.
      bgroup();
      merge_font(Font { mathstyle: Some(Cow::Owned(mathstyle.clone())), ..Font::default() });
      merge_font(Font { fraction: Some(true), ..Font::default() });
      // Each part digested one brace up, as amsmath.sty:312 `\@genfrac` sets it in `{#1{\begingroup#4\endgroup…#5}}`
      // (tex.web §357): an `&` it reads ends no alignment cell (KNOWN_PERL_ERRORS #1419).
      let digest_braced = |tokens: Tokens| {
        increment_align_group_count();
        let digested = digest(tokens);
        decrement_align_group_count();
        digested
      };
      let numer_tokens = read_arg(ExpansionLevel::Off)?;
      let numer = digest_braced(numer_tokens.clone())?;
      let denom_tokens = read_arg(ExpansionLevel::Off)?;
      let denom = digest_braced(denom_tokens.clone())?;
      egroup()?;

      // thickness=0pt means no rule line (like \atop), so meaning is empty.
      // Perl checks raw dimension value (not rounded attribute string),
      // so 0.01ex (≈0.04pt, rounds to "0.0pt") still gets meaning="divide".
      let thickness_str = thickness.as_ref().map(|t| t.to_attribute()).unwrap_or_default();
      let thickness_is_zero = if thickness.is_none() {
        false // No thickness → use default rule line → meaning="divide"
      } else {
        // Check the raw to_attribute which uses 1 decimal place
        // For exact 0: to_attribute = "0.0pt"
        // For "0.0ex" input: Dimension(0) → to_attribute = "0.0pt"
        // For "0.01ex" input: Dimension(~2821) → to_attribute = "0.0pt" BUT original is non-zero
        // Use the stored token string to check the original input
        let raw = thickness.as_ref().map(|t| t.to_string()).unwrap_or_default();
        raw.trim() == "0.0pt" || raw.trim() == "0pt"
      };
      let meaning = if thickness_is_zero {
        String::new()
      } else {
        "divide".to_string()
      };

      let has_open = open.as_ref().is_some_and(|o| !o.to_string().trim().is_empty());
      let has_close = close.as_ref().is_some_and(|c| !c.to_string().trim().is_empty());

      if has_open || has_close {
        whatsit.set_property("needXMDual", "1");
        whatsit.set_property("xmkey0", get_xmarg_id()?);
        whatsit.set_property("xmkey1", get_xmarg_id()?);
        whatsit.set_property("xmkey2", get_xmarg_id()?);
      }
      if has_open
        && let Some(ref o) = open { whatsit.set_property("open", o.clone()); }
      if has_close
        && let Some(ref c) = close { whatsit.set_property("close", c.clone()); }
      whatsit.set_property("role", "FRACOP");
      if !meaning.is_empty() {
        whatsit.set_property("meaning", meaning);
      }
      if !mathstyle.is_empty() {
        whatsit.set_property("mathstyle", mathstyle);
      }
      if !thickness_str.is_empty() {
        whatsit.set_property("thickness", thickness_str);
      }
      whatsit.set_property("top", numer);
      whatsit.set_property("bottom", denom);

      // Build custom reversion: \genfrac{open_char}{close_char}{thickness}{style}{numer}{denom}
      // Perl: $open->getArg(1) to unwrap \lx@left whatsit, getting raw delimiter
      let mut rev_tokens: Vec<Token> = vec![T_CS!("\\genfrac"), T_BEGIN!()];
      // Extract raw delimiter from open arg (unwrap \lx@left whatsit)
      // Perl: $open = $open->getArg(1) if ref $open eq 'Whatsit'
      if let Some(ref o) = open {
        let reverted = o.revert()?;
        // Filter out CS tokens (\left, \lx@left) to keep just the delimiter char
        for t in reverted.unlist() {
          let cc = t.get_catcode();
          if cc != Catcode::CS && cc != Catcode::ESCAPE { rev_tokens.push(t); }
        }
      }
      rev_tokens.push(T_END!());
      rev_tokens.push(T_BEGIN!());
      if let Some(ref c) = close {
        let reverted = c.revert()?;
        for t in reverted.unlist() {
          let cc = t.get_catcode();
          if cc != Catcode::CS && cc != Catcode::ESCAPE { rev_tokens.push(t); }
        }
      }
      rev_tokens.push(T_END!());
      rev_tokens.push(T_BEGIN!());
      if let Some(ref th) = thickness {
        rev_tokens.extend(th.revert()?.unlist());
      }
      rev_tokens.push(T_END!());
      rev_tokens.push(T_BEGIN!());
      if let Some(sc) = whatsit.get_arg(4) {
        rev_tokens.extend(sc.revert()?.unlist());
      }
      rev_tokens.push(T_END!());
      rev_tokens.push(T_BEGIN!());
      rev_tokens.extend(numer_tokens.unlist());
      rev_tokens.push(T_END!());
      rev_tokens.push(T_BEGIN!());
      rev_tokens.extend(denom_tokens.unlist());
      rev_tokens.push(T_END!());
      whatsit.set_property("reversion", Stored::Tokens(Tokens::new(rev_tokens)));

      Ok(Vec::new())
    }
  );

  //======================================================================
  // Section 4.14.2 Vertical bar notations
  DefMath!("\\lvert", "|", role => "OPEN",  stretchy => false);
  DefMath!("\\lVert", "\u{2225}", role => "OPEN",  stretchy => false);
  DefMath!("\\rvert", "|", role => "CLOSE", stretchy => false);
  DefMath!("\\rVert", "\u{2225}", role => "CLOSE", stretchy => false);

  // Perl: amsmath.sty.ltxml line 85
  Let!("\\notag", "\\nonumber");

  // Perl: amsmath.sty.ltxml lines 87-91 (locked=>1 prevents `\tag` from
  // being redefined by downstream classes/packages — protects the
  // star-variant `\let\fnum@equation\relax` formatting-off semantics).
  //
  // We mirror the Perl `\expandafter\def\expandafter\theequation\expandafter{#2}`
  // chain verbatim. An earlier translation used `\edef\theequation{#2}` to
  // sidestep the `\tag{\theequation}` self-recursion, but `\edef` fully
  // expands `#2` — and when `#2` contains math like `$\binom{n}{m}$`,
  // `\binom`'s body recursion produces a >2 GB Tokens buffer (OOM).
  // The `\expandafter`-chain only one-step-expands the head token of `#2`, so a `\theequation` anywhere else in it
  // made `\theequation` call itself: `\tag*{(\theequation)$_i$}` (2408.12869) and `\tag{\thesection.\theequation}`
  // ran to `PushbackLimit` (Perl: out of memory; KPE #475). Real amsmath never redefines `\theequation`: the tag text
  // goes to `\df@tag` (amsmath.sty:1224-1227), so a `\theequation` in it is the counter's own. `\lx@ams@tag@text`
  // gives the tag text that meaning: the text is kept in `\lx@ams@tag@body` and `\theequation` is `\lx@ams@tag@print`,
  // which typesets it with `\theequation` the meaning it had (inside `\lx@equation@settag`'s group) — a `\theequation`
  // the text reaches through another macro too (`\tag{\thesubeqn}`, `\thesubeqn` = `\theequation\alph{subeqn}`: 74 of
  // run 336's papers looped: 1208.5957, 1209.0051). `\lx@ams@tag@print` is protected and takes no argument, so an
  // `\edef` keeps it whole rather than expanding the text into the macro again. Its group keeps the `\let` to the text
  // (a later `\theequation`, the refnum's, is the tag again), so a font switch in the text ends with it (amsmath's
  // `\maketag@@@` sets the parentheses in the same box: `\tag{\bfseries X}` has a bold closing parenthesis there).
  // Driver for OOM regression: 2311.16416 proof.tex L287 with
  // `\tag{$\binom{n}{m} \le n^{m}/m!$ and …}` (the text is not expanded).
  DefMacro!(
    "\\lx@ams@tag@print",
    "{\\let\\theequation\\lx@ams@theequation\\lx@ams@tag@body}",
    protected => true
  );
  DefPrimitive!("\\lx@ams@tag@text{}", sub[(text)] {
    // (a second `\tag` in the equation keeps the counter's meaning, not the first one's print)
    if !x_equals(&T_CS!("\\theequation"), &T_CS!("\\lx@ams@tag@print")) {
      Let!("\\lx@ams@theequation", "\\theequation");
    }
    DefMacro!(T_CS!("\\lx@ams@tag@body"), None, text);
    Let!("\\theequation", "\\lx@ams@tag@print");
  });
  // amsmath.sty:1253-1264: a row's tag is one ordinary argument (`\tag*\qedhere`, 1906.05984, 1612.02148, 2401.06684);
  // `\tag@in@display` would look for its brace past the row and the display's end. The text ends with `\unskip` (:1212),
  // which a command without its argument takes (`\tag\mbox{A}`); a starred one's here too, where TeX has an error.
  DefMacro!(
    "\\lx@ams@tag OptionalMatch:* {}",
    "\\lx@equation@settag{\\ifx#1*\\let\\fnum@equation\\relax\\fi\\lx@ams@tag@text{#2\\unskip}\\lx@make@reread@tags{equation}}"
  );
  Let!("\\tag@in@align", "\\lx@ams@tag");
  // amsmath.sty:2777-2791 `\def\tag@in@display#1#{…}`: what stands between `\tag` and its brace is tested for a `*` and
  // dropped (`\tag\hbox{NS}`, 0803.0210). An optional parameter: a paper's own `\tag` still takes the braced calls.
  DefParameterType!(CommandsBeforeBrace, sub[_inner, _extra] { read_commands_before_brace()? }, optional => true);
  DefMacro!(
    "\\tag OptionalMatch:* CommandsBeforeBrace {}",
    "\\lx@ams@tag#1{#3}"
  );
  Let!("\\tag@in@display", "\\tag");
  lock_against_files("\\tag");

  // Perl: amsmath.sty.ltxml line 100
  // \@ams@intertext ends the current alignment row, then inserts intertext via \noalign.
  // Perl: DefMacro('\@ams@intertext{}', '\lx@hidden@crcr\noalign{\@@ams@intertext{#1}}');
  DefMacro!(
    "\\@ams@intertext{}",
    "\\lx@hidden@crcr\\noalign{\\@@ams@intertext{#1}}"
  );
  // Reverts to `\intertext` (a `\shortintertext` too: open, post-merge); Perl shows `\@@ams@intertext` (KNOWN_PERL_ERRORS
  // #1227; 1301.0750, 1906.05085, 2107.14777).
  DefConstructor!(
    "\\@@ams@intertext{}",
    sub[document, args, _props] {
      if let Some(text) = args[0].as_ref() {
        intertext::construct_intertext(document, text)?;
      }
    },
    mode => "internal_vertical",
    alias => "\\intertext"
  );
  DefPrimitive!("\\lx@ams@let@intertext", {
    let_intertext();
  });
  // Standalone \intertext (outside alignment) — Perl L734-735
  // Inside alignment, \intertext is Let'd to \@ams@intertext by the alignment bindings.
  DefConstructor!(
    "\\intertext{}",
    "<ltx:p class='ltx_intertext'>#1</ltx:p>",
    mode => "internal_vertical"
  );

  // Perl L630: Tag('ltx:equation', afterClose => \&rearrangeLoneAMSAligned)
  // When an equation closes, check if it contains a lone aligned environment
  // and restructure into equationgroup/equation/MathFork.
  Tag!("ltx:equation", after_close => sub[document, node] {
    rearrange_lone_ams_aligned(document, node)?;
  });

  //======================================================================
  // Section 3.5 Equation groups without alignment (gather)
  // Perl: amsmath.sty.ltxml lines 382-415

  DefPrimitive!("\\@ams@gather@bindings", {
    ams_gather_bindings()?;
  });

  DefConstructor!("\\@@amsgather SkipSpaces DigestedBody",
  "#1",
  before_digest => { bgroup(); },
  after_construct => sub[document, _whatsit] {
    if let Some(mut last) = document.get_node().get_last_child() {
      rearrange_ams_gather(document, &mut last)?;
    }
  });
  DefPrimitive!("\\end@amsgather", {
    egroup()?;
  });

  // amsmath.sty:1410-1434, as amsmath defines it: `\collect@body\macro` hands the body up to the matching `\end` (the
  // nested `\begin…\end` pairs counted by `\push@begins`) to `\macro` as one argument. The display environments below
  // read their bodies their own way, so Perl's amsmath.sty.ltxml never defined it, and a document's environment built on
  // it failed: `\def\splitequation{\collect@body\@spliteq}` (2305.01517: 101 errors, a Fatal; 66 census papers call
  // it; KNOWN_PERL_ERRORS #1186). Guard `perfect_kernel_batch80a::amsmath_collect_body_builds_an_environment`.
  DefRegister!("\\@envbody" => Tokens!());
  RawTeX!(
    r"\def\addto@envbody#1{\global\@envbody\@xp{\the\@envbody#1}}%
\def\collect@body#1{\@envbody{\@xp#1\@xp{\the\@envbody}}\edef\process@envbody{\the\@envbody\@nx\end{\@currenvir}}%
\@envbody\@emptytoks \def\begin@stack{b}\begingroup\@xp\let\csname\@currenvir\endcsname\collect@@body
\edef\process@envbody{\@xp\@nx\csname\@currenvir\endcsname}\process@envbody}%
\def\push@begins#1\begin#2{\ifx\end#2\else b\@xp\push@begins\fi}%
\def\collect@@body#1\end#2{\edef\begin@stack{\push@begins#1\begin\end \@xp\@gobble\begin@stack}%
\ifx\@empty\begin@stack\endgroup\@checkend{#2}\addto@envbody{#1}\else\addto@envbody{#1\end{#2}}\fi
\process@envbody}"
  );

  // amsmath's display environments read their body with `\collect@body` before typesetting it
  // (amsmath.sty:1412-1434): `\collect@@body#1\end#2` takes the body as an argument delimited by `\end`, and a
  // delimited argument that is exactly one braced group loses that group (tex.web §400, :8162-8166). So
  // `\begin{align}{a&=b\\&=c}\end{align}` (`\def\bal#1\eal{\begin{align}{#1}\end{align}}`) typesets the
  // rows; our bindings read the body in the alignment directly, where the `&`s inside the braces were stray.
  // At the head of the body: one group, immediately followed by `\end`, is put back without its braces.
  // Only the first `\end`-delimited piece is looked at; a stripped group holding an inner `\begin…\end` derails
  // amsmath's own `\begin` count (`\push@begins`) in TeX, which is not modelled. Witnesses 2011.06919 2211.06952 1909.04856 2101.06401 (`\begin{align*}{%…}\end{align*}`).
  // Guard: `perfect_kernel_batch68z::braced_amsmath_body_loses_its_group`.
  DefMacro!("\\lx@ams@collect@body", sub[_args] {
    if peek_token()?.is_some_and(|t| t.get_catcode() == Catcode::BEGIN) {
      let open = read_token()?.unwrap();
      let (body, close) = read_balanced_with_close(ExpansionLevel::Off, false, false)?;
      let delimited = peek_token()?.is_some_and(|t| t == T_CS!("\\end"));
      match close {
        Some(_) if delimited => unread(body),
        Some(close) => {
          let mut group = vec![open];
          group.extend(body.unlist());
          group.push(close);
          unread_vec(group);
        },
        None => {
          let mut group = vec![open];
          group.extend(body.unlist());
          unread_vec(group);
        },
      }
    }
    Ok(Tokens!())
  });

  DefMacro!(
    "\\gather",
    "\\ifmmode\\let\\endgather\\endgathered\\gathered\\else\
     \\lx@hidden@bgroup\\@ams@gather@bindings\\@@amsgather\
     \\@equationgroup@numbering{numbered=1,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\endgather",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsgather\\lx@hidden@egroup"
  );
  DefMacro!(
    "\\csname gather*\\endcsname",
    "\\ifmmode\\expandafter\\let\\csname endgather*\\endcsname\\endgathered\\gathered\\else\
     \\lx@hidden@bgroup\\@ams@gather@bindings\\@@amsgather\
     \\@equationgroup@numbering{numbered=0,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\csname endgather*\\endcsname",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsgather\\lx@hidden@egroup"
  );

  //======================================================================
  // Section 3.6 Equation groups with mutual alignment (align)
  // Perl: amsmath.sty.ltxml lines 443-551

  DefPrimitive!("\\@ams@align@bindings", {
    ams_align_bindings()?;
  });

  DefConstructor!("\\@@amsalign SkipSpaces DigestedBody",
  "#1",
  before_digest => { bgroup(); },
  after_construct => sub[document, _whatsit] {
    if let Some(mut last) = document.get_node().get_last_child() {
      rearrange_ams_align(document, &mut last)?;
    }
  });
  DefPrimitive!("\\end@amsalign", {
    egroup()?;
  });

  // The bodies of `{align}`, `{flalign}`, starred or not, are internal macros the public names call, and so does
  // `\start@align` (amsmath.sty:1724 is the engine and never calls an environment back by name): linenoaa.sty:57,85
  // (aa.cls:2077) renews `{alignat}`/`{flalign}` as `\linenomathNonumbers\start@align…`, looping through the public
  // names (2607.00952 2610.38589). Guard `perfect_kernel_batchregfixo::start_align_does_not_reenter_by_name`.
  // The document's own `\align`, `\aligned` are its own (OXIDIZED_DESIGN_DIVERGENCES #1589), so none calls a public name.
  def_macro_environment("align", "", "\\lx@ams@align", "\\lx@ams@endalign", true)?;
  DefMacro!(
    "\\lx@ams@align",
    "\\ifmmode\\let\\lx@ams@endalign\\lx@ams@endaligned\\lx@ams@aligned\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=1,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\lx@ams@endalign",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );
  def_macro_environment(
    "align*",
    "",
    "\\lx@ams@align@star",
    "\\lx@ams@endalign",
    true,
  )?;
  DefMacro!(
    "\\lx@ams@align@star",
    "\\ifmmode\\let\\lx@ams@endalign\\lx@ams@endaligned\\lx@ams@aligned\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=0,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );

  // flalign — same as align for now (Perl treats it identically)
  DefMacro!("\\flalign", "\\lx@ams@flalign");
  DefMacro!(
    "\\lx@ams@flalign",
    "\\ifmmode\\let\\endflalign\\lx@ams@endaligned\\lx@ams@aligned\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=1,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\endflalign",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );
  DefMacro!("\\csname flalign*\\endcsname", "\\lx@ams@flalign@star");
  DefMacro!(
    "\\lx@ams@flalign@star",
    "\\ifmmode\\expandafter\\let\\csname endflalign*\\endcsname\\lx@ams@endaligned\\lx@ams@aligned\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=0,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\csname endflalign*\\endcsname",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );

  // alignat — same as align (ignores number-of-pairs arg).
  // PARAMETERLESS wrapper -> arg-reading helper. etoolbox's \preto/\cspreto
  // (used by lineno/eccv: `\cspreto{alignat}{\linenomathAMS}`) does
  // `\unexpanded\expandafter{\alignat}`, which forces ONE expansion of \alignat.
  // If \alignat takes #1, that expansion mis-grabs the group's closing `}`,
  // collapsing the \unexpanded braces and letting the body's \ifmmode..\else..\fi
  // leak as bare \else/\fi. Real amsmath's \alignat is parameterless
  // (\start@align reads the count later), which is why eccv works there. We
  // mirror that structure: parameterless \alignat -> \lx@alignat@col, with the
  // count read by the helper. Surpasses a shared Perl bug (Perl defines
  // `\alignat{}` arg-taking too) — see docs/parity/KNOWN_PERL_ERRORS.md.
  DefMacro!("\\alignat", "\\lx@alignat@col");
  DefMacro!(
    "\\lx@alignat@col{}",
    "\\ifmmode\\let\\endalignat\\lx@ams@endaligned\\lx@ams@alignedat{#1}\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=1,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\endalignat",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );
  DefMacro!("\\csname alignat*\\endcsname", "\\lx@alignatStar@col");
  DefMacro!(
    "\\lx@alignatStar@col{}",
    "\\ifmmode\\expandafter\\let\\csname endalignat*\\endcsname\\lx@ams@endaligned\\lx@ams@alignedat{#1}\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=0,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\csname endalignat*\\endcsname",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );

  // xalignat — like alignat but full-width (Perl L530-545)
  // xalignat — parameterless wrapper -> arg-reading helper (see \alignat note)
  DefMacro!("\\xalignat", "\\lx@xalignat@col");
  DefMacro!(
    "\\lx@xalignat@col{}",
    "\\ifmmode\\let\\endalignat\\lx@ams@endaligned\\lx@ams@alignedat{#1}\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=1,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\endxalignat",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );
  DefMacro!("\\csname xalignat*\\endcsname", "\\lx@xalignatStar@col");
  DefMacro!(
    "\\lx@xalignatStar@col{}",
    "\\ifmmode\\expandafter\\let\\csname endalignat*\\endcsname\\lx@ams@endaligned\\lx@ams@alignedat{#1}\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=0,postset=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\csname endxalignat*\\endcsname",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );

  // xxalignat — like xalignat (Perl L547-551).
  // Parameterless wrapper -> arg-reading helper (see \alignat note).
  DefMacro!("\\xxalignat", "\\lx@xxalignat@col");
  DefMacro!(
    "\\lx@xxalignat@col{}",
    "\\ifmmode\\let\\endalignat\\lx@ams@endaligned\\lx@ams@alignedat{#1}\\else\
     \\lx@hidden@bgroup\\@ams@align@bindings\\@@amsalign\
     \\@equationgroup@numbering{numbered=1,post=1,grouped=1,aligned=1}\
     \\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\endxxalignat",
    "\\lx@hidden@cr{}\\lx@end@alignment\\end@amsalign\\lx@hidden@egroup"
  );

  //======================================================================
  // Section 3.3 Split equations without alignment (multline)
  // Perl: amsmath.sty.ltxml lines 240-310

  // Perl L283-284: multirow keyval type declarations
  // Perl's `getPairs` returns ALL pairs regardless of DefKeyVal coverage,
  // so `\@ams@multirow@bindings{name=multline}` works even though Perl
  // doesn't declare `name`/`vattach` as keyvals. Rust filters via
  // declared keys, so we must add the missing declarations here.
  DefKeyVal!("multirow", "width", "Dimension");
  DefKeyVal!("multirow", "rowsep", "Dimension");
  DefKeyVal!("multirow", "name", "");
  DefKeyVal!("multirow", "vattach", "");

  // Perl: \@ams@multirow@bindings — sets up single-column alignment template for multline
  // Perl takes RequiredKeyVals:multirow + OptionalKeyVals (for before_row/after_row).
  DefPrimitive!("\\@ams@multirow@bindings RequiredKeyValsWhole:multirow OptionalKeyValsWhole", sub[(kv, opt_kv)] {
    use latexml_core::alignment::cell::Cell;
    use latexml_core::alignment::template::TemplateConfig;
    let mut attrs: HashMap<String, String> = HashMap::default();
    if let Some(name_arg) = kv.get_value("name") {
      let name = name_arg.to_attribute();
      if matches!(name.as_str(), "multline" | "multlined") {
        attrs.insert(String::from("_ord_cells"), String::from("all"));
      }
      attrs.insert(String::from("name"), name);
    }
    // Pass through rowsep if present (from \spreadlines setting \jot)
    if let Some(rowsep_arg) = kv.get_value("rowsep") {
      let rowsep = rowsep_arg.to_attribute();
      if !rowsep.is_empty() && rowsep != "0pt" && rowsep != "0.0pt" {
        attrs.insert(String::from("rowsep"), rowsep);
      }
    }
    // Pass through vattach if present (top/bottom/center attachment)
    if let Some(vattach_arg) = kv.get_value("vattach")
      && !vattach_arg.is_empty() {
        let va = vattach_arg.to_attribute();
        // Perl: translateAttachment converts t→top, b→bottom, c→middle
        let translated = match va.as_str() {
          "t" => "top",
          "b" => "bottom",
          "c" | "" | "None" => "middle", // c/empty/None → default middle
          other => other,
        };
        attrs.insert(String::from("vattach"), translated.to_string());
      }
    // Pass through width if present and non-zero
    // Perl: if ($attr{width} && $attr{width}->valueOf == 0) { delete $attr{width}; }
    if let Some(width_arg) = kv.get_value("width")
      && !width_arg.is_empty() {
        let w = width_arg.to_attribute();
        if !w.is_empty() && w != "0pt" && w != "0.0pt" {
          attrs.insert(String::from("width"), w);
        }
      }
    // Process OptionalKeyVals: before_row, after_row
    // Perl: wraps in \text{...} for before/after each row
    let opt_keyvals: Option<KeyVals> = opt_kv;
    let mut before_row_toks: Vec<Token> = Vec::new();
    let mut after_row_toks: Vec<Token> = Vec::new();
    if let Some(okv) = opt_keyvals {
      if let Some(br) = okv.get_value("before_row")
        && !br.is_empty() {
          before_row_toks.push(T_CS!("\\lx@text"));
          before_row_toks.push(T_BEGIN!());
          before_row_toks.extend_from_slice(&br.unlist_cow());
          before_row_toks.push(T_END!());
        }
      if let Some(ar) = okv.get_value("after_row")
        && !ar.is_empty() {
          after_row_toks.push(T_CS!("\\lx@text"));
          after_row_toks.push(T_BEGIN!());
          after_row_toks.extend_from_slice(&ar.unlist_cow());
          after_row_toks.push(T_END!());
        }
    }
    // Single-column template: \hfil \displaystyle [before_row] before, [after_row] after
    let mut before_tokens = vec![T_CS!("\\hfil"), T_CS!("\\displaystyle")];
    before_tokens.extend(before_row_toks);
    let col1 = Cell {
      before: Some(Tokens::new(before_tokens)),
      after: if after_row_toks.is_empty() { None } else { Some(Tokens::new(after_row_toks)) },
      empty: true,
      ..Cell::default()
    };
    let template = Template::new(TemplateConfig {
      repeated: vec![col1],
      ..TemplateConfig::default()
    });
    ams_alignment_bindings(template, attrs);
  });

  DefConstructor!("\\@@multline DigestedBody",
  "<ltx:equation xml:id='#id'>#tags\
   <ltx:Math mode='display'><ltx:XMath>#1</ltx:XMath></ltx:Math>\
   </ltx:equation>",
  mode => "display_math",
  // Numbered as `{equation}` is (latex_constructs sect07.rs): the number stepped at the start, a `\tag` in the body
  // its tag in place of the number, a `\notag`/`\nonumber` none (amsmath.sty `\multline@`, `\tag@in@align`,
  // `\make@df@tag`: a tagged multline never steps the counter). Perl steps the counter in its properties
  // (amsmath.sty.ltxml:247 `RefStepCounter('equation')`) and ignores both (hep-th0210191: "(1) (2) (3)" for "(29)",
  // "(30)" and none). Guards `perfect_kernel_batch77v::{multline_notag_then_tag, multline_tag_replaces_the_number}`.
  before_digest => {
    bgroup();
    use crate::engine::latex_constructs::{before_equation, prepare_equation_counter};
    prepare_equation_counter(stored_map!("numbered" => true, "preset" => true));
    before_equation()?;
  },
  after_digest => sub[whatsit] {
    engine::latex_constructs::after_equation(Some(whatsit))?;
    // Perl #2835: multline rows center by default (left under fleqn); the
    // first row is left-aligned and the last row right-aligned.
    let default_align =
      if if_condition(&T_CS!("\\if@fleqn")).ok().flatten().unwrap_or(false) {
        "left"
      } else {
        "center"
      };
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from(default_align));
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_0", Stored::from("left"));
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_LAST", Stored::from("right"));
    // #2835: snapshot the \shove* row overrides accumulated during THIS body's
    // digestion onto the whatsit — afterConstruct is deferred past sibling
    // multlines, so the shared global map cannot be read there.
    use engine::latex_constructs::{
      DISPLAY_EMPTIES_DF_LABEL, MULTIPLE_LABELS_SILENT, display_empties_df_label,
      multiple_labels_silent,
    };
    whatsit.set_property(MULTIPLE_LABELS_SILENT, Stored::Bool(multiple_labels_silent()));
    whatsit.set_property(DISPLAY_EMPTIES_DF_LABEL, Stored::Bool(display_empties_df_label()));
    let shoves = take_ams_shove_rows();
    if !shoves.is_empty() {
      whatsit
        .set_property("MULTIROW_SHOVE_ROWS", Stored::HashString(shoves.into_iter().collect()));
    }
    // Perl: setBody(getArg(1)->unlist, undef) — sets body for tex= generation
    if let Some(arg) = whatsit.get_arg(1) {
      let mut body = arg.unlist();
      body.push(Digested::default()); // sentinel for trailer (popped by set_body)
      whatsit.set_body(body);
    }
  },
  reversion => "\\begin{multline}#1\\end{multline}",
  after_construct => sub[document, whatsit] {
    let silent = whatsit.get_property_bool(engine::latex_constructs::MULTIPLE_LABELS_SILENT);
    let empties = whatsit.get_property_bool(engine::latex_constructs::DISPLAY_EMPTIES_DF_LABEL);
    let tagged = whatsit.get_property("tags").is_some();
    engine::latex_constructs::multline_takes_carried_label(document, tagged, silent, empties)?;
    // Perl: lastChild->lastChild->lastChild->lastChild
    // equation > Math > XMath > XMArray
    let node = document.get_node();
    if let Some(array) = node.get_last_child()
      .and_then(|n| n.get_last_child())
      .and_then(|n| n.get_last_child())
      .and_then(|n| n.get_last_child())
    {
      let align_rule = get_multirow_alignment_rule(whatsit);
      rearrange_ams_multirow(document, array, &align_rule)?;
    }
  });
  DefConstructor!("\\@@multlinestar DigestedBody",
  "<ltx:equation xml:id='#id'>#tags\
   <ltx:Math mode='display'><ltx:XMath>#body</ltx:XMath></ltx:Math>\
   </ltx:equation>",
  mode => "display_math",
  // Unnumbered as `{equation*}` is (latex_constructs sect07.rs): a `\tag` in the body is its tag (amsmath.sty
  // `\tag@in@align`, `\make@df@tag`), which the `<ltx:equation>` without `#tags` dropped (pdflatex "(Z)"). Guard
  // `perfect_kernel_batch77v::multline_star_tag_is_kept`.
  before_digest => {
    bgroup();
    use crate::engine::latex_constructs::{before_equation, prepare_equation_counter};
    prepare_equation_counter(stored_map!("preset" => true));
    before_equation()?;
  },
  after_digest => sub[whatsit] {
    engine::latex_constructs::after_equation(Some(whatsit))?;
    // Perl #2835: multline rows center by default (left under fleqn); the
    // first row is left-aligned and the last row right-aligned.
    let default_align =
      if if_condition(&T_CS!("\\if@fleqn")).ok().flatten().unwrap_or(false) {
        "left"
      } else {
        "center"
      };
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from(default_align));
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_0", Stored::from("left"));
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_LAST", Stored::from("right"));
    // #2835: snapshot the \shove* row overrides accumulated during THIS body's
    // digestion onto the whatsit — afterConstruct is deferred past sibling
    // multlines, so the shared global map cannot be read there.
    use engine::latex_constructs::{
      DISPLAY_EMPTIES_DF_LABEL, MULTIPLE_LABELS_SILENT, display_empties_df_label,
      multiple_labels_silent,
    };
    whatsit.set_property(MULTIPLE_LABELS_SILENT, Stored::Bool(multiple_labels_silent()));
    whatsit.set_property(DISPLAY_EMPTIES_DF_LABEL, Stored::Bool(display_empties_df_label()));
    let shoves = take_ams_shove_rows();
    if !shoves.is_empty() {
      whatsit
        .set_property("MULTIROW_SHOVE_ROWS", Stored::HashString(shoves.into_iter().collect()));
    }
    if let Some(arg) = whatsit.get_arg(1) {
      let mut body = arg.unlist();
      body.push(Digested::default());
      whatsit.set_body(body);
    }
  },
  reversion => "\\begin{multline*}#1\\end{multline*}",
  after_construct => sub[document, whatsit] {
    let silent = whatsit.get_property_bool(engine::latex_constructs::MULTIPLE_LABELS_SILENT);
    let empties = whatsit.get_property_bool(engine::latex_constructs::DISPLAY_EMPTIES_DF_LABEL);
    let tagged = whatsit.get_property("tags").is_some();
    engine::latex_constructs::multline_takes_carried_label(document, tagged, silent, empties)?;
    let node = document.get_node();
    if let Some(array) = node.get_last_child()
      .and_then(|n| n.get_last_child())
      .and_then(|n| n.get_last_child())
      .and_then(|n| n.get_last_child())
    {
      let align_rule = get_multirow_alignment_rule(whatsit);
      rearrange_ams_multirow(document, array, &align_rule)?;
    }
  });
  DefPrimitive!("\\@end@multline", {
    egroup()?;
  });

  DefMacro!(
    "\\multline",
    "\\ifmmode\\lx@hidden@bgroup\\@ams@multirow@bindings{name=multline}\\@@AmS@multline\\lx@begin@alignment\
     \\else\\lx@hidden@bgroup\\@ams@multirow@bindings{name=multline}\\@@multline\\lx@begin@alignment\\expandafter\\lx@ams@collect@body\\fi"
  );
  DefMacro!(
    "\\endmultline",
    "\\lx@hidden@cr{}\\lx@end@alignment\\@end@multline\\lx@hidden@egroup"
  );
  DefMacro!(
    "\\csname multline*\\endcsname",
    "\\lx@hidden@bgroup\\@ams@multirow@bindings{name=multline}\\@@multlinestar\\lx@begin@alignment\\lx@ams@collect@body"
  );
  DefMacro!(
    "\\csname endmultline*\\endcsname",
    "\\lx@hidden@cr{}\\lx@end@alignment\\@end@multline\\lx@hidden@egroup"
  );
  // amsmath.sty:2535 `\start@multline#1` starts `{multline}` (`\st@rredfalse`) or `{multline*}` (`\st@rredtrue`) and
  // :2623/:2630 `\lendmultline@`/`\rendmultline@` end it, which a package's own environment calls (aa.cls v9's
  // linenoaa.sty:45-50; 2606.12741 2605.25644 2606.23815 2606.30286): the binding's, kept before any redefinition.
  Let!("\\lx@ams@multline", "\\multline");
  Let!("\\lx@ams@multline@star", "\\multline*");
  Let!("\\rendmultline@", "\\endmultline");
  Let!("\\lendmultline@", "\\endmultline");
  DefMacro!("\\start@multline{}", sub[(starred)] {
    let mut out = starred.unlist();
    let star = out.first().is_some_and(|t| *t == T_CS!("\\st@rredtrue"));
    out.push(T_CS!(if star { "\\lx@ams@multline@star" } else { "\\lx@ams@multline" }));
    Ok(Tokens::new(out))
  });
  // amsmath.sty:1540 `\start@gather#1` starts `{gather}`/`{gather*}`, whose end (:1552-1557 `\math@cr \black@\totwidth@
  // \egroup \dollardollar@end`; `$$` in older amsmath and in linenoaa.sty:51-55's copy) closes the `$$\halign`
  // `\gather@` opened; a package's environment copies that end (aa.cls's linenoaa.sty; 2407.04074 2503.08108 2503.20535
  // 2604.03365 2608.16665). The binding builds no `\halign`, so the package's end runs with `\math@cr` (only there)
  // reading that idiom as the binding's `\endgather`, as `\lendmultline@` does for multline (OD #1124, guards
  // `perfect_kernel_batchregfixr::start_gather_ends_a_package_gather`, `perfect_kernel_batchregfixr2::*`).
  Let!("\\lx@ams@gather", "\\gather");
  Let!("\\lx@ams@gather@star", "\\gather*");
  Let!("\\lx@ams@endgather", "\\endgather");
  DefMacro!(
    "\\lx@ams@gather@end",
    "\\let\\math@cr\\lx@ams@gather@close\\lx@ams@gather@pkgend"
  );
  DefMacro!("\\start@gather{}", sub[(starred)] {
    let mut out = starred.unlist();
    let star = out.first().is_some_and(|t| *t == T_CS!("\\st@rredtrue"));
    out.extend(TokenizeInternal!(
      r"\expandafter\let\expandafter\lx@ams@gather@pkgend\csname end\@currenvir\endcsname
        \expandafter\let\csname end\@currenvir\endcsname\lx@ams@gather@end"
    ).unlist());
    out.push(T_CS!(if star { "\\lx@ams@gather@star" } else { "\\lx@ams@gather" }));
    Ok(Tokens::new(out))
  });
  // `\math@cr` … `\egroup` then `$$` or `\dollardollar@end`; anything but `\black@<dimen>` before the `\egroup` is
  // `\halign` material the binding has no place for, so it is dropped with a Warning (none within a few tokens: all
  // of it is put back).
  DefMacro!("\\lx@ams@gather@close", sub[_args] {
    let mut dropped = Vec::new();
    let mut closed = false;
    while dropped.len() < 8 {
      match read_token()? {
        Some(t) if t == T_CS!("\\egroup") => { closed = true; break; },
        Some(t) => dropped.push(t),
        None => break,
      }
    }
    if !closed {
      unread(Tokens::new(std::mem::take(&mut dropped)));
      Warn!("unexpected", "\\math@cr", "The end of a {gather} has no \\egroup closing its alignment");
      return Ok(Tokens::from(T_CS!("\\lx@ams@endgather")));
    }
    while peek_token()?.is_some_and(|t| t.get_catcode() == Catcode::SPACE) {
      read_token()?;
    }
    if peek_token()?.is_some_and(|t| t == T_CS!("\\dollardollar@end")) {
      read_token()?;
    } else if peek_token()?.is_some_and(|t| t.get_catcode() == Catcode::MATH) {
      let first = read_token()?;
      if peek_token()?.is_some_and(|t| t.get_catcode() == Catcode::MATH) {
        read_token()?;
      } else if let Some(first) = first {
        unread(Tokens::new(vec![first]));
      }
    }
    let idiom = dropped.len() == 2 && dropped[0] == T_CS!("\\black@");
    if !dropped.is_empty() && !idiom {
      Warn!("unexpected", "\\math@cr", &s!(
        "The end of a {{gather}} drops the alignment material {}",
        Tokens::new(dropped).untex()
      ));
    }
    Ok(Tokens::from(T_CS!("\\lx@ams@endgather")))
  });
  // AmSTeX version (inside math)
  DefConstructor!("\\@@AmS@multline DigestedBody",
  "#body",
  mode => "display_math",
  before_digest => { bgroup(); },
  after_digest => sub[whatsit] {
    // Perl #2835: multline rows center by default (left under fleqn); the
    // first row is left-aligned and the last row right-aligned.
    let default_align =
      if if_condition(&T_CS!("\\if@fleqn")).ok().flatten().unwrap_or(false) {
        "left"
      } else {
        "center"
      };
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from(default_align));
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_0", Stored::from("left"));
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_LAST", Stored::from("right"));
    // #2835: snapshot the \shove* row overrides accumulated during THIS body's
    // digestion onto the whatsit — afterConstruct is deferred past sibling
    // multlines, so the shared global map cannot be read there.
    let shoves = take_ams_shove_rows();
    if !shoves.is_empty() {
      whatsit
        .set_property("MULTIROW_SHOVE_ROWS", Stored::HashString(shoves.into_iter().collect()));
    }
    if let Some(arg) = whatsit.get_arg(1) {
      let mut body = arg.unlist();
      body.push(Digested::default());
      whatsit.set_body(body);
    }
  },
  reversion => "\\multline#1\\endmultline",
  after_construct => sub[document, whatsit] {
    // Perl: lastChild (directly XMArray since template is #body)
    if let Some(last) = document.get_node().get_last_child() {
      let align_rule = get_multirow_alignment_rule(whatsit);
      rearrange_ams_multirow(document, last, &align_rule)?;
    }
  });

  //======================================================================
  // Section 3.4 Split equations with alignment (split)
  // Perl: amsmath.sty.ltxml lines 333-378

  DefPrimitive!("\\@ams@aligned@bindings", {
    ams_aligned_bindings()?;
  });

  // Perl: \if@in@ams@align\lx@ams@marksplitinalign\fi prefix for split-in-align
  DefMacro!(
    "\\split",
    "\\if@in@ams@align\\lx@ams@marksplitinalign\\fi\
     \\lx@hidden@bgroup\\@ams@aligned@bindings\\lx@ams@let@intertext\\@@split\\lx@begin@alignment\\lx@ams@collect@body"
  );
  // amsmath.sty:2417 `\insplit@`, the `{split}` that gather (:1565) and the align family (:1749) `\let` to `\split`
  // whatever a document made of `\split` (2605.03921, 2207.02118); `equation` keeps the document's. Perl shares one
  // `\split` (KNOWN_PERL_ERRORS #1412). Guard `perfect_kernel_batchamssplitrelet::align_and_gather_split_is_amsmath_s`.
  // Theirs is a private copy: a file that writes `\insplit@` again (JFM's lineno-FLM.sty:94-104, 2410.05463,
  // 2306.08405, 2604.14469, 2407.14025) would begin a raw `{split}` that our `\endsplit` ends.
  Let!("\\insplit@", "\\split");
  Let!("\\lx@ams@insplit", "\\split");
  // Perl: \if@in@ams@align — checks if current environment starts with "align"
  // Perl: grep { /^align/ } $STATE->lookupStackedValues('current_environment')
  DefConditional!("\\if@in@ams@align", {
    with_stacked_values_sym(pin!("current_environment"), |vals| {
      vals.iter().any(|v| v.starts_with_text("align"))
    })
  });
  // Perl amsmath.sty.ltxml L338: DefConstructor('\lx@ams@marksplitinalign',
  // sub { ... setAttribute(colspan=>2, align=>'center') on $capture ... },
  // afterDigest => sub { LookupValue('Alignment')->nextColumn }, sizer=>0,
  // reversion=>'') — a constructor whose emit is empty but whose main-sub
  // body mutates the PREVIOUSLY-EMITTED _Capture_ ancestor. Rust uses
  // DefPrimitive here because the Rust port doesn't store an XML-tree
  // reference inside the whatsit's digest-time context; the equivalent
  // cell-attribute mutation lives on the Rust Alignment.current_column()
  // state and must execute at digest (stomach) time, before the capture
  // cell is emitted as XML. Intentional DefConstructor → DefPrimitive
  // kind divergence (WISDOM #44) — observable XML identical, but the
  // state-mutation path differs.
  DefPrimitive!("\\lx@ams@marksplitinalign", {
    use latexml_core::alignment::template::Align;
    if let Some(alignment_stored) = lookup_alignment()
      && let Some(alignment_cell) = alignment_stored.alignment_cell()
    {
      let mut al = alignment_cell.borrow_mut();
      if let Some(cell) = al.current_column() {
        cell.colspan = Some(2);
        cell.align = Some(Align::Center);
      }
      al.next_column()?;
    }
  });
  DefMacro!(
    "\\endsplit",
    "\\lx@hidden@cr{}\\lx@end@alignment\\@end@split\\lx@hidden@egroup"
  );
  DefPrimitive!("\\@end@split", {
    egroup()?;
  });
  DefConstructor!("\\@@split DigestedBody",
  "#1",
  before_digest => { bgroup(); },
  reversion => "\\begin{split}#1\\end{split}",
  after_construct => sub[document, _whatsit] {
    if let Some(last) = document.get_node().get_last_child() {
      rearrange_ams_split(document, last)?;
    }
  });
  // Perl amsmath.sty.ltxml L359-362: `\@@@split` — same body as `\@@split`
  // but WITHOUT the `beforeDigest => bgroup` opener. Used when the caller
  // already manages its own group scope (so the inner split constructor
  // doesn't double-wrap). Orphan in the ltxml source (no internal caller
  // in amsmath or known peer packages), but kept for parity so a tpl
  // writer or external expansion targeting `\@@@split` resolves.
  DefConstructor!("\\@@@split DigestedBody",
  "#1",
  reversion => "\\begin{split}#1\\end{split}",
  after_construct => sub[document, _whatsit] {
    if let Some(last) = document.get_node().get_last_child() {
      rearrange_ams_split(document, last)?;
    }
  });

  //======================================================================
  // Section 3.7 Alignment building blocks (gathered, aligned, alignedat)
  // Perl: amsmath.sty.ltxml lines 570-676

  // amsmath.sty:1441-1456 `\ams@start@box{#1}`: the optional of `gathered`, `aligned` and
  // `alignedat` is a position only when its head-expanded text is `t`, `b`, `c` or empty
  // (`\ams@pos@<…>`); any other bracket group at the formula start is returned to the first cell
  // (`\ams@return@opt@arg`, :1490, :1536) with amsmath's warning. Perl's bindings (amsmath.sty.ltxml
  // 573, 622, 625) read it and dropped it — `[\gamma_i,\beta_i] &= …` lost its left side (witnesses
  // 2605.04504, 2605.10596, 2605.11552, 2605.12210, 2605.18213, 2605.22557; KPE #344). `\lx@ams@pos`
  // holds the position for `gathered`'s `vattach`. The empty is the kernel's `\lx@empty` (latex_base.rs:22 lets
  // LaTeX's `\@empty` be it): the binding also serves the AMS-TeX format without LaTeX (AmSTeX pool, amstex.rs
  // `RequirePackage!("amsmath")`), where `\@empty` is undefined and `\let\ams@return@opt@arg\@empty` left every AMS-TeX
  // `$$\gather … \endgather$$` (`\gathered`) an undefined `\ams@return@opt@arg` (an `\input amsppt.sty` document:
  // math0005042, math0006111, math0009215). Guard `perfect_kernel_batch68r::amstex_gather_without_latex`.
  RawTeX!(
    r"\def\ams@pos@t{\vtop}\def\ams@pos@b{\vbox}\def\ams@pos@c{\vcenter}\let\ams@pos@\ams@pos@c
\def\lx@ams@start@box#1{%
  \edef\reserved@a{\csname ams@pos@\expandafter\detokenize
    \expandafter{\romannumeral-`\0#1}\endcsname}%
  \expandafter\ifx\reserved@a\relax
     \PackageWarning{amsmath}{%
       Bracket group \detokenize{[#1]} at formula start!\MessageBreak
       It could be a misspelled positional argument.\MessageBreak
       If it belongs to the formula add a \relax in\MessageBreak
        front to hide it}%
     \def\ams@return@opt@arg{[#1]}\let\lx@ams@pos\lx@empty
  \else
     \let\ams@return@opt@arg\lx@empty
     \edef\lx@ams@pos{\expandafter\detokenize\expandafter{\romannumeral-`\0#1}}%
  \fi}
\def\lx@ams@gathered#1{\lx@hidden@bgroup\@ams@multirow@bindings{name=gathered,vattach=#1}%
  \@@gathered\lx@begin@alignment\ams@return@opt@arg}"
  );
  // Perl: \lx@hidden@bgroup\@ams@multirow@bindings{name=gathered,vattach=#1}\@@gathered\lx@begin@
  // alignment
  DefParameterType!(MHOptional, sub[_inner, _extra] { read_mh_optional()? },
  optional => true,
  reversion => sub[arg, _inner, _extra] {
    let mut t: Vec<Token> = vec![T_OTHER!("[")];
    t.extend(arg);
    t.push(T_OTHER!("]"));
    Ok(Tokens::new(t))
  });
  DefMacro!(
    "\\gathered MHOptional",
    "\\lx@ams@start@box{#1}\\expandafter\\lx@ams@gathered\\expandafter{\\lx@ams@pos}"
  );
  DefMacro!(
    "\\endgathered",
    "\\lx@hidden@cr{}\\lx@end@alignment\\@end@gathered\\lx@hidden@egroup"
  );
  DefPrimitive!("\\@end@gathered", {
    egroup()?;
  });
  DefConstructor!("\\@@gathered DigestedBody",
  "#1",
  before_digest => { bgroup(); },
  after_digest => sub[whatsit] {
    // Perl: { 'default' => 'center' } — all rows centered
    whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from("center"));
  },
  reversion => "\\begin{gathered}#1\\end{gathered}",
  after_construct => sub[document, whatsit] {
    if let Some(last) = document.get_node().get_last_child() {
      let align_rule = get_multirow_alignment_rule(whatsit);
      rearrange_ams_multirow(document, last, &align_rule)?;
    }
  });

  // Perl amsmath.sty.ltxml L622 is `DefMacro('\aligned alignsafeOptional',
  //   '\lx@hidden@bgroup\@ams@aligned@bindings\@@amsaligned\lx@begin@alignment',
  //   locked=>1)` — a plain DefMacro whose `alignsafeOptional` prototype
  // reads an optional [t]/[b] arg WITHOUT triggering the outer alignment
  // machinery's `&`-interception. Rust doesn't yet have an
  // `alignsafeOptional` parameter type, so the port uses a DefPrimitive
  // whose body manually brackets the optional-read with
  // `local_align_group_count(1000000)` / `expire_align_group_count` —
  // the Rust-native equivalent of Perl's `local $LaTeXML::ALIGN_STATE
  // = 1000000` that disables `&`-interception during the read. The
  // primitive then `gullet::unread`s the same expansion Perl's DefMacro
  // emits. Intentional DefMacro → DefPrimitive kind divergence
  // (WISDOM #44) forced by the missing Rust parameter type.
  def_macro_environment(
    "aligned",
    "",
    "\\lx@ams@aligned",
    "\\lx@ams@endaligned",
    true,
  )?;
  DefPrimitive!("\\lx@ams@aligned", {
    // Perl: local $LaTeXML::ALIGN_STATE = 1000000; — disable alignment check
    local_align_group_count(1000000);
    let opt = read_mh_optional()?; // [t]/[b]/[c], or a bracket group the formula starts with
    // amsmath.sty:1503-1508 `\alignsafe@testopt` ends its peek with `\let\@let@token\relax`
    let_optional_peek(&T_CS!("\\relax"));
    expire_align_group_count();
    unread(ams_start_box(opt, vec![
      T_CS!("\\lx@hidden@bgroup"),
      T_CS!("\\@ams@aligned@bindings"),
      T_CS!("\\@@amsaligned"),
      T_CS!("\\lx@begin@alignment"),
    ]));
  });
  DefMacro!(
    "\\lx@ams@endaligned",
    "\\lx@hidden@cr{}\\lx@end@alignment\\@end@amsaligned\\lx@hidden@egroup"
  );
  // Perl amsmath.sty.ltxml L625 is `DefMacro('\alignedat{} alignsafeOptional', …, locked=>1)`,
  // ported as a DefPrimitive for the same missing `alignsafeOptional` type as `\aligned` above
  // (WISDOM #44). The read order is amsmath.sty:1518-1524's, not Perl's: `\alignedat` reads its
  // position `[#1]` BEFORE the column count (`\alignedat@a[#1][c]`, `\start@aligned{#1}{#2}`);
  // Perl's `{}` first took the `[` as the count (`[t]{2}` → the text "t]{2}").
  def_macro_environment(
    "alignedat",
    "",
    "\\lx@ams@alignedat",
    "\\lx@ams@endaligned",
    true,
  )?;
  DefPrimitive!("\\lx@ams@alignedat", {
    local_align_group_count(1000000);
    let opt = read_optional(None)?;
    let_optional_peek(&T_CS!("\\relax"));
    expire_align_group_count();
    let _nargs = read_arg(ExpansionLevel::Off)?; // consume mandatory {n}
    unread(ams_start_box(opt, vec![
      T_CS!("\\lx@hidden@bgroup"),
      T_CS!("\\@ams@aligned@bindings"),
      T_CS!("\\@@amsaligned"),
      T_CS!("\\lx@begin@alignment"),
    ]));
  });
  // amsmath.sty:1443-1447: `[t]` is `\vtop`, `[b]` `\vbox`
  DefPrimitive!("\\lx@ams@rows@attach{}", sub[(position)] {
    let vattach = match position.to_string().as_str() {
      "t" => "top",
      "b" => "bottom",
      _ => "",
    };
    if let Some(alignment) = lookup_alignment()
      && let Some(alignment) = alignment.alignment_cell()
    {
      alignment.borrow_mut().row_glue.vattach = vattach;
    }
  });
  DefPrimitive!("\\@end@amsaligned", {
    egroup()?;
  });
  DefConstructor!("\\@@amsaligned DigestedBody",
    "#1",
    before_digest => { bgroup(); },
    reversion => "\\begin{aligned} #1\\end{aligned}");

  //======================================================================
  // amsmath.sty:1127 `\newcounter{parentequation}`: cleveref reads `\c@parentequation` for an equation label
  // (cleveref.sty:700-707), which errored "not a register".
  NewCounter!("parentequation");
  // subequations environment — Perl amsmath.sty.ltxml L757-758 locks
  // both macros so raw TeX or sibling packages can't clobber the
  // subnumbering begin/end markers that the alignment machinery
  // relies on for nested-equation numbering.
  def_macro_environment(
    "subequations",
    "",
    "\\lx@equationgroup@subnumbering@begin",
    "\\lx@equationgroup@subnumbering@end",
    true,
  )?;

  def_macro_noop("\\DOTSB")?;
  def_macro_noop("\\DOTSI")?;
  def_macro_noop("\\DOTSX")?;

  // \calc@shift@gather — amsmath.sty L1632 layout calculation for
  // gather environment's tag positioning (dimen manipulation:
  // mintagsep, tagwidth, eqnshift). Purely about visual layout in
  // PDF output; HTML/XML rendering doesn't use these dimensions.
  // Real def isn't loaded under our amsmath hand-port path; raw-
  // loaded sibling packages that call it (or amsmath via gather
  // with custom tags) hit undefined. Stub to no-op per WISDOM #50
  // (vendor layout errors are moot in XML→HTML output). Witness
  // cluster: arXiv:2506.12791/.14355/.14372 (gather + tag layout,
  // Rust 1 → 0, vs Perl=1 — beats shared baseline).
  def_macro_noop("\\calc@shift@gather")?;

  //======================================================================
  // Section 3.11.1 \numberwithin
  // Perl: amsmath.sty.ltxml line 741
  DefPrimitive!("\\numberwithin[]{}{}", sub[(format, counter, within)] {
    let format_str = if format.as_ref().is_none_or(|f| f.is_empty()) {
      s!("\\arabic")
    } else {
      format.unwrap().to_string()
    };
    // Perl amsmath.sty.ltxml L744:
    //   $counter = ToString(Expand($counter));
    //   $within  = ToString(Expand($within));
    // Both args are EXPANDED before NewCounter. Witnesses: arXiv:2508.12971
    // — paper passes `\numberwithin{lemma}{\DefaultNumberTheoremWithin}`
    // where `\DefaultNumberTheoremWithin` is defined to expand to `section`.
    // Without expansion, `within_str = "\DefaultNumberTheoremWithin"` is fed
    // into `\csname the\DefaultNumberTheoremWithin@ID\endcsname`, which —
    // with `@` LETTER catcode at internal-tokenization time — becomes ONE
    // CS `\DefaultNumberTheoremWithin@ID` (undefined) rather than the
    // expected `\thesection@ID` (43-error cascade).
    let counter_str = Expand!(counter.unwrap().clone()).to_string();
    let within_str = Expand!(within.unwrap().clone()).to_string();
    new_counter(&counter_str, &within_str, None)?;
    let the_body = s!("\\csname the{within_str}\\endcsname.{format_str}{{{counter_str}}}");
    let expansion_tokens = mouth::tokenize(TeXString::assembled(the_body));
    def_macro(
      T_CS!(s!("\\the{counter_str}")),
      None,
      expansion_tokens,
      Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }),
    )?;
  });

  // Section 3.11.2 Cross references to equation numbers.
  // Perl amsmath.sty.ltxml has `mode=>'restricted_horizontal',
  // enterHorizontal=>1`. enter_horizontal triggers an implicit
  // horizontal-mode entry when invoked from vertical mode (e.g. when
  // \eqref is the first token in a paragraph), opening <ltx:p>
  // before the parenthesized ref instead of emitting bare text in
  // vertical mode.
  // A label only another document holds prints the text xr imported for it, as `\ref` does.
  DefConstructor!("\\eqref Semiverbatim",
    "(?#reftext(<ltx:ref class='#refclass' labelref='#label' ?#refhref(href='#refhref')() _force_font='true'>#reftext</ltx:ref>)\
     (<ltx:ref labelref='#label' _force_font='true'/>))",
    mode => "restricted_horizontal", enter_horizontal => true,
    before_digest => { follow_nfss_text_size(); },  // amsmath.sty:1281 `\textup{\tagform@{…}}`
    properties => sub[args] {
      unpack_opt_ref!(args => label_opt);
      let label = clean_label(&label_opt.as_ref().unwrap().to_string(), None).into_owned();
      let mut props = stored_map!("label" => Stored::String(pin(&label)));
      latexml_engine::latex_constructs::external_ref_properties(&label, false, &mut props)?;
      props.0.extend(text_box_properties()?.0);
      Ok(props)
  });
  DefMacro!("\\thetag{}", "{\\rm #1}");

  // amsmath.sty L1219: `\def\tagform@#1{\maketag@@@{(\ignorespaces#1
  // \unskip\@@italiccorr)}}` — the low-level equation-tag formatter that
  // wraps a tag body in parentheses. We model `\eqref` directly (above)
  // rather than via `\tagform@`, so `\tagform@` itself stayed undefined —
  // but papers reach for it directly inside custom cross-ref macros
  // (e.g. `\hyperref[#1]{\textup{\tagform@{\ref*{#1}}}}`). Perl's
  // amsmath binding ALSO lacks `\tagform@` (verified 2026-05-27 on
  // 2004.10115: Perl emits the same `undefined:\tagform@`), so defining
  // it is a faithful surpass-Perl port of the real amsmath macro
  // (`\maketag@@@` just typesets text-mode, so the visible effect is
  // `(#1)`; `\@@italiccorr` is the dump's `\/`). Witness 2004.10115.
  DefMacro!("\\tagform@{}", "{(\\ignorespaces#1\\unskip\\@@italiccorr)}");

  ams_author_called_internals()?;

  // Perl: amsmath.sty.ltxml L899-900
  DefMath!("\\implies", "\u{27F9}", role => "ARROW", meaning => "implies");
  DefMath!("\\impliedby", "\u{27F8}", role => "ARROW", meaning => "implied-by");

  // Perl: amsmath.sty.ltxml L1155 — \And for multi-author
  DefMath!("\\And", "&", role => "ADDOP", meaning => "and");

  // Perl: amsmath.sty.ltxml L1154-1157 — modular arithmetic
  // \bmod is "already in LaTeX" (plain.rs) — do NOT redefine here
  DefMath!("\\mod", "mod", role => "MODIFIEROP", meaning => "modulo");
  // amsmath.sty:907-909: 8mu before the parenthesis in text, 18mu in a display (the kernel's `\pmod`: 18mu everywhere).
  DefMath!("\\pod{}", r"\if@display\mkern18mu\else\mkern8mu\fi(#1)", role => "MODIFIER", meaning => "modulo");
  DefMath!("\\pmod{}", r"\if@display\mkern18mu\else\mkern8mu\fi(\mathop{{\rm mod}} #1)", role => "MODIFIER");

  // Perl: amsmath.sty.ltxml L1254-1262 — multiple integrals. Perl's
  // `mathstyle => \&doVariablesizeOp` (TeX_Math.pool.ltxml:353-354) yields
  // `display` in display style, else `text` — the same dynamic rule `\int`
  // uses (`variablesize_op`, math_common.rs). The literal `\displaystyle`
  // string was schema-invalid (`mathstyle` admits display|text|script|
  // scriptscript; 16 sweep-78 manuals). Guard:
  // `cluster_schema::multiple_integrals_have_a_variablesize_op`.
  DefMath!("\\iint", "\u{222C}", role => "INTOP", meaning => "double-integral",
    variablesize_op => true);
  DefMath!("\\iiint", "\u{222D}", role => "INTOP", meaning => "triple-integral",
    variablesize_op => true);
  DefMath!("\\iiiint", "\u{2A0C}", role => "INTOP", meaning => "quadruple-integral",
    variablesize_op => true);
  DefMath!("\\idotsint", "\u{222B}\u{22EF}\u{222B}", role => "INTOP",
    meaning => "multiple-integral", variablesize_op => true);

  // amsmath.sty:384-395 `\@ifundefined{varGamma}{\DeclareMathSymbol{\varGamma}{\mathord}{letters}{"00}`…}: the math
  // italic's capital Greek letters whatever the alphabet (CMMI10 in pdflatex), unless a class declared them first
  // (svmult.cls:982-993's upright `\var…`). Perl's amsmath.sty.ltxml:1294-1304 defines them unconditionally with
  // `font => { shape => 'italic' }`, which a capital Greek letter's default shape overrides: upright (KNOWN_PERL_ERRORS
  // #1147). Witnesses 1701.03426 (6 italic `\varLambda` in its PDF), 2407.01655. Guard `perfect_kernel_batch79e`.
  if !is_defined("\\varGamma") {
    declare_capital_greek("var", Some(LettersClass::Fixed))?;
  }

  // Perl: amsmath.sty.ltxml L1311-1319 — misc stubs
  def_macro_noop("\\mintagsep")?;
  DefMacro!("\\minalignsep", "10pt");
  def_macro_noop("\\primfrac{}")?;
  // Perl #2835: \shoveleft/\shoveright shove a multline row left/right. The
  // internal \lx@ams@shove* record the override (amsShove) then pass the body
  // through; the reversion is just the body (Perl omits the \shove* reversion —
  // it is invalid outside multline and breaks mathtex/mathimages).
  DefConstructor!("\\lx@ams@shoveleft{}", "#1",
    before_digest => { ams_shove("left"); },
    reversion => "#1");
  DefConstructor!("\\lx@ams@shoveright{}", "#1",
    before_digest => { ams_shove("right"); },
    reversion => "#1");
  Let!("\\shoveleft", "\\lx@ams@shoveleft");
  Let!("\\shoveright", "\\lx@ams@shoveright");
  // Perl: amsmath.sty.ltxml L1313-1314
  DefRegister!("\\multlinegap" => Glue::new(Dimension!("10pt").0));
  DefRegister!("\\multlinetaggap" => Glue::new(Dimension!("10pt").0));
  // amsmath.sty L62 declares \@mathmargin as a \newskip; some user
  // styles probe / set it directly. Witness 2502.18185.
  DefRegister!("\\@mathmargin" => Glue::new(Dimension!("0pt").0));

  //======================================================================
  // Additions from Perl amsmath audit (session 38)
  //======================================================================

  // Section 4.4: Nonbreaking dashes (no-op)
  def_macro_noop("\\nobreakdash")?;

  // Section 3.8: Tag placement adjustment (no-op)
  def_macro_noop("\\raisetag{}")?;

  // Section 3.9: Page breaks (no-op)
  def_macro_noop("\\displaybreak[]")?;

  // Section 4.11: Inline fraction (\ifrac)
  DefConstructor!(
    "\\ifrac{}{}",
    "\
    <ltx:XMApp>\
      <ltx:XMTok meaning='divide' role='MULOP' style='inline'>\u{2215}</ltx:XMTok>\
      #1\
      #2\
    </ltx:XMApp>"
  );

  // Section 4.12: Continued fractions — Perl amsmath.sty.ltxml L1106-1125,
  // ported structurally. The `\cfrac` trampoline captures the SURROUNDING
  // mathstyle ONCE (\lx@savecfrac@mathstyle), then \let-rebinds `\cfrac` to
  // `\lx@inner@cfrac` so nested `\cfrac`s inside the arguments reuse the
  // captured style instead of re-capturing their (by then script-sized)
  // context. The arguments digest UNDER the captured style (bgroup +
  // MergeFont), so nested continued fractions do NOT compound down to
  // scriptscript sizes; `name` records the CFRACSTYLE choice
  // (\cfracstyle{inline} → name='cfrac-inline', which the pmml
  // continued-fraction handler unrolls via do_cfrac). The previous fused
  // single-DefConstructor version hardcoded mathstyle='display', never
  // emitted cfrac-inline, and compounded nested sizes (50%) — all three
  // observable divergences from Perl on the same input.
  assign_value(
    "CFRACSTYLE",
    Stored::String(pin("display")),
    Some(Scope::Global),
  );
  // amsmath.sty:912 declares `\cfrac` robust (KNOWN_PERL_ERRORS #1351).
  DefMacro!(
    "\\cfrac",
    "\\lx@savecfrac@mathstyle\\let\\cfrac=\\lx@inner@cfrac\\lx@inner@cfrac",
    robust => true
  );
  DefPrimitive!("\\lx@savecfrac@mathstyle", {
    let style = lookup_font()
      .and_then(|f| f.mathstyle.as_ref().map(|ms| ms.to_string()))
      .unwrap_or_else(|| "text".to_string());
    assign_value("cfracmathstyle", Stored::String(pin(style)), None);
  });
  DefConstructor!(
    // amsmath.sty:912 `\DeclareRobustCommand{\cfrac}[3][c]`: `[l]`/`[r]` place the numerator
    // (layout; MathML Core has no `numalign`), kept in the reversion. Perl's two-argument
    // `\cfrac` (amsmath.sty.ltxml:1113-1116) read `[` as the numerator and `l` as the denominator.
    "\\lx@inner@cfrac [] InFractionStyle InFractionStyle",
    "<ltx:XMApp>\
      <ltx:XMTok name='#name' mathstyle='#mathstyle' meaning='continued-fraction'/>\
      <ltx:XMArg>#2</ltx:XMArg>\
      <ltx:XMArg>#3</ltx:XMArg>\
    </ltx:XMApp>",
    alias => "\\cfrac",
    before_digest => {
      bgroup();
      if let Some(Stored::String(s)) = lookup_value("cfracmathstyle") {
        merge_font(Font {
          mathstyle: Some(Cow::Owned(to_string(s))),
          ..Font::default()
        });
      }
    },
    after_digest => sub[whatsit] {
      egroup()?;
      let inline = matches!(lookup_value("CFRACSTYLE"),
        Some(Stored::String(s)) if with(s, |v| v == "inline"));
      whatsit.set_property("name", if inline { "cfrac-inline" } else { "cfrac" });
      if let Some(Stored::String(s)) = lookup_value("cfracmathstyle") {
        whatsit.set_property("mathstyle", to_string(s));
      }
      Ok(Vec::new())
    }
  );
  DefConstructor!("\\cfracstyle{}", "",
  after_digest => sub[whatsit] {
    let style_str = whatsit.get_arg(1).map(|a| a.to_string()).unwrap_or_default();
    let style = match style_str.trim() {
      "d" => "display",
      "i" => "inline",
      other => other,
    };
    assign_value("CFRACSTYLE", Stored::String(pin(style)), None);
  });

  // Section 7.4: Multiple integrals dispatch
  // Perl: n=0→\idotsint, n=1→\int, n=2→\iint, n=3→\iiint, n≥4→\iiiint; robust as amsmath.sty:662 declares it.
  DefMacro!("\\MultiIntegral{}", sub[args] {
    let n: i32 = args[0].to_string().trim().parse().unwrap_or(1);
    match n {
      0 => Tokens!(T_CS!("\\idotsint")),
      1 => Tokens!(T_CS!("\\int")),
      2 => Tokens!(T_CS!("\\iint")),
      3 => Tokens!(T_CS!("\\iiint")),
      _ => Tokens!(T_CS!("\\iiiint")),
    }
  }, robust => true);

  // amsmath.sty:754-797 makes each accent the macro `\mathaccentV{<name>}<family><slot>`, which reads its accentee as an
  // undelimited argument: `\tilde\muu_a` with `\newcommand{\muu}{m_{\gamma'}}` accents all of `m_{\gamma'}`, and the
  // `_a` is that group's (0801.1527; without amsmath TeX's `\mathaccent` takes the `m` alone, and pdflatex reports the
  // double subscript). The accent keeps LaTeXML's own construction, its argument braced as `\mathaccent"…{#5}` braces
  // it (`undelimited_argument`); a command reading a mandatory argument (`\hat\mathbf{x}`) is no accentee amsmath
  // can take (pdflatex: "Argument of \select@group has an extra }"), and is read with its own arguments, the call the
  // author wrote, which keeps the formula the author meant, with one Warning that TeX errs there (user ruling 2026-10-17,
  // OXIDIZED_DESIGN_DIVERGENCES #721; Perl keeps the kernel's accents, KNOWN_PERL_ERRORS #945). Guards
  // `perfect_kernel_batch71a::{amsmath_accent_macro_argument, undelimited_argument_reads_the_whole_call,
  // undelimited_argument_warning_once_per_occurrence}`.
  for (accent, slot) in AMS_ACCENTS {
    define_ams_macro_accent(accent, slot)?;
  }
  // Section 9.4: Accent aliases (Perl L1297-1306), bound after the macro accents above as amsmath.sty:892-901
  // `\def\Hat{\hat}` follows them: `\Hat\muu_a` is `\hat\muu_a`, not the kernel accent's double subscript.
  // Guard `perfect_kernel_batch71a::amsmath_accent_macro_argument` (its `\Hat` row).
  Let!("\\Hat", "\\hat");
  Let!("\\Check", "\\check");
  Let!("\\Tilde", "\\tilde");
  Let!("\\Acute", "\\acute");
  Let!("\\Grave", "\\grave");
  Let!("\\Dot", "\\dot");
  Let!("\\Ddot", "\\ddot");
  Let!("\\Breve", "\\breve");
  Let!("\\Bar", "\\bar");
  Let!("\\Vec", "\\vec");
  // amsmath.sty:811-831: LaTeXML's accent for an accent's own name and slot (`\lx@ams@accent`; bibnotes: 2008.11212,
  // 1309.7027, 2004.12163, 1811.07295; in text a Warning, OD #1310: 2512.08917, 2006.16998), else the slot's, never the
  // macro so named (1503.00176, 1710.11113). :814-826 is left out: but for :870 it changes only TeX's kerning.
  DefMacro!(
    "\\mathaccentV{}{}{}{}{}",
    "\\lx@ams@accent{#1}{#2}{#3}{#4}{#5}{\\ifmmode\\mathaccent\"\\accentclass@#2#3#4{#5}\\else\\expandafter\\nonmatherr@\\csname #1\\endcsname\\fi}"
  );
  DefMacro!("\\@amsmath@err", "\\PackageError{amsmath}");
  DefMacro!(
    "\\nonmatherr@{}",
    "\\@amsmath@err{\\protect#1 allowed only in math mode}\\@ehd"
  );
  // amsmath.sty:740, :800-802, :809, :832-891: the accent machinery behind `\mathaccentV`, which a widely copied
  // `\widebar` snippet drives directly (it rebinds `\mathaccent` to an `\overline` of `\macc@nucleus`, sets
  // `\macc@depth\@ne`, and calls `\macc@nested@a\relax111{#1}` through `\macc@palette` = `\mathpalette`); undefined
  // in Perl's binding too. Transcribed as amsmath.sty has it; the box measurements only feed the `\kern`s. An accent
  // inside the snippet's argument calls `\macc@nested@a` by its name, and is LaTeXML's accent (`\widebar{\hat x}`).
  // Witnesses 1205.2794, 1801.00980, 2201.03882, 2601.00167.
  RawTeX!(
    r#"\def\accentclass@{7}
\def\noaccents@{\def\accentclass@{0}}
\def\acc@check{\@ifnextchar\@empty\relax\acc@error}
\def\acc@error{\@amsmath@err{Improper argument for math accent:\MessageBreak
Extra braces must be added to prevent wrong output}\@ehc}
\newcount\macc@depth
\def\macc@test#1#2#3#4{\xdef\macc@tmp{\macc@tmp\advance\macc@depth\@ne}}
\def\macc@group{-1}
\def\macc@nested#1#2#3#4{\begingroup
\let\math@bgroup\@empty \let\math@egroup\macc@set@skewchar
\mathsurround\z@ \frozen@everymath{\mathgroup\macc@group\relax}%
\macc@set@skewchar\relax
\let\mathaccentV\macc@nested@a
\macc@nested@a\relax#1#2#3{#4}\endgroup}
\let\macc@palette\mathpalette
\def\macc@nested@a#1#2#3#4#5{\lx@ams@accent{#1}{#2}{#3}{#4}{#5}{%
\ifnum\macc@group=\mathgroup
\else \macc@set@skewchar\relax \edef\macc@group{\the\mathgroup}%
\fi
\mathchardef\macc@code "\accentclass@ #2#3#4\relax
\macc@palette\macc@a{#5}}}
\def\macc@set@skewchar#1{\begingroup
\ifnum\mathgroup=\m@ne \let\@tempa\@ne
\else
\ifnum\skewchar\textfont\mathgroup=\m@ne \let\@tempa\@ne
\else \let\@tempa\mathgroup
\fi
\fi
\count@=\skewchar\textfont\@tempa
\advance\count@"7100
\edef\@tempa{\endgroup
\mathchardef\noexpand\macc@skewchar=\number\count@\relax}%
\@tempa
#1}
\def\macc@a#1#2{\begingroup
\let\macc@style#1\relax
\def\macc@palette##1{##1\macc@style}%
\advance\macc@depth\m@ne
\ifnum\macc@depth=\z@
\gdef\macc@nucleus{#2}%
\setbox\z@\hbox{$#1#2\@empty{}\macc@skewchar$}%
\setbox\tw@\hbox{$#1#2\@empty\macc@skewchar$}%
\dimen@\tw@\wd\tw@ \advance\dimen@-\tw@\wd\z@
\xdef\macc@kerna{\the\dimen@\relax}%
\setbox4\hbox{$#1#2\acc@check\@empty$}%
\global\setbox\@ne\hbox to\wd4{}%
\ht\@ne\ht4 \dp\@ne\dp4
\xdef\macc@kernb{\the\wd4\relax}%
\mathaccent\macc@code{\box\@ne\kern\macc@kerna}%
\else
\mathaccent\macc@code{\let\macc@adjust\@empty #1#2\@empty}%
\macc@adjust
\fi
\endgroup}
\def\macc@adjust{\dimen@\macc@kerna\advance\dimen@\macc@kernb
\kern-\dimen@}"#
  );

  // Preamble: trivial macros
  def_macro_noop("\\AmSfont")?;
  DefMacro!("\\AmS", "AmS");

  // Miscellaneous no-ops
  DefPrimitive!("\\allowdisplaybreaks[]", {});

  // Conditionals (always false sentinels — Perl L58-68)
  DefConditional!("\\ifmeasuring@");
  // amsmath.sty:1280-1281 and :1290: the switches its display environments set, which classes and documents
  // copying them set too (copernicus.cls:1894 `\st@rredfalse`, 1606.07128; 2212.07787, 2304.07625): `\ifinalign@`,
  // `\ifingather@`, `\ifst@rred` (`\iftag@` below). Never read here; the binding's environments decide by their
  // own names.
  DefConditional!("\\ifinalign@");
  DefConditional!("\\ifingather@");
  DefConditional!("\\ifst@rred");
  // amsmath.sty:653 the kern between the signs of a multiple integral, which papers building their own
  // (`\MultiIntegral` copies, 2004.13893, 2210.05620) call.
  RawTeX!(r"\def\intkern@{\mkern-6mu\mathchoice{\mkern-3mu}{}{}{}}");
  // amsmath.sty:1896 `\let\maxcolumn@widths\@empty`: the column-width register
  // the two-pass `\measure@` (:1936-1944) rebuilds. The binding replaces the
  // alignment code but raw packages still read the register — cryptocode.sty:
  // 462-470 `\@pc@settowidthofalign` does `\global\let\got@maxcolwd
  // \maxcolumn@widths` after its measuring `flalign*` and then
  // `\dimexpr\got@maxcolwd\relax` ("undefined:\got@maxcolwd" on every
  // `\pseudocode` without `width=`; zx-calculus 3, Perl identical, pdflatex
  // clean). amsmath's "no columns measured" default is the empty list.
  Let!("\\maxcolumn@widths", "\\@empty");
  // amsmath.sty:1289 `\newif\iftag@` (a tag is pending; xreview sets it)
  // and :1292 `\newif\ifshifttag@`.
  DefConditional!("\\iftag@");
  DefConditional!("\\ifshifttag@");
  // `\if@fleqn` moved up (before the options block, Perl L53 / #2835) so the
  // `fleqn` option can `\Let` it to `\iftrue`.
  // amsmath.sty:2766-2767, 2770-2771, which authors alias (1409.3102 `\let\veqno\@@leqno`).
  RawTeX!(
    r"\let\@@eqno\eqno \let\@@leqno\leqno
\let\veqno=\@@eqno \iftagsleft@ \let\veqno=\@@leqno \fi"
  );
});

/// amsmath's accents, each with the `<family><slot>` of its `\mathaccentV{<name>}<family><slot>` (fontmath.ltx's
/// `\DeclareMathAccent`s through amsmath.sty:754-797).
const AMS_ACCENTS: [(&str, &str); 11] = [
  ("hat", "05E"),
  ("check", "014"),
  ("tilde", "07E"),
  ("acute", "013"),
  ("grave", "012"),
  ("dot", "05F"),
  ("ddot", "07F"),
  ("breve", "015"),
  ("bar", "016"),
  ("vec", "17E"),
  ("mathring", "017"),
];

/// amsmath's robust macro accent `\<name>` = `\protect \<name>␣`, `\<name>␣` = `\mathaccentV{<name>}<family><slot>`
/// (amsmath.sty:754-758), parameterless as amsmath's: `\mathaccentV` reads the accentee (:811), and a copy of accents.sty
/// expands `\grave␣` (1310.4568, 1406.5666, 2002.04581, 2408.15843). LaTeXML's own accent is kept as
/// `\lx@ams@kernel@<name>` (OXIDIZED_DESIGN_DIVERGENCES #1310). AMS-TeX's format, which has no `\MakeRobust`, gets a
/// macro of one argument ([`define_macro_accent`]).
///
/// Only an accent is redefined, as amsmath's `\@tempa` test of the accent's `\meaning` (amsmath.sty:760-775) leaves
/// a name that is not a `\mathaccent` alone: one a document undefined for a later package to declare
/// (`\let\vec\undefined` before MnSymbol, 2210.15345) or made a macro of its own.
fn define_ams_macro_accent(name: &str, slot: &str) -> Result<()> {
  // Robust (amsmath.sty:777 undefines the kernel's `\hat␣`, :758 `\MakeRobust\hat`), so a bare `\hat` survives
  // ifthen's `\equal` and `\protected@edef` (2509.20986). AMS-TeX's `\def\hat{\mathaccent"\accentclass@05E }`
  // (amstex.tex:1533-1543) is not; `\documentstyle{amsppt}` under the LaTeX pool gets the robust form (OD #1310).
  if lookup_meaning(&T_CS!("\\MakeRobust")).is_none() {
    return define_macro_accent(name, r"\lx@ams@mathaccentV");
  }
  if is_unwrapped_accent(name)? {
    define_undelimited_argument()?;
    RawTeX!(&format!(
      r"\let\lx@ams@kernel@{name}\{name}\def\{name}{{\mathaccentV{{{name}}}{slot}}}\expandafter\let\csname {name}\space\endcsname\@undefined\MakeRobust\{name}"
    ));
  }
  Ok(())
}

/// amsfonts' `\widehat#1`, `\widetilde#1` (amsfonts.sty:78-87, unless stix is loaded): macros of one argument over
/// LaTeXML's own accents, kept as `\lx@ams@kernel@<name>`, their argument passed through `\lx@undelimited@argument`.
/// Unlike amsmath's accents these take a mandatory argument of their own (`\hat\widehat x` errs in TeX), and an
/// amsmath accent is no nested accent under them (`\widehat\hat z` errs: `\mathaccent` has no `\macc@nested`).
pub fn define_amsfonts_macro_accent(name: &str) -> Result<()> {
  define_macro_accent(name, r"\lx@undelimited@argument{amsfonts}")
}

/// Whether `name` is an accent of LaTeXML's own that neither package has made a macro yet.
pub fn is_unwrapped_accent(name: &str) -> Result<bool> {
  Ok(
    lookup_definition(&T_CS!(format!("\\lx@ams@kernel@{name}")))?.is_none()
      && lookup_definition(&T_CS!(format!("\\{name}")))?
        .is_some_and(|definition| !definition.is_expandable()),
  )
}

/// `\<name>#1`, a macro of one argument over LaTeXML's own accent, kept as `\lx@ams@kernel@<name>`.
fn define_macro_accent(name: &str, reader: &str) -> Result<()> {
  if !is_unwrapped_accent(name)? {
    return Ok(());
  }
  define_undelimited_argument()?;
  RawTeX!(&format!(
    r"\let\lx@ams@kernel@{name}\{name}\def\{name}#1{{{reader}{{\{name}}}\lx@ams@kernel@{name}{{#1}}}}"
  ));
  Ok(())
}

/// Whether `definition` is an amsmath accent waiting for its accentee: a parameterless body
/// `\mathaccentV{<name>}<family><slot>` that ends there, as amsmath's `\hat␣` or a document's own
/// `\def\bar{\mathaccentV{bar}016}`, not `\def\hx{\mathaccentV{hat}05E{x}}`.
pub fn awaits_its_accentee(definition: &dyn Definition) -> bool {
  let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
    return false;
  };
  let mut body = body
    .unlist_ref()
    .iter()
    .skip_while(|token| token.with_str(|name| name == "\\protect"));
  if definition
    .get_parameters()
    .is_some_and(|parameters| parameters.get_num_args() > 0)
    || !body
      .next()
      .is_some_and(|token| token.with_str(|name| name == "\\mathaccentV"))
  {
    return false;
  }
  let (mut depth, mut arguments) = (0usize, 0usize);
  for token in body {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => {
        depth = depth.saturating_sub(1);
        arguments += usize::from(depth == 0);
      },
      Catcode::SPACE => {},
      _ => arguments += usize::from(depth == 0),
    }
  }
  arguments == 4
}

/// The command a robust wrapper stands for: `definition`'s parameterless body `\protect <cs>` (a robust command's
/// `\protect \cs␣`, an amsmath accent's `\protect \hat␣`, the binding's `\ensuremath` = `\protect\@ensuremath`,
/// sect07.rs), `<cs>`, what TeX expands it to where `\protect` is `\relax` or `\@typeset@protect`.
pub fn robust_wrapper_target(definition: &dyn Definition) -> Option<Token> {
  if !definition.is_expandable() || definition.get_conditional_type().is_some() {
    return None;
  }
  let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
    return None;
  };
  match body.unlist_ref().as_slice() {
    // (a control symbol's: `\x@protect\X\protect\X␣`)
    [protect, inner] | [_, _, protect, inner]
      if protect.with_str(|name| name == "\\protect")
        && matches!(inner.get_catcode(), Catcode::CS | Catcode::ACTIVE)
        && definition
          .get_parameters()
          .is_none_or(|parameters| parameters.get_num_args() == 0) =>
    {
      Some(*inner)
    },
    _ => None,
  }
}

/// How [`define_undelimited_argument`] passes a TeX macro's undelimited argument that is a single command to the
/// LaTeXML item reading it, judged by the command's definition (user ruling 2026-10-17, OXIDIZED_DESIGN_DIVERGENCES #721).
enum UndelimitedArgument {
  /// No mandatory argument (`\alpha`, `\relax`, `\muu`, `\newcommand{\tasknum}[1][]{…}`, an undefined command):
  /// braced, as TeX braces it.
  Braced,
  /// An amsmath accent under amsmath's `\mathaccentV` (`\hat\vec x`): braced, itself over an empty nucleus, as
  /// amsmath's `\macc@nested` (:832-844) sets it on the `\@empty` that follows it in `\macc@a` (:870). Only that reader
  /// nests: under amsfonts' `\widehat#1` or breqn's `\sb#1` an amsmath accent is a command reading a mandatory argument.
  NestedAccent,
  /// A command reading a mandatory argument (`\mathbf`, `\text`, `\newcommand\nv[1]`, through a robust wrapper's
  /// parameterless `\protect <cs>` to `<cs>`: `\protect \cs␣`, `\ensuremath`), or a binding closure: `command`, the resolved command, read as `reading`
  /// says. `tex_errs` when TeX's braced form errs, which is when the command takes a mandatory argument; a closure
  /// without one may read on, which TeX's macro would not, but its reading is not known to err.
  Call {
    command:  Token,
    tex_errs: bool,
    reading:  CallReading,
  },
}

/// How [`UndelimitedArgument::Call`] reads the command with its own arguments, the call the author wrote.
enum CallReading {
  /// A macro (an ltcmd command by its signature): its arguments read by these parameters, the call braced
  /// (`\hat{\pair{a}{b}}`, `\hat{\vq[a]{x}}`), so the item is the call's whole expansion.
  Arguments(Parameters),
  /// A primitive or constructor (`\mathbf`, `\sqrt`): left unbraced, the item it makes is the call, its arguments
  /// read by its own parameters at digestion (a `Digested` one cannot be read ahead of it); the number of arguments.
  Item(usize),
  /// No known reading (a closure without a parameter list, an ltcmd signature with a delimited or embellishment
  /// argument): left unbraced, for the item to read with what follows.
  Unknown,
}

fn reads_a_mandatory_argument(parameters: Option<&Parameters>) -> bool {
  parameters.is_some_and(|parameters| parameters.get_parameters().iter().any(|p| !p.optional))
}

/// The reading [`define_undelimited_argument`] gives the single command `argument`; `nests_accents` for amsmath's
/// `\mathaccentV`, the one reader with a nested accent.
fn classify_undelimited_argument(
  argument: &Token,
  nests_accents: bool,
) -> Result<UndelimitedArgument> {
  let ams_mathaccent = T_CS!(r"\lx@ams@mathaccentV");
  let mut command = *argument;
  // A robust wrapper's `\protect <cs>` ([`robust_wrapper_target`]) and an alias's one-token body (amsmath.sty:892
  // `\def\Hat{\hat}`) are what TeX's braced form expands to; a bounded chase, as an alias may name itself.
  for _ in 0..8 {
    let Some(definition) = definition_in_use(&command)? else {
      return Ok(UndelimitedArgument::Braced);
    };
    if let Some(inner) = robust_wrapper_target(&*definition) {
      command = inner;
      continue;
    }
    let mandatory = reads_a_mandatory_argument(definition.get_parameters());
    let call = |command: Token| UndelimitedArgument::Call {
      command,
      tex_errs: true,
      reading: match definition.get_parameters() {
        Some(parameters) if definition.is_expandable() => {
          CallReading::Arguments(parameters.clone())
        },
        Some(parameters) => CallReading::Item(parameters.get_num_args()),
        None => CallReading::Unknown,
      },
    };
    if !definition.is_expandable() {
      return Ok(if mandatory {
        call(command)
      } else {
        UndelimitedArgument::Braced
      });
    }
    let body = match definition.get_expansion() {
      Some(ExpansionBody::Tokens(body)) if definition.get_conditional_type().is_none() => {
        body.unlist_ref()
      },
      _ if mandatory => return Ok(call(command)),
      _ => {
        return Ok(UndelimitedArgument::Call {
          command,
          tex_errs: false,
          reading: CallReading::Unknown,
        });
      },
    };
    let ams_accent = awaits_its_accentee(&*definition);
    if nests_accents && (ams_accent || body.first() == Some(&ams_mathaccent)) {
      return Ok(UndelimitedArgument::NestedAccent);
    }
    // Under a reader that nests no accent, its accentee is the argument it reads (`\widehat\hat z`).
    if ams_accent {
      return one_argument_call(command);
    }
    // The kernel's `\ensuremath ` (`\@ensuremath`, latex.ltx:15801-15806) has no parameter of its own, its branches
    // read one: a call of one mandatory argument (`\hat\ensuremath{x}`).
    if command == T_CS!(r"\@ensuremath") {
      return one_argument_call(command);
    }
    // An ltcmd command (`\NewDocumentCommand`, raw from latex.ltx) is a parameterless wrapper over its signature: the
    // optimized one's `\__cmd_start_optimized: \cs code` (an all-`m` command, `\cs code` taking the arguments,
    // latex.ltx `\__cmd_declare_cmd_optimized:Nnn`), the general and expandable ones' `\__cmd_start:nNNnnn {<signature>}…`
    // / `\__cmd_start_expandable:nNNNNn {<signature>}…`.
    if body
      .first()
      .is_some_and(|first| first.with_str(|name| name.starts_with("\\__cmd_start")))
    {
      return ltcmd_undelimited_argument(command, body);
    }
    if mandatory {
      return Ok(call(command));
    }
    match body.as_slice() {
      [alias] if matches!(alias.get_catcode(), Catcode::CS | Catcode::ACTIVE) => command = *alias,
      _ => return Ok(UndelimitedArgument::Braced),
    }
  }
  Ok(UndelimitedArgument::Braced)
}

/// The call of a parameterless `command` whose body goes on to read one mandatory argument.
fn one_argument_call(command: Token) -> Result<UndelimitedArgument> {
  Ok(UndelimitedArgument::Call {
    command,
    tex_errs: true,
    reading: match parse_parameters("{}", &command, true)? {
      Some(parameters) => CallReading::Arguments(parameters),
      None => CallReading::Unknown,
    },
  })
}

/// [`classify_undelimited_argument`] for the ltcmd command `command`, whose meaning is `body`: an optimized command
/// is its `\cs code` (that macro and its parameters, when it takes an argument); a general or expandable one's signature
/// reads a mandatory argument when it has an `m`, `r`, `R`, `v`, `l` or `u` outside its braced defaults and processors
/// (usrguide.tex §2: the others are optional), its call read by the signature's `m`, `o`, `O{…}` and `s` (the
/// prefixes `+`, `!` and the processors `>{…}`, `={…}` read nothing): `{\cs[a]{x}}` for `{om}`.
fn ltcmd_undelimited_argument(command: Token, body: &[Token]) -> Result<UndelimitedArgument> {
  let optimized = body[0].with_str(|name| name == "\\__cmd_start_optimized:");
  if optimized {
    let Some(code) = body.get(1) else {
      return Ok(UndelimitedArgument::Braced);
    };
    let parameters =
      lookup_definition(code)?.and_then(|definition| definition.get_parameters().cloned());
    return Ok(if reads_a_mandatory_argument(parameters.as_ref()) {
      UndelimitedArgument::Call {
        command:  *code,
        tex_errs: true,
        reading:  parameters.map_or(CallReading::Unknown, CallReading::Arguments),
      }
    } else {
      UndelimitedArgument::Braced
    });
  }
  let mut depth = 0usize;
  let mut mandatory = false;
  // The signature as LaTeXML parameters, `None` once a letter has no such reading.
  let mut spec = Some(String::new());
  for token in body.iter().skip(1) {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => {
        depth = depth.saturating_sub(1);
        if depth == 0 {
          break;
        }
      },
      Catcode::LETTER | Catcode::OTHER if depth == 1 => token.with_str(|letter| {
        mandatory |= matches!(letter, "m" | "r" | "R" | "v" | "l" | "u");
        let parameter = match letter {
          "m" => Some("{}"),
          "o" | "O" => Some("[]"),
          "s" => Some("OptionalMatch:* "),
          "+" | "!" | ">" | "=" => Some(""),
          _ => None,
        };
        spec = spec
          .take()
          .zip(parameter)
          .map(|(spec, parameter)| spec + parameter);
      }),
      _ => {},
    }
  }
  if !mandatory {
    return Ok(UndelimitedArgument::Braced);
  }
  let parameters = match spec {
    Some(spec) => parse_parameters(spec.trim(), &command, true)?,
    None => None,
  };
  Ok(UndelimitedArgument::Call {
    command,
    tex_errs: true,
    reading: parameters.map_or(CallReading::Unknown, CallReading::Arguments),
  })
}

/// The arguments of `command`'s call, read from what follows by `parameters` and reverted as the author wrote them
/// (`{x}`, `[a]`, `*`); `None` for a parameter list with a delimiter that is no argument (`\def\cs(#1){…}`), whose
/// reversion would drop it, or with an argument digested as it is read; `None` too, the arguments read so far put
/// back, when an undelimited argument would be a token that ends or structures the current list
/// ([`ends_the_list`]): the author's call is missing an argument there (`\hat\pair{a} & x`), and its braced reading
/// would take a cell's `&` or a row's `\\` into the group, so the call is left unbraced, as TeX leaves the tokens.
fn read_call_arguments(parameters: &Parameters) -> Result<Option<Vec<Token>>> {
  let parameters = parameters.get_parameters();
  if parameters
    .iter()
    .any(|parameter| parameter.novalue || parameter.predigest.is_some())
  {
    return Ok(None);
  }
  let mut read = Vec::new();
  for parameter in parameters {
    // (`ObsoleteAlphabet`: amsfonts' `\Bbb`)
    let undelimited = !parameter.optional
      && with(parameter.name, |name| {
        BRACED_ARGUMENT_TYPES.contains(&name) || name == "ObsoleteAlphabet"
      });
    if undelimited && next_ends_the_list()? {
      unread_vec(read);
      return Ok(None);
    }
    let argument = parameter.read(None)?;
    if let Some(reverted) = parameter.revert(argument.into())? {
      read.extend(reverted.unlist());
    }
  }
  Ok(Some(read))
}

/// Whether the next non-space token, which an undelimited argument would take, ends or structures the current list
/// ([`ends_the_list`]), or the input has ended ([`at_end_of_all_input`]); the end of a token list that is not the end
/// of the input (an argument digested on its own, `\frac{\hat\nv}{2}`) stands for its closing `}`, which a call reads
/// on, as at a `}`. The spaces before it are read and put back with it, so nothing is consumed.
fn next_ends_the_list() -> Result<bool> {
  Ok(match peek_past_spaces()? {
    Some(token) => ends_the_list(&token),
    None => at_end_of_all_input(),
  })
}

/// Whether nothing is left for an alphabet to take: the next non-space token closes the group or the formula or
/// [`ends_the_list`], or this token list (an argument digested on its own, `\frac{\Bbb}{2}`) has ended.
pub(crate) fn next_ends_the_formula() -> Result<bool> {
  Ok(peek_past_spaces()?.is_none_or(|token| {
    matches!(token.get_catcode(), Catcode::END | Catcode::MATH) || ends_the_list(&token)
  }))
}

/// The next non-space token, left unread with the spaces before it.
fn peek_past_spaces() -> Result<Option<Token>> {
  let mut spaces = Vec::new();
  let next = loop {
    match peek_token()? {
      Some(space) if space.get_catcode() == Catcode::SPACE => {
        read_token()?;
        spaces.push(space);
      },
      next => break next,
    }
  };
  unread_vec(spaces);
  Ok(next)
}

/// Whether `token` ends or structures the list being built, so no argument is taken from it: by meaning, a column
/// end (`&` of catcode 4 or a `\let` copy, `\cr`, `\crcr`, `\span`: [`gullet::is_column_end`]) and a parameter token
/// (catcode 6); by name, the control sequence `\par` (tex.web §392's `par_token`, whatever it means), and the macros
/// that end a row, an environment or a formula, whose meaning changes with the context: `\\`, `\end`, `\]`, `\)`.
fn ends_the_list(token: &Token) -> bool {
  token.get_catcode() == Catcode::PARAM
    || is_column_end(token).is_some()
    || (token.get_catcode() == Catcode::CS
      && token.with_str(|name| matches!(name, "\\par" | "\\\\" | "\\end" | "\\]" | "\\)")))
}

/// `name`'s possessive, as the Warning names a package: "amsmath's", "amsfonts'".
fn possessive(name: &str) -> String {
  if name.ends_with('s') {
    s!("{name}'")
  } else {
    s!("{name}'s")
  }
}

/// [`define_undelimited_argument`]'s expansion: `head` followed by `argument`, the undelimited argument the TeX macro
/// `reader` of `package` read, as `classify_undelimited_argument` reads it.
fn undelimited_argument(
  package: &str,
  reader: &str,
  head: Tokens,
  argument: Tokens,
  nests_accents: bool,
) -> Result<Tokens> {
  let mut tokens = head.unlist();
  let argument = argument.unlist();
  let reading = match argument.as_slice() {
    [single] if matches!(single.get_catcode(), Catcode::CS | Catcode::ACTIVE) => {
      classify_undelimited_argument(single, nests_accents)?
    },
    // amsmath's `#2\@empty` (:870) ends the whole argument: `\vec{p\dot}` (1409.2586, 1812.05947). Another command
    // there still errs for its missing argument, as in TeX.
    [.., last]
      if nests_accents
        && matches!(last.get_catcode(), Catcode::CS | Catcode::ACTIVE)
        && matches!(
          classify_undelimited_argument(last, true)?,
          UndelimitedArgument::NestedAccent
        ) =>
    {
      UndelimitedArgument::NestedAccent
    },
    _ => UndelimitedArgument::Braced,
  };
  match reading {
    UndelimitedArgument::Braced => {
      tokens.push(T_BEGIN!());
      tokens.extend(argument);
      tokens.push(T_END!());
    },
    UndelimitedArgument::NestedAccent => {
      tokens.push(T_BEGIN!());
      tokens.extend(argument);
      tokens.extend([T_BEGIN!(), T_END!()]);
      tokens.push(T_END!());
    },
    UndelimitedArgument::Call { command, tex_errs, reading } => {
      let call = match &reading {
        CallReading::Arguments(parameters) if tex_errs => read_call_arguments(parameters)?,
        _ => None,
      };
      // One Warning per source occurrence: not again where that source is re-read (`tex_math::REREAD_COPY`: the toc
      // copy of a heading without a `[short]`, a tag's reference forms). A `[short]` title or caption, typeset only in
      // its list (where TeX errs only if the list is typeset), is digested and kept once, and warns there.
      if tex_errs && !lookup_bool(engine::tex_math::REREAD_COPY) {
        let given = argument[0].with_str(|name| name.to_string());
        let reading = match (&call, reading) {
          (Some(arguments), _) => {
            let mut written = vec![argument[0]];
            written.extend(arguments.iter().copied());
            s!(
              "read as {reader}{{{}}}",
              Tokens::new(written).untex().trim_end()
            )
          },
          (None, CallReading::Item(1)) => {
            s!("read as {reader}{{{given}…}}, {given} with its argument")
          },
          // A constructor of optional arguments too (`\sqrt[]{}`): the call is what it reads from what follows.
          (None, CallReading::Item(_)) => {
            s!(
              "read as {reader}{{{given}…}}, {given} with the arguments it reads from what follows it"
            )
          },
          (None, _) => s!("read as {reader}{{{given}…}}, {given} with what follows it"),
        };
        let message = s!(
          "{} {reader} takes {given} alone as its argument, where TeX errs: {given} reads an argument of its own; \
           {reading}",
          possessive(package)
        );
        // A heading's, an item's or a theorem's text is digested from a token list: the location is the source's.
        let at = get_location();
        let at = if at.contains("Anonymous String") {
          get_source_location().unwrap_or_default()
        } else {
          at
        };
        let at = if at.is_empty() { at } else { s!("\n\t{at}") };
        emit_warn(
          "malformed",
          reader,
          &s!(
            "{message}{at}\n\tIn {}:{}:{}\n",
            file!(),
            line!(),
            column!()
          ),
        );
      }
      match call {
        Some(arguments) => {
          tokens.push(T_BEGIN!());
          tokens.push(command);
          tokens.extend(arguments);
          tokens.push(T_END!());
        },
        None => tokens.push(command),
      }
    },
  }
  Ok(Tokens::new(tokens))
}

/// `\lx@undelimited@argument{<package>}{<reader>}{<head>}{<argument>}`: `<head>` (a LaTeXML accent or script, which
/// reads the next math item) followed by the undelimited macro argument the TeX macro `<reader>` of `<package>` gave
/// it — amsfonts' `\widehat`/`\widetilde` (amsfonts.sty:78-87), mathstyle's `\sb`/`\sp` (mathstyle.sty:126-127,
/// `\mathsub{…#1}`, named by what they stand for, `_`/`^`) — braced, as those macros brace it, so a parameterless macro
/// (or one with optional parameters only: `\newcommand{\tasknum}[1][]{\tau_{#1}}`) is the item with its whole
/// expansion. amsmath's accents (amsmath.sty:754-797, `\mathaccent"…{#5}`) go through `\lx@ams@mathaccentV`, the same
/// with amsmath's nested accent. A single command is passed as its definition says (`UndelimitedArgument`): one that
/// reads a mandatory argument is read with its own arguments, braced, the call the author wrote (`\hat{\mathbf{x}}`,
/// `\hat{\pair{a}{b}}`), with one Warning that TeX errs there (`\hat\mathbf{x}`: "Argument of \select@group has an
/// extra }"; breqn's `x_\text{a}`: "Argument of \text@ has an extra }"), whose recovery loses the formula (user ruling
/// 2026-10-17, OXIDIZED_DESIGN_DIVERGENCES #721).
pub fn define_undelimited_argument() -> Result<()> {
  if lookup_definition(&T_CS!("\\lx@undelimited@argument"))?.is_some() {
    return Ok(());
  }
  // `\lx@ams@accent{<name>}{<family>}{<slot>}{<slot>}{<accentee>}{<otherwise>}`: LaTeXML's accent where the name has
  // its own slot, else `<otherwise>` (a document's own `\bar` in another font: 1503.00176, 1710.11113).
  DefMacro!("\\lx@ams@accent{}{}{}{}{}{}", sub[(name, family, high, low, accentee, otherwise)] {
    let (name, slot) = (name.to_string(), s!("{family}{high}{low}"));
    let kernel = T_CS!(s!("\\lx@ams@kernel@{name}"));
    if !AMS_ACCENTS.contains(&(name.as_str(), slot.as_str())) || lookup_meaning(&kernel).is_none() {
      return Ok(otherwise);
    }
    let reader = s!("\\{name}");
    undelimited_argument("amsmath", &reader, Tokens!(kernel), accentee, true)
  });
  // The same for the one-argument accents of AMS-TeX's format (`define_macro_accent`): its name in an accent's
  // body is what makes that accent, as its argument, a nested accent (`classify_undelimited_argument`).
  DefMacro!("\\lx@ams@mathaccentV{}{}{}", sub[(reader, head, argument)] {
    undelimited_argument("amsmath", reader.untex().trim(), head, argument, true)
  });
  DefMacro!("\\lx@undelimited@argument{}{}{}{}", sub[(package, reader, head, argument)] {
    undelimited_argument(package.untex().trim(), reader.untex().trim(), head, argument, false)
  });
  Ok(())
}

/// The font size of a delimiter `\bBigg@{<factor>}` sizes. amsmath makes the delimiter
/// `<factor>\big@size` tall (amsmath.sty:726-738), its four sizes being `\big` = `\bBigg@\@ne`,
/// `\Big` = `\bBigg@{1.5}`, `\bigg` = `\bBigg@\tw@`, `\Bigg` = `\bBigg@{2.5}` (:721-724). Those four
/// are the named sizes `\big` … `\Bigg` have here (Perl Font.pm:191, 1.2/1.6/2.1/2.6 times the
/// nominal size); any other factor is read between and beyond them along the same scale, so a
/// document's `\vast` = `\bBigg@{4}` is larger than `\Bigg` and `\bBigg@{0.8}` smaller than `\big`.
fn bbigg_font_size(factor: f64) -> f64 {
  const NAMED: [(f64, &str, f64); 4] = [
    (1.0, "big", 1.2),
    (1.5, "Big", 1.6),
    (2.0, "bigg", 2.1),
    (2.5, "Bigg", 2.6),
  ];
  if let Some((_, name, _)) = NAMED.iter().find(|(f, ..)| (f - factor).abs() < 1e-6) {
    return font::rationalize_font_size(name);
  }
  let ratio = if factor <= 1.0 {
    1.2 * factor.max(0.0)
  } else if factor >= 2.5 {
    2.6 + (factor - 2.5)
  } else {
    let i = NAMED.iter().rposition(|(f, ..)| *f <= factor).unwrap_or(0);
    let ((f0, _, r0), (f1, _, r1)) = (NAMED[i], NAMED[i + 1]);
    r0 + (r1 - r0) * (factor - f0) / (f1 - f0)
  };
  ratio * font::rationalize_font_size("normal")
}

/// amsmath internals that documents call from their own macros (run 340: `\bBigg@` 595 papers,
/// `\Let@` 264, `\big@size` 132, `\maketag@@@` 44, `\start@align` 32, `\@mathmeasure` 23,
/// `\ltx@label` 16, `\ints@a` 10, `\spread@equation` 9, `\intertext@` 8, `\mdots@` 7; witnesses
/// 1412.0919, 2509.20301, 1606.05562, 2508.13749, 2103.12630, 2103.14974, 1109.5733, 2008.12422,
/// 2103.10644, 1904.06459, 2004.13893). Perl's amsmath.sty.ltxml defines none of them
/// (KNOWN_PERL_ERRORS #630). Each is amsmath's own definition where that is plain TeX our engine
/// runs, and otherwise the amsmath construct it stands for here.
fn ams_author_called_internals() -> Result<()> {
  // amsmath.sty:149-150 (kernel ≥ 2018/12) and :739 (`\big@size` is `1.2\ht\Mathstrutbox@` plus
  // `1.2\dp\Mathstrutbox@`, the `(` of cmr10 at 10pt: 7.5pt + 2.5pt).
  RawTeX!(
    r"\def\@mathmeasure#1#2#3{\setbox#1\hbox{\m@th$#2#3$}}
\newdimen\big@size \big@size=12pt"
  );
  // amsmath.sty:726-734 `\bBigg@#1#2`: `\left#2\vcenter to#1\big@size{}\right.`, the scaled
  // delimiter `\big` and its siblings make (`\big` = `\bBigg@\@ne`, which documents restate:
  // 2103.12630 `\renewcommand{\big}{\bBigg@\@ne}` … `\newcommand{\Biggg}{\bBigg@{3.5}}`). The
  // factor is read as TeX reads `#1\big@size`, a number or a count (`\@ne`, `\thr@@`) before a
  // dimension; it is peeked, not consumed, so it reverts with the delimiter.
  DefConstructor!("\\bBigg@ Undigested TeXDelimiter", "#2",
    bounded => true,
    before_digest => {
      let factor_tokens = read_arg(ExpansionLevel::Off)?;
      let mut probe = factor_tokens.clone().unlist();
      probe.push(T_CS!("\\p@"));
      let factor = reading_from_mouth(Mouth::new("", None)?, move || {
        unread(Tokens::new(probe));
        read_dimension()
      })?;
      let mut again = vec![T_BEGIN!()];
      again.extend(factor_tokens.unlist());
      again.push(T_END!());
      unread(Tokens::new(again));
      let size = bbigg_font_size(factor.value_of() as f64 / 65536.0);
      MergeFont!(size => size);
    },
    after_construct => sub[document, _whatsit] { augment_delimiter_properties(document, "")?; },
    reversion => "\\bBigg@{#1}#2");

  // amsmath.sty:1144-1145, :1176-1186 — `\\` in amsmath's own alignments (`\Let@`), which a
  // document's `\subalign` or `{subarray}` copy sets up before its `\ialign` (2103.14974,
  // 2103.07815), with `\restore@math@cr` and `\default@tag` (:1205-1209).
  RawTeX!(
    r"\@ifundefined{dspbrk@lvl}{\newcount\dspbrk@lvl \dspbrk@lvl=-1 }{}
\protected\def\math@cr{\relax\iffalse{\fi\ifnum0=`}\fi
  \@ifstar{\global\@eqpen\@M\math@cr@}%
          {\global\@eqpen
             \ifnum\dspbrk@lvl <\z@ \interdisplaylinepenalty
              \else -\@getpen\dspbrk@lvl \fi
           \math@cr@}}
\def\math@cr@{\new@ifnextchar[\math@cr@@{\math@cr@@[\z@]}}
\def\math@cr@@[#1]{\ifnum0=`{\fi \iffalse}\fi\math@cr@@@
  \noalign{\vskip#1\relax}}
\def\Let@{\let\\\math@cr}
\def\restore@math@cr{\def\math@cr@@@{\cr}}
\restore@math@cr
\def\gobble@tag{\@ifstar\@gobble\@gobble}
\def\invalid@tag#1{\@amsmath@err{#1}{tag cannot be used at this point.}\gobble@tag}
\def\dft@tag{\invalid@tag{\string\tag\space not allowed here}}
\def\default@tag{\let\tag\dft@tag}"
  );

  // amsmath.sty:1210-1211: the box an equation tag is set in (`\tagform@` above is
  // `\maketag@@@{(…)}`); a document's own `\tagform@` calls it (1109.5733, 2411.16085).
  RawTeX!(
    r"\def\maketag@@{\@ifstar\maketag@@@\tagform@}
\def\maketag@@@#1{\hbox{\m@th\normalfont#1}}"
  );

  // amsmath.sty:1228 `\AddToHook{begindocument/end}{\let\ltx@label\label}`: the kernel's
  // `\label`, which a document reaches from inside a display (1904.06459 `\Label`). After the
  // `begindocument` code, as there: a cleveref.sty's `\def\ltx@label#1{\cref@label#1}` there
  // (:2623; v0.19 :2462, which the first aid does not repair) is undone (2508.14614's copy).
  // (amstex's plain TeX has no document hooks: the `\let` stands)
  Let!("\\ltx@label", "\\label");
  RawTeX!(r"\ifdefined\AddToHook\AddToHook{begindocument/end}{\let\ltx@label\label}\fi");

  // amsmath.sty:1340-1342 and :733-735: `\spread@equation` opens the lines of an alignment by
  // `\jot`, once.
  RawTeX!(
    r"\newbox\strutbox@
\def\strut@{\copy\strutbox@}
\def\reset@strutbox@{\global\setbox\strutbox@\hbox{\lower.5\normallineskiplimit
  \vbox{\kern-\normallineskiplimit\copy\strutbox}}}
\def\spread@equation{\reset@strutbox@\openup\jot \let\spread@equation\@empty}
\let\@spread@equation\spread@equation"
  );

  // amsmath.sty:1309-1317: the alignment dimens, which raw alignment code reads (a shipped
  // mathtools.sty v1.01a's `\x@calc@shift@lf` and `\place@tag`); and :1364-1376 `\black@`, the
  // overfull-line check a document's own `\endgather`/`\endalign` copy ends with (`\math@cr
  // \black@\totwidth@ \egroup`, 0912.5438's fabntheorem.sty: 156 errors before).
  RawTeX!(
    r"\newdimen\eqnshift@
\newdimen\alignsep@
\newdimen\tagshift@
\newdimen\tagwidth@
\newdimen\totwidth@
\newdimen\lineht@
\def\black@#1{\noalign{\ifdim#1>\displaywidth
  \dimen@\prevdepth \nointerlineskip \vskip-\ht\strutbox@ \vskip-\dp\strutbox@
  \vbox{\noindent\hbox to\displaywidth{\hbox to#1{\strut@\hfill}}}%
  \prevdepth\dimen@ \fi}}"
  );
  // amsmath.sty:1344-1363 `\displ@y@`, the row setup `\gather@` and `\align@` (:1568, :1820) start their `\halign` with,
  // and :1267, :1294 the tag registers it resets. The binding's displays build no `\halign` and run none of it; a
  // document's `\g@addto@macro\displ@y@{…}` (a named-equation hack: 1406.6618 2301.11270 2304.01203 2401.16335
  // 2402.12617) adds to it, inert. (`\displ@y` stays latex_constructs' `\displaystyle`, as Perl's.) Guard
  // `perfect_kernel_batchregfixr::amsmath_displ_y_takes_an_addition`.
  RawTeX!(
    r"\newcount\column@
\let\raise@tag\@empty
\def\@display@init#1{\global\lineht@\z@ \global\dt@ptrue \spread@equation
  \everycr{\noalign{#1\ifdt@p \global\dt@pfalse \vskip-\lineskiplimit \vskip\normallineskiplimit
    \else \penalty\@eqpen \global\dspbrk@lvl\m@ne \fi}}}
\def\displ@y@{\@display@init{\global\column@\z@ \global\dspbrk@lvl\m@ne
  \global\tag@false \global\let\raise@tag\@empty}}"
  );

  // amsmath.sty:1187 `\intertext@` makes `\intertext` the in-alignment one, which is
  // `\@ams@intertext` here (the alignment bindings `\let` it so; 2506.12131).
  DefMacro!("\\intertext@", "\\let\\intertext\\@ams@intertext");

  // amsmath.sty:497-509: math `\dots` is `\mdots@`, which looks at the next token to choose the
  // dots — `\lx@math@dots` here; text `\dots` is `\tdots@` (m3-macs.tex in math0012138).
  Let!("\\mdots@", "\\lx@math@dots");
  Let!("\\tdots@", "\\lx@ldots");

  // amsmath.sty:670-687: the integral sign's limits test that a document's own
  // `\MultiIntegral` copy runs (`\futurelet\@let@token\ints@a`, 2004.13893); `\ints@c` is the
  // document's own `\edef`.
  RawTeX!(
    r"\def\ints@a{%
  \ifx\limits\@let@token \ints@b
  \else \ifx\displaylimits\@let@token \ints@b
  \else\ifx\ilimits@\displaylimits \ints@b
  \fi\fi\fi
  \ints@c}
\def\ints@b{%
  \mkern-7mu\mathchoice{\mkern-2mu}{}{}{}%
  \mathop\bgroup
    \mkern7mu\mathchoice{\mkern2mu}{}{}{}%
    \let\ilimits@\egroup}"
  );

  // amsmath.sty:1724 `\start@align#1#2#3`: the start of `{align}` (`\@ne\st@rredfalse\m@ne`),
  // `{align*}`, `{flalign}` (`\tw@`), `{alignat}` (`\z@`, then the column count), `{xalignat}`
  // and `{xxalignat}`, which a document's own environment calls (2008.12422
  // `\newenvironment{mathouteq}{…\start@align\tw@\st@rredtrue\m@ne}{\endalign…}`). It starts
  // the same environment here (its internal body, not its public name), closed by that environment's `\endalign`.
  DefMacro!("\\start@align{}{}{}", sub[(level, starred, columns)] {
    let number = |tokens: Tokens| -> Result<i64> {
      let mut probe = tokens.unlist();
      probe.push(T_CS!("\\relax"));
      Ok(reading_from_mouth(Mouth::new("", None)?, move || {
        unread(Tokens::new(probe));
        read_number()
      })?.value_of() as i64)
    };
    let star = starred.unlist().first().is_some_and(|t| *t == T_CS!("\\st@rredtrue"));
    let level = number(level)?;
    let columns_tokens = columns.clone();
    let columns = number(columns)?;
    let star_name = |name: &str| if star { s!("{name}*") } else { name.to_string() };
    let mut out = Vec::new();
    if columns < 0 {
      let name = if level == 2 { star_name("flalign") } else { star_name("align") };
      out.push(T_CS!(&s!("\\lx@ams@{}", name.replace('*', "@star"))));
    } else {
      let name = match level {
        0 => star_name("alignat"),
        1 => star_name("xalignat"),
        _ => "xxalignat".to_string(),
      };
      out.push(T_CS!(&s!("\\lx@{}@col", name.replace('*', "Star"))));
      out.push(T_BEGIN!());
      out.extend(columns_tokens.unlist());
      out.push(T_END!());
    }
    Ok(Tokens::new(out))
  });
  Ok(())
}

use latexml_core::document;

/// Perl L632-676: rearrangeLoneAMSAligned
/// When an equation contains a lone aligned environment as its only content,
/// restructure into equationgroup with one equation per row, each with MathFork.
pub fn rearrange_lone_ams_aligned(document: &mut Document, equation: &mut Node) -> Result<()> {
  use latexml_core::common::xml::element_nodes;

  use crate::engine::base_xmath::{close_math_fork, open_math_fork};

  // Test: single ltx:Math child?
  let maths: Vec<Node> = document.findnodes("ltx:Math", Some(equation));
  if maths.len() != 1 {
    return Ok(());
  }
  let math = &maths[0];
  // Single child of Math must be XMArray[name='aligned']
  let math_first = match math.get_first_child() {
    Some(n) if n.get_type() == Some(NodeType::ElementNode) => n,
    _ => return Ok(()),
  };
  let children = element_nodes(&math_first);
  // The first element child of Math's first element should be the XMArray
  // (possibly after XMath wrapper)
  let array = if document::get_node_qname(&math_first) == pin!("ltx:XMath") {
    let xmath_children = element_nodes(&math_first);
    if xmath_children.len() != 1 {
      return Ok(());
    }
    xmath_children[0].clone()
  } else if children.is_empty() {
    math_first
  } else {
    return Ok(());
  };
  if document::get_node_qname(&array) != pin!("ltx:XMArray") {
    return Ok(());
  }
  if array.get_attribute("name").as_deref() != Some("aligned") {
    return Ok(());
  }

  // Unbind the Math node (we'll restructure the equation)
  let mut math_clone = maths[0].clone();
  math_clone.unlink_node();
  // The cells' copies, which the page shows, take its ids (a `\hypertarget` in a cell), the row's copy `.mf` ones, as in
  // `add_column_to_math_fork` (Perl L671-679 has it the other way round).
  document.unrecord_node_ids(&math_clone);

  // Rename equation → equationgroup
  let mut eqgroup = document.rename_node(equation.clone(), "ltx:equationgroup", false)?;
  // (its cells keep the empty Ord the `{aligned}` template set before them)
  if let Some(ord_cells) = array.get_attribute("_ord_cells") {
    eqgroup.set_attribute("_ord_cells", &ord_cells)?;
  }
  // `xml:id` is stored namespaced (local name "id"); `get_attribute("xml:id")`
  // always returns None (libxml `xmlGetProp` matches the literal name). Read it
  // via the XML namespace so the inner equations get the Perl `{id}X` suffix
  // instead of colliding under the group id.
  let eq_id = eqgroup.get_attribute_ns("id", XML_NS).unwrap_or_default();

  // For each XMRow in the array, create a new equation
  let rows: Vec<Node> = document.findnodes("ltx:XMRow", Some(&array));
  for row in rows {
    let mut eqn = document.open_element_at(&mut eqgroup, "ltx:equation", None, None)?;
    if !eq_id.is_empty() {
      let new_id = document.modify_id(format!("{eq_id}X"));
      document.set_attribute(&mut eqn, "xml:id", &new_id)?;
    }
    // the row's own tags (AMS-TeX's `\tag` in `$$\align … \endalign$$`, floated out of the row and tied to it by
    // amstex.rs `tie_floated_tags_to_row`, latexml_engine; 1012.3760)
    if let Some(mark) = row.get_attribute("_tags")
      && let Some(mut tags) = element_nodes(&eqgroup).into_iter().find(|c| {
        document::get_node_qname(c) == pin!("ltx:tags")
          && c.get_attribute("_tags").as_deref() == Some(&mark)
      })
    {
      tags.unlink_node();
      eqn.add_child(&mut tags)?;
    }
    let cells: Vec<Node> = document.findnodes("ltx:XMCell", Some(&row));
    let mut cell_iter = cells.into_iter();
    // Process cells in pairs (LHS, RHS)
    while let Some(cell) = cell_iter.next() {
      // Clear box_to_absorb before creating MathFork to prevent the main Math
      // from inheriting the aligned box (which would produce wrong tex).
      document.set_box_to_absorb(None);
      let (mut main, mut branch) = open_math_fork(document, &mut eqn)?;
      document.expire_box_to_absorb();
      // Process up to 2 cells
      for cell_node in [Some(cell), cell_iter.next()] {
        let Some(cn) = cell_node else { continue };
        let align = cn.get_attribute("align").unwrap_or_default();
        let mut td = document.open_element_at(&mut branch, "ltx:td", None, None)?;
        if !align.is_empty() {
          document.set_attribute(&mut td, "align", &align)?;
        }
        let cell_children = element_nodes(&cn);
        if !cell_children.is_empty() {
          // Perl: creates MathWhatsit(Digest(\displaystyle), cellbox) for proper reversion.
          // We don't have MathWhatsit in Rust, so we:
          // 1. Clear box_to_absorb to prevent inheriting the aligned box
          // 2. Synthesize tex attribute from the cell's box reversion
          let cell_tex = {
            let first_child = cn.get_first_child();
            let cell_box = first_child.as_ref().and_then(|c| document.get_node_box(c));
            if let Some(ref cb) = cell_box {
              match cb.untex() {
                Ok(t) => {
                  let t = t.trim().to_string();
                  // Cell tex may already include \displaystyle from alignment template
                  if t.starts_with("\\displaystyle") {
                    t
                  } else if t.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    format!("\\displaystyle {t}")
                  } else {
                    format!("\\displaystyle{t}")
                  }
                },
                Err(_) => String::new(),
              }
            } else {
              String::new()
            }
          };
          document.set_box_to_absorb(None);
          let mut imath = document.open_element_at(&mut td, "ltx:Math", None, None)?;
          if !cell_tex.is_empty() {
            // Pre-set tex to prevent afterClose from using wrong box reversion
            document.set_attribute(&mut imath, "tex", &cell_tex)?;
          }
          let mut xmath = document.open_element_at(&mut imath, "ltx:XMath", None, None)?;
          document.append_clone(&mut xmath, cell_children.clone())?;
          document.close_element_at(&mut xmath)?;
          document.close_element_at(&mut imath)?;
          document.expire_box_to_absorb();
          // Perl L657-671: $stuff = $cell->firstChild, then
          // map { $main->firstChild->appendChild($_) } map { $_->childNodes } @cells
          // This flattens by taking the CHILDREN of each cell's first child,
          // not the first child itself. We clone into main XMath.
          //
          // NOTE: Perl MOVES (appendChild) these originals, keeping their ids;
          // we clone. Switching to a move does NOT fix the dangling `\Pr`
          // content refs (witness 2311.01600) — verified: the subsequent math
          // parse re-ids the content branch from the INNER-equation-derived
          // main Math id (`<group>X.m1`) regardless, so the refs minted against
          // `<group>.m1.*` still strand. Closing it needs the multi-part
          // structural change (main Math id derived from the GROUP not the X
          // equation + parse-time id preservation), per
          // docs/archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md §3c. Left as clone (no behaviour
          // change) until that dedicated effort.
          if let Some(mut mx) = document
            .findnodes("ltx:XMath", Some(&main))
            .into_iter()
            .next()
          {
            // Get the first element child of the cell, then clone ITS children
            if let Some(stuff) = cn.get_first_element_child() {
              let stuff_children: Vec<Node> = stuff
                .get_child_nodes()
                .into_iter()
                .filter(|n| n.get_type() == Some(NodeType::ElementNode))
                .collect();
              if !stuff_children.is_empty() {
                assign_value("ID_SUFFIX", Stored::String(pin!(".mf")), None);
                document.append_clone(&mut mx, stuff_children)?;
                assign_value("ID_SUFFIX", Stored::None, None);
              }
            }
          }
        }
        document.close_element_at(&mut td)?;
      }
      close_math_fork(document, &mut eqn, &mut main, &mut branch)?;
    }
    document.close_element_at(&mut eqn)?;
  }

  Ok(())
}

/// The commands before an argument's opening brace, as a `#1#{` macro reads them (`\tag`, amsmath.sty:2777); without a
/// brace after them nothing is read.
fn read_commands_before_brace() -> Result<Option<Tokens>> {
  let mut before = Vec::new();
  while let Some(token) = read_token()? {
    let brace = token.get_catcode() == Catcode::BEGIN;
    if brace || !matches!(token.get_catcode(), Catcode::CS | Catcode::SPACE) {
      unread_one(token);
      if brace && before.iter().any(|t: &Token| !t.defined_as(&T_SPACE!())) {
        return Ok(Some(Tokens::new(before)));
      }
      break;
    }
    before.push(token);
  }
  unread(Tokens::new(before));
  Ok(None)
}

/// Perl #2835 `amsShove`: record a per-row alignment override for the current
/// multline row. `\shoveleft`/`\shoveright` set (currentRowNumber-1) => dir in
/// the global `AMS_SHOVE_ROWS` map, which the enclosing multline layers on top
/// of its base rule (so a shove wins). Perl mutates the `MULTIROW_ALIGNMENT_RULE`
/// hashref in place; Rust keeps the base rule in whatsit properties (set in
/// afterDigest, unreachable mid-body), so the shoves ride a separate global
/// state map instead. Only fires inside a `multline`/`multlined` alignment
/// (Perl's `name =~ /^multline/`), so shoves in align/gather are ignored.
fn ams_shove(shove_dir: &str) {
  use latexml_core::{
    digested::DigestedData,
    state::{assign_value, lookup_alignment, lookup_value},
  };
  let Some(alignment) = lookup_alignment() else {
    return;
  };
  let DigestedData::Alignment(cell) = alignment.data() else {
    return;
  };
  let row = {
    let cell = cell.borrow();
    match cell.get_name() {
      Some(name) if name.starts_with("multline") => cell.current_row_number().saturating_sub(1),
      _ => return,
    }
  };
  let mut map = match lookup_value("AMS_SHOVE_ROWS") {
    Some(Stored::HashString(m)) => m,
    _ => HashMap::default(),
  };
  map.insert(row.to_string(), shove_dir.to_string());
  assign_value(
    "AMS_SHOVE_ROWS",
    Stored::HashString(map),
    Some(Scope::Global),
  );
}

/// Read and clear the `\shove*` row overrides accumulated during the current
/// multline body, as `(row, dir)` pairs to append to the base alignment rule.
/// Called from the multline constructors' afterDigest (here and mathtools'
/// `\@@multlined`) to snapshot the shoves onto the whatsit.
pub(crate) fn take_ams_shove_rows() -> Vec<(String, String)> {
  use latexml_core::state::{assign_value, lookup_value};
  match lookup_value("AMS_SHOVE_ROWS") {
    Some(Stored::HashString(m)) if !m.is_empty() => {
      assign_value(
        "AMS_SHOVE_ROWS",
        Stored::HashString(HashMap::default()),
        Some(Scope::Global),
      );
      m.into_iter().collect()
    },
    _ => Vec::new(),
  }
}

/// Extract the alignment rule from whatsit properties.
/// Perl stores as hash {0 => 'left', -1 => 'right', default => ...}
/// Rust stores as individual properties: MULTIROW_ALIGNMENT_RULE_0, MULTIROW_ALIGNMENT_RULE_LAST,
/// etc.
pub fn get_multirow_alignment_rule(whatsit: &Whatsit) -> Vec<(String, String)> {
  // Perl applies `default` to every row first, then the remaining keys in
  // `sort` order: string-sorted, `-1` (last) precedes `0`, so the first-row
  // rule is applied LAST and wins when they collide on a single-row multline
  // (rearrangeAMSMultirow, amsmath.sty.ltxml). Emit DEFAULT, LAST, 0 to match.
  let mut rules = Vec::new();
  if let Some(val) = whatsit.get_property("MULTIROW_ALIGNMENT_RULE_DEFAULT")
    && let Stored::String(s) = &*val
  {
    rules.push(("default".to_string(), to_string(*s)));
  }
  if let Some(val) = whatsit.get_property("MULTIROW_ALIGNMENT_RULE_LAST")
    && let Stored::String(s) = &*val
  {
    rules.push(("last".to_string(), to_string(*s)));
  }
  if let Some(val) = whatsit.get_property("MULTIROW_ALIGNMENT_RULE_0")
    && let Stored::String(s) = &*val
  {
    rules.push(("0".to_string(), to_string(*s)));
  }
  // #2835 \shove* per-row overrides, applied LAST so they win over the base
  // rule (Perl mutates the same MULTIROW_ALIGNMENT_RULE hash in place).
  if let Some(val) = whatsit.get_property("MULTIROW_SHOVE_ROWS")
    && let Stored::HashString(m) = &*val
  {
    for (row, dir) in m.iter() {
      rules.push((row.clone(), dir.clone()));
    }
  }
  rules
}

/// Perl: extractXMArrayCells (amsmath.sty.ltxml L165-197)
/// Extracts all math content from XMArray/XMRow/XMCell hierarchy, flattened.
/// Strips leading/trailing XMHint, deduplicates operators at row boundaries.
fn extract_xm_array_cells(array: &Node) -> Vec<Node> {
  use latexml_core::common::xml::element_nodes;
  let xmhint_sym = pin!("ltx:XMHint");
  let xmtok_sym = pin!("ltx:XMTok");
  let mut contents: Vec<Node> = Vec::new();
  let rows = element_nodes(array);
  for row in rows.iter() {
    let cells = element_nodes(row);
    for cell in cells.iter() {
      // XMCell should contain content directly (or via XMArg in some cases)
      let cell_children = element_nodes(cell);
      if cell_children.is_empty() {
        continue;
      }
      // Check if first child is an XMArg wrapper
      let arg_nodes: Vec<Node> = {
        let first = &cell_children[0];
        let qname = document::get_node_qname(first);
        if qname == pin!("ltx:XMArg") {
          element_nodes(first)
        } else {
          cell_children
        }
      };

      let mut nodes = arg_nodes;
      if nodes.is_empty() {
        continue;
      }

      // Strip leading & trailing XMHints (Perl L180-183): "only for positioning", they
      // interfere with the whole's interpretation. They stay in the cell, whose own parse
      // turns them into padding (MathParser.pm filter_hints); moving their width onto a
      // neighbour here too counted the space twice.
      if document::get_node_qname(&nodes[0]) == xmhint_sym {
        nodes.remove(0);
      }
      if nodes
        .last()
        .is_some_and(|last| document::get_node_qname(last) == xmhint_sym)
      {
        nodes.pop();
      }

      // Deduplicate operators at row boundaries
      if let Some(prev) = contents.last()
        && let Some(next) = nodes.first()
      {
        let prev_qname = document::get_node_qname(prev);
        let next_qname = document::get_node_qname(next);
        if prev_qname == xmtok_sym && next_qname == xmtok_sym {
          let prev_role = prev.get_attribute("role").unwrap_or_default();
          let next_role = next.get_attribute("role").unwrap_or_default();
          let prev_meaning = prev.get_attribute("meaning").unwrap_or_default();
          let next_meaning = next.get_attribute("meaning").unwrap_or_default();
          if prev_role == next_role
            && prev_meaning == next_meaning
            && matches!(prev_role.as_str(), "ADDOP" | "MULOP" | "RELOP")
          {
            contents.pop(); // Remove duplicate
          }
        }
      }
      contents.extend(nodes);
    }
  }
  contents
}

/// One item of a split's content branch, as Perl `createXMRefs` makes it (Package.pm:1544-1570):
/// a reference to a cell's node (by its id, or — for a cell node that is itself an XMRef — by
/// that ref's own `idref`/`_xmkey`, never a ref to a ref), or a copy of an ephemeral XMHint
/// (its attributes, without the id).
enum SplitContent {
  Ref {
    idref: Option<String>,
    xmkey: Option<String>,
  },
  Hint(HashMap<String, String>),
}

/// Perl: rearrangeAMSSplit (amsmath.sty.ltxml L364-373)
/// Wraps XMArray in XMDual(XMWrap(refs), XMArray).
/// The XMWrap content is a flat list of all cells, which the math parser
/// will then parse as a regular expression.
fn rearrange_ams_split(document: &mut Document, mut array: Node) -> Result<()> {
  let array_qname_sym = document::get_node_qname(&array);
  if !with(array_qname_sym, |s| s.ends_with("XMArray")) {
    return Ok(());
  }
  let mut cells = extract_xm_array_cells(&array);
  if cells.is_empty() {
    return Ok(());
  }

  // Perl `createXMRefs` (Package.pm:1544-1561) over the cells: an inner XMHint is
  // "ephemeral", so the content branch gets a copy of it without its id, whose width the
  // content parse's filter_hints turns into padding on the preceding XMRef (or a PUNCT at a
  // \quad); every other node is referred to by its xml:id. The presentation hint stays in
  // its cell. Moving the hint's width onto the next token as `lpadding` (Rust-only) doubled
  // `\,` before a split/gathered row's differential `d` (arXiv 2605.01547, 2605.19037,
  // 2605.00862; golden
  // tests/parse/integrals_and_differentials.tex#gathered_row_keeps_its_differential).
  let xmhint_sym = pin!("ltx:XMHint");
  let xmref_sym = pin!("ltx:XMRef");
  let mut refs: Vec<SplitContent> = Vec::new();
  for node in cells.iter_mut() {
    if document::get_node_qname(node) == xmref_sym {
      refs.push(SplitContent::Ref {
        idref: node.get_attribute("idref"),
        xmkey: node.get_attribute("_xmkey"),
      });
      continue;
    }
    if document::get_node_qname(node) == xmhint_sym {
      let attrs: HashMap<String, String> = node
        .get_attributes()
        .into_iter()
        .filter(|(key, _)| key != "id" && key != "xml:id")
        .collect();
      refs.push(SplitContent::Hint(attrs));
      continue;
    }
    // Generate xml:id if needed
    if !node.has_attribute_ns("id", XML_NS) {
      document.generate_id(node, "")?;
    }
    if let Some(id) = node
      .get_attribute_ns("id", XML_NS)
      .or_else(|| node.get_attribute("xml:id"))
    {
      refs.push(SplitContent::Ref { idref: Some(id), xmkey: None });
    }
  }

  // Build XMDual in-place:
  // 1. Get parent of XMArray
  // 2. Create XMDual at parent, before array
  // 3. Create XMWrap inside XMDual with XMRef children
  // 4. Move array into XMDual
  if let Some(mut parent) = array.get_parent() {
    let mut xm_dual = document.open_element_at(&mut parent, "ltx:XMDual", None, None)?;
    // Move XMDual before the array
    array.add_prev_sibling(&mut xm_dual).ok();

    // Create XMWrap inside XMDual
    let mut wrap_attrs: HashMap<String, String> = HashMap::default();
    wrap_attrs.insert("rule".to_string(), "Anything,".to_string());
    let mut xm_wrap =
      document.open_element_at(&mut xm_dual, "ltx:XMWrap", Some(wrap_attrs), None)?;
    // Add XMRef children. Tag each with `_split_ref="1"` so a later
    // sweep (Document::prune_dangling_split_xmrefs in finalize) can
    // remove THIS set of refs if their targets vanished after the
    // math parser absorbed the corresponding cells — without
    // touching XMRefs from other provenance (e.g. base_xmath
    // \lx@dual or renamed-id `S<N>.E<M>.m1.Xa`-style cases the
    // declare_test fixture exercises).
    for item in refs {
      let mut child = match item {
        SplitContent::Ref { idref, xmkey } => {
          let mut ref_attrs: HashMap<String, String> = HashMap::default();
          if let Some(idref) = idref {
            ref_attrs.insert("idref".to_string(), idref);
          }
          if let Some(xmkey) = xmkey {
            ref_attrs.insert("_xmkey".to_string(), xmkey);
          }
          ref_attrs.insert("_split_ref".to_string(), "1".to_string());
          document.open_element_at(&mut xm_wrap, "ltx:XMRef", Some(ref_attrs), None)?
        },
        SplitContent::Hint(attrs) => {
          document.open_element_at(&mut xm_wrap, "ltx:XMHint", Some(attrs), None)?
        },
      };
      document.close_element_at(&mut child)?;
    }
    document.close_element_at(&mut xm_wrap)?;

    // Move XMArray into XMDual
    array.unlink_node();
    xm_dual.add_child(&mut array)?;

    document.close_element_at(&mut xm_dual)?;
  }

  Ok(())
}

/// Perl: rearrangeAMSMultirow (amsmath.sty.ltxml L286-307)
/// Like split, but also adjusts row alignment (first=left, last=right for multline).
pub fn rearrange_ams_multirow(
  document: &mut Document,
  array: Node,
  align_rules: &[(String, String)],
) -> Result<()> {
  use latexml_core::common::xml::element_nodes;
  let array_qname_sym = document::get_node_qname(&array);
  if !with(array_qname_sym, |s| s.ends_with("XMArray")) {
    return Ok(());
  }
  // Apply alignment rules to rows
  let rows = element_nodes(&array);
  let num_rows = rows.len();
  for (key, align_val) in align_rules {
    if key == "default" {
      // Apply default alignment to ALL rows
      for row in &rows {
        for mut cell in element_nodes(row) {
          cell.set_attribute("align", align_val).ok();
        }
      }
      continue;
    }
    let row_idx = if key == "last" {
      if num_rows > 0 {
        num_rows - 1
      } else {
        continue;
      }
    } else if let Ok(idx) = key.parse::<usize>() {
      idx
    } else {
      continue;
    };
    if row_idx < num_rows {
      let row = &rows[row_idx];
      let cells = element_nodes(row);
      for mut cell in cells {
        cell.set_attribute("align", align_val).ok();
      }
    }
  }

  // Now do the same XMDual wrapping as split
  rearrange_ams_split(document, array)
}

/// Whether an equation row with no content keeps its number: it is numbered and holds a `\label`, which binds to that
/// number, or its author tagged it (`\notag \\ \tag{29}`, the alignment's `_tagged` row,
/// [`TAGGED_ROW_ATTRIBUTE`]) — amsmath prints that row's number (Perl amsmath.sty.ltxml:483 "Numbered ones still show
/// in print out!!!", which removes it; OXIDIZED_DESIGN_DIVERGENCES #591, KNOWN_PERL_ERRORS #682; witness nlin0106009).
/// An auto-numbered empty row is removed, as in Perl.
fn empty_row_keeps_number(document: &mut Document, equation: &Node) -> bool {
  (equation.get_attribute("labels").is_some()
    || equation.get_attribute(TAGGED_ROW_ATTRIBUTE).is_some())
    && !document.findnodes("ltx:tags", Some(equation)).is_empty()
}

/// Perl: rearrangeAMSGather (amsmath.sty.ltxml L400-415)
/// Each equation row consists of single equation. Pull math content up past _Capture_.
pub fn rearrange_ams_gather(document: &mut Document, equationgroup: &mut Node) -> Result<()> {
  let equations: Vec<Node> = document.findnodes("ltx:equation", Some(equationgroup));
  for mut equation in equations {
    let cells: Vec<Node> = document.findnodes("ltx:_Capture_", Some(&equation));
    if cells.is_empty() {
      continue;
    }
    if intertext::hoist_intertext(document, &mut equation)? {
      continue;
    }
    if cells.len() == 1 && intertext::is_empty(&cells[0]) {
      // Empty row — remove it, unless it is numbered and holds a `\label`: amsmath numbers it all the same, the label
      // bound to that number (Perl amsmath.sty.ltxml:483 "Numbered ones still show in print out!!!"). The equation stays
      // with its number and label, its empty cell gone (63j; synthetic repro alignment/align_empty_labelled_row_keeps_number,
      // the shape of eqnarray's 1011.4399). An unnumbered one (align*, `\notag`) names no number and stays flagged.
      if empty_row_keeps_number(document, &equation) {
        cells[0].clone().unlink_node();
        continue;
      }
      equation.unlink_node();
      continue;
    }
    // (words alone, a `\multicolumn`'s, are a text in the equation)
    if cells.len() == 1 && cells[0].get_child_elements().is_empty() {
      document.wrap_nodes("ltx:text", cells[0].get_child_nodes())?;
    }
    // Unwrap _Capture_ elements, set Math mode to display
    let children: Vec<Node> = equation.get_child_elements();
    for child in children {
      let qname = document::get_node_qname(&child);
      if qname == pin!("ltx:_Capture_") {
        document.unwrap_nodes(child)?;
      }
    }
    // Set mode='display' on Math elements
    let maths: Vec<Node> = document.findnodes("ltx:Math", Some(&equation));
    for mut math in maths {
      document.set_attribute(&mut math, "mode", "display")?;
    }
  }
  Ok(())
}

/// Perl: rearrangeAMSAlign (amsmath.sty.ltxml L460-473)
/// Each equation row consists of pairs (LHS, =RHS); group accordingly.
pub fn rearrange_ams_align(document: &mut Document, equationgroup: &mut Node) -> Result<()> {
  use crate::engine::base_xmath::equationgroup_join_cols;
  let equations: Vec<Node> = document.findnodes("ltx:equation", Some(equationgroup));
  for mut equation in equations {
    let cells: Vec<Node> = document.findnodes("ltx:_Capture_", Some(&equation));
    if cells.is_empty() {
      continue;
    }
    if intertext::hoist_intertext(document, &mut equation)? {
      continue;
    }
    if cells.len() == 1 && intertext::is_empty(&cells[0]) {
      // (a numbered row holding only a `\label` or a `\tag` keeps its number, as in gather above)
      if empty_row_keeps_number(document, &equation) {
        cells[0].clone().unlink_node();
        continue;
      }
      equation.unlink_node();
      continue;
    }
    // Group every 2 columns into a MathFork
    equationgroup_join_cols(document, 2, &mut equation)?;
  }
  Ok(())
}

/// Whether the old form `cs` (`\matrix`, `\pmatrix`, `\cases`) ahead of the input is AMS-TeX's, `\matrix …\endmatrix`, and
/// not Plain TeX's `\matrix{…}`: its `\end<cs>`, also in an author's macro, comes before the formula or the group around it
/// closes; after a `{`, whose group then holds no `&` or row end (a first cell, `{\Cal H}^j&…`), before the next `cs` too.
/// The input is looked at, not read: an `&` here may be an outer table's.
fn old_form_ends_as_environment(cs: &Token) -> bool {
  let name = cs.to_string();
  let end = s!("\\end{}", name.trim_start_matches('\\'));
  let end_cs = T_CS!(&end);
  let opens = [
    "\\left",
    "\\begin",
    "\\bgroup",
    "\\begingroup",
    "\\(",
    "\\[",
  ]
  .map(|n| T_CS!(n));
  let closes = ["\\right", "\\end", "\\egroup", "\\endgroup", "\\)", "\\]"].map(|n| T_CS!(n));
  let row_ends = ["\\cr", "\\crcr", "\\\\"].map(|n| T_CS!(n));
  let mut upcoming = peek_upcoming_tokens(1_000, 48_000, 12_000)
    .skip_while(|t| t.get_catcode() == Catcode::SPACE)
    .peekable();
  let braced = upcoming
    .peek()
    .is_some_and(|t| t.get_catcode() == Catcode::BEGIN);
  let mut level = 0;
  let mut in_first_group = braced;
  for token in upcoming {
    let code = token.get_catcode();
    if code == Catcode::BEGIN || opens.contains(&token) {
      level += 1;
    } else if code == Catcode::END || closes.contains(&token) {
      level -= 1;
      in_first_group &= level > 0;
      if level < 0 {
        return false;
      }
    } else if level == 1 && in_first_group {
      if code == Catcode::ALIGN || row_ends.contains(&token) {
        return false;
      }
    } else if level == 0 {
      if token == end_cs || body_mentions(&token, &end) && !body_mentions(&token, &name) {
        return true;
      }
      if code == Catcode::MATH || braced && token == *cs {
        return false;
      }
    }
  }
  false
}

/// The matrix machinery of amsmath's binding (Perl amsmath.sty.ltxml:152-153 `\lx@ams@cr@binding`, :786-789
/// `\lx@ams@matrix`/`\lx@end@ams@matrix`, over Base_XMath's `\lx@ams@matrix@`): its matrix environments and the
/// `{subarray}` of [`define_ams_setstack_commands`] (amsmath's, and setstack's without amsmath).
pub fn define_ams_matrix_base() -> Result<()> {
  DefPrimitive!("\\lx@ams@cr@binding", {
    let_i(
      &T_CS!("\\\\"),
      &T_CS!("\\lx@alignment@newline@noskip"),
      None,
    );
  });
  DefMacro!(
    "\\lx@ams@matrix {}",
    "\\lx@gen@matrix@bindings{#1}\\lx@ams@cr@binding\\lx@ams@matrix@{#1}\\lx@begin@alignment"
  );
  DefMacro!(
    "\\lx@end@ams@matrix",
    "\\lx@end@alignment\\lx@end@gen@matrix"
  );
  Ok(())
}

/// The amsmath commands setstack.sty (VIK 1998, IOP's bundle) copies "thus avoiding the need to load the entire
/// amsmath.sty": `\overset`, `\underset`, `{subarray}`, `\substack`, `\sideset`, `\boxed`, `\dddot`, `\ddddot`,
/// `\leftroot`, `\uproot` and the optional-argument `\smash` (setstack.sty:34-116, the copy 0803.1550 ships).
/// amsmath's binding defines them here, and the `setstack` stand-in (latexml_contrib) with the same definitions
/// (1008.1543, 1306.6377, 2206.02651).
pub fn define_ams_setstack_commands() -> Result<()> {
  // Perl: amsmath.sty.ltxml Section 4.10 — Affixing symbols to other symbols
  DefConstructor!(
    "\\overset InScriptStyle {}",
    r###"<ltx:XMApp><ltx:XMWrap role='OVERACCENT'>#1</ltx:XMWrap><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>"###,
    // amsmath.sty:915-918 `\mathop{\kern\z@#2}\limits^{#1}` (`_{#1}`): as wide as the wider part, not their sum
    // (an `\xymatrix` column past 327.68pt overflows xy's cotangent step, 0810.1785).
    sizer => latexml_engine::tex_math::limits_sizer_of(2, Some(1), None)
  );
  DefConstructor!(
    "\\underset InScriptStyle {}",
    r###"<ltx:XMApp><ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>"###,
    sizer => latexml_engine::tex_math::limits_sizer_of(2, None, Some(1))
  );
  //======================================================================
  // Perl: amsmath.sty.ltxml lines 1170-1175 — subarray/substack. amsmath.sty:1059 declares `\substack` robust: at an
  // alignment cell's head the peek for `\omit` (tex.web §785, §791) stops at its `\protect`, so an `\xymatrix` cell's
  // `\\=\cr` stays inside the subarray (2508.07005; KNOWN_PERL_ERRORS #1351).
  // Its body is `\subarray{c}#1\endsubarray`, no environment, so an unclosed `\substack{…\substack}` takes
  // `\endsubarray` as its argument, as in TeX (2103.12878, 2111.06645).
  DefMacro!("\\substack{}", "\\subarray{c}#1\\endsubarray", robust => true);
  // amsmath.sty:1037 only tests the argument, `\ifx c#1`: whatever else it is, `\begin{subarray} \\ …`'s `\\` too
  // (1604.01835, 1710.02796), the rows are left-aligned.
  DefMacro!("\\subarray{}", sub[(align)] {
    let centred = align.unlist_ref().first().is_some_and(|t| *t == T_LETTER!("c"));
    let align = if centred { T_LETTER!("c") } else { T_LETTER!("l") };
    Tokens!(T_CS!("\\lx@ams@subarray"), T_BEGIN!(), align, T_END!())
  });
  DefMacro!(
    "\\lx@ams@subarray{}",
    "\\lx@ams@matrix{name=subarray,style=\\lx@math@scriptsize,datameaning=list,rowsep=0pt,alignment=#1,alignment-required=true,class=ltx_scriptstyle_array}"
  );
  DefMacro!("\\endsubarray", "\\lx@end@ams@matrix");

  //======================================================================
  // Section 7.2 \sideset command
  // Perl: amsmath.sty.ltxml L1183-1234
  DefConstructor!("\\sideset{}{}{}", sub[document, args, props] {
    sideset_construct(document, args, props)?;
  },
  properties => {
    Ok(stored_map!("scriptlevel" => get_script_level()))
  });

  // Perl: amsmath.sty.ltxml L882-896 — `robust => 1` keeps the mmode
  // dispatch frozen under \write/\edef (moving formulas in toc etc.).
  // amsmath.sty:399 `\boxed` is `\fbox{\m@th$\displaystyle#1$}`: its argument is a math TeX sets in a box of its own,
  // where an author's `$` ends that math and the next begins it again (`\boxed{$u$\mbox{-}$S$\mbox{-Artinian rings}}`,
  // u and S set as text; arXiv 2207.12569), so its argument is digested after tex_math.rs `\lx@math@in@hbox`, in math
  // and in text (`\boxed@text` is math too). The constructor's argument has no group of its own, so a semi-simple one
  // keeps the `$` meaning local without a boxing level (a script in the box keeps its `scriptpos`, math/sampler
  // `\boxed{x^2}`). Perl errs "Missing $ closing display math" at each such `$` (KNOWN_PERL_ERRORS #907). Guard
  // `perfect_kernel_batchint19::dollar_in_boxed_is_text`.
  DefMacro!(
    "\\boxed{}",
    "\\ifmmode\\boxed@math{\\begingroup\\lx@math@in@hbox #1\\endgroup}\\else\\boxed@text{\\begingroup\\lx@math@in@hbox #1\\endgroup}\\fi",
    robust => true
  );
  DefConstructor!("\\boxed@math{}",
    "<ltx:XMArg enclose='box'>#1</ltx:XMArg>",
    alias => "\\boxed");
  DefConstructor!("\\boxed@text{}",
    "<ltx:Math mode='display' framed='rectangle' framecolor='#framecolor' cssstyle='#cssstyle'>\
     <ltx:XMath>#1</ltx:XMath></ltx:Math>",
    mode => "math",
    bounded => true,
    properties => sub[_args] {
      Ok(framed_properties(FramedOptions { margin: Some(s!("\\fboxsep")), ..FramedOptions::default() }))
    },
    before_digest => { Let!("\\\\", "\\lx@newline"); },
    alias => "\\boxed");

  // Section 4.5: Additional math accents (triple/quadruple dots)
  DefMath!("\\dddot{}", "\u{02D9}\u{02D9}\u{02D9}",
    operator_role => "OVERACCENT", reversion => "\\dddot{#1}",
    sizer => latexml_engine::tex_math::dots_over_sizer(3));
  DefMath!("\\ddddot{}", "\u{02D9}\u{02D9}\u{02D9}\u{02D9}",
    operator_role => "OVERACCENT", reversion => "\\ddddot{#1}",
    sizer => latexml_engine::tex_math::dots_over_sizer(4));

  // Section 4.6: Root adjustment (no-ops — cosmetic only)
  def_macro_noop("\\leftroot{}")?;
  def_macro_noop("\\uproot{}")?;

  // Section 4.13: Smash with optional direction (pass through body)
  DefConstructor!("\\smash[]{}", "#2",
  properties => sub[args] {
    let sides = args[0].as_ref().map_or_else(|| s!("tb"), |sides| sides.to_string());
    smash_properties(args[1].as_ref(), sides.contains('t'), sides.contains('b'))
  });
  Ok(())
}

/// Perl: \sideset constructor body (amsmath.sty.ltxml L1183-1225)
fn sideset_construct(
  document: &mut Document,
  args: &[Option<Digested>],
  props: &SymHashMap<Stored>,
) -> Result<()> {
  use latexml_core::token::Catcode;

  use crate::engine::tex_math::is_script;

  let pre = args.first().and_then(|a| a.as_ref());
  let post = args.get(1).and_then(|a| a.as_ref());
  let base = args.get(2).and_then(|a| a.as_ref());

  // Perl: Insert non-scripts from pre as XMWrap BEFORE the base
  if let Some(pre_arg) = pre {
    for item in pre_arg.unlist() {
      if is_script(&item).is_none() && !item.is_empty().unwrap_or(true) {
        document.open_element("ltx:XMWrap", None, None)?;
        document.absorb(&item, None)?;
        document.close_element("ltx:XMWrap")?;
      }
    }
  }

  // Insert the base in XMArg
  document.open_element("ltx:XMArg", None, None)?;
  if let Some(b) = base {
    document.absorb(b, None)?;
  }
  let node_opt = document.close_element("ltx:XMArg")?;
  let mut node = node_opt.unwrap_or_else(|| document.get_node().clone());

  // Get scriptpos prefix from base
  let opx = node
    .get_first_element_child()
    .and_then(|ch| ch.get_attribute("scriptpos"))
    .map(|sp| {
      let prefix: String = sp.chars().take_while(|c| !c.is_ascii_digit()).collect();
      if prefix.is_empty() {
        "post".to_string()
      } else {
        prefix
      }
    })
    .unwrap_or_else(|| "post".to_string());

  let level0 = props
    .get("scriptlevel")
    .map(|v| v.to_string().parse::<usize>().unwrap_or(0))
    .unwrap_or(0);
  let mut level = level0;

  // Process pre-scripts in reverse
  if let Some(pre_arg) = pre {
    // Reverse the token Vec in-place instead of into_iter().rev().collect()
    // which would allocate a second Vec.
    let mut items = pre_arg.unlist();
    items.reverse();
    for item in items {
      if let Some(scriptop) = is_script(&item) {
        let y = if scriptop.1 == Catcode::SUPER {
          "SUPERSCRIPTOP"
        } else {
          "SUBSCRIPTOP"
        };
        node = sideset_wrap_impl(document, node, "pre", y, level, &item)?;
        if scriptop.0 == "FLOATING" {
          level += 1;
        }
      }
    }
  }

  // Process post-scripts; save non-scripts for insertion after
  let mut after: Vec<Digested> = Vec::new();
  if let Some(post_arg) = post {
    for item in post_arg.unlist() {
      if let Some(scriptop) = is_script(&item) {
        if scriptop.0 == "FLOATING" {
          level += 1;
        }
        let y = if scriptop.1 == Catcode::SUPER {
          "SUPERSCRIPTOP"
        } else {
          "SUBSCRIPTOP"
        };
        node = sideset_wrap_impl(document, node, "post", y, level, &item)?;
      } else if !item.is_empty().unwrap_or(true) {
        after.push(item);
      }
    }
  }

  // Set scriptpos on the final node
  if !opx.is_empty() {
    document.set_attribute(&mut node, "scriptpos", &format!("{opx}{level0}"))?;
  }

  // Perl: Insert non-script garbage from post AFTER the sideset structure
  for nonscript in &after {
    document.open_element("ltx:XMWrap", None, None)?;
    document.absorb(nonscript, None)?;
    document.close_element("ltx:XMWrap")?;
  }
  Ok(())
}

/// Perl: sidesetWrap (amsmath.sty.ltxml L1227-1234)
/// Uses Document's stack-based API (openElement/closeElement) matching Perl.
fn sideset_wrap_impl(
  document: &mut Document,
  inner: Node,
  x: &str,
  y: &str,
  level: usize,
  script: &Digested,
) -> Result<Node> {
  use latexml_core::digested::DigestedData;

  let scriptpos = format!("{x}{level}");
  // Perl: $document->openElement('ltx:XMApp')
  document.open_element("ltx:XMApp", None, None)?;
  // Perl: $document->insertElement('ltx:XMTok', undef, role => ..., scriptpos => ...)
  let mut tok_attrs: HashMap<String, String> = HashMap::default();
  tok_attrs.insert("role".to_string(), y.to_string());
  tok_attrs.insert("scriptpos".to_string(), scriptpos);
  document.open_element("ltx:XMTok", Some(tok_attrs), None)?;
  document.close_element("ltx:XMTok")?;
  // Perl: $new->appendChild($node) — move existing node into current element (XMApp)
  // Use append_tree to properly recreate the node tree (avoids libxml DOM corruption
  // from unlink_node + add_child on detached nodes).
  let inner_children = vec![inner.clone()];
  let mut current = document.get_node().clone();
  document.append_tree(&mut current, inner_children)?;
  // Perl moves the node, so no box changes hands: the copy's box stays in the
  // aligned cell's, whose reversion is its `tex` (`\sideset` in `aligned`).
  document.remove_node_keeping_box(inner);
  // Perl: $document->insertElement('ltx:XMWrap', $script->getArg(1))
  document.open_element("ltx:XMWrap", None, None)?;
  if let DigestedData::Whatsit(w) = script.data()
    && let Some(arg) = w.borrow().get_arg(1)
  {
    document.absorb(arg, None)?;
  }
  document.close_element("ltx:XMWrap")?;
  // Perl: $document->closeElement('ltx:XMApp')
  let closed = document.close_element("ltx:XMApp")?;
  Ok(closed.unwrap_or_else(|| document.get_node().clone()))
}

// Additional amsmath definitions are added inline in the LoadDefinitions block above.

/// amsmath for a binding whose original file does not load it — spie.cls (TeX Live's; spieman.cls), the old
/// ws-procs9x6.cls and ws-ijmpb.cls copies, Scientific Word 2.5's tcilatex.tex, OmniBus's autoload, the old aa.cls —
/// so that a paper using amsmath's commands without loading it still gets them (`original_loads`: the original does
/// load it, as the paper's copy reads, [`crate::shipped_class::shipped_copy_loads`]; then this is the plain load), with
/// the `options` the original passes to it (imsart.cls:84-118 `\PassOptionsToPackage{leqno}{amsmath}`).
/// In pdflatex amsmath is not loaded there: a `\pmatrix{…}`, `\matrix{…}` or `\cases{…}` is Plain TeX's, with no
/// "Old form `\pmatrix'" error (amsmath.sty:1077-1090 `\matrix@check`), and `\@ifpackageloaded{amsmath}` is false
/// (0805.4522 tcilatex, 1003.3524 spie, nucl-th0206027 ws-procs9x6, quant-ph0607049 ws-ijmpb: no error in pdflatex).
/// So the old-form error is off ([`amsmath_loaded_beyond_original`]) until the real amsmath.sty loads: the document's
/// own `\usepackage{amsmath}`, a raw class or package that loads it (ptptex.cls:362 `\if@ams`; a copy's own load, read
/// as the stand-in's copy, `binding::author_files`), or a binding whose original does (mathtools, physics). That
/// load runs the binding again, its `\matrix@error` the error again, as Perl's aa.cls.ltxml:57 reload does for aa. A
/// second such binding finds amsmath's definitions in force and loads nothing. Guards
/// `perfect_kernel_batch77q::{old_form_matrix_is_plain_tex_where_amsmath_is_not_loaded,
/// old_form_matrix_errs_once_the_document_loads_amsmath}`.
pub fn require_amsmath_beyond_original(original_loads: bool, options: &[&str]) -> Result<()> {
  // A file whose original does load amsmath after an earlier beyond-original load is the real load: it runs the
  // binding again (spie.cls, then a Scientific Word 5.x tcilatex.tex copy with `\RequirePackage{amsmath}`).
  if load_recorded("amsmath.sty") || (!original_loads && lookup_bool("amsmath.sty:beyond_original"))
  {
    return Ok(());
  }
  let not_loaded_before = amsmath_packages_not_loaded();
  require_package("amsmath", RequireOptions {
    options: options.iter().map(|option| option.to_string()).collect(),
    ..RequireOptions::default()
  })?;
  if !original_loads {
    amsmath_loaded_beyond_original(&not_loaded_before);
  }
  Ok(())
}

/// The packages amsmath.sty loads (:126-128 amstext, amsbsy, amsopn; each of them amsgen), as its binding does.
const AMSMATH_PACKAGES: [&str; 4] = ["amstext.sty", "amsbsy.sty", "amsopn.sty", "amsgen.sty"];

/// Load one of amsmath's packages (`AMSMATH_PACKAGES`: `name` amsgen, amstext, amsbsy or amsopn) for a binding whose
/// original file does not load it — amsthm's amsgen (amsthm.sty loads nothing), llncs's amsbsy, xy's amstext: its
/// definitions stay in force, and it and the amsgen it loaded count as not loaded unless they were before
/// ([`amsmath_loaded_beyond_original`]), so tcilatex.tex's `\@ifpackageloaded{amsgen}` guard reads what TeX loaded
/// (guard `perfect_kernel_batchtcilatexams::tcilatex_after_binding_loaded_ams_package_keeps_section`).
pub fn require_ams_package_beyond_original(name: &str) -> Result<()> {
  let not_loaded_before = amsmath_packages_not_loaded();
  require_package(name, RequireOptions::default())?;
  for file in not_loaded_before {
    mark_unloaded(file);
  }
  Ok(())
}

/// Which of the packages amsmath loads (`AMSMATH_PACKAGES`) are not loaded now: those an amsmath loaded beyond its
/// original will load, which TeX did not ([`amsmath_loaded_beyond_original`]).
pub fn amsmath_packages_not_loaded() -> Vec<&'static str> {
  AMSMATH_PACKAGES
    .into_iter()
    .filter(|file| !load_recorded(file) && !file_loaded(file))
    .collect()
}

/// The state after amsmath's binding was loaded where the original file does not load amsmath
/// ([`require_amsmath_beyond_original`]; aa.cls's aa_support): amsmath's definitions stay in force, its old-form
/// error is off (`\matrix@error` gobbles the command), and amsmath counts as not loaded
/// ([`latexml_core::state::mark_unloaded`]), so the next request for it runs its binding again; so do the packages
/// it loaded that were not loaded before (`not_loaded_before`, [`amsmath_packages_not_loaded`]): TeX loaded none, so
/// `\@ifpackageloaded{amsgen}` is false (tcilatex.tex's guard; spie, then `\input{tcilatex}`) until a document's
/// own `\usepackage{amsbsy}` loads it, with no option clash.
pub fn amsmath_loaded_beyond_original(not_loaded_before: &[&str]) {
  let_i(
    &T_CS!("\\matrix@error"),
    &T_CS!("\\@gobble"),
    Some(Scope::Global),
  );
  mark_unloaded("amsmath.sty");
  for file in not_loaded_before {
    mark_unloaded(file);
  }
  assign_value("amsmath.sty:beyond_original", true, Some(Scope::Global));
}
