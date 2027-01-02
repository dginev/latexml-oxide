use latexml_core::binding::preamble_commands::{
  close_subfile_preamble, end_subfile_preamble, reopen_for_subfile_preamble,
};

use crate::prelude::*;

LoadDefinitions!({
  // subfiles.sty:171 `\ifSubfilesClassLoaded{yes}{no}`: true when the
  // subfiles CLASS is driving (`\ver@subfiles.cls` defined) — the package
  // form takes the second branch (sshrc-insight). Guard:
  // `perfect_kernel_batch54::subfiles_class_loaded_test_is_defined`.
  DefMacro!(
    "\\ifSubfilesClassLoaded",
    "\\@ifundefined{ver@subfiles.cls}\\@secondoftwo\\@firstoftwo"
  );

  // Redefine \documentclass to do nothing in subfiles; the sub-file's preamble that follows, which subfiles.sty skips,
  // runs as a preamble (as standalone_sty.rs does only under `subpreambles`; row SUBFILESPREAMBLE) (`inPreamble`;
  // its `\AtBeginDocument` code is not run). It runs outside `\subfile`'s group, which reopens at the subfile's
  // `\begin{document}`: a package it loads stays whole, as it did before the group (OXIDIZED_DESIGN_DIVERGENCES #1288).
  // Also handles a subfile loaded from the main preamble (`inPreamble` already true; OXIDIZED_DESIGN #1594).
  DefPrimitive!(
    "\\lx@subfiles@documentclass PackageOptions SkipSpaces Semiverbatim []",
    {
      let depth = lookup_int(SUBFILES_DEPTH);
      // (the subfile's own: not one a file it `\input`s names, which reads one mouth deeper)
      let is_own_subfile_dc = depth > 0
        && is_value_bound(SUBFILES_GROUP, Some(0))
        && lookup_int(SUBFILES_GROUP) == depth
        && lookup_int(SUBFILES_MOUTH) == mouth_depth() as i64;
      let was_in_preamble = lookup_bool("inPreamble");
      if !was_in_preamble || is_own_subfile_dc {
        if is_own_subfile_dc {
          // What the subfile defined before its `\documentclass` stays for its preamble and body, as before the group
          // (subfiles' `\providecommand{\main}{..}` ahead of `\documentclass[\main/main.tex]{subfiles}`).
          let defined = top_frame_new_meanings();
          endgroup()?;
          for (key, meaning) in defined {
            assign_internal(TableName::Meaning, key, meaning, Some(Scope::Local));
          }
          assign_value(&subfiles_grouped(depth), false, Some(Scope::Global));
        }
        assign_value("lx@subpreamble@begindocument", Stored::Bool(true), None);
        // (one pdflatex never runs: its `\include` takes the document branch, silent; sect11.rs)
        assign_value("lx@subpreamble@skipped", Stored::Bool(true), None);
        if !was_in_preamble {
          assign_value("inPreamble", true, None);
          // (latex.ltx's preamble commands with it, `\@notprerr` again at its `\begin{document}`)
          reopen_for_subfile_preamble();
        }
      }
    }
  );
  Let!("\\documentclass", "\\lx@subfiles@documentclass");
  DefPrimitive!("\\lx@subfile@preamble@end", {
    end_subfile_preamble();
  });

  // A sub-file's \begin{document} and \end{document} hold a group in `internal_vertical`; those of a `\subfile` in
  // the main preamble (`preamble_armed()`, OXIDIZED_DESIGN #1594, KNOWN_PERL_ERRORS #1702) stay in the preamble, and
  // the main document's own \begin{document} runs after it.
  DefPrimitive!("\\lx@subfiles@fake@begindocument", {
    let nesting = lookup_int("subfiles_nesting") + 1;
    AssignValue!("subfiles_nesting" => nesting, Some(Scope::Global));
    // Make \end{document} close this fake \begin{document}
    Let!(
      "\\end{document}",
      "\\lx@subfiles@enddocument",
      Scope::Global
    );
    let depth = lookup_int(SUBFILES_DEPTH);
    let in_main_preamble = preamble_armed();
    let in_outer_subpreamble = depth > 0 && lookup_bool(&saved_subpreamble_bd(depth));
    if !in_main_preamble && !in_outer_subpreamble {
      assign_value("inPreamble", false, None);
    }
    assign_value("lx@subpreamble@begindocument", Stored::Bool(false), None);
    assign_value("lx@subpreamble@skipped", Stored::Bool(false), None);
    if !in_main_preamble && !in_outer_subpreamble {
      close_subfile_preamble();
    }
    if depth > 0 && !lookup_bool(&subfiles_grouped(depth)) {
      open_subfile_group(depth, -1);
    }
    if !in_main_preamble {
      begin_mode("internal_vertical")?;
      engine::latex_constructs::mark_frame_no_box();
    }
  });

  // subfiles.sty:95-97: the subfile ends at its `\end{document}`, what follows it in the file is not read.
  DefMacro!(
    "\\lx@subfiles@enddocument",
    "\\lx@subfiles@fake@enddocument\\endinput\\ignorespaces"
  );
  // subfiles.sty:33-58 changes `\begin` and `\end` themselves: no hook of theirs runs at these two (OD #1594).
  Let!(
    "\\lx@bypass@begin@document",
    "\\lx@subfiles@fake@begindocument",
    Scope::Global
  );
  Let!(
    "\\lx@bypass@end@document",
    "\\lx@subfiles@enddocument",
    Scope::Global
  );
  DefPrimitive!("\\lx@subfiles@fake@enddocument", {
    // A command form (`\proof{…}`, `\itemize{…}`) left open opened no group, so nothing of TeX ends it: its end runs here,
    // with no end mark (`environment_ended_by_group`; 2307.09552). One that opened a group is TeX's Error, kept.
    if is_value_bound("lx@env@bare@end", Some(0))
      && (!is_value_bound("lx@env@tex@group", Some(0))
        || lookup_string("lx@env@tex@group") == TexGroup::None.as_str())
      && let Some(Stored::Token(end)) = remove_value("lx@env@bare@end")
    {
      assign_frame_value("lx@env@ended@by@group", true);
      unread(Tokens::new(vec![
        end,
        T_CS!("\\lx@subfiles@fake@enddocument"),
      ]));
      return Ok(Vec::new());
    }
    let nesting = lookup_int("subfiles_nesting") - 1;
    AssignValue!("subfiles_nesting" => nesting, Some(Scope::Global));
    // Make sure the outermost \end{document} invokes our proper \end{document}
    if nesting == 0 {
      Let!(
        "\\end{document}",
        "\\lx@subfiles@saved@enddocument",
        Scope::Global
      );
    }
    if !preamble_armed() {
      end_mode("internal_vertical")?;
    }
  });

  // AtBeginDocument: after the main document starts, redirect nested
  // \begin{document}/\end{document} to the fake versions
  let _ = push_value("@at@begin@document", Tokens!(T_CS!("\\lx@subfiles@setup")));
  DefPrimitive!("\\lx@subfiles@setup", {
    AssignValue!(SUBFILES_MAIN_STARTED => true, Some(Scope::Global));
    AssignValue!("subfiles_nesting" => 0i64, Some(Scope::Global));
    Let!(
      "\\lx@subfiles@saved@enddocument",
      "\\end{document}",
      Scope::Global
    );
    Let!(
      "\\begin{document}",
      "\\lx@subfiles@fake@begindocument",
      Scope::Global
    );
  });

  // subfiles.sty:120-131 — `\subfile{f}` is `\subimport{\filename@area}{\filename@base}` (import.sty, which it
  // requires), the base keeping its extension (`\subfiles@split`'s `\filename@simple`), and `\subfileinclude` the
  // same through `\subincludefrom`: the subfile's own directory is searched first for what it inputs and the figures it
  // names, as pdflatex finds them (2209.05589's `\subfile{./sub/OPA_v2.tex}`, whose `\includegraphics{FigScheme.eps}`
  // live in `sub/`). Perl binds `\subfile` as `\input` (subfiles.sty.ltxml), so those figures were missing. The
  // subfile's body is inside `\subfiles@subfile`'s `\begingroup … \endgroup`, which Perl's binding does not take: its
  // local definitions end with it, and its `\endgroup` ends an environment it left open (2507.22160). Its preamble,
  // which TeX never runs, runs outside the group (OXIDIZED_DESIGN_DIVERGENCES #1288).
  RequirePackage!("import");
  DefMacro!("\\subfile{}", sub[(file)] { Ok(subfile_import("\\input", &Expand!(file).to_string())) });
  DefMacro!("\\subfileinclude{}", sub[(file)] { Ok(subfile_import("\\include", &Expand!(file).to_string())) });
  // The read inside the group, given the nesting at the `\subfile`: the import's path is set and restored outside it, so
  // the subfile's preamble, run outside the group, still finds its directory's packages.
  DefMacro!(
    "\\lx@subfiles@load{}{}{}",
    "\\lx@subfiles@begingroup#2{#3}\\lx@subfiles@end{#1}\\lx@subfiles@endgroup"
  );
  // subfiles.sty:132
  DefMacro!("\\subfix{}", "\\import@path#1");
  // `\subfiles@subfile`'s `\begingroup` (subfiles.sty:127), opened at the subfile's start; a subfile `\documentclass`
  // closes it for its preamble and its `\begin{document}` reopens it. In the main preamble, before
  // `\lx@subfiles@setup`, it arms the sub-file's boundaries for this load (OXIDIZED_DESIGN #1594).
  DefPrimitive!("\\lx@subfiles@begingroup", {
    let depth = lookup_int(SUBFILES_DEPTH) + 1;
    AssignValue!(SUBFILES_DEPTH => depth, Some(Scope::Global));
    // Save caller's sub-preamble flags per depth so nested `\subfile` loads (inside a subfile's
    // preamble or a `\documentclass`-only subfile inside a subfile's body) never clobber them.
    assign_value(
      &saved_subpreamble_bd(depth),
      Stored::Bool(lookup_bool("lx@subpreamble@begindocument")),
      Some(Scope::Global),
    );
    assign_value(
      &saved_subpreamble_skip(depth),
      Stored::Bool(lookup_bool("lx@subpreamble@skipped")),
      Some(Scope::Global),
    );
    if !lookup_bool(SUBFILES_MAIN_STARTED) && lookup_bool("inPreamble") && !preamble_armed() {
      AssignValue!(SUBFILES_PREAMBLE_ARMED_DEPTH => depth, Some(Scope::Global));
      AssignValue!("subfiles_nesting" => 0i64, Some(Scope::Global));
      Let!(
        "\\lx@subfiles@saved@begindocument",
        "\\begin{document}",
        Scope::Global
      );
      Let!(
        "\\lx@subfiles@saved@enddocument",
        "\\end{document}",
        Scope::Global
      );
      Let!(
        "\\begin{document}",
        "\\lx@subfiles@fake@begindocument",
        Scope::Global
      );
    }
    // (the subfile's file is read in the mouth its `\input` opens next)
    open_subfile_group(depth, mouth_depth() as i64 + 1);
    // subfiles.sty:128 `\subfiles@handleSubDocument`: in the group the file's `\documentclass` is subfiles' own,
    // whichever package (standalone, docmute) put its own in place since.
    Let!("\\documentclass", "\\lx@subfiles@documentclass");
  });
  // Its `\endgroup` (subfiles.sty:131), which pops the innermost group, as an environment the subfile left open; none
  // when the subfile ended in its preamble.
  DefPrimitive!("\\lx@subfiles@endgroup", {
    let depth = lookup_int(SUBFILES_DEPTH);
    AssignValue!(SUBFILES_DEPTH => depth - 1, Some(Scope::Global));
    if lookup_int(SUBFILES_PREAMBLE_ARMED_DEPTH) == depth {
      AssignValue!(SUBFILES_PREAMBLE_ARMED_DEPTH => 0i64, Some(Scope::Global));
      Let!(
        "\\begin{document}",
        "\\lx@subfiles@saved@begindocument",
        Scope::Global
      );
      Let!(
        "\\end{document}",
        "\\lx@subfiles@saved@enddocument",
        Scope::Global
      );
    }
    let prev_bd = lookup_bool(&saved_subpreamble_bd(depth));
    let prev_skip = lookup_bool(&saved_subpreamble_skip(depth));
    assign_value(
      "lx@subpreamble@begindocument",
      Stored::Bool(prev_bd),
      Some(Scope::Global),
    );
    assign_value(
      "lx@subpreamble@skipped",
      Stored::Bool(prev_skip),
      Some(Scope::Global),
    );
    if lookup_bool(&subfiles_grouped(depth)) {
      assign_value(&subfiles_grouped(depth), false, Some(Scope::Global));
      unread(Tokens::new(vec![T_CS!("\\endgroup")]));
    }
  });
  // The end of a subfile whose `\begin{document}` is still open (no `\end{document}`) ends it there: in subfiles.sty the
  // file just ends (its `\begin{document}` opens no group), and `\subfiles@subfile`'s `\endgroup` follows.
  DefPrimitive!("\\lx@subfiles@end{}", sub[(entry)] {
    let entry: i64 = entry.to_string().trim().parse().unwrap_or(0);
    if lookup_int("subfiles_nesting") > entry {
      let mut again = vec![T_CS!("\\lx@subfiles@fake@enddocument"), T_CS!("\\lx@subfiles@end"), T_BEGIN!()];
      again.extend(Explode!(&entry.to_string()));
      again.push(T_END!());
      unread(Tokens::new(again));
    }
  });
});

