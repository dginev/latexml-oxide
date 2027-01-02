//! An abstract placed after the title-page text printed before it: the cover between the placed frontmatter and the
//! abstract's source position is wrapped as `<ltx:titlepage>`, and the abstract follows it (OXIDIZED_DESIGN_DIVERGENCES
//! #903, extending #246).

use super::*;

/// A root child the class's own title page printed (the `\@maketitle` deposit, the class `\maketitle` replay:
/// `\lx@deposit@maketitle`, sect05.rs): cover by provenance, whatever its typography. Internal, stripped from the
/// output.
const DEPOSIT_PROVENANCE: &str = "_deposit";

/// Where the class's title page began to be built (`\lx@deposit@begin`), until its end (`\lx@deposit@end`).
const DEPOSIT_BEGIN: &str = "ltx:_TitlePageDeposit_Capture_";

/// The class of a `<titlepage>` that continues the title block rather than standing for it: the cover lines printed
/// after the title, before the abstract. The HTML displays the structured title beside it
/// (LaTeXML-structure-xhtml.xsl, the `ltx:title` template), and a class's title print on a cover is no cover title
/// beside it (`settle_cover_title_ink`).
pub const CONTINUED_TITLEPAGE: &str = "ltx_titlepage_continued";

/// A float LaTeX prints where it stands (the kernel's
/// [`IN_PLACE_FLOAT`](crate::latex_constructs::IN_PLACE_FLOAT), or float.sty's `[H]`, which does not float): in the title
/// block, the cover (OXIDIZED_DESIGN_DIVERGENCES #1149: the CVPR `\twocolumn[{\maketitle … \captionof{figure}…}]`
/// teaser, 2303.05007; egpubl's `\teaser`, 2510.22712). A float that floats stays in the body.
pub fn is_in_place_float(node: &Node) -> bool {
  use crate::latex_constructs::IN_PLACE_FLOAT;
  let q = document::get_node_qname(node);
  PANEL_FLOATS.iter().any(|float| q == pin_static(float))
    && (node.has_attribute(IN_PLACE_FLOAT)
      || node
        .get_attribute("placement")
        .is_some_and(|p| p.contains('H')))
}

/// The class of a `<titlepage>` holding the body text a document set before `\maketitle`, kept ahead of the title block
/// as the PDF prints it (QA91, [`wrap_text_before_title`]): like [`CONTINUED_TITLEPAGE`], it stands for no title.
pub const BEFORE_TITLEPAGE: &str = "ltx_titlepage_before";

/// Move `run` (consecutive root children) into a new [`CONTINUED_TITLEPAGE`] `<titlepage>` in place: what the title
/// block printed after the title, before the abstract (a late abstract's cover lines; acmart's teasers, acmart_cls.rs).
pub fn wrap_as_continued_titlepage(
  document: &mut Document,
  root: &Node,
  run: &[Node],
) -> Result<Node> {
  let mut titlepage = wrap_as_titlepage(document, root, run)?;
  document.add_class(&mut titlepage, CONTINUED_TITLEPAGE)?;
  Ok(titlepage)
}

/// A class's teasers, the figures its title page prints under the head and above the abstract, moved in source order
/// after the last node `head` selects from the root (the title, subtitle, creators) into one [`CONTINUED_TITLEPAGE`],
/// which frontmatter may follow, unlike a body figure (OXIDIZED_DESIGN_DIVERGENCES #1146, #1149: acmart's
/// `{teaserfigure}`, vgtc's `\teaser`). Without a head nothing moves.
pub fn place_teasers_after_head(
  document: &mut Document,
  root: &Node,
  head: &str,
  teasers: &[Node],
) -> Result<()> {
  if let (Some(mut tail), false) = (
    document.findnodes(head, Some(root)).pop(),
    teasers.is_empty(),
  ) {
    for mut teaser in teasers.iter().cloned() {
      teaser.unlink();
      tail.add_next_sibling(&mut teaser)?;
      tail = teaser;
    }
    wrap_as_continued_titlepage(document, root, teasers)?;
  }
  Ok(())
}

/// The root children a class's own title page printed (`DEPOSIT_PROVENANCE`) that are, or hold, a float it set in
/// place ([`IN_PLACE_FLOAT`](crate::latex_constructs::IN_PLACE_FLOAT)): the teaser a class's `\@maketitle` prints
/// under its head (vgtc.cls:801-850, vgtc_cls.rs; 2609.25700).
pub fn deposit_in_place_floats(root: &Node) -> Vec<Node> {
  fn holds(node: &Node) -> bool {
    is_in_place_float(node) || node.get_child_elements().iter().any(holds)
  }
  root
    .get_child_elements()
    .into_iter()
    .filter(|kid| kid.has_attribute(DEPOSIT_PROVENANCE) && holds(kid))
    .collect()
}

