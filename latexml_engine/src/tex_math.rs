//! TeX Math
//!
//! Core TeX Implementation for LaTeXML

use std::cell::Cell;

use latexml_core::common::{
  font::{accent, delimiter, standard_metrics::STDMETRICS},
  mathchar::{MathCharProps, decode_math_char},
};

use crate::{
  base_parameter_types::{
    digest_live_argument, read_field_start, read_plain_argument, revert_plain_argument,
  },
  prelude::*,
  tex_character,
  tex_fonts::font_state_key,
  text_box_args::restyle_text_box,
};

/// Perl's mergeLimits (TeX_Math.pool.ltxml): walks backward through the
/// digest list, extracts any existing script level from the previous
/// `scriptpos` value, and sets `scriptpos` to `pos` + level.
fn merge_limits(pos: &str) {
  // is_script is now defined in this file (moved from tex_scripts.rs)
  // Compute script level before borrowing the box list mutably,
  // since get_script_level() also borrows the stomach.
  let default_level = get_script_level().to_string();
  with_box_list_mut(|list| {
    for b in list.iter_mut().rev() {
      // Extract trailing level digits from existing scriptpos. Find the
      // first non-digit from the end, slice off the tail — skips the
      // chars.rev.take_while.collect.into_iter.rev.collect two-Vec
      // round-trip the previous code did.
      let prev = b
        .get_property("scriptpos")
        .map(|v| v.to_string())
        .unwrap_or_default();
      let digit_start = prev
        .bytes()
        .rposition(|c| !c.is_ascii_digit())
        .map(|i| i + 1)
        .unwrap_or(0);
      let level_str: &str = &prev[digit_start..];
      let level = if level_str.is_empty() {
        &default_level
      } else {
        level_str
      };
      b.set_property("scriptpos", format!("{pos}{level}"));
      // Perl: last unless IsEmpty($box) || IsScript($box)
      // Continue past empty boxes AND script boxes
      if !b.is_empty().unwrap_or(false) && is_script(b).is_none() {
        break;
      }
    }
  });
}

//======================================================================
// Sub/superscript handling (Perl: TeX_Math.pool.ltxml L353-570)
// Moved from tex_scripts.rs to match Perl's single-file organization.
//======================================================================
/// The state value naming a copy that TeX only writes to an auxiliary file or a list (natbib's `\bibitem` label,
/// natbib.sty:822 `\NAT@wrout` to the .aux; a caption's or heading's list entry, latex.ltx:17403-17404 and `\@sect` to
/// the .lof/.toc): set locally while such a copy is digested (`\lx@written@copy`, natbib's `\NAT@@wrout`). TeX never
/// typesets the copy where it is made, so a `_` or `^` in its text is that character, with no Error — pdflatex gives
/// none (OXIDIZED_DESIGN #550). Witnesses 1904.06560, 2205.04819 (natbib labels), 1303.1693, 1206.2108 (`\caption[short_x]`).
/// A binding also sets it for text its package's own scanner typesets as typed (arabtex's utf8 text; 2106.07540).
pub const WRITTEN_COPY: &str = "lx@written@copy";

/// The state value naming a digestion that re-reads a source the document also typesets where it stands, set locally
/// by `\lx@reread@copy`: the toc copy of a heading or caption that has no `[short]` (sect04.rs, `\lx@toc@copy@text`),
/// the reference forms of a tag (`\lx@make@tags`: an `\item[…]` label's `typerefnum`, a `\tag{…}`'s `refnum`), and
/// natbib's label copies (`\NAT@@wrout`, which TeX writes to the .aux and reads only at a citation). A diagnostic that
/// stands for one source occurrence (OXIDIZED_DESIGN_DIVERGENCES #721's Warning) is given at the typeset reading and not
/// again here. A `[short]` title or caption is no re-read: it is its own source, digested once, into the list.
pub const REREAD_COPY: &str = "lx@reread@copy";

static SCRIPT_NAME_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^\\lx@(floating|post)@(subscript|superscript)$").unwrap());

/// Remember a "safe" way to test a script Whatsit.
/// Returns [ (FLOATING|POST) , (SUBSCRIPT|SUPERSCRIPT) ] or nothing
pub fn is_script(object: &Digested) -> Option<(String, Catcode)> {
  let box_opt = match object.data() {
    DigestedData::List(obj) => obj.borrow().boxes.last().map(|v| Cow::Owned(v.clone())),
    _ => Some(Cow::Borrowed(object)),
  };
  if let Some(boxobj) = box_opt {
    if let DigestedData::Whatsit(obj) = boxobj.data() {
      obj.borrow().get_definition().get_cs().with_cs_name(|name| {
        SCRIPT_NAME_RE.captures(name).map(|cap| {
          (
            cap.get(1).map_or("", |m| m.as_str()).to_uppercase(),
            if cap.get(2).map_or("", |m| m.as_str()) == "subscript" {
              Catcode::SUB
            } else {
              Catcode::SUPER
            },
          )
        })
      })
    } else {
      None
    }
  } else {
    None
  }
}

/// True if the script body is a space-like box/whatsit (or a list
/// containing one). Mirrors Perl's `IsEmpty` (Package.pm:1029), which —
/// unlike our `Digested::is_empty`/`Whatsit::is_empty` — does NOT count an
/// `isSpace` whatsit as empty: a `Whatsit` with no `content_box` property
/// returns `0` (not empty) there regardless of `isSpace`. So a math space
/// (`\,` / `\ `, a TBox) AND a strut/hint (`\mathstrut` / `\vphantom`, a
/// `DefConstructor` whatsit carrying `isSpace=true`) inside `^{...}` /
/// `_{...}` are both valid, non-empty script bodies. Without the whatsit
/// arm, `x_e{}^{\mathstrut}_{t}` dropped the empty `^{\mathstrut}` floating
/// superscript, consumed the `{}` separator, and then `_{t}` re-attacked
/// the earlier `_e` for a spurious "Double subscript" (witness 1803.08859,
/// `\vort_e{}^{\mathstrut}_{t}`; cluster across 1904.07182 etc.).
fn script_has_space_content(d: &Digested) -> bool {
  use latexml_core::digested::DigestedData;
  match d.data() {
    DigestedData::TBox(b) => b.borrow().get_property_bool("isSpace"),
    DigestedData::Whatsit(w) => w.borrow().get_property_bool("isSpace"),
    DigestedData::List(l) => l.borrow().boxes.iter().any(script_has_space_content),
    _ => false,
  }
}

fn script_handler(cc: Catcode) -> Result<Vec<Digested>> {
  let font = lookup_font().unwrap();
  if font.get_mathstyle().is_some() {
    let mut putback = VecDeque::new();
    let mut nscripts = 0;

    let mut cs = if cc == Catcode::SUPER {
      "\\lx@floating@superscript"
    } else {
      "\\lx@floating@subscript"
    };
    let mut prevscript = None;
    let mut prevspace = false;
    let mut base = None;
    while let Some(prev) = { pop_box_list() } {
      if prev.get_property_bool("isSpace") || prev.get_property_bool("isEmpty") {
        prevspace = true;
        putback.push_front(prev);
        continue;
      } else if prev.is_empty()? {
        // Perl `TeX_Math.pool.ltxml:378-379`: "If empty, the script floats,
        // can't conflict, but don't put back". `cs` stays at `\lx@floating@*`
        // (initial value); the empty `{}` is consumed.
        //
        // BUT a box that is `is_empty()` only because its sole content is a
        // phantom/strut (an isSpace XMHint wrapped in a group, e.g.
        // `{\vphantom{x}}`) must be treated like a space — put back, set
        // `prevspace` — NOT discarded. In Perl that group reports
        // `getProperty('isSpace')` (caught above); our List wrapper carries
        // the isSpace on the inner whatsit only, so detect it recursively.
        // Discarding it lets a following `_x` re-attack the real base and
        // fire a spurious "Double subscript": witness 1904.07182
        // (`\ibraket`/`\mprescript` → `… {\vphantom{x}}^{}_{i}`), the cluster
        // already noted on `script_has_space_content` above.
        if script_has_space_content(&prev) {
          prevspace = true;
          putback.push_front(prev);
          continue;
        }
        break;
      } else if let Some(prevop) = is_script(&prev) {
        if prevop.1 == cc {
          putback.push_front(prev);
          let lcode = if prevop.1 == Catcode::SUPER {
            "superscript"
          } else {
            "subscript"
          };
          if !prevspace {
            Error!("unexpected", s!("double-{lcode}"), s!("Double {lcode}"));
          }
          cs = if cc == Catcode::SUPER {
            "\\lx@floating@superscript"
          } else {
            "\\lx@floating@subscript"
          };
          break;
        } else {
          prevscript = Some(prev.clone());
          putback.push_front(prev);
          cs = if cc == Catcode::SUPER {
            "\\lx@post@superscript"
          } else {
            "\\lx@post@subscript"
          };
        }
        if prevop.0 == "FLOATING" {
          break;
        }
        nscripts += 1;
        if nscripts > 1 {
          break;
        }
      } else {
        base = Some(prev.clone());
        putback.push_front(prev);
        cs = if cc == Catcode::SUPER {
          "\\lx@post@superscript"
        } else {
          "\\lx@post@subscript"
        };
        break;
      }
    }
    extend_box_list(putback);
    MergeFont!(scripted => true);
    // An end of the document met while reading the script (2007.11971: `$d(S^{\si})$`, pst-all's `\si` eating the
    // `}`) marks it below.
    let ends_before = ends_inside_groups();
    let mut stuff = Vec::new();
    while let Some(tok) = read_x_token(Some(false), false, None)? {
      // (a resource Fatal stashed while the script was read is raised, where Perl's `Fatal` emptied the input)
      check_timeout_reading()?;
      stuff = invoke_token(&tok)?;
      if !stuff.is_empty() {
        break;
      }
    }
    if stuff.is_empty() {
      Error!("expected", "{", "Missing sub/superscript argument");
      stuff.push(Digested::default());
    }
    let script = stuff.remove(0);

    // Perl L416: `unless IsEmpty($script)`. Our `Digested::is_empty()`
    // considers any TBox with `isSpace=true` empty — but in math mode
    // `\,` / `\ ` etc. produce isSpace TBoxes that ARE meaningful
    // script bodies (visible width, valid placeholder). Skipping the
    // whatsit there lets a subsequent `^{...}_x` or `_x` re-attack the
    // base and fire a spurious double-script error. Treat isSpace=true
    // scripts as non-empty so they consume the script slot.
    let script_is_truly_empty = script.is_empty()? && !script_has_space_content(&script);
    if !script_is_truly_empty {
      let mut properties = {
        stored_map!(
          "isMath" => true,
          "base"        => if let Some(b) = base { Stored::Digested(b) }
            else { Stored::None },
          "scriptlevel" => get_script_level(),
          "level"       => get_boxing_level()
        )
      };
      if let Some(pvs) = prevscript {
        properties.insert("prevscript", pvs.into());
      }
      // The document ended inside the script (a `^{` left open, 2007.11971; the `$` that should
      // close it deferred by `end_math_or_defer`): as a constructor's whatsit (`stomach::UNENDED`,
      // OXIDIZED_DESIGN #542).
      if ends_inside_groups() != ends_before {
        properties.insert(UNENDED, Stored::Bool(true));
      }
      if let Some(Stored::Digested(b)) = properties.get("base")
        && let Some(bsp) = b.get_property("scriptpos")
      {
        let bsp_str = bsp.to_string();
        if !bsp_str.is_empty() {
          let base_prefix: String = bsp_str
            .chars()
            .take_while(|c| !c.is_ascii_digit())
            .collect();
          let sl = get_script_level();
          properties.insert("scriptpos", Stored::from(format!("{base_prefix}{sl}")));
        }
      }
      if let Some(font) = script.get_font()? {
        properties.insert("font", font.into());
      }
      let mut with_script = vec![Digested::from(Whatsit {
        definition: lookup_definition(&T_CS!(cs))?.unwrap(),
        args: vec![Some(script)],
        properties,
        ..Whatsit::default()
      })];
      with_script.extend(stuff);
      stuff = with_script;
    }
    assign_font(font, Some(Scope::Local)); // revert
    Ok(stuff)
  } else {
    let c = if cc == Catcode::SUPER { '^' } else { '_' };
    // Perl-faithful lowercase category — matches TeX_Math.pool.ltxml:424
    // `Error('unexpected', $c, $stomach, "Script $c can only appear in math
    // mode")` and the rest of the engine's lowercase categories. Was a typo.
    // In a written copy (`WRITTEN_COPY`) the character is the copy's text: TeX does not typeset it there.
    if !lookup_bool(WRITTEN_COPY) {
      Error!(
        "unexpected",
        c,
        format!("Script {c} can only appear in math mode")
      );
    }
    let placeholder = if cc == Catcode::SUPER {
      T_SUPER!()
    } else {
      T_SUB!()
    };
    Ok(vec![Digested::from(Tbox::new(
      pin_char(c),
      None,
      None,
      Tokens!(placeholder),
      SymHashMap::default(),
    ))])
  }
}

pub fn revert_script(script: &Digested) -> Result<Vec<Token>> {
  let tokens = script.revert()?;
  let mut ts = tokens.unlist();
  if ts.len() > 1
    && ts.first().unwrap().code == Catcode::BEGIN
    && ts.last().unwrap().code == Catcode::END
  {
    Ok(ts)
  } else {
    let mut wrapped = vec![T_BEGIN!()];
    wrapped.append(&mut ts);
    wrapped.push(T_END!());
    Ok(wrapped)
  }
}

/// Perl's `fracSizer` (TeX_Math.pool.ltxml:1059-1064): the wider part's width, the denominator's half total
/// height as depth, the numerator's total height above it. nicefrac's bevelled form keeps it (Perl nicefrac.sty.ltxml:52).
pub fn frac_sizer(top: &Digested, bottom: &Digested) -> Result<(Dimension, Dimension, Dimension)> {
  let (tw, th, td, ..) = top.clone().get_size(None)?;
  let (bw, bh, bd, ..) = bottom.clone().get_size(None)?;
  let w = Dimension(tw.value_of().max(bw.value_of()));
  let d = Dimension((bh.value_of() + bd.value_of()) / 2);
  let h = Dimension(th.value_of() + td.value_of() + d.value_of());
  Ok((w, h, d))
}

/// tex.web §743-748 `make_fraction`: the wider part, its parts shifted by cmsy's `num`/`denom` and the rule's clearance,
/// between delimiters grown to `delim1` (display) or `delim2`; an absent or null (`.`) one is `\nulldelimiterspace` wide.
/// `style` is the fraction's own (`\tfrac`), else its `mathstyle` property or font's.
pub fn generalized_frac_sizer(
  w: &Whatsit,
  style: Option<&str>,
  top: &Digested,
  bottom: &Digested,
  left: Option<&Digested>,
  right: Option<&Digested>,
) -> Result<(Dimension, Dimension, Dimension)> {
  let (tw, th, td, ..) = top.clone().get_size(None)?;
  let (bw, bh, bd, ..) = bottom.clone().get_size(None)?;
  let font = w.get_font()?;
  let font_style = font
    .as_deref()
    .and_then(Font::get_mathstyle)
    .map(|style| style.to_string());
  let style = style
    .map(String::from)
    .or_else(|| Some(w.get_property_string("mathstyle")).filter(|style| !style.is_empty()))
    .or_else(|| font_style.clone())
    .unwrap_or_else(|| "text".to_string());
  let size = delimiter::math_size_of_style(&style);
  let k = delimiter::design_scale(
    font.as_deref().and_then(Font::get_size).unwrap_or(10.0),
    font_style.as_deref().unwrap_or("text"),
  );
  // A rule's `thickness` as its keyval or `\genfrac` gave it; one ours cannot read is the default.
  let thickness = Some(w.get_property_string("thickness"))
    .filter(|t| !t.is_empty())
    .and_then(|t| t.trim().parse::<Dimension>().ok())
    .map(|t| t.value_of());
  let display = style == "display";
  let (mut height, mut depth) = delimiter::fraction_height_depth(
    (th.value_of(), td.value_of()),
    (bh.value_of(), bd.value_of()),
    display,
    thickness,
    size,
    k,
  );
  let mut width = tw.value_of().max(bw.value_of());
  let v = delimiter::mathsy(if display { 20 } else { 21 }, size, k);
  for delim in [left, right] {
    let (dw, dh, dd) = match delim.filter(|delim| !is_null_delimiter(delim)) {
      Some(delim) => {
        match delimiter_code_of(delim).and_then(|code| delimiter::var_delimiter(code, size, v, k)) {
          Some(sized) => sized,
          // (one with no delimiter code: its glyph)
          None => (delim.clone().get_size(None)?.0.value_of(), 0, 0),
        }
      },
      None => {
        let axis = delimiter::mathsy(22, size, k);
        match lookup_register("\\nulldelimiterspace", Vec::new())? {
          Some(RegisterValue::Dimension(space)) => (space.value_of(), axis, -axis),
          _ => (0, axis, -axis),
        }
      },
    };
    width += dw;
    height = height.max(dh);
    depth = depth.max(dd);
  }
  Ok((Dimension(width), Dimension(height), Dimension(depth)))
}

/// The delimiter code [`decorate_delimiter`] gave a fraction's delimiter.
fn delimiter_code_of(delim: &Digested) -> Option<u32> {
  match delim.data() {
    DigestedData::List(list) => match list.borrow().boxes.as_slice() {
      [only] => delimiter_code_of(only),
      _ => None,
    },
    DigestedData::Whatsit(whatsit) => match whatsit.borrow().get_property("delcode").as_deref() {
      Some(Stored::Int(code)) => Some(*code as u32),
      _ => None,
    },
    _ => None,
  }
}

/// Whether a fraction's delimiter is TeX's null delimiter `.`: the `hint` [`decorate_delimiter`] sets on
/// `\lx@left.`, or the bare `.` that `\genfrac`'s `\if.#1.` test passes on (amsmath.sty.ltxml:1035).
fn is_null_delimiter(delim: &Digested) -> bool {
  match delim.data() {
    DigestedData::List(list) => {
      matches!(list.borrow().boxes.as_slice(), [only] if is_null_delimiter(only))
    },
    DigestedData::Whatsit(whatsit) => whatsit.borrow().get_property_bool("hint"),
    DigestedData::TBox(tbox) => tbox.borrow().text == pin!("."),
    _ => false,
  }
}

/// [`generalized_frac_sizer`] over a constructor's arguments `num` and `den` (1-based, as `get_arg`), no delimiters:
/// TeX's size of Perl's `fracSizer` callers (latex_constructs.pool.ltxml:2411), OXIDIZED_DESIGN_DIVERGENCES 1508.
/// `style` is the fraction's own when the command sets one (`\tfrac`, `\dfrac`).
pub fn frac_sizer_of(
  num: usize,
  den: usize,
  style: Option<&'static str>,
) -> Option<definition::SizingClosure> {
  Some(Rc::new(move |w: &Whatsit| {
    match (w.get_arg(num), w.get_arg(den)) {
      (Some(top), Some(bottom)) => generalized_frac_sizer(w, style, top, bottom, None, None),
      _ => Ok(Default::default()),
    }
  }))
}

/// [`generalized_frac_sizer`] over the digested `top`, `bottom` and delimiter properties (`left`/`right` or
/// `open`/`close`) an `afterDigest` attaches: Perl's `fracSizer` of `top`/`bottom` (TeX_Math.pool.ltxml:1126) with
/// TeX's delimiters added (OD 1508).
pub fn frac_sizer_of_properties(
  left: &'static str,
  right: &'static str,
) -> Option<definition::SizingClosure> {
  Some(Rc::new(move |w: &Whatsit| {
    let part = |key: &str| match w.get_property(key).as_deref() {
      Some(Stored::Digested(d)) => Some(d.clone()),
      _ => None,
    };
    match (part("top"), part("bottom")) {
      (Some(top), Some(bottom)) => generalized_frac_sizer(
        w,
        None,
        &top,
        &bottom,
        part(left).as_ref(),
        part(right).as_ref(),
      ),
      _ => Ok(Default::default()),
    }
  }))
}

