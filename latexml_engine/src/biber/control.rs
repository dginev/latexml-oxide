//! What biblatex tells biber in the `.bcf`: the options and the templates, as the last declaration of each left them.

use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

use super::{
  calls::{Call, body, items, settings},
  entry::Entry,
  text::PATTERNS,
};

/// What a field of the data model holds (blx-dm.def `\DeclareDatamodelFields`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
  Names,
  List,
  Integer,
  Date,
  Text,
}

/// Options by name, `true` and `false` for the switches.
#[derive(Debug, Clone, Default)]
pub(super) struct Options(HashMap<String, String>);

impl Options {
  /// Takes the settings of `list`, those that set others with them (biblatex.sty:15249-15293, :15838, :16096-16132,
  /// :16253; blx-compat.def:225, :261).
  pub(super) fn set(&mut self, list: &str) {
    for (key, value) in settings(list) {
      let switch = matches!(value, "true" | "false");
      let names: &[&str] = match key {
        "maxnames" => &["maxcitenames", "maxbibnames", "maxsortnames"],
        "minnames" => &["mincitenames", "minbibnames", "minsortnames"],
        "maxbibnames" => &["maxbibnames", "maxsortnames"],
        "minbibnames" => &["minbibnames", "minsortnames"],
        "labelyear" => &["labeldateparts"],
        "labeldate" if switch => &["labeldateparts"],
        "firstinits" => &["giveninits"],
        "dataonly" => &["skiplab"],
        name => &[name],
      };
      let value = if key == "uniquename" && value == "true" {
        "full"
      } else {
        value
      };
      for name in names {
        self.0.insert((*name).to_string(), value.to_string());
      }
    }
  }

  pub(super) fn get(&self, name: &str) -> Option<&str> { self.0.get(name).map(String::as_str) }
}

/// The key of a declaration for every entry type.
const ALL: &str = "";

/// biblatex's declarations of one kind, by entry type.
type ByType<T> = HashMap<String, T>;

/// The declaration for the type `kind`, else the one for all.
pub(super) fn of_type<'a, T>(declared: &'a ByType<T>, kind: &str) -> Option<&'a T> {
  declared.get(kind).or_else(|| declared.get(ALL))
}

/// `\DeclareDataInheritance{parents}{children}{rules}`.
#[derive(Debug, Clone)]
pub(super) struct Inheritance {
  parents:          Vec<String>,
  children:         Vec<String>,
  pub(super) rules: Vec<Call>,
}

impl Inheritance {
  pub(super) fn joins(&self, parent: &str, child: &str) -> bool {
    let names = |list: &[String], kind: &str| list.iter().any(|name| name == "*" || name == kind);
    names(&self.parents, parent) && names(&self.children, child)
  }
}

#[derive(Debug, Clone)]
pub struct Control {
  pub(super) options:       Options,
  pub(super) type_options:  ByType<Options>,
  pub(super) fields:        HashMap<String, Kind>,
  field_sets:               HashMap<String, Vec<Call>>,
  pub(super) type_map:      HashMap<String, String>,
  pub(super) field_map:     HashMap<String, String>,
  pub(super) inheritance:   Vec<Inheritance>,
  pub(super) labelname:     ByType<Vec<Call>>,
  pub(super) labeltitle:    ByType<Vec<Call>>,
  pub(super) labeldate:     ByType<Vec<Call>>,
  pub(super) extradate:     Vec<Vec<Call>>,
  pub(super) extra_context: ByType<Vec<Call>>,
  pub(super) label:         ByType<Vec<Vec<Call>>>,
  pub(super) label_names:   Vec<Call>,
  pub(super) name_key:      Vec<Vec<Call>>,
  /// The names a sort key spells: those of a citation, not of the list (`\visibility{cite}`).
  pub(super) as_cited:      bool,
  sorting:                  HashMap<String, String>,
  pub(super) presort:       ByType<String>,
  pub(super) excluded:      ByType<String>,
  pub(super) included:      ByType<String>,
  nosort:                   Option<Vec<(String, Regex)>>,
  pub(super) nolabel:       Vec<Regex>,
}

impl Default for Control {
  /// biblatex.sty:16387-16407, :887-888: the options before any file.
  fn default() -> Self {
    let mut options = Options::default();
    options.set(
      "sorting=nty,sortcase,sortupper,maxnames=3,minnames=1,maxalphanames=3,minalphanames=1,mincrossrefs=2,minxrefs=2,\
       usetranslator=false,uniquename=false,uniquelist=false",
    );
    Control {
      options,
      type_options: HashMap::default(),
      fields: HashMap::default(),
      field_sets: HashMap::default(),
      type_map: HashMap::default(),
      field_map: HashMap::default(),
      inheritance: Vec::new(),
      labelname: HashMap::default(),
      labeltitle: HashMap::default(),
      labeldate: HashMap::default(),
      extradate: Vec::new(),
      extra_context: HashMap::default(),
      label: HashMap::default(),
      label_names: Vec::new(),
      name_key: Vec::new(),
      as_cited: false,
      sorting: HashMap::default(),
      presort: HashMap::default(),
      excluded: HashMap::default(),
      included: HashMap::default(),
      nosort: None,
      nolabel: vec![PATTERNS.nolabel.clone()],
    }
  }
}

