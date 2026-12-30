use std::{borrow::Cow, fmt, rc::Rc};

use libxml::tree::Node;

use crate::{
  BoxOps, Digested,
  common::{arena::SymHashMap, error::*, font::Font, locator::Locator, object::Object},
  definition::{
    BeforeDigestClosure, ConstructionClosure, Definition, DigestionClosure, FontDirective,
    PropertiesClosure, ReplacementClosure, Reversion, SizingClosure,
  },
  document::Document,
  parameter::Parameters,
  state::*,
  stomach::digest_captured_body,
  token::*,
  tokens::Tokens,
  whatsit::Whatsit,
};

/// A `--source-map` construct's source extent: the union (first `from` → last
/// `to`) of its children's spans, or `None` if none carries a position (the
/// caller then falls back to the gullet locator). docs/performance/SOURCE_PROVENANCE.md §3.1.
fn assemble_locator(args: &[Option<Digested>]) -> Option<Locator> {
  args
    .iter()
    .flatten()
    .filter_map(child_span)
    .reduce(|a, b| Locator::new_range(a, b).unwrap_or(a))
}

/// A child's located span: its own `get_locator()` if set, else — under
/// `token-locators` — recovered from the per-token origin handles still riding
/// its reverted tokens. (Origins survive revert/re-digest; `get_locator` merely
/// fails to aggregate undigested/composite content — §3.1.3.) Off the feature,
/// only `get_locator` is consulted (byte-identical behavior).
///
/// `pub` so out-of-band construction paths that open an element *around*
/// already-digested content — e.g. `insert_frontmatter` building `<ltx:title>`
/// from the stored, deferred `\title{…}` boxes — can recover the same span and
/// feed it to `Document::set_current_box_locator`.
pub fn child_span(d: &Digested) -> Option<Locator> {
  if let Some(l) = d.get_locator().filter(|l| l.from_line != 0) {
    return Some(l);
  }
  #[cfg(feature = "token-locators")]
  {
    let reverted = d.revert().ok()?;
    let origins: Vec<TokenStart> = reverted
      .unlist_ref()
      .iter()
      .filter_map(|t| get_token_origin(t.loc))
      .collect();
    // Prefer genuine (read-from-source) origins: a macro's structural body
    // literals carry an *inherited* origin (its call site) and must not widen
    // the content-exact span of its real arguments. Fall back to the inherited
    // origins only when nothing genuine was recovered — that is the
    // origin-less expansion case (`\today`), where the invocation point is the
    // only source position there is. See docs/performance/SOURCE_PROVENANCE.md §3.1.3.
    let span = |it: &mut dyn Iterator<Item = &TokenStart>| {
      it.map(|o| {
        crate::common::arena::with(o.source, |s| Locator::new(s, o.line, o.col, o.line, o.col))
      })
      .reduce(|a, b| Locator::new_range(a, b).unwrap_or(a))
    };
    span(&mut origins.iter().filter(|o| !o.inherited))
      .or_else(|| span(&mut origins.iter().filter(|o| o.inherited)))
  }
  #[cfg(not(feature = "token-locators"))]
  {
    None
  }
}

/// The TeX group an environment's begin code leaves open for its end code, in tex.web's group codes (§269):
/// none (`\trivlist`, `\list`: the bare `\X` opens no group at all), a `semi_simple_group` (`\begingroup`, or a
/// nested `\begin`: setspace's `spacing`, lscape's `landscape`, `multicols`, beamer's blocks), or a box group (a
/// `\vbox\bgroup`/`\hbox\bgroup`/`\color@hbox`: a float's `\@xfloat`, latex.ltx:17421-17479; `\minipage`, :16310).
/// §1063 `end_group` against a `semi_simple_group` just unsaves; against a box group it is `off_save`'s "Missing }
/// inserted" (§1064). `}` against a `semi_simple_group` is §1069 `extra_right_brace` ("Extra }, or forgotten
/// \endgroup"); against a box group §1068 packages the box, with no error there, and TeX reports the mismatch later.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TexGroup {
  /// no group of its own
  #[default]
  None,
  /// a `\begingroup` (`semi_simple_group`)
  SemiSimple,
  /// a box or colour group
  Box,
}

impl TexGroup {
  /// The name stored on the environment's frame (`lx@env@tex@group`) and in a binding's run-time override.
  pub fn as_str(self) -> &'static str {
    match self {
      TexGroup::None => "none",
      TexGroup::SemiSimple => "semi_simple",
      TexGroup::Box => "box",
    }
  }

  /// The kind named by [`TexGroup::as_str`]; `None` for anything else.
  pub fn from_name(name: &str) -> Option<TexGroup> {
    match name {
      "none" => Some(TexGroup::None),
      "semi_simple" => Some(TexGroup::SemiSimple),
      "box" => Some(TexGroup::Box),
      _ => None,
    }
  }
}

/// configuration for creating a new Constructor
#[derive(Clone)]
pub struct ConstructorOptions {
  /// number of arguments (if any)
  pub nargs:            Option<usize>,
  /// bouded mode (default: false)
  pub bounded:          bool,
  /// begin a named mode
  pub mode:             Option<String>,
  /// a `SizingClosure` to estimate the size of the digested box
  pub sizer:            Option<SizingClosure>,
  /// custom code to run immediately before the digestion phase
  pub before_digest:    Vec<BeforeDigestClosure>,
  /// custom code to run immediately after the digestion phase
  pub after_digest:     Vec<DigestionClosure>,
  /// custom code to run immediately before the construction phase
  pub before_construct: Vec<ConstructionClosure>,
  /// custom code to run immediately after the construction phase
  pub after_construct:  Vec<ConstructionClosure>,

