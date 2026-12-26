//! The `.bib` files as BibTeX reads them (bibtex.web §218-278): bytes, every value on one line, and only the entries the
//! document cites. `pre_bibtex` reads the same files for the entries' text, by Perl's rules and in characters.

use std::rc::Rc;

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{
  limits::{Budget, Limit, Limits},
  string::{BstStr, KEY, Tag, is_white},
  style::{CROSSREF, Style},
};

/// `min_crossrefs`, as bibtex sets it without an option: a work so many cited ones name in `crossref` is listed too.
const MIN_CROSSREFS: u32 = 2;

pub struct Entry {
  /// The entry's type, in lower case; `None` until the entry is found.
  pub kind:   Option<String>,
  /// The key as it is cited.
  pub key:    Rc<BstStr>,
  pub fields: Vec<Option<Rc<BstStr>>>,
}

/// The entries of the list before the style sorts them, and the `@preamble`s.
#[derive(Default)]
pub struct Database {
  pub entries:  Vec<Entry>,
  pub preamble: Vec<u8>,
}

impl Database {
  pub fn texts(&self) -> impl Iterator<Item = &Rc<BstStr>> {
    self
      .entries
      .iter()
      .flat_map(|entry| entry.fields.iter().flatten())
  }

  /// Adds the keys the entries' fields cite (`note = {See \cite{b}}`) to `cites`; whether one is new.
  pub fn add_cited(
    &self,
    cites: &mut Vec<String>,
    known: &mut HashSet<String>,
    budget: &mut Budget,
  ) -> Result<bool, Limit> {
    let before = cites.len();
    let mut keys = Vec::new();
    for value in self.texts() {
      budget.spend_text(value.len())?;
      let calls = value.bytes().windows(5).filter(|w| w == br"\cite").count();
      if calls == 0 {
        continue;
      }
      // (each may be read to the field's end)
      budget.spend_text(calls * value.len())?;
      crate::pre_bibtex::collect_cited_keys(&String::from_utf8_lossy(value.bytes()), &mut keys);
      cites.extend(
        keys
          .drain(..)
          .filter(|key| known.insert(key.to_ascii_lowercase())),
      );
    }
    Ok(cites.len() > before)
  }
}

/// Reads `sources` for the works of `cites`, in that order (`*`: all of them).
pub fn read(
  sources: &[Vec<u8>],
  cites: &[String],
  style: &Style,
  budget: &mut Budget,
) -> Result<Database, Limit> {
  let variables = (style.entry_ints + style.entry_texts) as usize;
  let mut reader = Reader {
    source: &[],
    at: 0,
    list: List::new(cites, style.fields.len(), variables, budget)?,
    budget,
    held: 0,
    over: None,
    field_numbers: style
      .fields
      .iter()
      .enumerate()
      .map(|(i, name)| (name.as_bytes(), i as u32))
      .collect(),
    style,
    macros: HashMap::default(),
    preamble: Vec::new(),
  };
  reader
    .budget
    .spend(reader.list.entries.len() * reader.list.field_count)?;
  for source in sources {
    reader.source = source;
    reader.at = 0;
    reader.read_file()?;
  }
  let mut entries = reader.list.finish();
  // (an entry that took its `crossref`'s fields, or stands behind one that is not listed)
  for (place, entry) in entries.iter_mut().enumerate() {
    let place = place as u32;
    for value in entry.fields.iter_mut().flatten() {
      if value.spans().iter().all(|span| span.tag.entry == place) {
        continue;
      }
      if Rc::strong_count(value) > 1 {
        reader.held += value.size();
        reader.budget.limits.check_text(reader.held)?;
      }
      Rc::make_mut(value).set_entry(place);
    }
  }
  Ok(Database {
    entries,
    preamble: reader.preamble,
  })
}

