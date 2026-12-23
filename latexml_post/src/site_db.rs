//! The database the documents of one site share, so that each can refer into the others (Perl's `--dbfile`).
//!
//! The file keeps each document's own entries apart, never one merged table: what its scan stored (`entries`), and
//! what its last render added (`rendered`: the entries of a bibliography made from a `.bib`), which a later scan
//! leaves until the next render. [`SiteDb::load`] merges the rows of the OTHER documents, in the order they were first
//! stored, into an ordinary [`ObjectDB`]: a scalar, or a list set whole (an index entry's `phrases`), takes the later
//! document's value; a hash is united; a list filled item by item (`children`) gets what is new. The run writes on that
//! view, where each entry keeps this document's writes apart (`object_db/layer.rs`); its own scalars win there, its
//! list items stand at its place in the order. [`SiteDb::store`] replaces this document's rows by those writes in one
//! transaction. So a dropped label is gone, two processes never write the same row, and no row depends on what another
//! document stored. `site_db/view.rs` tells apart the ids two documents share, and gives the labels of a document this
//! one declares (`\externaldocument`) the names they have here.
//!
//! Every walk through the view ends: `ObjectDB::cut_cycles` leaves no circle in it, and the only links made later,
//! [`SiteDb::hang`]'s and those of an index's entries (`ObjectDB::set_parent`), close none. A Scan writes its own db.
//!
//! `SITE_ROOT` (Scan.pm:94, the first document scanned) has one owner: a document stored while another's row holds it
//! stores none, and is told so. What the file holds is outside input: a row that does not decode, another program's
//! file, a file that cannot be read or written is a Warning, and the run goes on.

use std::path::Path;

use latexml_core::util::pathname;
use rusqlite::{OptionalExtension, params, types::ValueRef};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

mod sources;
mod view;

use self::{
  sources::Sources,
  view::{DocumentRows, Import, Names},
};
use crate::{
  external_documents::{DECLARATIONS, ExternalDocument},
  object_db::{Entry, ObjectDB, SITE_DOCUMENT, StoredValue, Value, write_value_json},
  sqlite_store::{SqliteStore, StoreKind},
};

/// Bump when the tables or the rows' encoding change. Not 1, the number of the document cache and of the render
/// snapshot (`DBFILE_FORMAT_VERSION`): either, named by mistake, is reported as another version.
const SITE_DB_VERSION: i32 = 1_025_004;

const SCHEMA: &str = "
  CREATE TABLE IF NOT EXISTS documents(
    doc TEXT PRIMARY KEY NOT NULL, seq INTEGER NOT NULL UNIQUE, rootid TEXT, source TEXT, folder TEXT,
    source_folder TEXT);
  CREATE TABLE IF NOT EXISTS entries(
    doc TEXT NOT NULL, key TEXT NOT NULL, props TEXT NOT NULL, PRIMARY KEY(doc, key)) WITHOUT ROWID;
  CREATE TABLE IF NOT EXISTS rendered(
    doc TEXT NOT NULL, key TEXT NOT NULL, props TEXT NOT NULL, PRIMARY KEY(doc, key)) WITHOUT ROWID;
  CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);";

const SITE_ROOT: &str = "SITE_ROOT";

/// On a `LABEL:` or `BIBLABEL:` entry: another document's, which this one declares (`\externaldocument`).
pub(crate) const IMPORTED: &str = "imported";

/// What [`SiteDb::load`] does with the rows this document stored before.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnRows {
  /// Left out: the document is scanned anew.
  Replaced,
  /// Laid over the others', as its scan left them (Perl's `--noscan`).
  Kept,
}

/// Which of its writes a document stores.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
  /// All of them, after its scan.
  Scan,
  /// What came to them since: the render's.
  Render,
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

/// What [`SiteDb::store`] stored.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stored {
  pub entries:    usize,
  /// This document took itself for the site's root, and another was stored as such meanwhile: it has no parent yet,
  /// until it is scanned again.
  pub root_taken: bool,
}

