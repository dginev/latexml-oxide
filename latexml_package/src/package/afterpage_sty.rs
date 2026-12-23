use std::cell::RefCell;

use latexml_core::stomach::digest_speculatively;
use rustc_hash::FxHashMap;

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // afterpage.sty:83-90 stores the body by `\gdef` (`##` halved) as `{#1\par}` and sets it once the page is out; Perl drops it
  // (afterpage.sty.ltxml:20). With no pages here, a body runs at once as if on the next page, and one met in a body waits a page
  // (OXIDIZED_DESIGN_DIVERGENCES #225; 2611.01701, 2611.40339).
  RawTeX!(r"\newif\iflx@afterpage@running
\newif\iflx@afterpage@second
\newcount\lx@afterpage@page \global\lx@afterpage@page\@ne
\newcount\lx@afterpage@offset
\newcount\lx@afterpage@target
\newcount\lx@afterpage@chain
\newcount\lx@afterpage@chains
\let\AP@\relax
\long\def\afterpage#1{%
  \iflx@afterpage@running\else
    \global\advance\lx@afterpage@chains\@ne \global\lx@afterpage@chain\lx@afterpage@chains\fi
  \expandafter\lx@afterpage@store\expandafter{\the\lx@afterpage@chain}{#1}%
  \let\reserved@a\lx@afterpage@wait
  \if@in@preamble\else\iflx@afterpage@running\else\let\reserved@a\lx@afterpage@first\fi\fi
  \reserved@a}
\long\def\lx@afterpage@store#1#2{\gdef\lx@afterpage@now{\lx@afterpage@set{#1}{#2}}}
\def\lx@afterpage@wait{%
  \ifx\AP@\relax\global\let\AP@\@empty\fi
  \expandafter\g@addto@macro\expandafter\AP@\expandafter{\lx@afterpage@now}}
\def\lx@afterpage@first{%
  \ifnum\lx@afterpage@page<\c@page\global\lx@afterpage@page\c@page\fi
  \lx@afterpage@run}
% a page's insertions end a paragraph only where none is open: the text goes on after them (`\AP@noindent`, :59-75)
\long\def\lx@afterpage@set#1#2{\global\lx@afterpage@chain#1 \lx@afterpage@open
  \ifvmode\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi{{#2\par}}{\begingroup#2\endgroup}%
  \lx@afterpage@close{#1}}
% the bodies in \lx@afterpage@now, on the page after \lx@afterpage@page; a page number the body sets holds
\def\lx@afterpage@run{\lx@afterpage@begin\lx@afterpage@now\lx@afterpage@end}
\def\lx@afterpage@begin{%
  \global\lx@afterpage@runningtrue
  \global\lx@afterpage@target\lx@afterpage@page \global\advance\lx@afterpage@target\@ne
  \global\lx@afterpage@offset\lx@afterpage@target \global\advance\lx@afterpage@offset-\c@page
  \global\c@page\lx@afterpage@target
  \iflx@afterpage@second\global\@firstcolumnfalse\fi}
\def\lx@afterpage@end{%
  \ifnum\c@page<\lx@afterpage@target\else\global\advance\c@page-\lx@afterpage@offset\fi
  \global\@firstcolumntrue
  \global\lx@afterpage@runningfalse}
% the next page, in two columns the next column, is what waits set on; the text goes on on that page (2611.41502 pins a float
% to `\value{page}+3`)
\def\lx@afterpage@turn{%
  \if@twocolumn
    \iflx@afterpage@second\global\lx@afterpage@secondfalse\global\advance\lx@afterpage@page\@ne
    \else\global\lx@afterpage@secondtrue\fi
  \else\global\advance\lx@afterpage@page\@ne\fi
  \ifnum\c@page<\lx@afterpage@page\global\c@page\lx@afterpage@page\fi
  \global\let\lx@afterpage@now\AP@ \global\let\AP@\relax}
\def\lx@afterpage@heading{%
  \iflx@afterpage@running\else\ifinner\else\ifx\AP@\relax\else\lx@afterpage@turn\lx@afterpage@run\fi\fi\fi}
\def\lx@afterpage@flush#1{\iflx@afterpage@running\else\ifx\AP@\relax\else\par\lx@afterpage@turns{#1}\fi\fi}
\AddToHook{cmd/appendix/before}{\lx@afterpage@flush{60}}
\let\lx@afterpage@bibliography\lx@bibliography@ends@frontmatter
\protected\def\lx@bibliography@ends@frontmatter{\lx@afterpage@flush{60}\lx@afterpage@bibliography}
\AtEndDocument{\lx@afterpage@flush{400}}");

  DefPrimitive!("\\lx@afterpage@turns{Number}", sub[(pages)] { set_waiting(pages.value_of()) });
  DefPrimitive!("\\lx@afterpage@trial{Number}", sub[(pages)] { turn_pages(pages.value_of()) });
  // Around a body: whether its chain has set something yet, in the text, at a heading or in a flush.
  DefPrimitive!("\\lx@afterpage@open", sub[_args] {
    assign_value("lx@afterpage@from", with_box_list(<[Digested]>::len) as i64, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@afterpage@close{Number}", sub[(chain)] {
    let from = lookup_int("lx@afterpage@from") as usize;
    // (a list grown shorter: the body ended the paragraph it was in)
    if with_box_list(|list| list.get(from..).map(<[Digested]>::to_vec))
      .is_none_or(|boxes| boxes.iter().any(sets_something))
    {
      assign_value(&shown(chain.value_of()), true, Some(Scope::Global));
    }
  });

  // A part, chapter, section, subsection or appendix (the chapters or sections after `\appendix`) turns the page of what waits.
  Let!("\\lx@afterpage@numbered@section", "\\@@numbered@section");
  Let!("\\lx@afterpage@unnumbered@section", "\\@@unnumbered@section");
  DefMacro!("\\@@numbered@section{}", sub[(unit)] { heading("\\lx@afterpage@numbered@section", unit) });
  DefMacro!("\\@@unnumbered@section{}", sub[(unit)] { heading("\\lx@afterpage@unnumbered@section", unit) });
});

/// `section`, the heading of a `unit`, behind the turn of a page where the unit turns one.
fn heading(section: &str, unit: Tokens) -> Result<Tokens> {
  let mut tokens = Vec::new();
  if matches!(
    unit.to_string().trim(),
    "part" | "chapter" | "section" | "subsection" | "appendix"
  ) {
    tokens.push(T_CS!("\\lx@afterpage@heading"));
  }
  tokens.extend([T_CS!(section), T_BEGIN!()]);
  tokens.extend(unit.unlist());
  tokens.push(T_END!());
  Ok(Tokens::new(tokens))
}

/// The bodies that wait in `\AP@`, each a call of `\lx@afterpage@set{chain}{body}`, with the number of its chain.
fn waiting() -> Result<Vec<(i64, Tokens)>> {
  let mut bodies = Vec::new();
  let Some(defn) = lookup_definition(&T_CS!("\\AP@"))? else {
    return Ok(bodies);
  };
  if let Some(ExpansionBody::Tokens(calls)) = defn.get_expansion() {
    let (mut call, mut depth, mut chain) = (Vec::new(), 0, None);
    for token in calls.unlist_ref() {
      call.push(*token);
      match token.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => continue,
      }
      if depth == 0 {
        match chain.take() {
          None => {
            let number = Tokens::new(call[2..call.len() - 1].to_vec()).to_string();
            chain = Some(number.parse().unwrap_or(0));
          },
          Some(number) => bodies.push((number, Tokens::new(std::mem::take(&mut call)))),
        }
      }
    }
  }
  Ok(bodies)
}

/// The value that says whether `chain` has set something.
fn shown(chain: i64) -> String { s!("lx@afterpage@shown@{chain}") }

/// The most pages a flush turns, and the most bodies a chain may have waiting. A chain is a waiting body, with the bodies it
/// calls `\afterpage` with, and theirs.
const LAST_PAGE: i64 = 400;
/// A chain that set nothing on this many pages only waits (2611.41502, 2611.15154: a check on every page).
const SILENT: i64 = 10;

/// What the pages turned have seen of a chain, by the page (0: none).
#[derive(Default)]
struct Chain {
  /// the page of its first setting, when it had set nothing before the flush
  first:      i64,
  last:       i64,
  last_float: i64,
  /// its words beside its floats, without digits, and whether they were others on another page
  words:      String,
  varies:     bool,
}

/// A chain that never ends: the last page it is run on, and whether a reader misses what it would set after that.
struct Endless {
  until:  i64,
  misses: bool,
}

thread_local! {
  /// The endless chains the flush has met, by number: what its trial learns, which the trial's rollback leaves.
  static ENDLESS: RefCell<FxHashMap<i64, Endless>> = RefCell::default();
}

fn is_near(last: i64, page: i64) -> bool { last > 0 && last + SILENT > page }

impl Chain {
  /// Note what a body set on `page`, `fresh` when its chain had set nothing.
  fn note(&mut self, page: i64, fresh: bool, floats: &[Digested], text: &[Digested]) {
    self.last = page;
    if fresh && self.first == 0 {
      self.first = page;
    }
    if !floats.is_empty() {
      self.last_float = page;
    }
    let mut words: String = text.iter().map(ToString::to_string).collect();
    words.retain(|c| !c.is_ascii_digit());
    if !words.trim().is_empty() {
      self.varies |= !self.words.is_empty() && self.words != words;
      self.words = words;
    }
  }

  /// This chain, still setting something on `page`, as one that never ends: it is run up to its last float, unless its
  /// floats never end either, and to its first setting. A running line's copies differ in numbers only: none is missed.
  fn endless(&self, page: i64) -> Endless {
    let floats_end = !is_near(self.last_float, page);
    Endless {
      until:  self.first.max(if floats_end { self.last_float } else { 0 }),
      misses: self.varies || !floats_end,
    }
  }
}

/// Set the bodies that wait, on `pages` pages at most, and on up to [`LAST_PAGE`] while a chain still sets something. A
/// trial, undone, first learns which chains never end (again without them: another may have ended by what they did).
fn set_waiting(pages: i64) -> Result<Vec<Digested>> {
  let mut trial = vec![T_CS!("\\lx@afterpage@trial"), T_BEGIN!()];
  trial.extend(Explode!(pages));
  trial.push(T_END!());
  let trial = Tokens::new(trial);
  ENDLESS.take();
  let mut known = 0;
  loop {
    // Inside another journal (the copy of an `\item[… \appendix]` label) there is no trial: they wait for the next flush.
    let Some(run) = digest_speculatively(trial.clone(), Digested::clone)? else {
      return Ok(Vec::new());
    };
    if !run.undone {
      return Ok(run.read.into_iter().collect());
    }
    let endless = ENDLESS.with_borrow(FxHashMap::len);
    if endless == known {
      break;
    }
    known = endless;
  }
  let boxes = turn_pages(pages)?;
  if ENDLESS.take().values().any(|chain| chain.misses) {
    Warn!(
      "ignore",
      "\\afterpage",
      s!(
        "A body still calls \\afterpage and sets something {LAST_PAGE} pages after the text: what it sets there is left out"
      )
    );
  }
  Ok(boxes)
}

/// Turn the pages of [`set_waiting`], an [`ENDLESS`] chain's up to its last: what the bodies set. The chains still setting
/// something on the last page, or with too many bodies waiting, join the endless ones.
fn turn_pages(pages: i64) -> Result<Vec<Digested>> {
  let mut chains: FxHashMap<i64, Chain> = FxHashMap::default();
  let mut set = Vec::new();
  let mut page = 0;
  let mut bodies = bodies_after(page)?;
  while !bodies.is_empty()
    && (page < pages
      || (page < LAST_PAGE
        && bodies.iter().any(|(number, _)| {
          chains
            .get(number)
            .is_some_and(|chain| is_near(chain.last, page))
        })))
  {
    page += 1;
    digest(Tokens!(
      T_CS!("\\lx@afterpage@turn"),
      T_CS!("\\lx@afterpage@begin")
    ))?;
    for (chain, body) in bodies {
      set.extend(set_body(
        chain,
        body,
        page,
        chains.entry(chain).or_default(),
      )?);
    }
    digest(T_CS!("\\lx@afterpage@end"))?;
    bodies = bodies_after(page)?;
    for (number, chain) in &chains {
      let waits = bodies
        .iter()
        .filter(|(waiting, _)| waiting == number)
        .count();
      if waits > LAST_PAGE as usize || (waits > 0 && page == LAST_PAGE && is_near(chain.last, page))
      {
        ENDLESS.with_borrow_mut(|endless| endless.insert(*number, chain.endless(page)));
        bodies.retain(|(waiting, _)| waiting != number);
      }
    }
  }
  if bodies.is_empty() {
    Let!("\\AP@", "\\relax", Scope::Global);
  }
  // (a chain that only waits leaves nothing where it set nothing)
  set.retain(|(chain, sets, _)| *sets || bodies.iter().all(|(waiting, _)| waiting != chain));
  Ok(set.into_iter().flat_map(|(_, _, boxes)| boxes).collect())
}

/// The bodies that wait after `page`, without those of an endless chain past its last.
fn bodies_after(page: i64) -> Result<Vec<(i64, Tokens)>> {
  let mut bodies = waiting()?;
  bodies.retain(|(chain, _)| last_page(*chain).is_none_or(|until| page < until));
  Ok(bodies)
}

/// The last page an endless `chain` is run on.
fn last_page(chain: i64) -> Option<i64> {
  ENDLESS.with_borrow(|endless| endless.get(&chain).map(|chain| chain.until))
}

/// Set `body` on `page`: its chain, whether it set more than a page break or space, and its boxes, of an endless chain
/// past its first setting the floats only.
fn set_body(
  number: i64,
  body: Tokens,
  page: i64,
  chain: &mut Chain,
) -> Result<Option<(i64, bool, Vec<Digested>)>> {
  let until = last_page(number);
  let fresh = !lookup_bool(&shown(number));
  Let!("\\lx@afterpage@kept", "\\AP@", Scope::Global);
  let boxes = digest(body)?.unlist();
  if until == Some(page) {
    Let!("\\AP@", "\\lx@afterpage@kept", Scope::Global);
  }
  let sets = boxes.iter().any(sets_something);
  let (mut floats, mut text) = (Vec::new(), Vec::new());
  part_floats(&boxes, &mut floats, &mut text);
  if sets {
    chain.note(page, fresh, &floats, &text);
  }
  Ok(match until {
    Some(_) if !(sets && fresh) => (!floats.is_empty()).then_some((number, true, floats)),
    _ => Some((number, sets, boxes)),
  })
}

/// Part `boxes` into those that are or hold a float (`after_float` states its width) and the others.
fn part_floats(boxes: &[Digested], floats: &mut Vec<Digested>, text: &mut Vec<Digested>) {
  for item in boxes {
    match item.data() {
      DigestedData::List(list) => part_floats(&list.borrow().boxes, floats, text),
      _ if holds_float(item) => floats.push(item.clone()),
      _ => text.push(item.clone()),
    }
  }
}

fn holds_float(item: &Digested) -> bool {
  match item.data() {
    DigestedData::List(list) => list.borrow().boxes.iter().any(holds_float),
    DigestedData::Whatsit(whatsit) => {
      whatsit.borrow().has_property("floatwidth")
        || matches!(item.get_body(), Ok(Some(body)) if holds_float(&body))
    },
    _ => false,
  }
}

/// Whether `item` is more than a page break or space.
fn sets_something(item: &Digested) -> bool {
  match item.data() {
    DigestedData::List(list) => list.borrow().boxes.iter().any(sets_something),
    _ => first_ink(item).is_some_and(|ink| ink != "\\lx@newpage@mark"),
  }
}
