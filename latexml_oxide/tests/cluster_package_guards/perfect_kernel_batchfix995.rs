//! Red/green guards for issue 995: an image reached outside the source directory (`\subimport*{../children/…}`).
//! `--sitedirectory` keeps its source-relative path when that stays in the site directory and a destination outside it
//! is Fatal (Perl `Post/Graphics.pm` L292-300, `Post.pm` L698-706); a generated `xN` name and a converted image's
//! stem are handed out once per destination directory from Perl's resource cache (`Post.pm` L192-200, L1517-1548:
//! `LaTeXML-oxide.cache`), named for every page before any is rendered, so the serial and the parallel render agree, a
//! rerun keeps the names and a second document continues them. A copy is written at its lexical path, never through a
//! link out of the site directory; a converted image is reused by every page.
//! `graphics.rs` `Graphics::plan_names`, `resource_cache.rs`; OXIDIZED_DESIGN_DIVERGENCES #1081, #1157.
use std::{path::Path, process::Command};

use super::perfect_kernel_batch46::{error_count, warning_count};

const SITE: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/image_subimport_sitedirectory.tex");
const SPLIT: &str = include_str!(
  "../../../tools/perfect_kernel/repros/split-navigation/image_names_shared_across_split_pages.tex"
);
const REUSE: &str = include_str!(
  "../../../tools/perfect_kernel/repros/split-navigation/converted_image_reused_across_split_pages.tex"
);
const NAV: &str = include_str!(
  "../../../tools/perfect_kernel/repros/split-navigation/image_names_title_images_in_navigation.tex"
);
const TWO_DOCS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/loader/image_names_two_documents_one_folder.tex"
);
const EDITED: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/image_edited_keeps_its_name.tex");
const CORRUPT: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/image_names_corrupt_cache_entry.tex");
const SAME_BYTES: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/image_same_bytes_two_documents.tex");
const KEPT_UNUSABLE: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/image_kept_path_cache_unusable.tex");
const DELETED: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/image_names_cache_deleted.tex");
#[cfg(unix)]
const LINKED: &str = include_str!(
  "../../../tools/perfect_kernel/repros/loader/image_copy_through_linked_destination.tex"
);

/// The issue's layout: `parent/index.tex` (`main`) and `children/child_{1,2}` with their `images/{A,B}.svg`, each
/// SVG holding its own path as its text.
fn layout(root: &Path, main: &str) {
  std::fs::create_dir_all(root.join("parent")).unwrap();
  std::fs::write(root.join("parent/index.tex"), main).unwrap();
  let children = [
    ("child_1", "\\includegraphics{images/A}\n", &["A"][..]),
    (
      "child_2",
      "\\includegraphics{images/A}\n\n\\includegraphics{images/B}\n",
      &["A", "B"][..],
    ),
  ];
  for (child, body, images) in children {
    let dir = root.join("children").join(child);
    std::fs::create_dir_all(dir.join("images")).unwrap();
    std::fs::write(dir.join("index.tex"), body).unwrap();
    for image in images {
      std::fs::write(
        dir.join(format!("images/{image}.svg")),
        svg(&format!("{child}/images/{image}")),
      )
      .unwrap();
    }
  }
}

fn svg(text: &str) -> String {
  format!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\" viewBox=\"0 0 100 50\"><text x=\"5\" y=\"30\">{text}</text></svg>\n"
  )
}

/// Convert `parent/index.tex` with `parent/` as the working directory; the ANSI-stripped stderr.
fn convert(root: &Path, args: &[&str], jobs: Option<&str>) -> String {
  let mut command = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
  command
    .args(args)
    .args(["--nocomments", "--timeout=110", "index.tex"])
    .current_dir(root.join("parent"));
  if let Some(jobs) = jobs {
    command.env("LATEXML_RENDER_JOBS", jobs);
  }
  let output = command.output().expect("spawn latexml_oxide");
  String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
}

/// Each image a page shows, in order: (its URL, the text of the SVG it reaches, or the PNG's byte length).
fn images_of(page: &Path) -> Vec<(String, String)> {
  let html = std::fs::read_to_string(page).unwrap();
  let url = regex::Regex::new(r#"(?:data|src)="([^"]+\.(?:svg|png))""#).unwrap();
  let text = regex::Regex::new(r">([^<]+)</text>").unwrap();
  url
    .captures_iter(&html)
    .map(|cap| {
      let url = cap[1].to_string();
      let bytes = std::fs::read(page.parent().unwrap().join(&url)).unwrap_or_default();
      let content = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|s| text.captures(s).map(|c| c[1].to_string()))
        .unwrap_or_else(|| format!("png {} bytes", bytes.len()));
      (url, content)
    })
    .collect()
}

/// The image files a run wrote into `dir` (not below it), sorted.
fn images_in(dir: &Path) -> Vec<String> {
  let mut out: Vec<String> = std::fs::read_dir(dir)
    .unwrap()
    .flatten()
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .filter(|name| name.ends_with(".svg") || name.ends_with(".png"))
    .collect();
  out.sort();
  out
}

fn ghostscript_present() -> bool {
  Command::new(if cfg!(windows) { "gswin64c" } else { "gs" })
    .arg("--version")
    .output()
    .is_ok_and(|o| o.status.success())
}

/// `a/plot.eps` and `b/plot.eps` below `parent`: one stem, two drawings.
fn plots(parent: &Path) {
  for (dir, drawing) in [
    ("a", "0 0 moveto 20 20 lineto stroke"),
    ("b", "10 10 8 0 360 arc fill"),
  ] {
    std::fs::create_dir_all(parent.join(dir)).unwrap();
    std::fs::write(
      parent.join(dir).join("plot.eps"),
      format!("%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 20 20\n{drawing}\n%%EOF\n"),
    )
    .unwrap();
  }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
  list
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect()
}

