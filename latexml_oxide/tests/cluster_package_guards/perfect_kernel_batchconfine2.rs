//! Guards for what a confined conversion decides by a name before it opens anything (beside
//! `perfect_kernel_batchparanoidin`; OXIDIZED_DESIGN_DIVERGENCES #1183): which script it loads, a TeX tree that holds
//! the home directory, a network name, the main file's `\input` names and a stylesheet's `@import`. Unix only
//! (symbolic links); the Windows spellings are unit tests in `latexml_core::util::pathname`.
#![cfg(unix)]
use std::{
  fs,
  path::{Path, PathBuf},
};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
  perfect_kernel_batchparanoidin::{convert_with, outputs, refused, write_zip},
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/confinement/",
      $name,
      ".tex"
    ))
  };
}

fn write(path: PathBuf, body: &str) {
  fs::create_dir_all(path.parent().unwrap()).unwrap();
  fs::write(path, body).unwrap();
}

/// Convert `args` to `<case>/out_<name>/main.html`: its log and its text.
fn run(case: &Path, name: &str, args: &[&str], envs: &[(&str, &Path)]) -> (String, String) {
  let dest = case.join(format!("out_{name}/main.html"));
  fs::create_dir_all(dest.parent().unwrap()).unwrap();
  let to = format!("--dest={}", dest.display());
  let args: Vec<&str> = args.iter().copied().chain([to.as_str()]).collect();
  let log = convert_with(case, &args, &case.join(format!("{name}.log")), envs);
  let html = fs::read_to_string(&dest).unwrap_or_default();
  (log, text(&html))
}

/// A `.rhai` script beside the source is loaded by a conversion that is not confined only; a `--path` directory's and
/// the TeX tree's always (repro confinement/confined_script_beside_source).
#[cfg(feature = "runtime-bindings")]
#[test]
fn batchconfine2_a_confined_conversion_loads_only_the_operators_scripts() {
  let root = tempfile::tempdir().unwrap();
  // (a script the source names by its path is told by the real folders; macOS's temporary folder stands behind a link)
  let case = &root.path().canonicalize().unwrap();
  let script = |word: &str| format!("DefMacro(\"\\\\probe\", \"{word}\");\n");
  let style = "\\ProvidesPackage{probe}\\newcommand\\probe{STYLE}\n";
  let main = repro!("confined_script_beside_source");
  write(case.join("src/main.tex"), main);
  write(case.join("src/probe.sty"), style);
  write(case.join("src/probe.sty.rhai"), &script("SOURCE"));
  write(case.join("op/probe.sty.rhai"), &script("OPERATOR"));
  let tree = case.join("texmf");
  write(tree.join("tex/latex/probe/probe.sty.rhai"), &script("TREE"));
  write_zip(&case.join("paper.zip"), &[
    ("main.tex", main),
    ("probe.sty", style),
    ("probe.sty.rhai", &script("SOURCE")),
  ]);
  let texmf: &[(&str, &Path)] = &[("TEXMFHOME", &tree)];
  let paranoid = "--paranoid-input";
  for (name, args, envs, word, passed_over) in [
    ("archive", vec!["paper.zip"], &[][..], "STYLE", 1),
    ("paranoid", vec!["src/main.tex", paranoid], &[], "STYLE", 1),
    ("plain", vec!["src/main.tex"], &[], "SOURCE", 0),
    (
      "path",
      vec!["src/main.tex", paranoid, "--path=op"],
      &[],
      "OPERATOR",
      1,
    ),
    (
      "path_is_source",
      vec!["src/main.tex", paranoid, "--path=src"],
      &[],
      "SOURCE",
      0,
    ),
    (
      "path_above",
      vec!["src/main.tex", paranoid, "--path=."],
      &[],
      "STYLE",
      1,
    ),
    ("tree", vec!["paper.zip"], texmf, "TREE", 1),
  ] {
    let (log, text) = run(case, name, &args, envs);
    assert!(
      text.contains(&format!("Hello {word}.")),
      "{name}:\n{log}\n{text}"
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, passed_over),
      "{name}:\n{log}"
    );
    assert_eq!(
      refused(&log, "Warning"),
      vec!["probe.sty.rhai"; passed_over],
      "{name}:\n{log}"
    );
  }
  // the output folder is the document's too: a script beside `--dest`, none in the archive
  write_zip(&case.join("plain.zip"), &[
    ("main.tex", main),
    ("probe.sty", style),
  ]);
  let here = case.join("here");
  write(here.join("probe.sty.rhai"), &script("BESIDE"));
  for (flag, word) in [("--nocomments", "STYLE"), ("--path=.", "BESIDE")] {
    let args = ["../plain.zip", "--dest=main.html", flag];
    let log = convert_with(&here, &args, &case.join("here.log"), &[]);
    let text = text(&fs::read_to_string(here.join("main.html")).unwrap());
    assert!(text.contains(&format!("Hello {word}.")), "{log}\n{text}");
    let warned = usize::from(word == "STYLE");
    assert_eq!(
      refused(&log, "Warning"),
      vec!["probe.sty.rhai"; warned],
      "{log}"
    );
    assert_eq!(
      log.matches("lies in the source or output folder").count(),
      warned,
      "{log}"
    );
  }
  // so is a script the document writes itself
  write(case.join("writes/probe.sty"), style);
  let body = format!(
    "\\begin{{filecontents*}}{{probe.sty.rhai}}\n{}\\end{{filecontents*}}\n{main}",
    script("WRITTEN")
  );
  write(case.join("writes/main.tex"), &body);
  let (log, text) = run(case, "written", &["writes/main.tex", paranoid], &[]);
  assert!(text.contains("Hello STYLE."), "{log}\n{text}");
  assert_eq!(refused(&log, "Warning"), ["probe.sty.rhai"], "{log}");
  assert!(log.contains("lies in the source or output folder"), "{log}");
  // `--sourcedirectory` is the source's too, its script named by its path
  let aside = case.join("op/probe").display().to_string();
  write(
    case.join("named/main.tex"),
    &main.replace("{probe}", &format!("{{{aside}}}")),
  );
  let args = ["named/main.tex", paranoid, "--sourcedirectory=op"];
  let (log, text) = run(case, "sourcedirectory", &args, &[]);
  assert!(!text.contains("OPERATOR"), "{log}\n{text}");
  assert_eq!(refused(&log, "Warning"), ["probe.sty.rhai"], "{log}");
}