  /// switch to horizontal mode before digesting (Perl: enterHorizontal => 1)
  pub enter_horizontal: bool,
  /// switch to vertical mode before digesting (Perl: leaveHorizontal => 1)
  pub leave_horizontal: bool,

  // environment-specific
  /// requires to be used in math mode
  pub require_math:       bool,
  /// forbids use in math mode
  pub forbid_math:        bool,
  /// custom directives for computing box properties
  pub properties:         PropertiesClosure,
  /// should it capture the body as `#body` (default: false)
  pub capture_body:       bool,
  /// environment-specific: the TeX group the LaTeX source's begin code leaves open for its end code
  /// ([`TexGroup`]), which decides whether a plain closer of an enclosing group meeting the environment is a TeX
  /// error (stomach.rs `close_environment_frame`)
  pub tex_group:          TexGroup,
  /// specify a font to use, or instructions how to compute which font to use
  pub font:               Option<FontDirective>,
  /// custom code to run as digestion begins
  pub after_digest_begin: Vec<DigestionClosure>,
  /// custom code to run just before digestion ends
  pub before_digest_end:  Vec<BeforeDigestClosure>,
  /// custom code to run after `#body` has been digested
  pub after_digest_body:  Vec<DigestionClosure>,
  /// provide tokens to revert to, or custom code for computing them
  pub reversion:          Option<Reversion>,
  /// Local/Global scope of installing this definition (default: Local)
  pub scope:              Option<Scope>,
  /// is this a robust command sequence (default: false)
  pub robust:             bool,
  /// lock the definition for raw TeX overrides (default: false)
  pub locked:             bool,
  /// alternative (command sequence) name, used for reversion
  pub alias:              Option<String>,
  /// The constructor is TeX's `\halign` primitive or a binding's stand-in for it ([`Constructor::halign_primitive`]).
  pub halign_primitive:   bool,
  /// The XML template its replacement was compiled from, when it is a literal one ([`Constructor::template`]).
  pub template:           Option<&'static str>,
  /// The half of a pair its opener began that its close ends, run when a digestion Fatal closes it instead
  /// ([`Constructor::salvage_close`]).
  pub salvage_close:      Vec<DigestionClosure>,
}
impl Default for ConstructorOptions {
  fn default() -> Self {
    ConstructorOptions {
      nargs:              None,
      bounded:            false,
      before_digest:      vec![],
      after_digest:       vec![],
      before_construct:   vec![],
      after_construct:    vec![],
      mode:               None,
      enter_horizontal:   false,
      leave_horizontal:   false,
      // environment-specific
      require_math:       false,
      forbid_math:        false,
      properties:         Rc::new(|_whatsit| Ok(SymHashMap::default())),
      capture_body:       false,
      tex_group:          TexGroup::None,
      font:               None,
      after_digest_begin: vec![],
      before_digest_end:  vec![],
      after_digest_body:  vec![],
      scope:              None,
      robust:             false,
      locked:             false,
      alias:              None,
      reversion:          None,
      sizer:              None,
      halign_primitive:   false,
      template:           None,
      salvage_close:      vec![],
    }
  }
}
impl fmt::Debug for ConstructorOptions {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(
      f,
      "\nConstructorOptions {{nargs:{:?}, bounded:{:?}, mode:{:?}, \n\tbefore_digest:{:?}, \
       after_digest_begin:{:?}, before_digest_end:{:?},\n\tafter_digest:{:?}, \
       after_digest_body:{:?}, before_construct:{:?}, after_construct:{:?},\n\trequire_math:{:?}, \
       forbid_math:{:?}, capture_body:{:?}, scope:{:?},\n\tlocked:{:?}, alias:{:?} }}\n",
      self.nargs,
      self.bounded,
      self.mode,
      self.before_digest.len(),
      self.after_digest_begin.len(),
      self.before_digest_end.len(),
      self.after_digest.len(),
      self.after_digest_body.len(),
      self.before_construct.len(),
      self.after_construct.len(),
      self.require_math,
      self.forbid_math,
      self.capture_body,
      self.scope,
      self.locked,
      self.alias
    )
  }
}

