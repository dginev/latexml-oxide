//! The escapes to LaTeX (`escapechar`, `escapeinside`, `mathescape`; lstmisc.sty:310-352 `\lst@Escape`) and `texcl`'s
//! comments: where one opens, where it closes, and where TeX running it ends the listing. The body's reader ([`EscapeScan`])
//! and the listing's own share the rules. Repros `listings-algorithms/listing_{escape,wrapped}*` (2112.12398, 1007.3961).
use rustc_hash::FxHashMap;

use super::{
  line_numbers::lst_line_intervals, lst_comment_is_tex, lst_delimiter_opens,
  lst_delimiter_patterns, lst_get_boolean,
};
use crate::prelude::*;

/// The close of an escape that ends with its line (`escapeinside={//*}{\^^M}`); a `%` hides it as any other close, and
/// the escape goes on (1712.05406).
pub(super) const LINE_END: &str = "\n";

/// The kinds of escape, the one tested first first: `mathescape`'s hook is added after `\lst@DefEsc`'s (lstmisc.sty:342,
/// :349-352), and a character's last meaning is tried first.
pub(super) const MATH: &str = "mathescape";
pub(super) const EVALUATE: &str = "evaluate";

/// An escape of the listing.
#[derive(Clone)]
pub(super) struct Escape {
  /// [`MATH`] or [`EVALUATE`], also the class its TeX is styled with.
  pub(super) kind:  &'static str,
  pub(super) open:  String,
  pub(super) close: String,
}

/// Sets, or without `delimiters` clears, the escape of this `kind`. A language's comment that opens with the same string stays
/// a delimiter of its own, as in listings, which tests the escape first whichever key came last (lstmisc.sty:342).
pub(super) fn set_escape(kind: &str, delimiters: Option<(&str, &str)>) {
  let (open, close) = delimiters.unzip();
  for (side, text) in [("open", open), ("close", close)] {
    let text = text.map_or(Stored::None, |text| Stored::String(pin(text)));
    assign_value(&s!("LST_ESCAPE@{kind}@{side}"), text, None);
  }
}

/// The listing's escapes, in the order listings tests them.
pub(super) fn escapes() -> Vec<Escape> {
  let side = |kind: &str, side: &str| match lookup_value(&s!("LST_ESCAPE@{kind}@{side}")) {
    Some(Stored::String(text)) => Some(to_string(text)),
    _ => None,
  };
  [MATH, EVALUATE]
    .into_iter()
    .filter_map(|kind| {
      Some(Escape {
        kind,
        open: side(kind, "open")?,
        close: side(kind, "close")?,
      })
    })
    .collect()
}

/// The commands that read their argument with catcodes of their own, `%` and `\` among them: latex.ltx:15485-15513; url.sty:84,
/// :98-100 and hyperref.sty:4604-4610, :4709-4716, :4799-4802; listings.sty:1941-1990.
const VERBATIM_READERS: [(&str, Reader); 7] = [
  ("\\verb", Reader::Verb),
  ("\\lstinline", Reader::Listing),
  ("\\url", Reader::Url),
  ("\\path", Reader::Url),
  ("\\nolinkurl", Reader::Url),
  ("\\href", Reader::Url),
  ("\\Verb", Reader::Listing),
];

/// How a verbatim reader finds its argument.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reader {
  /// After a `*`, up to the next such character on the line, any character.
  Verb,
  /// After its `[options]`, in braces or as [`Reader::Verb`].
  Listing,
  /// After its `[options]`, in braces, or between two `|`, `!` or `+`.
  Url,
}

