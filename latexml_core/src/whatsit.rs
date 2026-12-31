use std::{borrow::Cow, collections::VecDeque, fmt, rc::Rc};

// use std::cell::RefCell;
use libxml::tree::Node;

use crate::{
  BoxOps, Digested, DigestedData, TexMode,
  common::{
    arena::{self, SymHashMap as HashMap},
    dimension::Dimension,
    error::{emit_warn, *},
    font::Font,
    locator::Locator,
    object::Object,
    store::Stored,
  },
  definition::{Definition, Reversion, expandable::Expandable},
  document::Document,
  list::List,
  state::{get_dual_branch, lookup_font},
  token::{Catcode, Token},
  tokens::Tokens,
};

/// Represents a digested object that can generate arbitrary elements in the XML Document.
#[derive(Clone)]
pub struct Whatsit {
  /// arguments
  pub args:           Vec<Option<Digested>>,
  /// additional properties, such as font information or sizing
  pub properties:     HashMap<Stored>,
  /// the definition responsible for creating this object
  pub definition:     Rc<dyn Definition>,
  /// cached tokens for reverting back
  ///  (note that the "reversion" _property_ is currently also used)
  ///
  /// Boxed: this is the memo slot of a reversion cache that Rust cannot yet
  /// fill — `revert(&self)` has no mutability, so the write-back in `revert`
  /// stays commented out (Perl does cache here, `Whatsit.pm` L136-138). Held
  /// inline it charged 24 B to every Whatsit for a value measured `None` on
  /// 100 % of ~601 K whatsits across five documents. `Option<Box<_>>` is 8 B
  /// via the null-pointer niche and allocates nothing while `None`, so the slot
  /// costs almost nothing until the cache is actually wired up (issue #361 M4).
  pub reversion:      Option<Box<Tokens>>,
  /// special-case reversion tokens for whatsits representing Dual math
  /// structures. Boxed for the same reason as [`Whatsit::reversion`] — see there.
  pub dual_reversion: Option<Box<HashMap<Tokens>>>,
  /// point of origin in the source file (`None` = not recorded; set under
  /// `--source-map` at constructor digest, Perl `Constructor.pm` L106)
  pub locator:        Option<Locator>,
}

impl Default for Whatsit {
  fn default() -> Self {
    Whatsit {
      args:           Vec::new(),
      properties:     HashMap::default(),
      definition:     Rc::new(Expandable::default()),
      reversion:      None,
      dual_reversion: None,
      locator:        None,
    }
  }
}
impl PartialEq for Whatsit {
  fn eq(&self, other: &Whatsit) -> bool {
    // identical definition, argument list and body
    *self.definition == *other.definition
      && self.args == other.args
      && if let Some(Stored::Digested(body1)) = self.properties.get("body") {
        if let Some(Stored::Digested(body2)) = other.properties.get("body") {
          *body1 == *body2
        } else {
          false
        }
      } else {
        !other.properties.contains_key("body")
      }
  }
}

impl Whatsit {
  /// checks the "isMath" property was set to true
  pub fn is_math(&self) -> bool {
    #[allow(clippy::manual_unwrap_or_default)]
    match self.properties.get("isMath") {
      Some(&Stored::Bool(v)) => v,
      _ => false,
    }
  }

