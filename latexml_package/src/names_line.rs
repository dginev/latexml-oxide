//! The names line a class prints call by call: autart.cls and imsart.sty set each `\author` where it stands, so what a
//! source types between the calls (", ", "and", `\and`) prints between the names. The creators carry the binding's
//! separator, and a run of separators alone is the line's, no paragraph of the body.
use crate::prelude::*;

/// The longest run read for a separator (", and~", spaced), past which it is text.
const SEPARATOR_MAX: usize = 16;

/// Reads the run after a names-line call: dropped where the separator query reads it as separators alone (line breaks
/// aside) and one of `ends` (the line's next call, or what ends the line) follows; else every token read is put back. A
/// blank line ends a run, and another may follow it (2204.00651's `, <blank line> \and\\`).
pub fn take_names_separator(ends: &[&str]) -> Result<()> {
  let line_break = T_CS!("\\\\");
  let part = |t: &Token| {
    matches!(
      t.get_catcode(),
      Catcode::SPACE | Catcode::LETTER | Catcode::OTHER | Catcode::ACTIVE
    ) || *t == line_break
      || x_equals(t, &T_CS!("\\and"))
  };
  let mut run: Vec<Token> = Vec::new();
  let mut next = read_token()?;
  while let Some(t) = next
    && run.len() < SEPARATOR_MAX
    && part(&t)
  {
    run.push(t);
    next = read_token()?;
  }
  let blank_line = next.is_some_and(|t| x_equals(&t, &T_CS!("\\par")));
  let ends_run = blank_line || next.is_none_or(|t| ends.iter().any(|cs| x_equals(&t, &T_CS!(*cs))));
  let printed: Vec<Token> = strip_linebreak_options(Tokens::new(run.clone()))
    .unlist()
    .into_iter()
    .filter(|t| *t != line_break)
    .collect();
  let empty = printed.iter().all(|t| t.get_catcode() == Catcode::SPACE);
  let separators = ends_run && !empty && separators_only(&Tokens::new(printed))?;
  if blank_line && (empty || separators) {
    take_names_separator(ends)?;
  }
  if let Some(t) = next {
    unread_one(t);
  }
  if !separators {
    unread(Tokens::new(run));
  }
  Ok(())
}
