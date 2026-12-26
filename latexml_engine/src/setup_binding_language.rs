#[macro_export]
macro_rules! LoadDefinitions {
  ($body:block) => {
    pub fn load_definitions() -> Result<()> {
      $body
      Ok(())
    }
  };
}

//======================================================================
// Defining new Control-sequence Parameter types.
//======================================================================
#[macro_export]
macro_rules! DefParameterTypeWO {
  ($name:ident, $param:expr_2021) => {
    assign_mapping(
      "PARAMETER_TYPES",
      stringify!($name),
      Some(Stored::Parameter(Rc::new($param))),
    )
  };
}

#[macro_export]
macro_rules! LoadPool {
  ($name:expr_2021) => {{
    input_definitions($name, InputDefinitionOptions {
      extension: Some(Cow::Borrowed("pool")),
      ..InputDefinitionOptions::default()
    })?
  }};
}

#[macro_export]
macro_rules! InputDefinitions {
  ($name:expr_2021) => {{
    input_definitions($name, InputDefinitionOptions::default())?
  }};
  ($name: expr_2021, $($key:ident => $value:expr_2021),*) => {
    input_definitions($name, NewDefault!(InputDefinitionOptions, $($key => $value),*))?
  }
}

/// Loader shorthand for pool dependencies. Mirrors Perl `LoadPool` —
/// honors `<name>.pool_loaded` (the Rust port's analogue of Perl's
/// `<name>.pool.ltxml_loaded` from `Package.pm::loadLTXML`
/// L2311-2316; Rust drops the `.ltxml` suffix since the suffix has
/// no meaning in our world — see existing reads at
/// `tex_file_io.rs:199`, `mathchar.rs:889`). Already-loaded pools
/// are skipped; the flag is set before the body runs (matches Perl
/// L2315: `AssignValue(... _loaded => 1, 'global')`).
///
/// To force a re-load (Perl `latex_constructs.pool.ltxml` L19-20
/// pattern: `AssignValue('<name>.pool.ltxml_loaded' => undef);
/// LoadPool('<name>')`), clear the flag first via
/// `state::assign_value("<name>.pool_loaded", Stored::None,
/// Some(Scope::Global))` and then call `InnerPool!(<name>)`.
#[macro_export]
macro_rules! InnerPool {
  ($name:ident) => {{
    let __pool_flag = concat!(stringify!($name), ".pool_loaded");
    if !$crate::prelude::lookup_bool(__pool_flag) {
      $crate::prelude::state::assign_value(
        __pool_flag,
        true,
        Some($crate::prelude::state::Scope::Global),
      );
      // A plain pool's definitions belong to the plain layer (Perl: their source is
      // `plain_*.pool`, which `isDefinableLaTeX` lets LaTeX redefine).
      let __origin = if stringify!($name).starts_with("plain") {
        ::latexml_core::definition::origin::DefinitionOrigin::Plain
      } else {
        ::latexml_core::definition::origin::DefinitionOrigin::Pool
      };
      ::latexml_core::definition::origin::with_origin(__origin, || {
        $crate::$name::load_definitions()
      })?;
    }
  }};
}

#[macro_export]
macro_rules! RequirePackage {
  ($package:expr_2021) => {{
    require_package($package, RequireOptions::default())?
  }};
  ($package:expr_2021, $options:expr_2021) => {{
    require_package($package, $options)?
  }};
  ($package:expr_2021, $($key:ident => $val:expr_2021),*) => {{
    let require_package_options = NewDefault!(RequireOptions, $($key=>$val),*);
    require_package($package, require_package_options)?
  }};
}
#[macro_export]
#[rustfmt::skip] // arms carry edition-2024 `:expr_2021` markers that push past 100 cols
/// A binding's class load, then the "has chapters" step for it, as at a raw class's `\LoadClass` return
/// (`settle_chapter_after_class_load`, OXIDIZED_DESIGN #179): a binding built on report or book has the kernel's
/// `\chapter` for the rest of its load. `withoptions => true` is Perl's `LoadClass($class, withoptions => 1)`
/// (`load_class_with_options`: the class takes the document's options). Every binding's class load goes through it.
macro_rules! LoadClass {
  ($class:expr_2021) => {{
    load_class($class, Vec::new(), Tokens!())?;
    $crate::latex_constructs::settle_chapter_after_class_load()?
  }};
  ($class:expr_2021, withoptions => true) => {{
    load_class_with_options($class, Tokens!())?;
    $crate::latex_constructs::settle_chapter_after_class_load()?
  }};
  ($class:expr_2021, $options:expr_2021, $after:expr_2021) => {{
    load_class($class, $options, $after)?;
    $crate::latex_constructs::settle_chapter_after_class_load()?
  }};
}

#[macro_export]
macro_rules! DeclareFontMap {
  ($name:expr_2021, $map:expr_2021, $family:expr_2021) => {{
    let mapname = s!("{}_{}_fontmap", $name, $family);
    let map: Rc<[Option<char>]> = $map;
    state::assign_value(&mapname, map, Some(Scope::Global));
  }};
  ($name:expr_2021, $map:expr_2021) => {{
    let mapname = s!("{}_fontmap", $name);
    let map: Rc<[Option<char>]> = $map;
    state::assign_value(&mapname, map, Some(Scope::Global));
  }};
}

/// Declare multi-char overrides for font map positions that need more than one character.
/// Usage: `DeclareFontMapMultichar!("T2B", { 0x80 => "\u{04F6}\u{0336}", 0x91 => "C\u{0337}" });`, or for a family's
/// own map (`DeclareFontMap!("U", map, "blackboard")`), `DeclareFontMapMultichar!("U", "blackboard", { … })`.
#[macro_export]
macro_rules! DeclareFontMapMultichar {
  ($name:expr_2021, { $($pos:expr_2021 => $str:expr_2021),* $(,)? }) => {{
    let mapname = s!("{}_fontmap_multichar", $name);
    let map: HashMap<String, String> = [
      $( ($pos.to_string(), $str.to_string()), )*
    ].into_iter().collect();
    state::assign_value(&mapname, map, Some(Scope::Global));
  }};
  ($name:expr_2021, $family:expr_2021, { $($pos:expr_2021 => $str:expr_2021),* $(,)? }) => {{
    let mapname = s!("{}_{}_fontmap_multichar", $name, $family);
    let map: HashMap<String, String> = [
      $( ($pos.to_string(), $str.to_string()), )*
    ].into_iter().collect();
    state::assign_value(&mapname, map, Some(Scope::Global));
  }};
}

#[macro_export]
macro_rules! FindFile {
  ($name:expr_2021) => {
    find_file($name, None)
  };
  ($name:expr_2021, type => $ext:literal) => {
    find_file(
      $name,
      Some(FindFileOptions {
        ext_type: Some(Cow::Borrowed($ext)),
        ..FindFileOptions::default()
      }),
    )
  };
}

// ======================================================================
// Color
#[macro_export]
macro_rules! LookupColor {
  ($name:expr_2021) => {{
    if let Some(color) = LookupValue!(&s!("color_{}", $name)) {
      color.to_string()
    } else {
      Error!("undefined", $name, s!("color '{}' is undefined...", $name));
      "Black";
    }
  }};
}

// sub DefColor {
//   my ($name, $color, $scope) = @_;
//   return unless ref $color;
//   my ($model, @spec) = @$color;
//   $scope = 'global' if $state->lookupDefinition(T_CS('\ifglobalcolors')) &&
// IfCondition(T_CS('\ifglobalcolors'));   AssignValue('color_' . $name => $color, $scope);
//   # We could store these pieces separately,or in a list for above,
//   # so that extract could use them more reasonably?
//   # This is perhaps too xcolor specific?
//   DefMacroI('\\\\color@' . $name, undef,
//     '\relax\relax{' . join(' ', $model, @spec) . '}{' . $model . '}{' . join(',', @spec) . '}',
//     scope => $scope);
//   return; }

// # Need 3 things for Derived Models:
// #   derivedfrom  : the core model that this model is "derived from"
// #   convertto    : code to convert to the (a) core model
// #   convertfrom  : code to convert from the core model
// sub DefColorModel {
//   my ($model, $coremodel, $tocore, $fromcore) = @_;
//   AssignValue('derived_color_model_' . $model => [$coremodel, $tocore, $fromcore], 'global');
//   return; }

#[macro_export]
macro_rules! DefRewrite {
  ($($input:tt)+) => {{
    let rewrite_options = defi_opts!(@munch ($($input)*) -> {RewriteOptions,});
    push_value("DOCUMENT_REWRITE_RULES",
      Rewrite::new("text", rewrite_options))?;
  }};
}

#[macro_export]
macro_rules! DefMathRewrite {
  ($($input:tt)+) => {{
    let rewrite_options = defi_opts!(@munch ($($input)*) -> {RewriteOptions,});
    push_value("DOCUMENT_REWRITE_RULES",
      Rewrite::new("math", rewrite_options))?;
  }};
}

// #======================================================================
// # Defining "Ligatures" rules that act on the DOM
// # These are actually a sort of rewrite that is applied while the doom
// # is being constructed, in particular as each node is closed.

// my $ligature_options = {    # [CONSTANT]
//   fontTest => 1 };

// sub DefLigature {
//   my ($regexp, $replacement, %options) = @_;
//   CheckOptions("DefLigature", $ligature_options, %options);
//   UnshiftValue('TEXT_LIGATURES',
//     { regexp => $regexp,
//       code => sub { $_[0] =~ s/$regexp/$replacement/g; $_[0]; },
//       %options });
//   return; }

#[macro_export]
macro_rules! DefMathLigature {
  ($pattern:literal, $replacement:literal, $($input:tt)+) => {{
    let attr = defi_opts!(@munch ($($input)*) -> {MathLigatureOptions,});
    let chars    = $pattern.chars().rev().collect::<Vec<_>>();
    let ntomatch = chars.len();
    let matcher : Option<LigatureMatcher> = Some(Rc::new(
      move |_document: &mut Document, node_opt: &mut Node| {
      // Perl Package.pm:3116-3121: only a character still to match needs a node, so a
      // ligature may start its container (`\[...\]`, a `&:=` cell). Golden:
      // latexml_oxide/tests/parse/math_lexemes.tex#ligature_starts_its_container.
      let mut node = Some(node_opt.clone());
      for c in chars.iter() {
        let Some(current) = node else {
          return Ok(None);
        };
        if model::with_node_qname(&current, |qname| qname != "ltx:XMTok") ||
           current.as_readonly().with_content(|text| text != c.encode_utf8(&mut [0; 4])) {
          return Ok(None);
        }
        node = current.get_prev_sibling();
      }
      if ntomatch > 0 {
        Ok(Some((ntomatch, $replacement.to_string(), attr.clone())))
      } else {
        Ok(None)
      }
    }));
    let id = generate_ligature_id();
    unshift_value("MATH_LIGATURES", vec![Ligature {
      id,
      matcher,
      code: None,
      font_test: None,
      regex: None,
    }]);
  }};
  (matcher => sub[$document:ident, $node:ident] $code:block) => {{
    let id = generate_ligature_id();
    let matcher : Option<LigatureMatcher> = Some(Rc::new(
      |$document: &mut Document, $node: &mut Node| $code));
      unshift_value("MATH_LIGATURES", vec![Ligature {
        id,
        matcher,
        code: None,
        font_test: None,
        regex: None,
      }]);
  }};
}

#[macro_export]
macro_rules! DefConditional(
  // test with explicit arguments can get typed at compile-time
  ($proto:literal, sub [( $($var:ident),* )]
    $body:block $($input:tt)*) => {{
    compile_prototype_for_typed_conditional!($proto, sub [ ( $($var),* )]
      $body $($input)*)
  }};
  // test is always a rust closure
  ($proto:literal, sub [$args:ident]
    $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConditionalOptions,});
    let (cs, paramlist) = parse_prototype!($proto);
    let test : ConditionalClosure = Rc::new(move |mut $args| {
      $body.into_bool_result() });
    def_conditional(cs, paramlist, Some(test), options)?;
  }};
  // other shorthand cases
  ($proto:literal, $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConditionalOptions,});
    let (cs, paramlist) = parse_prototype!($proto);
    let test : ConditionalClosure = Rc::new(move |_args| {
      $body.into_bool_result() });
    def_conditional(cs, paramlist, Some(test), options)?;
  }};
  ($proto:literal $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConditionalOptions,});
    let (cs, paramlist) = parse_prototype!($proto);
    def_conditional(cs, paramlist, None, options)?;
  }};
  // internal, just declare CS
  ($cs:ident, None  $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConditionalOptions,});
    def_conditional($cs, None, None, options)?;
  }};
);

