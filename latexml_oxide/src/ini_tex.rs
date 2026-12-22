//! Format dump mode — Rust equivalent of Perl's iniTeX + DumpFile.
//!
//! Usage: `latexml_oxide --init=latex.ltx --dest=latex_dump.oxide`
//!
//! Follows Perl's make formats scaffold (Makefile.PL + Core.pm::iniTeX):
//! 1. Initialize the engine (load pools)
//! 2. Take a snapshot of the state
//! 3. Process the init file (e.g., latex.ltx) as raw TeX
//! 4. Compute the diff (what changed)
//! 5. Write the dump file with changed entries
//!
//! The resulting dump can be loaded at runtime to skip re-processing
//! the LaTeX kernel on every test run.

use std::{path::Path, sync::LazyLock};

// Process-once cached env var (see WISDOM #56 — getenv hot-path race).
static INIT_DEBUG: LazyLock<bool> =
  LazyLock::new(|| std::env::var_os("LATEXML_INIT_DEBUG").is_some());

use latexml_core::{
  binding::content::{InputDefinitionOptions, input_definitions},
  state,
};

use crate::converter::Converter;

/// A progress line on stderr; `--quiet` hides it, as it does every Info note (OXIDIZED_DESIGN_DIVERGENCES #1158).
macro_rules! progress {
  ($($arg:tt)*) => {
    if latexml_core::util::logger::stderr_shows_info() {
      eprintln!($($arg)*);
    }
  };
}

