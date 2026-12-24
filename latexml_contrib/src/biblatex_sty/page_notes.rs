//! A citation's postnote is printed by its field format, `\DeclareFieldFormat{postnote}` — by default "p." or "pp."
//! before page numbers (biblatex.def:482 `\mkpageprefix`) — as biblatex's own definitions do it, read from the
//! installed biblatex.sty; and the localisation strings (`\bibstring`) that prefix is made of.
use latexml_core::binding::own_file::tree_text;
use latexml_engine::base_utilities::split_tokens;

use super::*;

/// What prints a page note in biblatex.sty, read from the installed file: each region from the line that begins with the first string up to
/// the line that begins with the second (TeX Live 2022-2026 have them all). `\ifinteger`; `\ifnumeral` and `\mkpageprefix`; the range
/// macros; `\DeclareFieldFormat`; `\DeclareFieldAlias`, with `\blx@getformat`, which a style may call (jura2.cbx:198).
const REGIONS: [(&str, &str); 7] = [
  (
    r"\protected\long\def\blx@imc@ifinteger#1{",
    r"\protected\def\blx@defcomputableequivalent",
  ),
  (
    r"\protected\def\blx@imc@ifnumeral{",
    r"\newrobustcmd*{\blx@imc@mkpagetotal}",
  ),
  (r"\newcounter{mincomprange}", r"\newcommand*{\ppspace}"),
  (
    r"\newrobustcmd*{\DeclareFieldFormat}",
    r"\newrobustcmd*{\DeclareIndexFieldFormat}",
  ),
  (r"\def\blx@defformat#1", r"\long\def\blx@defnameformat"),
  (r"\def\blx@defalias#1", r"\newrobustcmd*{\savefieldformat}"),
  (
    r"\newrobustcmd*{\DeclareFieldAlias}",
    r"\newrobustcmd*{\DeclareIndexFieldAlias}",
  ),
];

/// The [`REGIONS`] of TeX Live's biblatex.sty, never a paper's own copy (12 of 23 shipped ones, all before 3.17, lack a region).
fn own_definitions() -> Option<String> {
  let text = tree_text("biblatex/biblatex.sty")?;
  let mut lines = text.lines();
  let mut regions = String::new();
  for (first, end) in REGIONS {
    let mut line = lines.find(|line| line.starts_with(first))?;
    while !line.starts_with(end) {
      regions.push_str(line);
      regions.push('\n');
      line = lines.next()?;
    }
  }
  Some(regions)
}

