//! The fonts a MetaPost figure leaves to dvips and TeX.
//!
//! MetaPost sets text as `(S) cmmi10 9.96265 fshow`, in a font named by its TeX name, and holds the font only with
//! `prologues:=3`. With `prologues:=0` (its default) the file lists the names in `%*Font:` header comments, which dvips
//! reads to download the fonts and supply `fshow` (`finclude.pro`): Ghostscript alone stops at `/undefined in cmmi10`, and
//! the figure is missing (Perl LaTeXML's ImageMagick path fails the same way). With `:=1` and `:=2` the file binds each
//! name to a PostScript name, for which Ghostscript puts another font (0706.1004, 0912.5413, 1002.1097, 1012.3999).
//! pdfTeX reads the drawing alone, by `\font\temp=cmmi10 at 9.96265bp` (supp-pdf.mkii `\setMPfshowfont`), and so do we:
//! whatever `prologues` was, a copy of the figure binds each TeX name whose font it does not hold to the Type1 program
//! TeX Live's `pdftex.map` states, with the encoding, slant and width of its entry (1212.6641, 1506.05620, 1903.06016).
//! A font that cannot be had (a virtual one: 0905.3137, 0909.0252) draws nothing, with a Warning.
//! OXIDIZED_DESIGN #587; witnesses gr-qc0001079 (`foliation.ps`), math0102124 (`sch.13`).
use std::{
  collections::{HashMap, HashSet},
  path::{Path, PathBuf},
  sync::OnceLock,
};

/// The header comment dvips reads for a font a figure uses: `%*Font: <texname> <size> <designsize> <chars>`.
const FONT_COMMENT: &str = "%*Font:";

/// The header comment MetaPost signs every figure with.
const CREATOR_COMMENT: &str = "%%Creator: MetaPost";

/// How much of a PostScript file is read to look for these comments.
const HEADER_BYTES: u64 = 64 * 1024;

/// MetaPost's `fshow` for `prologues:=1` output (string, font name, size).
const FSHOW: &str = "/fshow {exch findfont exch scalefont setfont show} bind def\n";

/// A font whose every character draws nothing.
const EMPTY_FONT: &str = "/LX-none 8 dict dup begin /FontType 3 def /FontMatrix [.001 0 0 .001 0 0] def\n\
                          /FontBBox [0 0 0 0] def /Encoding 256 array 0 1 255 {1 index exch /.notdef put} for def\n\
                          /BuildChar {pop pop 0 0 setcharwidth} def end definefont pop\n";

/// What `pdftex.map` says of a TeX font: its Type1 program, the file that puts its glyphs at TeX's codes, and how the
/// letters are leaned and widened (texps.pro `SlantFont`, `ExtendFont`).
#[derive(Debug, PartialEq)]
struct MappedFont {
  program:  String,
  encoding: Option<String>,
  slant:    f32,
  extend:   f32,
}

/// A file of the host's TeX tree.
fn tree_file(name: &str) -> Option<Vec<u8>> {
  let path = latexml_core::util::pathname::kpsewhich(&[name])?;
  std::fs::read(path).ok()
}

/// The entries of `pdftex.map` by TeX name, read once; `None` without a TeX tree.
fn font_map() -> Option<&'static HashMap<&'static str, &'static str>> {
  static TEXT: OnceLock<String> = OnceLock::new();
  static MAP: OnceLock<HashMap<&str, &str>> = OnceLock::new();
  let map = MAP.get_or_init(|| {
    map_entries(TEXT.get_or_init(|| {
      tree_file("pdftex.map")
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
    }))
  });
  (!map.is_empty()).then_some(map)
}

/// The lines of a font map by the name each begins with; the first entry of a name counts.
fn map_entries(text: &str) -> HashMap<&str, &str> {
  let mut map = HashMap::new();
  for line in text.lines() {
    if let Some(name) = line.split_whitespace().next()
      && !name.starts_with(['%', '#', '*', ';'])
    {
      map.entry(name).or_insert(line);
    }
  }
  map
}

/// A map entry (`ptmro8r NimbusRomNo9L-Regu " .167 SlantFont TeXBase1Encoding ReEncodeFont " <8r.enc <utmr8a.pfb`), or
/// `None` where it names no `.pfb`, or asks for what we do not apply: its glyphs would stand at other codes.
fn parse_map_entry(line: &str) -> Option<MappedFont> {
  let (mut files, mut special) = (Vec::new(), Vec::new());
  for (i, part) in line.split('"').enumerate() {
    let words = part.split_whitespace();
    if i % 2 == 1 {
      special.extend(words);
    } else {
      files.extend(words.map(|w| w.trim_start_matches(['<', '['])));
    }
  }
  let file = |suffix: &str| {
    files
      .iter()
      .find(|f| f.ends_with(suffix))
      .map(|f| f.to_string())
  };
  let mut font = MappedFont {
    program:  file(".pfb")?,
    encoding: file(".enc"),
    slant:    0.0,
    extend:   1.0,
  };
  for step in special.chunks(2) {
    match step {
      [slant, "SlantFont"] => font.slant = slant.parse().ok()?,
      [extend, "ExtendFont"] => font.extend = extend.parse().ok()?,
      [_, "ReEncodeFont"] if font.encoding.is_some() => {},
      _ => return None,
    }
  }
  Some(font)
}

/// The glyph names of an `.enc` file as a PostScript array of 256, whatever the file calls its own: two may use one name.
fn encoding_array(enc: &str) -> Option<String> {
  let code: Vec<&str> = (enc.split(['\n', '\r']))
    .map(|line| line.split('%').next().unwrap_or_default())
    .collect();
  let code = code.join(" ");
  let (names, _) = code.split_once('[')?.1.split_once(']')?;
  let mut names: Vec<&str> = (names.split('/').skip(1))
    .map(|name| name.split_whitespace().next().unwrap_or(".notdef"))
    .collect();
  if names.is_empty() {
    return None;
  }
  names.resize(256, ".notdef");
  Some(format!("[/{}]", names.join("\n/")))
}

