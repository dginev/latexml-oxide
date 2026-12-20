//! Red/green guard for batch AMSTHMCOPYQED: a class copy of amsthm's `{proof}` that the binding's lock refuses
//! (OXIDIZED_DESIGN_DIVERGENCES #596) still has its begin and end code run for their effects around the binding's
//! proof (`replay_class_environment_begin`/`_end`, sect05.rs): asl.cls:5261-5274 saves `\qedsymbol` as
//! `\oldqedsymbol` and restores it globally, so a proof's `\renewcommand\qedsymbol{\oldqedsymbol~…}` is defined and
//! ends with the proof (2108.03574). Repro `tools/perfect_kernel/repros/package-bindings/
//! amsthm_proof_copy_code_runs_for_its_effects.tex`.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{convert_with, error_count, warning_count};

/// pdflatex: "QED~(Lemma 2)" at the first proof's end (after `\qed`'s `\quad`), "QED" at the second's,
/// `\qedsymbol` restored after each: the copy's save and restore (7f4882e6ca0: Error:undefined:\oldqedsymbol) and,
/// the class being signature-routed, its own `\qedsymbol` (batch AMSTHMMARKS; MAIN1407: the binding's ∎).
#[test]
fn proof_copy_code_runs_for_its_effects() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/amsthm_proof_copy_code_runs_for_its_effects.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id1\""],
    "<proof xml:id=\"id1\"><title class=\"ltx_runin\" font=\"italic\">Proof.</title><para xml:id=\"p1\"><p \
     xml:id=\"p1.1\"><text xml:id=\"p1.1.1\">Body one.<text xml:id=\"p1.1.1.1\"/> \u{2003}<text \
     xml:id=\"p1.1.1.2\">QED\u{a0}(Lemma 2)</text></text></p></para></proof>",
  );
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id2\""],
    "<proof xml:id=\"id2\"><title class=\"ltx_runin\" font=\"italic\">Proof.</title><para xml:id=\"p3\"><p \
     xml:id=\"p3.1\"><text xml:id=\"p3.1.1\">Body two.<text xml:id=\"p3.1.1.1\"/> \u{2003}<text \
     xml:id=\"p3.1.1.2\">QED</text></text></p></para></proof>",
  );
  for (id, label) in [("p2.1", "After one"), ("p4.1", "After two")] {
    assert_element(
      &xml,
      "p",
      &[&format!("xml:id=\"{id}\"")],
      &format!(
        r#"<p xml:id="{id}">{label}: <text font="typewriter" xml:id="{id}.1">macro:-&gt;QED</text>.</p>"#
      ),
    );
  }
}