/// Process an init file and write a format dump.
/// Perl equivalent: Core.pm::iniTeX → TeX_Job.pool.ltxml::DumpFile
pub fn dump_format(
  _converter: &mut Converter,
  init_file: &str,
  destination: Option<&str>,
) -> Result<usize, String> {
  progress!("[ini_tex] Dumping format from {}", init_file);

  // Strict Perl `iniTeX` + `DumpFile` order:
  //
  //   Core.pm L168-212 (iniTeX, default mode='Base'):
  //     initializeState('Base.pool');     # ← Step 1 below
  //     installDefinition('\jobname', ...);
  //     installDefinition('\dump', Tokens());  # no-op
  //     DumpFile($file, $dest);           # ← Step 2 below
  //
  //   TeX_Job.pool.ltxml L120-220 (DumpFile):
  //     LoadPool($name . '_bootstrap');   # ← Step 3 below
  //     $snap = ...                       # ← Step 4 below
  //     loadTeXDefinitions($name, ...)    # ← Step 5 below
  //     diff                              # ← Step 6 below
  //     write                             # ← Step 7 below
  //
  // CRITICAL: Perl iniTeX defaults to `mode='Base'`, so `Base.pool` is
  // loaded BEFORE any bootstrap. Without it, raw plain.tex / latex.ltx
  // can't expand any TeX primitive — every `\def`, `\catcode`,
  // `\let`, `\edef` etc. is undefined and we get an error cascade.
  // After Base.pool, only `<name>_bootstrap` is loaded — NEVER
  // `<name>_base`, `<name>_dump`, or `<name>_constructs`. Those
  // pollute the diff with `:locked` flags, base/constructs
  // definitions, etc. that the dump should NOT carry.

  // Step 1: Load Base.pool equivalent (Perl `initializeState('Base.pool')`).
  progress!("[ini_tex] Loading Base.pool (Perl `initializeState('Base.pool')`)");
  if let Err(e) = latexml_package::engine::base::load_definitions() {
    eprintln!("[ini_tex] base warning: {}", e);
  }

  // Mark this as init/dump mode so machinery elsewhere (notably
  // `tex_file_io::\\input`'s LaTeX-style brace-arg auto-load of
  // `LaTeX.pool`) skips behaviors that would corrupt the dump-build
  // — see `tex_file_io.rs` for the gate.
  state::assign_value("INI_TEX_MODE", true, Some(state::Scope::Global));

  // Clear LaTeX/expl3/AmSTeX autoload triggers and `\documentstyle`
  // installed by `tex.rs` during `prepare_session`. These triggers
  // pre-define `\makeatletter`, `\documentclass`, etc. — which then
  // poison the snapshot, causing raw `latex.ltx` at L1798
  // (`\DeclareRobustCommand\makeatletter`) to hit the "redefining"
  // branch in `\declare@robustcommand` (L1388), which calls
  // `\@latex@info{Redefining ...}` — but `\@latex@info` isn't
  // defined until L1799, triggering an undefined-CS cascade.
  //
  // Perl `Core.pm::iniTeX` defaults to `mode='Base'` for dump-build,
  // so `Base.pool` is loaded but `TeX.pool`'s autoload triggers are
  // NOT. Mirror that here by clearing them right before the snapshot.
  for trigger in &[
    // LaTeX autoload triggers (tex.rs L149-167)
    "\\documentclass",
    "\\newcommand",
    "\\renewcommand",
    "\\newenvironment",
    "\\renewenvironment",
    "\\NeedsTeXFormat",
    "\\ProvidesPackage",
    "\\RequirePackage",
    "\\ProvidesFile",
    "\\makeatletter",
    "\\makeatother",
    "\\begin",
    "\\listfiles",
    "\\nofiles",
    "\\typeout",
    "\\PassOptionsToPackage",
    // `\@load@latex@pool` itself
    "\\@load@latex@pool",
    // expl3 autoload triggers
    "\\ExplSyntaxOn",
    "\\ProvidesExplClass",
    "\\ProvidesExplPackage",
    // AmSTeX/amsmath autoload triggers
    "\\mathfrak",
    "\\mathbb",
    "\\Bbb",
    "\\theoremstyle",
    "\\numberwithin",
    "\\align",
    "\\subequations",
    "\\multline",
    "\\curraddr",
    "\\subjclass",
    // `\documentstyle` was also defined in tex.rs as a runtime macro
    "\\documentstyle",
  ] {
    state::assign_meaning(
      &latexml_core::T_CS!(*trigger),
      latexml_core::common::store::Stored::None,
      Some(state::Scope::Global),
    );
  }

  // Step 2 + 3: install \jobname / \dump (no-op), then load bootstrap.
  // (Perl Core.pm L204-207 + TeX_Job.pool.ltxml L127-129)
  let init_lower = init_file.to_ascii_lowercase();
  let is_plain_init = init_lower.contains("plain");

  if is_plain_init {
    progress!("[ini_tex] Loading plain_bootstrap (mirrors Perl `LoadPool('plain_bootstrap')`)");
    if let Err(e) = latexml_package::engine::plain_bootstrap::load_definitions() {
      eprintln!("[ini_tex] plain_bootstrap warning: {}", e);
    }
  } else {
    progress!("[ini_tex] Loading latex_bootstrap (mirrors Perl `LoadPool('latex_bootstrap')`)");
    // latex_bootstrap.rs L11 does `InnerPool!(plain_bootstrap)` itself
    // (mirrors Perl `LoadPool('plain_bootstrap')` at the top of
    // latex_bootstrap.pool.ltxml), so plain_bootstrap state is included.
    if let Err(e) = latexml_package::engine::latex_bootstrap::load_definitions() {
      eprintln!("[ini_tex] latex_bootstrap warning: {}", e);
    }
  }

  // Perl `DumpFile` L132-138: snapshot all tables AFTER the bootstrap pool.
  let snap = state::take_snapshot();
  // Re-stage as "bootstrap" so `dump_writer` finds it for let-alias
  // classification (early/late sections).
  state::stage_snapshot_value("bootstrap", snap.clone());
  let snap_size = snap.len();
  progress!(
    "[ini_tex] Snapshot taken at bootstrap ({} entries)",
    snap_size
  );

  // Step 2: Process the init file as raw TeX definitions.
  // Perl: loadTeXDefinitions($name, $path, type => $type)
  // This digests the file through the engine, creating definitions.
  let (_, name, ext) = split_path(init_file);
  progress!("[ini_tex] Loading {} (ext: {})", name, ext);
  // Use the full filename with extension for proper file resolution
  let load_name = if ext.is_empty() {
    name.clone()
  } else {
    format!("{}.{}", name, ext)
  };
  // Perl `DumpFile` (TeX_Job.pool.ltxml:141-144): no file, no dump —
  // `Fatal('expected', $file, "Couldn't find definitions file $file")`. The load
  // below only warns `missing_file`, and the dump would carry the braces at 12.
  if latexml_core::binding::content::find_file(&load_name, None).is_none() {
    return Err(format!("Couldn't find definitions file {init_file}"));
  }

  // Lift the token limit for format dumps — expl3-code.tex alone uses ~5M tokens.
  let saved_limit = latexml_core::gullet::set_token_limit(None);

  // In init mode, suppress error/warning output during format loading.
  // Raw latex.ltx redefines commands already in the compiled engine ("already defined"),
  // and expl3-code.tex has forward references that produce transient errors.
  // All these errors are benign — the dump captures the final correct state.
  // Set LATEXML_INIT_DEBUG=1 to keep errors visible (for debugging the
  // expl3 cascade — Perl parity target is zero errors during expl3 load).
  let init_debug = *INIT_DEBUG;
  let prev_suppress = latexml_core::common::error::set_suppress_log_output(!init_debug);

  // Suppress known expl3 loading errors at the state level too — except in a build for this
  // tree at run time (`latexml::format_dumps`), which counts every error as
  // `tools/make_formats.sh` does under LATEXML_INIT_DEBUG=1, and keeps no dump that had one.
  let count_all = init_debug || latexml_engine::dump_paths::building_format();
  state::assign_value("SUPPRESS_UNDEFINED_ERRORS", !count_all, None);
  state::assign_value("SUPPRESS_UNEXPECTED_ERRORS", !count_all, None);

  // MAX_ERRORS keeps its default of 100 (Perl State.pm:96), as for a document: a format that errs past it ends in
  // `Fatal:TooManyErrors` and is not written, as initex stops at "That makes 100 errors" (tex.web §82,
  // `history:=fatal_error_stop`, `jump_out`) and dumps nothing. Issue 1277: a runaway logged 533,271 Errors before
  // `Fatal:Timeout:PushbackLimit`, and its dump was written (OXIDIZED_DESIGN_DIVERGENCES #1272).

  // Read the format file with the braces as initex has them: initex starts with
  // every character but `\`, `%`, space, the letters, `^^M`, `^^@` and `^^?` at
  // catcode 12 (tex.web §232), and latex.ltx:98-101 (ltdirchk.dtx) refuses a
  // preloaded format by `\ifnum\catcode`\{=1 \errmessage{LaTeX must be made
  // using an initex with no format preloaded}\fi`, then sets `{`/`}` to 1/2
  // itself (latex.ltx:102-103; plain.tex:11-12 likewise). The State starts from
  // the standard table (state.rs `State::new`, as Perl State.pm:105-112), which
  // Base.pool and the bootstrap need — so the two braces go to 12 only here,
  // after the snapshot (Perl `DumpFile`, TeX_Job.pool.ltxml:132-138) and before
  // the file is read (:141-144). The file restores both before the snapshot
  // diff, so the dump is unchanged. Perl reads the file with `{` at 1 and logs
  // the `\errmessage` as a Note (TeX_Debugging.pool.ltxml:71-74). Guard:
  // `dump_gate_init::latex_ltx_init_has_zero_errors`.
  state::assign_catcode('{', latexml_core::token::Catcode::OTHER, None);
  state::assign_catcode('}', latexml_core::token::Catcode::OTHER, None);

  latexml_engine::dump_paths::expect_dump();
  let result = input_definitions(&load_name, InputDefinitionOptions {
    noltxml: true,
    ..InputDefinitionOptions::default()
  });

  // Restore limits and suppression
  latexml_core::gullet::restore_token_limit(saved_limit);
  latexml_core::common::error::set_suppress_log_output(prev_suppress);
  state::assign_value("SUPPRESS_UNDEFINED_ERRORS", false, None);
  state::assign_value("SUPPRESS_UNEXPECTED_ERRORS", false, None);

  // A run that ended in a Fatal writes no format, nor touches one already at the destination: Perl's `Fatal` dies
  // before `DumpFile` opens it (TeX_Job.pool.ltxml:142, :207), and initex's fatal stop jumps past `\dump` (tex.web
  // §81-82). Errors alone still write it; the caller reports them (OXIDIZED_DESIGN_DIVERGENCES #1272).
  let fatal_logged = latexml_core::common::error::snapshot_report_counts().fatal;
  if fatal_logged || result.is_err() {
    // (a logged Fatal has said why; an `Err` without one says it here)
    let why = result
      .err()
      .filter(|_| !fatal_logged)
      .map(|e| format!(" ({e})"))
      .unwrap_or_default();
    return Err(format!(
      "{init_file} ended in a Fatal error{why}; no format written"
    ));
  }

  // latex.ltx ends in `\dump`: a file cut short of it leaves initex no format to write (tex.web §1335). plain.tex has
  // none of its own.
  if load_name == "latex.ltx" && !latexml_engine::dump_paths::dump_reached() {
    return Err(format!(
      "{init_file} ended before its \\dump (a truncated file?); no format written"
    ));
  }

  // Step 3: Compute the diff — only entries that changed.
  let diff = state::diff_snapshot(&snap);
  progress!(
    "[ini_tex] Post-load diff: {} changed entries (from {} pre-dump)",
    diff.len(),
    snap_size
  );

  // Step 4: Write the dump.
  // Default: write text dump to resources/dumps/<kind>.<YYYY>.dump.txt for
  // build.rs embedding. With --dest: write to the specified path.
  let kind = if name.contains("latex") {
    "latex"
  } else {
    "plain"
  };
  let ambient_year = latexml_engine::dump_paths::detect_ambient_texlive_year();
  let (dest, is_text_dump) = match destination {
    Some(d) if d.ends_with(".rs") => (d.to_string(), false),
    Some(d) => (d.to_string(), true),
    None => {
      let year = ambient_year.ok_or_else(|| {
        "Could not detect ambient TeXLive year (no kpsewhich/pdflatex). \
         Pass --dest=<path> to override the dump filename."
          .to_string()
      })?;
      let dump_name = latexml_engine::dump_paths::dump_filename(kind, year);
      let dump_dir = "resources/dumps";
      std::fs::create_dir_all(dump_dir)
        .map_err(|e| format!("Failed to create {}: {}", dump_dir, e))?;
      (format!("{}/{}", dump_dir, dump_name), true)
    },
  };

  // The format files this dump was built from, as the TeX tree that built it resolves them: a loader
  // uses the dump only with a tree that has the same files (`dump_paths::dump_matches_tree`).
  let sources: Vec<String> = latexml_engine::dump_paths::runtime_source_stamps(kind)
    .unwrap_or_default()
    .iter()
    .map(latexml_engine::dump_paths::SourceStamp::header_line)
    .collect();
  if is_text_dump {
    // Write text format (loaded at runtime via dump_reader::load_from_str)
    let write_count = latexml_core::dump_writer::write_dump(Path::new(&dest), &diff, &sources)?;
    // Save versioned TeX Live stamp for staleness detection, beside the dumps a release builds.
    if destination.is_none()
      && let Some(year) = ambient_year
    {
      save_texlive_version(year);
    }
    progress!("[ini_tex] Wrote {} text entries to {}", write_count, dest);
    progress!("Format dump complete: {} entries written", write_count);
    Ok(write_count)
  } else {
    // Write compiled Rust source (legacy format)
    let tmp = format!("{}.tmp", dest);
    let _write_count = latexml_core::dump_writer::write_dump(Path::new(&tmp), &diff, &sources)?;
    let rs_count = latexml_core::dump_codegen::generate_rs(Path::new(&tmp), Path::new(&dest))?;
    let _ = std::fs::remove_file(&tmp);
    progress!(
      "[ini_tex] Generated {} Rust definitions to {}",
      rs_count,
      dest
    );
    progress!("Format dump complete: {} entries written", rs_count);
    Ok(rs_count)
  }
}