/// The `/FontName` a Type1 program defines itself as: some maps state another (`DANTE-Italic.pfb`).
fn program_name(program: &str) -> Option<&str> {
  let (_, rest) = program.split_once("/FontName")?;
  rest
    .trim_start()
    .strip_prefix('/')?
    .split_whitespace()
    .next()
}

/// The words of a PostScript text: `/` begins one and a brace is one, also with no space before it (`/FontName/CMR10`,
/// `/s{cmr10 20 fshow}def`).
fn words(text: &str) -> impl Iterator<Item = &str> {
  text.split_ascii_whitespace().flat_map(|mut rest| {
    std::iter::from_fn(move || {
      let end = if rest.starts_with(['{', '}']) {
        1
      } else {
        (rest.bytes().skip(1))
          .position(|b| matches!(b, b'/' | b'{' | b'}'))
          .map_or(rest.len(), |at| at + 1)
      };
      let (word, more) = rest.split_at(end);
      rest = more;
      (!word.is_empty()).then_some(word)
    })
  })
}

/// What a MetaPost figure says of its fonts, in the same words whatever `prologues` was.
#[derive(Default)]
struct FigureFonts<'a> {
  /// The TeX names of its `%*Font:` comments, which dvips reads, and of its drawing, each once.
  names:  Vec<&'a str>,
  /// The names of the comments.
  listed: HashSet<&'a str>,
  /// The names its drawing sets text in: `(S) futri8r 8.2491 fshow`, or a listed one that a procedure holds.
  used:   HashSet<&'a str>,
  /// The PostScript font its prolog makes a name: `/futri8r /Utopia-Italic def`.
  bound:  HashMap<&'a str, &'a str>,
  /// The font another is made of: `/X` of `/X fcp … /Y exch definefont`, by `/Y`.
  copies: HashMap<&'a str, &'a str>,
  /// The fonts it holds: by the `/FontName` of their programs (its `%%BeginResource:` comments may state others), and,
  /// where it calls `definefont`, each name that something is done with (`/Foo 8 dict …`, `/New /Old findfont … definefont`).
  held:   HashSet<&'a str>,
}

impl<'a> FigureFonts<'a> {
  /// How far a font is followed to the one it is made of: MetaPost makes one copy; an untrusted file may make a ring.
  const COPIES: usize = 4;

  fn read(figure: &'a str) -> Self {
    let mut fonts = FigureFonts::default();
    let header = (figure.split(['\n', '\r']))
      .take_while(|line| line.is_empty() || line.starts_with('%'))
      .filter_map(|line| line.strip_prefix(FONT_COMMENT));
    for name in header.filter_map(|font| font.split_ascii_whitespace().next()) {
      if fonts.listed.insert(name) {
        fonts.names.push(name);
      }
    }
    let words: Vec<&str> = words(figure).collect();
    let literal = |word: &'a str| word.strip_prefix('/');
    let (mut copied, mut keys, mut defines_fonts) = (None, HashSet::new(), false);
    for four in words.windows(4) {
      if let [text, name, _, "fshow"] = *four {
        // (`(three)cmr10 20 fshow` has no space)
        let (text, name) = match name.rsplit_once(')') {
          Some((_, name)) => (")", name),
          None => (text, name),
        };
        if text.ends_with(')') && !name.is_empty() {
          fonts.uses(name);
        }
      }
      if let [before, name, ..] = *four
        && before != FONT_COMMENT
        && fonts.listed.contains(name)
      {
        fonts.uses(name);
      }
      defines_fonts |= four[0] == "definefont";
      let (Some(name), next) = (literal(four[0]), four[1]) else {
        continue;
      };
      match (next, literal(next)) {
        (_, Some(font)) if name == "FontName" => {
          fonts.held.insert(font);
        },
        (_, Some(font)) if four[2] == "def" => {
          fonts.bound.insert(name, font);
        },
        ("fcp", _) => copied = Some(name),
        ("exch", _) if four[2] == "definefont" && copied.is_some() => {
          fonts.copies.extend(copied.take().map(|font| (name, font)));
        },
        ("def" | "findfont", _) => {},
        _ => {
          keys.insert(name);
        },
      }
    }
    if defines_fonts {
      fonts.held.extend(keys);
    }
    fonts
  }

  fn uses(&mut self, name: &'a str) {
    if self.used.insert(name) && !self.listed.contains(name) {
      self.names.push(name);
    }
  }