/// What a document is, besides its name in the site: a run that finds another there would share its entry.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Origin {
  /// The stem of its source, by which another document may name it (xr's `\externaldocument`).
  pub source:        String,
  /// The site's folder, its destination being relative to it, from the database's folder.
  pub folder:        Option<String>,
  /// The folder of its source, from the database's folder; `None` where the source has no place of its own (standard
  /// input, an archive).
  pub source_folder: Option<String>,
}

/// A site's database, open for one document.
pub struct SiteDb {
  store:           SqliteStore,
  /// The site-relative destination of the document before any split, Perl's `DOCUMENT:` key.
  doc:             String,
  origin:          Origin,
  known:           bool,
  /// The file held another document under this one's name.
  taken:           bool,
  /// Per `LABEL:` and `BIBLABEL:` key, the other documents that define it and their ids.
  labels:          HashMap<String, Vec<(String, String)>>,
  /// The ids other documents hold under their own name in the last view.
  others:          HashMap<String, usize>,
  /// Where the documents' sources are, and this one among them.
  sources:         (Sources, usize),
  /// Whether this document declares itself (`\externaldocument`).
  declares_itself: bool,
  /// Per page of another document, that document.
  pages:           HashMap<String, String>,
  /// This document's rows as its scan stored them.
  scan:            HashMap<String, String>,
  /// What was said of the file already.
  warned:          Vec<String>,
}

impl SiteDb {
  /// Open `file`, made when there is none, for the document `doc`.
  pub fn open(file: &Path, doc: &str, origin: Origin) -> Self {
    let kind = StoreKind {
      object:   "dbfile",
      name:     "site database",
      unusable: "this document sees no other document of the site, and is not stored for them",
      failed:   "this document is not stored for the others",
      lost:     ", and may see none of them",
    };
    SiteDb {
      store: SqliteStore::open_as(kind, Some(file), SCHEMA, SITE_DB_VERSION),
      doc: doc.to_string(),
      origin,
      known: false,
      taken: false,
      labels: HashMap::default(),
      others: HashMap::default(),
      sources: (Sources::default(), 0),
      declares_itself: false,
      pages: HashMap::default(),
      scan: HashMap::default(),
      warned: Vec::new(),
    }
  }

  /// Whether the file held this document at the last [`Self::load`].
  pub fn has_document(&self) -> bool { self.known }

  /// The site as this document sees it.
  pub fn load(&mut self, own: OwnRows) -> ObjectDB { self.view(own, None) }

  /// The site as this document sees it with the entries it made in `own`: a scan of it alone, or an earlier view whose
  /// new ids are another document's too ([`Self::shares_ids`]).
  pub fn load_with(&mut self, own: &ObjectDB) -> ObjectDB {
    let rows = own_rows(own).unwrap_or_else(|e| {
      self.warn_malformed(&format!("this document's entries cannot be stored: {e}"));
      Vec::new()
    });
    self.view(OwnRows::Replaced, Some(rows))
  }

