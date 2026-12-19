use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

use crate::bxjsarticle_cls::BXJS_HELD;

// bxjsbook.cls:2604 reads a character's octets as bxjsarticle.cls:2497 does: `\!` held as there.
const BXJSBOOK: RawRead = RawRead {
  held: BXJS_HELD,
  ..RawRead::new("bxjsbook", "cls")
};

LoadDefinitions!({
  read_raw(&BXJSBOOK)?;
});
