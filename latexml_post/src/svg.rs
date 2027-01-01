//! SVG rendering processor.
//!
//! Port of `LaTeXML::Post::SVG` (522 lines of Perl).
//! Converts `ltx:picture` elements to SVG by traversing LaTeXML picture
//! primitives (g, path, line, rect, circle, ellipse, polygon, bezier,
//! arc, wedge, text, dots) and generating corresponding SVG elements.
//!
//! The coordinate system is mirrored: LaTeXML uses a bottom-left origin
//! with y increasing upward; SVG uses top-left with y increasing downward.
//! The top-level picture gets `transform="translate(0,h) scale(s,-s)"`: the `svg` is sized at the page's DPI (96, the
//! CSS inch) and drawn in the engine's pixels (100 dpi), `s` their ratio (OXIDIZED_DESIGN_DIVERGENCES #1332).

use std::{
  cell::{Cell, RefCell},
  f64::consts::PI,
};

use latexml_core::common::xml::is_descendant_or_self;
use libxml::tree::{Node, NodeType};
use rustc_hash::FxHashMap as HashMap;

use crate::{
  document::{NodeData, PostDocument, element_children_iter, get_xml_id},
  processor::{ProcessResult, Processor},
};

mod put_line;
use put_line::{has_no_width, is_line_piece, line_of};

const SVG_URI: &str = "http://www.w3.org/2000/svg";
/// The page's pixels per inch, the CSS inch's 96 (OXIDIZED_DESIGN_DIVERGENCES #1189), as images are sized.
const DPI: f64 = 96.0;
/// The resolution of the engine's picture coordinates (Perl `Dimension.pm:102` `pxValue`, `DPI` unset: 100).
const ENGINE_DPI: f64 = 100.0;

/// SVG post-processor.
///
/// Port of `LaTeXML::Post::SVG`.
pub struct SVG {
  name:       String,
  /// The pixels per inch the `svg` and each `foreignObject` are sized at: a latexml.sty `dpi=` (its `DPI` processing
  /// instruction, the resolution `graphics.rs` `effective_dpi` starts from), else [`DPI`].
  dpi:        f64,
  /// The pixels per inch the engine wrote the drawing's coordinates at: the same `dpi=`, rounded (Perl
  /// latexml.sty.ltxml:89 assigns `DPI`, which `pxValue` reads), else [`ENGINE_DPI`].
  engine_dpi: f64,
  /// How many clip paths are written, for their ids.
  clips:      Cell<usize>,
  /// Which lines hold words (`is_float_drawing`), by node: each line is read once a pass, not once for each of its
  /// pictures (1211.2024 timed out: PiCTeX draws a curve of thousands in one paragraph).
  lines:      RefCell<HashMap<usize, bool>>,
}

impl Default for SVG {
  fn default() -> Self { Self::new() }
}

impl SVG {
  pub fn new() -> Self {
    SVG {
      name:       "SVG".to_string(),
      dpi:        DPI,
      engine_dpi: ENGINE_DPI,
      clips:      Cell::new(0),
      lines:      RefCell::default(),
    }
  }

  /// The drawing's scale: one engine pixel in the `svg`'s.
  fn scale(&self) -> f64 { self.dpi / self.engine_dpi }

  /// A length in the `svg`'s pixels, at the page's DPI: the `svg`'s and each `foreignObject`'s size.
  fn page_px(&self, s: &str) -> f64 { to_px(s, self.dpi) }

  /// A length in the drawing's own units, the engine's pixels: what a coordinate, a transform or a shape's size says.
  fn user_px(&self, s: &str) -> f64 { self.page_px(s) / self.scale() }

  /// A shape's length attribute in the drawing's units: one in TeX points converted, any other kept.
  fn user_length(&self, value: &str) -> String {
    match value.trim().strip_suffix("pt") {
      Some(pt) if pt.trim().parse::<f64>().is_ok() => fmt_coord(self.user_px(value)),
      _ => value.to_string(),
    }
  }

  /// Convert a single ltx:picture node to SVG.
  ///
  /// Port of `SVG::ProcessSVG`.
  fn process_svg(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let width = node.get_attribute("width").map(|s| self.page_px(&s));
    let height = node.get_attribute("height").map(|s| self.page_px(&s));
    let clip = node.with_attribute(c"clip", |v| v == "true") == Some(true);
    // Chrome does not paint an outer svg it snaps to zero size, overflow and all (Firefox does): xfig's overlay
    // `picture(0,0)` lost its drawing and kept its labels (2207.04521, 1102.4738, 1109.1761, 1805.09284). So a
    // picture drawn past its box is at least 1px each way, a negative margin keeping TeX's box for the text around
    // it; Perl writes the raw size (SVG.pm:103-112). OXIDIZED_DESIGN_DIVERGENCES #1314, KNOWN_PERL_ERRORS #1473.
    let floored = |size: Option<f64>| size.filter(|&px| !clip && px < 1.0);
    let (thin, flat) = (floored(width), floored(height));
    let h = if flat.is_some() {
      1.0
    } else {
      height.unwrap_or(0.0)
    };

    // Build a group with the y-flip transform. The engine writes the drawing at 100 dpi (`pxValue`) and the `svg` is
    // sized at 96, as images are (OD #1189): a scale group brings the drawing to the `svg`'s pixels, so a `\put` at the
    // picture's width lands on its edge (Perl draws both at 100, SVG.pm:71-73).
    let children = self.convert_children(doc, node);

    let g_transform = format!("translate(0,{:.2}) {}", h, flip(self.scale()));
    let g = NodeData::Element {
      tag: "svg:g".to_string(),
      attributes: Some(HashMap::from_iter([("transform".to_string(), g_transform)])),
      children,
    };

    // `SVG.pm::ProcessSVG` L96-97: the picture's own attributes that are
    // valid on `svg:svg` move onto it (`copy_valid_attributes`, model-checked
    // in Perl — LaTeXML loads the full svg-structure schema, so `fill`/
    // `stroke` qualify; the allowlist here is `copy_valid_attrs`): the
    // `fill="none" stroke="none"` of the picture state, `class`, `style`.
    // The picture's `xml:id`, which Perl drops with the replaced node, is the `svg`'s, as a pgf picture's is
    // (OXIDIZED_DESIGN_DIVERGENCES #1190); a labelled picture keeps its own (`process`).
    let mut svg_attrs = self.copy_valid_attrs(node);
    if let Some(id) = get_xml_id(node)
      && !node.has_attribute("labels")
    {
      svg_attrs.insert("xml:id".to_string(), id);
    }
    // (its text size, `state_picture_text_size`)
    if let Some(own) = node.get_attribute("cssstyle") {
      let style = svg_attrs.entry("style".to_string()).or_default();
      *style = if style.is_empty() {
        own
      } else {
        format!("{};{style}", own.trim_end_matches(';'))
      };
    }
    svg_attrs.remove("width");
    svg_attrs.remove("height");
    svg_attrs.insert("version".to_string(), "1.1".to_string());
    if let Some(w) = width {
      svg_attrs.insert(
        "width".to_string(),
        format!("{:.2}", thin.map_or(w, |_| 1.0)),
      );
    }
    if let Some(h) = height {
      svg_attrs.insert(
        "height".to_string(),
        format!("{:.2}", flat.map_or(h, |_| 1.0)),
      );
    }
    // The margins take back the floor's extra pixel: the advance stays TeX's width (a negative one too), and the
    // margin box TeX's height above the baseline, where the picture's origin stays. A picture laid out as a block has
    // no advance, and auto margins center it, so a `margin-right` would push it to the right edge (1104.2983 S1.F1,
    // 2012.02570, math9906017). A centered one beside a panel, a flex item of the row, is centered on the row's line
    // by its top and bottom auto margins too, which a `margin-top` would lift to the line's top (1011.3705
    // Ch2.S1.fig1, 1712.02271 figure3, 1805.09284 S1.SS4.SSS8.fig1). A picture beside another sits on their line
    // (`picture_line`), text in it, and keeps both.
    let in_line = in_picture_line(doc, node);
    // The size is the `viewBox`'s too, so a stylesheet can scale the drawing (FIGURE_MODEL.md §3.3): not a floored
    // one's, whose extra pixel is no drawing, nor one of an overlay's line, whose pictures keep one scale (1104.2983).
    if !shares_its_line(doc, node)
      && let (Some(width), Some(height)) = (width, height)
      && width >= 1.0
      && height >= 1.0
    {
      svg_attrs.insert("viewBox".to_string(), format!("0 0 {width:.2} {height:.2}"));
      // (the size a scaled box that folded into the picture sets it at, in CSS px: latex_constructs `scale_thing`)
      let hint = |name: &str| node.get_attribute(name)?.parse::<f64>().ok();
      if let (Some(width), Some(height)) = (hint("imagewidth"), hint("imageheight")) {
        for (name, px) in [("width", width), ("height", height)] {
          svg_attrs.insert(name.to_string(), format!("{:.2}", px * self.dpi / DPI));
        }
        let style = svg_attrs.entry("style".to_string()).or_default();
        style.insert_str(0, "max-width:100%;height:auto;");
      }
      // (the class ar5iv.css scales a pgf picture's svg by, and pads in the dark: only a drawing of a float, never a
      // symbol a `{picture}` draws in a line or a formula)
      if is_float_drawing(doc, node, &mut self.lines.borrow_mut()) && !node.has_attribute("labels")
      {
        let class = svg_attrs.entry("class".to_string()).or_default();
        *class = format!("ltx_picture {class}").trim_end().to_string();
      }
    }
    let thin = thin.filter(|_| in_line || !is_block_picture(doc, node));
    let flat = flat.filter(|_| {
      in_line
        || !(is_centered(node)
          && !node.has_attribute("labels")
          && panel_row_line(doc, node) == Some(RowLine::Panels))
    });
    let margins: String = [("margin-right", thin), ("margin-top", flat)]
      .into_iter()
      .filter_map(|(side, px)| px.map(|px| format!("{side}:{:.2}px;", px - 1.0)))
      .collect();
    if !margins.is_empty() {
      let style = svg_attrs.entry("style".to_string()).or_default();
      if !style.is_empty() && !style.ends_with(';') {
        style.push(';');
      }
      style.push_str(&margins);
    }
    // (its fraction of its line box, as the stylesheets state an image's, LaTeXML-common.xsl `base-styling`)
    if !node.has_attribute("labels")
      && let Some(fraction) = node
        .get_attribute("panelwidth")
        .and_then(|w| w.parse::<f64>().ok())
    {
      let style = svg_attrs.entry("style".to_string()).or_default();
      *style = format!("--ltx-panel-width:{fraction};{style}");
    }
    if !clip {
      svg_attrs.insert("overflow".to_string(), "visible".to_string());
    }

    Some(NodeData::Element {
      tag:        "svg:svg".to_string(),
      attributes: Some(svg_attrs),
      children:   vec![g],
    })
  }