/// Small helper used by TypedMacro / TypedPrimitive / … to fix the
/// array size at compile time. Exported so downstream crates
/// (`latexml_contrib`) can expand the typed-`sub[(…)]` syntax too.
#[macro_export]
macro_rules! count {
  () => (0usize);
  ( $x:tt $($xs:tt)* ) => (1usize + $crate::count!($($xs)*));
}

#[macro_export]
macro_rules! TypedConditional {
  ($cs:literal, $these_parameters:ident,
      sub [( $($var:ident),* ):($($ptype:ident),*)]
      $body:block $($input:tt)*) => {{

    let options = defi_opts!(@munch ($($input)*) -> {ConditionalOptions,});
    let closure : ConditionalClosure =  Rc::new(
    move |args: Vec<ArgWrap>| {
      // `IfCondition($if, @args)` (Package.pm:1238) may pass fewer: the rest is Perl's undef, a silent default.
      let mut args = args.into_iter();
      let [$($var),*] : [(ArgWrap, bool); $crate::count!($($var)*)] =
        std::array::from_fn(|_| args.next().map_or((ArgWrap::None, true), |a| (a, false)));
      $(
          let $var: parameter_rust_type!($ptype) = match $var.0.try_into() {
            Ok(v) => v,
            Err(_) if $var.1 => <parameter_rust_type!($ptype)>::default(),
            Err(e) => {
              Error!("expected", "argument", e);
              <parameter_rust_type!($ptype)>::default()
            }
          };
      )*
      $body.into_bool_result()
    });
    def_conditional(T_CS!($cs), $these_parameters, Some(closure), options)?;
  }};
}

// sub IfCondition {
//   my ($if, @args) = @_;
//   my $gullet = $state->getStomach->getGullet;
//   $if = coerceCS($if);
//   my ($defn, $test);
//   if (($defn = $state->lookupDefinition($if))
//     && (($$defn{conditional_type} || '') eq 'if') && ($test = $defn->getTest)) {
//     return &$test($gullet, @args); }
//   elsif (XEquals($if, T_CS('\iftrue'))) {
//     return 1; }
//   elsif (XEquals($if, T_CS('\iffalse'))) {
//     return 0; }
//   else {
//     Error('expected', 'conditional', $gullet,
//       "Expected a conditional, got '" . ToString($if) . "'");
//     return; } }

// # Used only for regular \newif type conditions
// sub SetCondition {
//   my ($if, $value, $scope) = @_;
//   my ($defn, $test);
//   # We'll accept any conditional \ifxxx, providing it takes no arguments
//   if (($defn = $state->lookupDefinition($if)) && (($$defn{conditional_type} || '') eq 'if')
//     && !$defn->getParameters) {
//     Let($if, ($value ? T_CS('\iftrue') : T_CS('\iffalse')), $scope) }
//   else {
//     Error('expected', 'conditional', $state->getStomach,
//       "Expected a conditional defined by \\newif, got '" . ToString($if) . "'"); }
//   return; }

/// Define a primitive control sequence.
///
/// Primitives are executed in the Stomach.
/// The $replacement should be a sub which returns nothing, or a list of `Box`'s or `Whatsit`'s.
/// The options are:
///    is_prefix  : 1 for things like \global, \long, etc.
///    registerType : for parameters (but needs to be worked into `DefParameter`, below).
#[macro_export]
macro_rules! DefPrimitive {
  // Case: simple literal replacement — a string body, as Perl's `DefPrimitive($proto, $string)`:
  // `Primitive::invoke` enters horizontal mode for a defined string (Primitive.pm:73, even `''`;
  // `def_primitive` makes it the prologue) and boxes it, reverting to the CS or its alias and the
  // reverted arguments. A closure returning the box skipped the mode switch (`\copyright{} x`
  // lost its space, witness 2605.01273; wasysym's `\ataribox`, a K13 finding). Perl's `undef`
  // replacement is `None`.
  ($proto:literal, $replacement:literal $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let (cs, params) = parse_prototype!($proto);
    let body = PrimitiveBody::String(arena::pin_static($replacement));
    def_primitive(cs, params, Some(body), options)?;
  }};
  // closure with literal prototype
  ($proto:literal, sub[( $($var:ident),* )]
    $body:block $($input:tt)*) => {{
    compile_prototype_for_typed_primitive!($proto, sub [( $($var),* )]
      $body $($input)*)
  }};
  // Case: closure pattern replacement
  ($proto:expr_2021, sub[$args:ident]
    $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let (cs, params) = parse_prototype!($proto);
    let closure : PrimitiveBody = PrimitiveBody::Closure(Rc::new(
      move |$args: Vec<ArgWrap>| {
        $body.into_digested_result()
      }));
    def_primitive(cs, params, Some(closure), options)?;
  }};
  // Case: cs-noparams with closure pattern replacement
  ($cs:expr_2021, None, sub[$args:ident]
    $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let closure = PrimitiveBody::Closure(Rc::new(
      move |$args: Vec<ArgWrap>| {
        $body.into_digested_result()
      }));
    def_primitive($cs, None, Some(closure), options)?;
  }};
  // Case: cs-noparams with closure block
  ($cs:expr_2021, None, $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let closure = PrimitiveBody::Closure(Rc::new(
      move |_args: Vec<ArgWrap>| {
        $body.into_digested_result()
      }));
    def_primitive($cs, None, Some(closure), options)?;
  }};
  // Case: cs-noparams with replacement expr
  ($cs:expr_2021, None, $body:literal, $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let pbody = PrimitiveBody::String(arena::pin_static($body));
    def_primitive($cs, None, Some(pbody), options)?;
  }};
  // Case: no replacement
  ($proto:literal, None $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let (cs, params) = parse_prototype!($proto);
    def_primitive(cs, params, None, options)?;
  }};
  // Case: no params, no replacement
  ($cs:expr_2021, None, None $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    def_primitive($cs, None, None, options)?;
  }};

  // Case: closure block with implicit arguments
  ($proto:expr_2021, $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let (cs, params) = parse_prototype!($proto);
    let closure = PrimitiveBody::Closure(Rc::new(
      move |_args: Vec<ArgWrap>| {
        $body.into_digested_result()
      }));
    def_primitive(cs, params, Some(closure), options)?;
  }};
  // Case: direct closure provided (for reasons of reusing the same closure in several definitions)
  ($proto:expr_2021, $replacement_closure:expr_2021, $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    def_primitive($proto, $replacement_closure, options)?;
  }};
  ($proto:expr_2021, $replacement_closure:expr_2021) => {{
    let (cs, params) = parse_prototype!($proto);
    def_primitive(cs, params, $replacement_closure, PrimitiveOptions::default())?;
  }};
  // Case: a literal prototype mapped to nothing, will simply eat args and drop.
  ($proto:literal) => {{
    let (cs, params) = parse_prototype!($proto);
    def_primitive(cs, params, None, PrimitiveOptions::default())?;
  }};
}

#[macro_export]
macro_rules! TypedPrimitive {
  ($cs:literal, $these_parameters:ident ,
      sub [( $($var:ident),* ):($($ptype:ident),*)]
      $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {PrimitiveOptions,});
    let replacement_closure =  PrimitiveBody::Closure(Rc::new(
    move |args: Vec<ArgWrap>| {
      let [$($var),*] : [_; $crate::count!($($var)*)] = args.try_into().unwrap();
      $(
        // TODO: How do we fine-tune the match body based on whether we have an Infallible try_into?
        #[allow(warnings)]
        let $var: parameter_rust_type!($ptype) = match $var.try_into() {
          Ok(v) => v,
          Err(e) => {
            Error!("expected", "argument", e);
            <parameter_rust_type!($ptype)>::default()
          }
        };
      )*
      $body.into_digested_result()
    }));
    def_primitive(T_CS!($cs), $these_parameters, Some(replacement_closure), options)?;
  }};
}

#[macro_export]
/// Perl `LookupRegister($cs, @parameters)` (Package.pm:1360-1369); a cs that is not a register Warns
/// ([`warn_not_register`](latexml_core::state::warn_not_register)) and reads as the default value (Perl `undef`).
macro_rules! LookupRegister {
  ($cs:expr_2021) => {
    $crate::LookupRegister!($cs, Vec::new())
  };
  ($cs:expr_2021, $parameters:expr_2021) => {{
    let cs = ::latexml_core::binding::def::macros::register_cs($cs);
    match ::latexml_core::state::lookup_register_definition(&cs) {
      Some(defn) => defn.value_of($parameters).unwrap_or_default(),
      None => {
        ::latexml_core::state::warn_not_register(&cs);
        RegisterValue::default()
      },
    }
  }};
}

#[macro_export]
macro_rules! LookupRegisterOrDefault {
  ($cs:expr_2021) => {
    LookupRegisterOrDefault!($cs, Vec::new())
  };
  ($cs:expr_2021, $parameters:expr_2021) => {
    if let Some(defn) = { state::lookup_register_definition(&T_CS!($cs)) } {
      defn.value_of($parameters).unwrap_or_default()
    } else {
      RegisterValue::default()
    }
  };
}

// sub LookupDimension {
//   my ($cs) = @_;
//   my $defn;
//   $cs = T_CS($cs) unless ref $cs;
//   if (my $defn = $state->lookupDefinition($cs)) {
//     if ($defn->isRegister) {    # Easy (and proper) case.
//       return $defn->valueOf; }
//     else {
//       $state->getStomach->getGullet->readingFromMouth(LaTeXML::Core::Mouth->new(), sub { # start
// with empty mouth           my ($gullet) = @_;
//           $gullet->unread($cs);    # but put back tokens to be read
//           return $gullet->readDimension; }); } }
//   else {
//     Warn('expected', 'register', $state->getStomach,
//       "The control sequence " . ToString($cs) . " is not a register"); }
//   return Dimension(0); }

//======================================================================
// Define a constructor control sequence.
//======================================================================
// The arguments, if any, will be collected and processed in the Stomach, and
// a Whatsit will be constructed.
// It is the Whatsit that will be processed in the Document: It is responsible
// for constructing XML Nodes.  The $replacement should be a sub which inserts nodes,
// or a string specifying a constructor pattern (See somewhere).
//
// Options are:
//   bounded         : any side effects of before/after daemans are bounded; they are
//                     automatically enclosed by bgroup/egroup pair.
//   mode            : causes a switch into the given mode during the Whatsit building in the
// stomach.   reversion       : a string representing the preferred TeX form of the invocation.
//   beforeDigest    : code to be executed (in the stomach) before parsing & constructing the
// Whatsit.                     Can be used for changing modes, beginning groups, etc.
//   afterDigest     : code to be executed (in the stomach) after parsing & constructing the
// Whatsit.                     useful for setting Whatsit properties,
//   properties      : a hashref listing default values of properties to assign to the Whatsit.
//                     These properties can be used in the constructor.
#[macro_export]
macro_rules! DefConstructor {
  // Closure replacement flavors
  ($proto:literal, sub [ $document:ident, $args:ident, $props:ident ]
    $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    let compiled_replacement : Option<ReplacementClosure> = Some(Rc::new(
      replacement!($document, $args, $props, $body)));
    let (cs, params) = parse_prototype!($proto);
    def_constructor(cs, params, compiled_replacement, options);
  }};
  ($proto:literal, sub [ $document:ident, $args:ident ]
    $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    let _props : ConstructorOptions;
    let compiled_replacement : Option<ReplacementClosure> = Some(Rc::new(
      replacement!($document, $args, _props, $body)));
    let (cs, params) = parse_prototype!($proto);
    def_constructor(cs, params, compiled_replacement, options);
  }};
  ($proto:literal, sub [ $document:ident] $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    let _props : ConstructorOptions;
    let _args : Option<Parameters> = None;
    let compiled_replacement : Option<ReplacementClosure> = Some(Rc::new(
      replacement!($document, _args, _props, $body)));
    let (cs, params) = parse_prototype!($proto);
    def_constructor(cs, params, compiled_replacement, options);
  }};
  ($proto:literal, $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    let _props : ConstructorOptions;
    let _args : Option<Parameters> = None;
    let compiled_replacement : Option<ReplacementClosure> = Some(Rc::new(
      replacement!(_document, _args, _props, $body)));
    let (cs, params) = parse_prototype!($proto);
    def_constructor(cs, params, compiled_replacement, options);
  }};

  // Literal replacement flavors
  ($proto:expr_2021, $replacement:literal) => {{
    let (cs, params) = parse_prototype!($proto);
    let compiled_replacement;
    compile_replacement!(compiled_replacement, $replacement);
    let options =
      ConstructorOptions { template: Some($replacement), ..ConstructorOptions::default() };
    def_constructor(cs, params, compiled_replacement, options);
  }};
  // Pre-parsed prototype flavors
  // Pre-parsed prototype; Closure replacement flavors
  ($cs:expr_2021, $parameters:expr_2021, sub [ $document:ident, $args:ident, $props:ident]
    $body:block, $($input:tt)+) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    let compiled_replacement : Option<ReplacementClosure>= Some(Rc::new(
      replacement!($document, $args, $props, $body)));
    def_constructor($cs, $parameters, compiled_replacement, options);
  }};
  ($cs:expr_2021, $parameters:expr_2021, sub [ $document:ident, $args:ident, $props:ident]
    $body:block) => {{
    let compiled_replacement : Option<ReplacementClosure>= Some(Rc::new(
      replacement!($document, $args, $props, $body)));
    def_constructor($cs, $parameters, compiled_replacement, ConstructorOptions::default());
  }};
  //  Pre-parsed prototype; Literal replacement flavors
  ($cs:expr_2021, $parameters:expr_2021, $replacement:literal) => {{
    let compiled_replacement;
    compile_replacement!(compiled_replacement, $replacement);
    let options =
      ConstructorOptions { template: Some($replacement), ..ConstructorOptions::default() };
    def_constructor($cs, $parameters, compiled_replacement, options);
  }};
  ($cs:expr_2021, $parameters:expr_2021, None) => {{
    def_constructor($cs, $parameters, $replacement, ConstructorOptions::default());
  }};

  // Optioned flavors come last due to :tt munching
  ($cs:expr_2021, $parameters:expr_2021, $replacement:literal, $($input:tt)+) => {{
    let mut options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    options.template = Some($replacement);
    let compiled_replacement;
    compile_replacement!(compiled_replacement, $replacement);
    def_constructor($cs, $parameters, compiled_replacement, options);
  }};
  ($cs:expr_2021, $parameters:expr_2021, None, $($input:tt)+) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    def_constructor($cs, $parameters, None, options);
  }};
  ($proto:expr_2021, $replacement:literal, $($input:tt)+) => {{
    let mut options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    options.template = Some($replacement);
    let (cs, params) = parse_prototype!($proto);
    let compiled_replacement;
    compile_replacement!(compiled_replacement, $replacement);
    def_constructor(cs, params, compiled_replacement, options);
  }};
}

