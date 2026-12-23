//! The site database's rules, each on a file of its own: whole tables or whole entries are compared.

use std::{
  collections::BTreeMap,
  path::{Path, PathBuf},
};

use latexml_core::common::error::{LogStatus, get_status};
use rusqlite::Connection;

use super::*;

fn text(s: &str) -> Value { Value::from(s) }

fn open(file: &Path, doc: &str) -> SiteDb { SiteDb::open(file, doc, doc.trim_end_matches(".html")) }

/// Scan `doc` anew: `write` on the view of the others, stored.
fn scan(file: &Path, doc: &str, write: impl FnOnce(&mut ObjectDB)) -> Stored {
  let mut site = open(file, doc);
  let mut db = site.load(OwnRows::Replaced);
  write(&mut db);
  site.finish(&db).expect("stored")
}

/// The site as a document that is not in it sees it.
fn visit(file: &Path) -> ObjectDB { open(file, "visitor.html").load(OwnRows::Replaced) }

fn table(file: &Path) -> Vec<[String; 3]> {
  Connection::open(file)
    .unwrap()
    .prepare("SELECT doc, key, props FROM entries ORDER BY doc, key")
    .unwrap()
    .query_map([], |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]))
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

/// Every entry's merged values, encoded.
fn values(db: &ObjectDB) -> BTreeMap<String, String> {
  let encode = |entry: &Entry| {
    let mut attrs: Vec<&str> = entry.attributes().collect();
    attrs.sort_unstable();
    let mut out = Vec::new();
    for attr in attrs {
      out.extend_from_slice(attr.as_bytes());
      out.push(b'=');
      write_value_json(&mut out, db.xml_holder(), entry.get_value(attr).unwrap()).unwrap();
      out.push(b' ');
    }
    String::from_utf8(out).unwrap()
  };
  db.keys_iter()
    .map(|key| (key.clone(), encode(db.lookup(key).unwrap())))
    .collect()
}

fn children(db: &ObjectDB, key: &str) -> Vec<String> { db.lookup(key).unwrap().get_children() }

fn warnings() -> usize { get_status(LogStatus::Warning) }

fn errors() -> (usize, usize) { (get_status(LogStatus::Error), get_status(LogStatus::Fatal)) }

/// What Scan writes for a document: root and label, its sections, its place under the site's root.
fn scan_like(db: &mut ObjectDB, id: &str, location: &str, sections: &[&str], label: &str) {
  if db.lookup("SITE_ROOT").is_none() {
    db.register("SITE_ROOT", vec![("id", text(id))]);
  }
  let root = format!("ID:{id}");
  db.register(&root, vec![
    ("id", text(id)),
    ("location", text(location)),
    ("children", Value::List(vec![])),
  ]);
  for section in sections {
    db.register(&format!("ID:{section}"), vec![
      ("id", text(section)),
      ("location", text(location)),
      ("parent", text(id)),
    ]);
    let parent = db.lookup_mut(&root).unwrap();
    parent.push_new("children", vec![text(section)]);
  }
  if !label.is_empty() {
    db.register(label, vec![("id", text(sections[0]))]);
  }
  db.register(&format!("DOCUMENT:{location}"), vec![("id", text(id))]);
  let site = db.lookup("SITE_ROOT").unwrap().get_string("id").unwrap();
  let site = site.to_string();
  if site != id {
    db.register(&root, vec![("parent", text(&site))]);
    let parent = db.register(&format!("ID:{site}"), vec![]);
    parent.push_new("children", vec![text(id)]);
  }
}

/// A small generator (xorshift): the property runs over the same writes everywhere.
struct Random(u64);

impl Random {
  fn below(&mut self, n: u64) -> u64 {
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 7;
    self.0 ^= self.0 << 17;
    self.0 % n
  }
}

