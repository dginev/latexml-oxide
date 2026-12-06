//! QA47RB (row QA47R): pdfTeX's `\showstream` register, which expl3 aliases `\tex_showstream:D` and `\iow_show:n`
//! (lthooks' `\ShowHook`) writes to, and which sends `\show`/`\showtokens` to an open `\openout` stream; a family
//! register's value and a font identifier read with full expansion, as tex.web §577 `scan_font_ident` reads them; the
//! kernel's parameters read whatever a document made of their names.
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Every row once, in-process: exact counts and log lines, then the whole elements. Each row is a distinct path: the
/// register and expl3's dumped alias (`\ShowHook` to the terminal, `\the\showstream` = expl3's `\c_term_iow`); the
/// `\show` commands and `\ShowHook` into an open stream, read back; a family register reached through `\csname`, a
/// macro, `\expandafter`, and a macro naming a font; a `\protected` macro naming a font, for the family registers
/// (core) and `read_font_ident` (engine); `\showstream`, `\everyeof` and `\errhelp` read at their address whatever
/// their names mean; an undefined control sequence dropped before a font identifier (core and engine); etex's
/// `\fontcharwd` reading a `<font>`.
#[test]
fn batchqa47rb_showstream_and_family_value_rows() {
  type Row<'a> = (
    &'a str,
    &'a str,
    usize,
    &'a [&'a str],
    &'a [(&'a str, &'a str, &'a str)],
  );
  const ROWS: &[Row] = &[
    // red on CREFPREFIXbase: 13 errors, 10 warnings, `\tex_showstream:D` and the hook's description typeset
    (
      "show_hook_needs_showstream",
      include_str!(
        "../../../tools/perfect_kernel/repros/macro-state/show_hook_needs_showstream.tex"
      ),
      0,
      &[],
      &[("p", "xml:id=\"p1.1\"", "<p xml:id=\"p1.1\">xy [16]</p>")],
    ),
    // red on CREFPREFIXbase: 12 errors, 10 warnings, the stream empty (`<verbatim xml:id="p2.1"/>`)
    (
      "show_commands_write_to_an_open_showstream",
      include_str!(
        "../../../tools/perfect_kernel/repros/macro-state/show_commands_write_to_an_open_showstream.tex"
      ),
      0,
      &[],
      &[(
        "verbatim",
        "xml:id=\"p2.1\"",
        "<verbatim font=\"typewriter\" xml:id=\"p2.1\">-&gt; The hook \u{2019}h\u{2019}:\n&gt; Code chunks:\n&gt;     \
         ---\n&gt; Document-level (top-level) code (executed last):\n&gt;     -&gt; A\n&gt; Extra code for next \
         invocation:\n&gt;     ---\n&gt; Rules:\n&gt;     ---\n&gt; Execution order:\n\n&gt;     ---\n\n&gt; \
         \\foo=macro:\n#1-&gt;b#1r\n\n&gt; ab c\n</verbatim>",
      )],
    ),
    // red on CREFPREFIXbase: "1 C 1 A", "D" lost, "E macro:->\x ."
    (
      "family_register_value_expanded",
      include_str!(
        "../../../tools/perfect_kernel/repros/fonts-nfss/family_register_value_expanded.tex"
      ),
      0,
      &[],
      &[(
        "p",
        "xml:id=\"p1.1\"",
        "<p xml:id=\"p1.1\">C\nA\nD\nE\nselect font cmr10.</p>",
      )],
    ),
    // red on QA47RB r0: 7 errors, 3 warnings, "A“protected macro:-¿“x . … Cblank space . =‘- =‘a D0.0.nullfont. EN."
    (
      "font_identifier_protected_macro",
      include_str!(
        "../../../tools/perfect_kernel/repros/fonts-nfss/font_identifier_protected_macro.tex"
      ),
      0,
      &[],
      &[(
        "p",
        "xml:id=\"p1.1\"",
        "<p xml:id=\"p1.1\">Aselect font cmr10.\nBselect font cmr10.\nCselect font cmr10.\nD45.97.cmr10.\nEY.</p>",
      )],
    ),
    // red on QA47RB r1: "Jk lE mn ZoZ" (the default, or `\toks0`'s list), the stream empty, "\errmessage M";
    // on r0: 2 warnings ("\showstream is not a register"), then Fatal (a panic at the `\scantokens` end)
    (
      "kernel_parameter_read_whatever_its_name_means",
      include_str!(
        "../../../tools/perfect_kernel/repros/macro-state/kernel_parameter_read_whatever_its_name_means.tex"
      ),
      1,
      &["Error:errmessage:\\errmessage M: H"],
      &[
        (
          "p",
          "xml:id=\"p1.1\"",
          "<p xml:id=\"p1.1\">XS\nJk\nQlE\nmn\nQoZ\nh\ni</p>",
        ),
        (
          "verbatim",
          "xml:id=\"p2.1\"",
          "<verbatim font=\"typewriter\" xml:id=\"p2.1\">&gt; \\relax=\\relax\n\n&gt; a\n</verbatim>",
        ),
      ],
    ),
    // red on QA47RB r1: 3 errors ("Missing font identifier: \undefb"), "A“undefaB45\undefbC."
    (
      "font_identifier_skips_undefined_cs",
      include_str!(
        "../../../tools/perfect_kernel/repros/fonts-nfss/font_identifier_skips_undefined_cs.tex"
      ),
      2,
      &[
        "Error:undefined:\\undefa The token T_CS[\\undefa] is not defined.",
        "Error:undefined:\\undefb The token T_CS[\\undefb] is not defined.",
      ],
      &[(
        "p",
        "xml:id=\"p1.1\"",
        "<p xml:id=\"p1.1\">Aselect font cmr10B45C.</p>",
      )],
    ),
    // red on QA47RB r1: 1 warning, "A7.5pt‘A. B7.5pt‘A. C7.50002pt. D7.5pt‘A."
    (
      "fontchar_reads_font_identifier",
      include_str!(
        "../../../tools/perfect_kernel/repros/fonts-nfss/fontchar_reads_font_identifier.tex"
      ),
      0,
      &[],
      &[(
        "p",
        "xml:id=\"p1.1\"",
        "<p xml:id=\"p1.1\">A7.50002pt. B7.50002pt. C0.0pt.\nD0.0pt.</p>",
      )],
    ),
  ];
  for (name, tex, errors, log_lines, elements) in ROWS {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    assert_eq!(error_count(&log), *errors, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), 0, "{name}: warnings\n{log}");
    for line in *log_lines {
      assert!(
        log.lines().any(|l| l.contains(*line)),
        "{name}: no log line {line:?}\n{log}"
      );
    }
    for (tag, attrs, element) in *elements {
      assert_element(&xml, tag, &[attrs], element);
    }
  }
}
