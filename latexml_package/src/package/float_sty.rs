use latexml_core::{common::cleaners::class_token, document::Document};

use super::wrapfig_sty;
use crate::{engine::latex_constructs_rust_only::defined_name, prelude::*};

LoadDefinitions!({
  // float.sty:24-27: the float type counter, which `\newfloat` doubles for each type (`\ftype@<type>`, :60-61); a
  // document may read it, `\edef\ftype@algorithm{\the\c@float@type}` (2605.14637)
  NewCounter!("float@type");
  RawTeX!(r"\@ifundefined{c@figure}{\setcounter{float@type}{1}}{\setcounter{float@type}{4}}");
  // Choose the current float style (plain, plaintop, boxed, ruled)
  DefMacro!("\\float@style", None, "plain");
  DefMacro!("\\floatstyle{}", "\\def\\float@style{#1}");
  // float.sty:37-52 `\restylefloat{type}`: the type's style (`\fst@<type>`) is the current one, and its captions are
  // float.sty's (`\@float@c@<type>` = `\float@caption`), which caption formats in that style (caption_sty.rs
  // `caption_setting`); starred, the kernel's `\@caption` (:38-39), which caption formats as any. The float's layout is
  // not restyled here. Perl's float.sty.ltxml:27 makes it a no-op, so a ruled float keeps the global caption format
  // (KNOWN_PERL_ERRORS #1139; 2106.08363, 2109.00138, 2008.11837).
  DefPrimitive!("\\restylefloat OptionalMatch:* {}", sub[(star, ftype)] {
    record_float_style(&defined_name(ftype)?.to_string(), &current_float_style(), star.is_none())?;
  });
  // \floatplacement{style}{placement} — ignore
  def_macro_noop("\\floatplacement{}{}")?;
  // float.sty:127-133 `\listof{<type>}{<title>}`: the list of the type's `\ext@<type>` (`\@starttoc`) headed `<title>`,
  // as the kernel's `\listoffigures` is (sect04.rs `\lx@kernel@listof`); an unknown type is float.sty's error (:31-33).
  // Perl's float.sty.ltxml:32 ignores it, the list lost (KNOWN_PERL_ERRORS #1404). algorithm.sty:97 `\listofalgorithms`.
  DefMacro!(
    "\\listof{}{}",
    r"\@ifundefined{ext@#1}{\PackageError{float}{Unknown float style `#1'}{\@eha}}{\lx@kernel@listof{\csname ext@#1\endcsname}{#2}}"
  );
  // \floatname{type}{name}. LaTeXML reimplements float.sty with its own
  // `\lx@name@<type>` internal (Perl float.sty.ltxml L36), but real float.sty
  // (L34) names it `\fname@<type>` — and documents poke at that real internal
  // directly (e.g. the popular `breakablealgorithm` recipe:
  // `\textbf{\fname@algorithm~\thealgorithm}`). Define BOTH so such recipes
  // compile instead of leaking a raw `\fname@algorithm`. Surpass over Perl,
  // which defines only `\lx@name@` and errors here. OXIDIZED_DESIGN #150,
  // KNOWN_PERL_ERRORS #107. Witness arXiv 2408.07803 (html_feedback #1998).
  DefMacro!(
    "\\floatname{}{}",
    "\\@namedef{lx@name@#1}{#2}\\@namedef{fname@#1}{#2}"
  );

  // `\float@endH` is what `\end<type>` means in an open `[H]` float (float.sty:79 `\let\end#1\float@endH`), so it ends
  // the float: by our own end of the type, kept apart from the name, as a paper's `\endtable` may call it (2611.13872).
  // With no float open it does nothing (2506.12112, 2506.15928, 2506.19294). `\float@end`, `\float@dblend` are stubs.
  RawTeX!(
    r"\let\lx@float@end@table\endtable\let\lx@float@end@figure\endfigure
\def\float@endH{\ifx\@captype\@undefined\else\csname lx@float@end@\@captype\endcsname\fi}"
  );
  def_macro_noop("\\float@end")?;
  def_macro_noop("\\float@dblend")?;

  // float.sty:54 `\newcommand\newfloat[3]{…}` is a macro, so code that patches it finds a body: scrhack's
  // floatbytocbasic.sty:40-75 `\let\deffloat\newfloat` then `\xpretocmd\deffloat{…}{}{\PackageError…}`
  // (2606.04906, 2606.11358: the failure branch's error, and floatbytocbasic.sty:73's own `\Messagebreak` typo in its help
  // text).
  // Perl's `\newfloat` is the primitive below (float.sty.ltxml:39), which etoolbox cannot patch.
  DefMacro!(
    "\\newfloat{}{}{}",
    "\\expandafter\\edef\\csname ftype@#1\\endcsname{\\value{float@type}}\\addtocounter{float@type}{\\value{float@type}}\
     \\@ifnextchar[{\\lx@float@newfloat{#1}{#2}{#3}}{\\lx@float@newfloat{#1}{#2}{#3}[]}"
  );
  // Perl: DefPrimitive('\newfloat{}{}{}[]', sub { ... })
  // Creates a new float environment with counter, title format, etc.
  DefPrimitive!("\\lx@float@newfloat{}{}{}[]", sub[(ftype, _placement, auxext, within)] {
    let ftype = defined_name(ftype)?.to_string();
    let auxext = auxext.to_string();
    let within = within.map(defined_name).transpose()?.map(|t| t.to_string()).unwrap_or_default();

    // Default the float's caption name to its type if not already set (real
    // float.sty L59: `\@ifundefined{fname@#1}{\floatname{#1}{#1}}`). We keep
    // LaTeXML's `\lx@name@<type>` internal AND the real float.sty `\fname@<type>`
    // (see \floatname above) so both our machinery and documents referencing
    // `\fname@<type>` resolve. float.sty only, not newfloat.
    for prefix in ["\\lx@name@", "\\fname@"] {
      let name_tok = T_CS!(s!("{prefix}{ftype}"));
      if !has_meaning(&name_tok) {
        def_macro(name_tok, None, Tokens::new(ExplodeText!(ftype)), None)?;
      }
    }

    // Get current float style for format@title
    let style = current_float_style();
    let isplain = style.starts_with("plain");
    // (float.sty:62 `\restylefloat{#1}`: the type's style, which caption formats its captions in)
    record_float_style(&ftype, &style, true)?;

    // \format@title@type{} (float.sty only, not newfloat)
    let format_cs = s!("\\format@title@{ftype}");
    let format_body = if isplain {
      s!("\\lx@tag[][: ]{{\\lx@fnum@@{{{ftype}}}}} #1")
    } else {
      s!("\\lx@tag[][ ]{{\\lx@fnum@@{{{ftype}}}}} #1")
    };
    let format_cs_tok = T_CS!(format_cs);
    let format_paramlist = parse_parameters("{}", &format_cs_tok, true)?;
    def_macro(format_cs_tok, format_paramlist,
      mouth::tokenize_internal(TeXString::assembled(format_body)), None)?;

    declare_float_counter(&ftype, &within)?;
    define_float_environment(&ftype, &auxext)?;
    // wrapfig.sty:265-301, loaded after float.sty: the type's `wrap<type>` environment is `\wrapfloat{<type>}`
    // (wrapfig_sty.rs `{wrapfloat}`; 2411.16612). wrapfig also hooks `\float@restyle` (:286-298), so a `\restylefloat`
    // after it makes `wrap<type>` for a type declared before; `\restylefloat` here (above) records the style only, so
    // that is not made (docs/SYNC_STATUS.md).
    if lookup_bool(wrapfig_sty::WRAPFIG_NEWFLOAT_WRAP) {
      let begin = mouth::tokenize_internal(TeXString::assembled(s!("\\begin{{wrapfloat}}{{{ftype}}}")));
      def_macro(T_CS!(s!("\\wrap{ftype}")), None, begin, None)?;
      def_macro(T_CS!(s!("\\endwrap{ftype}")), None, TokenizeInternal!(r"\end{wrapfloat}"), None)?;
    }
  });
});