/// Where the argument of the verbatim reader `\name` (by its meaning, so a `\let` copy too) lies in `rest`, the text after the
/// name: from its opening delimiter to past its closing one.
fn verbatim_argument(name: &str, rest: &str) -> Option<std::ops::Range<usize>> {
  let cs = T_CS!(s!("\\{name}"));
  if !is_defined_token(&cs) {
    return None;
  }
  let (_, reader) = (VERBATIM_READERS.into_iter())
    .find(|(known, _)| is_defined(known) && x_equals(&cs, &T_CS!(*known)))?;
  let blanks = |at: usize| at + rest[at..].len() - rest[at..].trim_start_matches(' ').len();
  let mut open = blanks(0);
  if reader == Reader::Verb {
    if rest[open..].starts_with('*') {
      open = blanks(open + 1);
    }
  } else if rest[open..].starts_with('[') {
    open = blanks(open + rest[open..].find(']')? + 1);
  }
  let delimiter = rest[open..].chars().next()?;
  let text = open + delimiter.len_utf8();
  if delimiter == '{' && reader != Reader::Verb {
    let mut depth = 1usize;
    let close = rest[text..].find(|c| {
      match c {
        '{' => depth += 1,
        '}' => depth -= 1,
        _ => {},
      }
      depth == 0
    })?;
    return Some(open..text + close + 1);
  }
  if reader == Reader::Url && !matches!(delimiter, '|' | '!' | '+') {
    return None;
  }
  let close = rest[text..].find([delimiter, '\n'])?;
  rest[text + close..]
    .starts_with(delimiter)
    .then(|| open..text + close + delimiter.len_utf8())
}

/// `text`, an escape's, without the arguments its verbatim readers take ([`verbatim_argument`]), whose braces and `%` are text.
pub(super) fn without_verbatim_arguments(text: &str) -> String {
  let mut kept = String::with_capacity(text.len());
  let mut at = 0;
  while let Some(offset) = text[at..].find(['\\', '%']) {
    let (next, argument) = after_control(text, at + offset);
    kept.push_str(&text[at..next]);
    at = argument.map_or(next, |argument| argument.end);
  }
  kept.push_str(&text[at..]);
  kept
}

/// Past the comment or the control sequence that starts at `at` in `body`, and the argument it reads as a verbatim reader.
fn after_control(body: &str, at: usize) -> (usize, Option<std::ops::Range<usize>>) {
  let next = at + 1;
  let rest = &body[next..];
  if body.as_bytes()[at] == b'%' {
    return (
      rest.find('\n').map_or(body.len(), |len| next + len + 1),
      None,
    );
  }
  match rest.chars().next() {
    Some(c) if c.is_ascii_alphabetic() => {
      let end = rest
        .find(|c: char| !c.is_ascii_alphabetic())
        .map_or(body.len(), |len| next + len);
      let argument = verbatim_argument(&body[next..end], &body[end..]);
      (end, argument.map(|a| end + a.start..end + a.end))
    },
    Some(c) => (next + c.len_utf8(), None),
    None => (next, None),
  }
}

/// The characters a verbatim reader makes other (latex.ltx `\dospecials`).
const SPECIALS: [char; 11] = [' ', '\\', '{', '}', '$', '&', '#', '^', '_', '%', '~'];

/// The first match of an escape's `close` in `body` that TeX executes: the close is active while TeX reads the escape
/// (lstmisc.sty:310-330, :349-352), so a control sequence (`\$`, `\\`, `\|`) or a `%` comment hides it, and xcolor reads
/// the `!` of a colour mix as itself ([`in_colour_mix`]). In the argument of a verbatim reader (`\verb|x_y%|`) neither hides it,
/// and the close is text there when that reader makes its character other or takes it as its delimiter. Perl takes the first match (listings.sty.ltxml:1395; KPE 1501).
pub(super) fn escape_close(body: &str, close: &str) -> Option<(usize, usize)> {
  let mut from = 0;
  let mut mixed = None;
  'candidates: while let Some(start) = body[from..].find(close).map(|at| from + at) {
    let closed = start + close.len();
    let mut at = from;
    while let Some(offset) = body[at..start].find(['\\', '%']) {
      let (end, argument) = after_control(body, at + offset);
      if end > start {
        from = end;
        continue 'candidates;
      }
      at = end;
      if let Some(argument) = argument {
        if start < argument.end {
          let delimiter =
            start == argument.start || body[start..argument.end].chars().nth(1).is_none();
          if delimiter || close.starts_with(SPECIALS) {
            from = argument.end;
            continue 'candidates;
          }
          break;
        }
        at = argument.end;
      }
    }
    if close == "!" && in_colour_mix(body, start) {
      mixed = mixed.or(Some((start, closed)));
      from = closed;
      continue;
    }
    return Some((start, closed));
  }
  // Every one of them in a mix: the first closes, so that the escape does not take the rest of the listing.
  mixed
}