  /// The PostScript font the figure itself sets the TeX name `name` in, `name` where it binds none.
  fn own(&self, name: &'a str) -> &'a str { self.bound.get(name).copied().unwrap_or(name) }

  /// The font `name` is set in and those it is made of.
  fn chain(&self, name: &'a str) -> impl Iterator<Item = &'a str> {
    std::iter::successors(Some(self.own(name)), |font| self.copies.get(font).copied())
      .take(Self::COPIES)
  }

  /// The TeX names whose fonts the figure does not hold.
  fn wanted(&self) -> Vec<&'a str> {
    (self.names.iter().copied())
      .filter(|name| !self.chain(name).any(|font| self.held.contains(font)))
      .collect()
  }
}

/// Whether the PostScript file that begins with `head` is MetaPost's, or asks dvips for fonts as MetaPost's do.
fn leaves_fonts(head: &[u8]) -> bool {
  head.starts_with(b"%!")
    && (head.split(|b| matches!(b, b'\n' | b'\r')))
      .take_while(|line| line.is_empty() || line.starts_with(b"%"))
      .any(|line| {
        line.starts_with(FONT_COMMENT.as_bytes()) || line.starts_with(CREATOR_COMMENT.as_bytes())
      })
}

/// Where our fonts go in `figure`: past its own prolog and setup, which bind the same names (`prologues:=1`, `:=2`), so
/// before its page, else before `%%EndProlog`, else after the header comments.
fn fonts_place(figure: &[u8]) -> usize {
  let mut prolog_end = None;
  let mut header_end = None;
  let mut at = 0;
  for line in figure.split_inclusive(|b| matches!(b, b'\n' | b'\r')) {
    if line.starts_with(b"%%Page:") {
      return at;
    }
    if line.starts_with(b"%%EndProlog") {
      prolog_end.get_or_insert(at);
    }
    if !line.starts_with(b"%") && !matches!(line, b"\n" | b"\r") {
      header_end.get_or_insert(at);
    }
    at += line.len();
  }
  prolog_end.or(header_end).unwrap_or(at)
}

/// A `.pfb` font program as the PFA text PostScript reads inline: ASCII segments as they are, binary (eexec)
/// segments as hex (PFB segment headers: 0x80, type 1 ASCII / 2 binary / 3 end, 4-byte little-endian length).
fn pfb_to_pfa(bytes: &[u8]) -> Option<String> {
  let mut out = String::new();
  let mut at = 0;
  while at < bytes.len() {
    if bytes[at] != 0x80 || at + 2 > bytes.len() {
      return None;
    }
    let kind = bytes[at + 1];
    if kind == 3 {
      break;
    }
    let len_bytes = bytes.get(at + 2..at + 6)?;
    let len = u32::from_le_bytes([len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3]]) as usize;
    let segment = bytes.get(at + 6..at + 6 + len)?;
    match kind {
      1 => out.push_str(&String::from_utf8_lossy(segment).replace('\r', "\n")),
      2 => {
        for (i, b) in segment.iter().enumerate() {
          out.push_str(&format!("{b:02x}"));
          if i % 32 == 31 {
            out.push('\n');
          }
        }
        out.push('\n');
      },
      _ => return None,
    }
    at += 6 + len;
  }
  Some(out)
}

/// The PostScript that binds the TeX name `name` to a font of its own, made of the program its map entry names: two TeX
/// fonts may share one program (`ptmr8r`, `ptmro8r`), and two programs one `/FontName`. `loaded` holds the programs
/// the prolog has already.
fn font_code(name: &str, entry: &str, loaded: &mut Vec<String>) -> Option<String> {
  let font = parse_map_entry(entry)?;
  let encoding = match &font.encoding {
    Some(file) => Some(encoding_array(&String::from_utf8_lossy(&tree_file(file)?))?),
    None => None,
  };
  let file = font.program;
  let mut code = String::new();
  if !loaded.contains(&file) {
    let program = pfb_to_pfa(&tree_file(&file)?)?;
    code = format!(
      "{program}\n/LX-{file} /{} findfont def\n",
      program_name(&program)?
    );
  }
  // (a changed font may not keep the identity by which an interpreter caches the glyphs of the first)
  code.push_str(&format!(
    "/LX-{name} LX-{file} dup length dict begin\n{{1 index dup /FID eq exch dup /UniqueID eq exch /XUID eq or or \
     {{pop pop}} {{def}} ifelse}} forall\n"
  ));
  if let Some(encoding) = encoding {
    code.push_str(&format!("/Encoding {encoding} def\n"));
  }
  if (font.extend, font.slant) != (1.0, 0.0) {
    code.push_str(&format!(
      "/FontMatrix FontMatrix [{} 0 {} 1 0 0] matrix concatmatrix def\n",
      font.extend, font.slant
    ));
  }
  code.push_str(&format!(
    "currentdict end definefont pop\n/{name} /LX-{name} def\n"
  ));
  loaded.push(file);
  Some(code)
}

/// Whether the PostScript `figure` holds the name `/name`, which only a definition of its own writes so.
fn defines(figure: &[u8], name: &str) -> bool {
  let name = format!("/{name}");
  figure.windows(name.len() + 1).any(|w| {
    w.starts_with(name.as_bytes())
      && matches!(
        w[name.len()],
        b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'/' | b'[' | b'(' | b'<' | b'%'
      )
  })
}

/// The PostScript that binds the TeX names `wanted` of a figure to their fonts, with `fshow` unless the figure defines its
/// own, and the names whose fonts cannot be had: these draw nothing, so the drawing and its other labels are kept and no
/// label shows another font's glyphs. `None` without a font map.
fn download_prolog<'a>(
  fonts: &FigureFonts<'a>,
  wanted: &[&'a str],
  figure: &[u8],
) -> Option<(String, Vec<&'a str>)> {
  let map = font_map()?;
  let mut prolog = String::from("%%BeginProcSet: latexml-dvips-fonts\n");
  let (mut loaded, mut unmapped) = (Vec::new(), Vec::new());
  for name in wanted {
    match (map.get(name)).and_then(|entry| font_code(name, entry, &mut loaded)) {
      Some(code) => prolog.push_str(&code),
      None => unmapped.push((*name, fonts.chain(name).last().unwrap_or(name))),
    }
  }
  // A font of Ghostscript's own (Times-Roman) is drawn as the figure has it.
  let asked: Vec<&str> = unmapped.iter().map(|(_, font)| *font).collect();
  let had = crate::graphics::Graphics::ghostscript_has(&asked);
  if had.contains(&false) {
    prolog.push_str(EMPTY_FONT);
  }
  let mut missing = Vec::new();
  for ((name, _), had) in unmapped.iter().zip(had) {
    let font = if had { fonts.own(name) } else { "LX-none" };
    prolog.push_str(&format!("/{name} /{font} def\n"));
    if !had {
      missing.push(*name);
    }
  }
  if !defines(figure, "fshow") {
    prolog.push_str(FSHOW);
  }
  prolog.push_str("%%EndProcSet\n");
  Some((prolog, missing))
}

