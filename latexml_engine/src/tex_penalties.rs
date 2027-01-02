//! TeX Penalties
//!
//! Core TeX Implementation for LaTeXML

use latexml_core::stomach::{is_of_a_line, with_box_list_levels};

use crate::{
  base_utilities::{printed_properties, shown_arguments},
  prelude::*,
  tex_box::is_rule,
};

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
  let (penalty, reversion) = (sign * value, Tokens::new(reversion));
  let forced = is_forced(penalty) && mode_ends_with("horizontal");
  // (asked before the glue is taken off the list)
  let gap = if forced { gap_before_break() } else { None };
  let skip = peek_own_box()
    .filter(|item| in_float_paragraph() && item.get_property_bool("isSkip"))
    .and_then(|_| pop_own_box());
  let penalty = if forced {
    listed_penalty(penalty, reversion)
  } else {
    listed_in_float(reversion, penalty_props(penalty))
  };
  [gap, Some(penalty), skip].into_iter().flatten().collect()
}

/// The box property of the space before a forced break ([`gap_before_break`]).
const BREAK_GAP: &str = "isBreakGap";

/// Is this penalty a forced break (tex.web §157 `eject_penalty`, §831)?
fn is_forced(penalty: i64) -> bool { penalty <= -10_000 }

/// The empty box a penalty is on a list.
fn listed_penalty(value: i64, reversion: Tokens) -> Digested {
  let mut props = penalty_props(value);
  props.insert("isEmpty", Stored::Bool(true));
  Digested::from(Tbox::new(pin!(""), None, None, reversion, props))
}

/// The space that stands for the line end of a forced break (KNOWN_PERL_ERRORS #1789: `Sydney\break Locked`, 1611.00685),
/// where one is wanted ([`wants_gap`]): of no width, so a row of panels measures the same, and no glue, so
/// `\lastskip`, `\unskip` and `\lastpenalty` read what TeX's do.
fn gap_before_break() -> Option<Digested> {
  let mut run = Run::default();
  let mut read = with_own_box_list(|list| read_back(list, &mut run));
  // A `{…}` opened in the paragraph has a list of its own: what stands before it is on the lists outside.
  let depth = if read == Back::On { open_braces() } else { 0 };
  if depth > 0 {
    let in_paragraph = lookup_mode() == pin!("horizontal");
    with_box_list_levels(|levels| {
      for level in levels.iter().skip(1).take(depth) {
        // (the paragraph began after the last item of a vertical mode, as `repack_paragraph` takes it)
        let start = level
          .iter()
          .rposition(|item| {
            in_paragraph
              && is_of_a_line(item).is_none()
              && !item.get_property_bool("in_hlist")
              && !item.get_property_bool("in_paragraph")
          })
          .map_or(0, |at| at + 1);
        read = read_back(&level[start..], &mut run);
        if read != Back::On || start > 0 {
          break;
        }
      }
    });
  }
  wants_gap(&run, read).then(|| {
    let props = stored_map!("isSpace" => true, BREAK_GAP => true, "width" => Dimension::default());
    let mut gap = Tbox::new(pin!(" "), None, None, Tokens!(), props);
    gap.tokens = Tokens!();
    Digested::from(gap)
  })
}

/// How many `{` opened in the current list's paragraph are open here, innermost first: not past a box, a cell or an
/// argument (`\begingroup` has no list of its own).
fn open_braces() -> usize {
  let mut braces = 0;
  for frame in 0..get_frame_depth() {
    if is_value_bound("BOUND_MODE", Some(frame)) {
      break;
    }
    match value_in_frame("groupInitiator", frame) {
      Some(Stored::Token(open)) if x_equals(&open, &T_BEGIN!()) => braces += 1,
      Some(Stored::Token(open)) if x_equals(&open, &T_CS!("\\begingroup")) => {},
      _ => break,
    }
  }
  braces
}

/// Does a forced break after `run` part two words? A break splits one token where a sign that binds stands at it (a
/// hyphen or a slash on either side, a dash, `_` or `@` before it; 0711.2468, hep-ph0403117, 1601.05028), or a letter of a
/// script written without spaces, or where it stands inside an address (cmp-lg9806019, 2103.05372, 1604.02928).
fn wants_gap(run: &Run, read: Back) -> bool {
  let Some(last) = run.chars.first().copied() else {
    return false; // (a space stands before the break, or nothing of the paragraph)
  };
  let read = if read == Back::On || read == Back::End {
    run.edge()
  } else {
    read
  };
  let splits = read == Back::Splits || read == Back::EndsAddress && url_goes_on();
  !splits && !binds_after_break(last)
}

