//! Guards for batch FAICONS (ar5iv issue 512, OXIDIZED_DESIGN_DIVERGENCES #1217): the end-of-document Warning that
//! names the FontAwesome icons left without a Unicode glyph (worded by FAMAIN, OD #1249: the web font draws them), which the repros' own rows (`package-bindings/
//! fontawesome5_icons_carry_their_glyph.tex`, `fontawesome_icons_carry_their_glyph.tex`) count but cannot read.
use latexml::util::test::convert_files_with;

const FA5: &str = include_str!(
  "../../../tools/perfect_kernel/repros/package-bindings/fontawesome5_icons_carry_their_glyph.tex"
);
const FA4: &str = include_str!(
  "../../../tools/perfect_kernel/repros/package-bindings/fontawesome_icons_carry_their_glyph.tex"
);

/// One Warning per document, at its end, naming each unmapped icon once in first-use order (2401.00905's binding).
#[test]
fn fontawesome_warning_names_each_unmapped_icon_once() {
  for (tex, names) in [
    (FA5, "orcid, address-card, github"),
    (FA4, "github, linkedin"),
  ] {
    let (log, _xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
    let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
    assert_eq!(
      warnings,
      [format!(
        "Warning:missing_feature:fontawesome No Unicode stand-in for the icon(s): {names}; each shows only where the \
         Font Awesome stylesheet loads"
      )],
      "{log}"
    );
  }
}
