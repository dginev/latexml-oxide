//! Red/green guards for batch 68d: loader fixes from the `missing_file` study of 2605+2606 — a path-prefixed class is
//! its basename's binding, a braced package name loses its braces, a binding standing in for an author's file does
//! not answer `\IfFileExists` for it, and jfm's `lineno` option follows the paper's copy.
use latexml::util::test::{assert_element, convert_files_with, convert_files_with_status};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `\documentclass{lib-acm/acmart}` with the class shipped in lib-acm/ loads the acmart binding as the request's own
/// file, as Perl does (Package.pm:2125-2128): no `missing_file` warning, no "missing file" in the verdict, no
/// dependency scan of the shipped copy (its stringstrings; xstring is the binding's too), and the binding's
/// frontmatter (2605.00109, 2605.25901, 2606.20651). Repro loader/subdir_class_is_its_binding.
#[test]
fn subdir_class_is_its_binding() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/loader/subdir_class_is_its_binding.tex");
  let class = include_str!("../../../tools/perfect_kernel/repros/loader/lib-acm/acmart.cls");
  let (log, xml, status, code) =
    convert_files_with_status(tex, &[("lib-acm/acmart.cls", class)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!((status.as_str(), code), ("No obvious problems", 0), "{log}");
  assert!(
    !log.contains("stringstrings"),
    "the shipped copy's stringstrings was scanned in: {log}"
  );
  assert!(
    xml.contains("<?latexml class=\"lib-acm/acmart\" options=\"sigconf\"?>"),
    "{xml}"
  );
  assert_element(
    &xml,
    "creator",
    &[],
    "<creator role=\"author\">\n    <personname>A</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\"><text class=\"ltx_affiliation_institution\" xml:id=\"id1\">U</text></contact>\n  </creator>",
  );
}

/// The same with the shipped copy failing if it is read raw, under each spelling of the basename: the binding is
/// loaded, not the file (`misc/ieeetran` → IEEEtran, 2105.02087; the batch 61 alternate guard's case, now silent).
#[test]
fn subdir_class_binding_is_not_read_raw() {
  const READ_RAW: &str =
    "\\ProvidesClass{stub}\\errmessage{the shipped class was read raw}\\LoadClass{article}\n";
  for (class, file) in [
    ("misc/ieeetran", "misc/ieeetran.cls"),
    ("sub/IEEEtran", "sub/IEEEtran.cls"),
  ] {
    let (log, xml, status, _) = convert_files_with_status(
      &format!(
        "\\documentclass{{{class}}}\n\\begin{{document}}\n\\begin{{IEEEkeywords}}\nstars\n\\end{{IEEEkeywords}}\n\\end{{document}}\n"
      ),
      &[(file, READ_RAW)],
      Some("ar5iv.sty"),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    assert_eq!(status, "No obvious problems", "{class}: {log}");
    assert_element(
      &xml,
      "keywords",
      &[],
      "<keywords name=\"Index Terms:\u{a0}\">stars</keywords>",
    );
  }
}

/// `\usepackage{{makecell}}`: latex.ltx strips a lone brace group at each delimited argument the name passes —
/// the list as `\@fileswith@pti@ns`'s #3 (latex.ltx:18714) and `\zap@space`'s #1 (:18695), each item as
/// `\reserved@b`'s ##1 (:18727-18734) and `\@onefilewithoptions`'s #1 (:18740), four in all (`{{{{{xcolor}}}}}`) —
/// and a class name two (`\documentclass{{article}}`); the PIs are spelled as Perl's, the text without its braces
/// and with its whitespace (2605.12897, 2606.09700). Repro loader/braced_package_name.
#[test]
fn braced_package_name_loses_its_braces() {
  let tex = include_str!("../../../tools/perfect_kernel/repros/loader/braced_package_name.tex");
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for pi in [
    "<?latexml class=\"article\"?>",
    "<?latexml package=\"amsmath,  amssymb \"?>",
    "<?latexml package=\"makecell\"?>",
    "<?latexml package=\"xcolor\"?>",
  ] {
    assert!(xml.contains(pi), "{pi}: {xml}");
  }
  assert_element(
    &xml,
    "text",
    &["color=\"#FF0000\""],
    "<text color=\"#FF0000\" xml:id=\"p1.1.1\">C</text>",
  );
  assert_element(
    &xml,
    "td",
    &["xml:id=\"p1.1.2.1.1.2.1.1.1\""],
    "<td align=\"center\" class=\"ltx_nopad_l ltx_nopad_r\" xml:id=\"p1.1.2.1.1.2.1.1.1\">a</td>",
  );
  assert_element(
    &xml,
    "td",
    &["xml:id=\"p1.1.2.1.1.2.1.2.1\""],
    "<td align=\"center\" class=\"ltx_nopad_l ltx_nopad_r\" xml:id=\"p1.1.2.1.1.2.1.2.1\">b</td>",
  );
}

/// A binding for a file TeX Live once distributed (`FORMER_TEX_LIVE`: html.sty, aastex.cls, psfig.sty, scrpage2.sty,
/// cropmark.sty) answers `\IfFileExists` as that file, which TeX in the paper's era found (ruling 2026-10-15;
/// 1710.04900's harvard.sty asks for html.sty); a stand-in for an author's file does not (jmlr2e.sty, colt2025.cls,
/// agujournal2019.cls, colm2025_conference.sty, arxiv.sty). Repro loader/iffileexists_former_tex_live.
#[test]
fn iffileexists_finds_former_tex_live_files() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/loader/iffileexists_former_tex_live.tex");
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p xml:id=\"p1.1\">FFFFF\nAAAAA</p>");
}

