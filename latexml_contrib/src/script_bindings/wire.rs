//! Wiring: turn a registration (prototype + Rhai body/template + option bag)
//! into a native definition via the shared core builders, plus the hook
//! trampolines and per-options-struct scalar mappers.

use latexml_core::{
  binding::content::declare_option_cs,
  pin,
  state::{install_definition, lookup_definition_stored},
};

use super::{
  engine::{GulletHandle, StomachHandle},
  *,
};

/// Contain a failure inside a script BODY: report it as an ordinary `Error:` and
/// fall back to `neutral`, instead of propagating an `Err` that aborts the whole
/// conversion.
///
/// This is the failure-isolation contract made real (`script_bindings_plan.md`
/// §"Failure isolation": a bad binding "degrades only that package … it can never
/// crash, hang, or corrupt a conversion"). Every trampoline below used to map a
/// Rhai error straight to `Error::from(..)?`, so ONE `throw` — or one typo'd
/// method name, or a `max_operations` breach — cost the entire document. Measured
/// before this change: a single throwing `DefMacro` produced an EMPTY document,
/// not a degraded one.
///
/// What `neutral` means per kind: an empty expansion for a macro/column-type/
/// reversion, no digested boxes for a primitive or a digest hook, an empty
/// property map, a false conditional, a zero-sized box. In each case the binding
/// contributes nothing and the surrounding document carries on — the same shape
/// as an undefined control sequence, which LaTeXML already survives.
///
/// Runaway failures still terminate: a Fatal the body raised (its own `Fatal()`, or
/// `Error!` past MAX_ERRORS) propagates from here as that Fatal. Containment bounds the
/// blast radius of one binding; it does not make a broken binding free.
///
/// A body that fails PART-WAY may leave elements it opened unclosed; the document
/// builder's auto-close handles that, so the result is structurally odd rather
/// than malformed.
pub(super) fn contain<T>(what: &str, e: Box<EvalAltResult>, neutral: T) -> Result<T> {
  // (a Fatal the body raised is not contained: it ends the conversion, as Perl's `Fatal` dies, #792)
  if let Some(fatal) = take_raised_fatal(&e) {
    return Err(fatal);
  }
  let (text, pos, chain) = describe_failure(&e);
  let located = with_script_locator(&text, script_locator(&failed_body_path(), pos));
  match chain {
    Some(chain) => latexml_core::Error!("script", what, located, chain),
    None => latexml_core::Error!("script", what, located),
  }
  Ok(neutral)
}

/// Install one `DefMacro` registration as a native expandable definition.
pub(super) fn wire_macro(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  body: FnPtr,
) -> Result<()> {
  let (cs, paramlist) = parse_prototype(proto, true)?;
  wire_macro_token(engine, ast, cs, paramlist, body)
}

/// [`wire_macro`] for a control sequence already in hand (Perl `DefMacroI`).
pub(super) fn wire_macro_token(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  cs: Token,
  paramlist: Option<latexml_core::parameter::Parameters>,
  body: FnPtr,
) -> Result<()> {
  let closure = macro_closure(engine, ast, cs.to_string(), body);
  def_macro(cs, paramlist, ExpansionBody::Closure(closure), None)?;
  Ok(())
}

/// A closure macro body: Perl's `($gullet, @args)` in, its value as the expansion.
fn macro_closure(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  cs_name: String,
  body: FnPtr,
) -> ExpansionClosure {
  let engine = engine.clone();
  let ast = ast.clone();
  Rc::new(move |args: Vec<ArgWrap>| -> Result<Tokens> {
    let dyn_args = perl_body_args(
      &ast,
      &body,
      Dynamic::from(GulletHandle),
      args,
      "DefMacro |args|",
    );
    let ret: Dynamic = match call_deferred_body(&engine, &ast, &body, dyn_args) {
      Ok(v) => v,
      Err(e) => return contain(&format!("macro {cs_name}"), e, Tokens::default()),
    };
    Ok(dynamic_to_tokens(ret))
  })
}

/// Perl's `coerceCS` (Package.pm:160): a Token as is; any other value as its string (Tokens' text, Perl's `ToString`),
/// which names a control sequence, `\csname X\endcsname` (a space after `\csname`) as `\X`, a single character
/// TokenizeInternal'd (an active character).
pub(super) fn coerce_cs(call: &str, v: Dynamic) -> std::result::Result<Token, Box<EvalAltResult>> {
  if let Some(t) = v.clone().try_cast::<Token>() {
    return Ok(t);
  }
  if v.is_unit() {
    return Err(format!("{call}: expected a control-sequence name or a Token, got ()").into());
  }
  let s = dynamic_to_string(v);
  if let Some(name) = s
    .strip_prefix("\\csname")
    .filter(|r| r.starts_with(char::is_whitespace))
    .and_then(|r| r.trim_start().strip_suffix("\\endcsname"))
  {
    Ok(latexml_core::T_CS!(format!("\\{name}").as_str()))
  } else if s.chars().count() == 1 {
    let tokens = mouth::tokenize_internal(TeXString::assembled(s.clone())).unlist();
    (tokens.into_iter().next()).ok_or_else(|| format!("{call}: '{s}' reads as no token").into())
  } else {
    Ok(latexml_core::T_CS!(s.as_str()))
  }
}

/// An I-form's parameter list (Package.pm:1164): `()` for none, else a parameter-spec string parsed for `cs`.
pub(super) fn i_form_params(
  call: &str,
  cs: &Token,
  spec: Dynamic,
) -> Result<Option<latexml_core::parameter::Parameters>> {
  if spec.is_unit() {
    Ok(None)
  } else if let Ok(spec) = spec.clone().into_string() {
    latexml_core::common::def_parser::parse_parameters(&spec, cs, true)
  } else {
    Err(Error::from(format!(
      "{call}: the parameter list is a string or (), got {}",
      type_label(&spec)
    )))
  }
}

/// Perl's `DefMacroI($cs, $paramlist, $expansion, %options)` (Package.pm:1157): the expansion a closure, TeX source,
/// `Tokens` or a `Token`, `()` for none; lowers to `def_macro` as `DefMacro` does.
pub(super) fn wire_macro_i(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  cs: Token,
  paramlist: Option<latexml_core::parameter::Parameters>,
  body: Dynamic,
  opts: Option<Map>,
) -> Result<()> {
  let cs_name = cs.to_string();
  // Expandable.pm:29-36: a string is packed and a Token wrapped, both unchecked; only a Tokens body is
  // balance-checked (and packed unless `nopackParameters`).
  let mut unchecked = false;
  let body = if let Some(fp) = body.clone().try_cast::<FnPtr>() {
    ExpansionBody::Closure(macro_closure(engine, ast, cs_name.clone(), fp))
  } else if body.is_unit() {
    ExpansionBody::Tokens(Tokens::default())
  } else if body.is_string() {
    unchecked = true;
    string_expansion(&body.into_string().unwrap_or_default())?
  } else if let Some(t) = body.clone().try_cast::<Tokens>() {
    ExpansionBody::Tokens(t)
  } else if let Some(t) = body.clone().try_cast::<Token>() {
    unchecked = true;
    ExpansionBody::Tokens(Tokens::new(vec![t]))
  } else {
    return Err(Error::from(format!(
      "DefMacroI ({cs_name}): the expansion is a closure, a string, Tokens, a Token or (), got {}",
      type_label(&body)
    )));
  };
  let mut options = opts
    .map(|o| expandable_options_from_map(&cs_name, o))
    .transpose()?;
  if unchecked {
    options = Some(string_expansion_options(options.unwrap_or_default()));
  }
  def_macro(cs, paramlist, body, options)?;
  Ok(())
}

/// Install one string-body `DefMacro('\proto', 'replacement')`. The body is TeX
/// source that becomes the macro's token expansion directly — Perl's most
/// common `DefMacro($proto, $string)` form, where `$string` is `TokenizeInternal`d
/// into the replacement (NOT a Rhai closure, so no per-expansion engine call).
pub(super) fn wire_macro_string(proto: &str, body: &str) -> Result<()> {
  let (cs, paramlist) = parse_prototype(proto, true)?;
  def_macro(
    cs,
    paramlist,
    string_expansion(body)?,
    Some(string_expansion_options(ExpandableOptions::default())),
  )?;
  Ok(())
}

/// A string body as Perl's `Expandable->new` takes it (Expandable.pm:29-31):
/// `TokenizeInternal($expansion)->packParameters`, with no balance check — Perl
/// Fatals on unbalanced braces only for a Tokens body (:33-35), so `DefMacro("\lb",
/// "{")` defines. Rust's own string-body `DefMacro!` packs at compile time the same way.
fn string_expansion(body: &str) -> Result<ExpansionBody> {
  Ok(ExpansionBody::Tokens(
    mouth::tokenize_internal(TeXString::assembled(body.to_string())).pack_parameters()?,
  ))
}

/// The options for a [`string_expansion`] (or a single-Token body, which Perl wraps
/// unchecked and unpacked): already packed, so `Expandable::new` neither packs again nor
/// applies the Tokens body's balance check. Perl's string branch packs whatever
/// `nopackParameters` says, so the flag is set either way.
fn string_expansion_options(mut options: ExpandableOptions) -> ExpandableOptions {
  options.nopack_parameters = true;
  options
}

/// String-body `DefMacro` with a trailing option bag (`DefMacro($proto, $string,
/// %opts)`). Same token expansion as [`wire_macro_string`], plus the scalar
/// `ExpandableOptions` from the map.
pub(super) fn wire_macro_string_opts(proto: &str, body: &str, opts: Map) -> Result<()> {
  let (cs, paramlist) = parse_prototype(proto, true)?;
  def_macro(
    cs,
    paramlist,
    string_expansion(body)?,
    Some(string_expansion_options(expandable_options_from_map(
      proto, opts,
    )?)),
  )?;
  Ok(())
}

