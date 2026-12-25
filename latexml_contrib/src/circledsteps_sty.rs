//! circledsteps.sty: `\Circled{1}` and its kin, numbers in a circle or an oval. The package is read raw; only
//! `\CircledParamOpts`, its one drawing command, is bound: picture commands around a `\makebox(0,h)`, whose circle fell
//! beside its digit, are an inline bordered `ltx:text` holding the content (2310.07298, 2309.11151, 2407.09167). `\Circled`,
//! `\CircledTop`, `\CircledText` and `\cstep` stay the package's own over it.
use latexml_core::common::color::{BLACK, Color};
use latexml_package::prelude::*;

/// The value of a `/csteps` key, read at use: it comes from the package option, `\pgfkeys`, `\tikzset` or the argument.
fn key(name: &str) -> Result<Tokens> {
  do_expand(mouth::tokenize_internal(TeXString::assembled(s!(
    r"\pgfkeysvalueof{{/csteps/{name}}}"
  ))))
}

fn text_color() -> Color {
  lookup_font()
    .and_then(|font| font.get_color().cloned())
    .unwrap_or(BLACK)
}

/// The colour of a `/csteps` key, as `\color` sets it; `None` for `none`.
fn color_key(name: &str) -> Result<Option<Color>> {
  let spec = key(name)?;
  if spec.to_string() == "none" {
    return Ok(None);
  }
  bgroup();
  digest(Tokens!(T_CS!("\\color"), T_BEGIN!(), spec, T_END!()))?;
  let color = text_color();
  egroup()?;
  Ok(Some(color))
}

fn length_key(name: &str) -> Result<i64> {
  digest(Tokens!(
    T_CS!("\\lx@csteps@length"),
    key(name)?,
    T_CS!("\\relax")
  ))?;
  Ok(
    lookup_dimension("\\lx@csteps@length")
      .unwrap_or_default()
      .value_of(),
  )
}

/// The font size, in pt, the circle's em is: its content's where that has one (`\Circled{\scriptsize 7}`, whose circle
/// has it too); in a formula, a script's too, the text's (`keep_circle`'s block has that size).
fn font_size(content: &Digested, in_formula: bool) -> f64 {
  let current = lookup_font()
    .and_then(|font| font.get_size())
    .unwrap_or(10.0);
  if in_formula {
    return current;
  }
  let sizes: Vec<f64> = (content.unlist().iter())
    .filter(|piece| !piece.get_property_bool("isSpace") && !piece.is_skippable())
    .filter_map(|piece| {
      piece
        .get_font()
        .ok()
        .flatten()
        .and_then(|font| font.get_size())
    })
    .collect();
  match sizes.first() {
    Some(size) if sizes.iter().all(|other| other == size) => *size,
    _ => current,
  }
}

/// In a formula a circle stands in a block of its own: alone in a `\text` or round one formula alone it would be unwrapped,
/// its frame put on the MathML element, which knows no rounding and, in Firefox, no least width (`\overset{\text{\Circled{1}}}{=}`,
/// 2407.09167 `\Circled{A'}`).
fn keep_circle(document: &mut Document) -> Result<()> {
  let Some(circle) = document.get_node().get_last_element_child() else {
    return Ok(());
  };
  if document
    .findnodes("ancestor::ltx:XMText", Some(&circle))
    .is_empty()
  {
    return Ok(());
  }
  let mut boxed = Some(circle);
  for wrapper in ["ltx:p", "ltx:para", "ltx:inline-logical-block"] {
    if let Some(node) = boxed.take() {
      boxed = document.wrap_nodes(wrapper, vec![node])?;
      if let Some(inline) = boxed
        .as_mut()
        .filter(|_| wrapper != "ltx:inline-logical-block")
      {
        document.set_attribute(inline, "cssstyle", "display:inline")?;
      }
    }
  }
  Ok(())
}

fn tokens_of(arg: Option<&Digested>) -> Result<Tokens> {
  arg.map_or_else(|| Ok(Tokens::default()), |arg| arg.revert())
}