/// `cite_list` with its counts.
struct List {
  entries:     Vec<Entry>,
  /// Where an entry stands in `entries`, by its key in lower case.
  places:      HashMap<Vec<u8>, usize>,
  field_count: usize,
  /// How many variables the style keeps for an entry.
  variables:   usize,
  /// `\nocite{*}` was given: every entry is taken.
  all:         bool,
  /// The works cited after the `*`, by key in lower case, as they are spelled there: each stands where its entry does.
  after_star:  HashMap<Vec<u8>, String>,
  /// How many works the document itself cites (`old_num_cites`).
  cited:       usize,
  /// How many entries name each of the others in `crossref`, from `cited` on.
  crossrefs:   Vec<u32>,
}

impl List {
  fn new(
    cites: &[String],
    field_count: usize,
    variables: usize,
    budget: &mut Budget,
  ) -> Result<Self, Limit> {
    // (what a key takes, in steps, as measured)
    const KEY: usize = 16;
    let mut list = List {
      entries: Vec::new(),
      places: HashMap::default(),
      field_count,
      variables,
      all: false,
      after_star: HashMap::default(),
      cited: 0,
      crossrefs: Vec::new(),
    };
    for key in cites {
      budget.spend(KEY)?;
      budget.spend_text(key.len())?;
      let lower = key.to_ascii_lowercase().into_bytes();
      if key == "*" {
        list.all = true;
      } else if list.all {
        if !list.places.contains_key(&lower) {
          list.after_star.entry(lower).or_insert_with(|| key.clone());
        }
      } else {
        list.add(key.as_bytes(), lower);
        list.check(&budget.limits)?;
      }
    }
    list.cited = list.entries.len();
    Ok(list)
  }

  fn check(&self, limits: &Limits) -> Result<(), Limit> {
    limits.check_entries(self.entries.len(), self.field_count + self.variables)
  }

  fn add(&mut self, key: &[u8], lower: Vec<u8>) -> usize {
    let at = self.entries.len();
    if let Some(place) = self.places.get(&lower) {
      return *place;
    }
    self.places.insert(lower, at);
    self.entries.push(Entry {
      kind:   None,
      key:    Rc::new(BstStr::tagged(key.to_vec(), Tag {
        entry: at as u32,
        field: KEY,
        name:  None,
      })),
      fields: vec![None; self.field_count],
    });
    at
  }

  /// The place of the entry `key` the file holds here, when it is wanted and the first of its key.
  fn open(&mut self, key: &[u8]) -> Option<usize> {
    let lower = key.to_ascii_lowercase();
    match self.places.get(&lower) {
      Some(&place) => {
        // (a work only `crossref`s name is listed as its own entry spells it)
        if place >= self.cited && !self.all {
          let tag = Tag {
            entry: place as u32,
            field: KEY,
            name:  None,
          };
          self.entries[place].key = Rc::new(BstStr::tagged(key.to_vec(), tag));
        }
        self.entries[place].kind.is_none().then_some(place)
      },
      None if self.all => {
        let spelled = self.after_star.remove(&lower);
        let key = spelled.as_ref().map_or(key, |s| s.as_bytes());
        Some(self.add(key, lower))
      },
      None => None,
    }
  }

  /// Entry `child` names `key` in its `crossref`.
  fn note_crossref(&mut self, key: &[u8]) {
    if self.all {
      return;
    }
    let place = self.add(key, key.to_ascii_lowercase());
    if let Some(extra) = place.checked_sub(self.cited) {
      if self.crossrefs.len() <= extra {
        self.crossrefs.resize(extra + 1, 0);
      }
      self.crossrefs[extra] += 1;
    }
  }

