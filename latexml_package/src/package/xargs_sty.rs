use latexml_engine::{
  latex_constructs::define_optional_internal, latex_constructs_rust_only::environment_name,
};

use crate::prelude::*;

LoadDefinitions!({
  DefKeyVal!("xargs", "usedefault", "", "");
  // xargs uses positional numeric keys (1, 2, ..., for argument defaults)
  // plus `addprefix` (\global et al). Perl `xargs.sty.ltxml:27` only
  // registers `usedefault`; the rest ride on Info-level pass-through
  // (silent under Perl). Rust-only divergence paired with `21e730e71e`.
  for key in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "addprefix"] {
    DefKeyVal!("xargs", key, "");
  }

  // An optional argument of a command read by `\xargs@read` (one after its first is optional, xargs.sty:205-212):
  // `\xargs@ifnextchar` (:64-87) peeks past spaces and puts them back where no `[` follows, so `\ry{i} \ry{i}[j]`
  // keeps its space (KNOWN_PERL_ERRORS #1304). Extras: the default, and `usedefault`'s flag where given.
  DefParameterType!(XArgsReadOptional, sub[_inner, extra] {
    let mut spaces = Vec::new();
    let value = loop {
      match read_token()? {
        Some(t) if t.get_catcode() == Catcode::SPACE => spaces.push(t),
        Some(t) if t == T_OTHER!("[") => break Some(read_until(&Tokens!(T_OTHER!("]")))?.unwrap_or_default()),
        other => {
          spaces.extend(other);
          unread(Tokens::new(spaces));
          break None;
        },
      }
    };
    xargs_optional_value(value, extra)
  },
  optional => true);

  // xargs.sty:20-25, the head of a command whose optional arguments are not only its first (:209-212), and the copy
  // against which the command sees it redefined (`Expandable::testopt_call`; hyperref.sty:549)
  RawTeX!(
    r"\newcommand*\@protected@testopt@xargs[1]{\ifx\protect\@typeset@protect\expandafter\xargs@read\else\@x@protect#1\fi}
\let\lx@xargs@protected@testopt@xargs\@protected@testopt@xargs"
  );

  // Macros

  DefPrimitive!(
    "\\CheckCommandx OptionalMatch:* DefToken [] OptionalKeyVals:xargs {}",
    None
  );

  DefPrimitive!("\\newcommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}", sub[(star,cs,nargs_opt,defaults,body)] {
    if !is_definable(&cs) {
      Info!("ignore", cs, &s!("Ignoring redefinition (\\newcommandx) of '{}'", cs));
    } else if drops_looping_redefinition(&cs, &body, "\\newcommandx") {
      // dropped (Warning in the helper)
    } else {
      let prefix = xargs_prefix(star, defaults.as_ref());
      let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
      define_xargs(&cs, nargs, defaults.as_ref(), body, prefix)?;
    }
  });

  DefPrimitive!("\\renewcommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}",
    sub[(star,cs,nargs_opt,defaults,body)] {
    let prefix = xargs_prefix(star, defaults.as_ref());
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    define_xargs(&cs, nargs, defaults.as_ref(), body, prefix)?;
  });

  DefPrimitive!("\\providecommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}",
    sub[(star,cs,nargs_opt,defaults,body)] {
    if is_definable(&cs) && compatibility_redefinition_loops(&cs, &body).is_none() {
      let prefix = xargs_prefix(star, defaults.as_ref());
      let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
      define_xargs(&cs, nargs, defaults.as_ref(), body, prefix)?;
    }
  });

  DefPrimitive!("\\DeclareRobustCommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}",
  sub[(star, cs, nargs_opt, defaults, body)] {
    let prefix = xargs_prefix(star, defaults.as_ref());
    let mungedcs = robust_inner_name(&cs);
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    // xargs.sty:282-300 `\xargs@DRC`: `\cs` is `\protect\cs␣`, and `\cs␣` is made as `\newcommandx` makes a command,
    // its internal `\\cs␣` with it (`define_xargs`); Perl's convertLaTeXArgs takes the key-value list itself for the
    // default, so `\DeclareRobustCommandx\rx[2][1=d]{R#1#2}` prints `\rx{b}` as "R1=db" (KNOWN_PERL_ERRORS #1304).
    define_xargs(&mungedcs, nargs, defaults.as_ref(), body, prefix)?;
    DefMacro!(cs, None, robust_expansion(&cs), scope => prefix.scope);
  });

  DefPrimitive!("\\newenvironmentx OptionalMatch:* {} [Number] OptionalKeyVals:xargs {}{}",
  sub[(star,cs_tks,nargs_opt,defaults,preamble,postamble)] {
    let cs_str = environment_name(cs_tks)?;
    let cs_full = s!("\\{cs_str}");
    if lookup_definition(&T_CS!(&cs_full))?.is_some() {
      Info!("ignore", cs_full, s!("Ignoring redefinition (\\newenvironmentx) of Environment '{cs_full}'"));
      return Ok(Vec::new()); }
    let end_cs_full = s!("\\end{cs_str}");
    let prefix = xargs_prefix(star, defaults.as_ref());
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    define_xargs(&T_CS!(cs_full), nargs, defaults.as_ref(), preamble, prefix)?;
    DefMacro!(T_CS!(end_cs_full), None, postamble, scope => prefix.scope);
  });

  DefPrimitive!("\\renewenvironmentx OptionalMatch:* {} [Number] OptionalKeyVals:xargs {}{}",
  sub[(star, cs_tks, nargs_opt, defaults, preamble, postamble)] {
    let cs_str = environment_name(cs_tks)?;
    let prefix = xargs_prefix(star, defaults.as_ref());
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    define_xargs(&T_CS!(s!("\\{cs_str}")), nargs, defaults.as_ref(), preamble, prefix)?;
    DefMacro!(T_CS!(s!("\\end{cs_str}")), None, postamble, scope => prefix.scope);
  });
});