/// A macro that uses latexml_codegen to expand a prototype at compile time,
/// and initialize all parameters with the in-scope state::at runtime.
/// Returns a (cs, parameters) pair.
#[macro_export]
macro_rules! parse_prototype(
  // literals get handled at compile time
  ($proto:literal) => {{
    let (cs, params_opt) : (Token,Option<Parameters>) = compile_prototype!($proto);
    match params_opt {
      Some(params) => (cs, Some(params.init()?)),
      None => (cs, None),
    }
  }};
  ($proto:literal) => {{
    let (cs, params_opt) : (Token,Option<Parameters>) = compile_prototype!($proto);
    match params_opt {
      Some(params) => (cs, Some(params.init()?)),
      None => (cs, None),
    }
  }};
  // expressions get handled at runtime
  ($proto:expr_2021) => {{
    latexml_core::common::def_parser::parse_prototype($proto, true)? }};
);

#[macro_export]
macro_rules! DefEnvironmentWO (
  ($proto_raw:expr_2021, $replacement:expr_2021, $options:expr_2021) => ({
  use latexml_core::util::text::*;
  let mut proto = $proto_raw.to_string().trim_start().to_string();
  let name = extract_bracketed(&mut proto, Some(&Delimiter::Brace)).unwrap_or_default();
  let paramlist_str = proto.trim_start().to_string();
  let paramlist = if paramlist_str.is_empty() {
    None
  } else {
    let cs = T_CS!(s!("\\{}", &name));
    parse_parameters(&paramlist_str, &cs, true)?
  };
  let compiled_replacement;
  compile_replacement!(compiled_replacement, $replacement);

  let options = $options;
  def_environment(name, paramlist, compiled_replacement, options);
}));

#[macro_export]
macro_rules! DefEnvironmentIWO (
  ($proto_raw:expr_2021, $compiled_replacement:expr_2021, $options:expr_2021) => ({
  use latexml_core::util::text::*;
  let mut proto = $proto_raw.to_string().trim_start().to_string();
  let name = extract_bracketed(&mut proto, Some(&Delimiter::Brace)).unwrap_or_default();
  let paramlist_str = proto.trim_start().to_string();
  let paramlist = if paramlist_str.is_empty() {
    None
  } else {
    let cs = T_CS!(s!("\\{}", &name));
    parse_parameters(&paramlist_str, &cs, true)?
  };
  def_environment(name, paramlist, $compiled_replacement, $options);
}));

#[macro_export]
macro_rules! RelaxNGSchema {
  ($name:expr_2021) => {{ select_relaxng_schema($name, None) }};
}

#[macro_export]
macro_rules! RegisterNamespace(
  ($prefix:expr_2021, $namespace:expr_2021) => {
    model::register_namespace($prefix, Some($namespace));
  };
  ($prefix:expr_2021 => $namespace:expr_2021) => {
    RegisterNamespace!($prefix, $namespace)
  };
);
#[macro_export]
macro_rules! RegisterDocumentNamespace(
  ($prefix:expr_2021, $namespace:expr_2021) => {
    model::register_document_namespace($prefix, Some($namespace))
  }
);
#[macro_export]
/// Perl `RequireResource($resource, %options)`: `RequireResource!("ltx-book.css")`,
/// `RequireResource!(url, type => "text/css")`, or with no name (Perl's `undef`)
/// `RequireResource!(type => "text/css", content => "…")`; the options are
/// `type`, `media` and `content` (`latexml_core::binding::content::require_resource_with`). The binding is the
/// resource's origin (OD #1249).
macro_rules! RequireResource(
  ($($key:ident => $value:expr_2021),+ $(,)?) => {
    require_resource_with::<&str, String>(
      "",
      [$((stringify!($key), $value.to_string())),+],
      latexml_core::document::resource::ResourceOrigin::Binding,
    )?
  };
  ($resource:expr_2021 $(, $key:ident => $value:expr_2021)* $(,)?) => {
    require_resource_with::<&str, String>(
      &$resource.to_string(),
      [$((stringify!($key), $value.to_string())),*],
      latexml_core::document::resource::ResourceOrigin::Binding,
    )?
  };
);

#[macro_export]
macro_rules! defi_math {
  ($cstext:expr_2021, $paramlist:expr_2021, $presentation:expr_2021, $options:expr_2021) => {{
    let options = $options;
    let cs = T_CS!($cstext.to_string());
    let presentation = $presentation.to_string();
    let paramlist: Option<Parameters> = $paramlist;
    def_math(cs, paramlist, presentation, options)?;
  }};
}

//======================================================================
// Counters
//======================================================================
// This is modelled on LaTeX's counter mechanisms, but since it also
// provides support for ID's, even where there is no visible reference number,
// it is defined in genera.
// These id's should be both unique, and parallel the visible reference numbers
// (as much as possible).  Also, for consistency, we add id's to unnumbered
// document elements (eg from \section*); this requires an additional counter
// (eg. UNsection) and  mechanisms to track it.

// Defines a new counter named $ctr.
// If $within is defined, $ctr will be reset whenever $within is incremented.
// Keywords:
//  idprefix : specifies a prefix to be used in sting ID's for document structure elements
//           counted by this counter.  Ie. subsection 3 in section 2 might get: id="S2.SS3"
//  idwithin : specifies that the ID is composed from $idwithin's ID,, even though
//           the counter isn't numbered within it.  (mainly to avoid duplicated ids)
//   nested : a list of counters that correspond to scopes which are "inside" this one.
//           Whenever any definitions scoped to this counter are deactivated,
//           the inner counter's scopes are also deactivated.
//           NOTE: I'm not sure this is even a sensible implementation,
//           or why inner should be different than the counters reset by incrementing this counter.

#[macro_export]
macro_rules! CounterValue {
  ($ctr:expr_2021) => {{ counter_value($ctr)? }};
  ($ctr:expr_2021) => {
    counter_value($ctr)?
  };
}

#[macro_export]
macro_rules! AddToCounter {
  ($ctr:expr_2021, $value:expr_2021) => {
    add_to_counter($ctr, $value.into())?
  };
}
#[macro_export]
macro_rules! StepCounter {
  ($ctr:expr_2021, $noreset:expr_2021) => {
    step_counter($ctr, $noreset)
  };
}

/// convenience macro for `api::counter_dialect::ref_step_counter_by_meaning` (a step through
/// `\refstepcounter`'s current meaning, as LaTeX's own steps are); `noreset` steps directly.
#[macro_export]
macro_rules! RefStepCounter {
  ($ctr:expr_2021) => {
    ref_step_counter_by_meaning($ctr)
  };
  ($ctr:expr_2021, $noreset:expr_2021) => {
    if $noreset {
      ref_step_counter($ctr, true)
    } else {
      ref_step_counter_by_meaning($ctr)
    }
  };
}

/// convenience macro for `api::counter_dialect::ref_step_id`
#[macro_export]
macro_rules! RefStepID {
  ($ctr:expr_2021) => {
    ref_step_id($ctr)
  };
}
/// convenience macro for `api::counter_dialect::ref_current_id`
/// Recycles the last ID without incrementing — useful when a previous
/// ID-ed item got pruned and we want to reuse its identifier.
#[macro_export]
macro_rules! RefCurrentID {
  ($ctr:expr_2021) => {
    ref_current_id($ctr)
  };
}
#[macro_export]
macro_rules! ResetCounter {
  ($ctr:literal) => {{ reset_counter(&T_OTHER!($ctr))? }};
  ($ctr:expr_2021) => {{ reset_counter($ctr)? }};
  ($ctr:expr_2021) => {
    reset_counter($ctr)?
  };
}

/// Return `tokens` with all tokens expanded
#[macro_export]
macro_rules! Expand {
  ($tokens:expr_2021) => {
    do_expand($tokens)?
  };
}

#[macro_export]
macro_rules! Input {
  ($arg:expr_2021) => {
    ::latexml_core::binding::content::input($arg, InputOptions::default())?
  };
}

// /// Return `tokens` with all partial expandsion
// macro_rules! ExpandPartially {
//   ($tokens:expr) => {
//     do_expand_partially($tokens)?
//   };
// }

/// Builds a representation of a single command sequence invoked on a
/// `Vec<Token>` of its arguments.
/// A leading string argument is tokenized (`TokenizeInternal`); if it yields a single
/// token it is interpreted as that command sequence, otherwise the tokens are treated
/// as an "anonymous macro" containing parameter markers like `#1`, with the arguments
/// substituted in (Perl `Invocation`, Package.pm).
#[macro_export]
#[rustfmt::skip] // arms carry edition-2024 `:expr_2021` markers that push past 100 cols
macro_rules! Invocation {
  ($csname:literal) => {{ Invocation!($csname, vec![None]) }};
  ($csname:literal, $args:expr_2021) => {{ build_invocation_str($csname, $args.into_iter().map(Into::into).collect())? }};
  ($token:expr_2021) => {
    Invocation!($token, vec![None])
  };
  ($token:expr_2021, $args:expr_2021) => {
    build_invocation($token, $args.into_iter().map(Into::into).collect())?
  };
}
#[macro_export]
macro_rules! DefLigature {
  ($regex:expr_2021, $replacement:expr_2021, fontTest => sub[$font:ident] $body:block) => {
    let regex_compiled = Regex::new($regex).unwrap();
    let test_closure: Option<FontTestClosure> = Some(Rc::new(move |$font| Ok($body)));
    let new_ligature_id = generate_ligature_id();
    unshift_value("TEXT_LIGATURES", vec![Ligature {
      id:        new_ligature_id,
      regex:     Some($regex.to_string()),
      code:      Some(Rc::new(move |text| {
        regex_compiled.replace_all(text, $replacement).to_string()
      })),
      font_test: test_closure,
      matcher:   None,
    }]);
  };
  ($regex:expr_2021, $replacement:expr_2021) => {
    let regex_compiled = Regex::new($regex).unwrap();
    let new_ligature_id = generate_ligature_id();
    unshift_value("TEXT_LIGATURES", vec![Ligature {
      id:        new_ligature_id,
      regex:     Some($regex.to_string()),
      code:      Some(Rc::new(move |text| {
        regex_compiled.replace_all(text, $replacement).to_string()
      })),
      font_test: None,
      matcher:   None,
    }]);
  };
}

