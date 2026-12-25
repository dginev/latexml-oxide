//! `\edef\N{<front>\expandonce\N<back>}`, the definition behind etoolbox's `\appto` and `\preto` family
//! (etoolbox.sty:940-1000), without reading `\N`'s text back in.

use super::hooked_robust_inner;
use crate::prelude::*;

/// The meaning of `cs` where one expansion step of it is its replacement text.
fn plain_macro(cs: &Token) -> Option<Rc<Expandable>> {
  match lookup_meaning(cs) {
    Some(Stored::Expandable(defn)) if defn.plain_expansion().is_some() => Some(defn),
    _ => None,
  }
}

/// Whether `\expandonce\N`, `cs`, is the text of `\N` and nothing more.
fn joinable(cs: &Token) -> bool {
  cs.prov == 0
    && plain_macro(cs)
      .as_ref()
      .and_then(|defn| defn.plain_expansion())
      .is_some_and(|own_text| own_text.unlist_ref().iter().take(2).all(|t| t != cs))
    && hooked_robust_inner(cs).is_none()
}

/// The tokens that set `\N`, `cs`, to its text between `front` and `back` by `definer` (`\edef`, `\xdef`); `None` where
/// `\expandonce\N` is not simply that text.
pub(super) fn native_join(
  definer: Token,
  cs: Token,
  front: &Tokens,
  back: &Tokens,
) -> Option<Tokens> {
  joinable(&cs).then(|| {
    Tokens!(
      T_CS!("\\lx@etb@joined"),
      definer,
      cs,
      T_BEGIN!(),
      front.clone(),
      T_END!(),
      T_BEGIN!(),
      back.clone(),
      T_END!()
    )
  })
}

/// `\lx@etb@joined`, its texts expanded as `\edef` expands them. A binding run by them may have redefined `\N`.
pub(super) fn join(definer: Token, cs: Token, front: Tokens, back: Tokens) -> Result<()> {
  let mut text = front.unlist();
  match plain_macro(&cs) {
    Some(defn) => text.extend(
      defn
        .plain_expansion()
        .into_iter()
        .flat_map(Tokens::unlist_ref)
        .copied(),
    ),
    None => Error!(
      "unexpected",
      cs,
      s!("{cs} is no macro without arguments any more: what it held is lost")
    ),
  }
  text.extend(back.unlist());
  do_def(definer == T_CS!("\\xdef"), cs, Tokens!(), Tokens::new(text))
}