/// Defines the formats and range macros, `\DefineBibliographyStrings` and `\bibstring`, before the styles are read, which declare their
/// own; once, though the binding may load twice (biblatex-chicago, then `\usepackage{biblatex}`).
pub(super) fn load() -> Result<()> {
  if lookup_bool("blx@page@notes") {
    return Ok(());
  }
  assign_value("blx@page@notes", true, Some(Scope::Global));
  // `\printfield{postnote}` (biblatex.def:2708), and `\pnfmt` (biblatex.sty:4369). A citation begins with `\blx@blxinit`,
  // where a style installs its own tests (biblatex-sbl.def 2.0:17-29 `\ifpaginationequalstr`); biblatex itself sets its public names
  // there from `\blx@imc@…` (biblatex.sty:1139), which a style may have patched by then (biblatex-sbl.def 2.0:1268 `\mkpageprefix`).
  RawTeX!(
    r"\protected\long\def\lx@blx@printnote#1#2{\ifcsundef{abx@ffd@*@#1}{#2}{\begingroup\lx@blx@page@macros\blx@blxinit\csuse{abx@ffd@*@#1}{#2}\endgroup}}
\let\lx@blx@page@macros\relax
\protected\def\pnfmt{\lx@blx@printnote{postnote}}
\protected\def\ppspace{\unskip\nobreakspace}\let\sqspace\ppspace
\protected\def\bibrangedash{\textendash}\protected\def\bibrangessep{,\space}
\providetoggle{blx@pagecomp}\providetoggle{blx@pagesq}\providetoggle{blx@allpagesq}\providetoggle{blx@twopagesq}"
  );
  if let Some(definitions) = own_definitions() {
    // (biblatex.sty:122: `&` ends a macro's argument there, and is no alignment tab. A format for one entry type is not modelled, so
    // a `*` has none to reset. `\mkautorange` is of 2025: before, biblatex.def:482 names `\mknormrange`.)
    raw_tex(&s!(
      r"\edef\lx@blx@restore{{\catcode`\noexpand\&=\the\catcode`\&\relax}}\catcode`\&=3
{definitions}\lx@blx@restore
\def\lx@blx@page@macros{{\let\ifinteger\blx@imc@ifinteger\let\ifnumeral\blx@imc@ifnumeral
\let\ifnumerals\blx@imc@ifnumerals\let\ifpages\blx@imc@ifpages\let\mkpageprefix\blx@imc@mkpageprefix}}%
\lx@blx@page@macros
\def\blx@imc@thefield#1{{\csuse{{abx@field@#1}}}}%
\let\blx@resetformat\@gobbletwo
\providecommand*\mkautorange{{\mknormrange}}
\DeclareFieldFormat{{postnote}}{{\mkpageprefix[pagination][\mkautorange]{{#1}}}}
\DeclareFieldAlias{{multipostnote}}{{postnote}}
\let\lx@blx@DeclareFieldFormat\DeclareFieldFormat"
    ))?;
    // (the body also goes to the hook that looks for an `\addtocategory`, as every declaration's: `def_discarded_hook`)
    DefMacro!(
      "\\DeclareFieldFormat OptionalMatch:* []{}{}",
      r"\biblatex@discarded@hook{#4}\ifx\relax#2\relax\lx@blx@DeclareFieldFormat{#3}{#4}\else\lx@blx@DeclareFieldFormat[#2]{#3}{#4}\fi"
    );
  } else {
    Info!(
      "missing_file",
      "biblatex.sty",
      "no biblatex.sty of a known form in the TeX tree: page notes are printed as written"
    );
    without_own_definitions()?;
  }
  // `\renewbibmacro{postnote}` whose body prints by a format of its own (mla.cbx:285-290 `\printfield[ibidpostnote]{postnote}`).
  DefPrimitive!("\\lx@blx@note@macro{}{}", sub[(name, body)] {
    let (name, body) = (name.to_string(), body.to_string());
    if let Some((_, call)) = body.split_once("\\printfield[")
      && let Some((format, field)) = call.split_once(']')
      && field.starts_with(&s!("{{{name}}}"))
    {
      assign_value(&s!("blx@note@format@{name}"), Stored::from(format.to_string()), Some(Scope::Global));
    }
  });
  DefPrimitive!("\\DefineBibliographyStrings{}{}", sub[(language, strings)] {
    record_strings(&s!("blx@doc@{}", do_expand(language)?.to_string().trim()), strings, false);
  });
  DefMacro!("\\bibstring[]{}", sub[(wrapper, key)] {
    let key = key.to_string();
    let key = key.trim();
    let string = localized_string(&language()?, key);
    let string = string.unwrap_or_else(|| Tokens::new(Explode!(english(key))));
    let Some(wrapper) = wrapper else { return Ok(string) };
    let mut out = wrapper.unlist();
    out.push(T_BEGIN!());
    out.extend(string.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  Ok(())
}

/// The names of the [`REGIONS`] where there is no biblatex.sty to read: a declaration does nothing, a range or note is its text, a test is
/// false.
fn without_own_definitions() -> Result<()> {
  def_discarded_hook("\\DeclareFieldFormat OptionalMatch:* []{}{}")?;
  def_macro_noop("\\DeclareFieldAlias[]{}[]{}")?;
  for declaration in ["NumChars", "RangeChars", "RangeCommands", "PageCommands"] {
    def_macro_noop(&s!("\\Declare{declaration} OptionalMatch:* {{}}"))?;
  }
  for setup in ["Num", "Nums", "Pages"] {
    def_macro_noop(&s!("\\{setup}CheckSetup{{}}"))?;
  }
  RawTeX!(
    r"\def\do#1{\@namedef{#1}{\@ifstar{\lx@blx@range}{\lx@blx@range}}}%
\docsvlist{mkpageprefix,mknormrange,mkcomprange,mkseqrange,mkautorange,mkfirstpage}%
\newcommand\lx@blx@range[1][]{\lx@blx@range@i}\newcommand\lx@blx@range@i[2][]{#2}%
\def\do#1{\long\@namedef{#1}##1##2##3{##3}}\docsvlist{ifinteger,ifnumeral,ifnumerals,ifpages}"
  );
  Ok(())
}

/// `note` printed by the field format `format` when it is typeset (biblatex.def:2704-2722 `\printfield{postnote}`). A note of spaces is
/// none (2210.12082's `\citep[e.g.][ ]{x}`), a `~` is one.
pub(super) fn formatted(format: &str, note: Option<Tokens>) -> Option<Tokens> {
  let note = note.filter(|note| {
    note
      .unlist_ref()
      .iter()
      .any(|t| t.get_catcode() != Catcode::SPACE)
  })?;
  let own = lookup_string(&s!("blx@note@format@{format}"));
  let format = if own.is_empty() { format } else { &own };
  let mut out = vec![T_CS!("\\lx@blx@printnote"), T_BEGIN!()];
  out.extend(Explode!(format));
  out.extend([T_END!(), T_BEGIN!()]);
  out.extend(note.unlist());
  out.push(T_END!());
  Some(Tokens::new(out))
}

/// The language whose strings are printed (biblatex.sty:15383-15452): babel's or polyglossia's, which a `language` option
/// replaces only where `autolang` switches to it; without them the option's, else english.
fn language() -> Result<String> {
  let option = |name: &str| {
    lookup_vecdeque("opt@biblatex.sty").and_then(|opts| {
      (opts.iter().rev())
        .filter_map(|opt| blx_opt_kv(&opt.to_string()))
        .find_map(|(key, value)| (key == name).then_some(value))
    })
  };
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

/// The string `key` of `language`: the document's (`\DefineBibliographyStrings`), the localisation file's
/// (`<language>.lbx`), then those of the language it inherits from (ngerman.lbx:7 `inherit`, american.lbx:6
/// `\InheritBibliographyStrings`).
fn localized_string(language: &str, key: &str) -> Option<Tokens> {
  let mut language = language.to_string();
  for _ in 0..8 {
    let (doc, lbx) = (s!("blx@doc@{language}"), s!("blx@lbx@{language}"));
    if lookup_value(&lbx).is_none() {
      assign_value(&lbx, true, Some(Scope::Global));
      if let Some(text) = blx_style_file_text(&language, "lbx") {
        for (call, _, strings, _) in toplevel_calls(&text, &[
          "InheritBibliographyStrings",
          "DeclareBibliographyStrings",
        ]) {
          if call == "InheritBibliographyStrings" {
            let parent = Tokens::new(Explode!(strings.trim()));
            assign_value(&s!("{lbx}@inherit"), parent, Some(Scope::Global));
            continue;
          }
          // (a comment line, removed, is no empty line)
          let lines: Vec<&str> = strings.lines().filter(|l| !l.trim().is_empty()).collect();
          let strings = mouth::tokenize_internal(TeXString::assembled(lines.join("\n")));
          record_strings(&lbx, strings, true);
        }
      }
    }
    let of_file = if lookup_bool("biblatex_unabbreviated") {
      s!("{lbx}@long@{key}")
    } else {
      s!("{lbx}@{key}")
    };
    if let Some(string) = lookup_tokens(&s!("{doc}@{key}")).or_else(|| lookup_tokens(&of_file)) {
      return Some(string);
    }
    language = lookup_tokens(&s!("{lbx}@inherit"))?.to_string();
  }
  None
}

/// english.lbx:365-455's short strings, where TeX Live has no localisation file to read; an unknown key stays the key.
fn english(key: &str) -> &str {
  match key {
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
    other => other,
  }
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