/// The private inner control sequence of a `DefAccent!` accent: letters only
/// (`\lxaccentdot` for `\.`, `\lxaccentumlaut` for `\"`, `\lxaccentu` for
/// `\u`), so it survives every string round trip a document can put an
/// expanded accent through — a `\write`+`\input`, `\scantokens`, titlecaps'
/// `\string`-and-re-read of a word's tokens — under the document's catcodes
/// (`@` OTHER) as well as a package's (`\lx@accent@.` split into the undefined
/// `\lx@accent@` in titlecaps and `\lx` in grafcet, sweep 74).
/// T1's `\DeclareTextComposite` for this engine: the accent applied to ONE
/// alphabetic letter, which the current font prints as itself, whose NFC with
/// the combiner is a single character is that character (the letter's catcode
/// kept); otherwise `None` and the accent takes the `\lx@applyaccent`
/// primitive. See `DefAccent!`.
pub fn accent_composite(
  letter: &[latexml_core::token::Token],
  combiner: char,
) -> Option<latexml_core::token::Token> {
  use latexml_core::{
    common::{arena::pin_char, font::decode_string},
    token::{Catcode, Token},
  };
  use unicode_normalization::UnicodeNormalization;
  let [t] = letter else { return None };
  if !matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER) {
    return None;
  }
  let c = t.with_str(|s| {
    let mut it = s.chars();
    match (it.next(), it.next()) {
      (Some(c), None) if c.is_alphabetic() => Some(c),
      _ => None,
    }
  })?;
  // Only a letter the current font prints as itself: LGR's `i` is ι
  // (lgr_fontmap.rs), so `\"i` is ϊ in pdflatex and in Perl, whose accent
  // combines with the digested (font-decoded) letter; composing the raw `i`
  // gave the Latin ï (greek-fontenc test-lgrenc, char-list). `\lx@applyaccent`
  // digests first, as Perl does. Guard:
  // `greek_text::lgr_accent_combines_with_the_decoded_letter`.
  if decode_string(pin_char(c), None, true) != pin_char(c) {
    return None;
  }
  let composed: String = format!("{c}{combiner}").nfc().collect();
  let mut it = composed.chars();
  match (it.next(), it.next()) {
    (Some(cc), None) => Some(Token::new(cc.to_string(), t.get_catcode())),
    _ => None,
  }
}

/// The composite the current font encoding declares for this accent and
/// argument, when the argument has no precomposed form (`accent_composite`
/// returned `None`): latex.ltx:9938-9947 `\@text@composite` looks up the key
/// `\csname\string\<enc>\<accent>-\string<first token>\endcsname` (the spelling
/// of `latex_constructs` sect08 and of the dumped t1enc.def/ot1enc.def keys)
/// and, when it exists, uses it in place of the accent — the rest of the
/// argument is dropped, as there (T1 `\"{ab}` is ä, pdflatex alike).
/// greek-fontenc.def:221/226
/// `\DeclareTextCompositeCommand{\~}{\LastDeclaredEncoding}{>}{\accpsiliperispomeni}`
/// makes `\~>{\alpha}` the psili + perispomeni on alpha (ἆ, lualatex and
/// pdflatex); without the lookup the tilde landed on the `>` (">̃α",
/// greek-fontenc char-list-alphabeta, alphabeta-doc). A letter the font prints
/// as itself keeps the native path above, so Latin accents on letters are
/// unchanged in every encoding.
///
/// A glyph composite (`\DeclareTextComposite`: sect08's glyph primitive, or a
/// dumped key whose body is the catcode-11 slot character, latex.ltx:9948-9955)
/// is returned as that character, decoded through the encoding — a catcode-11
/// token, as the kernel's is. Returning the KEY made the box revert to the
/// key's name (`$\text{Mart\'{\i}nez}$` under LY1 wrote
/// `tex="…\LY1\'-\i nez…"`) and left an unexpandable token where
/// bibleref-parse.sty:495-507's expand-until-character loop needs a character
/// (`\"\i`). A `\DeclareTextCompositeCommand` key is returned as the key and
/// expands to its commands. `None`: no composite, or a glyph the font would
/// re-map when typeset (an ASCII slot it does not print as itself). Guards:
/// `greek_text::declared_composite_on_a_punctuation_key`,
/// `greek_text::glyph_composite_is_a_character`.
pub fn declared_text_composite(
  accent: &str,
  arg: &[latexml_core::token::Token],
) -> Option<Vec<latexml_core::token::Token>> {
  use latexml_core::{
    common::{
      arena::{self, pin_char},
      font::{decode_str, decode_string, is_unicode_encoding},
      store::Stored,
    },
    definition::{Definition, ExpansionBody, PrimitiveBody},
    state::{lookup_font, lookup_meaning},
    token::{Catcode, Token},
  };
  // `\string` of the first token, `\@empty` for an empty argument
  // (latex.ltx:9938-9940 appends `\@empty` to the argument).
  let first = arg
    .first()
    .map_or_else(|| "\\@empty".to_string(), |t| t.to_string());
  // `\cf@encoding` (latex_constructs sect08): the font's encoding, OT1 when
  // it has none.
  let encoding = lookup_font().map(|font| {
    font
      .get_encoding()
      .map(|e| e.to_string())
      .unwrap_or_else(|| "OT1".to_string())
  })?;
  let key = latexml_core::T_CS!(format!("\\\\{encoding}{accent}-{first}"));
  if !latexml_core::binding::def::dialect::is_defined_token(&key) {
    return None;
  }
  let glyph: String = match lookup_meaning(&key) {
    Some(Stored::Primitive(p)) => match p.replacement {
      Some(PrimitiveBody::String(glyph)) => arena::with(glyph, |g| g.to_string()),
      _ => return Some(vec![key]),
    },
    Some(Stored::Expandable(m)) => match m.get_expansion() {
      Some(ExpansionBody::Tokens(body))
        if body.unlist_ref().len() == 1
          && matches!(
            body.unlist_ref()[0].get_catcode(),
            Catcode::LETTER | Catcode::OTHER
          ) =>
      {
        let code = body.unlist_ref()[0].get_charcode();
        match u8::try_from(code) {
          Ok(slot) if !is_unicode_encoding(&encoding) => {
            arena::with(decode_str(slot, Some(encoding.clone()), false)?, |g| {
              g.to_string()
            })
          },
          _ => body.unlist_ref()[0].to_string(),
        }
      },
      _ => return Some(vec![key]),
    },
    _ => return Some(vec![key]),
  };
  let mut chars = Vec::new();
  for c in glyph.chars() {
    if c.is_ascii() && decode_string(pin_char(c), None, true) != pin_char(c) {
      return None;
    }
    chars.push(Token::new(c.to_string(), Catcode::LETTER));
  }
  (!chars.is_empty()).then_some(chars)
}

/// Whether `cs` names an accent's inner command ([`accent_inner_name`]).
pub fn is_accent_inner(cs: &str) -> bool { cs.starts_with("\\lxaccent") }

pub fn accent_inner_name(accent: &str) -> String {
  let word = match &accent[1..] {
    "'" => "acute",
    "." => "dot",
    "=" => "macron",
    "\"" => "umlaut",
    "^" => "hat",
    "`" => "grave",
    "~" => "tilde",
    name => return format!("\\lxaccent{}", name.replace('@', "at")),
  };
  format!("\\lxaccent{word}")
}

// Defines an accent command using a combining char that follows the
// 1st char of the argument.  In cases where there is no argument, `standalonechar` is used.
#[macro_export]
macro_rules! DefAccent {
  ($accent:literal, $combiningchar:expr_2021, $standalonechar:expr_2021) => {{
    DefAccent!($accent, $combiningchar, $standalonechar, HashMap::default())
  }};
  ($accent:literal, $combiningchar:expr_2021, $standalonechar:expr_2021, below => true) => {{
    DefAccent!($accent, $combiningchar, $standalonechar, map!("below"=>Stored::Bool(true)))
  }};
  // (`alias`: the author's name of an internal one, for the `tex` attribute)
  ($accent:literal, $combiningchar:expr_2021, $standalonechar:expr_2021, below => true,
      alias => $alias:literal) => {{
    DefAccent!($accent, $combiningchar, $standalonechar,
      map!("below"=>Stored::Bool(true), "alias"=>Stored::from($alias)))
  }};
  ($accent:literal, $combiningchar:expr_2021, $standalonechar:expr_2021, $options:expr_2021) => {{
    let mut options : HashMap<String, Stored> = $options;
    if !options.contains_key("above") &&
      !options.get("below").map(|v| matches!(v, Stored::Bool(true))).unwrap_or(false) {
        options.insert("above".to_string(), Stored::Bool(true));
    }
    // Used for converting a char used as an above-accent to a combining char (See \accent)
    if options.get("above").map(|v| matches!(v, Stored::Bool(true))).unwrap_or(false) {
      assign_mapping("accent_combiner_above", $standalonechar, Some($combiningchar));
    } else {
      assign_mapping("accent_combiner_below", $standalonechar, Some($combiningchar));
    }
    let plain_param = Some(Parameters::new(vec![Parameter {
      name: pin!("Plain"), spec: pin!("{}"), ..Parameter::default()
      }.init()?
    ]));
    // OXIDIZED_DESIGN #170 (surpass-Perl, user-approved 2026-08-31): text
    // accents are TWO-LEVEL — the real (protected) accent lives in the
    // space-suffixed CS, and the user-facing name is a plain macro that
    // expands straight to it. pdflatex ground truth (probed 2026-08-31):
    // `\meaning\u` = `macro:->\T1-cmd \u \T1\u ` — a MACRO (so tikzmath's
    // 4-char meaning sniff, tikzlibrarymath.code.tex L22-46, classifies an
    // accent-CS `\tikzmath` variable correctly; 11-doc cluster, witnesses
    // cahierprof-doc, sunpath, colorblind_doc) that stays EXPANDABLE inside
    // `\csname` (the kernel's `\<enc>-cmd` dispatch; our historical
    // csname-accent behavior, guarded by cluster_csname_accent's twemoji
    // fixture, which a literal `\protect` token here broke — the suite
    // caught it). Perl's protected-primitive accents fail the tikzmath
    // half. Guard: cluster_package_guards::accent_meaning_robust_shape.
    // The inner is a PRIVATE, letters-only name, not the control-symbol
    // `\<accent> ` that
    // `\DeclareRobustCommand*\<accent>` (latex.ltx `\DeclareRobustCommand`)
    // uses for its own inner: LaTeX's accent inner is `\OT1\.` (ot1enc.def:52),
    // so babel-spanish's `\let\es@save@dot\.` + `\DeclareRobustCommand*\.{…
    // \es@save@dot}` (spanish.ldf:329-331) keeps a snapshot of the ORIGINAL
    // accent; with `\. ` shared, the redefinition overwrote the snapshot's
    // target and `\.o` cycled forever (latexsheet-esmx, 420 s; batch 56bs).
    let inner_cs = T_CS!($crate::setup_binding_language::accent_inner_name($accent));
    // T1's `\DeclareTextComposite` (t1enc.def; latex.ltx `\DeclareTextComposite`
    // lowercases the slot into the CHARACTER token): under T1 the accent on
    // a letter with a precomposed glyph EXPANDS to that character — `\"o`
    // is the char `ö` after one expansion step, an unexpandable char token
    // that ends any expand-until-not-a-cs loop. Only letters without a slot
    // reach `\add@accent` and the `\accent` primitive. Mirror that: a
    // single letter whose NFC with the combiner is one character expands to
    // it (the letter's catcode kept); everything else — an empty group, a
    // multi-letter group, a non-letter, a pair with no precomposed form —
    // takes `\lx@applyaccent`, the stomach primitive (tex_character.rs).
    // Without this, bibleref-parse.sty:495-507's `\brp@@expandcs` —
    // `\expandafter\brp@@expandcs #1` while `#1` is a control sequence —
    // re-read the inert `\lx@applyaccent` forever (`\brp@parse{IK\"onige}`;
    // the manual's German book names, 420 s timeout; OT1 pdflatex hangs the
    // same way, T1 pdflatex finishes: the composite is what terminates it).
    let accent_str: &'static str = $accent;
    let written = options.get("alias").map_or_else(|| accent_str.to_string(), |alias| alias.to_string());
    let combiner: char = $combiningchar;
    let standalone_str: &'static str = $standalonechar;
    def_macro(inner_cs.clone(), plain_param, ExpansionBody::Closure(Rc::new(move |args| {
      let letter = args.first().map(|a| a.unlist_cow().into_owned()).unwrap_or_default();
      if let Some(composed) = $crate::setup_binding_language::accent_composite(&letter, combiner) {
        return Ok(Tokens!(composed));
      }
      if let Some(composite) =
        $crate::setup_binding_language::declared_text_composite(accent_str, &letter)
      {
        return Ok(Tokens::new(composite));
      }
      let mut toks = vec![
        T_CS!("\\lx@applyaccent"), T_OTHER!(&written),
        Token::new(combiner.to_string(), Catcode::OTHER), T_OTHER!(standalone_str), T_BEGIN!(),
      ];
      toks.extend(letter);
      toks.push(T_END!());
      Ok(Tokens::new(toks))
    })), Some(ExpandableOptions{protected: true, ..ExpandableOptions::default()}))?;
    def_macro(T_CS!($accent), None, ExpansionBody::Tokens(Tokens!(inner_cs)),
      None)?;
  }};
}

