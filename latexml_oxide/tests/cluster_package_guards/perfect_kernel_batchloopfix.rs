//! Red/green guards for batch LOOPFIX, run 397's alias-cycle loop Fatals (OXIDIZED_DESIGN_DIVERGENCES #1100): a binding
//! that called another user-level command by name, or aliased two unconditionally, where the real package keeps them
//! apart, so a class's or paper's own `\let`/`\def` closed a loop. Repros `tools/perfect_kernel/repros/package-bindings/
//! alias_cycle_*`. Each guard is one binding's code path: a delegation through a saved internal (apacite, slashed), an
//! alias under its package's test (amsmath), a dispatch kept to its own load (hyperref under revtex) and to its format
//! (hyperref), `\protected` commands (physics).
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The counts `(errors, warnings)` of `log`, which must hold no Fatal.
fn counts(log: &str) -> (usize, usize) {
  assert!(!log.contains("Fatal:"), "{log}");
  (error_count(log), warning_count(log))
}

/// apacite's citation forms call natbib's private copies (`\lx@natbib@citep`, …), so agujournal2018.cls:1140-1143's
/// `\let\cite\shortcite \let\citep\cite \let\citet\citeA` is no cycle (1909.02387, 2212.08776: 180 s timeouts).
#[test]
fn apacite_forms_survive_the_class_lets() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_apacite_shortcite_let_citep.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let p = concat!(
    r#"<p>Text <cite class="ltx_citemacro_citep">(<bibref bibrefs="k" separator=";" show="AuthorsPhrase1{}{}Year" "#,
    r#"yyseparator=",">"#,
    "\n          <bibrefphrase>, </bibrefphrase>\n        </bibref>)</cite> and ",
    r#"<cite class="ltx_citemacro_citet"><bibref bibrefs="k" separator=";" show="Authors Phrase1{}{}YearPhrase2" "#,
    r#"yyseparator=",">"#,
    "\n          <bibrefphrase>(</bibrefphrase>\n          <bibrefphrase>)</bibrefphrase>\n",
    "        </bibref></cite>.</p>"
  );
  assert!(xml.contains(p), "{xml}");
}

/// amsmath.sty:318-345 lets `\sum@` and its eleven siblings only while `\coprod` is still a `\mathchar`: an inlined
/// AmS-TeX `\def\sum{\DOTSB\sum@\slimits@}` keeps its own `\sum@` (math0612243, 0705.4126, math0112238: PushbackLimit).
#[test]
fn amsmath_keeps_an_inlined_amstex_sum() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_amsmath_inlined_amstex_sum.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let sum = concat!(
    "<XMApp>\n              <XMTok role=\"SUBSCRIPTOP\" scriptpos=\"post1\"/>\n",
    "              <XMTok mathstyle=\"text\" meaning=\"sum\" name=\"sum@\" role=\"SUMOP\" scriptpos=\"post1\">∑</XMTok>\n",
    "              <XMTok font=\"italic\" fontsize=\"70%\" role=\"UNKNOWN\">i</XMTok>\n            </XMApp>"
  );
  assert!(xml.contains(sum), "{xml}");
}

/// The revtex classes' hyperref preload leaves the kernel's `\refstepcounter` (its dispatch through `\H@refstepcounter`
/// is the document's own hyperref load's), so the shipped revtex 4.0 ltxutil.sty:682 `\let\H@refstepcounter
/// \refstepcounter` is no cycle (astro-ph0112270). The cleveref witnesses that need the dispatch load hyperref
/// themselves (2403.15855, 2207.13707).
#[test]
fn revtex_preload_leaves_ltxutil_refstepcounter_alone() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_revtex_ltxutil_h_refstepcounter.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let section = concat!(
    "<section inlist=\"toc\" xml:id=\"S1\">\n    <tags>\n      <tag>I.</tag>\n",
    "      <tag role=\"autoref\">section\u{a0}I</tag>\n      <tag role=\"refnum\">I</tag>\n",
    "      <tag role=\"typerefnum\">§I</tag>\n    </tags>\n",
    "    <title><tag close=\" \">I.</tag>A</title>\n    <toctitle><tag close=\" \">I</tag>A</toctitle>\n",
    "    <para xml:id=\"S1.p1\">\n      <p>x</p>\n    </para>\n  </section>"
  );
  assert!(xml.contains(section), "{xml}");
}