/// `--sitedirectory=..` from `parent/` keeps `../children/child_N/images/*.svg` and copies nothing (base: `x1..x3.svg`,
/// the option ignored); without it the images are copied to `x1..x3.svg` inside `--dest`, as Perl does. With one SVG
/// in all three files each kept path stays its own, as Perl's (KEPTDEDUP; base: `child_1/images/A.svg` thrice), while
/// the generated copies share `x1.svg` (OD #24). Repros loader/image_subimport_sitedirectory,
/// loader/image_kept_path_same_bytes.
#[test]
fn batchfix995_sitedirectory_keeps_the_relative_image_path() {
  for same in [false, true] {
    let root = tempfile::tempdir().unwrap();
    layout(root.path(), SITE);
    let text = |image: &'static str| if same { "one" } else { image };
    if same {
      for image in ["child_1/images/A", "child_2/images/A", "child_2/images/B"] {
        std::fs::write(
          root.path().join(format!("children/{image}.svg")),
          svg(text(image)),
        )
        .unwrap();
      }
    }
    let parent = root.path().join("parent");
    let log = convert(
      root.path(),
      &["--sitedirectory=..", "--dest=index.html"],
      None,
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(
      images_of(&parent.join("index.html")),
      pairs(&[
        ("../children/child_1/images/A.svg", text("child_1/images/A")),
        ("../children/child_2/images/A.svg", text("child_2/images/A")),
        ("../children/child_2/images/B.svg", text("child_2/images/B")),
      ])
    );
    assert_eq!(images_in(&parent), Vec::<String>::new(), "{log}");

    let log = convert(root.path(), &["--dest=index.html"], None);
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    let (x2, x3) = if same {
      ("x1.svg", "x1.svg")
    } else {
      ("x2.svg", "x3.svg")
    };
    assert_eq!(
      images_of(&parent.join("index.html")),
      pairs(&[
        ("x1.svg", text("child_1/images/A")),
        (x2, text("child_2/images/A")),
        (x3, text("child_2/images/B")),
      ])
    );
    let written: &[&str] = if same {
      &["x1.svg"]
    } else {
      &["x1.svg", "x2.svg", "x3.svg"]
    };
    assert_eq!(images_in(&parent), written);
  }
}

/// A destination outside `--sitedirectory` is Perl's Fatal, and nothing is written (base: converted, the option
/// ignored). Repro loader/image_subimport_sitedirectory.
#[test]
fn batchfix995_destination_outside_the_site_directory_is_fatal() {
  let root = tempfile::tempdir().unwrap();
  layout(root.path(), SITE);
  let log = convert(
    root.path(),
    &["--sitedirectory=../children", "--dest=index.html"],
    None,
  );
  let fatal: Vec<&str> = log.lines().filter(|l| l.starts_with("Fatal:")).collect();
  assert_eq!(
    fatal,
    [
      "Fatal:unexpected:. The destination directory (.) must be within the siteDirectory (../children)"
    ],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  let parent = root.path().join("parent");
  assert!(!parent.join("index.html").exists(), "{log}");
  assert_eq!(images_in(&parent), Vec::<String>::new(), "{log}");
}

/// Split pages draw generated names from one sequence: Chapter One shows child_1's `A` as `x1.svg`, Chapter Two
/// child_2's as `x2.svg` (base: both `x1.svg`, which held child_2's — Chapter One showed the wrong image). Repro
/// split-navigation/image_names_shared_across_split_pages, its EPS lines dropped (the next guard has them).
#[test]
fn batchfix995_split_pages_share_the_generated_names() {
  let root = tempfile::tempdir().unwrap();
  layout(
    root.path(),
    &SPLIT
      .lines()
      .filter(|line| !line.contains("plot"))
      .collect::<Vec<_>>()
      .join("\n"),
  );
  let parent = root.path().join("parent");
  let log = convert(
    root.path(),
    &["--split", "--splitat=chapter", "--dest=index.html"],
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    images_of(&parent.join("Ch1.html")),
    pairs(&[("x1.svg", "child_1/images/A")])
  );
  assert_eq!(
    images_of(&parent.join("Ch2.html")),
    pairs(&[
      ("x2.svg", "child_2/images/A"),
      ("x3.svg", "child_2/images/B")
    ])
  );
  assert_eq!(images_in(&parent), ["x1.svg", "x2.svg", "x3.svg"]);
}

/// Converted images sharing a stem on different split pages: `a/plot.eps` (Chapter One) keeps `plot.png`, `b/plot.eps`
/// (Chapter Two) takes the next generated name (base: both `plot.png`, Chapter One showing `b`'s drawing). Skips
/// visibly without Ghostscript. Repro split-navigation/image_names_shared_across_split_pages.
#[test]
fn batchfix995_split_pages_keep_converted_stems_apart() {
  if !ghostscript_present() {
    eprintln!("SKIP batchfix995_split_pages_keep_converted_stems_apart: no Ghostscript");
    return;
  }
  let root = tempfile::tempdir().unwrap();
  layout(root.path(), SPLIT);
  let parent = root.path().join("parent");
  plots(&parent);
  let log = convert(
    root.path(),
    &["--split", "--splitat=chapter", "--dest=index.html"],
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let one = images_of(&parent.join("Ch1.html"));
  let two = images_of(&parent.join("Ch2.html"));
  let urls =
    |page: &[(String, String)]| page.iter().map(|(url, _)| url.clone()).collect::<Vec<_>>();
  assert_eq!(urls(&one), ["x1.svg", "plot.png"], "{log}");
  // Each page allocates its conversions before its copies (`Graphics::process` phase 1).
  assert_eq!(urls(&two), ["x3.svg", "x4.svg", "x2.png"], "{log}");
  assert_eq!(one[0].1, "child_1/images/A");
  assert_eq!(
    (two[0].1.as_str(), two[1].1.as_str()),
    ("child_2/images/A", "child_2/images/B")
  );
  let png = |name: &str| std::fs::read(parent.join(name)).unwrap();
  assert_ne!(
    png("plot.png"),
    png("x2.png"),
    "a/plot and b/plot are distinct drawings"
  );
}

/// The tree a run wrote below `dir`: each file's path and bytes.
fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
  fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
      let path = entry.path();
      if path.is_dir() {
        walk(root, &path, out);
      } else {
        let name = path
          .strip_prefix(root)
          .unwrap()
          .to_string_lossy()
          .into_owned();
        out.push((name, std::fs::read(&path).unwrap()));
      }
    }
  }
  let mut out = Vec::new();
  walk(dir, dir, &mut out);
  out.sort();
  out
}

/// The sources a page's images show (each `img` file matched by its bytes; `?url` when none matches).
fn shown(page: &Path, sources: &[(String, Vec<u8>)]) -> Vec<String> {
  let html = std::fs::read_to_string(page).unwrap();
  regex::Regex::new(r#"<img src="([^"]+)""#)
    .unwrap()
    .captures_iter(&html)
    .map(|cap| cap[1].to_string())
    .filter(|url| !url.starts_with("data:"))
    .map(|url| {
      let bytes = std::fs::read(page.parent().unwrap().join(&url)).unwrap_or_default();
      sources
        .iter()
        .find(|(_, source)| *source == bytes)
        .map_or(format!("?{url}"), |(name, _)| name.clone())
    })
    .collect()
}

/// 72 sections, an image in each title (which CrossRef copies into the neighbours' navigation) and one in each body:
/// at `LATEXML_RENDER_JOBS` 1, 2 and 4 the trees are byte-identical, `LaTeXML-oxide.cache` included, and every page shows
/// its own two images; a rerun into the same destination at another job count changes nothing (round 2, which had
/// each worker replay the pages before its range, missed the navigation copies: 13 pages showed another section's
/// image). The names are the page order's: S<k> shows `x(2k-1).png` and `x(2k).png`. Repro
/// split-navigation/image_names_title_images_in_navigation.
#[test]
fn batchfix995_every_job_count_names_images_alike() {
  let root = tempfile::tempdir().unwrap();
  let (src, img) = (root.path().join("src"), root.path().join("img"));
  std::fs::create_dir_all(&src).unwrap();
  std::fs::create_dir_all(&img).unwrap();
  std::fs::write(src.join("index.tex"), NAV).unwrap();
  let mut sources = Vec::new();
  for k in 1..=72u32 {
    for (kind, h) in [("t", 1), ("b", 2)] {
      let name = format!("{kind}{k}.png");
      std::fs::write(img.join(&name), png(k, h)).unwrap();
      sources.push((name, png(k, h)));
    }
  }
  let run = |out: &str, jobs: &str| {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=110",
        "--splitat=section",
        &format!("--dest={out}/index.html"),
        "index.tex",
      ])
      .env("LATEXML_RENDER_JOBS", jobs)
      .current_dir(&src)
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    if jobs != "1" {
      assert!(
        log.contains(&format!("parallel page render engaged: {jobs} worker(s)")),
        "{log}"
      );
    }
    src.join(out)
  };
  let serial = run("o1", "1");
  for k in 1..=72u32 {
    let shown = shown(&serial.join(format!("S{k}.html")), &sources);
    for own in [format!("t{k}.png"), format!("b{k}.png")] {
      assert!(shown.contains(&own), "S{k} shows {shown:?}");
    }
    assert!(
      !shown.iter().any(|s| s.starts_with('?')),
      "S{k} shows {shown:?}"
    );
  }
  let html = std::fs::read_to_string(serial.join("S40.html")).unwrap();
  assert!(html.contains("src=\"x79.png\"") && html.contains("src=\"x80.png\""));
  let reference = tree(&serial);
  assert!(
    reference
      .iter()
      .any(|(name, _)| name == "LaTeXML-oxide.cache")
  );
  assert!(
    !reference
      .iter()
      .any(|(name, _)| name.starts_with("LaTeXML-oxide.cache-"))
  );
  for jobs in ["2", "4"] {
    assert!(
      tree(&run(&format!("o{jobs}"), jobs)) == reference,
      "jobs {jobs}"
    );
  }
  // A rerun into the serial run's destination, on four workers.
  assert!(tree(&run("o1", "4")) == reference, "the rerun");
}

