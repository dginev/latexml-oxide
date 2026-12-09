//! Guards for FA5ALTONLY that a `% row:` line cannot state: which icon each Error names (OD #1244; the repro's rows
//! count them and pin the -alt glyphs kept).
use latexml::util::test::convert_files_with;

/// fontawesome5.sty:172-192's alt-only names err once per use, each Error naming the icon as written, as pdflatex's
/// `icon-not-found` (fontawesome5-generic-helper.sty:46-61): pencil, not the pencil-alt printed; the starred forms and
/// `\faIcon{pencil-alt}` none. The frontmatter's \thanks and link line raise theirs once.
#[test]
fn alt_only_icon_error_names_the_icon_as_written() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/fontawesome5_alt_only_name_errs.tex"
  );
  let (log, _xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  let errors: Vec<&str> = log.lines().filter(|l| l.starts_with("Error:")).collect();
  let expected: Vec<String> = [
    "pencil",
    "pencil",
    "pencil",
    "pencil",
    "pencil",
    "pencil",
    "pencil",
    "arrows",
    "compress-arrows",
    "ticket",
    "shield",
    "sign-in",
    "tachometer",
  ]
  .iter()
  .map(|icon| {
    format!("Error:latex:fontawesome5 Package fontawesome5 Error: The requested icon {icon} was not found.")
  })
  .collect();
  assert_eq!(errors, expected, "{log}");
}