/// A top-level `<titlepage>` standing for the document's title, which the HTML shows in place of `<ltx:title>` and its
/// creators (LaTeXML-structure-xhtml.xsl, the `ltx:title` template): neither [`CONTINUED_TITLEPAGE`] nor
/// [`BEFORE_TITLEPAGE`].
pub(in crate::base_utilities) fn title_standing_titlepage(document: &mut Document) -> Option<Node> {
  document.findnode(
    &s!(
      "/ltx:document/ltx:titlepage[not(contains(concat(' ', @class, ' '), ' {CONTINUED_TITLEPAGE} ')) and \
       not(contains(concat(' ', @class, ' '), ' {BEFORE_TITLEPAGE} '))]"
    ),
    None,
  )
}

/// Where a `\maketitle` printed the title block too, a cover lacking the title's or an author's name's words stands
/// for no title, so the HTML shows both as pdflatex does (OD #1225; 2306.06021, 2010.09227). A cover printing them all
/// still stands (1202.4064), a class's `\author` print among them (OD #629, 1006.5322). One that lacks an author's
/// contact or note (`lacks_annotation`) does not: nothing else shows it (2506.09270, 2605.26012, the e-mail of
/// hep-ph9410254, the funding note of hep-th9608143, whose names and addresses the page then has twice, as its PDF).
pub fn settle_covers_beside_the_title(document: &mut Document) -> Result<()> {
  if !lookup_bool("lx_frontmatter_here_digested") {
    return Ok(());
  }
  let Some(title) = document.findnode("/ltx:document/ltx:title", None) else {
    return Ok(());
  };
  // (a field's words, its notes left out: they print as marks)
  let words_of = |document: &mut Document, node: &Node| {
    let mut text = String::new();
    text_outside(
      node,
      &document.findnodes(".//ltx:note", Some(node)),
      &mut text,
    );
    net_content_words(&text)
  };
  let mut fields = vec![words_of(document, &title)];
  for name in document.findnodes(
    "/ltx:document/ltx:creator[@role='author']/ltx:personname",
    None,
  ) {
    fields.push(words_of(document, &name));
  }
  let mut annotations = Vec::new();
  for node in document.findnodes(
    "/ltx:document/ltx:creator[@role='author']//*[self::ltx:contact or self::ltx:note]",
    None,
  ) {
    let mut text = String::new();
    let inner = document.findnodes(".//ltx:note | .//ltx:contact", Some(&node));
    text_outside(&node, &inner, &mut text);
    annotations.push(text);
  }
  // (a cover with ink, as the stylesheet's `f:titlepage-stands` reads it)
  let covers = document.findnodes(
    &s!(
      "/ltx:document/ltx:titlepage[not(contains(concat(' ', @class, ' '), ' {CONTINUED_TITLEPAGE} ')) and \
       not(contains(concat(' ', @class, ' '), ' {BEFORE_TITLEPAGE} ')) and (normalize-space(.) or \
       .//ltx:graphics or .//ltx:picture or .//ltx:Math or .//*[local-name()='svg'])]"
    ),
    None,
  );
  for mut cover in covers {
    // (each element apart: a `<break/>` separates the words around it)
    let mut text = String::new();
    text_outside(&cover, &[], &mut text);
    let printed: HashSet<String> = net_content_words(&text).into_iter().collect();
    // (the addresses read twice: two in neighbouring elements stand apart, one set in pieces is whole)
    let mut addresses = addresses_of(&text_as_set(&cover, false));
    addresses.extend(addresses_of(&text_as_set(&cover, true)));
    if fields
      .iter()
      .all(|words| words.iter().all(|w| printed.contains(w)))
      && !annotations
        .iter()
        .any(|annotation| lacks_annotation(&printed, &addresses, annotation))
    {
      continue;
    }
    let class = if node_precedes(&cover, &title) {
      BEFORE_TITLEPAGE
    } else {
      CONTINUED_TITLEPAGE
    };
    document.add_class(&mut cover, class)?;
  }
  Ok(())
}

/// Whether a cover with the words `printed` and the e-mail `addresses` does not print `annotation`, an author's contact
/// or note: more than half of its words are not there (a cover may spell "Univ." out), or an address in it is not.
fn lacks_annotation(printed: &HashSet<String>, addresses: &[String], annotation: &str) -> bool {
  let words = net_content_words(annotation);
  let absent = words.iter().filter(|word| !printed.contains(*word)).count();
  2 * absent > words.len()
    || addresses_of(annotation)
      .iter()
      .any(|address| !addresses.contains(address))
}

/// The e-mail addresses `text` prints, `{ann,bob}@x.org` one each, in lower case.
fn addresses_of(text: &str) -> Vec<String> {
  let addresses = resolver::addresses_in(text);
  addresses.iter().map(|a| a.to_lowercase()).collect()
}

/// The text of `node` with a space on either side of each element in it; where `joined`, none at an inline one, so that an
/// address set in pieces is read whole (`{\tt ann}@uio.no`, `ann$@$uio.no`), but at a raised mark before it.
fn text_as_set(node: &Node, joined: bool) -> String {
  fn walk(node: &Node, joined: bool, out: &mut String) {
    for child in node.get_child_nodes() {
      if child.get_type() != Some(NodeType::ElementNode) {
        out.push_str(&child.get_content());
        continue;
      }
      let name = child.get_name();
      // (a formula's own parts, an address in one or a part of it; a raised mark is `ltx:sup` only once it is parsed)
      let inline = joined
        && (model::is_node_in_schema_class("Inline", &child)
          || name == "verbatim"
          || name.starts_with("XM"))
        && name != "sup"
        && child.get_attribute("role").as_deref() != Some("FLOATSUPERSCRIPT");
      let space = if inline { "" } else { " " };
      out.push_str(space);
      walk(&child, joined, out);
      out.push_str(space);
    }
  }
  let mut text = String::new();
  walk(node, joined, &mut text);
  text
}

