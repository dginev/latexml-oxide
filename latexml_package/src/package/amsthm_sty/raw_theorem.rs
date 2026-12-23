//! amsthm's and ntheorem's own `\@thm`, called by a document instead of `\newtheorem`: amsthm.sty:130-150
//! `\@thm{<style code>}{<counter>}{<title>}` (1801.04607, 1711.10661, 1901.00988, 1902.01765, 2209.01584, 2410.20094)
//! and ntheorem.sty:870-905 `\@thm{<type>}{<counter>}{<title>}` (1104.0081, 2402.05535). Each call declares the private
//! theorem `RAW_SET` with its own title, style and counter and begins it. `\newtheorem`'s theorems never come here.
use crate::{engine::latex_constructs::*, prelude::*};

/// The private theorem set every call declares: the document's own names (`\lem`, `\thelem`) stay its own.
const RAW_SET: &str = "lx@thm@raw";
/// Set (locally) while amsthm's `\@thm` runs its style code: a binding's `\th@<style>` then sets its body font at once.
const RUNNING_STYLE: &str = "lx@thm@raw@style";
/// Set (locally) by an ntheorem `\th@<style>` run outside `\theoremstyle`, for the `\@thm` that follows it.
const STYLE_RAN: &str = "lx@thm@raw@styled";
/// Set while `\theoremstyle` digests a style, for the theorems declared after it.
const DECLARING_STYLE: &str = "lx@theoremstyle@declaring";
/// The font in force where `\@thm` was called, which the theorem's body begins in.
const BODY_FONT: &str = "lx@thm@raw@font";

fn set_tokens(register: &str, tokens: Tokens) -> Result<()> {
  assign_register(register, RegisterValue::Tokens(tokens), None, vec![])
}

fn tokens_of(register: &str) -> Tokens {
  match lookup_register_quiet(register) {
    Some(RegisterValue::Tokens(tokens)) => tokens,
    _ => Tokens!(),
  }
}

/// `\theoremstyle`'s run of `\th@<style>`: its registers, and no font change in the preamble.
pub fn declare_theorem_style(style: Token) -> Result<()> {
  assign_value(DECLARING_STYLE, true, None);
  let digested = digest(Tokens::new(vec![style]));
  assign_value(DECLARING_STYLE, false, None);
  digested.map(|_| ())
}

/// The expansion of amsthm's `\th@<style>`: nothing but in the style code of a direct `\@thm`, where the body font is
/// the style's own font command (amsthm.sty:216-234), so that what follows it there (`\th@plain\upshape`) wins.
pub fn amsthm_style_code() -> Tokens {
  if lookup_bool(RUNNING_STYLE) {
    tokens_of("\\thm@bodyfont")
  } else {
    Tokens!()
  }
}

/// The expansion of ntheorem's `\th@<style>` before a direct `\@thm` (`\th@nonumberplain\normalfont\@thm…`): the code
/// the `amsthm` option gives the style (`\lx@ntheorem@code@<style>`, ntheorem_sty.rs), else `\theorem@separator`.
pub fn ntheorem_style_code(style: &str) -> Result<Tokens> {
  if lookup_bool(DECLARING_STYLE) {
    return Ok(Tokens!());
  }
  assign_value(STYLE_RAN, true, None);
  let code = T_CS!(s!("\\lx@ntheorem@code@{style}"));
  if has_meaning(&code) {
    return Ok(Tokens!(code));
  }
  set_tokens("\\thm@headpunct", Tokens!(T_CS!("\\theorem@separator")))?;
  Ok(Tokens!())
}

/// Is `argument` a counter's name? It is then the first argument of the kernel's `\@thm{<counter>}{<title>}`
/// (latex.ltx:17176): the bindings of spie, achemso and jmlr load amsthm where the class does not. A name holds no command
/// (`main_thm`'s `_` is no letter, an active `:` is in a babel document); style code holds one, or is empty.
fn names_a_counter(argument: &Tokens) -> bool {
  let tokens = argument.unlist_ref();
  !tokens.is_empty() && tokens.iter().all(|t| t.get_catcode() != Catcode::CS)
}

