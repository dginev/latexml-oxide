use std::{borrow::Cow, rc::Rc, sync::LazyLock};

use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

// use crate::common::error::*;
use crate::binding::content::{merge_font, merge_font_ref};
use crate::{
  BoxOps, Digested,
  binding::{counter::dialect::step_counter, def::traits::IntoDigestedResult},
  common::{
    arena,
    arena::SymHashMap,
    def_parser::parse_parameters,
    error::*,
    font::{Font, accent},
    number::Number,
    numeric_ops::NumericOps,
    object::Object,
  },
  definition::{
    BeforeDigestClosure, ConditionalClosure, ConstructionClosure, DeclaredMode, Definition,
    DigestionClosure, ExpansionBody, FontDirective, PrimitiveBody, ReplacementClosure, Reversion,
    SizingClosure,
    argument::ArgWrap,
    conditional::{Conditional, ConditionalOptions, ConditionalType},
    constructor::{Constructor, ConstructorOptions, TexGroup},
    expandable::{Expandable, ExpandableOptions, robust_expansion, robust_inner_name},
    math_primitive::{MathPrimitive, MathPrimitiveOptions},
    primitive::{Primitive, PrimitiveOptions},
    register::{
      Register, RegisterGetterClosure, RegisterSetterClosure, RegisterType, RegisterValue,
    },
  },
  document::Document,
  gullet, mouth,
  parameter::{Parameter, Parameters},
  pin,
  state::*,
  stomach::*,
  tbox::Tbox,
  token::*,
  tokens::{TeXString, Tokens},
  whatsit::Whatsit,
};

const MATH_CONSTRUCTOR_ATTRIBUTES: &[&str] = &[
  "name",
  "meaning",
  "omcd",
  "decl_id",
  "mathstyle",
  "lpadding",
  "rpadding",
];

/// regex for the prefix of a conditional command sequence
pub static CONDITIONAL_CS_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^\\(?:if(.*)|unless)$").unwrap());
/// regex for the prefix of a protocol (such as literal:)
pub static LEADING_PROTOCOL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\w+:").unwrap());
/// regex for a trailing slash (trivial, but aids replacement of said slash)
pub static TRAILING_SLASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/$").unwrap());
/// regex for one-or-more spaces
pub static SPACES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
/// regex for ${}^{label}$
pub static DIRTY_ID_IDIOM_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\$\{\}\^\{(?P<label>[^\}]*)\}\$").unwrap());
/// regex for characters not expected in a usual id attribute
pub static NON_ID_CHARSET_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"[^\w_\-.]+").unwrap());
/// regex for a strange noisy TeX `\\~{}`
pub static TILDE_NOISE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\~\{\}").unwrap());
/// regex for a TeX argument specifier or any command sequence
pub static HAS_ARG_OR_CS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#\d|\\.").unwrap());
/// regex for the usual argument placeholders `#1`-`#9`
pub static ARG_HOLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#(\d)").unwrap());

/// Is defined in the `LaTeX`-y sense of also not being let to \relax.
pub fn is_defined(name: &str) -> bool {
  let cs = T_CS!(name);
  is_defined_token(&cs)
}

/// Token variant of `is_defined`. Defined in the LaTeX-y sense of also not being let to \relax.
pub fn is_defined_token(cs: &Token) -> bool {
  match lookup_meaning(cs) {
    Some(store) => match store {
      Stored::Token(_) => true,
      Stored::Expandable(ref m) => m.get_cs_name() != "\\relax",
      Stored::Primitive(ref m) => m.get_cs_name() != "\\relax",
      Stored::Constructor(ref m) => m.get_cs_name() != "\\relax",
      Stored::Register(ref m) => m.get_cs_name() != "\\relax",
      Stored::Conditional(ref m) => m.get_cs_name() != "\\relax",
      Stored::MathPrimitive(ref m) => m.get_cs_name() != "\\relax",
      _ => true, // other stored values are considered defined
    },
    _ => false,
  }
}

/// Check if the `token` is not yet defined, or let to `\relax`
pub fn is_definable(token: &Token) -> bool { definable(token, lookup_bool("2.09_COMPATIBILITY")) }

/// [`is_definable`] without Perl's 2.09 compatibility bypass (Base_Utility.pool.ltxml:38-39), which Perl's
/// `\newenvironment` never reaches: it asks `IsDefined` (latex_constructs.pool.ltxml:2793).
pub fn is_definable_without_compatibility(token: &Token) -> bool { definable(token, false) }

fn definable(token: &Token, compatibility: bool) -> bool {
  // Non-CS / non-ACTIVE tokens (letters, digits, punctuation, etc.) have
  // a trivial "self" meaning from `lookup_meaning` (= `Stored::Token(self)`).
  // That's not a real `\def`/`\let` definition — kernel `\@ifdefinable`
  // would treat them as not-yet-defined. Without this check, calls like
  // `\@ifdefinable{Z@L@\foo}{…}` (zref-base.sty:118) get our DefToken
  // reader's first-token-from-brace-group (the letter `Z`) and fail with
  // "Command \Z already defined" because letter Z's lookup_meaning is
  // non-None. Witness: arXiv:2504.18121 / 2504.17729 / 2504.17871 et al
  // (Task #23 zref-base \Z collision cluster).
  if !token.get_catcode().is_active_or_cs() {
    return true;
  }
  let meaning = lookup_meaning(token);
  token.with_str(|name| name != "\\relax" && !name.starts_with("\\end"))
    && (meaning.is_none()
      || (meaning == lookup_meaning(&TOKEN_RELAX))
      || compatibility
      || refused_stand_in(token))
}

/// The links a redefinition's loop is looked for through (`compatibility_redefinition_loops`).
const REDEFINITION_LOOP_STEPS: usize = 32;

/// Under 2.09 compatibility, whether `body` would make the defined `cs` expand into itself, walking heads statically
/// (`\let` copies included); returns the first link. OXIDIZED_DESIGN_DIVERGENCES #1319 (math0403365, physics0403131,
/// math0403213); Base_Utility.pool.ltxml:38-39.
pub fn compatibility_redefinition_loops(cs: &Token, body: &Tokens) -> Option<Token> {
  if !lookup_bool("2.09_COMPATIBILITY") || !cs.get_catcode().is_active_or_cs() {
    return None;
  }
  let (meaning, relax) = (lookup_meaning(cs), lookup_meaning(&TOKEN_RELAX));
  if meaning.is_none() || meaning == relax {
    return None;
  }
  // (a space or what means `\relax` — `\protect` as typeset — passes to the next token; a character's meaning is
  // itself, no macro, so the walk ends there)
  let head = |tokens: &[Token]| {
    tokens
      .iter()
      .find(|t| t.get_catcode() != Catcode::SPACE && lookup_meaning(t) != relax)
      .copied()
  };
  let first = head(body.unlist_ref())?;
  let mut link = first;
  for _ in 0..REDEFINITION_LOOP_STEPS {
    if link == *cs {
      return Some(first);
    }
    link = match lookup_meaning(&link) {
      Some(Stored::Expandable(m)) => match &m.expansion {
        Some(ExpansionBody::Tokens(tokens)) => head(tokens.unlist_ref())?,
        _ => return None,
      },
      _ => return None,
    };
  }
  None
}

/// A declarator that admits a definition by `is_definable` drops one that would loop under 2.09 compatibility
/// ([`compatibility_redefinition_loops`]), keeping the defined command, with a Warning: LaTeX's "Command … already
/// defined" is an error whose recovery, the kept command, is ours too. True when dropped.
pub fn drops_looping_redefinition(cs: &Token, body: &Tokens, declarator: &str) -> bool {
  let Some(via) = compatibility_redefinition_loops(cs, body) else {
    return false;
  };
  let message = format!(
    "Ignoring redefinition ({declarator}) of {cs}: through {via} it would expand into itself"
  );
  Warn!("ignore", cs, message);
  true
}

//======================================================================
// Defining Conditional Control Sequences.
//======================================================================
/// The `<name>` of a user conditional `\if<name>`, whose switches are `\<name>true` and `\<name>false` (Perl
/// Package.pm:1210-1219; latex.ltx:1338 `\@if` gobbles the name's first two characters): `(name, misnamed)`, `misnamed`
/// when the name does not start with `if`. `\unless` gives the empty name.
pub fn conditional_switch_name(custom: &str) -> (Option<String>, bool) {
  // First try strict `\if<name>` / `\unless` — preferred path.
  if let Some(captures) = CONDITIONAL_CS_RE.captures(custom) {
    let name = captures.get(1).map_or("", |m| m.as_str()).to_string();
    return (Some(name), false);
  }
  // Perl-loose fallback: `\<2chars><rest>` — capture rest as `name`, a `misdefined` Warn since prefix isn't `if`.
  let bytes = custom.as_bytes();
  if bytes.len() > 3 && bytes[0] == b'\\' {
    let rest = std::str::from_utf8(&bytes[3..]).ok().map(str::to_string);
    (rest, true)
  } else {
    (None, false)
  }
}

/// Define a conditional control sequence.
///
/// Its processing takes place in the Gullet.
/// The test is applied to the arguments (if any),
/// which determines which branch is executed.
/// If the test is undefined, the conditional is a "user defined" one;
/// Two additional primitives are defined \footrue and \foofalse;
/// the test is then determined by the most recently called of those.
///
/// If you supply a skipper instead of a test, it is also applied to the arguments
/// and should skip to the right place in the following \or, \else, \fi.
pub fn def_conditional(
  cs: Token,
  paramlist: Option<Parameters>,
  test: Option<ConditionalClosure>,
  options: ConditionalOptions,
) -> Result<()> {
  if provide_only_declines(&cs) {
    return Ok(());
  }
  let locked_key_opt = if let Some(true) = options.locked {
    Some(arena::with(cs.get_sym(), |cs_name| s!("{cs_name}:locked")))
  } else {
    None
  };
  if cs.with_str(|cs_name| matches!(cs_name, "\\fi" | "\\else" | "\\or" | "\\unless")) {
    install_definition(
      Conditional {
        origin: crate::definition::origin::current_origin(),
        cs,
        paramlist,
        test,
        conditional_type: cs.with_str(|cs_name| ConditionalType::from(cs_name)),
        skipper: options.skipper,
      },
      options.scope,
    )
  } else {
    // Perl Package.pm L1210-1219 — match `\<2chars><rest>` and warn (not
    // error) when prefix is not `if`, but still proceed with user-defined
    // conditional creation. Bug-for-bug compatible: e.g. `\newif\pgf@lib@svg@relative`
    // (PGF library naming) creates `\f@lib@svg@relativetrue` etc. with the
    // `pg` prefix consumed — package code that uses `\if\pgf@lib@svg@relative`
    // still works because the Let to `\iffalse` runs unconditionally.
    let (name_opt, warn_misnamed) = cs.with_str(conditional_switch_name);
    if warn_misnamed {
      let message = s!(
        "The conditional {} is being defined but doesn't start with \\if",
        cs
      );
      Warn!("misdefined", cs, message);
    }
    if let Some(name) = name_opt {
      // Perl Package.pm:1220 `(defined $name) && ($name ne 'case') &&
      // (!defined $test)`: an EMPTY name is defined too — `\newif\if西暦`
      // (jsarticle.cls:1927; the kanji is catcode OTHER in both engines, so
      // the DefToken argument is the bare `\if`) lets `\if` to `\iffalse`, a
      // well-formed conditional; rejecting the empty name installed a
      // test-less `Conditional` that errored on every later `\if`, and the
      // tikz→pgf→pgfkeys load that follows is `\if`-heavy (jsarticle + tikz:
      // 544 errors, Perl 28 — the pTeX residual).
      if name != "case" && test.is_none() {
        // user-defined conditional, like with \newif
        // Note: setting up these macros is compile-time expensive, maybe there is some way to
        // avoid...
        // Note: the double clones are technically correct Rust if annoying to write and read.
        //       first, we want to capture a cloned value of cs, to be able to keep using cs here.
        // second, each invocation of the conditional macro needs to create new tokens to
        // return,       hence a clone is required on each call.
        def_macro(
          T_CS!(s!("\\{}true", name)),
          None,
          Tokens!(T_CS!("\\let"), cs, T_CS!("\\iftrue")),
          None,
        )?;
        def_macro(
          T_CS!(s!("\\{}false", name)),
          None,
          Tokens!(T_CS!("\\let"), cs, T_CS!("\\iffalse")),
          None,
        )?;
        let_i(&cs, &T_CS!("\\iffalse"), None);
      } else {
        //  For \ifcase, the parameter list better be a single Number !!
        install_definition(
          Conditional {
            origin: crate::definition::origin::current_origin(),
            cs,
            paramlist,
            test,
            conditional_type: ConditionalType::If,
            skipper: options.skipper,
          },
          options.scope,
        );
      }
    } else {
      let message = s!(
        "The conditional {} is being defined but doesn't start with \\if",
        cs
      );
      Error!("misdefined", cs, message);
    }
  }

  if let Some(locked_key) = locked_key_opt {
    assign_value(&locked_key, true, Some(Scope::Global));
  }
  Ok(())
}

/// Defines the macro expansion for a command sequence.
///
/// A macro control sequence that reads parameters
/// as specified by `paramlist` and is expanded during macro expansion time in the `Gullet`.
/// See `ExpansionBody` for the possible kinds of `expansion` material.
pub fn def_macro<T: Into<Option<ExpansionBody>>>(
  cs: Token,
  paramlist: Option<Parameters>,
  expansion: T,
  options_opt: Option<ExpandableOptions>,
) -> Result<()> {
  let mut options = options_opt.unwrap_or_default();
  if !options.extends && provide_only_declines(&cs) {
    return Ok(());
  }
  let expansion_opt: Option<ExpansionBody> = expansion.into();
  // TODO: The None case could be refactored to feel much cleaner.
  // For now it's equivalent to Tokens!()
  let scope = options.scope.take();
  if options.mathactive && cs.with_str(|s| s.len()) == 1 {
    assign_mathcode(
      cs.with_str(|cstr| cstr.chars().next().unwrap()),
      0x8000u16,
      scope,
    );
  }
  let locked_key_opt = if options.locked {
    Some(format!("{cs}:locked"))
  } else {
    None
  };
  // A robust macro's body goes under `\cs␣` FIRST, its `\protect \cs␣` wrapper after — the reverse of Perl's
  // DefMacroI (Package.pm:1166 calls `defRobustCS`, :1143-1149, before installing the body), unobservable otherwise:
  // nothing reads the inner in between, and the wrapper's install can then judge what it wraps, so a document's
  // `\DeclareRobustCommand\mathit[1]{…}` of a locked binding defines a command, not a value
  // (`state::install_definition`; 2306.10719). The wrapper takes the definition's scope, as `defRobustCS` does
  // (Package.pm:1148).
  let (robust, locked) = (has_robust_wrapper(options.robust), options.locked);
  // Without its wrapper it is `\protected`: TeX looks for `\omit` at a cell's head by expansion (tex.web §785, §791), and
  // `\boxed`'s `\ifmmode` ran before the cell's `$`; amstex.tex's `\dots` stops there by `\relax` (:72, :1083).
  options.protected |= options.robust && !robust;
  let defcs = if robust { robust_inner_name(&cs) } else { cs };
  install_definition(
    Expandable::new(defcs, paramlist, expansion_opt, Some(options))?,
    scope,
  );
  if robust {
    def_robust_cs(cs, locked, scope)?;
  }
  if let Some(locked_key) = locked_key_opt {
    assign_value(&locked_key, true, Some(Scope::Global));
    // A locked robust binding keeps its inner `\cs␣` against the class and package files (`:locked@files`): the
    // wrapper calls that name, so a class's `\@namedef{cite }{…}` (cmfne.cls:1774, cite.sty's code copied) took over
    // every `\cite`, and its `\@citex` reached our cite binding's `\citen` = `\cite` again (Fatal
    // `Stomach:Recursion`, 2210.02246, 2303.09770). Perl locks the wrapper only (Package.pm DefMacroI), and the
    // document's own definition of the inner (a `\DeclareRobustCommand\cite`) stays its own, as there.
    // OXIDIZED_DESIGN #568; guard `perfect_kernel_batch66b::locked_robust_cite_keeps_its_inner_definition`.
    if robust {
      assign_value(&format!("{defcs}:locked@files"), true, Some(Scope::Global));
    }
  }
  Ok(())
}

