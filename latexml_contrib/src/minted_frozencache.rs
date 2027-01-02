//! Pygments-color support for `minted` from a committed Pygments cache (surpass-Perl;
//! `docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md` #157).
//!
//! Perl LaTeXML has no `minted` binding and errors out on the environment; our
//! binding already routes minted through the `listings` substrate (bold-black
//! keywords, no color). A paper built with minted's cache (`frozencache`, or
//! minted 2's plain `cache`, whose MD5 keys TeX computes itself) ships Pygments'
//! output on disk as plain `\textcolor`, in either of minted's two layouts:
//!
//! * minted 3 (minted.sty:175, :1231, :1443): `<cachedir>` (default `_minted`)
//!   holds `<style>.style.minted` (`\@namedef{PYG@tok@<class>}{…}`) and one
//!   `<MD5>.highlight.minted` per snippet, a `MintedVerbatim` body.
//! * minted 2 (minted2.sty:71, :507, :886-909): `<cachedir>` (default
//!   `_minted-<jobname>`) holds `<style>.pygstyle`
//!   (`\expandafter\def\csname PYG@tok@<class>\endcsname{…}`) and one
//!   `listing<N>.pygtex` (frozencache) or `<MD5>.pygtex` per snippet, a
//!   `Verbatim` body. Before minted 2.6 Pygments' `commandprefix` was
//!   `PYG<style>`: `\PYGdefault{k}{def}`, `\PYGdefaultZus{}`.
//!
//! Each `<class>` definition sets some of a color
//! (`\def\PYG@tc##1{\textcolor[rgb]{r,g,b}{##1}}`), bold (`\let\PYG@bf=\textbf`)
//! and italic (`\let\PYG@it=\textit`); a body is `\PYG{<tokclass>}{<text>}` runs
//! interleaved with literal spaces and `\PYGZ*` escapes. The cache is data: it is
//! read in the layout it is in, whichever minted the paper loads.
//!
//! Rather than replicate minted's fragile MD5 / counter keying, we **content-match**:
//! each body, with `\PYG` unwrapped and `\PYGZ*` resolved, yields the exact
//! plain code of a source snippet. We normalize a minted block's raw body the
//! same way and look it up. On a hit we emit Pygments-colored listing lines
//! (reusing the listings `\@lst@startline`/`\@lst@endline`/`\@listingGroup`
//! constructors and xcolor's `\textcolor`); on a miss the caller keeps the exact
//! current (uncolored) `listings` path, as it does for a listing whose escape keys pass TeX through Pygments
//! (`minted_sty.rs`). When no style file for the style in force
//! exists in the cache directory the whole feature is a no-op, as minted's own
//! frozencache, which then stops on "Missing style definition".
//!
//! Reading the host source tree's cache is in scope (it is like reading a
//! `.sty`, per CLAUDE.md — the ban is on reading latexml-oxide's *own* resources).
//!
//! Witnesses: arXiv:2605.03143 (`\begin{minted}{ocaml|python}` blocks in
//! `sections/01-introduction.tex`, `02-a-taste-of-pact.tex`, `03-memo.tex`);
//! 2103.00587 (minted 2, `_minted-pycg/default.pygstyle`, `listing<N>.pygtex`).

use std::{cell::RefCell, io::Read, path::Path};

use latexml_core::binding::content::find_file;
use latexml_package::{
  package::listings_sty::{
    lst_char_mapping, lst_first_number, lst_line_number_tokens, lst_shows_lines,
  },
  prelude::*,
};

/// A resolved token style: an optional `rgb` triple string (e.g.
/// `"0.00,0.50,0.00"`, passed verbatim to `\textcolor[rgb]{…}`), plus bold /
/// italic flags. Mirrors what `default.style.minted`'s `PYG@tok@<class>` sets.
#[derive(Clone, Default)]
struct Style {
  rgb:    Option<String>,
  bold:   bool,
  italic: bool,
}

/// One `\PYG{tok}{text}` run (or a literal run with `tok = None`).
struct Seg {
  tok:  Option<String>,
  text: String,
}

type Line = Vec<Seg>;

