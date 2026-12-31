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
    self.lines(binary, cwd, args, &["Warning:", "Error:", "Fatal:"])
  }

  /// The lines of that run's log that start with one of `levels`.
  fn lines(&self, binary: &Path, cwd: &str, args: &[&str], levels: &[&str]) -> Vec<String> {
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
      .filter(|line| levels.iter().any(|level| line.starts_with(level)))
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
    // (the destination's own sheet is kept)
    (
      &[("src/LaTeXML.css", ""), ("out/LaTeXML.css", "/* own */")],
      &[],
      "LaTeXML.css",
      "/* own */",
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
        ("out/LaTeXML.css", "/* own */"),
      ],
      my_css,
      "LaTeXML.css",
      "/* own */",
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

/// 0.8.0's `ltx-ulem.css`: the shortest sheet an earlier release shipped that this one changed. The list of earlier
/// copies is one for all names, so it stands for an old copy under any bundled name.
const OLD: &str = "\n.ltx_ulem_uline     { border-bottom:1px solid  black; }\n.ltx_ulem_uuline    { \
                   border-bottom:3px double black; }\n.ltx_ulem_dashuline { border-bottom:1px dashed black; \
                   }\n.ltx_ulem_dotuline  { border-bottom:1px dotted black; }\n.ltx_ulem_uwave     { \
                   border-bottom:3px groove black; } /*!?!!?!*/\n.ltx_ulem_sout      { \
                   text-decoration:line-through; }\n.ltx_ulem_xout      { text-decoration:line-through; } /*Should \
                   be multiple slashes! How??*/\n";

/// A file of a bundled name already on disk (OXIDIZED_DESIGN_DIVERGENCES #1165): an earlier release's copy is ours, so the
/// destination gets this binary's and a source folder apart from it keeps its file; any other bytes are the user's,
/// used as before and reported by one Info. For the page's own sheet, a sheet another one imports, and a script.
#[test]
fn a_bundled_name_already_on_disk_is_ours_or_the_users() {
  const MINE: &str = "/* MINE */ body{color:red}\n";
  const BLUE: &str = include_str!("../../../latexml_post/resources/CSS/LaTeXML-blue.css");
  const MATHJAX: &str =
    include_str!("../../../latexml_post/resources/javascript/LaTeXML-maybeMathjax.js");
  const SECTIONS: &str = "\\documentclass{article}\n\\begin{document}\n\\section{A}a\n\\section{B}b\n\\section{C}c\n\\end{document}\n";
  // (the bundled name, this binary's bytes, the options that make the page ask for it, further source files)
  type Subject<'a> = (&'a str, &'a str, &'a [&'a str], &'a [(&'a str, &'a str)]);
  let subjects: &[Subject] = &[
    ("LaTeXML.css", LATEXML_CSS, &[], &[]),
    (
      "LaTeXML.css",
      LATEXML_CSS,
      &["--split", "--splitat=section"],
      &[],
    ),
    ("LaTeXML-blue.css", BLUE, &["--css=my.css"], &[(
      "src/my.css",
      "@import \"LaTeXML-blue.css\";\n",
    )]),
    // (asked for by the page and imported as well: still one Info)
    ("ltx-article.css", ARTICLE_CSS, &["--css=my.css"], &[(
      "src/my.css",
      "@import \"ltx-article.css\";\n",
    )]),
    (
      "LaTeXML-maybeMathjax.js",
      MATHJAX,
      &["--javascript=LaTeXML-maybeMathjax.js"],
      &[],
    ),
  ];
  // (the layout, where the file is, its bytes, the working directory, the destination folder, the destination's bytes
  // afterwards (None: this binary's), Info lines)
  type Row<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    Option<&'a str>,
    usize,
  );
  let rows: &[Row] = &[
    ("a", "out", MINE, "cwd", "out", Some(MINE), 1),
    ("b", "out", OLD, "cwd", "out", None, 0),
    ("c", "src", OLD, "cwd", "src", None, 0),
    ("d", "src", OLD, "cwd", "out", None, 0),
    ("e", "src", MINE, "cwd", "out", Some(MINE), 1),
    ("f", "src", MINE, "cwd", "src", Some(MINE), 1),
    ("g", "out", OLD, "out", "out", None, 0),
    // Beyond the seven: an edit found from inside the destination, an old copy on `--path` under one of the user's,
    // and this binary's own copy beside the source.
    ("g-mine", "out", MINE, "out", "out", Some(MINE), 1),
    ("path", "path", OLD, "cwd", "out", None, 0),
    ("current", "src", "", "cwd", "out", None, 0),
  ];
  let binary = Path::new(env!("CARGO_BIN_EXE_latexml_oxide"));
  let mut failed = Vec::new();
  for (name, bundled, options, more) in subjects {
    for &(layout, at, bytes, cwd, dest, after, infos) in rows {
      let row = format!("{layout} {name} {options:?}");
      let bytes = if layout == "current" { *bundled } else { bytes };
      let file = format!("{at}/{name}");
      let tex = if options.contains(&"--split") {
        SECTIONS
      } else {
        HELLO
      };
      let layout = Layout::new(&[&[("src/d.tex", tex), (file.as_str(), bytes)], *more].concat());
      for folder in ["cwd", "out", "path"] {
        fs::create_dir_all(layout.at(folder)).unwrap();
      }
      let before: Vec<(PathBuf, Vec<u8>)> = ["src", "path"]
        .iter()
        .filter(|folder| **folder != dest)
        .flat_map(|folder| fs::read_dir(layout.at(folder)).unwrap())
        .map(|entry| entry.unwrap().path())
        .map(|path| (path.clone(), fs::read(&path).unwrap()))
        .collect();
      let own = [
        format!("--dest={}", layout.at(&format!("{dest}/d.html")).display()),
        format!("--path={}", layout.at("path").display()),
        layout.at("src/d.tex").to_string_lossy().into_owned(),
      ];
      let args = [&own.each_ref().map(String::as_str)[..], *options].concat();
      let log = layout.lines(binary, cwd, &args, &[
        "Info:resource:",
        "Warning:",
        "Error:",
        "Fatal:",
      ]);
      let told: Vec<&String> = log
        .iter()
        .filter(|line| line.starts_with("Info:"))
        .collect();
      if told.len() != infos || log.len() != infos || told.iter().any(|line| !line.contains(*name))
      {
        failed.push(format!("{row}: {infos} Info expected: {log:#?}"));
      }
      if layout.read(&format!("{dest}/{name}")).as_deref() != Some(after.unwrap_or(*bundled)) {
        failed.push(format!("{row}: the destination's {name}"));
      }
      // (a source folder that is not the destination is never written)
      for (path, bytes) in before {
        if fs::read(&path).ok().as_ref() != Some(&bytes) {
          failed.push(format!("{row}: {} was changed", path.display()));
        }
      }
    }
  }
  assert!(failed.is_empty(), "{failed:#?}");
}