/// A frontmatter element set after `\maketitle` placed the frontmatter (`frontmatter_push`): queued after
/// `\lx@frontmatterhere`'s flush or digested in place after it. A late abstract's cover is followed by the first late
/// abstract and its run, save what was printed before the cover (`printed_before_the_cover`: smfart's `{abstract}`
/// before `\maketitle` and `{altabstract}` after it). Internal, stripped from the output.
pub const LATE_ENTRY: &str = "_late";

/// A frontmatter entry handed on from a raw class's store, named by it (`\lx@store@from`, `harvest_stores`,
/// `\lx@store@hand`, `hand_untypeset_stores`; `queue_front_matter`, `frontmatter_push`): its title-page provenance.
/// The class's own title page may print it anywhere — above the cover, below it, at the page foot (a `\footnotetext`,
/// an `\insert`) — which the frontmatter cannot tell, so a late run holding one the title page may print is not moved
/// at all (the fail-safe of `place_abstract_after_cover`). Internal, stripped from the output.
pub const TITLE_PAGE_ENTRY: &str = "_titlepage";

/// Does this frontmatter element carry title-page provenance ([`TITLE_PAGE_ENTRY`]) from a store the class's title page
/// may print (frontmatter_stores.rs `title_page_may_print`: not one its speculative run showed it does not)?
fn from_the_title_page(node: &Node) -> bool {
  node
    .get_attribute(TITLE_PAGE_ENTRY)
    .is_some_and(|name| crate::frontmatter_stores::title_page_may_print(&name))
}

/// The source position of an abstract queued before the frontmatter is placed (`\lx@frontmatter@mark`, OXIDIZED_DESIGN
/// #246): read by `abstract_mark_bound`, removed by `remove_frontmatter_marks`.
pub const FRONTMATTER_MARK: &str = "ltx:_Frontmatter_Capture_";

/// The source position of an abstract queued after `\maketitle` placed the frontmatter (`\lx@frontmatter@mark`); its own
/// name, so the flush's marker sweep (`remove_frontmatter_marks`) leaves it to the placement that reads it.
pub const LATE_ABSTRACT_MARK: &str = "ltx:_LateAbstract_Capture_";

/// `\lx@deposit@begin`: mark the current point as where the class's title page begins.
pub fn begin_deposit_provenance(document: &mut Document) -> Result<()> {
  if document.get_element().is_some() {
    document.insert_element(DEPOSIT_BEGIN, Vec::new(), None)?;
  }
  Ok(())
}

/// `\lx@deposit@end`: every root child built since `\lx@deposit@begin` is the class's title page (`_deposit`).
/// A page begun inside an open paragraph or a box marks only what follows that root child.
pub fn end_deposit_provenance(document: &mut Document) -> Result<()> {
  mark_root_children_after(document, DEPOSIT_BEGIN, DEPOSIT_PROVENANCE);
  Ok(())
}

/// A root child an `\insert` inside the class's title page set (`\lx@deposit@insert@begin` … `@end`, tex_inserts.rs):
/// page-foot material, out of the title page's flow — AAAI's copyright slug (aaai21.sty:53), printed at the foot of the
/// first column, after the abstract in reading order. Internal, stripped from the output.
const DEPOSIT_INSERT: &str = "_inserted";

/// Where an `\insert`'s material began inside the class's title page.
const DEPOSIT_INSERT_BEGIN: &str = "ltx:_DepositInsert_Capture_";

/// `\lx@deposit@insert@begin`: mark the current point as where an `\insert`'s material begins.
pub fn begin_deposit_insert(document: &mut Document) -> Result<()> {
  if document.get_element().is_some() {
    document.insert_element(DEPOSIT_INSERT_BEGIN, Vec::new(), None)?;
  }
  Ok(())
}

/// `\lx@deposit@insert@end`: every root child built since `\lx@deposit@insert@begin` is page-foot material
/// (`_inserted`).
pub fn end_deposit_insert(document: &mut Document) -> Result<()> {
  mark_root_children_after(document, DEPOSIT_INSERT_BEGIN, DEPOSIT_INSERT);
  Ok(())
}

/// Mark (`attribute`) every root child after the one holding the last `marker` element, frontmatter and markers aside;
/// remove the marker.
fn mark_root_children_after(document: &mut Document, marker: &str, attribute: &str) {
  for marker in document.findnodes(&s!("//{marker}"), None) {
    if let Some(top) = root_child_of(&marker) {
      let mut next = top.get_next_element_sibling();
      while let Some(mut node) = next {
        next = node.get_next_element_sibling();
        if !node.get_name().ends_with("_Capture_") && !is_frontmatter_group_element(&node) {
          let _ = node.set_attribute(attribute, "true");
        }
      }
    }
    document.remove_node(marker);
  }
}

