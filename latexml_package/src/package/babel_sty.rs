//! babel.sty — multilingual support
//!
//! Perl: babel.sty.ltxml (30 lines) — `InputDefinitions('babel', noltxml=>1)`.
//! Our Rust port carries a thin orchestration layer on top of the raw babel
//! load. With the @currname leakage fix in commit 56b0c35d2, babel's own
//! option pipeline (and therefore its entire language-loading / shorthand /
//! captions story) now works end-to-end. Only two small workarounds remain
//! here: pre-allocating `\l@polutonikogreek` for older TeX Live builds that
//! don't include it in the kernel dump, and setting DOCUMENT_LANGUAGE +
//! `\bbl@main@language` globally (babel's own raw-load path may resolve
//! main to a language whose .ldf happened to run last — not always the
//! user's intended last option).
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // \l@polutonikogreek: allocate if not present in kernel dump (newer TeXLive
  // includes it, older may not).
  RawTeX!(r"\expandafter\ifx\csname l@polutonikogreek\endcsname\relax\newlanguage\l@polutonikogreek\fi");

  // `activeacute` was historically an option to babel-spanish.ldf that
  // activated `'` as an active accent. Some 1995-2010 papers wrote
  // `\usepackage[<lang>,activeacute]{babel}` treating it as a language;
  // modern babel doesn't recognize it as a language and `\InputIfFileExists
  // {activeacute.ldf}` silently fails (no on-disk file in TL). Babel then
  // proceeds and `\selectlanguage{...}` errors with "haven't defined the
  // language 'activeacute' yet". We pre-register `\l@activeacute` plus the
  // empty `<lang>` hooks so `\selectlanguage` resolves silently — actual
  // active-acute-on-quote semantics are not reproduced (most affected
  // papers only set this option as a side effect of preamble copy-paste).
  RawTeX!(r"%
    \expandafter\ifx\csname l@activeacute\endcsname\relax
      \newlanguage\l@activeacute
    \fi
    \providecommand\captionsactiveacute{}%
    \providecommand\extrasactiveacute{}%
    \providecommand\noextrasactiveacute{}%
    \providecommand\dateactiveacute{}");

  // \bbl@opt@safe = \@empty inhibits some risky redefinitions in babel.
  // Mirror Perl LaTeXML/lib/LaTeXML/Package/babel.def.ltxml: `Let('\bbl@opt@safe', '\@empty')`.
  // Without this, babel.sty's option processing enters an infinite loop on
  // some redefinition paths (verified: triggers token_limit:Timeout 100M).
  RawTeX!(r"\let\bbl@opt@safe\@empty");

  // Pre-define `\bbl@main@language` as `english` so papers that load babel
  // transitively (e.g. via aastex62 → revtex4 → bibstyles → babel chain
  // without any explicit `\usepackage[<lang>]{babel}`) don't error with
  // "Token \bbl@main@language is not defined" when `\selectlanguage` or
  // `\lx@babel@activate@mainlang` later expands it. The real `\ldf@finish`
  // overrides this when a language .ldf actually runs. Witness 2301.13322
  // (aastex62 + lipsum + blindtext, no explicit babel options).
  RawTeX!(r"\providecommand\bbl@main@language{english}");

  // (the format holds babel: a paper's babel.sty is not read, the tree's is; OXIDIZED_DESIGN_DIVERGENCES #1142)
  InputDefinitions!("babel", noltxml => true, extension => Some(Cow::Borrowed("sty")),
    format_module => Some(FormatModule { marker: "\\bbl@version", tree_dir: "babel" }));

  // Sets DOCUMENT_LANGUAGE and force-sets \bbl@main@language from
  // \opt@babel.sty so babel's `\AtBeginDocument{\selectlanguage{\bbl@main
  // @language}}` picks up the user's intended main language (the last
  // option), not whichever .ldf's \ldf@finish happened to run last.
  // Everything else (captions activation, active-char shorthands, port
  // dispatching) is handled end-to-end by babel's own chain.
  DefPrimitive!("\\lx@babel@activate@mainlang", {
    let main = do_expand(T_CS!("\\bbl@main@language"))
      .map(|t| t.to_string()).unwrap_or_default();
    let opt_babel = do_expand(Tokenize!(r"\csname opt@babel.sty\endcsname"))
      .map(|t| t.to_string()).unwrap_or_default();
    // Modern babel accepts `main=<lang>` to pin the document main language
    // (driver: 2109.00402 \usepackage[main=english]{babel}). Two cases:
    //   - `main=<lang>`  → use <lang> directly (highest priority)
    //   - bare positional option (no `=`) → treat as a language candidate
    //   - `<key>=<value>` for any other key (e.g. `shorthands=off`,
    //     `provide=*`) → SKIP, it's an option not a language. Driver:
    //     2001.00747 `\usepackage[english, shorthands=off]{babel}` was
    //     selecting "off" as the language because we promoted any value-
    //     half of any key=value option.
    let main_kv = opt_babel.split(',')
      .map(str::trim)
      .find_map(|s| s.strip_prefix("main=").map(str::trim).map(str::to_string));
    // Filter: drop key=value options AND babel-language MODIFIERS (sub-options
    // recognised by a single .ldf rather than a language by themselves).
    // Modifiers we know about:
    //   `es-*` (babel-spanish: es-tabla, es-cuadro, es-noindentfirst, …)
    // Driver: 2102.11084 `\usepackage[spanish, es-tabla]{babel}` selected
    // "es-tabla" as the language → "haven't defined the language 'es-tabla'"
    // GenericError.
    // ALSO drop babel's own bare KEYWORD options — `\DeclareOption{<kw>}` in
    // babel.sty that are package switches, NOT languages (so babel consumes
    // them via their `\ds@` handler and never treats them as a language to
    // load/select). Without this, `\usepackage[english,strings]{babel}`
    // selected the LAST bare option "strings" as the main language →
    // `\selectlanguage{strings}` → "You haven't defined the language
    // 'strings'". babel.sty L296/L336-379 (the no-`=` ones). Driver
    // 2006.10240 (`[english,strings]`).
    const BABEL_KEYWORD_OPTS: &[&str] = &[
      "base", "showlanguages", "KeepShorthandsActive", "activeacute",
      "activegrave", "debug", "noconfigs", "silent", "strings", "nocase",
      "leqno", "fleqn",
    ];
    let is_lang_candidate = |s: &str| -> bool {
      !s.is_empty() && s != "nil" && !s.contains('=')
        && !s.starts_with("es-")
        && !BABEL_KEYWORD_OPTS.contains(&s)
    };
    let pkg_last = main_kv.clone().unwrap_or_else(|| {
      opt_babel.split(',').map(str::trim).rfind(|s| is_lang_candidate(s)).unwrap_or_default().to_string()
    });
    // Pick the active main-lang. The non-trivial case is when the user's
    // OPTION NAME differs from the .ldf's CANONICAL language name —
    // e.g. `\usepackage[russianb]{babel}` loads russianb.ldf which calls
    // `\ldf@finish{russian}`. babel's `\select@language` later needs
    // `\l@<canonical>` (russian), so we must use the canonical name
    // when an alias is in play. But when our Rust binding for a `.ldf`
    // (e.g. french_ldf) bypasses raw load, no `\main@language` runs,
    // and `\bbl@main@language` retains whatever the FIRST option's
    // raw-loaded .ldf set — which is wrong (user wants the LAST option).
    //
    // Heuristic: trust `main` (the `\bbl@main@language` value) only
    // when it maps to the same ISO code as `pkg_last`. That captures
    // the canonical-alias case (russianb → russian, ukrainianb →
    // ukrainian, brazilian → brazil) while still falling through to
    // `pkg_last` for the no-Rust-ldf-binding case (where `main`
    // points at the first option, not the user's intended last one).
    //
    // Witnesses: 2312.08012 (russianb → russian alias, needed canonical),
    // tests/babel/elsart_keyword_brace_form (`[english,french]` →
    // french_ldf binding doesn't update main, but user wants french).
    let same_alias_class = !main.is_empty() && !pkg_last.is_empty()
      && main != pkg_last
      && babel_support_sty::babel_language_to_iso(&main)
         == babel_support_sty::babel_language_to_iso(&pkg_last)
      && babel_support_sty::babel_language_to_iso(&main).is_some();
    // A bare `\usepackage{babel}` whose language is a CLASS option
    // (`\documentclass[ngerman]{scrlttr2}`, letter-copy-test): `\opt@babel.sty`
    // is empty. babel took the main language from the class options
    // (TL 2025 babel.sty:4197-4245) and loaded it last, prepending it to `\bbl@loaded`
    // (:4129-4133); that `.ldf` is our binding, which never runs `\main@language`,
    // so `\bbl@main@language` kept the english default: the document got
    // `xml:lang="en"`, English captions, and blindtext's English text.
    let loaded_first = if pkg_last.is_empty() {
      // babel.sty:4129 `\let\bbl@loaded\@empty`: always defined here.
      do_expand(T_CS!("\\bbl@loaded"))
        .map(|t| t.to_string())
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .find(|s| is_lang_candidate(s) && babel_support_sty::babel_language_to_iso(s).is_some())
        .unwrap_or_default()
        .to_string()
    } else {
      String::new()
    };
    let lang = if let Some(m) = main_kv {
      m
    } else if same_alias_class {
      // canonical aliases — use the canonical name from \ldf@finish
      main
    } else if !pkg_last.is_empty() {
      pkg_last
    } else if !loaded_first.is_empty() {
      loaded_first
    } else if main != "nil" && !main.is_empty() {
      main
    } else {
      return Ok(vec![]);
    };
    let iso = babel_support_sty::babel_language_to_iso(&lang);
    if let Some(code) = iso {
      assign_value("DOCUMENT_LANGUAGE",
        Stored::from(code.to_string()), Some(Scope::Global));
      merge_font(Font { language: Some(Cow::Owned(code.to_string())), ..Font::default() });
    }
    // Set \bbl@main@language so babel's AtBeginDocument
    // \selectlanguage{\bbl@main@language} picks up the canonical name.
    def_macro(T_CS!("\\bbl@main@language"), None,
      Tokens!(Explode!(lang.clone())),
      Some(ExpandableOptions { scope: Some(Scope::Global), ..ExpandableOptions::default() }))?;
    // babel.sty `\main@language` (TL 2025 :1140, 26.16 :1190) `\let\mainlocalename\bbl@main@language`;
    // our `.ldf` bindings never run it, and babel 26.16's begindocument/end info (:4492) reads it.
    Let!("\\mainlocalename", "\\bbl@main@language", Scope::Global);
    // babel.sty L1136-1142 (\main@language) → L828 (\bbl@patterns):
    // real babel assigns `\language=\l@<main>` DURING package load, so a
    // preamble `\iflanguage{english}{..}{..}` under `[italian]` takes the
    // FALSE branch (\language=\l@italian ≠ \l@english=0). We never set
    // \language, so every non-English doc mis-branched preamble language
    // tests (toptesi topfront manuals: 34 undefined-CS errors from an
    // \iflanguage{english} block real LaTeX skips). Allocate \l@<lang> if
    // missing, then assign.
    unread(Tokenize!(TeXString::assembled(s!(
      "\\ifcsname l@{lang}\\endcsname\\else\
       \\expandafter\\newlanguage\\csname l@{lang}\\endcsname\\fi\
       \\language=\\csname l@{lang}\\endcsname\\relax"
    ))));
  });
  // Run mainlang at load time so DOCUMENT_LANGUAGE is set before
  // \begin{document} opens (and base_schema's after_open reads it).
  RawTeX!(r"\lx@babel@activate@mainlang");

  // English-family caption/date/extras hook backfill. Modern babel's .ini
  // path defines the per-variant `\captions<v>`/`\date<v>`/`\extras<v>`
  // hooks only for the variant(s) whose .ini actually loaded (e.g.
  // babel-british for `[british]`). A paper listing SEVERAL english
  // variants — `\usepackage[british,USenglish]{babel}` — then invokes a
  // variant whose .ini never ran (`\dateUSenglish`) or the `\captionsenglish`
  // base, erroring at `\selectlanguage`/option dispatch. The classic .ldf
  // loaders (`babel_lang_stubs::load_*`) also miss this because the .ini
  // path bypasses them, and `english.sty`'s aliasing loop only runs for
  // `\usepackage{english}`, not a direct `\usepackage[...]{babel}`. Backfill
  // with `\@ifundefined` guards: never overrides a real definition; captions
  // stay English (our HTML default); `\date<v>` aliases to `\dateenglish`
  // (keeps `\today` faithful). Runs after babel's own option processing
  // (InputDefinitions above), before the invocation in later preamble.
  // Witness arXiv:1508.06150 (`\usepackage[british,USenglish]{babel}`); Perl rc=0.
  // NB: no \makeatletter/\makeatother — RawTeX already digests with `@` as a
  // letter; emitting \makeatother here would leave `@` catcode-12 globally and
  // break babel's later `\l@<lang>`/`\bbl@…` parsing (manifested as a spurious
  // "haven't defined the language" error).
  RawTeX!(r"%
    \@ifundefined{dateenglish}{\@namedef{dateenglish}{}}{}%
    \@for\lx@bbl@engtmp:={english,USenglish,UKenglish,american,british,canadian,australian,newzealand}\do{%
      \@ifundefined{captions\lx@bbl@engtmp}{\expandafter\let\csname captions\lx@bbl@engtmp\endcsname\@empty}{}%
      \@ifundefined{extras\lx@bbl@engtmp}{\expandafter\let\csname extras\lx@bbl@engtmp\endcsname\@empty}{}%
      \@ifundefined{noextras\lx@bbl@engtmp}{\expandafter\let\csname noextras\lx@bbl@engtmp\endcsname\@empty}{}%
      \@ifundefined{date\lx@bbl@engtmp}{\expandafter\let\csname date\lx@bbl@engtmp\endcsname\dateenglish}{}%
      \@ifundefined{l@\lx@bbl@engtmp}{\expandafter\let\csname l@\lx@bbl@engtmp\endcsname\l@english}{}}");
  // ^ Also alias the hyphenation language register `\l@<variant>` to
  // `\l@english` when undefined. The `.ini` path defines `\l@british` only for
  // the variant whose `.ini` actually ran; a paper that loads several english
  // variants then does `\selectlanguage{british}` → `\bbl@iflanguage{british}`
  // tests `\ifx\csname l@british\endcsname\relax` and, finding it relax, errors
  // "You haven't defined the language 'british' yet". english.ldf normally
  // `\let`s every variant's `\l@` to `\l@english` (british uses English
  // hyphenation); backfill the same. Witness 1508.06150.

  // `\shorthandoff{<chars>}` / `\shorthandon{<chars>}`: babel shorthand
  // toggles. Babel's raw implementation (babel.sty L1492-1496) iterates the
  // argument switching each active-char shorthand, but ALSO fires
  // `\PackageError{babel}{I can't switch '<c>' on or off--not a shorthand}`
  // for any char that isn't a registered shorthand. Our language stubs
  // (`install_lang_stub`) don't install the full shorthand machinery, so the
  // raw impl errored on every call — which is why this was a no-op.
  //
  // But a pure no-op is WRONG: the *observable* effect of `\shorthandoff` is
  // the CATCODE change (active → other), which genuinely affects tokenization,
  // not just typesetting. French babel makes `;:!?` active; leaving them
  // active when an author explicitly turned them off breaks downstream parsers
  // that expect the literal chars — e.g. xy-pic `\xymatrix @!=8mm{…}` reads
  // `@!=` expecting `!` at catcode 12; an active `!` derails the xymatrix so
  // its `^`/`_` reach the math handler in text mode → 100+ `^`/`_` "can only
  // appear in math mode" errors (witness arXiv:1804.10128, French + xy-pic).
  //
  // So apply the catcode change (the part our pipeline observes) and skip the
  // error (the part the stub gap can't satisfy): `\shorthandoff` → OTHER(12),
  // `\shorthandon` → ACTIVE(13). Local to the current group, mirroring TeX's
  // local `\catcode`. Still correct for the defensive-call witness
  // arXiv:1912.08056 (`\def\diag{\shorthandoff{;:!?}…}`) — catcode 12 is the
  // intended effect, no error.
  /// The single characters of a `\shorthandoff`/`\shorthandon` argument.
  fn shorthand_chars(chars: Tokens) -> Vec<char> {
    chars
      .unlist()
      .into_iter()
      .filter(|tok| tok.get_catcode() != Catcode::SPACE)
      .filter_map(|tok| {
        tok.with_str(|s| {
          let mut it = s.chars();
          match (it.next(), it.next()) {
            (Some(c), None) => Some(c),
            _ => None,
          }
        })
      })
      .collect()
  }
  /// A meaning that is there and is not `\relax` (a `\csname` built once leaves `\relax`).
  fn is_set(cs: &Token) -> bool {
    match lookup_meaning(cs) {
      None => false,
      Some(meaning) => lookup_meaning(&T_CS!("\\relax")).is_none_or(|relax| meaning != relax),
    }
  }
  // babel switches only its shorthands (babel.sty:1437-1440 `\bbl@ifunset{bbl@active@…}` — any
  // other character is "not a shorthand", unchanged): off, an active character becomes other
  // (catcode 12); on, a character with an active meaning becomes active again. Demoting every
  // character broke `^` (a superscript, catcode 7) after `\shorthandoff*{~^}` (babel.dtx:3786-3794).
  // babel's "not a shorthand" error (babel.def:1558, errbabel.def:93-97) is raised for a character
  // that cannot be one: in the body, where our language bindings have made their shorthands active,
  // one that is neither active nor of catcode 12 (a shorthand our bindings deactivated, or one a
  // language switch turned off, is 12) and has no babel record (`\bbl@oricat@<c>`), such as `^`.
  // In the preamble the bindings' shorthands are not active yet, so no character is judged there.
  // Repro babel-lang/shorthandoff_star_reads_the_star (babel.dtx:3786-3794's `\shorthandoff*{~^}`);
  // RED babel-lang/shorthandoff_quote_in_english_is_no_shorthand (a catcode-12 non-shorthand passes).
  fn shorthand_off(chars: Tokens) -> Result<()> {
    for c in shorthand_chars(chars) {
      if lookup_catcode(c) == Some(Catcode::ACTIVE) {
        assign_catcode(c, Catcode::OTHER, Some(Scope::Local));
      } else {
        report_not_a_shorthand(c)?;
      }
    }
    Ok(())
  }
  /// errbabel.def:93-97 `not-a-shorthand-b`, through `\PackageError{babel}` (the
  /// `latex:(babel)` diagnostic of make_message, as Perl's raw babel reports it).
  fn report_not_a_shorthand(c: char) -> Result<()> {
    let cs = T_CS!(s!("\\bbl@oricat@{c}"));
    if lookup_bool("inPreamble")
      || matches!(lookup_catcode(c), Some(Catcode::OTHER) | Some(Catcode::ACTIVE))
      || is_set(&cs)
    {
      return Ok(());
    }
    Error!(
      "latex",
      "(babel)",
      s!(
        "Package babel Error: I can't switch '{c}' on or off--not a shorthand\nThis character is not a shorthand. Maybe you made\na typing mistake? I will ignore your instruction."
      )
    );
    Ok(())
  }
  // babel.sty:1428-1430 `\shorthandoff` is `\@ifstar{\bbl@shorthandoff\tw@}{\bbl@shorthandoff\z@}`:
  // the starred form restores each character's original catcode and meaning, as babel recorded
  // them when it made the character active (`\bbl@oricat@<c>`, `\bbl@oridef@<c>`, :1449-1454,
  // :1210). A shorthand our language bindings activated has no such record; its original catcode
  // is LaTeX's 12 (`:;!?"`). Read without the star, `*` was the argument and `{:}` typeset.
  DefPrimitive!("\\shorthandoff OptionalMatch:* {}", sub[(star, chars)] {
    if star.is_none() {
      shorthand_off(chars)?;
      return Ok(Vec::new());
    }
    let mut restore: Vec<Token> = Vec::new();
    for c in shorthand_chars(chars) {
      let oricat = T_CS!(s!("\\bbl@oricat@{c}"));
      if is_set(&oricat) {
        restore.push(oricat);
        let oridef = T_CS!(s!("\\bbl@oridef@{c}"));
        if is_set(&oridef) {
          restore.push(oridef);
        }
      } else if lookup_catcode(c) == Some(Catcode::ACTIVE) {
        assign_catcode(c, Catcode::OTHER, Some(Scope::Local));
      } else {
        report_not_a_shorthand(c)?;
      }
    }
    if !restore.is_empty() {
      // The records are `\catcode…\relax` and `\let…` assignments: run them as TeX.
      let _ = digest(Tokens::new(restore))?;
    }
  });
  DefPrimitive!("\\shorthandon{}", sub[(chars)] {
    for c in shorthand_chars(chars) {
      if lookup_meaning(&T_ACTIVE!(c)).is_some() {
        assign_catcode(c, Catcode::ACTIVE, Some(Scope::Local));
      } else {
        report_not_a_shorthand(c)?;
      }
    }
  });

  // `\babelfont` under pdfTeX is babel.sty:2165's "only in LuaLaTeX and XeLaTeX" error, its arguments then typeset;
  // the papers using it are XeLaTeX's (2607.24782, 2607.19201, 2605.26114, 2603.27356 …). Where babel took that path
  // (`\bbl@engine` 0, babel.sty:2158), read them as xebabel.def:101-104 does (`O{}mO{}mO{}`) and, as `fontspec_sty.rs`
  // treats `\setmainfont`, select no font; a new family gets its switch and text command (`\bbl@providefam`, :120-131),
  // keeping the current font. It loads fontspec first, as xebabel.def:106-109 `\bbl@bblfont@o` does, so a paper's own
  // `\newfontfamily` and `\setmonofont` follow without it. OXIDIZED_DESIGN_DIVERGENCES #1304, KNOWN_PERL_ERRORS #1458.
  DefMacro!(
    "\\lx@babel@babelfont[]{}[]{}[]",
    "\\ifx\\fontspec\\@undefined\\usepackage{fontspec}\\fi\\lx@babel@providefam{#2}"
  );
  RawTeX!(r"\def\lx@babel@providefam#1{\@ifundefined{#1family}{%
  \expandafter\providecommand\csname #1default\endcsname{}%
  \expandafter\DeclareRobustCommand\csname #1family\endcsname{\selectfont}%
  \begingroup\edef\lx@babel@tmp{\endgroup\noexpand\DeclareTextFontCommand
    \expandafter\noexpand\csname text#1\endcsname{\expandafter\noexpand\csname #1family\endcsname}}%
  \lx@babel@tmp}{}}
\ifnum\bbl@engine=\z@ \let\babelfont\lx@babel@babelfont \@onlypreamble\babelfont \fi");
});
