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

/// The registers a document's own `\@thm` sets before the style.
const STYLED: [&str; 6] = [
  "\\thm@headfont",
  "\\thm@notefont",
  "\\thm@bodyfont",
  "\\thm@headpunct",
  "\\thm@headstyling",
  "\\thm@headformatter",
];

pub fn set_tokens(register: &str, tokens: Tokens) -> Result<()> {
  assign_register(register, RegisterValue::Tokens(tokens), None, vec![])
}

pub fn tokens_of(register: &str) -> Tokens {
  match lookup_register_quiet(register) {
    Some(RegisterValue::Tokens(tokens)) => tokens,
    _ => Tokens!(),
  }
}

/// `\theoremstyle`'s run of `\th@<style>` where the next `\newtheorem` reads the registers (ntheorem): its registers,
/// and no font change in the preamble.
pub fn declare_theorem_style(style: Token) -> Result<()> {
  assign_value(DECLARING_STYLE, true, None);
  let digested = digest(Tokens::new(vec![style]));
  assign_value(DECLARING_STYLE, false, None);
  digested.map(|_| ())
}

/// The code of `style` for the theorems declared under it, kept by [`keep_style`].
fn kept_style(style: &str) -> Token { T_CS!(s!("\\lx@amsthm@th@{style}")) }

/// The text of `command` if a document or a file wrote it, and not the start of a theorem.
fn written_text(command: &Token) -> Result<Option<Tokens>> {
  let text = lookup_definition(command)?.and_then(|code| code.get_expansion().cloned());
  Ok(match text {
    Some(ExpansionBody::Tokens(text)) if text.unlist_ref().first() != Some(&T_CS!("\\lx@thm")) => {
      Some(text)
    },
    _ => None,
  })
}

/// Keeps `\th@<style>` as it stands, or as the class's copy read beside its binding defines it for its own code: in TeX
/// that is the document's too (lipics: 1507.05544, 1804.10044, 1709.10285, 1812.11119, 1902.08149).
pub fn keep_style(style: &str, scope: Option<Scope>) {
  let _for_the_document = definition::origin::CopyProvidesGuard::new(0);
  let command = T_CS!(s!("\\th@{style}"));
  match copy_kept_meaning(&command) {
    Some(own) => assign_meaning(&kept_style(style), own, scope),
    None => let_i(&kept_style(style), &command, scope),
  }
}

/// Sets what a theorem of the style in force begins with, as amsthm.sty:130-141 `\@thm`: its defaults, then `\th@<style>`,
/// both in the group of its declaration (`in_theorem_style`), so nothing a style sets reaches the next theorem. A
/// `\thmhead` the style sets is the head of its theorems alone (0904.3938).
fn begin_theorem_style() -> Result<()> {
  // (amsthm.sty:85, :106, :126 `\csname th@\the\thm@style\endcsname`: expanded here, at the declaration;
  // 2507.04035)
  unread_one(T_CS!("\\endcsname"));
  unread(tokens_of("\\thm@style"));
  let name = read_cs_name()?.with_str(|name| name.strip_prefix('\\').unwrap_or(name).to_string());
  let style = kept_style(&name);
  // (as it stands now, for this declaration: changed in a group or put back, it is the next one's no more)
  if !is_theorem(&s!("th@{name}")) {
    keep_style(&name, None);
  }
  // (`\csname` makes an unknown style `\relax`, over `\@thm`'s `\normalfont`, :131; only `\theoremstyle` warns, :60)
  if !has_meaning(&style) {
    let_i(&style, &T_CS!("\\relax"), None);
    set_tokens("\\thm@bodyfont", Tokens!(T_CS!("\\normalfont")))?;
  }
  let (thmhead, outer) = (T_CS!("\\thmhead"), T_CS!("\\lx@amsthm@outer@thmhead"));
  let_i(&outer, &thmhead, None);
  digest(thm_defaults()?)?;
  declare_theorem_style(style)?;
  if let Some(text) = written_text(&style)? {
    // (a style the document wrote: its font commands are the body's)
    let mut body = tokens_of("\\thm@bodyfont").unlist();
    body.extend(text.unlist());
    set_tokens("\\thm@bodyfont", Tokens::new(body))?;
  }
  if !x_equals(&thmhead, &outer) {
    let head = T_CS!(s!("\\lx@thmhead@{name}"));
    let_i(&head, &thmhead, Some(Scope::Global));
    set_tokens(
      "\\thm@headformatter",
      Tokens!(T_CS!("\\lx@amsthm@styles@head"), head),
    )?;
  }
  if !x_equals(&T_CS!("\\thmheadnl"), &T_CS!("\\relax")) {
    set_tokens("\\thm@headstyling", Tokens!())?;
  }
  digest(Tokens!(T_CS!("\\lx@amsthm@old@fonts")))?;
  Ok(())
}

