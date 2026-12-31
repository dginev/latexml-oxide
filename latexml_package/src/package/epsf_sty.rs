use latexml_core::{common::arena::SymHashMap, definition::register::RegisterValue};

use crate::{
  prelude::*,
  shipped_class::{class_code, shipped_file_text},
};

#[rustfmt::skip]
LoadDefinitions!({
  RawTeX!("\\newif\\ifepsfatend");
  RawTeX!("\\newif\\ifepsfbbfound");
  RawTeX!("\\newif\\ifepsfdraft");
  RawTeX!("\\newif\\ifepsfframe");
  RawTeX!("\\newif\\ifepsfshow");
  RawTeX!("\\epsfshowtrue");
  RawTeX!("\\newif\\ifepsfshowfilename");
  RawTeX!("\\newif\\ifepsfverbose");
  RawTeX!("\\newdimen\\epsfframemargin");
  RawTeX!("\\newdimen\\epsfframethickness");
  RawTeX!("\\newdimen\\epsfrsize");
  RawTeX!("\\newdimen\\epsftmp");
  RawTeX!("\\newdimen\\epsftsize");
  RawTeX!("\\newdimen\\epsfxsize");
  RawTeX!("\\newdimen\\epsfysize");
  RawTeX!("\\newdimen\\pspoints");
  RawTeX!("\\pspoints = 1bp");
  RawTeX!("\\epsfxsize = 0pt");
  RawTeX!("\\epsfysize = 0pt");
  RawTeX!("\\epsfframemargin = 0pt");
  RawTeX!("\\epsfframethickness = 0.4pt");
  assign_value(
    "epsf_reset_global",
    Stored::from(i32::from(epsf_resets_globally()?)),
    Some(Scope::Global),
  );
  DefPrimitive!("\\epsfclipon", {
    assign_value("epsf_clip", Stored::from(1), None);
  });
  DefPrimitive!("\\epsfclipoff", {
    assign_value("epsf_clip", Stored::from(0), None);
  });
  // Perl: DefConstructor('\epsfbox [] Semiverbatim', "<ltx:graphics graphic='#graphic' candidates='#candidates' options='#options'/>", ...)
  // Creates ltx:graphics directly — does NOT require graphicx/\includegraphics to be loaded.
  // Perl epsf.sty.ltxml L45-62: options string assembled from epsf_clip,
  // optional bounding-box `[bb]`, \epsfxsize and \epsfysize. Prior Rust
  // always emitted options="", dropping clip/viewport/width/height.
  // (the corners are text in a formula too: hep-ph9406352)
  DefConstructor!("\\epsfbox OptionalSemiverbatim Semiverbatim",
    "<ltx:graphics graphic='#graphic' candidates='#candidates' options='#options'/>",
    enter_horizontal => true,
    properties => sub[args] {
      let bb   = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
      let path = args[1].as_ref().map(|a| a.to_attribute()).unwrap_or_default();
      epsfbox_properties(&bb, &path, "epsf_clip", epsf_set_size)
    },
    // epsf.sty:505-506 `\epsfsetgraph`: "Reset \epsfxsize and \epsfysize, as documented above", globally, so a size
    // (`\epsfsize=0.6\textwidth`, nucl-th0009090) is the next graphic's only; a 1991 copy resets them locally
    // (hep-ph9404329's epsf.sty:161), so a size set before `\subfigure{\epsfbox{…}}` outlives subfigure.sty:74's box
    // and serves the next sub-figure too ([`epsf_resets_globally`]). Perl's epsf.sty.ltxml keeps the size.
    after_digest => sub[whatsit] {
      size_epsfbox(whatsit);
      psfrag_sty::psfrag_graphic(whatsit);
      note_epsf_size(whatsit);
      let global = lookup_value("epsf_reset_global").is_none_or(|global| global.to_string() == "1");
      let scope = if global { Some(Scope::Global) } else { None };
      for size in ["\\epsfxsize", "\\epsfysize"] {
        assign_register(size, RegisterValue::Dimension(Dimension::new(0)), scope, Vec::new())?;
      }
    });
  Let!("\\epsfgetlitbb", "\\epsfbox");
  Let!("\\epsfnormal",   "\\epsfbox");
  Let!("\\epsffile",     "\\epsfbox");
  // epsf.sty:648 `\def\epsfsize#1#2{\epsfxsize}`, the scaling hook `\epsfbox` consults; so `\epsfsize=0.6\textwidth`
  // (as if it were a dimen) takes `=` and `0` and leaves `\epsfxsize.6\textwidth`, which sets the width. Perl's
  // epsf.sty.ltxml has none: "undefined \epsfsize" and "=0.6" printed in each figure (nucl-th0009090, 15 Errors;
  // KNOWN_PERL_ERRORS #1117). Guard `perfect_kernel_batch78s::epsfsize_assigns_epsfxsize`.
  DefMacro!("\\epsfsize{}{}", "\\epsfxsize");
  // epsf.tex:334-377, :613-640: `\epsfgetbb{file}` leaves the corners of the file's `%%BoundingBox` in `\epsfllx`… and
  // says so in `\ifepsfbbfound`, which old epsfig copies read before they draw by `\epsfsetgraph` (:463; physics0205053,
  // physics0210025, cond-mat0304290). Perl's `\epsfgetbb` does nothing (KNOWN_PERL_ERRORS #1740).
  DefPrimitive!("\\epsfgetbb Semiverbatim", sub[(file)] {
    let file = Expand!(file).to_string();
    let candidates = util::image::image_candidates(file.trim());
    if candidates.is_empty() {
      Error!("missing_file", file.trim(), s!("Could not open file {}, ignoring it", file.trim()));
    }
    if let Some((llx, lly, urx, ury)) =
      util::image::postscript_boxes_of_candidates(&candidates).and_then(|boxes| boxes.bounding_box)
    {
      for (corner, at) in [("\\epsfllx", llx), ("\\epsflly", lly), ("\\epsfurx", urx), ("\\epsfury", ury)] {
        DefMacro!(T_CS!(corner), None, Tokens::new(ExplodeText!(&at.to_string())), scope => Some(Scope::Global));
      }
      Let!("\\ifepsfbbfound", "\\iftrue", Scope::Global);
    }
  });
  DefMacro!("\\epsfsetgraph{}", r"\epsfbox[\epsfllx\space\epsflly\space\epsfurx\space\epsfury]{#1}");
  def_primitive_noop("\\epsfframe")?;
});