/// The font names of a file as a message shows them: the first few, each cut short and without control characters.
fn shown(names: &[&str]) -> String {
  const NAMES: usize = 8;
  let short = |name: &&str| -> String {
    let mut chars = name.chars().filter(|c| !c.is_control());
    let mut short: String = chars.by_ref().take(40).collect();
    if chars.next().is_some() {
      short.push('…');
    }
    short
  };
  let mut list: Vec<String> = names.iter().take(NAMES).map(short).collect();
  if names.len() > NAMES {
    list.push(format!("{} more", names.len() - NAMES));
  }
  list.join(", ")
}

/// A converted figure's temporary copy, removed when dropped (on every return and unwinding panic)
/// and registered with `watchdog::remove_on_exit` so timeouts, OOM exits, aborting panics, and
/// interrupt signals remove it as well.
pub(crate) struct FontCopy {
  path:                  PathBuf,
  /// Whether a font cannot be had, so that text is left out of the picture.
  pub(crate) lacks_font: bool,
  _on_exit:              latexml_core::watchdog::RemoveOnExit,
}

impl FontCopy {
  fn create(path: PathBuf, bytes: &[u8]) -> Option<Self> {
    let on_exit = latexml_core::watchdog::remove_on_exit(&path);
    let copy = FontCopy {
      path,
      lacks_font: false,
      _on_exit: on_exit,
    };
    std::fs::write(&copy.path, bytes).ok()?;
    Some(copy)
  }

  pub(crate) fn path(&self) -> &Path { &self.path }
}

impl Drop for FontCopy {
  fn drop(&mut self) { let _ = std::fs::remove_file(&self.path); }
}