/// amsthm.sty:133-138, what the `\@thm` in force sets before the style: ours (a `\patchcmd{\@thm}{\thm@headpunct{.}}{…}`
/// counts; an AMS class's sets its head font too, amsart.cls:1517), or one the document writes whole.
fn thm_defaults() -> Result<Tokens> {
  let ours = T_CS!("\\lx@amsthm@thm");
  let mut defaults = vec![
    ours,
    T_BEGIN!(),
    T_CS!("\\lx@amsthm@thm@defaults"),
    T_END!(),
  ];
  let thm = lookup_definition(&T_CS!("\\@thm"))?;
  let Some(ExpansionBody::Tokens(body)) = thm.and_then(|thm| thm.get_expansion().cloned()) else {
    return Ok(Tokens::new(defaults));
  };
  let body = body.unlist();
  if body.first() == Some(&T_CS!("\\lx@amsthm@thm@dispatch")) {
    defaults[0] = T_CS!("\\@thm");
    if lookup_bool("amsthm.sty:class_marked") {
      defaults.extend(mouth::tokenize_internal("\\thm@headfont{\\lx@ams@class@headfont}").unlist());
    }
    return Ok(Tokens::new(defaults));
  }
  // (its assignments to the registers, up to the style `#1`)
  let before = body.iter().take_while(|t| t.get_catcode() != Catcode::ARG);
  let mut depth = 0;
  let mut copying = false;
  for token in before {
    if depth == 0 {
      let register = STYLED.iter().any(|register| *token == T_CS!(*register));
      copying = register || (copying && token.get_catcode() == Catcode::BEGIN);
    }
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ => {},
    }
    if copying {
      defaults.push(*token);
    }
  }
  Ok(Tokens::new(defaults))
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
  let end = environment_end(RAW_SET);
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
  // the tag of a written head; in a box the head puts around it (`\fbox`, `\underline`), where no tag may stand, its text
  DefConstructor!("\\lx@amsthm@tag{}", sub[document, args, props] {
    let font = match props.get("font") {
      Some(Stored::Font(font)) => Some(&**font),
      _ => None,
    };
    let tag = if document.is_openable("ltx:tag") { Some(document.open_element("ltx:tag", None, font)?) } else { None };
    if let Some(text) = &args[0] {
      document.absorb(text, None)?;
    }
    if let Some(tag) = tag {
      document.close_element_if_open("ltx:tag")?;
      if tag.get_first_child().is_none() {
        document.remove_node(tag);
      }
    }
  }, mode => "restricted_horizontal");
  DefPrimitive!("\\lx@amsthm@tagged{}", sub[(head)] { unread(tagged_head(head)?); });
  Ok(())
}

/// The written `head` with its `\thmname{…}\thmnumber{…}`, or the two swapped, right before `\thmnote` as the theorem's
/// tag. Both stay the text a head may test (`\ifnum\thmnumber{#2}>9`).
fn tagged_head(head: Tokens) -> Result<Tokens> {
  let definition = match head.unlist_ref().as_slice() {
    [command] => lookup_definition(command)?,
    _ => None,
  };
  let Some(definition) = definition else {
    return Ok(head);
  };
  let Some(ExpansionBody::Tokens(text)) = definition.get_expansion() else {
    return Ok(head);
  };
  let text = text.unlist_ref();
  let after_group = |open: usize| -> Option<usize> {
    let mut depth = 0;
    let close = (open..text.len()).find(|&at| {
      match text[at].get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => {},
      }
      depth <= 0
    })?;
    (close > open).then_some(close + 1)
  };
  let (name, number, note) = (T_CS!("\\thmname"), T_CS!("\\thmnumber"), T_CS!("\\thmnote"));
  let tag_end = |at: usize| -> Option<usize> {
    let second = if text[at] == name {
      number
    } else if text[at] == number {
      name
    } else {
      return None;
    };
    let middle = after_group(at + 1).filter(|&middle| text.get(middle) == Some(&second))?;
    after_group(middle + 1).filter(|&end| text.get(end) == Some(&note))
  };
  // (the first alone: a title has one tag, and a head may also write its text to a file)
  let Some((start, end)) = (0..text.len()).find_map(|at| Some((at, tag_end(at)?))) else {
    return Ok(head);
  };
  let mut tagged = text[..start].to_vec();
  tagged.extend([T_CS!("\\lx@amsthm@tag"), T_BEGIN!()]);
  tagged.extend_from_slice(&text[start..end]);
  tagged.push(T_END!());
  tagged.extend_from_slice(&text[end..]);
  let command = T_CS!("\\lx@amsthm@tagged@head");
  let options = ExpandableOptions {
    nopack_parameters: true,
    ..ExpandableOptions::default()
  };
  let written = ExpansionBody::Tokens(Tokens::new(tagged));
  install_definition(
    Expandable::new(
      command,
      definition.get_parameters().cloned(),
      Some(written),
      Some(options),
    )?,
    None,
  );
  Ok(Tokens!(command))
}

