#[macro_use]
pub mod expandable;
pub mod argument;
pub mod conditional;
pub mod constructor;
pub mod math_primitive;
pub mod native;
pub mod origin;
pub mod primitive;
pub mod register;

use std::{borrow::Cow, fmt, rc::Rc};

use libxml::tree::Node;

use self::{
  argument::ArgWrap,
  register::{RegisterType, RegisterValue},
};
use crate::{
  Digested,
  common::{
    arena::{self, SymHashMap, SymStr},
    dimension::Dimension,
    error::{emit_warn, *},
    font::Font,
    object::Object,
    store::Stored,
  },
  definition::conditional::ConditionalType,
  document::Document,
  gullet::Gullet,
  mouth,
  parameter::Parameters,
  state::{Scope, expire_state_unlocked, local_state_unlocked},
  token::Token,
  tokens::{NO_TOKENS, TeXString, Tokens},
  whatsit::Whatsit,
};

pub type ExpansionClosure = Rc<dyn Fn(Vec<ArgWrap>) -> Result<Tokens>>;
pub type ConditionalClosure = Rc<dyn Fn(Vec<ArgWrap>) -> Result<bool>>;
pub type PrimitiveFn = dyn Fn(Vec<ArgWrap>) -> Result<Vec<Digested>>;
pub type PrimitiveClosure = Rc<PrimitiveFn>;
pub type BeforeDigestClosure = Rc<dyn Fn() -> Result<Vec<Digested>>>;
pub type PropertiesClosure = Rc<dyn Fn(&Vec<Option<Digested>>) -> Result<SymHashMap<Stored>>>;
pub type DigestionClosure = Rc<dyn Fn(&mut Whatsit) -> Result<Vec<Digested>>>;
pub type ReplacementClosure =
  Rc<dyn Fn(&mut Document, &Vec<Option<Digested>>, &SymHashMap<Stored>) -> Result<()>>;
pub type ConstructionClosure = Rc<dyn Fn(&mut Document, &Whatsit) -> Result<()>>;
pub type DigestedReversionClosure = Rc<dyn Fn(&Whatsit, &Vec<Option<Digested>>) -> Result<Tokens>>;
pub type SizingClosure = Rc<dyn Fn(&Whatsit) -> Result<(Dimension, Dimension, Dimension)>>;
pub type FontClosure = Rc<dyn Fn(Option<&Whatsit>) -> Result<Font>>;

#[derive(Clone)]
pub enum ExpansionBody {
  Closure(ExpansionClosure),
  Tokens(Tokens),
}

impl ExpansionBody {
  /// A convenience method that pushes a token into the internal tokens of
  /// an existing `ExpansionBody::Tokens`, re-wrapping the outer structs
  pub fn push(&mut self, t: Token) {
    match self {
      ExpansionBody::Tokens(tks) => tks.unlist_mut().push(t),
      ExpansionBody::Closure(_) => {
        // Can't push a token into a closure-based expansion — silently ignore
      },
    }
  }
}

/// What a body coded in the host language prints where Perl prints `CODE(0x…)`: no address, so the same on every run
/// (QA89), and still `CODE(`.
pub const CLOSURE_BODY_TEXT: &str = "CODE(native)";

/// `\meaning`'s text for a closure body of `cs`: its name, letters only, keeps two natives' meanings apart as Perl's
/// addresses did (`\value` vs `\arabic`); any other name prints [`CLOSURE_BODY_TEXT`].
pub fn closure_body_meaning(cs: &str) -> String {
  let name = cs.strip_prefix('\\').unwrap_or(cs);
  if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic() || c == '@') {
    format!("CODE({name})")
  } else {
    CLOSURE_BODY_TEXT.to_string()
  }
}

impl fmt::Debug for ExpansionBody {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      ExpansionBody::Closure(_) => f.write_str(CLOSURE_BODY_TEXT),
      ExpansionBody::Tokens(ts) => write!(f, "{ts:?}"),
    }
  }
}

impl Default for ExpansionBody {
  fn default() -> Self { ExpansionBody::Tokens(NO_TOKENS) }
}

