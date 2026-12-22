use std::{borrow::Cow, cell::Cell, fmt, rc::Rc};

use libxml::tree::Node;

use super::argument::ArgWrap;
use crate::{
  Digested, Locator,
  common::{
    arena::{self, SymHashMap as HashMap, SymStr},
    dimension::Dimension,
    error::*,
    font,
    glue::Glue,
    mudimension::MuDimension,
    muglue::MuGlue,
    number::Number,
    numeric_ops::NumericOps,
    object::Object,
  },
  definition::{BeforeDigestClosure, Definition, DigestionClosure},
  document::Document,
  gullet,
  parameter::Parameters,
  pin, state,
  state::{Scope, Stored},
  tbox::Tbox,
  token::*,
  tokens::Tokens,
  whatsit::Whatsit,
};

/// The values that can be read by, and stored in, a Register
#[derive(Clone, PartialEq)]
pub enum RegisterValue {
  /// A unitless number
  Number(Number),
  /// A dimension with associated unit
  Dimension(Dimension),
  ///A "mu" dimension with associated unit
  MuDimension(MuDimension),
  /// A Glue space
  Glue(Glue),
  ///A Mu Glue space
  MuGlue(MuGlue),
  /// used by token registers
  Token(Token),
  /// used by token registers
  Tokens(Tokens),
  /// A coordinate pair (x,y) — used by picture environment
  Pair(crate::common::pair::Pair),
}
impl From<Number> for RegisterValue {
  fn from(n: Number) -> RegisterValue { RegisterValue::Number(n) }
}
impl From<Number> for Option<RegisterValue> {
  fn from(n: Number) -> Option<RegisterValue> { Some(n.into()) }
}
impl From<Dimension> for RegisterValue {
  fn from(n: Dimension) -> RegisterValue { RegisterValue::Dimension(n) }
}
impl From<MuDimension> for RegisterValue {
  fn from(n: MuDimension) -> RegisterValue { RegisterValue::MuDimension(n) }
}
impl From<Glue> for RegisterValue {
  fn from(n: Glue) -> RegisterValue { RegisterValue::Glue(n) }
}
impl From<MuGlue> for RegisterValue {
  fn from(n: MuGlue) -> RegisterValue { RegisterValue::MuGlue(n) }
}
impl From<Token> for RegisterValue {
  fn from(n: Token) -> RegisterValue { RegisterValue::Token(n) }
}
impl From<Tokens> for RegisterValue {
  fn from(n: Tokens) -> RegisterValue { RegisterValue::Tokens(n) }
}
impl From<crate::common::pair::Pair> for RegisterValue {
  fn from(p: crate::common::pair::Pair) -> RegisterValue { RegisterValue::Pair(p) }
}
impl From<&RegisterValue> for RegisterType {
  fn from(v: &RegisterValue) -> RegisterType {
    match *v {
      RegisterValue::Number(_) => RegisterType::Number,
      RegisterValue::Dimension(_) => RegisterType::Dimension,
      RegisterValue::MuDimension(_) => RegisterType::MuDimension,
      RegisterValue::Glue(_) => RegisterType::Glue,
      RegisterValue::MuGlue(_) => RegisterType::MuGlue,
      RegisterValue::Token(_) => RegisterType::Token,
      RegisterValue::Tokens(_) => RegisterType::Tokens,
      RegisterValue::Pair(_) => RegisterType::Dimension,
    }
  }
}

impl Default for RegisterValue {
  fn default() -> Self { RegisterValue::Number(Number::new(0)) }
}
impl Object for RegisterValue {
  fn stringify(&self) -> String { s!("RegisterValue[{}]", self) }

  fn revert(&self) -> Result<Tokens> {
    match self {
      // ExplodeText($self->toString);
      RegisterValue::Number(value) => Ok(Tokens::new(ExplodeText!(value))),
      RegisterValue::Dimension(value) => Ok(Tokens::new(ExplodeText!(value))),
      RegisterValue::MuDimension(value) => Ok(Tokens::new(ExplodeText!(value))),
      RegisterValue::Glue(value) => Ok(Tokens::new(ExplodeText!(value))),
      RegisterValue::MuGlue(value) => Ok(Tokens::new(ExplodeText!(value))),
      RegisterValue::Token(value) => Ok(Tokens!(value.revert())),
      RegisterValue::Tokens(value) => Ok(Tokens::new(value.clone().revert())), // clone?
      RegisterValue::Pair(value) => value.revert(),
    }
  }
}

