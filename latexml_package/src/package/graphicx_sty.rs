// Perl: `use LaTeXML::Util::Image;` (graphicx.sty.ltxml L17).
// image_candidates / image_graphicx_sizer now live in latexml_core::util::image.
pub use latexml_core::util::image::{
  image_candidates, image_graphicx_sizer, natural_display_size_pt_under,
};

use crate::{
  package::standalone_sty::{top_level_items, unbraced},
  prelude::*,
};

mod sizes;

LoadDefinitions!({
  // graphicx.sty provides alternative argument syntax for graphics inclusion.
  // (See LaTeXML::Post::Graphics for suggested postprocessing)

  // Real TL graphicx.sty L31: `\RequirePackage{keyval,graphics}` —
  // keyval FIRST so `\define@key`, `\setkeys` are available before
  // graphics.sty's body. Perl's `graphicx.sty.ltxml` L22 only requires
  // `graphics` (relying on Perl's keyval binding being preloaded by
  // some other path), but Rust's graphics_sty.rs doesn't require keyval
  // either. Downstream `\RequirePackage{graphbox}` (which raw-loads and
  // calls `\define@key`) then errors with `\define@key` undefined
  // because keyval never loaded — graphics.sty's hand-port handles its
  // own keyvals via `DefKeyVal!`/`DefParameterType!` Rust-side, but raw-
  // loaded sibling sty files that call `\define@key` directly need the
  // real CS. Witness: arXiv:2504.13697 (IEEEtran + graphbox).
  //
  // GUARD: only do this when the LaTeX kernel is already initialized
  // (proxy: `\@onefilewithoptions` defined). Without the guard, old
  // LaTeX 2.09 papers (e.g. astro-ph9501095 with `\input psfig` BEFORE
  // `\documentstyle`) trigger graphicx via ar5iv preload BEFORE LaTeX.pool
  // loads, and the keyval raw-load tries to use kernel hooks that aren't
  // ready yet (`Extra \PopDefaultHookLabel` + `\@nil` undefined errors).
  if lookup_definition(&T_CS!("\\@onefilewithoptions"))?.is_some() {
    RequirePackage!("keyval");
  }
  RequirePackage!("graphics");

  // graphicx.sty L137: the boolean-key dispatcher raw packages call
  // directly (hvfloat.sty L411 `\Gin@boolkey{true}{iso}`; sweep-11 cluster
  // of 34 docs). Empty/`\relax` first arg means "true", per the real
  // definition. The `\ifGin@*` newifs it drives live in graphics_sty.rs.
  // Guard: cluster_package_guards::graphicx_internals.
  RawTeX!(r"\def\Gin@boolkey#1#2{\csname Gin@#2\ifx\relax#1\relax true\else#1\fi\endcsname}");

  // Perl L29-38 types `width`, `height` and `totalheight` `GraphixDimension`, read where the key is; graphicx hands the
  // value to `\setlength` at the include (`\Gin@req@sizes`). A `!` never gets here (`sizes::applied_keys`).
  DefKeyVal!("Gin", "width", "SetlengthDimension");
  DefKeyVal!("Gin", "height", "SetlengthDimension");
  DefKeyVal!("Gin", "totalheight", "SetlengthDimension");
  DefKeyVal!("Gin", "keepaspectratio", "", "true");
  DefKeyVal!("Gin", "clip", "", "true");
  DefKeyVal!("Gin", "scale", "");
  DefKeyVal!("Gin", "angle", "");
  // `alt` and `actualtext` are tagging strings, never typeset (graphicx.sty:110 `\define@key{Gin}{alt}{}`): read
  // undigested, not digested in the image's restricted horizontal mode, where a formula in one met its scripts in text
  // and a `$` opened math in the alignment cell around (2605.23217 `alt={\Psi' = (\id_A \ot U)(\Psi)}` in `{alignat}`;
  // Perl graphicx.sty.ltxml:36 digests it too, KNOWN_PERL_ERRORS #659).
  DefKeyVal!("Gin", "alt", "UndigestedKey");
  // arXiv-fork e2b200fb: accessibility keys from recent graphicx —
  // actualtext (the replacement text) and artifact (decorative image,
  // hidden from assistive tech).
  DefKeyVal!("Gin", "actualtext", "UndigestedKey");
  DefKeyVal!("Gin", "artifact", "", "true");
  // Perl graphicx.sty.ltxml L37-38 types both as `GraphixDimensions` (the
  // ≤4-dimension parser registered in graphics_sty.rs). With an empty type
  // the raw value tokens are kept verbatim, so a malformed trailing token —
  // e.g. `trim=2.5cm 0.5cm 3cm 1cm \clip` (witness 1512.05119, user meant
  // `,clip`) — is later digested and fires `undefined:\clip`. The
  // GraphixDimensions reader consumes the four dimensions and STOPS at the
  // first non-dimension token (`\clip`), discarding it, exactly like Perl.
  DefKeyVal!("Gin", "trim", "GraphixDimensions");
  DefKeyVal!("Gin", "viewport", "GraphixDimensions");
  // graphicx.sty:51-71, :138, :185-186, :194-195: what `\setkeys{Gin}{width=0.8\textwidth}` leaves for the includes after it
  // (`sizes::applied_keys`), Perl's no-ops (graphicx.sty.ltxml:24-28). `\Gin@i` starts afresh, so a `scale` leaves nothing
  // and an `angle` clears both sizes; the box `\Gin@esetsize` wraps round the image is the converter's.
  RawTeX!(
    r"\def\Gin@eresize{\height}
\def\Gin@esetsize{\let\Gin@ewidth\Gin@exclamation\let\Gin@eheight\Gin@ewidth}\Gin@esetsize
\def\KV@Gin@width#1{\def\Gin@ewidth{#1}}
\def\KV@Gin@height#1{\def\Gin@eheight{#1}}
\def\KV@Gin@totalheight#1{\def\Gin@eresize{\totalheight}\def\Gin@eheight{#1}}
\def\KV@Gin@keepaspectratio#1{\lowercase{\Gin@boolkey{#1}}{iso}}
\def\KV@Gin@angle#1{\Gin@esetsize}"
  );
  // NOTE: graphicx defines @angle to actually carry out the rotation (on \box\z@) w/\Gin@erotate
  // rather than to simply record the angle for later use. (also origin redefines)
  // This is used by adjustbox.
  // See \Gin@erotate, \Grot@box

  // graphicx.sty:217-226: `\rotatebox` reads its `[…]` form through `\Grot@box@kv`, its bare form through
  // `\Grot@box@std`, which realboxes.sty:299-302 `\Rotatebox` calls itself (2010.14413, 2010.15742, 2011.08018);
  // graphics.sty has neither. Both are the constructor's two forms (graphics_sty.rs `\rotatebox`), kept under a name of
  // their own so a document's `\rotatebox` built on them, as graphicx.sty:217's, does not call itself.
  RawTeX!(
    r"\let\Grot@rotatebox\rotatebox
\long\def\Grot@box@std#1#2{\Grot@rotatebox{#1}{#2}}
\long\def\Grot@box@kv[#1]#2#3{\Grot@rotatebox[#1]{#2}{#3}}"
  );

  // Perl L45-46: LaTeXML extensions.
  DefKeyVal!("Gin", "vrml", "Semiverbatim");
  DefKeyVal!("Gin", "magnifiable", "", "true");

  // Standard graphicx keyvals not pre-registered by Perl
  // graphicx.sty.ltxml (silent at Info-level under Perl). Rust-only
  // divergence paired with `21e730e71e` Info→Warn promotion.
  // Documented in graphicx.dtx; commonly used: `bb=0 0 612 792`,
  // `hiresbb`, `natwidth`, page selection, etc.
  for key in [
    "bb",
    "bbllx",
    "bblly",
    "bburx",
    "bbury",
    "natwidth",
    "natheight",
    "hiresbb",
    "pagebox",
    "page",
    "interpolate",
    "decodearray",
    "command",
    "quiet",
    "draft",
    "final",
    "type",
    "ext",
    "read",
    "origin",
  ] {
    DefKeyVal!("Gin", key, "");
  }

  // Perl L49-50: Redefine \includegraphics to dispatch based on bracket
  // syntax: if a second [] follows, fall back to the old graphics.sty
  // `\@includegraphics`, otherwise use the graphicx keyval-style
  // `\@includegraphicx`. `scope => 'global'` ensures the override
  // survives when `\usepackage{graphicx}` runs inside a group.
  // `\protected` as in graphics.sty:119, which graphicx.sty keeps.
  DefMacro!(
    "\\includegraphics OptionalMatch:* []",
    "\\@ifnextchar[{\\@includegraphics#1[#2]}{\\lx@Gin@include#1[#2]}",
    protected => true, scope => Some(Scope::Global)
  );
  // graphicx.sty:198-203 `\def\Gin@i{… \@ifnextchar[\Gin@ii{\Gin@ii[]}}`: the body of `\includegraphics`, its
  // `[keys]{file}`, which adjustbox's `\adjustimage`/`\adjincludegraphics` call directly (adjustbox.sty:275-280,
  // :439, :450) — the same dispatch as `\includegraphics`, so the image is sized by graphicx's sizer. Not through
  // `\includegraphics` itself: a document defining it in terms of `\Gin@i` would loop (OXIDIZED_DESIGN_DIVERGENCES
  // #475; 2410.09019).
  DefMacro!(
    "\\Gin@i []",
    "\\@ifnextchar[{\\@includegraphics[#1]}{\\lx@Gin@include[#1]}",
    scope => Some(Scope::Global)
  );
  // graphics.sty:233-252 `\Gin@setfile` by the graphics rule of the file's extension (`\Gin@rule@<ext>`,
  // `\DeclareGraphicsRule`): a rule whose type the driver does not read (`\Ginclude@<type>` is a package's own, not
  // pdftex.def's or dvips.def's) and which runs no converter is a TeX source read as TeX — gincltex.sty:43
  // `\DeclareGraphicsRule{.tex}{tex}{.tex}{}` (standalone.sty:1012 loads it), figlatex.sty:120 `{.pdftex_t}{rawtex}`.
  // The file goes to `\lx@Gin@setfile`, which runs the package's reader and include as `\Gin@setfile` does; any
  // other graphic is the `\@includegraphicx` constructor, for the image converter, as before. A `.tex` handed to the
  // converter was lost with "failed to convert" (1604.05572, 2511.17298, 2305.04329, 2408.06999, 2305.16841).
  // Guard: `perfect_kernel_batch70a::gincltex_tex_graphic_is_read_as_tex`.
  // The file is graphicx's `#2` (graphicx.sty:198-203 `\Gin@ii`), read at the document's catcodes and expanded as
  // `\Gin@setfile`'s `\filename@parse` expands it: tikzscale.sty:183 passes `{\tikzscale@fileName}` (2511.17298,
  // 2408.06999, 2305.16841, 2410.05869), and a name macro whose parameter text holds a `_` (`\def\seq_name{…}`,
  // `\seq_name-clip`: 1908.04391, 2609.16620) finds that `_` a subscript character, as in pdflatex; read
  // Semiverbatim, the `_` was an other character, every call "Missing argument Match:_name" (101 errors, Fatal). A
  // name with no control sequence goes on unexpanded (its characters are the constructor's to neutralize).
  // KNOWN_PERL_ERRORS #950. Guard: `perfect_kernel_batchint20::graphic_name_macro_with_underscore_expands`.
  DefMacro!("\\lx@Gin@include OptionalMatch:* [] {}", sub[(star, keys, file)] {
    let has_cs = file.unlist_ref().iter().any(|t| t.get_catcode() == Catcode::CS);
    let expanded = if has_cs { Expand!(file.clone()) } else { file.clone() };
    let file = expanded.clone();
    let name = raw_name(&expanded);
    let mut tail: Vec<Token> = Vec::new();
    if let Some(star) = star {
      tail.extend(star.unlist());
    }
    tail.push(T_OTHER!("["));
    tail.extend(sizes::applied_keys(&keys.unwrap_or_default(), &name)?.unlist());
    tail.push(T_OTHER!("]"));
    tail.push(T_BEGIN!());
    tail.extend(file.clone().unlist());
    tail.push(T_END!());
    let rule = graphics_rule_extension(name.trim()).map(|ext| T_CS!(s!("\\Gin@rule@{ext}")));
    let mut out: Vec<Token> = Vec::new();
    match rule {
      // `\expandafter\expandafter\expandafter\lx@Gin@setfile\csname Gin@rule@<ext>\endcsname{<file>}`: the rule's
      // `{<type>}{<read-file>}{<command>}` before the arguments
      Some(rule) if is_defined_token(&rule) => {
        out.extend([T_CS!("\\expandafter"), T_CS!("\\expandafter"), T_CS!("\\expandafter")]);
        out.extend([T_CS!("\\lx@Gin@setfile"), rule, T_BEGIN!()]);
        out.extend(expanded.unlist());
        out.push(T_END!());
      },
      _ => out.push(T_CS!("\\@includegraphicx")),
    }
    out.extend(tail);
    Ok(Tokens::new(out))
  });
  DefMacro!("\\lx@Gin@setfile{}{}{} OptionalMatch:* [] Semiverbatim", sub[(kind, read, command, star, keys, file)] {
    let (kind, name) = (kind.to_string(), Expand!(file.clone()).to_string());
    let name = name.trim();
    let include = T_CS!(s!("\\Ginclude@{kind}"));
    // the file as `\input` reads it: where the graphics search path finds it (`\graphicspath`), else as written
    let found = tex_graphic_file(name);
    let as_tex = !DRIVER_GRAPHICS_TYPES.contains(&kind.as_str())
      && is_defined_token(&include)
      && command.to_string().trim() == name
      && found.is_some();
    let mut out: Vec<Token> = Vec::new();
    let Some(path) = found.filter(|_| as_tex) else {
      out.push(T_CS!("\\@includegraphicx"));
      if let Some(star) = star {
        out.extend(star.unlist());
      }
      out.push(T_OTHER!("["));
      out.extend(keys.map(|k| k.unlist()).unwrap_or_default());
      out.push(T_OTHER!("]"));
      out.push(T_BEGIN!());
      out.extend(file.unlist());
      out.push(T_END!());
      return Ok(Tokens::new(out));
    };
    let path = ExplodeText!(path);
    let keys = keys.map(|k| k.to_string()).unwrap_or_default();
    let value = |key: &str| {
      top_level_items(&keys)
        .iter()
        .filter_map(|item| item.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| unbraced(v).to_string())
        .filter(|v| !v.is_empty())
    };
    let tex = |text: String| mouth::tokenize_internal(TeXString::assembled(text)).unlist();
    // graphics.sty:254-262: the bounding box from the type's reader (`\Gread@<type>` on the read file, here the file
    // itself when the rule reads its own extension), at 0 0 0 0 without one
    out.extend(tex(r"\begingroup\def\Gin@llx{0}\let\Gin@lly\Gin@llx\let\Gin@urx\Gin@llx\let\Gin@ury\Gin@llx".to_string()));
    let reader = T_CS!(s!("\\Gread@{kind}"));
    let read = read.to_string();
    let own_extension = graphics_rule_extension(name).is_some_and(|ext| read.trim() == ext);
    if own_extension && is_defined_token(&reader) {
      out.extend([reader, T_BEGIN!()]);
      out.extend(path.iter().cloned());
      out.push(T_END!());
    }
    // graphicx.sty:140-187 `\Gin@req@sizes`, the width and height asked for (`totalheight` as height); `scale` alone
    // scales the natural size, the bounding box's; a size not given is `!`, the other's aspect
    let width = value("width").unwrap_or_default();
    let height = value("height").or_else(|| value("totalheight")).unwrap_or_default();
    out.extend(tex(s!(r"\def\Gin@req@width{{{width}}}\def\Gin@req@height{{{height}}}")));
    if let Some(scale) = value("scale").filter(|_| width.is_empty() && height.is_empty()) {
      out.extend(tex(s!(
        r"\dimen@\Gin@urx bp\advance\dimen@-\Gin@llx bp\dimen@{scale}\dimen@\ifdim\dimen@>\z@\edef\Gin@req@width{{\the\dimen@}}\fi"
      )));
    }
    // graphics.sty:296-301 the include, in a box
    out.extend(tex(r"\leavevmode\hbox\bgroup".to_string()));
    out.extend([include, T_BEGIN!()]);
    out.extend(path);
    out.push(T_END!());
    out.extend(tex(r"\egroup\endgroup".to_string()));
    Ok(Tokens::new(out))
  });

  // Perl L52-72: graphicx-style \includegraphics with keyval options.
  DefConstructor!(
    "\\@includegraphicx OptionalMatch:* OptionalKeyVals:Gin Semiverbatim",
    "<ltx:graphics graphic='#path' candidates='#candidates' options='#options'/>",
    // Perl L72: mode => 'restricted_horizontal', enterHorizontal => 1.
    mode => "restricted_horizontal",
    enter_horizontal => true,
    // Perl L54: alias => '\includegraphics' so the reversion `tex=`
    // attribute serializes back to the author-facing name rather than
    // the internal `\@includegraphicx`.
    alias => "\\includegraphics",
    // Perl L56: scope => 'global'.
    scope => Some(Scope::Global),
    // Perl L63-71: properties callback.
    properties => sub[args] {
      // arg 0: starred, arg 1: keyvals, arg 2: graphic path
      let path = args[2].as_ref().map(|a| a.to_attribute()).unwrap_or_default();
      let path = path.trim().to_string();
      // Perl: ($path, @candidates) = image_candidates(ToString($graphic))
      let candidates = image_candidates(&path);
      // Perl: $options = graphicX_options($starred, $kv)
      let starred = args[0].is_some();
      let mut options_vec: Vec<String> = Vec::new();
      if starred {
        options_vec.push(s!("clip=true"));
      }
      let mut saw_w = false;
      let mut saw_h = false;
      let mut has_keepaspectratio = false;
      // Perl extracts `alt` separately as a semantic property — it
      // becomes the `description` attribute via afterConstruct, not
      // a graphics option.
      let mut alt_value: Option<String> = None;
      let mut actualtext_value: Option<String> = None;
      let mut artifact_value: Option<String> = None;
      if let Some(ref kv_digested) = args[1]
        && let DigestedData::KeyVals(kv) = kv_digested.data() {
          for (key, value) in kv.get_pairs() {
            // Undigested strings, spelled as TeX writes them (a space after a control word: `\otimes U`).
            let as_text = || match value.as_tokens() {
              Ok(Some(tokens)) => tokens.into_owned().untex(),
              _ => value.to_string(),
            };
            if key == "alt" {
              alt_value = Some(as_text());
              continue;
            }
            if key == "actualtext" {
              actualtext_value = Some(as_text());
              continue;
            }
            if key == "artifact" {
              artifact_value = Some(value.to_string());
              continue;
            }
            if key.ends_with("width") { saw_w = true; }
            if key.ends_with("height") { saw_h = true; }
            if key == "keepaspectratio" { has_keepaspectratio = true; }
            let val_str = value.to_string();
            let val_str = val_str.replace(',', "\\,");
            options_vec.push(format!("{key}={val_str}"));
          }
        }
      // Auto-add keepaspectratio if only width or height (not both) specified
      if (saw_w ^ saw_h) && !has_keepaspectratio {
        options_vec.push(s!("keepaspectratio=true"));
      }
      let options = options_vec.join(",");
      let mut props = stored_map!("path" => path, "candidates" => candidates, "options" => options);
      if let Some(alt) = alt_value {
        props.insert("alt", Stored::from(alt));
      }
      if let Some(at) = actualtext_value {
        props.insert("actualtext", Stored::from(at));
      }
      if let Some(af) = artifact_value {
        props.insert("artifact", Stored::from(af));
      }
      Ok(props)
    },
    // Perl L55: sizer => \&image_graphicx_sizer. We port it via
    // after_digest since the sizer callback is consulted for cached
    // dimensions at the same point.
    after_digest => sub[whatsit] {
      image_graphicx_sizer(whatsit);
      psfrag_sty::psfrag_graphic(whatsit);
    },
    // Perl L57-62: afterConstruct — emit `description` attribute from
    // `alt` keyval EVEN IF the value is the empty string (the
    // constructor template's shorthand `?#alt(…)` would skip empty
    // strings, so do it explicitly here).
    after_construct => sub[document, whatsit] {
      // #562: size a NATURAL-size VECTOR figure relative to the font (`em`)
      // instead of in absolute pixels, so it keeps the same figure-to-text
      // proportion as the source and scales with the reader's font-size/zoom (no
      // fixed 72-vs-96 DPI guess). The natural size is read directly as a true
      // physical length in TeX pt — a PDF page box, an EPS/PS BoundingBox, or an
      // SVG's lengths/viewBox, all bp→pt (`natural_display_size_pt`), of the
      // candidate the sizer sizes the box from (the first one any reader sizes:
      // `natural_display_size_pt_under`, the page `page=` names: 1510.06998's pictures file), and `None` when that one is a
      // raster, so the em path is gated to vector figures and never sizes a
      // `q.png` by a `q.eps` after it (review rev78z finding 1). CSS `em` is the element's font-size exactly, so `em = size_pt /
      // font_pt` against the LOCAL font. Emitted as `cssstyle`, copied verbatim
      // into the `<img>`/`<object>` style by LaTeXML-common.xsl, overriding the
      // pixel `imagewidth`/`imageheight`. Author-sized (`width=`/`height=`/
      // `scale=`) inclusions keep the existing pixel path — their size is the
      // author's absolute choice, not the figure's intrinsic size. Converges with
      // the upstream font-relative sizing rework rather than committing an
      // absolute px factor. NB `natural_display_size_pt` is read fresh here rather
      // than reused from the sizer's `cached_width`, which a raster sets too (its
      // pixels at their density, OXIDIZED_DESIGN_DIVERGENCES #1188; an EPS's is bp
      // since 78z, #886): the em path stays gated to vector figures.
      let options = whatsit.get_property("options").map(|v| v.to_string()).unwrap_or_default();
      let is_natural = !options.split(',').any(|o| {
        matches!(
          o.split('=').next().unwrap_or("").trim(),
          "width" | "height" | "totalheight" | "scale"
        )
      });
      if is_natural {
        let candidates = whatsit
          .get_property("candidates")
          .map(|v| v.to_string())
          .unwrap_or_default();
        let source_dir = lookup_string("SOURCEDIRECTORY");
        if let Some((w_pt, h_pt)) =
          natural_display_size_pt_under(&candidates, &source_dir, &options)
        {
          // Its box is the natural size cut and turned as the post-processor does it (`crop_svg`,
          // `convert_eps_via_gs`). A window past the page keeps its size, as in TeX (2605.06510's colorbars,
          // `trim=0cm -4cm 0cm 0cm`).
          use latexml_core::util::image::{
            GraphicxOp, apply_graphicx_ops, crop_window, graphicx_ops_of_candidates, is_crop,
          };
          let (w_bp, h_bp) = (w_pt * 72.0 / 72.27, h_pt * 72.0 / 72.27);
          let ops: Vec<GraphicxOp> = graphicx_ops_of_candidates(&options, &candidates, &source_dir)
            .into_iter()
            .filter(|op| match op {
              GraphicxOp::Rotate(a) => a.abs() > 0.5,
              op => is_crop(op) && crop_window(op, w_bp, h_bp).is_some(),
            })
            .collect();
          let (w_pt, h_pt) = apply_graphicx_ops(w_pt, h_pt, &ops, 72.27 / 72.0, false);
          let font_pt = lookup_font().and_then(|f| f.get_size()).unwrap_or(10.0);
          if font_pt > 0.0 && w_pt > 0.0 && h_pt > 0.0
            && let Some(mut node) = document.get_node().get_last_child()
          {
            let css = format!("width:{:.3}em; height:{:.3}em", w_pt / font_pt, h_pt / font_pt);
            document.set_attribute(&mut node, "cssstyle", &css)?;
            document.set_attribute(&mut node, EM_POINTS, &s!("{font_pt}"))?;
            size_image_by_place(document, &mut node)?;
          }
        }
      }
      // arXiv-fork e2b200fb: description = actualtext // alt // '' (set
      // even when empty); when BOTH actualtext and alt are given, alt goes
      // to aria:description; artifact (any value but "false") hides the
      // image from assistive tech via aria:hidden.
      let alt = whatsit.get_property("alt").map(|v| v.to_string());
      let actualtext = whatsit.get_property("actualtext").map(|v| v.to_string());
      let artifact = whatsit
        .get_property("artifact")
        .map(|v| v.to_string())
        .is_some_and(|v| v != "false");
      if (artifact || actualtext.is_some() || alt.is_some())
        && let Some(mut last_child) = document.get_node().get_last_child() {
          let description = actualtext
            .clone()
            .or_else(|| alt.clone())
            .unwrap_or_default();
          document.set_attribute(&mut last_child, "description", &description)?;
          if let (Some(alt_str), Some(_)) = (&alt, &actualtext) {
            document.set_attribute(&mut last_child, "aria:description", alt_str)?;
          }
          if artifact {
            document.set_attribute(&mut last_child, "aria:hidden", "true")?;
          }
        }
    }
  );
  // (a float folds its scaled boxes as it closes, `fold_scaled_box`: an image left in none is in em again; 1601.06495)
  Tag!("ltx:figure", after_close_late => sub[document, node] { size_images_by_place(document, node)?; });
  Tag!("ltx:table", after_close_late => sub[document, node] { size_images_by_place(document, node)?; });
  Tag!("ltx:float", after_close_late => sub[document, node] { size_images_by_place(document, node)?; });
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`): its `width`, not its height
  // (1703.09474 Fig 13, 2503.09651 Fig 1), which scales its width where it states none (graphicx has no `totalwidth`
  // key, review rev78x2 finding 7).
  declare_panel_width("\\@includegraphicx", 2, &["width"], &[
    "height",
    "totalheight",
  ]);
});

/// The TeX points of an em in a natural-size image's `cssstyle`.
const EM_POINTS: &str = "_empoints";

/// `size_image_by_place` for the natural-size images of a float.
fn size_images_by_place(document: &mut Document, float: &Node) -> Result<()> {
  for mut image in document.findnodes(&s!(".//ltx:graphics[@{EM_POINTS}]"), Some(float)) {
    size_image_by_place(document, &mut image)?;
  }
  Ok(())
}

/// A natural-size image is sized in em, but in pt where TeX's places are in absolute units: in a box that scales, mirrors
/// or turns it (1307.3809, 1607.07806, 1303.4687, 1809.03266, 0901.4589, 2601.13779) and in a `{picture}` (1712.02271).
/// A drawing of a driver's own (pgf's `svg:svg`) scales its em with it.
fn size_image_by_place(document: &mut Document, image: &mut Node) -> Result<()> {
  let boxed = std::iter::successors(image.get_parent(), Node::get_parent)
    .take_while(|n| n.get_type() == Some(NodeType::ElementNode))
    .find_map(|n| {
      if ["xscale", "yscale", "angle"]
        .iter()
        .any(|name| n.has_attribute(name))
      {
        return Some(true);
      }
      with(document::get_node_qname(&n), |q| match q {
        "ltx:picture" => Some(true),
        "svg:svg" => Some(false),
        _ => None,
      })
    })
    .unwrap_or(false);
  let (Some(style), Some(points)) = (
    image.get_attribute("cssstyle"),
    image
      .get_attribute(EM_POINTS)
      .and_then(|points| points.parse::<f64>().ok()),
  ) else {
    return Ok(());
  };
  let (from, to, factor) = if boxed {
    ("em", "pt", points)
  } else {
    ("pt", "em", 1.0 / points)
  };
  let in_unit = |declaration: &str| {
    let (name, value) = declaration.split_once(':')?;
    let length = value.trim().strip_suffix(from)?.parse::<f64>().ok()?;
    let length = format!("{:.4}", length * factor);
    let length = length.trim_end_matches('0').trim_end_matches('.');
    matches!(name.trim(), "width" | "height").then(|| s!("{name}:{length}{to}"))
  };
  let sized = style
    .split(';')
    .map(|declaration| in_unit(declaration).unwrap_or_else(|| declaration.to_string()))
    .collect::<Vec<_>>()
    .join(";");
  if sized != style {
    document.set_attribute(image, "cssstyle", &sized)?;
  }
  Ok(())
}

/// A file name's characters as written, whatever their catcodes (a subscript `_` is `_`, not its display rendering);
/// a control sequence left by the expansion keeps its printed name, and a group's braces are no part of it (1508.00510's
/// `ModulesDescriptions/{#1}`).
fn raw_name(tokens: &Tokens) -> String {
  let mut name = String::new();
  for t in tokens.unlist_ref() {
    match t.get_catcode() {
      Catcode::CS => name.push_str(&t.to_string()),
      Catcode::BEGIN | Catcode::END => {},
      _ => with(t.get_sym(), |c| name.push_str(c)),
    }
  }
  name
}

/// The graphic types a graphics driver reads itself (pdftex.def, dvips.def, xetex.def, dvipdfmx.def, luatex.def,
/// dvisvgm.def `\Ginclude@<type>` and `\Gin@rule@<ext>` types): an image, for the image converter, even where a
/// package wraps the driver's include (asymptote.sty:130, psfrag.sty:55 `\def\Ginclude@eps`).
const DRIVER_GRAPHICS_TYPES: [&str; 14] = [
  "eps", "ps", "pdf", "png", "jpg", "jbig2", "mps", "bmp", "pict", "pntg", "pdftex", "psorpdf",
  "bitmap", "dvipdfmx",
];

/// The extension graphics.sty keys a file's rule by (`\Gin@rule@<ext>`, :213-231 `\Gin@getbase`): from the last `.` of
/// the file's own name (`fig.v2.tex` → `.tex`, `x.pdf_tex` → `.pdf_tex`); none for a name without one.
fn graphics_rule_extension(name: &str) -> Option<String> {
  let base = name.rsplit('/').next().unwrap_or(name);
  base
    .rfind('.')
    .filter(|at| *at > 0)
    .map(|at| base[at..].to_string())
}

/// Where the TeX source `name` given as a graphic is: the file of that name on the graphics search path
/// (`\graphicspath`, the source directory), else where `\input` finds it; `None` when neither does.
fn tex_graphic_file(name: &str) -> Option<String> {
  let file_name = name.rsplit('/').next().unwrap_or(name);
  image_candidates(name)
    .split(',')
    .find(|found| !found.is_empty() && found.rsplit('/').next() == Some(file_name))
    .map(str::to_string)
    .or_else(|| find_file(name, None).map(|_| name.to_string()))
}
