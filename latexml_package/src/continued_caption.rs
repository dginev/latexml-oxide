//! `\contcaption` of the MNRAS and Elsevier classes: a float's caption under the number of the float before it, with no
//! counter step and no list entry (mnras.cls:1605, mn2e.cls `\SFB@caption`, elsart.cls:745-750). Perl's is
//! `\caption{continued}` (KNOWN_PERL_ERRORS #1542; 2304.13795, 0901.4135).
use crate::prelude::*;

/// The list entry of the float's earlier `\caption`, kept while `\contcaption` sets its number.
const EARLIER_LIST_ENTRY: &str = "lx@contcaption@earlier@entry";

/// Defines `\lx@contcaption{<text>}`: a caption with the number the float's counter has, then `<text>`.
pub fn define_continued_caption() -> Result<()> {
  DefMacro!(
    "\\lx@contcaption{}",
    r"\lx@donecaptiontrue\@ifundefined{@captype}{\@@generic@caption{#1}}{\expandafter\lx@contcaption@\expandafter{\@captype}{#1}}"
  );
  DefMacro!(
    "\\lx@contcaption@{}{}",
    r"\lx@contcaption@number{#1}\@@add@caption@counters\lx@contcaption@unlisted{#1}\lx@setfloatcapt{\begingroup\normalsize\lx@@caption{\lx@tag[][ ]{\lx@fnum@@{#1}}#2\lx@empty}\endgroup}"
  );
  // The number, tags and id the float gets are the counter's as it stands: stepped back, then on, the counters within it
  // left alone. A sub-float before the caption stepped the counter itself, as in TeX.
  DefPrimitive!("\\lx@contcaption@number{}", sub[(captype)] {
    let captype = captype.to_string();
    // The list entry a `\caption` before it in the float made, which `\@@add@caption@counters` writes over.
    if let Some(entry) = remove_value(&s!("{captype}_inlist")) {
      assign_value(EARLIER_LIST_ENTRY, entry, Some(Scope::Global));
    }
    let prekey = s!("PREINCREMENTED_{captype}");
    if !has_value(&prekey) {
      add_to_counter(&captype, Number::new(-1))?;
      let props = ref_step_counter(&captype, true)?;
      assign_value(&prekey, props, Some(Scope::Global));
    }
  });
  DefPrimitive!("\\lx@contcaption@unlisted{}", sub[(captype)] {
    let entry = s!("{captype}_inlist");
    remove_value(&entry);
    if let Some(earlier) = remove_value(EARLIER_LIST_ENTRY) {
      assign_value(&entry, earlier, Some(Scope::Global));
    }
  });
  Ok(())
}
