//! `labelalpha`: the label a `\DeclareLabelalphaTemplate` makes (Biber/Internals.pm, `_genlabel`).

use super::{
  calls::Call,
  control::{Control, Kind, of_type},
  entry::{Entry, Name, Names, Value},
  text::{for_label, part},
};

/// A label as printed, and as it is sorted.
#[derive(Debug, Clone, Default)]
pub struct Label {
  pub printed: String,
  pub sorted:  String,
}

impl Label {
  fn same(text: String) -> Label {
    Label {
      sorted:  text.clone(),
      printed: text,
    }
  }
}

/// What makes the labels of a list.
pub(super) struct Maker<'a> {
  pub(super) control: &'a Control,
  /// `\labelalphaothers`, `\sortalphaothers`
  pub(super) others:  &'a Label,
}

impl Maker<'_> {
  /// The label of `entry`; `None` where it has none, or its template asks for widths that depend on the other works
  /// (`varwidth`, no paper of 793 does).
  pub(super) fn label(&self, entry: &Entry) -> Option<Label> {
    if !self.control.on(entry, "labelalpha") || self.control.on(entry, "skiplab") {
      return None;
    }
    let template = of_type(&self.control.label, &entry.kind)?;
    let mut options = template.iter().flatten().flat_map(|part| &part.options);
    if options.any(|options| options.contains("varwidth")) {
      return None;
    }
    let mut label = Label::default();
    for element in template {
      let parts = element.iter().filter(|part| self.applies(entry, part));
      let mut made = parts.map(|part| (part, self.part(entry, part)));
      if let Some((part, text)) = made.find(|(_, text)| !text.printed.is_empty()) {
        label.printed += &text.printed;
        label.sorted += &text.sorted;
        if part.is("final") {
          break;
        }
      }
    }
    (!label.printed.is_empty()).then_some(label)
  }

  /// `ifnames=<range>`: only for a work with that many names in its label.
  fn applies(&self, entry: &Entry, part: &Call) -> bool {
    let Some(range) = part.setting("ifnames") else {
      return true;
    };
    let names = entry.value(part.group(0)).and_then(Value::names);
    names.is_some_and(|names| {
      let count = self.spelled(entry, names);
      let (first, last) = range.split_once('-').unwrap_or((range, range));
      first.parse().map_or(true, |first: usize| count >= first)
        && last.parse().map_or(true, |last: usize| count <= last)
    })
  }

  /// How many names the label spells.
  fn spelled(&self, entry: &Entry, names: &Names) -> usize {
    let (most, least) = self.control.name_limits(entry, "alpha");
    if names.list.len() <= most {
      names.list.len()
    } else {
      least
    }
  }

  fn part(&self, entry: &Entry, call: &Call) -> Label {
    let name = call.group(0);
    if call.name == "literal" {
      return Label::same(escaped(name));
    }
    if matches!(name, "citekey" | "entrykey") {
      return Label::same(escaped(&shaped(&entry.key, call)));
    }
    let real = entry.real_field(name);
    if let Some(Value::Names(names)) = real.as_ref().and_then(|name| entry.fields.get(name)) {
      let used =
        entry.labelname.is_some() && real.is_some_and(|name| self.control.uses_names(entry, &name));
      return if used {
        self.names(entry, names, call)
      } else {
        Label::default()
      };
    }
    if let Some(text) = entry.value(name).and_then(Value::text) {
      // (Internals.pm `_dispatch_table_label`: these three stay as they are)
      let as_is = matches!(name, "label" | "shorthand" | "sortkey");
      let text = if as_is {
        text
      } else {
        for_label(&text, &self.control.nolabel)
      };
      return Label::same(shaped(&text, call));
    }
    let known = self.control.fields.contains_key(name)
      || name.starts_with("label")
      || self.is_date_part(name);
    // (what is no field is a literal)
    if known {
      Label::default()
    } else {
      Label::same(escaped(name))
    }
  }

  fn is_date_part(&self, name: &str) -> bool {
    self.control.integer(name) && self.control.fields.get(name) != Some(&Kind::Integer)
  }

  fn names(&self, entry: &Entry, names: &Names, call: &Call) -> Label {
    let spelled = self.spelled(entry, names);
    let (start, end) = match call.setting("names") {
      Some(range) => {
        let (first, last) = range.split_once('-').unwrap_or(("", range));
        let last = if last == "+" {
          spelled
        } else {
          last.parse().unwrap_or(usize::MAX)
        };
        (
          first.parse().unwrap_or(1).max(1) - 1,
          last.min(names.list.len()),
        )
      },
      None => (0, spelled),
    };
    let prefixed = self.control.on(entry, "useprefix");
    let shown = names.list.iter().take(end).skip(start);
    let text = shown.map(|name| self.name(name, prefixed, call)).collect();
    let mut label = Label::same(text);
    if !call.is("noalphaothers") && (names.list.len() > end || names.more) {
      label.printed += &self.others.printed;
      label.sorted += &self.others.sorted;
    }
    label
  }

  /// One name, by `\DeclareLabelalphaNameTemplate`: the parts before (`pre`) with widths of their own, then the others
  /// in the width the label's template gives.
  fn name(&self, name: &Name, prefixed: bool, call: &Call) -> String {
    let (mut before, mut text) = (String::new(), String::new());
    for part_of in &self.control.label_names {
      let which = part_of.group(0);
      if part_of.is("use") && which == "prefix" && !name.use_prefix.unwrap_or(prefixed) {
        continue;
      }
      let value = for_label(name.part(which), &self.control.nolabel);
      let width = part_of.number("strwidth");
      if part_of.is("pre") {
        before += &cut(&value, false, width.unwrap_or(1), part_of.is("compound"));
      } else if let Some(given) = call.number("strwidth") {
        let right = part_of.setting("strside").or(call.setting("strside")) == Some("right");
        text += &cut(
          &value,
          right,
          width.unwrap_or(given),
          part_of.is("compound"),
        );
      } else {
        text += &value;
      }
    }
    before + &text
  }
}

/// `width` characters of `text`, of each of its words for a `compound` part.
fn cut(text: &str, right: bool, width: usize, compound: bool) -> String {
  let divider = |c: char| c.is_whitespace() || matches!(c, '-' | '~' | '\u{2010}'..='\u{2015}');
  let words = text
    .split(divider)
    .filter(|word| compound && !word.is_empty());
  if compound {
    words.map(|word| part(word, right, width)).collect()
  } else {
    part(text, right, width).to_string()
  }
}

/// A field's text in the width of the template.
fn shaped(text: &str, call: &Call) -> String {
  let right = call.setting("strside") == Some("right");
  let width = call.number("strwidth").unwrap_or(usize::MAX);
  part(text, right, width).to_string()
}

/// `escape_label` (Biber/Utils.pm:765), for the text no field holds.
fn escaped(text: &str) -> String {
  let mut tex = String::with_capacity(text.len());
  let mut chars = text.chars().peekable();
  while let Some(c) = chars.next() {
    let special = |c: char| matches!(c, '_' | '^' | '$' | '#' | '%' | '&');
    let own = c == '\\' && chars.peek().is_some_and(|next| special(*next));
    let c = if own { chars.next().unwrap_or(c) } else { c };
    if special(c) {
      tex.push('\\');
    }
    match c {
      '~' => tex.push_str(r"{\textasciitilde}"),
      '<' => tex.push_str(r"{\textless}"),
      '>' => tex.push_str(r"{\textgreater}"),
      c => tex.push(c),
    }
  }
  tex
}