/// Whether the `!` at `at` stands in a colour mix (`blue!60!black`), where `\XC@edef` (xcolor.sty:106-115) reads it as the
/// character. The mix fills an argument, an entry or a value (`fill=blue!20`) inside a brace or bracket the escape opened,
/// and starts with a colour (`\textbf{wow!3}` has none, and TeX closes the escape there).
fn in_colour_mix(body: &str, at: usize) -> bool {
  static MIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"^-*([A-Za-z.][\w.@-]*)(?:!(?:\d+\.?\d*|\.\d+|\\[A-Za-z@]+ ?)(?:![A-Za-z.][\w.@-]*)?)+(?:!!(?:\++|\[\d+\]))?[ \t]*[}\],]",
    )
    .unwrap()
  });
  static ARGUMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\\[A-Za-z@]+\*?|[\]}])[ \t]*\{$").unwrap());
  let line = body[..at].rfind('\n').map_or(0, |n| n + 1);
  let before = &body[line..at];
  let Some(open) = before.rfind(['{', '[', ',', '=']) else {
    return false;
  };
  let mix = body[line + open + 1..].trim_start_matches([' ', '\t']);
  let Some(found) = MIX.captures(mix) else {
    return false;
  };
  let colour = &found[1];
  if body.len() - mix.len() + found[0].len() <= at
    || (colour != "." && !has_value(&color_sty::color_key(colour)))
  {
    return false;
  }
  let mut keys = &body[..=line + open];
  if let Some(outside) = keys.strip_suffix('{') {
    if ARGUMENT.is_match(&before[..=open]) {
      return true;
    }
    // (`fill={blue!20}` among keys; `a = {red!3}` after the escape is code)
    if !outside.trim_end_matches([' ', '\t']).ends_with('=') {
      return false;
    }
    keys = outside;
  }
  let mut depth = 0usize;
  let mut escaped = false;
  for c in keys.chars() {
    match c {
      _ if escaped => {},
      '{' | '[' => depth += 1,
      '}' | ']' => depth = depth.saturating_sub(1),
      _ => {},
    }
    escaped = !escaped && c == '\\';
  }
  depth > 0
}

/// Where a line ends its listing.
pub(super) struct Terminator {
  /// The listing's last characters: the line before it, an escape it cut short closed.
  pub(super) before: String,
  /// Where the rest of the line starts, the document's again.
  pub(super) rest:   usize,
}

/// What TeX reads in a listing, with its own catcodes, so that nothing opens in it.
enum Tex {
  Escape(Escape),
  /// A line comment under `texcl` (lstmisc.sty:292-304).
  Comment,
}

impl Tex {
  fn close(&self) -> &str {
    match self {
      Tex::Escape(escape) => &escape.close,
      Tex::Comment => LINE_END,
    }
  }
}

/// A comment, string or other delimiter being read, in which only an escape opens (`\lst@ifmode`, listings.sty:1289-1296).
#[derive(Clone)]
struct Span {
  /// Its close, or in the group `quoted` what hides it; without one it lasts to its line's end or the listing's.
  close:       Option<Regex>,
  to_line_end: bool,
}

