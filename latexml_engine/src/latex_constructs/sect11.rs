//! `latex_constructs` section 11: C.11 Moving Information Around
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use latexml_core::binding::counter::dialect::{label_can_act, make_tags_for};

use super::{bibcite_store, boxed_entries, interrupted_bibliography, *};
use crate::text_box_args::text_box_properties;

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.11 Moving Information Around
  // ======================================================================

  //======================================================================
  // C.11.1 Files
  //======================================================================
  // latex.ltx:9539-9545 `\nofiles` is `\@fileswfalse` (Perl: a no-op): no `.aux` is written, so `\lx@bibitem` expands
  // no label for it (witness astro-ph0207376); its other resets are not ported (OXIDIZED_DESIGN_DIVERGENCES #1212).
  DefMacro!("\\nofiles", "\\@fileswfalse\\lx@nothing@written");
  DefPrimitive!("\\lx@nothing@written", {
    assign_value(crate::latex_constructs_rust_only::NOTHING_WRITTEN, true, Some(Scope::Local));
  });

  // Perl: DefPrimitive('\listfiles', undef) — no-op. Required so the
  // autoload trigger for `\listfiles` (engine/tex.rs) gets overridden
  // after LaTeX.pool loads; otherwise the trigger re-expands itself
  // after each pool load, creating a unique mouth-source per iteration
  // that eventually trips the 50M arena::pin sentinel (arxiv 1311.6082).
  def_primitive_noop("\\listfiles")?;

  //======================================================================
  // C.11.2 Cross-References
  //======================================================================

  // \label attaches a label to the nearest parent that can accept a labels attribute
  // but only those that have an xml:id (but should this require a refnum and/or title ???)
  // Note that latex essentially allows redundant labels, but we can record only one!!!
  // A label after a raw step (`raw_refstep_tags`: a `\refstepcounter` no constructor took, sect08.rs) names the
  // object the step numbers, which takes the step's number (`take_raw_refstep_number`), and a box drawn as a picture
  // may be that object (`Document::float_to_label_for`; OXIDIZED_DESIGN_DIVERGENCES #813). Witnesses: 2506.01072
  // (`\newtcbtheorem`), 2505.20088 (`\newtcolorbox[auto counter]`), 2402.06608, 2609.20563 (`\newtcblisting`).
  DefConstructor!("\\lx@label Semiverbatim", sub[document, _olabel, props] {
    let raw_step = raw_refstep_of(props);
    let label = props.get("label").map(ToString::to_string);
    if let Some(Stored::String(number)) = props.get(NAMES_SUBEQUATION)
      && let Some(equation) = last_equation_numbered(document, &to_string(*number))
    {
      return label_node(document, equation, label);
    }
    if matches!(props.get(WAITS_FOR_A_TAG), Some(Stored::Bool(true)))
      && let Some(label) = &label
      && wait_for_a_tag(document, label)?
    {
      return Ok(());
    }
    if let Some(savenode) = float_to_labelled(document, props)? {
      // (first the number: an object labelled before keeps the one that label names)
      if let Some(step) = raw_step {
        document.take_raw_refstep_number(&step)?;
      }
      let mut row = document.get_node().clone();
      if let Some(label) = &label
        && matches!(props.get(MAY_BE_EMPTIED), Some(Stored::Bool(true)))
        && row.get_name() == "equation"
      {
        drop_emptied_label(&mut row);
        let held = df_label_record(&row, label);
        document.set_attribute(&mut row, DF_LABEL_ATTRIBUTE, &held)?;
      }
      label_current_node(document, label)?;
      document.set_node(&savenode);
    }
  },
  // Perl L3847-3848: disappear in tex=/content-tex unless outside DUAL_BRANCH.
  // Empty reversion: \label contributes no visible content to tex= attributes.
  reversion => "",
  // The name the document calls it by, for a diagnostic of its argument (`Parameter::digest`).
  alias => "\\label",
  // A label makes no box: TeX's `\label` is a `\write` (latex.ltx `\label`, `\protected@write\@auxout`), a whatsit of
  // no width. Perl gives the constructor no sizer, so it is measured by its key's text (Whatsit.pm:253-265): every box
  // holding one was that much wider than TeX's, and a sub-float holding only a `\label` a panel of the key's width —
  // four `\subfigure[]{\fbox{\label{…}\includegraphics[width=0.23\textwidth]{…}}}` in a REVTeX column, 2+2 in the
  // PDF, set one per row (0809.3275 Figs 2-6), 2208.08007's `\newcommand{\labelphantom}[1]{\subfloat{\label{#1}}}`
  // panels a row of their own. KNOWN_PERL_ERRORS #1144; guards `perfect_kernel_batch79c::a_label_makes_no_box*`.
  sizer => 0,
  properties => {stored_map!("alignmentSkippable" => true, "alignmentPreserve" => true)},
  after_digest => sub[whatsit] {
    if let Some(arg1) = whatsit.get_arg(1) {
      maybe_note_label(&arg1.to_string());
    }
    let label = match whatsit.get_arg(1) {
      Some(labeld) => clean_label(&labeld.to_string(), None).into_owned(),
      None => String::new()
    };
    let scope = label.replace("LABEL:","label:");
    whatsit.set_property("label", label);
    for (key, value) in label_step_properties() {
      whatsit.set_property(key, value);
    }
    if display_label_waits_for_a_tag() {
      whatsit.set_property(WAITS_FOR_A_TAG, true);
    } else if display_label_may_be_emptied() {
      whatsit.set_property(MAY_BE_EMPTIED, true);
    }
    let key = whatsit.get_property("label").map(|key| key.to_string());
    if key.is_some_and(|key| key == lookup_string(NAMES_SUBEQUATION)) {
      remove_value(NAMES_SUBEQUATION);
      let number = Expand!(T_CS!("\\thesubequation")).to_string();
      whatsit.set_property(NAMES_SUBEQUATION, Stored::String(pin(number.trim())));
    }
    end_display_label();

    let ctr_key_opt = with_value("current_counter", |val_opt| val_opt
      .map(|ctr| s!("scopes_for_counter:{}", ctr)));
    if let Some(ctr_key) = ctr_key_opt {
      // TODO: we should probably improve the ergonomics here to avoid the vec![]
      unshift_value(&ctr_key, vec![scope.clone()]);
      activate_scope(pin(scope));
      // Perl (latex_constructs.pool.ltxml:3802) also digests `\@currentlabel` into `LABEL@<label>`, a value nothing
      // reads (neither here nor in Perl). `\@currentlabel` is `\the<ctr>` unexpanded (Package.pm:765, dialect.rs),
      // where LaTeX holds the text as it was when the counter stepped (latex.ltx:14963 `\protected@edef`): read
      // here, after a list whose `label=` redefined `\theenumi` locally, it reached the document's own `\theenumi`,
      // which may loop (`\renewcommand\theenumi{\RegularTheEnumi}` with `\def\RegularTheEnumi{\theenumi}`:
      // 2609.13327, Fatal Recursion; Perl hangs, KNOWN_PERL_ERRORS #496). The unread digest is not made.
    }
    // latex.ltx:14941-14946 `\begingroup\UseHookWithArguments{label}{1}{#1}` before the `.aux` write, a whatsit of no
    // width: its code's text prints here, and a hook that prints nothing leaves nothing, no list a paragraph would open
    // for (2501.00173's `\label{…}` + `\ ` before a list; QA47B).
    // (`\label` has the hook since the 2023-06-01 release, which brought the command; before it the hook is the document's)
    if hook_has_code("label") && has_meaning(&T_CS!("\\UseHookWithArguments")) {
      let key = whatsit.get_arg(1).map(|key| key.revert()).transpose()?.unwrap_or_default();
      let mut hook = vec![T_CS!("\\begingroup"), T_CS!("\\UseHookWithArguments"), T_BEGIN!()];
      hook.extend(ExplodeText!("label"));
      hook.extend([T_END!(), T_BEGIN!(), T_OTHER!("1"), T_END!(), T_BEGIN!()]);
      hook.extend(key.unlist());
      hook.extend([T_END!(), T_CS!("\\endgroup")]);
      return Ok(digest(Tokens::new(hook))?.unlist());
    }
  }
  );
  // Perl L3862: Let('\label', '\lx@label'). The canonical label constructor is
  // \lx@label; \label is an alias. Saving \lx@label (not the mutable \label)
  // in eqnarray/ams rearrangeable bindings prevents an infinite
  // \lx@eqnarray@save@label recursion under nested align/gather (2008.13358).
  let_i(&T_CS!("\\label"), &T_CS!("\\lx@label"), Some(Scope::Global));
  // subeqnarray.sty:66-75 `\slabel` writes `\thesubequation` where it stands, at once: so not by the `\label` of an
  // amsmath display (`\label@in@display`), and for the equation that has this number. In a row of `{subeqnarray}` or
  // `{eqnarray}` it is the row's own (ours step as they begin, TeX's as the one above ends; 0909.3056).
  DefMacro!("\\lx@subequation@label Semiverbatim", sub[(key)] {
    let set_by = |label: &str| x_equals(&T_CS!("\\label"), &T_CS!(label));
    if !set_by("\\lx@eqnarray@label") {
      assign_value(NAMES_SUBEQUATION, clean_label(&key.to_string(), None).into_owned(), Some(Scope::Global));
    }
    let label = if set_by("\\lx@ams@display@label") { "\\lx@ams@display@outer@label" } else { "\\label" };
    Tokens!(T_CS!(label), T_BEGIN!(), key, T_END!())
  });
  // Locked against the class and package files (`:locked@files`, state.rs `is_name_locked`), as the kernel minipage
  // is (sect12.rs): a raw class's own `\label` is the kernel's write of `\newlabel` to the `.aux` (latex.ltx's
  // `\label`), which pdflatex reads back on its next run and LaTeXML never does, so taking it over recorded no label
  // and left every reference of the document missing — CMSLATEX.CLS:736 and siuro210301.cls (SIAM's), jasatex.cls,
  // myajour.cls (1607.06796, 2412.10948, 1504.01662, 1009.5642, math-ph0209020). A file's wrapper of `\label` loses
  // its extras (showlabels' margin key, refcheck's marks); the label stays recorded. The document's own `\label`
  // definitions stay its own, as in LaTeX.
  AssignValue!("\\label:locked@files" => true, Some(Scope::Global));
  // A wrapper group of LaTeXML's own around a counter step LaTeX makes in the current group closes without undoing it
  // for the labels after it (`keep_latest_refstep_in_scope`).
  DefPrimitive!("\\lx@refstep@outlives@group", {
    keep_latest_refstep_in_scope();
  });
  // A package's `\gdef\@currentlabel` after a raw `\refstepcounter` keeps the step for the labels after the group it was
  // made in (`globalize_raw_refstep`; algorithm2e.sty:1663).
  DefPrimitive!("\\lx@refstep@global", {
    globalize_raw_refstep();
  });
  // The type a `\label[type]{key}` gives its object's references (cleveref.sty `\label[type]`), where a site that moves
  // a trailing `\label` reads the optional itself (`typed_label`). The kernel's `\label` has no type: nothing;
  // cleveref's binding reads it.
  DefMacro!("\\lx@label@type{}", "");

  // A reference shows its target's tags as its `show` names them: a held tag (`\lx@tag@intags@held`) it prints has
  // its deferred diagnostics replayed once the document is read (logger.rs `replay_shown_deferred`, ruling 7e).
  Tag!("ltx:ref", after_open => sub[_document, node] {
    if let (Some(label), Some(show)) = (node.get_attribute("labelref"), node.get_attribute("show")) {
      util::logger::note_label_use(&label, &show);
    }
  });

  // If a node has been labeled, but still hasn't yet got an id by afterClose:late,
  // we'd better generate an id for it.
  Tag!("ltx:*", after_close_late => sub[document, node] {
    if node.has_attribute("labels") && !node.has_attribute("xml:id") {
      document.generate_id(node, "")?;
    }
    if let Some(labels) = node.get_attribute("labels") {
      document.settle_step_forms(node);
      tie_held_tags(node, &labels);
      record_cref_types(node, &labels);
    }
    if empty_held_tags_pending() {
      remove_empty_held_tags(document, node);
    }
  });

  // # These will get filled in during postprocessing.
  // # * is added to accommodate hyperref
  // Perl latex_constructs.pool.ltxml L3873-3878: sizer => '()',
  //   robust => 1, enterHorizontal => 1.
  // A label only another document holds prints the text xr imported for it (`external_ref_properties`).
  DefConstructor!("\\ref OptionalMatch:* Semiverbatim",
    "?#reftext(<ltx:ref class='#refclass' labelref='#label' ?#refhref(href='#refhref')() _force_font='true'>#reftext</ltx:ref>)\
     (<ltx:ref ?#1(class='ltx_nolink')() labelref='#label' _force_font='true'/>)",
    sizer => "()",
    robust => true,
    enter_horizontal => true,
    properties => sub[args] {
      unpack_opt_ref!(args => star, label_opt);
      let label = clean_label(&label_opt.as_ref().unwrap().to_string(), None).into_owned();
      let mut props = stored_map!("label" => Stored::String(pin(&label)));
      external_ref_properties(&label, star.is_some(), &mut props)?;
      Ok(props)
  });

  // "page" does not make sense in xml.  If the user really wants, they will need:
  // \usepackage{latexml} ... \iflatexml alternate\else page \pageref{label}\fi
  Let!("\\pageref", "\\ref");
  // The kernel's `\ref`, its robust wrapper and the constructor that wrapper calls, which nameref.sty restores at
  // `\begin{document}` (`nameref_sty.rs`; 1811.01873).
  Let!("\\lx@kernel@ref", "\\ref");
  Let!("\\lx@kernel@ref@", "\\ref ");

  // \@setref is from latex.ltx kernel. LaTeXML redefines \ref directly,
  // so \@setref is normally bypassed — but some packages call it directly.
  // The body below IS the latex.ltx kernel definition: if #1 is \relax
  // (undefined ref), show "??"; otherwise apply #2 to #1 with a \null guard.
  RawTeX!("\\def\\@setref#1#2#3{\\ifx#1\\relax ??\\else\\expandafter#2#1\\null\\fi}");

  // ======================================================================
  //  C.11.3 Bibliography and Citation
  // ======================================================================

  // Note that it's called \refname in LaTeX's article, but \bibname in report & book.
  // And likewise, mixed up in various other classes!

  // \thebibliography@ID empty default lives in `latex_constructs_rust_only.rs`
  // section 4 (per-bibliography runtime value is reassigned inside the
  // \bibliography constructor body at L2085).
  // Perl: latex_constructs.pool.ltxml L3891 — initial empty value
  def_macro_noop("\\the@lx@bibliography@ID")?;

  // `locked`, beyond Perl (which lets a raw `\def\bibliography` take over —
  // and then renders nothing): classes and packages redefine it to write
  // `\bibdata` to the `.aux` and `\@input{\jobname.bbl}` — a file only a
  // bibtex run produces (paper.cls:933 for sfee, ltugboat.cls:1683,
  // abntex2cite.sty:375, gbt7714.sty, the curve/fcavtex/nxuthesis/thuthesis/
  // uafthesis classes) — and the `.bib` list lives nowhere else (the `.aux`
  // is never re-read), so the reference list vanished at 0 errors. The
  // binding's route prefers a shipped `.bbl` and otherwise runs the `.bib`
  // session, which is what every such wrapper means; bindings outrank raw
  // (OXIDIZED_DESIGN_DIVERGENCES #236). A wrapper that extends the original
  // is refused with an Info, as `\thebibliography`'s is. The document's own
  // definition holds (OXIDIZED_DESIGN_DIVERGENCES #1589).
  DefMacro!(
    "\\bibliography Semiverbatim",
    r#"\lx@bibliography@ends@frontmatter\lx@ifusebbl{#1}{\input{\jobname.bbl}}{\lx@bibliography{#1}}"#
  );
  lock_against_files("\\bibliography");

  DefMacro!("\\lx@ifusebbl{}{}{}", sub[(bib_files_tks, bbl_clause, bib_clause)] {
    // Every `\bibliography` call is counted, for a package that asks whether one followed its own: bibentry's
    // `\nobibliography*` warns at the end when none did (bibentry.sty:74-79, whose `\def\bibliography` wrapper the
    // lock refuses; latexml_contrib bibentry_sty.rs). Witnesses 2505.07606 (`\nobibliography*` then the
    // `\bibliography`: no warning), 2210.16098 (the starless `\nobibliography`).
    assign_value(
      "lx_bibliography_calls",
      Stored::Int(lookup_int("lx_bibliography_calls") + 1),
      Some(Scope::Global),
    );
    let bib_files = Expand!(bib_files_tks).to_string();
    let jobname = Expand!(T_CS!("\\jobname")).to_string();
    if bib_files.is_empty() {
      // Perl stops here (`latex_constructs.pool.ltxml` L3901,
      // `return unless $bib_files;`) and so did this port — silently, in both
      // engines. But real `latex.ltx` ends `\bibliography` with an
      // UNCONDITIONAL `\@input@{\jobname.bbl}`, so `\bibliography{}` beside a
      // shipped `<jobname>.bbl` renders the full reference list under
      // pdflatex (measured: "References / [1] A. Uthor. A paper. 2020.", and
      // the `\cite` resolves to [1]). Following latex.ltx here recovers the
      // references instead of dropping them: 7 papers in the 2605+2606
      // sandboxes, including the GWTC-5 LIGO set, all of which ship a
      // jobname-matching `.bbl`. Witness 2605.27226 (repro
      // `docs/parity/bib_absence_2026-07-29/repros/f3_empty_arg_bbl/`).
      // OXIDIZED_DESIGN #86; audit family F3(a).
      if FindFile!(&jobname, type => "bbl").is_some() {
        return Ok(bbl_clause);
      }
      return Ok(Tokens!());
    }
    match bibliography_source(&bib_files, &jobname) {
      BibliographySource::Bbl => Ok(bbl_clause),
      BibliographySource::Bib => Ok(bib_clause),
      BibliographySource::Nothing => Ok(Tokens!()),
    }
  });

  AssignMapping!("BACKMATTER_ELEMENT", "ltx:bibliography" => "ltx:section");
  AssignMapping!("BACKMATTER_ELEMENT", "ltx:index"        => "ltx:section");

  // `class` is the state value `lx@bibliography@class` (Rust-only): a binding that needs a bibliography the
  // document does not print sets `ltx_nodisplay` in a group around it (biblatex's `\fullcite` with no
  // `\printbibliography`, biblatex_sty.rs `blx_unprinted_bibliography`). `#preamble` (Rust-only) is
  // `\lx@bibliography@preamble`, typeset after the heading as `\thebibliography`'s below: the `.bbl` a `.bib`
  // becomes is a `thebibliography` that typesets it (natbib.sty:1063-1066 `\bibpreamble`; biblatex's
  // `\printbibliography[prenote=…]`, biblatex.sty:10002). MakeBibliography appends the list after it.
  DefConstructor!("\\lx@bibliography [] Semiverbatim",
    "<ltx:bibliography files='#2' xml:id='#id' class='#bibclass' bibstyle='#bibstyle' citestyle='#citestyle' sort='#sort' lists='#lists'><ltx:title font='#titlefont' _force_font='true'>#title</ltx:title>#preamble</ltx:bibliography>",
    after_digest => sub[whatsit] {
      record_bibliography_normalfont()?;
      bgroup();
      begin_bibliography_clean(whatsit)?;
      digest_bibliography_preamble(whatsit)?;
      setup_pseudo_bibitem()?;
      let _ = egroup();
    },
    before_construct => sub[doc,whatsit] {
      adjust_bibliography_element(doc, whatsit)?;
    },
    after_construct => sub[doc,_whatsit] {
      doc.restore_floated_backmatter();
    },
    properties => sub[args] {
      // The chapterbib/bibunits unit name (`[#1]`) is a LIST IDENTIFIER, matched
      // against each `<ltx:bibref inlist=...>` to select the entries for this
      // per-unit bibliography, so `lists` must be the RAW source string. The unit
      // name is an included file's basename; `\lx@cb@unitname` explodes it to
      // catcode-12 OTHER tokens (so `_` is not a subscript — 1611.05798). But the
      // args here are DIGESTED, and a bare `.to_string()` would render that `_`
      // through the active OT1 font (slot 0x5F = `˙` U+02D9), giving
      // `lists="main˙paper"` while the citation side keeps `inlist="main_paper"`
      // (from the CITE_UNIT string) — the mismatch drops every entry (0 cited, empty
      // References). So `.revert()` to the source tokens FIRST, then `.to_string()`
      // — do NOT drop the revert. This matches Perl, which builds `lists` from the
      // arg's ToString (source `_`). Rust-only; witness arXiv 2605.15421 (0 -> 101).
      unpack_opt_ref!(args => unit_opt);
      let lists = match unit_opt.as_ref() {
        Some(u) => u.revert()?.to_string(),
        None => String::new(),
      };
      let mut props = stored_map!("lists" => Stored::String(pin(&lists)));
      if let Some(class) = lookup_value("lx@bibliography@class") {
        props.insert("bibclass", class);
      }
      Ok(props)
    }
  );

  // The style is a name, read Semiverbatim as `\bibliographystyle`'s is: digested, `SciPost_bibstyle` erred (2412.10240;
  // latex.ltx:17773 `\let\bibstyle\@gobble` typesets nothing; Perl pool:3972 `{}` the same, KNOWN_PERL_ERRORS #966). Guard:
  // `perfect_kernel_batch73a::bibstyle_name_is_not_typeset`.
  DefConstructor!("\\bibstyle Semiverbatim", sub[document, _whatsit, props] {
    let style = prop_string!(props, "style");
    set_bibstyle(&style);
    if let Some(mut bib) = document.findnode("//ltx:bibliography", None) {
      if let Some(Stored::String(bs)) = lookup_value("BIBSTYLE") {
        with(bs, |s| document.set_attribute(&mut bib, "bibstyle", s))?;
      }
      if let Some(Stored::String(cs)) = lookup_value("CITE_STYLE") {
        with(cs, |s| document.set_attribute(&mut bib, "citestyle", s))?;
      }
      if let Some(Stored::String(so)) = lookup_value("CITE_SORT") {
        with(so, |s| document.set_attribute(&mut bib, "sort", s))?;
      }
    }
  },
    after_digest => sub[whatsit] {
      let style = whatsit.get_property("style").map(|style| style.to_string()).unwrap_or_default();
      assign_value("BIBSTYLE", pin(&style), Some(Scope::Global));
      if let Some((cs, so)) = lookup_bibstyle_params(&style) {
        assign_value("CITE_STYLE", pin(cs), None);
        assign_value("CITE_SORT", pin(so), None);
      } else {
        Info!("unexpected", style, s!("Unknown bibstyle '{style}', it will be ignored"));
      }
    },
    properties => sub[args] {
      unpack_opt_ref!(args => style_opt);
      let style = style_opt.as_ref().map_or(String::new(), |s| s.to_string());
      Ok(stored_map!("style" => Stored::String(pin(crate::aux_record::noted_style().unwrap_or(style)))))
    }
  );

  // Record the bibliographystyle name globally BEFORE dispatching to \bibstyle,
  // so it reaches the <ltx:bibliography> node even when a package layer drops the
  // name at \bibstyle: natbib's `nobibstyle`/`[numbers]` does
  // `\let\bibstyle\@gobble`, and its author-year \bibstyle has no `\bibstyle@`
  // preset for a numeric style, so `\bibstyle{ieeetr}` otherwise vanishes.
  // The name's order (CITE_SORT, the `.bst`'s fact) goes with it: the node's `sort`, by which MakeBibliography numbers
  // an unsorted numeric style (ieeetr/IEEEtran/unsrt) in citation order (html_feedback #5930/#6095, the
  // natbib/revtex arm of #6294). CITE_STYLE is deliberately NOT set here —
  // natbib owns numbers-vs-author-year via its options.
  DefPrimitive!("\\lx@record@bibstyle{}", sub[(style)] {
    let style = crate::aux_record::note_style(&Expand!(style).to_string());
    record_bibstyle(&style, Some(Scope::Global));
  });
  // (a package's own default, which a document's `\bibliographystyle` replaces: abntex2cite)
  DefPrimitive!("\\lx@default@bibstyle{}", sub[(style)] {
    record_bibstyle(&Expand!(style).to_string(), Some(Scope::Global));
  });
  // A style named after its list (natbib's `\bibstyle` writes no attribute; the ICLR, ICML and AASTeX templates).
  DefMacro!("\\lx@late@bibstyle", sub[_args] {
    Ok(if lookup_int("n_bibliographies") > 0 { Tokens!(T_CS!("\\lx@set@bibstyle")) } else { Tokens!() })
  });
  DefConstructor!("\\lx@set@bibstyle", sub[document, _whatsit, props] {
    let (style, unit) = (prop_string!(props, "style"), prop_string!(props, "unit"));
    let sort = lookup_bibstyle_params(&style).map(|(_, sort)| sort);
    for mut bib in document.findnodes("//ltx:bibliography[@files]", None) {
      let lists = bib.get_attribute("lists");
      if lists.as_deref().unwrap_or(crate::aux_record::MAIN_UNIT) == unit
        && (bib.get_attribute("bibstyle").is_none() || crate::aux_record::last_style_wins()) {
        document.set_attribute(&mut bib, "bibstyle", &style)?;
        if let Some(sort) = sort {
          document.set_attribute(&mut bib, "sort", sort)?;
        }
      }
    }
  },
    properties => sub[_args] {
      Ok(stored_map!("style" => crate::aux_record::noted_style().unwrap_or_default(),
        "unit" => crate::aux_record::unit()))
    }
  );
  // `\bibliographystyle` only writes `\bibstyle{…}` to the .aux (latex.ltx:17779-17787), which the next run reads with
  // the meaning `\bibstyle` has then (natbib's `\bibstyle@<name>` hooks). So a `\bibstyle` let to `\bibliographystyle`
  // (1907.07592) writes the line once more and ends.
  // `\lx@aux@bibstyle` is that line, also where a class's own copy of the command writes it (`read_back_aux_text`).
  DefMacro!(
    "\\bibliographystyle Semiverbatim",
    "\\lx@aux@bibstyle{#1}"
  );
  DefMacro!(
    "\\lx@aux@bibstyle{}",
    "\\lx@record@bibstyle{#1}\\lx@read@bibstyle{#1}\\lx@late@bibstyle"
  );
  RawTeX!(r"\protected\def\lx@read@bibstyle#1{\let\lx@read@bibstyle\@gobble\bibstyle{#1}\let\lx@read@bibstyle\lx@reads@bibstyle}
\let\lx@reads@bibstyle\lx@read@bibstyle");

  DefConditional!("\\if@lx@inbibliography");
  // What a package typesets between the bibliography's heading and its list: natbib's
  // `thebibliography` runs `\bibpreamble` there (natbib.sty:1063-1066), which apacite extends with
  // `\bibliographyprenote` and `\nocitemeta`'s note (apacite.sty:1835-1850). Empty in the kernel;
  // natbib points it at `\bibpreamble`. Digested after the heading and before the list's `\bibitem`
  // redirection is armed (`setup_pseudo_bibitem`), it becomes the `Para.model` content the schema allows before
  // `ltx:biblist` (LaTeXML-structure.rnc:237). Perl never typesets it (KPE #325). Guard
  // `perfect_kernel_gemini::bibpreamble_is_printed`.
  DefMacro!("\\lx@bibliography@preamble", None);
  // Its counterpart at the list's end: natbib's `thebibliography` ends with `\bibitem@fin\bibpostamble`
  // before `\endlist` (natbib.sty:1079-1086). Empty in the kernel; natbib points it at `\bibpostamble`. A
  // preamble that opens an environment (`\begin{multicols}{2}`) is closed by its postamble
  // (`\end{multicols}`, 2009.08029); without it the environment outlived the bibliography and met the
  // `\endgroup` of `\end{thebibliography}`. Guard `perfect_kernel_batch64y::bibpostamble_closes_the_preamble`.
  DefMacro!("\\lx@bibliography@postamble", None);
  // A package's title for the bibliography, in place of `\bibsection`'s or `\refname`/`\bibname`
  // (`begin_bibliography_clean`): biblatex's `\printbibliography[title=…]` (biblatex.sty:9694), defined in its group.
  // Empty in the kernel.
  DefMacro!("\\lx@bibliography@title", None);
  // Should be an environment, but people seem to want to misuse it.
  DefConstructor!("\\thebibliography",
  "<ltx:bibliography xml:id='#id'><ltx:title font='#titlefont' _force_font='true' _own_title='#owntitle'>#title</ltx:title>#preamble<ltx:biblist>",
    before_digest => {
        before_digest_bibliography() },
    after_digest => sub[whatsit] {
      // NOTE that in some perverse situations (revtex?)
      // it seems to be allowable to omit the argument
      // It's ignorable for latexml anyway, so we'll just read it if its there.
      skip_spaces()?;
      if if_next(T_BEGIN!())? {
        read_arg(ExpansionLevel::Off)?;
      } else if let Some(token) = read_token()? {
        // TeX takes one token as the undelimited argument (revtex4.cls:5549 `[1]`, revtex4-1.cls:7308, natbib.sty:1063):
        // 1203.4144's placeholder `\bibitem` before `\bibitem{Moffatt}` is the widest label, as is
        // `\begin{thebibliography}9`'s 9. A `\bibitem` that opens an entry, or any other command, stays: Perl's
        // leniency for an omitted argument, where TeX would take the `\bibitem` and print the entry's key as text.
        let width = if token == T_CS!("\\bibitem") {
          !(if_next(T_BEGIN!())? || if_next(T_OTHER!("["))?)
        } else {
          matches!(token.get_catcode(), Catcode::LETTER | Catcode::OTHER)
        };
        if !width {
          unread_one(token);
        }
      }
      // The heading first, then the preamble, then the list's redirection — the order natbib's
      // `thebibliography` typesets them (natbib.sty:1063-1066), so a font switch in the preamble
      // (`\bibpreamble{\small …}`, apacite's `\bibliographytypesize`) reaches the entries but
      // not the title, whose font `begin_bibliography_clean` reads from its digested box.
      begin_bibliography_clean(whatsit)?;
      // a continuation's own title (`\refname`, the class's `\bibsection`), which its close drops when no heading
      // took its place (`drop_own_bibliography_heading`)
      if lookup_bool("lx_bibliography_is_continued") {
        whatsit.set_property("owntitle", "true");
      }
      digest_bibliography_preamble(whatsit)?;
      // Then the class's `\list` (article.cls:565-571, natbib.sty:1068), which runs `\@trivlist`'s additions.
      run_trivlist_hook()?;
      setup_pseudo_bibitem()?;
    },
    before_construct => sub[doc,whatsit] {
      adjust_bibliography_element(doc, whatsit)?;
    },
    locked => true
  );

  // Close the bibliography
  DefConstructor!("\\endthebibliography", sub[document,_whatsit,_props] {
    document.maybe_close_element("ltx:biblist")?;
    document.maybe_close_element("ltx:bibliography")?;
    document.restore_floated_backmatter();
  },
    before_digest => { Digest!(T_CS!("\\lx@bibliography@postamble"))? },
    // Disarm the `setupPseudoBibitem` redirection that `\thebibliography`
    // installed — the same three `\let`s `\restoring@bibitem` performs, minus
    // its trailing `\bibitem`. Perl (latex_constructs.pool.ltxml L4014-4017)
    // has no teardown: it relies on `\begin`/`\end{thebibliography}` popping
    // the group the `\let`s were made in. That covers hand-written
    // bibliographies, but NOT the bare-CS `\thebibliography …
    // \endthebibliography` pair that the biblatex `.bbl` rebuilder expanded to
    // (`bib_as_thebibliography`, replaced by the `.bbl` reader in batch 56jc),
    // which opens no group. There
    // the redirection outlived the bibliography, so the next `\par` — a blank
    // line after `\printbibliography` — still expanded to
    // `\par@in@bibliography` and deposited a stray empty `\save@bibitem{}`
    // OUTSIDE the biblist (`Error:malformed:ltx:bibitem <ltx:bibitem> isn't
    // allowed in <ltx:p>`, witness arXiv 2605.17646: 59 bibitems where Perl
    // and the `.bbl` both say 58).
    //
    // Restoring here is a no-op for the grouped case (the `\let`s are undone
    // again when the group pops) and for the bare `\thebibliography` with no
    // closer at all (this never runs) — the two shapes Perl's comment at
    // `\thebibliography` calls out. See KNOWN_PERL_ERRORS #57.
    //
    // Gated on still being armed, for the same reason `\restoring@bibitem`
    // only runs once: a real `\bibitem` inside the bibliography has already
    // restored all three, and an `\endthebibliography` reached with no arming
    // at all would otherwise copy an UNDEFINED `\save@par` onto `\par`.
    after_digest => sub[_whatsit] {
      boxed_entries::unbox_entries();
      if x_equals(&T_CS!("\\bibitem"), &T_CS!("\\restoring@bibitem")) {
        Let!("\\bibitem", "\\save@bibitem");
        Let!("\\par", "\\save@par");
        Let!("\\\\", "\\save@backbackslash");
      }
      // a heading inside it that no `\bibitem` followed (`\lx@bibliography@sectioned`) leaves nothing to continue: a
      // later lonely `\bibitem` is reported and a later bibliography numbers afresh (the bare pair ends with no group)
      interrupted_bibliography::end();
      Digest!("\\@lx@inbibliographyfalse")?;
    },
    locked=>true);
  Let!("\\saved@endthebibliography", "\\endthebibliography");
  // the kernel's own, for `\lx@mung@bibliography` when a class has `\let` its list over it
  Let!("\\lx@kernel@thebibliography", "\\thebibliography");
  // auto close the bibliography and contained biblist.
  // …and reopen a list for a `\bibitem` that follows what closed it: a float or a closed
  // list between the entries (a figure is no `ltx:biblist` child) left the next
  // `ltx:bibitem` with no list to go in — an Error, Perl's too (it declares `autoClose`
  // only, latex_constructs.pool.ltxml:4020), where pdflatex prints one list. Half
  // openability (Perl's fractional `autoOpen`, as `ltx:picture`'s) keeps it off every path
  // a full auto-opener serves: text in the bibliography still opens an `ltx:para`, only
  // the bibliography entries (`ltx:bibitem`, `ltx:bibentry`) open a list. Witnesses
  // astro-ph9806175, 2103.15495, 0801.2060.
  Tag!("ltx:biblist",      auto_open => 0.5, auto_close => true);
  // arXiv-fork: the bibliography joins the navigation TOC (its xml:id is
  // assigned by the bibliography machinery itself, so only inlist here) —
  // unless it is hidden (`ltx_nodisplay`, `lx@bibliography@class`).
  Tag!("ltx:bibliography", auto_close => true,
    after_open => sub[document, node] {
      if !node
        .get_attribute("class")
        .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_nodisplay"))
      {
        document.set_attribute(node, "inlist", "toc")?;
      }
      // opened by a `\bibitem` outside any bibliography (`\lx@mung@bibliography@pre{implicit}`)
      if lookup_bool("lx_bibliography_opened_implicitly") {
        assign_value("lx_bibliography_opened_implicitly", false, Some(Scope::Global));
        document.set_attribute(node, "_implicit", "true")?;
      }
      // …or reopened after a heading inside the author's `{thebibliography}` (`\lx@bibliography@sectioned`)
      if lookup_bool("lx_bibliography_opened_continued") {
        assign_value("lx_bibliography_opened_continued", false, Some(Scope::Global));
        document.set_attribute(node, "_continued", "true")?;
      }
    },
    after_close => sub[document, node] {
      prune_phantom_entries(document, node);
      remove_emptied_lists(document, node);
      let absorbed = absorb_bibliography_heading(document, node)?;
      if !absorbed && node.has_attribute("_implicit") {
        head_implicit_bibliography(document, node)?;
      }
      if node.has_attribute("_continued") {
        // a continuation the heading before it did not head (a `\paragraph{Note.}` and its text between the entries)
        // is the list going on, as pdflatex prints it: no `\refname` title, no entry in the TOC of its own
        if !absorbed {
          drop_own_bibliography_heading(document, node)?;
        }
        prune_interrupted_bibliography(document, node)?;
      }
    });
  // …and those a bibliography's close did not reach: after it (2403.05651's nested `{thebibliography}` ends the outer
  // one, the blank line before its `\end` makes an entry under `<document>`). None removes itself, so the close walk
  // reaches every open element (Document.pm:1243-1247).
  Tag!("ltx:document", after_close => sub[document, node] {
    prune_phantom_entries(document, node);
    remove_emptied_lists(document, node);
  });

  DefMacro!("\\par@in@bibliography", {
    // (a paragraph after the heading that interrupted the bibliography is the unit's)
    if bibliography_is_interrupted() {
      return Ok(Tokens!(T_CS!("\\save@par")));
    }
    skip_spaces()?;
    if let Some(tok) = read_token()? {
      // If next token is another \par, or a REAL \bibitem,
      // then this \par expands into what followed
      // Else, put it back, and start a bibitem.
      // …and `\item`, an entry start as `\bibitem` is (Perl latex_constructs.pool.ltxml:4041-4049 names `\par` and
      // `\bibitem` only): a blank line before it makes no entry of its own.
      // Only the bibliography's own list's `\item` (`{thebibliography}`'s): in one a `\bibitem` opened out of an author's
      // list (`\lx@mung@bibliography`) the `\item` is that list's, which keeps Perl's path.
      let own_item = tok == T_CS!("\\item") && !lookup_bool("lx_bibliography_from_list");
      if tok == T_CS!("\\par") || tok == T_CS!("\\bibitem") || own_item {
        Ok(Tokens!(tok))
      } else {
        unread_one(tok);
        Ok(Tokens!(T_CS!("\\lx@pseudo@bibitem")))
      }
    } else {
      Ok(Tokens!(T_CS!("\\lx@pseudo@bibitem")))
    }
  });
  // The entry the recovery opens for a paragraph no `\bibitem` or `\item` starts (Perl's `\save@bibitem{}`,
  // latex_constructs.pool.ltxml:4047): only a TeX `\item` or `\bibitem` steps the bibliography's counter, so it takes
  // an unnumbered id and no label — an aas `\references` paragraph prints none (aasms4.sty `\refpar`), a `.bbl`
  // preamble's none at all (2605.03143) — and pruning it, empty (`prune_phantom_entries`), leaves no gap.
  DefConstructor!("\\lx@pseudo@bibitem", "<ltx:bibitem xml:id='#id'><ltx:bibblock>",
    enter_horizontal => true,
    properties => { RefStepID!("@bibitem") },
    after_digest => sub[_whatsit] {
      // one right after another (blank lines around a float's material, 0801.2060): the first is empty, pruned
      // as `\lx@bibitem` prunes its empty predecessor (Perl #2403), not placed to be pruned later
      let empty_prev = with_box_list(|list| {
        list.last().is_some_and(|prev| matches!(prev.data(), DigestedData::Whatsit(ws)
          if ws.borrow().get_definition().get_cs().to_string() == "\\lx@pseudo@bibitem"))
      });
      if empty_prev {
        with_box_list_mut_vec(|list| { list.pop(); });
      }
    });
  def_macro_noop("\\vskip@in@bibliography Glue")?;
  // `\item[label]` is an entry printing `\makelabel{label}` as its label, stepping no counter, as latex.ltx's `\@item`
  // does (Perl's `\save@bibitem{}` left `[label]` in the text: KNOWN_PERL_ERRORS #1335; asl.cls 1005.4193, 0705.0395;
  // backref's 1211.3435). Its tags are Perl's for any list's `\item[label]` (latex_constructs.pool.ltxml:1380-1395).
  DefMacro!("\\item@in@bibliography", "\\@ifnextchar[\\lx@bibitem@item{\\save@bibitem{}}");
  DefConstructor!("\\lx@bibitem@item OptionalUndigested",
    "<ltx:bibitem xml:id='#id' _labelled='true'>#tags<ltx:bibblock>",
    enter_horizontal => true,
    reversion => "\\item[#1]",
    after_digest => sub[whatsit] {
      let pruned_prev = prune_empty_entry_before()?;
      let mut properties = if pruned_prev { RefCurrentID!("@bibitem")? } else { RefStepID!("@bibitem")? };
      if let Some(label) = whatsit.get_arg(1) && !label.is_empty()? {
        let mut tag_tokens = vec![T_BEGIN!(), T_CS!("\\let"), T_CS!("\\the@bibitem"), T_CS!("\\@empty"),
          T_CS!("\\def"), T_CS!("\\fnum@@bibitem"), T_BEGIN!(), T_CS!("\\makelabel"), T_BEGIN!()];
        let label = Revert!(label);
        let make_tags = make_tags_for(&label);
        tag_tokens.extend(label);
        tag_tokens.extend([T_END!(), T_END!()]);
        tag_tokens.extend(Invocation!(make_tags, vec![T_OTHER!("@bibitem")]).unlist());
        tag_tokens.push(T_END!());
        properties.insert("tags", digest(tag_tokens)?.into());
      }
      whatsit.set_properties(properties);
    });

  // If we hit a real \bibitem, put \par & \bibitem back to correct defn, and then \bibitem.
  // A bibitem with now key or label...
  //
  // Porting note: careful with the escaping rules. In perl we had a '\let\\\\\save@...'
  // but if we use the r## 'raw string literal' in Rust, the extra \\ escape is not needed.
  DefMacro!(
    "\\restoring@bibitem",
    r#"\let\bibitem\save@bibitem\let\par\save@par\let\\\save@backbackslash\bibitem"#
  );

  // Perl latex_constructs.pool.ltxml L4126 uses parent counter `@lx@bibliography`
  // (declared at L3890). The `@lx@` prefix prevents the counter helper macro
  // `\the<parent>` from colliding with `\thebibliography` (the env constructor).
  NewCounter!("@bibitem", "@lx@bibliography", idprefix => "bib");
  DefMacro!("\\the@bibitem", "\\arabic{@bibitem}");
  DefMacro!("\\@biblabel{}", "[#1]");
  DefMacro!("\\fnum@@bibitem", "{\\@biblabel{\\the@bibitem}}");
  // Hack for abused bibliographies; see below
  DefMacro!(
    "\\bibitem",
    r#"\if@lx@inbibliography\lx@bibliography@resume\else\expandafter\lx@mung@bibliography\expandafter{\@currenvir}\fi\lx@bibitem@autoloads"#,
    locked=>true);
  // (the heading was in a group of its own, which has ended: `\begin{small}…\section*{Books}\end{small}\bibitem`)
  DefMacro!("\\lx@bibliography@resume", {
    if bibliography_is_interrupted() {
      mouth::tokenize_internal(r"\expandafter\lx@mung@bibliography\expandafter{\@currenvir}")
    } else {
      Tokens!()
    }
  });
  // latex.ltx:17745's, which a refused one is compared with (bibcite_store.rs `records_are_latex`)
  DefMacro!("\\lx@latex@bibitem", "\\@ifnextchar[\\@lbibitem\\@bibitem");
  // An autoload the `[label]` calls loads its package before the entry is read, where Perl's digestion of the label
  // as the `\lx@bibitem`'s argument loaded it (latex_constructs.pool.ltxml:4134): the label is typeset only in the
  // entry's tags, where a package load came too late — the binding of crckapb.sty gives its bibliography's
  // `\citeauthoryear` to natbib (OXIDIZED_DESIGN_DIVERGENCES #731), whose parser, loaded inside the tags, took the
  // label `\the@bibitem` as its own number, `\NAT@wrout{\the@bibitem}` for ever (astro-ph0007279: Fatal
  // Stomach:Recursion). A package that takes `\bibitem` over (natbib) reads the entry itself. The label is peeked,
  // and put back as it was; a `\par` ends the peek, as it ends the non-long `\@lbibitem`'s argument (latex.ltx).
  DefMacro!("\\lx@bibitem@autoloads", {
    let kernel_bibitem = lookup_meaning(&T_CS!("\\bibitem"));
    let par = T_CS!("\\par");
    let mut peeked: Vec<Token> = Vec::new();
    let mut fired = false;
    if let Some(open) = read_token()? {
      peeked.push(open);
      if open == T_OTHER!("[") {
        let mut level = 0usize;
        while let Some(t) = read_token()? {
          peeked.push(t);
          match t.get_catcode() {
            Catcode::BEGIN => level += 1,
            Catcode::END => level = level.saturating_sub(1),
            _ if level == 0 && t == T_OTHER!("]") => break,
            _ if t == par => break,
            _ => {},
          }
          if let Some(package) = crate::tex::unfired_autoload_package(&t) {
            crate::tex::fire_autoload(&t, &package)?;
            fired = true;
          }
        }
      }
    }
    unread(Tokens::new(peeked));
    let taken_over = fired && !matches!((lookup_meaning(&T_CS!("\\bibitem")), kernel_bibitem),
      (Some(Stored::Expandable(now)), Some(Stored::Expandable(before))) if Rc::ptr_eq(&now, &before));
    Ok(Tokens!(if taken_over { T_CS!("\\bibitem") } else { T_CS!("\\lx@bibitem") }))
  });
  // Perl latex_constructs.pool.ltxml L4134-4162: enterHorizontal => 1 + afterDigest. The `[label]` is read
  // undigested (Perl `[]` digests it): it is typeset only in the entry's tags, each form where TeX prints it
  // (OXIDIZED_DESIGN_DIVERGENCES #750).
  DefConstructor!("\\lx@bibitem OptionalUndigested Semiverbatim",
    "<ltx:bibitem key='#key' xml:id='#id' _labelled='#labelled'>#tags<ltx:bibblock>",
    enter_horizontal => true,
    after_digest => sub[whatsit] {
      let pruned_prev = prune_empty_entry_before()?;
      let tag_opt = whatsit.get_arg(1);
      let key = if let Some(key) = whatsit.get_arg(2) {
        clean_bib_key(&key.to_string())
      } else { String::default() };
      if let Some(tag) = tag_opt {
        let mut properties = if pruned_prev {
          RefCurrentID!("@bibitem")?
        } else {
          RefStepID!("@bibitem")?
        };
        properties.insert("key", key.clone().into());
        // the author's own label (`\bibitem[Baker(2001)]{}`): a printed entry however empty (`is_phantom_entry`)
        properties.insert("labelled", "true".into());
        // The label is typeset where TeX prints it, form by form. The entry's own label, `\fnum@@bibitem` =
        // `{\@biblabel{\the@bibitem}}`, is printed here, as `\@lbibitem`'s `\item[\@biblabel{#1}\hfill]`
        // (latex.ltx:17746-17749). The forms a reference prints (refnum, …) are TeX's `\b@key`, which `\@lbibitem`
        // writes to the .aux (`\bibcite{key}{label}`) and only a `\cite` of the key expands: typeset only once some
        // `\cite` prints the key (`cite_prints_keys`), at once when one already has, through the deferred-print list
        // `b@key` (latexml_core `defer_print`; OXIDIZED_DESIGN_DIVERGENCES #750). Under mn2e/mnras without natbib
        // (`\def\@biblabel#1{}`, mn2e.cls:1370, mnras.cls:1636) a `\bibitem[\protect\citeauthoryear{…}{…}]{key}`
        // label errs only where a `\cite` prints it, as in pdflatex (0812.1037, 1105.2318, 1306.6339, 1508.03599). Perl
        // (latex_constructs.pool.ltxml:4096-4102) digests every form here. Repros index-bib/bibitem_label_*.
        // Under natbib (its own or any copy: `\NAT@ifcmd`, natbib.sty:809) the label is natbib's to parse at the
        // `\bibitem` (`\@lbibitem` writes the parsed author and year; `\citeauthoryear` is its delimited parser,
        // natbib.sty:1014 `#1#2#3(@)(@)\@nil#4`): no `\cite` expands the raw label. It is digested here once, as the
        // optional argument it was before 70c, and the tags are made from what it digested to, all forms at once;
        // read raw, out of that context, a copy's parser reads past the label's end (1003.3017's natbib_vw.sty:622;
        // repro index-bib/mn2e_natbib_copy/natbib_copy_citeauthoryear_label_cited, pdflatex and Perl 0 errors).
        if lookup_meaning(&T_CS!("\\NAT@ifcmd")).is_some() {
          let label = digest(Revert!(tag))?;
          let mut tag_tokens = vec![T_BEGIN!(), T_CS!("\\def"), T_CS!("\\the@bibitem"), T_BEGIN!()];
          let label = Revert!(label);
          let make_tags = make_tags_for(&label);
          tag_tokens.extend(label);
          tag_tokens.push(T_END!());
          tag_tokens.extend(Invocation!(make_tags, vec![T_OTHER!("@bibitem")]).unlist());
          tag_tokens.push(T_END!());
          properties.insert("tags", digest(tag_tokens)?.into());
          whatsit.set_properties(properties);
          return Ok(Vec::new());
        }
        let mut define_label = vec![T_CS!("\\def"), T_CS!("\\the@bibitem"), T_BEGIN!()];
        define_label.extend(Revert!(tag));
        define_label.push(T_END!());
        let mut printed_here = Vec::new();
        // `\b@key` is the label as the `.aux` holds it, expanded at the `\bibitem` under `\let\protect\noexpand`
        // (`\@lbibitem`'s `\write`, latex.ltx:17746-17749): a `.bbl` read in a group (`{\small\bibliography{…}}`)
        // takes alpha.bst's `\etalchar` with it before a later `\cite` (1101.1169, 2402.10127, 2203.12786); a
        // `\protect`ed `\citeauthoryear` still waits for the `\cite`. Repro index-bib/etalchar_grouped.
        // Only `\if@filesw`: under `\nofiles` nothing is written, and a `\cite` reads the raw label (astro-ph0207376).
        let written = expand_written_label(Revert!(tag))?;
        bibcite_store::confirm(&key, Some(&written));
        // A class whose `\@lbibitem` never typesets the label ([`BIBITEM_LABEL_UNTYPESET`]): the entry's tags are its
        // data, digested under the `.bib` field leniency (OXIDIZED_DESIGN_DIVERGENCES #1335; 2311.01721); what a `\cite`
        // prints stays typeset, with TeX's errors.
        let as_data = lookup_bool(BIBITEM_LABEL_UNTYPESET);
        let mut printed_by_cite = vec![T_CS!("\\begingroup")];
        if as_data {
          printed_by_cite.push(T_CS!("\\lx@bibitem@label@typeset"));
        }
        printed_by_cite.extend(cited_label_macros(&key));
        printed_by_cite.extend([T_CS!("\\def"), T_CS!("\\the@bibitem"), T_BEGIN!()]);
        printed_by_cite.extend(written.unlist());
        printed_by_cite.extend(bibcite_label_end());
        printed_by_cite.push(T_END!());
        let mut cite_forms = false;
        for (here, form) in tag_forms(&Tokens!(T_OTHER!("@bibitem")), label_can_act(&Revert!(tag)))? {
          if here {
            printed_here.extend(form.unlist());
          } else {
            cite_forms = true;
            printed_by_cite.extend(form.unlist());
          }
        }
        printed_by_cite.push(T_CS!("\\endgroup"));
        let mut tag_tokens = vec![T_BEGIN!()];
        tag_tokens.extend(define_label);
        tag_tokens.extend([T_CS!("\\lx@tags"), T_BEGIN!()]);
        tag_tokens.extend(printed_here);
        if cite_forms {
          tag_tokens.extend(deferred_print_tokens(&cite_list(&key), Tokens::new(printed_by_cite)).unlist());
        }
        tag_tokens.extend([T_END!(), T_END!()]);
        let tags = if as_data { digest_bib_field_data(&key, tag_tokens) } else { digest(tag_tokens) };
        properties.insert("tags", tags?.into());
        whatsit.set_properties(properties);
      } else {
        bibcite_store::confirm(&key, None);
        let mut properties = RefStepCounter!("@bibitem")?;
        properties.insert("key", key.into());
        whatsit.set_properties(properties);
      }
    }
  );

  // A `\cite`'s form of the label is typeset whatever the class: the entry's data leniency ends (`BIBITEM_LABEL_UNTYPESET`).
  DefPrimitive!("\\lx@bibitem@label@typeset", {
    assign_value(::latexml_core::gullet::BIB_FIELD_DATA, Stored::None, None);
  });

  // Prune a phantom keyless bibitem auto-opened for `.bbl` PREAMBLE content — the macro
  // definitions / blank line an ACM-Reference-Format-style `.bbl` places between
  // `\begin{thebibliography}` and the first `\bibitem`. The blank line makes
  // `\par@in@bibliography` open a keyless `\lx@bibitem` for that preamble, rendering as a
  // spurious empty "(N)" entry before the real references. The digest-time prune in the
  // `\lx@bibitem` afterDigest only inspects the IMMEDIATELY-previous box, which the
  // preamble whitespace displaces, so it misses this one — scrub it here after
  // construction instead. The phantom: a keyless, unlabelled bibitem whose `<bibblock>`s hold no
  // text and no element but a page break (`is_phantom_entry`). SHARED with Perl (both engines emit
  // it) — a surpass. Witness arXiv 2605.03143. OXIDIZED_DESIGN #155. Done when the bibliography
  // closes (`prune_phantom_entries`), not in the entry's own close: a node its after-close hook
  // removes ends the document's close walk there (Document.pm:1243-1247, `parentNode` of a
  // removed node is a fragment), leaving the lists and the bibliography above it unclosed.

  // The bibliography a natbib `\bibitem` in no list opened (natbib_sty.rs `\lx@NAT@bibitem@check`): each later
  // `\bibitem` there is as lonely as the first (LaTeX's "Lonely \item"; repro index-bib/natbib_bibitem_in_document_body).
  DefPrimitive!("\\lx@bibliography@lonely", {
    assign_value("lx_bibliography_lonely", true, Some(Scope::Global));
  });
  // …until the next sectioning command, which closes it (`ltx:bibliography` auto-closes): a `\bibitem` after that is
  // lonely again and opens one of its own, one Error each as LaTeX's (a natbib `\bibitem` before and after a `\section`:
  // pdflatex 2). Read at digestion, where the bibliography's close (a construction) cannot tell it. The hook also runs
  // from `\maketitle` (sect05.rs `\lx@maketitle@body`), after which a `\bibitem` is as lonely. Repros
  // index-bib/natbib_bibitem_in_document_body, index-bib/natbib_bibitem_in_size_environment_twice; guard
  // `natbib_bibitem_in_the_document_body_is_reported`.
  DefPrimitive!("\\lx@bibliography@unlonely", {
    if lookup_bool("lx_bibliography_lonely") {
      assign_value("lx_bibliography_lonely", false, Some(Scope::Global));
      Digest!("\\@lx@inbibliographyfalse")?;
      // natbib's pending entry stop (`\BibitemShut{NoStop}`'s `\@bibstop`, natbib.sty:880-905) goes with it: the
      // bibliography's `\lx@bibliography@postamble` that would have spent it never runs, and the next `\bibitem`'s
      // `\bibitem@fin` would put the first bibliography's "." at the head of the second.
      Let!("\\@bibstop", "\\@undefined");
      if x_equals(&T_CS!("\\bibitem"), &T_CS!("\\restoring@bibitem")) {
        Let!("\\bibitem", "\\save@bibitem");
        Let!("\\par", "\\save@par");
        Let!("\\\\", "\\save@backbackslash");
      }
    }
  });
  AddToMacro!("\\lx@startsection@hook", "\\lx@bibliography@unlonely");
  // A heading inside an open bibliography, whatever environment holds its entries (a `{footnotesize}` in
  // `{thebibliography}`, 0910.4114; an author's list in aasms4, 2301.05139; an `{enumerate}`, gr-qc0509039;
  // `\section*{References}` right after `\begin{thebibliography}`, mostly revtex4/4-1 papers; a topical
  // `\section*`/`\subsection*` between groups of entries, hep-th0109182): pdflatex prints
  // it inside the list and the entries after it stay the list's; here the unit closes the bibliography
  // (`ltx:bibliography` auto-closes), so the bibliography state ends with it — the `\bibitem` after it opens the next
  // bibliography in that unit (`\lx@mung@bibliography`), which takes its heading (`absorb_bibliography_heading`) and the
  // author's `\end{thebibliography}` closes once. Perl keeps `\if@lx@inbibliography` and errs on every later entry
  // (`<ltx:bibitem> isn't allowed in <ltx:section>`, KNOWN_PERL_ERRORS #855). Witnesses 1702.06834, 2402.15720,
  // 2110.15342 (`\section*`), 2307.13534 (`\subsection*`), hep-th0109182; repro index-bib/heading_inside_thebibliography;
  // guards `perfect_kernel_batch68w::heading_inside_thebibliography_*`.
  DefPrimitive!("\\lx@bibliography@sectioned", {
    if x_equals(&T_CS!("\\if@lx@inbibliography"), &T_CS!("\\iftrue")) && !bibliography_is_interrupted() {
      Digest!("\\@lx@inbibliographyfalse")?;
      interrupted_bibliography::interrupt();
      // A bibliography interrupted before its first entry (nothing digested in it yet, `holds_nothing_yet`, nor
      // `@bibitem` stepped; not itself a continuation) is the pruned one (`prune_interrupted_bibliography`): the
      // continuation takes its number (`begin_bibliography_clean`), so its entries are `bib.bibN`, as in the one
      // bibliography pdflatex prints (Perl's ids are fixed at digestion, latex_constructs.pool.ltxml:3877-3883).
      // `@bibitem` alone misses a labelled `\bibitem[S01]{a}` (`RefStepID`) and a paragraph's entry.
      let interrupted_empty = CounterValue!("@bibitem").value_of() == 0
        && !lookup_bool("lx_bibliography_is_continued")
        && holds_nothing_yet();
      assign_value("lx_bibliography_sectioned_empty", interrupted_empty, Some(Scope::Global));
      // the stop the entry before the heading asked for (natbib's `\BibitemShut`, natbib.sty:880-905) ends that entry,
      // which the next `\bibitem`'s `\bibitem@fin` would put at the head of the next bibliography's first
      if is_defined_token(&T_CS!("\\bibitem@fin")) {
        Digest!("\\bibitem@fin")?;
      }
      Let!("\\@bibstop", "\\@undefined");
      if x_equals(&T_CS!("\\bibitem"), &T_CS!("\\restoring@bibitem")) {
        Let!("\\bibitem", "\\save@bibitem");
        Let!("\\par", "\\save@par");
        Let!("\\\\", "\\save@backbackslash");
      }
    }
  });
  AddToMacro!("\\lx@startsection@hook", "\\lx@bibliography@sectioned");
  // The bibliography a `\bibitem` opens out of an author's list, in the group standing for that list (below): an
  // `\item` there is that list's, on Perl's path, not one of the bibliography's own (hep-ph9804413's `{enumerate}` of
  // `\bibitem`s; repro index-bib/kernel_bibitem_list_items_stay).
  DefPrimitive!("\\lx@bibliography@from@list", {
    assign_value("lx_bibliography_from_list", true, None);
  });
  DefPrimitive!("\\lx@bibliography@goes@on", { interrupted_bibliography::resume() });
  // This attempts to handle the case where folks put \bibitem's within an enumerate or such.
  // We try to close the list and open the bibliography
  DefMacro!("\\lx@mung@bibliography{}", sub[(env)] {
    let tag = env.to_string();
    let mut tokens = Vec::new();
    let continued = bibliography_is_interrupted();
    // A bibliography a heading interrupted goes on: what its environment needed was done when it was opened, and its end
    // is that environment's (`\end{thebibliography}`, `\end{enumerate}`).
    let goes_on = continued
      && (lookup_bool("lx_bibliography_from_list")
        || !matches!(tag.as_str(), "enumerate" | "itemize" | "description"));
    let opened_in = if goes_on { "" } else { tag.as_str() };
    // If we're in some sort of list environment, maybe we can recover
    if opened_in == "enumerate" || opened_in == "itemize" || opened_in == "description" {
      // Ending the list ends its group, with the definitions the author made in it, which TeX keeps until their own
      // `\end{<list>}` (2205.07302: a `\newcommand{\enquote}` in the `{description}`; RED repro
      // index-bib/bibitem_list_local_definition — the list's whole body is one captured whatsit).
      tokens.extend(Invocation!("\\end", vec![env.clone()]).unlist());
      tokens.extend(vec![
        // the group the author's `\end{<list>}` closes, its own having been ended above, which also undoes the
        // `\let`s, so a later list of that kind is itself again (KNOWN_PERL_ERRORS #513)
        T_CS!("\\begingroup"),
        T_CS!("\\lx@bibliography@from@list"),
        T_CS!("\\let"),
        T_CS!(format!("\\end{tag}")),
        T_CS!("\\endthebibliography"),
        T_CS!("\\let"),
        T_CS!(format!("\\end{{{tag}}}")),
        T_CS!("\\end{thebibliography}"),
      ]);
    }
    // else ? it probably isn't going to work??
    else if opened_in == "thebibliography" {
      // (OXIDIZED_DESIGN_DIVERGENCES #484, KNOWN_PERL_ERRORS #569) In `{thebibliography}` with no bibliography open,
      // the class's own list stands in the kernel's:
      // `\let\thebibliography\bibreferences` (ajour, cjour, IEEE-Con-Sys-mag: 0711.2301, astro-ph0005341, 2310.12571;
      // `\let` ignores the lock, State.pm assignMeaning), whose list reopened here per `\bibitem`, nested without end
      // (Perl --includestyles: the same loop; run 336's PushbackLimit Fatals). Its own end closes its list now
      // (ajour.cls/cjour.cls `\endreferences` = `\endlist`), the kernel's bibliography making the environment's end
      // its own (`before_digest_bibliography`).
      tokens.push(T_CS!("\\endthebibliography"));
    }
    // In another environment (a class's `{references}` list: astro-ph0002202, gr-qc0207046; an author's
    // `\begin{list}{}{}`), its end closes the kernel's bibliography first and then runs as its own (the class's `\endlist`
    // ending its list's frame), so what follows the environment follows the bibliography, as pdflatex prints it
    // (OXIDIZED_DESIGN_DIVERGENCES #484, KNOWN_PERL_ERRORS #569). The saved end is `\csname end<env>\endcsname`,
    // `\relax` for an environment with none (`{small}`).
    else if !opened_in.is_empty() {
      // saved once per environment, as its own marker says (`lx@mung@saved@<env>@done`): a second `\bibitem` that
      // opens a bibliography in the same one (after a `\section` closed the first) must not save the end it made,
      // which would call itself — nor may the saved end itself be the test, being `\relax` for an environment with
      // none (`{small}`). Repros index-bib/natbib_bibitem_in_document_body (`\enddocument`) and
      // index-bib/natbib_bibitem_in_size_environment_twice (`{small}`).
      tokens.extend(mouth::tokenize_internal(TeXString::assembled(format!(
        r"\expandafter\ifx\csname lx@mung@saved@{tag}@done\endcsname\relax\expandafter\let\csname lx@mung@saved@{tag}@done\endcsname\@empty\expandafter\let\csname lx@mung@saved@end@{tag}\expandafter\endcsname\csname end{tag}\endcsname\expandafter\def\csname end{tag}\endcsname{{\saved@endthebibliography\csname lx@mung@saved@end@{tag}\endcsname}}\fi"
      ))).unlist());
    }
    // Then open the kernel's bibliography: not `\thebibliography`, which a class's `\let` may have made its own list
    // (the loop above). Opened by the `\bibitem` alone — not by an author's `{thebibliography}` — it is headed as the
    // PDF heads it, not with `\refname` (`head_implicit_bibliography`).
    tokens.extend(mouth::tokenize_internal(TeXString::assembled(
      r"\let\lx@mung@saved@bibliography\bibliography\let\lx@mung@saved@bibliographystyle\bibliographystyle".to_string(),
    )).unlist());
    tokens.push(T_CS!("\\lx@mung@bibliography@pre"));
    tokens.push(T_BEGIN!());
    if tag != "thebibliography" {
      tokens.extend(Explode!("implicit "));
    }
    // …and the list that environment opened is closed first, when the `\bibitem` is in it: Kluwer's
    // `\normallatexbib` `{chapthebibliography}` is `\section*{References}`, a `\list` and an `\item[]` the entries are
    // typeset in (cargese.cls:1859-1890; kapproc.cls, edbk.sty alike), so the bibliography opened inside that item —
    // `<ltx:section>`/`<ltx:bibliography> isn't allowed in <ltx:item>`, Perl's too (KNOWN_PERL_ERRORS #887); its entries
    // are the bibliography's, as in the PDF. The class's `\endlist` then finds it closed (`\endlx@list` closes only
    // what is open). Witnesses hep-th0212109 (cargese), cond-mat0112379 cond-mat0110649 (kapproc), cond-mat0002157
    // (edbk); repro index-bib/kluwer_chapthebibliography; guard
    // `perfect_kernel_batch69a::kluwer_chapthebibliography_closes_its_list`.
    if !matches!(tag.as_str(), "" | "thebibliography" | "enumerate" | "itemize" | "description")
      && lookup_string("lx@list@currenvir") == tag
    {
      tokens.extend(Explode!("list "));
    }
    if continued {
      tokens.extend(Explode!("continued"));
    }
    tokens.push(T_END!());
    if continued {
      tokens.push(T_CS!("\\lx@bibliography@goes@on"));
    }
    tokens.push(T_CS!("\\lx@kernel@thebibliography"));
    // The continuation is entered by `\lx@bibitem`, not by the `\bibitem` its setup armed (`setup_pseudo_bibitem`):
    // what that `\restoring@bibitem` undoes is undone here, or every later blank line or `\\` in an entry would open
    // an entry of its own (`\section*{References}\bibitem{a} A.,\\ J. 1.` and an erratum paragraph: one entry, as
    // without the heading; hep-th0109182 [17]).
    if continued {
      tokens.extend(mouth::tokenize_internal(TeXString::assembled(
        r"\let\bibitem\save@bibitem\let\par\save@par\let\\\save@backbackslash".to_string(),
      )).unlist());
    }
    // …whose setup (`before_digest_bibliography`, Perl latex_constructs.pool.ltxml:3839-3840) makes `\bibliography` and
    // `\bibliographystyle` do nothing, for the bibliography environment's group. Opened here without one of its own,
    // that would last to the end of the enclosing group — the document's — and drop the author's real bibliography
    // read later from the `.bbl` (Perl drops it too for the kernel's `\bibitem`); they are theirs again, so that
    // bibliography opens its own `{thebibliography}`, as pdflatex prints it. Repros
    // index-bib/natbib_bibitem_then_real_bibliography, index-bib/kernel_bibitem_then_real_bibliography.
    tokens.extend(mouth::tokenize_internal(TeXString::assembled(
      r"\let\bibliography\lx@mung@saved@bibliography\let\bibliographystyle\lx@mung@saved@bibliographystyle".to_string(),
    )).unlist());
    // A bibliography opened for a `\bibitem` outside `{thebibliography}` ends where the environment around it does (or
    // the document, or a heading), never at a bibliography list's own end: what that end does — natbib's
    // `\bibitem@fin` stop (natbib.sty:1080) — is not done (`lx_bibliography_no_list_end`). Guards
    // `perfect_kernel_batch64ze::natbib_lonely_entries_spend_no_stop`,
    // `perfect_kernel_batch64ze::natbib_lonely_entry_closed_by_its_environment_spends_no_stop`.
    if tag != "thebibliography" && !continued {
      tokens.push(T_CS!("\\lx@bibliography@nolistend"));
    }
    Ok(Tokens::new(tokens))
  });
  DefPrimitive!("\\lx@bibliography@nolistend", {
    assign_value("lx_bibliography_no_list_end", true, Some(Scope::Global));
  });
  // Perl: maybeCloseElement($tag) if tag =~ /^ltx:(?:itemize|enumerate|description)$/
  // The unit the `\bibitem` opens the bibliography in is marked: the PDF prints its heading over the entries, the
  // bibliography's own being LaTeXML's (`absorb_bibliography_heading`).
  DefConstructor!("\\lx@mung@bibliography@pre{}", sub[document, args, _props] {
    // whether the bibliography opened next is the `\bibitem`'s own (`head_implicit_bibliography`): set
    // afresh here, so one that failed to open is not taken for the next
    let how = args.first().and_then(|a| a.as_ref()).map(|a| a.to_string()).unwrap_or_default();
    let how: Vec<&str> = how.split_whitespace().collect();
    assign_value("lx_bibliography_opened_implicitly", how.contains(&"implicit"), Some(Scope::Global));
    assign_value("lx_bibliography_opened_continued", how.contains(&"continued"), Some(Scope::Global));
    let parent     = document.get_node();
    let tag_sym    = model::get_node_qname(parent);
    let closed = with(tag_sym, |tag|
      if tag == "ltx:itemize" || tag == "ltx:enumerate" || tag == "ltx:description" {
        document.maybe_close_element(tag)
      } else { Ok(None) }
    )?;
    // the environment's own list, from inside its item (`\lx@mung@bibliography`) — unless that list was the insertion
    // point, closed above (a list around it is not the environment's)
    if closed.is_none() && how.contains(&"list") {
      let mut node = Some(document.get_node().clone());
      while let Some(current) = node {
        let qname = model::get_node_qname(&current);
        if qname == pin!("ltx:itemize") || qname == pin!("ltx:enumerate") || qname == pin!("ltx:description") {
          document.close_node_internal(&current)?;
          // holding only the class's `\item[]`, it was the entries' frame alone
          if is_empty_block(&current) {
            document.remove_node(current);
          }
          break;
        }
        if !document::can_auto_close(&current) {
          break;
        }
        node = current.get_parent();
      }
    }
    let mut node = Some(document.get_node().clone());
    while let Some(current) = node {
      if is_heading_unit(&current) {
        let mut unit = current;
        document.set_attribute(&mut unit, "_bibliography_opened", "true")?;
        break;
      }
      node = current.get_parent();
    }
  });

  // Perl latex_constructs.pool.ltxml L4187-4189: enterHorizontal => 1.
  DefConstructor!("\\lx@bibnewblock", sub[document] {
  if document.is_openable("ltx:bibblock") {
    document.open_element("ltx:bibblock",None,None)?;
  }}, enter_horizontal => true);
  Let!("\\newblock", "\\lx@bibnewblock");
  Tag!("ltx:bibitem",  auto_open => true, auto_close => true);
  Tag!("ltx:bibblock", auto_open => true, auto_close => true);
  // NOTE: `ltx:block` deliberately has NO `auto_close` Tag, matching Perl (no
  // `Tag('ltx:block', autoClose=>1)` anywhere in the .ltxml sources). An
  // author's explicit `<ltx:block>` wrapper — e.g. a `DefEnvironment` body
  // template `<ltx:block>#body</ltx:block>` — must survive a paragraph break in
  // its body, holding the successive `<ltx:p>`s (issue #508). A prior blanket
  // `auto_close => true` here let `\par`'s `maybe_close_element("ltx:para")`
  // climb through such a block and over-close it, splitting the body — the #508
  // bug. It was added to mask a wayward `<ltx:block>` in `insert_block` (arXiv
  // 2302.11635), but Perl's `insertBlock` (TeX_Box.pool L516) produces that same
  // plain `<ltx:block>` and Perl reports the identical malformed-close there —
  // so the blanket Tag was an unfaithful band-aid, not parity. See
  // `base_utilities.rs::insert_block`.

  //----------------------------------------------------------------------
  // We've got the same problem as LaTeX: Lather, Rinse, Repeat.
  // It would be nice to know the bib info at digestion time
  //  * whether author lists will collapse
  //  * whether there are "a","b".. extensions on the year.
  // We could process the bibliography first, (IF it is a separate *.bib!)
  // but won't know which entries are included (and so can't resolve the a/b/c..)
  // until we've finished looking at (all of) the source(s) that will refer to them!
  //
  // We can do this in 2 passes, however
  //  (1) convert (latexml) both the source document(s) and the bibliography
  //  (2) extract the required bibitems and integrate (latexmlpost) it into the documents.
  // [Note that for mult-document sites, step (2) becomes 2 stages: scan and integrate]
  //
  // Here's the general layout.
  //   <ltx:cite> contains everything that the citations produce,
  //     including parens, pre-note, punctunation that precede the <ltx:bibcite>
  //     and punctuation, post-note, parens, that follow it.
  //   <ltx:bibcite show="string" bibrefs="keys" sep="" yysep="">phrases</ltx:bibcite>
  //     encodes the actual citation.
  //
  //     bibrefs : lists the bibliographic keys that will be used
  //     show    : gives the pattern for formatting using data from the bibliography
  //       It can contain:
  //         authors or fullauthors
  //         year
  //         number
  //         phrase1,phrase2,... selects one of the phrases from the content of the <ltx:bibref>
  //     This format is used as follows:
  //       If author and year is present, and a subset of the citations share the same authors,
  //         then the format is used, but the year is repeated for each citation in the subset,
  //         as a link to the bib entry.
  //       Otherwise, the format is applied to each entry.
  //
  // The design is intended to support natbib, as well as plain LaTeX.

  AssignValue!("CITE_STYLE", "numbers");
  AssignValue!("CITE_OPEN", T_OTHER!("["));
  AssignValue!("CITE_CLOSE", T_OTHER!("]"));
  AssignValue!("CITE_SEPARATOR", T_OTHER!(","));
  AssignValue!("CITE_YY_SEPARATOR", T_OTHER!(","));
  AssignValue!("CITE_NOTE_SEPARATOR", T_OTHER!(","));

  // Perl latex_constructs.pool.ltxml L4238: `\@cite{#1}{#2}` — kernel default
  // citation formatter, wraps `#1` (citation list) + optional `#2` (note) in
  // brackets via `\if@tempswa`. Used by `\@citex` (latex_dump.pool.ltxml).
  // The dump path captures this body, but the NODUMP path lacks it — port
  // here for source-org parity (CLAUDE.md priority 3).
  DefMacro!("\\@cite{}{}", "[{#1\\if@tempswa , #2\\fi}]");

  // Perl latex_constructs.pool.ltxml:4182: DefConstructor('\@@cite []{}', ...,
  //   alias => '\cite', mode => 'restricted_horizontal', enterHorizontal => 1)
  // Named `\lx@@cite`, `\@@cite` its alias: documents save `\cite` as `\@@cite` (a name LaTeX leaves free), and
  // the bindings' `\cite`, calling `\@@cite`, then called itself without end (2305.06365, revtex4-2 + natbib,
  // `PushbackLimit`; Perl alike, KPE #476; OXIDIZED_DESIGN_DIVERGENCES #443).
  DefConstructor!("\\lx@@cite[]{}", "<ltx:cite ?#1(class='ltx_citemacro_#1')>#2</ltx:cite>",
    alias => "\\cite", mode => "text", enter_horizontal => true,
    properties => { text_box_properties() },
    before_digest => { follow_script_size(); });  // (latex.ltx's `\@cite` opens no box)
  Let!("\\@@cite", "\\lx@@cite");

  // \@@bibref{what to show}{bibkeys}{phrase1}{phrase2}
  // Perl latex_constructs.pool.ltxml L4244-4251: enterHorizontal => 1.
  DefConstructor!("\\@@bibref Semiverbatim Semiverbatim {}{}",
    "<ltx:bibref show='#1' bibrefs='#bibrefs' inlist='#bibunit' separator='#separator'
      yyseparator='#yyseparator' class='#citeclass'>#3#4</ltx:bibref>",
    enter_horizontal => true,
    properties => sub[args] {
      unref!(args => show, keys, _phrase1, _phrase2);
      let bibrefs = clean_bib_key(&keys.to_string());
      crate::aux_record::note_citation(&bibrefs)?;
      // (a citation of a phrase alone prints none of the entries' tags)
      let show = show.to_string();
      if !show.eq_ignore_ascii_case("phrase1") {
        cite_prints_keys(&bibrefs)?;
      }
      Ok(stored_map!("bibrefs" => bibrefs,
        "separator" => match lookup_tokens("CITE_SEPARATOR") {
          Some(sep) => digest(sep)?.to_string(),
          None => String::new() },
        "yyseparator" => match lookup_tokens("CITE_YY_SEPARATOR") {
          Some(yysep) => digest(yysep)?.to_string(),
          None => String::new() },
        "bibunit" => match lookup_value("CITE_UNIT") {
          Some(Stored::String(s)) => to_string(s),
          _ => String::new() },
        "citeclass" => cite_order_class()
      ))
    }
  );

  // Simple container for any phrases used in the bibref
  // Perl latex_constructs.pool.ltxml L4254-4255: enterHorizontal => 1.
  DefConstructor!("\\@@citephrase{}", "<ltx:bibrefphrase>#1</ltx:bibrefphrase>",
    mode => "text", enter_horizontal => true);

  // What a `\b@<key>` holds (bibcite_store.rs): the entry's number, which the post-processor knows, or its label.
  // Protected, as TeX's label is in an `\edef`; the command that prints it may define `\citeauthoryear` (aaai18.sty:188).
  DefMacro!("\\lx@bibcite@number{}", "\\@@bibref{}{#1}{}{}", protected => true);
  DefMacro!("\\lx@bibcite@label{}{}", "\\@@bibref{phrase1}{#1}{\\@@citephrase{#2}}{}", protected => true);

  // The star is read and dropped, as the natbib binding's `\cite*` keeps one citation: a class's own starred `\cite`
  // (EslabStyle.cls:1443, ISOStyle.cls:1447 `\def\cite{\@ifstar{\citeyear}{\citefull}}`) differs only in its label
  // style, and the lock (OXIDIZED_DESIGN_DIVERGENCES #88) refuses it, so the `*` was the key and the braced key text
  // (astro-ph0001290, astro-ph0008362, astro-ph0005563). Guard `perfect_kernel_batchclustfix::starred_cite_under_the_lock`.
  DefMacro!("\\cite OptionalMatch:* [] Semiverbatim", sub[(_star, post_opt, keys)] {
    let label_macros = label_macros_from_refused_cite();
    let mut labels = Vec::new();
    for label_macro in &label_macros {
      if !is_defined_token(&label_macro.name) {
        labels.push(T_CS!("\\global"));
      }
      labels.extend_from_slice(&label_macro.tokens);
    }
    note_cite_label_macros(&keys.to_string(), &label_macros);
    // let style = state::lookup_tokens("CITE_STYLE").unwrap_or(NO_TOKENS);
    let open = lookup_tokens("CITE_OPEN");
    let open = open.unwrap_or(NO_TOKENS);
    let close = lookup_tokens("CITE_CLOSE").unwrap_or(NO_TOKENS);
    let mut post_tokens = match post_opt {
      Some(tks) => tks.unlist(),
      None => Vec::new()
    };
    if !post_tokens.is_empty() {
      let ns = lookup_tokens("CITE_NOTE_SEPARATOR").unwrap_or(NO_TOKENS);
      let mut post_wrapped = ns.unlist();
      post_wrapped.push(T_SPACE!());
      post_wrapped.extend(post_tokens);
      post_tokens = post_wrapped;
    }
    let bibref = Invocation!(T_CS!("\\@@bibref"),
      vec![Tokens!(), keys, Tokens!(), Tokens!()]);
    let mut arg_tokens = open.unlist();
    arg_tokens.extend(bibref.unlist());
    arg_tokens.extend(post_tokens);
    arg_tokens.extend(close.unlist());

    let mut call = labels;
    call.extend(Invocation!(T_CS!("\\lx@@cite"),
      vec![Tokens::new(Explode!("cite")), Tokens::new(arg_tokens)]).unlist());
    Ok(Tokens::new(call))
  }, robust => true, locked => true);

  // Perl L4271-4278: \nocite — defer to document end for MakeBibliography.
  // The key is EXPANDED here, as latex.ltx's `\nocite` writes it through
  // `\protected@write\@auxout{}{\string\citation{#1}}` at the call site:
  // Perl (:4214) and the former port deferred the raw tokens, so a key held
  // in a transient macro — tufte-common.def:934 `\@for\@temp@bibkeyx:=
  // \@tufte@citations\do{…\bibentry{\@temp@bibkeyx}}` inside a `\marginpar`
  // (bibentry.sty:64 `\bibentry` = `\nocite`) — was expanded at `\end
  // {document}` when the loop variable no longer existed ("`\@temp@bibkeyx`
  // is not defined", tufte sample-book/-handout; KPE #171). Guard:
  // `perfect_kernel_batch54::nocite_expands_its_key_at_the_call_site`.
  // latex.ltx:17786 `\nocite` opens with `\@bsphack` (:9276, `\relax`), where
  // a number scan ends; queued as it expands, the key was cited from a false `\ifnum0=1%`
  // branch (`peeks_by_futurelet`; guard
  // `sweep125_roots::binding_assignments_wait_for_a_number_scan`).
  DefMacro!("\\nocite{}", sub[args] {
    let key = args.first().map(|a| a.revert().unwrap_or_default()).unwrap_or_default();
    let key = do_expand_partially(key).unwrap_or_default();
    crate::aux_record::note_citation(&clean_bib_key(&key.to_string()))?;
    let mut toks = vec![T_CS!("\\lx@mark@nocite"), T_BEGIN!()];
    toks.extend(key.unlist());
    toks.push(T_END!());
    // Once `\end{document}` has read the list (`\lx@enddocument@hooks`), a `\nocite` its own hooks run
    // (wsemclassic.cls:302-306, :324 `\AtEndDocument{\makebib}` → `\nocite{*}`) marks its keys where it stands, as
    // LaTeX's `\citation` is written at once; pushed, it was never read (KNOWN_PERL_ERRORS #447; Perl alike).
    // Repro index-bib/nocite_in_atenddocument_cites.
    if lookup_bool("lx@enddocument@hooks@fired") {
      return Ok(Tokens::new(toks));
    }
    let _ = push_value("@at@end@document", Stored::Tokens(Tokens::new(toks)));
    Ok(Tokens!())
  }, peeks_by_futurelet => true);
  DefConstructor!(
    "\\lx@mark@nocite Semiverbatim",
    "<ltx:cite><ltx:bibref show='nothing' bibrefs='#bibrefs' inlist='#bibunit'/></ltx:cite>",
    properties => sub[args] { unprinted_citation(args[0].as_ref()) }
  );
  // A citation that stands here and prints nothing (a figure's source, mciteplus' `*key`): unlike `\nocite`'s, its
  // `ltx:cite` names a citing command, so post's `Scan` notes the place for the entry's "Cited by".
  DefConstructor!(
    "\\lx@mark@cite Semiverbatim",
    "<ltx:cite class='ltx_citemacro_cite'><ltx:bibref show='nothing' bibrefs='#bibrefs' inlist='#bibunit'/></ltx:cite>",
    properties => sub[args] { unprinted_citation(args[0].as_ref()) }
  );

  // #======================================================================
  // # C.11.4 Splitting the input
  // #======================================================================
  // NOTE: do NOT `Let!(\@@input, \input)` here. The Let in
  // `latex_bootstrap.rs:48` already aliased `\@@input` to the raw
  // TeX `\input` (the engine-init version from `tex_file_io.rs`)
  // BEFORE the dump load installed latex.ltx's redefined `\input`
  // (`\@ifnextchar\bgroup\@iinput\@@input`). Doing the Let again
  // here would re-alias `\@@input` to THAT redefined `\input` —
  // a self-recursive macro that loops at the false branch:
  // `\@@input snippet` → `\@@input` (itself) → infinite recursion
  // → TokenLimit. Triggered by `\verbatimlisting{snippet}` in
  // tests/tokenize/verb.tex.
  // LaTeX's \input is a bit different...

  // Input, now
  // The file name is expanded as `\set@curr@file` (latex.ltx) does it, inside a
  // `\csname` (`\ifincsname` true): underscore's first-aid `_` stays `_` there
  // (arXiv 2606.31852 `\input{sections/logic_T}`), a leading group's braces stripped as `\@firstofone` strips them
  // (`gullet::expand_as_file_name`; `\input{{./x}}`, 2406.05605).
  // It runs latex.ltx's file hooks around the file (`content::input_content_with_file_hooks`; 2110.08325).
  DefPrimitive!("\\ltx@input {}", sub[(arg)] {
    let name = ::latexml_core::gullet::expand_as_file_name(arg)?.to_string();
    input(&name, InputOptions { file_hooks: true, ..InputOptions::default() })?;
  });
  DefMacro!("\\input", "\\@ifnextchar\\bgroup\\@iinput\\@@input");
  Let!("\\@iinput", "\\ltx@input");
  DefMacro!(
    "\\@input{}",
    "\\IfFileExists{#1}{\\@@input\\@filef@und}{\\lx@bibtex@output{#1}{\\typeout{No file #1.}}}"
  );
  // Perl's `\@input@` (pool:4230) with `\typeout{No file #1.}` in the
  // missing-file branch; `\lx@makeindex@output` (latex_constructs_rust_only)
  // stands in for a missing makeindex output file there and falls back to
  // that `\typeout` for any other file. OXIDIZED_DESIGN_DIVERGENCES #318.
  DefMacro!(
    "\\@input@{}",
    "\\InputIfFileExists{#1}{}{\\lx@bibtex@output{#1}{\\lx@makeindex@output{#1}}}"
  );
  // latex.ltx's `\bibliography` writes `\bibdata` to the `.aux` and reads the `.bbl` BibTeX makes of it: a missing
  // `\jobname.bbl` is our own list of that data, for any copy of `\bibliography` (OXIDIZED_DESIGN_DIVERGENCES #1589).
  DefMacro!("\\lx@bibtex@output{}{}", sub[(file, missing)] {
    let requested = ::latexml_core::gullet::expand_as_csname_text(file)?.to_string();
    let jobname = Expand!(T_CS!("\\jobname")).to_string();
    let data = (requested == s!("{jobname}.bbl")).then(|| written_bibdata(&jobname)).flatten();
    let Some(data) = data else {
      return Ok(missing);
    };
    let data = Tokens::new(ExplodeText!(&data));
    let mut list = vec![T_CS!("\\lx@bibliography"), T_BEGIN!()];
    list.extend(data.clone().unlist());
    list.push(T_END!());
    let list = Invocation!(T_CS!("\\lx@ifusebbl"), vec![data, Tokens!(), Tokens::new(list)]);
    Ok(Tokens!(T_CS!("\\lx@bibliography@ends@frontmatter"), list))
  });

  DefMacro!("\\quote@name{}", "\"\\quote@@name#1\\@gobble\"\"");
  // latex.ltx:9665 `\def\quote@@name#1"{#1\quote@@name}`: the argument is delimited by the `"`, so the loop drops
  // every `"` of the name (`\quote@name{a"b}` = `"ab"`). Perl's `{} Match:"` (latex_constructs.pool.ltxml:4233) read one
  // token and then demanded a `"`: "Missing argument Match:\"" for every name longer than one token. latex.ltx:9702
  // `\@iffileonpath` quotes through it, and VTeX's arXiv configs `\let\IfFileExists\@iffileonpath` (1312.4083 213
  // errors, 2001.03064 76, 2006.14814 76, 1504.06523 63). KNOWN_PERL_ERRORS #924. Guard
  // `perfect_kernel_batch70b::quote_name_is_delimited_by_the_quote`.
  DefMacro!("\\quote@@name Until:\"", "#1\\quote@@name");
  DefMacro!("\\unquote@name{}", "\\quote@@name#1\\@gobble\"");

  // Perl L4313-4315: \include — input a file, respecting \includeonly
  DefPrimitive!("\\include{}", sub[(path)] {
    // latex.ltx:9557-9562: `\include` strips a `.tex` extension
    // (`\@strip@tex@ext`, :9577-9585) before `\@include` appends one, so
    // `\include{preamble.tex}` reads `preamble.tex`; appending blindly asked
    // for `preamble.tex.tex` ("No file"), and a whole preamble of amsmath,
    // siunitx, physics … never loaded (arXiv 2605.05505, 2605.24122 flooded
    // into `Fatal:TooManyErrors`). Guard:
    // `perfect_kernel_batch56::include_strips_a_tex_extension`.
    // The name's surrounding blanks are no part of it (`\include{ dir/x}` reads `dir/x.tex` in pdflatex; was a silent
    // "No file  dir/x.tex", the chapter dropped; KNOWN_PERL_ERRORS #1151).
    // A braced name, `\include{{./Chapter1/introduction}}`, is read without its braces (`gullet::expand_as_file_name`;
    // was "No file {./Chapter1/introduction}.tex." and the chapter dropped: 2406.05605, 2408.05715, 2309.07288).
    let expanded = ::latexml_core::gullet::expand_as_file_name(path)?.to_string();
    let expanded = expanded.trim();
    let path_str = expanded.strip_suffix(".tex").unwrap_or(expanded).to_string();
    // latex.ltx:9591,9630-9633: before `\begin{document}` `\include` warns and inputs the name as given (no `.tex`, no
    // `\includeonly`, no hooks; 2506.15424 `PSM13.lhs`); a subfile's preamble (`lx@subpreamble@skipped`), which pdflatex
    // skips, takes the document branch silently; standalone's `subpreambles` one warns (standalone.sty:558-567).
    let in_preamble = lookup_bool("inPreamble") && !lookup_bool("lx@subpreamble@skipped");
    if in_preamble || !x_equals(&T_CS!("\\@nodocument"), &T_CS!("\\relax")) {
      unread(mouth::tokenize_internal(TeXString::assembled(format!(
        "\\@latex@warning{{\\noexpand\\include should only be used after \\string\\begin{{document}}}}\\@input@{{{path_str}}}"
      ))));
      return Ok(Vec::new());
    }
    // Check if \includeonly restricts inclusion
    let table = lookup_value("including@only");
    let should_include = match table {
      None => true, // no \includeonly — include everything
      Some(Stored::HashString(map)) => map.contains_key(&path_str),
      _ => true,
    };
    // (the include hooks: the document branch only, latex.ltx:9609-9617; 2605.05505's preamble `\include{preamble.tex}`
    // takes the branch above)
    let hooks = is_defined_token(&T_CS!("\\UseOneTimeHook"));
    if should_include {
      // latex.ltx:9557→9612→9730: `\include` reaches the file through
      // `\@input@{#1.tex}` = `\InputIfFileExists{…}{}{\typeout{No file …}}`,
      // so a missing chapter file is a note, not an error (uiucthesis
      // thesis-ex ships without its `\include`d chapters; pdflatex prints
      // "No file 1-introduction.tex."). Perl's `\include` opens it hard
      // (SHARED). Guard: `perfect_kernel_batch56::sweep46_single_name_gaps`.
      // latex.ltx:9609-9617 `\@include` names the file current (`\@filehook@set@CurrentFile`, which filehook's
      // `\AtBeginOfIncludes` reads: 1903.01803) and runs the include hooks around it (QA47B).
      let assign = T_CS!("\\@expl@@@filehook@file@pop@assign@@nnnn");
      let input = Tokenize!(TeXString::assembled(format!(
        "\\InputIfFileExists{{{path_str}.tex}}{{}}{{\\typeout{{No file {path_str}.tex.}}}}"
      )));
      if !hooks {
        unread(input);
        return Ok(Vec::new());
      }
      let mut toks = if is_defined_token(&assign) {
        ::latexml_core::binding::content::file_hook_names(&s!("{path_str}.tex")).0
      } else {
        Vec::new()
      };
      let internal = |text: String| mouth::tokenize_internal(TeXString::assembled(text)).unlist();
      toks.extend(internal(s!(
        "\\lx@usehook{{include/before}}\\lx@useonetimehook{{include/{path_str}/before}}"
      )));
      toks.extend(input.unlist());
      toks.extend(internal(s!(
        "\\lx@useonetimehook{{include/{path_str}/end}}\\lx@usehook{{include/end}}\\lx@useonetimehook{{include/{path_str}/after}}\\lx@usehook{{include/after}}"
      )));
      unread(Tokens::new(toks));
    } else if hooks {
      // latex.ltx:9626-9627, a file `\includeonly` left out
      unread(mouth::tokenize_internal(TeXString::assembled(format!(
        "\\lx@usehook{{include/excluded}}\\lx@useonetimehook{{include/{path_str}/excluded}}"
      ))));
    }
  });

  // `\UseHook`, `\UseOneTimeHook` that pass over an empty hook without expanding lthooks, which cost 1-3M
  // instructions a use in its preamble mode (QAB1b; an `\include` runs six, content.rs a load's eight): `hook_use_tokens`,
  // read where the hook runs.
  DefMacro!("\\lx@usehook{}", sub[(hook)] { Tokens::new(hook_use_tokens(&hook.to_string(), false)) });
  DefMacro!("\\lx@useonetimehook{}", sub[(hook)] { Tokens::new(hook_use_tokens(&hook.to_string(), true)) });

  // The name text with the braces of a leading group removed, as `\@firstofone` removes them
  // (`gullet::expand_as_file_name`, for a name read as text).
  fn strip_leading_group(name: &str) -> Cow<'_, str> {
    let Some(rest) = name.strip_prefix('{') else {
      return name.into();
    };
    let mut depth = 1usize;
    for (at, c) in rest.char_indices() {
      match c {
        '{' => depth += 1,
        '}' => depth -= 1,
        _ => {},
      }
      if depth == 0 {
        return s!("{}{}", &rest[..at], &rest[at + 1..]).into();
      }
    }
    name.into()
  }
  // Perl L4303-4311: \includeonly — restrict which files \include loads
  DefPrimitive!("\\includeonly{}", sub[(paths)] {
    let paths_str = Expand!(paths).to_string();
    let mut map = rustc_hash::FxHashMap::default();
    for part in paths_str.split(',') {
      // latex.ltx:9565-9575: each entry is `\@strip@tex@ext`ed too, its name read as `\set@curr@file` reads it, a
      // leading group's braces stripped (`\includeonly{{./x}}`, as `\include{{./x}}`: 2406.05605).
      let trimmed = strip_leading_group(part.trim());
      let trimmed = trimmed.strip_suffix(".tex").unwrap_or(&trimmed).to_string();
      if !trimmed.is_empty() {
        map.insert(trimmed, "1".to_string());
      }
    }
    assign_value("including@only", Stored::HashString(map), Scope::Global);
  });

  // {filecontents}/{filecontents*} environments + cache_filecontents
  // helper live in `latex_constructs_rust_only.rs` (Rust-only impl, not
  // a Perl latex_*.pool.ltxml export). Identical block previously
  // duplicated here removed.

  Tag!("ltx:indexphrase", after_close => sub[_document, node] {
    add_index_phrase_key(node)?;
  });
  Tag!("ltx:glossaryphrase", after_close => sub[_document, node] {
    add_index_phrase_key(node)?;
  });

  // \@index[style][inlist]{phrases} → <ltx:indexmark>
  // The style is the makeindex encap STRING, read back from the argument's
  // tokens: digested as text, the braces of an encap with arguments
  // (hypdoc's `hdpindex{main}`, hypdoc.sty:344-353) went through the OT1 slots
  // 0x7B/0x7D as `hdpindex–main˝`. Perl's string is the token's own.
  // Perl (latex_constructs.pool.ltxml:4409-4412) digests the entry in a neutral font and reverts
  // it to nothing: a formula holding an `\index` kept `{\@index{\@indexphrase{…}}}` in its tex=.
  // The neutral font keeps the text encoding (an index is set in the document's: a T1 entry's `<`
  // read `¡` in OT1, as in Perl).
  // The entry is the string `\@wrindex`/`\@wrglossary` write, read under `\@sanitize`
  // (latex.ltx:17720-17740, :1778), where `&` is an ordinary character: it is `\&` here, as natbib
  // lets it for its labels (natbib.sty.ltxml:632) — robustglossary's `formula&explanation` entries
  // (robustsample.tex:45/:59) raised `Stray alignment "&"` and lost the `&`. And it is one brace
  // level in, as the argument's braces put it (tex.web §358 `align_state`): in an enclosing
  // alignment's cell its `&` is no column end (a column end is the character, gullet.rs
  // `is_column_end`, so the `\&` meaning alone let `\index{x&y}` in an `align` end the cell and
  // splice its template into the entry). A tabular inside the entry still ends its own cells.
  // Guard: `perfect_kernel_batch59::index_entry_ampersand_is_literal`.
  // `inlist` is the list's NAME, from its source tokens (`type_name`): the entry digests in the document's encoding,
  // which under LGR reads a digested `persons` back in Greek letters.
  DefConstructor!("\\@index[][]{}", "^<ltx:indexmark style='#style' inlist='#list'>#3</ltx:indexmark>",
    before_digest => {
      let encoding = LookupFont!().and_then(|f| f.get_encoding().map(|e| e.to_string()));
      neutralize_font();
      if let Some(encoding) = encoding {
        MergeFont!(encoding => encoding);
      }
      Let!(T_ALIGN!(), T_CS!("\\&"));
      increment_align_group_count();
    },
    after_digest => {
      decrement_align_group_count();
    },
    properties => sub[args] {
      let style = args[0].as_ref()
        .map(|a| a.revert().unwrap_or_default().to_string())
        .unwrap_or_default();
      let mut props = if style.is_empty() { stored_map!() } else { stored_map!("style" => style) };
      if let Some(list) = args[1].as_ref().map(type_name).filter(|list| !list.is_empty()) {
        props.insert("list", list.into());
      }
      Ok(props)
    },
    bounded => true,
    mode => "restricted_horizontal",
    reversion => "",
    sizer => 0
  );

  // \@indexphrase[sortkey]{phrase} → <ltx:indexphrase>
  DefConstructor!("\\@indexphrase[]{}", "<ltx:indexphrase key='#key' _standalone_font='true'>#2</ltx:indexphrase>",
    properties => sub[args] {
      // Perl (CleanIndexKey($_[1])) keys off the DIGESTED sort key, which is
      // right for `\index{LaTeX@\LaTeX}`-style keys but renders a literal
      // `_` (catcode-OTHER, from process_index_phrases' `\@sanitize`
      // neutralization) through the OT1 slot 0x5F as `˙` — the chapterbib
      // `lists=` trap (see `\@bibliography` above, 2605.15421). A sort key
      // holding one of the sanitized specials is a plain makeindex string
      // (tcolorbox `tag_if_active:TF`), so key it off the SOURCE tokens then.
      let key = args[0].as_ref()
        .map(|a| {
          let reverted = a.revert().unwrap_or_default();
          let has_sanitized_special = reverted.unlist_ref().iter().any(|t| {
            t.get_catcode() == Catcode::OTHER
              && t.with_str(|s| matches!(s, "_" | "^" | "&" | "#" | "$" | "~"))
          });
          let raw = if has_sanitized_special { reverted.to_string() } else { a.to_string() };
          clean_index_key(&raw)
        })
        .unwrap_or_default();
      if key.is_empty() {
        Ok(stored_map!())
      } else {
        Ok(stored_map!("key" => key))
      }
    }
  );

  // \@indexsee{key} → <ltx:indexsee>
  // Perl carries name => DigestIf('\seename') so the post-processor can
  // print the italic "see" word in front of the cross-reference.
  DefConstructor!("\\@indexsee{}", "<ltx:indexsee key='#key' name='#name' _standalone_font='true'>#1</ltx:indexsee>",
    properties => sub[args] {
      let key = args[0].as_ref()
        .map(|a| clean_index_key(&a.to_string()))
        .unwrap_or_default();
      let mut props = stored_map!("key" => key);
      if let Some(name) = DigestIf!("\\seename")? {
        props.insert("name", name.into());
      }
      Ok(props)
    }
  );

  // \@indexseealso{key} → <ltx:indexsee>
  DefConstructor!("\\@indexseealso{}", "<ltx:indexsee key='#key' name='#name' _standalone_font='true'>#1</ltx:indexsee>",
    properties => sub[args] {
      let key = args[0].as_ref()
        .map(|a| clean_index_key(&a.to_string()))
        .unwrap_or_default();
      let mut props = stored_map!("key" => key);
      if let Some(name) = DigestIf!("\\alsoname")? {
        props.insert("name", name.into());
      }
      Ok(props)
    }
  );

  // \index{phrases} — expand to \@index via process_index_phrases.
  // Perl: latex_constructs.pool.ltxml L4454 uses the SanitizedVerbatim
  // parameter type so that `\index{a_b}`, `\index{with spaces}`, etc. don't
  // fail tokenization on chars that normally have non-OTHER catcodes.
  // The entry is typeset only where the index is printed (user ruling 2026-10-18, OXIDIZED_DESIGN_DIVERGENCES #738):
  // TeX writes it raw to the `.idx` (latex.ltx:17713-17726) and typesets nothing without makeindex's `.ind`, so an
  // entry's `_` (`\index{API!SELF_HEALING}`) is no TeX error until `\printindex` prints it (1112.3972). The entry is kept
  // at its place (`\lx@deferred@print`) and digested when `\printindex`/`{theindex}` prints the list, its mark then
  // where `\index` stood. Guards: `perfect_kernel_batch73a::{index_entry_is_typeset_only_when_printed,
  // printed_index_keeps_its_entries}`.
  DefMacro!("\\index SanitizedVerbatim", sub[(phrases)] {
    let (entry, formed) = reread_sanitized_entry(&Tokens::new(phrases.revert()));
    let chars = IndexChars::for_index_entry(&entry);
    Ok(deferred_print_tokens("idx", process_index_phrases(entry, &chars, None, &formed)?))
  });
  // The anchor of a deferred entry (`deferred_print_tokens`): what the entry digested to when its list was printed, at
  // the place the entry was made; nothing when it never was.
  DefConstructor!("\\lx@deferred@print Semiverbatim", sub[document, args, _props] {
    let id = args.first().and_then(|a| a.as_ref()).map(|a| a.to_string()).unwrap_or_default();
    if let Some(content) = deferred_print_content(id.trim()) {
      document.absorb(&content, None)?;
    }
  },
    reversion => "",
    sizer => 0);
  // `\lx@defer@print{list}{entry}`: the TeX-level `deferred_print_tokens`, for a binding's entry (nomencl_sty.rs).
  DefMacro!("\\lx@defer@print{}{}", sub[(list, entry)] {
    Ok(deferred_print_tokens(list.to_string().trim(), entry))
  });
  // `\lx@deferred@print@list{list}`: print the list — digest its deferred entries (`resolve_deferred_prints`).
  DefPrimitive!("\\lx@deferred@print@list{}", sub[(list)] {
    resolve_deferred_prints(Some(list.to_string().trim()))?;
  });
  // Print every list, at the end of a document of a site: its index may be another document's.
  DefPrimitive!("\\lx@deferred@print@pending", {
    resolve_deferred_prints(None)?;
  });

  // `\lx@index@inlist{list}{phrases}` — `\index` into the named list `list` (imakeidx's `\index[name]{…}`,
  // imakeidx_sty.rs): its marks are collected by an `ltx:index` listing `list`, not by the main index.
  DefMacro!("\\lx@index@inlist{} SanitizedVerbatim", sub[(list, phrases)] {
    let list = list.to_string();
    let (entry, formed) = reread_sanitized_entry(&Tokens::new(phrases.revert()));
    let chars = IndexChars::for_index_entry(&entry);
    Ok(deferred_print_tokens(list.trim(), process_index_phrases(entry, &chars, Some(list.trim()), &formed)?))
  });
  DefMacro!("\\indexname", "Index");
  // Perl latex_constructs.pool.ltxml L4567-4585: theindex generates the
  // "Index" title, computes a document-relative xml:id (the root the
  // post-processor's per-entry idx.* anchors chain off — without it,
  // see-refs have nothing to resolve to), and registers as a backmatter
  // element so a \printindex inside the last open section relocates to
  // the document/backmatter level instead of nesting (the BACKMATTER_ELEMENT
  // mapping for ltx:index already exists alongside ltx:bibliography's).
  DefEnvironment!("{theindex}",
  "<ltx:index xml:id='#id'><ltx:title font='#titlefont' _force_font='true'>#title</ltx:title>#body</ltx:index>",
  before_digest => {
    // The index is printed: its deferred entries are typeset (OXIDIZED_DESIGN_DIVERGENCES #738).
    resolve_deferred_prints(Some("idx"))?;
    Let!("\\item", "\\index@item");
    Let!("\\subitem", "\\index@subitem");
    Let!("\\subsubitem", "\\index@subsubitem");
    // Perl L4519: `\dotfill` between an index phrase and its page list opens
    // the `ltx:indexrefs` separator (index styles that use `term \dotfill page`).
    Let!("\\dotfill", "\\index@dotfill");
  },
  // Must RETURN the digested `\index@done` whatsit (no trailing `;`) so it is
  // appended to the env body and CONSTRUCTED — it closes the trailing
  // indexphrase/indexrefs and unwinds the open indexlist levels (do_index_item
  // level 0). With a discarding `;` the whatsit was dropped, so `\end{theindex}`
  // force-closed the still-open indexphrase/indexlist and errored "Closing tag
  // ltx:index whose open descendents do not auto-close". Cf. the titlepage env.
  before_digest_end => { digest(Tokens!(T_CS!("\\index@done")))? },
  after_digest_begin => sub[whatsit] {
    note_backmatter_element(whatsit, "ltx:index");
    let docid: String = Expand!(T_CS!("\\thedocument@ID")).to_string();
    let id = if docid.is_empty() {
      "idx".to_string()
    } else {
      s!("{docid}.idx")
    };
    whatsit.set_property("id", id);
    if let Some(title) = digest_in_group_if(T_CS!("\\indexname"))? {
      if let Some(titlefont) = title.get_font()? {
        whatsit.set_property("titlefont", titlefont);
      }
      whatsit.set_property("title", title);
    }
  },
  before_construct => sub[doc, whatsit] {
    adjust_backmatter_element(doc, whatsit)?;
  });

  def_primitive_noop("\\indexspace")?;
  // OXIDIZED_DESIGN #163: Perl noops `\makeindex`/`\makeglossary` entirely
  // (latex_constructs.pool L4531-4532) — but real latex.ltx `\makeindex` also
  // `\newwrite`s the `\@indexfile` stream, and raw doc.sty/l3doc.cls-style
  // code then writes `\protected@write\@indexfile{…}` DIRECTLY. With the
  // stream never allocated that raw write errors `undefined \@indexfile`
  // (SHARED with Perl 0.8.8, same-host verified on l3doc's own saveenv.tex —
  // Perl lands at 101 errors + fatal; 14 TL-doc bundles incl. l3kernel's own
  // manuals). Allocate the stream (guarded, once) while keeping everything
  // else nooped: no `\openout`, and crucially NO kernel-style redefinition of
  // `\index` — the semantic `\index SanitizedVerbatim` above stays in charge.
  // Writes to the allocated-but-unopened stream go to the log, as real TeX
  // does when no file is open — harmless.
  DefMacro!(
    "\\makeindex",
    "\\lx@ifdefined\\@indexfile\\else\\csname newwrite\\endcsname\\@indexfile\\fi"
  );
  DefMacro!(
    "\\makeglossary",
    "\\lx@ifdefined\\@glossaryfile\\else\\csname newwrite\\endcsname\\@glossaryfile\\fi"
  );
  // \printindex removed — not in Perl engine (defined in makeidx.sty.ltxml)

  // `\glossary` writes a makeindex entry exactly as `\index` does —
  // latex.ltx's `\@wrglossary` is `\@wrindex` onto the `.glo` file — so it
  // is read and split the same way, into an invisible `ltx:indexmark` in
  // list `glo` (the file extension names the list, as `idx`, `toc` and
  // `lof` do). A makeindex stand-in's `<ltx:index lists="glo">` collects the
  // marks (`\lx@makeindex@output`, post MakeIndex). Perl (pool:4424-4436)
  // inserts an `ltx:glossaryphrase` only outside `ltx:p`/`ltx:text` and
  // otherwise DROPS the entry with `Warning:unexpected:glossary`: every
  // doc.sty `\changes` (doc.sty:626-650) was lost that way (source2e alone
  // 3,518 warnings, about 70 TeX Live manuals: abntex2, the biblatex-* style
  // manuals, pixelart…, where the document-level insertion had also erred
  // `malformed:ltx:glossaryphrase isn't allowed in <ltx:document>`), and the
  // arXiv papers that call `\glossary` in running text (cs/9809003,
  // math/9608214, nucl-th/9311001) warned once per call. KNOWN_PERL_ERRORS #281,
  // OXIDIZED_DESIGN_DIVERGENCES #318.
  // Until `\makeglossary` (latex.ltx:17727-17736; doc.sty's `\RecordChanges`)
  // allocated `\@glossaryfile`, `\glossary` is latex.ltx:17742's
  // `\@bsphack\begingroup\@sanitize\@index`: the entry is read and dropped
  // (`\@index`, :17726), never typeset — the arXiv papers above call none, and
  // guitar.dtx:397-399's `\changes` text `\protected@edef`s to `\def{\relax}`
  // (repro `index/glossary_digests_argument_guitar.tex`). After it, the entry is typeset only where the glossary is
  // printed (the `.gls` stand-in, `\lx@makeindex@output`), as an `\index` entry is (OXIDIZED_DESIGN_DIVERGENCES #738,
  // main-session call 2026-10-18 under user ruling 1): latex.ltx:17737-17741 `\@wrglossary` writes it raw to the
  // `.glo`. Guard: `perfect_kernel_batch73a::glossary_entry_is_typeset_only_when_printed`.
  DefMacro!("\\glossary SanitizedVerbatim", sub[(phrases)] {
    if !is_defined_token(&T_CS!("\\@glossaryfile")) {
      return Ok(Tokens!());
    }
    let (entry, formed) = reread_sanitized_entry(&Tokens::new(phrases.revert()));
    Ok(deferred_print_tokens("glo", process_index_phrases(entry, &IndexChars::in_force(), Some("glo"), &formed)?))
  });

  // Standard English caption names set by babel-english.ldf's
  // \captionsenglish hook (and by letter.cls for the letter-specific
  // ones). Documents that pull in `babel` indirectly via blindtext /
  // tocbibind / sectsty without reaching the \selectlanguage path leave
  // these as undefined. Perl LaTeXML's babel.def.ltxml shim quietly
  // absorbs these CSes, but our raw-load of babel.sty surfaces
  // \setlocalecaption stubs without their \captionsenglish backings.
  // Provide English defaults here (NOT in latex_base.rs — that file
  // is skipped on the dump path so defs there don't survive). Witness
  // 2110.05865 (article + blindtext pulls babel; 8 undefined captions).
  DefMacro!("\\bibname", "Bibliography");
  DefMacro!("\\seename", "see");
  DefMacro!("\\alsoname", "see also");
  DefMacro!("\\glossaryname", "Glossary");
  DefMacro!("\\pagename", "Page");
  // NOTE: the letter-class captions `\ccname`/`\enclname`/`\headtoname` are NOT
  // defaulted here. Perl LaTeXML defines them NOWHERE (not in the base, babel,
  // or letter.cls.ltxml — its babel shim merely absorbs undefined references),
  // so they are undefined for a plain article unless the author defines them.
  // Pre-defining `\ccname` (= "cc", the carbon-copy label) unconditionally
  // silently blocked an author's `\newcommand{\ccname}` (`\@ifdefinable` sees it
  // as already-defined → the redefinition no-ops, keeping "cc"). Witness
  // 1706.00283 repurposes `\ccname` as a `c_i` constant-generator
  // (`\newcommand{\ccname}[1]{\cc\ccdef{#1}}`); with the default present its
  // `\ccname\ccT` minted nothing and every `\cc*` constant was undefined (10
  // errors). Real letters get these captions from letter.cls; defaulting them
  // for every article is non-faithful and clobbers author macros (cf. the
  // iopart `\revised` and pgfmath `\real` clobber traps).
  // Additional babel-english.ldf captions (\captionsenglish hook).
  DefMacro!("\\prefacename", "Preface");
  DefMacro!("\\proofname", "Proof");
  DefMacro!("\\abstractname", "Abstract");
  DefMacro!("\\indexname", "Index");

  //======================================================================
  // Perl: latex_constructs.pool.ltxml L4536-4564 — index constructors

  // Perl latex_constructs.pool.ltxml L4477: `Tag('ltx:indexentry', autoClose => 1)`.
  // `doIndexItem` opens a new `ltx:indexentry` for each `\item`/`\subitem` while a
  // sibling entry may still be open (consecutive items at the same level) and
  // closes an `ltx:indexlist` whose `indexentry` children are still open (at level
  // descent / `\index@done`). Both rely on `indexentry` auto-closing; without this
  // Tag the builder errors "<ltx:indexentry> isn't allowed in <ltx:indexentry>"
  // and "Closing tag ltx:indexlist whose open descendents do not auto-close".
  // Witness arXiv:1205.0533 (makeidx + `\input` of a multi-level `.ind`): 102
  // errors / Fatal → 0.
  Tag!("ltx:indexentry", auto_close => true);

  // Helper: close an open indexphrase element
  DefConstructor!("\\index@dotfill", sub[document] {
    if document.is_closeable("ltx:indexphrase").is_some() {
      document.close_element("ltx:indexphrase")?;
    }
    document.open_element("ltx:indexrefs", None, None)?;
  });

  DefConstructor!("\\index@item", sub[document] {
    do_index_item(document, 1)?;
  });
  DefConstructor!("\\index@subitem", sub[document] {
    do_index_item(document, 2)?;
  });
  DefConstructor!("\\index@subsubitem", sub[document] {
    do_index_item(document, 3)?;
  });
  DefConstructor!("\\index@done", sub[document] {
    do_index_item(document, 0)?;
  });

  //======================================================================
  // C.11.6 Terminal Input and Output
  //======================================================================
  // Perl latex_constructs.pool.ltxml L4538-4541: `Note(ToString($stuff))` — called
  // UNCONDITIONALLY. `Note!` does the log-always / stderr-if-`$VERBOSITY>=0` split
  // itself, so no `current_verbosity()` guard here — the old guard dropped
  // `\typeout` from the log under `--quiet` (the #763 log-floor bug).
  //
  // latex.ltx L1185-1188: the argument is written under
  // `\set@display@protect` (L1438 `\let\protect\string`), so a robust
  // command in it is written by NAME, never run. Expanding it with
  // `\protect`=`\relax` (as `make_generic_message` once did, and as Perl's
  // primitive-`\small` world never notices) walked into raw KOMA's
  // `\DeclareRobustCommand\small` (scrsize10pt.clo:62-72) — whose
  // `\@setfontsize\small…` re-expands `\small` forever; pdflatex's
  // `\edef\x{\small}` overflows the same way — from hvextern.sty:325
  // `\hv@ex@typeout{Running BodyVerbatim with fontsize=\small,…}`
  // (witness hvextern manual, `Fatal:Timeout:PushbackLimit`). Guard:
  // `perfect_kernel_batch53::typeout_writes_robust_commands_by_name`.
  // PARTIAL expansion, as Perl's `\typeout ExpandedPartially`
  // (latex_constructs.pool.ltxml:4538) and as the `\edef` of latex.ltx's
  // `\typeout`: a `\protected` command is written, not run. Full expansion ran
  // the peek-based argument grabber of an xparse `s` command
  // (`\NewDocumentCommand\foo{s}{…\IfBooleanTF{#1}…}`) in an expansion-only
  // context, handing `\IfBooleanTF` an empty argument — expl3's expandable
  // `cmd/if-boolean` error, silent here (`\??? Match:?` under the strict
  // delimiter check). Guard `perfect_kernel_batch56::typeout_leaves_protected_commands_unexpanded`.
  DefPrimitive!("\\typeout{}", sub[(stuff)] {
    bgroup();
    let_i(&T_CS!("\\protect"), &T_CS!("\\string"), None);
    let content = do_expand_partially(stuff)?;
    egroup()?;
    Note!(s!("{content}"));
  });
  def_primitive_noop("\\typein[]{}")?;

  Ok(())
}

