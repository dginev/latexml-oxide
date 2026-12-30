//! The environments whose `\begin{X}` is a control sequence of its own (Perl's "Magic cs!",
//! latex_constructs.pool.ltxml:196-200), and where the document's own `\X` is what `\begin{X}` runs.
//! OXIDIZED_DESIGN_DIVERGENCES #1589.

use latexml_core::{
  binding::def::macro_environment::{BEGIN_ENVIRONMENT, END_ENVIRONMENT},
  common::arena::SymStr,
  definition::native::{self, adds_to_native, runs},
};

use super::*;

pub(super) const BEGIN_RUNS: &str = "\\lx@begin@runs";
pub(super) const BEGIN_INDIRECTED: &str = "\\lx@env@indirected";
/// The environment a binding's own `\begin{X}` opens next, in this group: ours, whatever the document made of `\X`.
const BEGINS_NATIVE: &str = "lx@begin@native";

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
  // A binding that writes `\begin{X}…\end{X}` itself means our `{X}` (caption's `\captionof`, which in LaTeX opens no
  // float: under apa6's `man` mode endfloat's `\figure` read the rest of the file as its body, 2512.16489).
  DefPrimitive!("\\lx@begin@native{}", sub[(env)] {
    assign_value(BEGINS_NATIVE, env.to_string(), None);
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
/// command, or adds to our `{X}` (its `\endX` too), or runs another display of ours. Any other `\X` of the document's
/// (a vector, latex.ltx's `{eqnarray}` again) leaves `\begin{X}` ours. Witnesses: OXIDIZED_DESIGN_DIVERGENCES #1589.
pub(super) fn document_environment_runs(name: &str) -> bool {
  // (a theorem's declaration is written over our commands: sect01.rs `theorem_runs_its_macros` tells its changes)
  if is_theorem(name)
    || (is_value_bound(BEGINS_NATIVE, None) && lookup_string(BEGINS_NATIVE) == name)
  {
    return false;
  }
  let start = T_CS!(s!("\\{name}"));
  let end = T_CS!(s!("\\end{name}"));
  let own_begin = T_CS!(s!("\\begin{{{name}}}"));
  let own_end = T_CS!(s!("\\end{{{name}}}"));
  // (a class's `\begin{X}` may be another environment of ours: IEEEtran.cls.ltxml:359-370, `{IEEEitemize}`)
  let names =
    |cs: Token, own: Token, command: Token| [cs, command, native::own_name(&own).unwrap_or(cs)];
  let starts = names(start, own_begin, environment_start(name));
  let ends = names(end, own_end, environment_end(name));
  copies_another(&start, &starts)
    || adds_to_native(&start, &starts, Some(own_begin))
    || adds_to_native(&end, &ends, Some(own_end))
    || runs_another_display(&start, name)
}

/// Does the environment command `cs`, whose `ours` are our names of it, mean another command by a `\let`, the
/// document's or a file's (`\let\align\foo`; a class's `\let\subequations\CUPsub`, 2505.15463)? No lock refuses one
/// (Perl too, Package.pm:383-390, whose `\begin{X}` does not read it); a cleared `\X` (`\let\X\relax`) means nothing.
fn copies_another(cs: &Token, ours: &[Token]) -> bool {
  cs.with_cs_name(names_document_command)
    && !cs.defined_as(&T_CS!("\\relax"))
    && native::command_meant(cs).is_some_and(|(command, _)| !ours.contains(&command))
}

/// Does `start`, the document's `\name`, run a display environment of ours that is not `{name}`, by a `\let`, by `\Y` or
/// by `\begin{Y}`?
fn runs_another_display(start: &Token, name: &str) -> bool {
  let other = |t: &Token| {
    native::own_name(t).is_some_and(|cs| {
      let environment = cs.with_cs_name(|cs| {
        cs.strip_prefix("\\begin{")
          .and_then(|cs| cs.strip_suffix('}'))
          .or_else(|| cs.strip_prefix('\\'))
          .map(ToString::to_string)
      });
      environment.is_some_and(|other| {
        other != name
          && (is_defined(&s!("\\end{{{other}}}")) || is_defined(&s!("\\end{other}")))
          && opens_display(&cs)
      })
    })
  };
  other(start) || runs(start, |defn| !defn.origin.is_latexml_owned(), other)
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