#[derive(Clone)]
pub struct Constructor {
  pub cs:                Token,
  pub nargs:             Option<usize>,
  pub paramlist:         Option<Parameters>,
  pub replacement:       Option<ReplacementClosure>,
  pub sizer:             Option<SizingClosure>,
  pub before_digest:     Vec<BeforeDigestClosure>,
  pub after_digest:      Vec<DigestionClosure>,
  pub before_construct:  Vec<ConstructionClosure>,
  pub after_construct:   Vec<ConstructionClosure>,
  pub properties:        PropertiesClosure,
  pub capture_body:      bool,
  // environment-specific
  pub after_digest_body: Vec<DigestionClosure>,
  pub reversion:         Option<Reversion>,
  pub alias:             Option<String>,
  pub origin:            crate::definition::origin::DefinitionOrigin,
  /// The mode options `def_constructor` compiled into `before_digest` (K13).
  pub declared_mode:     Option<crate::definition::DeclaredMode>,
  /// The `font` option `def_constructor` compiled into `before_digest` ([`Definition::declared_font`]).
  pub font:              Option<FontDirective>,
  /// TeX's `\halign` primitive (tex_tables.rs) or a binding's stand-in that takes its place (pgfsys-latexml's SVG
  /// matrix `\lxSVG@halign`): what a document's `\halign` macro ends with when it is run before an alignment the
  /// bindings build (latexml_engine tex_tables.rs `run_halign_redefinition_prelude`), under whatever name it was saved.
  pub halign_primitive:  bool,
  /// The XML template its replacement was compiled from, when it is a literal one (`DefConstructor!` with a string
  /// replacement); none for a closure replacement or a constructor made at run time. Read by
  /// [`Definition::replacement_template`].
  pub template:          Option<&'static str>,
  /// An environment's opener (`\begin{X}`, the bare `\X`): its end's token (`\end{X}`, `\endX`) and the
  /// `after_digest` hooks its binding gave that end, without the end's mode or group closer. A digestion Fatal in its
  /// body closes the body with that end's trailer, run through these hooks, then ends its mode as `end_mode` would (OD
  /// #251, #1237; `def_environment`).
  pub salvage_end:       Option<(Token, Vec<DigestionClosure>)>,
  /// Run on its whatsit when a digestion Fatal ends its body or last argument (OD #251), where its close would run
  /// them: the end of a pair its opener began (`end_caption_box` for `begin_caption_box`), never its other close code.
  pub salvage_close:     Vec<DigestionClosure>,
}
impl Default for Constructor {
  fn default() -> Self {
    Constructor {
      origin:            crate::definition::origin::current_origin(),
      cs:                T_CS!("Constructor"),
      nargs:             None,
      paramlist:         None,
      replacement:       None,
      before_digest:     vec![],
      after_digest:      vec![],
      before_construct:  vec![],
      after_construct:   vec![],
      properties:        Rc::new(|_whatsit| Ok(SymHashMap::default())),
      capture_body:      false,
      after_digest_body: vec![],
      reversion:         None,
      alias:             None,
      sizer:             None,
      declared_mode:     None,
      font:              None,
      halign_primitive:  false,
      template:          None,
      salvage_end:       None,
      salvage_close:     vec![],
    }
  }
}
impl fmt::Debug for Constructor {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(
      f,
      "\nConstructor {{
        cs:{:?}
        nargs:{:?}
        paramlist:{:?}
        replacement:{:?}
        before_digest:{:?}
        after_digest:{:?}
        before_construct:{:?}
        after_construct:{:?}
        capture_body:{:?}
        after_digest_body:{:?}
        reversion:{:?}
        alias:{:?}
        sizer:{:?} }}\n",
      self.cs,
      self.nargs,
      self.paramlist,
      self.replacement.is_some(),
      self.before_digest.len(),
      self.after_digest.len(),
      self.before_construct.len(),
      self.after_construct.len(),
      self.capture_body,
      self.after_digest_body.len(),
      self.reversion.is_some(),
      self.alias,
      self.sizer.is_some(),
    )
  }
}

impl PartialEq for Constructor {
  fn eq(&self, other: &Constructor) -> bool { self.cs == other.cs }
}

impl fmt::Display for Constructor {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(
      f,
      "{}",
      <Self as Definition>::stringify_type(self, "Constructor")
    )
  }
}
impl Object for Constructor {
  fn stringify(&self) -> String { <Self as Definition>::stringify_type(self, "Constructor") }
}
impl Constructor {
  /// Digest through the `Rc<Constructor>` the state table already holds, instead
  /// of deep-cloning the definition for every invocation.
  ///
  /// Every Whatsit keeps a back-reference to the definition that built it
  /// ([`Whatsit::definition`]), and [`Definition::invoke_primitive`] fills that
  /// slot with `Rc::new(self.clone())` — a **fresh deep clone per invocation**,
  /// carrying the `Parameters` and all three `Vec<Rc<dyn Fn…>>` hook lists with
  /// it. Those clones are not transient: a Whatsit lives in the digested tree
  /// for the whole Build, so a document retains one private copy of the
  /// constructor per construct it uses. Measured with dhat (2026-07-29, debug
  /// profile, math-dense fixture): the `Rc<Constructor>` itself was 1,215 blocks
  /// / 349,920 B — an exact 1:1 with the 1,215 constructor invocations — plus
  /// 3,638 blocks / 314,816 B inside `<Constructor as Clone>::clone` for the
  /// parameters and hook vectors.
  ///
  /// The state table's entry is `Stored::Constructor(Rc<Constructor>)`
  /// (`common/store.rs`), so the invoker is already holding a shareable handle;
  /// passing it through turns that whole per-invocation cost into a refcount
  /// bump. Sharing is sound because the definition is immutable once installed —
  /// nothing calls `Rc::get_mut` on it, and `PartialEq for Whatsit` compares
  /// definitions **by value** (`*self.definition == *other.definition`), so a
  /// shared handle compares exactly as a private clone did.
  pub fn invoke_primitive_shared(me: &Rc<Constructor>) -> Result<Vec<Digested>> {
    me.digest_to_whatsit(Rc::clone(me) as Rc<dyn Definition>)
  }