/// Where a `\bibliography` finds its entries ([`bibliography_source`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BibliographySource {
  Bbl,
  Bib,
  Nothing,
}

/// Whether `\bibliography{<bib_files>}` reads `<jobname>.bbl` or the `.bib` files (`\lx@ifusebbl`; the citations'
/// heads, bibcite_store.rs).
pub(super) fn bibliography_source(bib_files: &str, jobname: &str) -> BibliographySource {
  let bbl_path = FindFile!(&jobname, type => "bbl");
  // BIB_CONFIG is a list of phases; with bibconfig=bbl,bib: try bbl first, fall back to bib.
  // Default (bibtex option) is ['bib', 'bbl']; nobibtex sets ['bbl'].
  let default_bib_config: Rc<[SymStr]> = Rc::new([pin("bib"), pin("bbl")]);
  let bib_config = match lookup_value("BIB_CONFIG") {
    Some(Stored::Strings(v)) => v,
    _ => default_bib_config,
  };
  if bib_config.is_empty() {
    Info!(
      "missing",
      "bib_config",
      "BIB_CONFIG was empty, ignoring bibliography phase."
    );
    return BibliographySource::Nothing;
  }
  // Perl `\lx@ifusebbl` (latex_constructs.pool.ltxml L3967-3983) acts on the
  // FIRST configured phase ONLY (`$$bib_config[0]`); it does NOT fall through
  // to later phases. The earlier Rust port iterated all phases as a fallback
  // chain, which — with a `bbl,bib` config and no `\jobname.bbl` on disk —
  // fell through to the `bib` phase and emitted a spurious empty
  // `\lx@bibliography` placeholder, i.e. a SECOND, content-less "References"
  // section, whenever the real entries arrived via a differently-named
  // `.bbl` processed as content. Witness 2107.03065 (refs.bbl, not
  // <jobname>.bbl): Perl emits 1 bibliography, the old Rust 2. Mirror Perl:
  // branch on the first phase only.
  let first_is_bbl = with(bib_config[0], |s| s == "bbl");
  if first_is_bbl {
    if bbl_path.is_some() {
      return BibliographySource::Bbl;
    }
    // bbl-first precedence (e.g. ar5iv's bibconfig=bbl,bib) but no
    // <jobname>.bbl on disk: fall through to a configured 'bib' phase, BUT
    // only when the .bib files actually exist. Emitting \lx@bibliography
    // unconditionally would add an empty placeholder "References"; when the
    // real entries instead arrive via a manual \input{refs.bbl} (witness
    // 2107.03065, which ships refs.bbl and NO refs.bib) that produces a
    // duplicate, content-less bibliography. Requiring a real .bib delivers
    // true "bbl-over-bib" precedence (prefer .bbl, else .bib) without the
    // double. Witness 2605.16562 (refs.bib, no .bbl) now gets a bibliography.
    let bib_in_config = bib_config.iter().any(|p| with(*p, |s| s == "bib"));
    let all_bibs_exist = bib_in_config
      && bib_files
        .split(',')
        .map(str::trim)
        .filter(|bf| !bf.is_empty())
        .all(|bf| FindFile!(bf, type => "bib").is_some());
    if all_bibs_exist {
      return BibliographySource::Bib;
    }
    Info!(
      "expected",
      "bbl",
      "Couldn't find bbl file, bibliography may be empty."
    );
    BibliographySource::Nothing
  } else {
    // 'bib' phase — check if .bib files exist
    let mut missing_bibs = String::new();
    for bf in bib_files
      .split(',')
      .map(str::trim)
      .filter(|bf| !bf.is_empty())
    {
      let bib_path = FindFile!(bf, type => "bib");
      if bib_path.is_none() {
        if !missing_bibs.is_empty() {
          missing_bibs.push(',');
        }
        missing_bibs.push_str(bf);
      }
    }
    if missing_bibs.is_empty() || bbl_path.is_none() {
      BibliographySource::Bib
    } else {
      Info!(
        "expected",
        missing_bibs,
        s!("Couldn't find all bib files, using {jobname}.bbl instead")
      );
      BibliographySource::Bbl
    }
  }
}