/// Documents converted into one folder: `a.tex` (child_1) names its image `x1.svg`, then `b.tex` (child_2) continues
/// with `x2.svg` and `x3.svg` (base: both `x1.svg`, `a.html` showing child_2's image). child_1's image changed, `a.tex`
/// again writes it into `x1.svg`, the name its source has (round 3: `x4.svg`), leaving `b.html` right. Perl's
/// `LaTeXML-oxide.cache` counter (`Post.pm` L192-200), the key carrying the content digest in place of Perl's
/// timestamp check. Repro loader/image_names_two_documents_one_folder.
#[test]
fn batchfix995_documents_in_one_folder_keep_their_own_images() {
  let root = tempfile::tempdir().unwrap();
  layout(root.path(), "");
  let parent = root.path().join("parent");
  std::fs::write(parent.join("a.tex"), TWO_DOCS).unwrap();
  std::fs::write(parent.join("b.tex"), TWO_DOCS.replace("child_1", "child_2")).unwrap();
  let run = |doc: &str| {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=110",
        &format!("--dest={doc}.html"),
        &format!("{doc}.tex"),
      ])
      .current_dir(&parent)
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  };
  run("a");
  run("b");
  assert_eq!(
    images_of(&parent.join("a.html")),
    pairs(&[("x1.svg", "child_1/images/A")])
  );
  let b = pairs(&[
    ("x2.svg", "child_2/images/A"),
    ("x3.svg", "child_2/images/B"),
  ]);
  assert_eq!(images_of(&parent.join("b.html")), b);
  std::fs::write(
    root.path().join("children/child_1/images/A.svg"),
    svg("child_1/images/A changed"),
  )
  .unwrap();
  run("a");
  assert_eq!(
    images_of(&parent.join("a.html")),
    pairs(&[("x1.svg", "child_1/images/A changed")])
  );
  assert_eq!(images_of(&parent.join("b.html")), b);
}

/// Eight documents converted at one moment into a new folder, each with two images of its own, three times: every
/// process ends on `LaTeXML-oxide.cache` (creating it is retried while another holds it: the first round fell back to
/// memory in 3 of 5 trials, `database is locked`, and two pages showed one `x1.png`), every name is handed out once
/// (one `IMMEDIATE` transaction per plan), every page shows its own images, and no SQLite side file is left. The
/// processes wait on one start signal (a FIFO, on Unix). `sqlite_store.rs`, `resource_cache.rs`.
#[test]
fn batchfix995_concurrent_documents_in_one_folder_never_share_a_name() {
  for trial in 0..3 {
    concurrent_documents(&tempfile::tempdir().unwrap(), trial);
  }
}

fn concurrent_documents(root: &tempfile::TempDir, trial: usize) {
  let parent = root.path().join("parent");
  std::fs::create_dir_all(&parent).unwrap();
  for doc in 0..8 {
    let dir = root.path().join(format!("children/c{doc}"));
    std::fs::create_dir_all(&dir).unwrap();
    for image in ["A", "B"] {
      std::fs::write(
        dir.join(format!("{image}.svg")),
        svg(&format!("c{doc}/{image}")),
      )
      .unwrap();
    }
    std::fs::write(
      parent.join(format!("d{doc}.tex")),
      format!(
        "\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\begin{{document}}\n\
         \\includegraphics{{../children/c{doc}/A}}\n\\includegraphics{{../children/c{doc}/B}}\n\\end{{document}}\n"
      ),
    )
    .unwrap();
  }
  // The start signal: each process waits for its line on a FIFO the test holds open for writing, so none starts before
  // the last is spawned.
  #[cfg(unix)]
  let signal = {
    let fifo = root.path().join("start");
    assert!(
      Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .is_ok_and(|s| s.success())
    );
    let writer = std::fs::OpenOptions::new()
      .read(true)
      .write(true)
      .open(&fifo)
      .unwrap();
    (fifo, writer)
  };
  let children: Vec<_> = (0..8)
    .map(|doc| {
      let args = [
        "--nocomments".to_string(),
        "--timeout=110".to_string(),
        format!("--dest=d{doc}.html"),
        format!("d{doc}.tex"),
      ];
      #[cfg(unix)]
      let mut command = {
        let mut command = Command::new("sh");
        command
          .arg("-c")
          .arg("read go < \"$0\" && exec \"$@\"")
          .arg(&signal.0)
          .arg(env!("CARGO_BIN_EXE_latexml_oxide"));
        command
      };
      #[cfg(not(unix))]
      let mut command = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
      command
        .args(args)
        .current_dir(&parent)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn latexml_oxide")
    })
    .collect();
  #[cfg(unix)]
  {
    use std::io::Write;
    std::thread::sleep(std::time::Duration::from_millis(300));
    (&signal.1).write_all(&b"go\n".repeat(8)).unwrap();
  }
  for child in children {
    let output = child.wait_with_output().unwrap();
    let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "trial {trial}: {log}"
    );
  }
  let mut urls = Vec::new();
  for doc in 0..8 {
    let shown = images_of(&parent.join(format!("d{doc}.html")));
    assert_eq!(
      shown
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>(),
      [format!("c{doc}/A"), format!("c{doc}/B")],
      "trial {trial}: d{doc}"
    );
    urls.extend(shown.into_iter().map(|(url, _)| url));
  }
  urls.sort();
  urls.dedup();
  assert_eq!(urls.len(), 16, "trial {trial}: {urls:?}");
  assert_eq!(images_in(&parent).len(), 16);
  let side_files: Vec<String> = std::fs::read_dir(&parent)
    .unwrap()
    .flatten()
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .filter(|name| name.starts_with("LaTeXML-oxide.cache-"))
    .collect();
  assert!(side_files.is_empty(), "trial {trial}: {side_files:?}");
}

/// `LaTeXML-oxide.cache` and its SQLite side files stay out of a `.zip` destination and an EPUB (as Perl keeps its
/// `LaTeXML.cache` out: `Pack/Zip.pm` `ARCHIVE_EXT_EXCLUDE`, `Manifest/Epub.pm` L205), also when a render worker is
/// killed (`LATEXML_RENDER_WORKER_TEST_ABORT=signal`: the fleet is abandoned, the serial render redoes the pages, a
/// Warning): workers only look names up, the parent closes the cache before packing, and a side file left by a killed
/// process is excluded by name (`pack::tests`). Every image is packed.
#[test]
fn batchfix995_packages_leave_the_cache_out_when_a_worker_is_killed() {
  let root = tempfile::tempdir().unwrap();
  let (src, img) = (root.path().join("src"), root.path().join("img"));
  std::fs::create_dir_all(&src).unwrap();
  std::fs::create_dir_all(&img).unwrap();
  std::fs::write(src.join("index.tex"), NAV).unwrap();
  for k in 1..=72u32 {
    std::fs::write(img.join(format!("t{k}.png")), png(k, 1)).unwrap();
    std::fs::write(img.join(format!("b{k}.png")), png(k, 2)).unwrap();
  }
  for dest in ["t.zip", "t.epub"] {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=110",
        "--splitat=section",
        &format!("--dest={dest}"),
        "index.tex",
      ])
      .env("LATEXML_RENDER_JOBS", "2")
      .env("LATEXML_RENDER_WORKER_TEST_ABORT", "signal")
      .current_dir(&src)
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
    assert_eq!(error_count(&log), 0, "{log}");
    let archive = zip::ZipArchive::new(std::fs::File::open(src.join(dest)).unwrap()).unwrap();
    let names: Vec<String> = archive
      .file_names()
      .filter_map(|name| name.ok().map(String::from))
      .collect();
    assert!(
      !names.iter().any(|n| n.contains("LaTeXML-oxide.cache")),
      "{dest}: {names:?}"
    );
    assert_eq!(
      names.iter().filter(|n| n.ends_with(".png")).count(),
      144,
      "{dest}: {names:?}"
    );
  }
}