/// One write of a random kind, on `site` (a view) and `alone` (the same document with no site).
fn random_write(random: &mut Random, dbs: [&mut ObjectDB; 2]) {
  let key = format!("K{}", random.below(4));
  let n = random.below(2);
  let item = |v: u64| text(&format!("v{v}"));
  let (kind, v, w) = (random.below(9), random.below(5), random.below(5));
  for db in dbs {
    let entry = db.register(&key, vec![]);
    match kind {
      0 | 1 => entry.set_value(&format!("scalar{n}"), item(v)),
      2 => entry.set_value("scalar0", Value::Int(v as i64)),
      3 | 4 => entry.push_new(&format!("list{n}"), vec![item(v), item(w)]),
      5 => entry.set_value(&format!("list{n}"), Value::List(vec![])),
      6 => entry.set_value("phrases", Value::List(vec![item(v), item(v)])),
      7 => entry.note_association(&["referrers", &format!("v{v}")]),
      _ => entry.note_association(&["styles", &format!("v{v}"), &format!("v{w}")]),
    }
  }
}

/// Over random sites written in random order: a document's rows are what it would store alone, so no row depends on the
/// others; and the others' rows with this document's laid over them are the view the run ended with (the design's
/// `union(base, delta(base, now)) == now`).
#[test]
fn rows_are_this_documents_and_with_the_others_give_the_view_back() {
  let docs = ["a.html", "b.html", "c.html"];
  for seed in 1..=60 {
    let mut random = Random(0x9E37_79B9_7F4A_7C15 ^ (seed << 20));
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("site.db");
    let mut alone_rows: BTreeMap<&str, Vec<[String; 3]>> = BTreeMap::new();
    for _round in 0..6 {
      let doc = docs[random.below(3) as usize];
      let mut site = open(&file, doc);
      let mut db = site.load(OwnRows::Replaced);
      let mut alone = ObjectDB::new();
      for _ in 0..random.below(25) {
        random_write(&mut random, [&mut db, &mut alone]);
      }
      site.finish(&db).expect("stored");
      let mut rows: Vec<[String; 3]> = alone
        .keys_iter()
        .map(|key| {
          let row = encode_row(&alone, alone.lookup(key).unwrap()).unwrap();
          [doc.to_string(), key.clone(), row]
        })
        .collect();
      rows.sort();
      alone_rows.insert(doc, rows);
      assert_eq!(
        table(&file),
        alone_rows.values().flatten().cloned().collect::<Vec<_>>()
      );
      let again = open(&file, doc).load(OwnRows::Kept);
      assert_eq!(values(&again), values(&db), "seed {seed}");
      // What is collected stands for this document as for a visitor: in the site's order.
      let all = visit(&file);
      for key in all.keys_iter() {
        for attr in ["list0", "list1", "referrers", "styles"] {
          let value = |db: &ObjectDB| {
            let value = db.lookup(key).and_then(|entry| entry.get_value(attr));
            let mut out = Vec::new();
            write_value_json(&mut out, None, value.unwrap_or(&Value::Null)).unwrap();
            String::from_utf8(out).unwrap()
          };
          assert_eq!(value(&all), value(&db), "seed {seed} {key} {attr}");
        }
      }
    }
  }
}

/// A document stored a second time, scanned anew or not at all, leaves the same tables, its place in the order too.
#[test]
fn storing_twice_leaves_identical_rows() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let main = |db: &mut ObjectDB| scan_like(db, "main", "main.html", &["main.S1", "main.S2"], "");
  scan(&file, "main.html", main);
  scan(&file, "A.html", |db| {
    scan_like(db, "A", "A.html", &["A.S1"], "LABEL:a")
  });
  let documents = || -> Vec<(String, i64, String, String)> {
    let conn = Connection::open(&file).unwrap();
    let mut rows = conn
      .prepare("SELECT doc, seq, rootid, source FROM documents ORDER BY seq")
      .unwrap();
    let rows = rows
      .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
      .unwrap();
    rows.collect::<Result<_, _>>().unwrap()
  };
  let first = (table(&file), documents());
  scan(&file, "main.html", main);
  assert_eq!((table(&file), documents()), first);
  let mut site = open(&file, "main.html");
  let db = site.load(OwnRows::Kept);
  assert!(site.has_document());
  site.finish(&db).unwrap();
  assert_eq!((table(&file), documents()), first);
  assert_eq!(first.1, [
    ("main.html".into(), 1, "main".into(), "main".into()),
    ("A.html".into(), 2, "A".into(), "A".into())
  ]);
  assert_eq!((warnings(), errors()), (0, (0, 0)));
}

