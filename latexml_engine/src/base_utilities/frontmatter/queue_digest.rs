//! Digesting a queued front matter item: labels, the `Frontmatter` store, and the digested-entry seals.

use super::*;

/// The counter step in scope where the frontmatter item being digested starts ([`digest_frontmatter_item`]).
pub(in crate::base_utilities) const ITEM_REFSTEP: &str = "lx_frontmatter_item_refstep";

/// `\thanks` in the frontmatter item being digested is `target`, and so is its robust `\thanks␣`, which a class that
/// collects its authors in a `\protected@edef` keeps (latex.ltx:17215).
pub(in crate::base_utilities) fn bind_thanks(target: &Token) {
  let thanks = T_CS!("\\thanks");
  let_i(&thanks, target, None);
  let_i(&robust_inner_name(&thanks), target, None);
}

/// The state key, before a field's tag, a class sets where its title page prints that field in an `\hbox` (REVTeX's
/// date, aps4-2.rtx:227), read by `set_in_a_paragraph`.
pub const FIELD_IN_HBOX: &str = "lx_frontmatter_in_hbox:";

/// Whether TeX sets this field in a paragraph, where `\[` and `$$` open a display (tex.web §1138: `mode>0`), as article's
/// `{\LARGE \@title \par}`. An author's name and the lines under it stand in a tabular cell (article.cls:180-184), a
/// running title in the page head's `\hbox`.
pub(in crate::base_utilities) fn set_in_a_paragraph(tag: &str, options: &TagAttrs) -> bool {
  !matches!(tag, "ltx:creator" | "ltx:toctitle")
    && !options
      .get("class")
      .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_author_line"))
    && !lookup_bool(&s!("{FIELD_IN_HBOX}{tag}"))
}

/// Digest the content for a frontmatter item, disabling or masking certain commands.
/// Note that we shouldn't be digesting any frontmatter until within document, so inPreamble unnec.
/// See clean_trailing_break for cleanup of misused \\.
/// Perl: digestFrontmatterItem($stomach, $tag, $item).
pub(in crate::base_utilities) fn digest_frontmatter_item(
  tag: &str,
  item: Tokens,
  in_paragraph: bool,
) -> Result<Digested> {
  // (the title block's `\thefootnote`, as the class's `\maketitle` sets it before the field)
  let class_marks = crate::latex_constructs::title_field_footnotes(tag);
  bgroup();
  // the field being made, for the commands a class's own setter of it defines for its argument
  // (frontmatter_stores.rs `refused_environment_definition`: vmsta.cls's `\author` and its `\fnm`)
  assign_value("lx_frontmatter_item", tag.to_string(), Some(Scope::Local));
  if class_marks {
    crate::latex_constructs::enter_title_footnotes();
  }
  // (a name's own cell's `\thefootnote`, which a declaration the flush ran ahead of the names set: 1807.02791; the field's
  // own kept)
  crate::latex_constructs::enter_title_cell(tag);
  if tag == "ltx:pubnote" {
    crate::latex_constructs::enter_title_note();
  }
  // the counter step in scope as the item starts, which a `\label` naming a step of its own does not name
  // (`\lx@set@frontmatter@label`)
  assign_value(
    ITEM_REFSTEP,
    Stored::Int(refstep_in_scope().unwrap_or(0)),
    Some(Scope::Local),
  );
  let_i(
    &T_CS!("\\label"),
    &T_CS!("\\lx@set@frontmatter@label"),
    None,
  );
  let_i(
    &T_CS!("\\footnote"),
    &(if tag == "ltx:creator" {
      T_CS!("\\lx@add@note")
    } else {
      T_CS!("\\lx@add@pubnote")
    }),
    None,
  );
  bind_thanks(
    &(if tag == "ltx:creator" {
      T_CS!("\\lx@add@thanks")
    } else {
      T_CS!("\\lx@add@pubnote@thanks")
    }),
  );
  // `\fnmsep` sets the comma between two footnote marks (`U.~Hopp\inst{1}\fnmsep\thanks{…}`, aa/llncs; webofc's
  // `\fnsep`, webofc.cls:217); before a mark that becomes a link or a note here it would stand alone in the name
  // ("U. Hopp,": astro-ph0001054, astro-ph0611016; "Andrea Shindler,": 2301.07438), so it sets nothing there; between
  // two marks that stay visible it is still their comma.
  // (once: an item digested within another — a `\thanks` in an author — would save the wrapper as itself, and a
  // `\fnmsep` there not before a mark would call itself without end)
  if !lookup_bool("lx_frontmatter_fnmsep") {
    for (sep, saved, wrapper) in [
      ("\\fnmsep", "\\lx@saved@fnmsep", "\\lx@frontmatter@fnmsep"),
      ("\\fnsep", "\\lx@saved@fnsep", "\\lx@frontmatter@fnsep"),
    ] {
      if lookup_definition(&T_CS!(sep))?.is_some() {
        let_i(&T_CS!(saved), &T_CS!(sep), None);
        let_i(&T_CS!(sep), &T_CS!(wrapper), None);
      }
    }
    assign_value("lx_frontmatter_fnmsep", Stored::Bool(true), None);
  }
  // `DigestText`, with the item's own paragraph breaks noted in its text mode's frame (`frontmatter_paragraph_break`)
  begin_mode("text")?;
  if in_paragraph {
    // (read in the frame that binds the mode: `display_bound_vertical`; hep-ph0205172, hep-th0312249, 1603.00963)
    assign_frame_value(DISPLAY_BOUND, true);
  }
  note_frontmatter_paragraphs(tag);
  // What the item leaves open closes with it (`digest_in_own_group`), as Perl's `egroup` after the item closes its group
  // whatever the item's own `Error`s: the ACM SIG template's `\def\sharedaffiliation{\end{tabular}\begin{tabular}{c}}`
  // in `\author` — which the class sets inside its own tabular — opens a tabular here that nothing closes, so the
  // text mode could not end, this group was never popped, and its `\label` (`\lx@set@frontmatter@label`) took every
  // later `\label` of the document: each reference dangled (1704.03168, 1301.5612, 1401.6981, 0712.1016, sig-alternate).
  // Guard: `perfect_kernel_batch79l::an_author_left_open_keeps_the_documents_labels`.
  let (digested, _) = digest_in_own_group(|| digest(item))?;
  end_mode("text")?;
  egroup()?;
  if let Ok(digested) = &digested {
    drop_inkless_field_displays(tag, digested);
  }
  digested
}

/// Drop from a field's line the unnumbered displays that print nothing (`\title{\[ \vspace{-2cm} \] …}`, a way to move
/// the title: hep-ph0107327, 0902.1775): each would set what follows it in an `ltx:inline-block`. Not from an abstract,
/// whose paragraph an empty display parts.
pub(in crate::base_utilities) fn drop_inkless_field_displays(tag: &str, item: &Digested) {
  if tag != "ltx:abstract" {
    drop_inkless_displays(item);
  }
}

/// [`drop_inkless_field_displays`] in a list and the arguments set in its line.
fn drop_inkless_displays(item: &Digested) {
  match item.data() {
    DigestedData::List(list) => {
      if let Ok(mut list) = list.try_borrow_mut() {
        list.boxes.retain(|item| !is_inkless_display(item));
        list.boxes.iter().for_each(drop_inkless_displays);
      }
    },
    // (an argument set in the line; a wrapper that declares a mode builds a box of its own)
    DigestedData::Whatsit(whatsit) => {
      if let Ok(mut whatsit) = whatsit.try_borrow_mut()
        && begun_mode(&whatsit).is_none()
      {
        let args = whatsit.get_args().iter().map(|arg| {
          arg.as_ref().map(|arg| {
            if is_inkless_display(arg) {
              return List::new(Vec::new()).into();
            }
            drop_inkless_displays(arg);
            arg.clone()
          })
        });
        let args = args.collect();
        whatsit.set_args(args);
      }
    },
    _ => {},
  }
}

/// The mode `whatsit`'s definition begins, when it declares one.
fn begun_mode(whatsit: &Whatsit) -> Option<SymStr> {
  whatsit
    .get_definition()
    .declared_mode()
    .and_then(|declared| declared.mode)
}

/// Whether `item` is a display that prints neither ink nor a number: `\[` and `$$` say so in their `mode` property,
/// `{displaymath}` and amsmath's `{equation*}` in their definition's.
fn is_inkless_display(item: &Digested) -> bool {
  let DigestedData::Whatsit(whatsit) = item.data() else {
    return false;
  };
  let whatsit = whatsit.borrow();
  let display_math = pin!("display_math");
  let display = begun_mode(&whatsit) == Some(display_math)
    || matches!(whatsit.get_property("mode").as_deref(), Some(Stored::String(mode)) if *mode == display_math);
  display
    && whatsit.get_property("tags").is_none()
    && whatsit
      .get_body()
      .ok()
      .flatten()
      .is_none_or(|body| leaves_no_ink(&body))
}

/// Perl: cleanTrailingBreak($document, $node) — remove trailing whitespace
/// text nodes and ltx:break elements.
pub(in crate::base_utilities) fn clean_trailing_break(
  document: &mut Document,
  node: &mut Node,
) -> Result<()> {
  while let Some(last) = node.get_last_child() {
    let is_ws_text = last.get_type() == Some(NodeType::TextNode)
      && last.get_content().chars().all(char::is_whitespace);
    let is_break = with(document::get_node_qname(&last), |qname| {
      qname == "ltx:break"
    });
    if !(is_ws_text || is_break) {
      break;
    }
    document.remove_node(last);
  }
  Ok(())
}

/// A note an author's name or contact holds is the creator's, beside it (Rust-only, OXIDIZED_DESIGN_DIVERGENCES #1001):
/// the `ltx:note` a `\footnotemark[<n>]` makes where it stands — and `relocate_footnote` fills with its `\footnotetext`
/// (latex_constructs.pool.ltxml:498) — leaves the `ltx:personname` (or the creator's `ltx:contact`) for the creator,
/// right after it, its `mark` and tags kept, as a `\thanks` note sits beside the name; a wrapper the move leaves
/// empty (`Bob Baker{\small\footnotemark[2]}`) goes with it. Perl keeps the note in the name, so a reader of the name
/// got "Bob Baker * * footnote * Note B." (`Bob Baker\footnotemark[1]` and a `\footnotetext[1]{Note B.}` after
/// `\maketitle`, on every class route: 2104.12292; RT1's F17). A note nested in another note stays in it.
pub(in crate::base_utilities) fn lift_notes_beside(
  document: &mut Document,
  node: &Node,
) -> Result<()> {
  let Some(parent) = node.get_parent() else {
    return Ok(());
  };
  // (a creator, not the `role="pending"` holder of annotations still to be placed by label: a note lifted there has no
  // label and was orphaned; the clone placed in the creator closes again and lifts it there — revtex's
  // `\affiliation{\footnotemark[1]Univ A}`, 1607.07280)
  if !with(document::get_node_qname(&parent), |qname| {
    qname == "ltx:creator"
  }) || parent.get_attribute("role").as_deref() == Some("pending")
  {
    return Ok(());
  }
  let mut anchor = node.clone();
  let contact = node.get_name() == "contact";
  // (a mark a request left stays where it printed, for the settle step: `insert::settle_name_marks`)
  for mut note in document.findnodes(
    ".//ltx:note[not(ancestor::ltx:note)][not(@_namekeys)]",
    Some(node),
  ) {
    // (a mark alone that leads a contact is the mark the reading paired the entry by, `mark:footnote`; `insert` drops it
    // where a note carries its mark: revtex's `\affiliation{\footnotemark[1]Univ A}`, 1607.07280 — DG ruling 3, no
    // institution marks)
    if contact
      && note.get_attribute("role").as_deref() == Some("footnotemark")
      && leads(node, &note)
    {
      note.set_attribute(LEADS_CONTACT, "true")?;
    }
    let mut holder = note.get_parent();
    let mut before = note.get_prev_sibling();
    note.unlink();
    join_texts_after(before)?;
    anchor.add_next_sibling(&mut note)?;
    anchor = note;
    // (a wrapper of the mark alone, left empty, goes too)
    while let Some(wrapper) = holder.take() {
      if wrapper == *node || !wrapper.get_child_nodes().is_empty() {
        break;
      }
      holder = wrapper.get_parent();
      before = wrapper.get_prev_sibling();
      document.remove_node(wrapper);
      join_texts_after(before)?;
    }
  }
  Ok(())
}