/// Size of a nucleus with stacked `\limits` scripts, as tex.web §750-751 `make_op` sets it: the widest of the three,
/// the base's height plus the stacked superscript, its depth plus the stacked subscript. `big_op_spacing1`-`5` are
/// cmex10's (0.111112, 0.166667, 0.2, 0.6, 0.1 em) at the base's size; the italic-correction shift and the axis
/// centring of a one-character nucleus (§749) are not modelled. Perl has no sizer here and sums the parts
/// (Whatsit.pm:252-255); OXIDIZED_DESIGN_DIVERGENCES #1328 (witness 0810.1785).
pub fn limits_sizer(
  base: Option<&Digested>,
  over: Option<&Digested>,
  under: Option<&Digested>,
) -> Result<(Dimension, Dimension, Dimension)> {
  let size_of = |b: Option<&Digested>| -> Result<Option<(i64, i64, i64)>> {
    Ok(match b {
      Some(b) => {
        let (w, h, d, ..) = b.clone().get_size(None)?;
        Some((w.value_of(), h.value_of(), d.value_of()))
      },
      None => None,
    })
  };
  let (bw, bh, bd) = size_of(base)?.unwrap_or_default();
  let em = base
    .and_then(|b| b.get_font().ok().flatten())
    .and_then(|f| f.get_size())
    .unwrap_or(10.0)
    * 65536.0;
  let spacing = |em_fraction: f64| (em_fraction * em).round() as i64;
  let (mut w, mut h, mut d) = (bw, bh, bd);
  if let Some((xw, xh, xd)) = size_of(over)? {
    // §751: shift_up = max(big_op_spacing3 - depth(x), big_op_spacing1), then big_op_spacing5 above.
    let shift_up = (spacing(0.2) - xd).max(spacing(0.111112));
    w = w.max(xw);
    h += spacing(0.1) + xh + xd + shift_up;
  }
  if let Some((zw, zh, zd)) = size_of(under)? {
    // §751: shift_down = max(big_op_spacing4 - height(z), big_op_spacing2), then big_op_spacing5 below.
    let shift_down = (spacing(0.6) - zh).max(spacing(0.166667));
    w = w.max(zw);
    d += spacing(0.1) + zh + zd + shift_down;
  }
  Ok((Dimension(w), Dimension(h), Dimension(d)))
}

/// A constructor's [`limits_sizer`] over its arguments `base`, `over` and `under` (1-based, as `get_arg`). An empty
/// script is still a script: `\overset{}{x}`'s `\limits^{}` adds its spacing (tex.web §1186).
pub fn limits_sizer_of(
  base: usize,
  over: Option<usize>,
  under: Option<usize>,
) -> Option<definition::SizingClosure> {
  Some(Rc::new(move |w: &Whatsit| {
    let arg = |n: Option<usize>| n.and_then(|n| w.get_arg(n));
    limits_sizer(arg(Some(base)), arg(over), arg(under))
  }))
}

fn script_sizer(
  script: &Digested,
  base_opt: Option<&Stored>,
  prev_opt: Option<&Stored>,
  op: &str,
  _pos: &str,
) -> Result<(Dimension, Dimension, Dimension)> {
  let script_size = script.clone().get_size(None)?;
  let (mut ws, hs, ds) = (
    script_size.0.value_of() as f64,
    script_size.1.value_of() as f64,
    script_size.2.value_of() as f64,
  );
  let (base_font_size, mathstyle) = if let Some(Stored::Digested(base)) = base_opt {
    let bfont = base.get_font()?;
    let fs = bfont.as_ref().and_then(|f| f.get_size()).unwrap_or(10.0);
    let ms = bfont
      .as_ref()
      .and_then(|f| f.mathstyle.as_deref().map(|s| s.to_string()))
      .unwrap_or_else(|| "text".to_string());
    (fs, ms)
  } else {
    let f = lookup_font().unwrap();
    let fs = f.get_size().unwrap_or(10.0);
    let ms = f
      .mathstyle
      .as_deref()
      .map(|s| s.to_string())
      .unwrap_or_else(|| "text".to_string());
    (fs, ms)
  };
  let (_wb, hb, db) = if let Some(Stored::Digested(base)) = base_opt {
    let base_size = base.clone().get_size(None)?;
    (
      base_size.0.value_of() as f64,
      base_size.1.value_of() as f64,
      base_size.2.value_of() as f64,
    )
  } else {
    let nominal_size = lookup_font().unwrap().get_nominal_size();
    (
      nominal_size.0.value_of() as f64,
      nominal_size.1.value_of() as f64,
      nominal_size.2.value_of() as f64,
    )
  };
  let w;
  let (mut h, mut d) = (0.0, 0.0);
  let cmsy_size = base_font_size as i64;
  let cmsy_name = format!("cmsy{}", cmsy_size);
  let get_font_dimen = |param: usize| -> f64 {
    let lookup = |name: &str| -> Option<f64> {
      STDMETRICS.get(name).and_then(|m| {
        if param > 0 && param <= m.parameters.len() {
          Some(m.parameters[param - 1])
        } else {
          None
        }
      })
    };
    lookup(&cmsy_name).or_else(|| lookup("cmsy")).unwrap_or(0.0) * base_font_size
  };
  let xheight = get_font_dimen(5);
  let inferred_pos = if let Some(Stored::Digested(base)) = base_opt {
    let base_pos = base
      .get_property("scriptpos")
      .map(|s| s.to_string())
      .unwrap_or_default();
    if base_pos.is_empty() {
      Cow::Borrowed("post")
    } else {
      let stripped: String = base_pos
        .chars()
        .take_while(|c| !c.is_ascii_digit())
        .collect();
      Cow::Owned(if stripped.is_empty() {
        base_pos
      } else {
        stripped
      })
    }
  } else {
    Cow::Borrowed("post")
  };
  if inferred_pos == "mid" {
    w = (ws - _wb).max(0.0);
    if op == "SUPERSCRIPT" {
      h = hb + ds + hs;
    } else {
      d = db + hs + ds;
    }
  } else {
    let wp = if let Some(Stored::Digested(prev)) = prev_opt {
      prev.get_width(None)?.unwrap_or_default().value_of() as f64
    } else {
      0.0
    };
    let scriptspace = lookup_register("\\scriptspace", Vec::new())
      .ok()
      .flatten()
      .map(|rv| match rv {
        RegisterValue::Dimension(d) => d.value_of() as f64,
        _ => 32768.0,
      })
      .unwrap_or(32768.0);
    ws += scriptspace;
    // (a subscript alone may stand wholly within the italic correction it removes)
    if op == "SUBSCRIPT"
      && let Some(Stored::Digested(base)) = base_opt
    {
      ws -= accent::subscript_closer_by(base)? as f64;
    }
    w = if prev_opt.is_some() {
      (ws - wp).max(0.0)
    } else {
      ws
    };
    if op == "SUPERSCRIPT" {
      let supshift = get_font_dimen(match mathstyle.as_str() {
        "display" => 13,
        "scriptscript" => 15,
        _ => 14,
      });
      h = hb.max(hs + (ds + xheight / 4.0).max(supshift));
    } else {
      let subshift = get_font_dimen(16);
      d = db.max(ds + (hs - xheight * 0.8).max(subshift));
    }
  }
  Ok((
    Dimension::new_f64(w),
    Dimension::new_f64(h),
    Dimension::new_f64(d),
  ))
}

/// amsmath.sty:744-749 `\dddot`, `\ddddot`: a thin space and `dots` full stops of the text font as the upper limit of
/// the argument, in a box 1.4pt below its foot (`\ex@` is 1pt), so §751 adds 1.6pt of height; 3pt where the argument is
/// the wider, since §715 `rebox` packs the box again, with no height below 0.
pub fn dots_over_sizer(dots: i64) -> Option<definition::SizingClosure> {
  Some(Rc::new(move |w: &Whatsit| {
    let (width, height, depth) = match w.get_arg(1) {
      Some(base) => {
        let (width, height, depth, ..) = base.clone().get_size(None)?;
        (width.value_of(), height.value_of(), depth.value_of())
      },
      None => (0, 0, 0),
    };
    let text = w.get_font()?.and_then(|font| font.text_style_size());
    let dot = Font {
      size: text,
      ..Font::text_default()
    }
    .compute_string_size(".", SymHashMap::default());
    let printed = (text.unwrap_or(10.0) * 65536.0 / 6.0) as i64 + dots * dot.0.value_of();
    let sinks = if printed < width { 0 } else { 14 * UNITY / 10 };
    let raised = 3 * UNITY - sinks;
    Ok((
      Dimension(width.max(printed)),
      Dimension(height + raised),
      Dimension(depth),
    ))
  }))
}

/// tex.web §1193 + §1064-1065 `off_save`: a math shift arriving while a group opened
/// INSIDE the math is still on top (`$\bm{\hat{m}$} b`, kblocks-doc.tex:207;
/// titlecaps' word-wrap splits `$x^2$` across its `{…}` groups) — TeX inserts
/// the missing `}`, closing the group, and re-reads the `$`. For a document
/// group in an inline formula outside alignments that is done here (OXIDIZED_DESIGN
/// #553, witness 2007.11971). Otherwise the group is typically a bounded constructor's
/// argument frame (`\bm{}` is `bounded`), which
/// its own digestion closes, so the math end is deferred to the moment the
/// group ends (`\aftergroup`), and the enclosing math stays well nested; the
/// two symmetric recoveries (`\endgroup` over math, `}` over math) live in
/// stomach.rs. Perl (Stomach.pm:367) reports the mismatch and leaves the
/// frame, leaking `<ltx:Math>` to the document root. pdflatex is clean on
/// the `\bm` shape (its argument is boxed), so this is a warning.
/// Guard: `perfect_kernel_batch56::math_end_inside_open_group_defers_to_group_end`.
fn end_math_or_defer(mode: &str, ender: &str) -> Result<()> {
  // An open `\left` group first gets its `\right.` (tex.web §1065); this ender's own whatsit then reverts as nothing.
  if lookup_string("MODE") == mode && close_open_left(Tokens!(T_CS!(ender))) {
    assign_value("lx@math@ender@reread", true, None);
    return Ok(());
  }
  if !is_value_bound("BOUND_MODE", Some(0)) && lookup_string("MODE") == mode {
    // tex.web §1193 `mmode+math_shift`: `cur_group` is not the math shift group, so §1064-1065 `off_save` inserts the
    // closer of the group the document opened inside the formula — `}` for `{`/`\bgroup` (a script group: `$S^{x$
    // hold.`, 2007.11971's `$d(S^{\si})$` with pst-all's `\si` eating the `}`; 1210.0368, 1907.09124, math9805003),
    // `\endgroup` for `\begingroup` — and reads the shift again, which ends the formula here. An Error, as TeX's and as
    // Perl's ("Attempt to end mode math"). Before, the end was deferred to that group's end, which an unbalanced paper
    // never reaches, and the rest of it was digested as math. OXIDIZED_DESIGN #553. Guard
    // `perfect_kernel_batch65n::math_shift_closes_a_group_opened_in_the_formula`.
    // (a display opened by `$$` too, its groups the author's: 1309.7562's `$$ H^k{X,\C/\Z) … $$`, a `{` typed for a
    // `(`, left the display open to the error limit — pdflatex 1 error)
    let reachable = if mode == "display_math" {
      formula_reachable(DISPLAY_FORMULA)
    } else {
      inline_formula_reachable()
    };
    if let Some(closer) = off_save_closer().filter(|_| reachable) {
      Error!(
        "expected",
        closer.to_string(),
        s!("Missing {closer} inserted"),
        s!("A math shift arrived inside a group opened in {mode}; the group is closed first.")
      );
      owe_inserted_closer(&closer);
      unread(Tokens::new(vec![closer, T_CS!(ender)]));
      assign_value("lx@math@ender@reread", true, None);
      return Ok(());
    }
    // Only for an author's inline formula every group inside which is one `off_save` closes (stomach.rs
    // `inline_formula_reachable`). The deferral stays for a frame LaTeXML's machinery opened, which TeX has no group
    // for: a bounded constructor's argument (`$\bm{\hat{m}$} b`), whose tokens TeX hands to a macro that typesets them
    // in a box of its own; for any formula in an alignment (`a &= {$b$}`, and math9805003's undefined `{Sb}` in an
    // `align*`, whose cell-template `$` closing the environment's `\begingroup` lost the whole alignment); and display
    // math.
    Warn!(
      "expected",
      "}",
      "Missing } inserted",
      s!(
        "A math shift arrived inside a group opened in {mode}; the math ends when the group does."
      )
    );
    // The deferred ender is the `@atgroup` twin (`end_math_at_group`): at the
    // group's end it closes the math if the frame is on top, re-defers once
    // more through a REAL TeX group (`{`/`\bgroup`/`\begingroup`, the groups
    // tex.web off_save would close), and otherwise reports the benign
    // "Attempt to end mode math" leaving the frame for the real closing `$`
    // (nicefrac's text-mode denominator `\nicefrac{1}{2$^{x}$}`,
    // nicefrac_sty.rs:64, egpeirce-doc.tex:1831 — with the raw ender it
    // re-deferred at every boundary and escaped past the math frame).
    // Guard: `perfect_kernel_batch56::deferred_math_end_never_escapes_the_math_frame`.
    push_value(
      "afterGroup",
      T_CS!(&s!("{}@atgroup", ender.trim_end_matches("@inserted"))),
    )?;
    return Ok(());
  }
  end_mode(mode)
}

/// Set by [`end_math_or_defer`] (state value `lx@math@ender@reread`, local to the `\left` group) when a math ender is
/// read again after an inserted `\right.`; the ender's whatsit, which stays in that group, takes it as `lx@reread`
/// and reverts as nothing.
fn take_ender_reread() -> bool {
  let reread = lookup_bool("lx@math@ender@reread");
  if reread {
    assign_value("lx@math@ender@reread", false, None);
  }
  reread
}

/// The reversion of a math ender: `shift`, or nothing for one read again after an inserted `\right.`.
fn ender_reversion(whatsit: &Whatsit, shift: Tokens) -> Tokens {
  if whatsit.get_property_bool("lx@reread") {
    Tokens!()
  } else {
    shift
  }
}

