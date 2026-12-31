//! TeX Paragraph
//!
//! Core TeX Implementation for LaTeXML
use latexml_core::document::helpers::prune_empty_para;

use crate::prelude::*;

mod prevgraf;

/// Helper used by `\leftline`/`\rightline`/`\centerline` and friends.
/// Perl `TeX_Paragraph.pool.ltxml:75` `sub alignLine`.
pub fn align_line(
  document: &mut Document,
  line: &[Option<Digested>],
  alignment: &str,
) -> Result<()> {
  if document.is_openable("ltx:p") {
    let line_content = line.iter().filter_map(|c| c.as_ref()).collect();
    document.insert_element(
      "ltx:p",
      line_content,
      Some(string_map!("class" => s!("ltx_align_{alignment}"))),
    )?;
  } else if document.is_openable("ltx:text") {
    let line_content = line.iter().filter_map(|c| c.as_ref()).collect();
    document.insert_element(
      "ltx:text",
      line_content,
      Some(string_map!("class" => s!("ltx_align_{alignment}"))),
    )?;
    document.insert_element("ltx:break", Vec::new(), None)?;
  } else if let Some(Some(line_content)) = line.first() {
    document.absorb(line_content, None)?;
  }
  Ok(())
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Paragraph Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // Spacing tweaks
  //----------------------------------------------------------------------
  // \ignorespaces           c  makes TeX read and expand tokens but do nothing until a nonspace
  // token is reached. \noboundary             c  if present, breaks ligatures and kerns.
  // \vadjust                c  inserts a vertical list between two lines in a paragraph.

  // tex.web §1045: `\ignorespaces` runs `get_x_token` until a non-space —
  // it EXPANDS what follows (Perl `SkipSpaces` peeks unexpanded, so
  // `\ignorespaces\if@ignore…\fi <space>` — latex.ltx:15392's `\end`
  // epilogue behind comment.sty's `\end{Included}`→`\ignorespaces` — left
  // the end-of-line space in the paragraph; pdflatex eats it).
  DefPrimitive!("\\ignorespaces", {
    if let Some(t) = read_x_non_space()? {
      unread_one(t);
    }
  });
  def_primitive_noop("\\noboundary")?;
  // \vadjust<filler>{<vertical mode material>}
  // TeX forbids `\vadjust` in vertical mode (tex.web §1098); as Perl, it is queued for the next paragraph's end.
  // The material is read live after its `{` and built there, in a group of its own whose paragraph, if it begins one,
  // ends at the group's end (§1099-1100 `begin_insert_or_adjust`, `insert_group`: `end_graf`; base_utilities.rs
  // `predigest_insert_group_contents`); its own `\vadjust`s go to that paragraph (`with_own_adjust_queue`). What it
  // built waits for the paragraph's `\par` (§889 sets it after the line). Perl (TeX_Paragraph.pool.ltxml:32) queues
  // the tokens of a macro argument and digests them at the `\par`: a short verbatim in it ran its `\ifx`, a box
  // register a group restored was empty (KNOWN_PERL_ERRORS #441; repros boxes-groups/vadjust_material_is_read_live,
  // vadjust_material_is_built_where_it_is_read, vadjust_material_is_a_vertical_list; guard `box_primitives::vadjust`).
  DefPrimitive!("\\vadjust", {
    // pdfTeX's `\vadjust pre {…}` sets the material before the line; here it is set after it (KNOWN_PERL_ERRORS #441).
    read_keyword(&["pre"])?;
    // §403 `scan_left_brace`: the material runs to the group's `}`.
    scan_left_brace()?;
    // The material is a list of its own: its paragraph is indented by the `\parindent` in force there, and the
    // class the host paragraph's `\par` will read (deferred by the `\par` before it) waits for it.
    let host_class = lookup_value("next_para_class");
    let parindent_zero =
      lookup_register("\\parindent", Vec::new())?.is_some_and(|r| r.value_of() == 0);
    assign_value(
      "next_para_class",
      if parindent_zero {
        Stored::from("ltx_noindent")
      } else {
        Stored::None
      },
      None,
    );
    let built = with_own_adjust_queue(predigest_insert_group_contents);
    assign_value("next_para_class", host_class.unwrap_or(Stored::None), None);
    if let Some(material) = built? {
      push_digested("vAdjust", material);
    }
  });

  //======================================================================
  // Basic Paragraph
  //----------------------------------------------------------------------
  // \everypar               pt holds tokens added at the beginning of every paragraph.
  // \indent                 c  begins a new paragraph indented by \parindent.
  // \noindent               c  begins a new paragraph that is not indented.
  // \par                    c  is an explicit command to end a paragraph.
  DefRegister!("\\everypar", Tokens!());
  // These determine whether the _next_ paragraph gets indented!
  // thus it needs \par to check whether such indentation has been set.
  DefConstructor!("\\indent", sub[document] {
    if let Some(mut node) = document.get_element() {
      let tag = document::get_node_qname(&node);
      let para_tag = pin!("ltx:para");
      if tag == para_tag {
        node.set_attribute("class","ltx_indent")?;
      } else if document::sym_can_contain_somehow(tag, para_tag).is_some() {
        // Perversely ignore indent on 1st para after sectioning titles (Perl parity)
        let prev_is_title = node.get_last_child().map(|prev| {
          let prev_qname = document::get_node_qname(&prev);
          with(prev_qname, |s| s == "ltx:title" || s == "ltx:toctitle")
        }).unwrap_or(false);
        if prev_is_title {
          document.open_element("ltx:para", None, None)?;
        } else {
          document.open_element("ltx:para", Some(string_map!("class"=>"ltx_indent")), None)?;
        }
      }
      // Otherwise ignore.
    }
  },
  properties => { stored_map!("isSpace" => true) },
  // Perl: enterHorizontal => 1; the whatsit is the paragraph's indent box (tex.web §1091).
  before_digest => { enter_horizontal_listed_indent(); });
  DefConstructor!("\\noindent", sub[document] {
    if let Some(mut node) = document.get_element() {
      let tag = document::get_node_qname(&node);
      let para_tag = pin!("ltx:para");
      if tag == para_tag {
        node.set_attribute("class","ltx_noindent")?;
      } else if document::sym_can_contain_somehow(tag, para_tag ).is_some() {
        // Used in a position where a paragraph can be started, start
        document.open_element("ltx:para", Some(string_map!("class"=>"ltx_noindent")), None)?;
      }
      // Otherwise ignore.
    }
  },
  properties => { stored_map!("isSpace" => true) },
  // Perl: enterHorizontal => 1; a paragraph begun without its indent box (tex.web §1091).
  before_digest => { enter_horizontal_listed_indent(); });

  // <ltx:para> represents a Logical Paragraph, whereas <ltx:p> is a `physical paragraph'.
  // A para can contain both p and displayed equations and such.

  // Remember; \par _closes_, not opens, paragraphs!
  // Here, we want to close both an open p and para (if either are open).
  // \par is a NOOP only in the RAW preamble; everywhere else it closes the paragraph
  // being built (the exact rule + rationale are in after_digest, where the `noop`
  // property is set). This is the pragmatic realization of Perl's note ("\par should
  // be a NOOP in vertical mode ... if we can be sure we're tracking modes correctly"):
  // we can't rely on mode (LaTeXML stays vertical after display math), so we key on
  // CONTEXT — whether `\begin{document}` has opened the document environment — instead.
  // The old code gated the no-op purely on the latexml-only `inPreamble` flag, which
  // made a blank line inside `\AtBeginDocument` a no-op and failed to split paragraphs
  // (upstream #2754). So #2846's early `inPreamble=0` — and its `\@onlypreamble`
  // collateral (#2848) — are unnecessary: `\begin{document}` leaves the preamble AFTER
  // the hooks again, keeping a deferred `\RequirePackage`/`\usepackage` legal.
  let mut skippable_props: SymHashMap<Stored> = SymHashMap::default();
  skippable_props.insert("alignmentSkippable", Stored::Bool(true));
  // In an attribute a paragraph end is a word boundary, a space, not its `\par` reversion (OXIDIZED_DESIGN_DIVERGENCES
  // #1170; 1607.06945).
  skippable_props.insert("attributeForm", Stored::String(pin(" ")));

  DefConstructor!("\\lx@normal@par",
    sub[document, _args, props] {
      // (in a frontmatter item whose element holds only inline content, a line break: OXIDIZED_DESIGN_DIVERGENCES #766)
      let item = prop_string!(props, "frontmatter_item");
      if !item.is_empty() && frontmatter_paragraph_break(document, &item)? {
        return Ok(());
      }
      if !prop_bool!(props, "noop") {
        document.maybe_close_element("ltx:p")?;
        // A source paragraph break between a float's panels ends their row (the panel grid rule,
        // `note_panel_separator`); not the one leaving horizontal mode inserts (2605.00347, below).
        if !prop_bool!(props, "internal_par") {
          crate::latex_constructs::note_panel_separator(document, "par", None)?;
        } else {
          // (outside a float it ends an aligning environment's line too: OXIDIZED_DESIGN_DIVERGENCES #1200)
          note_aligned_line_end(document, "par")?;
        }
        let element = document.get_element();
        if let Some(mut node) = element {
          let qname = document::get_node_qname(&node);
          // Only set on the para about to close, if unknown!
          if qname == pin!("ltx:para") && node.get_attribute("class").is_none() {
            let class_sym = prop_str!(props,"class");
            if class_sym != pin!("") {
              let class_s = with(class_sym, |s| s.to_string());
              document.set_attribute(&mut node, "class", &class_s)?;
            } else if prop_bool!(props, "first_para_noindent")
              && !document::helpers::preceding_para_sibling(&node)
            {
              // Surpass Perl (OXIDIZED_DESIGN #143, issue #719): the deferred
              // `next_para_class` above never reaches the document's FIRST
              // paragraph — no prior `\par` recorded a class for it — so with
              // `\parindent=0` it kept the stylesheet's default first-line indent
              // where pdflatex is flush. `after_digest` flags the candidate when
              // `\parindent==0` and no deferred class applies; we stamp it here,
              // in the constructor, gated on the STRUCTURAL "first paragraph of
              // its parent" test (no preceding `ltx:para` sibling). That is robust
              // to how many stray `\par`s fired before the first content (which
              // varies by TeX Live year / dump vs no-dump) — a state one-shot was
              // not (issue #719 first landed with `seen_first_para`, which a
              // begin-document `\par` consumed under the no-dump/tl2023 path).
              document.set_attribute(&mut node, "class", "ltx_noindent")?;
            }
          }
          // NOTE: Perl's \par (\lx@normal@par) does NOT insert figure-separating
          // breaks — figure row breaks are computed by WIDTH in
          // `arrange_panels_and_breaks` (ltx:figure afterClose). A prior Rust-only
          // branch here inserted an <ltx:break> whenever \par fired in an
          // ltx:figure, which mis-fired for the internal \par that `leaveHorizontal`
          // triggers after inter-panel glue (\hfill/\quad) — producing one spurious
          // break per subfigure, so an intended 4-per-row grid collapsed to 1
          // panel per row (arXiv 2605.00347). Removed; see arrange_panels.
        }
        // A `\par` ends a paragraph, never a list (a TeX list is a paragraph shape, not a group): a `\trivlist`
        // begun inside the paragraph, `_autoclose` as Perl's, stays open (csquotes' `{quotesample}`, a blank line
        // before its first `\item`; KNOWN_PERL_ERRORS #456). Nor the inline sectional block an item's heading opens
        // in its paragraph, with the section in it (`list_or_block_open_inside_para`; 1805.06896).
        if !prop_bool!(props, "internal_par") && !document::helpers::list_or_block_open_inside_para(document) {
          document.maybe_close_element("ltx:para")?;
        }
      }
    },
    before_digest => {
      // A `\par` in an inline formula the math after it continues (a formula split by a blank line, hep-th9402135):
      // the formula goes on, as Perl's, and this whatsit reverts as nothing (`lx@par@void`). It still clears the
      // paragraph shape, as every `\par` (below); the `next_para_class` and `\vadjust` work of its after-digest is
      // left to the `\par` that ends the paragraph, which this one does not. Otherwise tex.web §1046-1047
      // `mmode+par_end`: "Missing $ inserted", the inline formula ended and this `\par` read again after it; this
      // whatsit, left in the formula, reverts as nothing. OXIDIZED_DESIGN #553.
      if formula_continues_past_par() {
        assign_value("parshape", Stored::None, None);
        assign_value("interlinepenalties", Stored::None, None);
        assign_value("lx@par@void", true, None);
        return Ok(Vec::new());
      }
      let again = get_current_token().unwrap_or_else(|| T_CS!("\\par"));
      if insert_dollar_sign(Tokens!(again))? {
        assign_value("lx@par@void", true, None);
        return Ok(Vec::new());
      }
      // tex.web §1046-1047 in a `$$`/`\[` display whose own frame is on top: "Missing $ inserted", then the `$` (which
      // ends the display, tex_math.rs `\lx@dollar@default`) and this `\par` are read again. OD 1625.
      if lookup_mode() == pin!("display_math") && crate::tex_math::display_ends_at_shift() {
        Error!(
          "expected",
          "$",
          "Missing $ inserted",
          s!("I've inserted an end-math symbol before {}, which display math cannot hold.", again)
        );
        unread(Tokens::new(vec![T_MATH!(), again]));
        assign_value("lx@par@void", true, None);
        return Ok(Vec::new());
      }
      // Perl: combine any digested horizontal material into a horizontal List
      let bound = lookup_string_sym_from_sym(pin!("BOUND_MODE"));
      let in_paragraph = lookup_mode() == pin!("horizontal") && with(bound, |bound| bound.ends_with("vertical"));
      let holds_something = in_paragraph && peek_own_box().is_some();
      if in_paragraph {
        // Perl: $stomach->repackHorizontal; an explicit `\par` ends the paragraph (tex.web §1096 `end_graf`).
        if LookupBool!("INTERNAL_PAR") {
          repack_horizontal();
        } else {
          end_graf();
        }
        assign_value_inplace_sym(pin!("MODE"), bound); // Resume vertical/internal_vertical
      }
      prevgraf::note_paragraph_end(in_paragraph, holds_something);
      assign_value("parshape", Stored::None, None);
      assign_value("interlinepenalties", Stored::None, None);
    },
    after_digest => sub[whatsit] {
      if lookup_bool("lx@par@void") {
        assign_value("lx@par@void", false, None);
        whatsit.set_property("noop", true);
        whatsit.set_property("reversion", Tokens!());
        return Ok(Vec::new());
      }
      count_paragraph();
      whatsit.set_property("mode", lookup_mode());
      // When invoked by leave_horizontal: no reversion (TeX_Paragraph.pool.ltxml:131), and don't close ltx:para. In an
      // attribute a word boundary (tex.web §1094's `\par`), but nothing before a `\vspace`, a `\vadjust` in TeX.
      if LookupBool!("INTERNAL_PAR") {
        whatsit.set_property("internal_par", true);
        whatsit.set_property("reversion", Tokens!());
        whatsit.set_property("attributeForm", pin(if lookup_bool("lx@vspace@mark") { "" } else { " " }));
      } else {
        // the frontmatter field whose own paragraph break this is (`frontmatter_paragraph_field`), whose element decides
        // at construction what it makes (`frontmatter_paragraph_break`)
        if let Some(item) = frontmatter_paragraph_field() {
          whatsit.set_property("frontmatter_item", item);
        }
      }
      // \par is a NOOP only in the RAW preamble — before `\begin{document}` opens the
      // document environment (package loading, stray `\str_lowercase` output in the
      // preamble, …). Everywhere else it closes the paragraph being built. Two signals,
      // both existing state, no mode test:
      //   * `inPreamble` is set from the preamble start until we leave it (AFTER the
      //     begindocument hooks — see `\begin{document}`); and
      //   * `current_environment` gains `document` at the START of `\begin{document}`
      //     (before any hook), so it is on the stack throughout the hooks and the body.
      // NOOP iff `inPreamble && document NOT on the env stack`. That is exactly the raw
      // preamble — so a blank line inside `\AtBeginDocument` (which runs inside the
      // `document` env while `inPreamble` is still set) splits paragraphs (upstream
      // #2754), while a deferred `\RequirePackage`/`\usepackage` stays legal (inPreamble
      // still 1 → onlyPreamble guard passes). Because this no-op no longer hinges on
      // clearing `inPreamble` before the hooks, upstream #2846's early `inPreamble=0`
      // and the `inBeginDocumentHook` guard-decouple it forced (#2848) are unnecessary.
      //
      // Why NOT the Perl note's literal "no-op in vertical mode"? LaTeXML's mode
      // tracking isn't faithful enough (it stays vertical after a display equation, so a
      // mode test would drop the blank line between `$$…$$` groups — spacing.xml,
      // verb.xml; and raw-preamble text is horizontal, so mode can't tell it from a hook
      // `\par` — expl3 str/text-case fixtures). Context (are we in the document?), not
      // mode, is the stable discriminator.
      //
      // We check the whole env STACK (Perl `grep {…} lookupStackedValues`), not just the
      // current env, so a hook that opens a nested environment (e.g.
      // `\AtBeginDocument{\begin{center}…}`) still counts as "in document". The stack
      // walk only runs when `inPreamble` is set (a tiny window) — `&&` short-circuits in
      // the body, where `\par` is hot.
      let in_document = with_stacked_values("current_environment", |envs| {
        envs
          .iter()
          .any(|v| matches!(&**v, Stored::String(s) if with(*s, |e| e == "document")))
      });
      // (a sub-file's preamble run in the document is one too: standalone's `subpreambles`)
      let noop = LookupBool!("inPreamble")
        && (!in_document || lookup_bool("lx@subpreamble@begindocument"));
      if noop {
        whatsit.set_property("noop", true);
        Ok(Vec::new())
      } else {
        // Did the para closing NOW inherit a class from the PRIOR \par (the
        // deferred mechanism below)? The very first body paragraph never does.
        let mut class_from_prior = false;
        if let Some(c) = lookup_value("next_para_class") {
          // Check if flags were set by prior \par:
          whatsit.set_property("class", c);
          { assign_value("next_para_class", Stored::None, None); }
          class_from_prior = true;
        }
        // Per eTeX spec, \interlinepenalties (like \parshape) is reset after each paragraph.
        { assign_value("interlinepenalties", Stored::None, None); }
        // `\parindent` is normally defined; if it isn't (None), don't assume zero
        // and force noindent — skip the override. Witness: 1502.07281.
        let parindent_zero =
          lookup_register("\\parindent", Vec::new())?.is_some_and(|r| r.value_of() == 0);
        // Surpass Perl (OXIDIZED_DESIGN #143, issue #719): flag this paragraph as
        // the first-paragraph `ltx_noindent` candidate when `\parindent==0` and no
        // deferred class already applies. The constructor makes the final decision
        // — it has the DOM and confirms this really is the first paragraph — but
        // the `\parindent` register must be sampled HERE, at digest time, where it
        // holds the value in force as the paragraph closed (a paragraph's indent
        // is fixed by `\parindent` when it begins; the deferred rule below carries
        // that to the NEXT paragraph, and the first paragraph has no prior `\par`
        // to have carried it). Witness: issue #719 MWE (`first_para_noindent_719.tex`).
        if parindent_zero && !class_from_prior {
          whatsit.set_property("first_para_noindent", true);
        }
        // Fish out flags for next ltx:para, to be used when the next \par closes:
        if parindent_zero {
          // respect \parindent if no overrides are given
          { assign_value("next_para_class", "ltx_noindent", None); }
        }
        // Vertical adjustments
        // Each queued `\vadjust` is a list already built, its paragraph ended (the primitive above). A `\par` in a
        // restricted horizontal box or in math ends no paragraph (tex.web §1096 `end_graf` acts in `hmode` only), so the
        // queue waits: `Juliet\vadjust{Kilo} \mbox{Lima\par Mike}` sets Kilo after Juliet's line.
        if !mode_ends_with("vertical") {
          return Ok(Vec::new());
        }
        // A `\vspace` the paragraph ended at lies between it and the next (tex_glue.rs `note_skip_after_para`).
        if !LookupBool!("INTERNAL_PAR")
          && let Some(mut skip) = peek_own_box()
          && skip.get_property_bool("in_paragraph")
        {
          skip.set_property("par_follows", true);
        }
        match remove_value("vAdjust") { Some(Stored::VecDigested(material)) => {
          assign_value("vAdjust", Stored::VecDigested(Vec::new()), Some(Scope::Global));
          if LookupBool!("INTERNAL_PAR") {
            material.iter().for_each(keep_inside_paragraph);
          }
          Ok(material)
        } _ => {
          Ok(Vec::new())
        }}
      }
    },
    properties => skippable_props,
    alias => "\\par"
  );
  Let!("\\par", "\\lx@normal@par");
  Tag!("ltx:para", auto_close => true, auto_open => true,
    after_open => sub[document, node] {
      apply_skip_before(document, node)?;
    },
    after_close => sub[document, node] {
      // An empty paragraph pruned here leaves the skip it took to the next one (`\bigskip\noindent\par`).
      if node.get_child_elements().is_empty()
        && let Some(skip) = node.get_attribute(SKIP_BEFORE_PARA)
        && let Some(mut parent) = node.get_parent()
      {
        parent.set_attribute(SKIP_AFTER_PARA, &skip)?;
      }
      prune_empty_para(document, node)?;
  });
  Tag!("ltx:p", auto_close => true, auto_open => true,
    after_close => sub[document, node] {
      document.trim_node_whitespace(node)?;
  });

  //======================================================================
  // Paragraph Shape
  //----------------------------------------------------------------------
  // \parshape               iq specifies an arbitrary paragraph shape.
  // Acts like a Number register (returns count of lines when read).
  // Setter reads n pairs of dimensions and stores them in state.
  DefRegister!("\\parshape", Number::new(0),
    getter => sub[_args] {
      with_value("parshape", |val_opt| {
        if let Some(Stored::VecDequeStored(shape)) = val_opt {
          Some(RegisterValue::Number(Number::new((shape.len() / 2) as i64)))
        } else {
          Some(RegisterValue::Number(Number::new(0)))
        }
      })
    },
    setter => sub[value, _scope, _args] {
      let n_val = value.value_of();
      let n = if n_val < 0 { 0 } else { n_val } as usize;
      let mut shape = VecDeque::new();
      for _ in 0..n {
        let indent = read_dimension().unwrap_or_default();
        let length = read_dimension().unwrap_or_default();
        shape.push_back(Stored::Dimension(indent));
        shape.push_back(Stored::Dimension(length));
      }
      assign_value(
        "parshape",
        if n > 0 { Stored::VecDequeStored(shape) } else { Stored::None },
        Some(Scope::Global),
      );
    }
  );
  //======================================================================
  // Paragraph Shape
  //----------------------------------------------------------------------
  // \prevgraf               iq is the number of lines in the paragraph most recently completed or
  // partially completed. \spacefactor            iq controls interword spacing.
  // \emergencystretch       pd is glue used in the third pass made for bad paragraphs.
  // \hangindent             pd is the amount of hanging indentation.
  // \hsize                  pd is the width of normal lines in a paragraph.
  // \lineskiplimit          pd is the cutoff used to select between \baselineskip and \lineskip.
  // \parindent              pd is the width of indentation at the beginning of a paragraph.
  // \baselineskip           pg is glue added between lines to keep their baselines consistently
  // spaced. \leftskip               pg is glue added at the left of every line in a paragraph.
  // \rightskip              pg is glue added at the right of every line in a paragraph.
  // \lineskip               pg is alternate interline glue used if the \baselineskip glue is not
  // feasible   . \parskip                pg is extra glue put between paragraphs.
  // \parfillskip            pg is glue which finishs the last line of a paragraph.
  // \spaceskip              pg is alternate interword glue.
  // \xspaceskip             pg is alternate intersentence glue.
  // \adjdemerits            pi holds the demerits for visually incompatible adjacent lines.
  // \doublehyphendemerits   pi holds the demerits added if two consecutive lines end with
  // discretionary breaks. \finalhyphendemerits    pi holds the demerits added if the penultimate
  // line in a paragraph ends with a discretionary break. \hangafter              pi is the number
  // of lines before hanging indentation changes. \looseness              pi tells TeX to try and
  // increase or decrease the number of lines in a paragraph.

  // \tolerance              pi is the acceptable \badness of lines after hyphenation.
  // \pretolerance           pi is the acceptable \badness of lines in a paragraph before
  // hyphenation is attempted.
  DefRegister!("\\spacefactor", Number!(0));
  DefRegister!("\\prevgraf", Number!(0),
    getter => sub[_args] {
      Some(RegisterValue::Number(Number::new(prevgraf::prevgraf().unwrap_or_default())))
    },
    setter => sub[value, _scope, _args] {
      prevgraf::set_prevgraf(Stored::Number(Number::new(value.value_of())));
    }
  );
  DefRegister!("\\emergencystretch", Dimension!("0"));
  DefRegister!("\\hangindent", Dimension!("0"));
  DefRegister!("\\hsize", Dimension!("6.5in"));
  DefRegister!("\\lineskiplimit", Dimension!("0"));
  DefRegister!("\\parindent", Dimension!("20pt"));
  DefRegister!("\\baselineskip", Glue!("12pt"));
  DefRegister!("\\leftskip", Glue!("0"));
  DefRegister!("\\rightskip", Glue!("0"));
  DefRegister!("\\lineskip", Glue!("1pt"));
  DefRegister!("\\parskip", Glue!("0pt plus 1pt"));
  DefRegister!("\\parfillskip", Glue!("0pt plus 1fil"));
  DefRegister!("\\spaceskip", Glue!("0"));
  DefRegister!("\\xspaceskip", Glue!("0"));
  DefRegister!("\\adjdemerits", Number!(10000));
  DefRegister!("\\doublehyphendemerits", Number!(10000));
  DefRegister!("\\finalhyphendemerits", Number!(5000));
  DefRegister!("\\hangafter", Number!(0));
  DefRegister!("\\looseness", Number!(0));
  DefRegister!("\\tolerance", Number!(200));
  DefRegister!("\\pretolerance", Number!(100));
});

