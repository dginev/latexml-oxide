//! Conditionals Control sequence definitions.
//! These represent the control sequences for conditionals, as well as
//! `\else`, `\or` and `\fi`.

use std::{borrow::Cow, cell::RefCell, fmt, rc::Rc};

use libxml::tree::Node;

// use crate::common::numeric_ops::NumericOps;
use crate::Digested;
use crate::{
  common::{
    error::{emit_warn, *},
    locator::Locator,
    object::Object,
  },
  definition::{BeforeDigestClosure, ConditionalClosure, Definition, DigestionClosure},
  document::Document,
  gullet::{self, SkipInput},
  parameter::Parameters,
  pin,
  state::*,
  token::*,
  tokens::Tokens,
  whatsit::Whatsit,
};

// Conditional control sequences; Expandable
//   Expand enough to determine true/false, then maybe skip
//   record a flag somewhere so that \else or \fi is recognized
//   (otherwise, they should signal an error)

/// classify the standard pieces of a conditional
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionalType {
  /// \if
  If,
  /// \unless
  Unless,
  /// \else
  Else,
  /// \or
  Or,
  /// \fi
  Fi,
  /// fallback?
  Unknown,
}

impl From<&str> for ConditionalType {
  fn from(cs: &str) -> Self {
    use self::ConditionalType::*;
    match cs {
      "\\if" => If,
      "\\unless" => Unless,
      "\\else" => Else,
      "\\or" => Or,
      "\\fi" => Fi,
      _ => If,
    }
  }
}

/// configurations for a conditional.
#[derive(Default)]
pub struct ConditionalOptions {
  /// scope to install in state
  pub scope:   Option<Scope>,
  /// is this definition locked?
  pub locked:  Option<bool>,
  /// skipper, currently only used for \ifcase.
  // TODO: implement this?
  pub skipper: Option<bool>,
}

/// A Conditional definition; Expandable.
#[derive(Clone)]
pub struct Conditional {
  /// the command sequence
  pub cs:               Token,
  /// list of parameters, if any
  pub paramlist:        Option<Parameters>,
  /// a test closure, if implemented in a binding
  pub test:             Option<ConditionalClosure>,
  /// the kind of piece in the syntax (if,else,fi...)
  pub conditional_type: ConditionalType,
  /// a skipper for \ifcase
  pub skipper:          Option<bool>,
  pub origin:           crate::definition::origin::DefinitionOrigin,
}
impl Default for Conditional {
  fn default() -> Self {
    Conditional {
      cs:               T_CS!("Conditional"),
      paramlist:        None,
      test:             None,
      conditional_type: ConditionalType::Unknown,
      skipper:          None,
      origin:           crate::definition::origin::current_origin(),
    }
  }
}
impl PartialEq for Conditional {
  fn eq(&self, other: &Conditional) -> bool { self.cs == other.cs }
}

impl fmt::Display for Conditional {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.cs) }
}
impl Object for Conditional {
  fn is_expandable(&self) -> bool { true }
  fn stringify(&self) -> String { self.stringify_type("Conditional") }
}
impl Definition for Conditional {
  // sub new {
  //   my ($class, $cs, $parameters, $test, %traits) = @_;
  //   my $source = $state->getStomach->getGullet->getMouth;
  //   return bless { cs => $cs, parameters => $parameters, test => $test,
  //     locator      => "from " . $source->getLocator(-1),
  //     isExpandable => 1,
  //     %traits }, $class; }

  // Note that although conditionals are Expandable,
  // they are NOT defined as macros, so they don't need to handle doInvocation,
  fn invoke(&self, _once_only: bool) -> Result<Tokens> {
    // A real conditional must have condition_type set
    use self::ConditionalType::*;
    match self.conditional_type {
      If | Unless => self.invoke_conditional(),
      Else | Or => self.invoke_else(),
      Fi => self.invoke_fi(),
      _ => {
        // Diagnostic-only path: format the current CS name, or "\\?" if the
        // current-token register is empty. Never panic here — we are
        // already in error-emission territory.
        let cur = get_current_token()
          .map(|t| t.stringify())
          .unwrap_or_else(|| String::from("\\?"));
        let message = s!("Unknown conditional control sequence {}", cur);
        Error!("unexpected", self.cs, message);
        Ok(Tokens!())
      },
    }
  }

