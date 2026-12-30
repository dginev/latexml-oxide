//! Runs a style over the entries (bibtex.web §290-466). The stack machine keeps its own frames, so neither a deep style
//! nor one that calls itself through `call.type$` meets the host's stack.

use std::rc::Rc;

use latexml_core::Info;

use super::{
  database::Database,
  limits::{Budget, Limit},
  names,
  string::{self, BstStr, Case, is_white},
  style::{Builtin, Command, ENTRY_MAX, GLOBAL_MAX, Op, SORT_KEY, Style},
};

#[derive(Debug, Clone)]
enum Value {
  Int(i32),
  Text(Rc<BstStr>),
  Function(Op),
  /// A field the entry lacks.
  Missing,
  /// What an empty stack gives.
  Nothing,
}

enum Frame {
  /// The rest of a body.
  Body { ops: Rc<[Op]>, at: usize },
  /// A `while$`: whether its test has just run.
  While {
    test:   Op,
    body:   Op,
    tested: bool,
  },
}

/// An entry's variables.
#[derive(Clone)]
struct Vars {
  ints:  Vec<i32>,
  texts: Vec<Rc<BstStr>>,
}

struct Machine<'a> {
  style:        &'a Style,
  budget:       &'a mut Budget,
  database:     Database,
  vars:         Vec<Vars>,
  /// The entries in the order in force, by place in `database`.
  order:        Vec<usize>,
  current:      Option<usize>,
  stack:        Vec<Value>,
  frames:       Vec<Frame>,
  global_ints:  Vec<i32>,
  global_texts: Vec<Rc<BstStr>>,
  empty:        Rc<BstStr>,
  /// The line being written, and the lines written.
  line:         BstStr,
  out:          BstStr,
  /// The bytes of text made since the memory was last counted.
  made:         usize,
  /// The first pattern of `format.name$` whose braces do not match.
  unbalanced:   Option<Rc<BstStr>>,
}

/// What a style wrote, and the entries it wrote it from.
pub struct Output {
  pub text:     BstStr,
  pub database: Database,
}

/// Runs `style` over `entries`, which it has when it asks for them.
pub fn run(style: &Style, entries: Database, budget: &mut Budget) -> Result<Output, Limit> {
  let mut entries = Some(entries);
  let empty = Rc::new(BstStr::default());
  let mut machine = Machine {
    style,
    budget,
    database: Database::default(),
    vars: Vec::new(),
    order: Vec::new(),
    current: None,
    stack: Vec::new(),
    frames: Vec::new(),
    global_ints: style.global_ints.clone(),
    global_texts: vec![empty.clone(); style.global_texts as usize],
    empty,
    line: BstStr::default(),
    out: BstStr::default(),
    made: 0,
    unbalanced: None,
  };
  for command in &style.commands {
    match command {
      // (a second `READ` is refused)
      Command::Read => {
        if let Some(entries) = entries.take() {
          machine.set_entries(entries);
        }
      },
      Command::Execute(function) => {
        machine.current = None;
        machine.execute(function)?;
      },
      Command::Iterate(function) => {
        for entry in machine.order.clone() {
          machine.current = Some(entry);
          machine.execute(function)?;
        }
      },
      Command::Reverse(function) => {
        for entry in machine.order.clone().into_iter().rev() {
          machine.current = Some(entry);
          machine.execute(function)?;
        }
      },
      Command::Sort => {
        // (entries of one key keep the citation order: §301 `less_than`)
        let mut order = std::mem::take(&mut machine.order);
        machine
          .budget
          .spend(order.len() * 4 * (1 + order.len().checked_ilog2().unwrap_or(0) as usize))?;
        let key = |entry: &usize| machine.vars[*entry].texts[SORT_KEY as usize].bytes();
        order.sort_by(|a, b| key(a).cmp(key(b)).then(a.cmp(b)));
        machine.order = order;
      },
    }
  }
  if !machine.line.is_empty() {
    machine.end_line()?;
  }
  if let Some(pattern) = &machine.unbalanced {
    // bibtex.web §402 `braces_unbalanced_complaint`
    Info!(
      "bibliography",
      "bst",
      format!(
        "\"{}\" isn't a brace-balanced string",
        String::from_utf8_lossy(pattern.bytes())
      )
    );
  }
  Ok(Output {
    text:     machine.out,
    database: machine.database,
  })
}

