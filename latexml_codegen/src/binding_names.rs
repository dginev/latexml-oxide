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

/// A `BINDINGS` row: `("aa", "cls", package::aa_cls::load_definitions)`, its file, type and module path
/// (`ws_procl_sty::sprocl_sty::load_definitions`, `package::icml_support_sty::load_icml_style`).
static ROW: LazyLock<Regex> =
  LazyLock::new(|| regex(r#"\(\s*"([^"]+)",\s*"([^"]+)",\s*((?:\w+::)+)\w+,?\s*\)"#));
/// A definer's first argument, a control sequence or an environment: `DefMacro!("\\foo…"`, `DefEnvironment!("{foo}`.
static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r##"\b(?:Def|New|Let|Alias|Renew|Provide|Raw)\w*!\s*\(\s*r?#*"(?:\\\\?([A-Za-z]+)|\{([A-Za-z]+)\*?\})"##,
  )
});
/// The same names given to the functions behind the definers, and to a binding's own (`def_macro_noop("\\foo")`,
/// amssymb_sty.rs `def_math_sym("\\Vdash", …)`).
static FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
  regex(r#"\b(?:def_\w+|let_i|assign_meaning)\(\s*(?:&?T_CS!\(\s*)?"\\\\([A-Za-z]+)"#)
});
/// A definition in TeX code inside a string, plain or raw.
static TEX: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r"\\\\?(?:[egx]?def|let|(?:re|provide)?newcommand\*?|providecommand\*?|DeclareRobustCommand\*?|newif|chardef|newlength|newcount|newdimen|newskip|newtoks|newbox)\s*\{?\s*\\\\?([A-Za-z]+)(?:[^A-Za-z@]|$)",
  )
});
static TEX_ENVIRONMENT: LazyLock<Regex> =
  LazyLock::new(|| regex(r"\\\\?(?:(?:re)?newenvironment\*?|newtheorem\*?)\s*\{([A-Za-z]+)\}"));
/// The bindings it is built on: `LoadClass!("x")`, `RequirePackage!("x")`, `require_package_with_options("x")`,
/// `InputDefinitions!("x", … "tex")`, and a class whose definitions it makes as code: `note_stand_in_file("x")`.
static LOADS: LazyLock<Regex> = LazyLock::new(|| {
  regex(r#"\b(LoadClass!|RequirePackage!|require_package\w*|note_stand_in_file)\s*\(\s*"([^"]+)""#)
});
static INPUTS: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r#"\bInputDefinitions!\s*\(\s*"([^"]+)"[^;]*?extension\s*=>\s*Some\(Cow::Borrowed\("(\w+)"\)\)"#,
  )
});
/// It reads the paper's file under the name asked for (`shipped_class::{requested_shipped_class, RawRead}`).
static READS_REQUEST: LazyLock<Regex> =
  LazyLock::new(|| regex(r"\brequested_shipped_class\(|\bshipped:\s*true"));
/// It answers for the paper's file of its name (`shipped_class::{input_shipped_package, read_raw, stand_in_request, leave_copy_unread}`, a raw
/// read of the `request` it was asked for, aistats_sty.rs, or [`READS_RAW`] of its own name, which finds the paper's file first).
static ANSWERS_COPY: LazyLock<Regex> = LazyLock::new(|| {
  regex(
    r"\b(?:(?:input_shipped_package\w*|read_raw|stand_in_request|leave_copy_unread)\(|InputDefinitions!\s*\(\s*&request\b[^;]*?\bnoltxml\s*=>\s*true)",
  )
});
/// A raw read: `InputDefinitions!("babel", noltxml => true, …)`.
static READS_RAW: LazyLock<Regex> =
  LazyLock::new(|| regex(r#"\bInputDefinitions!\s*\(\s*"([^"]+)"[^;]*?\bnoltxml\s*=>\s*true"#));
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
  let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
  for row in ROW.captures_iter(&registry) {
    // (a file's inner module is the file's)
    if let Some(module) = row[3]
      .split("::")
      .filter(|segment| modules.contains_key(*segment))
      .last()
    {
      files
        .entry(module.to_string())
        .or_default()
        .push(format!("{}.{}", &row[1], &row[2]));
    }
  }
  let mut rows: Vec<TokenStream2> = Vec::new();
  let mut tracked: Vec<TokenStream2> = Vec::new();
  for (module, sources) in &modules {
    let (mut names, mut built_on) = (BTreeSet::new(), BTreeSet::new());
    let files = files.get(module).cloned().unwrap_or_default();
    let (mut reads_request, mut answers_copy) = (false, false);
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
      answers_copy |= ANSWERS_COPY.is_match(&code)
        || READS_RAW.captures_iter(&code).any(|read| {
          files.iter().any(|file| {
            file
              .rsplit_once('.')
              .is_some_and(|(stem, _)| stem == &read[1])
          })
        });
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
        let ext = if matches!(&found[1], "LoadClass!" | "note_stand_in_file") {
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
    if names.is_empty() && built_on.is_empty() && files.is_empty() {
      continue;
    }
    let names = names.into_iter().collect::<Vec<_>>().join(" ");
    let built_on = built_on.into_iter().collect::<Vec<_>>().join(" ");
    rows.push(
      quote!(::latexml_core::binding::own_file::BindingDefinitions {
        module: #module, files: &[#(#files),*], names: #names, built_on: #built_on,
        reads_request: #reads_request, answers_copy: #answers_copy
      }),
    );
  }
  quote!({ #(#tracked)* &[#(#rows),*] }).into()
}
