//! Which counters a SIAM class numbers within the section, shared by the siamart/siamonline and siamltex bindings.
use latexml_package::prelude::*;

use crate::shipped_class::{class_code_contains, class_option_given};

/// Is `counter` numbered within the section ("2.1")? Not under its `one…num` option (siamart250211.cls:1637-1660,
/// siamltex.cls:710-735), nor where the paper's copy never does it (siamart1116.cls numbers all five through).
pub(crate) fn numbered_by_section(copy: Option<&str>, counter: &str, option: &str) -> Result<bool> {
  let in_copy = copy.is_none_or(|text| {
    ["\\numberwithin", "\\@addtoreset"]
      .iter()
      .any(|cs| class_code_contains(text, &s!("{cs}{{{counter}}}{{section}}")))
      // (an edited siamart.cls: `\newtheorem{theorem}{Theorem}[section]`)
      || class_code_contains(text, &s!("\\newtheorem{{{counter}}}{{Theorem}}[section]"))
  });
  Ok(in_copy && !class_option_given(option)?)
}
