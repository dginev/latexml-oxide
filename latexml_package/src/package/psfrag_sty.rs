//! psfrag.sty — PostScript fragment overlays on EPS images
//! Perl: psfrag.sty.ltxml — 166 lines
//! Saves the `\psfrag` fragments for the EPS graphics in their scope; they are not rendered yet (PSFR), so each
//! graphic counts its fragments by a Warning (`psfrag_graphic`).
use latexml_core::{binding::virtual_files::vfs_read, definition::ExpansionBody};

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // psfrag.sty:35 `\RequirePackage{graphics}`, before its options: a paper that loads psfrag has `\includegraphics`
  // and `\scalebox` without loading graphics itself (Perl's binding lacks the load, KNOWN_PERL_ERRORS #692; witnesses
  // 0801.1195, 0802.1229, 0704.2560).
  RequirePackage!("graphics");
  // Perl L24-27: the fragments saved for the next EPS graphic (local, as psfrag's `\pfg@pcount`), and the scan
  // switches (psfrag_scan_all from the 2.09_COMPATIBILITY of a `\documentstyle`).
  AssignValue!("saved_psfragments" => Tokens::new(Vec::new()));
  AssignValue!("psfrag_scan_all" => lookup_bool("2.09_COMPATIBILITY"));
  AssignValue!("psfrag_scan"     => 0i32);

  // Options — Perl L28-32. Each declared option toggles psfrag_scan_all:
  //   209mode, scanall → true
  //   2emode           → false
  DeclareOption!("209mode", { AssignValue!("psfrag_scan_all" => true); });
  DeclareOption!("2emode",  { AssignValue!("psfrag_scan_all" => false); });
  DeclareOption!("scanall", { AssignValue!("psfrag_scan_all" => true); });
  ProcessOptions!();

  // Perl L46-53: `\psfrag` saves its fragment for the graphic's hook (`psfrag_graphic`); an empty `$$` replacement
  // saves none. It leaves the empty box a `None` primitive does, so `tex=` keeps the `\psfrag` (Perl's sub drops it).
  DefPrimitive!("\\psfrag OptionalMatch:* Semiverbatim [][][][]{}", sub[(star, tag, a, b, c, d, text)] {
    let args = vec![star, Some(tag), a, b, c, d, Some(text)];
    let reversion = Invocation!(T_CS!("\\psfrag"), args.clone());
    let mut fragment = args;
    let math = |t: &Token| t.get_catcode() == Catcode::MATH;
    let empty_math = |t: &Tokens| matches!(&t.unlist_ref()[..], [x, y] if math(x) && math(y));
    if fragment[6].as_ref().is_some_and(empty_math) {
      fragment[6] = Some(Tokens::new(Vec::new()));
    }
    save_psfrag(Invocation!(T_CS!("\\lx@delayed@psfrag"), fragment).unlist());
    Ok(vec![Digested::from(Tbox::new(pin!(""), None, None, reversion, stored_map!("isEmpty" => true)))])
  });
  DefConstructor!("\\lx@delayed@psfrag OptionalMatch:* Semiverbatim [][][][]{}", "",
    alias => "\\psfrag");

  // Perl L55-62 (constructors with an empty template there: they typeset nothing)
  DefPrimitive!("\\psfragscanon", {
    save_psfrag(vec![T_CS!("\\psfragscanon")]);
    AssignValue!("psfrag_scan" => 1i32);
  });
  DefPrimitive!("\\psfragscanoff", {
    save_psfrag(vec![T_CS!("\\psfragscanoff")]);
    AssignValue!("psfrag_scan" => 0i32);
  });

  // Rescan/debug macros — Perl psfrag.sty.ltxml.
  // NOTE: do NOT define `\tex`. Real psfrag.sty does NOT define `\tex` as a
  // LaTeX macro (its only `\tex` is `\string\\tex…` written verbatim into the
  // .ps file for PostScript-side processing, psfrag.sty L201), and neither
  // does Perl LaTeXML's psfrag binding. A prior Rust-only
  // `DefMacro!("\\tex Semiverbatim", "#1")` intercepted papers that load
  // psfrag but `\newcommand{\tex}{…}` for their own purposes — e.g.
  // 1505.01267 does `\newcommand{\tex}{\textstyle}` and writes
  // `\tex{…c_0…\mbox{as $\hat s\to\infty$}…}` inside display math. With the
  // Rust `\tex` winning (newcommand ignored) and reading its arg Semiverbatim,
  // `_` was neutralized to OTHER (literal `\_`) and the inline-math `\to`
  // built an `ltx:XMApp` that leaked into the surrounding `ltx:text` →
  // "ltx:XMApp isn't allowed in <ltx:text>". Leaving `\tex` undefined (Perl-
  // faithful) lets the author's `\newcommand` win, so `\tex{…}`=`\textstyle{…}`
  // digests as math.
  def_macro_noop("\\psfragrescan")?;
  def_macro_noop("\\psfragrescanoff")?;
  def_macro_noop("\\psfragrescanon")?;
  def_macro_noop("\\psfragdebugon")?;
  def_macro_noop("\\psfragdebugoff")?;

  // Perl psfrag.sty.ltxml L149: DefEnvironment('{psfrags}', '#body').
  // Pure grouping, no content transform. Previously unported.
  DefEnvironment!("{psfrags}", "#body");
  // psfrag.sty:151 `\newwrite\pfg@temp`: the write-stream allocation the
  // binding skipped shifted every later `\newwrite` down by one, so psfragx's
  // `\newread\pfx@in` and `\newwrite\pfx@out` (psfragx.sty:62-63) shared the
  // number 3 and its `\ifeof\pfx@out` guard read the open input stream
  // ("psfragx: output file already exists!", psfragx_example; SHARED with
  // Perl's binding, pdflatex clean).
  RawTeX!(r"\ifdefined\pfg@temp\else\newwrite\pfg@temp\fi");
});