/// A converted image is reused by every split page (Perl's `cacheLookup`, `Post/Graphics.pm` L249-260): `fig.png`
/// turned on three chapters is one `x1.png`, `other.png` turned is `x2.png`, `other.png` as it is a copy (round 1:
/// `x1.png`, `x2.png`, `x3.png` holding one image, and `x4.png`). Skips visibly without ImageMagick. Repro
/// split-navigation/converted_image_reused_across_split_pages.
#[test]
fn batchfix995_split_pages_reuse_a_converted_image() {
  if !Command::new("convert")
    .arg("-version")
    .output()
    .is_ok_and(|o| o.status.success())
  {
    eprintln!("SKIP batchfix995_split_pages_reuse_a_converted_image: no ImageMagick");
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let parent = root.path().join("parent");
  std::fs::create_dir_all(&parent).unwrap();
  std::fs::write(parent.join("index.tex"), REUSE).unwrap();
  std::fs::write(parent.join("fig.png"), png(3, 2)).unwrap();
  std::fs::write(parent.join("other.png"), png(5, 4)).unwrap();
  let log = convert(
    root.path(),
    &["--split", "--splitat=chapter", "--dest=index.html"],
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let urls = |page: &str| {
    images_of(&parent.join(page))
      .into_iter()
      .map(|(url, _)| url)
      .collect::<Vec<_>>()
  };
  assert_eq!(urls("Ch1.html"), ["x1.png", "other.png"]);
  assert_eq!(urls("Ch2.html"), ["x1.png"]);
  assert_eq!(urls("Ch3.html"), ["x1.png", "x2.png"]);
  assert_eq!(images_in(&parent), [
    "fig.png",
    "other.png",
    "x1.png",
    "x2.png"
  ]);
}

/// A `w`×`h` gray PNG (stored deflate blocks, so no encoder is needed).
pub(super) fn png(w: u32, h: u32) -> Vec<u8> {
  fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend(kind);
    out.extend(data);
    let crc = out[start..].iter().fold(!0u32, |mut crc, &byte| {
      crc ^= u32::from(byte);
      for _ in 0..8 {
        crc = if crc & 1 == 1 {
          (crc >> 1) ^ 0xEDB8_8320
        } else {
          crc >> 1
        };
      }
      crc
    });
    out.extend((!crc).to_be_bytes());
  }
  let raw: Vec<u8> = (0..h)
    .flat_map(|y| std::iter::once(0).chain((0..w).map(move |x| ((x + y) * 40) as u8)))
    .collect();
  let (mut a, mut b) = (1u32, 0u32);
  for &byte in &raw {
    a = (a + u32::from(byte)) % 65521;
    b = (b + a) % 65521;
  }
  let mut zlib = vec![0x78, 0x01, 0x01];
  zlib.extend((raw.len() as u16).to_le_bytes());
  zlib.extend((!(raw.len() as u16)).to_le_bytes());
  zlib.extend(&raw);
  zlib.extend(((b << 16) | a).to_be_bytes());
  let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
  let mut header = Vec::new();
  header.extend(w.to_be_bytes());
  header.extend(h.to_be_bytes());
  header.extend([8, 0, 0, 0, 0]);
  chunk(&mut out, b"IHDR", &header);
  chunk(&mut out, b"IDAT", &zlib);
  chunk(&mut out, b"IEND", &[]);
  out
}

/// Two documents into one folder, their images two files of the same bytes: each page gets a file of its own, so
/// the first image edited and its document alone run again leaves the second page's picture (round 6: both on
/// `x1.png`, and `d2.html` showed `d1`'s new picture). The pages of one document still share a file
/// (`batchfix995_split_pages_share_the_generated_names`). `resource_cache.rs` `reusable`. Repro
/// loader/image_same_bytes_two_documents.
#[test]
fn batchfix995_another_documents_file_is_never_shared() {
  let root = tempfile::tempdir().unwrap();
  let p = root.path().join("p");
  for dir in ["p", "c1", "c2"] {
    std::fs::create_dir_all(root.path().join(dir)).unwrap();
  }
  std::fs::write(p.join("d1.tex"), SAME_BYTES).unwrap();
  std::fs::write(
    p.join("d2.tex"),
    SAME_BYTES.replace(
      "D1 \\includegraphics{../c1/a.png}",
      "D2 \\includegraphics{../c2/b.png}",
    ),
  )
  .unwrap();
  std::fs::write(root.path().join("c1/a.png"), png(3, 2)).unwrap();
  std::fs::write(root.path().join("c2/b.png"), png(3, 2)).unwrap();
  let run = |doc: &str| {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=110",
        &format!("--dest=../out/{doc}.html"),
        &format!("{doc}.tex"),
      ])
      .current_dir(&p)
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  };
  let out = root.path().join("out");
  let shown = |doc: &str| images_of(&out.join(format!("{doc}.html")));
  let png_of = |w: u32| format!("png {} bytes", png(w, 2).len());
  run("d1");
  run("d2");
  assert_eq!(
    (shown("d1"), shown("d2")),
    (vec![("x1.png".to_string(), png_of(3))], vec![(
      "x2.png".to_string(),
      png_of(3)
    )])
  );
  std::fs::write(root.path().join("c1/a.png"), png(5, 2)).unwrap();
  run("d1");
  assert_eq!(
    (shown("d1"), shown("d2")),
    (vec![("x1.png".to_string(), png_of(5))], vec![(
      "x2.png".to_string(),
      png_of(3)
    )])
  );
  assert_eq!(std::fs::read(out.join("x2.png")).unwrap(), png(3, 2));
}

/// `--sitedirectory` with a destination reached through a symbolic link (`site/out` → `elsewhere/deep/out`): the copy
/// is written at its lexical path (Perl's `pathname_copy` canonicalizes first), so `../children/c.svg` from `site/out`
/// is the source itself and nothing is written (round 1: `elsewhere/deep/children/c.svg`, the system resolving `..`
/// through the link); and a link inside the destination leading out of both (`out/sub` → `outside`) takes a generated
/// name instead of writing through it (Perl writes through; OXIDIZED_DESIGN_DIVERGENCES #1081). Repro
/// loader/image_copy_through_linked_destination.
#[cfg(unix)]
#[test]
fn batchfix995_linked_destination_writes_nothing_outside_the_site_directory() {
  let root = tempfile::tempdir().unwrap();
  let (site, elsewhere) = (root.path().join("site"), root.path().join("elsewhere"));
  for dir in [
    "site/src/sub",
    "site/children",
    "elsewhere/deep/out",
    "outside",
  ] {
    std::fs::create_dir_all(root.path().join(dir)).unwrap();
  }
  std::os::unix::fs::symlink(elsewhere.join("deep/out"), site.join("out")).unwrap();
  std::os::unix::fs::symlink(root.path().join("outside"), elsewhere.join("deep/out/sub")).unwrap();
  std::fs::write(site.join("children/c.svg"), svg("children/c")).unwrap();
  std::fs::write(site.join("src/sub/d.svg"), svg("src/sub/d")).unwrap();
  std::fs::write(site.join("src/index.tex"), LINKED).unwrap();
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .arg(format!("--sitedirectory={}", site.display()))
    .arg(format!("--dest={}", site.join("out/index.html").display()))
    .args(["--nocomments", "--timeout=110", "index.tex"])
    .current_dir(site.join("src"))
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let urls: Vec<String> = images_of(&site.join("out/index.html"))
    .into_iter()
    .map(|(url, _)| url)
    .collect();
  assert_eq!(urls, ["../children/c.svg", "x1.svg"]);
  assert!(!elsewhere.join("deep/children").exists(), "{log}");
  assert_eq!(
    std::fs::read_dir(root.path().join("outside"))
      .unwrap()
      .count(),
    0
  );
  assert_eq!(images_in(&elsewhere.join("deep/out")), ["x1.svg"]);
}