  /// Dispatch conversion of a single element.
  ///
  /// Port of `convertNode` + converter dispatch table.
  fn convert_node(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let tag = doc.get_qname(node)?;
    match tag.as_str() {
      "ltx:picture" => self.convert_picture(doc, node),
      "ltx:g" => self.convert_g(doc, node),
      "ltx:path" => self.convert_path(doc, node),
      "ltx:line" => self.convert_line(doc, node),
      "ltx:polygon" => self.convert_polygon(doc, node),
      "ltx:rect" => self.convert_rect(doc, node),
      "ltx:circle" => self.convert_circle(doc, node),
      "ltx:ellipse" => self.convert_ellipse(doc, node),
      "ltx:bezier" => self.convert_bezier(doc, node),
      "ltx:arc" => self.convert_arc(doc, node),
      "ltx:wedge" => self.convert_wedge(doc, node),
      "ltx:dots" => self.convert_dots(doc, node),
      "ltx:rule" | "ltx:text" if let Some(rule) = self.convert_rule(doc, node) => Some(rule),
      // An `svg:text` draws characters and `tspan`s only: a `foreignObject` or `svg:text` in it is not drawn (Perl's
      // `convertText` L256-261 nests them), so a text holding elements other than font runs is foreign whole:
      // overpic's image, `\put(0,0){\makebox(0,0)[bl]{\usebox\OVP@box}}` (2201.05136, 2003.04321, 2406.16860,
      // 2405.00666); so is one whose own frame, background, underline or family a text cannot say
      // (`\fbox{F \textbf{B}}`, `\colorbox{yellow}{\textbf{(a)}}`). OXIDIZED_DESIGN_DIVERGENCES #1293, #1299,
      // KNOWN_PERL_ERRORS #1442.
      "ltx:text" if is_label_text(doc, node) => self.convert_text(doc, node),
      // A box in a picture holding only pictures (`\put(x,y){\hbox{\circle{20}}}`; a `\savebox` of raw tpic specials
      // used in a `\put`) draws them at its own origin: a group, as a nested picture is. As a `foreignObject` of TeX's
      // zero size, a browser drew nothing (math/0606318's circles and arcs while eepic boxed them; OD #1313).
      "ltx:text" if is_picture_box(doc, node) => Some(NodeData::Element {
        tag:        "svg:g".to_string(),
        attributes: None,
        children:   self.convert_children(doc, node),
      }),
      "ltx:text" => {
        let one_line = keep_label_unbroken(doc, node);
        self.convert_foreign(doc, std::slice::from_ref(node), one_line)
      },
      _ => {
        // Foreign element: wrap in svg:foreignObject. A box or tabular put alone is a label too
        // (`\put(…){\scalebox{…}{…}}`), unless TeX set it at a measure.
        let one_line = matches!(
          tag.as_str(),
          "ltx:inline-block" | "ltx:inline-logical-block" | "ltx:tabular"
        ) && !is_measured_box(node)
          && keep_label_unbroken(doc, node);
        self.convert_foreign(doc, std::slice::from_ref(node), one_line)
      },
    }
  }

  /// A picture nested in a picture (`\put(x,y){\begin{picture}…}`). TeX sets the inner box with its
  /// lower-left corner at the `\put` point, so its content is already in the enclosing picture's y-up
  /// space: a picture of LaTeXML primitives is a plain group. A picture that is rendered SVG already
  /// (a tikzpicture's `svg:svg`, y-down) is flipped back once and kept as SVG. Perl's `convertPicture`
  /// (SVG.pm:191-197) flips every nested picture, mirroring it about its mid-height, and wraps a
  /// rendered `svg:svg` in a flipped `foreignObject` (`convertNode`'s else branch), mirroring it again:
  /// uantwerpenexam's title-page tikz overlay came out upside-down (OXIDIZED_DESIGN_DIVERGENCES #414).
  fn convert_picture(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let children: Vec<Node> = drawn_children(doc, node).collect();
    let rendered = !children.is_empty()
      && children.iter().all(|child| {
        child
          .get_namespace()
          .is_some_and(|ns| ns.get_href() == SVG_URI)
      });
    if !rendered {
      return Some(NodeData::Element {
        tag:        "svg:g".to_string(),
        attributes: None,
        children:   self.convert_children(doc, node),
      });
    }
    // A rendered picture's size is the engine's pixels already (pgf's `height="58.6"`), as its `svg`'s is.
    let h = node
      .get_attribute("height")
      .map(|s| parse_dim(&self.user_length(&s)))
      .unwrap_or(0.0);
    // TeX sets it by its baseline, which its `svg` says as the HTML line does: `vertical-align:-19.65px` hangs it below.
    let raised = children
      .iter()
      .find_map(|svg| svg_vertical_align(&svg.get_attribute("style")?))
      .unwrap_or(0.0);
    Some(NodeData::Element {
      tag:        "svg:g".to_string(),
      attributes: Some(HashMap::from_iter([(
        "transform".to_string(),
        format!("translate(0,{:.2}) scale(1,-1)", h + raised),
      )])),
      children:   children.into_iter().map(NodeData::XmlNode).collect(),
    })
  }

  fn convert_g(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    // Check for framed+fillframe
    if node.with_attribute(c"framed", |v| v == "true") == Some(true)
      && node.with_attribute(c"fillframe", |v| v == "true") == Some(true)
    {
      let fill = node
        .get_attribute("fill")
        .unwrap_or_else(|| "white".to_string());
      attrs.insert(
        "filter".to_string(),
        format!("url(#bg{})", fill.replace('#', "")),
      );
    }
    let children = self.convert_children(doc, node);
    Some(NodeData::Element {
      tag: "svg:g".to_string(),
      attributes: if attrs.is_empty() { None } else { Some(attrs) },
      children,
    })
  }

  fn convert_path(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let attrs = self.copy_valid_attrs(node);
    let children = self.convert_children(doc, node);
    Some(NodeData::Element {
      tag: "svg:path".to_string(),
      attributes: if attrs.is_empty() { None } else { Some(attrs) },
      children,
    })
  }

  fn convert_line(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    if let Some(points) = node.get_attribute("points") {
      attrs.insert("d".to_string(), format!("M {}", points));
    }
    let path = NodeData::Element {
      tag:        "svg:path".to_string(),
      attributes: Some(attrs),
      children:   self.convert_children(doc, node),
    };
    Some(self.with_arrowheads(node, path, |_| line_ends(node)))
  }

  fn convert_polygon(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    if let Some(points) = node.get_attribute("points") {
      attrs.insert("d".to_string(), format!("M {} z", points));
    }
    let children = self.convert_children(doc, node);
    Some(NodeData::Element {
      tag: "svg:path".to_string(),
      attributes: Some(attrs),
      children,
    })
  }

  fn convert_rect(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    if let Some(part) = node
      .get_attribute("part")
      .map(|s| s.trim().to_string())
      .filter(|s| !s.is_empty())
    {
      // Partial oval (`\oval(w,h)[t|b|l|r|tl|tr|bl|br]`) → `<svg:path>` (OXIDIZED_DESIGN #1595).
      let dim =
        |name: &str| parse_dim(&self.user_length(&node.get_attribute(name).unwrap_or_default()));
      let (x, y, w, h, rx) = (dim("x"), dim("y"), dim("width"), dim("height"), dim("rx"));
      match oval_path(&part, x, y, w, h, rx) {
        OvalPart::Path(d) => {
          for geometry in ["x", "y", "width", "height", "rx", "ry"] {
            attrs.remove(geometry);
          }
          attrs.insert("d".to_string(), d);
          return Some(NodeData::Element {
            tag:        "svg:path".to_string(),
            attributes: Some(attrs),
            children:   self.convert_children(doc, node),
          });
        },
        OvalPart::Empty => return None,
        OvalPart::Full => {},
      }
    }
    Some(NodeData::Element {
      tag:        "svg:rect".to_string(),
      attributes: if attrs.is_empty() { None } else { Some(attrs) },
      children:   self.convert_children(doc, node),
    })
  }

  fn convert_circle(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    for geometry in ["x", "y"] {
      attrs.remove(geometry); // SVG says `cx` and `cy` (epubcheck RSC-005)
    }
    if let Some(x) = node.get_attribute("x") {
      attrs.insert("cx".to_string(), self.user_length(&x));
    }
    if let Some(y) = node.get_attribute("y") {
      attrs.insert("cy".to_string(), self.user_length(&y));
    }
    Some(NodeData::Element {
      tag:        "svg:circle".to_string(),
      attributes: Some(attrs),
      children:   self.convert_children(doc, node),
    })
  }

  fn convert_ellipse(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    for geometry in ["x", "y"] {
      attrs.remove(geometry); // SVG says `cx` and `cy` (epubcheck RSC-005)
    }
    if let Some(x) = node.get_attribute("x") {
      attrs.insert("cx".to_string(), self.user_length(&x));
    }
    if let Some(y) = node.get_attribute("y") {
      attrs.insert("cy".to_string(), self.user_length(&y));
    }
    Some(NodeData::Element {
      tag:        "svg:ellipse".to_string(),
      attributes: Some(attrs),
      children:   self.convert_children(doc, node),
    })
  }

  fn convert_bezier(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let mut attrs = self.copy_valid_attrs(node);
    if let Some(points) = node.get_attribute("points") {
      let coords: Vec<f64> = explode_coord(&points);
      let n = coords.len() / 2;
      if n >= 2 {
        let x0 = coords[0];
        let y0 = coords[1];
        let cmd = match n {
          4 => "C",
          3 => "Q",
          _ => "T",
        };
        let rest: String = coords[2..]
          .chunks(2)
          .map(|p| format!("{:.2},{:.2}", p[0], p.get(1).unwrap_or(&0.0)))
          .collect::<Vec<_>>()
          .join(" ");
        attrs.insert(
          "d".to_string(),
          format!("M {:.2},{:.2} {} {}", x0, y0, cmd, rest),
        );
      }
    }
    if node.has_attribute("displayedpoints") {
      attrs.insert("stroke-dasharray".to_string(), "2".to_string());
    }
    let path = NodeData::Element {
      tag:        "svg:path".to_string(),
      attributes: Some(attrs),
      children:   self.convert_children(doc, node),
    };
    Some(self.with_arrowheads(node, path, |_| line_ends(node)))
  }