  /// A Whatsit is empty if it is marked empty, or space-like, or has an empty body.
  pub fn is_empty(&self) -> Result<bool> {
    Ok(
      // 1. A space-like thing
      // 2. An environment-like structure with an empty body
      // TODO: For now it is difficult to pass in a state with an initialized TeX.pool.
      self.get_property_bool("isEmpty")
        || self.get_property_bool("isSpace")
        || (self.get_definition().get_cs_name() == "Begin"
          && match self.get_body()? {
            Some(b) => b
              .unlist_ref()
              .iter()
              .all(|inner| inner.is_empty().unwrap_or(false)),
            None => true,
          }),
    )
  }
  /// sets a pre-assembled HashMap of properties
  pub fn set_properties(&mut self, props: HashMap<Stored>) {
    for (key, value) in props {
      self.properties.insert_sym(key, value);
    }
  }
  /// accessor for the definition which built this Whatsit
  pub fn get_definition(&self) -> Rc<dyn Definition> { Rc::clone(&self.definition) }
  /// accessor for the argument at index `n` (starting from 1)
  /// Access argument at 1-based index `n` (matching Perl's `$whatsit->getArg(n)`).
  /// Returns None for n == 0 (defensive — Perl convention uses 1-based indexing).
  pub fn get_arg(&self, n: usize) -> Option<&Digested> {
    if n == 0 {
      emit_warn(
        "internal",
        "get_arg",
        "get_arg(0) called — Perl convention uses 1-based indexing",
      );
      return None;
    }
    match self.args.get(n - 1) {
      Some(Some(opt)) => Some(opt),
      _ => None,
    }
  }
  /// Mutably borrow argument at 1-based index `n` (matching Perl's `$whatsit->getArg(n)`).
  /// Panics if n == 0 — use 1-based indexing.
  pub fn get_arg_mut(&mut self, n: usize) -> Option<&mut Digested> {
    assert!(
      n > 0,
      "get_arg_mut() uses 1-based indexing (Perl convention). Use get_arg_mut(1) for the first argument."
    );
    match self.args.get_mut(n - 1) {
      Some(Some(opt)) => Some(opt),
      _ => None,
    }
  }
  /// accessor for the full list of arguments
  pub fn get_args(&self) -> &Vec<Option<Digested>> { &self.args }
  /// Sets the list of arguments for this whatsit (each arg should be `Digested::List`).
  pub fn set_args(&mut self, args: Vec<Option<Digested>>) { self.args = args; }
  /// accessor for the `trailer` property. See `whatsit::set_body`
  pub fn get_trailer(&self) -> Option<Digested> {
    match self.properties.get("trailer") {
      Some(Stored::Digested(trailer)) => Some(trailer.clone()),
      _ => None,
    }
  }
  /// Sets the body of the `whatsit` to the boxes in `body`.
  /// The last box in `body` is assumed to represent the `trailer`, that is the result of the
  /// invocation that closed the environment or math.  It is stored separately in the properties
  /// under "trailer".
  pub fn set_body(&mut self, mut body: Vec<Digested>) {
    let trailer_opt = body.pop();
    // Perl: get mode from whatsit's own properties (not just isMath binary)
    let mode_opt: Option<String> = self.get_property("mode").and_then(|p| match &*p {
      Stored::String(s) => Some(arena::to_string(*s)),
      _ => None,
    });
    let mut list = List::new(body);
    // Set mode from whatsit's own mode property (Perl: $mode from $$self{properties}{mode})
    if let Some(ref mode_str) = mode_opt {
      list.set_property("mode", Stored::String(arena::pin(mode_str)));
      if mode_str.contains("math") {
        list.mode = Some(TexMode::Math);
      }
    } else if self.is_math() {
      list.mode = Some(TexMode::Math);
    }
    self.properties.insert("body", Digested::from(list).into());
    if let Some(digested) = trailer_opt {
      self.properties.insert("trailer", digested.clone().into());
      // Perl `Whatsit.pm` L84: the whatsit's locator becomes the RANGE from its
      // own start to the trailer's end, so an environment reports the extent it
      // actually covers instead of collapsing to its `\begin`. Perl writes
      // `$$self{properties}{locator}`, which is what its inherited
      // `Box::getLocator` reads (`Box.pm` L85-87); our `get_locator` reads the
      // struct field, so the field is the faithful sink here — a `"locator"`
      // property would be inert.
      //
      // `new_range` yields `None` when the two ends sit in different sources (an
      // environment spanning an `\input`), and Perl's `newRange` likewise
      // declines to fuse them; keep the opening locator in that case rather than
      // inventing a cross-file span.
      if let (Some(from), Some(to)) = (self.locator, digested.get_locator())
        && let Some(range) = Locator::new_range(from, to)
      {
        self.locator = Some(range);
      }
      // And copy any otherwise undefined properties from the trailer
      // Perl: copies properties from trailer (typically a Whatsit for \end{...})
      match digested.data() {
        DigestedData::Whatsit(trailer) => {
          let trailer_val = trailer.borrow();
          let props = trailer_val.get_properties();
          for (prop, value) in props {
            self
              .properties
              .entry_sym(*prop)
              .or_insert_with(|| value.clone());
          }
        },
        DigestedData::TBox(tbox) => {
          let tbox_val = tbox.borrow();
          let props = tbox_val.get_properties();
          for (prop, value) in props {
            self
              .properties
              .entry_sym(*prop)
              .or_insert_with(|| value.clone());
          }
        },
        DigestedData::List(list) => {
          let list_val = list.borrow();
          let props = list_val.get_properties();
          for (prop, value) in props {
            self
              .properties
              .entry_sym(*prop)
              .or_insert_with(|| value.clone());
          }
        },
        _ => {},
      }
    }
  }

