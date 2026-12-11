//! Red/green guards for batch OMNIHOOK: OmniBus's environment autoloads (an unknown class's `{align}`,
//! `{subequations}`, `{split}`) run `\begin`'s hooks once. The trigger was the CS `\begin{align}`, which re-read
//! `\begin{align}` after loading amsmath, so the hooks ran twice; it is `\align` now, as Perl's `DefAutoload`, and
//! `\begin` fires an unfired trigger before its hooks (latex.ltx:15346-15364). Witness 2108.00037 (agujournal2019,
//! whose doubled `\BeforeBeginEnvironment{align}{\begin{linenomath}}` left a linenomath open). Each guard converts its
//! repro under `tools/perfect_kernel/repros/loader/`, pinned against pdflatex with article + amsmath.
use latexml::util::test::{convert_with, element_count, markup_text, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/loader/",
      $path
    ))
  };
}

/// The text of every `<p>`, in order: where the hooks' words land around the displays.
fn paragraphs(xml: &str) -> Vec<String> {
  xml_elements(xml, "p", &[])
    .iter()
    .map(|p| markup_text(p))
    .collect()
}

/// The `tex` of every display equation's whole formula, in order (an align row's `MathFork` formula), as escaped in
/// the XML.
fn display_formulas(xml: &str) -> Vec<String> {
  xml_elements(xml, "equation", &[])
    .iter()
    .filter_map(|eq| {
      let start = eq.find("<Math ")?;
      let tex = eq[start..].split("tex=\"").nth(1)?;
      Some(tex[..tex.find('"')?].to_string())
    })
    .collect()
}

/// `\BeforeBeginEnvironment`/`\AfterEndEnvironment` and the kernel's `env/align/before`/`after` hooks run once per
/// align, the first (the trigger) and the second, and both equations are kept (pdflatex "One. BEFORE HBEFORE a=b
/// AFTER HAFTER Two. BEFORE HBEFORE c=d AFTER HAFTER Three."; was "BEFORE HBEFORE BEFORE HBEFORE").
#[test]
fn unknown_class_align_runs_its_hooks_once() {
  let (log, xml) = convert_with(
    repro!("omnibus_align_autoload_runs_begin_hooks_once.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Warning:missing_file:lx_no_such_class"),
    "{log}"
  );
  assert_eq!(
    paragraphs(&xml),
    [
      "One. BEFORE HBEFORE",
      "AFTER HAFTER Two. BEFORE HBEFORE",
      "AFTER HAFTER Three."
    ],
    "{xml}"
  );
  assert_eq!(
    display_formulas(&xml),
    ["\\displaystyle a=b", "\\displaystyle c=d"],
    "{xml}"
  );
}

/// The load comes before `\begin`'s hooks, so etoolbox's `\AtBeginEnvironment{align}{\text{ATBEGIN}}` meets amsmath's
/// `\text` (0 errors, as pdflatex "BEFORE ATBEGIN a = bATEND"). Main gave "BEFORE BEFORE ATBEGIN", 0 errors (its
/// trigger loaded amsmath before the atbegin hook too); Perl, firing at `\align` inside the group, errs on `\text`.
#[test]
fn unknown_class_align_loads_amsmath_before_its_hooks() {
  let (log, xml) = convert_with(
    repro!("omnibus_align_autoload_loads_before_atbegin_hook.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Text before. BEFORE ATBEGIN", "Text after."],
    "{xml}"
  );
  assert_eq!(
    display_formulas(&xml),
    ["\\displaystyle a=b\\text{ATEND}"],
    "{xml}"
  );
}

/// agujournal2019's binding loads OmniBus, then amsmath: amsmath's `\align` replaces OmniBus's trigger, and
/// `\begin{align}` runs its hooks once with no warning (the `\begin{align}` trigger outlived the load: "BEFORE
/// BEFORE").
#[test]
fn omnibus_class_loading_amsmath_leaves_no_align_trigger() {
  let (log, xml) = convert_with(
    repro!("omnibus_class_loading_amsmath_keeps_no_align_trigger.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Text before. BEFORE", "AFTER Text after."],
    "{xml}"
  );
  assert_eq!(display_formulas(&xml), ["\\displaystyle a=b"], "{xml}");
}

/// `{subequations}` as the first ams environment, an align inside it, then a `{split}` in an equation: each hook
/// once (pdflatex "SBEFORE ABEFORE a=b (1a) c=d (1b) SAFTER"; was "SBEFORE SBEFORE ABEFORE ABEFORE"), and the
/// three formulas kept.
#[test]
fn unknown_class_subequations_runs_its_hooks_once() {
  let (log, xml) = convert_with(
    repro!("omnibus_subequations_split_autoload_run_hooks_once.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Text. SBEFORE", "ABEFORE", "SAFTER Middle.", "After."],
    "{xml}"
  );
  assert_eq!(
    display_formulas(&xml),
    [
      "\\displaystyle a=b",
      "\\displaystyle c=d",
      "\\begin{split}a&amp;=b\\\\&#10;&amp;=c\\end{split}"
    ],
    "{xml}"
  );
  assert_eq!(element_count(&xml, "equationgroup", &[]), 2, "{xml}");
}

