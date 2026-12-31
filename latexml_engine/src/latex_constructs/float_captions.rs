//! Which caption owns a float's number: when a caption steps the counter (caption.sty's flags), and which float, box
//! or caption takes the number it made.

use super::*;

/// caption.sty's flags (`caption@flags`, caption.sty:173-198): what the captions since the type was set did to its
/// counter. One global value, cleared where caption sets a type (`\caption@settype`, :300-303).
const CAPTION_FLAGS: &str = "lx@caption@flags";
const CONTINUED: i64 = 1;
const CAPTION: i64 = 2;
const SUB_ABOVE: i64 = 4;
const SUB_BELOW: i64 = 8;

fn set_caption_flags(flags: i64) {
  assign_value(CAPTION_FLAGS, Stored::Int(flags), Some(Scope::Global));
}

/// `\caption@@continuedfloat` (caption.sty:519-523): the float's next step keeps its number.
pub fn set_caption_continued() { set_caption_flags(CONTINUED); }

/// `\nextfloat` (caption.sty:537-550): what follows in the float counts as in a new one.
pub fn clear_caption_flags() { set_caption_flags(0); }

/// `\caption@ifrefstepcounter` (caption.sty:580-584): a caption steps its counter, unless the float is continued or a
/// sub-caption above it stepped ahead; a second caption steps again. The kernel's `\caption` finds no such flag.
fn caption_steps() -> bool {
  let flags = lookup_int(CAPTION_FLAGS);
  flags == 0 || flags & CAPTION != 0
}

/// `\caption@ifstepcounter` (caption.sty:585-588): a sub-caption steps the main counter when nothing did, or when a
/// main caption closed the sub-captions above it.
fn subcaption_steps() -> bool {
  let flags = lookup_int(CAPTION_FLAGS);
  flags == 0 || flags & (CAPTION | SUB_ABOVE) == CAPTION | SUB_ABOVE
}

/// A float's counter steps at a caption, by caption.sty's flags (:557-579): one that does not step takes the number the
/// counter has. A sub-caption's counter, and one caption never types (`lx@float@untyped`), steps plainly (:662).
/// Witness 2605.17685; repro captions-floats/continuedfloat_keeps_the_number_and_the_letters.
pub fn step_float_counter(counter: &str) -> Result<SymHashMap<Stored>> {
  // Through `\refstepcounter`'s current meaning: a measuring pass's local rebinding (floatrow) leaves the counter as it
  // was, a wrapper (hyperref, cleveref) reaches the kernel step (kaytannollista-latexia, 2605.17685).
  if !steps_as_the_float(counter) {
    return ref_step_counter_by_meaning(counter);
  }
  let steps = caption_steps();
  set_caption_flags(CAPTION | if steps { 0 } else { lookup_int(CAPTION_FLAGS) });
  let before = if steps {
    step_hook(counter)
  } else {
    Vec::new()
  };
  ref_step_counter_planned(counter, before, !steps)
}

fn steps_as_the_float(counter: &str) -> bool {
  let main = lookup_string("lx@float@main");
  lookup_string("lx@float@untyped") != counter && (main.is_empty() || main == counter)
}

/// caption's `\caption@prepare@stepcounter` (caption.sty:577-579): the `\lx@float@stepped{<counter>}` a package defines
/// (caption's `\caption@reset@continuedfloat`, :501-503: the type a `\ContinuedFloat` may continue, its count restarted).
fn step_hook(counter: &str) -> Vec<Token> {
  let hook = T_CS!("\\lx@float@stepped");
  if !has_meaning(&hook) {
    return Vec::new();
  }
  // In letters, as `\@captype`: caption.sty:505 compares its `\continuedfloat@captype` with `\ifx`.
  let mut tokens = vec![hook, T_BEGIN!()];
  tokens.extend(ExplodeText!(counter));
  tokens.push(T_END!());
  tokens
}

/// Runs `step_hook` before a step a binding makes itself.
pub fn prepare_float_step(counter: &str) -> Result<()> {
  digest(Tokens::new(step_hook(counter)))?;
  Ok(())
}

/// caption's `\caption@settype` (caption.sty:300-303): a float of this type begins, whose counter `step_float_counter`
/// prepares (`lx@float@main`), with caption's flags cleared; not for a float caption never types
/// (`before_untyped_float`). Guards `perfect_kernel_batch56::continuedfloat_{counts_only_the_main_floats_steps,scope_opens_where_caption_sets_the_type}`.
pub fn begin_float_continuation(float_type: &str) {
  assign_value("lx@float@main", float_type.to_string(), Some(Scope::Local));
  assign_value("lx@float@untyped", String::new(), Some(Scope::Local));
  set_caption_flags(0);
}

