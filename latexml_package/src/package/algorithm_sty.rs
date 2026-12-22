use crate::prelude::*;

/// The `algorithm` counter the pseudocode bindings hang their line ids on (Perl algorithmic.sty.ltxml:66,
/// algorithmicx.sty.ltxml:71). The packages never touch it, so a `\thealgorithm` the class or the document gave it
/// stands (siamart's "2.1", `\numberwithin{algorithm}{section}`: 2107.07572, 2106.11863, 1803.00667, 2410.12421).
pub(crate) fn declare_algorithm_id_counter() -> Result<()> {
  let kept = ["\\thealgorithm", "\\theHalgorithm"].map(|name| {
    let cs = T_CS!(name);
    let meaning = lookup_meaning(&cs);
    (cs, meaning)
  });
  NewCounter!("algorithm", "", idprefix => "alg");
  for (cs, meaning) in kept {
    if let Some(meaning) = meaning {
      assign_meaning(&cs, meaning, Some(Scope::Global));
    }
  }
  Ok(())
}

LoadDefinitions!({
  // Perl: InputDefinitions('algorithm', type => 'sty', noltxml => 1);
  // For now, just load algorithm; it leverages floats, and it works
  InputDefinitions!("algorithm", noltxml => true, extension => Some(Cow::Borrowed("sty")));
});