  /// `made`: this document's rows, in place of those the file holds.
  fn view(&mut self, own: OwnRows, made: Option<Vec<(String, String)>>) -> ObjectDB {
    let mut db = ObjectDB::new();
    let found = self.store.read(read_rows).unwrap_or_default();
    if found.unreadable > 0 {
      self.warn_malformed(&format!(
        "{} rows are no text, or of no document it lists; they are ignored",
        found.unreadable
      ));
    }
    let place = found.documents.iter().position(|doc| doc.name == self.doc);
    self.known = place.is_some();
    if let Some(origin) = place.and_then(|n| found.documents[n].origin.as_ref()) {
      self.check_origin(origin);
    }
    let mut documents: Vec<DocumentRows> = Vec::new();
    for (n, mut document) in found.documents.into_iter().enumerate() {
      let rows = if place != Some(n) {
        document.scan.append(&mut document.render);
        document.scan
      } else if own == OwnRows::Kept && made.is_none() {
        self.scan = document.scan.iter().cloned().collect();
        document.scan
      } else {
        Vec::new()
      };
      let rows = self.decode(&mut db, rows, &document.name);
      let origin = if place == Some(n) {
        self.origin.clone()
      } else {
        document.origin.unwrap_or_default()
      };
      documents.push(DocumentRows {
        name: document.name,
        origin,
        rows,
      });
    }
    // (a document new to the site is its last)
    let place = place.unwrap_or_else(|| {
      documents.push(DocumentRows {
        name:   self.doc.clone(),
        origin: self.origin.clone(),
        rows:   Vec::new(),
      });
      documents.len() - 1
    });
    if let Some(made) = made {
      let name = self.doc.clone();
      documents[place].rows = self.decode(&mut db, made, &name);
    }
    let sources = Sources::new(&documents, &self.folder());
    let (names, others) = Names::new(&documents, place, &sources);
    self.sources = (sources, place);
    self.others = others;
    self.labels = names.others_labels();
    self.declares_itself = names.declares_itself();
    self.pages.clear();
    let mut own_rows = Vec::new();
    let mut rooted = false;
    for (n, mut document) in documents.into_iter().enumerate() {
      if n == place {
        own_rows = document.rows;
        continue;
      }
      names.settle(n, &mut document);
      for (key, row) in document.rows {
        if key == DECLARATIONS {
          continue;
        }
        rooted |= key == SITE_ROOT;
        if let Some(page) = key.strip_prefix("DOCUMENT:") {
          self.pages.insert(page.to_string(), document.name.clone());
        }
        db.absorb_row(&key, row, n > place);
      }
    }
    // What this document declares stands before the rest of the site, and yields to its own labels, which TeX reads
    // later (`\begin{document}`): nobody's own, so no document stores it.
    let own_labels: HashSet<&String> = (own_rows.iter())
      .filter(|(_, row)| row.iter().any(|value| value.attr == "id"))
      .map(|(key, _)| key)
      .collect();
    for Import { key, doc, id } in names.imports() {
      if own_labels.contains(&key) {
        continue;
      }
      let value = |attr: &str, value| StoredValue {
        attr: attr.to_string(),
        value,
        assigned: false,
      };
      let mut row = vec![value(IMPORTED, Value::Bool(true))];
      row.extend((id.as_deref()).map(|id| value("id", Value::from(id))));
      db.absorb_row(&key, row, false);
      if let Some(id) = id {
        self.labels.insert(key, vec![(doc, id)]);
      }
    }
    for (key, row) in own_rows {
      if !(rooted && key == SITE_ROOT) {
        db.overlay_row(&key, row);
      }
    }
    let cut = db.cut_cycles();
    if !cut.is_empty() {
      self.warn_malformed(&format!(
        "documents hang under each other in a circle, cut at {}",
        cut.join(", ")
      ));
    }
    db
  }

  /// The folder the database is in, links followed.
  fn folder(&self) -> String {
    let folder = self.store.file().and_then(Path::parent);
    folder.map_or_else(String::new, |folder| {
      pathname::resolved(&folder.to_string_lossy())
    })
  }

  /// The `.aux` files xr did not find, of the documents this one declares that the last view does not hold either.
  pub fn unanswered(&self, declared: &[ExternalDocument]) -> Vec<String> {
    let (sources, own) = &self.sources;
    let mut missing: Vec<String> = Vec::new();
    for ExternalDocument { file, missing: aux, .. } in declared {
      if !aux.is_empty() && !missing.contains(aux) && sources.named(file, *own).is_none() {
        missing.push(aux.clone());
      }
    }
    missing
  }

  /// Whether the entries this document added since the last view are to be read under a prefix too.
  pub fn declares_itself(&self) -> bool { self.declares_itself }

  /// Two documents of one destination within the site have one entry: said by the run that finds the other there.
  fn check_origin(&mut self, stored: &Origin) {
    let known = |a: &str, b: &str| !a.is_empty() && !b.is_empty() && a != b;
    let which = match (&stored.folder, &self.origin.folder) {
      (Some(there), Some(here)) if there != here => {
        format!("a document of the folder {there}, and this run's folder is {here}")
      },
      _ if known(&stored.source, &self.origin.source) => format!(
        "the document of the source {}, and this run's source is {}",
        stored.source, self.origin.source
      ),
      _ => return,
    };
    self.taken = true;
    let what = format!(
      "{} is {which}: they share one entry, and links lead into one of them only. If they are two documents, name the \
       site's folder in every command (--sitedirectory), or give each its own --destination",
      self.doc
    );
    self.warn_id(&what);
  }

