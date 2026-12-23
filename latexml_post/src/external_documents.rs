//! The documents a document reads labels from: xr's `\externaldocument[prefix][nocite]{file}[url]`, which the core
//! leaves as `<?latexml externaldocument="file" missing="file.aux" nocite="nocite" prefix="A-"?>` (xr_sty.rs).
//! In a site ([`crate::site_db`]) the database answers for a `file` that is one of its documents.

use crate::{
  document::PostDocument,
  object_db::{ObjectDB, Value},
};

/// The entry that keeps a document's declarations, as they stand in its instructions, in order.
pub(crate) const DECLARATIONS: &str = "EXTERNALDOCUMENTS";

/// One `\externaldocument`.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ExternalDocument {
  /// The other document's job, a path from the folder of this one's source.
  pub file:    String,
  /// What stands before its labels here.
  pub prefix:  String,
  /// Whether its bibliography stays unknown here.
  pub nocite:  bool,
  /// The `.aux` files that were not there.
  pub missing: String,
}

impl ExternalDocument {
  fn read(instruction: &str) -> Option<Self> {
    let mut rest = instruction.trim_start();
    if !rest.starts_with("externaldocument=") {
      return None;
    }
    let mut read = ExternalDocument::default();
    while let Some((name, more)) = rest.split_once("=\"") {
      let (value, more) = more.split_once('"')?;
      let value = value
        .replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
      match name.trim() {
        "externaldocument" => read.file = value,
        "prefix" => read.prefix = value,
        "nocite" => read.nocite = true,
        "missing" => read.missing = value,
        _ => {},
      }
      rest = more;
    }
    Some(read)
  }
}

/// Keep what `doc` declares in `db`.
pub fn note(doc: &PostDocument, db: &mut ObjectDB) {
  let declared: Vec<Value> = doc
    .processing_instructions()
    .iter()
    .filter(|instruction| ExternalDocument::read(instruction).is_some())
    .map(|instruction| Value::from(instruction.as_str()))
    .collect();
  if !declared.is_empty() {
    db.register(DECLARATIONS, vec![("declared", Value::List(declared))]);
  }
}

/// What the document whose entries `db` holds declares.
pub fn declared(db: &ObjectDB) -> Vec<ExternalDocument> {
  let entry = db.lookup(DECLARATIONS);
  entry
    .and_then(|entry| entry.get_value("declared"))
    .map_or_else(Vec::new, read_all)
}

pub(crate) fn read_all(declared: &Value) -> Vec<ExternalDocument> {
  match declared {
    Value::List(items) => items
      .iter()
      .filter_map(|item| ExternalDocument::read(item.as_str()?))
      .collect(),
    _ => Vec::new(),
  }
}