LoadDefinitions!({
  for package in ["xcolor", "pict2e", "pgfkeys", "etoolbox"] {
    RequirePackage!(package);
  }
  // Its `\patchcmd`s fill the `\oval` of picture.sty (which it loads itself up to v1.3) or of pict2e, ours a
  // constructor, and warn when they cannot; nothing here draws one.
  RawTeX!(r"\let\lx@csteps@patchcmd\patchcmd\def\patchcmd#1#2#3#4#5{#4}");
  InputDefinitions!("circledsteps", noltxml => true, extension => Some(Cow::Borrowed("sty")), handleoptions => true);
  // (a key an older release or a paper's own copy lacks has its default)
  RawTeX!(
    r"\let\patchcmd\lx@csteps@patchcmd\newdimen\lx@csteps@length
\def\lx@csteps@key#1#2{\pgfkeysifdefined{/csteps/#1}{}{\pgfkeys{/csteps/#1/.initial=#2}}}
\lx@csteps@key{inner ysep}{4pt}\lx@csteps@key{inner xsep}{4pt}
\lx@csteps@key{inner color}{none}\lx@csteps@key{outer color}{none}\lx@csteps@key{fill color}{none}"
  );

  // circledsteps.sty `\CircledParamOpts{keys}{lowering}{content}`: in math the content is `$…$` in the style in force.
  DefPrimitive!("\\CircledParamOpts Undigested Undigested Undigested", sub[(keys, lowering, content)] {
    let style = lookup_font().and_then(|font| font.get_mathstyle().map(|style| style.to_string()));
    let style = style.filter(|_| lookup_bool("IN_MATH")).unwrap_or_default();
    let mut call = vec![T_CS!("\\lx@csteps@circled")];
    for arg in [keys, lowering, content, Tokens::new(Explode!(style))] {
      call.push(T_BEGIN!());
      call.extend(arg.unlist());
      call.push(T_END!());
    }
    Ok(vec![digest(Tokens::new(call))?])
  });
  DefConstructor!("\\lx@csteps@circled Undigested Undigested Undigested Undigested",
    "<ltx:text framed='rectangle' framecolor='#framecolor' cssstyle='#cssstyle' ?#fill(backgroundcolor='#fill')\
      ?#yoffset(yoffset='#yoffset') _noautoclose='1'>#text</ltx:text>",
    mode => "restricted_horizontal", enter_horizontal => true,
    after_construct => sub[document, _whatsit] { keep_circle(document)?; },
    after_digest => sub[whatsit] {
      let arg = |n: usize| tokens_of(whatsit.get_arg(n));
      let (keys, lowering, mut set, style) = (arg(1)?, arg(2)?, arg(3)?, arg(4)?.to_string());
      let style = (!style.is_empty()).then_some(style.as_str());
      if let Some(style) = style {
        set = Tokens!(T_MATH!(), T_CS!(s!("\\{style}style")), set, T_MATH!());
      }
      digest(Tokens!(T_CS!("\\pgfkeys"), T_BEGIN!(), TokenizeInternal!(r"/csteps/.cd,"), keys, T_END!()))?;
      // `none`, the default ring, is the colour around the circle, not the content's.
      let around = text_color();
      whatsit.set_property("framecolor", color_key("outer color")?.unwrap_or(around).to_attribute());
      if let Some(fill) = color_key("fill color")? {
        whatsit.set_property("fill", fill.to_attribute());
        merge_font(fontmap!(bg => fill));
      }
      if let Some(inner) = color_key("inner color")? {
        merge_font(fontmap!(color => inner));
      }
      let (xsep, ysep) = (length_key("inner xsep")?, length_key("inner ysep")?);
      let text = digest(set)?;
      let (width, height, depth, ..) = text.clone().get_size(None)?;
      let (width, height, depth) = (width.value_of(), height.value_of(), depth.value_of());
      // An oval where the content is wider than high, else a circle; its foot is `\csteps@YDepth` under the content's
      // baseline, lowered there again by `\Circled` (1) and not by `\CircledTop` (0).
      let (x, y, foot) = (width + xsep, height + depth + ysep, depth + ysep / 2);
      let lowered = do_expand(lowering)?.to_string().trim().parse::<f64>().unwrap_or(1.0);
      let lowered = (lowered * foot as f64).round() as i64;
      let size = font_size(&text, style.is_some());
      if style.is_none() {
        merge_font(fontmap!(size => size));
      }
      let em = |sp: i64| s!("{}em", (sp as f64 / UNITY_F64 / size * 100.0).round() / 100.0);
      // pict2e's `\oval` rounds by 20pt at most; CSS cuts a larger radius to a half circle.
      let radius = if x > y && y > 40 * UNITY { 20 * UNITY } else { y };
      // One line fills the circle's height, its digit in the middle.
      let one_line = height + depth < (1.5 * size * UNITY_F64) as i64;
      let mut css = s!("display:inline-block;text-align:center;border-radius:{};", em(radius));
      css.push_str(&if x > y { s!("padding:0 {};", em(xsep / 2)) } else { s!("padding:0;min-width:{};", em(y)) });
      css.push_str(&if one_line { s!("line-height:{}", em(y)) } else { s!("padding-block:{}", em(ysep / 2)) });
      whatsit.set_property("cssstyle", css);
      if lowered != foot {
        whatsit.set_property("yoffset", Stored::Dimension(Dimension::new(foot - lowered)));
      }
      whatsit.set_property("width", Stored::Dimension(Dimension::new(x.max(y))));
      whatsit.set_property("height", Stored::Dimension(Dimension::new(y - lowered)));
      whatsit.set_property("depth", Stored::Dimension(Dimension::new(lowered)));
      whatsit.set_property("text", Stored::Digested(text));
    },
    reversion => sub[_whatsit, args] {
      let arg = |n: usize| tokens_of(args[n].as_ref());
      let (keys, lowering, content) = (arg(0)?, arg(1)?, arg(2)?);
      let command = match lowering.to_string().as_str() {
        "1" => "\\Circled",
        "0" => "\\CircledTop",
        _ => return Ok(Tokens!(T_CS!("\\CircledParamOpts"), T_BEGIN!(), keys, T_END!(), T_BEGIN!(), lowering, T_END!(),
          T_BEGIN!(), content, T_END!())),
      };
      let keys = if keys.is_empty() { keys } else { Tokens!(T_OTHER!("["), keys, T_OTHER!("]")) };
      Ok(Tokens!(T_CS!(command), keys, T_BEGIN!(), content, T_END!()))
    }
  );
});