/// `{split}` the first ams environment, inside an equation's group: amsmath, loaded there, stays loaded, and the
/// align after the equation runs its hook once (was "BEFORE BEFORE").
#[test]
fn unknown_class_split_first_then_align_runs_its_hook_once() {
  let (log, xml) = convert_with(
    repro!("omnibus_split_autoload_first_runs_hooks_once.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Text before.", "Text after. BEFORE", "End."],
    "{xml}"
  );
  assert_eq!(
    display_formulas(&xml),
    [
      "\\begin{split}a&amp;=b\\\\&#10;&amp;=c\\end{split}",
      "\\displaystyle x=y"
    ],
    "{xml}"
  );
}

/// The triggers that are no environment (`\mathbb`, `\mathfrak`, fired in math) load amsfonts as before; the align
/// after them runs its hook once (pdflatex "Set R and g then BEFORE a=b done."; was "BEFORE BEFORE").
#[test]
fn unknown_class_math_font_triggers_then_align_hook_once() {
  let (log, xml) = convert_with(
    repro!("omnibus_mathbb_trigger_then_align_hook_once.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_eq!(
    element_count(&xml, "XMTok", &["font=\"blackboard\""]),
    1,
    "{xml}"
  );
  assert_eq!(
    element_count(&xml, "XMTok", &["font=\"fraktur\""]),
    1,
    "{xml}"
  );
  assert_eq!(
    paragraphs(&xml),
    ["Set R and g then BEFORE", "done."],
    "{xml}"
  );
  assert_eq!(display_formulas(&xml), ["\\displaystyle a=b"], "{xml}");
}

/// B1: under OmniBus, after the document's `\usepackage{amsmath}`, `\split` is amsmath's, no longer an autoload
/// trigger: `\providecommand{\split}` leaves it (pdflatex 0 errors, the split kept; round 0 read the fired trigger's
/// stale `:autoload` mark as undefined, 3 errors and "SPLITCMDa&=b\\=c{}").
#[test]
fn unknown_class_providecommand_after_amsmath_keeps_split() {
  let (log, xml) = convert_with(
    repro!("omnibus_providecommand_split_after_amsmath_keeps_split.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_eq!(
    display_formulas(&xml),
    ["\\begin{split}a&amp;=b\\\\&#10;&amp;=c\\end{split}"],
    "{xml}"
  );
  assert_eq!(paragraphs(&xml), ["One.", "Two."], "{xml}");
}

/// B1 through `\newcommand`: the name is defined, so the definition is refused with Perl's `Info:ignore` (pdflatex's
/// "already defined" error, as for any defined name) and the split is kept (round 0: 3 errors, "SPLITCMD").
#[test]
fn unknown_class_newcommand_after_amsmath_keeps_split() {
  let (log, xml) = convert_with(
    repro!("omnibus_newcommand_split_after_amsmath_keeps_split.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Info:ignore:\\split Ignoring redefinition (\\newcommand)"),
    "{log}"
  );
  assert_eq!(
    display_formulas(&xml),
    ["\\begin{split}a&amp;=b\\\\&#10;&amp;=c\\end{split}"],
    "{xml}"
  );
}

/// P1: the ambient `\mathbb` trigger (tex.rs, amsfonts) is amsfonts' once amssymb loaded it, so
/// `\providecommand{\mathbb}{\mathbf}` keeps the blackboard R, as pdflatex (main and round 0: a bold R).
#[test]
fn providecommand_mathbb_after_amssymb_keeps_blackboard() {
  let (log, xml) = convert_with(
    repro!("providecommand_mathbb_after_amssymb_keeps_blackboard.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(element_count(&xml, "XMTok", &[]), 1, "{xml}");
  assert_eq!(
    element_count(&xml, "XMTok", &["font=\"blackboard\""]),
    1,
    "{xml}"
  );
}

/// No-regression row (the brief's): while the `\mathbb` trigger is unfired (no amssymb), it is undefined in LaTeX, so
/// the document's `\providecommand{\mathbb}{\mathbf}` defines it: a bold R, as pdflatex, and amsfonts is not loaded.
#[test]
fn providecommand_mathbb_unfired_trigger_defines_it() {
  let (log, xml) = convert_with(
    repro!("providecommand_mathbb_unfired_trigger_defines_it.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(element_count(&xml, "XMTok", &[]), 1, "{xml}");
  assert_eq!(element_count(&xml, "XMTok", &["font=\"bold\""]), 1, "{xml}");
  assert!(!log.contains("amsfonts"), "{log}");
}

/// S2: a `\let` copy of OmniBus's `\subjclass` trigger taken before ams_support loads re-reads the loaded
/// `\subjclass` and leaves it (`tex::def_autoload`'s guard); main and round 0 cleared it: Error:undefined:\subjclass.
/// pdflatex (amsart) 0 errors; the binding adds a classification per call, as Perl's ams_support.
#[test]
fn unknown_class_let_copy_of_trigger_reads_the_loaded_command() {
  let (log, xml) = convert_with(
    repro!("omnibus_let_copy_of_subjclass_trigger_reads_the_loaded_command.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  let classes: Vec<String> = xml_elements(&xml, "classification", &[])
    .iter()
    .map(|c| markup_text(c))
    .collect();
  assert_eq!(classes, ["Primary 11A", "Secondary 22B"], "{xml}");
}