/// Declares [`RAW_SET`] from the registers in force and returns the call that begins it. `kind` is ntheorem's type, the
/// theorem's class and list (`ltx_theorem_<kind>`, `theorem:<kind>`); amsthm's `\@thm` is told none. `reference` is the
/// name cleveref knows it by: ntheorem's type (cleveref.sty:3043), amsthm's counter.
fn begin_raw_theorem(
  kind: &str,
  reference: &str,
  starred: bool,
  counter: Tokens,
  title: Tokens,
  frame: Tokens,
) -> Result<Tokens> {
  if let Some(font) = lookup_font() {
    assign_value(BODY_FONT, Stored::Font(font), None);
  }
  set_tokens("\\thm@bodyfont", Tokens!(T_CS!("\\lx@thm@raw@font")))?;
  let mut styling = vec![T_CS!("\\lx@thm@raw@frame"), T_BEGIN!()];
  styling.extend(ExplodeText!(kind));
  styling.push(T_END!());
  styling.extend(frame.unlist());
  set_tokens("\\thm@styling", Tokens::new(styling))?;
  if !is_defined(&s!("\\c@{RAW_SET}")) {
    NewCounter!(RAW_SET, "", idprefix => "Thmstar");
  }
  let alias = Some(ExpansionBody::Tokens(Tokens::new(ExplodeText!(reference))));
  let alias_cs = T_CS!(s!("\\cref@{RAW_SET}@alias"));
  DefMacro!(alias_cs, None, alias, scope => Some(Scope::Global));
  define_new_theorem(
    starred.then(|| Tokens!(T_OTHER!("*"))),
    Tokens::new(ExplodeText!(RAW_SET)),
    Some(counter).filter(|t| !t.is_empty()),
    Some(title).filter(|t| !t.is_empty()),
    None,
    None,
  )?;
  Ok(Invocation!(T_CS!("\\lx@thm"), vec![Tokens::new(
    ExplodeText!(RAW_SET)
  )]))
}

/// The end of [`RAW_SET`] when it is the innermost thing open: no group, and no `\trivlist` of its body.
fn raw_theorem_to_end() -> Option<Token> {
  let end = T_CS!(s!("\\lx@env@bare@end@{RAW_SET}"));
  let on_top =
    is_value_bound("lx@env@bare@end", Some(0)) && lookup_token("lx@env@bare@end") == Some(end);
  let level = get_frame_depth() as i64;
  let in_trivlist = with_value("open_trivlists", |open| {
    let Some(Stored::VecDequeStored(open)) = open else {
      return false;
    };
    let Some(Stored::HashStored(list)) = open.back() else {
      return false;
    };
    matches!(list.get("group_level"), Some(Stored::Int(at)) if *at >= level)
  });
  (on_top && !in_trivlist).then_some(end)
}

/// What both packages' theorems share; loaded by either.
pub fn define_raw_theorem_support() -> Result<()> {
  DefPrimitive!("\\lx@thm@raw@font", {
    if let Some(Stored::Font(font)) = lookup_value(BODY_FONT) {
      // (`\f@shape` too, for a `\small` in the body)
      sync_nfss_font_codes(&font);
      assign_font(font, Some(Scope::Local));
    }
  });
  // Inside the theorem `\endtrivlist` ends it, as `\@thm` is a `\trivlist` (amsthm.sty:133): `\@endtheorem`, a `\let` copy of it
  // and `\qed\endtrivlist` all come to it.
  RawTeX!(
    r"\def\lx@thm@raw@frame#1{\lx@thm@raw@kind{#1}%
\ifx\endtrivlist\lx@thm@raw@endtrivlist\else\let\lx@thm@raw@kernel@endtrivlist\endtrivlist\let\endtrivlist\lx@thm@raw@endtrivlist\fi}"
  );
  DefMacro!("\\lx@thm@raw@endtrivlist", sub[_args] {
    Ok(match raw_theorem_to_end() {
      // (ntheorem sets the end mark in `\@endtheorem` alone, ntheorem.sty:145-161)
      Some(end) => Tokens!(T_CS!("\\let"), T_CS!("\\thm@doendmark"), T_CS!("\\relax"), end),
      None => Tokens!(T_CS!("\\lx@thm@raw@kernel@endtrivlist")),
    })
  }, protected => true);
  DefConstructor!("\\lx@thm@raw@kind{}", sub[document, args] {
    let kind = args[0].as_ref().map(|k| k.to_string()).unwrap_or_default();
    if let Some(mut theorem) = document.get_element().filter(|node| node.get_name() == "theorem") {
      if kind.is_empty() {
        theorem.remove_attribute("class")?;
        document.set_attribute(&mut theorem, "inlist", "thm")?;
      } else {
        let class: String = kind.chars().filter(|c| c.is_alphanumeric()).collect();
        document.set_attribute(&mut theorem, "class", &s!("ltx_theorem_{class}"))?;
        document.set_attribute(&mut theorem, "inlist", &s!("thm {}", theorem_list_name(&kind)))?;
      }
    }
  }, reversion => "", sizer => 0);
  Ok(())
}