/// A highlight file's lines, and whether Pygments passed TeX through into it unescaped: a `$`, `^`, `_`, brace or
/// control word outside its `\PYG` macros, which it writes only for a comment under `mathescape` or `texcomments` and
/// for an `escapeinside` pair (Pygments `LatexFormatter.format_unencoded`; every other character is `escape_tex`'d).
struct Body {
  lines:      Vec<Line>,
  passes_tex: bool,
  /// Written by minted 3 (`*.highlight.minted`), else by minted 2 (`*.pygtex`).
  minted3:    bool,
}

/// The columns minted drops from each line of a listing before Pygments lexes it, per minted: minted 2 through
/// Pygments' `GobbleFilter` (minted2.sty:648 `-F gobble:n`), minted 3 in latexminted (command_highlight.py:355-356
/// `line[gobble:]`) plus `gobblefilter` through the filter. Under an `escapeinside` pair Pygments wraps the lexer in
/// `LatexEmbeddedLexer`, which bypasses the filters (pygments cmdline.py:398, :486; latexminted
/// command_highlight.py:440-455): 1807.03757 and 2109.12570 ship un-gobbled minted 2 bodies under `gobble` and
/// `escapeinside`, 2403.16341 a gobbled minted 3 body beside the un-gobbled minted 2 one.
#[derive(Clone, Copy, Default)]
pub struct Gobble {
  pub minted2: usize,
  pub minted3: usize,
}

/// A loaded cache directory and one style of it, keyed on the resolved style file so a later
/// document on the same thread (another directory or style, or none) never reuses it.
struct CacheData {
  style_path:   String,
  styles:       HashMap<String, Style>,
  /// Written by minted 3: the style file is `<style>.style.minted`.
  minted3:      bool,
  /// normalized plaincode → the highlighted bodies that produced it, in [`load_bodies`]' order.
  by_plaincode: Rc<HashMap<String, Vec<Body>>>,
}

thread_local! {
  static CACHE: RefCell<Option<Rc<CacheData>>> = const { RefCell::new(None) };
  /// Each style's resolved style file of the conversion (`None`: none), so a paper with no cache looks once per style.
  static STYLE_PATHS: RefCell<HashMap<String, Option<String>>> = RefCell::new(HashMap::default());
}

/// Forget the loaded cache at a conversion's start (`crate::reset_conversion_state`): the cache is keyed on the style
/// file only, so a reused thread (an API worker, a persistent cortex worker) would otherwise keep the entries of a
/// cache directory that pdflatex has since rewritten.
pub(crate) fn reset_cache() {
  CACHE.with(|c| c.borrow_mut().take());
  STYLE_PATHS.with(|paths| paths.borrow_mut().clear());
}

/// Map `\PYGZxx` escape names to the literal character they stand for
/// (`default.style.minted` L81-99).
fn pygz_char(name: &str) -> Option<&'static str> {
  Some(match name {
    "PYGZbs" => "\\",
    "PYGZus" => "_",
    "PYGZob" => "{",
    "PYGZcb" => "}",
    "PYGZca" => "^",
    "PYGZam" => "&",
    "PYGZlt" => "<",
    "PYGZgt" => ">",
    "PYGZsh" => "#",
    "PYGZpc" => "%",
    "PYGZdl" => "$",
    "PYGZhy" => "-",
    "PYGZsq" => "'",
    "PYGZdq" => "\"",
    "PYGZti" => "~",
    "PYGZat" => "@",
    "PYGZlb" => "[",
    "PYGZrb" => "]",
    _ => return None,
  })
}

/// The character a `\PYG<word>` control word escapes, `<word>` being the letters after `PYG` as TeX reads a control
/// word: `Zxx`, or `<style>Zxx` under minted 2's pre-2.6 `commandprefix=PYG<style>` (`\PYGdefaultZus`).
fn pygz_escape(word: &str) -> Option<&'static str> {
  let at = word.len().checked_sub(3)?;
  if word.as_bytes()[at] != b'Z' {
    return None;
  }
  pygz_char(&s!("PYGZ{}", &word[at + 1..]))
}

/// Resolve every `\PYG…Zxx` / `\PYG…Zxx{}` escape in `s` to its literal char; an unknown `\PYGZxx` is dropped.
fn resolve_pygz(s: &str) -> String {
  static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\PYG([A-Za-z]*)(\{\})?").unwrap());
  RE.replace_all(s, |c: &regex::Captures| {
    let word = &c[1];
    match pygz_escape(word) {
      Some(ch) => ch.to_string(),
      None if word.len() == 3 && word.starts_with('Z') => String::new(),
      None => c[0].to_string(),
    }
  })
  .into_owned()
}

