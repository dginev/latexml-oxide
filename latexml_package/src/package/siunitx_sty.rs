//! siunitx.sty: the TeX tree's own package, with our meaning laid over it (`version3`); its version 2, which the
//! `[=v2]` release loads, and a tree whose siunitx is older than 3.3, keeps the port of Perl's binding (`version2`).
use crate::prelude::*;

mod number_font;
mod version2;
mod version3;

pub use version2::reset_conversion_caches;
pub use version3::{READ_AGAINST, missing_in_the_tree};

/// siunitx's machinery for numbers and units, for SIunits' binding (SIunits.sty loads no siunitx).
pub(super) fn load_machinery() -> Result<()> { version2::load_machinery() }

LoadDefinitions!({
  // siunitx.sty:9115 reads its options with `\ProcessKeyOptions`, which marks them processed: `\@curroptions` stays as it was.
  key_options_processed()?;
  // (SIunits' binding borrows version 2's machinery, siunits_sty.rs)
  let after_siunits = lookup_bool("lx@six@no@command@create");
  let why = if after_siunits {
    Some("SIunits is loaded".to_string())
  } else if version2::release_requested() {
    Some("the document asks for it".to_string())
  } else {
    missing_in_the_tree()
  };
  if let Some(why) = why {
    Info!(
      "version",
      "siunitx",
      s!("The binding of siunitx version 2 is used: {why}")
    );
    if after_siunits {
      version2::complete_machinery()?;
    } else {
      version2::load_definitions()?;
    }
  } else {
    version3::load_definitions()?;
  }
});
