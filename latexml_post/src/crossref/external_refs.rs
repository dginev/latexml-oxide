//! A reference that prints what xr read of another document's `.aux` ("Sect. 2", with the author's link where
//! `\externaldocument` states one), once the site holds that document: the link and the number are then the page's.

use libxml::tree::Node;

use super::CrossRef;
use crate::{
  document::PostDocument,
  object_db::{ObjectDB, SITE_DOCUMENT},
  site_db::IMPORTED,
};

impl CrossRef {
  /// Whether `id` is of the document `doc` is a page of, not of another one of the site.
  pub(super) fn is_of_document(&self, doc: &PostDocument, id: &str) -> bool {
    let root = doc.get_document_element();
    let page = root.and_then(|root| crate::document::get_xml_id(&root));
    document_of(&self.db, id) == page.and_then(|page| document_of(&self.db, &page))
  }

  /// Whether the author's link names no page of this site: hyperref's anchors are on none of ours.
  pub(super) fn leads_out_of_the_site(&self, doc: &PostDocument, reference: &Node) -> bool {
    let Some(href) = reference.get_attribute("href") else {
      return false;
    };
    let url = href.split('#').next().unwrap_or_default();
    let here = doc.site_relative_destination().unwrap_or_default();
    let folder = here.rfind('/').map_or("", |slash| &here[..=slash]);
    let page = latexml_core::util::pathname::canonical(&format!("{folder}{url}"));
    self.db.lookup(&format!("DOCUMENT:{page}")).is_none()
  }
}

/// The document of the site that `id` is of; `None` without a site.
fn document_of<'a>(db: &'a ObjectDB, id: &str) -> Option<&'a str> {
  let mut entry = db.lookup(&format!("ID:{id}"))?;
  // (`ObjectDB::cut_cycles` leaves no circle)
  loop {
    if let Some(document) = entry.get_string(SITE_DOCUMENT) {
      return Some(document);
    }
    entry = db.lookup(&format!("ID:{}", entry.get_string("parent")?))?;
  }
}

/// Whether `reference` prints what xr read (sect11.rs `external_ref_properties`).
pub(crate) fn is_external_ref(reference: &Node) -> bool {
  let class = reference.get_attribute("class").unwrap_or_default();
  class
    .split_whitespace()
    .any(|class| class == "ltx_ref_external")
}

/// The titles and captions a site's `db` keeps for their copies (contents, lists, `\nameref`) say what the reference
/// itself does (`CrossRef::fill_in_refs`): a text the page contradicts is taken out, for the copy to be filled.
pub fn settle_copies(db: &ObjectDB) {
  for key in db.keys_iter() {
    let Some((entry, id)) = db.lookup(key).zip(key.strip_prefix("ID:")) else {
      continue;
    };
    for node in entry.attributes().filter_map(|attr| entry.get_xml(attr)) {
      settle_copy(db, id, entry.is_own(), node);
    }
  }
}

/// The references inside `node`, a value of the entry `within`, which is this document's `own` or another's.
fn settle_copy(db: &ObjectDB, within: &str, own: bool, node: &Node) {
  for child in node.get_child_elements() {
    if !is_external_ref(&child) {
      settle_copy(db, within, own, &child);
      continue;
    }
    // (another document's have their target already, `site_db/view.rs` `settle_references`, or none in the site: its
    // label is not to be read by this document's declarations)
    let target = child.get_attribute("idref").map(|id| (id, true));
    let target = target.or_else(|| {
      if !own {
        return None;
      }
      let entry = db.lookup(&child.get_attribute("labelref")?)?;
      Some((
        entry.get_string("id")?.to_string(),
        entry.has_value(IMPORTED),
      ))
    });
    let Some((id, imported)) = target else {
      continue;
    };
    let answers =
      imported || document_of(db, &id).is_some_and(|doc| Some(doc) == document_of(db, within));
    if answers && !(imported && states_number_of(db, &child, &id)) {
      for mut text in child.get_child_nodes() {
        text.unlink();
      }
    }
  }
}

/// Whether the text xr read, `\cref`'s and `\autoref`'s with this document's word for the type ("Eq. (1)"), still
/// holds the number of `id`: another one is of a LaTeX run before the site's.
pub(super) fn states_number_of(db: &ObjectDB, reference: &Node, id: &str) -> bool {
  let entry = db.lookup(&format!("ID:{id}"));
  let number = entry.and_then(|entry| entry.get_value("refnum"));
  number.is_some_and(|number| states(&reference.get_content(), &number.to_string()))
}

/// Whether `number` ("2", "1(b)", "S1 (a)") stands in `text` as a whole, not as a part of a longer one ("A.2", "2-3",
/// "2(b)", "2'"). A word may touch it ("Fig.2", "Tab2", "第2章"), and "2." ends a sentence.
fn states(text: &str, number: &str) -> bool {
  const JOINTS: [char; 3] = ['.', '-', '–'];
  let spaced = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
  let (text, number) = (spaced(text), spaced(number));
  let goes_on = |c: char| c.is_ascii_alphanumeric();
  let is_whole = |(at, _): (usize, &str)| {
    let (before, after) = (&text[..at], &text[at + number.len()..]);
    let joined = before.strip_suffix(JOINTS);
    let stem = joined.unwrap_or(before);
    let run = &stem[stem.trim_end_matches(goes_on).len()..];
    let is_word = run.len() > 1
      && run.bytes().all(|c| c.is_ascii_alphabetic())
      && run.bytes().any(|c| c.is_ascii_lowercase());
    let word_touches =
      is_word && (joined.is_some() || number.starts_with(|c: char| c.is_ascii_digit()));
    let mut part = after.trim_start().chars();
    let part_follows = part.next() == Some('(') && part.nth(1) == Some(')');
    (run.is_empty() || word_touches)
      && !part_follows
      && !after.starts_with(['\'', '’', '′'])
      && !after
        .strip_prefix(JOINTS)
        .unwrap_or(after)
        .starts_with(goes_on)
  };
  !number.is_empty() && text.match_indices(&number).any(is_whole)
}

#[cfg(test)]
mod tests {
  use super::states;

  #[test]
  fn a_text_states_a_whole_number() {
    for (text, number) in [
      ("1(b)", "1(b)"),
      ("Gl. (S1 (a))", "S1 (a)"),
      ("Fig.\u{a0}1\u{a0}(b)", "1 (b)"),
      ("Eq. (A.1')", "A.1'"),
      ("section II-A", "II-A"),
      ("item 1.a", "1.a"),
      ("(†)", "†"),
      ("第2章", "2"),
      ("§2", "2"),
      ("Sect. 2.", " 2 "),
      ("2 bodies 2", "2"),
      ("Case 12 of 2", "2"),
      ("Fig.2", "2"),
      ("Tab2", "2"),
      ("Sec.II-A", "II-A"),
      ("(2) (see below)", "2"),
    ] {
      assert!(states(text, number), "{text} | {number}");
    }
    for (text, number) in [
      ("Sect. 7", "2"),
      ("Sect. 12", "2"),
      ("Sect. 2.1", "2"),
      ("Sect. A.2", "2"),
      ("Fig. S2", "2"),
      ("Fig. 2a", "2"),
      ("section iv", "i"),
      ("section vii", "i"),
      ("section II-A", "A"),
      ("fig. 1(b)", "1"),
      ("fig. 1 (b)", "1"),
      ("1’", "1"),
      ("2-3", "2"),
      ("2–3", "3"),
      ("1(b)", "(b) b"),
      ("Sect. 2", ""),
      ("", "2"),
    ] {
      assert!(!states(text, number), "{text} | {number}");
    }
  }
}