/// The bound of [`place_abstract_after_cover`] for an abstract a flush is about to place, read from its position marker
/// (`\lx@frontmatter@mark`, a root child) before the flush removes it: the root child after the marker, or `None` for
/// the end. `None` when there is no such marker.
pub(in crate::base_utilities) fn abstract_mark_bound(
  document: &mut Document,
) -> Option<Option<Node>> {
  let marker = document.findnode("/ltx:document/ltx:_Frontmatter_Capture_", None)?;
  // (not another marker, which the flush removes too: an `{altabstract}` right after the abstract)
  let mut next = marker.get_next_element_sibling();
  while let Some(node) = next
    .as_ref()
    .filter(|n| n.get_name() == "_Frontmatter_Capture_")
  {
    next = node.get_next_element_sibling();
  }
  Some(next)
}

/// The child of the document root that holds `node` (`node` itself when it is one).
fn root_child_of(node: &Node) -> Option<Node> {
  let mut cur = node.clone();
  loop {
    let parent = cur.get_parent()?;
    if parent
      .get_parent()
      .is_none_or(|p| p.get_type() == Some(NodeType::DocumentNode))
    {
      return Some(cur);
    }
    cur = parent;
  }
}

/// A late abstract's position marker ([`LATE_ABSTRACT_MARK`]), where the abstract is already placed (the eager build,
/// whose `\maketitle` flush digested the whole queue): the abstract goes behind the cover printed before it
/// (`place_abstract_after_cover`), and the marker is removed — as is the marker of a command that added no abstract (a
/// repeat `frontmatter_drop_repeats` dropped, an empty `{abstract}`, a sealed supplement's), once the others are placed.
/// Before the abstract is placed (a streamed build, where only an abstract `\maketitle` placed may be there), the
/// marker stays for `insert_late_frontmatter`.
pub fn settle_late_abstract_mark(document: &mut Document, marker: Node) -> Result<()> {
  let placed = linked_late_abstract(document, &marker).is_some()
    || document
      .findnode(&s!("/ltx:document/ltx:abstract[@{LATE_ENTRY}]"), None)
      .is_some();
  if placed {
    place_abstract_after_late_mark(document, &marker)?;
    document.remove_node(marker);
  }
  Ok(())
}

/// The ordinal of a late abstract's marker (`\lx@frontmatter@mark`, counted in [`LATE_MARKS`]), which the abstract its
/// command adds carries too (`queue_front_matter`, `frontmatter_push`): the marker places its own abstract, and a
/// command that added none (a repeat dropped, an empty body) places nothing. Internal, stripped from the output.
pub const LATE_MARK_ORDINAL: &str = "_late_mark";

/// The late abstracts' markers digested so far ([`LATE_MARK_ORDINAL`]).
pub const LATE_MARKS: &str = "lx_late_abstract_marks";

/// The ordinal of the last late marker digested, until its command adds its abstract ([`take_late_mark`]).
const LATE_MARK_PENDING: &str = "lx_late_abstract_mark_pending";

/// The ordinal ([`LATE_MARK_ORDINAL`]) of the late abstract an abstract-adding command is adding: the last late
/// marker's, taken by the first abstract added after it — its own command's, whether kept or not (an empty body, a
/// repeat, a sealed supplement's) — so an abstract a later command adds with no marker of its own (a binding's
/// `\lx@add@frontmatter{ltx:abstract}`: rmaa's hand-off, oup's `\otherabstract`) carries none, and no marker
/// places it (review probe m6: an empty `{abstract}`'s marker placed the next one). Empty when there is none.
pub(in crate::base_utilities) fn take_late_mark() -> String {
  let ordinal = lookup_int(LATE_MARK_PENDING);
  if ordinal > 0 {
    assign_value(LATE_MARK_PENDING, 0, Some(Scope::Global));
    ordinal.to_string()
  } else {
    String::new()
  }
}

/// An abstract-adding command that adds none (an empty argument, a sealed supplement's): its marker's ordinal goes
/// with it ([`take_late_mark`]). Not while a flush digests the queue, whose entries carry their own.
pub(in crate::base_utilities) fn drop_late_mark(tag: &str) {
  if tag == "ltx:abstract" && !lookup_bool("lx_frontmatter_flushing") {
    take_late_mark();
  }
}

/// A late marker's ordinal, which its command's abstract takes ([`take_late_mark`]).
pub(in crate::base_utilities) fn set_late_mark(ordinal: i64) {
  assign_value(LATE_MARKS, ordinal, Some(Scope::Global));
  assign_value(LATE_MARK_PENDING, ordinal, Some(Scope::Global));
}

/// The placed late abstract `marker` stands for: the root `ltx:abstract` of its ordinal ([`LATE_MARK_ORDINAL`]).
fn linked_late_abstract(document: &mut Document, marker: &Node) -> Option<Node> {
  let ordinal = marker
    .get_attribute(LATE_MARK_ORDINAL)
    .filter(|o| !o.is_empty())?;
  document.findnode(
    &s!("/ltx:document/ltx:abstract[@{LATE_ENTRY} and @{LATE_MARK_ORDINAL}='{ordinal}']"),
    None,
  )
}

