use latexml_engine::latex_constructs::define_optional_internal;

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

  DefParameterType!(XArgsOptional, sub[_inner, extra] {
    xargs_optional_value(read_optional(None)?, extra)
  },
  optional => true);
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
    if extra.len() > 1 {
      xargs_optional_value(value, extra)
    } else {
      value.or_else(|| extra.first().cloned()).unwrap_or_default()
    }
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
      let scope = if get_xargs_is_global(star, defaults.as_ref()) { Some(Scope::Global) }
                  else {None};
      let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
      define_xargs(&cs, nargs, defaults.as_ref(), body, scope)?;
    }
  });

  DefPrimitive!("\\renewcommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}",
    sub[(star,cs,nargs_opt,defaults,body)] {
    let scope = if get_xargs_is_global(star, defaults.as_ref()) { Some(Scope::Global) } else {None};
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    define_xargs(&cs, nargs, defaults.as_ref(), body, scope)?;
  });

  DefPrimitive!("\\providecommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}",
    sub[(star,cs,nargs_opt,defaults,body)] {
    if is_definable(&cs) && compatibility_redefinition_loops(&cs, &body).is_none() {
      let scope = if get_xargs_is_global(star, defaults.as_ref()) { Some(Scope::Global) }
                  else {None};
      let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
      define_xargs(&cs, nargs, defaults.as_ref(), body, scope)?;
    }
  });

  DefPrimitive!("\\DeclareRobustCommandx OptionalMatch:* DefToken [Number] OptionalKeyVals:xargs {}",
  sub[(star, cs, nargs_opt, defaults, body)] {
    let scope = if get_xargs_is_global(star, defaults.as_ref()) { Some(Scope::Global) } else {None};
    let munged = cs.with_str(|cstr| s!("{cstr} "));
    let mungedcs = T_CS!(munged);
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    // xargs.sty:282-300 `\xargs@DRC`: `\cs` is `\protect\cs␣`, and `\cs␣` is made as `\newcommandx` makes a command,
    // its internal `\\cs␣` with it (`define_xargs`); Perl's convertLaTeXArgs takes the key-value list itself for the
    // default, so `\DeclareRobustCommandx\rx[2][1=d]{R#1#2}` prints `\rx{b}` as "R1=db" (KNOWN_PERL_ERRORS #1304).
    define_xargs(&mungedcs, nargs, defaults.as_ref(), body, scope)?;
    DefMacro!(cs, None, Tokens!(T_CS!("\\protect"), mungedcs), scope=>scope);
  });

  DefPrimitive!("\\newenvironmentx OptionalMatch:* {} [Number] OptionalKeyVals:xargs {}{}",
  sub[(star,cs_tks,nargs_opt,defaults,preamble,postamble)] {
    let cs_str = cs_tks.to_string();
    let cs_full = s!("\\{cs_str}");
    if lookup_definition(&T_CS!(&cs_full))?.is_some() {
      Info!("ignore", cs_full, s!("Ignoring redefinition (\\newenvironmentx) of Environment '{cs_full}'"));
      return Ok(Vec::new()); }
    let end_cs_full = s!("\\end{cs_str}");
    let scope = if get_xargs_is_global(star, defaults.as_ref()) { Some(Scope::Global) } else {None};
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    define_xargs(&T_CS!(cs_full), nargs, defaults.as_ref(), preamble, scope)?;
    DefMacro!(T_CS!(end_cs_full), None, postamble, scope => scope);
  });

  DefPrimitive!("\\renewenvironmentx OptionalMatch:* {} [Number] OptionalKeyVals:xargs {}{}",
  sub[(star, cs_tks, nargs_opt, defaults, preamble, postamble)] {
    let cs_str = cs_tks.to_string();
    let scope = if get_xargs_is_global(star, defaults.as_ref()) { Some(Scope::Global) } else {None};
    let nargs = xargs_count(nargs_opt, defaults.as_ref())?;
    define_xargs(&T_CS!(s!("\\{cs_str}")), nargs, defaults.as_ref(), preamble, scope)?;
    DefMacro!(T_CS!(s!("\\end{cs_str}")), None, postamble, scope => scope);
  });
});

// Utils

/// xargs.sty:205-212: `\cs` with an optional argument is `\@protected@testopt\cs\\cs{<default>}`, or
/// `\@protected@testopt@xargs\cs\\cs{<its reading>}` where one after the first is optional; the internal `\\cs`
/// here reads the arguments itself (sect08.rs `define_optional_internal`), and the call carries the first default.
fn define_xargs(
  cs: &Token,
  nargs: usize,
  defaults: Option<&KeyVals>,
  body: Tokens,
  scope: Option<Scope>,
) -> Result<()> {
  let optional = |i: usize| defaults.is_some_and(|kv| kv.get_value(&i.to_string()).is_some());
  let params = convert_xargs_args(nargs, defaults)?;
  let internal = if (1..=nargs).any(optional) {
    define_optional_internal(cs, params.clone(), &body, false, scope)?
  } else {
    None
  };
  let params = match internal {
    Some(internal) if (2..=nargs).any(optional) => params.map(|params| {
      params.with_testopt_call(TestoptCall {
        head: T_CS!("\\@protected@testopt@xargs"),
        kernel: T_CS!("\\lx@xargs@protected@testopt@xargs"),
        internal,
      })
    }),
    Some(internal) => params.map(|params| params.with_testopt_call(TestoptCall::kernel(internal))),
    None => params,
  };
  DefMacro!(*cs, params, body, scope => scope);
  Ok(())
}

/// `usedefault` (xargs.sty:53-63 `\xargs@grab@opt`, :100-101): an optional argument equal to the flag (empty where the key has no
/// value) is the default.
fn xargs_optional_value(value: Option<Tokens>, extra: &[Tokens]) -> Tokens {
  let default = extra.first().cloned().unwrap_or_default();
  let usedefault = extra.get(1).map(Tokens::to_string).unwrap_or_default();
  let value = value.unwrap_or_default();
  if value.to_string() == usedefault {
    default
  } else {
    value
  }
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
      let usedef_opt = keyval
        .map(|kv| kv.get_value("usedefault"))
        .unwrap_or_default();
      if xargs_read {
        let mut extra = vec![val.revert()?];
        if let Some(usedef) = usedef_opt {
          extra.push(usedef.revert()?);
        }
        paramlist.push(Parameter::new(
          "XArgsReadOptional",
          &s!("XArgsReadOptional:{val}"),
          Some(extra),
        )?);
      } else if let Some(usedef) = usedef_opt {
        paramlist.push(Parameter::new(
          "XArgsOptional",
          &s!("XArgsOptional:{val}|{usedef}"),
          Some(vec![val.revert()?, usedef.revert()?]),
        )?);
      } else {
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

/// generate command prefix (\global, \long, ...; but not \outer)
fn get_xargs_is_global(star: Option<Tokens>, keyval_opt: Option<&KeyVals>) -> bool {
  let mut prefix = String::new();
  if star.is_none() {
    // defaults to \long for unstarred form
    prefix = String::from("\\long");
  }
  if let Some(keyval) = keyval_opt
    && let Some(p) = keyval.get_value("addprefix")
  {
    prefix.push_str(&p.to_string());
  }
  // true if global in prefix
  prefix.contains("global")
}