/// A script that is a link leading out of its folder is passed over with the one Warning, never an Error, in the source
/// and in a `--path` directory alike, and the package is read as if it were absent (repro
/// confinement/confined_script_that_is_a_link).
#[cfg(feature = "runtime-bindings")]
#[test]
fn batchconfine2_a_script_that_is_a_link_out_is_passed_over() {
  let root = tempfile::tempdir().unwrap();
  let case = root.path();
  let main = repro!("confined_script_that_is_a_link");
  let script = |word: &str| format!("DefMacro(\"\\\\probe\", \"{word}\");\n");
  write(case.join("far/probe.sty.rhai"), &script("FAR"));
  write(case.join("op/probe.sty.rhai"), &script("OPERATOR"));
  write(case.join("store/probe-v2.sty.rhai"), &script("STORE"));
  write(case.join("opcased/Probe.sty.rhai"), &script("CASED"));
  let link_to = |target: &str, dir: &str, name: &str| {
    fs::create_dir_all(case.join(dir)).unwrap();
    std::os::unix::fs::symlink(case.join(target), case.join(dir).join(name)).unwrap();
  };
  let link = |dir: &str, name: &str| link_to("far/probe.sty.rhai", dir, name);
  link("oplink", "probe.sty.rhai");
  // the source folders: `script`'s name a link, a file, or none; the author's style beside it, or not
  for (dir, styled) in [("styled", true), ("bare", false)] {
    for kind in ["link", "cased", "renamed", "file", "none"] {
      let src = format!("{dir}_{kind}");
      write(case.join(&src).join("main.tex"), main);
      if styled {
        write(
          case.join(&src).join("probe.sty"),
          "\\ProvidesPackage{probe}\\newcommand\\probe{STYLE}\n",
        );
      }
      match kind {
        "link" => link(&src, "probe.sty.rhai"),
        "cased" => link(&src, "Probe.STY.rhai"),
        "renamed" => link_to("store/probe-v2.sty.rhai", &src, "probe.sty.rhai"),
        "file" => write(case.join(&src).join("probe.sty.rhai"), &script("SOURCE")),
        _ => {},
      }
    }
  }
  let (in_source, leads_out) = (
    "lies in the source or output folder",
    "is a link that leads out of its folder",
  );
  // (the source, the `--path` folders, the text, the reasons of the one Warning)
  for (src, path, word, reasons) in [
    ("styled_link", None, "STYLE", &[leads_out][..]),
    ("styled_cased", None, "STYLE", &[leads_out]),
    ("styled_none", Some("oplink"), "STYLE", &[leads_out]),
    ("styled_link", Some("oplink"), "STYLE", &[leads_out]),
    ("styled_file", Some("oplink"), "STYLE", &[
      in_source, leads_out,
    ]),
    ("styled_link", Some("op"), "OPERATOR", &[leads_out]),
    // (the folder the link leads to, given itself: the script is loaded, none is passed over)
    ("styled_link", Some("far"), "FAR", &[]),
    // (the folder of a link's target is no help where the target has another name)
    ("styled_renamed", Some("store"), "STYLE", &[leads_out]),
    // (a link in a folder after the one that gave the script, in whatever letter case, is not looked at; one before is)
    ("styled_none", Some("opcased oplink"), "CASED", &[]),
    ("styled_none", Some("oplink opcased"), "CASED", &[leads_out]),
    ("styled_none", None, "STYLE", &[]),
    ("bare_link", None, "NONE", &[leads_out]),
    ("bare_none", Some("oplink"), "NONE", &[leads_out]),
    ("bare_link", Some("oplink"), "NONE", &[leads_out]),
    ("bare_none", None, "NONE", &[]),
  ] {
    let name = format!("{src}_{}", path.unwrap_or("alone"));
    let source = format!("{src}/main.tex");
    let flags: Vec<String> = path
      .iter()
      .flat_map(|paths| paths.split(' '))
      .map(|path| format!("--path={path}"))
      .collect();
    let args: Vec<&str> = [source.as_str(), "--paranoid-input"]
      .into_iter()
      .chain(flags.iter().map(String::as_str))
      .collect();
    let (log, text) = run(case, &name, &args, &[]);
    assert!(
      text.contains(&format!("Hello {word}.")),
      "{name}:\n{log}\n{text}"
    );
    // (no style and no script: the package is missing, one Warning)
    let missing = usize::from(word == "NONE");
    let warned = usize::from(!reasons.is_empty());
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, warned + missing),
      "{name}:\n{log}"
    );
    let warnings = refused(&log, "Warning");
    assert_eq!(warnings.len(), warned, "{name}:\n{log}");
    assert!(
      warnings
        .iter()
        .all(|named| named.eq_ignore_ascii_case("probe.sty.rhai")),
      "{name}:\n{log}"
    );
    for reason in [in_source, leads_out] {
      assert_eq!(
        log.contains(reason),
        reasons.contains(&reason),
        "{name}: {reason}\n{log}"
      );
    }
    assert_eq!(warned > 0, log.contains("--path"), "{name}:\n{log}");
    assert_eq!(
      log.contains("put the script itself, under this name, in a --path folder"),
      reasons.contains(&leads_out),
      "{name}:\n{log}"
    );
  }
}