//============================================
// User-facing Macros
//============================================
//
#[macro_export]
macro_rules! LookupBool {
  ($name:expr_2021) => {{ state::lookup_bool($name) }};
}
#[macro_export]
macro_rules! LookupFont {
  () => {{ state::lookup_font() }};
}
#[macro_export]
macro_rules! LookupString {
  ($name:expr_2021) => {{ state::lookup_string($name) }};
}
#[macro_export]
macro_rules! LookupNumber {
  ($name:expr_2021) => {{ state::lookup_number($name) }};
}
#[macro_export]
macro_rules! LookupTokens {
  ($name:expr_2021) => {{ state::lookup_tokens($name) }};
}
#[macro_export]
#[rustfmt::skip] // arms carry edition-2024 `:expr_2021` markers that push past 100 cols
macro_rules! AssignValue {
  ($name:expr_2021 => $value:expr_2021) => {
    AssignValue!($name, $value)
  };
  ($name:expr_2021 => $value:expr_2021, $scope:expr_2021) => {
    AssignValue!($name, $value, $scope)
  };
  ($name:expr_2021, $value:expr_2021) => {{ state::assign_value($name, $value, None) }};
  ($name:expr_2021, $value:expr_2021, $scope:expr_2021) => {{ state::assign_value($name, $value, $scope) }};
  ($name:expr_2021, $value:expr_2021, $scope:expr_2021) => {
    state::assign_value($name, $value, $scope)
  };
}

#[macro_export]
macro_rules! AssignMapping {
  ($map:expr_2021, $key:expr_2021 => $value:expr_2021) => {
    assign_mapping($map, $key, $value.into())
  };
}
#[macro_export]
macro_rules! AssignMeaning {
  ($key:expr_2021, $val:expr_2021) => {
    AssignMeaning!($key, $val, None)
  };
  ($key:expr_2021, $val:expr_2021, $scope: expr_2021) => {{ assign_meaning($key, $val, $scope) }};
}

#[macro_export]
macro_rules! LookupCatcode {
  ($c:expr_2021) => {{ state::lookup_catcode($c) }};
}
#[macro_export]
#[rustfmt::skip] // arms carry edition-2024 `:expr_2021` markers that push past 100 cols
macro_rules! AssignCatcode {
  ($name:expr_2021 => $value:expr_2021) => {
    AssignCatcode!($name, $value)
  };
  ($c:expr_2021, $catcode:expr_2021) => {{ AssignCatcode!($c, $catcode, None) }};
  ($c:expr_2021, $catcode:expr_2021, $scope:expr_2021) => {{ assign_catcode($c, $catcode, $scope) }};
}
#[macro_export]
macro_rules! LookupMeaning {
  ($name:expr_2021) => {
    state::lookup_meaning($name)
  };
}
#[macro_export]
macro_rules! LookupDefinition {
  ($name:expr_2021) => {
    state::lookup_definition($name)?
  };
}
#[macro_export]
/// Perl `InstallDefinition($definition, $scope)` (Package.pm:312-315, POD form; the code's leading `$name` is unused by
/// `State::installDefinition`).
macro_rules! InstallDefinition {
  ($definition:expr_2021) => {
    ::latexml_core::state::install_definition($definition, None)
  };
  ($definition:expr_2021, $scope:expr_2021) => {
    ::latexml_core::state::install_definition($definition, $scope)
  };
}
#[macro_export]
macro_rules! XEquals {
  ($token1:expr_2021, $token2:expr_2021) => {
    state::x_equals($token1, $token2)
  };
}
#[macro_export]
macro_rules! IsDefined {
  ($name:expr_2021) => {
    is_defined_token($name)
  };
}
#[macro_export]
macro_rules! IsDefinedToken {
  ($name:expr_2021) => {{ is_defined_token($name) }};
}
#[macro_export]
macro_rules! IsDefinable {
  ($token: expr_2021) => {
    is_definable($token)
  };
}

#[macro_export]
macro_rules! Let {
  ($token1:literal, $token2:literal) => {
    state::let_definition(&T_CS!($token1), &T_CS!($token2), None)
  };
  ($token1:literal, $token2:literal, None) => {
    state::let_definition(&T_CS!($token1), &T_CS!($token2), None)
  };
  ($token1:literal, $token2:literal, $scope:expr_2021) => {
    state::let_definition(&T_CS!($token1), &T_CS!($token2), Some($scope))
  };
  // half-packaged args
  ($token1:literal, $token2:expr_2021) => {
    state::let_definition(&T_CS!($token1), &$token2, None)
  };
  ($token1:expr_2021, $token2:literal) => {
    state::let_definition(&$token1, &T_CS!($token2), None)
  };
  // internal form, pre-packaged arguments
  ($token1:expr_2021, $token2:expr_2021) => {
    state::let_definition(&$token1, &$token2, None)
  };
  ($token1:expr_2021, $token2:expr_2021, None) => {
    state::let_definition(&$token1, &$token2, None)
  };
  ($token1:expr_2021, $token2:expr_2021, $scope:expr_2021) => {
    state::let_definition(&$token1, &$token2, Some($scope))
  };
}

#[macro_export]
macro_rules! DigestIf {
  ($token:literal) => {
    digest_if(T_CS!($token))
  };
  ($token:expr_2021) => {
    digest_if($token)
  };
}

/// Merge the current font with the style specifications.
///
/// Supports three forms, all mirroring Perl `MergeFont(...)`:
/// - `MergeFont!(font_expr)` — pass a pre-built `Font` (or fontmap) expression.
/// - `MergeFont!(family => "typewriter")` — single `key => value`.
/// - `MergeFont!(family => "math", shape => "italic")` — multi-key, faithful to Perl's
///   `MergeFont(family => 'math', shape => 'italic')`.
#[macro_export]
macro_rules! MergeFont {
  ($kv:expr_2021) => {
    merge_font($kv)
  };
  ($($key:ident => $val:expr_2021),+ $(,)?) => {
    merge_font(fontmap!($($key => $val),+))
  };
}

//============================================
// User-facing Argument Parsers
//============================================
//
// There is a lot of "Do What I Mean" logic going on here, to allow binding writers to thoughtlessly
// use a single DefMacro!() and have:
// - the macro machinery auto-wrap the correct union type containers,
// - auto-compile the various string replacements and prototypes into their rust data structures
// - auto-build the ExpansionOptions data structure from a Perl-like syntax, and validate it along
//   the way
//  we're taking things a few pegs further than LaTeXML, as DefMacroI syntax is *included* in
// DefMacro,  and we have a several places where we get compile-time speedups by pre-tokenizing into
// Rust Tokens objects / Replacement closures

/// Defines a macro, a binding analog to `\def`
///
/// A `prototype` will be parsed into a command sequence and a list of parameters.
/// Any macro arguments will be substituted for parameter indicators (eg #1)
/// in the `Tokens` or tokenized string and the result is used as the expansion
/// of the control sequence. If a closure is used, it is called at expansion time
/// and should return a list of tokens as its result.
#[macro_export]
macro_rules! DefMacro {
  // simplest case - mock macro that discards everything.
  ($proto:literal, None) => {
    let (cs, params) = parse_prototype!($proto);
    def_macro(cs, params, None, None)?;
  };
  // closure with literal prototype
  ($prototype:literal, sub [( $($var:ident),* )]
    $body:block $($input:tt)*) => {
    compile_prototype_for_typed_macro!($prototype, sub [ ( $($var),* ) ]
      $body $($input)*)
  };
  // closure, general form
  ($proto:expr_2021, sub [$args:ident]
    $body:block $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let (cs, params) = parse_prototype!($proto);
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(
      Rc::new(move |$args| $body.into_tokens_result())));
    def_macro(cs, params, expansion_closure, Some(options))?;
  };
  ($proto:expr_2021, $body:block $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let (cs, params) = parse_prototype!($proto);
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |_args| $body.into_tokens_result()
    )));
    def_macro(cs, params, expansion_closure, Some(options))?;
  };
  // String; implicit state
  ($proto:literal, $expansion:literal $($input:tt)*) => {
    let mut options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    options.nopack_parameters = true; // compile_expansion! already packs parameters at compile time
    let (cs, params) = parse_prototype!($proto);
    let compiled_expansion;
    compile_expansion!(compiled_expansion, $expansion);
    def_macro(cs, params, compiled_expansion, Some(options))?;
  };
  // Internal-level use
  ($cs:expr_2021, $parameters:literal, $expansion: literal) => {
    let cs = $cs;
    let params = parse_parameters($parameters, &cs, true)?;
    let compiled_expansion;
    compile_expansion!(compiled_expansion, $expansion);
    def_macro(cs, params, compiled_expansion, None)?;
  };
  // ($cs:expr, $params_str:literal, sub [$args] $body) — non-classical CS
  // names (expl3 `\__foo:nn`, `\g_x_int`, etc.) where the leading
  // `parse_prototype!` token-tokenizer can't represent the colon/underscore
  // letters. Caller hands us the CS as an expression (typically `T_CS!(...)`)
  // plus a parameters string. We invoke `parse_parameters` at runtime to
  // build the Parameters from the literal — same shape as the
  // ($proto:literal, sub [$args] $body) arm.
  ($cs:expr_2021, $parameters:literal, sub [$args:ident]
    $body:block $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let cs_expr = $cs;
    let parsed_params = parse_parameters($parameters, &cs_expr, true)?;
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |$args| $body.into_tokens_result()
    )));
    def_macro(cs_expr, parsed_params, expansion_closure, Some(options))?;
  };
  // Same as above, but with parenthesized named args:
  //   DefMacro!(T_CS!("\\__foo:nn"), "{}{}", sub[(case, cp)] { ... });
  ($cs:expr_2021, $parameters:literal, sub [( $($var:ident),* )]
    $body:block $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let cs_expr = $cs;
    let parsed_params = parse_parameters($parameters, &cs_expr, true)?;
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |args: Vec<ArgWrap>| {
        let mut iter = args.into_iter();
        $( let $var = iter.next().unwrap_or(ArgWrap::None); )*
        $body.into_tokens_result()
      }
    )));
    def_macro(cs_expr, parsed_params, expansion_closure, Some(options))?;
  };
  ($cs:expr_2021, $parameters:expr_2021, sub [$args:ident]
    $body:block $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |$args| $body.into_tokens_result()
    )));
    def_macro($cs, $parameters, expansion_closure, Some(options))?;
  };
  ($cs:literal, None, $expansion:literal) => {
    let compiled_expansion;
    compile_expansion!(compiled_expansion, $expansion);
    def_macro(T_CS!($cs), None, compiled_expansion, Some(ExpandableOptions {
      nopack_parameters: true, ..ExpandableOptions::default()
    }))?;
  };
  ($cs:literal, None, $expansion:literal, $($input:tt)*) => {
    let mut options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    options.nopack_parameters = true; // compile_expansion! already packs parameters
    let compiled_expansion;
    compile_expansion!(compiled_expansion, $expansion);
    def_macro(T_CS!($cs), None, compiled_expansion, Some(options))?;
  };
  ($cs:literal, None, $expansion:expr_2021) => {
    def_macro(T_CS!($cs), None, $expansion, None)?;
  };
  ($cs:expr_2021, None, $expansion:literal) => {
    let compiled_expansion;
    compile_expansion!(compiled_expansion, $expansion);
    def_macro($cs, None, compiled_expansion, Some(ExpandableOptions {
      nopack_parameters: true, ..ExpandableOptions::default()
    }))?;
  };
  ($cs:expr_2021, None, $body:block) => {
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |_args| $body.into_tokens_result()
    )));
    def_macro($cs, None, expansion_closure, None)?;
  };
  ($cs:expr_2021, None, $expansion:expr_2021) => {
    def_macro($cs, None, $expansion, None)?;
  };
  ($cs:expr_2021, None, $expansion:literal, $($input:tt)+) => {
    let compiled_expansion;
    compile_expansion!(compiled_expansion, $expansion);
    let mut options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    options.nopack_parameters = true; // compile_expansion! already packs parameters
    def_macro($cs, None, compiled_expansion, Some(options))?;
  };
  ($cs:expr_2021, None, $expansion:expr_2021, $($input:tt)+) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    def_macro($cs, None, $expansion, Some(options))?;
  };
  // the triple expr case should be near the end, as it matches too many cases.
  // It's an internal use of DefMacro e.g. with 3 variable name arguments
  ($cs:expr_2021, $parameters:expr_2021, $expansion:expr_2021) => {{
    def_macro($cs, $parameters, $expansion, None)?;
  }};
  // The least-specified option-parsing cases come last due to the TT munchers accepting any inputs
  ($proto:literal, None $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let (cs, params) = parse_prototype!($proto);
    def_macro(cs, params, None, Some(options))?;
  };
  ($cs:expr_2021, $replacement:expr_2021, $expansion:expr_2021, $($input:tt)*) => {
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    def_macro($cs, $replacement, $expansion, Some(options))?;
  };
}

