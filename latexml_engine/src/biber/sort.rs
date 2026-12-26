//! The order a `\DeclareSortingTemplate` gives (Biber.pm `generate_sortinfo`, `sort_items`; Biber/Internals.pm
//! `_generatesortinfo`).

use std::cmp::Ordering;

use rustc_hash::FxHashMap as HashMap;

use super::{
  calls::{Call, body, items},
  collate::{self, Case, OTHERS},
  control::{Control, of_type},
  entry::{Entry, Value, place_of},
  label::Label,
  text::{for_sorting, length, part},
  unique::Unique,
};

/// A column of the sort keys: the numbers before the texts that are none.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key {
  Number(i64),
  Text(collate::Key),
}

/// What is no number, in a column of numbers.
const LAST: i64 = 2_000_000_000;

/// The works of a list, by their place in it, and what their sort keys are made from.
pub(super) struct Works<'a> {
  pub(super) control: &'a Control,
  pub(super) entries: &'a [Entry],
  /// The place of each among the citations.
  pub(super) cited:   &'a [usize],
  pub(super) labels:  &'a [Option<Label>],
  pub(super) unique:  &'a Unique,
}

/// A `\sort` of the template.
struct Column {
  items:      Vec<Call>,
  number:     bool,
  case:       Case,
  /// `final`: a work that has it is sorted by nothing after it.
  last:       bool,
  descending: bool,
}

impl Works<'_> {
  /// The places of the works in the list's order.
  pub(super) fn order(&self) -> Vec<usize> {
    let template = self.control.sorting();
    let columns: Vec<Column> = template.iter().map(|sort| self.column(sort)).collect();
    let widths = widths(self.entries);
    let rows: Vec<Vec<Key>> = (0..self.entries.len())
      .map(|place| self.row(place, &columns, &widths))
      .collect();
    let mut places: Vec<usize> = (0..self.entries.len()).collect();
    places.sort_by(|a, b| {
      let pairs = columns.iter().zip(rows[*a].iter().zip(&rows[*b]));
      let orders = pairs.map(|(column, (a, b))| {
        if column.descending {
          b.cmp(a)
        } else {
          a.cmp(b)
        }
      });
      orders.fold(Ordering::Equal, Ordering::then)
    });
    places
  }

  fn column(&self, sort: &Call) -> Column {
    let items = body(sort.group(0));
    Column {
      number: items
        .first()
        .is_some_and(|item| item.name.contains("cite") || self.control.integer(item.group(0))),
      items,
      case: Case {
        compared:    self.switch(sort, "sortcase"),
        upper_first: self.switch(sort, "sortupper"),
      },
      last: sort.is("final"),
      descending: sort.setting("direction") == Some("descending"),
    }
  }

  fn row(&self, place: usize, columns: &[Column], widths: &[usize; 4]) -> Vec<Key> {
    let mut last: Option<String> = None;
    let keys = columns.iter().map(|column| {
      let text = last.clone().unwrap_or_else(|| {
        let mut texts = column
          .items
          .iter()
          .map(|item| self.item(place, item, widths));
        let text = texts.find(|text| !text.is_empty()).unwrap_or_default();
        if column.last && !text.is_empty() {
          last = Some(text);
          return String::new();
        }
        text
      });
      if column.number {
        Key::Number(text.trim().parse().unwrap_or(LAST))
      } else {
        Key::Text(collate::key(&text, column.case))
      }
    });
    keys.collect()
  }

  fn switch(&self, column: &Call, name: &str) -> bool {
    column
      .setting(name)
      .or_else(|| self.control.options.get(name))
      == Some("true")
  }

  /// The text of one item of a column.
  fn item(&self, place: usize, item: &Call, widths: &[usize; 4]) -> String {
    let entry = &self.entries[place];
    let name = item.group(0);
    let named = |lists: &HashMap<String, String>, kind: &str| {
      let list = lists.get(kind).map_or("", String::as_str);
      items(list).any(|field| field == name)
    };
    let (excluded, included) = (&self.control.excluded, &self.control.included);
    if named(excluded, &entry.kind) || (named(excluded, "*") && !named(included, &entry.kind)) {
      return String::new();
    }
    let text = match (item.name.as_str(), name) {
      ("citeorder" | "intciteorder", _) => return self.cited[place].to_string(),
      ("literal", literal) => literal.to_string(),
      (_, "entrykey") => entry.key.clone(),
      (_, "entrytype") => entry.kind.clone(),
      (_, "labelalpha") => {
        let label = self.labels[place].as_ref();
        label.map_or_else(String::new, |label| label.sorted.clone())
      },
      (_, "presort") => {
        let own = entry.options.get("presort").map(str::to_string);
        let own = own.or_else(|| entry.fields.get("presort").and_then(Value::text));
        let declared = || of_type(&self.control.presort, &entry.kind).cloned();
        own.or_else(declared).unwrap_or_else(|| "mm".to_string())
      },
      (_, name) => {
        let field = entry.real_field(name).unwrap_or_default();
        match entry.fields.get(&field) {
          Some(Value::Names(_))
            if name != "sortname" && !self.control.uses_names(entry, &field) =>
          {
            String::new()
          },
          Some(Value::Names(_)) => return self.name_key(place, &field, widths),
          Some(Value::List(list)) => {
            let texts = list.iter().map(|text| self.sortable(text, &field));
            texts.collect::<Vec<_>>().join("!")
          },
          Some(Value::Text(text)) if self.control.integer(&field) => {
            roman(text).map_or_else(|| text.clone(), |number| number.to_string())
          },
          Some(Value::Text(text)) => self.sortable(text, &field),
          None => String::new(),
        }
      },
    };
    shaped(text, item)
  }

  fn sortable(&self, text: &str, field: &str) -> String {
    for_sorting(text, self.control.nosort(field))
  }

  /// How many names of the field `field` are spelled where `kind` limits them.
  pub(super) fn visible(&self, place: usize, field: &str, kind: &str) -> usize {
    let entry = &self.entries[place];
    let names = entry.fields.get(field).and_then(Value::names);
    let count = names.map_or(0, |names| names.list.len());
    let (most, least) = self.control.name_limits(entry, kind);
    if count <= most {
      return count;
    }
    let own = self
      .unique
      .count
      .get(&place)
      .filter(|_| entry.labelname.as_deref() == Some(field));
    own.copied().unwrap_or(least).min(count)
  }

  /// The names as `\DeclareSortingNamekeyTemplate` puts them, each part in the width of the longest.
  fn name_key(&self, place: usize, field: &str, widths: &[usize; 4]) -> String {
    let entry = &self.entries[place];
    let Some(names) = entry.fields.get(field).and_then(Value::names) else {
      return String::new();
    };
    let kind = if self.control.as_cited {
      "cite"
    } else {
      "sort"
    };
    let visible = self.visible(place, field, kind);
    let prefixed = self.control.on(entry, "useprefix");
    let mut key = String::new();
    for name in &names.list[..visible] {
      let prefixed = name.use_prefix.unwrap_or(prefixed);
      for call in self.control.name_key.iter().flatten() {
        let which = call.group(0);
        if call.name == "literal" {
          key += which;
          continue;
        }
        let as_used = call
          .setting("use")
          .is_none_or(|used| (used == "true") == prefixed);
        let Some(i) = place_of(which) else {
          continue;
        };
        if name.parts[i].is_empty() || (which == "prefix" && !as_used) {
          continue;
        }
        let part = if call.is("inits") {
          &name.initials[i]
        } else {
          &name.parts[i]
        };
        let text = self.sortable(part, field);
        key += &text;
        key.extend(std::iter::repeat_n(
          ' ',
          widths[i].saturating_sub(length(&text)),
        ));
      }
    }
    if visible < names.list.len() && !self.control.on(entry, "nosortothers") {
      key.push(OTHERS);
    }
    key
  }
}

