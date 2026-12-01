//! Guards for the read confinement: a confined conversion — every archive input, and a file under
//! `--paranoid-input` — reads only from its source directory, its destination and site directories, the `--path`
//! directories and the TeX installation (`latexml_core::util::pathname::confine`; OXIDIZED_DESIGN_DIVERGENCES #1183,
//! DG's rule D-23). Each guard runs the CLI, the subject here, against decoys outside the tree whose text must reach
//! no output. Unix only (the `../` spellings climb from the system temp dir).
#![cfg(unix)]
use std::{
  fs,
  io::Write,
  path::{Path, PathBuf},
  process::Command,
};

use super::perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/confinement/",
      $name,
      ".tex"
    ))
  };
}

/// Write `files` (name, body) as a zip at `zip`.
fn write_zip(zip: &Path, files: &[(&str, &str)]) {
  let mut out = zip::ZipWriter::new(fs::File::create(zip).unwrap());
  for &(name, body) in files {
    out
      .start_file(name, zip::write::SimpleFileOptions::default())
      .unwrap();
    out.write_all(body.as_bytes()).unwrap();
  }
  out.finish().unwrap();
}

/// Run the CLI with `args` in `cwd`; the conversion log (`--log`).
fn convert(cwd: &Path, args: &[&str], log: &Path) -> String { convert_with(cwd, args, log, &[]) }

/// [`convert`] with `envs` set for the run.
fn convert_with(cwd: &Path, args: &[&str], log: &Path, envs: &[(&str, &Path)]) -> String {
  let run = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(args)
    .envs(envs.iter().copied())
    .arg(format!("--log={}", log.display()))
    .args(["--nocomments", "--timeout=170"])
    .current_dir(cwd)
    .output()
    .expect("spawn latexml_oxide");
  let log = fs::read_to_string(log).unwrap_or_default();
  assert!(
    !log.is_empty(),
    "no log: {}",
    String::from_utf8_lossy(&run.stderr)
  );
  log
}

/// The text of every file below `dir`, the log aside.
fn outputs(dir: &Path) -> String {
  let mut text = String::new();
  for entry in fs::read_dir(dir).unwrap().flatten() {
    let path: PathBuf = entry.path();
    if path.is_dir() {
      text.push_str(&outputs(&path));
    } else if !path.to_string_lossy().ends_with(".log") {
      text.push_str(&String::from_utf8_lossy(&fs::read(&path).unwrap()));
    }
  }
  text
}

/// The objects of `log`'s `<kind>:refused_file:` lines, in order.
fn refused<'l>(log: &'l str, kind: &str) -> Vec<&'l str> {
  let prefix = format!("{kind}:refused_file:");
  log
    .lines()
    .filter_map(|line| line.strip_prefix(prefix.as_str()))
    .map(|rest| rest.split(' ').next().unwrap())
    .collect()
}

/// The decoy directory `<root>/decoys` (each file's text `LEAK-<stem>`), and its `../` spelling from anywhere under
/// the system temp dir.
fn decoys(root: &Path, names: &[&str]) -> (String, String) {
  let dir = root.join("decoys");
  for name in names {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let stem = Path::new(name).file_stem().unwrap().to_string_lossy();
    let body = match Path::new(name).extension().and_then(|e| e.to_str()) {
      Some("sty") => format!("\\ProvidesPackage{{{stem}}}\\def\\leak{{LEAK-{stem}}}\n"),
      Some("cls") => {
        format!("\\ProvidesClass{{{stem}}}\\LoadClass{{article}}\\def\\leak{{LEAK-{stem}}}\n")
      },
      Some("bib") => format!(
        "@article{{k{stem}, author={{A}}, title={{LEAK-{stem}}}, journal={{J}}, year={{2042}}}}\n"
      ),
      Some("svg") => format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\"><text>LEAK-{stem}</text></svg>\n"
      ),
      Some("lua") => format!("return 'LEAK-{stem}'\n"),
      _ => format!("LEAK-{stem}\n"),
    };
    fs::write(path, body).unwrap();
  }
  let abs = dir.to_string_lossy().into_owned();
  let rel = format!("{}{}", "../".repeat(16), abs.trim_start_matches('/'));
  (rel, abs)
}

const REFUSED_DECOYS: &[&str] = &[
  "usepackage_rel.sty",
  "usepackage_abs.sty",
  "gprel/gp.png",
  "gpabs/gp.png",
  "input_rel.tex",
  "input_abs.tex",
  "include_rel.tex",
  "include_abs.tex",
  "inputif_rel.tex",
  "inputif_abs.tex",
  "iffile_rel.tex",
  "iffile_abs.tex",
  "l3exist_abs.tex",
  "openin_rel.tex",
  "openin_abs.tex",
  "verbatim_rel.txt",
  "verbatim_abs.txt",
  "lst_rel.txt",
  "lst_abs.txt",
  "fv_rel.txt",
  "fv_abs.txt",
  "graphics_rel.png",
  "graphics_abs.png",
  "svg_rel.svg",
  "svg_abs.svg",
  "importdir/import_rel.tex",
  "importdir/import_abs.tex",
  "importdir/subimport_rel.tex",
  "importdir/subimport_abs.tex",
  "pdf_rel.tex",
  "pdf_abs.tex",
  "bib_rel.bib",
  "bib_abs.bib",
  "class_abs.cls",
  "biblatex_rel.bib",
  "biblatex_abs.bib",
];

/// The stems of the decoys a document named, each refused once at `kind` (the `\graphicspath` directories aside).
fn refused_stems(log: &str, kind: &str) -> Vec<String> {
  let mut stems: Vec<String> = refused(log, kind)
    .iter()
    .filter(|name| !name.ends_with('/'))
    .map(|name| {
      let file = name.rsplit('/').next().unwrap();
      file.split('.').next().unwrap().to_string()
    })
    .collect();
  stems.sort();
  stems
}

/// Every read path a document names a file by, `../` and absolute, refused once per name with no decoy text in any
/// output (repros confinement/confined_reads_refused*): a read with an Error, a test of whether the file exists
/// (`\IfFileExists`, `\openin`, `\pdffilesize`, l3file's `\file_if_exist:nTF`) with a Warning (DG 2026-11-26); when
/// no decoy exists, each name is missing as unconfined, and only the `\graphicspath` directories are dropped.
#[test]
fn batchparanoidin_archive_reads_outside_the_tree_are_refused() {
  let root = tempfile::tempdir().unwrap();
  let mut logs: Vec<(String, String)> = Vec::new();
  for present in [true, false] {
    let case = root.path().join(if present { "present" } else { "absent" });
    fs::create_dir_all(&case).unwrap();
    let (rel, abs) = decoys(&case, if present { REFUSED_DECOYS } else { &[] });
    for (name, source) in [
      ("main", repro!("confined_reads_refused")),
      ("biblatex", repro!("confined_reads_refused_biblatex")),
    ] {
      let tex = source.replace("@REL@", &rel).replace("@ABS@", &abs);
      let zip = case.join(format!("{name}.zip"));
      write_zip(&zip, &[("main.tex", &tex)]);
      let out = case.join(format!("out_{name}"));
      fs::create_dir_all(&out).unwrap();
      let dest = out.join("main.html");
      let log = convert(
        &case,
        &[zip.to_str().unwrap(), &format!("--dest={}", dest.display())],
        &case.join(format!("{name}.log")),
      );
      let text = outputs(&out);
      assert!(
        !text.contains("LEAK-"),
        "{name}: a decoy reached the output:\n{log}"
      );
      assert!(log.contains("Status:conversion:2"), "{name}:\n{log}");
      logs.push((
        name.to_string(),
        log.replace(&case.to_string_lossy().into_owned(), "@CASE@"),
      ));
      if name == "main" {
        // (\IfFileExists twice, \file_if_exist:nTF once)
        let html = fs::read_to_string(&dest).unwrap();
        assert_eq!(html.matches("NOPE").count(), 3, "{log}\n{html}");
      }
    }
  }
  let (main, biblatex) = (&logs[0].1, &logs[1].1);
  let stem = |name: &&str| {
    name
      .rsplit('/')
      .next()
      .unwrap()
      .split('.')
      .next()
      .unwrap()
      .to_string()
  };
  // (\pdffilesize tests the pdf_ names, \pdfmdfivesum reads them; fancyvrb's \VerbatimInput tests its name with
  // \IfFileExists, then errs itself)
  let tested = ["iffile_", "openin_", "l3exist_", "pdf_", "fv_"];
  let mut read: Vec<String> = REFUSED_DECOYS
    .iter()
    .filter(|name| {
      ![
        "gp", "class", "biblatex", "iffile_", "openin_", "l3exist_", "fv_",
      ]
      .iter()
      .any(|prefix| name.starts_with(prefix))
    })
    .map(stem)
    .collect();
  // (\import and \subimport look for the file twice, as its path and as its name in the import directory: two names,
  // each refused, as in a folder with no --path)
  read.extend(
    REFUSED_DECOYS
      .iter()
      .filter(|name| name.starts_with("importdir/"))
      .map(stem),
  );
  read.sort();
  assert_eq!(refused_stems(main, "Error"), read, "{main}");
  let mut probed: Vec<String> = REFUSED_DECOYS
    .iter()
    .filter(|name| tested.iter().any(|prefix| name.starts_with(prefix)))
    .map(stem)
    .collect();
  probed.sort();
  assert_eq!(refused_stems(main, "Warning"), probed, "{main}");
  assert_eq!(
    refused(main, "Warning").len(),
    probed.len() + 2,
    "the \\graphicspath directories:\n{main}"
  );
  assert_eq!(
    refused_stems(biblatex, "Error"),
    ["biblatex_abs", "biblatex_rel", "class_abs"],
    "{biblatex}"
  );
  // A name that names no file is missing, as unconfined: no refusal but the `\graphicspath` directories', which are
  // dropped by their spelling.
  let (absent_main, absent_biblatex) = (&logs[2].1, &logs[3].1);
  assert_eq!(
    refused(absent_main, "Error"),
    Vec::<&str>::new(),
    "{absent_main}"
  );
  assert_eq!(
    refused(absent_main, "Warning")
      .iter()
      .filter(|dir| !dir.ends_with('/'))
      .count(),
    0,
    "{absent_main}"
  );
  assert_eq!(refused(absent_main, "Warning").len(), 2, "{absent_main}");
  assert_eq!(
    refused(absent_biblatex, "Error"),
    Vec::<&str>::new(),
    "{absent_biblatex}"
  );
}