/// A footnote mark lifted from the head of its contact ([`lift_notes_beside`]): the entry's own mark, which the Link step
/// drops (`insert::link_marked_notes`).
pub(in crate::base_utilities) const LEADS_CONTACT: &str = "_leads_contact";

/// Whether nothing printed precedes `target` inside `container` (only spaces, and elements holding nothing else).
fn leads(container: &Node, target: &Node) -> bool {
  fn walk(node: &Node, target: &Node) -> Option<bool> {
    for child in node.get_child_nodes() {
      if child == *target {
        return Some(true);
      }
      match child.get_type() {
        Some(NodeType::TextNode) if !child.get_content().trim().is_empty() => return Some(false),
        Some(NodeType::ElementNode) => {
          if let Some(found) = walk(&child, target) {
            return Some(found);
          }
          if !child.get_content().trim().is_empty() {
            return Some(false);
          }
        },
        _ => {},
      }
    }
    None
  }
  walk(container, target).unwrap_or(false)
}

/// The text a lifted note or wrapper stood between is one text again (`Kent-Andre Mardal\footnotemark[1]
/// \footnotemark[2]`, 1612.03574), so the name's end is cleaned whole, as with one note.
fn join_texts_after(before: Option<Node>) -> Result<()> {
  if let Some(mut text) = before
    && text.get_type() == Some(NodeType::TextNode)
    && let Some(mut next) = text.get_next_sibling()
    && next.get_type() == Some(NodeType::TextNode)
  {
    text.set_content(&(text.get_content() + &next.get_content()))?;
    next.unlink();
  }
  Ok(())
}

/// Unwrap a `font="bold"` that wraps an ENTIRE personname.
///
/// SURPASS-Perl (html_feedback#61, OXIDIZED_DESIGN_DIVERGENCES #122). Some classes
/// (neurips_2023) bold the whole author block with a block-level `\bf` in their
/// `\@maketitle`, which LaTeXML does not emulate — it captures semantic creators.
/// A paper that then `\textbf`s only *some* name lines (relying on the class `\bf`
/// for the rest) renders incoherently: bold on the `\textbf` lines, plain on the
/// others. Bolding a whole author name is presentational author-block styling, not
/// semantic, so a personname whose sole meaningful content is one `<ltx:text
/// font="bold">` is normalized to plain. Mixed-content names (bold on part of the
/// name, or bold+other styles) are left untouched — only the whole-name pure-bold
/// wrapper is stripped. Both Perl and Rust emit the wrapper (SHARED-FAILURE).
pub(in crate::base_utilities) fn unwrap_whole_name_bold(
  document: &mut Document,
  node: &Node,
) -> Result<()> {
  let mut sole_bold: Option<Node> = None;
  for child in node.get_child_nodes() {
    match child.get_type() {
      Some(NodeType::TextNode) => {
        // Any non-whitespace text directly under the name means it is not a
        // single whole-name wrapper — leave it alone.
        if !child.get_content().chars().all(char::is_whitespace) {
          return Ok(());
        }
      },
      Some(NodeType::ElementNode) => {
        // A reference marker (`\footnotemark`/`\thanks` → `<ltx:note>`) or a trailing
        // `<ltx:break>` from a misused `\\` is not name content — skip it so it does
        // not block the unwrap of an otherwise whole-name bold. Witness: "Zhou Zhao"
        // in arXiv 2507.06670, `\textbf{Zhou Zhao} \footnotemark[2]`.
        if with(document::get_node_qname(&child), |qname| {
          qname == "ltx:note" || qname == "ltx:break"
        }) {
          continue;
        }
        // A `<ltx:text>` whose decoded font would serialize as EXACTLY `font="bold"` —
        // i.e. bold is its only departure from the default text font. Reuse the
        // serializer's own `font_attribute_string()` rather than hand-matching the
        // family/series/shape defaults, so this cannot drift from what `font=` emits.
        // Bold+italic / bold-sans yield "bold italic"/"… bold" ≠ "bold" and are left
        // untouched (extra intent).
        let is_pure_bold = with(document::get_node_qname(&child), |qname| {
          qname == "ltx:text"
        }) && child.get_attribute("_font").is_some_and(|fid| {
          document
            .decode_font(&fid)
            .is_some_and(|f| f.font_attribute_string() == "bold")
        });
        if is_pure_bold && sole_bold.is_none() {
          sole_bold = Some(child);
        } else {
          // A second element, or a non-pure-bold element → not a sole whole-name bold.
          return Ok(());
        }
      },
      _ => {},
    }
  }
  if let Some(bold) = sole_bold {
    document.unwrap_nodes(bold)?;
  }
  Ok(())
}

/// Read a full superscript operand as RAW (undigested) tokens for a frontmatter
/// author/affiliation marker (`^X` / `\textsuperscript{X}`).
///
/// A real math superscript digests its nucleus (`TeX_Math` `scriptHandler`
/// "invoke tokens until you get a box"), so `^\text{x}` binds `\text` to its
/// `{x}` and reads as one box — i.e. `^\text{x}` == `^{\text{x}}`. The hijacked
/// marker instead captures the operand as tokens for a matching label; the bare
/// `{}` read used to grab only the leading control sequence (`\text`), orphaning
/// its `{...}` argument. In inline math that stray `{...}` left a brace-group
/// frame on top, so the marker's closing `$` fired `\lx@end@inline@math` against
/// it — "Attempt to end mode math" — arbitrarily deep for nested
/// `$^\text{$...$}$` markers (html_feedback#1021, arXiv:2403.11905; both engines
/// erred, SHARED-FAILURE). Grabbing the control sequence together with its
/// following group keeps `\text{...}` — and any `$...$` nested inside it — whole
/// and undigested, so the surrounding math stays balanced. Numeric/char markers
/// (`^1`) and already-braced markers (`^{...}`, `\textsuperscript{...}`) read
/// exactly as before. See OXIDIZED_DESIGN #129.
pub(in crate::base_utilities) fn read_frontmatter_sup_operand() -> Result<Tokens> {
  skip_spaces()?;
  // `^{...}` / `\textsuperscript{...}`: the whole braced group is the operand.
  if if_next(T_BEGIN!())? {
    return read_arg(ExpansionLevel::Off);
  }
  let Some(first) = read_token()? else {
    return Ok(Tokens::new(Vec::new()));
  };
  // `^\text{...}` (bare control-sequence operand): keep a following `{...}` group
  // so the CS is not severed from its argument.
  if first.get_catcode() == Catcode::CS && if_next(T_BEGIN!())? {
    let group = read_arg(ExpansionLevel::Off)?;
    let inner = group.unlist_ref();
    let mut operand = Vec::with_capacity(inner.len() + 3);
    operand.push(first);
    operand.push(T_BEGIN!());
    operand.extend(inner.iter().copied());
    operand.push(T_END!());
    return Ok(Tokens::new(operand));
  }
  Ok(Tokens::new(vec![first]))
}

/// [`read_frontmatter_sup_operand`], parted into the mark and the notes it holds ([`split_mark_notes`]): the notes'
/// tokens, if any, for the reader to read after the mark.
pub(in crate::base_utilities) fn frontmatter_sup_operand_and_notes()
-> Result<(Tokens, Option<Tokens>)> {
  let operand = read_frontmatter_sup_operand()?;
  Ok(match split_mark_notes(operand.unlist_ref()) {
    Some((mark, notes)) => (Tokens::new(mark), Some(Tokens::new(notes))),
    None => (operand, None),
  })
}

/// A mark's font switch, no part of it: `$^{\bf{1}}$`, 1109.3726; `\textsuperscript{\normalfont{1},}` inside a bold
/// name, 2604.24532; Perl strips `\rm` only, Base_Utility.pool.ltxml:365 — OXIDIZED_DESIGN #34.
pub(in crate::base_utilities) static FONT_SWITCH: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"\\(?:protect|rm|bf|it|sf|mathbf|mathrm|mathsf|textbf|textrm|textsf|textit|textmd|textup|textnormal|normalfont|upshape|mdseries|bfseries|rmfamily)([^a-zA-Z]|$)",
  )
  .unwrap()
});

/// A symbol unit of a mark — a control word or a star — and a mark's operand that is two or more of them alone
/// (`\spadesuit\heartsuit`; `\dagger*`, `\dagger *`, the r6 re-review's x1, w10, w11), which [`clean_frontmatter_labels`]
/// reads as a label each when they differ (`**`, a doubled star, stays one).
static SYMBOL_COMMAND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[a-zA-Z]+|\*").unwrap());
pub(in crate::base_utilities) static SYMBOL_COMMAND_RUN: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^(?:(?:\\[a-zA-Z]+|\*)\s*){2,}$").unwrap());

/// The spacing a mark's operand may carry, which prints no label character and parts the labels it stands between as a
/// comma does: a tie, the control space, the math kerns `\!`, `\,`, `\:`, `\;`, `\>`, and the named spaces
/// (`\up{~~1}` is the label 1 and `\up{\!1,2}` the labels 1 and 2, 2209.14855; `$^{1,2\,*}$` the labels 1, 2 and the
/// symbol, 2403.08629) — written so, or digested, as a class's optional `\author[*\,b,c]{…}` labels reach it: the
/// no-break space, the thin, medium, thick, en and em spaces (2404.00867's "*\u{2009}b" was one label `*_b`, so Paul J.
/// Steinhardt lost his affiliation b).
static SPACING_IN_LABEL: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(concat!(
    r"~|[\u{00A0}\u{2002}-\u{2009}\u{202F}]|\\[!,:;> ]",
    r"|\\(?:quad|qquad|enspace|enskip|thinspace|negthinspace)([^a-zA-Z]|$)"
  ))
  .unwrap()
});

/// The label keys of a frontmatter mark's operand — the request an `\inst{…}` or a name's `$^{…}$` makes, the label
/// an affiliation's leading mark sets — compared by their printed text (FIDELITY_CHARTER §4, 2026-10-29: refactor
/// stage 4, OXIDIZED_DESIGN_DIVERGENCES #919): [`printed_label`] when the operand prints through a command, else its
/// characters (which print themselves), each then parted and prefixed as [`clean_frontmatter_labels`] reads them. A
/// documented divergence from Perl's frontmatter API, which keys the source string (`cleanFrontmatterLabels`,
/// Base_Utility.pool.ltxml:365): aa's `\inst{\ESO}` with `\newcommand{\ESO}{2}` prints 2 and is entry 2's; `\dag` and
/// `$\dagger$` are one label, †.
pub(in crate::base_utilities) fn frontmatter_label_keys(
  operand: &Tokens,
  prefix: &str,
) -> Result<Vec<String>> {
  Ok(frontmatter_label_request(operand, prefix)?.0)
}

