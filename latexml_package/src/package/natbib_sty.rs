use latexml_core::definition::origin::{DefinitionOrigin, current_origin, with_origin};
use latexml_engine::bibtex::warn_dropped_control;

use crate::{package::utf8_def::is_undeclared_error_char, prelude::*};

// Helper: set citation style values.
// Perl natbib.sty.ltxml L379-405: sub setCitationStyle { while (@pairs) { ($key,$value)=... }
// Unified dispatch: callers may pass flag-only pairs (value=None) from DeclareOption
// handlers or key=value pairs (value=Some(tokens)) from `\setcitestyle`'s getPairs.
/// natbib's citation-style options in its declaration order (natbib.sty:238-263), the order `\ProcessOptions` runs
/// them in, and its ordering options (:267-271).
const NATBIB_STYLE_OPTIONS: [&str; 15] = [
  "numbers",
  "super",
  "authoryear",
  "round",
  "square",
  "angle",
  "curly",
  "comma",
  "semicolon",
  "colon",
  "nobibstyle",
  "bibstyle",
  "sort",
  "compress",
  "sort&compress",
];

/// Run natbib's style option `option` as its `\DeclareOption` code does (natbib.sty:238-263), the options its
/// `\ExecuteOptions` names in their order.
fn natbib_style_option(option: &str) {
  match option {
    "numbers" => {
      set_citation_style(&[("numbers", None)]);
      for sub in ["square", "comma", "nobibstyle"] {
        natbib_style_option(sub);
      }
    },
    "super" => {
      set_citation_style(&[("super", None)]);
      assign_value("CITE_OPEN", Stored::Tokens(Tokens!()), None);
      assign_value("CITE_CLOSE", Stored::Tokens(Tokens!()), None);
      natbib_style_option("nobibstyle");
    },
    "authoryear" => {
      set_citation_style(&[("authoryear", None)]);
      for sub in ["round", "semicolon", "bibstyle"] {
        natbib_style_option(sub);
      }
    },
    "round" | "square" | "angle" | "curly" | "comma" | "semicolon" => {
      set_citation_style(&[(option, None)]);
      natbib_style_option("nobibstyle");
    },
    "colon" => natbib_style_option("semicolon"),
    "sort" => assign_value("CITE_SORTCITES", true, None),
    "compress" => assign_value("CITE_COMPRESS", true, None),
    "sort&compress" => {
      natbib_style_option("sort");
      natbib_style_option("compress");
    },
    "nobibstyle" => natbib_let("\\bibstyle", "\\@gobble", None),
    "bibstyle" => natbib_let("\\bibstyle", "\\@citestyle", None),
    _ => {},
  }
}

/// A `\let` of natbib's style state kept as a meaning (`\ifNAT@numbers`, `\ifNAT@super`, `\bibstyle`) beside the
/// values `CITE_STYLE`…: this binding's own code, so it stands for the document also where a stand-in's copy calls the
/// setter (`state::note_copy_provides_assignment` keeps only the copy's own definitions aside, as the counters
/// `counter::dialect::new_counter` declares): icml2025.sty:577's `\setcitestyle{authoryear,…}` after a passed
/// `numbers` left `\ifNAT@numbers` true under author-year citations (2503.03656).
fn natbib_let(cs: &str, to: &str, scope: Option<Scope>) {
  let _binding_state = (definition::origin::copy_provides() != 0)
    .then(|| definition::origin::CopyProvidesGuard::new(0));
  let_definition(&T_CS!(cs), &T_CS!(to), scope);
}

fn set_citation_style(pairs: &[(&str, Option<Tokens>)]) {
  for (key, value) in pairs {
    match *key {
      // Perl L384: AssignValue(CITE_STYLE => 'authoryear');
      "authoryear" => {
        assign_value("CITE_STYLE", pin("authoryear"), None);
        sync_nat_conditionals("authoryear", None);
      },
      // Perl L385:
      "numbers" => {
        assign_value("CITE_STYLE", pin("numbers"), None);
        sync_nat_conditionals("numbers", None);
      },
      // Perl L386:
      "super" => {
        assign_value("CITE_STYLE", pin("super"), None);
        sync_nat_conditionals("super", None);
      },
      // Perl L387-388: AssignValue(CITE_OPEN=>T_OTHER('(')); AssignValue(CITE_CLOSE=>T_OTHER(')'));
      "round" => {
        assign_value("CITE_OPEN", Stored::Token(T_OTHER!("(")), None);
        assign_value("CITE_CLOSE", Stored::Token(T_OTHER!(")")), None);
      },
      // Perl L389-390:
      "square" => {
        assign_value("CITE_OPEN", Stored::Token(T_OTHER!("[")), None);
        assign_value("CITE_CLOSE", Stored::Token(T_OTHER!("]")), None);
      },
      // Perl L391-392:
      "curly" => {
        assign_value("CITE_OPEN", Stored::Token(T_OTHER!("{")), None);
        assign_value("CITE_CLOSE", Stored::Token(T_OTHER!("}")), None);
      },
      // Perl L393-394:
      "angle" => {
        assign_value("CITE_OPEN", Stored::Token(T_OTHER!("<")), None);
        assign_value("CITE_CLOSE", Stored::Token(T_OTHER!(">")), None);
      },
      // Perl L395: AssignValue(CITE_OPEN => $value);
      "open" => {
        if let Some(v) = value {
          assign_value("CITE_OPEN", Stored::Tokens(v.clone()), None);
        }
      },
      // Perl L396:
      "close" => {
        if let Some(v) = value {
          assign_value("CITE_CLOSE", Stored::Tokens(v.clone()), None);
        }
      },
      // Perl L397:
      "semicolon" => {
        assign_value("CITE_SEPARATOR", Stored::Token(T_OTHER!(";")), None);
      },
      // natbib.sty:315-316: `colon` sets the separator to `;` too (Perl omits it).
      "colon" => {
        assign_value("CITE_SEPARATOR", Stored::Token(T_OTHER!(";")), None);
      },
      // Perl L398:
      "comma" => {
        assign_value("CITE_SEPARATOR", Stored::Token(T_OTHER!(",")), None);
      },
      // natbib.sty:338-339 `citesep=<sep>` sets `\NAT@sep` (Perl's keys lack it, KNOWN_PERL_ERRORS #1023): acmart.cls:385
      // `\bibstyle@acmnumeric` sets `citesep={,}`.
      "citesep" => {
        if let Some(v) = value {
          assign_value("CITE_SEPARATOR", Stored::Tokens(v.clone()), None);
        }
      },
      // Perl L399: AssignValue(CITE_AY_SEPARATOR => $value);
      "aysep" => {
        if let Some(v) = value {
          assign_value("CITE_AY_SEPARATOR", Stored::Tokens(v.clone()), None);
        }
      },
      // Perl L400:
      "yysep" => {
        if let Some(v) = value {
          assign_value("CITE_YY_SEPARATOR", Stored::Tokens(v.clone()), None);
        }
      },
      // Perl L401:
      "notesep" => {
        if let Some(v) = value {
          assign_value("CITE_NOTE_SEPARATOR", Stored::Tokens(v.clone()), None);
        }
      },
      // Perl L402-404: fall-through — warn & default to authoryear.
      _ => {
        assign_value("CITE_STYLE", pin("authoryear"), None);
        Info!(
          "unexpected",
          key,
          s!("Unexpected Citation Style keyword '{key}' using authoryear")
        );
      },
    }
  }
}

/// natbib.sty:234-245: the `numbers`/`super`/`authoryear` options and `\bibpunct`'s style argument (:290-296) set
/// `\ifNAT@numbers` and `\ifNAT@super` beside the style, which a bibliography tests (`.bbl` labels written
/// `\ifNAT@numbers\else\NAT@biblabelnum{#1}\fi`, 1409.8404, 1508.04752, 1604.03470; `\NAT@force@numbers`). The
/// options and `\setcitestyle` (:320-324) set them locally, `\bibpunct` (:294-297) `\global`ly: `scope`.
fn sync_nat_conditionals(style: &str, scope: Option<Scope>) {
  let (numbers, sup) = match style {
    "numbers" => ("\\iftrue", "\\iffalse"),
    "super" => ("\\iftrue", "\\iftrue"),
    _ => ("\\iffalse", "\\iffalse"),
  };
  natbib_let("\\ifNAT@numbers", numbers, scope);
  natbib_let("\\ifNAT@super", sup, scope);
}

fn is_some_and_nonempty(opt: &Option<Tokens>) -> bool {
  match opt {
    Some(t) => !t.is_empty(),
    None => false,
  }
}

// Helper: get CITE_STYLE as string
fn cite_style() -> String { lookup_string("CITE_STYLE") }

fn cite_open() -> Tokens { lookup_tokens("CITE_OPEN").unwrap_or(NO_TOKENS) }
fn cite_close() -> Tokens { lookup_tokens("CITE_CLOSE").unwrap_or(NO_TOKENS) }
fn cite_ns() -> Tokens { lookup_tokens("CITE_NOTE_SEPARATOR").unwrap_or(NO_TOKENS) }
fn cite_sep() -> Tokens { lookup_tokens("CITE_SEPARATOR").unwrap_or(NO_TOKENS) }
fn cite_ay() -> Tokens { lookup_tokens("CITE_AY_SEPARATOR").unwrap_or(NO_TOKENS) }

// Helper: handle the [pre][post] optional arg swap (natbib.sty.ltxml:113 `if (!$post) { ($pre, $post) = (undef, $pre) }`,
// then :114-115 an empty one dropped). Only an ABSENT post-note swaps: a Perl Tokens is a true object even when empty,
// so `\citep[e.g.][]{k}` keeps "e.g." the pre-note, "(e.g. Rigden, 2017)" as natbib.sty prints it (`\NAT@@citetp`,
// natbib.sty:688-690). The reader gives `[]` as `Some(empty)` (gullet.rs `read_optional`).
fn swap_pre_post(pre: Option<Tokens>, post: Option<Tokens>) -> (Option<Tokens>, Option<Tokens>) {
  if post.is_none() {
    (None, pre.filter(|t| !t.is_empty()))
  } else {
    (
      pre.filter(|t| !t.is_empty()),
      post.filter(|t| !t.is_empty()),
    )
  }
}

/// Set by a binding whose style prints `\citename`'s argument whole (aclap.sty:158, colacl.sty:265, fullname.sty:35
/// `\def\citename##1{##1, }`): a `\citename{A, B, and C}1993` label is authors "A, B, and C" and year "1993", not
/// natbib's apalike split at the first ", " (cs0008014, cmp-lg9704011, cs0106039).
pub const CITENAME_WHOLE: &str = "natbib.sty:citename_whole";

/// `cs` re-invoked over a natbib citation's arguments as they were read: a present note is `[…]` even when empty, which
/// natbib's commands tell from an absent one (`swap_pre_post`), and a post-note given without a pre-note has an empty
/// one before it. `Invocation!` reverts an empty optional argument to nothing, as Perl's `Optional` reversion does
/// (Base_ParameterTypes.pool.ltxml:55-62): `\citealt[e.g.][]{k}` became `\citet[e.g.]{k}`, its pre-note the post-note
/// (KNOWN_PERL_ERRORS #868; natbib.sty:702-730 passes both to `\NAT@citetp`). The bindings that delegate to natbib
/// (apacite's `\cite<pre>[post]`, nmbib's `\citeall`) re-emit their notes through it too.
pub fn natbib_invocation(
  cs: &str,
  star: Option<Tokens>,
  pre: Option<Tokens>,
  post: Option<Tokens>,
  keys: Tokens,
) -> Tokens {
  let mut tokens = vec![T_CS!(cs)];
  if is_some_and_nonempty(&star) {
    tokens.push(T_OTHER!("*"));
  }
  if pre.is_some() || post.is_some() {
    tokens.push(T_OTHER!("["));
    tokens.extend(pre.map(|p| p.revert()).unwrap_or_default());
    tokens.push(T_OTHER!("]"));
  }
  if let Some(post) = post {
    tokens.push(T_OTHER!("["));
    tokens.extend(post.revert());
    tokens.push(T_OTHER!("]"));
  }
  tokens.push(T_BEGIN!());
  tokens.extend(keys.revert());
  tokens.push(T_END!());
  Tokens::new(tokens)
}

/// Between `Phrase1` and `Year` of an author-year `show`: the package prints the separator and brackets of the date for an
/// entry without a year too, where natbib prints the name alone (KNOWN_PERL_ERRORS #1522). Empty literals to the show;
/// CrossRef's `bibcite_show_walk` reads them.
pub const DATE_PLACE_KEPT: &str = "{}{}";

/// [`DATE_PLACE_KEPT`], in a package that also prints each entry whole, never merging one into its author's run.
pub const DATE_PLACE_KEPT_UNMERGED: &str = "{}{}{}";

/// The date's place in natbib's own `show`s, set by a binding whose citations are built on them, for a citation or, at
/// its load, for all (`""`, natbib's rule, otherwise).
const DATE_PLACE: &str = "CITE_DATE_PLACE";