/// The declarations [`Control::declare`] reads, with the arguments biblatex.sty gives them.
pub const DECLARATIONS: &[(&str, &str)] = &[
  ("DeclareDatamodelFields", "[]{}"),
  ("DeclareDatafieldSet", "{}{}"),
  ("DeclareDriverSourcemap", "[]{}"),
  ("DeclareDataInheritance", "[]{}{}{}"),
  ("ResetDataInheritance", ""),
  ("DeclareLabelname", "[]{}"),
  ("DeclareLabeltitle", "[]{}"),
  ("DeclareLabeldate", "[]{}"),
  ("DeclareExtradate", "{}"),
  ("DeclareExtradateContext", "[]{}"),
  ("DeclareLabelalphaTemplate", "[]{}"),
  ("DeclareLabelalphaNameTemplate", "[]{}"),
  ("DeclareSortingNamekeyTemplate", "[]{}"),
  ("DeclareSortingNamekeyScheme", "[]{}"),
  ("DeclareSortingTemplate", "[]{}{}"),
  ("DeclareSortingScheme", "[]{}{}"),
  ("DeclarePresort", "[]{}"),
  ("DeclareSortExclusion", "{}{}"),
  ("DeclareSortInclusion", "{}{}"),
  ("DeclareNosort", "{}"),
  ("DeclareNolabel", "{}"),
];

/// Does [`Control::declare`] read the command `name`?
pub fn is_declaration(name: &str) -> bool {
  name == "ExecuteBibliographyOptions" || DECLARATIONS.iter().any(|(own, _)| *own == name)
}

impl Control {
  /// Takes one of the [`DECLARATIONS`], or options; the last of a kind is the one that counts.
  pub fn declare(&mut self, call: &Call) {
    let types = call.options.as_deref().unwrap_or_default();
    let first = call.group(0);
    match call.name.as_str() {
      "ExecuteBibliographyOptions" if types.trim().is_empty() => self.options.set(first),
      "ExecuteBibliographyOptions" => {
        for kind in items(types) {
          self
            .type_options
            .entry(kind.to_string())
            .or_default()
            .set(first);
        }
      },
      "DeclareDatamodelFields" => {
        let kind = match (call.setting("type"), call.setting("datatype")) {
          (_, Some("name")) => Kind::Names,
          (Some("list"), _) => Kind::List,
          (_, Some("integer" | "datepart")) => Kind::Integer,
          (_, Some("date")) => Kind::Date,
          _ => Kind::Text,
        };
        self
          .fields
          .extend(items(first).map(|name| (name.to_string(), kind)));
      },
      "DeclareDatafieldSet" => {
        self
          .field_sets
          .insert(first.trim().to_lowercase(), body(call.group(1)));
      },
      "DeclareDriverSourcemap" => {
        for step in body(first).iter().flat_map(|map| body(map.group(0))) {
          for (map, source, target) in [
            (&mut self.type_map, "typesource", "typetarget"),
            (&mut self.field_map, "fieldsource", "fieldtarget"),
          ] {
            if let (Some(source), Some(target)) = (step.setting(source), step.setting(target)) {
              map.insert(source.to_lowercase(), target.to_lowercase());
            }
          }
        }
      },
      "DeclareDataInheritance" => {
        let names = |list: &str| items(list).map(str::to_string).collect();
        self.inheritance.push(Inheritance {
          parents:  names(first),
          children: names(call.group(1)),
          rules:    body(call.group(2)),
        });
      },
      "ResetDataInheritance" => self.inheritance.clear(),
      "DeclareLabelname" => by_type(&mut self.labelname, types, &body(first)),
      "DeclareLabeltitle" => by_type(&mut self.labeltitle, types, &body(first)),
      "DeclareLabeldate" => by_type(&mut self.labeldate, types, &body(first)),
      "DeclareExtradateContext" => by_type(&mut self.extra_context, types, &body(first)),
      "DeclareExtradate" => self.extradate = nested(first),
      "DeclareLabelalphaTemplate" => by_type(&mut self.label, types, &nested(first)),
      // (a template with a name of its own is a reference context's, which the `.bib` route does not have)
      "DeclareLabelalphaNameTemplate" if types.trim().is_empty() => self.label_names = body(first),
      "DeclareSortingNamekeyTemplate" | "DeclareSortingNamekeyScheme"
        if types.trim().is_empty() =>
      {
        let (visibility, parts): (Vec<Call>, Vec<Call>) = body(first)
          .into_iter()
          .partition(|part| part.name == "visibility");
        self.as_cited = visibility
          .last()
          .is_some_and(|names| names.group(0).trim() == "cite");
        self.name_key = parts.iter().map(|part| body(part.group(0))).collect();
      },
      "DeclareSortingTemplate" | "DeclareSortingScheme" => {
        self
          .sorting
          .insert(first.trim().to_string(), call.group(1).to_string());
      },
      "DeclarePresort" => by_type(&mut self.presort, types, &first.trim().to_string()),
      "DeclareSortExclusion" => by_type(&mut self.excluded, first, &call.group(1).to_string()),
      "DeclareSortInclusion" => by_type(&mut self.included, first, &call.group(1).to_string()),
      "DeclareNosort" => {
        let rules = body(first).into_iter();
        let rules = rules
          .filter_map(|rule| Some((rule.group(0).trim().to_lowercase(), regexp(rule.group(1))?)));
        self.nosort = Some(rules.collect());
      },
      "DeclareNolabel" => {
        self.nolabel = body(first)
          .iter()
          .filter_map(|rule| regexp(rule.group(0)))
          .collect();
      },
      _ => {},
    }
  }

