//! TeX Glue
//!
//! Core TeX Implementation for LaTeXML
use std::cell::Cell;

use latexml_core::common::error::emit_warn;

use crate::{prelude::*, tex_paragraph::SKIP_AFTER_PARA};
static UNICODE_EM_SPACES: [(f64, char); 7] = [
  // Spaces to fake spacing, with width in ems
  (0.100, '\u{200A}'), // Hair space (thinner than thin space)
  (0.167, '\u{2006}'), // six-per-em
  (0.200, '\u{2009}'), // five-per-em, thin space
  (0.250, '\u{2005}'), // four-per-em, mid space
  (0.333, '\u{2004}'), // three-per-em, thick space
  (0.500, '\u{2002}'), // en-quad, "nut"
  (1.000, '\u{2003}'), // em-quad, "mutton"
];

/// The width in ems of a character [`dimension_to_spaces`] prints.
pub(crate) fn em_space_width(c: char) -> Option<f64> {
  UNICODE_EM_SPACES
    .iter()
    .find(|(_, space)| *space == c)
    .map(|(width, _)| *width)
}

// Spacing widths with their canonical TeX command (Perl @spaces in
// TeX_Glue.pool.ltxml L31-40). Used by `revert_skip` to recover the
// original macro name from a digested `\hskip` length, so reversions
// like `\quad` are preserved instead of decaying to `\hskip 10.0pt`.
static REVERT_SKIPS: [(f64, &str); 6] = [
  (0.200, "\\thinspace"), // five-per-em
  (0.250, "\\>"),         // four-per-em
  (0.333, "\\;"),         // three-per-em
  (0.500, "\\enskip"),    // en-quad
  (1.000, "\\quad"),      // em-quad
  (2.000, "\\qquad"),     // double em
];

/// String of spacing chars with width roughly equivalent to $dimen.
///
/// `font` is the font the skip was DIGESTED in — pass `Some` wherever it is
/// known, i.e. from every CONSTRUCTOR (`props["font"]`) and from any whatsit
/// (`get_font`). It matters because the width is expressed in **ems**, so the
/// glyph chosen depends entirely on which font supplies the em.
///
/// Perl `TeX_Glue.pool.ltxml` L44 reads the *live* `LookupValue('font')` here
/// instead. In a constructor that is the font at CONSTRUCTION time — i.e. the
/// one the document happens to end in, since Perl builds only after the whole
/// document is digested. Appending `\small` before `\end{document}` therefore
/// changes the space glyph chosen for a skip that occurred pages earlier. Rust
/// diverges deliberately (OXIDIZED_DESIGN #96): the ambient global made the
/// result depend on WHEN the build ran, which broke the eager/streaming
/// byte-identity invariant outright — streaming builds mid-document, so it read
/// the local font and produced U+2004 where the eager path produced Perl's
/// U+2009 (guard `streaming_matches_eager_on_cluster_regressions`, fixture
/// `fancyvrb_fontsize_numbers.tex`).
///
/// `None` keeps the old ambient read, and is correct for the DIGEST-time
/// callers, where `lookup_font()` already IS the digest font.
pub(crate) fn dimension_to_spaces(dimen: Dimension, font: Option<&Font>) -> String {
  let fs = match font {
    Some(f) => f.get_size().unwrap_or(1.0),
    None => lookup_font().unwrap().get_size().unwrap_or(1.0), // 1 em
  };
  let mut ems = dimen.pt_value(None) / fs;
  let mut s = String::default();
  for (w, space_char) in UNICODE_EM_SPACES.into_iter().rev() {
    if ems <= 0.0 {
      break;
    }
    if ems + 0.01 > w {
      let n = ((ems + 0.01) / w).floor() as usize;
      ems -= n as f64 * w;
      for _ in 0..n {
        s.push(space_char);
      }
    }
  }
  s
}

/// Revert a skip length to its canonical command (Perl
/// `revertSkip` in TeX_Glue.pool.ltxml L57-65). If `dimen` matches one
/// of the well-known em-multiple widths to within 0.01em, returns the
/// corresponding `\quad`/`\qquad`/`\enskip`/etc CS token. Otherwise
/// returns `<command> <dimen>` (e.g. `\hskip 10.0pt`). The em is that of `font`, the skip's own: cmr12's is 11.75pt.
pub(crate) fn revert_skip(command: Token, dimen: Dimension, font: Option<Rc<Font>>) -> Tokens {
  let em = font
    .or_else(lookup_font)
    .map_or(10.0 * 65536.0, |font| font.get_em_width() as f64);
  let ems = dimen.value_of() as f64 / em;
  for (w, cs) in REVERT_SKIPS.iter() {
    if ems > w + 0.01 {
      continue;
    }
    if ems < w + 0.01 && ems > w - 0.01 {
      return Tokens!(T_CS!(*cs));
    }
  }
  let dim_str = dimen.to_string();
  let mut out: Vec<Token> = vec![command];
  for ch in dim_str.chars() {
    out.push(T_OTHER!(ch.to_string()));
  }
  Tokens::new(out)
}

