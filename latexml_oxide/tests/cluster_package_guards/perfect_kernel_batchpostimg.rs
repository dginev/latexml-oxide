//! Red/green guards for batch POSTIMG: one picker of a graphic's file (`latexml_core::util::image::graphic_files`) for
//! the engine's box, the window and post, and what the page then shows. Each guard converts its repro under
//! `tools/perfect_kernel/repros/graphics-post/`, the image files beside it, to HTML.
use std::{
  path::{Path, PathBuf},
  process::Command,
};

use latexml::util::test::normalize_markup;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// A converted repro: its (errors, warnings), its log, its page's texts `H=…pt`/`W=…pt`, and its images in order.
pub(super) struct Page {
  pub(super) counts: (usize, usize),
  pub(super) log:    String,
  pub(super) sizes:  Vec<String>,
  pub(super) images: Vec<String>,
  dir:               tempfile::TempDir,
}

impl Page {
  /// The root tag of the SVG file `name` the run wrote.
  fn svg_root(&self, name: &str) -> String {
    latexml_core::util::image::read_svg_root_tag(&self.dir.path().join("out").join(name))
      .map(|tag| normalize_markup(&tag))
      .unwrap_or_default()
  }
}

/// A folder holding the repro `name` as `t.tex` and the folder's image files.
fn work(name: &str) -> tempfile::TempDir {
  let repros =
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/perfect_kernel/repros/graphics-post");
  let dir = tempfile::tempdir().expect("tempdir");
  for file in std::fs::read_dir(&repros).expect("the repro folder") {
    let file: PathBuf = file.expect("a file").path();
    let ext = file.extension().and_then(|ext| ext.to_str()).unwrap_or("");
    if ["png", "svg", "eps", "pdf", "1", "foo", "tikz", "pgf", "bb"].contains(&ext) {
      std::fs::copy(&file, dir.path().join(file.file_name().unwrap())).expect("copy");
    }
  }
  std::fs::copy(repros.join(name), dir.path().join("t.tex")).expect("copy the repro");
  dir
}