/// Say how the citations built on natbib's from here on in the current group print the date's place.
pub fn keep_date_place(place: &'static str) { assign_value(DATE_PLACE, pin(place), None); }

/// A borrowed natbib citation `cs` over `keys` in a style's own punctuation, set for this citation alone by `punct` (a
/// primitive of the binding's assigning `CITE_OPEN` and its kin), the one optional argument the note after the list
/// (ijcai21.sty:284-314 `\@citex`, aclap.sty:146-151).
pub fn natbib_punctuated(punct: &str, cs: &str, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let note: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  let mut tokens = vec![T_CS!("\\bgroup"), T_CS!(punct)];
  tokens.extend(natbib_invocation(cs, None, note, None, keys).unlist());
  tokens.push(T_CS!("\\egroup"));
  Ok(Tokens::new(tokens))
}

/// The label's full-author part without the characters that still mean utf8.def's undeclared-character error
/// (`utf8_def::is_undeclared_error_char`), one Warning per entry; pdflatex typesets only the short part at a `\citet`
/// (2405.13505's U+000B, 2407.20216's U+0087), and without the bytes an 8-bit inputenc does not know (inputenc.sty:80
/// `\@inpenc@undefined`; 2408.03605's UTF-8 `.bbl` under `[latin1]`). A byte-mouth or 8-bit letter is kept
/// (2409.14445's CJKutf8 "Pińska").
fn full_authors_without_controls(full: Tokens, key: &Tokens) -> Tokens {
  let unknown_byte = T_CS!("\\@inpenc@undefined");
  let undeclared = |t: &Token| {
    (is_undeclared_error_char(t)
      || t.get_catcode() == Catcode::ACTIVE
        && is_defined_token(&unknown_byte)
        && x_equals(t, &unknown_byte))
    .then(|| char::from_u32(t.get_charcode()))
    .flatten()
  };
  let Some(first) = full.unlist_ref().iter().find_map(undeclared) else {
    return full;
  };
  warn_dropped_control(
    &s!("The full-author part of the label of the bibliography entry {key}"),
    first,
  );
  Tokens::new(
    full
      .unlist()
      .into_iter()
      .filter(|t| undeclared(t).is_none())
      .collect(),
  )
}

/// A label piece whose math shifts are balanced within each brace group (see `\NAT@wrout`): a group (or the piece)
/// left in math is closed before its `}` (or at the piece's end), or, when its last token is that unpaired `$` (a
/// BibTeX name split as `{Sasaki$}`), the `$` is dropped, so that no `$$` is formed.
fn balance_math_shifts(piece: Option<Tokens>) -> Option<Tokens> {
  piece.map(|tokens| {
    let mut balanced = Vec::with_capacity(tokens.len() + 1);
    // One parity per open brace group, the piece's own at the bottom.
    let mut open_math = vec![false];
    let close = |balanced: &mut Vec<Token>| {
      if balanced
        .last()
        .is_some_and(|t: &Token| t.get_catcode() == Catcode::MATH)
      {
        balanced.pop();
      } else {
        balanced.push(T_MATH!());
      }
    };
    for token in tokens.unlist() {
      match token.get_catcode() {
        Catcode::MATH => *open_math.last_mut().unwrap() ^= true,
        Catcode::BEGIN => open_math.push(false),
        Catcode::END if open_math.len() > 1 && open_math.pop() == Some(true) => {
          close(&mut balanced)
        },
        _ => {},
      }
      balanced.push(token);
    }
    if open_math.pop() == Some(true) {
      close(&mut balanced);
    }
    Tokens::new(balanced)
  })
}

/// natbib's citation commands without parameters, each a call of its code `\lx@natbib@<name>`.
const CITATION_COMMANDS: [&str; 11] = [
  "cite",
  "citet",
  "citep",
  "citealt",
  "citealp",
  "citenum",
  "citeauthor",
  "citeyear",
  "citeyearpar",
  "citetalias",
  "citepalias",
];

/// The binding's command for the citation form natbib's flags select (natbib.sty:685-749): `\NAT@ctype` 0 a
/// citation, 1 the author, 2 the year, 3 the alias; `\ifNAT@par` parenthesised, `\ifNAT@swa` the citation's
/// bracketed (`p`) form, `\ifNAT@full` the starred one. The saved `\lx@natbib@…` copies are used, so a document's
/// `\citealp` redefined over `\NAT@citetp` does not call itself. The caller's `\begingroup` is closed after it, as
/// natbib's formatters close it (:355-362).
fn cite_by_flags(
  pre: Option<Tokens>,
  post: Option<Tokens>,
  keys: Option<Tokens>,
) -> Result<Tokens> {
  // (called with no flags set, by a `\cite` written for the kernel's `\@citex`: a class whose binding loads natbib where
  // the class does not; that caller opened no group)
  if lookup_meaning(&T_CS!("\\NAT@ctype")).is_none() {
    let keys = keys.unwrap_or_default();
    return Ok(natbib_invocation("\\lx@natbib@cite", None, pre, post, keys));
  }
  let same = |cs: &str, other: &str| {
    let meaning = lookup_meaning(&T_CS!(cs));
    meaning.is_some() && meaning == lookup_meaning(&T_CS!(other))
  };
  let par = same("\\ifNAT@par", "\\iftrue");
  let swa = same("\\ifNAT@swa", "\\iftrue");
  let star = same("\\ifNAT@full", "\\iftrue").then(|| Tokens!(T_OTHER!("*")));
  let ctype = ["\\z@", "\\@ne", "\\tw@", "\\thr@@"]
    .iter()
    .position(|cs| same("\\NAT@ctype", cs))
    .unwrap_or(0);
  let (command, star) = match (ctype, par, swa) {
    (1, ..) => ("\\lx@natbib@citeauthor", star),
    (2, true, _) => ("\\lx@natbib@citeyearpar", None),
    (2, false, _) => ("\\lx@natbib@citeyear", None),
    (3, true, _) => ("\\lx@natbib@citepalias", None),
    (3, false, _) => ("\\lx@natbib@citetalias", None),
    (_, true, true) => ("\\lx@natbib@citep", star),
    (_, true, false) => ("\\lx@natbib@citet", star),
    (_, false, true) => ("\\lx@natbib@citealp", star),
    (_, false, false) => ("\\lx@natbib@citealt", star),
  };
  let mut result = natbib_invocation(command, star, pre, post, keys.unwrap_or_default()).unlist();
  result.push(T_CS!("\\endgroup"));
  Ok(Tokens::new(result))
}

/// natbib's `\cite` (natbib.sty.ltxml:109-150), `parenthetical` its author-year form: natbib.sty:694-701 makes `\cite` with
/// an optional argument, even an empty one, `\citep`'s parenthetical citation (`\NAT@cites` keeps `\NAT@swatrue` when
/// `[` follows), only without one the textual one. Perl (natbib.sty.ltxml:133) tests the notes after dropping empty
/// ones, so `\cite[]{k}` was textual (KNOWN_PERL_ERRORS #867). A binding whose `\cite` is always parenthetical
/// (apacite.sty:259-267) asks for that form by name (`\lx@natbib@cite@parenthetical`).
/// Does the superscript citation carry its postnote inside the superscript, ", ⟨postnote⟩" after the numbers? A
/// natbib fork's own default: NJDnatbib.sty:366-368's `\NAT@citesuper` (`\textsuperscript{\NAT@@open#1\if*#3*\else,
/// \NAT@spacechar#3\fi\NAT@@close}`, where natbib.sty:359-362 sets it after), switched on by that fork's binding
/// (latexml_contrib njdnatbib_sty.rs; the reviewer's probe njd_direct_v2: pdflatex "2, p. 5" raised).
fn super_postnote_inside() -> bool { lookup_bool("NATBIB_SUPER_POSTNOTE_INSIDE") }

/// Is a bibitem label opening with `\BCAY{full}{short}{year}` the three-argument `\citeauthoryear`? Wherever `\BCAY` is a
/// three-argument macro: each package defining it caches the triple as the names and `\@year@\BCAY#1#2#3{#3}` the year
/// (theapa.sty:107-109, 2304.11127; apacite.sty:68-69 and the 1994 one's :130-134, 1407.4240). Perl reads a bare label,
/// no year (KNOWN_PERL_ERRORS #1363).
fn bcay_label() -> Result<bool> {
  Ok(lookup_definition(&T_CS!("\\BCAY"))?.is_some_and(|definition| definition.get_num_args() == 3))
}

/// natbib.sty:1135-1160 `\NAT@star@cite`, with `\NAT@merge` above zero (the `mcite`, `merge` and `elide` options,
/// :272-274, at `level` `\@ne`, `\tw@`, `\thr@@`; revtex4-1.cls:7046 and revtex4-2.cls:7067 `\let\NAT@merge\thr@@`): a key
/// written `*key` in a citation's list is `key`. Perl's natbib binding never merges, and cites the key "*b": "missing
/// citation" (1808.00247; KNOWN_PERL_ERRORS #1081). Guard `perfect_kernel_batch78n::revtex_merged_citation`. A
/// residual: natbib also merges the entry into the one before it in the bibliography (`\NAT@b*@key`, :1160, read by its
/// `\bibitem`, :841-860), so the citation prints the one number "\[1\]"; here the entry stays its own, "\[1, 2\]".
/// `mcite` and the classes set the level; `merge` and `elide` only raise it (natbib.sty:273-274
/// `\@ifnum{\NAT@merge<\tw@}{\let\NAT@merge\tw@}{}`), so `[elide,merge]` stays at `elide`'s: `raise_only`.
pub fn natbib_merge_citations(level: &str, raise_only: bool) -> Result<()> {
  if raise_only {
    RawTeX!(&s!(
      "\\@ifnum{{\\NAT@merge<{level}}}{{\\global\\let\\NAT@merge{level}}}{{}}"
    ));
  } else {
    RawTeX!(&s!("\\global\\let\\NAT@merge{level}"));
  }
  if !is_defined("\\lx@natbib@kernel@bibref") {
    Let!("\\lx@natbib@kernel@bibref", "\\@@bibref", Scope::Global);
    DefMacro!("\\@@bibref Semiverbatim Semiverbatim {}{}", sub[(show, keys, phrase1, phrase2)] {
      let merging = !x_equals(&T_CS!("\\NAT@merge"), &T_CS!("\\z@"));
      let keys = if merging { merged_citation_keys(keys) } else { keys };
      Ok(Invocation!(T_CS!("\\lx@natbib@kernel@bibref"), vec![show, keys, phrase1, phrase2]))
    });
  }
  Ok(())
}

/// The keys of a merging citation list, read as natbib.sty:1135-1160 `\NAT@star@cite` reads each one (`\@for` splits the
/// list at its commas outside braces): a `*` prefix and the `[pre][post]` notes after it dropped. natbib prints the notes
/// in the entry's bibliography text (`\nat@keyopt@open`, `\nat@keyopt@shut`; not done here, KPE #1081): 1509.05768's
/// `\cite{[See][and references therein.]pra78}`, 1206.6986's `[][{, Chap.~2.}]Peresbook`.
fn merged_citation_keys(keys: Tokens) -> Tokens {
  let is = |t: &Token, c: &str| t.get_catcode() == Catcode::OTHER && t.to_string() == c;
  let mut pieces: Vec<Vec<Token>> = vec![Vec::new()];
  let mut depth = 0i32;
  for token in keys.unlist() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ => {},
    }
    if depth == 0 && is(&token, ",") {
      pieces.push(Vec::new());
    } else if let Some(piece) = pieces.last_mut() {
      piece.push(token);
    }
  }
  let mut out = Vec::new();
  for (index, piece) in pieces.into_iter().enumerate() {
    let mut key = piece
      .into_iter()
      .skip_while(|t| t.get_catcode() == Catcode::SPACE)
      .peekable();
    if key.peek().is_some_and(|t| is(t, "*")) {
      key.next();
    }
    let mut key: Vec<Token> = key
      .skip_while(|t| t.get_catcode() == Catcode::SPACE)
      .collect();
    for _ in 0..2 {
      if !key.first().is_some_and(|t| is(t, "[")) {
        break;
      }
      let mut depth = 0i32;
      let close = key.iter().position(|t| {
        match t.get_catcode() {
          Catcode::BEGIN => depth += 1,
          Catcode::END => depth -= 1,
          _ => {},
        }
        depth == 0 && is(t, "]")
      });
      let Some(close) = close else { break };
      key.drain(..=close);
      let spaces = key
        .iter()
        .take_while(|t| t.get_catcode() == Catcode::SPACE)
        .count();
      key.drain(..spaces);
    }
    if index > 0 {
      out.push(T_OTHER!(","));
    }
    out.extend(key);
  }
  Tokens::new(out)
}

fn natbib_cite(
  star: Option<Tokens>,
  pre_raw: Option<Tokens>,
  post_raw: Option<Tokens>,
  keys: Tokens,
  parenthetical: bool,
) -> Result<Tokens> {
  let style = cite_style();
  let open = cite_open();
  let close = cite_close();
  let ns = cite_ns();
  let ay = cite_ay();

  let (pre, post) = swap_pre_post(pre_raw, post_raw);
  let is_star = is_some_and_nonempty(&star);
  let author = if is_star { "FullAuthors" } else { "Authors" };

  if style == "numbers" {
    // Invocation(\@@cite, Tokens(Explode('cite')),
    //   Tokens(open, (pre? (pre, T_SPACE)),
    //     Invocation(\@@bibref, Tokens(Explode("Number")), keys, undef, undef),
    //     (post? (ns, T_SPACE, post)), close))
    let bibref = Invocation!(T_CS!("\\@@bibref"), vec![
      Tokens::new(Explode!("Number")),
      keys,
      Tokens!(),
      Tokens!()
    ]);
    let mut body = open.unlist();
    if let Some(p) = pre {
      body.extend(p.unlist());
      body.push(T_SPACE!());
    }
    body.extend(bibref.unlist());
    if let Some(p) = post {
      body.extend(ns.unlist());
      body.push(T_SPACE!());
      body.extend(p.unlist());
    }
    body.extend(close.unlist());
    Ok(Invocation!(T_CS!("\\lx@@cite"), vec![
      Tokens::new(Explode!("cite")),
      Tokens::new(body)
    ]))
  } else if style == "super" {
    // superscript style
    let bibref = Invocation!(T_CS!("\\@@bibref"), vec![
      Tokens::new(Explode!("Number")),
      keys,
      Tokens!(),
      Tokens!()
    ]);
    let inside = super_postnote_inside();
    let mut sup = bibref.unlist();
    if inside && let Some(p) = &post {
      sup.extend([T_OTHER!(","), T_SPACE!()]);
      sup.extend(p.clone().unlist());
    }
    let sup_arg = Invocation!(T_CS!("\\textsuperscript"), vec![Tokens::new(sup)]);
    let mut body = Vec::new();
    if let Some(p) = pre {
      body.extend(p.unlist());
      body.push(T_SPACE!());
    }
    body.extend(sup_arg.unlist());
    if let Some(p) = post.filter(|_| !inside) {
      body.push(T_SPACE!());
      body.extend(p.unlist());
    }
    Ok(Invocation!(T_CS!("\\lx@@cite"), vec![
      Tokens::new(Explode!("cite")),
      Tokens::new(body)
    ]))
  } else {
    // authoryear
    if parenthetical {
      // parenthetical, with its pre/post notes
      let place = lookup_string(DATE_PLACE);
      let show = s!("{author}Phrase1{place}Year");
      let mut ay_space = ay.unlist();
      ay_space.push(T_SPACE!());
      let phrase1 = Invocation!(T_CS!("\\@@citephrase"), vec![Tokens::new(ay_space)]);
      let bibref = |keys: Tokens| {
        Ok(
          Invocation!(T_CS!("\\@@bibref"), vec![
            Tokens::new(Explode!(show)),
            keys,
            phrase1.clone(),
            Tokens!()
          ])
          .unlist(),
        )
      };
      let mut body = open.unlist();
      if let Some(p) = pre {
        body.extend(p.unlist());
        body.push(T_SPACE!());
      }
      // The post stage folds the years of one author within one `ltx:bibref`: "(Brill, 1992; 1994)". A blank list stays one.
      let apart = if place == DATE_PLACE_KEPT_UNMERGED {
        bibrefs_apart(keys.clone(), bibref)?
      } else {
        Vec::new()
      };
      body.extend(if apart.is_empty() {
        bibref(keys)?
      } else {
        apart
      });
      if let Some(p) = post {
        body.extend(ns.unlist());
        body.push(T_SPACE!());
        body.extend(p.unlist());
      }
      body.extend(close.unlist());
      Ok(Invocation!(T_CS!("\\lx@@cite"), vec![
        Tokens::new(Explode!("cite")),
        Tokens::new(body)
      ]))
    } else {
      // textual (default authoryear with no pre/post)
      let show = s!("{author} Phrase1{}YearPhrase2", lookup_string(DATE_PLACE));
      let phrase1 = Invocation!(T_CS!("\\@@citephrase"), vec![open]);
      let phrase2 = Invocation!(T_CS!("\\@@citephrase"), vec![close]);
      let bibref = Invocation!(T_CS!("\\@@bibref"), vec![
        Tokens::new(Explode!(show)),
        keys,
        phrase1,
        phrase2
      ]);
      Ok(Invocation!(T_CS!("\\lx@@cite"), vec![
        Tokens::new(Explode!("cite")),
        bibref
      ]))
    }
  }
}