/// A fill's properties: glue (tex.web §1058, §1105) with no width of its own but its stretch.
fn fill_props() -> SymHashMap<Stored> {
  stored_map!("isSpace" => true, "isFill" => true, "isSkip" => true, "width" => Dimension::default())
}

/// `\hss`, `\hfilneg`: nothing to print; glue in a paragraph of a float, where a line can end at it (`line_breaks`).
fn fill_glue(cs: Token) -> Result<Vec<Digested>> {
  enter_horizontal();
  Ok(vec![crate::tex_penalties::listed_in_float(
    Tokens!(cs),
    fill_props(),
  )])
}

/// `\vfil`, `\vfill`, `\vss`, `\vfilneg`: the `\vskip` whatsit of the glue `glue` (tex.web §1060 `append_glue`), the
/// node `\unskip` removes (§1105), reverting to `cs`. In a float it ends a row of panels (2605.00442 Figs 13, 14;
/// 2206.03625 Fig. 5); in a box's own list the box sets it (`tex_box::vlist_glue`); the page's is dropped.
fn vertical_fill(cs: &str, glue: &str) -> Result<Vec<Digested>> {
  if !(lookup_bool("lx@in@float") || mode_ends_with("internal_vertical")) {
    return Ok(Vec::new());
  }
  let skip = Invocation!(T_CS!("\\vskip"), vec![Some(Tokens!(Explode!(glue)))]);
  let items = digest(skip)?.unlist();
  for item in &items {
    if let DigestedData::Whatsit(whatsit) = item.data() {
      whatsit
        .borrow_mut()
        .set_property("reversion", Tokens!(T_CS!(cs)));
    }
  }
  Ok(items)
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Glue Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  DefRegister!("\\lx@default@jot", Dimension::from_str("3pt")?);

  //======================================================================
  // Inserting, removing glue
  //----------------------------------------------------------------------
  // \hskip            c  inserts horizontal glue in a horizontal or math list.
  // \vskip            c  inserts vertical glue in a vertical list.
  // \unskip           c  removes a glue item from the current list.

  // \hskip handled similarly to \kern
  // \hskip can be ignored in certain situations...
  DefConstructor!("\\hskip Glue", sub[document, args, props] {
    unref!(args => length_digested);
    let length = match  length_digested.data() {
      DigestedData::RegisterValue(v) => v.into(),
      _ => Dimension::default()
    };
    let parent = document.get_node();
    if document::with_node_qname(parent, |name| name == "svg:g") {
      // Perl: TeX_Glue.pool.ltxml L71-76
      // SVG translate handling — append translate to parent's transform attribute
      let x = length.px_value(None);
      if x != 0.0 {
        let parent = document.get_node_mut();
        let transform = parent.get_attribute("transform").unwrap_or_default();
        let new_transform = if transform.is_empty() {
          s!("translate({x},0)")
        } else {
          s!("{transform} translate({x},0)")
        };
        parent.set_attribute("transform", &new_transform)?;
      }
    } else if in_svg(document) {
      Warn!("unexpected", "kern", s!("Lost hskip in SVG {length}"));
    } else if props.get("isMath") == Some(&Stored::Bool(true)) {
      // Perl: TeX_Glue.pool.ltxml L80 — in math, emit XMHint so the math
      // parser can absorb the spacing into the adjacent token's
      // lpadding/rpadding (or promote it to a virtual PUNCT for big skips).
      // Without this branch, `\qquad` after `,` lost its `rpadding="20.0pt"`.
      document.insert_element("ltx:XMHint", Vec::new(), Some(map!("width" => length.to_attribute())))?;
    } else {
      // The whatsit's OWN font, not the ambient one — see dimension_to_spaces.
      let font = match props.get("font") {
        Some(Stored::Font(f)) => Some(Rc::clone(f)),
        _ => None,
      };
      // Between a float's panels, the glue counts towards their row (the panel grid rule, `note_panel_separator`).
      let fill = prop_bool!(props, line_breaks::FILL_GLUE);
      crate::latex_constructs::note_panel_glue(document, false, length.value_of(), fill)?;
      let spaces = dimension_to_spaces(length, font.as_deref());
      document.absorb_string(&spaces, &SymHashMap::default())?;
    }
  },
  // Perl: enterHorizontal => 1
  enter_horizontal => true,
  // Perl `reversion => sub { revertSkip(T_CS('\hskip'), $_[1]); }`
  // (TeX_Glue.pool.ltxml L78). Recovers `\quad`/`\qquad`/`\enskip`/etc
  // when the skip width matches an em-multiple within 0.01em tolerance.
  reversion => sub[whatsit, args] {
    let length = match args.first().and_then(|o| o.as_ref()).map(|d| d.data()) {
      Some(DigestedData::RegisterValue(v)) => v.into(),
      _ => Dimension::default(),
    };
    Ok(revert_skip(T_CS!("\\hskip"), length, whatsit.get_font()?))
  },
  properties => sub[args] {
    unref!(args => length_digested);
    let width: Dimension = match length_digested.data() {
      DigestedData::RegisterValue(v) => v.into(),
      _ => Dimension::default()
    };
    // Perl `attributeForm => sub { DimensionToSpaces($_[1]) }` (TeX_Glue.pool.ltxml:85): in an attribute value
    // the skip is its spaces (a caption tag's `close` from w-art.cls's `\captionlabeldelim{\enskip}`, 1012.0703).
    let spaces = dimension_to_spaces(width, None);
    let fill = crate::latex_constructs::fills_a_line(length_digested);
    Ok(stored_map!(
      "width" => width, "isSpace" => true, "isSkip" => true, line_breaks::FILL_GLUE => fill,
      "attributeForm" => Stored::String(pin(&spaces))))
  });

  //======================================================================
  // Perl: "We should be combining adjacent vskips (?) And then add appropriate class/css for spacing to preceding
  // element" (TeX_Glue.pool.ltxml:89-90): the glue goes on the next paragraph (`note_skip_after_para`).
  DefConstructor!("\\vskip Glue", sub[document, args, props] {
    unref!(args => length);
    // Between a float's panels a `\vskip` ends their row (the panel grid rule, `note_panel_separator`).
    if prop_bool!(props, "panel_row_break") {
      crate::latex_constructs::note_panel_separator(document, "vskip", None)?;
    }
    let pt = length.pt_value(None);
    if pt <= 0.0 {
      // Negative or zero skip: do nothing
    } else if pt < 4.0 && document.is_closeable("ltx:p").is_some() {
      document.close_element("ltx:p")?;
    } else if !document::helpers::list_or_block_open_inside_para(document) && document.is_closeable("ltx:para").is_some() {
      // As `\par` (`\lx@normal@par`): a skip ends a paragraph, never a list or an inline sectional block open
      // inside it (`\preitem@par`'s `\vskip\itemsep` between two items of a `\trivlist`; KNOWN_PERL_ERRORS #456).
      document.close_element("ltx:para")?;
    }
    if pt != 0.0 && let Some(skip) = length.get_dimension() {
      note_skip_after_para(document, skip, prop_bool!(props, "in_paragraph"), prop_bool!(props, "vspace"),
        prop_bool!(props, "par_follows"))?;
    }},
    // Perl: leaveHorizontal => 1
    before_digest => {
      assign_value("lx@vskip@in@paragraph", lookup_mode() == pin!("horizontal"), None);
      leave_horizontal()?;
    },
    // Perl: height => $_[1] — stores glue value as height property
    // so getSize() returns it, making \noalign{\vskip X} contribute to row spacing
    properties => sub[args] {
      // The Glue argument arrives as a RegisterValue wrapping the glue.
      // Extract its base dimension for the height property.
      let height: Stored = match args[0].as_ref() {
        Some(d) => {
          if let Some(dim) = d.get_dimension() {
            Stored::Dimension(dim)
          } else {
            // Fallback: try converting via Stored
            Stored::from(d.clone())
          }
        },
        None => Stored::None,
      };
      // A `\vskip` in a float, not a `\vspace`'s (`\lx@vspace@mark`, latex_constructs sect12.rs), is a row break
      // between its panels.
      let vspace = lookup_bool("lx@vspace@mark");
      if vspace {
        assign_value("lx@vspace@mark", false, None);
      }
      let row_break = !vspace && lookup_bool("lx@in@float");
      // In an attribute vertical glue is nothing, not its `\vskip` reversion as Perl's: it adds no width to a line
      // (`\vspace*` in a renewed `\abstractname`, sigsam.sty:99, 1607.06945, 1502.02294). A raw `\vskip` after a word in
      // a horizontal list (a name digested as text, where no `\par` went in) ends the line, a space (tex.web §1094;
      // #1170); before any, TeX is still in vertical mode (`\vskip-3mm Abstract`, 2603.28538).
      let form = if vspace || mode_ends_with("vertical") || !list_has_text() { "" } else { " " };
      // (a `\vspace` a box's line takes in is a `\vadjust`: no line of its own, no height)
      let adjusts = vspace && adjusts_an_hbox();
      let height = if adjusts { Stored::Dimension(Dimension::new(0)) } else { height };
      Ok(stored_map!("isSpace" => true, "isSkip" => true, "attributeForm" => Stored::String(pin(form)),
        "isVerticalSpace" => true, "isBreak" => !adjusts,
        "height" => height, "panel_row_break" => row_break,
        "vspace" => vspace, "in_paragraph" => lookup_bool("lx@vskip@in@paragraph")))
    }
  );
  // Remove skip, if last on LIST — never below the paragraph's start (tex.web §1105, `peek_own_box`).
  DefPrimitive!("\\unskip", {
    if peek_own_box().is_some_and(|item| item.get_property_bool("isSkip")) {
      pop_own_box();
    }
  });

  //======================================================================
  // Horizontal skips
  //----------------------------------------------------------------------
  // \hfil             d  inserts first order infinitely stretchable horizontal glue in a horizontal
  // or math list. \hfill            d  inserts second order infinitely stretchable horizontal
  // glue in a horizontal or math list. \hfilneg          d  cancels the stretchability of \hfil.
  // \hss              d  inserts infinitely stretchable and shrinkable horizontal glue in a
  // horizontal or math list.
  // Perl: all have enterHorizontal => 1
  DefPrimitive!("\\hss", { fill_glue(T_CS!("\\hss")) });
  DefPrimitive!("\\hfilneg", { fill_glue(T_CS!("\\hfilneg")) });
  DefPrimitive!("\\hfil", {
    enter_horizontal();
    Tbox::new(
      pin!(" "),
      None,
      None,
      Tokens!(T_CS!("\\hfil")),
      fill_props(),
    )
  });
  DefPrimitive!("\\hfill", {
    enter_horizontal();
    Tbox::new(
      pin!(" "),
      None,
      None,
      Tokens!(T_CS!("\\hfill")),
      fill_props(),
    )
  });

  //======================================================================
  // Vertical skips
  //----------------------------------------------------------------------
  // \vfil             d  inserts first order infinitely stretchable vertical glue in a vertical
  // list. \vfill            d  inserts second order infinitely stretchable vertical glue in a
  // vertical list. \vfilneg          d  cancels the stretchability of \vfil.
  // \vss              d  insert infinitely stretchable and shrinkable vertical glue in a vertical
  // list.

  // Perl: all have leaveHorizontal => 1 and make no box
  DefPrimitive!("\\vfil", { vertical_fill("\\vfil", "0pt plus 1fil") }, leave_horizontal => true);
  DefPrimitive!("\\vfill", { vertical_fill("\\vfill", "0pt plus 1fill") }, leave_horizontal => true);
  DefPrimitive!("\\vss", { vertical_fill("\\vss", "0pt plus 1fil minus 1fil") }, leave_horizontal => true);
  DefPrimitive!("\\vfilneg", { vertical_fill("\\vfilneg", "0pt plus -1fil") }, leave_horizontal => true);

  //======================================================================
  // Lastskip
  //----------------------------------------------------------------------
  // \lastskip         iq is 0.0 pt or the last glue or muglue on the current list.

  DefRegister!("\\lastskip", Dimension::new(0), readonly => true, getter => {
    let skip = peek_own_box().filter(|item| item.get_property_bool("isSkip"));
    skip.map_or(Dimension::new(0), |skip| {
      // A vertical skip's size is its height (tex.web §424, as `\lastkern`): `\vskip3pt\par` read 0pt.
      let vertical = skip.get_property_bool("isVerticalSpace");
      let key = if vertical { "height" } else { "width" };
      match skip.get_property(key).as_deref() {
        Some(Stored::Dimension(size)) => *size,
        Some(other) => {
          emit_warn(
            "internal",
            "state",
            &format!("Unexpected type of \"{key}\" value in State: {other:?}"),
          );
          Dimension::new(0)
        },
        // An interword space has no width property: its width is the space's (`get_width`).
        None => match skip.get_width(None) {
          Ok(Some(RegisterValue::Dimension(width))) if !vertical => width,
          _ => Dimension::new(0),
        },
      }
    })
  });
});