/// float.sty's current float style (`\float@style`, `\floatstyle{…}`; `plain` when unset).
fn current_float_style() -> String {
  digest(T_CS!("\\float@style"))
    .map(|d| d.to_string().trim().to_string())
    .unwrap_or_else(|_| "plain".to_string())
}

/// Record the float style of float.sty type `ftype` as float.sty:40-42 does, `\fst@<type>` = `\fs@<style>`, which a
/// class may redefine (LIPIcs's `\renewcommand\fst@algorithm{\fs@ruled@notop}`), and whether its captions are
/// float.sty's (`float_caption`: `\@float@c@<type>` = `\float@caption`, not `\restylefloat*`'s `\@caption`), which
/// caption reads as caption.sty:856-868 `\@float@setevery` does: `\float@getstyle\float@style{<type>}` then
/// `\caption@setstyle*` of it (caption_sty.rs `float_style`). Witnesses 2106.08363, 2109.00138 (ruled algorithms in
/// caption's `ruled` style), 2008.11837 (LIPIcs's `\fst@algorithm`); Perl records no style (KNOWN_PERL_ERRORS #1139).
pub fn record_float_style(ftype: &str, style: &str, float_caption: bool) -> Result<()> {
  let ftype = ftype.trim();
  def_macro(
    T_CS!(s!("\\fst@{ftype}")),
    None,
    Tokens::new(vec![T_CS!(s!("\\fs@{}", style.trim()))]),
    None,
  )?;
  assign_value(
    &s!("float@style@{ftype}"),
    Stored::Bool(float_caption),
    Some(Scope::Global),
  );
  Ok(())
}

