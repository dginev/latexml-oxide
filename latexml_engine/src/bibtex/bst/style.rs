//! A bibliography style: the commands of a `.bst`, read once and compiled (bibtex.web §146-217).

use std::rc::Rc;

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{limits::Limits, string::BstStr};

/// The functions every style has (bibtex.web §334).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
  Equals,
  Greater,
  Less,
  Plus,
  Minus,
  Concatenate,
  Gets,
  AddPeriod,
  CallType,
  ChangeCase,
  ChrToInt,
  Cite,
  Duplicate,
  Empty,
  FormatName,
  If,
  IntToChr,
  IntToStr,
  Missing,
  Newline,
  NumNames,
  Pop,
  Preamble,
  Purify,
  Quote,
  Skip,
  Stack,
  Substring,
  Swap,
  TextLength,
  TextPrefix,
  Top,
  Type,
  Warning,
  While,
  Width,
  Write,
}

#[rustfmt::skip]
const BUILTINS: [(&str, Builtin); 37] = [
  ("=", Builtin::Equals), (">", Builtin::Greater), ("<", Builtin::Less), ("+", Builtin::Plus), ("-", Builtin::Minus),
  ("*", Builtin::Concatenate), (":=", Builtin::Gets), ("add.period$", Builtin::AddPeriod),
  ("call.type$", Builtin::CallType), ("change.case$", Builtin::ChangeCase), ("chr.to.int$", Builtin::ChrToInt),
  ("cite$", Builtin::Cite), ("duplicate$", Builtin::Duplicate), ("empty$", Builtin::Empty),
  ("format.name$", Builtin::FormatName), ("if$", Builtin::If), ("int.to.chr$", Builtin::IntToChr),
  ("int.to.str$", Builtin::IntToStr), ("missing$", Builtin::Missing), ("newline$", Builtin::Newline),
  ("num.names$", Builtin::NumNames), ("pop$", Builtin::Pop), ("preamble$", Builtin::Preamble),
  ("purify$", Builtin::Purify), ("quote$", Builtin::Quote), ("skip$", Builtin::Skip), ("stack$", Builtin::Stack),
  ("substring$", Builtin::Substring), ("swap$", Builtin::Swap), ("text.length$", Builtin::TextLength),
  ("text.prefix$", Builtin::TextPrefix), ("top$", Builtin::Top), ("type$", Builtin::Type),
  ("warning$", Builtin::Warning), ("while$", Builtin::While), ("width$", Builtin::Width), ("write$", Builtin::Write),
];

/// One token of a function's body, its name resolved: BibTeX knows a function from its definition on.
#[derive(Debug, Clone)]
pub enum Op {
  Int(i32),
  Text(Rc<BstStr>),
  /// `{ … }`
  Block(Rc<[Op]>),
  /// `'name`
  Quote(Rc<Op>),
  Builtin(Builtin),
  Function(Rc<[Op]>),
  Field(u32),
  EntryInt(u32),
  EntryText(u32),
  GlobalInt(u32),
  GlobalText(u32),
}

#[derive(Debug, Clone)]
pub enum Command {
  Read,
  Execute(Op),
  Iterate(Op),
  Reverse(Op),
  Sort,
}

#[derive(Debug, Default)]
pub struct Style {
  pub commands:     Vec<Command>,
  /// `ENTRY`'s first list, after `crossref`, which every style has: `Op::Field` counts in it.
  pub fields:       Vec<String>,
  pub entry_ints:   u32,
  /// How many string entry variables; the first is `sort.key$`.
  pub entry_texts:  u32,
  pub global_ints:  Vec<i32>,
  pub global_texts: u32,
  /// Every function the style defines, by name: what `call.type$` runs.
  pub functions:    HashMap<String, Rc<[Op]>>,
  /// The style's `MACRO`s.
  pub macros:       HashMap<String, Vec<u8>>,
  /// The file's bytes; past [`Limits::SOURCE`] it was not read.
  pub length:       usize,
}

