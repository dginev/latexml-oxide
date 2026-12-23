//! An entry several documents of a site write: what this document wrote, kept apart from what the others stored
//! ([`crate::site_db`] states the rule and keeps the file).

use super::{Entry, HashMap, ObjectDB, Value};

/// The part of an [`Entry`] that tells this document's writes from the entry the others' rows gave.
#[derive(Debug, Clone)]
pub(super) struct SiteLayer {
  /// Every write of this document, made here as on an empty entry.
  pub(super) own:     Entry,
  /// Per attribute this document wrote, the others' value.
  pub(super) others:  HashMap<String, Option<Value>>,
  /// Per list, how many of the others' items (the last) come from documents after this one.
  pub(super) later:   HashMap<String, usize>,
  /// Per list this document adds to, where its next item goes: before those of the later documents.
  pub(super) place:   HashMap<String, usize>,
  /// Whether this document registered the entry, be it with no value (Scan's `FULLENTRY`).
  pub(super) touched: bool,
}

/// One attribute of a stored row.
pub(crate) struct StoredValue {
  pub attr:     String,
  pub value:    Value,
  /// A list set whole ([`Entry::collects`] is false): a value, not a collection.
  pub assigned: bool,
}

impl Entry {
  /// Whether this document registered the entry; always, in a db that is no view of a site.
  pub(crate) fn is_own(&self) -> bool { self.site.as_ref().is_none_or(|layer| layer.touched) }

  /// The value this document gave `attr`, whatever the site's other documents stored there.
  pub(crate) fn own_value(&self, attr: &str) -> Option<&Value> { self.own().get_value(attr) }

  /// This document's part of the entry: the whole of it when no other document has one.
  pub(crate) fn own(&self) -> &Entry { self.site.as_ref().map_or(self, |layer| &layer.own) }

  /// Whether the list `attr` is filled item by item (`children`, `see_also`), so that several documents add to it. A
  /// list set whole (an index entry's `phrases`, one per level) is one value.
  pub(crate) fn collects(&self, attr: &str) -> bool {
    match self.values.get(attr) {
      Some(Value::List(items)) => items.is_empty() || self.push_new_seen.contains_key(attr),
      _ => false,
    }
  }

  pub(super) fn touch(&mut self) {
    if let Some(layer) = &mut self.site {
      layer.touched = true;
    }
  }

  /// `write` on this document's part of `attr`, then the attribute's value anew.
  pub(super) fn write_own(&mut self, attr: &str, write: impl FnOnce(&mut Entry)) {
    let Some(layer) = &mut self.site else { return };
    layer.touched = true;
    let others = layer
      .others
      .entry(attr.to_string())
      .or_insert_with(|| self.values.get(attr).cloned());
    write(&mut layer.own);
    let later = layer.later.get(attr).copied().unwrap_or(0);
    let (joined, place) = join(others.as_ref(), later, &layer.own, attr);
    match place {
      Some(place) => layer.place.insert(attr.to_string(), place),
      None => layer.place.remove(attr),
    };
    self.push_new_seen.remove(attr);
    match joined {
      Some(value) => self.values.insert(attr.to_string(), value),
      None => self.values.remove(attr),
    };
  }

  /// [`Entry::push_new`] on this document's part, without the whole list made anew for each item.
  pub(super) fn push_new_own(&mut self, attr: &str, values: Vec<Value>) {
    for value in values {
      let Some(layer) = &mut self.site else { return };
      let (Some(place), Some(Value::List(items))) =
        (layer.place.get_mut(attr), self.values.get_mut(attr))
      else {
        self.write_own(attr, |own| own.push_new(attr, vec![value]));
        continue;
      };
      let before = layer.own.list_len(attr);
      layer.own.push_new(attr, vec![value.clone()]);
      if layer.own.list_len(attr) == before {
        continue;
      }
      let seen = self
        .push_new_seen
        .entry(attr.to_string())
        .or_insert_with(|| items.iter().map(Value::item_key).collect());
      if seen.insert(value.item_key()) {
        items.insert(*place, value);
        *place += 1;
      } else if *place < items.len() {
        // Perhaps a later document's item, which now stands here.
        self.write_own(attr, |_| {});
      }
    }
  }

  /// [`Entry::note_association`] on this document's part, and on the merged hash in place.
  pub(super) fn note_own_association(&mut self, keys: &[&str]) {
    if let Some(layer) = &mut self.site {
      layer.touched = true;
      layer
        .others
        .entry(keys[0].to_string())
        .or_insert_with(|| self.values.get(keys[0]).cloned());
      layer.own.note_association(keys);
    }
    self.note_association_here(keys);
  }