  fn convert_arc(&self, _doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let x = parse_dim(&node.get_attribute("x").unwrap_or_default());
    let y = parse_dim(&node.get_attribute("y").unwrap_or_default());
    let r = parse_dim(&node.get_attribute("r").unwrap_or_default());
    let a1 = parse_dim(&node.get_attribute("angle1").unwrap_or_default());
    let a2 = parse_dim(&node.get_attribute("angle2").unwrap_or_default());

    let mut bb = a2 - a1;
    if bb < 0.0 {
      bb += 360.0;
    }
    let large_arc = if bb > 180.0 { 1 } else { 0 };

    let a1r = a1 * PI / 180.0;
    let a2r = a2 * PI / 180.0;
    let x1 = x + r * a1r.cos();
    let y1 = y + r * a1r.sin();
    let x2 = x + r * a2r.cos();
    let y2 = y + r * a2r.sin();

    let d = format!(
      "M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2}",
      x1, y1, r, r, large_arc, x2, y2
    );

    // The arc's own presentation (`stroke`, `stroke-width`, a dash, a
    // `transform`) carries over, as `SVG.pm::convertArc` copies it
    // (`copy_valid_attributes($newArc, $node)`, L385-387): without it the arc
    // inherits the picture's `stroke="none"` and is invisible (`\psarc`,
    // axodraw's `\CArc`). Its geometry (`x`, `y`, `r`) is not valid on a path.
    let mut attrs = self.copy_valid_attrs(node);
    for geometry in ["x", "y", "r"] {
      attrs.remove(geometry);
    }
    attrs.insert("d".to_string(), d);
    let path = NodeData::Element {
      tag:        "svg:path".to_string(),
      attributes: Some(attrs),
      children:   vec![],
    };
    // A head points along the chord it covers (pstricks.pro `ArcArrow`).
    let at = |a: f64| [x + r * a.cos(), y + r * a.sin()];
    Some(self.with_arrowheads(node, path, |length| {
      let bend = (length / r).min(PI / 2.0);
      [(at(a1r), at(a1r + bend)), (at(a2r), at(a2r - bend))]
    }))
  }

  /// A line, curve or arc with the arrowheads its `terminators` ask for, a `<` or `>` before the `-` for its start and
  /// after it for its end (`getArrow`, `setArrows`, SVG.pm:405-429). `ends(length)` gives each end and the point behind
  /// it that a head of that length points from. Each head is a path, not Perl's marker (OD #1525): 1605.07806.
  fn with_arrowheads(
    &self,
    node: &Node,
    path: NodeData,
    ends: impl FnOnce(f64) -> [([f64; 2], [f64; 2]); 2],
  ) -> NodeData {
    let terminators = node.get_attribute("terminators").unwrap_or_default();
    let (start, end) = terminators.split_once('-').unwrap_or_default();
    let sign = |s: &str| s.chars().find(|c| matches!(c, '<' | '>'));
    let colour = |name: &str| node.get_attribute(name).filter(|c| c != "none");
    let fill = match node.get_attribute("stroke") {
      None => Some("black".to_string()),
      Some(_) => colour("stroke").or_else(|| colour("fill")),
    };
    let (signs, Some(fill)) = ([sign(start), sign(end)], fill) else {
      return path;
    };
    if signs == [None, None] {
      return path;
    }
    // pstricks states the head's length, 1.4 times its width by default (`arrowlength`); LaTeX's heads are glyphs of
    // the line font, whose width the head's line has (sect13.rs `\vector`); pict2e.sty:78-80 gives their size by it.
    let pt = self.engine_dpi / 72.27;
    let stated = node.get_attribute("arrowlength").map(|l| parse_dim(&l));
    let (length, width) = stated.map_or_else(
      || {
        let line = node.get_attribute("stroke-width");
        let width = 3.2 * line.map_or(0.4, |w| parse_dim(&w)) + 1.5;
        (1.52 * width * pt, width * pt)
      },
      |length| (length * pt, length * pt / 1.4),
    );
    let mut children = vec![path];
    for ((sign, outward), (tip, behind)) in signs.into_iter().zip(['<', '>']).zip(ends(length)) {
      let Some(sign) = sign else { continue };
      let (dx, dy) = (tip[0] - behind[0], tip[1] - behind[1]);
      let distance = dx.hypot(dy);
      if distance == 0.0 {
        continue; // no direction to point in
      }
      let (dx, dy) = (dx / distance, dy / distance);
      // The point `back` heads' lengths from the outline's front and `side` half-widths off the line.
      let at = |back: f64, side: f64| {
        let back = length * if sign == outward { back } else { 1.0 - back };
        let side = side * width / 2.0;
        let (x, y) = (
          tip[0] - back * dx - side * dy,
          tip[1] - back * dy + side * dx,
        );
        format!("{},{}", fmt_coord(x), fmt_coord(y))
      };
      let (front, left, right) = (at(0.0, 0.0), at(1.0, 1.0), at(1.0, -1.0));
      let d = if stated.is_some() {
        format!("M {front} L {left} {} {right} z", at(0.6, 0.0))
      } else {
        let (inner, outer) = (at(0.5, 0.25), at(0.5, -0.25));
        format!("M {front} Q {inner} {left} L {right} Q {outer} {front} z")
      };
      let mut attrs = HashMap::from_iter([
        ("d".to_string(), d),
        ("fill".to_string(), fill.clone()),
        ("stroke".to_string(), "none".to_string()),
      ]);
      if let Some(transform) = node.get_attribute("transform") {
        attrs.insert("transform".to_string(), transform);
      }
      children.push(NodeData::Element {
        tag:        "svg:path".to_string(),
        attributes: Some(attrs),
        children:   vec![],
      });
    }
    NodeData::Element {
      tag: "svg:g".to_string(),
      attributes: None,
      children,
    }
  }

  fn convert_wedge(&self, _doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let x = parse_dim(&node.get_attribute("x").unwrap_or_default());
    let y = parse_dim(&node.get_attribute("y").unwrap_or_default());
    let r = parse_dim(&node.get_attribute("r").unwrap_or_default());
    let a1 = parse_dim(&node.get_attribute("angle1").unwrap_or_default());
    let a2 = parse_dim(&node.get_attribute("angle2").unwrap_or_default());

    let mut bb = a2 - a1;
    if bb < 0.0 {
      bb += 360.0;
    }
    let large_arc = if bb > 180.0 { 1 } else { 0 };

    let a1r = a1 * PI / 180.0;
    let a2r = a2 * PI / 180.0;
    let x1 = x + r * a1r.cos();
    let y1 = y + r * a1r.sin();
    let x2 = x + r * a2r.cos();
    let y2 = y + r * a2r.sin();

    let d = format!(
      "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2} z",
      x, y, x1, y1, r, r, large_arc, x2, y2
    );

    let mut all_attrs = self.copy_valid_attrs(node);
    for geometry in ["x", "y", "r"] {
      all_attrs.remove(geometry);
    }
    all_attrs.insert("d".to_string(), d);

    Some(NodeData::Element {
      tag:        "svg:path".to_string(),
      attributes: Some(all_attrs),
      children:   vec![],
    })
  }

  fn convert_dots(&self, _doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let points = node.get_attribute("points").unwrap_or_default();
    let coords = explode_coord(&points);
    let dotsize = node
      .get_attribute("dotsize")
      .unwrap_or_else(|| "2".to_string());

    let mut circles = Vec::new();
    for chunk in coords.chunks(2) {
      if chunk.len() == 2 {
        circles.push(NodeData::Element {
          tag:        "svg:circle".to_string(),
          attributes: Some(HashMap::from_iter([
            ("cx".to_string(), format!("{:.2}", chunk[0])),
            ("cy".to_string(), format!("{:.2}", chunk[1])),
            ("r".to_string(), dotsize.clone()),
          ])),
          children:   vec![],
        });
      }
    }

    Some(NodeData::Element {
      tag:        "svg:g".to_string(),
      attributes: Some(self.copy_valid_attrs(node)), // the dots' `fill`: the picture's own is `none`
      children:   circles,
    })
  }

  fn convert_text(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let x = node.get_attribute("x").unwrap_or_else(|| "0".to_string());
    let y = node.get_attribute("y").unwrap_or_else(|| "0".to_string());
    // Mixed content, as `SVG.pm::convertText` (L256-261): characters as text, and a nested font run (`\small
    // \textbf{(1)} Hashing`) an `svg:tspan`, which SVG admits in a text where Perl nests an `svg:text` (2201.05989
    // Fig. 3); `convert_node` sends a text holding any other element to `convert_foreign`.
    let mut children = text_run_children(doc, node);

    let mut attrs = HashMap::default();
    // `\makebox[W][c|r]{…}` is `\hbox to W{\hss …\hss}` (latex.ltx:16083-16106 `\@imakebox`): the text is centred
    // on W/2 (ends at W), whatever the browser's font makes its width. Synthetic; 2003.04321's own hold formulas
    // (foreign, row PICMAKEBOXMATH).
    // Text needs to be un-flipped, and drawn in the page's pixels, as the HTML around the picture is: its `x` and `y`
    // too.
    let (x, anchor) = makebox_anchor(
      node,
      self.scale() * x.parse::<f64>().unwrap_or(0.0),
      self.dpi,
    );
    attrs.insert("x".to_string(), x);
    attrs.insert(
      "y".to_string(),
      fmt_coord(self.scale() * y.parse::<f64>().unwrap_or(0.0)),
    );
    if let Some(anchor) = anchor {
      attrs.insert("text-anchor".to_string(), anchor.to_string());
    }
    attrs.insert("transform".to_string(), flip(1.0 / self.scale()));
    // The label's own id (`tspan_of`'s rule): the one its `foreignObject` had, or its own where main drew a bare
    // `svg:text`. `\put(…){\small\textbf{(1)} Hashing}` keeps `p1.pic1.1` (the guard repro; 2201.05989 Fig. 8's
    // labels `S5.F8.pic1.2`-`.7`, while Fig. 3's joined runs keep theirs on the `tspan`s). Beyond Perl, whose
    // `svg:text` has no id: SVG.pm:53-60 `copy_valid_attributes` copies only what LaTeXML.model:329 admits (OD #1299).
    if let Some(id) = node.get_attribute("fragid").or_else(|| get_xml_id(node)) {
      attrs.insert("id".to_string(), id);
    }

    // Font attributes. A stylesheet's `svg text` rule beats a size or family the text says as an attribute (ar5iv.css
    // sets both), never one its `tspan` says: a label with either says its font on a `tspan` holding its content, so
    // `\small` stays 90% of the label size the stylesheet gives.
    let mut font = HashMap::default();
    font_attrs(node, &mut font);
    if font.contains_key("font-size") || font.contains_key("font-family") {
      children = vec![NodeData::Element {
        tag: "svg:tspan".to_string(),
        attributes: Some(font),
        children,
      }];
    } else {
      attrs.extend(font);
    }
    // Black unless the text says otherwise: Perl's font stack starts `{ fill => 'black' }` (SVG.pm:82, applied
    // by `convertText` L251-254 to an attribute the text does not set). The picture's own `fill="none"` (its
    // shapes are unfilled, latex_constructs.pool.ltxml:4960) is on the `svg:svg` and is inherited: without
    // this every picture label (`\put(…){text}`) was invisible in the HTML. A coloured label (`\color{white}`)
    // carries its colour as `color`, which fills it (Perl fills it black, KNOWN_PERL_ERRORS #1442).
    attrs.insert(
      "fill".to_string(),
      node
        .get_attribute("fill")
        .or_else(|| node.get_attribute("color"))
        .unwrap_or_else(|| "black".to_string()),
    );

    Some(NodeData::Element {
      tag: "svg:text".to_string(),
      attributes: Some(attrs),
      children,
    })
  }