/// `\subfiles@subfile` (subfiles.sty:126-131): `\subimport{\filename@area}{\filename@base}` (`\subincludefrom` for
/// `reader` `\include`) in a `\begingroup … \endgroup`, the area of `file` up to its last `/` and the rest
/// (`\subfiles@split`, subfiles.sty:111-116). The name is unquoted first (2409.12749's
/// `\subfile{"./counterExample"}`): `\subfiles@split` parses it as written, so pdflatex's area keeps the quote (`"./`) and
/// a figure the subfile names fails with "Unbalanced quotes in file name"; a quoted name is one name, which TeX's own
/// lookups read unquoted (`\unquote@name`, latex.ltx:9654-9666).
fn subfile_import(reader: &str, file: &str) -> Tokens {
  let unquoted = file.replace('"', "");
  let file = unquoted.trim();
  let (area, base) = file
    .rfind('/')
    .map_or(("", file), |slash| (&file[..=slash], &file[slash + 1..]));
  let mut out = vec![
    T_CS!("\\lx@subimport"),
    T_BEGIN!(),
    T_CS!("\\lx@subfiles@load"),
    T_BEGIN!(),
  ];
  out.extend(Explode!(&lookup_int("subfiles_nesting").to_string()));
  out.extend([T_END!(), T_CS!(reader), T_END!(), T_BEGIN!()]);
  out.extend(Explode!(area));
  out.extend([T_END!(), T_BEGIN!()]);
  out.extend(Explode!(base));
  out.push(T_END!());
  Tokens::new(out)
}

