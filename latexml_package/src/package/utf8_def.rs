use latexml_core::mouth::{utf8_c1_catcode_key, utf8_undeclared_error_key as undeclared_error_key};

use crate::prelude::*;

//**********************************************************************
// Override the LaTeX distribution's implementation.
// (1) I don't know if we want(need) to get into reassembling bytes to decode utf8.
// (2) why bother?
//**********************************************************************

// Also add the uc and lc code definitions:
const PRECOMPUTED_UC_LC: [(char, u16, char, u16); 210] = [
  ('\u{00C1}', 193, '\u{00E1}', 225),
  ('\u{00C2}', 194, '\u{00E2}', 226),
  ('\u{00C3}', 195, '\u{00E3}', 227),
  ('\u{00100}', 256, '\u{00101}', 257),
  ('\u{00102}', 258, '\u{00103}', 259),
  ('\u{00226}', 550, '\u{00227}', 551),
  ('\u{00C4}', 196, '\u{00E4}', 228),
  ('\u{001EA2}', 7842, '\u{001EA3}', 7843),
  ('\u{00C5}', 197, '\u{00E5}', 229),
  ('\u{001CD}', 461, '\u{001CE}', 462),
  ('\u{00200}', 512, '\u{00201}', 513),
  ('\u{00202}', 514, '\u{00203}', 515),
  ('\u{001EA0}', 7840, '\u{001EA1}', 7841),
  ('\u{001E00}', 7680, '\u{001E01}', 7681),
  ('\u{00104}', 260, '\u{00105}', 261),
  ('\u{00C0}', 192, '\u{00E0}', 224),
  ('\u{00C1}', 193, '\u{00E1}', 225),
  ('\u{001E02}', 7682, '\u{001E03}', 7683),
  ('\u{001E04}', 7684, '\u{001E05}', 7685),
  ('\u{001E06}', 7686, '\u{001E07}', 7687),
  ('\u{00106}', 262, '\u{00107}', 263),
  ('\u{00108}', 264, '\u{00109}', 265),
  ('\u{0010A}', 266, '\u{0010B}', 267),
  ('\u{0010C}', 268, '\u{0010D}', 269),
  ('\u{00C7}', 199, '\u{00E7}', 231),
  ('\u{00106}', 262, '\u{00107}', 263),
  ('\u{001E0A}', 7690, '\u{001E0B}', 7691),
  ('\u{0010E}', 270, '\u{0010F}', 271),
  ('\u{001E0C}', 7692, '\u{001E0D}', 7693),
  ('\u{001E10}', 7696, '\u{001E11}', 7697),
  ('\u{001E12}', 7698, '\u{001E13}', 7699),
  ('\u{001E0E}', 7694, '\u{001E0F}', 7695),
  ('\u{00C8}', 200, '\u{00E8}', 232),
  ('\u{00C9}', 201, '\u{00E9}', 233),
  ('\u{00CA}', 202, '\u{00EA}', 234),
  ('\u{001EBC}', 7868, '\u{001EBD}', 7869),
  ('\u{00112}', 274, '\u{00113}', 275),
  ('\u{00114}', 276, '\u{00115}', 277),
  ('\u{00116}', 278, '\u{00117}', 279),
  ('\u{00CB}', 203, '\u{00EB}', 235),
  ('\u{001EBA}', 7866, '\u{001EBB}', 7867),
  ('\u{0011A}', 282, '\u{0011B}', 283),
  ('\u{00204}', 516, '\u{00205}', 517),
  ('\u{00206}', 518, '\u{00207}', 519),
  ('\u{001EB8}', 7864, '\u{001EB9}', 7865),
  ('\u{00228}', 552, '\u{00229}', 553),
  ('\u{00118}', 280, '\u{00119}', 281),
  ('\u{001E18}', 7704, '\u{001E19}', 7705),
  ('\u{001E1A}', 7706, '\u{001E1B}', 7707),
  ('\u{00C8}', 200, '\u{00E8}', 232),
  ('\u{00C9}', 201, '\u{00E9}', 233),
  ('\u{001E1E}', 7710, '\u{001E1F}', 7711),
  ('\u{001F4}', 500, '\u{001F5}', 501),
  ('\u{0011C}', 284, '\u{0011D}', 285),
  ('\u{001E20}', 7712, '\u{001E21}', 7713),
  ('\u{0011E}', 286, '\u{0011F}', 287),
  ('\u{00120}', 288, '\u{00121}', 289),
  ('\u{001E6}', 486, '\u{001E7}', 487),
  ('\u{00122}', 290, '\u{00123}', 291),
  ('\u{001F4}', 500, '\u{001F5}', 501),
  ('\u{00124}', 292, '\u{00125}', 293),
  ('\u{001E22}', 7714, '\u{001E23}', 7715),
  ('\u{001E26}', 7718, '\u{001E27}', 7719),
  ('\u{0021E}', 542, '\u{0021F}', 543),
  ('\u{001E24}', 7716, '\u{001E25}', 7717),
  ('\u{001E28}', 7720, '\u{001E29}', 7721),
  ('\u{001E2A}', 7722, '\u{001E2B}', 7723),
  ('\u{00CC}', 204, '\u{00EC}', 236),
  ('\u{00CD}', 205, '\u{00ED}', 237),
  ('\u{00CE}', 206, '\u{00EE}', 238),
  ('\u{00128}', 296, '\u{00129}', 297),
  ('\u{0012A}', 298, '\u{0012B}', 299),
  ('\u{0012C}', 300, '\u{0012D}', 301),
  ('\u{00CF}', 207, '\u{00EF}', 239),
  ('\u{001EC8}', 7880, '\u{001EC9}', 7881),
  ('\u{001CF}', 463, '\u{001D0}', 464),
  ('\u{00208}', 520, '\u{00209}', 521),
  ('\u{0020A}', 522, '\u{0020B}', 523),
  ('\u{001ECA}', 7882, '\u{001ECB}', 7883),
  ('\u{0012E}', 302, '\u{0012F}', 303),
  ('\u{001E2C}', 7724, '\u{001E2D}', 7725),
  ('\u{00CC}', 204, '\u{00EC}', 236),
  ('\u{00CD}', 205, '\u{00ED}', 237),
  ('\u{001E2E}', 7726, '\u{001E2F}', 7727),
  ('\u{00134}', 308, '\u{00135}', 309),
  ('\u{001E30}', 7728, '\u{001E31}', 7729),
  ('\u{001E8}', 488, '\u{001E9}', 489),
  ('\u{001E32}', 7730, '\u{001E33}', 7731),
  ('\u{00136}', 310, '\u{00137}', 311),
  ('\u{001E34}', 7732, '\u{001E35}', 7733),
  ('\u{001E30}', 7728, '\u{001E31}', 7729),
  ('\u{00139}', 313, '\u{0013A}', 314),
  ('\u{0013D}', 317, '\u{0013E}', 318),
  ('\u{001E36}', 7734, '\u{001E37}', 7735),
  ('\u{0013B}', 315, '\u{0013C}', 316),
  ('\u{001E3C}', 7740, '\u{001E3D}', 7741),
  ('\u{001E3A}', 7738, '\u{001E3B}', 7739),
  ('\u{00139}', 313, '\u{0013A}', 314),
  ('\u{001E3E}', 7742, '\u{001E3F}', 7743),
  ('\u{001E40}', 7744, '\u{001E41}', 7745),
  ('\u{001E42}', 7746, '\u{001E43}', 7747),
  ('\u{001E3E}', 7742, '\u{001E3F}', 7743),
  ('\u{001F8}', 504, '\u{001F9}', 505),
  ('\u{00143}', 323, '\u{00144}', 324),
  ('\u{00D1}', 209, '\u{00F1}', 241),
  ('\u{001E44}', 7748, '\u{001E45}', 7749),
  ('\u{00147}', 327, '\u{00148}', 328),
  ('\u{001E46}', 7750, '\u{001E47}', 7751),
  ('\u{00145}', 325, '\u{00146}', 326),
  ('\u{001E4A}', 7754, '\u{001E4B}', 7755),
  ('\u{001E48}', 7752, '\u{001E49}', 7753),
  ('\u{001F8}', 504, '\u{001F9}', 505),
  ('\u{00143}', 323, '\u{00144}', 324),
  ('\u{00D2}', 210, '\u{00F2}', 242),
  ('\u{00D3}', 211, '\u{00F3}', 243),
  ('\u{00D4}', 212, '\u{00F4}', 244),
  ('\u{00D5}', 213, '\u{00F5}', 245),
  ('\u{0014C}', 332, '\u{0014D}', 333),
  ('\u{0014E}', 334, '\u{0014F}', 335),
  ('\u{0022E}', 558, '\u{0022F}', 559),
  ('\u{00D6}', 214, '\u{00F6}', 246),
  ('\u{001ECE}', 7886, '\u{001ECF}', 7887),
  ('\u{00150}', 336, '\u{00151}', 337),
  ('\u{001D1}', 465, '\u{001D2}', 466),
  ('\u{0020C}', 524, '\u{0020D}', 525),
  ('\u{0020E}', 526, '\u{0020F}', 527),
  ('\u{001A0}', 416, '\u{001A1}', 417),
  ('\u{001ECC}', 7884, '\u{001ECD}', 7885),
  ('\u{001EA}', 490, '\u{001EB}', 491),
  ('\u{00D2}', 210, '\u{00F2}', 242),
  ('\u{00D3}', 211, '\u{00F3}', 243),
  ('\u{001E54}', 7764, '\u{001E55}', 7765),
  ('\u{001E56}', 7766, '\u{001E57}', 7767),
  ('\u{001E54}', 7764, '\u{001E55}', 7765),
  ('\u{00154}', 340, '\u{00155}', 341),
  ('\u{001E58}', 7768, '\u{001E59}', 7769),
  ('\u{00158}', 344, '\u{00159}', 345),
  ('\u{00210}', 528, '\u{00211}', 529),
  ('\u{00212}', 530, '\u{00213}', 531),
  ('\u{001E5A}', 7770, '\u{001E5B}', 7771),
  ('\u{00156}', 342, '\u{00157}', 343),
  ('\u{001E5E}', 7774, '\u{001E5F}', 7775),
  ('\u{00154}', 340, '\u{00155}', 341),
  ('\u{0015A}', 346, '\u{0015B}', 347),
  ('\u{0015C}', 348, '\u{0015D}', 349),
  ('\u{001E60}', 7776, '\u{001E61}', 7777),
  ('\u{00160}', 352, '\u{00161}', 353),
  ('\u{001E62}', 7778, '\u{001E63}', 7779),
  ('\u{00218}', 536, '\u{00219}', 537),
  ('\u{0015E}', 350, '\u{0015F}', 351),
  ('\u{0015A}', 346, '\u{0015B}', 347),
  ('\u{001E6A}', 7786, '\u{001E6B}', 7787),
  ('\u{00164}', 356, '\u{00165}', 357),
  ('\u{001E6C}', 7788, '\u{001E6D}', 7789),
  ('\u{0021A}', 538, '\u{0021B}', 539),
  ('\u{00162}', 354, '\u{00163}', 355),
  ('\u{001E70}', 7792, '\u{001E71}', 7793),
  ('\u{001E6E}', 7790, '\u{001E6F}', 7791),
  ('\u{00D9}', 217, '\u{00F9}', 249),
  ('\u{00DA}', 218, '\u{00FA}', 250),
  ('\u{00DB}', 219, '\u{00FB}', 251),
  ('\u{00168}', 360, '\u{00169}', 361),
  ('\u{0016A}', 362, '\u{0016B}', 363),
  ('\u{0016C}', 364, '\u{0016D}', 365),
  ('\u{00DC}', 220, '\u{00FC}', 252),
  ('\u{001EE6}', 7910, '\u{001EE7}', 7911),
  ('\u{0016E}', 366, '\u{0016F}', 367),
  ('\u{00170}', 368, '\u{00171}', 369),
  ('\u{001D3}', 467, '\u{001D4}', 468),
  ('\u{00214}', 532, '\u{00215}', 533),
  ('\u{00216}', 534, '\u{00217}', 535),
  ('\u{001AF}', 431, '\u{001B0}', 432),
  ('\u{001EE4}', 7908, '\u{001EE5}', 7909),
  ('\u{001E72}', 7794, '\u{001E73}', 7795),
  ('\u{00172}', 370, '\u{00173}', 371),
  ('\u{001E76}', 7798, '\u{001E77}', 7799),
  ('\u{001E74}', 7796, '\u{001E75}', 7797),
  ('\u{00D9}', 217, '\u{00F9}', 249),
  ('\u{00DA}', 218, '\u{00FA}', 250),
  ('\u{001D7}', 471, '\u{001D8}', 472),
  ('\u{001E7C}', 7804, '\u{001E7D}', 7805),
  ('\u{001E7E}', 7806, '\u{001E7F}', 7807),
  ('\u{001E80}', 7808, '\u{001E81}', 7809),
  ('\u{001E82}', 7810, '\u{001E83}', 7811),
  ('\u{00174}', 372, '\u{00175}', 373),
  ('\u{001E86}', 7814, '\u{001E87}', 7815),
  ('\u{001E84}', 7812, '\u{001E85}', 7813),
  ('\u{001E88}', 7816, '\u{001E89}', 7817),
  ('\u{001E80}', 7808, '\u{001E81}', 7809),
  ('\u{001E82}', 7810, '\u{001E83}', 7811),
  ('\u{001E8A}', 7818, '\u{001E8B}', 7819),
  ('\u{001E8C}', 7820, '\u{001E8D}', 7821),
  ('\u{001EF2}', 7922, '\u{001EF3}', 7923),
  ('\u{00DD}', 221, '\u{00FD}', 253),
  ('\u{00176}', 374, '\u{00177}', 375),
  ('\u{001EF8}', 7928, '\u{001EF9}', 7929),
  ('\u{00232}', 562, '\u{00233}', 563),
  ('\u{001E8E}', 7822, '\u{001E8F}', 7823),
  ('\u{00178}', 376, '\u{00FF}', 255),
  ('\u{001EF6}', 7926, '\u{001EF7}', 7927),
  ('\u{001EF4}', 7924, '\u{001EF5}', 7925),
  ('\u{001EF2}', 7922, '\u{001EF3}', 7923),
  ('\u{00DD}', 221, '\u{00FD}', 253),
  ('\u{00179}', 377, '\u{0017A}', 378),
  ('\u{001E90}', 7824, '\u{001E91}', 7825),
  ('\u{0017B}', 379, '\u{0017C}', 380),
  ('\u{0017D}', 381, '\u{0017E}', 382),
  ('\u{001E92}', 7826, '\u{001E93}', 7827),
  ('\u{001E94}', 7828, '\u{001E95}', 7829),
  ('\u{00179}', 377, '\u{0017A}', 378),
];

