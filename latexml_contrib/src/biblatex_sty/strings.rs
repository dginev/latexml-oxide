//! biblatex's localisation strings: a language's bank (its `.lbx` file and the document's `\DefineBibliographyStrings`), the commands
//! that print from it (`\bibstring` and its family, `\ifbibstring`), and the entry fields biblatex.def prints through them.
use std::rc::Rc;

use latexml_engine::base_utilities::split_tokens;

use super::*;

/// Which of a string's two lengths prints: what the option `abbreviate` says, or the long or the short one (biblatex.sty:5052-5128).
#[derive(Clone, Copy)]
enum Length {
  Option,
  Long,
  Short,
}

/// Defines the string commands, before the styles are read.
pub(super) fn load() -> Result<()> {
  DefPrimitive!("\\DefineBibliographyStrings{}{}", sub[(language, strings)] {
    define(do_expand(language)?.to_string().trim(), strings);
  });
  // `\bibstring[<wrapper>]{<key>}`, `\biblstring`, `\bibsstring`, `\bibcpstring`, …: by the string's case and its length.
  // (biblatex capitalises `\bibstring` where a sentence begins; the punctuation tracker that tells is not modelled.)
  for (case, change) in [
    ("", None),
    ("ncp", None),
    ("x", None),
    ("cp", Some("\\MakeCapital")),
    ("lc", Some("\\MakeLowercase")),
    ("uc", Some("\\MakeUppercase")),
  ] {
    for (letter, length) in [
      ("", Length::Option),
      ("l", Length::Long),
      ("s", Length::Short),
    ] {
      let (cs, params) = parse_prototype(&s!("\\bib{case}{letter}string[]{{}}"), true)?;
      let print = move |args: Vec<ArgWrap>| {
        let mut args = args.into_iter().map(ArgWrap::owned_tokens);
        let wrapper = args.next().flatten();
        let key = args.next().flatten().unwrap_or_default().to_string();
        let key = key.trim().to_lowercase();
        let string = localized_string(&language()?, &key, length)
          .unwrap_or_else(|| Tokens::new(Explode!(english(&key).unwrap_or(&key))));
        let string = match change {
          Some(change) => applied(vec![T_CS!(change)], string),
          None => string,
        };
        Ok(match wrapper {
          Some(wrapper) => applied(wrapper.unlist(), string),
          None => string,
        })
      };
      def_macro(cs, params, ExpansionBody::Closure(Rc::new(print)), None)?;
    }
  }
  DefMacro!("\\ifbibstring{}{}{}", sub[(key, yes, no)] {
    Ok(if is_string(key.to_string().trim())? { yes } else { no })
  });
  Ok(())
}

/// `\DefineBibliographyStrings{<language>}{<strings>}`, a style's or the document's.
pub(super) fn define(language: &str, strings: Tokens) {
  record_strings(&s!("blx@doc@{language}"), strings, false);
}

/// The list of strings that the text of a file holds (a comment line, removed, is no empty line).
pub(super) fn read(text: &str) -> Tokens {
  let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
  mouth::tokenize_internal(TeXString::assembled(lines.join("\n")))
}