  /// Wrap foreign (non-picture) elements in svg:foreignObject.
  ///
  /// Port of `SVG.pm::convertNode`'s else-branch (L148-183): the size comes
  /// from the node's own `width`/`height`/`depth` (or `imagewidth`/
  /// `imageheight` for an image), else from the CONTAINING `ltx:g`'s
  /// `innerwidth`/`innerheight`/`innerdepth`, else its `width`/`height`/
  /// `depth` — a `\makebox(0,0){$x$}` label's `<Math>` carries no size of its
  /// own, the `<g>` that `\put` built around it does. `1pt` (non-zero,
  /// required) when nothing is recorded.
  ///
  /// `one_line`: a `\\` was dropped from the label's own `\hbox` (`keep_label_unbroken`), so the group's
  /// `innerdepth`, which counts the lines it broke into, is not the one line's: depth 0, the line on the `\put` point.
  ///
  /// The `foreignObject` spans TeX's box, its top at the height above the `\put` point and its bottom at the depth
  /// below; Perl (L175-181) puts its top at height + depth and its bottom on the point (KNOWN_PERL_ERRORS #1487). Its
  /// group scales the page's pixels back, so its HTML is set at the page's size, as the images in it are sized.
  ///
  /// `nodes`: one label, or the pieces of one line (`put_line.rs`), whose size is the group's.
  fn convert_foreign(
    &self,
    doc: &PostDocument,
    nodes: &[Node],
    one_line: bool,
  ) -> Option<NodeData> {
    let node = nodes.first()?;
    let own = |name: &str| (nodes.len() == 1).then(|| node.get_attribute(name))?;
    // Only a `\put` group's size is its content's: stray content in a picture sits at the origin (TeX's current
    // point there), where Perl (L162-170) also reads the picture's own size and draws it at the top-left.
    let parent = node
      .get_parent()
      .filter(|p| doc.get_qname(p).as_deref() == Some("ltx:g"));
    let parent_attr = |name: &str| parent.as_ref().and_then(|p| p.get_attribute(name));
    let width = own("width")
      .or_else(|| own("imagewidth"))
      .or_else(|| parent_attr("innerwidth"))
      .or_else(|| parent_attr("width"))
      .unwrap_or_else(|| "1pt".to_string());
    let height = own("height")
      .or_else(|| own("imageheight"))
      .or_else(|| parent_attr("innerheight"))
      .or_else(|| parent_attr("height"))
      .unwrap_or_else(|| "1pt".to_string());
    let depth = own("depth")
      .or_else(|| parent_attr("innerdepth"))
      .or_else(|| parent_attr("depth"))
      .filter(|_| !one_line)
      .unwrap_or_else(|| "0pt".to_string());

    let content = if nodes.len() > 1 {
      line_of(doc, nodes)
    } else {
      NodeData::XmlNode(node.clone())
    };
    let fo = NodeData::Element {
      tag:        "svg:foreignObject".to_string(),
      attributes: Some(HashMap::from_iter([
        ("width".to_string(), format!("{:.2}", self.page_px(&width))),
        (
          "height".to_string(),
          format!("{:.2}", self.page_px(&height) + self.page_px(&depth)),
        ),
        ("overflow".to_string(), "visible".to_string()),
      ])),
      children:   vec![content],
    };

    Some(NodeData::Element {
      tag:        "svg:g".to_string(),
      attributes: Some(HashMap::from_iter([(
        "transform".to_string(),
        format!(
          "translate(0,{:.2}) {}",
          self.user_px(&height),
          flip(1.0 / self.scale())
        ),
      )])),
      children:   vec![fo],
    })
  }

  /// Convert all element children of a node. Adjacent font runs (`\put(…){\textbf{(1)} Hashing}`: sibling
  /// `ltx:text`s, `is_font_run`) flow one after the other in TeX's `\hbox`, so they
  /// are one `svg:text` of `tspan`s; Perl (`convertNode` per child) draws each at the group's origin, over each
  /// other (2201.05989 Fig. 3).
  fn convert_children(&self, doc: &PostDocument, node: &Node) -> Vec<NodeData> {
    self.convert_siblings(doc, &mut drawn_children(doc, node))
  }

  fn convert_siblings(
    &self,
    doc: &PostDocument,
    siblings: &mut dyn Iterator<Item = Node>,
  ) -> Vec<NodeData> {
    let mut converted = Vec::new();
    let mut run: Vec<Node> = Vec::new();
    while let Some(child) = siblings.next() {
      // (a box of no width before the line's first words leaves them at the origin, where it stands too: epic's dashes,
      // math0404003, stay in their places under a stylesheet that gives such a box its content's width)
      if is_line_piece(doc, &child) && (!run.is_empty() || !has_no_width(&child)) {
        run.push(child);
        continue;
      }
      self.flush_run(doc, &mut run, &mut converted);
      if doc.get_qname(&child).as_deref() == Some("ltx:clip") {
        let rest = self.convert_siblings(doc, siblings);
        converted.extend(self.clip_to(doc, &child, rest));
        break;
      }
      converted.extend(self.convert_node(doc, &child));
    }
    self.flush_run(doc, &mut run, &mut converted);
    converted
  }

  /// An `ltx:clip` (pstricks' `\psclip`) clips what follows it in its group, `rest`: each object of its paths is drawn,
  /// then clips the next object and `rest`, as each runs `clip` in PostScript (pst-code-box.tex:121-155). An object that
  /// draws no shape (an empty `\pscustom`, math0508349) clips nothing: an empty `clipPath` would hide everything.
  /// In TeX the end of an inner `\psclip` ends the outer clip too: `\end@psclip` runs PostScript's `initclip`. Here the outer
  /// clip holds to its own end.
  fn clip_to(&self, doc: &PostDocument, clip: &Node, rest: Vec<NodeData>) -> Vec<NodeData> {
    let objects: Vec<Node> = element_children_iter(clip)
      .flat_map(|path| element_children_iter(&path).collect::<Vec<_>>())
      .collect();
    objects.iter().rev().fold(rest, |inside, object| {
      let mut drawn: Vec<NodeData> = self.convert_node(doc, object).into_iter().collect();
      let mut shapes = Vec::new();
      for outline in &drawn {
        clip_shapes(outline, "", &mut shapes);
      }
      if shapes.is_empty() || inside.is_empty() {
        drawn.extend(inside);
        return drawn;
      }
      self.clips.set(self.clips.get() + 1);
      let id = format!("ltx_clip{}", self.clips.get());
      let reference = format!("url(#{id})");
      drawn.push(NodeData::Element {
        tag:        "svg:clipPath".to_string(),
        attributes: Some(HashMap::from_iter([("id".to_string(), id)])),
        children:   shapes,
      });
      drawn.push(NodeData::Element {
        tag:        "svg:g".to_string(),
        attributes: Some(HashMap::from_iter([("clip-path".to_string(), reference)])),
        children:   inside,
      });
      drawn
    })
  }

  /// One flowing run of siblings: a single one as itself, several texts as one `svg:text` (black, as
  /// `convert_text`'s) holding one `tspan` each, any others as one `foreignObject` (`put_line.rs`).
  fn flush_run(&self, doc: &PostDocument, run: &mut Vec<Node>, converted: &mut Vec<NodeData>) {
    match run.len() {
      0 => {},
      1 => converted.extend(self.convert_node(doc, &run[0])),
      _ if let Some(line) = self.convert_pieces(doc, run) => converted.push(line),
      _ => {
        let attrs = HashMap::from_iter([
          ("x".to_string(), "0".to_string()),
          ("y".to_string(), "0".to_string()),
          ("transform".to_string(), flip(1.0 / self.scale())),
          ("fill".to_string(), "black".to_string()),
        ]);
        let children = run.iter().map(|text| tspan_of(doc, text)).collect();
        converted.push(NodeData::Element {
          tag: "svg:text".to_string(),
          attributes: Some(attrs),
          children,
        });
      },
    }
    run.clear();
  }

  /// Copy valid SVG attributes from a LaTeXML node. A shape's size in TeX points (`\framebox(200,100)`'s frame,
  /// `width="200.0pt"`) is in the drawing's own units, the engine's pixels: SVG reads a `pt` as the CSS point, 1/72 in,
  /// at the `svg`'s scale (Perl copies it, KNOWN_PERL_ERRORS #1486).
  fn copy_valid_attrs(&self, node: &Node) -> HashMap<String, String> {
    let mut attrs = HashMap::default();
    let props = node.get_properties();
    for (key, value) in &props {
      match key.as_str() {
        "r" | "rx" | "ry" | "x" | "y" | "width" | "height" | "cx" | "cy" | "x1" | "y1" | "x2"
        | "y2" => {
          attrs.insert(key.clone(), self.user_length(value));
        },
        "d" | "fill" | "stroke" | "stroke-width" | "stroke-dasharray" | "stroke-linecap"
        | "stroke-linejoin" | "opacity" | "fill-opacity" | "stroke-opacity" | "transform"
        | "style" | "class" => {
          attrs.insert(key.clone(), value.clone());
        },
        "xml:id" => {},                // Skip: IDs handled separately
        k if k.starts_with('_') => {}, // Skip internal attributes
        _ => {},
      }
    }
    attrs
  }
}

