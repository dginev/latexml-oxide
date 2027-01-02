use core::ops::{Range, RangeBounds};
// TODO:
// use encoding::all::ISO_8859_1;
// use encoding::{EncoderTrap, Encoding};
use std::{
  collections::VecDeque,
  fmt,
  fs::File,
  io,
  io::{BufReader, prelude::*},
  path::Path,
  rc::Rc,
  str,
  sync::LazyLock,
};

use regex::Regex;

use crate::{
  common::{
    arena::SymStr,
    error::{emit_warn, *},
    locator::Locator,
    numeric_ops::NumericOps,
    object::Object,
  },
  state::*,
  token::*,
  tokens::{NO_TOKENS, TeXString, Tokens},
  util::pathname,
};

const READLINE_PROGRESS_QUANTUM: usize = 25;

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum FoodType {
  File,
  // Binding,
  HTTP,
  HTTPS,
  Literal,
}

impl FoodType {
  /// TODO: Should be a From trait implementation, but am not allowed due to both &str and Option
  /// being external. Argh.
  pub fn opt_from_str(text: &str) -> Option<FoodType> {
    use self::FoodType::*;
    match text.to_lowercase().as_str() {
      "file" => Some(File),
      // "binding" => Some(Binding),
      "http" => Some(HTTP),
      "https" => Some(HTTPS),
      "literal" => Some(Literal),
      _ => None,
    }
  }
}

static LINEBREAK_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?s:\r\n?)|(?s:\n)").unwrap());
// LOWERHEX_REGEX removed — replaced with direct matches!() check in tex_hex_caret path.
static _SANITIZE_LINE_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"((\\ )*)\s*$").unwrap());

#[derive(Debug, Default)]
pub struct MouthOptions {
  pub fordefinitions: bool,
  pub at_letter:      bool,
  pub notes:          bool,
  pub content:        Option<String>,
  /// The string IS a document source (a file handed over as content: the
  /// cortex/in-process API, filecontents, an `\openin` overlay): keep its
  /// bytes and decode each line lazily under the encoding current when the
  /// line is read, exactly like a file mouth — so the pdfTeX byte mouth (K10)
  /// switched on by a package mid-document reaches the document's own text.
  /// Internal strings (`Tokenize!` bodies, `\scantokens`) stay pre-decoded.
  pub lazy_decode:    bool,
  /// The mouth reads a FILE — on disk or held in memory (filecontents, an
  /// `\openout` file): tex.web's `name>17` input level. Its end is an end of
  /// file for a balanced read (runaway, §338-339), whatever `foodtype` says
  /// about how it is read. Set by [`Mouth::create`]'s file paths.
  pub file_level:     bool,
  pub foodtype:       Option<FoodType>,
  pub source:         Option<String>,
  pub shortsource:    Option<String>,
}

/// What ends the lines a mouth reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum LineEnds {
  /// `\endlinechar`, each one (tex.web §362).
  #[default]
  Every,
  /// `\endlinechar`, each but the last: the text was cut out of a line that goes on ([`Mouth::excerpt`]).
  Inner,
  /// Nothing, whatever `\endlinechar` holds.
  Never,
}

/// The catcodes a mouth reads some characters with, in place of the State's: its own, so a file opened from inside the
/// text, or a group the text leaves open, never meets them, as it would an assignment.
#[derive(Debug, Clone, Default)]
enum OwnCatcodes {
  #[default]
  None,
  /// See [`Mouth::with_bib_data_literals`].
  BibData,
  /// Of each character, the State's catcode as the mouth was made, and the one it reads it with while that stands
  /// ([`Mouth::excerpt`]).
  Held(Vec<(char, Catcode, Catcode)>),
  /// See [`Mouth::with_own_characters`].
  Characters,
}

#[derive(Debug)]
pub struct Mouth {
  fordefinitions:         bool,
  at_letter:              bool,
  notes:                  bool,
  at_eof:                 bool,
  nchars:                 usize,
  colno:                  usize,
  lineno:                 usize,
  /// Source start `(lineno, colno)` of the most recently *begun* token,
  /// captured in `read_token` after inter-token skips and before the token's
  /// first char is consumed. Foundation for §1 accurate construct-start ranges
  /// (docs/performance/SOURCE_PROVENANCE.md). Semantically inert until consumed by a ranged
  /// locator; written unconditionally — two writes, below the hot-path noise
  /// floor and cheaper than a per-read flag check.
  last_token_start:       (usize, usize),
  foodtype:               FoodType,
  own_catcodes:           OwnCatcodes,
  line_ends:              LineEnds,
  /// A string of ours, cut out of a line that goes on (a listings escape, expl3's `\tl_rescan:nn`): a `\` at its end is
  /// `\ `, whose space the line reader took (1206.5648, 2009.03286), not the end of a line of TeX's.
  cut_from_a_line:        bool,
  /// See [`MouthOptions::lazy_decode`].
  lazy_decode:            bool,
  /// See [`MouthOptions::file_level`].
  file_level:             bool,
  saved_at_cc:            Option<Catcode>,
  saved_include_comments: Option<bool>,
  note_message:           Option<String>,
  source:                 String,
  /// `source` pre-interned at construction, so per-token / per-conditional
  /// locator building ([`Object::get_locator`], [`Mouth::get_locator_from_start`])
  /// is pure field copies instead of an interner probe over the path string.
  /// `source` is never mutated after construction, so the two cannot drift.
  source_sym:             SymStr,
  shortsource:            String,
  skipping_spaces:        bool,
  // pub handle : Option<File>,
  chars:                  Vec<char>,
  buffer:                 VecDeque<String>,
  /// The lines of `raw_bytes` not yet decoded, as ranges into it: a file is held once, not as a `Vec` per line.
  raw_buffer:             VecDeque<Range<usize>>,
  raw_bytes:              Rc<[u8]>,
  /// The name of the control sequence being read ([`Self::handle_escape`]), spelled in a buffer reused across tokens.
  cs_name:                String,
  reader:                 Option<BufReader<File>>,
  /// This mouth reads input BYTES (a file, or a document handed over as content),
  /// not an engine string: see [`eight_bit_input_char`].
  reads_input_bytes:      bool,
  /// The line in `buffer` was decoded as the Latin-1 image of its bytes (it is
  /// not UTF-8, or the input encoding is a byte encoding) — see `line_is_bytes`.
  buffered_line_is_bytes: bool,
  /// The current line's characters in U+0080..U+00FF ARE its input bytes, not
  /// UTF-8-decoded characters: only those reach [`eight_bit_input_char`].
  line_is_bytes:          bool,
  /// Positions in `chars` of the current line where a `^^xx` / `^^X` code was
  /// reduced to its byte (tex.web §355) — bytes even on a UTF-8 line, and still
  /// bytes when the reduced character is read again after a peek.
  caret_bytes:            Vec<usize>,
}

impl PartialEq for Mouth {
  fn eq(&self, other: &Mouth) -> bool { self.source == other.source }
}

impl Mouth {
  /// A copy of this mouth, to read on while this one stays where it is (`state::input_stream_to_change`; the lookahead
  /// of `gullet::input_closes_conditional`): a file it reads from
  /// disk is opened again at the same offset; one that cannot be ends where the lines it holds end, enough for a run about to
  /// be undone.
  pub fn copy_for_a_rollback(&mut self) -> Mouth {
    use std::io::{Seek, SeekFrom};
    let source = self.source.clone();
    let reader = self.reader.as_mut().and_then(|reader| {
      let at = reader.stream_position().ok()?;
      // (the name `open_file` judged, judged again as it is opened again)
      let mut file = pathname::read_allowed(&source)
        .then(|| File::open(&source).ok())
        .flatten()?;
      file.seek(SeekFrom::Start(at)).ok()?;
      Some(BufReader::new(file))
    });
    Mouth {
      fordefinitions: self.fordefinitions,
      at_letter: self.at_letter,
      notes: self.notes,
      at_eof: self.at_eof,
      nchars: self.nchars,
      colno: self.colno,
      lineno: self.lineno,
      last_token_start: self.last_token_start,
      foodtype: self.foodtype,
      own_catcodes: self.own_catcodes.clone(),
      line_ends: self.line_ends,
      cut_from_a_line: self.cut_from_a_line,
      lazy_decode: self.lazy_decode,
      file_level: self.file_level,
      saved_at_cc: self.saved_at_cc,
      saved_include_comments: self.saved_include_comments,
      note_message: self.note_message.clone(),
      source,
      source_sym: self.source_sym,
      shortsource: self.shortsource.clone(),
      skipping_spaces: self.skipping_spaces,
      chars: self.chars.clone(),
      buffer: self.buffer.clone(),
      raw_buffer: self.raw_buffer.clone(),
      raw_bytes: Rc::clone(&self.raw_bytes),
      cs_name: String::new(),
      reader,
      reads_input_bytes: self.reads_input_bytes,
      buffered_line_is_bytes: self.buffered_line_is_bytes,
      line_is_bytes: self.line_is_bytes,
      caret_bytes: self.caret_bytes.clone(),
    }
  }
}

impl Default for Mouth {
  fn default() -> Self {
    // Historically the source was `"Anonymous String {gid}"` with a
    // per-instance gid, which Locator::source then pinned into the arena.
    // The gid served no functional purpose and made every anonymous mouth
    // unique at the SymStr layer — fine for a handful of mouths, but
    // catastrophic when a runaway error-recovery path creates millions
    // (arxiv 1210.4211 under parallel load: 50M anonymous mouths saturated
    // the u32 interner offset). Collapsing onto a shared static label makes
    // the per-mouth cost arena-free, and the pin-count sentinel remains as
    // a symptom detector for the *actual* bug (something is still creating
    // 50M anonymous mouths — that's a runaway loop to track down, now with
    // the arena side-effect removed).
    Mouth {
      notes:                  false,
      note_message:           None,
      fordefinitions:         false,
      at_letter:              false,
      at_eof:                 false,
      skipping_spaces:        false,
      lineno:                 0,
      colno:                  0,
      last_token_start:       (0, 0),
      chars:                  Vec::new(),
      nchars:                 0,
      source:                 String::from("Anonymous String"),
      source_sym:             crate::pin!("Anonymous String"),
      shortsource:            s!("String"),
      // handle : None,
      foodtype:               FoodType::File,
      own_catcodes:           OwnCatcodes::None,
      line_ends:              LineEnds::Every,
      cut_from_a_line:        false,
      lazy_decode:            false,
      file_level:             false,
      saved_at_cc:            None,
      saved_include_comments: None,
      buffer:                 VecDeque::new(),
      raw_buffer:             VecDeque::new(),
      raw_bytes:              Rc::from([]),
      cs_name:                String::new(),
      reader:                 None,
      reads_input_bytes:      false,
      buffered_line_is_bytes: false,
      line_is_bytes:          false,
      caret_bytes:            Vec::new(),
    }
  }
}

impl fmt::Display for Mouth {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "Mouth[{}]", self.source) }
}
impl Object for Mouth {
  fn stringify(&self) -> String { s!("Mouth[<string>{}x{}]", self.lineno, self.colno) }
  fn get_locator(&self) -> Option<Locator> {
    let (to_line, to_column) = (self.lineno, self.colno);
    let max_col = if self.nchars > 0 {
      self.nchars - 1
    } else {
      self.nchars
    }; // There is always a trailing EOL char, if any
    let (from_line, from_column) = if to_column > 0 && to_column >= max_col {
      (to_line, 0)
    } else {
      (to_line, to_column)
    };
    // Perl Mouth.pm L199 (#2671): columns in Locator are 1-indexed; the Mouth's
    // internal colno counter is 0-indexed (character array index), so we add 1
    // when producing the Locator for error-message display.
    // A Mouth always has a position, so this is always `Some`.
    Some(Locator::from_sym(
      self.source_sym,
      from_line as u32,
      (from_column + 1) as u32,
      to_line as u32,
      (to_column + 1) as u32,
    ))
  }
}