  /// The body of constructor digestion, parameterized by the handle to install
  /// as the Whatsit's [`Whatsit::definition`] back-reference.
  fn digest_to_whatsit(&self, definition: Rc<dyn Definition>) -> Result<Vec<Digested>> {
    Debug!("invoke_primitive for {:?}", self.get_cs());
    // Call any `Before' code.
    // TODO: profiling / tracing
    // let profiled = state!().lookup_value("PROFILING") && ($LaTeXML::CURRENT_TOKEN || $$self{cs});
    // let tracing = state!().lookup_value("tracingcommands");
    // LaTeXML::Definition::startProfiling($profiled, "digest") if $profiled;

    // Where a declared `enter_horizontal` leaves TeX: in a paragraph (unrestricted horizontal
    // mode) when met in vertical mode, which begins one (tex.web §1091 `new_graf`), or inside a
    // paragraph already; in a restricted box or math it is a no-op (arXiv 2605.20645's
    // `\rotatebox{90}{\parbox…}`). A box that is paragraph material may need to open that
    // paragraph in the document (`insert_block_in_paragraph`, latexml_engine).
    let in_paragraph = self.declared_mode.is_some_and(|mode| mode.enter_horizontal) && {
      let mode = lookup_mode();
      mode == crate::pin!("horizontal")
        || crate::common::arena::with(mode, |mode| mode.ends_with("vertical"))
    };
    // An inline block (a note, a minipage, a `\vbox`) set in a paragraph is an item of its line (`repack_paragraph`).
    let in_hlist = lookup_mode() == crate::pin!("horizontal")
      && self
        .declared_mode
        .and_then(|declared| declared.mode)
        .is_some_and(|mode| mode == crate::pin!("inline_internal_vertical"));
    // (where the box lists of its arguments and body open: a Fatal inside one closes it as this whatsit, OD #251)
    let mark = crate::stomach::pending_list_mark();
    // (the frame depth it starts at, where its `after_digest_body` runs, and the one its begin code leaves, where its
    // `after_digest` runs: `salvage_close`)
    let outer_depth = get_frame_depth();
    let mut result = self
      .execute_before_digest()
      .inspect_err(|_| crate::stomach::clear_pending_list_closers(mark))?;
    let begun_depth = get_frame_depth();
    // After the `before` code: `\lx@finalize@document`'s is what ends the document (1611.05714: an
    // itemize left open by a `\description` used as a command).
    let ends_before = crate::stomach::ends_inside_groups();

    // info!("{" + $self->tracingCSName . "}\n" if $tracing;
    // Get some info before we process arguments...
    let state_font = lookup_font();
    let ismath = lookup_bool_sym(crate::pin!("IN_MATH"));
    // info!(target: "constructor", "invoke for {:?} ({:?})", self.get_cs(), ismath);
    // Parse AND digest the arguments to the Constructor
    // (and the tokens its length arguments state, where they are kept: `parameter::KEEP_STATED_LENGTHS`)
    let mut stated: Vec<(usize, Tokens)> = Vec::new();
    let mut withheld = false;
    let mut args: Vec<Option<Digested>> = Vec::new();
    let nargs = self.get_num_args();
    let mut abandoned_at = None;
    if let Some(params) = self.get_parameters()
      && let Err(e) = params.read_arguments_and_digest(
        self,
        &mut stated,
        &mut withheld,
        &mut args,
        &mut abandoned_at,
      )
    {
      // In its last argument: the whatsit takes what that argument digested (an earlier one leaves later ones unread,
      // and its text joins as it is).
      if args.len() + 1 == nargs {
        let properties = Rc::clone(&self.properties);
        let restricted_box = self.declared_mode.is_some_and(|mode| mode.restricted_box);
        let close = self.salvage_close.clone();
        crate::stomach::close_pending_list_as(mark, ismath, move |mut boxes| {
          // (a math argument keeps its leading math, the rest joins the enclosing list: `stomach::split_off_after_leading_math`)
          let rest = if ismath {
            crate::stomach::split_off_after_leading_math(&mut boxes)
          } else {
            Vec::new()
          };
          // (marked, so a properties closure can tell a salvaged argument: `\@@toccaption` makes its caption from it)
          let mut list = crate::list::List::new(boxes);
          list.set_property(crate::stomach::SALVAGED, true);
          let partial: Digested = list.into();
          let mut args = args;
          args.push(Some(partial.clone()));
          let parts = WhatsitParts {
            definition,
            args,
            state_font,
            ismath,
            in_paragraph,
            stated,
            withheld,
          };
          // (its properties failed: the argument's boxes stay, in the enclosing list)
          let mut closed = Vec::new();
          result.push(match parts.assemble(&properties, restricted_box) {
            Ok(mut whatsit) => {
              closed = run_salvage_close(&close, begun_depth, &mut whatsit);
              salvaged(whatsit, Some("argument")).into()
            },
            Err(_) => partial,
          });
          result.extend(closed);
          result.extend(rest);
          result
        });
      } else {
        crate::stomach::clear_pending_list_closers(mark);
      }
      return Err(e);
    }
    // An optional argument abandoned the call (tex.web §392-396; `gullet::read_optional_delimited`): nothing of it is typeset.
    // One whose begin code ran is completed with empty arguments instead, so that its end code closes what was opened.
    if let Some(at) = abandoned_at {
      if self.before_digest.is_empty() && !self.capture_body && begun_depth == outer_depth {
        return Ok(result);
      }
      if let Some(params) = self.get_parameters() {
        params
          .complete_abandoned_arguments(self, at, &mut args)
          .inspect_err(|_| crate::stomach::clear_pending_list_closers(mark))?;
      }
    }
    // info!($self->tracingArgs(@args) . "\n" if $tracing && @args;
    args.truncate(nargs);

    let parts = WhatsitParts {
      definition,
      args,
      state_font,
      ismath,
      in_paragraph,
      stated,
      withheld,
    };
    // (a Fatal in its properties, which may digest, an `\item`'s label, closes no whatsit: its text joins as it is)
    let mut whatsit = parts
      .assemble(
        &self.properties,
        self.declared_mode.is_some_and(|mode| mode.restricted_box),
      )
      .inspect_err(|_| crate::stomach::clear_pending_list_closers(mark))?;
    if in_hlist {
      whatsit.set_property("in_hlist", true);
    }

    // Call any 'After' code.
    let mut post = match self.execute_after_digest(&mut whatsit) {
      Ok(post) => post,
      Err(e) => {
        crate::stomach::close_pending_list_as(mark, ismath, move |boxes| {
          result.push(salvaged(whatsit, None).into());
          result.extend(boxes);
          result
        });
        return Err(e);
      },
    };

    if self.capture_body {
      // tex.web §679 `append_to_vlist`: a vertical body's interline glue follows the `\baselineskip`, `\lineskip`
      // and `\lineskiplimit` in force inside it. The body is measured after its group closed, where an enclosing
      // `\@array`'s zero values reign (a minipage's stacked lines lost their `\lineskip` in a table cell, arXiv
      // 2605.19065), so they are read here, when the body opens, after its begin code (`\@parboxrestore` for a
      // minipage). Unlike the box reader, which reads them at the box's end (base_utilities.rs
      // `predigest_list_in_mode`), a change inside the body (`\small`, `\offinterlineskip`) is not seen: RED
      // kernel-alignment/captured_body_interline_changed_inside. DIVERGENCES #421. Repro
      // kernel-alignment/minipage_in_a_cell_keeps_its_lineskip.
      use crate::common::numeric_ops::NumericOps;
      // the body's own mode, in force now (the whatsit's `mode` property is the mode it was invoked in)
      let interline: Vec<(&str, crate::Dimension)> = if mode_ends_with("vertical") {
        [
          ("baseline", "\\baselineskip"),
          ("lineskip", "\\lineskip"),
          ("lineskiplimit", "\\lineskiplimit"),
        ]
        .into_iter()
        .filter_map(|(key, register)| {
          lookup_register_quiet(register)
            .map(|value| (key, crate::Dimension::new(value.value_of())))
        })
        .collect()
      } else {
        Vec::new()
      };
      let body_in_math = lookup_bool_sym(crate::pin!("IN_MATH"));
      // (the frames its body opens in: its own, on top, as its end finds them)
      let body_depth = get_frame_depth();
      let captured = match digest_captured_body() {
        Ok(captured) => captured,
        Err(e) => {
          // (its body so far is its body: a list's items, a formula's atoms; no `\end` came, its trailer is the one
          // `salvaged_trailer` makes; a math body keeps its leading math, the rest joins the enclosing list:
          // `stomach::split_off_after_leading_math`)
          let end = self.salvage_end.clone();
          let close = self.salvage_close.clone();
          let after_body = self.after_digest_body.clone();
          crate::stomach::close_pending_list_as(mark, ismath || body_in_math, move |mut boxes| {
            let rest = if body_in_math {
              crate::stomach::split_off_after_leading_math(&mut boxes)
            } else {
              Vec::new()
            };
            post.extend(boxes);
            let trailer = salvaged_trailer(end, body_depth, &mut post);
            post.push(trailer);
            whatsit.set_body(post);
            let mut closed = run_salvage_close(&close, outer_depth, &mut whatsit);
            // (and its `after_digest_body`, which reads the body it closed: a `{sidewaystable}`'s angle and width)
            closed.extend(run_salvage_close(&after_body, outer_depth, &mut whatsit));
            result.push(salvaged(whatsit, Some("body")).into());
            result.extend(closed);
            result.extend(rest);
            result
          });
          return Err(e);
        },
      };
      // info!(target:"constructor:digest_next_body", "\n{:?}\n----\n",captured);
      post.extend(captured);

      // token-locators: capture_body constructs (e.g. `\lx@begin@inline@math`)
      // carry their content as #body, not positional args, so the earlier
      // assemble_locator (over args) missed it and fell back to the gullet point.
      // Derive the span from the digested body and union it with any positional-
      // arg span, so the wrapper (e.g. `ltx:Math`) spans its content. §3.1.3.
      #[cfg(feature = "token-locators")]
      if source_map_enabled()
        && let Some(body_span) = post
          .iter()
          .filter_map(child_span)
          .reduce(|a, b| Locator::new_range(a, b).unwrap_or(a))
      {
        whatsit.locator = Some(match whatsit.locator {
          Some(prev) if prev.from_line != 0 => {
            Locator::new_range(prev, body_span).unwrap_or(body_span)
          },
          _ => body_span,
        });
      }
      whatsit.set_body(std::mem::take(&mut post));
      if let Some(Stored::Digested(body)) = whatsit.properties.get_mut("body") {
        for (key, value) in interline {
          body.set_property(key, Stored::Dimension(value));
        }
      }
      //info!(target: "constructor:capture", "whatsit: {:?}", whatsit);
      // info!(target: "constructor:capture", "constructor: {:?}", self.get_cs_name());
    }
    // The document ended inside this construct's arguments or body (`stomach::UNENDED`, OXIDIZED_DESIGN
    // #542; 1611.05714).
    if crate::stomach::ends_inside_groups() != ends_before {
      whatsit
        .properties
        .insert(crate::stomach::UNENDED, Stored::Bool(true));
    }
    let post_post = self
      .execute_after_digest_body(&mut whatsit)
      .inspect_err(|_| crate::stomach::clear_pending_list_closers(mark))?;
    // LaTeXML::Core::Definition::stopProfiling($profiled, 'digest') if $profiled;

    // Package the result boxes
    result.push(whatsit.into());
    result.extend(post);
    result.extend(post_post);
    Ok(result)
  }
}