/// Read a `{…}`-balanced group. `s` must start with `{`. Returns
/// `(inner, rest_after_close)`. `\PYGZob{}`/`\PYGZcb{}` contribute balanced
/// `{}` pairs, so brace counting stays correct.
fn read_group(s: &str) -> Option<(String, &str)> {
  let mut depth = 0i32;
  for (idx, ch) in s.char_indices() {
    match ch {
      '{' => depth += 1,
      '}' => {
        depth -= 1;
        if depth == 0 {
          return Some((s[1..idx].to_string(), &s[idx + 1..]));
        }
      },
      _ => {},
    }
  }
  None
}

/// The characters that are TeX in a highlight body (`commandchars=\\\{\}`, `codes={\catcode`\$=3…}`) and that
/// Pygments writes as `\PYGZ…{}` escapes wherever it escapes the code.
const TEX_CHARS: [char; 6] = ['\\', '{', '}', '$', '^', '_'];

/// True when the content of a `\PYG{tok}{…}` holds TeX beyond its `\PYG…Zxx{}` escapes.
fn content_passes_tex(content: &str) -> bool {
  static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\PYG([A-Za-z]*)\{\}").unwrap());
  RE.replace_all(content, |c: &regex::Captures| {
    if pygz_escape(&c[1]).is_some() {
      String::new()
    } else {
      c[0].to_string()
    }
  })
  .contains(TEX_CHARS)
}

/// Parse one raw highlight line into `\PYG{tok}{text}` and literal segments, and whether it passes TeX through
/// ([`Body::passes_tex`]).
fn parse_line(line: &str) -> (Line, bool) {
  let mut passes_tex = false;
  let mut segs: Line = Vec::new();
  let mut lit = String::new();
  let mut rest = line;
  while !rest.is_empty() {
    if let Some(after) = rest.strip_prefix("\\PYG") {
      // The control word `\PYG<word>`: an escape (`\PYGZus{}`, `\PYGdefaultZus{}`) or the token macro `\PYG` /
      // `\PYG<style>` before `{tok}{content}` (tok never contains a brace).
      let word_len = after
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(after.len());
      let tail = &after[word_len..];
      if let Some(ch) = pygz_escape(&after[..word_len]) {
        lit.push_str(ch);
        rest = tail.strip_prefix("{}").unwrap_or(tail);
        continue;
      }
      if let Some(after_open) = tail.strip_prefix('{')
        && let Some(tok_end) = after_open.find('}')
        && let after_tok = &after_open[tok_end + 1..]
        && after_tok.starts_with('{')
        && let Some((content, rest2)) = read_group(after_tok)
      {
        if !lit.is_empty() {
          segs.push(Seg {
            tok:  None,
            text: std::mem::take(&mut lit),
          });
        }
        passes_tex |= content_passes_tex(&content);
        segs.push(Seg {
          tok:  Some(after_open[..tok_end].to_string()),
          text: resolve_pygz(&content),
        });
        rest = rest2;
        continue;
      }
      // Malformed or foreign — treat the backslash literally and move on.
      passes_tex = true;
      lit.push('\\');
      rest = &rest[1..];
    } else {
      let c = rest.chars().next().unwrap();
      passes_tex |= TEX_CHARS.contains(&c);
      lit.push(c);
      rest = &rest[c.len_utf8()..];
    }
  }
  if !lit.is_empty() {
    segs.push(Seg { tok: None, text: lit });
  }
  (segs, passes_tex)
}

/// The concatenated plain text of a line.
fn line_text(line: &Line) -> String { line.iter().map(|s| s.text.as_str()).collect() }

/// Drop leading/trailing all-whitespace lines (in place).
fn strip_blank_edges(lines: &mut Vec<Line>) {
  while lines
    .first()
    .is_some_and(|l| line_text(l).trim().is_empty())
  {
    lines.remove(0);
  }
  while lines.last().is_some_and(|l| line_text(l).trim().is_empty()) {
    lines.pop();
  }
}