/// configuration for creating a new Register
#[derive(Default)]
pub struct RegisterOptions {
  /// closure to obtain the current register value
  pub getter:   Option<RegisterGetterClosure>,
  /// closure to set the current register value
  pub setter:   Option<RegisterSetterClosure>,
  /// is this register meant as read-only? (default: false)
  pub readonly: bool,
  /// an optional name for the register (default: the cs)
  pub address:  Option<String>,
  /// an optional allocation for the register (default: None)
  pub allocate: Option<String>,
  /// install the control sequence in the current group, as a TeX shorthand definition does (tex.web §1224
  /// `define`: `\countdef` & co. are local unless `\global`); default: global, as a binding's register
  pub local:    bool,
}

/// Defines a register with an initial value.
///
/// (a Number, Dimension, Glue, MuGlue or Tokens --- I haven't handled Box's yet).
/// Usually, the `prototype` is just the control sequence,
/// but registers are also handled by prototypes like `\count{Number}`. `DefRegister` arranges
/// that the register value can be accessed when a numeric, dimension, ... value is being read,
/// and also defines the control sequence for assignment.
pub fn def_register<T: Into<RegisterValue>>(
  cs: Token,
  parameters: Option<Parameters>,
  value: T,
  options: Option<RegisterOptions>,
) -> Result<()> {
  if provide_only_declines(&cs) {
    return Ok(());
  }
  let mut options: RegisterOptions = options.unwrap_or_default();
  let value: RegisterValue = value.into();
  let has_address_option = options.address.is_some();
  let mut address = match options.address.take() {
    Some(v) => v,
    None => match options.allocate {
      Some(v) => allocate_register(&v, &cs.to_string())?.unwrap_or_default(),
      None => String::new(),
    },
  };
  // A bare re-definition of a register that is already allocated keeps its
  // allocation: latex.ltx's `\newdimen\columnsep` is `\dimen124` (tex.web §1224),
  // which the format dump records, and the post-dump pools re-`DefRegister!`
  // ~54 kernel lengths only to give them their default values. Renamed to their
  // own CS names, `\meaning\columnsep` printed `\columnsep`, so etoolbox's
  // `\ifdefdimen` (a `\meaning` test, etoolbox.sty:443-456) said "not a length"
  // (tudscrbase: tudscrartcl, tudscrbook, tudscrposter, tudscrreprt).
  if address.is_empty()
    && let Some(existing) = lookup_register_definition(&cs)
    && is_allocated_register_address(&existing.address)
  {
    address = existing.address.to_string();
  }
  // by adding this check here, we no longer need to use Register::new in the Rust version
  if address.is_empty() {
    address = cs.to_string();
  }
  // Assign, but do not RE-assign
  if !has_address_option || !has_value(&address) {
    assign_value(&address, value.clone(), Some(Scope::Global));
  }

  let register_type: RegisterType = (&value).into();
  install_definition(
    Register {
      cs,
      address,
      parameters,
      register_type,
      readonly: options.readonly,
      getter: options.getter,
      setter: options.setter,
      default: Some(value),
      value: None,
      locator: gullet::get_locator(),
      ..Register::default()
    },
    if options.local {
      None
    } else {
      Some(Scope::Global)
    },
  );
  Ok(())
}

/// The prologue a primitive's or constructor's mode options compile to (Perl `DefPrimitiveI`
/// Package.pm:1294-1309, `DefConstructorI` :1456-1471): `mode => 'text'` is
/// `restricted_horizontal` entered from horizontal mode, and `bounded` opens a group only when
/// no mode is given. Returns the mode to begin, and the record the definer builds its prologue
/// closures from.
fn command_declared_mode(
  mode: Option<String>,
  enter_horizontal: bool,
  leave_horizontal: bool,
  bounded: bool,
  require_math: bool,
  forbid_math: bool,
) -> (Option<String>, DeclaredMode) {
  let text = mode.as_deref() == Some("text");
  let restricted_box = mode.as_deref() == Some("restricted_horizontal");
  let mode = if text {
    Some("restricted_horizontal".to_string())
  } else {
    mode
  };
  let declared_mode = DeclaredMode {
    mode: mode.as_deref().map(arena::pin),
    enter_horizontal: enter_horizontal || text,
    leave_horizontal,
    bounded: mode.is_none() && bounded,
    require_math,
    forbid_math,
    restricted_box,
  };
  (mode, declared_mode)
}

/// Defines a primitive control sequence
///
/// A primitive is processed during
/// digestion (in the  `Stomach`), after macro expansion but before Construction time.
/// Primitive control sequences generate Boxes or Lists, generally
/// containing basic Unicode content, rather than structured XML.
/// Primitive control sequences are also executed for side effect during digestion,
/// effecting changes to the `State`.
pub fn def_primitive(
  cs: Token,
  paramlist: Option<Parameters>,
  compiled_replacement: Option<PrimitiveBody>,
  options: PrimitiveOptions,
) -> Result<()> {
  if provide_only_declines(&cs) {
    return Ok(());
  }
  let options_locked = options.locked;
  let scope = options.scope;
  let mut before_digest_env: Vec<BeforeDigestClosure> = Vec::new();
  let cs_name = cs.with_cs_name(ToString::to_string);

  // A string body enters horizontal mode (Primitive.pm:73 `enterHorizontal if defined
  // $replacement`) — as the prologue, before a `bounded` group and its `font`, where LaTeX's
  // `\UseTextSymbol` starts the paragraph (`\hmode@start@before@group`, latex.ltx:9967): the
  // `\everypar` it fires (OXIDIZED_DESIGN #267) must not run inside the glyph's font and group.
  let string_body = matches!(compiled_replacement, Some(PrimitiveBody::String(_)));
  let enters_horizontal = options.enter_horizontal || (string_body && options.mode.is_none());
  let (mode, declared_mode) = command_declared_mode(
    options.mode,
    enters_horizontal,
    options.leave_horizontal,
    options.bounded,
    options.require_math,
    options.forbid_math,
  );

  if declared_mode.require_math {
    let cs_name_cloned = cs_name.clone();
    let require_math_closure = before_digest_simple!({ requireMath!(cs_name_cloned) });
    before_digest_env.push(require_math_closure);
  }

  if declared_mode.forbid_math {
    let cs_name_cloned = cs_name.clone();
    let forbid_math_closure = before_digest_simple!({ forbidMath!(cs_name_cloned) });
    before_digest_env.push(forbid_math_closure);
  }
  if declared_mode.enter_horizontal {
    before_digest_env.push(before_digest_simple!({
      enter_horizontal();
    }));
  }
  if declared_mode.leave_horizontal {
    before_digest_env.push(before_digest_simple!({
      leave_horizontal()?;
    }));
  }
  if let Some(ref mode) = mode {
    let mode_clone = mode.clone();
    let begin_mode_closure = before_digest_simple!({
      begin_mode(&mode_clone)?;
    });
    before_digest_env.push(begin_mode_closure);
  } else if declared_mode.bounded {
    let bgroup_closure = before_digest_simple!({
      bgroup();
      // tex.web §274 `new_save_level(c)`: the OPENER writes the group code
      // on the save-stack level; the closer checks it (§1068 `cur_group`).
      // The code here is this primitive's cs (`groupInitiator` is the
      // INVOKING token, which an alias or `\csname` form can differ from).
      assign_frame_value("lx@group@code", Stored::Token(cs));
    });
    before_digest_env.push(bgroup_closure);
  }
  // A parameterless pure size switch expands, as size10.clo's do (`\DeclareRobustCommand`s, and
  // `\normalsize` made robust by `\MakeRobust`): `\small` is a macro for the primitive `\lx@size@small`, so the idiom that
  // appends to it, `\expandafter\def\expandafter\normalsize\expandafter{\normalsize …}` (or etoolbox's
  // `\appto`), keeps the switch rather than calling itself (witnesses 2605.03010, 2605.19623,
  // 2605.30610: "\normalsize expands into itself" at `\begin{document}`'s `\normalsize`). No
  // `\protect` (the primitive is unexpandable, safe in an `\edef`); the primitive reverts as `\small`.
  // Perl's size primitives are unexpandable. Guard
  // `perfect_kernel_batch58::size_commands_can_be_appended_to`.
  let size_switch = paramlist.is_none()
    && matches!(&options.font, Some(FontDirective::Asset(font))
      if font.size.is_some() && font.family.is_none() && font.series.is_none() && font.shape.is_none());
  let declared_font = options.font.clone();
  match options.font {
    Some(FontDirective::Asset(chosen_font)) => {
      // A pure size switch (`\small` … `\Huge`, `font => {size => N}` in the
      // class bindings) is LaTeX's `\@setfontsize` (latex.ltx:14103), whose
      // first act is `\let\@currsize#1`: the size command's identity is
      // TeX-visible state that packages test with `\ifx\@currsize\small`
      // (ltugboat's `\SMC` cascade in latex-doc-ptr.sty:203-215, otherwise
      // falling through to `\TBWarning`; `\@currsize` restores in many
      // others). With the primitive alone `\@currsize` stayed the kernel's
      // `\normalsize` macro (OXIDIZED_DESIGN #165) and never `\ifx`-matched
      // any size. Guard: `perfect_kernel_batch54::size_switch_lets_currsize`.
      let is_size_switch = chosen_font.size.is_some()
        && chosen_font.family.is_none()
        && chosen_font.series.is_none()
        && chosen_font.shape.is_none();
      // Perf: capture Rc<Font> directly; closure borrows through it.
      // Previously: `(*chosen_font).clone()` cloned the Font per invocation.
      // `\@setfontsize` goes on to `\fontsize{#2}{#3}\selectfont`. The merge
      // records the size in `\f@size` (latex.ltx:12587; content.rs
      // `merge_font_ref`), so a later `\fontsize{\f@size}{…}\selectfont`
      // (line spacing) keeps the switched size (OXIDIZED_DESIGN_DIVERGENCES
      // #288). The `\selectfont` puts the pending family, series and shape in
      // force: doc.sty's `\MacroFont` (doc.sty:149-153) is `\fontfamily
      // \ttdefault` … `\small` with no `\selectfont` of its own, so its
      // macrocode came out roman (moloch, frankenstein, ftnxtra; Perl
      // article.cls.ltxml:111 the same). It is read next, in this group, as
      // whatever `\selectfont` means there — inside a pgf picture that is
      // `\pgf@selectfont`, which returns to `\nullfont`
      // (pgfcorescopes.code.tex:243, 309). In math the font in force is the
      // math font, which `\selectfont` does not choose (`\@nomath` only
      // warns there): math keeps it.
      // A switch with parameters reads them after this step, so it would take
      // the `\selectfont` as its argument; only the parameterless one reads it.
      let ends_in_selectfont = is_size_switch && paramlist.is_none();
      let merge_font_closure = before_digest_simple!({
        // (the bindings' sizes are the 10pt class's; in a picture the text has TeX's)
        let scale = if is_size_switch {
          crate::binding::content::picture_text_scale()
        } else {
          1.0
        };
        let mut scaled_font = None;
        if scale != 1.0
          && let Some(size) = chosen_font.size
        {
          let size = Some((size * scale * 1000.0).round() / 1000.0);
          scaled_font = Some(Font { size, ..Font::default() });
        }
        let chosen_font = scaled_font.as_ref().unwrap_or(&chosen_font);
        merge_font_ref(chosen_font);
        if is_size_switch || chosen_font.name.is_some() {
          merge_text_font_of_formula(chosen_font);
        }
        if is_size_switch {
          crate::binding::content::note_size_in_points(false);
          let_i(&T_CS!("\\@currsize"), &cs, None);
        }
        if ends_in_selectfont && !lookup_bool_sym(pin!("IN_MATH")) {
          let selectfont = T_CS!("\\selectfont");
          if lookup_definition(&selectfont)?.is_some() {
            gullet::unread_one(selectfont);
            // `\@setfontsize#1#2#3` is `\fontsize{#2}{#3}\selectfont`: the switch sets the leading
            // too, `\baselineskip` = #3 × `\baselinestretch` (the kernel's `\size@update`). The
            // bindings' size switches are size10.clo's, so its leading: a preamble
            // `\setlength{\baselineskip}{1.5cm}` otherwise stood for every size, and a tikz
            // node's `\small` lines stacked 2.5× too far apart (witness 2605.29990 S4.F7.pic1).
            // Guard `perfect_kernel_batch58::size_switches_set_the_leading`.
            // (what `\fontsize` runs, which is for a size in real points)
            let fontsize = T_CS!("\\set@fontsize");
            if let Some(size) = chosen_font.size
              && lookup_definition(&fontsize)?.is_some()
            {
              let leading = size10_leading(size / scale) * scale;
              let mut tokens = vec![fontsize, T_CS!("\\baselinestretch"), T_BEGIN!()];
              tokens.extend(Explode!(s!("{size}")));
              tokens.extend([T_END!(), T_BEGIN!()]);
              tokens.extend(Explode!(s!("{leading}")));
              tokens.push(T_END!());
              gullet::unread(Tokens::new(tokens));
            }
          }
        }
      });
      before_digest_env.push(merge_font_closure);
    },
    Some(FontDirective::Closure(font_closure)) => {
      let execute_font_closure = before_digest_simple!({
        merge_font(font_closure(None)?);
      });
      before_digest_env.push(execute_font_closure);
    },
    None => {},
  }
  before_digest_env.extend(options.before_digest);

  let mut after_digest_env: Vec<DigestionClosure> = options.after_digest;
  if let Some(ref mode_str) = mode {
    let mode_clone = mode_str.clone();
    let end_mode_closure: DigestionClosure = after_digest_simple!(_whatsit, {
      end_mode(&mode_clone)?;
    });
    after_digest_env.push(end_mode_closure);
  } else if declared_mode.bounded {
    let egroup_closure: DigestionClosure = after_digest_simple!(_whatsit, {
      // tex.web closes a group only through a closer whose handler finds the
      // matching group code on top of the save stack (§1068 `cur_group`);
      // `lx@group@code`, written by the opener above, is that code. If the top frame was
      // not opened by this primitive — `\end{document}` inside the body
      // abandoned it (§1335; an unbalanced `\abstract{…`, screenplay-pkg.tex:
      // 67) — there is nothing of ours to close; closing the document frame
      // instead was the "Attempt to close a group that switched to mode
      // internal_vertical" error. Nested invocations of one primitive close
      // innermost-first, as group codes need not be unique in TeX either.
      let mine = is_value_bound("lx@group@code", Some(0))
        && lookup_token("lx@group@code").is_some_and(|t| t == cs);
      if mine {
        egroup()?;
      }
    });
    after_digest_env.push(egroup_closure);
  }
  //  Not sure robust entirely makes sense for Primitives, other than LaTeXML vs LaTeX mismatch
  let mut alias = options.alias;
  let defcs = if has_robust_wrapper(options.robust) {
    def_robust_cs(cs, options.locked, scope)?
  } else if size_switch {
    if alias.is_none() {
      alias = Some(cs_name.clone());
    }
    def_switch_alias(cs, options.locked, scope)?
  } else {
    cs
  };

  install_definition(
    Primitive {
      origin: crate::definition::origin::current_origin(),
      cs: defcs,
      paramlist,
      replacement: compiled_replacement,
      before_digest: before_digest_env,
      after_digest: after_digest_env,
      alias,
      nargs: options.nargs,
      is_prefix: options.is_prefix,
      reversion: options.reversion,
      font_id: options.font_id,
      declared_mode: Some(declared_mode),
      font: declared_font,
    },
    scope,
  );
  if options_locked {
    assign_value(&s!("{}:locked", cs_name), true, Some(Scope::Global));
  }
  Ok(())
}