impl PartialEq for ExpansionBody {
  fn eq(&self, other: &ExpansionBody) -> bool {
    // A closure body is never `\ifx`-equal to a token body — OXIDIZED_DESIGN
    // #183. Perl `Common/Object.pm:80-95` `Equals` (and this port, until 2026-09)
    // matched the closure's `CODE(0x…)` `\meaning` text against a token body so
    // a `\meaning`→`\scantokens`→`\ifx` round-trip "reconstructed" native
    // macros; biditools' patchcmd clone (`\bidi@ifscanable`, biditools.sty:792)
    // then believed it could patch the native `\begin`/`\end` and replaced
    // them with a body whose tail was the literal text `CODE(…)` — every later
    // environment lost its `\begingroup` ("Attempt to close a group that
    // switched to mode horizontal", crbox-doc, ghab-doc; Perl errs the same
    // way, KNOWN_PERL_ERRORS #147). Guard:
    // `perfect_kernel_batch54::biditools_env_patch_leaves_begin_end_intact`.
    match (self, other) {
      (ExpansionBody::Closure(a), ExpansionBody::Closure(b)) => Rc::ptr_eq(a, b),
      (ExpansionBody::Tokens(a), ExpansionBody::Tokens(b)) => a == b,
      _ => false,
    }
  }
}

#[derive(Clone)]
pub enum PrimitiveBody {
  Closure(PrimitiveClosure),
  String(SymStr),
}
impl From<char> for PrimitiveBody {
  fn from(c: char) -> Self { PrimitiveBody::String(arena::pin_char(c)) }
}

#[derive(Clone)]
pub enum Reversion {
  Closure(DigestedReversionClosure),
  Tokens(Tokens),
}

impl PartialEq for Reversion {
  fn eq(&self, other: &Reversion) -> bool {
    match self {
      Reversion::Tokens(t) => match other {
        Reversion::Tokens(t2) => t == t2,
        _ => false,
      },
      // never compare pointers - i.e. never equal
      _ => false,
    }
  }
}

/// NOTE (`TeXString` guard): this and `From<&str> for ExpansionBody` below are
/// the residual back doors into the tokenizer — a `String` reaches them as
/// `s.as_str()` without ever naming its intent. They stay on plain `&str`
/// because narrowing them to `&'static str` would reject the many legitimate
/// runtime-built bodies. Anything that flattens `Tokens` must still go through
/// [`Tokens::untex_string`](crate::tokens::Tokens::untex_string) before it gets
/// here.
impl From<&str> for Reversion {
  fn from(t: &str) -> Reversion {
    Reversion::Tokens(
      mouth::tokenize_internal(TeXString::assembled(t.to_string()))
        .pack_parameters()
        .unwrap(),
    )
  }
}
impl From<Tokens> for Reversion {
  fn from(ts: Tokens) -> Reversion { Reversion::Tokens(ts) }
}

impl From<Token> for ExpansionBody {
  fn from(t: Token) -> ExpansionBody { ExpansionBody::Tokens(Tokens!(t)) }
}

impl From<Token> for Option<ExpansionBody> {
  fn from(t: Token) -> Option<ExpansionBody> { Some(ExpansionBody::Tokens(Tokens!(t))) }
}

impl From<Tokens> for ExpansionBody {
  fn from(t: Tokens) -> ExpansionBody { ExpansionBody::Tokens(t) }
}

impl From<Tokens> for Option<ExpansionBody> {
  fn from(t: Tokens) -> Option<ExpansionBody> { if t.is_empty() { None } else { Some(t.into()) } }
}

impl From<&str> for ExpansionBody {
  fn from(s: &str) -> ExpansionBody {
    mouth::tokenize_internal(TeXString::assembled(s.to_string())).into()
  }
}

impl From<String> for ExpansionBody {
  fn from(s: String) -> ExpansionBody { s.as_str().into() }
}

impl From<ArgWrap> for ExpansionBody {
  fn from(t: ArgWrap) -> ExpansionBody {
    ExpansionBody::Tokens(t.owned_tokens().unwrap_or_default())
  }
}
impl From<ArgWrap> for Option<ExpansionBody> {
  fn from(t: ArgWrap) -> Option<ExpansionBody> {
    match t.owned_tokens() {
      Some(tks) if !tks.is_empty() => Some(ExpansionBody::Tokens(tks)),
      _ => None,
    }
  }
}

#[derive(Clone)]
pub enum FontDirective {
  Closure(FontClosure),
  Asset(Rc<Font>),
}