  /// Whether the scan the file holds, `scanned`, is this run's document's, whose pages `made` names (`DOCUMENT:`).
  pub fn check_scan(&mut self, scanned: &ObjectDB, made: &ObjectDB) -> bool {
    // (a root without an id has Split's name for it, or Scan's)
    let named = |id: String| {
      if id == "TEMPORARY_DOCUMENT_ID" {
        "Document".to_string()
      } else {
        id
      }
    };
    let ids = [scanned, made].map(|db| self.root_id(db).map(named));
    let [Some(there), Some(here)] = ids else {
      return !self.taken;
    };
    if there != here && !self.taken {
      self.taken = true;
      let what = format!(
        "the scan of {} is of a document whose id is {there}, and this run's is {here}, so links may lead nowhere: \
         give the same --documentid to the scan and to --noscan",
        self.doc
      );
      self.warn_id(&what);
    }
    !self.taken
  }

  /// The id of this document's root.
  fn root_id(&self, db: &ObjectDB) -> Option<String> {
    let entry = db.lookup(&format!("DOCUMENT:{}", self.doc))?;
    Some(entry.own_value("id")?.as_str()?.to_string())
  }

  /// The rows that decode; the others are counted in one Warning.
  fn decode(
    &mut self,
    db: &mut ObjectDB,
    rows: Vec<(String, String)>,
    doc: &str,
  ) -> Vec<(String, Vec<StoredValue>)> {
    let mut bad: Option<(usize, String)> = None;
    let mut decoded = Vec::with_capacity(rows.len());
    for (key, props) in rows {
      match decode_row(db, &key, &props) {
        Ok(row) => decoded.push((key, row)),
        Err(e) => bad.get_or_insert_with(|| (0, e.to_string())).0 += 1,
      }
    }
    if let Some((count, first)) = bad {
      self.warn_malformed(&format!(
        "{count} rows of {doc} are ignored, the first: {first}"
      ));
    }
    decoded
  }

  /// Whether this document made an id in `db`, the last view, that another document holds under its own name there, so
  /// that what the others say of it now means this document's.
  pub fn shares_ids(&self, db: &ObjectDB) -> bool {
    !self.others.is_empty()
      && db.keys_iter().any(|key| {
        key
          .strip_prefix("ID:")
          .is_some_and(|id| self.others.contains_key(id))
          && db
            .lookup(key)
            .is_some_and(|entry| entry.is_own() && entry.own().attributes().any(defines))
      })
  }

  /// Hang this document's root in the site (Scan.pm:108-133): under the nearest id its own extends, else under the site's
  /// root, never under an id this document has too (Perl then never ends, KNOWN_PERL_ERRORS #1581) nor under an entry
  /// that hangs under this document; with none left it stands alone.
  pub fn hang(&mut self, db: &mut ObjectDB) {
    let site = db.lookup(SITE_ROOT).and_then(|root| root.get_string("id"));
    let (Some(id), Some(site)) = (self.root_id(db), site.map(String::from)) else {
      return;
    };
    let root = db.register(&format!("ID:{id}"), vec![]);
    root.set_value(SITE_DOCUMENT, Value::from(self.doc.as_str()));
    if site == id
      || db
        .lookup(&format!("ID:{id}"))
        .is_none_or(|entry| entry.has_value("parent"))
    {
      return;
    }
    let parts = id.match_indices('.').map(|(dot, _)| &id[..dot]);
    let candidates: Vec<&str> = parts
      .rev()
      .chain([site.as_str()])
      .filter(|above| self.others.contains_key(*above))
      .collect();
    if candidates.is_empty() {
      return;
    }
    let below = db.below(&id);
    if let Some(parent) = candidates.iter().find(|above| !below.contains(**above)) {
      db.register(&format!("ID:{id}"), vec![("parent", Value::from(*parent))]);
      crate::scan::add_as_child(db, &id, Some(parent));
      return;
    }
    let what = format!(
      "{} ({id}) stands alone: {}, which it would hang under, hangs under it by an earlier scan; scan the site's \
       documents again",
      self.doc,
      candidates.join(", ")
    );
    self.warn_id(&what);
  }

