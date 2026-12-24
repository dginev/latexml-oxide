use latexml_core::{binding::def::replacement, document::Document};

use crate::{
  engine::latex_constructs::{
    after_float, before_float_ex, in_caption_subtype, preincrement_float_counter,
  },
  package::caption_sty::run_caption_subtype_hook,
  prelude::*,
};

/// A sub-float environment begins (subcaption.sty:70-80, `\subcaption@minipage`): the kernel float of its sub-type,
/// pre-incrementing `parent` (Perl subcaption.sty.ltxml `beforeFloat(..., preincrement => ...)`, `double` for the `*`
/// forms). Its `\setcaptionsubtype` enters the sub-type unless `\@captype` is one already (caption.sty:327
/// `\caption@ifsubtype`: in a `{subcaptiongroup}` or another sub-float); entering it runs `\caption@subtypehook`
/// after the minipage opened (`begin_subfloat_body`).
fn begin_subfloat(float_type: &str, parent: &str, double: bool) -> Result<()> {
  let entering = !in_caption_subtype();
  before_float_ex(float_type, Some(parent), double)?;
  assign_value(SUBTYPE_HOOK_DUE, entering, Some(Scope::Local));
  Ok(())
}

/// The sub-float's minipage is set (`subfloat_minipage_width`), then the sub-type it entered runs
/// `\caption@subtypehook`: what that typesets opens the body (pdflatex "INKA" for `INK` added to the hook; guard
/// `caption_subtype_hook::subtype_hook_material_is_kept`).
fn begin_subfloat_body(whatsit: &mut Whatsit) -> Result<Vec<Digested>> {
  subfloat_minipage_width(whatsit)?;
  if !lookup_bool(SUBTYPE_HOOK_DUE) {
    return Ok(Vec::new());
  }
  assign_value(SUBTYPE_HOOK_DUE, false, Some(Scope::Local));
  run_caption_subtype_hook()
}

/// The sub-float `begin_subfloat` opened entered the sub-type: `begin_subfloat_body` runs its hook.
const SUBTYPE_HOOK_DUE: &str = "lx@subcaption@subtypehook@due";

/// Perl subcaption.sty.ltxml L66/76/86/96: `properties => sub { (width => $_[2]) }`.
/// Perl sets this on ALL four sub-float envs ({subfigure}, {subfigure*},
/// {subtable}, {subtable*}); the Rust-only {subcaptionblock}/{subcaptionblock*}
/// aliases inherit the same semantics. Records the sub-float's `{Dimension}`
/// argument (the last) as the box's `width` property, so
/// `arrange_panels_and_breaks` can compute the per-row layout from actual panel
/// widths (without it, a panel reports its natural content width — the full
/// float width — and every panel starts its own row; arXiv 2605.00347). Mirrors
/// Perl storing the digested Dimension object.
///
/// The panel width: the environment's last argument, minipage's `{width}` (subcaption.sty:70-108 hands its
/// `[pos][height][inner]{width}` to a minipage, whose `\setlength\hsize{#4}` reads it, latex.ltx `\@iiiminipage`).
/// Bound as `[]{Dimension}` (Perl subcaption.sty.ltxml:60, :70), `\begin{subfigure}[c][0pt][c]{…}` read `[` as the
/// width (2605.06598, 2605.21425, 2606.16001).
pub(crate) fn subcaption_width_props(args: &[Option<Digested>]) -> Result<SymHashMap<Stored>> {
  let mut props: SymHashMap<Stored> = SymHashMap::default();
  if let Some(w) = args
    .last()
    .and_then(|a| a.as_ref())
    .and_then(|a| Dimension::spec_to_f64(&a.to_string()).ok())
    // #6903: a non-positive Dimension (e.g. `\subcaptionbox`'s `{0pt}` default,
    // subcaption_sty L219) must NOT pin the panel width to 0 — that reads as a
    // zero-width box in `arrange_panels` and the panels never share a row. Skip
    // it so `panel_width` falls back to the panel's natural content width.
    .filter(|w| *w > 0.0)
  {
    props.insert("width", Stored::Dimension(Dimension::new_f64(w)));
  }
  Ok(props)
}