/// The labels a mark's operand prints, each comma piece whole: `printed_label`'s text, else its spelling, read by
/// `clean_frontmatter_labels` and compared as marks are (`insert::mark_form`: no math shift, one asterisk). One key for
/// both sides of a label match a binding counts: authblk's `\author[\affA]` with `\newcommand\affA{1}` prints 1, as
/// its `\affil[1]` does (review revMARKSAFE S3; `frontmatter_label_keys` parts the pieces further).
pub fn printed_label_pieces(operand: &Tokens) -> Result<Vec<String>> {
  let text = match printed_label(operand)? {
    Some(printed) => printed.text,
    None => operand.to_string(),
  };
  Ok(
    clean_frontmatter_labels(&text, "")
      .iter()
      .map(|label| mark_form(label))
      .filter(|label| !label.is_empty())
      .collect(),
  )
}

/// The marks typed on a name, its notes aside, each as [`printed_label_pieces`] reads a label: `Ann$^{1,2}$` 1 and 2,
/// `Ann*` the asterisk, `Ann**` the one mark `**` (2011.00446).
pub fn typed_name_marks(name: &Tokens) -> Result<Vec<String>> {
  let name = outside_notes(name.unlist_ref());
  let star = |t: &Token| one_asterisk(&t.to_string()) == "*";
  let runs = |tokens: &[Token]| -> Vec<String> {
    tokens
      .chunk_by(|a, b| star(a) && star(b))
      .filter(|run| star(&run[0]))
      .map(|run| "*".repeat(run.len()))
      .collect()
  };
  let mut marks = Vec::new();
  let mut raised = Vec::new();
  for operand in mark_operands(&name) {
    let pieces = printed_label_pieces(&Tokens::new(operand.clone()))?;
    raised.extend(
      runs(&operand)
        .into_iter()
        .filter(|run| pieces.contains(run)),
    );
    marks.extend(pieces);
  }
  // (a raised run is one mark, not a typed one too: `Rajeev K. Jaiman$^{1,*}$`, 1803.07834)
  for run in runs(&name) {
    match raised.iter().position(|mark| *mark == run) {
      Some(at) => {
        raised.swap_remove(at);
      },
      None => marks.push(run),
    }
  }
  Ok(marks)
}

/// The label keys of a mark's operand ([`frontmatter_label_keys`]), and those of them only a picture's text prints
/// ([`PrintedLabel::outside_pictures`]): a request nothing answers is shown in the name (`insert::settle_name_marks`),
/// but not one a picture prints — the picture is no part of the name, and its text alone is
/// no mark (the TikZ ORCID icon's "iD" in `$^{1,\href{…}{\orcidicon}}$`, review rev92b_r3 S1), while it may answer a
/// label still (a circled `a`'s `a`, `\inst{\circled{1}}`'s 1).
pub(in crate::base_utilities) fn frontmatter_label_request(
  operand: &Tokens,
  prefix: &str,
) -> Result<(Vec<String>, Vec<String>)> {
  let keys = |printed: &str| printed_label_keys(printed, prefix);
  Ok(match printed_label(operand)? {
    Some(printed) => {
      let all = keys(&printed.text);
      let outside = keys(&printed.outside_pictures);
      let pictured = all
        .iter()
        .filter(|key| !outside.contains(key))
        .cloned()
        .collect();
      (all, pictured)
    },
    None => (
      clean_frontmatter_labels(&operand.to_string(), prefix),
      Vec::new(),
    ),
  })
}

/// The label keys a mark's printed text requests ([`frontmatter_label_request`]): its labels, each parted as the page
/// shows it ([`parted_printed_label`]).
pub(in crate::base_utilities) fn printed_label_keys(printed: &str, prefix: &str) -> Vec<String> {
  clean_frontmatter_labels(printed, prefix)
    .into_iter()
    .flat_map(parted_printed_label)
    .collect()
}

/// The affiliation keys a name's mark requests by its printed text: of each label, its parts ([`parted_printed_label`],
/// a one-run label whole) that open with a letter, a digit or a cross-reference's `\` — `1∗` and `†1` request 1, `1a` 1a,
/// `∇` none (2402.10256).
pub(in crate::base_utilities) fn requested_label_keys(printed: &str) -> Vec<String> {
  let opens_a_label = |key: &String| {
    let label = key.strip_prefix("affiliation:").unwrap_or(key);
    label.starts_with('\\') || label.chars().next().is_some_and(char::is_alphanumeric)
  };
  clean_frontmatter_labels(printed, "affiliation")
    .into_iter()
    .flat_map(|label| {
      let mut parts = parted_printed_label(label);
      // (a parted label's first key is the whole, which the page shows as its parts)
      if parts.len() > 1 {
        parts.remove(0);
      }
      parts.retain(opens_a_label);
      parts
    })
    .collect()
}

/// The label `\lx@sup@setlabel@affiliation` sets for a mark's `operand` (#919): the first of its `printed` text's labels,
/// else of its spelling's.
pub(in crate::base_utilities) fn set_label(
  operand: &Tokens,
  printed: Option<&PrintedLabel>,
) -> Option<String> {
  match printed {
    Some(printed) => clean_frontmatter_labels(&printed.text, "affiliation"),
    None => clean_frontmatter_labels(&operand.to_string(), "affiliation"),
  }
  .into_iter()
  .next()
}

/// A mark operand's printed text ([`printed_label`]), and the same with each pgf picture's text left out ([`label_ink`]:
/// a picture prints its text nodes, a label apart).
#[derive(Debug, Default)]
pub(in crate::base_utilities) struct PrintedLabel {
  /// What the operand prints.
  pub text:             String,
  /// What it prints outside its pictures, each picture a label separator.
  pub outside_pictures: String,
  /// What it prints where it stands, when asked for ([`printed_ink`]): outside its notes (`\lx@note…`, set at the
  /// page's foot).
  pub outside_notes:    Option<String>,
  /// How many notes the character being written stands in.
  notes:                usize,
}

impl PrintedLabel {
  /// Write `c`, inside a picture or not.
  fn push(&mut self, c: char, in_picture: bool) {
    self.text.push(c);
    if !in_picture {
      self.outside_pictures.push(c);
    }
    if self.notes == 0
      && let Some(outside) = self.outside_notes.as_mut()
    {
      outside.push(c);
    }
  }
}

/// A printed label read as the marks the page shows: a number or letters a symbol is glued to (`$^{\ICQD,\Phys\ast}$`
/// prints "1,4∗", 2412.09857) the whole, then each run apart (`4∗`, `4`, `∗`) — the number an affiliation's and the
/// symbol a note's —; a run of distinct symbols (`$^{\clubsuit\heartsuit}$` prints "♣♡", 1811.10830's spelled shape)
/// each symbol too (a doubled `∗∗` stays one), as the spelled run of symbol commands is (`SYMBOL_COMMAND_RUN`,
/// [`clean_frontmatter_labels`]); any other label as it is. A combining mark is part of the character before it
/// (`x̄`, `\={x}`'s, is one letter: no `x` and no mark of its own, review rev92b_r2 B1). Printed text alone (review
/// rev92b_r1 S2): a mark's spelling is parted by [`clean_frontmatter_labels`] only.
fn parted_printed_label(label: String) -> Vec<String> {
  let (prefix, bare) = match label.split_once(':') {
    Some((prefix, bare)) => (s!("{prefix}:"), bare.to_string()),
    None => (String::new(), label.clone()),
  };
  // (each run a kind — symbol or not — and its characters, a combining mark kept with the one before it)
  let mut runs: Vec<(bool, Vec<String>)> = Vec::new();
  for c in bare.chars() {
    if is_combining_mark(c) {
      match runs.last_mut().and_then(|(_, run)| run.last_mut()) {
        Some(character) => {
          character.push(c);
          continue;
        },
        None => return vec![label],
      }
    }
    let symbol = if c.is_alphanumeric() {
      false
    } else if is_printed_symbol(c) {
      true
    } else {
      return vec![label];
    };
    match runs.last_mut() {
      Some((kind, run)) if *kind == symbol => run.push(c.to_string()),
      _ => runs.push((symbol, vec![c.to_string()])),
    }
  }
  let mut parts: Vec<String> = Vec::new();
  for (symbol, run) in &runs {
    if runs.len() > 1 {
      parts.push(run.concat());
    }
    if *symbol && run.iter().any(|c| *c != run[0]) {
      parts.extend(run.iter().cloned());
    }
  }
  if parts.is_empty() {
    return vec![label];
  }
  std::iter::once(label)
    .chain(parts.into_iter().map(|part| s!("{prefix}{part}")))
    .collect()
}

/// Whether a printed character is a symbol a mark may be: a star, or a character no letter, digit, space, ASCII
/// punctuation, format character ([`is_format_char`]) or combining mark ([`is_combining_mark`], never a symbol on its
/// own: it is part of the character before it) — `†`, `⋆`, `♣` (`parted_printed_label`, `insert::unanswered_mark_text`).
pub(in crate::base_utilities) fn is_printed_symbol(c: char) -> bool {
  c == '*'
    || (!c.is_ascii()
      && !c.is_alphanumeric()
      && !c.is_whitespace()
      && !is_format_char(c)
      && !is_combining_mark(c))
}

/// The printed text of a frontmatter mark's operand that holds a command (a macro, a symbol, a font switch, math):
/// digested in a group, read as the page shows it ([`label_ink`]: its characters, a cross-reference as its key
/// `\ref{key}`, spacing a comma between labels); `None` — the operand's spelling, Perl's ToString, read instead — for
/// an operand of characters alone, one holding a note (`\inst{3\footnotemark[1]}`: the note is no label, and digesting
/// it here would queue it twice), one whose digestion errs or prints nothing. The speculative run's diagnostics are
/// discarded, an erring operand's error too (aa's `\inst{\undefinedmark}`: 0 errors, pdflatex's `! Undefined control
/// sequence`; Perl, which only stringifies the operand, reports none either — OXIDIZED_DESIGN_DIVERGENCES #919's
/// residuals). Inside an open assignment journal (a refused setter's replay, a title page's speculative run, the
/// observer's rehearsal: journals do not nest, `begin_assignment_journal`) no run opens and the spelling is read (#919's
/// residuals).
pub(in crate::base_utilities) fn printed_label(operand: &Tokens) -> Result<Option<PrintedLabel>> {
  let tokens = operand.unlist_ref();
  let plain = |t: &Token| {
    matches!(
      t.get_catcode(),
      Catcode::LETTER | Catcode::OTHER | Catcode::SPACE | Catcode::BEGIN | Catcode::END
    )
  };
  if tokens.iter().all(plain) || split_mark_notes(tokens).is_some() {
    return Ok(None);
  }
  if reading_label() {
    return Ok(None);
  }
  READING_LABEL.with(|r| r.set(true));
  let printed = speculative_label_ink(Tokens::new(tokens.to_vec()), PrintedLabel::default());
  READING_LABEL.with(|r| r.set(false));
  let printed = printed?;
  DebugFeature!(
    "frontmatter",
    "FRONT printed label {:?} of {}",
    printed,
    operand
  );
  Ok(
    printed
      .map(|p| PrintedLabel {
        text: p.text.trim().to_string(),
        outside_pictures: p.outside_pictures.trim().to_string(),
        ..PrintedLabel::default()
      })
      .filter(|p| !p.text.is_empty()),
  )
}