/// A citation's keys, each its own `ltx:bibref` made by `one`, with natbib's separator between them: a list the post stage
/// must not fold, or whose links have texts of their own.
fn bibrefs_apart(keys: Tokens, one: impl Fn(Tokens) -> Result<Vec<Token>>) -> Result<Vec<Token>> {
  let mut body = Vec::new();
  for key in split_tokens(keys, vec![T_OTHER!(",").into()]) {
    if key.is_empty() {
      continue;
    }
    if !body.is_empty() {
      body.extend(cite_sep().unlist());
      body.push(T_SPACE!());
    }
    body.extend(one(key)?);
  }
  Ok(body)
}

/// `\citetalias`, or `\citepalias` when `parenthetical`: per key its alias, linked (natbib.sty:606-609; KNOWN_PERL_ERRORS #1656).
/// The note before stands in parentheses only (:354-357), the note after not in a numeric `\citetalias` (:448-450). 1304.5435,
/// 2008.08518, 1903.08219, 2208.06495, 0812.1323, 1907.05735, 0909.5218; not sorted: 1609.08395, astro-ph0407559.
fn cite_aliases(class: &str, args: Vec<ArgWrap>, parenthetical: bool) -> Result<Tokens> {
  let mut it = args.into_iter();
  let (pre, post) = swap_pre_post(it.next().unwrap().into(), it.next().unwrap().into());
  let keys: Tokens = it.next().unwrap().into();
  let aliases = bibrefs_apart(keys, |key| {
    let alias = T_CS!(s!("\\al@{key}"));
    let mut entry = Vec::new();
    let text = if is_defined_token(&alias) {
      Tokens!(alias)
    } else {
      entry.extend(Invocation!(T_CS!("\\lx@natbib@noalias"), vec![key.clone()]).unlist());
      TokenizeInternal!(r"\textbf{(alias?)}")
    };
    let phrase = Invocation!(T_CS!("\\@@citephrase"), vec![text]);
    let show = Tokens::new(Explode!("Phrase1"));
    entry.extend(Invocation!(T_CS!("\\@@bibref"), vec![show, key, phrase, Tokens!()]).unlist());
    Ok(entry)
  })?;
  let mut body = Vec::new();
  if parenthetical {
    body.extend(cite_open().unlist());
    if let Some(p) = pre {
      body.extend(p.unlist());
      body.push(T_SPACE!());
    }
  }
  body.extend(aliases);
  if let Some(p) = post.filter(|_| parenthetical || cite_style() == "authoryear") {
    body.extend(cite_ns().unlist());
    body.push(T_SPACE!());
    body.extend(p.unlist());
  }
  if parenthetical {
    body.extend(cite_close().unlist());
  }
  Ok(Invocation!(T_CS!("\\lx@@cite"), vec![
    Tokens::new(Explode!(class)),
    Tokens::new(body)
  ]))
}