/// Convert one digested constructor argument to the value a Rhai imperative body
/// receives. Mirrors Perl `Constructor.pm:137` — `&{$replacement}($document,
/// $whatsit->getArgs, …)` — where `getArgs` returns the stored arguments in
/// order: a normal (digested) arg is a boxed object, but an `Undigested`-family
/// arg (reader flagged `undigested`) is kept as raw `Tokens`. In Rust an
/// undigested arg is a `Digested::Postponed(Tokens)` (`raw_tokens()` is `Some`
/// exactly then), so we hand the inner `Tokens` to the script — usable with
/// `UnTeX`/`Expand`/`absorb` — instead of an opaque `Digested` handle (#634). A
/// normal arg stays a `Digested` handle; an omitted optional is Rhai `()`.
pub(super) fn ctor_arg_to_dynamic(a: &Option<Digested>) -> Dynamic {
  match a {
    Some(d) => match d.raw_tokens() {
      Some(tokens) => Dynamic::from(tokens.clone()),
      None => Dynamic::from(d.clone()),
    },
    None => Dynamic::UNIT,
  }
}

/// The imperative-body replacement closure: publishes the active context, calls
/// the body as Perl's `($document, @args, %props)` — `|document, arg1, …, props|`, the properties one map —
/// pops the context. Shared by every constructor form that uses a closure body.
pub(super) fn closure_replacement(
  body: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
  cs_name: String,
) -> ReplacementClosure {
  Rc::new(
    move |document: &mut Document, args: &Vec<Option<Digested>>, props| -> Result<()> {
      // RAII: the entry is popped on EVERY exit of this closure, including a
      // panic out of `body.call` (Rhai doesn't catch_unwind native calls) — so
      // a script-body panic can't leave a stale CTOR_CTX entry. Review M1.
      let _ctx_guard = CtorCtxGuard::new(CtorCtx { document, props });
      // `document` first (Perl's `$_[0]`), then each argument as its Rhai value.
      let mut call_args: Vec<Dynamic> = Vec::with_capacity(args.len() + 2);
      call_args.push(Dynamic::from(DocProxy));
      for a in args {
        call_args.push(ctor_arg_to_dynamic(a));
      }
      // The map is built only for a body that takes it.
      if closure_arity(&ast, body.fn_name())
        .is_none_or(|p| p.saturating_sub(body.curry().len()) > args.len() + 1)
      {
        call_args.push(Dynamic::from_map(props_to_map(props.clone())));
      }
      match call_deferred_body(&engine, &ast, &body, call_args) {
        Ok(_) => Ok(()),
        Err(e) => contain(&format!("constructor {cs_name}"), e, ()),
      }
    },
  )
}

/// The string-template replacement closure. The template is parsed **once** here
/// (at wire time) into the shared `ReplacementOp` AST — the same parser the
/// compile-time codegen uses (#171) — and the cached AST is interpreted per
/// invocation. This eliminates the former per-invocation byte-scan and removes
/// the second, divergent template implementation.
pub(super) fn template_replacement(template: &str) -> Result<ReplacementClosure> {
  let ops = Rc::new(replacement::parse_replacement(template)?);
  Ok(Rc::new(move |document: &mut Document, args, props| {
    replacement::apply_ops(&ops, document, args, props)
  }))
}

/// Install one `DefConstructor` (imperative body, no options) via the shared
/// `ConstructorBuilder`.
pub(super) fn wire_constructor(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  body: FnPtr,
) -> Result<()> {
  let repl = closure_replacement(body, engine.clone(), ast.clone(), proto.to_string());
  ConstructorBuilder::new(proto)?.replacement(repl).install()
}

/// Install a `DefConstructor` with an option bag (`#{ mode, afterDigest, … }`)
/// through the shared `ConstructorBuilder` — the *same* builder the
/// `DefConstructor!` macro targets, so the two front-ends cannot drift. Scalar
/// options route through the builder's single-source `set_option`; closure
/// options through its typed setters (here, `after_digest`).
pub(super) fn wire_constructor_opts(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  repl: ConstructorRepl,
  opts: Map,
) -> Result<()> {
  wire_constructor_built(
    engine,
    ast,
    ConstructorBuilder::new(proto)?,
    proto,
    Some(repl),
    opts,
  )
}

/// Perl's `DefConstructorI($cs, $paramlist, $replacement, %options)` (Package.pm:1453): the replacement a template
/// string or a closure, `()` for none.
pub(super) fn wire_constructor_i(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  cs: Token,
  paramlist: Option<latexml_core::parameter::Parameters>,
  repl: Dynamic,
  opts: Map,
) -> Result<()> {
  let name = cs.to_string();
  let repl = if repl.is_unit() {
    None
  } else if let Some(fp) = repl.clone().try_cast::<FnPtr>() {
    Some(ConstructorRepl::Closure(fp))
  } else if let Ok(t) = repl.clone().into_string() {
    Some(ConstructorRepl::Template(t))
  } else {
    return Err(Error::from(format!(
      "DefConstructorI ({name}): the replacement is a template string, a closure or (), got {}",
      type_label(&repl)
    )));
  };
  let builder = ConstructorBuilder::from_cs(cs, paramlist);
  wire_constructor_built(engine, ast, builder, &name, repl, opts)
}

fn wire_constructor_built(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  builder: ConstructorBuilder,
  proto: &str,
  repl: Option<ConstructorRepl>,
  opts: Map,
) -> Result<()> {
  let replacement = match repl {
    Some(ConstructorRepl::Template(t)) => Some(template_replacement(&t)?),
    Some(ConstructorRepl::Closure(b)) => Some(closure_replacement(
      b,
      engine.clone(),
      ast.clone(),
      proto.to_string(),
    )),
    None => None,
  };
  let operation = format!("DefConstructor ({proto})");
  let opts = checked_opts(
    &operation,
    CONSTRUCTOR_OPTIONS,
    &["outer", "long", "attributeForm"],
    opts,
  )?;
  let builder = match replacement {
    Some(r) => builder.replacement(r),
    None => builder,
  };
  apply_opts(&operation, builder, opts, engine, ast)?.install()
}

/// Install one `DefEnvironment` registration (template or imperative body, with
/// an option bag — possibly empty) through the shared `EnvironmentBuilder`.
/// The imperative body reaches `#body` via `document.absorbProperty("body")`.
pub(super) fn wire_environment(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  repl: ConstructorRepl,
  opts: Map,
) -> Result<()> {
  let replacement = match repl {
    ConstructorRepl::Template(t) => template_replacement(&t)?,
    ConstructorRepl::Closure(b) => {
      closure_replacement(b, engine.clone(), ast.clone(), proto.to_string())
    },
  };
  let operation = format!("DefEnvironment ({proto})");
  let opts = checked_opts(&operation, ENVIRONMENT_OPTIONS, &["attributeForm"], opts)?;
  let builder = EnvironmentBuilder::new(proto)?.replacement(replacement);
  apply_opts(&operation, builder, opts, engine, ast)?.install()
}

/// The builder surface the option-bag loop needs — implemented for both core
/// builders so [`apply_opts`] is written once. (A local trait over the foreign
/// builder types; new closure options are added in `apply_opts` + one impl line
/// per builder.)
pub(super) trait BindingBuilder: Sized {
  fn set_option(self, key: &str, value: OptionValue) -> Result<Self>;
  fn after_digest(self, hook: DigestionClosure) -> Self;
  fn after_digest_begin(self, hook: DigestionClosure) -> Self;
  fn after_digest_body(self, hook: DigestionClosure) -> Self;
  fn before_digest(self, hook: BeforeDigestClosure) -> Self;
  fn before_digest_end(self, hook: BeforeDigestClosure) -> Self;
  fn before_construct(self, hook: ConstructionClosure) -> Self;
  fn after_construct(self, hook: ConstructionClosure) -> Self;
  fn properties(self, props: PropertiesClosure) -> Self;
  fn reversion(self, rev: Reversion) -> Self;
  fn font(self, font: FontDirective) -> Self;
  fn sizer(self, sizer: latexml_core::definition::SizingClosure) -> Self;
  // (`install` stays inherent on each builder: call sites get the concrete
  // type back from `apply_opts`, so a trait method would be dead code.)
}

macro_rules! impl_binding_builder {
  ($t:ty) => {
    impl BindingBuilder for $t {
      fn set_option(self, key: &str, value: OptionValue) -> Result<Self> {
        <$t>::set_option(self, key, value)
      }
      fn after_digest(self, hook: DigestionClosure) -> Self { <$t>::after_digest(self, hook) }
      fn after_digest_begin(self, hook: DigestionClosure) -> Self {
        <$t>::after_digest_begin(self, hook)
      }
      fn after_digest_body(self, hook: DigestionClosure) -> Self {
        <$t>::after_digest_body(self, hook)
      }
      fn before_digest(self, hook: BeforeDigestClosure) -> Self { <$t>::before_digest(self, hook) }
      fn before_digest_end(self, hook: BeforeDigestClosure) -> Self {
        <$t>::before_digest_end(self, hook)
      }
      fn before_construct(self, hook: ConstructionClosure) -> Self {
        <$t>::before_construct(self, hook)
      }
      fn after_construct(self, hook: ConstructionClosure) -> Self {
        <$t>::after_construct(self, hook)
      }
      fn properties(self, props: PropertiesClosure) -> Self { <$t>::properties(self, props) }
      fn reversion(self, rev: Reversion) -> Self { <$t>::reversion(self, rev) }
      fn font(self, font: FontDirective) -> Self { <$t>::font(self, font) }
      fn sizer(self, sizer: latexml_core::definition::SizingClosure) -> Self {
        <$t>::sizer(self, sizer)
      }
    }
  };
}
impl_binding_builder!(ConstructorBuilder);
impl_binding_builder!(EnvironmentBuilder);

/// Perl's `CheckOptions` over a Rhai option bag (`options::check_options`): the returned bag keeps
/// the keys `allowed` lists, less those in `unsupported` (Perl keys the core cannot honour yet),
/// each of which is warned when set rather than dropped silently.
pub(super) fn checked_opts(
  operation: &str,
  allowed: &[&str],
  unsupported: &[&str],
  mut opts: Map,
) -> Result<Map> {
  check_options(operation, allowed, opts.keys().map(|k| k.as_str()))?;
  opts.retain(|key, val| {
    if unsupported.contains(&key.as_str()) {
      if val.is::<FnPtr>() || dynamic_to_bool(val) {
        unsupported_option(operation, key);
      }
      false
    } else {
      allowed.contains(&key.as_str())
    }
  });
  Ok(opts)
}