/// `entry.max$` and `global.max$` as TeX Live sets them (texmf.cnf `ent_str_size`, `glob_str_size`); bibtex.web's 100
/// and 1000 are older.
pub const ENTRY_MAX: i32 = 500;
pub const GLOBAL_MAX: i32 = 200_000;

pub const CROSSREF: u32 = 0;
pub const SORT_KEY: u32 = 0;

impl Style {
  /// The style a `.bst` holds. As in BibTeX a command in error is left at the next blank line, and an unknown name in a
  /// function is skipped.
  pub fn parse(source: &[u8]) -> Style {
    let length = source.len();
    let source = if length > Limits::SOURCE { &[] } else { source };
    let mut names: HashMap<String, Op> = BUILTINS
      .iter()
      .map(|(name, function)| ((*name).to_string(), Op::Builtin(*function)))
      .collect();
    names.insert("crossref".into(), Op::Field(CROSSREF));
    names.insert("sort.key$".into(), Op::EntryText(SORT_KEY));
    names.insert("entry.max$".into(), Op::GlobalInt(0));
    names.insert("global.max$".into(), Op::GlobalInt(1));
    let mut parser = Parser {
      source,
      at: 0,
      names,
      style: Style {
        fields: vec!["crossref".into()],
        entry_texts: 1,
        global_ints: vec![ENTRY_MAX, GLOBAL_MAX],
        length,
        ..Style::default()
      },
    };
    while let Some(command) = parser.word() {
      if parser.command(&command).is_none() {
        parser.skip_to_blank_line();
      }
    }
    parser.style
  }

  /// The fields the style declares, in lower case: what BibTeX copies from an entry.
  pub fn declared_fields(&self) -> HashSet<String> { self.fields[1..].iter().cloned().collect() }
}

struct Parser<'a> {
  source: &'a [u8],
  at:     usize,
  names:  HashMap<String, Op>,
  style:  Style,
}

