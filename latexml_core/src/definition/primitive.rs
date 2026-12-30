use std::borrow::Cow;

use libxml::tree::Node;

use crate::{
  Digested,
  common::{arena::SymHashMap, error::*, object::Object, store::Stored},
  definition::{
    ArgWrap, BeforeDigestClosure, Definition, DigestionClosure, FontDirective, PrimitiveBody,
    Reversion,
  },
  document::Document,
  parameter::Parameters,
  pin,
  state::Scope,
  tbox::Tbox,
  token::*,
  tokens::Tokens,
  whatsit::Whatsit,
};

#[derive(Clone, Default)]
pub struct PrimitiveOptions {
  pub bounded:          bool,
  pub is_prefix:        bool,
  pub require_math:     bool,
  pub forbid_math:      bool,
  pub robust:           bool,
  pub locked:           bool,
  pub enter_horizontal: bool,
  pub leave_horizontal: bool,
  pub nargs:            Option<usize>,
  pub scope:            Option<Scope>,
  pub font:             Option<FontDirective>,
  pub mode:             Option<String>,
  pub alias:            Option<String>,
  pub before_digest:    Vec<BeforeDigestClosure>,
  pub after_digest:     Vec<DigestionClosure>,
  pub reversion:        Option<Reversion>,
  /// The fontinfo lookup key for `\font`-defined primitives. See
  /// `Primitive::font_id`.
  pub font_id:          Option<crate::common::arena::data::SymStr>,
}

#[derive(Clone)]
pub struct Primitive {
  pub cs:            Token,
  pub paramlist:     Option<Parameters>,
  // TODO: we have a case where the replacement is a simple string/character
  //       which gets auto-wrapped with a Tbox during invoke.
  pub replacement:   Option<PrimitiveBody>,
  pub before_digest: Vec<BeforeDigestClosure>,
  pub after_digest:  Vec<DigestionClosure>,
  pub alias:         Option<String>,
  pub nargs:         Option<usize>,
  pub reversion:     Option<Reversion>,
  pub is_prefix:     bool,
  /// Set on `\font`-defined primitives (Perl `LaTeXML::Core::Definition::FontDef::fontID`).
  /// Holds the value-table key under which this CS's fontinfo hash lives
  /// (e.g. `\tenrm` → `Some("fontinfo_\\tenrm")`). Lets the dumper round-trip
  /// font-defined primitives via Perl's `FD(<cs>)` record (see
  /// `Core/Dumper.pm` L356-389) — closures aren't serializable but the
  /// font_id + the dumped `Stored::Font` value at that key let the reader
  /// rebuild an equivalent merge-font Primitive.
  pub font_id:       Option<crate::common::arena::data::SymStr>,
  pub origin:        crate::definition::origin::DefinitionOrigin,
  /// The mode options `def_primitive` compiled into `before_digest` (K13).
  pub declared_mode: Option<crate::definition::DeclaredMode>,
  /// The `font` option `def_primitive` compiled into `before_digest` ([`Definition::declared_font`]).
  pub font:          Option<FontDirective>,
}
impl Default for Primitive {
  fn default() -> Self {
    Primitive {
      origin:        crate::definition::origin::current_origin(),
      cs:            T_CS!("Primitive"),
      paramlist:     None,
      replacement:   None,
      alias:         None,
      before_digest: Vec::new(),
      after_digest:  Vec::new(),
      nargs:         None,
      reversion:     None,
      is_prefix:     false,
      font_id:       None,
      declared_mode: None,
      font:          None,
    }
  }
}
impl PartialEq for Primitive {
  fn eq(&self, other: &Primitive) -> bool { self.cs == other.cs }
}

// impl fmt::Display for Primitive {
//   fn fmt(&self, _f: &mut fmt::Formatter) -> fmt::Result {
//     todo!();
//   }
// }
impl Primitive {
  /// Perl Primitive.pm:75 `Tokens($self->getCSorAlias, $parms->revertArguments(@args))`: the
  /// box's reversion, each argument as its parameter reverts it (braces, optional brackets; an
  /// absent optional reverts to nothing).
  fn box_reversion(&self, args: &[ArgWrap]) -> Result<Tokens> {
    let cs_token = self
      .alias
      .as_ref()
      .map(|alias| Token::from(alias.as_str()))
      .unwrap_or(self.cs);
    let mut box_tokens = vec![cs_token];
    if let Some(ref params) = self.paramlist {
      let reverted = args
        .iter()
        .map(|arg| {
          if arg.is_none() {
            Ok(None)
          } else {
            arg.revert().map(Some)
          }
        })
        .collect::<Result<Vec<_>>>()?;
      box_tokens.extend(params.revert_arguments(reverted)?);
    }
    Ok(Tokens::new(box_tokens))
  }
}
impl Object for Primitive {
  fn stringify(&self) -> String { <Self as Definition>::stringify_type(self, "Primitive") }
}
impl Definition for Primitive {
  fn declared_mode(&self) -> Option<crate::definition::DeclaredMode> { self.declared_mode }
  fn declared_font(&self) -> Option<&FontDirective> { self.font.as_ref() }
  fn before_digest(&self) -> Option<&Vec<BeforeDigestClosure>> { Some(&self.before_digest) }
  fn after_digest(&self) -> Option<&Vec<DigestionClosure>> { Some(&self.after_digest) }
  fn is_prefix(&self) -> bool { self.is_prefix }