/// Normalized-plaincode key for a set of highlight lines: each line's trailing
/// whitespace trimmed, joined by `\n` (blank edges already stripped).
fn lines_key(lines: &[Line]) -> String {
  lines
    .iter()
    .map(|l| line_text(l).trim_end().to_string())
    .collect::<Vec<_>>()
    .join("\n")
}

/// Normalize a minted block's raw source body to the same key form: the first `gobble` characters of each line dropped
/// ([`Gobble`]; Python's `line[gobble:]` counts characters), then each line rstripped and the blank edge lines dropped.
fn normalize_source(text: &str, gobble: usize) -> String {
  let mut v: Vec<String> = text
    .split('\n')
    .map(|l| {
      l.chars()
        .skip(gobble)
        .collect::<String>()
        .trim_end()
        .to_string()
    })
    .collect();
  while v.first().is_some_and(|l| l.is_empty()) {
    v.remove(0);
  }
  while v.last().is_some_and(|l| l.is_empty()) {
    v.pop();
  }
  v.join("\n")
}

/// Extract the body of a highlight file → its lines: minted 3's `MintedVerbatim`, minted 2's `Verbatim`.
fn parse_highlight(text: &str) -> Option<Body> {
  let env = ["MintedVerbatim", "Verbatim"]
    .into_iter()
    .find(|env| text.contains(&s!("\\begin{{{env}}}")))?;
  let begin = text.find(&s!("\\begin{{{env}}}"))?;
  let body_start = text[begin..].find('\n')? + begin + 1;
  let end = text.rfind(&s!("\\end{{{env}}}"))?;
  if end < body_start {
    return None;
  }
  let mut passes_tex = false;
  let mut lines: Vec<Line> = text[body_start..end]
    .split('\n')
    .map(|line| {
      let (line, raw) = parse_line(line);
      passes_tex |= raw;
      line
    })
    .collect();
  strip_blank_edges(&mut lines);
  Some(Body {
    lines,
    passes_tex,
    minted3: false,
  })
}

/// Parse a style file into a `tokclass → Style` map: minted 3's `\@namedef{PYG@tok@<class>}`, minted 2's
/// `\expandafter\def\csname PYG@tok@<class>\endcsname`, before 2.6 with the prefix `PYG<style>`.
fn parse_styles(text: &str) -> HashMap<String, Style> {
  static NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\\@namedef\{|\\expandafter\\def\\csname )PYG[A-Za-z]*@tok@([A-Za-z0-9]+)(?:\}|\\endcsname)").unwrap()
  });
  static COLOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\textcolor\[rgb\]\{([0-9.,]+)\}").unwrap());
  let mut map: HashMap<String, Style> = HashMap::default();
  for line in text.lines() {
    if let Some(caps) = NAME_RE.captures(line) {
      let class = caps[1].to_string();
      let style = Style {
        rgb:    COLOR_RE.captures(line).map(|c| c[1].to_string()),
        bold:   line.contains(r"@bf=\textbf"),
        italic: line.contains(r"@it=\textit"),
      };
      map.insert(class, style);
    }
  }
  map
}

/// The directories minted reads its cache from, in order: the `cachedir` package option (the last one given),
/// expanded as minted does (minted.sty:177 `.estore in`; minted2.sty:73-74, then `\edef` at :886), an empty one the
/// current directory (minted.sty:448-451); else minted 2's default `_minted-<jobname>` (minted2.sty:67-71: the
/// jobname's ` `, `*` and `'` as `_`, `"` dropped) and minted 3's `_minted` (minted.sty:175). None under `cache=false`
/// (minted2.sty:66; minted.sty:283), the last `cache` option winning.
fn cache_dirs() -> Vec<String> {
  let mut cachedir: Option<String> = None;
  let mut cache = true;
  if let Some(options) = lookup_vecdeque("opt@minted.sty") {
    for option in options.iter() {
      let option = option.to_string();
      let (key, value) = option
        .split_once('=')
        .map_or((option.trim(), "true"), |(key, value)| {
          (key.trim(), value.trim())
        });
      match key {
        "cache" => cache = value != "false",
        "cachedir" => {
          match do_expand(mouth::tokenize(TeXString::assembled(value.to_string())).strip_braces()) {
            Ok(dir) => cachedir = Some(dir.to_string()),
            Err(_) => return Vec::new(),
          }
        },
        _ => {},
      }
    }
  }
  if !cache {
    return Vec::new();
  }
  if let Some(dir) = cachedir {
    return vec![dir.trim().to_string()];
  }
  let jobname: String = do_expand(Tokens!(T_CS!("\\jobname")))
    .map(|t| t.to_string())
    .unwrap_or_default()
    .chars()
    .filter(|&c| c != '"')
    .map(|c| {
      if matches!(c, ' ' | '*' | '\'') {
        '_'
      } else {
        c
      }
    })
    .collect();
  vec![s!("_minted-{jobname}"), s!("_minted")]
}

