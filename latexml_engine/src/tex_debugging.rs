//! TeX Debugging
//!
//! Core TeX Implementation for LaTeXML
static EXCEPTION_MACRO_NAMES_FOR_MEANING: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"^\\(?:(?:un)?expanded|detokenize|(?:lx@)?directlua|(?:lx@)?luaescapestring|primitive)$",
  )
  .unwrap()
});
/// Expandable primitives that the kernel implements as closure-backed macros:
/// `\meaning` names them, as tex.web §296 `print_meaning` does (`print_cmd_chr`),
/// while the definition is still the kernel's closure (a `\def\string{…}` is a
/// macro). Perl prints `macro:#1#2->CODE(0x…)`, a heap address.
static EXPANDABLE_PRIMITIVE_NAMES_FOR_MEANING: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^\\(?:expandafter|noexpand|string|meaning)$").unwrap());
/// TeX primitives the kernel implements as macros of its own (tex_math.rs `\over` family, `\overline`,
/// `\underline`): `\meaning` prints the primitive's name, as tex.web §296 `print_meaning` does for the primitive (and
/// LaTeX leaves these primitive, but `\underline`, whose `\@@underline` copy is), while the definition is still
/// LaTeXML's (its origin survives a `\let`, so `\let\@@over\over` reads `\over`; a document's or file's
/// redefinition is a macro again). amsgen's `\@saveprimitive` (amsgen.sty:27, amsmath.sty:397, and the copies classes
/// embed: asl.cls:327 — 1005.4193, 1803.03483, 1111.1504) compares `\meaning\over` with `\string\over`; a macro meaning
/// failed it with "Unable to properly define \@@over; primitive \over no longer primitive", and the class's `\frac`
/// built on the unsaved `\@@over` lost its fraction (KNOWN_PERL_ERRORS #985). Perl TeX_Debugging.pool.ltxml:125-127
/// keeps this list for `\expanded`/`\unexpanded`/`\detokenize` ("could be extended further").
static KERNEL_PRIMITIVE_STANDINS_FOR_MEANING: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"^\\(?:over|atop|above|overwithdelims|atopwithdelims|abovewithdelims|overline|underline)$",
  )
  .unwrap()
});
static LEAD_W_COLON_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\w+):").unwrap());
static UNTIL_SPEC: LazyLock<Regex> = LazyLock::new(|| Regex::new("^\\w?Until(\\w*):").unwrap());

/// The parameter text of a delimited parameter as TeX prints it (tex.web
/// §262 `print_cs`): every control word is followed by a space, so
/// `\def\x#1\foo#2{…}` shows `macro:#1\foo #2->…`. The delimiter tokens
/// live in `param.extra`; rendering them with `writable_tokens` (the one
/// print_cs-faithful path, shared with `\detokenize` and the expansion body)
/// keeps a `\meaning`-driven parser aligned — expkv-cs.tex:996-1001
/// `\ekvc@extract@mark@` delimits on `<space>#` and its aggregate keys ran
/// away without the space (expkv-bundle 13 errors; Perl omits it too).
/// Guard: `perfect_kernel_batch56::meaning_prints_delimiter_control_words_with_a_space`.
fn delimiter_text(param: &::latexml_core::parameter::Parameter, spec: &str) -> String {
  if let Some(tks) = param.extra.first()
    && !tks.is_empty()
  {
    writable_tokens(tks)
  } else {
    LEAD_W_COLON_RE.replace(spec, "").to_string()
  }
}

/// `\meaning` of a binding that displaced only the wrapper of a command the format made robust (latex.ltx:13474-13477
/// `\MakeRobust`): its `\N␣` is defined, so TeX's `macro:->\protect \N␣`, not the bare name Perl prints (amsmath
/// v2.13's `#1>` scan of `\meaning\hat`: 1306.1933, 1510.03229, 0906.5255). Not at `\N␣` itself, nor for ltcmd's
/// (`\N code`); a `\relax` left by a `\csname` probe of `\N␣` is LaTeX's undefined (`\@ifundefined`).
fn robust_wrapper_text(token: &Token, name: &Token) -> Option<String> {
  robust_inner(token, name).map(|inner| {
    s!(
      "macro:->{}",
      writable_tokens(&Tokens!(T_CS!("\\protect"), inner))
    )
  })
}

