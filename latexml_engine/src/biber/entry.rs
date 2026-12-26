//! An entry as biber reads it from a `.bib`: its names divided, its accents decoded, its dates taken apart
//! (Biber/Input/file/bibtex.pm).

use std::sync::LazyLock;

use regex::{Captures, Regex};
use rustc_hash::FxHashMap as HashMap;

use super::{
  calls::{Call, items},
  control::{Control, Kind, Options, of_type},
  text::{and_list, decode, divided, part, words},
};

/// The parts of a name, by place: [`Name::parts`].
const PARTS: [&str; 4] = ["prefix", "family", "given", "suffix"];
const PREFIX: usize = 0;
const FAMILY: usize = 1;
const GIVEN: usize = 2;
const SUFFIX: usize = 3;

#[derive(Debug, Clone, Default)]
pub(super) struct Name {
  /// Empty where the name has none.
  pub(super) parts:      [String; 4],
  /// The first letters of each part's words.
  pub(super) initials:   [String; 4],
  /// `useprefix=…` in a name written by keys.
  pub(super) use_prefix: Option<bool>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Names {
  pub(super) list: Vec<Name>,
  /// `and others`
  pub(super) more: bool,
}

#[derive(Debug, Clone)]
pub(super) enum Value {
  Names(Names),
  List(Vec<String>),
  Text(String),
}

impl Value {
  pub(super) fn names(&self) -> Option<&Names> {
    match self {
      Value::Names(names) => Some(names),
      _ => None,
    }
  }

  /// The value on one line; a list of names has none.
  pub(super) fn text(&self) -> Option<String> {
    match self {
      Value::Text(text) => Some(text.clone()),
      Value::List(list) => Some(list.join(" ")),
      Value::Names(_) => None,
    }
  }
}

#[derive(Debug, Clone)]
pub(super) struct Entry {
  pub(super) key:        String,
  pub(super) kind:       String,
  pub(super) fields:     HashMap<String, Value>,
  pub(super) options:    Options,
  /// The field its label's names come from.
  pub(super) labelname:  Option<String>,
  pub(super) labeltitle: Option<String>,
  /// What comes before `year` in the name of the label's date: "", `orig`, ….
  pub(super) labeldate:  Option<String>,
}

impl Entry {
  /// The entry that `fields`, under biblatex's names, make.
  pub(super) fn read(
    key: &str,
    kind: &str,
    fields: &[(String, String)],
    control: &Control,
  ) -> Self {
    let mut entry = Entry {
      key:        key.to_string(),
      kind:       kind.to_string(),
      fields:     HashMap::default(),
      options:    Options::default(),
      labelname:  None,
      labeltitle: None,
      labeldate:  None,
    };
    let given = |name: &str| {
      fields
        .iter()
        .find(|(own, _)| own == name)
        .map(|(_, value)| value)
    };
    for (name, value) in fields
      .iter()
      .filter(|(name, _)| !matches!(name.as_str(), "year" | "month"))
    {
      let value = match control.fields.get(name) {
        Some(Kind::Names) => Value::Names(read_names(value)),
        Some(Kind::List) => Value::List(
          and_list(value)
            .into_iter()
            .map(|item| decode(item).trim().to_string())
            .collect(),
        ),
        Some(Kind::Date) => {
          entry.read_date(name.strip_suffix("date").unwrap_or(name), value);
          continue;
        },
        _ if name == "options" => {
          entry.options.set(value);
          continue;
        },
        _ => Value::Text(decode(value)),
      };
      if !matches!(&value, Value::Names(names) if names.list.is_empty()) {
        entry.fields.insert(name.clone(), value);
      }
    }
    if let Some(year) = given("year").filter(|year| !entry.has("year") && !year.trim().is_empty()) {
      // (one that is no number stays as it is: bibtex.pm:1055)
      entry.put("year", decode(year.trim()));
    }
    if let Some(month) = given("month").filter(|_| !entry.has("month")) {
      entry.put("month", month_number(month.trim()));
    }
    entry.find_label_fields(control);
    entry
  }

  pub(super) fn has(&self, field: &str) -> bool { self.fields.contains_key(field) }

  fn put(&mut self, field: &str, text: String) {
    self.fields.insert(field.to_string(), Value::Text(text));
  }

