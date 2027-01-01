//! The `"` shorthands of babel's German (babel-german germanb.ldf, ngermanb.ldf) and of german.sty and ngerman.sty, declared
//! in babel's own tables, for the bindings that replace those files (german_sty.rs, ngerman_sty.rs).
use crate::prelude::*;

/// The shorthands all four files declare (ngermanb.ldf:208-245, germanb.ldf:186-245, ngerman.sty:425-458,
/// german.sty:409-441): what follows the `"`, and what it prints. The files' `\bbl@allowhyphens`, `\-`, `\hskip\z@skip` and
/// `\discretionary` only say where a line may break; here they would be read in a formula's source (`\mbox{f"ur}`, 1608.00933).
const SHORTHANDS: &[(&str, &str)] = &[
  ("a", r#"\textormath{\"{a}}{\ddot a}"#),
  ("o", r#"\textormath{\"{o}}{\ddot o}"#),
  ("u", r#"\textormath{\"{u}}{\ddot u}"#),
  ("A", r#"\textormath{\"{A}}{\ddot A}"#),
  ("O", r#"\textormath{\"{O}}{\ddot O}"#),
  ("U", r#"\textormath{\"{U}}{\ddot U}"#),
  ("e", r#"\textormath{\"{e}}{\ddot e}"#),
  ("E", r#"\textormath{\"{E}}{\ddot E}"#),
  ("i", r#"\textormath{\"{i}}{\ddot\imath}"#),
  ("I", r#"\textormath{\"{I}}{\ddot I}"#),
  ("s", r"\bbl@ss"),
  ("S", r"\bbl@SS"),
  ("z", r"\bbl@sz"),
  ("Z", r"\bbl@SZ"),
  ("`", r"\glqq"),
  ("'", r"\grqq"),
  ("<", r"\flqq"),
  (">", r"\frqq"),
  ("-", ""),
  ("|", ""),
  ("\"", ""),
  ("~", "-"),
  ("=", "-"),
];
/// The consonants whose hyphenation the old orthography changes: not in ngermanb.ldf. `"l` is `l` (germanb.ldf:204-229,
/// german.sty:442-468), in ngerman.sty (:459-474) the `ll` of the new spelling, `"c` a `c`.
const OLD_CONSONANTS: &str = "cCfFlLmMnNpPrRtT";
/// In the `.ldf` files alone (ngermanb.ldf:246-256, germanb.ldf:241-244): the slash and the gender marks.
const LDF_SHORTHANDS: &[(&str, &str)] = &[
  ("/", r"\textormath{/}{}"),
  (":", ":"),
  ("*", "*"),
  ("_", r"\_"),
  ("x", r"\mkgender"),
];

/// Declares the shorthands of `language`'s `.ldf` or `.sty`, and no others, in babel's group `group`
/// (`\declare@shorthand{group}{"a}{…}`).
fn declare_shorthands(group: &str, language: &str, sty: bool) -> Result<()> {
  let mut declarations = String::new();
  let mut declare = |after: &str, text: Option<&str>| {
    declarations.push_str(&match text {
      Some(text) => s!("\\declare@shorthand{{{group}}}{{\"{after}}}{{{text}}}%\n"),
      None => s!(
        "\\expandafter\\let\\csname {group}@sh@\\string\"@\\string {after}@\\endcsname\\@undefined\n"
      ),
    });
  };
  for (after, text) in SHORTHANDS {
    declare(after, Some(text));
  }
  let new_orthography = language == "ngerman";
  if sty || !new_orthography {
    for consonant in OLD_CONSONANTS.chars() {
      let letter = consonant.to_string();
      if new_orthography && !consonant.eq_ignore_ascii_case(&'c') {
        declare(
          &letter,
          Some(&s!(r"\textormath{{{letter}{letter}}}{{{letter}}}")),
        );
      } else {
        declare(&letter, Some(&letter));
      }
    }
  }
  for (after, text) in LDF_SHORTHANDS {
    if sty {
      // (declared by the `.ldf` that babel, loaded first, has read)
      declare(after, None);
    } else if new_orthography {
      declare(after, Some(&text.replace("mkgender", "mkngender")));
    } else {
      declare(after, Some(text));
    }
  }
  RawTeX!(&declarations);
  Ok(())
}

/// The Austrian and Swiss varieties of `language` (ngermanb.ldf:47-65, :94-120): number, captions and date. Without the
/// date babel takes the variety from its own locale file and puts empty hooks over its `\extras…`.
fn define_variety(variety: &str, language: &str) -> Result<()> {
  let january = if variety.ends_with("austrian") {
    s!(r#"\ifnum1=\month J\"anner\else\month@{language}\fi"#)
  } else {
    s!(r"\month@{language}")
  };
  RawTeX!(&s!(
    r#"\@ifundefined{{l@{variety}}}{{\expandafter\let\csname l@{variety}\expandafter\endcsname\csname l@{language}\endcsname}}{{}}%
\@namedef{{captions{variety}}}{{\@nameuse{{captions{language}}}\def\enclname{{Beilage(n)}}}}%
\@namedef{{date{variety}}}{{\def\today{{\number\day.~{january}\space\number\year}}}}"#
  ));
  Ok(())
}

/// What ngermanb.ldf:122-256 (germanb.ldf alike) does with `"` for `language` (`german` or `ngerman`): initiates it
/// (`\active@char"`: a later `\useshorthands*{"}` leaves the category alone, 2308.08572; an active `"` always has a
/// meaning, 1006.0641), switches it on and off with the language, and declares its shorthands. The `"` of german.sty and
/// ngerman.sty is active in every language with their own table (1110.0423), so theirs are the system's too.
pub(crate) fn define_quote_shorthands(language: &str) -> Result<()> {
  // (babel reads the `.ldf` as its own option; else it is the `.sty`, `\input` or not)
  let sty = do_expand(Tokens!(T_CS!("\\@currname")))?.to_string() != "babel";
  // (a letter whatever the document's input encoding makes of character 223: "Straße" under applemac)
  DefMacro!("\\lx@german@ss", None, Tokens!(T_LETTER!("ß")));
  RawTeX!(
    r#"\initiate@active@char{"}
\begingroup \catcode`\"12 \def\x{\endgroup \def\dq{"}\def\@SS{\mathchar"7019 }}\x
\providecommand\texorpdfstring[2]{#1}
\providecommand\bbl@ss{\lx@german@ss}\providecommand\bbl@SS{SS}
\providecommand\bbl@sz{\lx@german@ss}\providecommand\bbl@SZ{SZ}
\providecommand\mkngender{*}\providecommand\mkgender{*}
\def\mdqon{\shorthandon{"}}\def\mdqoff{\shorthandoff{"}}"#
  );
  // (the Austrian and Swiss `.ldf` files `\input` these under their own name, each time; a binding is read once)
  // (`@` a letter, whatever it is in the document: 1210.2863)
  let asked = do_expand(TokenizeInternal!(
    r"\CurrentOption,\csname opt@babel.sty\endcsname,\@classoptionslist"
  ))?
  .to_string();
  let mut names = vec![language.to_string(), s!("{language}b")];
  for variety in [
    language.replace("german", "austrian"),
    language.replace("german", "swissgerman"),
  ] {
    if asked.split(',').any(|option| option.trim() == variety) {
      define_variety(&variety, language)?;
      names.push(variety);
    }
  }
  for name in names {
    // (german.sty is no `.ldf`: what the document added to babel's hook stays)
    if sty && is_defined_token(&T_CS!(s!("\\extras{name}"))) {
      continue;
    }
    RawTeX!(&s!(
      r#"\@namedef{{extras{name}}}{{\languageshorthands{{{language}}}\bbl@activate{{"}}}}%
\@namedef{{noextras{name}}}{{\bbl@deactivate{{"}}}}"#
    ));
  }
  declare_shorthands(language, language, sty)?;
  if sty {
    declare_shorthands("system", language, sty)?;
    // (as `\useshorthands*` does, babel.sty:1408)
    RawTeX!(
      r#"\AddBabelHook{german.sty}{afterextras}{\bbl@activate{"}}\AtBeginDocument{\bbl@activate{"}}"#
    );
  }
  Ok(())
}
