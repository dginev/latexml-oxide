//! Where a page's own stylesheet, scripts and icon come from, and how the page links them (Perl
//! `XSLT::copyResource`, XSLT.pm:87-125): the files beside the source, `--path`, the working directory, the binary's.

use std::{
  fs,
  path::{Path, PathBuf},
  process::Command,
};

const HELLO: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n";
const LATEXML_CSS: &str = include_str!("../../../latexml_post/resources/CSS/LaTeXML.css");
const ARTICLE_CSS: &str = include_str!("../../../latexml_post/resources/CSS/ltx-article.css");

/// A folder of files, and the binary run in it.
struct Layout(tempfile::TempDir);

impl Layout {
  fn new(files: &[(&str, &str)]) -> Self {
    let layout = Layout(tempfile::tempdir().expect("a folder"));
    for (name, text) in files {
      let file = layout.at(name);
      fs::create_dir_all(file.parent().unwrap()).unwrap();
      fs::write(file, text).unwrap();
    }
    layout
  }

  fn at(&self, name: &str) -> PathBuf { self.0.path().join(name) }

  fn read(&self, name: &str) -> Option<String> { fs::read_to_string(self.at(name)).ok() }

  /// `binary` run in the folder `cwd`, unpacking archives in `tmp`: its Warning, Error and Fatal lines.
  fn run_as(&self, binary: &Path, cwd: &str, args: &[&str]) -> Vec<String> {
    let tmp = self.at("tmp");
    fs::create_dir_all(&tmp).unwrap();
    let mut command = Command::new(binary);
    for name in ["TMPDIR", "TEMP", "TMP"] {
      command.env(name, &tmp);
    }
    let run = command
      .args(args)
      .current_dir(self.at(cwd))
      .output()
      .expect("spawn latexml_oxide");
    String::from_utf8_lossy(&run.stderr)
      .lines()
      .filter(|line| {
        ["Warning:", "Error:", "Fatal:"]
          .iter()
          .any(|level| line.starts_with(level))
      })
      .map(str::to_string)
      .collect()
  }

  fn run(&self, cwd: &str, args: &[&str]) -> Vec<String> {
    self.run_as(Path::new(env!("CARGO_BIN_EXE_latexml_oxide")), cwd, args)
  }

  /// A clean run.
  #[track_caller]
  fn converts(&self, cwd: &str, args: &[&str]) {
    assert_eq!(self.run(cwd, args), Vec::<String>::new(), "{args:?}");
  }
}

/// The folder above the program's (`~` for `~/.cargo/bin`) is no place of resources: a file there of a name the page asks
/// for is not used, and a name found nowhere else is reported.
#[test]
fn the_programs_folders_are_not_searched() {
  let stray = "/* stray */";
  let layout = Layout::new(&[
    ("home/.cargo/bin/keep", ""),
    ("home/LaTeXML.css", stray),
    ("home/resources/CSS/ltx-article.css", stray),
    ("home/my.css", stray),
    ("home/my.js", stray),
    ("home/my.ico", stray),
    ("src/d.tex", HELLO),
  ]);
  let binary = layout.at(&format!(
    "home/.cargo/bin/latexml_oxide{}",
    std::env::consts::EXE_SUFFIX
  ));
  let built = env!("CARGO_BIN_EXE_latexml_oxide");
  if fs::hard_link(built, &binary).is_err() {
    fs::copy(built, &binary).expect("copy the binary");
  }
  let args = [
    "--css=my.css",
    "--javascript=my.js",
    "--icon=my.ico",
    "--dest=../out/d.html",
    "d.tex",
  ];
  let mut reports: Vec<String> = layout
    .run_as(&binary, "src", &args)
    .iter()
    .map(|report| report.split(' ').next().unwrap().to_string())
    .collect();
  reports.sort();
  assert_eq!(reports, [
    "Warning:missing_file:my.css",
    "Warning:missing_file:my.ico",
    "Warning:missing_file:my.js"
  ]);
  assert_eq!(layout.read("out/LaTeXML.css").as_deref(), Some(LATEXML_CSS));
  assert_eq!(
    layout.read("out/ltx-article.css").as_deref(),
    Some(ARTICLE_CSS)
  );
  for name in ["my.css", "my.js", "my.ico"] {
    assert_eq!(layout.read(&format!("out/{name}")), None, "{name}");
  }
}

