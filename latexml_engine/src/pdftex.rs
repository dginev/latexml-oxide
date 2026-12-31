use std::cmp::Ordering;

use latexml_core::definition::native::saved_primitive;

use crate::{prelude::*, tex_logic::compare};

/// Whether expl3 is loaded, with its private names of TeX's primitives.
fn expl3_keeps_primitives() -> bool { has_meaning(&T_CS!("\\tex_relax:D")) }

/// The name of a control sequence; none for a character.
fn control_name(token: &Token) -> Option<String> {
  token.with_str(|cs| cs.strip_prefix('\\').map(str::to_string))
}

/// What `\pdfprimitive` makes of `token`: TeX's primitive of that name, whatever the name means now, as expl3 keeps it;
/// nothing for a name that is none, as in pdfTeX. Without expl3 the token itself.
fn primitive_named(token: Token) -> Tokens {
  if !expl3_keeps_primitives() {
    return token.into();
  }
  let primitive = control_name(&token).and_then(|name| saved_primitive(&name));
  primitive.map(Tokens::from).unwrap_or_default()
}

/// Whether `token` still means the primitive of its own name (pdftex.web `if_pdfprimitive_code`), which expl3 keeps as
/// `\tex_<name>:D` (expl3-code.tex:278-1339). That our engine holds it as a primitive says nothing (`\section`). Without
/// expl3 there is no such list: then an engine command under its own name.
fn is_tex_primitive(token: &Token) -> bool {
  let Some(name) = control_name(token).filter(|_| has_meaning(token)) else {
    return false;
  };
  if !expl3_keeps_primitives() {
    return lookup_definition(token).ok().flatten().is_some_and(|defn| {
      *defn.get_cs() == *token && !matches!(defn.get_expansion(), Some(ExpansionBody::Tokens(_)))
    });
  }
  // macros in LaTeX (`\para_end:`, `\@@underline`, `\@dischyph`), which LaTeXML keeps as the primitives
  if matches!(name.as_str(), "par" | "underline" | "-") && has_meaning(&T_CS!("\\@@underline")) {
    return false;
  }
  saved_primitive(&name).is_some_and(|saved| x_equals(token, &saved))
}

/// LuaTeX's and XeTeX's names of the pdfTeX conditionals (LuaTeX manual §2.8; XeTeX has `\ifprimitive` alone): under
/// their profile the pdfTeX names are undefined, so they nest nothing in a skipped branch.
pub fn rename_engine_conditionals() {
  for (pdftex, unicode, in_xetex) in [
    ("\\ifpdfprimitive", "\\ifprimitive", true),
    ("\\ifpdfabsnum", "\\ifabsnum", false),
    ("\\ifpdfabsdim", "\\ifabsdim", false),
  ] {
    let pdftex = T_CS!(pdftex);
    let Some(conditional) = lookup_meaning(&pdftex) else {
      continue;
    };
    if in_xetex || !lookup_bool("XETEX_PROFILE") {
      assign_meaning(&T_CS!(unicode), conditional, Some(Scope::Global));
    }
    assign_meaning(&pdftex, Stored::None, Some(Scope::Global));
  }
}