  fn get_parameters(&self) -> Option<&Parameters> { self.paramlist.as_ref() }
  fn get_cs(&self) -> Cow<'_, Token> { Cow::Borrowed(&self.cs) }
  fn get_cs_name(&self) -> Cow<'_, str> { Cow::Owned(self.cs.with_cs_name(ToString::to_string)) }
  fn get_alias(&self) -> Option<&String> { None }
  fn get_test(&self) -> Option<&ConditionalClosure> { self.test.as_ref() }
  fn get_conditional_type(&self) -> Option<ConditionalType> { Some(self.conditional_type) }
  // Not implemented for expandable
  fn invoke_primitive(&self) -> Result<Vec<Digested>> {
    // Conditionals are expandable, not primitive — this shouldn't be called
    Ok(Vec::new())
  }
  fn before_digest(&self) -> Option<&Vec<BeforeDigestClosure>> { None }
  fn after_digest(&self) -> Option<&Vec<DigestionClosure>> { None }
  fn do_absorption(&self, _document: &mut Document, _whatsit: &Whatsit) -> Result<Vec<Node>> {
    fatal!(
      Definition,
      Unexpected,
      "do_absorption on Conditional should never be called!"
    );
  }
}

/// The skip of a conditional's false branch over `input` (`Conditional::skip_conditional_body`): the token it
/// skipped to, `None` when it fell off the end. `nskips`: 0 skips to `\fi`, -1 to `\else` or `\fi`, n to the n-th `\or`,
/// else `\else` or `\fi`. A dry run ([`gullet::input_closes_conditional`]) counts levels only: the conditional it asks
/// about has no frame yet, and none of the skipped text's conditionals open one.
pub fn skip_conditional_to(nskips: i64, input: &mut SkipInput) -> Result<Option<Token>> {
  let live = matches!(input, SkipInput::Live);
  let mut level = 1;
  let mut n_ors = 0;
  // NOTE: Open-coded manipulation of if_stack!
  // [we're only reading tokens & looking up, so state::shouldn't change behind our backs]
  while let Some((t, cond_type)) = gullet::read_next_conditional_in(input)? {
    match cond_type {
      ConditionalType::If => level += 1, //  Found a \ifxx of some sort
      ConditionalType::Fi if !live => {
        level -= 1;
        if level == 0 {
          return Ok(Some(t));
        }
      },
      ConditionalType::Fi => {
        // Found a \fi
        if let Some(stack_frame) = pop_if_frame() {
          if !is_local_frame(&stack_frame) {
            // But is it for a condition nested in the test clause?
            // then DO pop that conditional's frame; it's DONE!
          } else {
            level -= 1;
            if level == 0 {
              // otherwise, if no more nesting, we're done.
              // Done with this frame, keep it removed
              return Ok(Some(t)); // AND Return the finishing token.
            }
            push_if_frame(stack_frame);
          }
        }
      },
      other_type => {
        if level > 1 {
          // Ignore: \else,\or nested in the body.
        } else if other_type == ConditionalType::Or {
          n_ors += 1;
          if n_ors == nskips {
            return Ok(Some(t));
          }
        } else if other_type == ConditionalType::Else && nskips != 0 {
          if !live {
            return Ok(Some(t));
          }
          // Found \else and we're looking for one?
          // Make sure this \else is NOT for a nested \if that is part of the test clause!
          if let Some(stack_frame) = top_if_frame()
            && is_local_frame(&stack_frame)
          {
            // No need to actually call elseHandler, but note that we've seen an \else!
            stack_frame.borrow_mut().elses = true;
            return Ok(Some(t));
          }
        }
      },
    };
  }
  Ok(None)
}

