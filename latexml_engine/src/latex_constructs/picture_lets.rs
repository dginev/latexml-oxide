//! `{picture}` stands for latex.ltx's `\picture`, which runs `\@picture`; our environment does not. PiCTeX redefines
//! `\@picture` to `\let` LaTeX's `\put`, `\multiput`, `\frame` and `\linethickness` back inside a LaTeX picture:
//! prepicte.tex of 1987 (1805.09284, 1310.8338) and prepictex.tex:39-46 (1301.4518).

use latexml_core::definition::ExpansionBody;

use super::*;

/// Makes the `\let`s that the `\@picture` in force makes in its own body, in the picture's group. LaTeX's makes none, nor
/// do the copies of it that papers carry, so a document's own `\put` holds (math0102053, math0603468, 2306.07276).
pub(super) fn run_picture_lets() -> Result<()> {
  let Some(Stored::Expandable(defn)) = lookup_meaning(&T_CS!("\\@picture")) else {
    return Ok(());
  };
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return Ok(());
  };
  let body = body.clone();
  let primitive = T_CS!("\\let");
  reading_from_mouth(Mouth::default(), move || {
    unread(body);
    while let Some(token) = read_token()? {
      if token.defined_as(&primitive) {
        invoke_token(&token)?;
      }
    }
    Ok(())
  })
}