LoadDefinitions!({
  // A rough initial draft of the extra commands & registers defined in pdfTeX.

  // See the pdfTeX User's Manual

  // Integer Registers
  DefRegister!("\\pdfoutput"                => Number::new(0));
  // pdfTeX 1.40.19+ `\pdfmajorversion` (the PDF major version, 1).
  DefRegister!("\\pdfmajorversion"          => Number::new(1));
  DefRegister!("\\pdfminorversion"          => Number::new(4));
  DefRegister!("\\pdfoptionpdfminorversion" => Number::new(4)); // obsolete name
  DefRegister!("\\pdfcompresslevel"         => Number::new(9));
  DefRegister!("\\pdfobjcompresslevel"      => Number::new(0));
  DefRegister!("\\pdfdecimaldigits"         => Number::new(4));
  DefRegister!("\\pdfimageresolution"       => Number::new(72));
  DefRegister!("\\pdfpkresolution"          => Number::new(0));
  DefRegister!("\\pdftracingfonts"          => Number::new(0));
  DefRegister!("\\pdfuniqueresname"         => Number::new(0));
  DefRegister!("\\pdfadjustspacing"         => Number::new(0));
  DefRegister!("\\pdfprotrudechars"         => Number::new(0));
  // \efcode <font> <8bitnumber>  => <integer>
  // \lpfcode <font> <8bitnumber> => <integer>
  // \rpfcode <font> <8bitnumber> => <integer>
  DefRegister!("\\efcode Token Number", Number::new(0));
  DefRegister!("\\lpcode Token Number", Number::new(0));
  DefRegister!("\\rpcode Token Number", Number::new(0));
  DefRegister!("\\knaccode Token Number", Number::new(0));
  DefRegister!("\\knbccode Token Number", Number::new(0));
  DefRegister!("\\knbscode Token Number", Number::new(0));
  DefRegister!("\\shbscode Token Number", Number::new(0));
  DefRegister!("\\stbscode Token Number", Number::new(0));
  DefRegister!("\\tagcode Token Number", Number::new(0));

  DefRegister!("\\pdfforcepagebox"                => Number::new(0));
  DefRegister!("\\pdfoptionalwaysusepdfpagebox"   => Number::new(0));
  DefRegister!("\\pdfinclusionerrorlevel"         => Number::new(0));
  DefRegister!("\\pdfoptionalinclusionerrorlevel" => Number::new(0));
  DefRegister!("\\pdfimagehicolor"                => Number::new(0));
  DefRegister!("\\pdfimageapplygamma"             => Number::new(0));
  DefRegister!("\\pdfgamma"                       => Number::new(0));
  DefRegister!("\\pdfimagegamma"                  => Number::new(0));
  DefRegister!("\\pdfdraftmode"                   => Number::new(0));
  DefRegister!("\\pdfadjustinterwordglue"          => Number::new(0));
  DefRegister!("\\pdfappendkern"                   => Number::new(0));
  DefRegister!("\\pdfgentounicode"                 => Number::new(0));
  DefRegister!("\\pdfinclusioncopyfonts"           => Number::new(0));
  DefRegister!("\\pdfinfoomitdate"                 => Number::new(0));
  DefRegister!("\\pdfpagebox"                      => Number::new(0));
  DefRegister!("\\pdfprependkern"                  => Number::new(0));
  DefRegister!("\\pdfsuppressptexinfo"             => Number::new(0));
  DefRegister!("\\pdfsuppresswarningdupdest"       => Number::new(0));
  DefRegister!("\\pdfsuppresswarningdupmap"        => Number::new(0));
  DefRegister!("\\pdfsuppresswarningpagegroup"     => Number::new(0));
  // pdfTeX 1.40.24 `\showstream` (IniTeX -1): an open `\openout` stream it names takes the `\show` output
  // (tex_debugging.rs). expl3 aliases it `\tex_showstream:D`, which `\iow_show:n` (lthooks' `\ShowHook`) writes to
  // (expl3-code.tex:1338, :12052-12058).
  DefRegister!("\\showstream"                      => Number::new(-1));

  // Dimen Registers
  DefRegister!("\\pdfhorigin"         => Dimension!("1in"));
  DefRegister!("\\pdfvorigin"         => Dimension!("1in"));
  DefRegister!("\\pdfpagewidth"       => Dimension!("0pt"));
  DefRegister!("\\pdfpageheight"      => Dimension!("0pt"));
  DefRegister!("\\pdflinkmargin"      => Dimension!("0pt"));
  DefRegister!("\\pdfdestmargin"      => Dimension!("0pt"));
  DefRegister!("\\pdfthreadmargin"    => Dimension!("0pt"));
  DefRegister!("\\pdfpxdimen"         => Dimension!("0pt"));
  DefRegister!("\\pdfeachlinedepth"   => Dimension!("0pt"));
  DefRegister!("\\pdfeachlineheight"  => Dimension!("0pt"));
  DefRegister!("\\pdffirstlineheight" => Dimension!("0pt"));
  DefRegister!("\\pdfignoreddimen"    => Dimension!("0pt"));
  DefRegister!("\\pdflastlinedepth"   => Dimension!("0pt"));

  // Token Registers
  DefRegister!("\\pdfpagesattr"     => Tokens!());
  DefRegister!("\\pdfpageattr"      => Tokens!());
  DefRegister!("\\pdfpageresources" => Tokens!());
  DefRegister!("\\pdfpkmode"        => Tokens!());

  // \lx@directlua — the LuaTeX escape, evaluated in a persistent external
  // `texlua` (see `lua_bridge.rs`; user directive 2026-08-31: a Lua
  // interpreter may be assumed wherever TeX Live is installed). LuaTeX
  // manual §2.1/§10.3 semantics: the general text is EXPANDED, executed as
  // one chunk in the job-persistent Lua state, and whatever it
  // `tex.print`/`tex.sprint`s is inserted back into the input and read with
  // CURRENT catcodes. A Lua error, or a host without texlua, degrades to an
  // empty expansion with an Info — the content-carrying uses (compute +
  // print) work; node/callback-layer uses are out of scope (bridge docs).
  // Deliberately NOT exposed as `\directlua`: that name's mere EXISTENCE is
  // the LuaTeX-detection probe for babel and friends (`\ifx\directlua
  // \@undefined`), and defining it flipped 26 suite tests onto luatex code
  // paths. Consumers (luacode.sty binding, future opt-ins) use the `\lx@`
  // name; the engine keeps its pdfTeX-model identity.
  DefMacro!("\\lx@directlua XGeneralText", sub[(body)] {
    // XGeneralText already performed the \edef-like PARTIAL expansion while
    // scanning, honoring \noexpand — a second Expand! here re-expanded the
    // no-longer-protected \csname in babel's `[[\noexpand\csname
    // bbl@error\endcsname{]]` idiom, and the resulting macro call ate the
    // Lua text mid-chunk ("unfinished long string", luababel.def L204).
    // Real-engine ground truth (luatex 1.22 probe, 2026-08-31): a \par
    // token in the body (e.g. a blank line inside the chunk) contributes
    // NOTHING to the string Lua receives — `\directlua{ local x = 1 \par
    // @@@ }` errors near '@', not near '\' — while other unexpandable CSes
    // keep their backslash form (`\relax` errors near '\').
    let par = T_CS!("\\par");
    let kept: Vec<Token> = body
      .unlist()
      .into_iter()
      .filter(|t| t != &par)
      .collect();
    let chunk = Tokens::new(kept).to_string();
    match crate::lua_bridge::lua_exec(&chunk)? {
      Ok(out) if out.is_empty() => Tokens!(),
      Ok(out) => Tokenize!(TeXString::assembled(out)),
      Err(msg) => {
        // Include the (expanded) chunk head: "not evaluated" without the
        // text we actually sent is undiagnosable — Lua's own [string "…"]
        // excerpt shows the SOURCE author's text, not our expansion of it.
        let head: String = chunk.chars().take(160).collect();
        Info!(
          "lua",
          "directlua",
          s!("\\directlua chunk not evaluated: {msg} | chunk head: {head}")
        );
        Tokens!()
      },
    }
  });
  // \luaescapestring <general text> — escape the text for inclusion inside a
  // Lua string literal (LuaTeX manual: precedes \ " ' and newline with \).
  // XGeneralText already performed the partial expansion while scanning. A second
  // Expand! here over-expanded unexpanded/robust macros inside arguments (e.g.
  // luwa-ul's \unexpanded\expandafter{\underLineKK@test@contents}).
  DefMacro!("\\lx@luaescapestring XGeneralText", sub[(body)] {
    let s = writable_tokens(&body);
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
      match c {
        '\\' | '"' | '\'' => {
          out.push('\\');
          out.push(c);
        },
        '\n' => out.push_str("\\n"),
        _ => out.push(c),
      }
    }
    Tokens!(ExplodeChars!(out))
  });
  // `\primitive` and `\Uchar` are NOT pdfTeX primitives (pdfTeX has only
  // `\pdfprimitive`); `\ifdefined\Uchar` is a Unicode-engine detection probe
  // (ucharcat.sty, math-operator.sty), so both live in the `luatex` profile of
  // latexml.sty. `\Ucharcat` below is the one deliberate exception (expl3's
  // `\char_generate` path, see its note). Guard:
  // `perfect_kernel_batch56::unicode_engine_primitives_stay_undefined_under_pdftex`.
  // \Ucharcat <charcode> <catcode> — XeTeX/LuaTeX Unicode-engine primitive that
  // builds a single char token of the given Unicode scalar + catcode. LaTeXML is
  // Unicode-native, so we provide it (real pdfTeX lacks it). Defining it flips
  // expl3's `\char_generate` (`\if_cs_exist:N \tex_Ucharcat:D`, expl3-code.tex
  // L9210) from the 8-bit `\lowercase{\noexpand~}` active-char trick — which our
  // `\special_relax`/`\noexpand` representation cannot store faithfully (it drops
  // the shadowed char, baking 246 bare `\special_relax` into the dump, e.g.
  // l3text's `\c__text_purify_*` accent tables, and breaking `\codepoint_generate`
  // for combining marks like U+0300) — to the direct charcode+catcode path.
  // Blast radius is tiny: `\Ucharcat` appears only in `\char_generate` across all
  // of expl3 (3 mentions, all there).

  DefMacro!(T_CS!("\\Ucharcat"), None, {
    let charcode = read_number()?.value_of();
    let catcode = read_number()?.value_of();
    match char::from_u32(charcode as u32) {
      Some(ch) => vec![CharToken!(ch, Catcode::from(catcode as u8))],
      None => Vec::new(),
    }
  });

  // Expandable Commands
  // The runtime tree's pdfTeX revision, as its banner's (Perl's is 19, pdfTeX.pool.ltxml:91). latex.ltx:22153-22166
  // reads glyphtounicode.tex inside an `\edef` for a pdfTeX before 1.40.22, which a LaTeX `\input` there breaks
  // (issue 1277, `\input glyphtounicode-cmex` appended; pdftex at revision 19 errs the same; OXIDIZED_DESIGN_DIVERGENCES #1272).
  // Token bodies, as Perl's, so `\meaning` shows the number (`macro:->28`); the dump's expl3 copies alias these.
  let year = crate::dump_paths::detect_ambient_texlive_year().unwrap_or(2025);
  let (revision, kpathsea) = pdftex_release(year);
  def_macro(
    T_CS!("\\pdftexrevision"),
    None,
    Tokens::new(ExplodeText!(revision)),
    None,
  )?;
  // pdfTeX's banner, of the runtime tree's TeX Live year (Perl's is empty, pdfTeX.pool.ltxml:93): documents parse it
  // for that year — 2309.17381's `\def\gettexliveversion#1(#2 #3 #4#5#6#7#8)#9\relax{#4#5#6#7}` chose a command's
  // arity by it, and an empty banner ran its argument off the paragraph (the error-limit Fatal).
  let banner = s!(
    "This is pdfTeX, Version 3.141592653-2.6-1.40.{revision} (TeX Live {year}) kpathsea version {kpathsea}"
  );
  def_macro(
    T_CS!("\\pdftexbanner"),
    None,
    Tokens::new(ExplodeText!(banner)),
    None,
  )?;
  // pdfTeX manual §8.11: `\pdfcreationdate` expands to the PDF date string
  // `D:YYYYMMDDhhmmss±hh'mm'` of the job start. datetime2.sty:46-48 seeds
  // `\dtm@pdfcreationdate` from it and its `\@dtm@parsepdfdate` splits the
  // fixed-width fields (L1500+); an empty expansion (the old no-op) left
  // `\@dtm@currentminute`… undefined and `\DTMnow` erroring (chemformula /
  // cnltx manuals). Same clock as `\year`/`\time` (SOURCE_DATE_EPOCH honored).
  DefMacro!("\\pdfcreationdate", sub[_args] { pdf_creation_date() });
  def_macro_noop("\\pdfpageref Number")?;
  def_macro_noop("\\pdfxformname Number")?;
  // A font identifier (tex.web §577 `scan_font_ident`), not one token: `\pdfincludechars \textfont1{…}`. The font
  // queries answer a number and a size, not Perl's nothing (pdfTeX.pool:97-99; `pdf_font_feedback`).
  DefMacro!("\\pdffontname", sub[_args] { pdf_font_feedback("fontname") });
  DefMacro!("\\pdffontobjnum", sub[_args] { pdf_font_feedback("fontobjnum") });
  DefMacro!("\\pdffontsize", sub[_args] { pdf_font_feedback("fontsize") });
  DefMacro!("\\pdfincludechars", sub[_args] {
    read_pdf_font_ident()?;
    read_general_text()?;
    Tokens::new(Vec::new())
  });
  def_macro_noop("\\leftmarginkern Number")?;
  def_macro_noop("\\rightmarginkern Number")?;
  // pdfTeX escape primitives — real implementations, output format verified
  // against live pdfTeX (TL2025, 2026-08-31):
  //   \pdfescapehex{Hello z}   → 48656C6C6F207A        (UPPERCASE hex)
  //   \pdfunescapehex{48656C6C6F} → Hello
  //   \pdfescapestring{a(b)c\ d} → a\(b\)c\\\040d      ((, ), \ backslashed;
  //                                 bytes <33 or >126 as \nnn octal)
  //   \pdfescapename{a b/c#d}  → a#20b#2Fc#23d         (#XX uppercase hex for
  //                                 bytes outside !..~ and PDF delimiters)
  // pdfTeX reads the text of these, `\pdfmdfivesum`, `\pdffilesize`,
  // `\pdffilemoddate` and `\pdffiledump` with `scan_pdf_ext_toks` (tex.web
  // §473 `scan_toks(false, true)` at `absorbing` status), hence `GeneralText`
  // (Perl's pdfTeX.pool:100-124 reads them as `{}`, which a file's end would
  // make a macro argument's "use of", batch W9).
  DefMacro!("\\pdfescapehex GeneralText", sub[(arg)] {
    let s = Expand!(arg).to_string();
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
      out.push_str(&format!("{b:02X}"));
    }
    Tokens!(Explode!(out))
  });
  DefMacro!("\\pdfunescapehex GeneralText", sub[(arg)] {
    let s = Expand!(arg).to_string();
    let hex: Vec<u8> = s.bytes().filter(u8::is_ascii_hexdigit).collect();
    let mut out = String::with_capacity(hex.len() / 2);
    for pair in hex.chunks(2) {
      // pdfTeX pads a trailing lone digit with 0 (low nibble).
      let hi = (pair[0] as char).to_digit(16).unwrap_or(0);
      let lo = if pair.len() > 1 {
        (pair[1] as char).to_digit(16).unwrap_or(0)
      } else {
        0
      };
      out.push(char::from((hi * 16 + lo) as u8));
    }
    Tokens!(Explode!(out))
  });
  DefMacro!("\\pdfescapestring GeneralText", sub[(arg)] {
    let s = Expand!(arg).to_string();
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
      match b {
        b'(' | b')' | b'\\' => {
          out.push('\\');
          out.push(char::from(b));
        },
        33..=126 => out.push(char::from(b)),
        _ => out.push_str(&format!("\\{b:03o}")),
      }
    }
    Tokens!(Explode!(out))
  });
  DefMacro!("\\pdfescapename GeneralText", sub[(arg)] {
    let s = Expand!(arg).to_string();
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
      let is_delim = matches!(
        b,
        b'#' | b'/' | b'%' | b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}'
      );
      if (33..=126).contains(&b) && !is_delim {
        out.push(char::from(b));
      } else {
        out.push_str(&format!("#{b:02X}"));
      }
    }
    Tokens!(Explode!(out))
  });
  // pdftex.web `if_pdfprimitive_code`, `if_pdfabs_num_code`, `if_pdfabs_dim_code`. Left undefined (as by Perl), one in
  // a skipped branch does not nest, and the branch ends at its `\fi`.
  DefConditional!("\\ifpdfprimitive Token", sub[(token)] { is_tex_primitive(&token) });
  DefConditional!("\\ifpdfabsnum Number Relation Number", sub[(u, rel, v)] {
    compare(u.value_of().abs(), rel, v.value_of().abs())
  });
  DefConditional!("\\ifpdfabsdim Dimension Relation Dimension", sub[(u, rel, v)] {
    compare(u.value_of().abs(), rel, v.value_of().abs())
  });
  // pdfTeX §"random numbers": `\pdfuniformdeviate <number>` expands to a
  // pseudo-random integer in [0, number) (negative bounds mirror), and
  // `\pdfnormaldeviate` to a normal deviate scaled by 2^16, both from a
  // generator seeded by `\pdfsetrandomseed`/`\pdfrandomseed`. Perl
  // (pdfTeX.pool:110-111) makes them empty macros that also EAT the next
  // token — expl3's `\int_rand:nn` (`\tex_uniformdeviate:D 268435456
  // \__fp_sep:`, expl3-code.tex:21876) lost its `\__fp_sep:` and every random
  // integer collapsed to the midpoint, so rejection-sampling loops ("draw
  // until distinct": randintlist-l3 manual, `\randintlist`) never terminate
  // (TokenLimit). A deterministic generator (fixed seed unless the document
  // sets one) keeps conversions reproducible while giving real distributions.
  DefMacro!("\\pdfuniformdeviate Number", sub[(n)] {
    let n = n.value_of();
    let r = pdftex_random_next();
    let v = if n == 0 { 0 } else { (r % n.unsigned_abs()) as i64 * n.signum() };
    Tokens!(Explode!(v.to_string()))
  });
  DefMacro!("\\pdfnormaldeviate", sub[_args] {
    // Box-Muller on two uniforms, scaled like pdfTeX (mean 0, sd 65536).
    let u1 = (pdftex_random_next() % 1_000_000 + 1) as f64 / 1_000_001.0;
    let u2 = (pdftex_random_next() % 1_000_000) as f64 / 1_000_000.0;
    let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
    Tokens!(Explode!(((z * 65536.0) as i64).to_string()))
  });
  // pdfTeX \pdfmdfivesum syntax:
  //   \pdfmdfivesum <general text>      (MD5 of literal string)
  //   \pdfmdfivesum file <general text> (MD5 of file contents)
  // (The Perl port's `Number {}` signature was wrong — there is NO leading
  // number argument.) REAL implementation (inline RFC 1321, unit-tested
  // against the standard vectors): live pdfTeX prints the digest as
  // UPPERCASE hex (`\pdfmdfivesum{abc}` → 900150983CD24FB0D6963F7D28E17F72,
  // verified TL2025 2026-08-31). Witness 2407.02288 (pdfx.sty's
  // `\edef\xmp@docid{\pdfx@mdfivesum{\jobname}}`).
  DefMacro!("\\pdfmdfivesum PeeksNothing OptionalMatch:file GeneralText", sub[(file_kw, arg)] {
    let text = Expand!(arg).to_string();
    let digest = if file_kw.is_some() {
      match find_file(&text, None).and_then(|p| std::fs::read(&p).ok()) {
        Some(bytes) => md5_hex_upper(&bytes),
        // pdfTeX yields the empty string for an unreadable file.
        None => String::new(),
      }
    } else {
      md5_hex_upper(text.as_bytes())
    };
    Tokens!(Explode!(digest))
  });
  DefMacro!("\\pdffilesize GeneralText", sub[(file)] {
    // used in expl3's \__file_full_name:n , among others: l3file's existence test, so a refused name is a probe's
    // Warning when confined (OXIDIZED_DESIGN_DIVERGENCES #1183; ctex's `\file_if_exist:nTF` of Menlo.ttc, 1311.4402)
    let filepath = Expand!(file).to_string();
    if let Some(path) = ::latexml_core::util::pathname::probing(|| find_file(&filepath, None)) {
      // A `filecontents`-written file is VIRTUAL here (pdfTeX sees a real
      // one): expl3's `\file_full_name:n` existence test is this size, so an
      // `\ior_open:Nn` of such a file found nothing. Guard:
      // `perfect_kernel_batch54::read_consumes_the_physical_line_across_catcode_regimes`.
      if let Some(content) = ::latexml_core::binding::virtual_files::vfs_read(&path) {
        Explode!(content.len())
      } else {
        match std::fs::metadata(&path) {
          Ok(meta) => Explode!(meta.len()),
          Err(_) => Vec::new(),
        }
      }
    } else {
      Vec::new() } });
  // `D:YYYYMMDDhhmmss±hh'mm'` in LOCAL time — verified against live pdfTeX
  // (TL2025 2026-08-31: `D:20260831120047-04'00'`). Empty expansion for a
  // file that does not resolve, matching pdfTeX.
  DefMacro!("\\pdffilemoddate GeneralText", sub[(file)] {
    use chrono::{DateTime, Local};
    let filepath = Expand!(file).to_string();
    let formatted = ::latexml_core::util::pathname::probing(|| find_file(&filepath, None))
      .and_then(|p| std::fs::metadata(&p).ok())
      .and_then(|m| m.modified().ok())
      .map(|t| {
        let dt: DateTime<Local> = t.into();
        // %z gives ±hhmm; pdfTeX writes ±hh'mm'
        let z = dt.format("%z").to_string();
        let (zh, zm) = z.split_at(3);
        format!("{}{}'{}'", dt.format("D:%Y%m%d%H%M%S"), zh, zm)
      })
      .unwrap_or_default();
    Tokens!(Explode!(formatted))
  });
  def_macro_noop("\\pdffiledump GeneralText")?;
  // DefMacro(""\pdfcolorstackinit {}",None);

  // Read-only registers
  DefRegister!("\\pdftexversion"           => Number::new(140));
  DefRegister!("\\pdflastobj"              => Number::new(0));
  DefRegister!("\\pdflastxform"            => Number::new(0));
  DefRegister!("\\pdflastximage"           => Number::new(0));
  DefRegister!("\\pdflastximagepages"      => Number::new(0));
  DefRegister!("\\pdflastannot"            => Number::new(0));
  DefRegister!("\\pdflastlink"             => Number::new(0));
  DefRegister!("\\pdflastxpos"             => Number::new(0));
  DefRegister!("\\pdflastypos"             => Number::new(0));
  DefRegister!("\\pdflastdemerits"         => Number::new(0));
  DefRegister!("\\pdfelapsedtime"          => Number::new(0));
  DefRegister!("\\pdfrandomseed"           => Number::new(0));
  DefRegister!("\\pdfshellescape"          => Number::new(0));
  DefRegister!("\\pdflastximagecolordepth" => Number::new(0));
  DefRegister!("\\pdfretval"               => Number::new(0));

  // \pdfximage [rule spec] [attr spec] [page spec] [colorspace spec] [pdf box spec] general text (h, v, m)
  // (pdfTeX manual, `\pdfximage`): `width`/`height`/`depth` <dimen> in any order, `attr` <general text>,
  // `page` <number> or `named` <general text>, `colorspace` <number>, one of `mediabox` `cropbox` `bleedbox`
  // `trimbox` `artbox`, then the file name. It registers the image and sets `\pdflastximage` (its object number)
  // and `\pdflastximagepages` (a PDF's page count, 1 for bitmaps — pdfTeX manual §8.9). No PDF emission here, but
  // the two registers are real (batch 56ap): pdfpages' `\AM@getpagecount` (pppdftex.def:79-82), the l3 backend's
  // page count in the DVI persona (latexml.sty hook) and any document testing `\pdflastximagepages` read them; and
  // `\pdfximagebbox` reports the image's box. Drivers: 2406.14142 (`\pdfximage{...}` in a graphics-bbox-precompute
  // path), notebeamer-demo; pinlabel.sty:588-592 (`\pdfximage cropbox {<fig>.pdf}`, then `\pdfximagebbox`:
  // 1310.1838, 1904.09721). A leading `[...]` is skipped, as before.
  DefPrimitive!("\\pdfximage", sub[_args] {
    skip_spaces()?;
    if if_next(T_OTHER!("["))? {
      // discard up to matching `]`
      while let Some(t) = read_token()? {
        if matches!(t.get_catcode(), Catcode::OTHER) && t.to_string() == "]" {
          break;
        }
      }
    }
    while read_keyword(&["width", "height", "depth"])?.is_some() {
      read_dimension()?;
    }
    if read_keyword(&["attr"])?.is_some() {
      read_balanced_text(ExpansionLevel::Off, true)?;
    }
    let mut page = 1;
    if read_keyword(&["named"])?.is_some() {
      read_balanced_text(ExpansionLevel::Off, true)?;
    } else if read_keyword(&["page"])?.is_some() {
      page = u32::try_from(read_number()?.value_of()).unwrap_or(1);
    }
    if read_keyword(&["colorspace"])?.is_some() {
      read_number()?;
    }
    // The box keyword is read but not honoured: the box reported is the page's CropBox, else its MediaBox (a
    // CropBox defaults to the MediaBox), which is pdfTeX's default box and pinlabel's `cropbox`.
    read_keyword(&["mediabox", "cropbox", "bleedbox", "trimbox", "artbox"])?;
    skip_spaces()?;
    // pdfTeX reads every `<general text>` with `scan_pdf_ext_toks`, i.e.
    // tex.web's `scan_toks(false, true)` at `absorbing` status — expanded, as an
    // `\edef` is: pinlabel.sty:588 names the file `{\@filestem.pdf}`, which read
    // unexpanded found nothing and gave the figure a 0pt box (1904.09721).
    let file = read_balanced_text(ExpansionLevel::Partial, true)?.to_string();
    let name = file.trim().trim_matches(|c| c == '{' || c == '}').trim().to_string();
    // (one name to the document, whatever extensions it is tried with: a refused one is reported once)
    let found = pathname::requested_as(&name, || {
      find_file(&name, None).or_else(|| {
        // pdfTeX's default extension search order for `\pdfximage`
        [".pdf", ".png", ".jpg", ".jpeg", ".PDF", ".PNG", ".JPG"]
          .iter()
          .find_map(|ext| find_file(&format!("{name}{ext}"), None))
      })
    });
    let (pages, bbox) = found
      .map_or((0, None), |found| ximage_pages_and_box(std::path::Path::new(&found), page));
    let next = match lookup_register("\\pdflastximage", Vec::new())? {
      Some(RegisterValue::Number(n)) => n.0 + 1,
      _ => 1,
    };
    assign_register("\\pdflastximage", RegisterValue::Number(Number::new(next)), Some(Scope::Global), Vec::new())?;
    assign_register("\\pdflastximagepages", RegisterValue::Number(Number::new(i64::from(pages))), Some(Scope::Global), Vec::new())?;
    let [llx, lly, urx, ury] = bbox.unwrap_or([0.0; 4]);
    assign_value(&format!("pdf_ximage_bbox_{next}"), Stored::String(pin(format!("{llx} {lly} {urx} {ury}"))), Some(Scope::Global));
    Ok(vec![])
  });
  // \pdfximagebbox <image number> <1-4> (expandable): the image's box corner llx, lly, urx or ury, as pdfTeX prints
  // it: the bp value in scaled points, printed in pt as catcode-12 characters, `pt` included (pdftex.web
  // `pdf_ximage_bbox_code` through `conv_toks`). An unknown image, or a corner outside 1-4, gives 0.0pt.
  DefMacro!("\\pdfximagebbox Number Number", sub[(image, corner)] {
    Ok(pdf_ximage_bbox(image.value_of(), corner.value_of()))
  });
  // \pdfrefximage object number (h, v, m) — discard the object number
  def_primitive_noop("\\pdfrefximage Number")?;
  // \pdfrefobj object_number / \pdfrefxform xform_number — discard the
  // number; no PDF output. pdfTeX-only primitives invoked by some
  // packages that declare-then-reference pdf objects (e.g. zref-savepos
  // path on certain papers). Witness cluster: arXiv:2506.21632 / .08091.
  def_primitive_noop("\\pdfrefobj Number")?;
  // \pdfrefxform <form number> places the form XObject `\pdfxform` made of a box (pdfTeX manual §`\pdfrefxform`), as
  // often as it is referenced: here the box `\pdfxform` kept, as `\copy` sets one. xsavebox's `\xsbox`/`\xusebox`
  // (xsavebox.sty:120-122, :298, :325, through pdfbase's `\pbs_pdfxform:nnnnn`/`\pbs_pdfrefxform:n`) saved a box this way
  // and printed an empty one of its size (biblatex-ext's open-access symbols, biblatex-ext.tex:3938-4022). Perl defines
  // neither (pdfTeX.pool.ltxml:96 `\pdfxformname` only; OXIDIZED_DESIGN_DIVERGENCES #788). Guard `perfect_kernel_batch78a::xsavebox_saved_box_prints_its_content`.
  DefPrimitive!("\\pdfrefxform Number", sub[(number)] {
    match lookup_value(&s!("pdfxform@{}", number.value_of())) {
      Some(Stored::Digested(form)) => Ok(vec![form]),
      _ => Ok(Vec::new()),
    }
  });
  // \pdfxform [attr <general text>] [resources <general text>] <box number>
  // makes a form XObject of the box and numbers it in `\pdflastxform`. Nothing
  // is written here; the number is what the caller keeps (media9's pdfbase
  // `\pbs_pdfxform:nnnnn`, pdfbase.sty:426, in PDF output: arXiv 2605.10543).
  // The box is made void, "as `\box` does" (pdftex manual §`\pdfxform`); its content is the form's, which
  // `\pdfrefxform` places.
  DefPrimitive!("\\pdfxform", sub[_args] {
    for keyword in ["attr", "resources"] {
      if read_keyword(&[keyword])?.is_some() {
        skip_filler()?;
        let _ = read_balanced_text(ExpansionLevel::Off, true)?;
      }
    }
    let number = read_number()?;
    let form = remove_value(&format!("box{}", number.value_of()));
    let next = match lookup_register("\\pdflastxform", Vec::new())? {
      Some(RegisterValue::Number(n)) => n.0 + 1,
      _ => 1,
    };
    if let Some(form @ Stored::Digested(_)) = form {
      assign_value(&s!("pdfxform@{next}"), form, Some(Scope::Global));
    }
    assign_register("\\pdflastxform", RegisterValue::Number(Number::new(next)), Some(Scope::Global), Vec::new())?;
  });
  // \pdfannot annot type spec (h, v, m)
  // \pdfendlink (h, m)
  def_primitive_noop("\\pdfendlink")?;
  // \pdfoutline outline spec (h, v, m) — `[attr spec] action spec [count
  // number] general text` (pdfTeX manual §8.13); `\pdfdest dest spec` is
  // `name/num <spec> <dest kind>` (§8.14; kinds `xyz [zoom N]`, `fit`,
  // `fith`, `fitv`, `fitb`, `fitbh`, `fitbv`, `fitr <rule spec>`). Both
  // produce PDF navigation only, but the spec MUST be consumed — a bare
  // no-op leaked `attr`/`user` into the text (tools-overview.tex:93
  // `\pdfoutline attr {…} user {…} {[#1]}`; Perl pdfTeX.pool:179-180 only
  // comments them, KPE #162). Guards:
  // `perfect_kernel_batch54::pdfoutline_and_pdfdest_consume_their_specs`.
  DefParameterType!(OutlineSpecification, reader => reader!(_args, _extra, {
    read_outline_spec("\\pdfoutline", false)?;
  }), optional => true);
  def_primitive_noop("\\pdfoutline OutlineSpecification")?;
  DefParameterType!(DestSpecification, reader => reader!(_args, _extra, {
    read_dest_spec("\\pdfdest")?;
  }), optional => true);
  def_primitive_noop("\\pdfdest DestSpecification")?;
  // \pdfstartlink [rule spec] [attr spec] action spec (h, m), pdfTeX manual §8.12, the rule spec any of
  // `width`/`height`/`depth <dimen>`. The link is PDF navigation, but the spec must be consumed: as a bare no-op
  // (Perl pdfTeX.pool:176) `attr {…} goto name {…}` fell into the text — AAAI papers, which may not load hyperref,
  // write their links so (2609.00161: a label's `_` in `goto name {impact.eq:iws_objective}`).
  DefParameterType!(LinkSpecification, reader => reader!(_args, _extra, {
    read_link_spec("\\pdfstartlink")?;
  }), optional => true);
  def_primitive_noop("\\pdfstartlink LinkSpecification")?;
  // \pdfsavepos (h, v, m)

  // See lxRDFa for ideas how this info might be used!
  def_macro_noop("\\pdfinfo{}")?;

  // Ugh, what a mess of ugly syntax....
  // `\pdfcatalog <general text> [openaction <action spec>]` (pdftex-syntax.tex:483): the action spec is read whole, as
  // `\pdfstartlink`'s (Perl pdfTeX.pool reads `openaction` and `user`/`goto` only, leaving the rest as text).
  DefParameterType!(OpenActionSpecification, reader => reader!(_args, _extra, {
    read_open_action("\\pdfcatalog")?;
  }), optional => true);

  // Perl: DefParameterType('OpenAnnotSpecification', sub { ... }, optional, undigested).
  // pdfTeX's object/annotation type spec, read and discarded (`read_object_spec`).
  DefParameterType!(OpenAnnotSpecification, reader => reader!(_args, _extra, {
    read_object_spec(false)?;
  }), optional => true);

  // \pdfannot — read annotation spec and discard. Perl pdfTeX.pool L173.
  def_primitive_noop("\\pdfannot OpenAnnotSpecification")?;
  // \pdfobj — same shape. Perl pdfTeX.pool L219.
  def_primitive_noop("\\pdfobj OpenAnnotSpecification")?;

  def_macro_noop("\\pdfcatalog{} OpenActionSpecification")?;
  def_macro_noop("\\pdfnames{}")?;
  def_macro_noop("\\pdftrailer{}")?;
  // \pdftrailerid{<id>} — pdfTeX primitive that overrides the PDF
  // trailer ID. Used by `anonymous-review` style preamble redaction
  // (e.g. `\pdftrailerid{redacted}`). No-op for HTML/XML output.
  // Witness 2403.06807.
  def_macro_noop("\\pdftrailerid{}")?;
  def_macro_noop("\\pdfmapfile{}")?;
  def_macro_noop("\\pdfmapline{}")?;
  // \pdffontattr font general text (pdftex.web §1561 [Implement \pdffontattr]); the attributes are PDF-only.
  DefPrimitive!("\\pdffontattr", sub[_args] {
    read_pdf_font_ident()?;
    read_general_text()?;
  });
  // \pdffontexpand font expand spec
  // \vadjust [ pre spec ] filler { vertical mode material } (h, m)
  def_macro_noop("\\quitvmode")?;
  // \pdfliteral [ pdfliteral spec ] general text (h, v, m). The spec keyword
  // is scanned with expansion, as pdfTeX's `scan_keyword` does: accsupp's
  // pdftex driver writes `\pdfliteral\ACCSUPP@pdfliteral{…}` with the keyword
  // `page` behind a macro (accsupp.sty:193, accsupp-pdftex.def), which the
  // unexpanded match missed, leaving the `{` unread ("Expected opening '{'",
  // 480× in arXiv 2605.21262 once PDF output became the default; Perl's
  // binding, pdfTeX.pool.ltxml:199, is the same unexpanded match).
  // `shipout` (pdfTeX 1.40.25) precedes the spec (pdftex manual §`\pdfliteral`);
  // the general text's `<filler>` is skipped as for the GeneralText parameter.
  DefPrimitive!("\\pdfliteral", sub[_args] {
    read_pdfliteral_operands(&["direct", "page"])?;
  });
  // \special pdfspecial spec
  // \pdfresettimer
  def_primitive_noop("\\pdfresettimer")?;
  def_primitive_noop("\\pdfresettimerresettimer")?;
  // \pdfsetrandomseed number
  DefPrimitive!("\\pdfsetrandomseed Number", sub[(seed)] {
    let seed = seed.value_of();
    assign_register("\\pdfrandomseed", RegisterValue::Number(Number::new(seed)), Some(Scope::Global), Vec::new())?;
    pdftex_random_seed(seed);
  });
  // \pdfnoligatures font (really a Token, but at this stub level we
  // just need to consume a single token argument)
  def_primitive_noop("\\pdfnoligatures Token")?;
  // \pdfsavepos — saves current (x, y) page position into
  // \pdflastxpos / \pdflastypos. Stub as no-op; the position is never
  // actually computed in our XML output so the saved values stay 0.
  // zref-savepos.sty L57-63 PackageErrors out if \pdfsavepos is
  // undefined ("not supported"); making it defined lets zref-savepos
  // proceed normally. linegoal.sty's gated code uses \globcount /
  // \globdimen — both of which are now defined in etex.rs (L545/547)
  // so the linegoal cascade is no longer a concern.
  // Witnesses (zref-savepos): 2503.15628, 2503.18497, 2504.03449,
  // 2504.03565, 2504.05447, 2504.05890.
  def_primitive_noop("\\pdfsavepos")?;
  // \pdfthread (h, v, m) and \pdfstartthread (v, m) read a thread spec (pdftex-syntax.tex:623, :635): as bare no-ops
  // their `num 1`/`name {…}` fell into the text; \pdfendthread (v, m) reads nothing.
  DefPrimitive!("\\pdfthread", sub[_args] { read_thread_spec("\\pdfthread")?; });
  DefPrimitive!("\\pdfstartthread", sub[_args] { read_thread_spec("\\pdfstartthread")?; });
  def_primitive_noop("\\pdfendthread")?;
  // \pdfinterwordspaceon / \pdfinterwordspaceoff / \pdffakespace (pdfTeX 1.40.15): fake interword spaces in the PDF's
  // text layer, for copy and paste; nothing to do in XML. dgruyter.sty:1226 `\pdfinterwordspaceon` (2205.10368; Perl's
  // pdfTeX.pool has none either).
  def_primitive_noop("\\pdfinterwordspaceon")?;
  def_primitive_noop("\\pdfinterwordspaceoff")?;
  def_primitive_noop("\\pdffakespace")?;
  // Per-font extension codes (match \lpcode / \rpcode pattern)
  DefRegister!("\\lpfcode Token Number", Number::new(0));
  DefRegister!("\\rpfcode Token Number", Number::new(0));
  // pdftex.web "primitive_code": the next name with its primitive meaning; Perl (pdfTeX.pool:208) runs what it means now,
  // so 2609.13328's `\def\year{\pdfprimitive\year}` never ends.
  DefMacro!("\\pdfprimitive Token", sub[(token)] { primitive_named(token) });

  // \pdfcolorstack <stack number> set|push <general text> | pop | current: the operands are discarded, no PDF colour
  // operator is written. `current` reads no text, as `pop` (pdflatex: `\pdfcolorstack0 current Q` prints Q; Perl
  // pdfTeX.pool L210 reads a text after every action but `pop`).
  DefPrimitive!("\\pdfcolorstack", sub[_args] { read_colorstack_operands()?; });
  // pdfTeX manual §8.13 `\pdfcolorstackinit [page] [direct] {<general text>}`
  // expands to the number of a new colour stack (0 is the default page stack).
  // No PDF colour operators are written here, but expl3's pdftex backend keeps
  // the number (l3backend-pdftex.def `\__kernel_color_backend_stack_init:Nnn`
  // `\int_const:Nn #1 {\tex_pdfcolorstackinit:D …}`), and its alias exists only
  // when the primitive does at format time (expl3-code.tex:675). With PDF
  // output the default (the K6 ruling, 2026-09-24) that backend is the one
  // expl3 loads.
  DefMacro!("\\pdfcolorstackinit", sub[_args] { pdf_colorstack_init() });
  // `\pdfrunninglinkoff`/`\pdfrunninglinkon` suspend and resume a link across
  // page breaks; links are not paginated here.
  def_primitive_noop("\\pdfrunninglinkoff")?;
  def_primitive_noop("\\pdfrunninglinkon")?;
  // pdfTeX manual (pdftex.tex:3253-3264) `\pdfsetmatrix {<matrix>}`: an unexpandable command that
  // reads its matrix as a general text (Perl pdfTeX.pool:223 reads nothing and the
  // matrix printed: synthslant-gauge "1 0 .05 1" in each table cell; pm-isomath,
  // bxtexlogo, unravel). Guard: `perfect_kernel_batch61::pdfsetmatrix_reads_its_matrix`.
  def_primitive_noop("\\pdfsetmatrix GeneralText")?;
  def_macro_noop("\\pdfsave")?;
  def_macro_noop("\\pdfrestore")?;

  // general text → { balanced text }
  // attr spec → attr general text
  // resources spec → resources general text
  // rule spec → ( width | height | depth ) dimension [ rule spec ]
  // object type spec → reserveobjnum |
  // [ useobjnum number ]
  // [ stream [ attr spec ] ] object contents
  // annot type spec → reserveobjnum |
  // [ useobjnum number ] [ rule spec ] general text
  // object contents → file spec | general text
  // xform attr spec → [ attr spec ] [ resources spec ]
  // image attr spec → [ rule spec ] [ attr spec ] [ page spec ] [ colorspace spec ] [ pdf box spec
  // ] outline spec → [ attr spec ] action spec [ count number ] general text
  // action spec → user user-action spec | goto goto-action spec |
  // thread thread-action spec
  // user-action spec → general text
  // goto-action spec → numid |
  // [ file spec ] nameid |
  // [ file spec ] [ page spec ] general text |
  // file spec nameid newwindow spec |
  // file spec [ page spec ] general text newwindow spec
  // thread-action spec → [ file spec ] numid | [ file spec ] nameid
  // open-action spec → openaction action spec
  // colorspace spec → colorspace number
  // pdf box spec → mediabox | cropbox | bleedbox | trimbox | artbox
  // map spec → { [ map modifier ] balanced text }
  // map modifier → + | = | -
  // numid → num number
  // nameid → name general text
  // newwindow spec → newwindow | nonewwindow
  // dest spec → numid dest type | nameid dest type
  // dest type → xyz [ zoom number ] | fitr rule spec |
  // fitbh | fitbv | fitb | fith | fitv | fit
  // thread spec → [ rule spec ] [ attr spec ] id spec
  // id spec → numid | nameid
  // file spec → file general text
  // page spec → page number
  // expand spec → stretch shrink step [ autoexpand ]
  // stretch → number
  // shrink → number
  // step → number
  // pre spec → pre
  // pdfliteral spec → direct | page
  // pdfspecial spec → { [ pdfspecial id [ pdfspecial modifier ] ] balanced text }
  // pdfspecial id → pdf: | PDF:
  // pdfspecial modifier → direct:
  // stack action → set | push | pop | current

  DefMacro!("\\expanded XGeneralText", "#1");

  // pdftex.web `compare_strings`: each text is fully expanded and made a string by `tokens_to_string`, i.e. by
  // `show_token_list` (tex.web §292): a control word is written with `\escapechar` and a trailing space (§262
  // print_cs), a parameter character doubled. With the plain token text, `\relax` and `\string\relax\space` differed,
  // so expl3's `\str_if_eq:nn` failed l3regex's test for a compiled regex variable (`\__regex_compile_use_aux:w`
  // compares its meaning with `macro:->\__regex_branch:n`), and `\regex_replace_case_once:nN { \c_..._regex {…} }`
  // compiled the variable's name as a pattern ("Invalid character '_' following '\c' escape": datatool's numeric
  // parser, 2006.14937). Perl compares `ToString` (pdfTeX.pool.ltxml:277; KNOWN_PERL_ERRORS #1178).
  DefMacro!("\\pdfstrcmp XGeneralText XGeneralText", sub[(first,second)] {
    match writable_tokens(&first).cmp(&writable_tokens(&second)) {
     Ordering::Greater => Tokens!(T_OTHER!("1")),
     Ordering::Equal => Tokens!(T_OTHER!("0")),
     Ordering::Less => Tokens!(T_OTHER!("-"), T_OTHER!("1"))
    }
  });
  def_macro_noop("\\pdfglyphtounicode{}{}")?;

  // pdfTeX manual §8.14: `\pdfmatch [icase] [subcount <integer>] <general
  // text> <general text>` matches the POSIX extended regex (first text)
  // against the string (second text) and expands to `-1` (bad pattern), `0`
  // (no match) or `1`; `\pdflastmatch <integer>` expands to `<pos>-><text>`
  // for capture N of the last match (`-1->` when unset). Neither Perl nor
  // Rust defined them, so dataref.sty:374 `\let\dref@strmatch\pdfmatch` fed
  // `\ifnum` a bare CS (dataref-doc, chordbox; SHARED, pdflatex clean).
  // Guard: `perfect_kernel_batch56::pdfmatch_expands_to_a_match_flag`.
  DefMacro!("\\pdfmatch", sub[()] {
    let icase = read_keyword(&["icase"])?.is_some();
    let subcount: i64 = if read_keyword(&["subcount"])?.is_some() {
      read_number()?.value_of()
    } else {
      -1
    };
    skip_filler()?;
    let pattern = read_balanced_text(ExpansionLevel::Partial, true)?.to_string();
    skip_filler()?;
    let subject = read_balanced_text(ExpansionLevel::Partial, true)?.to_string();
    let pattern = if icase { format!("(?i){pattern}") } else { pattern };
    let mut groups: Vec<String> = Vec::new();
    let flag = match Regex::new(&pattern) {
      Err(_) => "-1",
      Ok(re) => match re.captures(&subject) {
        None => "0",
        Some(caps) => {
          let limit = if subcount < 0 { caps.len() } else { subcount as usize };
          for i in 0..caps.len().min(limit.max(1)) {
            groups.push(match caps.get(i) {
              Some(m) => format!("{}->{}", m.start(), m.as_str()),
              None => String::from("-1->"),
            });
          }
          "1"
        },
      },
    };
    AssignValue!("pdfTeX:lastmatch" => groups.join("\u{1}"), Scope::Global);
    Ok(Tokens!(Explode!(flag)))
  });
  DefMacro!("\\pdflastmatch Number", sub[(n)] {
    let stored = match lookup_value("pdfTeX:lastmatch") {
      Some(Stored::String(sym)) => with(sym, |s| s.to_string()),
      _ => String::new(),
    };
    let n = n.value_of();
    let entry = if n < 0 {
      None
    } else {
      stored.split('\u{1}').nth(n as usize).map(|s| s.to_string())
    };
    Ok(Tokens!(Explode!(entry.unwrap_or_else(|| String::from("-1->")))))
  });

  // LuaTeX integer parameter (LuaTeX manual §2.5: hyphenation behaviour for
  // words with explicit hyphens/automatic discretionaries; a line-breaking
  // knob with no XML-content meaning). LuaLaTeX-authored manuals set it in
  // their preamble (nicematrix.tex L303).
  DefRegister!("\\automatichyphenmode" => Number::new(0));
});