/// Perl `save_psfrag` (L34-39): appends to the saved fragments, NOT globally, the leading control sequence deferred.
fn save_psfrag(stuff: Vec<Token>) {
  let mut saved = lookup_tokens("saved_psfragments")
    .map(Tokens::unlist)
    .unwrap_or_default();
  saved.push(T_CS!("\\noexpand"));
  saved.extend(stuff);
  assign_value("saved_psfragments", Tokens::new(saved), None);
}

/// The hooks' `afterDigest` (Perl L82-87, L105-110, L127-132) for a graphic `whatsit` of any including command
/// (`\includegraphics`, `\epsfbox` and its `\let` copies, `\psfig`). An EPS graphic (`eps_file`) is where psfrag
/// places the saved fragments (psfrag.sty:46-62 `\Ginclude@eps`/`\epsfbox`) and, under a scan, the `(\\tex` strings
/// of the file (psfrag.sty:152-209 `\pfg@scan`); they are not rendered (PSFR), so the graphic is one Warning naming
/// each of them. The scan stays on until `\psfragscanoff` (psfrag.sty:24), where Perl resets it per graphic
/// (OXIDIZED_DESIGN_DIVERGENCES #1017).
pub fn psfrag_graphic(whatsit: &Whatsit) {
  let Some(saved) = lookup_tokens("saved_psfragments") else {
    return;
  };
  let tags = fragment_tags(&saved);
  let scan = lookup_bool("psfrag_scan") || lookup_bool("psfrag_scan_all");
  if tags.is_empty() && !scan {
    return;
  }
  let mut graphic = whatsit.get_property_string("graphic");
  if graphic.is_empty() {
    graphic = whatsit.get_property_string("path");
  }
  let Some(eps) = eps_file(&whatsit.get_property_string("candidates"), graphic.trim()) else {
    return;
  };
  let quote = |text: &String| s!("'{text}'");
  let mut dropped: Vec<String> = tags.iter().map(quote).collect();
  let mut count = tags.len();
  if scan {
    let content = eps.unwrap_or_else(|file| std::fs::read(file).unwrap_or_default());
    let embedded = embedded_fragments(&content);
    if !embedded.is_empty() {
      count += embedded.len();
      let embedded: Vec<String> = embedded.iter().map(quote).collect();
      dropped.push(s!("the file's own \\tex labels {}", embedded.join(", ")));
    }
  }
  let (noun, verb) = match count {
    0 => return,
    1 => ("replacement", "is"),
    _ => ("replacements", "are"),
  };
  let dropped = dropped.join(", ");
  Warn!(
    "missing_feature",
    "psfrag",
    s!("The psfrag {noun} of {dropped} in the graphic '{graphic}' {verb} not rendered")
  );
}

/// The `(\\tex…)` strings `\pfg@scan` reads from an EPS file (psfrag.sty:152-209), each as TeX reads it: the
/// PostScript string from `\tex` to its closing parenthesis, its `\\`, `\(` and `\)` escapes undone.
fn embedded_fragments(content: &[u8]) -> Vec<String> {
  let mut found = Vec::new();
  let mut at = 0;
  while let Some(start) = content[at..].windows(6).position(|w| w == br"(\\tex") {
    let mut text = Vec::new();
    let mut depth = 0usize;
    let mut bytes = content[at + start + 1..].iter();
    while let Some(&b) = bytes.next() {
      match b {
        b'\\' => text.extend(bytes.next()),
        b'(' => {
          depth += 1;
          text.push(b);
        },
        b')' if depth == 0 => break,
        b')' => {
          depth -= 1;
          text.push(b);
        },
        _ => text.push(b),
      }
    }
    at += start + 6;
    found.push(String::from_utf8_lossy(&text).into_owned());
  }
  found
}