impl Processor for SVG {
  fn get_name(&self) -> &str { &self.name }

  fn to_process(&self, doc: &PostDocument) -> Vec<Node> {
    doc.findnodes("//ltx:picture[child::*[not(local-name()='svg') and not(self::ltx:tags)]]")
  }

  fn process(&mut self, mut doc: PostDocument, nodes: Vec<Node>) -> ProcessResult {
    if !nodes.is_empty() {
      doc.add_namespace("svg", SVG_URI);
    }
    let dpi = crate::graphics::document_parameter(&doc, "DPI").filter(|&dpi| dpi > 0.0);
    self.dpi = dpi.unwrap_or(DPI);
    // The engine's `DPI` is the option rounded (latexml_sty `Number`), the basis its coordinates are in.
    self.engine_dpi = dpi.map_or(ENGINE_DPI, f64::round);
    // Every `ltx:picture` gets converted, as Perl's SVG.pm does: its
    // `convertNode` MOVES a foreign subtree into the `svg:foreignObject`
    // (SVG.pm:155-182), so a picture NESTED in that subtree — the
    // `\makebox(w,h)` inside a `\scalebox`ed box re-opens one — keeps its
    // identity and is converted by the next iteration in place. Here
    // `convert_foreign` deep-CLONES the subtree (document.rs `append_clone`)
    // and `replace_node` detaches the original, so the pre-collected inner
    // picture was processed detached and its live clone stayed a raw
    // `ltx:picture` — rendered `as-TeX` into an empty span, its text lost
    // (`\scalebox{4.5}{\makebox{\parbox{2cm}{…}}}` in a picture; simplecd's
    // jewel-case labels, sim-os-menus' terminal text). So: convert, then
    // look for pictures again until none is left — each pass turns at least
    // one raw picture into `svg:svg` and copies the others once, so fewer are
    // left, however deep they nest (nucl-th0412041: 42 levels, 1907.00817: 57).
    let mut pending = nodes;
    while !pending.is_empty()
      && let Some(root) = doc.get_document_element()
    {
      // (a pass frees the nodes it replaces, whose addresses the next pass's may have)
      self.lines.borrow_mut().clear();
      for node in &pending {
        // (in a picture this pass replaced, at any depth: its clone, in the document, is the next pass's)
        if !is_descendant_or_self(node, &root) {
          continue;
        }
        if let Some(svg) = self.process_svg(&doc, node) {
          let mut node_mut = node.clone();
          if node.has_attribute("labels") {
            // A labelled picture — the box a raw `\refstepcounter` numbered, carrying the step's label and number
            // (`Document::float_to_label_for`, OXIDIZED_DESIGN_DIVERGENCES #813) — is a reference's target: it stays,
            // with its id, `labels` and `ltx:tags`, around its drawing made SVG, as a pgf picture's is (rendered
            // `as-svg`, the id on the `svg`). Witnesses: 2506.01072 (`\newtcbtheorem`), 2505.20088
            // (`\newtcolorbox[auto counter]`), 2402.06608 (`[blend into=figures]`).
            let drawn: Vec<Node> = drawn_children(&doc, node).collect();
            doc.remove_nodes(&drawn);
            doc.add_nodes(&mut node_mut, &[svg]);
          } else {
            doc.replace_node(&node_mut, &[svg]);
          }
        }
      }
      let left = self.to_process(&doc);
      if left.len() >= pending.len() {
        Warn!(
          "unexpected",
          "ltx:picture",
          "{} pictures could not be made SVG, the first of them {}",
          left.len(),
          get_xml_id(&left[0]).unwrap_or_default()
        );
        break;
      }
      pending = left;
    }
    Ok(vec![doc])
  }
}

// ======================================================================
// Utility functions

/// The shapes a drawn object clips to, without the groups around them, which a `clipPath` does not admit (SVG 1.1
/// §14.3.5): each shape has its geometry and the groups' transforms, `outer` those outside `drawn`.
fn clip_shapes(drawn: &NodeData, outer: &str, shapes: &mut Vec<NodeData>) {
  let NodeData::Element { tag, attributes, children } = drawn else {
    return;
  };
  let mut attributes = attributes.clone().unwrap_or_default();
  let own = attributes.remove("transform").unwrap_or_default();
  let transform = format!("{outer} {own}").trim().to_string();
  match tag.as_str() {
    "svg:g" => {
      for child in children {
        clip_shapes(child, &transform, shapes);
      }
    },
    "svg:path" | "svg:rect" | "svg:circle" | "svg:ellipse" => {
      attributes.retain(|name, _| {
        matches!(
          name.as_str(),
          "d" | "x" | "y" | "width" | "height" | "cx" | "cy" | "r" | "rx" | "ry"
        )
      });
      if !transform.is_empty() {
        attributes.insert("transform".to_string(), transform);
      }
      shapes.push(NodeData::Element {
        tag:        tag.clone(),
        attributes: Some(attributes),
        children:   Vec::new(),
      });
    },
    _ => {},
  }
}

/// An svg `viewBox`'s four fields, `min-x min-y width height`, separated by whitespace and/or a comma (SVG 1.1 §7.7).
pub(crate) fn view_box(value: &str) -> Option<[&str; 4]> {
  let mut fields = value
    .split(|c: char| c == ',' || c.is_ascii_whitespace())
    .filter(|f| !f.is_empty());
  let four = [
    fields.next()?,
    fields.next()?,
    fields.next()?,
    fields.next()?,
  ];
  fields.next().is_none().then_some(four)
}

/// Whether the picture's svg is laid out as a block centered by auto margins: a centered one (`ltx_centering`,
/// LaTeXML.css `display:block; margin:auto`, in a paragraph, a figure or a flex cell), or one alone in its paragraph
/// (ar5iv.css `.ltx_para>svg:only-child`), where nothing follows it on its line. A labelled picture keeps its node
/// around the svg, which is then no child of the paragraph. A flex item of a panel row that shares its line with a
/// row break (`ltx_flex_break`, 100% wide), or the svg's paragraph that is one, keeps the advance: 1px would wrap it,
/// and the panels after it, onto another line (1011.3705 ThmExa7.fig1, 1710.06074, hep-ph0106212, 1712.02271 figure2).
fn is_block_picture(doc: &PostDocument, node: &Node) -> bool {
  let block = is_centered(node)
    || (!node.has_attribute("labels")
      && node.get_parent().is_some_and(|parent| {
        doc.get_qname(&parent).as_deref() == Some("ltx:para")
          && element_children_iter(&parent).count() == 1
      }));
  block
    && !on_break_line(doc, node)
    && !node
      .get_parent()
      .is_some_and(|parent| on_break_line(doc, &parent))
}

/// Whether the HTML sets the picture, no panel, on one line with a picture beside it (`LaTeXML-picture-xhtml.xsl`
/// `picture_line`; 1104.2983 S1.F1, 1712.02271 figure2).
fn in_picture_line(doc: &PostDocument, node: &Node) -> bool {
  !is_figure_panel(node) && !pictures_beside(doc, node).is_empty()
}

/// Whether the HTML sets the picture on a line of several: in one of pictures (`in_picture_line`), or a panel whose cell
/// the pictures beside it, no panels, join (an xfig drawing under its labels, 1712.02271 figure2).
fn shares_its_line(doc: &PostDocument, node: &Node) -> bool {
  let beside = pictures_beside(doc, node);
  !beside.is_empty() && !(is_figure_panel(node) && beside.iter().all(is_figure_panel))
}

fn is_figure_panel(node: &Node) -> bool {
  node
    .get_attribute("class")
    .is_some_and(|class| class.contains("ltx_figure_panel"))
}

/// The pictures right before and after one, nothing but a comment between (out of an `ltx:p`, white space too), in a
/// paragraph or a float's body.
fn pictures_beside(doc: &PostDocument, node: &Node) -> Vec<Node> {
  let is_picture =
    |n: &Node| matches!(doc.get_qname(n).as_deref(), Some("ltx:picture" | "svg:svg"));
  let Some(parent) = node.get_parent() else {
    return Vec::new();
  };
  let in_p = match doc.get_qname(&parent).as_deref() {
    Some("ltx:p") => true,
    Some("ltx:figure" | "ltx:table" | "ltx:float") => false,
    _ => return Vec::new(),
  };
  let beside = |step: fn(&Node) -> Option<Node>| {
    let mut at = step(node);
    while let Some(n) = at {
      match n.get_type() {
        Some(NodeType::ElementNode) => return is_picture(&n).then_some(n),
        // In an `ltx:p` a space is TeX's interword glue; XPath's `normalize-space` strips ASCII white space only.
        Some(NodeType::TextNode) if !in_p && n.get_content().trim_ascii().is_empty() => {},
        Some(NodeType::TextNode) => return None,
        _ => {},
      }
      at = step(&n);
    }
    None
  };
  [
    Node::get_prev_sibling as fn(&Node) -> Option<Node>,
    Node::get_next_sibling,
  ]
  .into_iter()
  .filter_map(beside)
  .collect()
}

/// Whether a float shows the picture as a drawing of its own (FIGURE_MODEL.md §3.3), its line known or not (1408.4134
/// Fig. 1): not one in a caption, a table, a note, a formula or another picture, nor one in a paragraph with words of its own
/// (the engine's `in_running_text` also looks into the boxes of the line).
fn is_float_drawing(doc: &PostDocument, node: &Node, lines: &mut HashMap<usize, bool>) -> bool {
  let names = |n: &Node, names: &[&str]| doc.get_qname(n).is_some_and(|q| names.contains(&&*q));
  let holds_words = |line: &Node| {
    line
      .get_child_nodes()
      .iter()
      .any(|child| match child.get_type() {
        Some(NodeType::TextNode) => !child.get_content().trim().is_empty(),
        _ => names(child, &["ltx:Math", "ltx:ref", "ltx:cite", "ltx:bibref"]),
      })
  };
  let mut in_line = true;
  for outer in std::iter::successors(node.get_parent(), Node::get_parent) {
    if names(&outer, &["ltx:figure", "ltx:table", "ltx:float"]) {
      return true;
    }
    in_line = in_line
      && names(&outer, &[
        "ltx:p", "ltx:text", "ltx:emph", "ltx:sup", "ltx:sub",
      ]);
    let holds_no_drawing = names(&outer, &[
      "ltx:caption",
      "ltx:toccaption",
      "ltx:tabular",
      "ltx:note",
      "ltx:Math",
      "ltx:picture",
    ]);
    if holds_no_drawing
      || in_line
        && *lines
          .entry(outer.to_hashable())
          .or_insert_with(|| holds_words(&outer))
    {
      return false;
    }
  }
  false
}

