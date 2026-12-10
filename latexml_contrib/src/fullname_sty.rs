//! fullname.sty (Shieber, 1992; not in TeX Live) — the citation forms of the fullname.bst labels
//! `\protect\citename{Names}Year`: `\cite` "(Dewey, 1988)", `\shortcite` "(1988)", `\namecite` "Dewey (1988)"
//! (fullname.sty:12-22), as the aclap family's (aclap_sty.rs) natbib author-year forms (cmp-lg9704011).
use latexml_package::prelude::*;

use crate::aclap_sty::{acl_internal_citation, define_citation_forms};

LoadDefinitions!({
  define_citation_forms()?;
  DefMacro!("\\namecite[] Semiverbatim", sub[args] {
    acl_internal_citation("\\lx@natbib@citet", args)
  });
});