/// Does the epsf this document loads reset `\epsfxsize`/`\epsfysize` globally after each `\epsfbox`? The versions
/// conflict: TL's epsf.sty/epsf.tex (2.7.4, :505-506) `\global \epsfxsize = 0pt`, a 1991 copy (Rokicki/Knuth, 22 of the
/// 43 copies shipped in the `\epsfsize` and epsf-control populations: hep-ph9404329, astro-ph9605026, 0801.4912)
/// `\epsfxsize=0pt\epsfysize=0pt` in the current group. The copy TeX would read decides: the file the binding answers
/// (`binding_request`), `epsf.sty` for a package load and for `\input epsf.sty` — which leaves `\@currname` unset, so it
/// read only `epsf.tex`, while latex reads a shipped 1991 `./epsf.sty` (0906.1361, astro-ph0006390, astro-ph0109126,
/// astro-ph0410051, astro-ph9701125) —, `epsf.tex` for `\input epsf`; followed to `epsf.tex` when the file is a wrapper
/// with no `\epsfbox` of its own (`\input epsf.tex`: astro-ph0111238, cs0501064); global, as TL's, when there is none.
/// A wrapper that loads epsfig instead (psfrag's epsf.sty, `\RequirePackage{epsfig}`: astro-ph0012205, astro-ph9611186,
/// astro-ph9911225) has epsfig's `\epsfbox`, whose reset is local (epsfig.sty:100-101 `\epsfysize\z@ \epsfxsize\z@`
/// after its `\egroup`). A `\def` is read with the spaces TL's copy puts in it (`\def \epsfbox #1{`, epsf.tex:294), so
/// TL's epsf.sty, found when the paper ships only an `epsf.tex`, is the copy that decides (review rev78s2).
fn epsf_resets_globally() -> Result<bool> {
  let currname = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
  let currext = Expand!(Tokens!(T_CS!("\\@currext"))).to_string();
  let requested_sty = match binding_request() {
    Some(request) => request == "epsf.sty",
    None => currname == "epsf" && currext == "sty",
  };
  let exts: &[&str] = if requested_sty {
    &["sty", "tex"]
  } else {
    &["tex"]
  };
  for ext in exts {
    if let Some(text) = shipped_file_text("epsf", ext) {
      let code = class_code(&text);
      if code
        .split("\\def")
        .skip(1)
        .any(|rest| rest.trim_start().starts_with("\\epsfbox"))
      {
        return Ok(code.match_indices("\\global").any(|(at, global)| {
          code[at + global.len()..]
            .trim_start()
            .starts_with("\\epsfxsize")
        }));
      }
      if ["\\RequirePackage", "\\usepackage"].iter().any(|load| {
        code.match_indices(load).any(|(at, cs)| {
          let rest = code[at + cs.len()..].trim_start();
          let rest = rest
            .strip_prefix('[')
            .and_then(|r| r.split_once(']'))
            .map_or(rest, |(_, r)| r.trim_start());
          rest.starts_with("{epsfig}")
        })
      }) {
        return Ok(false);
      }
    }
  }
  Ok(true)
}