LoadDefinitions!({
  // natbib.sty:235-236, before the options that set them (`sync_nat_conditionals`).
  RawTeX!(r"\newif\ifNAT@numbers \NAT@numbersfalse \newif\ifNAT@super \NAT@superfalse");
  //======================================================================
  // 5. Package Options
  DeclareOption!("numbers", {
    set_citation_style(&[("numbers", None)]);
    Digest!("\\ExecuteOptions{square,comma,nobibstyle}")?;
  });
  DeclareOption!("super", {
    set_citation_style(&[("super", None)]);
    assign_value("CITE_OPEN", Stored::Tokens(Tokens!()), None);
    assign_value("CITE_CLOSE", Stored::Tokens(Tokens!()), None);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("authoryear", {
    set_citation_style(&[("authoryear", None)]);
    Digest!("\\ExecuteOptions{round,semicolon,bibstyle}")?;
  });
  DeclareOption!("round", {
    set_citation_style(&[("round", None)]);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("curly", {
    set_citation_style(&[("curly", None)]);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("square", {
    set_citation_style(&[("square", None)]);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("angle", {
    set_citation_style(&[("angle", None)]);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("comma", {
    set_citation_style(&[("comma", None)]);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("semicolon", {
    set_citation_style(&[("semicolon", None)]);
    Digest!("\\ExecuteOptions{nobibstyle}")?;
  });
  DeclareOption!("colon", {
    Digest!("\\ExecuteOptions{semicolon}")?;
  });
  DeclareOption!("nobibstyle", {
    Let!("\\bibstyle", "\\@gobble");
  });
  DeclareOption!("bibstyle", {
    Let!("\\bibstyle", "\\@citestyle");
  });
  // natbib.sty:267-271: `sort` orders a citation's numbers, `compress` joins a run of three or more with an en dash
  // ("[1–3]"); the `ltx:bibref`'s class says so to the post stage, which knows the numbers (sect11.rs
  // `cite_order_class`, KNOWN_PERL_ERRORS #1072; Perl's no-ops, natbib.sty.ltxml:69-71). Guard
  // `perfect_kernel_batch78j::natbib_sort_compress_numbers`.
  // (:267-268 off unless an option says so, a cite.sty loaded before natbib its `sort`, :272-274)
  AssignValue!("CITE_SORTCITES" => package_loaded("cite"));
  AssignValue!("CITE_COMPRESS" => false);
  // (natbib's own order: the keys with no number after the sorted ones, natbib.sty:1185-1200, a cite.sty loaded before
  // it or not)
  AssignValue!("CITE_UNSORTED_FIRST" => false);
  DeclareOption!("sort", {
    natbib_style_option("sort");
  });
  DeclareOption!("sort&compress", {
    natbib_style_option("sort&compress");
  });
  DeclareOption!("compress", {
    natbib_style_option("compress");
  });
  DeclareOption!("longnamesfirst", "");
  DeclareOption!("openbib", "");
  DeclareOption!("sectionbib", {
    AssignMapping!("BACKMATTER_ELEMENT", "ltx:bibliography" => "ltx:section");
    // natbib.sty:266: the option's own mark, which classes test (`\@ifxundefined\NAT@sectionbib`).
    RawTeX!(r"\def\NAT@sectionbib{on}");
  });
  // natbib.sty:154-156: `\@ifxundefined`, which natbib and the classes built on it test with
  // (iau.cls:4176 `\@ifxundefined\NAT@sectionbib`, read raw: 24 2609 papers, 2609.19274, 2609.22532).
  RawTeX!(
    r"\providecommand\@ifxundefined[1]{\ifx#1\@undefined\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}"
  );
  // natbib.sty:157-166: its other test and list helpers, which its bibliography interface below is written in.
  RawTeX!(
    r"\providecommand\@ifnum[1]{\ifnum#1\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\providecommand\@ifx[1]{\ifx#1\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\providecommand\appdef[2]{\toks@\expandafter{#1}\@temptokena{#2}\edef#1{\the\toks@\the\@temptokena}}"
  );
  // natbib.sty:237: entries are merged only under `mcite`/`merge`/`elide` (:272-274) or a class that sets
  // `\NAT@merge` (revtex4-1.cls:7046, revtex4-2.cls:7067): `natbib_merge_citations`.
  RawTeX!(r"\let\NAT@merge\z@");
  DeclareOption!("mcite", {
    natbib_merge_citations("\\@ne", false)?;
  });
  DeclareOption!("merge", {
    natbib_merge_citations("\\tw@", true)?;
  });
  DeclareOption!("elide", {
    natbib_merge_citations("\\thr@@", true)?;
  });
  DeclareOption!("nonamebreak", "");
  // The options of a later `\usepackage[…]{natbib}` — a class's, a renamed copy's or the document's, after a binding
  // loaded natbib where the real class does not yet — take effect as natbib's options do (natbib.sty:238-262: `numbers`
  // is also `square,comma`, `authoryear` `round,semicolon`, `super` empties the brackets), with an Info
  // (binding/content.rs `apply_new_options_on_reload`), not dropped: MRM.cls:2441-2442's `[numbers,super]{NJDnatbib}`
  // after a binding's optionless natbib left 2506.14995 author-year; `\usepackage[numbers,sort&compress]{natbib}` after
  // the jheppub binding's (2112.14648: "[1, 2]" in its PDF). An option natbib does not set a style with is ignored.
  AssignValue!("natbib.sty_keyval_setter" => "\\lx@natbib@repeat@options", Scope::Global);
  // (only after a compiled binding's own early load or for a renamed copy's request; else LaTeX's "Option clash" Error,
  // the first options kept: binding/content.rs `apply_new_options_on_reload`)
  AssignValue!("natbib.sty_repeat_clash" => true, Scope::Global);
  // (in natbib's declaration order, as `\ProcessOptions` runs them, natbib.sty:238-263 — not the order written: under
  // `[square,authoryear]` authoryear's `bibstyle` runs first and square's `nobibstyle` last, so a later
  // `\bibliographystyle`'s `\bibstyle@<style>` is gobbled, as in TeX —, each option's own `\ExecuteOptions` in its
  // order: `numbers` is also `square,comma,nobibstyle`, `authoryear` `round,semicolon,bibstyle`, a bracket or separator
  // option `nobibstyle`; `nobibstyle`/`bibstyle` let `\bibstyle` to `\@gobble`/`\@citestyle`, which decides whether a
  // `\bibliographystyle`'s `\bibstyle@<style>` may still change the punctuation — 2506.08967's
  // `\usepackage[square,numbers]{natbib}` after the neurips binding's early load, then `\bibliographystyle{plainnat}`,
  // numbered as its first load would be; 2506.05937)
  DefPrimitive!("\\lx@natbib@repeat@options{}", sub[(list)] {
    let list = list.to_string();
    let given: Vec<&str> = list.split(',').map(str::trim).collect();
    for option in NATBIB_STYLE_OPTIONS {
      if given.contains(&option) {
        natbib_style_option(option);
      }
    }
  });

  // Perl: setCitationStyle(round => 1, semicolon => 1);
  set_citation_style(&[("round", None), ("semicolon", None)]);

  // \bibstyle dispatches to \bibstyle@NAME if defined
  DefMacro!("\\bibstyle{}", sub[(style_arg)] {
    let style = style_arg.to_string();
    let cs_name = s!("\\bibstyle@{style}");
    if has_meaning(&T_CS!(&cs_name)) {
      Ok(Tokens::new(vec![T_CS!(cs_name)]))
    } else {
      Ok(Tokens::new(vec![T_CS!("\\relax")]))
    }
  });
  Let!("\\@citestyle", "\\bibstyle");

  // Default: authoryear
  Digest!("\\ExecuteOptions{round,semicolon,authoryear}")?;
  AssignValue!("CITE_STYLE", "authoryear");

  ProcessOptions!();

  // CITE_AY_SEPARATOR default
  AssignValue!("CITE_AY_SEPARATOR", T_OTHER!(","));
  // (natbib's own load after a binding's borrowed one, kluwer's: its own rule again)
  keep_date_place("");

  // natbib internals consulted by other packages (multibib, etc.) even
  // though our \cite is hand-bound and doesn't go through these: a real
  // counter so `\@ifpackageloaded{natbib}{...}` bodies that touch it don't crash.
  NewCounter!("NAT@ctr");
  // natbib.sty:645-674: `\NAT@set@cites` makes `\natexlab` (a `.bbl`'s same-author-year letter, `2025{\natexlab{a}}`)
  // print nothing in numbers mode and its letter otherwise, at begin document and, through `\NAT@@setcites`
  // (:346-347), after each later `\setcitestyle`/`\bibpunct`/`\citestyle`; the citation macros it also lets are this
  // binding's own. Perl keeps the letter in every mode (natbib.sty.ltxml:672; KNOWN_PERL_ERRORS #1445). Witnesses
  // 2511.18538, 2405.19536 (multibib's `\AtBeginDocument` fires `\NAT@set@cites`).
  // It also gives the document natbib's `\@citex[pre][post]{keys}`, which commands of its own call (repro
  // index-bib/natbib_citex_called_by_a_documents_own_command; copernicus.cls:1969 lets it to `\NAT@citex` itself).
  // A class's own `\setcitestyle` (nimeart.cls:306, jfp-epi.cls:375) sets the flag, not `CITE_STYLE`: under the author-year
  // marks we then print, the letter tells two works apart (2611.24984).
  DefConditional!("\\iflx@NAT@numbered@marks", {
    matches!(cite_style().as_str(), "numbers" | "super")
  });
  RawTeX!(
    r"\def\NAT@set@cites{\def\natexlab##1{##1}\ifNAT@numbers\let\@citex\NAT@citexnum
\iflx@NAT@numbered@marks\def\natexlab##1{}\fi\else\let\@citex\NAT@citex\fi}"
  );
  def_macro_noop("\\NAT@@setcites")?;
  // natbib.sty:344-345: split a `key=value` option word (acmart-tagged calls it;
  // class census 2026-09-24).
  RawTeX!(
    r"\def\NAT@find@eq#1=#2\@nil{\def\@tempa{#1}\def\@tempc{#2}}\def\NAT@rem@eq#1={\def\@tempc{#1}}"
  );

  //======================================================================
  // 2.3 Basic Citation Commands
  // natbib.sty:677-749 makes each citation command a macro without parameters over its own code: here the code is
  // `\lx@natbib@<name>`, and `\<name>` a macro that calls it (`CITATION_COMMANDS`, below).
  DefMacro!("\\lx@natbib@cite OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();
    let parenthetical = pre_raw.is_some() || post_raw.is_some();
    natbib_cite(star, pre_raw, post_raw, keys, parenthetical)
  });
  // `\cite`'s parenthetical form whatever its arguments, for a package whose `\cite` has no textual form (apacite.sty:259-267
  // `\def\@BBOP{\BBOP}`); the `cite` class is kept, the macro the author wrote.
  DefMacro!("\\lx@natbib@cite@parenthetical OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();
    natbib_cite(star, pre_raw, post_raw, keys, true)
  });

  //======================================================================
  // \citet
  DefMacro!("\\lx@natbib@citet OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();

    let style = cite_style();
    let open = cite_open();
    let close = cite_close();
    let ns = cite_ns();

    let (pre, post) = swap_pre_post(pre_raw, post_raw);
    let is_star = is_some_and_nonempty(&star);
    let author = if is_star { "FullAuthors" } else { "Authors" };

    if style == "numbers" {
      let show = s!("{author} Phrase1NumberPhrase2");
      let mut p1_toks = open.unlist();
      if let Some(p) = pre { p1_toks.extend(p.unlist()); p1_toks.push(T_SPACE!()); }
      let phrase1 = Invocation!(T_CS!("\\@@citephrase"), vec![Tokens::new(p1_toks)]);
      let mut p2_toks = Vec::new();
      if let Some(p) = post {
        p2_toks.extend(ns.unlist()); p2_toks.push(T_SPACE!()); p2_toks.extend(p.unlist());
      }
      p2_toks.extend(close.unlist());
      let phrase2 = Invocation!(T_CS!("\\@@citephrase"), vec![Tokens::new(p2_toks)]);
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!(show)), keys, phrase1, phrase2]);
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citet")), bibref]))
    } else if style == "super" {
      let show = s!("{author} Phrase1SuperPhrase2");
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!(show)), keys, Tokens!(), Tokens!()]);
      let mut body = Vec::new();
      if let Some(p) = pre { body.extend(p.unlist()); body.push(T_SPACE!()); }
      body.extend(bibref.unlist());
      if let Some(p) = post {
        body.extend(ns.unlist()); body.push(T_SPACE!()); body.extend(p.unlist());
      }
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citet")), Tokens::new(body)]))
    } else {
      // authoryear
      let show = s!("{author} Phrase1{}YearPhrase2", lookup_string(DATE_PLACE));
      let mut p1_toks = open.unlist();
      if let Some(p) = pre { p1_toks.extend(p.unlist()); p1_toks.push(T_SPACE!()); }
      let phrase1 = Invocation!(T_CS!("\\@@citephrase"), vec![Tokens::new(p1_toks)]);
      let mut p2_toks = Vec::new();
      if let Some(p) = post {
        p2_toks.extend(ns.unlist()); p2_toks.push(T_SPACE!()); p2_toks.extend(p.unlist());
      }
      p2_toks.extend(close.unlist());
      let phrase2 = Invocation!(T_CS!("\\@@citephrase"), vec![Tokens::new(p2_toks)]);
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!(show)), keys, phrase1, phrase2]);
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citet")), bibref]))
    }
  });

  //======================================================================
  // \citep
  DefMacro!("\\lx@natbib@citep OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();

    let style = cite_style();
    let open = cite_open();
    let close = cite_close();
    let ns = cite_ns();
    let ay = cite_ay();

    let (pre, post) = swap_pre_post(pre_raw, post_raw);
    let is_star = is_some_and_nonempty(&star);
    let author = if is_star { "FullAuthors" } else { "Authors" };

    if style == "numbers" {
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!("Number")), keys, Tokens!(), Tokens!()]);
      let mut body = open.unlist();
      if let Some(p) = pre { body.extend(p.unlist()); body.push(T_SPACE!()); }
      body.extend(bibref.unlist());
      if let Some(p) = post {
        body.extend(ns.unlist()); body.push(T_SPACE!()); body.extend(p.unlist());
      }
      body.extend(close.unlist());
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citep")), Tokens::new(body)]))
    } else if style == "super" && super_postnote_inside() && let Some(p) = post {
      // (a fork whose superscript carries the postnote: `super_postnote_inside`)
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!("Number")), keys, Tokens!(), Tokens!()]);
      let mut sup = bibref.unlist();
      sup.extend([T_OTHER!(","), T_SPACE!()]);
      sup.extend(p.unlist());
      let mut body = Vec::new();
      if let Some(p) = pre { body.extend(p.unlist()); body.push(T_SPACE!()); }
      body.extend(Invocation!(T_CS!("\\textsuperscript"), vec![Tokens::new(sup)]).unlist());
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citep")), Tokens::new(body)]))
    } else if style == "super" {
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!("Super")), keys, Tokens!(), Tokens!()]);
      let mut body = Vec::new();
      if let Some(p) = pre { body.extend(p.unlist()); body.push(T_SPACE!()); }
      body.extend(bibref.unlist());
      if let Some(p) = post { body.push(T_SPACE!()); body.extend(p.unlist()); }
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citep")), Tokens::new(body)]))
    } else {
      // authoryear
      let show = s!("{author}Phrase1{}Year", lookup_string(DATE_PLACE));
      let mut ay_space = ay.unlist();
      ay_space.push(T_SPACE!());
      let phrase1 = Invocation!(T_CS!("\\@@citephrase"),
        vec![Tokens::new(ay_space)]);
      let bibref = Invocation!(T_CS!("\\@@bibref"),
        vec![Tokens::new(Explode!(show)), keys, phrase1, Tokens!()]);
      let mut body = open.unlist();
      if let Some(p) = pre { body.extend(p.unlist()); body.push(T_SPACE!()); }
      body.extend(bibref.unlist());
      if let Some(p) = post {
        body.extend(ns.unlist()); body.push(T_SPACE!()); body.extend(p.unlist());
      }
      body.extend(close.unlist());
      Ok(Invocation!(T_CS!("\\lx@@cite"),
        vec![Tokens::new(Explode!("citep")), Tokens::new(body)]))
    }
  });

  //======================================================================
  // 2.4 Extended Citation Commands

  // \@@cite@noparens — temporarily set open/close to empty, and `\NAT@parfalse` for the notes (natbib.sty:702-707)
  DefMacro!("\\@@cite@noparens", {
    natbib_let("\\ifNAT@par", "\\iffalse", None);
    assign_value("CITE_OPEN", Stored::Tokens(Tokens!()), None);
    assign_value("CITE_CLOSE", Stored::Tokens(Tokens!()), None);
    Tokens!()
  });

  // natbib.sty:702-730: `\citealt`, `\citealp` and the capitalised forms are their own code over `\NAT@citetp`;
  // none calls `\citet`/`\citep` by name. Ours build on those bindings through private copies, so a document's
  // redefinition of a user-level name (`\let\oldcitep\citep \renewcommand{\citep}{\oldcitep*}`) does not reach them
  // (2606.16139, 2606.30583: keys lost, mode stack broken).

  // \citealt = \bgroup \@@cite@noparens \citet ... \egroup
  DefMacro!("\\lx@natbib@citealt OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre: Option<Tokens> = it.next().unwrap().into();
    let post: Option<Tokens> = it.next().unwrap().into();
    let keys: Option<Tokens> = it.next().unwrap().into();
    let mut result = vec![T_CS!("\\bgroup"), T_CS!("\\@@cite@noparens")];
    result.extend(natbib_invocation("\\lx@natbib@citet", star, pre, post, keys.unwrap_or_default()).unlist());
    result.push(T_CS!("\\egroup"));
    Ok(Tokens::new(result))
  });

  // \citealp = \bgroup \@@cite@noparens \citep ... \egroup
  DefMacro!("\\lx@natbib@citealp OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre: Option<Tokens> = it.next().unwrap().into();
    let post: Option<Tokens> = it.next().unwrap().into();
    let keys: Option<Tokens> = it.next().unwrap().into();
    let mut result = vec![T_CS!("\\bgroup"), T_CS!("\\@@cite@noparens")];
    result.extend(natbib_invocation("\\lx@natbib@citep", star, pre, post, keys.unwrap_or_default()).unlist());
    result.push(T_CS!("\\egroup"));
    Ok(Tokens::new(result))
  });

  // \citenum
  DefMacro!("\\lx@natbib@citenum Semiverbatim", sub[(keys)] {
    let bibref = Invocation!(T_CS!("\\@@bibref"),
      vec![Tokens::new(Explode!("Number")), keys, Tokens!(), Tokens!()]);
    Ok(Invocation!(T_CS!("\\lx@@cite"),
      vec![Tokens::new(Explode!("citenum")), bibref]))
  });

  // natbib.sty:739 `\newcommand\citetext[1]{\NAT@open#1\NAT@close}`: the text in the current citation brackets
  // (`round`, `square`, `\bibpunct`, `\setcitestyle`). Perl's `\citetext` is the bare `\@@cite` (natbib.sty.ltxml:254),
  // "see Able et al., 2001" for pdflatex's "(see Able et al., 2001)" (KNOWN_PERL_ERRORS #1058). Witness 1507.01643
  // (`proposed \citetext{\citealp{jing2002}; \citealp{bowden2013}}`, bracketed in the PDF). Guard
  // `perfect_kernel_batch78k::natbib_citetext_keeps_its_brackets`.
  DefMacro!("\\citetext{}", "\\lx@@cite{\\NAT@open #1\\NAT@close}");

  // \citeauthor
  DefMacro!("\\lx@natbib@citeauthor OptionalMatch:* [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let star: Option<Tokens> = it.next().unwrap().into();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();

    let is_star = is_some_and_nonempty(&star);
    let author = if is_star { "FullAuthors" } else { "Authors" };
    let (_, post) = swap_pre_post(pre_raw, post_raw);
    let ns = cite_ns();

    let bibref = Invocation!(T_CS!("\\@@bibref"),
      vec![Tokens::new(Explode!(author)), keys, Tokens!(), Tokens!()]);
    let mut body = bibref.unlist();
    if let Some(p) = post {
      body.extend(ns.unlist()); body.push(T_SPACE!()); body.extend(p.unlist());
    }
    Ok(Invocation!(T_CS!("\\lx@@cite"),
      vec![Tokens::new(Explode!("citeauthor")), Tokens::new(body)]))
  });

  // natbib.sty:740-741: the public name, so an author's `\citeauthor` takes effect here (2211.06953).
  DefMacro!("\\citefullauthor", "\\citeauthor*", robust => true);

  // \citeyear
  DefMacro!("\\lx@natbib@citeyear [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();

    let (_, post) = swap_pre_post(pre_raw, post_raw);
    let ns = cite_ns();

    let bibref = Invocation!(T_CS!("\\@@bibref"),
      vec![Tokens::new(Explode!("Year")), keys, Tokens!(), Tokens!()]);
    let mut body = bibref.unlist();
    if let Some(p) = post {
      body.extend(ns.unlist()); body.push(T_SPACE!()); body.extend(p.unlist());
    }
    Ok(Invocation!(T_CS!("\\lx@@cite"),
      vec![Tokens::new(Explode!("citeyear")), Tokens::new(body)]))
  });

  // \citeyearpar
  DefMacro!("\\lx@natbib@citeyearpar [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let pre_raw: Option<Tokens> = it.next().unwrap().into();
    let post_raw: Option<Tokens> = it.next().unwrap().into();
    let keys: Tokens = it.next().unwrap().into();

    let open = cite_open();
    let close = cite_close();
    let (pre, post) = swap_pre_post(pre_raw, post_raw);
    let ns = cite_ns();

    let bibref = Invocation!(T_CS!("\\@@bibref"),
      vec![Tokens::new(Explode!("Year")), keys, Tokens!(), Tokens!()]);
    let mut body = open.unlist();
    if let Some(p) = pre { body.extend(p.unlist()); body.push(T_SPACE!()); }
    body.extend(bibref.unlist());
    if let Some(p) = post {
      body.extend(ns.unlist()); body.push(T_SPACE!()); body.extend(p.unlist());
    }
    body.extend(close.unlist());
    Ok(Invocation!(T_CS!("\\lx@@cite"),
      vec![Tokens::new(Explode!("citeyearpar")), Tokens::new(body)]))
  });

  //======================================================================
  // 2.5 Forcing Upper Cased Name (SUPPOSED to capitalize first letter)
  DefMacro!("\\Citet", "\\lx@natbib@citet", robust => true);
  DefMacro!("\\Citep", "\\lx@natbib@citep", robust => true);
  DefMacro!("\\Citealt", "\\lx@natbib@citealt", robust => true);
  DefMacro!("\\Citealp", "\\lx@natbib@citealp", robust => true);
  // (natbib.sty:731-734 is its own code: `\renewcommand\citeauthor{\Citeauthor}` ends, 1712.03853, 1510.06955, 2006.11159)
  DefMacro!("\\Citeauthor", "\\lx@natbib@citeauthor", robust => true);

  //======================================================================
  // 2.6 Citation Aliasing
  DefPrimitive!("\\defcitealias Semiverbatim {}", sub[args] {
    let mut it = args.into_iter();
    let key: Tokens = it.next().unwrap().into();
    let text: Tokens = it.next().unwrap().into();
    let key_str = key.to_string();
    def_macro(T_CS!(s!("\\al@{key_str}")), None, text, None)?;
  });

  DefMacro!("\\lx@natbib@citetalias [][] Semiverbatim", sub[args] { cite_aliases("citealias", args, false) });
  DefMacro!("\\lx@natbib@citepalias [][] Semiverbatim", sub[args] { cite_aliases("citepalias", args, true) });
  RawTeX!(r"\def\lx@natbib@noalias#1{\PackageWarning{natbib}{Alias undefined for citation `#1'}}");

  // Each a macro of the paper's to redefine, wrap or patch (`\let\cite\citep`, `\pretocmd{\citet}{…}`), unlocked where
  // Perl's three are locked (natbib.sty.ltxml:151, :191, :225; OXIDIZED_DESIGN_DIVERGENCES #1577); the kernel's `\cite`
  // lock (#88) ends here as natbib.sty:694 redefines `\cite`, but not for a style that only borrows this binding.
  // Robust as there (`\DeclareRobustCommand`, :685-748): siunitx's `S` cell (`\protected@edef`) keeps the command whole
  // (2008.06034, 2209.15605, 2411.00680, 2607.21120).
  for name in CITATION_COMMANDS {
    let code = T_CS!(s!("\\lx@natbib@{name}"));
    let options = ExpandableOptions {
      robust: true,
      ..ExpandableOptions::default()
    };
    def_macro(T_CS!(s!("\\{name}")), None, Tokens!(code), Some(options))?;
  }
  if current_origin() != DefinitionOrigin::Borrowed {
    AssignValue!("\\cite:locked" => false, Some(Scope::Global));
    AssignValue!("\\cite :locked@files" => false, Some(Scope::Global));
  }

  // natbib's citation internals, which documents build their own citation commands on: the caller opens a group and
  // sets the flags `cite_by_flags` reads, then `\NAT@citetp` reads the notes and keys (natbib.sty:688-690) and
  // `\NAT@citexnum[pre][post]{keys}` is the numeric formatter (:375). Undefined here, each such command was "undefined
  // `\NAT@citetp`" and its keys typeset as text, a `_` in them "Script _ can only appear in math mode" (2104.01159's
  // `\citenum` over `\NAT@citexnum[][]`, 2105.06268's `\citepos` over `\NAT@citetp`; Perl the same,
  // KNOWN_PERL_ERRORS #671). Guard: `perfect_kernel_batch66q::natbib_internals_serve_user_cite_commands`.
  DefMacro!("\\NAT@citetp [][] Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    let pre: Option<Tokens> = it.next().unwrap().into();
    let post: Option<Tokens> = it.next().unwrap().into();
    let keys: Option<Tokens> = it.next().unwrap().into();
    cite_by_flags(pre, post, keys)
  });
  Let!("\\NAT@citexnum", "\\NAT@citetp");
  Let!("\\NAT@citex", "\\NAT@citetp");
  // natbib.sty:690, :697-701: `\cite`'s own, behind the copy of `\cite` the tufte recipe for a cite with its entry in the
  // margin keeps (`\natcite`, 1203.4558: undefined, its `\begingroup` stayed open and the margin notes after it were lost).
  Let!("\\NAT@@citetp", "\\NAT@citetp");
  DefMacro!(
    "\\NAT@cites",
    r"\@ifnextchar[{\NAT@citetp}{\ifNAT@numbers\else\NAT@swafalse\fi\NAT@citetp}"
  );

  //======================================================================
  // 2.9 Selecting Citation Punctuation

  // Perl natbib.sty.ltxml L363-375 — \setcitestyle keys.
  // Note: Perl declares these exact keys — no `curly`, no `angle`. The internal
  // `setCitationStyle` helper handles those flags via DeclareOption dispatch only.
  DefKeyVal!("natbib", "authoryear", "");
  DefKeyVal!("natbib", "numbers", "");
  DefKeyVal!("natbib", "super", "");
  DefKeyVal!("natbib", "round", "");
  DefKeyVal!("natbib", "square", "");
  DefKeyVal!("natbib", "open", "");
  DefKeyVal!("natbib", "close", "");
  DefKeyVal!("natbib", "semicolon", "");
  DefKeyVal!("natbib", "comma", "");
  DefKeyVal!("natbib", "citesep", "");
  DefKeyVal!("natbib", "aysep", "");
  DefKeyVal!("natbib", "yysep", "");
  DefKeyVal!("natbib", "notesep", "");

  // \setcitestyle — natbib.sty:303-335 walks its comma list with `\@for`, acts
  // on the words it knows and does NOTHING for any other. Perl reads it as
  // `RequiredKeyVals:natbib` (L407-408), whose unknown key is an Info there and
  // a warning under the Rust Warn promotion: a package option passed here
  // (`\setcitestyle{numbers,sort&compress}`, 2606.03886) warned. The list is
  // split as natbib splits it; `<word>=<value>` carries its value.
  DefPrimitive!("\\setcitestyle{}", sub[(list)] {
    let owned: Vec<(String, Option<Tokens>)> = split_tokens(list, vec![T_OTHER!(",").into()])
      .into_iter()
      .filter_map(|item| {
        let toks = item.unlist();
        match toks.iter().position(|t| *t == T_OTHER!("=")) {
          Some(i) => {
            let key = Tokens::new(toks[..i].to_vec()).to_string().trim().to_string();
            Some((key, Some(Tokens::new(toks[i + 1..].to_vec()))))
          },
          None => {
            let key = Tokens::new(toks).to_string().trim().to_string();
            (!key.is_empty()).then_some((key, None))
          },
        }
      })
      .collect();
    // natbib.sty's `\@for` tests each word against its own list and ignores
    // any other; Perl's fall-through (natbib.sty.ltxml:402-404) instead resets
    // the style to authoryear, so `numbers,sort&compress` lost `numbers`.
    // Only natbib's words reach the style (OXIDIZED_DESIGN #278).
    const WORDS: [&str; 16] = [
      "round", "square", "angle", "curly", "semicolon", "colon", "comma", "authoryear",
      "numbers", "super", "open", "close", "aysep", "yysep", "notesep", "citesep",
    ];
    let pairs: Vec<(&str, Option<Tokens>)> = owned
      .iter()
      .filter(|(k, _)| WORDS.contains(&k.as_str()))
      .map(|(k, v)| (k.as_str(), v.clone()))
      .collect();
    set_citation_style(&pairs);
    // A class's own `\setcitestyle` that reads the ordering words as the options do (acmart.cls:306-345,
    // `natbib@setcitestyle@orders`): natbib's own ignores them.
    if lookup_bool("natbib@setcitestyle@orders") {
      for (key, _) in &owned {
        match key.as_str() {
          "sort" | "compress" | "sort&compress" => natbib_style_option(key),
          "nosort" => assign_value("CITE_SORTCITES", false, None),
          "nocompress" => assign_value("CITE_COMPRESS", false, None),
          _ => {},
        }
      }
    }
    // natbib.sty:342
    Digest!(TokenizeInternal!(r"\NAT@@setcites"))?;
  });

  // \bibpunct
  DefPrimitive!("\\bibpunct[]{}{}{}{}{}{}", sub[args] {
    let mut it = args.into_iter();
    let notesep: Option<Tokens> = it.next().unwrap().into();
    let open_arg: Option<Tokens> = it.next().unwrap().into();
    let close_arg: Option<Tokens> = it.next().unwrap().into();
    let sep_arg: Option<Tokens> = it.next().unwrap().into();
    let style_arg: Option<Tokens> = it.next().unwrap().into();
    let aysep_arg: Option<Tokens> = it.next().unwrap().into();
    let yysep_arg: Option<Tokens> = it.next().unwrap().into();

    if let Some(o) = open_arg {
      assign_value("CITE_OPEN", Stored::Tokens(o), None);
    }
    if let Some(c) = close_arg {
      assign_value("CITE_CLOSE", Stored::Tokens(c), None);
    }
    if let Some(s) = sep_arg {
      assign_value("CITE_SEPARATOR", Stored::Tokens(s), None);
    }
    if let Some(st) = style_arg {
      let style_str = Digest!(st)?.to_string();
      let cite_style = if style_str == "n" { "numbers" }
        else if style_str == "s" { "super" }
        else { "authoryear" };
      assign_value("CITE_STYLE", pin(cite_style), None);
      sync_nat_conditionals(cite_style, Some(Scope::Global));
    }
    if let Some(ay) = aysep_arg {
      assign_value("CITE_AY_SEPARATOR", Stored::Tokens(ay), None);
    }
    if let Some(yy) = yysep_arg {
      assign_value("CITE_YY_SEPARATOR", Stored::Tokens(yy), None);
    }
    if is_some_and_nonempty(&notesep) {
      assign_value("CITE_NOTE_SEPARATOR", Stored::Tokens(notesep.unwrap()), None);
    }
    // natbib.sty:301
    Digest!(TokenizeInternal!(r"\NAT@@setcites"))?;
  });

  DefMacro!("\\citestyle{}", "\\@citestyle{#1}\\let\\bibstyle\\@gobble");

  // bibstyle@* macros for known styles
  DefMacro!("\\bibstyle@chicago", "\\bibpunct{(}{)}{;}{a}{,}{,}");
  DefMacro!("\\bibstyle@named", "\\bibpunct{[}{]}{;}{a}{,}{,}");
  DefMacro!("\\bibstyle@agu", "\\bibpunct{[}{]}{;}{a}{,}{,~}");
  DefMacro!("\\bibstyle@copernicus", "\\bibpunct{(}{)}{;}{a}{,}{,}");
  Let!("\\bibstyle@egu", "\\bibstyle@copernicus");
  Let!("\\bibstyle@egs", "\\bibstyle@copernicus");
  DefMacro!(
    "\\bibstyle@agsm",
    "\\bibpunct{(}{)}{,}{a}{}{,}\\gdef\\harvardand{\\&}"
  );
  DefMacro!(
    "\\bibstyle@kluwer",
    "\\bibpunct{(}{)}{,}{a}{}{,}\\gdef\\harvardand{\\&}"
  );
  DefMacro!(
    "\\bibstyle@dcu",
    "\\bibpunct{(}{)}{;}{a}{;}{,}\\gdef\\harvardand{and}"
  );
  DefMacro!("\\bibstyle@aa", "\\bibpunct{(}{)}{;}{a}{}{,}");
  DefMacro!("\\bibstyle@pass", "\\bibpunct{(}{)}{;}{a}{,}{,}");
  DefMacro!("\\bibstyle@anngeo", "\\bibpunct{(}{)}{;}{a}{,}{,}");
  DefMacro!("\\bibstyle@nlinproc", "\\bibpunct{(}{)}{;}{a}{,}{,}");
  DefMacro!("\\bibstyle@cospar", "\\bibpunct{/}{/}{,}{n}{}{}");
  DefMacro!("\\bibstyle@esa", "\\bibpunct{(Ref.~}{)}{,}{n}{}{}");
  DefMacro!(
    "\\bibstyle@nature",
    "\\bibpunct{}{}{,}{s}{}{\\textsuperscript{,}}"
  );
  DefMacro!("\\bibstyle@plain", "\\bibpunct{[}{]}{,}{n}{}{,}");
  Let!("\\bibstyle@alpha", "\\bibstyle@plain");
  Let!("\\bibstyle@abbrv", "\\bibstyle@plain");
  Let!("\\bibstyle@unsrt", "\\bibstyle@plain");
  DefMacro!("\\bibstyle@plainnat", "\\bibpunct{[}{]}{,}{a}{,}{,}");
  Let!("\\bibstyle@abbrvnat", "\\bibstyle@plainnat");
  Let!("\\bibstyle@unsrtnat", "\\bibstyle@plainnat");
  //======================================================================
  // 2.12 Other Formatting Options
  // natbib.sty:1093-1094 `\providecommand\bibname{Bibliography}` `\providecommand\refname{References}`: a class's
  // own, set before natbib loads, stands (MRM.cls:3191 `\def\refname{REFERENCES}` after its NJDnatbib, 2506.14995).
  // Perl defines both outright (natbib.sty.ltxml:451-452; KNOWN_PERL_ERRORS #960).
  if !has_meaning(&T_CS!("\\bibname")) {
    DefMacro!("\\bibname", "Bibliography");
  }
  if !has_meaning(&T_CS!("\\refname")) {
    DefMacro!("\\refname", "References");
  }
  def_macro_noop("\\bibsection")?;
  // natbib.sty:1063 `\renewenvironment{thebibliography}`: a definition made before natbib loads (2104.10674's, in the
  // preamble of a class that has none) ends there; the kernel's environment stands for natbib's.
  if current_origin() != DefinitionOrigin::Borrowed {
    Let!("\\thebibliography", "\\lx@kernel@thebibliography");
    Let!("\\endthebibliography", "\\saved@endthebibliography");
  }
  // natbib.sty:1089 `\let\bibpreamble\@empty`, typeset by its `thebibliography` after the heading
  // (:1063-1066): the kernel bibliography's `\lx@bibliography@preamble` (sect11.rs) is it. Perl
  // defines it empty and never typesets it (natbib.sty.ltxml:454; KPE #325).
  def_macro_noop("\\bibpreamble")?;
  DefMacro!("\\lx@bibliography@preamble", "\\bibpreamble");
  // natbib.sty:1090 `\let\bibpostamble\@empty`, run by its `thebibliography` end before `\endlist`
  // (:1079-1086): the kernel bibliography's `\lx@bibliography@postamble` (sect11.rs).
  def_macro_noop("\\bibpostamble")?;
  // `\bibitem@fin` first: the stop the last entry's `\BibitemShut` asked for (natbib.sty:1080) — at the end of a list
  // only: a bibliography opened for a `\bibitem` outside one (`lx_bibliography_no_list_end`: a lonely `\bibitem` closed
  // by `\end{document}` or `\end{small}`) has none, and pdflatex prints no stop there. Guards
  // `perfect_kernel_batch64ze::natbib_lonely_entries_spend_no_stop`,
  // `perfect_kernel_batch64ze::natbib_lonely_entry_closed_by_its_environment_spends_no_stop`.
  DefMacro!("\\lx@NAT@bibitem@fin@listend", {
    Ok(if lookup_bool("lx_bibliography_no_list_end") {
      assign_value("lx_bibliography_no_list_end", false, Some(Scope::Global));
      Tokens!(T_CS!("\\let"), T_CS!("\\@bibstop"), T_CS!("\\@undefined"))
    } else {
      Tokens!(T_CS!("\\bibitem@fin"))
    })
  });
  DefMacro!(
    "\\lx@bibliography@postamble",
    "\\lx@NAT@bibitem@fin@listend\\bibpostamble"
  );
  def_macro_noop("\\bibfont")?;
  def_macro_noop("\\citenumfont")?;
  DefMacro!("\\bibnumfmt{}", "#1");
  DefRegister!("\\bibhang", Dimension::new(0));
  DefRegister!("\\bibsep", Glue::new(0));
  // 68b (binding gaps G3): natbib's bibliography-label and list-setup internals, which `.bbl` files and documents
  // call (natbib.sty:622-645). `\NAT@biblabelnum` (1409.8404, 1508.04752, 1604.03470, 1605.02776, 1607.05855,
  // 1610.04415: `\ifNAT@numbers\else\NAT@biblabelnum{#1}\fi` in the label), the list setups a document's own
  // bibliography list runs through `\@bibsetup` (1102.3365, 1103.0594, 1312.5975, 1804.04445, 1911.00031:
  // `\list{…}{\@bibsetup{#1}…}` in `{theDTbibliography}`), chosen by the style as `\NAT@set@cites` (:658-668)
  // lets it. `\NAT@force@numbers` (:974-981), which a numeric `.bbl` runs (2508.10404): for an author-year
  // document it is natbib's error, as pdflatex raises it, and it flips `\ifNAT@numbers` as natbib does (the
  // citations already made stay author-year).
  RawTeX!(
    r"\newcommand\NAT@biblabel[1]{\hfill}
\newcommand\NAT@biblabelnum[1]{\bibnumfmt{#1}}
\newcommand\NAT@bibsetnum[1]{\settowidth\labelwidth{\@biblabel{#1}}%
  \setlength{\leftmargin}{\labelwidth}\addtolength{\leftmargin}{\labelsep}%
  \setlength{\itemsep}{\bibsep}\setlength{\parsep}{\z@}%
  \ifNAT@openbib\addtolength{\leftmargin}{\bibindent}\setlength{\itemindent}{-\bibindent}%
  \setlength{\listparindent}{\itemindent}\setlength{\parsep}{0pt}\fi}
\newcommand\NAT@bibsetup[1]{\setlength{\leftmargin}{\bibhang}\setlength{\itemindent}{-\leftmargin}%
  \setlength{\itemsep}{\bibsep}\setlength{\parsep}{\z@}}
\def\@bibsetup{\ifNAT@numbers\expandafter\NAT@bibsetnum\else\expandafter\NAT@bibsetup\fi}
\newcommand\NAT@force@numbers{\ifNAT@numbers\else
  \PackageError{natbib}{Bibliography not compatible with author-year citations.\MessageBreak
  Press <return> to continue in numerical citation style}{Check the bibliography entries for non-compliant
  syntax,\MessageBreak or select author-year BibTeX style, e.g. plainnat}\global\NAT@numberstrue\fi}
\providecommand{\@extra@b@citeb}{}\gdef\@extra@binfo{}"
  );
  // The citation punctuation natbib keeps in `\NAT@open`/`\NAT@close`/`\NAT@sep` (:239-260), `\NAT@cmt`,
  // `\NAT@aysep`, `\NAT@yrsep` (:297-300), which this binding keeps as values; a document's own citation command
  // typesets them (1906.11206 `\multicitep`: `\NAT@open … \NAT@close`).
  DefMacro!("\\NAT@open", { cite_open() });
  DefMacro!("\\NAT@close", { cite_close() });
  DefMacro!("\\NAT@sep", { cite_sep() });
  DefMacro!("\\NAT@cmt", { cite_ns() });
  DefMacro!("\\NAT@aysep", { cite_ay() });
  DefMacro!("\\NAT@yrsep", {
    lookup_tokens("CITE_YY_SEPARATOR").unwrap_or(NO_TOKENS)
  });

  //======================================================================
  // 2.13 Automatic Indexing of Citations
  RawTeX!("\\newif\\ifciteindex");
  def_macro_noop("\\citeindextrue")?;
  def_macro_noop("\\citeindexfalse")?;
  def_macro_noop("\\citeindextype")?;

  // natbib boolean flags consulted by raw-loaded sibling packages
  // and some user macros. Predefine the standard `\if<name>` triple
  // via `\newif` (creates `\NAT@superfalse`/`\NAT@supertrue` too).
  // Witness cluster: arXiv:2506.21088 / .21438 (papers calling
  // `\bibpunct` or similar that consult `\ifNAT@super`).
  // (`\ifNAT@super`/`\ifNAT@numbers` are made before the options, which set them.)
  RawTeX!("\\newif\\ifNAT@longnamesfirst");
  RawTeX!("\\newif\\ifNAT@swa");
  // The rest of natbib.sty's `\newif` surface: @longnames (:284),
  // @openbib (:264), @par (:603), @full (:683), @stdbst (:964). nmbib.sty
  // rebuilds natbib's citation formatter on these internals
  // (`\citeall` :343 → `\NAT@fulltrue`, `\@citeall` :267 `\ifNAT@full`);
  // an undefined `\ifNAT@full` inside a skipped branch orphaned its `\fi`.
  // Witness: nmbib/nmbib-sample.
  RawTeX!("\\newif\\ifNAT@longnames");
  RawTeX!("\\newif\\ifNAT@openbib");
  // natbib.sty:603 `\newif\ifNAT@par \NAT@partrue`: a paper's own command over `\NAT@citetp` prints its brackets.
  RawTeX!("\\newif\\ifNAT@par");
  natbib_let("\\ifNAT@par", "\\iftrue", None);
  RawTeX!("\\newif\\ifNAT@full");
  RawTeX!("\\newif\\ifNAT@stdbst");

  // 2.17 Long Author List on First Citation
  def_macro_noop("\\shortcites Semiverbatim")?;

  //======================================================================
  // Bibliography item handling

  // NAT@wrout: format the refnum based on citation style. Locked: the binding repurposes it as the tag builder, and a
  // raw class's redefinition — natbib's own job, writing `\bibcite` to the aux (basi.cls:601 drops the serial comma
  // there) — left every bibitem without its `<tags>` (1109.3388; Perl the same under `rawclasses`, KNOWN_PERL_ERRORS
  // #484).
  DefMacro!("\\NAT@wrout{}{}{}{} Semiverbatim", sub[args] {
    let mut it = args.into_iter();
    // The label is natbib's written copy (natbib.sty:822 `\NAT@wrout` writes it to the .aux; the list never typesets
    // it), so an unbalanced `$` in a piece opens no formula in TeX. Typeset here as tags, the open math ran past the
    // `\bibitem` into the bibliography ("`\endgroup` Attempt to close non-boxing group"; 1208.0605's
    // `{Mantz}, $\, {Ebeling}, \& {Rapetti}`; 1205.3745's and 1508.02141's revtex `\citenamefont {Sasaki$}`): each
    // piece's math is balanced within its groups, silently (KNOWN_PERL_ERRORS #670). Guard:
    // `perfect_kernel_batch66o::natbib_unbalanced_dollar_in_label`.
    let mut piece = || balance_math_shifts(it.next().unwrap().into());
    let number: Option<Tokens> = piece();
    let year: Option<Tokens> = piece();
    let authors: Option<Tokens> = piece();
    let fullauthors: Option<Tokens> = piece();
    let key: Option<Tokens> = it.next().unwrap().into();
    // TeX sets authors and year only at a citation (natbib.sty:822 writes them to the .aux): an entry no citation has printed
    // so far gives them as data, its full authors always (OD 1335). 0804.0004, 0804.2951, 0909.0957, 1204.1264, astro-ph0609455
    let cited = key.as_ref()
      .is_some_and(|key| deferred_list_is_printed(&s!("b@{}", clean_bib_key(&key.to_string()))));
    let data = |part: Option<Tokens>| part.map(|part| if part.is_empty() { part } else {
      Tokens!(T_CS!("\\lx@NAT@data"), T_BEGIN!(), key.clone().unwrap_or_default(), T_END!(),
        T_BEGIN!(), part, T_END!())
    });
    let (year, authors) = if cited { (year, authors) } else { (data(year), data(authors)) };
    let fullauthors = data(fullauthors);

    let style = cite_style();
    let open = cite_open();
    let close = cite_close();

    // If authors or year empty, fall back to number style.
    //
    // SURPASS-PERL (OXIDIZED_DESIGN #126): in numeric/superscript citation modes
    // the reference-list label is the entry NUMBER `[N]`, matching pdflatex+bibtex
    // (the apsrev4-2 / `[numbers]natbib` PDF) and the inline `[N]` cites. Perl's
    // `\NAT@wrout` (natbib.sty.ltxml L612-613) only forces number style on an
    // EMPTY author/year — its `$style eq 'number'` guard never matches the plural
    // `CITE_STYLE` `'numbers'`/`'super'` — so a numeric `.bbl` entry WITH a year
    // (e.g. `\bibitem[{Shor(1994)}]{...}`) wrongly kept an author-year label.
    // Verified same-host: Perl 0.8.8 emits `Shor [1994]` identically, so this is
    // a deliberate divergence. Witness html_feedback#4295 (arXiv:2410.05202).
    let use_number = matches!(style.as_str(), "numbers" | "super")
      || !is_some_and_nonempty(&authors)
      || !is_some_and_nonempty(&year);
    let style = if use_number { "number" } else { &style };

    let refnum = if style == "number" {
      let mut toks = open.unlist();
      if let Some(n) = number.clone() { toks.extend(n.unlist()); }
      toks.extend(close.unlist());
      Some(Tokens::new(toks))
    } else {
      let mut toks = Vec::new();
      if let Some(a) = authors.clone() { toks.extend(a.unlist()); }
      toks.push(T_SPACE!());
      toks.extend(open.unlist());
      if let Some(y) = year.clone() { toks.extend(y.unlist()); }
      toks.extend(close.unlist());
      Some(Tokens::new(toks))
    };

    Ok(Invocation!(T_CS!("\\NAT@@wrout"),
      vec![number, year, authors, fullauthors, refnum, key]))
  }, locked => true);

  // A label part no citation has printed (the full authors: only a starred or `longnamesfirst` one does, natbib.sty:390-394,
  // :776) is the entry's data, digested as a `.bib`'s field (gullet.rs `BIB_FIELD_DATA`, OD #1335): `{M{\u}ller}` warns and
  // keeps its text (repros package-bindings/natbib_full_authors_are_entry_data, natbib_label_cut_uncited).
  DefPrimitive!("\\lx@NAT@data Semiverbatim {}", sub[(key, part)] {
    Ok(vec![digest_bib_field_data(&key.to_string(), part)?])
  });

  // NAT@@wrout — constructor to produce the ltx:tags
  //
  // Perl uses `bounded => 1` here (`natbib.sty.ltxml:632`); the `bounded`
  // flag triggers a `bgroup`/`egroup` pair around the constructor body.
  // In Rust the equivalent `bounded => true` interacts badly with
  // `\@@cite`-in-author-tag digestion: the inner `\@@cite` (mode='text',
  // enterHorizontal) leaks a `BOUND_MODE`/`MODE` binding into our outer
  // bgroup frame, and the closing `egroup` then errors with "Attempt
  // to close a group that switched to mode internal_vertical".
  // Driver: 2404.06289 — `\bibitem [{...\cite{a}...}]{key}` cascade
  // (\NAT@wrout passes the expanded label tokens, which still contain
  // `\@@cite[opt]{body}` Constructor invocations, to `#3`/authors).
  // Skipping `bounded` — and thus the egroup's mode-frame check —
  // matches what Perl gets in practice (Perl runs the same input
  // cleanly), without the parselabel-rewrite churn. The Let on T_ALIGN
  // moves into a manual bgroup/egroup so the assignment is still
  // scope-isolated to argument digestion.
  DefConstructor!("\\NAT@@wrout{}{}{}{}{} Semiverbatim",
    "<ltx:tags>\
      ?#1(<ltx:tag role='number'>#1</ltx:tag>)\
      ?#2(<ltx:tag role='year'>#2</ltx:tag>)\
      ?#3(<ltx:tag role='authors'>#3</ltx:tag>)\
      ?#4(<ltx:tag role='fullauthors'>#4</ltx:tag>)\
      ?#5(<ltx:tag role='refnum'>#5</ltx:tag>)\
      ?#6(<ltx:tag role='key'>#6</ltx:tag>)\
    </ltx:tags>",
    before_digest => {
      bgroup();
      Let!(T_ALIGN!(), T_CS!("\\&"));
      // The label is what natbib.sty:822 `\NAT@wrout` writes to the .aux (`\bibcite`), not typeset by the list: its
      // `_`/`^` are characters (`tex_math::WRITTEN_COPY`, OXIDIZED_DESIGN #550; KNOWN_PERL_ERRORS #620). Witnesses
      // 1904.06560, 2205.04819, 2109.10085 (`\bibitem [{MS_()}]`). Guard
      // `perfect_kernel_batch65m::natbib_label_is_tag_text`.
      assign_value(latexml_engine::tex_math::WRITTEN_COPY, true, Some(Scope::Local));
      // TeX writes the label to the .aux and reads it back at a citation (`\bibcite`), where a full compile errs nowhere
      // (pdflatex run three times on `\bibitem[{$\hat\mathbf{x}$}(2000)]`: 0 errors): the label's two
      // copies (authors, refnum) give no OXIDIZED_DESIGN_DIVERGENCES #721 Warning (`tex_math::REREAD_COPY`), TeX's own
      // count.
      assign_value(latexml_engine::tex_math::REREAD_COPY, true, Some(Scope::Local));
    },
    after_digest => sub[_whatsit] {
      // Soft egroup: pop_stack_frame directly, bypassing the standard
      // `egroup`'s `is_value_bound("BOUND_MODE", Some(0))` mode-switch
      // check. Inner `\@@cite`-style mode pushes can leak a BOUND_MODE
      // binding into our frame, but we want to recover (matching Perl
      // behavior on the same input).
      pop_stack_frame(false)?;
      Ok(Vec::new())
    }
  );

  //======================================================================
  // \lx@NAT@parselabel — parse the bibitem label
  // This is complex in Perl; simplified version that handles the main patterns
  DefMacro!("\\lx@NAT@parselabel{}{}", sub[args] {
    let mut it = args.into_iter();
    let label: Tokens = it.next().unwrap().into();
    let key: Tokens = it.next().unwrap().into();

    let mut tokens = label.clone().unlist();
    let mut number: Option<Tokens> = None;
    let mut year: Option<Tokens> = None;
    let mut authors: Option<Tokens> = None;
    let mut fullauthors: Option<Tokens> = None;
    let mut bare = true;

    // Skip \protect if present
    if !tokens.is_empty() && tokens[0] == T_CS!("\\protect") {
      tokens.remove(0);
    }

    // Check if first token is a CS
    if !tokens.is_empty() && tokens[0].get_catcode() == Catcode::CS {
      let cs = tokens[0];
      if cs == T_CS!("\\citeauthoryear") || (cs == T_CS!("\\BCAY") && bcay_label()?) {
        tokens.remove(0);
        let (a1, rest) = nat_peel_arg(tokens);
        let (a2, rest) = nat_peel_arg(rest);
        if !rest.is_empty() {
          fullauthors = a1;
          authors = a2;
          year = Some(Tokens::new(rest));
        } else {
          authors = a1;
          year = a2;
        }
        bare = false;
      } else if cs == T_CS!("\\astroncite") {
        tokens.remove(0);
        let (a1, rest) = nat_peel_arg(tokens);
        let (a2, _rest) = nat_peel_arg(rest);
        authors = a1;
        year = a2;
        bare = false;
      } else if cs == T_CS!("\\citename") {
        // natbib.sty:1029 `\citename#1#2(@)(@)\@nil#3{\expandafter\NAT@apalk#1#2, \@nil{#3}}`: the name and the rest
        // are split at their first `, ` as an apalike label (`\citename{Jones et al., }1990` is "Jones et al." and
        // "1990"); Perl kept the name's `, ` in the authors (KNOWN_PERL_ERRORS #1332). A style that reads the name
        // whole (`CITENAME_WHOLE`) is not split.
        tokens.remove(0);
        let (a1, rest) = nat_peel_arg(tokens);
        let (apa_authors, apa_year) = if lookup_bool(CITENAME_WHOLE) {
          (Vec::new(), Vec::new())
        } else {
          let mut whole = a1.clone().map(Tokens::unlist).unwrap_or_default();
          whole.extend(rest.iter().copied());
          nat_apalk(&whole)
        };
        if apa_year.is_empty() {
          authors = a1;
          year = Some(Tokens::new(rest));
        } else {
          authors = Some(Tokens::new(apa_authors));
          year = Some(Tokens::new(apa_year));
        }
        bare = false;
      }
    }

    if bare {
      // A bare label is split UNEXPANDED at its literal `(year)`, as natbib's
      // `\NAT@bare#1(#2)#3(@)#4\@nil#5` (natbib.sty:811, via `\@lbibitem` :827) splits it by
      // delimited-parameter matching. Perl expands it first
      // (`natbib.sty.ltxml:564` `Expand($label)`, KNOWN_PERL_ERRORS #252),
      // which descends into whatever the label's commands are made of:
      //   - `\cite`/`\href`/`\bibinfo` constructors drained the expansion
      //     gullet hunting for absent arguments (2404.06289);
      //   - a T1 text symbol `\i` (`\T1-cmd \i \T1\i`) re-expanded itself
      //     forever (2111.00584, revtex4-1 + mathptmx, `M{\'\i}guez`);
      //   - `\textcommabelow` (latex.ltx:10097-10100) became its `\ooalign{…\hbox{…
      //     \selectfont,}}` body, whose `,` the author split then cut through
      //     (PushbackLimit: 2605.08338 `Mari{\textcommabelow s}`, 2605.21804
      //     `M\u{a}lina\textcommabelow{s}`).
      // The pieces are digested by `\NAT@wrout` later, as natbib typesets them.
      let exp_tokens = label.unlist();
      let mut author_toks = Vec::new();
      let mut year_toks = Vec::new();
      let mut rest_idx = 0;
      let mut found_paren = false;

      // The `(` and `)` that delimit the year, outside braces as TeX matches `\NAT@bare#1(#2)` (Perl took any:
      // `[{Group (EBCTCG)} et~al., 2011]` had the year "EBCTCG", 2605.20003).
      let mut level = 0i32;
      for (i, t) in exp_tokens.iter().enumerate() {
        nat_brace_level(&mut level, t);
        if level == 0 && *t == T_OTHER!("(") {
          rest_idx = i + 1;
          found_paren = true;
          break;
        }
        author_toks.push(*t);
      }

      if found_paren {
        for (i, t) in exp_tokens[rest_idx..].iter().enumerate() {
          nat_brace_level(&mut level, t);
          if level == 0 && *t == T_OTHER!(")") {
            rest_idx = rest_idx + i + 1;
            break;
          }
          year_toks.push(*t);
        }
      } else if let (apa_authors, apa_year) = nat_apalk(&author_toks)
        && !apa_year.is_empty()
      {
        // natbib.sty:811-813 hands a label with no `(year)` to `\NAT@apalk#1, #2, #3\@nil` (:1005-1012): an apalike
        // `\bibitem[Maes, 1995a]` is author "Maes" and year "1995a", cited "(Maes, 1995a)" and "Maes (1995a)". Perl
        // took the trailing digits as the year, leaving "Maes, " (KNOWN_PERL_ERRORS #1332): "(Maes,, 1995)".
        // Witnesses 2505.11584, 2605.20003, 2605.02429; guard
        // `perfect_kernel_batchnatbib::natbib_apalike_label_splits_at_comma`.
        author_toks = apa_authors;
        year_toks = apa_year;
        rest_idx = exp_tokens.len();
      } else if matches!(cite_style().as_str(), "numbers" | "super") && !author_toks.is_empty() {
        // A label with no `(year)` and no `, <year>` is natbib's number itself (natbib.sty:811-817: `\NAT@bare` hands it
        // to `\NAT@apalk` (:1005-1012), which writes it as the number when no `, <year>` follows): numbers mode prints
        // `\bibitem[Knu84]{k}` as "[Knu84]", in the list and at a citation, where the entry counter printed "[5]".
        // Its author-year split is Perl's (natbib.sty.ltxml:576-581), kept in the author-year modes. Guard
        // `perfect_kernel_batch78j::natbib_numbers_prints_a_label_given`; witness 2608.05327 ("[21]" → "[FNW23]"). The whole
        // label is the number, not the full authors too (a `\citet{k}` printed "Knu84 [Knu84]",
        // natbib's "(author?) [Knu84]"; it now prints the number as for any entry without authors).
        number = Some(Tokens::new(std::mem::take(&mut author_toks)));
        rest_idx = exp_tokens.len();
      } else {
        // No paren and no `, <year>` — Perl's split of the trailing digits (natbib.sty.ltxml:576-581). The whole label is
        // read, so there are no full authors (as Perl; `\citet*` printed the label as them).
        rest_idx = exp_tokens.len();
        while !author_toks.is_empty() {
          let last = author_toks.last().unwrap();
          if last.get_catcode() == Catcode::OTHER {
            let ch = last.to_string();
            if ch.chars().all(|c| c.is_ascii_digit()) && !ch.is_empty() {
              year_toks.insert(0, author_toks.pop().unwrap());
              continue;
            }
          }
          break;
        }
      }

      authors = if author_toks.is_empty() { None }
        else { Some(Tokens::new(author_toks)) };
      year = if year_toks.is_empty() { None }
        else { Some(Tokens::new(year_toks)) };
      // Remaining tokens after ) are fullauthors
      if rest_idx < exp_tokens.len() {
        let fa: Vec<_> = exp_tokens[rest_idx..].to_vec();
        if !fa.is_empty() { fullauthors = Some(Tokens::new(fa)); }
      }
    }

    let number_arg: Option<Tokens> = match number {
      Some(n) => Some(n),
      None => Some(Tokens::new(vec![T_CS!("\\the@bibitem")]))
    };
    // All args for required {} params must be Some (even if empty) to ensure
    // revert produces {} braces. None would skip the arg entirely, causing arg-shifting.
    let empty = || Some(Tokens!());
    let fullauthors = fullauthors.map(|full| full_authors_without_controls(full, &key));
    Ok(Invocation!(T_CS!("\\NAT@wrout"),
      vec![number_arg, year.or_else(empty), authors.or_else(empty),
           fullauthors.or_else(empty), Some(key)]))
  });

  // natbib.sty:880-958: the entry interface the `apsrev`/`apsrev4-1` (REVTeX) styles write into a `.bbl` —
  // `\BibitemOpen <fields>\BibitemShut{Stop|NoStop}` around each entry, `\bibinfo{<field>}{<text>}`,
  // `\bibfield{<field>}{<text>}`. The styles also `\providecommand` them in the `.bbl` preamble (apsrev4-1.bst:
  // 3367-3420), which a bibliography pasted into the `.tex` without that preamble lacks: natbib's are the ones
  // pdflatex then uses (1008.0439, revtex4-1; acmart and elsarticle load natbib too). `\BibitemShut` only records
  // the stop; `\bibitem@fin` puts it at the start of the next entry (`\@lbibitem` below, natbib.sty:864) or at the
  // list's end (`\lx@bibliography@postamble`, natbib.sty:1080), so it ends the entry it belongs to. The entry
  // merging behind `\NAT@merge` (natbib's `mcite`/`merge`/`elide`, REVTeX 4.1/4.2's `elide`: `natbib_merge_citations`)
  // is kept as written: `\bibfield` elides a field repeated within an entry, never across two, as every `\bibitem`
  // starts an entry (`\NAT@bibitem@init`; the merging of an entry into the one before is not done, KPE #1081).
  RawTeX!(
    r"\def\bibitem@fin{\@ifxundefined\@bibstop{}{\csname bibitem@\@bibstop\endcsname}}
\def\NAT@bibitem@init{\let\@bibstop\@undefined}
\def\NAT@bibitem@cont{\let\bibitem@Stop\bibitemContinue\let\bibitem@NoStop\bibitemContinue}
\def\BibitemOpen{\bibitemOpen}
\def\BibitemShut#1{\def\@bibstop{#1}\let\bibitem@Stop\bibitemStop\let\bibitem@NoStop\bibitemNoStop
 \@ifx{\bibitemShut\relax}{\let\@bibitemShut\@empty}{\expandafter\def\expandafter\@bibitemShut\expandafter{\bibitemShut}}}
\def\@bibitemShut{}
\def\bibitemStop{\@bibitemShut}
\def\bibitemNoStop{\@ifx{\@empty\@bibitemShut}{.\spacefactor\@mmm\space}{\@bibitemShut}}
\def\bibitemContinue{\@ifx{\@empty\@bibitemShut}{;\spacefactor\@mmm\space}{\@bibitemShut}}
\mathchardef\@mmm=3000
\let\bibitemOpen\relax
\let\bibitemShut\relax
\def\bibfield{\@ifnum{\NAT@merge>\tw@}{\@bibfield}{\@secondoftwo}}
\def\@bibfield#1#2{\begingroup\let\Doi\@gobble\let\bibinfo\relax\let\restore@protect\@empty
 \protected@edef\@tempa{#2}\aftergroup\def\aftergroup\@tempa\expandafter\endgroup\expandafter{\@tempa}%
 \expandafter\@ifx\expandafter{\csname @bib#1\endcsname\@tempa}{\expandafter\let\expandafter\@tempa\csname @bib@X#1\endcsname}%
 {\expandafter\let\csname @bib#1\endcsname\@tempa\expandafter\let\expandafter\@tempa\csname @bib@Y#1\endcsname}%
 \@ifx{\@tempa\relax}{\let\@tempa\@firstofone}{}\@tempa{#2}}
\def\bibinfo#1{\expandafter\let\expandafter\@tempa\csname bibinfo@X@#1\endcsname\@ifx{\@tempa\relax}{\@firstofone}{\@tempa}}
\def\@bib@Xauthor#1{\let\@bib@Xjournal\@gobble}
\def\@bib@Xjournal#1{\begingroup\let\bibinfo@X@journal\@bib@Z@journal#1\endgroup}
\def\@bibibid@#1{\textit{ibid}.}
\appdef\NAT@bibitem@init{\let\@bibauthor\@empty\let\@bibjournal\@empty\let\@bib@Z@journal\@bibibid@}"
  );

  // \lx@nat@bibitem — natbib's version of \bibitem (Perl natbib.sty.ltxml:489-493), opening
  // the bibliography first when none is open, as the kernel's `\bibitem` does (Perl
  // latex_constructs.pool.ltxml:4074-4076, sect11.rs): Perl's natbib `\bibitem` lacks that
  // guard, so a `\bibitem` list written in an `{enumerate}` errored (quant-ph9706037,
  // 1708.06608, 2003.07967, hep-ph0212045) where pdflatex prints it.
  DefMacro!("\\lx@nat@bibitem",
    "\\if@lx@inbibliography\\lx@NAT@bibitem@check{in}\\else\\lx@NAT@bibitem@check{}\\fi\\reset@natbib@cites\\refstepcounter{@bibitem}\\@ifnextchar[{\\@lbibitem}{\\@lbibitem[]}",
    locked => true);
  // A `\bibitem` in no list is LaTeX's "Lonely \item" (latex.ltx:16041-16043, the default `\makelabel`): reported in
  // Perl's category, `malformed:ltx:bibitem` (its natbib `\bibitem` is unguarded), once per `\bibitem`, and still opened
  // into a bibliography, whose later `\bibitem`s are as lonely (repro index-bib/natbib_bibitem_in_document_body;
  // 1108.2593's `\bibitem`s after aa's `{acknowledgements}`; in `{small}`, a minipage, an author's environment just as
  // well). In no list means no itemization bound (`begin_itemize`: the lists, `\list`, `\trivlist`) and no environment
  // latex.ltx builds on `\trivlist`/`\list` that LaTeXML lays out without one (center, flushleft, flushright, quote,
  // quotation, verse). In a list, an `\item` of that very list before it keeps the `\bibitem` in place, one item among the
  // list's (pdflatex: `1. A`, `[1] V`, `2. B`), whose later `\item`s a bibliography opened here would take as its entries
  // (Perl's natbib path; cond-mat0003103, RED repro index-bib/natbib_bibitem_among_list_items, SYNC K21: the
  // bibliography leaving the list element while the list's TeX group stays open). 1411.7266 is clean only because its
  // class's `\acknowledgments` (CS18.sty) leaves a trivlist open around its `{references}`: the `\bibitem`s are in a list,
  // with no `\item` of it before them in that environment, and open the bibliography.
  DefMacro!("\\lx@NAT@bibitem@check{}", sub[(where_)] {
    // (the entries after a heading inside the list are the list's, in the bibliography they open again, sect11.rs
    // `\lx@bibliography@sectioned`)
    let interrupted = latexml_engine::latex_constructs::bibliography_is_interrupted();
    let in_bibliography = where_.to_string() == "in" && !interrupted;
    let in_list = !lookup_string("itemcounter").is_empty();
    let env = lookup_string("current_environment");
    let body = !in_list
      && !interrupted
      && !matches!(env.as_str(), "center" | "flushleft" | "flushright" | "quote" | "quotation" | "verse");
    if body && (!in_bibliography || lookup_bool("lx_bibliography_lonely")) {
      Error!("malformed", "ltx:bibitem",
        "\\bibitem outside any list (LaTeX: Lonely \\item--perhaps a missing list environment); opening a bibliography");
    }
    let among_items = in_list
      && lookup_string("itemization_environment") == env
      && lookup_int("itemization_items") > 0;
    Ok(if in_bibliography || among_items {
      Tokens!()
    } else {
      let mut toks = vec![T_CS!("\\expandafter"), T_CS!("\\lx@mung@bibliography"), T_CS!("\\expandafter"),
        T_BEGIN!(), T_CS!("\\@currenvir"), T_END!()];
      if body {
        toks.push(T_CS!("\\lx@bibliography@lonely"));
      }
      Tokens::new(toks)
    })
  });
  Let!("\\bibitem", "\\lx@nat@bibitem");
  assign_value(
    latexml_engine::latex_constructs::BIBITEM_OWN_RECORDS,
    true,
    Some(Scope::Global),
  );

  // RawTeX for citeauthoryear, astroncite, citename, harvarditem, NAT@ifcmd etc.
  RawTeX!(
    "\\def\\citeauthoryear#1#2#3(@)(@)\\@nil#4{%
\\if\\relax#3\\relax%
\\NAT@wrout{\\the@bibitem}{#2}{#1}{}{#4}\\else%
\\NAT@wrout{\\the@bibitem}{#3}{#2}{#1}{#4}\\fi}"
  );
  RawTeX!("\\let\\natbib@citeauthoryear\\citeauthoryear");
  RawTeX!(
    "\\def\\astroncite#1#2(@)(@)\\@nil#3{%
\\NAT@wrout{\\the@bibitem}{#2}{#1}{}{#3}}"
  );
  RawTeX!("\\let\\natbib@astroncite\\astroncite");
  RawTeX!(
    "\\def\\citename#1#2(@)(@)\\@nil#3{%
\\expandafter\\NAT@apalk#1#2, \\@nil{#3}}"
  );
  RawTeX!("\\let\\natbib@citename\\citename");
  RawTeX!(
    "\\newcommand\\harvarditem[4][]{%
\\if\\relax#1\\relax\\bibitem[#2(#3)]{#4}\\else\\bibitem[#1(#3)#2]{#4}\\fi}"
  );
  RawTeX!(
    "\\def\\NAT@apalk#1, #2, #3\\@nil#4{%
\\NAT@wrout{\\the@bibitem}{#2}{#1}{}{#4}}"
  );

  // \reset@natbib@cites
  DefPrimitive!("\\reset@natbib@cites", {
    Let!("\\citeauthoryear", "\\natbib@citeauthoryear");
    Let!("\\astroncite", "\\natbib@astroncite");
    Let!("\\citename", "\\natbib@citename");
  });

  // \@lbibitem — use lx@NAT@parselabel instead of raw NAT@ifcmd.
  //
  // Read the {key} arg as `Semiverbatim` (catcodes neutralized to OTHER)
  // not plain `{}`. Bibitem keys can contain `_`, `^`, `&` — DBLP-style
  // keys like `DBLP:conf/nips/incontext_AgarwalSZBRCZAA24` are common in
  // arXiv `.bbl` files (witnesses: 2509.20805 / 2510.00068 / 2510.00632).
  // Without semiverbatim, the `_` retains catcode SUB, and after macro
  // substitution the SUB token leaks into the post-`\lx@NAT@lbibitem`
  // `\newblock` text stream — Stomach then errors with
  // `Error:unexpected:_ Script _ can only appear in math mode`.
  // Perl's natbib.sty.ltxml:638 uses `[]{}` and gets away with it because
  // its parameter reader's brace-group capture neutralizes catcodes by
  // default; Rust's `{}` arg type preserves the source catcodes faithfully.
  // 54 occurrences of `Error:unexpected:_` in Stage-16 v5 cluster here.
  DefMacro!("\\@lbibitem[] Semiverbatim",
    "\\bibitem@fin\\lx@NAT@labelled{#1}\\lx@NAT@lbibitem{#2}\\NAT@bibitem@init\\lx@NAT@parselabel{#1}{#2}\\newblock",
    locked => true);
  // Whether the entry carries the author's label (`\bibitem[Baker(2001)]{}`), for `\lx@NAT@lbibitem`'s `_labelled`: a
  // printed entry however empty, as under the kernel (sect11.rs `is_phantom_entry`).
  DefMacro!("\\lx@NAT@labelled{}", sub[(label)] {
    let labelled = !label.to_string().trim().is_empty();
    assign_value("lx_NAT_bibitem_labelled", labelled, Some(Scope::Global));
    Ok(Tokens!())
  });

  // The constructor opening the bibitem element. Perl's name, `\@@lbibitem` (natbib.sty.ltxml:640-643), is none the
  // real natbib defines, and citeref.sty:96 `\def\@@lbibitem[#1]#2#3\par` takes it for its own `\bibitem`, so the
  // binding's entry read a `[` that was not there (2309.05436, 58 errors; KNOWN_PERL_ERRORS #918): a binding-private
  // `\lx@` name. Guard: `perfect_kernel_batch70a::natbib_entry_constructor_is_binding_private`.
  DefConstructor!("\\lx@NAT@lbibitem Semiverbatim",
  "<ltx:bibitem key='#key' xml:id='#id' _labelled='#labelled'>",
  after_digest => sub[whatsit] {
    if lookup_bool("lx_NAT_bibitem_labelled") {
      assign_value("lx_NAT_bibitem_labelled", false, Some(Scope::Global));
      whatsit.set_property("labelled", "true");
    }
    let key_str = whatsit.get_arg(1).map(|a| {
      clean_bib_key(&a.to_string())
    }).unwrap_or_default();
    let id = Digest!(T_CS!("\\the@bibitem@ID"))?.to_string();
    whatsit.set_property("key", key_str);
    whatsit.set_property("id", id);
  });

  //======================================================================
  // Misc macros
  DefMacro!("\\citestarts", { cite_open() });
  DefMacro!("\\citeends", { cite_close() });
  DefMacro!("\\betweenauthors", "and");

  DefMacro!("\\harvardleft", { cite_open() });
  DefMacro!("\\harvardright", { cite_close() });
  DefMacro!("\\harvardyearleft", { cite_open() });
  DefMacro!("\\harvardyearright", { cite_close() });
  DefMacro!("\\harvardand", "and");

  // Perl L663-666: DefConstructor('\harvardurl Semiverbatim', ..., enterHorizontal => 1, ...).
  // WISDOM #45 (wisdom_mode_text_auto_enter_horizontal): Rust's
  // DefConstructor with `mode => "text"` already auto-triggers
  // `needs_enter_horizontal`, so `mode => "text"` alone covers Perl's
  // enterHorizontal => 1. Keeping `mode => "text"` and NOT adding a
  // redundant `enter_horizontal => true`.
  DefConstructor!("\\harvardurl Semiverbatim",
    "<ltx:ref href='#href'>#1</ltx:ref>",
    mode => "text",
    properties => sub[args] {
      unpack_opt_ref!(args => url_opt);
      let href = url_opt.as_ref().map_or(String::new(), |u| u.to_string());
      Ok(stored_map!("href" => href))
    }
  );

  // natbib.sty:1077-1078 lets these three to `\cite` inside `{thebibliography}` alone: elsewhere the name is the paper's,
  // whose `\newcommand\shortcite{\citeyearpar}` (acl.sty:195) stands, before natbib or after it.
  with_origin(DefinitionOrigin::Stub, || -> Result<()> {
    for name in ["\\citeN", "\\shortcite", "\\citeasnoun"] {
      let cs = T_CS!(name);
      if !IsDefined!(&cs) {
        def_macro(cs, None, Tokens!(T_CS!("\\lx@natbib@cite")), None)?;
      }
    }
    Ok(())
  })?;

  // (natbib.sty defines it only at begin document, by the mode: `\NAT@set@cites` above)
  DefMacro!("\\natexlab{}", "#1");

  // natbib.sty:1111-1115: the hyperref hooks natbib's citations and bibliography run, provided empty
  // (`\hyper@natlinkbreak` its first argument) for hyperref to replace (hyperref_sty.rs defines them
  // as links). Packages extend them: kotexutf.sty:233-234 (`\usepackage{kotex}` with natbib)
  // `\expandafter\def\expandafter\hyper@natlinkend\expandafter{\hyper@natlinkend …}`, bibentry.sty:65-66
  // its `\hyper@natanchorstart`. Run 340: 176 first errors (witnesses 2508.13812, 2508.10710, 2103.13674).
  RawTeX!(
    r"\providecommand\hyper@natanchorstart[1]{}\providecommand\hyper@natanchorend{}
\providecommand\hyper@natlinkstart[1]{}\providecommand\hyper@natlinkend{}
\providecommand\hyper@natlinkbreak[2]{#1}"
  );

  // natbib.sty:347, :674: in the begindocument hook under natbib's label, so a document's own (top-level, run last)
  // `\AtBeginDocument{\renewcommand\natexlab…}` stands, as in LaTeX. Last, after the binding's load-time `\natexlab`
  // (natbib.sty has none): natbib loaded while that hook runs (quantumarticle_cls.rs's `\AtBeginDocument` load under
  // `[aps]`) runs it at once.
  RawTeX!(r"\AtBeginDocument{\let\NAT@@setcites\NAT@set@cites\NAT@set@cites}");
});

/// natbib.sty:1005 `\NAT@apalk#1, #2, #3\@nil#4`, as called on a label (`\NAT@apalk<label>, , \@nil`): the text
/// before the label's first `, ` (a comma and a space token, outside braces) and the text from there to the next. As in
/// TeX's delimited arguments, a piece that is one whole `{…}` group loses its braces. The year is empty when the label
/// has no `, `: natbib then writes the label as the number (`\NAT@stdbsttrue`).
fn nat_apalk(tokens: &[Token]) -> (Vec<Token>, Vec<Token>) {
  let mut pieces: Vec<Vec<Token>> = vec![Vec::new()];
  let mut level = 0i32;
  let mut i = 0;
  while i < tokens.len() && pieces.len() < 3 {
    let t = tokens[i];
    nat_brace_level(&mut level, &t);
    if level == 0
      && t == T_OTHER!(",")
      && tokens
        .get(i + 1)
        .is_some_and(|s| s.get_catcode() == Catcode::SPACE)
    {
      pieces.push(Vec::new());
      i += 2;
      continue;
    }
    pieces.last_mut().unwrap().push(t);
    i += 1;
  }
  if pieces.len() < 2 {
    // The label alone (natbib's `#2` is then empty), still a delimited argument.
    return (strip_arg_braces(pieces.swap_remove(0)), Vec::new());
  }
  let mut pieces = pieces.into_iter().map(strip_arg_braces);
  (pieces.next().unwrap(), pieces.next().unwrap())
}

/// The brace depth after `t`: a delimiter of a TeX parameter matches only at depth 0.
fn nat_brace_level(level: &mut i32, t: &Token) {
  match t.get_catcode() {
    Catcode::BEGIN => *level += 1,
    Catcode::END => *level -= 1,
    _ => {},
  }
}

/// A delimited argument that is exactly one `{…}` group is read without its braces (The TeXbook, ch. 20).
fn strip_arg_braces(mut tokens: Vec<Token>) -> Vec<Token> {
  if tokens.len() >= 2
    && tokens[0].get_catcode() == Catcode::BEGIN
    && tokens[tokens.len() - 1].get_catcode() == Catcode::END
  {
    let mut level = 0i32;
    let closes_at_end = tokens.iter().enumerate().all(|(i, t)| {
      nat_brace_level(&mut level, t);
      level > 0 || i == tokens.len() - 1
    });
    if closes_at_end {
      tokens.pop();
      tokens.remove(0);
    }
  }
  tokens
}

// Helper: peel a brace-delimited argument from a token list
fn nat_peel_arg(mut tokens: Vec<Token>) -> (Option<Tokens>, Vec<Token>) {
  if tokens.is_empty() {
    return (None, tokens);
  }
  if tokens[0].get_catcode() != Catcode::BEGIN {
    // Not braced — single token
    let t = tokens.remove(0);
    return (Some(Tokens::new(vec![t])), tokens);
  }
  // Braced group
  tokens.remove(0); // remove opening brace
  let mut arg = Vec::new();
  let mut level = 1i32;
  while let Some(t) = tokens.first().cloned() {
    tokens.remove(0);
    let cc = t.get_catcode();
    if cc == Catcode::BEGIN {
      level += 1;
    }
    if cc == Catcode::END {
      level -= 1;
      if level == 0 {
        break;
      }
    }
    arg.push(t);
  }
  let result = if arg.is_empty() {
    None
  } else {
    Some(Tokens::new(arg))
  };
  (result, tokens)
}
