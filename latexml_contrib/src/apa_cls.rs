//! apa.cls (APA 5th edition manuscripts, TeX Live apa 2008/12/09 v1.3.4): the class is loaded raw, and its numbered
//! author forms (apa.cls:427-459, `\twoauthors` … `\sixaffiliations`), read only by its refused `\maketitle` (man
//! :901, jou `\put@one@authaffil`/`\put@two@authaffil` :1144-1189 at :1190, doc :1432), become the frontmatter
//! as apa6's do ([`crate::apa6_cls::apa_family_class`]): apa6.cls copies them line for line. apa.cls has
//! no `mask` option.
//!
//! The mapping and its witnesses are apa6's (`apa6_cls.rs`). Guard
//! `perfect_kernel_batch68u::apa_numbered_authors_supersede_the_one_author_forms`. (OD #644)
//!
//! The title page maps onto the frontmatter API as the class prints it (OD #460's rule): apa.cls's title-page stores
//! (`\acknowledgements`) are the frontmatter (Perl: OmniBus); witnesses, guards and detail:
//! `docs/archive/OD_FRONTMATTER_RECORDS_2026-11-15.md`, #763. Guard
//! `perfect_kernel_batch74b::apa_acknowledgements_are_kept_in_every_mode`. (OD #763)
use latexml_package::prelude::*;

LoadDefinitions!({
  crate::apa6_cls::apa_family_class("apa", None)?;
});