fn imagemagick_present() -> bool {
  Command::new("convert")
    .arg("-version")
    .output()
    .is_ok_and(|o| o.status.success())
}

/// An edited image keeps its name: a copy at its kept path (`figs/a.png`), a converted EPS at its stem (`p.png`) and a
/// turned PNG at its generated `x1.png` are written again with the new pictures (round 3: `x1.png`, `x2.png`, `x3.png`,
/// `out/figs/a.png` keeping the old picture), as Perl copies a simply scaled image to its kept path every run
/// (`Post/Graphics.pm` L292-300). In place (`--dest` in the source folder) `figs/a.png` stays linked where it is, with
/// no copy of it. A name's owner is its source, not its bytes (`resource_cache.rs`). The EPS needs Ghostscript and the
/// turn ImageMagick: each is left out, visibly, where its tool is absent. Repro loader/image_edited_keeps_its_name.
#[test]
fn batchfix995_an_edited_image_keeps_its_name() {
  let (gs, im) = (ghostscript_present(), imagemagick_present());
  if !gs || !im {
    eprintln!(
      "SKIP part of batchfix995_an_edited_image_keeps_its_name: Ghostscript {gs}, ImageMagick {im}"
    );
  }
  let root = tempfile::tempdir().unwrap();
  let src = root.path().join("src");
  std::fs::create_dir_all(src.join("figs")).unwrap();
  let tex: Vec<&str> = EDITED
    .lines()
    .filter(|line| (gs || !line.contains("p.eps")) && (im || !line.contains("angle")))
    .collect();
  std::fs::write(src.join("p.tex"), tex.join("\n")).unwrap();
  let draw = |v: u32| {
    std::fs::write(src.join("figs/a.png"), png(3 + v, 2)).unwrap();
    std::fs::write(src.join("figs/r.png"), png(2, 3 + v)).unwrap();
    std::fs::write(
      src.join("figs/p.eps"),
      format!(
        "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 20 20\n{} setlinewidth 0 0 moveto 20 20 lineto stroke\n%%EOF\n",
        v * 4 + 1
      ),
    )
    .unwrap();
  };
  let mut expected = vec!["figs/a.png"];
  expected.extend(gs.then_some("p.png"));
  expected.extend(im.then_some("x1.png"));
  let generated: Vec<&str> = expected[1..].to_vec();
  for dest in ["out/p.html", "p.html"] {
    draw(0);
    let page = src.join(dest);
    let dir = page.parent().unwrap().to_path_buf();
    let run = || {
      let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args([
          "--nocomments",
          "--timeout=110",
          &format!("--dest={dest}"),
          "p.tex",
        ])
        .current_dir(&src)
        .output()
        .expect("spawn latexml_oxide");
      let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
      assert_eq!(
        (error_count(&log), warning_count(&log)),
        (0, 0),
        "{dest}: {log}"
      );
      let urls: Vec<String> = images_of(&page).into_iter().map(|(url, _)| url).collect();
      assert_eq!(urls, expected, "{dest}: {log}");
      generated
        .iter()
        .map(|name| std::fs::read(dir.join(name)).unwrap())
        .collect::<Vec<_>>()
    };
    let first = run();
    draw(1);
    let second = run();
    for (name, (before, after)) in generated.iter().zip(first.iter().zip(&second)) {
      assert_ne!(before, after, "{dest}: {name} holds the edited image");
    }
    assert_eq!(
      std::fs::read(dir.join("figs/a.png")).unwrap(),
      png(4, 2),
      "{dest}: figs/a.png is the edited image"
    );
    assert_eq!(images_in(&dir), generated, "{dest}");
  }
  let mut figs: Vec<String> = std::fs::read_dir(src.join("figs"))
    .unwrap()
    .flatten()
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .collect();
  figs.sort();
  assert_eq!(figs, ["a.png", "p.eps", "r.png"]);
}

/// A corrupt or planted `LaTeXML-oxide.cache` decides no file a run writes: entries set to `Ch1.html||` and
/// `.hidden/evil||` are names no PNG could have been given, so each is ignored with a Warning naming the cache and the
/// images are named again (round 3: a PNG written over `Ch1.html`, `.hidden/evil` created). Perl writes only names it
/// generates (`Post/Graphics.pm` L249-260 reuse an existing file). Repro loader/image_names_corrupt_cache_entry.
#[test]
fn batchfix995_a_corrupt_cache_entry_decides_no_file() {
  let root = tempfile::tempdir().unwrap();
  let (src, img) = (root.path().join("src"), root.path().join("img"));
  std::fs::create_dir_all(&src).unwrap();
  std::fs::create_dir_all(&img).unwrap();
  std::fs::write(src.join("index.tex"), CORRUPT).unwrap();
  std::fs::write(src.join("a.png"), png(4, 4)).unwrap();
  std::fs::write(img.join("b.png"), png(4, 5)).unwrap();
  std::fs::write(img.join("c.png"), png(5, 5)).unwrap();
  let run = || {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=110",
        "--split",
        "--splitat=chapter",
        "--dest=index.html",
        "index.tex",
      ])
      .current_dir(&src)
      .output()
      .expect("spawn latexml_oxide");
    String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
  };
  let shown = || {
    ["Ch1.html", "Ch2.html"]
      .map(|page| images_of(&src.join(page)))
      .to_vec()
  };
  let log = run();
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let before = shown();
  let urls: Vec<Vec<&str>> = before
    .iter()
    .map(|page| page.iter().map(|(url, _)| url.as_str()).collect())
    .collect();
  assert_eq!(urls, [vec!["a.png", "x1.png"], vec!["x2.png"]]);
  {
    let conn = rusqlite::Connection::open(src.join("LaTeXML-oxide.cache")).unwrap();
    let keys: Vec<String> = conn
      .prepare("SELECT key FROM kv WHERE key LIKE 'LaTeXML::Post::Graphics:%' ORDER BY key")
      .unwrap()
      .query_map([], |row| row.get(0))
      .unwrap()
      .collect::<Result<_, _>>()
      .unwrap();
    assert_eq!(keys.len(), 3, "{keys:?}");
    for (key, value) in keys.iter().zip(["Ch1.html||", ".hidden/evil||"]) {
      conn
        .execute("UPDATE kv SET value = ?1 WHERE key = ?2", [value, key])
        .unwrap();
    }
  }
  let log = run();
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warnings.len(), 2, "{log}");
  assert!(
    warnings.iter().all(|w| w.contains("LaTeXML-oxide.cache")),
    "{warnings:?}"
  );
  assert_eq!(shown(), before);
  assert!(
    std::fs::read_to_string(src.join("Ch1.html"))
      .unwrap()
      .contains("<html")
  );
  assert!(!src.join(".hidden").exists());
}