/// The label as `\@lbibitem` writes it to the `.aux` file: expanded under `\let\protect\noexpand` (latex.ltx:17746-17749),
/// or as it stands where nothing is written (`\nofiles`).
pub(super) fn expand_written_label(label: Vec<Token>) -> Result<Tokens> {
  if !x_equals(&T_CS!("\\if@filesw"), &T_CS!("\\iftrue")) {
    return Ok(Tokens::new(label));
  }
  bgroup();
  // (local by name: a citation asks for `\b@<key>` in expansion, with `\global\@namedef{b@…}`'s prefix pending)
  let_i(
    &T_CS!("\\protect"),
    &T_CS!("\\noexpand"),
    Some(Scope::Local),
  );
  let written = do_expand_partially(Tokens::new(label));
  egroup()?;
  written
}

/// What a `\cite` typesets after the label ([`BIBCITE_LABEL_END`]).
pub(super) fn bibcite_label_end() -> Vec<Token> {
  match lookup_tokens(BIBCITE_LABEL_END) {
    Some(end) if lookup_bool(BIBCITE_LABEL_END_AT_AUX) => end.unlist(),
    _ => Vec::new(),
  }
}

/// Set by the binding of a class whose `\@lbibitem` never typesets the `\bibitem`'s label (pasj00.cls:1536-1559,
/// pasj01.cls:1620-1645: parsed, written to the `.aux`, then `\item[]`); `\lx@bibitem`'s tags of it are then data.
pub const BIBITEM_LABEL_UNTYPESET: &str = "lx@bibitem@label@untypeset";
/// Set by a binding whose `\bibitem` stands for a package's with records of its own shape (natbib.sty:818-822
/// `\NAT@wrout`): no `\b@<key>` is filled from LaTeX's (bibcite_store.rs). A raw copy's writer shows its shape itself.
pub const BIBITEM_OWN_RECORDS: &str = "lx@bibitem@own@records";

