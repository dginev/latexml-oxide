//! How the Springer classes number: their contributions and their theorems.
use crate::prelude::*;

/// llncs.cls:923-932, :955 and svproc.cls:930-939, :1006: every `\maketitle` starts a contribution: the chapter steps,
/// and the sections, floats and equations restart; a later one's footnotes too (the first title's marks set theirs).
pub fn number_the_contributions() -> Result<()> {
  RawTeX!(
    r"\def\lx@sv@maketitle{\refstepcounter{chapter}\stepcounter{section}\setcounter{section}{0}%
\setcounter{subsection}{0}\setcounter{figure}{0}\setcounter{table}{0}\setcounter{equation}{0}}
\def\lx@sv@later@maketitle{\lx@sv@maketitle\setcounter{footnote}{0}}"
  );
  DefPrimitive!("\\lx@sv@next@maketitle", {
    stays_live("\\maketitle", "\\lx@sv@later@maketitle");
  });
  AddToMacro!(
    "\\lx@maketitle@body",
    "\\lx@sv@maketitle\\lx@sv@next@maketitle"
  );
  Ok(())
}

/// The kernel's `\maketitle` disables itself and `\title`, as article's does; in a class whose own stay live (llncs.cls,
/// svproc.cls, svmult.cls) a later one still numbers a contribution: `cs` becomes `step`, which steps the class's
/// counters and makes no title page.
pub(crate) fn stays_live(cs: &str, step: &str) {
  let cs = T_CS!(cs);
  if x_equals(&cs, &T_RELAX!()) {
    let_i(&cs, &T_CS!(step), Some(Scope::Global));
  }
}

/// Declares theorems as a Springer class does: its `\spnewtheorem` (svmult.cls:1520-1600, llncs.cls:1061-1125) reads
/// nothing of ntheorem's, so they are numbered and print no end mark whatever `\theoremstyle` and `\theoremsymbol`
/// say, before or after (svmult.cls v5.5 :2461-2467 leaves `nonumberplain` and `\square` set for its `{proof}`).
pub fn in_the_class_style(declare: impl FnOnce() -> Result<()>) -> Result<()> {
  use crate::engine::latex_constructs::{get_savable_keys, set_savable_theorem_parameters};
  let own = [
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
  declare()?;
  for (cs, value) in outer {
    assign_register(cs, value, None, vec![])?;
  }
  set_savable_theorem_parameters(keys.iter().map(String::as_str).collect());
  Ok(())
}
