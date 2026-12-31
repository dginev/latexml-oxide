//! marginfix: the raw package, with `\marginskip`, `\clearmargin`, `\softclearmargin` (marginfix.sty:420-428) no-ops:
//! they only queue for the output routine, no page is built here, and `\dumpmargins` (:405-419) then raised "lost some
//! margin notes". kao.sty calls `\marginskip`: 2204.01782 2404.00617 2209.00616 2611.08997 2507.02970 2503.03798.
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("marginfix", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  DefMacro!("\\marginskip{}", "");
  DefMacro!("\\clearmargin", "");
  DefMacro!("\\softclearmargin", "");
});