/// The deferred twin fires when the group that swallowed the math shift
/// ends. If the math frame is now on top, the mode ends; if not, the next
/// frame decides: a REAL TeX group (`{`, `\bgroup`, `\begingroup`) is one
/// tex.web §1131 `off_save` would close too, so the ender is deferred once
/// more to that group's end (titlecaps.sty:107 wraps a nested `\titlecap`
/// in `\bgroup…\egroup`, and its word scanner re-emits `$` two groups below
/// the math frame — titlecaps 3→10 errors in sweep 45); a constructor's
/// bounded argument frame is not a TeX group, and there the inner `$` is a
/// spurious re-entry the real outer `$` closes (nicefrac's text-mode
/// denominator, egpeirce), so the benign "Attempt to end mode" stays.
/// Guard: `perfect_kernel_batch56::deferred_math_end_walks_real_groups`.
fn end_math_at_group(mode: &str, twin: &str) -> Result<()> {
  if lookup_string("MODE") != mode {
    // A SECOND shift deferred in the same group is TeX's re-opener (`$…$`
    // inside the group: off_save ends the math, the next `$` starts it
    // again); its twin fires after the first one already closed the math,
    // so there is nothing left to end (titlecaps' scanner re-emits both
    // shifts of `$\backslash$` two groups deep).
    return Ok(());
  }
  if !is_value_bound("BOUND_MODE", Some(0))
    && lookup_string("MODE") == mode
    && let Some(t) = ::latexml_core::state::lookup_token_sym(::latexml_core::pin!("groupInitiator"))
    // by meaning: `\bgroup`, `\begingroup` or a `\let` copy (`\let\lb\bgroup`) opens the same group
    && (t.get_catcode() == Catcode::BEGIN || t.defined_as(&T_BEGIN!()) || t.defined_as(&T_CS!("\\begingroup")))
  {
    push_value("afterGroup", T_CS!(twin))?;
    return Ok(());
  }
  end_mode(mode)
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Math Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // NOT YET IMPLEMENTED !?!?!
  //----------------------------------------------------------------------
  // \muskipdef              c  creates a symbolic name for a \muskip register.
  // \muskip                 iq assigns <muglue> to a \muskip register.
  // \nonscript              c  ignores immediately following glue or kern in script and
  // scriptscript styles.
  // Should discard following skip/glue; for now a no-op stub.
  DefPrimitive!("\\nonscript", None);

  // \radical                c  makes a radical atom from the delimiter (27-bit number) and the math
  // field (tex.web §1163 `math_radical`). Perl leaves it unimplemented
  // (TeX_Math.pool.ltxml:28), and so undefined; then latex.ltx's
  // `\DeclareMathRadical` (latex.ltx:13650-13698) — `\let#1\radical`, then
  // `\in@{radical}{\meaning#1}` — raised "Command `\sqrtsign' already defined"
  // (fontmath.ltx:423) in every format build, and the dump carried `\sqrtsign`
  // undefined; a document's own `\radical` (arXiv 1012.3836, amstex's
  // `\def\sqrt#1{\radical"270370 {#1}}`) was an undefined macro. The delimiter
  // only picks the glyph, and LaTeXML's radical is `\sqrt`, so the math field is
  // scanned as tex.web §1151 `scan_math` does — the next non-blank non-`\relax`
  // expanded token: a braced subformula, or one character, or `\char`,
  // `\mathchar`, `\delimiter` with its number — and handed to the `\sqrt`
  // constructor under its private name (math_common.rs `\lx@radical@sqrt`: a
  // `\let\sqrt\sqrtsign` would otherwise loop). Known limit: an implicit
  // `\bgroup` opening the field is taken as a one-token field. A primitive, not a
  // macro: latex.ltx:13683 `\xdef#1{\radical"…\relax}` keeps it unexpanded, as
  // TeX does. Guards: `dump_gate_init::radical_is_a_primitive_radical`,
  // `dump_gate_init::radical_survives_a_let_sqrt`.
  DefPrimitive!("\\radical Number", sub[(_delimiter)] {
    if let Some(t) = read_field_start()? {
      let mut tokens = vec![T_CS!("\\lx@radical@sqrt")];
      if t.get_catcode() == Catcode::BEGIN {
        tokens.push(t);
      } else {
        tokens.extend([T_BEGIN!(), t]);
        if ["\\char", "\\mathchar", "\\delimiter"].iter().any(|cs| t.defined_as(&T_CS!(*cs))) {
          tokens.extend(Explode!(&read_number()?.value_of().to_string()));
          tokens.push(T_SPACE!());
        }
        tokens.push(T_END!());
      }
      unread(Tokens::new(tokens));
    }
  });

  //======================================================================
  // The next two sections are the basic LaTeXML Infrastructure for math.
  // There are several internal control sequences which need to be renamed!
  //======================================================================

  // Whether the next token is a math shift: tex.web §1138 (`init_math`, `get_token`) and §1197 (the second `$` closing
  // a display, `get_x_token`) test `cur_cmd=math_shift` — the token's meaning: a `$` of catcode 3, or any token `\let`
  // to one, as aastex's active `$` in a table (`\let$\savedollar`, aas_support_sty.rs; witness 2609.05675, whose
  // `$$` in a table cell opens a display). Perl compares the token itself (TeX_Math.pool.ltxml:50,65 `ifNext(T_MATH)`),
  // OXIDIZED_DESIGN_DIVERGENCES #450.
  fn next_is_math_shift() -> Result<bool> {
    let Some(token) = read_token()? else {
      return Ok(false);
    };
    let shift = token.defined_as(&T_MATH!());
    unread_one(token);
    Ok(shift)
  }

  // Decide whether we're going into or out of math, inline or display.
  Tag!("ltx:XMText", auto_open => true, auto_close => true);
  // This really should be T_MATH
  // and it should (or not) check for a second $ only if not in restricted horizontal mode!
  // (and then all the \lx@dollar@in@(text|math|normal)mode defns would not be needed.
  DefPrimitive!(T_CS!("\\lx@dollar@default"), None, {
    let mut op = "\\lx@begin@inline@math";
    {
      let mode = lookup_string_from_sym(pin!("MODE"));
      // tex.web §1065: a math shift meeting an open `\left` group inserts `\right.` and is read again.
      if (mode == "math" || mode == "display_math") && close_open_left(Tokens!(T_MATH!())) {
        return Ok(Vec::new());
      }
      if mode == "display_math" {
        // tex.web §1194-1197: the display ends (`fin_mlist`), THEN the token after the `$` is read expanded, in the enclosing
        // mode: a math shift completes `$$`, anything else is one Error and goes back (`back_error`). It is held while the
        // display ends, so what the group's end inserts comes after it (TeX's `unsave` follows the read). OD 1625.
        if display_ends_at_shift() {
          let follower = read_token()?;
          let boxes = invoke_token(&T_CS!("\\lx@end@display@math"))?;
          follower.into_iter().for_each(unread_one);
          let next = read_x_token(None, false, None)?;
          if !next.is_some_and(|t| t.defined_as(&T_MATH!())) {
            Error!(
              "expected",
              "$",
              "Missing $ closing display math.\nThe display ends here, as if $$ had been typed."
            );
            next.into_iter().for_each(unread_one);
          }
          return Ok(boxes);
        }
        // Elsewhere (an environment's display, an alignment cell, a group or a constructor's argument open in the
        // display) Perl's reading stays: the follower read by `get_x_token` in the display's mode (a macro may produce
        // it, arXiv 2110.14271), and a lone `$` ignored (TeX_Math.pool.ltxml:49-60).
        let next = read_x_token(None, false, None)?;
        let shift = next.is_some_and(|t| t.defined_as(&T_MATH!()));
        if let Some(t) = next.filter(|_| !shift) {
          unread_one(t);
        }
        if shift {
          op = "\\lx@end@display@math";
        } else {
          Error!(
            "expected",
            "$",
            "Missing $ closing display math.\nIgnoring; expect to be in wrong math/text mode."
          );
          op = "";
        }
      } else if mode == "math" {
        // Perl L62: `elsif ($mode eq 'math')` — because beginMode("inline_math")
        // maps to MODE="math" via bindable_mode. NOT "inline_math".
        op = "\\lx@end@inline@math";
      } else {
        // Perl: only check for $$ when within a vertical bound mode (TeX_Math.pool.ltxml:65); a mode-less environment's
        // body reads the mode it was begun in, as `\[` does (`display_bound_vertical`, OXIDIZED_DESIGN_DIVERGENCES #1284).
        if display_bound_vertical() && next_is_math_shift()? {
          read_token()?;
          op = "\\lx@begin@display@math";
        }
      }
    }
    if !op.is_empty() {
      Ok(invoke_token(&T_CS!(op))?)
    } else {
      Ok(Vec::new())
    }
  });
  // Let this be the default, conventional $
  Let!(T_MATH!(), T_CS!("\\lx@dollar@default"));
  // Obsolete aliases
  Let!("\\lx@dollar@in@normalmode", "\\lx@dollar@default");

  //======================================================================
  // Math mode in special cases: math alignments, or perverse equations for ...$text$...
  // In Perl, \lx@dollar@in@textmode is now aliased to \lx@dollar@default.
  Let!("\\lx@dollar@in@textmode", "\\lx@dollar@default");
  // Note that $ within a math alignment (eg array environment),
  // switches to text mode! There's no $$ for display math.

  // This one is for $ appearing within an alignment that's already math.
  // This should switch to text mode (because it's balancing the hidden $
  // wrapping each alignment cell!!!!!!)
  // However, it should be like a normal $ if it's inside something like \mbox
  // that itself makes a text box!!!!!!
  // Thus, we need to know at what boxing level we started the last math or text.
  // This is all complicated by the need to know _how_ we got into or out of math mode!
  // Gawd, this is awful!
  // NOTE: Probably the most "Right" thing to do would be to process
  // alignments in text mode only (like TeX), sneaking $'s in where needed,
  // but then afterwards, morph them into math arrays?
  // This would be complicated by the need to hide these $ from untex.
  DefPrimitive!(T_CS!("\\lx@dollar@in@mathmode"), None, {
    let level = get_boxing_level();
    if lookup_int("MATH_ALIGN_$_BEGUN") == (level as i64) {
      // If we're begun making _something_ with $.
      let l = if lookup_bool_sym(pin!("IN_MATH")) {
        // But we're somehow in math?
        invoke_token(&T_CS!("\\lx@end@inline@math"))
      } else {
        invoke_token(&T_CS!("\\lx@end@inmath@text"))
      };
      assign_value("MATH_ALIGN_$_BEGUN", 0, None); // Reset this AFTER finishing the something
      l
    } else {
      assign_value("MATH_ALIGN_$_BEGUN", level + 1, None); // Note that we've begun something
      if lookup_bool_sym(pin!("IN_MATH")) {
        // If we're "still" in math
        invoke_token(&T_CS!("\\lx@begin@inmath@text"))
      } else {
        invoke_token(&T_CS!("\\lx@begin@inline@math"))
      }
    }
  });
  // `$` in a line TeX builds as an `\hbox` and our binding digests in a vertical mode (tabbing, latex.ltx:16455): in
  // the line's own box `$$` is an empty formula, in a vertical box inside it a display (tex.web §1138; 1110.2216).
  DefPrimitive!("\\lx@dollar@in@hbox@line", {
    let op = if !lookup_bool_sym(pin!("IN_MATH")) && in_hbox_line() {
      "\\lx@begin@inline@math"
    } else {
      "\\lx@dollar@default"
    };
    invoke_token(&T_CS!(op))
  });
  // `$` in a formula set in an `\hbox` ([`\lx@math@in@hbox`] below): in a vertical box opened inside it (a `\parbox`)
  // it is TeX's plain `$` again, for as long as the group it stands in.
  DefPrimitive!("\\lx@dollar@in@hbox@math", {
    let op = if !lookup_bool_sym(pin!("IN_MATH")) && display_bound_vertical() {
      let_i(&T_MATH!(), &T_CS!("\\lx@dollar@default"), None);
      "\\lx@dollar@default"
    } else {
      "\\lx@dollar@in@mathmode"
    };
    invoke_token(&T_CS!(op))
  });
  // A math that TeX sets inside a box of its own, `\hbox{$…$}`, where an author's `$` ends that math and the next
  // `$` begins it again, the text between them set in the box (tex.web §1193 `after_math` back in restricted
  // horizontal mode, §1138 `init_math` there): amsmath's display under `\if@fleqn` (amsmath.sty:2794-2812
  // `\mathdisplay`'s `\hbox to\displaywidth\bgroup … $\displaystyle`, amsmath_sty.rs `\lx@mathdisplay@hook`),
  // proof.sty's label, conclusion and premises (proof.sty:160-166 `\hbox{$#1$}`, the `$##$` cells; proof_sty.rs),
  // accents.sty's under-accent (accents.sty:206-213 `\cc@uaccentset`, `\hbox{$…#1$}`; accents_sty.rs), fleqn.clo's,
  // iopart's and pasj's `{equation}` (fleqn.clo:92-103; fleqn_sty.rs `math_displays_in_hbox`), amsbsy's `\boldsymbol`
  // (amsbsy.sty:28-36; bm_sty.rs `bold_math`; 73b: cond-mat0202518, 1905.11073, 2311.01721, 2508.01295), empheq's
  // `left`/`right` box (empheq.sty:147-149 `\savebox…{$…$}`; empheq_sty.rs `\lx@empheq@box`; 2111.01827). Here the
  // math is the enclosing formula's, so `$` takes the meaning it has in a math alignment cell, which balances the
  // cell's hidden `$` the same way: the first opens in-math text, the next ends it (`\lx@dollar@in@mathmode`), and a
  // `$…$` inside a text box of that math (`\mbox{$x$}`) is still a formula. Local to the group of the math.
  // Perl has no such frame and errs "Missing $ closing display math" twice (KNOWN_PERL_ERRORS #907). Witnesses: the
  // rc_struct3 E1 sample (agent_reports/2026-10-17_rc_struct3.md). Guards
  // `perfect_kernel_batch69c::{dollar_in_an_amsmath_fleqn_display_is_text, dollar_in_proof_and_accents_hbox_math_is_text,
  // dollar_in_a_display_still_errs}`.
  DefPrimitive!("\\lx@math@in@hbox", {
    if lookup_bool_sym(pin!("IN_MATH")) {
      let_i(&T_MATH!(), &T_CS!("\\lx@dollar@in@hbox@math"), None);
      assign_value("MATH_ALIGN_$_BEGUN", 0, None);
    }
  });
  // The same for one argument, in a hidden group of its own (`\lx@hidden@bgroup`, no braces in the `tex`), so the `$`
  // keeps its meaning after it: a binding's argument may be digested in no group of its own (proof.sty's `\infer`
  // parts, digested as an `\lx@dual`'s arguments: 1805.04852, 2009.04437, 2504.10800 `$\vcenter{\infer[(R)]{A}{B}}$`).
  DefMacro!(
    "\\lx@math@in@hbox@group{}",
    "\\lx@hidden@bgroup\\lx@math@in@hbox #1\\lx@hidden@egroup"
  );
  // The same for a constructor's argument, declared in its prototype (mathtools' `\mathmakebox[Dimension][]
  // HBoxMathContents`), with no group in the `tex` and no boxing level of its own (as amsmath's `\boxed`).
  DefParameterType!(HBoxMathContents, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "HBoxMathContents")? },
  predigest => sub[arg] {
    let mut body = vec![T_CS!("\\lx@math@in@hbox")];
    if let ArgWrap::Tokens(argument) = arg {
      body.extend(argument.unlist());
    }
    begingroup();
    let digested = digest(Tokens::new(body));
    endgroup()?;
    digested.map(Some) },
  reversion => sub[arg, _inner, _extra] {
    let mut t: Vec<Token> = vec![T_BEGIN!()];
    t.extend(arg);
    t.push(T_END!());
    Ok(Tokens::new(t))
  });
  //======================================================================
  // For inserting (non-trivial?) text while in math mode
  DefConstructor!("\\lx@begin@inmath@text",
    "<ltx:XMText>#body</ltx:XMText>",
    // alias => T_MATH ? do we support that ?
    alias => "$",
    // Perl: beginMode('restricted_horizontal') — NOT 'text'
    before_digest => sub { begin_mode("restricted_horizontal")?; },
    // An empty text (`$$` in a math TeX sets in a box, bm's `\boldsymbol{e^+e^-$$\rightarrow$$J/\psi}`: a formula
    // ends and the next begins, 2506.20975) is no operand: dropped — the text just built, the last child if an `ltx:XMText`. Guard `perfect_kernel_batch73b::dollar_in_boldsymbol_is_text`.
    after_construct => sub[document, _whatsit] {
      if let Some(node) = document.get_node().get_last_child()
        && node.get_first_child().is_none()
        && document::with_node_qname(&node, |qn| qn == "ltx:XMText")
      {
        document.remove_node(node);
      }
    },
    capture_body => true
  );
  DefConstructor!("\\lx@end@inmath@text", "", alias => "$",
    before_digest => sub { end_mode("restricted_horizontal")?; });
  //======================================================================
  // Effectively these are the math hooks, redefine these to do what you want with math?
  // Perl TeX_Math.pool.ltxml L124-137 — DefConstructorI baseline. NOTE: this is the
  // TeX-pool version without xml:id; latex_constructs.rs:4953 redefines it with
  // xml:id='#id' and RefStepID('equation') for LaTeX numbering.
  DefConstructor!("\\lx@begin@display@math",
    "<ltx:equation><ltx:Math mode='display'><ltx:XMath>#body</ltx:XMath></ltx:Math></ltx:equation>",
    reversion    => Tokens!(T_MATH!(), T_MATH!()),
    before_digest => {
      // Perl: $_[0]->enterHorizontal; (TeX_Math.pool.ltxml line 134)
      enter_horizontal();
      let in_alignment = lookup_alignment().is_some();
      // begin_mode handles \everydisplay injection (Stomach.pm lines 504-507)
      begin_mode("display_math")?;
      // (the display a math shift ends through the groups opened in it, outside alignments: `DISPLAY_FORMULA`; its
      // value the body's boxing level, read by `display_ends_at_shift`)
      if !in_alignment {
        assign_frame_value(DISPLAY_FORMULA, get_boxing_level() as i64);
        record_formula_input();
      }
    },
    // Perl #2798: display math carries padtop=\abovedisplayskip,
    // padbottom=\belowdisplayskip — the S5 padding mechanism adds these to the
    // equation box's computed height/depth.
    properties   => sub[_args] {
      let mut props = stored_map!("mode" => "display_math");
      if let Some(rv) = lookup_register("\\abovedisplayskip", Vec::new())? {
        props.insert("padtop", Stored::from(rv));
      }
      if let Some(rv) = lookup_register("\\belowdisplayskip", Vec::new())? {
        props.insert("padbottom", Stored::from(rv));
      }
      Ok(props)
    },
    capture_body => true);

  DefConstructor!(T_CS!("\\lx@end@display@math"), None, None,
  reversion => sub[whatsit, _args] { Ok(ender_reversion(whatsit, Tokens!(T_MATH!(),T_MATH!()))) },
  before_digest => { end_math_or_defer("display_math", "\\lx@end@display@math")?; },
  after_digest => sub[whatsit] {
    if take_ender_reread() { whatsit.set_property("lx@reread", true); }
    Ok(Vec::new())
  });

  // Perl TeX_Math.pool.ltxml L142-153: DefConstructorI with NO xml:id,
  // beforeDigest = enterHorizontal + beginMode('math'),
  // properties = { mode => 'math' }, captureBody = 1.
  DefConstructor!("\\lx@begin@inline@math",
    "<ltx:Math mode='inline'><ltx:XMath>#body</ltx:XMath></ltx:Math>",
    reversion    => Tokens!(T_MATH!()),
    before_digest => {
      enter_horizontal();
      let in_alignment = lookup_alignment().is_some();
      clear_ignore_flag();
      begin_mode("math")?;
      // The formula `insert_dollar_sign` ends (tex.web §1046-1047) and a math shift ends through the groups opened in
      // it (§1193 + §1064-1065) — outside alignments only: a cell's `$` may be its template's (`align*`'s
      // `$\displaystyle…$`), and math9805003's undefined `{Sb}` in an `align*`, whose template `$` closed the
      // environment's `\begingroup`, lost the whole alignment. OXIDIZED_DESIGN #553.
      if !in_alignment {
        assign_frame_value(INLINE_FORMULA, true);
        record_formula_input();
      }
    },
    properties   => { stored_map!("mode" => "math") },
    capture_body => true);
  DefConstructor!(T_CS!("\\lx@end@inline@math"), None, None,
    before_digest => { end_math_or_defer("math", "\\lx@end@inline@math")?; },
    after_digest => sub[whatsit] {
      if take_ender_reread() { whatsit.set_property("lx@reread", true); }
      Ok(Vec::new())
    },
    reversion    => sub[whatsit, _args] { Ok(ender_reversion(whatsit, Tokens!(T_MATH!()))) }
  );
  // The `$` tex.web §1047 `insert_dollar_sign` inserts (stomach.rs `insert_dollar_sign`): the inline math ender,
  // reverting to nothing — the author wrote no `$` there. OXIDIZED_DESIGN #553.
  DefConstructor!(T_CS!("\\lx@end@inline@math@inserted"), None, None,
    before_digest => { end_math_or_defer("math", "\\lx@end@inline@math@inserted")?; },
    after_digest => sub[whatsit] {
      if take_ender_reread() { whatsit.set_property("lx@reread", true); }
      Ok(Vec::new())
    },
    reversion    => Tokens!()
  );
  // Its display twin (stomach.rs `insert_dollar_sign`): the display ends, then TeX's second Error — the token after the
  // inserted `$` is no `$` (tex.web §1197 "Display math should end with $$"). OD 1625.
  DefConstructor!(T_CS!("\\lx@end@display@math@inserted"), None, None,
    before_digest => { end_math_or_defer("display_math", "\\lx@end@display@math@inserted")?; },
    after_digest => sub[whatsit] {
      if take_ender_reread() {
        whatsit.set_property("lx@reread", true);
      } else {
        Error!("expected", "$", "Missing $ closing display math.\nThe display ends here, as if $$ had been typed.");
      }
      Ok(Vec::new())
    },
    reversion    => Tokens!()
  );
  // The deferred twins (see `end_math_or_defer` / `end_math_at_group`).
  DefConstructor!(T_CS!("\\lx@end@inline@math@atgroup"), None, None,
    before_digest => { end_math_at_group("math", "\\lx@end@inline@math@atgroup")?; },
    reversion    => Tokens!(T_MATH!())
  );
  DefConstructor!(T_CS!("\\lx@end@display@math@atgroup"), None, None,
    before_digest => { end_math_at_group("display_math", "\\lx@end@display@math@atgroup")?; },
    reversion    => Tokens!(T_MATH!(), T_MATH!())
  );

  // Same as add_TeX, but add the code from the body of the object.
  Tag!("ltx:Math", after_close => sub[document, node] {
    if !node.has_attribute("tex") {
      // only do this once.

      let tex_opt = match document.get_node_box(node) { Some(ref tbox) => {
        match tbox.get_body()? { Some(body) => {
          set_dual_branch("presentation");
          let tex = body.untex()?;
          expire_dual_branch();
          set_dual_branch("content");
          let ctex = body.untex()?;
          expire_dual_branch();
          if ctex != tex {
            document.set_attribute(node, "content-tex", &ctex)?;
          }
          Some(tex)
        } _ => {
          None
        }}
      } _ => {
        None
      }};
      if let Some(tex_string) = tex_opt {
        document.set_attribute(node, "tex", &tex_string)?;
      }
    }
  });

  Tag!("ltx:Math", after_close => sub[document, node] {
    cleanup_math(document, node.clone())?;
  });

  //======================================================================
  // General
  //----------------------------------------------------------------------
  // \everydisplay         pt holds tokens inserted at the start of every switch to display math
  // mode. \everymath            pt holds tokens inserted at the start of every switch to math
  // mode.
  DefRegister!("\\everymath", Tokens!());
  DefRegister!("\\everydisplay", Tokens!());

  // Almost like a register (and \countdef), but different...
  // (including the preassignment to \relax!)
  //
  // Perl TeX_Math.pool.ltxml:576-580: the box of the character, as a `\mathchardef` token's.
  DefPrimitive!("\\mathchar Number", sub[(number)] {
    let props = decode_math_char(number.value_of() as u16, None)?;
    let reversion = Tokens!(T_CS!("\\mathchar"), number.revert()?, T_CS!("\\relax"));
    Ok(props.into_number_box(reversion).into_iter().collect::<Vec<Digested>>())
  });

  DefConstructor!("\\delimiter Number",
  "?#glyph(?#isMath(<ltx:XMTok role='#role' ?#name(name='#name')\
   ?#stretchy(stretchy='#stretchy')>#glyph</ltx:XMTok>)(#glyph))",
  after_digest => sub[whatsit] {
    let mut n = whatsit.get_arg(1).unwrap().value_of();
    n >>= 12;    // Ignore 3 rightmost digits and treat as \mathchar
    set_math_char(whatsit, &decode_math_char(n as u16, None)?);
    Ok(Vec::new())
  });

  // Almost like a register, but different...
  DefPrimitive!("\\mathchardef RedefinableToken SkipSpaces", sub[(newcs)] {
    // Let w/o AfterAssignment
    let means_relax = lookup_meaning(&TOKEN_RELAX).unwrap();
    assign_meaning(&newcs, means_relax, None);
    // tex.web §405 `scan_optional_equals`, expanding (see `\chardef`).
    read_keyword(&["="])?;
    let mut value = read_number().unwrap_or_default().value_of();
    // tex.web §436
    if !(0..=32_767).contains(&value) {
      Error!("unexpected", "<number>", s!("Bad mathchar ({value}): it must be between 0 and 32767; changed to 0"));
      value = 0;
    }
    install_definition(Register::new_math_chardef(newcs, Some(Number::new(value).into())), None);
    after_assignment()?;
    Ok(Vec::new())
  });

  // Perl: DefConstructor('\mathaccent Number Digested', ..., afterDigest => sub { ... })
  DefConstructor!("\\mathaccent Number Digested",
  "<ltx:XMApp><ltx:XMTok role='#accrole' name='#name' stretchy='#stretchy'>#glyph</ltx:XMTok><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>",
  sizer => sub[whatsit] { accent::accent_size(whatsit) },
  after_digest => sub[whatsit] {
    let n = whatsit.get_arg(1).unwrap().value_of();
    whatsit.set_property(accent::ACCENT_CODE, n);
    let props = decode_math_char(n as u16, None)?;
    if let Some(glyph) = props.glyph {
      let glyph_string = glyph.to_string();
      let acc_props = tex_character::unicode_accent(&glyph_string);
      // Perl: $glyph = $acc_props{unwrapped} if $acc_props{unwrapped};
      let display_glyph = if let Some(ap) = acc_props {
        if !ap.unwrapped.is_empty() { ap.unwrapped.to_string() } else { glyph_string.clone() }
      } else { glyph_string.clone() };
      let accrole = acc_props.map(|ap| ap.role).unwrap_or("OVERACCENT");
      let name = acc_props.map(|ap| ap.name);
      // Perl: $$acc_props{stretchy} || 'false'
      let stretchy = "false";
      whatsit.set_property("glyph", pin(&display_glyph));
      let font = props.font.as_ref().unwrap().specialize(&display_glyph);
      whatsit.set_property("font", font);
      if let Some(warning) = props.absorb_warning {
        whatsit.set_property(document::ABSORB_WARNING_PROPERTY, warning);
      }
      whatsit.set_property("accrole", accrole);
      if let Some(n) = name {
        whatsit.set_property("name", n);
      }
      whatsit.set_property("stretchy", stretchy);
    }
  });

  // Only used for active math characters, so far
  DefRegister!("\\mathcode Number", Number::new(0),
    getter => sub[args] {
      let ch_code = args.remove(0).expect_number().value_of();
      let ch = char::from_u32(ch_code as u32).unwrap_or('\0');
      // Avoid `ch.to_string()` alloc per call — encode_utf8 writes into
      // a stack buffer and returns a borrowed &str. `\mathcode` is read
      // per math-token during tokenization.
      let mut buf = [0u8; 4];
      let key = ch.encode_utf8(&mut buf);
      // The whole 15-bit code (tex.web §1151: up to "8000), not its low byte:
      // `\mathcode`\'` is "8000 (plain.tex:88), and read back as 0 it sent
      // babel's `\initiate@active@char{'}` (babel.def:1347-1351) down the
      // branch where the active `'` stands for itself — `$x'$` under
      // czech/slovak looped to the conditional limit (arXiv 2605.05181,
      // 2605.16660; Perl reads the full code).
      let code = match lookup_mathcode(key) {
        None => ch_code,
        Some(code) => i64::from(code),
      };
      Number!(code)
    },    // defaults to the char's code itself
    setter => sub[value, scope, args] {
      let ch_code = args.remove(0).expect_number().value_of();
      let ch = char::from_u32(ch_code as u32).unwrap_or('\0');
      assign_mathcode(ch, value.value_of() as u16, scope);
    }
  );

  // Perl default is -1 ("no delimiter code assigned"); IniTeX's `\delcode`.` is 0, the null delimiter (tex.web
  // §240). A code is 24 bits (§1160): `\the\delcode`(` is 164608 ("028300), a negative one is stored as `u32::MAX`.
  DefRegister!("\\delcode Number", Number::new(-1),
  getter=> sub[args] {
    let ch = args[0].value_of() as u8 as char;
    let code = match lookup_delcode(ch) {
      Some(code) if code <= 0xFF_FFFF => i64::from(code),
      Some(_) => -1,
      None if ch == '.' => 0,
      None => -1,
    };
    Number::new(code)
  },
  setter => sub[value, scope, args] {
    let code = u32::try_from(value.value_of()).unwrap_or(u32::MAX);
    assign_delcode(args[0].value_of() as u8 as char, code, scope);
  });
  // Perl #2772: \fam with getter/setter for fontfamily state.
  // Reader uses with_value to avoid a Stored::clone on the
  // Int/Number cases (both Copy). Hot during math-mode font switches.
  DefRegister!("\\fam", Number!(-1),
  getter => {
    let fam = with_value("fontfamily", |v| match v {
      Some(Stored::Int(i)) => *i,
      Some(Stored::Number(n)) => n.0,
      _ => -1,
    });
    Some(RegisterValue::Number(Number::new(fam)))
  },
  setter => sub[value, scope, _args] {
    assign_value("fontfamily", Stored::from(value.value_of()), scope);
  });

  //======================================================================
  // TeX-level grammatical roles
  //----------------------------------------------------------------------
  // \mathbin                c  assigns class 2 (binary operation) to the following character or
  // subformula. \mathclose              c  assigns class 5 (closing) to the following character
  // or subformula. \mathinner              c  makes an inner atom holding the math field.
  // \mathop                 c  assigns class 1 (large operator) to following character or
  // subformula. \mathopen               c  assigns class 4 (opening) to following character or
  // subformula. \mathord                c  assigns class 0 (ordinary) to following character or
  // subformula. \mathpunct              c  assigns class 6 (punctuation) to following character
  // or subformula. \mathrel                c  assigns class 3 (relation) to following character
  // or subformula.

  // Is XMWrap the right thing to wrap with (instead of XMArg)?
  // We can't really assume that the stuff inside is sensible math.
  // NOTE that \mathord and \mathbin aren't really right here.
  // We need a finer granularity than TeX does: an ORD could be several things,
  // a BIN could be a MULOP or ADDOP.
  // AND, rarely, they're empty.... Is it wrong to drop them?
  // Perl: adjustMathRole — wraps content in XMWrap, conditionally sets role
  // If single child already has an acceptable sub-role, DON'T override
  // Perl: '\math<class> Digested' — TeX_Math.pool.ltxml L689-697.
  // Using `Digested` (single math atom) instead of `{}` (Plain token-list)
  // avoids spurious expansion of conditionals when there is no `{` after
  // the CS. Min repro: `$\mathopen\ifcase 1 \oo\or\big(\or\Big(\else\oo\fi(x)$`
  // — Plain mis-evaluated `\oo` (case 0); Digested follows the chosen
  // branch correctly. See SYNC_STATUS Sec.5 math0004127 row.
  DefConstructor!("\\mathord Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "ID", None)?;
  }, bounded => true);
  // A macro's undelimited argument with the braces it was written in, or put in a pair where it is one character.
  DefParameterType!(BracesKept, sub[_inner, _extra] {
    skip_spaces()?;
    let braced = if_next(T_BEGIN!())?;
    let argument = read_plain_argument(None)?;
    match argument {
      ArgWrap::Tokens(ref tokens)
        if braced || tokens.unlist_ref().first().is_none_or(|start| !start.is_active_or_cs()) =>
      {
        Ok(ArgWrap::Tokens(Tokens!(T_BEGIN!(), tokens.clone(), T_END!())))
      },
      argument => Ok(argument),
    }
  });

  // \mathop kept as `{}` (Plain) — switching to `Digested` introduces an extra
  // wrap layer that disturbs `scriptpos` depth-counting (regresses
  // tests/math/testscripts: `mid2`/`post2` → `mid3`/`post3` for nested
  // `\mathop{\mathop{A}…}…`). Perl uses `Digested` here too, so the
  // remaining gap with Perl is in our depth-counting heuristic, not
  // here. Revisit once `scriptpos` is computed Perl-faithfully.
  // (in a cell whose own `}` closed the template's `{`, the template's `}` closes the field, tex.web §1151-1153, so it
  // is read as `Digested` there: as an argument it took the `\\` and the rows after it; KNOWN_PERL_ERRORS #908)
  // (a field that starts with a command is read as `Digested` too, the command taking its own arguments:
  // `\mathop\mathrm{arg}`, 2503.17701, 1709.00388)
  DefParameterType!(MathField, sub[_inner, _extra] {
      if template_brace_closed_by_cell() {
        return Ok(ArgWrap::None);
      }
      let Some(start) = read_field_start()? else {
        return Ok(ArgWrap::None);
      };
      let takes_arguments = start.is_active_or_cs()
        && lookup_definition(&start)?.is_some_and(|defn| {
          defn.get_parameters().is_some_and(|params| !params.get_parameters().is_empty())
        });
      unread_one(start);
      if takes_arguments {
        Ok(ArgWrap::None)
      } else {
        read_plain_argument(None)
      }
    },
    predigest => sub[arg] {
      if matches!(arg, ArgWrap::None) {
        Ok(Some(digest_live_argument()?.into()))
      } else if is_implicit_begin_group(&arg) {
        // `\mathop\bgroup…\egroup` (nath's `` `word ``, 1206.0321): the group is read live, as a `{}` argument's is
        Ok(invoke_token(&T_BEGIN!())?.into_iter().next())
      } else {
        Ok(Some(arg.be_digested()?))
      }
    },
    reversion => sub[arg, inner, _extra] { revert_plain_argument(arg, inner) });
  DefConstructor!("\\mathop MathField", sub[document, args, props] {
    let sp = props.get("scriptpos").map(|v| v.to_string());
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "BIGOP", sp.as_deref())?;
  },
    bounded => true,
    properties => {
      let pos = if lookup_font().is_some_and(|f|
        f.mathstyle.as_deref() == Some("display"))
      { "mid" } else { "post" };
      Ok(stored_map!("scriptpos" => pos))
    });
  DefConstructor!("\\mathbin Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "BINOP", None)?;
  }, bounded => true);
  DefConstructor!("\\mathrel Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "RELOP", None)?;
  }, bounded => true);
  DefConstructor!("\\mathopen Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "OPEN", None)?;
  }, bounded => true);
  DefConstructor!("\\mathclose Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "CLOSE", None)?;
  }, bounded => true);
  DefConstructor!("\\mathpunct Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "PUNCT", None)?;
  }, bounded => true);
  DefConstructor!("\\mathinner Digested", sub[document, args, _props] {
    adjust_math_role(document, args.first().and_then(|a| a.as_ref()), "ATOM", None)?;
  }, bounded => true);

  //======================================================================
  // Delimiters
  //----------------------------------------------------------------------
  // \left     c  makes TeX calculate the size of the delimiter needed at the left of a subformula.
  // \right    c  makes TeX calculate the size of the delimiter needed at the right of a subformula.

  // This duplicates in slightly different way what DefMath has put together.
  // [duplication seems like a bad idea!]

  // TODO ?
  // # With new treatment of Simple Symbols as just Box's with assigned attributes,
  // # we're not getting whatsits, and so we're not looking them up the same way!!!
  // # TEMPORARILY (?) hack the Delimiter map
  // foreach my $entry (values %DELIMITER_MAP) {
  //   $DELIMITER_MAP{ $$entry{char} } = $entry; }
  // sub lookup_delimiter {
  //   my ($delim) = @_;
  //   return $DELIMITER_MAP{$delim}; }
  // TeX's `\left`, `\middle` and `\right` are one unexpandable command, `left_right` (tex.web §1188), which scans its
  // delimiter when it executes (§1160 `scan_delimiter`, the `DelimiterToken` parameter: [`scan_delimiter`]). `\left`
  // opens a `math_left_group` (§1191 `push_math`); `\middle` and `\right` require it (§1191-1192). Perl's `\left` is
  // the same constructor (`DefConstructor('\left TeXDelimiter')`, TeX_Math.pool.ltxml:773-778); its group is the
  // `\lx@hidden@bgroup` read next, so the delimiter is digested before the group opens, and that group carries the
  // group code `\left` (`\lx@math@left@group`, K9's `lx@group@code`). Until 65d `\left` was an expandable macro
  // reading its delimiter by XToken: every reader that looks ahead expanded it — an `\xymatrix` cell scanner expanded
  // `\left\{` and desynchronized its conditionals (X1, 62 Fatal:Timeout:IfLimit in run 336; witnesses 0705.0452
  // 0802.0663 0804.1292 0809.0095 0903.4903), `\edef` stored its expansion, and a `\let\@left\left` copy re-emitted
  // the trampoline (2605.21750, Fatal:Timeout:PushbackLimit). The macro existed because the Rust `TeXDelimiter` could
  // neither read one token nor invoke `\delimiter` to consume its number (WISDOM #41, the case
  // tests/parse/parens.tex:43 `\left\delimiter"426830A {a \over b} \right\delimiter"526930B`); §1160 scans that number
  // at the token level, and a `}` met where the delimiter belongs is put back unconsumed (1207.4709's END-peek, which
  // the `\big` reader keeps). OXIDIZED_DESIGN #530. Guards `perfect_kernel_batch65d::*`;
  // `perfect_kernel_batch56::let_at_left_left_does_not_loop`.
  // (its null delimiter's hint says it is a `\left`'s: a sign after it is the first atom of the list, unary in TeX,
  // where a bare `\big.`'s hint is an Ord box's; `latexml_math_parser::util::filter_hints`, 2003.06694)
  DefConstructor!("\\left DelimiterToken",
    "?#char(?#inmath(<ltx:XMTok role='#role' name='#name' ?#meaning(meaning='#meaning') stretchy='#stretchy' ?#role_side(role_side='#role_side')>#char</ltx:XMTok>)(#char))\
      (?#hint(?#inmath(<ltx:XMHint _left_delimiter='true'/>)())(#1))",
    after_digest => sub[whatsit] {
      decorate_delimiter(whatsit, DelimiterSide::Left)?;
      mark_left_right(whatsit, "left");
      unread(Tokens::new(vec![T_CS!("\\lx@hidden@bgroup"), T_CS!("\\lx@math@left@group")]));
      Ok(Vec::new())
    },
    after_construct => sub[document, whatsit] { stretch_delimiter(document, whatsit)?; });

  // tex.web §1191 `push_math(math_left_group)`: the group `\left` opens is the `\lx@hidden@bgroup` that follows it,
  // and this, the first thing digested inside it, records its group code — and the input the `\left` was read in, so
  // that only that input's end closes the group (stomach.rs `close_left_group_at_input_end`; 2605.02768, 2606.01486).
  DefPrimitive!("\\lx@math@left@group", sub[_args] {
    assign_frame_value("lx@group@code", Stored::Token(T_CS!("\\left")));
    record_left_group_input();
  });

  // \lx@hidden@egroup@right: like \lx@hidden@egroup, but softer about missing \left
  DefConstructor!("\\lx@hidden@egroup@right", "",
    after_digest => {
      if is_value_bound("MODE", Some(0)) // Last stack frame was a mode switch!?!?!
        || lookup_bool_sym(pin!("groupNonBoxing")) { // or group was opened with \begingroup
        Error!("unexpected", "\\right", "Unbalanced \\right, no balancing \\left."); }
      else {
        egroup()?;
      }
    },
    reversion => None);

  // \right is a constructor (non-expandable), so that LaTeX3 kernel can use it as a separator
  // in \numexpr contexts. It unreads \lx@hidden@egroup@right and \lx@right into the input stream
  // (Perl TeX_Math.pool.ltxml:782-791) — unless it has no `\left` to close (tex.web §1192).
  DefConstructor!("\\right", "",
    before_digest => {
      match left_right_group("right")? {
        LeftRightGroup::Left | LeftRightGroup::Other => {
          unread(Tokens::new(vec![T_CS!("\\lx@hidden@egroup@right"), T_CS!("\\lx@right")]));
        },
        // The delimiter alone, closing no group.
        LeftRightGroup::Extra => {
          unread(Tokens!(T_CS!("\\lx@right")));
        },
        LeftRightGroup::Retried => {},
      }
    },
    // Empty reversion — \lx@right provides the actual \right reversion via alias
    reversion => Tokens!());

  // `\lx@left`/`\lx@right` (Perl TeX_Math.pool.ltxml:764-770): `\left`/`\right` without the group. They are private
  // names: `\@left`, the name the port first gave them, is a name papers take for a copy of `\left` (2605.21750's
  // mathtools-style `\let\@left\left \renewcommand\left{\mathopen{}\mathclose\bgroup\@left}`); TeX and Perl leave
  // `\@left`/`\@right` undefined. Guard: `perfect_kernel_batch56::let_at_left_left_does_not_loop`.
  DefConstructor!("\\lx@delim@left DelimiterToken",
    "?#char(?#inmath(<ltx:XMTok role='#role' name='#name' ?#meaning(meaning='#meaning') stretchy='#stretchy' ?#role_side(role_side='#role_side')>#char</ltx:XMTok>)(#char))\
      (?#hint(?#inmath(<ltx:XMHint _left_delimiter='true'/>)())(#1))",
    after_digest => sub[whatsit] {
      decorate_delimiter(whatsit, DelimiterSide::Left)?;
      Ok(Vec::new())
    },
    after_construct => sub[document, whatsit] { stretch_delimiter(document, whatsit)?; },
    alias => "\\left");
  DefConstructor!("\\lx@delim@right DelimiterToken",
    "?#char(?#inmath(<ltx:XMTok role='#role' name='#name' ?#meaning(meaning='#meaning') stretchy='#stretchy' ?#role_side(role_side='#role_side')>#char</ltx:XMTok>)(#char))\
      (?#hint(?#inmath(<ltx:XMHint/>)())(#1))",
    after_digest => sub[whatsit] {
      decorate_delimiter(whatsit, DelimiterSide::Right)?;
      mark_left_right(whatsit, "right");
      Ok(Vec::new())
    },
    after_construct => sub[document, whatsit] { stretch_delimiter(document, whatsit)?; },
    alias => "\\right");

  //======================================================================
  // Limit placement
  //----------------------------------------------------------------------
  // \limits                 c  displays limits above and below large operators (class 1).
  // \nolimits               c  displays limits to the right of large operators (class 1).
  // \displaylimits          c  restores normal conventions for using limits with operators.

  DefConstructor!("\\limits", "",
    after_digest => { merge_limits("mid"); },
    properties => { Ok(stored_map!("isEmpty" => true)) });
  DefConstructor!("\\nolimits", "",
    after_digest => { merge_limits("post"); },
    properties => { Ok(stored_map!("isEmpty" => true)) });
  DefConstructor!("\\displaylimits", "",
    after_digest => {
      let pos = if lookup_font().is_some_and(|f|
        f.mathstyle.as_deref() == Some("display"))
      { "mid" } else { "post" };
      merge_limits(pos);
    },
    properties => { Ok(stored_map!("isEmpty" => true)) });

  //======================================================================
  // Math script fonts
  //----------------------------------------------------------------------
  // \textfont               iq specifies the text font for a family.
  // \scriptfont             iq specifies the script font for a family.
  // \scriptscriptfont       iq specifies the scriptscript font for a family.

  // Doubtful that we can do anything useful with these.
  // These look essentially like Registers, although Knuth doesn't call them that.
  // NOTE: These should just point to a CS token, right????
  // (although it SHOULD be one defined to be a font switch??)
  // NOTE: These should NOT be global(?)
  DefRegister!("\\textfont Number", T_CS!("\\tenrm"),
  getter => sub[args] {
    let fam = args.remove(0).expect_number().value_of();
    lookup_token(&s!("textfont_{fam}")).unwrap_or_else(|| T_CS!("\\tenrm"))
  },
  setter => sub[font,scope,args] {
    let fam = args.remove(0).expect_number().value_of();
    assign_value(&s!("textfont_{fam}"), font, scope);
  });

  DefRegister!("\\scriptfont Number" => T_CS!("\\sevenrm"),
  getter => sub[args] {
    let fam = args.remove(0).expect_number().value_of();
    lookup_token(&s!("scriptfont_{fam}")).unwrap_or_else(|| T_CS!("\\sevenrm"))
  },
  setter => sub[font,scope,args] {
    let fam = args.remove(0).expect_number().value_of();
    assign_value(&s!("scriptfont_{fam}"), font, scope);
  });

  DefRegister!("\\scriptscriptfont Number" => T_CS!("\\fiverm"),
  getter => sub[args] {
    let fam = args.remove(0).expect_number().value_of();
    lookup_token(&s!("scriptscriptfont_{fam}")).unwrap_or_else(|| T_CS!("\\fiverm"))
  },
  setter => sub[font,scope,args] {
    let fam = args.remove(0).expect_number().value_of();
    assign_value(&s!("scriptscriptfont_{fam}"), font, scope);
  });

  //======================================================================
  // Math script styles
  //----------------------------------------------------------------------
  // \displaystyle           c  selects display style: D or D'.
  // \scriptscriptstyle      c  selects scriptscript style: SS or SS'.
  // \scriptstyle            c  selects script style: S or S'.
  // \textstyle              c  selects text style: T or T'.

  // Also record that this explicitly sets the mathstyle (support for \over, etal)
  DefPrimitive!("\\displaystyle", {
    MergeFont!(mathstyle => "display");
    Tbox::new(
      pin!(""),
      None,
      None,
      Tokens!(T_CS!("\\displaystyle")),
      stored_map!("explicit_mathstyle" => true),
    )
  });
  DefPrimitive!("\\textstyle", {
    MergeFont!(mathstyle => "text");
    Tbox::new(
      pin!(""),
      None,
      None,
      Tokens!(T_CS!("\\textstyle")),
      stored_map!("explicit_mathstyle" => true),
    )
  });
  DefPrimitive!("\\scriptstyle", {
    MergeFont!(mathstyle => "script");
    Tbox::new(
      pin!(""),
      None,
      None,
      Tokens!(T_CS!("\\scriptstyle")),
      stored_map!("explicit_mathstyle" => true),
    )
  });
  DefPrimitive!("\\scriptscriptstyle", {
    MergeFont!(mathstyle => "scriptscript");
    Tbox::new(
      pin!(""),
      None,
      None,
      Tokens!(T_CS!("\\scriptscriptstyle")),
      stored_map!("explicit_mathstyle" => true),
    )
  });

  //======================================================================
  //
  //----------------------------------------------------------------------
  // \mathchoice             c  specifies specific subformulas for the 4 main styles.
  // \vcenter                c  centers material with respect to the axis.

  // Note that in TeX, all 4 args get digested(!)
  // and the choice is made when absorbing!
  // Perl: TeX_Math.pool.ltxml lines 931-939
  DefConstructor!("\\mathchoice Digested Digested Digested Digested", sub[document, args, props] {
    let style = prop_string!(props, "mathstyle");
    let choice = match style.as_str() {
      "display" => args[0].as_ref(),
      "text"    => args[1].as_ref(),
      "script"  => args[2].as_ref(),
      _         => args[3].as_ref(), // scriptscript or default
    };
    if let Some(c) = choice {
      document.absorb(c, None)?;
    }
  },
    properties => {
      let mathstyle = lookup_font()
        .map(|f| f.get_mathstyle().map(|s| s.to_string()).unwrap_or_default())
        .unwrap_or_default();
      Ok(stored_map!("mathstyle" => mathstyle))
    },
    // Only the current style's branch has a size: mlist_to_hlist replaces the choice node by it (tex.web §731).
    // Summing the four made tensor.sty's `\mathpalette` nodes 3x as wide in an xy diagram (1504.04186).
    sizer => sub[whatsit] {
      let branch = match whatsit.get_property_string("mathstyle").as_str() {
        "display" => 1,
        "text" => 2,
        "script" => 3,
        _ => 4,
      };
      match whatsit.get_arg(branch) {
        Some(choice) => choice.compute_size(Default::default()),
        None => Ok((Dimension::new(0), Dimension::new(0), Dimension::new(0))),
      }
    }
  );
  // THIS IS WRONG!!!!
  Let!("\\vcenter", "\\vbox");
  //======================================================================
  //
  //----------------------------------------------------------------------
  // \overline               c  puts a line over the following character or subformula.
  // \underline              c  puts a line under the following character or subformula.
  // Perl: TeX_Math.pool.ltxml lines 951-987
  // Note that (over|under) brace accents act like \limit, but lines, arrows do NOT!
  DefMath!("\\lx@math@overline MathField", "\u{00AF}", operator_role => "OVERACCENT",
    operator_stretchy => true, name => "overline", alias => "\\overline");
  DefConstructor!(
    "\\lx@text@overline{}",
    // Perl TeX_Math.pool.ltxml:957-958 uses `class='ltx_overline'`, NOT
    // `framed='overline'` (the latter is what soul.sty `\ul` / turing `\spec`
    // emit). Text-mode `\overline{x}` → `<ltx:text class='ltx_overline'>`.
    "<ltx:text class='ltx_overline' _noautoclose='true'>#1</ltx:text>",
    enter_horizontal => true
  );
  DefMath!("\\lx@math@underline{}", "\u{00AF}", operator_role => "UNDERACCENT",
    operator_stretchy => true, name => "underline", alias => "\\underline");
  DefConstructor!(
    "\\lx@text@underline{}",
    // Perl TeX_Math.pool.ltxml:964-965 uses `class='ltx_underline'`, NOT
    // `framed='underline'`. Text-mode `\underline{x}` →
    // `<ltx:text class='ltx_underline'>`.
    "<ltx:text class='ltx_underline' _noautoclose='true'>#1</ltx:text>",
    enter_horizontal => true
  );
  DefMath!("\\lx@math@overrightarrow{}", "\u{2192}", operator_role => "OVERACCENT",
    operator_stretchy => true, name => "overrightarrow", alias => "\\overrightarrow",
    sizer => accent::text_arrow_sizer(UNITY));
  DefMath!("\\lx@math@overleftarrow{}", "\u{2190}", operator_role => "OVERACCENT",
    operator_stretchy => true, name => "overleftarrow", alias => "\\overleftarrow",
    sizer => accent::text_arrow_sizer(UNITY));
  DefMath!("\\lx@math@underrightarrow{}", "\u{2192}", operator_role => "UNDERACCENT",
    operator_stretchy => true, name => "underrightarrow", alias => "\\underrightarrow");
  DefMath!("\\lx@math@underleftarrow{}", "\u{2190}", operator_role => "UNDERACCENT",
    operator_stretchy => true, name => "underleftarrow", alias => "\\underleftarrow");
  DefMath!("\\lx@math@overbrace{}", "\u{23DE}", operator_role => "OVERACCENT",
    scriptpos => "mid", operator_stretchy => true,
    name => "overbrace", alias => "\\overbrace", robust => true);
  DefMath!("\\lx@math@underbrace{}", "\u{23DF}", operator_role => "UNDERACCENT",
    scriptpos => "mid", operator_stretchy => true,
    name => "underbrace", alias => "\\underbrace", robust => true);

  // Careful: Use \protect so that it doesn't expand too early in alignments, etc.
  // ROBUST (latex.ltx:16369 `\DeclareRobustCommand\underline`): under an
  // `\edef`/`\write` — bibarts.sty:2231 `\edef\@tempa{\write\@auxout{…#4…}}`
  // with `\underline{Publ.}` in the title — `\protect` froze only the
  // `\ifmmode` head while the `\else…\fi` tail expanded into a stream with no
  // open conditional ("Didn't expect \else/\fi"; ba-short, bibarts; Perl
  // TeX_Math.pool:989-991 shares the non-robust body). `protected` keeps the
  // whole body frozen in partial expansion, as the robust command's `\protect
  // \underline␣` token does. Guard:
  // `perfect_kernel_batch54::underline_is_robust_in_an_edef_write`.
  // `\overline` is TeX's primitive (tex.web §1156): an unbraced command as its field takes its own arguments, so it
  // stands there bare and past the `\fi` (`\overline\mathcal{A}`); `\overline{\foo}` is over all of `\foo` (2307.06499).
  DefMacro!("\\overline BracesKept", sub[(field)] {
    let mut call = Tokens!(T_CS!("\\lx@math@overline"), field.clone());
    if field.unlist_ref().first().is_some_and(|start| start.is_active_or_cs()) {
      call = Tokens!(T_CS!("\\expandafter"), T_CS!("\\lx@math@overline"), T_CS!("\\expandafter"), field.clone());
    }
    Tokens!(T_CS!("\\protect"), T_CS!("\\ifmmode"), call, T_CS!("\\else"), T_CS!("\\lx@text@overline"), field,
      T_CS!("\\fi"))
  }, locked => true, protected => true);
  DefMacro!(
    "\\underline{}",
    r"\protect\ifmmode\lx@math@underline{#1}\else\lx@text@underline{#1}\fi",
    locked => true, protected => true
  );

  //======================================================================
  // fraction-like things
  //----------------------------------------------------------------------
  // \above                  d  is equivalent to `\abovewithdelims..'.
  // \abovewithdelims        c  is a generalized fraction command.
  // \atop                   d  is equivalent to `\atopwithdelims..'.
  // \atopwithdelims         d  is a generalized fraction command with an invisible fraction bar.
  // \over                   d  is equivalent to `\overwithdelims..'.
  // \overwithdelims         d  is a generalized fraction command with preset fraction bar
  // thickness. After digesting the \choose (or whatever), grab the previous and following
  // material and store as args in the whatsit.

  // TODO: adjustMathstyle — recursively adjusts mathstyle on already-digested boxes.
  // Perl walks all Box/List/Whatsit children and shifts mathstyle using
  // mathstyle_adjust_map. Skipped for now; cosmetic effect only.

  // \lx@delimiterdot — empty delimiter hint (replacement for "." in \left. / \right.)
  DefConstructor!("\\lx@delimiterdot", "<ltx:XMHint/>",
    alias => ".",
    properties => { stored_map!("hint" => true) });

  // \lx@left/\lx@right: like \left/\right but without extra grouping (Perl TeX_Math.pool.ltxml:764-770).
  Let!("\\lx@left", "\\lx@delim@left");
  Let!("\\lx@right", "\\lx@delim@right");

  // \lx@generalized@over{reversion}{keyvals}{top}{bottom}
  // keyvals: role, meaning, left, right, thickness
  DefConstructor!("\\lx@generalized@over Undigested RequiredKeyValsWhole",
    "?#needXMDual(\
       <ltx:XMDual>\
         <ltx:XMApp>\
           <ltx:XMRef _xmkey='#xmkey0'/>\
           <ltx:XMRef _xmkey='#xmkey1'/>\
           <ltx:XMRef _xmkey='#xmkey2'/>\
         </ltx:XMApp>\
         <ltx:XMWrap>\
           #left)(\
       )\
       <ltx:XMApp>\
         <ltx:XMTok _xmkey='#xmkey0' role='#role' ?#meaning(meaning='#meaning')\
          ?#mathstyle(mathstyle='#mathstyle') ?#thickness(thickness='#thickness')/>\
         <ltx:XMArg _xmkey='#xmkey1'>#top</ltx:XMArg>\
         <ltx:XMArg _xmkey='#xmkey2'>#bottom</ltx:XMArg>\
       </ltx:XMApp>\
       ?#needXMDual(\
           #right\
         </ltx:XMWrap>\
       </ltx:XMDual>)()",
    after_digest => sub[whatsit] {

      use latexml_core::binding::content::merge_font;
      use latexml_core::common::font::Font;
      use latexml_core::list::List;
      use latexml_core::binding::def::dialect::get_xmarg_id;

      // Extract key-value pairs from arg 2
      // Store left/right as Stored::Tokens so template #left/#right can absorb them
      let (role_kv, meaning_kv, thickness_kv, has_left, has_right, left_val, right_val) = {
        let arg2 = whatsit.get_arg(2);
        if let Some(d) = arg2 {
          use latexml_core::digested::DigestedData;
          if let DigestedData::KeyVals(kv) = d.data() {
            let role = kv.get_value("role").map(ToString::to_string);
            let meaning = kv.get_value("meaning").map(ToString::to_string);
            let thickness = kv.get_value("thickness").map(ToString::to_string);
            let left_val = kv.get_value("left").cloned();
            let right_val = kv.get_value("right").cloned();
            let has_left = left_val.is_some();
            let has_right = right_val.is_some();
            (role, meaning, thickness, has_left, has_right, left_val, right_val)
          } else {
            (None, None, None, false, false, None::<ArgWrap>, None::<ArgWrap>)
          }
        } else {
          (None, None, None, false, false, None, None)
        }
      };
      // Store left/right as pre-digested Stored::Digested for template #left/#right.
      // The template's #prop lookup converts Stored→Option<Digested> for absorption.
      // Stored::Tokens doesn't convert, but Stored::Digested does.
      use latexml_core::definition::argument::ArgWrap;
      // Digest left/right delimiter tokens.
      // Replace \lx@left/\lx@right (which may resolve to \left/\right with egroup
      // semantics) with \lx@delim@left/\lx@delim@right (Constructors without grouping).
      for (key, val_opt) in [("left", &left_val), ("right", &right_val)] {
        if let Some(val) = val_opt {
          if let ArgWrap::Tokens(ts) = val {
            // Rewrite tokens: replace any left/right CS with \lx@delim@left/\lx@delim@right
            let mut new_tokens = Vec::new();
            for tok in ts.unlist_ref().iter() {
              let s = tok.to_string();
              if s.ends_with("left") && s.starts_with('\\') {
                new_tokens.push(T_CS!("\\lx@delim@left"));
              } else if s.ends_with("right") && s.starts_with('\\') {
                new_tokens.push(T_CS!("\\lx@delim@right"));
              } else {
                new_tokens.push(*tok);
              }
            }
            let d = digest(Tokens::new(new_tokens))?;
            whatsit.set_property(key, Stored::Digested(d));
          } else {
            whatsit.set_property(key, Stored::String(pin(val.to_string())));
          }
        }
      }

      // Determine mathstyle from current font
      let style = lookup_font()
        .and_then(|f| f.get_mathstyle().map(|s| s.to_string()))
        .unwrap_or_else(|| "display".to_string());

      // Determine role: default to FRACOP
      let role = role_kv.unwrap_or_else(|| "FRACOP".to_string());

      // Determine meaning: default to "divide" if thickness is not "0pt"
      let meaning = if let Some(m) = meaning_kv {
        if m.is_empty() { None } else { Some(m) }
      } else if thickness_kv.as_deref() != Some("0pt") {
        Some("divide".to_string())
      } else {
        None
      };

      // Grab the numerator (already digested content)
      let top = regurgitate();
      // Perl: adjustMathstyle($style, {}, @top) — retroactively adjust font sizes
      adjust_mathstyle(&style, &top);

      // Set fraction font for denominator
      merge_font(Font { fraction: Some(true), ..Font::default() });

      // Digest the denominator
      let mut bot = digest_next_body(None)?;

      // Pop the closing token (endmath, endgroup, etc.) — leave it for further processing
      let closing = bot.pop();

      // Set properties on the whatsit
      let top_list = Digested::from(List::new(top));
      let bot_list = Digested::from(List::new(bot));
      whatsit.set_property("top", top_list);
      whatsit.set_property("bottom", bot_list);
      whatsit.set_property("role", role);
      if let Some(ref m) = meaning {
        whatsit.set_property("meaning", m.clone());
      }
      if let Some(ref t) = thickness_kv {
        whatsit.set_property("thickness", t.clone());
      }
      whatsit.set_property("mathstyle", style);

      // For delimited variants, set up XMDual keys
      if has_left || has_right {
        whatsit.set_property("needXMDual", "1");
        let key0 = get_xmarg_id()?;
        let key1 = get_xmarg_id()?;
        let key2 = get_xmarg_id()?;
        whatsit.set_property("xmkey0", key0.to_string());
        whatsit.set_property("xmkey1", key1.to_string());
        whatsit.set_property("xmkey2", key2.to_string());
      }

      // Return the closing token to be placed after the whatsit
      let result: Vec<Digested> = closing.into_iter().collect();
      Ok(result)
    },
    reversion => sub[whatsit, _args] {
      use latexml_core::common::object::Object;
      use latexml_core::state::Stored;
      // Perl: (Revert($whatsit->getProperty('top')), $whatsit->getArg(1)->unlist, Revert($whatsit->getProperty('bottom')))
      let mut result = Vec::new();
      if let Some(top) = whatsit.get_property("top")
        && let Stored::Digested(ref d) = *top {
          result.extend(d.revert()?.unlist());
        }
      if let Some(arg1) = whatsit.get_arg(1) {
        result.extend(arg1.revert()?.unlist());
      }
      if let Some(bottom) = whatsit.get_property("bottom")
        && let Stored::Digested(ref d) = *bottom {
          result.extend(d.revert()?.unlist());
        }
      Ok(Tokens::new(result))
    },
    // Perl fracSizer (TeX_Math.pool.ltxml:1059-1064) over the `top`/`bottom` the after_digest above attaches,
    // and its delimiters (OD 1508).
    sizer => frac_sizer_of_properties("left", "right")
  );

  // In real TeX, `\atop`, `\over`, `\above`, `\abovewithdelims`,
  // `\atopwithdelims`, `\overwithdelims` are PRIMITIVES (not macros).
  // LaTeXML wraps them as macros whose expansion contains the CS itself
  // (`\atop → \lx@generalized@over{\atop}{thickness=0pt}`). That's safe
  // for regular gullet expansion — the inner `\atop` lands in the
  // `Undigested` arg slot and is never re-expanded — but any forced
  // expansion (`\edef`, `\write`, `\message`) walks past brace levels
  // and re-expands the inner `\atop`, producing infinite recursion.
  // Marking them `protected` matches TeX's primitive behaviour: `\edef`
  // bodies treat the CS as a single token, regular expansion still
  // dispatches through the `\lx@generalized@over` constructor.
  // Driver for OOM regression: `\edef\theequation{$\binom{n}{m}$}`
  // from amsmath `\tag` (witness 2311.16416 proof.tex L287).
  //
  // KNOWN RESIDUAL: `protected` does NOT cover every forced expansion.
  // `Parameter::digest` pre-expands a **Semiverbatim** argument with
  // `fully_expand = true` (Perl `Core/Parameter.pm` L123-132 +
  // `Core/Gullet.pm` L408-409), which expands protected macros by design —
  // so the loop is still reachable there. Demonstrated:
  // `doi = {10.1000/a \over b}` in a `.bib` (the `doi` field is read
  // Semiverbatim) still runs away. The same defect in `\href` was closed by
  // putting the command NAME in the reversion slot as an OTHER-catcode token
  // instead of the live CS (`hyperref_sty.rs`, `KNOWN_PERL_ERRORS.md` #62);
  // the identical one-token recipe applies here, and is left undone only
  // because no corpus paper exercises it and these reversions are pinned by
  // the math `tex=` goldens.
  DefMacro!(
    "\\above Dimension",
    "\\lx@generalized@over{\\above #1}{meaning=divide,thickness=#1}",
    protected => true
  );
  DefMacro!(
    "\\abovewithdelims Token Token Dimension",
    "\\lx@generalized@over{\\abovewithdelims #1 #2 #3}{left={\\lx@left#1},right={\\lx@right#2},meaning=divide,thickness=#3}",
    protected => true
  );
  DefMacro!("\\atop", "\\lx@generalized@over{\\atop}{thickness=0pt}",
    protected => true);
  DefMacro!(
    "\\atopwithdelims Token Token",
    "\\lx@generalized@over{\\atopwithdelims #1 #2}{thickness=0pt,left={\\lx@left#1},right={\\lx@right#2}}",
    protected => true
  );
  DefMacro!("\\over", "\\lx@generalized@over{\\over}{meaning=divide}",
    protected => true);
  DefMacro!(
    "\\overwithdelims Token Token",
    "\\lx@generalized@over{\\overwithdelims #1 #2}{left={\\lx@left#1},right={\\lx@right#2},meaning=divide}",
    protected => true
  );

  //======================================================================
  //
  //----------------------------------------------------------------------
  // \mkern                  c  adds a math kern item to the current math list.
  // \mskip                  c  adds math glue to the current math list.
  // \thinmuskip             pm is ``thin'' math glue inserted into formulas.
  // \medmuskip              pm is ``medium'' math glue inserted into formulas.
  // \thickmuskip            pm is ``thick'' math glue inserted into formulas.
  // \abovedisplayskip       pg is normal glue placed before a displayed equation.
  // \abovedisplayshortskip  pg is alternate glue placed before a displayed equation.
  // \belowdisplayskip       pg is normal glue placed after a displayed equation.
  // \belowdisplayshortskip  pg is alternate glue placed after a displayed equation.

  // Perl: Box(' ', undef, undef, Invocation(...), width => $length, isSpace => 1)
  // Use regular space as content, matching Perl. Width is stored as MuGlue.
  DefPrimitive!("\\mkern MuGlue", sub[(length)] {
    Tbox::new(pin!(" "), None, None, Invocation!(T_CS!("\\mkern"), vec![length]),
      stored_map!("width" => length, "isSpace" => true)) });
  DefPrimitive!("\\mskip MuGlue", sub[(length)] {
    Tbox::new(pin!(" "), None, None, Invocation!(T_CS!("\\mskip"), vec![length]),
      stored_map!("width" => length, "isSpace" => true)) });

  // MuGlue registers; TeXBook p.274
  // Perl `TeX_Math.pool.ltxml:1168-1170` defines as `MuGlue("3mu")`.
  // Use new_full with explicit fixpoint values (mu_value × UNITY = 65536)
  // because `MuGlue::new_f64(3.0)` only does `kround(3.0) = 3` (1sp), not
  // `3 × UNITY = 196608` (3mu); see NumericOps::new_f64 → new_setup which
  // doesn't multiply by UNITY. The fixpoint encoding for "Nmu" is
  // `N × UNITY`, so 3mu = 3*65536 = 196608.
  DefRegister!("\\thinmuskip", MuGlue::new(3 * 65536));
  DefRegister!(
    "\\medmuskip",
    MuGlue::new_full(4 * 65536, Some(2 * 65536), None, Some(4 * 65536), None)
  );
  DefRegister!(
    "\\thickmuskip",
    MuGlue::new_full(5 * 65536, Some(5 * 65536), None, None, None)
  );

  DefRegister!("\\abovedisplayskip", Glue!("12pt plus 3pt minus 9pt"));
  DefRegister!("\\abovedisplayshortskip", Glue!("0pt plus 3pt"));
  DefRegister!("\\belowdisplayskip", Glue!("12pt plus 3pt minus 9pt"));
  DefRegister!("\\belowdisplayshortskip", Glue!("0pt plus 3pt"));
  //======================================================================
  //
  //----------------------------------------------------------------------
  // \binoppenalty           pi is the penalty for a line break after a binary operation.
  // \postdisplaypenalty     pi is the penalty added immediately after a math display.
  // \predisplaypenalty      pi is the penalty added immediately before a math display.
  // \relpenalty             pi is the penalty for a line break after a relation.
  // \displaywidowpenalty    pi is the penalty added after the penultimate line immediately
  // preceeding a display. \skewchar               iq is -1 or the character used to fine-tune the
  // positioning of math accents     . \defaultskewchar        pi is -1 or the \skewchar value for
  // a font when it is loaded. \delimitershortfall     pd is the second parameter used to compute
  // the size of delimeters required by \left and \right. \displayindent          pd is the amount
  // to shift a line holding a displayed equation. \displaywidth           pd is the width of the
  // line holding a displayed equation. \mathsurround           pd is extra space added when
  // switching in and out of math mode. \nulldelimiterspace     pd is the width of a null or
  // missing delimiter. \predisplaysize         pd is the effective width of the line preceeding a
  // displayed equation. \scriptspace            pd is extra space added after a subscript or a
  // superscript. \delimiterfactor        pi is the first parameter used to compute the size of
  // delimeters required by \left and \right.
  DefRegister!("\\binoppenalty", Number!(700));
  DefRegister!("\\relpenalty", Number!(500));
  DefRegister!("\\displaywidowpenalty", Number!(50));
  DefRegister!("\\predisplaypenalty", Number!(10000));
  DefRegister!("\\postdisplaypenalty", Number!(0));

  // Perl TeX_Math.pool.ltxml:1207-1215: `\skewchar FontDef`, kept in the font's fontinfo beside its
  // `\hyphenchar` (unscoped, as Perl writes the shared hash) and initialized from `\defaultskewchar` when the
  // font is loaded (tex_fonts.rs `install_font_def`). The font is a `<font>` (tex.web §577), so
  // `\skewchar\textfont\mathgroup` reads the family number too: read as one plain argument, its number was
  // left behind and typeset — amsmath.sty:859 `\count@=\skewchar\textfont\@tempa` (`\macc@set@skewchar`,
  // :851-864) printed `\char1` (Δ) before each accent of the copied `\widebar` snippet (1205.2794).
  DefRegister!("\\skewchar FontToken", Number::new(0),
    getter => sub[args] {
      let key = font_state_key("skewchar", args.remove(0).expected_token());
      with_value(&key, |v| match v {
        Some(Stored::Number(n)) => *n,
        _ => Number::new(0),
      })
    },
    setter => sub[value, _scope, args] {
      let key = font_state_key("skewchar", args.remove(0).expected_token());
      assign_value(&key, Stored::Number(value.into()), Some(Scope::Global));
    }
  );
  DefRegister!("\\defaultskewchar", Number!(-1));

  // Dimen registers; TeXBook p. 274
  DefRegister!("\\delimitershortfall", Dimension!("5pt"));
  DefRegister!("\\nulldelimiterspace", Dimension!("1.2pt"));
  DefRegister!("\\scriptspace", Dimension!("0.5pt"));
  DefRegister!("\\mathsurround", Dimension!("0"));
  DefRegister!("\\predisplaysize", Dimension!("0"));
  DefRegister!("\\displaywidth", Dimension!("0"));
  DefRegister!("\\displayindent", Dimension!("0"));
  DefRegister!("\\delimiterfactor", Number!(0));

  //======================================================================
  // Equation numbers
  //----------------------------------------------------------------------
  // \eqno                   c  puts an equation number at the right-hand margin.
  // \leqno                  c  puts an equation number at the left-hand margin.

  // \eqno & \leqno are really bizzare.
  // They should seemingly digest until $ (or while still in math mode),
  // and use that stuff as the reference number.
  // However, since people abuse this, and we're really not quite TeX,
  // we really can't do it Right.
  // Even a \begin{array} ends up expanding into a $ !!!
  // tex.web §21745-21748 `start_eq_no`: `\eqno`/`\leqno` push a math list
  // level and hand control back to the MAIN LOOP — the tag material is
  // DIGESTED as an ordinary math list (assignments and conditionals execute
  // at their position) until the same `$$` that ends the display, which
  // `after_math` (§22405-22432) handles for both levels. Perl
  // (TeX_Math.pool.ltxml:1239) gullet-COLLECTED the tokens instead, so a
  // `\let` in the tag ran after the tag's tokens were expanded
  // (mhequ.sty:184 `\@restoreMHComms` after `\eqno{…}` — `\\` still undefined,
  // the `\if…\fi`s of :307-311 swallowed, "Fell of the end reading tag";
  // mhequ-example 3, Perl 8 — SHARED). Here the tag is a bounded math
  // sub-body that stops BEFORE the display's end token and retracts it, so
  // the tag lands on the still-open equation and the retracted end closes
  // it afterwards. The stop set keeps the old net for `\eqno` abuse outside
  // display math (an `array` expanding to `$`, AmSTeX environs). Guard:
  // `perfect_kernel_batch56::eqno_digests_its_tag_material`.
  DefMacro!("\\eqno", "\\lx@eqno");
  Let!("\\leqno", "\\eqno");
  // by meaning, as Perl's `defined_as` (TeX_Math.pool.ltxml:1245-1253): `\let\dollar=$` ends the tag too; and the end
  // `insert_dollar_sign` inserts at a `\par` or a heading, and a `\[`, before which the display ends (stomach.rs, OD 1625)
  fn eqno_stops_at(t: &Token) -> bool {
    t.defined_as(&T_MATH!())
      || t.defined_as(&T_CS!("\\]"))
      || t.defined_as(&T_CS!("\\cr"))
      || t.defined_as(&T_CS!("\\lx@hidden@cr"))
      || t.defined_as(&T_CS!("\\lx@end@display@math"))
      || t.defined_as(&T_CS!("\\lx@end@display@math@inserted"))
      || t.defined_as(&T_CS!("\\lx@begin@display@math"))
      || t.defined_as(&T_CS!("\\begingroup"))
      || t.with_str(|s| s.starts_with("\\begin{") || s.starts_with("\\end{"))
  }
  DefParameterType!(EqnoTag, sub[_inner, _extra] {
      Ok(Tokens!())
    },
    predigest => sub[_arg, _extra] {
      // The number is a list of its own that its boxes join as they come: a script looks for its base there, never at
      // the display's last atom (`$$ d_i \eqno(x_3)$$`; 2308.12232, 1203.3655, 1812.08851, gr-qc9903065).
      new_local_box_list();
      let mut ended = false;
      while let Some(t) = read_x_token(Some(true), false, None)? {
        if eqno_stops_at(&t) {
          unread_one(t);
          ended = true;
          break;
        }
        extend_box_list(invoke_token(&t)?);
      }
      if !ended {
        Error!("unexpected", "\\eqno", "Fell of the end reading tag for \\eqno!");
      }
      let mut boxes = expire_local_box_list();
      boxes.retain(|b| !b.is_comment());
      let mut digested = List::new(boxes);
      digested.mode = Some(TexMode::Math);
      digested
    },
    reversion => sub[args, _inner, _extra] {
      Ok(Tokens!(T_BEGIN!(), Tokens::new(args).revert(), T_END!()))
    }
  );
  // Revert to nothing, since it really doesn't belong in the TeX string(?)
  // A display a raw counter step numbered (`$$ \refstepcounter{foo}\label{x2} c=d \eqno(B) $$`) keeps one
  // `ltx:tags`: the tag joins the step's number (`Document::merge_raw_refstep_tags`, OXIDIZED_DESIGN_DIVERGENCES #813;
  // repro `cross-references/unnumbered_display_label_takes_the_step_number.tex`).
  DefConstructor!("\\lx@eqno EqnoTag",
    "^ <ltx:tags><ltx:tag><ltx:Math><ltx:XMath>#1</ltx:XMath></ltx:Math></ltx:tag></ltx:tags>",
    after_construct => sub[document, _whatsit] {
      document.merge_raw_refstep_tags();
    },
    reversion => "");

  //======================================================================
  // Sub/superscript primitives and constructors
  // Perl: TeX_Math.pool.ltxml L428-570
  // (moved from tex_scripts.rs)
  //======================================================================
  def_primitive(
    T_SUPER!(),
    None,
    Some(PrimitiveBody::Closure(Rc::new(|_args: Vec<ArgWrap>| {
      script_handler(Catcode::SUPER)
    }))),
    PrimitiveOptions::default(),
  )?;
  def_primitive(
    T_SUB!(),
    None,
    Some(PrimitiveBody::Closure(Rc::new(|_args: Vec<ArgWrap>| {
      script_handler(Catcode::SUB)
    }))),
    PrimitiveOptions::default(),
  )?;

  DefConstructor!("\\lx@post@superscript InScriptStyle",
    "<ltx:XMApp role='POSTSUPERSCRIPT' scriptpos='?#scriptpos(#scriptpos)(#scriptlevel)'>\
    <ltx:XMArg rule='Superscript'>#1</ltx:XMArg>\
    </ltx:XMApp>",
    reversion => sub[_whatsit,args] {
      unref!(args=>arg);
      Ok(Tokens!(T_SUPER!(), revert_script(arg)?)) },
    sizer => sub[w] {
      script_sizer(w.get_arg(1).unwrap(), w.get_property("base").as_deref(),
        w.get_property("prevscript").as_deref(), "SUPERSCRIPT", "") }
  );

  DefConstructor!("\\lx@post@subscript InScriptStyle",
    "<ltx:XMApp role='POSTSUBSCRIPT' scriptpos='?#scriptpos(#scriptpos)(#scriptlevel)'>\
    <ltx:XMArg rule='Subscript'>#1</ltx:XMArg>\
    </ltx:XMApp>",
    reversion => sub[_whatsit,args] {
      unref!(args=>arg);
      Ok(Tokens!(T_SUB!(), revert_script(arg)?)) },
    sizer => sub[w] {
      script_sizer(w.get_arg(1).unwrap(), w.get_property("base").as_deref(),
        w.get_property("prevscript").as_deref(), "SUBSCRIPT", "") }
  );

  DefConstructor!("\\lx@floating@superscript InScriptStyle",
    "<ltx:XMApp role='FLOATSUPERSCRIPT' scriptpos='?#scriptpos(#scriptpos)(#scriptlevel)'>\
    <ltx:XMArg rule='Superscript'>#1</ltx:XMArg>\
    </ltx:XMApp>",
    reversion => sub[_whatsit,args] {
      unref!(args=>arg);
      Ok(Tokens!(T_BEGIN!(), T_END!(), T_SUPER!(), revert_script(arg)?)) }
    sizer => sub[w] {
      script_sizer(w.get_arg(1).unwrap(), None, None, "SUPERSCRIPT", "post") }
  );
  DefConstructor!("\\lx@floating@subscript InScriptStyle",
    "<ltx:XMApp role='FLOATSUBSCRIPT' scriptpos='?#scriptpos(#scriptpos)(#scriptlevel)'>\
    <ltx:XMArg rule='Subscript'>#1</ltx:XMArg>\
    </ltx:XMApp>",
    reversion => sub[_whatsit,args] {
      unref!(args=>arg);
      Ok(Tokens!(T_BEGIN!(), T_END!(), T_SUB!(), revert_script(arg)?)) }
      sizer => sub[w] {
        script_sizer(w.get_arg(1).unwrap(), None, None, "SUBSCRIPT", "post") }
  );

  // Rewrite: a floating super/subscript that is really text — a plain-text
  // frontmatter mark, or a text-mode `\mbox{…}` of rendered markup (e.g. an
  // ORCID logo) — into an HTML ltx:sup/ltx:sub rather than empty-base math.
  //
  // Performance note (R35.D, 2026-05-22). The original XPath included
  // a `not(./*/*[not(self::ltx:XMTok)])` predicate (every XMApp
  // grandchild must be an XMTok). libxml2 evaluates this with a
  // walk over each candidate's grandchildren PER candidate Math
  // element, which on gr-qc0209055 (witness paper for R35.D) ran
  // past the 120s wall-clock budget.
  //
  // Keep the parent-chain + sibling-absence predicates in XPath
  // (those are cheap: structural axis checks at the candidate node),
  // but lift the only-XMTok-grandchildren check into the Rust
  // replace closure. The closure already walks the same tree to
  // extract content; doing the check there costs O(grandchildren)
  // ONCE per actual match, instead of `O(N×grandchildren)` walking
  // the entire document's Math tree for each candidate.
  //
  // On the witness paper, this dropped rule-#0 wall time from >80s
  // to ~150ms — the rule's structural check is now lazy.
  DefRewrite!(xpath =>
    concat!(
      "descendant::ltx:Math[descendant::ltx:XMApp[",
      "@role='FLOATSUPERSCRIPT' or @role='FLOATSUBSCRIPT']]"
    ),
    local_replace => true,
    replace => sub[document, nodes] {
      let math = nodes.pop().unwrap();
      let mut replaced = false;
      // Structural guard previously inlined in the XPath:
      // 1. Math contains exactly one XMath child
      // 2. XMath contains exactly one XMApp child (this is the FLOATSUPER...)
      // 3. XMApp has no preceding/following siblings (covered by #2)
      // 4. XMApp contains exactly one XMArg, whose grandchildren are all XMTok
      // If any check fails, re-attach the original `math` so the rewrite
      // engine's Replace removal is undone — this rule is opt-in by shape.
      let restore = |document: &mut Document,
                     math: &mut Node|
       -> Result<()> {
        // The active insertion point is the parent (set via
        // `document.set_node(&parent)` before the closure runs).
        // Re-attach the original math node as a child so the rewrite
        // engine's `inserted` collection picks it up cleanly.
        document.get_node_mut().add_child(math).map(|_| ())?;
        Ok(())
      };
      let xmath_children: Vec<Node> = math.get_child_nodes().into_iter()
        .filter(|n| n.get_type() == Some(NodeType::ElementNode)).collect();
      if xmath_children.len() != 1 { return restore(document, math); }
      if let Some(xmath) = xmath_children.first() {
        let xmapp_children: Vec<Node> = xmath.get_child_nodes().into_iter()
          .filter(|n| n.get_type() == Some(NodeType::ElementNode)).collect();
        if xmapp_children.len() != 1 { return restore(document, math); }
        if let Some(xmapp) = xmapp_children.first() {
          let role = xmapp.get_attribute("role").unwrap_or_default();
          if role != "FLOATSUPERSCRIPT" && role != "FLOATSUBSCRIPT" {
            return restore(document, math);
          }
          let xmarg_children: Vec<Node> = xmapp.get_child_nodes().into_iter()
            .filter(|n| n.get_type() == Some(NodeType::ElementNode)).collect();
          if xmarg_children.len() != 1 { return restore(document, math); }
          let qname = if role == "FLOATSUPERSCRIPT" { "ltx:sup" } else { "ltx:sub" };
          let content_box = xmarg_children.first().unwrap();
          // Locate a text-mode box (`ltx:XMText`, from `\mbox{…}`): either the
          // float's argument itself, or — the argument is still wrapped at
          // rewrite time — the sole XMText inside its XMArg wrapper, ignoring
          // any spacing hints (the `\,` in `\orcidID` becomes an XMHint sibling).
          let text_box = if document::with_node_qname(content_box, |q| q == "ltx:XMText") {
            Some(content_box.clone())
          } else {
            let inner: Vec<Node> = content_box.get_child_nodes().into_iter()
              .filter(|n| n.get_type() == Some(NodeType::ElementNode))
              .filter(|n| !document::with_node_qname(n, |q| q == "ltx:XMHint"))
              .collect();
            match inner.first() {
              Some(n) if inner.len() == 1
                && document::with_node_qname(n, |q| q == "ltx:XMText") => Some(n.clone()),
              _ => None,
            }
          };
          // A text-mode box carrying rendered elements rather than math tokens
          // is not math at all. LNCS `\orcidID` expands to
          // `$^{\,\mbox{\scriptsize\orcidlink{…}}}$` — an ORCID logo `<ref>`/`<svg>`;
          // the plain-text path below (`get_content()`) would drop that markup
          // and leave an empty script, so move the box's children verbatim into
          // the new sup/sub instead. Witness 2605.16562.
          let markup_box = text_box.filter(|tb| {
            tb.get_child_nodes().into_iter()
              .filter(|n| n.get_type() == Some(NodeType::ElementNode))
              .any(|gc| !document::with_node_qname(&gc, |q| q == "ltx:XMTok"))
          });
          if let Some(tb) = markup_box {
            document.open_element(qname, None, None)?;
            for mut child in tb.get_child_nodes() {
              // unlink BEFORE add_child: libxml2 < 2.13 does NOT unlink
              // internally — moving a still-linked node corrupts both child
              // chains (double-visit/double-free on legacy distros). Every
              // other move site in the codebase unlinks first
              // (PR_READINESS must-fix 7).
              child.unlink_node();
              document.get_node_mut().add_child(&mut child)?;
            }
            document.close_element(qname)?;
            replaced = true;
          } else {
            // Original frontmatter case: a plain-text float (all XMTok), e.g. an
            // author affiliation mark. Its characters go into the sup/sub.
            let only_xmtok_grandchildren = xmarg_children.iter().all(|c| {
              c.get_child_nodes().into_iter()
                .filter(|n| n.get_type() == Some(NodeType::ElementNode))
                .all(|gc| document::with_node_qname(&gc, |q| q == "ltx:XMTok"))
            });
            if !only_xmtok_grandchildren { return restore(document, math); }
            // Each character in its formula font (tex.web §1151: `2` upright, `n` italic; KNOWN_PERL_ERRORS #1235), the
            // size and emphasis the sup/sub's; the minus as in latexml_post's MathML. Witnesses 2102.08130, 1705.10325,
            // 0904.1127.
            let context = document.get_node_font(document.get_node()).clone();
            document.open_element(qname, None, Some(&context))?;
            for character in content_box.get_child_nodes() {
              // (a source comment or a mark for the document's own use prints nothing)
              if matches!(character.get_type(), Some(NodeType::CommentNode | NodeType::PiNode)) {
                continue;
              }
              let mut font = document.get_node_font(&character).clone();
              (font.size, font.flags) = (context.size, context.flags);
              let text = match character.get_attribute("role").as_deref() {
                Some("ADDOP") if character.get_content() == "-" => String::from("\u{2212}"),
                _ => character.get_content(),
              };
              document.open_text(&text, &font)?;
            }
            document.close_element(qname)?;
            replaced = true;
          }
        }
      }
      if !replaced {
        document.get_node_mut().add_child(math)?;
      }
    }
  );
});

