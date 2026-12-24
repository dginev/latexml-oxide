use crate::prelude::*;

// seqsplit.sty read as it is; `\seqsplit` alone is ours. Its `\SQSPL@scan` reads one undelimited argument at a time
// with `\futurelet`; a `$` among them opens a formula, whose reader ran past `\SQSPL@end` (2609.30783).
LoadDefinitions!({
  InputDefinitions!("seqsplit", noltxml => true, extension => Some(Cow::Borrowed("sty")));

  // The arguments as TeX reads them (a space skipped, a group without its braces), `\seqinsert` between two; a
  // formula is one of them.
  DefMacro!("\\seqsplit{}", sub[(sequence)] {
    let mut out: Vec<Token> = Vec::new();
    let mut tokens = sequence.unlist().into_iter();
    while let Some(token) = tokens.next() {
      let piece = match token.get_catcode() {
        Catcode::SPACE => continue,
        Catcode::BEGIN => group_body(&mut tokens),
        Catcode::MATH => formula(token, &mut tokens),
        _ => vec![token],
      };
      if !out.is_empty() {
        out.push(T_CS!("\\seqinsert"));
      }
      out.extend(piece);
    }
    Tokens::new(out)
  });
});

/// The tokens up to the brace that closes the group just opened.
fn group_body(tokens: &mut impl Iterator<Item = Token>) -> Vec<Token> {
  let mut depth = 1;
  tokens
    .take_while(|t| {
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => {},
      }
      depth > 0
    })
    .collect()
}

/// The formula `open` begins, through its closing `$`.
fn formula(open: Token, tokens: &mut impl Iterator<Item = Token>) -> Vec<Token> {
  let mut formula = vec![open];
  let mut depth = 0;
  for t in tokens {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ => {},
    }
    let closes = depth == 0 && t.get_catcode() == Catcode::MATH;
    formula.push(t);
    if closes {
      break;
    }
  }
  formula
}
