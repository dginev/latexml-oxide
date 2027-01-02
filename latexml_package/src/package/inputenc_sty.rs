use crate::prelude::*;

/// KERNEL_CAPABILITIES K10 — the pdfTeX byte mouth, package-scoped.
///
/// pdfTeX is an 8-bit engine: the mouth yields one char token per BYTE
/// (tex.web §30-31, §341-356) against a 256-entry `\catcode` table, and
/// utf8.def:174-190 then makes the bytes 0x80..0xC1 active-and-invalid and
/// the lead bytes 0xC2..0xF4 active octet readers that reassemble the code
/// point. Our default mouth decodes UTF-8 into code points and `utf8_def.rs`
/// deliberately keeps them native (the bibarts fix; a global byte mouth would
/// split every accented Latin character — rejected, K10). The packages that
/// are BUILT on the byte model — kotexutf (kotexutf-core.tex:100-136 lead-byte
/// readers, kotexutf.sty josa control symbols over a lead byte), dhucs
/// (dhucs.sty:44 `\ifx 가가` byte probe), CJK (CJK.sty:896-968
/// `\CJK@makeActive` + `\CJK@XXX` byte arithmetic) — switch the mouth to bytes
/// for the rest of the run and install utf8.def's activation, so their raw
/// code runs as under pdfTeX; the packages' own funnels are then bound to
/// emit the reassembled code point (`kotexutf_sty.rs`, `cjk_sty.rs`).
/// CJK, which reads the bytes in its environments alone, leaves a declared 8-bit encoding in force
/// ([`read_input_as_bytes`]).
/// No-op under the LuaTeX and XeTeX personas (Unicode engines). Returns whether the
/// byte mouth is on.
pub fn enable_pdftex_byte_mouth() -> Result<bool> {
  let was_on = lookup_bool("PDFTEX_BYTE_MOUTH");
  if !read_input_as_bytes() {
    return Ok(false);
  }
  // (also over an 8-bit encoding CJK left in force)
  if !was_on || lookup_bool("EIGHT_BIT_INPUT") {
    install_utf8_byte_activation()?;
  }
  Ok(true)
}

/// The mouth's half of [`enable_pdftex_byte_mouth`]: one character per byte, each keeping its catcode and meaning, for
/// a package that reads the bytes only in its own environment (CJK). Returns whether the byte mouth is on.
pub fn read_input_as_bytes() -> bool {
  if unicode_engine_profile() {
    return false;
  }
  if !lookup_bool("PDFTEX_BYTE_MOUTH") {
    AssignValue!("PDFTEX_BYTE_MOUTH" => true, Some(Scope::Global));
    state::set_input_encoding(Some("bytes".to_string()));
  }
  true
}

