//! Eager → `--streaming` restart policy shared by the CLI and `cortex_worker`
//! (batches 56dw/56dz): when to stream up front (`resolve_streaming`, the
//! source-size projection), where an eligible eager run stops to rerun
//! (`restart_watermark`, nine tenths of the memory fuse), whether a finished
//! eager attempt asks for the rerun (`restart_budget`), and the memory release
//! the rerun needs first (`release_before_rerun`).

use std::{fs::File, io::Read, path::Path};

use latexml_core::stomach::{self, RestartSignal};

/// The box budget a mid-run eager→streaming transition (`digest_adaptive`)
/// hands to pass 1: the same yardstick `resolve_streaming` uses — the resolved
/// RSS cap when one is set, else this machine's default ceiling — over the
/// per-box footprint. Never `None`: the transition happens BECAUSE memory is
/// under pressure, so the budget must be finite.
pub fn transition_budget() -> usize {
  const BYTES_PER_BOX: u64 = 2416; // stomach::BYTES_PER_LIGHT_BOX's basis
  // `resolve_streaming` sizes against the RAW ceiling (`--max-memory=N`);
  // what is resolvable here is the fuse `apply_memory_ceiling` derived from it
  // (`soft_cap_from_ceiling` = 3/4 of N), so invert that to the same yardstick.
  // With no cap at all (`--max-memory=0`) both use this machine's default
  // ceiling. (`cortex_worker`, whose fuse IS its `--max-rss-mb`, and an
  // embedder that sets only `LATEXML_RSS_CAP_BYTES` get a yardstick 4/3 of it;
  // a slightly larger budget.)
  let yardstick_mib = stomach::resolve_rss_cap()
    .map(|fuse| fuse.saturating_mul(4) / 3 / (1024 * 1024))
    .unwrap_or_else(latexml_core::watchdog::default_ceiling_mib);
  ((yardstick_mib.saturating_mul(1024 * 1024) / 8 / BYTES_PER_BOX) as usize).max(1)
}

/// The RSS at which an eligible eager run stops to rerun under `--streaming`:
/// nine tenths of the cooperative fuse in force for this thread. The stop
/// exists for clean reporting (an Info instead of a Fatal, no salvage of a
/// partial document) more than for time: sweep #104 put it at two thirds and
/// five documents whose eager peak sat between the watermark and the fuse paid
/// a needless rerun (+330 s of sweep wall, no verdict changed), while the
/// witnesses that fuse anyway saved little (pgf-PeriodicTable's manual is
/// bounded by its ~380 s streaming rerun, not by where the eager attempt
/// stops). `None` when memory limiting is disabled (`--max-memory=0`): the
/// single knob governs every ceiling.
pub fn restart_watermark() -> Option<u64> { stomach::resolve_rss_cap().map(|cap| cap * 9 / 10) }

/// After an eager attempt on this thread: the fragment budget to rerun under
/// when digestion stopped for memory — at the watermark or at the fuse. Takes
/// the signal, so a later paper on the same thread starts clean. `None` = keep
/// the eager result.
pub fn restart_budget(max_memory_mib: u64, source: &str) -> Option<usize> {
  stomach::take_streaming_restart_signal()?;
  resolve_streaming(Some(true), max_memory_mib, source)
}

/// Give the fused attempt's memory back before the rerun's first fuse check:
/// its boxes still sit in the stomach's lists and its freed pages in mimalloc's
/// heap, so the rerun read the OLD peak and fused again (807 MB against an
/// 805 MB cap half a second in). Returns the resident size after the release
/// and the fuse, both in MB; the caller reruns only when the first is below
/// the second.
pub fn release_before_rerun() -> (u64, u64) {
  stomach::drop_pending_box_lists();
  stomach::clear_token_stack();
  crate::heap_trim::collect_rust_heap();
  let rss_mb = latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024;
  if crate::core_interface::late_failure::is_injected("rerun") {
    return (rss_mb, 1);
  }
  let cap_mb = stomach::resolve_rss_cap().unwrap_or(0) / (1024 * 1024);
  (rss_mb, cap_mb)
}