/// A script that the document or `--preload` names outside every folder of the conversion is named by the one Warning,
/// by whatever spelling; a script is named once whichever way it was found; a web address names none.
#[cfg(feature = "runtime-bindings")]
#[test]
fn batchconfine2_a_script_named_outside_is_passed_over() {
  let root = tempfile::tempdir().unwrap();
  // (the Warning names the real path; macOS's temporary folder stands behind a link)
  let case = &root.path().canonicalize().unwrap();
  let main = repro!("confined_script_that_is_a_link");
  let script = "DefMacro(\"\\\\probe\", \"FAR\");\n";
  write(case.join("far/only.sty.rhai"), script);
  write(
    case.join("far/kind.cls.rhai"),
    &format!("LoadClass(\"article\");\n{script}"),
  );
  write(case.join("src/probe.sty.rhai"), script);
  let far = case.join("far").display().to_string();
  let absolute = format!("{far}/only");
  let preload = format!("--preload={absolute}.sty");
  let (outside, beside) = (
    "lies outside the folders this conversion reads",
    "lies in the source or output folder",
  );
  // (the class, the package, a flag, the script the one Warning names and why)
  for (name, class, package, flag, named) in [
    (
      "relative",
      "article",
      "../far/only",
      None,
      Some(("only.sty", outside)),
    ),
    (
      "absolute",
      "article",
      &absolute,
      None,
      Some(("only.sty", outside)),
    ),
    (
      "class",
      "../far/kind",
      "",
      None,
      Some(("kind.cls", outside)),
    ),
    (
      "preload",
      "article",
      "",
      Some(preload.as_str()),
      Some(("only.sty", outside)),
    ),
    ("given", "article", "../far/only", Some("--path=far"), None),
    ("nowhere", "article", "../far/none", None, None),
    (
      "address",
      "article",
      "http://nohost.invalid/probe",
      None,
      None,
    ),
    (
      "twice",
      "article",
      "probe",
      Some("--preload=src/probe.sty"),
      Some(("probe.sty", beside)),
    ),
  ] {
    let tex = main
      .replace("{article}", &format!("{{{class}}}"))
      .replace("{probe}\n", &format!("{{{package}}}\n"));
    let tex = tex.replace("\\usepackage{}\n", "");
    write(case.join("src/main.tex"), &tex);
    let args: Vec<&str> = ["src/main.tex", "--paranoid-input"]
      .into_iter()
      .chain(flag)
      .collect();
    let (log, text) = run(case, name, &args, &[]);
    let word = if name == "given" { "FAR" } else { "NONE" };
    assert!(
      text.contains(&format!("Hello {word}.")),
      "{name}:\n{log}\n{text}"
    );
    assert_eq!(error_count(&log), 0, "{name}:\n{log}");
    let expected: Vec<String> = (named.iter())
      .map(|(file, reason)| {
        assert!(log.contains(reason), "{name}:\n{log}");
        let dir = if *reason == outside {
          format!("{far}/")
        } else {
          String::new()
        };
        format!("{dir}{file}.rhai")
      })
      .collect();
    assert_eq!(refused(&log, "Warning"), expected, "{name}:\n{log}");
  }
}

