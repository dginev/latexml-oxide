//! Guards for RC2MISCFIX: a title-page deposit dropped for its errors closes the groups and local definitions it left
//! open (sect05.rs `run_title_page_deposit`, 2605.25168); a math node's xml:id survives the parse kludge's script
//! rebuild (parser.rs `new_script_node`, 2606.16622) and an XMText's rewrite into a table (math_cleanup.rs
//! `cleanup_xmtext`, 2606.17525), so every XMRef resolves.

use latexml::util::test::{error_count, warning_count};

macro_rules! repro {
  ($dir:literal, $name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $dir,
      "/",
      $name
    ))
  };
}

/// A side file: (name, content).
type File<'a> = (&'a str, &'a str);

/// `tex` (and `files`) converted by the binary in a directory of their own to `dest` (`t.xml` or `t.html`), as a
/// paper is: (log, output).
fn convert_to(tex: &str, files: &[File], dest: &str) -> (String, String) {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  for (name, content) in files {
    std::fs::write(workdir.path().join(name), content).expect("write a file");
  }
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      dest,
      "--nocomments",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  let out = std::fs::read_to_string(workdir.path().join(dest))
    .unwrap_or_else(|_| panic!("no {dest}: {log}"));
  (log, out)
}

/// Every `XMRef`'s `idref` in `xml`, each with the element whose xml:id it names, an `XMTok` with its text (`None`: it
/// dangles).
fn xmrefs(xml: &str) -> Vec<(String, Option<String>)> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  let xml_ns = "http://www.w3.org/XML/1998/namespace";
  doc
    .descendants()
    .filter(|n| n.tag_name().name() == "XMRef")
    .map(|r| {
      let idref = r.attribute("idref").expect("an XMRef's idref").to_string();
      let target = doc
        .descendants()
        .find(|n| n.attribute((xml_ns, "id")) == Some(idref.as_str()))
        .map(|n| match n.tag_name().name() {
          "XMTok" => format!("XMTok:{}", n.text().unwrap_or("")),
          name => name.to_string(),
        });
      (idref, target)
    })
    .collect()
}

/// A class's argument-taking `\@maketitle` errs and leaves a group open on the empty argument the deposit gives it
/// ("class": after its `\maketitle`'s replay is dropped; "document": under article's `\maketitle`, nothing replays
/// it). The deposit is dropped for its error, and so are its group and the definition made in it: after `\maketitle`
/// the group level and `\mtarglang` are as before, as pdflatex shows them (`AFTER=[1][undefined]`, 0 errors), with no
/// "open groups" Warning. The subtitle the deposit would print is lost with it: "document" says so (Warning
/// `frontmatter:unclaimed`).
#[test]
fn a_dropped_title_page_deposit_closes_what_it_opened() {
  let class = [(
    "mtarglang.cls",
    repro!("sectioning-frontmatter", "mtarglang.cls"),
  )];
  let rows: [(&str, &str, &[File], usize); 2] = [
    (
      "class",
      repro!(
        "sectioning-frontmatter",
        "maketitle_argument_deposit_dropped_for_an_error_leaves_no_group_open.tex"
      ),
      &class,
      0,
    ),
    (
      "document",
      repro!(
        "sectioning-frontmatter",
        "maketitle_argument_document_deposit_dropped_for_an_error_leaves_no_group_open.tex"
      ),
      &[],
      1,
    ),
  ];
  for (name, tex, files, warnings) in rows {
    let (log, xml) = convert_to(tex, files, "t.xml");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, warnings),
      "{name}: {log}"
    );
    assert!(log.contains("BEFORE=[1][undefined]"), "{name}: {log}");
    assert!(log.contains("AFTER=[1][undefined]"), "{name}: {log}");
    assert!(!log.contains("open groups"), "{name}: {log}");
    assert!(xml.contains("<title>T</title>"), "{name}: {xml}");
    assert_eq!(xml.matches("<p ").count(), 1, "{name}: {xml}");
    assert!(xml.contains(r#"<p xml:id="p1.1">Hi</p>"#), "{name}: {xml}");
  }
}

/// braket's `\braket{|\lambda_0|^2}`: its XMDual's content refers to the `^2` script, which the parse kludge rebuilds;
/// the id goes with the `2` it keeps, so both XMRefs resolve and post raises no `expected:id` (html5 0 errors).
#[test]
fn a_kludged_script_keeps_its_id() {
  let tex = repro!(
    "math-parse",
    "braket_script_kludge_keeps_the_scripts_id.tex"
  );
  let (log, xml) = convert_to(tex, &[], "t.xml");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    xmrefs(&xml),
    [
      ("p1.m1.1".to_string(), Some("XMApp".to_string())),
      ("p1.m1.2".to_string(), Some("XMTok:2".to_string())),
    ],
    "{xml}"
  );
  let (log, _) = convert_to(tex, &[], "t.html");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
}

/// A table in `split` math ("tabular": a `{tabular}`; "halign": ytableau's `\hbox{$\vbox{\halign…}$}`): the XMText
/// holding it becomes an XMArray that keeps its xml:id (not a plain `id`, nor a re-minted ".4b"), so the split's XMRef
/// to it resolves and post raises no `expected:id` (html5 0 errors).
#[test]
fn a_split_table_keeps_its_id() {
  let rows = [
    (
      "tabular",
      repro!("math-parse", "split_tabular_cell_keeps_its_xml_id.tex"),
    ),
    (
      "halign",
      repro!("math-parse", "split_halign_box_keeps_its_xml_id.tex"),
    ),
  ];
  for (name, tex) in rows {
    let (log, xml) = convert_to(tex, &[], "t.xml");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    let refs = xmrefs(&xml);
    assert!(!refs.is_empty(), "{name}: {xml}");
    assert!(
      refs.iter().all(|(_, target)| target.is_some()),
      "{name}: {refs:?} {xml}"
    );
    assert!(
      refs
        .iter()
        .any(|(_, target)| target.as_deref().is_some_and(|t| t == "XMArray")),
      "{name}: {refs:?}"
    );
    assert!(!xml.contains(" id=\""), "{name}: {xml}");
    let (log, _) = convert_to(tex, &[], "t.html");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
  }
  let (_, xml) = convert_to(rows[0].1, &[], "t.xml");
  assert!(
    xml.contains(r#"<XMArray vattach="middle" xml:id="S0.E1.m1.4">"#),
    "{xml}"
  );
}