/// amsthm.sty:130-150 `\@thm`, over the kernel's, which a counter's name as first argument still calls.
pub fn define_amsthm_thm() -> Result<()> {
  define_raw_theorem_support()?;
  // (the second argument of `dispatch`: amsthm.sty:136-137, which documents patch; `styles@head`: a head the style or the
  // document writes, amsthm.sty:167-172)
  RawTeX!(
    r"\@ifundefined{lx@amsthm@thm}{\let\lx@amsthm@kernel@thm\@thm}{}%
\def\lx@amsthm@thm#1{\lx@amsthm@thm@dispatch{#1}{\thm@notefont{\fontseries\mddefault\upshape}\thm@headpunct{.}}}\let\@thm\lx@amsthm@thm
\def\lx@ams@class@headfont{\bfseries}\def\thm@swap{N}\def\lx@amsthm@head@parts#1#2#3{\let\thmname\@iden\let\thmnumber\@iden\let\thmnote\@iden
\@ifempty{#1}{\let\thmname\@gobble}{}\@ifempty{#2}{\let\thmnumber\@gobble}{}\@ifempty{#3}{\let\thmnote\@gobble}{}}%
\def\lx@amsthm@styles@head#1#2#3#4{\lx@amsthm@head@parts{#2}{#3}{#4}\lx@amsthm@tagged{#1}{#2}{#3}{#4}}%
\def\lx@amsthm@thm@defaults{\let\thmheadnl\relax\thm@headformatter{}\thm@headstyling{\lx@makerunin}\thm@space@setup}%
\def\lx@amsthm@thm@setup{\ifhmode\unskip\unskip\par\fi\normalfont\let\thm@swap\@gobble
\let\lx@amsthm@thmhead\thmhead\let\lx@amsthm@swappedhead\swappedhead\lx@amsthm@thm@defaults}"
  );
  DefMacro!("\\lx@amsthm@thm@dispatch{}{}", sub[(style, defaults)] {
    if names_a_counter(&style) {
      return Ok(Invocation!(T_CS!("\\lx@amsthm@kernel@thm"), vec![style]));
    }
    if style.unlist_ref().as_slice() == [T_CS!("\\lx@amsthm@thm@defaults")] {
      let mut set = style.unlist();
      set.extend(defaults.unlist());
      return Ok(Tokens::new(set));
    }
    let mut call = vec![T_CS!("\\lx@amsthm@thm@setup")];
    call.extend(defaults.unlist());
    call.push(T_CS!("\\lx@amsthm@thm@runs@style"));
    call.extend(style.unlist());
    call.push(T_CS!("\\lx@amsthm@thm@begin"));
    Ok(Tokens::new(call))
  });
  // (run by latex_constructs `in_theorem_style`)
  DefPrimitive!("\\lx@amsthm@begin@style", {
    begin_theorem_style()?;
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
    unread(begin_raw_theorem("", &reference, starred, counter, title, Tokens!())?);
  });
  // A class or package file's copy of the text (amsart.cls:1511) defines the same command (`:locked@files`, state.rs
  // `copies_locked_interface`: by its `\let\thm@swap\@gobble`); a `\@thm` of its own goes through.
  AssignValue!("\\@thm:locked@files" => true, Some(Scope::Global));
  AssignValue!("\\@thm:locked@copies" => Stored::Token(T_CS!("\\lx@amsthm@thm")), Some(Scope::Global));
  AssignValue!("\\@thm:locked@calls" => Stored::Token(T_CS!("\\thm@swap")), Some(Scope::Global));
  Ok(())
}

/// ntheorem.sty:870-905 `\@thm{<type>}{<counter>}{<title>}` and its `\@endtheorem` (:145-161): the first argument is a
/// name, never printed, whose symbol is the end mark.
pub fn define_ntheorem_thm() -> Result<()> {
  define_raw_theorem_support()?;
  RawTeX!(
    r"\let\lx@amsthm@begin@style\relax\def\lx@ntheorem@thm#1#2#3{\lx@ntheorem@thm@begin{#1}{#2}{#3}}\let\@thm\lx@ntheorem@thm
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
  for (style, headfont) in [("definition", "\\bfseries"), ("remark", "\\itshape")] {
    DefMacro!(
      T_CS!(s!("\\th@{style}")),
      None,
      Some(ExpansionBody::Closure(Rc::new(move |_args| {
        set_tokens("\\thm@headfont", Tokens!(T_CS!(headfont)))?;
        set_tokens("\\thm@bodyfont", Tokens!(T_CS!("\\normalfont")))?;
        set_tokens("\\thm@headpunct", Tokens!(T_OTHER!(".")))?;
        set_tokens("\\thm@headstyling", Tokens!(T_CS!("\\lx@makerunin")))?;
        set_tokens("\\thm@numbering", Tokens!(T_CS!("\\arabic")))?;
        assign_value("thm@swap", false, None);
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