/// caption's `\setcaptionsubtype` for `main` (caption.sty:323-331): `\@captype` is the sub-type to the end of the group,
/// and the float's counter steps ahead of its caption (:639-642) when `subcaption_steps` says so, where Perl steps it once
/// per float (beforeFloat's `preincrement`, latex_constructs.pool.ltxml:3378-3381).
pub fn enter_caption_subtype(main: &str) -> Result<()> {
  let subtype = s!("sub{main}");
  set_captype(&subtype)?;
  assign_value("lx@float@untyped", subtype, Some(Scope::Local));
  let steps = subcaption_steps();
  let flags = if steps { 0 } else { lookup_int(CAPTION_FLAGS) };
  if steps {
    // `\caption@@stepcounter` (caption.sty:575-578): `\stepcounter`, no `\refstepcounter`
    let mut tokens = if steps_as_the_float(main) {
      step_hook(main)
    } else {
      Vec::new()
    };
    tokens.extend([T_CS!("\\stepcounter"), T_BEGIN!()]);
    tokens.extend(ExplodeText!(&counter_for_type(main)));
    tokens.push(T_END!());
    digest(Tokens::new(tokens))?;
  }
  set_caption_flags(
    flags
      | if flags & CAPTION != 0 {
        SUB_BELOW
      } else {
        SUB_ABOVE
      },
  );
  Ok(())
}

fn set_captype(captype: &str) -> Result<()> {
  def_macro(
    T_CS!("\\@captype"),
    None,
    Tokens::new(ExplodeText!(captype)),
    None,
  )
}

/// Inside a sub-type entered by `enter_caption_subtype`, a package's own `\def\@captype` of a main type names that
/// type's sub-type: caption keeps apart, in `\@subcaptype`, that the captions here are sub-captions.
pub fn restore_caption_subtype() -> Result<()> {
  if is_subtype(&lookup_string("lx@float@untyped")) && !in_caption_subtype() {
    let subtype = s!("sub{}", current_captype().unwrap_or_default().trim());
    set_captype(&subtype)?;
    assign_value("lx@float@untyped", subtype, Some(Scope::Local));
  }
  Ok(())
}

/// `\@captype`'s expansion, where it is defined.
pub(super) fn current_captype() -> Option<String> {
  has_meaning(&T_CS!("\\@captype"))
    .then(|| do_expand(T_CS!("\\@captype")).ok())
    .flatten()
    .map(|captype| captype.to_string())
}

/// `\@captype` is a sub-type already (`sub…`): the model's `\caption@ifsubtype` (caption.sty:346), the bindings setting
/// `\@captype`, not caption's `\@subcaptype`.
pub fn in_caption_subtype() -> bool {
  current_captype().is_some_and(|captype| is_subtype(&captype))
}

fn is_subtype(captype: &str) -> bool { captype.trim().starts_with("sub") }

/// What a caption's step leaves for the float or box that takes it: `<captype>_tags`, `_id`, `_inlist` (Perl
/// RescueCaptionCounters, latex_constructs.pool.ltxml:3203-3214) and the step's serial, `_refstep`.
const PENDING_CAPTION_PARTS: [&str; 4] = ["tags", "id", "inlist", REFSTEP];
/// The serial of the event an element is built for, on its whatsit (`Document::step_objects`); of a caption's step here.
pub(super) const REFSTEP: &str = "refstep";
/// The serial of its caption's step, on the whatsit of a float: the step's labels name the float
/// (`Document::adopt_step`).
const CAPTION_STEP: &str = "caption_step";
/// The types of the captions numbered in the innermost open float or box, in order.
const NUMBERED_CAPTIONS: &str = "lx@captions@numbered";
/// The type the innermost float began with, whatever `\@captype` became in it.
const FLOAT_TYPE: &str = "lx@float@type";

/// The innermost float is a sub-float: a `{subfigure}` or `\subcaptionbox`, whose captions are its own.
fn in_sub_float() -> bool { lookup_string(FLOAT_TYPE).starts_with("sub") }

/// The number of a sub-caption standing in a float with no sub-float around it, for the caption that follows
/// ([`note_bare_subcaption`], [`subcaption_float_props`]).
const BARE_SUBCAPTION: &str = "lx@caption@bare@sub";

/// In the group of a `\subcaption`, whose sub-type lasts to its end (subcaption.sty:240-251): a `\caption` there is
/// still the float's own, under a sub-caption's number ("(c) Main" in the PDF).
const SUBTYPE_LEAKS: &str = "lx@caption@sub@leaks";
/// The caption that comes is a `\subcaption`.
const SUBCAPTION_ASKED: &str = "lx@caption@sub@asked";