/// Advanced math replacements require a XMDual representation
pub fn def_math_dual(
  cs: Token,
  paramlist: Option<Parameters>,
  presentation: String,
  options: MathPrimitiveOptions,
) -> Result<()> {
  let (cont_cs_str, pres_cs_str) =
    cs.with_str(|csname| (s!("{csname}@content"), s!("{csname}@presentation")));
  let cont_cs = T_CS!(cont_cs_str);
  let pres_cs = T_CS!(pres_cs_str);
  let defcs = if has_robust_wrapper(options.robust) {
    def_robust_cs(cs, options.locked, options.scope)?
  } else {
    cs
  };
  let presentation_toks = mouth::tokenize_internal(TeXString::assembled(presentation.clone()));

  // Make the original CS expand into a DUAL invoking a presentation macro and content constructor
  let captured_role = options.role.clone();
  let captured_revert_as = options.revert_as.clone();
  let captured_cont_cs = cont_cs;
  let captured_pres_cs = pres_cs;
  let captured_pres = presentation.clone();
  install_definition(
    Expandable::new(
      defcs,
      paramlist.clone(),
      Some(ExpansionBody::Closure(Rc::new(move |args| {
        let args_opt_tks = args
          .into_iter()
          .map(|arg| arg.into())
          .collect::<Vec<Option<Tokens>>>();
        let (cargs, pargs) = dualize_arglist(&captured_pres, args_opt_tks)?;

        let mut dtks = vec![T_CS!("\\lx@dual")];
        // optional keyval arg
        if captured_role.is_some() || captured_revert_as.is_some() {
          dtks.push(T_OTHER!("["));
          if let Some(ref role) = captured_role {
            dtks.extend(vec![T_OTHER!("role"), T_OTHER!("="), T_OTHER!(role)]);
            if let Some(ref _revert_as) = captured_revert_as {
              dtks.push(T_OTHER!(","));
            }
          }
          if let Some(ref revert_as) = captured_revert_as {
            dtks.extend(vec![
              T_OTHER!("revert_as"),
              T_OTHER!("="),
              T_OTHER!(revert_as),
            ]);
          }
          dtks.push(T_OTHER!("]"));
        }
        // end optional keyval arg
        // Perl: Invocation($content_cs, @content_args) wraps each arg in braces.
        // If no args (no params), just emit the CS without braces.
        dtks.push(T_BEGIN!());
        dtks.push(captured_cont_cs);
        for carg in cargs.into_iter().flatten() {
          dtks.push(T_BEGIN!());
          dtks.extend(carg.unlist());
          dtks.push(T_END!());
        }
        dtks.push(T_END!());
        dtks.push(T_BEGIN!());
        dtks.push(captured_pres_cs);
        for parg in pargs.into_iter().flatten() {
          dtks.push(T_BEGIN!());
          dtks.extend(parg.unlist());
          dtks.push(T_END!());
        }
        dtks.push(T_END!());

        Ok(Tokens::new(dtks))
      }))),
      Some(ExpandableOptions {
        protected: options.protected,
        ..ExpandableOptions::default()
      }),
    )?,
    options.scope,
  );

  // Make the presentation macro.
  install_definition(
    Expandable::new(
      pres_cs,
      paramlist.clone(),
      Some(ExpansionBody::Tokens(presentation_toks)),
      Some(ExpandableOptions {
        protected: options.protected,
        ..ExpandableOptions::default()
      }),
    )?,
    options.scope,
  );

  // content: Make the content constructor
  // content: build the replacement closure
  let nargs = paramlist
    .as_ref()
    .map(|pl| pl.get_parameters().len())
    .unwrap_or(0);
  let content_closure: ReplacementClosure = if nargs == 0 {
    Rc::new(|document, _args, props| {
      let mut attrs = HashMap::default();
      for key in ["role", "scriptpos", "stretchy"] {
        if let Some(v) = props.get(key) {
          attrs.insert(key.to_owned(), v.to_string());
        }
      }
      for key in MATH_CONSTRUCTOR_ATTRIBUTES {
        if let Some(v) = props.get(key) {
          attrs.insert(key.to_string(), v.to_string());
        }
      }
      document.insert_element("ltx:XMTok", Vec::new(), Some(attrs))?;
      Ok(())
    })
  } else {
    Rc::new(|document, args, props| {
      let mut app_attrs = HashMap::default();
      for key in ["role", "scriptpos"] {
        if let Some(v) = props.get(key) {
          app_attrs.insert(key.to_owned(), v.to_string());
        }
      }
      document.open_element("ltx:XMApp", Some(app_attrs), None)?;
      let mut op_attrs = HashMap::default();
      if let Some(v) = props.get("operator_stretchy") {
        op_attrs.insert("stretchy".to_owned(), v.to_string());
      }
      if let Some(v) = props.get("operator_role") {
        op_attrs.insert("role".to_owned(), v.to_string());
      }
      if let Some(v) = props.get("operator_scriptpos") {
        op_attrs.insert("scriptpos".to_owned(), v.to_string());
      }
      for key in MATH_CONSTRUCTOR_ATTRIBUTES {
        if let Some(v) = props.get(key) {
          op_attrs.insert(key.to_string(), v.to_string());
        }
      }
      // operator
      document.insert_element("ltx:XMTok", Vec::new(), Some(op_attrs))?;
      // arguments
      // TODO: options.reorder?
      for arg in args.iter().flatten() {
        document.absorb(arg, None)?;
      }
      document.close_element("ltx:XMApp")?;
      Ok(())
    })
  };
  // content: install the constructor
  let mut content_constructor = Constructor {
    cs: cont_cs,
    paramlist,
    replacement: Some(content_closure),
    ..Constructor::default()
  };
  let scope = options.scope;
  transfer_common_constructor_options(&cs, &presentation, options, &mut content_constructor);
  install_definition(content_constructor, scope);
  Ok(())
}

/// Perl `defmath_wrapped` (Package.pm:1786-1813): no arguments, but a presentation naming control
/// sequences. `\cs` expands to `\cs@wrapper{\cs@presentation}`, the presentation macro holds the
/// tokens as given, and the wrapper constructor puts their digested form in an `XMWrap` carrying the
/// DefMath's attributes (name, meaning, role, scriptpos, stretchy, …), which the math parser moves
/// onto the parsed content (MathParser.pm:333-360, `parser.rs`). It reverts as its argument, or as
/// `\cs` in a dual's content branch.
pub fn def_math_wrapped(
  cs: Token,
  presentation: Tokens,
  options: MathPrimitiveOptions,
) -> Result<()> {
  let (wrap_cs_str, pres_cs_str) =
    cs.with_str(|csname| (s!("{csname}@wrapper"), s!("{csname}@presentation")));
  let wrap_cs = T_CS!(wrap_cs_str);
  let pres_cs = T_CS!(pres_cs_str);
  let defcs = if has_robust_wrapper(options.robust) {
    def_robust_cs(cs, options.locked, options.scope)?
  } else {
    cs
  };
  install_definition(
    Expandable::new(
      defcs,
      None,
      Some(ExpansionBody::Tokens(Tokens::new(vec![
        wrap_cs,
        T_BEGIN!(),
        pres_cs,
        T_END!(),
      ]))),
      Some(ExpandableOptions {
        protected: options.protected,
        ..ExpandableOptions::default()
      }),
    )?,
    options.scope,
  );
  install_definition(
    Expandable::new(
      pres_cs,
      None,
      Some(ExpansionBody::Tokens(presentation.clone())),
      Some(ExpandableOptions {
        protected: options.protected,
        ..ExpandableOptions::default()
      }),
    )?,
    options.scope,
  );
  let replacement: ReplacementClosure = Rc::new(|document, args, props| {
    let mut attrs = HashMap::default();
    for key in ["role", "scriptpos", "stretchy"] {
      if let Some(v) = props.get(key) {
        attrs.insert(key.to_owned(), v.to_string());
      }
    }
    for key in MATH_CONSTRUCTOR_ATTRIBUTES {
      if let Some(v) = props.get(key) {
        attrs.insert(key.to_string(), v.to_string());
      }
    }
    document.open_element("ltx:XMWrap", Some(attrs), None)?;
    for arg in args.iter().flatten() {
      document.absorb(arg, None)?;
    }
    document.close_element("ltx:XMWrap")?;
    Ok(())
  });
  let mut wrapper = Constructor {
    cs: wrap_cs,
    paramlist: parse_parameters("{}", &wrap_cs, true)?,
    replacement: Some(replacement),
    ..Constructor::default()
  };
  let scope = options.scope;
  transfer_common_constructor_options(&cs, &presentation.to_string(), options, &mut wrapper);
  wrapper.reversion = Some(Reversion::Closure(Rc::new(move |_whatsit, args| {
    if get_dual_branch() == Some("content") {
      return Ok(Tokens::new(vec![cs]));
    }
    match args.first().and_then(Option::as_ref) {
      Some(arg) => arg.revert(),
      None => Ok(Tokens::new(Vec::new())),
    }
  })));
  install_definition(wrapper, scope);
  Ok(())
}

/// EXPERIMENT: Introduce an intermediate case for simple symbols
/// Define a primitive that will create a Tbox with the appropriate set of XMTok attributes.
pub fn def_math_primitive(
  cs: Token,
  _paramlist: Option<Parameters>,
  presentation: String,
  options: MathPrimitiveOptions,
) {
  let scope = options.scope;
  let reqfont_opt = options.font.clone();
  // Perf: wrap options in Rc to avoid per-invocation clone of a 30+ field struct.
  // Previously cloned `MathPrimitiveOptions` (20+ Option<String>, 4 Vecs) on every
  // DefMath invocation (e.g. 1000 math tokens = 1000 full clones). Now the closure
  // reads fields through the Rc and applies overrides via a dedicated method.
  let shared_options = Rc::new(options.clone());
  let variablesize_op = shared_options.variablesize_op;
  let dynamic_scriptpos = shared_options.dynamic_scriptpos;
  let letters_class = shared_options.letters_class;
  // Perl defmath_prim (Package.pm:1831): the box reverts to the alias when there is one
  // (`\{` is `\lx@math@lbrace` with alias `\{`).
  let reversion_cs = options.alias.as_deref().map_or(cs, Token::from);

  install_definition(
    MathPrimitive {
      cs,
      paramlist: None, // never any parameters, this is intentional
      replacement: Some(Rc::new(move |_args| {
        let locator = gullet::get_locator();
        // Perl: defmath_prim L1810 — `my $mode = LookupValue('MODE');`
        // The Tbox records the CURRENT digestion mode so that Box::isMath
        // (mode =~ /math$/) returns false inside \text{} (restricted_horizontal),
        // making `?#isMath` template fall through to the text branch.
        let cur_mode = lookup_string_from_sym(pin!("MODE"));
        let mode_static: &'static str = match cur_mode.as_str() {
          "math" => "math",
          "display_math" => "display_math",
          "inline_math" => "inline_math",
          "vertical" => "vertical",
          "internal_vertical" => "internal_vertical",
          "horizontal" => "horizontal",
          "restricted_horizontal" => "restricted_horizontal",
          _ => "math",
        };
        let state_font = lookup_font().unwrap();
        // Dynamic mathstyle: doVariablesizeOp — "display" in display, "text" otherwise
        let mathstyle_override: Option<&'static str> = if variablesize_op {
          let is_display = state_font
            .get_mathstyle()
            .is_some_and(|s| s.as_ref() == "display");
          Some(if is_display { "display" } else { "text" })
        } else {
          None
        };
        // Dynamic scriptpos: doScriptpos — "mid" in display, "post" otherwise
        let scriptpos_override: Option<&'static str> = if dynamic_scriptpos {
          let is_display = state_font
            .get_mathstyle()
            .is_some_and(|s| s.as_ref() == "display");
          Some(if is_display { "mid" } else { "post" })
        } else {
          None
        };
        // A glyph declared from the `letters` symbol font takes its class's shape (`Font::specialize_letters`).
        let specialize = |font: &Font| match letters_class {
          Some(class) => font.specialize_letters(&presentation, class),
          None => font.specialize(&presentation),
        };
        let font = Rc::new(if let Some(ref reqfont) = reqfont_opt {
          let this_reqfont = reqfont.get_font(None)?;
          specialize(&state_font.merge_ref(&this_reqfont))
        } else {
          specialize(&state_font)
        });

        Ok(vec![Digested::from(Tbox {
          text: arena::pin(&presentation),
          tokens: Tokens!(reversion_cs),
          font,
          properties: shared_options.to_hash_stored_with_overrides(
            Some(mode_static),
            mathstyle_override,
            scriptpos_override,
          ),
          locator: Some(locator),
          empty_marker: false,
        })])
      })),
      options,
      ..MathPrimitive::default()
    },
    scope,
  );
}