/// `latexml_oxide d.tex` has the source's folder "", which is the working directory and not the root of the file system:
/// neither a sheet nor an image (pdfTeX: file not found) is read from below `/`.
#[cfg(unix)]
#[test]
fn a_source_without_a_folder_does_not_search_the_root() {
  let layout = Layout::new(&[("src/d.tex", ""), ("else/x.css", "/* below the root */")]);
  let png = include_bytes!("../../../latexml_post/tests/fixtures/grid64.png");
  fs::write(layout.at("else/p.png"), png).unwrap();
  let below_root = |name: &str| {
    layout
      .at(name)
      .to_string_lossy()
      .trim_start_matches('/')
      .to_string()
  };
  fs::write(
    layout.at("src/d.tex"),
    format!(
      "\\documentclass{{article}}\\usepackage{{graphicx}}\n\\begin{{document}}\nx\\includegraphics{{{}}}\n\\end{{document}}\n",
      below_root("else/p.png")
    ),
  )
  .unwrap();
  let css = below_root("else/x.css");
  let reports = layout.run("src", &[
    &format!("--css={css}"),
    "--dest=../out/d.html",
    "d.tex",
  ]);
  let missing = format!("Warning:missing_file:{css} ");
  assert_eq!(
    reports.iter().filter(|r| r.starts_with(&missing)).count(),
    1,
    "{reports:#?}"
  );
  assert_eq!(layout.read(&format!("out/{css}")), None);
  let page = layout.read("out/d.html").unwrap();
  let image = "<img src=\"\" id=\"p1.g1\" class=\"ltx_graphics ltx_missing ltx_missing_image\"";
  assert!(page.contains(image), "{page}");
}

/// The file beside the source comes before one of its name in the working directory; one found only there is still used,
/// before `--path` (Perl's search paths, Post.pm:821-829).
#[test]
fn a_resource_beside_the_source_comes_first() {
  for (files, args, sheet) in [
    (
      &["src/LaTeXML.css", "cwd/LaTeXML.css"][..],
      &[][..],
      "src/LaTeXML.css",
    ),
    (
      &["src/LaTeXML.css", "cwd/LaTeXML.css", "path/LaTeXML.css"],
      &["--path=../path"],
      "src/LaTeXML.css",
    ),
    (&["cwd/LaTeXML.css"], &[], "cwd/LaTeXML.css"),
    (
      &["cwd/LaTeXML.css", "path/LaTeXML.css"],
      &["--path=../path"],
      "cwd/LaTeXML.css",
    ),
    (
      &["path/LaTeXML.css"],
      &["--path=../path"],
      "path/LaTeXML.css",
    ),
    // The name as given is looked for everywhere before `resources/CSS`.
    (
      &["src/resources/CSS/LaTeXML.css", "cwd/LaTeXML.css"],
      &[],
      "cwd/LaTeXML.css",
    ),
    (
      &["src/resources/CSS/LaTeXML.css"],
      &[],
      "src/resources/CSS/LaTeXML.css",
    ),
  ] {
    let layout = Layout::new(&[("src/d.tex", HELLO), ("cwd/keep", "")]);
    for file in files {
      fs::create_dir_all(layout.at(file).parent().unwrap()).unwrap();
      fs::write(layout.at(file), file).unwrap();
    }
    layout.converts(
      "cwd",
      &[&["--dest=../out/d.html", "../src/d.tex"], args].concat(),
    );
    assert_eq!(
      layout.read("out/LaTeXML.css").as_deref(),
      Some(sheet),
      "{files:?} {args:?}"
    );
  }
}

/// A name that leads out of the source's folder is looked for from there first, as Perl does, but not beside the folder
/// an archive is unpacked into (any file of the temporary folder), nor with `--paranoid-input`: then the working
/// directory and `--path` serve it.
#[test]
fn a_name_that_leads_out_of_the_source_is_not_looked_for_beside_an_archive() {
  use std::io::Write as _;
  let layout = Layout::new(&[
    ("job/src/d.tex", HELLO),
    ("cwd/keep", ""),
    ("path/sub/keep", ""),
    ("path/p.css", "/* path */"),
  ]);
  for stray in ["job", "tmp"] {
    for name in ["x.css", "x.js", "x.ico", "p.css"] {
      fs::create_dir_all(layout.at(stray)).unwrap();
      fs::write(layout.at(stray).join(name), stray).unwrap();
    }
  }
  let mut zip = zip::ZipWriter::new(fs::File::create(layout.at("e.zip")).unwrap());
  zip
    .start_file("d.tex", zip::write::SimpleFileOptions::default())
    .unwrap();
  zip.write_all(HELLO.as_bytes()).unwrap();
  zip.finish().unwrap();
  let names = ["--css=../x.css", "--javascript=../x.js", "--icon=../x.ico"];
  let run = |args: &[&str]| {
    let _ = fs::remove_dir_all(layout.at("out"));
    let complaints = layout.run(
      "cwd",
      &[&["--nodefaultresources", "--dest=../out/d.html"], args].concat(),
    );
    let copied = |name| layout.read(&format!("out/{name}"));
    (complaints, ["x.css", "x.js", "x.ico"].map(copied))
  };
  let all = |text: &str| [(); 3].map(|()| Some(text.to_string()));
  let confined: [&[&str]; 3] = [&["../e.zip"], &["--paranoid-input", "../e.zip"], &[
    "--paranoid-input",
    "../job/src/d.tex",
  ]];
  for source in confined {
    let (complaints, copied) = run(&[&names, source].concat());
    assert_eq!(copied, [None, None, None], "{source:?}");
    assert_eq!(complaints.len(), 3, "{source:?} {complaints:#?}");
    for line in complaints {
      assert!(line.starts_with("Warning:missing_file:../x."), "{line}");
    }
  }
  assert_eq!(
    run(&[&names[..], &["../job/src/d.tex"]].concat()),
    (Vec::new(), all("job"))
  );
  // `--path` serves such a name, its folder's neighbour included.
  let (complaints, _) = run(&["--path=../path/sub", "--css=../p.css", "../e.zip"]);
  assert_eq!(complaints, Vec::<String>::new());
  assert_eq!(layout.read("out/p.css").as_deref(), Some("/* path */"));
  // The operator's own files, in the working directory's neighbour.
  for name in ["x.css", "x.js", "x.ico"] {
    fs::write(layout.at(name), "own").unwrap();
  }
  for source in confined {
    assert_eq!(
      run(&[&names, source].concat()),
      (Vec::new(), all("own")),
      "{source:?}"
    );
  }
}