/// `\subcaption` and `\phantomsubcaption` begin; `numbered`: a caption that steps follows.
pub fn note_subcaption(numbered: bool) {
  if !in_caption_subtype() {
    assign_value(SUBTYPE_LEAKS, true, Some(Scope::Local));
  }
  assign_value(SUBCAPTION_ASKED, numbered, Some(Scope::Global));
}

/// Keeps the number of a `\caption` for what takes it: a bare sub-caption's for its own float
/// ([`note_bare_subcaption`]), any other for the float or box it is in.
pub(super) fn keep_number_of_caption(captype: &str, props: &SymHashMap<Stored>) -> Result<()> {
  let asked = remove_value(SUBCAPTION_ASKED).is_some_and(|asked| asked == Stored::Bool(true));
  match captype.strip_prefix("sub") {
    Some(main) if lookup_bool(SUBTYPE_LEAKS) && !asked && !in_sub_float() => {
      keep_caption_number(main, props)
    },
    _ => {
      keep_caption_number(captype, props)?;
      note_bare_subcaption(captype);
      Ok(())
    },
  }
}

/// Keeps the number of a caption of type `captype` for the float or box it is in.
pub(super) fn keep_caption_number(captype: &str, props: &SymHashMap<Stored>) -> Result<()> {
  // The list's extension, expanded as `\@captype` is: digested, its letters began a paragraph in the float's
  // vertical list, whose horizontal mode outlived the counters, and the caption's box then ended that paragraph with
  // a `\par` (an aas `\references` entry in a table, `perfect_kernel_batch64x::bibitem_after_a_float_reopens_the_list`).
  let inlist = do_expand(T_CS!(s!("\\ext@{captype}")))?.to_string();
  // A sectioning unit in the float's body fixed the float's id first (`pin_float_id_before_its_sectioning`).
  let pinned = remove_value(&s!("lx@float@pinned@id@{captype}"));
  let id = pinned.as_ref().or(props.get("id"));
  push_value(NUMBERED_CAPTIONS, Stored::String(pin(captype)))?;
  assign_value(&s!("{captype}_id"), id, Some(Scope::Global));
  assign_value(
    &s!("{captype}_tags"),
    props.get("tags"),
    Some(Scope::Global),
  );
  assign_value(&s!("{captype}_inlist"), inlist, Some(Scope::Global));
  assign_value(
    &s!("{captype}_{REFSTEP}"),
    refstep_in_scope().map(Stored::Int),
    Some(Scope::Global),
  );
  Ok(())
}

/// Copies the number [`keep_caption_number`] kept for a sub-caption with no sub-float around it: the caption makes
/// one ([`makes_its_subfloat`]).
pub(super) fn note_bare_subcaption(captype: &str) {
  if !lookup_bool("lx@in@float") || !captype.starts_with("sub") || in_sub_float() {
    return;
  }
  let mut bare = stored_map!("captype" => Stored::String(pin(captype)), "own_subcaption" => true, "panel_number" => true);
  for part in PENDING_CAPTION_PARTS {
    if let Some(value) = lookup_value(&s!("{captype}_{part}")) {
      bare.insert(&s!("float_{part}"), value);
    }
  }
  assign_value(
    BARE_SUBCAPTION,
    Stored::HashStored(bare),
    Some(Scope::Global),
  );
}

/// The number [`note_bare_subcaption`] copied for the caption being made (`last`: its last reader), as the
/// properties of its `\lx@@caption` and list entry.
pub(super) fn subcaption_float_props(last: bool) -> SymHashMap<Stored> {
  let props = match lookup_value(BARE_SUBCAPTION) {
    Some(Stored::HashStored(props)) => props,
    _ => return stored_map!(),
  };
  if last {
    remove_value(BARE_SUBCAPTION);
  }
  props
}

/// The id of the caption the box being built takes ([`end_caption_box`]).
pub(crate) const BOX_CAPTION_ID: &str = "lx@box@caption@id";

/// Whether a bare sub-caption makes the float that carries its number: always, but in a box that is its sub-float.
pub(super) fn makes_its_subfloat(props: &SymHashMap<Stored>) -> bool {
  props.get("own_subcaption").is_some()
    && props
      .get("float_id")
      .is_some_and(|id| id.to_string() != lookup_string(BOX_CAPTION_ID))
}

/// The mark of the sub-float a phantom sub-caption made in the box that is its sub-float, until the box takes it
/// ([`take_phantom_panel`]).
pub(crate) const PHANTOM_PANEL: &str = "_phantompanel";
/// The mark of the capture of a box that takes its caption ([`BOX_CAPTION_ID`]), while its content is built.
pub(crate) const CAPTION_CAPTURE: &str = "_captioncapture";