/// `a.tex` and `b.tex` converted into one folder, `b.tex` meeting the cache `hold` makes unusable (Warning, then the
/// run in memory): `b.html` takes names whose files do not exist (`x2.svg`, `x3.svg`) and `a.html` keeps its image.
/// Repro loader/image_names_cache_unusable.
fn unusable_cache(hold: impl FnOnce(&Path) -> Option<Box<dyn FnOnce()>>) {
  let root = tempfile::tempdir().unwrap();
  layout(root.path(), "");
  let parent = root.path().join("parent");
  std::fs::write(parent.join("a.tex"), TWO_DOCS).unwrap();
  std::fs::write(parent.join("b.tex"), TWO_DOCS.replace("child_1", "child_2")).unwrap();
  let run = |doc: &str| {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=60",
        &format!("--dest={doc}.html"),
        &format!("{doc}.tex"),
      ])
      .current_dir(&parent)
      .output()
      .expect("spawn latexml_oxide");
    String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
  };
  let log = run("a");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let a = pairs(&[("x1.svg", "child_1/images/A")]);
  assert_eq!(images_of(&parent.join("a.html")), a);
  let Some(release) = hold(&parent.join("LaTeXML-oxide.cache")) else {
    return;
  };
  let start = std::time::Instant::now();
  let log = run("b");
  let took = start.elapsed();
  release();
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!((error_count(&log), warnings.len()), (0, 1), "{log}");
  assert!(warnings[0].starts_with("Warning:I/O:cache"), "{log}");
  assert!(took < std::time::Duration::from_secs(40), "{took:?}");
  assert_eq!(
    images_of(&parent.join("b.html")),
    pairs(&[
      ("x2.svg", "child_2/images/A"),
      ("x3.svg", "child_2/images/B")
    ])
  );
  assert_eq!(images_of(&parent.join("a.html")), a);
}

/// The cache made read-only between the two documents: `b.tex`'s transaction fails and runs again in memory, which
/// skips the names whose files exist (round 4 decided the skip before the transaction: both pages showed `x1.svg`,
/// holding `b`'s image). `SqliteStore::immediate`, `Graphics::resolve_names`.
#[cfg(unix)]
#[test]
fn batchfix995_a_read_only_cache_overwrites_no_image() {
  use std::os::unix::fs::PermissionsExt;
  unusable_cache(|cache| {
    std::fs::set_permissions(cache, std::fs::Permissions::from_mode(0o444)).unwrap();
    if std::fs::OpenOptions::new().write(true).open(cache).is_ok() {
      eprintln!("SKIP: a read-only file is writable here (root)");
      return None;
    }
    Some(Box::new(|| {}))
  });
}

/// Another process holds the cache (`BEGIN EXCLUSIVE`) for the whole of `b.tex`'s run: it waits 10 s, warns and goes
/// on in memory, well inside `--timeout=60` (round 4 waited 120 s: `Fatal:timeout:wallclock`). `sqlite_store.rs`
/// `BUSY_TIMEOUT`.
#[test]
fn batchfix995_a_locked_cache_waits_less_than_the_conversion() {
  unusable_cache(|cache| {
    let conn = rusqlite::Connection::open(cache).unwrap();
    conn
      .execute_batch("BEGIN EXCLUSIVE; INSERT OR REPLACE INTO kv VALUES('_held_', '1');")
      .unwrap();
    Some(Box::new(move || conn.execute_batch("COMMIT").unwrap()))
  });
}

/// A cache file of our schema version whose table is gone (a broken file SQLite's backup copies as it is): the run
/// goes on in memory with one cache Warning and no Error (round 7: the copy failed too, `Error:internal:cache`), and
/// `b.html` still gets names of its own. `SqliteStore::attempt`, `SqliteStore::copy`.
#[test]
fn batchfix995_a_broken_cache_file_is_a_warning() {
  unusable_cache(|cache| {
    rusqlite::Connection::open(cache)
      .unwrap()
      .execute_batch("DROP TABLE kv;")
      .unwrap();
    Some(Box::new(|| {}))
  });
}

/// `LaTeXML-oxide.cache` a symbolic link to a file out of the folder (not there yet): never followed, one Warning, the
/// run in memory, and nothing made out of the folder (round 7: SQLite made `outside.db` through the link, no
/// Warning). `SqliteStore::open_file`.
#[cfg(unix)]
#[test]
fn batchfix995_a_linked_cache_is_never_followed() {
  unusable_cache(|cache| {
    let outside = cache.parent().unwrap().parent().unwrap().join("outside.db");
    std::fs::remove_file(cache).unwrap();
    std::os::unix::fs::symlink(&outside, cache).unwrap();
    Some(Box::new(move || {
      assert!(!outside.exists(), "a database made through the link");
    }))
  });
}

/// Run `doc.tex` in `dir` into `dest`; the ANSI-stripped stderr.
fn run_doc(dir: &Path, doc: &str, dest: &str) -> String {
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "--nocomments",
      "--timeout=110",
      &format!("--dest={dest}"),
      &format!("{doc}.tex"),
    ])
    .current_dir(dir)
    .output()
    .expect("spawn latexml_oxide");
  String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
}

/// One `Warning:I/O:cache` and no Error.
fn one_cache_warning(log: &str) {
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!((error_count(log), warnings.len()), (0, 1), "{log}");
  assert!(warnings[0].starts_with("Warning:I/O:cache"), "{log}");
}

/// Two documents into one folder, each keeping `figs/a.png` (other bytes), the cache unusable (a directory of its
/// name) before the second: it takes `x1.png` rather than writing over the first's `figs/a.png` (round 7: the on-disk
/// check asked of stems and generated names only, and `p1.html` showed `p2`'s picture); the first, run again beside
/// the unusable cache, takes its own file again; converting in place, a kept path that is the source itself stays,
/// with no copy. `resource_cache::place`, `Graphics::resolve_names`. Repro loader/image_kept_path_cache_unusable.
#[test]
fn batchfix995_an_unusable_cache_overwrites_no_kept_path() {
  let root = tempfile::tempdir().unwrap();
  for (doc, w) in [("p1", 3), ("p2", 5)] {
    let dir = root.path().join(doc);
    std::fs::create_dir_all(dir.join("figs")).unwrap();
    std::fs::write(dir.join(format!("{doc}.tex")), KEPT_UNUSABLE).unwrap();
    std::fs::write(dir.join("figs/a.png"), png(w, 2)).unwrap();
  }
  let (p1, p2, out) = (
    root.path().join("p1"),
    root.path().join("p2"),
    root.path().join("out"),
  );
  let unusable = |dir: &Path| {
    let cache = dir.join("LaTeXML-oxide.cache");
    let _ = std::fs::remove_file(&cache);
    std::fs::create_dir_all(&cache).unwrap();
  };
  let shows = |page: &Path, url: &str, w: u32| {
    assert_eq!(images_of(page), vec![(
      url.to_string(),
      format!("png {} bytes", png(w, 2).len())
    )]);
  };
  let log = run_doc(&p1, "p1", "../out/p1.html");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  unusable(&out);
  one_cache_warning(&run_doc(&p2, "p2", "../out/p2.html"));
  shows(&out.join("p2.html"), "x1.png", 5);
  shows(&out.join("p1.html"), "figs/a.png", 3);
  one_cache_warning(&run_doc(&p1, "p1", "../out/p1.html"));
  shows(&out.join("p1.html"), "figs/a.png", 3);
  assert_eq!(
    (
      images_in(&out),
      std::fs::read(out.join("figs/a.png")).unwrap()
    ),
    (vec!["x1.png".to_string()], png(3, 2))
  );
  unusable(&p2);
  one_cache_warning(&run_doc(&p2, "p2", "p2.html"));
  shows(&p2.join("p2.html"), "figs/a.png", 5);
  assert_eq!(images_in(&p2), Vec::<String>::new());
}