/// A copy of the PostScript file `source`, beside `dest`, holding the fonts its text needs and it does not hold: `None`
/// when it needs none, is not MetaPost's, or there is no font map. Dropping the copy removes it.
pub(crate) fn with_downloaded_fonts(source: &str, dest: &str) -> Option<FontCopy> {
  // Only the header is read for the check; a MetaPost figure is read whole.
  let mut head = Vec::new();
  std::io::Read::read_to_end(
    &mut std::io::Read::take(std::fs::File::open(source).ok()?, HEADER_BYTES),
    &mut head,
  )
  .ok()?;
  if !leaves_fonts(&head) {
    return None;
  }
  let bytes = std::fs::read(source).ok()?;
  let text = String::from_utf8_lossy(&bytes);
  let fonts = FigureFonts::read(&text);
  let wanted = fonts.wanted();
  if wanted.is_empty() {
    return None;
  }
  let (prolog, mut missing) = download_prolog(&fonts, &wanted, &bytes)?;
  // (a font that the header lists and no text uses is no loss)
  missing.retain(|name| fonts.used.contains(name));
  let insert_at = fonts_place(&bytes);
  if !missing.is_empty() {
    Warn!(
      "imageprocessing",
      "missing_font",
      "Graphics: the text {} sets in {} is left out of its image: no usable Type 1 font for it by pdftex.map",
      source,
      shown(&missing)
    );
  }
  let parent = Path::new(dest).parent().unwrap_or_else(|| Path::new("."));
  let stem = Path::new(dest)
    .file_stem()
    .and_then(|s| s.to_str())
    .unwrap_or("figure");
  static NEXT_FONT_COPY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
  let seq = NEXT_FONT_COPY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
  let copy = parent.join(format!(".{stem}.{}-{seq}.fonts.eps", std::process::id()));
  let mut out = Vec::with_capacity(bytes.len() + prolog.len());
  out.extend_from_slice(&bytes[..insert_at]);
  out.extend_from_slice(prolog.as_bytes());
  out.extend_from_slice(&bytes[insert_at..]);
  let mut copy = FontCopy::create(copy, &out)?;
  copy.lacks_font = !missing.is_empty();
  Some(copy)
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The names come from the drawing, and a font the figure holds is found by the `/FontName` of its program through the
  /// figure's own bindings (MetaPost 2.11 states another name in `%%BeginResource:`).
  #[test]
  fn the_fonts_a_figure_wants_are_read_from_its_drawing() {
    let wanted = |figure: &str| FigureFonts::read(figure).wanted().join(" ");
    let drawing = "0 0 moveto\n(S\\040\\() futri8r 8.2491 fshow\n(r s)\n cmmi10 6 fshow\n(S) futri8r 5 fshow\n\
                   (V) ptmri 6 fshow\nshowpage\n%%EOF\n";
    assert_eq!(wanted(drawing), "futri8r cmmi10 ptmri");
    let bound = " /futri8r /Utopia-Italic def\n /cmmi10 /CMMI10 def\n /ptmri /ptmri def\n\
                 /fshow {exch findfont exch scalefont setfont show}bind def\n";
    assert_eq!(wanted(&format!("{bound}{drawing}")), "futri8r cmmi10 ptmri");
    let holds = "%%BeginResource: font KNJFED-CMMI10\n/FontName /QOAPGB-CMMI10 def\n%%EndResource\n\
                 /FontName /XHQDKX-Utopia-Regular def\n /cmmi10 /QOAPGB-CMMI10 def\n /XHQDKX-Utopia-Regular fcp\n\
                 /Encoding TeXBase1Encoding def 167 SlantFont currentdict end\n\
                 /XHQDKX-Utopia-Regular-Slant_167 exch definefont pop\n\
                 /futri8r /XHQDKX-Utopia-Regular-Slant_167 def\n /ptmri /ptmri def\n";
    assert_eq!(wanted(&format!("{holds}{drawing}")), "ptmri");
    // The forms without a space, and dvips's list: a procedure may set the text (`(macro) s`).
    let close = "%!PS\n%*Font: cmr7 7 7 20:f\n%*Font: cmr8 7 7 20:f\n/s{cmr7 20 fshow}def\n\
                 /FontName/CMSY10 def/cmsy10/CMSY10 def\n(a)cmsy10 9 fshow\n(b)cmex10 9 fshow\n(macro) s\n";
    assert_eq!(wanted(close), "cmr7 cmr8 cmex10");
    let fonts = FigureFonts::read(close);
    assert!(fonts.used.contains("cmr7") && !fonts.used.contains("cmr8"));
  }

  /// An untrusted figure may bind its names in a ring, and hold any bytes in them: a font is followed a few steps, and a
  /// message shows a few names, cut short.
  #[test]
  fn a_ring_of_fonts_ends_and_a_message_stays_short() {
    let figure: String = (0..50)
      .map(|i| {
        let next = (i + 1) % 50;
        format!("/n{i} /n{next} def\n/n{next} fcp\n/n{i} exch definefont pop\n(a) n{i} 9 fshow\n")
      })
      .collect();
    let fonts = FigureFonts::read(&figure);
    assert_eq!(fonts.copies.len(), 50);
    assert_eq!(fonts.names.len(), 50);
    assert!((fonts.names.iter()).all(|name| fonts.chain(name).count() <= FigureFonts::COPIES));
    assert_eq!(shown(&["ptmri", "a\u{1b}[31mb"]), "ptmri, a[31mb");
    assert_eq!(
      shown(&["x".repeat(99).as_str()]),
      format!("{}…", "x".repeat(40))
    );
    assert!(shown(&["n"; 60_000]).ends_with("n, 59992 more"));
  }

  /// Ours are bound past the figure's own prolog and setup, which bind the same names.
  #[test]
  fn the_fonts_go_before_the_page() {
    let rest = |figure: &str| figure[fonts_place(figure.as_bytes())..].to_string();
    for figure in [
      "%!PS\n%*Font: cmr10\n%%EndProlog\n|%%Page: 1 1\nshowpage\n",
      "%!PS\n%%EndProlog\n%%BeginSetup\n /cmr10 /CMR10 def\n%%EndSetup\n|%%Page: 1 1\nshowpage\n",
      "%!PS\r%%EndProlog\r|%%Page: 1 1\rshowpage\r",
      "%!PS\n|%%EndProlog\nshowpage\n",
      "%!PS\n%%Pages: 1\n|0 0 moveto\n",
    ] {
      let (_, after) = figure.split_once('|').unwrap();
      assert_eq!(rest(&figure.replace('|', "")), after);
    }
    // Only a figure of MetaPost's is read past its header.
    assert!(leaves_fonts(b"%!PS\r\n%%Creator: MetaPost 0.993\r\n"));
    assert!(!leaves_fonts(
      b"%!PS\n%%Creator: gnuplot\n/f {\n%%Creator: MetaPost\n"
    ));
  }

  #[test]
  fn a_map_entry_states_program_encoding_slant_and_width() {
    let font = |program: &str, encoding: Option<&str>, slant, extend| {
      Some(MappedFont {
        program: program.to_string(),
        encoding: encoding.map(str::to_string),
        slant,
        extend,
      })
    };
    let map = map_entries(
      "% comment\ncmmi10 CMMI10 <cmmi10.pfb\ncmmi10 Other <other.pfb\n\
       ptmr8r NimbusRomNo9L-Regu \" TeXBase1Encoding ReEncodeFont \" <8r.enc <utmr8a.pfb\n\
       jkpbxsl8r Kp-Medium \" TeXBase1Encoding ReEncodeFont 1.125 ExtendFont 0.167 SlantFont \" <8r.enc <jkpbn8a.pfb\n\
       t1x \" Enc ReEncodeFont \" <[ a.enc <<b.pfb\n",
    );
    assert_eq!(map.len(), 4);
    let read = |name| parse_map_entry(map[name]);
    assert_eq!(read("cmmi10"), font("cmmi10.pfb", None, 0.0, 1.0));
    assert_eq!(read("ptmr8r"), font("utmr8a.pfb", Some("8r.enc"), 0.0, 1.0));
    assert_eq!(
      read("jkpbxsl8r"),
      font("jkpbn8a.pfb", Some("8r.enc"), 0.167, 1.125)
    );
    assert_eq!(read("t1x"), font("b.pfb", Some("a.enc"), 0.0, 1.0));
    // No Type1 program, no file for the encoding, a step we do not know: no font, never one with glyphs at other codes.
    for entry in [
      "zpzdr-reversed ZapfDingbats",
      "Arvo-Bold-tlf-ot1 Arvo-Bold \" AutoEnc_z ReEncodeFont \" <[a_zmrji7.enc <Arvo-Bold.ttf",
      "x X \" XEncoding ReEncodeFont \" <x.pfb",
      "x X \" 2 TurnFont \" <x.pfb",
    ] {
      assert_eq!(parse_map_entry(entry), None, "{entry}");
    }
  }

  /// The names count, not the array's own (two files may call it the same), nor a comment.
  #[test]
  fn an_encoding_is_read_by_its_glyph_names() {
    let array = encoding_array(
      "% /Old [ /x ] def\n/EncA [ % 0x00\n /.notdef/eacute\n /fi % [ligature]\n] def\n",
    )
    .unwrap();
    assert!(
      array.starts_with("[/.notdef\n/eacute\n/fi\n/.notdef\n"),
      "{array}"
    );
    assert_eq!(array.matches('/').count(), 256);
    assert_eq!(encoding_array("% nothing\n"), None);
  }

  #[test]
  fn pfb_segments_become_pfa_text() {
    let mut pfb = vec![0x80, 1, 4, 0, 0, 0];
    pfb.extend_from_slice(b"%!a\n");
    pfb.extend_from_slice(&[0x80, 2, 2, 0, 0, 0, 0xab, 0x01]);
    pfb.extend_from_slice(&[0x80, 3]);
    assert_eq!(pfb_to_pfa(&pfb).as_deref(), Some("%!a\nab01\n"));
  }
  /// A MetaPost figure (`prologues:=0`, gr-qc0001079 `foliation.ps`) gets, before its page, the program of each font its
  /// drawing names, its TeX name bound to the font, and `fshow`; the original stays untouched.
  #[test]
  fn metapost_figure_gets_the_fonts_dvips_would_download() {
    let dir = std::env::temp_dir().join(format!("lx_mpfonts_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("fig.1");
    let figure = "%!PS\n%%BoundingBox: -1 -1 20 12\n%%Creator: MetaPost\n%%Pages: 1\n\
                  %*Font: cmmi10 9.96265 9.96265 53:a\n%*Font: cmr5 4.98132 4.98132 31:c\n%%EndProlog\n%%Page: 1 1\n\
                  0 0 moveto\n(S) cmmi10 9.96265 fshow\n(1) cmr5 4.98132 fshow\nshowpage\n%%EOF\n";
    std::fs::write(&source, figure).unwrap();
    let dest = dir.join("fig.png");
    let copy = with_downloaded_fonts(source.to_str().unwrap(), dest.to_str().unwrap())
      .expect("cmmi10 and cmr5 are found through pdftex.map");
    let text = String::from_utf8_lossy(&std::fs::read(copy.path()).unwrap()).into_owned();
    let prolog_at = text.find("%%BeginProcSet: latexml-dvips-fonts").unwrap();
    let page_at = text.find("%%Page:").unwrap();
    assert!(
      text.starts_with("%!PS\n%%BoundingBox: -1 -1 20 12\n"),
      "{text}"
    );
    assert!(prolog_at < page_at, "{text}");
    assert_eq!(text.matches("currentfile eexec").count(), 2);
    assert!(text.contains("/FontName /CMMI10 def"));
    assert!(text.contains("/LX-cmmi10.pfb /CMMI10 findfont def\n"));
    assert!(text.contains("/cmmi10 /LX-cmmi10 def\n"));
    assert!(text.contains("/cmr5 /LX-cmr5 def\n"));
    assert!(text.contains(FSHOW));
    assert!(text.ends_with("(S) cmmi10 9.96265 fshow\n(1) cmr5 4.98132 fshow\nshowpage\n%%EOF\n"));
    assert_eq!(std::fs::read_to_string(&source).unwrap(), figure);
    let copy_path = copy.path().to_path_buf();
    drop(copy);
    assert!(!copy_path.exists());
    // A figure with no `%*Font:` comments, or one that is not PostScript, is converted as it is.
    std::fs::write(
      &source,
      "%!PS\n%%BoundingBox: 0 0 1 1\n%%EndProlog\nshowpage\n",
    )
    .unwrap();
    assert!(with_downloaded_fonts(source.to_str().unwrap(), dest.to_str().unwrap()).is_none());
    std::fs::write(
      &source,
      "\\documentstyle{article}\n%*Font: cmmi10 9.96 9.96 53:a\n",
    )
    .unwrap();
    assert!(with_downloaded_fonts(source.to_str().unwrap(), dest.to_str().unwrap()).is_none());
    let _ = std::fs::remove_dir_all(&dir);
  }

  /// A MetaPost figure of 200 x 60 bp whose header lists `fonts` and whose page is `body`.
  fn metapost(fonts: &[&str], body: &str) -> String {
    let fonts: String = (fonts.iter())
      .map(|f| format!("%*Font: {f} 9.96265 9.96265 41:8\n"))
      .collect();
    format!(
      "%!PS\n%%BoundingBox: 0 0 200 60\n%%Creator: MetaPost\n{fonts}%%BeginProlog\n%%EndProlog\n%%Page: 1 1\n\
       newpath 0 2 moveto 200 2 lineto stroke\n{body}showpage\n%%EOF\n"
    )
  }

  /// What Ghostscript draws of the PostScript `text`, its fonts added as for a figure of a page where `fonts` asks so.
  fn drawn(text: &str, fonts: bool) -> Vec<u8> {
    let dir = tempfile::tempdir().expect("tempdir");
    let source = dir.path().join("fig.mps");
    let image = dir.path().join("fig.pgm");
    std::fs::write(&source, text).unwrap();
    let copy = fonts.then(|| {
      with_downloaded_fonts(source.to_str().unwrap(), image.to_str().unwrap())
        .expect("a copy that holds the fonts")
    });
    let out = std::process::Command::new("gs")
      .args([
        "-q",
        "-dNOPAUSE",
        "-dBATCH",
        "-dSAFER",
        "-sDEVICE=pgmraw",
        "-r144",
        "-g400x120",
      ])
      .arg(format!("-sOutputFile={}", image.display()))
      .arg(copy.as_ref().map_or(source.as_path(), |copy| copy.path()))
      .output()
      .expect("gs");
    assert!(
      out.status.success(),
      "{}",
      String::from_utf8_lossy(&out.stdout)
    );
    std::fs::read(&image).unwrap()
  }

  /// Whether Ghostscript and the files `needed` of the TeX tree are here; a test without them says so and passes.
  fn can_draw(needed: &[&str]) -> bool {
    use latexml_core::util::{pathname::kpsewhich, test_skip::skip_this};
    if std::process::Command::new("gs")
      .arg("--version")
      .output()
      .is_err()
    {
      skip_this("no Ghostscript");
      return false;
    }
    match needed.iter().find(|file| kpsewhich(&[file]).is_none()) {
      Some(file) => {
        skip_this(&format!("no {file}"));
        false
      },
      None => true,
    }
  }

  /// A label in a font the map re-encodes, slants or narrows shows the glyphs TeX shows, each TeX name its own though
  /// two share one program: here against the glyphs asked for by name, in the matrix the entry states.
  /// Witnesses 1212.6641, 1506.05620, 1903.06016, 0808.2256, 0910.3085.
  #[test]
  fn a_re_encoded_or_slanted_label_shows_the_glyphs_of_its_map_entry() {
    if !can_draw(&["pdftex.map", "8r.enc", "utmr8a.pfb", "ucrr8a.pfb"]) {
      return;
    }
    let ours = drawn(
      &metapost(
        &["ptmr8r", "ptmro8r", "pcrr8rn"],
        "5 15 moveto (A\\351\\337\\227) ptmr8r 30 fshow\n75 15 moveto (\\351) ptmro8r 30 fshow\n\
         100 15 moveto (A) ptmr8r 30 fshow\n130 15 moveto (\\351m) pcrr8rn 30 fshow\n",
      ),
      true,
    );
    let program = |file| pfb_to_pfa(&tree_file(file).unwrap()).unwrap();
    let by_name = metapost(
      &[],
      "/T /NimbusRomNo9L-Regu findfont def /C /NimbusMonL-Regu findfont def\n\
       5 15 moveto T 30 scalefont setfont /A glyphshow /eacute glyphshow /germandbls glyphshow /emdash glyphshow\n\
       75 15 moveto T [30 0 5.01 30 0 0] makefont setfont /eacute glyphshow\n\
       100 15 moveto T 30 scalefont setfont /A glyphshow\n\
       130 15 moveto C [25.5 0 0 30 0 0] makefont setfont /eacute glyphshow /m glyphshow\n",
    )
    .replace(
      "%%EndProlog\n",
      &format!(
        "{}\n{}\n%%EndProlog\n",
        program("utmr8a.pfb"),
        program("ucrr8a.pfb")
      ),
    );
    assert!(ours == drawn(&by_name, false), "other glyphs are drawn");
  }

  /// A font that cannot be had (`ptmri` is a virtual font) costs its own labels, with one Warning that names it: the
  /// drawing and the other labels stay, and no other font's glyphs stand in. Witnesses 0905.3137, 0909.0252, 1404.4757.
  #[test]
  fn a_font_that_cannot_be_had_costs_its_own_labels_only() {
    if !can_draw(&["pdftex.map", "cmmi10.pfb"]) {
      return;
    }
    let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
    log::set_max_level(log::LevelFilter::Info);
    let kept = "100 15 moveto (S) cmmi10 30 fshow\n";
    let lost = "5 15 moveto (Velo) ptmri 30 fshow\n(c) nosuchfont 30 fshow\n";
    let fonts = ["ptmri", "cmmi10", "nosuchfont"];
    latexml_core::util::logger::bind_log();
    let ours = drawn(&metapost(&fonts, &format!("{lost}{kept}{lost}")), true);
    let log = latexml_core::util::logger::flush_log();
    assert_eq!(log.matches("Warning:").count(), 1, "{log}");
    assert!(
      log.contains("Warning:imageprocessing:missing_font")
        && log.contains(" in ptmri, nosuchfont "),
      "{log}"
    );
    assert!(ours == drawn(&metapost(&["cmmi10"], kept), true));
    assert!(ours != drawn(&metapost(&[], ""), false));
    // Nor does Ghostscript's Courier, where the figure binds the name (`prologues:=1`, `:=2`, `:=3`; mpost 2.11).
    let velo = |to: &str| {
      let velo = format!("5 15 moveto (Velo) ptmri 30 fshow\n{kept}");
      metapost(&["cmmi10"], &velo)
        .replace("%%EndProlog", &format!("/ptmri {to} def\n%%EndProlog\n"))
    };
    assert!(drawn(&velo("/ptmri"), true) == drawn(&metapost(&["cmmi10"], kept), true));
    // A font of Ghostscript's own stays as the figure has it, and no word is lost.
    latexml_core::util::logger::bind_log();
    let ours = drawn(&velo("/Times-Italic"), true);
    assert_eq!(latexml_core::util::logger::flush_log(), "");
    let same =
      format!("/Times-Italic findfont 30 scalefont setfont 5 15 moveto (Velo) show\n{kept}");
    assert!(ours == drawn(&metapost(&["cmmi10"], &same), true));
  }

  /// Each label whose font the figure can show is shown, with no Warning: one that Ghostscript has, bound to itself or not
  /// at all; one the figure makes by `definefont`, or holds as `/FontName/X`; one that only dvips's list names, its text
  /// set by a procedure. Seen in the picture: ink where each label stands.
  #[test]
  fn a_label_whose_font_the_figure_can_show_is_never_left_out() {
    if !can_draw(&["pdftex.map", "cmmi10.pfb", "cmsy7.pfb"]) {
      return;
    }
    let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
    log::set_max_level(log::LevelFilter::Info);
    let program = pfb_to_pfa(&tree_file("cmsy7.pfb").unwrap()).unwrap();
    let program = program.replace("/FontName /CMSY7 def", "/FontName/CMSY7 def");
    assert!(program.contains("/FontName/CMSY7 def"));
    let boxes = "/Foo 8 dict dup begin /FontType 3 def /FontMatrix [.001 0 0 .001 0 0] def /FontBBox [0 0 0 0] def\n\
                 /Encoding 256 array 0 1 255 {1 index exch /A put} for def\n\
                 /BuildChar {pop pop 600 0 setcharwidth 50 0 400 600 rectfill} def end definefont pop\n";
    let reencoded = "/reenc {findfont dup length dict begin {1 index /FID ne {def} {pop pop} ifelse} forall\n\
                     /Encoding ISOLatin1Encoding def currentdict end definefont pop} def\n/Mine /Times-Roman reenc\n\
                     /Wide/Times-Roman findfont [1.2 0 0 1 0 0] makefont definefont pop\n/Mine /Mine def\n/Wide /Wide def\n";
    let prolog = format!(
      "{program}\n{boxes}{reencoded}/Times-Roman /Times-Roman def\n/foo /Foo def\n/held /CMSY7 def\n\
       /s {{cmmi10 20 fshow}} def\n/fshow {{exch findfont exch scalefont setfont show}} bind def\n%%EndProlog\n"
    );
    let figure = metapost(
      &["cmmi10"],
      "5 15 moveto (T) Times-Roman 20 fshow\n33 15 moveto (H) Helvetica 20 fshow\n\
       61 15 moveto (f) foo 20 fshow\n89 15 moveto (N) held 20 fshow\n117 15 moveto (S) s\n\
       145 15 moveto (\\351) Mine 20 fshow\n173 15 moveto (W) Wide 20 fshow\n",
    )
    .replace("%%EndProlog\n", &prolog);
    latexml_core::util::logger::bind_log();
    let image = drawn(&figure, true);
    let warnings = latexml_core::util::logger::flush_log();
    let pixels = &image[image.len() - 400 * 120..];
    let inked = |x: usize| {
      (20..90).any(|y| {
        pixels[y * 400 + 2 * x..y * 400 + 2 * x + 50]
          .iter()
          .any(|&p| p < 99)
      })
    };
    let labels = [5, 33, 61, 89, 117, 145, 173].map(inked);
    assert_eq!(
      labels, [true; 7],
      "Times-Roman, Helvetica, foo, held, cmmi10, Mine, Wide"
    );
    assert_eq!(warnings, "");
  }

  /// A figure of `prologues:=1` or `:=2` shows the letters that the same drawing shows with `:=0`, those of its TeX names,
  /// not of what it binds them to. Witnesses 0706.1004, 0912.5413 (`:=1`), 1002.1097, 1012.3999 (`:=2`).
  #[test]
  fn a_figure_shows_the_fonts_of_its_tex_names_whatever_prologues_was() {
    let needed = [
      "pdftex.map",
      "8r.enc",
      "utmr8a.pfb",
      "cmmi10.pfb",
      "cmsy7.pfb",
    ];
    if !can_draw(&needed) {
      return;
    }
    let body = "5 15 moveto (;\\013) cmmi10 30 fshow\n60 15 moveto (0N) cmsy7 30 fshow\n\
                120 15 moveto (\\351) ptmr8r 30 fshow\n150 15 moveto (\\351) ptmro8r 30 fshow\n";
    let fshow = "/fshow {exch findfont exch scalefont setfont show}bind def\n";
    let symbols = " /cmmi10 /CMMI10 def\n /cmsy7 /CMSY7 def\n";
    let one = metapost(&[], body).replace(
      "%%EndProlog\n",
      &format!(
        "{symbols} /ptmr8r /NimbusRomNo9L-Regu def\n /ptmro8r /NimbusRomNo9L-Regu def\n{fshow}%%EndProlog\n"
      ),
    );
    let two = metapost(&[], body).replace(
      "%%EndProlog\n",
      &format!(
        "{fshow}/fcp{{findfont dup length dict begin{{1 index/FID ne{{def}}{{pop pop}}ifelse}}forall}}bind def\n\
         %%EndProlog\n%%BeginSetup\n{symbols} /NimbusRomNo9L-Regu fcp\n\
         /Encoding ISOLatin1Encoding def currentdict end\n /NimbusRomNo9L-Regu-X exch definefont pop\n\
         /ptmr8r /NimbusRomNo9L-Regu-X def\n /ptmro8r /NimbusRomNo9L-Regu-X def\n%%EndSetup\n"
      ),
    );
    let zero = metapost(&["cmmi10", "cmsy7", "ptmr8r", "ptmro8r"], body);
    let zero = drawn(&zero, true);
    for figure in [one, two] {
      assert!(drawn(&figure, false) != zero);
      assert!(drawn(&figure, true) == zero, "{figure}");
    }
  }

  /// A figure that holds its fonts (`prologues:=3`; 1004.0582, 1409.1376, 1812.09534) or has no text is drawn as it is.
  #[test]
  fn a_figure_that_holds_its_fonts_is_left_alone() {
    let dir = tempfile::tempdir().expect("tempdir");
    let source = dir.path().join("fig.mps");
    let holds = "/FontName /KNJFED-CMMI10 def\n /cmmi10 /KNJFED-CMMI10 def\n%%EndProlog\n";
    for (prolog, body) in [(holds, "(S) cmmi10 9.96265 fshow\n"), ("%%EndProlog\n", "")] {
      let figure = metapost(&[], body).replace("%%EndProlog\n", prolog);
      std::fs::write(&source, figure).unwrap();
      assert!(with_downloaded_fonts(source.to_str().unwrap(), "fig.png").is_none());
    }
  }

  #[test]
  fn font_copy_is_removed_by_watchdog_sweep() {
    // Runs in a child process so `remove_registered_paths()` cannot race sibling tests in
    // multi-threaded `cargo test`.
    const CHILD: &str = "LATEXML_FONTCOPY_SWEEP_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
      let name = "postscript_fonts::tests::font_copy_is_removed_by_watchdog_sweep";
      let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", name, "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .expect("spawn test child");
      let stdout = String::from_utf8_lossy(&out.stdout);
      let stderr = String::from_utf8_lossy(&out.stderr);
      assert!(out.status.success(), "{stdout}{stderr}");
      assert!(stdout.contains("1 passed"), "{stdout}{stderr}");
      return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(".fig.1-0.fonts.eps");
    let copy = FontCopy::create(path.clone(), b"%!PS\n").expect("create FontCopy");
    assert!(path.is_file());
    // Simulate a watchdog/signal/abort exit that skips `Drop`.
    latexml_core::watchdog::remove_registered_paths();
    assert!(!path.exists(), "FontCopy survived remove_registered_paths");
    drop(copy);
  }
}