/// utf8.def:174-190 under the byte mouth: what the real `utf8.def` installs
/// and our `utf8_def.rs` binding suppresses for the native-code-point mouth.
/// Re-applied by `utf8_def.rs` whenever inputenc reloads utf8 while the byte
/// mouth is on (kotexutf.sty:34, CJKutf8.sty:26 both `\RequirePackage[utf8]
/// {inputenc}` after the switch).
pub fn install_utf8_byte_activation() -> Result<()> {
  AssignValue!("EIGHT_BIT_INPUT" => false, Some(Scope::Global));
  // utf8.def:174-176 and :190-192: 0x80..0xC1 and 0xF5..0xFF are active and
  // invalid on their own — `\protected\edef~{\noexpand\UTFviii@invalid@err\string~}`,
  // the byte itself after `\UTFviii@invalid@err`. The format leaves that `\string`
  // (latex.ltx:22231), and the dump carries it so; pdflatex's `\everyjob` (:22235-22237)
  // restores utf8.def:113's "Invalid UTF-8 byte" error, which drops the byte, but
  // the engine runs only the `\__kernel_sys_everyjob:` part of it (latex.rs). The
  // byte stays as text, its Latin-1 character, as the native mouth keeps an
  // undecodable line (mouth.rs `decode_input_bytes`; Perl's file mouth makes it a
  // space, Mouth/file.pm:72-77) and as pdfTeX before TL 2018 printed it:
  // OXIDIZED_DESIGN_DIVERGENCES #481. Not
  // inputenc's `\@inpenc@undefined`, which only inputenc defines: a CJK paper
  // with stray GBK/cp1252 punctuation and no inputenc erred on every such byte
  // (746 of run 336's papers; 2605.05335, 1809.07457, 1503.05450). PROTECTED, as
  // utf8.def has it: an `\edef` over a multi-byte character keeps its
  // continuation bytes for the lead byte's reader instead of reporting them
  // (enumitem `\protected@xdef`s an enumerate label, so `label=•\arabic*` under
  // CJKutf8 printed "â0numi"). Repros: unicode-catcodes/byte_mouth_continuation_bytes_are_protected,
  // unicode-catcodes/cjk_stray_byte_is_text.
  let invalid_cs = T_CS!("\\UTFviii@invalid@err");
  // (a plain TeX document has no format to define it: latex.ltx:22231's meaning, global as the bytes are)
  if lookup_meaning(&invalid_cs).is_none() {
    Let!("\\UTFviii@invalid@err", "\\string", Scope::Global);
  }
  for code in (0x80..=0xC1u8).chain(0xF5..=0xFFu8) {
    let ch = code as char;
    assign_catcode(ch, Catcode::ACTIVE, Some(Scope::Global));
    DefMacro!(T_ACTIVE!(ch), None, Tokens!(invalid_cs, T_OTHER!(&ch.to_string())), scope => Some(Scope::Global),
      protected => true);
  }
  // utf8.def:177-190: each lead byte is a PARAMETERLESS protected active
  // character expanding to its octet reader applied to itself
  // (`\protected\edef~{\noexpand\UTFviii@three@octets\noexpand~}`), so the
  // packages' re-wrapping idiom `\protected\edef~{\unexpanded\expandafter{~}}`
  // (cjkutf8-ko.sty:150-154) sees one clean level; the reader takes the lead
  // and its continuation bytes and yields the code point — here directly as
  // the character, the shape utf8.def's `\u8:…` names resolve to under our
  // native-code-point `\DeclareUnicodeCharacter`.
  DefMacro!("\\lx@utfviii@two@octets{}{}", sub[args] { Ok(utf8_octets_of(&args)) });
  DefMacro!("\\lx@utfviii@three@octets{}{}{}", sub[args] { Ok(utf8_octets_of(&args)) });
  DefMacro!("\\lx@utfviii@four@octets{}{}{}{}", sub[args] { Ok(utf8_octets_of(&args)) });
  for code in 0xC2..=0xF4u8 {
    let ch = code as char;
    assign_catcode(ch, Catcode::ACTIVE, Some(Scope::Global));
    let act = T_ACTIVE!(ch);
    let reader = if code <= 0xDF {
      "\\lx@utfviii@two@octets"
    } else if code <= 0xEF {
      "\\lx@utfviii@three@octets"
    } else {
      "\\lx@utfviii@four@octets"
    };
    let body = Tokens!(T_CS!(reader), act);
    DefMacro!(act, None, body, protected => true);
  }
  Ok(())
}

/// The byte value a byte-mouth macro argument carries: the first character
/// token (active or other) of the argument, when its code is a byte.
pub fn byte_of_arg(arg: &ArgWrap) -> Option<u8> {
  let code = match arg {
    ArgWrap::Token(t) => t.get_charcode(),
    ArgWrap::Tokens(ts) => ts
      .unlist_ref()
      .iter()
      .find(|t| t.code != Catcode::CS)
      .map_or(256, |t| t.get_charcode()),
    _ => 256,
  };
  u8::try_from(code).ok()
}

/// UTF-8 reassembly of a lead byte and its continuation-byte arguments: the
/// code point as one OTHER character token; an invalid sequence yields the
/// bytes back unchanged (utf8.def:113 `\UTFviii@invalid@err` reports; we keep
/// the text).
/// The reader's arguments are the lead byte and its continuation bytes.
pub fn utf8_octets_of(args: &[ArgWrap]) -> Tokens {
  match args
    .split_first()
    .and_then(|(lead, rest)| byte_of_arg(lead).map(|l| (l, rest)))
  {
    Some((lead, rest)) => utf8_octets(lead, rest),
    None => Tokens::new(Vec::new()),
  }
}