impl RegisterValue {
  /// Coerce a numeric value to the requested register type, preserving the raw
  /// scaled value. eTeX `\dimexpr`/`\numexpr`/`\glueexpr`/`\muexpr` fix the
  /// result type by the *command*, not by the operands — but our expression
  /// evaluator's "missing number, treated as zero" recovery and LHS-typed
  /// arithmetic can return e.g. `Number(0)` for a `\dimexpr` (Dimension)
  /// request, which then panics the register getter's `expect_dimension()`
  /// (witness: `\dimexpr` inside a pgf-calc coordinate — arXiv 2302.02182 and
  /// ~8 siblings in the large-scale canvas crashed here). Coercing the final
  /// value to `rtype` keeps the getter total. Non-numeric values (Token/Tokens/
  /// Pair) and already-matching types pass through unchanged.
  pub fn coerce_to(self, rtype: RegisterType) -> RegisterValue {
    let cur = self.register_type();
    if cur == rtype {
      return self;
    }
    let numeric = matches!(
      cur,
      RegisterType::Number
        | RegisterType::Dimension
        | RegisterType::MuDimension
        | RegisterType::Glue
        | RegisterType::MuGlue
    );
    if !numeric {
      return self;
    }
    let raw = self.value_of();
    match rtype {
      RegisterType::Number => RegisterValue::Number(Number::new(raw)),
      RegisterType::Dimension => RegisterValue::Dimension(Dimension::new(raw)),
      RegisterType::MuDimension => RegisterValue::MuDimension(MuDimension::new(raw)),
      RegisterType::Glue => RegisterValue::Glue(Glue::new(raw)),
      RegisterType::MuGlue => RegisterValue::MuGlue(MuGlue::new(raw)),
      // Token/Tokens/Pair targets are nonsensical for a numeric expr result;
      // fall back to a plain number rather than panicking downstream.
      _ => RegisterValue::Number(Number::new(raw)),
    }
  }
}

impl NumericOps for RegisterValue {
  fn new(number: i64) -> Self { RegisterValue::Number(Number::new(number)) }
  fn new_f64(number: f64) -> Self { RegisterValue::Number(Number::new_f64(number)) }
  fn value_of(self) -> i64 {
    match self {
      RegisterValue::Number(v) => v.value_of(),
      RegisterValue::Dimension(v) => v.value_of(),
      RegisterValue::MuDimension(v) => v.value_of(),
      RegisterValue::Glue(v) => v.value_of(),
      RegisterValue::MuGlue(v) => v.value_of(),
      RegisterValue::Token(v) => {
        let message = s!(".value_of called on Token {:?}", v);
        Warn!("register", "value_of", message);
        -1
      },
      RegisterValue::Tokens(v) => {
        let message = s!(".value_of called on Tokens {:?}", v);
        Warn!("register", "value_of", message);
        -1
      },
      RegisterValue::Pair(_) => 0,
    }
  }
  fn register_type(&self) -> RegisterType {
    match self {
      RegisterValue::Number(_) => RegisterType::Number,
      RegisterValue::Dimension(_) => RegisterType::Dimension,
      RegisterValue::MuDimension(_) => RegisterType::MuDimension,
      RegisterValue::Glue(_) => RegisterType::Glue,
      RegisterValue::MuGlue(_) => RegisterType::MuGlue,
      RegisterValue::Token(_) => RegisterType::Token,
      RegisterValue::Tokens(_) => RegisterType::Tokens,
      RegisterValue::Pair(_) => RegisterType::Dimension,
    }
  }
  fn add<T: NumericOps>(self, other: T) -> Self {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.add(other)),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.add(other)),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.add(other)),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.add(other)),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.add(other)),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  fn subtract<T: NumericOps>(self, other: T) -> Self {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.subtract(other)),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.subtract(other)),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.subtract(other)),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.subtract(other)),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.subtract(other)),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  fn multiply<T: NumericOps>(self, other: T) -> Self {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.multiply(other)),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.multiply(other)),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.multiply(other)),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.multiply(other)),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.multiply(other)),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  fn negate(self) -> Self {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.negate()),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.negate()),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.negate()),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.negate()),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.negate()),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  fn divide<T: NumericOps>(self, other: T) -> Self
  where Self: Sized {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.divide(other)),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.divide(other)),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.divide(other)),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.divide(other)),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.divide(other)),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  fn smaller<T: NumericOps>(self, other: T) -> Self
  where Self: Sized {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.smaller(other)),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.smaller(other)),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.smaller(other)),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.smaller(other)),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.smaller(other)),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  fn larger<T: NumericOps>(self, other: T) -> Self
  where Self: Sized {
    match self {
      RegisterValue::Number(v) => RegisterValue::Number(v.larger(other)),
      RegisterValue::Dimension(v) => RegisterValue::Dimension(v.larger(other)),
      RegisterValue::MuDimension(v) => RegisterValue::MuDimension(v.larger(other)),
      RegisterValue::Glue(v) => RegisterValue::Glue(v.larger(other)),
      RegisterValue::MuGlue(v) => RegisterValue::MuGlue(v.larger(other)),
      RegisterValue::Token(_) | RegisterValue::Tokens(_) | RegisterValue::Pair(_) => self,
    }
  }
  /// For now only meant as a type cast, unimplemented in other cases
  /// DO NOT use this method to cast into a Glue object, define a `.to_glue()` instead
  fn into_glue_type(self) -> Glue {
    match self {
      RegisterValue::Glue(v) => v,
      _ => Glue::default(), // Non-glue register value → zero glue
    }
  }
  fn to_attribute(&self) -> String
  where Self: fmt::Display {
    match self {
      RegisterValue::Number(v) => v.to_attribute(),
      RegisterValue::Dimension(v) => v.to_attribute(),
      RegisterValue::MuDimension(v) => v.to_attribute(),
      RegisterValue::Glue(v) => v.to_attribute(),
      RegisterValue::MuGlue(v) => v.to_attribute(),
      // Token, Tokens?
      other => other.to_string(),
    }
  }
}

