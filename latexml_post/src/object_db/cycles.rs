//! The entries of a site form a tree, whatever the documents stored: a view's circles are cut once, and a link made
//! later is made only where it closes none ([`ObjectDB::below`], [`ObjectDB::set_parent`]).

use rustc_hash::FxHashSet as HashSet;

use super::{Entry, HashMap, ObjectDB, Value};

/// How `below` hangs under another entry.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
  /// By its `parent`.
  Parent,
  /// By its `pageid`.
  Page,
  /// As one of the other's `children`, or as the page of this one.
  Child(usize),
}

/// The ids, sorted, and per id those it hangs under.
type LinksUp<'a> = (Vec<&'a str>, Vec<Vec<(usize, Link)>>);

impl ObjectDB {
  /// Every link of the walks up (`parent`, `pageid`) and down (`children`, and CrossRef's step to a child's page).
  fn links_up(&self) -> LinksUp<'_> {
    let mut ids: Vec<&str> = self
      .objects
      .keys()
      .filter_map(|key| key.strip_prefix("ID:"))
      .collect();
    ids.sort_unstable();
    let place: HashMap<&str, usize> = ids.iter().enumerate().map(|(n, id)| (*id, n)).collect();
    let mut up: Vec<Vec<(usize, Link)>> = vec![Vec::new(); ids.len()];
    for (n, id) in ids.iter().enumerate() {
      let Some(entry) = self.objects.get(&format!("ID:{id}")) else {
        continue;
      };
      for (attr, link) in [("parent", Link::Parent), ("pageid", Link::Page)] {
        if let Some(&above) = entry.get_string(attr).and_then(|id| place.get(id))
          && !(above == n && link == Link::Page)
        {
          up[n].push((above, link));
        }
      }
      if let Some(Value::List(children)) = entry.get_value("children") {
        let page_of = |id: &str| self.objects.get(&format!("ID:{id}"))?.get_string("pageid");
        for id in children.iter().filter_map(Value::as_str) {
          let Some(&child) = place.get(id) else {
            continue;
          };
          up[child].push((n, Link::Child(child)));
          if let Some(page) = page_of(id).filter(|page| entry.get_string("pageid") != Some(page))
            && let Some(&page) = place.get(page).filter(|page| **page != child)
          {
            up[page].push((n, Link::Child(child)));
          }
        }
      }
    }
    (ids, up)
  }

  /// `id` and the ids whose links up lead to it: under none of them may it hang.
  pub(crate) fn below(&self, id: &str) -> HashSet<String> {
    let (ids, up) = self.links_up();
    let mut down: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    for (n, links) in up.iter().enumerate() {
      for (above, _) in links {
        down[*above].push(n);
      }
    }
    let mut found = HashSet::default();
    let mut next: Vec<usize> = ids.binary_search(&id).into_iter().collect();
    while let Some(n) = next.pop() {
      if found.insert(ids[n].to_string()) {
        next.extend(&down[n]);
      }
    }
    found
  }

  /// Give `id` its `parent`, unless a walk up from there comes to `id`; whether it was given.
  pub(crate) fn set_parent(&mut self, id: &str, parent: &str) -> bool {
    let mut seen: Vec<&str> = vec![parent];
    let mut at = 0;
    while let Some(&above) = seen.get(at) {
      if above == id {
        return false;
      }
      at += 1;
      let entry = self.objects.get(&format!("ID:{above}"));
      for attr in ["parent", "pageid"] {
        if let Some(next) = entry.and_then(|entry| entry.get_string(attr))
          && !seen.contains(&next)
        {
          seen.push(next);
        }
      }
    }
    self.register(&format!("ID:{id}"), vec![("parent", Value::from(parent))]);
    true
  }

  /// Cut every link that closes a circle: afterwards each walk ends, so none needs to remember where it has been. A
  /// document hangs under another by the rows both stored, at different times. The ids whose link was cut.
  pub(crate) fn cut_cycles(&mut self) -> Vec<String> {
    let mut cut = self.cut_each_circle();
    // (an entry whose `pageid` was cut stands on another page than its children)
    let mut more = !cut.is_empty();
    while more {
      let further = self.cut_each_circle();
      more = !further.is_empty();
      cut.extend(further);
    }
    cut.sort_unstable();
    cut.dedup();
    cut
  }

  fn cut_each_circle(&mut self) -> Vec<String> {
    let (ids, up) = self.links_up();
    // A depth-first walk up; an entry is on the path (1) or done (2).
    let mut state = vec![0u8; ids.len()];
    let mut cuts: Vec<(usize, usize, Link)> = Vec::new();
    for start in 0..ids.len() {
      if state[start] != 0 {
        continue;
      }
      state[start] = 1;
      let mut path = vec![(start, 0)];
      while let Some((n, next)) = path.last_mut() {
        let Some(&(above, link)) = up[*n].get(*next) else {
          state[*n] = 2;
          path.pop();
          continue;
        };
        *next += 1;
        match state[above] {
          0 => {
            state[above] = 1;
            path.push((above, 0));
          },
          1 => cuts.push((*n, above, link)),
          _ => {},
        }
      }
    }
    let cuts: Vec<(String, String, Link)> = cuts
      .into_iter()
      .map(|(below, above, link)| match link {
        Link::Child(child) => (ids[child].to_string(), ids[above].to_string(), link),
        _ => (ids[below].to_string(), ids[below].to_string(), link),
      })
      .collect();
    let mut cut = Vec::new();
    for (below, holder, link) in cuts {
      if let Some(entry) = self.objects.get_mut(&format!("ID:{holder}")) {
        entry.cut(link, &below);
        if !cut.contains(&below) {
          cut.push(below);
        }
      }
    }
    cut
  }
}

impl Entry {
  /// Take the link out of the merged entry, of this document's part and of the others'.
  fn cut(&mut self, link: Link, child: &str) {
    let (attr, of_a_child) = match link {
      Link::Parent => ("parent", false),
      Link::Page => ("pageid", false),
      Link::Child(_) => ("children", true),
    };
    if let Some(layer) = &mut self.site {
      match layer.others.get_mut(attr) {
        Some(Some(Value::List(items))) if of_a_child => {
          if let Some(at) = items.iter().position(|item| item.as_str() == Some(child)) {
            let later = layer.later.entry(attr.to_string()).or_default();
            if at + *later >= items.len() {
              *later = later.saturating_sub(1);
            }
            items.remove(at);
          }
        },
        _ => {
          layer.others.remove(attr);
        },
      }
      layer.own.cut(link, child);
      // The lists' places are counted anew at the next write.
      layer.place.remove(attr);
    }
    self.push_new_seen.remove(attr);
    if of_a_child {
      if let Some(value) = self.values.get_mut(attr) {
        drop_item(value, child);
      }
    } else {
      self.values.remove(attr);
    }
  }
}

fn drop_item(value: &mut Value, id: &str) {
  if let Value::List(items) = value {
    items.retain(|item| item.as_str() != Some(id));
  }
}