/// A sub-float environment is subcaption's minipage (subcaption.sty:70-92 `\subcaption@iiminipage`, `\minipage[#1]#2{#3}`):
/// its width argument (the fourth) sets the width registers inside it, `\linewidth` among them (`set_minipage_width`;
/// KNOWN_PERL_ERRORS #1028, witness 2509.19464 A1.F6). `\subcaptionbox`, which opens one with its optional width, sets
/// them only when given a width (caption.sty:460-489 `\parbox{#6}`); without, its content is measured at the outer
/// width (:462-464 `\hbox{#4}`), so the `0pt` stand-in (`\@@subcaptionbox`) changes none (html_feedback #6903's
/// `\subcaptionbox{}{\includegraphics[width=0.48\linewidth]{…}}`). Its box is a `\parbox` (caption.sty:473, :482), which
/// sets `\hsize` and `\linewidth` only (latex.ltx `\@iiiparbox`), `\textwidth` and `\columnwidth` staying the outer ones
/// (rev78d probe sfw case G); `\@@subcaptionbox` marks its sub-float `\lx@subcaption@parbox`.
fn subfloat_minipage_width(whatsit: &mut Whatsit) -> Result<()> {
  let parbox = lookup_bool("lx@subcaption@parbox");
  if parbox {
    // This sub-float's alone: one in its body is a minipage again.
    assign_value("lx@subcaption@parbox", false, Some(Scope::Local));
  }
  if let Some(width) = whatsit.get_arg(4).map(|w| w.value_of()).filter(|w| *w > 0) {
    if parbox {
      let rv: RegisterValue = Dimension::new(width).into();
      for register in ["\\hsize", "\\linewidth"] {
        assign_register(register, rv.clone(), None, Vec::new())?;
      }
    } else {
      set_minipage_width(Dimension::new(width))?;
    }
  }
  Ok(())
}

/// The environment of a sub-type `\DeclareCaptionSubType{<type>}` declared: `{subfigure}`'s, in the element a
/// `\newfloat` type gets (`ltx:float`), its caption formatted as a sub-figure's.
fn define_sub_type_environment(sub_type: &str) -> Result<()> {
  RawTeX!(&s!(
    r"\@namedef{{fnum@{sub_type}}}{{\lx@subcaption@fnum{{{sub_type}}}{{\csname the{sub_type}\endcsname}}}}
\@namedef{{fnum@font@{sub_type}}}{{\small}}\@namedef{{format@title@font@{sub_type}}}{{\small}}
\@namedef{{format@title@{sub_type}}}#1{{\lx@tag[][ ]{{\lx@fnum@@{{{sub_type}}}}}#1}}"
  ));
  let cs = T_CS!(s!("\\begin{{{sub_type}}}"));
  let ops = Rc::new(replacement::parse_replacement(
    "^<ltx:float xml:id='#id' inlist='#inlist' ?#1(placement='#1')>#tags#body</ltx:float>",
  )?);
  let (float_type, parent) = (
    sub_type.to_string(),
    sub_type.strip_prefix("sub").unwrap_or(sub_type).to_string(),
  );
  let mut options = ConstructorOptions {
    mode: Some("internal_vertical".into()),
    tex_group: TexGroup::Box,
    properties: Rc::new(|args: &Vec<Option<Digested>>| subcaption_width_props(args)),
    ..Default::default()
  };
  options.before_digest.push(Rc::new(move || {
    begin_subfloat(&float_type, &parent, false)?;
    Ok(Vec::new())
  }));
  options
    .after_digest_begin
    .push(Rc::new(begin_subfloat_body));
  options.after_digest.push(Rc::new(|whatsit: &mut Whatsit| {
    after_float(whatsit);
    Ok(Vec::new())
  }));
  def_environment(
    sub_type.to_string(),
    parse_parameters("[][][]{SetlengthDimension}", &cs, true)?,
    Some(Rc::new(move |document: &mut Document, args, props| {
      replacement::apply_ops(&ops, document, args, props)
    })),
    options,
  );
  declare_panel_parbox_width(&s!("\\begin{{{sub_type}}}"), 4);
  keep_sub_type_box(sub_type);
  Ok(())
}