/// The memory the eager attempt held stays resident (`rss_mb` of `cap_mb`), so no rerun follows and `response` is what
/// there is: a Fatal, in its log too, unless the attempt ended with its own (the fuse's, which kept the document).
pub fn refuse_rerun(response: &mut crate::converter::ConversionResponse, rss_mb: u64, cap_mb: u64) {
  use latexml_core::{
    common::error::{emit_fatal, emit_info, get_status_code},
    util::logger,
  };
  let message = format!(
    "the eager conversion stopped for memory and {rss_mb} MB stay resident after releasing it (cap {cap_mb} MB): \
     not restarting under --streaming"
  );
  logger::bind_log();
  if response.status_code >= 3 {
    emit_info("streaming", "restart", &message);
  } else {
    emit_fatal("streaming", "restart", &message);
  }
  response.log.push_str(&logger::flush_log());
  response.status_code = response.status_code.max(get_status_code());
}

/// Test seam: pretend digestion stopped for memory on this thread.
pub fn note_restart_signal(signal: RestartSignal) {
  stomach::note_streaming_restart_signal(signal);
}

/// Streaming activation (user policy 2026-07-29: flag + auto-when-doomed).
///
/// Forced by `--streaming`; otherwise auto-enabled only when the PROJECTED
/// peak of the eager path exceeds the memory ceiling — measured ~1.84 GB of
/// peak RSS per MB of math-heavy source on the 131 MB witness
/// (`docs/archive/STREAMING_CORE_DESIGN_2026-07-29.md` §1), i.e. only for
/// documents that today would die at the ceiling with certainty. An explicit
/// `--streaming=false` (or `LATEXML_STREAMING=false`) suppresses BOTH, and the
/// eager run's switch to streaming at the spill watermark too — the
/// escape hatch for a caller who would rather have the eager path's Fatal
/// than a fragmented conversion, and the only way to A/B the two paths on a
/// document large enough for auto to fire. The returned
/// budget is the pass-1 fragment yield threshold in BOXES: an eighth of the
/// ceiling at the measured ~2.4 KB per retained box. The bite must leave REAL
/// headroom under the RSS fuse (75% of the ceiling): a fragment's live cost
/// is boxes + the DOM built from them (~1.4×), yields only fire at legal
/// seams (a large alignment digests un-yieldingly past any knob), and
/// per-run bookkeeping (FragmentIndex, spine) creeps monotonically — on the
/// 131 MB witness at a 48 GB ceiling, a quarter-bite steadied at ~33 GB and
/// the ~5 GB creep then walked it into the 37.7 GB fuse.
pub fn resolve_streaming(
  requested: Option<bool>,
  max_memory_mib: u64,
  source: &str,
) -> Option<usize> {
  // Peak RSS per source byte, an UPPER envelope over the corpus (batch 56ew): the
  // NLCT manuals (datatool-user 1.71 MB → 5.5 GB, glossaries-user, glossaries-
  // extra-manual: `\createexample*` retains ~2.3 MB per block) run at ~3200 B/B,
  // source2e's kernel `.dtx` prose at ~1500. At 1900 the three manuals projected
  // "fits" (3.2 GB < the 4.6 GB fuse), ran eager to the restart watermark (~46 s,
  // 37% of their wall) and re-digested everything under `--streaming`; at 3200
  // exactly those three cross the fuse and stream from the start (memoir/memman
  // 1.44 MB lands on the line and stays eager; every other manual is ≤ 1.05 MB).
  const PEAK_BYTES_PER_SOURCE_BYTE: u64 = 3200;
  const BYTES_PER_BOX: u64 = 2416; // stomach::BYTES_PER_LIGHT_BOX's basis
  // `--max-memory=0` disables the death ceiling, but the machine is still
  // finite and such a document may still need to spill. Judge — and size
  // fragments — against the ceiling we WOULD have derived. Without this the
  // arithmetic degenerated: `projected > 0` always fired, and
  // `0 / 8 / 2416 -> max(1)` gave a ONE-BOX budget, i.e. a yield after every
  // box.
  let yardstick_mib = if max_memory_mib == 0 {
    latexml_core::watchdog::default_ceiling_mib()
  } else {
    max_memory_mib
  };
  // Compare against the cooperative FUSE, not the ceiling: death happens at
  // 75% of the ceiling, so comparing against the ceiling left a band
  // (0.75-1.0x) that was judged "fits", took the eager path, and was then
  // killed by the fuse — 8.1-10.8 MB of source on a 16 GB laptop.
  let fuse_mib = stomach::soft_cap_from_ceiling(yardstick_mib) / (1024 * 1024);
  let auto = || {
    let projected_mib =
      projected_source_bytes(source).saturating_mul(PEAK_BYTES_PER_SOURCE_BYTE) / (1024 * 1024);
    (projected_mib > fuse_mib).then_some(())
  };
  match requested {
    // Explicit opt-out: never stream, not even when projected to die.
    Some(false) => return None,
    Some(true) => {},
    None if auto().is_none() => return None,
    None => {},
  }
  // The eighth is MEASURED, not guessed, and shrinking it buys nothing: on the
  // 19.8 MB witness at an 8192 MiB ceiling, divisors 8/16/32 peak at
  // 4747/4719/4714 MB with an invariant ramp (3788/3784/3787 MB at fragment 2)
  // and byte-identical output. Peak there is a STARTUP TRANSIENT that this knob
  // does not size — see task #158.
  let budget_boxes = (yardstick_mib.saturating_mul(1024 * 1024) / 8 / BYTES_PER_BOX) as usize;
  Some(budget_boxes.max(1))
}