  /// Merge one document's stored `row` into the entry, the documents taken in the site's order: a scalar (and a list
  /// set whole) replaces, a hash is united, a list gets what is new. Returns by how much its lists grew.
  fn absorb(&mut self, row: Vec<StoredValue>) -> Vec<(String, usize)> {
    let mut grown = Vec::new();
    for StoredValue { attr, value, assigned } in row {
      match value {
        Value::List(items) if !assigned => {
          let before = match self.values.get(&attr) {
            Some(Value::List(items)) => items.len(),
            _ => {
              self.set_value(&attr, Value::List(Vec::new()));
              0
            },
          };
          self.push_new(&attr, items);
          let after = self.list_len(&attr);
          grown.push((attr, after - before));
        },
        Value::Hash(more) if matches!(self.values.get(&attr), Some(Value::Hash(_))) => {
          if let Some(Value::Hash(hash)) = self.values.get_mut(&attr) {
            unite(hash, more);
          }
        },
        value => self.set_value(&attr, value),
      }
    }
    grown
  }

  fn list_len(&self, attr: &str) -> usize {
    match self.values.get(attr) {
      Some(Value::List(items)) => items.len(),
      _ => 0,
    }
  }
}

impl ObjectDB {
  /// The pages this document writes, by their places in the site: its `DOCUMENT:` entries.
  pub fn own_pages(&self) -> std::collections::BTreeSet<String> {
    let entries = self.objects.iter().filter(|(_, entry)| entry.is_own());
    entries
      .filter_map(|(key, _)| Some(key.strip_prefix("DOCUMENT:")?.to_string()))
      .collect()
  }

  /// Merge another document's row: rows come in the site's order, `later` once this document's place is passed.
  pub(crate) fn absorb_row(&mut self, key: &str, row: Vec<StoredValue>, later: bool) {
    let entry = self
      .objects
      .entry(key.to_string())
      .or_insert_with(|| Entry::new(key));
    // Taken off while the others' rows merge, so that these writes are not this document's.
    let mut layer = entry.site.take().unwrap_or_else(|| {
      Box::new(SiteLayer {
        own:     Entry::new(key),
        others:  HashMap::default(),
        later:   HashMap::default(),
        place:   HashMap::default(),
        touched: false,
      })
    });
    let grown = entry.absorb(row);
    if later {
      for (attr, n) in grown {
        if n > 0 {
          *layer.later.entry(attr).or_default() += n;
        }
      }
    }
    entry.site = Some(layer);
  }

  /// Lay this document's own stored row over what the others gave.
  pub(crate) fn overlay_row(&mut self, key: &str, row: Vec<StoredValue>) {
    let entry = self.register(key, vec![]);
    for StoredValue { attr, value, assigned } in row {
      match value {
        Value::List(items) if !assigned && !items.is_empty() => entry.push_new(&attr, items),
        value => entry.set_value(&attr, value),
      }
    }
  }
}

/// The value of `attr` when `own` is this document's part and `others` the rest, its last `later` items from documents
/// after this one: lists in the site's order, hashes united, and for a scalar this document's own. For a list, also
/// where this document's items end.
fn join(
  others: Option<&Value>,
  later: usize,
  own: &Entry,
  attr: &str,
) -> (Option<Value>, Option<usize>) {
  match (others, own.values.get(attr)) {
    (others, None) => (others.cloned(), None),
    (Some(Value::List(others)), Some(Value::List(items))) if own.collects(attr) => {
      let (before, after) = others.split_at(others.len().saturating_sub(later));
      let mut list = Entry::new("");
      list.push_new_here(attr, before.to_vec());
      list.push_new_here(attr, items.clone());
      let place = list.list_len(attr);
      list.push_new_here(attr, after.to_vec());
      (list.values.remove(attr), Some(place))
    },
    (Some(Value::Hash(others)), Some(Value::Hash(mine))) => {
      let mut hash = others.clone();
      unite(&mut hash, mine.clone());
      (Some(Value::Hash(hash)), None)
    },
    (_, value) => (
      value.cloned(),
      own.collects(attr).then(|| own.list_len(attr)),
    ),
  }
}

/// Add `more` to `hash`, at every depth.
fn unite(hash: &mut HashMap<String, Value>, more: HashMap<String, Value>) {
  for (key, value) in more {
    match (hash.get_mut(&key), value) {
      (Some(Value::Hash(inner)), Value::Hash(more)) => unite(inner, more),
      (_, value) => {
        hash.insert(key, value);
      },
    }
  }
}