#[macro_export]
macro_rules! TypedMacro {
  ( $cs:literal, $these_parameters:ident,
    sub [( $($var:ident),* ):($($ptype:ident),*)]
    $body:block $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ExpandableOptions,});
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |args: Vec<ArgWrap>| {
        let [$($var),*] : [_; $crate::count!($($var)*)] = args.try_into().unwrap();
        $(
          // TODO: How do we fine-tune the match body based on whether we have an Infallible try_into?
          #[allow(warnings)]
          let $var: parameter_rust_type!($ptype) = match $var.try_into() {
            Ok(v) => v,
            Err(e) => {
              Error!("expected", "argument", e);
              <parameter_rust_type!($ptype)>::default()
            }
          };
        )*
        $body.into_tokens_result()
      }
    )));
    def_macro(T_CS!($cs), $these_parameters, expansion_closure, Some(options))?;
  }};
}

/// Defines a register with `value` as the initial value
///
/// (a Number, Dimension, Glue, MuGlue or Tokens --- I haven't handled Box's yet).
/// Usually, the `prototype` is just the control sequence,
/// but registers are also handled by prototypes like `\count{Number}`. `DefRegister` arranges
/// that the register value can be accessed when a numeric, dimension, ... value is being read,
/// and also defines the control sequence for assignment.
#[macro_export]
macro_rules! DefRegister {
  ($proto:expr_2021 => $value:expr_2021) => {{
    let (cs, params) = parse_prototype!($proto);
    defi_register!(cs, params, $value, None);
  }};
  ($proto:expr_2021, $value:expr_2021) => {{
    let (cs, params) = parse_prototype!($proto);
    defi_register!(cs, params, $value, None);
  }};
  ($cs:expr_2021, None, $value:expr_2021) => {{
    defi_register!($cs, None, $value, None);
  }};
  // Option parsers are more lenient, should be at the end of the list of patterns
  ($cs:expr_2021, None, $value:expr_2021, $($input:tt)+) => {{
    let options = defi_opts!(@munch ($($input)*) -> {RegisterOptions,});
    defi_register!($cs, None, $value, Some(options));
  }};
  ($proto:expr_2021, $value:expr_2021, $($input:tt)+) => {{
    let (cs, params) = parse_prototype!($proto);
    let options = defi_opts!(@munch ($($input)*) -> {RegisterOptions,});
    defi_register!(cs, params, $value, Some(options));
  }};
  ($proto:expr_2021 => $value:expr_2021, $($input:tt)+) => {{
    let (cs, params) = parse_prototype!($proto);
    let options = defi_opts!(@munch ($($input)*) -> {RegisterOptions,});
    defi_register!(cs, params, $value, Some(options));
  }};
}

#[macro_export]
macro_rules! defi_register {
  ($cs:expr_2021, $paramlist:expr_2021, $value:expr_2021, $options:expr_2021) => {{
    let value = { $value };
    def_register($cs, $paramlist, value, $options)?
  }};
}

#[macro_export]
macro_rules! NewCounter {
  ($ctr:expr_2021) => (new_counter($ctr, "", None)?);
  ($ctr:expr_2021, $within:expr_2021) => (new_counter($ctr, $within, None)?);
  ($ctr:expr_2021, $within:expr_2021, $($key:ident => $val:expr_2021),*) => (
    new_counter($ctr, $within, Some(NewDefault!(NewCounterOptions, $($key=>$val),*)))?);
}

//=====================================================================
// Define a LaTeX environment
// Note that the body of the environment is treated is the 'body' parameter in the constructor.
#[macro_export]
macro_rules! DefEnvironment {
  // entry points (this is where a macro call starts):
  ($proto:literal, sub[$document:ident, $args:ident, $props:ident]
    $body:block, $($input:tt)+ ) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    DefEnvironmentIWO!($proto,
      Some(Rc::new(|$document: &mut Document, $args: &Vec<Option<Digested>>,
        $props: &SymHashMap<Stored>| $body
      )),
      options);
  }};
  ($proto:literal, sub[$document:ident, $args:ident, $props:ident]
    $body:block) => {{
    let options = ConstructorOptions::default();
    DefEnvironmentIWO!($proto,
      Some(Rc::new(|$document: &mut Document, $args: &Vec<Option<Digested>>,
        $props: &SymHashMap<Stored>| $body
      )),
      options);
  }};
  ($proto:literal, $replacement:expr_2021) => {
    DefEnvironmentWO!($proto, $replacement, ConstructorOptions::default());
  };
  ($proto:literal, $replacement:expr_2021, $($input:tt)* ) => {{
    let options = defi_opts!(@munch ($($input)*) -> {ConstructorOptions,});
    //                              ^^^^^^^^^^^^    ^^^^^^^^^^^^^^^^^^^^
    //                                 input       output
    DefEnvironmentWO!($proto, $replacement, options);
  }};
}

#[macro_export]
macro_rules! Tag {
  ($tag:expr_2021, $($input:tt)*) => {{
    let options = defi_opts!(@munch ($($input)*) -> {TagOptions,});
    install_tag($tag, options);
  }}
}

#[macro_export]
macro_rules! DefMath(
  ($proto:literal,$presentation:literal) => {{
    let (cs, paramlist) = parse_prototype!($proto);
    let defmath_options = MathPrimitiveOptions::default();
    defi_math!(cs,paramlist, $presentation, defmath_options);
  }};
  ($proto:literal,$presentation:literal, $($input:tt)*) => {{
    let (cs, paramlist) = parse_prototype!($proto);
    let defmath_options = defi_opts!(@munch ($($input)*) -> {MathPrimitiveOptions,});
    defi_math!(cs,paramlist, $presentation, defmath_options);
  }};
  ($text:expr_2021,$paramlist:expr_2021,$presentation:expr_2021) => (
    defi_math!($text,$paramlist, $presentation, MathPrimitiveOptions::default()));
  ($text:expr_2021,$paramlist:expr_2021,$presentation:expr_2021, $($input:tt)*) => {{
    let defmath_options = defi_opts!(@munch ($($input)*) -> {MathPrimitiveOptions,});
    defi_math!($text,$paramlist, $presentation, defmath_options);
  }};
);

#[macro_export]
macro_rules! DefParameterType {
  ($name:ident, $($key:ident => $value:expr_2021),*)=>(
    DefParameterTypeWO!($name, NewDefault!(Parameter, name => arena::pin_static(stringify!($name)),
    $($key=>$value),*)));
  // with reader as explicit sub
  ($name:ident, sub[$inner:ident, $extra:ident] $body:block) => (
    DefParameterTypeWO!($name, NewDefault!(Parameter, reader =>
      reader!($inner, $extra, $body))));
  // fully advanced version, including e.g. inner sub[] patterns for before_digest, after_digest,...
  ($name:ident, sub[$inner:ident, $extra:ident] $body:block, $($input:tt)+) => (
      let mut paramtype_options = defi_opts!(@munch ($($input)*) -> {Parameter,});
      paramtype_options.reader = reader!($inner, $extra, $body);
      paramtype_options.name = arena::pin_static(stringify!($name));
      DefParameterTypeWO!($name, paramtype_options));
}

#[macro_export]
macro_rules! DefColumnType {
  ($proto:literal, sub[$args:ident] $body:block) => {
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |$args| $body.into_tokens_result()
    )));
    DefColumnType!($proto, expansion_closure)
  };

  ($prototype:literal, sub [( $($var:ident),* )]
    $body:block) => {{
    compile_prototype_for_typed_columntype!($prototype, sub [ ( $($var),* ) ] $body)
  }};
  ($proto:literal, $body:block) => {
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |_args| $body.into_tokens_result()
    )));
    DefColumnType!($proto, expansion_closure)
  };
  ($proto:literal, $expansion_closure:ident) => {
    let mut c_chars = $proto.chars();
    if let Some(first_c) = c_chars.next() {
      let mut c_chars_peek = c_chars.peekable();
      while c_chars_peek.peek() == Some(&' ') {
        c_chars_peek.next();
      }
      let proto = parse_parameters(&c_chars_peek.collect::<String>(), &T_RELAX!(), true)?;
      def_macro(
        T_CS!(s!("\\NC@rewrite@{first_c}")),
        proto,
        $expansion_closure,
        None
      )?;
    } else {
      Warn!(
        "expected",
        "character",
        "Expected Column specifier"
      );
    }
  };
}

#[macro_export]
macro_rules! TypedColumntype {
  ($first_c:literal, $these_parameters:ident,
      sub [( $($var:ident),* ):($($ptype:ident),*)]
      $body:block $($input:tt)*) => {{
    let expansion_closure: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |args: Vec<ArgWrap>| {
        let [$($var),*] : [_; $crate::count!($($var)*)] = args.try_into().unwrap();
        $(
          // TODO: How do we fine-tune the match body based on whether we have an Infallible try_into?
          #[allow(warnings)]
          let $var: parameter_rust_type!($ptype) = match $var.try_into() {
            Ok(v) => v,
            Err(e) => {
              Error!("expected", "argument", e);
              <parameter_rust_type!($ptype)>::default()
            }
          };
        )*
        $body.into_tokens_result()
      }
    )));
    def_macro(
      T_CS!(concat!("\\NC@rewrite@",$first_c)),
      $these_parameters,
      expansion_closure,
      None
    )?;
  }}
}

// Reverts an object into TeX code, as a Tokens list, that would create it.
// Note that this is not necessarily the original TeX.
#[macro_export]
macro_rules! Revert {
  ($thing:literal) => {
    Explode!($thing)
  };
  ($thing:expr_2021) => {{ $thing.revert()?.unlist() }};
}

#[macro_export]
macro_rules! GetKeyVal {
  ($keyval_opt:expr_2021, $key:expr_2021) => {
    match $keyval_opt {
      Some(digested) => match digested.data() {
        DigestedData::KeyVals(keyval) => keyval.get_value($key),
        _ => None,
      },
      _ => None,
    }
  };
}

#[macro_export]
macro_rules! GetKeyVals {
  ($keyval:expr_2021) => {
    match $keyval_opt {
      Some(Digested::KeyVals(keyval)) => keyval.get_key_vals(),
      _ => None,
    }
  };
}

/// Defines a new KeyVal Parameter in the given `keyset`, `key`
/// and with optional prefix `option.prefix`.
/// For descriptions of further parameters, see `keyval::define`.
#[macro_export]
macro_rules! DefKeyVal {
  ($keyset:expr_2021, $key:expr_2021, $vtype:expr_2021) => {{
    ::latexml_core::keyval::define(KeyvalConfig {
      prefix: "KV",
      keyset: $keyset,
      key: $key,
      vtype: $vtype,
      default: None,
      ..KeyvalConfig::default()
    })?;
  }};
  ($keyset:expr_2021, $key:expr_2021, $vtype:expr_2021, $default:expr_2021) => {{
    ::latexml_core::keyval::define(KeyvalConfig {
      prefix: "KV",
      keyset: $keyset,
      key: $key,
      vtype: $vtype,
      default: Some($default),
      ..KeyvalConfig::default()
    })?;
  }};
  ($keyset:expr_2021, $key:expr_2021, $vtype:expr_2021, $default:expr_2021, $options:tt) => {{
    // TODO: explicit $options with prefix logic — for now ignore options and use default prefix
    latexml_core::common::error::emit_warn(
      "unimplemented",
      "DefKeyVal",
      &format!(
        "DefKeyVal with explicit options not fully ported, ignoring options for {}/{}",
        $keyset, $key
      ),
    );
    ::latexml_core::keyval::define(KeyvalConfig {
      prefix: "KV",
      keyset: $keyset,
      key: $key,
      vtype: $vtype,
      default: Some($default),
      ..KeyvalConfig::default()
    })?;
  }};
}

/// Perl `Digest` (Package.pm:393-402): [`binding_digest`](latexml_core::binding::content::binding_digest).
#[macro_export]
macro_rules! Digest {
  ($string:literal) => {{
    let tokenized;
    compile_tokenize_internal!(tokenized, $string);
    ::latexml_core::binding::content::binding_digest(tokenized)
  }};

  ($tokens:expr_2021) => {{ ::latexml_core::binding::content::binding_digest($tokens) }};
}

#[macro_export]
macro_rules! DigestText {
  ($tokens:expr_2021) => {{ digest_text($tokens) }};
}

/// Tokenize($string); Tokenizes the string using the standard cattable, returning a
/// LaTeXML::Core::Tokens
#[macro_export]
macro_rules! Tokenize {
  ($string:literal) => {{
    let tokenized;
    compile_tokenize!(tokenized, $string);
    tokenized
  }};
  ($string:expr_2021) => {
    mouth::tokenize($string)
  };
}

