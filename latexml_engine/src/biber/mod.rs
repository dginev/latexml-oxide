//! What biber makes of a `.bib` for biblatex: which works are listed, in what order, with what labels. biblatex says
//! how in its `.bcf` ([`Control`]); the fields biber adds to the `.bbl` come back ([`Listed`]).

pub mod calls;
mod collate;
mod control;
mod entry;
mod label;
mod sort;
#[cfg(test)]
mod tests;
mod text;
mod unique;

use latexml_core::mouth::decode_byte_mouth_runs;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use unicode_normalization::UnicodeNormalization;

use self::{
  calls::items,
  entry::{Entry, Value},
  label::Maker,
  sort::{Works, numbered},
  unique::Unique,
};
pub use self::{
  control::{Control, DECLARATIONS, is_declaration},
  label::Label,
};
use crate::pre_bibtex::ParsedEntry;

/// A document's request for a list.
#[derive(Debug, Clone)]
pub struct Request {
  pub control: Control,
  /// The keys as they are cited, `*` for `\nocite{*}`.
  pub cited:   Vec<String>,
  /// `\labelalphaothers`, `\sortalphaothers`
  pub others:  Label,
}

/// An entry of the list, with the fields biber adds to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
  /// Its place in the `.bib`.
  pub place:  usize,
  /// `labelalpha`, `extraalpha`, `extradate`, `labelname`, and what it has from a parent that is not listed.
  pub fields: Vec<(String, String)>,
}

impl Request {
  /// Does biber make the list? Not with `backend=bibtex`, nor where biblatex.def, whose templates say how, is not found.
  pub fn is_for_biber(&self) -> bool {
    let backend = self.control.options.get("backend").unwrap_or_default();
    !backend.starts_with("bibtex") && !self.control.sorting().is_empty()
  }

  /// The list of the works of `parsed` this document asks for.
  pub fn list(&self, parsed: &[ParsedEntry]) -> Vec<Listed> {
    let control = &self.control;
    let bib = Bib::new(parsed, control);
    let (members, cited) = self.members(&bib);
    let entries: Vec<Entry> = members.iter().map(|member| bib.entry(*member)).collect();
    let maker = Maker { control, others: &self.others };
    let labels: Vec<Option<Label>> = entries.iter().map(|entry| maker.label(entry)).collect();
    let works = Works {
      control,
      entries: &entries,
      cited: &cited,
      labels: &labels,
      unique: &Unique::of(&entries, control),
    };
    let order = works.order();
    let printed = |label: &Option<Label>| Some(label.as_ref()?.printed.nfc().collect::<String>());
    let printed: Vec<_> = labels.iter().map(printed).collect();
    let dated: Vec<_> = (0..entries.len()).map(|place| works.dated(place)).collect();
    let (extra_label, extra_date) = (numbered(&order, &printed), numbered(&order, &dated));
    let listed = |i: usize| {
      let number = |number: Option<usize>| number.map(|number| number.to_string());
      let made = [
        ("labelalpha", printed[i].clone()),
        ("extraalpha", number(extra_label[i])),
        ("extradate", number(extra_date[i])),
        ("labelname", works.label_names(i)),
      ];
      let made = made
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_string(), value?)));
      let mut fields: Vec<_> = made.collect();
      fields.extend(bib.inherited(members[i], &members));
      Listed { place: members[i], fields }
    };
    order.into_iter().map(listed).collect()
  }

  /// The works listed, by their place in the `.bib`, and the order of their citations. The text of a listed entry cites
  /// too; a parent that enough works name (`mincrossrefs`) is listed without a citation.
  fn members(&self, bib: &Bib) -> (Vec<usize>, Vec<usize>) {
    let star = self.cited.iter().position(|key| key == "*");
    let mut members: Vec<usize> = Vec::new();
    let add = |members: &mut Vec<usize>, place: Option<usize>| {
      members.extend(place.filter(|place| !members.contains(place)));
    };
    for key in &self.cited[..star.unwrap_or(self.cited.len())] {
      add(&mut members, bib.find(key));
    }
    if star.is_some() {
      // (Internals.pm `_sort_citeorder`: what is cited before the `*` keeps its place, the others have the `.bib`'s)
      let all = 0..bib.entries.len();
      let own = |place: usize| members.iter().position(|member| *member == place);
      let order = all
        .clone()
        .map(|place| own(place).unwrap_or(members.len() + place));
      return (all.clone().collect(), order.collect());
    }
    let mut next = 0;
    while let Some(place) = members.get(next).copied() {
      for key in crate::pre_bibtex::cited_in(&bib.entries[place]) {
        add(&mut members, bib.find(&key));
      }
      next += 1;
    }
    for (field, least) in [("crossref", "mincrossrefs"), ("xref", "minxrefs")] {
      let least = self.control.options.get(least);
      let least = least.and_then(|least| least.parse().ok()).unwrap_or(2);
      let parent = |child: &usize| bib.find(bib.given(*child, field)?);
      let parents: Vec<usize> = members.iter().filter_map(parent).collect();
      for parent in &parents {
        if parents.iter().filter(|other| *other == parent).count() >= least {
          add(&mut members, Some(*parent));
        }
      }
    }
    let order = (0..members.len()).collect();
    (members, order)
  }
}