  /// Where the `LABEL:` or `BIBLABEL:` key `label` leads: into this document when it has the label, else into the
  /// others that do. `db` is the last view.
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

  /// The labels and citations of this document (their `LABEL:`, `BIBLABEL:` keys) that lead into several others, with
  /// these, in the site's order: the last one is what [`Self::load`] gave them.
  pub fn ambiguous(&self, db: &ObjectDB) -> Vec<(String, Vec<String>)> {
    let referred = |key: &&String| {
      db.lookup(key)
        .and_then(|entry| entry.own_value("referrers"))
        .is_some_and(Value::is_truthy)
    };
    let mut found: Vec<(String, Vec<String>)> = self
      .labels
      .keys()
      .filter(referred)
      .filter_map(|label| match self.resolve_label(db, label) {
        Some(LabelTarget::Several(targets)) => Some((
          label.clone(),
          targets.into_iter().map(|(doc, _)| doc).collect(),
        )),
        _ => None,
      })
      .collect();
    found.sort_unstable();
    found
  }

  /// Store what this document wrote into `db`, in place of the rows it stored at that `stage` before. `None`: nothing
  /// was stored, for a reason already reported.
  pub fn store(&mut self, db: &ObjectDB, stage: Stage) -> Option<Stored> {
    let mut rows = match own_rows(db) {
      Ok(rows) => rows,
      Err(e) => {
        self.warn_malformed(&format!("this document's entries cannot be stored: {e}"));
        return None;
      },
    };
    let table = match stage {
      Stage::Scan => "entries",
      Stage::Render => {
        rows = rows
          .into_iter()
          .filter_map(|(key, props)| Some((added(props, self.scan.get(&key))?, key)))
          .map(|(props, key)| (key, props))
          .collect();
        "rendered"
      },
    };
    let rootid = self.root_id(db);
    let doc = self.doc.as_str();
    let Origin { source, folder, source_folder } = &self.origin;
    // (what is said of the document is its scan's: a render from an earlier one leaves it)
    let known = match stage {
      Stage::Scan => {
        "UPDATE SET rootid = excluded.rootid, source = excluded.source, folder = excluded.folder, \
         source_folder = excluded.source_folder"
      },
      Stage::Render => "NOTHING",
    };
    let done = self.store.immediate(|tx, in_memory| {
      if in_memory {
        return Ok(None);
      }
      let mut stored = Stored {
        entries:    0,
        root_taken: false,
      };
      tx.execute(&format!("DELETE FROM {table} WHERE doc = ?1"), [doc])?;
      let root_elsewhere = tx
        .query_row(
          "SELECT 1 FROM entries WHERE key = ?1 AND doc <> ?2",
          [SITE_ROOT, doc],
          |_| Ok(()),
        )
        .optional()?
        .is_some();
      let mut insert = tx.prepare(&format!(
        "INSERT INTO {table}(doc, key, props) VALUES (?1, ?2, ?3)"
      ))?;
      for (key, props) in &rows {
        if key == SITE_ROOT && root_elsewhere {
          stored.root_taken = true;
          continue;
        }
        insert.execute(params![doc, key, props])?;
        stored.entries += 1;
      }
      drop(insert);
      tx.execute(
        &format!(
          "INSERT INTO documents(doc, seq, rootid, source, folder, source_folder)
           VALUES (?1, (SELECT coalesce(max(seq), 0) + 1 FROM documents), ?2, ?3, ?4, ?5)
           ON CONFLICT(doc) DO {known}"
        ),
        params![doc, rootid, source, folder, source_folder],
      )?;
      tx.execute(
        "INSERT INTO meta(key, value) VALUES ('latexml_version', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [env!("CARGO_PKG_VERSION")],
      )?;
      Ok(Some((stored, own_clashes(tx, doc, table)?)))
    });
    let (stored, clashes) = done.flatten()?;
    if !stored.root_taken {
      clashes.warn(&self.store);
    }
    if stage == Stage::Scan {
      self.warn_pages(&rows);
      self.scan = rows.into_iter().collect();
    }
    Some(stored)
  }

