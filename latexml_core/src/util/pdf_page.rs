//! The box of a PDF's page, as pdfTeX's `\pdfximage` reads it: the page tree is followed from the catalog
//! (ISO 32000-1 §7.7.3), not to the first box the file holds. No xref table is read: the objects are found by their
//! `N G obj` headers and in the object streams, a later definition replacing an earlier one, so a file whose last xref
//! section goes back to an older definition is read wrong.

use std::borrow::Cow;

use memchr::memmem::Finder;
use rustc_hash::FxHashMap as HashMap;

use super::image::{inflate, is_pdf_whitespace, trim_start_pdf_whitespace};

/// A page tree deeper than this is a loop.
const MAX_DEPTH: usize = 64;
/// The object streams read, and the bytes of each one's header.
const MAX_OBJECT_STREAMS: usize = 1024;
const MAX_STREAM_HEADER: usize = 1 << 16;
/// The bytes of an object stream inflated, so that a zip bomb cannot be handed to us as a figure.
const MAX_INFLATED: u64 = 8 << 20;

/// The page box in bp, `[llx, lly, urx, ury]`, and whether `/Rotate` lays the page on its side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageBox {
  pub corners:  [f64; 4],
  pub sideways: bool,
}

impl PageBox {
  /// Its width and height as pdfTeX sets them, the sides exchanged where the page lies on its side.
  pub fn size(self) -> (f64, f64) {
    let [x0, y0, x1, y1] = self.corners;
    if self.sideways {
      (y1 - y0, x1 - x0)
    } else {
      (x1 - x0, y1 - y0)
    }
  }
}

/// The CropBox of page `page` (from 1) within its MediaBox, both inheritable, with its `/Rotate`; `None` where the page
/// cannot be reached (no `/Root`, an encrypted object stream, a loop, no such page), which leaves the caller its own reading.
pub fn page_box(bytes: &[u8], page: u32) -> Option<PageBox> {
  let mut before = page.saturating_sub(1);
  let objects = PdfObjects::index(bytes)?;
  let catalog = objects.resolve(objects.root)?;
  let mut node = pdf_dict_get(&catalog, b"/Pages")?.to_vec();
  // A page without a MediaBox is a US letter page (xpdf's PageAttrs; pdflatex 614.295pt x 794.97pt).
  let (mut media, mut crop, mut rotate) = ([0.0, 0.0, 612.0, 792.0], None, 0);
  for _ in 0..MAX_DEPTH {
    let dict = objects.resolve(&node)?;
    pdf_open(&dict, b"<<")?;
    // What a node of the tree states, its kids inherit (§7.7.3.4); a value pdfTeX cannot read is as none.
    let stated = |key: &[u8]| match pdf_dict_get(&dict, key) {
      Some(value) => objects.resolve(value).map(Some),
      None => Some(None),
    };
    if let Some(value) = stated(b"/MediaBox")? {
      media = objects.rectangle(&value).unwrap_or(media);
    }
    if let Some(value) = stated(b"/CropBox")? {
      crop = objects.rectangle(&value).or(crop);
    }
    if let Some(value) = stated(b"/Rotate")? {
      rotate = pdf_token(&value, &mut 0)
        .and_then(number_of)
        .unwrap_or(rotate);
    }
    if let Some(kids) = stated(b"/Kids")? {
      let mut at = pdf_open(&kids, b"[")?;
      let mut next = pdf_value(&kids, &mut at)?;
      // The kid that holds the page: those before it hold `/Count` pages, a leaf one (§7.7.3.2).
      while before > 0 {
        let kid = objects.resolve(next)?;
        let pages = match pdf_dict_get(&kid, b"/Count") {
          Some(count) => pdf_token(&objects.resolve(count)?, &mut 0).and_then(number_of)?,
          None => 1,
        };
        if before < pages {
          break;
        }
        before -= pages;
        next = pdf_value(&kids, &mut at)?;
      }
      node = next.to_vec();
      continue;
    }
    if before > 0 {
      return None;
    }
    let crop = crop.unwrap_or(media);
    let (x0, y0) = (crop[0].max(media[0]), crop[1].max(media[1]));
    let (x1, y1) = (crop[2].min(media[2]), crop[3].min(media[3]));
    return (x0 < x1 && y0 < y1).then_some(PageBox {
      corners:  [x0, y0, x1, y1],
      sideways: i32::rem_euclid(rotate, 180) == 90,
    });
  }
  None
}