/// `file` in the cache directory `dir`.
fn in_dir(dir: &str, file: &str) -> String {
  match dir.trim_end_matches('/') {
    "" | "." => file.to_string(),
    dir => s!("{dir}/{file}"),
  }
}

/// The cap on one cache file read: 1 MiB, fifty times the largest body the census papers ship (19 KB, 2401.13034's
/// `listing1.pygtex`); a larger file is no highlight minted wrote for a listing of a paper.
const CACHE_FILE_CAP: u64 = 1 << 20;

/// The text of the cache file `path` when it is a regular file (a symlink followed, as `\input` follows one) of at
/// most [`CACHE_FILE_CAP`] bytes: a FIFO or a device never blocks the conversion. The file is opened without waiting
/// for a FIFO's writer and judged by what was opened, so no swap between a check and the open reaches the read.
fn read_cache_file(path: &Path) -> Option<String> {
  let mut options = std::fs::OpenOptions::new();
  options.read(true);
  #[cfg(unix)]
  {
    use std::os::unix::fs::OpenOptionsExt;
    options.custom_flags(libc::O_NONBLOCK);
  }
  let file = options.open(path).ok()?;
  let meta = file.metadata().ok()?;
  if !meta.is_file() || meta.len() > CACHE_FILE_CAP {
    return None;
  }
  let mut text = String::new();
  file.take(CACHE_FILE_CAP).read_to_string(&mut text).ok()?;
  Some(text)
}

/// The bodies of every `*.highlight.minted` (minted 3) and `*.pygtex` (minted 2) in `dir`, by normalized plaincode.
/// Two bodies of one plain code (another lexer or options) keep the first in the order minted 2's frozencache numbers
/// them (`listing2` before `listing10`), names of one length by name: the same pick on every host.
fn load_bodies(dir: &str) -> HashMap<String, Vec<Body>> {
  let mut by_plaincode: HashMap<String, Vec<Body>> = HashMap::default();
  let Ok(entries) = std::fs::read_dir(dir) else {
    return by_plaincode;
  };
  let mut entries: Vec<(String, std::path::PathBuf)> = entries
    .flatten()
    .map(|entry| {
      (
        entry.file_name().to_string_lossy().into_owned(),
        entry.path(),
      )
    })
    .filter(|(name, _)| name.ends_with(".highlight.minted") || name.ends_with(".pygtex"))
    .collect();
  entries.sort_by(|(a, _), (b, _)| (a.len(), a).cmp(&(b.len(), b)));
  for (name, path) in entries {
    if pathname::read_allowed(&path.to_string_lossy())
      && let Some(text) = read_cache_file(&path)
      && let Some(mut body) = parse_highlight(&text)
      && !body.lines.is_empty()
    {
      body.minted3 = name.ends_with(".highlight.minted");
      by_plaincode
        .entry(lines_key(&body.lines))
        .or_default()
        .push(body);
    }
  }
  by_plaincode
}

