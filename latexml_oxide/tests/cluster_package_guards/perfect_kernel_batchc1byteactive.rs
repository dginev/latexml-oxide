//! Red/green guards for batch C1BYTEACTIVE: a C1 byte (0x80-0x9F) of a line that is not UTF-8, under `[utf8]`, which
//! the document took over — by `\catcode` or by a meaning of its own — stays the active character utf8.def:174-190
//! makes it, so the document's `\def` names and prints it (OXIDIZED_DESIGN_DIVERGENCES #481's addendum). Repros under
//! `tools/perfect_kernel/repros/unicode-catcodes/` hold the bytes, so they carry no `% row:`; each pdflatex-checked.
use latexml::util::test::{assert_element, convert_bytes_files_then};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! convert {
  ($name:literal) => {
    convert_bytes_files_then(
      include_bytes!(concat!(
        "../../../tools/perfect_kernel/repros/unicode-catcodes/",
        $name,
        ".tex"
      )),
      &[],
      Some("ar5iv.sty"),
      |_, _| (),
    )
  };
}

/// 2205.07691's Mac Roman bytes: `\catcode`\<8E>=13` then `\def <8E>{\'e}`, beside a 0xCF byte (outside C1, already
/// right), in the title and the text. Red (f4056f4082b): 1 Error (`expected:<cs>`), "caf<U+008E> cœur.".
#[test]
fn utf8_c1_byte_catcode_def_is_the_documents() {
  let (log, xml, ()) = convert!("utf8_c1_byte_catcode_def_is_the_documents");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "title", &[], "<title>Caf\u{e9}</title>");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">caf\u{e9} c\u{153}ur.</p>",
  );
}

/// The meaning path: `\lowercase{\def~}` names the C1 byte with no `\catcode` line, so its meaning is no longer
/// utf8.def's. Red (f4056f4082b): 0 Errors, "caf<U+008E>." (the definition unused).
#[test]
fn utf8_c1_byte_lowercase_def_is_the_documents() {
  let (log, xml, ()) = convert!("utf8_c1_byte_lowercase_def_is_the_documents");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">caf\u{e9}.</p>",
  );
}

/// utf8.def read again (`\inputencoding{utf8}`) replaces the document's meaning and ends its ownership: the byte is
/// #481's Latin-1 text again, not the code point's "not set up" error. Red (f4056f4082b): 1 Error at the `\def`.
#[test]
fn utf8_c1_byte_owned_then_utf8_reloaded() {
  let (log, xml, ()) = convert!("utf8_c1_byte_owned_then_utf8_reloaded");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">caf\u{8e}.</p>",
  );
}

/// No-regression control (the brief's): without `[utf8]` the byte is never read as other and no mark is set.
#[test]
fn c1_byte_catcode_def_without_inputenc() {
  let (log, xml, ()) = convert!("c1_byte_catcode_def_without_inputenc");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">caf\u{e9}.</p>",
  );
}

/// Round 1. latex.ltx:1296-1297 `\@ifdefinable` admits every active character (its name, `\@gobble\string#1`, is
/// empty), so `\newcommand` and `\@ifdefinable` define an owned C1 byte and a defined active `!`/`?`. Red
/// (f0030c4dda8): 1 Error, "caf xAy zCw." (each ignored as a redefinition).
#[test]
fn newcommand_admits_an_active_character() {
  let (log, xml, ()) = convert!("newcommand_admits_an_active_character");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">caf\u{e9} xBy zDw.</p>",
  );
}

/// Round 1. `\renewcommand` and `\providecommand` ask about an active character's control symbol
/// (latex.ltx:1287-1292, :1343-1349): `\renewcommand<8E>` errs as `\<8E>` is undefined and still defines it;
/// `\providecommand<8F>` defines the byte; `\providecommand"` and `\providecommand~` leave `"` and `~` alone (`\"`,
/// `\~` are defined). Red (f0030c4dda8): 1 Error (U+008F's), "café caf xBy zCw aXb.".
#[test]
fn renewcommand_names_an_active_characters_control_symbol() {
  let (log, xml, ()) = convert!("renewcommand_names_an_active_characters_control_symbol");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Error:latex:undefined Command \u{8e} undefined"),
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">caf\u{e9} caf\u{e8} xBy zCw a\u{a0}b.</p>",
  );
}