/// A document's list stands at the document's place, also when it is scanned again after the later ones: main's own
/// sections before the document that became its child (Perl's `children` after two prescans).
#[test]
fn a_rescan_keeps_the_sites_order() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let main = |db: &mut ObjectDB| scan_like(db, "main", "main.html", &["main.S1", "main.S2"], "");
  scan(&file, "main.html", main);
  scan(&file, "A.html", |db| {
    scan_like(db, "A", "A.html", &["A.S1"], "")
  });
  let order = ["main.S1", "main.S2", "A"];
  assert_eq!(children(&visit(&file), "ID:main"), order);
  assert_eq!(
    children(&open(&file, "main.html").load(OwnRows::Kept), "ID:main"),
    order
  );
  let mut again = open(&file, "main.html").load(OwnRows::Replaced);
  assert_eq!(children(&again, "ID:main"), ["A"]);
  main(&mut again);
  assert_eq!(children(&again, "ID:main"), order);
}

/// A document stored again without a label drops it; split and then whole again, it leaves no page behind.
#[test]
fn a_document_stored_again_leaves_nothing_stale() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  scan(&file, "main.html", |db| {
    scan_like(db, "main", "main.html", &["main.S1"], "");
    let label = db.register("LABEL:eq", vec![]);
    label.note_association(&["referrers", "main.S1"]);
  });
  scan(&file, "A.html", |db| {
    scan_like(db, "A", "A.html", &["A.S1"], "LABEL:eq");
    db.register("ID:A.S1", vec![("location", text("A.S1.html"))]);
    db.register("DOCUMENT:A.S1.html", vec![("id", text("A.S1"))]);
  });
  let site = visit(&file);
  assert_eq!(
    site.lookup("LABEL:eq").unwrap().get_string("id"),
    Some("A.S1")
  );
  assert!(site.lookup("DOCUMENT:A.S1.html").is_some());
  scan(&file, "A.html", |db| {
    scan_like(db, "A", "A.html", &["A.S1"], "")
  });
  let site = visit(&file);
  let label = site.lookup("LABEL:eq").unwrap();
  assert_eq!(label.attributes().collect::<Vec<_>>(), ["referrers"]);
  assert!(site.lookup("DOCUMENT:A.S1.html").is_none());
  assert_eq!(
    site.lookup("ID:A.S1").unwrap().get_string("location"),
    Some("A.html")
  );
}

/// Two documents that write the same value both store it, so one of them dropping it leaves the other's: a delta
/// against the view stored nothing for the second. An index entry's phrases, one per level, stay one list when the
/// documents mark them up differently.
#[test]
fn a_value_two_documents_give_outlives_either() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let term = |phrase: &'static str, pid: &'static str| {
    move |db: &mut ObjectDB| {
      db.register("GLOSSARY:g:x", vec![("phrase:label", text("X"))]);
      let phrases = Value::List(vec![text(phrase), text("sub")]);
      let mark = db.register("INDEX:a:sub", vec![("phrases", phrases)]);
      mark.note_association(&["referrers", pid, "normal"]);
    }
  };
  scan(&file, "a.html", term("a", "A.p1"));
  scan(&file, "b.html", term("A", "B.p1"));
  let index = |db: &ObjectDB| values(db)["INDEX:a:sub"].clone();
  assert_eq!(
    index(&visit(&file)),
    r#"phrases={"l":[{"s":"A"},{"s":"sub"}]} referrers={"h":{"A.p1":{"h":{"normal":{"b":true}}},"B.p1":{"h":{"normal":{"b":true}}}}} "#
  );
  scan(&file, "a.html", |_| {});
  let site = visit(&file);
  assert_eq!(values(&site)["GLOSSARY:g:x"], r#"phrase:label={"s":"X"} "#);
  assert_eq!(
    index(&site),
    r#"phrases={"l":[{"s":"A"},{"s":"sub"}]} referrers={"h":{"B.p1":{"h":{"normal":{"b":true}}}}} "#
  );
}