/// The side of a fence a `\left`/`\right` delimiter stands on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DelimiterSide {
  Left,
  Right,
}

/// The delimiter a `\left`, `\middle` or `\right` whatsit holds, its tex.web §1160 code noted as its `delcode` for its
/// size (`Font::left_right_sizes`, `generalized_frac_sizer`): the scanned `\delimiter` number, else its glyph's.
pub fn note_delimiter_code(whatsit: &mut Whatsit) -> String {
  let delim = whatsit
    .get_arg(1)
    .map(ToString::to_string)
    .unwrap_or_default();
  let scanned = SCANNED_DELIMITER_CODE.take();
  let code = match delim.as_str() {
    "." => Some(0),
    glyph => scanned.or_else(|| {
      DELIMITER_MAP
        .get(glyph)
        .and_then(|entry| delimiter::delimiter_code(entry.char))
    }),
  };
  if let Some(code) = code {
    whatsit.set_property("delcode", code as i64);
  }
  delim
}

/// Perl `augmentDelimiterProperties` (TeX_Math.pool.ltxml:800-823) for a `\left`/`\right` whatsit, at digestion: a
/// delimiter in [`DELIMITER_MAP`] is emitted by the constructor's own `XMTok` with the map's role and name; `.` is the
/// null delimiter (`XMHint`). Any other delimiter `scan_delimiter` accepted is emitted as digested (`#1`) and made
/// stretchy by [`stretch_delimiter`].
///
/// Perl `TeXDelimiter` (:712-724) digests the delimiter in the CURRENT mode and `augmentDelimiterProperties`
/// decorates it only when it is an element: a `\left[ x \right]` reached in text mode (a beamer frame that strips
/// `$$`, egpeirce's `\marginnote{…\left\lfloor…}`) is plain text there (hitszbeamer/main, egpeirce-doc). Guard:
/// `perfect_kernel_batch56::left_right_in_text_mode_are_plain_text`.
pub fn decorate_delimiter(whatsit: &mut Whatsit, side: DelimiterSide) -> Result<()> {
  whatsit.set_property("inmath", lookup_bool("IN_MATH"));
  let delim = note_delimiter_code(whatsit);
  if delim == "." {
    whatsit.set_property("hint", true);
  } else if let Some(entry) = DELIMITER_MAP.get(delim.as_str()) {
    let role = match side {
      DelimiterSide::Left => entry.left_role,
      DelimiterSide::Right => entry.right_role,
    };
    whatsit.set_property("role", role);
    whatsit.set_property("char", entry.char);
    // Tag the bar with the side that emitted it. Used by the math parser's lexer (util.rs) to distinguish
    // LEFT_STRETCHY_VERTBAR from RIGHT_STRETCHY_VERTBAR — eliminates the combinatorial pairing of identical stretchy
    // bars in the kerned-stack norm idioms (\vertii, \vertiii, …). VERTBAR is the only role where left and right are
    // textually-identical fence delimiters; OPEN/CLOSE already discriminate by their role, and MULOP delimiters (`/`,
    // `\backslash`) are not fence-paired. Task #263.
    if role == "VERTBAR" {
      whatsit.set_property("role_side", match side {
        DelimiterSide::Left => "left",
        DelimiterSide::Right => "right",
      });
    }
    if let Some(name) = entry.name {
      whatsit.set_property("name", name);
    }
    // Preserve meaning from DefMath (e.g. "/" has meaning="divide"): the math_token_attributes of the delimiter
    // character.
    let char_str = entry.char.to_string();
    with_value(&format!("math_token_attributes_{}", char_str), |val| {
      if let Some(Stored::HashString(attrs)) = val
        && let Some(meaning) = attrs.get("meaning")
      {
        whatsit.set_property("meaning", meaning.clone());
      }
    });
    whatsit.set_property("stretchy", true);
    if let Some(font) = whatsit
      .get_arg(1)
      .map(|arg| arg.get_font())
      .transpose()?
      .flatten()
    {
      whatsit.set_font(font);
    }
    // The canonical reversion of a brace delimiter: the scanned token is the expansion of `\{` (`\lx@math@lbrace`).
    let canonical = match (entry.char, side) {
      ('{', DelimiterSide::Left) => Some("\\left\\{"),
      ('}', DelimiterSide::Left) => Some("\\left\\}"),
      ('{', DelimiterSide::Right) => Some("\\right\\{"),
      ('}', DelimiterSide::Right) => Some("\\right\\}"),
      _ => None,
    };
    if let Some(rev_str) = canonical {
      whatsit.set_property("reversion", Stored::Tokens(Tokenize!(rev_str)));
    }
  } else {
    let fence_role = match side {
      DelimiterSide::Left => "OPEN",
      DelimiterSide::Right => "CLOSE",
    };
    if let Some(arg) = whatsit.get_arg_mut(1)
      && arg.get_property_string("role") == fence_role
    {
      arg.set_property("stretchy", true);
    }
  }
  Ok(())
}