/// The pdfTeX revision and kpathsea version of a TeX Live release (`\pdftexrevision`, `\pdftexbanner`): a year's
/// final tree, so its post-release pdfTeX where there is one (2021, 2025); from pdftex/NEWS, which dates each release
/// and names the TeX Live year from 2011, and kpathsea/NEWS, which names it from 2008. Older trees get 2009's, a floor
/// we chose.
fn pdftex_release(year: u32) -> (&'static str, &'static str) {
  match year {
    ..=2009 => ("10", "5.0.0"),
    2010 => ("11", "6.0.0"),
    2011 => ("12", "6.0.1"),
    2012 => ("13", "6.1.0"),
    2013 => ("14", "6.1.1"),
    2014 => ("15", "6.2.0"),
    2015 => ("16", "6.2.1"),
    2016 => ("17", "6.2.2"),
    2017 => ("18", "6.2.3"),
    2018 => ("19", "6.3.0"),
    2019 => ("20", "6.3.1"),
    2020 => ("21", "6.3.2"),
    2021 => ("23", "6.3.3"),
    2022 => ("24", "6.3.4"),
    2023 => ("25", "6.3.5"),
    2024 => ("26", "6.4.0"),
    2025 => ("28", "6.4.1"),
    _ => ("29", "6.4.2"),
  }
}