/// The fields whose default format prints a string (biblatex.def:578-589 `pubstate`, `type`, `version`; :641-653 `language`), on both of
/// biblatex's routes; and the types biber gives an alias entry (biblatex manual §2.1.2), whose names are strings too.
pub(super) fn entry_fields() -> Result<()> {
  RawTeX!(
    r"\def\bib@field@default@type#1{\bib@@field{ltx:bib-type}{\ifbibstring{#1}{\bibcpstring{#1}}{#1}}}
\def\bib@field@default@pubstate#1{\bib@@field{ltx:bib-status}{\ifbibstring{#1}{\bibstring{#1}}{#1}}}
\def\bib@field@default@version#1{\bib@@field{ltx:bib-part}[role=version]{\bibcpstring{version}~#1}}
\def\bib@entry@mastersthesis@complete{\bib@addtype{mathesis}}
\def\bib@entry@phdthesis@complete{\bib@addtype{phdthesis}}
\def\bib@entry@techreport@complete{\bib@addtype{techreport}}"
  );
  // The document's own language is not printed (biblatex.sty:7041-7061 `\blx@clearlang`).
  DefMacro!("\\bib@field@default@language{}", sub[(value)] {
    let languages = split_tokens(value, vec![Tokens::new(ExplodeText!(" and ")).into()]);
    if let [only] = languages.as_slice()
      && option("clearlang").is_none_or(|clear| clear != "false")
      && is_redundant(only.to_string().trim())?
    {
      return Ok(Tokens!());
    }
    let mut printed = Vec::with_capacity(languages.len());
    for item in languages {
      let name = item.to_string();
      let name = name.trim();
      let mut key = None;
      for candidate in [name.to_string(), s!("lang{name}")] {
        if key.is_none() && is_string(&candidate)? {
          key = Some(candidate);
        }
      }
      match key {
        Some(key) => printed.push(bibstring(&key)),
        None => printed.push(item),
      }
    }
    let field = applied(vec![T_CS!("\\bib@@field")], Tokens::new(Explode!("ltx:bib-language")));
    Ok(applied(field.unlist(), as_list(printed)?))
  });
  // The names a citation prints, where biber found them (`biber::Listed`).
  DefMacro!("\\bib@field@default@labelname{}", sub[(names)] {
    let names = as_characters(names);
    let names = split_tokens(names, vec![Tokens::new(ExplodeText!(" and ")).into()]);
    let field = TokenizeInternal!(r"\bib@@field{ltx:bib-data}[role=labelname]");
    Ok(applied(field.unlist(), as_list(names)?))
  });
  DefConstructor!("\\biblatex@andothers{}", "<ltx:text class='ltx_bib_etal'>#1</ltx:text>", mode => "text");
  Ok(())
}

/// Each letter a letter: under kotexutf an active `ã` would take the two after it for the rest of a Hangul syllable
/// (2512.18230).
pub(super) fn as_characters(text: Tokens) -> Tokens {
  let is_letter = |token: &Token| token.with_str(|text| !text.is_ascii());
  let character = |mut token: Token| {
    if token.get_catcode() == Catcode::ACTIVE && is_letter(&token) {
      token.code = Catcode::OTHER;
    }
    token
  };
  Tokens::new(text.unlist().into_iter().map(character).collect())
}

/// `\bibstring{<key>}`.
fn bibstring(key: &str) -> Tokens {
  applied(vec![T_CS!("\\bibstring")], Tokens::new(Explode!(key)))
}

/// The items as biblatex prints a list, in the document's language: "a, b, and c", "a, b, et al." where the last is
/// `others` (biblatex.def:84-97, :1139-1171 `name:delim`, `name:andothers`; :757-775 for a list of texts).
fn as_list(mut items: Vec<Tokens>) -> Result<Tokens> {
  let last = items.pop().unwrap_or_default();
  let serial = items.len() > 1 && has_serial_comma(&language()?);
  let mut printed: Vec<Token> = Vec::new();
  for item in items {
    if !printed.is_empty() {
      printed.extend([T_OTHER!(","), T_SPACE!()]);
    }
    printed.extend(item.unlist());
  }
  if printed.is_empty() {
    return Ok(last);
  }
  printed.extend(serial.then_some(T_OTHER!(",")));
  printed.push(T_SPACE!());
  if last.to_string().trim() == "others" {
    let others = applied(vec![T_CS!("\\biblatex@andothers")], bibstring("andothers"));
    printed.extend(others.unlist());
  } else {
    printed.extend(bibstring("and").unlist());
    printed.push(T_SPACE!());
    printed.extend(last.unlist());
  }
  Ok(Tokens::new(printed))
}

/// Does the language print `\finalandcomma`? None does by default (biblatex.sty:6660); its extras or those it inherits
/// say (english.lbx:11, british.lbx:8).
fn has_serial_comma(language: &str) -> bool {
  let own = |language: String| lookup_value(&s!("blx@lbx@{language}@serialcomma"));
  inherited(language, "extras").find_map(own) == Some(Stored::Bool(true))
}

/// `<command>{<argument>}`.
pub(super) fn applied(mut command: Vec<Token>, argument: Tokens) -> Tokens {
  command.push(T_BEGIN!());
  command.extend(argument.unlist());
  command.push(T_END!());
  Tokens::new(command)
}

/// The value of a package option, the last one given.
fn option(name: &str) -> Option<String> {
  let options = lookup_vecdeque("opt@biblatex.sty")?;
  (options.iter().rev())
    .filter_map(|option| blx_opt_kv(&option.to_string()))
    .find_map(|(key, value)| (key == name).then_some(value))
}

