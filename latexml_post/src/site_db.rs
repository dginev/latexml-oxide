//! The database the documents of one site share, so that each can refer into the others (Perl's `--dbfile`).
//!
//! The file keeps each document's own entries apart, never one merged table. [`SiteDb::load`] merges the rows of the
//! OTHER documents, in the order they were first stored, into an ordinary [`ObjectDB`]: a scalar, or a list set whole
//! (an index entry's `phrases`), takes the later document's value; a hash is united; a list filled item by item
//! (`children`) gets what is new. The run writes on that view, where each entry keeps this document's writes apart
//! (`object_db/layer.rs`); its own scalars win there, its list items stand at its place in the order. [`SiteDb::finish`]
//! replaces this document's rows by those writes in one transaction. So a dropped label is gone, two processes never
//! write the same row, and no row depends on what another document stored.
//!
//! `SITE_ROOT` (Scan.pm:94, the first document scanned) has one owner: a document stored while another's row holds it
//! stores none, and is told so. What the file holds is outside input: a row that does not decode, another program's
//! file, a file that cannot be read or written is a Warning, and the run goes on.

use std::path::Path;

use rusqlite::{OptionalExtension, params, types::ValueRef};
use rustc_hash::FxHashMap as HashMap;

use crate::{
  object_db::{Entry, ObjectDB, StoredValue, Value, write_value_json},
  sqlite_store::{SqliteStore, StoreKind},
};

/// Bump when the tables or the rows' encoding change. Not 1, the number of the document cache and of the render
/// snapshot (`DBFILE_FORMAT_VERSION`): either, named by mistake, is reported as another version.
const SITE_DB_VERSION: i32 = 1_025_001;

const SCHEMA: &str = "
  CREATE TABLE IF NOT EXISTS documents(
    doc TEXT PRIMARY KEY NOT NULL, seq INTEGER NOT NULL UNIQUE, rootid TEXT, source TEXT);
  CREATE TABLE IF NOT EXISTS entries(
    doc TEXT NOT NULL, key TEXT NOT NULL, props TEXT NOT NULL, PRIMARY KEY(doc, key)) WITHOUT ROWID;
  CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);";

const SITE_ROOT: &str = "SITE_ROOT";

/// What [`SiteDb::load`] does with the rows this document stored before.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnRows {
  /// Left out: the document is scanned anew.
  Replaced,
  /// Laid over the others' (Perl's `--noscan`).
  Kept,
}

/// Where a label leads.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LabelTarget {
  /// An id of this document.
  Own(String),
  /// The id in the one other document that has the label.
  Other { doc: String, id: String },
  /// Several other documents have it, in the site's order.
  Several(Vec<(String, String)>),
}

/// What [`SiteDb::finish`] stored.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stored {
  pub entries:    usize,
  /// This document took itself for the site's root, and another was stored as such meanwhile: it has no parent yet,
  /// until it is scanned again.
  pub root_taken: bool,
}

/// A site's database, open for one document.
pub struct SiteDb {
  store:  SqliteStore,
  /// The site-relative destination of the document before any split, Perl's `DOCUMENT:` key.
  doc:    String,
  /// The stem of its source, by which another document may name it (xr's `\externaldocument`).
  source: String,
  known:  bool,
  /// Per `LABEL:` key, the other documents that define it and their ids.
  labels: HashMap<String, Vec<(String, String)>>,
}

impl SiteDb {
  /// Open `file`, made when there is none, for the document `doc` of source `source`.
  pub fn open(file: &Path, doc: &str, source: &str) -> Self {
    let kind = StoreKind {
      object:   "dbfile",
      name:     "site database",
      unusable: "this document sees no other document of the site, and is not stored for them",
      failed:   "this document is not stored for the others",
      lost:     ", and may see none of them",
    };
    SiteDb {
      store:  SqliteStore::open_as(kind, Some(file), SCHEMA, SITE_DB_VERSION),
      doc:    doc.to_string(),
      source: source.to_string(),
      known:  false,
      labels: HashMap::default(),
    }
  }

  /// Whether the file held this document at the last [`Self::load`].
  pub fn has_document(&self) -> bool { self.known }