pub fn utf8_octets(lead: u8, args: &[ArgWrap]) -> Tokens {
  let mut bytes = vec![lead];
  bytes.extend(args.iter().filter_map(byte_of_arg));
  if let Ok(text) = str::from_utf8(&bytes)
    && let Some(ch) = text.chars().next()
    && bytes.len() == args.len() + 1
  {
    // utf8.def:55-90: in a name, the character itself (`\ifincsname`, as `\DeclareUnicodeCharacter`'s active character).
    if ::latexml_core::gullet::in_csname() {
      return Tokens!(T_OTHER!(ch.to_string()));
    }
    return utf8_char_tokens(ch);
  }
  let mut out = vec![CharToken!(lead as char)];
  for a in args {
    if let Some(ts) = a.clone().owned_tokens() {
      out.extend(ts.unlist());
    }
  }
  Tokens::new(out)
}

/// A code point as utf8.def's octet readers yield it: a declared `\u8:<bytes>` (`\DeclareUnicodeCharacter`, the
/// `.dfu` files; utf8.def:55-90) wins over the plain character.
pub fn utf8_char_tokens(ch: char) -> Tokens {
  let u8_name = T_CS!(s!("\\u8:{}", ch));
  if lookup_definition(&u8_name).ok().flatten().is_some() {
    return Tokens!(u8_name);
  }
  Tokens!(CharToken!(ch))
}

//**********************************************************************
fn set_input_encoding(encoding: &str) -> Result<()> {
  // The encoding the document declared, read by the Mouth: a line that is not
  // UTF-8 under a declared non-UTF-8 encoding is that encoding's text, not an
  // invalid byte (mouth.rs `decode_bytes`).
  AssignValue!("lx@inputenc@encoding" => encoding.trim().to_ascii_lowercase(), Some(Scope::Global));
  // (each byte a character, for the group: `mouth::spell_as_bytes`)
  AssignValue!("EIGHT_BIT_INPUT" => !matches!(encoding.trim(), "utf8" | "utf8x"));
  // inputenc.sty:80 `\edef\@inpenc@undefined{\noexpand\protect\noexpand\@inpenc@undefined@{#1}}`: robust, so that
  // hyperref's PDF strings gobble its `\PackageError` (`\let\GenericError\@gobblefour`, hyperref.sty:551; 1803.03083,
  // 1609.03819, 1903.03818, 2108.12063, 2408.03605). Perl's is a native Error (inputenc.sty.ltxml:33).
  // OXIDIZED_DESIGN_DIVERGENCES #1112.
  let undefined = TokenizeInternal!(TeXString::assembled(s!(
    "\\protect\\@inpenc@undefined@{{{}}}",
    encoding
  )));
  def_macro(T_CS!("\\@inpenc@undefined"), None, undefined, None)?;
  // Initially disable all odd & upper half-plane chars, inputenc.sty:82-85's `\@inpenc@loop\^^A\^^H`, `\^^K\^^K`,
  // `\^^N\^^_`, `\^^?\^^ff` (Perl's inputenc.sty.ltxml:48-51 misses 0x1F and 0x7F, KNOWN_PERL_ERRORS #1309). And 0,
  // as Perl: under a byte encoding latex.ltx:22189's invalid `^^@` errs, which catcode 12 would not; under `[utf8]`,
  // utf8_def.rs resets it to other (Perl's utf8.def.ltxml:24-26), so NUL prints silently (pre-existing).
  // Under the native mouth, utf8 (and utf8x, the same binding)
  // reads 128..=255 as code points, which `utf8_def.rs` makes other: a token stored earlier (the format's active `§`
  // in arxiv.sty:55-60's `\crefformat{section}{§#2#1#3}`) keeps its meaning, as utf8.def:174-193 redefines every byte
  // and leaves none `\@inpenc@undefined` (2605.20531). KNOWN_PERL_ERRORS #1305.
  let native_utf8 =
    !lookup_bool("PDFTEX_BYTE_MOUTH") && matches!(encoding.trim(), "utf8" | "utf8x");
  let undef_cs = T_CS!("\\@inpenc@undefined");
  for code in (0x00..=0x08u8)
    .chain(std::iter::once(0x0Bu8))
    .chain(0x0E..=0x1Fu8)
    .chain(std::iter::once(0x7Fu8))
    .chain((128..=255u8).filter(|_| !native_utf8))
  {
    let ch = code as char;
    AssignCatcode!(ch, Catcode::ACTIVE);
    Let!(T_ACTIVE!(ch), undef_cs);
  }
  // Disable the perl-level decoding, if any — unless the pdfTeX byte mouth is
  // on (K10): a package reloading `[utf8]{inputenc}` after the switch
  // (kotexutf.sty:34) keeps reading bytes, as pdfTeX would.
  if !lookup_bool("PDFTEX_BYTE_MOUTH") {
    state::set_input_encoding(None);
  }

  // Then load TeX's input encoding definitions.
  // Then load TeX's input encoding definitions.
  input_definitions(encoding, InputDefinitionOptions {
    extension: Some("def".into()),
    reloadable: true,
    ..InputDefinitionOptions::default()
  })?;
  // NOTE: INPUT_ENCODING is never actually used anywhere!
  // So, presumably either Perl is magically converting to utf8
  // or more likely, treating the bytes as (misinterpreted?) utf8?
  // In latter case, perhaps it doesn't matter as long as we end up with the same bytes in/out???
  assign_value("INPUT_ENCODING", encoding.to_string(), None);
  let encoding_tokenized = TokenizeInternal!(TeXString::assembled(encoding.to_string()));
  def_macro(T_CS!("\\inputencodingname"), None, encoding_tokenized, None)
}

