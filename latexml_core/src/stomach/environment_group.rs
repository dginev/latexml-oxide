//! Whose group an environment's mode belongs to: `\begin{X}` is `\begingroup\X`, `\end{X}` is `\endX\endgroup`
//! (latex.ltx:15346-15391), and neither `\X` nor `\endX` opens or closes a group. So X's mode is bound in the frame
//! `\begin` opened, below what a begin hook left open, whether `\begin{X}` is one constructor or runs `\X`.

use super::*;

/// On each frame a begin hook left open above `\begin`'s group: what stands there stands in that group ([`begin_group`]).
const LEFT_BY_HOOK: &str = "lx@env@hook@left";
/// On the top frame, the count of a begin hook's boxing groups above X's frame ([`begin_body_in_frame`]).
const HOOK_BOXES: &str = "lx@env@hook@boxes";
/// The marks of an environment's frame: `\begin`'s, and that of an `\X`.
const BEGIN_END: &str = "lx@env@begin@end";
const BARE_END: &str = "lx@env@bare@end";
/// On a frame whose end a group's closer handed back (`close_environment_frame`).
const ENDED_BY_GROUP: &str = "lx@env@ended@by@group";

/// `\begin{name}` runs `\name` next, after its hooks: marks its group with its `\end{name}`, and what they left open.
pub fn begin_runs_command(name: &str) {
  let own = |frame: &usize| {
    is_value_bound("current_environment", Some(*frame))
      && matches!(value_in_frame("current_environment", *frame),
        Some(Stored::String(open)) if arena::with(open, |open| open == name))
  };
  if let Some(group) = (0..get_frame_depth()).find(own) {
    let end = T_CS!(format!("\\end{{{name}}}"));
    bind_value_in_frame(BEGIN_END, group, Stored::Token(end));
    for frame in 0..group {
      bind_value_in_frame(LEFT_BY_HOOK, frame, Stored::Bool(true));
    }
  }
}

/// The `\end{X}` of the `\begin{X}` in whose group the input stands, when no environment's mode is begun in that group:
/// a command `\Y` begins its own there, `\begin`'s `\X` or one typed in the body. `None` in a group of the body's.
pub fn begin_group() -> Option<Token> {
  let group = (0..get_frame_depth()).find(|&frame| !is_value_bound(LEFT_BY_HOOK, Some(frame)))?;
  if !is_value_bound(BEGIN_END, Some(group))
    || is_value_bound("BOUND_MODE", Some(group))
    || !is_begingroup(group)
  {
    return None;
  }
  match value_in_frame(BEGIN_END, group) {
    Some(Stored::Token(end)) => Some(end),
    _ => None,
  }
}

/// The stack frame (0 = innermost) `\begin{X}` opened, marked with its `end`, where X's mode is begun: under the plain
/// groups or text-mode environments a begin hook left open (2001.02707). `None` for a math mode and a TeX group of X's
/// own, which TeX opens inside those, and under a math mode, a box or a bare `\X` (row QA47REB).
pub fn environment_frame_under_hook_groups(end: &Token, mode: &str) -> Option<usize> {
  if bindable_mode(mode).is_some_and(|bound| bound.ends_with("math")) {
    return None;
  }
  let depth = get_frame_depth();
  for frame in 0..depth {
    let tex_group = is_value_bound("lx@env@tex@group", Some(frame));
    if marked_with(end, frame) {
      return (!tex_group).then_some(frame);
    }
    if is_value_bound(BEGIN_END, Some(frame)) {
      // A hook's own text-mode environment (`center`): stepped past, as TeX nests it in X's group.
      let math = is_value_bound("IN_MATH", Some(frame))
        && matches!(value_in_frame("IN_MATH", frame), Some(Stored::Bool(true)));
      if tex_group || math {
        return None;
      }
      continue;
    }
    if ["BOUND_MODE", "MODE", "IN_MATH", BARE_END]
      .iter()
      .any(|key| is_value_bound(key, Some(frame)))
    {
      return None;
    }
  }
  None
}

fn marked_with(end: &Token, frame: usize) -> bool {
  is_value_bound(BEGIN_END, Some(frame))
    && matches!(value_in_frame(BEGIN_END, frame), Some(Stored::Token(t)) if &t == end)
}