/// TokenizeInternal($string); Tokenizes the string using the internal cattable, returning a
/// LaTeXML::Core::Tokens
#[macro_export]
macro_rules! TokenizeInternal {
  ($string:literal) => {{
    let tokenized;
    compile_tokenize_internal!(tokenized, $string);
    tokenized
  }};
  ($string:expr_2021) => {
    mouth::tokenize_internal($string)
  };
}

#[macro_export]
macro_rules! RawTeX {
  ($text:expr_2021) => {
    ::latexml_core::stomach::raw_tex($text)?;
  };
}

#[macro_export]
macro_rules! TeX {
  ($text:literal) => {
    let tokenized;
    compile_tokenize_internal!(tokenized, $text);
    ::latexml_core::stomach::digest(tokenized)?;
  };
}

/// Perl `Dimension($spec)` (Dimension.pm:27-46): a dimension from a spec string; one that is neither a dimension nor a
/// number reads as 0 with a Warning (Perl's "isn't numeric" warning).
#[macro_export]
macro_rules! Dimension {
  ($number:expr_2021) => {{
    let spec: &str = &$number;
    if !Dimension::spec_is_readable(spec) {
      ::latexml_core::Warn!(
        "expected",
        "dimension",
        format!("{spec:?} is not a dimension; using 0")
      );
    }
    Dimension::new_f64(Dimension::spec_to_f64(spec)?)
  }};
}

#[macro_export]
macro_rules! Glue {
  ($spec:expr_2021) => {{ Glue::new_spec($spec, None, None, None, None) }};
}

#[macro_export]
macro_rules! MuGlue {
  ($spec:expr_2021) => {{ MuGlue::new_spec($spec, None, None, None, None) }};
}

/// Register document namespaces. Replaces the old `DocType!` macro (DTD not supported in Rust
/// port). The root element, public ID, and system ID arguments are accepted for compatibility but
/// ignored.
#[macro_export]
macro_rules! RegisterDocumentNamespaces {
  ($rootelement:expr_2021, $pubid:expr_2021, $sysid:expr_2021) => {
    // No-op: DTD schema type not supported. Arguments retained for documentation/compatibility.
  };
  ($rootelement:expr_2021, $pubid:expr_2021, $sysid:expr_2021, $namespaces:expr_2021) => {{
    for (prefix, value) in $namespaces.iter() {
      model::register_document_namespace(prefix, Some(value));
    }
  }};
}

#[macro_export]
macro_rules! Today {
  () => {{ today()? }};
}

#[macro_export]
macro_rules! DeclareOption {
  (None, $tokenized:ident) => {
    let cs = String::from("\\default@ds");
    def_macro(T_CS!(cs), None, $tokenized, None)?;
  };
  (None, $(sub)? $body:block) => {
    let cs = String::from("\\default@ds");
    // block case, create a primitive
    let code: PrimitiveBody =
      PrimitiveBody::Closure(Rc::new(move |_args| $body.into_digested_result()));
    def_primitive(T_CS!(cs), None, Some(code), PrimitiveOptions::default())?;
  };
  // Perl Package.pm:2421-2423: `\ds@<option>` named whole, an empty name the default `\default@ds`.
  ($option:expr_2021, $tex:literal) => {
    let tokenized;
    compile_tokenize_internal!(tokenized, $tex);
    let cs = declare_option_cs(AsRef::<str>::as_ref(&$option))?;
    // literal case, create a macro
    def_macro(cs, None, tokenized, None)?;
  };
  ($option:expr_2021, $tokenized:ident) => {
    let cs = declare_option_cs(AsRef::<str>::as_ref(&$option))?;
    // literal case, create a macro
    def_macro(cs, None, $tokenized, None)?;
  };
  ($option:expr_2021, $(sub)? $body:block) => {
    let cs = declare_option_cs(AsRef::<str>::as_ref(&$option))?;
    // block case, create a primitive
    let code: PrimitiveBody =
      PrimitiveBody::Closure(Rc::new(move |_args| $body.into_digested_result()));
    def_primitive(cs, None, Some(code), PrimitiveOptions::default())?;
  };
}

#[macro_export]
macro_rules! ProcessOptions {
  // ProcessOptions!() — non-star, declared order (inorder=false)
  () => {
    process_options(false, &[])?;
  };
  // ProcessOptions!(*) — star variant, in-order processing (inorder=true)
  (*) => {
    process_options(true, &[])?;
  };
  // ProcessOptions!(keysets => ["LTXML"]) — Perl
  // ProcessOptions(inorder => 1, keysets => ['LTXML'])
  (keysets => [$($keyset:expr_2021),+ $(,)?]) => {
    process_options(true, &[$($keyset),+])?;
  };
}

/// [`ProcessOptions!`] for a binding whose package reads its options with a key=value processor
/// (`process_key_options`): the same forms, `\@curroptions` left as it was.
#[macro_export]
macro_rules! ProcessKeyOptions {
  () => {
    process_key_options(false, &[])?;
  };
  (*) => {
    process_key_options(true, &[])?;
  };
  (keysets => [$($keyset:expr_2021),+ $(,)?]) => {
    process_key_options(true, &[$($keyset),+])?;
  };
}

/// Perl `AddToMacro($cs, @tokens)` (Package.pm:2534-2549), but an undefined cs is defined with the addition as
/// latex.ltx's `\g@addto@macro` does after TeX's undefined-cs error, which is an Error here (OXIDIZED_DESIGN #1036).
#[macro_export]
macro_rules! AddToMacro {
  ($cs:literal, $tokens:literal) => {{
    let into_cs = T_CS!($cs);
    let into_tokens = TokenizeInternal!($tokens);
    AddToMacro!(into_cs, into_tokens);
  }};
  ($cs:ident, $tokens:ident) => {{
    ::latexml_core::binding::content::add_to_macro($cs.clone(), $tokens.clone())?;
  }};
}

#[macro_export]
macro_rules! BeginItemize {
  ($t:literal, $c:literal) => {{ begin_itemize($t, Some($c), BeginItemizeOptions::default()) }};
}