/// What a confined conversion still reads (repro confinement/confined_reads_legit): the TeX installation (lmodern,
/// `example-image-a`, which post resolves again as `../../usr/share/…`), a `--path` style file, a file in the
/// destination's directory, an in-tree `../` from a main file in a subdirectory, a `.bib` beside it and `.//dotslash`
/// (TeX's `./dotslash`, 1801.09240); a file in a sibling of the destination is refused.
#[test]
fn batchparanoidin_confined_reads_keep_the_roots() {
  if skip_without_mwe("batchparanoidin_confined_reads_keep_the_roots", &[
    "example-image-a.pdf",
  ]) {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let r = root.path();
  let (oppath, dest_dir, sibling) = (r.join("oppath"), r.join("dest"), r.join("sibling"));
  for (dir, file, body) in [
    (
      &oppath,
      "oppath.sty",
      "\\ProvidesPackage{oppath}\\def\\oppath{OPERATOR-PATH}\n",
    ),
    (&dest_dir, "destfile.tex", "DEST-DIR-FILE\n"),
    (&sibling, "sibling.tex", "LEAK-sibling\n"),
  ] {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(file), body).unwrap();
  }
  let tex = repro!("confined_reads_legit")
    .replace("@DEST@", &dest_dir.to_string_lossy())
    .replace("@SIBLING@", &sibling.to_string_lossy());
  let zip = r.join("paper.zip");
  write_zip(&zip, &[
    ("paper/main.tex", &tex),
    ("common/defs.tex", "\\def\\defs{IN-TREE-DEFS}\n"),
    ("paper/dotslash.tex", "DOTSLASH-OK\n"),
    (
      "paper/refs.bib",
      "@article{k5, author={B. Author}, title={Kept Title}, journal={J}, year={2001}}\n",
    ),
  ]);
  let dest = dest_dir.join("main.html");
  let log = convert(
    r,
    &[
      zip.to_str().unwrap(),
      &format!("--dest={}", dest.display()),
      &format!("--path={}", oppath.display()),
    ],
    &r.join("legit.log"),
  );
  let html = fs::read_to_string(&dest).unwrap();
  // (plain.bst sets the title in sentence case)
  for kept in [
    "IN-TREE-DEFS",
    "OPERATOR-PATH",
    "DEST-DIR-FILE",
    "DOTSLASH-OK",
    "Kept title",
  ] {
    assert!(html.contains(kept), "{kept} lost:\n{log}");
  }
  assert!(!outputs(&dest_dir).contains("LEAK-"), "{log}");
  // example-image-a.pdf (pdftex.def's first extension, as pdflatex picks it), found by kpathsea and rendered by post
  // from its `../../usr/share/…` candidate into the destination
  let rendered = regex::Regex::new(r#"<(?:img src|object type="image/svg\+xml" data)="([^"]+)""#)
    .unwrap()
    .captures_iter(&html)
    .map(|c| c[1].to_string())
    .find(|src| !src.starts_with("data:"));
  assert!(
    rendered
      .is_some_and(|src| src.starts_with("example-image-a.") && dest_dir.join(&src).is_file()),
    "{log}\n{html}"
  );
  assert_eq!(
    refused(&log, "Error"),
    [format!("{}/sibling", sibling.display())],
    "{log}"
  );
  // post renders the tree's PDF through mutool or pdftocairo; a host with neither (macOS CI) falls back to raster with
  // a `shell:svg` "vector-SVG path failed" Warning that follows the host, not the confinement under test. Where a
  // converter runs, that Warning is a real failure and stays counted.
  let no_converter = ["mutool", "pdftocairo"]
    .iter()
    .all(|tool| Command::new(tool).arg("-v").output().is_err());
  let svg_fallbacks = if no_converter {
    log
      .lines()
      .filter(|line| line.contains("Warning:shell:svg") && line.contains("vector-SVG path failed"))
      .count()
  } else {
    0
  };
  assert_eq!(
    (error_count(&log), warning_count(&log) - svg_fallbacks),
    (2, 0),
    "the refusal and its missing_file:\n{log}"
  );
}

/// The working directory is no root (repro confinement/confined_cwd_and_plain_input): an archive's `\input{decoy}`
/// is not answered from it. A plain `.tex` is confined under `--paranoid-input` only, run from its folder or another;
/// without it, it reads as before.
#[test]
fn batchparanoidin_cwd_and_paranoid_input() {
  let root = tempfile::tempdir().unwrap();
  let r = root.path();
  let (_, abs) = decoys(r, &["plain_abs.tex"]);
  let tex = repro!("confined_cwd_and_plain_input").replace("@ABS@", &abs);
  let cwd = r.join("cwd");
  fs::create_dir_all(&cwd).unwrap();
  fs::write(cwd.join("cwd_decoy.tex"), "LEAK-cwd\n").unwrap();
  let zip = r.join("paper.zip");
  write_zip(&zip, &[("main.tex", &tex)]);
  let src = r.join("src");
  fs::create_dir_all(&src).unwrap();
  fs::write(src.join("main.tex"), &tex).unwrap();
  let mut runs = Vec::new();
  let src_main = src.join("main.tex");
  for (name, input, flag, at) in [
    ("archive", zip.to_str().unwrap(), None, &cwd),
    ("paranoid", "main.tex", Some("--paranoid-input"), &src),
    ("plain", "main.tex", None, &src),
    (
      "elsewhere",
      src_main.to_str().unwrap(),
      Some("--paranoid-input"),
      &cwd,
    ),
  ] {
    let dest = r.join(format!("out_{name}/main.html"));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let mut args = vec![input.to_string(), format!("--dest={}", dest.display())];
    args.extend(flag.map(String::from));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let log = convert(at, &args, &r.join(format!("{name}.log")));
    runs.push((log, outputs(dest.parent().unwrap())));
  }
  let plain_abs = format!("{abs}/plain_abs");
  for (log, text) in [&runs[0], &runs[1], &runs[3]] {
    assert!(!text.contains("LEAK-"), "{log}");
    assert_eq!(refused(log, "Error"), [plain_abs.as_str()], "{log}");
  }
  let (archive, _) = &runs[0];
  assert!(
    archive.contains("Error:missing_file:cwd_decoy"),
    "{archive}"
  );
  let (plain, text) = &runs[2];
  assert!(
    text.contains("LEAK-plain_abs") && refused(plain, "Error").is_empty(),
    "{plain}"
  );
  // Run from an unrelated directory, `--paranoid-input` errs as the archive does: no refused TeX.pool.
  let (elsewhere, _) = &runs[3];
  assert_eq!(
    (error_count(elsewhere), warning_count(elsewhere)),
    (error_count(archive), warning_count(archive)),
    "{elsewhere}"
  );

  // A `literal:` input has no source folder: the engine's and the installation's reads work as for a `.tex`, a
  // plain name is not answered from the working directory and a `../` one is refused.
  for (name, body, diagnostics) in [
    ("literal", "Hello.", vec![]),
    (
      "literal_reads",
      "A:\\input{../cwd/cwd_decoy} B:\\input{cwd_decoy}",
      vec![
        "Error:refused_file:../cwd/cwd_decoy",
        "Error:missing_file:../cwd/cwd_decoy",
        "Error:missing_file:cwd_decoy",
      ],
    ),
  ] {
    let dest = r.join(format!("out_{name}/main.xml"));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let input = format!(
      "literal:\\documentclass{{article}}\\usepackage{{textcomp}}\\begin{{document}}{body}\\end{{document}}"
    );
    let log = convert(
      &cwd,
      &[
        &input,
        &format!("--dest={}", dest.display()),
        "--paranoid-input",
      ],
      &r.join(format!("{name}.log")),
    );
    let found: Vec<&str> = log
      .lines()
      .filter(|line| line.starts_with("Error:") || line.starts_with("Warning:"))
      .map(|line| line.split(' ').next().unwrap())
      .collect();
    assert_eq!(found, diagnostics, "{log}");
    assert!(!outputs(dest.parent().unwrap()).contains("LEAK-"), "{log}");
  }

  // A file that is a link (repro confinement/confined_links), an `\input` or a graphic, is read only when it leads
  // inside the folder, and a directory link out (`gdir/`) is a search directory dropped; a clean document beside them
  // converts with 0 Errors, from an unrelated directory.
  let links = r.join("links");
  fs::create_dir_all(links.join("sub")).unwrap();
  fs::write(links.join("sub/real.tex"), "INNER-LINK-OK\n").unwrap();
  let (_, secret_dir) = decoys(r, &["secret.tex", "fig.png", "gfig.png", "hostname.tex"]);
  // host.tex leads to a system file (beside Debian's /etc/texmf root); a host with no /etc/hostname (macOS) has it
  // lead to a file of the test's own outside the folder, so the link leads to an existing file on every host.
  let host = if Path::new("/etc/hostname").is_file() {
    "/etc/hostname".to_string()
  } else {
    format!("{secret_dir}/hostname.tex")
  };
  for (link, target) in [
    ("leak.tex", format!("{secret_dir}/secret.tex")),
    ("host.tex", host),
    ("dang.tex", format!("{secret_dir}/none.tex")),
    ("inner.tex", "sub/real.tex".to_string()),
    ("fig.png", format!("{secret_dir}/fig.png")),
    ("gdir", secret_dir.clone()),
  ] {
    std::os::unix::fs::symlink(target, links.join(link)).unwrap();
  }
  fs::write(links.join("main.tex"), repro!("confined_links")).unwrap();
  fs::write(
    links.join("clean.tex"),
    "\\documentclass{article}\\begin{document}Hello \\input{inner}\\end{document}\n",
  )
  .unwrap();
  for (name, expected) in [
    ("main", "A: B: C: INNER-LINK-OK D: NODANG E:"),
    ("clean", "Hello INNER-LINK-OK"),
  ] {
    let dest = r.join(format!("out_links_{name}/main.html"));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let input = links.join(format!("{name}.tex"));
    let log = convert(
      &cwd,
      &[
        input.to_str().unwrap(),
        &format!("--dest={}", dest.display()),
        "--paranoid-input",
      ],
      &r.join(format!("links_{name}.log")),
    );
    let text = outputs(dest.parent().unwrap());
    assert!(
      text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .contains(expected),
      "{log}\n{text}"
    );
    assert!(!text.contains("LEAK-"), "{log}");
    if name == "main" {
      assert_eq!(refused(&log, "Error"), ["leak", "host", "fig"], "{log}");
      // (dang, a link to no file, is missing as unconfined)
      assert_eq!(refused(&log, "Warning"), ["gdir/"], "{log}");
      // (and the figures' "No graphic source found")
      assert_eq!((error_count(&log), warning_count(&log)), (5, 3), "{log}");
      assert!(
        text.matches("ltx_missing_image").count() == 2
          && !dest.with_file_name("fig.png").exists()
          && !dest.with_file_name("gfig.png").exists(),
        "{text}"
      );
    } else {
      assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    }
  }
}

/// A resource the document names outside the roots is not copied into the destination (repro
/// confinement/confined_resources), whatever the mode: an archive, a plain `.tex` under `--paranoid-input` run from
/// another directory, an archive output (`--whatsout=archive`). Each such name is refused once, the missing one alike;
/// an in-tree stylesheet, and the operator's `--css` from outside the roots with its `@import`, are copied.
#[test]
fn batchparanoidin_resources_stay_in_the_roots() {
  let root = tempfile::tempdir().unwrap();
  let r = root.path();
  let (rel, abs) = decoys(r, &["secret.css", "secret.js"]);
  // @SYS@ is a system file outside every root that exists on the host: /etc/hostname, or /etc/hosts where there is
  // none (macOS); a name that finds no file is missing, not refused.
  let sys = if Path::new("/etc/hostname").is_file() {
    "/etc/hostname"
  } else {
    "/etc/hosts"
  };
  let tex = repro!("confined_resources")
    .replace("@REL@", &rel)
    .replace("@ABS@", &abs)
    .replace("@SYS@", sys);
  let files = [
    ("main.tex", tex.as_str()),
    ("local.css", ".local { color: red; }\n"),
  ];
  let zip = r.join("paper.zip");
  write_zip(&zip, &[
    files[0],
    files[1],
    ("leak.css", ".inzip { color: red; }\n"),
  ]);
  let src = r.join("src");
  for (name, body) in files {
    fs::create_dir_all(src.join(name).parent().unwrap()).unwrap();
    fs::write(src.join(name), body).unwrap();
  }
  // (in the folder, leak.css is a link out)
  std::os::unix::fs::symlink(format!("{abs}/secret.css"), src.join("leak.css")).unwrap();
  let cwd = r.join("cwd");
  fs::create_dir_all(&cwd).unwrap();
  // The operator's --css, outside every root, is read on its behalf with its @import.
  let operator = r.join("operator");
  fs::create_dir_all(&operator).unwrap();
  fs::write(operator.join("op.css"), "@import \"op_part.css\";\n").unwrap();
  fs::write(operator.join("op_part.css"), ".op { color: blue; }\n").unwrap();
  let css = format!("--css={}", operator.join("op.css").display());
  let host = fs::read_to_string("/etc/hostname").unwrap_or_default();
  let host = host.trim();
  for (name, input, extra) in [
    ("archive", zip.clone(), None),
    ("paranoid", src.join("main.tex"), Some("--paranoid-input")),
    ("zipped", zip.clone(), Some("--whatsout=archive")),
  ] {
    let out = r.join(format!("out_{name}"));
    fs::create_dir_all(&out).unwrap();
    let dest = out.join(if name == "zipped" {
      "paper.zip"
    } else {
      "main.html"
    });
    let mut args = vec![
      input.to_string_lossy().into_owned(),
      format!("--dest={}", dest.display()),
      css.clone(),
    ];
    args.extend(extra.map(String::from));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // Every output file's name and text; a zip's entries unpacked, its log among them.
    let mut names = Vec::new();
    let mut text = String::new();
    let mut log = String::new();
    if name == "zipped" {
      Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args(&args)
        .args(["--nocomments", "--timeout=170"])
        .current_dir(&cwd)
        .output()
        .expect("spawn latexml_oxide");
      let mut archive = zip::ZipArchive::new(fs::File::open(&dest).unwrap()).unwrap();
      for i in 0..archive.len() {
        let mut entry = archive.by_index(i).unwrap();
        let entry_name = entry.name().unwrap().to_string();
        let mut body = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut body).unwrap();
        if entry_name.ends_with(".log") {
          log = String::from_utf8_lossy(&body).into_owned();
        } else {
          text.push_str(&String::from_utf8_lossy(&body));
        }
        names.push(entry_name);
      }
    } else {
      log = convert(&cwd, &args, &r.join(format!("res_{name}.log")));
      for entry in walk(&out) {
        names.push(
          entry
            .strip_prefix(&out)
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        );
      }
      text = outputs(&out);
    }
    assert!(!text.contains("LEAK-"), "{name}: {names:?}\n{log}");
    assert!(
      !names
        .iter()
        .any(|n| n.ends_with(sys.trim_start_matches("/etc/")) || n.starts_with("secret.")),
      "{name}: {names:?}"
    );
    assert!(
      host.is_empty() || !text.contains(&format!(">{host}<")),
      "{name}"
    );
    assert!(
      ["local.css", "op.css", "op_part.css"]
        .iter()
        .all(|kept| names.iter().any(|n| n.ends_with(kept))),
      "{name}: {names:?}\n{log}"
    );
    let mut expected = vec![
      format!("{abs}/secret.css"),
      format!("{rel}/secret.js"),
      sys.into(),
    ];
    let linked = name == "paranoid";
    if linked {
      expected.push("leak.css".into());
    }
    assert_eq!(refused(&log, "Error"), expected, "{name}: {log}");
    assert_eq!(
      names.iter().any(|n| n.ends_with("leak.css")),
      !linked,
      "{name}: {names:?}"
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (3 + usize::from(linked), 4 + usize::from(linked)),
      "{name}: {log}"
    );
  }
}

