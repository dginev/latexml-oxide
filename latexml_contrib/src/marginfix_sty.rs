//! marginfix: the raw package, without the margin queue that only its output routine empties.
//!
//! `\marginskip`, `\clearmargin` and `\softclearmargin` (marginfix.sty:420-428) append to `\mfx@marginlist`, which
//! `\MFX@buildmargin@down` (:140-151) empties from `\@combinefloats` as a page is built. No page is built here, so one
//! `\marginskip` left the list full and `\dumpmargins` (:405-419) raised "lost some margin notes" at the end, where
//! pdflatex has no error; kao.sty calls `\marginskip` around its margin floats (2204.01782, 2404.00617, 2209.00616,
//! 2611.08997, 2507.02970, 2503.03798). `\marginpar` is ours and never queues. `\extendmargin` and `\mparshift`
//! (:429-434) only advance a register, and `\blockmargin`, `\unblockmargin`, `\marginphantom` (:435-484) fill
//! `\mfx@injected`, which nothing checks: they stay the package's.
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("marginfix", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  DefMacro!("\\marginskip{}", "");
  DefMacro!("\\clearmargin", "");
  DefMacro!("\\softclearmargin", "");
});