/// Where an object's body starts: in the file, or at `offset` of the object stream whose data starts at `data`.
#[derive(Clone, Copy)]
enum Place {
  File(usize),
  Member {
    data:     usize,
    offset:   usize,
    deflated: bool,
  },
}

struct PdfObjects<'a> {
  bytes:  &'a [u8],
  places: HashMap<u32, Place>,
  /// The value of the last `/Root`: the last trailer's or cross-reference stream's.
  root:   &'a [u8],
}

impl<'a> PdfObjects<'a> {
  fn index(bytes: &'a [u8]) -> Option<Self> {
    let (obj, stream, endstream, root) = (
      Finder::new(b"obj"),
      Finder::new(b"stream"),
      Finder::new(b"endstream"),
      Finder::new(b"/Root"),
    );
    let last_end = memchr::memmem::rfind(bytes, b"endstream").unwrap_or(0);
    let root_in = |start: usize, end: usize| {
      let last = root.find_iter(&bytes[start..end]).last();
      last.map(|hit| start + hit + b"/Root".len())
    };
    // `text` is where the bytes start that are no skipped stream's and not yet searched for `/Root`.
    let (mut root_at, mut text) = (None, 0);
    let mut places = HashMap::default();
    let mut object_streams = 0;
    let mut at = 0;
    while let Some(hit) = obj.find(&bytes[at..]) {
      let header = at + hit;
      at = header + b"obj".len();
      let Some(number) = object_number(&bytes[..header]) else {
        continue;
      };
      places.insert(number, Place::File(at));
      let head = &bytes[at..bytes.len().min(at + 1024)];
      let Some(dict) = stream.find(head).map(|end| &head[..end]) else {
        continue;
      };
      if obj.find(dict).is_some() {
        continue; // a later object's stream
      }
      let mut data = at + dict.len() + b"stream".len();
      data += usize::from(bytes.get(data) == Some(&b'\r'));
      data += usize::from(bytes.get(data) == Some(&b'\n'));
      if pdf_dict_get(dict, b"/Type") == Some(b"/ObjStm") {
        let first = pdf_dict_get(dict, b"/First").and_then(number_of::<usize>)?;
        object_streams += 1;
        if object_streams > MAX_OBJECT_STREAMS || first > MAX_STREAM_HEADER {
          return None;
        }
        // pdfTeX writes them as they are at `\pdfcompresslevel=0`.
        let deflated = pdf_dict_get(dict, b"/Filter").is_some();
        let members = if deflated {
          Cow::Owned(inflate(&bytes[data..], first as u64))
        } else {
          Cow::Borrowed(&bytes[data..bytes.len().min(data + first)])
        };
        let mut numbers = members
          .split(|&b| is_pdf_whitespace(b))
          .filter_map(number_of::<usize>);
        while let (Some(member), Some(offset)) = (numbers.next(), numbers.next()) {
          let offset = first.saturating_add(offset);
          places.insert(member as u32, Place::Member { data, offset, deflated });
        }
      }
      // Step over the stream's data, which may hold a PDF of its own (an attachment): by its `/Length`, or to the
      // next `endstream` where that is a reference or wrong.
      let stated = pdf_dict_get(dict, b"/Length")
        .and_then(number_of::<usize>)
        .and_then(|length| data.checked_add(length))
        .filter(|&end| {
          let rest = bytes.get(end..).unwrap_or_default();
          trim_start_pdf_whitespace(&rest[..rest.len().min(32)]).starts_with(b"endstream")
        });
      let next = || endstream.find(&bytes[data..]).map(|hit| data + hit);
      if let Some(end) = stated.or_else(|| (data <= last_end).then(next)?) {
        root_at = root_in(text, data).or(root_at);
        (at, text) = (end, end);
      }
    }
    let root = pdf_value(bytes, &mut root_in(text, bytes.len()).or(root_at)?)?;
    Some(PdfObjects { bytes, places, root })
  }

  /// `value`, or the object it refers to (`N G R`).
  fn resolve<'b>(&'b self, value: &'b [u8]) -> Option<Cow<'b, [u8]>> {
    let Some(number) = value.strip_suffix(b"R") else {
      return Some(Cow::Borrowed(value));
    };
    let number = number_of(number.split(|&b| is_pdf_whitespace(b)).next()?)?;
    match *self.places.get(&number)? {
      Place::File(at) => Some(Cow::Borrowed(&self.bytes[at..])),
      Place::Member { data, offset, deflated: false } => {
        let at = data.checked_add(offset)?;
        self.bytes.get(at..).map(Cow::Borrowed)
      },
      Place::Member { data, offset, deflated: true } => {
        let mut content = inflate(&self.bytes[data..], MAX_INFLATED);
        (offset < content.len()).then(|| Cow::Owned(content.split_off(offset)))
      },
    }
  }

