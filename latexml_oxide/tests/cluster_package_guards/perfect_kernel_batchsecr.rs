//! Red/green guards for batch SECR: the messages of a document are laid out as Perl does (`util::logger::layout`), on
//! stderr and in the log alike. The records' counts are guard rows (`expansion-primitives/record_lines_after_the_first`,
//! `typeout_first_line_like_a_record`, ...); here the lines themselves, and the log the binary writes itself.
use std::path::Path;

use super::perfect_kernel_batchseclua::convert_at;

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/",
      $name,
      ".tex"
    ))
  };
}

/// `source` converted: the lines `wanted` admits, on stderr and in the log beside the output.
fn lines_of(source: &str, wanted: fn(&str) -> bool) -> [Vec<String>; 2] {
  let root = tempfile::tempdir().unwrap();
  std::fs::write(root.path().join("t.tex"), source).unwrap();
  let stderr = convert_at(root.path(), "t.tex", "t.xml");
  let log = std::fs::read_to_string(root.path().join("t.latexml.log")).unwrap();
  [stderr, log].map(|text| {
    text
      .lines()
      .filter(|line| wanted(line))
      .map(str::to_string)
      .collect()
  })
}

/// TeX's log of the repro (pdflatex): `R1^^MFatal:doc:cr x`, `Fa^^[[0mtal:doc:mid x`, `R5^^[ no such letter here`; a line
/// that reads as a record starts with a space. Base: the raw characters, and `R5` alone (the text after an escape
/// character left the log up to the next "m").
#[test]
fn batchsecr_control_characters_are_written_as_tex_writes_them() {
  for lines in lines_of(repro!("message_control_characters"), |line| {
    line.contains("doc:") || line.starts_with("R5")
  }) {
    assert_eq!(lines, [
      " R1^^MFatal:doc:cr x",
      " R2^^LFatal:doc:ff x",
      " R3^^KFatal:doc:vt x",
      " R4^^^^2028Fatal:doc:ls x",
      " R6^^85Fatal:doc:nel x",
      " Fa^^[[0mtal:doc:mid x",
      " ^^[[31mFatal:doc:colour x",
      " Fat^^[[1mal:doc:first x",
      "R5^^[ no such letter here",
    ]);
  }
}

/// Perl's `generateMessage` (Common/Error.pm:614-665): the first line, its location, the message's further lines behind
/// a TAB. Base: the further lines stood before the location at the line's start. Witness 1308.2359.
#[test]
fn batchsecr_a_records_location_follows_its_first_line() {
  let source = "\\documentclass{article}\n\\begin{document}\n\\errmessage{one^^J^^Jtwo^^Jthree}\n\\end{document}\n";
  let root = tempfile::tempdir().unwrap();
  std::fs::write(root.path().join("t.tex"), source).unwrap();
  let stderr = convert_at(root.path(), "t.tex", "t.xml");
  let log = std::fs::read_to_string(root.path().join("t.latexml.log")).unwrap();
  let record = "\nError:errmessage:\\errmessage one\n\tat t.tex; line 3 col 1 - line 3 col 28\n\ttwo\n\tthree\n\tIn ";
  for text in [&stderr, &log] {
    assert_eq!(text.matches(record).count(), 1, "{text}");
  }
}

/// A source that cannot be read ends before its conversion: the binary writes the Fatal's log itself, laid out alike.
/// Base: the name's second line stood at the line's start.
#[cfg(unix)]
#[test]
fn batchsecr_the_log_of_an_unreadable_source_is_laid_out_alike() {
  let root = tempfile::tempdir().unwrap();
  let source = "s\nFatal:doc:zip x.zip";
  std::fs::write(root.path().join(source), "no archive").unwrap();
  let run = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([source, "--dest=t.html", "--log=t.log"])
    .current_dir(root.path())
    .output()
    .unwrap();
  let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
  let log = std::fs::read_to_string(Path::new(root.path()).join("t.log")).unwrap();
  for text in [stderr, log] {
    let fatals: Vec<&str> = text
      .lines()
      .filter(|line| line.contains("Fatal:"))
      .collect();
    assert_eq!(fatals.len(), 2, "{text}");
    assert_eq!(
      fatals[0],
      "Fatal:I/O:Archive Can't read in source archive 's"
    );
    assert!(fatals[1].starts_with("\tFatal:doc:zip x.zip': "), "{text}");
  }
}
