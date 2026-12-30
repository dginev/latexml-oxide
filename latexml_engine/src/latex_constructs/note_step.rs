//! The step of a page's footnote counter, and a note's mark past the end of its table. A class that resets the counter on
//! every page — `\@addtoreset{footnote}{page}`, or `\setcounter{footnote}\z@` in `\footnoterule` (jpp.cls:983) — never
//! runs out of its marks; we have no pages, so a page ends here where the marks of one run out.

use latexml_core::{
  binding::counter::dialect::{label_stepped_counter, ref_step_counter, step_counter},
  util::radix,
};

use super::*;

/// `\@ctrerr` was reached in a note's mark: [`one_mark`]'s, global.
const PAST_THE_TABLE: &str = "lx_note_mark_past_the_table";
/// What `\@ctrerr` is while a note's mark is made ([`one_mark`]).
const MARK_PAST_THE_TABLE: &str = "\\lx@note@mark@past@the@table";

pub(super) fn load() -> Result<()> {
  // Perl's marks past the ninth, `**`, `*†` (latex_constructs.pool.ltxml:3071-3083 `\fnsymbol`), where TeX prints none
  DefMacro!(MARK_PAST_THE_TABLE, sub[_args] {
    const SYMBOLS: &[&str] = &["*", "†", "‡", "§", "¶", "‖", "**", "††", "‡‡"];
    assign_value(PAST_THE_TABLE, true, Some(Scope::Global));
    ExplodeText!(radix::radix_format_str(CounterValue!("footnote").value_of(), SYMBOLS))
  });
  Ok(())
}

/// Runs `make`, which sets a note's mark in each of its tags. LaTeX makes the mark once (`\protected@xdef\@thefnmark
/// {\thempfn}`, latex.ltx:17650), so a mark past the end of its table is one "Counter too large" here too, for all of them.
pub(super) fn one_mark<T>(make: impl FnOnce() -> Result<T>) -> Result<T> {
  let ctrerr = T_CS!("\\@ctrerr");
  let Some(meaning) = lookup_meaning(&ctrerr) else {
    return make();
  };
  let_i(&ctrerr, &T_CS!(MARK_PAST_THE_TABLE), Some(Scope::Local));
  let made = make();
  assign_meaning(&ctrerr, meaning, Some(Scope::Local));
  if past_the_table() {
    digest(ctrerr)?;
  }
  made
}

/// Has a mark reached `\@ctrerr` since this was last asked?
fn past_the_table() -> bool {
  let past = lookup_bool(PAST_THE_TABLE);
  if past {
    assign_value(PAST_THE_TABLE, false, Some(Scope::Global));
  }
  past
}

/// [`make_note_tags`] for a note with a text: its `refstep` is its begin's (`begin_object`), as the counter steps here
/// after the text (Perl latex_constructs.pool.ltxml:444-457), so what the text steps or labels is newer than the note.
pub(super) fn begun_note_tags(
  counter: &str,
  mark: Option<&Digested>,
  tag: Option<Cow<Digested>>,
) -> Result<SymHashMap<Stored>> {
  let mut props = make_note_tags(counter, mark, tag)?;
  if let Some(begun) = object_begun() {
    props.insert(REFSTEP, Stored::Int(begun));
  }
  Ok(props)
}

/// Steps the counter of a page's notes for one of them, and labels it (latex.ltx:17649, :17675 `\stepcounter\@mpfn`).
/// In [`one_mark`].
pub(super) fn step_page_note() -> Result<SymHashMap<Stored>> {
  if !page_restarts_notes() {
    return ref_step_counter("footnote", false);
  }
  step_counter("footnote", false)?;
  let stepped = CounterValue!("footnote").value_of();
  let mut offset = lookup_int("lx@footnotes@restarted");
  if mark_runs_past_the_table()? {
    end_page()?;
    if CounterValue!("footnote").value_of() < stepped {
      step_counter("footnote", false)?;
      offset += stepped - CounterValue!("footnote").value_of();
      assign_value("lx@footnotes@restarted", offset, Some(Scope::Global));
    }
  }
  // the ids go on counting: `footnote9` after `footnote8`, though its mark is the first again
  if offset != 0 {
    let id = CounterValue!("footnote").value_of() + offset;
    def_macro(
      T_CS!("\\@footnote@ID"),
      None,
      Tokens::new(Explode!(id)),
      Some(ExpandableOptions {
        scope: Some(Scope::Global),
        ..ExpandableOptions::default()
      }),
    )?;
  }
  label_stepped_counter("footnote", "footnote", false)
}

/// Does making the mark, as LaTeX typesets it (`\@makefnmark`'s `\hbox`, latex.ltx:17639), reach `\@ctrerr`? A discarded
/// run: a robust or `\protect`ed mark is executed (jpp.cls), and a size command in it sets its `\@currsize`, which
/// a full expansion under a raw class read without end (paper.cls, journal.cls: 1205.4738, 1204.4714, 1409.0597).
fn mark_runs_past_the_table() -> Result<bool> {
  let mark = TokenizeInternal!(r"\hbox{\thefootnote}");
  match digest_speculatively(mark, |_| lookup_bool(PAST_THE_TABLE))? {
    Some(run) if run.undone => Ok(run.read.unwrap_or(false)),
    // (not undone: the flag is set for real, and is taken back here)
    Some(run) => Ok(past_the_table() || run.read.unwrap_or(false)),
    // inside another discarded run (journals do not nest), which undoes this one with its own
    None => {
      digest(TokenizeInternal!(
        r"\begingroup\setbox\z@\hbox{\thefootnote}\endgroup"
      ))?;
      Ok(past_the_table())
    },
  }
}

/// Is `footnote` a counter that `page` resets (`\@addtoreset{footnote}{page}`)?
fn page_resets_notes() -> bool {
  lookup_tokens("\\cl@page")
    .is_some_and(|counters| counters.unlist_ref().contains(&T_CS!("footnote")))
}

/// Can the end of a page set the notes back: `page` resets them, or the class has a `\footnoterule` of its own?
fn page_restarts_notes() -> bool {
  page_resets_notes() || !x_equals(&T_CS!("\\footnoterule"), &T_CS!("\\lx@footnoterule"))
}

/// The end of a page as the notes meet it: LaTeX's output routine sets `\footnoterule` above them (`\@makecol`) and steps
/// `page` (`\@outputpage`). The page's number and its other counters stay: no page of ours has ended.
fn end_page() -> Result<()> {
  digest(TokenizeInternal!(
    r"\begingroup\setbox\z@\vbox{\footnoterule}\endgroup"
  ))?;
  if page_resets_notes() {
    digest(TokenizeInternal!(r"\setcounter{footnote}\z@"))?;
  }
  Ok(())
}
