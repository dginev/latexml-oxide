//! A `\label` in a listing's escape names its line's number, printed or not: `\lst@Init` makes `\@currentlabel`
//! `\thelstnumber` and `\@currentcounter` `lstnumber` (lstmisc.sty:1223-1229). Perl's line without a printed number has none,
//! and `\ref` gives the listing's. Repros `listings-algorithms/{attack_label_in_an_escape,listing_label}*` (1807.05030).
use super::invoke;
use crate::prelude::*;

/// Whether the line being read has its number, printed or made for a label: another label makes none.
const NUMBERED: &str = "LISTINGS_LINE_NUMBERED";

/// A line steps `lstnumber`, so a step or a `\@currentlabel` of an escape before it names nothing in it. `tags`: the
/// argument of its `\@lst@startline`, whose number is printed unless `\@lst@linenumber` stands for it.
pub(super) fn start_line(tags: Option<&Digested>) -> Result<()> {
  let printed = tags.is_some_and(|tags| tags.unlist().iter().any(is_number));
  assign_value(NUMBERED, printed, None);
  let at_start = T_CS!("\\lx@lst@currentlabel");
  if has_meaning(&at_start)
    && !(x_equals(&T_CS!("\\@currentlabel"), &at_start) && counter_is_the_lines())
  {
    let_i(
      &T_CS!("\\@currentlabel"),
      &T_CS!("\\lx@lst@line@number"),
      None,
    );
    let_i(
      &T_CS!("\\@currentcounter"),
      &T_CS!("\\lx@lst@line@counter"),
      None,
    );
  }
  Ok(())
}

fn is_number(item: &Digested) -> bool {
  match item.data() {
    DigestedData::Whatsit(whatsit) => {
      whatsit.borrow().get_definition().get_cs_name() != "\\@lst@linenumber"
    },
    _ => false,
  }
}

/// (a footnote's text in the escape has its own; latex.ltx:17664)
fn counter_is_the_lines() -> bool {
  x_equals(&T_CS!("\\@currentcounter"), &T_CS!("\\lx@lst@line@counter"))
}

/// Whether `\@currentlabel` is what a step of the engine left, `\the<counter>` unexpanded and global: with
/// [`counter_is_the_lines`], a footnote's or an equation's in the escape, closed since.
fn is_a_steps(current: &Token) -> bool {
  let Some(Stored::Expandable(label)) = lookup_meaning(current) else {
    return false;
  };
  match label.get_expansion() {
    Some(ExpansionBody::Tokens(body)) => {
      matches!(body.unlist_ref()[..], [the] if the.with_cs_name(|name| name.starts_with("\\the")))
    },
    _ => false,
  }
}

pub(super) fn define() -> Result<()> {
  // `\lst@Init`'s for a display. The line's step is made at its `\label`, not at every line; a listing in a listing's escape
  // finds `\label` wrapped already.
  RawTeX!(
    r"\protected\def\lx@lst@line@label{\lx@lst@number@line\lx@lst@label}%
\def\lx@lst@line@number{\thelstnumber}\def\lx@lst@line@counter{lstnumber}%
\def\lx@lst@init@labels{\let\@currentcounter\lx@lst@line@counter\let\lx@lst@currentlabel\@currentlabel
  \ifx\label\lx@lst@line@label\else\let\lx@lst@label\label\let\label\lx@lst@line@label\fi}"
  );
  // Makes the line's step for the label after it, as a raw `\refstepcounter` leaves one (`note_raw_refstep`), and names the
  // line its object, whose tags take the reference forms (`Document::take_raw_refstep_number`).
  DefConstructor!("\\lx@lst@number@line", sub[document, _args, props] {
    let Some(Stored::Int(serial)) = props.get("raw_refstep_serial") else {
      return Ok(());
    };
    let mut node = document.get_element();
    while let Some(line) = node {
      if document::get_node_qname(&line) == pin!("ltx:listingline") {
        document.adopt_step(*serial, StepKind::Raw, &line);
        break;
      }
      node = line.get_parent();
    }
  },
  sizer => 0,
  reversion => "",
  properties => {
    // The escape's own `\refstepcounter` or `\@currentlabel` is what its label names.
    let current = T_CS!("\\@currentlabel");
    let number = T_CS!("\\lx@lst@line@number");
    let own = x_equals(&current, &number)
      || (current_raw_refstep().is_none()
        && (x_equals(&current, &T_CS!("\\lx@lst@currentlabel")) || is_a_steps(&current)));
    if !(own && counter_is_the_lines()) {
      return Ok(stored_map!());
    }
    if lookup_bool(NUMBERED) {
      let_i(&current, &number, None);
      return Ok(stored_map!());
    }
    assign_value(NUMBERED, true, None);
    let tags = digest_text(Tokens::new(invoke(T_CS!("\\lx@make@tags"), vec![Tokens::new(
      ExplodeText!("lstnumber"),
    )])))?;
    let_i(&current, &number, None);
    note_raw_refstep("lstnumber", &stored_map!("tags" => Stored::Digested(tags),
      "refstep" => Stored::Int(note_event())));
    match current_raw_refstep() {
      Some(step) => stored_map!("raw_refstep_serial" => Stored::Int(step.serial)),
      None => stored_map!(),
    }
  });
  Ok(())
}
