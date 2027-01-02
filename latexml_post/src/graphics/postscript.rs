//! A PostScript figure (EPS, PS) drawn as dvips draws it, by one Ghostscript call.

use std::{
  collections::{BTreeMap, BTreeSet},
  path::Path,
  sync::Mutex,
};

use latexml_core::util::image::{
  GraphicContent, GraphicxOp, crop_window, graphic_content, read_postscript_boxes,
};

use super::{Graphics, ext_from_path, gs_program};

/// Mixed into the cache key of a PostScript raster: changed whenever cached ones must not be served again (a figure
/// that sets its own page was cached blank; the labels of a MetaPost figure in other letters, `postscript_fonts`).
const RASTER_METHOD: &str = "dvips-prologue-metapost-fonts-2027-01-02";

/// What dvips takes from an included file before it reads it, so that the file neither resets the matrix nor clears the
/// page (special.pro `@setspecial`: the first four; `@SpecialDefaults`: the page sizes; astro-ph0503029 Fig 7,
/// 1207.6084, 1012.3355, 1303.5091). `quit` prints the page first; the `save` after it holds the corner against a lone
/// `grestoreall`. `showpage` runs once, after the file, which may have none (0803.3838, hep-lat0004021, hep-th0105012,
/// hep-th9804056) or several (1503.06368). A box off the origin: hep-ph0608319/data6.ps, `117 242 524 567`.
const PROLOGUE: &str = "/setpagedevice{pop}def /showpage{}def /erasepage{}def /copypage{}def \
                        /letter{}def /note{}def /a4{}def /legal{}def \
                        /quit{systemdict/showpage get exec systemdict/quit get exec}def";

/// The part of a PostScript file that is drawn, by its lower left and upper right corner (bp, the file's coordinates).
pub(super) type Window = [f64; 4];

impl Graphics {
  /// Whether `source` is PostScript, by its name or by its content (a `.pstex`, a `.postscript`).
  pub(super) fn is_postscript(source: &str) -> bool {
    let name = source.to_lowercase();
    [".eps", ".epsi", ".epsf", ".ps"]
      .iter()
      .any(|ext| name.ends_with(ext))
      || graphic_content(Path::new(source)) == Some(GraphicContent::PostScript)
  }

