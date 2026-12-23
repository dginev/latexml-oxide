//! The other documents' rows as one document of the site sees them: whose an id is, where a title's reference leads.

use libxml::tree::Node;
use rustc_hash::FxHashMap as HashMap;

use super::{StoredValue, defines};
use crate::object_db::Value;

/// One document's decoded rows.
pub(super) struct DocumentRows {
  pub name: String,
  pub rows: Vec<(String, Vec<StoredValue>)>,
}

/// Whose the ids and labels of a site are, seen from the document at `own`.
///
/// An id several documents define keeps its name for this document, else for the first; the others' is `<doc>#<id>`,
/// which no document can write (an `xml:id` has no `#`), in every row that means it.
pub(super) struct Names {
  documents: Vec<String>,
  own:       usize,
  /// Per id several documents define, these, in the site's order.
  shared:    HashMap<String, Vec<usize>>,
  /// Per label (`LABEL:`, `BIBLABEL:`), the documents that define it and their ids.
  labels:    HashMap<String, Vec<(usize, String)>>,
}

impl Names {
  /// Also the ids the other documents hold under their own name.
  pub(super) fn new(documents: &[DocumentRows], own: usize) -> (Self, HashMap<String, usize>) {
    let mut first: HashMap<String, usize> = HashMap::default();
    let mut names = Names {
      documents: documents.iter().map(|doc| doc.name.clone()).collect(),
      own,
      shared: HashMap::default(),
      labels: HashMap::default(),
    };
    for (n, document) in documents.iter().enumerate() {
      for (key, row) in &document.rows {
        if let Some(id) = key.strip_prefix("ID:") {
          if row.iter().any(|value| defines(&value.attr)) {
            match first.get(id) {
              // (a document's own rows may come twice: the scan's, the render's)
              Some(&earlier) if earlier == n => {},
              Some(&earlier) => {
                let all = names
                  .shared
                  .entry(id.to_string())
                  .or_insert_with(|| vec![earlier]);
                if all.last() != Some(&n) {
                  all.push(n);
                }
              },
              None => {
                first.insert(id.to_string(), n);
              },
            }
          }
        } else if is_label(key)
          && let Some(id) = row.iter().find(|value| value.attr == "id")
          && let Some(id) = id.value.as_str()
        {
          let targets = names.labels.entry(key.clone()).or_default();
          targets.retain(|(doc, _)| *doc != n);
          targets.push((n, id.to_string()));
        }
      }
    }
    first.retain(|id, n| *n != own && !names.shared.get(id).is_some_and(|all| all.contains(&own)));
    (names, first)
  }

  /// The name here of the `id` that `from`'s rows mean, when it is another.
  fn renamed(&self, id: &str, from: usize) -> Option<String> {
    let all = self.shared.get(id)?;
    let keeps = if all.contains(&self.own) {
      self.own
    } else {
      all[0]
    };
    let meant = if all.contains(&from) { from } else { all[0] };
    (meant != keeps).then(|| format!("{}#{id}", self.documents[meant]))
  }

  /// The id here of the `label` that `from` refers to: its own, else the last other document's.
  fn label_target(&self, label: &str, from: usize) -> Option<String> {
    let targets = self.labels.get(label)?;
    let (doc, id) = targets
      .iter()
      .find(|(doc, _)| *doc == from)
      .or_else(|| targets.last())?;
    Some(self.renamed(id, *doc).unwrap_or_else(|| id.clone()))
  }

  /// Per label, the other documents that define it and the ids there.
  pub(super) fn others_labels(&self) -> HashMap<String, Vec<(String, String)>> {
    let target = |(doc, id): &(usize, String)| {
      let name = self.renamed(id, *doc).unwrap_or_else(|| id.clone());
      (*doc != self.own).then(|| (self.documents[*doc].clone(), name))
    };
    self
      .labels
      .iter()
      .map(|(label, targets)| (label.clone(), targets.iter().filter_map(target).collect()))
      .filter(|(_, targets): &(_, Vec<_>)| !targets.is_empty())
      .collect()
  }

  /// `document`'s rows as they stand here.
  pub(super) fn settle(&self, from: usize, document: &mut DocumentRows) {
    let has_bibliography = document.rows.iter().any(|(key, row)| {
      key.starts_with("ID:")
        && row
          .iter()
          .any(|value| value.attr == "type" && value.value.as_str() == Some("ltx:bibliography"))
    });
    for (key, row) in &mut document.rows {
      if !self.shared.is_empty()
        && let Some(name) = key
          .strip_prefix("ID:")
          .and_then(|id| self.renamed(id, from))
      {
        *key = format!("ID:{name}");
      }
      // Whose citations a bibliography lists: its own document's, and those of the documents that print none.
      if has_bibliography && key.starts_with("BIBLABEL:") {
        row.retain(|value| value.attr != "referrers");
      }
      for value in row.iter_mut() {
        self.settle_value(from, value);
      }
    }
    document
      .rows
      .retain(|(key, row)| !(row.is_empty() && key.starts_with("BIBLABEL:")));
  }

  fn settle_value(&self, from: usize, value: &mut StoredValue) {
    match (value.attr.as_str(), &mut value.value) {
      (_, Value::Xml(node)) => self.settle_references(from, node),
      _ if self.shared.is_empty() => {},
      ("id" | "parent" | "pageid", Value::String(id)) => {
        if let Some(name) = self.renamed(id, from) {
          *id = name;
        }
      },
      ("children", Value::List(ids)) => {
        for id in ids {
          if let Value::String(id) = id
            && let Some(name) = self.renamed(id, from)
          {
            *id = name;
          }
        }
      },
      ("referrers", Value::Hash(hash)) => {
        let renamed: Vec<(String, String)> = hash
          .keys()
          .filter_map(|id| Some((id.clone(), self.renamed(id, from)?)))
          .collect();
        let moved: Vec<(String, Value)> = renamed
          .into_iter()
          .filter_map(|(id, name)| Some((name, hash.remove(&id)?)))
          .collect();
        hash.extend(moved);
      },
      _ => {},
    }
  }

  /// A reference in a stored title ("Proof of Theorem \ref{thm}") leads where its own document's label does.
  fn settle_references(&self, from: usize, node: &mut Node) {
    if let Some(id) = node.get_attribute("idref") {
      if let Some(name) = self.renamed(&id, from) {
        node.set_attribute("idref", &name).ok();
      }
    } else if let Some(label) = node.get_attribute("labelref")
      && let Some(id) = self.label_target(&label, from)
    {
      node.set_attribute("idref", &id).ok();
    }
    for mut child in node.get_child_elements() {
      self.settle_references(from, &mut child);
    }
  }
}

fn is_label(key: &str) -> bool { key.starts_with("LABEL:") || key.starts_with("BIBLABEL:") }
