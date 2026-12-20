use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

use crate::bxjsarticle_cls::BXJS_HELD;

// bxjsslide.cls:2495 reads a character's octets as bxjsarticle.cls:2497 does: `\!` held as there.
const BXJSSLIDE: RawRead = RawRead {
  held: BXJS_HELD,
  ..RawRead::new("bxjsslide", "cls")
};

LoadDefinitions!({
  read_raw(&BXJSSLIDE)?;
});