/// [`place_abstract_after_cover`] up to `marker`, a late abstract's position: the region ends right before it when it
/// is a root child; one inside an open paragraph (text runs into `\begin{abstract}`) ends the region with that
/// paragraph, when nothing follows the marker there. The marker of the first late abstract places the run of them all
/// behind the cover; each later one's places its own abstract ([`linked_late_abstract`]) behind the cover lines printed
/// between the one before and it ([`place_later_abstract`]: a second `{abstract}` after `\maketitle`, printed where it
/// stands, 1006.5288). A marker whose command added no abstract places nothing (review probes q09, q10). Late
/// abstracts keep their source order ([`keep_late_abstracts_in_source_order`]).
pub(in crate::base_utilities) fn place_abstract_after_late_mark(
  document: &mut Document,
  marker: &Node,
) -> Result<bool> {
  let moved = place_linked_late_abstract(document, marker)?;
  if moved {
    keep_late_abstracts_in_source_order(document)?;
  }
  Ok(moved)
}

/// [`place_abstract_after_late_mark`]'s placement, before its source-order check.
fn place_linked_late_abstract(document: &mut Document, marker: &Node) -> Result<bool> {
  let Some(own) = linked_late_abstract(document, marker) else {
    return Ok(false);
  };
  let mut earlier = own.get_prev_element_sibling();
  let mut first = true;
  while let Some(node) = earlier {
    if document::get_node_qname(&node) == pin_static("ltx:abstract")
      && node.has_attribute(LATE_ENTRY)
    {
      first = false;
      break;
    }
    earlier = node.get_prev_element_sibling();
  }
  let place = |document: &mut Document, bound: Option<&Node>| {
    if first {
      place_abstract_after_cover(document, bound, true)
    } else {
      place_later_abstract(document, bound, &own)
    }
  };
  let Some(top) = root_child_of(marker) else {
    return Ok(false);
  };
  if top == *marker {
    return place(document, Some(&top));
  }
  // (the marker ends its root child: nothing after it at any level)
  let mut cur = marker.clone();
  while cur != top {
    let mut next = cur.get_next_sibling();
    while let Some(n) = next {
      let blank = n.get_type() == Some(NodeType::TextNode) && n.get_content().trim().is_empty();
      if !blank {
        return Ok(false);
      }
      next = n.get_next_sibling();
    }
    let Some(parent) = cur.get_parent() else {
      return Ok(false);
    };
    cur = parent;
  }
  match top.get_next_element_sibling() {
    Some(next) => place(document, Some(&next)),
    None => place(document, None),
  }
}

/// A late abstract after the first (the first is [`place_abstract_after_cover`]'s), `own`, `bound` its own position
/// marker's bound. Its run — it and the frontmatter after it: its keywords, and every later late abstract still
/// waiting right after it, marked or markerless, with theirs — moves to right before `bound` when every root child
/// between the run and `bound` is title-page layout that is no running body prose — the cover lines pdflatex prints
/// between the abstract before it and it (review probe a02: cover line one, the first abstract, cover line two, the
/// second) — or what such a cover passes over (a content-free node, preamble residue, a root note, page-foot
/// material). The later abstracts are carried along so that late abstracts keep their source order: each then scans
/// from its new place, right after the one before it (review probe o2d: three late abstracts, each behind its own
/// cover line), and no late abstract stands in the region a later scan crosses — one that did would refuse the move.
/// Anything else there — a sectional unit, a float that floats, a list, a TOC, body prose — and the move is refused: the
/// run stays right after the abstract before it (r3 review probes q1–q4, q10), and a markerless one, which no marker
/// places, right after the one before it (q9). The cover lines become a `<titlepage>` of their own, continued like the first
/// late abstract's ([`CONTINUED_TITLEPAGE`]): a `<para>` is no frontmatter, and the abstract after it would be invalid
/// (`\maketitle`, `\noindent\hrulefill`, `{abstract}`, `\noindent\hrulefill`, `{abstract}`: the simples-matrices,
/// annee-scolaire and paresse manuals, 1006.5288's shape). Returns whether it moved anything.
fn place_later_abstract(document: &mut Document, bound: Option<&Node>, own: &Node) -> Result<bool> {
  let Some(root) = document.get_document().get_root_element() else {
    return Ok(false);
  };
  let kids: Vec<Node> = root
    .get_child_nodes()
    .into_iter()
    .filter(|n| n.get_type() == Some(NodeType::ElementNode))
    .collect();
  let end = match bound {
    Some(bound) => match kids.iter().position(|k| k == bound) {
      Some(end) => end,
      None => return Ok(false),
    },
    None => kids.len(),
  };
  let is_late_abstract = |k: &Node| {
    document::get_node_qname(k) == pin_static("ltx:abstract") && k.has_attribute(LATE_ENTRY)
  };
  let Some(first) = kids[..end].iter().position(|k| k == own) else {
    return Ok(false);
  };
  // (its run, carrying the later late abstracts waiting right after it: never a titlepage)
  let mut run_end = first + 1;
  while run_end < end
    && is_frontmatter_group_element(&kids[run_end])
    && document::get_node_qname(&kids[run_end]) != pin_static("ltx:titlepage")
  {
    run_end += 1;
  }
  if kids[first..run_end].iter().any(from_the_title_page) {
    return Ok(false);
  }
  let mut cover: Vec<Node> = Vec::new();
  let mut passed: Vec<Node> = Vec::new();
  for kid in &kids[run_end..end] {
    // (none stands there while late abstracts keep their source order: a move past one would put it ahead)
    if is_late_abstract(kid) {
      return Ok(false);
    }
    if kid.get_name().ends_with("_Capture_") {
      continue;
    }
    if node_is_content_free(kid)
      || is_preamble_residue(kid)
      || document::get_node_qname(kid) == pin_static("ltx:note")
      || kid.has_attribute(DEPOSIT_INSERT)
    {
      passed.push(kid.clone());
    } else if is_in_place_float(kid)
      || (is_titlepage_layout(kid)
        && (kid.has_attribute(DEPOSIT_PROVENANCE) || !is_body_prose(kid)))
    {
      cover.push(kid.clone());
    } else {
      return Ok(false);
    }
  }
  if cover.is_empty() {
    return Ok(false);
  }
  // (the build goes on at the root, not inside a cover line the abstract now follows)
  let region = &kids[run_end..end];
  let inside = |document: &Document| {
    let mut cur = Some(document.get_node().clone());
    while let Some(n) = cur {
      if region.contains(&n) {
        return true;
      }
      cur = n.get_parent();
    }
    false
  };
  if inside(document) {
    close_auto_closable_to_root(document, &root)?;
    if inside(document) {
      return Ok(false);
    }
  }
  let mut tail = wrap_as_continued_titlepage(document, &root, &cover)?;
  for mut node in kids[first..run_end].iter().cloned() {
    node.unlink();
    tail.add_next_sibling(&mut node)?;
    tail = node;
  }
  move_content_free_after(&passed, tail)?;
  forget_title_page_skip(&root)?;
  Ok(true)
}