// Utils

/// xargs.sty:205-212: `\cs` with an optional argument is `\@protected@testopt\cs\\cs{<default>}` (`…@xargs` where a later one
/// is optional); our internal `\\cs` reads the arguments (sect08.rs `define_optional_internal`), the call carries the first
/// default. Without a description it is LaTeX's `\@argdef#1[#2]` (:217-221), its prefix the last declarator's.
fn define_xargs(
  cs: &Token,
  nargs: usize,
  defaults: Option<&KeyVals>,
  body: Tokens,
  prefix: XargsPrefix,
) -> Result<()> {
  if defaults.is_none() {
    let mut call = vec![T_CS!("\\@argdef"), *cs, T_OTHER!("[")];
    call.extend(Explode!(nargs));
    call.extend([T_OTHER!("]"), T_BEGIN!()]);
    call.extend(body.unlist());
    call.push(T_END!());
    digest(Tokens::new(call))?;
    return Ok(());
  }
  let XargsPrefix { long, protected, scope } = prefix;
  let optional = |i: usize| defaults.is_some_and(|kv| kv.get_value(&i.to_string()).is_some());
  let params = convert_xargs_args(nargs, defaults)?;
  let internal = if (1..=nargs).any(optional) {
    define_optional_internal(cs, params.clone(), &body, !long, scope)?
  } else {
    None
  };
  let params = match internal {
    Some(internal) if (2..=nargs).any(optional) => params.map(|params| {
      params.with_testopt_call(TestoptCall {
        head: T_CS!("\\@protected@testopt@xargs"),
        kernel: T_CS!("\\lx@xargs@protected@testopt@xargs"),
        internal,
        peeks: false,
      })
    }),
    Some(internal) => params.map(|params| params.with_testopt_call(TestoptCall::kernel(internal))),
    None => params,
  };
  let options = ExpandableOptions {
    long,
    protected,
    tex_declared: !long,
    scope,
    ..ExpandableOptions::default()
  };
  def_macro(*cs, params, body, Some(options))
}

/// An optional argument that is not given has its default, and so has one equal to the flag of `usedefault`
/// (xargs.sty:53-63 `\xargs@grab@opt`, :100-101; an empty flag where the key has no value). Perl's `XArgsOptional` leaves an
/// omitted one empty (KNOWN_PERL_ERRORS #1561; 2205.06535, 1711.11210).
fn xargs_optional_value(value: Option<Tokens>, extra: &[Tokens]) -> Tokens {
  let flag = extra.get(1).map(Tokens::to_string);
  value
    .filter(|value| flag.is_none_or(|flag| value.to_string() != flag))
    .or_else(|| extra.first().cloned())
    .unwrap_or_default()
}