/// A `\phantomsubcaption`, or a sub-type's `\phantomcaption`, with no sub-float around it: the number its labels name,
/// on a sub-float that shows nothing (2008.12750), as `\subfloat{\label{…}}` makes.
pub(super) fn place_phantom_subcaption(
  document: &mut Document,
  props: &SymHashMap<Stored>,
) -> Result<()> {
  let (Some(_), Some(_), Some(captype)) = (
    props.get("own_subcaption"),
    props.get("float_id"),
    props.get("captype"),
  ) else {
    return Ok(());
  };
  let float_tag = caption_float_element(&captype.to_string());
  let resume = document.get_node().clone();
  let of_a_box = !makes_its_subfloat(props);
  let own_box = box_that_is_a_panel(document).filter(|_| of_a_box);
  // Out of a drawing, whose boxes hold `svg:g`, or a line of text: before it, so a link shows the panels (1701.04375,
  // 1905.01216, 2002.00813, 2608.26734). In a box that is its sub-float: first, where a float's number stands.
  let place = place_in_its_float(document, box_holds_its_main_float(props))
    .filter(|(_, float, drawn)| {
      (*drawn || of_a_box && own_box.is_none())
        && (float.has_attribute(CAPTION_CAPTURE) || document::can_contain(float, float_tag))
    })
    .map(|(holder, float, _)| (float, Some(holder), false))
    .or_else(|| own_box.map(|own_box| (own_box.clone(), own_box.get_first_child(), true)));
  if let Some((parent, next, marked)) = place {
    document.set_node(&parent);
    let mut panel = open_caption_float(document, float_tag, props)?;
    if marked {
      panel.set_attribute(PHANTOM_PANEL, "true")?;
    }
    document.close_element(float_tag)?;
    document.set_node(&resume);
    if let Some(mut next) = next {
      panel.unlink();
      next.add_prev_sibling(&mut panel)?;
    }
  } else if caption_can_float(document, float_tag) {
    let save = document.float_to_element(float_tag, true)?;
    open_caption_float(document, float_tag, props)?;
    document.close_element(float_tag)?;
    if let Some(save) = save {
      document.set_node(&save);
    }
  }
  Ok(())
}

/// The float around the insertion point, its child there, and whether a drawing (`svg:*`, a LaTeX picture's
/// `ltx:picture` and `ltx:g`) is between. With `of_box` that float is the box being built, still a capture.
fn place_in_its_float(document: &Document, of_box: bool) -> Option<(Node, Node, bool)> {
  let mut node = document.get_element()?;
  let mut drawn = false;
  loop {
    drawn |= with(document::get_node_qname(&node), |q| {
      q.starts_with("svg:") || q == "ltx:picture" || q == "ltx:g"
    });
    let parent = node
      .get_parent()
      .filter(|parent| parent.get_type() == Some(NodeType::ElementNode))?;
    if is_panel_float(&parent) || of_box && parent.has_attribute(CAPTION_CAPTURE) {
      return Some((node, parent, drawn));
    }
    node = parent;
  }
}

/// Whether the box being built has the caption of the float this sub-caption is a part of, and so becomes that float (a
/// minipage around the drawing and its `\caption`).
fn box_holds_its_main_float(props: &SymHashMap<Stored>) -> bool {
  let of_box = lookup_string(BOX_CAPTION_ID);
  !of_box.is_empty()
    && props.get("float_id").is_some_and(|id| {
      id.to_string()
        .strip_prefix(&of_box)
        .is_some_and(|rest| rest.starts_with('.'))
    })
}

/// The capture of the box being built, where it stands by itself in a float or a table's cell: no line of text or frame
/// around it.
fn box_that_is_a_panel(document: &Document) -> Option<Node> {
  let is_capture = |node: &Node| {
    node.get_type() == Some(NodeType::ElementNode)
      && document::get_node_qname(node) == pin!("ltx:_CaptureBlock_")
  };
  let own_box = std::iter::successors(document.get_element(), Node::get_parent)
    .find(|node| is_capture(node) && !node.has_attribute(ALIGNING_CAPTURE))?;
  std::iter::successors(own_box.get_parent(), Node::get_parent)
    .find(|node| !is_capture(node))
    .filter(|context| {
      is_panel_float(context) || document::get_node_qname(context) == pin!("ltx:td")
    })
    .map(|_| own_box)
}

fn is_panel_float(node: &Node) -> bool {
  node.get_type() == Some(NodeType::ElementNode)
    && with(document::get_node_qname(node), |q| {
      PANEL_FLOATS.contains(&q)
    })
}