  /// `<prefix>date={…}`: a day, a month, a year, or a range of them.
  fn read_date(&mut self, prefix: &str, value: &str) {
    static DATE: LazyLock<Regex> = LazyLock::new(|| {
      // (`-21` to `-41` is a season, or another division of the year: Biber/Date/Format.pm)
      Regex::new(r"^\s*(-?\d{4})(?:-(?:[23]\d|4[01])|-(\d\d)(?:-(\d\d)(?:T.*)?)?)?[~?%]?\s*$")
        .expect("a date")
    });
    let (start, end) = value
      .split_once('/')
      .map_or((value, None), |(start, end)| (start, Some(end)));
    for (end, date) in [("", Some(start)), ("end", end)] {
      let Some(date) = date else { continue };
      if let Some(parts) = DATE.captures(date).filter(is_in_calendar) {
        for (i, unit) in ["year", "month", "day"].into_iter().enumerate() {
          if let Some(number) = parts.get(i + 1) {
            let number = number.as_str();
            let number = if i == 0 {
              number
            } else {
              number.trim_start_matches('0')
            };
            self.put(&format!("{prefix}{end}{unit}"), number.to_string());
          }
        }
      } else if !end.is_empty() && matches!(date.trim(), "" | "..") {
        self.put(&format!("{prefix}endyear"), String::new());
      }
    }
  }

  /// The fields the label is made from: the first of the declared ones the entry has.
  fn find_label_fields(&mut self, control: &Control) {
    let declared = |calls: &HashMap<String, Vec<Call>>, holds: &dyn Fn(&Call) -> Option<String>| {
      of_type(calls, &self.kind)
        .into_iter()
        .flatten()
        .find_map(holds)
    };
    let held = |call: &Call| Some(call.group(0).trim().to_string()).filter(|field| self.has(field));
    let labelname = declared(&control.labelname, &|call| {
      held(call).filter(|field| control.uses_names(self, field))
    });
    let labeltitle = declared(&control.labeltitle, &held);
    let labeldate = control.on(self, "labeldateparts").then(|| {
      // (`\literal{nodate}` ends the search)
      let calls = of_type(&control.labeldate, &self.kind)
        .into_iter()
        .flatten();
      calls
        .take_while(|call| call.name == "field")
        .find_map(|call| {
          let field = call.group(0).trim();
          let prefix = field
            .strip_suffix("date")
            .or_else(|| field.strip_suffix("year"))?;
          let dated = |unit: &str| self.has(&format!("{prefix}{unit}"));
          (dated("year") || dated("endyear")).then(|| prefix.to_string())
        })
    });
    self.labelname = labelname;
    self.labeltitle = labeltitle;
    self.labeldate = labeldate.flatten();
  }

  /// The field a template's `name` means: `labelname`, `labeltitle`, `labelyear`, … stand for others.
  pub(super) fn real_field(&self, name: &str) -> Option<String> {
    match name {
      "labelname" => self.labelname.clone(),
      "labeltitle" => self.labeltitle.clone(),
      "labelyear" | "labelmonth" | "labelday" => Some(format!(
        "{}{}",
        self.labeldate.as_ref()?,
        &name["label".len()..]
      )),
      name => Some(name.to_string()),
    }
  }

  /// The date part a citation prints: a year with the one its range ends in.
  pub(super) fn printed_date(&self, name: &str) -> Option<String> {
    let text = self.value(name)?.text()?;
    let end = self.labeldate.as_ref().filter(|_| name == "labelyear");
    let end = end.and_then(|prefix| self.fields.get(&format!("{prefix}endyear"))?.text());
    Some(match end.filter(|end| !end.is_empty() && *end != text) {
      Some(end) => format!("{text}/{end}"),
      None => text,
    })
  }