/// amsthm.sty:130-150 `\@thm`, over the kernel's, which a counter's name as first argument still calls.
pub fn define_amsthm_thm() -> Result<()> {
  define_raw_theorem_support()?;
  RawTeX!(
    r"\@ifundefined{lx@amsthm@thm}{\let\lx@amsthm@kernel@thm\@thm}{\ifx\@thm\lx@amsthm@thm\else\let\lx@amsthm@kernel@thm\@thm\fi}%
\def\lx@amsthm@thm#1{\lx@amsthm@thm@dispatch{#1}}\let\@thm\lx@amsthm@thm
\def\thm@swap{N}\def\lx@amsthm@styles@head#1#2#3#4{\let\thmname\@iden\let\thmnumber\@iden\let\thmnote\@iden
\@ifempty{#2}{\let\thmname\@gobble}{}\@ifempty{#3}{\let\thmnumber\@gobble}{}\@ifempty{#4}{\let\thmnote\@gobble}{}#1{#2}{#3}{#4}}%
\def\lx@amsthm@thm@setup{\ifhmode\unskip\unskip\par\fi\normalfont\let\thmheadnl\relax\let\thm@swap\@gobble
\let\lx@amsthm@thmhead\thmhead\let\lx@amsthm@swappedhead\swappedhead
\thm@headfont{\bfseries}\thm@notefont{\fontseries\mddefault\upshape}\thm@headpunct{.}\thm@headformatter{}\thm@headstyling{\lx@makerunin}\thm@space@setup}"
  );
  DefMacro!("\\lx@amsthm@thm@dispatch{}", sub[(style)] {
    if names_a_counter(&style) {
      return Ok(Invocation!(T_CS!("\\lx@amsthm@kernel@thm"), vec![style]));
    }
    let mut call = vec![T_CS!("\\lx@amsthm@thm@setup"), T_CS!("\\lx@amsthm@thm@runs@style")];
    call.extend(style.unlist());
    call.push(T_CS!("\\lx@amsthm@thm@begin"));
    Ok(Tokens::new(call))
  });
  DefPrimitive!("\\lx@amsthm@thm@runs@style", {
    assign_value(RUNNING_STYLE, true, None);
  });
  // What the style code set is read once it has run: `\thm@swap` (amsthm.sty:137, :141), `\thmheadnl`, `\thmhead`.
  DefPrimitive!("\\lx@amsthm@thm@begin{}{}", sub[(counter, title)] {
    assign_value(RUNNING_STYLE, false, None);
    let swap = x_equals(&T_CS!("\\thm@swap"), &T_CS!("\\@firstoftwo"));
    assign_value("thm@swap", swap, None);
    if !x_equals(&T_CS!("\\thmheadnl"), &T_CS!("\\relax")) {
      set_tokens("\\thm@headstyling", Tokens!())?;
    }
    let (head, own) = if swap { ("\\swappedhead", "\\lx@amsthm@swappedhead") } else { ("\\thmhead", "\\lx@amsthm@thmhead") };
    if !x_equals(&T_CS!(head), &T_CS!(own)) {
      // (amsthm.sty:167-172: the head the style defined, a part without text gobbled)
      set_tokens("\\thm@headformatter", Tokens!(T_CS!("\\lx@amsthm@styles@head"), T_CS!(head)))?;
    }
    set_tokens("\\thm@numbering", Tokens!(T_CS!("\\arabic")))?;
    let starred = counter.is_empty();
    let reference = Expand!(counter.clone()).to_string();
    let begin = begin_raw_theorem("", &reference, starred, counter, title.clone(), Tokens!())?;
    let formatter = tokens_of("\\thm@headformatter");
    if starred && !formatter.is_empty() {
      unnumbered_head(formatter, title)?;
    }
    unread(begin);
  });
  // A class or package file's copy of the text (amsart.cls:1511) defines the same command (`:locked@files`, state.rs
  // `copies_locked_interface`: by its `\let\thm@swap\@gobble`); a `\@thm` of its own goes through.
  AssignValue!("\\@thm:locked@files" => true, Some(Scope::Global));
  AssignValue!("\\@thm:locked@copies" => Stored::Token(T_CS!("\\lx@amsthm@thm")), Some(Scope::Global));
  AssignValue!("\\@thm:locked@calls" => Stored::Token(T_CS!("\\thm@swap")), Some(Scope::Global));
  Ok(())
}

/// The head an amsthm head format makes without a number: its second argument is empty (amsthm.sty:144
/// `\@begintheorem{#3}{}`), where `define_new_theorem` passes `\the<counter>`.
fn unnumbered_head(formatter: Tokens, title: Tokens) -> Result<()> {
  let mut body = vec![T_CS!("\\the"), T_CS!("\\thm@headfont")];
  body.extend(formatter.unlist());
  body.push(T_BEGIN!());
  body.extend(title.unlist());
  body.extend([
    T_END!(),
    T_BEGIN!(),
    T_END!(),
    T_BEGIN!(),
    T_PARAM!(),
    T_OTHER!("1"),
    T_END!(),
  ]);
  body.extend([T_CS!("\\the"), T_CS!("\\thm@headpunct")]);
  let head = T_CS!(s!("\\format@title@{RAW_SET}"));
  let params = parse_parameters("{}", &head, true)?;
  let body = Some(ExpansionBody::Tokens(Tokens::new(body)));
  DefMacro!(head, params, body, scope => Some(Scope::Global));
  Ok(())
}

/// ntheorem.sty:870-905 `\@thm{<type>}{<counter>}{<title>}` and its `\@endtheorem` (:145-161): the first argument is a
/// name, never printed, whose symbol is the end mark.
pub fn define_ntheorem_thm() -> Result<()> {
  define_raw_theorem_support()?;
  RawTeX!(
    r"\def\lx@ntheorem@thm#1#2#3{\lx@ntheorem@thm@begin{#1}{#2}{#3}}\let\@thm\lx@ntheorem@thm
\def\theorem@headerfont{\normalfont\bfseries}\def\theorem@separator{}\def\InTheoType{None}%
\def\lx@ntheorem@thm@qed{\def\qed{\thm@symbol\expandafter{\the\qedsymbol}}}%
\def\lx@ntheorem@thm@nomark{\let\thm@doendmark\relax}"
  );
  DefPrimitive!("\\lx@ntheorem@thm@begin{}{}{}", sub[(kind, counter, title)] {
    if !lookup_bool(STYLE_RAN) {
      // (no `\th@<style>` ran here: the registers are those of the last `\theoremstyle`)
      set_tokens("\\thm@numbering", Tokens!(T_CS!("\\arabic")))?;
      set_tokens("\\thm@headstyling", Tokens!(T_CS!("\\lx@makerunin")))?;
      set_tokens("\\thm@headpunct", Tokens!(T_CS!("\\theorem@separator")))?;
      assign_value("thm@swap", false, None);
    }
    assign_value(STYLE_RAN, false, None);
    let kind = Expand!(kind).to_string();
    DefMacro!(T_CS!("\\InTheoType"), None, Some(ExpansionBody::Tokens(Tokens::new(ExplodeText!(&kind)))));
    set_tokens("\\thm@headfont", Tokens!(T_CS!("\\theorem@headerfont")))?;
    set_tokens("\\thm@prework", Tokens!())?;
    set_tokens("\\thm@postwork", declared_parameter(&kind, "\\thm@postwork"))?;
    // The mark is the type's, `\<type>Symbol` (:149), not `\theoremsymbol`, which only `\newtheorem` reads.
    let symbol = T_CS!(s!("\\{kind}Symbol"));
    let symbol = if !lookup_bool("ntheorem_thmmarks_option") || x_equals(&symbol, &T_CS!("\\@empty")) {
      Tokens!()
    } else if has_meaning(&symbol) {
      Tokens!(symbol)
    } else {
      declared_parameter(&kind, "\\thm@symbol")
    };
    let frame = if lookup_bool("ntheorem_thmmarks_option") {
      Tokens!(T_CS!("\\lx@ntheorem@thm@qed"))
    } else {
      Tokens!(T_CS!("\\lx@ntheorem@thm@nomark"))
    };
    set_tokens("\\thm@symbol", symbol)?;
    let starred = tokens_of("\\thm@numbering").is_empty();
    let counter = if starred && !counter.is_empty() {
      // A `nonumber…` style prints no number, and its theorem steps the counter (:878).
      step_counter(&Expand!(counter).to_string(), false)?;
      Tokens!()
    } else {
      counter
    };
    unread(begin_raw_theorem(&kind, &kind, starred, counter, title, frame)?);
  });
  DefMacro!("\\lx@ntheorem@endtheorem", sub[_args] {
    Ok(match raw_theorem_to_end() {
      Some(end) => {
        let mut ending = Vec::new();
        if tokens_of("\\thm@symbol").is_empty() {
          ending.push(T_CS!("\\lx@ntheorem@thm@nomark"));
        }
        // (:159: `\NoEndMark` holds for one theorem)
        ending.extend([end, T_CS!("\\global"), T_CS!("\\setendmarktrue")]);
        Tokens::new(ending)
      },
      None => Tokens!(T_CS!("\\endtrivlist")),
    })
  }, protected => true);
  RawTeX!(r"\def\@endtheorem{\lx@ntheorem@endtheorem}");
  // `\renewtheorem{proof}{Proof}[section]` declares the counter anew, within the section.
  DefPrimitive!("\\lx@ntheorem@renews{}", sub[(name)] {
    if name.eq_text("proof") && x_equals(&T_CS!("\\c@proof"), &T_CS!("\\lx@ntheorem@c@proof")) {
      Let!("\\c@proof", "\\relax", Scope::Global);
    }
  });
  Ok(())
}

/// ntheorem's `amsthm` option (ntheorem.sty:668-711): the styles amsthm names set their own head and body font, with a
/// period; `proof` has a counter, a name and an end mark.
pub fn define_ntheorem_amsthm_option() -> Result<()> {
  RawTeX!(
    r"\def\lx@ntheorem@code@plain{\def\theorem@headerfont{\normalfont\bfseries}\thm@headpunct{.}\itshape}%
\let\lx@ntheorem@code@nonumberplain\lx@ntheorem@code@plain
\def\lx@ntheorem@code@definition{\def\theorem@headerfont{\normalfont\bfseries}\thm@headpunct{.}\thm@numbering{\arabic}\normalfont}%
\def\lx@ntheorem@code@remark{\def\theorem@headerfont{\itshape}\thm@headpunct{.}\thm@numbering{\arabic}\normalfont}%
\providecommand\openbox{\ltx@qed}\providecommand\proofname{Proof}\gdef\proofSymbol{\openbox}"
  );
  // (the binding's definitions of these two are amsthm's)
  for style in ["definition", "remark"] {
    DefMacro!(
      T_CS!(s!("\\th@{style}")),
      None,
      Some(ExpansionBody::Closure(Rc::new(move |_args| {
        use_theorem_style(style);
        ntheorem_style_code(style)
      })))
    );
  }
  if !is_defined("\\c@proof") {
    NewCounter!("proof", "", idprefix => "Thmproof");
    Let!("\\lx@ntheorem@c@proof", "\\c@proof");
  }
  Ok(())
}

/// The value `register` had where `\newtheorem` declared the type `kind`, if one did.
fn declared_parameter(kind: &str, register: &str) -> Tokens {
  with_value(&s!("THEOREM_{kind}_PARAMETERS"), |saved| {
    let Some(Stored::VecDequeStored(saved)) = saved else {
      return Tokens!();
    };
    let mut entries = saved.iter();
    while let (Some(key), Some(value)) = (entries.next(), entries.next()) {
      if key.to_string() == register
        && let Stored::Tokens(tokens) = value
      {
        return tokens.clone();
      }
    }
    Tokens!()
  })
}
