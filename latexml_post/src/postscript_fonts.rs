//! The fonts a MetaPost figure leaves to dvips.
//!
//! MetaPost writes PostScript with `prologues:=0` (its default) that is not self-contained: the text is
//! `(S) cmmi10 9.96265 fshow`, the fonts are named by their TeX names, and the file only lists them in `%*Font:`
//! header comments. dvips reads those comments when it includes the figure, downloads the fonts and supplies `fshow`
//! (`finclude.pro`), which is how arXiv's PDF build renders them; Ghostscript alone stops at `/undefined in cmmi10`, so
//! the figure is missing (Perl LaTeXML's ImageMagick path fails the same way). Before converting such a file we do
//! what dvips does: a copy gets, in its prolog, each listed font's Type1 program (found through TeX Live's
//! `pdftex.map`) with the encoding, slant and width its map entry states (1212.6641, 1506.05620, 1903.06016), the TeX
//! name bound to it, and MetaPost's own `fshow` (what it writes with `prologues:=1`). A font that cannot be had (a
//! virtual one: 0905.3137, 0909.0252) is bound to one that draws nothing, with a Warning.
//! OXIDIZED_DESIGN #587; witnesses gr-qc0001079 (`foliation.ps`), math0102124 (`sch.13`).
use std::{
  collections::HashMap,
  path::{Path, PathBuf},
  sync::OnceLock,
};

/// The header comment dvips reads for a font a figure uses: `%*Font: <texname> <size> <designsize> <chars>`.
const FONT_COMMENT: &str = "%*Font:";

/// How much of a PostScript file is read to look for `%*Font:` comments.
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

/// The TeX names in a PostScript file's `%*Font:` header comments, in order, each once.
fn declared_fonts(header: &str) -> Vec<String> {
  let mut names: Vec<String> = Vec::new();
  for line in header.lines() {
    if let Some(rest) = line.strip_prefix(FONT_COMMENT)
      && let Some(name) = rest.split_whitespace().next()
      && !names.iter().any(|n| n == name)
    {
      names.push(name.to_string());
    }
  }
  names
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

/// The prolog dvips would give a figure that uses `fonts`, with `fshow` unless the file defines its own, and the fonts
/// that cannot be had: these draw nothing, so the drawing and its other labels are kept and no label shows another
/// font's glyphs. `None` without a font map.
fn download_prolog<'a>(fonts: &'a [String], figure: &[u8]) -> Option<(String, Vec<&'a str>)> {
  let map = font_map()?;
  let mut prolog = String::from("%%BeginProcSet: latexml-dvips-fonts\n");
  let (mut loaded, mut missing) = (Vec::new(), Vec::new());
  for name in fonts {
    let entry = map.get(name.as_str());
    if let Some(code) = entry.and_then(|entry| font_code(name, entry, &mut loaded)) {
      prolog.push_str(&code);
    } else if !defines(figure, name) {
      if missing.is_empty() {
        prolog.push_str(EMPTY_FONT);
      }
      prolog.push_str(&format!("/{name} /LX-none def\n"));
      missing.push(name.as_str());
    }
  }
  if !defines(figure, "fshow") {
    prolog.push_str(FSHOW);
  }
  prolog.push_str("%%EndProcSet\n");
  Some((prolog, missing))
}

/// A converted figure's temporary copy, removed when dropped (on every return and unwinding panic)
/// and registered with `watchdog::remove_on_exit` so timeouts, OOM exits, aborting panics, and
/// interrupt signals remove it as well.
pub(crate) struct FontCopy {
  path:     PathBuf,
  _on_exit: latexml_core::watchdog::RemoveOnExit,
}

impl FontCopy {
  fn create(path: PathBuf, bytes: &[u8]) -> Option<Self> {
    let on_exit = latexml_core::watchdog::remove_on_exit(&path);
    let copy = FontCopy { path, _on_exit: on_exit };
    std::fs::write(&copy.path, bytes).ok()?;
    Some(copy)
  }

  pub(crate) fn path(&self) -> &Path { &self.path }
}

impl Drop for FontCopy {
  fn drop(&mut self) { let _ = std::fs::remove_file(&self.path); }
}

/// A copy of the PostScript file `source`, beside `dest`, holding the fonts its `%*Font:` comments ask dvips for —
/// `None` when it declares none or there is no font map. The caller converts the copy; dropping it removes it.
pub(crate) fn with_downloaded_fonts(source: &str, dest: &str) -> Option<FontCopy> {
  // Only the header is read for the check; a figure that declares fonts is read whole.
  let mut head = Vec::new();
  std::io::Read::read_to_end(
    &mut std::io::Read::take(std::fs::File::open(source).ok()?, HEADER_BYTES),
    &mut head,
  )
  .ok()?;
  if !head.starts_with(b"%!")
    || !head
      .windows(FONT_COMMENT.len())
      .any(|w| w == FONT_COMMENT.as_bytes())
  {
    return None;
  }
  let bytes = std::fs::read(source).ok()?;
  // The header comments end at `%%EndProlog` or at the first line that is not a comment.
  let mut header_end = 0;
  let mut insert_at = None;
  for line in bytes.split_inclusive(|b| *b == b'\n') {
    if line.starts_with(b"%%EndProlog") {
      insert_at = Some(header_end);
      break;
    }
    if !line.starts_with(b"%") {
      break;
    }
    header_end += line.len();
  }
  let insert_at = insert_at.unwrap_or(header_end);
  let header = String::from_utf8_lossy(&bytes[..insert_at]);
  let fonts = declared_fonts(&header);
  if fonts.is_empty() {
    return None;
  }
  let (prolog, missing) = download_prolog(&fonts, &bytes)?;
  if !missing.is_empty() {
    Warn!(
      "imageprocessing",
      "missing_font",
      "Graphics: the text {} sets in {} is left out of its image: no Type 1 font for it in pdftex.map",
      source,
      missing.join(", ")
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
  FontCopy::create(copy, &out)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn declared_fonts_read_from_the_header_comments() {
    let header = "%!PS\n%%BoundingBox: 0 0 10 10\n%*Font: cmmi10 9.96265 9.96265 53:a\n%*Font: cmr5 4.98 4.98 31:c\n\
                  %*Font: cmmi10 6.97 9.96 1c:8\n";
    assert_eq!(declared_fonts(header), vec!["cmmi10", "cmr5"]);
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
  /// A MetaPost figure (`prologues:=0`, gr-qc0001079 `foliation.ps`) gets, before its `%%EndProlog`, the program of each
  /// font its `%*Font:` comments list, its TeX name bound to the font, and `fshow`; the original stays untouched.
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
    let end_prolog_at = text.find("%%EndProlog").unwrap();
    assert!(
      text.starts_with("%!PS\n%%BoundingBox: -1 -1 20 12\n"),
      "{text}"
    );
    assert!(prolog_at < end_prolog_at, "{text}");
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
    // A name the figure binds itself is not missing.
    let own = metapost(&["ptmri", "cmmi10"], "5 15 moveto (Velo) ptmri 30 fshow\n")
      .replace("%%EndProlog", "/ptmri /CMMI10 def\n%%EndProlog");
    latexml_core::util::logger::bind_log();
    let ours = drawn(&own, true);
    assert_eq!(latexml_core::util::logger::flush_log(), "");
    let same = "5 15 moveto (Velo) cmmi10 30 fshow\n";
    assert!(ours == drawn(&metapost(&["cmmi10"], same), true));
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