  /// Like Tokens-substituteParameters, but substitutes in the Whatsit's arguments OR properties!
  /// #<digit> is the standard TeX positional argument
  /// # followed by a T_OTHER(propname) specifies the property propname!!
  fn substitute_parameters(&self, spec: Tokens) -> Result<Vec<Token>> {
    // TODO: This is kind of unfortunate -- I am not sure what are the reasonable "entryways" into
    // the Whatsit substituteParameters. For Expandable we now have guarantees that "#,i" has
    // been mapped into a single T_ARG(#i), but not here. so for now run on each call?
    let mut in_toks = VecDeque::from(spec.unlist());
    let args = self.get_args();
    let props = &self.properties;
    // Pre-size: `result` is at least as long as the template; args
    // substitute 1:1 or 1:N. Modest over-allocation beats repeated
    // doublings on reversion of large whatsits.
    let mut result = Vec::with_capacity(in_toks.len());
    while let Some(token) = in_toks.pop_front() {
      if token.get_catcode() != Catcode::ARG {
        // Non '#'; copy it
        result.push(token);
      } else {
        let arg_opt = token.with_str(|s| {
          if let Some(n) = s.parse::<usize>().ok().and_then(|v| v.checked_sub(1)) {
            if n < args.len() {
              return args[n].clone();
            } else if n < 10 {
              // `#N` where N ≤ 10 but fewer args were passed.
              // Perl returns undef; we return None so the arg is simply omitted
              // from the reversion stream. Fixes out-of-bounds panic when a
              // reversion template references more params than the call-site
              // supplied (sandbox paper 0803.4485).
              return None;
            }
          }
          match props.get(s) {
            Some(Stored::Digested(v)) => Some((*v).clone()),
            Some(other) => {
              crate::Warn!(
                "expected",
                "digested",
                s!("unexpected prop in substitute_parameters, needed Digested, got: {other:?}")
              );
              None
            },
            None => None,
          }
        });
        if let Some(arg) = arg_opt {
          result.extend(arg.revert()?.unlist());
        }
      }
    }
    Ok(result)
  }
}

impl fmt::Debug for Whatsit {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "Whatsit[")?;
    let mut pieces = Vec::new();
    pieces.push(
      self
        .get_definition()
        .get_cs()
        .with_cs_name(ToString::to_string),
    );
    for arg_opt in self.get_args() {
      if let Some(arg) = arg_opt {
        pieces.push(arg.stringify());
      } else {
        pieces.push(String::new());
      }
    }
    if let Some(body) = self.properties.get("body") {
      pieces.push(body.to_string());
      if let Some(trailer) = self.properties.get("trailer") {
        pieces.push(trailer.to_string());
      }
    }
    write!(f, "{}]", pieces.join(","))
  }
}

impl fmt::Display for Whatsit {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.revert().unwrap()) }
}

impl Object for Whatsit {
  fn get_locator(&self) -> Option<Locator> { self.locator }

  fn stringify(&self) -> String { format!("{self:?}") }

