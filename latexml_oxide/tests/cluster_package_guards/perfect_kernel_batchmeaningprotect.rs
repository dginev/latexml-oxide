//! Red/green guard for batch MEANINGPROTECT: `\meaning` (and `\show`) of a kernel binding standing in for a command
//! the format made robust prints TeX's wrapper text `macro:->\protect \hat  ` (latex.ltx:13474-13477 `\MakeRobust`),
//! not the bare name Perl prints (OXIDIZED_DESIGN_DIVERGENCES #1221, KNOWN_PERL_ERRORS #1388). Repro
//! `expansion-primitives/meaning_of_a_robust_kernel_binding.tex`, pdflatex-checked: its rows compare `\meaning` with
//! the wrapper text by `\ifx`, byte for byte, so TeX and the conversion print the same `OK`s.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{error_count, warning_count};

const REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/expansion-primitives/meaning_of_a_robust_kernel_binding.tex"
);

/// `\meaning` of `\hat`, `\vec`, `\frac`, `\emph`, `\mbox` and a `\let` copy is the wrapper text; the format's inner
/// `\hat␣`, `\hbox` and `\overline` keep theirs, `\ifx` still tells `\hat` from `\check`; `\alpha` after a `\csname`
/// probe of `\alpha␣`, the ltcmd `\counterwithin` and the binding at `\overbrace␣` print no wrapper text. amsmath
/// v2.13's `#1>` scan of `\meaning\hat` (1306.1933, 1510.03229, 0906.5255) ends, as do current amsmath's of `\hat␣`
/// and an `\edef` of `\strip@prefix\meaning\hat`; `\show` prints the same text. Red: every robust row `BAD[\hat]`, the
/// old scan "Paragraph ended before \@tempb", 5 Errors. Without a robust format (`\hat␣` undefined: no dump, or a
/// pre-robust TeX Live) there is no wrapper to print: skipped visibly.
#[test]
fn meaning_of_a_robust_kernel_binding_is_the_wrapper_text() {
  let (log, xml) = super::convert(REPRO, true);
  if xml.contains("F: plain") {
    eprintln!(
      "SKIP meaning_of_a_robust_kernel_binding_is_the_wrapper_text: the format defines no `\\hat ` (not robust)"
    );
    return;
  }
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let para = |n: usize, body: &str| {
    assert_element(
      &xml,
      "para",
      &[&format!("xml:id=\"p{n}\"")],
      &format!("<para xml:id=\"p{n}\"><p>{body}</p></para>"),
    );
  };
  para(
    1,
    "<text font=\"typewriter\">M: hat OK vec OK frac OK emph OK mbox OK myhat OK hat  OK hbox OK overline OK</text>",
  );
  para(2, "<text font=\"typewriter\">I: same differ</text>");
  para(
    3,
    "<text font=\"typewriter\">U: alpha plain counterwithin plain inner plain</text>",
  );
  para(
    4,
    "Before. Kept. Old: protect. New: mathaccent. Stripped: <text font=\"typewriter\">\\protect \\hat  </text>",
  );
  para(5, "F: robust");
  assert!(
    log.contains("> \\hat=macro:->\\protect \\hat  \n"),
    "\\show\\hat prints the wrapper text:\n{log}"
  );
}

const HOOKS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/package-bindings/etoolbox_hooks_a_robust_kernel_binding.tex"
);