/// The same two documents with every path absolute and spelled through a link — the Unix stand-in for a Windows 8.3
/// name (`RUNNER~1` for `runneradmin`), which the canonical form expands: `p1` keeps `figs/a.png`; the cache unusable,
/// `p2` takes `x1.png` and `out/figs/a.png` stays `p1`'s; in place, `figs/a.png` is the source, with no copy. The rc3
/// Windows release guards failed this test's twin above, `batchfix995_an_edited_image_keeps_its_name` and
/// `sourcedirectory_relative_and_absolute_agree` alike: `Graphics::resolves_inside_site_or_dest` resolved the copy's directory
/// through its existing parent but kept a site or destination directory not made yet as written, so the first
/// document into a new folder kept no path (`x1.png`) and the next, the folder there, took `figs/a.png`.
/// `pathname::is_contained_resolved`.
#[cfg(unix)]
#[test]
fn batchfix995_paths_spelled_through_a_link_keep_their_names() {
  let root = tempfile::tempdir().unwrap();
  let (real, link) = (root.path().join("real"), root.path().join("link"));
  for (doc, w) in [("p1", 3), ("p2", 5)] {
    let dir = real.join(doc);
    std::fs::create_dir_all(dir.join("figs")).unwrap();
    std::fs::write(dir.join(format!("{doc}.tex")), KEPT_UNUSABLE).unwrap();
    std::fs::write(dir.join("figs/a.png"), png(w, 2)).unwrap();
  }
  std::os::unix::fs::symlink(&real, &link).unwrap();
  let run = |doc: &str, dest: &Path| {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--nocomments",
        "--timeout=110",
        &format!("--dest={}", dest.display()),
        &link.join(doc).join(format!("{doc}.tex")).to_string_lossy(),
      ])
      .current_dir(root.path())
      .output()
      .expect("spawn latexml_oxide");
    String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
  };
  let shows = |page: &Path, url: &str, w: u32| {
    assert_eq!(images_of(page), vec![(
      url.to_string(),
      format!("png {} bytes", png(w, 2).len())
    )]);
  };
  let out = real.join("out");
  let log = run("p1", &link.join("out/p1.html"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  shows(&out.join("p1.html"), "figs/a.png", 3);
  let _ = std::fs::remove_file(out.join("LaTeXML-oxide.cache"));
  std::fs::create_dir_all(out.join("LaTeXML-oxide.cache")).unwrap();
  one_cache_warning(&run("p2", &link.join("out/p2.html")));
  shows(&out.join("p2.html"), "x1.png", 5);
  shows(&out.join("p1.html"), "figs/a.png", 3);
  assert_eq!(
    (
      images_in(&out),
      std::fs::read(out.join("figs/a.png")).unwrap()
    ),
    (vec!["x1.png".to_string()], png(3, 2))
  );
  let log = run("p2", &link.join("p2/p2.html"));
  assert_eq!(error_count(&log), 0, "{log}");
  shows(&real.join("p2/p2.html"), "figs/a.png", 5);
  assert_eq!(images_in(&real.join("p2")), Vec::<String>::new());
}

/// Three documents into one folder (`x1.png`..`x3.png`; `d1`'s and `d2`'s images the same bytes), then the cache
/// deleted, or emptied to 0 bytes and a fourth document keeping its path run first: `d2` takes `x4.png`, no name whose
/// file the new store does not own, not even `x1.png` holding its bytes (round 7: `x1.png`, and once `d2`'s image was
/// edited and `d2` run again, `d1.html` showed it). An empty file is a new store, no Warning: SQLite leaves one between
/// opening a new file and its schema. `Graphics::resolve_names` (`not_owned`). Repro loader/image_names_cache_deleted.
#[test]
fn batchfix995_a_deleted_cache_overwrites_no_other_documents_image() {
  for emptied in [false, true] {
    let root = tempfile::tempdir().unwrap();
    let p = root.path().join("p");
    for dir in ["p/figs", "c1", "c2", "c3"] {
      std::fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    let line = "D1 \\includegraphics{../c1/a.png}";
    for (doc, image) in [
      ("d1", "D1 \\includegraphics{../c1/a.png}"),
      ("d2", "D2 \\includegraphics{../c2/b.png}"),
      ("d3", "D3 \\includegraphics{../c3/c.png}"),
      ("k", "K \\includegraphics{figs/k.png}"),
    ] {
      std::fs::write(p.join(format!("{doc}.tex")), DELETED.replace(line, image)).unwrap();
    }
    std::fs::write(root.path().join("c1/a.png"), png(3, 2)).unwrap();
    std::fs::write(root.path().join("c2/b.png"), png(3, 2)).unwrap();
    std::fs::write(root.path().join("c3/c.png"), png(4, 2)).unwrap();
    std::fs::write(p.join("figs/k.png"), png(6, 2)).unwrap();
    let out = root.path().join("out");
    let run = |doc: &str| {
      let log = run_doc(&p, doc, &format!("../out/{doc}.html"));
      assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    };
    let shown = |doc: &str| images_of(&out.join(format!("{doc}.html")));
    let image =
      |url: &str, w: u32| vec![(url.to_string(), format!("png {} bytes", png(w, 2).len()))];
    for doc in ["d1", "d2", "d3"] {
      run(doc);
    }
    assert_eq!(
      (shown("d1"), shown("d2"), shown("d3")),
      (image("x1.png", 3), image("x2.png", 3), image("x3.png", 4))
    );
    let cache = out.join("LaTeXML-oxide.cache");
    if emptied {
      std::fs::write(&cache, b"").unwrap();
      run("k");
      assert_eq!(shown("k"), image("figs/k.png", 6));
    } else {
      std::fs::remove_file(&cache).unwrap();
    }
    run("d2");
    assert_eq!(shown("d2"), image("x4.png", 3), "emptied: {emptied}");
    std::fs::write(root.path().join("c2/b.png"), png(7, 2)).unwrap();
    run("d2");
    assert_eq!(
      (shown("d1"), shown("d2"), shown("d3")),
      (image("x1.png", 3), image("x4.png", 7), image("x3.png", 4)),
      "emptied: {emptied}"
    );
    assert_eq!(std::fs::read(out.join("x2.png")).unwrap(), png(3, 2));
  }
}

/// A planted `_source_` that is a device, or a path out of the destination: the conversion ends promptly (round 4
/// hashed `/dev/zero` for ever), reports the device once, and writes nothing out of the folder; a planted entry of
/// an image's own is reported once. The files are said to be owned by images of this run with the same bytes
/// (`../ext/c.png`, `../ext/d.png`), the only owners a file is shared with; a source whose name is not the file's is
/// never read (round 6 hashed `../outside.png` before the name check). The sharers take generated names, as a copy
/// keeping its path shares no file (KEPTDEDUP: this pin had `figs/d.png` on `figs/b.png`). `Graphics::vouch`,
/// `resource_cache::place`.
#[cfg(unix)]
#[test]
fn batchfix995_a_planted_source_is_never_read_for_ever() {
  let root = tempfile::tempdir().unwrap();
  let src = root.path().join("src");
  let ext = root.path().join("ext");
  std::fs::create_dir_all(src.join("figs")).unwrap();
  std::fs::create_dir_all(&ext).unwrap();
  std::fs::write(
    src.join("p.tex"),
    "\\documentclass{article}\\usepackage{graphicx}\\begin{document}\n\
     Fig \\includegraphics{figs/a.png} \\includegraphics{../ext/b.png}\n\
     \\includegraphics{../ext/c.png} \\includegraphics{../ext/d.png}\n\\end{document}\n",
  )
  .unwrap();
  let (a, b) = (png(4, 4), png(4, 5));
  std::fs::write(src.join("figs/a.png"), &a).unwrap();
  std::fs::write(ext.join("b.png"), &b).unwrap();
  std::fs::write(ext.join("c.png"), &a).unwrap();
  std::fs::write(ext.join("d.png"), &b).unwrap();
  let run = || {
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["--nocomments", "--timeout=60", "--dest=p.html", "p.tex"])
      .current_dir(&src)
      .output()
      .expect("spawn latexml_oxide");
    String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
  };
  let digest = |file: &Path| {
    latexml_post::graphics_cache::SourceDigest::of_file(file)
      .unwrap()
      .content()
      .iter()
      .map(|b| format!("{b:02x}"))
      .collect::<String>()
  };
  {
    // Each image's bytes said to be in a file another source owns, whose source is a device or outside the folder.
    let conn = rusqlite::Connection::open(src.join("LaTeXML-oxide.cache")).unwrap();
    conn
      .execute_batch(
        "CREATE TABLE kv(key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID; PRAGMA user_version = 1;",
      )
      .unwrap();
    for (image, name, source, owner) in [
      (
        src.join("figs/a.png"),
        "evil.png",
        "/dev/zero",
        "../ext/c.png",
      ),
      (
        ext.join("b.png"),
        "evil2.png",
        "../outside.png",
        "../ext/d.png",
      ),
    ] {
      let h = digest(&image);
      for (key, value) in [
        (format!("_content_copy|{h}"), name.to_string()),
        (format!("_owner_{name}"), format!("copy|{owner}")),
        (format!("_holds_{name}"), format!("copy|{h}")),
        (format!("_source_{name}"), source.to_string()),
      ] {
        conn
          .execute("INSERT OR REPLACE INTO kv VALUES(?1, ?2)", [&key, &value])
          .unwrap();
      }
    }
    // And `a.png`'s own entry a page, its kept path another source's: looked up again for a generated name, the
    // entry is reported once (round 4: twice).
    let key = format!(
      "LaTeXML::Post::Graphics:figs/a.png.png||{}",
      digest(&src.join("figs/a.png"))
    );
    for (key, value) in [
      (key.as_str(), "p.html||"),
      ("_owner_figs/a.png", "copy|zzz"),
    ] {
      conn
        .execute("INSERT OR REPLACE INTO kv VALUES(?1, ?2)", [key, value])
        .unwrap();
    }
  }
  std::fs::write(root.path().join("outside.png"), &b).unwrap();
  let start = std::time::Instant::now();
  let log = run();
  assert!(start.elapsed() < std::time::Duration::from_secs(40));
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!((error_count(&log), warnings.len()), (0, 2), "{log}");
  assert!(
    warnings[0].contains(" names p.html for figs/a.png"),
    "{log}"
  );
  assert!(warnings[1].contains("the source /dev/zero"), "{log}");
  let urls: Vec<String> = images_of(&src.join("p.html"))
    .into_iter()
    .map(|(url, _)| url)
    .collect();
  assert_eq!(urls, ["x1.png", "x2.png", "x1.png", "x2.png"]);
  assert!(!src.join("evil.png").exists() && !src.join("evil2.png").exists());
  assert_eq!(std::fs::read(root.path().join("outside.png")).unwrap(), b);
}

/// Convert the split `parent/index.tex` with `extra` options and the graphics cache in `graphics`; the stderr.
fn convert_split(root: &Path, extra: &[&str], graphics: &Path, jobs: &str) -> String {
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "--split",
      "--splitat=chapter",
      "--dest=index.html",
      "--timestamp=0",
    ])
    .args(extra)
    .args(["--nocomments", "--timeout=110", "index.tex"])
    .current_dir(root.join("parent"))
    .env("LATEXML_GRAPHICS_CACHE_DIR", graphics)
    .env("LATEXML_RENDER_JOBS", jobs)
    .output()
    .expect("spawn latexml_oxide");
  String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "")
}