/// A second run into the same folder writes no stylesheet again (its date stays). A symbolic link under a bundled name
/// in the destination is judged by its target: one to the user's sheet is kept with one Info; one to an earlier
/// release's copy, or to nothing, is replaced by this binary's file, its target untouched (OD #1165, OD #1183).
#[cfg(unix)]
#[test]
fn an_identical_copy_is_not_rewritten_and_a_link_is_judged_by_its_target() {
  const MINE: &str = "/* MINE */\n";
  let layout = Layout::new(&[
    ("src/d.tex", HELLO),
    ("out/keep/mine.css", MINE),
    ("away/old.css", OLD),
    ("away/mine.css", MINE),
  ]);
  let args = ["--dest=../out/d.html", "d.tex"];
  layout.converts("src", &args);
  let sheets = ["LaTeXML.css", "ltx-article.css"];
  let dates = |layout: &Layout| -> Vec<std::time::SystemTime> {
    sheets
      .iter()
      .map(|sheet| {
        fs::metadata(layout.at(&format!("out/{sheet}")))
          .unwrap()
          .modified()
          .unwrap()
      })
      .collect()
  };
  let first = dates(&layout);
  // (a file system with coarse dates would hide a rewrite)
  for sheet in sheets {
    let file = fs::File::options()
      .write(true)
      .open(layout.at(&format!("out/{sheet}")))
      .unwrap();
    file
      .set_modified(
        std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000),
      )
      .unwrap();
  }
  let aged = dates(&layout);
  assert_ne!(first, aged);
  layout.converts("src", &args);
  assert_eq!(dates(&layout), aged, "an identical sheet was written again");

  // (the link's target, whether the link stays, the sheet the page then gets, Info lines, what the Info says; the last
  // row is confined and may not read its target: replaced, and said)
  let binary = Path::new(env!("CARGO_BIN_EXE_latexml_oxide"));
  for (target, stays, sheet, infos, says) in [
    ("out/keep/mine.css", true, MINE, 1, "used as it is"),
    ("away/mine.css", true, MINE, 1, "used as it is"),
    ("away/old.css", false, LATEXML_CSS, 0, ""),
    ("away/nothing.css", false, LATEXML_CSS, 0, ""),
    ("away/mine.css", false, LATEXML_CSS, 1, "may not be read"),
  ] {
    let confined = ["--paranoid-input", args[0], args[1]];
    let args = if says == "may not be read" {
      &confined[..]
    } else {
      &args[..]
    };
    let link = layout.at("out/LaTeXML.css");
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(layout.at(target), &link).unwrap();
    let log = layout.lines(binary, "src", args, &[
      "Info:resource:",
      "Warning:",
      "Error:",
      "Fatal:",
    ]);
    assert_eq!(log.len(), infos, "{target}: {log:#?}");
    assert!(
      log
        .iter()
        .all(|line| line.starts_with("Info:resource:LaTeXML.css") && line.contains(says)),
      "{target}: {log:#?}"
    );
    let meta = fs::symlink_metadata(&link).unwrap();
    assert_eq!(meta.file_type().is_symlink(), stays, "{target}");
    assert_eq!(
      layout.read("out/LaTeXML.css").as_deref(),
      Some(sheet),
      "{target}"
    );
    assert_eq!(layout.read("out/keep/mine.css").as_deref(), Some(MINE));
    assert_eq!(layout.read("away/mine.css").as_deref(), Some(MINE));
    assert_eq!(layout.read("away/old.css").as_deref(), Some(OLD));
    assert!(!layout.at("away/nothing.css").exists(), "written through");
  }
}

