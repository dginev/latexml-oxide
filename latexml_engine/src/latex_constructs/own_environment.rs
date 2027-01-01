//! The environments whose `\begin{X}` is a control sequence of its own (Perl's "Magic cs!",
//! latex_constructs.pool.ltxml:196-200), and where the document's own `\X` is what `\begin{X}` runs.
//! OXIDIZED_DESIGN_DIVERGENCES #1589.

use latexml_core::{
  binding::def::macro_environment::{BEGIN_ENVIRONMENT, END_ENVIRONMENT},
  common::arena::SymStr,
  definition::{
    expandable::Expandable,
    native::{self, adds_to_native, meets, runs},
    origin::DefinitionOrigin,
  },
};

use super::*;

pub(super) const BEGIN_RUNS: &str = "\\lx@begin@runs";
pub(super) const BEGIN_INDIRECTED: &str = "\\lx@env@indirected";

pub(super) fn load() -> Result<()> {
  // What the `\begin{X}` and `\end{X}` of `def_macro_environment` run.
  DefMacro!(T_CS!(BEGIN_ENVIRONMENT), "{}{}", sub[(env, start)] {
    let env = env.owned_tokens().unwrap_or_default();
    let start = start.owned_tokens().unwrap_or_default();
    let name = env.to_string();
    Ok(Tokens::new(open(&name, env, BEGIN_RUNS, start.unlist())?))
  });
  DefMacro!(T_CS!(END_ENVIRONMENT), "{}{}", sub[(env, end)] {
    let end = end.owned_tokens().unwrap_or_default();
    Ok(Tokens::new(close(&env.to_string(), end.unlist())))
  });
  // `\begin`'s own `\csname X\endcsname` comes next: the group is its (stomach/environment_group.rs).
  DefPrimitive!("\\lx@begin@runs{}", sub[(env)] { begin_runs_command(&env.to_string()); });
  // The same where `{X}` has a `\begin{X}` too: recorded inside the group, for `\end{X}` to run `\endX` (sect01.rs).
  DefPrimitive!("\\lx@env@indirected{}", sub[(env)] {
    let name = env.to_string();
    assign_value(&s!("lx@env@indirected@{name}"), Stored::Bool(true), None);
    begin_runs_command(&name);
  });
  Ok(())
}

/// What `\begin{name}` runs in its group (latex.ltx:15349-15364): `\@currenvir`, the `begin` hooks and `start`, which
/// `runs` announces ([`BEGIN_RUNS`], [`BEGIN_INDIRECTED`]). `env` is the name as written.
pub(super) fn open(name: &str, env: Tokens, runs: &str, start: Vec<Token>) -> Result<Vec<Token>> {
  let runs = Invocation!(T_CS!(runs), vec![Tokens::new(Explode!(name))]);
  let mut out = vec![T_CS!("\\begingroup")];
  // (etoolbox's private `@atbegin` store after `\@currenvir`, as its patch of `\begin` puts it, etoolbox.sty:1803-1814;
  // Perl's before, KNOWN_PERL_ERRORS #1405)
  out.extend(Invocation!(T_CS!("\\lx@setcurrenvir"), vec![env]).unlist());
  if let Some(after) = lookup_tokens(&format!("@environment@{name}@atbegin")) {
    out.extend(after.unlist());
  }
  out.extend(env_hook_tokens(name, "begin"));
  out.extend(runs.unlist());
  out.extend(start);
  Ok(out)
}

/// What `\end{name}` runs in that group (latex.ltx:15386-15390): the `end` hooks, `end` and the group's own end.
pub(super) fn close(name: &str, end: Vec<Token>) -> Vec<Token> {
  let mut out = lookup_tokens(&format!("@environment@{name}@atend"))
    .map(Tokens::unlist)
    .unwrap_or_default();
  out.extend(env_hook_tokens(name, "end"));
  out.extend(end);
  // latex.ltx:15389 `\@checkend{#1}` before the `\endgroup`. Not for a
  // nameless `\end` (AMS-TeX's document end read as LaTeX's `\end`, 0902.2535,
  // alg-geom9410004): there `\end` + "" is `\end` itself, which would take
  // `\lx@checkend` as its argument, as TeX's `\end` would take `\@checkend`,
  // and leave `{}` behind. A nameless `\end` names no environment to check;
  // skipping it is this binding's choice (no latex.ltx or tex.web rule), kept
  // because the doubled diagnostic carries nothing (cond-mat9211014 shows the
  // same capture through a `\let\endX\end`, which is left as TeX does it).
  if !name.is_empty() {
    out.push(T_CS!("\\lx@checkend"));
    out.push(T_BEGIN!());
    out.extend(Explode!(name));
    out.push(T_END!());
  }
  out.push(T_CS!("\\endgroup"));
  out
}