  fn invoke(&self, _once_only: bool) -> Result<Tokens> { Ok(Tokens!()) }
  fn invoke_primitive(&self) -> Result<Vec<Digested>> {
    Debug!("primitive invoke for {:?}", self.cs);
    // my $profiled = $state->lookupValue('PROFILING') && ($LaTeXML::CURRENT_TOKEN || $$self{cs});
    // my $tracing = $state->lookupValue('tracingcommands');
    // LaTeXML::Core::Definition::startProfiling($profiled, 'digest') if $profiled;
    // print STDERR '{' . $self->tracingCSName . "}\n" if $tracing;
    let mut invoked_boxes: Vec<Digested> = self.execute_before_digest()?;
    // An optional argument that abandoned the call (tex.web §392; `gullet::read_optional_delimited`): the primitive does
    // nothing, and its `after_digest` still pairs its `before_digest`.
    let args = match self.paramlist {
      None => Some(Vec::new()),
      Some(ref params) => params.read_primitive_arguments(Some(self))?,
    };
    // print STDERR $self->tracingArgs(@args) . "\n" if $tracing && @args;
    match (args, &self.replacement) {
      (None, _) => {},
      (Some(args), Some(PrimitiveBody::Closure(closure))) => invoked_boxes.extend(closure(args)?),
      (Some(args), Some(PrimitiveBody::String(symbol))) => {
        // Perl L73: $stomach->enterHorizontal if defined $replacement (def_primitive also puts it
        // in the prologue, ahead of a bounded group; here it finds horizontal mode already)
        crate::stomach::enter_horizontal();
        let box_tokens = self.box_reversion(&args)?;
        let box_props = SymHashMap::default();
        invoked_boxes.push(Digested::from(Tbox::new(
          *symbol, None, None, box_tokens, box_props,
        )));
      },
      (Some(args), None) => {
        // Perl L74-76: an undef replacement is an empty box (`isEmpty`) reverting as a string's
        // does, so a font switch (`\rm`) shows in `tex=` and `\mark{x}` keeps its argument.
        let box_tokens = self.box_reversion(&args)?;
        let mut box_props = SymHashMap::default();
        box_props.insert("isEmpty", Stored::Bool(true));
        invoked_boxes.push(Digested::from(Tbox::new(
          pin!(""),
          None,
          None,
          box_tokens,
          box_props,
        )));
      },
    }
    if !self.after_digest.is_empty() {
      // optimize to avoid needless generation of whatsits
      let mut w = Whatsit::default();
      let after_boxes = self.execute_after_digest(&mut w)?;
      invoked_boxes.extend(after_boxes);
    }

    // LaTeXML::Core::Definition::stopProfiling($profiled, 'digest') if $profiled;
    Ok(invoked_boxes)
  }

  fn do_absorption(&self, _document: &mut Document, _whatsit: &Whatsit) -> Result<Vec<Node>> {
    fatal!(
      Definition,
      Unexpected,
      "do_absorption on Primitive should never be called!"
    );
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
    // TODO: Rethink the memoize in this immutable setting
    // self.nargs = Some(nargs);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::common::arena;

  #[test]
  fn primitive_default_fields() {
    let p = Primitive::default();
    assert_eq!(arena::to_string(p.cs.text), "Primitive");
    assert!(p.paramlist.is_none());
    assert!(p.replacement.is_none());
    assert!(p.alias.is_none());
    assert!(p.before_digest.is_empty());
    assert!(p.after_digest.is_empty());
    assert!(p.nargs.is_none());
    assert!(p.reversion.is_none());
    assert!(!p.is_prefix);
  }

  #[test]
  fn primitive_partial_eq_by_cs() {
    // PartialEq compares by cs only — Perl parity (closures can't
    // be structurally compared).
    // Primitive doesn't derive Debug, so assert_eq! / assert_ne!
    // can't format it on failure — use plain equality checks.
    let mut a = Primitive::default();
    let mut b = Primitive::default();
    a.cs = T_CS!("\\foo");
    b.cs = T_CS!("\\foo");
    assert!(a == b, "same cs should compare equal");
    b.cs = T_CS!("\\bar");
    assert!(!(a == b), "different cs should not be equal");
  }

  #[test]
  fn primitive_is_prefix_reflects_field() {
    let mut p = Primitive::default();
    assert!(!p.is_prefix());
    p.is_prefix = true;
    assert!(p.is_prefix());
  }

  #[test]
  fn primitive_get_num_args_zero_without_params() {
    let p = Primitive::default();
    assert_eq!(p.get_num_args(), 0);
  }

  #[test]
  fn primitive_get_num_args_uses_nargs_override() {
    // If nargs is explicitly set, it takes precedence over paramlist.
    let p = Primitive {
      nargs: Some(3),
      ..Default::default()
    };
    assert_eq!(p.get_num_args(), 3);
  }

  #[test]
  fn primitive_before_digest_ref_returns_some_empty() {
    let p = Primitive::default();
    let bd = p.before_digest().expect("Some(&Vec)");
    assert!(bd.is_empty());
  }

  #[test]
  fn primitive_after_digest_ref_returns_some_empty() {
    let p = Primitive::default();
    let ad = p.after_digest().expect("Some(&Vec)");
    assert!(ad.is_empty());
  }

  #[test]
  fn primitive_get_parameters_none_by_default() {
    let p = Primitive::default();
    assert!(p.get_parameters().is_none());
  }

  #[test]
  fn primitive_options_default_all_false() {
    let o = PrimitiveOptions::default();
    assert!(!o.bounded);
    assert!(!o.is_prefix);
    assert!(!o.require_math);
    assert!(!o.forbid_math);
    assert!(!o.robust);
    assert!(!o.locked);
    assert!(!o.enter_horizontal);
    assert!(!o.leave_horizontal);
    assert!(o.nargs.is_none());
    assert!(o.scope.is_none());
    assert!(o.font.is_none());
    assert!(o.mode.is_none());
    assert!(o.alias.is_none());
    assert!(o.before_digest.is_empty());
    assert!(o.after_digest.is_empty());
    assert!(o.reversion.is_none());
  }
}