/// Uses of DefMath without arguments, but with constructor-like options, are realized via a
/// `Constructor` definition
pub fn def_math_constructor(
  cs: Token,
  paramlist: Option<Parameters>,
  presentation: String,
  mut options: MathPrimitiveOptions,
) -> Result<()> {
  // TODO: do we need to do anything about digesting the presentation?
  let nargs = paramlist
    .as_ref()
    .map(|pl| pl.get_parameters().len())
    .unwrap_or(0);
  // let csname_alias = if options.alias.is_none() && options.robust {
  //   Some(String::from(cs.get_cs_name()))
  // } else {
  //   None
  // };
  let defcs = if has_robust_wrapper(options.robust) {
    def_robust_cs(cs, options.locked, options.scope)?
  } else {
    cs
  };
  if options.reversion.is_none() && nargs == 0 && options.alias.is_none() {
    if options.revert_as.is_none() || options.revert_as == Some(Cow::Borrowed("content")) {
      options.reversion = Some(Reversion::Tokens(Tokens!(cs)));
    } else if options.revert_as == Some(Cow::Borrowed("context")) {
      // Perl decides at reversion time,
      //   ($LaTeXML::DUAL_BRANCH || 'content') eq 'content' ? $cs : $presentation
      // so that the `tex` attribute of ltx:Math (presentation branch) gets the
      // presentation and `content-tex` (content branch) the user's CS.
      let content_toks = Tokens!(cs);
      let presentation_toks = Tokens::new(Explode!(presentation));
      options.reversion = Some(Reversion::Closure(Rc::new(move |_whatsit, _args| {
        Ok(if get_dual_branch().unwrap_or("content") == "content" {
          content_toks.clone()
        } else {
          presentation_toks.clone()
        })
      })));
    } else {
      // TODO: This differs from the Perl, where `presentation` comes in as Tokens
      //       we have it come in as a `String`,
      //       so need to tokenize when reusing it as a reversion.
      options.reversion = Some(Reversion::Tokens(Tokens::new(Explode!(presentation))));
    }
  }
  let is_accent = options.is_accent();
  let presentation_for_sizer = presentation.clone();
  let presentation_for_replacement = presentation.clone();
  let compiled_replacement: Option<ReplacementClosure> = Some(if nargs == 0 {
    // Perl defmath_cons (Package.pm L1841-1844):
    //   $nargs == 0
    //     && $presentation !~ /(?:\(|\)|\\)/
    //   ? "?#isMath(<ltx:XMTok …$end_tok)($qpresentation)"
    //   : "<ltx:XMTok …$end_tok"
    //
    // The `?#isMath(…)(…)` form is Perl's construction-time conditional —
    // in math context emit the XMTok, otherwise emit the bare presentation
    // character. The check is gated on presentation NOT containing `(`,
    // `)`, or `\`, which would collide with template-specials.
    //
    // Ported here as a runtime DOM-ancestry walk (same predicate as
    // `tbox.rs::be_absorbed`), and the presentation-content guard mirrors
    // Perl's regex. `\rightarrowfill` (`\x{2192}`, no specials) gets the
    // text fallback; symbols like `\(` / `\)` / anything with a backslash
    // keep the unconditional XMTok — matching Perl.
    let presentation_is_trivial = !presentation_for_replacement
      .chars()
      .any(|c| c == '(' || c == ')' || c == '\\');
    Rc::new(
      move |document: &mut Document, _, props: &SymHashMap<Stored>| {
        let font_opt = match props.get("font") {
          Some(Stored::Font(f)) => Some(Cow::Borrowed(&**f)),
          Some(Stored::FontDirective(FontDirective::Closure(code))) => {
            Some(Cow::Owned(code(None)?))
          },
          Some(Stored::FontDirective(FontDirective::Asset(font))) => Some(Cow::Borrowed(&**font)),
          _ => None,
        };
        // Perl's `?#isMath(…)` conditional compiles to `ToString($prop{'isMath'})`
        // (Constructor/Compiler.pm parse_conditional L164-173 + L197: `#prop` →
        // `$prop{'prop'}`). That property is set on the Whatsit at digestion
        // time from the stomach's math-mode flag (Constructor.pm L108). So the
        // check here is on the *Whatsit's* isMath, not document-ancestry — an
        // `\hbox{\rightarrowfill}` inside `\mathop{…}` digests the XMTok with
        // isMath=false (hbox switched stomach to text mode), even though the
        // document insertion point is nested under <ltx:Math>.
        let is_math = matches!(props.get("isMath"), Some(Stored::Bool(true)));
        if !is_math && presentation_is_trivial {
          // Perl `?#isMath(…)(plain)` text branch — just emit the char.
          document.absorb_string(&presentation_for_replacement, props)?;
          return Ok(());
        }
        let mut attrs = HashMap::default();
        for key in ["role", "scriptpos", "stretchy"] {
          if let Some(v) = props.get(key) {
            attrs.insert(key.to_owned(), v.to_string());
          }
        }
        for key in MATH_CONSTRUCTOR_ATTRIBUTES {
          if let Some(v) = props.get(key) {
            attrs.insert(key.to_string(), v.to_string());
          }
        }
        if let Some(font) = font_opt {
          document.open_element("ltx:XMTok", Some(attrs), Some(&font))?;
        } else {
          document.open_element("ltx:XMTok", Some(attrs), None)?;
        }
        document.absorb_string(&presentation_for_replacement, props)?;
        document.close_element("ltx:XMTok")?;
        Ok(())
      },
    )
  } else {
    // Perl defmath_cons (Package.pm L1847-1851): when `$nargs` > 0 the
    // template is always `<ltx:XMApp>…<ltx:XMTok …/></ltx:XMApp>` — there
    // is NO text-mode fallback for this arm. The `requireMath` beforeDigest
    // (Perl L1689, same as Rust L1606) has already warned the user; math
    // context is assumed. Keep parity — emit the XMApp/XMTok structure as
    // before.
    Rc::new(
      move |document: &mut Document, args: &Vec<Option<Digested>>, props: &SymHashMap<Stored>| {
        let mut attrs = HashMap::default();
        for key in ["role", "scriptpos", "stretchy"] {
          if let Some(v) = props.get(key) {
            attrs.insert(key.to_owned(), v.to_string());
          }
        }
        let font_opt = match props.get("font") {
          Some(Stored::Font(f)) => Some(Cow::Borrowed(&**f)),
          Some(Stored::FontDirective(FontDirective::Closure(code))) => {
            Some(Cow::Owned(code(None)?))
          },
          Some(Stored::FontDirective(FontDirective::Asset(font))) => Some(Cow::Borrowed(&**font)),
          _ => None,
        };
        if let Some(ref font) = font_opt {
          document.open_element("ltx:XMApp", Some(attrs), Some(font))?;
        } else {
          document.open_element("ltx:XMApp", Some(attrs), None)?;
        }
        // operator
        let mut op_attrs = HashMap::default();
        if let Some(role) = props.get("operator_role") {
          op_attrs.insert(String::from("role"), role.to_string());
        }
        if let Some(stretchy) = props.get("operator_stretchy") {
          op_attrs.insert(String::from("stretchy"), stretchy.to_string());
        }
        if let Some(scriptpos) = props.get("operator_scriptpos") {
          op_attrs.insert(String::from("scriptpos"), scriptpos.to_string());
        }
        for key in MATH_CONSTRUCTOR_ATTRIBUTES {
          if let Some(v) = props.get(key) {
            op_attrs.insert(key.to_string(), v.to_string());
          }
        }
        if let Some(font) = font_opt {
          document.open_element("ltx:XMTok", Some(op_attrs), Some(&font))?;
        } else {
          document.open_element("ltx:XMTok", Some(op_attrs), None)?;
        }
        document.absorb_string(&presentation_for_replacement, props)?;
        document.close_element("ltx:XMTok")?;
        // arguments
        for arg in args {
          document.open_element("ltx:XMArg", None, None)?;
          if let Some(arg_v) = arg {
            document.absorb(arg_v, None)?;
          }
          document.close_element("ltx:XMArg")?;
        }

        document.close_element("ltx:XMApp")?;
        Ok(())
      },
    )
  });
  let sizer: Option<SizingClosure> = Some(if is_accent {
    Rc::new(accent::accent_size)
  } else {
    Rc::new(move |_| {
      Ok(Font::math_default().compute_string_size(&presentation_for_sizer, SymHashMap::default()))
    })
  });

  // let mut prop_options = options.clone();
  let mut constructor = Constructor {
    cs: defcs,
    paramlist,
    replacement: compiled_replacement,
    nargs: Some(nargs),
    sizer,
    // capture_body: options.capture_body,
    // outer
    // long
    ..Constructor::default()
  };
  let scope = options.scope;
  transfer_common_constructor_options(&cs, &presentation, options, &mut constructor);
  install_definition(constructor, scope);
  Ok(())
}

fn infer_sizer(
  sizer: Option<&SizingClosure>,
  _reversion: Option<&Reversion>,
) -> Option<SizingClosure> {
  // Perl: sizer is only set if explicitly provided. Never infer from reversion.
  // Previously this inferred from reversion text, but that's wrong for body-capturing
  // constructors (e.g. \lx@begin@inline@math with reversion "$" would measure the "$"
  // character instead of the math body content).
  sizer.map(Rc::clone)
}

/// `\cs` as a macro for the primitive `\lx@size@cs` (a size switch, `def_primitive`); returns it.
/// Not `\cs␣`: that is the name `\DeclareRobustCommand\cs` writes to, so a document copying the
/// size command (`\NewCommandCopy\oldsmall\small`) and redefining it robustly
/// (`\DeclareRobustCommand\small{\oldsmall\itshape}`) overwrote the primitive with a call to itself.
fn def_switch_alias(cs: Token, locked: bool, scope: Option<Scope>) -> Result<Token> {
  let inner = T_CS!(cs.with_str(|name| format!("\\lx@size@{}", name.trim_start_matches('\\'))));
  let options = ExpandableOptions {
    locked,
    ..ExpandableOptions::default()
  };
  install_definition(
    Expandable::new(cs, None, Tokens!(inner).into(), Some(options))?,
    scope,
  );
  Ok(inner)
}

/// Does a definition declared `robust` get its wrapper? Not in a plain TeX or AMS-TeX document, until its LaTeX pool is
/// entered: no `\protect` there, and a `\let\<\negthickspace` ran an undefined `\x@protect` without end
/// (hep-th9311040, nlin0010018; OD #1636). A macro ([`def_macro`]) is `\protected` there instead.
fn has_robust_wrapper(robust: bool) -> bool {
  robust && (!plain_tex_document() || lookup_bool("latex_bootstrap.pool_loaded"))
}

/// Makes `cs` the robust wrapper ([`robust_expansion`]) of `\cs␣`, whose name it returns for the definition proper (Perl
/// `defRobustCS`, Package.pm:1143-1149). `locked` locks the wrapper: a constructor locks only the name it is made under.
fn def_robust_cs(cs: Token, locked: bool, scope: Option<Scope>) -> Result<Token> {
  let options = ExpandableOptions {
    locked,
    robust: true,
    ..ExpandableOptions::default()
  };
  install_definition(
    Expandable::new(cs, None, robust_expansion(&cs).into(), Some(options))?,
    scope,
  );
  if locked {
    assign_value(&format!("{cs}:locked"), true, Some(Scope::Global));
  }
  Ok(robust_inner_name(&cs))
}

/// latex.ltx:1458-1481 `\MakeRobust`: what `cs` means goes under `\cs␣` (over latex.ltx's own, which the format dump may
/// hold there) and `cs` is its robust wrapper. For a command that plain TeX has too, and LaTeX declares robust; nothing
/// where `has_robust_wrapper` says no.
pub fn make_robust(cs: Token) -> Result<()> {
  if has_robust_wrapper(true)
    && let Some(meaning) = lookup_meaning(&cs)
  {
    let scope = Some(Scope::Global);
    let inner = def_robust_cs(cs, false, scope)?;
    assign_meaning(&inner, meaning, scope);
    if lookup_bool(&s!("{cs}:locked")) {
      assign_value(&s!("{inner}:locked@files"), true, scope);
    }
  }
  Ok(())
}

/// Binding definition connecting a TeX command sequence with a structured XML output.
///
/// The Constructor is where LaTeXML really starts getting interesting;
/// invoking the control sequence will generate an arbitrary XML
/// fragment in the document tree.  More specifically: during digestion, the arguments
/// will be read and digested, creating a `Whatsit` to represent the object. During
/// absorption by the `Document`, the `Whatsit` will generate the XML fragment according
/// to the `compiled_replacement`.
pub fn def_constructor(
  cs: Token,
  paramlist: Option<Parameters>,
  compiled_replacement: Option<ReplacementClosure>,
  mut options: ConstructorOptions,
) {
  if provide_only_declines(&cs) {
    return;
  }
  // TODO: This won't work, as we can only invoke method calls on paramlist in runtime
  //*latexml_codegen::constructable::NARGS = $paramlist.get_num_args();
  let scope = options.scope;
  let cs = if has_robust_wrapper(options.robust) {
    // Perl Package.pm L1480-1481:
    //   alias => (defined $options{alias} ? coerceCS($options{alias})
    //             : ($options{robust} ? $cs : undef)),
    // A `robust` definition is installed under the MUNGED cs — LaTeX2e's
    // `\DeclareRobustCommand` idiom, where `\ref` becomes `\protect\ref␣` and
    // the real definition lives at `\ref␣`, with a literal trailing space in the
    // name. The reversion must still print the original `\ref`, so absent an
    // explicit alias the pre-munge cs becomes one (`Whatsit::revert` prefers the
    // alias over `get_cs`).
    //
    // Without this, every robust constructor reverted with its munged name and
    // the trailing space rode into user-visible output: `\ref{sec:one}` became
    // `tex="\ref {sec:one}"` on `ltx:Math`, and through that the MathML
    // `alttext` — the screen-reader / no-MathML fallback.
    //
    // This changes the REVERSION only. The definition is still installed under
    // the munged cs, so `get_cs_name()` still reports `\ref ` and code that
    // identifies a whatsit by its cs must keep accepting both spellings (see
    // `lxrdfa_sty.rs`'s `cs == "\\ref" || cs == "\\ref "`, or use
    // `get_cs_or_alias`). Only the alias is clean.
    //
    // Note this fallback is DefConstructor-only in Perl: `DefPrimitiveI`
    // (L1318) deliberately passes `undef` when no alias is given, and the
    // DefMath family has its own rule (`defmath_common_constructor_options`
    // L1703 sets `alias => $cs` unconditionally).
    if options.alias.is_none() {
      options.alias = Some(cs.with_cs_name(ToString::to_string));
    }
    def_robust_cs(cs, options.locked, scope).expect("def_robust_cs for constructor failed")
  } else {
    cs
  };
  let cs_name = cs.with_cs_name(ToString::to_string);
  let locked_key_opt = if options.locked {
    Some(s!("{cs_name}:locked"))
  } else {
    None
  };

  let mut before_digest_closures: Vec<BeforeDigestClosure> = Vec::new();

  let (mode, declared_mode) = command_declared_mode(
    options.mode,
    options.enter_horizontal,
    options.leave_horizontal,
    options.bounded,
    options.require_math,
    options.forbid_math,
  );

  if declared_mode.require_math {
    // (named as the command it reverts as, its `alias`, where it stands in for one: the Springer classes' `\vec` is
    // `\lx@sv@vec@boldmath`, and pdflatex's "Missing $ inserted" is the author's `\vec`'s; probe rev79b/ltext)
    let cs_name_cloned = options
      .alias
      .clone()
      .filter(|alias| alias.starts_with('\\') && alias.len() > 1)
      .unwrap_or_else(|| cs_name.clone());
    let require_math_closure = before_digest_simple!({ requireMath!(cs_name_cloned) });
    before_digest_closures.push(require_math_closure);
  }
  if declared_mode.forbid_math {
    let cs_name_cloned = cs_name;
    let forbid_math_closure = before_digest_simple!({ forbidMath!(cs_name_cloned) });
    before_digest_closures.push(forbid_math_closure);
  }
  if declared_mode.enter_horizontal {
    before_digest_closures.push(before_digest_simple!({
      enter_horizontal();
    }));
  }
  if declared_mode.leave_horizontal {
    before_digest_closures.push(before_digest_simple!({
      leave_horizontal()?;
    }));
  }
  if let Some(ref mode) = mode {
    let mode_clone = mode.clone();
    let begin_mode_closure = before_digest_simple!({
      begin_mode(&mode_clone)?;
    });
    before_digest_closures.push(begin_mode_closure);
  } else if declared_mode.bounded {
    let bgroup_closure = before_digest_simple!({
      bgroup();
    });
    before_digest_closures.push(bgroup_closure);
  }
  // DG: The situations with Fonts in Constructors appears rather complex?
  //  LaTeXML seems to currently rely on both the top-level "font" option but *also*
  //  has code checking for a second-tier "properties => { font => VALUE}" option
  //  Can we consolidate into a single, top-level, font handler?
  let declared_font = options.font.clone();
  match options.font {
    Some(FontDirective::Asset(chosen_font)) => {
      let merge_font_closure = before_digest_simple!({
        merge_font((*chosen_font).clone());
      });
      before_digest_closures.push(merge_font_closure);
    },
    Some(FontDirective::Closure(font_closure)) => {
      let execute_font_closure = before_digest_simple!({
        merge_font(font_closure(None)?);
      });
      before_digest_closures.push(execute_font_closure);
    },
    None => {},
  };
  before_digest_closures.extend(options.before_digest);

  let mut after_digest_closures: Vec<DigestionClosure> = options.after_digest;
  if let Some(ref mode_str) = mode {
    let mode_clone = mode_str.clone();
    let end_mode_closure: DigestionClosure = after_digest_simple!(_whatsit, {
      end_mode(&mode_clone)?;
    });
    after_digest_closures.push(end_mode_closure);
  } else if declared_mode.bounded {
    let egroup_closure: DigestionClosure = after_digest_simple!(_whatsit, {
      egroup()?;
    });
    after_digest_closures.push(egroup_closure);
  }

  let constructor = Constructor {
    cs,
    paramlist,
    replacement: compiled_replacement,
    before_digest: before_digest_closures,
    after_digest: after_digest_closures,
    before_construct: options.before_construct,
    after_construct: options.after_construct,
    nargs: options.nargs,
    alias: options.alias,
    sizer: infer_sizer(options.sizer.as_ref(), options.reversion.as_ref()),
    reversion: options.reversion,
    capture_body: options.capture_body,
    properties: options.properties,
    declared_mode: Some(declared_mode),
    font: declared_font,
    halign_primitive: options.halign_primitive,
    template: options.template,
    salvage_close: options.salvage_close,
    // outer
    // long
    ..Constructor::default()
  };
  install_definition(constructor, scope);

  if let Some(locked_key) = locked_key_opt {
    assign_value(&locked_key, true, Some(Scope::Global));
  }
}