/// hyperref on a 2024-11-01 format leaves `\refstepcounter` alone (hyperref.sty:6658-6714), so a document's
/// `\let\H@refstepcounter\refstepcounter` is no cycle, alone or after cleveref, whose `\refstepcounter@noarg` is the
/// kernel's (2609.30372: Timeout:Recursion); hyperref's `hyperref/fixcleveref` plug still sets cleveref's label data,
/// which algorithmicx's `\ALG@step` reads (2403.15855), cleveref loaded before hyperref too, where the hook runs at
/// once (1811.08194, 1909.08399: only cleveref's own load-order Error, as pdflatex).
#[test]
fn hyperref_leaves_refstepcounter_to_the_kernel() {
  let section = |n: &str, cref: &str, title: &str| {
    format!(
      "<tags>\n      <tag>{n}</tag>\n      <tag role=\"autoref\">section\u{a0}{n}</tag>\n{cref}\
       \x20     <tag role=\"refnum\">{n}</tag>\n      <tag role=\"typerefnum\">§{n}</tag>\n    </tags>\n    \
       <title><tag close=\" \">{n}</tag>{title}</title>"
    )
  };
  let cref_section = concat!(
    "      <tag role=\"creftype\">section</tag>\n      <tag role=\"creftypecap\">Section</tag>\n",
    "      <tag role=\"creftypeplural\">sections</tag>\n      <tag role=\"creftypepluralcap\">Sections</tag>\n"
  );
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_hyperref_h_refstepcounter_let.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  for (n, title) in [("1", "Intro"), ("2", "Next")] {
    assert!(xml.contains(&section(n, "", title)), "{xml}");
  }
  for whole in [
    concat!(
      "<tags>\n          <tag>(1)</tag>\n",
      "          <tag role=\"autoref\">Equation\u{a0}1</tag>\n",
      "          <tag role=\"refnum\">1</tag>\n        </tags>"
    ),
    r#"<p>See <ref labelref="LABEL:s:a"/> and (<ref labelref="LABEL:e:a"/>).</p>"#,
    r#"<caption><tag close=": ">Figure 1</tag>Cap</caption>"#,
  ] {
    assert!(xml.contains(whole), "{xml}");
  }

  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_hyperref_cleveref_h_refstepcounter_let.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  for (n, title) in [("1", "Intro"), ("2", "Next")] {
    assert!(xml.contains(&section(n, cref_section, title)), "{xml}");
  }
  for whole in [
    "<tag>(1)</tag>\n          <tag role=\"autoref\">Equation\u{a0}1</tag>",
    "<tags>\n        <tag>Theorem 1</tag>",
    concat!(
      r#"See <ref labelref="LABEL:s:a" show="creftype~creflabel"/>, "#,
      r#"<ref labelref="LABEL:e:a" show="creftype~creflabel"/> and "#,
      r#"<ref labelref="LABEL:t:a" show="creftype~creflabel"/>.</p>"#
    ),
  ] {
    assert!(xml.contains(whole), "{xml}");
  }

  // Cleveref before hyperref: its own load-order Error only (pdflatex: 1 `!`); in both orders cleveref's typed step
  // `\refstepcounter[thm]{myc}` prints nothing (cleveref first, the base printed `thm]myc` with an undefined `\the[`).
  for (tex, errors) in [
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/package-bindings/hyperref_cleveref_algorithmic_label_data.tex"
      ),
      0,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/package-bindings/hyperref_after_cleveref_algorithmic_label_data.tex"
      ),
      1,
    ),
  ] {
    let (log, xml) = convert_with(tex, None);
    assert_eq!(counts(&log), (errors, 0), "{log}");
    assert!(!xml.contains("myc"), "{xml}");
    assert_eq!(
      log
        .matches("cleveref must be loaded after hyperref!")
        .count(),
      errors,
      "{log}"
    );
    assert!(xml.contains(&section("1", cref_section, "Intro")), "{xml}");
    for (n, labels) in [("1", " labels=\"LABEL:l:a\""), ("2", "")] {
      let line = format!(
        "<listingline{labels} xml:id=\"algx1.l{n}\"><tags>\n            <tag><text fontsize=\"80%\">{n}:</text></tag>\n\
         \x20           <tag role=\"autoref\">{n}</tag>\n            <tag role=\"refnum\">{n}</tag>\n          </tags>",
      );
      assert!(xml.contains(&line), "{xml}");
    }
    assert!(
      xml.contains(concat!(
        r#"See <ref labelref="LABEL:l:a" show="creftype~creflabel"/> and "#,
        r#"<ref labelref="LABEL:s:a" show="creftype~creflabel"/>.</p>"#
      )),
      "{xml}"
    );
  }
}

