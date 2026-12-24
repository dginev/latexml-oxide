use crate::prelude::*;

pub(crate) mod text_lines;

/// The pseudocode bindings' line counter `line`, its ids within `algorithm` (Perl algorithmic.sty.ltxml:66). The packages
/// never touch that counter, so what the class or a later algorithm.sty makes of it stands (2107.07572, 2106.11863,
/// 1803.00667, 2410.12421; 1606.01289, 1811.05622, 1907.09236): ours comes at `\begin{document}` where there is none.
pub(crate) fn declare_algorithm_line_counter(line: &str) -> Result<()> {
  let ids = NewCounterOptions {
    idprefix: "alg",
    ..NewCounterOptions::default()
  };
  define_counter_ids("algorithm", "", Some(&ids))?;
  if is_defined("\\c@algorithm") {
    NewCounter!(line, "algorithm", idprefix => "l");
    return Ok(());
  }
  NewCounter!(line, "", idprefix => "l", idwithin => "algorithm");
  let unline = s!("UN{line}");
  for (list, counters) in [
    ("\\cl@algorithm", vec![line, &unline]),
    ("\\cl@UNalgorithm", vec![&unline]),
  ] {
    let mut resets: Vec<Token> = counters.into_iter().map(|ctr| T_CS!(ctr)).collect();
    resets.extend(
      lookup_tokens(list)
        .map(|tks| tks.unlist())
        .unwrap_or_default(),
    );
    assign_value(list, Tokens::new(resets), Some(Scope::Global));
  }
  DefPrimitive!("\\lx@algorithm@id@counter", {
    if !is_defined("\\c@algorithm") {
      NewCounter!("algorithm", "", idprefix => "alg");
    }
  });
  at_begin_document(Tokens!(T_CS!("\\lx@algorithm@id@counter")))?;
  Ok(())
}

LoadDefinitions!({
  // Perl: InputDefinitions('algorithm', type => 'sty', noltxml => 1);
  // For now, just load algorithm; it leverages floats, and it works
  InputDefinitions!("algorithm", noltxml => true, extension => Some(Cow::Borrowed("sty")));
});