/// The corners `\epsfbox` measures: the `[bb]`, the file's `%%BoundingBox`, else 72 72 540 720 (epsf.tex:295-298).
fn epsf_bounds(bb: &str, candidates: &str) -> (f64, f64, f64, f64) {
  util::image::parse_bbox(bb)
    .or_else(|| util::image::postscript_boxes_of_candidates(candidates)?.bounding_box)
    .unwrap_or((72.0, 72.0, 540.0, 720.0))
}

/// Whether the `[bb]` names a window: four numbers with an area (`[50 0 0 520]`, cond-mat0204571, has none).
fn has_area(bb: &str) -> bool {
  util::image::parse_bbox(bb).is_some_and(|(llx, lly, urx, ury)| urx > llx && ury > lly)
}

/// The box of an `\epsfbox` is its image's, where Perl measures the text of the corners (KNOWN_PERL_ERRORS #1572;
/// math0106037, cond-mat9404006, 1112.1180). A side the source leaves out follows from the corners (hep-lat9908041
/// Fig. 1), a file without a box has epsf's default; unsized corners keep the file's size (row UNCLIPPEDWINDOW).
pub(crate) fn size_epsfbox(whatsit: &mut Whatsit) {
  util::image::image_graphicx_sizer(whatsit);
  let text = |key: &str| {
    whatsit
      .get_property(key)
      .map(|v| v.to_string())
      .unwrap_or_default()
  };
  let (mut bb, candidates) = (text(EPSF_CORNERS), text("candidates"));
  if !has_area(&bb) {
    bb.clear();
  }
  let sized_by_corners = whatsit.get_property_bool(EPSF_SIZED) && !bb.is_empty();
  let no_side = |key: &str| !matches!(whatsit.get_property(key).as_deref(), Some(Stored::Dimension(side)) if side.value_of() != 0);
  let unread = !candidates.is_empty() && (no_side("cached_width") || no_side("cached_height"));
  if sized_by_corners || unread {
    let (llx, lly, urx, ury) = epsf_bounds(&bb, &candidates);
    let pt = 72.27 / 72.0;
    util::image::image_sizer_on_box(whatsit, (urx - llx) * pt, (ury - lly) * pt);
  }
}

/// epsf.tex `\epsfsetsize` (:512-522, run before the graphic) up to the document's hook, on the `[bb]`, the file's
/// `%%BoundingBox` (no other comment, :621) or 72 72 540 720 (:295-298); math-ph0303049's `\pic` reads `#1`. Post
/// derives the rest. Returns what the hook typesets. Perl never calls it (KPE #1117).
fn epsf_set_size(bb: &str, candidates: &str) -> Result<Digested> {
  let (llx, lly, urx, ury) = epsf_bounds(bb, candidates);
  Digest!(TokenizeInternal!(TeXString::assembled(s!(
    "\\epsfrsize={ury}\\pspoints\\advance\\epsfrsize by -{lly}\\pspoints\\epsftsize={urx}\\pspoints\\advance\\epsftsize by \
     -{llx}\\pspoints\\epsfxsize=\\epsfsize{{\\epsftsize}}{{\\epsfrsize}}{HOOK_SIZE_TESTS}\\else\\ifnum\\epsfysize=0 \
     \\epsfysize=0pt \\fi\\fi"
  ))))
}