  /// A page of this document that another one of the site writes too: whichever is rendered last stays.
  fn warn_pages(&self, rows: &[(String, String)]) {
    let mut shared: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
    for (key, _) in rows {
      if let Some(page) = key.strip_prefix("DOCUMENT:")
        && let Some(other) = self.pages.get(page)
      {
        shared.entry(other).or_default().push(page);
      }
    }
    for (other, pages) in shared {
      Warn!(
        "unexpected",
        "location",
        "{} and {} both write {} of the site ({} the first), so the one rendered last replaces the other's; give each \
         document an id of its own (--documentid)",
        other,
        self.doc,
        if pages.len() == 1 {
          "one page".to_string()
        } else {
          format!("{} pages", pages.len())
        },
        pages[0]
      );
    }
  }

  /// Whether `what` was not said yet: the file is read more than once in a run.
  fn first_time(&mut self, what: &str) -> bool {
    let new = self.warned.iter().all(|earlier| earlier != what);
    if new {
      self.warned.push(what.to_string());
    }
    new
  }

  fn warn_id(&mut self, what: &str) {
    if self.first_time(what) {
      Warn!(
        "unexpected",
        "id",
        "In the site database {}, {}",
        shown(&self.store),
        what
      );
    }
  }

  fn warn_malformed(&mut self, what: &str) {
    if !self.first_time(what) {
      return;
    }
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

/// The ids two documents both define, per pair of documents: how many, the first, and whether one is a document's
/// own. Others in common are usual, `Thmthm1` or `footnotex1` having no document's id before it, and `site_db/view.rs`
/// tells them apart; a document's own is its place in the site.
#[derive(Default)]
struct Clashes(std::collections::BTreeMap<(String, String), (usize, String, bool)>);

impl Clashes {
  fn note(&mut self, a: &str, b: &str, key: &str, root: bool) {
    let clash = self
      .0
      .entry((a.to_string(), b.to_string()))
      .or_insert_with(|| (0, key.to_string(), false));
    clash.0 += 1;
    clash.2 |= root;
  }

  /// One Warning per pair, where Perl's later document silently overwrites the former's entries.
  fn warn(&self, store: &SqliteStore) {
    for ((a, b), (n, key, _)) in self.0.iter().filter(|(_, (.., root))| *root) {
      Warn!(
        "unexpected",
        "id",
        "{} and {} have {} ids in common in the site database {} ({} the first), one of them a document's own, so \
         they do not stand in each other's navigation; give each document an id of its own (--documentid)",
        a,
        b,
        n,
        shown(store),
        key.trim_start_matches("ID:")
      );
    }
  }
}

/// The ids `doc` defines in `table` that another document defines too.
fn own_clashes(conn: &rusqlite::Connection, doc: &str, table: &str) -> rusqlite::Result<Clashes> {
  let mut clashes = Clashes::default();
  let mut shared = conn.prepare(&format!(
    "SELECT o.doc, o.key, o.props, m.props,
       EXISTS(SELECT 1 FROM documents d WHERE d.doc IN (?1, o.doc) AND o.key = 'ID:' || d.rootid)
       FROM (SELECT * FROM entries UNION ALL SELECT * FROM rendered) o
       JOIN {table} m ON m.doc = ?1 AND m.key = o.key
     WHERE o.doc <> ?1 AND o.key GLOB 'ID:*' ORDER BY o.doc, o.key"
  ))?;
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
      clashes.note(other, doc, key, row.get(4)?);
    }
  }
  Ok(clashes)
}