/// The byte size the memory projection must reason from: the DOCUMENT, not the
/// main file.
///
/// A 2 KB `index.tex` that `\input`s a thousand chapters is a half-gigabyte
/// document, but `metadata(main).len()` projects it at 2 KB — "fits easily" —
/// and the eager path then dies on it. When the main file actually names an
/// inclusion command, sum the source tree (`.tex`/`.ltx`/`.bbl`) instead.
///
/// Gated on the command being present so a SELF-CONTAINED paper sitting in a
/// directory of unused alternates (a common arXiv bundle shape) still projects
/// as itself and keeps the eager path.
///
/// Known limitation: an inclusion assembled by macro expansion
/// (`\myinput{ch1}`) names no literal command and is not detected; such a
/// document needs an explicit `--streaming`.
pub fn projected_source_bytes(source: &str) -> u64 {
  /// Enough of the main file to see its inclusion commands without reading a
  /// 131 MB self-contained source in full (whose own size already dominates).
  const SCAN_BYTES: u64 = 4 * 1024 * 1024;
  /// Backstop against a pathological tree (a home directory as source dir).
  const WALK_ENTRIES: usize = 50_000;
  const INCLUSION_COMMANDS: [&str; 8] = [
    "\\input",
    "\\include",
    "\\import",
    "\\subimport",
    "\\subfile",
    "\\includeonly",
    "\\DocInput",
    "\\DocInclude",
  ];

  let own = std::fs::metadata(source).map(|m| m.len()).unwrap_or(0);
  let Some(dir) = source_dir(source) else {
    return own;
  };
  let mut head = Vec::new();
  if File::open(source)
    .map(|f| f.take(SCAN_BYTES).read_to_end(&mut head))
    .is_err()
  {
    return own;
  }
  let head = String::from_utf8_lossy(&head);
  if !INCLUSION_COMMANDS.iter().any(|cmd| head.contains(cmd)) {
    return own;
  }
  // doc.sty's `\DocInput{x}` / `\DocInclude{x}` pull `x.dtx` from the SOURCE tree
  // (`texmf-dist/source/…`), which the directory walk below never sees: source2e.tex
  // is a 15 KB driver over 57 `.dtx` = 3.5 MB, source3.tex 2 KB over 65 = 4.0 MB
  // (batch 56ew). Resolve each named file through kpathsea and count it; a
  // same-directory `.dtx` is also counted by the walk (extension list below).
  // source3.tex keeps its `\DocInclude`s in `\input{source3body}`: follow one
  // level of `\input`/`\include` from the head as well (same directory, else
  // kpathsea; bounded), so a two-file driver projects like a one-file one.
  let mut total = doc_input_dtx_bytes(&head);
  for sub in included_heads(&head, dir).iter().take(32) {
    total = total.saturating_add(doc_input_dtx_bytes(sub));
  }
  let mut seen = 0usize;
  let mut stack = vec![dir.to_path_buf()];
  while let Some(d) = stack.pop() {
    let Ok(entries) = std::fs::read_dir(&d) else {
      continue;
    };
    for entry in entries.flatten() {
      seen += 1;
      if seen > WALK_ENTRIES {
        return total.max(own);
      }
      match entry.file_type() {
        Ok(t) if t.is_dir() => stack.push(entry.path()),
        Ok(t) if t.is_file() => {
          let path = entry.path();
          if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("tex" | "ltx" | "bbl" | "dtx")
          ) {
            total = total.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
          }
        },
        _ => {},
      }
    }
  }
  total.max(own)
}