/// `\pdfliteral`'s operands: `[shipout] [<mode>] <general text>`, the keywords scanned with expansion; pdfTeX's modes
/// are `direct` and `page`, LuaTeX's add `raw`, `text` and `origin`.
fn read_pdfliteral_operands(modes: &[&str]) -> Result<()> {
  let _ = read_keyword(&["shipout"])?;
  let _ = read_keyword(modes)?;
  read_general_text()
}

/// `\pdfcolorstackinit [page] [direct] <general text>`: the number of a new colour stack. LuaTeX's `\pdffeedback
/// colorstackinit` is the same (luatex85.sty:67; pdfrender's `\pdfcolorstackinit page direct{…}` leaked "page
/// direct1 w" in xfakebold-doc).
pub fn pdf_colorstack_init() -> Result<Tokens> {
  let _ = read_keyword(&["page"])?;
  let _ = read_keyword(&["direct"])?;
  skip_spaces()?;
  let _ = read_balanced_text(ExpansionLevel::Off, true)?;
  let stack = lookup_int("pdfcolorstack_count") + 1;
  assign_value("pdfcolorstack_count", stack, Some(Scope::Global));
  Ok(Tokens::new(Explode!(stack.to_string())))
}

/// `\pdfximagebbox <image> <corner>`: the corner of the image's box, as a dimension (also `\pdffeedback ximagebbox`).
pub fn pdf_ximage_bbox(image: i64, corner: i64) -> Tokens {
  let bp = ximage_bbox_corner_bp(image, corner);
  let sp = (bp * 65_781.76).round() as i64;
  Tokens::new(Explode!(&Dimension::new(sp).to_string()))
}