impl Works<'_> {
  /// The names a citation prints, a list as in a `.bib`, each as long as tells it apart (biblatex.def:960 `labelname`:
  /// the family, "A. Bell", "Alice Bell"), with `others` where some are left out.
  fn label_names(&self, place: usize) -> Option<String> {
    let entry = &self.entries[place];
    let names = entry.value("labelname")?.names()?;
    // (`author={others}` names nobody)
    if names.list.is_empty() {
      return None;
    }
    let mut visible = self.visible(place, entry.labelname.as_deref()?, "cite");
    // (`pluralothers`: "et al." never stands for one name; biblatex.sty:4720)
    if self.control.on(entry, "pluralothers") && visible + 1 == names.list.len() {
      visible += 1;
    }
    let prefixed = self.control.on(entry, "useprefix");
    // (a style that asks for this test, apa, prints more than the family of a first author alone: apa.cbx:66)
    let first_only = self.control.on(entry, "uniqueprimaryauthor");
    let shown = names.list.iter().take(visible).enumerate();
    let shown = shown.map(|(i, name)| {
      let short = first_only && (i > 0 || self.unique.is_first_author_alone(place));
      let length = if short {
        0
      } else {
        self.unique.length_of(place, i)
      };
      format!("{{{}}}", name.printed(length, prefixed).nfc())
    });
    let mut shown: Vec<String> = shown.collect();
    if visible < names.list.len() || names.more {
      shown.push("others".to_string());
    }
    Some(shown.join(" and "))
  }

  /// What `extradate` tells apart: the names (or the title) and the year a citation prints (Biber.pm
  /// `create_extras_info`, `\DeclareExtradateContext`, `\DeclareExtradate`).
  fn dated(&self, place: usize) -> Option<(String, String)> {
    let (control, entry) = (self.control, &self.entries[place]);
    if !control.on(entry, "labeldateparts") || control.on(entry, "skiplab") {
      return None;
    }
    let bare = |text: &str| {
      text
        .replace(['{', '}', '~', '.', '\0'], "")
        .split_whitespace()
        .collect::<String>()
    };
    let context = control::of_type(&control.extra_context, &entry.kind)?;
    let context = context.iter().find_map(|call| {
      let field = entry.real_field(call.group(0))?;
      Some(match entry.fields.get(&field)? {
        Value::Names(names) => {
          let visible = self.visible(place, &field, "cite");
          let own = self
            .unique
            .names(place, visible)
            .map(bare)
            .collect::<String>();
          let cut = visible < names.list.len() || names.more;
          own + if cut { "+" } else { "" }
        },
        value => format!("t:{}", bare(&value.text()?)),
      })
    })?;
    let mut date = String::new();
    for scope in &control.extradate {
      date.extend(
        scope
          .iter()
          .find_map(|call| entry.printed_date(call.group(0))),
      );
    }
    Some((context, date))
  }
}

/// The entries of the `.bib` files, by their keys.
struct Bib<'a> {
  control: &'a Control,
  entries: &'a [ParsedEntry],
  /// The place of a key, and of another that `ids` gives.
  places:  HashMap<String, usize>,
  /// The same without case, for the entry that a key in another case means.
  loose:   HashMap<String, usize>,
}