/// The `\end{X}` trailer of a body a digestion Fatal ended, run through its end's `after_digest` hooks in the
/// environment's own frame with the body as the live list, then its mode ended as `end_mode` ends it; an empty list
/// where the end has no hooks (OD #251, #1237).
fn salvaged_trailer(
  end: Option<(Token, Vec<DigestionClosure>)>,
  body_depth: usize,
  body: &mut Vec<Digested>,
) -> Digested {
  let Some((end, hooks)) = end else {
    return crate::list::List::new(Vec::new()).into();
  };
  crate::stomach::with_box_list_mut_vec(|list| std::mem::swap(list, body));
  // (a sub-float's `\@captype` and `\hsize` are its own: its enclosing float's are read in that float's frame; each
  // group the Fatal left open does its element-closing work first, `\centering`'s `\@add@centering`, as its pop would)
  while get_frame_depth() > body_depth {
    let _ = crate::stomach::execute_before_after_group();
    if pop_frame().is_err() {
      break;
    }
  }
  let mut trailer = (!hooks.is_empty())
    .then(|| salvaged_end_whatsit(&end))
    .flatten();
  let mut digested = Vec::new();
  {
    let _unlocked = local_state_unlocked_guard(true);
    if let Some(trailer) = trailer.as_mut() {
      for hook in &hooks {
        match hook(trailer) {
          Ok(boxes) => digested.extend(boxes),
          Err(_) => break,
        }
      }
    }
    // (then its mode ends as `end_mode` ends it after these hooks: the open paragraph repacked, which a
    // `{sidewaystable}` measures, and the group's own closing work, a float's `\centering`)
    crate::stomach::leave_horizontal_internal();
    let _ = crate::stomach::execute_before_after_group();
  }
  crate::stomach::with_box_list_mut_vec(|list| std::mem::swap(list, body));
  // (what a hook digested stays in the body, before its trailer)
  body.extend(digested);
  match trailer {
    Some(trailer) => trailer.into(),
    None => crate::list::List::new(Vec::new()).into(),
  }
}