/// Set where the `algorithm` counter is the one algorithm2e's binding made, which algorithm2e itself calls `algocf`
/// (algorithm2e.sty:2474-2480): TeX has none of that name.
pub(crate) const ALGORITHM2E_COUNTER: &str = "algorithm@counter@is@algocf";

/// float.sty:66-73: the type's counter is made only where none exists (`\@ifundefined{c@#1}`). One that does keeps its
/// value, its `\the<type>` and its resets, whatever `[within]` says: `\newtheorem{algorithm}{Algorithm}[section]` before
/// algorithm.sty, "Algorithm 2.1" (2601.17318, 2601.01023). Perl always makes it anew (KNOWN_PERL_ERRORS #1575).
pub fn declare_float_counter(ftype: &str, within: &str) -> Result<()> {
  // float.sty:65-67 sets `\fnum@<type>` anew; ours is composed where none is defined, so a theorem's goes.
  let fnum_cs = T_CS!(s!("\\fnum@{ftype}"));
  if has_meaning(&fnum_cs) {
    Let!(fnum_cs, T_RELAX!());
  }
  let algorithm2es = ftype == "algorithm" && lookup_bool(ALGORITHM2E_COUNTER);
  if algorithm2es {
    AssignValue!(ALGORITHM2E_COUNTER => false, Some(Scope::Global));
    for unit in ["part", "chapter", "section", "subsection", "subsubsection"] {
      remove_from_counter_reset(ftype, unit)?;
    }
  } else if is_defined(&s!("\\c@{ftype}")) {
    if !within.is_empty() {
      Info!(
        "ignore",
        ftype,
        s!("Can't redefine counter variable for {ftype}.")
      );
    }
    return if has_meaning(&T_CS!(s!("\\the{ftype}@ID"))) {
      Ok(())
    } else {
      define_counter_ids(ftype, "", None)
    };
  }
  // (`\newtheorem{algorithm}[theorem]` made no counter: the float has its own from here, 1608.00540)
  assign_mapping::<Stored>("counter_for_type", ftype, None);
  new_counter(ftype, within, None)?;
  if !within.is_empty() {
    def_macro(
      T_CS!(s!("\\the{ftype}")),
      None,
      mouth::tokenize_internal(TeXString::assembled(s!(
        "\\the{within}.\\arabic{{{ftype}}}"
      ))),
      None,
    )?;
  }
  Ok(())
}

/// Shared helper: creates a float environment with formatting macros and DefEnvironmentI, for a type whose counter the
/// caller declared. Used by both float.sty \newfloat ([`declare_float_counter`]) and newfloat.sty
/// \DeclareFloatingEnvironment.
pub fn define_float_environment(ftype: &str, auxext: &str) -> Result<()> {
  // Get current float style. `\float@style` is only defined by float.sty;
  // newfloat.sty is independent of float.sty and Perl's newfloat.sty.ltxml
  // never reads `\float@style` (it hardcodes the default layout). To keep
  // the shared helper usable from both call sites without a spurious
  // `undefined:\float@style` error when newfloat is loaded alone, probe
  // the definition first and fall back to "plain" silently when absent.
  let style = if lookup_definition(&T_CS!("\\float@style"))?.is_some() {
    digest(T_CS!("\\float@style"))
      .map(|d| d.to_string())
      .unwrap_or_else(|_| "plain".to_string())
  } else {
    "plain".to_string()
  };

  // DefMacroI('\fnum@font@'.$type, ...)
  let isplain = style.starts_with("plain");
  let fnum_cs = s!("\\fnum@font@{ftype}");
  let fnum_body = if isplain { "\\rmfamily" } else { "\\bfseries" };
  def_macro(
    T_CS!(fnum_cs),
    None,
    mouth::tokenize_internal(fnum_body),
    None,
  )?;

  // DefMacroI('\ext@'.$type, ..., $auxext)
  let ext_cs = s!("\\ext@{ftype}");
  def_macro(T_CS!(ext_cs), None, Tokens::new(ExplodeText!(auxext)), None)?;

  // Create the float environment and starred variant
  // The type is the author's (`\newfloat{My Scheme}`): one clean token, or no class.
  let class = class_token("ltx_float_", ftype).unwrap_or_default();
  create_float_env(ftype, &class, &style)?;
  let starred_name = s!("{ftype}*");
  create_float_env(&starred_name, &class, &style)?;
  // (its end for `\float@endH`, float.sty above)
  Let!(
    T_CS!(s!("\\lx@float@end@{ftype}")),
    T_CS!(s!("\\end{ftype}"))
  );

  Ok(())
}