impl<'a> Bib<'a> {
  fn new(entries: &'a [ParsedEntry], control: &'a Control) -> Self {
    let mut bib = Bib {
      control,
      entries,
      places: HashMap::default(),
      loose: HashMap::default(),
    };
    for (place, entry) in entries.iter().enumerate() {
      bib.places.entry(entry.key.clone()).or_insert(place);
    }
    for (place, entry) in entries.iter().enumerate() {
      for id in bib.given(place, "ids").into_iter().flat_map(items) {
        bib.places.entry(id.to_string()).or_insert(place);
      }
      bib.loose.entry(entry.key.to_lowercase()).or_insert(place);
    }
    bib
  }

  fn find(&self, key: &str) -> Option<usize> {
    let key = key.trim();
    self
      .places
      .get(key)
      .or_else(|| self.loose.get(&key.to_lowercase()))
      .copied()
  }

  fn given(&self, place: usize, field: &str) -> Option<&'a str> {
    let fields = &self.entries[place].fields;
    fields
      .iter()
      .find(|(name, _)| name == field)
      .map(|(_, value)| value.as_str())
  }

  fn entry(&self, place: usize) -> Entry {
    let fields = self.fields(place, &[]);
    Entry::read(
      &self.entries[place].key,
      self.kind(place),
      &fields,
      self.control,
    )
  }

  fn kind(&self, place: usize) -> &str {
    let kind = &self.entries[place].entry_type;
    self.control.type_map.get(kind).unwrap_or(kind)
  }

  /// What an entry has from a `crossref` parent that is not listed itself.
  fn inherited(&self, place: usize, members: &[usize]) -> Vec<(String, String)> {
    let parent = self.given(place, "crossref").and_then(|key| self.find(key));
    if parent.is_none_or(|parent| members.contains(&parent)) {
      return Vec::new();
    }
    let mut fields = self.fields(place, &[]);
    let own = self.entries[place]
      .fields
      .iter()
      .map(|(name, _)| self.control.field_map.get(name).unwrap_or(name));
    let own: HashSet<&String> = own.collect();
    fields.retain(|(name, _)| !own.contains(name));
    fields
  }

  /// The fields under biblatex's names, with those of its `crossref` (`\DeclareDataInheritance`; Biber/Entry.pm `inherit_from`).
  fn fields(&self, place: usize, within: &[usize]) -> Vec<(String, String)> {
    let mut fields: Vec<(String, String)> = Vec::new();
    for (name, value) in self.entries[place]
      .fields
      .iter()
      .filter(|(_, value)| !value.trim().is_empty())
    {
      add(
        &mut fields,
        self.control.field_map.get(name).unwrap_or(name),
        // (biber reads the file's own encoding, whatever the document's: 2512.18230)
        &decode_byte_mouth_runs(value),
      );
    }
    let parent = self.given(place, "crossref").and_then(|key| self.find(key));
    if let Some(parent) = parent.filter(|parent| *parent != place && !within.contains(parent)) {
      let kinds = (self.kind(parent), self.kind(place));
      let rules: Vec<_> = self
        .control
        .inheritance
        .iter()
        .filter(|rules| rules.joins(kinds.0, kinds.1))
        .collect();
      let dated = fields
        .iter()
        .any(|(name, _)| matches!(name.as_str(), "date" | "year"));
      for (name, value) in self.fields(parent, &[within, &[place]].concat()) {
        if dated && matches!(name.as_str(), "date" | "year" | "month") {
          continue;
        }
        let mut own = rules
          .iter()
          .flat_map(|rules| &rules.rules)
          .filter(|rule| rule.group(0) == name)
          .peekable();
        if own.peek().is_none() {
          add(&mut fields, &name, &value);
        }
        for rule in own.filter(|rule| rule.name == "inherit") {
          add(&mut fields, rule.group(1), &value);
        }
      }
    }
    fields
  }
}

/// Adds the field to those that lack it.
fn add(fields: &mut Vec<(String, String)>, name: &str, value: &str) {
  if !fields.iter().any(|(own, _)| own == name) {
    fields.push((name.to_string(), value.to_string()));
  }
}