/// The whatsit of an environment's end `end` with no arguments, for its hooks to run on ([`salvaged_trailer`]).
fn salvaged_end_whatsit(end: &Token) -> Option<Whatsit> {
  let definition = lookup_definition(end).ok().flatten()?;
  let parts = WhatsitParts {
    definition,
    args: Vec::new(),
    state_font: lookup_font(),
    ismath: lookup_bool_sym(crate::pin!("IN_MATH")),
    in_paragraph: false,
    stated: Vec::new(),
    withheld: false,
  };
  let no_properties: PropertiesClosure = Rc::new(|_args| Ok(SymHashMap::default()));
  parts.assemble(&no_properties, false).ok()
}

/// A math construct the salvage kept closed and handed out of its formula, as a formula of its own: the kernel's inline
/// formula (`\lx@begin@inline@math`) around it, with an empty trailer, as `$…$` builds one (OD #251). Itself, if that
/// constructor is not defined.
pub(crate) fn salvaged_formula(item: Digested) -> Digested {
  let Ok(Some(definition)) = lookup_definition(&T_CS!("\\lx@begin@inline@math")) else {
    return item;
  };
  let parts = WhatsitParts {
    definition,
    args: Vec::new(),
    state_font: lookup_font(),
    ismath: false,
    in_paragraph: false,
    stated: Vec::new(),
    withheld: false,
  };
  let math_mode: PropertiesClosure = Rc::new(|_args| Ok(stored_map!("mode" => "math")));
  let Ok(mut formula) = parts.assemble(&math_mode, false) else {
    return item;
  };
  formula.set_body(vec![item, crate::list::List::new(Vec::new()).into()]);
  formula.into()
}

/// A salvaged whatsit's [`Constructor::salvage_close`] hooks, or its `after_digest_body`, run at `depth`, where its close
/// runs them (OD #251): a minipage's captioned panel claims its own caption, and its float gets its own back.
fn run_salvage_close(
  hooks: &[DigestionClosure],
  depth: usize,
  whatsit: &mut Whatsit,
) -> Vec<Digested> {
  let mut digested = Vec::new();
  if hooks.is_empty() {
    return digested;
  }
  while get_frame_depth() > depth && pop_frame().is_ok() {}
  let _unlocked = local_state_unlocked_guard(true);
  for hook in hooks {
    match hook(whatsit) {
      Ok(boxes) => digested.extend(boxes),
      Err(_) => break,
    }
  }
  digested
}