/// Decode raw input bytes as text when no encoding has been declared:
/// valid UTF-8 is taken as-is, anything else is a Latin-1 passthrough
/// (byte → char).
///
/// Mirrors Perl `Mouth.pm` L75-80: when `PERL_INPUT_ENCODING` is undef Perl
/// never decodes, so the bytes pass through untouched and the read cannot
/// fail. The point is that a non-UTF-8 file is **never lost** — only decoded
/// conservatively. `std::fs::read_to_string` gives the opposite behaviour
/// (hard error on the first stray byte), which silently cost witness
/// 2605.00490 its entire bibliography: a JabRef-written `.bib` self-declaring
/// `% Encoding: Cp1252`. Real `bibtex` 0.99d is 8-bit clean and reads it fine.
///
/// Latin-1 (rather than `from_utf8_lossy`) is the better fallback here
/// because it is lossless byte → char: legacy `.bib` files are overwhelmingly
/// Latin-1/Cp1252, whose accented names survive intact instead of collapsing
/// to U+FFFD.
///
/// The fallback is applied **per line**, not per buffer. `raw` is a single
/// line when the Mouth calls this, but a whole file when a `.bib` reader does,
/// and decoding a whole file as Latin-1 because of one stray byte would
/// mojibake every correctly-UTF-8-encoded name in it (`é` → `Ã©`). Per-line
/// keeps the damage to the offending line and matches the Mouth's own
/// granularity. The all-valid-UTF-8 case (the overwhelming majority) still
/// costs exactly one `from_utf8` SIMD validation of the whole buffer.
/// KERNEL_CAPABILITIES K10: under the pdfTeX byte mouth a non-ASCII string
/// has two spellings — the bytes (a run of chars in U+0080..U+00FF, from
/// `\string`/`\detokenize`/`\csname` of the active bytes, or a stringified
/// token list) and the character the octet readers emit. pdfTeX knows only
/// the bytes, so the two never meet there; here they meet at every string
/// boundary (a color name defined from a detokenized list and used from the
/// text — cncolours.sty:21 vs pgfornament-han-doc; hyperref's `pdftitle`;
/// a theorem tag). Decode every maximal byte run that is valid UTF-8 back
/// into its characters; anything else stays as it is. A no-op unless the
/// byte mouth is on.
pub fn decode_byte_mouth_runs(s: &str) -> std::borrow::Cow<'_, str> {
  if !s.chars().any(is_byte_spelling) || !lookup_bool_sym(crate::pin!("PDFTEX_BYTE_MOUTH")) {
    return std::borrow::Cow::Borrowed(s);
  }
  let mut out = String::with_capacity(s.len());
  let mut run: Vec<u8> = Vec::new();
  for c in s.chars() {
    if is_byte_spelling(c) {
      run.push(c as u32 as u8);
    } else {
      decode_byte_run(&mut run, &mut out);
      out.push(c);
    }
  }
  decode_byte_run(&mut run, &mut out);
  std::borrow::Cow::Owned(out)
}

/// Whether the file `path` reads as binary: more than a third of its first 512 bytes are NUL or control bytes other
/// than tab, newline, return and escape. False for an empty or unreadable file. It stands in for Perl's `-B`
/// (Mouth/file.pm:37), which differs (perl `pp_fttext`): there one NUL makes a file binary, backspace and form feed
/// count as text, and a high byte counts against the file unless the block is valid UTF-8. Shared by the mouth, which
/// refuses such a file, and the main-file detection, whose any-name pass skips one.
pub fn appears_binary(path: &Path) -> bool {
  let mut buf = [0u8; 512];
  let Ok(n) = File::open(path).and_then(|mut f| f.read(&mut buf)) else {
    return false;
  };
  let non_text = buf[..n]
    .iter()
    .filter(|&&b| b == 0 || (b < 0x20 && b != b'\n' && b != b'\r' && b != b'\t' && b != 0x1b))
    .count();
  n > 0 && non_text * 3 > n
}

/// The value holding utf8.def's undeclared-character error installed for `ch` (utf8_def.rs), which only that
/// definition matches.
pub fn utf8_undeclared_error_key(ch: char) -> String { s!("utf8_def:undeclared:{:X}", ch as u32) }

/// The value marking a C1 character (U+0080-U+009F) whose catcode TeX code assigned under `[utf8]` (`\catcode`'s
/// setter, tex_character.rs), so a byte of a byte-decoded line stays that active character (OD #481's addendum).
pub fn utf8_c1_catcode_key(ch: char) -> String { s!("lx@utf8@c1@catcode:{:X}", ch as u32) }

/// Whether the document owns the active C1 character `ch` under `[utf8]`: it assigned its catcode, or gave it a
/// meaning other than utf8.def's (a `\lowercase{\def~}` names it with no `\catcode`).
fn utf8_c1_byte_is_owned(ch: char) -> bool {
  lookup_bool(&utf8_c1_catcode_key(ch))
    || lookup_value(&utf8_undeclared_error_key(ch))
      .is_some_and(|installed| lookup_meaning(&T_ACTIVE!(ch)) != Some(installed))
}

/// A char that spells a byte under the byte mouth: the Latin-1 image of
/// 0x80..0xFF (`decode_bytes` "bytes" branch).
fn is_byte_spelling(c: char) -> bool { ('\u{80}'..='\u{FF}').contains(&c) }

/// The opposite of [`decode_byte_mouth_runs`], for text of ours read under the document's catcodes: a character in
/// U+0080..U+00FF, which the byte mouth would take for a byte (`é`, U+00E9, begins a three-byte character: in a BibTeX
/// style's label it took the next two tokens of `{{López-Coto, Rubén}}`, 2606.25868), spelled as its two bytes. Bytes
/// that spell a character stay (also where the two were meant as two characters), and so do characters from U+0100 on,
/// which are no bytes. A no-op unless the byte mouth is on, and where each byte is a character (`EIGHT_BIT_INPUT`: an
/// 8-bit `\inputencoding` after CJK, 1911.09969, 2005.03361).
fn spell_as_bytes(text: &str) -> std::borrow::Cow<'_, str> {
  if text.is_ascii()
    || !text.chars().any(is_byte_spelling)
    || !lookup_bool_sym(crate::pin!("PDFTEX_BYTE_MOUTH"))
    || lookup_bool_sym(crate::pin!("EIGHT_BIT_INPUT"))
  {
    return std::borrow::Cow::Borrowed(text);
  }
  let mut out = String::with_capacity(text.len() * 2);
  let mut run: Vec<u8> = Vec::new();
  let spell = |run: &mut Vec<u8>, out: &mut String| {
    for chunk in run.utf8_chunks() {
      out.extend(chunk.valid().bytes().map(char::from));
      for &byte in chunk.invalid() {
        let mut pair = [0; 2];
        out.extend(
          char::from(byte)
            .encode_utf8(&mut pair)
            .bytes()
            .map(char::from),
        );
      }
    }
    run.clear();
  };
  for c in text.chars() {
    if is_byte_spelling(c) {
      run.push(c as u32 as u8);
    } else {
      spell(&mut run, &mut out);
      out.push(c);
    }
  }
  spell(&mut run, &mut out);
  std::borrow::Cow::Owned(out)
}

/// Decode one maximal byte run SEQUENCE by sequence: every valid UTF-8
/// sequence becomes its character, an invalid byte stays its Latin-1 image,
/// and a trailing INCOMPLETE sequence stays as bytes — it is still being
/// assembled when the run is a text node the bytes reach one token at a time
/// (`byte_mouth_pending_tail`). An all-or-nothing `from_utf8` of the run
/// mis-read a decoded Latin-1 character (é = U+00E9, a 3-byte lead's image)
/// next to a fresh CJK sequence as one invalid run and left both undecoded.
fn decode_byte_run(run: &mut Vec<u8>, out: &mut String) {
  let mut rest: &[u8] = run;
  while !rest.is_empty() {
    match str::from_utf8(rest) {
      Ok(text) => {
        out.push_str(text);
        break;
      },
      Err(e) => {
        let (valid, bad) = rest.split_at(e.valid_up_to());
        out.push_str(str::from_utf8(valid).unwrap_or_default());
        let n = e.error_len().unwrap_or(bad.len());
        out.extend(bad[..n].iter().map(|&b| b as char));
        rest = &bad[n..];
      },
    }
  }
  run.clear();
}

/// Byte offset in `s` where a trailing INCOMPLETE UTF-8 sequence in the byte
/// spelling begins (`s.len()` when there is none). The text-run merge in
/// `Document::open_text_internal` re-decodes only from there: the bytes of
/// one character arrive one token at a time (tex.web §1034: one char node per
/// byte), so a run is complete only once its last continuation byte is on,
/// and everything before the pending lead byte is already decoded (or
/// invalid and final). Invariant relied on: a decoded character in
/// U+00C2..U+00F4 (é, Ã) is never followed by raw continuation bytes without
/// their own lead — well-formed input never produces that shape, so the one
/// preceding character this looks back at is only ever re-merged when it IS
/// the pending lead byte.
pub fn byte_mouth_pending_tail(s: &str) -> usize {
  let mut continuations = 0usize;
  for (i, c) in s.char_indices().rev() {
    let u = c as u32;
    if (0x80..=0xBF).contains(&u) {
      continuations += 1;
      if continuations > 3 {
        return s.len();
      }
      continue;
    }
    let needed = match u {
      0xC2..=0xDF => 1,
      0xE0..=0xEF => 2,
      0xF0..=0xF4 => 3,
      _ => return s.len(),
    };
    return if continuations < needed { i } else { s.len() };
  }
  s.len()
}

pub fn decode_input_bytes(raw: &[u8]) -> String {
  match str::from_utf8(raw) {
    Ok(s) => s.to_string(),
    Err(_) => {
      let mut out = String::with_capacity(raw.len());
      for (i, line) in raw.split(|&b| b == b'\n').enumerate() {
        if i > 0 {
          out.push('\n');
        }
        match str::from_utf8(line) {
          Ok(s) => out.push_str(s),
          Err(_) => out.extend(line.iter().map(|&b| b as char)),
        }
      }
      out
    },
  }
}