/// A link under a bundled name that leads to a FIFO is replaced without being opened (a read would wait for a writer
/// for ever): the conversion ends within its own 60 s limit and the FIFO stays one (OD #1165).
#[cfg(unix)]
#[test]
fn a_link_to_a_fifo_is_replaced_and_not_read() {
  use std::os::unix::fs::FileTypeExt;
  let layout = Layout::new(&[("src/d.tex", HELLO), ("out/.keep", "")]);
  let pipe = layout.at("pipe");
  if !Command::new("mkfifo")
    .arg(&pipe)
    .status()
    .is_ok_and(|made| made.success())
  {
    eprintln!("Skip: no mkfifo");
    return;
  }
  let link = layout.at("out/LaTeXML.css");
  std::os::unix::fs::symlink(&pipe, &link).unwrap();
  let mut child = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["--dest=../out/d.html", "d.tex"])
    .current_dir(layout.at("src"))
    .stderr(std::process::Stdio::null())
    .spawn()
    .expect("spawn latexml_oxide");
  let started = std::time::Instant::now();
  let ended = loop {
    match child.try_wait().unwrap() {
      Some(status) => break Some(status),
      None if started.elapsed().as_secs() >= 60 => break None,
      None => std::thread::sleep(std::time::Duration::from_millis(100)),
    }
  };
  if ended.is_none() {
    child.kill().unwrap();
    child.wait().unwrap();
  }
  assert!(
    ended.is_some_and(|status| status.success()),
    "the conversion waited on the FIFO or failed: {ended:?}"
  );
  assert!(fs::symlink_metadata(&link).unwrap().is_file());
  assert_eq!(layout.read("out/LaTeXML.css").as_deref(), Some(LATEXML_CSS));
  assert!(fs::symlink_metadata(&pipe).unwrap().file_type().is_fifo());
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