impl Machine<'_> {
  fn set_entries(&mut self, database: Database) {
    let vars = Vars {
      ints:  vec![0; self.style.entry_ints as usize],
      texts: vec![self.empty.clone(); self.style.entry_texts as usize],
    };
    self.vars = vec![vars; database.entries.len()];
    self.order = (0..database.entries.len()).collect();
    self.database = database;
  }

  /// Runs `function` to its end.
  fn execute(&mut self, function: &Op) -> Result<(), Limit> {
    self.stack.clear();
    self.frames.clear();
    self.step(function)?;
    while let Some(frame) = self.frames.pop() {
      match frame {
        Frame::Body { ops, mut at } => {
          let depth = self.frames.len();
          while let Some(op) = ops.get(at) {
            at += 1;
            self.step(op)?;
            if self.frames.len() > depth {
              // (a call: the rest of this body goes on after it)
              if at < ops.len() {
                self.frames.insert(depth, Frame::Body { ops, at });
              }
              break;
            }
          }
        },
        Frame::While { test, body, tested } => {
          let next = if !tested {
            test.clone()
          } else if self.pop_int() > 0 {
            body.clone()
          } else {
            continue;
          };
          self
            .frames
            .push(Frame::While { test, body, tested: !tested });
          self.step(&next)?;
        },
      }
    }
    Ok(())
  }

  /// One token of a body: pushes what it names, or runs it. A body it opens is left as the last frame.
  fn step(&mut self, op: &Op) -> Result<(), Limit> {
    self.budget.spend(1)?;
    match op {
      Op::Int(n) => self.push(Value::Int(*n)),
      Op::Text(text) => self.push_text(text.clone()),
      Op::Block(_) => self.push(Value::Function(op.clone())),
      Op::Quote(function) => self.push(Value::Function((**function).clone())),
      Op::Function(ops) => self.enter(Frame::Body { ops: ops.clone(), at: 0 }),
      Op::Builtin(function) => self.builtin(*function),
      Op::Field(field) => {
        let Some(entry) = self.current else {
          return Ok(());
        };
        match &self.database.entries[entry].fields[*field as usize] {
          Some(value) => self.push_text(value.clone()),
          None => self.push(Value::Missing),
        }
      },
      Op::EntryInt(n) => match self.current {
        Some(entry) => self.push(Value::Int(self.vars[entry].ints[*n as usize])),
        None => Ok(()),
      },
      Op::EntryText(n) => match self.current {
        Some(entry) => self.push_text(self.vars[entry].texts[*n as usize].clone()),
        None => Ok(()),
      },
      Op::GlobalInt(n) => self.push(Value::Int(self.global_ints[*n as usize])),
      Op::GlobalText(n) => self.push_text(self.global_texts[*n as usize].clone()),
    }
  }

  fn enter(&mut self, frame: Frame) -> Result<(), Limit> {
    self.frames.push(frame);
    if self.frames.len() > self.budget.limits.depth {
      return Err(Limit::Depth);
    }
    Ok(())
  }

  /// Runs a function from the stack: a block's body, or what a name names.
  fn run_value(&mut self, value: Value) -> Result<(), Limit> {
    match value {
      Value::Function(Op::Block(ops)) => self.enter(Frame::Body { ops, at: 0 }),
      Value::Function(op) => self.step(&op),
      _ => Ok(()),
    }
  }

  fn push(&mut self, value: Value) -> Result<(), Limit> {
    self.stack.push(value);
    if self.stack.len() > self.budget.limits.stack {
      return Err(Limit::Stack);
    }
    Ok(())
  }

  fn push_text(&mut self, text: Rc<BstStr>) -> Result<(), Limit> {
    self.budget.limits.check_string(text.len())?;
    self.count_text(text.size())?;
    self.push(Value::Text(text))
  }

  /// `size` bytes of text were made, or read.
  fn count_text(&mut self, size: usize) -> Result<(), Limit> {
    self.budget.spend_text(size)?;
    self.made += size;
    if self.made > self.budget.limits.text {
      self.made = 0;
      let stack = self.stack.iter().filter_map(|value| match value {
        Value::Text(text) => Some(text),
        _ => None,
      });
      let texts = self.vars.iter().flat_map(|vars| &vars.texts);
      let all = texts.chain(&self.global_texts).chain(stack);
      let written = [&self.line, &self.out].into_iter();
      let fields = self.database.texts();
      let all = all.chain(fields).map(|text| &**text).chain(written);
      self.budget.check_memory(all)?;
    }
    Ok(())
  }

  fn push_new(&mut self, text: BstStr) -> Result<(), Limit> { self.push_text(Rc::new(text)) }
  fn push_empty(&mut self) -> Result<(), Limit> { self.push(Value::Text(self.empty.clone())) }

  fn pop(&mut self) -> Value { self.stack.pop().unwrap_or(Value::Nothing) }

  /// A number; 0 for anything else, as each builtin's wrong-type report leaves it.
  fn pop_int(&mut self) -> i32 {
    match self.pop() {
      Value::Int(n) => n,
      _ => 0,
    }
  }

  fn pop_text(&mut self) -> Option<Rc<BstStr>> {
    match self.pop() {
      Value::Text(text) => Some(text),
      _ => None,
    }
  }

  fn builtin(&mut self, function: Builtin) -> Result<(), Limit> {
    match function {
      Builtin::Equals => {
        let equal = match (self.pop(), self.pop()) {
          (Value::Int(a), Value::Int(b)) => a == b,
          (Value::Text(a), Value::Text(b)) => a.bytes() == b.bytes(),
          _ => false,
        };
        self.push(Value::Int(i32::from(equal)))
      },
      Builtin::Greater | Builtin::Less | Builtin::Plus | Builtin::Minus => {
        let result = match (self.pop(), self.pop()) {
          (Value::Int(b), Value::Int(a)) => match function {
            Builtin::Greater => i32::from(a > b),
            Builtin::Less => i32::from(a < b),
            Builtin::Plus => a.wrapping_add(b),
            _ => a.wrapping_sub(b),
          },
          _ => 0,
        };
        self.push(Value::Int(result))
      },
      Builtin::Concatenate => {
        let (Value::Text(b), Value::Text(mut a)) = (self.pop(), self.pop()) else {
          return self.push_empty();
        };
        if b.is_empty() {
          return self.push_text(a);
        }
        if a.is_empty() {
          return self.push_text(b);
        }
        Rc::make_mut(&mut a).push_slice(&b, 0..b.len());
        self.push_text(a)
      },
      Builtin::Gets => {
        let (target, value) = (self.pop(), self.pop());
        self.assign(target, value);
        Ok(())
      },
      Builtin::AddPeriod => match self.pop_text() {
        Some(text) => match string::add_period(&text) {
          Some(longer) => self.push_new(longer),
          None => self.push_text(text),
        },
        None => self.push_empty(),
      },
      Builtin::CallType => {
        let Some(entry) = self.current else {
          return Ok(());
        };
        let functions = &self.style.functions;
        let kind = self.database.entries[entry].kind.as_deref();
        match kind
          .and_then(|kind| functions.get(kind))
          .or_else(|| functions.get("default.type"))
        {
          Some(ops) => self.enter(Frame::Body { ops: ops.clone(), at: 0 }),
          None => Ok(()),
        }
      },
      Builtin::ChangeCase => {
        let (Some(spec), Some(text)) = (self.pop_text(), self.pop_text()) else {
          return self.push_empty();
        };
        match Case::parse(spec.bytes()) {
          Some(case) => self.push_new(string::change_case(&text, case)),
          None => self.push_text(text),
        }
      },
      Builtin::ChrToInt => {
        let code = self
          .pop_text()
          .filter(|text| text.len() == 1)
          .map_or(0, |text| i32::from(text.bytes()[0]));
        self.push(Value::Int(code))
      },
      Builtin::Cite => match self.current {
        Some(entry) => self.push_text(self.database.entries[entry].key.clone()),
        None => Ok(()),
      },
      Builtin::Duplicate => {
        let value = self.pop();
        if let Value::Text(text) = &value {
          self.push_text(text.clone())?;
        } else {
          self.push(value.clone())?;
        }
        self.push(value)
      },
      Builtin::Empty => {
        let empty = match self.pop() {
          Value::Text(text) => text.bytes().iter().all(|c| is_white(*c)),
          Value::Missing => true,
          _ => false,
        };
        self.push(Value::Int(i32::from(empty)))
      },
      Builtin::FormatName => {
        let (format, n, text) = (self.pop(), self.pop(), self.pop());
        let (Value::Text(format), Value::Int(n), Value::Text(text)) = (format, n, text) else {
          return self.push_empty();
        };
        if self.unbalanced.is_none() && !names::is_balanced(format.bytes()) {
          self.unbalanced = Some(format.clone());
        }
        let name = names::format(&text, n, format.bytes(), self.budget)?;
        self.push_new(name)
      },
      Builtin::If => {
        let (otherwise, then, test) = (self.pop(), self.pop(), self.pop());
        match test {
          Value::Int(n) => self.run_value(if n > 0 { then } else { otherwise }),
          _ => Ok(()),
        }
      },
      Builtin::IntToChr => match u8::try_from(self.pop_int()) {
        Ok(c) => self.push_new(BstStr::from(&[c][..])),
        Err(_) => self.push_empty(),
      },
      Builtin::IntToStr => match self.pop() {
        Value::Int(n) => self.push_new(BstStr::from(n.to_string().as_bytes())),
        _ => self.push_empty(),
      },
      Builtin::Missing => {
        let missing = matches!(self.pop(), Value::Missing);
        self.push(Value::Int(i32::from(missing)))
      },
      Builtin::Newline => self.end_line(),
      Builtin::NumNames => {
        let count = self.pop_text().map_or(0, |text| names::count(text.bytes()));
        self.push(Value::Int(count))
      },
      Builtin::Preamble => self.push_new(BstStr::from(&self.database.preamble[..])),
      Builtin::Purify => match self.pop_text() {
        Some(text) => self.push_new(string::purify(&text)),
        None => self.push_empty(),
      },
      Builtin::Quote => self.push_new(BstStr::from(&b"\""[..])),
      Builtin::Skip => Ok(()),
      Builtin::Stack => {
        self.stack.clear();
        Ok(())
      },
      Builtin::Substring => {
        let (len, start, text) = (self.pop(), self.pop(), self.pop());
        let (Value::Int(len), Value::Int(start), Value::Text(text)) = (len, start, text) else {
          return self.push_empty();
        };
        if len as usize >= text.len() && len > 0 && start.unsigned_abs() == 1 {
          return self.push_text(text);
        }
        self.push_new(string::substring(&text, start, len))
      },
      Builtin::Swap => {
        let (top, next) = (self.pop(), self.pop());
        self.push(top)?;
        self.push(next)
      },
      Builtin::TextLength => {
        let count = self
          .pop_text()
          .map_or(0, |text| string::text_chars(text.bytes()).count());
        self.push(Value::Int(count as i32))
      },
      Builtin::TextPrefix => {
        let (count, text) = (self.pop(), self.pop());
        let (Value::Int(count), Value::Text(text)) = (count, text) else {
          return self.push_empty();
        };
        self.push_new(string::text_prefix(&text, count))
      },
      // (what a style reports about a `.bib` is for its author)
      Builtin::Pop | Builtin::Top | Builtin::Warning => {
        self.pop();
        Ok(())
      },
      Builtin::Type => {
        let Some(entry) = self.current else {
          return Ok(());
        };
        let kind = self.database.entries[entry]
          .kind
          .as_deref()
          .filter(|kind| self.style.functions.contains_key(*kind));
        self.push_new(BstStr::from(kind.unwrap_or_default().as_bytes()))
      },
      Builtin::While => {
        let (Value::Function(body), Value::Function(test)) = (self.pop(), self.pop()) else {
          return Ok(());
        };
        self.enter(Frame::While {
          test:   opened(test),
          body:   opened(body),
          tested: false,
        })
      },
      Builtin::Width => {
        let width = self
          .pop_text()
          .map_or(0, |text| string::width(text.bytes()));
        self.push(Value::Int(width))
      },
      Builtin::Write => {
        if let Some(text) = self.pop_text() {
          self.line.push_slice(&text, 0..text.len());
        }
        Ok(())
      },
    }
  }

  /// `:=`: a value of the wrong kind leaves the variable as it is.
  fn assign(&mut self, target: Value, value: Value) {
    let cut = |mut text: Rc<BstStr>, max: i32| {
      if text.len() > max as usize {
        Rc::make_mut(&mut text).truncate(max as usize);
      }
      text
    };
    match (target, value, self.current) {
      (Value::Function(Op::EntryInt(n)), Value::Int(value), Some(entry)) => {
        self.vars[entry].ints[n as usize] = value;
      },
      (Value::Function(Op::EntryText(n)), Value::Text(value), Some(entry)) => {
        self.vars[entry].texts[n as usize] = cut(value, ENTRY_MAX);
      },
      (Value::Function(Op::GlobalInt(n)), Value::Int(value), _) => {
        self.global_ints[n as usize] = value;
      },
      (Value::Function(Op::GlobalText(n)), Value::Text(value), _) => {
        self.global_texts[n as usize] = cut(value, GLOBAL_MAX);
      },
      _ => {},
    }
  }

  /// `newline$` (bibtex.web §321 `output_bbl_line`): white space at the line's end goes, and a line of nothing else is
  /// not written.
  fn end_line(&mut self) -> Result<(), Limit> {
    let line = std::mem::take(&mut self.line);
    let end = line
      .bytes()
      .iter()
      .rposition(|c| !is_white(*c))
      .map_or(0, |last| last + 1);
    if end > 0 || line.is_empty() {
      self.out.push_slice(&line, 0..end);
      self.out.push_plain(b"\n");
      self.count_text(1)?;
    }
    Ok(())
  }
}

/// A block as the function a loop runs again and again.
fn opened(op: Op) -> Op {
  match op {
    Op::Block(ops) => Op::Function(ops),
    op => op,
  }
}