impl From<Font> for FontDirective {
  fn from(f: Font) -> Self { FontDirective::Asset(Rc::new(f)) }
}
impl From<FontClosure> for FontDirective {
  fn from(fc: FontClosure) -> Self { FontDirective::Closure(fc) }
}
impl FontDirective {
  pub fn get_font(&self, whatsit: Option<&Whatsit>) -> Result<Rc<Font>> {
    match self {
      FontDirective::Closure(fc) => Ok(Rc::new((fc)(whatsit)?)),
      FontDirective::Asset(font) => Ok(Rc::clone(font)),
    }
  }
  pub fn get_asset(&self) -> Option<Rc<Font>> {
    if let FontDirective::Asset(font) = self {
      Some(Rc::clone(font))
    } else {
      None
    }
  }
}
impl fmt::Debug for FontDirective {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      FontDirective::Closure(_) => write!(f, "<FontClosure>"),
      FontDirective::Asset(font) => write!(f, "{:?}", *font),
    }
  }
}
impl PartialEq for FontDirective {
  fn eq(&self, other: &FontDirective) -> bool {
    match self {
      FontDirective::Closure(_) => false, // we can't compare them for now?
      FontDirective::Asset(asset1) => match other {
        FontDirective::Closure(_) => false,
        FontDirective::Asset(asset2) => *asset1 == *asset2,
      },
    }
  }
}

/// The mode transitions a binding's options compile to for a primitive or constructor (its
/// `mode`, `enter_horizontal`, `leave_horizontal`, `bounded`, `require_math` and `forbid_math`
/// options), kept beside the digestion closures so that an audit can compare them with the
/// prologue of the real macro the binding replaces (KERNEL_CAPABILITIES K13). The definers
/// build those closures from this record, so the two cannot drift apart.
///
/// It holds what the options compile to, not their spelling: an environment that names no
/// mode records `restricted_horizontal` (Perl's `DefEnvironmentI`, Package.pm:1902), and
/// `bounded` is dropped when a mode is given. It covers the opening side only (`\begin{env}`
/// and the bare `\env`; the closers undo it), and only the options: a prologue a binding's
/// closure performs by hand (`enter_horizontal()` in its body) is not in it. A robust
/// command's record is on its `\cs␣` body, not on the `\protect` wrapper.
///
/// The prologue runs in the fixed order of Perl's `DefPrimitiveI`/`DefConstructorI`
/// (Package.pm:1303-1309, 1465-1471): `require_math`, `forbid_math`, `enter_horizontal`,
/// `leave_horizontal`, then the mode (or the group when `bounded`). No definition declares both
/// horizontal transitions, in Perl's pools or here; one that did would start a paragraph and
/// then end it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeclaredMode {
  /// The mode the definition begins, after `text` is lowered to `restricted_horizontal`.
  pub mode:             Option<SymStr>,
  /// Starts a paragraph first: declared, or implied by a primitive's or constructor's
  /// `mode => "text"` (Package.pm:1297-1299, 1459-1461; not an environment's).
  pub enter_horizontal: bool,
  /// Ends the paragraph, after `enter_horizontal` when both are declared.
  pub leave_horizontal: bool,
  /// Opens a group: `bounded` with no mode, or a math constructor without `nogroup`.
  pub bounded:          bool,
  pub require_math:     bool,
  pub forbid_math:      bool,
  /// Declared `mode => "restricted_horizontal"` itself (not `text`, not an environment's default): the constructor
  /// builds a TeX box (`\hbox`, `\mbox`, `\fcolorbox`, `\scalebox`), the first element it opens outside math marked
  /// for a frontmatter field's print (core `document::FIELD_BOX_PROPERTY`, OXIDIZED_DESIGN #715).
  pub restricted_box:   bool,
}

pub trait Definition: Object {
  fn invoke(&self, once_only: bool) -> Result<Tokens>;
  /// Expand onto the input: [`Self::invoke`]'s result pushed back with [`crate::gullet::unread_expansion`], as
  /// the gullet's macro expansion does. An expandable with a token-list body substitutes its arguments straight
  /// onto the input instead (tex.web §390 `macro_call`).
  fn invoke_onto_input(&self, once_only: bool) -> Result<()> {
    crate::gullet::unread_expansion(self.invoke(once_only)?);
    Ok(())
  }
  /// [`expandable::SpecialCall::Native`], for a call the gullet expands in full: only there, so a one-step
  /// `\expandafter` and every other reader of the expansion get the macro's own body.
  fn native_expansion(&self) -> Result<Option<Tokens>> { Ok(None) }
  fn invoke_primitive(&self) -> Result<Vec<Digested>>;

