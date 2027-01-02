//! autonum.sty binding (no Perl binding). OXIDIZED_DESIGN_DIVERGENCES #895.
//!
//! autonum numbers only the equations a reference names: its `\ref`/`\eqref`/`\cref` record the labels they name in
//! the aux file (autonum.sty:330-345), and on the next run its display environments, renewed at `\begin{document}`
//! (:127-140, :186-280), drop the numbers of the rest. A single pass has no earlier run to read. Raw-loaded, its
//! renewals also reach only the environments a binding does not lock: `{split}`'s ran inside our locked `{align}`, whose
//! own renewal — the one that restores `\label` at its end (`\autonum@restoreSubcommands`) — never did, so the display's
//! `\label` was left global and every later `\label` failed ("\lx@ams@display@outer@label undefined", the label lost:
//! 1905.00606). The binding loads autonum's packages and options and leaves the displays to amsmath's binding: every
//! equation keeps its number, as without autonum.
use latexml_package::{
  prelude::*,
  shipped_class::{class_code, shipped_copy_text},
};

/// Does the `autonum.sty` TeX reads make `\[…\]` a display again (autonum.sty:132-134)? Some papers ship the file without
/// those lines, and their own `\[` then stays: 1605.06420, 1605.06423, 1709.09216, 1806.07788 (set in a hook before),
/// 1809.09505, 1910.04102, 1912.07104, 2007.14845, 2203.15945, 2311.02019. (`\def\[##1\]` at :357 is never run.)
fn renews_display_brackets() -> Result<bool> {
  static UNREAD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\iffalse\b.*?\\(?:else|fi)\b|\\endinput\b.*").unwrap());
  static RENEWS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\def\s*\\\[\s*#1\s*\\\]").unwrap());
  Ok(
    shipped_copy_text("sty")?
      .is_none_or(|text| RENEWS.is_match(&UNREAD.replace_all(&class_code(&text), ""))),
  )
}

LoadDefinitions!({
  // autonum.sty:17-25, with its :20-22: etextools is loaded and etoolbox's `\forlistloop` put back. Without that etextools'
  // own `\forlistloop` broke translations.sty:1129's `\dolistloop` hook, an Extra `\fi` taking the next begin-document
  // chunk (simpler-wick, tikz-feynman).
  RawTeX!(r"\PassOptionsToPackage{hypertexnames=false}{hyperref}");
  RequirePackage!("etoolbox");
  Let!("\\autonum@etoolbox@forlistloop", "\\forlistloop");
  RequirePackage!("etextools");
  Let!("\\forlistloop", "\\autonum@etoolbox@forlistloop");
  RequirePackage!("amsmath");
  RequirePackage!("textpos", options => vec![String::from("absolute")]);
  RequirePackage!("letltxmacro");
  // autonum.sty:257-283: its display `\label` empties `\df@label` before amsmath's `\label@in@display`, so a second
  // label replaces the first with no "Multiple \label's" (2606.31769, 2606.10944).
  assign_value(
    latexml_engine::latex_constructs::MULTIPLE_LABELS_SILENT,
    true,
    Some(Scope::Global),
  );
  // autonum.sty:127-133: `\[…\]` is a display again at `\begin{document}`, whatever the author made of it before
  // (`\renewcommand{\[}{\left\[}`, 2211.02954); what is set after it in the hook wins (2304.11251, 2502.06996). Its
  // `{equation}` would print the number autonum drops, so it is amsmath's (amsmath.sty:2950-2951).
  if renews_display_brackets()? {
    RawTeX!(r"\AtBeginDocument{\def\[{\begin{equation*}}\def\]{\end{equation*}}}");
  }
  // autonum.sty:127-133, 176-183: each display environment it renews is kept as `<env>+`, the environment as amsmath
  // left it (`\newenvironment{#1+}[#2]{\csuse{autonum@#1Old}}{\csuse{autonum@end#1Old}}`): 1405.2249's `{align+}`.
  // A constructor (`\begin{equation}`) is aliased as one, a macro pair (`\align`/`\endalign`) as a pair.
  // autonum.sty:302-322: `\autonum@generatePatchedReference{cmd}` makes a reference command mark the labels it names,
  // for a document's own reference commands too (2211.09537's `\autonum@generatePatchedReference{autoref}`). Every
  // equation keeps its number here, so a reference marks nothing and the command stays as it is.
  DefMacro!("\\autonum@generatePatchedReference{}", "");
  DefMacro!("\\autonum@generatePatchedReferenceCSL{}", "");
  DefMacro!("\\autonum@generatePatchedReferenceGeneral{}{}", "");
  for env in [
    "equation", "gather", "multline", "flalign", "align", "alignat", "split",
  ] {
    let (constructor, end) = (s!("\\begin{{{env}}}"), s!("\\end{{{env}}}"));
    if is_defined(&constructor) {
      Let!(T_CS!(s!("\\begin{{{env}+}}")), T_CS!(constructor));
      Let!(T_CS!(s!("\\end{{{env}+}}")), T_CS!(end));
    } else if is_defined(&s!("\\{env}")) {
      Let!(T_CS!(s!("\\{env}+")), T_CS!(s!("\\{env}")));
      Let!(T_CS!(s!("\\end{env}+")), T_CS!(s!("\\end{env}")));
    }
  }
});
