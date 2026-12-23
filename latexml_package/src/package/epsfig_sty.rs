use latexml_core::definition::register::RegisterValue;

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  RequirePackage!("graphicx");
  assign_value("epsfclip", Stored::from(0), None);
  DefKeyVal!("epsGin", "width",           "Dimension");
  DefKeyVal!("epsGin", "height",          "Dimension");
  // (a length, as graphicx's `Gin` key: its tokens kept for the relative chain, `declare_panel_width` below)
  DefKeyVal!("epsGin", "totalheight",     "Dimension");
  DefKeyVal!("epsGin", "keepaspectratio", "", "true");
  DefKeyVal!("epsGin", "clip",            "", "true");
  DefKeyVal!("epsGin", "figure", "Semiverbatim");
  DefKeyVal!("epsGin", "file",   "Semiverbatim");
  DefKeyVal!("epsGin", "prolog", "Semiverbatim");
  DefKeyVal!("epsGin", "silent", "");
  // epsfig also accepts standard graphicx-like options. Perl
  // epsfig.sty.ltxml leaves them unregistered; Rust-only divergence
  // paired with `21e730e71e`. Driver: 2101.10980 uses
  // `\psfig{file=...,angle=180,...}`.
  for key in [
    "angle", "scale", "trim", "viewport",
    "bb", "bbllx", "bblly", "bburx", "bbury",
    "hiresbb", "natwidth", "natheight",
    "draft", "final", "type", "ext", "read",
  ] {
    DefKeyVal!("epsGin", key, "");
  }
  // Perl epsfig.sty.ltxml L35-52: \psfig RequiredKeyVals:epsGin emits
  // an ltx:graphics element. properties closure extracts 'file' or
  // 'figure' key as the graphic path, removes those keys from the kv
  // set, injects clip=true if epsfclip was toggled on, and serializes
  // remaining key=value pairs as the options string. Prior Rust was a
  // \psfig{} primitive that discarded everything, so every \psfig call
  // produced no graphic node at all.
  DefConstructor!("\\psfig RequiredKeyVals:epsGin",
    "<ltx:graphics graphic='#graphic' candidates='#candidates' options='#options'/>",
    enter_horizontal => true,
    properties => sub[args] {
      use DigestedData::*;
      let file = if let Some(kv_arg) = args[0].as_ref() {
        if let KeyVals(kv) = kv_arg.data() {
          let raw = kv.get_value("file")
            .or_else(|| kv.get_value("figure"))
            .map(|v| v.to_string())
            .unwrap_or_default();
          raw.trim().to_string()
        } else { String::new() }
      } else { String::new() };
      let candidates = util::image::image_candidates(&file);
      // Serialize remaining keyvals as "k=v,k=v" (skip file/figure,
      // inject clip=true if epsfclip was toggled on).
      let clip_on = lookup_value("epsfclip")
        .map(|v| v.to_string() != "0" && !v.to_string().is_empty())
        .unwrap_or(false);
      let mut opts = Vec::<String>::new();
      if let Some(kv_arg) = args[0].as_ref()
        && let KeyVals(kv) = kv_arg.data() {
          let mut saw_clip = false;
          for (k, v) in kv.get_pairs() {
            if k == "file" || k == "figure" { continue; }
            if k == "clip" { saw_clip = true; }
            let v_str = v.to_string();
            if v_str.is_empty() { opts.push(k.clone()); }
            else { opts.push(format!("{}={}", k, v_str)); }
          }
          if clip_on && !saw_clip { opts.push("clip=true".into()); }
        }
      let options = opts.join(",");
      Ok(stored_map!("graphic" => file, "candidates" => candidates, "options" => options))
    },
    // Perl `sizer => \&image_graphicx_sizer` (epsfig.sty.ltxml:37), as graphicx's `\includegraphics`: the box is the
    // file's size under the `width`/`height` keys. Without it the box was the size of its arguments, 0 for the file
    // name the properties take out, so a `\subfigure[…]{\psfig{file=…,width=0.4\textwidth}}` panel was 0 wide and joined
    // every row (cond-mat9707225, hep-ex0703011; guard `perfect_kernel_batch78t::psfig_panels_are_as_wide_as_their_keys`).
    after_digest => sub[whatsit] {
      util::image::image_graphicx_sizer(whatsit);
      psfrag_sty::psfrag_graphic(whatsit);
    });
  // Its `width` and `height` are a float panel's stated size (the panel grid rule, `declare_panel_width`), so a
  // `width=5cm` is no multiple of the float's line (FIGURE_MODEL.md rule 14; it was read as one: `panelline` 1).
  declare_panel_width("\\psfig", 1, &["width"], &["height", "totalheight"]);
  Let!("\\epsfig", "\\psfig");
  // No `\DeclareGraphicsExtensions` of its own: epsfig.sty defines none, and Perl's `DefConstructor(…, '')`
  // (epsfig.sty.ltxml:57) replaced graphics.sty's macro (graphics_sty.rs), so `\DeclareGraphicsExtensions{.pdf,.pdf_tex}`
  // was typeset and its `_` erred (KNOWN_PERL_ERRORS #966). Guard:
  // `perfect_kernel_batch73a::declare_graphics_extensions_is_not_typeset`.
  // Not Perl's `DefConstructor('\DeclareGraphicsRule{}{}{} Undigested', '')` (epsfig.sty.ltxml:58): epsfig.sty
  // defines no `\DeclareGraphicsRule`, and the redefinition dropped graphics.sty's rule (graphics_sty.rs), so a
  // `\usepackage{epsfig}` lost gincltex's `.tex` rule (2408.06999; KNOWN_PERL_ERRORS #858, #921).
  def_primitive_noop("\\psdraft")?;
  def_primitive_noop("\\psfull")?;
  def_primitive_noop("\\pssilent")?;
  def_primitive_noop("\\psnoisy")?;
  def_primitive_noop("\\psfigdriver{}")?;
  // epsfig.sty:61-100: `\epsfbox` includes the graphic (`\Ginclude@graphics`) at `\epsfxsize` or `\epsfysize`, then
  // resets both. Perl's binding makes it a no-op (epsfig.sty.ltxml:69), which dropped every `\epsffile` figure once
  // nothing else loaded epsf over it (cond-mat9908394, `\documentstyle[aps,prl,…,epsfig]{revtex}`).
  // (the corners are text in a formula too: hep-ph9406352)
  DefConstructor!("\\epsfbox OptionalSemiverbatim Semiverbatim",
    "<ltx:graphics graphic='#graphic' candidates='#candidates' options='#options'/>",
    enter_horizontal => true,
    properties => sub[args] {
      let bb   = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
      let path = args[1].as_ref().map(|a| a.to_attribute()).unwrap_or_default();
      // (epsfig.sty:70 `\epsf@box`'s `\bgroup`: the hook's local assignments end with the graphic)
      push_frame();
      let properties = epsf_sty::epsfbox_properties(&bb, &path, "epsfclip", epsfig_set_size);
      pop_frame()?;
      properties
    },
    after_digest => sub[whatsit] {
      epsf_sty::size_epsfbox(whatsit);
      psfrag_sty::psfrag_graphic(whatsit);
      epsf_sty::note_epsf_size(whatsit);
      for size in ["\\epsfxsize", "\\epsfysize"] {
        assign_register(size, RegisterValue::Dimension(Dimension::new(0)), None, Vec::new())?;
      }
    });
  Let!("\\epsffile", "\\epsfbox");
  DefPrimitive!("\\epsfclipon", {
    assign_value("epsfclip", Stored::from(1), None);
  });
  DefPrimitive!("\\epsfclipoff", {
    assign_value("epsfclip", Stored::from(0), None);
  });
  def_primitive_noop("\\epsfverbosetrue")?;
  def_primitive_noop("\\epsfverbosefalse")?;
  DefRegister!("\\epsfxsize" => Dimension::new(0));
  DefRegister!("\\epsfysize" => Dimension::new(0));
  // (graphics.sty:113-114 lets `\Gin@nat@width`/`\Gin@nat@height` to `\leftmarginv`/`\leftmarginvi`, which plain TeX
  // lacks: `\input epsfig.sty` works there too)
  DefRegister!("\\lx@epsf@nat@width" => Dimension::new(0));
  DefRegister!("\\lx@epsf@nat@height" => Dimension::new(0));
  // epsfig.sty:60 `\def\epsfsize#1#2{\epsfxsize}`, as epsf.sty:648 (epsf_sty.rs; Perl epsfig.sty.ltxml:80 a no-op, which
  // printed "=0.6" for `\epsfsize=0.6\textwidth`, nucl-th0009090; KNOWN_PERL_ERRORS #1117).
  DefMacro!("\\epsfsize{}{}", "\\epsfxsize");
});