/// How many `\subfile` loads are open, and (frame-local) the one whose group a frame is.
const SUBFILES_DEPTH: &str = "lx@subfiles@depth";
const SUBFILES_GROUP: &str = "lx@subfiles@group";
const SUBFILES_MOUTH: &str = "lx@subfiles@mouth";
/// Set once the main document's `@at@begin@document` has run `\lx@subfiles@setup`.
const SUBFILES_MAIN_STARTED: &str = "lx@subfiles@main@started";
/// Subfile depth at which preamble fake `\begin{document}` / `\end{document}` were armed (`0` when disarmed).
const SUBFILES_PREAMBLE_ARMED_DEPTH: &str = "lx@subfiles@preamble@armed@depth";

fn preamble_armed() -> bool { lookup_int(SUBFILES_PREAMBLE_ARMED_DEPTH) > 0 }

/// Whether the subfile load at `depth` has its group open.
fn subfiles_grouped(depth: i64) -> String { format!("lx@subfiles@grouped@{depth}") }

/// Caller's saved `lx@subpreamble@begindocument` / `lx@subpreamble@skipped` flags at `depth`.
fn saved_subpreamble_bd(depth: i64) -> String { format!("lx@subfiles@saved@subpre@bd@{depth}") }
fn saved_subpreamble_skip(depth: i64) -> String { format!("lx@subfiles@saved@subpre@skip@{depth}") }

/// Open the group of the subfile load at `depth`, whose own `\documentclass` is read at mouth depth `mouth` (none
/// once its body has begun: -1).
fn open_subfile_group(depth: i64, mouth: i64) {
  begingroup();
  assign_frame_value(SUBFILES_GROUP, depth);
  assign_frame_value(SUBFILES_MOUTH, mouth);
  assign_value(&subfiles_grouped(depth), true, Some(Scope::Global));
}
