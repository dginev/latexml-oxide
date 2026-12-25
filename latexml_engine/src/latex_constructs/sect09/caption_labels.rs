//! Which `\label` in a caption's text is the caption's own (Perl latex_constructs.pool.ltxml:3178-3190 takes any). In
//! `\caption{Door\uselist\label}` (subfigure.sty's documentation, 4.7.4; 1404.5770) it is a macro's argument, whose key
//! the macro gives; read as the caption's, it took the scan's own end mark (KNOWN_PERL_ERRORS #1658).

use super::*;

/// One step of `\@hack@caption@`'s scan: `text` ends before a `\label` that `rest` follows, or before the scan's end mark
/// when `rest` is empty. The call that comes next: the caption, the label's own macro, or the scan past a `\label` left
/// in the text.
pub(super) fn scan_step(
  captype: Tokens,
  short: Tokens,
  before: Tokens,
  text: Tokens,
  rest: Tokens,
) -> Result<Tokens> {
  let rest = rest.unlist();
  let (next, keeps_label) = if rest.is_empty() {
    (T_CS!("\\lx@caption@nolabel"), false)
  } else if key_follows(&rest) {
    (T_CS!("\\@@@hack@caption@"), false)
  } else {
    (T_CS!("\\@hack@caption@"), true)
  };
  let mut call = vec![next];
  for arg in [captype, short] {
    call.push(T_BEGIN!());
    call.extend(arg.unlist());
    call.push(T_END!());
  }
  call.push(T_BEGIN!());
  call.extend(before.unlist());
  call.extend(text.unlist());
  if keeps_label {
    call.push(T_CS!("\\label"));
  }
  call.push(T_END!());
  call.extend(rest);
  call.push(T_CS!("\\endcaption"));
  Ok(Tokens::new(call))
}

/// Whether a braced key follows the `\label`, or the `[type]` of cleveref and hyperref and then one. A `[` without a key
/// after its `]` is text (`\uselist a\label [left panel]`).
fn key_follows(rest: &[Token]) -> bool {
  let opens_key = |token: &Token| token.group_step() > 0;
  let mut tokens = rest
    .iter()
    .skip_while(|token| is_space_or_implicit_space(token));
  match tokens.next() {
    Some(token) if opens_key(token) => return true,
    Some(token) if token.defined_as(&T_OTHER!("[")) => {},
    _ => return false,
  }
  let mut level = 0;
  let closed = tokens.any(|token| {
    level += token.group_step();
    level == 0 && token.defined_as(&T_OTHER!("]"))
  });
  closed
    && tokens
      .find(|token| !is_space_or_implicit_space(token))
      .is_some_and(opens_key)
}