/// The panel of the phantom sub-caption just built in a box: the figure the box became, which takes that one's number, id
/// and labels (the box is the sub-float, as with a `\subcaption`: subcaption.sty:240-252), else its empty sub-float.
pub(crate) fn take_phantom_panel(document: &mut Document) -> Result<Option<Node>> {
  let Some(float) =
    std::iter::successors(document.get_element(), Node::get_parent).find(is_panel_float)
  else {
    return Ok(None);
  };
  let marked = s!("descendant::*[@{PHANTOM_PANEL}]");
  let Some(mut phantom) = document.findnodes(&marked, Some(&float)).into_iter().next() else {
    return Ok(None);
  };
  phantom.remove_attribute(PHANTOM_PANEL)?;
  match phantom.get_parent() {
    Some(mut panel) if panel != float && is_panel_float(&panel) => {
      merge_float(document, &mut panel, phantom)?;
      Ok(Some(panel))
    },
    // (the box's figure took it as it closed, `collapse_float`)
    _ => Ok(Some(phantom)),
  }
}

/// Opens the float of a caption no float holds: its element, id, list, tags and the step its labels name.
pub(super) fn open_caption_float(
  document: &mut Document,
  float_tag: &str,
  props: &SymHashMap<Stored>,
) -> Result<Node> {
  let mut attrs = string_map!();
  for (name, prop) in [("xml:id", "float_id"), ("inlist", "float_inlist")] {
    if let Some(value) = props.get(prop).map(|value| value.to_string())
      && !value.trim().is_empty()
    {
      attrs.insert(name.to_string(), value);
    }
  }
  // (a float a caption makes in a box is set where the box stands: `IN_PLACE_FLOAT`)
  attrs.insert(IN_PLACE_FLOAT.to_string(), "true".to_string());
  let float = document.open_element(float_tag, Some(attrs), None)?;
  if let Some(Stored::Int(step)) = props.get("float_refstep") {
    document.adopt_step(*step, StepKind::Caption, &float);
  }
  if let Some(Stored::Digested(tags)) = props.get("float_tags") {
    document.absorb(tags, None)?;
  }
  Ok(float)
}

/// The mark of the float a bare sub-caption made, until its content is in it ([`fill_bare_subfloats`]).
pub(super) const CAPTION_ONLY: &str = "_captiononly";
/// The mark of a float set as a paragraph of its own, whatever its width: a bare sub-caption's, whose caption ends the
/// paragraph before it and is one itself.
pub(super) const OWN_PARAGRAPH: &str = "_ownparagraph";

/// Each float a bare sub-caption made takes the content its caption stands with in `float`'s vertical list: what is
/// before it, since the previous caption, where the captions stand below ([`shows_a_panel`]); else what follows it, up
/// to the next. The one caption of a `float` with no number is `float`'s. 2103.14886, 2002.02531, 2108.13066.
fn fill_bare_subfloats(
  document: &mut Document,
  float: &mut Node,
  whatsit: Option<&Digested>,
) -> Result<()> {
  let is_bare = |node: &Node| node.has_attribute(CAPTION_ONLY);
  if !float.get_child_elements().iter().any(is_bare) {
    return Ok(());
  }
  let numbered = float.get_child_elements().iter().any(|child| {
    with(document::get_node_qname(child), |q| {
      q == "ltx:tags" || q == "ltx:caption"
    })
  });
  // The list, cut at each caption, column marker and panel with a number of its own.
  let mut runs: Vec<Vec<Node>> = vec![Vec::new()];
  let mut bare: Vec<(Node, usize)> = Vec::new();
  for child in float.get_child_nodes() {
    if is_bare(&child) {
      bare.push((child, runs.len()));
      runs.push(Vec::new());
    } else if ends_a_run(&child) {
      runs.push(Vec::new());
    } else if !holds_only_its_number(&child)
      && let Some(run) = runs.last_mut()
    {
      // (a panel that shows nothing is the float's, not the content of the caption after it)
      run.push(child);
    }
  }
  if let ([(only, _)], false) = (bare.as_mut_slice(), numbered) {
    for mark in [CAPTION_ONLY, OWN_PARAGRAPH] {
      only.remove_attribute(mark)?;
    }
    return merge_float(document, float, only.clone());
  }
  let holds_content = |run: &[Node]| {
    run.iter().any(|node| match node.get_type() {
      Some(NodeType::ElementNode) => {
        document::get_node_qname(node) != pin!("ltx:break") && !holds_only_its_number(node)
      },
      Some(NodeType::TextNode) => !node.get_content().trim().is_empty(),
      _ => false,
    })
  };
  // (a text or rule over the first caption is no panel where a table follows the last one)
  let above = holds_content(&runs[bare[0].1 - 1])
    && (shows_a_panel(document, &runs[bare[0].1 - 1])
      || !shows_a_panel(document, &runs[bare[bare.len() - 1].1]));
  for (mut subfloat, after) in bare {
    let run = &runs[if above { after - 1 } else { after }];
    let fits = run.iter().all(|node| {
      node.get_type() != Some(NodeType::ElementNode)
        || document::can_contain_qsym(
          document::get_node_qname(&subfloat),
          document::get_node_qname(node),
        )
    });
    if !holds_content(run) || !fits {
      continue;
    }
    let caption = subfloat
      .get_child_elements()
      .into_iter()
      .find(|child| document::get_node_qname(child) != pin!("ltx:tags"));
    for node in run {
      let mut node = node.clone();
      node.unlink();
      match caption.clone().filter(|_| above) {
        Some(mut caption) => caption.add_prev_sibling(&mut node)?,
        None => subfloat.add_child(&mut node)?,
      }
    }
    subfloat.remove_attribute(CAPTION_ONLY)?;
    arrange_float(document, &mut subfloat, whatsit)?;
  }
  Ok(())
}