/// The `\N␣` of [`robust_wrapper_text`]; looked up, never interned (tikz's `\tikz@math@@getmeaning` asks per token).
fn robust_inner(token: &Token, name: &Token) -> Option<Token> {
  let (inner, code) = name.with_str(|n| (Token::try_cs(s!("{n} ")), Token::try_cs(s!("{n} code"))));
  inner.filter(|inner| {
    is_defined_token(inner)
      && !x_equals(token, inner)
      && !code.is_some_and(|code| has_meaning(&code))
  })
}

/// The inner `\N␣` when `token` is a binding (a primitive, constructor or math primitive) whose `\meaning` is TeX's
/// robust wrapper text, `macro:->\protect \N␣ ` (`robust_wrapper_text`): a consumer that believes "macro" and expands
/// `token` one step must find `\protect \N␣` there (etoolbox's `\pretocmd`, OXIDIZED_DESIGN_DIVERGENCES #1221).
pub fn robust_binding_inner(token: &Token) -> Option<Token> {
  let name = match lookup_meaning(token)? {
    Stored::Primitive(p) => p.get_cs_or_alias().into_owned(),
    Stored::Constructor(c) => c.get_cs_or_alias().into_owned(),
    Stored::MathPrimitive(m) => m.get_cs_or_alias().into_owned(),
    _ => return None,
  };
  robust_inner(token, &name)
}

// TODO: Rethink the numeric juggling here to make sense in our low-level proglang.
static TRACE_MACROS: u8 = 0x1;
static TRACE_COMMANDS: u8 = 0x2;
static _TRACE_ALL: u8 = 0x3; // MACROS | COMMANDS
static _TRACE_PROFILE: u8 = 0x4;

use latexml_core::definition::closure_body_meaning;