/// Are `\begin{name}` and `\end{name}` copies of the commands `\Y` and `\endY` of an environment `{Y}` of ours
/// (ieeetran_cls.rs, after IEEEtran.cls.ltxml:369-380)? `\Y` opens no group, so `\begin` and `\end` give it theirs.
pub(super) fn begins_by_command(name: &str) -> bool {
  let command = |own: String| {
    native::command_meant(&T_CS!(own)).map(|(cs, _)| cs.with_cs_name(|cs| cs.replacen('\\', "", 1)))
  };
  command(s!("\\begin{{{name}}}")).is_some_and(|start| {
    is_defined_token(&environment_start(&start))
      && command(s!("\\end{{{name}}}")) == Some(s!("end{start}"))
  })
}

/// Is `{name}` what LaTeX's `\begin{X}` makes it by running `\X` (latex.ltx:15346-15391)? Where `\X` is a copy of another
/// command, or adds to our `{X}` (its `\endX` too), or runs another display of ours, and [`tex_ends_our_display`] is false.
/// Any other `\X` (a vector, latex.ltx's `{eqnarray}` again) leaves `\begin{X}` ours. OXIDIZED_DESIGN_DIVERGENCES #1589.
pub(super) fn document_environment_runs(name: &str) -> bool {
  // (a theorem's declaration is written over our commands: sect01.rs `theorem_runs_its_macros` tells its changes)
  if is_theorem(name) {
    return false;
  }
  let start = T_CS!(s!("\\{name}"));
  let end = T_CS!(s!("\\end{name}"));
  let own_begin = T_CS!(s!("\\begin{{{name}}}"));
  let own_end = T_CS!(s!("\\end{{{name}}}"));
  if tex_ends_our_display(&start, &end, &own_begin) {
    return false;
  }
  // (a class's `\begin{X}` may be another environment of ours: IEEEtran.cls.ltxml:359-370, `{IEEEitemize}`)
  let names =
    |cs: Token, own: Token, command: Token| [cs, command, native::own_name(&own).unwrap_or(cs)];
  let starts = names(start, own_begin, environment_start(name));
  let ends = names(end, own_end, environment_end(name));
  copies_another(&start, &starts, &own_begin)
    || adds_to_native(&start, &starts, Some(own_begin))
    || adds_to_native(&end, &ends, Some(own_end))
    || runs_another_display(&start, name)
}

/// Does the environment command `cs`, whose `ours` are our names of it, mean another command by a `\let`, the
/// document's or a file's (`\let\align\foo`; a class's `\let\subequations\CUPsub`, 2505.15463)? No lock refuses one
/// (Perl too, Package.pm:383-390); a cleared `\X` (`\let\X\relax`) means nothing, and one that runs `itself`, the
/// `\begin{X}`, is no copy, as in [`adds_to_native`] (2102.08340's list; TeX stops there, tex.web §274).
fn copies_another(cs: &Token, ours: &[Token], itself: &Token) -> bool {
  cs.with_cs_name(names_document_command)
    && !cs.defined_as(&T_CS!("\\relax"))
    && native::command_meant(cs).is_some_and(|(command, _)| {
      // (the command's own text is read whoever wrote it; one that names `\X` too changes it first and ends,
      // `\let\itemize\enumerate\begin{itemize}`)
      let through = |defn: &Expandable| defn.cs == command || from_file(defn);
      !ours.contains(&command)
        && (!runs(cs, through, |t| t == itself) || runs(cs, through, |t| t == cs))
    })
}