  /// The [`crate::graphics_cache::RenderKey::method`] of the raster of `source`.
  pub(super) fn raster_method(source: &str) -> &'static str {
    if Self::is_postscript(source) {
      RASTER_METHOD
    } else {
      ""
    }
  }

  /// [`Self::raster_method`] of one `window` of `source`: each window of a file is cached on its own.
  pub(super) fn window_method(source: &str, window: &Window) -> String {
    format!("{} {window:?}", Self::raster_method(source))
  }

  /// The window the crop among `ops` opens on the PostScript file `source`, in the file's coordinates. The drawing may
  /// go on past the file's box, so the window is drawn, never cut from a render of the box (1001.4155, 1207.6084).
  pub(super) fn postscript_window(source: &str, ops: &[GraphicxOp]) -> Option<Window> {
    if graphic_content(Path::new(source)) != Some(GraphicContent::PostScript) {
      return None;
    }
    let (x0, y0, w, h) = read_postscript_bounding_box_full(source).unwrap_or_default();
    let [l, b, r, t] = ops.iter().find_map(|op| crop_window(op, w, h))?;
    // TeX's largest length: a wider window is a slip, and the file's box is cropped as any image is.
    const MAX_SIDE: f64 = 16384.0;
    let window = [l + x0, b + y0, r + x0, t + y0];
    (window.iter().all(|v| v.is_finite()) && r - l <= MAX_SIDE && t - b <= MAX_SIDE)
      .then_some(window)
  }

  /// Draw the `window` of a PostScript file, or its `%%BoundingBox`, on a page of that size (OD #1561): without
  /// ImageMagick, which adds 50-200 ms a figure, and without `-dEPSCrop`, which takes the corner from a
  /// `%%HiResBoundingBox` that TeX and dvips do not read (physics0303110, blank). Only graphicx's `angle` turns it.
  pub(super) fn convert_eps_via_gs(
    source: &str,
    dest: &str,
    density: u32,
    window: Option<Window>,
  ) -> bool {
    let page = match window {
      Some([x0, y0, x1, y1]) => Some((x0, y0, x1 - x0, y1 - y0)),
      None => read_postscript_bounding_box_full(source)
        .filter(|(x0, y0, w, h)| x0.is_finite() && y0.is_finite() && *w > 0.0 && *h > 0.0)
        .map(|(x0, y0, w, h)| (x0, y0, w.max(1.0).ceil(), h.max(1.0).ceil())),
    };
    Self::draw_via_gs(dest, density, |cmd| match page {
      Some((x0, y0, w, h)) => {
        cmd
          .args(["-dNOEPS", "-dFIXEDMEDIA"])
          .arg(format!("-dDEVICEWIDTHPOINTS={w}"))
          .arg(format!("-dDEVICEHEIGHTPOINTS={h}"))
          .arg("-c")
          .arg(format!("{PROLOGUE} {} {} translate save pop", -x0, -y0))
          .arg("-f")
          .arg(source)
          .args(["-c", "systemdict /showpage get exec"]);
      },
      // No box: the page the file or Ghostscript chooses (TeX errs).
      _ => {
        cmd.arg(source);
      },
    })
  }

  /// Draw a page of a PDF, its first without `page`, by Ghostscript alone: the way left where neither mutool nor
  /// pdftocairo is installed (a Windows host), on the page's crop box as they do.
  pub(super) fn convert_pdf_via_gs(
    source: &str,
    dest: &str,
    density: u32,
    page: Option<u32>,
  ) -> bool {
    let page = page.unwrap_or(1).max(1);
    Self::draw_via_gs(dest, density, |cmd| {
      cmd
        .arg("-dUseCropBox")
        .arg(format!("-dFirstPage={page}"))
        .arg(format!("-dLastPage={page}"))
        .arg(source);
    })
  }

  /// For each of `fonts`, whether Ghostscript itself has that PostScript font (Times-Roman), or would put another in its
  /// place. It is asked once for each name in the process.
  pub(crate) fn ghostscript_has(fonts: &[&str]) -> Vec<bool> {
    static KNOWN: Mutex<BTreeMap<String, bool>> = Mutex::new(BTreeMap::new());
    Self::known_fonts(fonts, &KNOWN, Self::ask_ghostscript)
  }

  /// [`Self::ghostscript_has`], its answers kept in `known` and had from `ask`, which gets the names not in it yet, each
  /// once. Without an answer a font counts as not had, and the next figure asks again.
  fn known_fonts(
    fonts: &[&str],
    known: &Mutex<BTreeMap<String, bool>>,
    ask: impl FnOnce(&[&str]) -> Option<Vec<bool>>,
  ) -> Vec<bool> {
    // (held while Ghostscript answers: the other workers wait for the answer instead of asking too)
    let mut known = known.lock().unwrap_or_else(|e| e.into_inner());
    let new: BTreeSet<&str> = (fonts.iter().copied())
      .filter(|font| !known.contains_key(*font))
      .filter(|font| (font.chars()).all(|c| c.is_ascii_graphic() && !"(){}<>[]/%".contains(c)))
      .collect();
    let new: Vec<&str> = new.into_iter().collect();
    if !new.is_empty()
      && let Some(answers) = ask(&new)
    {
      known.extend(new.iter().map(|font| font.to_string()).zip(answers));
    }
    (fonts.iter())
      .map(|font| known.get(*font).copied().unwrap_or(false))
      .collect()
  }

  /// One run of Ghostscript, of 30 s at most like a drawing's, that says of each font whether it has it.
  fn ask_ghostscript(fonts: &[&str]) -> Option<Vec<bool>> {
    use std::{
      io::{Read, Write},
      process::{Command, Stdio},
    };
    let mut gs = Command::new(gs_program())
      .args(["-q", "-dNODISPLAY", "-dNOPAUSE", "-dBATCH", "-dSAFER", "-"])
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .spawn()
      .ok()?;
    let _on_exit = latexml_core::watchdog::kill_pid_on_exit(gs.id(), false);
    let program: String = (fonts.iter())
      .map(|font| format!("/{font} /Font resourcestatus {{pop pop (1)}} {{(0)}} ifelse print\n"))
      .collect();
    let (stdin, stdout) = (gs.stdin.take(), gs.stdout.take());
    let (send, answer) = std::sync::mpsc::channel();
    // (written and read apart: each pipe holds 64 KB)
    let started = std::thread::Builder::new().spawn(move || {
      let wrote = stdin.map(|mut pipe| pipe.write_all(program.as_bytes()));
      drop(wrote);
    });
    let reader = std::thread::Builder::new().spawn(move || {
      let mut out = Vec::new();
      let read = stdout.and_then(|mut pipe| pipe.read_to_end(&mut out).ok());
      let _ = send.send(read.map(|_| out));
    });
    let out = (started.is_ok() && reader.is_ok())
      .then(|| answer.recv_timeout(std::time::Duration::from_secs(30)))
      .and_then(|out| out.ok().flatten());
    if out.is_none() {
      let _ = gs.kill();
    }
    let _ = gs.wait();
    let out = out.filter(|out| out.len() == fonts.len())?;
    Some(out.iter().map(|b| *b == b'1').collect())
  }

  /// Run Ghostscript with the arguments `what` adds, its image installed at `dest`.
  fn draw_via_gs(dest: &str, density: u32, what: impl FnOnce(&mut std::process::Command)) -> bool {
    // `pngalpha`, as ImageMagick's delegate: the page's ground stays transparent (`png16m` would paint it white).
    let device = if ext_from_path(dest) == "jpg" {
      "jpeg"
    } else {
      "pngalpha"
    };
    Self::convert_via(dest, 30, |image| {
      let mut cmd = std::process::Command::new(gs_program());
      // The file is untrusted: `-dSAFER`. The antialiasing, bitmap and grid settings are ImageMagick's delegate.xml's.
      cmd
        .args([
          "-q",
          "-dNOPAUSE",
          "-dBATCH",
          "-dSAFER",
          "-dTextAlphaBits=4",
          "-dGraphicsAlphaBits=4",
          "-dMaxBitmap=500000000",
          "-dAlignToPixels=0",
          "-dGridFitTT=2",
        ])
        .arg(format!("-sDEVICE={device}"))
        .arg(format!("-r{density}"))
        .arg(format!("-sOutputFile={}", image.display()));
      what(&mut cmd);
      cmd
    })
    .is_ok()
  }
}