/// Whether a run of a float's content has an image, a drawing, a table, a listing or a display in it.
fn shows_a_panel(document: &mut Document, run: &[Node]) -> bool {
  const SHOWN: &str = "descendant-or-self::*[self::ltx:graphics or self::ltx:picture or self::svg:svg or self::ltx:tabular \
                       or self::ltx:listing or self::ltx:verbatim or self::ltx:equation]";
  run
    .iter()
    .any(|node| !document.findnodes(SHOWN, Some(node)).is_empty())
}

/// Whether what a bare sub-caption is of ends at `node`: another caption, a column's end, a panel with a number.
fn ends_a_run(node: &Node) -> bool {
  if node.get_type() != Some(NodeType::ElementNode) {
    return false;
  }
  let qname = document::get_node_qname(node);
  is_column_marker(node)
    || (qname != pin!("ltx:break") && is_panel_break_name(qname))
    || (with(qname, |q| PANEL_FLOATS.contains(&q))
      && !holds_only_its_number(node)
      && node
        .get_child_elements()
        .iter()
        .any(|child| document::get_node_qname(child) == pin!("ltx:tags")))
}

/// A `ltx:figure`, `ltx:table` or `ltx:float` closes (Perl's afterClose hooks BuildPanelsAndID and collapseFloat).
pub(super) fn close_float(
  document: &mut Document,
  node: &mut Node,
  whatsit: Option<&Digested>,
  id_prefix: &str,
) -> Result<()> {
  if let Some(Stored::Int(step)) = whatsit
    .and_then(|w| w.get_property(CAPTION_STEP))
    .as_deref()
  {
    document.adopt_step(*step, StepKind::Caption, node);
  }
  fill_bare_subfloats(document, node, whatsit)?;
  document.generate_id(node, id_prefix)?;
  arrange_float(document, node, whatsit)
}

fn arrange_float(
  document: &mut Document,
  node: &mut Node,
  whatsit: Option<&Digested>,
) -> Result<()> {
  let layout = arrange_panels(document, node, whatsit)?;
  collapse_float(document, node)?;
  annotate_panel_grid(document, node, &layout)
}

/// The float element of a caption of type `captype`; a sub-caption's is its parent type's.
pub(crate) fn caption_float_element(captype: &str) -> &'static str {
  match captype.strip_prefix("sub").unwrap_or(captype) {
    "figure" => "ltx:figure",
    "table" => "ltx:table",
    _ => "ltx:float",
  }
}

/// A caption's list entry, typeset before the caption: a copy, so a `\hypertarget` in both is the caption's (1607.05979).
pub(super) fn absorb_list_entry(document: &mut Document, body: Option<&Digested>) -> Result<()> {
  let entry = document.open_element("ltx:toccaption", None, None)?;
  if let Some(body) = body {
    document.absorb(body, None)?;
  }
  for mut anchor in document.findnodes(".//ltx:anchor[@xml:id]", Some(&entry)) {
    if let Some(id) = anchor.get_attribute_ns("id", XML_NS) {
      document.unrecord_id(&id);
      remove_xml_id(&mut anchor);
    }
  }
  document.close_element("ltx:toccaption")?;
  Ok(())
}