/// Whether `ink` prints a letter or a digit outside a picture (an author's ORCID link printing the name or the iD, not an
/// icon: the frontmatter's `\lx@author@href`), read as [`printed_label`] reads a label's operand — plain characters as written,
/// anything else digested in a speculative run of its own whose text nodes inside a pgf/TikZ picture do not count (the
/// `\orcidicon` template's "ID"); `None` when it cannot be read (an open journal, an operand that errs) or while a label
/// is read.
pub(in crate::base_utilities) fn ink_prints_text(ink: &Tokens) -> Result<Option<bool>> {
  let tokens = ink.unlist_ref();
  if tokens.iter().all(|t| {
    matches!(
      t.get_catcode(),
      Catcode::LETTER | Catcode::OTHER | Catcode::SPACE | Catcode::BEGIN | Catcode::END
    )
  }) {
    return Ok(Some(tokens.iter().any(|t| {
      t.get_catcode() == Catcode::LETTER || t.with_str(|s| s.chars().any(char::is_alphanumeric))
    })));
  }
  Ok(printed_ink(ink)?.map(|ink| ink.outside_pictures.chars().any(char::is_alphanumeric)))
}

/// `ink` digested in a speculative run of its own as [`ink_prints_text`] reads it (spacing a comma); `None` when it cannot
/// be read or while a label is read.
pub(in crate::base_utilities) fn printed_ink(ink: &Tokens) -> Result<Option<PrintedLabel>> {
  if reading_label() {
    return Ok(None);
  }
  READING_LABEL.with(|r| r.set(true));
  let printed = speculative_label_ink(ink.clone(), PrintedLabel {
    outside_notes: Some(String::new()),
    ..PrintedLabel::default()
  });
  READING_LABEL.with(|r| r.set(false));
  printed
}

thread_local! {
  /// While a label's operand is digested ([`printed_label`]): a frontmatter mark inside it (`\inst{\inst{1}}`) requests
  /// and sets nothing ([`reading_label`]).
  static READING_LABEL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a label's operand is being digested ([`printed_label`]): the frontmatter label primitives run inside it
/// leave the entry being digested as it is.
pub(in crate::base_utilities) fn reading_label() -> bool {
  READING_LABEL.with(std::cell::Cell::get)
}

/// The printed text of `tokens` digested in a speculative run of their own (in a group, in a reading context of their
/// own, as sect05.rs `title_page_probe_run` runs a title page): nothing of it stays — its assignments undone, its
/// diagnostics discarded, an argument read past its end (`\altaffilmark` handed `\let`) reading nothing of the
/// document's. `None` when no journal opens, the run is not undone, or it raised an error (a resource Fatal, or one
/// that could not be undone, propagates: Fatal stays Fatal). `ink` is where it is written (what it asks for).
fn speculative_label_ink(tokens: Tokens, ink: PrintedLabel) -> Result<Option<PrintedLabel>> {
  let run = digest_speculatively(tokens, |digested| {
    let mut printed = ink;
    label_ink(digested, &mut printed, false);
    printed
  })?;
  Ok(
    run
      .filter(|run| run.undone && run.errors == 0)
      .and_then(|run| run.read),
  )
}

/// The text a digested label operand prints ([`printed_label`]): its boxes' characters, through lists and the arguments
/// a whatsit shows ([`shown_arguments`]); a cross-reference (`\ref`, its key resolved in post: it prints nothing yet)
/// written `\ref{key}`, as [`clean_frontmatter_labels`] reads a key. Spacing parts two labels as a comma does — any
/// white space in a box's text, and every item [`is_spacing_item`] reads as spacing, the reader 92e's [`first_ink`] uses
/// (`$^{1\,2}$`'s math glue, a box of a space; `\!`'s zero-width-space box; `\:`, `\>`, `\ `, `\hspace`, `\kern`,
/// `\mskip`): `$^{1\,2}$` is the labels 1 and 2 (2403.08629, 2601.02539, 1704.04058's `$^{* \, \dagger}$`; review
/// rev92b_r1 B1: one label `1_2`, nothing answered it, and the mark was lost). A format character prints no label, a
/// combining mark is part of the character before it ([`keeps_label_char`]: `\={x}`'s `x̄`), and a pgf/TikZ picture
/// prints only its text nodes ([`picture_text`]: a circled `a`'s `a`, never an SVG path's data), a label apart.
fn label_ink(d: &Digested, out: &mut PrintedLabel, in_picture: bool) {
  if is_spacing_item(d) {
    out.push(',', in_picture);
    return;
  }
  match d.data() {
    DigestedData::TBox(b) => {
      if let Ok(text) = b.borrow().get_string() {
        for c in text.chars() {
          if c.is_whitespace() {
            out.push(',', in_picture);
          } else if keeps_label_char(c, out.text.chars().next_back()) {
            out.push(c, in_picture);
          }
        }
      }
    },
    DigestedData::List(l) => {
      for child in l.borrow().boxes.iter() {
        label_ink(child, out, in_picture);
      }
    },
    DigestedData::Whatsit(w) => {
      let w = w.borrow();
      let cs = w.get_definition().get_cs_name().into_owned();
      if matches!(
        cs.trim_end(),
        "\\ref" | "\\autoref" | "\\eqref" | "\\lx@cref"
      ) {
        if let Some(key) = w.get_args().iter().rev().flatten().next() {
          for c in s!(",\\ref{{{}}},", key.to_string().trim()).chars() {
            out.push(c, in_picture);
          }
        }
        return;
      }
      // (a pgf picture prints only its text nodes, a label apart: 2605.02769's TikZ ORCID logo none, a circled `a` its
      // `a`; what it prints is kept apart, `PrintedLabel::outside_pictures`)
      if let Some(text) = picture_text(&w) {
        out.push(',', in_picture);
        for node in &text {
          label_ink(node, out, true);
        }
        out.push(',', in_picture);
        return;
      }
      let start = out.text.len();
      // (the note constructors by name: a prefix also matched `\lx@notextattachfile`; revP23e)
      let note = matches!(
        cs.as_str(),
        "\\lx@note" | "\\lx@note@live" | "\\lx@notemark" | "\\lx@notetext" | "\\lx@notetext@live"
      );
      out.notes += usize::from(note);
      for a in &printed_properties(&w) {
        label_ink(a, out, in_picture);
      }
      for (arg, shown) in w.get_args().iter().zip(shown_arguments(&w)) {
        if shown && let Some(arg) = arg {
          label_ink(arg, out, in_picture);
        }
      }
      if let Ok(Some(body)) = w.get_body() {
        label_ink(&body, out, in_picture);
      }
      if out.text.len() == start
        && let Some(glyph) = printed_own_text(&w)
      {
        for c in glyph.chars() {
          if keeps_label_char(c, out.text.chars().next_back()) {
            out.push(c, in_picture);
          }
        }
      }
      // (a math accent prints its glyph on its base: `$^{\bar{\dag}}$` is `†̄`, no `\dag` — review rev92b_r4 S2)
      for c in accent_combining_form(&w).unwrap_or_default().chars() {
        if keeps_label_char(c, out.text.chars().next_back()) {
          out.push(c, in_picture);
        }
      }
      out.notes -= usize::from(note);
    },
    _ => {},
  }
}

/// A name mark's labels with a number range spelled out: `1-4` requests 1, 2, 3 and 4 (`Bauer$^{1-4}$`, 2012.15817 —
/// read as its ends, the 2 and 3 entries were not hers), and so does the en-dash `--` spells before its ligature
/// (`$^{1\text{--}5}$`, 2507.06232). A falling range, or one of more than 50 numbers, stays as written. The one reading
/// of a range, the frontmatter observer's (`resolver::labels`) and the kernel's labels' ([`clean_frontmatter_labels`]:
/// the names' requests, the frontmatter API's Cut, `relocate_annotations`; batch 99a, OXIDIZED_DESIGN_DIVERGENCES #954).
pub(in crate::base_utilities) fn spelled_ranges(labels: Vec<String>) -> Vec<String> {
  const DASHES: [char; 3] = ['-', '\u{2013}', '\u{2212}'];
  labels
    .into_iter()
    .flat_map(|label| {
      let range = label.split_once(DASHES).and_then(|(a, b)| {
        Some((
          a.trim().parse::<u32>().ok()?,
          b.trim_start_matches(DASHES).trim().parse::<u32>().ok()?,
        ))
      });
      match range {
        Some((a, b)) if a < b && b - a <= 50 => (a..=b).map(|n| n.to_string()).collect(),
        _ => vec![label],
      }
    })
    .collect()
}

/// The asterisk forms a mark may print or be written in: ASCII `*`, the math asterisk `∗` (U+2217, what `$^*$` and
/// `$^\ast$` print), the low asterisk `⁎` (U+204E), the heavy asterisk `✱` (U+2731) and the full-width `＊` (U+FF0A).
pub(in crate::base_utilities) const ASTERISK_FORMS: [char; 5] =
  ['*', '\u{2217}', '\u{204E}', '\u{2731}', '\u{FF0A}'];

/// The one key of an asterisk mark, however it is written or printed: every form of [`ASTERISK_FORMS`], and a label
/// spelled `\ast` or `\textasteriskcentered`, all read `*` — "all asterisks are the same key, they are visually
/// identical to readers" (user ruling 2026-11-02, FIDELITY_CHARTER §4). The key [`clean_frontmatter_labels`] gives both
/// sides of a match, the mark a name requests and the label a line sets (review rev100a B1: a legend `$^\ast$Deceased`
/// under `Ann Able$^{1,*}$` keyed `∗` against the name's `*`, so no name seemed to request it and the line was in doubt,
/// the class's text). The readers of printed glyphs (the frontmatter observer writer's shown marks) read them by it too.
pub(in crate::base_utilities) fn one_asterisk(text: &str) -> String {
  match text {
    "\\ast" | "\\textasteriskcentered" => "*".to_string(),
    _ => text
      .chars()
      .map(|c| if ASTERISK_FORMS.contains(&c) { '*' } else { c })
      .collect(),
  }
}

/// Whether a mark's `operand` prints an asterisk other than the text `*` (`∗`, `✱`, …: [`ASTERISK_FORMS`]), which
/// [`one_asterisk`] keys `*` too: the form an unanswered request shows on the name (`\lx@sup@request@affiliation`).
pub(in crate::base_utilities) fn prints_another_asterisk(operand: &Tokens) -> Result<bool> {
  Ok(printed_label(operand)?.is_some_and(|printed| {
    printed
      .text
      .chars()
      .any(|c| c != '*' && ASTERISK_FORMS.contains(&c))
  }))
}

/// Perl: cleanFrontmatterLabels($labels, $prefix). Rust also parts the labels at the spacing ([`SPACING_IN_LABEL`]), on
/// both sides of the match: the mark an author requests and the one an affiliation sets (OXIDIZED_DESIGN #52(o)); and
/// keys an asterisk one way, written or printed ([`one_asterisk`]).
pub(in crate::base_utilities) fn clean_frontmatter_labels(
  labels: &str,
  prefix: &str,
) -> Vec<String> {
  let labels = FONT_SWITCH.replace_all(labels, "$1");
  // (Perl's `s/\\rm//g`, Base_Utility.pool.ltxml:365, which strips `\rm` glued to the label it switches, too: the
  // operand `{\rm a,b}` reads "\rma,b", where the tokenizer skipped the space after `\rm` — `$^{\rm a,b}$` requested
  // "\rma" and "b", so no `${\rm ^a}$` line answered the first, 0905.3658)
  let labels = labels.replace("\\rm", "");
  let labels = SPACING_IN_LABEL.replace_all(&labels, ",$1");
  let mut cleaned = Vec::new();
  let mut pieces: Vec<&str> = labels.split(',').collect();
  // Perl split drops trailing empty fields
  while pieces.last().is_some_and(|p| p.is_empty()) {
    pieces.pop();
  }
  // (a run of distinct symbol commands is a label each, as `$^{1,2}$` is two: `$^{\spadesuit\heartsuit}$` under
  // `$^\spadesuit$Univ A \\ $^\heartsuit$Univ B`, 1811.10830)
  let pieces: Vec<&str> = pieces
    .into_iter()
    .flat_map(|piece| match SYMBOL_COMMAND_RUN.is_match(piece.trim()) {
      true => {
        let symbols: Vec<&str> = SYMBOL_COMMAND
          .find_iter(piece)
          .map(|m| m.as_str())
          .collect();
        // (the run whole first, then each symbol: a line labelled by the run — `$^{*\dag}$Project lead`, which
        // `\lx@sup@setlabel@affiliation` labels by its first label — is answered by a name carrying the whole run,
        // not every name carrying one of its symbols, 2602.19190; a name's run requests each symbol too,
        // 2606.15609's `$^{*\spadesuit}$`)
        if symbols.iter().skip(1).any(|symbol| *symbol != symbols[0]) {
          std::iter::once(piece).chain(symbols).collect()
        } else {
          vec![piece]
        }
      },
      false => vec![piece],
    })
    .collect();
  // (a number range is each number of it: `$^{1-4}$` requests 1, 2, 3 and 4, [`spelled_ranges`])
  let pieces = spelled_ranges(
    pieces
      .into_iter()
      .map(|piece| piece.trim().to_string())
      .collect(),
  );
  for label in pieces {
    let label = label.trim();
    // INTENTIONAL DIVERGENCE (OXIDIZED_DESIGN #34, KNOWN_PERL_ERRORS #31,
    // plan decisions log #5): Perl prefixes empty fields too, so a doubled
    // comma or empty keyval yields a contentless "prefix:" label that can
    // spuriously match another in relocate_annotations. Drop them.
    if label.is_empty() {
      continue;
    }
    let mut label = if let Some(inner) = label
      .strip_prefix("\\ref{")
      .and_then(|rest| rest.strip_suffix('}'))
      .filter(|inner| !inner.contains('}'))
    {
      let inner = inner.trim();
      if inner.is_empty() {
        continue; // \ref{} ⇒ contentless "LABEL:" — drop (same divergence)
      }
      s!("LABEL:{inner}")
    } else if !prefix.is_empty() {
      s!("{prefix}:{label}")
    } else {
      label.to_string()
    };
    label = SPACES_RE.replace_all(&label, "_").into_owned();
    label.retain(|c| !matches!(c, '{' | '}' | '(' | ')'));
    // (the asterisk keyed one way however it is written or printed: [`one_asterisk`])
    let label = match label.split_once(':') {
      Some((head, bare)) if head == prefix => s!("{head}:{}", one_asterisk(bare)),
      _ => one_asterisk(&label),
    };
    cleaned.push(label);
  }
  cleaned
}

/// Look for \lx@<tag>@<role>@name or \lx@<tag>@name
/// Perl: getFrontmatterName($name, $tag, $role).
///
/// Rust-only (OXIDIZED_DESIGN_DIVERGENCES #921; FIDELITY_CHARTER §4, user ruling 2026-10-30): a `name=` the call gives
/// is the label, and an EMPTY one (`name=`, `name={}`, or one that digests to nothing) is no label — the binding says
/// its class prints none (the kernel's title `\thanks`, a dedication, a report number set top right), and the role's
/// default does not stand in. Perl's `$name && scalar($name->unlist)` falls back to the default there. A call that
/// forwards an optional label (`\email[]{…}`, `name={#1}`) passes the role's default itself when none was given.
/// A default is its attribute form, as Perl's `setAttribute` makes it (Document.pm:1373-1380): a `\vspace` in it is
/// nothing, an `\hskip` its spaces, a `\par` a space; a name of only ASCII spaces prints no word and is no name
/// (OXIDIZED_DESIGN_DIVERGENCES #1170; 1607.06945, 1312.7183).
pub(in crate::base_utilities) fn get_frontmatter_name(
  name: Option<&String>,
  tag: &str,
  role: &str,
) -> Result<Option<String>> {
  let stag = tag.strip_prefix("ltx:").unwrap_or(tag);
  if let Some(name) = name {
    return Ok((!name.trim_ascii().is_empty()).then(|| name.clone()));
  }
  if !role.is_empty() {
    let cs = T_CS!(s!("\\lx@{stag}@{role}@name"));
    if lookup_definition(&cs)?.is_some() {
      let n = digest_text(Tokens!(cs))?.to_attribute();
      // A defined-but-empty per-role default (e.g. `\lx@contact@orcid@name`,
      // emptied because the iD glyph self-identifies) means NO label — return
      // None rather than an empty `ltx:contact_name`, and do not fall back to
      // the generic default. General, not role-special.
      return Ok((!n.trim_ascii().is_empty()).then_some(n));
    }
  }
  let cs = T_CS!(s!("\\lx@{stag}@name"));
  if lookup_definition(&cs)?.is_some() {
    let n = digest_text(Tokens!(cs))?.to_attribute();
    if !n.trim_ascii().is_empty() {
      return Ok(Some(n));
    }
  }
  Ok(None)
}

/// The e-mail contact's default label, [`get_frontmatter_name`]`(None, "ltx:contact", "email")`, digested the first time
/// a step after the frontmatter is placed labels a contact with it, as Perl digests a name only for an entry it adds
/// (Base_Utility.pool.ltxml:408). A document with no such contact never digests it (lineno.tex:20, ulineno.tex:33
/// `\def~{\verb~}`; the label itself no longer reads `~`, OXIDIZED_DESIGN_DIVERGENCES #1136).
#[derive(Default)]
pub(in crate::base_utilities) struct DefaultEmailName(Option<Option<String>>);

impl DefaultEmailName {
  pub(in crate::base_utilities) fn get(&mut self) -> Result<Option<String>> {
    if self.0.is_none() {
      self.0 = Some(get_frontmatter_name(None, "ltx:contact", "email")?);
    }
    Ok(self.0.clone().flatten())
  }
}

/// Whether the entry being made is LATE ([`LATE_ENTRY`]): set after `\maketitle` placed the frontmatter, queued after
/// `\lx@frontmatterhere`'s flush or digested in place after it.
pub(in crate::base_utilities) fn frontmatter_entry_is_late() -> bool {
  if lookup_bool("lx_frontmatter_flushing") {
    lookup_bool("lx_frontmatter_entry_late")
  } else {
    lookup_bool("lx_frontmatter_here_digested")
  }
}

/// Push an entry to frontmatter{tag}, returning its index
/// (Perl holds a direct entry ref instead). An entry set after `\maketitle` placed the frontmatter — queued after
/// `\lx@frontmatterhere`'s flush, or digested in place after it (`{abstract}`) — is LATE ([`LATE_ENTRY`]): its element
/// is the one a late abstract's placement may move (`place_abstract_after_cover`, OXIDIZED_DESIGN_DIVERGENCES #903).
pub(in crate::base_utilities) fn frontmatter_push(tag: &str, mut entry: TagData) -> usize {
  if frontmatter_entry_is_late() {
    entry
      .attr
      .insert(LATE_ENTRY.to_string(), "true".to_string());
    // (a late abstract carries its command's marker ordinal: [`LATE_MARK_ORDINAL`])
    if tag == "ltx:abstract" {
      let ordinal = if lookup_bool("lx_frontmatter_flushing") {
        lookup_string("lx_frontmatter_entry_mark")
      } else {
        take_late_mark()
      };
      if !ordinal.is_empty() {
        entry.attr.insert(LATE_MARK_ORDINAL.to_string(), ordinal);
      }
    }
  }
  // (handed on from a raw class's store, [`TITLE_PAGE_ENTRY`]: queued from it, or set from it in place)
  let from = if lookup_bool("lx_frontmatter_flushing") {
    lookup_string("lx_frontmatter_entry_from")
  } else {
    lookup_string(crate::frontmatter_stores::STORE_ENTRY_FROM)
  };
  if !from.is_empty() {
    entry.attr.insert(TITLE_PAGE_ENTRY.to_string(), from);
  }
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt {
      let list = frnt.entry(tag.to_string()).or_default();
      list.push(entry);
      list.len() - 1
    } else {
      0
    }
  })
}