/// The EPS file the graphic includes: the first candidate that is PostScript ([`is_postscript`]) (`Err`, its path),
/// else a `{filecontents}` file of the graphic's name or that name with dvips.def's `.eps`, `.ps` (`Ok`, its content).
fn eps_file(
  candidates: &str,
  graphic: &str,
) -> Option<std::result::Result<Vec<u8>, std::path::PathBuf>> {
  let source = std::path::PathBuf::from(lookup_string("SOURCEDIRECTORY"));
  let found = candidates
    .split(',')
    .map(str::trim)
    .filter(|c| !c.is_empty())
    .map(|c| source.join(c))
    // (a confined conversion reads a candidate only as opened, OXIDIZED_DESIGN_DIVERGENCES #1183)
    .filter(|path| pathname::read_allowed(&path.to_string_lossy()))
    .find(|path| {
      let mut header = [0u8; 4];
      let read =
        std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut header));
      is_postscript(
        path.to_string_lossy().as_ref(),
        &header[..read.unwrap_or(0)],
      )
    });
  if let Some(path) = found {
    return Some(Err(path));
  }
  [graphic.to_string(), s!("{graphic}.eps"), s!("{graphic}.ps")]
    .iter()
    .find_map(|name| vfs_read(name).filter(|text| is_postscript(name, text.as_bytes())))
    .map(|text| Ok(text.into_bytes()))
}

/// Whether psfrag places fragments in the file `name` with this `header`: a PostScript header (`%!`, or the DOS EPS
/// `C5D0D3C6`), as Perl's `psfrag_requirepicture` asks `image_type` (Util/Image.pm:74-84) — dvips's catch-all
/// `\Gin@rule@*` makes any file EPS, and the header is what it can place them in (`.epsi`, `.epsf`: hep-ph0610439) —
/// or a graphics rule of type `eps` for its extension, which a compressed file needs (`\DeclareGraphicsRule{.eps.gz}`,
/// dvips.def:203-210; psfrag scans its compressed bytes, finding no `\tex` label).
fn is_postscript(name: &str, header: &[u8]) -> bool {
  const DVIPS_EPS_RULES: [&str; 8] = [
    ".ps", ".eps", ".mps", ".pz", ".eps.Z", ".ps.Z", ".ps.gz", ".eps.gz",
  ];
  if header.starts_with(b"%!") || header.starts_with(b"\xc5\xd0\xd3\xc6") {
    return true;
  }
  let base = name.rsplit('/').next().unwrap_or(name);
  base.match_indices('.').any(|(at, _)| {
    let ext = &base[at..];
    match lookup_definition(&T_CS!(s!("\\Gin@rule@{ext}"))) {
      Ok(Some(rule)) => matches!(rule.get_expansion(), Some(ExpansionBody::Tokens(body)) if rule_type(body) == "eps"),
      _ => DVIPS_EPS_RULES.contains(&ext),
    }
  })
}

/// The `<type>` of a graphics rule's body `{<type>}{<read-file>}{<command>}` (graphics.sty:150-154).
fn rule_type(body: &Tokens) -> String {
  let tokens = body.unlist_ref();
  match tokens.first() {
    Some(t) if t.get_catcode() == Catcode::BEGIN => {
      let inner: Vec<Token> = tokens[1..]
        .iter()
        .take_while(|t| t.get_catcode() != Catcode::END)
        .cloned()
        .collect();
      Tokens::new(inner).untex().trim().to_string()
    },
    _ => String::new(),
  }
}

/// The tag of each saved `\lx@delayed@psfrag` invocation: its first braced argument, after an optional `*`.
fn fragment_tags(saved: &Tokens) -> Vec<String> {
  let tokens = saved.unlist_ref();
  let mut tags = Vec::new();
  for (i, t) in tokens.iter().enumerate() {
    if t.get_catcode() != Catcode::CS || t.with_str(|s| s != "\\lx@delayed@psfrag") {
      continue;
    }
    let mut rest = tokens[i + 1..]
      .iter()
      .skip_while(|t| t.get_catcode() == Catcode::OTHER && t.with_str(|s| s == "*"));
    if rest
      .next()
      .is_none_or(|t| t.get_catcode() != Catcode::BEGIN)
    {
      continue;
    }
    let mut depth = 0usize;
    let tag: Vec<Token> = rest
      .take_while(|t| match t.get_catcode() {
        Catcode::BEGIN => {
          depth += 1;
          true
        },
        Catcode::END if depth == 0 => false,
        Catcode::END => {
          depth -= 1;
          true
        },
        _ => true,
      })
      .cloned()
      .collect();
    tags.push(Tokens::new(tag).untex());
  }
  tags
}