/// A `<general text>`: `<filler> {<balanced text>}`, discarded.
fn read_general_text() -> Result<()> {
  skip_filler()?;
  let _ = read_balanced_text(ExpansionLevel::Off, true)?;
  Ok(())
}

/// `<rule spec>`: any of `width`/`height`/`depth <dimen>`.
fn read_rule_spec() -> Result<()> {
  while read_keyword(&["width", "height", "depth"])?.is_some() {
    let _ = read_dimension()?;
  }
  Ok(())
}

fn read_colorstack_operands() -> Result<()> {
  let _ = read_number()?;
  match read_keyword(&["set", "push", "pop", "current"])? {
    Some("set" | "push") => read_general_text()?,
    Some(_) => {},
    // pdftex.web [Implement \pdfcolorstack]: the command is ignored and what follows is read again.
    None => Error!(
      "expected",
      "\\pdfcolorstack",
      "Color stack action is missing; expected set, push, pop or current"
    ),
  }
  Ok(())
}

/// `\pdffontname`/`\pdffontobjnum`/`\pdffontsize <font>` and LuaTeX's `\pdffeedback fontname`…: the font's PDF
/// resource and object numbers, one number per TFM file as pdfTeX shares a font's object among its sizes, and its size
/// with `pt` (pdftex.web §1563, :11359-11369). The null font is pdfTeX's "invalid font identifier".
pub fn pdf_font_feedback(kind: &str) -> Result<Tokens> {
  let Some(font) = read_pdf_font_ident()? else {
    return Ok(Tokens::new(Explode!(if kind == "fontsize" {
      "0.0pt"
    } else {
      "0"
    })));
  };
  let (name, size) = crate::tex_fonts::font_name_and_size(font);
  if kind == "fontsize" {
    return Ok(Tokens::new(Explode!(&Dimension::new(size).to_string())));
  }
  let key = s!("pdfTeX:font_num_{name}");
  let number = match lookup_value(&key) {
    Some(Stored::Number(n)) => n.value_of(),
    _ => {
      let next = lookup_int("pdfTeX:font_count") + 1;
      assign_value("pdfTeX:font_count", next, Some(Scope::Global));
      assign_value(&key, Stored::Number(Number::new(next)), Some(Scope::Global));
      next
    },
  };
  Ok(Tokens::new(Explode!(number.to_string())))
}