impl From<&RegisterValue> for Number {
  fn from(v: &RegisterValue) -> Number {
    match v {
      RegisterValue::Number(n) => *n,
      RegisterValue::Dimension(other) => Number::new(other.value_of()),
      RegisterValue::MuDimension(other) => Number::new(other.value_of()),
      RegisterValue::Glue(other) => Number::new(other.value_of()),
      RegisterValue::MuGlue(other) => Number::new(other.value_of()),
      RegisterValue::Token(other) => other.to_number(),
      RegisterValue::Tokens(other) => other.to_number(),
      RegisterValue::Pair(_) => Number::new(0),
    }
  }
}
impl From<RegisterValue> for Number {
  fn from(v: RegisterValue) -> Number { (&v).into() }
}
impl From<RegisterValue> for Dimension {
  fn from(v: RegisterValue) -> Dimension { (&v).into() }
}
impl From<RegisterValue> for Glue {
  fn from(v: RegisterValue) -> Glue { (&v).into() }
}
impl From<RegisterValue> for MuGlue {
  fn from(v: RegisterValue) -> MuGlue { (&v).into() }
}
impl From<RegisterValue> for f64 {
  fn from(v: RegisterValue) -> f64 { v.value_of() as f64 }
}
impl From<RegisterValue> for i64 {
  fn from(v: RegisterValue) -> i64 { v.value_of() }
}

impl From<Number> for Dimension {
  fn from(n: Number) -> Dimension { Dimension::new(n.value_of()) }
}
impl From<Number> for Glue {
  fn from(n: Number) -> Glue { Glue::new(n.value_of()) }
}
impl From<Number> for MuGlue {
  fn from(n: Number) -> MuGlue { MuGlue::new(n.value_of()) }
}

// TODO: Does this successfully emulate the behavior in latexml?
//   see example use in gullet::read_tokens_value
impl From<RegisterValue> for Tokens {
  fn from(v: RegisterValue) -> Tokens {
    match v {
      RegisterValue::Tokens(tks) => tks,
      RegisterValue::Token(t) => Tokens!(t),
      _ => Tokens!(T_OTHER!(v.value_of().to_string())),
    }
  }
}

impl From<&RegisterValue> for Dimension {
  fn from(v: &RegisterValue) -> Dimension {
    match v {
      RegisterValue::Dimension(n) => *n,
      RegisterValue::MuDimension(other) => Dimension::new(other.value_of()),
      RegisterValue::Number(other) => Dimension::new(other.value_of()),
      RegisterValue::Glue(other) => Dimension::new(other.value_of()),
      RegisterValue::MuGlue(other) => Dimension::new(other.value_of()),
      RegisterValue::Token(other) => other.to_number().into(),
      RegisterValue::Tokens(other) => {
        let message = s!(
          "Token register can not be cast into a dimension: {:?}",
          other
        );
        // silence a potential Fatal from 100 errors,
        // until a better place is reached in the high-level conversion logic
        let err = || {
          Error!("expected", "dimension", message);
          Ok(())
        };
        err().ok();
        Dimension::new(0)
      },
      RegisterValue::Pair(_) => Dimension::new(0),
    }
  }
}
impl From<&RegisterValue> for Glue {
  fn from(v: &RegisterValue) -> Glue {
    match v {
      RegisterValue::Glue(n) => *n,
      RegisterValue::Number(other) => Glue::new(other.value_of()),
      RegisterValue::Dimension(other) => Glue::new(other.value_of()),
      RegisterValue::MuDimension(other) => Glue::new(other.value_of()),
      RegisterValue::MuGlue(other) => Glue::new(other.value_of()),
      RegisterValue::Token(other) => other.to_number().into(),
      RegisterValue::Tokens(other) => {
        let message = s!("Token register can not be cast into a Glue: {other:?}");
        // silence a potential Fatal from 100 errors,
        // until a better place is reached in the high-level conversion logic
        let err = || {
          Error!("expected", "dimension", message);
          Ok(())
        };
        err().ok();
        Glue::new(0)
      },
      RegisterValue::Pair(_) => Glue::new(0),
    }
  }
}

impl From<&RegisterValue> for MuGlue {
  fn from(v: &RegisterValue) -> MuGlue {
    match v {
      RegisterValue::MuGlue(n) => *n,
      RegisterValue::Number(other) => MuGlue::new(other.value_of()),
      RegisterValue::Dimension(other) => MuGlue::new(other.value_of()),
      RegisterValue::MuDimension(other) => MuGlue::new(other.value_of()),
      RegisterValue::Glue(other) => MuGlue {
        skip:  other.skip,
        plus:  other.plus,
        pfill: other.pfill,
        minus: other.minus,
        mfill: other.mfill,
      },
      RegisterValue::Token(other) => other.to_number().into(),
      RegisterValue::Tokens(other) => {
        let message = s!("Token register can not be cast into a Glue: {:?}", other);
        let err = || {
          Error!("expected", "dimension", message);
          Ok(())
        };
        err().ok();
        MuGlue::new(0)
      },
      RegisterValue::Pair(_) => MuGlue::new(0),
    }
  }
}