/// The reader of a listing's lines for its end: the end string in the code (`\lstenv@backslash`, listings.sty:2183-2193),
/// or an `\end` TeX runs in an escape: `\newenvironment{pcode}{\begin{lstlisting}[escapechar=@]}{\end{lstlisting}}`
/// closed by `@\end{pcode}` (1007.3961). The same `\end{pcode}` in the code is code.
pub(super) struct EscapeScan {
  escapes:      Vec<Escape>,
  /// The delimiters' opening strings; only `texcl` asks where a comment is.
  delimiters:   Option<Regex>,
  /// Cached compiled close-span regexes keyed by delimiter opener within this listing.
  spans:        FxHashMap<String, Option<Span>>,
  /// The lines shown; in the others nothing opens (`\lst@BeginDropInput`, listings.sty:1371-1381).
  shown:        Vec<(i64, i64)>,
  line:         i64,
  span:         Option<Span>,
  tex:          Option<Tex>,
  /// The environments the escapes began and did not end.
  environments: Vec<String>,
}

impl EscapeScan {
  /// `typeset`: listings reads the body to print it, and does not copy it to a file unread (tcolorbox).
  pub(super) fn new(typeset: bool) -> Self {
    let typeset = typeset && lst_get_boolean("print");
    let patterns = if typeset && lst_get_boolean("texcl") {
      lst_delimiter_patterns()
    } else {
      Vec::new()
    };
    EscapeScan {
      escapes:      if typeset { escapes() } else { Vec::new() },
      delimiters:   if patterns.is_empty() {
        None
      } else {
        Regex::new(&patterns.join("|")).ok()
      },
      spans:        FxHashMap::default(),
      shown:        lst_line_intervals(),
      line:         0,
      span:         None,
      tex:          None,
      environments: Vec::new(),
    }
  }

  /// The terminator in `line`, `end` the end string and whether what follows it is the rest (an enclosing
  /// environment's `\end` is read again).
  pub(super) fn terminator(
    &mut self,
    line: &str,
    end: Option<(usize, usize)>,
  ) -> Option<Terminator> {
    let limit = end.map_or(line.len(), |(start, _)| start);
    // (the lines an escape reads past are none of the listing's)
    if self.tex.is_none() {
      self.line += 1;
    }
    let shown = (self.shown.iter()).any(|&(first, last)| (first..=last).contains(&self.line));
    let mut at = 0;
    // Where the escape's text starts on this line.
    let mut opened = None;
    loop {
      if let Some(tex) = &self.tex {
        let closed = escape_close(&line[at..], tex.close()).filter(|(start, _)| at + start < limit);
        let until = closed.map_or(limit, |(start, _)| at + start);
        // (in a formula, an `\end` TeX runs is an error, no end)
        let formula = matches!(tex, Tex::Escape(escape) if escape.kind == MATH);
        if !formula && let Some(start) = foreign_end(&line[at..until], &mut self.environments) {
          let start = at + start;
          return Some(self.cut(line, start, opened, start));
        }
        let Some((_, end)) = closed else { break };
        at += end;
        self.tex = None;
        opened = None;
      } else {
        let Some((start, end, tex)) = shown.then(|| self.opening(line, at, limit)).flatten() else {
          break;
        };
        opened = Some((start, end));
        at = end;
        self.tex = Some(tex);
      }
    }
    if let Some((start, rest)) = end {
      return Some(self.cut(line, start, opened, rest));
    }
    if let Some(tex) = &self.tex
      && tex.close() == LINE_END
      && escape_close(&s!("{}\n", &line[at..]), LINE_END).is_some()
    {
      self.tex = None;
    }
    if self.tex.is_none() && self.span.as_ref().is_some_and(|span| span.to_line_end) {
      self.span = None;
    }
    None
  }