// generate paramlist
fn convert_xargs_args(nargs: usize, keyval: Option<&KeyVals>) -> Result<Option<Parameters>> {
  let mut paramlist = Vec::new();
  let optional = |i: usize| keyval.is_some_and(|kv| kv.get_value(&i.to_string()).is_some());
  let xargs_read = (2..=nargs).any(optional);
  for i in 1..=nargs {
    if let Some(val) = keyval
      .map(|kv| kv.get_value(&i.to_string()))
      .unwrap_or(None)
    {
      if xargs_read {
        let mut extra = vec![val.revert()?];
        if let Some(usedef) = keyval.and_then(|kv| kv.get_value("usedefault")) {
          extra.push(usedef.revert()?);
        }
        paramlist.push(Parameter::new(
          "XArgsReadOptional",
          &s!("XArgsReadOptional:{val}"),
          Some(extra),
        )?);
      } else {
        // only the first is optional: LaTeX's `\@protected@testopt`, which knows no flag (:205-208)
        paramlist.push(Parameter::new(
          "Optional",
          &s!("Optional:{val}"),
          Some(vec![val.revert()?]),
        )?);
      }
    } else {
      paramlist.push(Parameter::new("Plain", "{}", None)?);
    }
  }
  // (a command with an optional argument is `\@protected@testopt\cs…` or `\@protected@testopt@xargs\cs…`, which stays
  // unexpanded whenever `\protect` is not `\@typeset@protect` — xargs.sty:205-212 `\xargs@xargdef`/`\xargs@xargsdef`,
  // :20-25: inside ifthen's `\xdef` of a test, an `\equal` argument holding `\sequence{1}` keeps it, 2002.09653)
  if nargs > 0
    && (1..=nargs).any(|i| keyval.is_some_and(|kv| kv.get_value(&i.to_string()).is_some()))
    && let Some(first) = paramlist.first_mut()
  {
    first.testopt = true;
  }
  Ok(if paramlist.is_empty() {
    None
  } else {
    Some(Parameters::new(paramlist))
  })
}

/// The argument count `[n]`, read as TeX reads a number (`[Number]`: `[1 ]` is 1, 2207.03859). With defaults it is
/// `\xargs@max=#2 ` and out of 0..9 xargs's "Illegal number, treated as zero" (xargs.sty:218-228), then a default for
/// an argument above the count is "Illegal argument label", ignored (:115-124); without, LaTeX's `\@argdef` reads it
/// ([`latex_arg_count`]).
fn xargs_count(nargs: Number, defaults: Option<&KeyVals>) -> Result<usize> {
  let nargs = nargs.value_of();
  let Some(defaults) = defaults else {
    return latex_arg_count(nargs);
  };
  let count = match usize::try_from(nargs) {
    Ok(count) if count <= 9 => count,
    _ => {
      Error!(
        "xargs",
        s!("[{nargs}]"),
        "Package xargs Error: Illegal number, treated as zero",
        "The total number of arguments must be in the 0..9 range."
      );
      0
    },
  };
  for (key, _) in defaults.get_pairs() {
    // xargs defines the label keys `1`…`9` only (:137-141); `01` or `10` is no label (`\xargs@check@keys`, :144-155).
    if let [digit @ b'1'..=b'9'] = key.as_bytes()
      && usize::from(digit - b'0') > count
    {
      Error!(
        "xargs",
        key,
        "Package xargs Error: Illegal argument label in optional arguments description",
        s!(
          "You are trying to make optional an argument whose label ({key}) is higher than the total number ({count}) of parameters. This can't be done and your demand will be ignored."
        )
      );
    }
  }
  Ok(count)
}

/// The prefix a definition has (xargs.sty:86-99): `\long` unless starred, and what each `addprefix` adds.
#[derive(Clone, Copy)]
struct XargsPrefix {
  long:      bool,
  protected: bool,
  scope:     Option<Scope>,
}

fn xargs_prefix(star: Option<Tokens>, defaults: Option<&KeyVals>) -> XargsPrefix {
  let added = defaults
    .and_then(|keys| keys.get_values("addprefix"))
    .map(|added| added.iter().map(ToString::to_string).collect::<String>())
    .unwrap_or_default();
  XargsPrefix {
    long:      star.is_none() || added.contains("long"),
    protected: added.contains("protected"),
    scope:     added.contains("global").then_some(Scope::Global),
  }
}