/// The file's rows: per document, in the site's order, its keys and their encoded values.
#[derive(Default)]
struct Rows {
  documents:  Vec<FileRows>,
  /// Rows that are no text, or belong to no document.
  unreadable: usize,
}

struct FileRows {
  name:   String,
  origin: Option<Origin>,
  scan:   Vec<(String, String)>,
  render: Vec<(String, String)>,
}

/// All of it in one transaction: a document stored meanwhile is seen whole or not at all.
fn read_rows(conn: &rusqlite::Connection) -> rusqlite::Result<Rows> {
  let tx = conn.unchecked_transaction()?;
  let mut found = Rows::default();
  let mut index = HashMap::default();
  let mut documents =
    tx.prepare("SELECT doc, source, folder, source_folder FROM documents ORDER BY seq")?;
  let mut rows = documents.query([])?;
  while let Some(row) = rows.next()? {
    match row.get_ref(0)?.as_str() {
      Ok(doc) => {
        index.insert(doc.to_string(), found.documents.len());
        found.documents.push(FileRows {
          name:   doc.to_string(),
          origin: row.get(1).ok().map(|source| Origin {
            source,
            folder: row.get(2).ok().flatten(),
            source_folder: row.get(3).ok().flatten(),
          }),
          scan:   Vec::new(),
          render: Vec::new(),
        });
      },
      Err(_) => found.unreadable += 1,
    }
  }
  for table in ["entries", "rendered"] {
    let mut entries = tx.prepare(&format!(
      "SELECT doc, key, props FROM {table} ORDER BY doc, key"
    ))?;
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
        let document = &mut found.documents[n];
        let rows = if table == "entries" {
          &mut document.scan
        } else {
          &mut document.render
        };
        rows.push((key.to_string(), props.to_string()));
      } else {
        found.unreadable += 1;
      }
    }
  }
  Ok(found)
}

/// What this document wrote into `db`, encoded, in key order.
fn own_rows(db: &ObjectDB) -> serde_json::Result<Vec<(String, String)>> {
  let mut rows = Vec::new();
  for key in db.get_keys() {
    if let Some(entry) = db.lookup(key).filter(|entry| entry.is_own()) {
      rows.push((key.clone(), encode_row(db, entry.own())?));
    }
  }
  Ok(rows)
}

/// What the row `now` holds beyond `before`: whole values, a list's further items, a hash's further keys.
fn added(now: String, before: Option<&String>) -> Option<String> {
  use serde_json::{Map, Value as Json};
  fn further(now: &Json, before: &Json) -> Option<Json> {
    if now == before {
      return None;
    }
    let list = |json: &Json| json.get("l").and_then(Json::as_array).cloned();
    let hash = |json: &Json| json.get("h").and_then(Json::as_object).cloned();
    if let (Some(items), Some(old)) = (list(now), list(before)) {
      let items: Vec<Json> = items
        .into_iter()
        .filter(|item| !old.contains(item))
        .collect();
      return (!items.is_empty()).then(|| serde_json::json!({ "l": items }));
    }
    if let (Some(items), Some(old)) = (hash(now), hash(before)) {
      let items = further_keys(&items, &old);
      return (!items.is_empty()).then(|| serde_json::json!({ "h": items }));
    }
    Some(now.clone())
  }
  fn further_keys(now: &Map<String, Json>, before: &Map<String, Json>) -> Map<String, Json> {
    let further = |(key, value): (&String, &Json)| {
      let value = match before.get(key) {
        Some(before) => further(value, before)?,
        None => value.clone(),
      };
      Some((key.clone(), value))
    };
    now.iter().filter_map(further).collect()
  }
  let Some(before) = before else {
    return Some(now);
  };
  if now == *before {
    return None;
  }
  let (Ok(Json::Object(new)), Ok(Json::Object(old))) =
    (serde_json::from_str(&now), serde_json::from_str(before))
  else {
    return Some(now);
  };
  let more = further_keys(&new, &old);
  (!more.is_empty()).then(|| Json::Object(more).to_string())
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