/// The vertical glue (in sp) after a parent's last `ltx:para`, summed by `\vskip` (tex_glue.rs `note_skip_after_para`).
pub(crate) const SKIP_AFTER_PARA: &str = "_skip_after_para";
/// The glue an `ltx:para` took from [`SKIP_AFTER_PARA`], given back if the paragraph is pruned empty.
const SKIP_BEFORE_PARA: &str = "_skip_before_para";

/// A paragraph right after a sibling paragraph keeps the glue between them as `--ltx-skip-before` (Perl's own intent,
/// TeX_Glue.pool.ltxml:89-90; OXIDIZED_DESIGN_DIVERGENCES #1050). Any paragraph's start ends the wait for it.
fn apply_skip_before(document: &mut Document, node: &mut Node) -> Result<()> {
  let Some(mut parent) = node.get_parent() else {
    return Ok(());
  };
  let Some(skip) = parent.get_attribute(SKIP_AFTER_PARA) else {
    return Ok(());
  };
  parent.remove_attribute(SKIP_AFTER_PARA)?;
  let Ok(sp) = skip.parse::<i64>() else {
    return Ok(());
  };
  if sp <= 0 || !document::helpers::preceding_para_sibling(node) {
    return Ok(());
  }
  let declaration = s!("--ltx-skip-before:{}", Dimension::new(sp).to_attribute());
  let cssstyle = match node.get_attribute("cssstyle") {
    Some(css) if !css.is_empty() => s!("{css};{declaration}"),
    _ => declaration,
  };
  document.set_attribute(node, "cssstyle", &cssstyle)?;
  node.set_attribute(SKIP_BEFORE_PARA, &skip)?;
  Ok(())
}