/// The invariant every late abstract's placement keeps: the root's late abstracts ([`LATE_ENTRY`]) stand in source
/// order, their marker ordinals ([`LATE_MARK_ORDINAL`]) ascending (a markerless one carries none and is not compared).
/// No move puts a late abstract ahead of one given before it ([`place_later_abstract`] carries the later ones along);
/// a violation is a placement bug, which a debug build fails on (`debug_assert!`) and a release build reports
/// (`Warning:unexpected:late_abstract_order`) and repairs: every late abstract, each with its run (the frontmatter after
/// it up to the next late abstract: its keywords, its classification, as [`place_later_abstract`] carries them), is set
/// in source order where the first of them stands — each markerless one after the marked one it followed — the order
/// of a placement that moves only the first (round 2 of batch 86i); a first one with nothing before it, at the root's
/// head.
fn keep_late_abstracts_in_source_order(document: &mut Document) -> Result<()> {
  let Some(mut root) = document.get_document().get_root_element() else {
    return Ok(());
  };
  let is_late_abstract = |k: &Node| {
    k.get_type() == Some(NodeType::ElementNode)
      && document::get_node_qname(k) == pin_static("ltx:abstract")
      && k.has_attribute(LATE_ENTRY)
  };
  let late: Vec<Node> = root
    .get_child_nodes()
    .into_iter()
    .filter(is_late_abstract)
    .collect();
  let ordinal = |k: &Node| {
    k.get_attribute(LATE_MARK_ORDINAL)
      .and_then(|o| o.parse::<i64>().ok())
  };
  let marked: Vec<i64> = late.iter().filter_map(ordinal).collect();
  let in_order = marked.is_sorted();
  if !in_order {
    Warn!(
      "unexpected",
      "late_abstract_order",
      s!(
        "Late abstracts placed out of source order (marker ordinals {marked:?}); set back in source order"
      )
    );
  }
  debug_assert!(
    in_order,
    "late abstracts out of source order (marker ordinals {marked:?}): a placement bug"
  );
  if in_order {
    return Ok(());
  }
  // (each with its run — never a titlepage — and each markerless one keeping the place after the marked one it
  // followed)
  let mut last = 0;
  let mut keyed: Vec<(i64, Vec<Node>)> = late
    .iter()
    .map(|k| {
      last = ordinal(k).unwrap_or(last);
      let mut run = vec![k.clone()];
      let mut next = k.get_next_element_sibling();
      while let Some(n) = next {
        if is_late_abstract(&n)
          || !is_frontmatter_group_element(&n)
          || document::get_node_qname(&n) == pin_static("ltx:titlepage")
        {
          break;
        }
        next = n.get_next_element_sibling();
        run.push(n);
      }
      (last, run)
    })
    .collect();
  keyed.sort_by_key(|(key, _)| *key);
  let mut tail = late[0].get_prev_sibling();
  for mut node in keyed.into_iter().flat_map(|(_, run)| run) {
    node.unlink();
    if let Some(tail) = tail.as_mut() {
      tail.add_next_sibling(&mut node)?;
    } else if let Some(mut head) = root.get_first_child() {
      head.add_prev_sibling(&mut node)?;
    } else {
      root.add_child(&mut node)?;
    }
    tail = Some(node);
  }
  Ok(())
}