/// The tokens a `\cite` typesets after the label: hyperref's link text ends `#3\Hy@xspace@end` (hyperref.sty:7439-7448,
/// hpdftex.def:396-405), which a label's last `\c` reads (1611.08415); appended only while `\bibcite` meant
/// [`BIBCITE_LABEL_END_BIBCITE`] when the `.aux` file was read (the flag `lx@bibcite@label@end@at@aux`).
pub const BIBCITE_LABEL_END: &str = "lx@bibcite@label@end";
/// The `\bibcite` that set [`BIBCITE_LABEL_END`]; a later `\bibcite` (a user's, apacite's) prints the bare label.
pub const BIBCITE_LABEL_END_BIBCITE: &str = "\\lx@bibcite@label@end@bibcite";
/// Whether `\bibcite` was [`BIBCITE_LABEL_END_BIBCITE`] where `\begin{document}` reads the `.aux` file
/// ([`sample_bibcite_at_aux_read`]).
pub(crate) const BIBCITE_LABEL_END_AT_AUX: &str = "lx@bibcite@label@end@at@aux";

/// latex.ltx:9489 reads the `.aux` file's `\bibcite`s before the `begindocument` hook (:9509-9512), so the
/// `\bibcite` defined then decides what every `\cite` prints, whatever an `\AtBeginDocument` does to it later.
pub(crate) fn sample_bibcite_at_aux_read() {
  let ends = lookup_tokens(BIBCITE_LABEL_END).is_some()
    && x_equals(&T_CS!("\\bibcite"), &T_CS!(BIBCITE_LABEL_END_BIBCITE));
  assign_value(BIBCITE_LABEL_END_AT_AUX, ends, Some(Scope::Global));
  assign_value(bibcite_store::AUX_READ, true, Some(Scope::Global));
}