/// etoolbox's `\pretocmd`/`\apptocmd`/`\preto`/`\gappto` and xpatch's `\xpretocmd`/`\xapptocmd` on a binding whose
/// `\meaning` is the robust wrapper (`\sqrt`, `\emph`, `\hat`, `\raisebox`, `\textsuperscript`, `\hspace`, `\TeX`,
/// `\fbox`, `\underbrace`) hook it as TeX hooks `\protect \N␣`: every hook succeeds and its text lands where pdflatex
/// prints it; `\meaning` of a hooked `\makebox` is `[2]\protect \makebox␣`, the wrapper again after the group. Red:
/// round 0's `\expandonce\sqrt` is `\sqrt`, a self-call (3 recursion Errors and `Fatal:Stomach:Recursion`); base's
/// hooks all take the failure branch and drop `[XM]`, `[P]`, `[T]`; round 2 refused the locked `\TeX`'s global
/// `\gpreto` under an Info and dropped `[G]`.
#[test]
fn etoolbox_hooks_a_robust_kernel_binding_as_tex() {
  let (log, xml) = super::convert(HOOKS, true);
  if xml.contains("F: plain") {
    eprintln!(
      "SKIP etoolbox_hooks_a_robust_kernel_binding_as_tex: the format defines no `\\sqrt ` (not robust)"
    );
    return;
  }
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let para = |n: usize, body: &str| {
    assert_element(
      &xml,
      "para",
      &[&format!("xml:id=\"p{n}\"")],
      &format!("<para xml:id=\"p{n}\"><p>{body}</p></para>"),
    );
  };
  para(1, "H: ok ok ok ok ok ok ok");
  para(
    2,
    "A <Math mode=\"inline\" tex=\"\\sqrt{2}\" text=\"square-root@(2)\" xml:id=\"p2.m1\"><XMath><XMApp>\
     <XMTok meaning=\"square-root\"/><XMTok meaning=\"2\" role=\"NUMBER\">2</XMTok></XMApp></XMath></Math> B.",
  );
  para(3, "A <emph font=\"italic\"/>e.");
  para(
    4,
    "A <Math mode=\"inline\" tex=\"\\hat{x}\" text=\"hat@(x)\" xml:id=\"p4.m1\"><XMath><XMApp>\
     <XMTok name=\"hat\" role=\"OVERACCENT\" stretchy=\"false\">^</XMTok>\
     <XMTok font=\"italic\" role=\"UNKNOWN\">x</XMTok></XMApp></XMath></Math>.",
  );
  para(5, "A [XM]<text yoffset=\"1.0pt\">M</text>.");
  para(6, "A[P]<sup>s</sup> B\u{2003}C.");
  para(
    7,
    "A [G]<text class=\"ltx_TeX_logo\" cssstyle=\"letter-spacing:-0.2em; margin-right:0.2em\">T<text \
     cssstyle=\"font-variant:small-caps;font-size:120%;\" yoffset=\"-0.2ex\">e</text>X</text>[T].",
  );
  para(
    8,
    "A [Y]<text cssstyle=\"padding:3.0pt\" framecolor=\"#000000\" framed=\"rectangle\">M</text>.",
  );
  para(9, "W: hookedlocal");
  para(10, "F: robust");
}

const PATCHES: &str = include_str!(
  "../../../tools/perfect_kernel/repros/package-bindings/etoolbox_patches_a_hooked_robust_binding.tex"
);

/// Once a hook has made a robust binding the macro `[P]\protect \emph␣`, its body no longer reads back as itself
/// (`\emph␣` reads back as `\emph`), so `\patchcmd`, `\xpatchcmd` and `\ifpatchable` refuse it, as etoolbox's
/// `\etb@ifscanable` does, and so they refuse `\q r`; `\ifpatchable*` (no rescan) and plain bodies, nested `##1`
/// included, still patch. xpatch's `\xapptocmd` with a nonempty hook on a binding taking arguments, unhooked
/// (`\mbox`) or after `\xpretocmd` (`\frac`), is a counted Warning and the failure branch (TeX appends to the inner).
/// Red: round 2's `\patchcmd\emph` rebuilt a self-call, `Fatal:Stomach:Recursion`; base patched `\q r`.
#[test]
fn etoolbox_patches_a_hooked_robust_binding_as_tex() {
  let (log, xml) = super::convert(PATCHES, true);
  if xml.contains("F: plain") {
    eprintln!(
      "SKIP etoolbox_patches_a_hooked_robust_binding_as_tex: the format defines no `\\emph ` (not robust)"
    );
    return;
  }
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  assert_eq!(
    log.matches("\\xapptocmd cannot append to its body").count(),
    2,
    "{log}"
  );
  let para = |n: usize, body: &str| {
    assert_element(
      &xml,
      "para",
      &[&format!("xml:id=\"p{n}\"")],
      &format!("<para xml:id=\"p{n}\"><p>{body}</p></para>"),
    );
  };
  para(1, "H: fail fail fail ok ok ok fail ok fail fail fail");
  para(2, "A [P]<emph font=\"italic\">e</emph> B.");
  para(3, "C a[Z]b D 1[Z].");
  para(
    4,
    "A <Math mode=\"inline\" tex=\"[F]\\frac{1}{2}\" text=\"delimited-[]@(F) * (1 / 2)\" xml:id=\"p4.m1\"><XMath>\
     <XMApp><XMTok meaning=\"times\" role=\"MULOP\">\u{2062}</XMTok><XMDual><XMApp><XMTok meaning=\"delimited-[]\"/>\
     <XMRef idref=\"p4.m1.1\"/></XMApp><XMWrap><XMTok role=\"OPEN\" stretchy=\"false\">[</XMTok>\
     <XMTok font=\"italic\" role=\"UNKNOWN\" xml:id=\"p4.m1.1\">F</XMTok>\
     <XMTok role=\"CLOSE\" stretchy=\"false\">]</XMTok></XMWrap></XMDual><XMApp>\
     <XMTok mathstyle=\"text\" meaning=\"divide\" role=\"FRACOP\"/><XMTok fontsize=\"70%\" meaning=\"1\" \
     role=\"NUMBER\">1</XMTok><XMTok fontsize=\"70%\" meaning=\"2\" role=\"NUMBER\">2</XMTok></XMApp></XMApp>\
     </XMath></Math> B M C.",
  );
  para(5, "F: robust");
}