  /// An array of four numbers as lower left, upper right: it may name any two opposite corners (§7.9.5).
  fn rectangle(&self, array: &[u8]) -> Option<[f64; 4]> {
    let mut at = pdf_open(array, b"[")?;
    let mut side = || {
      let number = self.resolve(pdf_value(array, &mut at)?)?;
      number_of::<f64>(pdf_token(&number, &mut 0)?).filter(|side| side.is_finite())
    };
    let [x0, y0, x1, y1] = [side()?, side()?, side()?, side()?];
    (pdf_token(array, &mut at)? == b"]").then_some([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)])
  }
}

/// The object number of the `N G ` that ends `before`, the bytes before an `obj`.
fn object_number(before: &[u8]) -> Option<u32> {
  // Two numbers of at most ten digits, and what separates them.
  let mut words = before[before.len().saturating_sub(32)..].rsplit(|&b| is_pdf_whitespace(b));
  if !words.next()?.is_empty() {
    return None; // `endobj`
  }
  let mut words = words.filter(|word| !word.is_empty());
  number_of::<u32>(words.next()?)?;
  let word = words.next()?;
  // The number may follow another token directly (`endobj5 0 obj`).
  let digits = word.iter().rev().take_while(|b| b.is_ascii_digit()).count();
  number_of(&word[word.len() - digits..])
}

fn number_of<T: std::str::FromStr>(token: &[u8]) -> Option<T> {
  std::str::from_utf8(token).ok()?.parse().ok()
}

/// The token of `bytes` at or after `at`, which moves past it: a bracket, a string, a name with its slash or a word.
fn pdf_token<'b>(bytes: &'b [u8], at: &mut usize) -> Option<&'b [u8]> {
  while let Some(&b) = bytes.get(*at) {
    if b == b'%' {
      *at += memchr::memchr2(b'\n', b'\r', &bytes[*at..])?;
    } else if is_pdf_whitespace(b) {
      *at += 1;
    } else {
      break;
    }
  }
  let rest = bytes.get(*at..)?;
  let len = match rest.first()? {
    b @ (b'<' | b'>') if rest.get(1) == Some(b) => 2,
    b'<' => memchr::memchr(b'>', rest)? + 1,
    b'(' => {
      const ESCAPE: u8 = b'\\';
      let (mut depth, mut len) = (0, 0);
      loop {
        match *rest.get(len)? {
          ESCAPE => len += 1, // with what it escapes
          b'(' => depth += 1,
          b')' => depth -= 1,
          _ => {},
        }
        len += 1;
        if depth == 0 {
          break len;
        }
      }
    },
    b'[' | b']' | b'>' | b')' | b'{' | b'}' => 1,
    _ => {
      let regular = |b: &&u8| !is_pdf_whitespace(**b) && !b"()<>[]{}/%".contains(b);
      1 + rest[1..].iter().take_while(regular).count()
    },
  };
  let token = rest.get(..len)?;
  *at += len;
  Some(token)
}

/// The value of `bytes` at or after `at`, which moves past it: a token, a whole array or dictionary, or a reference
/// `N G R`. `None` at the bracket that closes what holds it.
fn pdf_value<'b>(bytes: &'b [u8], at: &mut usize) -> Option<&'b [u8]> {
  let first = pdf_token(bytes, at)?;
  let start = *at - first.len();
  let mut depth = 0;
  let mut token = first;
  loop {
    match token {
      b"<<" | b"[" => depth += 1,
      b">>" | b"]" => depth -= 1,
      _ => {},
    }
    if depth <= 0 {
      break;
    }
    token = pdf_token(bytes, at)?;
  }
  if depth < 0 {
    return None;
  }
  let mut ahead = *at;
  if number_of::<u32>(first).is_some()
    && pdf_token(bytes, &mut ahead)
      .and_then(number_of::<u32>)
      .is_some()
    && pdf_token(bytes, &mut ahead) == Some(b"R")
  {
    *at = ahead;
  }
  Some(&bytes[start..*at])
}