/// The tests after `\epsfxsize=\epsfsize…` (epsf.tex:523-524, epsfig.sty:73-74), 0 for a size post derives. A hook that
/// ends in a length (`{10cm}`, `{0pt\epsfysize=2cm}`) has them expanded before its last assignment (tex.web §448, the
/// optional space). Left open: only epsf's `\else` starts with a test (epsf.tex:554), epsfig's (:84) with a register.
pub(crate) const HOOK_SIZE_TESTS: &str = "\\ifnum\\epsfxsize=0 \\ifnum\\epsfysize=0 \
   \\epsfxsize=0pt \\epsfysize=0pt \\else\\epsfxsize=0pt \\fi";

/// The property of an `\epsfbox` that `\epsfxsize` or `\epsfysize` sized, as they were once the hook had run.
const EPSF_SIZED: &str = "epsf_sized";
/// The property that holds an `\epsfbox`'s unclipped `[bb]`.
const EPSF_CORNERS: &str = "epsf_corners";

/// A sized `\epsfbox` ([`EPSF_SIZED`]; the registers may be restored by now, epsfig's group: physics0209046) has a
/// value, not the length the source assigned, so no float's relative chain can read it (`note_panel_size_unstated`).
pub(crate) fn note_epsf_size(whatsit: &mut Whatsit) {
  if whatsit.get_property_bool(EPSF_SIZED) {
    note_panel_size_unstated(whatsit);
  }
}

/// The `<ltx:graphics>` properties of `\epsfbox[<bb>]{<file>}` (Perl epsf.sty.ltxml L45-62): the candidates of the
/// file, and options assembled from the clip switch (the value `clip_key`, which `\epsfclipon` sets), the bounding box,
/// `\epsfxsize` once `size_hook` (given the bounding box and the candidates) has run the package's `\epsfsize`, whose
/// text stands before the graphic as in TeX, and `\epsfysize`. Shared with epsfig's `\epsfbox` (epsfig.sty:61-100).
pub(crate) fn epsfbox_properties(
  bb: &str,
  path: &str,
  clip_key: &str,
  size_hook: fn(&str, &str) -> Result<Digested>,
) -> Result<SymHashMap<Stored>> {
  let bb = bb.trim();
  let path = path.trim().to_string();
  let candidates = util::image::image_candidates(&path);
  extend_box_list(size_hook(bb, &candidates)?.unlist());
  // (a file whose box is empty, hep-lat9910004's `0 536866338 0 0` and astro-ph9712205's `14 581 581 14`, or missing,
  // hep-ph9406352, is drawn by the corners)
  let clip = lookup_value(clip_key)
    .is_some_and(|v| v.to_string() != "0" && !v.to_string().is_empty())
    || (has_area(bb) && util::image::is_postscript_without_size(&candidates));
  let mut options = String::new();
  if clip {
    options = if bb.is_empty() {
      "clip".to_string()
    } else {
      // epsf.tex gives the `[bb]` to dvips as `llx`…`ury`, in the file's own coordinates (hep-ph0701164);
      // Perl's `viewport=` counts from the file's box.
      format!("bb={bb}, clip")
    };
  }
  let reg_dim = |name: &str| -> Option<Dimension> {
    match lookup_register(name, Vec::new()) {
      Ok(Some(RegisterValue::Dimension(d))) => Some(d),
      _ => None,
    }
  };
  let (width, height) = (reg_dim("\\epsfxsize"), reg_dim("\\epsfysize"));
  let sized = [width, height].iter().flatten().any(|d| d.value_of() != 0);
  if let Some(w) = width
    && w.value_of() > 0
  {
    if !options.is_empty() {
      options.push(',');
    }
    options.push_str(&format!("width={}", w.to_attribute()));
  }
  if let Some(h) = height
    && h.value_of() > 0
  {
    if !options.is_empty() {
      options.push(',');
    }
    options.push_str(&format!("height={}", h.to_attribute()));
  }
  // (clipped corners stand in the options)
  let corners = if clip { String::new() } else { bb.to_string() };
  Ok(
    stored_map!("graphic" => path, "candidates" => candidates, "options" => options, EPSF_SIZED => sized,
    EPSF_CORNERS => corners),
  )
}