  /// The next place in `line`, from `at` and before `limit`, where TeX is opened: from where to where, and what. An escape opens
  /// everywhere, a comment and a string included, and is tested before the delimiters (lstmisc.sty:342, :349-352).
  fn opening(&mut self, line: &str, mut at: usize, limit: usize) -> Option<(usize, usize, Tex)> {
    loop {
      let escape = (self.escapes.iter())
        .filter_map(|escape| Some((at + line[at..].find(&escape.open)?, escape)))
        .min_by_key(|(start, _)| *start)
        .filter(|(start, _)| *start < limit);
      let code = match &self.span {
        Some(span) => span.close.as_ref(),
        None => self.delimiters.as_ref(),
      };
      let code = code
        .and_then(|code| code.captures_at(line, at))
        .and_then(|found| Some((found.get(0)?, found.name("quoted").is_some())))
        .filter(|(found, _)| found.start() < limit);
      if let Some((start, escape)) = escape
        && code.is_none_or(|(found, _)| start <= found.start())
      {
        return Some((
          start,
          start + escape.open.len(),
          Tex::Escape(escape.clone()),
        ));
      }
      let (found, quoted) = code?;
      at = found.end();
      if self.span.is_some() {
        if !quoted {
          self.span = None;
        }
        continue;
      }
      let open = found.as_str();
      let blocked = line[..found.start()]
        .ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | ']' | '.' | '}'));
      if !lst_delimiter_opens(open, found.start() as i64, blocked) {
        continue;
      }
      if lst_comment_is_tex(open) {
        return Some((found.start(), found.end(), Tex::Comment));
      }
      self.span = if let Some(cached) = self.spans.get(open) {
        cached.clone()
      } else {
        let span = Span::of(open);
        self.spans.insert(open.to_string(), span.clone());
        span
      };
    }
  }

  /// The listing's text up to `start`, the open escape closed there, or dropped when nothing is in it yet.
  fn cut(
    &self,
    line: &str,
    start: usize,
    opened: Option<(usize, usize)>,
    rest: usize,
  ) -> Terminator {
    let before = match (&self.tex, opened) {
      (Some(Tex::Escape(escape)), _) if escape.kind == MATH => line[..start].to_string(),
      (Some(Tex::Escape(_)), Some((open, text))) if line[text..start].trim().is_empty() => {
        line[..open].to_string()
      },
      (Some(Tex::Escape(escape)), _) if escape.close != LINE_END => {
        s!("{}{}", &line[..start], escape.close)
      },
      _ => line[..start].to_string(),
    };
    Terminator { before, rest }
  }
}

impl Span {
  /// The span the delimiter `open` opens; `None` where other delimiters open in it (`moredelim=**`).
  fn of(open: &str) -> Option<Self> {
    let key = |key: &str| lookup_value(&s!("LST_DELIM@{open}@{key}"));
    if matches!(key("recursive"), Some(Stored::Bool(true))) {
      return None;
    }
    let close = key("close")?.to_string();
    if close == "__NONWORD__" {
      return None;
    }
    let to_line_end = close == "__NEWLINE__";
    let invisible = matches!(key("invisible"), Some(Stored::Bool(true)));
    let quoted = key("quoted")
      .map(|quoted| quoted.to_string())
      .filter(|quoted| !quoted.is_empty())
      .map_or_else(String::new, |quoted| s!("|{quoted}"));
    Some(Span {
      close:       if to_line_end {
        None
      } else {
        Regex::new(&s!(r"(?P<quoted>\\\\{quoted})|{close}")).ok()
      },
      // (an invisible one lasts to the listing's end: lstmisc.sty:185-190)
      to_line_end: to_line_end && !invisible,
    })
  }
}

/// The first `\end{X}` in an escape's `text` that ends an environment begun outside the escapes: TeX runs `\endX`,
/// which must end the listing first. `begun` are the environments the escapes hold open.
fn foreign_end(text: &str, begun: &mut Vec<String>) -> Option<usize> {
  static NAMED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\\(begin|end)[ \t]*\{([^{}\\]*)\}").unwrap());
  let mut at = 0;
  while let Some(offset) = text[at..].find(['\\', '%']) {
    at += offset;
    if text.as_bytes()[at] == b'%' {
      return None; // (the rest of the line is a comment)
    }
    let Some(named) = NAMED.captures(&text[at..]) else {
      let (next, argument) = after_control(text, at);
      at = argument.map_or(next, |argument| argument.end);
      continue;
    };
    let name = &named[2];
    if &named[1] == "begin" {
      begun.push(name.to_string());
    } else if begun.last().is_some_and(|open| open == name) {
      begun.pop();
    } else if name != "document" && has_meaning(&T_CS!(s!("\\end{name}"))) {
      return Some(at);
    }
    at += named[0].len();
  }
  None
}