/// The language whose strings are printed (biblatex.sty:15383-15452): babel's or polyglossia's, which a `language` option
/// replaces only where `autolang` switches to it; without them the option's, else english.
fn language() -> Result<String> {
  let babel =
    (package_loaded("babel") || package_loaded("polyglossia")) && is_defined("\\languagename");
  let switches = || option("autolang").is_some_and(|how| how == "other" || how == "langname");
  if let Some(named) = option("language").filter(|name| !name.starts_with("auto"))
    && (!babel || switches())
  {
    return Ok(named);
  }
  if babel {
    let name = do_expand(T_CS!("\\languagename"))?.to_string();
    return Ok(name.trim().to_string());
  }
  Ok("english".to_string())
}

/// The languages whose banks hold a string of `language`, in order: itself and those it inherits from.
fn banks(language: &str) -> impl Iterator<Item = String> { inherited(language, "inherit") }

/// `language` and those it takes its strings (`inherit`, also a key of the strings: ngerman.lbx:7) or its `extras` from:
/// australian.lbx:26 and :4 name two.
/// Each one's file is read when it is first asked for.
fn inherited(language: &str, what: &'static str) -> impl Iterator<Item = String> {
  std::iter::successors(Some(language.to_string()), move |language| {
    read_localisation_file(language);
    lookup_tokens(&s!("blx@lbx@{language}@{what}")).map(|parent| parent.to_string())
  })
  .take(8)
}

/// `<language>.lbx`: its strings, the language it inherits from, and the names of languages it makes redundant.
fn read_localisation_file(language: &str) {
  let lbx = s!("blx@lbx@{language}");
  if lookup_value(&lbx).is_some() {
    return;
  }
  assign_value(&lbx, true, Some(Scope::Global));
  let Some(text) = blx_style_file_text(language, "lbx") else {
    // (it prints english strings)
    assign_value(&s!("{lbx}@serialcomma"), true, Some(Scope::Global));
    return;
  };
  if let Some((_, comma)) = text.split_once(r"\finalandcomma") {
    let comma = comma.starts_with(r"{\addcomma}");
    assign_value(&s!("{lbx}@serialcomma"), comma, Some(Scope::Global));
  }
  for call in toplevel_calls(&text, &[
    "InheritBibliographyExtras",
    "InheritBibliographyStrings",
    "DeclareBibliographyStrings",
    "DeclareRedundantLanguages",
  ]) {
    let argument = call.group(0);
    match call.name.as_str() {
      "InheritBibliographyExtras" | "InheritBibliographyStrings" => {
        let what = if call.name.ends_with("Extras") {
          "extras"
        } else {
          "inherit"
        };
        let parent = Tokens::new(Explode!(argument.trim()));
        assign_value(&s!("{lbx}@{what}"), parent, Some(Scope::Global));
      },
      "DeclareRedundantLanguages" => {
        for name in argument.split(',') {
          let value = Stored::from(call.group(1).to_string());
          assign_value(&s!("blx@rlm@{}", name.trim()), value, Some(Scope::Global));
        }
      },
      _ => record_strings(&lbx, read(argument), true),
    }
  }
}

/// The string `key` of `language`: the style's or the document's (`\DefineBibliographyStrings`), else the localisation file's, in the language or in
/// one it inherits from.
fn localized_string(language: &str, key: &str, length: Length) -> Option<Tokens> {
  let long = match length {
    Length::Option => lookup_bool("biblatex_unabbreviated"),
    Length::Long => true,
    Length::Short => false,
  };
  let long = if long { "long@" } else { "" };
  banks(language).find_map(|language| {
    lookup_tokens(&s!("blx@doc@{language}@{key}"))
      .or_else(|| lookup_tokens(&s!("blx@lbx@{language}@{long}{key}")))
  })
}

/// `\ifbibstring`: does the printed language have the string `key`?
fn is_string(key: &str) -> Result<bool> {
  let known = localized_string(&language()?, key, Length::Option).is_some();
  Ok(known || english(key).is_some())
}