// passthrough the Debug print to the inner value, RegisterValue is transparent
impl fmt::Debug for RegisterValue {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      RegisterValue::Number(n) => write!(f, "{n:?}"),
      RegisterValue::Dimension(d) => write!(f, "{d:?}"),
      RegisterValue::MuDimension(d) => write!(f, "{d:?}"),
      RegisterValue::Glue(g) => write!(f, "{g:?}"),
      RegisterValue::MuGlue(g) => write!(f, "{g:?}"),
      RegisterValue::Tokens(t) => write!(f, "{t:?}"),
      RegisterValue::Token(t) => write!(f, "{t:?}"),
      RegisterValue::Pair(p) => write!(f, "{p:?}"),
    }
  }
}

// passthrough the Display print to the inner value, RegisterValue is transparent
impl fmt::Display for RegisterValue {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      RegisterValue::Number(n) => write!(f, "{n}"),
      RegisterValue::Dimension(d) => write!(f, "{d}"),
      RegisterValue::MuDimension(d) => write!(f, "{d}"),
      RegisterValue::Glue(g) => write!(f, "{g}"),
      RegisterValue::MuGlue(g) => write!(f, "{g}"),
      RegisterValue::Tokens(t) => write!(f, "{t}"),
      RegisterValue::Token(t) => write!(f, "{t}"),
      RegisterValue::Pair(p) => write!(f, "{p}"),
    }
  }
}

/// The type of a TeX Register
#[derive(Debug, Copy, Clone, Eq)]
pub enum RegisterType {
  /// simple scalar number
  Number,
  /// a TeX dimension
  Dimension,
  /// a TeX mu dimension
  MuDimension,
  /// a TeX glue
  Glue,
  /// a TeX mu glue
  MuGlue,
  /// a TeX Token
  Token,
  /// multiple Tokens
  Tokens,
  /// a character definition
  CharDef,
  /// Placeholder for any argument accepted
  Any,
}
// subtle detail - and maybe we need to refactor this entirely -
// a CharDef and a Number type should be seen as equal
impl PartialEq for RegisterType {
  fn eq(&self, other: &Self) -> bool {
    use RegisterType::*;
    match self {
      Number | CharDef => matches!(other, Number | CharDef),
      Dimension => matches!(other, Dimension),
      MuDimension => matches!(other, MuDimension),
      Glue => matches!(other, Glue),
      MuGlue => matches!(other, MuGlue),
      Token => matches!(other, Token),
      Tokens => matches!(other, Tokens),
      Any => matches!(other, Any),
    }
  }
}

/// looks up a stored value from the state frame (at a constant key, or key based on the arguments)
pub type RegisterGetterClosure = Rc<dyn Fn(Vec<ArgWrap>) -> Option<RegisterValue>>;
/// sets a register value in the state::frame; may die, as Perl's `&$setter` (Register.pm:66)
pub type RegisterSetterClosure =
  Rc<dyn Fn(RegisterValue, Option<Scope>, Vec<ArgWrap>) -> Result<()>>;

/// A struct representing a TeX register
#[derive(Clone)]
pub struct Register {
  /// the public command sequence for this register
  pub cs:                 Token,
  /// the internal address for this register. Set it before the register's value is first read
  /// or assigned: `address_sym` caches it interned on first use.
  pub address:            String,
  /// associated parameters, if any
  pub parameters:         Option<Parameters>,
  /// the type of values accepted by this register (Number, Dimension, ...)
  pub register_type:      RegisterType,
  /// read-only flag (default: false)
  pub readonly:           bool,
  /// the current value
  pub value:              Option<RegisterValue>,
  /// reader for a value
  pub getter:             Option<RegisterGetterClosure>,
  /// setter for a value
  pub setter:             Option<RegisterSetterClosure>,
  /// a default value
  pub default:            Option<RegisterValue>,
  /// the unicode corresponding to the \mathchar of `value` (for chardef)
  pub mathglyph:          Option<char>,
  /// the font encoding whose slot `value` is, for the `\chardef` of a text symbol (`text_symbol_encoding`)
  pub encoding:           Option<SymStr>,
  /// role attribute for math chardef (e.g. "MULOP", "BINOP")
  pub role:               Option<SymStr>,
  /// additional properties for math chardefs (meaning, stretchy, scriptpos, mathstyle, etc.)
  pub chardef_props:      HashMap<Stored>,
  /// the source point of origin for this register definition
  pub locator:            Locator,
  pub origin:             crate::definition::origin::DefinitionOrigin,
  /// `address` interned on first use (lazily: the dump reader sets `address` after
  /// construction), so a register without arguments reads and assigns its value without
  /// hashing its address each time.
  pub(crate) address_sym: Cell<Option<SymStr>>,
}
impl Default for Register {
  fn default() -> Self {
    Register {
      cs:            T_CS!("Register"),
      address:       String::from("Register"),
      locator:       Locator::default(),
      origin:        crate::definition::origin::current_origin(),
      parameters:    None,
      register_type: RegisterType::Number,
      getter:        None,
      setter:        None,
      readonly:      false,
      value:         None,
      mathglyph:     None,
      encoding:      None,
      role:          None,
      chardef_props: HashMap::default(),
      address_sym:   Cell::new(None),
      default:       None,
    }
  }
}
// `\ifx` of registers: Perl's Register.pm:117 compares parameters and address, CharDef.pm:77 the
// value; a dump-loaded `\mscount` holds a `value` that a `\countdef\x=25` twin lacks (TeX: same).
impl PartialEq for Register {
  fn eq(&self, other: &Register) -> bool {
    let chardef = |r: &Register| matches!(r.register_type, RegisterType::CharDef);
    self.register_type == other.register_type
      && self.parameters == other.parameters
      && (self.value == other.value || !(chardef(self) || chardef(other)))
      && self.address == other.address
  }
}
impl fmt::Debug for Register {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(
      f,
      "Register[cs:{:?}, address:{:?}, parameters:{:?}, type:{:?}, readonly:{:?}, value:{:?}, default:{:?}]",
      self.cs,
      self.address,
      self.parameters,
      self.register_type,
      self.readonly,
      self.value,
      self.default,
    )
  }
}
impl fmt::Display for Register {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{self:?}") }
}