/// Whether the picture is centered (`ltx_centering`: LaTeXML.css `display:block; margin:auto`).
fn is_centered(node: &Node) -> bool {
  node
    .get_attribute("class")
    .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_centering"))
}

/// The line of a panel row a flex item sits on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowLine {
  /// The line of a row break (`ltx_flex_break`, 100% wide and zero high): only a zero-width item fits beside it.
  Break,
  /// A line of panels, whose auto margins center the item on both axes.
  Panels,
}

/// Whether a flex item on a row break's line keeps its advance (see [`panel_row_line`]).
fn on_break_line(doc: &PostDocument, node: &Node) -> bool {
  panel_row_line(doc, node) == Some(RowLine::Break)
}

/// Where the HTML sets the node straight into a `div.ltx_flex_figure` row, outside any `ltx_flex_cell` (the XSLT's
/// test, `LaTeXML-para-xhtml.xsl` `mode="inner"` and `build_subfigure`: a child of a figure, table or float with more
/// than one panel, `contains(@class,'ltx_figure_panel')`, in a caption-bounded run holding a panel, itself none):
/// `None` outside a row; on the line of an `ltx:break` when right after one, or right before one at the start of the
/// run or after another (a zero item fits there beside the 100% break); else on a line of panels.
fn panel_row_line(doc: &PostDocument, node: &Node) -> Option<RowLine> {
  let is_panel = |n: &Node| {
    n.get_attribute("class")
      .is_some_and(|class| class.contains("ltx_figure_panel"))
  };
  let is_caption = |n: &Node| doc.get_qname(n).as_deref() == Some("ltx:caption");
  let parent = node.get_parent().filter(|_| !is_panel(node))?;
  if !matches!(
    doc.get_qname(&parent).as_deref(),
    Some("ltx:figure" | "ltx:table" | "ltx:float")
  ) {
    return None;
  }
  // The XSLT renders no `ltx:tags` or `ltx:toccaption` into the row.
  let children: Vec<Node> = element_children_iter(&parent)
    .filter(|child| {
      !matches!(
        doc.get_qname(child).as_deref(),
        Some("ltx:tags" | "ltx:toccaption")
      )
    })
    .collect();
  let at = children.iter().position(|child| child == node)?;
  let start = children[..at]
    .iter()
    .rposition(is_caption)
    .map_or(0, |i| i + 1);
  let end = children[at..]
    .iter()
    .position(is_caption)
    .map_or(children.len(), |i| at + i);
  let is_break = |i: usize| doc.get_qname(&children[i]).as_deref() == Some("ltx:break");
  let after_break = at > start && is_break(at - 1);
  let before_break = at + 1 < end && is_break(at + 1) && (at == start || is_break(at - 1));
  let in_row = children.iter().filter(|child| is_panel(child)).count() > 1
    && children[start..end].iter().any(is_panel);
  in_row.then_some(if after_break || before_break {
    RowLine::Break
  } else {
    RowLine::Panels
  })
}

/// The px a rendered picture's `style` raises it by from its line (pgfsys_latexml_def.rs, xy_sty/picture.rs: px in a
/// picture).
fn svg_vertical_align(style: &str) -> Option<f64> {
  style.split(';').find_map(|declaration| {
    let value = declaration.trim().strip_prefix("vertical-align:")?;
    value.trim().strip_suffix("px")?.parse::<f64>().ok()
  })
}

/// A picture's element children but its `ltx:tags` (the number a labelled picture carries, OXIDIZED_DESIGN_DIVERGENCES
/// #813): what it draws.
fn drawn_children<'a>(doc: &'a PostDocument, node: &Node) -> impl Iterator<Item = Node> + 'a {
  element_children_iter(node).filter(|child| doc.get_qname(child).as_deref() != Some("ltx:tags"))
}

/// A `\put` label is an `\hbox`, which TeX never breaks, but its `foreignObject` is as wide as TeX's box and the
/// browser's font is wider: the label's span says `white-space:nowrap` (2405.00666: 58 labels on two or more lines),
/// inline so that it holds under any stylesheet, and so does each `ltx:p`/`ltx:td` in it, whose classes both
/// stylesheets set `normal` (LaTeXML.css `.ltx_p`, ar5iv.css `.ltx_td` and its `.ltx_text:has(>.ltx_parbox)`). A box
/// TeX set at a measure breaks its lines there (`white-space:normal`), its content untouched. A `\\` or `\newline`
/// in the label's own `\hbox` is the kernel's `\@gnewline` (`\unskip … \nobreak\hfil\break`, latex.ltx:9262): in
/// restricted horizontal mode its `\break` does nothing and its `\unskip` drops the space before it (its `\hfil` only
/// stretches in a box set wider than its text: row PICBREAKHFIL); its `ltx:break` is dropped, and the result says
/// whether one was.
fn keep_label_unbroken(doc: &PostDocument, label: &Node) -> bool {
  add_cssstyle(label, "white-space:nowrap");
  // Each pending node with whether it is in the label's own `\hbox` (a `\shortstack`'s or `\vbox`'s lines are not).
  let hbox = doc.get_qname(label).as_deref() == Some("ltx:text") || is_transformed(label);
  let mut pending: Vec<(Node, bool)> = element_children_iter(label).map(|c| (c, hbox)).collect();
  let mut dropped = false;
  while let Some((mut node, in_hbox)) = pending.pop() {
    let qname = doc.get_qname(&node);
    if qname.as_deref() == Some("ltx:picture") {
      continue; // a picture in the label converts its own labels (`convert_picture`)
    }
    if is_measured_box(&node) {
      add_cssstyle(&node, "white-space:normal");
      continue;
    }
    match qname.as_deref() {
      Some("ltx:break") if in_hbox => {
        node.unlink_node();
        dropped = true;
        continue;
      },
      Some("ltx:p" | "ltx:td") => add_cssstyle(&node, "white-space:nowrap"),
      Some("ltx:text") if element_children_iter(&node).any(|c| is_measured_box(&c)) => {
        add_cssstyle(&node, "white-space:nowrap")
      },
      _ => {},
    }
    // A transformed box's content is an `\hbox` as well (in its `ltx:p`); any other box or a tabular is not.
    let in_hbox =
      in_hbox && (matches!(qname.as_deref(), Some("ltx:text" | "ltx:p")) || is_transformed(&node));
    pending.extend(element_children_iter(&node).map(|c| (c, in_hbox)));
  }
  dropped
}

/// A box TeX set at a measure: a `\parbox`, `minipage` or `p{}` cell, and in a picture a `\vbox`/`\vtop` of paragraphs
/// of text (their lines `\hsize` wide), record their `width` and `vattach` (on an `inline-block`, or on the `ltx:p` a
/// box alone in another becomes). A `\vbox` holding an `\hbox`, beside its paragraphs or in one, records no width
/// (`tex_box.rs` `note_paragraph_width`): an `\hbox` never breaks. A `\scalebox`, `\resizebox` or `\rotatebox`
/// records a `width` too, but its content is an `\hbox`, transformed (the schema's `Transformable.attributes`).
fn is_measured_box(node: &Node) -> bool {
  node.get_attribute("vattach").is_some()
    && node.get_attribute("width").is_some()
    && !is_transformed(node)
}

/// A box carrying any of the schema's `Transformable.attributes` (`\scalebox`, `\resizebox`, `\rotatebox`).
fn is_transformed(node: &Node) -> bool {
  ["xscale", "yscale", "angle", "xtranslate", "ytranslate"]
    .iter()
    .any(|attr| node.get_attribute(attr).is_some())
}

/// The attributes a font run may carry and an `svg:tspan` can say: its font, size and colour, and its `xml:id`
/// (`get_properties` keys attributes by local name) with the `fragid` the post-processor derives from it.
const RUN_ATTRIBUTES: [&str; 5] = ["id", "fragid", "font", "fontsize", "color"];

/// What a label's `svg:text` says besides a run's attributes: its place, its fill and the width and alignment of a
/// `\makebox[W][pos]` (`makebox_anchor`).
const LABEL_ATTRIBUTES: [&str; 5] = ["x", "y", "fill", "width", "align"];

/// A label an `svg:text` can draw: carrying only `RUN_ATTRIBUTES` and `LABEL_ATTRIBUTES` with a font SVG can say,
/// holding characters and font runs. A frame, a background, a class (`ltx_underline`), a `cssstyle` or a measure
/// needs the HTML of `convert_foreign`.
fn is_label_text(doc: &PostDocument, node: &Node) -> bool {
  says_only(node, &[&RUN_ATTRIBUTES, &LABEL_ATTRIBUTES]) && holds_runs(doc, node)
}

/// An `ltx:text` that is a bare box of pictures: no attribute but its id and its size, an `ltx:picture` for every element
/// child, and no text but blanks.
fn is_picture_box(doc: &PostDocument, node: &Node) -> bool {
  says_only(node, &[&["id", "fragid", "width", "height", "depth"]])
    && node.get_attribute("font").is_none()
    && element_children_iter(node).next().is_some()
    && element_children_iter(node)
      .all(|child| doc.get_qname(&child).as_deref() == Some("ltx:picture"))
    && std::iter::successors(node.get_first_child(), |c| c.get_next_sibling())
      .filter(|child| child.get_type() == Some(NodeType::TextNode))
      .all(|child| child.get_content().trim().is_empty())
}

/// An `ltx:text` carrying only `RUN_ATTRIBUTES` with a font SVG can say, holding characters and font runs: a `tspan`,
/// which flows after what precedes it. One placed by its own `x`/`y` or set at a width (`\makebox[W]`) is not one.
fn is_font_run(doc: &PostDocument, node: &Node) -> bool {
  doc.get_qname(node).as_deref() == Some("ltx:text")
    && says_only(node, &[&RUN_ATTRIBUTES])
    && holds_runs(doc, node)
}

/// Whether every attribute of `node` but the internal `_…` ones is in one of `allowed`, and its font's words all
/// have an SVG attribute (`font_words`).
fn says_only(node: &Node, allowed: &[&[&str]]) -> bool {
  node
    .get_properties()
    .keys()
    .all(|attr| attr.starts_with('_') || allowed.iter().any(|list| list.contains(&attr.as_str())))
    && node
      .get_attribute("font")
      .is_none_or(|font| font_words(&font).is_some())
}