/// Remove the entry at (tag, index) of frontmatter{tag}.
pub(in crate::base_utilities) fn frontmatter_remove(tag: &str, index: usize) {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(list) = frnt.get_mut(tag)
      && index < list.len()
    {
      list.remove(index);
    }
  });
}

/// Whether the frontmatter has an author creator, queued or digested: one a contact can annotate (a raw file's in-place
/// contact setter is the API's only then, `frontmatter_stores.rs` `\lx@class@contact`).
pub fn has_author_creators() -> bool { queued_author_count() > 0 || digested_author_count() > 0 }

/// Whether a creator entry — an author, or the pending stub of an annotation of one — is being digested: its first
/// content is still its `PlaceKeeper`, the annotations an `annotate=` contact inside it attached pushed after it (a
/// second `\affil` inside one `\author{…}`, 1805.12376's ci2018 shape, must read as the first did).
pub fn creator_entry_in_progress() -> bool {
  with_value("frontmatter", |v| match v {
    Some(Stored::HashTagData(frnt)) => frnt.get("ltx:creator").is_some_and(|list| {
      list
        .iter()
        .any(|e| matches!(e.content.first(), Some(TagContent::PlaceKeeper)))
    }),
    _ => false,
  })
}

/// Whether a creator's own content is being digested — its name, not an annotation digested inside it (a note, a
/// contact), whose pending stub is then the creator entry in progress ([`creator_entry_in_progress`]).
pub fn creator_name_in_progress() -> bool {
  with_value("frontmatter", |v| match v {
    Some(Stored::HashTagData(frnt)) => frnt
      .get("ltx:creator")
      .and_then(|list| {
        list
          .iter()
          .rev()
          .find(|e| matches!(e.content.first(), Some(TagContent::PlaceKeeper)))
      })
      .is_some_and(|e| e.attr.get("role").map(String::as_str) != Some("pending")),
    _ => false,
  })
}

/// Whether the author creators were placed — digested by a `\maketitle` or a frontmatter environment, not the fallback's
/// provisional flush (`note_digested_frontmatter`) — and no frontmatter entry is being digested now (a contact command
/// inside the author's own content runs while its creator digests).
pub fn author_creators_placed() -> bool {
  frontmatter_seal_key("ltx:creator", None, "author", false)
    .is_some_and(|key| lookup_mapping_int("frontmatter_digested", &key) >= FINAL_SEAL)
    && !frontmatter_entry_in_progress()
}