  /// We can almost always return the CS by reference, except in a Register's RefCell, where we are
  /// forced to clone
  fn get_cs(&self) -> Cow<'_, Token>;
  fn get_cs_name(&self) -> Cow<'_, str>;
  fn get_cs_or_alias(&self) -> Cow<'_, Token> {
    match self.get_alias() {
      Some(alias) => Cow::Owned(T_CS!(alias)),
      None => self.get_cs(),
    }
  }
  fn get_sizer(&self) -> Option<SizingClosure> { None }
  /// The mode transitions the binding declared ([`DeclaredMode`]); `None` for definitions
  /// not made by a definer that takes mode options (macros, registers, raw-TeX definitions,
  /// a primitive built by hand). The audit reads `None` on a primitive or constructor as
  /// declaring nothing.
  fn declared_mode(&self) -> Option<DeclaredMode> { None }
  /// The font a primitive or constructor was declared with (its `font => {…}` option), which its
  /// digestion merges into the current font; `None` for every other definition. latex.ltx's
  /// `\@fontswitch` reads a math alphabet as a switch to the group's end (`\mathrm\relax` with
  /// `\math@bgroup` let to `\relax`, latex.ltx:14312-14321): the binding's switch merges this font
  /// (`\lx@math@alphabet@switch`, latex_constructs/sect13.rs).
  fn declared_font(&self) -> Option<&FontDirective> { None }
  /// The literal XML template that is a constructor's whole construction: its replacement's source (`DefConstructor!`
  /// with a string replacement), when no construction hook (`before_construct`, `after_construct`) adds to it. `None`
  /// for a closure replacement, a constructor made at run time and every other definition: what it builds cannot be
  /// read off it (the frontmatter's no-ink test, latexml_engine util_text.rs `first_ink`, counts such a whatsit as ink).
  fn replacement_template(&self) -> Option<&'static str> { None }
  fn get_alias(&self) -> Option<&String>;
  fn is_protected(&self) -> bool { false }
  /// Whether this macro peeks at the next token the way latex.ltx's
  /// `\@ifnextchar` does (1756-1760): by `\futurelet`, behind an unexpandable
  /// `\let`. A number scan (tex.web §445) ends at such a macro instead of
  /// expanding it (see `gullet::expands_now`), and so does an alignment's
  /// cell-head peek: a binding whose TeX original is headed by `\noalign` peeks
  /// with `\lx@noalign@ifnextchar`. A binding closure that makes an
  /// assignment as it expands carries it too when its TeX original reaches an
  /// unexpandable token (`\begingroup`, `\let`, `\relax`) before it acts:
  /// etoolbox's `\newrobustcmd` and `\patchcmd`, amsthm's `\pushQED`.
  fn peeks_by_futurelet(&self) -> bool { false }
  /// One step of a peeking macro where its peek must wait (`gullet::scan_stops_at_futurelet_peek`): the body latex.ltx
  /// gives a `\newcommand` with an optional argument, `\@protected@testopt\cs\\cs{<default>}` (:1245-1257), whose head
  /// expl3's `\text_expand:n` and `\text_purify:n` look for (expl3-code.tex:36321, :38777). `None`: it has no such body.
  fn one_step_in_a_scan(&self) -> Option<Tokens> { None }
  fn is_register(&self) -> bool { false }
  fn is_prefix(&self) -> bool { false }
  fn is_readonly(&self) -> bool { false }
  fn get_test(&self) -> Option<&ConditionalClosure> { None }
  fn get_conditional_type(&self) -> Option<ConditionalType> { None }

  fn read_arguments(&self) -> Result<Vec<ArgWrap>>
  where Self: Sized {
    match self.get_parameters() {
      None => Ok(Vec::new()),
      Some(params) => params.read_arguments(Some(self)),
    }
  }
  fn get_parameters(&self) -> Option<&Parameters>;

  // ======================================================================
  // Return the Tokens that would invoke the given definition with arguments.
  fn invocation(&mut self, args: Vec<Option<Tokens>>, _gullet: &mut Gullet) -> Result<Tokens> {
    let mut invocation_result: Vec<Token> = vec![self.get_cs().into_owned()];

    match self.get_parameters() {
      None => {},
      Some(params) => {
        for result_token in params.revert_arguments(args)? {
          invocation_result.push(result_token);
        }
      },
    }
    Ok(Tokens::new(invocation_result))
  }

  fn get_num_args(&self) -> usize { 0 }

  fn do_absorption(&self, _document: &mut Document, _whatsit: &Whatsit) -> Result<Vec<Node>>;
  fn before_digest(&self) -> Option<&Vec<BeforeDigestClosure>> { None }
  fn after_digest(&self) -> Option<&Vec<DigestionClosure>> { None }
  fn after_digest_body(&self) -> Option<&Vec<DigestionClosure>> { None }
  fn capture_body(&self) -> bool { false }

  fn execute_before_digest(&self) -> Result<Vec<Digested>> {
    local_state_unlocked(true);
    // Perl #2798 (S2): executeBeforeDigest pushes each hook's result DIRECTLY
    // onto the active @LaTeXML::LIST as it runs, rather than collecting them to
    // be prepended later. This lets a *later* before_digest side-effect see the
    // earlier hooks' boxes in the current list — e.g. `\AtBeginEnvironment{
    // equation}{…}` digests its text into the paragraph BEFORE the equation's
    // own `before_equation` does `begin_mode("display_math")` → leave_horizontal,
    // so the hook text stays in the (outside) paragraph instead of splitting off.
    // The final box order is unchanged (these boxes still precede the whatsit,
    // which the caller appends and the digestion loop pushes afterwards); only
    // the *timing* moves earlier. Returns nothing.
    if let Some(pre_list) = self.before_digest() {
      for pre in pre_list.iter() {
        for bx in pre()? {
          crate::stomach::push_box_list(bx);
        }
      }
    }
    expire_state_unlocked();
    Ok(Vec::new())
  }
  fn execute_after_digest(&self, whatsit: &mut Whatsit) -> Result<Vec<Digested>> {
    local_state_unlocked(true);
    let mut after_digested = Vec::new();
    if let Some(post_list) = self.after_digest() {
      for post in post_list.iter() {
        after_digested.extend(post(whatsit)?);
      }
    }
    expire_state_unlocked();
    Ok(after_digested)
  }

  fn execute_after_digest_body(&self, whatsit: &mut Whatsit) -> Result<Vec<Digested>> {
    local_state_unlocked(true);
    let mut after_body_digested = Vec::new();
    if let Some(post_list) = self.after_digest_body() {
      // info!("Found {:?} after_digest_body closures, capture_body was: {:?}", post_list.len(),
      // self.capture_body());
      for post in post_list {
        let after_body_digest_result = post(whatsit)?;
        after_body_digested.extend(after_body_digest_result);
      }
    }
    expire_state_unlocked();
    Ok(after_body_digested)
  }

  fn value_of(&self, _args: Vec<ArgWrap>) -> Option<RegisterValue> { None }
  /// runs the setter to assign the value for a register
  fn set_value(
    &self,
    _value: RegisterValue,
    _scope: Option<Scope>,
    _args: Vec<ArgWrap>,
  ) -> Result<()> {
    emit_warn(
      "internal",
      "register",
      "set_value called on non-register definition",
    );
    Ok(())
  }
  fn register_type(&self) -> Option<RegisterType> { None }
  fn get_reversion_spec(&self) -> Option<Reversion> { None }
  fn get_expansion(&self) -> Option<&ExpansionBody> { None }

  fn stringify_type(&self, deftype: &str) -> String {
    let name = match self.get_alias() {
      Some(alias) => alias.clone(),
      None => self.get_cs().with_cs_name(ToString::to_string),
    };
    if let Some(parameters) = self.get_parameters() {
      s!("{}[{} {}]", deftype, name, parameters.stringify())
    } else {
      s!("{}[{}]", deftype, name)
    }
  }
}

// We need to compare definitions for the internal TeX logic to make sense, but we don't have Perl's
// level of meta-programming, since cloning an `Rc<Definition>` for storage makes it impossible to
// compare with the old `Rc<Definition>`. Hence, we need our own meta-programming "hack", via the
// `stringify` method that is different for each `definition` implementation
// (`Primitive`/`Constructor`/etc) and each control sequence
//
// This could evolve if Rust comes up with a best practice for implementing `PartialEq` on trait
// objects.
impl PartialEq for dyn Definition {
  fn eq(&self, other: &dyn Definition) -> bool { self.stringify() == other.stringify() }
}

impl fmt::Display for dyn Definition {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    if let Some(params) = self.get_parameters() {
      write!(f, "{} {}", self.get_cs_name(), params)
    } else {
      write!(f, "{}", self.get_cs_name())
    }
  }
}

impl fmt::Display for ExpansionBody {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      ExpansionBody::Tokens(t) => write!(f, "{t}"),
      ExpansionBody::Closure(_) => f.write_str(CLOSURE_BODY_TEXT),
    }
  }
}