/// The `\label` whatsit's property: an align-family display's own `\label` (`display_label_waits_for_a_tag`).
const WAITS_FOR_A_TAG: &str = "waits_for_a_tag";
/// An align-family `ltx:equationgroup` whose rows' labels wait for a tagged row (internal, removed at its close).
pub const LABELS_WAIT_ATTRIBUTE: &str = "_labels_wait_for_a_tag";
/// An amsmath row that makes its display tag (`\iftag@`: numbered, or a `\tag`, even an empty `\tag*{}` that prints
/// nothing); internal, removed as the row closes. (Not the alignment's `TAGGED_ROW_ATTRIBUTE`, an explicit `\tag` only.)
pub const ROW_TAGGED_ATTRIBUTE: &str = "_makes_display_tag";
/// The label waiting on such a group, amsmath's `\df@label` (internal, removed by the row that takes it or the close).
const WAITING_LABEL_ATTRIBUTE: &str = "_waiting_label";
/// An align-family or `{gather}` group whose "Multiple \label's" error is silent
/// ([`MULTIPLE_LABELS_SILENT`]); internal, removed as the group closes.
pub const LABELS_SILENT_ATTRIBUTE: &str = "_multiple_labels_silent";
/// amsmath's "Multiple \label's" is never raised, the later `\label` taking `\df@label`: autonum's `\label` empties
/// `\df@label` first (autonum.sty:270; witnesses 2606.31769, 2606.10944). Global, set as autonum loads.
pub const MULTIPLE_LABELS_SILENT: &str = "ams_multiple_labels_silent";
/// An align-family or `{gather}` group set in empheq's `{AmSequation*}` ([`DISPLAY_EMPTIES_DF_LABEL`]); internal,
/// removed as the group closes.
pub const EMPTIES_DF_LABEL_ATTRIBUTE: &str = "_display_empties_df_label";
/// The display is empheq's: every display empheq typesets is set in amsmath's `{equation*}` (`\begin{AmSequation*}`,
/// empheq.sty:175-187), whose `\endmathdisplay` empties `\df@label` (amsmath.sty:2817), so a label still waiting at
/// its end is lost (pdflatex `??`), never carried to the next display (witness 2606.06757). Local to the display.
pub const DISPLAY_EMPTIES_DF_LABEL: &str = "ams_display_empties_df_label";
/// amsmath's `\df@label` between displays (a state value, global as `\gdef\df@label` is): the label a display left
/// ([`df_label_record`]).
const CARRIED_LABEL: &str = "ams_carried_df_label";
/// The `\label` whatsit's property: a `{gather}` display's own (`display_label_may_be_emptied`).
const MAY_BE_EMPTIED: &str = "may_be_emptied";
/// The label a `{gather}` row took from its own `\label` ([`df_label_record`]); internal, removed as
/// the row closes.
const DF_LABEL_ATTRIBUTE: &str = "_df_label";
/// How many `{equation}`, `{equation*}` and `\[` displays, each of which empties `\df@label`, were built so far.
const DF_LABEL_EMPTIED: &str = "ams_df_label_emptied";
/// The key of the label `\slabel` (`\lx@subequation@label`) is making, whose property is `\thesubequation` there.
const NAMES_SUBEQUATION: &str = "names_subequation";

fn df_label_emptied() -> i64 {
  match lookup_value(DF_LABEL_EMPTIED) {
    Some(Stored::Int(times)) => times,
    _ => 0,
  }
}

/// The `{equation}` or `\[` that `node` stands in, whose `\mathdisplay@push` is in force (amsmath.sty:2802), as text for
/// a [`df_label_record`]; empty outside one. (A row of an alignment holds `_Capture_`s, such a display its `Math`.)
fn outer_mathdisplay(node: &Node) -> String {
  let mut child = node.clone();
  while let Some(parent) = child.get_parent() {
    if parent.get_name() == "equation" && child.get_name() == "Math" {
      return parent.to_hashable().to_string();
    }
    child = parent;
  }
  String::new()
}

/// `label` as `\df@label` holds it from now on in the display `node` is of, for [`df_label_held`]; `-` for the count in
/// a display whose inner ones do not empty it ([`LABEL_KEPT_ATTRIBUTE`]).
fn df_label_record(node: &Node, label: &str) -> String {
  let emptied = match node.get_attribute(LABEL_KEPT_ATTRIBUTE) {
    Some(_) => String::from("-"),
    None => df_label_emptied().to_string(),
  };
  s!("{emptied} {} {label}", outer_mathdisplay(node))
}

/// The label of a [`df_label_record`] unless a `{equation}` or `\[` emptied it since (`\mathdisplay`, amsmath.sty:2800,
/// :2817): one at any depth, except inside an outer such display, where `\mathdisplay@pop` puts the label back
/// (:2900-2947). Witness math9912133.
fn df_label_held(node: &Node, record: &str) -> Option<String> {
  let mut parts = record.splitn(3, ' ');
  let (emptied, outer, label) = (parts.next()?, parts.next()?, parts.next()?);
  let held = outer == outer_mathdisplay(node)
    && (emptied == "-" || !outer.is_empty() || emptied == df_label_emptied().to_string());
  held.then(|| label.to_string())
}

/// The label waiting on `group`.
fn waiting_label(group: &Node) -> Option<String> {
  df_label_held(group, &group.get_attribute(WAITING_LABEL_ATTRIBUTE)?)
}

/// Takes from `row` the label its own `\label` gave it if a display in the row emptied `\df@label` after it.
fn drop_emptied_label(row: &mut Node) {
  let Some(record) = row.get_attribute(DF_LABEL_ATTRIBUTE) else {
    return;
  };
  let _ = row.remove_attribute(DF_LABEL_ATTRIBUTE);
  if df_label_held(row, &record).is_some() {
    return;
  }
  let lost = record.splitn(3, ' ').nth(2).unwrap_or_default();
  let labels = row.get_attribute("labels").unwrap_or_default();
  let kept: Vec<&str> = labels.split_whitespace().filter(|l| *l != lost).collect();
  let _ = if kept.is_empty() {
    row.remove_attribute("labels")
  } else {
    row.set_attribute("labels", &kept.join(" "))
  };
}

/// The last equation or equation group opened before the current point of the document whose number is `number`.
fn last_equation_numbered(document: &mut Document, number: &str) -> Option<Node> {
  const NUMBERED: &str = "[ltx:tags/ltx:tag[@role='refnum']]";
  let node = document.get_node().clone();
  let equations = ["preceding", "ancestor-or-self", "descendant"]
    .map(|axis| s!("{axis}::ltx:equation{NUMBERED} | {axis}::ltx:equationgroup{NUMBERED}"))
    .join(" | ");
  let equations = document.findnodes(&equations, Some(&node));
  equations.into_iter().rev().find(|equation| {
    let refnum = document.findvalues("ltx:tags/ltx:tag[@role='refnum']", Some(equation));
    refnum.first().is_some_and(|refnum| refnum.trim() == number)
  })
}

/// Adds `label` to the current node's `labels` (kept sorted, as Perl's `\label` constructor does); the later `\label`
/// of a key wins (`release_earlier_label_holders`; witness 2001.00288's `\label{algo2}` on a line and again on its
/// algorithm, pdflatex "Algorithm 2").
fn label_current_node(document: &mut Document, label: Option<String>) -> Result<()> {
  let node = document.get_node().clone();
  label_node(document, node, label)
}

/// [`label_current_node`] on `node`.
fn label_node(document: &mut Document, mut node: Node, label: Option<String>) -> Result<()> {
  let mut labels: HashMap<String, bool> = HashMap::default();
  if let Some(label) = &label {
    labels.insert(label.clone(), true);
  }
  for label in node
    .get_attribute("labels")
    .unwrap_or_default()
    .split_whitespace()
  {
    labels.insert(label.to_string(), true);
  }
  let mut sorted_labels: Vec<String> = labels.into_keys().collect();
  sorted_labels.sort();
  document.set_attribute(&mut node, "labels", &sorted_labels.join(" "))?;
  if let Some(label) = label
    && node
      .get_attribute("labels")
      .is_some_and(|labels| labels.split_whitespace().any(|l| l == label))
  {
    document.release_earlier_label_holders(&label, &node);
  }
  Ok(())
}

/// The display starting now takes its "Multiple \label's" silence ([`MULTIPLE_LABELS_SILENT`]) with it.
pub fn multiple_labels_silent() -> bool { lookup_bool(MULTIPLE_LABELS_SILENT) }

/// The display starting now is empheq's ([`DISPLAY_EMPTIES_DF_LABEL`]).
pub fn display_empties_df_label() -> bool { lookup_bool(DISPLAY_EMPTIES_DF_LABEL) }

/// amsmath's "Multiple \label's" (amsmath.sty:1230-1236): a `\label` in a display while `\df@label` holds `lost`;
/// none where the display is `silent` ([`multiple_labels_silent`]).
fn multiple_labels_error(lost: &str, silent: bool) -> Result<()> {
  if silent {
    return Ok(());
  }
  let lost = lost.strip_prefix("LABEL:").unwrap_or(lost);
  Error!(
    "latex",
    "amsmath",
    s!("Package amsmath Error: Multiple \\label's: label '{lost}' will be lost")
  );
  Ok(())
}

/// The label an earlier display left in amsmath's `\df@label`, taken out of it by the display `node` is of.
fn take_carried_label(node: &Node) -> Option<String> {
  let label = df_label_held(node, &lookup_string(CARRIED_LABEL))?;
  assign_value(CARRIED_LABEL, "", Some(Scope::Global));
  Some(label)
}

/// amsmath's `\mathdisplay` (`{equation}`, `{equation*}`, `\[`, amsmath.sty:2800) empties `\df@label`: the label an
/// earlier display left, or the display this one stands in holds, is lost (pdflatex `??`; `df_label_held`). A `$$`
/// display, `{eqnarray}` and `{multline*}` keep it.
pub fn clear_carried_label() {
  assign_value(
    DF_LABEL_EMPTIED,
    Stored::Int(df_label_emptied() + 1),
    Some(Scope::Global),
  );
}

