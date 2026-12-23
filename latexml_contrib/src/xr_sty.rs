//! xr.sty and xr-hyper.sty — references into another document. Perl ships no binding.
use latexml_core::{
  binding::content::{FindFileOptions, find_file},
  common::error::emit_warn,
};
use latexml_engine::latex_constructs::{brace_groups, record_newlabel};
use latexml_package::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // xr.sty:44-114, xr-hyper.sty:38-41, v5's `[prefix]{file}`: `file.aux`'s labels, under the prefix, with their cleveref
  // types and anchors (1307.3388, 1608.05314, 2412.14256, 2508.18808, 2402.05535; 2402.12241's name has a `_`); in a site
  // (`--dbfile`, issue 1025) post's database answers for the document (OXIDIZED_DESIGN_DIVERGENCES #891).
  DefPrimitive!("\\externaldocument[][] Semiverbatim OptionalSemiverbatim", sub[(prefix, nocite, file, url)] {
    // (all three expanded, the prefix as it stands: `\set@curr@file` and `\XR@test`'s `\csname` and `\protected@xdef`,
    // xr.sty:58-107; 2204.06320's `[\wRef]`, 1912.00312's class with `\csname the@file\endcsname` in both)
    let expanded = |tokens: Tokens| do_expand(tokens).map(|t| t.to_string());
    let prefix = prefix.map(expanded).transpose()?.unwrap_or_default();
    let file = expanded(file)?;
    let url = url.map(expanded).transpose()?;
    // `\set@curr@file` unquotes the name (latex.ltx:9654-9666)
    let file = file.trim().replace('"', "");
    let url = url.as_deref().map_or("", str::trim);
    let missing = import_external_document(&prefix, &file, Some(url).filter(|url| !url.is_empty()));
    // (in a site, post says which documents neither an `.aux` nor the database answers for)
    if !lookup_bool("SITE_DOCUMENT") {
      for aux in &missing {
        emit_warn("missing_file", aux, &s!("No file {aux}; labels not imported (xr)"));
      }
    }
    // (`\ifx\XR@nocite\XR@@nocite`)
    let nocite = nocite.map(|word| word.to_string()).filter(|word| word == "nocite").unwrap_or_default();
    let mut declaration = vec![T_CS!("\\lx@externaldocument")];
    for value in [file.as_str(), &missing.join(", "), &nocite, &prefix] {
      declaration.push(T_BEGIN!());
      declaration.extend(Explode!(value));
      declaration.push(T_END!());
    }
    unread(Tokens::new(declaration));
  });
  // A processing instruction, as `\graphicspath`'s (graphics_sty.rs).
  DefConstructor!("\\lx@externaldocument Undigested Undigested Undigested Undigested",
    sub[document, args, _props] {
      let mut attributes = HashMap::default();
      for (name, value) in ["externaldocument", "missing", "nocite", "prefix"].iter().zip(args) {
        let value = value.as_ref().map(|value| value.to_string()).unwrap_or_default();
        if !value.is_empty() {
          let value = value.replace('&', "&amp;").replace('"', "&quot;").replace('>', "&gt;");
          attributes.insert((*name).to_string(), value);
        }
      }
      document.insert_pi("latexml", Some(attributes))?;
    },
    properties => { Ok(stored_map!("alignmentSkippable" => true)) },
    reversion => "", sizer => 0);
  Let!("\\externalcitedocument", "\\externaldocument");
});

/// `\XR@@`/`\XR@loop` (xr.sty:57-80): the labels of `file.aux` and of the `.aux` files it `\@input`s (each named from
/// the directory of the file that inputs it, `\filename@area`), recorded under `prefix`. Returns those that are not
/// there, for xr's "No file …  LABELS NOT IMPORTED".
fn import_external_document(prefix: &str, file: &str, url: Option<&str>) -> Vec<String> {
  // `\XR@next\@curr@file.aux` appends `.aux` to all of the name
  let mut queue = vec![s!("{file}.aux")];
  let mut missing = Vec::new();
  let mut seen = Vec::new();
  while let Some(aux) = queue.pop() {
    if seen.contains(&aux) {
      continue;
    }
    seen.push(aux.clone());
    let found = find_file(
      &aux,
      Some(FindFileOptions {
        ext_type: Some("aux".into()),
        ..FindFileOptions::default()
      }),
    );
    let read = |path: String| vfs_read(&path).or_else(|| std::fs::read_to_string(path).ok());
    let Some(text) = found.and_then(read) else {
      missing.push(aux);
      continue;
    };
    let area = aux.rfind('/').map_or("", |slash| &aux[..=slash]);
    for line in text.lines() {
      if let Some(rest) = line.trim_start().strip_prefix("\\newlabel") {
        let mut groups = brace_groups(rest);
        if let (Some(key), Some(value)) = (groups.next(), groups.next()) {
          record_newlabel(&s!("{prefix}{key}"), value, url);
        }
      } else if let Some(rest) = line.trim_start().strip_prefix("\\@input")
        && let Some(name) = brace_groups(rest).next()
      {
        queue.push(s!("{area}{name}"));
      }
    }
  }
  missing
}