/// `--paranoid-input` reads a source named from another folder, a directory's main file too, with the files beside it; a
/// file of the working directory is none of its own.
#[test]
fn a_confined_source_is_found_from_another_folder() {
  let body =
    "\\documentclass{article}\n\\begin{document}\n\\input{part}\\input{stray}\n\\end{document}\n";
  let layout = Layout::new(&[
    ("job/src/d.tex", body),
    ("job/src/part.tex", "Beside."),
    ("cwd/stray.tex", "Stray."),
  ]);
  // The folder reached through a link, too.
  #[cfg(unix)]
  std::os::unix::fs::symlink(layout.at("job"), layout.at("link")).unwrap();
  let linked: &[&[&str]] = if cfg!(unix) {
    &[&["../link/src/d.tex"], &[
      "--whatsin=directory",
      "../link/src",
    ]]
  } else {
    &[]
  };
  let given: [&[&str]; 3] = [
    &["../job/src/d.tex"],
    &["--whatsin=directory", "../job/src"],
    &["--whatsin=directory", "../job/src/"],
  ];
  for &source in given.iter().chain(linked) {
    let complaints = layout.run(
      "cwd",
      &[&["--paranoid-input", "--dest=../out/d.html"], source].concat(),
    );
    let page = layout.read("out/d.html").unwrap_or_default();
    assert!(page.contains("Beside."), "{source:?} {complaints:#?}");
    assert!(!page.contains("Stray."), "{source:?}");
    assert_eq!(complaints.len(), 1, "{source:?} {complaints:#?}");
    assert!(complaints[0].contains("stray"), "{complaints:#?}");
    let _ = fs::remove_dir_all(layout.at("out"));
  }
}