/// How many author creators stand, digested or queued (their `author:N` positions, `queued_author_positions`: a
/// whole-list entry one a name): the role number (`author:N`, `num_ltx:creator`) the next one will be given is one more.
pub fn author_creator_total() -> Result<usize> {
  Ok(queued_author_positions()? + usize::try_from(digested_author_count()).unwrap_or(0))
}

/// The queued author creators (their queue positions) whose names' marks request the label a mark's `operand` sets
/// (`queued_requesters`): what a rerouted setter's optional argument is read against (`frontmatter_stores.rs`
/// `optional_contact`: `\address[a]{…}` under `Ann$^a$` labels the address).
pub fn queued_authors_requesting(operand: &[Token]) -> Result<Vec<usize>> {
  queued_requesters(operand)
}

/// Whether a queued author's mark requests the affiliation label the plain `key` sets (`queued_label_requesters`): an
/// optional argument's key (frontmatter_stores.rs `optional_contact`), as [`digested_authors_requesting`] reads a flush.
pub fn queued_authors_requesting_key(key: &str) -> Result<bool> {
  match clean_frontmatter_labels(key, "affiliation")
    .into_iter()
    .next()
  {
    Some(label) => Ok(!queued_label_requesters(&label)?.is_empty()),
    None => Ok(false),
  }
}

/// Whether an author creator of the flush being digested printed a mark requesting the affiliation label `key`: the
/// labels the marks of the authors the flush took from the queue request (`flush_requested_marks`, `place.rs`
/// `digest_front_matter`) — what [`queued_authors_requesting`] reads before the flush takes the queue. A class's
/// in-place `\affil[1]{Univ A}` inside `\author{ANN ABLE\textsuperscript{1} and BOB BAKER\textsuperscript{2} …}` runs
/// while its authors digest, the queue already taken (review rev94a r6 a19, on 94b r3's
/// `\lx@class@contact@optional`); only this flush's authors, not an earlier flush's whose creators the frontmatter still
/// holds (review rev94a r7 SF3).
pub fn digested_authors_requesting(key: &str) -> bool {
  let labels = clean_frontmatter_labels(key, "affiliation");
  !labels.is_empty()
    && lookup_bool("lx_frontmatter_flushing")
    && flush_requested_marks()
      .iter()
      .any(|requested| labels.contains(requested))
}

/// The affiliation labels the marks of the authors the flush being digested took request, as `place.rs`
/// `digest_front_matter` records them ([`set_flush_requested_marks`]).
pub(in crate::base_utilities) fn flush_requested_marks() -> Vec<String> {
  lookup_string("lx_frontmatter_requested_marks")
    .split('\u{1}')
    .filter(|label| !label.is_empty())
    .map(String::from)
    .collect()
}

/// Records the labels [`flush_requested_marks`] reads, local to the flush's group.
pub(in crate::base_utilities) fn set_flush_requested_marks(labels: &[String]) {
  assign_value(
    "lx_frontmatter_requested_marks",
    Stored::String(pin(labels.join("\u{1}"))),
    Some(Scope::Local),
  );
}

/// Whether an author creator already digested — a `\maketitle` placed it — requests the affiliation label `key`: the
/// labels its printed marks request (`_annotations`), what [`digested_authors_requesting`] reads of a flush in progress,
/// read after it (frontmatter_stores.rs `displaced_in_doubt`, at `\maketitle`).
pub fn placed_authors_requesting(key: &str) -> bool {
  let labels = clean_frontmatter_labels(key, "affiliation");
  !labels.is_empty()
    && with_value("frontmatter", |v| match v {
      Some(Stored::HashTagData(frontmatter)) => {
        frontmatter.get("ltx:creator").is_some_and(|creators| {
          creators
            .iter()
            .filter(|c| c.attr.get("role").map(String::as_str) == Some("author"))
            .any(|c| {
              c.attr.get("_annotations").is_some_and(|requested| {
                requested.split(',').any(|r| labels.iter().any(|l| l == r))
              })
            })
        })
      },
      _ => false,
    })
}

/// Whether an author's name shows a mark — a queued author's, or one of the flush being digested
/// ([`digested_authors_requesting`]'s): what a contact's leading mark is read against (`frontmatter_stores.rs`
/// `leads_with_unrequested_mark`) — with none, the marks the names print are not read.
pub fn authors_show_marks() -> Result<bool> {
  Ok(
    queued_authors_marked()?
      || with_value("frontmatter", |v| match v {
        Some(Stored::HashTagData(frontmatter)) => {
          frontmatter.get("ltx:creator").is_some_and(|creators| {
            creators
              .iter()
              .filter(|c| c.attr.get("role").map(String::as_str) == Some("author"))
              .any(|c| c.attr.contains_key(REQUESTED))
          })
        },
        _ => false,
      }),
  )
}

/// The affiliation label a contact line's leading mark `operand` sets, keyed by its printed text as
/// `\lx@sup@setlabel@affiliation` keys a marked line's first mark (author_macros.rs; OXIDIZED_DESIGN_DIVERGENCES #919):
/// what a displaced or run-in setter's labelled line is given as its `label=` (frontmatter_stores.rs
/// `contact_line_call`).
pub fn line_mark_label(operand: &Tokens) -> Result<Option<String>> {
  Ok(line_mark(operand)?.map(|(label, _)| label))
}

/// [`line_mark_label`], and the mark's glyph as the line prints it: the label's key, but the asterisk form the operand
/// prints (`$^\ast$`'s `∗`, a `✱`), which the key reads `*` (`one_asterisk`) — a legend's note shows the mark its line
/// prints (frontmatter_stores.rs `contact_line_call`'s `mark=`).
pub fn line_mark(operand: &Tokens) -> Result<Option<(String, String)>> {
  let printed = printed_label(operand)?;
  let label = match &printed {
    Some(printed) => clean_frontmatter_labels(&printed.text, "affiliation"),
    None => clean_frontmatter_labels(&operand.to_string(), "affiliation"),
  }
  .into_iter()
  .next();
  Ok(label.map(|label| {
    let key = label.strip_prefix("affiliation:").unwrap_or(&label);
    let glyph = match &printed {
      Some(printed) if key == "*" => printed
        .text
        .chars()
        .find(|c| ASTERISK_FORMS.contains(c))
        .map_or_else(|| key.to_string(), String::from),
      _ => key.to_string(),
    };
    (label, glyph)
  }))
}

/// Whether a name requests the affiliation label `label` (`affiliation:<key>`): a queued author's mark, read as
/// `\lx@sup@request@affiliation` reads it (by its printed text, `frontmatter_label_keys`), or an author of the flush
/// being digested or one a `\maketitle` placed ([`digested_authors_requesting`], [`placed_authors_requesting`]).
pub fn names_request_label(label: &str) -> Result<bool> {
  let Some(key) = label.strip_prefix("affiliation:") else {
    return Ok(false);
  };
  Ok(
    !queued_label_requesters(label)?.is_empty()
      || digested_authors_requesting(key)
      || placed_authors_requesting(key),
  )
}

/// The note kind of a contact line led by a footnote-symbol mark (`operand`, `is_symbol_mark`: `$^*$`, `$^\dagger$`; or
/// one whose printed `glyph`, `line_mark`'s, is a footnote symbol: `\textsuperscript{\textasteriskcentered}`) whose text
/// is a legend — correspondence, a contribution, an author deceased, an address change (`classify_thanks`)
/// —: a note of the names carrying the symbol, not their affiliation, as the frontmatter observer writes it
/// (`show_legend_mark`), so a labelled line keeps the kind it had when the observer re-parted the names (2602.03759,
/// 2604.08878, 2607.12158; review rev99b B1's legend, 2609.15125; `$^\dagger$Deceased`, an annotation on the author of the
/// same kind as "Corresponding author", FIDELITY_CHARTER §4, review rev99b2 q4e). `None` for any other line
/// (frontmatter_stores.rs `contact_line_call`).
pub fn legend_note_kind(
  operand: &[Token],
  glyph: Option<&str>,
  line: &Tokens,
) -> Option<&'static str> {
  // (the symbol read by what the operand prints too, `glyph` — `line_mark`'s, as the doubt test reads a mark: a text-mode
  // `\textsuperscript{\textasteriskcentered}` or `\textsuperscript{\textdagger}` prints the footnote symbol the math
  // `\ast`, `\dagger` do, review rev100a S1's one reader)
  let printed_symbol =
    || glyph.is_some_and(|glyph| is_footnote_symbol_operand(&ExplodeText!(glyph)));
  if !is_symbol_mark(operand) && !printed_symbol() {
    return None;
  }
  // (a project role or the work's circumstances read in an institution's name — `$^\dagger$Project Lead Institute,
  // Univ D`, `$^\ddagger$Core Contributor Network, Paris` — is no contribution: `classify_thanks`'s gate, review rev103c
  // S1)
  match classify_thanks(line.clone().untex_string().as_ref()) {
    kind @ ("correspondence" | "contribution" | "address") => Some(kind),
    // (an institution named with the word is an affiliation, `$^\dagger$Department of Deceased Estates, Univ C`, unless
    // the word opens the text, `$^\dagger$Deceased 3 March 2021; formerly at Univ C`: `opens_with_deceased`, as the
    // frontmatter observer reads it, `is_legend_text` — review rev100a S2)
    "deceased"
      if opens_with_deceased(&visible_name_text(line.unlist_ref()))
        || !reads_as_affiliation(line) =>
    {
      Some("deceased")
    },
    _ => None,
  }
}

/// Whether the printed `text` of an address is a legend of a mark some queued name carries
/// (`\address[1]{\orgdiv{** The authors contributed equally}}`, 2011.00446): those authors' note, no address.
pub fn legend_of_a_carried_mark(text: &Tokens) -> Result<bool> {
  let printed = mark_spelling_printed(text.clone().untex_string().as_ref());
  let line = printed.trim_start();
  let words = line.trim_start_matches(is_printed_symbol);
  let marks = printed_label_pieces(&Tokens::new(ExplodeText!(
    &line[..line.len() - words.len()]
  )))?;
  let [mark] = &marks[..] else {
    return Ok(false);
  };
  // (an address may open so, `*Corresponding author: Department of Math, University A`)
  let words = Tokens::new(ExplodeText!(words));
  Ok(
    legend_note_kind(&ExplodeText!(mark), None, &words).is_some()
      && !reads_as_affiliation(&words)
      && queued_names()?.iter().any(|name| name.marks.contains(mark)),
  )
}

/// Whether a contact line's leading mark `operand` prints a mark, read by its printed text as the line's label is
/// ([`line_mark`]'s reading, [`printed_label`]): a letter, a digit or any other character (`$^{a}$`, `\inst{3}`,
/// `$^*$`, `$^{+}$`), or whatever a command prints (`$^\dagger$`, `$^\bigstar$`, `$^\natural$`, `$^\flat$`, the suits —
/// affiliation labels as digits are, 2601.05633 —, `\textsuperscript{\textdagger}`) — not spacing alone, nor a command
/// printing nothing. Where no printed text is read (inside an open assignment journal, a digestion that erred) its
/// spelling is: a footnote symbol (`is_symbol_mark`) or a character. For the readers outside the
/// author blocks that ask whether a contact line leads with a mark (frontmatter_stores.rs `leads_with_unrequested_mark`,
/// `displaced_in_doubt`: review rev99b2 F2, where `\dagger` was read as no mark; review rev100a S1, where `\bigstar`,
/// `\natural`, `\flat`, the suits and `\textdagger` were, so `\affil{$^\bigstar$Deceased}` no name requests went to every
/// author of the run).
pub(crate) fn prints_a_mark(operand: &[Token]) -> Result<bool> {
  let character = |t: &Token| matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER);
  let plain = operand.iter().all(|t| {
    character(t)
      || matches!(
        t.get_catcode(),
        Catcode::SPACE | Catcode::BEGIN | Catcode::END
      )
  });
  if plain {
    return Ok(operand.iter().any(character));
  }
  Ok(
    printed_label(&Tokens::new(operand.to_vec()))?.is_some()
      || is_symbol_mark(operand)
      || operand.iter().any(character),
  )
}