impl Object for Register {
  fn stringify(&self) -> String { format!("{self:?}") }
}

impl Definition for Register {
  fn is_register(&self) -> bool { true }
  fn is_prefix(&self) -> bool { false }
  fn is_readonly(&self) -> bool { self.readonly }
  // Registers are not expandable — invoke should not be called
  fn invoke(&self, _once_only: bool) -> Result<Tokens> { Ok(Tokens!()) }
  fn get_parameters(&self) -> Option<&Parameters> { self.parameters.as_ref() }
  fn get_cs(&self) -> Cow<'_, Token> { Cow::Owned(self.cs) }
  fn get_cs_name(&self) -> Cow<'_, str> { Cow::Owned(self.cs.with_cs_name(ToString::to_string)) }
  fn get_alias(&self) -> Option<&String> { None }

  fn set_value(
    &self,
    value: RegisterValue,
    scope: Option<Scope>,
    args: Vec<ArgWrap>,
  ) -> Result<()> {
    // A dimen register holds a dimension, a skip register a glue: "When a
    // glue_val changes to a dimen_val, we use the width component" (tex.web
    // §429). calc's `\setlength` is `\calc@assign@skip` (calc.sty:86), so it
    // assigns every length as a skip (:51-53): `\setlength{\unitlength}{2pt}`
    // under calc left a glue in the dimen register, read as 1pt by the picture
    // code (arXiv 2605.11190, 2605.05506, 2605.18952, 2605.15276). Before the
    // setter, so `\wd`/`\ht`/`\dp` and `\pagegoal` get it too.
    let value = match (self.register_type, value) {
      (RegisterType::Dimension, RegisterValue::Glue(glue)) => {
        RegisterValue::Dimension(Dimension::new(glue.value_of()))
      },
      (RegisterType::Glue, RegisterValue::Dimension(dimension)) => {
        RegisterValue::Glue(Glue::new(dimension.value_of()))
      },
      (_, value) => value,
    };
    if matches!(self.register_type, RegisterType::CharDef) {
      let message = self
        .cs
        .with_cs_name(|cs_str| s!("Can't assign to chardef {}", cs_str));
      Error!("unexpected", "chardef", message);
    } else if let Some(setter) = &self.setter {
      setter(value, scope, args)?;
    } else {
      // default setter
      if self.readonly {
        let message = s!("Can't assign to register {}", self.address);
        Warn!("unexpected", self.address, message);
      } else {
        // If an arg fails to revert to tokens (e.g. an unexpected Pair
        // or KV variant), contribute an empty string to the location
        // key rather than panicking. This keeps register assignment
        // alive on edge cases where the caller passes an atypical arg.
        let loc = self.value_key(&args, |a| {
          a.as_tokens()
            .ok()
            .flatten()
            .map_or_else(String::new, |tks| tks.to_string())
        });
        state::assign_value_sym(loc, value, scope);
      }
    }
    Ok(())
  }
  // No before/after daemons ???
  // (other than afterassign)
  fn invoke_primitive(&self) -> Result<Vec<Digested>> {
    // CharDef case
    // A dilemma: If the \chardef were in a style file, you're prefer to revert to the $cs
    // but if defined in the document source, better to use \char ###\relax, so it still "works"
    if matches!(self.register_type, RegisterType::CharDef) {
      // Perl CharDef.pm L52-55: a \chardef from a STYLE/BINDING (or the
      // dump / engine files, which have no meaningful source) reverts as
      // its own CS; only a document-source \chardef reverts as
      // `\char N\relax` so it "still works" standalone. Without this,
      // restoring `\&`/`\#` as chardefs turned every `tex=` reversion
      // into `\char 38\relax` (ifthen golden).
      let local = {
        let src = arena::with(self.locator.source, |s| s.to_string());
        !src.is_empty()
          && !src.contains(".sty")
          && !src.contains(".ltxml")
          && !src.contains(".rs")
          && !src.contains("Anonymous")
          && !src.contains("literal")
      };
      let mut props = HashMap::default();
      if let Some(role) = self.role {
        props.insert("role", Stored::String(role));
      }
      // Copy extra math chardef properties (meaning, stretchy, scriptpos, etc.)
      // Resolve need_scriptpos/need_mathstyle to actual values (Perl: Package.pm lines 2981-2984)
      let in_display = state::lookup_string("IN_MATH_DISPLAY") == "true"
        || state::lookup_font()
          .map(|f| f.get_mathstyle().map(|s| s.as_ref()) == Some("display"))
          .unwrap_or(false);
      for (k, v) in &self.chardef_props {
        let key_str = arena::with(*k, |s| s.to_string());
        match key_str.as_str() {
          "need_scriptpos" => {
            // Resolve to actual scriptpos value based on display context
            if !props.contains_key("scriptpos") {
              let val = if in_display { "mid" } else { "post" };
              props.insert("scriptpos", Stored::String(arena::pin_static(val)));
            }
          },
          "need_mathstyle" => {
            // Resolve to actual mathstyle value based on display context
            if !props.contains_key("mathstyle") {
              let val = if in_display { "display" } else { "text" };
              props.insert("mathstyle", Stored::String(arena::pin_static(val)));
            }
          },
          _ => {
            props.insert_sym(*k, v.clone());
          },
        }
      }
      return Ok(vec![Digested::from(
        if let Some(mathglyph) = self.mathglyph {
          // Perl: for math chardefs, synthesize name from CS if no name/meaning set
          if !props.contains_key("name") {
            let cs_name = self.get_cs_name();
            let n = cs_name.trim_start_matches('\\');
            let has_matching_meaning = props.get("meaning").is_some_and(|m| {
              if let Stored::String(s) = m {
                arena::with(*s, |ms| ms == n)
              } else {
                false
              }
            });
            if !has_matching_meaning {
              props.insert("name", Stored::String(arena::pin(n)));
            }
          }
          Tbox::new(
            arena::pin_char(mathglyph),
            None,
            None,
            if local {
              Tokens!(
                T_CS!("\\mathchar"),
                self.value.as_ref().unwrap().revert()?,
                T_CS!("\\relax")
              )
            } else {
              Tokens!(self.cs)
            },
            props,
          )
        } else {
          let value = self.value.clone().unwrap().value_of();
          let declared = self.declared_glyph();
          // The slot measures a glyph of the font in force only.
          let slot = declared.map_or(value, |_| i64::from(u32::MAX));
          let glyph = declared
            .or_else(|| font::decode_char_code(value, Some(&self.get_cs_name())))
            .unwrap_or_else(|| pin!(""));
          // Perl CharDef.pm L61-62: a TEXT \chardef invoked IN math still
          // gets its unicode math properties, so the dump's `\&` (CD 38)
          // in `$\&\&$` carries role/meaning instead of injecting a bare
          // `&` the math parser reads as an alignment tab. Required for
          // dropping the plain_constructs `\#`/`\&`/… overrides that
          // shadowed the dump CharDefs (and with them the numeric value —
          // `\catcode\#14` read 0; varindex family, misdefined:# cluster).
          if state::lookup_bool("IN_MATH") {
            let glyph_char = arena::with(glyph, |g| g.chars().next());
            if let Some(c) = glyph_char
              && let Some(info) = crate::common::mathchar::unicode_math_properties(c)
            {
              if let Some(role) = info.role
                && !props.contains_key("role")
              {
                props.insert("role", Stored::String(arena::pin(role)));
              }
              if let Some(meaning) = info.meaning
                && !props.contains_key("meaning")
              {
                props.insert("meaning", Stored::String(arena::pin(meaning)));
              }
            }
          }
          Tbox::new(
            glyph,
            None,
            None,
            if local {
              Tokens!(
                T_CS!("\\char"),
                self.value.as_ref().unwrap().revert()?,
                T_CS!("\\relax")
              )
            } else {
              Tokens!(self.cs)
            },
            props,
          )
          .with_tfm_slot(u32::try_from(slot).unwrap_or(u32::MAX))
        },
      )]);
    }

    // my $profiled = $state->lookupValue('PROFILING') && ($LaTeXML::CURRENT_TOKEN || $$self{cs});
    // LaTeXML::Core::Definition::startProfiling($profiled, 'digest') if $profiled;
    let args = self.read_arguments()?;
    {
      let _operand = gullet::operand_lookahead();
      gullet::read_keyword(&["="])?;
    }
    let reads = state::inexact_length_reads();
    let value = gullet::read_value(self.register_type().unwrap())?;
    if state::inexact_length_reads() != reads
      && let RegisterValue::Dimension(_) | RegisterValue::Glue(_) = value
    {
      state::note_length_assigned(self.cs.get_cs_name(), value.clone().value_of(), reads);
    }

    self.set_value(value, None, args)?;

    state::after_assignment()?;
    // # Tracing ?
    // LaTeXML::Core::Definition::stopProfiling($profiled, 'digest') if $profiled;

    Ok(Vec::new())
  }

