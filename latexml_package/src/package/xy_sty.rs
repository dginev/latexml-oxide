use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  //======================================================================
  // Perl: xy.sty.ltxml (57 lines) + xy.tex.ltxml (153 lines)
  //======================================================================

  // xy-pic healthily expands 100M+ tokens (measured: math0402448 ~100M), far
  // above the default 20M cycle-guard floor — lift it so the healthy stream skips
  // the per-token loop-fingerprint cost. 20G token_limit stays the hard backstop;
  // reset per-conversion in initialize_gullet.
  raise_cycle_guard_activate(CYCLE_GUARD_ACTIVATE_GRAPHICS);

  // Register SVG document namespace for xy picture output
  model::register_document_namespace("svg", Some("http://www.w3.org/2000/svg"));

  // Step 1: Catcode management
  // Perl xy.sty.ltxml L19:
  //   DefMacro('\xystycatcode', sub { Explode(LookupCatcode('@')); });
  // Dynamically expands to the digit chars of `@`'s current catcode.
  DefMacro!("\\xystycatcode", sub[_args] {
    let cc = lookup_catcode('@')
      .map(|cc| cc as u8).unwrap_or(12);
    Tokens!(Explode!(s!("{}", cc)))
  });

  // Step 2: Load raw xy.tex (Perl: at_letter => 0).
  // Perl xy.sty.ltxml L21 explicitly sets `\catcode`\@=12` before
  // InputDefinitions('xy', type => 'tex'). xy.tex's L47 \xyreuncatcodes
  // captures `@`'s catcode so that subsequent invocations of \xyuncatcodes
  // (e.g. inside `\xyxy@@ix@`'s `\begingroup ... \xyuncatcodes ...
  // \afterassignment\endgroup\global\toks9=` sequence used during
  // `\CompileMatrices` re-input of `.xyc` files) restore the same value.
  // Without this pre-assign, our binding-load path enters xy.tex with
  // `@` = LETTER (from ambient binding-load context), so \xyuncatcodes
  // ends up restoring `@` to LETTER — but the .xyc compile body relies
  // on `\xycatcodes` having already set `@` = LETTER, and the local
  // group-pop expectation breaks.
  let saved_at_cc_before_xy = lookup_catcode('@');
  assign_catcode('@', Catcode::OTHER, Some(Scope::Global));
  InputDefinitions!("xy", noltxml => true, extension => Some(Cow::Borrowed("tex")), at_letter => false);
  if let Some(cc) = saved_at_cc_before_xy {
    assign_catcode('@', cc, Some(Scope::Global));
  }

  //======================================================================
  // Step 3: xy.tex.ltxml overlay (Perl L26-151)
  //======================================================================

  // NOTE: `\CompileMatrices` is neutralized in the `\xyoption` handler
  // below, right after the matrix feature (xymatrix.tex) loads — that's
  // where it is defined, so a no-op here (before option processing) would
  // be clobbered. See the comment there.

  // Redefine \xyoption to filter incompatible drivers (Perl L27-50).
  //
  // IDEMPOTENCY GUARD: with the xypic.tex / xypic.sty split, the xy overlay
  // can load TWICE — once via `\input xypic` (xypic_tex →
  // InputDefinitions('xy','tex'), which does NOT mark the xy package loaded)
  // and again via the document's own `\usepackage[all]{xy}` (which re-runs
  // this whole binding to process its `[all]` options). Re-running
  // `Let('\lx@xy@xyoption@orig','\xyoption')` on the second pass would capture
  // the ALREADY-redefined `\xyoption`, making `\lx@xy@xyoption@orig`
  // self-referential and looping any later `\xyoption{<unknown>}` fallthrough.
  // Guard exactly like the `\lx@xy@original` block below, so the overlay's CS
  // rebinds happen once (Perl loads xy.tex.ltxml once; only xy.sty.ltxml's
  // ProcessOptions re-runs to digest options). Witness 2011.01105.
  if !is_defined("\\lx@xy@xyoption@orig") {
  Let!("\\lx@xy@xyoption@orig", "\\xyoption");
  DefMacro!("\\xyoption{}", sub[(option)] {
    let option_s = option.to_string();
    let other_drivers = [
      "16textures", "17oztex", "dvidrv", "dvips", "dvitops",
      "oztex", "pdf", "textures", "dvi",
    ];
    let unsupported = ["barr", "movie", "necula", "smart"];
    if other_drivers.contains(&option_s.as_str()) {
      Info!("xy", "ignored", s!("Ignoring xy driver {} (using latexml)", option_s));
      return Ok(Tokens!());
    }
    if unsupported.contains(&option_s.as_str()) {
      Warn!("xy", "unsupported",
        s!("The xy extension/feature {} may not be supported", option_s));
    }
    let cache_key = s!("loaded_xyoption_{}", option_s);
    if lookup_bool(&cache_key) {
      return Ok(Tokens!());
    }
    assign_value(&cache_key, true, Some(Scope::Global));
    // Special case: "latexml" driver — load our Rust xylatexml overlay directly
    // since the file xylatexml.tex doesn't exist on disk (it's compiled into the binary).
    if option_s == "latexml" {
      xylatexml_tex::load_definitions()?;
      return Ok(Tokens!());
    }
    // Special case: "all" — xyall.tex `\xyrequire`s every xy feature
    // (curve, frame, cmtip, line, rotate, color, matrix, arrow, graph).
    // Forwarding through `\lx@xy@xyoption@orig` does NOT actually
    // \input the per-feature xy<name>.tex file in our pipeline
    // (the `\xyinputorelse@` chain in xy.tex evaluates strangely
    // without raw-TeX `\openin`), leaving things like `\xygraph`
    // undefined. Directly load the per-feature files via
    // `InputDefinitions` here. Witness 2311.05789
    // (`\usepackage[all,tips]{xy}` + `\xygraph` → Error:undefined:\xygraph).
    // Special case: known xy feature names — directly `\input` the
    // feature file via input_definitions. `\lx@xy@xyoption@orig`'s
    // `\xyinputorelse@` chain in xy.tex evaluates strangely in our
    // pipeline (it relies on raw-TeX `\openin`/`\closein` to
    // probe and \input, which the binding's input path doesn't fully
    // honor), so features like `\xygraph` end up undefined despite
    // `\usepackage[all,tips]{xy}`. Witness 2311.05789.
    let mark_xy_feature_loaded = |feature: &str| -> Result<()> {
      let tex = format!(
        r"\def\xyoption@@{{{feature}}}\edef\xyoption@@{{\codeof\xyoption@@}}%
\expandafter\let\expandafter\next@\csname xy\xyoption@@ version\endcsname
\expandafter\let\csname xy\xyoption@@ loaded\endcsname=\next@
\runxywith@"
      );
      // Perl's `\xyoption` (xy.tex.ltxml:32-49) is a macro whose loading is read in place, mid-paragraph too: these
      // marks are digested (`Digest`), not `RawTeX`, which ends the paragraph (Package.pm:996).
      let _ = Digest!(TokenizeInternal!(TeXString::assembled(tex)));
      if feature == "curve" {
        let _ = Digest!(TokenizeInternal!(concat!(
          r"\let\curve@check=\relax",
          r"\def\curve{\@ifnextchar\bgroup{\lx@xy@curve@arg}{}}",
          r"\def\lx@xy@curve@arg#1{}",
        )));
      }
      Ok(())
    };
    let feature_files: &[&str] = match option_s.as_str() {
      "all" => &["curve","frame","cmtip","line","rotate","color","matrix","arrow","graph"],
      "graph" | "matrix" | "arrow" | "curve" | "frame" | "cmtip"
        | "line" | "rotate" | "color" | "tips" => {
        let single = option_s.as_str();
        let n = s!("xy{}", single);
        let _ = input_definitions(&n, InputDefinitionOptions {
          extension: Some(::std::borrow::Cow::Borrowed("tex")),
          noltxml: true,
          ..Default::default()
        });
        // The matrix feature (xymatrix.tex L91) defines `\CompileMatrices`
        // as `\let\xymatrix=\xymatrixcompile`, which routes matrices through
        // the `.xyc` disk-cache compile/re-input cycle — a TeX-runtime speed
        // optimization that produces identical output but blows our RSS past
        // the budget (unbounded `\global\toks9=` accumulation; math0203082).
        // Neutralize it the moment the feature loads so a document-preamble
        // `\CompileMatrices` (which runs before \begin{document}, too early
        // for at_begin_document) is a no-op and matrices render directly.
        if single == "matrix" {
          def_macro_noop("\\CompileMatrices")?;
        }
        mark_xy_feature_loaded(single)?;
        // The frame feature's driver support needs curves: under pdflatex the pdf driver's frame file does
        // `\xyrequire{curve}` (xypdf-fr.tex:60), so `\usepackage{xypic}` (xyv2.tex:154 `\xyrequire{frame}`)
        // has curved arrows `\ar@/^/[r]` and their `\crvi` (xycurve.tex:69, xyarrow.tex:517-519). Our latexml
        // driver supports frames in its place (xylatexml_tex.rs `\xyaddsupport{frame}`), so it requires curve
        // the same way. Witnesses 2604.10154, 1207.7025, 2004.14742.
        if single == "frame" {
          return Ok(Tokens!(T_CS!("\\xyrequire"), T_BEGIN!(), Explode!("curve"), T_END!()));
        }
        return Ok(Tokens!());
      },
      _ => &[][..],
    };
    if !feature_files.is_empty() {
      let loads_matrix = feature_files.contains(&"matrix");
      for name in feature_files {
        let n = s!("xy{}", name);
        let _ = input_definitions(&n, InputDefinitionOptions {
          extension: Some(::std::borrow::Cow::Borrowed("tex")),
          noltxml: true,
          ..Default::default()
        });
        mark_xy_feature_loaded(name)?;
      }
      if loads_matrix {
        // See note above: neutralize `\CompileMatrices` after xymatrix.tex.
        def_macro_noop("\\CompileMatrices")?;
      }
      return Ok(Tokens!());
    }
    Ok(Tokens!(T_CS!("\\lx@xy@xyoption@orig"), T_BEGIN!(), option, T_END!()))
  });
  } // end idempotency guard: \xyoption redefinition runs once per overlay

  // At BeginDocument, also load xygraph.tex defensively if not already
  // loaded — papers that use `\xygraph{...}` may have come in via
  // `\usepackage[all,tips]{xy}` whose `\DeclareOption*` chain doesn't
  // reliably reach `\xyoption{all}` in our binding's option pipeline.
  // Witness 2311.05789.
  //
  // BUT only load if the user hasn't already defined `\graph`
  // themselves — xygraph.tex L29 defines `\graph` as xy's diagram-
  // node macro and would OVERWRITE a user's
  // `\newcommand{\graph}{\mathcal{G}}` for graph-theory notation,
  // turning subsequent `$\graph(A)$` math into xy-diagram parsing
  // which trips text-mode `_` cascades. Witness 2308.07722
  // (paper uses `\newcommand{\graph}{\mathcal{G}}` after
  // `\usepackage{xy}` without graph option).
  at_begin_document(TokenizeInternal!(
    r"\@ifundefined{xygraph}{\@ifundefined{graph}{\xyoption{graph}}{}}{}"
  ))?;

  // \xywarning@, \xyerror@ (Perl L53-54)
  DefPrimitive!("\\xywarning@ {}", sub[(msg)] {
    Info!("xy", "warning", msg.to_string());
  });
  DefPrimitive!("\\xyerror@ {}{}", sub[(msg, _detail)] {
    Info!("xy", "error", msg.to_string());
  });

  // Perl L59: defers \xyoption{latexml} to \AtBeginDocument.
  // The @ catcode fix (removing assign_catcode('@', OTHER) before xy.tex) means
  // xyline.tex's \xydef@ definitions now work correctly. The early
  // xylatexml_tex::load_definitions() call was removed because it triggers
  // \xyprovide{latexml} and \newdriver{...} from xylatexml_tex's raw_tex block,
  // which sets up xy's driver mechanism incorrectly (our Rust override for
  // \xyoption{latexml} never sets \csname xylatexml loaded\endcsname, so
  // \xywithoption{latexml}{...} defers \selectdriver@{latexml} indefinitely,
  // causing massive token expansion during ProcessOptions). Fix: keep only
  // \AtBeginDocument for the full initialization, matching the Perl flow.
  at_begin_document(TokenizeInternal!(r"\xyoption{latexml}"))?;

  // xy font primitives: do NOT pre-define these as empty macros!
  // xy.tex's \xyfont@ mechanism checks \ifx#1\undefined and only loads the font
  // if it's undefined. Pre-defining them as empty macros makes the check fail,
  // leaving them as expandable macros (not font tokens). This breaks \fontdimen
  // usage because the number scanner expands them to empty and reads past.

  // \lx@xy@capturerange — capture coordinate range (Perl L143-146)
  DefPrimitive!("\\lx@xy@capturerange", {
    let mut dims = String::new();
    for reg in ["\\X@min", "\\Y@min", "\\X@max", "\\Y@max"] {
      match lookup_register(reg, Vec::new()) { Ok(Some(val)) => {
        let sp = match val {
          RegisterValue::Dimension(d) => d.value_of(),
          RegisterValue::Number(n) => n.value_of(),
          _ => 0,
        };
        if !dims.is_empty() { dims.push(','); }
        dims.push_str(&sp.to_string());
      } _ => {
        if !dims.is_empty() { dims.push(','); }
        dims.push('0');
      }}
    }
    assign_value("saved_xy_range", Stored::String(pin(&dims)), Some(Scope::Global));
  });

  // Helper: read saved_xy_range as pixel values
  // Returns (x0, y0, x1, y1) in px
  // fn xy_range_px() -> (f64, f64, f64, f64) — inline at use sites

  // \lx@xy@svg — top-level xy picture SVG (Perl L95-141)
  // Perl uses a `properties` callback (digestion time) to capture saved_xy_range,
  // then the constructor body (construction time) reads from %props.
  // We replicate this with after_digest to snapshot the range at digest time.
  DefConstructor!("\\lx@xy@svg Digested",
    sub[document, args, props] {
      // All values pre-computed at digest time via properties callback
      let get_s = |k: &str| -> String {
        match props.get(k) { Some(Stored::String(s)) => to_string(*s), _ => String::new() }
      };
      let pxwidth = get_s("pxwidth");
      let pxheight = get_s("pxheight");
      // Perl L101-104: width and height in em; in root em of the viewBox's px here, as pgf's
      // (`pgfsys_latexml_def::root_em_svg`).
      let px = |key: &str| get_s(key).parse::<f64>().unwrap_or(0.0);
      let root_em = pgfsys_latexml_def::root_em_svg(document, px("pxwidth"), px("pxheight"), px("pxshift"));
      let pic_attrs = string_map!("width" => pxwidth, "height" => pxheight);
      document.open_element("ltx:picture", Some(pic_attrs), None)?;

      let [width, height, style] = root_em.unwrap_or_else(|| [pxwidth.clone(), pxheight.clone(), get_s("style")]);
      let mut svg_attrs = string_map!(
        "version" => "1.1", "overflow" => "visible",
        "width" => width, "height" => height,
        "viewBox" => get_s("viewBox")
      );
      if !style.is_empty() { svg_attrs.insert(String::from("style"), style); }
      document.open_element("svg:svg", Some(svg_attrs), None)?;

      let g_attrs = string_map!("transform" => get_s("transform"));
      document.open_element("svg:g", Some(g_attrs), None)?;

      if let Some(Some(content)) = args.first() {
        document.absorb(content, None)?;
      }
      document.close_element("svg:g")?;
      document.close_element("svg:svg")?;
      document.close_element("ltx:picture")?;
    },
    // Perl: properties => sub { ... } — capture AND compute all values at digest time
    after_digest => sub[whatsit] {
      let range_str = lookup_string("saved_xy_range");
      let dpi_val = lookup_int("DPI");
      let dpi = if dpi_val > 0 { dpi_val as f64 } else { 100.0 };
      let dims: Vec<f64> = range_str.split(',')
        .filter_map(|s| s.trim().parse::<i64>().ok())
        .map(|v| (v as f64 / 65536.0) * (dpi / 72.27))
        .collect();
      let (x0, y0, x1, y1) = (
        dims.first().copied().unwrap_or(0.0),
        dims.get(1).copied().unwrap_or(0.0),
        dims.get(2).copied().unwrap_or(0.0),
        dims.get(3).copied().unwrap_or(0.0),
      );
      let mut w = x1 - x0;
      let mut h = y1 - y0;
      let (x0f, y0f) = if w < 0.0 { w = 0.0; (0.0f64, y0) } else { (x0, y0) };
      let y0f = if h < 0.0 { h = 0.0; 0.0 } else { y0f };
      let x = -x0f;
      let y = y1 - y0f;
      let minx = x;
      let miny = -y0f;
      let pxwidth = if w > 1.0 { w } else { 1.0 };
      let pxheight = if h > 1.0 { h } else { 1.0 };
      whatsit.set_property("pxwidth", Stored::from(s!("{:.2}", pxwidth)));
      whatsit.set_property("pxheight", Stored::from(s!("{:.2}", pxheight)));
      whatsit.set_property("viewBox", Stored::from(
        s!("{:.2} {:.2} {:.2} {:.2}", minx, miny, pxwidth, pxheight)));
      whatsit.set_property("transform", Stored::from(
        s!("matrix(1 0 0 -1 {} {})", x, y)));
      if miny != 0.0 {
        whatsit.set_property("style", Stored::from(
          s!("vertical-align:{}px", -miny)));
      }
      // The baseline shift's px, for the svg's root em (`pgfsys_latexml_def::root_em_svg`).
      whatsit.set_property("pxshift", Stored::from(s!("{}", -miny)));
    }
  );

  // \lx@xy@svgnested — nested xy picture (Perl L79-93)
  DefConstructor!("\\lx@xy@svgnested Digested",
    sub[document, args, props] {
      let transform = match props.get("transform") {
        Some(Stored::String(s)) => to_string(*s),
        _ => String::from("matrix(1 0 0 1 0 0)"),
      };
      let g_attrs = string_map!("transform" => transform);
      if xylatexml_tex::svg_insertion_hopeless(document, "svg:g") {
        // Orphaned nested xy picture (outer \xy wrapper aborted) — skip,
        // see xylatexml_tex::svg_empty_element for witness/rationale.
      } else {
        document.open_element("svg:g", Some(g_attrs), None)?;
        if let Some(Some(content)) = args.first() {
          document.absorb(content, None)?;
        }
        document.close_element("svg:g")?;
      }
    },
    after_digest => sub[whatsit] {
      let range_str = lookup_string("saved_xy_range");
      let dpi_val = lookup_int("DPI");
      let dpi = if dpi_val > 0 { dpi_val as f64 } else { 100.0 };
      let dims: Vec<f64> = range_str.split(',')
        .filter_map(|s| s.trim().parse::<i64>().ok())
        .map(|v| (v as f64 / 65536.0) * (dpi / 72.27))
        .collect();
      let (x0, y0, _x1, y1) = (
        dims.first().copied().unwrap_or(0.0),
        dims.get(1).copied().unwrap_or(0.0),
        dims.get(2).copied().unwrap_or(0.0),
        dims.get(3).copied().unwrap_or(0.0),
      );
      let h = y1 - y0;
      let x_px = if x0 > 0.0 { x0 } else { 0.0 };
      let in_math = lookup_bool_sym(pin!("IN_MATH"));
      let y_px = if in_math { -(h / 2.0) } else { 0.0 };
      whatsit.set_property("transform", Stored::from(
        s!("matrix(1 0 0 1 {} {})", x_px, y_px)));
    }
  );

  // Save original \xy/\endxy, redefine to wrap with SVG (Perl L148-151).
  //
  // GUARD against double-application. This binding can be entered more
  // than once: `\usepackage{xypic}` → xypic_sty → RequirePackage("xy")
  // runs it once (capturing the REAL xypic `\xy` into `\lx@xy@original`,
  // then installing the SVG wrapper as `\xy`). But the real xy.tex,
  // raw-loaded above, itself issues a `\input xy.tex` (its own re-input
  // guard is bypassed because our `\input` resolves "xy.tex" to the
  // `("xy","tex")` Rust binding = this file). On that second entry,
  // `\xy` is ALREADY the wrapper, so an unguarded
  // `Let('\lx@xy@original','\xy')` would capture the wrapper — making
  // `\lx@xy@original` self-recursive (`…\fi\lx@xy@original`) and, since
  // the real xy processing that sets `\xy@`≠`\xyinitial@` never runs,
  // `\inxy@` always reports "not nested" → every internal `\xy` re-enters
  // `\lx@xy@svg` UNBOUNDEDLY → `Fatal:Stomach:Recursion`. Perl's
  // xy.tex.ltxml overlay is applied exactly once (idempotent package
  // load); mirror that by only installing the wrapper when
  // `\lx@xy@original` is not yet defined. Witness 2009.05542 (`\xymatrix`
  // in an equation: FATAL → clean, matching Perl's 0-error output).
  if !is_defined("\\lx@xy@original") {
    Let!("\\lx@xy@original", "\\xy");
    Let!("\\end@lx@xy@original", "\\endxy");
    // (opening with `\relax`, as `\endxy` does: at an `\xymatrix` cell head the alignment's peek stops there and the
    // conditional runs inside the cell; expanded by the peek, its conditional was lost before its `\else` — 1109.4916,
    // 1611.07444, conditional-limit Fatals)
    DefMacro!("\\xy", "\\relax\\if\\inxy@\\lx@xy@svgnested\\else\\lx@xy@svg\\fi\\lx@xy@original");
    DefMacro!("\\endxy", "\\relax\\lx@xy@capturerange\\end@lx@xy@original");
  }

  //======================================================================
  // Step 4
  RequirePackage!("ifpdf");
  // Pre-load amstext to provide `\text{...}` for in-math text. Perl's
  // xy chain ends up with `\text` defined via xyv2.tex's
  // `\def\text{\relax\textC}` (raw-loaded by Perl's xypic.tex.ltxml
  // chain). Rust's xy.tex raw-load doesn't reach xyv2.tex with the
  // same definition, leaving `\text` undefined for papers that use
  // it inside math (witness: math0211451 `\text{deg}` in math).
  // amstext provides a clean DefConstructor path. This is a
  // pragmatic Rust-side bridge; not a Perl divergence since amstext
  // is part of the standard math chain Perl effectively reaches. xy.sty loads no amstext, so it counts as not loaded
  // (`amsmath_sty::require_ams_package_beyond_original`).
  amsmath_sty::require_ams_package_beyond_original("amstext")?;

  //======================================================================
  // Step 5: DeclareOption (Perl xy.sty.ltxml L27-53)
  DeclareOption!("cmactex", "\\xyoption{dvips}");
  DeclareOption!("dvips", "\\xyoption{dvips}");
  DeclareOption!("dvitops", "\\xyoption{dvitops}");
  DeclareOption!("emtex", "\\xyoption{emtex}");
  DeclareOption!("ln", "\\xyoption{ln}");
  DeclareOption!("oztex", "\\xyoption{oztex}");
  DeclareOption!("textures", "\\xyoption{textures}");
  DeclareOption!("xdvi", "\\xyoption{xdvi}");
  DeclareOption!("pdftex", "\\xyoption{pdf}");
  DeclareOption!("dvipdfm", "\\xyoption{pdf}");
  DeclareOption!("dvipdfmx", "\\xyoption{pdf}");
  DeclareOption!("colour", "\\xyoption{color}");
  DeclareOption!("cmtip", "\\xyoption{cmtip}\\UseComputerModernTips");
  DeclareOption!("10pt", "\\xywithoption{tips}{\\def\\tipsize@@{10}}");
  DeclareOption!("11pt", "\\xywithoption{tips}{\\def\\tipsize@@{11}}");
  DeclareOption!("12pt", "\\xywithoption{tips}{\\def\\tipsize@@{12}}");
  DeclareOption!("all", "\\xyoption{all}");
  DeclareOption!("curve", "\\xyoption{curve}");
  DeclareOption!("arrow", "\\xyoption{arrow}");
  DeclareOption!("matrix", "\\xyoption{matrix}");
  DeclareOption!("frame", "\\xyoption{frame}");
  DeclareOption!("graph", "\\xyoption{graph}");
  DeclareOption!("tips", "\\xyoption{tips}");
  DeclareOption!("line", "\\xyoption{line}");
  DeclareOption!("rotate", "\\xyoption{rotate}");
  DeclareOption!("color", "\\xyoption{color}");

  // Catch-all: DeclareOption(undef, ...)
  // Perl: DeclareOption(undef, '\edef\next{\noexpand\xyoption{\CurrentOption}}\next');
  DeclareOption!(None, {
    // `untex_string()`, NOT `to_string()`: `\\CurrentOption` expands to `Tokens`,
    // and flattening those with `Display` welds a control word onto the letter
    // that follows it. See `TeXString`.
    let current_option = do_expand(T_CS!("\\CurrentOption"))?.untex_string();
    unread(Tokenize!(TeXString::assembled(s!(
      "\\xyoption{{{}}}",
      current_option.as_str()
    ))));
  });

  //======================================================================
  // Step 6
  ProcessOptions!();

  //======================================================================
  // Step 7: Defensive stub for `\xymatrix` when bare `\usepackage{xy}`
  // (no [matrix,arrow] options) leaves `xymatrix.tex` unloaded. Without
  // a stub, papers using `\xymatrix@1{a & b \\ c & d}` (e.g.
  // arXiv:1409.7007) cascade 100+ "Stray alignment '&'" errors as the
  // unguarded body is parsed in math mode. The stub uses TeX's `#{`
  // implicit-brace-stop pattern to read xy-pic's `@<modifier>` prefix
  // tokens (`@1`, `@C=10pt`, `@R=2cm`, etc.) up to the brace, then
  // swallows the brace-balanced body. The diagram is dropped — but
  // the cascade is gone, matching latexml's general philosophy of
  // "drop unsupported package content rather than fail conversion".
  //
  // Gated by `\@ifundefined{xymatrix}` so it only fires when xy.tex's
  // option pipeline didn't auto-load matrix/arrow features.
  RawTeX!(r"\@ifundefined{xymatrix}{%
    \def\xymatrix#1#{\lx@xy@stub@xymatrix@body}%
    \def\lx@xy@stub@xymatrix@body#1{}%
  }{}");

  // Step 8: Defensive stubs for xy2cell.tex's `\UseTwocells` /
  // `\UseHalfTwocells` / `\UseCompositeMaps` / `\UseAllTwocells`.
  // Papers using `\input xy \xyoption{all} \usepackage[all,2cell]{xy}
  // \UseAllTwocells` bypass our ProcessOptions (xy.tex already-loaded
  // by \input), so \xyoption{2cell} never fires and xy2cell.tex never
  // loads. The morphism semantics (definesupermorphism for twocell,
  // halftwocell, compositemap) need the full xy machinery — but at
  // least preventing the undefined-CS error lets the paper render
  // (sans 2cell-specific diagrams). Witness 2305.08678.
  RawTeX!(r"\@ifundefined{UseAllTwocells}{%
    \def\UseTwocells{}%
    \def\UseHalfTwocells{}%
    \def\UseCompositeMaps{}%
    \def\UseAllTwocells{}%
  }{}");
});