/// `\UseHook{env/<name>/<point>}` as tokens, or `None` when `\UseHook` is not
/// defined (plain format): the LaTeX kernel fires these around every
/// environment (latex.ltx:15347/15362/15388/15391), from the lthooks store.
fn env_hook_invocation(name: &str, point: &str) -> Option<Tokens> {
  let use_hook = T_CS!("\\UseHook");
  lookup_meaning(&use_hook)?;
  let mut toks = vec![use_hook, T_BEGIN!()];
  toks.extend(ExplodeText!(format!("env/{name}/{point}")));
  toks.push(T_END!());
  Some(Tokens::new(toks))
}

/// Marks the frame of an environment whose `\end` hooks ran before its end constructor
/// (stomach.rs `end_command_form_before_enclosing_end`).
pub const END_HOOKS_RAN: &str = "lx@env@end@hooks@ran";

/// `\end{name}`'s hooks: the pre-`\AddToHook` `\AtEndEnvironment` store (`@environment@name@atend`, filled by
/// bindings: deluxetable's table end), then `\UseHook{env/name/end}` (latex.ltx:15386-15388) when it has code.
/// `end_hook` is that invocation if the caller built it already.
pub fn environment_end_hooks(name: &str, end_hook: Option<&Tokens>) -> Vec<Tokens> {
  let mut hooks = Vec::new();
  if let Some(code) = lookup_tokens(&s!("@environment@{name}@atend")) {
    hooks.push(code);
  }
  if env_hook_has_code(name, "end")
    && let Some(hook) = end_hook
      .cloned()
      .or_else(|| env_hook_invocation(name, "end"))
  {
    hooks.push(hook);
  }
  hooks
}

/// LaTeX's `\@ignorefalse` (latex.ltx:15251), which `\begin` and every inline formula run (:15354, :10577): the next
/// `\end` keeps the spaces after it. No flag, no change (plain TeX).
pub fn clear_ignore_flag() {
  let ignore = T_CS!("\\if@ignore");
  if x_equals(&ignore, &T_CS!("\\iftrue")) {
    let_i(&ignore, &T_CS!("\\iffalse"), Some(Scope::Global));
  }
}

/// `\begin`'s TeX record of the environment it opens, in its group: latex.ltx:15349-15351 `\def\@currenvir{#1}`
/// `\edef\@currenvline{\on@line}`. Perl (Package.pm:1927, latex_constructs.pool.ltxml:186-188) leaves `\@currenvline`
/// `\@empty`, so `\@badend` and a hook read no line (OXIDIZED_DESIGN_DIVERGENCES #1242). With it goes `\begin`'s
/// `\@ignorefalse` (:15354, [`clear_ignore_flag`]): an `\ignorespacesafterend` before an environment is not for its `\end`.
pub fn set_currenvir(body: Tokens) -> Result<()> {
  thread_local! {
    /// latex.ltx `\on@line`'s text before the number: " on input line ", letters and spaces.
    static ON_LINE_PREFIX: Vec<Token> = " on input line "
      .chars()
      .map(|c| match c {
        ' ' => T_SPACE!(),
        _ => Token::new(c.encode_utf8(&mut [0; 4]), Catcode::LETTER),
      })
      .collect();
  }
  def_macro(
    T_CS!("\\@currenvir"),
    None,
    Some(ExpansionBody::Tokens(body)),
    None,
  )?;
  clear_ignore_flag();
  let on_line = T_CS!("\\on@line");
  // The kernel's `\on@line` (sect13.rs) is built here, as its `\edef` gives it (an `Expand` per `\begin`
  // cost +0.6 % on 1,200 environments).
  let line = if x_equals(&on_line, &T_CS!("\\lx@kernel@on@line")) {
    let from_line = gullet::get_input_locator().from_line;
    let mut line = ON_LINE_PREFIX.with(Vec::clone);
    for digit in from_line.to_string().chars() {
      line.push(Token::new(digit.encode_utf8(&mut [0; 4]), Catcode::OTHER));
    }
    Some(Tokens::new(line))
  } else if lookup_meaning(&on_line).is_some() {
    Some(gullet::do_expand(Tokens::new(vec![on_line]))?)
  } else {
    None
  };
  if let Some(line) = line {
    def_macro(
      T_CS!("\\@currenvline"),
      None,
      Some(ExpansionBody::Tokens(line)),
      None,
    )?;
  }
  Ok(())
}

/// latex.ltx:15386 fires `env/#1/end` only `\IfHookEmptyTF`-guarded (an empty
/// hook must contribute nothing inside an alignment's last cell): the kernel's
/// own predicate, [`hook_has_code`].
pub fn env_hook_has_code(name: &str, point: &str) -> bool {
  hook_has_code(&format!("env/{name}/{point}"))
}

/// The three lthooks macro names for `hook`: labelled prop, toplevel, next-use.
fn hook_slot_names(hook: &str) -> (String, String, String) {
  (
    format!("\\g__hook_{hook}_code_prop"),
    format!("\\__hook_toplevel {hook}"),
    format!("\\__hook_next {hook}"),
  )
}

/// `\prop_if_empty:N` (expl3-code.tex:10450): a flat prop is empty when its
/// meaning is `\c_empty_prop`'s.
fn hook_prop_has_code(prop: &Token) -> bool {
  with_macro_body(prop, |body| match body {
    Some(body) => {
      with_macro_body(&T_CS!("\\c_empty_prop"), |empty| empty != Some(body)).unwrap_or(true)
    },
    None => true,
  })
  .unwrap_or(false)
}

/// Whether the kernel hook `hook` holds code: [`HookStore::has_code`].
/// Checks `l3_hooks_loaded()` first and probes with non-interning [`Token::try_cs`]
/// so checking an empty/undeclared hook never permanently interns 3 `SymStr`s.
pub fn hook_has_code(hook: &str) -> bool {
  if !l3_hooks_loaded() {
    return false;
  }
  let (prop, toplevel, next) = hook_slot_names(hook);
  Token::try_cs(prop).is_some_and(|tok| hook_prop_has_code(&tok))
    || Token::try_cs(toplevel).is_some_and(|tok| hook_slot_has_code(&tok))
    || Token::try_cs(next).is_some_and(|tok| hook_slot_has_code(&tok))
}

/// The slots lthooks keeps a hook's code in, named once (a hook read at every `\selectfont` keeps its own).
pub struct HookStore {
  prop:     Token,
  toplevel: Token,
  next:     Token,
}

impl HookStore {
  pub fn new(hook: &str) -> Self {
    let (prop, toplevel, next) = hook_slot_names(hook);
    HookStore {
      prop:     T_CS!(prop),
      toplevel: T_CS!(toplevel),
      next:     T_CS!(next),
    }
  }

  /// Build from already-pinned literal tokens (e.g. `T_CS!("...")`), safe
  /// across `arena::reset()` because `pin!` re-interns automatically.
  pub fn from_tokens(prop: Token, toplevel: Token, next: Token) -> Self {
    HookStore { prop, toplevel, next }
  }

  /// lthooks' `\hook_if_empty:nTF` (latex.ltx:6436-6448) read from its storage, no expansion: the labelled code
  /// (`\g__hook_<hook>_code_prop` not `\c_empty_prop`), the document's (`\__hook_toplevel <hook>`) and the next-use
  /// code (`\__hook_next <hook>`) — a slot holds code when it is a macro with a non-empty body
  /// (`\__hook_cs_if_empty:c`, :5688).
  pub fn has_code(&self) -> bool {
    if !l3_hooks_loaded() {
      return false;
    }
    hook_prop_has_code(&self.prop)
      || hook_slot_has_code(&self.toplevel)
      || hook_slot_has_code(&self.next)
  }
}

/// Whether `hook` holds a chunk labelled `label`: lthooks keeps labelled code in a flat prop (`\prop_if_in:cnTF`,
/// latex.ltx:5544), each entry `\__prop_pair:wn <label> \s__prop {<code>}` (expl3-code.tex:9873).
pub fn hook_has_labelled_code(hook: &str, label: &str) -> bool {
  if !l3_hooks_loaded() {
    return false;
  }
  let (pair, sep) = (T_CS!("\\__prop_pair:wn"), T_CS!("\\s__prop"));
  with_macro_body(&T_CS!(s!("\\g__hook_{hook}_code_prop")), |prop| {
    let Some(prop) = prop else {
      return false;
    };
    let mut entries = prop.split(|t| *t == pair).skip(1);
    entries.any(|entry| {
      let key = entry
        .iter()
        .take_while(|t| **t != sep)
        .map(|t| t.to_string())
        .collect::<String>();
      key == label
    })
  })
  .unwrap_or(false)
}

/// No L3 hook system (the plain/no-op format): no hook code anywhere.
fn l3_hooks_loaded() -> bool {
  with_meaning(&T_CS!("\\hook_if_empty:nTF"), |meaning| meaning.is_some())
}

/// lthooks' `\__hook_cs_if_empty:cF` (latex.ltx:5688-5699): `cs` is a macro with a non-empty body.
pub fn hook_slot_has_code(cs: &Token) -> bool {
  // (a macro whose body is Rust: code, by the safe answer)
  with_macro_body(cs, |body| body.is_none_or(|body| !body.is_empty())).unwrap_or(false)
}

/// `f` of a macro's body, borrowed (`None` when the body is a closure); `None` for anything else.
pub(crate) fn with_macro_body<R>(cs: &Token, f: impl FnOnce(Option<&[Token]>) -> R) -> Option<R> {
  with_meaning(cs, |meaning| match meaning {
    Some(Stored::Expandable(code)) => Some(match code.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => f(Some(body.unlist_ref())),
      Some(ExpansionBody::Closure(_)) => f(None),
      None => f(Some(&[])),
    }),
    _ => None,
  })
}

/// The tokens running the kernel hook `hook` as `\UseHook` (or, `once`, `\UseOneTimeHook`) does, or none when it has
/// no code: an empty `\UseHook` does nothing; an empty one-time hook only marks itself used (`\__hook_use_once_set:n`,
/// latex.ltx:6399-6411, so later code runs at once), which an already used one needs not. Not kept: the clear code
/// `\__hook_use_once:nn` leaves in an undeclared hook's next slot, which only `\IfHookEmptyTF` on it would see.
pub fn hook_use_tokens(hook: &str, once: bool) -> Vec<Token> {
  if !l3_hooks_loaded() {
    return Vec::new();
  }
  let has_code = hook_has_code(hook);
  // `\__hook_parse_label_default:nN` (:5174) rewrites a name with `./` or surrounding spaces: such a name takes
  // lthooks' own path
  let plain_name = !hook.contains("./") && hook != "." && hook.trim() == hook;
  if !has_code && plain_name {
    if !once || hook_used_once(hook) {
      return Vec::new();
    }
    let mut toks = vec![T_CS!("\\__hook_use_once_set:n"), T_BEGIN!()];
    toks.extend(ExplodeText!(hook));
    toks.push(T_END!());
    // Before the 2023-06-01 release `\__hook_use_once:n` (latex.ltx 2023:5511-5526) also clears the hook's slots, and
    // `\__hook_if_execute_immediately:n` asks that they exist: without them later code is stored and never run.
    if has_meaning(&T_CS!("\\__hook_use_once:n")) {
      toks.extend([T_CS!("\\__hook_use_once_clear:n"), T_BEGIN!()]);
      toks.extend(ExplodeText!(hook));
      toks.push(T_END!());
    }
    return toks;
  }
  let mut toks = vec![
    T_CS!(if once {
      "\\UseOneTimeHook"
    } else {
      "\\UseHook"
    }),
    T_BEGIN!(),
  ];
  toks.extend(ExplodeText!(hook));
  toks.push(T_END!());
  toks
}

/// `\__hook_if_execute_immediately:nTF` (latex.ltx:6421-6435): a one-time hook already used runs later code at once.
fn hook_used_once(hook: &str) -> bool {
  // (`\if:w I`: the slot's first token is the character `I`)
  let used = [T_LETTER!("I"), T_OTHER!("I")];
  with_macro_body(&T_CS!(s!("\\g__hook_{hook}_reversed_tl")), |body| {
    body.is_some_and(|body| body.first().is_some_and(|t| used.contains(t)))
  })
  .unwrap_or(false)
}

/// The TeX group an environment's begin code leaves open: its definition's
/// `tex_group`, unless a binding set `\begin{X}:tex_group` (a
/// [`TexGroup::as_str`] name) for the begin code a class or package gives it.
fn environment_tex_group(key: &str, declared: TexGroup) -> TexGroup {
  if lookup_value(key).is_none() {
    return declared;
  }
  TexGroup::from_name(&lookup_string(key)).unwrap_or(declared)
}