/// Stored XML comes back as the same nodes, and is not taken for this document's own.
#[test]
fn stored_xml_stays_its_documents() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let title = r#"<ltx:title xmlns:ltx="http://dlmf.nist.gov/LaTeXML">On <ltx:emph>α</ltx:emph> &amp; <m:mi xmlns:m="http://www.w3.org/1998/Math/MathML">x</m:mi></ltx:title>"#;
  scan(&file, "a.html", |db| {
    let doc = libxml::parser::Parser::default()
      .parse_string(title)
      .unwrap();
    let node = db.adopt_xml(&doc.get_root_element().unwrap()).unwrap();
    db.register("ID:a", vec![("title", node)]);
  });
  let first = table(&file);
  scan(&file, "b.html", |db| {
    assert_eq!(
      db.lookup("ID:a")
        .unwrap()
        .get_xml("title")
        .unwrap()
        .get_content(),
      "On α & x"
    );
    assert!(!db.lookup("ID:a").unwrap().is_own());
    db.register("ID:b", vec![]);
  });
  let rows = table(&file);
  assert_eq!(rows[..1], first[..]);
  assert_eq!(rows[1..], [[
    "b.html".to_string(),
    "ID:b".into(),
    "{}".into()
  ]]);
  let site = visit(&file);
  let node = site.lookup("ID:a").unwrap().get_xml("title").unwrap();
  assert_eq!(site.xml_holder().unwrap().node_to_string(node), title);
}

/// An id two documents define is one Warning per pair, naming both, when the second is stored and when a third reads
/// them; a document that only adds to another's entry (a child, a property) clashes with nothing. A label both define
/// leads into the document itself, else is left to the caller.
#[test]
fn shared_ids_are_reported_and_labels_prefer_their_document() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  scan(&file, "main.html", |db| {
    scan_like(db, "main", "main.html", &["main.S1"], "LABEL:intro")
  });
  scan(&file, "A.html", |db| {
    scan_like(db, "A", "A.html", &["A.S1"], "LABEL:intro");
    db.register("LABEL:only", vec![("id", text("A.S1"))]);
    db.register("ID:main.S1", vec![("creator", text("me"))]);
  });
  assert_eq!(warnings(), 0);
  let target = |doc: &str, label: &str| {
    let mut site = open(&file, doc);
    let db = site.load(OwnRows::Kept);
    site.resolve_label(&db, label)
  };
  let other = |id: &str| LabelTarget::Other {
    doc: "A.html".into(),
    id:  id.into(),
  };
  assert_eq!(
    target("main.html", "LABEL:intro"),
    Some(LabelTarget::Own("main.S1".into()))
  );
  assert_eq!(
    target("A.html", "LABEL:intro"),
    Some(LabelTarget::Own("A.S1".into()))
  );
  assert_eq!(target("main.html", "LABEL:only"), Some(other("A.S1")));
  assert_eq!(target("main.html", "LABEL:none"), None);
  let both = vec![
    ("main.html".into(), "main.S1".into()),
    ("A.html".into(), "A.S1".into()),
  ];
  assert_eq!(
    target("visitor.html", "LABEL:intro"),
    Some(LabelTarget::Several(both))
  );
  // A label this document only refers to is not its own.
  let mut site = open(&file, "B.html");
  let mut db = site.load(OwnRows::Replaced);
  db.register("LABEL:only", vec![])
    .note_association(&["referrers", "B.p1"]);
  assert_eq!(site.resolve_label(&db, "LABEL:only"), Some(other("A.S1")));
  assert_eq!(warnings(), 0);

  scan(&file, "C.html", |db| {
    scan_like(db, "A", "C.html", &["A.S1"], "")
  });
  assert_eq!(warnings(), 1);
  visit(&file);
  assert_eq!((warnings(), errors()), (2, (0, 0)));
}

