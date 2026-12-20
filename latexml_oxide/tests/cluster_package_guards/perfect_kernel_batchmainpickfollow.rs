//! Guards for the main-file follower's cap (`latexml::main_tex`, `follow_inputs`): a directory input's detection
//! logs the Info where a cap stops it, as an archive's does, and only where the candidate stays undecided.
use std::{fs, path::Path, process::Command};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Converts the folder `src` of `dir` as a directory input: the XML and the log.
fn convert_dir(dir: &Path, src: &Path) -> (String, String) {
  let (dest, log) = (dir.join("out.xml"), dir.join("out.log"));
  let run = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["--nocomments", "--timeout=170", "--whatsin=directory"])
    .arg(format!("--dest={}", dest.display()))
    .arg(format!("--log={}", log.display()))
    .arg(src)
    .current_dir(dir)
    .output()
    .expect("spawn latexml_oxide");
  let log =
    fs::read_to_string(&log).unwrap_or_else(|_| String::from_utf8_lossy(&run.stderr).into_owned());
  (fs::read_to_string(&dest).unwrap_or_default(), log)
}

/// The log's `Info:archive:input` lines.
fn follow_infos(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| l.starts_with("Info:archive:input"))
    .collect()
}

/// A main reading in 300 files, the last of which opens the document, beside a template: the follower stops at 256
/// files, the main stays a candidate and its common name keeps it, with one `Info:archive:input` (the directory input
/// reached the detection with its reports off, and the Info was lost).
#[test]
fn batchmainpickfollow_a_directory_input_logs_the_follower_cap() {
  let dir = tempfile::tempdir().unwrap();
  let src = dir.path().join("src");
  fs::create_dir(&src).unwrap();
  let mut main = String::from("\\documentclass{article}\n");
  for k in 0..300 {
    main.push_str(&format!("\\input{{f{k:03}}}\n"));
    fs::write(src.join(format!("f{k:03}.tex")), "\\relax\n").unwrap();
  }
  fs::write(src.join("main.tex"), main).unwrap();
  fs::write(
    src.join("f299.tex"),
    "\\begin{document}\nCHOSE-MAIN\n\\end{document}\n",
  )
  .unwrap();
  fs::write(
    src.join("template.tex"),
    "\\documentclass{article}\n\\begin{document}\nCHOSE-TEMPLATE\n\\end{document}\n",
  )
  .unwrap();
  let (xml, log) = convert_dir(dir.path(), &src);
  assert!(
    xml.contains("CHOSE-MAIN") && !xml.contains("CHOSE-TEMPLATE"),
    "{log}"
  );
  assert_eq!(
    follow_infos(&log),
    [format!(
      "Info:archive:input stopped following the files {} reads in at 256 files or 65536 names; it stays a candidate",
      src.join("main.tex").display()
    )],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
}

/// A main whose first input opens the document, then 70,000 more names, past the follower's 65,536: the names
/// collected are still followed, so the main is decided and no Info is logged (the Info said it stayed undecided).
#[test]
fn batchmainpickfollow_a_main_decided_past_the_name_cap_logs_no_info() {
  let dir = tempfile::tempdir().unwrap();
  let src = dir.path().join("src");
  fs::create_dir(&src).unwrap();
  let mut main =
    String::from("\\documentclass{article}\n\\input{head}\nCHOSE-MAIN\n\\end{document}\n");
  for k in 0..70_000 {
    main.push_str(&format!("\\input{{data/x_{k}}}\n"));
  }
  fs::write(src.join("main.tex"), main).unwrap();
  fs::write(src.join("head.tex"), "\\begin{document}\n").unwrap();
  fs::write(
    src.join("template.tex"),
    "\\documentclass{article}\n\\begin{document}\nCHOSE-TEMPLATE\n\\end{document}\n",
  )
  .unwrap();
  let (xml, log) = convert_dir(dir.path(), &src);
  assert!(
    xml.contains("CHOSE-MAIN") && !xml.contains("CHOSE-TEMPLATE"),
    "{log}"
  );
  assert_eq!(follow_infos(&log), Vec::<&str>::new(), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
}