fn create_float_env(name: &str, class: &str, style: &str) -> Result<()> {
  use crate::engine::latex_constructs::{after_float, before_xfloat};

  let class_val = class.to_string();
  // Extract the base type for before_float (remove trailing *)
  let base_type = name.trim_end_matches('*').to_string();
  // Perl float.sty.ltxml L70: starred variant calls beforeFloat with
  // `double => 1` so \hsize gets \textwidth (spans both columns) rather
  // than \columnwidth (single column). The detect-by-name-suffix mirrors
  // the DefEnvironmentI("$type*", ...) branch in Perl's \newfloat.
  let is_double = name.ends_with('*');
  let style_str = style.to_string();

  let replacement: ReplacementClosure = Rc::new(
    move |document: &mut Document, args: &Vec<Option<Digested>>, props: &SymHashMap<Stored>| {
      let mut av: HashMap<String, String> = HashMap::default();
      if let Some(stored) = props.get("id") {
        av.insert("xml:id".into(), stored.to_string());
      }
      if let Some(stored) = props.get("inlist") {
        let inlist_str = stored.to_string();
        if !inlist_str.is_empty() {
          av.insert("inlist".into(), inlist_str);
        }
      }
      // ?#1(placement='#1') — placement from optional arg
      if let Some(Some(arg1)) = args.first() {
        let placement = arg1.to_string();
        if !placement.is_empty() {
          av.insert("placement".into(), placement);
        }
      }
      if !class_val.is_empty() {
        av.insert("class".into(), class_val.clone());
      }
      // `^^` float-up (Perl float.sty.ltxml:56 has none; KPE #190): a custom
      // float opened inside a Block container (quote, list item — bashful's
      // `program` floats) escapes to the enclosing `ltx:para`, as the kernel
      // floats do (sect09.rs). Guard:
      // `perfect_kernel_batch54::floats_escape_block_containers`.
      let savenode = document.float_to_element("ltx:float", true)?;
      document.open_element("ltx:float", Some(av), None)?;
      // #tags
      if let Some(stored) = props.get("tags") {
        let digested_opt: Option<Digested> = stored.into();
        if let Some(ref digested) = digested_opt {
          document.absorb(digested, None)?;
        }
      }
      // #body
      if let Some(stored) = props.get("body") {
        let digested_opt: Option<Digested> = stored.into();
        if let Some(ref digested) = digested_opt {
          document.absorb(digested, None)?;
        }
      }
      document.close_element("ltx:float")?;
      if let Some(sn) = savenode {
        document.set_node(&sn);
      }
      Ok(())
    },
  );

  let env_cs = T_CS!(s!("\\begin{{{name}}}"));
  let paramlist = parse_parameters("[]", &env_cs, true)?;

  let mut options = ConstructorOptions {
    mode: Some("internal_vertical".into()),
    // The begin code opens a TeX group of its own: float.sty:44 `\@float`
    // (latex.ltx:17479 `\color@vbox`), :85 `\vbox\bgroup` for `[H]`.
    tex_group: TexGroup::Box,
    ..Default::default()
  };

  // before_digest: beforeFloat($type [, double => 1])
  let bt = base_type;
  let before_closure: BeforeDigestClosure = Rc::new(move || {
    before_xfloat(&bt, is_double)?;
    Ok(Vec::new())
  });
  options.before_digest.push(before_closure);

  // after_digest: afterFloat($whatsit)
  let after_closure: DigestionClosure = Rc::new(move |whatsit: &mut Whatsit| {
    after_float(whatsit);
    Ok(Vec::new())
  });
  options.after_digest.push(after_closure);

  // after_construct: addFloatFrames
  let style_for_construct = style_str;
  let after_construct_closure: ConstructionClosure =
    Rc::new(move |document: &mut Document, _whatsit: &Whatsit| {
      add_float_frames(document, &style_for_construct)?;
      Ok(())
    });
  options.after_construct.push(after_construct_closure);

  options.properties = Rc::new(|_| Ok(stored_map!("layout" => "vertical")));

  def_environment(name.to_string(), paramlist, Some(replacement), options);
  Ok(())
}

