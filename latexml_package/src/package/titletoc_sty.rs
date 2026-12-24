use latexml_engine::latex_constructs::{insert_toc, toc_select_levels, toc_select_with_units};

use crate::prelude::*;

/// The partial lists open where the document now is, `<ext>@<name>@<n>` each (`\lx@ttl@resume`).
const ACTIVE: &str = "lx@ttl@active";

/// The list name of the partial list `\lx@ttl@id` names (`<ext>@<name>@<n>`, a name's spaces as `_`).
fn partial_list() -> Result<String> {
  let id = do_expand(T_CS!("\\lx@ttl@id"))?.to_string();
  Ok(id.split_whitespace().collect::<Vec<_>>().join("_"))
}

/// The partial lists open when an element that can be listed opened (`_`-attributes are dropped at the output).
const OPEN_AT: &str = "_ttl_open";
/// Marks an element with a child that closed before a list held it, to join at this element's close.
const PENDING: &str = "_ttl_pending";

/// Adds to `node`'s `inlist` each list of `open` whose `<ext>` it is listed in.
fn join_lists(document: &mut Document, node: &mut Node, open: &str) -> Result<()> {
  if let Some(inlist) = node.get_attribute("inlist").filter(|_| !open.is_empty()) {
    let mut lists: Vec<&str> = inlist.split_whitespace().collect();
    let before = lists.len();
    for list in open.split_whitespace() {
      let ext = list.split('@').next().unwrap_or_default();
      if lists.contains(&ext) && !lists.contains(&list) {
        lists.push(list);
      }
    }
    if lists.len() > before {
      document.set_attribute(node, "inlist", &lists.join(" "))?;
    }
  }
  Ok(())
}