/// Does a `\url` come next whose argument opens no address of its own (`\url{http://a.org/relatio}\break\url{nal}`,
/// 2009.11543)? It is looked at, not read.
fn url_goes_on() -> bool {
  let mut next = peek_upcoming_tokens(2, 80, 24);
  if !next
    .next()
    .is_some_and(|token| token.defined_as(&T_CS!("\\url")))
  {
    return false;
  }
  // (past the delimiter; `\url` prints no space, and a command's code is 256)
  let mut text: Vec<char> = next
    .skip(1)
    .filter(|token| token.get_charcode() != 32)
    .map_while(|token| char::from_u32(token.get_charcode()).filter(|c| *c != '\u{100}'))
    .collect();
  let scheme = text.iter().find(|c| !c.is_alphabetic()) == Some(&':');
  text.reverse();
  !scheme && !opens_address(&text, None)
}

/// Does what comes after the break, looked at and not read, go on with the token `last` ends: a hyphen between a word and
/// a letter (2306.07778; not `at\linebreak -79`, 1712.01010), a `/` not alone (hep-th0406113), or a script without
/// spaces after no word of another?
fn binds_after_break(last: char) -> bool {
  // (a command, whose code is 256, and a space bind nothing)
  let mut next = peek_upcoming_tokens(2, 80, 8)
    .filter(|token| !token.defined_as(&T_BEGIN!()) && !token.defined_as(&T_END!()))
    .map(|token| char::from_u32(token.get_charcode()).filter(|c| *c != ' ' && *c != '\u{100}'));
  match next.next().flatten() {
    Some('/') => next.next().flatten().is_some(),
    Some(sign) if is_hyphen(sign) => {
      (last.is_alphanumeric() || last == INK)
        && next.next().flatten().is_some_and(char::is_alphabetic)
    },
    Some(sign) => is_unspaced(sign) && !last.is_alphabetic(),
    None => false,
  }
}

/// What a walk back over a list met.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Back {
  /// nothing that ends the run of text
  On,
  /// a space, glue, a kern, a line break or the end of the paragraph before
  End,
  /// what shows that the break splits one token
  Splits,
  /// what shows that it parts two words, whatever stands before
  Parts,
  /// an address that is over where the break stands: it parts two words unless the address goes on ([`url_goes_on`])
  EndsAddress,
}

/// What stands in a run for ink that is no character of it: a formula, an image, a citation, a note's mark.
const INK: char = '\u{fffc}';

/// The run of text before a break, read back from it until [`wants_gap`] is answered.
#[derive(Default)]
struct Run {
  /// the characters, the last one first
  chars:       Vec<char>,
  /// where in `chars` the innermost group or command begins that is read and was over before the break
  closed:      Option<usize>,
  /// did the last character stand in one?
  last_closed: bool,
  /// where in `chars` the last forced break stood: no space stands at it, so it split a token
  broken:      Option<usize>,
}

impl Run {
  fn push(&mut self, c: char) -> Back {
    let read = match self.chars.first() {
      None => {
        self.last_closed = self.closed.is_some();
        if is_unspaced(c) {
          Back::Splits
        } else {
          Back::On
        }
      },
      // (`mole-`, but not a dash standing alone)
      Some(last) if binds(*last) => {
        if binds(c) {
          Back::On
        } else {
          Back::Splits
        }
      },
      Some(_) if opens_address(&self.chars, Some(c)) => self.address(),
      Some(_) if is_unspaced(c) => Back::Parts,
      Some(_) => Back::On,
    };
    self.chars.push(c);
    read
  }

  /// At the edge of a group or a command, or where the run ends.
  fn edge(&self) -> Back {
    if self.chars.first().is_some_and(|last| !binds(*last)) && opens_address(&self.chars, None) {
      self.address()
    } else {
      Back::On
    }
  }