  fn before_digest(&self) -> Option<&Vec<BeforeDigestClosure>> { None }
  fn after_digest(&self) -> Option<&Vec<DigestionClosure>> { None }
  fn read_arguments(&self) -> Result<Vec<ArgWrap>> {
    let params = &self.parameters;
    match params {
      None => Ok(Vec::new()),
      Some(params) => params.read_arguments(Some(self)),
    }
  }

  fn do_absorption(&self, _document: &mut Document, _whatsit: &Whatsit) -> Result<Vec<Node>> {
    fatal!(
      Definition,
      Unexpected,
      "do_absorption on Primitive should never be called!"
    );
  }
  fn value_of(&self, args: Vec<ArgWrap>) -> Option<RegisterValue> {
    if matches!(self.register_type, RegisterType::CharDef) {
      self.value.clone()
    } else if let Some(ref getter) = self.getter {
      getter(args)
    } else {
      let key = self.value_key(&args, ToString::to_string);
      let value: Option<RegisterValue> = state::with_value_sym(key, |v_opt| match v_opt {
        Some(v) => v.into(),
        None => self.default.clone(),
      });
      state::note_register_read(self.cs.get_cs_name(), || match &value {
        Some(RegisterValue::Dimension(d)) => Some(d.value_of()),
        Some(RegisterValue::Glue(g)) => Some(g.value_of()),
        _ => None,
      });
      value
    }
  }
  fn register_type(&self) -> Option<RegisterType> { Some(self.register_type) }
}