/// A pdfTeX font operand (`scan_font_ident`): the null font is pdfTeX's "invalid font identifier" (pdftex.web :11014,
/// :35340, :35381), an Error here where pdfTeX stops; `None` then.
fn read_pdf_font_ident() -> Result<Option<Token>> {
  let font = crate::tex_fonts::read_font_ident()?;
  if crate::tex_fonts::is_null_font(font) {
    Error!(
      "invalid",
      "\\nullfont",
      "pdfTeX error (font): invalid font identifier"
    );
    return Ok(None);
  }
  Ok(Some(font))
}

/// pdftex.web `pdf_error("ext1", …)`, which stops pdfTeX (`succumb`, :15627): an Error here, the operand read on as far
/// as it goes, since the annotation it spoils is PDF-only.
fn pdf_ext_error(cs: &str, message: &str) -> Result<()> {
  Error!("expected", cs, s!("pdfTeX error (ext1): {message}"));
  Ok(())
}

/// An identifier or page number, which pdfTeX requires positive ("num identifier must be positive", …).
fn read_positive(cs: &str, what: &str) -> Result<()> {
  if read_number()?.value_of() <= 0 {
    pdf_ext_error(cs, &s!("{what} must be positive"))?;
  }
  Ok(())
}

/// `\pdfobj`'s and `\pdfannot`'s spec (pdftex-syntax.tex `object type spec`, `annot type spec`), read as one:
/// `reserveobjnum | [useobjnum <n>] [stream [attr <text>]] [file] [<rule spec>] <general text>`. The keywords follow
/// one another: l3backend-pdftex.def:274-302 writes `\pdfobj useobjnum <n> stream attr {…} file {…}` for
/// pdfmanagement's PDF/A colour profile (tuda-ci DEMOs ×4, sweep #121; Perl's reader, pdfTeX.pool:156-171, takes
/// `useobjnum` and `stream` as alternatives and knows no `file`). The rule spec, which Perl omits, is
/// pdfmarginpar.sty:142 `\expandafter\pdfannot\pdfmarginpar@rulespec{…}` (`width 4cm height 0.5cm {…}`, pdfmarginpar
/// doc; KNOWN_PERL_ERRORS #151). LuaTeX's `obj` adds `uncompressed` after `useobjnum`.
fn read_object_spec(luatex: bool) -> Result<()> {
  if read_keyword(&["reserveobjnum"])?.is_some() {
    // pdftex.web [Implement \pdfobj], [Implement \pdfannot]: <Scan an optional space> (`A\pdf_object_new:n{x}B` is "AB").
    return skip_one_space(true);
  }
  if read_keyword(&["useobjnum"])?.is_some() {
    let _ = read_number()?;
  }
  if luatex {
    let _ = read_keyword(&["uncompressed"])?;
  }
  if read_keyword(&["stream"])?.is_some() && read_keyword(&["attr"])?.is_some() {
    read_general_text()?;
  }
  let _ = read_keyword(&["file"])?;
  read_rule_spec()?;
  read_general_text()
}