/// The captions numbered so far in the innermost float or box, taken out of the way of the one that begins in it (of
/// `float_type`, if a float); Perl's one global slot per type gave the inner float the outer number (KNOWN_PERL_ERRORS
/// #395; 2605.26653). Guard `perfect_kernel_batch57::nested_float_keeps_the_outer_caption`.
fn set_aside_captions(float_type: Option<&str>) -> Stored {
  let mut outer = stored_map!();
  let numbered = numbered_captions();
  let current = current_captype().map(|captype| captype.trim().to_string());
  let sub = current.as_ref().map(|captype| s!("sub{captype}"));
  let types = current
    .iter()
    .chain(sub.iter())
    .chain(numbered.iter())
    .map(String::as_str)
    .chain(float_type);
  for captype in types {
    for part in PENDING_CAPTION_PARTS {
      let key = pin(s!("{captype}_{part}"));
      if let Some(pending) = remove_value_sym(key) {
        outer.0.insert(key, pending);
      }
    }
  }
  if let Some(numbered) = remove_value(NUMBERED_CAPTIONS) {
    outer.insert(NUMBERED_CAPTIONS, numbered);
  }
  Stored::HashStored(outer)
}

/// The captions [`set_aside_captions`] took are back; `keep`: where the float or box left one of its own, that stands.
fn give_back_captions(outer: Option<Stored>, keep: bool) -> Result<()> {
  let Some(Stored::HashStored(mut outer)) = outer else {
    return Ok(());
  };
  if let Some(Stored::VecDequeStored(mut numbered)) = outer.0.remove(&pin(NUMBERED_CAPTIONS)) {
    if let Some(own) = lookup_vecdeque(NUMBERED_CAPTIONS) {
      numbered.extend(own);
    }
    assign_value(
      NUMBERED_CAPTIONS,
      Stored::VecDequeStored(numbered),
      Some(Scope::Global),
    );
  }
  for (key, pending) in outer {
    if !(keep && with(key, lookup_value).is_some()) {
      assign_value_sym(key, pending, Some(Scope::Global));
    }
  }
  Ok(())
}

fn numbered_captions() -> Vec<String> {
  lookup_vecdeque(NUMBERED_CAPTIONS)
    .map(|types| types.iter().map(ToString::to_string).collect())
    .unwrap_or_default()
}

/// The float's own group keeps the enclosing float's captions here while it is open.
const OUTER_CAPTIONS: &str = "lx@float@outer@caption";
/// The captions the boxes open in a float set aside (`begin_caption_box`), innermost last.
const BOX_OUTER_CAPTIONS: &str = "lx@box@outer@captions";
/// How many boxes were open when the float began.
const BOX_DEPTH_AT_FLOAT: &str = "lx@float@box@depth";

/// A float of `float_type` begins: its captions are its own ([`set_aside_captions`]).
pub(super) fn begin_float_captions(float_type: &str) {
  begin_object();
  assign_value(
    OUTER_CAPTIONS,
    set_aside_captions(Some(float_type)),
    Some(Scope::Local),
  );
  assign_value(FLOAT_TYPE, float_type.to_string(), Some(Scope::Local));
  // The boxes open in this float end before it does; `end_float_captions` unwinds any whose end an error recovery skipped.
  assign_value(
    BOX_DEPTH_AT_FLOAT,
    Stored::Int(caption_box_depth() as i64),
    Some(Scope::Local),
  );
}

/// The type of the float that ends: `\@captype` as its body left it (a `\captionsetup{type=table}` in a figure makes it
/// a table), but not the sub-type a `\subcaption` set in it.
pub(super) fn ending_float_type() -> String {
  let captype = digest(T_CS!("\\@captype"))
    .map(|d| d.to_string())
    .unwrap_or_default();
  match captype.strip_prefix("sub") {
    Some(main) if !in_sub_float() => main.to_string(),
    _ => captype,
  }
}

/// The float takes the number of its caption of type `captype`; the enclosing float's captions are back.
pub(super) fn end_float_captions(captype: &str, whatsit: &mut Whatsit) -> Result<()> {
  rescue_caption_counters(captype, whatsit);
  if let Some(begun) = object_begun() {
    whatsit.set_property(REFSTEP, Stored::Int(begun));
  }
  if let Some(step) = remove_value(&s!("{captype}_{REFSTEP}")) {
    whatsit.set_property(CAPTION_STEP, step);
  }
  set_aside_captions(None);
  give_back_captions(remove_value(OUTER_CAPTIONS), false)
}

fn caption_box_depth() -> usize {
  lookup_vecdeque(BOX_OUTER_CAPTIONS).map_or(0, |stack| stack.len())
}

/// A box begun in the float whose end an error recovery skipped (a minipage closed by `\end{figure}`) gives back the
/// captions it set aside, where no later caption has set its own.
pub(super) fn unwind_caption_boxes() -> Result<()> {
  while caption_box_depth() > lookup_int(BOX_DEPTH_AT_FLOAT).max(0) as usize {
    give_back_captions(pop_value(BOX_OUTER_CAPTIONS)?, true)?;
  }
  Ok(())
}