/// The character an 8-bit input byte stands for, when it reaches the tokenizer as a
/// plain letter or other character instead of through its active inputenc
/// definition.
///
/// inputenc makes every upper byte active (`\DeclareInputText{199}{\CYRZ}`,
/// cp1251.def:54), and the active definition yields the character. A package that
/// hands the bytes back to the letter class (russ.sty:58-63 `\catcode…=11`, so
/// Cyrillic words can form control-sequence names) bypasses that definition: in TeX
/// the byte then goes straight to the font as a slot, and T2A's letter block is laid
/// out like cp1251, so the glyph is still the letter the author typed. LaTeXML is
/// Unicode-native — a byte is decoded where it enters, as utf8 input already is — so
/// the byte becomes the character its own inputenc declaration produces: the active
/// definition followed through single-token macros (`\IeC{…}` unwrapped) to one
/// character (`\CYRZ` → `З`, fontenc_sty.rs). Only for a genuine input byte — a
/// character of a file line that is not UTF-8 (decoded as its bytes), or a `^^xx`
/// code — under a declared 8-bit input encoding, outside the pdfTeX byte mouth (K10);
/// a valid UTF-8 line keeps its characters (é stays é in an `\input` UTF-8 file). The
/// catcode stays the byte's. Everything downstream is then Unicode, so the font map
/// never has to guess whether a code in 128–255 is a slot or a character.
/// `None` keeps the byte (no declaration, or one that is not a single character).
/// OXIDIZED_DESIGN #266.
fn eight_bit_input_char(byte: char) -> Option<char> {
  use crate::definition::Definition;
  if lookup_bool_sym(crate::pin!("PDFTEX_BYTE_MOUTH")) {
    return None;
  }
  let encoding = lookup_string_from_sym(crate::pin!("INPUT_ENCODING"));
  if encoding.is_empty() || encoding == "utf8" {
    return None;
  }
  let mut meaning = lookup_meaning(&T_ACTIVE!(byte))?;
  for _ in 0..6 {
    let Stored::Expandable(ref defn) = meaning else {
      return None;
    };
    let Some(crate::definition::ExpansionBody::Tokens(body)) = defn.get_expansion() else {
      return None;
    };
    let toks: Vec<Token> = body
      .unlist_ref()
      .iter()
      .copied()
      .filter(|t| {
        !matches!(t.get_catcode(), Catcode::BEGIN | Catcode::END) && !t.with_str(|s| s == "\\IeC")
      })
      .collect();
    let [t] = toks.as_slice() else {
      return None;
    };
    match t.get_catcode() {
      Catcode::LETTER | Catcode::OTHER => {
        let mut it = t.with_str(|s| s.chars().collect::<Vec<char>>()).into_iter();
        return match (it.next(), it.next()) {
          (Some(c), None) if c != byte => Some(c),
          _ => None,
        };
      },
      Catcode::CS => {
        // A LaTeX text command (`\CYRZ` = the `\cf@encoding` dispatch,
        // latex.ltx `\DeclareTextSymbol`): its glyph is `\<encoding>\CYRZ` for
        // the font encoding current when the byte is READ (TeX resolves it when
        // the letter is typeset), a one-character primitive decoded from that
        // encoding's font map (sect08.rs) — T2A slot 199 → `З`.
        if let Some(c) = text_symbol_char(t) {
          return Some(c);
        }
        meaning = lookup_meaning(t)?;
      },
      Catcode::ACTIVE => meaning = lookup_meaning(t)?,
      _ => return None,
    }
  }
  None
}

/// The single character `\<current encoding><cs>` typesets, if it is a
/// `\DeclareTextSymbol` glyph (a primitive with a one-character string body).
pub fn text_symbol_char(cs: &Token) -> Option<char> {
  use crate::definition::PrimitiveBody;
  // `\cf@encoding` is the current font's encoding (a computed macro here).
  let encoding = lookup_font()?.get_encoding()?.to_string();
  let glyph_cs = T_CS!(format!("\\{}{}", encoding.trim(), cs.to_string()));
  let Some(Stored::Primitive(prim)) = lookup_meaning(&glyph_cs) else {
    return None;
  };
  let Some(PrimitiveBody::String(sym)) = prim.replacement else {
    return None;
  };
  let mut it = crate::common::arena::with(sym, |s| s.chars().collect::<Vec<char>>()).into_iter();
  match (it.next(), it.next()) {
    (Some(c), None) => Some(c),
    _ => None,
  }
}

impl Mouth {
  // Factory method;
  // Create an appropriate Mouth
  // options are
  //  quiet,
  //  atletter,
  //  content
  //
  // DG: For now we are using a `foodtype` field instead of subclassing mouth, as it feels more
  // compact in this particular application     we're really looking at a unified Mouth
  // application logic, with a capacity of reading different kinds of sources
  pub fn create(source: &str, mut options: MouthOptions) -> Result<Self> {
    if let Some(content) = options.content.take() {
      // we've cached the content of this source
      let (_dir, name, ext) = pathname::split(source);
      options.source = Some(source.to_string());
      options.shortsource = Some(s!("{}.{}", name, ext));
      options.lazy_decode = true;
      options.file_level = true;
      // Read-log: a named cached-content open (filecontents / LSP overlay).
      record_opened_source(crate::common::arena::pin(source));
      Mouth::new(&content, Some(options))
    } else if source.starts_with("literal:") {
      let source = source.replacen("literal:", "", 1);
      // we've supplied literal data
      options.source = None; // the source does not have a corresponding file name
      options.foodtype = FoodType::opt_from_str("literal");
      Mouth::new(&source, Some(options))
    } else if source.is_empty() {
      Mouth::new("", Some(options))
    } else {
      let (_dir, name, ext) = pathname::split(source);
      options.foodtype = FoodType::opt_from_str(&pathname::protocol(source));
      options.file_level = true;
      options.source = Some(source.to_string());
      if options.shortsource.is_none() {
        options.shortsource = Some(if ext.is_empty() {
          name
        } else {
          s!("{}.{}", name, ext)
        });
      }
      // Read-log: a named file open (recorded even when the open then
      // fails — a pinned-but-missing path that later APPEARS must read
      // as a dependency change).
      record_opened_source(crate::common::arena::pin(source));
      Mouth::new(source, Some(options))
    }
  }

  /// What kind of source feeds this mouth (file vs literal/string injection).
  pub fn foodtype(&self) -> FoodType { self.foodtype }

  /// Whether this mouth reads a file (see [`MouthOptions::file_level`]).
  pub fn is_file_level(&self) -> bool { self.file_level }

  /// Whether this mouth reads the document's own text: a content file (`binding::content::load_tex_content`, the
  /// converter's in-memory source), its notes on and not read for definitions — no package's, class's or binding's.
  pub fn is_document_text(&self) -> bool { self.notes && !self.fordefinitions }

  pub fn new(text: &str, options: Option<MouthOptions>) -> Result<Self> {
    let ours = options.is_none();
    let mut mouth = match options {
      None => Mouth {
        foodtype: FoodType::Literal,
        cut_from_a_line: true,
        ..Mouth::default()
      },
      Some(opts) => {
        let shortsource = opts.shortsource.unwrap_or_else(|| s!("String"));
        let source = opts.source.unwrap_or_default();
        Mouth {
          foodtype: opts.foodtype.unwrap_or(FoodType::Literal),
          fordefinitions: opts.fordefinitions,
          at_letter: opts.at_letter,
          notes: opts.notes,
          lazy_decode: opts.lazy_decode,
          file_level: opts.file_level,
          source_sym: crate::common::arena::pin(&source),
          source,
          shortsource,
          ..Mouth::default()
        }
      },
    };
    if ours {
      mouth.open(&spell_as_bytes(text))?;
    } else {
      mouth.open(text)?;
    }
    Ok(mouth)
  }

  /// A mouth over `text` as eTeX's pseudo-file (pdftex.web `pseudo_start`, `pseudo_input`): a line ends at `newline`,
  /// `\newlinechar`, alone, and loses its trailing spaces. LaTeXML's own: a CR of catcode 5 ends a line too, where TeX
  /// drops the rest of it. [`Self::new`] cuts at every LF and CR, as Perl's `splitLines` (Mouth.pm:127).
  pub fn pseudo_file(text: &str, newline: Option<char>) -> Result<Self> {
    let mut mouth = Mouth::new("", None)?;
    mouth.cut_from_a_line = false;
    let cr_ends = lookup_catcode('\r') == Some(Catcode::EOL);
    // `\^^M` is a name, no line end
    let mut escaped = false;
    mouth.buffer = spell_as_bytes(text)
      .split_terminator(|ch| {
        let ends = newline == Some(ch) || (ch == '\r' && cr_ends && !escaped);
        escaped = !ends && !escaped && lookup_catcode(ch) == Some(Catcode::ESCAPE);
        ends
      })
      .map(|line| line.trim_end_matches(' ').to_owned())
      .collect();
    Ok(mouth)
  }

  /// Read `% & #` as ordinary characters (catcode 12) instead of comment,
  /// alignment tab and parameter, for the whole life of this mouth.
  ///
  /// **Treatment 1 of two** (see `OXIDIZED_DESIGN #74`): this is "be `bibtex`".
  /// BibTeX's lexer interprets only braces and the entry/field delimiters — it
  /// has no comment syntax inside an entry (`%` is significant only in the junk
  /// BETWEEN entries, `Pre::BibTeX::skipJunk`), no alignment and no parameters.
  /// So a field value it hands back is a string in which all three are ordinary
  /// characters: a percent-encoded URL, a publisher's name ("Taylor &
  /// Francis"), an issue number.
  ///
  /// Re-injected as TeX source (BibTeX.pool's `\bibentry@create`) under the
  /// default catcodes, each misfires: `%` (14) comments out the rest of its
  /// line — the field's own closing brace included — so the entry's group never
  /// closes; `&` (4) is a stray alignment tab and is dropped; `#` (6) reaches
  /// the Stomach as a parameter token. Reading the injected text with all three
  /// neutralized preserves the value BibTeX actually parsed, **without altering
  /// a byte of it**.
  ///
  /// **`_` is deliberately NOT in this set**, and the reason is the boundary
  /// between the two treatments. A catcode is decided at tokenization, before
  /// anything knows whether it is inside `$…$` — and a subscript in a `.bib`
  /// title's math (`title = {Bounds on $x_1+x_2$}`) is *legitimate TeX* that
  /// must keep working. `_` therefore belongs to treatment 2
  /// (`bibtex.rs::escape_bib_data_specials`), which walks the value and skips
  /// math spans. Measured: putting `_` here silently flattened every
  /// subscript in a bibliography title. The other three have no legitimate
  /// meaning inside a `.bib` field, in math or out.
  ///
  /// A `\catcode` in the injected text cannot do this job either: the catcode
  /// would still be a State assignment, so a raw `.sty` opened from inside a
  /// field handler would inherit it — and so would the document. Scoping to the
  /// Mouth keeps the rule attached to the *text that BibTeX lexed*, which is
  /// exactly where it belongs.
  ///
  /// Only the TeX-special meaning is removed: a character that has been given
  /// some other catcode (LETTER, say) keeps it. And `\%`, `\&`, `\#` still
  /// work, because the backslash is untouched.
  pub fn with_bib_data_literals(mut self) -> Self {
    self.own_catcodes = OwnCatcodes::BibData;
    self
  }

  /// Read each character from U+0080 up as itself, a letter where the State says LETTER, else OTHER: TeX code of our own
  /// (`stomach::raw_tex`) means the character, never the document encoding's byte of that number (2307.04899: siunitx's `°`
  /// under koi8-r; OXIDIZED_DESIGN_DIVERGENCES #1649).
  pub fn with_own_characters(mut self) -> Self {
    self.own_catcodes = OwnCatcodes::Characters;
    self
  }

  /// A mouth over `text`, cut out of lines that go on after it and that a package read under `catcodes` (a listings escape,
  /// OXIDIZED_DESIGN_DIVERGENCES #1320), which hold until the text assigns different ones. Assigned around the mouth, their
  /// undoing could land in a group the text left open, and the rest of the document keep them (2303.07142).
  pub fn excerpt(text: &str, catcodes: &[(char, Catcode)]) -> Result<Self> {
    let mut mouth = Mouth::new(text, None)?;
    mouth.line_ends = LineEnds::Inner;
    if text.ends_with(['\n', '\r']) {
      // (the line break before the cut: `split_lines` drops the empty rest)
      mouth.buffer.push_back(String::new());
    }
    // (the mouth has none of its own yet, so `catcode_of` is the State's)
    let held = catcodes
      .iter()
      .map(|&(ch, cc)| (ch, mouth.catcode_of(ch), cc))
      .collect();
    mouth.own_catcodes = OwnCatcodes::Held(held);
    Ok(mouth)
  }

