//! Guards for FATALSOFT: a definition's parameters numbered as tex.web §476 numbers them, an Error each and the
//! conversion going on, where Perl stops with a Fatal (KNOWN_PERL_ERRORS #1462); the kernel's `\in@`, whose `\in@@` is
//! a valid definition when the text searched for holds a `#`; xargs's argument count read as a TeX number; hook code
//! whose `#` is not doubled.

use latexml::util::test::{
  assert_element, check_requirements, convert_with, error_count, warning_count,
};

macro_rules! repro {
  ($dir:literal, $name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $dir,
      "/",
      $name,
      ".tex"
    ))
  };
}

/// A `#` followed by anything but the next digit is "Parameters must be numbered consecutively": the digit TeX
/// expected is inserted and the token read again, a delimiter (`#2` → `#12`), a control sequence (`#\relax`) or the
/// next `#` (`##{` → `#2{`); a tenth parameter is "You already have nine parameters", dropped with its digit. A `#` made
/// by `\let` is read by its meaning, so `\P\P1` is two parameters, not one halved `#`. Each an Error, every `\meaning`
/// and the text as pdflatex's (witnesses 2412.11450, quant-ph0310101, 1711.06297).
#[test]
fn def_parameters_are_numbered_as_tex_numbers_them() {
  let (log, xml) = convert_with(
    repro!(
      "expansion-primitives",
      "def_parameters_numbered_consecutively"
    ),
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (15, 0), "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
  assert!(!log.contains("Lone #"), "{log}");
  assert_eq!(
    log
      .matches("Parameters must be numbered consecutively")
      .count(),
    14,
    "{log}"
  );
  assert_eq!(
    log.matches("You already have nine parameters").count(),
    1,
    "{log}"
  );
  let meanings: Vec<&str> = log
    .lines()
    .filter(|line| line.len() > 3 && line.starts_with('P') && line[2..].starts_with('='))
    .collect();
  assert_eq!(meanings, [
    "PA=macro:#12->[#1]",
    "PB=macro:#1#23->[#1|#2]",
    "PC=macro:#1#21->[#1|#2]",
    "PD=macro:#1a->[#1]",
    r"PE=macro:#1\relax ->[#1]",
    "PF=macro:#1#2#3#4#5#6#7#8#90->[#9]",
    "PG=macro:#1#2->[#1|#2]",
    "PH=macro:#10->[#1]",
    "PI=macro:#12->[#1]",
    r"PJ=\long macro:#1#23{->[#1|#2]{",
    "PK=macro:#1#2{->[#1]{",
    "PL=macro:#1#21->[#1]",
    "PM=macro:#1#2#32->[#1]",
    "PN=macro:#1#2->[#1|#2]",
    r"PO=macro:#1\relax ->[#1]",
  ]);
  assert_element(
    &xml,
    "p",
    &[],
    "<p>A[]x B[u—v]w C[u—]v D[z]y E[q]F[9 ]G [s—t] H[c] I[]J [s—]K L[m] M[u] N[a] O[s—t] P[q]</p>",
  );
}

/// The kernel's `\in@` (latex.ltx:12880, `\def\in@@##1#1{}`): a `#2` searched for makes `\in@@` the valid `#1#2`, a
/// `##` the one error pdflatex shows; Perl's older `\in@` made `#1#2#2#3` (witness 2412.11450).
#[test]
fn in_at_reads_one_parameter_after_the_searched_text() {
  let (log, xml) = convert_with(
    repro!(
      "expansion-primitives",
      "in_at_searches_for_a_parameter_token"
    ),
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  let error = r"Error:expected:#2 Parameters must be numbered consecutively in the definition of \in@@: ## read as #2";
  assert!(log.contains(error), "{log}");
  assert_element(&xml, "p", &[], "<p>AY BN CY DY</p>");
}

/// xargs reads its argument count as TeX reads a number (`\xargs@max=#2 `, xargs.sty:218-221, or LaTeX's
/// `\@argdef`): `[1 ]` is 1 in every declarator (witness 2207.03859, a `ParseIntError` Fatal). A count out of 0..9 is
/// xargs's "Illegal number, treated as zero" (:222-228), and a default above the count its "Illegal argument label"
/// (:115-124), the default ignored. Only `1`…`9` are labels (:137-141): `10`, `01` and `0` are no label, for xargs
/// "Illegal key or argument label" (:144-155), for us a keyval Warning (row XARGSILLEGALKEY).
#[test]
fn xargs_count_is_read_as_a_tex_number() {
  let (log, xml) = convert_with(
    repro!("package-bindings", "xargs_count_read_as_a_number"),
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (3, 3), "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
  let errors: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Error:"))
    .collect();
  assert_eq!(errors, [
    "Error:xargs:[10] Package xargs Error: Illegal number, treated as zero",
    "Error:xargs:1 Package xargs Error: Illegal argument label in optional arguments description",
    "Error:xargs:2 Package xargs Error: Illegal argument label in optional arguments description",
  ]);
  let unknown_keys: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Warning:undefined:Encountered unknown KeyVals key"))
    .collect();
  assert_eq!(unknown_keys, ["10", "01", "0"].map(|key| format!(
    "Warning:undefined:Encountered unknown KeyVals key '{key}' with prefix 'KV' not defined in 'xargs', were you \
     perhaps using \\setkeys instead of \\setkeys*?"
  )));
  assert_element(
    &xml,
    "p",
    &[],
    r#"<p>A[u] B[d—v] C[w—e] D(p—q) E¡r¿ Ff—s G<text font="bold">t</text>:body. H[h]x I[y] J[k] K[l] L[m]</p>"#,
  );
}

/// latexml.sty's `package/lltjfont/after` hook redefines `\fontfamily` as `\edef\f@family{#1}`: hook code is not
/// halved, so a `##1` there made the family the literal `#1` (pdflatex's "Illegal parameter number"), and
/// `\fontfamily{cmtt}\selectfont` lost the typewriter font (kksymbols-doc). The 10 Warnings are jlreq's b5 notice and
/// 9 "Missing number" (as batch56 pins them), none this hook's. Without luatexja the hook never fires, so the test
/// skips visibly where the TeX tree lacks a file it loads.
#[test]
fn lltjfont_hook_fontfamily_keeps_its_family() {
  if !check_requirements(&[
    "jlreq.cls",
    "KKsymbols.sty",
    "lltjfont.sty",
    "luatexja-adjust.sty",
  ]) {
    return;
  }
  let (log, xml) = convert_with(
    repro!(
      "package-bindings",
      "lltjfont_hook_fontfamily_keeps_its_family"
    ),
    Some("[rawstyles,rawclasses,luatex]latexml.sty"),
  );
  let missing_number = log
    .matches("Warning:expected:<number> Missing number")
    .count();
  assert_eq!(
    (error_count(&log), warning_count(&log), missing_number),
    (0, 10, 9),
    "{log}"
  );
  assert!(
    log.contains("Class jlreq Warning: The option `b5' means"),
    "{log}"
  );
  assert!(log.contains("FAM=[zzz]"), "{log}");
  let doc = roxmltree::Document::parse(&xml).expect("parse the XML");
  let typewriter: Vec<&str> = doc
    .descendants()
    .filter(|node| node.has_tag_name("text") && node.attribute("font") == Some("typewriter"))
    .map(|node| node.text().unwrap_or_default())
    .collect();
  assert_eq!(typewriter, ["mono", "tt"], "{xml}");
}