/// Whether `token` still means the undeclared-character error installed below (utf8.def:122-128, :164-170), no
/// `\u8:` name declared: a character TeX errs on and drops. False under the pdfTeX byte mouth, an 8-bit inputenc's
/// `.def` and any later definition of the character (natbib's label filter).
pub fn is_undeclared_error_char(token: &Token) -> bool {
  token.get_catcode() == Catcode::ACTIVE
    && char::from_u32(token.get_charcode()).is_some_and(|ch| {
      lookup_value(&undeclared_error_key(ch))
        .is_some_and(|installed| lookup_meaning(token) == Some(installed))
        && !is_defined_token(&T_CS!(s!("\\u8:{ch}")))
    })
}

/// utf8.def:122-128 `\UTFviii@undefined@err`'s error for `ch`, named as TeX prints it (tex.web §49: `^^A` below
/// U+0020, the character itself above U+007F).
fn unicode_character_not_set_up(ch: char) -> Tokens {
  let code = ch as u32;
  let shown = if code < 0x20 {
    s!("^^{}", char::from_u32(code + 0x40).unwrap())
  } else {
    ch.to_string()
  };
  let mut body = TokenizeInternal!(r"\@latex@error{Unicode character").unlist();
  body.push(T_SPACE!());
  // (other tokens: tokenized, `^^A` would be the character again, and the character its own meaning)
  body.extend(shown.chars().map(|c| T_OTHER!(c.to_string())));
  body.push(T_SPACE!());
  body.extend(
    TokenizeInternal!(TeXString::assembled(s!(
      r"(U+{code:04X})\MessageBreak not set up for use with LaTeX}}{{You may provide a definition with\MessageBreak \noexpand\DeclareUnicodeCharacter}}"
    )))
    .unlist(),
  );
  Tokens::new(body)
}