/// `\IfFileExists{arxiv.sty}` is false when the paper ships no arxiv.sty, as is a versioned conference style's; a TeX
/// Live file is found (2606.27281). Repro loader/iffileexists_author_file_stand_in.
#[test]
fn iffileexists_skips_author_file_stand_ins() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/loader/iffileexists_author_file_stand_in.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p xml:id=\"p1.1\">ABSENT ABSENT FOUND</p>");
  // A shipped copy is found, and `\usepackage` then reads it under the binding (`localrawstyles`).
  let shipped = tex.replace("\\resa\\ \\resb\\ \\resc", "\\resa");
  let (log, xml) = convert_files_with(
    &shipped,
    &[("arxiv.sty", "\\ProvidesPackage{arxiv}\n")],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p xml:id=\"p1.1\">FOUND</p>");
}

/// The registered `.cls`/`.sty`/`.tex` bindings, by file name (`arxiv.sty`).
fn registered_bindings() -> Vec<String> {
  latexml_package::binding_names()
    .iter()
    .chain(latexml_contrib::binding_names())
    .map(|(name, ext)| format!("{name}.{ext}"))
    .collect()
}

/// Does TeX Live distribute `file`: kpathsea finds it outside the host's own trees, `TEXMFLOCAL` and `TEXMFHOME`
/// (where a host may keep Perl LaTeXML's `latexml.sty`; a distro's other trees, Debian's `/usr/share/texmf`, count).
fn in_tex_live(file: &str) -> bool {
  let kpsewhich = |args: &[&str]| {
    std::process::Command::new("kpsewhich")
      .args(args)
      .output()
      .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
      .unwrap_or_default()
  };
  // kpathsea's brace list and its output's OS path separator (`;` on Windows, where `:` follows a drive letter).
  static LOCAL: std::sync::OnceLock<Vec<std::path::PathBuf>> = std::sync::OnceLock::new();
  let local = LOCAL.get_or_init(|| {
    std::env::split_paths(&kpsewhich(&["-expand-path={$TEXMFLOCAL,$TEXMFHOME}"]))
      .filter(|tree| !tree.as_os_str().is_empty())
      .collect()
  });
  kpsewhich(&["-all", file])
    .lines()
    .map(std::path::Path::new)
    .any(|path| {
      // The file of that very name: a case-insensitive file system (Windows, macOS) finds TL's `IEEEconf.cls` for
      // `ieeeconf.cls`, which TeX Live does not distribute.
      path.file_name().is_some_and(|name| name == file)
        && !local.iter().any(|tree| path.starts_with(tree))
    })
}

/// The stand-ins a TeX Live after 2025 distributes: TL 2026's rasti.cls (rasti-journal) and, since 2026-07,
/// kbordermatrix.sty.
const ADDED_AFTER_2025: &[&str] = &["rasti.cls", "kbordermatrix.sty"];