/// A TeX tree that holds the home directory is no root, however either is named: the style and the font kpathsea finds
/// in it are read, the file beside each is refused (repro confinement/confined_tree_that_holds_the_home).
#[test]
fn batchconfine2_a_tree_that_holds_the_home_admits_the_found_file_alone() {
  let root = tempfile::tempdir().unwrap();
  let case = root.path();
  let home = case.join("home");
  write(
    home.join("tex/latex/foo/foo.sty"),
    "\\ProvidesPackage{foo}\\def\\foo{USERSTYLE}\n",
  );
  write(home.join("tex/latex/foo/other.tex"), "NEIGHBOUR\n");
  write(home.join("fonts/myfont.ttf"), "no font\n");
  write(home.join("fonts/other.tex"), "NEIGHBOUR\n");
  let link = case.join("link");
  std::os::unix::fs::symlink(&home, &link).unwrap();
  for (name, home_var, tree, named) in [
    ("as_written", &home, &home, &home),
    ("home_is_a_link", &link, &home, &home),
    ("tree_is_a_link", &home, &link, &link),
  ] {
    let source = format!("src_{name}/main.tex");
    let named = named.display().to_string();
    write(
      case.join(&source),
      &repro!("confined_tree_that_holds_the_home").replace("@HOME@", &named),
    );
    let envs: &[(&str, &Path)] = &[("HOME", home_var), ("TEXMFHOME", tree), ("OSFONTDIR", tree)];
    let (log, text) = run(case, name, &[&source, "--paranoid-input"], envs);
    assert!(
      text.contains("A: USERSTYLE B: C: "),
      "{name}:\n{log}\n{text}"
    );
    assert!(!text.contains("NEIGHBOUR"), "{name}:\n{log}\n{text}");
    assert_eq!(
      refused(&log, "Error"),
      [
        format!("{named}/tex/latex/foo/other.tex"),
        format!("{named}/fonts/other.tex")
      ],
      "{name}:\n{log}"
    );
  }
}