  fn revert(&self) -> Result<Tokens> {
    // WARNING: Forbidden knowledge?
    // (2) caching the reversion (which is a big performance boost)
    let saved_opt = if let Some(this_branch) = get_dual_branch() {
      if let Some(ref dual_reversion) = self.dual_reversion {
        dual_reversion.get(this_branch).cloned()
      } else {
        self.reversion.as_deref().cloned()
      }
    } else {
      self.reversion.as_deref().cloned()
    };
    if let Some(saved) = saved_opt {
      return Ok(saved);
    }

    let mut tokens = Vec::new();
    let defn = &self.definition;
    if defn.get_reversion_spec().is_none()
      && let Some(Stored::Digested(digested)) = self.properties.get("alignment")
      && let DigestedData::Alignment(alignment) = digested.data()
    {
      // An alignment mid-absorption is mutably borrowed (`Digested::be_absorbed`'s re-entrant guard): a malformed
      // cell can close a math around it, whose `tex` reverts it (`\ooalign` in a tikz label's math, 1901.06584).
      // Revert the whatsit as its definition does then. A Warning, not an Error: the cells are in the document (the
      // absorption above keeps them); only this reversion — the math's `tex`/alttext, once per reversion kind — lacks
      // them, where Perl's would carry the whole alignment (the faithful repair, releasing the borrow while the cells
      // are absorbed, is row R C2FAITHFUL).
      match alignment.try_borrow() {
        Ok(alignment) => return alignment.revert(),
        Err(_) => {
          Warn!(
            "unexpected",
            "self_referential_alignment",
            "Reverting an alignment during its own absorption; its cells are not in the reversion"
          );
        },
      }
    }
    // Find the appropriate reversion spec;
    // content_reversion or presntation_reversion if on dual branch
    // or (general) reversion, or the reversion from the definition
    let spec_opt = if let Some(rev) = self.properties.get("reversion") {
      match rev {
        Stored::Tokens(tks) => Some(Cow::Owned(Reversion::Tokens(tks.clone()))),
        Stored::Reversion(rev) => Some(Cow::Borrowed(rev)),
        other => panic!("TODO: Unexpected reversion directive {other:?}"),
      }
    } else {
      defn.get_reversion_spec().map(Cow::Owned)
    };
    let mut is_closure = false;
    match spec_opt.as_deref() {
      Some(Reversion::Closure(spec)) => {
        is_closure = true;
        let spec_tokens = spec(self, self.get_args()).unwrap();
        tokens = self.substitute_parameters(spec_tokens)?;
      },
      Some(Reversion::Tokens(spec)) => {
        if !spec.is_empty() {
          tokens = self.substitute_parameters(spec.clone())?;
        }
      },
      None => {
        if let Some(alias) = defn.get_alias() {
          if !alias.is_empty() {
            // Use From<&str> which maps single characters to their proper catcodes
            // (e.g. "$" -> T_MATH!(), "{" -> T_BEGIN!(), etc.)
            // This matches Perl's coerceCS which calls TokenizeInternal for single chars.
            tokens.push(Token::from(alias.as_str()));
          }
        } else {
          tokens.push(defn.get_cs().into_owned());
        }
        if let Some(parameters) = defn.get_parameters() {
          // Use revert_digested_arguments which checks for digested_reversion
          // closures on each parameter, allowing parameter types like BoxSpecification
          // to format their reversion from the structured digested data.
          // Perl: push(@tokens, $parameters->revertArguments($self->getArgs));
          tokens.extend(parameters.revert_digested_arguments(self.get_args())?)
        }
      },
    };

    if !is_closure && let Some(body) = self.get_body()? {
      tokens.extend(body.revert()?.unlist());
      if let Some(trailer) = self.get_trailer() {
        tokens.extend(trailer.revert()?.unlist());
      }
    }

    // Now cache it, in case it's needed again (Perl does: `Whatsit.pm` L134-138).
    // TODO: DG: We can't yet cache reversions, because we lack mutability on .revert()
    //       should we reorganize? is it worth it?
    //
    // MEASURED — **not worth it**. Classifying each `revert()` at call time as a
    // first (a memo would MISS) or a repeat (would HIT) gives the exact hit rate
    // a cache would achieve:
    //
    //   #361 witness, 232 K lines / 11.5 M boxes / 37 s :  78 572 calls,  0.0 % hit
    //   equality_big (math benchmark)                    :   1 106 calls,  0.0 % hit
    //   si (siunitx)                                     :  22 728 calls, 63.8 % hit
    //   mathtools                                        :   1 867 calls, 50.5 % hit
    //
    // Repeats track *packages that re-read their arguments* (siunitx, mathtools),
    // not document scale — and on the large document, the one case where time
    // actually matters, the cache would never fire once in 78 K reverts. Where it
    // does hit, the volume is trivial. Perl's "big performance boost" reflects
    // Perl's per-call cost (interpreted, object-heavy), not call volume; our
    // per-call cost is far lower, so the same hit rate buys far less. Don't build
    // this without a payload showing BOTH a high hit rate and a material share of
    // runtime (`revert` does not appear in the #361 profile's top self-time).
    //
    // NB: both slots are `Option<Box<_>>` (issue #361 M4) — keep the `Box::new`
    // below if this is ever re-enabled.
    //
    // if let Some(this_branch) = state!().get_dual_branch() {
    //   if self.dual_reversion.is_none() {
    //     self.dual_reversion = Some(Box::new(HashMap::default()));
    //   }
    //   self.dual_reversion.as_mut().unwrap()
    //     .insert(this_branch.to_string(), Tokens::new(tokens.clone()));
    // } else {
    //   self.reversion = Some(Box::new(Tokens::new(tokens.clone())));
    // }
    Ok(Tokens::new(tokens))
  }
}