/// What a constructor's whatsit is made of once its arguments are read ([`Constructor::digest_to_whatsit`]; on a Fatal
/// in its last argument, at the salvage, OD #251).
struct WhatsitParts {
  definition:   Rc<dyn Definition>,
  args:         Vec<Option<Digested>>,
  state_font:   Option<Rc<Font>>,
  ismath:       bool,
  in_paragraph: bool,
  stated:       Vec<(usize, Tokens)>,
  withheld:     bool,
}

impl WhatsitParts {
  fn assemble(self, properties: &PropertiesClosure, restricted_box: bool) -> Result<Whatsit> {
    let WhatsitParts {
      definition,
      args,
      state_font,
      ismath,
      in_paragraph,
      stated,
      withheld,
    } = self;
    // Compute any extra Whatsit properties (many end up as element attributes)

    let mut properties = properties(&args)?;
    // for (key, value) in properties.iter() {
    //   if (ref $value eq 'CODE') {
    //     $properties{$key} = &$value($stomach, @args); } }

    properties
      .entry("font")
      .or_insert_with(|| match state_font {
        Some(f) => Stored::Font(Rc::clone(&f)),
        None => Stored::Font(Rc::new(Font::text_default())), // should never happen?
      });
    // $properties{locator} = $stomach->getGullet->getMouth->getLocator unless defined
    // $properties{locator};
    properties
      .entry("isMath")
      .or_insert_with(|| Stored::Bool(ismath));
    // Perl: $mode = $properties{mode} || $state->lookupValue('MODE') || 'restricted_horizontal';
    // Set mode on whatsit so repackHorizontal can distinguish vertical vs horizontal items.
    properties.entry("mode").or_insert_with(|| {
      let mode = lookup_mode();
      Stored::String(if mode == crate::pin!("") {
        crate::pin!("restricted_horizontal")
      } else {
        mode
      })
    });
    if in_paragraph {
      properties.insert("in_paragraph", Stored::Bool(true));
    }
    if !stated.is_empty() {
      let mut lengths: std::collections::VecDeque<Stored> = std::iter::repeat_with(|| Stored::None)
        .take(args.len())
        .collect();
      for (index, tokens) in stated {
        if let Some(slot) = lengths.get_mut(index) {
          *slot = Stored::Tokens(tokens);
        }
      }
      properties.insert(
        crate::parameter::STATED_LENGTHS,
        Stored::VecDequeStored(lengths),
      );
    }
    if withheld {
      properties.insert(
        crate::parameter::STATED_LENGTHS_WITHHELD,
        Stored::Bool(true),
      );
    }
    // A TeX box's constructor outside math (a declared `restricted_horizontal`): the element it opens is marked for a
    // frontmatter field's print (core `document::FIELD_BOX_PROPERTY`, OXIDIZED_DESIGN #715).
    if restricted_box && !ismath && crate::document::field_box_marks_live() {
      properties.insert(crate::document::FIELD_BOX_PROPERTY, Stored::Bool(true));
    }
    // $properties{level}   = $stomach->getBoxingLevel;

    // Now create the Whatsit, itself.
    // Every field is named rather than `..Whatsit::default()`: the default
    // builds a placeholder `Rc::new(Expandable::default())` for `definition`
    // that this literal immediately overwrites, so the functional-update form
    // allocated and dropped one `Rc<Expandable>` per constructor invocation
    // (dhat 2026-07-29: 1,215 blocks / 145,800 B, again 1:1 with invocations).
    let mut whatsit = Whatsit {
      definition,
      args,
      properties,
      reversion: None,
      dual_reversion: None,
      locator: None,
    };
    // Perl `Core/Definition/Constructor.pm` L106:
    //   `$props{locator} = $stomach->getGullet->getLocator`
    // — capture the construct's source position at digest time. Gated on
    // `--source-map`: the whatsit locator is consumed only by source-map
    // stamping + (untested) error messages, so the corpus/parity path skips
    // the per-construct `get_locator`/`arena::pin` cost and stays
    // byte-identical (the switch gates *all* locator tracking). Without this,
    // constructor-built elements carry `Locator::default()` (source =
    // `locator.rs`) and the source-map user-source filter drops them
    // (~53/265 → 128/… `article.tex` elements stamped once captured).
    if source_map_enabled() {
      // --source-map: the construct's source extent is the union of its
      // children's spans (fixes the post-expansion eating-disorder, Experiment 2),
      // falling back to the gullet locator when no child carries a position.
      whatsit.locator =
        assemble_locator(&whatsit.args).or_else(|| Some(crate::gullet::get_locator()));
    }
    Ok(whatsit)
  }
}