/// Marks a `\left`/`\middle`/`\right` delimiter in math by its side, for the size of the subformula it fences
/// (`Font::left_right_sizes`, tex.web §762).
pub fn mark_left_right(whatsit: &mut Whatsit, side: &'static str) {
  if whatsit.get_property_bool("inmath") {
    whatsit.set_property("left_right", side);
  }
}

thread_local! {
  /// The delimiter code a `\delimiter` read (tex.web §1160), for the `\left`/`\right` that reads it.
  static SCANNED_DELIMITER_CODE: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Perl `augmentDelimiterProperties`' `stretchy` (TeX_Math.pool.ltxml:810-811) for a delimiter outside
/// [`DELIMITER_MAP`] (stmaryrd's `\llbracket`, a `\delimiter` glyph): the element the digested delimiter became is
/// marked stretchy. Until 65d such a delimiter warned "Missing delimiter; '.' inserted" and stayed unstretched (RED
/// `math-parse/left_delimiter_outside_the_map`); it was accepted by meaning when it was scanned (`scan_delimiter`).
pub fn stretch_delimiter(document: &mut Document, whatsit: &Whatsit) -> Result<()> {
  if !whatsit.get_property_bool("inmath")
    || whatsit.has_property("char")
    || whatsit.has_property("hint")
  {
    return Ok(());
  }
  // Only the element this construct emitted: the current node's last child, holding the delimiter's own text — never
  // a sibling before it (a delimiter that emitted no element left `y` of `y\left…` last).
  let glyph = whatsit
    .get_arg(1)
    .map(ToString::to_string)
    .unwrap_or_default();
  let current = document.get_node().clone();
  if let Some(mut delim) = current.get_last_child()
    && delim.get_type() == Some(NodeType::ElementNode)
    && !glyph.is_empty()
    && delim.get_content() == glyph
  {
    document.set_attribute(&mut delim, "stretchy", "true")?;
  }
  Ok(())
}

/// The glyph `\left` draws for `delimiter` in a package's own `$\left#1…$` fence (blkarray's `\BA@leftdel`,
/// blkarray.sty:1556-1566), in text as in math: the tokens digested in math mode as `\left`'s ([`scan_delimiter`],
/// [`decorate_delimiter`]), so `<` is ⟨ and `|` a bar as in `$\left<x\right|$`; `None` for the null delimiter `.`.
pub fn left_delimiter_glyph(delimiter: Tokens) -> Result<Option<String>> {
  use latexml_core::digested::DigestedData;
  // A mouth of its own, so that the `\everymath` `begin_mode` unreads is never read in the input outside.
  let digested = reading_from_mouth(Mouth::default(), || {
    begin_mode("math")?;
    let mut tokens = vec![T_CS!("\\lx@delim@left")];
    tokens.extend(delimiter.unlist());
    let digested = digest(Tokens::new(tokens));
    end_mode("math")?;
    digested
  })?;
  let glyph = digested
    .unlist()
    .into_iter()
    .find_map(|item| match item.data() {
      DigestedData::Whatsit(whatsit) if whatsit.borrow().has_property("inmath") => {
        let whatsit = whatsit.borrow();
        Some(if whatsit.has_property("hint") {
          None
        } else if let Some(glyph) = whatsit.get_property("char") {
          Some(glyph.to_string())
        } else {
          // (outside the map: the digested symbol's own glyph, `\rmoustache`'s ⎱)
          whatsit.get_arg(1).map(|arg| arg.to_string())
        })
      },
      _ => None,
    });
  Ok(glyph.flatten().filter(|glyph| !glyph.is_empty()))
}

/// Whether a character is a delimiter: tex.web §1160 takes a letter or other character by its `\delcode` (≥ 0;
/// `\delcode`.=0` is the null delimiter, §240). The characters of [`DELIMITER_MAP`] count too: the base route
/// (`LATEXML_NODUMP`) loads no `\delcode` table, and a Unicode fence character typed directly (`⟨`, `⌊`) is what
/// unicode-math's `\Udelcode` gives one.
fn is_delimiter_char(ch: &str) -> bool {
  if ch == "." || DELIMITER_MAP.contains_key(ch) {
    return true;
  }
  let mut chars = ch.chars();
  match (chars.next(), chars.next()) {
    // (a negative `\delcode` is stored as `u32::MAX`, `assign_delcode`)
    (Some(c), None) => lookup_delcode(c).is_some_and(|code| code <= 0xFF_FFFF),
    _ => false,
  }
}

/// The delimiter a `\delimiter`/`\Udelimiter` code names: its glyph's character token, or the null delimiter `.`.
fn delimiter_glyph_token(glyph: Option<char>) -> Token {
  match glyph {
    Some(glyph) => {
      let mut buf = [0u8; 4];
      match DELIMITER_MAP.get(&*glyph.encode_utf8(&mut buf)) {
        Some(entry) => CharToken!(entry.char),
        None => CharToken!(glyph),
      }
    },
    None => T_OTHER!("."),
  }
}

/// What tex.web §1160 makes of the token `scan_delimiter` met, matched by meaning.
enum DelimiterScan {
  /// A delimiter character, a `\let` copy of one, a math symbol, or an undefined control sequence (whose digestion
  /// reports it): the token itself.
  Token(Token),
  /// `\delimiter` (§1160 `delim_num`): a 27-bit code follows.
  Delimiter,
  /// XeTeX/LuaTeX `\Udelimiter`: a class, a family and a code follow.
  UDelimiter,
  /// A parameterless primitive or constructor: a delimiter when it typesets a symbol (`\lmoustache`).
  Command(Token),
  /// A `{` or `}` (or `\bgroup`/`\egroup`): "Missing delimiter" and the brace read again, as §1160-1166 does — a
  /// brace cannot tell the typo `\left{` from a brace-bodied macro (`\newcommand\lb{{[}}`), and the PDF shows no
  /// brace either way (65d review r3; the typo `\left{ x \right}` then reads as pdflatex shows it).
  Brace,
  /// Anything else: "Missing delimiter (. inserted)".
  Missing,
}

/// Classify a character token (direct, or the meaning of a `\let` copy).
fn scan_character(token: &Token, result: Token) -> DelimiterScan {
  match token.get_catcode() {
    Catcode::LETTER | Catcode::OTHER if is_delimiter_char(&token.to_string()) => {
      DelimiterScan::Token(result)
    },
    Catcode::BEGIN | Catcode::END => DelimiterScan::Brace,
    _ => DelimiterScan::Missing,
  }
}

/// Classify an unexpandable command by its defining control sequence: `\delimiter` and `\Udelimiter` read their codes;
/// a parameterless primitive or constructor other than `\left`, `\middle` and `\right` may be one of LaTeXML's
/// stand-ins for a TeX delimiter macro (`\lmoustache`, `\lx@math@lbrace`), decided by what it typesets
/// ([`typesets_a_symbol`]); one reading arguments (`\big`, `\mathopen`, `\vphantom`) is not a delimiter.
fn scan_command(cs: &Token, nargs: usize, token: Token) -> DelimiterScan {
  if *cs == T_CS!("\\delimiter") {
    DelimiterScan::Delimiter
  } else if *cs == T_CS!("\\Udelimiter") {
    DelimiterScan::UDelimiter
  } else if nargs == 0 && ![T_CS!("\\left"), T_CS!("\\middle"), T_CS!("\\right")].contains(cs) {
    DelimiterScan::Command(token)
  } else {
    DelimiterScan::Missing
  }
}

/// What `\delimiter` prints: the character of its number, in its family's font merged with the one in force (Perl
/// TeX_Math.pool.ltxml:592), and its size (:583, Perl's `sizer => '#glyph'`).
fn set_math_char(whatsit: &mut Whatsit, props: &MathCharProps) {
  let mut properties = props.properties();
  props.add_size(&mut properties);
  whatsit.set_properties(properties);
  if let Some(glyph) = props.glyph {
    whatsit.set_property("glyph", glyph);
    if let Some(font) = props.glyph_font(glyph) {
      whatsit.set_property("font", (*font).clone());
    }
  }
}

/// tex.web §1160 `scan_delimiter` (Perl's `TeXDelimiter`, TeX_Math.pool.ltxml:712-724): `get_x_token` past blanks and
/// `\relax`, then a delimiter by meaning — a character with a `\delcode` (or a `\let` copy of one), `\delimiter` or
/// `\Udelimiter` with their codes, or one of LaTeXML's math symbols (`DefMath`, and the parameterless primitives and
/// constructors that stand in for TeX's `\delimiter` macros: `\langle` is `\delimiter"426830A` in TeX). Anything else
/// is TeX's "Missing delimiter (. inserted)": the token is put back and the null delimiter `.` returned. Perl invokes
/// whatever token it reads and unwraps a brace group once; a `{`/`}` takes TeX's path (§1160-1166: "Missing
/// delimiter", the brace read again). In text mode (a `\left` TeX would have refused, reached where a
/// beamer frame stripped the `$`) every token is taken, as Perl takes it. OXIDIZED_DESIGN #530.
pub fn scan_delimiter() -> Result<Token> {
  SCANNED_DELIMITER_CODE.set(None);
  let token = loop {
    match read_x_token(None, false, None)? {
      None => {
        // The input ended (an argument's own tokens: `\frac{a\left}{b}`).
        Warn!(
          "unexpected",
          "\\left",
          "Missing delimiter (. inserted)",
          "The input ended where a delimiter belongs."
        );
        return Ok(T_OTHER!("."));
      },
      Some(t) if t.get_catcode() == Catcode::SPACE || t.defined_as(&TOKEN_RELAX) => {},
      Some(t) => break t,
    }
  };
  if !lookup_bool("IN_MATH") {
    return Ok(token);
  }
  let scan = match token.get_catcode() {
    Catcode::LETTER | Catcode::OTHER | Catcode::BEGIN | Catcode::END => {
      scan_character(&token, token)
    },
    Catcode::CS | Catcode::ACTIVE => with_meaning(&token, |meaning| match meaning {
      None => DelimiterScan::Token(token),
      Some(Stored::Token(letto)) => scan_character(letto, token),
      Some(Stored::MathPrimitive(_)) => DelimiterScan::Token(token),
      Some(Stored::Primitive(defn)) => scan_command(&defn.get_cs(), defn.get_num_args(), token),
      Some(Stored::Constructor(defn)) => scan_command(&defn.get_cs(), defn.get_num_args(), token),
      Some(_) => DelimiterScan::Missing,
    }),
    _ => DelimiterScan::Missing,
  };
  match scan {
    DelimiterScan::Token(t) => Ok(t),
    DelimiterScan::Delimiter => {
      // `\delimiter` <27-bit number>: its small variant (the upper 15 bits after the class) is a math char.
      let number = read_number()?.value_of();
      SCANNED_DELIMITER_CODE.set(Some((number & 0xFF_FFFF) as u32));
      let code = number >> 12;
      // (its class is not read, §1160: no `\fam`)
      Ok(delimiter_glyph_token(
        decode_math_char((code & 0xFFF) as u16, None)?.slot_glyph,
      ))
    },
    DelimiterScan::UDelimiter => {
      let _class = read_number()?;
      let _family = read_number()?;
      let code = read_number()?.value_of();
      Ok(delimiter_glyph_token(char::from_u32(code as u32)))
    },
    DelimiterScan::Command(t) => {
      if typesets_a_symbol(t)? {
        Ok(t)
      } else {
        missing_delimiter(t)
      }
    },
    DelimiterScan::Brace | DelimiterScan::Missing => missing_delimiter(token),
  }
}

/// Whether a parameterless command typesets a symbol: digested in a group of its own, as a delimiter, it gives a box
/// with a glyph (`\lmoustache` ⎰) or a construct with a math role (a `DefMath` symbol), where `\displaystyle`,
/// `\nonumber`, `\par`, `\hfill` or `\,` give nothing to fence with (TeX: "Missing delimiter"). The group keeps its
/// assignments; the command is digested again where it is used.
fn typesets_a_symbol(token: Token) -> Result<bool> {
  fn carries_a_symbol(digested: &Digested) -> bool {
    use latexml_core::digested::DigestedData;
    match digested.data() {
      DigestedData::TBox(_) => !digested.to_string().trim().is_empty(),
      DigestedData::Whatsit(whatsit) => whatsit.borrow().has_property("role"),
      DigestedData::List(list) => list.borrow().boxes.iter().any(carries_a_symbol),
      _ => false,
    }
  }
  // A trial: its diagnostics are dropped whole (Perl's `IGNORE_ERRORS` probing scope), as the command is digested
  // again, and reports them, where it is used (65d review r3: `\left\hline` reported "\noalign" twice).
  let ignoring = set_ignore_diagnostics(true);
  begingroup();
  let digested = digest_as_delimiter(|| digest(Tokens!(token)));
  let closed = endgroup();
  set_ignore_diagnostics(ignoring);
  closed?;
  Ok(carries_a_symbol(&digested?))
}

/// tex.web §1160's "Missing delimiter (. inserted)": `token` is put back and the null delimiter `.` returned. A Warning
/// (user ruling 2026-10-11: TeX errs, Perl is silent, and the token is still typeset).
fn missing_delimiter(token: Token) -> Result<Token> {
  warn_missing_delimiter(token.to_string());
  if is_right_brace(&token) {
    // The put-back `}` is marked for its own lifetime: meeting the formula's own math shift it is deleted (stomach.rs
    // `PUT_BACK_BRACE`).
    mark_put_back_brace();
  }
  unread_one(token);
  Ok(T_OTHER!("."))
}

/// The Warning of tex.web §1161's "Missing delimiter (. inserted)", `found` being what stood where the delimiter was
/// expected; also a package's own `\left` over an empty delimiter (blkarray's `\Left{label}{}`).
pub fn warn_missing_delimiter(found: String) {
  Warn!(
    "unexpected",
    found,
    "Missing delimiter (. inserted)",
    "I was expecting to see something like `(' or `\\{' or `\\}' here."
  );
}

/// Whether the innermost group is the `math_left_group` a `\left` opened (the group code `\lx@math@left@group`
/// records; tex.web §1191 `cur_group`).
pub fn in_left_group() -> bool { stomach::in_left_group() }

/// What `\middle` or `\right` does about the group it meets (tex.web §1191-1192).
pub enum LeftRightGroup {
  /// The `\left` group: the command goes on.
  Left,
  /// The formula's own group (§1192 `math_shift_group`; here a frame that switched mode): "Extra \right." /
  /// "Extra \middle.", an Error as in Perl ("Unbalanced \right"). TeX drops the delimiter; it is kept here, typeset
  /// where it stands, as Perl keeps it — it is the author's content (user ruling 2026-10-12).
  Extra,
  /// A group the document opened with `{`/`\bgroup` or `\begingroup`: §1064-1065 `off_save` inserted its closer
  /// and the command is read again. A Warning: TeX errs, Perl closes that group silently, and the inserted closer is
  /// the recovery TeX makes (user ruling 2026-10-11 on TeX-only errors).
  Retried,
  /// Any other group (one LaTeXML's machinery opened): Perl's recovery — `\right` closes it
  /// (`\lx@hidden@egroup@right`), `\middle` goes on (TeX_Math.pool.ltxml:782-802).
  Other,
}

/// tex.web §1191-1192 for `\middle` and `\right` (`name`): which group they meet, with its diagnostic and, for
/// `off_save`, the closer inserted before the command. OXIDIZED_DESIGN #530. Guards
/// `perfect_kernel_batch65d::{extra_right_and_middle_without_left, right_in_a_brace_group_inserts_the_brace}`.
pub fn left_right_group(name: &str) -> Result<LeftRightGroup> {
  if in_left_group() {
    return Ok(LeftRightGroup::Left);
  }
  if is_value_bound("MODE", Some(0)) {
    Error!(
      "unexpected",
      s!("\\{name}"),
      s!("Extra \\{name}."),
      s!("A \\{name} that had no matching \\left; its delimiter is kept.")
    );
    return Ok(LeftRightGroup::Extra);
  }
  let Some(closer) = off_save_closer() else {
    return Ok(LeftRightGroup::Other);
  };
  Warn!(
    "expected",
    closer.to_string(),
    s!("Missing {closer} inserted"),
    s!("A \\{name} met a group opened inside its \\left; the group is closed first.")
  );
  // The author's own closer has been used: owed by this group, and after its pop by whichever group is then innermost
  // (stomach.rs `pop_stack_frame`), where tex.web deletes it when it comes (§1069, stomach.rs `delete_extra_brace`).
  owe_inserted_closer(&closer);
  unread(Tokens::new(vec![closer, T_CS!(&s!("\\{name}"))]));
  Ok(LeftRightGroup::Retried)
}

/// tex.web §1065 `off_save` for a math shift (`$`, `$$`, `\]`, `\)`) that meets an open `\left` group: "Missing \right.
/// inserted", the `\right.` inserted before `again` is read again. A Warning: TeX errs, Perl reports the mode
/// mismatch only, and the inserted `\right.` is TeX's recovery (user ruling 2026-10-11). Base: the formula went on to
/// the next `$` and swallowed the following paragraphs. Guard `perfect_kernel_batch65d::formula_end_closes_an_open_left`.
pub fn close_open_left(again: Tokens) -> bool {
  if !in_left_group() {
    return false;
  }
  insert_missing_right_before(again);
  true
}

/// A shorthand data structure for delimiter metadata
pub struct DelimiterMeta {
  pub(crate) char: char,
  left_role:       &'static str,
  right_role:      &'static str,
  name:            Option<&'static str>,
}
/// This duplicates in slightly different way what DefMath has put together.
pub static DELIMITER_MAP: LazyLock<HashMap<&'static str, DelimiterMeta>> = LazyLock::new(|| {
  raw_map!(
    "(" => DelimiterMeta{char: '(', left_role: "OPEN", right_role: "CLOSE", name:None},
    ")" => DelimiterMeta{char: ')', left_role: "OPEN", right_role: "CLOSE", name:None},
    "[" => DelimiterMeta{char: '[', left_role: "OPEN", right_role: "CLOSE", name:None},
    "]" => DelimiterMeta{ char: ']', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\{" => DelimiterMeta{ char: '{', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\}" => DelimiterMeta{ char: '}', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\lbrace" => DelimiterMeta{ char: '{', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\rbrace" => DelimiterMeta{ char: '}', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\lx@math@lbrace" => DelimiterMeta{ char: '{', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\lx@math@rbrace" => DelimiterMeta{ char: '}', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\lx@text@lbrace" => DelimiterMeta{ char: '{', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\lx@text@rbrace" => DelimiterMeta{ char: '}', left_role: "OPEN", right_role: "CLOSE", name:None},
    "{" => DelimiterMeta{ char: '{', left_role: "OPEN", right_role: "CLOSE", name:None},
    "}" => DelimiterMeta{ char: '}', left_role: "OPEN", right_role: "CLOSE", name:None},
    "\\lfloor"=> DelimiterMeta{ char: '\u{230A}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("lfloor") },
    "\u{230A}" => DelimiterMeta{ char: '\u{230A}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("lfloor") },
    "\\rfloor"=> DelimiterMeta{ char: '\u{230B}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rfloor") },
    "\u{230B}" => DelimiterMeta{ char: '\u{230B}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rfloor") },
    "\\lceil" => DelimiterMeta{ char: '\u{2308}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("lceil") },
    "\u{2308}" => DelimiterMeta{ char: '\u{2308}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("lceil") },
    "\\rceil" => DelimiterMeta{ char: '\u{2309}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rceil") },
    "\u{2309}" => DelimiterMeta{ char: '\u{2309}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rceil") },
    "\\langle"=> DelimiterMeta{ char: '\u{27E8}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("langle") },
    "\u{27E8}" => DelimiterMeta{ char: '\u{27E8}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("langle") },
    "\\rangle"=> DelimiterMeta{ char: '\u{27E9}',
                  left_role: "OPEN",  right_role: "CLOSE", name: Some("rangle") },
    "\u{27E9}" => DelimiterMeta{ char: '\u{27E9}',
                  left_role: "OPEN",  right_role: "CLOSE", name: Some("rangle") },
    "<"      => DelimiterMeta{ char: '\u{27E8}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("langle") },
    ">"      => DelimiterMeta{ char: '\u{27E9}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rangle") },
    // Perl #2762: \lgroup / \rgroup
    "\\lgroup"=> DelimiterMeta{ char: '\u{27EE}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("lgroup") },
    "\u{27EE}" => DelimiterMeta{ char: '\u{27EE}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("lgroup") },
    "\\rgroup"=> DelimiterMeta{ char: '\u{27EF}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rgroup") },
    "\u{27EF}" => DelimiterMeta{ char: '\u{27EF}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("rgroup") },
    "/"      => DelimiterMeta{ char: '/', left_role: "MULOP",   right_role: "MULOP", name: None },
    "\\backslash" => DelimiterMeta{ char: '\u{005C}',
                  left_role: "MULOP",   right_role: "MULOP", name: Some("backslash") },
    "|"      => DelimiterMeta{ char: '|',
                  left_role: "VERTBAR", right_role: "VERTBAR", name: None },
    "\\|"     => DelimiterMeta{ char: '\u{2016}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("||") },
    "\\Vert"  => DelimiterMeta{ char: '\u{2016}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("||") },
    "\\lx@math@Vert" => DelimiterMeta{ char: '\u{2016}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("||") },
    "\\vert"  => DelimiterMeta{ char: '|',
                  left_role: "VERTBAR", right_role: "VERTBAR", name: None },
    "\u{2225}" => DelimiterMeta{ char: '\u{2016}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("||") },
    "\u{2016}" => DelimiterMeta{ char: '\u{2016}',
                  left_role: "OPEN", right_role: "CLOSE", name: Some("||") },
    "\\uparrow"   => DelimiterMeta{ char: '\u{2191}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("uparrow") },
    "\u{2191}"    => DelimiterMeta{ char: '\u{2191}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("uparrow") },
    "\\Uparrow"   => DelimiterMeta{ char: '\u{21D1}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("Uparrow") },
    "\u{21D1}"    => DelimiterMeta{ char: '\u{21D1}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("Uparrow") },
    "\\downarrow" => DelimiterMeta{ char: '\u{2193}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("downarrow") },
    "\u{2193}"    => DelimiterMeta{ char: '\u{2193}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("downarrow") },
    "\\Downarrow" =>  DelimiterMeta{ char: '\u{21D3}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("Downarrow") },
    "\u{21D3}"    => DelimiterMeta{ char: '\u{21D3}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("Downarrow") },
    "\\updownarrow" => DelimiterMeta{ char: '\u{2195}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("updownarrow") },
    "\u{2195}"    => DelimiterMeta{ char: '\u{2195}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("updownarrow") },
    "\\Updownarrow" => DelimiterMeta{ char: '\u{21D5}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("Updownarrow") },
    "\u{21D5}"    => DelimiterMeta{ char: '\u{21D5}',
                      left_role: "OPEN", right_role: "CLOSE", name: Some("Updownarrow") },
    // amsmath delimiter CS names (resolved via TeXDelimiter in Perl)
    "\\lvert"  => DelimiterMeta{ char: '|', left_role: "OPEN",  right_role: "OPEN",  name: None },
    "\\rvert"  => DelimiterMeta{ char: '|', left_role: "CLOSE", right_role: "CLOSE", name: None },
    "\\lVert"  => DelimiterMeta{ char: '\u{2016}', left_role: "OPEN",  right_role: "OPEN",  name: Some("||") },
    "\\rVert"  => DelimiterMeta{ char: '\u{2016}', left_role: "CLOSE", right_role: "CLOSE", name: Some("||") }
  )
});

/// Whether the alignment cell being read has closed the `{` of its template (the alignment count below 0, tex.web §309),
/// whose `}` is still to come: only in a template that writes them, not in an `array`'s (`$\relax\@sharp$`, latex.ltx).
fn template_brace_closed_by_cell() -> bool {
  has_reading_alignment() && align_group_count() < 0 && lookup_bool(TEMPLATE_HAS_BRACES)
}

/// Perl: adjustMathRole (TeX_Math.pool.ltxml L669-688)
/// Wraps content in XMWrap, conditionally sets role.
/// If single non-hint child has acceptable sub-role, keeps it.
fn adjust_math_role(
  document: &mut Document,
  content: Option<&Digested>,
  role: &str,
  scriptpos: Option<&str>,
) -> Result<()> {
  use latexml_core::common::xml::element_nodes;

  let content = match content {
    Some(c) => c,
    None => return Ok(()), // Nothing? do nothing!
  };

  // Perl: open XMWrap, absorb, close, inspect children
  document.open_element("ltx:XMWrap", None, None)?;
  document.absorb(content, None)?;
  let wrap_opt = document.close_element("ltx:XMWrap")?;

  if let Some(mut wrapper) = wrap_opt {
    // Filter out XMHint nodes
    let nodes: Vec<_> = element_nodes(&wrapper)
      .into_iter()
      .filter(|n| document::get_node_qname(n) != pin!("ltx:XMHint"))
      .collect();

    // Perl: %mathclass_subclass lookup
    let acceptable = if role == "ATOM" {
      true // ATOM accepts any role
    } else if nodes.len() == 1 {
      if let Some(got_role) = nodes[0].get_attribute("role") {
        match role {
          "BIGOP" => matches!(got_role.as_str(), "ARROW" | "SUMOP" | "INTOP" | "DIFFOP"),
          "BINOP" => matches!(got_role.as_str(), "ADDOP" | "MULOP"),
          "PUNCT" => matches!(got_role.as_str(), "PERIOD"),
          "ID" => matches!(got_role.as_str(), "NUMBER"),
          _ => false,
        }
      } else {
        false
      }
    } else {
      false
    };

    if !acceptable {
      document.set_attribute(&mut wrapper, "role", role)?;
    }
    if let Some(sp) = scriptpos {
      document.set_attribute(&mut wrapper, "scriptpos", sp)?;
    }
  }
  Ok(())
}

/// Perl TeX_Math.pool.ltxml L1010-1052: adjustMathstyle
/// Recursively adjusts font mathstyle on already-digested boxes.
/// Called from \over handler to retroactively adjust numerator font sizes.
pub fn adjust_mathstyle(outerstyle: &str, boxes: &[Digested]) {
  let mut adjusted: rustc_hash::FxHashSet<usize> = rustc_hash::FxHashSet::default();
  adjust_mathstyle_rec(outerstyle, &mut adjusted, boxes);
}

fn adjust_mathstyle_rec(
  outerstyle: &str,
  adjusted: &mut rustc_hash::FxHashSet<usize>,
  boxes: &[Digested],
) {
  for box_item in boxes {
    // Use the data pointer as identity for dedup (Rc::as_ptr on inner)
    let ptr = box_item.data() as *const DigestedData as usize;
    if adjusted.contains(&ptr) {
      continue; // don't adjust twice (args AND props may share references)
    }
    adjusted.insert(ptr);
    // Perl L1018: return if $box->getProperty('explicit_mathstyle');
    // Checked on ALL box types BEFORE dispatch — `return` stops entire recursion.
    // This preserves \scriptstyle etc. as absolute mathstyle commands.
    if box_item.get_property("explicit_mathstyle").is_some() {
      return;
    }
    // Perl L1019: next if $box->getProperty('own_mathstyle');
    if box_item.get_property("own_mathstyle").is_some() {
      continue;
    }
    // (Perl goes into an `\mbox`, and leaves a `\text`'s words at the text's size)
    if restyle_text_box(box_item, |style| mathstyle_adjust(outerstyle, style)) {
      continue;
    }
    match box_item.data() {
      DigestedData::TBox(b) => {
        adjust_mathstyle_internal(outerstyle, &mut b.borrow_mut());
      },
      DigestedData::List(l) => {
        let children: Vec<Digested> = l.borrow().boxes.clone();
        adjust_mathstyle_rec(outerstyle, adjusted, &children);
      },
      DigestedData::Whatsit(w) => {
        // Adjust the whatsit's font and get the new style for recursion
        let style = {
          let mut wb = w.borrow_mut();
          adjust_mathstyle_internal_whatsit(outerstyle, &mut wb)
            .unwrap_or_else(|| outerstyle.to_string())
        };
        // Recurse on args
        let args: Vec<Digested> = w
          .borrow()
          .get_args()
          .iter()
          .filter_map(|a| a.clone())
          .collect();
        adjust_mathstyle_rec(&style, adjusted, &args);
        // Recurse on property values that are Digested
        let prop_digested: Vec<Digested> = w
          .borrow()
          .properties
          .iter()
          .filter_map(|(_k, v)| {
            if let Stored::Digested(d) = v {
              Some(d.clone())
            } else {
              None
            }
          })
          .collect();
        adjust_mathstyle_rec(&style, adjusted, &prop_digested);
      },
      _ => {},
    }
  }
}

/// Perl mathstyle_adjust_map: maps (outerstyle, origstyle) → newstyle
fn mathstyle_adjust(outerstyle: &str, origstyle: &str) -> &'static str {
  match (outerstyle, origstyle) {
    ("display", "display") => "text",
    ("display", "text") => "script",
    ("display", "script") => "script",
    ("display", "scriptscript") => "scriptscript",
    ("text", "display") => "text",
    ("text", "text") => "script",
    ("text", "script") => "scriptscript",
    ("text", "scriptscript") => "scriptscript",
    ("script", "display") => "display",
    ("script", "text") => "text",
    ("script", "script") => "scriptscript",
    ("script", "scriptscript") => "scriptscript",
    ("scriptscript", "display") => "display",
    ("scriptscript", "text") => "text",
    ("scriptscript", "script") => "scriptscript",
    ("scriptscript", "scriptscript") => "scriptscript",
    _ => "display",
  }
}

/// Adjust a TBox's font mathstyle using Font::merge to trigger size recalculation
fn adjust_mathstyle_internal(outerstyle: &str, tbox: &mut Tbox) {
  let origstyle_owned = tbox
    .font
    .mathstyle
    .as_deref()
    .unwrap_or("display")
    .to_string();
  let newstyle = mathstyle_adjust(outerstyle, &origstyle_owned);
  if newstyle != origstyle_owned {
    // Use Font::merge to trigger size recalculation via STYLE_SIZE mapping
    let merge_font = Font {
      mathstyle: Some(Cow::Borrowed(newstyle)),
      ..Font::default()
    };
    let merged = tbox.font.merge(merge_font);
    tbox.font = Rc::new(merged);
  }
}

/// Adjust a Whatsit's font mathstyle, returning the new style if it had a mathstyle property
fn adjust_mathstyle_internal_whatsit(outerstyle: &str, whatsit: &mut Whatsit) -> Option<String> {
  if let Some(Stored::Font(font)) = whatsit.properties.get("font") {
    let origstyle = font.mathstyle.as_deref().unwrap_or("display").to_string();
    let newstyle = mathstyle_adjust(outerstyle, &origstyle);
    if newstyle != origstyle {
      let merge_font = Font {
        mathstyle: Some(Cow::Borrowed(newstyle)),
        ..Font::default()
      };
      let merged = font.merge(merge_font);
      whatsit
        .properties
        .insert("font", Stored::Font(Rc::new(merged)));
    }
  }
  // If whatsit has a recorded mathstyle property, adjust it too
  if let Some(Stored::String(ms)) = whatsit.properties.get("mathstyle") {
    // mathstyle_adjust takes &str and returns &'static str, so we can
    // compute the adjusted style inside arena::with without allocating
    // an owned String for the interned mathstyle. The &'static str
    // escapes the closure cleanly.
    let newstyle: &'static str = with(*ms, |ms_str| mathstyle_adjust(outerstyle, ms_str));
    whatsit
      .properties
      .insert("mathstyle", Stored::String(pin(newstyle)));
    Some(newstyle.to_string())
  } else {
    None
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn mathstyle_adjust_from_display_steps_down() {
    assert_eq!(mathstyle_adjust("display", "display"), "text");
    assert_eq!(mathstyle_adjust("display", "text"), "script");
    assert_eq!(mathstyle_adjust("display", "script"), "script");
    assert_eq!(mathstyle_adjust("display", "scriptscript"), "scriptscript");
  }

  #[test]
  fn mathstyle_adjust_from_text_steps_further() {
    assert_eq!(mathstyle_adjust("text", "display"), "text");
    assert_eq!(mathstyle_adjust("text", "text"), "script");
    // Observe: inner=script in text-outer collapses all the way to scriptscript.
    assert_eq!(mathstyle_adjust("text", "script"), "scriptscript");
    assert_eq!(mathstyle_adjust("text", "scriptscript"), "scriptscript");
  }

  #[test]
  fn mathstyle_adjust_from_script_preserves_or_demotes() {
    assert_eq!(mathstyle_adjust("script", "display"), "display");
    assert_eq!(mathstyle_adjust("script", "text"), "text");
    assert_eq!(mathstyle_adjust("script", "script"), "scriptscript");
    assert_eq!(mathstyle_adjust("script", "scriptscript"), "scriptscript");
  }

  #[test]
  fn mathstyle_adjust_from_scriptscript_saturates() {
    assert_eq!(mathstyle_adjust("scriptscript", "display"), "display");
    assert_eq!(mathstyle_adjust("scriptscript", "text"), "text");
    assert_eq!(mathstyle_adjust("scriptscript", "script"), "scriptscript");
    assert_eq!(
      mathstyle_adjust("scriptscript", "scriptscript"),
      "scriptscript"
    );
  }

  #[test]
  fn mathstyle_adjust_unknown_defaults_to_display() {
    // Any unmapped pair falls back to "display".
    assert_eq!(mathstyle_adjust("bogus", "display"), "display");
    assert_eq!(mathstyle_adjust("display", "bogus"), "display");
    assert_eq!(mathstyle_adjust("", ""), "display");
  }

  #[test]
  fn script_name_re_matches_float_variants() {
    assert!(SCRIPT_NAME_RE.is_match("\\lx@floating@subscript"));
    assert!(SCRIPT_NAME_RE.is_match("\\lx@floating@superscript"));
    assert!(SCRIPT_NAME_RE.is_match("\\lx@post@subscript"));
    assert!(SCRIPT_NAME_RE.is_match("\\lx@post@superscript"));
  }

  #[test]
  fn script_name_re_rejects_other_cs() {
    assert!(!SCRIPT_NAME_RE.is_match("\\lx@float@subscript")); // not exactly "floating"
    assert!(!SCRIPT_NAME_RE.is_match("\\lx@floating@unknown"));
    assert!(!SCRIPT_NAME_RE.is_match("\\superscript"));
    assert!(!SCRIPT_NAME_RE.is_match(""));
  }

  #[test]
  fn script_name_re_extracts_variant_and_kind() {
    let caps = SCRIPT_NAME_RE
      .captures("\\lx@floating@superscript")
      .expect("match");
    assert_eq!(caps.get(1).unwrap().as_str(), "floating");
    assert_eq!(caps.get(2).unwrap().as_str(), "superscript");

    let caps = SCRIPT_NAME_RE
      .captures("\\lx@post@subscript")
      .expect("match");
    assert_eq!(caps.get(1).unwrap().as_str(), "post");
    assert_eq!(caps.get(2).unwrap().as_str(), "subscript");
  }
}