/// Whether every element child of `node` is a font run.
fn holds_runs(doc: &PostDocument, node: &Node) -> bool {
  element_children_iter(node).all(|child| is_font_run(doc, &child))
}

/// A text's content as `svg:text` content: its characters, and each nested font run a `tspan`.
fn text_run_children(doc: &PostDocument, node: &Node) -> Vec<NodeData> {
  std::iter::successors(node.get_first_child(), |c| c.get_next_sibling())
    .filter_map(|child| match child.get_type() {
      Some(NodeType::TextNode) => Some(NodeData::Text(child.get_content())),
      Some(NodeType::ElementNode) => Some(tspan_of(doc, &child)),
      _ => None,
    })
    .collect()
}

/// A font run as an `svg:tspan`: its font attributes and its colour as `fill` (Perl's `convertText` nests an
/// `svg:text`, which is not drawn, KNOWN_PERL_ERRORS #1442).
fn tspan_of(doc: &PostDocument, node: &Node) -> NodeData {
  let mut attrs = HashMap::default();
  font_attrs(node, &mut attrs);
  if let Some(color) = node.get_attribute("color") {
    attrs.insert("fill".to_string(), color);
  }
  // The run's id, as the HTML of its `foreignObject` said it (`add_id`: the `fragid`): a reference's target.
  if let Some(id) = node.get_attribute("fragid").or_else(|| get_xml_id(node)) {
    attrs.insert("id".to_string(), id);
  }
  NodeData::Element {
    tag:        "svg:tspan".to_string(),
    attributes: if attrs.is_empty() { None } else { Some(attrs) },
    children:   text_run_children(doc, node),
  }
}

/// SVG font attributes for an `ltx:text`'s `fontsize` and `font` (SVG.pm `convertText` L230-254). Each word of the
/// font says its own attribute, so a nested `medium` run resets its parent's bold; Perl keeps the first word its chain
/// matches, writes `upright` as `font-variant` and drops the family (L247-248).
fn font_attrs(node: &Node, attrs: &mut HashMap<String, String>) {
  if let Some(fontsize) = node.get_attribute("fontsize") {
    attrs.insert("font-size".to_string(), fontsize);
  }
  if let Some(words) = node
    .get_attribute("font")
    .and_then(|font| font_words(&font))
  {
    for (attr, value) in words {
      attrs.insert(attr.to_string(), value.to_string());
    }
  }
}

/// The SVG attribute of each word of a `font` (`Font.pm` family, series, shape), or `None` when a word has none: a
/// `caligraphic`, `fraktur`, `script` or `blackboard` family is drawn by the HTML of a `foreignObject`.
fn font_words(font: &str) -> Option<Vec<(&'static str, &'static str)>> {
  font
    .split_whitespace()
    .map(|word| match word {
      "serif" => Some(("font-family", "serif")),
      "sansserif" => Some(("font-family", "sans-serif")),
      "typewriter" => Some(("font-family", "monospace")),
      "italic" => Some(("font-style", "italic")),
      "slanted" => Some(("font-style", "oblique")),
      "upright" => Some(("font-style", "normal")),
      "bold" => Some(("font-weight", "bold")),
      "medium" => Some(("font-weight", "normal")),
      "smallcaps" => Some(("font-variant", "small-caps")),
      _ => None,
    })
    .collect()
}

/// A text set at a width `W` by `\makebox[W][pos]` (`width` and `align`): the `x` and `text-anchor` that put it
/// where TeX's `\hbox to W` does: `center` at W/2 (`middle`), `right` ending at W (`end`), else from 0. `x` and the
/// shift are in the text's own pixels, the page's (at `dpi`).
fn makebox_anchor(node: &Node, x: f64, dpi: f64) -> (String, Option<&'static str>) {
  let (Some(width), Some(align)) = (node.get_attribute("width"), node.get_attribute("align"))
  else {
    return (fmt_coord(x), None);
  };
  let (fraction, anchor) = match align.as_str() {
    "center" => (0.5, "middle"),
    "right" => (1.0, "end"),
    _ => return (fmt_coord(x), None),
  };
  (fmt_coord(x + fraction * to_px(&width, dpi)), Some(anchor))
}

/// The y-flip at a scale: `scale(k,-k)`, six decimals at most.
fn flip(k: f64) -> String {
  let k = format!("{k:.6}");
  let k = k.trim_end_matches('0').trim_end_matches('.');
  format!("scale({k},-{k})")
}

/// A coordinate as `svg.rs` writes one: two decimals, trailing zeros dropped ("0", "51.03").
fn fmt_coord(v: f64) -> String {
  let s = format!("{v:.2}");
  let s = s.trim_end_matches('0').trim_end_matches('.');
  if s == "-0" {
    "0".to_string()
  } else {
    s.to_string()
  }
}

/// Append a declaration to a node's `cssstyle`.
fn add_cssstyle(node: &Node, declaration: &str) {
  let style = match node.get_attribute("cssstyle") {
    Some(s) if !s.is_empty() => format!("{s};{declaration}"),
    _ => declaration.to_string(),
  };
  node.clone().set_attribute("cssstyle", &style).ok();
}

/// The px number of a `margin-right:<n>px` in an svg's `style`: what `process_svg` takes back from a picture it drew
/// 1px wide.
pub(crate) fn margin_right(style: &str) -> Option<&str> {
  style.split(';').find_map(|decl| {
    decl
      .trim()
      .strip_prefix("margin-right:")?
      .trim()
      .strip_suffix("px")
  })
}

/// Convert a TeX dimension string to SVG pixels at `dpi` pixels per inch.
///
/// Port of `to_px`.
fn to_px(s: &str, dpi: f64) -> f64 {
  let trimmed = s.trim();
  if let Some(pt) = trimmed.strip_suffix("pt") {
    pt.trim().parse::<f64>().unwrap_or(0.0) * dpi / 72.27
  } else if let Some(px) = trimmed.strip_suffix("px") {
    px.trim().parse::<f64>().unwrap_or(0.0)
  } else if let Some(em) = trimmed.strip_suffix("em") {
    em.trim().parse::<f64>().unwrap_or(0.0) * 10.0 // rough
  } else {
    trimmed.parse::<f64>().unwrap_or(0.0)
  }
}

/// Parse a dimension string to a float.
fn parse_dim(s: &str) -> f64 {
  let trimmed = s.trim();
  let num: String = trimmed
    .chars()
    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+')
    .collect();
  num.parse::<f64>().unwrap_or(0.0)
}

/// The two ends of a line's or curve's `points`, each with the nearest other point: the way it leaves that end.
fn line_ends(node: &Node) -> [([f64; 2], [f64; 2]); 2] {
  let coordinates = explode_coord(&node.get_attribute("points").unwrap_or_default());
  let points = coordinates.as_chunks::<2>().0;
  let first = points.first().copied().unwrap_or_default();
  let last = points.last().copied().unwrap_or_default();
  let after = points.iter().copied().find(|&p| p != first);
  let before = points.iter().rev().copied().find(|&p| p != last);
  [
    (first, after.unwrap_or(first)),
    (last, before.unwrap_or(last)),
  ]
}

/// Explode a space/comma-separated coordinate string into floats.
fn explode_coord(s: &str) -> Vec<f64> {
  s.split([' ', ','])
    .filter(|s| !s.is_empty())
    .filter_map(|s| s.trim().parse::<f64>().ok())
    .collect()
}

/// Result of resolving an `\oval(w,h)[part]` specification.
#[derive(Debug, PartialEq, Eq)]
enum OvalPart {
  /// All four quadrants kept — keep as `<svg:rect>`.
  Full,
  /// Opposite sides suppressed (e.g. `[tb]`, `[lr]`) — draw nothing (matches `pict2e.sty:568-580`).
  Empty,
  /// One or two adjacent quadrants — draw as `<svg:path d="..."/>`.
  Path(String),
}