/// An option value as Perl flattens it (Package.pm:1304): an array of closures is each closure in turn.
pub(super) fn hooks_of(val: Dynamic) -> impl Iterator<Item = Dynamic> {
  let items = if val.is_array()
    && val
      .clone()
      .cast::<rhai::Array>()
      .iter()
      .all(|v| v.is::<FnPtr>())
  {
    val.cast::<rhai::Array>()
  } else {
    vec![val]
  };
  items.into_iter()
}

/// Apply a Rhai option bag onto a builder: closure options become trampolines
/// (typed setters), `properties` also accepts a static map, scalars route
/// through the builder's single-source `set_option`. Shared by the constructor
/// and environment front-ends.
pub(super) fn apply_opts<B: BindingBuilder>(
  operation: &str,
  mut builder: B,
  opts: Map,
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
) -> Result<B> {
  for (key, val) in opts
    .into_iter()
    .flat_map(|(k, v)| hooks_of(v).map(move |v| (k.clone(), v)))
  {
    match val.clone().try_cast::<FnPtr>() {
      Some(fp) => {
        // Closure option → typed builder setter (front-end builds the closure).
        match key.as_str() {
          "afterDigest" => {
            builder = builder.after_digest(after_digest_trampoline(
              fp,
              engine.clone(),
              ast.clone(),
              "afterDigest",
            ));
          },
          "afterDigestBegin" => {
            builder = builder.after_digest_begin(after_digest_trampoline(
              fp,
              engine.clone(),
              ast.clone(),
              "afterDigestBegin",
            ));
          },
          "afterDigestBody" => {
            builder = builder.after_digest_body(after_digest_trampoline(
              fp,
              engine.clone(),
              ast.clone(),
              "afterDigestBody",
            ));
          },
          "properties" => {
            builder = builder.properties(properties_trampoline(fp, engine.clone(), ast.clone()));
          },
          "beforeDigest" => {
            builder = builder.before_digest(before_digest_trampoline(
              fp,
              engine.clone(),
              ast.clone(),
              "beforeDigest",
            ));
          },
          "beforeDigestEnd" => {
            builder = builder.before_digest_end(before_digest_trampoline(
              fp,
              engine.clone(),
              ast.clone(),
              "beforeDigestEnd",
            ));
          },
          "beforeConstruct" => {
            builder =
              builder.before_construct(construction_trampoline(fp, engine.clone(), ast.clone()));
          },
          "reversion" => {
            builder = builder.reversion(Reversion::Closure(reversion_trampoline(
              fp,
              engine.clone(),
              ast.clone(),
            )));
          },
          "sizer" => {
            builder = builder.sizer(sizer_trampoline(fp, engine.clone(), ast.clone()));
          },
          "afterConstruct" => {
            builder =
              builder.after_construct(construction_trampoline(fp, engine.clone(), ast.clone()));
          },
          // A closure for a key that takes a value (`nargs`, `mode`, …).
          other => unsupported_option(operation, &format!("{other} as a closure")),
        }
      },
      _ => {
        if key.as_str() == "properties" && val.is_map() {
          // Static property map (Perl's `properties => { key => value, … }`).
          let map = val.cast::<Map>();
          let (engine, ast) = (engine.clone(), ast.clone());
          builder = builder.properties(Rc::new(move |args: &Vec<Option<Digested>>| {
            Ok(rhai_map_to_props(call_property_closures(
              &engine,
              &ast,
              map.clone(),
              args,
            )?))
          }));
        } else if key.as_str() == "reversion" {
          // A string or Tokens reversion (`reversion => "\\begin{x}#1\\end{x}"`, "" disables).
          builder = builder.reversion(Reversion::Tokens(dynamic_to_tokens(val)));
        } else if key.as_str() == "font" && val.is_map() {
          // Partial-font directive (`font => { family => 'typewriter', … }`).
          let font = font_from_rhai_map(val.cast::<Map>());
          builder = builder.font(FontDirective::Asset(Rc::new(font)));
        } else if matches!(key.as_str(), "sizer" | "properties" | "font") {
          // A string sizer (Perl's `sizer => '#1'`) or a non-map font/properties.
          unsupported_option(operation, &format!("{key} as a {}", type_label(&val)));
        } else if let Some(ov) = dynamic_to_option_value(&val) {
          // Scalar option → the builder's generic, single-source `set_option`.
          builder = builder.set_option(key.as_str(), ov)?;
        }
      },
    }
  }
  Ok(builder)
}

/// Build a `before/afterConstruct` trampoline: the body is Perl's `($document, $whatsit)` (Constructor.pm:136-139),
/// the document published as active context and the whatsit read-only.
pub(super) fn construction_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
) -> ConstructionClosure {
  Rc::new(
    move |document: &mut Document, whatsit: &Whatsit| -> Result<()> {
      // RAII pop on every exit incl. panic (review M1).
      let _ctx_guard = CtorCtxGuard::new(CtorCtx {
        document,
        props: whatsit.get_properties(),
      });
      let _whatsit_guard = WhatsitCtxGuard::new((whatsit as *const Whatsit as *mut Whatsit, false));
      let args = (Dynamic::from(DocProxy), Dynamic::from(WhatsitProxy));
      let _: Dynamic = call_deferred_body(&engine, &ast, &fp, args)
        .or_else(|e| contain("afterConstruct", e, Dynamic::UNIT))?;
      Ok(())
    },
  )
}

/// Build a constructor's `afterDigest`/`afterDigestBegin`/`afterDigestBody` trampoline (`hook` names it in errors):
/// the body is Perl's `($stomach, $whatsit)` (Constructor.pm:114-117), the whatsit published mutable. A body declaring
/// the whatsit alone ([`declares_lead`]) is the old form, given the whatsit, Warned `deprecated` once per binding load.
pub(super) fn after_digest_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
  hook: &'static str,
) -> DigestionClosure {
  Rc::new(move |w: &mut Whatsit| -> Result<Vec<Digested>> {
    // RAII pop on every exit incl. panic (review M1).
    let _whatsit_guard = WhatsitCtxGuard::new((w as *mut Whatsit, true));
    let lead = if declares_lead(&ast, &fp, 1) {
      Some(Dynamic::from(StomachHandle))
    } else {
      warn_deprecated_in(&ast, old_digest_hook(hook));
      None
    };
    let args: Vec<Dynamic> = lead
      .into_iter()
      .chain(std::iter::once(Dynamic::from(WhatsitProxy)))
      .collect();
    let result =
      call_deferred_body(&engine, &ast, &fp, args).or_else(|e| contain(hook, e, Dynamic::UNIT))?;
    Ok(returned_boxes(&ast, result, HOOK_NON_BOX))
  })
}

/// The [`super::DEPRECATED_ALIASES`] key of a constructor digest hook's old one-argument form.
fn old_digest_hook(hook: &str) -> &'static str {
  match hook {
    "afterDigestBegin" => "afterDigestBegin |whatsit|",
    "afterDigestBody" => "afterDigestBody |whatsit|",
    _ => "afterDigest |whatsit|",
  }
}

/// Build a primitive's `afterDigest` trampoline: the body is Perl's `($stomach)` (Primitive.pm:79); there is no
/// whatsit to pass. A parameter type's runs for effect only ([`run_parameter_hook`]).
pub(super) fn stomach_after_digest_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
) -> DigestionClosure {
  Rc::new(move |_w: &mut Whatsit| -> Result<Vec<Digested>> {
    let result = call_deferred_body(&engine, &ast, &fp, (Dynamic::from(StomachHandle),))
      .or_else(|e| contain("afterDigest", e, Dynamic::UNIT))?;
    Ok(returned_boxes(&ast, result, HOOK_NON_BOX))
  })
}

/// Build a `beforeDigest`/`beforeDigestEnd` trampoline (`hook` names it in errors): the body is Perl's `($stomach)`
/// (Primitive.pm:42-47), run before the arguments are digested; the boxes it returns are put on the list. A body
/// declaring no parameter (`|| …`) is Perl's `sub {…}` ignoring `@_`.
pub(super) fn before_digest_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
  hook: &'static str,
) -> BeforeDigestClosure {
  Rc::new(move || -> Result<Vec<Digested>> {
    let result = call_deferred_body(&engine, &ast, &fp, (Dynamic::from(StomachHandle),))
      .or_else(|e| contain(hook, e, Dynamic::UNIT))?;
    Ok(returned_boxes(&ast, result, HOOK_NON_BOX))
  })
}

/// Run a parameter type's `beforeDigest`/`afterDigest` hook (`hook` names it in errors): the body is Perl's
/// `($stomach)`, run for effect only — its value is ignored (Parameter.pm:133-136), unlike a definition's.
fn run_parameter_hook(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  fp: &FnPtr,
  hook: &str,
) -> Result<Vec<Digested>> {
  let _: Dynamic = call_deferred_body(engine, ast, fp, (Dynamic::from(StomachHandle),))
    .or_else(|e| contain(hook, e, Dynamic::UNIT))?;
  Ok(Vec::new())
}

/// Which hook list a runtime `LookupDefinition(cs).push*/unshift*` targets (#321).
/// Names mirror the `DefConstructor` option-bag hooks 1:1. The construct and body
/// families exist only on `Constructor` (Perl `DefConstructor`): `Primitive` and
/// `MathPrimitive` run only the digest pair, so a construct/body push onto them is
/// a script error, not a silent no-op.
#[derive(Clone, Copy)]
pub(super) enum HookFamily {
  BeforeDigest,
  AfterDigest,
  BeforeConstruct,
  AfterConstruct,
  AfterDigestBody,
}

impl HookFamily {
  fn name(self) -> &'static str {
    match self {
      HookFamily::BeforeDigest => "beforeDigest",
      HookFamily::AfterDigest => "afterDigest",
      HookFamily::BeforeConstruct => "beforeConstruct",
      HookFamily::AfterConstruct => "afterConstruct",
      HookFamily::AfterDigestBody => "afterDigestBody",
    }
  }
}

/// Append (`at_front = false`, Perl `push`) or prepend (`at_front = true`, Perl
/// `unshift`) a hook onto a definition's hook list.
fn insert_hook<T>(list: &mut Vec<T>, at_front: bool, hook: T) {
  if at_front {
    list.insert(0, hook);
  } else {
    list.push(hook);
  }
}

