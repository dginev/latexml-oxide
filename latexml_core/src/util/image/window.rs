//! The window a graphic's options cut out of its file, by the rule of the driver that reads the file: graphicx's
//! `bb`, `bbllx`…, `viewport`, `trim` and `clip`.

use std::path::{Path, PathBuf};

use super::{
  GraphicContent, GraphicxOp, graphic_content, parse_graphicx_options, read_postscript_boxes,
  resolve_candidate, to_bp,
};

/// [`parse_graphicx_options`] for the file at `path`; with `clip`, a `bb` is the window, by the rule of the driver that
/// reads the file (OD #1561), given back as a [`GraphicxOp::Clip`] from the lower left corner of the file's own box.
/// Left out without `clip` (1504.01234, hep-th0611027) and on a PNG or JPEG (row BBONRASTER; cond-mat0607230).
pub fn graphicx_ops_for(options: &str, path: &Path) -> Vec<GraphicxOp> {
  let mut ops = parse_graphicx_options(options);
  let Some(given) = ClippedBox::read(options) else {
    return ops;
  };
  let crop = ops.iter().position(is_crop);
  let window = match graphic_content(path) {
    // dvips.def: it stands for the file's box, and `viewport` and `trim` count from it (graphics.sty `\Gin@setfile`).
    Some(GraphicContent::PostScript) => {
      let own = read_postscript_boxes(path)
        .and_then(|boxes| boxes.bounding_box.or(boxes.hires_bounding_box))
        .unwrap_or_default();
      let [llx, lly, urx, ury] = given.corners;
      let [l, b, r, t] = match crop.map(|at| &ops[at]) {
        Some(&GraphicxOp::Trim { l, b, r, t }) => [llx + l, lly + b, urx - r, ury - t],
        Some(&GraphicxOp::Clip { l, b, r, t }) => [llx + l, lly + b, llx + r, lly + t],
        _ => given.corners,
      };
      Some([l - own.0, b - own.1, r - own.0, t - own.1])
    },
    // pdftex.def:186-198: `bb` is `viewport`, and the last of `bb`, `viewport` and `trim` wins.
    Some(GraphicContent::Pdf) => given.last.then_some(given.corners),
    _ => None,
  };
  if let Some([l, b, r, t]) = window
    && l < r
    && b < t
  {
    let window = GraphicxOp::Clip { l, b, r, t };
    match crop {
      Some(at) => ops[at] = window,
      None => ops.insert(
        usize::from(matches!(ops.first(), Some(GraphicxOp::Page(_)))),
        window,
      ),
    }
  }
  ops
}

/// [`graphicx_ops_for`] the file that `candidates` (comma-joined, resolved against `source_dir`) show.
pub fn graphicx_ops_of_candidates(
  options: &str,
  candidates: &str,
  source_dir: &str,
) -> Vec<GraphicxOp> {
  shown_graphic(candidates, source_dir).map_or_else(
    || parse_graphicx_options(options),
    |path| graphicx_ops_for(options, &path),
  )
}

/// The file among `candidates` (comma-joined, resolved against `source_dir`) that is shown, when its options depend on
/// what it is: the first, in TeX's order. `None` with a web image among them, which the page shows in its place.
fn shown_graphic(candidates: &str, source_dir: &str) -> Option<PathBuf> {
  let paths: Vec<PathBuf> = candidates
    .split(',')
    .map(str::trim)
    .filter(|candidate| !candidate.is_empty())
    .map(|candidate| resolve_candidate(candidate, source_dir))
    .collect();
  let web = |path: &PathBuf| {
    path
      .extension()
      .and_then(|ext| ext.to_str())
      .is_some_and(|ext| {
        ["svg", "png", "gif", "jpg", "jpeg"]
          .iter()
          .any(|web| ext.eq_ignore_ascii_case(web))
      })
  };
  if paths.iter().any(web) {
    return None;
  }
  paths.into_iter().find(|path| {
    crate::util::pathname::read_allowed(&path.to_string_lossy()) && graphic_content(path).is_some()
  })
}

/// The window a `trim` or `viewport` op opens on a page `width` × `height` (bp), as its lower left and upper right
/// corner. It may reach past the page, or miss it, as in TeX; `None` for another op, or an empty window.
pub fn crop_window(op: &GraphicxOp, width: f64, height: f64) -> Option<[f64; 4]> {
  let window @ [l, b, r, t] = match *op {
    GraphicxOp::Trim { l, b, r, t } => [l, b, width - r, height - t],
    GraphicxOp::Clip { l, b, r, t } => [l, b, r, t],
    _ => return None,
  };
  (l < r && b < t).then_some(window)
}

/// Whether `op` cuts a window (`trim`, `viewport`).
pub fn is_crop(op: &GraphicxOp) -> bool {
  matches!(op, GraphicxOp::Trim { .. } | GraphicxOp::Clip { .. })
}

/// The bounding box a graphic's options give together with `clip`.
struct ClippedBox {
  /// llx, lly, urx, ury, in bp; one not given is 0 (graphics.sty `\def\Gin@llx{0}`).
  corners: [f64; 4],
  /// Whether `bb` itself is given, and is the last of `bb`, `viewport` and `trim`.
  last:    bool,
}

