//! TeX Kern
//!
//! Core TeX Implementation for LaTeXML

use crate::prelude::*;
LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Kern Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // Basic kerning
  //----------------------------------------------------------------------
  // \kern             c  adds a kern item to the current list.
  // \unkern           c  removes a kern from the current list.
  // \lastkern         iq is 0.0 pt or the last kern on the current list.

  // \kern is heavily used by xy.
  // Perl: TeX_Kern.pool.ltxml L31-52 (no enterHorizontal: Perl gives `\kern` no mode switch)
  DefConstructor!("\\kern Dimension", sub[document,args, props] {
    let length : Dimension = if let DigestedData::RegisterValue(RegisterValue::Dimension(d)) =
      args[0].as_ref().unwrap().data() {
        *d
      } else { Dimension::default() };
    let is_svg_g = document::with_node_qname(document.get_node(),
      |qname| qname == "svg:g");
    if is_svg_g {
      let x = length.px_value(None);
      if x != 0.0 {
        let shift = s!("translate({x},0)");
        let parent = document.get_node_mut();
        let has_children = parent.get_first_child().is_some();
        if has_children {
          // Perl L37-38: If already have positioned children, open new svg:g
          let attrs = string_map!("_autoclose" => "1", "transform" => shift);
          document.open_element("svg:g", Some(attrs), None)?;
        } else {
          // Perl L40-41: No children yet — append to parent's transform attribute
          let prev = parent.get_attribute("transform").unwrap_or_default();
          let new_transform = if prev.is_empty() { shift } else { s!("{prev} {shift}") };
          parent.set_attribute("transform", &new_transform)?;
        }
      }
    } else if in_svg(document) {
      Warn!("unexpected", "kern", s!("Lost kern in SVG {length}"));
    } else if props.get("isMath") == Some(&Stored::Bool(true)) {
      document.insert_element("ltx:XMHint", Vec::new(), Some(map!("width" => length.to_attribute())))?;
    } else {
      // Add space to document
      // Use the precise Unicode space mapping from tex_glue (matching Perl's TeX_Glue algorithm),
      // not the simple threshold version from base_functions.
      // The whatsit's OWN font — see tex_glue::dimension_to_spaces.
      let font = match props.get("font") {
        Some(Stored::Font(f)) => Some(Rc::clone(f)),
        _ => None,
      };
      // A vertical kern separates blocks: its spaces go only where Perl's `openText` keeps
      // whitespace. `open_text` also keeps a typewriter space anywhere (verbatim indentation),
      // which would open a whitespace-only paragraph for `{\ttfamily\kern2pt\par}`.
      let vertical = props.get("isVerticalSpace") == Some(&Stored::Bool(true));
      if !(vertical && document.drops_whitespace_here()) {
        let spaces = super::tex_glue::dimension_to_spaces(length, font.as_deref());
        document.absorb_string(&spaces, &SymHashMap::default())?;
      }
    }
  },
  // tex.web §1057 `any_mode(kern): append_kern`: `\kern` adds a kern to the current list in every
  // mode and starts no paragraph (§1090); in vertical mode it is vertical space, stacked like a
  // `\vskip` (§1061), with its height read by `\lastkern` (§424). Guards
  // `perfect_kernel_batch58::{vertical_kern_is_vertical_space, vertical_kern_starts_no_paragraph}`.
  // The size is stored as a `Dimension`, as Perl stores `width => $length` and reads it for an
  // `isSpace` box (Box.pm:276-281); the digested register value is no size the box measurer
  // reads, and a horizontal kern measured 0 wide. Guard
  // `perfect_kernel_batch58::horizontal_kern_has_its_width`.
  properties => sub[args] {
    let size = args[0].as_ref().and_then(|d| d.get_dimension()).unwrap_or_default();
    // In an attribute a kern is its spaces as `\hskip`'s, a vertical one nothing, not its `\kern` reversion as Perl's
    // (OXIDIZED_DESIGN_DIVERGENCES #1170).
    if mode_ends_with("vertical") {
      Ok(stored_map!("height" => size, "width" => Dimension::default(),
        "depth" => Dimension::default(), "isSpace" => true, "isKern" => true,
        "isVerticalSpace" => true, "isBreak" => true, "attributeForm" => Stored::String(pin(""))))
    } else {
      let spaces = super::tex_glue::dimension_to_spaces(size, None);
      Ok(stored_map!("width" => size, "isSpace" => true, "isKern" => true,
        "attributeForm" => Stored::String(pin(&spaces))))
    }
  });

  // Remove kern, if last on LIST — never below the paragraph's start (tex.web §1105, `peek_own_box`).
  DefPrimitive!("\\unkern", {
    if peek_own_box().is_some_and(|item| item.get_property_bool("isKern")) {
      pop_own_box();
    }
  });
  // Get kern, if last on LIST
  DefRegister!("\\lastkern" => Dimension::new(0), readonly => true,
  getter => {
    let kern = peek_own_box().filter(|item| item.get_property_bool("isKern"));
    kern.map_or(Dimension::new(0), |kern| {
      // A vertical kern's size is its height (tex.web §424).
      let vertical = kern.get_property_bool("isVerticalSpace");
      match kern.get_property(if vertical { "height" } else { "width" }).as_deref() {
        Some(Stored::Dimension(size)) => *size,
        _ => Dimension::new(0),
      }
    })
  });

  //======================================================================
  // Moving Vertically
  //----------------------------------------------------------------------
  // \raise            c  shifts a box up and appends it to the current horizontal or math list.
  // \lower            c  shifts a box down and appends it to the current horizontal or math list.
  // \lower <dimen> <box>
  // \raise <dimen> <box>
  // But <box> apparently must really explicitly be an \hbox, \vbox or \vtop (?)
  // OR something that expands into one!!
  // Perl: TeX_Kern.pool.ltxml L94-103
  // Template: ?&inSVG()(<svg:g transform='#transform' _noautoclose='1'>#2</svg:g>)
  //                    (<ltx:text yoffset='#y'  _noautoclose='1'>#2</ltx:text>)
  DefConstructor!("\\lower Dimension MoveableBox",
    sub[document, args, props] {
      let svg = in_svg(document);
      // Move the initial attrs map unconditionally into whichever branch
      // runs — only one executes per call, so no clone is needed.
      let mut attrs = string_map!("_noautoclose" => "1");
      let node = if svg {
        let transform = match props.get("transform") {
          Some(Stored::String(s)) => to_string(*s), _ => String::new()
        };
        if !transform.is_empty() { attrs.insert(String::from("transform"), transform); }
        document.open_element("svg:g", Some(attrs), None)?
      } else {
        let y_attr = match props.get("y") {
          Some(Stored::Dimension(d)) => d.to_attribute(), _ => String::new()
        };
        if !y_attr.is_empty() { attrs.insert(String::from("yoffset"), y_attr); }
        document.open_element("ltx:text", Some(attrs), None)?
      };
      if let Some(Some(content)) = args.get(1) {
        document.absorb(content, None)?;
      }
      document.maybe_close_node(&node)?;
    },
    // Perl: sizer => sub { raisedSizer($_[0]->getArg(2), $_[0]->getArg(1)->negate); }
    sizer => sub[whatsit] {
      raised_sizer(whatsit.get_arg(2), -(whatsit.get_arg(1).map(|a| a.value_of()).unwrap_or(0)))
    },
    enter_horizontal => true,
    after_digest => sub[whatsit] {
      let y         = Dimension(-whatsit.get_arg(1).unwrap().value_of());
      let ypx       = y.px_value(None);
      let transform = if ypx != 0.0 { s!("translate(0,{ypx})") } else { String::new() };
      whatsit.set_property("y", y);
      whatsit.set_property("transform", transform);
    }
  );

  // Perl: TeX_Kern.pool.ltxml L105-114
  // Template: ?&inSVG()(<svg:g transform='#transform' _noautoclose='1'>#2</svg:g>)
  //                    (<ltx:text yoffset='#y'  _noautoclose='1'>#2</ltx:text>)
  DefConstructor!("\\raise Dimension MoveableBox",
  sub[document, args, props] {
    let svg = in_svg(document);
    let mut attrs = string_map!("_noautoclose" => "1");
    let node = if svg {
      let transform = match props.get("transform") {
        Some(Stored::String(s)) => to_string(*s), _ => String::new()
      };
      if !transform.is_empty() { attrs.insert(String::from("transform"), transform); }
      document.open_element("svg:g", Some(attrs), None)?
    } else {
      let y_attr = match props.get("y") {
        Some(Stored::Dimension(d)) => d.to_attribute(), _ => String::new()
      };
      if !y_attr.is_empty() { attrs.insert(String::from("yoffset"), y_attr); }
      document.open_element("ltx:text", Some(attrs), None)?
    };
    if let Some(Some(content)) = args.get(1) {
      document.absorb(content, None)?;
    }
    document.maybe_close_node(&node)?;
  },
  // Perl: sizer => sub { raisedSizer($_[0]->getArg(2), $_[0]->getArg(1)); }
  // Adjusts reported height/depth by the raise amount so \ht/\dp reflect the shift.
  sizer => sub[whatsit] {
    raised_sizer(whatsit.get_arg(2), whatsit.get_arg(1).map(|a| a.value_of()).unwrap_or(0))
  },
  enter_horizontal => true,
  after_digest => sub[whatsit] {
    let y         = Dimension(whatsit.get_arg(1).unwrap().value_of());
    let ypx       = y.px_value(None);
    let transform = if ypx != 0.0 { s!("translate(0,{ypx})") } else { String::new() };
    whatsit.set_property("y", y);
    whatsit.set_property("transform", transform);
  });

  //======================================================================
  // Moving Horizontally
  //----------------------------------------------------------------------
  // \moveleft         c  shifts a box left and appends it to the current vertical list.
  // \moveright        c  shifts a box right and appends it to the current vertical list.
  // \moveleft<dimen><box>, \moveright<dimen><box>
  // tex.web §1073/§1048: vertical-mode commands, forbidden in a box and in math (KNOWN_PERL_ERRORS #1439); where our
  // mode is not TeX's, Perl's markup (OXIDIZED_DESIGN_DIVERGENCES #1291; 1007.4105, 1307.8289, 0908.3066).
  DefPrimitive!("\\moveleft", {
    moving_horizontally("\\moveleft", "\\lx@tex@moveleft")
  });
  DefPrimitive!("\\moveright", {
    moving_horizontally("\\moveright", "\\lx@tex@moveright")
  });
  DefConstructor!("\\lx@tex@moveleft Dimension MoveableBox", sub[document, args, props] {
    construct_moved_box(document, args.get(1).and_then(Option::as_ref), props.get("x"))?;
  },
  reversion => "\\moveleft#1#2",
  sizer => sub[whatsit] {
    moved_sizer(whatsit, -1)
  },
  after_digest => sub[whatsit] {
    let x = Dimension::new(-whatsit.get_arg(1).map(|a| a.value_of()).unwrap_or(0));
    whatsit.set_property("x", x);
  });
  DefConstructor!("\\lx@tex@moveright Dimension MoveableBox", sub[document, args, props] {
    construct_moved_box(document, args.get(1).and_then(Option::as_ref), props.get("x"))?;
  },
  reversion => "\\moveright#1#2",
  sizer => sub[whatsit] {
    moved_sizer(whatsit, 1)
  },
  after_digest => sub[whatsit] {
    let x = Dimension::new(whatsit.get_arg(1).map(|a| a.value_of()).unwrap_or(0));
    whatsit.set_property("x", x);
  });
});