/// What is left of `rest` when the innermost `open` conditionals take their parts of it: `\else` and `\or` parts are
/// passed over (tex.web §510). `None` when `rest` itself does not hold their `\fi`s, or has an extra `\else`. Counts tokens
/// only: a macro among them may still take a `\fi` as its argument's end, or open a conditional.
pub fn taken_parts(rest: &[Token], open: usize) -> Option<Vec<Token>> {
  let mut kept = Vec::with_capacity(rest.len());
  let (mut closed, mut level, mut passing) = (0, 0, false);
  for (i, token) in rest.iter().enumerate() {
    match lookup_conditional(token) {
      Some(ConditionalType::If) => level += 1,
      Some(ConditionalType::Fi) if level > 0 => level -= 1,
      Some(ConditionalType::Fi) => {
        passing = false;
        closed += 1;
        if closed == open {
          kept.extend_from_slice(&rest[i + 1..]);
          return Some(kept);
        }
        continue;
      },
      Some(ConditionalType::Else | ConditionalType::Or) if level == 0 && !passing => {
        if closed == 0 && top_if_frame().is_some_and(|frame| frame.borrow().elses) {
          return None;
        }
        passing = true;
      },
      _ => {},
    }
    if !passing {
      kept.push(*token);
    }
  }
  None
}

fn ifcase() -> Token { T_CS!("\\ifcase") }

/// Whether `token` is `\ifcase` by meaning.
pub fn opens_ifcase(token: &Token) -> bool { x_equals(token, &ifcase()) }

/// Close the innermost `open` conditionals and return the tokens that open them again, each in the part it had reached:
/// in front of the input they were cut from, their `\fi`, `\else` and `\or` mean there what they meant here.
pub fn close_to_reopen(open: usize) -> Vec<Token> {
  let mut openers: Vec<Vec<Token>> = Vec::with_capacity(open);
  for _ in 0..open {
    let Some(frame) = pop_if_frame() else { break };
    let frame = frame.borrow();
    openers.push(if frame.elses {
      vec![T_CS!("\\iffalse"), T_CS!("\\else")]
    } else if opens_ifcase(&frame.token) {
      vec![ifcase(), T_OTHER!("0"), T_SPACE!()]
    } else {
      vec![T_CS!("\\iftrue")]
    });
  }
  openers.into_iter().rev().flatten().collect()
}

thread_local! {
  /// The undefined `\ifX` a dry run last predicted closed ([`note_predicted_closed`]), until the next if-frame opens.
  static PREDICTED_CLOSED: std::cell::Cell<Option<Token>> = const { std::cell::Cell::new(None) };
}

/// Notes that `token`'s input was predicted to close it ([`gullet::input_closes_conditional`]), and so it is stubbed
/// as `\iffalse`: the next if-frame, its use, is marked [`IfFrame::predicted_closed`].
pub fn note_predicted_closed(token: Token) { PREDICTED_CLOSED.set(Some(token)); }

/// A Frame of data for the currently active conditional, stored in State
#[derive(Debug, Clone, PartialEq)]
pub struct IfFrame {
  /// the token which started the conditional
  pub token:            Token,
  /// source location of the conditional start
  pub start:            Locator,
  /// flag: currently parsing the test
  pub parsing:          bool,
  /// flag: already seen an else at this level
  pub elses:            bool,
  /// in nested conditionals, give each an id
  pub ifid:             i64,
  /// the use of an undefined `\ifX` whose input a dry run predicted would close it ([`note_predicted_closed`])
  pub predicted_closed: bool,
}

