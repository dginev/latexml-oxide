//! The theorems of the Springer classes: `\spnewtheorem` and the set each class declares with it.
use crate::prelude::*;

/// `\lx@spnewtheorem*{env}[numberedlike]{caption}[within]{capfont}{bodyfont}`, the environment a class's
/// `\spnewtheorem` defines (llncs.cls:1061-1138, svjour3.cls:810-882; Perl llncs.cls.ltxml:111-166, sv_support.sty.ltxml:154-210),
/// and its head: `{capfont Name 1\@thmcounterend}`, a note as `{capfont(note)\@thmcounterend}`. `\@thmcounterend` is the
/// class's: "." in llncs, svproc and most svmult copies, nothing in svjour and svjour3 (KNOWN_PERL_ERRORS #1635).
/// (a primitive: a declaration, never read by `\edef` or `\ifx`, WISDOM #44)
pub fn define_class_theorems() -> Result<()> {
  DefPrimitive!("\\lx@spnewtheorem OptionalMatch:* {}[]{}[] {}{}", sub[(flag, thmset, otherthmset, typ, reset, capfont, bodyfont)] {
    let caption = name_the_caption(&thmset, typ)?;
    in_the_class_style(capfont, bodyfont, || engine::latex_constructs::define_new_theorem(
      flag.filter(|f| !f.is_empty()),
      thmset,
      otherthmset.filter(|t| !t.is_empty()),
      caption,
      reset.filter(|t| !t.is_empty()),
      None,
    ))?;
  });
  // The pieces of a caption: svjour.cls:245-249 `Claim\runinend` in 3 of 75 copies, whose stop (without `\if@mathematic`)
  // our heads lack, svmult.cls:1577 `{prob}{\nocaption}`.
  RawTeX!(r"\def\runinend{}\def\nocaption{\noexpand\@gobble}");
  // `\normalthmheadings`, `\reversethmheadings` (svjour3.cls:850-859): the order of name and number, read at the head.
  // A caption may be empty (svmult's `{prob}`), and an unnumbered theorem has no number.
  RawTeX!(
    r"\@ifundefined{@thmcounterend}{\def\@thmcounterend{}}{}%
\def\lx@sv@head#1#2#3#4{\normalfont#1\lx@tag{\lx@sv@label{#2}{#3}}%
  \if\relax\detokenize{#4}\relax\else\ (#4)\fi\@thmcounterend}
\def\lx@sv@label@#1#2{#1\if\relax\detokenize{#1}\relax\else\if\relax\detokenize{#2}\relax\else\ \fi\fi#2}
\def\normalthmheadings{\let\lx@sv@label\lx@sv@label@}
\def\reversethmheadings{\def\lx@sv@label##1##2{\lx@sv@label@{##2}{##1}}}
\normalthmheadings"
  );
  Ok(())
}

/// The class keeps a caption as `\<env>name` and titles `{env}` by it (svjour3.cls:824-846), so `\renewcommand\examplename{Beispiel}`
/// renames the heads; `\nocaption` leaves `\@gobble`, which takes the space before the number: no caption.
fn name_the_caption(env: &Tokens, caption: Tokens) -> Result<Option<Tokens>> {
  let name = T_CS!(s!("\\{env}name"));
  let mut define = vec![T_CS!("\\xdef"), name, T_BEGIN!()];
  define.extend(caption.unlist());
  define.push(T_END!());
  digest(Tokens::new(define))?;
  let kept = match lookup_definition(&name)?
    .as_ref()
    .and_then(|kept| kept.get_expansion())
  {
    Some(ExpansionBody::Tokens(kept)) => kept.unlist_ref().to_vec(),
    _ => Vec::new(),
  };
  let none = kept.is_empty() || matches!(kept.as_slice(), [only] if *only == T_CS!("\\@gobble"));
  Ok((!none).then(|| Tokens!(name)))
}

/// The class's `\spnewtheorem` reads nothing of amsthm's or ntheorem's: its theorems are numbered, print no end mark and
/// keep their fonts and head whatever `\theoremstyle` and `\theoremsymbol` say, before or after (svmult.cls v5.5
/// :2461-2467 leaves `nonumberplain` and `\square` set for its `{proof}`).
fn in_the_class_style(
  capfont: Tokens,
  bodyfont: Tokens,
  declare: impl FnOnce() -> Result<()>,
) -> Result<()> {
  use crate::engine::latex_constructs::{get_savable_keys, set_savable_theorem_parameters};
  let mut head = vec![T_CS!("\\lx@sv@head"), T_BEGIN!()];
  head.extend(capfont.unlist());
  head.push(T_END!());
  let own = [
    ("\\thm@headformatter", Tokens::new(head)),
    ("\\thm@headpunct", Tokens!()),
    ("\\thm@bodyfont", bodyfont),
    ("\\thm@symbol", Tokens!()),
    ("\\thm@numbering", Tokens!(T_CS!("\\arabic"))),
  ];
  let keys = get_savable_keys();
  let mut with_own: Vec<&str> = keys.iter().map(String::as_str).collect();
  with_own.extend(
    own
      .iter()
      .map(|(cs, _)| *cs)
      .filter(|cs| !keys.iter().any(|key| key == cs)),
  );
  set_savable_theorem_parameters(with_own);
  let mut outer = Vec::new();
  for (cs, tokens) in own {
    if is_defined(cs) {
      outer.push((cs, LookupRegisterOrDefault!(cs)));
      assign_register(cs, RegisterValue::Tokens(tokens), None, vec![])?;
    }
  }
  // (amsthm's `\swapnumbers`, theorem.sty's `change`: the class's own order is `\reversethmheadings`)
  let swap = lookup_value("thm@swap").unwrap_or(Stored::None);
  assign_value("thm@swap", false, None);
  declare()?;
  assign_value("thm@swap", swap, None);
  for (cs, value) in outer {
    assign_register(cs, value, None, vec![])?;
  }
  set_savable_theorem_parameters(keys.iter().map(String::as_str).collect());
  Ok(())
}

/// Declares the theorem set of `class` but `{theorem}` through its `\spn@wtheorem`, which numbers it as the options say:
/// as the paper's copy declares it, `without_copy` else. Fonts differ between copies (2407.03666, 2503.04577, 1801.05601's
/// `{definition}`, 1405.1421's `{exercise}`), some add theorems (2605.12819's `{assumption}`), some number them as they
/// like, by `\spnewtheorem{lemma}[theorem]` (2112.11044) or `\newtheorem{lemma}[theorem]` (1210.3539). A copy that leaves
/// `{proof}` to amsthm or ntheorem (2401.17237, 1907.00888) gets the class's, as before.
pub fn define_theorem_set(class: &str, without_copy: &str) -> Result<()> {
  use crate::shipped_class::{
    class_code_calls, raw_tex_quoting_file, requested_shipped_class, shipped_class_text,
  };
  let copy = shipped_class_text(class)?.unwrap_or_default();
  // (llncs has its `\spnewtheorem` by now: the theorem gets an alias of the counter it names, `\@spothm`)
  let spnewtheorem = if is_defined("\\spnewtheorem") {
    "\\spnewtheorem"
  } else {
    "\\lx@spnewtheorem"
  };
  let mut set = String::new();
  let mut declared = Vec::new();
  for (command, arguments) in class_code_calls(&copy, &[
    ("\\spn@wtheorem", "mmmm"),
    ("\\spnewtheorem*", "mmmm"),
    ("\\spnewtheorem", "momomm"),
    ("\\newtheorem", "momo"),
  ]) {
    let env = &arguments[0];
    // `\newtheorem{proof}` is ntheorem's in 8 svmult copies, under `\theoremstyle{nonumberplain}` (1907.00888 :2472-2477,
    // 2605.10553); of two in the branches of an `\if` the first is taken.
    if env == "{theorem}"
      || (command == "\\newtheorem" && env == "{proof}")
      || declared.contains(env)
    {
      continue;
    }
    set.push_str(match command {
      "\\spnewtheorem" => spnewtheorem,
      "\\spnewtheorem*" => "\\lx@spnewtheorem*",
      _ => command,
    });
    set.extend(arguments.iter().map(String::as_str));
    declared.push(env.clone());
  }
  match requested_shipped_class(class)? {
    Some(file) if !set.is_empty() => raw_tex_quoting_file(&set, &file, "cls")?,
    _ => raw_tex(if set.is_empty() { without_copy } else { &set })?,
  }
  RawTeX!(
    r"\@ifundefined{claim}{\lx@spnewtheorem*{claim}{Claim}{\itshape}{\rmfamily}}{}%
\@ifundefined{proof}{\lx@spnewtheorem*{proof}{Proof}{\itshape}{\rmfamily}}{}"
  );
  Ok(())
}

/// The set the classes share, in their order (llncs.cls:1177-1190, svjour3.cls:901-931, svjour.cls:758-792, svmult.cls:1674-1710,
/// svproc.cls:1149-1177): `{definition}`'s body is upright in svjour2, svjour3 and svmult, the heads of `{exercise}`,
/// `{problem}` and `{solution}` are italic in llncs and svproc.
pub fn shared_theorem_set(definition_body: &str, exercise_head: &str) -> String {
  s!(
    r"\spn@wtheorem{{case}}{{Case}}{{\itshape}}{{\rmfamily}}\spn@wtheorem{{conjecture}}{{Conjecture}}{{\itshape}}{{\rmfamily}}%
\spn@wtheorem{{corollary}}{{Corollary}}{{\bfseries}}{{\itshape}}%
\spn@wtheorem{{definition}}{{Definition}}{{\bfseries}}{{{definition_body}}}%
\spn@wtheorem{{example}}{{Example}}{{\itshape}}{{\rmfamily}}%
\spn@wtheorem{{exercise}}{{Exercise}}{{{exercise_head}}}{{\rmfamily}}%
\spn@wtheorem{{lemma}}{{Lemma}}{{\bfseries}}{{\itshape}}\spn@wtheorem{{note}}{{Note}}{{\itshape}}{{\rmfamily}}%
\spn@wtheorem{{problem}}{{Problem}}{{{exercise_head}}}{{\rmfamily}}%
\spn@wtheorem{{property}}{{Property}}{{\itshape}}{{\rmfamily}}%
\spn@wtheorem{{proposition}}{{Proposition}}{{\bfseries}}{{\itshape}}%
\spn@wtheorem{{question}}{{Question}}{{\itshape}}{{\rmfamily}}%
\spn@wtheorem{{solution}}{{Solution}}{{{exercise_head}}}{{\rmfamily}}%
\spn@wtheorem{{remark}}{{Remark}}{{\itshape}}{{\rmfamily}}"
  )
}