impl ClippedBox {
  fn read(options: &str) -> Option<Self> {
    if !options.contains("bb") && !options.contains("nat") {
      return None;
    }
    let mut corners = [0.0; 4];
    let (mut given, mut last, mut clip) = (false, false, false);
    for option in options.split(',') {
      let (key, value) = option.split_once('=').unwrap_or((option, ""));
      let value = value.trim().trim_matches(['{', '}']);
      // graphicx.sty: `natwidth` and `natheight` are `bburx` and `bbury`.
      let one = match key.trim() {
        "bbllx" => 0,
        "bblly" => 1,
        "bburx" | "natwidth" => 2,
        "bbury" | "natheight" => 3,
        "bb" => {
          let all: Vec<f64> = value.split_whitespace().take(4).map(to_bp).collect();
          if let Ok(all) = all.try_into() {
            (corners, given, last) = (all, true, true);
          }
          continue;
        },
        "viewport" | "trim" => {
          last = false;
          continue;
        },
        // graphicx.sty `\Gin@boolkey`: a value but `true`, `false` and none changes nothing.
        "clip" => {
          match value.to_lowercase().as_str() {
            "" | "true" => clip = true,
            "false" => clip = false,
            _ => {},
          }
          continue;
        },
        _ => continue,
      };
      corners[one] = to_bp(value);
      given = true;
    }
    (given && clip).then_some(ClippedBox { corners, last })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The window as latex + dvips and pdflatex print it, by the kind of the file: the box of the PostScript file is
  /// 50 150 250 250, and what is counted from its corner is a `Clip` of the op list.
  #[test]
  fn a_clipped_box_is_the_window_by_the_rule_of_the_files_driver() {
    let dir = std::env::temp_dir().join(format!("latexml_core_window_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, bytes: &[u8]| {
      let path = dir.join(name);
      std::fs::write(&path, bytes).unwrap();
      path
    };
    let ps = write(
      "a.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 50 150 250 250\n%%EndComments\nshowpage\n",
    );
    let pdf = write("a.pdf", b"%PDF-1.5\n");
    let png = write("a.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
    let clip = |l: f64, b: f64, r: f64, t: f64| Some(GraphicxOp::Clip { l, b, r, t });
    let trim = |l: f64, b: f64, r: f64, t: f64| Some(GraphicxOp::Trim { l, b, r, t });
    for (options, on_ps, on_pdf) in [
      (
        "bb=50 150 150 200,clip",
        clip(0.0, 0.0, 100.0, 50.0),
        clip(50.0, 150.0, 150.0, 200.0),
      ),
      (
        "clip=true,bb=150 150 250 200",
        clip(100.0, 0.0, 200.0, 50.0),
        clip(150.0, 150.0, 250.0, 200.0),
      ),
      // Corners one by one: errors in pdftex.def.
      (
        "bbllx=50,bblly=150,bburx=150,bbury=200,clip=",
        clip(0.0, 0.0, 100.0, 50.0),
        None,
      ),
      (
        "natwidth=150,natheight=200,clip",
        clip(-50.0, -150.0, 100.0, 50.0),
        None,
      ),
      // `trim` and `viewport` count from the box, whatever the order; pdftex.def's last wins.
      (
        "bb=50 150 250 250,trim=100 0 0 50,clip",
        clip(100.0, 0.0, 200.0, 50.0),
        trim(100.0, 0.0, 0.0, 50.0),
      ),
      (
        "viewport=0 0 100 50,bb=150 150 250 250,clip",
        clip(100.0, 0.0, 200.0, 50.0),
        clip(150.0, 150.0, 250.0, 250.0),
      ),
      // Without `clip` the box does not cut.
      ("bb=50 150 150 200", None, None),
      ("bb=50 150 150 200,clip=false", None, None),
      ("bb=50 150 150 200,clip,clip=false", None, None),
      (
        "bb=50 150 150 200,clip,clip=no",
        clip(0.0, 0.0, 100.0, 50.0),
        clip(50.0, 150.0, 150.0, 200.0),
      ),
      // Not four corners, or an empty box.
      ("bb=50 150 150,clip", None, None),
      ("bb=50 150 50 200,clip", None, None),
      (
        "trim=100 0 0 50",
        trim(100.0, 0.0, 0.0, 50.0),
        trim(100.0, 0.0, 0.0, 50.0),
      ),
    ] {
      for (path, window) in [(&ps, &on_ps), (&pdf, &on_pdf)] {
        let ops = graphicx_ops_for(options, path);
        assert_eq!(
          ops.iter().find(|op| is_crop(op)),
          window.as_ref(),
          "{options} {path:?}"
        );
      }
      // On a raster `bb` is left out (row BBONRASTER).
      assert_eq!(
        graphicx_ops_for(options, &png),
        parse_graphicx_options(options),
        "{options}"
      );
    }
    // Before the size it is scaled to, after the page it is cut from.
    assert_eq!(
      graphicx_ops_for("page=2,width=100bp,bb=0 0 10 10,clip", &pdf),
      [
        &parse_graphicx_options("page=2")[..],
        &[GraphicxOp::Clip {
          l: 0.0,
          b: 0.0,
          r: 10.0,
          t: 10.0,
        }],
        &parse_graphicx_options("width=100bp")[..]
      ]
      .concat()
    );
    for path in [ps, pdf, png] {
      std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
  }
}