thread_local! {
  /// The group depth at which the `\setbox` now reading its box runs, 0 outside any.
  static SETBOX_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// While it lives, the next box begun is the one a `\setbox` stores.
pub(crate) struct StoredBox(usize);

impl StoredBox {
  pub(crate) fn begin() -> Self { StoredBox(SETBOX_DEPTH.replace(undo_depth())) }
}

impl Drop for StoredBox {
  fn drop(&mut self) { SETBOX_DEPTH.set(self.0); }
}

/// Whether a `\vspace` stands in an `\hbox` its glue adds no height to: a `\vadjust` there (latex.ltx:9361-9370
/// `\@vspace`), dropped with the box's adjustments (tex.web §655) unless what holds the box is a vertical list, which
/// takes them: an alignment's cell (§799) or an `\hbox` appended in vertical mode (§1076), not one a `\setbox` stores.
/// 2003.02320 Fig. 4, 2009.10397.
fn adjusts_an_hbox() -> bool {
  let hbox = "restricted_horizontal";
  let box_mode = |frame| {
    is_value_bound("BOUND_MODE", Some(frame))
      .then(|| value_in_frame("BOUND_MODE", frame).map(|mode| mode.to_string()))
  };
  let depth = undo_depth();
  let mut own_frame = depth;
  for frame in 0..depth {
    if is_value_bound("alignCellGroup", Some(frame)) {
      return false;
    }
    match box_mode(frame) {
      None => {},
      Some(Some(mode)) if mode == "math" => {},
      Some(Some(mode)) if mode == hbox => {
        own_frame = frame;
        break;
      },
      Some(_) => return false,
    }
  }
  // (a lone `\hbox` sets the mode twice, for itself and for its group)
  let modes = value_history("MODE", 16);
  let around: Vec<_> = modes.iter().skip_while(|mode| *mode == "math").collect();
  let boxes = around.iter().take_while(|mode| **mode == hbox).count();
  let in_vertical_mode = around
    .get(boxes)
    .is_some_and(|mode| mode.ends_with("vertical"));
  // (the frames from the `\setbox` up to the box's own hold no other box)
  let setbox = SETBOX_DEPTH.get();
  let is_stored = setbox > 0
    && own_frame < depth
    && (own_frame + 1..depth.saturating_sub(setbox))
      .all(|frame| box_mode(frame).is_none_or(|mode| mode.as_deref() == Some(hbox)));
  boxes > 2 || boxes > 0 && (!in_vertical_mode || is_stored)
}

/// Whether the current list holds a word an attribute would print, after which a line end is a word boundary.
fn list_has_text() -> bool {
  with_own_box_list(|list| {
    list
      .iter()
      .any(|item| !item.to_attribute().trim_ascii().is_empty())
  })
}

/// Sum a `\vskip` that follows an `ltx:para` on that paragraph's parent, for the next paragraph to take if the net is
/// positive, as on TeX's vertical list (needspace's `\vskip\dimen@ … \vskip -\dimen@` nets 0; tex_paragraph.rs
/// `apply_skip_before`). A `\vspace` read in a paragraph is TeX's `\vadjust` there (latex.ltx
/// `\@vspace`), between paragraphs only when a `\par` follows it at once (`par_follows`, set by that `\par`).
fn note_skip_after_para(
  document: &Document,
  skip: Dimension,
  in_paragraph: bool,
  vspace: bool,
  par_follows: bool,
) -> Result<()> {
  if in_paragraph && vspace && !par_follows {
    return Ok(());
  }
  if let Some(mut parent) = document.get_element()
    && parent
      .get_last_element_child()
      .is_some_and(|last| document::helpers::is_para(&last))
    && !in_unspaced_container(&parent)
  {
    let held = parent
      .get_attribute(SKIP_AFTER_PARA)
      .and_then(|sp| sp.parse::<i64>().ok())
      .unwrap_or(0);
    parent.set_attribute(SKIP_AFTER_PARA, &(held + skip.value_of()).to_string())?;
  }
  Ok(())
}

/// A title page, a box (`minipage`, `\parbox`, `\vbox`, framed: built in `insert_block`'s capture, 2512.08710) or a
/// float, where no skip is kept (QA26 ruling, DG 2026-11-14).
fn in_unspaced_container(node: &Node) -> bool {
  let mut node = Some(node.clone());
  while let Some(n) = node {
    let unspaced = with(document::get_node_qname(&n), |q| {
      matches!(
        q,
        "ltx:_CaptureBlock_"
          | "ltx:titlepage"
          | "ltx:inline-block"
          | "ltx:inline-logical-block"
          | "ltx:figure"
          | "ltx:table"
          | "ltx:float"
      )
    });
    if unspaced {
      return true;
    }
    node = n.get_parent();
  }
  false
}