/// physics.sty's `\DeclareDocumentCommand`s are `\protected`, so `\pdv` in ifthen's `\equal` edef (algpseudocode's
/// `\Function`) stays itself, where it re-expanded inside its own helper (2001.08539, 2505.01628: PushbackLimit).
/// Slashed's `\lx@slashed` calls the kernel's `\not` saved at load, so an author's `\def\not#1{\slashed{#1}}` is no
/// cycle (2504.21590).
#[test]
fn physics_commands_are_protected_in_an_edef() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_physics_pdv_in_edef.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let head = concat!(
    r#"<text font="bold">function</text> <text font="smallcaps">augment</text>(<Math mode="inline" "#,
    r#"tex="\partialderivative{x}{y}" text="(partial-derivative@(y))@(x)" xml:id="algx1.l1.m1">"#,
    "\n          <XMath>\n            <XMDual>\n              <XMApp>\n                <XMApp>\n",
    "                  <XMTok meaning=\"partial-derivative\"/>"
  );
  assert!(xml.contains(head), "{xml}");
  assert!(
    xml.contains("<text font=\"bold\">end</text> <text font=\"bold\">function</text>"),
    "{xml}"
  );

  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/alias_cycle_slashed_author_not.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let p = concat!(
    r#"<p><Math mode="inline" tex="\not{p}" text="not-p" xml:id="p1.m1">"#,
    "\n        <XMath>\n          <XMTok font=\"italic\" name=\"not-p\" role=\"UNKNOWN\">p̸</XMTok>\n",
    "        </XMath>\n      </Math></p>"
  );
  assert!(xml.contains(p), "{xml}");
}

/// physics.sty's shorthands the binding lacked (`\vev` :590, `\acommutator` :204, `\fderivative` :495,
/// `\paulixmatrix` :665; the run-397 scan of its 165 commands), each its long form's semantics; the bare Pauli entries
/// fill the author's `\mqty(…)` as a 2×2 matrix.
#[test]
fn physics_shorthands_are_defined() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/physics_shorthands_defined.tex"
    ),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let tex: Vec<&str> = xml
    .split(" tex=\"")
    .skip(1)
    .map(|t| t.split('"').next().unwrap())
    .collect();
  assert_eq!(
    tex,
    [
      r"\expectationvalue{A}{0}",
      r"\anticommutator{a}{b}",
      r"\functionalderivative{F}{x}",
      r"\matrixquantity(\paulixmatrix)"
    ],
    "{xml}"
  );
  for meaning in [
    "expectation-value",
    "anticommutator",
    "functional-derivative",
    "matrix",
  ] {
    assert!(xml.contains(&format!("meaning=\"{meaning}\"")), "{xml}");
  }
  let cells: Vec<&str> = xml
    .split("<XMCell align=\"center\">\n                      <XMTok meaning=\"")
    .skip(1)
    .map(|t| t.split('"').next().unwrap())
    .collect();
  assert_eq!(cells, ["0", "1", "1", "0"], "{xml}");
}