/// The binding's own box of a sub-type under a private name, for `\subcaptionbox`: `\<sub_type>` is the author's to
/// redefine.
fn keep_sub_type_box(sub_type: &str) {
  for name in [sub_type.to_string(), s!("end{sub_type}")] {
    let_i(
      &T_CS!(s!("\\lx@subcaption@{name}")),
      &T_CS!(s!("\\{name}")),
      None,
    );
  }
}

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: subcaption.sty.ltxml
  // Provides subfigure/subtable environments and \subcaption, \subfloat, \subcaptionbox, \subref

  RequirePackage!("caption");
  // subcaption.sty:43 loads caption itself, even after floatrow's `caption3` (whose stand-in, the caption binding, marks
  // `\lx@caption@kernel@only`, caption_sty.rs): caption replaces a class's own `\@makecaption` (jfm_cls.rs). Guard
  // `perfect_kernel_batch78a::jfm_copy_caption_yields_to_caption_loaders_after_floatrow`.
  RawTeX!(r"\lx@caption@full@load");

  //======================================================================
  // Counters and formatting
  // subcaption.sty:214-222: the package options are `\captionsetup[sub]` settings, over subcaption's
  // own defaults for sub-captions (`labelformat=parens`, …).
  DeclareOption!(None, {
    // The option's tokens unexpanded (`\caption@ProcessOptions`), as caption_sty.rs passes its own.
    Digest!(r"\def\lx@subcaption@optionsetup#1{\captionsetup[sub]{#1}}\expandafter\lx@subcaption@optionsetup\expandafter{\CurrentOption}")?;
  });
  // subcaption.sty:223 reads its options with `\caption@ProcessOptions`: `\@curroptions` stays as it was.
  ProcessKeyOptions!();
  RawTeX!(r"\DeclareCaptionLabelFormat{subsimple}{#2}\DeclareCaptionLabelFormat{subparens}{(#2)}");
  // A sub-caption's label (`\fnum@sub<type>`) is its label format applied to `\thesub<type>`
  // (caption3.sty:734-737), the format being the `[sub<type>]` setting, else the `[sub]` one (the
  // package options among them), else subcaption's `parens` (subcaption.sty:218-222): "(a)" by
  // default, "a" with `labelformat=simple` — which authors pair with a parenthesized `\thesubfigure`
  // (2605.01394).
  DefMacro!("\\lx@subcaption@fnum{}{}", sub[(subtype, number)] {
    let keys = [s!("CAPTION_{}_labelformat", subtype.to_string()), s!("CAPTION_sub_labelformat")];
    caption_sty::sub_label_tokens(&keys, "parens", number)
  });
  // `\subcaption@DeclareType` (subcaption.sty:226-230) declares a sub-type only when its counter is
  // new: after subfigure.sty (whose `\thesubfigure` is `(\alph{subfigure})`, subfigure.sty:118)
  // the counter, its number and label stay subfigure's (2605.01846).
  if !has_meaning(&T_CS!("\\c@subfigure")) {
    NewCounter!("subfigure", "figure", idprefix => "sf", idwithin => "figure");
    // `\DeclareCaptionSubType` makes `\the<sub>` the bare letter and `\p@<sub>` the parent number
    // (caption3.sty:1803-1806); the parentheses are the label format's, so `\ref` prints "1a" and
    // the caption "(a)". Perl bakes them into the counter (subcaption.sty.ltxml:27-28), giving
    // "1(a)" (KNOWN_PERL_ERRORS #330; 2605.01361, 2605.01961, 2605.02222); subfig_sty.rs has the
    // same shape.
    DefMacro!("\\thesubfigure", "\\alph{subfigure}");
    DefMacro!("\\fnum@subfigure", "\\lx@subcaption@fnum{subfigure}{\\thesubfigure}");
    // Read at each use (`\csname thefigure\endcsname`, caption3.sty:1804), so a later `\numberwithin` or
    // `\renewcommand\thefigure` reaches it; Perl's `\let` (subcaption.sty.ltxml:29) froze it (KNOWN_PERL_ERRORS
    // #1542; 1702.01877, 1910.10841, 2311.04698).
    DefMacro!("\\p@subfigure", "\\thefigure");
    // caption3.sty:1792: a new sub-type takes its parent's `\autoref` name, so `\autoref` to a
    // subfigure reads "Figure 1a" (hyperref_sty.rs `\lx@autorefnum@@`). caption3's empty
    // `\subfigurename` (:1791) is left out: here a defined name makes the `typerefnum` tag, " 1a".
    DefMacro!("\\subfigureautorefname", "\\figureautorefname");
    // A sub-type of caption's (`\caption@subtypelist`, caption3.sty:1788-1796): a later `\DeclareCaptionSubType`
    // modifies its numbering (caption_sty.rs).
    RawTeX!(r"\lx@caption@addsubtype{subfigure}");
  }
  // subcaption cannot be used with subfig (subcaption.sty:44-47, an error); a document that loads
  // both — or keeps subfig out by `\@namedef{ver@subfig.sty}`, which our loader does not honour (a
  // class's `\EmulatedPackage` marks packages whose bindings are its semantic layer; only a binding's
  // dependency scan does, DIVERGENCES #605) — means
  // subcaption's sub-labels: subfig's `labelformat=empty` package option dropped the
  // "(a)" of subcaption's `{subfigure}` captions (2605.20200).
  if package_loaded("subfig") {
    DefMacro!("\\fnum@subfigure", "\\lx@subcaption@fnum{subfigure}{\\thesubfigure}");
    DefMacro!("\\fnum@subtable", "\\lx@subcaption@fnum{subtable}{\\thesubtable}");
  }
  if !has_meaning(&T_CS!("\\c@subtable")) {
    NewCounter!("subtable",  "table",  idprefix => "st", idwithin => "table");
    DefMacro!("\\thesubtable",  "\\alph{subtable}");
    DefMacro!("\\fnum@subtable",  "\\lx@subcaption@fnum{subtable}{\\thesubtable}");
    DefMacro!("\\p@subtable", "\\thetable");
    DefMacro!("\\subtableautorefname", "\\tableautorefname");
    RawTeX!(r"\lx@caption@addsubtype{subtable}");
  }
  Let!("\\ext@subfigure", "\\ext@figure");
  Let!("\\ext@subtable",  "\\ext@table");
  // subcaption.sty:125-127 `\ForEachCaptionSubType{\subcaption@newminipage{#1}}`: an environment for each sub-type,
  // the declared ones and those `\DeclareCaptionSubType` declares after (caption3.sty:1798 `\caption@subtype@hook`).
  // `{subfigure}` and `{subtable}` are bound below.
  DefPrimitive!("\\lx@subcaption@newminipage{}", sub[(sub_type)] {
    let sub_type = sub_type.to_string();
    let sub_type = sub_type.trim();
    if !matches!(sub_type, "subfigure" | "subtable") && !has_meaning(&T_CS!(s!("\\{sub_type}"))) {
      define_sub_type_environment(sub_type)?;
    }
  });
  RawTeX!(r"\ForEachCaptionSubType{\lx@subcaption@newminipage{#1}}");

  // subcaption.sty:218-222 sets `font+=small` (`smaller` under `\captionsetup{font=small}`) for `\captionsetup[sub]`
  // only: the sub-captions are `\small`, the float's own caption keeps the kernel's size (sect09.rs `\fnum@font@float`
  // `\@empty`; pdflatex `\f@size` 9 in the sub-caption, 10 in the main one). Perl subcaption.sty.ltxml:34-35 makes
  // every float caption `\small` (KNOWN_PERL_ERRORS #1021; about 378,000 papers use subcaption and `\caption`). Guard
  // `perfect_kernel_batch78c::subcaption_main_caption_keeps_the_normal_size`.
  DefMacro!("\\fnum@font@subfigure",         "\\small");
  DefMacro!("\\fnum@font@subtable",          "\\small");
  DefMacro!("\\format@title@font@subfigure", "\\small");
  DefMacro!("\\format@title@font@subtable",  "\\small");

  // Perl: \format@title@subfigure and \format@title@subtable use " " separator (not ": ")
  DefMacro!(
    "\\format@title@subfigure{}",
    "\\lx@tag[][ ]{\\lx@fnum@@{subfigure}}#1"
  );
  DefMacro!(
    "\\format@title@subtable{}",
    "\\lx@tag[][ ]{\\lx@fnum@@{subtable}}#1"
  );

  // subcaption.sty:60-69 `{subcaptiongroup}`/`{subcaptiongroup*}`: `\setcaptionsubtype` for the group —
  // its captions and `\phantomcaption`s number the panels of the float, stepping the sub-type's counter
  // for the `\label` after them (`\caption@refstepcounter\@captype`, caption.sty:392-395), the main
  // counter stepped first, once per float, as caption's sub-type hook does (caption.sty:639-641). So
  // the group makes the sub-type `\@captype` (caption sets `\@subcaptype`, `\caption@@settype{sub}`,
  // :328; the kernel numbers by `\@captype`; its counter steps plainly, `lx@float@untyped`) and
  // pre-increments the float's counter (`preincrement_float_counter`) — no element, no float setup —
  // and at its end drops the panel values a caption stores for a sub-float element and records the
  // sub-type as the last float closed, as `after_float` does, so a later group or sub-float of the same
  // float does not step the counter again. Outside a float it is subcaption's error
  // (`\subcaption@OutsideFloat`, :53-55). Undefined, the group was an error and each `\phantomcaption`
  // stepped the figure counter: Figure 3 for 1, every later figure shifted (2605.01925; SHARED with
  // Perl, which has no binding). Guard `perfect_kernel_gemini::subcaptiongroup_numbers_the_panels`.
  RawTeX!(r"\newenvironment{subcaptiongroup}{\lx@subcaption@group{subcaptiongroup}\def\phantomcaption{\refstepcounter{\@captype}}}{\lx@subcaption@group@end}
\newenvironment{subcaptiongroup*}{\lx@subcaption@group{subcaptiongroup*}\def\phantomcaption{\refstepcounter{\@captype}}}{\lx@subcaption@group@end}");
  DefPrimitive!("\\lx@subcaption@group{}", sub[(env)] {
    let ctype = if has_meaning(&T_CS!("\\@captype")) {
      do_expand(Tokens!(T_CS!("\\@captype")))?.to_string()
    } else {
      String::new()
    };
    let ctype = ctype.trim();
    if ctype.is_empty() {
      let env = env.to_string();
      Error!("unexpected", env, s!("{env} outside float"));
    } else if !ctype.starts_with("sub") {
      let subtype = s!("sub{}", ctype);
      def_macro(T_CS!("\\@captype"), None, Tokens::new(ExplodeText!(&subtype)), None)?;
      assign_value("lx@float@untyped", subtype.clone(), Some(Scope::Local));
      assign_value("lx@subcaption@group", subtype.clone(), Some(Scope::Local));
      preincrement_float_counter(&subtype, ctype);
      // A sub-float inside the group is of the sub-type already (caption's `\caption@ifsubtype`,
      // caption.sty:325-331): it must not pre-increment the float's counter again.
      assign_value("LAST_FLOATTYPE", Stored::String(pin(&subtype)), Some(Scope::Global));
      return run_caption_subtype_hook();
    }
    Ok(Vec::<Digested>::new())
  });
  DefPrimitive!("\\lx@subcaption@group@end", {
    let subtype = lookup_string("lx@subcaption@group");
    if !subtype.is_empty() {
      for suffix in ["tags", "id", "inlist"] {
        remove_value(&s!("{subtype}_{suffix}"));
      }
      assign_value("LAST_FLOATTYPE", Stored::String(pin(&subtype)), Some(Scope::Global));
    }
  });

  // `\subcaption`'s sub-type (subcaption.sty:251 `\subcaption@newabbreviation\subcaption\caption`: `\caption` with
  // `\@captype` `sub<type>`), local to the box it is in. The first sub-caption of a float steps the float's counter
  // ahead of its own caption, as a `{subfigure}` does (`before_float`'s preincrement): pdflatex numbers a sub-caption
  // in a minipage "1a" before the figure's `\caption` (2011.13897). The minipage holding it is the sub-float
  // (`begin_caption_box`, OXIDIZED_DESIGN_DIVERGENCES #853).
  DefPrimitive!("\\lx@subcaption@type{}", sub[(ctype)] {
    let ctype = ctype.to_string();
    let subtype = s!("sub{ctype}");
    def_macro(T_CS!("\\@captype"), None, Tokens::new(ExplodeText!(&subtype)), None)?;
    if lookup_bool("lx@in@float") {
      preincrement_float_counter(&subtype, &ctype);
      assign_value("LAST_FLOATTYPE", Stored::String(pin(&subtype)), Some(Scope::Global));
    }
    run_caption_subtype_hook()
  });

  //======================================================================
  // \subcaption — Perl L47-56: if \@captype is defined, prepend "sub" (unless already
  // sub-prefixed) locally, then delegate to \caption.
  DefMacro!("\\subcaption OptionalMatch:* []{}", sub[(_star, opt, caption)] {
    let mut tokens = Vec::new();
    if has_meaning(&T_CS!("\\@captype")) {
      let ctype = do_expand(Tokens!(T_CS!("\\@captype")))?.to_string();
      let ctype = ctype.trim().to_string();
      if !ctype.is_empty() && !ctype.starts_with("sub") {
        tokens.push(T_CS!("\\lx@subcaption@type"));
        tokens.push(T_BEGIN!());
        tokens.extend(Explode!(ctype));
        tokens.push(T_END!());
      }
    }
    tokens.push(T_CS!("\\caption"));
    if let Some(o) = opt {
      tokens.push(T_OTHER!("["));
      tokens.extend(o.unlist());
      tokens.push(T_OTHER!("]"));
    }
    tokens.push(T_BEGIN!());
    tokens.extend(caption.unlist());
    tokens.push(T_END!());
    Ok(Tokens::new(tokens))
  });

  //======================================================================
  // Subfigure environments
  // Perl: beforeFloat('subfigure', preincrement => 'figure') / afterFloat
  //
  // EMULATE LaTeX's `\newenvironment` "already defined" guard. subcaption and
  // the (unsupported) subfigure package are officially INCOMPATIBLE: both want
  // to own `\subfigure`/`\subtable`. subfigure.sty binds them as
  // `\subfigure[][]{}` / `\subtable[][]{}` MACROS (self-contained, one
  // mandatory body); subcaption binds them as `{subfigure}[]{Dimension}` /
  // `{subtable}[]{Dimension}` ENVIRONMENTS. In real LaTeX, subcaption declares
  // these via `\newenvironment{subfigure}`, which REFUSES to redefine an
  // already-defined `\subfigure` (it raises "Command \subfigure already defined"
  // and keeps subfigure.sty's macro); our `DefEnvironment!` is unconditional
  // (like `\def`, not `\newenvironment`), so it used to CLOBBER the macro.
  // Then a `\subfigure[]{\includegraphics{...}}` (subfigure.sty's macro syntax)
  // reparsed as `\begin{subfigure}` with `{\includegraphics{...}}` read as the
  // `{Dimension}` (→ "Missing number", treated as zero) and the environment
  // opened with no matching `\end{subfigure}` in the source, leaking an
  // internal_vertical group that swallowed the rest of the document (figures,
  // sections, bibliography). Vendored Perl clobbers the same way and *times out*
  // on the witness — upstream candidate (KNOWN_PERL_ERRORS #48). So mirror the
  // `\newenvironment` guard: only bind these two envs when the colliding command
  // is not already defined, and Warn about the package conflict when it is.
  // (`{subfigure*}`/`{subtable*}`/`{subcaptionblock}` names don't collide with
  // subfigure.sty and stay unconditional.) Witness 2507.21938.
  let subfigure_predefined = has_meaning(&T_CS!("\\subfigure"));
  let subtable_predefined = has_meaning(&T_CS!("\\subtable"));
  if subfigure_predefined {
    // subcaption.sty:229-230 notes it at Info: its sub-type loop declares no `{subfigure}` for a
    // counter another package made.
    Info!("unexpected", "subcaption",
      "the counter `subfigure' was already defined by subfigure.sty, so subcaption's \
       {subfigure} environment is not installed; subfigure.sty's \\subfigure macro is kept");
  } else {
    DefEnvironment!("{subfigure}[][][]{SetlengthDimension}",
      "^<ltx:figure xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
        #tags\
        #body\
      </ltx:figure>",
      mode => "internal_vertical",
      properties => sub[args] { subcaption_width_props(args) },
      // The begin code opens a TeX group of its own: subcaption.sty:70-80 `\minipage` (latex.ltx:16310 `\vbox\bgroup`).
      tex_group => { TexGroup::Box },
      before_digest => { begin_subfloat("subfigure", "figure", false)?; },
      after_digest_begin => sub[whatsit] { begin_subfloat_body(whatsit) },
      after_digest => sub[whatsit] { after_float(whatsit); }
    );
    // The width its last argument states is the panel's (the panel grid rule, `declare_panel_width`).
    declare_panel_parbox_width("\\begin{subfigure}", 4);
  }

  // Perl L77: `{subfigure*}` passes double => 1, widening \hsize to
  // \textwidth for two-column spans (vs \columnwidth).
  DefEnvironment!("{subfigure*}[][][]{SetlengthDimension}",
    "^<ltx:figure xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
      #tags\
      #body\
    </ltx:figure>",
    mode => "internal_vertical",
    properties => sub[args] { subcaption_width_props(args) },
    // The begin code opens a TeX group of its own: subcaption.sty:70-80 `\minipage` (latex.ltx:16310 `\vbox\bgroup`).
    tex_group => { TexGroup::Box },
    before_digest => { begin_subfloat("subfigure", "figure", true)?; },
    after_digest_begin => sub[whatsit] { begin_subfloat_body(whatsit) },
    after_digest => sub[whatsit] { after_float(whatsit); }
  );
  declare_panel_parbox_width("\\begin{subfigure*}", 4);

  // subcaption v1.3+ added `{subcaptionblock}` as a sibling of `{subfigure}`
  // — same signature and semantics, just a more-generic name. Witness
  // 2306.17516 + 2 stage-2 papers (`undefined:{subcaptionblock}`).
  DefEnvironment!("{subcaptionblock}[][][]{SetlengthDimension}",
    "^<ltx:figure xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
      #tags\
      #body\
    </ltx:figure>",
    mode => "internal_vertical",
    properties => sub[args] { subcaption_width_props(args) },
    // The begin code opens a TeX group of its own: subcaption.sty:70-80 `\minipage` (latex.ltx:16310 `\vbox\bgroup`).
    tex_group => { TexGroup::Box },
    before_digest => { begin_subfloat("subfigure", "figure", false)?; },
    after_digest_begin => sub[whatsit] { begin_subfloat_body(whatsit) },
    after_digest => sub[whatsit] { after_float(whatsit); }
  );
  declare_panel_parbox_width("\\begin{subcaptionblock}", 4);
  DefEnvironment!("{subcaptionblock*}[][][]{SetlengthDimension}",
    "^<ltx:figure xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
      #tags\
      #body\
    </ltx:figure>",
    mode => "internal_vertical",
    properties => sub[args] { subcaption_width_props(args) },
    // The begin code opens a TeX group of its own: subcaption.sty:70-80 `\minipage` (latex.ltx:16310 `\vbox\bgroup`).
    tex_group => { TexGroup::Box },
    before_digest => { begin_subfloat("subfigure", "figure", true)?; },
    after_digest_begin => sub[whatsit] { begin_subfloat_body(whatsit) },
    after_digest => sub[whatsit] { after_float(whatsit); }
  );
  declare_panel_parbox_width("\\begin{subcaptionblock*}", 4);

  // Same `\newenvironment` guard for `\subtable` (subfigure.sty's `\subtable`
  // macro), for the same reason as `\subfigure` above.
  if subtable_predefined {
    Info!("unexpected", "subcaption",
      "the counter `subtable' was already defined by subfigure.sty, so subcaption's \
       {subtable} environment is not installed; subfigure.sty's \\subtable macro is kept");
  } else {
    DefEnvironment!("{subtable}[][][]{SetlengthDimension}",
      "^<ltx:table xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
        #tags\
        #body\
      </ltx:table>",
      mode => "internal_vertical",
      properties => sub[args] { subcaption_width_props(args) },
      // The begin code opens a TeX group of its own: subcaption.sty:70-80 `\minipage` (latex.ltx:16310 `\vbox\bgroup`).
      tex_group => { TexGroup::Box },
      before_digest => { begin_subfloat("subtable", "table", false)?; },
      after_digest_begin => sub[whatsit] { begin_subfloat_body(whatsit) },
      after_digest => sub[whatsit] { after_float(whatsit); }
    );
    declare_panel_parbox_width("\\begin{subtable}", 4);
  }

  // Perl L97: `{subtable*}` passes double => 1 (see {subfigure*} above).
  DefEnvironment!("{subtable*}[][][]{SetlengthDimension}",
    "^<ltx:table xml:id='#id' inlist='#inlist' ?#1(placement='#1')>\
      #tags\
      #body\
    </ltx:table>",
    mode => "internal_vertical",
    properties => sub[args] { subcaption_width_props(args) },
    // The begin code opens a TeX group of its own: subcaption.sty:70-80 `\minipage` (latex.ltx:16310 `\vbox\bgroup`).
    tex_group => { TexGroup::Box },
    before_digest => { begin_subfloat("subtable", "table", true)?; },
    after_digest_begin => sub[whatsit] { begin_subfloat_body(whatsit) },
    after_digest => sub[whatsit] { after_float(whatsit); }
  );
  declare_panel_parbox_width("\\begin{subtable*}", 4);

  //======================================================================
  // \subfloat — a sub-float with its caption. subcaption.sty:278-291 reads `[list][caption]{body}`
  // through `\subcaptionbox`: a lone optional is the caption (`\subcaptionbox{#1}`, no list entry),
  // two are `\subcaptionbox[{#1}]{#2}`; the sub-float follows `\@captype`, so a `\subfloat` in a
  // table is a subtable. Perl's `\subfloat[][]{}` (subcaption.sty.ltxml:104, witness 2111.00007)
  // read a lone optional as the list entry, so `\subfloat[Caption]{…}` came out uncaptioned (KPE
  // #323; fixture svg_subfloat_2563). Without an optional subcaption sets a `\phantomcaption`
  // (:293-300), as here (`\lx@subcaption@subfloat@phantom`; Perl printed an empty caption).
  // The line stands in for the box's natural width (Perl L102-103 `\columnwidth`, its line).
  // subcaption provides `\subfloat` only at `\begin{document}` (subcaption.sty:262-276
  // `\caption@AtBeginDocument{…\providecommand*\subfloat{\subcaption@subfloat}}`), so a preamble's own
  // `\newcommand{\subfloat}` (2511.09162) or subfig's stays; defined at load, the binding's took the author's away
  // (Perl subcaption.sty.ltxml:104 the same, KNOWN_PERL_ERRORS #965). Guard:
  // `perfect_kernel_batch73a::subcaption_subfloat_is_provided_at_begin_document`.
  DefMacro!("\\lx@subcaption@subfloat",
    "\\kernel@ifnextchar[\\lx@subcaption@subfloat@list\\lx@subcaption@subfloat@phantom");
  RawTeX!(r"\AtBeginDocument{\providecommand*\subfloat{\lx@subcaption@subfloat}}");
  DefMacro!("\\lx@subcaption@subfloat@list[]",
    "\\kernel@ifnextchar[{\\lx@subcaption@subfloat@caption{#1}}{\\lx@subcaption@subfloat@@{}{#1}}");
  DefMacro!("\\lx@subcaption@subfloat@caption{}[]", "\\lx@subcaption@subfloat@@{#1}{#2}");
  DefMacro!("\\lx@subcaption@subfloat@@{}{}{}", sub[(list, caption, body)] {
    subfloat_tokens(list, Some(caption), body)
  });
  // Without an optional, subcaption's `\subfloat` boxes the body with a `\phantomcaption`
  // (subcaption.sty:293-300): the sub-float is numbered and tagged, but prints no caption and
  // enters no list. `\subfloat[]{…}` (an empty caption) still prints its "(b)".
  DefMacro!("\\lx@subcaption@subfloat@phantom{}", sub[(body)] {
    subfloat_tokens(Tokens!(), None, body)
  });

  //======================================================================
  // \subcaptionbox — subcaption.sty:112-168 `\caption@ibox\setcaptionsubtype`: `*{caption}` or `[list]{caption}`, `[width][inner]{body}`
  // in a `\parbox` of its own, never the public `\subfigure`/`\subtable`, which an author may wrap around it
  // (2610.20675). The sub-float is that box (`\lx@subcaption@parbox`, `subfloat_minipage_width`); the star is
  // `\caption*`'s, which prints no label (`\caption@withoptargs`; 2312.00252, 1902.01922).
  DefMacro!("\\subcaptionbox",
    "\\expandafter\\@@subcaptionbox\\expandafter{\\@captype}"
  );
  DefPrimitive!("\\lx@subcaption@parbox", {
    assign_value("lx@subcaption@parbox", true, Some(Scope::Local));
  });
  DefMacro!("\\@@subcaptionbox{} OptionalMatch:* []{} Optional:0pt []{}",
    "\\begingroup\\lx@subcaption@parbox\\csname lx@subcaption@sub#1\\endcsname{#5}\
     #7\
     \\caption#2{#4}\
     \\if\\relax\\detokenize{#3}\\relax\\else\\lx@subcaption@addinlist{#3}\\fi\
     \\csname lx@subcaption@endsub#1\\endcsname\\endgroup"
  );
  for sub_type in ["subfigure", "subtable"] {
    keep_sub_type_box(sub_type);
  }

  //======================================================================
  // Perl L116-117: \lx@subcaption@addinlist — `^ inlist='#1'` floats from the CURRENT node
  // (the subfigure) to the first one that can take `inlist` (Document.pm:1080-1092). Setting
  // it on the node's parent instead renamed the enclosing figure's list, so every figure
  // holding a `\subfloat[entry]{…}` or `\subcaptionbox[entry]{…}{…}` left the List of Figures.
  DefConstructor!("\\lx@subcaption@addinlist{}", "^ inlist='#1'");

  //======================================================================
  // \subref — delegates to \ref
  DefMacro!("\\subref OptionalMatch:* Semiverbatim", "\\ref{#2}");

});