/// The readability bar's print order for an abstract the frontmatter placed AHEAD of title-page text pdflatex prints
/// before it: a `late` abstract (queued after `\maketitle`'s flush, which placed it with the head;
/// `\lx@frontmatter@mark`, `insert_late_frontmatter`) — the first root `ltx:abstract` that is [`LATE_ENTRY`], `bound`
/// its own position marker — or one a document without `\maketitle` sets after its in-place setters (the fallback,
/// `\lx@frontmatter@fallback`) — the first root `ltx:abstract`, `bound` the first abstract's marker, which precedes
/// every abstract in print. The root children between the placed run of frontmatter that begins with that abstract and
/// `bound` (a root child, exclusive; `None`: to the end) are read as OXIDIZED_DESIGN #246 reads a cover:
/// - title-page layout ([`is_titlepage_layout`]: a paragraph, a display block) that the class's title page printed
///   ([`DEPOSIT_PROVENANCE`]) or that is no running body prose ([`is_body_prose`]), and a float LaTeX prints in place
///   ([`is_in_place_float`]), is the cover, wrapped as `<ltx:titlepage>` in its order;
/// - a content-free node (a pagebreak), preamble residue, a root note (a footnote's text, out of the flow) and what an
///   `\insert` in the class's title page set ([`DEPOSIT_INSERT`]: page-foot material) are passed over and follow the
///   abstract;
/// - anything else — a sectional unit, a TOC, a float that floats, body prose — keeps today's placement: the region is
///   not the cover.
///
/// With a cover, the abstract and the frontmatter after it in its run (keywords, classification, a title `\thanks`
/// pubnote) move behind the `<titlepage>`, save an abstract queued before `\maketitle`'s flush
/// ([`printed_before_the_cover`]), which keeps its place ahead of it. The fail-safe: a late run holding an entry handed
/// on from the raw class's store that its title page may print ([`from_the_title_page`]), where the frontmatter cannot
/// tell, is not moved at all — the abstract and everything after it keep today's slot. Once per document
/// (`lx_late_abstract_placed`): a second late abstract has nothing more to place. Returns whether it moved anything.
pub(in crate::base_utilities) fn place_abstract_after_cover(
  document: &mut Document,
  bound: Option<&Node>,
  late: bool,
) -> Result<bool> {
  if lookup_bool("lx_late_abstract_placed") {
    return Ok(false);
  }
  let Some(root) = document.get_document().get_root_element() else {
    return Ok(false);
  };
  let kids: Vec<Node> = root
    .get_child_nodes()
    .into_iter()
    .filter(|n| n.get_type() == Some(NodeType::ElementNode))
    .collect();
  let end = match bound {
    Some(bound) => match kids.iter().position(|k| k == bound) {
      Some(end) => end,
      None => return Ok(false),
    },
    None => kids.len(),
  };
  let Some(first) = kids[..end].iter().position(|k| {
    document::get_node_qname(k) == pin_static("ltx:abstract")
      && (!late || k.has_attribute(LATE_ENTRY))
  }) else {
    return Ok(false);
  };
  // The abstract's run: it and the frontmatter after it, as placed (never a titlepage).
  let mut run_end = first;
  while run_end < end
    && is_frontmatter_group_element(&kids[run_end])
    && document::get_node_qname(&kids[run_end]) != pin_static("ltx:titlepage")
  {
    run_end += 1;
  }
  // (the fail-safe: what the class's title page printed of its stores may stand above the cover, below it or at the
  // page foot — `\footnotetext{Keywords: \@keywords}` — so a late run holding one stays where it is)
  if late && kids[first..run_end].iter().any(from_the_title_page) {
    return Ok(false);
  }
  // (a title page still being built — the abstract printed inside the class's own — is the class's from its start)
  let open_cover = kids[..end]
    .iter()
    .rposition(|k| document::get_node_qname(k) == pin_static(DEPOSIT_BEGIN));
  let mut cover: Vec<Node> = Vec::new();
  let mut passed: Vec<Node> = Vec::new();
  for (at, kid) in kids.iter().enumerate().take(end).skip(run_end) {
    if kid.get_name().ends_with("_Capture_") {
      continue;
    }
    let q = document::get_node_qname(kid);
    if node_is_content_free(kid)
      || is_preamble_residue(kid)
      || q == pin_static("ltx:note")
      || kid.has_attribute(DEPOSIT_INSERT)
    {
      passed.push(kid.clone());
    } else if is_in_place_float(kid)
      || (is_titlepage_layout(kid)
        && (kid.has_attribute(DEPOSIT_PROVENANCE)
          || open_cover.is_some_and(|begin| begin < at)
          || !is_body_prose(kid)))
    {
      cover.push(kid.clone());
    } else {
      return Ok(false);
    }
  }
  if cover.is_empty() {
    return Ok(false);
  }
  // The build goes on at the root, not inside a paragraph that becomes a block of the titlepage.
  let inside = |document: &Document| {
    let mut cur = Some(document.get_node().clone());
    while let Some(n) = cur {
      if cover.contains(&n) {
        return true;
      }
      cur = n.get_parent();
    }
    false
  };
  if inside(document) {
    close_auto_closable_to_root(document, &root)?;
    if inside(document) {
      return Ok(false);
    }
  }
  assign_value("lx_late_abstract_placed", true, Some(Scope::Global));
  // (it follows the title block, which printed the title: the structured title stays displayed beside it)
  let mut tail = wrap_as_continued_titlepage(document, &root, &cover)?;
  // (what the title page printed before the cover keeps its place ahead of it: of a late run, an abstract `\maketitle`
  // placed — set before it)
  for mut node in kids[first..run_end]
    .iter()
    .filter(|k| !printed_before_the_cover(k, late))
    .cloned()
  {
    node.unlink();
    tail.add_next_sibling(&mut node)?;
    tail = node;
  }
  move_content_free_after(&passed, tail)?;
  forget_title_page_skip(&root)?;
  Ok(true)
}