/// The box a PostScript figure is drawn in, as `(x0, y0, w, h)` in its own coordinates (bp): its `%%BoundingBox`, else,
/// where TeX finds no size, its `%%HiResBoundingBox` ([`read_postscript_boxes`]).
pub(super) fn read_postscript_bounding_box_full(source: &str) -> Option<(f64, f64, f64, f64)> {
  let boxes = read_postscript_boxes(Path::new(source))?;
  let (x0, y0, x1, y1) = boxes.bounding_box.or(boxes.hires_bounding_box)?;
  Some((x0, y0, (x1 - x0).abs(), (y1 - y0).abs()))
}

/// The width and height of [`read_postscript_bounding_box_full`].
pub(super) fn read_postscript_bounding_box(source: &str) -> Option<(f64, f64)> {
  read_postscript_bounding_box_full(source).map(|(_, _, w, h)| (w, h))
}

#[cfg(test)]
pub(super) mod tests {
  use std::{io::Read, path::PathBuf};

  use super::*;
  use crate::{
    document::{PostDocument, PostDocumentOptions},
    graphics_cache::CachePolicy,
    processor::Processor,
    test_env::TempDir,
  };

  /// Whether Ghostscript runs; else a visible `SKIP`.
  pub(in crate::graphics) fn ghostscript_or_skip() -> bool {
    let runs = std::process::Command::new(gs_program())
      .arg("--version")
      .output()
      .is_ok_and(|out| out.status.success());
    if !runs {
      latexml_core::util::test_skip::skip_this(&format!("no Ghostscript (`{}`)", gs_program()));
    }
    runs
  }

