//! TeX Penalties
//!
//! Core TeX Implementation for LaTeXML

use crate::prelude::*;

/// In a paragraph of a float, whose line breaks set its rows: what TeX lists there and a line can end at is listed.
pub(crate) fn in_float_paragraph() -> bool {
  lookup_mode() == pin!("horizontal") && lookup_bool("lx@in@float")
}

/// The empty box an undef primitive lists (Primitive.pm:74-76), with `props` in a paragraph of a float.
pub(crate) fn listed_in_float(reversion: Tokens, mut props: SymHashMap<Stored>) -> Digested {
  // (after a sub-float, a block here, the paragraph is in vertical mode)
  if !in_float_paragraph() && !(lookup_bool("lx@in@float") && mode_ends_with("vertical")) {
    props = SymHashMap::default();
  }
  props.insert("isEmpty", Stored::Bool(true));
  Digested::from(Tbox::new(pin!(""), None, None, reversion, props))
}

/// A penalty's properties (`line_breaks`).
pub(crate) fn penalty_props(value: i64) -> SymHashMap<Stored> {
  stored_map!("isPenalty" => true, "penalty" => Stored::Int(value))
}

/// The `n` of `\linebreak[n]`, where it is stated.
pub(crate) fn stated_priority(args: &[ArgWrap]) -> Option<i64> {
  match args.first() {
    Some(ArgWrap::Number(priority)) => Some(priority.value_of()),
    _ => None,
  }
}

/// `\linebreak[n]` (`sign` -1) and `\nolinebreak[n]`: in a paragraph of a float the penalty, before the glue that ends
/// the list (latex.ltx `\@no@lnbk`, `\@getpen`; `\@lowpenalty` 51, `\@medpenalty` 151, `\@highpenalty` 301).
pub(crate) fn line_penalty(cs: Token, sign: i64, priority: Option<i64>) -> Vec<Digested> {
  let value = match priority {
    Some(0) => 0,
    Some(1) => 51,
    Some(2) => 151,
    Some(3) => 301,
    _ => 10_000,
  };
  let mut reversion = vec![cs];
  if let Some(priority) = priority {
    reversion.push(T_OTHER!("["));
    reversion.extend(ExplodeText!(&priority.to_string()));
    reversion.push(T_OTHER!("]"));
  }
  let skip = peek_own_box()
    .filter(|item| in_float_paragraph() && item.get_property_bool("isSkip"))
    .and_then(|_| pop_own_box());
  let penalty = listed_in_float(Tokens::new(reversion), penalty_props(sign * value));
  [Some(penalty), skip].into_iter().flatten().collect()
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Penalties Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // Adding/removing penalties
  //----------------------------------------------------------------------
  // \penalty          c  adds a penalty to the current list.
  // \unpenalty        c  removes a penalty from the current list.
  // \lastpenalty      iq is 0 or the last penalty on the current list.
  // tex.web §1103: in vertical mode a penalty is a node of the list — `\vsplit` breaks at it (§974, a
  // `\penalty-10000` forces the break; short-math-guide's `\null\penalty-\@M` before each symbol list),
  // `\lastpenalty` reads it (§424) and `\unpenalty` removes it (the `\unkern` shape, tex_kern.rs). It is an
  // empty box, as Perl's undef primitive makes (TeX_Penalties.pool.ltxml:29, Primitive.pm `invoke`): it absorbs to
  // nothing. `\lastbox` is void at it (§1080): Perl's box was taken by `\lastbox`, so
  // `\loop \unskip\unpenalty\unskip\unpenalty \setbox0\lastbox \ifvoid0…` (caesar_book.cls:106-115 counting
  // title lines; sidenotes caesar_example) gained a box per iteration and never ended, in Perl too. Guard:
  // `box_primitives::{lastbox, vsplit}`.
  // In a paragraph of a float it is one too: a line can end there (`line_breaks`). In any other horizontal list and in
  // math it stays nothing, so `\lastpenalty` there is 0 where TeX gives the value (OXIDIZED_DESIGN_DIVERGENCES #419).
  DefPrimitive!("\\penalty Number", sub[(n)] {
    let value = n.value_of();
    if !mode_ends_with("vertical") && !in_float_paragraph() {
      return Ok(Vec::new());
    }
    let mut reversion = vec![T_CS!("\\penalty")];
    reversion.extend(ExplodeText!(&value.to_string()));
    let mut props = penalty_props(value);
    props.insert("isEmpty", Stored::Bool(true));
    Ok(vec![Digested::from(Tbox::new(pin!(""), None, None, Tokens::new(reversion), props))])
  });
  // Remove penalty, if last on LIST — never below the paragraph's start (tex.web §1105, `peek_own_box`).
  DefPrimitive!("\\unpenalty", {
    if peek_own_box().is_some_and(|item| item.get_property_bool("isPenalty")) {
      pop_own_box();
    }
  });
  // tex.web §424: the last item's penalty when it is one, else 0 (the `\lastkern` shape, tex_kern.rs).
  DefRegister!("\\lastpenalty" => Number::new(0), readonly => true,
  getter => {
    with_own_box_list(|list| {
      list
        .iter()
        .rev()
        .find(|item| !is_list_tail_transparent(item))
        .filter(|item| item.get_property_bool("isPenalty"))
        .and_then(|item| match item.get_property("penalty").as_deref() {
          Some(Stored::Int(value)) => Some(Number::new(*value)),
          _ => None,
        })
        .unwrap_or_else(|| Number::new(0))
    })
  });

  //======================================================================
  // values for various penalties
  //----------------------------------------------------------------------
  // \brokenpenalty    pi is the penalty added after a line ending with an hyphenated word.
  // \clubpenalty      pi is the penalty added after the first line in a paragraph.
  // \exhyphenpenalty  pi is the penalty for a line break after an explicit hyphen.
  // \floatingpenalty  pi is the penalty for insertions that are split between pages.
  // \hyphenpenalty    pi is the penalty for a line break after a discretionary hyphen.
  // \interlinepenalty pi is the penalty added between lines in a paragraph.
  // \linepenalty      pi is an amount added to the \badness calculated for every line in a
  // paragraph. \outputpenalty    pi holds the penalty from the current page break.
  // \widowpenalty     pi is the penalty added after the penultimate line in a paragraph.
  DefRegister!("\\brokenpenalty", Number!(100));
  DefRegister!("\\clubpenalty", Number!(150));
  DefRegister!("\\exhyphenpenalty", Number!(50));
  DefRegister!("\\floatingpenalty", Number!(0));
  DefRegister!("\\hyphenpenalty", Number!(50));
  DefRegister!("\\interlinepenalty", Number!(0));
  DefRegister!("\\linepenalty", Number!(10));
  DefRegister!("\\outputpenalty", Number!(0));
  DefRegister!("\\widowpenalty", Number!(150));
});