/// The commands that hold what TeX runs at the start of the display environment `name`, for `begin_mode_for`: `\X`, and
/// `\[` for `{displaymath}` (latex.ltx:15734 `\def\displaymath{\[}`). None in another mode.
fn display_begin_code(name: &str, mode: Option<&str>) -> Vec<Token> {
  match mode {
    Some("display_math") if name == "displaymath" => vec![T_CS!("\\displaymath"), T_CS!("\\[")],
    Some("display_math") => vec![T_CS!(s!("\\{name}"))],
    _ => Vec::new(),
  }
}

/// Defines an Environment that generates a specific XML fragment.
///
/// `compiled_replacement` is of the same form as for DefConstructor, but will generally include
/// reference to the `#body` property.
/// Upon encountering a `\begin{env}`:  the mode is switched, if needed, else a new group is opened;
/// then the environment name is noted; the beforeDigest hook is run.
/// Then the Whatsit representing the begin command (but ultimately the whole environment) is
/// created and the `after_digest_begin` hook is run.
/// Next, the body will be digested and collected until the balancing `\end{env}`.
/// Then, any `after_digest` hook is run, the environment is ended, finally the mode is ended or the
/// group is closed.  The body and `\end{env}` whatsit are added to the `\begin{env}`'s whatsit as
/// body and trailer, respectively.
pub fn def_environment(
  name: String,
  paramlist: Option<Parameters>,
  compiled_replacement: Option<ReplacementClosure>,
  mut options: ConstructorOptions,
) {
  // One environment, all or none of its names (`\begin{X}`, `\end{X}`, `\X`, `\endX`).
  if provide_only_declines(&T_CS!(s!("\\begin{{{name}}}"))) {
    return;
  }
  // This is for the common case where the environment is opened by \begin{env}
  let begin_name = s!("\\begin{{{name}}}");
  let end_name = s!("\\end{{{name}}}");
  let mut before_digest_env: Vec<BeforeDigestClosure> = Vec::new();

  // Perl Package.pm:1902: $mode = 'restricted_horizontal' if !$mode || ($mode eq 'text');
  // Environments ALWAYS have a mode — defaults to restricted_horizontal.
  // This means \end{env} always calls endMode(), never egroup().
  let modeless = options.mode.is_none();
  let mode = match options.mode.as_deref() {
    None | Some("text") => Some("restricted_horizontal".to_string()),
    _ => options.mode,
  };
  let declared_mode = DeclaredMode {
    mode:             mode.as_deref().map(arena::pin),
    enter_horizontal: options.enter_horizontal,
    leave_horizontal: options.leave_horizontal,
    bounded:          false,
    require_math:     options.require_math,
    forbid_math:      options.forbid_math,
    // an environment is a box by its begin code's group (`TexGroup::Box`, below), not by its mode
    restricted_box:   false,
  };

  if declared_mode.require_math {
    let require_name = begin_name.clone();
    let require_math_closure = before_digest_simple!({ requireMath!(require_name) });
    before_digest_env.push(require_math_closure);
  }
  if declared_mode.forbid_math {
    let forbid_name = begin_name.clone();
    let forbid_math_closure = before_digest_simple!({ forbidMath!(forbid_name) });
    before_digest_env.push(forbid_math_closure);
  }
  let begin_frame_end = T_CS!(end_name.as_str());
  let tex_group = options.tex_group;
  // A binding whose class or package redefines the environment's begin code
  // overrides the kind at run time (REVTeX 3's `figure` without `floats`).
  let tex_group_key = s!("\\begin{{{name}}}:tex_group");
  let begin_tex_group_key = tex_group_key.clone();
  let bgroup_closure = before_digest_simple!({
    bgroup();
    // This frame stands for the `\begingroup` of LaTeX's `\begin`
    // (latex.ltx:15355); a plain `\endgroup` meeting it ends the environment
    // by its `\end{X}` (stomach.rs `close_environment_frame`). Marked here,
    // before an `@atbegin` hook can open a group of its own above it: marked
    // after the hook, 2001.02707's `\AtBeginEnvironment{defn}{\begin{samepage}}`
    // put the marker on samepage's group and its errors rose 27 -> 77.
    assign_frame_value_sym(crate::pin!("lx@env@begin@end"), begin_frame_end);
    let kind = environment_tex_group(&begin_tex_group_key, tex_group);
    if kind != TexGroup::None {
      assign_frame_value_sym(crate::pin!("lx@env@tex@group"), kind.as_str());
    }
  });
  before_digest_env.push(bgroup_closure);
  // latex.ltx:15349-15351 `\begin` defines `\@currenvir` and `\@currenvline` in its group BEFORE
  // `\UseHook{env/#1/begin}`, so a begin hook (etoolbox's `\AtBeginEnvironment` too) reads its own environment's
  // name; Perl Package.pm:1919-1927 digests `@atbegin` first (KNOWN_PERL_ERRORS #1405). LaTeXML's
  // `current_environment` stays with the mode, below: it names the frame the mode is begun in, which may be a group
  // a hook left open (2001.02707's `\AtBeginEnvironment{thm}{\begin{samepage}}`).
  let env_name = name.clone();
  let currenvir_closure = before_digest_simple!({
    // Perl Package.pm:1927 `DefMacroI('\@currenvir', undef, $name)` — the
    // string body is TokenizeInternal'd into CHARACTER tokens (= latex.ltx:15350
    // `\def\@currenvir{#1}`), so `\ifx\reserved@a\@currenvir` comparisons
    // (`\@checkend` latex.ltx:15394, collectbox:208, storebox:36, nag:258,
    // powerdot:529 …) see the same token list as a `\def\reserved@a{center}`.
    // A single multi-char T_LETTER stringified right but never `\ifx`-matched.
    set_currenvir(mouth::tokenize_internal(TeXString::assembled(
      env_name.clone(),
    )))?;
  });
  before_digest_env.push(currenvir_closure);
  let atbegin_key = s!("@environment@{name}@atbegin");
  // latex.ltx:15362 `\UseHook{env/#1/begin}` inside the group (the
  // kernel's lthooks store); the `@environment@…` PushValue store is
  // etoolbox's. `\UseHook` exists only under the LaTeX format.
  let begin_hook_tokens = env_hook_invocation(&name, "begin");
  let begin_hook_name = name.clone();
  let atbegin_hook_closure = before_digest_simple!({
    let mut boxes = Vec::new();
    if let Some(b) = lookup_tokens(&atbegin_key) {
      boxes.push(digest_hook_code(b.unlist())?);
    }
    if let Some(hook) = begin_hook_tokens.clone()
      && env_hook_has_code(&begin_hook_name, "begin")
    {
      boxes.push(digest_hook_code(hook.unlist())?);
    }
    boxes
  });

  before_digest_env.push(atbegin_hook_closure);
  if declared_mode.enter_horizontal {
    before_digest_env.push(before_digest_simple!({
      enter_horizontal();
    }));
  }
  if declared_mode.leave_horizontal {
    before_digest_env.push(before_digest_simple!({
      leave_horizontal()?;
    }));
  }
  // Perl Package.pm line 1908: beginMode($mode, 1) — noframe=1 since bgroup already pushed. A begin hook that leaves
  // a group open (2001.02707's `\AtBeginEnvironment{thm}{\begin{samepage}}`, closed by `\AtEndEnvironment`) is on
  // top by now: the mode goes to the environment's own frame, below it, as `\endX`'s place after `env/X/end`
  // (latex.ltx:15386-15390) needs; Perl binds it in the hook's group (KNOWN_PERL_ERRORS #1409, OD #1248). A math
  // mode stays on top: its TeX math group opens inside the hook's.
  let begin_code = display_begin_code(&name, mode.as_deref());
  if let Some(ref mode) = mode {
    let bmode = mode.clone();
    let mode_end = T_CS!(end_name.as_str());
    let env_name = name.clone();
    let begin_code = begin_code.clone();
    let mode_closure = before_digest_simple!({
      // A mode-less body is in TeX in the mode the environment was begun in: recorded beside its restricted
      // horizontal mode, for `\[`/`$$` (`display_bound_vertical`; setspace's `{onehalfspace}`, 2004.04426).
      let enclosing = modeless.then(display_bound_vertical);
      let frame = begin_mode_under_hook_groups(&bmode, &mode_end, &begin_code)?;
      if let Some(enclosing) = enclosing {
        bind_value_in_frame(DISPLAY_BOUND, frame, Stored::Bool(enclosing));
      }
      // With the mode: `\end{X}` checks it after the end hook closed the hook's group.
      bind_value_in_frame(
        "current_environment",
        frame,
        Stored::String(arena::pin(&env_name)),
      );
    });
    before_digest_env.push(mode_closure);
  }

  match options.font {
    Some(FontDirective::Asset(chosen_font)) => {
      // Perf: capture Rc<Font> directly; closure borrows through it.
      // Previously: `(*chosen_font).clone()` cloned the Font per invocation.
      let merge_font_closure = before_digest_simple!({
        merge_font_ref(&chosen_font);
      });
      before_digest_env.push(merge_font_closure);
    },
    Some(FontDirective::Closure(font_closure)) => {
      let execute_font_closure = before_digest_simple!({
        merge_font(font_closure(None)?);
      });
      before_digest_env.push(execute_font_closure);
    },
    None => {},
  }
  // Clone before_digest so the bare `\name` form can run the same
  // user-supplied hooks. Perl Package.pm L1949-1969 states that the bare
  // form (entered e.g. via `\csname env\endcsname` or by another macro
  // expanding to `\env[…]`) "gets the same hook pipeline as \begin{FOO}" —
  // including the user's `beforeDigest`. sidecap's `\SCfigure[…]` → `\figure[…]`
  // is the canonical trigger: without this, `beforeFloat('figure')` never
  // fires, `\@captype` stays undefined, and nested `\caption` cascades as
  // "outside any known float".
  let bare_before_digest = options.before_digest.clone();
  before_digest_env.extend(options.before_digest);

  // Clone fields needed for the bare \name constructor (Perl Package.pm lines 1949-1969)
  // before they are moved into the \begin{name} constructor below.
  let bare_after_digest_begin = options.after_digest_begin.clone();
  // An environment whose begin code opens a box group (`\setbox\@tempboxa\vbox\bgroup`, a minipage) is a TeX box: the
  // first element its constructor opens is marked for a frontmatter field's print (`document::FIELD_BOX_PROPERTY`,
  // OXIDIZED_DESIGN #715), unless the binding's run-time kind says otherwise. The field-ink gate first: the kind is a
  // State lookup, for every such body (review r5 finding 3).
  if tex_group == TexGroup::Box {
    let box_key = tex_group_key.clone();
    options.after_digest_body.insert(
      0,
      after_digest_simple!(whatsit, {
        if crate::document::field_box_marks_live()
          && environment_tex_group(&box_key, TexGroup::Box) == TexGroup::Box
        {
          crate::document::field_box_whatsit(whatsit);
        }
      }),
    );
  }
  let bare_after_digest_body = options.after_digest_body.clone();
  let bare_before_construct = options.before_construct.clone();
  let bare_after_construct = options.after_construct.clone();
  let bare_sizer = options.sizer.clone();
  let bare_reversion = options.reversion.clone();
  let bare_alias = options.alias.clone();
  // (an `\X` that reverts as `\begin{X}`, a theorem's, has its `\endX` revert as `\end{X}`)
  let bare_end_reverts = bare_alias.is_some().then(|| end_name.clone());

  let push_frame_closure = Rc::new(|_document: &mut Document, _whatsit: &Whatsit| {
    push_frame();
    Ok(())
  });
  let mut before_construct_with_frame: Vec<ConstructionClosure> = vec![push_frame_closure];
  before_construct_with_frame.extend(options.before_construct);

  let mut after_construct_with_frame: Vec<ConstructionClosure> = options.after_construct;

  let pop_frame_closure = Rc::new(|_document: &mut Document, _whatsit: &Whatsit| {
    pop_frame()?;
    Ok(())
  });
  after_construct_with_frame.push(pop_frame_closure);

  // Perl Package.pm L1908-1912: "in pure LaTeX would usually have expanded to \env
  // and would have skipped spaces before parsing args, if any."
  // Prepend SkipSpaces parameter when the environment has arguments.
  let paramlist_skips = match paramlist {
    Some(ref pl) if pl.get_num_args() > 0 => {
      let skip_spaces_param = Parameter {
        novalue: true,
        name: pin!("SkipSpaces"),
        spec: pin!("SkipSpaces"),
        reader: Rc::new(|_inner, _extra| {
          gullet::skip_spaces()?;
          Ok(ArgWrap::None)
        }),
        ..Parameter::default()
      };
      let mut params = vec![skip_spaces_param];
      params.extend(pl.get_parameters().iter().cloned());
      Some(Parameters::new(params))
    },
    _ => paramlist.clone(),
  };

  let begin_name_constructor = Rc::new(Constructor {
    origin:            crate::definition::origin::current_origin(),
    cs:                T_CS!(begin_name),
    paramlist:         paramlist_skips,
    replacement:       compiled_replacement.clone(),
    nargs:             options.nargs,
    before_digest:     before_digest_env,
    after_digest:      options.after_digest_begin,
    after_digest_body: options.after_digest_body,
    before_construct:  before_construct_with_frame,
    // Curiously, it's the \begin whose afterConstruct gets called.
    after_construct:   after_construct_with_frame,
    capture_body:      true,
    properties:        options.properties.clone(),
    // (defined $options{reversion} ? (reversion => $options{reversion}) : ()),
    // (defined $sizer ? (sizer => $sizer) : ()),
    // ), $options{scope});
    sizer:             infer_sizer(options.sizer.as_ref(), options.reversion.as_ref()),
    reversion:         options.reversion,
    alias:             options.alias,
    declared_mode:     Some(declared_mode),
    font:              None,
    halign_primitive:  false,
    template:          None,
    salvage_end:       Some((T_CS!(end_name.as_str()), options.after_digest.clone())),
    salvage_close:     options.salvage_close.clone(),
  });
  install_definition(begin_name_constructor, options.scope);

  let mut after_digest_env = options.after_digest.clone();
  let name_clone = name.clone();
  let end_name_clone = end_name.clone();
  let unexpected_end_closure = after_digest_simple!(_whatsit, {
    let env = lookup_string_from_sym(crate::pin!("current_environment"));
    if env.is_empty() || name_clone != env {
      // Perl Package.pm:1946-1947: message has a trailing `;`, and the
      // open-environment list is introduced by "Current are:" (with colon).
      let message1 = s!("Can't close environment {};", name_clone);
      let message2 = s!(
        "Current are: {}",
        with_stacked_values_sym(crate::pin!("current_environment"), |vals| vals
          .iter()
          .map(|x| s!("{:?}", x))
          .collect::<Vec<String>>()
          .join(", "))
      );
      Error!("unexpected", end_name_clone, message1, message2);
    }
    Ok(Vec::new())
  });
  after_digest_env.push(unexpected_end_closure);

  match mode {
    Some(ref emode) => {
      let emode = emode.clone();
      let own_end = T_CS!(end_name.as_str());
      let own_name = name.clone();
      let emode_closure = Rc::new(move |_whatsit: &mut Whatsit| {
        // `\end{X}` over a `\begingroup` the class opened inside X (raa.cls:322-349): it closes that group and X,
        // and X's group stays for the class's `\endgroup` (stomach.rs `end_environment_over_plain_groups`).
        if end_environment_over_plain_groups(&own_name, own_end)? {
          return Ok(Vec::new());
        }
        // Perl Package.pm L1961-1962:
        //   # Switch mode (w/stack frame pop), OR egroup
        //   ($mode ? (sub { $_[0]->endMode($mode) }) : sub { $_[0]->egroup; }),
        // endMode(mode) with no second arg defaults to noframe=0 — it DOES
        // pop a frame. This pairs with L1902's `bgroup` + L1908's
        // `beginMode($mode, 1)` (noframe=1, no push) on the begin side:
        // bgroup pushes exactly one frame, beginMode writes MODE/BOUND_MODE
        // Local into that frame, endMode pops the frame and reverts.
        end_mode_and_group(&emode)?;
        Ok(Vec::new())
      });
      after_digest_env.push(emode_closure);
    },
    None => {
      let egroup_closure = Rc::new(|_whatsit: &mut Whatsit| {
        egroup()?;
        Ok(Vec::new())
      });
      after_digest_env.push(egroup_closure);
    },
  };

  let (mut before_digest_for_endenv, before_digest_end_clone) = {
    let cloned = options.before_digest_end.clone();
    (options.before_digest_end, cloned)
  };
  // latex.ltx:15386-15388 `\UseHook{env/#1/end}` inside the group before
  // `\end#1`.
  let end_hook_tokens = env_hook_invocation(&name, "end");
  let end_hook_name = name.clone();
  let atend_hook_closure = before_digest_simple!({
    // `\end`'s hooks (latex.ltx:15386-15393) never run when a plain
    // `\endgroup` closed `\begin`'s group (stomach.rs `close_environment_frame`),
    // and ran already when a command-form environment left open in it was ended first.
    if environment_ended_by_group() || environment_end_hooks_ran() {
      Vec::new()
    } else {
      // Read as input: an `\egroup` closing the begin hook's `\bgroup` ends no digestion (`stomach::digest_hook_code`).
      environment_end_hooks(&end_hook_name, end_hook_tokens.as_ref())
        .into_iter()
        .map(|hook| digest_hook_code(hook.unlist()))
        .collect::<Result<Vec<_>>>()?
    }
  });
  before_digest_for_endenv.push(atend_hook_closure);

  let end_envname_constructor = Rc::new(Constructor {
    cs: T_CS!(end_name),
    replacement: None,
    paramlist: None,
    before_digest: before_digest_for_endenv,
    after_digest: after_digest_env,
    ..Constructor::default() // TODO ? fill in missing ones
  });
  install_definition(end_envname_constructor, options.scope);

  // For the uncommon case opened by \csname env\endcsname
  // Perl Package.pm lines 1949-1969: \FOO gets the same hook pipeline as \begin{FOO}
  let mut before_digest_bare: Vec<BeforeDigestClosure> = Vec::new();
  // The bare `\X` opens no TeX group (latex.ltx:15346-15355: only `\begin`
  // does), so this frame is LaTeXML's alone; a `}` or `\endgroup` of an
  // enclosing group meeting it ends the environment by its `\endX` first
  // (stomach.rs `close_environment_frame`): the binding's own, under a private name, since a document's `\endX`
  // (`\def\endremark{\vspace{1ex}}` beside a wrapped `\remark`, 1907.13475) closes nothing.
  let bare_frame_end = super::macro_environment::environment_end(&name);
  let bare_end_alias = bare_frame_end;
  let bare_frame_shown_end = T_CS!(s!("\\end{}", &name));
  // (and any bare start as the document knows it, `\X`, whatever name the start was reached by)
  let bare_frame_shown = T_CS!(s!("\\{}", &name));
  let bare_mode = mode.clone().unwrap_or_default();
  before_digest_bare.push(before_digest_simple!({
    let kind = environment_tex_group(&tex_group_key, tex_group);
    // In the group `\begin` opened it begins its mode there, as `\begin{X}` does (`stomach::begin_group`); in another
    // group, or with a TeX group of its own, in its own frame.
    let begun = begin_group().filter(|end| {
      kind == TexGroup::None && environment_frame_under_hook_groups(end, &bare_mode).is_some()
    });
    if begun.is_none() {
      bgroup();
    }
    if declared_mode.enter_horizontal {
      enter_horizontal();
    }
    if declared_mode.leave_horizontal {
      leave_horizontal()?;
    }
    // (by the name called: an `\oldeq` saved from `\equation` is LaTeX's, whatever a file made of `\equation` since)
    let mut begin_code = begin_code.clone();
    if let (Some(name), Some(called)) = (begin_code.first_mut(), get_current_token()) {
      *name = called;
    }
    let frame = match &begun {
      Some(end) => begin_mode_under_hook_groups(&bare_mode, end, &begin_code)?,
      None => {
        begin_mode_for(&bare_mode, true, &begin_code)?;
        0
      },
    };
    for (key, token) in [
      ("lx@env@bare@end", bare_frame_end),
      ("lx@env@bare@end@shown", bare_frame_shown_end),
      ("lx@env@bare@shown", bare_frame_shown),
    ] {
      bind_value_in_frame(key, frame, Stored::Token(token));
    }
    if kind != TexGroup::None {
      assign_frame_value_sym(crate::pin!("lx@env@tex@group"), kind.as_str());
    }
    if begun.is_some() {
      begin_body_in_frame(frame);
    }
  }));
  // Perl Package.pm L1949-1969: bare `\name` runs the same user beforeDigest
  // hooks as `\begin{name}` (e.g. beforeFloat for `{figure}`). Order matters:
  // bgroup + mode have already been pushed; the user hooks come last, mirroring
  // the `\begin{name}` pipeline.
  before_digest_bare.extend(bare_before_digest);
  let push_frame_bare = Rc::new(|_document: &mut Document, _whatsit: &Whatsit| {
    push_frame();
    Ok(())
  });
  let pop_frame_bare = Rc::new(|_document: &mut Document, _whatsit: &Whatsit| {
    pop_frame()?;
    Ok(())
  });
  // Perl: \name gets the same afterDigest, afterDigestBody, beforeConstruct, afterConstruct,
  // sizer, reversion, alias as \begin{name}
  let mut before_construct_bare: Vec<ConstructionClosure> = vec![push_frame_bare];
  before_construct_bare.extend(bare_before_construct);
  let mut after_construct_bare: Vec<ConstructionClosure> = bare_after_construct;
  after_construct_bare.push(pop_frame_bare);
  let name_constructor = Rc::new(Constructor {
    origin: crate::definition::origin::current_origin(),
    cs: T_CS!(s!("\\{}", &name)),
    paramlist,
    replacement: compiled_replacement,
    nargs: options.nargs,
    capture_body: true,
    properties: options.properties.clone(),
    before_digest: before_digest_bare,
    after_digest: bare_after_digest_begin,
    after_digest_body: bare_after_digest_body,
    before_construct: before_construct_bare,
    after_construct: after_construct_bare,
    sizer: infer_sizer(bare_sizer.as_ref(), bare_reversion.as_ref()),
    reversion: bare_reversion,
    alias: bare_alias,
    declared_mode: Some(declared_mode),
    font: None,
    halign_primitive: false,
    template: None,
    salvage_end: Some((T_CS!(s!("\\end{}", &name)), options.after_digest.clone())),
    salvage_close: options.salvage_close.clone(),
  });
  install_definition(name_constructor, options.scope);
  let end_name = s!("\\end{}", &name);
  let mut after_digest_end = options.after_digest;
  // Perl Package.pm lines 1970-1975: \endFOO calls endMode if mode was specified
  match mode {
    Some(ref emode) => {
      let emode = emode.clone();
      // The frames a bare `\endFOO` may end are environments' frames: a bare `\X`'s (marked `lx@env@bare@end`), a
      // `\begin{X}`'s (`lx@env@begin@end`), or one a group's end handed back (`lx@env@ended@by@group`, stomach.rs
      // `close_environment_frame`) — any environment's, not only FOO's: amsmath ends a `\equation*` display with
      // `\endequation` (tcolorbox's `ams equation*`, tcbtheorems.code.tex:301; 2211.17024), and `end_mode` still checks the
      // mode. A frame no environment opened is left alone, with one Warning: LaTeX's `\endquotation` is
      // `\endlist`/`\endtrivlist` (latex.ltx), no group work, so an IEEE Open Journal `\IEEEkeywords` box's
      // `\vbox\bgroup … \par\endquotation\egroup` (ieeetmlcn.cls:3711-3715) must not lose the box's frame — ending the
      // mode there made the box reader read the whole body into the box (2301.00752, 2602.19492; 54 papers). Perl ends
      // the mode there too (an Error, content kept; KNOWN_PERL_ERRORS #674, OD #584). Guard:
      // `perfect_kernel_batch66t::bare_end_without_its_begin_keeps_the_box`.
      let own_end = end_name.clone();
      after_digest_end.push(Rc::new(move |_whatsit: &mut Whatsit| {
        end_command_environment(&emode, T_CS!(own_end.as_str()))?;
        Ok(Vec::new())
      }));
    },
    None => {
      // No mode specified — no egroup needed for this simplified closer.
      // (The \end{FOO} constructor already handles egroup.)
    },
  };

  // Perl Package.pm lines 1970-1975: \endFOO has beforeDigestEnd + afterDigest + endMode
  let end_cs = T_CS!(end_name);
  let end_name_constructor = Constructor {
    cs: end_cs,
    paramlist: None,
    replacement: None,
    alias: bare_end_reverts,
    before_digest: before_digest_end_clone,
    after_digest: after_digest_end,
    ..Constructor::default()
  };
  install_definition(Rc::new(end_name_constructor), options.scope);
  let_i(&bare_end_alias, &end_cs, options.scope);
  let start_cs = T_CS!(s!("\\{}", &name));
  let_i(
    &super::macro_environment::environment_start(&name),
    &start_cs,
    options.scope,
  );

  if options.locked {
    super::macro_environment::lock_environment(&name);
  }
}