/// Perl: addFloatFrames (float.sty.ltxml L76-85)
pub fn add_float_frames(document: &mut Document, style: &str) -> Result<()> {
  let caption_qname = pin!("ltx:caption");
  let toccaption_qname = pin!("ltx:toccaption");
  let tags_qname = pin!("ltx:tags");
  // The inner frame must land on the float's BODY element (listing/graphics/…),
  // never on its `<ltx:tags>` metadata sibling. Perl's filter only skips
  // caption/toccaption (float.sty.ltxml L82) — but a RefStepCounter'd float
  // emits `<tags>` as its FIRST child, and `<tags>` (LaTeXML-block.rnc:325,
  // `element tags { tag+ }`) carries NO attributes, so `framed` on it is
  // silently schema-dropped and no frame is ever drawn. Both engines lose the
  // box; skipping `<tags>` too puts the frame on the real body.
  // OXIDIZED_DESIGN #149 (surpass), KNOWN_PERL_ERRORS #106.
  let is_body = |qname| qname != caption_qname && qname != toccaption_qname && qname != tags_qname;
  let node = document.get_node();
  if let Some(float_node) = node.get_last_child() {
    // Frame styles: outer on the float, inner on the body. Ports Perl's
    // %float_outerframe / %float_innerframe (float.sty.ltxml L37-38) plus the
    // algorithm2e ruled family (top rule on the float, topbottom on the body).
    let (outer, inner): (Option<&str>, Option<&str>) = match style {
      "ruled" => (Some("top"), Some("topbottom")),
      "boxed" => (None, Some("rectangle")),
      _ => (None, None), // plain, plaintop — no framing
    };
    if let Some(outer) = outer {
      let mut float_mut = float_node.clone();
      document.set_attribute(&mut float_mut, "framed", outer)?;
    }
    if let Some(inner) = inner {
      for child in float_node.get_child_elements() {
        if is_body(document::get_node_qname(&child)) {
          let mut child_mut = child;
          document.set_attribute(&mut child_mut, "framed", inner)?;
          break;
        }
      }
    }
  }
  Ok(())
}

/// Move a float's `<ltx:caption>`/`<ltx:toccaption>` to BEFORE its body element, so
/// the caption renders at the TOP of the frame. algorithm2e's ruled family
/// (`ruled`/`algoruled`/`tworuled`/`plainruled`/`boxruled`) draws the caption at the
/// top: real algorithm2e.sty sets `\@algocf@capt@ruled`=`top` (L2530) /
/// `\@algocf@capt@boxruled`=`above` (L2540), and `\algocf@makethealgo` (L2589+) lays
/// the caption out before the body. LaTeXML emits the caption last (standard float
/// order = bottom), and so does Perl LaTeXML — so this is a surpass over Perl to match
/// the pdflatex golden. OXIDIZED_DESIGN #153. DOM order determines the XSLT render
/// position, so a pre-body caption renders above the listing. The float content model
/// (`LaTeXML-para.rnc:196`, `(tags? | … | Block.model | Caption.class)*`) is an
/// order-free choice, so the moved caption stays schema-valid.
pub fn reposition_caption_top(document: &mut Document) -> Result<()> {
  let caption_qname = pin!("ltx:caption");
  let toccaption_qname = pin!("ltx:toccaption");
  let tags_qname = pin!("ltx:tags");
  let node = document.get_node();
  let Some(float_node) = node.get_last_child() else {
    return Ok(());
  };
  let is_body = |qname| qname != caption_qname && qname != toccaption_qname && qname != tags_qname;
  // The first body element (the listing) is the reference point; captions move ahead
  // of it, preserving their relative order (toccaption then caption).
  let children = float_node.get_child_elements();
  let Some(mut body) = children
    .iter()
    .find(|c| is_body(document::get_node_qname(c)))
    .cloned()
  else {
    return Ok(());
  };
  for child in children {
    let qname = document::get_node_qname(&child);
    if qname == caption_qname || qname == toccaption_qname {
      let mut child_mut = child;
      body.add_prev_sibling(&mut child_mut)?;
    }
  }
  Ok(())
}