  /// An address was read: one still open is split; one in a group or a command that is over ends there, unless its last
  /// character is one no address ends with (`\url{http://nedwww.}\linebreak\url{ipac…}`, 2103.05372; 1810.09667).
  fn address(&self) -> Back {
    let Some(from) = self.closed else {
      return Back::Splits;
    };
    // (the break stands right after this address, or after a further piece of it)
    if !self.last_closed || from != 0 && self.broken != Some(from) {
      Back::Parts
    } else if matches!(self.chars[0], '.' | '=' | '?' | '&' | ':' | '#' | '%') {
      Back::Splits
    } else {
      Back::EndsAddress
    }
  }
}

fn is_hyphen(c: char) -> bool { matches!(c, '-' | '\u{2010}' | '\u{2011}' | '\u{05BE}') }

/// Does a word that ends in `c` go on after it?
fn binds(c: char) -> bool { is_hyphen(c) || matches!(c, '–' | '—' | '/' | '_' | '@') }

/// Does an address begin where `chars`, read backwards, ends: `://`, a word `www.…`, or a DOI's `10.1016/`? `before`
/// stands before it.
fn opens_address(chars: &[char], before: Option<char>) -> bool {
  match chars {
    [.., '/', '/', ':'] => true,
    [.., '.', 'w', 'w', 'w'] => !before.is_some_and(|c| c.is_alphanumeric() && !is_unspaced(c)),
    [rest @ .., '.', '0', '1'] => {
      let digits = rest.iter().rev().take_while(|c| c.is_ascii_digit()).count();
      (4..=9).contains(&digits)
        && rest[..rest.len() - digits].last() == Some(&'/')
        && !before.is_some_and(|c| c.is_ascii_digit())
    },
    _ => false,
  }
}

/// Read `list` back to the last space into `run`.
fn read_back(list: &[Digested], run: &mut Run) -> Back {
  for item in list.iter().rev() {
    let read = read_item_back(item, run);
    if read != Back::On {
      return read;
    }
  }
  Back::On
}

/// Read what a group or a command that is over prints, with `read`: an address in it ends there ([`Run::address`]).
fn read_closed(run: &mut Run, read: impl FnOnce(&mut Run) -> Back) -> Back {
  // (an address begun outside is known before, in its own terms)
  let before = run.edge();
  if before != Back::On {
    return before;
  }
  let outer = run.closed.replace(run.chars.len());
  let mut back = read(run);
  if back == Back::On && run.closed != Some(run.chars.len()) {
    back = run.edge();
  }
  run.closed = outer;
  back
}

fn read_item_back(item: &Digested, run: &mut Run) -> Back {
  let has = |property| item.get_property_bool(property);
  if has("isPenalty") {
    if matches!(item.get_property("penalty").as_deref(), Some(Stored::Int(value)) if is_forced(*value))
    {
      run.broken = Some(run.chars.len());
    }
    return Back::On;
  }
  if has("isVerticalSpace") || has("alignmentSkippable") {
    return Back::On;
  }
  if has("isBreak") {
    return Back::End;
  }
  match item.data() {
    DigestedData::Comment(_) => Back::On,
    DigestedData::TBox(tbox) => with(tbox.borrow().text, |text| read_text_back(text, run)),
    DigestedData::List(list) => {
      let list = list.borrow();
      // (a finished paragraph has a width, `repack_paragraph`)
      if list.properties.contains_key("width") {
        return Back::End;
      }
      read_closed(run, |run| read_back(&list.boxes, run))
    },
    DigestedData::Whatsit(whatsit) => {
      if is_list_tail_transparent(item) {
        // (a `\par` marker carries the vertical mode it went back to)
        return if is_of_a_line(item).is_none() {
          Back::End
        } else {
          Back::On
        };
      }
      if is_spacing_item(item) || is_blank_item(item) {
        // (a kern or glue too small for a space prints none)
        return match digested_to_text(item) {
          Ok(spaces) if spaces.is_empty() => Back::On,
          _ => Back::End,
        };
      }
      let leader = item.has_property("hfill_leader");
      // (`rwidth`: LaTeX's `\rule`)
      let rule = is_rule(&whatsit.borrow()) || item.has_property("rwidth");
      let printed = leader || rule && !leaves_no_ink(item) || typesets_content(item);
      // (an index entry's words are not on the page)
      let command = T_CS!(whatsit.borrow().get_definition().get_cs_name());
      if !printed || command.defined_as(&T_CS!("\\@index")) {
        return Back::On;
      }
      // (of a formula or a box of paragraphs, a note among them, no character stands in this line)
      if whatsit.borrow().is_math() || item.get_property_string("mode").ends_with("vertical") {
        return run.push(INK);
      }
      let from = run.chars.len();
      let read = read_closed(run, |run| read_whatsit_back(&whatsit.borrow(), run));
      if run.chars.len() > from {
        return read;
      }
      let mut text = String::new();
      ink_text_printed(item, &mut text);
      if text.trim().is_empty() {
        run.push(INK)
      } else {
        read_closed(run, |run| read_text_back(&text, run))
      }
    },
    _ => run.push(INK),
  }
}