/// Joins `node` to the lists open when it opened, once its `inlist` is final: at its close, or at its parent's for a
/// box whose caption lists it after it closed (`adopt_box_caption`, a captioned minipage in a figure).
fn join_lists_opened_at(document: &mut Document, node: &mut Node) -> Result<()> {
  if let Some(open) = node.get_attribute(OPEN_AT) {
    join_lists(document, node, &open)?;
    node.remove_attribute(OPEN_AT)?;
  }
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  // No Perl binding. titletoc prints a partial list by reading back `\jobname.ptc` (titletoc.sty:490-520), which
  // LaTeXML never writes: its `\stoplist`/`\resumelist` marks (:458-466) instead bound which entries join the list
  // `<ext>@<name>@<n>`, and `\printcontents`/`\printlist` (:486-520) emit its TOC. ar5iv #429, 2310.11511.
  InputDefinitions!("titletoc", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  RawTeX!(r"\renewcommand\stoplist[2][default]{\edef\lx@ttl@id{#2@#1@\arabic{ttl@#2@#1}}\lx@ttl@stop}
\renewcommand\resumelist[2][default]{\edef\lx@ttl@id{#2@#1@\arabic{ttl@#2@#1}}\lx@ttl@resume}
\renewcommand\ttl@printlist[6][default]{\begingroup
  \@ifundefined{c@ttl@#2@#1}{\PackageError{titletoc}{No partial #2 named #1}{You must start before a partial
    toc/list\MessageBreak with \string/startcontents/\string\startlist.}}{}%
  \edef\ttl@ptoc{#1@\arabic{ttl@#2@#1}}\def\ttl@toctop{#4}\c@tocdepth=#5\relax #6%
  \@ifundefined{c@ttl@#2@#1}{}{\edef\lx@ttl@id{#2@\ttl@ptoc}\par\lx@ttl@printlist\ttl@toctop\relax}%
  \@nobreakfalse\endgroup}");
  // Absorbed in document order, so the entries in a list are those whose element opens while it is resumed.
  DefConstructor!("\\lx@ttl@resume", sub[_document, _args, props] {
      let list = prop_string!(props, "list");
      let mut active = lookup_string(ACTIVE);
      if !active.split_whitespace().any(|open| open == list) {
        active = if active.is_empty() { list } else { s!("{active} {list}") };
        assign_value(ACTIVE, active, Some(Scope::Global));
      }
    },
    properties => sub[_args] { Ok(stored_map!("list" => partial_list()?)) }
  );
  DefConstructor!("\\lx@ttl@stop", sub[_document, _args, props] {
      let list = prop_string!(props, "list");
      let active = lookup_string(ACTIVE);
      let kept: Vec<&str> = active.split_whitespace().filter(|open| *open != list).collect();
      assign_value(ACTIVE, kept.join(" "), Some(Scope::Global));
    },
    properties => sub[_args] { Ok(stored_map!("list" => partial_list()?)) }
  );
  // An element listed in `<ext>` (a section in `toc`, a captioned figure in `lof`) joins each partial `<ext>` list
  // open when it opened, in document order (TeX lists a float at its shipout, in page order); an `\addcontentsline`
  // lists its unit where it is written (`\section*` then the line).
  Tag!("ltx:*",
    after_open => sub[document, node] {
      if document::sym_can_have_attribute(document::get_node_qname(node), pin!("inlist"))
        && !node.has_attribute(OPEN_AT)
      {
        let active = lookup_string(ACTIVE);
        if !active.is_empty() {
          document.set_attribute(node, OPEN_AT, &active)?;
        }
      }
    },
    after_close_late => sub[document, node] {
      if node.has_attribute(OPEN_AT) {
        if node.has_attribute("inlist") {
          join_lists_opened_at(document, node)?;
        } else if let Some(mut parent) = node.get_parent()
          && parent.get_type() == Some(NodeType::ElementNode)
        {
          document.set_attribute(&mut parent, PENDING, "1")?;
        }
      }
      if node.has_attribute(PENDING) {
        node.remove_attribute(PENDING)?;
        for mut child in node.get_child_elements() {
          join_lists_opened_at(document, &mut child)?;
        }
      }
    });
  // (both names: a hyperref loaded later puts the kernel's back)
  RawTeX!(r"\def\lx@ttl@wrap#1#2{\let#2#1\def#1##1##2##3{#2{##1}{##2}{##3}\lx@ttl@listed}}
\lx@ttl@wrap\addcontentsline\lx@ttl@addcontentsline
\lx@ttl@wrap\lx@addcontentsline\lx@ttl@kernel@addcontentsline");
  DefConstructor!("\\lx@ttl@listed", sub[document] {
    if let Some(save) = document.float_to_label() {
      let mut node = document.get_node().clone();
      join_lists(document, &mut node, &lookup_string(ACTIVE))?;
      document.set_node(&save);
    }
  });
  // The TOC of levels `\ttl@toctop` to `tocdepth` (`\ttl@lselect`, :530-539): the appendix, index and bibliography at
  // the class's top unit, a chapter or a section. A figure or table list has no levels, as the kernel's.
  DefConstructor!("\\lx@ttl@printlist Number", sub[document, _args, props] {
      let lists = prop_string!(props, "lists");
      let select = prop_string!(props, "select");
      // A start level past `tocdepth` selects no level: TeX prints an empty table, and a TOC with no select lists all.
      if !(select.is_empty() && lists.starts_with("toc@")) {
        insert_toc(document, &lists, Some(select), None)?;
      }
    },
    properties => sub[args] {
      let lists = partial_list()?;
      let select = if lists.starts_with("toc@") {
        let start = args.first().and_then(|a| a.as_ref()).map_or(0, |a| a.value_of());
        let depth = CounterValue!("tocdepth").value_of();
        let top = if has_chapter_counter() && class_defines_chapter() { 0 } else { 1 };
        toc_select_with_units(toc_select_levels(start, depth), (start..=depth).contains(&top))
      } else {
        String::new()
      };
      Ok(stored_map!("lists" => lists, "select" => select))
    }
  );
});