/// Load (and memoize) the cache for the current document and the Pygments style `style`: the first cache directory
/// ([`cache_dirs`]) holding `<style>.style.minted` (minted.sty:1231) or `<style>.pygstyle` (minted2.sty:507). Keyed on
/// the resolved style file, so repeated blocks reuse it and a different document or style reloads (the bodies are
/// kept per directory). `None` when no such style file is present.
fn load_cache(style: &str) -> Option<Rc<CacheData>> {
  let known = STYLE_PATHS.with(|paths| paths.borrow().get(style).cloned());
  let style_path = match known {
    Some(path) => path,
    None => {
      let path = cache_dirs().iter().find_map(|dir| {
        [s!("{style}.style.minted"), s!("{style}.pygstyle")]
          .iter()
          .find_map(|file| find_file(&in_dir(dir, file), None))
      });
      STYLE_PATHS.with(|paths| paths.borrow_mut().insert(style.to_string(), path.clone()));
      path
    },
  }?;
  let dir = Path::new(&style_path)
    .parent()?
    .to_string_lossy()
    .into_owned();

  let cached = CACHE.with(|c| c.borrow().clone());
  if let Some(cached) = cached.as_ref().filter(|d| d.style_path == style_path) {
    return Some(cached.clone());
  }

  let styles = parse_styles(&read_cache_file(Path::new(&style_path))?);
  let same_dir = cached.filter(|d| Path::new(&d.style_path).parent() == Some(Path::new(&dir)));
  let by_plaincode = match same_dir {
    Some(d) => d.by_plaincode.clone(),
    None => Rc::new(load_bodies(&dir)),
  };
  let data = Rc::new(CacheData {
    minted3: style_path.ends_with(".style.minted"),
    style_path,
    styles,
    by_plaincode,
  });
  CACHE.with(|c| *c.borrow_mut() = Some(data.clone()));
  Some(data)
}

/// The body of `code` that the cache's own minted wrote, else one the other minted wrote, each matched with that
/// minted's [`Gobble`]; `None` on a miss or when that body passes TeX ([`Body::passes_tex`]): the listings path typesets
/// an escape's TeX, which the body would show as code (2105.01632 `mathescape`, 2409.09376 `texcomments`).
fn find_body<'a>(cache: &'a CacheData, code: &str, gobble: Gobble) -> Option<&'a Body> {
  let body = [cache.minted3, !cache.minted3]
    .into_iter()
    .find_map(|minted3| {
      let columns = if minted3 {
        gobble.minted3
      } else {
        gobble.minted2
      };
      cache
        .by_plaincode
        .get(&normalize_source(code, columns))?
        .iter()
        .find(|body| body.minted3 == minted3)
    })?;
  (!body.passes_tex).then_some(body)
}

/// The columns cut from `code`, whose `escapeinside` is `pair`, as the cache shows them: those of the one minted
/// ([`Gobble`]) whose layout holds the code without its escapes' delimiters, as Pygments writes an escape
/// (pygments/formatters/latex.py `LatexEmbeddedLexer`). `None` when neither or both do.
pub fn cached_gobble(
  code: &str,
  style: &str,
  gobble: Gobble,
  (left, right): (char, char),
) -> Option<usize> {
  if gobble.minted2 == gobble.minted3 {
    return None;
  }
  let cache = load_cache(style)?;
  let held = |columns: usize, minted3: bool| {
    let mut rest = normalize_source(code, columns);
    let mut plain = String::new();
    while let Some((before, after)) = rest.split_once(left)
      && let Some((escape, after)) = after.split_once(right)
    {
      plain.extend([before, escape]);
      rest = after.to_string();
    }
    plain.push_str(&rest);
    (cache.by_plaincode.get(&normalize_source(&plain, 0)))
      .is_some_and(|bodies| bodies.iter().any(|body| body.minted3 == minted3))
  };
  match (held(gobble.minted2, false), held(gobble.minted3, true)) {
    (true, false) => Some(gobble.minted2),
    (false, true) => Some(gobble.minted3),
    _ => None,
  }
}

/// True when the current document's cache holds the style `style`.
pub fn cache_available(style: &str) -> bool { load_cache(style).is_some() }

/// Resolve a (possibly compound, e.g. `n+nf`, `l+m+mf`) token class to a style.
/// Mirrors `\PYG@toks`: each `+`-separated sub-class is applied in order — color
/// takes the LAST sub-class that sets one, bold/italic accumulate.
fn resolve_style(cache: &CacheData, tok: &Option<String>) -> Style {
  let mut st = Style::default();
  if let Some(t) = tok {
    for sub in t.split('+') {
      if let Some(s) = cache.styles.get(sub) {
        if s.rgb.is_some() {
          st.rgb = s.rgb.clone();
        }
        st.bold |= s.bold;
        st.italic |= s.italic;
      }
    }
  }
  st
}