  /// Hands the fields down, and leaves out what was not found or is named by too few (bibtex.web §277-283).
  fn finish(mut self) -> Vec<Entry> {
    let crossref = CROSSREF as usize;
    let parent = |list: &Self, child: usize| {
      let key = list.entries[child].fields[crossref].as_ref()?;
      list.places.get(&key.bytes().to_ascii_lowercase()).copied()
    };
    for child in 0..self.entries.len() {
      let Some(parent) = parent(&self, child) else {
        continue;
      };
      let key = self.entries[parent].key.clone();
      let inherited = self.entries[parent].fields.clone();
      let fields = &mut self.entries[child].fields;
      fields[crossref] = Some(key);
      for (own, theirs) in fields.iter_mut().zip(inherited).skip(1) {
        if own.is_none() {
          *own = theirs;
        }
      }
    }
    let listed = |list: &Self, place: usize| {
      list.entries[place].kind.is_some()
        && (list.all || place < list.cited || list.crossrefs[place - list.cited] >= MIN_CROSSREFS)
    };
    let gone: Vec<usize> = (0..self.entries.len())
      .filter(|child| {
        self.entries[*child].fields[crossref].is_some()
          && !parent(&self, *child).is_some_and(|parent| listed(&self, parent))
      })
      .collect();
    for child in gone {
      self.entries[child].fields[crossref] = None;
    }
    let keep: Vec<bool> = (0..self.entries.len()).map(|i| listed(&self, i)).collect();
    let mut keep = keep.into_iter();
    self.entries.retain(|_| keep.next().unwrap_or(false));
    self.entries
  }
}

struct Reader<'a> {
  source:        &'a [u8],
  at:            usize,
  list:          List,
  field_numbers: HashMap<&'a [u8], u32>,
  style:         &'a Style,
  /// The files' `@string`s, which go before the style's `MACRO`s.
  macros:        HashMap<Vec<u8>, Vec<u8>>,
  preamble:      Vec<u8>,
  budget:        &'a mut Budget,
  /// The bytes of the fields, macros and preambles kept.
  held:          usize,
  /// The limit a value passed.
  over:          Option<Limit>,
}

