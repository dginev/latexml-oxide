//! `latex_constructs` section 9: C.9 Figures and Other Floating Bodies
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use latexml_core::common::cleaners::class_token;

use super::*;
use crate::latex_constructs_rust_only::{TOC_COPY_CAPTION_LABEL, TOC_COPY_OF_CAPTION};

mod caption_labels;
mod marginpar;

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.9 Figures and Other Floating Bodies
  // ======================================================================

  //======================================================================
  // C.9.1 Figures and Tables
  //======================================================================

  // Note that, the number is associated with the caption.
  // (to allow multiple figures per figure environment?).
  // Whatever reason, that causes complications: We can only increment
  // counters with the caption, but then have to arrange for the counters,
  // refnums, ids, get passed on to the figure, table when needed.
  // AND, as soon as possible, since other items may base their id's on the id of the table!

  DefMacro!("\\figurename", "Figure");
  DefMacro!("\\figuresname", "Figures"); // Never used?
  DefMacro!("\\tablename", "Table");
  DefMacro!("\\tablesname", "Tables");

  // Let the fonts for float be the default for all floats, figures, tables, etc.
  DefMacro!("\\fnum@font@float", "\\@empty");
  DefMacro!("\\format@title@font@float", "\\@empty");

  DefMacro!("\\fnum@font@figure", "\\fnum@font@float");
  DefMacro!("\\fnum@font@table", "\\fnum@font@float");
  DefMacro!("\\format@title@font@figure", "\\format@title@font@float");
  DefMacro!("\\format@title@font@table", "\\format@title@font@float");

  // Could perhaps parameterize further with a separator?
  DefMacro!(
    "\\format@title@figure{}",
    "\\lx@tag[][: ]{\\lx@fnum@@{figure}}#1"
  );
  DefMacro!(
    "\\format@title@table{}",
    "\\lx@tag[][: ]{\\lx@fnum@@{table}}#1"
  );

  DefMacro!("\\ext@figure", "lof");
  DefMacro!("\\ext@table", "lot");

  DefConditional!("\\iflx@donecaption");
  // latex.ltx:17391-17400 hands `\@caption` its `[short]` through `\@dblarg`, always: a package's
  // `\let\@caption\TPT@caption` (3parttable, `#1[#2]#3`) scanned for the `[` to the end of the file
  // ("Missing argument Until:[", cond-mat0307356; Perl's `\@caption{\@captype}`, pool:3166, alike).
  DefMacro!(
    "\\caption",
    r"\lx@donecaptiontrue\@ifundefined{@captype}{\@@generic@caption}{\lx@caption@step\expandafter\@dblarg\expandafter{\expandafter\@caption\expandafter{\@captype}}}"
  );
  // The kernel `\caption` under a name of its own, for a binding that interprets a class raw and puts it back
  // (pasj00_cls.rs: PASJ's own `\caption` bypasses `\@caption`, the one path that builds `<caption>`; 1310.7069).
  Let!("\\lx@caption", "\\caption");
  // First, check for trailing \label, move it into the caption as a standard position
  // NOTE: If one day we want to unlock \@caption, make sure to test against arXiv:cond-mat/0001395
  // for a passing build.
  DefMacro!(
    "\\@caption{}[]{}",
    r"\lx@ifnext@label{\@caption@postlabel{#1}{#2}{#3}}{\@caption@{#1}{#2}{#3}}",
    locked=>true
  );
  // `\@ifnextchar\label`, for the captions that take a trailing `\label` in; under `\let\label\relax` a `\relax` that
  // follows is no label, and what follows it stays.
  DefMacro!(
    "\\lx@ifnext@label",
    r"\ifx\label\relax\expandafter\@secondoftwo\else\expandafter\lx@ifnext@this@label\fi"
  );
  DefMacro!("\\lx@ifnext@this@label", r"\@ifnextchar\label");
  // Check for trailing \label, move it into the caption
  // cleveref's `\label[type]{key}` (cleveref.sty `\label` takes an optional type) gives its `[type]` here too: read as
  // the key, `[` became the label and the key was typeset (2404.11739; OXIDIZED_DESIGN #552). The type goes on as
  // `\lx@label@type` (sect11.rs `typed_label`), which cleveref's binding makes the labelled object's reference type
  // (77s). Guards `perfect_kernel_batch65m::cleveref_label_type_after_caption`,
  // `perfect_kernel_batch77s::cleveref_label_type_names_the_reference`.
  // The label goes in front of the caption's material: a `\label` after `\caption` names what the caption's
  // `\refstepcounter` stepped (latex.ltx:17391-17393), the float, and an unnumbered display in the caption steps
  // nothing; the caption's paragraph (`PBoxContents`) ends with that display's `ltx:equation` open, which a `\label`
  // at the end took (2310.11556, 1404.2359; Perl puts it at the end, latex_constructs.pool.ltxml:3175;
  // OXIDIZED_DESIGN_DIVERGENCES #769). It is `\lx@caption@postlabel`, not `\label`, so the scan below for the
  // caption's own labels does not take the caption's text as its argument, where a stray `\fi` in it would close
  // that scan's `\ifx` (KNOWN_PERL_ERRORS #641); the toc copy drops it.
  DefMacro!(r"\@caption@postlabel{}{}{} Token [] Semiverbatim", sub[(captype, short, caption, _label, ty, key)] {
    let mut tokens = vec![T_CS!("\\lx@note@caption@label"), T_BEGIN!()];
    tokens.extend(key.clone().unlist());
    tokens.extend([T_END!(), T_CS!("\\@caption@")]);
    for arg in [captype, short] {
      tokens.push(T_BEGIN!());
      tokens.extend(arg.unlist());
      tokens.push(T_END!());
    }
    tokens.push(T_BEGIN!());
    tokens.extend(typed_label(T_CS!("\\lx@caption@postlabel"), ty, key));
    tokens.extend(caption.unlist());
    tokens.push(T_END!());
    Tokens::new(tokens)
  });
  DefMacro!("\\lx@caption@postlabel", "\\lx@label");
  DefMacro!(
    r"\@caption@{}{}{}",
    r"\@hack@caption@{#1}{#2}{}#3\label\endcaption"
  );
  // The test closes before either branch runs, as latex.ltx's `\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi`
  // idiom does: Perl's form (latex_constructs.pool.ltxml:3178-3180) digests the caption inside `\ifx.#5. … \else …
  // \fi`, so a stray `\fi` in the caption (listings' `basicstyle=\lst@ifdisplaystyle\small\fi` with `@` not a letter,
  // in an `\lstinline`: 2012.08626, 2210.17505) or an `\if` without its `\fi` (0807.3034's `\def\arcs{\ifmmode …
  // \else …}`; 1904.11818, 1602.01884) took the wrapper's own `\else`/`\fi`, and the `\label` scan read to the end of
  // the file (Fatal `Mouth:EoF`; Perl the same, KNOWN_PERL_ERRORS #641). OXIDIZED_DESIGN #570; guards
  // `perfect_kernel_batch66d::caption_hoist_*`.
  // The branch is a control sequence, not a braced argument: a caption that is a one-token box argument
  // (`\parbox[b]{9cm}` then `\caption{…}`, mn2e astro-ph0107461) brings the box's `}` along as the `\@xdblarg`
  // argument (Perl's readArg returns a lone `}` too, Gullet.pm:732-744), and that `}` closed a braced branch early,
  // so the other branch ran and its `\label` scan read to the end of the file (16 run-345 papers; Perl: one "Attempt
  // to close" Error). Guard `perfect_kernel_batch66h::caption_one_token_box_argument`.
  // A `\label` that is another macro's argument stays in the text (`caption_labels.rs`).
  DefMacro!(r"\@hack@caption@{}{}{} Until:\label Until:\endcaption",
    sub[(captype, short, before, text, rest)] {
      caption_labels::scan_step(captype, short, before, text, rest)
    });
  DefMacro!(r"\lx@caption@nolabel{}{} Until:\endcaption", r"\@caption@@@{#1}{#2}{#3}");
  // A `\label` in the caption's text reads cleveref's optional type as `\@caption@postlabel` does (typed_label):
  // read as the key, `\caption{Foo\label[appendixtable]{tin}}` labelled the float `[` and printed
  // "Fooappendixtable]tin" (pdflatex: "appendix table 1"; the 2404.11739 mechanism, KNOWN_PERL_ERRORS #998;
  // 1412.3542, 1901.00405, 2008.03354, 2201.04036). Without cleveref the type is read too (OXIDIZED_DESIGN #552).
  // Guard `perfect_kernel_batch77s::label_type_in_caption_text`.
  DefMacro!(
    r"\@@@hack@caption@{}{}{} [] Semiverbatim Until:\label Until:\endcaption",
    sub[(captype, short, text, ty, key, after, rest)] {
      let mut tokens = vec![T_CS!("\\lx@note@caption@label"), T_BEGIN!()];
      tokens.extend(key.clone().unlist());
      tokens.extend([T_END!(), T_CS!("\\@hack@caption@")]);
      for arg in [captype, short] {
        tokens.push(T_BEGIN!());
        tokens.extend(arg.unlist());
        tokens.push(T_END!());
      }
      tokens.push(T_BEGIN!());
      tokens.extend(text.unlist());
      tokens.extend(typed_label(T_CS!("\\label"), ty, key));
      tokens.extend(after.unlist());
      tokens.extend([T_END!(), T_CS!("\\label")]);
      tokens.extend(rest.unlist());
      tokens.push(T_CS!("\\endcaption"));
      Tokens::new(tokens)
    }
  );

  DefPrimitive!("\\lx@note@caption@label{}", sub[(label)] {
    let label = label.to_string();
    maybe_note_label(&label); });

  // OXIDIZED_DESIGN #182 (PLANS P16 ii): a `\caption` whose `\@captype` is set
  // but which sits in a box that is NOT a float — tufte-common.def:1110-1133
  // `marginfigure` (`\marginpar{\usebox{…}}` around a minipage), raw tocbasic
  // `\captionaboveof{table}` at top level — has no ancestor that can hold an
  // `ltx:caption`, so the float+tag form errored once per caption
  // (`<ltx:caption> isn't allowed in <ltx:block>` + the `ltx:toccaption`
  // sibling: pgfornament ornaments 40+40, memman 46+46, xltabular). Degrade to
  // the inline `\@@generic@caption` shape (an `ltx:text class="ltx_caption"`,
  // no counter tag, no toc entry) — what Perl's own no-`\@captype` path emits.
  // Guard: `perfect_kernel_batch54::caption_outside_a_float_becomes_its_float`.
  // The caption's material goes through `\lx@setfloatcapt`, caption.sty's `\caption@setfloatcapt`
  // (:622, default `\@firstofone`): a package that lays its floats out itself captures it there —
  // floatrow sets `\@floatcapt` from it (`floatrow_sty.rs`, floatrow.sty:85-102), as LaTeX's
  // `\@makecaption` would. The counter steps outside it, as `\refstepcounter\@captype` precedes
  // `\@makecaption` (latex.ltx:17391-17399). Perl emits directly (latex_constructs.pool.ltxml:3187).
  // Guard `perfect_kernel_batch58::floatrow_floatfoot_keeps_its_text`.
  DefMacro!("\\lx@kernel@setfloatcapt{}", "#1");
  Let!("\\lx@setfloatcapt", "\\lx@kernel@setfloatcapt");
  // The list entry is the `[short]`, or the caption when it is empty (`\caption[]{…}`) or the caption itself
  // (`\lx@toc@copy@text`, which marks that copy a re-read), told by its tokens, and chosen without expanding either:
  // Perl's `\ifx.#2.#3\else#2\fi` (pool:3189) saw a `[short]` only a document gave, and `\@dblarg` now always gives
  // one, the caption itself, whose opening conditional `\ifx` took as its second token, leaving the caption's `\fi` to
  // close the `\ifx` ("Extra \else", then the file ended scanning for `\endcaption`: `\caption{\ifdefined\x\color{blue}\fi
  // …}`, 2609.27590, 2609.28438; KNOWN_PERL_ERRORS #468).
  // A float's caption is its type's title (`\lx@format@title@@`), unless a package formats captions itself: caption's
  // label formats, separators and fonts (caption_sty.rs, caption3.sty:1661-1715), as latex.ltx's `\@makecaption` is
  // what caption.sty replaces (caption.sty:206). longtable's caption takes it too (caption.sty:1167).
  // The text's last macro reads `\color@endgroup` (article.cls:482 `\sbox`, latex.ltx:16143), not a `}` (tex.web §395):
  // `\lx@empty` stands in; the list entry, which LaTeX only writes, takes it where the write leaves its last command
  // (`\lx@toc@copy@text`).
  DefMacro!("\\lx@format@caption@@{}{}", r"\lx@format@title@@{#1}{#2\lx@empty}");
  // A starred caption (`\caption*`, caption.sty:210-227; longtable's, longtable.sty:471-474) is its text alone, which
  // the kernel leaves as written; caption formats it with the caption's fonts and text format, the label suppressed
  // (caption_sty.rs `caption_star_format_tokens`).
  DefMacro!("\\lx@format@scaption@@{}{}", "#2");
  // `\normalsize` in a group, as latex.ltx:17405-17410 (caption.sty:226, float.sty:124): a `\scriptsize` before the
  // table sizes the table, not its caption (2503.21200, 2206.03178; Perl's caption takes it, KNOWN_PERL_ERRORS #1532).
  // `\lx@caption@options`: what a caption package's options set for this caption, in its group (caption.sty's
  // `\caption@setoptions`).
  DefMacro!("\\lx@caption@options", "");
  DefMacro!(
    "\\@caption@@@{}{}{}",
    r"\lx@caption@number\lx@setfloatcapt{\begingroup\normalsize\lx@caption@options\@@toccaption{\lx@format@toctitle@@{#1}{\lx@toc@copy@text{#2}{#3}}}\lx@@caption{\lx@format@caption@@{#1}{#3}}\endgroup}"
  );

  // The counter steps in `\caption` (latex.ltx:17391-17393), never in `\@caption`, where Perl steps it
  // (latex_constructs.pool.ltxml:3187): a `\caption` that steps itself counted twice (topcapt.sty; 2203.10653,
  // astro-ph0003435, 2002.12146). `\lx@caption@step` leaves the step's tags for the `\@caption` after it.
  DefPrimitive!("\\lx@caption@step", {
    let captype = do_expand(T_CS!("\\@captype"))?.to_string();
    let props = step_float_counter(&captype)?;
    assign_value(STEPPED_CAPTION, Stored::HashStored(props), Some(Scope::Local));
  });
  DefPrimitive!("\\lx@caption@number", {
    // (expanded, not digested: in vertical mode the digester reads on past the type, to a `\par`; math0010095)
    let captype = do_expand(T_CS!("\\@captype"))?.to_string();
    // (a `\label` in the caption's text, read after the step, may name the number: LABEL_MAPPING_HOOK, Package.pm:790-812)
    let props = match lookup_value(STEPPED_CAPTION) {
      Some(Stored::HashStored(props)) if !has_value("PEEKED_LABEL") => props,
      _ => label_stepped_counter(&captype, &counter_for_type(&captype), false)?,
    };
    assign_value(STEPPED_CAPTION, Stored::None, Some(Scope::Local));
    keep_number_of_caption(&captype, &props)?;
  });
  // Both, for the numbers the bindings give a float without a `\@caption`.
  DefPrimitive!("\\@@add@caption@counters", {
    let captype = do_expand(T_CS!("\\@captype"))?.to_string();
    let props = step_float_counter(&captype)?;
    keep_caption_number(&captype, &props)?;
  });

  DefConstructor!("\\@@generic@caption[]{}", "<ltx:text class='ltx_caption'>#2</ltx:text>",
  before_digest => {
    Error!("unexpected", "\\caption", "Use of \\caption outside any known float"); });

  // A forced `\linebreak` (`\linebreak[4]`, its default: latex.ltx `\@no@lnbk`'s `\penalty-\@M`) between a float's
  // panels ends their row (`note_panel_separator`, the panel grid rule; OXIDIZED_DESIGN_DIVERGENCES #885): the float's
  // begin lets `\linebreak` to `\lx@panel@linebreak` while it has the kernel's meaning.
  // `\linebreak` directly in the float's own group (as `\hspace`'s glue, latex_constructs sect12.rs): elsewhere — a
  // caption, a cell, a box — it stays the no-op it is (sect12.rs `\linebreak[]`), so nothing joins their material.
  DefPrimitive!("\\lx@panel@linebreak[]", sub[(priority)] {
    let forced = priority.as_ref().is_none_or(|n| {
      let n = n.to_string();
      n.trim().is_empty() || n.trim() == "4"
    });
    if forced
      && !lookup_bool("IN_MATH")
      && matches!(lookup_value("lx@float@frame"), Some(Stored::Number(n)) if n.0 as u64 == current_frame_id())
    {
      unread_vec(vec![T_CS!("\\lx@panel@linebreak@mark")]);
    }
  });
  DefConstructor!("\\lx@panel@linebreak@mark", sub[document, _args, _props] {
    note_panel_separator(document, "break", None)?;
  },
  sizer => { Ok((Dimension::default(), Dimension::default(), Dimension::default())) },
  reversion => Tokens!(T_CS!("\\linebreak")));

  // Note that even without \caption, we'd probably like to have xml:id.
  // Perl: BuildPanelsAndID + collapseFloat (afterClose hooks)
  Tag!("ltx:figure", after_close => sub[document, node, whatsit] { close_float(document, node, whatsit, "fig")?; });
  Tag!("ltx:table",  after_close => sub[document, node, whatsit] { close_float(document, node, whatsit, "tab")?; });
  Tag!("ltx:float",  after_close => sub[document, node, whatsit] { close_float(document, node, whatsit, "tab")?; });
  // The sized floats left on today's rules, once per document (FIGURE_MODEL.md §3.2).
  Tag!("ltx:document", after_close => sub[_document, _node] {
    report_inexact_panel_lines();
  });

  // # These may need to float up to where they're allowed,
  // # or they may need to close <p> or similar.
  // Perl: latex_constructs.pool.ltxml L3423-3427
  // ^^ prefix means "float up" in LaTeXML's document model
  // OXIDIZED_DESIGN #182 (PLANS P16 ii): a `\caption` whose `\@captype` is set
  // but which sits in a box that is NOT a float — tufte-common.def:1110-1133
  // `marginfigure` (`\marginpar{\usebox{…}}` around a minipage), raw tocbasic
  // `\captionaboveof{table}` at top level — has no ancestor that can hold an
  // `ltx:caption`, so the float form errored once per caption
  // (`<ltx:caption> isn't allowed in <ltx:block>`, plus its `ltx:toccaption`
  // sibling and the `ltx:tag`: pgfornament ornaments 40+40, memman 46+46).
  // When a float of the caption's type can be placed, the caption becomes that
  // float (56gs, below); otherwise degrade to the inline shape Perl's own
  // no-`\@captype` path emits — an
  // `ltx:text class="ltx_caption"` holding the title, minus the counter tag
  // (which no inline element may carry) — and drop the toc entry. Guard:
  // `perfect_kernel_batch54::caption_outside_a_float_becomes_its_float`.
  // Perl names this constructor `\@@caption` (latex_constructs.pool.ltxml:3368), a name LaTeX leaves to classes:
  // the Cambridge University Press classes keep `\caption` there for their `\contcaption` (fac.cls:803-805,
  // ijsipaper.cls:876-878, mscs.cls:794-795), and with the kernel's `\@caption@@@` calling `\@@caption` every
  // caption then called itself (Perl `deep_recursion`, ours `Stomach:Recursion`; witnesses 1209.5152, 1311.2960,
  // 1410.5131, 1610.02500, 2205.14586, 2212.13027, 1604.04575, 2112.07588). The constructor is `\lx@@caption`, which
  // the kernel and the bindings call; `\@@caption` stays its alias, so a class's own meaning for the name is the
  // class's (OXIDIZED_DESIGN #566, KNOWN_PERL_ERRORS #637). Guard `perfect_kernel_batch66b::cup_contcaption_keeps_its_caption`.
  // The material is a paragraph of a vertical box (`PBoxContents`, as Perl's `\@@caption PBoxContents`,
  // latex_constructs.pool.ltxml:3368), so a `$$…$$` in it is display math (1005.1555, 1907.01498, 2310.11556,
  // 1404.2359; OXIDIZED_DESIGN_DIVERGENCES #769); `\@@toccaption` below alike.
  DefConstructor!("\\lx@@caption PBoxContents", sub[document, args, props] {
    let body = args[0].clone();
    // The list entry `\@@toccaption` could not place (below), for the float this caption may become.
    let unplaced_toccaption = remove_value("lx@unplaced@toccaption");
    // A caption whose `\@captype` is set in a box that is not a float
    // (tufte-common.def:1110-1133 `marginfigure`: a minipage with `\def\@captype
    // {figure}` inside `\marginpar`; the `\def\@captype{figure}` minipage idiom)
    // IS that type's caption in LaTeX — numbered "Figure 1:", the target of a
    // following `\label` — so it becomes one: a float element of its type at the
    // nearest ancestor that admits it (the minipage's `inline-logical-block`, whose
    // model is `Para.model`), carrying the counter tags and id the caption stepped,
    // the shape `\captionof` already gives (OXIDIZED_DESIGN #89). Before, #182
    // degraded it to `ltx:text class="ltx_caption"`: no number, and a `\ref` to
    // its `\label` dangled (pgfornament ornaments ×40, the tufte manuals). Guard:
    // `perfect_kernel_batch54::caption_outside_a_float_becomes_its_float`.
    // A sub-float's caption (`\subcaption`'s `\@captype` is `sub<type>`, one prefix: Perl subcaption.sty.ltxml:50-53)
    // becomes the element of its parent type, as `{subfigure}` is an `ltx:figure` (subcaption.sty.ltxml:60-68;
    // 2609.33998's teaser).
    let float_tag = props.get("captype").map(|t| caption_float_element(&t.to_string()));
    if (!caption_can_float(document, "ltx:caption") || makes_its_subfloat(props))
      && let Some(float_tag) = float_tag
      && props.get("float_id").is_some()
      && caption_can_float(document, float_tag)
    {
      let save = document.float_to_element(float_tag, true)?;
      let mut float = open_caption_float(document, float_tag, props)?;
      if makes_its_subfloat(props) {
        for mark in [CAPTION_ONLY, OWN_PARAGRAPH] {
          float.set_attribute(mark, "true")?;
        }
      }
      if let Some(Stored::Digested(toccaption)) = unplaced_toccaption {
        absorb_list_entry(document, Some(&toccaption))?;
      }
      document.open_element("ltx:caption", None, None)?;
      if let Some(ref body) = body {
        document.absorb(body, None)?;
      }
      document.close_element("ltx:caption")?;
      document.close_element(float_tag)?;
      if let Some(save) = save {
        document.set_node(&save);
      }
    } else if caption_can_float(document, "ltx:caption") {
      // `^^`: float up, closing what can be closed on the way.
      let save = document.float_to_element("ltx:caption", true)?;
      document.open_element("ltx:caption", None, None)?;
      if let Some(ref body) = body {
        document.absorb(body, None)?;
      }
      document.close_element("ltx:caption")?;
      if let Some(save) = save {
        document.set_node(&save);
      }
    } else {
      let node = document.open_element(
        "ltx:text",
        Some(string_map!("class" => "ltx_caption")),
        None,
      )?;
      if let Some(ref body) = body {
        absorb_without_tags(document, body)?;
      }
      document.maybe_close_node(&node)?;
    }
  },
  // Outside any float (`before_float`'s scoped `lx@in@float` absent), the
  // caption TAKES the counter values `\@@add@caption@counters` just stored — no
  // float's `after_float` will, and a later caption-less float would otherwise
  // rescue them and repeat this caption's id.
  properties => sub[_args] {
    let glue = |name: &str| lookup_dimension(name).unwrap_or_default();
    let skips = font::own_paragraph(glue("\\abovecaptionskip"), glue("\\belowcaptionskip"));
    let mut map = stored_map!(font::OWN_PARAGRAPH => skips.clone());
    if !lookup_bool("lx@in@float") && lookup_meaning(&T_CS!("\\@captype")).is_some() {
      // Keyed exactly as `\@@add@caption@counters` stores them (untrimmed).
      let captype = do_expand(T_CS!("\\@captype"))?.to_string();
      if !captype.trim().is_empty() {
        for (prop, suffix) in [("float_tags", "tags"), ("float_id", "id"), ("float_inlist", "inlist"), ("float_refstep", REFSTEP)] {
          if let Some(value) = remove_value(&s!("{captype}_{suffix}")) {
            map.insert(prop, value);
          }
        }
        map.insert("captype", Stored::String(pin(captype.trim())));
      }
      return Ok(map);
    }
    // In a float, a sub-caption with no sub-float around it takes its own.
    let mut map = subcaption_float_props(true);
    map.insert(font::OWN_PARAGRAPH, skips);
    Ok(map)
  });
  Let!("\\@@caption", "\\lx@@caption");
  // A `\phantomsubcaption` with no sub-float around it: the number its labels name, on a sub-float that shows nothing
  // (2008.12750), as `\subfloat{\label{…}}` makes.
  DefConstructor!("\\lx@phantom@subcaption", sub[document, _args, props] {
    if makes_its_subfloat(props)
      && let Some(float_tag) = props.get("captype").map(|t| caption_float_element(&t.to_string()))
      && caption_can_float(document, float_tag)
    {
      let save = document.float_to_element(float_tag, true)?;
      open_caption_float(document, float_tag, props)?;
      document.close_element(float_tag)?;
      if let Some(save) = save {
        document.set_node(&save);
      }
    }
  },
  properties => sub[_args] {
    note_bare_subcaption(&do_expand(T_CS!("\\@captype"))?.to_string());
    Ok(subcaption_float_props(true))
  });
  // With no ancestor to hold it, the entry waits for the `\lx@@caption` that follows: a caption in a box that is not a
  // float becomes that float (above), whose list entry it is — LaTeX's `\caption` writes the `\addcontentsline` there
  // too (latex.ltx:17391-17399), and without it the list of figures showed the float's number alone
  // (`\captionsetup{type=figure}` or `\def\@captype{figure}` in a minipage, the tufte margin figures; 2609.06557,
  // 32742).
  DefConstructor!("\\@@toccaption PBoxContents", sub[document, args, props] {
    let body = args[0].clone();
    // A Fatal in the caption's text, read first for this entry (`\@caption@@@`), ended it here (OD #251): the typeset
    // caption is the one the salvage made from its text (below), if it could.
    let salvaged = props.get(SALVAGED) == Some(&Stored::Bool(true));
    let caption = match props.get(SALVAGED_CAPTION) {
      Some(Stored::Digested(caption)) => Some(caption.clone()),
      _ => None,
    };
    if !makes_its_subfloat(props) && caption_can_float(document, "ltx:toccaption") {
      // (the HTML does not show the entry, LaTeXML-para-xhtml.xsl:221: its words, without its number, are counted)
      let words = body.as_ref().map(|body| ink_words(&caption_text_without_tag(body).0)).unwrap_or_default();
      if salvaged && caption.is_none() && !words.is_empty() {
        let first = words.iter().take(8).map(String::as_str).collect::<Vec<_>>().join(" ");
        let more = if words.len() > 8 { " …" } else { "" };
        Warn!("unexpected", "caption", s!(
          "A Fatal ended a caption in its list entry, which the HTML does not show: {} word(s): {first}{more}",
          words.len()
        ));
      }
      let save = document.float_to_element("ltx:toccaption", true)?;
      absorb_list_entry(document, body.as_ref())?;
      if let Some(save) = save {
        document.set_node(&save);
      }
    } else if let Some(body) = body {
      if salvaged && caption.is_none() {
        // (the caption it would wait for never comes: its text stays where it stands)
        document.absorb(&body, None)?;
      } else {
        assign_value("lx@unplaced@toccaption", Stored::Digested(body), Some(Scope::Global));
      }
    }
    if let Some(caption) = caption {
      document.absorb(&caption, None)?;
    }
  },
  // (a line of the list of figures: nothing is set here)
  sizer => 0,
  properties => { subcaption_float_props(false) },
  // The salvage (OD #251, #1185) makes the caption `\@caption@@@` never reached, in its format, from the entry's text
  // without the entry's number (`\lx@format@toctitle@@`'s tag): the typeset caption's words are the ones the HTML shows.
  // Only from the kernel's copy of the caption's text, after its number: not a `[short]` (no `\lx@toc@copy@caption`
  // mark) nor an entry with no number (listings' title, algorithm2e's procedure), whose caption is another text.
  // (a hook of its close, run in its own frame: not in the groups the Fatal left open, where the list entry's copy
  // gobbles the `\label`)
  salvage_close => sub[whatsit] {
    if let Some(text) = whatsit.get_arg(1).cloned()
      && text.get_property_bool(SALVAGED)
      && lookup_definition(&T_CS!("\\@captype")).ok().flatten().is_some()
      && let (text, Some(tag), true) = caption_text_without_tag(&text)
    {
      let label = caption_copy_label(&text);
      let text: Digested = List::new(text).into();
      assign_value(SALVAGED_CAPTION_TEXT, Stored::Digested(text), Some(Scope::Local));
      // (the type as `\caption` hands it on: `\expandafter{\@captype}`, latex.ltx:17391-17400; the text after the
      // `\label` `\@caption@postlabel` put before it, which the copy dropped, so the float is labelled as it would be)
      let mut tokens = TokenizeInternal!(
        r"\lx@@caption{\expandafter\lx@format@caption@@\expandafter{\@captype}{"
      )
      .unlist();
      tokens.extend(label.map(Tokens::unlist).unwrap_or_default());
      tokens.extend(TokenizeInternal!(r"\lx@caption@salvaged@text}}").unlist());
      let tokens = Tokens::new(tokens);
      // (in the caption's font, its number's, not the one at the Fatal; one that fails too leaves the entry alone, its
      // words counted, and the lists it opened go)
      let (mark, depth) = (box_lists_mark(), get_frame_depth());
      begingroup();
      if let Ok(Some(font)) = tag.get_font() {
        assign_font(font, Some(Scope::Local));
      }
      match digest(tokens).and_then(|caption| endgroup().map(|()| caption)) {
        Ok(caption) => {
          whatsit.set_property(SALVAGED_CAPTION, Stored::Digested(caption));
        },
        Err(_) => {
          unwind_box_lists_to(mark);
          clear_token_stack();
          // (and the groups it left open, its font's with them)
          while get_frame_depth() > depth && pop_frame().is_ok() {}
        },
      }
    }
  });
  DefPrimitive!("\\lx@caption@salvaged@text", {
    match lookup_value(SALVAGED_CAPTION_TEXT) {
      Some(Stored::Digested(text)) => Ok(vec![text]),
      _ => Ok(vec![]),
    }
  });

  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #1149): the float just opened is set where it stands, not floated —
  // `\captionof`'s wrapper (caption.sty:391 `\caption@of` only sets the type), a class's title-page figure (egpubl's
  // `\teaser`) — so the title-page reading takes one printed in the title block for cover (`IN_PLACE_FLOAT`,
  // cover_order.rs). Only that float: an enclosing one floats as its `placement` says (2510.09001, 2609.21948).
  DefConstructor!("\\lx@float@inplace", sub[document, _args] {
    if let Some(mut node) = document.get_element()
      && with(document::get_node_qname(&node), |q| PANEL_FLOATS.contains(&q))
    {
      document.set_attribute(&mut node, IN_PLACE_FLOAT, "true")?;
    }
  }, sizer => 0);

  // Perl: latex_constructs.pool.ltxml L3450-3458
  // Uses beforeFloat('figure') / afterFloat (the captions' numbers: float_captions.rs).
  // The floats carry the `^^` float-up marker (`float_to_element` with
  // close-if-possible, Perl `floatToElement($tag,1)`): auto-closable
  // ancestors (`ltx:p`, `ltx:para`) are CLOSED so reading order is kept
  // (cprotect golden), and only a real Block container (`quote`, a list
  // item, a box) is escaped to the nearest ancestor that may hold the float,
  // as a LaTeX float escapes its environment to the page.
  // Without it the float sat in `<ltx:quote>` ("`<ltx:figure>` isn't allowed
  // in `<ltx:quote>`"; isorot/rotman, bashful; Perl pool:3394 identical,
  // pdflatex clean). A top-level float's para already accepts it: no move.
  // Guard: `perfect_kernel_batch54::floats_escape_block_containers`.
  DefEnvironment!("{figure}[]",
    "^^<ltx:figure xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
    #tags\
    #body\
    </ltx:figure>",
    properties   => { stored_map!("layout" => "vertical") },
    // The begin code opens a TeX group of its own: `\@float` -> `\@xfloat`'s `\color@vbox` (latex.ltx:17421, :17479).
    tex_group => { TexGroup::Box },
    before_digest => { before_xfloat("figure", false)?; },
    after_digest  => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical"
  );
  // Perl: latex_constructs.pool.ltxml line 3460
  DefEnvironment!("{figure*}[]",
    "^^<ltx:figure xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
    #tags\
    #body\
    </ltx:figure>",
    properties   => { stored_map!("layout" => "vertical") },
    // The begin code opens a TeX group of its own: `\@float` -> `\@xfloat`'s `\color@vbox` (latex.ltx:17421, :17479).
    tex_group => { TexGroup::Box },
    before_digest => { before_xfloat("figure", true)?; }, // double=true for *
    after_digest  => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical"
  );
  // Perl: latex_constructs.pool.ltxml L3469-3477
  DefEnvironment!("{table}[]",
    "^^<ltx:table xml:id='#id' inlist='#inlist' ?#1(placement='#1')>#tags#body</ltx:table>",
    properties   => { stored_map!("layout" => "vertical") },
    // The begin code opens a TeX group of its own: `\@float` -> `\@xfloat`'s `\color@vbox` (latex.ltx:17421, :17479).
    tex_group => { TexGroup::Box },
    before_digest => { before_xfloat("table", false)?; },
    after_digest  => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical");
  // Perl: latex_constructs.pool.ltxml line 3478
  DefEnvironment!("{table*}[]",
    "^^<ltx:table xml:id='#id' inlist='#inlist' ?#1(placement='#1')>#tags#body</ltx:table>",
    properties   => { stored_map!("layout" => "vertical") },
    // The begin code opens a TeX group of its own: `\@float` -> `\@xfloat`'s `\color@vbox` (latex.ltx:17421, :17479).
    tex_group => { TexGroup::Box },
    before_digest => { before_xfloat("table", true)?; }, // double=true for *
    after_digest  => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical");

  // Perl: latex_constructs.pool.ltxml L3199-3212 — internal @float/@dblfloat
  // Used by raw TeX packages (e.g., nips_2017.sty) via \@float{type}[placement]
  // Since the float type arg isn't known at compile time, we use a properties
  // closure to call beforeFloat dynamically.
  DefEnvironment!("{@float}{}[]",
    "<ltx:float xml:id='#id' inlist='#inlist' ?#2(placement='#2') ?#floatclass(class='#floatclass')>\
    #tags#body\
    </ltx:float>",
    properties => sub[args] {
      let float_type = args.first().and_then(|a| a.as_ref())
        .map(|d| d.to_string()).unwrap_or_default();
      before_xfloat(&float_type, false)?;
      Ok(float_type_properties(&float_type))
    },
    // The begin code opens a TeX group of its own: `\@xfloat`'s `\color@vbox` (latex.ltx:17421, :17479).
    tex_group => { TexGroup::Box },
    after_digest  => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical");
  DefEnvironment!("{@dblfloat}{}[]",
    "<ltx:float xml:id='#id' inlist='#inlist' ?#2(placement='#2') ?#floatclass(class='#floatclass')>\
    #tags#body\
    </ltx:float>",
    properties => sub[args] {
      let float_type = args.first().and_then(|a| a.as_ref())
        .map(|d| d.to_string()).unwrap_or_default();
      before_xfloat(&float_type, true)?;
      Ok(float_type_properties(&float_type))
    },
    // The begin code opens a TeX group of its own: `\@xfloat`'s `\color@vbox` (latex.ltx:17421, :17479).
    tex_group => { TexGroup::Box },
    after_digest  => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical");

  // `\flushbottom`/`\suppressfloats` are latex_base.pool's (latex_base.rs:434,
  // the NODUMP branch only); latex.ltx:18330 declares `\flushbottom` a robust
  // MACRO and the dump carries it. Re-declaring it a primitive here (after
  // the dump) made scrlttr2.cls:5053 `\g@addto@macro\flushbottom{…}` capture
  // the unexpandable token literally — `\flushbottom` expanding into itself
  // (scrlttr2copy letter-copy-test; RUST-ONLY, Perl keeps the dump's macro).
  // The NODUMP branch still gets latex_base.rs's primitives (Perl-faithful there).
  // Guard: `perfect_kernel_batch56::flushbottom_stays_the_kernel_macro`.

  NewCounter!("topnumber");
  DefMacro!("\\topfraction", "0.25");
  NewCounter!("bottomnumber");
  DefMacro!("\\bottomfraction", "0.25");
  NewCounter!("totalnumber");
  DefMacro!("\\textfraction", "0.25");
  DefMacro!("\\floatpagefraction", "0.25");
  NewCounter!("dbltopnumber");
  DefMacro!("\\dbltopfraction", "0.7");
  DefMacro!("\\dblfloatpagefraction", "0.25");
  DefRegister!("\\floatsep"         => Glue!("12.0pt plus 2.0pt minus 2.0pt"));
  DefRegister!("\\textfloatsep"     => Glue!("20.0pt plus 2.0pt minus 4.0pt"));
  DefRegister!("\\intextsep"        => Glue!("12.0pt plus 2.0pt minus 2.0pt"));
  DefRegister!("\\dblfloatsep"      => Glue!("12.0pt plus 2.0pt minus 2.0pt"));
  DefRegister!("\\dbltextfloatsep"  => Glue!("20.0pt plus 2.0pt minus 4.0pt"));
  DefRegister!("\\@maxsep"          => Dimension::new(0));
  DefRegister!("\\@dblmaxsep"       => Dimension::new(0));
  DefRegister!("\\@fptop"           => Glue::new(0));
  DefRegister!("\\@fpsep"           => Glue::new(0));
  DefRegister!("\\@fpbot"           => Glue::new(0));
  DefRegister!("\\@dblfptop"        => Glue::new(0));
  DefRegister!("\\@dblfpsep"        => Glue::new(0));
  DefRegister!("\\@dblfpbot"        => Glue::new(0));
  // Perl LaTeX.pool.ltxml L3648-3649 defines these in the BASE (not only in
  // article.cls.ltxml), so they are available under ANY document class. The
  // prior Rust comment ("not in Perl engine") was mistaken — it saw only the
  // article.cls copy. A paper on a custom class that does NOT load article
  // (e.g. `\documentclass{style/vldb}`, witness 1703.00080) then hit
  // `undefined:\abovecaptionskip` on `\setlength{\abovecaptionskip}{…}`.
  // Define them here too (Glue 0, exactly Perl), as a base fallback that
  // article/book/ams_support still override with their own values.
  DefRegister!("\\abovecaptionskip" => Glue::new(0));
  DefRegister!("\\belowcaptionskip" => Glue::new(0));
  Let!("\\topfigrule", "\\relax");
  Let!("\\botfigrule", "\\relax");
  Let!("\\dblfigrule", "\\relax");

  // \figurename / \figuresname / \tablename / \tablesname already defined
  // earlier in this file (figure/table caption block); avoid identical
  // re-definitions here.

  Let!("\\outer@nobreak", "\\@empty");
  // latex.ltx:17538 `\@endfloatbox` ends with `\egroup\color@endbox`, closing the
  // `\color@vbox` + `\vbox\bgroup` that `\@xfloat` opens (:17478-17481). The
  // `{@float}`/`{@dblfloat}` bindings above open one mode frame instead and never run
  // `\@xfloat`, so on the binding's own frame (`lx@float@frame`, set by `begin_float`)
  // the closers go with the opener: a raw float end that calls `\@endfloatbox`
  // (floatrow.sty:421/:436 `\float@end`/`\float@dblend` for a `\DeclareNewFloatType`)
  // no longer pops the binding's frame (3 errors per float). A box a raw opener made on
  // top of it (examplep.sty:1794-1807 `\vbox\bgroup`…`\@floatboxreset`) is closed as
  // LaTeX closes it. The body keeps latex.ltx's tokens, so `\patchcmd` (lltjcore.sty:227)
  // and `\appdef` (ltxgrid.sty:1120) still meet them; only the closers are the hook
  // `\lx@endfloatbox@close`. RUST-ONLY: Perl keeps the raw `\@endfloatbox` from its dump
  // (latex_dump.pool.ltxml:1993) and binds none, so it errs the same. Witness
  // kaytannollista-latexia. Guard: `perfect_kernel_batch59::floatrow_new_float_type_closes_its_box`.
  DefMacro!("\\@endfloatbox",
    "\\par\\vskip\\z@skip\\@minipagefalse\\outer@nobreak\\lx@endfloatbox@close");
  DefMacro!("\\lx@endfloatbox@close", sub[_args] {
    let on_the_float = matches!(lookup_value("lx@float@frame"),
      Some(Stored::Number(n)) if n.0 as u64 == current_frame_id());
    Ok(if on_the_float {
      // The raw end code closes `\@xfloat`'s box group here, as TeX does: a
      // closer that meets the binding's frame afterwards no longer meets a box
      // group (stomach.rs `close_environment_frame`; 2106.02397).
      if is_value_bound("lx@env@tex@group", Some(0)) {
        assign_frame_value("lx@env@tex@group", TexGroup::None.as_str());
      }
      Tokens::default()
    } else {
      Tokens!(T_CS!("\\egroup"), T_CS!("\\color@endbox"))
    })
  });
  def_macro_identity("\\@dbflt{}")?;
  DefMacro!("\\@xdblfloat{}[]", "\\@xfloat{#1}[#2]");
  def_macro_noop("\\@floatplacement")?;
  def_macro_noop("\\@dblfloatplacement")?;

  DefConditional!("\\if@reversemargin");
  Let!("\\reversemarginpar", "\\@reversemargintrue");
  Let!("\\normalmarginpar", "\\@reversemarginfalse");
  // Perl: latex_constructs.pool.ltxml lines 3543-3546
  // `bounded => true` scopes font/catcode changes inside the margin note to the
  // note itself. This is an INTENTIONAL surpass-Perl divergence (OXIDIZED_DESIGN
  // #39, KNOWN_PERL_ERRORS): upstream Perl LaTeXML's `\marginpar` is NOT bounded,
  // so a `\marginpar{\Large …}` leaks the size switch into the body text after
  // it (real pdflatex scopes it to the margin box — the leak is a LaTeXML bug,
  // shared by both engines). Mirrors `\mbox`'s `bounded => true`. Witness:
  // mhchem.tex `\marginpar{\Large !}` made the entire manual render at 144%.
  // latex.ltx:11216 `\long\def\marginpar{\@ifnextchar[\@xmpar\@ympar}` — the
  // TeX-visible MACRO shape packages patch by expansion (marginfix.sty:91
  // `\edef\marginpar{…\expandafter\unexpanded\expandafter{\marginpar}}`,
  // which with a Constructor here captured the bare `\marginpar` token and
  // re-expanded itself without end: sidenotes/caesar_example, "Box-list
  // runaway"; Perl's Constructor loops the same way; pdflatex clean). The
  // constructor lives under `\lx@marginpar`. Guard:
  // `perfect_kernel_batch54::marginpar_is_a_macro_over_its_constructor`.
  // The dispatch targets are LaTeXML-PRIVATE, not the kernel's `\@xmpar`/
  // `\@ympar`: latex.ltx:17570-17591 allocates `\@currbox` and `\@marbox`
  // from `\@freelist` before dispatching, and classes customise marginal
  // notes by redefining `\@ympar` with the kernel idiom `\@savemarbox\@marbox
  // {…}\@xympar` (caesar_book.cls:84-87). Dispatching to the kernel names let
  // that redefinition hijack `\marginpar` into the raw float machinery with no
  // `\@marbox` (undefined `\@marbox`, 24 unclosed `\vbox`es, the `\@captype`
  // residue: sidenotes caesar_example, 42 errors). Perl's `\marginpar`
  // constructor (latex_constructs.pool.ltxml:3487) never consults `\@ympar`.
  // The kernel-named aliases below stay for direct callers. Guard:
  // `perfect_kernel_batch56::marginpar_ignores_a_class_redefined_ympar`.
  DefMacro!("\\marginpar", "\\@ifnextchar[\\lx@xmpar\\lx@ympar");
  DefMacro!("\\lx@xmpar[]{}", "\\lx@marginpar[{#1}]{#2}");
  DefMacro!("\\lx@ympar{}", "\\lx@marginpar{#1}");
  // latex.ltx:17591 `\@xmpar[#1]#2` uses `#1` as a brace group
  // (`\@savemarbox\@marbox{#1}`); re-passed UNBRACED, an optional holding
  // its own brackets (`\marginpar[{\lipsum[1][1-4]}]{…}`, Test-flexipage) was
  // cut at the inner `]` by `\lx@marginpar`'s `[]` reader ("readBalanced ran
  // out of input", a 55a regression). Guard:
  // `perfect_kernel_batch54::marginpar_optional_keeps_its_own_brackets`.
  DefMacro!("\\@xmpar[]{}", "\\lx@marginpar[{#1}]{#2}");
  DefMacro!("\\@ympar{}", "\\lx@marginpar{#1}");
  // The note's text is set in a box of its own (latex.ltx `\@xympar` → `\@savemarbox`: `\vtop{… #2}`, internal vertical
  // mode), so it is text wherever `\marginpar` is called: a `$…$` in a note called from a formula opens math there, as
  // `\lx@note`'s body does (sect03.rs). Perl's constructor (latex_constructs.pool.ltxml:3487) takes no mode, so a note
  // called from math digested `$#1$` as the formula's own `$`s: the next formula of the paragraph met its scripts in
  // text (2002.06461's `\newcommand{\defineNotation}[1]{#1\marginnote{$#1$}}` inside `$…$`; KNOWN_PERL_ERRORS #661).
  // Guard: `perfect_kernel_batch66l::marginnote_formula_called_from_math`.
  DefConstructor!("\\lx@marginpar[]{}", r###"?#1(<ltx:note role='margin' class='ltx_marginpar_left'><ltx:inline-logical-block>#1</ltx:inline-logical-block></ltx:note>?#2(<ltx:note role='margin' class='ltx_marginpar_right'><ltx:inline-logical-block>#2</ltx:inline-logical-block></ltx:note>))(<ltx:note role='margin' class='ltx_marginpar'><ltx:inline-logical-block>#2</ltx:inline-logical-block></ltx:note>)"###,
    mode => "inline_internal_vertical",
    bounded => true, reversion => r"\marginpar[#1]{#2}",
    before_digest => { marginpar::set_marginpar_measure()?; },
    sizer => sub[_whatsit] { Ok(out_of_line_size()) });
  Tag!("ltx:note", after_close_late => sub[document, node] { marginpar::drop_unprinted_marginpar(document, node)?; });
  Tag!("ltx:XMath", after_close => sub[document, node] { marginpar::drop_emptied_holders(document, node)?; });

  DefRegister!("\\marginparpush", Dimension::new(0));

  Ok(())
}

/// The step `\lx@caption@step` made, for the `\@caption` after it.
const STEPPED_CAPTION: &str = "lx@caption@stepped";
/// The caption a salvage made from a caption's list entry (`\@@toccaption`'s properties, OD #251).
const SALVAGED_CAPTION: &str = "lx@salvaged@caption";
/// The entry's text it is made from, which `\lx@caption@salvaged@text` gives.
const SALVAGED_CAPTION_TEXT: &str = "lx@salvaged@caption@text";

/// `\@float{<type>}`'s properties: its layout and `ltx_float_<type>`, the type being the author's (`class_token`;
/// Perl's template is `class='ltx_float_#1'`, latex_constructs.pool.ltxml:3199-3212).
fn float_type_properties(float_type: &str) -> SymHashMap<Stored> {
  let mut properties = stored_map!("layout" => "vertical");
  if let Some(class) = class_token("ltx_float_", float_type) {
    properties.insert("floatclass", class.into());
  }
  properties
}

/// The `\label` the caption's text began with, kept by the copy's mark (`\lx@toc@copy@caption`), which dropped it.
fn caption_copy_label(boxes: &[Digested]) -> Option<Tokens> {
  boxes.iter().find_map(
    |item| match item.get_property(TOC_COPY_CAPTION_LABEL).as_deref() {
      Some(Stored::Tokens(label)) => Some(label.clone()),
      _ => None,
    },
  )
}

/// A caption's list entry's text without its number: the boxes before the Fatal, but the `\lx@tag` its format began
/// with (`\lx@@compose@title`, tags_refnums.rs), whose number the typeset caption's own format gives; with that tag, and
/// whether the text is the caption's own (`\lx@toc@copy@caption`'s mark, latex_constructs_rust_only.rs).
fn caption_text_without_tag(text: &Digested) -> (Vec<Digested>, Option<Digested>, bool) {
  // (by its definition, the meaning `\lx@tag` has)
  let tag = lookup_definition(&T_CS!("\\lx@tag")).ok().flatten();
  let is_tag = |item: &Digested| {
    matches!((item.data(), &tag), (DigestedData::Whatsit(whatsit), Some(tag))
      if Rc::ptr_eq(tag, &whatsit.borrow().get_definition()))
  };
  let DigestedData::List(list) = text.data() else {
    return (vec![text.clone()], None, false);
  };
  let (tags, boxes): (Vec<Digested>, Vec<Digested>) =
    list.borrow().boxes.iter().cloned().partition(is_tag);
  let copy = boxes
    .iter()
    .any(|item| item.get_property_bool(TOC_COPY_OF_CAPTION));
  (boxes, tags.into_iter().next(), copy)
}