/// `\moveleft`/`\moveright`: in a vertical box (`\ifinner`) `constructor` (tex.web §1073); in restricted horizontal
/// and math mode TeX's `report_illegal_case` (§1049-1050), one Error, the command ignored. In the main vertical list
/// and in a paragraph, whose mode is not TeX's after a heading or a display, the constructor's `enterHorizontal => 1`
/// as before (Perl TeX_Kern.pool.ltxml:122-131; `\everypar` as OD #148), then `constructor`: Perl's markup, no Error.
fn moving_horizontally(cs: &str, constructor: &str) -> Result<Vec<Digested>> {
  let mode = lookup_mode();
  let mode_name = if mode == pin!("restricted_horizontal") {
    "restricted horizontal"
  } else if mode == pin!("math") {
    "math"
  } else if mode == pin!("display_math") {
    "display math"
  } else {
    if !(mode == pin!("internal_vertical") && lookup_bool_sym(pin!("INNER_BOX"))) {
      enter_horizontal();
    }
    return invoke_token(&T_CS!(constructor));
  };
  Error!(
    "unexpected",
    cs,
    s!("You can't use `{cs}' in {mode_name} mode")
  );
  Ok(Vec::new())
}

/// Perl's template `<ltx:text xoffset='#x' _noautoclose='1'>#2</ltx:text>`; in a vertical box's list
/// (`ltx:_CaptureBlock_`) the moved box is a line of its own, in the element `\hbox` takes there
/// (TeX_Box.pool.ltxml:352-354); in one `ltx:p` a tableau's skew rows stood side by side (youngtab, 1007.4105).
fn construct_moved_box(
  document: &mut Document,
  content: Option<&Digested>,
  x: Option<&Stored>,
) -> Result<()> {
  let line = document.get_element().and_then(|current| {
    document::with_node_qname(&current, |qname| qname == "ltx:_CaptureBlock_").then(|| {
      if document::can_contain(&current, "#PCDATA") {
        "ltx:inline-block"
      } else {
        "ltx:p"
      }
    })
  });
  let line = match line {
    Some(tag) => {
      Some(document.open_element(tag, Some(string_map!("_noautoclose" => "true")), None)?)
    },
    None => None,
  };
  let xoffset = match x {
    Some(Stored::Dimension(x)) => x.to_string(),
    _ => String::new(),
  };
  let node = document.open_element(
    "ltx:text",
    Some(string_map!("xoffset" => xoffset, "_noautoclose" => "true")),
    None,
  )?;
  if let Some(content) = content {
    document.absorb(content, None)?;
  }
  document.maybe_close_node(&node)?;
  if let Some(line) = line {
    document.maybe_close_node(&line)?;
  }
  Ok(())
}

