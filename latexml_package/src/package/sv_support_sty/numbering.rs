//! How the Springer classes number their contributions.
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