/// Does the document's `\X`, for a display `{X}` of ours, open one that `\endX` ends as TeX does, by `$$`
/// (latex.ltx:15739), or not at all? In a display of ours `$$` runs `\end{X}`, so `\endX` again, without end
/// (math0001176, math0205305, math0410058, math0601531, math0611499, math9912101).
fn tex_ends_our_display(start: &Token, end: &Token, own_begin: &Token) -> bool {
  // (`{displaymath}` is `\[`, latex.ltx:15734: `$$` does end it, but not where `\]` ends another, amsmath's `{equation*}`)
  let dollars_end = |name: &str| name == "displaymath" && !bracket_ends_ours();
  let opens = |t: &Token| begins_display(t).is_some_and(|name| !dollars_end(&name));
  let reaches = |cs: &Token, is: &dyn Fn(&Token) -> bool| is(cs) || runs(cs, from_file, is);
  // (a cleared `\endX` leaves the end to a `$$` in the text)
  let is_cleared = !is_defined_token(end) || x_equals(end, &T_CS!("\\@empty"));
  let states_the_end = states_display_end(end, &[]) || meets(end, in_tex, states_display_end);
  (is_cleared || states_the_end)
    && opens_display(own_begin)
    && reaches(start, &opens)
    && !reaches(start, &ends_display)
    && !reaches(end, &ends_display)
}

/// Is `t`, with what follows it, TeX's own end of a display, `$$` or LaTeX's `\]`?
fn states_display_end(t: &Token, rest: &[Token]) -> bool {
  let shift = |t: &Token| t.defined_as(&T_MATH!());
  (shift(t) && rest.first().is_some_and(shift))
    || (t.defined_as(&T_CS!("\\]")) && !bracket_ends_ours())
}

/// Does `\]` end another display of ours, as amsmath's `\end{equation*}` (amsmath.sty:2951)?
fn bracket_ends_ours() -> bool { runs(&T_CS!("\\]"), |_| true, ends_display) }

/// Is `defn` TeX's text: the document's, a raw file's, or latex.ltx's (`\dollardollar@end`, its name for `$$` since 2024)?
fn in_tex(defn: &Expandable) -> bool {
  from_file(defn)
    || matches!(
      defn.origin,
      DefinitionOrigin::LatexDump | DefinitionOrigin::Format
    )
}

/// Is `defn` the document's or a raw file's?
fn from_file(defn: &Expandable) -> bool { !defn.origin.is_latexml_owned() }

/// Does `start`, the document's `\name`, run a display environment of ours that is not `{name}`, by a `\let`, by `\Y` or
/// by `\begin{Y}`?
fn runs_another_display(start: &Token, name: &str) -> bool {
  let other = |t: &Token| begins_display(t).is_some_and(|other| other != name);
  other(start) || runs(start, from_file, other)
}

/// The display environment `{Y}` of ours whose `\Y` or `\begin{Y}` is what `t` means.
fn begins_display(t: &Token) -> Option<String> {
  let own = native::own_name(t)?;
  environment_of(&own, "\\begin{", "\\").filter(|_| opens_display(&own))
}

/// Does `t` mean the `\endY` or `\end{Y}` of a display environment `{Y}` of ours?
fn ends_display(t: &Token) -> bool {
  native::own_name(t)
    .and_then(|own| environment_of(&own, "\\end{", "\\end"))
    .is_some_and(|name| {
      // (amsmath's `{gather}` has a `\gather` only)
      opens_display(&T_CS!(s!("\\begin{{{name}}}"))) || opens_display(&T_CS!(s!("\\{name}")))
    })
}

/// The `Y` of our command `own`, named `braced` + `Y}` or `bare` + `Y`, where `{Y}` is an environment.
fn environment_of(own: &Token, braced: &str, bare: &str) -> Option<String> {
  let name = own.with_cs_name(|cs| {
    cs.strip_prefix(braced)
      .and_then(|cs| cs.strip_suffix('}'))
      .or_else(|| cs.strip_prefix(bare))
      .map(ToString::to_string)
  })?;
  (is_defined(&s!("\\end{{{name}}}")) || is_defined(&s!("\\end{name}"))).then_some(name)
}

/// Does our command `cs` open a display: a constructor in display mode (`{equation}`, `{multline}`), or a group of
/// equations, whose rows `\@equationgroup@numbering` numbers?
fn opens_display(cs: &Token) -> bool {
  let numbering = T_CS!("\\@equationgroup@numbering");
  let display: SymStr = pin!("display_math");
  let opens = |t: &Token| {
    t.defined_as(&numbering)
      || with_meaning(t, |meaning| {
        matches!(meaning, Some(Stored::Constructor(c))
          if c.declared_mode.is_some_and(|declared| declared.mode == Some(display)))
      })
  };
  opens(cs) || runs(cs, |_| true, opens)
}
