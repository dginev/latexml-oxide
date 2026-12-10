// Font tests — one #[test] fn per `tests/fonts/*.tex+.xml` pair,
// generated at compile time by `tex_tests!`. Drop a new pair into
// `tests/fonts/` and it is picked up automatically on `cargo clean`
// + rebuild. The contrib dispatcher finds the bindings that live there
// (tipa_sty.rs for `tipa`); it returns `None` for every other file.
use std::rc::Rc;

use latexml::{tex_tests, util::test::fixtures};

tex_tests!(
  "tests/fonts",
  Some(fixtures::FONTS),
  Some(Rc::new(latexml_contrib::dispatch))
);