//======================================================================
// Support for XMDual

// Perhaps it would be better to use a label(-like) indirection here,
// so all ID's can stay in the desired format?
pub fn get_xmarg_id() -> Result<Tokens> {
  // `@lx@xmarg` is an internal-only counter (no user-visible
  // counters nest inside it), so `noreset: true` skips the
  // `\cl@@lx@xmarg` nested-reset probe — the same observation as
  // in xmath_helpers::get_xm_arg_id.
  step_counter("@lx@xmarg", true)?;
  def_macro(
    T_CS!("\\@@lx@xmarg@ID"),
    None,
    Tokens!(Explode!(
      lookup_register("\\c@@lx@xmarg", Vec::new())?
        .unwrap()
        .value_of()
    )),
    Some(ExpandableOptions {
      scope: Some(Scope::Global),
      ..ExpandableOptions::default()
    }),
  )?;
  gullet::do_expand(T_CS!("\\the@lx@xmarg@ID"))
}

type ArgsUnpacked = Vec<Option<Tokens>>;
/// Flesh out two dual (mathematical) forms of a given list of arguments.
///
/// Given a list of Tokens (to be expanded into mathematical objects)
/// return two lists
///   (1) The Tokens' wrapped in an XMAarg, with an ID added
///   (2) a corresponding list of Tokens creating XMRef's to those IDs
///
/// Ah, but there are complications!!!
/// On the one hand, arguments may be hidden, never appearing on the presentation side
/// (all will be passed to the content side); This argues for putting the XMArg's on the content
/// side. OTOH, they ought to be on the presentation side, so that they can be expanded & digested
/// in the proper context they will be presented, and pick up all the styling (font size,
/// displaystyle..) I don't know how to work around the latter, so we'll put args on the
/// presentation side, UNLESS they are hidden, in which case they'll be on the content side.
/// So, how do we know if they're hidden? We'll scan the presentation for #\d, that's how!
pub fn dualize_arglist(
  presentation: &str,
  args: Vec<Option<Tokens>>,
) -> Result<(ArgsUnpacked, ArgsUnpacked)> {
  let mut used = HashMap::default();
  for cap in ARG_HOLE.captures_iter(presentation) {
    // Get the args that were actually used!
    let argi = cap.get(1).unwrap().as_str();
    let entry = used.entry(argi.parse::<usize>().expect(argi)).or_insert(0);
    *entry += 1;
  }
  let mut cargs = Vec::new();
  let mut pargs = Vec::new();
  for (index, arg_opt) in args.into_iter().enumerate() {
    match arg_opt {
      None => {
        pargs.push(None);
        cargs.push(None);
      },
      Some(arg) if arg.unlist_ref().is_empty() => {
        pargs.push(Some(arg.clone()));
        cargs.push(Some(arg));
      },
      Some(arg_toks) => {
        if used.get(&(1 + index)).unwrap_or(&0) > &0 {
          // used in presentation?
          let id = get_xmarg_id()?;
          pargs.push(Some(Tokens!(
            T_CS!("\\lx@xmarg"),
            T_BEGIN!(),
            id.clone().unlist(),
            T_END!(),
            T_BEGIN!(),
            arg_toks.unlist(),
            T_END!()
          ))); // put XMArg in presentation
          cargs.push(Some(Tokens!(
            T_CS!("\\lx@xmref"),
            T_BEGIN!(),
            id.unlist(),
            T_END!()
          )));
        } else {
          // Hidden arg, put XMArg in content.
          let id = get_xmarg_id()?;
          cargs.push(Some(Tokens!(
            T_CS!("\\lx@xmarg"),
            T_BEGIN!(),
            id.clone().unlist(),
            T_END!(),
            T_BEGIN!(),
            arg_toks.unlist(),
            T_END!()
          )));
          pargs.push(Some(Tokens!(
            T_CS!("\\lx@xmref"),
            T_BEGIN!(),
            id.unlist(),
            T_END!()
          )));
        }
      },
    }
  }
  Ok((cargs, pargs))
}

/// A DefMath presentation, Perl `DefMathI`'s `$presentation`: TeX source text, tokenized at
/// definition, or the tokens a binding built (amsopn's `Invocation(T_CS('\operatorname'), $star,
/// $text)`), which keep their catcodes and are dispatched on them (Package.pm:1650-1661).
pub enum MathPresentation {
  Text(String),
  Tokens(Tokens),
}
impl From<String> for MathPresentation {
  fn from(text: String) -> Self { MathPresentation::Text(text) }
}
impl From<&str> for MathPresentation {
  fn from(text: &str) -> Self { MathPresentation::Text(text.to_string()) }
}
impl From<Tokens> for MathPresentation {
  fn from(tokens: Tokens) -> Self { MathPresentation::Tokens(tokens) }
}