/// `\pdfoutline [attr <text>] <action spec> [count <n>] <general text>`; LuaTeX's `outline` may name an object
/// (`useobjnum <n>`) in place of the action spec.
fn read_outline_spec(cs: &str, luatex: bool) -> Result<()> {
  if read_keyword(&["attr"])?.is_some() {
    read_general_text()?;
  }
  if luatex && read_keyword(&["useobjnum"])?.is_some() {
    let _ = read_number()?;
  } else {
    read_action_spec(cs)?;
  }
  if read_keyword(&["count"])?.is_some() {
    let _ = read_number()?;
  }
  read_general_text()
}

/// `\pdfdest [struct <n>] <numid|nameid> <dest type>`, then one optional space, as pdfTeX and LuaTeX read it
/// (pdftex.web [Implement \pdfdest]; `X\pdfdest name{d} fit Y` sets no glue); `fitr`'s rule spec follows the space.
/// A missing identifier or type is pdfTeX's "identifier type missing", "destination type missing"; one Error, as
/// pdfTeX stops at the first.
fn read_dest_spec(cs: &str) -> Result<()> {
  if read_keyword(&["struct"])?.is_some() {
    read_positive(cs, "struct identifier")?;
  }
  let identified = read_id_spec(cs)?;
  let kind = read_keyword(&[
    "xyz", "fitbh", "fitbv", "fitb", "fith", "fitv", "fitr", "fit",
  ])?;
  if kind.is_none() && identified {
    pdf_ext_error(cs, "destination type missing")?;
  }
  if kind == Some("xyz") && read_keyword(&["zoom"])?.is_some() {
    let _ = read_number()?;
  }
  skip_one_space(true)?;
  if kind == Some("fitr") {
    read_rule_spec()?;
  }
  Ok(())
}

/// `\pdfstartlink [<rule spec>] [attr <text>] <action spec>`.
fn read_link_spec(cs: &str) -> Result<()> {
  read_rule_spec()?;
  if read_keyword(&["attr"])?.is_some() {
    read_general_text()?;
  }
  read_action_spec(cs)
}

/// A thread spec, `[<rule spec>] [attr <text>] <numid|nameid>` (`\pdfthread`, `\pdfstartthread`).
fn read_thread_spec(cs: &str) -> Result<()> {
  read_rule_spec()?;
  if read_keyword(&["attr"])?.is_some() {
    read_general_text()?;
  }
  read_id_spec(cs)?;
  Ok(())
}

/// `num <n> | name <general text>` (pdftex.web `scan_thread_id`, [Implement \pdfdest]); neither is pdfTeX's
/// "identifier type missing", and `false`.
fn read_id_spec(cs: &str) -> Result<bool> {
  if read_keyword(&["num"])?.is_some() {
    read_positive(cs, "num identifier")?;
  } else if read_keyword(&["name"])?.is_some() {
    read_general_text()?;
  } else {
    pdf_ext_error(cs, "identifier type missing")?;
    return Ok(false);
  }
  Ok(true)
}

fn read_open_action(cs: &str) -> Result<()> {
  if read_keyword(&["openaction"])?.is_some() {
    read_action_spec(cs)?;
  }
  Ok(())
}

/// LuaTeX's `\pdfextension <keyword> <operands>` (LuaTeX manual, luatex-modifications.tex:592-907; luatex85.sty:69-92
/// defines pdfTeX's `\pdf<keyword>` as it): each keyword's operands are read as `\pdf<keyword>`'s, with LuaTeX's
/// additions (literal modes `raw`/`text`/`origin`, `lateliteral`, `obj … uncompressed`, `outline useobjnum`,
/// `linkstate`; luatex-modifications.tex:611, :635). Read here, never through `\pdf<keyword>`, which luatex85 makes
/// `\pdfextension <keyword>` again. An unknown keyword is an Error and stays text, as lualatex's (extensions.c:312
/// `tex_error("unexpected use of \pdfextension")`). xfakebold-doc
/// (pdfrender's `\pdfcolorstack`) leaked "olorstackpop" text when only `literal` was known.
pub fn read_pdfextension() -> Result<()> {
  const KEYWORDS: &[&str] = &[
    "literal",
    "lateliteral",
    "colorstack",
    "setmatrix",
    "save",
    "restore",
    "obj",
    "refobj",
    "annot",
    "startlink",
    "endlink",
    "outline",
    "dest",
    "thread",
    "startthread",
    "endthread",
    "info",
    "catalog",
    "names",
    "includechars",
    "fontattr",
    "mapfile",
    "mapline",
    "trailer",
    "glyphtounicode",
    "linkstate",
  ];
  match read_keyword(KEYWORDS)? {
    Some("literal" | "lateliteral") => {
      read_pdfliteral_operands(&["direct", "page", "text", "raw", "origin"])?
    },
    Some("colorstack") => read_colorstack_operands()?,
    Some("setmatrix" | "info" | "names" | "trailer" | "mapfile" | "mapline") => {
      read_general_text()?
    },
    Some("glyphtounicode") => {
      read_general_text()?;
      read_general_text()?;
    },
    // `<font> <general text>` (pdftex-syntax.tex:405, :511), the font by `scan_font_ident`, past the space that
    // luatex85.sty:87-88 leaves after the keyword (`\pdfincludechars\font{…}` read the space as the font).
    Some("includechars" | "fontattr") => {
      read_pdf_font_ident()?;
      read_general_text()?;
    },
    Some("obj" | "annot") => read_object_spec(true)?,
    Some("refobj" | "linkstate") => {
      let _ = read_number()?;
    },
    Some("startlink") => read_link_spec("\\pdfextension")?,
    Some("outline") => read_outline_spec("\\pdfextension", true)?,
    Some("dest") => read_dest_spec("\\pdfextension")?,
    Some("thread" | "startthread") => read_thread_spec("\\pdfextension")?,
    Some("catalog") => {
      read_general_text()?;
      read_open_action("\\pdfextension")?;
    },
    // save, restore, endlink, endthread
    Some(_) => {},
    // lualatex errs ("! unexpected use of \pdfextension") and the keyword is read again as text.
    None => Error!(
      "unexpected",
      "\\pdfextension",
      "unexpected use of \\pdfextension: not a LuaTeX extension keyword"
    ),
  }
  Ok(())
}

/// pdftex.web `scan_action`: `user <general text>` | `goto`/`thread` `[file <text>] [struct <text>|name <text>|num
/// <n>] (page <n> <text> | name <text> | num <n>) [newwindow|nonewwindow]`, the window keyword with one optional space.
/// No type is pdfTeX's "action type missing", no identifier its "identifier type missing" (Errors; a `goto` then reads
/// a general text, the manual's form); its other `pdf_error`s are Errors too.
fn read_action_spec(cs: &str) -> Result<()> {
  let Some(kind) = read_keyword(&["user", "goto", "thread"])? else {
    pdf_ext_error(cs, "action type missing")?;
    return Ok(());
  };
  if kind == "user" {
    return read_general_text();
  }
  let file = read_keyword(&["file"])?.is_some();
  if file {
    read_general_text()?;
  }
  let goto = kind == "goto";
  if read_keyword(&["struct"])?.is_some() {
    if !goto {
      pdf_ext_error(cs, "only GoTo action can be used with `struct'")?;
    }
    if file || read_keyword(&["name"])?.is_some() {
      read_general_text()?;
    } else if read_keyword(&["num"])?.is_some() {
      read_positive(cs, "num identifier")?;
    } else {
      pdf_ext_error(cs, "identifier type missing")?;
    }
  }
  if read_keyword(&["page"])?.is_some() {
    if !goto {
      pdf_ext_error(cs, "only GoTo action can be used with `page'")?;
    }
    read_positive(cs, "page number")?;
    read_general_text()?;
  } else if read_keyword(&["name"])?.is_some() {
    read_general_text()?;
  } else if read_keyword(&["num"])?.is_some() {
    if goto && file {
      pdf_ext_error(
        cs,
        "`goto' option cannot be used with both `file' and `num'",
      )?;
    }
    read_positive(cs, "num identifier")?;
  } else {
    pdf_ext_error(cs, "identifier type missing")?;
    if goto {
      read_general_text()?;
    }
  }
  if read_keyword(&["newwindow", "nonewwindow"])?.is_some() {
    if !(goto && file) {
      pdf_ext_error(
        cs,
        "`newwindow'/`nonewwindow' must be used with `goto' and `file' option",
      )?;
    }
    skip_one_space(true)?;
  }
  Ok(())
}

