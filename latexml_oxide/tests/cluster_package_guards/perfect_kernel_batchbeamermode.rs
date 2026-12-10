//! Red/green guards for batch BEAMERMODE: beamer's `\mode<spec>` without a braced body, for a spec the presentation
//! does not match, skips whole lines up to one that is exactly a stop mark (beamerbasemodes.sty `\beamer@processline`;
//! Perl beamer.cls.ltxml:466-490). beamer-theme-albi 2.0's beamerthemeAlbi.sty:61-71 puts a second
//! `\NewDocumentCommand\Albiotherlogoslist` in a `\mode` / `<article>` block (TL 2026; batch54's
//! `usetheme_options_reach_the_theme`). The class options `handout` and `trans` set the mode (beamer.cls:127-129) that
//! every `<…>` of `\mode`, `\only` and `\alt` is read for, by beamerbasedecode.sty:76-130's rules.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Every input is pdflatex-checked: the article blocks of the document's preamble are skipped, whether `\mode` and
/// its spec share a line or not, up to an exact `\mode` line (a `\mode<all>` line is no stop) or `\begin{document}`;
/// a presentation block is kept; `\article` / `\common` switch as `\mode<article>` / `\mode<all>` ("P1 P2 P3 P4 P5 P6
/// Q"). In a package file the skipped block's `\NewDocumentCommand` does not clash ("L"). In the document, `\mode*`
/// and `\end{document}` lines stop the skip ("F", "H"). Red (0.8.1-rc1): "A1 A2 P3 A4 P5 A6 A7"; the package's 1
/// Error "Command '\Logos' already defined"; frames "F G H I". Repro beamer-modes/mode_article_block_is_skipped.
#[test]
fn beamer_mode_switch_skips_the_lines_of_another_mode() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/beamer-modes/mode_article_block_is_skipped.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p xml:id=\"p1.1\">P1 P2 P3 P4 P5 P6 Q</p>");

  let sty = "\\ProvidesPackage{lxmodes}\n\\NewDocumentCommand\\Logos{m}{L}\n\\mode\n<article>% keep\n\
             \\NewDocumentCommand\\Logos{m}{}\n\\mode\n<all>% keep\n\\endinput\n";
  let tex = "\\documentclass{beamer}\\usepackage{lxmodes}\n\\begin{document}\\begin{frame}\\Logos{x}\\end{frame}\\end{document}\n";
  let (log, xml) = convert_files_with(tex, &[("lxmodes.sty", sty)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p xml:id=\"p1.1\">L</p>");

  let tex = "\\documentclass{beamer}\n\\begin{document}\n\\begin{frame}F\\end{frame}\n\\mode<article>\n\
             \\begin{frame}G\\end{frame}\n\\mode*\n\\begin{frame}H\\end{frame}\n\\mode\n<article>\n\
             \\begin{frame}I\\end{frame}\n\\end{document}\n";
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("<p xml:id=").count(), 2, "{xml}");
  assert_element(&xml, "p", &["xml:id=\"p1.1\""], "<p xml:id=\"p1.1\">F</p>");
  assert_element(&xml, "p", &["xml:id=\"p2.1\""], "<p xml:id=\"p2.1\">H</p>");
}

/// Each row pdflatex-checked (0 `!`): under `[handout]` the `\mode<handout>` blocks run and the `\mode<beamer>` ones are
/// skipped, `\only<handout>` and `\alt<handout>` take their first branch, `\only<handout:0>` hides ("HPRHP OHAH");
/// `[trans]` and `[handout,trans]` (the last option wins, `\setkeys` order) give trans ("PPRPP ANZO"), no option beamer
/// ("PBRPB OBANZO"), and a class's `\LoadClass[handout]{beamer}` (beamerswitch.cls:164) handout. Red (0.8.1-rc1):
/// "HBRPB OBAH" in every row. Repro beamer-modes/mode_handout_option_sets_the_mode.
#[test]
fn handout_and_trans_options_set_the_mode() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/beamer-modes/mode_handout_option_sets_the_mode.tex"
  );
  let rows: [(&str, &str); 4] = [
    ("[handout]", "HPRHP OHAH"),
    ("[trans]", "PPRPP ANZO"),
    ("[handout,trans]", "PPRPP ANZO"),
    ("", "PBRPB OBANZO"),
  ];
  for (options, text) in rows {
    let tex = tex.replace(
      "\\documentclass[handout]{beamer}",
      &format!("\\documentclass{options}{{beamer}}"),
    );
    let (log, xml) = convert_files_with(&tex, &[], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{options}: {log}"
    );
    assert_element(&xml, "p", &[], &format!("<p xml:id=\"p1.1\">{text}</p>"));
  }
  let cls = "\\NeedsTeXFormat{LaTeX2e}\\ProvidesClass{lxhandout}\\LoadClass[handout]{beamer}\n";
  let tex = tex.replace(
    "\\documentclass[handout]{beamer}",
    "\\documentclass{lxhandout}",
  );
  let (log, xml) = convert_files_with(&tex, &[("lxhandout.cls", cls)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p xml:id=\"p1.1\">HPRHP OHAH</p>");
}

/// The decoder, pdflatex-checked (0 `!`) part by part: an action part (`alert@1`) leaves every slide, a bare overlay
/// is `beamer:` (`<0>` hides in beamer mode, not under handout), spaces are zapped, the first mode keyword hides unless
/// a matching part sets an overlay (`<handout|beamer:0>`, `<beamer:0|handout>`), a part for another mode alone leaves
/// every slide (`<handout:0| trans:0>`), `presentation` is every mode but article: "Z(ACDFL)" in beamer mode,
/// "Z(ACEGHJKL)" under `[handout]`. Red (0.8.1-rc1): "Z(ABDEGHIK)" for both. Repro
/// beamer-modes/overlay_spec_decode_by_mode.
#[test]
fn overlay_specs_are_decoded_for_the_mode() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/beamer-modes/overlay_spec_decode_by_mode.tex"
  );
  for (class, text) in [
    ("\\documentclass{beamer}", "Z(ACDFL)"),
    ("\\documentclass[handout]{beamer}", "Z(ACEGHJKL)"),
  ] {
    let tex = tex.replace("\\documentclass{beamer}", class);
    let (log, xml) = convert_files_with(&tex, &[], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    assert_element(&xml, "p", &[], &format!("<p xml:id=\"p1.1\">{text}</p>"));
  }
}