/// `t.tex` of `dir` converted into `dest`, with `args`.
fn convert(dir: tempfile::TempDir, dest: &str, args: &[&str]) -> Page {
  let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      dest,
      "--timeout=110",
      "--nodefaultresources",
    ])
    .args(args)
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&out.stderr).replace('\u{1b}', "");
  let folder = dir.path().join(dest);
  let mut pages: Vec<PathBuf> = std::fs::read_dir(folder.parent().unwrap())
    .expect("the destination")
    .map(|file| file.unwrap().path())
    .filter(|file| file.extension().is_some_and(|ext| ext == "html"))
    .collect();
  pages.sort();
  let html: String = (pages.iter())
    .map(|page| normalize_markup(&std::fs::read_to_string(page).unwrap()))
    .collect();
  let sizes = regex::Regex::new(r"[HW]=[0-9.]+pt").unwrap();
  let image = regex::Regex::new(r#"<(?:img|object) [^>]*>"#).unwrap();
  let attr = |tag: &str, names: &str| {
    let attr = regex::Regex::new(&format!(r#" (?:{names})="([^"]*)""#)).unwrap();
    (attr.captures(tag)).map_or("-".to_string(), |value| value[1].to_string())
  };
  Page {
    counts: (error_count(&log), warning_count(&log)),
    sizes: (sizes.find_iter(&html))
      .map(|m| m.as_str().to_string())
      .collect(),
    images: (image.find_iter(&html))
      .map(|m| m.as_str())
      .filter(|tag| !tag.contains("data:image"))
      .map(|tag| {
        ["src|data", "width", "height"]
          .map(|names| attr(tag, names))
          .join(" ")
      })
      .collect(),
    log,
    dir,
  }
}

pub(super) fn page_of(name: &str) -> Page { convert(work(name), "out/index.html", &[]) }

fn has_ghostscript() -> bool {
  let found = Command::new("gs").arg("--version").output().is_ok();
  if !found {
    latexml::util::test::skip_this("no Ghostscript");
  }
  found
}

/// The copy of an author's SVG that states a size and no `viewBox` gets the one its size implies, in CSS px, so a browser
/// scales the drawing instead of cutting it; its own size stays, and a root with a `viewBox` is copied as it is.
/// Witnesses 1603.04467, 1310.7729, 1009.2492, 2505.14566.
#[test]
fn a_copied_svg_gets_the_viewbox_its_size_implies() {
  let page = page_of("svg_without_viewbox.tex");
  assert_eq!(page.counts, (0, 0), "{}", page.log);
  assert_eq!(page.images, [
    "no_viewbox.svg 114 76",
    "no_viewbox_mm.svg 114 57",
    "no_size.svg 114 29"
  ]);
  assert_eq!(
    page.svg_root("no_viewbox.svg"),
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="300" height="200" viewBox="0 0 300 200""#
  );
  assert_eq!(
    page.svg_root("no_viewbox_mm.svg"),
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="254mm" height="127mm" viewBox="0 0 960 480""#
  );
  let read = |name: &str| std::fs::read(page.dir.path().join(name)).unwrap();
  assert_eq!(read("out/no_size.svg"), read("no_size.svg"));
}

/// Converted in place, the author's SVG is left as it is: the changed copy is a file of its own.
#[test]
fn an_svg_converted_in_place_is_not_written_over() {
  let dir = work("svg_without_viewbox.tex");
  let author = std::fs::read(dir.path().join("no_viewbox.svg")).unwrap();
  let page = convert(dir, "t.html", &[]);
  assert_eq!(page.counts, (0, 0), "{}", page.log);
  assert_eq!(
    std::fs::read(page.dir.path().join("no_viewbox.svg")).unwrap(),
    author
  );
  assert_eq!(page.images, [
    "x1.svg 114 76",
    "x2.svg 114 57",
    "no_size.svg 114 29"
  ]);
  // Run again, it is the same page.
  let again = convert(page.dir, "t.html", &[]);
  assert_eq!(again.images, page.images);
}

/// An SVG's root tag is read to its end, however long (draw.io writes the diagram into it). Witnesses 2506.19539,
/// 2603.08645, 2504.20545, 2512.16687.
#[test]
fn an_svg_root_tag_of_any_length_is_read() {
  let page = page_of("svg_root_tag_past_8k.tex");
  assert_eq!(page.counts, (0, 0), "{}", page.log);
  assert_eq!(page.sizes, ["H=56.9055pt"]);
  assert_eq!(page.images, ["long_root.svg 114 76"]);
}

/// Of a name's files the page shows the one TeX takes, which the box is measured from: the eps, not the svg beside it.
/// Witnesses 2212.03497, 2306.05744, 2502.09513, 2004.03371, 2410.19800.
#[test]
fn a_twin_is_not_shown_for_the_file_tex_takes() {
  if !has_ghostscript() {
    return;
  }
  let page = page_of("twins_show_the_file_tex_takes.tex");
  assert_eq!(page.counts, (0, 0), "{}", page.log);
  assert_eq!(page.sizes, ["H=42.67912pt", "H=42.67912pt"]);
  assert_eq!(page.images, ["twin_png.png 114 57", "twin_eps.png 114 57"]);
}

/// `\includesvg{x}` is `x.svg`, whatever stands beside it (svg.sty). Witnesses 1910.03644, 2607.14902.
#[test]
fn includesvg_takes_the_svg() {
  let page = page_of("includesvg_takes_the_svg.tex");
  assert_eq!(page.counts, (0, 0), "{}", page.log);
  assert_eq!(page.sizes, ["H=21.33957pt", "H=21.33957pt"]);
  assert_eq!(page.images, [
    "twin_eps.svg 114 29",
    "twin_png.svg 114 29",
    "twin_eps.svg 114 29",
    "twin_png.png 114 57"
  ]);
}

/// A file no converter reads gives way to the next of its name, with one Warning that names both; two such files of the
/// same bytes keep each its own twin.
#[test]
fn an_unreadable_file_gives_way_to_its_twin() {
  let page = page_of("unreadable_pdf_shows_its_twin.tex");
  assert_eq!(page.counts, (0, 4), "{}", page.log);
  for name in ["a", "b", "empty", "html"] {
    let (file, twin) = (
      format!("unreadable_{name}.pdf"),
      format!("unreadable_{name}.png"),
    );
    let given = (page.log.lines())
      .filter(|line| line.starts_with("Warning:"))
      .filter(|line| {
        line.contains(&file) && line.contains(&format!("{twin} is shown in its place"))
      })
      .count();
    assert_eq!(given, 1, "{file}: {}", page.log);
  }
  assert_eq!(page.images, [
    "unreadable_a.png 114 57",
    "unreadable_b.png 114 114",
    "unreadable_empty.png 114 57",
    "unreadable_html.png 114 29",
    "unreadable_html.png 76 19"
  ]);
}

/// A name with an extension of its own is that file on the page as in its box, not a twin of another type
/// (`\DeclareGraphicsRule`); one that is no graphic gives way to its twin, with a Warning.
#[test]
fn a_declared_file_is_shown_not_its_twin() {
  if !has_ghostscript() {
    return;
  }
  let page = page_of("declared_type_shows_the_file_named.tex");
  assert_eq!(page.counts, (0, 3), "{}", page.log);
  for shown in ["no_graphic.png", "comment_head.png", "only_a_bb.svg"] {
    assert!(
      page.log.contains(&format!("{shown} is shown in its place")),
      "{shown}: {}",
      page.log
    );
  }
  assert_eq!(page.sizes, ["W=120.45pt", "W=60.225pt"]);
  // Each file is twice as wide as high, its twin four times.
  assert_eq!(page.images, [
    "mp_fig.png 114 57",
    "declared.png 114 57",
    "no_graphic.png 114 57",
    "comment_head.png 114 57",
    "only_a_bb.svg 114 57"
  ]);
}

/// Converted in place again, the box is measured from the author's eps, not from the png our first run wrote.
#[test]
fn a_box_is_not_measured_from_our_own_output() {
  if !has_ghostscript() {
    return;
  }
  let first = convert(work("inplace_rerun_sizes_by_our_raster.tex"), "t.html", &[]);
  assert!(
    first.dir.path().join("epsodd.png").exists(),
    "{}",
    first.log
  );
  let sizes = |page: &Page| {
    let html = std::fs::read_to_string(page.dir.path().join("t.html")).unwrap();
    html.contains("216.81pt/108.405pt") && html.contains("35.13126pt/17.06375pt")
  };
  assert!(sizes(&first), "{}", first.log);
  let again = convert(first.dir, "t.html", &[]);
  assert!(sizes(&again), "{}", again.log);
  assert_eq!(again.images, first.images);
}

/// Every leading slash of a name goes, as `\graphicspath{{./}}` makes `.///twin_square.png` of it.
#[test]
fn leading_slashes_are_dropped() {
  let page = page_of("leading_slashes_of_a_name.tex");
  assert_eq!(
    (page.counts, page.sizes),
    ((0, 0), vec!["W=40.15pt".to_string()]),
    "{}",
    page.log
  );
}

/// A resolution below 10 dpi on both axes is a slip: 72 dpi, with a Warning; 10 dpi, and 31x3, are meant. Witnesses
/// cond-mat/0201163, 2409.11430.
#[test]
fn an_implausibly_small_resolution_is_ignored() {
  let page = page_of("low_resolutions.tex");
  assert_eq!(page.counts, (0, 2), "{}", page.log);
  assert_eq!(page.sizes, [
    "W=100.375pt",
    "W=100.375pt",
    "W=361.35pt",
    "W=596.81032pt"
  ]);
  assert_eq!(page.images, [
    "dpi_1.png 133 67",
    "dpi_8.png 133 67",
    "dpi_10.png 480 240",
    "dpi_31x3.png 793 832"
  ]);
}

/// A raster that states no resolution is shown at `\pdfimageresolution`, on the pages of a split document too. Witnesses
/// 2012.02570, 0907.3132.
#[test]
fn the_page_shows_a_raster_at_the_documents_resolution() {
  for args in [&[][..], &["--splitat=section"]] {
    let page = convert(work("default_image_resolution.tex"), "out/index.html", args);
    assert_eq!(page.counts, (0, 0), "{}", page.log);
    assert_eq!(page.sizes, ["W=9.636pt"], "{args:?}");
    assert_eq!(
      page.images,
      ["twin_square.png 13 13", "twin_square.png 26 26"],
      "{args:?}"
    );
  }
}

/// A PDF that mutool and pdftocairo refuse goes on to `convert`; Ghostscript, which may take 30 s to refuse it too, draws
/// one only where neither could be started. By the converters called: each is a stub that notes its name and fails.
#[cfg(unix)]
#[test]
fn ghostscript_draws_a_pdf_only_where_nothing_else_is_installed() {
  use std::os::unix::fs::{PermissionsExt, symlink};
  let path = std::env::var("PATH").unwrap_or_default();
  let kpsewhich = std::env::split_paths(&path)
    .map(|dir| dir.join("kpsewhich"))
    .find(|file| file.exists());
  for (installed, called) in [
    (
      &["mutool", "pdftocairo", "gs", "convert"][..],
      "mutool pdftocairo mutool pdftocairo convert",
    ),
    (&["gs", "convert"], "gs convert"),
  ] {
    let dir = work("twins_show_the_file_tex_takes.tex");
    let (bin, calls) = (dir.path().join("bin"), dir.path().join("calls"));
    std::fs::create_dir(&bin).unwrap();
    if let Some(kpsewhich) = &kpsewhich {
      symlink(kpsewhich, bin.join("kpsewhich")).unwrap();
    }
    for name in installed {
      let stub = format!("#!/bin/sh\necho {name} >> '{}'\nexit 1\n", calls.display());
      std::fs::write(bin.join(name), stub).unwrap();
      std::fs::set_permissions(bin.join(name), PermissionsExt::from_mode(0o755)).unwrap();
    }
    std::fs::write(
      dir.path().join("t.tex"),
      r"\documentclass{article}\usepackage{graphicx}\begin{document}
\includegraphics{twin_eps-eps-converted-to.pdf}\end{document}",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["t.tex", "--dest=out/index.html", "--timeout=110"])
      .env("PATH", &bin)
      .env("LATEXML_GRAPHICS_CACHE_OFF", "1")
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&out.stderr);
    let names = std::fs::read_to_string(&calls).unwrap_or_default();
    assert_eq!(
      names.split_whitespace().collect::<Vec<_>>().join(" "),
      called,
      "{log}"
    );
  }
}

/// Where an SVG stands in for a figure that no converter reads, the page shows an SVG, not pixels of it: beside an eps,
/// beside a PDF, turned, and cut.
#[test]
fn an_svg_stand_in_stays_an_svg() {
  let page = page_of("svg_stand_in_stays_an_svg.tex");
  assert_eq!(page.counts, (0, 4), "{}", page.log);
  assert_eq!(page.images, [
    "refused.svg 114 57",
    "refused_pdf.svg 114 57",
    "x1.svg 57 114",
    "x2.svg 114 114"
  ]);
  assert_eq!(
    page.svg_root("x1.svg"),
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="160" viewBox="0 0 80 160""#
  );
  assert_eq!(
    page.svg_root("x2.svg"),
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 80 80""#
  );
}

/// `\pgfimage{x}` takes the file pdfTeX's pgf driver takes (pgfsys-pdftex.def:51): the pdf, twice as wide as high, before
/// the png. (Where neither mutool nor pdftocairo is installed the pdf is drawn as pixels, with a Warning.)
#[test]
fn pgfimage_takes_pgfs_order() {
  let page = page_of("pgfimage_takes_pgfs_order.tex");
  assert_eq!(page.counts.0, 0, "{}", page.log);
  assert_eq!(page.sizes, ["W=60.225pt"]);
  let [image] = page.images.as_slice() else {
    panic!("one image: {:?}", page.images);
  };
  assert!(
    ["pgf_order.svg 114 57", "pgf_order.png 114 57"].contains(&image.as_str()),
    "{image}"
  );
}