impl Register {
  /// What a `\chardef` prints here: its math glyph, or its code's glyph in its own encoding or the current font's (as
  /// `invoke_primitive` digests it); `None` for any other register.
  pub fn chardef_glyph(&self) -> Option<SymStr> {
    if !matches!(self.register_type, RegisterType::CharDef) {
      return None;
    }
    if let Some(glyph) = self.mathglyph {
      return Some(arena::pin_char(glyph));
    }
    self
      .declared_glyph()
      .or_else(|| font::decode_char_code(self.value.clone()?.value_of(), None))
  }
  /// The glyph of a text symbol's `\chardef` where the font in force is of another encoding: its slot in its own
  /// (Perl CharDef.pm:56-57). In its own encoding the font decides, whose family may have a map of its own.
  fn declared_glyph(&self) -> Option<SymStr> {
    let encoding = arena::with(self.encoding?, ToString::to_string);
    let slot = u8::try_from(self.value.clone()?.value_of()).ok()?;
    let font = state::lookup_font();
    let in_force = font.as_deref().and_then(|font| font.get_encoding());
    if in_force.map_or("OT1", |name| name.as_ref()) == encoding {
      return None;
    }
    font::decode_str(slot, Some(encoding), false)
  }
  /// The State key of this register's value for `args` (Perl Register.pm:52-56, the address
  /// followed by the arguments' text). A number argument (`\count255`) is written as its
  /// digits directly; any other argument by `text`, the caller's rendering of it.
  fn value_key(&self, args: &[ArgWrap], text: impl Fn(&ArgWrap) -> String) -> SymStr {
    if args.is_empty() {
      if let Some(sym) = self.address_sym.get() {
        return sym;
      }
      let sym = arena::pin(&self.address);
      self.address_sym.set(Some(sym));
      return sym;
    }
    let mut key = String::with_capacity(self.address.len() + 8);
    key.push_str(&self.address);
    for arg in args {
      match arg {
        ArgWrap::Number(n) => {
          use std::fmt::Write;
          let _ = write!(key, "{}", n.value_of());
        },
        other => key.push_str(&text(other)),
      }
    }
    arena::pin(&key)
  }

  /// checks the readonly flag
  pub fn is_readonly(&self) -> bool { self.readonly }
  /// A CharDef is a specialized register;
  /// You can't assign it; when you invoke the control sequence, it returns
  /// the result of evaluating the character (more like a regular primitive).
  /// When `mathglyph` is provided, it is the unicode corresponding to the `\mathchar` of `value`
  pub fn new_chardef(
    cs: Token,
    value: Option<RegisterValue>,
    mathglyph: Option<char>,
    role: Option<SymStr>,
  ) -> Self {
    Register {
      cs,
      parameters: None,
      value,
      mathglyph,
      encoding: text_symbol_encoding(&cs),
      role,
      chardef_props: HashMap::default(),
      address_sym: Cell::new(None),
      register_type: RegisterType::CharDef,
      readonly: true,
      locator: gullet::get_locator(),
      ..Register::default()
    }
  }

  /// A math CharDef is like a regular CharDef but stores additional decoded math properties
  /// (meaning, stretchy, scriptpos, mathstyle, chardef_name, etc.)
  /// Perl: LaTeXML::Core::Definition::CharDef->new($cs, 'math', $value)
  pub fn new_math_chardef(
    cs: Token,
    value: Option<RegisterValue>,
    mathglyph: Option<char>,
    role: Option<SymStr>,
    props: CharDefProps,
  ) -> Self {
    let chardef_props = props.to_hashmap();
    Register {
      cs,
      parameters: None,
      value,
      mathglyph,
      role,
      chardef_props,
      register_type: RegisterType::CharDef,
      readonly: true,
      locator: gullet::get_locator(),
      ..Register::default()
    }
  }