/// A whatsit a Fatal left unfinished, made by the salvage ([`crate::stomach::SALVAGED`]), with the part its closer filled
/// ([`crate::stomach::SALVAGED_PART`]). (Not `UNENDED`, OD #542: no input follows a Fatal, so its element closes through
/// its own pattern, its note's `\par` inside it.)
fn salvaged(mut whatsit: Whatsit, part: Option<&str>) -> Whatsit {
  whatsit
    .properties
    .insert(crate::stomach::SALVAGED, Stored::Bool(true));
  if let Some(part) = part {
    whatsit.properties.insert(
      crate::stomach::SALVAGED_PART,
      Stored::String(crate::common::arena::pin(part)),
    );
  }
  whatsit
}

impl Definition for Constructor {
  fn declared_mode(&self) -> Option<crate::definition::DeclaredMode> { self.declared_mode }
  fn declared_font(&self) -> Option<&FontDirective> { self.font.as_ref() }
  fn replacement_template(&self) -> Option<&'static str> {
    self
      .template
      .filter(|_| self.before_construct.is_empty() && self.after_construct.is_empty())
  }
  fn before_digest(&self) -> Option<&Vec<BeforeDigestClosure>> { Some(&self.before_digest) }
  fn after_digest(&self) -> Option<&Vec<DigestionClosure>> { Some(&self.after_digest) }
  fn after_digest_body(&self) -> Option<&Vec<DigestionClosure>> { Some(&self.after_digest_body) }
  fn capture_body(&self) -> bool { self.capture_body }
  fn get_sizer(&self) -> Option<SizingClosure> { self.sizer.clone() }
  fn invoke(&self, _once_only: bool) -> Result<Tokens> { Ok(Tokens!()) }
  /// Digest the constructor; This should occur in the Stomach to create a Whatsit.
  /// The whatsit which will be further processed to create the document.
  ///
  /// Allocates a fresh `Rc` for the Whatsit's back-reference. Callers that
  /// already hold the state table's `Rc<Constructor>` should use
  /// [`Constructor::invoke_primitive_shared`] instead, which reuses it — see
  /// there for why that matters.
  fn invoke_primitive(&self) -> Result<Vec<Digested>> {
    self.digest_to_whatsit(Rc::new(self.clone()))
  }

  fn get_cs(&self) -> Cow<'_, Token> { Cow::Borrowed(&self.cs) }
  fn get_cs_name(&self) -> Cow<'_, str> { Cow::Owned(self.cs.with_cs_name(ToString::to_string)) }
  fn get_alias(&self) -> Option<&String> { self.alias.as_ref() }
  fn get_parameters(&self) -> Option<&Parameters> { self.paramlist.as_ref() }
  fn get_num_args(&self) -> usize {
    match self.nargs {
      Some(n) => n,
      None => match self.paramlist {
        Some(ref params) => params.get_num_args(),
        None => 0,
      },
    }
    // self.nargs = Some(nargs);
  }

  fn do_absorption(&self, document: &mut Document, whatsit: &Whatsit) -> Result<Vec<Node>> {
    for pre_closure in &self.before_construct {
      pre_closure(document, whatsit)?;
    }

    match self.replacement {
      None => {
        // info!(target:"constructor:replacement", "no replacement for {:?}", self.get_cs_name());
      },
      Some(ref main_closure) => {
        main_closure(document, whatsit.get_args(), whatsit.get_properties())?
      },
    };

    for post_closure in &self.after_construct {
      post_closure(document, whatsit)?;
    }
    Ok(Vec::new())
  }
  fn get_reversion_spec(&self) -> Option<Reversion> { self.reversion.clone() }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn constructor_options_default_all_false_none_empty() {
    let o = ConstructorOptions::default();
    assert!(o.nargs.is_none());
    assert!(!o.bounded);
    assert!(o.mode.is_none());
    assert!(!o.enter_horizontal);
    assert!(!o.leave_horizontal);
    assert!(!o.require_math);
    assert!(!o.forbid_math);
    assert!(!o.capture_body);
    assert!(o.font.is_none());
    assert!(o.scope.is_none());
    assert!(!o.robust);
    assert!(!o.locked);
    assert!(o.alias.is_none());
    assert!(o.reversion.is_none());
    assert!(o.sizer.is_none());
    assert!(o.before_digest.is_empty());
    assert!(o.after_digest.is_empty());
    assert!(o.before_construct.is_empty());
    assert!(o.after_construct.is_empty());
    assert!(o.after_digest_begin.is_empty());
    assert!(o.before_digest_end.is_empty());
    assert!(o.after_digest_body.is_empty());
  }

  #[test]
  fn constructor_default_fields() {
    let c = Constructor::default();
    assert!(c.nargs.is_none());
    assert!(c.paramlist.is_none());
    assert!(c.replacement.is_none());
    assert!(c.sizer.is_none());
    assert!(!c.capture_body);
    assert!(c.alias.is_none());
    assert!(c.reversion.is_none());
    assert!(c.before_digest.is_empty());
    assert!(c.after_digest.is_empty());
    assert!(c.before_construct.is_empty());
    assert!(c.after_construct.is_empty());
    assert!(c.after_digest_body.is_empty());
  }

  #[test]
  fn constructor_options_debug_includes_fields() {
    // The hand-written Debug impl formats the struct; just verify it
    // doesn't panic and produces a non-empty string that contains
    // key field names.
    let o = ConstructorOptions::default();
    let s = format!("{o:?}");
    assert!(s.contains("nargs"), "got {s:?}");
    assert!(s.contains("bounded"), "got {s:?}");
    assert!(s.contains("capture_body"), "got {s:?}");
  }
}
