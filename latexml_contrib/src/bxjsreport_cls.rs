use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

use crate::bxjsarticle_cls::BXJS_HELD;

// bxjsreport.cls:2627 reads a character's octets as bxjsarticle.cls:2497 does: `\!` held as there.
const BXJSREPORT: RawRead = RawRead {
  held: BXJS_HELD,
  ..RawRead::new("bxjsreport", "cls")
};

LoadDefinitions!({
  read_raw(&BXJSREPORT)?;
});