/// A name that begins with two slashes is refused by its spelling when it starts at no root, existing or not; the
/// source's own, and a `--path` or main file the operator writes so, are read (repro
/// confinement/confined_network_names).
#[test]
fn batchconfine2_a_network_name_is_judged_by_its_spelling() {
  let root = tempfile::tempdir().unwrap();
  let case = root.path().display().to_string();
  let src = root.path().join("src");
  let tex = repro!("confined_network_names").replace("@SRC@", &src.display().to_string());
  write(src.join("main.tex"), &tex);
  write(src.join("part.tex"), "OWNPART\n");
  for dir in [src.join("sub"), root.path().join("far")] {
    fs::create_dir_all(dir).unwrap();
  }
  let share = "//nohost.invalid/share";
  for (name, main) in [
    ("plain", format!("{case}/src/main.tex")),
    ("doubled", format!("/{case}/src/main.tex")),
    ("climbing", format!("/{case}/far/../src/main.tex")),
  ] {
    let (log, text) = run(root.path(), name, &[&main, "--paranoid-input"], &[]);
    assert!(
      text.contains("A: OWNPART B: N C: OWNPART D:"),
      "{name}:\n{log}\n{text}"
    );
    let named = |names: &[&str]| -> Vec<String> {
      names.iter().map(|name| format!("{share}/{name}")).collect()
    };
    assert_eq!(
      refused(&log, "Error"),
      named(&["pkg.sty", "d", "sub/../e.png"]),
      "{name}:\n{log}"
    );
    assert_eq!(
      refused(&log, "Warning"),
      named(&["figs/", "b.tex"]),
      "{name}:\n{log}"
    );
  }
}

/// The choice of the main file and a `--css` sheet's `@import` follow a name's links only when its spelling stays in
/// the folder: one that leads back into it through an outside link counts for nothing (repro
/// confinement/confined_main_file_names).
#[test]
fn batchconfine2_names_through_an_outside_folder_are_not_followed() {
  let root = tempfile::tempdir().unwrap();
  let chosen = |label: &str, input: &str, flag: Option<&str>| {
    let case = root.path().join(label);
    let through = case.join("far/back/alpha").display().to_string();
    let doc = |name: &str, input: &str| {
      repro!("confined_main_file_names")
        .replace("@NAME@", name)
        .replace("@INPUT@", input)
    };
    write(case.join("src/alpha.tex"), &doc("ALPHA", ""));
    let input = input.replace("@THROUGH@", &through);
    write(case.join("src/zeta.tex"), &doc("ZETA", &input));
    fs::create_dir_all(case.join("far")).unwrap();
    std::os::unix::fs::symlink(case.join("src"), case.join("far/back")).unwrap();
    let args: Vec<&str> = std::iter::once("src/").chain(flag).collect();
    let (log, text) = run(&case, "main", &args, &[]);
    let word = text.split("CHOSE-").nth(1).unwrap_or_default().to_string();
    (word.split(' ').next().unwrap_or_default().to_string(), log)
  };
  for (label, input, flag, main) in [
    ("own", "\\input{alpha}", Some("--paranoid-input"), "ZETA"),
    (
      "through",
      "\\input{@THROUGH@}",
      Some("--paranoid-input"),
      "ALPHA",
    ),
    ("unconfined", "\\input{@THROUGH@}", None, "ZETA"),
  ] {
    let (word, log) = chosen(label, input, flag);
    assert_eq!(word, main, "{label}:\n{log}");
  }

  // `../far/back/x.css`, from the sheet's folder a way into src/shared, from its copy's one into the destination
  let case = root.path().join("css");
  write(
    case.join("src/main.tex"),
    "\\documentclass{article}\\begin{document}Hi\\end{document}\n",
  );
  write(
    case.join("src/own.css"),
    "@import \"../far/back/x.css\";\n@import \"in.css\";\n",
  );
  write(case.join("src/in.css"), "p{color:red}\n");
  write(case.join("src/shared/x.css"), "p{color:blue}\n");
  for (dir, target) in [("far", "src/shared"), ("src/far", "src/out")] {
    fs::create_dir_all(case.join(dir)).unwrap();
    fs::create_dir_all(case.join(target)).unwrap();
    std::os::unix::fs::symlink(case.join(target), case.join(dir).join("back")).unwrap();
  }
  let args = [
    "src/main.tex",
    "--paranoid-input",
    "--css=own.css",
    "--dest=src/out/main.html",
  ];
  let log = convert_with(&case, &args, &case.join("css.log"), &[]);
  let out = outputs(&case.join("src/out"));
  assert!(
    case.join("src/out/in.css").is_file() && !case.join("src/out/x.css").exists(),
    "{log}\n{out}"
  );
  assert!(
    log.contains("Warning:unexpected:../far/back/x.css"),
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
}