/// The directory a source file lives in. A bare file name's parent is the EMPTY
/// path, which `read_dir` cannot read: the projection then skipped the
/// example-file walk, the document ran eager, and under an address-space cap
/// libxml2 died at build start (roadmap stream C, 2026-09-25: datatool-user run
/// as `datatool-user.tex`). It is the current directory.
fn source_dir(source: &str) -> Option<&Path> {
  match Path::new(source).parent() {
    Some(d) if d.as_os_str().is_empty() => Some(Path::new(".")),
    other => other,
  }
}

/// The heads (first `SCAN_BYTES`) of the files `\input{…}` / `\include{…}` in `head`
/// name, one level deep: resolved in `dir` first (with and without `.tex`), else through
/// kpathsea. Macro-assembled names are skipped.
fn included_heads(head: &str, dir: &Path) -> Vec<String> {
  const SCAN_BYTES: u64 = 4 * 1024 * 1024;
  let mut out = Vec::new();
  for cmd in ["\\input{", "\\include{"] {
    for (idx, _) in head.match_indices(cmd) {
      let rest = &head[idx + cmd.len()..];
      let Some(end) = rest.find('}') else {
        continue;
      };
      let name = rest[..end].trim();
      if name.is_empty() || name.contains('\\') || name.contains('#') {
        continue;
      }
      let candidates = [dir.join(name), dir.join(format!("{name}.tex"))];
      let path = candidates
        .iter()
        .find(|p| latexml_core::util::pathname::read_allowed(&p.to_string_lossy()) && p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| {
          let with_ext = format!("{name}.tex");
          latexml_core::util::pathname::kpsewhich(&[with_ext.as_str(), name])
        });
      let Some(path) = path else {
        continue;
      };
      let mut buf = Vec::new();
      if File::open(&path)
        .map(|f| f.take(SCAN_BYTES).read_to_end(&mut buf))
        .is_ok()
      {
        out.push(String::from_utf8_lossy(&buf).into_owned());
      }
    }
  }
  out
}