impl BoxOps for Whatsit {
  fn get_properties(&self) -> &HashMap<Stored> { &self.properties }
  fn with_properties<R, FnR>(&self, caller: FnR) -> R
  where FnR: FnOnce(&HashMap<Stored>) -> R {
    caller(&self.properties)
  }
  fn get_properties_mut(&mut self) -> &mut HashMap<Stored> { &mut self.properties }
  fn get_property(&self, key: &str) -> Option<Cow<'_, Stored>> {
    self.properties.get(key).map(Cow::Borrowed)
  }
  fn get_property_mut(&mut self, key: &str) -> Option<&mut Stored> { self.properties.get_mut(key) }
  fn get_string(&self) -> Result<Cow<'_, str>> { Ok(Cow::Owned(self.revert()?.to_string())) }

  fn be_absorbed(&self, document: &mut Document) -> Result<Vec<Node>> {
    // Significant time is consumed here, and associated with a specific CS,
    // so we should be profiling as well!
    // Hopefully the csname is the same that was charged in the digestioned phase!

    // my $profiled = $state->lookupValue('PROFILING') && $defn->getCS;
    // LaTeXML::Definition::startProfiling($profiled, 'absorb') if $profiled;
    // info!(target:"whatsit:be_absorbed", "{:?}", self);

    self.definition.do_absorption(document, self)
    // LaTeXML::Definition::stopProfiling($profiled, 'absorb') if $profiled;
  }
  fn get_body(&self) -> Result<Option<Digested>> {
    Ok(match self.properties.get("body") {
      Some(Stored::Digested(body)) => Some(body.clone()),
      _ => None,
    })
  }

  fn get_font(&self) -> Result<Option<Rc<Font>>> {
    match self.properties.get("font") {
      Some(Stored::Font(font)) => Ok(Some(Rc::clone(font))),
      Some(Stored::FontDirective(fd)) => fd.get_font(Some(self)).map(Some),
      _ => Ok(None),
    }
  }

  fn set_font(&mut self, font: Rc<Font>) { self.properties.insert("font", Stored::Font(font)); }

  fn compute_size(
    &self,
    mut options: HashMap<Stored>,
  ) -> Result<(Dimension, Dimension, Dimension)> {
    let defn = self.get_definition();
    match defn.get_sizer() {
      Some(sizer) => sizer(self),
      _ => {
        if self.has_property("cached_width") || self.has_property("cached_height") {
          // Perl: when after_digest sets cached dimensions (e.g. image_graphicx_sizer),
          // compute_size should return them instead of falling through to body/args sum.
          let w = match self.get_property("cached_width").as_deref() {
            Some(Stored::Dimension(d)) => *d,
            _ => Dimension::default(),
          };
          let h = match self.get_property("cached_height").as_deref() {
            Some(Stored::Dimension(d)) => *d,
            _ => Dimension::default(),
          };
          let d = match self.get_property("cached_depth").as_deref() {
            Some(Stored::Dimension(d)) => *d,
            _ => Dimension::default(),
          };
          Ok((w, h, d))
        } else {
          // Nothing specified? use #body if any, else sum all box args
          // Perl: Whatsit.pm L252-255 — if body exists, pass it to computeBoxesSize
          // which unlists it internally (Font.pm L650-651). We replicate by extracting
          // properties from the body (mode, vattach, width) into options, then unlisting.
          let mut boxes = Vec::new();
          if let Some(body_stored) = self.get_property("body")
            && let Stored::Digested(ref body) = *body_stored
          {
            // Perl: computeBoxesSize reads mode/vattach/width from $boxes before unlisting
            for key in &["mode", "vattach"] {
              if options.get(key).is_none()
                && let Some(prop) = body.get_property(key)
              {
                options.insert(key, (*prop).clone());
              }
            }
            // A vertical body's interline values, recorded while its group was open (constructor.rs
            // `capture_body`), as `List::compute_size` passes its own (tex.web §679).
            if options.get("baseline").is_none()
              && let Some(prop) = body.get_property("baseline")
            {
              options.insert("baseline", (*prop).clone());
            }
            for key in ["lineskip", "lineskiplimit"] {
              if let Some(prop) = body.get_property(key) {
                options.insert(key, (*prop).clone());
              }
            }
            // The body's own width, never the whatsit's requested one (Font.pm:683;
            // see `List::compute_size`).
            match body.get_property("width") {
              Some(prop) => {
                options.insert("width", (*prop).clone());
              },
              None => {
                options.remove("width");
              },
            }
            let unlist_boxes = body.unlist();
            boxes.extend(unlist_boxes);
          }
          if boxes.is_empty() {
            // no body: Perl sizes the arguments as a bare List (Whatsit.pm:253-265),
            // with no width of its own.
            options.remove("width");
            for arg in self.args.iter().flatten() {
              boxes.extend(arg.unlist());
            }
          }
          // Constructor.pm:105 always records `font`; a whatsit built without it takes the current font.
          let font = match self.get_property("font").as_deref() {
            Some(Stored::Font(sf)) => sf.clone(),
            _ => lookup_font().unwrap(),
          };
          font.compute_boxes_size(&boxes, options)
        }
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn whatsit_default_has_empty_args_and_properties() {
    let w = Whatsit::default();
    assert_eq!(w.args.len(), 0);
    assert_eq!(w.properties.len(), 0);
    assert!(w.reversion.is_none());
    assert!(w.dual_reversion.is_none());
  }

  #[test]
  fn is_math_false_by_default() {
    let w = Whatsit::default();
    assert!(!w.is_math());
  }

  #[test]
  fn is_math_reads_bool_property() {
    let mut w = Whatsit::default();
    w.properties.insert("isMath", Stored::Bool(true));
    assert!(w.is_math());
    w.properties.insert("isMath", Stored::Bool(false));
    assert!(!w.is_math());
  }

  #[test]
  fn is_math_non_bool_is_false() {
    // If the property exists but isn't a Bool, is_math reports false.
    let mut w = Whatsit::default();
    w.properties.insert("isMath", Stored::Int(1));
    assert!(!w.is_math());
  }

  #[test]
  fn get_arg_zero_returns_none_and_warns() {
    let w = Whatsit::default();
    assert!(w.get_arg(0).is_none());
  }

  #[test]
  fn get_arg_out_of_range_returns_none() {
    let w = Whatsit::default();
    assert!(w.get_arg(1).is_none(), "empty args vec");
    assert!(w.get_arg(100).is_none());
  }

  #[test]
  fn set_args_stores_vec() {
    let mut w = Whatsit::default();
    w.set_args(vec![None, None, None]);
    assert_eq!(w.args.len(), 3);
  }

  #[test]
  fn set_properties_merges_into_existing() {
    let mut w = Whatsit::default();
    let mut extra = HashMap::default();
    extra.insert("foo", Stored::Bool(true));
    extra.insert("bar", Stored::Int(42));
    w.set_properties(extra);
    assert_eq!(w.properties.len(), 2);
  }

  #[test]
  fn whatsit_default_equality() {
    let a = Whatsit::default();
    let b = Whatsit::default();
    assert_eq!(a, b);
  }

  fn tbox(text: &str) -> Digested {
    Digested::from(crate::Tbox {
      text: arena::pin(text),
      ..crate::Tbox::default()
    })
  }

  /// Two lines centred on the math axis: the one size here that the sizing font decides (a box's width is its own
  /// font's), so the test tells the current font from a hard-coded default.
  #[test]
  fn sizing_a_whatsit_without_a_font_property_uses_the_current_font() {
    use crate::state::{State, StateOptions, assign_font, set_state};
    set_state(State::new(StateOptions::default()));
    let default = Rc::new(Font::text_default());
    assign_font(default.clone(), None);
    let earlier = lookup_font().expect("a current font");
    let larger = Rc::new(Font {
      size: default.size.map(|size| size * 2.0),
      ..Font::text_default()
    });
    let lines = || vec![tbox("x"), tbox("y")];
    let options = || {
      let mut options = HashMap::default();
      options.insert("mode", Stored::from("vertical"));
      options.insert("vattach", Stored::from("middle"));
      options
    };
    let mut w = Whatsit::default();
    w.set_args(lines().into_iter().map(Some).collect());
    assert!(w.get_property("font").is_none());
    // the current font, set as ordinary code sets it
    assign_font(larger.clone(), None);
    let size = w.compute_size(options()).unwrap();
    assign_font(earlier, None);
    let sized_with = |font: &Rc<Font>| font.compute_boxes_size(&lines(), options()).unwrap();
    assert_eq!(size, sized_with(&larger), "the current font sizes it");
    assert_ne!(size.1, sized_with(&default).1, "not the default font");
  }

  /// No panic, and the size the property would give. The literal is a box of its own (default) font, so this
  /// sizer's result does not depend on the font it looks up: the test cannot tell which font the fallback took.
  #[test]
  fn a_literal_string_sizer_without_a_font_property_does_not_panic() {
    use crate::{
      binding::def::traits::IntoOption,
      state::{State, StateOptions, assign_font, set_state},
    };
    set_state(State::new(StateOptions::default()));
    assign_font(Rc::new(Font::text_default()), None);
    let sizer: Option<crate::definition::SizingClosure> = "x".into_option();
    let sizer = sizer.expect("a literal string gives a sizer");
    let mut with_font = Whatsit::default();
    with_font.set_font(Rc::new(Font::text_default()));
    let expected = sizer(&with_font).unwrap();
    assert_ne!(
      expected.0,
      Dimension::default(),
      "a non-empty string has a width"
    );
    assert_eq!(sizer(&Whatsit::default()).unwrap(), expected);
  }

  #[test]
  fn debug_prints_a_body_and_its_trailer() {
    let mut w = Whatsit::default();
    w.properties.insert("body", Stored::Int(7));
    w.properties.insert("trailer", Stored::Int(8));
    let shown = format!("{w:?}");
    assert!(shown.ends_with(",7,8]"), "{shown}");
    assert!(format!("{:?}", Whatsit::default()).ends_with("]"));
  }

  #[test]
  fn get_trailer_none_by_default() {
    let w = Whatsit::default();
    assert!(w.get_trailer().is_none());
  }
}