/// Generate a compiled Rust module from a dump file.
/// Reads the text dump and produces a .rs file with direct state assignment calls.
pub fn codegen_from_dump(dump_path: &str, output_path: &str) -> Result<usize, String> {
  progress!("[ini_tex] Generating Rust module from {}", dump_path);
  let count =
    latexml_core::dump_codegen::generate_rs(Path::new(dump_path), Path::new(output_path))?;
  progress!("[ini_tex] Generated {} entries to {}", count, output_path);
  Ok(count)
}

fn save_texlive_version(year: u32) {
  let version = latexml_core::util::pathname::tex_tool_command("kpsewhich")
    .arg("--version")
    .output()
    .ok()
    .and_then(|o| {
      if o.status.success() {
        String::from_utf8(o.stdout).ok()
      } else {
        None
      }
    });
  if let Some(v) = version {
    let stamp = latexml_engine::dump_paths::version_filename(year);
    let _ = std::fs::write(format!("resources/dumps/{}", stamp), v.trim());
  }
}

fn split_path(path: &str) -> (String, String, String) {
  let p = Path::new(path);
  let dir = p
    .parent()
    .map(|d| d.to_string_lossy().to_string())
    .unwrap_or_default();
  let stem = p
    .file_stem()
    .map(|s| s.to_string_lossy().to_string())
    .unwrap_or_default();
  let ext = p
    .extension()
    .map(|e| e.to_string_lossy().to_string())
    .unwrap_or_default();
  (dir, stem, ext)
}