  /// The option `name` as it stands for `entry`: its own, its type's, the document's.
  pub(super) fn option<'a>(&'a self, entry: &'a Entry, name: &str) -> Option<&'a str> {
    let of_type = || self.type_options.get(&entry.kind)?.get(name);
    entry
      .options
      .get(name)
      .or_else(of_type)
      .or_else(|| self.options.get(name))
  }

  pub(super) fn on(&self, entry: &Entry, name: &str) -> bool {
    self.option(entry, name) == Some("true")
  }

  /// Does a label or a sort key take names from `field` (`useeditor`, `usetranslator`, …; true where nothing is said)?
  pub(super) fn uses_names(&self, entry: &Entry, field: &str) -> bool {
    let field = field.strip_prefix("short").unwrap_or(field);
    self.option(entry, &format!("use{field}")) != Some("false")
  }

  /// `max<kind>names` and `min<kind>names`, the first no less than the second (biblatex.sty:15328-15341).
  pub(super) fn name_limits(&self, entry: &Entry, kind: &str) -> (usize, usize) {
    let limit = |side: &str| {
      let value = self.option(entry, &format!("{side}{kind}names"));
      value
        .and_then(|value| value.parse().ok())
        .unwrap_or(1)
        .max(1)
    };
    let least = limit("min");
    (limit("max").max(least), least)
  }

  /// Is the field a number for biber, as every part of a date is?
  pub(super) fn integer(&self, name: &str) -> bool {
    const PARTS: [&str; 9] = [
      "endyear", "endmonth", "endday", "year", "month", "day", "hour", "minute", "second",
    ];
    let is = |name: &str, kind: Kind| self.fields.get(name) == Some(&kind);
    let date = PARTS.iter().find_map(|part| name.strip_suffix(part));
    is(name, Kind::Integer) || date.is_some_and(|date| is(&format!("{date}date"), Kind::Date))
  }

  /// The sorting template the option `sorting` names, else biblatex's own `nty` (biblatex.sty:15222-15226).
  pub(super) fn sorting(&self) -> Vec<Call> {
    let named = self
      .options
      .get("sorting")
      .and_then(|name| self.sorting.get(name));
    named
      .or_else(|| self.sorting.get("nty"))
      .map_or_else(Vec::new, |template| body(template))
  }

  /// What does not count in the sort key of `field`.
  pub(super) fn nosort<'a>(&'a self, field: &'a str) -> Box<dyn Iterator<Item = &'a Regex> + 'a> {
    match &self.nosort {
      Some(rules) => Box::new(rules.iter().filter_map(move |(name, rule)| {
        (name == field || self.set_holds(name, field)).then_some(rule)
      })),
      None => {
        let names = self.set_holds("setnames", field);
        Box::new(PATTERNS.nosort.iter().filter(move |_| names))
      },
    }
  }

  /// Is `field` of the set `\DeclareDatafieldSet` made?
  fn set_holds(&self, set: &str, field: &str) -> bool {
    self
      .field_sets
      .get(set)
      .into_iter()
      .flatten()
      .any(|member| {
        member.setting("field") == Some(field)
          || member.setting("datatype") == Some("name")
            && self.fields.get(field) == Some(&Kind::Names)
      })
  }
}

/// Declares `value` for the entry types `types` lists, for all when it lists none.
fn by_type<T: Clone>(declared: &mut ByType<T>, types: &str, value: &T) {
  if types.trim().is_empty() {
    declared.insert(ALL.to_string(), value.clone());
  }
  for kind in items(types) {
    declared.insert(kind.to_string(), value.clone());
  }
}

/// The calls in each call's group.
fn nested(code: &str) -> Vec<Vec<Call>> {
  body(code)
    .iter()
    .map(|element| body(element.group(0)))
    .collect()
}

/// `\regexp{…}`, whose spaces do not count (biblatex.sty:7084); a pattern of Perl's the crate does not know is left out.
fn regexp(code: &str) -> Option<Regex> {
  let calls = body(code);
  let pattern = calls
    .iter()
    .find(|call| call.name == "regexp")
    .map_or(code, |call| call.group(0));
  Regex::new(&pattern.split_whitespace().collect::<String>()).ok()
}
