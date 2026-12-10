//! FINDFILEUTF8: a file name holding a non-ASCII character is matched against the binding registry by bytes. The
//! case-insensitive match sliced the requested name at a registry name's byte length, and a multi-byte character
//! astride that length panicked: `\documentclass[lettersize,journal，11pt]{IEEEtran}` (a full-width comma) with babel,
//! whose ProcessOptions asks for `babel-journal，11pt.tex` (2412.08441; Fatal, no output).
//! Repro: `tools/perfect_kernel/repros/package-bindings/nonascii_file_name_binding_lookup.tex`.

use super::perfect_kernel_batch46::{convert, error_count, warning_count};

/// Every request of a registry entry's byte length with a 2-, 3- or 4-byte character (`ß`, `，`, `😀`) astride the
/// name's end or at the `.` (offsets `len - width + 1` .. `len`) and a `.` elsewhere: no entry matches, in either
/// dispatcher. Distinct from the conversion below: the dispatchers' own matcher (`latexml_package::dispatch`,
/// `latexml_contrib::dispatch`), over every length the registries hold.
#[test]
fn nonascii_request_astride_every_registry_name_length() {
  let mut probed = 0;
  for (name, ext) in latexml_package::binding_names()
    .iter()
    .chain(latexml_contrib::binding_names())
  {
    let len = name.len() + 1 + ext.len();
    for wide in ["ß", "，", "😀"] {
      let width = wide.len();
      for at in name.len().saturating_sub(width - 1)..=name.len() {
        if at + width > len {
          continue;
        }
        // (a `.` in it, as both lookups ask for one before they scan: last, else first)
        let tail = len - at - width;
        let request = match (at, tail) {
          (_, 1..) => format!("{}{wide}{}.", "a".repeat(at), "a".repeat(tail - 1)),
          (1.., 0) => format!(".{}{wide}", "a".repeat(at - 1)),
          _ => continue,
        };
        assert_eq!(request.len(), len);
        assert!(
          latexml_package::dispatch(&request).is_none(),
          "{request} for ({name}, {ext})"
        );
        assert!(
          latexml_contrib::dispatch(&request).is_none(),
          "{request} for ({name}, {ext})"
        );
        probed += 1;
      }
    }
  }
  assert!(probed > 3000, "probed only {probed} requests");
}

/// The witness's shape through `FindFile` (`find_file_aux`'s registry scan): the class option with a full-width comma
/// that babel looks up as a language file, and `\IfFileExists` of a 2-byte and a 3-byte name, first character and
/// astride a name's length. pdflatex: 0 errors, "Hello. A no. B no. C no. D no. E no. K no. P no." The fallback folds
/// ASCII only, one row per fold family: full casefold (D `amßymb.sty`, E `amſsymb.sty`), simple lowercase (K, keyval
/// with U+212A KELVIN SIGN), where Perl's `/i` says "yes" (OXIDIZED_DESIGN_DIVERGENCES #1280, KNOWN_PERL_ERRORS #1429);
/// ASCII (P `Keyval.sty`): "yes" as in Perl, a no-regression row (kpathsea folds no system tree: pdflatex "no").
#[test]
fn nonascii_file_names_reach_findfile_without_panic() {
  let (log, xml) = convert(
    "\\documentclass[journal，11pt]{article}\n\\usepackage[english]{babel}\n\\begin{document}\nHello.\nA \
     \\IfFileExists{amsmaté.sty}{yes}{no}. B \\IfFileExists{，.sty}{yes}{no}. C \
     \\IfFileExists{babel-journal，11pt.tex}{yes}{no}. D \\IfFileExists{amßymb.sty}{yes}{no}. E \
     \\IfFileExists{amſsymb.sty}{yes}{no}. K \\IfFileExists{\u{212A}eyval.sty}{yes}{no}. P \
     \\IfFileExists{Keyval.sty}{yes}{no}.\n\\end{document}\n",
    false,
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  let para = xml
    .split("<para")
    .nth(1)
    .and_then(|p| p.split("</para>").next())
    .unwrap_or_default();
  let text = super::perfect_kernel_batch84b::text(&format!("<para{para}</para>"));
  let words: Vec<&str> = text.split_whitespace().collect();
  assert_eq!(
    words,
    [
      "Hello.", "A", "no.", "B", "no.", "C", "no.", "D", "no.", "E", "no.", "K", "no.", "P", "yes."
    ],
    "{xml}"
  );
}