  /// The value of a template's `name`.
  pub(super) fn value(&self, name: &str) -> Option<&Value> {
    self.fields.get(&self.real_field(name)?)
  }
}

/// Does the calendar have this month and day? biber ignores a date it cannot read.
fn is_in_calendar(date: &Captures) -> bool {
  let number = |i: usize| {
    date
      .get(i)
      .map_or(1, |part| part.as_str().parse().unwrap_or(0))
  };
  let (year, month, day) = (number(1), number(2), number(3));
  let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
  let days = match month {
    2 => 28 + i32::from(leap),
    4 | 6 | 9 | 11 => 30,
    1..=12 => 31,
    _ => 0,
  };
  (1..=days).contains(&day)
}

/// `3` for `mar`, `March`, `3` (Biber/Input/file/bibtex.pm `_hack_month`).
fn month_number(month: &str) -> String {
  let name = month.to_lowercase();
  let mut months = crate::pre_bibtex::MONTHS.iter();
  let place = months.position(|(short, _)| name.starts_with(short));
  place.map_or(name, |place| (place + 1).to_string())
}

/// A list of names. The accents are decoded first: `R\r u\v zi\v cka` is one word.
fn read_names(value: &str) -> Names {
  let mut names = Names::default();
  for name in and_list(&decode(value)) {
    if name.eq_ignore_ascii_case("others") {
      names.more = true;
    } else if !name.is_empty() {
      names.list.push(Name::read(name));
    }
  }
  names
}

impl Name {
  fn read(name: &str) -> Name {
    let mut read = Name::default();
    let pieces: Vec<&str> = divided(name, |rest| rest.starts_with(',').then_some(1));
    let mut pieces: Vec<&str> = pieces.into_iter().map(str::trim).collect();
    if pieces.last().is_some_and(|last| last.is_empty()) {
      pieces.pop();
    }
    if let Some(keys) = by_keys(name) {
      for (key, value) in keys {
        if key == "useprefix" {
          read.use_prefix = Some(value == "true");
        } else if let Some(part) = place_of(&key) {
          read.parts[part] = value.to_string();
        }
      }
    } else {
      let last = pieces.pop().unwrap_or_default();
      pieces.retain(|piece| !piece.is_empty());
      if let Some(first) = pieces.first() {
        // von Last, Jr, First: the von part is only what begins the name in lower case (`Beirão da Veiga, L.` has
        // none, where BibTeX takes `Beirão da`)
        let words = words(first);
        let lower = words
          .iter()
          .take(words.len().saturating_sub(1))
          .take_while(|w| is_lower(w))
          .count();
        read.parts[PREFIX] = words[..lower].join(" ");
        read.parts[FAMILY] = words[lower..].join(" ");
        read.parts[GIVEN] = last.to_string();
        if pieces.len() > 1 {
          read.parts[SUFFIX] = pieces[1].to_string();
        }
      } else {
        // First von Last
        let words = words(last);
        let before = &words[..words.len().saturating_sub(1)];
        let von = before
          .iter()
          .position(|w| is_lower(w))
          .unwrap_or(before.len());
        let family = before
          .iter()
          .rposition(|w| is_lower(w))
          .map_or(before.len(), |last| last + 1);
        read.parts[GIVEN] = words[..von].join(" ");
        read.parts[PREFIX] = words[von..family].join(" ");
        read.parts[FAMILY] = words[family..].join(" ");
      }
    }
    for (part, short) in read.parts.iter().zip(&mut read.initials) {
      *short = initials(part, "", "");
    }
    read
  }

  /// The part a name template calls `name`.
  pub(super) fn part(&self, name: &str) -> &str { place_of(name).map_or("", |i| &self.parts[i]) }

  /// The name as a citation prints it (biblatex.def:960 `labelname`), at the length `uniquename` says: 0 the family, 1
  /// with initials before it, 2 with the given name.
  pub(super) fn printed(&self, length: usize, prefixed: bool) -> String {
    let [prefix, family, given, suffix] = self.parts.clone();
    let prefixed = self.use_prefix.unwrap_or(prefixed);
    let short = |part: &str| initials(part, ".", " ");
    let parts = match length {
      0 if prefixed => [prefix, family].to_vec(),
      0 => return family,
      1 if prefixed => [short(&given), prefix, family, short(&suffix)].to_vec(),
      1 => [short(&given), short(&prefix), family, short(&suffix)].to_vec(),
      _ => [given, prefix, family, suffix].to_vec(),
    };
    words(&parts.join(" ")).join(" ")
  }

  /// The first letters of the part `name`.
  pub(super) fn initial(&self, name: &str) -> &str {
    place_of(name).map_or("", |i| &self.initials[i])
  }
}

/// The place of the part `name` in a [`Name`].
pub(super) fn place_of(name: &str) -> Option<usize> { PARTS.iter().position(|part| *part == name) }

/// `family=Berg, given=Jan, prefix=van den, useprefix=true`.
fn by_keys(name: &str) -> Option<Vec<(String, &str)>> {
  let pairs = items(name).map(|item| {
    let (key, value) = item.split_once('=')?;
    Some((
      key.trim().trim_matches('"').to_lowercase(),
      value.trim().trim_matches('"'),
    ))
  });
  let pairs: Vec<_> = pairs.collect::<Option<_>>()?;
  let known = |key: &str| PARTS.contains(&key.trim_end_matches("-i")) || key == "useprefix";
  pairs
    .first()
    .is_some_and(|(key, _)| known(key))
    .then_some(pairs)
}

/// Does the word belong to a von part? One that begins with a group, or with what is no letter, does not.
fn is_lower(word: &str) -> bool { word.chars().next().is_some_and(char::is_lowercase) }

/// The first letters of the words, each with `end` after it, `between` them: `J. P.` for `John Paul`, `J.-P.` for
/// `Jean-Paul` (Biber/Utils.pm:1844 `gen_initials`, Entry/Name.pm:443). A word that begins with a command stays.
fn initials(text: &str, end: &str, between: &str) -> String {
  let first = |piece: &str| {
    let first = part(piece.trim_start_matches('{'), false, 1);
    if first.starts_with(char::is_alphanumeric) {
      format!("{first}{end}")
    } else {
      piece.to_string()
    }
  };
  let text = text.replace('~', " ");
  let words = words(&text).into_iter().map(|word| {
    let pieces = divided(word, |rest| rest.starts_with('-').then_some(1));
    pieces.into_iter().map(first).collect::<Vec<_>>().join("-")
  });
  words.collect::<Vec<_>>().join(between)
}
