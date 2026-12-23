//! AMSa font encoding (from amsa.fontmap.ltxml)
use crate::prelude::*;

/// The msam glyph table (also served as the `U`-encoding `msa` family map by
/// `u_fontmap.rs`, for raw `\DeclareSymbolFont{AMSa}{U}{msa}{m}{n}` declarations).
#[rustfmt::skip]
pub fn amsa_table() -> Rc<[Option<char>]> {
  mixrc![
    // 0x00-0x07
    '\u{22A1}', '\u{229E}', '\u{22A0}', '\u{25A1}', '\u{25A0}', '\u{2219}', '\u{25CA}', '\u{29EB}', // slots 6,7: lozenge/blacklozenge (Perl #2845, was 25C7/25C6)
    // 0x08-0x0F
    '\u{21BB}', '\u{21BA}', '\u{21CC}', '\u{21CB}', '\u{229F}', '\u{22A9}', '\u{22AA}', '\u{22A8}',
    // 0x10-0x17
    '\u{21A0}', '\u{219E}', '\u{21C7}', '\u{21C9}', '\u{21C8}', '\u{21CA}', '\u{21BE}', '\u{21C2}',
    // 0x18-0x1F
    '\u{21BF}', '\u{21C3}', '\u{21A3}', '\u{21A2}', '\u{21C6}', '\u{21C4}', '\u{21B0}', '\u{21B1}',
    // 0x20-0x27
    '\u{219D}', '\u{21AD}', '\u{21AB}', '\u{21AC}', '\u{2257}', '\u{227F}', '\u{2273}', '\u{2A86}',
    // 0x28-0x2F
    '\u{22B8}', '\u{2234}', '\u{2235}', '\u{2251}', '\u{225C}', '\u{227E}', '\u{2272}', '\u{2A85}',
    // 0x30-0x37
    '\u{2A95}', '\u{2A96}', '\u{22DE}', '\u{22DF}', '\u{227C}', '\u{2266}', '\u{2A7D}', '\u{2276}',
    // 0x38-0x3F: 0x39 is msam's short bar on the math axis (msam10.afm `axisshort`), the `\shortminus` of the
    // `\DeclareMathSymbol{\shortminus}{\mathbin}{AMSa}{"39}` recipe and amsfonts' `\dabar@`: a minus, where Perl has
    // none (OXIDIZED_DESIGN_DIVERGENCES #1317; witness 1911.08251)
    '\u{2035}', '\u{2212}', '\u{2253}', '\u{2252}', '\u{227D}', '\u{2267}', '\u{2A7E}', '\u{2277}',
    // 0x40-0x47
    '\u{228F}', '\u{2290}', '\u{22B3}', '\u{22B2}', '\u{22B5}', '\u{22B4}', '\u{2605}', '\u{226C}',
    // 0x48-0x4F: 0x4B, 0x4C are the heads of the dashed arrows (msam10.afm `arrowaxisright`, `arrowaxisleft`), drawn as
    // short arrows; Perl has none (2302.09734 `\da@rightarrow`, 1303.1716 `\shortarrow`)
    '\u{25BC}', '\u{25B6}', '\u{25C0}', '\u{2192}', '\u{2190}', '\u{25B3}', '\u{25B2}', '\u{25BD}',
    // 0x50-0x57
    '\u{2256}', '\u{22DA}', '\u{22DB}', '\u{2A8B}', '\u{2A8C}', '\u{00A5}', '\u{21DB}', '\u{21DA}',
    // 0x58-0x5F
    '\u{2713}', '\u{22BB}', '\u{22BC}', '\u{2A5E}', '\u{2220}', '\u{2221}', '\u{2222}', '\u{221D}',
    // 0x60-0x67: msam draws \Cup (amssymb.sty:144 "64) and \Cap (:146 "65); Perl swaps them (KNOWN_PERL_ERRORS #1202)
    '\u{2323}', '\u{2322}', '\u{22D0}', '\u{22D1}', '\u{22D3}', '\u{22D2}', '\u{22CF}', '\u{22CE}',
    // 0x68-0x6F
    '\u{22CB}', '\u{22CC}', '\u{2AC5}', '\u{2AC6}', '\u{224F}', '\u{224E}', '\u{22D8}', '\u{22D9}',
    // 0x70-0x77: 0x77 is \backsimeq ⋍ (amssymb.sty:164); Perl has ≌ U+224C (KNOWN_PERL_ERRORS #1202)
    '\u{231C}', '\u{231D}', '\u{00AE}', '\u{24C8}', '\u{22D4}', '\u{2214}', '\u{223D}', '\u{22CD}',
    // 0x78-0x7F
    '\u{231E}', '\u{231F}', '\u{2720}', '\u{2201}', '\u{22BA}', '\u{229A}', '\u{229B}', '\u{229D}'
  ]
}

LoadDefinitions!({
  DeclareFontMap!("AMSa", amsa_table());
});