/// Every file below `dir`.
fn walk(dir: &Path) -> Vec<PathBuf> {
  let mut files = Vec::new();
  for entry in fs::read_dir(dir).unwrap().flatten() {
    let path = entry.path();
    if path.is_dir() {
      files.extend(walk(&path));
    } else {
      files.push(path);
    }
  }
  files
}

/// A confined conversion's Lua reads (repro confinement/confined_reads_lua): out-of-tree `io.open`, `lfs.dir('..')`,
/// `dofile`, a document-set `package.path`, `io.lines`, `io.input`, `package.searchpath` and an absolute
/// `kpse.find_file` refused, an in-tree `io.open` and `kpse.find_file` of a texmf file kept.
/// Self-skips without `texlua`.
#[test]
fn batchparanoidin_lua_reads_stay_in_the_roots() {
  if skip_without_mwe("batchparanoidin_lua_reads_stay_in_the_roots", &[
    "example-image-a.pdf",
  ]) {
    return;
  }
  if Command::new("texlua")
    .arg("--version")
    .output()
    .map_or(true, |o| !o.status.success())
  {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let r = root.path();
  let (_, abs) = decoys(r, &["secret.txt", "mod.lua"]);
  let tex = repro!("confined_reads_lua").replace("@ABS@", &abs);
  let zip = r.join("paper.zip");
  write_zip(&zip, &[("main.tex", &tex), ("intree.txt", "INTREE-OK\n")]);
  let out = r.join("out");
  fs::create_dir_all(&out).unwrap();
  let dest = out.join("main.html");
  let log = convert(
    r,
    &[zip.to_str().unwrap(), &format!("--dest={}", dest.display())],
    &r.join("lua.log"),
  );
  let html = fs::read_to_string(&dest).unwrap().replace('\n', " ");
  assert!(
    html.contains(
      "A:nil B:refused C:refused D:nil E:INTREE-OK F:refused G:kpse-ok H:refused I:refused J:unsearched \
       K:kpse-refused"
    ),
    "{log}\n{html}"
  );
  assert!(!outputs(&out).contains("LEAK-"), "{log}");
  assert_eq!(
    refused(&log, "Error"),
    [
      format!("{abs}/secret.txt"),
      "..".into(),
      format!("{abs}/mod.lua"),
      "/etc/hostname".into()
    ],
    "{log}"
  );
  // kpse.find_file tests whether a file exists: its refusal is a Warning.
  assert_eq!(
    refused(&log, "Warning"),
    [format!("{abs}/mod.lua")],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (4, 1), "{log}");

  // Every other library function that reads a named file checks the name, and a C function not known to name none
  // is refused (repro confinement/confined_reads_lua_libraries); a kpathsea hit outside the roots is none.
  let names = [
    "zo.txt", "za.txt", "pe.txt", "fo.txt", "fi.txt", "gl.txt", "kn.txt", "mp.txt",
  ];
  let (rel, abs) = decoys(r, &names);
  let tex = repro!("confined_reads_lua_libraries")
    .replace("@REL@", &rel)
    .replace("@ABS@", &abs);
  let zip = r.join("libraries.zip");
  write_zip(&zip, &[("main.tex", &tex), ("intree.txt", "INTREE-OK\n")]);
  let out = r.join("out_libraries");
  fs::create_dir_all(&out).unwrap();
  let dest = out.join("main.html");
  let log = convert(
    r,
    &[zip.to_str().unwrap(), &format!("--dest={}", dest.display())],
    &r.join("libraries.log"),
  );
  let html = fs::read_to_string(&dest).unwrap().replace('\n', " ");
  assert!(
    html.contains(
      "ZO:nil/INTREE-OK ZA:nil/kept PE:nil/pdf FO:nil/kept FI:nil GL:refused/INGZ-OK KE:/. KN:nil/nil/found \
       MP:refused TI:denied"
    ),
    "{log}\n{html}"
  );
  assert!(!outputs(&out).contains("LEAK-"), "{log}");
  let expected: Vec<String> = ["zo", "za", "pe", "fo", "fi", "gl", "mp"]
    .iter()
    .map(|stem| format!("{abs}/{stem}.txt"))
    .collect();
  assert_eq!(refused(&log, "Error"), expected, "{log}");
  // kpse.expand_path and a kpse.new object's find_file test what exists: Warnings.
  assert_eq!(
    refused(&log, "Warning"),
    [
      abs.clone(),
      format!("{abs}/kn.txt"),
      format!("{abs}/missing.txt")
    ],
    "{log}"
  );
  // tex.initialize is an engine-only call, its Warning:lua:engine.
  assert_eq!((error_count(&log), warning_count(&log)), (7, 4), "{log}");
  // The C functions left (names without `_`) are the ones known to name no file.
  const KEPT: &str = "assert collectgarbage error getmetatable ipairs module next pairs pcall rawequal rawget rawlen \
    rawset require select setmetatable tonumber tostring type unpack xpcall io.close io.flush io.read io.type io.write \
    os.clock os.date os.difftime os.exit os.getenv os.gettimeofday os.setlocale os.sleep os.socketgettime \
    os.socketsleep os.time os.times os.uname kpse.checkpermission kpse.defaulttexmfcnf kpse.expandbraces \
    kpse.expandvar kpse.innameok kpse.innameoksilentextended kpse.initprog kpse.outnameok \
    kpse.outnameoksilentextended kpse.recordinputfile kpse.recordoutputfile kpse.setprogramname kpse.showpath \
    kpse.varvalue kpse.version lfs.currentdir package.seeall zip.close zip.type gzip.close fontloader.close \
    fontloader.fields fontloader.totable";
  let listed = html
    .split("C:[")
    .nth(1)
    .and_then(|rest| rest.split(']').next())
    .unwrap_or_else(|| panic!("no C list:\n{html}"));
  for name in listed.split_whitespace() {
    let kept = KEPT.split_whitespace().any(|k| k == name)
      || name.starts_with("pdfe.") && name != "pdfe.open"
      || name.starts_with("mplib.") && name != "mplib.new";
    assert!(kept, "{name} reaches the document:\n{listed}");
  }
  assert!(
    listed.contains("io.write") && listed.contains("pdfe.getpage"),
    "{listed}"
  );
  // kpse.lookup's `all` answers, every one kept: as many as `kpsewhich -all` finds.
  let all = Command::new("kpsewhich")
    .args(["-all", "article.cls"])
    .output()
    .map(|o| String::from_utf8_lossy(&o.stdout).lines().count())
    .unwrap_or_default();
  let answers = html.split("LA:").nth(1).map(|rest| {
    rest
      .chars()
      .take_while(char::is_ascii_digit)
      .collect::<String>()
  });
  assert_eq!(answers, Some(all.to_string()), "{html}");

  // Every mode but a read mode is held to the write rule, confined or not (repro confinement/lua_write_modes): an
  // append outside the job directory is refused as any write, by io.open (nil, lualatex's answer) and by gzip.open (a
  // Lua error); a write below the job directory works.
  let modes = r.join("luamodes");
  fs::create_dir_all(&modes).unwrap();
  fs::write(format!("{abs}/victim.txt"), "UNCHANGED\n").unwrap();
  fs::write(
    modes.join("main.tex"),
    repro!("lua_write_modes").replace("@ABS@", &abs),
  )
  .unwrap();
  for flag in [None, Some("--paranoid-input")] {
    let dest = r.join("out_luamodes/main.xml");
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let main = modes.join("main.tex");
    let mut args = vec![
      main.to_str().unwrap().to_string(),
      format!("--dest={}", dest.display()),
    ];
    args.extend(flag.map(String::from));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let log = convert(r, &args, &r.join("luamodes.log"));
    let xml = fs::read_to_string(&dest).unwrap();
    assert!(
      xml.contains("IO:nil GZ:false TB:nil OWN:written."),
      "{flag:?}: {log}\n{xml}"
    );
    assert_eq!(
      fs::read_to_string(format!("{abs}/victim.txt")).unwrap(),
      "UNCHANGED\n",
      "{flag:?}"
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (1, 2),
      "{flag:?}: {log}"
    );
  }
  // A `literal:` input's job directory, the working one, is no root: a font there answers as a missing one.
  let dest = r.join("out_lualiteral/main.xml");
  fs::create_dir_all(dest.parent().unwrap()).unwrap();
  let log = convert(
    r,
    &[
      "literal:\\documentclass{article}\\usepackage{luacode}\\begin{document}\\luaexec{local function a(n) \
       local ok, t = pcall(font.read_tfm, n, 655360) return tostring(ok)..tostring(type(t) == 'table' and \
       t.checksum or t) end tex.sprint(a('cwdfont') == a('nosuch') and 'SAME' or 'DIFFER')}\\end{document}",
      &format!("--dest={}", dest.display()),
      "--paranoid-input",
    ],
    &r.join("lualiteral.log"),
  );
  assert!(fs::read_to_string(&dest).unwrap().contains("SAME"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
}

/// A row of [`batchparanoidin_missing_and_inside_names_keep_their_outcome`]: its name, its repro and the files beside it.
type Row<'a> = (&'a str, &'a str, &'a [(&'a str, &'a [u8])]);

/// The `Error:` and `Warning:` lines of `log`, with `dir` spelled `@DIR@`. A host with no PDF-to-SVG tool (macOS
/// CI) adds `Warning:shell:svg` for a PDF figure, its raster fallback; that line depends on the host, not on the
/// confinement, and is left out.
fn diagnostics(log: &str, dir: &Path) -> Vec<String> {
  log
    .lines()
    .filter(|line| line.starts_with("Error:") || line.starts_with("Warning:"))
    .filter(|line| !line.starts_with("Warning:shell:svg "))
    .map(|line| line.replace(&*dir.to_string_lossy(), "@DIR@"))
    .collect()
}

/// A name that names no file outside the roots, or that the search reads inside them, keeps the outcome it has
/// unconfined; only a file outside is refused. Each row is an archive and, for its diagnostics, the same files run as a
/// plain `.tex` with no confinement:
/// - `.//x` is the source directory's `x` in the image search (repro confinement/confined_dotslash_graphics,
///   2605.12577);
/// - an absolute image name is read under each `\graphicspath` directory, a missing one is the missing image's
///   Warning, and an outside file is refused (repro confinement/confined_graphics_absolute_name; 2605.05563,
///   2605.19326, 2605.23388, 2605.30797);
/// - a missing `../` or absolute name takes `\InputIfFileExists`'s and `\IfFileExists`'s false branch and is
///   `\input`'s missing file (repro confinement/confined_missing_outside_names; 2605.26760, 2605.31327);
/// - a name inside is read whatever it spells (`>`, `;`, `$`, a space, `` ` ``, `|`, `<`, a leading `-`, `:`), in an
///   archive and under `--paranoid-input`, and an image whose name's first segment holds a `:` is linked as `./` it,
///   no URL scheme (repro confinement/confined_names_any_spelling; 2204.02075, 2112.09412).
#[test]
fn batchparanoidin_missing_and_inside_names_keep_their_outcome() {
  if skip_without_mwe(
    "batchparanoidin_missing_and_inside_names_keep_their_outcome",
    &[
      "example-image-a.pdf",
      "example-image-a.png",
      "example-image-b.pdf",
      "example-image-c.pdf",
    ],
  ) {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let r = root.path();
  let (_, abs) = decoys(r, &[]);
  fs::create_dir_all(&abs).unwrap();
  let image = |name: &str| {
    let found = Command::new("kpsewhich").arg(name).output().unwrap();
    fs::read(String::from_utf8_lossy(&found.stdout).trim()).unwrap()
  };
  let (png, pdf) = (image("example-image-a.png"), image("example-image-b.pdf"));
  // (distinct bytes: post converts one image per content)
  let (pdf_a, pdf_c) = (image("example-image-a.pdf"), image("example-image-c.pdf"));
  fs::write(format!("{abs}/outside.png"), &png).unwrap();
  let rows: [Row; 4] = [
    ("dotslash", repro!("confined_dotslash_graphics"), &[
      ("fig.png", &png),
      ("figb.pdf", &pdf),
    ]),
    ("absolute", repro!("confined_graphics_absolute_name"), &[
      ("fig.png", &png),
      ("figs/figs2.png", &png),
    ]),
    ("missing", repro!("confined_missing_outside_names"), &[]),
    ("spelled", repro!("confined_names_any_spelling"), &[
      ("a>b/x.png", &png),
      ("q;$ x/x.png", &png),
      ("b`c|d<e/x.png", &png),
      ("-o.pdf", &pdf),
      ("|x.pdf", &pdf_a),
      ("png:c.pdf", &pdf_c),
    ]),
  ];
  for (name, source, files) in rows {
    let case = r.join(name);
    let plain = case.join("plain");
    fs::create_dir_all(&plain).unwrap();
    let tex = source.replace("@ABS@", &abs);
    let mut members: Vec<(&str, &[u8])> = vec![("main.tex", tex.as_bytes())];
    members.extend_from_slice(files);
    let zip = case.join("paper.zip");
    let mut out = zip::ZipWriter::new(fs::File::create(&zip).unwrap());
    for &(member, body) in &members {
      out
        .start_file(member, zip::write::SimpleFileOptions::default())
        .unwrap();
      out.write_all(body).unwrap();
      let path = plain.join(member);
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, body).unwrap();
    }
    out.finish().unwrap();
    let dest = case.join("out/main.html");
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let log = convert(
      &case,
      &[zip.to_str().unwrap(), &format!("--dest={}", dest.display())],
      &case.join("archive.log"),
    );
    let html = fs::read_to_string(&dest).unwrap();
    let unconfined = convert(
      &plain,
      &[
        plain.join("main.tex").to_str().unwrap(),
        &format!("--dest={}", plain.join("out/main.html").display()),
      ],
      &case.join("plain.log"),
    );
    let mut expected = diagnostics(&unconfined, &plain);
    match name {
      "dotslash" => {
        assert_eq!(
          html.matches("ltx_graphics ltx_img_").count(),
          2,
          "{log}\n{html}"
        );
        assert!(expected.is_empty(), "{unconfined}");
      },
      "absolute" => {
        // fig.png and figs2.png; outside.png, which unconfined reads, refused and missing
        assert_eq!(
          html.matches("ltx_graphics ltx_img_").count(),
          2,
          "{log}\n{html}"
        );
        assert_eq!(
          refused(&log, "Error"),
          [format!("{abs}/outside.png")],
          "{log}"
        );
        expected.insert(
          0,
          format!("Error:refused_file:{abs}/outside.png Refused to read '{abs}/outside.png': a confined conversion \
                   reads only from its source, destination, site and --path directories and the TeX installation"),
        );
        expected.push(format!(
          "Warning:expected:source No graphic source found; skipping (source was '{abs}/outside.png')"
        ));
      },
      "spelled" => {
        assert_eq!(
          html.matches("ltx_graphics ltx_img_").count(),
          6,
          "{log}\n{html}"
        );
        assert!(
          html.matches("\"./png:c.").count() == 1 && html.matches("\"png:c.").count() == 0,
          "{html}"
        );
        assert!(expected.is_empty(), "{unconfined}");
        let dest = plain.join("paranoid/main.html");
        let paranoid = convert(
          &plain,
          &[
            plain.join("main.tex").to_str().unwrap(),
            "--paranoid-input",
            &format!("--dest={}", dest.display()),
          ],
          &case.join("paranoid.log"),
        );
        let html = fs::read_to_string(&dest).unwrap();
        assert_eq!(
          html.matches("ltx_graphics ltx_img_").count(),
          6,
          "{paranoid}\n{html}"
        );
        assert_eq!(diagnostics(&paranoid, &plain), expected, "{paranoid}");
      },
      _ => {
        let words = html.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains("NO-REL NO-ABS N"), "{log}\n{html}");
        assert!(
          expected
            .iter()
            .any(|line| line.starts_with("Error:missing_file:../nosuch-input")),
          "{unconfined}"
        );
      },
    }
    // (the archive's unpacked tree is a temp dir of its own)
    let tree = log
      .lines()
      .find_map(|line| line.strip_prefix("(Processing content "))
      .and_then(|rest| rest.strip_suffix("/main.tex..."))
      .map(PathBuf::from)
      .unwrap_or_else(|| panic!("no tree:\n{log}"));
    assert_eq!(
      diagnostics(&log, &tree),
      expected,
      "{name}:\n{log}\n--- unconfined:\n{unconfined}"
    );
  }
}

/// `./../../x` is the file two levels up, as TeX opens it (repro confinement/dot_parent_names; Perl
/// Util/Pathname.pm:128 drops `dir/..` only for a real `dir`): unconfined it is read there, not one level up.
/// Confined, its `./../` and `./sub/../../../` spellings are refused when they name a file outside as the system opens
/// it, and keep the unconfined missing-file outcome when they name none; each name is refused once, `w.a.tex` and
/// `w.b.tex` apart.
#[test]
fn batchparanoidin_dot_parent_names_climb_as_written() {
  let root = tempfile::tempdir().unwrap();
  let mut runs: Vec<(String, String)> = Vec::new();
  // (name, files outside, the decoy one level up, confined)
  for (name, outside, decoy, confined) in [
    ("plain", true, true, false),
    ("present", true, false, true),
    ("absent", false, false, true),
    ("absent_plain", false, false, false),
  ] {
    let case = root.path().join(name);
    let src = case.join("a/src");
    fs::create_dir_all(src.join("sub")).unwrap();
    fs::write(src.join("main.tex"), repro!("dot_parent_names")).unwrap();
    fs::write(src.join("inside.tex"), "IN\n").unwrap();
    if outside {
      fs::create_dir_all(case.join("sec")).unwrap();
      fs::write(case.join("sec/up2.tex"), "TWO-UP\n").unwrap();
      fs::write(case.join("sec/up2.sty"), "STY\n").unwrap();
      fs::write(case.join("sec/probe.tex"), "PROBE\n").unwrap();
      fs::write(case.join("sec/w.a.tex"), "WA\n").unwrap();
      fs::write(case.join("sec/w.b.tex"), "WB\n").unwrap();
    }
    if decoy {
      fs::create_dir_all(case.join("a/sec")).unwrap();
      fs::write(case.join("a/sec/up2.tex"), "ONE-UP\n").unwrap();
    }
    let dest = case.join("out/main.html");
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let mut args = vec![
      src.join("main.tex").display().to_string(),
      format!("--dest={}", dest.display()),
    ];
    if confined {
      args.push("--paranoid-input".to_string());
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // (run from another directory: `././/inside` is the source folder's, never the working directory's nor `/inside`)
    let log = convert(&case.join("out"), &args, &case.join("main.log"));
    let html = fs::read_to_string(&dest).unwrap();
    runs.push((log, super::perfect_kernel_batch84b::text(&html)));
  }
  let (plain, words) = &runs[0];
  assert!(
    words.contains("A:TWO-UP B:TWO-UP C:Y D:Y E:WA F:WB G:IN H:IN I:STY"),
    "{plain}\n{words}"
  );
  assert_eq!(
    (error_count(plain), warning_count(plain)),
    (0, 0),
    "{plain}"
  );
  let (present, words) = &runs[1];
  assert!(
    words.contains("A: B: C:N D:N E: F: G:IN H:IN I:"),
    "{present}\n{words}"
  );
  // (one refusal per name as written: `w.a.tex` and `w.b.tex` are two, and `up2` and `up2.sty`)
  assert_eq!(
    refused(present, "Error"),
    [
      "./../../sec/up2",
      "./sub/../../../sec/up2",
      "./../../sec/w.a.tex",
      "./../../sec/w.b.tex",
      "./../../sec/up2.sty"
    ],
    "{present}"
  );
  assert_eq!(
    refused(present, "Warning"),
    ["./../../sec/probe.tex", "./sub/../../../sec/probe.tex"],
    "{present}"
  );
  assert_eq!(
    (error_count(present), warning_count(present)),
    (10, 2),
    "each refusal and its missing_file:\n{present}"
  );
  let (absent, unconfined) = (&runs[2].0, &runs[3].0);
  let missing = |log: &str| {
    log
      .lines()
      .filter(|line| line.starts_with("Error:") || line.starts_with("Warning:"))
      .map(|line| line.split(' ').next().unwrap().to_string())
      .collect::<Vec<_>>()
  };
  assert_eq!(
    missing(absent),
    [
      "Error:missing_file:./../../sec/up2",
      "Error:missing_file:./sub/../../../sec/up2",
      "Error:missing_file:./../../sec/w.a.tex",
      "Error:missing_file:./../../sec/w.b.tex",
      "Error:missing_file:./../../sec/up2.sty"
    ],
    "{absent}"
  );
  assert_eq!(missing(absent), missing(unconfined), "{unconfined}");
}

/// A search path set in the environment (`TEXPSHEADERS`, `TEXBIB`, `TEXMFDOTDIR`, `TEXPICTS`: kpathsea format-table variables
/// beyond the `…INPUTS`/`…FONTS` families) is not the installation: a confined conversion reads nothing outside its
/// roots through it, and refuses and misses exactly what it does with no such variable set (\input, an absolute name,
/// \bibliography, \includegraphics: a graphic with no source).
#[test]
fn batchparanoidin_every_kpathsea_search_path_override_is_judged() {
  let root = tempfile::tempdir().unwrap();
  let outside = root.path().join("outside");
  fs::create_dir_all(&outside).unwrap();
  for (name, body) in [
    ("secret.pro", "SECRETPRO\n"),
    ("secret.tex", "SECRETTEX\n"),
    ("secret.bib", "@misc{s, title={SECRETBIB}}\n"),
    (
      "secretfig.eps",
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 10 10\n%%Title: SECRETFIG\nnewpath 0 0 moveto 10 10 lineto stroke\n",
    ),
  ] {
    fs::write(outside.join(name), body).unwrap();
  }
  let body = format!(
    "\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\begin{{document}}\nA \\input{{secret.pro}} B \\input{{secret}} C \\input{{{}/secret.tex}} \
     D \\cite{{s}} \\includegraphics{{secretfig.eps}}\n\\bibliographystyle{{plain}}\\bibliography{{secret}}\n\\end{{document}}\n",
    outside.display()
  );
  let run = |label: &str, envs: &[(&str, &Path)]| -> (String, String) {
    let case = root.path().join(label);
    let (src, out) = (case.join("src"), case.join("out"));
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&out).unwrap();
    fs::write(src.join("main.tex"), &body).unwrap();
    let args = [
      "main.tex".to_string(),
      format!("--dest={}", out.join("main.html").display()),
      "--paranoid-input".to_string(),
    ];
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let log = convert_with(&src, &args, &case.join("main.log"), envs);
    // the text of every output, and every output's name (a converted image holds no secret text)
    fn names(dir: &Path, into: &mut String) {
      for entry in fs::read_dir(dir).unwrap().flatten() {
        into.push_str(&entry.file_name().to_string_lossy());
        into.push('\n');
        if entry.path().is_dir() {
          names(&entry.path(), into);
        }
      }
    }
    let mut text = outputs(&out);
    names(&out, &mut text);
    (log, text.to_uppercase())
  };
  // what a run could not find: missing files, and graphics with no source
  let missing = |log: &str| -> Vec<String> {
    log
      .lines()
      .filter_map(|line| {
        if let Some(graphic) = line.strip_prefix("Warning:expected:source") {
          return Some(graphic.to_string());
        }
        line
          .strip_prefix("Error:missing_file:")
          .or_else(|| line.strip_prefix("Warning:missing_file:"))
          .map(|rest| rest.split(' ').next().unwrap_or_default().to_string())
      })
      .collect()
  };
  let (clean, clean_text) = run("clean", &[]);
  assert!(!clean_text.contains("SECRET"), "{clean}\n{clean_text}");
  assert!(
    missing(&clean).iter().any(|m| m.contains("secretfig.eps")),
    "{clean}"
  );
  let separator = if cfg!(windows) { ';' } else { ':' };
  let list = PathBuf::from(format!("{}{separator}", outside.display()));
  for (var, value) in [
    ("TEXPSHEADERS", list.as_path()),
    ("TEXBIB", list.as_path()),
    ("TEXMFDOTDIR", outside.as_path()),
    ("TEXPICTS", list.as_path()),
  ] {
    let (log, text) = run(var, &[(var, value)]);
    assert!(!text.contains("SECRET"), "{var}:\n{log}\n{text}");
    assert_eq!(
      refused(&log, "Error"),
      refused(&clean, "Error"),
      "{var}:\n{log}"
    );
    assert_eq!(missing(&log), missing(&clean), "{var}:\n{log}");
  }
}

/// A name with a `..` part, in each root kind — the TeX installation (a `TEXMFHOME` tree), a `--path` directory and
/// the source folder — through a directory link that leads out (repro confinement/confined_parent_names): never read;
/// each is refused when it names a file where the link leads, else missing; a relative one whose `--path` candidate is
/// missing too (where it would land: nothing there, so it is no root's), and `slink/../x`, `slink/./../x` are
/// squeezed lexically, as unconfined, and missing.
#[test]
fn batchparanoidin_parent_names_are_judged_where_they_lead() {
  let root = tempfile::tempdir().unwrap();
  let mut runs: Vec<(String, String)> = Vec::new();
  for (name, outside) in [("present", true), ("absent", false)] {
    let case = root.path().join(name);
    let (src, texmf, opt) = (case.join("src"), case.join("texmf"), case.join("opt"));
    for dir in [&src, &texmf, &opt, &case.join("far/deep")] {
      fs::create_dir_all(dir).unwrap();
    }
    if outside {
      fs::write(case.join("far/x.tex"), "OUT\n").unwrap();
    }
    for link in [texmf.join("doc"), opt.join("link"), src.join("slink")] {
      std::os::unix::fs::symlink(case.join("far/deep"), link).unwrap();
    }
    let roots = format!(
      "\\def\\troot{{{}}}\\def\\proot{{{}}}\n",
      texmf.display(),
      opt.display()
    );
    fs::write(
      src.join("main.tex"),
      roots + repro!("confined_parent_names"),
    )
    .unwrap();
    let dest = case.join("out/main.html");
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let args = [
      "main.tex".to_string(),
      format!("--dest={}", dest.display()),
      format!("--path={}", opt.display()),
      "--paranoid-input".to_string(),
    ];
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let log = convert_with(&src, &args, &case.join("main.log"), &[(
      "TEXMFHOME",
      texmf.as_path(),
    )]);
    let out = outputs(&case.join("out"));
    assert!(!out.contains("OUT"), "{log}\n{out}");
    let html = fs::read_to_string(&dest).unwrap();
    runs.push((log, super::perfect_kernel_batch84b::text(&html)));
  }
  let climbed =
    |prefix: &str| ["//../x", "/../x", "/./../x", "///..//x"].map(|tail| format!("{prefix}{tail}"));
  let (present, words) = &runs[0];
  assert!(
    words.contains("A: B: C: D: E: F: G: H: I: J: K: L:"),
    "{present}\n{words}"
  );
  let texmf = root.path().join("present/texmf").display().to_string();
  let opt = root.path().join("present/opt").display().to_string();
  let expected = [
    climbed(&format!("{texmf}/doc")).to_vec(),
    climbed(&format!("{opt}/link")).to_vec(),
    vec!["slink//../x".to_string(), "slink///..//x".to_string()],
  ]
  .concat();
  assert_eq!(refused(present, "Error"), expected, "{present}");
  assert_eq!(
    (error_count(present), warning_count(present)),
    (22, 0),
    "ten refusals and twelve missing_file, J and K's among them:\n{present}"
  );
  let (absent, _) = &runs[1];
  assert_eq!(
    (error_count(absent), warning_count(absent)),
    (12, 0),
    "every name missing:\n{absent}"
  );
  assert!(refused(absent, "Error").is_empty(), "{absent}");
}

/// A name whose file is opened only after a transformation — a case fold (`LSEC2` → `lsec2.tex`, a link out of the
/// folder; `dl//../SECRET` listing the directory a link leads to), kpathsea's casefolded answer for an absolute name,
/// a missing `..` name — in the source folder, a `--path` directory and the TeX installation (a `TEXMFHOME` tree)
/// (repro confinement/confined_case_folded_names): judged as the system opens it, refused once per name, with no
/// outside text in any output and no outside image bytes in the destination; a missing name stays missing.
#[test]
fn batchparanoidin_case_folded_and_missing_parent_names_are_judged_as_opened() {
  if skip_without_mwe(
    "batchparanoidin_case_folded_and_missing_parent_names_are_judged_as_opened",
    &["example-image-a.png"],
  ) {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let case = root.path();
  let (far, src, opt, texmf) = (
    case.join("far"),
    case.join("src"),
    case.join("opt"),
    case.join("texmf"),
  );
  // (`opt/dl`, a real directory of the --path, is listed for I's name while the source folder's `dl` leads out)
  for dir in [
    &far.join("deep"),
    &src,
    &opt.join("dl"),
    &texmf,
    &case.join("out"),
  ] {
    fs::create_dir_all(dir).unwrap();
  }
  let found = Command::new("kpsewhich")
    .arg("example-image-a.png")
    .output()
    .unwrap();
  let png = fs::read(String::from_utf8_lossy(&found.stdout).trim()).unwrap();
  fs::write(far.join("secret.tex"), "OUT-SECRET\n").unwrap();
  fs::write(
    far.join("pkg.sty"),
    "\\ProvidesPackage{pkg}\\AtBeginDocument{OUT-PKG}\n",
  )
  .unwrap();
  fs::write(far.join("img.png"), &png).unwrap();
  let symlink = |target: &Path, link: PathBuf| std::os::unix::fs::symlink(target, link).unwrap();
  symlink(&far.join("deep"), src.join("dl"));
  symlink(&far.join("secret.tex"), src.join("lsec2.tex"));
  symlink(&far.join("img.png"), src.join("lsec.png"));
  symlink(&far.join("deep"), opt.join("plink"));
  symlink(&far.join("deep"), texmf.join("doc"));
  let roots = format!(
    "\\def\\troot{{{}}}\\def\\sroot{{{}}}\n",
    texmf.display(),
    src.display()
  );
  fs::write(
    src.join("main.tex"),
    roots + repro!("confined_case_folded_names"),
  )
  .unwrap();
  let dest = case.join("out/main.html");
  let args = [
    "main.tex".to_string(),
    format!("--dest={}", dest.display()),
    format!("--path={}", opt.display()),
    "--paranoid-input".to_string(),
  ];
  let args: Vec<&str> = args.iter().map(String::as_str).collect();
  let log = convert_with(&src, &args, &case.join("main.log"), &[(
    "TEXMFHOME",
    texmf.as_path(),
  )]);
  let out = outputs(&case.join("out"));
  assert!(!out.contains("OUT-"), "{log}\n{out}");
  let copied: Vec<PathBuf> = walk(&case.join("out"))
    .into_iter()
    .filter(|file| fs::read(file).is_ok_and(|bytes| bytes == png))
    .collect();
  assert!(copied.is_empty(), "{copied:?}\n{log}");
  let (troot, sroot) = (texmf.display().to_string(), src.display().to_string());
  assert_eq!(refused(&log, "Error"), [
    "dl//../PKG.sty",
    "dl//../SECRET",
    "dl//../SECRET.TEX",
    "LSEC2",
    "plink//../SECRET",
    &format!("{troot}/doc//../SECRET"),
    "SECRET",
    "dl//../secret",
    "secret",
    "LSEC.png",
    "dl//../IMG.png",
    &format!("{sroot}/LSEC.png"),
  ]);
  assert!(log.contains("Error:missing_file:dl//../nothere "), "{log}");
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (19, 4),
    "twelve refusals (E's and F's \\import name too, its --path candidate missing), each read's missing_file (seven, \
     G's too), the package's Warning and three graphics not found:\n{log}"
  );
}

/// A file opened by a name no lookup judged (repro confinement/confined_tex_text_opener), each its own read path in
/// one conversion: a name a package's internal command or a macro body builds (`Mouth::open_file` judges every TeX
/// text it opens), the source's `main.latexml` rules (a link out), the font file
/// `\lx@fontspec@usefile` names (`\iffontchar` reads its coverage), the converter's figure pre-scan (`fig.eps`, a link
/// out, decides no output mode: the tree's `logo.png` does, as with no `fig.eps`), and `\input{lsec2}` beside a
/// `--path` directory whose candidate is missing (the source folder's `lsec2.tex` leads out). No outside text, no
/// outside rule, one refusal each.
#[test]
fn batchparanoidin_names_built_past_a_lookup_are_judged_where_they_open() {
  if skip_without_mwe(
    "batchparanoidin_names_built_past_a_lookup_are_judged_where_they_open",
    &["example-image-a.png"],
  ) {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let case = root.path();
  let (far, src, opt) = (case.join("far"), case.join("src"), case.join("opt"));
  for dir in [&far, &src, &opt, &case.join("out")] {
    fs::create_dir_all(dir).unwrap();
  }
  for (name, text) in [
    ("catcha.tex", "OUT-CATCHA\n"),
    ("catchb.tex", "OUT-CATCHB\n"),
    ("secret.tex", "OUT-SECRET\n"),
    (
      "rules.latexml",
      "DefMathRewrite(match => 'a', attributes => { role => 'FUNCTION' });\n",
    ),
    (
      "fig.eps",
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 10 10\nshowpage\n",
    ),
  ] {
    fs::write(far.join(name), text).unwrap();
  }
  // A TFM covering only `0` (tftopl.web: lf=9 lh=2 bc=ec=48, one char_info word, width index 1).
  let mut tfm: Vec<u8> = [9u16, 2, 48, 48, 1, 1, 1, 1, 0, 0, 0, 0]
    .iter()
    .flat_map(|half| half.to_be_bytes())
    .collect();
  tfm.extend([0; 8]);
  tfm.extend([1, 0, 0, 0]);
  fs::write(far.join("font.tfm"), tfm).unwrap();
  let found = Command::new("kpsewhich")
    .arg("example-image-a.png")
    .output()
    .unwrap();
  fs::copy(
    String::from_utf8_lossy(&found.stdout).trim(),
    src.join("logo.png"),
  )
  .unwrap();
  fs::write(src.join("ok.tex"), "ok\n").unwrap();
  let symlink =
    |target: &str, link: &str| std::os::unix::fs::symlink(target, src.join(link)).unwrap();
  symlink("../far/secret.tex", "lsec2.tex");
  symlink("../far/rules.latexml", "main.latexml");
  symlink("../far/fig.eps", "fig.eps");
  fs::write(
    src.join("main.tex"),
    format!("\\def\\far{{{}}}\n", far.display()) + repro!("confined_tex_text_opener"),
  )
  .unwrap();
  let dest = case.join("out/main.xml");
  let args = [
    "main.tex".to_string(),
    format!("--dest={}", dest.display()),
    format!("--path={}", opt.display()),
    "--paranoid-input".to_string(),
  ];
  let args: Vec<&str> = args.iter().map(String::as_str).collect();
  let log = convert(&src, &args, &case.join("main.log"));
  let out = outputs(&case.join("out"));
  assert!(!out.contains("OUT-"), "{log}\n{out}");
  assert!(!out.contains("role=\"FUNCTION\""), "{log}\n{out}");
  assert!(
    out.contains("FONTYES") && out.contains("PDFMODE"),
    "{log}\n{out}"
  );
  let far = far.display().to_string();
  assert_eq!(refused(&log, "Error"), [
    format!("{far}/catcha.tex").as_str(),
    &format!("{far}/catchb.tex"),
    "lsec2",
    "fig",
    "main.latexml",
  ]);
  assert_eq!(refused(&log, "Warning"), [format!("{far}/font.tfm")]);
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (6, 1),
    "five refusals and lsec2's missing_file; the font file's refusal a test's Warning:\n{log}"
  );
}

/// A parallel render (`LATEXML_RENDER_JOBS=2`, 66 split pages) runs its workers confined as the parent: a graphic the
/// engine refused (`../far/img.png`) is copied by none of them, and the log is the serial render's — the engine's one
/// refusal and post's source not found.
#[test]
fn batchparanoidin_render_workers_are_confined_as_the_parent() {
  if skip_without_mwe(
    "batchparanoidin_render_workers_are_confined_as_the_parent",
    &["example-image-a.png"],
  ) {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let case = root.path();
  let (far, src) = (case.join("far"), case.join("src"));
  for dir in [&far, &src, &case.join("out")] {
    fs::create_dir_all(dir).unwrap();
  }
  let found = Command::new("kpsewhich")
    .arg("example-image-a.png")
    .output()
    .unwrap();
  let png = fs::read(String::from_utf8_lossy(&found.stdout).trim()).unwrap();
  fs::write(far.join("img.png"), &png).unwrap();
  let mut body = String::from("\\documentclass{article}\\usepackage{graphicx}\\begin{document}\n");
  for k in 1..=66 {
    body.push_str(&format!("\\section{{S{k}}} Body {k}.\n"));
    if k == 3 {
      body.push_str("\\includegraphics{../far/img.png}\n");
    }
  }
  body.push_str("\\end{document}\n");
  fs::write(src.join("main.tex"), body).unwrap();
  let dest = case.join("out/main.html");
  let args = [
    "main.tex".to_string(),
    format!("--dest={}", dest.display()),
    "--splitat=section".to_string(),
    "--paranoid-input".to_string(),
  ];
  let args: Vec<&str> = args.iter().map(String::as_str).collect();
  let log = convert_with(&src, &args, &case.join("main.log"), &[(
    "LATEXML_RENDER_JOBS",
    Path::new("2"),
  )]);
  assert!(
    log.contains("parallel page render engaged: 2 worker(s)"),
    "{log}"
  );
  let copied: Vec<PathBuf> = walk(&case.join("out"))
    .into_iter()
    .filter(|file| fs::read(file).is_ok_and(|bytes| bytes == png))
    .collect();
  assert!(copied.is_empty(), "{copied:?}\n{log}");
  assert_eq!(refused(&log, "Error"), ["../far/img.png"]);
  assert!(
    log.contains("Warning:expected:source No graphic source found"),
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 1), "{log}");
}

/// The converter's compile-route pre-scan of an archive (which format a main file naming no class needs) reads a
/// file only where the roots admit it: an `\input` of an outside file in a branch TeX never takes changes nothing —
/// the output is that of the same archive without the line (plain TeX, no LaTeX format preloaded).
#[test]
fn batchparanoidin_route_prescan_reads_only_the_roots() {
  let root = tempfile::tempdir().unwrap();
  let case = root.path();
  let far = case.join("far");
  fs::create_dir_all(&far).unwrap();
  fs::write(far.join("pre.tex"), "\\documentclass{article}\n").unwrap();
  let body = "\\ifx\\NeedsTeXFormat\\undefined PLAINFORMAT\\else LATEXFORMAT\\fi\n\\bye\n";
  let with_line = format!("\\iftrue\\else\\input{{{}/pre}}\\fi\n{body}", far.display());
  let mut outputs_of = Vec::new();
  for (name, main) in [("with", with_line.as_str()), ("without", body)] {
    let zip = case.join(format!("{name}.zip"));
    write_zip(&zip, &[("main.tex", main)]);
    let dest = case.join(format!("{name}/main.html"));
    let args = [
      zip.display().to_string(),
      format!("--dest={}", dest.display()),
      "--preload=ar5iv.sty".to_string(),
    ];
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let log = convert(case, &args, &case.join(format!("{name}.log")));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    outputs_of.push(fs::read_to_string(&dest).unwrap());
  }
  assert!(outputs_of[0].contains("PLAINFORMAT"), "{}", outputs_of[0]);
  assert_eq!(outputs_of[0], outputs_of[1]);
}

/// A directory input's main-file detection (repro confinement/confined_main_file_detection): unconfined, a `main.tex`
/// linking out of the folder is followed and converted, as Perl's detection follows it; under `--paranoid-input` the
/// folder holds no candidate (Fatal `invalid:no_tex_source`, as an archive holding only a link out). Confined, a
/// candidate's `.bbl` linking out counts for nothing, so the outside file's existence never picks the main file.
#[test]
fn batchparanoidin_main_file_detection_follows_links_only_unconfined() {
  let root = tempfile::tempdir().unwrap();
  let doc = |name: &str| repro!("confined_main_file_detection").replace("@NAME@", name);
  // Convert `<case>/src/` as a directory; its log and output text.
  let run = |case: &Path, flag: Option<&str>| {
    let dest = case.join(format!("out{}/main.html", flag.map_or("", |_| "_confined")));
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let mut args = vec!["src/".to_string(), format!("--dest={}", dest.display())];
    args.extend(flag.map(String::from));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let log = convert(case, &args, &dest.with_extension("log"));
    (log, outputs(dest.parent().unwrap()))
  };
  let linked = root.path().join("linked");
  for dir in ["src", "elsewhere"] {
    fs::create_dir_all(linked.join(dir)).unwrap();
  }
  fs::write(linked.join("elsewhere/real.tex"), doc("LINKED")).unwrap();
  std::os::unix::fs::symlink("../elsewhere/real.tex", linked.join("src/main.tex")).unwrap();
  let (log, text) = run(&linked, None);
  assert!(text.contains("CHOSE-LINKED"), "{log}\n{text}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let (log, text) = run(&linked, Some("--paranoid-input"));
  assert!(!text.contains("CHOSE-"), "{log}\n{text}");
  assert!(log.contains("Fatal:invalid:no_tex_source"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");

  for (name, present) in [("present", true), ("absent", false)] {
    let case = root.path().join(name);
    for dir in ["src", "far"] {
      fs::create_dir_all(case.join(dir)).unwrap();
    }
    fs::write(case.join("src/alpha.tex"), doc("ALPHA")).unwrap();
    fs::write(case.join("src/zeta.tex"), doc("ZETA")).unwrap();
    if present {
      fs::write(
        case.join("far/secret.bbl"),
        "\\begin{thebibliography}{1}\\end{thebibliography}\n",
      )
      .unwrap();
    }
    std::os::unix::fs::symlink("../far/secret.bbl", case.join("src/zeta.bbl")).unwrap();
    let (log, text) = run(&case, Some("--paranoid-input"));
    assert!(text.contains("CHOSE-ALPHA"), "{name}: {log}\n{text}");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    if present {
      let (log, text) = run(&case, None);
      assert!(text.contains("CHOSE-ZETA"), "{log}\n{text}");
      assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    }
  }
}
