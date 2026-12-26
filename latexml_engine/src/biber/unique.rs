//! `uniquename` and `uniquelist`: how much of a name, and how many of a work's names, tell it from the other works of
//! the list (Biber.pm, `create_uniquename_info` to `generate_uniquelist`). Each depends on the other, so both are made
//! anew until nothing changes.

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{
  control::Control,
  entry::{Entry, Name},
};

/// A name at its three lengths: the family, with the given name's initials, with the given name.
type Spelled = [String; 3];

/// How a work's label names are told from the others', by its place in the list.
#[derive(Debug, Clone, Default)]
pub(super) struct Unique {
  names:            HashMap<usize, Vec<Spelled>>,
  /// The first authors of each family name.
  first:            HashMap<String, HashSet<String>>,
  /// The length each of its names needs; the family alone where there is none.
  length:           HashMap<usize, Vec<usize>>,
  /// How many of its names it needs, where that is more than the options say.
  pub(super) count: HashMap<usize, usize>,
}

struct Row<'a> {
  work:    usize,
  spelled: Vec<Spelled>,
  more:    bool,
  year:    String,
  /// `uniquename`: "false", or its scope ("", "all", "min") and whether the full given name may be used.
  scope:   Option<(&'a str, bool)>,
  list:    bool,
  /// `uniquelist=minyear`
  by_year: bool,
  limits:  (usize, usize),
}

impl Unique {
  pub(super) fn of(entries: &[Entry], control: &Control) -> Unique {
    let rows: Vec<Row> = entries
      .iter()
      .enumerate()
      .filter_map(|(i, e)| Row::of(i, e, control))
      .collect();
    let mut unique = Unique::default();
    if rows.iter().any(|row| row.scope.is_some() || row.list) {
      for _ in 0..10 {
        let (length, lengths_in_all) = name_lengths(&rows, &unique.count);
        let count = name_counts(&rows, &lengths_in_all);
        let settled = length == unique.length && count == unique.count;
        (unique.length, unique.count) = (length, count);
        if settled {
          break;
        }
      }
    }
    for [family, _, own] in rows.iter().filter_map(|row| row.spelled.first()) {
      let first = unique.first.entry(family.clone()).or_default();
      first.insert(own.clone());
    }
    unique.names = rows
      .into_iter()
      .map(|row| (row.work, row.spelled))
      .collect();
    unique
  }

  /// The length (0 to 2) the work's name `i` needs.
  pub(super) fn length_of(&self, work: usize, i: usize) -> usize {
    let lengths = self.length.get(&work);
    lengths
      .and_then(|lengths| lengths.get(i))
      .copied()
      .unwrap_or(0)
  }

  /// Has no other first author the family name of the work's (Biber.pm `process_uniqueprimaryauthor`)?
  pub(super) fn is_first_author_alone(&self, work: usize) -> bool {
    let first = self.names.get(&work).and_then(|names| names.first());
    first.is_none_or(|[family, ..]| self.first.get(family).is_none_or(|own| own.len() < 2))
  }

  /// The first `visible` names of the work, as short as they are its own.
  pub(super) fn names(&self, work: usize, visible: usize) -> impl Iterator<Item = &str> {
    let names = self
      .names
      .get(&work)
      .into_iter()
      .flatten()
      .take(visible)
      .enumerate();
    names.map(move |(i, name)| name[self.length_of(work, i)].as_str())
  }
}

impl<'a> Row<'a> {
  fn of(work: usize, entry: &'a Entry, control: &'a Control) -> Option<Row<'a>> {
    let names = entry.value("labelname")?.names()?;
    let prefixed = control.on(entry, "useprefix");
    let scope = control
      .option(entry, "uniquename")
      .filter(|scope| *scope != "false")
      .map(|scope| {
        let short = scope
          .strip_suffix("init")
          .or_else(|| scope.strip_suffix("full"))
          .unwrap_or(scope);
        // (biblatex.sty:16493-16522: `giveninits` leaves no full name to print)
        (
          short,
          scope.ends_with("full") && !control.on(entry, "giveninits"),
        )
      });
    let list = control.option(entry, "uniquelist").unwrap_or("false");
    Some(Row {
      work,
      spelled: names
        .list
        .iter()
        .map(|name| spelled(name, prefixed))
        .collect(),
      more: names.more,
      year: entry
        .value("labelyear")
        .and_then(|year| year.text())
        .unwrap_or_default(),
      scope,
      list: list != "false",
      // (biblatex.sty:16523-16529)
      by_year: list == "minyear" && control.on(entry, "labeldateparts"),
      limits: control.name_limits(entry, "cite"),
    })
  }

  /// Whether each name is printed, with `count` names needed.
  fn visible(&self, count: Option<&usize>) -> Vec<bool> {
    let (most, least) = self.limits;
    let all = self.more
      || self.spelled.len() <= most
      || self
        .scope
        .is_some_and(|(scope, _)| scope.starts_with("all"));
    let shown = count.copied().unwrap_or(0).max(least);
    (0..self.spelled.len()).map(|i| all || i < shown).collect()
  }
}

fn spelled(name: &Name, prefixed: bool) -> Spelled {
  let bare = |text: &str| text.replace(['{', '}'], "");
  let prefix = if name.use_prefix.unwrap_or(prefixed) {
    name.part("prefix")
  } else {
    ""
  };
  let base = bare(&format!("{prefix}{}", name.part("family")));
  [
    base.clone(),
    format!("{base}\0{}", name.initial("given")),
    format!("{base}\0{}", bare(name.part("given"))),
  ]
}