  /// The character this mouth ends the line it just fetched with ([`LineEnds`]).
  fn endline_char(&self) -> Option<char> {
    match self.line_ends {
      LineEnds::Never => None,
      LineEnds::Inner if self.buffer.is_empty() && self.raw_buffer.is_empty() => None,
      LineEnds::Every | LineEnds::Inner => endline_char(),
    }
  }

  pub fn get_source(&self) -> &str { &self.source }

  pub fn open(&mut self, content: &str) -> Result<()> {
    match self.foodtype {
      FoodType::File => self.open_file(content)?,
      FoodType::Literal => self.open_literal(content),
      FoodType::HTTP => self.open_http(content),
      FoodType::HTTPS => self.open_https(content),
    };
    self.initialize();
    Ok(())
  }

  fn open_file(&mut self, pathname: &str) -> Result<()> {
    if self.foodtype == FoodType::File {
      // Every TeX text a confined conversion reads opens here, whoever built the name (a package's internal command,
      // a macro body): judged as opened, refused an Error and read as empty
      // (OXIDIZED_DESIGN_DIVERGENCES #1183).
      if !pathname::read_allowed(pathname) {
        if pathname::refused_exists(pathname) {
          pathname::refuse(pathname);
        } else {
          Error!(
            "I/O",
            pathname,
            s!("Can't find file {}", pathname),
            "Reading it as empty"
          );
        }
        return Ok(());
      }
      // Perl: check readable, then check binary (non-empty), then open
      let metadata = std::fs::metadata(pathname);
      match &metadata {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
          // Perl Mouth/file.pm:32-41 `openFile`: an unreadable/unopenable file
          // is a recoverable `Error('I/O', …)` and the mouth stays empty —
          // callers pre-check with FindFile, so this is a race or a stale
          // path, not a reason to abort the document. (It was a `fatal!`
          // here, which since 56fc logs at the raise: a probing `\openin`
          // then surfaced `Fatal:Mouth:MissingFile` — s108, four docs.)
          Error!(
            "I/O",
            pathname,
            s!("Can't find file {}", pathname),
            "Reading it as empty"
          );
          return Ok(());
        },
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
          Error!(
            "I/O",
            "unreadable",
            s!("File {} is not readable. Ignoring.", pathname),
            "",
            "",
            self.get_location()
          );
          return Ok(());
        },
        Err(e) => {
          return Err(io::Error::new(e.kind(), e.to_string()).into());
        },
        Ok(meta) => {
          // Every opened source file raises the runaway-token backstop in
          // proportion (see `gullet::scale_token_limit_to_source`).
          crate::gullet::scale_token_limit_to_source(meta.len());
          // Perl Mouth/file.pm:37 `(!-z $pathname) && (-B $pathname)`.
          if meta.len() > 0 && appears_binary(Path::new(pathname)) {
            Error!(
              "invalid",
              "binary",
              s!("Input file {} appears to be binary. Ignoring.", pathname),
              "",
              "",
              self.get_location()
            );
            return Ok(());
          }
        },
      }
      let f = match File::open(pathname) {
        Ok(f) => f,
        Err(e) => {
          Error!(
            "I/O",
            "open",
            s!("Can't open {} for reading: {}", pathname, e),
            "",
            "",
            self.get_location()
          );
          return Err(e.into());
        },
      };
      let reader = BufReader::new(f);
      self.reader = Some(reader);
      self.reads_input_bytes = true;
      self.buffer = VecDeque::new();
      self.raw_buffer = VecDeque::new();
      self.raw_bytes = Rc::from([]);
    }
    Ok(())
  }
  fn open_literal(&mut self, content: &str) {
    if self.lazy_decode {
      // A document handed over as content: bytes, decoded per line on read
      // (`get_next_line`), like a file.
      self.raw_buffer = Mouth::split_raw_lines(content.as_bytes());
      self.raw_bytes = Rc::from(content.as_bytes());
      self.reads_input_bytes = true;
    } else {
      self.buffer = Mouth::split_lines(content);
    }
  }
  fn open_http(&mut self, url: &str) {
    emit_warn(
      "unsupported",
      "http_input",
      &format!("HTTP input not supported: {url}"),
    );
  }
  fn open_https(&mut self, url: &str) {
    emit_warn(
      "unsupported",
      "http_input",
      &format!("HTTPS input not supported: {url}"),
    );
  }
  // fn open_binding(&mut self, _content: &str) {}

  fn initialize(&mut self) {
    // `@`'s catcode as the read starts: the note's ` w/@ other`, and the at_letter save below.
    let at_cc = lookup_catcode('@');
    self.note_message = if self.notes {
      let source = if !self.source.is_empty() {
        &self.source
      } else {
        "Anonymous String"
      };
      let kind = if self.fordefinitions {
        "definitions"
      } else {
        "content"
      };
      // Perl Mouth.pm:94-96 says `w/@ other` for a reader that does not force `@`; a package's `\input` keeps the
      // catcodes (content.rs), so it also needs `@` not a letter as the read starts (other, or an escape; #1024).
      let at_note =
        if self.fordefinitions && !self.at_letter && !matches!(at_cc, Some(Catcode::LETTER)) {
          " w/@ other"
        } else {
          ""
        };
      Some(s!("Processing {}{} {}", kind, at_note, source))
    } else {
      None
    };
    // Perl Mouth.pm L97: ProgressSpinup($$self{note_message}) — emit
    // `(Processing definitions <source>...` when this mouth begins reading.
    // The matching ProgressSpindown (Mouth.pm L121) is in `finish()` below.
    if let Some(ref msg) = self.note_message {
      note_begin(msg);
    }
    // Perl Mouth.pm:98-100: at_letter saves/restores `@`'s catcode with a
    // LOCAL assignment (no scope argument), independently of fordefinitions.
    // It was global here (2121a02d09, "persist across scope frame pops"),
    // which erased the enclosing group's undo entry for `@`: a package that
    // `\input`s a file inside `\bgroup\catcode`\@0 … \egroup` (CoverPage.sty:
    // 60-70 reading a BibTeX-keyword file) then kept `@` as an escape after
    // the group, and every later `\CP@…`/`\define@key` split (coverpage
    // SimpleSample, ~20 errors; RUST-ONLY, Perl 0).
    // Guard: `perfect_kernel_batch56::at_letter_mouth_keeps_group_catcode_undo`.
    if self.at_letter {
      self.saved_at_cc = at_cc;
      assign_catcode('@', Catcode::LETTER, None);
    }
    // Perl: fordefinitions saves/restores INCLUDE_COMMENTS
    if self.fordefinitions {
      self.saved_include_comments = match lookup_value("INCLUDE_COMMENTS") {
        Some(Stored::Bool(x)) => Some(x),
        _ => None,
      };
      assign_value("INCLUDE_COMMENTS", false, Some(Scope::Local));
    }
  }
  /// Stop reading from this mouth: clear buffers and close file handle.
  /// Called by flush_mouth (\endinput) to prevent further reading.
  /// Does NOT restore catcodes — that's done by finish().
  pub fn stop_reading(&mut self) {
    self.buffer = VecDeque::new();
    self.raw_buffer = VecDeque::new();
    self.raw_bytes = Rc::from([]);
    self.chars = Vec::new();
    self.line_is_bytes = false;
    self.caret_bytes.clear();
    self.lineno = 0;
    self.colno = 0;
    self.nchars = 0;
    self.reader.take(); // close file handle
  }

  /// Fully finish this mouth: stop reading AND restore catcodes/state.
  /// Called by close_mouth when the mouth is popped from the stack.
  pub fn finish(&mut self) {
    self.stop_reading();
    // Perl Mouth.pm:117: at_letter restores `@`'s catcode locally (see
    // `initialize`).
    if self.at_letter {
      let cc = self.saved_at_cc.take().unwrap_or(Catcode::OTHER);
      assign_catcode('@', cc, None);
    }
    // Perl: fordefinitions restores INCLUDE_COMMENTS
    if let Some(sic) = self.saved_include_comments.take() {
      assign_value("INCLUDE_COMMENTS", sic, Some(Scope::Local))
    }
    if self.notes
      && let Some(ref msg) = self.note_message
    {
      note_end(msg);
    }
  }
  // Auxiliaries

  /// This is (hopefully) a platform independent way of splitting a string
  /// into "lines" ending with CRLF, CR or LF (DOS, Mac or Unix).
  /// Note that TeX considers newlines to be \r, ie CR, ie ^^M
  fn split_lines(lines: &str) -> VecDeque<String> {
    let mut lines: VecDeque<String> = LINEBREAK_REGEX.split(lines).map(str::to_owned).collect();
    if let Some(last_line) = lines.back()
      && last_line.is_empty()
    {
      lines.pop_back();
    }
    lines
  }

  /// Split raw bytes into lines without decoding, splitting on \r\n, \r, or \n: the lines' ranges in `bytes`.
  fn split_raw_lines(bytes: &[u8]) -> VecDeque<Range<usize>> {
    let mut lines = VecDeque::new();
    let mut start = 0;
    while let Some(length) = bytes[start..]
      .iter()
      .position(|&b| b == b'\r' || b == b'\n')
    {
      let end = start + length;
      lines.push_back(start..end);
      let crlf = bytes[end..].starts_with(b"\r\n");
      start = end + if crlf { 2 } else { 1 };
    }
    // Add remaining bytes (last line without trailing newline)
    if start < bytes.len() {
      lines.push_back(start..bytes.len());
    }
    lines
  }

  /// Decode a raw byte line using the current encoding setting.
  /// Matches Perl's per-line decode behavior. The flag says whether the line's
  /// characters are the Latin-1 image of its bytes (a byte encoding, or a line
  /// that is not UTF-8) rather than UTF-8-decoded characters.
  fn decode_bytes(raw_line: &[u8], location: impl FnOnce() -> String) -> (String, bool) {
    if let Some(ref encoding_sym) = get_input_encoding() {
      // Probe the encoding without allocating — this fires per input
      // line, so even a small heap alloc per call adds up on large
      // documents. Only resolve the symbol to an owned String when we
      // actually need it for the misdefined-encoding Info! message.
      // `bytes` is the pdfTeX byte mouth (KERNEL_CAPABILITIES K10): pdfTeX
      // reads a file byte by byte (tex.web §30-31 `buffer: array of
      // ASCII_code`, §341 `cur_chr:=buffer[loc]`) against a 256-entry
      // `\catcode` table, so a UTF-8 syllable is three char tokens whose codes
      // are its bytes — the model cjkutf8-josa.sty:176 (`\DeclareRobustCommand*
      // \^^ea[2]`, a control symbol over the lead byte) and dhucs.sty:44
      // (`\ifx 가가`, two different bytes) are built on. Byte→char over
      // U+0000..U+00FF is exactly the Latin-1 decode, and the catcode table's
      // U+0000..U+00FF entries ARE that 256-entry table (`\catcode"EA` and a
      // `^^ea` both address U+00EA). Enabled package-scoped by
      // `inputenc_sty::enable_pdftex_byte_mouth`, never globally.
      let is_latin1 = crate::common::arena::with(*encoding_sym, |s| {
        s.eq_ignore_ascii_case("iso-8859-1")
          || s.eq_ignore_ascii_case("latin1")
          || s.eq_ignore_ascii_case("latin-1")
          || s.eq_ignore_ascii_case("bytes")
      });
      let file_str = if is_latin1 {
        raw_line.iter().map(|&b| b as char).collect::<String>()
      } else {
        // Fast path for valid UTF-8 (overwhelming majority of TeX
        // source under `inputenc[utf8]`). `str::from_utf8` validates
        // the whole slice in a tight SIMD loop and returns a
        // borrow on success — no `Utf8Chunks::next` iteration
        // looking for invalid bytes. Fall back to `from_utf8_lossy`
        // only when validation fails.
        match str::from_utf8(raw_line) {
          Ok(s) => s.to_string(),
          Err(_) => String::from_utf8_lossy(raw_line).into_owned(),
        }
      };
      // Replace the U+FFFD inserted by lossy decode with space. For
      // valid-UTF-8 inputs (no FFFD), skip the replace+log scan
      // entirely. The original logic compared `replaced.len()` to
      // `file_str.len()` to detect FFFD presence indirectly; the
      // explicit `contains` is cheaper and lets us avoid the
      // unconditional `replace` walk on every input line.
      let has_fffd = file_str.contains('\u{FFFD}');
      let file_str = if has_fffd {
        let encoding_name = crate::common::arena::to_string(*encoding_sym);
        Info!(
          "misdefined",
          &encoding_name,
          s!("input isn't valid under encoding {}", &encoding_name),
          "",
          "",
          location()
        );
        file_str.replace('\u{FFFD}', " ")
      } else {
        file_str
      };
      (file_str, is_latin1)
    } else {
      // No encoding set — interpret as UTF-8, falling back to a Latin-1
      // passthrough for non-UTF-8 bytes. This happens after inputenc
      // disables PERL_INPUT_ENCODING and the remaining file lines contain
      // high bytes. (`decode_input_bytes` for one line.)
      //
      // The decode stays the Latin-1 passthrough (OXIDIZED_DESIGN_DIVERGENCES
      // #481: the bytes are kept as text, where Perl blanks them), but the
      // report is Perl's: with no `inputenc` declaring a non-UTF-8 encoding,
      // the file is read as UTF-8 and an undecodable line raises
      // `Info:misdefined` "input isn't valid under encoding utf-8"
      // (Core/Mouth/file.pm:72-77). An Info, as in Perl; pdflatex's own
      // "Invalid UTF-8 byte" Error (utf8.def:113) is not raised here.
      match str::from_utf8(raw_line) {
        Ok(s) => (s.to_string(), false),
        Err(_) => {
          let declared = lookup_string("lx@inputenc@encoding");
          if declared.is_empty() || declared.starts_with("utf8") {
            let encoding_name = lookup_string("PERL_INPUT_ENCODING");
            let encoding_name = if encoding_name.is_empty() {
              s!("utf-8")
            } else {
              encoding_name
            };
            Info!(
              "misdefined",
              &encoding_name,
              s!("input isn't valid under encoding {}", &encoding_name),
              "",
              "",
              location()
            );
          }
          (raw_line.iter().map(|&b| b as char).collect(), true)
        },
      }
    }
  }

  /// Original LaTeXML:
  /// This is (hopefully) a correct way to split a line into "chars",
  /// or what is probably more desired is "Grapheme clusters" (even "extended")
  /// These are unicode characters that include any following combining chars, accents & such.
  /// I am thinking that when we deal with unicode this may be the most correct way?
  /// If it's not the way XeTeX does it, perhaps, it must be that ALL combining chars
  /// have to be converted to the proper accent control sequences!
  fn get_next_line(&mut self) -> Option<String> {
    if self.buffer.is_empty() && !self.raw_buffer.is_empty() {
      // Decode the next raw byte line lazily using the current encoding.
      // This matches Perl's approach: each line is decoded with the encoding
      // that is active at the time the line is read, allowing inputenc to
      // change encoding mid-file.
      if let Some(raw_line) = self.raw_buffer.pop_front() {
        let (decoded, is_bytes) =
          Mouth::decode_bytes(&self.raw_bytes[raw_line], || self.get_location());
        self.buffered_line_is_bytes = is_bytes;
        self.buffer.push_back(decoded);
      }
    }
    if self.buffer.is_empty()
      && let Some(ref mut reader) = self.reader
    {
      // file mouth case — read all bytes, split into raw lines, decode lazily
      let mut file_bytes = Vec::new();
      let _num_bytes = match reader.read_to_end(&mut file_bytes) {
        Ok(count) => count,
        Err(e) => {
          let message = s!("BufReader::read_to_end returned an error: {:?}", e);
          Warn!("mouth", "io", message, "", "", self.get_location());
          0
        },
      };
      // remove the now exhausted reader
      self.reader.take();
      // Split raw bytes into lines without decoding (preserving raw bytes).
      // Each line is decoded lazily via decode_bytes() using the CURRENT encoding.
      self.raw_buffer = Mouth::split_raw_lines(&file_bytes);
      self.raw_bytes = Rc::from(file_bytes);
      // Decode the first line now
      if let Some(raw_line) = self.raw_buffer.pop_front() {
        let (decoded, is_bytes) =
          Mouth::decode_bytes(&self.raw_bytes[raw_line], || self.get_location());
        self.buffered_line_is_bytes = is_bytes;
        self.buffer.push_back(decoded);
      }
    }
    // A raw line is decoded into an empty `buffer` and popped here at once, so
    // the flag set by the decode belongs to this line.
    self.line_is_bytes = std::mem::take(&mut self.buffered_line_is_bytes);
    self.caret_bytes.clear();
    self.buffer.pop_front()
  }

  /// Make `text`, ended by `eol`, the current line.
  fn set_line(&mut self, text: &str, eol: Option<char>) {
    self.chars.clear();
    if text.is_ascii() {
      self.chars.extend(text.bytes().map(char::from));
    } else {
      self.chars.extend(text.chars());
    }
    self.chars.extend(eol);
    self.nchars = self.chars.len();
  }

  /// Get the next character & it's catcode from the current line of input, even ignored chars,
  /// handling TeX's "^^" encoding.
  /// Note that this is the only place where catcode lookup is done (well almost),
  /// and that it is somewhat `inlined'.
  #[inline]
  fn get_next_char(&mut self) -> Option<(char, Catcode)> {
    let ch = *self.chars.get(self.colno)?;
    self.colno += 1;
    let cc = self.catcode_of(ch);
    let is_caret = cc == Catcode::SUPER;
    if ch.is_ascii() && !is_caret {
      Some((ch, cc))
    } else {
      self.decode_char(ch, cc, is_caret)
    }
  }

  /// [`Self::get_next_char`]'s `ch`, just read with `cc`, where it may begin a `^^` code (`is_caret`) or be an input byte
  /// above 0x7F.
  #[inline(never)]
  fn decode_char(
    &mut self,
    mut ch: char,
    mut cc: Catcode,
    is_caret: bool,
  ) -> Option<(char, Catcode)> {
    // Possible convert ^^x
    // Perl: (cc == CC_SUPER) && (colno + 1 < nchars) && (ch == chars[colno])
    if is_caret && self.colno + 1 < self.nchars && Some(&ch) == self.chars.get(self.colno) {
      // XeTeX/LuaTeX extended caret notation, longest-match-first:
      // ^^^^^^hhhhhh (6 hex) and ^^^^hhhh (4 hex) produce one Unicode
      // scalar. This engine is Unicode-native (same precedent as
      // providing \Ucharcat despite pdfTeX lacking it), and packages
      // PROBE for a Unicode engine with exactly this notation —
      // newunicodechar.sty L52-56 `\edef\next{\@gobble^^^^0021}` takes
      // its broken 8-bit branch without it (9-doc corpus cluster,
      // witnesses eigo, verifica, tikz-trackschematic, uspace).
      let is_lowerhex_c = |c: char| -> bool { matches!(c, '0'..='9' | 'a'..='f') };
      for (extra_carets, ndigits) in [(4usize, 6usize), (2, 4)] {
        // self.colno-1 is the first ^; require extra ^s then ndigits hex.
        let carets_ok = (0..extra_carets).all(|k| self.chars.get(self.colno + 1 + k) == Some(&ch));
        let dig_start = self.colno + 1 + extra_carets;
        if carets_ok
          && dig_start + ndigits <= self.nchars
          && (0..ndigits).all(|k| {
            self
              .chars
              .get(dig_start + k)
              .is_some_and(|c| is_lowerhex_c(*c))
          })
        {
          let hex: String = (0..ndigits)
            .filter_map(|k| self.chars.get(dig_start + k))
            .collect();
          if let Some(newch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
            let removed = 2 + extra_carets + ndigits;
            self.splice(self.colno - 1..self.colno - 1 + removed, &[newch]);
            self.nchars -= removed - 1;
            let cc2 = self.catcode_of(newch);
            return Some((newch, cc2));
          }
        }
      }
      let c1_opt = self.chars.get(self.colno + 1);
      let c2_opt = self.chars.get(self.colno + 2);
      let mut two_hex = false;
      // ^^ followed by TWO LOWERCASE Hex digits???
      if let Some(c1) = c1_opt
        && let Some(c2) = c2_opt
      {
        // Perf: avoid per-char String alloc + regex match by using
        // direct ASCII class check. LOWERHEX_REGEX = ^[0-9a-f]$, i.e.
        // lowercase hex digits only.
        let is_lowerhex = |c: char| -> bool { matches!(c, '0'..='9' | 'a'..='f') };
        if (self.colno + 2 < self.nchars) && is_lowerhex(*c1) && is_lowerhex(*c2) {
          // TODO: Maybe Result type warranted here?
          let hex = u8::from_str_radix(&s!("{}{}", c1, c2), 16).unwrap();
          if let Some((decoded, removed)) = self.caret_utf8_sequence(ch, hex) {
            self.splice(self.colno - 1..self.colno - 1 + removed, &[decoded]);
            self.nchars -= removed - 1;
            return Some((decoded, self.catcode_of(decoded)));
          }
          ch = hex as char;
          self.splice(self.colno - 1..self.colno + 3, &[ch]);
          self.nchars -= 3;
          two_hex = true;
        }
      }
      if !two_hex {
        // OR ^^ followed by a SINGLE Control char type code???
        let c = self.chars[self.colno + 1];
        let cn = c as i16;

        ch = (cn + if cn >= 64 { -64 } else { 64 }) as u8 as char;
        self.splice(self.colno - 1..self.colno + 2, &[ch]);
        self.nchars -= 2;
      }
      cc = self.catcode_of(ch);
      self.caret_bytes.push(self.colno - 1);
    }
    // Only an input byte: a character of a byte-decoded line, or a `^^xx` /
    // `^^X` code (tex.web §355 — a byte even on a UTF-8 line).
    if self.reads_input_bytes
      && ('\u{80}'..='\u{FF}').contains(&ch)
      && (self.line_is_bytes || self.caret_bytes.contains(&(self.colno - 1)))
      && matches!(cc, Catcode::LETTER | Catcode::OTHER)
      && let Some(decoded) = eight_bit_input_char(ch)
    {
      return Some((decoded, cc));
    }
    // A C1 byte of a byte-decoded line under [utf8] is an invalid UTF-8 byte, its Latin-1 character as text (OD #481),
    // not the code point U+0080-U+009F that utf8.def makes an error (utf8_def.rs); one the document owns stays
    // active, as utf8.def:174-190 leaves the byte (2205.07691's `\catcode`…=13 \def…{\'e}`).
    if ('\u{80}'..='\u{9F}').contains(&ch)
      && self.line_is_bytes
      && cc == Catcode::ACTIVE
      && !lookup_bool("PDFTEX_BYTE_MOUTH")
      && lookup_string("lx@inputenc@encoding").starts_with("utf8")
      && !utf8_c1_byte_is_owned(ch)
    {
      return Some((ch, Catcode::OTHER));
    }
    Some((ch, cc))
  }

  /// A UTF-8 character written as caret bytes (`^^e2^^80^^93`, bibtex's en dash), read at the first `^^`: its
  /// character and the length of the run. pdfTeX reads bytes and utf8.def's lead byte gathers its continuation bytes
  /// (utf8.def:93-108); this mouth reads characters, so under utf8 input the run is gathered here. Under an 8-bit
  /// `inputenc` encoding, or the pdfTeX byte mouth (whose utf8.def does it), every `^^xx` stays its byte; so does an
  /// incomplete or invalid sequence (not quite pdfTeX's reading: OXIDIZED_DESIGN_DIVERGENCES #1176's residuals). Perl
  /// reads one character per byte (Core/Mouth.pm:164-175). Witness: 2605.14761 (bibtex's caret en dash).
  fn caret_utf8_sequence(&self, caret: char, lead: u8) -> Option<(char, usize)> {
    let continuations = match lead {
      0xC2..=0xDF => 1,
      0xE0..=0xEF => 2,
      0xF0..=0xF4 => 3,
      _ => return None,
    };
    let start = self.colno - 1;
    let removed = 4 * (continuations + 1);
    if start + removed > self.nchars {
      return None;
    }
    let mut bytes = vec![lead];
    for k in 1..=continuations {
      let at = start + 4 * k;
      let [c0, c1, h1, h2] = [0, 1, 2, 3].map(|i| self.chars[at + i]);
      let is_lowerhex = |c: char| matches!(c, '0'..='9' | 'a'..='f');
      if c0 != caret || c1 != caret || !is_lowerhex(h1) || !is_lowerhex(h2) {
        return None;
      }
      bytes.push(u8::from_str_radix(&s!("{}{}", h1, h2), 16).ok()?);
    }
    // utf8.def's octet readers (the format's, latex.ltx:22224, or inputenc's) are what a byte means; not plain TeX's.
    if lookup_bool("PDFTEX_BYTE_MOUTH") || lookup_meaning(&T_CS!("\\UTFviii@two@octets")).is_none()
    {
      return None;
    }
    // `INPUT_ENCODING` is the `inputenc` encoding in force; utf8.def leaves it unset (None), as without inputenc.
    if let Some(Stored::String(encoding)) = lookup_value("INPUT_ENCODING")
      && !crate::common::arena::with(encoding, |e| e.starts_with("utf8"))
    {
      return None;
    }
    let mut chars = str::from_utf8(&bytes).ok()?.chars();
    Some((chars.next()?, removed))
  }

  /// The catcode this mouth reads `ch` with: the State's, except that a
  /// [`Self::with_bib_data_literals`] mouth reads each of [`BIB_DATA_LITERALS`]
  /// as OTHER when — and only when — it carries a TeX meaning (any catcode but
  /// LETTER or OTHER), an [`Self::excerpt`] holds its own until the text assigns a different one, and a
  /// [`Self::with_own_characters`] mouth reads no character from U+0080 up with a TeX meaning.
  fn catcode_of(&self, ch: char) -> Catcode {
    let cc = lookup_catcode(ch).unwrap_or(Catcode::OTHER);
    match &self.own_catcodes {
      OwnCatcodes::None => cc,
      OwnCatcodes::BibData => {
        if BIB_DATA_LITERALS.contains(&ch) && !matches!(cc, Catcode::LETTER | Catcode::OTHER) {
          Catcode::OTHER
        } else {
          cc
        }
      },
      OwnCatcodes::Held(held) => held
        .iter()
        .find(|&&(c, standing, _)| c == ch && standing == cc)
        .map_or(cc, |&(.., own)| own),
      OwnCatcodes::Characters if ch.is_ascii() || cc == Catcode::LETTER => cc,
      OwnCatcodes::Characters => Catcode::OTHER,
    }
  }

  /// How far this mouth has read: its line, its column, the characters of the line still to read, and the lines still
  /// buffered. Only compared with an earlier reading of the same mouth (`gullet::input_unread_since`): it changes
  /// whenever a character or a line is read.
  pub fn read_position(&self) -> (usize, usize, usize, usize) {
    (
      self.lineno,
      self.colno,
      self.chars.len(),
      self.buffer.len() + self.raw_buffer.len(),
    )
  }

  /// Checks if there is more input to process.
  ///
  /// Note: we need mutability, as we may refill the internal BufReader
  /// when performing the check.
  pub fn has_more_input(&mut self) -> bool {
    if !self.is_eol() || !self.buffer.is_empty() || !self.raw_buffer.is_empty() {
      return true;
    }
    // Peek the underlying reader if present. A fill_buf I/O error is treated
    // as end-of-input (return false) rather than panicking — the caller will
    // naturally stop requesting tokens and the Mouth will be closed out.
    match self.reader.as_mut() {
      Some(r) => r.fill_buf().map(|buf| !buf.is_empty()).unwrap_or(false),
      None => false,
    }
  }

  /// Read the next token, or undef if exhausted.
  /// Note that this also returns COMMENT tokens containing source comments,
  /// and also locator comments (file, line# info).
  /// LaTeXML::Core::Gullet intercepts them and passes them on at appropriate times.
  pub fn read_token(&mut self) -> Option<Token> {
    loop {
      // Iterate till we find a token, or run out. (use return)
      // ===== Get next line, if we need to.
      if self.colno >= self.nchars {
        self.lineno += 1;
        self.colno = 0;
        let line_opt = self.get_next_line();
        // For \read, we have to return something for EOL, and handle implicit final newline
        let read_mode = lookup_int_sym(crate::pin!("PRESERVE_NEWLINES")) > 1;
        let eolch = self.endline_char();
        if line_opt.is_none() {
          // Exhausted the input.
          let ends_read = read_mode && !self.at_eof && !self.source.is_empty();
          let eoftoken = if let Some(ch) = eolch.filter(|_| ends_read) {
            // The synthetic final line is empty + `\endlinechar`, read in
            // state N like any other line (tex.web §345-349): an EOL char
            // is `\par`, a SPACE or IGNORE char is dropped (§349 "goto
            // switch" — it can never become a token), anything else is a
            // char token. Perl Mouth.pm:303-307 emits the IGNORE char and
            // it reaches the Stomach as `misdefined` (KNOWN_PERL_ERRORS
            // #125); witness liftarm (pgfmanual `codeexample` sets
            // `\catcode`\^^M=9` around `\scantokens`, and animate.sty's
            // `\@anim@buildtmln` `\read`s the timeline to EOF inside it —
            // 501 errors capped).
            match lookup_catcode(ch).unwrap_or(Catcode::OTHER) {
              Catcode::EOL => Some(T_CS!("\\par")),
              Catcode::SPACE | Catcode::IGNORE => None,
              cc => Some(CharToken!(ch, cc)),
            }
          } else {
            None
          };
          self.at_eof = true;
          self.chars = Vec::new();
          self.nchars = 0;
          return eoftoken;
        }
        // Remove trailing spaces from external sources
        let line = line_opt.unwrap();
        let line = if self.source.is_empty() {
          line.as_str()
        } else {
          line.trim_end_matches(' ')
        };
        // Then append the appropriate \endlinechar, or "\r";
        self.set_line(line, eolch);
        // In state N, skip leading spaces & ignored, possibly decoding (trailing space removed
        // above)
        let mut peeked = false;
        while let Some((_ch, cc)) = self.get_next_char() {
          match cc {
            Catcode::SPACE | Catcode::IGNORE => {},
            Catcode::EOL => {
              // Eolch already? empty line!
              self.colno = self.nchars; // ignore rest of line.
              return Some(T_CS!("\\par"));
            },
            _ => {
              peeked = true;
              break;
            },
          }
        }
        // A line of only blanks and no catcode-5 `\endlinechar` yields no token (tex.web §347):
        // Perl Mouth.pm:320-331 backs up over its last tab or space-catcode `\endlinechar` and
        // reads a space (KNOWN_PERL_ERRORS #1387; pgfplots tables, 2012.13078).
        if peeked {
          // Back up over peeked char
          self.colno -= 1;
        } else if read_mode {
          // `\read` still ends this line.
          return Some(T_MARKER!("EOL"));
        }
        // Sneak a comment out, every so often.
        if self.lineno.is_multiple_of(READLINE_PROGRESS_QUANTUM) && lookup_bool("INCLUDE_COMMENTS")
        {
          // Perl T_COMMENT prepends '%' (Token.pm L81)
          return Some(T_COMMENT!(s!(
            "%**** {} Line {} ****",
            &self.shortsource,
            &self.lineno.to_string()
          )));
        }
      }
      // In state::S, skip spaces — and ignored characters, which leave the state as it is (tex.web §344
      // `any_state_plus(ignore)`): under `\ExplSyntaxOn` the (ignored) space of `\foo ~` kept TeX skipping, so the
      // `~` (a spacer) is skipped too, where stopping at the ignored character made it a space token
      // (`\str_if_eq:nnTF { \foo ~ } { \foo }` false). Perl Mouth.pm skips CC_SPACE only (KNOWN_PERL_ERRORS #1177).
      if self.skipping_spaces {
        let mut cc = None;
        // This is very awkward as a loop,
        //  but I had to port the Perl logic without going crazy...
        // tokenizer/verb.tex depends on it.
        while let Some((_, ncc)) = self.get_next_char() {
          cc = Some(ncc);
          if !matches!(ncc, Catcode::SPACE | Catcode::IGNORE) {
            break;
          }
        }
        if self.colno <= self.nchars
          && cc.is_some()
          && !matches!(cc, Some(Catcode::SPACE | Catcode::IGNORE))
        {
          self.colno -= 1;
        }
        if cc == Some(Catcode::EOL) {
          // If we've got an EOL
          self.get_next_char();
          if self.colno < self.nchars {
            self.colno -= 1;
          }
        }
        self.skipping_spaces = false;
      }
      // ==== Extract next token from line.
      // §1 (docs/performance/SOURCE_PROVENANCE.md): record the token's source start now —
      // after all inter-token skips (line fetch, leading / skipping spaces) and
      // before `get_next_char` advances past its first char. `colno` is 0-indexed
      // here; the +1 to 1-indexed columns happens in `get_locator`.
      self.last_token_start = (self.lineno, self.colno);
      if let Some((ch, cc)) = self.get_next_char() {
        #[cfg(not(feature = "token-locators"))]
        if let Some(token) = Mouth::dispatch_char(self, ch, cc) {
          return Some(token);
        } // Else, repeat till we get something or run out.
        // token-locators: stamp the token with an origin handle into the side
        // arena, using `last_token_start` (the token's first char — captured
        // above, before `dispatch_char` reads the rest, e.g. a CS name). This is
        // what survives expansion to digestion (Experiments 1–3 showed the mouth
        // position at digest time cannot recover it). See SOURCE_PROVENANCE §3.1.1.
        #[cfg(feature = "token-locators")]
        if let Some(mut token) = Mouth::dispatch_char(self, ch, cc) {
          let (line, col0) = self.last_token_start;
          token.loc = push_token_origin(self.source_sym, line as u32, (col0 + 1) as u32);
          return Some(token);
        } // Else, repeat till we get something or run out.
      }
    }
  }

  //**********************************************************************
  /// Read all tokens until a token equal to $until (if given), or until exhausted.
  /// Returns an empty Tokens list, if there is no input
  pub fn read_tokens(&mut self) -> Tokens {
    // Pre-size to skip the early doubling reallocations of the per-token push
    // loop below (a `grow_one` site in the allocation profile); 16 covers a
    // typical line/group in one allocation.
    let mut tokens = Vec::with_capacity(16);
    while let Some(token) = self.read_token() {
      tokens.push(token);
    }
    while let Some(Token { code: Catcode::SPACE, .. }) = tokens.last() {
      // Remove trailing space
      tokens.pop();
    }
    Tokens::new(tokens)
  }

  //**********************************************************************
  // Read a raw lines; there are so many variants of how it should end,
  // that the Mouth API is left as simple as possible.
  // Alas: $noread true means NOT to read a new line, but only return
  // the remainder of the current line, if any. This is useful when combining
  // with previously peeked tokens from the Gullet.
  /// The WHOLE current line as raw text, from column 0 — including the part
  /// already tokenized — and consume the rest of it. `None` when no line is
  /// loaded. Used by the listings raw-line reader when an optional-argument
  /// probe has already tokenized the body's first token (OXIDIZED_DESIGN #162).
  pub fn read_raw_line_from_start(&mut self) -> Option<String> {
    if self.nchars == 0 && self.colno == 0 {
      return None;
    }
    let mut line: String = self.chars.iter().collect();
    if line.ends_with('\r') {
      line.pop();
    }
    self.colno = self.nchars;
    Some(line)
  }

  /// The WHOLE current line as raw text, from column 0, left in place ([`Self::read_raw_line_from_start`] without
  /// consuming it). `None` when no line is loaded.
  pub fn current_raw_line(&self) -> Option<String> {
    if self.nchars == 0 && self.colno == 0 {
      return None;
    }
    let mut line: String = self.chars.iter().collect();
    if line.ends_with('\r') {
      line.pop();
    }
    Some(line)
  }

  /// [`read_raw_line`](Self::read_raw_line) with the line's input bytes turned
  /// into the characters the declared input encoding makes of them
  /// (`eight_bit_input_char`, as the tokenizer does for a byte line). For a
  /// consumer that parses raw lines itself: a `.bib`, whose bytes real `bibtex`
  /// copies into the `.bbl` for the document's inputenc to decode. A cp1251
  /// `.bib` under `\usepackage[cp1251]{inputenc}` read `Ò. Ñ. Ãåéäåìàí` for
  /// "Т. С. Гейдеман" (shipunov/rusnat-ex1-ru, sweep #121).
  pub fn read_raw_line_decoded(&mut self, noread: bool) -> Option<String> {
    let line = self.read_raw_line(noread)?;
    Some(self.decode_eight_bit(line))
  }

  /// `text` with its upper-half bytes (read as U+0080..U+00FF) turned into
  /// the characters the declared input encoding makes of them, when this
  /// mouth reads a byte line; unchanged otherwise.
  pub fn decode_eight_bit(&self, text: String) -> String {
    if !self.line_is_bytes {
      return text;
    }
    text
      .chars()
      .map(|c| {
        if ('\u{80}'..='\u{ff}').contains(&c) {
          eight_bit_input_char(c).unwrap_or(c)
        } else {
          c
        }
      })
      .collect()
  }

  /// Make `rest` — the end of the line a raw read just took — the current line again, with the `\endlinechar` a
  /// line is read with ([`Self::read_token`]), so tokens and raw lines are read from it before the next line. Its
  /// columns count from the start of `rest` (the line number is the line's).
  pub fn restore_line_rest(&mut self, rest: &str) {
    let eol = self.endline_char();
    self.set_line(rest, eol);
    self.colno = 0;
    self.caret_bytes.clear();
  }

  /// The source text this mouth will read next — the rest of the current line, then up to `max_lines` lines after it,
  /// joined by `\n`, at most `max_chars` characters in all — without reading it: nothing is consumed, tokenized or
  /// decoded in place. A look-ahead for a decision about what follows (stomach.rs `formula_continues_past_par`,
  /// OXIDIZED_DESIGN #553); `max_chars` keeps its cost bounded on a source whose current line is the whole document.
  /// Lines not yet decoded are read as UTF-8, lossily; their structure (`$`, `\int`, `_`) is all a look-ahead needs.
  /// A current line read to its end contributes nothing: its end-of-line character is read already, and an empty line
  /// in its place would tokenize as one more (a `\par`, or under `\obeylines` an active `^^M`; hep-ph9809328). So does
  /// one with only its end left (`\matrix` at a line's end, the `{` on the next): a space at most, no blank line.
  pub fn peek_text(&self, max_lines: usize, max_chars: usize) -> String {
    // Whether a line is begun in `text` that the next must be joined to.
    let mut joined = self.colno < self.nchars;
    let mut text = String::new();
    let mut room = max_chars;
    for ch in self.chars.iter().skip(self.colno).take(max_chars) {
      text.push(*ch);
      room -= 1;
    }
    if room == 0 {
      return text;
    }
    if let Some(eol) = self.endline_char()
      && text.ends_with(eol)
    {
      text.pop();
    }
    if self.colno > 0 && text.trim_start_matches(' ').is_empty() {
      text.clear();
      joined = false;
    }
    let decoded = self
      .buffer
      .iter()
      .map(|line| std::borrow::Cow::Borrowed(line.as_str()));
    let raw = self
      .raw_buffer
      .iter()
      .map(|line| String::from_utf8_lossy(&self.raw_bytes[line.clone()]));
    for line in decoded.chain(raw).take(max_lines) {
      if room == 0 {
        break;
      }
      if joined {
        text.push('\n');
      }
      joined = true;
      let mut count = 0;
      text.extend(line.chars().take(room).inspect(|_| count += 1));
      room = room.saturating_sub(count + 1);
    }
    text
  }

  pub fn read_raw_line(&mut self, noread: bool) -> Option<String> {
    let mut line = String::new();
    if self.colno < self.nchars {
      line = self.chars.iter().skip(self.colno).collect();
      // Strip the final carriage return, if it has been added back (Perl: s/\r$//s)
      if line.ends_with('\r') {
        line.pop();
      }
      self.colno = self.nchars;
    } else if !noread {
      match self.get_next_line() {
        None => {
          // We've exhausted this mouth
          self.at_eof = true;
          self.chars = Vec::new();
          self.nchars = 0;
          self.colno = 0;
          return None;
        },
        Some(next_line) => {
          // Strip trailing spaces (Perl: s/ *$//s)
          line = next_line.trim_end_matches(' ').to_string();
          self.lineno += 1;
          self.set_line(&line, None);
          self.colno = self.nchars;
        },
      }
    }
    Some(line)
  }

  fn dispatch_char(&mut self, ch: char, cc: Catcode) -> Option<Token> {
    // Possibly want to think about caching (common) letters, etc to keep from
    // creating tokens like crazy... or making them more compact... or ???
    use crate::token::Catcode::*;
    match cc {
      ESCAPE => self.handle_escape(), // T_ESCAPE
      BEGIN => {
        if ch == '{' {
          Some(T_BEGIN!())
        } else {
          Some(CharToken!(ch, BEGIN))
        }
      },
      END => {
        if ch == '}' {
          Some(T_END!())
        } else {
          Some(CharToken!(ch, END))
        }
      },
      MATH => {
        if ch == '$' {
          Some(T_MATH!())
        } else {
          Some(CharToken!(ch, MATH))
        }
      },
      ALIGN => {
        if ch == '&' {
          Some(T_ALIGN!())
        } else {
          Some(CharToken!(ch, ALIGN))
        }
      },
      EOL => Some(self.handle_end_of_line()),
      PARAM => {
        if ch == '#' {
          Some(T_PARAM!())
        } else {
          Some(CharToken!(ch, PARAM))
        }
      }, // T_PARAM
      SUPER => {
        if ch == '^' {
          Some(T_SUPER!())
        } else {
          Some(CharToken!(ch, SUPER))
        }
      }, // T_SUPER
      SUB => {
        if ch == '_' {
          Some(T_SUB!())
        } else {
          Some(CharToken!(ch, SUB))
        }
      }, // T_SUB
      SPACE => self.handle_space(),
      LETTER => Some(CharToken!(ch, LETTER)),
      OTHER => Some(CharToken!(ch, OTHER)),
      ACTIVE => Some(T_ACTIVE!(ch)),
      COMMENT => self.handle_comment(),
      INVALID => Some(CharToken!(ch, OTHER)), // T_INVALID (we could get unicode!)
      _ => None,                              // IGNORE, others
    }
  }

  fn handle_end_of_line(&mut self) -> Token {
    self.colno = self.nchars; // Ignore any remaining characters after EOL
    if lookup_int_sym(crate::pin!("PRESERVE_NEWLINES")) != 0 {
      Token!("\n", Catcode::SPACE)
    } else {
      T_SPACE!()
    }
  }

  fn handle_space(&mut self) -> Option<Token> {
    // Skip any following spaces!
    while let Some((_ch, cc)) = self.get_next_char() {
      if (cc != Catcode::SPACE) && (cc != Catcode::EOL) {
        // backup at nonspace/eol
        if self.colno <= self.nchars {
          self.colno -= 1;
        }
        break;
      }
    }
    Some(T_SPACE!())
  }

  fn handle_comment(&mut self) -> Option<Token> {
    let n = self.colno;
    self.colno = self.nchars;
    // the comment's text is spelled only when comments are kept (`--nocomments`, cortex's default, drops them)
    if lookup_bool_sym(crate::pin!("INCLUDE_COMMENTS")) {
      let comment: String = self.chars.iter().skip(n).take(self.nchars - n).collect();
      let trimmed_comment = comment.trim();
      if !trimmed_comment.is_empty() {
        // Perl T_COMMENT prepends '%' to the comment text (Token.pm L81)
        return Some(T_COMMENT!(s!("%{}", trimmed_comment)));
      }
    }
    if lookup_int_sym(crate::pin!("PRESERVE_NEWLINES")) > 1 {
      Some(T_MARKER!("EOL")) // Required EOL during \read
    } else {
      None
    }
  }

  //**********************************************************************
  // See The TeXBook, Chapter 8, The Characters You Type, pp.46--47.
  //**********************************************************************

  /// Read control sequence
  fn handle_escape(&mut self) -> Option<Token> {
    // NOTE: We're using control sequences WITH the \ prepended!!!
    let mut cs = std::mem::take(&mut self.cs_name);
    cs.clear();
    cs.push('\\');
    // An escape that ends its line, which no `\endlinechar` ends, is `\csname\endcsname` (tex.web §354; Mouth.pm:215).
    if let Some((ch, cc)) = self.get_next_char() {
      // Knuth, p.46 says that Newlines are converted to spaces,
      // Bit I believe that he does NOT mean within control sequences
      cs.push(ch);
      if cc == Catcode::LETTER {
        // For letter, read more letters for csname.
        while let Some((nch, ncc)) = self.get_next_char() {
          if ncc != Catcode::LETTER {
            self.colno -= 1;
            break;
          }
          cs.push(nch);
        }
        // We WILL skip spaces, but not till next token is read (in case catcode changes!!!!)
        self.skipping_spaces = true;
      }
    } else if self.cut_from_a_line {
      cs.push(' ');
    }
    let token = T_CS!(&cs);
    self.cs_name = cs;
    Some(token)
  }

  fn splice<R>(&mut self, range: R, with: &[char])
  where R: RangeBounds<usize> {
    drop(self.chars.splice(range, with.iter().copied()));
  }

  /// Checks if Mouth read is at the end of a line.
  ///
  /// Careful:
  /// used BOTH for flushing input for `\endinput`
  /// and for detecting line end for `\read`
  /// tex.web §485-486: a `\read` consumes the WHOLE physical line
  /// (`input_ln`); the catcode regime only decides which tokens the line
  /// yields. Called by `\read` after its token loop so a residual
  /// `\endlinechar` character left behind under one regime (an IGNORE-catcode
  /// space under `\ExplSyntaxOn`) is never re-read as a spurious empty line by
  /// a later `\read` under another (l3prefixes: header `\ior_get` in the
  /// preamble, `\ior_map_inline` in the body → an empty first row →
  /// `Until:,` runaway).
  pub fn finish_physical_line(&mut self) { self.colno = self.nchars; }

  pub fn is_eol(&mut self) -> bool {
    let savecolno = self.colno;
    // We have to peek past any ignored tokens & also spaces, if skipping
    let mut cc = None;
    while let Some((_, ncc)) = self.get_next_char() {
      if ncc != Catcode::IGNORE && (!self.skipping_spaces || ncc != Catcode::SPACE) {
        cc = Some(ncc);
        break;
      }
    }
    if self.colno <= self.nchars && cc.is_some() {
      // Back-up if too far.
      self.colno -= 1;
    }
    // If skipping spaces (really, reading for input (\endinput) ?), jump to end of EOL or comments
    if self.skipping_spaces && (cc == Some(Catcode::EOL) || cc == Some(Catcode::COMMENT)) {
      // If we've got an EOL | COMMENT
      self.colno = self.nchars
    }
    let eol = self.colno >= self.nchars;
    self.colno = savecolno;
    eol
  }

  pub fn at_eof(&self) -> bool { self.at_eof }

  /// The number of the line the Mouth is reading (1-based once the first line is fetched).
  pub fn line_number(&self) -> usize { self.lineno }

  /// Where the most recently begun token starts: (line, 0-based column).
  pub fn last_token_start(&self) -> (usize, usize) { self.last_token_start }

  /// §1 accurate-start locator (docs/performance/SOURCE_PROVENANCE.md): `from` = the captured
  /// start of the most recently *begun* token (`last_token_start`), `to` = the
  /// mouth's current position. Unlike `get_locator`, whose `from` is the
  /// eating-disorder heuristic (line start vs current col), this `from` is exact
  /// for the token currently being processed — the basis for accurate
  /// construct-start ranges under `--source-map`. `lineno` is already 1-indexed
  /// (it counts from 1 after the first line fetch); `colno` is 0-indexed, +1 to
  /// 1-indexed columns, matching `get_locator`.
  pub fn get_locator_from_start(&self) -> Locator {
    let (from_line, from_col0) = self.last_token_start;
    Locator::from_sym(
      self.source_sym,
      from_line as u32,
      (from_col0 + 1) as u32,
      self.lineno as u32,
      (self.colno + 1) as u32,
    )
  }

  pub fn get_location(&self) -> String {
    let loc = self.get_locator().unwrap_or_default();
    s!("at {}", loc)
  }
}