const UPPER_HALF_PLANE_CODES: [u32; 155] = [
  0, 1, 2, 3, 4, 5, 6, 7, 8, 11, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
  30, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145,
  146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164,
  165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183,
  184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202,
  203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221,
  222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240,
  241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

LoadDefinitions!({
  // Undo disabling all the upper half plane (ascii) chars
  // Under the pdfTeX byte mouth (K10) the bytes really arrive: install
  // utf8.def:174-190's activation instead of the native-code-point reset.
  if lookup_bool("PDFTEX_BYTE_MOUTH") {
    inputenc_sty::install_utf8_byte_activation()?;
  } else {
    for code in UPPER_HALF_PLANE_CODES {
      let thischar = char::from_u32(code).unwrap();
      AssignCatcode!(thischar, Catcode::OTHER);
    }
    // utf8.def:164-170 (C0: 1-8, 11, 14-31) and :122-128 (a sequence with no `\u8:` name: the C1 controls
    // U+0080-U+009F) err "Unicode character … not set up for use with LaTeX", the character dropped; the format's
    // `\UTFviii@undefined@err` gobbles until `\everyjob` (latex.ltx:22230-22237), which the engine does not run. Only
    // under inputenc: the format's own load (latex.ltx:22224) leaves the dump's catcodes Perl's. A declared character
    // keeps its meaning, as TeX's lead byte reads the `\u8:` name the declaration made (utf8.def:93-108); for C0, TeX's
    // `[utf8]` never reloads (inputenc.sty:76), where ours does.
    let under_inputenc = !lookup_string("lx@inputenc@encoding").is_empty();
    for code in (1..=8)
      .chain([11])
      .chain(14..=31)
      .chain(0x80..=0x9F)
      .filter(|_| under_inputenc)
    {
      let ch = char::from_u32(code).unwrap();
      AssignCatcode!(ch, Catcode::ACTIVE);
      let declared = T_CS!(s!("\\u8:{ch}"));
      let undeclared = unicode_character_not_set_up(ch);
      DefMacro!(T_ACTIVE!(ch), None, sub[_args] {
        Ok(if code >= 0x80 && ::latexml_core::gullet::in_csname() {
          // utf8.def:55-60: in a name, the character itself
          Tokens::new(vec![T_OTHER!(ch.to_string())])
        } else if is_defined_token(&declared) {
          Tokens::new(vec![declared])
        } else {
          undeclared.clone()
        })
      }, protected => true);
      if let Some(installed) = lookup_meaning(&T_ACTIVE!(ch)) {
        AssignValue!(&undeclared_error_key(ch) => installed);
      }
      // utf8.def's definition replaces the document's, whose catcode assignment no longer owns the byte (mouth.rs)
      if code >= 0x80 && lookup_bool(&utf8_c1_catcode_key(ch)) {
        AssignValue!(&utf8_c1_catcode_key(ch) => false, Scope::Global);
      }
    }
  }
  // utf8.def:207 `\gdef\DeclareUnicodeCharacter`, which TeX reads again only when `\inputencodingname` is not `utf8`
  // (inputenc.sty:74-76), as after `\UseRawInputEncoding` undefined both (latex.ltx:22201-22203; 1711.09157).
  DefMacro!("\\lx@utf8@inputencodingname", None, "utf8");
  if !x_equals(
    &T_CS!("\\inputencodingname"),
    &T_CS!("\\lx@utf8@inputencodingname"),
  ) && is_defined_token(&T_CS!("\\lx@DeclareUnicodeCharacter"))
  {
    Let!(
      "\\DeclareUnicodeCharacter",
      "\\lx@DeclareUnicodeCharacter",
      Scope::Global
    );
  }
  AssignValue!("INPUT_ENCODING" => Stored::None);

  // And set the Mouth to simply pass-thru the utf8.
  AssignValue!("CURRENT_INPUT_ENCODING" => "UTF8");

  for row in PRECOMPUTED_UC_LC {
    let (upper, upper_code, lower, lower_code) = row;
    assign_lccode(upper, lower_code, Some(Scope::Global));
    assign_uccode(upper, upper_code, Some(Scope::Global));
    assign_lccode(lower, lower_code, Some(Scope::Global));
    assign_uccode(lower, upper_code, Some(Scope::Global));
  }
});
