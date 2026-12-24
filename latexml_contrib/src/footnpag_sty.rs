//! footnpag.sty — the footnotes counted from 1 on each page (footnpag.sty:166-181, by a `.fot` file of the last run): the
//! reset is `page`'s, as `perpage_sty.rs` has it. The package has no other command.
use latexml_package::prelude::*;

LoadDefinitions!({
  RawTeX!(r"\@addtoreset{footnote}{page}");
});