/// Bytes of every `.dtx` a `\DocInput{…}` / `\DocInclude{…}` in `head` names, resolved
/// through kpathsea (`kpsewhich`), so a doc.sty driver projects as its documented
/// sources rather than as its own few kilobytes. A name already carrying an
/// extension is tried as given first. Unresolvable names count as zero.
fn doc_input_dtx_bytes(head: &str) -> u64 {
  let mut total = 0u64;
  for cmd in ["\\DocInput{", "\\DocInclude{"] {
    for (idx, _) in head.match_indices(cmd) {
      let rest = &head[idx + cmd.len()..];
      let Some(end) = rest.find('}') else {
        continue;
      };
      let name = rest[..end].trim();
      if name.is_empty() || name.contains('\\') || name.contains('#') {
        continue; // a macro-assembled name: not statically resolvable
      }
      let with_ext = if Path::new(name).extension().is_some() {
        name.to_string()
      } else {
        format!("{name}.dtx")
      };
      if let Some(found) = latexml_core::util::pathname::kpsewhich(&[with_ext.as_str(), name]) {
        total = total.saturating_add(std::fs::metadata(&found).map(|m| m.len()).unwrap_or(0));
      }
    }
  }
  total
}

#[cfg(test)]
mod tests {
  use super::{projected_source_bytes, source_dir};

  /// A bare file name lives in the current directory, not in the empty path.
  #[test]
  fn bare_source_name_is_in_the_current_directory() {
    assert_eq!(source_dir("x.tex"), Some(std::path::Path::new(".")));
    assert_eq!(source_dir("d/x.tex"), Some(std::path::Path::new("d")));
  }

  /// Batch 56ew: a doc.sty driver projects as the `.dtx` it documents, not as its
  /// own few kilobytes — otherwise the eager attempt overruns the memory fuse and
  /// the whole conversion re-digests under `--streaming` (source2e: 15 KB driver,
  /// 3.5 MB of `.dtx`, 170 s → 85 s once streamed from the start). A same-directory
  /// `.dtx` is found by the walk; a kpathsea-resolvable one by name.
  #[test]
  fn docinput_driver_projects_its_dtx_volume() {
    let dir = std::env::temp_dir().join(format!("pk56ew-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let driver = dir.join("driver.tex");
    std::fs::write(
      &driver,
      "\\documentclass{ltxdoc}\n\\begin{document}\n\\DocInput{zz-probe-56ew.dtx}\n\\end{document}\n",
    )
    .unwrap();
    std::fs::write(dir.join("zz-probe-56ew.dtx"), vec![b'%'; 200_000]).unwrap();
    let projected = projected_source_bytes(driver.to_str().unwrap());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
      projected >= 200_000,
      "the .dtx volume must be counted (projected {projected} bytes)"
    );
  }

  /// source3.tex shape: the driver only `\input`s a body file that holds the
  /// `\DocInclude`s — one level of inclusion is followed.
  #[test]
  fn docinclude_behind_an_input_is_followed_one_level() {
    let dir = std::env::temp_dir().join(format!("pk56ew-body-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let driver = dir.join("driver.tex");
    std::fs::write(
      &driver,
      "\\documentclass{ltxdoc}\\begin{document}\\input{body}\\end{document}\n",
    )
    .unwrap();
    std::fs::write(dir.join("body.tex"), "\\DocInclude{zz-probe-56ew-body}\n").unwrap();
    std::fs::write(dir.join("zz-probe-56ew-body.dtx"), vec![b'%'; 300_000]).unwrap();
    let projected = projected_source_bytes(driver.to_str().unwrap());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
      projected >= 300_000,
      "the .dtx behind \\input{{body}} must be counted (got {projected})"
    );
  }

  /// Control: a self-contained file with no inclusion command projects as itself.
  #[test]
  fn self_contained_source_projects_as_itself() {
    let dir = std::env::temp_dir().join(format!("pk56ew-solo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let main = dir.join("solo.tex");
    std::fs::write(
      &main,
      "\\documentclass{article}\\begin{document}x\\end{document}\n",
    )
    .unwrap();
    std::fs::write(dir.join("unused.dtx"), vec![b'%'; 100_000]).unwrap();
    let projected = projected_source_bytes(main.to_str().unwrap());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
      projected < 1_000,
      "no inclusion command: own size only (got {projected})"
    );
  }
}