/// `{list}{caption}{body}` in a `sub<type>` environment. The type is `\@captype` less a leading
/// `sub` (inside a `{subfigure}` it is `subfigure`), as Perl's `\subcaption` resolves it (L50-53);
/// `figure` — Perl's only choice — outside a float, or when no `sub<type>` environment exists (a
/// `\newfloat` type). No `caption` is subcaption's phantom one (subcaption.sty:293-300): a
/// `\phantomcaption` where the caption would be.
fn subfloat_tokens(list: Tokens, caption: Option<Tokens>, body: Tokens) -> Result<Tokens> {
  let mut ctype = String::from("figure");
  if has_meaning(&T_CS!("\\@captype")) {
    let captype = do_expand(Tokens!(T_CS!("\\@captype")))?.to_string();
    let captype = captype.trim();
    let base = captype.strip_prefix("sub").unwrap_or(captype);
    if !base.is_empty()
      && (is_defined(&format!("\\sub{base}")) || is_defined(&format!("\\begin{{sub{base}}}")))
    {
      ctype = base.to_string();
    }
  }
  let env = Tokens!(T_BEGIN!(), Explode!(s!("sub{}", ctype)), T_END!());
  // The `{\columnwidth}` is the binding's, not a width the source states: subcaption's `\subfloat` boxes its body
  // at its natural width (subcaption.sty:293-300 `\sbox\subcaption@box`), so the panel grid rule keeps nothing of it
  // (`\lx@panel@unstated`; it made a `figure*`'s first `\subfloat` 0 wide against a two-column class's real column,
  // review rev78x finding 1: 2602.06569 S4.F1/F2, 1902.05392 S3.F3), and its body's widths are the float's: an `\hbox`
  // keeps every width register, so the box is the float's line and its `\textwidth` and `\columnwidth` are put back
  // (in a two-column `figure*` the column is no longer the line: OXIDIZED_DESIGN_DIVERGENCES #1329).
  let mut tokens = vec![
    T_CS!("\\begingroup"),
    T_CS!("\\lx@panel@unstated"),
    T_CS!("\\edef"),
    T_CS!("\\lx@subfloat@outer"),
    T_BEGIN!(),
    T_CS!("\\textwidth"),
    T_CS!("\\the"),
    T_CS!("\\textwidth"),
    T_CS!("\\columnwidth"),
    T_CS!("\\the"),
    T_CS!("\\columnwidth"),
    T_CS!("\\relax"),
    T_END!(),
    T_CS!("\\begin"),
  ];
  tokens.extend(env.clone().unlist());
  tokens.extend([
    T_BEGIN!(),
    T_CS!("\\linewidth"),
    T_END!(),
    T_CS!("\\lx@subfloat@outer"),
    T_CS!("\\lx@panel@stated"),
  ]);
  tokens.extend(body.unlist());
  match caption {
    Some(caption) => {
      tokens.extend([T_CS!("\\caption"), T_BEGIN!()]);
      tokens.extend(caption.unlist());
      tokens.push(T_END!());
    },
    None => tokens.push(T_CS!("\\phantomcaption")),
  }
  if !list.is_empty() {
    tokens.extend([T_CS!("\\lx@subcaption@addinlist"), T_BEGIN!()]);
    tokens.extend(list.unlist());
    tokens.push(T_END!());
  }
  tokens.push(T_CS!("\\end"));
  tokens.extend(env.unlist());
  tokens.push(T_CS!("\\endgroup"));
  Ok(Tokens::new(tokens))
}