/// Two documents scanned before either is stored both take themselves for the root: the second stores no root and is
/// told so; scanned again, it is the first's child, and no two documents are each other's parent.
#[test]
fn a_site_has_one_root() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let write = |doc: &str, db: &mut ObjectDB| scan_like(db, doc, &format!("{doc}.html"), &[], "");
  let mut runs = Vec::new();
  for doc in ["a", "b"] {
    let mut site = open(&file, &format!("{doc}.html"));
    let mut db = site.load(OwnRows::Replaced);
    write(doc, &mut db);
    runs.push((site, db));
  }
  let taken: Vec<bool> = runs
    .into_iter()
    .map(|(site, db)| site.finish(&db).unwrap().root_taken)
    .collect();
  assert_eq!(taken, [false, true]);
  for doc in ["b", "a"] {
    assert!(!scan(&file, &format!("{doc}.html"), |db| write(doc, db)).root_taken);
  }
  let site = visit(&file);
  assert_eq!(
    site.lookup("SITE_ROOT").unwrap().get_string("id"),
    Some("a")
  );
  assert_eq!(site.lookup("ID:b").unwrap().get_string("parent"), Some("a"));
  assert!(!site.lookup("ID:a").unwrap().has_value("parent"));
  assert_eq!(children(&site, "ID:a"), ["b"]);
}

/// Rows from outside: parents in a circle load as they are; a row that does not decode, is no text or is of no listed
/// document is skipped with a Warning, and the rows beside it are read.
#[test]
fn broken_rows_are_skipped_and_a_cycle_loads() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  scan(&file, "a.html", |db| {
    db.register("ID:x", vec![("id", text("x")), ("parent", text("y"))]);
    db.register("ID:y", vec![("id", text("y")), ("parent", text("x"))]);
  });
  let deep = format!(
    r#"{{"v":{}null{}}}"#,
    r#"{"l":["#.repeat(5000),
    "]}".repeat(5000)
  );
  let rows = [
    ("'a.html'", "'B1'", "'{'".to_string()),
    ("'a.html'", "'B2'", "'[]'".to_string()),
    ("'a.html'", "'B3'", r#"'{"v":{"q":1}}'"#.to_string()),
    (
      "'a.html'",
      "'B4'",
      r#"'{"v":{"a":{"a":{"l":[]}}}}'"#.to_string(),
    ),
    ("'a.html'", "'B5'", format!("'{deep}'")),
    ("'a.html'", "'B6'", "x'ff00'".to_string()),
    ("'gone.html'", "'B7'", "'{}'".to_string()),
  ];
  let conn = Connection::open(&file).unwrap();
  for (doc, key, props) in &rows {
    let sql = format!("INSERT INTO entries VALUES ({doc}, {key}, {props})");
    conn.execute(&sql, []).unwrap();
  }
  drop(conn);
  let site = visit(&file);
  let expected = [
    (
      "ID:x".to_string(),
      r#"id={"s":"x"} parent={"s":"y"} "#.to_string(),
    ),
    (
      "ID:y".to_string(),
      r#"id={"s":"y"} parent={"s":"x"} "#.to_string(),
    ),
  ];
  assert_eq!(values(&site), BTreeMap::from(expected));
  // One Warning for the five rows that do not decode, one for the two that cannot be placed.
  assert_eq!((warnings(), errors()), (2, (0, 0)));
}