/// Tokenize a string under the **standard** catcode table — Perl
/// `Package.pm:Tokenize` L1019-1023.
///
/// "Standard" is the document-level table: `@` is an ordinary letter-less
/// character, so this is how user-facing text should be read. The current
/// state's catcodes are deliberately NOT consulted; the table is swapped in for
/// the duration and restored afterwards, exactly as Perl's `local $STATE =
/// $STD_CATTABLE` does, so a document that has been playing with catcodes
/// cannot change what a binding's own string means.
///
/// See [`tokenize_internal`] for the `.sty`-style table that treats `@` as a
/// letter.
///
/// The argument is an `impl Into<`[`TeXString`]`>`, not a `&str`: a string
/// literal converts implicitly, but a `String` — the shape a control-word-welding
/// `Tokens::to_string()` arrives in — must declare itself via
/// [`Tokens::untex_string`] or [`TeXString::assembled`]. See the [`TeXString`]
/// docs for why.
pub fn tokenize(text: impl Into<TeXString>) -> Tokens {
  let text = text.into();
  // special case! empty input is empty Tokens
  if text.is_empty() {
    return NO_TOKENS;
  }
  use_std_state();
  let result = Mouth::new(text.as_str(), None).unwrap().read_tokens();
  use_main_state();
  result
}
/// The characters a [`Mouth::with_bib_data_literals`] mouth reads as data: `% & #`, which BibTeX's lexer hands back as
/// ordinary characters (OXIDIZED_DESIGN #74), and `@`, which the entry scaffold's handler names
/// (`\csname bib@field@…\endcsname`) carry. A document's active `@` (1810.11524's amsrefs list reads `@book{…}`
/// records through it) re-entered `\bib` from inside the scaffold without end; Perl, reading the scaffold under the
/// live catcodes (BibTeX.pool.ltxml:166), errs 24 times.
pub const BIB_DATA_LITERALS: [char; 4] = ['%', '&', '#', '@'];