/// An empty file under a bundled resource's bare name is no resource: the search goes on, to `--path` and to the binary's
/// own (OXIDIZED_DESIGN_DIVERGENCES #1583), also for the sheet another one imports. A path names its writer's own file.
#[test]
fn an_empty_file_of_a_bundled_name_is_passed_over() {
  const IMPORT: &str = "@import \"LaTeXML.css\";\n";
  const MATHJAX: &str =
    include_str!("../../../latexml_post/resources/javascript/LaTeXML-maybeMathjax.js");
  let my_css = &["--css=my.css", "--nodefaultresources"][..];
  // (the files, the options, a file of the destination and its text)
  type Row<'a> = (&'a [(&'a str, &'a str)], &'a [&'a str], &'a str, &'a str);
  let rows: &[Row] = &[
    (
      &[("src/ltx-article.css", "")],
      &[],
      "ltx-article.css",
      ARTICLE_CSS,
    ),
    (
      &[("src/LaTeXML-maybeMathjax.js", "")],
      &["--javascript=LaTeXML-maybeMathjax.js"],
      "LaTeXML-maybeMathjax.js",
      MATHJAX,
    ),
    // (a stale sheet in a separate destination is refreshed from the bundled copy, OD #1165)
    (
      &[("src/LaTeXML.css", ""), ("out/LaTeXML.css", "/* stale */")],
      &[],
      "LaTeXML.css",
      LATEXML_CSS,
    ),
    (
      &[("src/LaTeXML.css", ""), ("path/LaTeXML.css", "/* path */")],
      &["--path=../path"],
      "LaTeXML.css",
      "/* path */",
    ),
    // Imported: empty beside the importing sheet, missing there, and beside a sheet in a folder.
    (
      &[("src/my.css", IMPORT), ("src/LaTeXML.css", "")],
      my_css,
      "LaTeXML.css",
      LATEXML_CSS,
    ),
    (
      &[
        ("src/my.css", IMPORT),
        ("src/LaTeXML.css", ""),
        ("out/LaTeXML.css", "/* stale */"),
      ],
      my_css,
      "LaTeXML.css",
      LATEXML_CSS,
    ),
    (
      &[("src/my.css", IMPORT)],
      my_css,
      "LaTeXML.css",
      LATEXML_CSS,
    ),
    (
      &[("src/my.css", IMPORT), ("path/LaTeXML.css", "/* path */")],
      &["--css=my.css", "--nodefaultresources", "--path=../path"],
      "LaTeXML.css",
      "/* path */",
    ),
    (
      &[("src/theme/my.css", "@import url(./LaTeXML.css);\n")],
      &["--css=theme/my.css", "--nodefaultresources"],
      "theme/LaTeXML.css",
      LATEXML_CSS,
    ),
    // The operator's own: another name, and a bundled name with its folder, asked for or imported.
    (&[("src/my.css", "")], my_css, "my.css", ""),
    (
      &[("src/theme/LaTeXML.css", "")],
      &["--css=theme/LaTeXML.css", "--nodefaultresources"],
      "theme/LaTeXML.css",
      "",
    ),
    (
      &[
        ("src/my.css", "@import \"theme/LaTeXML.css\";\n"),
        ("src/theme/LaTeXML.css", ""),
      ],
      my_css,
      "theme/LaTeXML.css",
      "",
    ),
  ];
  for (files, args, name, text) in rows {
    let layout = Layout::new(&[&[("src/d.tex", HELLO)], *files].concat());
    layout.converts("src", &[&["--dest=../out/d.html", "d.tex"], *args].concat());
    assert_eq!(
      layout.read(&format!("out/{name}")).as_deref(),
      Some(*text),
      "{files:?} {args:?}"
    );
  }
}

/// A site or a destination named through a symbolic link: the page links the site's own sheet, whichever of the two
/// spellings `--sitedirectory` and `--dest` use; a folder of the site that is itself a link keeps its name, as a
/// browser reads `../` as text.
#[cfg(unix)]
#[test]
fn a_page_below_a_linked_folder_links_its_sites_sheet() {
  // (the working directory, the site, the destination, how the page climbs to the site)
  for (cwd, site, dest, up) in [
    ("real/book", "@/link", "d.html", "../"),
    ("real/book", "@/real", "@/link/book/d.html", "../"),
    ("real/book", "@/link", "@/link2/book/d.html", "../"),
    ("real/book", "@/link", "new/deep/d.html", "../../../"),
    ("real/book", "../../link", "d.html", "../"),
    // The folders between the site and the page keep their names, links or not.
    ("real", "@/link", "latest/d.html", "../"),
    ("real", "@/link", "away/d.html", "../"),
    ("real", "@/real", "@/link/latest/d.html", "../"),
    // No folder above the page is the site: the page is where the link leads.
    ("real", "@/real", "@/deep/d.html", "../../"),
    // As written the destination is inside already.
    ("real", "@/real", "latest/d.html", "../"),
    ("real", ".", "latest/d.html", "../"),
    ("real", ".", "away/d.html", "../"),
  ] {
    let layout = Layout::new(&[
      ("real/book/d.tex", HELLO),
      ("real/d.tex", HELLO),
      ("real/v2/x/keep", ""),
      ("else/keep", ""),
    ]);
    for (at, target) in [
      ("link", "real"),
      ("link2", "link"),
      ("real/latest", "v2/x"),
      ("real/away", "../else"),
      ("deep", "real/v2/x"),
    ] {
      std::os::unix::fs::symlink(target, layout.at(at)).unwrap();
    }
    let root = layout.0.path().to_string_lossy();
    let (site, dest) = (site.replace('@', &root), dest.replace('@', &root));
    let args = [
      &format!("--sitedirectory={site}"),
      &format!("--dest={dest}"),
      "d.tex",
    ];
    layout.converts(cwd, &args);
    let page = fs::read_to_string(layout.at(cwd).join(&dest)).unwrap();
    let sheets: Vec<&str> = page
      .match_indices("<link rel=\"stylesheet\" href=\"")
      .map(|(at, open)| page[at + open.len()..].split('"').next().unwrap())
      .collect();
    assert_eq!(
      sheets,
      [format!("{up}LaTeXML.css"), format!("{up}ltx-article.css")],
      "{cwd} {args:?}"
    );
    assert_eq!(
      layout.read("real/LaTeXML.css").as_deref(),
      Some(LATEXML_CSS)
    );
  }
}