type Lengths = HashMap<usize, Vec<usize>>;

/// The length at which each name is only its own: among the names printed, and among all.
fn name_lengths(rows: &[Row], count: &HashMap<usize, usize>) -> (Lengths, Lengths) {
  // `min…`: names are told apart only between works whose families are the same
  let scopes: Vec<(Vec<bool>, String, Option<String>)> = rows
    .iter()
    .map(|row| {
      let visible = row.visible(count.get(&row.work));
      let shown = |length: usize| -> Vec<&str> {
        let names = row
          .spelled
          .iter()
          .zip(&visible)
          .filter(|(_, visible)| **visible);
        names.map(|(name, _)| name[length].as_str()).collect()
      };
      match row.scope {
        Some((scope, _)) if scope.starts_with("min") => {
          let cut = if row.more || visible.contains(&false) {
            "+"
          } else {
            ""
          };
          let group = shown(0).join("|") + cut;
          let whole = shown(2).join("|");
          (visible, group, Some(whole))
        },
        _ => (visible, String::new(), None),
      }
    })
    .collect();
  let mut printed: HashMap<(&str, &str), HashSet<&str>> = HashMap::default();
  let mut all: HashMap<(&str, &str), HashSet<&str>> = HashMap::default();
  for (row, (visible, group, whole)) in rows.iter().zip(&scopes) {
    let Some((_, full)) = row.scope else { continue };
    let last = if full { 2 } else { 1 };
    for (name, visible) in row.spelled.iter().zip(visible) {
      let own = whole.as_deref().unwrap_or(&name[last]);
      for spelling in &name[..=last] {
        if *visible {
          printed.entry((spelling, group)).or_default().insert(own);
        }
        all.entry((spelling, group)).or_default().insert(own);
      }
    }
  }
  let lengths = |held: &HashMap<(&str, &str), HashSet<&str>>| -> Lengths {
    let rows = rows.iter().zip(&scopes).filter_map(|(row, (_, group, _))| {
      let last = if row.scope?.1 { 2 } else { 1 };
      let lengths = row.spelled.iter().map(|name| {
        let alone = |spelling: &String| {
          held
            .get(&(spelling.as_str(), group.as_str()))
            .is_some_and(|own| own.len() == 1)
        };
        name[..=last].iter().position(alone).unwrap_or(0)
      });
      Some((row.work, lengths.collect()))
    });
    rows.collect()
  };
  (lengths(&printed), lengths(&all))
}

/// How many names each work needs: as many as no other list begins with.
fn name_counts(rows: &[Row], lengths: &Lengths) -> HashMap<usize, usize> {
  let lists: Vec<(&Row, Vec<&str>)> = rows
    .iter()
    .filter(|row| row.list)
    .map(|row| {
      let lengths = lengths.get(&row.work);
      let length = |i: usize| lengths.map_or(0, |lengths| lengths[i]);
      let names = row.spelled.iter().enumerate();
      (
        row,
        names.map(|(i, name)| name[length(i)].as_str()).collect(),
      )
    })
    .collect();
  let mut beginnings: HashMap<&[&str], usize> = HashMap::default();
  let mut whole: HashMap<&[&str], usize> = HashMap::default();
  let mut in_year: HashMap<(&[&str], &str), HashSet<&[&str]>> = HashMap::default();
  for (row, names) in &lists {
    for i in 1..=names.len() {
      *beginnings.entry(&names[..i]).or_default() += 1;
    }
    *whole.entry(names).or_default() += 1;
    if names.len() > row.limits.0 {
      in_year
        .entry((&names[..row.limits.1.min(names.len())], &row.year))
        .or_default()
        .insert(names);
    }
  }
  let mut counts = HashMap::default();
  for (row, names) in &lists {
    let (most, least) = row.limits;
    if names.len() <= most {
      continue;
    }
    let cut = |i: usize| {
      in_year
        .get(&(&names[..i], row.year.as_str()))
        .is_some_and(|lists| lists.len() == 1)
    };
    if row.by_year && (1..=least).any(cut) {
      continue;
    }
    let first = (1..=names.len()).find(|i| beginnings.get(&names[..*i]) == Some(&1));
    let mut count = first.unwrap_or(names.len());
    if count <= 1 || (count <= least && least != names.len()) {
      continue;
    }
    // The other lists of its year (for `minyear`), or all.
    let others = || {
      let same_year = lists
        .iter()
        .filter(|(other, _)| !row.by_year || other.year == row.year);
      same_year.map(|(_, names)| names)
    };
    if whole.get(&names[..count]).is_some_and(|works| *works > 1) {
      let shared = whole.keys().filter(|other| **other != &names[..count]);
      let shared = shared.map(|other| {
        other
          .iter()
          .zip(&names[..count])
          .take_while(|(a, b)| a == b)
          .count()
      });
      let Some(longest) = shared.filter(|shared| *shared > 0).max() else {
        continue;
      };
      count = (longest + 1).min(count);
    } else if names.len() > count
      && !others().any(|other| {
        other.len() >= count
          && other[..count - 1] == names[..count - 1]
          && other[count - 1] != names[count - 1]
      })
    {
      count -= 1;
    }
    counts.insert(row.work, count);
  }
  counts
}