/// Tokenize a string under the standard catcode table, reading `% & #` as
/// ordinary characters rather than comment, alignment tab and parameter.
///
/// For text that came out of the BibTeX lexer, which has none of those
/// constructs, so all three are data — treatment 1 of `OXIDIZED_DESIGN #74`,
/// see [`Mouth::with_bib_data_literals`] (including why `_` is not in the set).
/// Plain [`tokenize`] would let a `%` comment out the rest of the string, which
/// for a `.bib` field means losing its closing brace and leaving whatever it
/// opened unclosed, and would make the `&` in "Taylor & Francis" a stray
/// alignment tab.
///
/// This exists because the handlers that re-read a raw field — `\bib@@title`
/// recasing, name splitting, date/pages assembly — build their tokens from the
/// stored string and never pass through the per-entry mouth.
///
/// Takes an `impl Into<`[`TeXString`]`>` for the same reason as [`tokenize`] —
/// and it is the sink that most needs it: the bibliography is where the
/// control-word weld has surfaced three times (PR #399, PR #400, issue 410).
pub fn tokenize_bib_literal(text: impl Into<TeXString>) -> Tokens {
  let text = text.into();
  // special case! empty input is empty Tokens
  if text.is_empty() {
    return NO_TOKENS;
  }
  use_std_state();
  let result = Mouth::new(text.as_str(), None)
    .unwrap()
    .with_bib_data_literals()
    .read_tokens();
  use_main_state();
  result
}