impl Parser<'_> {
  fn peek(&self) -> Option<u8> { self.source.get(self.at).copied() }

  /// Past white space and `%` comments.
  fn skip_white(&mut self) {
    while let Some(c) = self.peek() {
      if c == b'%' {
        while self.peek().is_some_and(|c| c != b'\n') {
          self.at += 1;
        }
      } else if c.is_ascii_whitespace() {
        self.at += 1;
      } else {
        break;
      }
    }
  }

  fn skip_to_blank_line(&mut self) {
    let mut blank = false;
    while let Some(c) = self.peek() {
      self.at += 1;
      match c {
        b'\n' if blank => return,
        b'\n' => blank = true,
        c if c.is_ascii_whitespace() => {},
        _ => blank = false,
      }
    }
  }

  /// The next word, in lower case: `None` at the end of the style. A stray brace or quote is a word of its own.
  fn word(&mut self) -> Option<String> {
    self.skip_white();
    let start = self.at;
    while let Some(c) = self.peek() {
      if c.is_ascii_whitespace() || matches!(c, b'{' | b'}' | b'%' | b'"' | b'#' | b'\'') {
        break;
      }
      self.at += 1;
    }
    if self.at == start {
      self.at += usize::from(self.at < self.source.len());
    }
    let word = &self.source[start..self.at];
    (!word.is_empty()).then(|| String::from_utf8_lossy(word).to_ascii_lowercase())
  }

  fn expect(&mut self, c: u8) -> Option<()> {
    self.skip_white();
    (self.peek() == Some(c)).then(|| self.at += 1)
  }

  /// `{ word word … }`
  fn word_list(&mut self) -> Option<Vec<String>> {
    self.expect(b'{')?;
    let mut words = Vec::new();
    while self.expect(b'}').is_none() {
      words.push(self.word()?);
    }
    Some(words)
  }

  fn braced_name(&mut self) -> Option<String> {
    let words = self.word_list()?;
    (words.len() == 1).then(|| words.into_iter().next())?
  }

  /// A `"…"` literal, which ends on its line and holds no escape.
  fn literal(&mut self) -> Option<Vec<u8>> {
    self.expect(b'"')?;
    let rest = &self.source[self.at..];
    let end = rest.iter().position(|c| matches!(c, b'"' | b'\n'))?;
    self.at += end;
    self.expect(b'"')?;
    Some(rest[..end].to_vec())
  }

  /// Declares `name`, unless the style has it already.
  fn declare(&mut self, name: String, op: Op) -> bool {
    if self.names.contains_key(&name) {
      return false;
    }
    self.names.insert(name, op);
    true
  }

  fn command(&mut self, command: &str) -> Option<()> {
    match command {
      "entry" => {
        for name in self.word_list()? {
          let index = self.style.fields.len() as u32;
          if self.declare(name.clone(), Op::Field(index)) {
            self.style.fields.push(name);
          }
        }
        for name in self.word_list()? {
          let index = self.style.entry_ints;
          self.style.entry_ints += u32::from(self.declare(name, Op::EntryInt(index)));
        }
        for name in self.word_list()? {
          let index = self.style.entry_texts;
          self.style.entry_texts += u32::from(self.declare(name, Op::EntryText(index)));
        }
      },
      "integers" => {
        for name in self.word_list()? {
          let index = self.style.global_ints.len() as u32;
          if self.declare(name, Op::GlobalInt(index)) {
            self.style.global_ints.push(0);
          }
        }
      },
      "strings" => {
        for name in self.word_list()? {
          let index = self.style.global_texts;
          self.style.global_texts += u32::from(self.declare(name, Op::GlobalText(index)));
        }
      },
      "macro" => {
        let name = self.braced_name()?;
        self.expect(b'{')?;
        let value = self.literal()?;
        self.expect(b'}')?;
        // (a second definition is refused)
        self.style.macros.entry(name).or_insert(value);
      },
      "function" => {
        let name = self.braced_name()?;
        if self.names.contains_key(&name) {
          return None;
        }
        self.expect(b'{')?;
        // (a call of itself is an unknown name yet: BibTeX refuses recursion)
        let body: Rc<[Op]> = self.body()?.into();
        self.names.insert(name.clone(), Op::Function(body.clone()));
        self.style.functions.insert(name, body);
      },
      "read" => self.style.commands.push(Command::Read),
      "sort" => self.style.commands.push(Command::Sort),
      "execute" | "iterate" | "reverse" => {
        let name = self.braced_name()?;
        let function = self.names.get(&name)?.clone();
        self.style.commands.push(match command {
          "execute" => Command::Execute(function),
          "iterate" => Command::Iterate(function),
          _ => Command::Reverse(function),
        });
      },
      _ => return None,
    }
    Some(())
  }

  /// A function's body, after its `{` and with its `}`.
  fn body(&mut self) -> Option<Vec<Op>> {
    // (the blocks open around the one being read; no recursion, whatever a file nests)
    let mut open: Vec<Vec<Op>> = Vec::new();
    let mut ops = Vec::new();
    loop {
      self.skip_white();
      match self.peek()? {
        b'}' => {
          self.at += 1;
          let Some(outer) = open.pop() else {
            return Some(ops);
          };
          let block = std::mem::replace(&mut ops, outer);
          ops.push(Op::Block(block.into()));
        },
        b'{' => {
          self.at += 1;
          open.push(std::mem::take(&mut ops));
        },
        b'"' => {
          let text = self.literal()?;
          ops.push(Op::Text(Rc::new(BstStr::from(&text[..]))));
        },
        b'#' => {
          self.at += 1;
          let number = self.word()?;
          ops.push(Op::Int(number.parse().ok()?));
        },
        b'\'' => {
          self.at += 1;
          let name = self.word()?;
          if let Some(op) = self.names.get(&name) {
            ops.push(Op::Quote(Rc::new(op.clone())));
          }
        },
        _ => {
          let name = self.word()?;
          if let Some(op) = self.names.get(&name) {
            ops.push(op.clone());
          }
        },
      }
    }
  }
}