/// Define a Mathematical symbol or function.
///
/// There are two sets of cases:
///  (1) If the presentation appears to be TeX code, we create an XMDual,
/// since the presentation may end up with structure, etc.
///  (2) But if the presentation is a simple string, or unicode,
/// it is just the content of the symbol; even if the function takes arguments.
// ALSO
//  arrange that the operator token gets cs="$cs"
// ALSO
//  Possibly some trick with SUMOP/INTOP affecting limits ?
//  Well, not exactly, but....
// HMM.... Still fishy.
// When to make a dual ?
// If the $presentation seems to be TeX (ie. it involves #1... but not ONLY!)
pub fn def_math(
  cs: Token,
  paramlist: Option<Parameters>,
  presentation: impl Into<MathPresentation>,
  mut options: MathPrimitiveOptions,
) -> Result<()> {
  if provide_only_declines(&cs) {
    return Ok(());
  }
  let presentation_in = presentation.into();
  // Perl compares the name with the presentation as a string (`$name eq $presentation`, a Tokens
  // presentation stringified).
  let presentation = match &presentation_in {
    MathPresentation::Text(text) => text.clone(),
    MathPresentation::Tokens(tokens) => tokens.to_string(),
  };
  // Can't defer parsing parameters since we need to know number of args!
  // $paramlist = parseParameters($paramlist, $cs) if defined $paramlist && !ref $paramlist;

  let nargs = match paramlist {
    Some(ref plist) => plist.get_num_args(),
    None => 0,
  };
  let csname = cs.with_str(ToString::to_string);
  let name_opt = {
    let name = match options.name {
      Some(ref name) => Cow::Owned(name.to_owned()),
      None => {
        let mut inferred_name = match options.alias {
          Some(ref alias) => Cow::Owned(alias.to_owned()),
          None => Cow::Borrowed(&csname),
        };
        if inferred_name.starts_with('\\') {
          inferred_name = Cow::Owned(inferred_name.replacen('\\', "", 1))
        }
        inferred_name
      },
    };
    let meaning_check = options
      .meaning
      .as_ref()
      .map_or_else(|| Cow::Owned(String::new()), Cow::Borrowed);
    // Perl `$name eq $presentation`: a Tokens presentation stringifies to its object address,
    // so only a text presentation can equal the name (Package.pm:1628-1632).
    let same_as_presentation =
      matches!(&presentation_in, MathPresentation::Text(text) if *text == *name);
    if same_as_presentation || (name.is_empty()) || *name == *meaning_check {
      None
    } else {
      Some(name.into_owned())
    }
  };
  options.name = name_opt;
  if nargs == 0 && options.role.is_none() {
    options.role = Some(String::from("UNKNOWN"))
  }
  if nargs > 0 && options.operator_role.is_none() {
    options.operator_role = Some(String::from("UNKNOWN"))
  }
  if options.hide_content_reversion {
    options.revert_as = Some(Cow::Borrowed("context"));
  }
  // A symbol keeps the number of the `\mathchardef` it displaces (the dump's `\partial` is 320), so `\number\partial`
  // is TeX's (tex.web §413). Perl's symbol has none (Package.pm:1617-1669; OXIDIZED_DESIGN_DIVERGENCES #1292).
  if nargs == 0 && options.mathcode.is_none() {
    options.mathcode = crate::definition::math_primitive::math_code_meaning(&cs);
  }

  let locked = options.locked;
  // Store some data for introspection
  // defmath_introspective(cs, paramlist, presentation, options);

  // If single character, handle with a rewrite rule
  if csname.len() == 1 {
    let mut math_attr_hash: HashMap<String, String> = HashMap::default();
    transfer_opt_default!(name, options, math_attr_hash);
    transfer_opt_default!(meaning, options, math_attr_hash);
    transfer_opt_default!(omcd, options, math_attr_hash);
    transfer_opt_default!(decl_id, options, math_attr_hash);
    transfer_opt_default!(role, options, math_attr_hash);
    transfer_opt_default!(replace, options, math_attr_hash);
    transfer_opt_default!(mathstyle, options, math_attr_hash);
    transfer_opt_default!(stretchy, options, math_attr_hash);
    assign_value(
      &s!("math_token_attributes_{}", csname),
      math_attr_hash,
      Some(Scope::Global),
    );
  }
  // If the macro involves arguments,
  // we will create an XMDual to separate simple content application
  // from the (likely) convoluted presentation. Perl Package.pm:1650-1653: a string presentation
  // naming an argument or a control sequence, or tokens holding an argument or `#`.
  else if match &presentation_in {
    MathPresentation::Text(text) => HAS_ARG_OR_CS.is_match(text),
    MathPresentation::Tokens(tokens) => tokens
      .unlist_ref()
      .iter()
      .any(|t| matches!(t.get_catcode(), Catcode::ARG | Catcode::PARAM)),
  } {
    let presentation = match presentation_in {
      MathPresentation::Tokens(tokens) => tokens.untex(),
      MathPresentation::Text(text) => text,
    };
    def_math_dual(cs, paramlist, presentation, options)?;
  }
  // Perl Package.pm:1656-1660: no arguments, but tokens naming control sequences (presumably with
  // internal structure) — the presentation is wrapped to carry the semantic attributes.
  else if let MathPresentation::Tokens(tokens) = &presentation_in
    && tokens.unlist_ref().iter().any(Token::is_executable)
  {
    def_math_wrapped(cs, tokens.clone(), options)?;
  }
  // EXPERIMENT: Introduce an intermediate case for simple symbols
  // Define a primitive that will create a Box with the appropriate set of XMTok attributes.
  else if nargs == 0 && !options.has_complex_option() {
    def_math_primitive(cs, paramlist, presentation, options);
  } else {
    def_math_constructor(cs, paramlist, presentation, options)?;
  }
  if locked {
    assign_value(&format!("{csname}:locked"), true, Some(Scope::Global));
  }
  Ok(())
}

/// Transfers the common MathPrimitive options to a (ideally freshly instantiated) Constructor.
fn transfer_common_constructor_options(
  cs: &Token,
  presentation: &str,
  options: MathPrimitiveOptions,
  cons: &mut Constructor,
) {
  let cs_str = cs.with_str(ToString::to_string);
  let mut properties = options.to_hash_stored();
  // (an accent's glyph, `accent`, which its token prints over or under its base: Rust only, for the readers of what a
  // digested mark prints — `\bar{\dag}` is no `\dag`, the frontmatter label keys, latexml_engine
  // `util_text::accent_combining_form`)
  if options.is_accent() {
    properties.insert("accent", Stored::from(presentation.to_string()));
    if let Some(code) = options.mathcode {
      properties.insert(accent::ACCENT_CODE, Stored::Int(i64::from(code)));
    }
  }
  cons.alias = Some(options.alias.unwrap_or_else(|| cs_str.clone()));
  if let Some(sizer) = infer_sizer(options.sizer.as_ref(), options.reversion.as_ref()) {
    cons.sizer = Some(sizer);
  }
  if let Some(reversion) = options.reversion {
    cons.reversion = Some(reversion);
  }
  //
  // before_digest
  //
  // Perl's DefMath constructors all begin with `requireMath($cs)` (Package.pm:1706), which warns
  // `unexpected:<cs>` outside math (Package.pm:1069-1073). The symbols safe in text are boxes, not
  // constructors (Package.pm:1665; `MathPrimitiveOptions::has_complex_option`): a gate on
  // `require_math` here hid every DefMath warning, while the over-emission it was added for
  // (witness 0802.3360, `\hbox to 40pt{\rightarrowfill}`) came from `\rightarrowfill`, which has
  // `stretchy`, wrongly being a constructor.
  let declared_mode = DeclaredMode {
    bounded: !options.nogroup,
    require_math: true,
    ..DeclaredMode::default()
  };
  cons.declared_mode = Some(declared_mode);
  let mut before_digest_closures: Vec<BeforeDigestClosure> = vec![before_digest_simple!({
    requireMath!(cs_str);
  })];
  if declared_mode.bounded {
    before_digest_closures.push(before_digest_simple!({
      bgroup();
    }));
  }
  // A Warning raised where the box is printed (`absorb_warning`, an undecodable glyph's): its position is the
  // gullet's here, as the arguments are about to be read (the one a simple symbol's Tbox carries as its locator),
  // recorded in the constructor's group and moved onto the whatsit after digestion, for the document to raise it at
  // (core `document::ABSORB_WARNING_LOCATOR_PROPERTY`). Not the whatsit's own locator: that is `--source-map`'s.
  // Witness 1902.03183 (newtxsf's `\bar`, `\dot`).
  let records_absorb_locator = options.absorb_warning.is_some();
  if records_absorb_locator {
    before_digest_closures.push(before_digest_simple!({
      assign_value(
        crate::document::ABSORB_WARNING_LOCATOR_PROPERTY,
        Stored::from(gullet::get_locator()),
        Some(Scope::Local),
      );
    }));
  }
  // Perl Package.pm:1708: `MergeFont(%{ $options{font} })` inside the group just opened.
  if let Some(font) = options.font {
    before_digest_closures.push(before_digest_simple!({
      merge_font((*font.get_font(None)?).clone());
    }));
  }
  before_digest_closures.extend(options.before_digest);
  cons.before_digest = before_digest_closures;
  //
  // after_digest
  //
  let mut after_digest_closures = options.after_digest;
  // Perl: mathstyle => \&doVariablesizeOp — compute mathstyle at digest time
  if options.variablesize_op {
    after_digest_closures.push(after_digest_simple!(_args, {
      let state_font = lookup_font().unwrap();
      let is_display = state_font
        .get_mathstyle()
        .is_some_and(|s| s.as_ref() == "display");
      let mathstyle = if is_display { "display" } else { "text" };
      _args.set_property("mathstyle", Stored::from(mathstyle.to_string()));
    }));
  }
  if records_absorb_locator {
    after_digest_closures.push(after_digest_simple!(_args, {
      if let Some(locator) = lookup_value(crate::document::ABSORB_WARNING_LOCATOR_PROPERTY) {
        _args.set_property(crate::document::ABSORB_WARNING_LOCATOR_PROPERTY, locator);
      }
    }));
  }
  if declared_mode.bounded {
    after_digest_closures.push(after_digest_simple!(_args, {
      egroup()?;
    }));
  }
  cons.after_digest = after_digest_closures;
  cons.before_construct = options.before_construct;
  cons.after_construct = options.after_construct;
  // Perl Package.pm:1726-1728: the `font` property is code, run as the whatsit's properties are
  // computed (Constructor.pm:97-104) — at digestion, inside the constructor's group, after its own
  // font merged — so the token takes the font in force there (`\boldsymbol`'s bold, the
  // operator's upright), not the state at construction. Golden
  // tests/parse/math_lexemes.tex#defmath_accent_takes_the_digestion_font.
  let presentation_for_font = presentation.to_owned();
  let mathstyle_for_font = options.mathstyle;
  let letters_class = options.letters_class;
  // Perl `scriptpos => \&doScriptpos` (TeX_Math.pool.ltxml:350): `mid` in display, else `post`,
  // read with the other code properties — a starred `\DeclareMathOperator` puts its limits
  // below in display (amsopn.sty.ltxml:26).
  let dynamic_scriptpos = options.dynamic_scriptpos;
  cons.properties = Rc::new(move |_args| {
    let mut font = lookup_font().unwrap();
    let mut properties = properties.clone();
    if dynamic_scriptpos {
      let display = font
        .get_mathstyle()
        .is_some_and(|s| s.as_ref() == "display");
      let scriptpos = if display { "mid" } else { "post" };
      properties.insert("scriptpos", Stored::from(scriptpos.to_string()));
    }
    if let Some(ref mathstyle) = mathstyle_for_font {
      font = Rc::new(font.merge(Font {
        mathstyle: Some(Cow::Owned(mathstyle.clone())),
        ..Font::default()
      }));
    }
    let font = match letters_class {
      Some(class) => font.specialize_letters(&presentation_for_font, class),
      None => font.specialize(&presentation_for_font),
    };
    properties.insert("font", Stored::Font(Rc::new(font)));
    Ok(properties)
  });
}

//======================================================================
// Allocated registers.
// We ASSUME the same set of \count positions used by TeX & LaTeX
// for recording the next available position in \count,\dimen,\skip,\muskip.

/// The `\count` holding the number a register type gave out last, and where its numbers go on past the inserts'.
fn register_pool(rtype: &str) -> Option<(&'static str, Option<i64>)> {
  Some(match rtype {
    "\\count" => ("\\count10", Some(266)),
    "\\dimen" => ("\\count11", Some(256)),
    "\\skip" => ("\\count12", Some(256)),
    "\\muskip" => ("\\count13", None),
    "\\box" => ("\\count14", Some(256)),
    "\\toks" => ("\\count15", None),
    _ => return None,
  })
}

/// latex.ltx:405-414 `\e@ch@ck` (plain: etex.src:426-452): a number in the inserts' range, `\insc@unt` = `\count20`
/// up to 255, is passed over. 1307.0064 (sseq.sty:1161's `\dimendef\sseqhalfentry=205`), 1507.03634.
pub fn skip_insert_registers(rtype: &str, next: i64) -> i64 {
  match register_pool(rtype) {
    Some((_, Some(resume)))
      if next < 256
        && lookup_number("\\count20").is_some_and(|inserts| next >= inserts.value_of()) =>
    {
      resume
    },
    _ => next,
  }
}

pub fn allocate_register(rtype: &str, cs: &str) -> Result<Option<String>> {
  if let Some((addr, _)) = register_pool(rtype) {
    // addr is a Register but MUST be stored as \count<#>
    if let Some(n) = lookup_number(addr) {
      // Perl Package.pm L617-622: the allocation counter picks the NEXT
      // unbound slot. If `\<type>N+1` is already an explicit DefRegister
      // (e.g. a system-allocated `\count10`, `\toks0`), advance past it
      // so the new register doesn't collide. Matches Perl's
      //   while ($STATE->isValueBound($loc)) { $next++; $loc = $type . $next; }
      let mut next = skip_insert_registers(rtype, n.value_of() + 1);
      let mut loc = format!("{rtype}{next}");
      while is_value_bound(&loc, None) {
        next = skip_insert_registers(rtype, next + 1);
        loc = format!("{rtype}{next}");
      }
      assign_value(addr, Number::new(next), Some(Scope::Global));
      Ok(Some(loc))
    } else {
      Ok(None)
    }
  } else {
    // Perl Package.pm L626-627: the error names the CS being allocated
    // (`Type $type is not an allocated register type, for ToString($cs)`).
    Error!(
      "misdefined",
      rtype,
      format!("Type {rtype} is not an allocated register type, for {cs}")
    );
    Ok(None)
  }
}

/// The leading size10.clo gives each of its sizes (`\@setfontsize\small\@ixpt{11}` …), which the
/// class bindings' size switches use (`font => {size => …}`); 1.2 × the size otherwise.
fn size10_leading(size: f64) -> f64 {
  const LEADING: [(f64, f64); 11] = [
    (5.0, 6.0),
    (7.0, 8.0),
    (8.0, 9.5),
    (9.0, 11.0),
    (10.0, 12.0),
    (12.0, 14.0),
    (14.4, 18.0),
    (17.28, 22.0),
    (20.74, 25.0),
    (24.88, 30.0),
    (29.8, 30.0), // the article/report/book bindings' `\Huge` (Perl's 29.8; size10.clo's 24.88)
  ];
  LEADING
    .iter()
    .find(|(at, _)| (at - size).abs() < 0.01)
    .map_or(size * 1.2, |(_, leading)| *leading)
}