LoadDefinitions!({
  //**********************************************************************
  DefPrimitive!("\\DeclareInputMath {Number} {}", sub[(code,expansion)] {
    let ch = code.value_of() as u8 as char;
    AssignCatcode!(ch, Catcode::ACTIVE);
    DefMacro!(T_ACTIVE!(ch), None, expansion);
  });

  DefPrimitive!("\\DeclareInputText {Number} {}", sub[(code, expansion)] {
    let ch = code.value_of() as u8 as char;
    AssignCatcode!(ch, Catcode::ACTIVE);
    DefMacro!(T_ACTIVE!(ch), None, expansion);
  });

  DefMacro!("\\IeC{}", "#1");

  // inputenc.sty:139-143, the error an undefined byte raises (`\@inpenc@undefined`, set by `\inputencoding`).
  RawTeX!(
    r"\def\@inpenc@undefined@#1{\PackageError{inputenc}{Keyboard character used is undefined\MessageBreak
 in inputencoding `#1'}{You need to provide a definition with \noexpand\DeclareInputText\MessageBreak
 or \noexpand\DeclareInputMath before using this key.}}"
  );

  // `\@inpenc@test` is inputenc.sty's one-shot initialization guard.
  // The raw source (inputenc.sty L79) defines it inline as
  //   `\gdef\@inpenc@test{\global\let\@inpenc@test\relax}`
  // — i.e. self-defining and self-disabling — but our binding
  // short-circuits the raw-load before reaching that point, so
  // downstream code (e.g. utf8.def L195, the encoding .def files,
  // and `\DeclareInputMath`) hits `Error:undefined`. Mirror the
  // upstream's effective behavior: no-op (post-init state).
  // Witness: 15 papers in R-stages affected (~1 paper per stage).
  DefMacro!("\\@inpenc@test", None);

  DefPrimitive!("\\inputencoding{}", sub[(encoding)] {
    set_input_encoding(&Expand!(encoding).to_string())?;
  });

  DeclareOption!(None, {
    set_input_encoding(&Expand!(T_CS!("\\CurrentOption")).to_string())?;
  });

  ProcessOptions!();

  //**********************************************************************
});