/// The former TeX Live files TL 2025 still distributes: aguplus.cls, missing from the TL 2026 repository catalog.
const REMOVED_AFTER_2025: &[&str] = &["aguplus.cls"];

/// Every stand-in for an author's file, every former TeX Live file and every LaTeXML-own file
/// (`latexml_core::binding::author_files`) is a registered binding TeX Live 2025 does not distribute (kpathsea finds
/// none of them in its trees; it finds `article.cls`, so it is there to ask), and no name is on two lists. A later tree
/// may distribute a stand-in (`ADDED_AFTER_2025`); it still stands in, for the paper's copy (batch72a's tree_file row).
/// A former TeX Live file a later tree dropped (`REMOVED_AFTER_2025`) is still on TL 2025's.
#[test]
fn author_file_stand_ins_are_bindings_outside_tex_live() {
  use latexml_core::binding::author_files::{AUTHOR_FILE_STAND_INS, FORMER_TEX_LIVE, LATEXML_OWN};
  let registered = registered_bindings();
  assert!(
    in_tex_live("article.cls"),
    "kpsewhich must be on PATH, with a TeX Live tree"
  );
  let lists = [
    ("AUTHOR_FILE_STAND_INS", AUTHOR_FILE_STAND_INS.to_vec()),
    (
      "FORMER_TEX_LIVE",
      FORMER_TEX_LIVE.iter().map(|(file, _)| *file).collect(),
    ),
    ("LATEXML_OWN", LATEXML_OWN.to_vec()),
  ];
  let mut seen = std::collections::HashMap::new();
  for (list, files) in &lists {
    for file in files {
      assert!(
        registered.iter().any(|r| r == file),
        "{list}: {file} is no registered binding"
      );
      assert!(
        !in_tex_live(file)
          || (*list == "AUTHOR_FILE_STAND_INS" && ADDED_AFTER_2025.contains(file))
          || (*list == "FORMER_TEX_LIVE" && REMOVED_AFTER_2025.contains(file)),
        "{list}: {file} is a TeX Live file"
      );
      assert!(
        *list != "AUTHOR_FILE_STAND_INS"
          || latexml_core::binding::author_files::stands_in_for_an_author_file(file),
        "{file} does not stand in"
      );
      if let Some(other) = seen.insert(file.to_string(), *list) {
        panic!("{file} is on both {other} and {list}");
      }
    }
  }
  // A former TeX Live file answers `\IfFileExists` as one; a stand-in does not.
  assert!(latexml_core::binding::author_files::stands_in_for_an_author_file("arxiv.sty"));
  assert!(!latexml_core::binding::author_files::stands_in_for_an_author_file("html.sty"));
}

/// The reverse: every registered `.cls`/`.sty`/`.tex` binding outside TeX Live is a stand-in, a former TeX Live file
/// or LaTeXML's own, so a new binding for an author's file cannot answer `\IfFileExists` unlisted. "Outside TeX Live"
/// is TeX Live's own package list (`tlpkg/texlive.tlpdb`) where the tree has one; a distribution's split TeX Live has
/// none, and there a kpsewhich miss means "outside" only on a full install, so the test requires a file from each
/// collection the list's TeX Live bindings come from and skips visibly on a partial one (CI's apt set).
#[test]
fn every_binding_outside_tex_live_is_listed() {
  use latexml_core::binding::author_files::{AUTHOR_FILE_STAND_INS, FORMER_TEX_LIVE, LATEXML_OWN};
  let tlpdb = tex_live_runfiles();
  if tlpdb.is_none() && !latexml::util::test::check_requirements(FULL_TEX_LIVE) {
    return;
  }
  let distributed = |file: &str| match &tlpdb {
    Some(runfiles) => runfiles.contains(file),
    None => in_tex_live(file),
  };
  let listed = |file: &str| {
    AUTHOR_FILE_STAND_INS.contains(&file)
      || FORMER_TEX_LIVE.iter().any(|(former, _)| *former == file)
      || LATEXML_OWN.contains(&file)
  };
  let unlisted: Vec<String> = registered_bindings()
    .into_iter()
    .filter(|file| file.ends_with(".cls") || file.ends_with(".sty") || file.ends_with(".tex"))
    .filter(|file| !listed(file) && !distributed(file))
    .collect();
  assert!(
    unlisted.is_empty(),
    "bindings outside TeX Live on no list (latexml_core::binding::author_files): {unlisted:?}"
  );
}