/// The longest of each name part in the list, up to [`WIDEST`]. Its order hangs on it: `van Nunen` sorts as "vannunen"
/// where no prefix is longer than `van` (2604.24430, 2603.26116).
pub(super) fn widths(entries: &[Entry]) -> [usize; 4] {
  let mut widths = [0; 4];
  let lists = entries
    .iter()
    .flat_map(|entry| entry.fields.values().filter_map(Value::names));
  for name in lists.flat_map(|names| &names.list) {
    for (width, part) in widths.iter_mut().zip(&name.parts) {
      *width = (*width).max(length(part));
    }
  }
  widths.map(|width| width.min(WIDEST))
}

/// The most a text is padded to. One name of 42,000 letters would make each other as long; two texts longer than this
/// that begin alike are all it could exchange.
const WIDEST: usize = 128;

/// `strwidth`, `strside`, `padwidth`, `padside`, `padchar` of a sort field (four characters where only the others are
/// given).
fn shaped(text: String, item: &Call) -> String {
  if text.is_empty() {
    return text;
  }
  let given = |keys: &[&str]| keys.iter().any(|key| item.setting(key).is_some());
  let mut text = text;
  if given(&["strwidth", "strside"]) {
    let right = item.setting("strside") == Some("right");
    text = part(&text, right, item.number("strwidth").unwrap_or(4)).to_string();
  }
  if given(&["padwidth", "padside", "padchar"]) {
    let width = item.number("padwidth").unwrap_or(4).min(WIDEST);
    let missing = width.saturating_sub(length(&text));
    let pad = item.setting("padchar").unwrap_or("0").repeat(missing);
    text = if item.setting("padside") == Some("right") {
      text + &pad
    } else {
      pad + &text
    };
  }
  text
}

/// The number a volume such as `XIV` is.
fn roman(text: &str) -> Option<i64> {
  let digits = text.chars().map(|c| {
    Some(match c.to_ascii_uppercase() {
      'I' => 1,
      'V' => 5,
      'X' => 10,
      'L' => 50,
      'C' => 100,
      'D' => 500,
      'M' => 1000,
      _ => return None,
    })
  });
  let digits: Vec<i64> = digits.collect::<Option<_>>()?;
  let signed = digits.iter().enumerate().map(|(i, digit)| {
    if digits.get(i + 1).is_some_and(|next| next > digit) {
      -digit
    } else {
      *digit
    }
  });
  (!digits.is_empty()).then(|| signed.sum())
}

/// `1`, `2`, … for the works that share a label, a name and a year: `None` for one that shares it with no other.
pub(super) fn numbered<T: std::hash::Hash + Eq>(
  order: &[usize],
  shared: &[Option<T>],
) -> Vec<Option<usize>> {
  let mut works: HashMap<&T, usize> = HashMap::default();
  for value in shared.iter().flatten() {
    *works.entry(value).or_default() += 1;
  }
  let mut seen: HashMap<&T, usize> = HashMap::default();
  let mut numbers = vec![None; shared.len()];
  for place in order {
    if let Some(value) = shared[*place].as_ref().filter(|value| works[value] > 1) {
      let number = seen.entry(value).or_default();
      *number += 1;
      numbers[*place] = Some(*number);
    }
  }
  numbers
}