/// amsmath's `\label@in@display` in the align family (amsmath.sty:1230-1236): the key waits on the display's group as
/// `\df@label`, replacing one still waiting with the "Multiple \label's" error, until a tagged row makes it
/// ([`make_waiting_label`]). False outside such a group (a label in a box the display holds is placed as before).
fn wait_for_a_tag(document: &mut Document, label: &str) -> Result<bool> {
  let mut node = Some(document.get_node().clone());
  while let Some(mut group) = node {
    if group.get_name() == "equationgroup" {
      if group.get_attribute(LABELS_WAIT_ATTRIBUTE).is_none() {
        return Ok(false);
      }
      if let Some(lost) = waiting_label(&group) {
        multiple_labels_error(
          &lost,
          group.get_attribute(LABELS_SILENT_ATTRIBUTE).is_some(),
        )?;
      }
      // (`\label{}` stores an empty `\df@label`, which is `\@empty`: no label waits; 1508.05984)
      if label.strip_prefix("LABEL:").unwrap_or(label).is_empty() {
        let _ = group.remove_attribute(WAITING_LABEL_ATTRIBUTE);
      } else {
        let record = df_label_record(&group, label);
        document.set_attribute(&mut group, WAITING_LABEL_ATTRIBUTE, &record)?;
      }
      return Ok(true);
    }
    // (a display of its own in the group, an `\intertext`'s `{equation}`: `\endmathdisplay@a` makes its label,
    // amsmath.sty:2821-2830)
    let parent = group.get_parent();
    if group.get_name() == "equation"
      && parent
        .as_ref()
        .is_none_or(|p| p.get_name() != "equationgroup")
    {
      return Ok(false);
    }
    node = parent;
  }
  Ok(false)
}

/// An align-family or `{gather}` group opens (the current node): the label an earlier display left in `\df@label`
/// (`\start@align`/`\start@gather` do not empty it) waits on it. Repro
/// `cross-references/amsmath_align_star_label_names_the_next_align_row.tex`.
pub fn wait_with_carried_label(document: &mut Document) -> Result<()> {
  let mut group = document.get_node().clone();
  if let Some(label) = take_carried_label(&group) {
    let record = df_label_record(&group, &label);
    document.set_attribute(&mut group, WAITING_LABEL_ATTRIBUTE, &record)?;
  }
  Ok(())
}

/// An amsmath row closes (the current node) and calls `\make@display@tag`, which makes the waiting `\df@label` in its
/// tag cell (amsmath.sty:1240-1252): the align family's under `\iftag@` only (`\math@cr@@@align`, :1833-1843), so a
/// `\label` on a `\nonumber`/`\notag` row names the next tagged row (Perl leaves it on its row, `\autoref` naming the
/// section); `{gather}`'s on every row (`every_row`, `\math@cr@@@gather`, :1621-1627), where the row's own `\label`
/// meets the waiting one with "Multiple \label's". Witness 2208.01343; OXIDIZED_DESIGN_DIVERGENCES #813; repros
/// `cross-references/amsmath_align_*`.
pub fn make_waiting_label(document: &mut Document, every_row: bool) -> Result<()> {
  let mut row = document.get_node().clone();
  let tagged = row.get_attribute(ROW_TAGGED_ATTRIBUTE).is_some();
  if tagged {
    let _ = row.remove_attribute(ROW_TAGGED_ATTRIBUTE);
  }
  if !(tagged || every_row) {
    return Ok(());
  }
  drop_emptied_label(&mut row);
  let Some(mut group) = row.get_parent() else {
    return Ok(());
  };
  let label = waiting_label(&group);
  let _ = group.remove_attribute(WAITING_LABEL_ATTRIBUTE);
  let Some(label) = label else {
    return Ok(());
  };
  if every_row && row.get_attribute("labels").is_some() {
    multiple_labels_error(
      &label,
      group.get_attribute(LABELS_SILENT_ATTRIBUTE).is_some(),
    )?;
    return Ok(());
  }
  label_current_node(document, Some(label))
}

/// An align-family or `{gather}` group closes (the current node): a label still waiting stays in `\df@label`, which
/// no display end empties (`\endalign`), for the next display's tag ([`wait_with_carried_label`],
/// [`multline_takes_carried_label`]) or until `{equation}`, `{equation*}` or `\[` empties it
/// ([`clear_carried_label`]); none taking it, pdflatex prints `??`. The display's last real row takes it instead when
/// a numbered empty row followed it, which normalization pruned (`PRUNED_NUMBER_ROW_PROPERTY`: `x &= 1 \label{a}
/// \nonumber \\ \end{align}`, pdflatex a = 1, also past an `\intertext`/`\noalign` between them; witnesses
/// 2606.12409, 1810.05854), or when the last row is tagged under ntheorem's `[amsmath,thmmarks]` (`last_row_tagged`,
/// ntheorem.sty:371-387 `\SetOnlyEndMark`; 2506.19332), the last real row when the empty one was pruned
/// (`PRUNED_LAST_ROW_PROPERTY`).
pub fn carry_waiting_label(document: &mut Document, last_row_tagged: bool) -> Result<()> {
  let mut group = document.get_node().clone();
  let _ = group.remove_attribute(LABELS_WAIT_ATTRIBUTE);
  let _ = group.remove_attribute(LABELS_SILENT_ATTRIBUTE);
  let _ = group.remove_attribute(LABEL_KEPT_ATTRIBUTE);
  let empties_df_label = group.get_attribute(EMPTIES_DF_LABEL_ATTRIBUTE).is_some();
  let _ = group.remove_attribute(EMPTIES_DF_LABEL_ATTRIBUTE);
  let mut rows = group.get_child_elements();
  rows.retain(|row| row.get_name() == "equation");
  // A marked row is the last real one: an `\intertext`/`\noalign` row after it is an `ltx:equation` here too.
  let (mut pruned_number_row, mut pruned_last_row) = (None, None);
  for row in &mut rows {
    for (property, marked) in [
      (PRUNED_NUMBER_ROW_PROPERTY, &mut pruned_number_row),
      (PRUNED_LAST_ROW_PROPERTY, &mut pruned_last_row),
    ] {
      if row.get_attribute(property).is_some() {
        let _ = row.remove_attribute(property);
        *marked = Some(row.clone());
      }
    }
  }
  let label = waiting_label(&group);
  let _ = group.remove_attribute(WAITING_LABEL_ATTRIBUTE);
  let Some(label) = label else {
    return Ok(());
  };
  let last_row = pruned_number_row.or_else(|| {
    last_row_tagged
      .then(|| pruned_last_row.or_else(|| rows.pop()))
      .flatten()
  });
  match last_row {
    Some(row) => label_node(document, row, Some(label)),
    None if empties_df_label => Ok(()),
    None => {
      let record = df_label_record(&group, &label);
      assign_value(CARRIED_LABEL, record, Some(Scope::Global));
      Ok(())
    },
  }
}

/// A `{multline}` or `{multline*}` built (its `ltx:equation` the current node's last child): its one tag (`tagged`,
/// `\iftag@`) makes the label an earlier display left (`\rendmultline@`'s `\make@display@tag`, amsmath.sty:2631-2648),
/// which its own `\label` meets with "Multiple \label's" instead (none if `silent`, [`multiple_labels_silent`]).
/// Untagged, it keeps the label for a later display, unless the display `empties_df_label`
/// ([`display_empties_df_label`]).
pub fn multline_takes_carried_label(
  document: &mut Document,
  tagged: bool,
  silent: bool,
  empties_df_label: bool,
) -> Result<()> {
  if let Some(equation) = document.get_node().get_last_child() {
    let labelled = equation.get_attribute("labels").is_some();
    if (labelled || tagged)
      && let Some(label) = take_carried_label(&equation)
    {
      if labelled {
        multiple_labels_error(&label, silent)?;
      } else {
        label_node(document, equation, Some(label))?;
      }
    }
  }
  if empties_df_label {
    clear_carried_label();
  }
  Ok(())
}

/// The keys and the list of a citation that prints nothing (`\lx@mark@nocite`, `\lx@mark@cite`), noted for the `.aux`.
fn unprinted_citation(key: Option<&Digested>) -> Result<SymHashMap<Stored>> {
  // Perl CleanBibKey: trim + remove internal spaces
  let bibrefs: String = key
    .map(|k| k.to_attribute())
    .unwrap_or_default()
    .chars()
    .filter(|c| !c.is_whitespace())
    .collect();
  crate::aux_record::note_citation(&bibrefs)?;
  let bibunit = lookup_value("CITE_UNIT")
    .map(|v| v.to_string())
    .unwrap_or_default();
  Ok(stored_map!("bibrefs" => bibrefs, "bibunit" => bibunit))
}

/// The `class` of a citation's `ltx:bibref` that says how its numbers print (the post stage's `make_bibcite`, where
/// the entries' numbers are known): `ltx_cite_sort` orders the keys by entry number, `ltx_cite_compress` joins a run of
/// three or more consecutive numbers with an en dash ("[1–3]"), `ltx_cite_unsorted_first` puts the keys with no number
/// before the sorted ones (cite.sty's order). `CITE_SORTCITES`/`CITE_COMPRESS` are set by the package
/// that sorts: natbib's `sort`/`compress`/`sort&compress` options (natbib.sty:267-271, applied at :377 `\NAT@sort@cites`
/// and :401 in `\NAT@citexnum`), which revtex4*.cls (revtex4-2.cls:7042 `\RequirePackage[sort&compress]{natbib}`),
/// achemso (achemso.cls:1396-1398) and acmart (`\bibstyle@acmnumeric`, acmart.cls:385-389) pass; cite.sty, which sorts
/// and compresses unless `nosort`/`nocompress` (cite.sty:95, :272-297, :412, :415). Perl's bindings ignore them
/// (natbib.sty.ltxml:69-71, cite.sty.ltxml:17-19): KNOWN_PERL_ERRORS #1072, OXIDIZED_DESIGN_DIVERGENCES #844.
fn cite_order_class() -> String {
  let mut classes = Vec::new();
  if lookup_bool("CITE_SORTCITES") {
    classes.push("ltx_cite_sort");
  }
  if lookup_bool("CITE_COMPRESS") {
    classes.push("ltx_cite_compress");
  }
  // (cite.sty prints a citation it cannot sort, a label not a number or an undefined key, at once, before the sorted
  // ones: cite.sty:225-230 `\@cite@gobbledump@now`; natbib after them, natbib.sty:1185-1200 `\NAT@nonsort@list`)
  if lookup_bool("CITE_SORTCITES") && lookup_bool("CITE_UNSORTED_FIRST") {
    classes.push("ltx_cite_unsorted_first");
  }
  classes.join(" ")
}

/// Record, globally as `lx@bibliography@normalfont`, the font the document's `\normalfont` selects where
/// `\bibliography` stands — latex.ltx's `\fontencoding\encodingdefault`, `\familydefault`, `\seriesdefault`,
/// `\shapedefault` (:14113-14121), each expanded now — as the `\normalfont` body, `\fontencoding{…}\lx@normalfont@base
/// \fontfamily{…}\fontseries{…}\fontshape{…}\selectfont` (sect13.rs), the `.bib` session (bib_session.rs) digests its
/// entries in. That session runs after the document, in its live state, so its own
/// `\normalfont` read the defaults of the document's END: cmpj3.sty's `\ukrainianpart` after the bibliography
/// (`\renewcommand\familydefault{\sfdefault}`, 2603.23615) set the entries sans where pdflatex's bibliography,
/// typeset in place, is serif. OXIDIZED_DESIGN_DIVERGENCES #779; guard
/// `06_cluster_bibliography::bib_entries_take_the_defaults_where_the_bibliography_stands`.
fn record_bibliography_normalfont() -> Result<()> {
  let mut tokens = Vec::new();
  for (default, select) in [
    ("\\encodingdefault", "\\fontencoding"),
    ("\\familydefault", "\\fontfamily"),
    ("\\seriesdefault", "\\fontseries"),
    ("\\shapedefault", "\\fontshape"),
  ] {
    if lookup_definition(&T_CS!(default))?.is_none() {
      return Ok(());
    }
    let code = Expand!(T_CS!(default)).to_string();
    tokens.push(T_CS!(select));
    tokens.push(T_BEGIN!());
    tokens.extend(Explode!(code.trim()));
    tokens.push(T_END!());
    if select == "\\fontencoding" {
      // as `\normalfont` (sect13.rs): an unknown family resets to LaTeXML's serif, not the font in force
      tokens.push(T_CS!("\\lx@normalfont@base"));
    }
  }
  tokens.push(T_CS!("\\selectfont"));
  assign_value(
    "lx@bibliography@normalfont",
    Tokens::new(tokens),
    Some(Scope::Global),
  );
  Ok(())
}

/// A labelled node answers, for each role whose tags are held (`type_tag_deferred`, `\lx@tag@intags@held`; ruling 7e),
/// for the tag a reference to its labels prints: its own tag of that role, else the nearest ancestor's — CrossRef's
/// walk up for a show word the labelled entry lacks (`\section*` under a numbered chapter prints the chapter's).
/// Every label counts, however it was set (`\lx@label`, longtable's `labels=`, a panel merge), as the node closes.
/// The held diagnostics are raised if a reference shows the role (logger.rs `replay_shown_deferred`). Witness
/// biblatex-gost-examples.
/// A role held with another's name (cleveref's document formats, `refnum`) is the nearest numbered node's: the format of
/// an item is not that of an equation in it (2412.10241), but is an `equation*`'s, whose label names the item.
fn tie_held_tags(node: &Node, labels: &str) {
  let mut roles = held_tag_roles(with_mapping_keys("type_tag_deferred", |keys| keys));
  // A node's element children, walked lazily (an ancestor may be wide: the document root).
  let elements = |parent: &Node| {
    std::iter::successors(parent.get_first_child(), |child| child.get_next_sibling())
      .filter(|child| child.get_type() == Some(NodeType::ElementNode))
  };
  // (a tag of another role held for a self-naming `\<type>name`, `tag_forms`, answers for its own node: ntheorem's
  // `\thref` prints the typerefnum)
  if util::logger::deferred_kept() {
    for tags in elements(node).filter(|child| child.get_name() == "tags") {
      for tag in elements(&tags).filter(|tag| tag.has_attribute("_deferred")) {
        if let Some(role) = tag.get_attribute("role")
          && !roles.contains(&role)
        {
          roles.push(role);
        }
      }
    }
  }
  if roles.is_empty() {
    return;
  }
  let own_tag = |owner: &Node, role: &str| {
    elements(owner)
      .filter(|child| child.get_name() == "tags")
      .find_map(|tags| {
        elements(&tags).find(|tag| tag.get_attribute("role").as_deref() == Some(role))
      })
  };
  for role in &roles {
    let bound = with_mapping("type_tag_deferred", role, |held| match held {
      Some(Stored::String(bound)) => Some(to_string(*bound)),
      _ => None,
    });
    let mut cursor = Some(node.clone());
    while let Some(current) = cursor {
      if let Some(tag) = own_tag(&current, role) {
        if let Some(id) = tag
          .get_attribute("_deferred")
          .and_then(|id| id.parse().ok())
        {
          for label in labels.split_whitespace() {
            util::logger::defer_to_label(label, role, id);
          }
        }
        break;
      }
      if bound
        .as_deref()
        .is_some_and(|bound| own_tag(&current, bound).is_some())
      {
        break;
      }
      cursor = current.get_parent();
    }
  }
}

/// The cleveref type names of a labelled node (its own `creftype` tags, else the nearest ancestor's, as
/// [`tie_held_tags`] walks), its labels' type in a `\cref` list (`settle_cref_lists`). cleveref compares the types'
/// `\cref` formats (`\cref@isrefsametype`, cleveref.sty:527-559), two even where their names are equal (CREFSAMETYPE).
fn record_cref_types(node: &Node, labels: &str) {
  if lookup_mapping("type_tag_formatter", "creftype").is_none() {
    return;
  }
  let elements = |parent: &Node| {
    std::iter::successors(parent.get_first_child(), |child| child.get_next_sibling())
      .filter(|child| child.get_type() == Some(NodeType::ElementNode))
  };
  let mut cursor = Some(node.clone());
  while let Some(current) = cursor {
    let names: Vec<String> = elements(&current)
      .filter(|child| child.get_name() == "tags")
      .flat_map(|tags| elements(&tags).collect::<Vec<_>>())
      .filter(|tag| {
        tag
          .get_attribute("role")
          .is_some_and(|role| CREF_TYPE_ROLES.contains(&role.as_str()))
      })
      .map(|tag| {
        s!(
          "{}={}",
          tag.get_attribute("role").unwrap_or_default(),
          tag.get_content()
        )
      })
      .collect();
    if !names.is_empty() {
      let key = names.join("\u{1}");
      for label in labels.split_whitespace() {
        assign_mapping("cref_label_type", label, Some(key.clone()));
      }
      return;
    }
    cursor = current.get_parent();
  }
}

/// The tag roles of a cleveref type's names (cleveref_sty.rs `CREF_TAG_ROLES`).
const CREF_TYPE_ROLES: [&str; 4] = [
  "creftype",
  "creftypecap",
  "creftypeplural",
  "creftypepluralcap",
];

/// Groups each `\cref` list (cleveref_sty.rs `cref_multi`, its references' `_cref_list`) by its targets' types, as
/// cleveref.sty:931-1041 `\@cref` does (`\cref@processgroupall`, :801-821; group conjunctions :962-972). Before
/// `replay_shown_deferred`. Each reference's label, link and show move to its grouped place, which keeps its font,
/// colour and wrapper; the text between two places becomes its grouped conjunction's, read from the conjunction's
/// definition, so no conjunction is digested twice. Two labels are of one type when their targets' type names are.
/// 2202.07595, 1802.03803; guard rows `cross-references/cleveref_mixed_type_list_*` (OD #1228).
pub fn settle_cref_lists(document: &mut Document, root: &Node) -> Result<()> {
  let mut lists: Vec<(String, Vec<Node>)> = Vec::new();
  for mut reference in document.findnodes("descendant-or-self::ltx:ref[@_cref_list]", Some(root)) {
    let id = reference.get_attribute("_cref_list").unwrap_or_default();
    reference.remove_attribute("_cref_list").ok();
    match lists.iter_mut().find(|(other, _)| *other == id) {
      Some((_, members)) => members.push(reference),
      None => lists.push((id, vec![reference])),
    }
  }
  for (id, references) in lists {
    let Some(record) = lookup_mapping("cref_list", &id).map(|record| record.to_string()) else {
      continue;
    };
    let fields: Vec<&str> = record.split('\u{1}').collect();
    let shows: Vec<&str> = fields
      .get(1)
      .map_or_else(Vec::new, |shows| shows.split(';').collect());
    let size = fields[0].parse::<usize>().unwrap_or(0);
    if fields.len() != 8 || shows.len() != 7 || size < 2 {
      continue;
    }
    // (a list digested once and absorbed twice, a caption's and its copy's, is two)
    for list in references.chunks_exact(size) {
      group_cref_list(document, list, &shows, &fields[2..])?;
    }
  }
  Ok(())
}

/// A `\cref` list's conjunctions in cleveref_sty.rs `CREF_LIST_CONJUNCTIONS`' order: pair, middle, last, the groups'.
const CREF_PAIR: usize = 0;
const CREF_MIDDLE: usize = 1;
const CREF_LAST: usize = 2;
const CREF_GROUP: usize = 3;

/// Groups one `\cref` list of `references` by type (`settle_cref_lists`): each reference's place takes the reference
/// of its grouped position, its show by position (`shows`), and each conjunction between the text of its grouped kind
/// (`texts`); a list whose conjunctions are not all text, nor the text between its references theirs, is left as built.
fn group_cref_list(
  document: &mut Document,
  references: &[Node],
  shows: &[&str],
  texts: &[&str],
) -> Result<()> {
  let mut groups: Vec<(Option<String>, Vec<usize>)> = Vec::new();
  for (index, reference) in references.iter().enumerate() {
    let key = reference
      .get_attribute("labelref")
      .and_then(|label| lookup_mapping("cref_label_type", &label))
      .map(|key| key.to_string());
    match groups.iter_mut().find(|(other, _)| *other == key) {
      Some((_, members)) => members.push(index),
      None => groups.push((key, vec![index])),
    }
  }
  if groups.len() < 2 {
    return Ok(());
  }
  let n = references.len();
  let built = |gap: usize| match gap {
    _ if n == 2 => CREF_PAIR,
    _ if gap + 2 < n => CREF_MIDDLE,
    _ => CREF_LAST,
  };
  let count = groups.len();
  let (mut order, mut placed, mut kinds) = (Vec::new(), Vec::new(), Vec::new());
  for (index, (_, members)) in groups.iter().enumerate() {
    let size = members.len();
    for (position, member) in members.iter().enumerate() {
      let show = match (position, size) {
        (0, 1) => shows[if index == 0 { 0 } else { 2 }],
        (0, _) => shows[if index == 0 { 1 } else { 3 }],
        (1, 2) => shows[4],
        (p, k) if p + 1 < k => shows[5],
        _ => shows[6],
      };
      // (the kind of the conjunction before it: cleveref.sty:962-972 between groups)
      let kind = match (position, size) {
        (0, _) if index == 0 => None,
        (0, _) if count == 2 => Some(CREF_GROUP),
        (0, _) if index + 1 < count => Some(CREF_GROUP + 1),
        (0, _) => Some(CREF_GROUP + 2),
        (1, 2) => Some(CREF_PAIR),
        (p, k) if p + 1 < k => Some(CREF_MIDDLE),
        _ => Some(CREF_LAST),
      };
      kinds.extend(kind);
      order.push(*member);
      placed.push(show);
    }
  }
  let text = |kind: usize| texts.get(kind).copied().filter(|text| *text != "\u{2}");
  let mut gaps = Vec::new();
  for (gap, kind) in kinds.iter().enumerate() {
    let (Some(old), Some(new)) = (text(built(gap)), text(*kind)) else {
      return Ok(());
    };
    let Some(found) = cref_gap(&references[gap], &references[gap + 1]) else {
      return Ok(());
    };
    let found_text: String = found.texts.iter().map(Node::get_content).collect();
    if found_text != old || (found.texts.is_empty() && !new.is_empty()) {
      return Ok(());
    }
    gaps.push((found, new, *kind));
  }
  // A reference's identity moves to its grouped place; its font and colour stay with the place.
  let identities: Vec<_> = references
    .iter()
    .map(|reference| {
      let attributes = ["labelref", "class", "href"].map(|name| reference.get_attribute(name));
      let children = reference.get_child_nodes();
      for child in &children {
        child.clone().unlink_node();
      }
      (attributes, children, reference.get_attribute("show"))
    })
    .collect();
  for (place, source) in order.iter().enumerate() {
    let mut reference = references[place].clone();
    let (attributes, children, show) = &identities[*source];
    for (name, value) in ["labelref", "class", "href"].iter().zip(attributes) {
      match value {
        Some(value) => reference.set_attribute(name, value).ok(),
        None => reference.remove_attribute(name).ok(),
      };
    }
    for child in children {
      reference.add_child(&mut child.clone()).ok();
    }
    reference.set_attribute("show", placed[place]).ok();
    if show.as_deref() != Some(placed[place])
      && let Some(label) = &attributes[0]
    {
      util::logger::note_label_use(label, placed[place]);
    }
  }
  for (gap, (found, new, kind)) in gaps.into_iter().enumerate() {
    if kind == built(gap) {
      continue;
    }
    let mut nodes = found.texts.into_iter();
    if let Some(mut first) = nodes.next() {
      first.set_content(new).ok();
    }
    for node in nodes {
      document.remove_node(node);
    }
    // (the conjunction between groups is no format's, crossref.rs `settle_cref_conjunctions`)
    if kind >= CREF_GROUP {
      for conjunction in found.conjunctions {
        document.unwrap_nodes(conjunction)?;
      }
    }
  }
  Ok(())
}

/// What is between two references of a `\cref` list: its text nodes and the conjunctions among them.
#[derive(Default)]
struct CrefGap {
  texts:        Vec<Node>,
  conjunctions: Vec<Node>,
}

/// The text between two references of a `\cref` list, through the elements the second opens and the conjunctions a
/// document's multi format holds (`\lx@cref@conjunction`); `None` where anything else is between.
fn cref_gap(from: &Node, to: &Node) -> Option<CrefGap> {
  let after = |node: &Node| {
    let mut cursor = node.clone();
    loop {
      if let Some(next) = cursor.get_next_sibling() {
        return Some(next);
      }
      cursor = cursor.get_parent()?;
    }
  };
  let opened: Vec<Node> = std::iter::successors(to.get_parent(), Node::get_parent).collect();
  let mut gap = CrefGap::default();
  let mut cursor = after(from);
  while let Some(node) = cursor {
    if node == *to {
      return Some(gap);
    }
    cursor = match node.get_type() {
      Some(NodeType::TextNode) => {
        gap.texts.push(node.clone());
        after(&node)
      },
      Some(NodeType::ElementNode) if opened.contains(&node) => node.get_first_child(),
      Some(NodeType::ElementNode)
        if node.get_name() == "text"
          && node.get_attribute("class").is_some_and(|class| {
            class
              .split_whitespace()
              .any(|name| name == "ltx_cref_conjunction")
          })
          && node
            .get_child_nodes()
            .iter()
            .all(|child| child.get_type() == Some(NodeType::TextNode)) =>
      {
        gap.texts.extend(node.get_child_nodes());
        gap.conjunctions.push(node.clone());
        after(&node)
      },
      Some(NodeType::ElementNode) => return None,
      _ => after(&node),
    };
  }
  None
}

/// The roles whose tags are held (`type_tag_deferred`'s keys), sorted: the order the labels answer for them in, so the
/// order a reference showing two of them replays their diagnostics in (logger.rs `replay_shown_deferred`) is the
/// roles' and not the symbol table's, which follows the dump's load order (det354 B3).
fn held_tag_roles(keys: Vec<SymStr>) -> Vec<String> {
  let mut roles: Vec<String> = keys.into_iter().map(to_string).collect();
  roles.sort_unstable();
  roles
}

/// Removes the empty held tags of `node` (`note_empty_held_tag`: kept for their diagnostics, now tied to the labels
/// of `node` or of the nodes inside it, which closed first), and its `ltx:tags` if that leaves it empty.
fn remove_empty_held_tags(document: &mut Document, node: &Node) {
  let children = |parent: &Node| {
    std::iter::successors(parent.get_first_child(), |child| child.get_next_sibling())
      .filter(|child| child.get_type() == Some(NodeType::ElementNode))
      .collect::<Vec<_>>()
  };
  for tags in children(node)
    .into_iter()
    .filter(|child| child.get_name() == "tags")
  {
    let mut removed = false;
    for tag in children(&tags) {
      if tag.get_name() == "tag"
        && tag.get_first_child().is_none()
        && tag.has_attribute("_deferred")
      {
        document.remove_node(tag);
        take_empty_held_tag();
        removed = true;
      }
    }
    if removed && tags.get_first_child().is_none() {
      document.remove_node(tags);
    }
  }
}