  /// The site as this document sees it.
  pub fn load(&mut self, own: OwnRows) -> ObjectDB {
    let mut db = ObjectDB::new();
    self.labels.clear();
    self.known = false;
    let Some(rows) = self.store.read(read_rows) else {
      return db;
    };
    if rows.unreadable > 0 {
      self.warn_malformed(&format!(
        "{} rows are no text, or of no document it lists; they are ignored",
        rows.unreadable
      ));
    }
    let mut own_rows = Vec::new();
    let mut definers: HashMap<String, usize> = HashMap::default();
    let mut clashes = Clashes::default();
    let documents = rows.documents;
    let names: Vec<String> = documents.iter().map(|(doc, _)| doc.clone()).collect();
    for (n, (doc, rows)) in documents.into_iter().enumerate() {
      let mine = doc == self.doc;
      if mine {
        self.known = true;
        if own == OwnRows::Replaced {
          continue;
        }
      }
      let mut bad: Option<(usize, String)> = None;
      for (key, props) in rows {
        let row = match decode_row(&mut db, &key, &props) {
          Ok(row) => row,
          Err(e) => {
            bad.get_or_insert_with(|| (0, e.to_string())).0 += 1;
            continue;
          },
        };
        if mine {
          own_rows.push((key, row));
          continue;
        }
        if key.starts_with("ID:") && row.iter().any(|value| defines(&value.attr)) {
          match definers.get(&key) {
            Some(&first) => clashes.note(&names[first], &doc, &key),
            None => {
              definers.insert(key.clone(), n);
            },
          }
        } else if key.starts_with("LABEL:")
          && let Some(id) = row.iter().find(|value| value.attr == "id")
          && let Some(id) = id.value.as_str()
        {
          let targets = self.labels.entry(key.clone()).or_default();
          targets.push((doc.clone(), id.to_string()));
        }
        db.absorb_row(&key, row, self.known);
      }
      if let Some((count, first)) = bad {
        self.warn_malformed(&format!(
          "{count} rows of {doc} are ignored, the first: {first}"
        ));
      }
    }
    for (key, row) in own_rows {
      db.overlay_row(&key, row);
    }
    clashes.warn(&self.store);
    db
  }

  /// Where the `LABEL:` key `label` leads: into this document when it has the label, else into the others that do.
  /// `db` is the one [`Self::load`] gave.
  pub fn resolve_label(&self, db: &ObjectDB, label: &str) -> Option<LabelTarget> {
    let own = db.lookup(label).and_then(|entry| entry.own_value("id"));
    if let Some(id) = own.and_then(Value::as_str) {
      return Some(LabelTarget::Own(id.to_string()));
    }
    match self.labels.get(label)?.as_slice() {
      [(doc, id)] => Some(LabelTarget::Other {
        doc: doc.clone(),
        id:  id.clone(),
      }),
      several => Some(LabelTarget::Several(several.to_vec())),
    }
  }

  /// Store what this document wrote into `db` in place of its former rows, and close the file. `None`: nothing was
  /// stored, for a reason already reported.
  pub fn finish(mut self, db: &ObjectDB) -> Option<Stored> {
    let doc = self.doc.as_str();
    let rootid = db
      .lookup(&format!("DOCUMENT:{doc}"))
      .and_then(|entry| entry.own_value("id"))
      .and_then(Value::as_str);
    let source = self.source.as_str();
    let done = self.store.immediate(|tx, in_memory| {
      if in_memory {
        return Ok(None);
      }
      let mut stored = Stored {
        entries:    0,
        root_taken: false,
      };
      tx.execute("DELETE FROM entries WHERE doc = ?1", [doc])?;
      let root_elsewhere = tx
        .query_row("SELECT 1 FROM entries WHERE key = ?1", [SITE_ROOT], |_| {
          Ok(())
        })
        .optional()?
        .is_some();
      let mut insert = tx.prepare("INSERT INTO entries(doc, key, props) VALUES (?1, ?2, ?3)")?;
      for key in db.keys_iter() {
        let Some(entry) = db.lookup(key).filter(|entry| entry.is_own()) else {
          continue;
        };
        if key == SITE_ROOT && root_elsewhere {
          stored.root_taken = true;
          continue;
        }
        let props = encode_row(db, entry.own())
          .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        insert.execute(params![doc, key, props])?;
        stored.entries += 1;
      }
      drop(insert);
      tx.execute(
        "INSERT INTO documents(doc, seq, rootid, source)
         VALUES (?1, (SELECT coalesce(max(seq), 0) + 1 FROM documents), ?2, ?3)
         ON CONFLICT(doc) DO UPDATE SET rootid = excluded.rootid, source = excluded.source",
        params![doc, rootid, source],
      )?;
      tx.execute(
        "INSERT INTO meta(key, value) VALUES ('latexml_version', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [env!("CARGO_PKG_VERSION")],
      )?;
      Ok(Some((stored, own_clashes(tx, doc)?)))
    });
    let (stored, clashes) = done.flatten()?;
    clashes.warn(&self.store);
    Some(stored)
  }

  fn warn_malformed(&self, what: &str) {
    Warn!(
      "malformed",
      "dbfile_entry",
      "In the site database {}, {}",
      shown(&self.store),
      what
    );
  }
}

fn shown(store: &SqliteStore) -> String {
  store
    .file()
    .map_or_else(String::new, |file| file.display().to_string())
}

/// An id's entry is its document's own when it places it. Other documents only add to it: a child, its parent, a
/// property (`ltx:rdf`).
fn defines(attr: &str) -> bool { matches!(attr, "id" | "location") }

/// The ids two documents both define, per pair of documents: how many, and the first.
#[derive(Default)]
struct Clashes(std::collections::BTreeMap<(String, String), (usize, String)>);

impl Clashes {
  fn note(&mut self, a: &str, b: &str, key: &str) {
    let clash = self
      .0
      .entry((a.to_string(), b.to_string()))
      .or_insert_with(|| (0, key.to_string()));
    clash.0 += 1;
  }