/// Read back what a command prints: its body, the arguments it shows, and the text a property of it holds.
fn read_whatsit_back(whatsit: &Whatsit, run: &mut Run) -> Back {
  let arguments = whatsit.get_args();
  let shown = shown_arguments(whatsit);
  let arguments = arguments.iter().zip(shown).filter(|(_, shown)| *shown);
  let mut printed = printed_properties(whatsit);
  printed.extend(arguments.filter_map(|(argument, _)| argument.clone()));
  printed.extend(whatsit.get_body().ok().flatten());
  read_back(&printed, run)
}

fn read_text_back(text: &str, run: &mut Run) -> Back {
  for c in text.chars().rev() {
    if c.is_whitespace() {
      return Back::End;
    }
    if c.is_ascii() || !is_format_char(c) {
      let read = run.push(c);
      if read != Back::On {
        return read;
      }
    }
  }
  Back::On
}

/// A letter or a sign of a script written without spaces between its words (Hangul has them).
fn is_unspaced(c: char) -> bool {
  matches!(c,
    '\u{0E00}'..='\u{109F}' // Thai, Lao, Tibetan, Myanmar
    | '\u{1780}'..='\u{17FF}' // Khmer
    | '\u{3000}'..='\u{312F}' // full-width punctuation, kana, Bopomofo
    | '\u{31A0}'..='\u{4DBF}'
    | '\u{4E00}'..='\u{9FFF}' // ideographs
    | '\u{F900}'..='\u{FAFF}'
    | '\u{FF00}'..='\u{FFEF}' // full-width forms
    | '\u{20000}'..='\u{3FFFF}'
  )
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
  // In a horizontal list it is one too: a line can end there (`line_breaks`), or not at the space after it
  // (`stomach::space_is_tie`); a formula's `tex` does not show it. In math it stays nothing
  // (OXIDIZED_DESIGN_DIVERGENCES #419).
  DefPrimitive!("\\penalty Number", sub[(n)] {
    let value = n.value_of();
    if mode_ends_with("math") {
      return Ok(Vec::new());
    }
    let mut reversion = Vec::new();
    if mode_ends_with("vertical") {
      reversion.push(T_CS!("\\penalty"));
      reversion.extend(ExplodeText!(&value.to_string()));
    }
    // (`\break`, and an author's own `\def\nl{\unskip\penalty-10000 }`)
    let mut items = Vec::new();
    if is_forced(value) && mode_ends_with("horizontal") {
      items.extend(gap_before_break());
    }
    items.push(listed_penalty(value, Tokens::new(reversion)));
    Ok(items)
  });
  // Remove penalty, if last on LIST — never below the paragraph's start (tex.web §1105, `peek_own_box`).
  DefPrimitive!("\\unpenalty", {
    if peek_own_box().is_some_and(|item| item.get_property_bool("isPenalty")) {
      pop_own_box();
      // (no break, and no space for its line end)
      if peek_own_box().is_some_and(|item| item.get_property_bool(BREAK_GAP)) {
        pop_own_box();
      }
    }
  });
  // tex.web §424: the last item's penalty when it is one, else 0 (the `\lastkern` shape, tex_kern.rs).
  DefRegister!("\\lastpenalty" => Number::new(0), readonly => true,
  getter => {
    peek_own_box()
      .filter(|item| item.get_property_bool("isPenalty"))
      .and_then(|item| match item.get_property("penalty").as_deref() {
        Some(Stored::Int(value)) => Some(Number::new(*value)),
        _ => None,
      })
      .unwrap_or_else(|| Number::new(0))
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