/// Settles the held tags once the document is built, before `replay_shown_deferred`: each is tied to its owner's labels
/// (the element holding its `ltx:tags`), and empty ones are removed (OD #845). Witness 2205.00263. Guards
/// `perfect_kernel_batch78j::cleveref_format_errors_in_minipage_panels`, guard rows
/// `cross-references/cleveref_type_name_error_in_minipage_panels`, `…/autoref_name_error_in_minipage_panels`.
pub fn settle_held_tags(document: &mut Document, root: &Node) {
  if !util::logger::deferred_kept() {
    return;
  }
  for tag in document.findnodes("descendant-or-self::ltx:tag[@_deferred]", Some(root)) {
    let role = tag.get_attribute("role").unwrap_or_default();
    if let Some(id) = tag
      .get_attribute("_deferred")
      .and_then(|id| id.parse().ok())
    {
      let owned = tag
        .get_parent()
        .filter(|tags| tags.get_name() == "tags")
        .and_then(|tags| tags.get_parent())
        .and_then(|owner| owner.get_attribute("labels"));
      for label in owned.iter().flat_map(|labels| labels.split_whitespace()) {
        util::logger::defer_to_label(label, &role, id);
      }
    }
    if tag.get_first_child().is_some() {
      continue;
    }
    let tags = tag.get_parent();
    document.remove_node(tag);
    take_empty_held_tag();
    if let Some(tags) = tags
      && tags.get_name() == "tags"
      && !std::iter::successors(tags.get_first_child(), Node::get_next_sibling)
        .any(|child| child.get_type() == Some(NodeType::ElementNode))
    {
      document.remove_node(tags);
    }
  }
}

/// The units a bibliography may take the heading of: those whose model takes `BackMatter.class`
/// (LaTeXML-structure.rnc:69-163), which a bibliography closes as section-level back matter
/// (`adjust_backmatter_element`) — an `\appendix`'s unit too (`\appendix \section*{References}` then the entries in
/// a `{quote}`, astro-ph0503283).
const BIBLIOGRAPHY_HEADED_UNITS: &[&str] = &[
  "ltx:part",
  "ltx:chapter",
  "ltx:appendix",
  "ltx:section",
  "ltx:subsection",
  "ltx:subsubsection",
  "ltx:paragraph",
  "ltx:subparagraph",
];

fn is_heading_unit(node: &Node) -> bool {
  with(model::get_node_qname(node), |q| {
    BIBLIOGRAPHY_HEADED_UNITS.contains(&q)
  })
}

fn is_heading_part(node: &Node) -> bool {
  with(model::get_node_qname(node), |q| {
    matches!(q, "ltx:tags" | "ltx:title" | "ltx:toctitle")
  })
}

/// The text of a unit's title without its number tag, spaces collapsed, a closing `.`/`:` and case ignored; empty
/// when it has none.
fn heading_text(unit: &Node) -> String {
  let Some(title) = unit
    .get_child_elements()
    .into_iter()
    .find(|c| with(model::get_node_qname(c), |q| q == "ltx:title"))
  else {
    return String::new();
  };
  let mut text = String::new();
  for child in title.get_child_nodes() {
    if !with(model::get_node_qname(&child), |q| q == "ltx:tag") {
      text.push_str(&child.get_content());
    }
  }
  let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
  text.trim_end_matches(['.', ':']).to_lowercase()
}

/// A paragraph or list with no text and nothing but paragraphs and lists inside: Pandoc's `{CSLReferences}` list
/// whose `\bibitem`s opened the bibliography, a `\phantomsection`'s paragraph.
fn is_empty_block(node: &Node) -> bool {
  with(model::get_node_qname(node), |q| {
    matches!(
      q,
      "ltx:para" | "ltx:p" | "ltx:itemize" | "ltx:enumerate" | "ltx:description" | "ltx:item"
    )
  }) && node.get_content().trim().is_empty()
    && node.get_child_elements().iter().all(is_empty_block)
}

/// A bibliography right after a unit that heads it takes that unit's place (user 2026-10-06), else the document has
/// two headings, the first over nothing: the author's `\section{References}` over the `\bibitem`s that open the
/// bibliography — Pandoc's citeproc `{CSLReferences}` (2609.02899), `\bibitem`s in an `{enumerate}` (Perl the same,
/// KNOWN_PERL_ERRORS #512) — or before `{thebibliography}` (OXIDIZED_DESIGN_DIVERGENCES #456). The unit heads it when
/// titled as the bibliography is; or, holding nothing else, when the bibliography has no title
/// (`\renewcommand\refname{}`) or the `\bibitem`s opened the bibliography in it — the PDF prints that heading over
/// them, not `\refname`. Its heading (tags, title, toctitle) and labels replace the bibliography's own, its other content goes
/// before the entries, and the unit is removed. Whether it did.
fn absorb_bibliography_heading(document: &mut Document, bibliography: &Node) -> Result<bool> {
  if bibliography
    .get_attribute("class")
    .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_nodisplay"))
  {
    return Ok(false);
  }
  // The unit just before the bibliography in document order: its previous sibling, or that one's last unit, …
  let Some(mut unit) = bibliography.get_prev_element_sibling() else {
    return Ok(false);
  };
  if !is_heading_unit(&unit) {
    return Ok(false);
  }
  while let Some(last) = unit.get_last_element_child()
    && is_heading_unit(&last)
  {
    unit = last;
  }
  let unit_title = heading_text(&unit);
  if unit_title.is_empty() {
    return Ok(false);
  }
  let (heading, rest): (Vec<Node>, Vec<Node>) = unit
    .get_child_elements()
    .into_iter()
    .partition(is_heading_part);
  let (emptied, body): (Vec<Node>, Vec<Node>) = rest.into_iter().partition(is_empty_block);
  let bibliography_title = heading_text(bibliography);
  let opened_here = unit.get_attribute("_bibliography_opened").is_some();
  // Titled as the bibliography, the unit heads it with what it holds; else only when it holds nothing else, as a
  // `\section{Conclusion}` with its text before an untitled bibliography stays the conclusion.
  if !(unit_title == bibliography_title
    || ((bibliography_title.is_empty() || opened_here) && body.is_empty()))
  {
    return Ok(false);
  }
  if !body
    .iter()
    .all(|n| document::can_contain_node(bibliography, n))
  {
    return Ok(false);
  }
  for own in bibliography
    .get_child_elements()
    .into_iter()
    .filter(is_heading_part)
  {
    document.remove_node(own);
  }
  // after the bibliography's front matter (an abstract, a date), where its model has the heading
  let anchor = bibliography
    .get_child_elements()
    .into_iter()
    .find(|child| !is_front_matter(child));
  let mut target = bibliography.clone();
  for mut node in heading.into_iter().chain(body) {
    node.unlink();
    match &anchor {
      Some(anchor) => {
        anchor.clone().add_prev_sibling(&mut node)?;
      },
      None => {
        target.add_child(&mut node)?;
      },
    }
  }
  // the unit's labels, those in the paragraphs it is left with, and the bibliography's own
  let mut labels: Vec<String> = unit.get_attribute("labels").into_iter().collect();
  for block in &emptied {
    collect_labels(block, &mut labels);
  }
  labels.extend(bibliography.get_attribute("labels"));
  if !labels.is_empty() {
    document.set_attribute(&mut target, "labels", &labels.join(" "))?;
  }
  document.remove_node(unit);
  Ok(true)
}

/// The bibliography a heading inside the author's `{thebibliography}` interrupted before any entry
/// (`\lx@bibliography@sectioned`): `\begin{thebibliography}{99}\section*{References}\bibitem…`, the revtex4/4-1 papers'
/// shape (1702.06834, 2402.15720, 2110.15342). pdflatex prints the environment's heading and then the author's, the
/// same twice; the bibliography that took the author's heading (`absorb_bibliography_heading`) is the one, and the
/// first, holding no entry and nothing but its heading, goes, its labels with the second. Kept when its heading is
/// another's than the author's (a "References" over the topical `\section*`s of hep-th0109182): the PDF prints both.
fn prune_interrupted_bibliography(document: &mut Document, bibliography: &Node) -> Result<()> {
  // the element before it in document order, past the heading of a unit it opens (a frame's, 1301.0681)
  let mut current = bibliography.clone();
  let previous = loop {
    match current.get_prev_element_sibling() {
      Some(previous) if is_heading_part(&previous) => current = previous,
      Some(previous) => break previous,
      None => match current.get_parent() {
        Some(parent) if is_heading_unit(&parent) => current = parent,
        _ => return Ok(()),
      },
    }
  };
  if document::get_node_qname(&previous) != pin!("ltx:bibliography")
    || !document
      .findnodes("descendant::ltx:bibitem", Some(&previous))
      .is_empty()
    || !previous.get_child_elements().iter().all(|child| {
      is_heading_part(child)
        || (with(model::get_node_qname(child), |q| q == "ltx:biblist")
          && child.get_content().trim().is_empty())
    })
  {
    return Ok(());
  }
  // (titles compared as `absorb_bibliography_heading` compares a unit's with the bibliography's: case, spaces and a
  // closing `.`/`:` ignored — the ruling of 2026-10-06 that a unit titled as the bibliography heads it)
  let title = heading_text(&previous);
  if !title.is_empty() && title != heading_text(bibliography) {
    return Ok(());
  }
  let mut labels: Vec<String> = Vec::new();
  collect_labels(&previous, &mut labels);
  labels.extend(bibliography.get_attribute("labels"));
  let mut target = bibliography.clone();
  if !labels.is_empty() {
    document.set_attribute(&mut target, "labels", &labels.join(" "))?;
  }
  let freed = previous.get_attribute_ns("id", XML_NS);
  document.remove_node(previous);
  // …and its id: the continuation took its number (`begin_bibliography_clean`), its entries `bib.bibN`, but met the
  // id still taken when it was built (`biba`, Document.pm:1447-1456 recordID's modifyID); freed (:1460 unRecordID),
  // it is the survivor's, the one bibliography's `bib` (OXIDIZED_DESIGN_DIVERGENCES #653).
  if let Some(freed) = freed
    && let Some(own) = target.get_attribute_ns("id", XML_NS)
    && own != freed
    && document
      .findnodes("descendant::ltx:bibitem[@xml:id]", Some(&target))
      .first()
      .and_then(|entry| entry.get_attribute_ns("id", XML_NS))
      .is_some_and(|id| id.starts_with(&s!("{freed}.")))
  {
    document.unrecord_id(&own);
    let _ = target.remove_attribute_ns("id", XML_NS);
    document.set_attribute(&mut target, "xml:id", &freed)?;
  }
  Ok(())
}

/// The phantom entries (OXIDIZED_DESIGN #155, the `ltx:bibitem` note above) anywhere inside `root` — wherever the
/// `\par` that made one put it: in a list, in a float or table inside the bibliography (astro-ph0102416), in an entry's
/// tag (0904.3343, physics0603210), in an entry whose block it opened inside (2301.05139: 20, 0801.2060, 1007.2457),
/// after the bibliography (2403.05651, swept at the document's close). Last first, so an entry holding only phantoms is
/// one when it is reached.
fn prune_phantom_entries(document: &mut Document, root: &Node) {
  let entries = document.findnodes("descendant::ltx:bibitem", Some(root));
  for entry in entries.into_iter().rev() {
    if is_phantom_entry(document, &entry) {
      document.remove_node(entry);
    }
  }
}

/// A phantom entry: no key, no label of the author's (`\bibitem[Baker(2001)]{}` prints its label: `_labelled`, kernel
/// and natbib), and blocks (none at all, too) holding no text, only font runs (a `{\small` group before the first
/// `\bibitem`, 0801.2060) and page breaks — keyless entries are the norm in an aas `\references`, and one holding a
/// figure panel (astro-ph0102416: 12 of Figure 2's, astro-ph9902080 `heating.ps`), a formula, a rule, a reference, a
/// citation, a line break or an error mark is content.
fn is_phantom_entry(document: &mut Document, entry: &Node) -> bool {
  if entry
    .get_attribute("key")
    .is_some_and(|k| !k.trim().is_empty())
    || entry.has_attribute("_labelled")
    // anything but its tags and blocks (a float the `\par` opened it in, malformed) is not the phantom's to remove
    || !entry.get_child_elements().iter().all(|c| {
      with(model::get_node_qname(c), |q| q == "ltx:tags" || q == "ltx:bibblock")
    })
  {
    return false;
  }
  let blocks: Vec<Node> = entry
    .get_child_elements()
    .into_iter()
    .filter(|c| document::get_node_qname(c) == pin!("ltx:bibblock"))
    .collect();
  blocks.iter().all(|block| {
    block.get_content().trim().is_empty()
      && document
        .findnodes("descendant::*", Some(block))
        .iter()
        .all(|n| {
          with(model::get_node_qname(n), |q| {
            q == "ltx:text" || q == "ltx:pagination"
          })
        })
  })
}

/// Prunes the entry just opened before this one when it holds nothing (Perl #2409, latex_constructs.pool.ltxml:4089-4100):
/// a keyless, labelless `\lx@bibitem`, or the recovery's own `\lx@pseudo@bibitem` — Perl's `\save@bibitem{}`, pruned
/// here, not at the bibliography's close, where it is placed first (0801.2060). Its id is the caller's to reuse.
fn prune_empty_entry_before() -> Result<bool> {
  let pruned_prev = with_box_list(|list| {
    list.last().is_some_and(|prev| match prev.data() {
      DigestedData::Whatsit(prev_ws_cell) => {
        let prev_ws = prev_ws_cell.borrow();
        let cs_str = prev_ws.get_definition().get_cs().to_string();
        (cs_str == "\\lx@bibitem"
          && prev_ws.get_arg(1).is_none()
          && prev_ws
            .get_arg(2)
            .is_none_or(|a| a.is_empty().unwrap_or(true)))
          || cs_str == "\\lx@pseudo@bibitem"
      },
      _ => false,
    })
  });
  if pruned_prev {
    with_box_list_mut_vec(|list| {
      list.pop();
    });
    Info!(
      "empty",
      "bibitem",
      "Encountered an empty \\bibitem, likely auto-opened without need. Pruning and reusing its id."
    );
  }
  Ok(pruned_prev)
}

/// A list auto-opened in the bibliography only for a phantom entry — the keyless `\save@bibitem{}` that a blank line or
/// `\\` after a float makes (`\par@in@bibliography`), pruned (`prune_phantom_entries`) — is left with
/// nothing, and goes with it (astro-ph0307431 left 21 empty lists, 0803.0740 14), when the bibliography closes.
/// The list the bibliography itself opens (`\thebibliography`'s `<ltx:biblist>`) is not auto-opened and stays, empty or
/// not.
fn remove_emptied_lists(document: &mut Document, root: &Node) {
  for list in document.findnodes("descendant::ltx:biblist", Some(root)) {
    if is_emptied_list(&list) {
      document.remove_node(list);
    }
  }
}

/// An auto-opened `ltx:biblist` with no entry left (`remove_emptied_lists`).
fn is_emptied_list(list: &Node) -> bool {
  with(model::get_node_qname(list), |q| q == "ltx:biblist")
    && list.has_attribute("_autoopened")
    && list.get_child_elements().is_empty()
}

/// A bibliography a `\bibitem` opened outside any bibliography (`\lx@mung@bibliography`, kernel and natbib alike) that no
/// unit heads (`absorb_bibliography_heading`) is headed as the PDF heads it, not with LaTeXML's `\refname` (user ruling
/// 2026-10-10; Perl always titles it `\refname`): the author's heading line just before it (`heading_line_run`: "{\bf
/// References}", 2003.07967, 2306.17386, 0806.0831; "Figure Captions", hep-ph9804413, hep-ph9804388) becomes its title and
/// leaves the body, else it has no visible title and no table-of-contents entry (quant-ph9706037, 1708.06608; pdflatex
/// lists nothing for it). The `ltx:bibliography` stays either way, and the lists its `\bibitem`s were taken from,
/// emptied, go (their labels to it).
fn head_implicit_bibliography(document: &mut Document, bibliography: &Node) -> Result<()> {
  // the paragraph before it in document order, past the lists the `\bibitem`s were taken from (emptied) and into the
  // unit it closed (the heading line ends a `\section`: 2003.07967, 2306.17386)
  let mut emptied = Vec::new();
  let mut previous = bibliography.get_prev_element_sibling();
  while let Some(node) = previous.clone() {
    if is_empty_block(&node) {
      previous = node.get_prev_element_sibling();
      emptied.push(node);
    } else if is_heading_unit(&node) {
      previous = node.get_last_element_child();
    } else {
      break;
    }
  }
  // …and the emptied lists ending that paragraph (`Text.\begin{enumerate}\bibitem…`)
  if let Some(paragraph) = &previous
    && with(model::get_node_qname(paragraph), |q| q == "ltx:para")
  {
    let mut last = paragraph.get_last_element_child();
    while let Some(node) = last
      && is_empty_block(&node)
    {
      last = node.get_prev_element_sibling();
      emptied.push(node);
    }
  }
  let own_title = bibliography
    .get_child_elements()
    .into_iter()
    .find(|c| with(model::get_node_qname(c), |q| q == "ltx:title"));
  let heading = previous
    .and_then(|paragraph| heading_line_run(document, &paragraph).map(|run| (paragraph, run)));
  let mut labels: Vec<String> = Vec::new();
  for block in emptied {
    collect_labels(&block, &mut labels);
    document.remove_node(block);
  }
  if let Some((paragraph, run)) = heading
    && let Some(mut title) = own_title
  {
    for own in bibliography
      .get_child_elements()
      .into_iter()
      .filter(|c| is_heading_part(c) && *c != title)
    {
      document.remove_node(own);
    }
    for old in title.get_child_nodes() {
      document.remove_node(old);
    }
    // the author's heading now, not the bibliography's own (`drop_own_bibliography_heading`)
    let _ = title.remove_attribute("_own_title");
    document.append_clone(&mut title, run.get_child_nodes())?;
    collect_labels(&paragraph, &mut labels);
    document.remove_node(paragraph);
  } else {
    drop_bibliography_heading(document, bibliography)?;
  }
  labels.extend(bibliography.get_attribute("labels"));
  if !labels.is_empty() {
    let mut target = bibliography.clone();
    document.set_attribute(&mut target, "labels", &labels.join(" "))?;
  }
  Ok(())
}

/// A bibliography the PDF prints no heading over: its heading parts (tags, title, toctitle) go, and so does its entry in
/// the TOC (`inlist="toc"`).
fn drop_bibliography_heading(document: &mut Document, bibliography: &Node) -> Result<()> {
  for own in bibliography
    .get_child_elements()
    .into_iter()
    .filter(is_heading_part)
  {
    document.remove_node(own);
  }
  let mut target = bibliography.clone();
  let lists: Vec<String> = target
    .get_attribute("inlist")
    .unwrap_or_default()
    .split_whitespace()
    .filter(|l| *l != "toc")
    .map(str::to_string)
    .collect();
  if lists.is_empty() {
    let _ = target.remove_attribute("inlist");
  } else {
    document.set_attribute(&mut target, "inlist", &lists.join(" "))?;
  }
  Ok(())
}

/// A continuation's own title (`_own_title`, `\thebibliography`), when it is still its title: it goes, with the TOC entry
/// it made. A title that came from elsewhere (an author's heading) stays.
fn drop_own_bibliography_heading(document: &mut Document, bibliography: &Node) -> Result<()> {
  let own = bibliography.get_child_elements().into_iter().any(|child| {
    with(model::get_node_qname(&child), |q| q == "ltx:title")
      && child.get_attribute("_own_title").is_some()
  });
  if own {
    drop_bibliography_heading(document, bibliography)?;
  }
  Ok(())
}

/// The heading line of the ruling (user 2026-10-10; "short heading-like styled line" as the coordinator read it): a
/// paragraph whose only content is one run styled apart from the paragraph's text (`heading_styled`) of at most four
/// words — ending in a full stop only as one word ("References.", not `{\bf This work was supported by NSF.}`) — with
/// no math, citation or reference inside (only nested text runs), beside nothing but emptied lists; the run, if so. By
/// structure alone, never by its words.
fn heading_line_run(document: &Document, paragraph: &Node) -> Option<Node> {
  if !with(model::get_node_qname(paragraph), |q| q == "ltx:para") {
    return None;
  }
  let mut lines = paragraph
    .get_child_elements()
    .into_iter()
    .filter(|c| !is_empty_block(c));
  let line = lines.next()?;
  if lines.next().is_some() || !with(model::get_node_qname(&line), |q| q == "ltx:p") {
    return None;
  }
  let mut run = None;
  for child in line.get_child_nodes() {
    match child.get_type() {
      Some(NodeType::ElementNode) => {
        if run.replace(child).is_some() {
          return None;
        }
      },
      Some(NodeType::TextNode) if !child.get_content().trim().is_empty() => return None,
      _ => {},
    }
  }
  let run = run?;
  let text = run.get_content();
  let words = text.split_whitespace().count();
  (with(model::get_node_qname(&run), |q| q == "ltx:text")
    && (1..=4).contains(&words)
    && (words == 1 || !text.trim_end().ends_with('.'))
    && heading_styled(document, &run, paragraph)
    && only_text_runs(&run))
  .then_some(run)
}

/// Whether `run` is set apart from its paragraph's text as a heading is: bold, small capitals, `\large` or larger, or
/// underlined — not italic (an `\emph`). Fonts are resolved at the document's finalization, after this close: the
/// nodes' own.
fn heading_styled(document: &Document, run: &Node, paragraph: &Node) -> bool {
  let font = document.get_node_font(run);
  let body = document.get_node_font(paragraph);
  let is = |value: Option<&Cow<'_, str>>, style: &str| value.is_some_and(|v| v.contains(style));
  let bold = is(font.get_series(), "bold") && !is(body.get_series(), "bold");
  let small_caps = is(font.get_shape(), "smallcaps") && !is(body.get_shape(), "smallcaps");
  // `\large` is 1.2 times the 10pt body (size10.clo), `\Large` 1.44
  let larger =
    matches!((font.get_size(), body.get_size()), (Some(run), Some(text)) if run >= text * 1.15);
  let underlined = run
    .get_attribute("class")
    .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_underline"));
  bold || small_caps || larger || underlined
}

/// Whether every element inside `node` is a text run (`ltx:text`): no math, citation, reference or other markup.
fn only_text_runs(node: &Node) -> bool {
  node
    .get_child_elements()
    .iter()
    .all(|c| with(model::get_node_qname(c), |q| q == "ltx:text") && only_text_runs(c))
}

/// Is `node` of the front matter a unit's model takes before its heading (`FrontMatter.class`,
/// LaTeXML-structure.rnc:672-674)?
fn is_front_matter(node: &Node) -> bool {
  with(model::get_node_qname(node), |q| {
    matches!(
      q,
      "ltx:subtitle"
        | "ltx:date"
        | "ltx:abstract"
        | "ltx:acknowledgements"
        | "ltx:keywords"
        | "ltx:classification"
        | "ltx:pubnote"
    )
  })
}

/// The `labels` of `node` and the elements inside it.
fn collect_labels(node: &Node, labels: &mut Vec<String>) {
  labels.extend(node.get_attribute("labels"));
  for child in node.get_child_elements() {
    collect_labels(&child, labels);
  }
}

/// Whether the bibliography being digested holds nothing yet: back from where the heading is to the bibliography's
/// `\thebibliography`, through the lists enclosing it (`with_box_list_levels`: a beamer frame's own), no entry
/// (`\lx@bibitem`, natbib's `\lx@NAT@lbibitem`: their key) and no text — at most the empty entries the recovery opened
/// for a blank line or the heading's own `\par` (`\par@in@bibliography`), which are pruned. Not found, it holds
/// something.
fn holds_nothing_yet() -> bool {
  with_box_list_levels(|levels| {
    for item in levels.iter().flat_map(|level| level.iter().rev()) {
      if let DigestedData::Whatsit(ws) = item.data()
        && ws.borrow().get_definition().get_cs().to_string() == "\\thebibliography"
      {
        return true;
      }
      if !carries_nothing(item) {
        return false;
      }
    }
    false
  })
}

/// Digested material that puts nothing in the document: white space, an empty box, a whatsit with no argument and no
/// body (the frontmatter fallback a heading digests before its `\lx@startsection@hook`, an entry opened with nothing in it)
/// or one that makes no box — the kernel's `alignmentSkippable` whatsits: `\label` (latex_constructs.pool.ltxml:3782-3792,
/// whose labels the pruned bibliography hands on, `prune_interrupted_bibliography`), a mark, a tabbing marker. A
/// `\label{refs}` before the heading keeps the one bibliography's `bib`/`bib.bibN` (OXIDIZED_DESIGN_DIVERGENCES #653).
fn carries_nothing(item: &Digested) -> bool {
  match item.data() {
    DigestedData::TBox(tbox) => {
      let tbox = tbox.borrow();
      tbox.get_property_bool("alignmentSkippable") || tbox.to_string().trim().is_empty()
    },
    DigestedData::List(list) => list
      .borrow()
      .unlist_ref()
      .iter()
      .all(|inner| carries_nothing(inner)),
    DigestedData::Whatsit(ws) => {
      let ws = ws.borrow();
      ws.get_property_bool("alignmentSkippable")
        || ws.is_empty().unwrap_or(false)
        || (ws
          .get_args()
          .iter()
          .all(|arg| arg.as_ref().is_none_or(|a| a.is_empty().unwrap_or(false)))
          && ws.get_body().ok().flatten().is_none())
    },
    DigestedData::Comment(_) => true,
    _ => false,
  }
}

/// The deferred-print list of the entry `key` (latexml_core `defer_print`): TeX's `\b@key`, the label `\@lbibitem`
/// writes to the .aux (latex.ltx:17746-17749 `\bibcite`) for a `\cite` to print.
fn cite_list(key: &str) -> String { s!("b@{key}") }

/// Keeps the label macros the first kernel `\cite` of each of `keys` ran, for an entry after it: TeX's `\cite` expands
/// `\b@key` in its own context (OXIDIZED_DESIGN_DIVERGENCES #88; SolarPhysics.cls:2048-2101 `\klu@cite`).
fn note_cite_label_macros(keys: &str, label_macros: &[LabelMacro]) {
  if label_macros.is_empty() {
    return;
  }
  for key in clean_bib_key(keys).split(',').filter(|key| !key.is_empty()) {
    let slot = s!("lx@cite@label@macros@{key}");
    if lookup_value(&slot).is_none() {
      let tokens: Vec<Token> = label_macros
        .iter()
        .flat_map(|m| m.tokens.iter().copied())
        .collect();
      assign_value(
        &slot,
        Stored::Tokens(Tokens::new(tokens)),
        Some(Scope::Global),
      );
    }
  }
}