/// A cache file that is not a database (Warning, the run in memory): a rerun of the unchanged split book takes the
/// names it wrote before, whose files hold what it writes again: the same files, no `x5.svg` (round 5 skipped every
/// existing name: `x5.svg`.. beside `x1.svg`.., each rerun a new set). The EPS stems only with Ghostscript.
/// `Graphics::resolve_names` (`holds_other`), `resource_cache::Checks::on_disk`; repro
/// loader/image_names_cache_unusable.
#[test]
fn batchfix995_a_rerun_beside_an_unusable_cache_is_idempotent() {
  let root = tempfile::tempdir().unwrap();
  let eps = ghostscript_present();
  let main = if eps {
    SPLIT.to_string()
  } else {
    eprintln!(
      "SKIP (the EPS part) batchfix995_a_rerun_beside_an_unusable_cache_is_idempotent: no Ghostscript"
    );
    SPLIT
      .lines()
      .filter(|line| !line.contains("plot"))
      .collect::<Vec<_>>()
      .join("\n")
  };
  layout(root.path(), &main);
  let parent = root.path().join("parent");
  if eps {
    plots(&parent);
  }
  let garbage = "not a database, but long enough to be read as one\n".repeat(40);
  std::fs::write(parent.join("LaTeXML-oxide.cache"), garbage).unwrap();
  let graphics = root.path().join("graphics");
  let images = || {
    tree(&parent)
      .into_iter()
      .filter(|(name, _)| name.ends_with(".png") || name.ends_with(".svg"))
      .collect::<Vec<_>>()
  };
  let mut runs = Vec::new();
  for _ in 0..2 {
    let log = convert_split(root.path(), &[], &graphics, "1");
    let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
    assert_eq!((error_count(&log), warnings.len()), (0, 1), "{log}");
    assert!(warnings[0].starts_with("Warning:I/O:cache"), "{log}");
    runs.push((
      images(),
      images_of(&parent.join("Ch1.html")),
      images_of(&parent.join("Ch2.html")),
    ));
  }
  fn names(set: &[(String, Vec<u8>)]) -> Vec<&str> { set.iter().map(|(n, _)| n.as_str()).collect() }
  let expected: &[&str] = if eps {
    &["plot.png", "x1.svg", "x2.png", "x3.svg", "x4.svg"]
  } else {
    &["x1.svg", "x2.svg", "x3.svg"]
  };
  assert_eq!(
    (names(&runs[0].0), names(&runs[1].0)),
    (expected.to_vec(), expected.to_vec())
  );
  assert!(runs[0] == runs[1], "the rerun changed a page or a file");
}

/// `--nocache` writes no `LaTeXML-oxide.cache` and the split book is named in the run alone, at every job count alike:
/// Chapter One shows child_1's `A` as `x1.svg`, Chapter Two child_2's as `x2.svg` and `x3.svg` (issue 995 fixed by the
/// run's plan; Perl's `nocache`, `Post.pm` L678). `latexml_oxide` `--cache`/`--nocache`.
#[test]
fn batchfix995_nocache_writes_no_cache_and_names_the_split_book() {
  let main = SPLIT
    .lines()
    .filter(|line| !line.contains("plot"))
    .collect::<Vec<_>>()
    .join("\n");
  let mut trees = Vec::new();
  for jobs in ["1", "4"] {
    let root = tempfile::tempdir().unwrap();
    layout(root.path(), &main);
    let parent = root.path().join("parent");
    let log = convert_split(
      root.path(),
      &["--nocache"],
      &root.path().join("graphics"),
      jobs,
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert!(!parent.join("LaTeXML-oxide.cache").exists());
    assert_eq!(
      images_of(&parent.join("Ch1.html")),
      pairs(&[("x1.svg", "child_1/images/A")])
    );
    assert_eq!(
      images_of(&parent.join("Ch2.html")),
      pairs(&[
        ("x2.svg", "child_2/images/A"),
        ("x3.svg", "child_2/images/B")
      ])
    );
    trees.push(tree(&parent));
  }
  let differ: Vec<&str> = trees[0]
    .iter()
    .zip(&trees[1])
    .filter(|(one, four)| one != four)
    .map(|(one, _)| one.0.as_str())
    .filter(|name| !name.ends_with(".latexml.log"))
    .collect();
  assert_eq!((trees[0].len(), differ), (trees[1].len(), vec![]));
}