impl Reader<'_> {
  /// Past white space, to the character there; `None` at the end of the file.
  fn peek(&mut self) -> Option<u8> {
    while self.source.get(self.at).is_some_and(|c| is_white(*c)) {
      self.at += 1;
    }
    self.source.get(self.at).copied()
  }

  fn expect(&mut self, c: u8) -> Option<()> { (self.peek()? == c).then(|| self.at += 1) }

  /// The commands and entries of a file: everything outside them is a comment, and one in error is left where it is.
  fn read_file(&mut self) -> Result<(), Limit> {
    self.budget.spend_text(self.source.len())?;
    while let Some(next) = self.source[self.at..].iter().position(|c| *c == b'@') {
      self.at += next + 1;
      self.read_item();
      if let Some(limit) = self.over {
        return Err(limit);
      }
      // (an item makes one entry, and one more for its `crossref`)
      self.list.check(&self.budget.limits)?;
      self.budget.spend(self.list.field_count)?;
    }
    Ok(())
  }

  /// `None` where a limit is passed.
  fn within(&mut self, check: impl FnOnce(&mut Budget) -> Result<(), Limit>) -> Option<()> {
    self.over = check(self.budget).err();
    self.over.is_none().then_some(())
  }

  /// Takes note of `text` bytes that stay.
  fn hold(&mut self, text: usize) -> Option<()> {
    self.held += text;
    let held = self.held;
    self.within(|budget| budget.limits.check_text(held))
  }

  fn read_item(&mut self) -> Option<()> {
    self.peek()?;
    let kind = self.identifier()?;
    if kind == b"comment" {
      return Some(());
    }
    let close = match self.peek()? {
      b'{' => b'}',
      b'(' => b')',
      _ => return None,
    };
    self.at += 1;
    match &kind[..] {
      b"preamble" => {
        let value = self.value()?;
        self.hold(value.len())?;
        self.preamble.extend(value);
        self.expect(close)
      },
      b"string" => {
        self.peek()?;
        let name = self.identifier()?;
        self.expect(b'=')?;
        let value = self.value()?;
        self.hold(value.len())?;
        self.macros.insert(name, value);
        self.expect(close)
      },
      _ => self.read_entry(kind, close),
    }
  }

  fn read_entry(&mut self, kind: Vec<u8>, close: u8) -> Option<()> {
    self.peek()?;
    let start = self.at;
    // (a key in parentheses may hold a `}`, one in braces a `)`)
    while let Some(c) = self.source.get(self.at)
      && !(is_white(*c) || *c == b',' || (close == b'}' && *c == close))
    {
      self.at += 1;
    }
    let source = self.source;
    let place = self.list.open(&source[start..self.at]);
    if let Some(place) = place {
      self.list.entries[place].kind = Some(String::from_utf8_lossy(&kind).into_owned());
    }
    while self.peek()? != close {
      self.expect(b',')?;
      if self.peek()? == close {
        break;
      }
      let name = self.identifier()?;
      self.expect(b'=')?;
      let field = self.field_numbers.get(&name[..]).copied();
      let value = self.value()?;
      let (Some(place), Some(field)) = (place, field) else {
        continue;
      };
      // (the first of two fields of one name counts)
      if self.list.entries[place].fields[field as usize].is_some() {
        continue;
      }
      let value = trim(&value);
      self.hold(value.len())?;
      if field == CROSSREF {
        self.list.note_crossref(value);
      }
      let tag = Tag {
        entry: place as u32,
        field,
        name: None,
      };
      self.list.entries[place].fields[field as usize] =
        Some(Rc::new(BstStr::tagged(value.to_vec(), tag)));
    }
    self.at += 1;
    Some(())
  }

  /// A name, in lower case (bibtex.web §38 `id_class`, §90 `scan_identifier`).
  fn identifier(&mut self) -> Option<Vec<u8>> {
    let start = self.at;
    if self.source.get(start).is_some_and(u8::is_ascii_digit) {
      return None;
    }
    while self
      .source
      .get(self.at)
      .is_some_and(|c| c.is_ascii_graphic() && !b"\"#%'(),={}".contains(c) || *c >= 128)
    {
      self.at += 1;
    }
    (self.at > start).then(|| self.source[start..self.at].to_ascii_lowercase())
  }

  /// A value: strings, numbers and macros joined by `#`, each run of white space one space.
  fn value(&mut self) -> Option<Vec<u8>> {
    let mut value = Vec::new();
    loop {
      match self.peek()? {
        open @ (b'{' | b'"') => {
          self.at += 1;
          let mut level = 0usize;
          loop {
            let c = *self.source.get(self.at)?;
            self.at += 1;
            match c {
              b'"' if open == b'"' && level == 0 => break,
              b'}' if level == 0 => {
                if open == b'{' {
                  break;
                }
                return None;
              },
              b'{' => level += 1,
              b'}' => level -= 1,
              _ => {},
            }
            push_compressed(&mut value, c);
          }
        },
        c if c.is_ascii_digit() => {
          while let Some(c) = self.source.get(self.at).filter(|c| c.is_ascii_digit()) {
            value.push(*c);
            self.at += 1;
          }
        },
        _ => {
          // (an undefined macro is empty)
          let name = self.identifier()?;
          let of_style = || self.style.macros.get(std::str::from_utf8(&name).ok()?);
          for c in self
            .macros
            .get(&name)
            .or_else(of_style)
            .into_iter()
            .flatten()
          {
            push_compressed(&mut value, *c);
          }
        },
      }
      self.within(|budget| {
        budget.limits.check_string(value.len())?;
        budget.spend_text(value.len())
      })?;
      if self.peek()? != b'#' {
        return Some(value);
      }
      self.at += 1;
    }
  }
}

fn push_compressed(value: &mut Vec<u8>, c: u8) {
  if !is_white(c) {
    value.push(c);
  } else if value.last() != Some(&b' ') {
    value.push(b' ');
  }
}

fn trim(value: &[u8]) -> &[u8] {
  let value = value.strip_prefix(b" ").unwrap_or(value);
  value.strip_suffix(b" ").unwrap_or(value)
}