use crate::prelude::*;

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Debugging Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  DefConstructor!("\\lx@ERROR{}{}", "<ltx:ERROR class='ltx_#1'>#2</ltx:ERROR>");

  //======================================================================
  // running modes
  //----------------------------------------------------------------------
  // \batchmode        c  acts like pressing Q in response to an error.
  // \errorstopmode    c  switches to normal interaction for processing errors.
  // \nonstopmode      c  acts like pressing R in response to an error.
  // \scrollmode       c  acts like pressing S in response to an error.
  // \pausing          pi if positive, the program halts after every line is read from the input
  // file and waits for a response from the user.

  // tex.web §71 `interaction` (batch=0, nonstop=1, scroll=2, errorstop=3) is a
  // global, not an eqtb entry (§1265 `new_interaction`). LaTeXML has no
  // terminal, so the modes only matter where tex.web consults them: §484 makes a
  // `\read` from the terminal FATAL below scroll mode — the halt idiom of
  // iftex.sty:51 `\IFTEX@Require` and expl3's `\__msg_fatal_exit:`
  // (`\batchmode\read -1 to …`). Absent = above nonstop (tex.web §1758 starts in errorstop; a terminal-less
  // run can only ever prompt into EOF, so scroll/errorstop both stay no-ops). KNOWN_PERL_ERRORS #213, DIVERGENCES #220.
  DefPrimitive!(T_CS!("\\errorstopmode"), None, {
    AssignValue!("INTERACTION_MODE", Number::new(3), Some(Scope::Global));
  });
  DefPrimitive!(T_CS!("\\scrollmode"), None, {
    AssignValue!("INTERACTION_MODE", Number::new(2), Some(Scope::Global));
  });
  DefPrimitive!(T_CS!("\\nonstopmode"), None, {
    AssignValue!("INTERACTION_MODE", Number::new(1), Some(Scope::Global));
  });
  DefPrimitive!(T_CS!("\\batchmode"), None, {
    AssignValue!("INTERACTION_MODE", Number::new(0), Some(Scope::Global));
  });
  DefRegister!("\\pausing", Number!(0));

  //======================================================================
  // Messages
  //----------------------------------------------------------------------
  // \message          c  writes an expanded token list on the terminal and to the log file.
  // \errmessage       c  displays text on the terminal and interrupts the program.
  // \errhelp          pt is text displayed on the terminal if h is pressed after an \errmessage
  // . \errorcontextlines pi is the number of lines to display on the terminal at an error.

  // Converts $tokens to a string in the fashion of \message and others:
  // doubles #, converts to string; optionally adds spaces after control sequences
  // in the spirit of the B Book, "show_token_list" routine, in 292.
  // [This could be a $tokens->unpackParameters, but for the curious space treatment]
  // Perl TeX_Debugging.pool.ltxml L65-68: `NoteLog(writableTokens(Expand($stuff)))`
  // — the log gets it unconditionally (no `$VERBOSITY` guard) and it never reaches
  // stderr. `NoteLog!` is the faithful vehicle; the old `if current_verbosity() > -1
  // { Note!(...) }` both echoed to stderr (Perl does not) and dropped `\message`
  // from the log under `--quiet` (the #763 log-floor bug).
  //
  // The text is tex.web §1279 `scan_toks(false, true)`: the `{` is found by
  // expanding (`\message\expandafter{\foo}`), the text is expanded as it is
  // read (`\the` once, `\protected` macros kept), and a file that ends inside
  // it is a runaway, "File ended while scanning text of \message" (§338-339).
  // Perl reads a `{}` argument and expands it after (TeX_Debugging.pool.ltxml:65).
  DefPrimitive!("\\message XGeneralText", sub [(message)] {
    NoteLog!(writable_tokens(&message));
  });

  DefRegister!("\\errhelp", Tokens!());
  // tex.web §1283/§23571: `\errmessage` runs `error`, so it COUNTS — 100 of
  // them are a fatal stop (§1887-1890). Perl TeX_Debugging.pool.ltxml:71-74
  // only `Note`s it (KPE #195), which let expl3's `\msg_error` (`\tex_errmessage:D`,
  // expl3-code.tex:349) loop unbounded: csvsimple-l3's `sort by=` head read
  // repeats a missing-file error forever (90,508 times to TokenLimit) where
  // pdflatex aborts at 100. Counting it lets the consecutive-error breaker
  // (`MAX_CONSECUTIVE_ERRORS`) end the loop with a partial document. Guard:
  // `perfect_kernel_batch56::errmessage_counts_toward_the_error_breaker`.
  // Its text is `\message`'s, `scan_toks(false, true)` (§1279 `issue_message`).
  // The help is shown as it stands, tex.web §1283 `token_show(err_help)`, unexpanded: t4enc.def:36-39's `\m`
  // keeps `\m #1` in it, which Perl's `Expand(\the\errhelp)` (TeX_Debugging.pool.ltxml:73) called again for ever
  // (2405.01972, `\m{y}` in T4: Fatal PushbackLimit).
  DefPrimitive!("\\errmessage XGeneralText", sub[(message)] {
    let help = match internal_register_value("\\errhelp") {
      Some(RegisterValue::Tokens(help)) => help.to_string(),
      _ => String::new(),
    };
    let text = if help.trim().is_empty() { message.to_string() } else { s!("{message}: {help}") };
    Error!("errmessage", "\\errmessage", text);
  });
  DefRegister!("\\errorcontextlines", Number!(5));

  //======================================================================
  // meaning
  //----------------------------------------------------------------------
  // \meaning          c  adds characters describing a token to the output stream.
  // Not sure about this yet...
  // NOTE: Lots of back-and-forth mangle with definition vs cs; don't do that!
  // The token is read at `normal` scanner status (tex.web §471, as for
  // `\string`): at a file's end it is the first token of the enclosing input.
  DefMacro!(T_CS!("\\meaning"), None, {
    let token = token_or_relax(read_token_across_input_ends()?, "Token")?;
    let mut meaning = String::from("undefined");
    // A `\noexpand` marker (the `\special_relax` family) is tex.web §358's
    // `relax` variant with chr `no_expand_flag`, and `print_meaning` shows it
    // as `\relax` (§266 `print_cmd_chr(relax, …)`) — never the marker's own
    // name, which Perl prints (divergence #238).
    let token = if token.is_noexpand_family() {
      T_CS!("\\relax")
    } else {
      token
    };
    if let Some(definition) = if token == T_ALIGN!() {
      Some(Stored::Token(token))
    } else {
      lookup_meaning(&token)
    } {
      // First, if this definition is a primitive|conditional|constructor,
      // check to see if it has an alias, which would allow us to work with a token
      // Check for font-defined primitives: \meaning\fiverm => "select font cmr5"
      // Perl: only shows "at Xpt" when explicit "at" or "scaled" was used in \font
      if let Stored::Primitive(_) = &definition {
        let cs_str = token.to_string();
        let key = s!("fontinfo_{}", cs_str);
        // with_value avoids the Stored envelope clone on the Font arm;
        // we only need the font's name string out.
        let name_opt = with_value(&key, |v| match v {
          Some(Stored::Font(f)) => f.name.as_ref().map(|n| n.to_string()),
          _ => None,
        });
        if let Some(name) = name_opt {
          let at_key = s!("fontinfo_at_{}", cs_str);
          let at_info = with_value(&at_key, |v| match v {
            Some(Stored::String(s)) => with(*s, |at| format!(" at {at}")),
            _ => String::new(),
          });
          meaning = format!("select font {}{}", name, at_info);
          return Ok(Tokens::new(Explode!(meaning)));
        }
      }
      let definition: Stored = match definition {
        Stored::Primitive(primitive) => {
          let cs = primitive.get_cs_or_alias();
          if cs.with_str(|s| s == "\\special_relax") {
            // A `\let` alias of a `\noexpand` marker holds the `relax`
            // variant itself (tex.web §1221 `define(p, relax, no_expand_flag)`),
            // whose meaning prints as `\relax` (§266), not the marker's name.
            Stored::Token(T_CS!("\\relax"))
          } else if cs.with_str(|s| s == "\\lx@directlua") || token.to_string() == "\\directlua" {
            Stored::Token(T_CS!("\\directlua"))
          } else if cs.with_str(|s| s == "\\lx@luaescapestring")
            || token.to_string() == "\\luaescapestring"
          {
            Stored::Token(T_CS!("\\luaescapestring"))
          } else if let Some(face) = robust_wrapper_text(&token, &cs) {
            return Ok(Tokens::new(ExplodeChars!(face)));
          } else {
            Stored::Token(cs.into_owned())
          }
        },
        Stored::Constructor(constructor) => {
          if let Some(face) = robust_wrapper_text(&token, &constructor.get_cs_or_alias()) {
            return Ok(Tokens::new(ExplodeChars!(face)));
          }
          Stored::Token(constructor.get_cs_or_alias().into_owned())
        },
        Stored::Conditional(cond) => Stored::Token(cond.get_cs_or_alias().into_owned()),
        // `DefMath` atoms are constructors in Perl, so they take the same
        // reduction; the catch-all rendered them as `Stored[??]`, which
        // `\meaning`-sniffing packages (tikzlibrarymath.code.tex:22-46
        // `\tikz@math@@getmeaning`) then misparse. Witness: sunpath.
        Stored::MathPrimitive(m) => {
          if let Some(face) = robust_wrapper_text(&token, &m.get_cs_or_alias()) {
            return Ok(Tokens::new(ExplodeChars!(face)));
          }
          Stored::Token(m.get_cs_or_alias().into_owned())
        },
        other => other,
      };

      // Now that we've tried to obtain an expandable definition, do the TeX dance:
      match definition {
        Stored::Token(t) => {
          let cc = t.get_catcode();
          let mut text = if cc == Catcode::SPACE {
            String::from(" ")
          } else {
            t.to_string()
          };
          if text == "\\lx@directlua" {
            text = String::from("\\directlua");
          } else if text == "\\lx@luaescapestring" {
            text = String::from("\\luaescapestring");
          }
          meaning = String::from(cc.meaning());
          if !meaning.is_empty() {
            meaning.push(' ');
          }
          meaning.push_str(&text);
        },
        Stored::Register(register) => {
          // Perl dispatches on the *concrete* class here. A CharDef is a
          // subclass of Register, but `ref $definition` yields
          // `...::Definition::CharDef`, which misses the `/register$/` arm and
          // lands on the `/chardef$/` one. We store both as `Stored::Register`,
          // discriminated by `register_type`, so test the chardef case first.
          // Perl: Engine/TeX_Debugging.pool.ltxml L166-168.
          if matches!(register.register_type, RegisterType::CharDef) {
            // Perl reads `($$definition{mathglyph} ? '\mathchar' : '\char')`,
            // but `Core/Definition/CharDef.pm` L32-35 blesses only
            // cs/parameters/mode/value/encoding/registerType/readonly/locator —
            // no `mathglyph` key is ever set on a CharDef, so Perl's ternary
            // always yields `\char`, including for `\mathchardef`. Our
            // `Register` *does* carry a decoded `mathglyph`, so branching on it
            // would silently diverge from Perl; emit `\char` unconditionally.
            let value = register.value.clone().map_or(0, NumericOps::value_of);
            // The literal `"` is load-bearing: packages recover the character
            // value by splitting \meaning on it with a delimited argument
            // (bxcoloremoji.sty's `\def\bxce@do#1"#2\relax`). Without it the
            // scan runs away and swallows the enclosing \fi tokens — witnesses
            // arXiv 2605.03971, 2606.06712 (a 1000-error `unexpected:fi` flood).
            meaning = format!("\\char\"{value}");
          } else {
            meaning = register.get_address().to_string();
          }
        },
        Stored::Expandable(expandable) => {
          // short-circuit some troublesome discrepancies with TeX, which end up macros on our end,
          // but \meaning expects as primitives in the CTAN ecosystem.
          let cs = expandable.get_cs_or_alias().to_string();
          let cs_token = token.to_string();
          let kernel_closure = matches!(expandable.expansion, Some(ExpansionBody::Closure(_)));
          let shown_as_primitive = |name: &str| {
            EXCEPTION_MACRO_NAMES_FOR_MEANING.is_match(name)
              || (kernel_closure && EXPANDABLE_PRIMITIVE_NAMES_FOR_MEANING.is_match(name))
          };
          // (LaTeX's own `\underline` is a robust macro, latex.ltx:16369, and only its `\@@underline` copy, :16368, is
          // the primitive: the name itself keeps its macro meaning)
          if expandable.origin.is_latexml_owned()
            && KERNEL_PRIMITIVE_STANDINS_FOR_MEANING.is_match(&cs)
            && !(cs == "\\underline" && cs_token == "\\underline")
          {
            return Ok(Tokens::new(ExplodeChars!(cs)));
          }
          // These exceptions could be extended further, as we add more .sty/.cls support
          if shown_as_primitive(&cs) || shown_as_primitive(&cs_token) {
            let mut canonical = if shown_as_primitive(&cs_token) {
              cs_token
            } else {
              cs
            };
            if let Some(stripped) = canonical.strip_prefix("\\lx@") {
              canonical = format!("\\{stripped}");
            }
            return Ok(Tokens::new(ExplodeChars!(canonical)));
          }
          let params = match expandable.get_parameters() {
            Some(ps) => ps.get_parameters(),
            None => &[],
          };
          let mut spec_parts: Vec<SymStr> = Vec::new();
          let mut p_trailer = "";
          // params.iter().map(|param| LEAD_W_COLON_RE.replace(&param.spec,"") ).collect();
          let mut arg_index = 0;
          for param in params.iter() {
            let mut p_spec = pin!("");
            let mut continue_flag = false;
            // TODO: avoiding the allocation is quite painful here, since arena gets into mutability
            // locking
            let spec = to_string(param.spec);
            match spec.as_str() {
              "RequireBrace" => {
                // tex's \meaning prints out the required braces for "\def\a#{}" variants
                p_trailer = "{";
                p_spec = pin!("{");
              },
              "UntilBrace" => {
                // `\def\b#1#{…}`: TeX's `macro:#1{->…{` (tex.web §473-476), the brace after the parameter too
                p_trailer = "{";
                arg_index += 1;
                p_spec = pin(s!("#{arg_index}{{"));
              },
              other if other.starts_with("Match:") => {
                // just match, don't increment arg index
                p_spec = pin(delimiter_text(param, other));
              },
              other if UNTIL_SPEC.is_match(other) => {
                // implied argument at this slot
                let delim = delimiter_text(param, other);
                arg_index += 1;
                p_spec = pin(s!("#{arg_index}{delim}"));
                // A `#{` delimiter's brace ends the replacement text too (tex.web §476; `parse_def_parameters`).
                if param
                  .extra
                  .first()
                  .and_then(|tks| tks.unlist_ref().last())
                  .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
                {
                  p_trailer = "{";
                }
              },
              _other => {
                // regular parameter, increment
                // skip the latexml-only requirement params, but only here,
                // since Match also have "novalue" set.
                if param.novalue {
                  continue_flag = true;
                } else {
                  arg_index += 1;
                  // ALL parameters — including optional ones — render as a
                  // plain `#N`, matching Perl `\meaning`. Perl's `\meaning`
                  // reflects LaTeXML's internal *parameter count*, not TeX
                  // bracket syntax: an optional-arg command like
                  // `\newcommand{\foo}[2][d]{...}` (or `\cite`) shows
                  // `macro:#1#2->…`, NOT `macro:[#1]#2->…`.
                  //
                  // A prior divergence rendered optional params as `[#N]`
                  // to placate etoolbox `\robustify` (2110.11931). That was
                  // wrong: `\robustify` round-trips a CS through
                  // `\meaning`+`\scantokens`+`\def`, so a literal `[#1]`
                  // becomes a *delimited* parameter — the rebuilt `\cite{x}`
                  // then forward-scans for `[`, swallowing the next
                  // environment's optional arg (e.g. `\begin{figure}[th]`),
                  // and the float collapses with "\caption outside any
                  // known float" / "Can't close environment figure".
                  // Driver: 1908.01908. With plain `#N` (Perl-faithful) the
                  // rebuilt body is still opaque `CODE(...)` garbage in BOTH
                  // engines — `\robustify` cannot reconstruct a closure-
                  // backed primitive — but argument scanning stays
                  // undelimited, exactly as in Perl, so following optional
                  // args are untouched. Perl emits the same `CODE(...)`
                  // text and zero errors.
                  p_spec = pin(s!("#{arg_index}"));
                }
              },
            }
            if !continue_flag {
              spec_parts.push(p_spec);
            }
          }
          let mut spec: String = join(&spec_parts, "");
          spec = spec.replace("{}", "");
          spec = spec.replace("Token", "");

          // The prefixes print through `print_esc`, so in `\escapechar` (tex.web §1295; `print_meaning` §296): ltcmdhooks
          // reads them with `\escapechar` set to `/` (latex.ltx:7011-7016, `\__hook_make_prefixes:w`).
          let esc = escapechar();
          let mut prefixes = String::new();
          for (set, name) in [
            (expandable.is_protected, "protected"),
            (expandable.is_long, "long"),
            (expandable.is_outer, "outer"),
          ] {
            if set {
              prefixes.push_str(&esc);
              prefixes.push_str(name);
            }
          }
          if !prefixes.is_empty() {
            prefixes.push(' ');
          }
          let expansion = match expandable.get_expansion() {
            None => String::new(),
            // Perl's `CODE(0x…)`, the name for the address (QA89; cnltx_en).
            Some(ExpansionBody::Closure(_)) => closure_body_meaning(&expandable.get_cs_name()),
            Some(ExpansionBody::Tokens(tks)) => writable_tokens(tks),
          };
          meaning = format!("{prefixes}macro:{spec}->{expansion}{p_trailer}");
        },
        e => {
          // Handle other Stored variants gracefully (e.g., Register, Constructor, etc.)
          meaning = format!("{e}");
        },
      }
    }
    ExplodeChars!(meaning)
  });

  //======================================================================
  // Showing internal things
  //----------------------------------------------------------------------

  // \show             c  writes a token's definition on the terminal and to the log file.
  // \showbox          c  writes the contents of a box to the log file.
  // \showlists        c  writes information about current lists to the log file.
  // \showthe          c  writes a value on the terminal and to the log file and interrupts the
  // program. \showboxbreadth   pi is the maximum number of items per level written by \showbox
  // and \showlists. \showboxdepth     pi is the maximum level written by \showbox and \showlists.

  // Debugging aids; Ignored!
  DefPrimitive!("\\show Token", sub[(arg)] {
    let lhs = if arg.get_catcode() == Catcode::CS {
      s!("{arg}=")
    } else { String::new() };
    // `\meaning` reads its token itself (no parameter to revert it into).
    let stuff = Tokens!(T_CS!("\\meaning"), arg);
    let rhs = writable_tokens(&Expand!(stuff));
    if let Some(file) = show_stream_file()? {
      // tex.web §296 `print_meaning`: a macro's text starts a line of its own after "macro:".
      let is_macro = with_meaning(&arg, |defn| matches!(defn, Some(Stored::Expandable(_))));
      match rhs.split_once("macro:").filter(|_| is_macro) {
        Some((head, body)) => show_to_stream(&file, &[&s!("> {lhs}{head}macro:"), body]),
        None => show_to_stream(&file, &[&s!("> {lhs}{rhs}")]),
      }
    } else {
      Note!(s!("> {lhs}{rhs}\n{}", get_locator()));
    }
  });
  DefPrimitive!("\\showbox Number", sub[(arg)] {
    let n     = arg.value_of();
    Debug!("Box {n} = {:?}", lookup_value(&s!("box{n}")));
  });
  def_primitive_noop("\\showlists")?;
  // tex.web §1297: `\showthe` reads its operand as `\the` does (§465 `the_toks`), shows "> value." and typesets
  // nothing; Perl's `\showthe Token` (TeX_Debugging.pool.ltxml:193) left the operand's tail to typeset.
  DefPrimitive!("\\showthe", sub[_args] {
    let value = writable_tokens(&crate::tex_macro::the_toks()?);
    if let Some(file) = show_stream_file()? {
      show_to_stream(&file, &[&s!("> {value}")]);
    } else {
      Note!(s!("> {value}.\n{}", get_locator()));
    }
  });
  DefRegister!("\\showboxbreadth", Number!(5));
  DefRegister!("\\showboxdepth", Number!(3));

  //======================================================================
  // Tracing
  //----------------------------------------------------------------------
  // \tracingcommands   pi if positive, writes commands to the log file.
  //
  // \tracinglostchars  pi if positive, writes characters not in the current font to the log file.
  //
  // \tracingmacros     pi if positive, writes to the log file when expanding macros and
  //                       arguments .
  //
  // \tracingonline     pi if positive, writes diagnostic output to the terminal as
  //                       well as to the log file.
  //
  // \tracingoutput     pi if positive, writes contents of shipped out
  //                       boxes to the log file.
  //
  // \tracingpages      pi if positive, writes the page-cost calculations
  //                       to the log file.
  //
  // \tracingparagraphs pi if positive, writes a summary of the line-breaking
  //                       calculations to the  log file.
  //
  // \tracingrestores   pi if positive, writes save-stack
  //                       details to the log file.
  //
  // \tracingstats      pi if positive, writes memory usage statistics to the log file.
  //
  AssignValue!("tracingmacros"   => Number!(0));
  AssignValue!("tracingcommands" => Number!(0));
  // Perl TeX_Debugging.pool.ltxml:214-225 stores the Number itself, which the getter's `LookupValue` hands back: an
  // integer stored here failed the getter's Number lookup, so after a `\tracingmacros 0` every `\the\tracingmacros`
  // read nothing ("no auto-cast of Stored to Number", then "Missing number": arabtex's aedpatch.sty:29-30
  // `\edef\tr@ce@n{\nxp\tracingmacros \the\tracingmacros}`, 2609.25833).
  DefRegister!("\\tracingmacros", Number!(0),
  getter => { LookupNumber!("tracingmacros") },
  setter => sub[value,scope,_args] {
    let v = value.value_of();
    AssignValue!("tracingmacros" => Number!(v), scope);
    let p : u8 = lookup_int("TRACING") as u8;
    AssignValue!("TRACING" => if v > 0 { p | TRACE_MACROS  } else { p & !TRACE_MACROS });
  });
  DefRegister!("\\tracingcommands", Number!(0),
  getter => { LookupNumber!("tracingcommands") },
  setter => sub[value,scope,_args] {
    let v = value.value_of();
    AssignValue!("tracingcommands" => Number!(v), scope);
    let p : u8 = lookup_int("TRACING") as u8;
    AssignValue!("TRACING" => if v > 0 { p | TRACE_COMMANDS  } else { p & !TRACE_COMMANDS });
  });

  DefRegister!("\\tracingonline", Number!(0));
  DefRegister!("\\tracingstats", Number!(0));
  DefRegister!("\\tracingparagraphs", Number!(0));
  DefRegister!("\\tracingpages", Number!(0));
  DefRegister!("\\tracingoutput", Number!(0));
  DefRegister!("\\tracinglostchars", Number!(1));
  DefRegister!("\\tracingrestores", Number!(0));
});

/// The file the `\show` commands write to: the open `\openout` stream `\showstream` names (pdfTeX 1.40.24, pdftex
/// manual "\showstream"), else `None`, the terminal and the log. Read at its address, as pdfTeX reads its internal
/// parameter whatever a document made of the name (`\def\showstream{S}`).
pub(crate) fn show_stream_file() -> Result<Option<String>> {
  let Some(stream) = internal_register_value("\\showstream") else {
    return Ok(None);
  };
  let stream = stream.value_of();
  if !(0..16).contains(&stream) {
    return Ok(None);
  }
  Ok(with_value(&s!("output_file:{stream}"), |file| match file {
    Some(file @ Stored::String(_)) => Some(file.to_string()),
    _ => None,
  }))
}

/// A `\show` text written to its stream as pdfTeX does: a blank line, then the lines, with no context or "." after.
pub(crate) fn show_to_stream(file: &str, lines: &[&str]) {
  vfs_append_line(file, "");
  for line in lines {
    vfs_append_line(file, line);
  }
}