//
// Tricks:
// $(:)?$(=>)?   allow for any of "key:val", "key => val" and even "key :=> val".
//
#[macro_export]
macro_rules! defi_opts {
  // input is empty: time to output (with optional trailing comma allowed )
  (@munch ($(,)?) -> {$kind:ident,}) => {
    $kind::default()
  };
  (@munch ($(,)?) -> {$kind:ident, $([$id:ident @ $body:expr_2021])+ } ) => {
    $kind {
      $($id: $body),*,
      ..$kind::default()
    }
  };
  // reversion: Option<Reversion>
  // DG: this is currently problematic - we seem to have two kinds of reversions, one working after
  //     digestion, and one *not*
  (@munch ( $(,)? reversion $(:)?$(=>)? sub[$whatsit:ident, $args:ident] $body:block $($next:tt)*)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@reversion (sub[$whatsit,$args] $body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? reversion $(:)?$(=>)?
    sub[$arg:ident, $inner:ident, $extra:ident] $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@reversion (sub[$arg,$inner,$extra] $body $($next)*) -> {$kind, $([ $key @ $val ])*})
  };
  (@munch ( $(,)? reversion $(:)?$(=>)? $(sub)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@reversion (sub $body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // reversion => None means "empty reversion" (disable reversion entirely)
  // Perl: reversion => Tokens() — produces empty tex= attribute
  (@munch ( $(,)? reversion $(:)?$(=>)? None, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ reversion @ Some(Reversion::Tokens(Tokens!())) ] })
  };
  (@munch ( $(,)? reversion $(:)?$(=>)? None)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()
      -> {$kind, $( [ $key @ $val ] )*
        [ reversion @ Some(Reversion::Tokens(Tokens!())) ] })
  };
  (@munch ( $(,)? reversion $(:)?$(=>)? $tokens:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ reversion @ $tokens.into_option() ] })
  };
  (@munch ( $(,)? reversion $(:)?$(=>)? $tokens:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ reversion @ $tokens.into_option() ] })
  };

  // sizer: Option<SizingClosure>
  (@munch ( $(,)? sizer $(:)?$(=>)? sub[$whatsit_arg:ident]
    $body:block $($next:tt)*) ->
  {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )* [
      sizer @ Some(sizersub!($whatsit_arg, $body)) ]})
  };
  (@munch ( $(,)? sizer $(:)?$(=>)? $body:block $($next:tt)*) ->
  {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )* [
      sizer @ Some(sizersub!(_whatsit_arg, $body)) ]})
  };
  (@munch ( $(,)? sizer $(:)?$(=>)? $tokens:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ sizer @ $tokens.into_option() ] })
  };
  (@munch ( $(,)? sizer $(:)?$(=>)? $tokens:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ sizer @ $tokens.into_option() ] })
  };
  // select: literal string
  (@munch ( $(,)? select $(:)?$(=>)? $tokens:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ select @ $tokens.into_option() ] })
  };
  (@munch ( $(,)? select $(:)?$(=>)? $tokens:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ select @ $tokens.into_option() ] })
  };
  // select_count: literal number
  (@munch ( $(,)? select_count $(:)?$(=>)? $tokens:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ select_count @ $tokens.into_option() ] })
  };
  (@munch ( $(,)? select_count $(:)?$(=>)? $tokens:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )*
      [ select_count @ $tokens.into_option() ] })
  };
  // replace: sub
  (@munch ( $(,)? replace $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@replace (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? replace $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@replace ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // xpath: literal string
  (@munch ( $(,)? xpath $(:)?$(=>)? $tokens:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ xpath @ $tokens.into_option() ] })
  };
  (@munch ( $(,)? xpath $(:)?$(=>)? $tokens:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ xpath @ $tokens.into_option() ] })
  };

  // mode : Option<TexMode>
  (@munch ( $(,)? mode $(:)?$(=>)? $literal:literal $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ mode @ $literal.into_option() ] })
  };
  // alias : Option<String>
  (@munch ( $(,)? alias $(:)?$(=>)? $literal:literal $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ alias @ $literal.into_option() ] })
  };
  // scope: Option<Scope>
  (@munch ( $(,)? scope $(:)?$(=>)? $scope:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ scope @ $scope.into_option() ] })
  };
  (@munch ( $(,)? scope $(:)?$(=>)? $scope:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ scope @ $scope.into_option() ] })
  };
  // font: Font
  (@munch ( $(,)? font $(:)?$(=>)? sub [ $font_whatsit:ident]
    $body:block $($next:tt)*) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ font @ Some(FontDirective::Closure(Rc::new(move |$font_whatsit| $body))) ] })
  };
  (@munch ( $(,)? font $(:)?$(=>)? { $($fkey:ident => $fvalue:literal),* } $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ font @ FontDirective!($($fkey => $fvalue),*) ] })
  };
  (@munch ( $(,)? font $(:)?$(=>)? $body:block $($next:tt)*) ->
  {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ font @ Some(FontDirective::Closure(Rc::new(move |_font_whatsit| $body))) ] })
  };
  (@munch ( $(,)? font $(:)?$(=>)? $props:ident $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ font @ $props.map(|v| FontDirective::Asset(Rc::new(v))) ] })
  };
  // properties: PropertiesClosure
  (@munch ( $(,)? properties $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ properties @ properties!($body) ] })
  };
  (@munch ( $(,)? properties $(:)?$(=>)?
      sub[$args:ident] $body:block $($next:tt)*)
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ properties @ properties!($args, $body) ] })
  };
  (@munch ( $(,)? properties $(:)?$(=>)? $var:ident $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ properties @ properties!($var) ] })
  };

  // before_digest_end: Vec<BeforeDigestClosure>
  (@munch ( $(,)? before_digest_end $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@before_digest_end (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? before_digest_end $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@before_digest_end ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };


  // before_digest: Vec<BeforeDigestClosure>
  (@munch ( $(,)? before_digest $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@before_digest (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? before_digest $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@before_digest ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };

  // after_digest: Vec<DigestionClosure>
  (@munch ( $(,)? after_digest $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_digest (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_digest $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_digest ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };

  // after_digest_begin: Vec<DigestionClosure>
  (@munch ( $(,)? after_digest_begin $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_digest_begin (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_digest_begin $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_digest_begin ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };

  // after_digest_body: Vec<DigestionClosure>
  (@munch ( $(,)? after_digest_body $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_digest_body (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_digest_body $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_digest_body ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };

  // salvage_close: Vec<DigestionClosure> (`Constructor::salvage_close`)
  (@munch ( $(,)? salvage_close $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@salvage_close (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };

  // before_construct: Vec<ConstructionClosure>
  (@munch ( $(,)? before_construct $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@before_construct (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? before_construct $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@before_construct ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };


  // after_construct: Vec<ConstructionClosure>
  (@munch ( $(,)? after_construct $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_construct (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_construct $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_construct ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_construct $(:)?$(=>)? $var:ident $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])* [after_construct @ $var]})
  };

  // getter: RegisterGetterClosure
  (@munch ( $(,)? getter $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@getter (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? getter $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@getter ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // setter: RegisterSetterClosure
  (@munch ( $(,)? setter $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@setter (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? setter $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@setter ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // after_open: Option<Vec<TagConstructionClosure>>
  (@munch ( $(,)? after_open $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_open (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_open $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_open ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // after_open_late: Option<Vec<TagConstructionClosure>>
  (@munch ( $(,)? after_open_late $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_open_late (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_open_late $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_open_late ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // after_close: Option<Vec<TagConstructionClosure>>
  (@munch ( $(,)? after_close $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_close (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_close $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_close ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // after_close_late: Option<Vec<TagConstructionClosure>>
  (@munch ( $(,)? after_close_late $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_close_late (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? after_close_late $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@after_close_late ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // auto_open: Option<AutoOpen> — `true`, or a fraction (`0.5`) as in Perl
  (@munch ( $(,)? auto_open $(:)?$(=>)? $auto:literal $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)
      -> {$kind, $( [ $key @ $val ] )* [ auto_open @ Some($auto.into()) ]})
  };
  // auto_close: Option<bool>
  (@munch ( $(,)? auto_close $(:)?$(=>)? $auto:literal $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )* [ auto_close @ $auto.into() ]})
  };

  // DefParameterType options
  // predigest: Vec<ReaderPredigestClosure>
  (@munch ( $(,)? predigest $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@predigest (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@munch ( $(,)? predigest $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@predigest ($body $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  // digested_reversion: Option<DigestedReversionClosure>
  // Perl equivalent: the `reversion` option on DefParameterType, which receives the raw value.
  // Allows parameter types to control reversion formatting from the structured digested data.
  (@munch ( $(,)? digested_reversion $(:)?$(=>)? sub $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@digested_reversion (sub $($next)*) -> {$kind, $( [ $key @ $val ] )*})
  };
  (@digested_reversion (sub[$arg:ident] $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [digested_reversion @ Some(Rc::new({
        move |$arg: &Digested| -> Result<Tokens> { $body }
      }))]})
  };
  // reversion

  // semiverbatim
  (@munch ( $(,)? semiverbatim $(:)?$(=>)? Some($value:expr_2021))
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch () -> {$kind, $( [ $key @ $val ] )*
      [ semiverbatim @ Some($value) ] })
  };
  (@munch ( $(,)? semiverbatim $(:)?$(=>)? None)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch () -> {$kind, $( [ $key @ $val ] )*
      [ semiverbatim @ None ] })
  };
  (@munch ( $(,)? semiverbatim $(:)?$(=>)? $value:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $( [ $key @ $val ] )*
      [ semiverbatim @ $value ] })
};
  // ligature options
  // role: literal string
  (@munch ( $(,)? role $(:)?$(=>)? $literal:literal, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ role @ Some($literal.to_string()) ] })
  };
  (@munch ( $(,)? role $(:)?$(=>)? $literal:literal)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ role @ Some($literal.to_string()) ] })
  };
  // meaning: literal string
  (@munch ( $(,)? meaning $(:)?$(=>)? $literal:literal, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ meaning @ Some($literal.to_string()) ] })
  };
  (@munch ( $(,)? meaning $(:)?$(=>)? $literal:literal)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )*
      [ meaning @ Some($literal.to_string()) ] })
  };
  // name: literal string
  (@munch ( $(,)? name $(:)?$(=>)? $literal:literal, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ name @ Some($literal.to_string()) ] })
  };
  (@munch ( $(,)? name $(:)?$(=>)? $literal:literal)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ name @ Some($literal.to_string()) ] })
  };
  // for register
  // address: Option<String>
  (@munch ( $(,)? address $(:)?$(=>)? $idval:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ address @ Some($idval.to_string()) ] })
  };
  (@munch ( $(,)? address $(:)?$(=>)? $idval:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ name @ Some($idval.to_string()) ] })
  };
  // allocate: Option<String>
  (@munch ( $(,)? allocate $(:)?$(=>)? $idval:expr_2021, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
      [ allocate @ Some($idval.to_string()) ] })
  };
  (@munch ( $(,)? allocate $(:)?$(=>)? $idval:expr_2021)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [allocate @ Some($idval.to_string()) ]})
  };
  // for defmath
  // stretchy: bool
  (@munch ( $(,)? stretchy $(:)?$(=>)? $flag:literal, $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )* [ stretchy @ Some($flag) ] })
  };
  (@munch ( $(,)? stretchy $(:)?$(=>)? $flag:literal)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ stretchy @ Some($flag) ] })
  };
  // operator_role: string
  (@munch ( $(,)? operator_role $(:)?$(=>)? $flag:literal, $($next:tt)*)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
    [ operator_role @ Some($flag.to_string()) ] })
  };
  (@munch ( $(,)? operator_role $(:)?$(=>)? $flag:literal)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )*
    [ operator_role @ Some($flag.to_string()) ] })
  };
  // operator_stretchy: bool
  (@munch ( $(,)? operator_stretchy $(:)?$(=>)? $flag:literal, $($next:tt)*)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
    [ operator_stretchy @ Some($flag) ] })
  };
  (@munch ( $(,)? operator_stretchy $(:)?$(=>)? $flag:literal)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ operator_stretchy @ Some($flag) ] })
  };
  // scriptpos: string
  (@munch ( $(,)? scriptpos $(:)?$(=>)? $flag:literal, $($next:tt)*)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
    [ scriptpos @ Some($flag.to_string()) ] })
  };
  (@munch ( $(,)? scriptpos $(:)?$(=>)? $flag:literal)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ()  -> {$kind, $( [ $key @ $val ] )* [ scriptpos @ Some($flag.to_string()) ] })
  };
  // mathstyle: Option<String>
  (@munch ( $(,)? mathstyle $(:)?$(=>)? $literal:literal, $($next:tt)*)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ($($next)*)  -> {$kind, $( [ $key @ $val ] )*
    [ mathstyle @ Some($literal.to_string()) ] })
  };
  (@munch ( $(,)? mathstyle $(:)?$(=>)? $literal:literal)
  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
  defi_opts!(@munch ()
    -> {$kind, $( [ $key @ $val ] )*
      [ mathstyle @ Some($literal.to_string()) ] })
  };
  // mathcode: Option<u16>, the code an accent's `\mathaccent` takes
  (@munch ( $(,)? mathcode $(:)?$(=>)? $code:literal $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])* [mathcode @ Some($code)]})
  };
  // drops: the argument numbers a binding macro drops by design (`ExpandableOptions::drops`), `drops => [2]`
  (@munch ( $(,)? drops $(:)?$(=>)? [ $($number:literal),* $(,)? ] $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])* [drops @ &[$($number),*]]})
  };
  // misc ident with literal value
  (@munch ( $(,)? $id:ident $(:)?$(=>)? $lit:literal $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])* [$id @ $lit]})
  };
  // misc ident with block value
  (@munch ( $(,)? $id:ident $(:)?$(=>)? $body:block $($next:tt)*)
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])* [$id @ $body]})
  };

  //-- aux
  // Closure parsers

  (@before_digest_end ($body:block $($next:tt)* )
                  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [before_digest_end @ before_digest!($body)]})
  };
  (@before_digest ($(sub)? $body:block $($next:tt)* )
                  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [before_digest @ before_digest!($body)]})
  };
  (@before_digest ($(sub)? $body:block $($next:tt)* ) -> {$kind:ident,
    $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [before_digest @ before_digest!($body)]})
  };
  (@after_digest (
    sub[$whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_digest @ after_digest!($whatsit, $body)]})
  };
  (@after_digest (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_digest @ after_digest!(_whatsit,$body)]})
  };

  (@after_digest_begin (
    sub[$whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_digest_begin @ after_digest!($whatsit, $body)]})
  };
  (@after_digest_begin (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_digest_begin @ after_digest!(_whatsit, $body)]})
  };

  (@after_digest_body (
    sub[$whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_digest_body @ after_digest!($whatsit, $body)]})
  };
  (@after_digest_body (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_digest_body @ after_digest!( whatsit, $body)]})
  };

  (@salvage_close (
    sub[$whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [salvage_close @ after_digest!($whatsit, $body)]})
  };


  (@before_construct (
    sub[$doc:ident, $whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [before_construct @ construct!($doc, $whatsit, $body)]})
  };
  (@before_construct (
    sub[$doc:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [before_construct @ construct!($doc, _whatsit, $body)]})
  };
  (@before_construct (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [before_construct @ construct!(_document, _whatsit, $body)]})
  };

  (@after_construct (
    sub[$doc:ident, $whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_construct @ construct!($doc, $whatsit, $body)]})
  };
  (@after_construct (
    sub[$doc:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_construct @ construct!($doc, _whatsit, $body)]})
  };
  (@after_construct (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_construct @ construct!(_document, _whatsit, $body)]})
  };

  (@getter (
    sub[$args:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [getter @ getter!($args, $body)]})
  };
  (@getter (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [getter @ getter!(_args,$body)]})
  };

  (@setter (
    sub[$value:ident, $scope:ident, $args:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [setter @ setter!($value, $scope, $args, $body)]})
  };
  (@setter (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [setter @ setter!(value, args, $body)]})
  };
  // 3-argument form: sub[document, node, whatsit] { ... }
  (@after_open (
    sub[$document:ident, $node:ident, $whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_open @ Some(tagsub!($document, $node, $whatsit, $body)) ]})
  };
  // 2-argument form: sub[document, node] { ... }
  (@after_open (
    sub[$document:ident, $node:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_open @ Some(tagsub!($document, $node, $body)) ]})
  };
  (@after_open (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_open @ Some(tagsub!(document, node, $body)) ]})
  };
  // 3-argument form
  (@after_open_late (
    sub[$document:ident, $node:ident, $whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_open_late @ Some(tagsub!($document, $node, $whatsit, $body)) ]})
  };
  // 2-argument form
  (@after_open_late (
    sub[$document:ident, $node:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_open_late @ Some(tagsub!($document, $node, $body)) ]})
  };
  (@after_open_late (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_open_late @ Some(tagsub!(document, node, $body)) ]})
  };
  // 3-argument form: sub[document, node, whatsit] { ... }
  // Matches Perl's afterClose => sub { my ($document, $node, $whatsit) = @_; ... }
  (@after_close (
    sub[$document:ident, $node:ident, $whatsit:ident] $body:block $($next:tt)* )
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_close @ Some(tagsub!($document, $node, $whatsit, $body)) ]})
  };
  // 2-argument form: sub[document, node] { ... }
  (@after_close (
    sub[$document:ident, $node:ident] $body:block $($next:tt)* )
    -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_close @ Some(tagsub!($document, $node, $body)) ]})
  };
  (@after_close (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_close @ Some(tagsub!(document, node, $body)) ]})
  };
  // 3-argument form
  (@after_close_late (
    sub[$document:ident, $node:ident, $whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_close_late @ Some(tagsub!($document, $node, $whatsit, $body)) ]})
  };
  // 2-argument form
  (@after_close_late (
    sub[$document:ident, $node:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_close_late @ Some(tagsub!($document, $node, $body)) ]})
  };
  (@after_close_late (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [after_close_late @ Some(tagsub!(document, node, $body)) ]})
  };

  (@replace ($body:block $($next:tt)* )
                  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [replace @ rewrite_replace_sub!($body)]})
  };
  (@replace (sub [$document_arg:ident, $node_arg:ident]
    $body:block $($next:tt)* )
                  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])* [replace @
      rewrite_replace_sub!($document_arg, $node_arg, $body)]})
  };
  (@reversion (sub [$whatsit:ident, $args:ident] $body:block $($next:tt)* )
                  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [reversion @ reversion_digested!($whatsit, $args, $body)]})
  };
  (@reversion (sub [$args:ident, $inner:ident, $extra:ident] $body:block $($next:tt)*)
                  -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [reversion @ reversion!($args, $inner, $extra, $body)]})
  };
  (@reversion (sub $body:block $($next:tt)*)
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [reversion @ reversion!(_args, _inner, _extra, $body)]})
  };
  (@predigest (
    sub[$whatsit:ident, $extra:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [predigest @ predigest!($whatsit, $extra, $body)]})
  };
  (@predigest (
    sub[$whatsit:ident] $body:block $($next:tt)* )
      -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [predigest @ predigest!($whatsit, $body)]})
  };
  (@predigest (
    $body:block $($next:tt)* ) -> {$kind:ident, $([$key:ident @ $val:expr_2021])*}) => {
    defi_opts!(@munch ($($next)*) -> {$kind, $([$key @ $val])*
      [predigest @ predigest!( _whatsit,$body)]})
  };
}