impl Conditional {
  fn invoke_conditional(&self) -> Result<Tokens> {
    // Hot path: fires on every \if/\ifx/\ifnum/…. Perl assigns `if_count`
    // 'global' (Conditional.pm:62) and keeps `$LaTeXML::IF_LIMIT` as a plain
    // global; both live as typed `State` fields here (`State::if_count`),
    // so a conditional pays no value-table lookup or global-assignment
    // undo-frame walk.
    let ifid = next_if_id();
    // Perl: if ($LaTeXML::IF_LIMIT and $ifid > $LaTeXML::IF_LIMIT) { Fatal(...) }
    let if_limit = if_limit();
    if if_limit > 0 && ifid > if_limit {
      Fatal!(
        Timeout,
        IfLimit,
        s!("Conditional limit of {} exceeded, infinite loop?", if_limit)
      );
    }
    let if_frame = Rc::new(RefCell::new(IfFrame {
      token: get_current_token().unwrap(),
      start: gullet::get_locator(),
      parsing: true,
      elses: false,
      ifid,
      predicted_closed: false,
    }));
    if let Some(predicted) = PREDICTED_CLOSED.take() {
      let mut frame = if_frame.borrow_mut();
      frame.predicted_closed = frame.token == predicted;
    }
    // (Perl's `local $LaTeXML::IFFRAME`, Conditional.pm:66: the frame goes however the conditional ends, an `Err` too)
    let _if_frame_guard = local_ifframe_guard(Some(Rc::clone(&if_frame)));
    push_if_frame(Rc::clone(&if_frame));
    let args = self.read_arguments()?;

    get_ifframe().unwrap().borrow_mut().parsing = false;
    // `tracingcommands` is normally unset; defer the state probe to
    // the path that would actually read it. Conditional::invoke fires
    // on every \if/\ifx/\ifnum/…, so avoiding a mandatory state
    // lookup per conditional is a measurable win.
    if let Some(ref test) = self.test {
      if (test)(args)? {
        // true branch: do nothing, tokens follow naturally
      } else {
        // (an `Err` of the skip propagates, Perl's `die`, Conditional.pm:81; 1510.04725)
        let to = self.skip_conditional_body(-1)?;
        if lookup_bool_sym(pin!("tracingcommands")) {
          Debug!("{{false}} [skipped to {:?}]\n", to);
        }
      }
    } else {
      // If there's no test, it must be the Special Case, \ifcase
      // Note: num == 0 takes the 1st branch, no need to skip
      // num < 0 should skip all \or & end up on the \else
      let num = args.first().map(|a| a.value_of()).unwrap_or(0);
      if num != 0 {
        self.skip_conditional_body(num)?;
        //       print STDERR "{$num} [skipped to " . ToString($to) . "]\n" if $tracing;
      }
    }
    Ok(Tokens!())
  }

  // =====================================================================
  // Support for conditionals:
  //
  // Skipping for conditionals
  //   0 : skip to \fi
  //  -1 : skip to \else, if any, or \fi
  //   n : skip to n-th \or, if any, or \else, if any, or \fi.
  //
  // NOTE that there are 2 kinds of "nested" ifs.
  //  \if's inside the body of either the true or false branch
  // are easily skipped by tracking a level of if nesting and skipping over the
  // same number of \fi as you find \if.
  //  \if's that get expanded while evaluating the test clause itself
  // are considerably trickier. There's a frame on the if-stack for this \if
  // that's above the one we're currently processing; typically the \else & \fi
  // may still remain, but we need to either evaluate them a normal
  // if we're continuing to follow the true branch, or skip oever them if
  // we're trying to find the \else for the false branch.
  // The danger is mistaking the \else that's associated with the test clause's \if
  // and taking it for the \else that we're skipping to!
  // Canonical example:
  //   \if\ifx AA XY junk \else blah \fi True \else False \fi
  // The inner \ifx should expand to "XY junk", since A==A
  // Return the token we've skipped to, and the frame that this applies to.
  fn skip_conditional_body(&self, nskips: i64) -> Result<Tokens> {
    if let Some(t) = skip_conditional_to(nskips, &mut SkipInput::Live)? {
      return Ok(Tokens!(t));
    }
    let frame = get_ifframe();
    // The self-check of the dry run that made this `\ifX` Perl's `\iffalse` stub: its own skip ran off after all.
    if let Some(frame) = &frame
      && frame.borrow().predicted_closed
    {
      let token = frame.borrow().token;
      Error!(
        "internal",
        token,
        s!(
          "The undefined {} was defined as with \\newif because its input was predicted to close it, but its skip \
           fell off the end: text was lost",
          token.stringify()
        )
      );
    }
    Error!(
      "expected",
      "\\fi",
      self,
      s!(
        "Missing \\fi or \\else, conditional fell off end. Conditional started at {}",
        frame.map_or_else(String::new, |frame| frame.borrow().start.to_string())
      )
    );
    Ok(Tokens!())
  }