/// [`begin_mode_for`] for X in its own frame ([`environment_frame_under_hook_groups`]), else in the one on top; returns
/// the frame. The mode ends with X; a hook environment's stays in force on top, as does the text font `set_mode_from`
/// binds there when a text mode is begun from math.
pub(crate) fn begin_mode_under_hook_groups(
  mode: &str,
  end: &Token,
  names: &[Token],
) -> Result<usize> {
  if environment_frame_under_hook_groups(end, mode).is_none_or(|frame| frame == 0) {
    begin_mode_for(mode, true, names)?;
    return Ok(0);
  }
  const KEYS: [&str; 3] = ["BOUND_MODE", "MODE", "IN_MATH"];
  let shadowed = KEYS.map(|key| {
    is_value_bound(key, Some(0))
      .then(|| value_in_frame(key, 0))
      .flatten()
  });
  begin_mode_for(mode, true, names)?;
  // Found by its marker after `begin_mode_for`, whose `leave_horizontal` may change the depth.
  let Some(frame) = (1..get_frame_depth()).find(|&frame| marked_with(end, frame)) else {
    return Ok(0);
  };
  for (key, old) in KEYS.into_iter().zip(shadowed) {
    if is_value_bound(key, Some(0))
      && let Some(value) = value_in_frame(key, 0)
    {
      match old {
        Some(old) => bind_value_in_frame(key, 0, old),
        None => unbind_value_in_frame(key, 0),
      }
      bind_value_in_frame(key, frame, value);
    }
  }
  Ok(frame)
}

/// Makes `\begin`'s frame, where `\X` began its mode, a box of X's own: its body ends with it, not with a hook's group.
pub fn begin_body_in_frame(frame: usize) {
  let boxes = |frame: &usize| {
    matches!(
      value_in_frame("groupNonBoxing", *frame),
      Some(Stored::Bool(false))
    )
  };
  let hook_boxes = (0..frame).filter(boxes).count();
  if hook_boxes > 0 {
    assign_frame_value(HOOK_BOXES, Stored::Int(hook_boxes as i64));
  }
  bind_value_in_frame("groupNonBoxing", frame, Stored::Bool(false));
  let opener = get_current_token().unwrap_or(T_BEGIN!());
  stomach_root().borrow_mut().boxing.push(opener);
}

/// How many boxing groups a begin hook left open above the frame of the environment whose body is read here.
fn take_hook_boxes() -> usize {
  if !is_value_bound(HOOK_BOXES, Some(0)) {
    return 0;
  }
  let boxes = lookup_int(HOOK_BOXES);
  unbind_value_in_frame(HOOK_BOXES, 0);
  usize::try_from(boxes).unwrap_or(0)
}

/// A constructor's body ([`digest_next_body`]): to the end of its own boxing level, below a begin hook's groups.
pub(crate) fn digest_captured_body() -> Result<Vec<Digested>> {
  let level = stomach_root()
    .borrow()
    .boxing
    .len()
    .saturating_sub(take_hook_boxes());
  digest_body(None, false, level)
}

/// Is `frame` the group of a `\begin` whose begin code's `\X` began its mode in it?
fn begun_by_command(frame: usize) -> bool {
  is_value_bound(BEGIN_END, Some(frame)) && is_value_bound(BARE_END, Some(frame))
}

/// Does a `}` meet such a group? The `\begingroup` is TeX's: "Extra }, or forgotten \endgroup" (tex.web §1069).
pub(super) fn in_group_of_begin() -> bool { begun_by_command(0) }