/// One file of each distribution package (Debian's `texlive-*` split) holding a TeX Live file a binding is named
/// after: fonts-extra, pstricks, plain-generic, luatex, tipa, lang-korean, lang-japanese, latex-cjk-common, feynmf,
/// lang-other, lang-italian, lang-cjk, lang-arabic, tex-gyre, lmodern, publishers (CIF0, 2026-11-13).
const FULL_TEX_LIVE: &[&str] = &[
  "bbm.sty",
  "pstricks.sty",
  "tracklang.sty",
  "luacode.sty",
  "tipa.sty",
  "kotexutf.sty",
  "ascmac.sty",
  "CJK.sty",
  "feynmf.sty",
  "vntex.sty",
  "frontespizio.sty",
  "xeCJK.sty",
  "bidi.sty",
  "tgpagella.sty",
  "lmodern.sty",
  "aastex701.cls",
];

/// The base names of the run files in TeX Live's package database, `$TEXMFROOT/tlpkg/texlive.tlpdb` (a `runfiles`
/// block lists one path per line, indented by a space); `None` when the tree has none.
fn tex_live_runfiles() -> Option<std::collections::HashSet<String>> {
  let root = std::process::Command::new("kpsewhich")
    .arg("-var-value=TEXMFROOT")
    .output()
    .ok()?;
  let root = String::from_utf8_lossy(&root.stdout).trim().to_string();
  let tlpkg = std::path::Path::new(&root).join("tlpkg");
  // The installed `texlive.tlpdb` lists only what is INSTALLED: on a partial tree (CI's Windows `scheme-medium`)
  // pstricks or vntex would read as outside TeX Live. tlmgr's cached copy of the repository's catalog
  // (`texlive.tlpdb.main.<hash>`) lists all of it; the installed one does only on a `scheme-full` install.
  let catalog = std::fs::read_dir(&tlpkg).ok()?.flatten().find_map(|entry| {
    let name = entry.file_name();
    name
      .to_str()?
      .starts_with("texlive.tlpdb.main.")
      .then(|| std::fs::read_to_string(entry.path()).ok())?
  });
  let db = match catalog {
    Some(catalog) => catalog,
    None => std::fs::read_to_string(tlpkg.join("texlive.tlpdb"))
      .ok()
      .filter(|db| db.lines().any(|line| line == "name scheme-full"))?,
  };
  let mut in_runfiles = false;
  let mut runfiles = std::collections::HashSet::new();
  for line in db.lines() {
    match line.strip_prefix(' ') {
      Some(path) if in_runfiles => {
        if let Some(name) = path
          .split_whitespace()
          .next()
          .and_then(|p| p.rsplit('/').next())
        {
          runfiles.insert(name.to_string());
        }
      },
      Some(_) => {},
      None => in_runfiles = line.starts_with("runfiles"),
    }
  }
  Some(runfiles)
}

/// jfm's `lineno` option (lineno-FLM.sty at the start of the document) is the newer copies'; with the v1.25 copy
/// 2605.03843 ships it is an unused option, and nothing asks for a lineno-FLM.sty the paper does not have. Repro
/// loader/jfm_v125/jfm_old_copy_has_no_lineno_option.
#[test]
fn jfm_lineno_option_follows_the_shipped_copy() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/loader/jfm_v125/jfm_old_copy_has_no_lineno_option.tex"
  );
  let old = include_str!("../../../tools/perfect_kernel/repros/loader/jfm_v125/jfm.cls");
  let (log, xml) = convert_files_with(tex, &[("jfm.cls", old)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(xml.contains("Text no-lineno-FLM."), "{xml}");
  // A copy that declares the option loads the lineno-FLM.sty it comes with.
  let newer = old.replace(
    "\\DeclareOption{prodtf}",
    "\\newif\\iflineno\\DeclareOption{lineno}{\\linenotrue}\\DeclareOption{prodtf}",
  );
  let (log, xml) = convert_files_with(
    tex,
    &[
      ("jfm.cls", &newer),
      (
        "lineno-FLM.sty",
        "\\ProvidesPackage{lineno-FLM}\\newcommand\\flmmark{FLM}\n",
      ),
    ],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(xml.contains("Text FLM."), "{xml}");
}