  fn invoke_else(&self) -> Result<Tokens> {
    let stack_frame_opt = top_if_frame();
    let local_token = get_current_token().unwrap();
    if local_token.with_str(|s| s == "\\else") && stack_frame_opt.is_none() {
      let stack_len = if_stack_depth();
      emit_warn(
        "unexpected",
        "else",
        &format!("\\else encountered with no active if-frame (stack_len={stack_len})"),
      );
    }
    if let Some(stack_frame) = stack_frame_opt {
      if stack_frame.borrow().parsing {
        // Defer expanding the \else if we're still parsing the test
        Ok(Tokens!(T_RELAX!(), local_token))
      } else if stack_frame.borrow().elses {
        // Already seen an \else's at this level?
        let message = s!(
          "Extra {} already saw \\else for {:?} [{:?}] at {:?}",
          local_token.stringify(),
          stack_frame.borrow().token,
          stack_frame.borrow().ifid,
          stack_frame.borrow().start
        );
        let local_token_str = local_token.to_string();
        Error!("unexpected", local_token_str, message);
        Ok(Tokens!())
      } else {
        let _if_frame_guard = local_ifframe_guard(Some(Rc::clone(&stack_frame)));
        self.skip_conditional_body(0)?;
        //     print STDERR '{' . ToString($LaTeXML::CURRENT_TOKEN) . '}'
        //       . " [for " . ToString($$LaTeXML::IFFRAME{token}) . " #" .
        // $$LaTeXML::IFFRAME{ifid}       . " skipping to " . ToString($t) . "]\n"
        //       if $state->lookupValue('tracingcommands');
        Ok(Tokens!())
      }
    } else {
      // No if stack entry ?
      let message = s!(
        "Didn't expect a {:?} since we seem not to be in a conditional",
        local_token.stringify()
      );
      let local_token_str = local_token.to_string();
      Error!("unexpected", local_token_str, message);
      Ok(Tokens!())
    }
  }

  fn invoke_fi(&self) -> Result<Tokens> {
    let stack_frame_opt = top_if_frame();
    if let Some(stack_frame) = stack_frame_opt {
      if stack_frame.borrow().parsing {
        // Defer expanding the \else if we're still parsing the test
        Ok(Tokens!(T_RELAX!(), get_current_token().unwrap()))
      } else {
        // "expand" by removing the stack entry for this level
        set_ifframe(Some(stack_frame));
        pop_if_frame(); // Done with this frame

        //     print STDERR '{' . ToString($LaTeXML::CURRENT_TOKEN) . '}'
        // . " [for " . Stringify($$LaTeXML::IFFRAME{token}) . " #" . $$LaTeXML::IFFRAME{ifid} .
        // "]\n"       if $state->lookupValue('tracingcommands');
        expire_ifframe();
        Ok(Tokens!())
      }
    } else {
      let cur = get_current_token()
        .map(|t| t.stringify())
        .unwrap_or_else(|| String::from("\\?"));
      let message = s!(
        "Didn't expect a {:?} since we seem not to be in a conditional",
        cur
      );
      Error!("unexpected", "fi", message);
      Ok(Tokens!())
    }
  }
}