/// What `\endX` ends, `end` its name: the innermost command environment, if no `\begin{Y}` of its body is still open
/// (else nothing: `\@checkend` compares, latex.ltx:15389). `\begin`'s group stays for its own `\endgroup`, a second
/// `\endX` there silent (2511.22419, 2608.07836). With no environment open, one Warning (KNOWN_PERL_ERRORS #674).
pub fn end_command_environment(mode: &str, end: Token) -> Result<()> {
  let depth = get_frame_depth();
  // (under `\begingroup`s the body left open, which `\end`'s `\endgroup` closes first, and what X's begin hook left)
  let frame = (0..depth)
    .find(|&frame| !is_plain_group(frame) && !is_value_bound(LEFT_BY_HOOK, Some(frame)))
    .unwrap_or(0);
  let bound_mode = bindable_mode(mode).unwrap_or_default();
  let command_in_mode = |frame: usize| {
    is_value_bound(BARE_END, Some(frame))
      && is_value_bound("BOUND_MODE", Some(frame))
      && matches!(value_in_frame("BOUND_MODE", frame),
        Some(Stored::String(bound)) if arena::with(bound, |bound| bound == bound_mode))
  };
  if frame > 0 && begun_by_command(frame) && command_in_mode(frame) {
    if mode.ends_with("vertical") {
      leave_horizontal_internal();
    }
    let under_a_box =
      (0..frame).any(|frame| is_value_bound(LEFT_BY_HOOK, Some(frame)) && !is_begingroup(frame));
    end_environment_in_open_group(frame)?;
    stomach_root().borrow_mut().body_over = under_a_box;
    return Ok(());
  }
  let bound = |key: &str, frame: usize| is_value_bound(key, Some(frame));
  if bound(BEGIN_END, frame)
    && bound("BOUND_MODE", frame)
    && !bound(BARE_END, frame)
    && !bound(ENDED_BY_GROUP, frame)
    && (frame + 1..depth).any(command_in_mode)
  {
    return Ok(());
  }
  let environment = [BARE_END, BEGIN_END, ENDED_BY_GROUP]
    .iter()
    .any(|key| bound(key, 0));
  // (X's own group under a `{` the body left open: `\end`'s `\endgroup` meets that, tex.web §1065, and says so)
  let under_a_group = |frame| {
    begun_by_command(frame)
      && matches!(value_in_frame("lx@env@bare@end@shown", frame), Some(Stored::Token(t)) if t == end)
  };
  if environment && bound("BOUND_MODE", 0) {
    end_mode(mode)?;
  } else if !bound("current_environment", 0) && !(0..depth).any(under_a_group) {
    Warn!(
      "unexpected",
      end,
      s!("{end} without an environment open: no environment frame to end")
    );
  }
  Ok(())
}

/// What an `\end{Y}` that is one constructor ends: the mode and its group, `\begin`'s too where a command `\X` began the
/// mode in it (`\begin{thm} … \end{lem}`).
pub fn end_mode_and_group(mode: &str) -> Result<()> {
  let begun = in_group_of_begin();
  end_mode(mode)?;
  if begun && !in_group_of_begin() {
    pop_stack_frame(true)?;
  }
  Ok(())
}

/// Is `frame` a `\begingroup`'s?
fn is_begingroup(frame: usize) -> bool {
  is_value_bound("groupNonBoxing", Some(frame))
    && matches!(
      value_in_frame("groupNonBoxing", frame),
      Some(Stored::Bool(true))
    )
}

/// Is `frame` a `\begingroup` in which nothing else was begun?
fn is_plain_group(frame: usize) -> bool {
  is_begingroup(frame)
    && [
      "BOUND_MODE",
      BEGIN_END,
      BARE_END,
      ENDED_BY_GROUP,
      "current_environment",
    ]
    .iter()
    .all(|key| !is_value_bound(key, Some(frame)))
}

/// Ends the environment whose frame is `own`, its paragraph over, and leaves the frame open as the plain `\begingroup`
/// it is in TeX: the element-closing work runs in the body, as `end_mode`'s pop runs it; the mode, the marks and the
/// boxing level go; the frame's other local values hold until its `\endgroup`.
pub(super) fn end_environment_in_open_group(own: usize) -> Result<()> {
  if let Some(Stored::VecDequeStored(work)) = replace_value_in_frame(
    "beforeAfterGroup",
    own,
    Stored::VecDequeStored(VecDeque::new()),
  ) {
    digest_before_after_group(work)?;
  }
  for key in [
    "BOUND_MODE",
    "MODE",
    "IN_MATH",
    BARE_END,
    "lx@env@bare@end@shown",
    "lx@env@bare@shown",
    ENDED_BY_GROUP,
    "lx@env@tex@group",
    "lx@until@terminal",
    "lx@until@depth",
    // (a second `\end{X}` over this group runs X's end hooks again, as `\@currenvir` still names X)
    END_HOOKS_RAN,
  ] {
    unbind_value_in_frame(key, own);
  }
  replace_value_in_frame("groupNonBoxing", own, Stored::Bool(true));
  stomach_root().borrow_mut().boxing.pop();
  Ok(())
}