  /// One Warning per pair, where Perl's later document silently overwrites the former's entries.
  fn warn(&self, store: &SqliteStore) {
    for ((a, b), (n, key)) in &self.0 {
      Warn!(
        "unexpected",
        "id",
        "{} and {} have {} ids in common in the site database {} ({} the first), so references to these may lead \
         to the wrong document; give each document an id of its own (--documentid)",
        a,
        b,
        n,
        shown(store),
        key.trim_start_matches("ID:")
      );
    }
  }
}

/// The ids `doc` defines that another document defines too.
fn own_clashes(conn: &rusqlite::Connection, doc: &str) -> rusqlite::Result<Clashes> {
  let mut clashes = Clashes::default();
  let mut shared = conn.prepare(
    "SELECT o.doc, o.key, o.props, m.props FROM entries o JOIN entries m ON m.doc = ?1 AND m.key = o.key
     WHERE o.doc <> ?1 AND o.key GLOB 'ID:*' ORDER BY o.doc, o.key",
  )?;
  let mut rows = shared.query([doc])?;
  while let Some(row) = rows.next()? {
    let defined = |props: ValueRef| {
      props
        .as_bytes()
        .ok()
        .and_then(|props| serde_json::from_slice::<serde_json::Value>(props).ok())
        .and_then(|props| Some(props.as_object()?.keys().any(|attr| defines(attr))))
        .unwrap_or(false)
    };
    if let (Ok(other), Ok(key)) = (row.get_ref(0)?.as_str(), row.get_ref(1)?.as_str())
      && defined(row.get_ref(2)?)
      && defined(row.get_ref(3)?)
    {
      clashes.note(other, doc, key);
    }
  }
  Ok(clashes)
}

/// The file's rows: per document, in the site's order, its keys and their encoded values.
#[derive(Default)]
struct Rows {
  documents:  Vec<(String, Vec<(String, String)>)>,
  /// Rows that are no text, or belong to no document.
  unreadable: usize,
}

/// All of it in one transaction: a document stored meanwhile is seen whole or not at all.
fn read_rows(conn: &rusqlite::Connection) -> rusqlite::Result<Rows> {
  let tx = conn.unchecked_transaction()?;
  let mut found = Rows::default();
  let mut index = HashMap::default();
  let mut documents = tx.prepare("SELECT doc FROM documents ORDER BY seq")?;
  let mut rows = documents.query([])?;
  while let Some(row) = rows.next()? {
    match row.get_ref(0)?.as_str() {
      Ok(doc) => {
        index.insert(doc.to_string(), found.documents.len());
        found.documents.push((doc.to_string(), Vec::new()));
      },
      Err(_) => found.unreadable += 1,
    }
  }
  let mut entries = tx.prepare("SELECT doc, key, props FROM entries ORDER BY doc, key")?;
  let mut rows = entries.query([])?;
  while let Some(row) = rows.next()? {
    let text = (
      row.get_ref(0)?.as_str(),
      row.get_ref(1)?.as_str(),
      row.get_ref(2)?.as_str(),
    );
    if let (Ok(doc), Ok(key), Ok(props)) = text
      && let Some(&n) = index.get(doc)
    {
      found.documents[n]
        .1
        .push((key.to_string(), props.to_string()));
    } else {
      found.unreadable += 1;
    }
  }
  Ok(found)
}

/// The encoding of [`ObjectDB::save_as`], but `{"a":…}` around a list set whole.
fn encode_row(db: &ObjectDB, own: &Entry) -> serde_json::Result<String> {
  let mut attrs: Vec<&str> = own.attributes().collect();
  attrs.sort_unstable();
  let mut out = vec![b'{'];
  for (n, attr) in attrs.into_iter().enumerate() {
    let Some(value) = own.get_value(attr) else {
      continue;
    };
    if n > 0 {
      out.push(b',');
    }
    serde_json::to_writer(&mut out, attr)?;
    out.push(b':');
    let assigned = matches!(value, Value::List(_)) && !own.collects(attr);
    if assigned {
      out.extend_from_slice(b"{\"a\":");
    }
    write_value_json(&mut out, db.xml_holder(), value)?;
    if assigned {
      out.push(b'}');
    }
  }
  out.push(b'}');
  Ok(String::from_utf8_lossy(&out).into_owned())
}

fn decode_row(db: &mut ObjectDB, key: &str, props: &str) -> Result<Vec<StoredValue>, String> {
  let parsed: serde_json::Value =
    serde_json::from_str(props).map_err(|e| format!("entry {key} is not valid JSON: {e}"))?;
  let serde_json::Value::Object(map) = parsed else {
    return Err(format!("entry {key} is not a JSON object"));
  };
  map
    .into_iter()
    .map(|(attr, encoded)| {
      let whole = encoded
        .as_object()
        .filter(|object| object.len() == 1)
        .and_then(|object| object.get("a"));
      let value = db.json_to_value(whole.unwrap_or(&encoded), key)?;
      let assigned = whole.is_some();
      Ok(StoredValue { attr, value, assigned })
    })
    .collect()
}

#[cfg(test)]
mod tests;
