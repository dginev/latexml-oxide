//! The names each binding of a crate defines, read from its source at build time (`binding_definitions!`): the loader
//! asks how much of a binding a shipped file of a similar name defines before it loads either
//! (`latexml_core::binding::own_file`).
use std::{
  collections::{BTreeMap, BTreeSet},
  path::Path,
  sync::LazyLock,
};

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use regex::Regex;

fn regex(pattern: &str) -> Regex { Regex::new(pattern).expect("a valid pattern") }

/// A `BINDINGS` row: `("aa", "cls", package::aa_cls::load_definitions)`.
static ROW: LazyLock<Regex> = LazyLock::new(|| {
  regex(r#"\(\s*"([^"]+)",\s*"([^"]+)",\s*(?:\w+::)*(\w+)::load_definitions,?\s*\)"#)
});
/// A definer's first argument, a control sequence or an environment: `DefMacro!("\\foo…"`, `DefEnvironment!("{foo}`.
static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r##"\b(?:Def|New|Let|Alias|Renew|Provide|Raw)\w*!\s*\(\s*r?#*"(?:\\\\?([A-Za-z]+)|\{([A-Za-z]+)\*?\})"##,
  )
});
/// The same names given to the functions behind the definers.
static FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r#"\b(?:def_macro|let_i|def_primitive|def_constructor|assign_meaning)\(\s*&?T_CS!\("\\\\([A-Za-z]+)""#,
  )
});
/// A definition in TeX code inside a string, plain or raw.
static TEX: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r"\\\\?(?:[egx]?def|let|(?:re|provide)?newcommand\*?|providecommand\*?|DeclareRobustCommand\*?|newif|chardef|newlength|newcount|newdimen|newskip|newtoks|newbox)\s*\{?\s*\\\\?([A-Za-z]+)(?:[^A-Za-z@]|$)",
  )
});
static TEX_ENVIRONMENT: LazyLock<Regex> =
  LazyLock::new(|| regex(r"\\\\?(?:(?:re)?newenvironment\*?|newtheorem\*?)\s*\{([A-Za-z]+)\}"));
/// The bindings it is built on: `LoadClass!("x")`, `RequirePackage!("x")`, `InputDefinitions!("x", … "tex")`.
static LOADS: LazyLock<Regex> =
  LazyLock::new(|| regex(r#"\b(LoadClass|RequirePackage)!\s*\(\s*"([^"]+)""#));
static INPUTS: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r#"\bInputDefinitions!\s*\(\s*"([^"]+)"[^;]*?extension\s*=>\s*Some\(Cow::Borrowed\("(\w+)"\)\)"#,
  )
});
/// It reads the paper's file under the name asked for (`shipped_class::{requested_shipped_class, RawRead}`).
static READS_REQUEST: LazyLock<Regex> =
  LazyLock::new(|| regex(r"\brequested_shipped_class\(|\bshipped:\s*true"));
/// A call into another module.
static CALLS: LazyLock<Regex> = LazyLock::new(|| regex(r"\b(\w+)::[a-z_]"));
/// The names of the modules of another binding crate.
static BINDING_MODULE: LazyLock<Regex> =
  LazyLock::new(|| regex(r"_(?:cls|sty|tex|core|copy|support)$"));

/// The Rust sources under `path` (a module's file or directory), as paths relative to `root`.
fn sources(root: &Path, path: &Path, found: &mut Vec<String>) {
  if path.is_dir() {
    let mut entries: Vec<_> = std::fs::read_dir(path)
      .into_iter()
      .flatten()
      .flatten()
      .map(|entry| entry.path())
      .collect();
    entries.sort();
    for entry in entries {
      sources(root, &entry, found);
    }
  } else if path.extension().is_some_and(|ext| ext == "rs")
    && let Ok(relative) = path.strip_prefix(root)
  {
    found.push(relative.to_string_lossy().replace('\\', "/"));
  }
}

/// One `BindingDefinitions` per module of the crate's directory `directory` that defines a name or is built on another.
pub fn table(directory: &str) -> TokenStream {
  let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
  let root = Path::new(&root);
  let registry = std::fs::read_to_string(root.join("src/lib.rs")).expect("the crate's lib.rs");
  let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
  for row in ROW.captures_iter(&registry) {
    files
      .entry(row[3].to_string())
      .or_default()
      .push(format!("{}.{}", &row[1], &row[2]));
  }
  let base = root.join(directory);
  let mut modules: BTreeMap<String, Vec<String>> = BTreeMap::new();
  let mut found = Vec::new();
  sources(&base, &base, &mut found);
  for file in found {
    let module = file.split('/').next().unwrap_or(&file);
    let module = module.strip_suffix(".rs").unwrap_or(module).to_string();
    if !matches!(module.as_str(), "lib" | "prelude" | "package") {
      modules.entry(module).or_default().push(file);
    }
  }
  let mut rows: Vec<TokenStream2> = Vec::new();
  let mut tracked: Vec<TokenStream2> = Vec::new();
  for (module, sources) in &modules {
    let (mut names, mut built_on) = (BTreeSet::new(), BTreeSet::new());
    let mut reads_request = false;
    for file in sources {
      let Ok(text) = std::fs::read_to_string(base.join(file)) else {
        continue;
      };
      let code: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| [line, "\n"])
        .collect();
      reads_request |= READS_REQUEST.is_match(&code);
      for found in DEFINER.captures_iter(&code) {
        if let Some(name) = found.get(1) {
          names.insert(name.as_str().to_string());
        } else {
          names.insert(found[2].to_string());
          names.insert(format!("end{}", &found[2]));
        }
      }
      for pattern in [&*FUNCTION, &*TEX] {
        names.extend(
          pattern
            .captures_iter(&code)
            .map(|found| found[1].to_string()),
        );
      }
      for found in TEX_ENVIRONMENT.captures_iter(&code) {
        names.insert(found[1].to_string());
        names.insert(format!("end{}", &found[1]));
      }
      for found in LOADS.captures_iter(&code) {
        let ext = if &found[1] == "LoadClass" {
          "cls"
        } else {
          "sty"
        };
        built_on.insert(format!("{}.{ext}", &found[2]));
      }
      built_on.extend(
        INPUTS
          .captures_iter(&code)
          .map(|found| format!("{}.{}", &found[1], &found[2])),
      );
      built_on.extend(
        CALLS
          .captures_iter(&code)
          .map(|found| found[1].to_string())
          .filter(|called| modules.contains_key(called) || BINDING_MODULE.is_match(called)),
      );
      // (a change of the source rebuilds the table)
      let tracked_file = format!("/{directory}/{file}");
      tracked.push(quote!(
        const _: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), #tracked_file));
      ));
    }
    built_on.remove(module);
    let files = files.get(module).cloned().unwrap_or_default();
    if names.is_empty() && built_on.is_empty() && files.is_empty() {
      continue;
    }
    let names = names.into_iter().collect::<Vec<_>>().join(" ");
    let built_on = built_on.into_iter().collect::<Vec<_>>().join(" ");
    rows.push(
      quote!(::latexml_core::binding::own_file::BindingDefinitions {
        module: #module, files: &[#(#files),*], names: #names, built_on: #built_on,
        reads_request: #reads_request
      }),
    );
  }
  quote!({ #(#tracked)* &[#(#rows),*] }).into()
}