  /// The colour names of an 8-bit RGBA PNG (Ghostscript's `pngalpha`) at `points`, shares of its size from its top
  /// left corner; what is transparent is `white`.
  pub(in crate::graphics) fn colours(png: &Path, points: &[(f64, f64)]) -> Vec<&'static str> {
    let bytes = std::fs::read(png).unwrap();
    let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (width, height) = (word(16), word(20));
    assert_eq!(&bytes[24..26], &[8, 6], "8-bit RGBA");
    let (mut packed, mut at) = (Vec::new(), 8);
    while at < bytes.len() {
      if &bytes[at + 4..at + 8] == b"IDAT" {
        packed.extend_from_slice(&bytes[at + 8..at + 8 + word(at)]);
      }
      at += 12 + word(at);
    }
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(&packed[..])
      .read_to_end(&mut raw)
      .unwrap();
    let stride = 4 * width;
    let mut rows = vec![vec![0u8; stride]; height + 1];
    for y in 0..height {
      let line = &raw[y * (stride + 1)..(y + 1) * (stride + 1)];
      for x in 0..stride {
        let left = if x >= 4 { rows[y + 1][x - 4] } else { 0 };
        let (up, corner) = (rows[y][x], if x >= 4 { rows[y][x - 4] } else { 0 });
        let (a, b, c) = (i32::from(left), i32::from(up), i32::from(corner));
        let predicted = match line[0] {
          0 => 0,
          1 => left,
          2 => up,
          3 => ((a + b) / 2) as u8,
          _ => [(b - c, left), (a - c, up), (a + b - 2 * c, corner)]
            .iter()
            .min_by_key(|(d, _)| d.abs())
            .map_or(0, |(_, v)| *v),
        };
        rows[y + 1][x] = line[x + 1].wrapping_add(predicted);
      }
    }
    points
      .iter()
      .map(|(x, y)| {
        let (px, py) = ((x * width as f64) as usize, (y * height as f64) as usize);
        match &rows[py + 1][4 * px..4 * px + 4] {
          [_, _, _, 0] | [255, 255, 255, 255] => "white",
          [0, 0, 255, 255] => "blue",
          [0, 255, 0, 255] => "green",
          [255, 0, 0, 255] => "red",
          [255, 255, 0, 255] => "yellow",
          [0, 0, 0, 255] => "black",
          _ => "another",
        }
      })
      .collect()
  }

  /// `file` included with `options`, through the graphics pass: its image, and the node's XML.
  pub(in crate::graphics) fn included(dir: &Path, file: &str, options: &str) -> (PathBuf, String) {
    included_by(CachePolicy::Bypass, dir, file, options)
  }

  /// [`included`], with the graphics cache or past it.
  fn included_by(policy: CachePolicy, dir: &Path, file: &str, options: &str) -> (PathBuf, String) {
    let xml = format!(
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><graphics graphic="{file}" candidates="{}" options="{options}"/></document>"#,
      dir.join(file).display()
    );
    let doc = PostDocument::new_from_string(&xml, PostDocumentOptions {
      destination: Some(dir.join("out").join("out.html").display().to_string()),
      source_directory: Some(dir.display().to_string()),
      ..Default::default()
    })
    .expect("parse");
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(policy);
    let nodes = graphics.to_process(&doc);
    let out = graphics.process(doc, nodes).expect("graphics process")[0].to_xml_string();
    let image = out
      .split_once("imagesrc=\"")
      .and_then(|(_, rest)| rest.split_once('"'))
      .map(|(name, _)| dir.join("out").join(name))
      .unwrap_or_else(|| panic!("no image: {out}"));
    (image, out)
  }

  /// Ghostscript is asked once for all the new names of a figure, and for none a second time; where it gives no answer the
  /// next figure asks again. A name that is no plain word never reaches it.
  #[test]
  fn ghostscript_is_asked_once_for_each_font() {
    let known = Mutex::new(BTreeMap::new());
    let asked = std::cell::RefCell::new(Vec::new());
    let ask = |answers: bool| {
      let asked = &asked;
      move |fonts: &[&str]| {
        asked.borrow_mut().push(fonts.len());
        answers.then(|| fonts.iter().map(|f| f.ends_with('0')).collect())
      }
    };
    let names: Vec<String> = (0..300).map(|i| format!("Foo{i}")).collect();
    let names: Vec<&str> = names
      .iter()
      .map(String::as_str)
      .chain(["Foo0", "a(b"])
      .collect();
    assert_eq!(
      Graphics::known_fonts(&names, &known, ask(false)),
      [false; 302]
    );
    for _ in 0..200 {
      let had = Graphics::known_fonts(&names, &known, ask(true));
      assert_eq!(had.iter().filter(|had| **had).count(), 31);
      assert!(had[0] && !had[1] && had[300] && !had[301]);
    }
    Graphics::known_fonts(&["Foo1", "Bar0"], &known, ask(true));
    assert_eq!(*asked.borrow(), [300, 300, 1]);
    if ghostscript_or_skip() {
      let fonts = ["Times-Roman", "No-Such-Font", "Symbol"];
      assert_eq!(Graphics::ghostscript_has(&fonts), [true, false, true]);
    }
  }

  /// A figure drawn the old way, or another window of the file, is never served from the cache.
  #[test]
  fn the_cache_key_names_the_method_and_the_window() {
    let (left, right) = ([0.0, 0.0, 50.0, 50.0], [50.0, 0.0, 100.0, 50.0]);
    assert_ne!(Graphics::raster_method("a.eps"), "");
    assert_eq!(Graphics::raster_method("a.png"), "");
    assert_ne!(
      Graphics::window_method("a.eps", &left),
      Graphics::window_method("a.eps", &right)
    );
    assert_ne!(
      Graphics::window_method("a.eps", &left),
      Graphics::raster_method("a.eps")
    );
  }

  /// A MetaPost figure drawn without a font that cannot be had (`ptmri`, a virtual one: 0905.3137) is drawn and warned of
  /// in every conversion, through the graphics cache too; one drawn whole is kept.
  #[test]
  fn a_picture_that_lacks_a_font_is_warned_of_each_time() {
    use latexml_core::util::{pathname::kpsewhich, test_skip::skip_this};
    if !ghostscript_or_skip() {
      return;
    }
    if kpsewhich(&["pdftex.map"]).is_none() || kpsewhich(&["cmmi10.pfb"]).is_none() {
      skip_this("no pdftex.map or no cmmi10.pfb");
      return;
    }
    crate::graphics_cache::tests::shared_cache_dir();
    let tmp = TempDir::new("post_lacks_a_font");
    for (file, warnings) in [("ptmri", [1, 1]), ("cmmi10", [0, 0])] {
      // (the process's number: another run's entry is of another file)
      let figure = format!(
        "%!PS\n%%BoundingBox: 0 0 90 30\n%%Creator: MetaPost {}\n%%EndProlog\n%%Page: 1 1\n\
         9 9 moveto\n(V) {file} 20 fshow\nshowpage\n",
        std::process::id()
      );
      let name = format!("{file}.mps");
      std::fs::write(tmp.join(&name), figure).unwrap();
      let warned = [(); 2].map(|()| {
        let before = latexml_core::common::error::snapshot_report_counts().warning;
        included_by(CachePolicy::Shared, tmp.path(), &name, "");
        latexml_core::common::error::snapshot_report_counts().warning - before
      });
      assert_eq!(warned, warnings, "{file}");
      let source = tmp.join(&name).display().to_string();
      let key = crate::graphics_cache::RenderKey {
        page:    None,
        density: Graphics::raster_density_for_source(&source, None),
        ext:     "png",
        method:  Graphics::raster_method(&source),
      };
      let kept = crate::graphics_cache::cached_output(CachePolicy::Shared, &source, None, key);
      assert_eq!(kept.is_some(), file == "cmmi10", "{file}");
    }
  }

  /// The box 50 150 150 200 of each file is blue on its left and green on its right, on a red page, as latex and dvips
  /// print it: whatever the file does to the page, however it ends, and whatever box its other comments name.
  #[test]
  fn a_postscript_figure_is_drawn_as_dvips_draws_it() {
    if !ghostscript_or_skip() {
      return;
    }
    const EPSF: &str = "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 50 150 150 200\n%%EndComments\n";
    const DRAWING: &str = "1 0 0 setrgbcolor 0 0 612 792 rectfill\n\
      0 0 1 setrgbcolor 50 150 50 50 rectfill\n0 1 0 setrgbcolor 100 150 50 50 rectfill\n";
    const HIRES: &str = "%!PS-Adobe-3.0 EPSF-3.0\n%%HiResBoundingBox: 0 0 612 792\n\
      %%BoundingBox: 50 150 150 200\n%%EndComments\n";
    const BARE: &str = "%!\n%%BoundingBox: 50 150 150 200\n%%EndComments\n";
    let tmp = TempDir::new("post_dvips_prologue");
    let files = [
      // (0806.3331, 1207.6084)
      (
        "page.eps",
        format!("{EPSF}<< /PageSize [612 792] >> setpagedevice\n{DRAWING}showpage\n"),
      ),
      // (hep-ph0007234; no `showpage`: 0803.3838)
      ("a4.ps", format!("{BARE}a4\n{DRAWING}")),
      // (physics0303110)
      ("hires.eps", format!("{HIRES}{DRAWING}showpage\n")),
      ("quit.eps", format!("{EPSF}{DRAWING}quit\n")),
      (
        "own.eps",
        format!("{EPSF}20 dict begin 1 2 /showpage{{pop pop}}def\n{DRAWING}showpage\n"),
      ),
      (
        "restored.eps",
        format!("{EPSF}gsave 2 2 scale grestoreall\n{DRAWING}showpage\n"),
      ),
      ("content.pstex", format!("{EPSF}a4\n{DRAWING}showpage\n")),
    ];
    for (name, text) in &files {
      std::fs::write(tmp.join(name), text).unwrap();
      let (image, out) = included(tmp.path(), name, "");
      let seen = colours(&image, &[(0.25, 0.5), (0.75, 0.5)]);
      assert_eq!(seen, ["blue", "green"], "{name}: {out}");
      assert!(
        out.contains(r#"imageheight="66" imagewidth="134""#)
          || out.contains(r#"imagewidth="134" imageheight="66""#),
        "{name}: {out}"
      );
    }
    // dvips defines `showpage` away, so a file's pages are drawn over each other (1503.06368, astro-ph0610156).
    let pages = format!("{BARE}{DRAWING}showpage\n0 setgray 95 170 10 10 rectfill\nshowpage\n");
    std::fs::write(tmp.join("pages.ps"), pages).unwrap();
    let (image, out) = included(tmp.path(), "pages.ps", "");
    let seen = colours(&image, &[(0.25, 0.8), (0.5, 0.5), (0.75, 0.8)]);
    assert_eq!(seen, ["blue", "black", "green"], "{out}");
  }

  /// `%%Orientation: Landscape` turns nothing: the drawing (blue below, green above) lies as the file draws it, on the
  /// page of its box, until the document turns it (cond-mat0411138, 1001.1015: the whole page turned, the plot in a
  /// corner of it).
  #[test]
  fn an_orientation_comment_turns_nothing() {
    if !ghostscript_or_skip() {
      return;
    }
    let tmp = TempDir::new("post_landscape");
    std::fs::write(
      tmp.join("plot.ps"),
      "%!PS-Adobe-3.0\n%%BoundingBox: 50 50 150 250\n%%Orientation: Landscape\n%%EndComments\n\
       0 0 1 setrgbcolor 50 50 100 100 rectfill\n0 1 0 setrgbcolor 50 150 100 100 rectfill\nshowpage\n",
    )
    .unwrap();
    let (image, out) = included(tmp.path(), "plot.ps", "");
    assert_eq!(
      colours(&image, &[(0.5, 0.25), (0.5, 0.75)]),
      ["green", "blue"],
      "{out}"
    );
    assert_eq!(
      imagesize::size(&image).map(|s| (s.width, s.height)).ok(),
      Some((167, 333))
    );
  }

  /// A PostScript file with the box 50 150 250 250, its quarters red, green (above), blue and black (below), on a yellow
  /// page: a window shows what the file draws there, also past its box, as latex and dvips print it.
  #[test]
  fn a_window_of_a_postscript_figure_shows_what_lies_in_it() {
    if !ghostscript_or_skip() {
      return;
    }
    let tmp = TempDir::new("post_window");
    let quarters = "1 1 0 setrgbcolor 0 0 612 792 rectfill\n1 0 0 setrgbcolor 50 200 100 50 rectfill\n\
      0 1 0 setrgbcolor 150 200 100 50 rectfill\n0 0 1 setrgbcolor 50 150 100 50 rectfill\n\
      0 setgray 150 150 100 50 rectfill\nshowpage\n";
    let boxed =
      format!("%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 50 150 250 250\n%%EndComments\n{quarters}");
    std::fs::write(tmp.join("four.eps"), boxed).unwrap();
    std::fs::write(tmp.join("nobox.ps"), format!("%!\n{quarters}")).unwrap();
    let corners = [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)];
    for (file, options, seen, (width, height)) in [
      // `bb` with `clip` (1207.6084, hep-th0310124), in the file's coordinates.
      (
        "four.eps",
        "bb=150 200 250 250,clip",
        ["green"; 4],
        (167, 83),
      ),
      (
        "four.eps",
        "bbllx=50,bblly=150,bburx=150,bbury=200,clip=",
        ["blue"; 4],
        (167, 83),
      ),
      ("nobox.ps", "bb=50 200 150 250,clip", ["red"; 4], (167, 83)),
      // Past the box: what the file draws there, and the size TeX gives it.
      (
        "four.eps",
        "bb=0 150 100 200,clip",
        ["yellow", "blue", "yellow", "blue"],
        (167, 83),
      ),
      (
        "four.eps",
        "trim=-50 0 100 0,clip",
        ["yellow", "red", "yellow", "blue"],
        (250, 167),
      ),
      (
        "four.eps",
        "viewport=100 0 300 100,clip",
        ["green", "yellow", "black", "yellow"],
        (333, 167),
      ),
      // Without `clip` the whole drawing stays (1504.01234, hep-th0611027).
      (
        "four.eps",
        "bb=150 200 250 250",
        ["red", "green", "blue", "black"],
        (333, 167),
      ),
    ] {
      let (image, out) = included(tmp.path(), file, options);
      assert_eq!(colours(&image, &corners), seen, "{file} {options}: {out}");
      let size = imagesize::size(&image).unwrap();
      assert!(
        size.width.abs_diff(width) <= 1 && size.height.abs_diff(height) <= 1,
        "{file} {options}: {size:?}"
      );
    }
    // Cut once, by Ghostscript, then turned.
    let (image, out) = included(tmp.path(), "four.eps", "bb=50 150 150 200,clip,angle=90");
    let size = imagesize::size(&image).unwrap();
    assert_eq!((size.width, size.height), (83, 167), "{out}");
  }

  /// A page of a PDF drawn by Ghostscript alone is the page that mutool or pdftocairo draws: its number, its size at the
  /// density, its picture. (`red_tests/PLATFORM`: a host with neither showed no PDF figure.)
  #[test]
  fn a_pdf_page_is_drawn_by_ghostscript_alone() {
    if !ghostscript_or_skip() {
      return;
    }
    let tmp = TempDir::new("pdf_by_gs");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let corners = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
    for (page, size, seen) in [
      (None, (360, 180), ["red", "green", "blue", "yellow"]),
      (Some(2), (180, 360), [
        "another", "another", "black", "white",
      ]),
    ] {
      let image = tmp.join("page.png");
      let source = fixtures.join("trim_quadrants.pdf");
      let (source, dest) = (source.to_string_lossy(), image.to_string_lossy());
      assert!(Graphics::convert_pdf_via_gs(&source, &dest, 120, page));
      let drawn = imagesize::size(&image).unwrap();
      assert_eq!((drawn.width, drawn.height), size, "page {page:?}");
      assert_eq!(colours(&image, &corners), seen, "page {page:?}");
    }
  }
}