/// Drop the skip a paragraph took (tex_glue.rs `in_unspaced_container`): a title page's layout is its own, and the
/// paragraphs the frontmatter moves into one were not in it when they took it (2007.05296).
pub(crate) fn drop_skip_before(document: &mut Document, node: &Node) -> Result<()> {
  let mut node = node.clone();
  let Some(cssstyle) = node.get_attribute("cssstyle") else {
    return Ok(());
  };
  if !cssstyle.contains("--ltx-skip-before:") {
    return Ok(());
  }
  let kept: Vec<String> = cssstyle
    .split(';')
    .filter(|decl| !decl.is_empty() && !decl.starts_with("--ltx-skip-before:"))
    .map(str::to_string)
    .collect();
  if kept.is_empty() {
    node.remove_attribute("cssstyle")?;
  } else {
    document.set_attribute(&mut node, "cssstyle", &kept.join(";"))?;
  }
  Ok(())
}

/// A `\vadjust`'s material set while the paragraph around it goes on — at the `\par` that `leave_horizontal` runs
/// before a display (`INTERNAL_PAR`) — ends its own paragraph as that `\par` does there: inside the paragraph, which
/// it does not close (`internal_par`), so the display and the text after it stay in that paragraph. Boxes keep their
/// own paragraphs.
fn keep_inside_paragraph(material: &Digested) {
  match material.data() {
    DigestedData::List(list) => {
      if let Ok(list) = list.try_borrow() {
        list.boxes.iter().for_each(keep_inside_paragraph);
      }
    },
    DigestedData::Whatsit(whatsit) => {
      if let Ok(mut whatsit) = whatsit.try_borrow_mut()
        && whatsit.get_definition().get_cs_name() == "\\lx@normal@par"
      {
        whatsit.set_property("internal_par", true);
        whatsit.set_property("reversion", Tokens!());
        whatsit.set_property("attributeForm", pin(""));
      }
    },
    _ => {},
  }
}