/// Map a single code character to its emit tokens: a TeX-special char → listings' text-command escape
/// (`lst_char_mapping`, its quotes under `upquote`); everything else → a literal `OTHER` char (as the listings char path
/// does).
fn map_char(c: char, upquote: bool) -> Vec<Token> {
  let mut tmp = [0u8; 4];
  let ch = c.encode_utf8(&mut tmp);
  match lst_char_mapping(ch, upquote) {
    Some(cs) => vec![T_CS!(cs)],
    None => vec![T_OTHER!(ch)],
  }
}

/// Emit a run of `n` spaces as a `white-space:pre` group, exactly like the
/// listings space path (`\@listingGroup{ltx_lst_space}{ … }` with control-space
/// tokens that survive TeX space-collapsing).
fn emit_space_run(n: usize, out: &mut Vec<Token>) {
  out.push(T_CS!("\\@listingGroup"));
  out.push(T_BEGIN!());
  out.extend(ExplodeText!("ltx_lst_space"));
  out.push(T_END!());
  out.push(T_BEGIN!());
  for _ in 0..n {
    out.push(T_CS!(" "));
  }
  out.push(T_END!());
}

/// Emit the characters of a text run, wrapping maximal space runs in a
/// `ltx_lst_space` group so indentation and interior spacing are preserved
/// (`.ltx_listingline` is `white-space:nowrap`, which otherwise collapses runs).
fn emit_text(text: &str, upquote: bool, out: &mut Vec<Token>) {
  let mut chars = text.chars().peekable();
  while let Some(c) = chars.next() {
    if c == ' ' || c == '\t' {
      let mut n = 1usize;
      while matches!(chars.peek(), Some(' ') | Some('\t')) {
        chars.next();
        n += 1;
      }
      emit_space_run(n, out);
    } else {
      out.extend(map_char(c, upquote));
    }
  }
}

/// Wrap `inner` in `\cs{…}`.
fn wrap_cs(cs: &'static str, inner: Vec<Token>) -> Vec<Token> {
  let mut out = vec![T_CS!(cs), T_BEGIN!()];
  out.extend(inner);
  out.push(T_END!());
  out
}

/// Wrap `inner` in `\textcolor[rgb]{r,g,b}{…}`.
fn wrap_color(rgb: &str, inner: Vec<Token>) -> Vec<Token> {
  let mut out = vec![T_CS!("\\textcolor"), T_OTHER!("[")];
  out.extend(ExplodeText!("rgb"));
  out.push(T_OTHER!("]"));
  out.push(T_BEGIN!());
  out.extend(ExplodeText!(rgb));
  out.push(T_END!());
  out.push(T_BEGIN!());
  out.extend(inner);
  out.push(T_END!());
  out
}

/// Emit one segment: its text (with space runs preserved), wrapped in bold /
/// italic / color per its style. Order mirrors `\PYG@do`: color outside italic
/// outside bold. Pure-whitespace segments skip the style wrappers (a colored
/// space is invisible and only bloats the tree).
fn emit_seg(cache: &CacheData, seg: &Seg, upquote: bool, out: &mut Vec<Token>) {
  let mut inner = Vec::new();
  emit_text(&seg.text, upquote, &mut inner);
  if seg.text.trim().is_empty() {
    out.extend(inner);
    return;
  }
  let style = resolve_style(cache, &seg.tok);
  if style.bold {
    inner = wrap_cs("\\textbf", inner);
  }
  if style.italic {
    inner = wrap_cs("\\textit", inner);
  }
  if let Some(rgb) = style.rgb.as_ref() {
    inner = wrap_color(rgb, inner);
  }
  out.extend(inner);
}

/// Build the block body tokens for a set of highlighted lines, its quotes under `upquote`: numbered as the listings
/// scanner numbers the lines it reads (`\lx@lst@setnumber{<firstnumber>}`, then per line `\@lst@startline{<tags>}` …
/// `\@lst@endline`, `\lx@lst@stepnumber` between them), so `linenos` keeps its numbers (2103.00587).
fn build_block_body(cache: &CacheData, lines: &[Line], upquote: bool) -> Vec<Token> {
  let first = lst_first_number();
  let mut out = vec![
    T_CS!("\\lst@@@set@backgroundcolor"),
    T_CS!("\\lx@lst@setnumber"),
    T_BEGIN!(),
  ];
  out.extend(ExplodeText!(&first.to_string()));
  out.push(T_END!());
  for (number, line) in (first..).zip(lines) {
    if number > first {
      out.push(T_CS!("\\lx@lst@stepnumber"));
    }
    out.push(T_CS!("\\@lst@startline"));
    out.push(T_BEGIN!());
    out.extend(lst_line_number_tokens(number, line_text(line).is_empty()));
    out.push(T_END!());
    for seg in line {
      emit_seg(cache, seg, upquote, &mut out);
    }
    out.push(T_CS!("\\@lst@endline"));
  }
  out
}

