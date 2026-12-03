//! Red/green guard for user issue 1132: an undefined macro in math is an `m:merror` of class `ltx_ERROR`.
use latexml::{
  post::{PostOptions, default_stylesheet, run_post_processing_logged},
  util::test::convert_with_then,
};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Issue 1132: an undefined macro in math is Perl's `m:merror` of class `ltx_ERROR` (Post/MathML.pm:503-506) around its
/// text, in a formula and in a script, as the text one is a `span` of that class; one Error for the undefined `\xyz`.
#[test]
fn undefined_macro_in_math_is_an_merror() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/singletons/undefined_macro_in_math_is_an_merror.tex"
  );
  let (log, _, (post_log, html)) = convert_with_then(tex, None, |xml| {
    let opts = PostOptions {
      pmml: true,
      stylesheet: default_stylesheet(Some("html5")),
      is_html: Some(true),
      default_resources: false,
      graphicimages: false,
      ..PostOptions::default()
    };
    let post = run_post_processing_logged(xml, &opts);
    (post.log, post.html)
  });
  let log = format!("{log}{post_log}");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(log.contains("Error:undefined:\\xyz "), "{log}");
  let html = html.split_whitespace().collect::<Vec<_>>().join(" ");
  for part in [
    r#"Text <span class="ltx_ERROR undefined">\xyz</span>."#,
    r#"alttext="\xyz" display="inline"><merror class="ltx_ERROR undefined"><mtext>\xyz</mtext></merror></math>"#,
    r#"<msup><mi>x</mi><merror class="ltx_ERROR undefined"><mtext>\xyz</mtext></merror></msup>"#,
  ] {
    assert!(html.contains(part), "{part}\n{html}");
  }
}