/// Tokenize a string under the **style-file** catcode table — Perl
/// `Package.pm:TokenizeInternal` L1026-1030.
///
/// Same swap-and-restore discipline as [`tokenize`], but with `@` a letter, so
/// internal control sequences (`\@ifnextchar`, `\@currentlabel`, …) tokenize as
/// single names. This is the right choice for a macro body a binding writes
/// itself, and the wrong one for text that came from the document: that is [`reread_at_letter`]'s.
///
/// Takes an `impl Into<`[`TeXString`]`>` for the same reason as [`tokenize`].
pub fn tokenize_internal(text: impl Into<TeXString>) -> Tokens {
  tokenize_style(&kernel_tests(text.into().as_str()))
}

/// Tokens of the document written out as text (a macro's body, an argument) and read again with `@` a letter, as TeX
/// reads them: [`tokenize_internal`] without LaTeXML's own `\lx@ifundefined` for `\@ifundefined` ([`kernel_tests`]).
pub fn reread_at_letter(text: impl Into<TeXString>) -> Tokens {
  tokenize_style(text.into().as_str())
}

/// [`reread_at_letter`] as etoolbox rescans, by a `\scantokens` under `\endlinechar` -1 (etoolbox.sty:1219-1234,
/// 1373-1379): the lines are cut at `newline` ([`Mouth::pseudo_file`]) and nothing ends them.
pub fn rescan_at_letter(text: impl Into<TeXString>, newline: Option<char>) -> Tokens {
  use_sty_state();
  let mut mouth = Mouth::pseudo_file(text.into().as_str(), newline).unwrap();
  mouth.line_ends = LineEnds::Never;
  let result = mouth.read_tokens();
  use_main_state();
  result
}