/// A box (`{minipage}`, `\parbox`) begun in a float sets the float's captions aside: it is a group (latex.ltx
/// `\@iiiminipage`), so a caption in it, and the `\@currentlabel` it sets, are the box's own. Perl's captioned boxes all
/// read the float's last number (TeX_Box.pool.ltxml:449-519). [`end_caption_box`] gives the float its state back.
pub fn begin_caption_box() -> Result<()> {
  push_value(BOX_OUTER_CAPTIONS, set_aside_captions(None))
}

/// The end of a box `begin_caption_box` began: the number of the box's caption becomes its properties
/// `caption_tags`, `caption_id`, `caption_inlist` and `caption_type` (`insert_block_in_paragraph` makes the box that
/// caption's float panel), and the float's captions are back.
pub fn end_caption_box(whatsit: &mut Whatsit) -> Result<()> {
  // A box in math (a minipage in an `array` cell) leaves its caption to the float, as before: the ids made in math
  // are the math's own, and the float's must exist when they are made.
  let in_math = lookup_bool("IN_MATH");
  if lookup_bool("lx@in@float")
    && !in_math
    && let Some(captype) = box_caption_type()
  {
    for part in PENDING_CAPTION_PARTS {
      if let Some(pending) = remove_value(&s!("{captype}_{part}")) {
        whatsit.set_property(&s!("caption_{part}"), pending);
      }
    }
    // (a sub-caption's box is a panel with a number, kept apart from its float: `collapse_float`)
    if is_subtype(&captype) {
      whatsit.set_property("panel_number", true);
    }
    whatsit.set_property("caption_type", Stored::String(pin(&captype)));
  }
  give_back_captions(pop_value(BOX_OUTER_CAPTIONS)?, in_math)
}

/// The type of the caption a box is the float of: its float's type, else the type a caption in it was given
/// (`\captionsetup{type=table}`, `\captionof{table}`), else the sub-type of its only sub-caption, as `{subfigure}` is
/// that minipage (subcaption.sty:97-108); one with two (2008.05644) holds two sub-floats.
fn box_caption_type() -> Option<String> {
  let numbered = numbered_captions();
  let own = current_captype()?.trim().to_string();
  std::iter::once(&own)
    .chain(numbered.iter().filter(|t| !t.starts_with("sub")))
    .chain(
      numbered.iter().filter(|t| {
        t.starts_with("sub") && numbered.iter().filter(|other| other == t).count() == 1
      }),
    )
    .find(|captype| has_value(&s!("{captype}_id")))
    .cloned()
}

/// A sectioning unit in a float's body (OXIDIZED_DESIGN_DIVERGENCES #189) steps the section counters the float's id is
/// made within: the id is fixed first, once per float, and its caption takes it (`keep_caption_number`).
/// Repro sectioning-frontmatter/sections_inside_floats_keep_number_id_and_ref.
pub fn pin_float_id_before_its_sectioning() -> Result<()> {
  if !lookup_bool("lx@in@float") {
    return Ok(());
  }
  let captype = do_expand(T_CS!("\\@captype"))?.to_string();
  let key = s!("lx@float@pinned@id@{captype}");
  // Nothing to fix when the float already has its id: its caption ran.
  if captype.is_empty()
    || has_value(&key)
    || if_condition(&T_CS!("\\iflx@donecaption"))
      .unwrap_or(None)
      .unwrap_or(false)
  {
    return Ok(());
  }
  // The id the caption's step would make now: `\the<counter>@ID` with `\@<counter>@ID` at the counter's next value
  // (`step_counter`; its value, when a sub-float stepped it ahead), in a group, so neither the counter nor the
  // definition moves.
  let counter = lookup_mapping("counter_for_type", &captype)
    .map(|c| c.to_string())
    .unwrap_or_else(|| captype.clone());
  // A float type with no counter has no numbered id to fix.
  if lookup_register(&s!("\\c@{counter}"), Vec::new())
    .ok()
    .flatten()
    .is_none()
  {
    return Ok(());
  }
  let next = counter_value(&counter)?.value_of() + i64::from(caption_steps());
  bgroup();
  def_macro(
    T_CS!(s!("\\@{counter}@ID")),
    None,
    Tokens::new(Explode!(next)),
    None,
  )?;
  let id = digest_literal(T_CS!(s!("\\the{counter}@ID")));
  egroup()?;
  assign_value(
    &key,
    Stored::String(pin(clean_id(&id?.to_string()))),
    Some(Scope::Global),
  );
  Ok(())
}
