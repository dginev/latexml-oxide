//! Guard for batch COLORBRACKET; its other guards are the `% row:` lines of the repros it names in
//! `tools/perfect_kernel/repros/` (`*_under_pagecolor.tex`, `colours_under_*.tex`).

/// The Error of an undefined colour states its place on the line after it, as Perl's (color.sty.ltxml:52). It had none.
#[test]
fn an_undefined_colours_error_states_its_place() {
  let (log, _) = latexml::util::test::convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/fonts-nfss/color_undefined_name_error_states_its_place.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!(super::perfect_kernel_batch46::error_count(&log), 1, "{log}");
  let mut after = log
    .lines()
    .skip_while(|line| {
      !line.contains(
        "Error:unexpected:nosuchcolour Can't find color named 'nosuchcolour'; assuming Black",
      )
    })
    .skip(1);
  assert!(
    after
      .next()
      .is_some_and(|line| line.starts_with("\tat ") && line.contains("; line ")),
    "{log}"
  );
}