/// Every file that cannot be the site's is left as it is (SQLite's own recovery aside), with no file beside it: one Warning, an empty
/// view, nothing stored, no Error. So is one of our version without our tables, but for its journal mode.
#[test]
fn an_unusable_file_is_a_warning_and_stays_as_it_is() {
  let dir = tempfile::tempdir().unwrap();
  let database = |name: &str, sql: &str| {
    let file = dir.path().join(name);
    Connection::open(&file).unwrap().execute_batch(sql).unwrap();
    file
  };
  let bytes = |name: &str, bytes: &[u8]| {
    let file = dir.path().join(name);
    std::fs::write(&file, bytes).unwrap();
    file
  };
  let snapshot = dir.path().join("render.db");
  ObjectDB::new().save_as(&snapshot).unwrap();
  let good = dir.path().join("good.db");
  scan(&good, "a.html", |db| {
    db.register("ID:a", vec![("id", text("a"))]);
  });
  let mut cut = std::fs::read(&good).unwrap();
  cut.truncate(cut.len() / 2);
  let files = [
    bytes("garbage.db", &[0x5a; 9000]),
    bytes(
      "berkeley.db",
      b"\0\x05\x31\x62 a Berkeley DB file, Perl's own ObjectDB",
    ),
    bytes("cut.db", &cut),
    database(
      "foreign.db",
      "CREATE TABLE notes(t TEXT); INSERT INTO notes VALUES ('mine');",
    ),
    database(
      "foreign_wal.db",
      "PRAGMA journal_mode = WAL; CREATE TABLE notes(t TEXT);",
    ),
    database(
      "versioned.db",
      "CREATE TABLE notes(t TEXT); PRAGMA user_version = 7;",
    ),
    database(
      "newer.db",
      "CREATE TABLE documents(doc TEXT); PRAGMA user_version = 1025002;",
    ),
    database("views.db", "CREATE VIEW mine AS SELECT 1;"),
    database("empty_shell.db", "PRAGMA user_version = 1025001;"),
    snapshot,
  ];
  let listing = || {
    let mut names: Vec<_> = std::fs::read_dir(dir.path())
      .unwrap()
      .map(|e| e.unwrap().file_name())
      .collect();
    names.sort();
    names
  };
  let names = listing();
  for file in files {
    let (before, warned) = (std::fs::read(&file).unwrap(), warnings());
    let mut site = open(&file, "a.html");
    let mut db = site.load(OwnRows::Kept);
    assert_eq!((db.len(), site.has_document()), (0, false), "{file:?}");
    db.register("ID:a", vec![("id", text("a"))]);
    assert_eq!(site.finish(&db), None, "{file:?}");
    assert_eq!((warnings() - warned, errors()), (1, (0, 0)), "{file:?}");
    let unchanged = std::fs::read(&file).unwrap() == before;
    assert!(
      unchanged || file.ends_with("empty_shell.db"),
      "{file:?} changed"
    );
    assert_eq!(listing(), names, "{file:?}");
  }
}

/// A foreign database whose program left its last writes in the `-wal` file keeps both files as they are.
#[test]
fn a_foreign_wal_is_not_folded_in() {
  let dir = tempfile::tempdir().unwrap();
  let (made, file) = (dir.path().join("made.db"), dir.path().join("left.db"));
  let holder = Connection::open(&made).unwrap();
  holder
    .execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE notes(t TEXT);")
    .unwrap();
  let wal = |file: &Path| PathBuf::from(format!("{}-wal", file.display()));
  std::fs::copy(&made, &file).unwrap();
  std::fs::copy(wal(&made), wal(&file)).unwrap();
  let before = [
    std::fs::read(&file).unwrap(),
    std::fs::read(wal(&file)).unwrap(),
  ];
  assert_eq!(open(&file, "a.html").load(OwnRows::Kept).len(), 0);
  assert!(
    [
      std::fs::read(&file).unwrap(),
      std::fs::read(wal(&file)).unwrap()
    ] == before
  );
  assert_eq!(warnings(), 1);
}

/// No folder, a read-only folder, a read-only file (read, and not written), a folder or a FIFO in the file's place.
#[cfg(unix)]
#[test]
fn an_unwritable_place_is_a_warning() {
  use std::os::unix::fs::PermissionsExt;
  let dir = tempfile::tempdir().unwrap();
  let run = |file: &Path| {
    let warned = warnings();
    let mut site = open(file, "b.html");
    let mut db = site.load(OwnRows::Replaced);
    let seen = db.len();
    db.register("ID:b", vec![("id", text("b"))]);
    let stored = site.finish(&db).is_some();
    assert_eq!(errors(), (0, 0));
    (seen, stored, warnings() - warned)
  };
  assert_eq!(run(&dir.path().join("none/site.db")), (0, false, 1));
  assert_eq!(run(dir.path()), (0, false, 1));
  let fifo = dir.path().join("fifo");
  assert!(
    std::process::Command::new("mkfifo")
      .arg(&fifo)
      .status()
      .unwrap()
      .success()
  );
  assert_eq!(run(&fifo), (0, false, 1));

  let mode = |path: &Path, mode| {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap()
  };
  let locked = dir.path().join("locked");
  std::fs::create_dir(&locked).unwrap();
  let file = locked.join("site.db");
  scan(&file, "a.html", |db| {
    db.register("ID:a", vec![("id", text("a"))]);
  });
  let before = std::fs::read(&file).unwrap();
  mode(&file, 0o444);
  if std::fs::OpenOptions::new().write(true).open(&file).is_ok() {
    eprintln!("SKIP: a read-only file is writable here (root)");
    return;
  }
  assert_eq!(run(&file), (1, false, 1));
  mode(&file, 0o644);
  mode(&locked, 0o555);
  assert_eq!(run(&locked.join("new.db")), (0, false, 1));
  let (_, stored, warned) = run(&file);
  assert_eq!((stored, warned), (false, 1));
  mode(&locked, 0o755);
  assert!(std::fs::read(&file).unwrap() == before);
}