/// Generate an SVG path for a partial rounded rectangle (`\oval(w,h)[part]`) in LaTeXML's Y-up
/// picture coordinate system (`y` is the bottom edge, `y + h` is the top edge, outer group applies
/// `scale(s, -s)`).
///
/// Quadrant selection follows `latex.ltx:17021-17024` / `pict2e.sty:576-580` (`t` drops bottom,
/// `b` drops top, `l` drops right, `r` drops left; unknown characters are ignored). Tracing
/// clockwise in Y-up (`tl → tr → br → bl`, decreasing angle) uses SVG `sweep-flag = 0` so corner
/// arcs bow outward. Replaces Perl's broken Y-down `ovalPath` (`SVG.pm:439-468`; OXIDIZED_DESIGN
/// #1595, KNOWN_PERL_ERRORS #1703).
fn oval_path(part: &str, x: f64, y: f64, w: f64, h: f64, r: f64) -> OvalPart {
  let (mut keep_top, mut keep_bottom, mut keep_left, mut keep_right) = (true, true, true, true);
  for ch in part.chars() {
    match ch {
      't' => keep_bottom = false,
      'b' => keep_top = false,
      'l' => keep_right = false,
      'r' => keep_left = false,
      _ => {},
    }
  }

  let (x0, x1) = (x.min(x + w), x.max(x + w));
  let (y0, y1) = (y.min(y + h), y.max(y + h));
  let xm = (x0 + x1) * 0.5;
  let ym = (y0 + y1) * 0.5;
  let r = r.clamp(0.0, ((x1 - x0) * 0.5).min((y1 - y0) * 0.5));

  struct Path {
    buf: String,
    cur: (f64, f64),
  }
  impl Path {
    fn start(x: f64, y: f64) -> Self {
      Self {
        buf: format!("M {} {}", fmt_coord(x), fmt_coord(y)),
        cur: (x, y),
      }
    }
    fn line_to(&mut self, x: f64, y: f64) {
      if (x - self.cur.0).abs() < 1e-6 && (y - self.cur.1).abs() < 1e-6 {
        return;
      }
      self
        .buf
        .push_str(&format!(" L {} {}", fmt_coord(x), fmt_coord(y)));
      self.cur = (x, y);
    }
    fn arc_to(&mut self, r: f64, x: f64, y: f64) {
      if (x - self.cur.0).abs() < 1e-6 && (y - self.cur.1).abs() < 1e-6 {
        return;
      }
      if r < 1e-6 {
        self.line_to(x, y);
        return;
      }
      let rs = fmt_coord(r);
      self.buf.push_str(&format!(
        " A {rs} {rs} 0 0 0 {} {}",
        fmt_coord(x),
        fmt_coord(y)
      ));
      self.cur = (x, y);
    }
  }

  match (keep_top, keep_bottom, keep_left, keep_right) {
    (true, true, true, true) => OvalPart::Full,
    (false, false, ..) | (_, _, false, false) => OvalPart::Empty,
    (true, false, true, true) => {
      // [t]: top half (left midpoint → TL → top → TR → right midpoint)
      let mut p = Path::start(x0, ym);
      p.line_to(x0, y1 - r);
      p.arc_to(r, x0 + r, y1);
      p.line_to(x1 - r, y1);
      p.arc_to(r, x1, y1 - r);
      p.line_to(x1, ym);
      OvalPart::Path(p.buf)
    },
    (false, true, true, true) => {
      // [b]: bottom half (right midpoint → BR → bottom → BL → left midpoint)
      let mut p = Path::start(x1, ym);
      p.line_to(x1, y0 + r);
      p.arc_to(r, x1 - r, y0);
      p.line_to(x0 + r, y0);
      p.arc_to(r, x0, y0 + r);
      p.line_to(x0, ym);
      OvalPart::Path(p.buf)
    },
    (true, true, true, false) => {
      // [l]: left half (bottom midpoint → BL → left → TL → top midpoint)
      let mut p = Path::start(xm, y0);
      p.line_to(x0 + r, y0);
      p.arc_to(r, x0, y0 + r);
      p.line_to(x0, y1 - r);
      p.arc_to(r, x0 + r, y1);
      p.line_to(xm, y1);
      OvalPart::Path(p.buf)
    },
    (true, true, false, true) => {
      // [r]: right half (top midpoint → TR → right → BR → bottom midpoint)
      let mut p = Path::start(xm, y1);
      p.line_to(x1 - r, y1);
      p.arc_to(r, x1, y1 - r);
      p.line_to(x1, y0 + r);
      p.arc_to(r, x1 - r, y0);
      p.line_to(xm, y0);
      OvalPart::Path(p.buf)
    },
    (true, false, true, false) => {
      // [tl] / [lt]
      let mut p = Path::start(x0, ym);
      p.line_to(x0, y1 - r);
      p.arc_to(r, x0 + r, y1);
      p.line_to(xm, y1);
      OvalPart::Path(p.buf)
    },
    (true, false, false, true) => {
      // [tr] / [rt]
      let mut p = Path::start(xm, y1);
      p.line_to(x1 - r, y1);
      p.arc_to(r, x1, y1 - r);
      p.line_to(x1, ym);
      OvalPart::Path(p.buf)
    },
    (false, true, false, true) => {
      // [br] / [rb]
      let mut p = Path::start(x1, ym);
      p.line_to(x1, y0 + r);
      p.arc_to(r, x1 - r, y0);
      p.line_to(xm, y0);
      OvalPart::Path(p.buf)
    },
    (false, true, true, false) => {
      // [bl] / [lb]
      let mut p = Path::start(xm, y0);
      p.line_to(x0 + r, y0);
      p.arc_to(r, x0, y0 + r);
      p.line_to(x0, ym);
      OvalPart::Path(p.buf)
    },
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn approx(a: f64, b: f64) -> bool { (a - b).abs() < 1e-6 }

  #[test]
  fn to_px_pt_scales_by_dpi_over_72_27() {
    // 72.27pt = 1 inch = DPI pixels.
    assert!(approx(to_px("72.27pt", DPI), DPI));
    assert!(approx(to_px("0pt", DPI), 0.0));
  }

  #[test]
  fn to_px_px_is_identity() {
    assert!(approx(to_px("42px", DPI), 42.0));
    assert!(approx(to_px("  3.5px ", DPI), 3.5));
  }

  #[test]
  fn to_px_em_rough_x10() {
    // Rough approximation per the code comment; lock it in.
    assert!(approx(to_px("2em", DPI), 20.0));
  }

  #[test]
  fn to_px_bare_number_is_f64() {
    assert!(approx(to_px("7", DPI), 7.0));
    assert!(approx(to_px("  -1.5 ", DPI), -1.5));
  }

  #[test]
  fn to_px_unknown_unit_is_zero() {
    // No known suffix and no leading number → parse fails → 0.0.
    assert!(approx(to_px("xyz", DPI), 0.0));
  }

  #[test]
  fn parse_dim_takes_leading_numeric_prefix() {
    assert!(approx(parse_dim("12.5pt"), 12.5));
    assert!(approx(parse_dim("-3.0em"), -3.0));
    assert!(approx(parse_dim("+7px"), 7.0));
  }

  #[test]
  fn parse_dim_no_leading_number_is_zero() {
    assert!(approx(parse_dim("pt"), 0.0));
    assert!(approx(parse_dim(""), 0.0));
  }

  #[test]
  fn explode_coord_splits_on_space_and_comma() {
    assert_eq!(explode_coord("1 2 3"), vec![1.0, 2.0, 3.0]);
    assert_eq!(explode_coord("1,2,3"), vec![1.0, 2.0, 3.0]);
    assert_eq!(explode_coord("1, 2 3"), vec![1.0, 2.0, 3.0]);
  }

  #[test]
  fn explode_coord_skips_empty_and_non_numeric() {
    // Empty tokens are filtered; non-numeric tokens are filtered by `parse.ok()`.
    assert_eq!(explode_coord(",, 4  5,,"), vec![4.0, 5.0]);
    assert_eq!(explode_coord("1 abc 2"), vec![1.0, 2.0]);
  }

  #[test]
  fn explode_coord_empty_input_is_empty() {
    assert!(explode_coord("").is_empty());
    assert!(explode_coord("   ").is_empty());
  }

  #[test]
  fn oval_path_all_parts_use_y_up_outward_arcs() {
    // Box x∈[10,110], y∈[20,60], midpoints (60, 20), (60, 60), (10, 40), (110, 40), r=5.
    assert_eq!(
      oval_path("t", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path(
        "M 10 40 L 10 55 A 5 5 0 0 0 15 60 L 105 60 A 5 5 0 0 0 110 55 L 110 40".into()
      )
    );
    assert_eq!(
      oval_path("b", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path(
        "M 110 40 L 110 25 A 5 5 0 0 0 105 20 L 15 20 A 5 5 0 0 0 10 25 L 10 40".into()
      )
    );
    assert_eq!(
      oval_path("l", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path("M 60 20 L 15 20 A 5 5 0 0 0 10 25 L 10 55 A 5 5 0 0 0 15 60 L 60 60".into())
    );
    assert_eq!(
      oval_path("r", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path(
        "M 60 60 L 105 60 A 5 5 0 0 0 110 55 L 110 25 A 5 5 0 0 0 105 20 L 60 20".into()
      )
    );
    assert_eq!(
      oval_path("tl", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path("M 10 40 L 10 55 A 5 5 0 0 0 15 60 L 60 60".into())
    );
    assert_eq!(
      oval_path("lt", 10.0, 20.0, 100.0, 40.0, 5.0),
      oval_path("tl", 10.0, 20.0, 100.0, 40.0, 5.0)
    );
    assert_eq!(
      oval_path("tr", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path("M 60 60 L 105 60 A 5 5 0 0 0 110 55 L 110 40".into())
    );
    assert_eq!(
      oval_path("rt", 10.0, 20.0, 100.0, 40.0, 5.0),
      oval_path("tr", 10.0, 20.0, 100.0, 40.0, 5.0)
    );
    assert_eq!(
      oval_path("br", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path("M 110 40 L 110 25 A 5 5 0 0 0 105 20 L 60 20".into())
    );
    assert_eq!(
      oval_path("rb", 10.0, 20.0, 100.0, 40.0, 5.0),
      oval_path("br", 10.0, 20.0, 100.0, 40.0, 5.0)
    );
    assert_eq!(
      oval_path("bl", 10.0, 20.0, 100.0, 40.0, 5.0),
      OvalPart::Path("M 60 20 L 15 20 A 5 5 0 0 0 10 25 L 10 40".into())
    );
    assert_eq!(
      oval_path("lb", 10.0, 20.0, 100.0, 40.0, 5.0),
      oval_path("bl", 10.0, 20.0, 100.0, 40.0, 5.0)
    );
  }

  /// A paragraph of a figure is read once for all its pictures (1211.2024: thousands in one), and each paragraph has
  /// its own answer: pictures beside words are no drawings of the figure.
  #[test]
  fn a_line_is_read_once_for_all_its_pictures() {
    let dots = r#"<picture height="4" width="4"><circle r="1" x="2" y="2"/></picture> "#.repeat(50);
    let xml = format!(
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><figure><p>{dots}</p><p>Word {dots}</p></figure></document>"#
    );
    let doc = PostDocument::new_from_string(&xml, Default::default()).unwrap();
    let mut svg = SVG::new();
    let nodes = svg.to_process(&doc);
    assert_eq!(nodes.len(), 100);
    let docs = svg.process(doc, nodes).unwrap();
    assert_eq!(svg.lines.borrow().len(), 2, "one answer a paragraph");
    let drawn = docs[0].findnodes("//*[contains(@class,'ltx_picture')]");
    assert_eq!(drawn.len(), 50, "the first paragraph's pictures alone");
  }

  #[test]
  fn oval_path_edge_cases_circle_zero_radius_full_and_empty() {
    // Pure semicircle (r == h/2 == w/2): zero-length straight segments are elided.
    assert_eq!(
      oval_path("t", -10.0, -10.0, 20.0, 20.0, 10.0),
      OvalPart::Path("M -10 0 A 10 10 0 0 0 0 10 A 10 10 0 0 0 10 0".into())
    );
    // Zero corner radius: straight segments only, no degenerate arcs.
    assert_eq!(
      oval_path("t", 0.0, 0.0, 40.0, 20.0, 0.0),
      OvalPart::Path("M 0 10 L 0 20 L 40 20 L 40 10".into())
    );
    // Unrecognized part keeps all four quadrants (latex.ltx \@oval); conflicting drops all.
    assert_eq!(oval_path("?", 0.0, 0.0, 50.0, 10.0, 2.0), OvalPart::Full);
    assert_eq!(oval_path("tb", 0.0, 0.0, 50.0, 10.0, 2.0), OvalPart::Empty);
    assert_eq!(oval_path("lr", 0.0, 0.0, 50.0, 10.0, 2.0), OvalPart::Empty);
  }
}