  pub fn get_address(&self) -> Cow<'_, str> {
    if self.address.is_empty() {
      self.get_cs_name()
    } else {
      Cow::Borrowed(&self.address)
    }
  }
}

/// The encoding of a text symbol's `\chardef`, `\<enc>\cs` by latex.ltx:9855's `\csname#3\string#2\endcsname`: Perl's
/// `encoding` field, read from the name because a format's record holds none (nor does mathtext.sty:113's `\chardef`).
pub(crate) fn text_symbol_encoding(cs: &Token) -> Option<SymStr> {
  cs.with_cs_name(|name| {
    let (encoding, symbol) = name.strip_prefix('\\')?.split_once('\\')?;
    (!encoding.is_empty() && !symbol.is_empty()).then(|| encoding.to_string())
  })
  .map(arena::pin)
}

pub struct CharDefProps {
  pub meaning:        Option<SymStr>,
  // pub name: Option<SymStr>,  // chardef_name: synthesized at invoke time from CS name
  pub stretchy:       Option<SymStr>,
  pub scriptpos:      Option<SymStr>,
  pub mathstyle:      Option<SymStr>,
  pub need_scriptpos: bool,
  pub need_mathstyle: bool,
}
impl CharDefProps {
  fn to_hashmap(&self) -> HashMap<Stored> {
    let mut chardef_props = HashMap::default();
    if let Some(m) = self.meaning {
      chardef_props.insert("meaning", Stored::String(m));
    }
    // if let Some(n) = self.name {
    //   chardef_props.insert("name", Stored::String(n));
    // }
    if let Some(s) = self.stretchy {
      chardef_props.insert("stretchy", Stored::String(s));
    }
    if let Some(sp) = self.scriptpos {
      chardef_props.insert("scriptpos", Stored::String(sp));
    }
    if let Some(ms) = self.mathstyle {
      chardef_props.insert("mathstyle", Stored::String(ms));
    }
    if self.need_scriptpos {
      chardef_props.insert("need_scriptpos", Stored::Bool(true));
    }
    if self.need_mathstyle {
      chardef_props.insert("need_mathstyle", Stored::Bool(true));
    }
    chardef_props
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn register_type_number_and_chardef_equal() {
    // Perl parity: Number and CharDef are considered equal — a
    // CharDef register can be assigned/compared as a Number.
    // Documented in the `RegisterType::PartialEq trap` wisdom memory.
    assert_eq!(RegisterType::Number, RegisterType::CharDef);
    assert_eq!(RegisterType::CharDef, RegisterType::Number);
  }

  #[test]
  fn register_type_distinct_between_other_variants() {
    assert_ne!(RegisterType::Number, RegisterType::Dimension);
    assert_ne!(RegisterType::Dimension, RegisterType::MuDimension);
    assert_ne!(RegisterType::Glue, RegisterType::MuGlue);
    assert_ne!(RegisterType::Token, RegisterType::Tokens);
  }

  #[test]
  fn register_type_self_equality() {
    // Each variant equals itself (except Any interactions).
    for rt in [
      RegisterType::Number,
      RegisterType::Dimension,
      RegisterType::MuDimension,
      RegisterType::Glue,
      RegisterType::MuGlue,
      RegisterType::Token,
      RegisterType::Tokens,
    ] {
      assert_eq!(rt, rt.clone(), "{rt:?}");
    }
  }

  #[test]
  fn register_value_from_number() {
    let n = Number::new(42);
    let rv: RegisterValue = n.into();
    match rv {
      RegisterValue::Number(v) => assert_eq!(v.value_of(), 42),
      other => panic!("expected Number, got {other:?}"),
    }
  }

  #[test]
  fn register_value_from_dimension() {
    let d = Dimension::new(65536);
    let rv: RegisterValue = d.into();
    match rv {
      RegisterValue::Dimension(v) => assert_eq!(v.value_of(), 65536),
      other => panic!("expected Dimension, got {other:?}"),
    }
  }

  #[test]
  fn register_value_from_pair() {
    use crate::common::{float::Float, pair::Pair};
    let p = Pair::new(Float(1.0), Float(2.0));
    let rv: RegisterValue = p.into();
    match rv {
      RegisterValue::Pair(_) => {},
      other => panic!("expected Pair, got {other:?}"),
    }
  }

  #[test]
  fn register_type_from_value() {
    // From<&RegisterValue> for RegisterType extracts the type tag.
    let n = RegisterValue::Number(Number::new(1));
    let d = RegisterValue::Dimension(Dimension::new(1));
    assert_eq!(RegisterType::from(&n), RegisterType::Number);
    assert_eq!(RegisterType::from(&d), RegisterType::Dimension);
  }

  #[test]
  fn register_value_equality() {
    let a = RegisterValue::Number(Number::new(42));
    let b = RegisterValue::Number(Number::new(42));
    let c = RegisterValue::Number(Number::new(43));
    assert_eq!(a, b);
    assert_ne!(a, c);
  }
}

//===============================================================================