/// `text` read under the style-file catcode table.
fn tokenize_style(text: &str) -> Tokens {
  // special case! empty input is empty Tokens
  if text.is_empty() {
    return NO_TOKENS;
  }
  use_sty_state();
  let result = Mouth::new(text, None).unwrap().read_tokens();
  use_main_state();
  result
}

/// LaTeXML's own code (`text`: a binding's, the pool's) asks what LaTeXML defines, `\lx@ifundefined`, also from a macro
/// body the document runs later; `\@ifundefined` answers a file's or the document's code as TeX does.
pub fn kernel_tests(text: &str) -> std::borrow::Cow<'_, str> {
  if text.contains("\\@ifundefined") {
    std::borrow::Cow::Owned(text.replace("\\@ifundefined", "\\lx@ifundefined"))
  } else {
    std::borrow::Cow::Borrowed(text)
  }
}

/// The character `\newlinechar` names (tex.web §244: none when it is outside 0..255).
pub fn newline_char() -> Option<char> {
  let code = lookup_definition(&T_CS!("\\newlinechar"))
    .ok()
    .flatten()?
    .value_of(Vec::new())?
    .value_of();
  u8::try_from(code).ok().map(char::from)
}

/// The character `\endlinechar` ends each input line with (tex.web §362: none when it is outside 0..255).
pub fn endline_char() -> Option<char> {
  match lookup_definition(&T_CS!("\\endlinechar")).unwrap() {
    Some(defn) => {
      if defn.is_register()
        && let Some(eol) = defn.value_of(Vec::new())
      {
        let eol = eol.value_of() as i16;
        if eol > 0 && eol <= 255 {
          return Some((eol as u8) as char);
        }
      }
      None
    },
    _ => Some('\r'),
  }
}

#[cfg(test)]
mod newline_tests {
  use super::*;

  /// CRLF-input regression guard (WINDOWS_COMPATIBILITY_PLAN risk #5): a
  /// document saved with Windows line endings must tokenize identically to
  /// its LF twin — split_raw_lines implements TeX's universal end-of-line
  /// (\r\n, \r, and \n all terminate a line, and the terminator itself
  /// never reaches the catcode machinery).
  #[test]
  fn split_raw_lines_universal_newlines() {
    let lines = |bytes: &[u8]| -> Vec<Vec<u8>> {
      Mouth::split_raw_lines(bytes)
        .into_iter()
        .map(|range| bytes[range].to_vec())
        .collect()
    };
    let lf = lines(b"a\nb\nc");
    let crlf = lines(b"a\r\nb\r\nc");
    let cr = lines(b"a\rb\rc");
    assert_eq!(lf, crlf, "CRLF must split identically to LF");
    assert_eq!(lf, cr, "bare CR must split identically to LF");
    assert_eq!(lf.len(), 3);
    assert_eq!(lf[0], b"a");
    // A lone \r inside the terminator pair is consumed, not leaked into
    // the following line.
    assert!(
      crlf.iter().all(|line| !line.contains(&b'\r')),
      "no line may retain a raw CR byte"
    );
  }
}