/// The glue the title page set after its last paragraph, waiting for the next one (`SKIP_AFTER_PARA`, tex_paragraph.rs):
/// the cover now stands behind the abstract, so the paragraph after it does not follow that glue (a `\@maketitle`'s
/// closing `\vskip`, the titlepic fixture `frontmatter_titlepic_teaser_figure`, as the streamed build, which moves the
/// abstract once the body is built).
fn forget_title_page_skip(root: &Node) -> Result<()> {
  let mut root = root.clone();
  if root.has_attribute(crate::tex_paragraph::SKIP_AFTER_PARA) {
    root.remove_attribute(crate::tex_paragraph::SKIP_AFTER_PARA)?;
  }
  Ok(())
}

/// Of the run that follows a late abstract behind its cover, an entry printed before the cover, which keeps its place
/// ahead of it: an abstract queued before `\maketitle`'s flush (not [`LATE_ENTRY`]: smfart's `{abstract}` before
/// `\maketitle`). Everything else in the run — keywords and notes a binding prints after the abstract (dmtcs,
/// 0905.1102; aaspp4, astro-ph9911463), a title `\thanks` pubnote (2102.01904) — follows the abstract. (A run holding
/// an entry from a raw class's store its title page may print is not moved at all: [`from_the_title_page`].)
fn printed_before_the_cover(node: &Node, late: bool) -> bool {
  late
    && !node.has_attribute(LATE_ENTRY)
    && document::get_node_qname(node) == pin_static("ltx:abstract")
}

/// A paragraph of running body prose: an indented paragraph (no `\noindent`, no alignment of its own) holding text
/// outside any box, or a list whose items hold one (a body list). A cover line is set apart — `\noindent`ed, centred or
/// flushed, a box alone, a list of such lines (nature's `{affiliations}`, 2304.00893; ae100prg's `\address`, 1303.3004)
/// — so the text set between `\maketitle` and a late abstract is cover only when none of it is prose (`First body
/// paragraph.` before a `\DocInput`-ed abstract stays body,
/// `perfect_kernel_batch56::late_abstract_after_maketitle_leaves_no_marker_and_wraps_nothing`).
fn is_body_prose(node: &Node) -> bool {
  if document::get_node_qname(node) != pin_static("ltx:para") || is_set_apart(node) {
    return false;
  }
  element_nodes(node)
    .iter()
    .any(|child| match child.get_name().as_str() {
      "p" => !is_set_apart(child) && !running_text(child).trim().is_empty(),
      "itemize" | "enumerate" | "description" => element_nodes(child)
        .iter()
        .filter(|item| item.get_name() == "item")
        .any(|item| element_nodes(item).iter().any(is_body_prose)),
      _ => false,
    })
}

/// A paragraph set apart from the running text: `\noindent`ed, or aligned (`center`, `flushleft`, `\raggedright`).
fn is_set_apart(node: &Node) -> bool {
  node.get_attribute("align").is_some()
    || node.get_attribute("class").is_some_and(|class| {
      class
        .split_whitespace()
        .any(|c| c == "ltx_noindent" || c.starts_with("ltx_align_"))
    })
}

/// The text of a paragraph outside the boxes set in it (a minipage, a `\parbox`, a tabular, a picture) and its notes.
fn running_text(node: &Node) -> String {
  fn walk(node: &Node, out: &mut String) {
    for c in node.get_child_nodes() {
      match c.get_type() {
        Some(NodeType::TextNode) => out.push_str(&c.get_content()),
        Some(NodeType::ElementNode) => {
          let name = c.get_name();
          let boxed = name.starts_with("inline-")
            || matches!(
              name.as_str(),
              "tabular" | "picture" | "svg" | "graphics" | "note" | "block" | "logical-block"
            );
          if !boxed {
            walk(&c, out);
          }
        },
        _ => {},
      }
    }
  }
  let mut out = String::new();
  walk(node, &mut out);
  out
}