/// If `raw_body` (a minted block's raw source body) matches a body of the cache holding the style `style`
/// (`find_body`), return the Pygments-colored block body tokens (to hand to
/// `listings_sty::lst_process_display_with`). Otherwise `None`.
pub fn colored_display_body(
  raw_body: &str,
  style: &str,
  upquote: bool,
  gobble: Gobble,
) -> Option<Vec<Token>> {
  // A body holds every line through the last non-blank one; a listing cut by `firstline`/`lastline` keeps the listings
  // path, which cuts it.
  let lines = raw_body
    .split('\n')
    .enumerate()
    .filter(|(_, line)| !line.trim().is_empty())
    .last()
    .map_or(0, |(last, _)| last + 1);
  if !lst_shows_lines(lines as i64) {
    return None;
  }
  let cache = load_cache(style)?;
  let body = find_body(&cache, raw_body, gobble)?;
  Some(build_block_body(&cache, &body.lines, upquote))
}

/// Inline body tokens for a `\mintinline` snippet in the style `style` (`find_body`), for use as the argument of
/// `\@listings@inline`: its Pygments-colored segments, lines joined by a space; `None` on a miss (the caller hands the
/// code to `\lstinline`).
pub fn inline_body(
  raw_code: &str,
  style: &str,
  upquote: bool,
  gobble: Gobble,
) -> Option<Vec<Token>> {
  let cache = load_cache(style)?;
  let body = find_body(&cache, raw_code, gobble)?;
  let mut out = Vec::new();
  for (i, line) in body.lines.iter().enumerate() {
    if i > 0 {
      out.push(T_CS!(" "));
    }
    for seg in line {
      emit_seg(&cache, seg, upquote, &mut out);
    }
  }
  Some(out)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse_line_handles_multibyte_utf8_after_pygz() {
    // Regression guard: `\PYGZ` followed by multi-byte UTF-8 must not panic on
    // byte-index slicing (`&after[..2]`).
    let (segs1, _) = parse_line(r"\PYGZ€foo");
    assert_eq!(segs1.len(), 1);
    assert_eq!(segs1[0].text, r"\PYGZ€foo");

    let (segs2, _) = parse_line(r"\PYGZaé");
    assert_eq!(segs2.len(), 1);
    assert_eq!(segs2[0].text, r"\PYGZaé");

    // Valid two-ASCII `\PYGZdl{}` still decodes to `$`.
    let (segs3, raw3) = parse_line(r"\PYGZdl{}x");
    assert_eq!(segs3.len(), 1);
    assert_eq!(segs3[0].text, "$x");
    assert!(!raw3);
  }

  #[test]
  fn parse_line_flags_the_tex_pygments_passed_through() {
    // An escaped `$`, `\`, brace or `_` is code; one Pygments left as is (a `mathescape`/`texcomments` comment, an
    // `escapeinside` pair) is TeX.
    let escaped = r"\PYG{l+s+s2}{\PYGZdq{}\PYGZdl{}x\PYGZdl{}\PYGZdq{}} \PYG{err}{/}\PYG{n+nb+bp}{\PYGZbs{}}\PYGZus{}";
    assert!(!parse_line(escaped).1);
    for raw in [
      r"\PYG{c+c1}{\PYGZsh{} $\alpha$}",
      r"\PYG{c+c1}{\PYGZsh{} x_1}",
      r"\PYG{n}{z} \PYG{c+c1}{\PYGZsh{} }$\gamma$",
      r"\PYG{n}{z} \textbf{b}",
    ] {
      assert!(parse_line(raw).1, "{raw}");
    }
  }

  #[test]
  fn normalize_source_drops_the_gobbled_columns() {
    assert_eq!(normalize_source("using X\n\n  end  \nx", 2), "ing X\n\nend");
    assert_eq!(normalize_source("αβγ x", 2), "γ x");
  }
}