/// Current depth of the active conditional stack (`if_stack`).
pub fn if_stack_depth() -> usize { crate::state::if_stack_depth() }

/// Whether `frame` is the conditional being processed (Perl compares the frames
/// themselves, `$frame eq $LaTeXML::IFFRAME`).
fn is_local_frame(frame: &Rc<RefCell<IfFrame>>) -> bool {
  get_ifframe().is_some_and(|local| Rc::ptr_eq(frame, &local))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn conditional_type_from_str_known_variants() {
    assert_eq!(ConditionalType::from("\\if"), ConditionalType::If);
    assert_eq!(ConditionalType::from("\\unless"), ConditionalType::Unless);
    assert_eq!(ConditionalType::from("\\else"), ConditionalType::Else);
    assert_eq!(ConditionalType::from("\\or"), ConditionalType::Or);
    assert_eq!(ConditionalType::from("\\fi"), ConditionalType::Fi);
  }

  #[test]
  fn conditional_type_from_str_unknown_falls_back_to_if() {
    // The match's default arm is `_ => If`, not Unknown — that's a
    // surprising but documented behavior in the source. Lock it in.
    assert_eq!(ConditionalType::from("\\foo"), ConditionalType::If);
    assert_eq!(ConditionalType::from(""), ConditionalType::If);
  }

  #[test]
  fn conditional_type_equality() {
    assert_eq!(ConditionalType::If, ConditionalType::If);
    assert_ne!(ConditionalType::If, ConditionalType::Else);
  }

  #[test]
  fn conditional_default_fields() {
    let c = Conditional::default();
    assert!(c.paramlist.is_none());
    assert!(c.test.is_none());
    assert_eq!(c.conditional_type, ConditionalType::Unknown);
    assert!(c.skipper.is_none());
  }

  #[test]
  fn conditional_partial_eq_by_cs() {
    // PartialEq ignores conditional_type, skipper etc., compares by cs.
    let a = Conditional::default();
    let b = Conditional::default();
    assert!(a == b, "defaults have same cs");
  }

  #[test]
  fn conditional_is_expandable() {
    let c = Conditional::default();
    assert!(c.is_expandable());
    // Conditionals are NOT definitions (they're expandable machinery).
    // Actually the default Object::is_definition returns false; the
    // trait default applies here.
  }

  #[test]
  fn conditional_display_is_cs_text() {
    let c = Conditional::default();
    let s = format!("{c}");
    assert_eq!(s, "Conditional");
  }

  #[test]
  fn conditional_get_parameters_none_by_default() {
    let c = Conditional::default();
    assert!(c.get_parameters().is_none());
  }

  /// A conditional left by an `Err` (here a read budget's, which a title-page check or a rehearsal catches and goes
  /// on) takes its if-frame with it, as Perl's `local $LaTeXML::IFFRAME` (Conditional.pm:66) unwinds on `die`: a frame
  /// left behind keeps `open_conditional_count()` above zero, and the fragment-yield seam never yields again.
  #[test]
  fn an_err_inside_a_conditional_takes_its_if_frame_with_it() {
    use crate::{
      common::local_assignments::{
        expire_current_token, initialize_localized, local_current_token, open_conditional_count,
      },
      gullet::{read_budget, reading_from_mouth, unread},
      mouth::Mouth,
    };
    let conditional = |cs: &str, conditional_type, test: Option<ConditionalClosure>| Conditional {
      cs: T_CS!(cs),
      test,
      conditional_type,
      ..Conditional::default()
    };
    let body = || Tokens::new(vec![T_LETTER!("a"); 10]);
    let read_budget_failed = |defn: &Conditional, cs: &str| -> bool {
      local_current_token(T_CS!(cs));
      let result = reading_from_mouth(Mouth::default(), || {
        unread(body());
        let _budget = read_budget(3);
        defn.invoke(false)
      });
      expire_current_token();
      matches!(result.unwrap_err().category, ErrorCategory::ReadBudget)
    };
    initialize_localized();
    // `\iffalse` breaching the budget while it skips its false branch
    let iffalse = conditional(
      "\\iffalse",
      ConditionalType::If,
      Some(Rc::new(|_| Ok(false))),
    );
    assert!(read_budget_failed(&iffalse, "\\iffalse"));
    assert_eq!(open_conditional_count(), 0, "the skip's Err");
    // a test whose own read fails (`\ifnum` reading its number)
    let failing = conditional(
      "\\ifnum",
      ConditionalType::If,
      Some(Rc::new(|_| {
        loop {
          gullet::read_token()?;
        }
      })),
    );
    assert!(read_budget_failed(&failing, "\\ifnum"));
    assert_eq!(open_conditional_count(), 0, "the test's Err");
    // `\else` of a true branch breaching the budget while it skips to `\fi`
    let frame = Rc::new(RefCell::new(IfFrame {
      token:            T_CS!("\\iftrue"),
      start:            Locator::default(),
      parsing:          false,
      elses:            false,
      ifid:             1,
      predicted_closed: false,
    }));
    push_if_frame(Rc::clone(&frame));
    let else_ = conditional("\\else", ConditionalType::Else, None);
    assert!(read_budget_failed(&else_, "\\else"));
    assert_eq!(open_conditional_count(), 0, "the else's skip's Err");
    pop_if_frame();
  }

  /// The self-check of an undefined `\ifX` stubbed as `\iffalse` because a dry run of its skip found it closed
  /// (`gullet::input_closes_conditional`): a skip of that use that falls off the end anyway raises an `internal` Error
  /// naming it, beside the skip's own. Desynchronised by hand here: the dry run and the skip share one routine, so no
  /// input makes them disagree. The note goes to the next if-frame only, and only for the name it was made for.
  #[test]
  fn a_stub_predicted_closed_whose_skip_runs_off_is_an_internal_error() {
    use crate::{
      common::local_assignments::{
        expire_current_token, initialize_localized, local_current_token,
      },
      gullet::{reading_from_mouth, unread},
      mouth::Mouth,
      util::logger::{bind_log, flush_log},
    };
    let iffalse = Conditional {
      cs: T_CS!("\\iffalse"),
      test: Some(Rc::new(|_| Ok(false))),
      conditional_type: ConditionalType::If,
      ..Conditional::default()
    };
    // `\ifX` invoked as `\iffalse` over a text with no `\fi`: the log's Error lines
    let run_off = |noted: Option<&str>| -> Vec<String> {
      if let Some(cs) = noted {
        note_predicted_closed(T_CS!(cs));
      }
      bind_log();
      local_current_token(T_CS!("\\ifX"));
      reading_from_mouth(Mouth::default(), || {
        unread(Tokens::new(vec![T_LETTER!("a"); 3]));
        iffalse.invoke(false)
      })
      .unwrap();
      expire_current_token();
      flush_log()
        .lines()
        .filter(|line| line.starts_with("Error:"))
        .map(|line| {
          line
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string()
        })
        .collect()
    };
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    initialize_localized();
    assert_eq!(run_off(None), ["Error:expected:\\fi"], "unpredicted");
    assert_eq!(
      run_off(Some("\\ifX")),
      ["Error:internal:\\ifX", "Error:expected:\\fi"],
      "predicted closed"
    );
    assert_eq!(run_off(None), ["Error:expected:\\fi"], "the note is spent");
    assert_eq!(
      run_off(Some("\\ifY")),
      ["Error:expected:\\fi"],
      "another name's note"
    );
    assert_eq!(
      run_off(None),
      ["Error:expected:\\fi"],
      "that note is spent too"
    );
  }

  #[test]
  fn conditional_options_default_all_none() {
    let o = ConditionalOptions::default();
    assert!(o.scope.is_none());
    assert!(o.locked.is_none());
    assert!(o.skipper.is_none());
  }
}