fn def_kind_name(stored: &Stored) -> &'static str {
  match stored {
    Stored::Constructor(_) => "a Constructor",
    Stored::Primitive(_) => "a Primitive",
    Stored::MathPrimitive(_) => "a MathPrimitive",
    Stored::Expandable(_) => "a Macro",
    Stored::Conditional(_) => "a Conditional",
    Stored::Register(_) => "a Register",
    _ => "a non-definition",
  }
}

fn wrong_kind_err(cs: &str, family: HookFamily, stored: &Stored) -> Box<EvalAltResult> {
  Box::<EvalAltResult>::from(format!(
    "LookupDefinition({cs}): cannot push a {} hook onto {} — only DefConstructor \
     carries construct/body hooks; digest hooks need a DefConstructor/DefPrimitive/DefMath",
    family.name(),
    def_kind_name(stored),
  ))
}

/// Runtime hook-push behind `LookupDefinition(cs).push<H>(fn)` / `.unshift<H>(fn)`
/// (#321 — the BookML `push(@{ $$def{afterConstruct} }, sub{…})` shape). Perl
/// mutates the shared blessed def-hash in place; our installed defs have no
/// interior mutability, so we clone the CURRENT front definition, splice the
/// trampolined hook into the matching list, and re-install at `Scope::InPlace`.
/// In-place replaces the front binding WITHOUT touching the save stack (Perl
/// `State.pm:175` `'inplace'`), so the patch keeps the definition's existing
/// level: it is the active meaning immediately, sequential pushes accumulate by
/// re-looking-up, and it rides exactly as long as the current binding — a
/// faithful match to Perl mutating the shared object in place. This corrects an
/// earlier `Scope::Global` re-install that promoted a locally-bound def to
/// global (harmless for BookML, which only patches already-global defs, but a
/// real divergence — see PR #333 discussion r3623947537, @xworld21).
pub(super) fn push_definition_hook(
  token: &Token,
  family: HookFamily,
  at_front: bool,
  fp: FnPtr,
) -> std::result::Result<(), Box<EvalAltResult>> {
  let (engine, ast) = current_script()?;
  let cs = token.to_string();
  let stored = lookup_definition_stored(token)
    .map_err(rhai_err)?
    .ok_or_else(|| {
      Box::<EvalAltResult>::from(format!(
        "LookupDefinition({cs}).push{}: {cs} is not defined",
        family.name()
      ))
    })?;

  // Build the correctly-typed trampoline for THIS family once, then splice it into
  // the matching list of whichever concrete definition kind is installed (only one
  // match arm runs, so the trampoline is moved into it).
  match family {
    HookFamily::BeforeDigest => {
      let hook = before_digest_trampoline(fp, engine, ast, "beforeDigest");
      match stored {
        Stored::Constructor(rc) => {
          let mut d = (*rc).clone();
          insert_hook(&mut d.before_digest, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        Stored::Primitive(rc) => {
          let mut d = (*rc).clone();
          insert_hook(&mut d.before_digest, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        Stored::MathPrimitive(rc) => {
          let mut d = (*rc).clone();
          insert_hook(&mut d.options.before_digest, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        other => return Err(wrong_kind_err(&cs, family, &other)),
      }
    },
    HookFamily::AfterDigest => {
      // A constructor's hook gets Perl's `($stomach, $whatsit)`, a primitive's `($stomach)`.
      match stored {
        Stored::Constructor(rc) => {
          let hook = after_digest_trampoline(fp, engine, ast, "afterDigest");
          let mut d = (*rc).clone();
          insert_hook(&mut d.after_digest, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        Stored::Primitive(rc) => {
          let hook = stomach_after_digest_trampoline(fp, engine, ast);
          let mut d = (*rc).clone();
          insert_hook(&mut d.after_digest, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        Stored::MathPrimitive(rc) => {
          let hook = stomach_after_digest_trampoline(fp, engine, ast);
          let mut d = (*rc).clone();
          insert_hook(&mut d.options.after_digest, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        other => return Err(wrong_kind_err(&cs, family, &other)),
      }
    },
    HookFamily::BeforeConstruct => {
      let hook = construction_trampoline(fp, engine, ast);
      match stored {
        Stored::Constructor(rc) => {
          let mut d = (*rc).clone();
          insert_hook(&mut d.before_construct, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        other => return Err(wrong_kind_err(&cs, family, &other)),
      }
    },
    HookFamily::AfterConstruct => {
      let hook = construction_trampoline(fp, engine, ast);
      match stored {
        Stored::Constructor(rc) => {
          let mut d = (*rc).clone();
          insert_hook(&mut d.after_construct, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        other => return Err(wrong_kind_err(&cs, family, &other)),
      }
    },
    HookFamily::AfterDigestBody => {
      let hook = after_digest_trampoline(fp, engine, ast, "afterDigestBody");
      match stored {
        Stored::Constructor(rc) => {
          let mut d = (*rc).clone();
          insert_hook(&mut d.after_digest_body, at_front, hook);
          install_definition(d, Some(Scope::InPlace));
        },
        other => return Err(wrong_kind_err(&cs, family, &other)),
      }
    },
  }
  Ok(())
}

/// A properties map's closure values called with Perl's `($stomach, @args)`, each replaced by what it returns
/// (Constructor.pm:101-104).
fn call_property_closures(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  map: Map,
  args: &[Option<Digested>],
) -> Result<Map> {
  let mut props = Map::new();
  for (key, val) in map {
    let val = match val.clone().try_cast::<FnPtr>() {
      Some(fp) => {
        let dyn_args: Vec<Dynamic> = std::iter::once(Dynamic::from(StomachHandle))
          .chain(args.iter().map(ctor_arg_to_dynamic))
          .collect();
        call_deferred_body(engine, ast, &fp, dyn_args)
          .or_else(|e| contain("properties", e, Dynamic::UNIT))?
      },
      None => val,
    };
    props.insert(key, val);
  }
  Ok(props)
}

/// Build a `properties` trampoline (Perl `properties => sub {…}`): the body is Perl's `($stomach, @args)`
/// (Constructor.pm:99), each argument as `whatsit.getArg` gives it (`()` for an omitted optional), and returns a map
/// whose entries become the whatsit's properties, for the template's `#name` holes. A body declaring the arguments
/// alone ([`declares_lead`]) is the old form, given TeX-source strings, Warned `deprecated` once per binding load.
pub(super) fn properties_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
) -> PropertiesClosure {
  Rc::new(
    move |args: &Vec<Option<Digested>>| -> Result<SymHashMap<Stored>> {
      let dyn_args: Vec<Dynamic> = if declares_lead(&ast, &fp, args.len()) {
        std::iter::once(Dynamic::from(StomachHandle))
          .chain(args.iter().map(ctor_arg_to_dynamic))
          .collect()
      } else {
        warn_deprecated_in(&ast, "properties |args|");
        args
          .iter()
          .map(|a| match a {
            Some(d) => Dynamic::from(d.untex().unwrap_or_default()),
            None => Dynamic::UNIT,
          })
          .collect()
      };
      let ret: Dynamic = call_deferred_body(&engine, &ast, &fp, dyn_args)
        .or_else(|e| contain("properties", e, Dynamic::UNIT))?;
      if ret.is_unit() {
        Ok(SymHashMap::default())
      } else if ret.is_map() {
        Ok(rhai_map_to_props(call_property_closures(
          &engine,
          &ast,
          ret.cast::<Map>(),
          args,
        )?))
      } else {
        Err(Error::from(
          "script properties: body must return a map (or unit)",
        ))
      }
    },
  )
}

/// Map a Rhai scalar `Dynamic` to a builder `OptionValue` (string/bool/int).
pub(super) fn dynamic_to_option_value(v: &Dynamic) -> Option<OptionValue> {
  if v.is_string() {
    Some(OptionValue::Str(
      v.clone().into_string().unwrap_or_default(),
    ))
  } else if v.is_bool() {
    v.as_bool().ok().map(OptionValue::Bool)
  } else {
    v.as_int().ok().map(OptionValue::Int)
  }
}

/// Coerce a Rhai scalar to a bool with the SAME policy as the builder's
/// `OptionValue::into_bool` (bool as-is, int ≠ 0, non-empty string = true) —
/// the single shared coercion. Review m4: the `*_options_from_map` loops below
/// previously used `as_bool().unwrap_or(false)`, which silently coerced an int
/// (`bounded: 1`) or string (`protected: "yes"`) option to `false`, diverging
/// from the `OptionValue`/`set_option` path that the same bindings reach via
/// scalar options.
pub(super) fn dynamic_to_bool(v: &Dynamic) -> bool {
  dynamic_to_option_value(v)
    .and_then(|ov| ov.into_bool().ok())
    .unwrap_or(false)
}

/// The [`super::DEPRECATED_ALIASES`] key of a digest hook's non-box value.
const HOOK_NON_BOX: &str = "a digest hook returning a non-box";

/// The boxes a primitive's body returns, as Perl's `invoke` keeps them (Primitive.pm:78): a box, an array of boxes,
/// or `()` for none. Any other value is Perl's "Execution yielded non boxes" Error (Stomach.pm:219-223); for one
/// release it is dropped with a deprecation Warning, as bodies returned their last value unread before.
fn primitive_boxes(ast: &Rc<AST>, result: Dynamic) -> Vec<Digested> {
  returned_boxes(ast, result, "DefPrimitive returning a non-box")
}

/// [`primitive_boxes`] for any body whose boxes Perl keeps — a digest hook's too (`executeBeforeDigest`,
/// `executeAfterDigest`, Primitive.pm:42-54; a constructor's `@post`, Constructor.pm:114-122) — Warning under `old`.
fn returned_boxes(ast: &Rc<AST>, result: Dynamic, old: &'static str) -> Vec<Digested> {
  let items = if result.is_array() {
    result.cast::<rhai::Array>()
  } else {
    vec![result]
  };
  let mut boxes = Vec::new();
  let mut non_box = false;
  for item in items {
    if item.is_unit() {
      continue;
    }
    match item.clone().try_cast::<Digested>() {
      Some(d) => boxes.push(d),
      None => non_box = true,
    }
  }
  if non_box {
    warn_deprecated_in(ast, old);
  }
  boxes
}

/// Install one `DefPrimitive` registration as a native primitive whose body runs at digestion time. The body
/// receives Perl's `($stomach, @args)` ([`perl_body_args`]); the boxes it returns are the primitive's
/// ([`primitive_boxes`]), as the `DefPrimitive!` macro's `into_digested_result`.
pub(super) fn wire_primitive(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  body: FnPtr,
  options: PrimitiveOptions,
) -> Result<()> {
  let (cs, paramlist) = parse_prototype(proto, true)?;
  wire_primitive_i(engine, ast, cs, paramlist, Some(body), options)
}

/// Perl's `DefPrimitiveI($cs, $paramlist, $replacement, %options)` (Package.pm:1291): [`wire_primitive`] for a
/// control sequence and parameters in hand; no replacement (`()`) digests to nothing.
pub(super) fn wire_primitive_i(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  cs: Token,
  paramlist: Option<latexml_core::parameter::Parameters>,
  body: Option<FnPtr>,
  options: PrimitiveOptions,
) -> Result<()> {
  let cs_name = cs.to_string();
  let engine = engine.clone();
  let ast = ast.clone();
  let closure = body.map(|body| -> PrimitiveClosure {
    Rc::new(move |args: Vec<ArgWrap>| -> Result<Vec<Digested>> {
      let dyn_args = perl_body_args(
        &ast,
        &body,
        Dynamic::from(StomachHandle),
        args,
        "DefPrimitive |args|",
      );
      let result: Dynamic = call_deferred_body(&engine, &ast, &body, dyn_args)
        .or_else(|e| contain(&format!("primitive {cs_name}"), e, Dynamic::UNIT))?;
      Ok(primitive_boxes(&ast, result))
    })
  });
  def_primitive(cs, paramlist, closure.map(PrimitiveBody::Closure), options)?;
  Ok(())
}

/// `DefMacro` with an option bag: scalars onto `ExpandableOptions`.
pub(super) fn wire_macro_opts(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  body: FnPtr,
  opts: Map,
) -> Result<()> {
  let (cs, paramlist) = parse_prototype(proto, true)?;
  let closure = macro_closure(engine, ast, cs.to_string(), body);
  def_macro(
    cs,
    paramlist,
    ExpansionBody::Closure(closure),
    Some(expandable_options_from_map(proto, opts)?),
  )?;
  Ok(())
}

/// Map a Rhai option bag onto `ExpandableOptions`, checked against Perl's `$macro_options`.
pub(super) fn expandable_options_from_map(proto: &str, opts: Map) -> Result<ExpandableOptions> {
  let mut o = ExpandableOptions::default();
  for (key, val) in checked_opts(&format!("DefMacro ({proto})"), MACRO_OPTIONS, &[], opts)? {
    let b = dynamic_to_bool(&val);
    match key.as_str() {
      "locked" => o.locked = b,
      "protected" => o.protected = b,
      "outer" => o.outer = b,
      "long" => o.long = b,
      "mathactive" => o.mathactive = b,
      "robust" => o.robust = b,
      "scope" => o.scope = scope_of(&dynamic_to_string(val.clone())),
      "nopackParameters" => o.nopack_parameters = b,
      _ => {},
    }
  }
  Ok(o)
}

/// Map a Rhai option bag onto `PrimitiveOptions` — the full `DefPrimitive!` set:
/// scalars PLUS the `beforeDigest`/`afterDigest` closures, wired through the same
/// trampolines the constructor option-bag uses (the compile-time `DefPrimitive!`
/// macro accepts these via `defi_opts!`'s generic digest-hook arms, so the two
/// front-ends match). `engine`/`ast` are the loading script's handles, captured by
/// the hook trampolines. The keys are checked against Perl's `$primitive_options`.
pub(super) fn primitive_options_from_map(
  proto: &str,
  opts: Map,
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
) -> Result<PrimitiveOptions> {
  let mut o = PrimitiveOptions::default();
  let operation = format!("DefPrimitive ({proto})");
  for (key, val) in checked_opts(&operation, PRIMITIVE_OPTIONS, &["outer", "long"], opts)? {
    let b = dynamic_to_bool(&val);
    match key.as_str() {
      "bounded" => o.bounded = b,
      "isPrefix" => o.is_prefix = b,
      "requireMath" => o.require_math = b,
      "forbidMath" => o.forbid_math = b,
      "robust" => o.robust = b,
      "locked" => o.locked = b,
      "enterHorizontal" => o.enter_horizontal = b,
      "leaveHorizontal" => o.leave_horizontal = b,
      "scope" => o.scope = scope_of(&dynamic_to_string(val.clone())),
      "mode" => o.mode = Some(dynamic_to_string(val.clone())),
      "alias" => o.alias = Some(dynamic_to_string(val.clone())),
      "font" => match val.clone().try_cast::<Map>() {
        Some(map) => o.font = Some(FontDirective::Asset(Rc::new(font_from_rhai_map(map)))),
        None => unsupported_option(&operation, "font as a string"),
      },
      "beforeDigest" => {
        for fp in hooks_of(val.clone()).filter_map(|v| v.try_cast::<FnPtr>()) {
          o.before_digest.push(before_digest_trampoline(
            fp,
            engine.clone(),
            ast.clone(),
            "beforeDigest",
          ));
        }
      },
      "afterDigest" => {
        for fp in hooks_of(val.clone()).filter_map(|v| v.try_cast::<FnPtr>()) {
          o.after_digest.push(stomach_after_digest_trampoline(
            fp,
            engine.clone(),
            ast.clone(),
          ));
        }
      },
      _ => {},
    }
  }
  Ok(o)
}

/// Install one `DefConditional` registration (Perl Package.pm:1187-1236): the Rhai test closure
/// receives each argument as Tokens (a Token, or its string for a non-token argument) and returns
/// a bool; with no test, the `\newif` form (`\footrue`/`\foofalse`, `SetCondition`).
pub(super) fn wire_conditional(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  test: Option<FnPtr>,
  opts: Map,
) -> Result<()> {
  let (cs, paramlist) = parse_prototype(proto, true)?;
  wire_conditional_i(engine, ast, cs, paramlist, test, opts)
}

/// Perl's `DefConditionalI($cs, $paramlist, $test, %options)` (Package.pm:1194): [`wire_conditional`] for a control
/// sequence and parameters in hand.
pub(super) fn wire_conditional_i(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  cs: Token,
  paramlist: Option<latexml_core::parameter::Parameters>,
  test: Option<FnPtr>,
  opts: Map,
) -> Result<()> {
  let operation = format!("DefConditional ({cs})");
  let mut options = ConditionalOptions::default();
  for (key, val) in checked_opts(&operation, CONDITIONAL_OPTIONS, &["skipper"], opts)? {
    match key.as_str() {
      "scope" => options.scope = scope_of(&dynamic_to_string(val)),
      "locked" => options.locked = Some(dynamic_to_bool(&val)),
      _ => {},
    }
  }
  let cs_name = cs.to_string();
  let engine = engine.clone();
  let ast = ast.clone();
  let nargs = paramlist.as_ref().map_or(0, |p| p.get_num_args());
  let closure = test.map(|test| -> ConditionalClosure {
    Rc::new(move |mut args: Vec<ArgWrap>| -> Result<bool> {
      // Perl's `&$test($gullet, @args)` (Conditional.pm) when the test declares the gullet; else the arguments alone.
      // An argument `IfCondition` was not given is Perl's undef, `()`.
      args.resize_with(nargs, ArgWrap::default);
      let mut dyn_args: Vec<Dynamic> = Vec::with_capacity(nargs + 1);
      if declares_lead(&ast, &test, nargs) {
        dyn_args.push(Dynamic::from(GulletHandle));
      }
      dyn_args.extend(args.into_iter().map(arg_value));
      let ret: Dynamic = call_deferred_body(&engine, &ast, &test, dyn_args)
        .or_else(|e| contain(&format!("conditional {cs_name}"), e, Dynamic::FALSE))?;
      Ok(ret.as_bool().unwrap_or(false))
    })
  });
  def_conditional(cs, paramlist, closure, options)
}

/// An argument as Perl hands it to a body: a token argument as `Tokens`/`Token`, a keyval set as `KeyVals`, a
/// Number, Dimension, Glue or MuGlue its typed handle, an omitted optional as `()`.
pub(super) fn arg_value(arg: ArgWrap) -> Dynamic {
  match arg {
    ArgWrap::Tokens(tokens) => Dynamic::from(tokens),
    ArgWrap::Token(token) => Dynamic::from(token),
    ArgWrap::KV(kv) => Dynamic::from(*kv),
    ArgWrap::None => Dynamic::UNIT,
    ArgWrap::Number(n) => Dynamic::from(n),
    ArgWrap::Dimension(d) => Dynamic::from(d),
    ArgWrap::Glue(g) => Dynamic::from(g),
    ArgWrap::MuGlue(g) => Dynamic::from(g),
    other => arg_to_dynamic(other),
  }
}

/// Whether `body` takes Perl's arguments, a leading handle (`$_[0]`) then the `nargs` arguments: it declares none
/// (Perl's plain `sub {…}`) or more than `nargs`. One declaring 1..=nargs is the old form, read as the arguments
/// alone; a Perl-form body names every argument (`|gullet, _x|`), as the old form cannot be told apart statically.
pub(super) fn declares_lead(ast: &Rc<AST>, body: &FnPtr, nargs: usize) -> bool {
  nargs == 0
    || closure_arity(ast, body.fn_name()).is_none_or(|params| {
      let params = params.saturating_sub(body.curry().len());
      params == 0 || params > nargs
    })
}

/// A macro or primitive body's arguments as Perl passes them (Expandable.pm:74, Primitive.pm:78): `lead` (the gullet
/// or stomach handle), then each argument's value. A body declaring no lead is the old form, given TeX strings and
/// Warned `deprecated` (`what`) once per binding load.
fn perl_body_args(
  ast: &Rc<AST>,
  body: &FnPtr,
  lead: Dynamic,
  args: Vec<ArgWrap>,
  what: &'static str,
) -> Vec<Dynamic> {
  if declares_lead(ast, body, args.len()) {
    std::iter::once(lead)
      .chain(args.into_iter().map(arg_value))
      .collect()
  } else {
    warn_deprecated_in(ast, what);
    args.into_iter().map(arg_to_dynamic).collect()
  }
}

/// Install one `DefColumnType` registration: `"<char><params>"` →
/// `\NC@rewrite@<char>` expandable whose body trampolines into Rhai (mirrors
/// the `DefColumnType!` macro's lowering).
pub(super) fn wire_columntype(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  proto: &str,
  body: FnPtr,
) -> Result<()> {
  let mut chars = proto.chars();
  let Some(first_c) = chars.next() else {
    return Err(Error::from(
      "DefColumnType: expected a column-specifier character",
    ));
  };
  let rest: String = chars.collect::<String>().trim_start().to_string();
  let cs = latexml_core::T_CS!(latexml_core::s!("\\NC@rewrite@{first_c}"));
  let paramlist = if rest.is_empty() {
    None
  } else {
    latexml_core::common::def_parser::parse_parameters(&rest, &cs, true)?
  };
  let cs_name = cs.to_string();
  let engine = engine.clone();
  let ast = ast.clone();
  let closure: ExpansionClosure = Rc::new(move |args: Vec<ArgWrap>| -> Result<Tokens> {
    let dyn_args = perl_body_args(
      &ast,
      &body,
      Dynamic::from(GulletHandle),
      args,
      "DefColumnType |args|",
    );
    let ret: Dynamic = call_deferred_body(&engine, &ast, &body, dyn_args)
      .or_else(|e| contain(&format!("column type {cs_name}"), e, Dynamic::UNIT))?;
    Ok(dynamic_to_tokens(ret))
  });
  def_macro(cs, paramlist, ExpansionBody::Closure(closure), None)?;
  Ok(())
}

/// Map a Rhai option bag onto `MathPrimitiveOptions` — the full `DefMath!` set:
/// scalars PLUS the `beforeDigest`/`afterDigest` closures (a `MathPrimitive` runs
/// only the digest pair; its construct fields are never executed). Wired through
/// the same trampolines as the other front-ends, so the Rhai and compile-time
/// surfaces match. The keys are checked against Perl's `$math_options`.
pub(super) fn math_options_from_map(
  proto: &str,
  opts: Map,
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
) -> Result<MathPrimitiveOptions> {
  let mut o = MathPrimitiveOptions::default();
  let operation = format!("DefMath ({proto})");
  for (key, val) in checked_opts(&operation, MATH_OPTIONS, &[], opts)? {
    let s = || dynamic_to_string(val.clone());
    let b = || dynamic_to_bool(&val);
    match key.as_str() {
      "name" => o.name = Some(s()),
      "meaning" => o.meaning = Some(s()),
      "omcd" => o.omcd = Some(s()),
      "role" => o.role = Some(s()),
      "operator_role" => o.operator_role = Some(s()),
      "mathstyle" => o.mathstyle = Some(s()),
      "scriptpos" => o.scriptpos = Some(s()),
      "decl_id" => o.decl_id = Some(s()),
      "alias" => o.alias = Some(s()),
      "scope" => o.scope = scope_of(&s()),
      "operator_scriptpos" => o.operator_scriptpos = val.as_int().ok().map(|i| i as usize),
      "font" => match val.clone().try_cast::<Map>() {
        Some(map) => o.font = Some(FontDirective::Asset(Rc::new(font_from_rhai_map(map)))),
        None => unsupported_option(&operation, "font as a string"),
      },
      "reversion" => match val.clone().try_cast::<FnPtr>() {
        Some(fp) => {
          o.reversion = Some(Reversion::Closure(reversion_trampoline(
            fp,
            engine.clone(),
            ast.clone(),
          )))
        },
        None => o.reversion = Some(Reversion::Tokens(dynamic_to_tokens(val.clone()))),
      },
      "sizer" => match val.clone().try_cast::<FnPtr>() {
        Some(fp) => o.sizer = Some(sizer_trampoline(fp, engine.clone(), ast.clone())),
        None => unsupported_option(&operation, "sizer as a string"),
      },
      "revert_as" => o.revert_as = Some(std::borrow::Cow::Owned(s())),
      "reorder" => o.reorder = b(),
      "dual" => o.dual = b(),
      "nogroup" => o.nogroup = b(),
      "stretchy" => o.stretchy = val.as_bool().ok(),
      "operator_stretchy" => o.operator_stretchy = val.as_bool().ok(),
      "protected" => o.protected = b(),
      "robust" => o.robust = b(),
      "locked" => o.locked = b(),
      "hide_content_reversion" => o.hide_content_reversion = b(),
      "lpadding" => o.lpadding = val.as_int().ok().map(|i| i as usize),
      "rpadding" => o.rpadding = val.as_int().ok().map(|i| i as usize),
      "beforeDigest" => {
        for fp in hooks_of(val.clone()).filter_map(|v| v.try_cast::<FnPtr>()) {
          o.before_digest.push(before_digest_trampoline(
            fp,
            engine.clone(),
            ast.clone(),
            "beforeDigest",
          ));
        }
      },
      // `afterDigest` is no simple-token option, so this DefMath is a Constructor (Package.pm:1603-1607,1711) and
      // its hook takes Perl's `($stomach, $whatsit)` (Constructor.pm:114).
      "afterDigest" => {
        for fp in hooks_of(val.clone()).filter_map(|v| v.try_cast::<FnPtr>()) {
          o.after_digest.push(after_digest_trampoline(
            fp,
            engine.clone(),
            ast.clone(),
            "afterDigest",
          ));
        }
      },
      _ => {},
    }
  }
  Ok(o)
}

/// Install a `DeclareOption` registration. Mirrors the `DeclareOption!` macro
/// (`setup_binding_language.rs`): record the option name in `@declaredoptions`
/// and define a `\ds@<opt>` primitive whose body runs when the option fires;
/// no body (`DeclareOption("opt", ())`, Perl's undef `$code`) defines it as a no-op.
pub(super) fn wire_option(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  opt: &str,
  body: Option<FnPtr>,
) -> Result<()> {
  // Perl Package.pm:2421-2426 `DefPrimitiveI('\ds@' . $option, undef, $code)`: the name whole, never a prototype, so
  // `some-option` is not read as `\ds@some` with a parameter `-option` (#944); an empty name is `\default@ds`.
  let cs = declare_option_cs(opt)?;
  wire_primitive_i(engine, ast, cs, None, body, PrimitiveOptions::default())
}

/// `DeclareOption('opt', '\tex...')` — string-body form. Mirrors the
/// `DeclareOption!($option, $tex:literal)` macro arm: push the name onto
/// `@declaredoptions` and define `\ds@<opt>` (`\default@ds` for an empty name)
/// as a plain token-expansion macro (NOT a Rhai closure).
pub(super) fn wire_option_string(opt: &str, body: &str) -> Result<()> {
  // Perl's `DeclareOption` hands a string to `DefMacroI` (Package.pm:2427-2428): packed, unchecked.
  def_macro(
    declare_option_cs(opt)?,
    None,
    string_expansion(body)?,
    Some(string_expansion_options(ExpandableOptions::default())),
  )?;
  Ok(())
}

/// Map a Rhai option bag onto an `InputDefinitionOptions` (the `InputDefinitions`
/// side-effect call — raw-load a `.sty`/`.cls`, mirroring Perl's `type=>`,
/// `noltxml=>`, `withoptions=>`, `handleoptions=>`, `reloadable=>`). Starts from
/// `InputDefinitionOptions::default()` (so `at_letter` stays `true`).
pub(super) fn input_def_options_from_map(
  opts: Map,
) -> latexml_core::binding::content::InputDefinitionOptions {
  use std::borrow::Cow;

  use latexml_core::binding::content::InputDefinitionOptions;
  let mut o = InputDefinitionOptions::default();
  for (key, val) in opts {
    match key.as_str() {
      "type" | "extension" => o.extension = Some(Cow::Owned(dynamic_to_string(val))),
      "noltxml" => o.noltxml = dynamic_to_bool(&val),
      "notex" => o.notex = dynamic_to_bool(&val),
      "noerror" => o.noerror = dynamic_to_bool(&val),
      "handleoptions" => o.handleoptions = dynamic_to_bool(&val),
      "as_class" => o.as_class = dynamic_to_bool(&val),
      "reloadable" => o.reloadable = dynamic_to_bool(&val),
      "raw" => o.raw = dynamic_to_bool(&val),
      "at_letter" => o.at_letter = dynamic_to_bool(&val),
      "searchpaths_only" => o.searchpaths_only = dynamic_to_bool(&val),
      // Perl `withoptions => 1` = "forward the caller's options"; we model the
      // boolean form by enabling option pass-through with an (initially empty)
      // list — the engine fills it from the current `opt@…` mapping.
      "withoptions" if dynamic_to_bool(&val) => o.withoptions = Some(Vec::new()),
      _ => {},
    }
  }
  o
}

/// `DefKeyVal(keyset, key, vtype, default, #{prefix, kind, macroprefix,
/// choices})` — the option-bag form (xkeyval-style keys with a prefix and a
/// kind). The 3-/4-arg forms (plain `KV`-prefixed keys) are registered inline in
/// `engine.rs`; this covers the richer xkeyval declarations (`myxkeyval`'s
/// `prefix`/`kind`/`choices`). An empty `default` maps to Perl `undef`.
/// `mismatch` (a warning closure) is intentionally unsupported — the fixtures
/// that set it never exercise it, matching the prior compiled binding.
pub(super) fn keyval_define_from_map(
  keyset: &str,
  key: &str,
  vtype: &str,
  default: &str,
  opts: Map,
) -> Result<()> {
  use latexml_core::keyval::{self, KeyvalConfig};
  let mut prefix = String::from("KV");
  let mut kind: Option<String> = None;
  let mut macroprefix: Option<String> = None;
  // `choices` requires `Vec<&'static str>`; key definitions persist for the
  // program lifetime, so leaking the split entries is acceptable (mirrors the
  // prior `xkvview_sty`/`myxkeyval_sty` compiled bindings).
  let mut choices: Vec<&'static str> = Vec::new();
  for (k, v) in opts {
    match k.as_str() {
      "prefix" => prefix = dynamic_to_string(v),
      "kind" => kind = Some(dynamic_to_string(v)),
      "macroprefix" => macroprefix = Some(dynamic_to_string(v)),
      "choices" => {
        if let Some(arr) = v.try_cast::<rhai::Array>() {
          choices = arr
            .into_iter()
            .map(|d| &*Box::leak(dynamic_to_string(d).into_boxed_str()))
            .collect();
        }
      },
      _ => {},
    }
  }
  keyval::define(KeyvalConfig {
    prefix: &prefix,
    keyset,
    key,
    vtype,
    default: if default.is_empty() {
      None
    } else {
      Some(default)
    },
    kind: kind.as_deref(),
    macroprefix: macroprefix.as_deref(),
    choices,
    ..KeyvalConfig::default()
  })
}

/// Install a string-template `DefConstructor` as a native constructor. The
/// template is parsed into the shared `ReplacementOp` AST once and interpreted by
/// the core runtime — no Rhai involved per invocation, so this path is fast.
pub(super) fn wire_constructor_template(proto: &str, template: String) -> Result<()> {
  ConstructorBuilder::new(proto)?
    .replacement(template_replacement(&template)?)
    .install()
}

/// Build a closure-form `reversion` trampoline: the body is Perl's `($whatsit, @args)` (Whatsit.pm:121), the whatsit
/// read-only and each arg its TeX-source string; it returns the reversion (TeX source, a `Token` or `Tokens`). A body
/// declaring no whatsit ([`declares_lead`]) is the old form, given the arguments alone, Warned `deprecated`.
pub(super) fn reversion_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
) -> latexml_core::definition::DigestedReversionClosure {
  Rc::new(
    move |w: &Whatsit, args: &Vec<Option<Digested>>| -> Result<Tokens> {
      // RAII pop on every exit incl. panic (review M1). Whatsit is READ-ONLY here.
      let _whatsit_guard = WhatsitCtxGuard::new((w as *const Whatsit as *mut Whatsit, false));
      let _reverting_guard = RevertingGuard::new(w as *const Whatsit as usize);
      let lead = if declares_lead(&ast, &fp, args.len()) {
        Some(Dynamic::from(WhatsitProxy))
      } else {
        warn_deprecated_in(&ast, "reversion |args|");
        None
      };
      let dyn_args: Vec<Dynamic> = lead
        .into_iter()
        .chain(args.iter().map(|a| match a {
          Some(d) => Dynamic::from(d.untex().unwrap_or_default()),
          None => Dynamic::UNIT,
        }))
        .collect();
      let ret = call_deferred_body(&engine, &ast, &fp, dyn_args)
        .or_else(|e| contain("reversion", e, Dynamic::UNIT))?;
      Ok(dynamic_to_tokens(ret))
    },
  )
}

/// Build a `sizer` trampoline: the body receives the read-only whatsit (Perl's `&$sizer($whatsit)`, Whatsit.pm:249)
/// and returns "w;h;d" dimension specs (e.g. "10pt;8pt;2pt").
pub(super) fn sizer_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
) -> latexml_core::definition::SizingClosure {
  Rc::new(
    move |w: &Whatsit| -> Result<(Dimension, Dimension, Dimension)> {
      // RAII pop on every exit incl. panic (review M1). Whatsit is READ-ONLY here.
      let _whatsit_guard = WhatsitCtxGuard::new((w as *const Whatsit as *mut Whatsit, false));
      let ret = call_deferred_body(&engine, &ast, &fp, (Dynamic::from(WhatsitProxy),))
        .or_else(|e| contain("sizer", e, Dynamic::UNIT))?;
      let spec = dynamic_to_string(ret);
      let mut parts = spec.split(';');
      let mut next_dim = || -> Result<Dimension> {
        Ok(Dimension::new_f64(Dimension::spec_to_f64(
          parts.next().unwrap_or("0pt").trim(),
        )?))
      };
      Ok((next_dim()?, next_dim()?, next_dim()?))
    },
  )
}

/// The `DefAccent!` lowering: register the combiner mapping and the protected
/// `\<accent>` macro expanding to `\lx@applyaccent`.
pub(super) fn def_accent_impl(
  accent: &str,
  combining: &str,
  standalone: &str,
  below: bool,
) -> Result<()> {
  use latexml_core::parameter::{Parameter, Parameters};
  let comb_char = combining
    .chars()
    .next()
    .ok_or_else(|| Error::from("DefAccent: empty combining char"))?;
  let map = if below {
    "accent_combiner_below"
  } else {
    "accent_combiner_above"
  };
  latexml_core::state::assign_mapping(map, standalone, Some(combining.to_string()));
  let plain_param = Some(Parameters::new(vec![
    Parameter {
      name: pin!("Plain"),
      spec: pin!("{}"),
      ..Parameter::default()
    }
    .init()?,
  ]));
  def_macro(
    latexml_core::T_CS!(accent),
    plain_param,
    ExpansionBody::Tokens(latexml_core::Tokens!(
      latexml_core::T_CS!("\\lx@applyaccent"),
      latexml_core::T_OTHER!(accent),
      latexml_core::T_OTHER!(comb_char.to_string()),
      latexml_core::T_OTHER!(standalone),
      latexml_core::T_BEGIN!(),
      latexml_core::T_ARG!(1),
      latexml_core::T_END!()
    )),
    Some(ExpandableOptions {
      protected: true,
      ..ExpandableOptions::default()
    }),
  )?;
  Ok(())
}

/// The `DefMathLigature!` data-form lowering: walk `ntomatch` preceding
/// `ltx:XMTok` siblings matching the pattern (reversed), then rewrite to
/// `replacement` with the given role/name/meaning attributes.
pub(super) fn def_math_ligature_impl(pattern: &str, replacement: &str, opts: Map) {
  use latexml_core::ligature::{Ligature, MathLigatureOptions};
  let mut attr = MathLigatureOptions::default();
  for (key, val) in opts {
    let v = dynamic_to_string(val);
    match key.as_str() {
      "role" => attr.role = Some(v),
      "name" => attr.name = Some(v),
      "meaning" => attr.meaning = Some(v),
      _ => {},
    }
  }
  let chars: Vec<char> = pattern.chars().rev().collect();
  let ntomatch = chars.len();
  let replacement = replacement.to_string();
  let matcher: Option<latexml_core::ligature::LigatureMatcher> = Some(Rc::new(
    move |_document: &mut Document, node_opt: &mut libxml::tree::Node| {
      let mut node: libxml::tree::Node;
      let mut node_mut = node_opt;
      for c in chars.iter() {
        if latexml_core::common::model::with_node_qname(node_mut, |qname| qname != "ltx:XMTok")
          || node_mut.get_content() != c.to_string()
        {
          return Ok(None);
        }
        match node_mut.get_prev_sibling() {
          Some(sibling) => {
            node = sibling;
            node_mut = &mut node;
          },
          _ => {
            return Ok(None);
          },
        }
      }
      if ntomatch > 0 {
        Ok(Some((ntomatch, replacement.clone(), attr.clone())))
      } else {
        Ok(None)
      }
    },
  ));
  latexml_core::state::unshift_value("MATH_LIGATURES", vec![Ligature {
    id: latexml_core::state::generate_ligature_id(),
    matcher,
    code: None,
    font_test: None,
    regex: None,
  }]);
}

/// Parse a rewrite option bag into the FULL `RewriteOptions` superset — the
/// single source shared by the data form (`def_rewrite_impl`) and the
/// replace-closure form (`wire_rewrite_replace`), so the two cannot drift on
/// which keys they honor. (Review M3: the data form silently dropped
/// `select_count` and the replace form silently dropped `attributes`; each
/// `_ => {}`-ignored the other's key.) The replace form just sets its closure
/// and a `select_count` default afterward.
fn parse_rewrite_options(kind: &str, opts: Map) -> latexml_core::rewrite::RewriteOptions {
  use latexml_core::rewrite::RewriteOptions;
  let mut o = RewriteOptions {
    is_math: kind == "math",
    ..RewriteOptions::default()
  };
  for (key, val) in opts {
    match key.as_str() {
      "label" => o.label = Some(dynamic_to_string(val)),
      "xpath" => o.xpath = Some(dynamic_to_string(val)),
      "select" => o.select = Some(dynamic_to_string(val)),
      "select_count" => o.select_count = val.as_int().ok().map(|i| i as usize),
      "attributes" => {
        if val.is_map() {
          let mut m = rustc_hash::FxHashMap::default();
          for (k, v) in val.cast::<Map>() {
            m.insert(k.to_string(), dynamic_to_string(v));
          }
          o.attributes_map = Some(m);
        } else {
          o.attributes = Some(dynamic_to_string(val));
        }
      },
      "regexp" => o.regexp = Some(dynamic_to_string(val)),
      "match" => o.on_match = Some(dynamic_to_tokens(val)),
      // A rewrite's scope is a Perl scope pattern (`label:…`, `id:…`, or one Perl reports as
      // unrecognized), never an assignment scope: `scope_of` kept only `local`/`global` and
      // dropped `label:…`, so the rule applied document-wide (57as review).
      "scope" => o.scope = Some(Scope::Named(arena::pin(dynamic_to_string(val)))),
      _ => {},
    }
  }
  o
}

/// The `DefRewrite!`/`DefMathRewrite!` data-form lowering: build
/// `RewriteOptions` from the option bag and push the rule.
pub(super) fn def_rewrite_impl(kind: &str, opts: Map) -> Result<()> {
  let o = parse_rewrite_options(kind, opts);
  latexml_core::state::push_value(
    "DOCUMENT_REWRITE_RULES",
    latexml_core::rewrite::Rewrite::new(kind, o),
  )?;
  Ok(())
}

/// `DefRewrite(opts, |nodes| …)` — the `replace` closure form. NB the core
/// Replace clause DETACHES the matched nodes and splices in whatever the
/// closure inserts (replace-by-reinsertion, Perl Rewrite.pm L122): the Rhai
/// body receives the detached nodes as proxies; document-insertion context
/// for the body is the pending follow-up (e2e lands with it).
pub(super) fn wire_rewrite_replace(
  kind: &str,
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  opts: Map,
  replace: FnPtr,
) -> Result<()> {
  use latexml_core::rewrite::Rewrite;
  // Same superset parser as the data form (review M3) — so the replace form now
  // honors `attributes` too, and neither form silently drops the other's key.
  let mut o = parse_rewrite_options(kind, opts);
  // The Replace clause consumes `select_count` matched nodes (native
  // replace-rewrites always set it); default to 1 when the bag didn't.
  o.select_count.get_or_insert(1);
  let engine = engine.clone();
  let ast = ast.clone();
  // The core Replace clause positions the document at the splice parent before
  // calling us; publish it so the body's `document.*` proxy inserts land there.
  // The props map carries a default text font — at finalization there is no
  // box_to_absorb for absorb_string to fall back on. Held by an `Rc` MOVED into
  // the replace closure (NOT `Box::leak`ed): the map lives exactly as long as
  // the rule and is freed when the rule is dropped — `load_script` runs per
  // conversion, so the old leak grew one map per replace-rule PER PAPER in a
  // long-lived worker (review M2). `CtorCtx.props` is `*const`, and the captured
  // `Rc` keeps the target alive for the whole call.
  let rewrite_props: Rc<SymHashMap<Stored>> = {
    let mut m = SymHashMap::default();
    m.insert(
      "font",
      Stored::Font(Rc::new(latexml_core::common::font::Font::text_default())),
    );
    Rc::new(m)
  };
  o.replace = Some(Rc::new(
    move |document: &mut Document, nodes: Vec<&mut libxml::tree::Node>| -> Result<()> {
      let arr: rhai::Array = nodes
        .into_iter()
        .map(|n| Dynamic::from(NodeProxy::borrowed(n.clone())))
        .collect();
      // RAII pop on every exit incl. panic (review M1).
      let _ctx_guard = CtorCtxGuard::new(CtorCtx {
        document,
        props: Rc::as_ptr(&rewrite_props),
      });
      let _: Dynamic = call_deferred_body(&engine, &ast, &replace, (Dynamic::from(DocProxy), arr))
        .or_else(|e| contain("rewrite replace", e, Dynamic::UNIT))?;
      Ok(())
    },
  ));
  latexml_core::state::push_value("DOCUMENT_REWRITE_RULES", Rewrite::new(kind, o))?;
  Ok(())
}

/// Closure-form `DefMathLigature` (`matcher => sub[document,node]`): the Rhai
/// body receives a read-only `Node` proxy; UNIT means no match, a map
/// `#{ n, replacement, role?, name?, meaning? }` reports one.
pub(super) fn wire_math_ligature_matcher(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  matcher: FnPtr,
) -> Result<()> {
  use latexml_core::ligature::{Ligature, MathLigatureOptions};
  let engine = engine.clone();
  let ast = ast.clone();
  let rust_matcher: latexml_core::ligature::LigatureMatcher = Rc::new(
    move |_document: &mut Document, node: &mut libxml::tree::Node| {
      let ret: Dynamic = call_deferred_body(
        &engine,
        &ast,
        &matcher,
        (Dynamic::from(NodeProxy::borrowed(node.clone())),),
      )
      .or_else(|e| contain("math-ligature matcher", e, Dynamic::UNIT))?;
      if !ret.is_map() {
        return Ok(None);
      }
      let m = ret.cast::<Map>();
      let n = m.get("n").and_then(|v| v.as_int().ok()).unwrap_or(0) as usize;
      let replacement = m
        .get("replacement")
        .map(|v| dynamic_to_string(v.clone()))
        .unwrap_or_default();
      if n == 0 {
        return Ok(None);
      }
      let attr = MathLigatureOptions {
        role:    m.get("role").map(|v| dynamic_to_string(v.clone())),
        name:    m.get("name").map(|v| dynamic_to_string(v.clone())),
        meaning: m.get("meaning").map(|v| dynamic_to_string(v.clone())),
      };
      Ok(Some((n, replacement, attr)))
    },
  );
  latexml_core::ligature::note_script_ligature();
  latexml_core::state::unshift_value("MATH_LIGATURES", vec![Ligature {
    id:        latexml_core::state::generate_ligature_id(),
    matcher:   Some(rust_matcher),
    code:      None,
    font_test: None,
    regex:     None,
  }]);
  Ok(())
}

/// A `Tag` `afterOpen`/`afterClose` hook (Package.pm:2005-2030): Perl calls it with `($document, $node, $box)`;
/// the Rhai closure receives the document and the node (and the box's digested handle, when it declares it).
pub(super) fn tag_trampoline(
  fp: FnPtr,
  engine: Rc<Engine>,
  ast: Rc<AST>,
) -> TagConstructionClosure {
  Rc::new(
    move |document: &mut Document,
          node: &mut libxml::tree::Node,
          boxed: Option<&Digested>|
          -> Result<()> {
      let props = SymHashMap::default();
      let _ctx_guard = CtorCtxGuard::new(CtorCtx { document, props: &props });
      let args = (
        Dynamic::from(DocProxy),
        Dynamic::from(NodeProxy::borrowed(node.clone())),
        boxed.map_or(Dynamic::UNIT, |b| Dynamic::from(b.clone())),
      );
      let _: Dynamic = call_deferred_body(&engine, &ast, &fp, args)
        .or_else(|e| contain("Tag", e, Dynamic::UNIT))?;
      Ok(())
    },
  )
}

/// Install a `DefParameterType(name, reader, options)` (Package.pm:586-590): the reader is called as Perl's
/// `&$reader($gullet, @extra)` (Parameter.pm:88) and returns the value (Tokens, a Token, `()` for none); the options
/// are Perl's `$parameter_options` (`nargs` accepted and unread, as Parameter.pm never reads it).
pub(super) fn wire_parameter_type(
  engine: &Rc<Engine>,
  ast: &Rc<AST>,
  name: &str,
  reader: FnPtr,
  opts: Map,
) -> Result<()> {
  let operation = format!("DefParameterType {name}");
  let opts = checked_opts(
    &operation,
    latexml_core::binding::def::options::PARAMETER_OPTIONS,
    &[],
    opts,
  )?;
  let (engine, ast) = (engine.clone(), ast.clone());
  let what = format!("parameter type {name}");
  let read_engine = engine.clone();
  let read_ast = ast.clone();
  let mut param = latexml_core::parameter::Parameter {
    name: arena::pin(name),
    reader: Rc::new(move |_inner, extra: &[Tokens]| {
      let args: Vec<Dynamic> = std::iter::once(Dynamic::from(GulletHandle))
        .chain(extra.iter().cloned().map(Dynamic::from))
        .collect();
      match call_deferred_body(&read_engine, &read_ast, &reader, args) {
        Ok(value) => Ok(dynamic_to_arg(value)),
        Err(e) => contain(&what, e, ArgWrap::None),
      }
    }),
    ..latexml_core::parameter::Parameter::default()
  };
  for (key, val) in opts {
    match key.as_str() {
      "optional" => param.optional = dynamic_to_bool(&val),
      "novalue" => param.novalue = dynamic_to_bool(&val),
      // Perl's `semiverbatim => [chars]`, or a true value for none extra.
      "semiverbatim" => {
        param.semiverbatim = if val.is_array() {
          Some(string_chars(val))
        } else {
          dynamic_to_bool(&val).then(Vec::new)
        }
      },
      "undigested" if dynamic_to_bool(&val) => {
        param.predigest = Some(Rc::new(|arg: ArgWrap, _extra: &[Tokens]| {
          Ok(arg.undigested())
        }));
      },
      // Perl's `&$reversion($value, @extra)`: the value as Tokens, each extra as Tokens.
      "reversion" => match val.try_cast::<FnPtr>() {
        Some(fp) => {
          let (engine, ast) = (engine.clone(), ast.clone());
          let what = format!("{operation} reversion");
          param.reversion = Some(Rc::new(
            move |value: Vec<Token>, _inner, extra: &[Tokens]| {
              let args: Vec<Dynamic> = std::iter::once(Dynamic::from(Tokens::new(value)))
                .chain(extra.iter().cloned().map(Dynamic::from))
                .collect();
              match call_deferred_body(&engine, &ast, &fp, args) {
                Ok(ret) => Ok(dynamic_to_tokens(ret)),
                Err(e) => contain(&what, e, Tokens::default()),
              }
            },
          ));
        },
        None => unsupported_option(&operation, "reversion as tokens"),
      },
      "beforeDigest" => {
        for fp in hooks_of(val).filter_map(|v| v.try_cast::<FnPtr>()) {
          let (engine, ast) = (engine.clone(), ast.clone());
          param.before_digest.push(Rc::new(move || {
            run_parameter_hook(&engine, &ast, &fp, "beforeDigest")
          }));
        }
      },
      "afterDigest" => {
        for fp in hooks_of(val).filter_map(|v| v.try_cast::<FnPtr>()) {
          let (engine, ast) = (engine.clone(), ast.clone());
          param.after_digest.push(Rc::new(move |_w: &mut Whatsit| {
            run_parameter_hook(&engine, &ast, &fp, "afterDigest")
          }));
        }
      },
      _ => {},
    }
  }
  latexml_core::state::assign_mapping(
    "PARAMETER_TYPES",
    name,
    Some(Stored::Parameter(Rc::new(param))),
  );
  Ok(())
}

/// A reader's returned value as an argument: Tokens, a Token, a keyval set or a value handle as itself, `()` as none
/// (Perl undef), TeX source TokenizeInternal'd.
pub(super) fn dynamic_to_arg(value: Dynamic) -> ArgWrap {
  if value.is_unit() {
    ArgWrap::None
  } else if let Some(token) = value.clone().try_cast::<Token>() {
    ArgWrap::Token(token)
  } else if let Some(kv) = value.clone().try_cast::<latexml_core::keyvals::KeyVals>() {
    ArgWrap::KV(Box::new(kv))
  } else if let Some(n) = value.clone().try_cast::<Number>() {
    ArgWrap::Number(n)
  } else if let Some(d) = value.clone().try_cast::<Dimension>() {
    ArgWrap::Dimension(d)
  } else if let Some(g) = value.clone().try_cast::<latexml_core::common::glue::Glue>() {
    ArgWrap::Glue(g)
  } else if let Some(g) = value
    .clone()
    .try_cast::<latexml_core::common::muglue::MuGlue>()
  {
    ArgWrap::MuGlue(g)
  } else {
    ArgWrap::Tokens(dynamic_to_tokens(value))
  }
}

/// The chars of an array of 1-char strings (Perl's `semiverbatim` list).
fn string_chars(val: Dynamic) -> Vec<char> {
  val
    .cast::<rhai::Array>()
    .into_iter()
    .filter_map(|c| dynamic_to_string(c).chars().next())
    .collect()
}
