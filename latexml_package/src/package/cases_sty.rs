use crate::prelude::*;

/// Perl: cases.sty.ltxml — numcases and subnumcases environments
/// Perl: numcasesBindings($lhs) — creates 3-column alignment for numcases
fn numcases_bindings(lhs: Tokens) -> Result<()> {
  use latexml_core::alignment::cell::Cell;
  let col1 = Cell {
    before: Some(Tokens!(
      T_CS!("\\hfil"),
      T_MATH!(),
      T_CS!("\\lx@hidden@bgroup"),
      T_CS!("\\displaystyle")
    )),
    after: Some(Tokens!(T_CS!("\\lx@hidden@egroup"), T_MATH!())),
    ..Cell::default()
  };
  // cases.sty:228-233: `amsstyle` sets the right-hand side in `\textstyle` (`\numc@dispstyle`) and the explanation in
  // math (`\numc@expstyle` = `$`, the column `\numc@expstyle\quad ##\unskip\numc@expstyle`, :81).
  let amsstyle = lookup_bool("numcases_amsstyle");
  let rhs_style = if amsstyle {
    T_CS!("\\textstyle")
  } else {
    T_CS!("\\displaystyle")
  };
  let col2 = Cell {
    before: Some(Tokens!(T_MATH!(), T_CS!("\\lx@hidden@bgroup"), rhs_style)),
    after: Some(Tokens!(
      T_CS!("\\lx@hidden@egroup"),
      T_MATH!(),
      T_CS!("\\hfil")
    )),
    ..Cell::default()
  };
  let col3 = if amsstyle {
    Cell {
      before: Some(Tokens!(T_MATH!(), T_CS!("\\lx@hidden@bgroup"))),
      after: Some(Tokens!(
        T_CS!("\\lx@hidden@egroup"),
        T_MATH!(),
        T_CS!("\\hfil")
      )),
      ..Cell::default()
    }
  } else {
    Cell {
      before: Some(Tokens!(T_CS!("\\lx@hidden@bgroup"))),
      after: Some(Tokens!(T_CS!("\\lx@hidden@egroup"), T_CS!("\\hfil"))),
      ..Cell::default()
    }
  };
  use latexml_core::alignment::template::TemplateConfig;
  let mut template = Template::new(TemplateConfig::default());
  template.add_column(col1);
  template.add_column(col2);
  template.add_column(col3);

  let mut attrs = string_map! { "class" => "ltx_eqn_numcases" };
  // Perl (cases.sty.ltxml L82): colsep => LookupDimension('\arraycolsep')->multiply(2)
  // LookupDimension (lookup_dimension_cs), not lookup_register, so a `\def`-ized
  // `\arraycolsep` reads its body silently, matching Perl — lookup_register would
  // emit a spurious `expected:register` warning (same class as the eqnarray fix).
  let colsep_dim = lookup_dimension_cs("\\arraycolsep", false).unwrap_or_default();
  let doubled = Dimension::new(colsep_dim.value_of() * 2);
  attrs.insert(String::from("colsep"), doubled.to_attribute());
  // Perl (cases.sty.ltxml L83-85): \jot ≠ default → rowsep on the equationgroup.
  let cur_jot = lookup_dimension_cs("\\jot", false).unwrap_or_default();
  if cur_jot.value_of()
    != lookup_dimension_cs("\\lx@default@jot", false)
      .unwrap_or_default()
      .value_of()
  {
    attrs.insert(String::from("rowsep"), cur_jot.to_string());
  }

  // Not a display alignment: cases.sty:73-75 sets the `\halign` inside `\setbox\tw@\vbox\bgroup`, so material a
  // document's `\halign` macro typesets before it is kept (pdflatex prints it above the cases, no error).
  let numcases_properties = SymHashMap::default();
  let alignment = Alignment::new(AlignmentConfig {
    template:        Some(template),
    open_container:  Rc::new(move |document, mut props| {
      if let Ok(id_props) = ref_step_id("@equationgroup")
        && let Some(id) = id_props.get("id")
      {
        props.insert(String::from("xml:id"), id.to_string());
      }
      // Perl: %attributes has class => 'ltx_eqn_numcases' which overrides
      // the openContainer's default class. Use 'ltx_eqn_numcases' directly.
      props
        .entry(String::from("class"))
        .or_insert_with(|| String::from("ltx_eqn_numcases"));
      document
        .open_element("ltx:equationgroup", Some(props), None)
        .map(Some)
    }),
    close_container: Rc::new(|document| document.close_element("ltx:equationgroup")),
    open_row:        Rc::new(|document, mut props| {
      if let Some(Stored::HashStored(eq_props)) = remove_value("EQUATIONROW_PROPS")
        && let Some(id) = eq_props.get("id")
      {
        props.insert(String::from("xml:id"), Stored::from(id.to_string()));
      }
      let tags_digested = props.remove("tags");
      let str_props: HashMap<String, String> =
        props.into_iter().map(|(k, v)| (k, v.to_string())).collect();
      document.open_element("ltx:equation", Some(str_props), None)?;
      if let Some(Stored::Digested(d)) = tags_digested {
        document.absorb(&d, None)?;
      }
      Ok(())
    }),
    close_row:       Rc::new(|document| document.close_element("ltx:equation")),
    open_column:     Rc::new(|document, props| {
      document
        .open_element("ltx:_Capture_", Some(props), None)
        .map(Some)
    }),
    close_column:    Rc::new(|document| document.close_element("ltx:_Capture_")),
    is_math:         true,
    properties:      numcases_properties,
    xml_attributes:  attrs,
  });
  assign_alignment(alignment, None);
  let_i(&T_MATH!(), &T_CS!("\\lx@dollar@in@mathmode"), None);
  // cases.sty sets the left-hand side once, in `\box\z@`, before its `\let\\\@eqncr` (cases.sty:73): a `\\` in it
  // keeps its outer meaning and ends no row. We repeat it in each row, so `\lx@numcases@inlhs` marks the first cell as
  // the left-hand side (a local flag, gone with the cell's group) and `\@numcases@newline` there is the outer `\\`
  // (`\begin{numcases}{M_0=0\Rightarrow \\}`, 2202.06960: each row's left-hand side ended the row and re-inserted
  // itself — the loop detector's Fatal, then an out-of-memory one). The mark goes before the left-hand side, where no
  // argument it leaves open can take it (`\begin{numcases}` with no `{…}`: `#1` = `\mathrm`, 2412.05950).
  let_i(&T_CS!("\\lx@numcases@outer@cr"), &T_CS!("\\\\"), None);
  let mut lhs_expansion = vec![T_CS!("\\lx@numcases@inlhs")];
  lhs_expansion.extend(lhs.unlist());
  lhs_expansion.push(T_ALIGN!());
  def_macro(
    T_CS!("\\@numcases@LHS"),
    None,
    Tokens::new(lhs_expansion),
    None,
  )?;
  Let!("\\\\", "\\@numcases@newline");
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
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  // cases.sty:214-261's options (Perl cases.sty.ltxml declares none). `amsstyle` makes the explanation column math
  // (`numcases_bindings`): `\text{in } [0,T] \times \Omega^\epsilon` there is a formula (2508.08751; KNOWN_PERL_ERRORS #890).
  // The others are layout (`subnum`'s sub-numbering is `{subnumcases}`'s, `casesstyle`/`cases` restyle `{cases}`).
  DeclareOption!("amsstyle", { assign_value("numcases_amsstyle", true, Some(Scope::Global)); });
  for option in ["subnum", "fleqn", "leqno", "casesstyle", "cases"] {
    DeclareOption!(option, None);
  }
  ProcessOptions!();
  DefPrimitive!("\\@numcases@bindings{}", sub[(lhs)] {
    engine::latex_constructs::set_ams_display_flag();
    numcases_bindings(lhs)?;
  });

  // Perl cases.sty.ltxml L41/L44/L51/L54 all carry `locked => 1`: the
  // raw cases.sty is loaded alongside our binding for layout fidelity
  // and tries to redefine \numcases / \endnumcases / \subnumcases /
  // \endsubnumcases over our alignment trampolines. The lock keeps
  // our versions in place.
  def_macro_environment("numcases", "{}",
    "\\@numcases@bindings{#1}\\@@numcases\\@equationgroup@numbering{numbered=1,preset=1,deferretract=1,grouped=1,aligned=1}\\lx@begin@alignment\\@numcases@LHS",
    "\\lx@end@alignment\\end@numcases", true)?;

  def_macro_environment("subnumcases", "{}",
    "\\@numcases@bindings{#1}\\lx@numcases@subnumbering@begin\\@@numcases\\@equationgroup@numbering{numbered=1,preset=1,deferretract=1,grouped=1,aligned=1}\\lx@begin@alignment\\@numcases@LHS",
    "\\lx@end@alignment\\end@numcases\\lx@numcases@subnumbering@end", true)?;

  // Sub-numbering: step parent equation, save counter, reset, redefine \theequation
  // Perl: cases.sty.ltxml L57-64
  DefPrimitive!("\\lx@numcases@subnumbering@begin", sub[_args] {
    use latexml_core::binding::counter::dialect::reset_counter;
    use latexml_core::mouth;
    // Step the equation counter and get properties (id, refnum)
    let eqn_props = ref_step_counter_by_meaning("equation")?;
    // Expand \theequation to get the parent equation number text (e.g. "3"), `\protect` unexpandable as
    // cases.sty:166-169 sets it around its `\edef\themainequation`: a raw class's size command in it loops otherwise
    let eqnum_toks = with_unexpandable_protect(|| do_expand(T_CS!("\\theequation")))?;
    let eqnum_str = eqnum_toks.to_string();
    // Save current equation counter value
    let saved = lookup_register("\\c@equation", Vec::new())?.map_or(0, |rv| {
      match rv {
        RegisterValue::Number(n) => n.0,
        _ => 0,
      }
    });
    assign_value("SAVED_EQUATION_NUMBER", Stored::Number(Number::new(saved)), Some(Scope::Global));
    // Reset equation counter to 0 for sub-lettering
    reset_counter(&T_OTHER!("equation"))?;
    // Redefine \theequation to parent_number + \alph{equation} (e.g. "3a", "3b")
    let new_theequation = format!("{}\\alph{{equation}}", eqnum_str);
    def_macro(T_CS!("\\theequation"), None, mouth::tokenize_internal(TeXString::assembled(new_theequation)), None)?;
    // Redefine \theequation@ID for xml:id generation (e.g. "S0.E3.\@equation@ID")
    let id_str = eqn_props.iter().find_map(|(k, v)| {
      if with(*k, |ks| ks == "id") { Some(v.to_string()) } else { None }
    }).unwrap_or_default();
    if !id_str.is_empty() {
      let new_id_macro = format!("{}.\\@equation@ID", id_str);
      def_macro(T_CS!("\\theequation@ID"), None, mouth::tokenize_internal(TeXString::assembled(new_id_macro)), None)?;
    }
  });
  DefPrimitive!("\\lx@numcases@subnumbering@end", sub[_args] {
    // Restore saved equation counter
    if let Some(Stored::Number(n)) = lookup_value("SAVED_EQUATION_NUMBER") {
      let _ = assign_register("\\c@equation", RegisterValue::Number(n), Some(Scope::Global), Vec::new());
    }
  });

  // Perl cases.sty.ltxml:111 `DefMacro('\@numcases@newline[]', …)` reads the `[` test as an ordinary argument, so a
  // row whose first cell is empty (`\\` + newline + `& $x$`) gave its `&` to the alignment before the row ended
  // ("\lx@hidden@egroup Attempt to close a group that switched to mode math"). cases.sty:73 `\let\\\@eqncr`, whose
  // `{\ifnum0=`}\fi` keeps the row's tabs from the `*`/`[` test (latex.ltx:15776-15777): read as
  // `\lx@alignment@newline` reads it, then the left-hand side (KNOWN_PERL_ERRORS #1154; 2510.01717, 1709.02454).
  DefMacro!("\\@numcases@newline", {
    if lookup_bool("numcases_in_lhs") {
      Tokens!(T_CS!("\\lx@numcases@outer@cr"))
    } else {
      engine::tex_tables::alignment_newline_then(true, &[T_CS!("\\@numcases@LHS")])?
    }
  });
  DefPrimitive!("\\lx@numcases@inlhs", { assign_value("numcases_in_lhs", true, None); });
  DefMacro!("\\@numcases@cr", "\\lx@alignment@cr\\@numcases@LHS");

  DefConstructor!("\\@@numcases SkipSpaces DigestedBody", "#1",
    before_digest => sub { bgroup(); },
    after_construct => sub[document, _whatsit] {
      let node = document.get_node();
      if let Some(equationgroup) = node.get_last_child() {
        rearrange_numcases(document, &equationgroup)?;
      }
    });

  DefPrimitive!("\\end@numcases", sub[_args] { egroup()?; });
});

fn rearrange_numcases(document: &mut Document, equationgroup: &Node) -> Result<()> {
  use crate::engine::base_xmath::equationgroup_join_cols;
  let equations: Vec<Node> = document.findnodes("ltx:equation", Some(equationgroup));
  for equation in equations {
    let cells: Vec<Node> = document.findnodes("ltx:_Capture_", Some(&equation));
    if cells.is_empty() {
      continue;
    }
    let cell1cont: Vec<Node> = cells[0].get_child_elements();
    if cells.len() == 1
      && cell1cont.len() == 1
      && cell1cont[0]
        .get_attribute("class")
        .unwrap_or_default()
        .contains("ltx_intertext")
    {
      let mut cell1cont0 = cell1cont[0].clone();
      cell1cont0.unlink_node();
      let mut eq = equation.clone();
      let _ = eq.add_prev_sibling(&mut cell1cont0);
      eq.unlink_node();
    } else if cells.len() == 1 && cell1cont.is_empty() {
      let mut eq = equation.clone();
      eq.unlink_node();
    } else {
      equationgroup_join_cols(document, 3, &mut equation.clone())?;
    }
  }
  Ok(())
}