/// The cap a contact of `role` placed by its run (`annotate=run:N`) needs when a labelled contact of the role stands in
/// that run: the kernel's run reaches every author since the last contact it attached — a labelled one waits for its
/// label and ends no run —, which gave a later unlabelled line every author since the run's start (2608.19687's
/// `\affil{$^10$…}`, its `$^10$` no mark a line reader reads, after the labelled `\affil{$^8$…}` and `\affil{$^9$…}`: every
/// author since line 2); the line's own run is the authors queued since the contact of the role before them. `None`
/// when no labelled contact stands in the run (the kernel's run is that).
pub fn run_cap_past_labels(role: &str) -> Option<usize> {
  with_value("frontmatter_raw", |v| match v {
    Some(Stored::FrontmatterRaw(queue)) => {
      let (mut seen_author, mut cap, mut capped, mut labelled) = (false, 0usize, false, false);
      for entry in queue.iter().rev() {
        let entry_role = entry.1.get("role").map(String::as_str);
        if entry.0 == "ltx:creator" && entry_role == Some("author") {
          seen_author = true;
          if !capped {
            cap += 1;
          }
        } else if entry.0 == "ltx:contact" && entry_role == Some(role) {
          let labelled_contact = entry.1.contains_key("label");
          labelled |= labelled_contact;
          if seen_author {
            // (the contact before this line's authors ends its own run; an unlabelled one ends the kernel's)
            capped = true;
            if !labelled_contact {
              break;
            }
          }
        }
      }
      (labelled && cap >= 1).then_some(cap)
    },
    _ => None,
  })
}

/// The author creators queued and not yet digested.
pub(in crate::base_utilities) fn queued_author_count() -> usize {
  with_value("frontmatter_raw", |v| match v {
    Some(Stored::FrontmatterRaw(queue)) => queue
      .iter()
      .filter(|entry| {
        entry.0 == "ltx:creator" && entry.1.get("role").map(String::as_str) == Some("author")
      })
      .count(),
    _ => 0,
  })
}

/// Drop the author creators an earlier flush digested, with the pending annotation
/// stubs of that batch, and restart the counts the next batch is numbered and labelled
/// by (`num_ltx:creator{author}`; every `num_ltx:contact` role, which `labelseq=author`
/// numbers its affiliations and emails by). Whether there was any to drop.
pub(in crate::base_utilities) fn supersede_digested_authors() -> bool {
  let superseded = with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(list) = frnt.get_mut("ltx:creator")
    {
      let before = list.len();
      list.retain(|e| {
        !matches!(
          e.attr.get("role").map(String::as_str),
          Some("author" | "pending")
        )
      });
      list.len() < before
    } else {
      false
    }
  });
  if !superseded {
    return false;
  }
  assign_mapping("num_ltx:creator", "author", Some(Stored::Int(0)));
  let contact_roles = with_mapping_keys("num_ltx:contact", |keys| {
    keys.into_iter().map(to_string).collect::<Vec<_>>()
  });
  for role in contact_roles {
    assign_mapping("num_ltx:contact", &role, Some(Stored::Int(0)));
  }
  true
}

/// Whether a frontmatter entry's options ask it to `accumulate` (any value but `false`), the key taken out of them so it
/// is no attribute.
pub(in crate::base_utilities) fn takes_accumulate(options: &mut TagAttrs) -> bool {
  options
    .remove("accumulate")
    .is_some_and(|value| value.trim() != "false")
}

/// Seal the frontmatter digested so far: called where the document body begins — a sectioning unit
/// (`\@@numbered@section`, `\@@unnumbered@section`, digested after `\lx@startsection@hook`'s flush) or a
/// `thebibliography`. A replaceable entry (a title, date, abstract, keywords) or the author list digested before then is
/// the paper's; a later one under the same name is a supplement's, which `\lx@add@frontmatter@now` drops (with the
/// annotations its flush attaches to it) and `\lx@add@frontmatter@until` keeps in place as body text (user ruling
/// 2026-10-09: keep the main paper's frontmatter, as page 1 of the PDF; OXIDIZED_DESIGN_DIVERGENCES #154). Only what was
/// digested is sealed: a starred section before the first `\maketitle` seals nothing it did not flush (2412.04315,
/// 2609.05314), and what the fallback flushed there (a preamble `\title`) only provisionally — a later `\maketitle` still
/// replaces it, as the PDF prints only that one; nothing is sealed while a frontmatter entry is still being digested (a
/// `\section{Keywords:}` inside an abstract, 2401.13568).
/// Witnesses 2301.10468, 2401.11672, 2503.07022 (imsart supplement frontmatter), 2405.10566, 2503.16707, 2510.20036.
pub fn seal_digested_frontmatter() {
  // (nor a sectioning command a replayed class setter's body typesets: `replay_class_setter`, sect05.rs)
  if frontmatter_entry_in_progress() || lookup_bool("lx_replaying_class_setter") {
    return;
  }
  let keys = with_mapping_keys("frontmatter_digested", |keys| {
    keys.into_iter().map(to_string).collect::<Vec<_>>()
  });
  for key in keys {
    let level = lookup_mapping_int("frontmatter_digested", &key);
    if lookup_mapping_int("frontmatter_sealed", &key) < level {
      assign_mapping("frontmatter_sealed", &key, Some(Stored::Int(level)));
      // (the frontmatter's commands are behind: the title-page check stops watching the document's calls, which cost
      // every macro call of the body, `title_page_check::note_frontmatter_entry`)
      definition::origin::watch_document_calls(false);
      definition::origin::watch_store_calls(false);
    }
  }
}

/// The key a frontmatter entry is sealed under ([`seal_digested_frontmatter`]): a replaceable one by its tag, `name` and
/// role (an "Abstract" and a "摘要" are two, as are a `published` and a `copyrightyear` date: acmart's copyright year,
/// added after the body, 2503.04003, 2601.12690), an author creator by its role; any other is never sealed.
pub(in crate::base_utilities) fn frontmatter_seal_key(
  tag: &str,
  name: Option<&str>,
  role: &str,
  replaceable: bool,
) -> Option<String> {
  if replaceable {
    Some(frontmatter_seal_key_of(
      tag,
      &s!("{}\u{2}{role}", name.unwrap_or("")),
    ))
  } else if tag == "ltx:creator" && role == "author" {
    Some(frontmatter_seal_key_of(tag, "author"))
  } else {
    None
  }
}

pub(in crate::base_utilities) fn frontmatter_seal_key_of(tag: &str, name: &str) -> String {
  s!("{tag}\u{1}{name}")
}

/// Whether a new `tag` entry under `role`, without a `name`, would now be turned away as a supplement's
/// ([`seal_digested_frontmatter`]): a title (replaceable), or an author creator.
pub fn frontmatter_entry_sealed(tag: &str, role: &str) -> bool {
  let replaceable = REPLACEABLE_FRONTMATTER_TAGS.contains(&tag);
  frontmatter_seal_key(tag, None, role, replaceable).is_some_and(|key| frontmatter_sealed(&key))
}

/// How firmly a frontmatter entry is held: `PROVISIONAL_SEAL` for what the fallback flushed at the first section,
/// which a later `\maketitle` may still replace (the PDF printed it only where the class prints its frontmatter
/// without one); `FINAL_SEAL` for what a `\maketitle` or a frontmatter environment digested.
const PROVISIONAL_SEAL: i64 = 1;
pub(in crate::base_utilities) const FINAL_SEAL: i64 = 2;

pub(in crate::base_utilities) fn note_digested_frontmatter(key: &str) {
  let level = if lookup_bool("lx_frontmatter_provisional") {
    PROVISIONAL_SEAL
  } else {
    FINAL_SEAL
  };
  if lookup_mapping_int("frontmatter_digested", key) < level {
    assign_mapping("frontmatter_digested", key, Some(Stored::Int(level)));
  }
}

/// Whether a new entry under `key` is a supplement's: sealed finally, or provisionally where no `\maketitle` flushes
/// it (`lx_frontmatter_explicit`, set around `\lx@frontmatterhere`'s flush).
pub(in crate::base_utilities) fn frontmatter_sealed(key: &str) -> bool {
  match lookup_mapping_int("frontmatter_sealed", key) {
    FINAL_SEAL => true,
    PROVISIONAL_SEAL => !lookup_bool("lx_frontmatter_explicit"),
    _ => false,
  }
}

/// Whether a frontmatter entry is being digested: its first content still its `PlaceKeeper` (an `annotate=` contact
/// digested inside it pushes its annotation after it: [`creator_entry_in_progress`]).
pub fn frontmatter_entry_in_progress() -> bool {
  with_value("frontmatter", |v| match v {
    Some(Stored::HashTagData(frnt)) => frnt.values().any(|list| {
      list
        .iter()
        .any(|e| matches!(e.content.first(), Some(TagContent::PlaceKeeper)))
    }),
    _ => false,
  })
}

/// Drop the `frontmatter{tag}` entries that carry the same `name` as a new one (Perl:
/// `$$frontmatter{$tag} = []`), so a later `REPLACEABLE_FRONTMATTER_TAGS` entry
/// replaces a re-emission of itself (arXiv 2002.09766's second `\icmltitle`, now a heading). An
/// entry under another name is another element and stays: a bilingual document's
/// "Abstract" and "摘要" abstracts (beamertheme-mirage-doc lost its English one). So is one in another language
/// (`xml:lang`): smfart's `{altabstract}`, named "Abstract" as the kernel names the document's abstract written
/// before `\begin{document}` sets the class's captions (smfart_cls.rs; 2506.20120, math0201262).
/// OXIDIZED_DESIGN #154.
/// Drop the `tag` entries a new one of the same `name` and `lang` replaces. A raw class's store's entry (`_store`, the
/// store: frontmatter_stores.rs `labelled_api`) is replaced only by another of the same store: the class's title page
/// prints it beside the document's own abstract (`\begin{quote}\itshape\@resumen\end{quote}` and the document's
/// `{abstract}`, review probe `d_nolab`; silent-loss #6a) — one it does not print is released
/// ([`frontmatter_release_store`]).
/// An abstract (`PRINTED_WHERE_THEY_STAND`) replaces only a store's entry released as no title
/// page's (`only_released`, [`RELEASED_STORE`]): the others of its name were printed where they stand, and are kept.
/// An entry of another role is another element, as its seal key has it ([`frontmatter_seal_key`]): two dates with no
/// name, a `published` and a `communicated` one (medima.sty's "Available online" and "Communicated by", 2307.16262),
/// are two dates — the later replaced the earlier; a date of the same role is one, as `\lx@add@date`'s own dequeue
/// of its role has it.
pub(in crate::base_utilities) fn frontmatter_clear_same_name(
  tag: &str,
  [name, lang, store, role]: [Option<&str>; 4],
  only_released: bool,
) {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(list) = frnt.get_mut(tag)
    {
      list.retain(|e| {
        e.attr.get("name").map(String::as_str) != name
          || e.attr.get("role").map(String::as_str) != role
          || e.attr.get("xml:lang").map(String::as_str) != lang
          || e.attr.get("_store").map(String::as_str) != store
          || (only_released && !e.attr.contains_key(RELEASED_STORE))
      });
    }
  });
}