/// Is the entry language `name` the one the document is printed in (biblatex.sty:7029-7061 `\DeclareRedundantLanguages`)?
fn is_redundant(name: &str) -> Result<bool> {
  let language = language()?;
  banks(&language).for_each(drop);
  let redundant = lookup_string(&s!("blx@rlm@{}", name.strip_prefix("lang").unwrap_or(name)));
  Ok(redundant.split(',').any(|under| under.trim() == language))
}

/// english.lbx:365-455's short strings, where TeX Live has no localisation file to read.
fn english(key: &str) -> Option<&'static str> {
  Some(match key {
    "page" => "p.",
    "pages" => "pp.",
    "sequens" => "sq.",
    "sequentes" => "sqq.",
    "and" => "and",
    "andothers" => "et al.",
    "andmore" => "et al.",
    "editor" => "ed.",
    "editors" => "eds.",
    "byeditor" => "ed. by",
    "translator" => "trans.",
    "translators" => "trans.",
    "bytranslator" => "trans. by",
    "volume" => "vol.",
    "volumes" => "vols.",
    "number" => "no.",
    "edition" => "ed.",
    "chapter" => "chap.",
    "section" => "\u{a7}",
    "paragraph" => "par.",
    "column" => "col.",
    "columns" => "cols.",
    "line" => "l.",
    "lines" => "ll.",
    "verse" => "v.",
    "verses" => "vv.",
    "in" => "in",
    "idem" => "idem",
    "ibidem" => "ibid.",
    "opcit" => "op. cit.",
    "loccit" => "loc. cit.",
    "seenote" => "see n.",
    "quotedin" => "qtd. in",
    "citedas" => "henceforth cited as",
    "nodate" => "n.d.",
    "urlseen" => "visited on",
    "version" => "version",
    "phdthesis" => "PhD thesis",
    "mathesis" => "MA thesis",
    "techreport" => "tech. rep.",
    "inpreparation" => "in preparation",
    "submitted" => "submitted",
    "forthcoming" => "forthcoming",
    "inpress" => "in press",
    "prepublished" => "pre-published",
    _ => return None,
  })
}

/// Stores `<key> = {<string>}, …` under `<bank>@<key>`; a localisation file's string is `{<long>}{<short>}`
/// (biblatex.sty:5723-5727), the long one stored under `<bank>@long@<key>`.
fn record_strings(bank: &str, strings: Tokens, long_and_short: bool) {
  let store = |key: &str, string: Vec<Token>| {
    assign_value(
      &s!("{bank}@{key}"),
      Tokens::new(string),
      Some(Scope::Global),
    );
  };
  for string in split_tokens(strings, vec![T_OTHER!(",").into()]) {
    let mut key = string.unlist();
    let Some(at) = key.iter().position(|t| *t == T_OTHER!("=")) else {
      continue;
    };
    let value = ungrouped(key.split_off(at).split_off(1));
    let key = Tokens::new(key).to_string();
    let key = key.trim();
    match long_and_short.then(|| two_groups(&value)).flatten() {
      Some((long, short)) => {
        store(&s!("long@{key}"), long);
        store(key, short);
      },
      None => store(key, value),
    }
  }
}

/// `tokens` without the spaces around them and the braces around the whole of them.
fn ungrouped(tokens: Vec<Token>) -> Vec<Token> {
  let space = |t: &Token| t.get_catcode() == Catcode::SPACE;
  let start = tokens.iter().take_while(|t| space(t)).count();
  let end = tokens.len()
    - tokens[start..]
      .iter()
      .rev()
      .take_while(|t| space(t))
      .count();
  let inner = &tokens[start..end];
  match group_end(inner) {
    Some(close) if close + 1 == inner.len() => inner[1..close].to_vec(),
    _ => inner.to_vec(),
  }
}

/// The index of the brace that closes the group `tokens` begins with.
fn group_end(tokens: &[Token]) -> Option<usize> {
  let mut depth = 0;
  for (i, t) in tokens.iter().enumerate() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ => {},
    }
    if depth == 0 {
      return (i > 0).then_some(i);
    }
  }
  None
}

/// The two groups of `{<long>}{<short>}`.
fn two_groups(tokens: &[Token]) -> Option<(Vec<Token>, Vec<Token>)> {
  let (long, short) = tokens.split_at(group_end(tokens)? + 1);
  let end = group_end(short)?;
  Some((long[1..long.len() - 1].to_vec(), short[1..end].to_vec()))
}