/// The size a box moved by `sign` × its dimen contributes to its vertical list (tex.web §670 `vpack`: `width(p)+s`,
/// the list at least 0pt wide; height and depth unmoved); set in a paragraph (Perl's path), the box's own size.
/// Reads `content` through `get_size` so assigned `\wd`/`\ht`/`\dp` and explicit `to`/`spread` dimensions are kept.
fn moved_sizer(whatsit: &Whatsit, sign: i64) -> Result<(Dimension, Dimension, Dimension)> {
  let vertical = whatsit.get_property("mode").is_some_and(
    |mode| matches!(&*mode, Stored::String(mode) if with(*mode, |m| m.ends_with("vertical"))),
  );
  let x = if vertical {
    sign * whatsit.get_arg(1).map(|a| a.value_of()).unwrap_or(0)
  } else {
    0
  };
  match whatsit.get_arg(2) {
    Some(content) => {
      let (w, h, d, ..) = content.clone().get_size(None)?;
      Ok((Dimension::new((w.value_of() + x).max(0)), h, d))
    },
    None => Ok((Dimension::new(0), Dimension::new(0), Dimension::new(0))),
  }
}

/// The size of a `\raisebox{raise}[height][depth]{box}` (latex.ltx:16373-16395): the raised box's, but for the height
/// and the depth it states. In a picture too (`\pic@raisebox`).
pub fn raisebox_sizer(whatsit: &Whatsit) -> Result<(Dimension, Dimension, Dimension)> {
  let stated = |n: usize| whatsit.get_arg(n).and_then(|arg| arg.get_dimension());
  let raise = stated(1).map_or(0, |raise| raise.value_of());
  let (width, height, depth) = raised_sizer(whatsit.get_arg(4), raise)?;
  Ok((
    width,
    stated(2).unwrap_or(height),
    stated(3).unwrap_or(depth),
  ))
}

/// Perl `raisedSizer` (TeX_Kern.pool.ltxml:86-92): the size of `content` raised
/// by `y` sp, its height and depth shifted and floored at 0 (tex.web §653, §1076:
/// `\raise` shifts the box; the enclosing list sees the moved extent).
/// Reads `content` through `get_size` (matching Perl `$box->getSize`) so assigned
/// `\wd`/`\ht`/`\dp` and explicit `to`/`spread` dimensions are kept.
/// `\raise`, `\lower` and `\raisebox` share it.
pub fn raised_sizer(
  content: Option<&Digested>,
  y: i64,
) -> Result<(Dimension, Dimension, Dimension)> {
  match content {
    Some(content) => {
      let (w, h, d, ..) = content.clone().get_size(None)?;
      Ok((
        w,
        Dimension::new((h.value_of() + y).max(0)),
        Dimension::new((d.value_of() - y).max(0)),
      ))
    },
    None => Ok((Dimension::new(0), Dimension::new(0), Dimension::new(0))),
  }
}