/// MD5 (RFC 1321), digest as UPPERCASE hex — the format pdfTeX's
/// `\pdfmdfivesum` prints (verified against live pdfTeX TL2025). Inline
/// implementation: 64-entry sine table generated exactly as the RFC defines
/// it (`floor(2^32 · |sin(i+1)|)`), guarded below by the RFC's own test
/// vectors.
fn md5_hex_upper(data: &[u8]) -> String {
  const S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, //
    5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, //
    4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, //
    6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
  ];
  let mut k = [0u32; 64];
  for (i, ki) in k.iter_mut().enumerate() {
    *ki = (((i as f64) + 1.0).sin().abs() * 4294967296.0) as u32;
  }
  let (mut a0, mut b0, mut c0, mut d0) =
    (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
  let mut m = data.to_vec();
  let bitlen = (data.len() as u64).wrapping_mul(8);
  m.push(0x80);
  while m.len() % 64 != 56 {
    m.push(0);
  }
  m.extend_from_slice(&bitlen.to_le_bytes());
  for chunk in m.as_chunks::<64>().0 {
    let mut w = [0u32; 16];
    for (j, wj) in w.iter_mut().enumerate() {
      *wj = u32::from_le_bytes(chunk[4 * j..4 * j + 4].try_into().unwrap());
    }
    let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
    for i in 0..64 {
      let (f, g) = match i / 16 {
        0 => ((b & c) | (!b & d), i),
        1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
        2 => (b ^ c ^ d, (3 * i + 5) % 16),
        _ => (c ^ (b | !d), (7 * i) % 16),
      };
      let tmp = d;
      d = c;
      c = b;
      b = b.wrapping_add(
        a.wrapping_add(f)
          .wrapping_add(k[i])
          .wrapping_add(w[g])
          .rotate_left(S[i]),
      );
      a = tmp;
    }
    a0 = a0.wrapping_add(a);
    b0 = b0.wrapping_add(b);
    c0 = c0.wrapping_add(c);
    d0 = d0.wrapping_add(d);
  }
  let mut out = String::with_capacity(32);
  for word in [a0, b0, c0, d0] {
    for byte in word.to_le_bytes() {
      out.push_str(&format!("{byte:02X}"));
    }
  }
  out
}

#[cfg(test)]
mod md5_tests {
  use super::md5_hex_upper;

  /// RFC 1321 appendix A.5 test vectors (uppercased to pdfTeX's format).
  #[test]
  fn rfc1321_vectors() {
    assert_eq!(md5_hex_upper(b""), "D41D8CD98F00B204E9800998ECF8427E");
    assert_eq!(md5_hex_upper(b"abc"), "900150983CD24FB0D6963F7D28E17F72");
    assert_eq!(
      md5_hex_upper(b"message digest"),
      "F96B697D7CB7938D525A2F31AAF161D0"
    );
    // A >64-byte message exercises the multi-chunk path.
    assert_eq!(
      md5_hex_upper(
        b"12345678901234567890123456789012345678901234567890123456789012345678901234567890"
      ),
      "57EDF4A22BE3C955AC49DA2E2107B67A"
    );
  }
}

thread_local! {
  /// pdfTeX random-number state (xorshift64*), reset per conversion ([`reset_pdftex_random`]).
  static PDFTEX_RANDOM: std::cell::Cell<u64> =
    const { std::cell::Cell::new(0x9E37_79B9_7F4A_7C15) };
  /// The generator of a speculative digestion (`gullet::speculative_digestion`), whose draws and seeds the document's never see:
  /// it draws what it may loop on, and the document's next draw is the one it would have been with no run before it.
  static PDFTEX_RANDOM_SPECULATIVE: std::cell::Cell<u64> =
    const { std::cell::Cell::new(0x9E37_79B9_7F4A_7C15) };
}

/// A conversion's start: both generators at the default fixed seed, so a document converts as it does alone on a thread that
/// converted another. A rehearsal's draw decides what a block reads (`\ifnum\pdfuniformdeviate 2=0 Ann\else Bob\fi`).
pub fn reset_pdftex_random() {
  PDFTEX_RANDOM.with(|c| c.set(0x9E37_79B9_7F4A_7C15));
  PDFTEX_RANDOM_SPECULATIVE.with(|c| c.set(0x9E37_79B9_7F4A_7C15));
}

/// The generator in use ([`PDFTEX_RANDOM_SPECULATIVE`]).
fn with_pdftex_random<R>(use_it: impl FnOnce(&std::cell::Cell<u64>) -> R) -> R {
  if in_speculative_digestion() {
    PDFTEX_RANDOM_SPECULATIVE.with(use_it)
  } else {
    PDFTEX_RANDOM.with(use_it)
  }
}

/// Re-seed the pdfTeX generator (`\pdfsetrandomseed`; 0 selects the default
/// fixed seed so an unseeded document converts reproducibly).
pub fn pdftex_random_seed(seed: i64) {
  let s = if seed == 0 {
    0x9E37_79B9_7F4A_7C15
  } else {
    (seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1
  };
  with_pdftex_random(|c| c.set(s));
}

/// Next 63-bit pseudo-random value (xorshift64*).
fn pdftex_random_next() -> u64 {
  with_pdftex_random(|c| {
    let mut x = c.get();
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    c.set(x);
    x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 1
  })
}

/// pdfTeX manual §8.11 `\pdfcreationdate` (and LuaTeX's `\pdffeedback
/// creationdate`): the PDF date string `D:YYYYMMDDhhmmssZ` of the job start, on
/// the clock `\year`/`\month`/`\day`/`\time` keep (SOURCE_DATE_EPOCH honored).
/// tex.web §464 `str_toks`: a conversion's characters are catcode 12, so the `D:`
/// is not letters. pdfx.sty-style parsers delimit with a catcode-12 `D:`
/// (novel-pdfx.sty:298 `\gdef\pdfx@getYear D:#1#2#3#4` under `\catcode`\D=12`);
/// letter tokens missed it and the date parse ran away (novel, class census
/// 2026-09-24).
pub fn pdf_creation_date() -> Result<Tokens> {
  let register = |name: &str| -> Result<i64> {
    Ok(lookup_register(name, Vec::new())?.map_or(0, |v| Number::from(&v).value_of()))
  };
  let (year, month, day, time) = (
    register("\\year")?,
    register("\\month")?,
    register("\\day")?,
    register("\\time")?,
  );
  let (hh, mm) = (time / 60, time % 60);
  let stamp = s!("D:{year:04}{month:02}{day:02}{hh:02}{mm:02}00Z");
  Ok(Tokens::new(Explode!(&stamp)))
}

/// A `\pdfximage` file's page count and the box corners `[llx, lly, urx, ury]` of its page `page` in bp: a PDF's
/// `/Count` and CropBox (else MediaBox); a bitmap is one page whose box is its pixel size at the
/// resolution pdfTeX sizes it at (`raster_sizing_dpi`: `\pdfimageresolution` when it states none it keeps).
fn ximage_pages_and_box(path: &std::path::Path, page: u32) -> (u32, Option<[f64; 4]>) {
  let is_pdf = path
    .extension()
    .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
    || std::fs::File::open(path)
      .ok()
      .and_then(|mut f| {
        let mut h = [0u8; 5];
        std::io::Read::read_exact(&mut f, &mut h)
          .ok()
          .map(|_| &h == b"%PDF-")
      })
      .unwrap_or(false);
  if is_pdf {
    return (
      util::image::read_pdf_page_count(path).unwrap_or(0),
      util::image::read_pdf_page_box_corners(path, page),
    );
  }
  let bbox = util::image::read_image_dimensions(path).map(|(w, h)| {
    let (xdpi, ydpi) =
      util::image::raster_sizing_dpi(&path.to_string_lossy(), (f64::from(w), f64::from(h)), true);
    [
      0.0,
      0.0,
      f64::from(w) * 72.0 / xdpi,
      f64::from(h) * 72.0 / ydpi,
    ]
  });
  (1, bbox)
}

/// Corner `corner` (1 llx, 2 lly, 3 urx, 4 ury) of `\pdfximage` number `image`'s box in bp; 0 when
/// the image or the corner is unknown.
fn ximage_bbox_corner_bp(image: i64, corner: i64) -> f64 {
  let Ok(index) = usize::try_from(corner - 1) else {
    return 0.0;
  };
  lookup_string(&format!("pdf_ximage_bbox_{image}"))
    .split_whitespace()
    .nth(index)
    .and_then(|value| value.parse::<f64>().ok())
    .unwrap_or(0.0)
}
