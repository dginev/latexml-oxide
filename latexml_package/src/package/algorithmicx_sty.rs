use super::algorithm_sty::text_lines::declare_text_lines;
use crate::prelude::*;

LoadDefinitions!({
  // Perl: algorithmicx.sty.ltxml
  // Was algorithmic.sty loaded? If so: BAIL immediately. (deeply incompatible)
  // NOTE: must use `is_defined_token` (Perl `IsDefined`) — not `has_meaning` —
  // because users routinely do `\let\algorithmic\relax` before loading
  // algpseudocode (which loads us via the algorithmicx chain) to opt out
  // of algorithmic.sty. `\let X \relax` is *defined* in the state machine
  // but is "LaTeX-y undefined" — Perl's `IsDefined` treats it as undefined,
  // so the bail does not fire and the algorithmicx setup proceeds.
  // Witness: arXiv:2603.09221 (`\let\algorithmic\relax` + algpseudocode).
  if is_defined_token(&T_CS!("\\algorithmic")) {
    Warn!(
      "unexpected",
      "\\algorithmic",
      "Another package has already defined \\algorithmic, will not load algorithmicx.sty"
    );
    // Defensive stubs for algorithmicx top-level commands so user
    // preambles that call \algdef / \algnewcommand / \algnewlanguage
    // / \alglanguage after the bail don't crash. The actual line-
    // formatting machinery is gone, but the preamble setup commands
    // need to gobble cleanly. Witness 2410.03000 (3 papers using
    // algorithmic + algpseudocode together).
    def_macro_noop("\\algdef OptionalKeyVals:algdef SkipSpaces {} [] [] {}")?;
    def_macro_noop("\\algblock [] {}{}")?;
    def_macro_noop("\\algcblock [] {}{}")?;
    def_macro_noop("\\algblockx [] {}{}")?;
    def_macro_noop("\\algcblockx [] {}{}")?;
    def_macro_noop("\\algnewlanguage{}")?;
    def_macro_noop("\\algdeflanguage{}")?;
    def_macro_noop("\\alglanguage{}")?;
    DefMacro!("\\algnewcommand", "\\newcommand");
    DefMacro!("\\algrenewcommand", "\\renewcommand");
    def_macro_noop("\\algdefaulttext[]{}")?;
    return Ok(());
  }

  // Load core, make a few redefinitions
  InputDefinitions!("algorithmicx", noltxml => true, extension => Some(Cow::Borrowed("sty")));

  let_i(
    &T_CS!("\\lx@orig@algorithmic"),
    &T_CS!("\\algorithmic"),
    None,
  );
  DefMacro!(
    "\\algorithmic",
    "\\lx@setup@algorithmicx\\lx@orig@algorithmic"
  );

  DefPrimitive!("\\lx@setup@algorithmicx", sub [_args] {
    ResetCounter!("ALG@line");
    // If we are not within an algorithm environment, step the counter for its id's
    let in_algorithm = with_stacked_values_sym(pin!("current_environment"), |vals| {
      vals.iter().any(|v| {
        matches!(v, Stored::String(s) if with(*s, |v| v == "algorithm"))
      })
    });
    if !in_algorithm {
      ref_step_id("algorithm")?;
    }
    let_i(&T_CS!("\\list"), &T_CS!("\\lx@algorithmicx@beginlist"), None);
    let_i(&T_CS!("\\endlist"), &T_CS!("\\lx@algorithmicx@endlist@"), None);
    let_i(&T_CS!("\\item"), &T_CS!("\\lx@algorithmicx@item"), None);
    let_i(&T_CS!("\\hfill"), &T_CS!("\\lx@algorithmicx@hfill"), None);
  });

  // IGNORE \list 1st arg (we'll handle counter stepping in \item)
  DefMacro!(
    "\\lx@algorithmicx@beginlist{}{}",
    "\\lx@algorithm@begin@lines\\lx@algorithmicx@beginlist@{#2}"
  );
  DefConstructor!("\\lx@algorithmicx@beginlist@{}", "<ltx:listing>");
  declare_text_lines()?;

  DefMacro!(
    "\\lx@algorithmicx@endlist@",
    "\\lx@algorithm@first@item\\lx@algorithmicx@endlist"
  );
  DefConstructor!("\\lx@algorithmicx@endlist", "</ltx:listing>",
    before_construct => sub[document] {
      close_algorithmicx_line(document)?;
    }
  );

  // The hidden end of a block (`\algtext*{EndWhile}`: algpseudocode `[noend]`, algpseudocodex's default noEnd) is
  // `\item[]\nointerlineskip` (algorithmicx.sty:193-198): a new list paragraph, empty unless text follows it
  // (`\EndWhile\Return b` sets "return b" on its own unnumbered line). Perl opens no line there
  // (algorithmicx.sty.ltxml:48-52, KNOWN_PERL_ERRORS #1471), which appended that text to the block's last line
  // (2405.03553); the line opens hidden and goes when it closes empty (`close_algorithmicx_line`).
  // An `\item[label]` line shows its label, unnumbered: the line number is only the list's default label (`\ALG@step`,
  // algorithmicx.sty:88), which a given one replaces. algpseudocode.sty:78 `\Require` is `\item[\algorithmicrequire]`
  // (Perl and earlier Rust numbered "Require:" lines 1, 2, …), and algorithmicx.sty:632 `\Statex` `\item[]`, a line
  // with no number at all (63j). The label goes braced to its own constructor, so a `]` in it stays and the numbered
  // `\lx@algorithmicx@@item` reads no argument from the line's text (`\Statex [Phase one] begins`).
  DefMacro!("\\lx@algorithmicx@item[]", sub[(label)] {
    let mut out = mouth::tokenize_internal("\\lx@algorithm@first@item\\@ifnextchar\\nointerlineskip{\\lx@algorithmicx@@item@hidden}").unlist();
    out.push(T_BEGIN!());
    match label {
      Some(label) => {
        out.push(T_CS!("\\lx@algorithmicx@@item@label"));
        out.push(T_BEGIN!());
        out.extend(label.unlist());
        out.push(T_END!());
      },
      None => out.push(T_CS!("\\lx@algorithmicx@@item")),
    }
    out.push(T_CS!("\\lx@algorithmicx@item@hook"));
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // What a package adds to each line an `\item` opens, labelled or not (algpseudocodex: its pending boxes,
  // latexml_contrib `algpseudocodex_sty.rs`); a package redefining `\lx@algorithmicx@item` itself lost the label (63j).
  DefMacro!("\\lx@algorithmicx@item@hook", "");
  DefConstructor!(
    "\\lx@algorithmicx@labeltags{}",
    "<ltx:tags><ltx:tag>#1</ltx:tag></ltx:tags>"
  );

  // algpseudocodex.sty:185 wraps each code line in a `varwidth` box that only
  // the NEXT `\State`/`\If`… ends (`\algpx@endCodeCommand`, :781-797);
  // `\Statex` = `\item[]` (algorithmicx.sty:632) has no such hook, so in TeX
  // its text is set INSIDE the previous line's box (pdflatex clean). When the
  // line cannot be closed because that box is still open, the item is a line
  // break within the open `ltx:listingline` rather than a nested one
  // (`<ltx:listingline>` isn't allowed in `<ltx:p>`; algpseudocodex manual,
  // coloredtheorem). Guard: `perfect_kernel_batch54::statex_continues_the_open_line_box`.
  DefConstructor!("\\lx@algorithmicx@@item", sub[document, _args, props] {
    open_algorithmicx_line(document, props, false)?;
  },
    properties => sub[_args] {
      let step = Digest!(Tokens::new(vec![
        T_BEGIN!(), T_CS!("\\ALG@step"), T_END!()
      ]))?;
      let id = Digest!(Tokens::new(vec![T_CS!("\\theALG@line@ID")]))?;
      let step_revert = step.revert()?;
      let invocation = Invocation!("\\lx@make@tags", vec![Some(Tokens::new(vec![T_OTHER!("ALG@line")]))]);
      let mut tag_tokens = vec![T_BEGIN!(), T_CS!("\\def"), T_CS!("\\fnum@ALG@line"), T_BEGIN!()];
      tag_tokens.extend(step_revert.unlist());
      tag_tokens.push(T_END!());
      tag_tokens.extend(invocation.unlist());
      tag_tokens.push(T_END!());
      let tags = Digest!(Tokens::new(tag_tokens))?;
      Ok(stored_map!("id" => id, "tags" => tags))
    }
  );
  // The line an `\item[label]` opens: tagged by its label, or untagged for an empty one, the counter unstepped.
  DefConstructor!("\\lx@algorithmicx@@item@label Undigested", sub[document, _args, props] {
    open_algorithmicx_line(document, props, false)?;
  },
    properties => sub[args] {
      let id = Digest!(Tokens::new(vec![T_CS!("\\theALG@line@ID")]))?;
      let label = match args.first() {
        Some(Some(label)) => Some(label.revert()?).filter(|label| !label.unlist_ref().is_empty()),
        _ => None,
      };
      Ok(match label {
        Some(label) => stored_map!("id" => id,
          "tags" => Digest!(Invocation!("\\lx@algorithmicx@labeltags", vec![Some(label)]))?),
        None => stored_map!("id" => id),
      })
    }
  );

  // The line a hidden end opens: untagged, the counter unstepped, and no `\lx@algorithmicx@item@hook` (in TeX
  // `\ALG@doentity`'s `\item[]` runs none of `\State`'s additions, algpseudocodex's `\algpx@drawInItem`).
  DefConstructor!("\\lx@algorithmicx@@item@hidden", sub[document, _args, props] {
    open_algorithmicx_line(document, props, true)?;
  },
    properties => sub[_args] {
      Ok(stored_map!("id" => Digest!(Tokens::new(vec![T_CS!("\\theALG@line@ID")]))?))
    }
  );

  // Ideally, these appear within an algorithm environment, and we'd like to number lines within it.
  // BUT algorithm package isn't required, so define it here!
  algorithm_sty::declare_algorithm_line_counter("ALG@line")?;

  // Hopefully this will only get used for right justifying a comment;
  // the ltx:text should autoclose at end of line?
  DefConstructor!(
    "\\lx@algorithmicx@hfill",
    "<ltx:text cssstyle='float:right'>"
  );

  // Protect against obsolete versions of algorithmicx source
  def_macro_noop("\\ALG@g{}")?;
  def_macro_noop("\\endALG@g")?;
});

/// Open the `ltx:listingline` of an algorithmicx `\item`, with its id and tags, or — inside a line still open
/// (algpseudocodex's `varwidth` box, see `\lx@algorithmicx@@item`) — break that line.
///
/// The nearest listing bounds the walk, as algorithm2e's `line_reach` does: in a listing nested in a line (an
/// `{algorithmic}` inside an algorithm2e float's line or inside another `{algorithmic}`'s `\State`) a line opens in
/// that listing; walking on to the outer line put breaks and bare text in the inner listing (112 TooManyErrors papers
/// of run 336: 1203.4481, 2410.01553, 2510.14887, 1604.06452).
///
/// A `hidden` line (a hidden block end's, `\lx@algorithmicx@@item@hidden`) is marked `_algx_hidden`; inside a line
/// still open it does nothing, as before.
fn open_algorithmicx_line(
  document: &mut Document,
  props: &SymHashMap<Stored>,
  hidden: bool,
) -> Result<()> {
  let in_open_line = close_algorithmicx_line(document)?.is_none() && open_line(document).is_some();
  if in_open_line {
    if !hidden {
      document.insert_element("ltx:break", Vec::new(), None)?;
    }
  } else {
    let mut attrs: HashMap<String, String> = HashMap::default();
    if let Some(id) = props.get("id") {
      attrs.insert("xml:id".into(), id.to_string());
    }
    if hidden {
      attrs.insert("_algx_hidden".into(), "1".into());
    }
    document.open_element("ltx:listingline", Some(attrs), None)?;
    if let Some(tags) = props.get("tags") {
      let digested: Option<Digested> = tags.into();
      if let Some(ref d) = digested {
        document.absorb(d, None)?;
      }
    }
  }
  Ok(())
}

/// Close the open `ltx:listingline`, if any, and return it. A `\label` on a line with no number (a `\Statex` line, a
/// hidden end's) names the last numbered line before it: `\@currentlabel` is the last `\ALG@step`
/// (algorithmicx.sty:77), so `\ref` prints that number in pdflatex. A hidden block end's line (`_algx_hidden`) that
/// closes with no text and no ink (`sets`) takes no space in TeX (`\EndFor\EndWhile\State x`): it goes, its marks
/// (an empty anchor, an index mark, a picture drawing nothing) joining the line above (`fold_into_previous_line`). The
/// bindings close their lines only here: at the next `\item` and in both `\lx@algorithmicx@endlist`s (this one,
/// algpseudocodex's in latexml_contrib).
pub fn close_algorithmicx_line(document: &mut Document) -> Result<Option<Node>> {
  let closed = document.maybe_close_element("ltx:listingline")?;
  if let Some(line) = &closed {
    let mut line = line.clone();
    if !is_numbered_line(&line)
      && let Some(labels) = line.get_attribute("labels")
      && let Some(mut numbered) = previous_lines(&line).find(is_numbered_line)
    {
      add_labels(document, &mut numbered, &labels)?;
      line.remove_attribute("labels")?;
    }
    // A label with no numbered line before it to name keeps its own line.
    if line.has_attribute("_algx_hidden") && !line.has_attribute("labels") {
      let previous = previous_line(&line);
      // Marks with no line above to join (a listing opening on a hidden end, after `\algrestore`) keep their line.
      match sets(&line) {
        Sets::Nothing => fold_into_previous_line(document, line, previous)?,
        Sets::Marks if previous.is_some() => fold_into_previous_line(document, line, previous)?,
        _ => {},
      }
    }
  }
  Ok(closed)
}

/// algpseudocodex's right-flushed `\Comment` (`rightComments`, algpseudocodex.sty:896-909) right after a hidden block
/// end: tabto's display with `\abovedisplayskip=-\baselineskip` (tabto.sty:101-143) sets it on the line above when the
/// hidden end's line still sets nothing (`\EndIf\Comment{tail}` on "b"'s line in the PDF, also after a
/// `\hypertarget`), so the comment and what follows it continue the line before; a hidden line holding text keeps the
/// comment.
pub fn resume_line_before_empty_hidden_end(document: &mut Document) -> Result<()> {
  let Some(line) = open_line(document) else {
    return Ok(());
  };
  if !line.has_attribute("_algx_hidden") || sets(&line) == Sets::Ink {
    return Ok(());
  }
  let Some(mut previous) = previous_line(&line) else {
    return Ok(());
  };
  document.maybe_close_element("ltx:listingline")?;
  if let Some(labels) = line.get_attribute("labels") {
    add_labels(document, &mut previous, &labels)?;
  }
  fold_into_previous_line(document, line, Some(previous.clone()))?;
  document.set_node(&previous);
  Ok(())
}

/// The open `ltx:listingline`: the current node or its nearest ancestor line, inside the nearest listing.
pub(crate) fn open_line(document: &Document) -> Option<Node> {
  let mut n = Some(document.get_node().clone());
  while let Some(node) = n {
    let qname = document::get_node_qname(&node);
    if qname == pin!("ltx:listingline") {
      return Some(node);
    }
    if qname == pin!("ltx:listing") {
      return None;
    }
    n = node.get_parent();
  }
  None
}

/// The lines before `line`, nearest first.
fn previous_lines(line: &Node) -> impl Iterator<Item = Node> + use<> {
  std::iter::successors(
    line.get_prev_element_sibling(),
    Node::get_prev_element_sibling,
  )
  .filter(|p| document::get_node_qname(p) == pin!("ltx:listingline"))
}

/// Whether a line carries its `\ALG@step` number (`<ltx:tag role="refnum">`).
fn is_numbered_line(line: &Node) -> bool {
  line.get_child_elements().iter().any(|tags| {
    document::get_node_qname(tags) == pin!("ltx:tags")
      && tags.get_child_elements().iter().any(|tag| {
        document::get_node_qname(tag) == pin!("ltx:tag")
          && tag.get_attribute("role").as_deref() == Some("refnum")
      })
  })
}

/// What a node sets on a line, from least to most: nothing (whitespace, a source comment), marks with no ink (an
/// empty `ltx:anchor`, an `ltx:indexmark`, a picture drawing nothing in no height), or ink.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Sets {
  Nothing,
  Marks,
  Ink,
}

/// What `node`'s content sets: the most any child sets.
fn sets(node: &Node) -> Sets {
  node
    .get_child_nodes()
    .iter()
    .map(weigh)
    .max()
    .unwrap_or(Sets::Nothing)
}

/// What one node sets. `ltx:text` wrappers (`\color`, `\hspace` in `\textcolor`, a font switch) with no label, frame
/// or background of their own set what they hold, an anchor at least a mark (`\hypertarget{t}{more}` sets "more"); a
/// labelled node, a framed box (`\fbox{}`), a rule, a graphic or a formula is ink.
fn weigh(node: &Node) -> Sets {
  match node.get_type() {
    Some(NodeType::ElementNode) => match document::get_node_qname(node) {
      _ if node.has_attribute("labels") => Sets::Ink,
      q if q == pin!("ltx:text")
        && (node.has_attribute("framed") || node.has_attribute("backgroundcolor")) =>
      {
        Sets::Ink
      },
      q if q == pin!("ltx:text") => sets(node),
      q if q == pin!("ltx:anchor") => sets(node).max(Sets::Marks),
      q if q == pin!("ltx:indexmark") => Sets::Marks,
      q if q == pin!("ltx:picture") && draws_nothing(node) && !has_height(node) => Sets::Marks,
      _ => Sets::Ink,
    },
    Some(NodeType::TextNode) if !node.get_content().trim().is_empty() => Sets::Ink,
    _ => Sets::Nothing,
  }
}

/// Whether a picture's content is only SVG groups, with no shape and no text.
fn draws_nothing(node: &Node) -> bool {
  node.get_child_nodes().iter().all(|c| match c.get_type() {
    Some(NodeType::ElementNode) => {
      let q = document::get_node_qname(c);
      (q == pin!("svg:svg") || q == pin!("svg:g")) && draws_nothing(c)
    },
    Some(NodeType::TextNode) => c.get_content().trim().is_empty(),
    _ => true,
  })
}

/// Whether a picture is taller than nothing: TeX sets the hidden end's line at its height (`picture(10,30)` puts 30pt
/// under "a"). The pgf driver's unitless px height has a floor of 1 for TeX's zero (`\tikzmark`'s overlay;
/// pgfsys-latexml.def.ltxml:118-119); a `picture` environment's carries its unit.
fn has_height(picture: &Node) -> bool {
  picture
    .get_attribute("height")
    .is_some_and(|h| match h.trim().parse::<f64>() {
      Ok(px) => px > 1.0,
      Err(_) => h.parse::<Dimension>().map_or(true, |d| d.value_of() != 0),
    })
}

/// The listing line right before `line`, which a hidden end's line setting no line folds into.
fn previous_line(line: &Node) -> Option<Node> {
  line
    .get_prev_element_sibling()
    .filter(|p| document::get_node_qname(p) == pin!("ltx:listingline"))
}

/// Add `labels` to a line's own, as `\label` keeps them: sorted, each once.
fn add_labels(document: &mut Document, line: &mut Node, labels: &str) -> Result<()> {
  let own = line.get_attribute("labels").unwrap_or_default();
  let mut all: Vec<&str> = own
    .split_whitespace()
    .chain(labels.split_whitespace())
    .collect();
  all.sort_unstable();
  all.dedup();
  document.set_attribute(line, "labels", &all.join(" "))
}

/// Remove a line that sets no line: its marks move to the end of `previous` (nothing moves when there is no line
/// above), where Perl's binding, which opens no line for a hidden end, leaves them (a `\hyperlink` to a moved anchor
/// still resolves).
fn fold_into_previous_line(
  document: &mut Document,
  line: Node,
  previous: Option<Node>,
) -> Result<()> {
  let marks = take_marks(document, line)?;
  if let Some(mut previous) = previous {
    for mut mark in marks {
      previous.add_child(&mut mark)?;
    }
  }
  Ok(())
}

/// Remove the text lines (`algorithm_sty::text_lines`) of a closed listing that print nothing (`\hypertarget{a}{}` before
/// the first `\STATE`, 2402.10627): in TeX no paragraph begins there, or its marks stand in the next one. The marks
/// and labels go to the next line, after its tags, or else to the end of the line before.
pub(crate) fn fold_unprinted_text_lines(document: &mut Document, listing: &Node) -> Result<()> {
  let is_line = |node: &Node| document::get_node_qname(node) == pin!("ltx:listingline");
  for line in listing.get_child_elements() {
    if !is_line(&line) || !line.has_attribute("_autoopened") {
      continue;
    }
    let sets = sets(&line);
    if sets == Sets::Ink {
      continue;
    }
    let next = line.get_next_element_sibling().filter(is_line);
    let Some(mut home) = next.clone().or_else(|| previous_line(&line)) else {
      if sets == Sets::Nothing && !line.has_attribute("labels") {
        document.remove_node(line);
      }
      continue;
    };
    if let Some(labels) = line.get_attribute("labels") {
      add_labels(document, &mut home, &labels)?;
    }
    let mut before = next.and_then(|next| {
      next
        .get_child_nodes()
        .into_iter()
        .find(|node| document::get_node_qname(node) != pin!("ltx:tags"))
    });
    for mut mark in take_marks(document, line)? {
      match &mut before {
        Some(before) => before.add_prev_sibling(&mut mark)?,
        None => home.add_child(&mut mark)?,
      };
    }
  }
  Ok(())
}

/// Remove a line that prints nothing and return its marks (`Sets::Marks`, with the `ltx:text` wrappers holding them);
/// its source comments (`--comments`) stay, before where it was.
fn take_marks(document: &mut Document, mut line: Node) -> Result<Vec<Node>> {
  let mut stack = line.get_child_nodes();
  stack.reverse();
  while let Some(mut node) = stack.pop() {
    match node.get_type() {
      Some(NodeType::ElementNode) => stack.extend(node.get_child_nodes().into_iter().rev()),
      Some(NodeType::TextNode) => {},
      _ => {
        node.unlink();
        line.add_prev_sibling(&mut node)?;
      },
    }
  }
  let mut marks = line.get_child_elements();
  marks.retain(|child| weigh(child) == Sets::Marks);
  for mark in &mut marks {
    mark.unlink();
  }
  document.remove_node(line);
  Ok(marks)
}