/// The label macros `note_cite_label_macros` kept for `key`, when a citation has already printed it; run (locally) in the
/// group the entry's reference forms are digested in.
fn cited_label_macros(key: &str) -> Vec<Token> {
  if !deferred_list_is_printed(&cite_list(key)) {
    return Vec::new();
  }
  match lookup_value(&s!("lx@cite@label@macros@{key}")) {
    Some(Stored::Tokens(tokens)) => tokens.unlist(),
    _ => Vec::new(),
  }
}

/// One definition a refused `\cite` begins with (`label_macros_from_refused_cite`): its name, and its tokens as the
/// refused body has them (no `\global` added).
struct LabelMacro {
  name:   Token,
  tokens: Vec<Token>,
}

/// The definitions a refused `\cite` begins with, run at every kernel `\cite` as TeX's would, `\global` for names still
/// undefined (OXIDIZED_DESIGN_DIVERGENCES #88). Witnesses 0812.2799, 0812.4839, astro-ph0001290, astro-ph0008362,
/// cond-mat0011295, 1312.2098, 1703.08365, 1806.05694, 1312.4435, 0705.1246, 1511.09009; guards in
/// `perfect_kernel_batch{next397,regfixa,regfixf,jovcitebca}`. A definition whose body's first command has no meaning
/// is not run (jovcite.sty:1259-1260 `\BCA`, tex.web §370; 2202.08103, 1609.04757).
fn label_macros_from_refused_cite() -> Vec<LabelMacro> {
  let Some(body) = refused_body(&T_CS!("\\lx@dropped@cite")) else {
    return Vec::new();
  };
  // a robust wrapper `[\x@protect\cite]\protect\cite␣`: the lock refused its inner too, and kept that body
  let body = match body.as_slice() {
    [.., protect, inner] if protect.defined_as(&T_CS!("\\protect")) => {
      let dropped = inner.with_cs_name(|cs| s!("\\lx@dropped@{}", cs.trim_start_matches('\\')));
      match refused_body(&T_CS!(dropped)) {
        Some(inner_body) => inner_body,
        None => return Vec::new(),
      }
    },
    _ => body,
  };
  // `\@ifstar{<starred>}{<unstarred>}`: the unstarred branch
  let body = match body.as_slice() {
    [ifstar, rest @ ..] if ifstar.defined_as(&T_CS!("\\@ifstar")) => {
      match split_undelimited(rest).as_deref() {
        Some([_, unstarred]) => unstarred.to_vec(),
        _ => return Vec::new(),
      }
    },
    _ => body,
  };
  let body = expand_call(&body).unwrap_or(body);
  // every leading definition of the run (name, start, body open, end): TeX makes them all before `\@internalcite`
  // calls a label macro
  let mut definitions: Vec<(Token, usize, usize, usize)> = Vec::new();
  let mut i = 0;
  while let Some((name, open, end)) = definition_at(&body, i) {
    definitions.push((name, i, open, end));
    i = end;
    while body.get(i).is_some_and(|t| t.defined_as(&T_SPACE!())) {
      i += 1;
    }
  }
  // A definition runs unless its head (the first token TeX executes: past the body's braces and the space- or
  // `\relax`-meaning no-ops, `\protect`, that no running definition redefines) is a name with no meaning (TeX's
  // "Undefined control sequence", tex.web §370) that no running definition gives one. A
  // skipped definition defines nothing, so skip until none more is skipped (a skipped one never comes back: its head
  // stays undefined).
  let mut running = vec![true; definitions.len()];
  loop {
    let run_defines = |t: &Token| {
      definitions
        .iter()
        .zip(&running)
        .any(|((name, ..), runs)| *runs && name == t)
    };
    let next: Vec<bool> = definitions
      .iter()
      .map(|(_, _, open, end)| {
        let head = body[*open..*end].iter().find(|t| {
          t.group_step() == 0
            && !((t.defined_as(&T_SPACE!()) || t.defined_as(&T_CS!("\\relax"))) && !run_defines(t))
        });
        !head.is_some_and(|head| !has_meaning(head) && !run_defines(head))
      })
      .collect();
    if next == running {
      break;
    }
    running = next;
  }
  definitions
    .into_iter()
    .zip(running)
    .filter(|(_, runs)| *runs)
    .map(|((name, start, _, end), _)| LabelMacro {
      name,
      tokens: body[start..end].to_vec(),
    })
    .collect()
}

/// The body of the macro `cs`, when it is one with a token body and no parameters (a parameter has no argument here).
fn refused_body(cs: &Token) -> Option<Vec<Token>> {
  let definition = lookup_definition(cs).ok().flatten()?;
  let parameters = definition.get_parameters();
  match definition.get_expansion() {
    Some(ExpansionBody::Tokens(body))
      if definition.is_expandable() && parameters.is_none_or(|p| p.get_parameters().is_empty()) =>
    {
      Some(body.unlist_ref().to_vec())
    },
    _ => None,
  }
}

/// `items` read as undelimited arguments (tex.web §392-393: a single non-blank token, or a group's contents), when
/// they are nothing else.
fn split_undelimited(items: &[Token]) -> Option<Vec<Vec<Token>>> {
  let mut args = Vec::new();
  let mut i = 0;
  while i < items.len() {
    let token = items[i];
    if token.defined_as(&T_SPACE!()) {
      i += 1;
      continue;
    }
    match token.group_step() {
      1 => {
        let end = group_end(items, i)?;
        args.push(items[i + 1..end - 1].to_vec());
        i = end;
      },
      0 => {
        args.push(vec![token]);
        i += 1;
      },
      _ => return None,
    }
  }
  Some(args)
}

/// The index past the group that opens at `items[start]`, when it closes.
pub(super) fn group_end(items: &[Token], start: usize) -> Option<usize> {
  let mut depth = 0;
  for (i, token) in items.iter().enumerate().skip(start) {
    depth += token.group_step();
    if depth == 0 {
      return Some(i + 1);
    }
  }
  None
}

/// `body` when it is one call `\cs<arguments>` of a macro with undelimited parameters, the arguments all there: the
/// macro's body with them substituted (tex.web §389-390 `macro_call`).
fn expand_call(body: &[Token]) -> Option<Vec<Token>> {
  let (head, rest) = body.split_first()?;
  let definition = lookup_definition(head).ok().flatten()?;
  let Some(ExpansionBody::Tokens(expansion)) = definition.get_expansion() else {
    return None;
  };
  let plain = pin!("Plain");
  let parameters = definition
    .get_parameters()
    .map_or(&[][..], |p| p.get_parameters());
  let args = split_undelimited(rest)?;
  if !definition.is_expandable()
    || args.len() != parameters.len()
    || parameters.iter().any(|p| p.name != plain)
  {
    return None;
  }
  let args: Vec<Option<Cow<Tokens>>> = args
    .into_iter()
    .map(|arg| Some(Cow::Owned(Tokens::new(arg))))
    .collect();
  Some(expansion.substitute_parameters(&args).unlist())
}

/// The definition `\def\cs<parameter text>{<body>}` at `items[i]` (with `\edef`, `\gdef`, `\xdef`, after `\long` or
/// `\global`): its name, the index of its body's opening brace and the index past its body.
fn definition_at(items: &[Token], mut i: usize) -> Option<(Token, usize, usize)> {
  while items
    .get(i)
    .is_some_and(|t| t.defined_as(&T_CS!("\\long")) || t.defined_as(&T_CS!("\\global")))
  {
    i += 1;
  }
  let definer = items.get(i)?;
  let defines = definer.defined_as(&T_CS!("\\def"))
    || definer.defined_as(&T_CS!("\\edef"))
    || definer.defined_as(&T_CS!("\\gdef"))
    || definer.defined_as(&T_CS!("\\xdef"));
  if !defines {
    return None;
  }
  let name = *items.get(i + 1)?;
  let open = (i + 2..items.len()).find(|&at| items[at].group_step() == 1)?;
  Some((name, open, group_end(items, open)?))
}

/// A citation prints its keys' labels (latex.ltx:17761-17771 `\@citex` reads each `\b@key`): the forms of each entry's
/// tags a reference prints, deferred by `\lx@bibitem` until then, are typeset (`resolve_deferred_prints`), and an entry
/// that comes later typesets them at once. Every citation reaches this through `\@@bibref` (the kernel's `\cite`,
/// natbib's, biblatex's, the `.bbl` styles'); `\nocite` prints nothing and does not (`\lx@mark@nocite`).
/// OXIDIZED_DESIGN_DIVERGENCES #750.
fn cite_prints_keys(bibrefs: &str) -> Result<()> {
  for key in bibrefs.split(',').filter(|key| !key.is_empty()) {
    resolve_deferred_prints(Some(&cite_list(key)))?;
  }
  Ok(())
}

/// The tokens of a trailing `\label[type]{key}` a site moves into a caption (`\@caption@postlabel`, sect09.rs;
/// caption's `\@captionof@postlabel`; algorithm2e's procedure caption), which read the optional type themselves:
/// `<label>{<key>}`, after `\lx@label@type{<type>}` when a type was given (cleveref.sty `\label[type]`,
/// KNOWN_PERL_ERRORS #998). An absent or blank type adds no token to the caption's text, which other code re-reads
/// and scans. With no type it is the literal `\label{<key>}` a package writes (listings.sty:1641, thm-kv.sty:486), for
/// the current `\label` to read as TeX does, cleveref's `\label[type]` included (KNOWN_PERL_ERRORS #285).
pub fn typed_label(label: Token, ty: Option<Tokens>, key: Tokens) -> Vec<Token> {
  let mut tokens = label_type(ty);
  tokens.extend([label, T_BEGIN!()]);
  tokens.extend(key.unlist());
  tokens.push(T_END!());
  tokens
}

/// `\lx@label@type{<type>}` for a `\label[type]` a site reads itself (`typed_label`; longtable's label, which names
/// the table it ends), or nothing for an absent or blank type.
pub fn label_type(ty: Option<Tokens>) -> Vec<Token> {
  let mut tokens = Vec::new();
  if let Some(ty) = ty.filter(|ty| {
    ty.unlist_ref()
      .iter()
      .any(|t| t.get_catcode() != Catcode::SPACE)
  }) {
    tokens.extend([T_CS!("\\lx@label@type"), T_BEGIN!()]);
    tokens.extend(ty.unlist());
    tokens.push(T_END!());
  }
  tokens
}

/// Records a label of another document that xr's `\externaldocument` imported from that document's `.aux`
/// (xr_sty.rs): the TeX its `\newlabel` gives as the reference text, the hyperref anchor it names (whose type `\autoref`
/// prints) and, where the document's URL was given, the link to that anchor. Global, as xr's `\protected@xdef\r@<label>`
/// is (xr.sty `\XR@test`).
pub fn record_external_label(label: &str, text: &str, anchor: Option<&str>, href: Option<&str>) {
  for (field, value) in [("label", Some(text)), ("anchor", anchor), ("href", href)] {
    if let Some(value) = value {
      assign_value(
        &s!("xr@{field}@{label}"),
        Stored::String(pin(value)),
        Some(Scope::Global),
      );
    }
  }
}

/// Records the cleveref type and number of another document's label, its `\newlabel{<label>@cref}{{[<type>][<n>]
/// [<parents>]<number>}…}` (cleveref.sty `\cref@label`), which `\cref` prints (cleveref_sty.rs `external_cref_text`).
pub fn record_external_cref(label: &str, ty: &str, number: &str) {
  for (field, value) in [("creftype", ty), ("crefnum", number)] {
    assign_value(
      &s!("xr@{field}@{label}"),
      Stored::String(pin(value)),
      Some(Scope::Global),
    );
  }
}

/// One `\newlabel{<name>}{<value>}`, the record of a label an `.aux` file holds (latex.ltx `\newlabel` → `\@newl@bel`,
/// `\global\@namedef{r@<name>}{<value>}`): the value's first group is the text `\ref` prints, hyperref's fourth the
/// anchor; a `<label>@cref` record is cleveref's type and number (cleveref.sty `\cref@label`). `url` is the document
/// the anchors are in, where one is given (xr's `\externaldocument[…]{…}[url]`). Records are kept as xr's are
/// (`record_external_label`): references to a label this document holds after all print its own.
pub fn record_newlabel(name: &str, value: &str, url: Option<&str>) {
  let fields: Vec<&str> = brace_groups(value).collect();
  let Some(text) = fields.first().map(|text| text.trim()) else {
    return;
  };
  if let Some(key) = name.strip_suffix("@cref") {
    if let Some((ty, number)) = cref_record(text) {
      record_external_cref(&clean_label(key, None), ty, number);
    }
    return;
  }
  let anchor = fields
    .get(3)
    .map(|anchor| anchor.trim())
    .filter(|anchor| !anchor.is_empty());
  let href = url.filter(|url| !url.is_empty()).map(|url| match anchor {
    Some(anchor) => s!("{url}#{anchor}"),
    None => url.to_string(),
  });
  record_external_label(&clean_label(name, None), text, anchor, href.as_deref());
}

/// The `\newlabel{<name>}{<value>}` records of text written to an `.aux` file, which LaTeX reads back at the next
/// run's `\begin{document}`, before any reference (latex.ltx `\document`, `\@input{\jobname.aux}`). A single run reads
/// each as it is written, for the references after it: a document's own label macros write them — 2503.03625's
/// `\customlabel{eq:TC-1}{TC-1}` (`\protected@write\@auxout{}{\string\newlabel{#1}{{#2}…}}`), 1004.2872's
/// `\phantomequation` (`\immediate\write\@auxout`), theoremref's `\thlabel` — and Perl, which reads no `.aux`, leaves
/// their references missing. `target` is the file written to.
pub fn read_back_aux_text(target: &str, text: &str) -> Result<()> {
  let mut rest = text;
  while let Some(at) = rest.find("\\newlabel") {
    rest = &rest[at + "\\newlabel".len()..];
    let mut groups = brace_groups(rest);
    if let (Some(name), Some(value)) = (groups.next(), groups.next()) {
      let name = name.trim();
      record_newlabel(name, value, None);
      // read as the `.aux` is, `@` a letter
      let value = mouth::tokenize_internal(TeXString::assembled(value.to_string()));
      DefMacro!(T_CS!(s!("\\r@{name}")), None, value, scope => Some(Scope::Global));
    }
  }
  // BibTeX's style, where a class has latex.ltx's `\bibliographystyle` of its own (nimeart.cls:664-670, imsart.sty:3021;
  // 2605.02059, 2605.14016, 2512.18347), in the main `.aux`: multibib and bibunits write theirs to other files.
  let mut read = Vec::new();
  for style in bibtex_commands(text, "\\bibstyle") {
    read.extend([T_CS!("\\lx@aux@bibstyle"), T_BEGIN!()]);
    read.extend(ExplodeText!(style));
    read.push(T_END!());
  }
  if !read.is_empty() && target == s!("{}.aux", Expand!(T_CS!("\\jobname"))) {
    unread(Tokens::new(read));
  }
  Ok(())
}

/// The argument of each `command{…}` in `.aux` text as BibTeX finds its commands, by their letters: at the start of a line,
/// the brace next (a `\relax\bibstyle{…}` or `\bibstyle {…}` names no style).
fn bibtex_commands<'a>(text: &'a str, command: &'a str) -> impl Iterator<Item = &'a str> {
  text
    .lines()
    .filter_map(move |line| line.strip_prefix(command))
    .filter(|rest| rest.starts_with('{'))
    .filter_map(|rest| brace_groups(rest).next())
}

/// The files of the `\bibdata{<files>}` that a document's own code wrote to its `.aux` file.
fn written_bibdata(jobname: &str) -> Option<String> {
  let aux = vfs_read(&s!("{jobname}.aux"))?;
  let (_, rest) = aux.rsplit_once("\\bibdata")?;
  brace_groups(rest).next().map(ToString::to_string)
}

/// The balanced `{…}` groups at the start of `text`, their contents without the outer braces; a `\{` or `\}` does not
/// count.
pub fn brace_groups(text: &str) -> impl Iterator<Item = &str> {
  let mut rest = text;
  std::iter::from_fn(move || {
    let start = rest.find(|c: char| !c.is_whitespace())?;
    if !rest[start..].starts_with('{') {
      return None;
    }
    let (mut depth, mut escaped) = (0usize, false);
    for (offset, c) in rest[start..].char_indices() {
      match c {
        _ if escaped => escaped = false,
        '\\' => escaped = true,
        '{' => depth += 1,
        '}' => {
          depth -= 1;
          if depth == 0 {
            let group = &rest[start + 1..start + offset];
            rest = &rest[start + offset + 1..];
            return Some(group);
          }
        },
        _ => {},
      }
    }
    None
  })
}

/// The type and the number of a cleveref record, `[<type>][<n>][<parents>]<number>` (cleveref.sty `\cref@label`).
fn cref_record(text: &str) -> Option<(&str, &str)> {
  let mut rest = text.trim_start();
  let mut groups = Vec::new();
  for _ in 0..3 {
    let inner = rest.strip_prefix('[')?;
    let close = inner.find(']')?;
    groups.push(&inner[..close]);
    rest = &inner[close + 1..];
  }
  Some((groups[0].trim(), rest.trim()))
}

/// A field xr recorded for a label of another document (`record_external_label`, `record_external_cref`): `label`, the
/// reference text; `anchor`; `href`; `creftype`; `crefnum`.
pub fn external_label_field(label: &str, field: &str) -> Option<String> {
  match lookup_value(&s!("xr@{field}@{label}")) {
    Some(Stored::String(value)) => Some(to_string(value)),
    _ => None,
  }
}

/// The TeX of a field xr recorded (`external_label_field`), read as the `.aux` it comes from is, `@` a letter: IEEEtran's
/// `\newlabel{sec:a}{{\mbox {II-A}}…}` prints "II-A", as pdflatex typesets the `\r@<label>` xr defined.
pub fn external_label_tex(label: &str, field: &str) -> Option<Tokens> {
  external_label_field(label, field)
    .map(|text| mouth::tokenize_internal(TeXString::assembled(text)))
}

/// Adds to a reference's properties the text a label of another document prints (`record_external_label`), as pdflatex
/// prints the `\r@<label>` xr defined: `reftext`, `refclass` (`ltx_ref_external`, after `ltx_nolink` for a starred
/// reference) and `refhref`. Post drops the text and the class where this document holds the label after all, as
/// LaTeX's own `.aux`, read at `\begin{document}`, redefines the `\r@<label>` xr made in the preamble.
pub fn external_ref_properties(
  label: &str,
  star: bool,
  props: &mut SymHashMap<Stored>,
) -> Result<()> {
  if let Some(text) = external_label_tex(label, "label") {
    external_ref_properties_with(label, star, digest(text)?, props);
  }
  Ok(())
}

/// `external_ref_properties` with the text the reference prints given: `\cref`'s and `\autoref`'s, which name the type.
pub fn external_ref_properties_with(
  label: &str,
  star: bool,
  text: Digested,
  props: &mut SymHashMap<Stored>,
) {
  props.insert("reftext", Stored::Digested(text));
  let class = if star {
    "ltx_nolink ltx_ref_external"
  } else {
    "ltx_ref_external"
  };
  props.insert("refclass", Stored::String(pin(class)));
  if let Some(href) = external_label_field(label, "href") {
    props.insert("refhref", Stored::String(pin(&href)));
  }
}

/// The properties of a label's constructor that gives the labelled object a reference package's tags
/// ([`label_tags_into_object`]): the tags, and the counter step the label follows, as `\lx@label` keeps it.
pub fn label_tags_properties(tags: Vec<Digested>) -> SymHashMap<Stored> {
  let mut props = stored_map!("label_tags" => Stored::VecDigested(tags),
    "alignmentSkippable" => true, "alignmentPreserve" => true);
  for (key, value) in label_step_properties() {
    props.insert(key, value);
  }
  props
}

/// The serial of the counter step in scope at a label, on its whatsit.
const LABEL_STEP: &str = "label_step";

/// The counter step a label made now follows, on the label's whatsit, for the object it names ([`float_to_labelled`]).
fn label_step_properties() -> Vec<(&'static str, Stored)> {
  let mut props = Vec::new();
  if label_follows_an_undone_step() {
    props.push(("after_undone_step", Stored::Bool(true)));
  }
  if let Some(step) = refstep_in_scope() {
    props.push((LABEL_STEP, Stored::Int(step)));
  }
  // (the object `\lx@label` names after a raw step, `current_raw_refstep`; 2506.01072, 2505.20088)
  if let Some(step) = current_raw_refstep() {
    if current_captype().is_some_and(|captype| captype.trim() == step.counter) {
      props.push(("raw_refstep_of_float", Stored::Bool(true)));
    }
    props.push(("raw_refstep_alone", Stored::Bool(step.alone)));
    props.push(("raw_refstep_tags", Stored::Digested(step.tags)));
    props.push(("raw_refstep_serial", Stored::Int(step.serial)));
  }
  props
}

/// Goes to the object a label with these properties names: the float its caption's step numbered (2411.17966), else the
/// one `Document::float_to_label_scoped` climbs to; the author's own step no element took gets an anchor first
/// (`Document::anchor_step`). Returns the node it left.
fn float_to_labelled(document: &mut Document, props: &SymHashMap<Stored>) -> Result<Option<Node>> {
  if let Some(Stored::Int(step)) = props.get(LABEL_STEP)
    && let Some(object) = document.step_object(*step, StepKind::Caption)
  {
    let savenode = document.get_node().clone();
    document.set_node(&object);
    return Ok(Some(savenode));
  }
  let is_set = |key: &str| matches!(props.get(key), Some(Stored::Bool(true)));
  let (step, of_the_float) = (raw_refstep_of(props), is_set("raw_refstep_of_float"));
  if let Some(step) = step.as_ref().filter(|step| step.alone) {
    document.anchor_step(step.serial, of_the_float)?;
  }
  Ok(document.float_to_label_scoped(step.as_ref(), is_set("after_undone_step"), of_the_float))
}

/// The object a label names (found as `\lx@label` finds it, `float_to_labelled`) takes a reference
/// package's tags (`label_tags`, one per role of `roles`), added to its `ltx:tags`; a tag of a role it has is replaced
/// where `replace` (cleveref's `\label[<type>]`), kept otherwise (zref-clever: the object's first label names it).
/// OXIDIZED_DESIGN_DIVERGENCES #1309.
pub fn label_tags_into_object(
  document: &mut Document,
  props: &SymHashMap<Stored>,
  roles: &[&str],
  replace: bool,
) -> Result<()> {
  let Some(Stored::VecDigested(tags)) = props.get("label_tags") else {
    return Ok(());
  };
  let raw_step = raw_refstep_of(props);
  let Some(savenode) = float_to_labelled(document, props)? else {
    return Ok(());
  };
  // (numbered first, as `\lx@label` numbers it: cleveref's `\label` gives the type before the label;
  // 2506.01072 `\newtcbtheorem`, 2505.20088 `[auto counter]`)
  if let Some(step) = raw_step {
    document.take_raw_refstep_number(&step)?;
  }
  let target = document.get_node().clone();
  for (role, tag) in roles.iter().zip(tags.iter()) {
    let xpath = s!("ltx:tags/ltx:tag[@role='{role}']");
    let olds = document.findnodes(&xpath, Some(&target));
    // A form the object's own type has no name for (its empty tag removed: a tcolorbox counter, numbered by the
    // box's raw step, `\newtcbtheorem[crefname={theorem}{theorems}]` with `label type=<box>`, tcolorbox.sty:2270,
    // :955-968; 2506.01072) is the label's type's.
    if olds.is_empty() {
      if let Some(tags_node) = document
        .findnodes("ltx:tags", Some(&target))
        .into_iter()
        .next()
      {
        let before = tags_node.get_child_nodes();
        document.set_node(&tags_node);
        document.absorb(tag, None)?;
        for new in tags_node.get_child_nodes() {
          if !before.contains(&new) {
            remove_if_empty_held(document, new);
          }
        }
      }
      continue;
    }
    if !replace {
      continue;
    }
    for mut old in olds {
      let Some(tags_node) = old.get_parent() else {
        continue;
      };
      // The new tag in the old one's place; a form the type has no name for (an empty tag, removed) leaves none.
      let before = tags_node.get_child_nodes();
      document.set_node(&tags_node);
      document.absorb(tag, None)?;
      for mut new in tags_node.get_child_nodes() {
        if !before.contains(&new) {
          new.unlink_node();
          old.add_prev_sibling(&mut new).ok();
          remove_if_empty_held(document, new);
        }
      }
      document.remove_node(old);
    }
  }
  // The object's own number in the tags' number forms: its refnum's content where the forms were built with the mark
  // (`\lx@cref@numbermark`, cleveref_sty.rs `cref_number`), as a `\tag{$\mathrm{P}$}`'s "P" (2609.28438's
  // `\label[prob]` under `\crefformat{prob}{prob.~(#2#1#3)}`: "prob. (P)"), which no counter holds.
  let number = document
    .findnodes("ltx:tags/ltx:tag[@role='refnum']", Some(&target))
    .into_iter()
    .next()
    .map(|refnum| refnum.get_child_nodes())
    .unwrap_or_default();
  for mut mark in document.findnodes(
    "ltx:tags/ltx:tag//ltx:text[@class='ltx_cref_number_mark']",
    Some(&target),
  ) {
    document.append_clone(&mut mark, number.clone())?;
    document.unwrap_nodes(mark)?;
  }
  document.set_node(&savenode);
  Ok(())
}

/// Removes `tag`, a label's tag [`label_tags_into_object`] put in place, when it typeset nothing — unless it holds
/// diagnostics (an empty held tag, base_utilities `note_empty_held_tag`), which a label's tags, put in place where the
/// label is read, may hold after their target closed (a `\label[<type>]` in a caption: the float already closed; guard
/// `perfect_kernel_batch77s::label_type_in_caption_text`): the document's end ties those to the target's labels and
/// removes them (`settle_held_tags`).
fn remove_if_empty_held(document: &mut Document, tag: Node) {
  if tag.get_name() == "tag" && tag.get_first_child().is_none() && !tag.has_attribute("_deferred") {
    document.remove_node(tag);
  }
}

#[cfg(test)]
mod held_tag_role_order {
  use super::{held_tag_roles, pin};

  /// The held roles come out sorted whatever order the mapping lists its keys in (det354 B3): hyperref's `autoref`
  /// and cleveref's `creflabel` and its per-type roles.
  #[test]
  fn held_tag_roles_are_sorted() {
    for listed in [["creflabel", "autoref", "cref@equation"], [
      "cref@equation",
      "creflabel",
      "autoref",
    ]] {
      let keys = listed.into_iter().map(pin).collect();
      assert_eq!(held_tag_roles(keys), [
        "autoref",
        "cref@equation",
        "creflabel"
      ]);
    }
  }
}