/// The place after the bracket `open` that `bytes` begins with.
fn pdf_open(bytes: &[u8], open: &[u8]) -> Option<usize> {
  let mut at = 0;
  (pdf_token(bytes, &mut at)? == open).then_some(at)
}

/// The value of `key` (with its slash) in the dictionary `dict` opens with, not one of a dictionary inside it.
fn pdf_dict_get<'b>(dict: &'b [u8], key: &[u8]) -> Option<&'b [u8]> {
  let mut at = pdf_open(dict, b"<<")?;
  loop {
    let name = pdf_token(dict, &mut at)?;
    if !name.starts_with(b"/") {
      return None;
    }
    let value = pdf_value(dict, &mut at)?;
    if name == key {
      return Some(value);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const CATALOG: &[u8] = b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n";
  const CONTENT: &[u8] = b"4 0 obj\n<< /Length 9 >>\nstream\n0 0 5 5 f\nendstream\nendobj\n";
  const TRAILER: &[u8] = b"trailer\n<< /Size 9 /Root 1 0 R >>\nstartxref\n0\n%%EOF\n";

  /// A PDF of one page whose page-tree root states `pages` and whose page states `page`.
  fn pdf(pages: &str, page: &str) -> Vec<u8> {
    let tree = format!(
      "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 {pages} >>\nendobj\n\
       3 0 obj\n<< /Type /Page /Parent 2 0 R {page} >>\nendobj\n6 0 obj\n[0 0 7 0 R 400]\nendobj\n\
       7 0 obj 200 endobj\n8 0 obj 90 endobj\n"
    );
    [b"%PDF-1.5\n", CATALOG, tree.as_bytes(), CONTENT, TRAILER].concat()
  }

  /// An object stream of `members`, a number and a body each.
  fn object_stream(members: &[(u32, &str)]) -> Vec<u8> { object_stream_as(members, true) }

  fn object_stream_as(members: &[(u32, &str)], deflated: bool) -> Vec<u8> {
    use std::io::Write;
    let (mut header, mut bodies) = (String::new(), String::new());
    for (number, body) in members {
      header += &format!("{number} {} ", bodies.len());
      bodies += &format!("{body}\n");
    }
    let mut data = (header.clone() + &bodies).into_bytes();
    if deflated {
      let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
      encoder.write_all(&data).expect("deflate");
      data = encoder.finish().expect("deflate");
    }
    let dict = format!(
      "20 0 obj\n<< {}/First {} /Length {} /N {} /Type /ObjStm >>\nstream\n",
      if deflated {
        "/Filter /FlateDecode "
      } else {
        ""
      },
      header.len(),
      data.len(),
      members.len()
    );
    [dict.as_bytes(), &data, b"\nendstream\nendobj\n"].concat()
  }

  fn read(bytes: &[u8]) -> Option<([f64; 4], bool)> {
    page_box(bytes, 1).map(|page| (page.corners, page.sideways))
  }

  const UPRIGHT: Option<([f64; 4], bool)> = Some(([0.0, 0.0, 200.0, 400.0], false));
  const SIDEWAYS: Option<([f64; 4], bool)> = Some(([0.0, 0.0, 200.0, 400.0], true));

  /// What a page states and inherits. Each row's size is pdflatex's (`\the\wd` of its `\includegraphics`: 200.7495pt
  /// upright, 401.49901pt on its side) and its corners `\pdfximagebbox`'s. Red (34eb8520372): the first CropBox or
  /// MediaBox of the file, never on its side.
  #[test]
  fn the_first_page_states_or_inherits_its_box_and_rotation() {
    let media = "/MediaBox [0 0 200 400]";
    for (pages, page, expected) in [
      ("", media.to_string(), UPRIGHT),
      ("", format!("{media} /Rotate 90"), SIDEWAYS),
      ("", format!("{media} /Rotate -90"), SIDEWAYS),
      ("", format!("{media} /Rotate 450"), SIDEWAYS),
      ("", format!("{media} /Rotate 8 0 R"), SIDEWAYS),
      ("", format!("{media} /Rotate 180"), UPRIGHT),
      // Not an integer: no rotation.
      ("", format!("{media} /Rotate 90.0"), UPRIGHT),
      (
        "/MediaBox [0 0 200 400] /Rotate 90",
        String::new(),
        SIDEWAYS,
      ),
      (
        "/MediaBox [0 0 600 700] /Rotate 90",
        format!("{media} /Rotate 0"),
        UPRIGHT,
      ),
      ("", "/MediaBox 6 0 R".to_string(), UPRIGHT),
      // The CropBox is cut to the MediaBox, the page's own to an inherited one; a malformed one is none.
      ("", format!("{media} /CropBox [-50 -50 600 700]"), UPRIGHT),
      (
        "/CropBox [0 0 100 390]",
        media.to_string(),
        Some(([0.0, 0.0, 100.0, 390.0], false)),
      ),
      ("", format!("{media} /CropBox [0 0 100]"), UPRIGHT),
      (
        "",
        "/MediaBox [0 0 300 500] /CropBox [250 460 50 60] /Rotate 90".to_string(),
        Some(([50.0, 60.0, 250.0, 460.0], true)),
      ),
      // Boxes of an inner dictionary, a string and a comment are not the page's.
      (
        "",
        format!("/P << /CropBox [0 0 5 6] /T (\\) >> \\() >> % /MediaBox [0 0 9 9]\n{media}"),
        UPRIGHT,
      ),
      ("", String::new(), Some(([0.0, 0.0, 612.0, 792.0], false))),
    ] {
      assert_eq!(read(&pdf(pages, &page)), expected, "{pages} | {page}");
    }
  }

  /// Which object is page 1: not one the file no longer uses, standing first in an object stream (2602.04609 Fig. 1),
  /// nor the first in the file, nor a definition an update replaced, nor one of a PDF attached to this one. pdflatex's
  /// sizes, as above.
  #[test]
  fn the_first_page_is_found_by_the_page_tree() {
    let stale = "<< /Type /Page /MediaBox [0 0 612 792] /CropBox [0 0 361 252] >>";
    let page = "<< /Type /Page /MediaBox [0 0 200 400] /Rotate 270 >>";
    let members = [
      (9, stale),
      (1, "<< /Type /Catalog /Pages 2 0 R >>"),
      (2, "<< /Type /Pages /Kids [5 0 R] /Count 1 >>"),
      (5, "<< /Type /Pages /Kids [3 0 R 9 0 R] /Count 2 >>"),
      (3, page),
    ];
    for deflated in [true, false] {
      let members = object_stream_as(&members, deflated);
      assert_eq!(
        read(&[b"%PDF-1.5\n", &members[..], TRAILER].concat()),
        SIDEWAYS,
        "deflated: {deflated}"
      );
    }

    let old = pdf("", "/MediaBox [0 0 612 792]");
    let update = format!("3 0 obj\n{page}\nendobj\n");
    assert_eq!(read(&[&old, update.as_bytes(), TRAILER].concat()), SIDEWAYS);
    assert_eq!(
      read(&[&old, &object_stream(&[(3, page)])[..], TRAILER].concat()),
      SIDEWAYS
    );

    let holder = pdf("", "/MediaBox [0 0 200 400]");
    for length in [
      old.len().to_string(),
      "9 0 R".into(),
      (old.len() - 3).to_string(),
    ] {
      let attached = format!("5 0 obj\n<< /Length {length} >>\nstream\n");
      let attachment = [
        &holder,
        attached.as_bytes(),
        &old,
        b"\nendstream\nendobj\n",
        TRAILER,
      ]
      .concat();
      assert_eq!(read(&attachment), UPRIGHT, "{length}");
    }
  }

  /// A page that cannot be reached is no answer: a loop, a missing object, an unreadable object stream, a file cut
  /// anywhere.
  #[test]
  fn a_page_tree_that_cannot_be_followed_gives_no_box() {
    let whole = pdf("", "/MediaBox [0 0 200 400]");
    let text = String::from_utf8(whole.clone()).expect("ASCII");
    for (from, to) in [
      ("/Kids [3", "/Kids [2"),
      ("/Kids [3", "/Kids [5"),
      ("/Root", "/Info"),
    ] {
      assert_eq!(read(text.replace(from, to).as_bytes()), None, "{to}");
    }
    let encrypted = b"1 0 obj << /Type /ObjStm /First 9 /N 1 >> stream\nnot-zlib\nendstream";
    assert_eq!(read(&[encrypted, TRAILER].concat()), None);
    let trailer = whole.len() - TRAILER.len();
    for end in 0..trailer {
      let _ = read(&[&whole[..end], TRAILER].concat());
      assert_eq!(read(&whole[..end]), None);
    }
  }
}