/// epsfig.sty:72 `\Gin@req@sizes`, run in `\epsf@box`'s group on the natural size: the `[bb]` in bp (graphics.sty
/// :270-273), else the graphic's box, a raster's too; no size, no call (graphics.sty errs first). Returns what the hook
/// typesets. KPE #1117.
fn epsfig_set_size(bb: &str, candidates: &str) -> Result<Digested> {
  let natural = if let Some((llx, lly, urx, ury)) = util::image::parse_bbox(bb) {
    s!(
      "\\Gin@nat@height={ury}bp\\advance\\Gin@nat@height-{lly}bp\\Gin@nat@width={urx}bp\\advance\\Gin@nat@width-{llx}bp"
    )
  } else {
    let mut graphic = Whatsit::default();
    graphic.set_property("candidates", candidates.to_string());
    util::image::image_graphicx_sizer(&mut graphic);
    let size = |key: &str| match graphic.get_property(key).as_deref() {
      Some(Stored::Dimension(d)) => *d,
      _ => Dimension::new(0),
    };
    let (width, height) = (size("cached_width"), size("cached_height"));
    if width.value_of() == 0 || height.value_of() == 0 {
      return Ok(List::new(Vec::new()).into());
    }
    s!("\\Gin@nat@width={width}\\Gin@nat@height={height}")
  };
  Digest!(TokenizeInternal!(TeXString::assembled(s!(
    "\\let\\Gin@nat@width\\lx@epsf@nat@width\\let\\Gin@nat@height\\lx@epsf@nat@height{natural}\\epsfxsize\
     \\epsfsize{{\\Gin@nat@width}}{{\\Gin@nat@height}}{}\\fi",
    epsf_sty::HOOK_SIZE_TESTS
  ))))
}