/// Ten writers released together, eight on documents of their own and two on a ninth: each stores its document whole.
fn check_crowd(file: &Path) {
  let conn = Connection::open(file).unwrap();
  let check: String = conn
    .query_row("PRAGMA integrity_check", [], |row| row.get(0))
    .unwrap();
  let roots: i64 = conn
    .query_row(
      "SELECT count(*) FROM entries WHERE key = 'SITE_ROOT'",
      [],
      |row| row.get(0),
    )
    .unwrap();
  assert_eq!((check.as_str(), roots), ("ok", 1));
  drop(conn);
  let site = visit(file);
  for n in 0..9 {
    let location = format!("d{n}.html");
    let root = site
      .lookup(&format!("DOCUMENT:{location}"))
      .expect("the document is there");
    assert_eq!(root.get_string("id"), Some(format!("d{n}").as_str()));
    for s in 1..=40 {
      let section = site
        .lookup(&format!("ID:d{n}.S{s}"))
        .expect("its sections are there");
      assert_eq!(section.get_string("location"), Some(location.as_str()));
    }
    let common = site.lookup("LABEL:common").unwrap().get_value("referrers");
    assert!(matches!(common, Some(Value::Hash(all)) if all.contains_key(&format!("d{n}"))));
  }
  assert_eq!(
    table(file)
      .iter()
      .filter(|row| row[1].starts_with("ID:") && row[1].contains(".S"))
      .count(),
    360
  );
}

fn crowd_member(file: &Path, k: usize) {
  let id = format!("d{}", k.min(8));
  let sections: Vec<String> = (1..=40).map(|s| format!("{id}.S{s}")).collect();
  let sections: Vec<&str> = sections.iter().map(String::as_str).collect();
  let location = format!("{id}.html");
  for _ in 0..5 {
    scan(file, &location, |db| {
      scan_like(db, &id, &location, &sections, "");
      db.register("LABEL:common", vec![])
        .note_association(&["referrers", &id]);
    });
  }
  assert_eq!((warnings(), errors()), (0, (0, 0)));
}

#[test]
fn threads_store_together() {
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let start = std::sync::Barrier::new(10);
  std::thread::scope(|scope| {
    for k in 0..10 {
      let (file, start) = (&file, &start);
      scope.spawn(move || {
        start.wait();
        crowd_member(file, k);
      });
    }
  });
  check_crowd(&file);
}

/// The test runs itself as each process.
#[test]
fn processes_store_together() {
  const NAME: &str = "site_db::tests::processes_store_together";
  if let Ok(member) = std::env::var("SITE_DB_TEST_MEMBER") {
    let (k, file) = member.split_once('|').unwrap();
    let go = Path::new(file).with_extension("go");
    let start = std::time::Instant::now();
    while !go.exists() {
      assert!(start.elapsed() < std::time::Duration::from_secs(30));
      std::thread::sleep(std::time::Duration::from_micros(200));
    }
    return crowd_member(Path::new(file), k.parse().unwrap());
  }
  let dir = tempfile::tempdir().unwrap();
  let file = dir.path().join("site.db");
  let members: Vec<_> = (0..10)
    .map(|k| {
      std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", NAME, "--test-threads=1"])
        .env("SITE_DB_TEST_MEMBER", format!("{k}|{}", file.display()))
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap()
    })
    .collect();
  std::thread::sleep(std::time::Duration::from_millis(200));
  std::fs::write(file.with_extension("go"), b"").unwrap();
  for mut member in members {
    assert!(member.wait().unwrap().success());
  }
  check_crowd(&file);
}