/// The flushes of the frontmatter queue so far (`digest_front_matter`).
pub(in crate::base_utilities) const FRONTMATTER_FLUSHES: &str = "lx_frontmatter_flushes";

/// The mark of an abstract given as `\abstract{…}` before `\maketitle` placed the frontmatter, which sect05.rs reads as
/// a group digested in place (`\lx@begin@abstract[command_form=true]`, [`takes_command_form`]) where Perl's
/// `\lx@add@abstract` queues it (latex_constructs.pool.ltxml:1136-1141): the flush count when it was added
/// ([`FRONTMATTER_FLUSHES`]). Until the next flush digests Perl's queue, a later abstract's `\lx@clear@frontmatter`
/// dequeues it there, so the next abstract of its name, language and store removes the entry here
/// ([`frontmatter_clear_command_form`]): a class's template `\abstract{…}` and the paper's own before `\maketitle` are
/// one abstract, the paper's, as pdflatex prints the last (sn-jnl, 2305.00493, 2609.14034). Two departures from Perl's
/// dequeue, which ignores the name and empties the queue filled after a flush too: an abstract of another name or
/// language is another element (a bilingual `\abstract{…}` and `{otherlanguage}`'s `{abstract}`, review probes q15,
/// q16), and one after `\maketitle` is printed where it stands (q01, q07), as pdflatex prints both and the base kept
/// them. OXIDIZED_DESIGN #154.
pub(in crate::base_utilities) const COMMAND_FORM: &str = "_command_form";

/// Take the `command_form` keyval of `\lx@add@frontmatter@until` (`\abstract{…}`, sect05.rs): whether the entry is the
/// abstract's command form ([`COMMAND_FORM`]).
pub(in crate::base_utilities) fn takes_command_form(options: &mut TagAttrs) -> bool {
  options
    .remove("command_form")
    .is_some_and(|value| value.trim() != "false")
}

/// Remove the entries of the abstract's command form not yet flushed ([`COMMAND_FORM`]) of the `name`, language and
/// store `key` of the abstract being added: Perl's `\lx@clear@frontmatter{ltx:abstract}` dequeue of them.
pub(in crate::base_utilities) fn frontmatter_clear_command_form(tag: &str, key: [Option<&str>; 3]) {
  let flushes = lookup_int(FRONTMATTER_FLUSHES).to_string();
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(list) = frnt.get_mut(tag)
    {
      list.retain(|e| {
        e.attr.get(COMMAND_FORM) != Some(&flushes)
          || ["name", "xml:lang", "_store"].map(|k| e.attr.get(k).map(String::as_str)) != key
          || matches!(e.content.as_slice(), [TagContent::PlaceKeeper])
      });
    }
  });
}

/// The mark of a store's entry no title page printed ([`frontmatter_release_store`]): an ordinary entry the document's
/// own of the same name and language replaces.
const RELEASED_STORE: &str = "_released_store";

/// Drop the abstract entries before (tag, index) of the same `name`, language and store as it, and its text (whitespace
/// aside): a repeat, not a second block — what a class or binding adds twice, which the clearing of a later same-named
/// entry used to absorb. The later copy stays, as the clearing kept it: a `\maketitle` placed the first, the second
/// is where the paper prints it (JAC2001's `\abstract{…}` before `\maketitle` and the same `{abstract}` after it,
/// physics0206049). A block with other text is a second one, kept. Not while an entry of the tag is still being
/// digested, whose index its digestion holds. OXIDIZED_DESIGN #154.
pub(in crate::base_utilities) fn frontmatter_drop_repeats(tag: &str, index: usize) {
  type Key = [Option<String>; 3];
  // (the boxes' text is read outside the borrow of the frontmatter: reading it consults the state)
  let entries: Vec<(Key, Option<Digested>)> = with_value("frontmatter", |v| match v {
    Some(Stored::HashTagData(frnt)) => frnt
      .get(tag)
      .map(|list| {
        list
          .iter()
          .map(|e| {
            let key = ["name", "xml:lang", "_store"].map(|k| e.attr.get(k).cloned());
            let content = match e.content.as_slice() {
              [TagContent::PlaceKeeper] => None,
              [TagContent::Box(d), ..] => Some(d.clone()),
              _ => None,
            };
            (key, content)
          })
          .collect()
      })
      .unwrap_or_default(),
    _ => Vec::new(),
  });
  if index >= entries.len() || frontmatter_has_open_placekeeper(tag) {
    return;
  }
  let text = |d: &Option<Digested>| {
    d.as_ref()
      .map(|d| {
        d.to_string()
          .split_whitespace()
          .collect::<Vec<_>>()
          .join(" ")
      })
      .filter(|t| !t.is_empty())
  };
  let (new_key, new_content) = &entries[index];
  let Some(new_text) = text(new_content) else {
    return;
  };
  let repeats: Vec<usize> = entries[..index]
    .iter()
    .enumerate()
    .filter(|(_, (key, content))| {
      key == new_key && text(content).as_deref() == Some(new_text.as_str())
    })
    .map(|(at, _)| at)
    .collect();
  for at in repeats.into_iter().rev() {
    frontmatter_remove(tag, at);
  }
}

/// The abstract and keywords entries of a raw class's `store` (`_store`, frontmatter_stores.rs `labelled_api`) whose
/// title page does not print it (`\hypersetup{pdfsubject={\@abst}}`, review probe `md`) become ordinary entries, which
/// the document's own of the same name and language replaces (`frontmatter_clear_same_name`, [`RELEASED_STORE`]): one
/// already there drops the store's.
pub(crate) fn frontmatter_release_store(store: &str) {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt {
      for tag in ["ltx:abstract", "ltx:keywords"] {
        let Some(list) = frnt.get_mut(tag) else {
          continue;
        };
        let released: Vec<usize> = (0..list.len())
          .filter(|&i| list[i].attr.get("_store").map(String::as_str) == Some(store))
          .collect();
        let mut dropped: Vec<usize> = Vec::new();
        for &i in &released {
          if let Some(mut entry) = list.get_mut(i) {
            entry.attr.remove("_store");
            entry
              .attr
              .insert(RELEASED_STORE.to_string(), "true".to_string());
          }
          let (name, lang) = (list[i].attr.get("name"), list[i].attr.get("xml:lang"));
          let replaced = list.iter().enumerate().any(|(j, e)| {
            j != i
              && !released.contains(&j)
              && !e.attr.contains_key("_store")
              && e.attr.get("name") == name
              && e.attr.get("xml:lang") == lang
          });
          if replaced {
            dropped.push(i);
          }
        }
        for i in dropped.into_iter().rev() {
          list.remove(i);
        }
      }
    }
  });
}

/// True if `frontmatter{tag}` holds an entry still awaiting its content (a lone
/// `PlaceKeeper`). Used by the `\lx@add@frontmatter@until` dedup to detect
/// re-entrancy: a same-tag `@until` nested inside another's `digest_next_body` (e.g.
/// a malformed `\begin{abstract}\begin{abstract}…`) would otherwise clear the parent's
/// still-open entry and later have the parent overwrite the child's content. When a
/// parent is in progress we skip the clear (leaving both entries, as before the fix)
/// rather than corrupt state. OXIDIZED_DESIGN #154.
pub(in crate::base_utilities) fn frontmatter_has_open_placekeeper(tag: &str) -> bool {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(list) = frnt.get(tag)
    {
      list
        .iter()
        .any(|e| matches!(e.content.as_slice(), [TagContent::PlaceKeeper]))
    } else {
      false
    }
  })
}

/// Set the attribute `key` of the entry at (tag, index).
pub(in crate::base_utilities) fn frontmatter_set_entry_attr(
  tag: &str,
  index: usize,
  key: &str,
  value: &str,
) {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(mut entry) = frnt.get_mut(tag).and_then(|l| l.get_mut(index))
    {
      entry.attr.insert(key.to_string(), value.to_string());
    }
  });
}

/// Replace the first content item (the 'place_keeper') of the entry at
/// (tag, index). Perl: `$$entry[2] = ...` on the held entry ref.
pub(in crate::base_utilities) fn frontmatter_set_first_content(
  tag: &str,
  index: usize,
  content: TagContent,
) {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt
      && let Some(mut entry) = frnt.get_mut(tag).and_then(|l| l.get_mut(index))
    {
      if let Some(first) = entry.content.first_mut() {
        *first = content;
      } else {
        entry.content.push(content);
      }
    }
  });
}

/// Find the frontmatter entry currently being digested and apply `f` to its attrs.
/// HOPEFULLY, there's only one pending entry ?????????
/// Perl: fetchPendingEntry() — the last entry of a tag. Rust-only (OXIDIZED_DESIGN_DIVERGENCES #928 round 8): the
/// annotations its content made and deferred to their labels (`\lx@annotate@frontmatter@now`'s filled stubs) stand
/// after it and are passed over — a class's in-place `\affil[1]{Univ A}` inside `\author{\mbox{ANN
/// ABLE\textsuperscript{1}} \affil[1]{Univ A} \mbox{BOB BAKER\textsuperscript{2}} …}` is such an annotation (94b's
/// `\lx@class@contact@optional`), and the `\textsuperscript{2}` after it requested its label of no entry: the mark was
/// lost (review rev94a r7 SF3, o/o10). Perl reads the last entry alone: a `\label` inside an entry's content is
/// `\lx@set@frontmatter@label` (Base_Utility.pool.ltxml:330, :565), and the annotation it labels is lost there —
/// llncs's `\thanks{\protect\label{fn1}Funded.}` warns "Orphaned frontmatter annotation" and drops the text
/// (KNOWN_PERL_ERRORS #1204, review rev94a r8 pl/p02).
pub(in crate::base_utilities) fn with_pending_entry_attr(f: impl FnOnce(&mut TagAttrs)) {
  // (an emitted entry's labels are the emitter's: OD #980)
  if lookup_bool(EMITTING) {
    return;
  }
  with_digesting_entry_attr(f);
}

/// [`with_pending_entry_attr`]'s entry, emitted or not: what a fact about the entry being digested is kept on, as Perl keeps
/// its labels on it (Base_Utility.pool.ltxml:502-508) — the emitted entry's first mark read (`\lx@sup@setlabel@affiliation`).
pub(in crate::base_utilities) fn with_digesting_entry_attr(f: impl FnOnce(&mut TagAttrs)) {
  with_value_mut("frontmatter", |val_opt| {
    if let Some(&mut Stored::HashTagData(ref mut frnt)) = val_opt {
      let mut tags: Vec<String> = frnt.keys().cloned().collect();
      tags.sort();
      for tag in tags {
        let deferred = |e: &TagData| {
          e.attr.get("role").map(String::as_str) == Some("pending")
            && !matches!(e.content.first(), Some(TagContent::PlaceKeeper))
        };
        if let Some(entries) = frnt.get_mut(&tag)
          && let Some(at) = entries.iter().rposition(|e| !deferred(e))
          && let Some(mut last) = entries.get_mut(at)
          && matches!(last.content.first(), Some(TagContent::PlaceKeeper))
        {
          f(&mut last.attr);
          return;
        }
      }
    }
  });
}
