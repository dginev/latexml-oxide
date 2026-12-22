use latexml_engine::{decoding_encoding, nfss_codes_denote_font, pickup_font};

use crate::prelude::*;

fn setup_cyrillic() -> Result<()> {
  DefMacro!("\\cyra", "\u{0430}");
  DefMacro!("\\cyrb", "\u{0431}");
  DefMacro!("\\cyrv", "\u{0432}");
  DefMacro!("\\cyrg", "\u{0433}");
  DefMacro!("\\cyrd", "\u{0434}");
  DefMacro!("\\cyre", "\u{0435}");
  DefMacro!("\\cyrzh", "\u{0436}");
  DefMacro!("\\cyrz", "\u{0437}");
  DefMacro!("\\cyri", "\u{0438}");
  DefMacro!("\\cyrishrt", "\u{0439}");
  DefMacro!("\\cyrk", "\u{043A}");
  DefMacro!("\\cyrl", "\u{043B}");
  DefMacro!("\\cyrm", "\u{043C}");
  DefMacro!("\\cyrn", "\u{043D}");
  DefMacro!("\\cyro", "\u{043E}");
  DefMacro!("\\cyrp", "\u{043F}");
  DefMacro!("\\cyrr", "\u{0440}");
  DefMacro!("\\cyrs", "\u{0441}");
  DefMacro!("\\cyrt", "\u{0442}");
  DefMacro!("\\cyru", "\u{0443}");
  DefMacro!("\\cyrf", "\u{0444}");
  DefMacro!("\\cyrh", "\u{0445}");
  DefMacro!("\\cyrc", "\u{0446}");
  DefMacro!("\\cyrch", "\u{0447}");
  DefMacro!("\\cyrsh", "\u{0448}");
  DefMacro!("\\cyrshch", "\u{0449}");
  DefMacro!("\\cyrhrdsn", "\u{044A}");
  DefMacro!("\\cyrery", "\u{044B}");
  DefMacro!("\\cyrsftsn", "\u{044C}");
  DefMacro!("\\cyrerev", "\u{044D}");
  DefMacro!("\\cyryu", "\u{044E}");
  DefMacro!("\\cyrya", "\u{044F}");
  DefMacro!("\\cyryo", "\u{0451}");
  DefMacro!("\\CYRA", "\u{0410}");
  DefMacro!("\\CYRB", "\u{0411}");
  DefMacro!("\\CYRV", "\u{0412}");
  DefMacro!("\\CYRG", "\u{0413}");
  DefMacro!("\\CYRD", "\u{0414}");
  DefMacro!("\\CYRE", "\u{0415}");
  DefMacro!("\\CYRZH", "\u{0416}");
  DefMacro!("\\CYRZ", "\u{0417}");
  DefMacro!("\\CYRI", "\u{0418}");
  DefMacro!("\\CYRISHRT", "\u{0419}");
  DefMacro!("\\CYRK", "\u{041A}");
  DefMacro!("\\CYRL", "\u{041B}");
  DefMacro!("\\CYRM", "\u{041C}");
  DefMacro!("\\CYRN", "\u{041D}");
  DefMacro!("\\CYRO", "\u{041E}");
  DefMacro!("\\CYRP", "\u{041F}");
  DefMacro!("\\CYRR", "\u{0420}");
  DefMacro!("\\CYRS", "\u{0421}");
  DefMacro!("\\CYRT", "\u{0422}");
  DefMacro!("\\CYRU", "\u{0423}");
  DefMacro!("\\CYRF", "\u{0424}");
  DefMacro!("\\CYRH", "\u{0425}");
  DefMacro!("\\CYRC", "\u{0426}");
  DefMacro!("\\CYRCH", "\u{0427}");
  DefMacro!("\\CYRSH", "\u{0428}");
  DefMacro!("\\CYRSHCH", "\u{0429}");
  DefMacro!("\\CYRHRDSN", "\u{042A}");
  DefMacro!("\\CYRERY", "\u{042B}");
  DefMacro!("\\CYRSFTSN", "\u{042C}");
  DefMacro!("\\CYREREV", "\u{042D}");
  DefMacro!("\\CYRYU", "\u{042E}");
  DefMacro!("\\CYRYA", "\u{042F}");
  DefMacro!("\\CYRYO", "\u{0401}");

  // The extended T2A/T2B/T2C letters (`\cyrje`, `\cyrlje`, `\cyrii`, …) are left undefined, as Perl's
  // `setupCyrillic` (fontenc.sty.ltxml:58-89) leaves them: the encoding's `.def` declares them
  // (t2aenc.def:176-237 `\DeclareTextSymbol`), and an empty stub here made it refuse the bare command,
  // so every ј љ њ ћ ђ џ і ї є ґ printed nothing (serbian-def-cyr/proba, cmpj/template; Perl keeps
  // them; ј and і print as Latin j/i, T2A's slots 106/105, as in Perl and pdftotext). The stubs (#219) kept `\@uclclist` from tripping undefined commands under `\MakeUppercase`
  // (arXiv 1209.1578, `[T1]{fontenc}`); the case mapping now reads the list's tokens without calling
  // them (`\lx@prepare@case@mapping`, sect13.rs), and 1209.1578 converts identically without them.
  AddToMacro!(
    "\\@uclclist",
    r"\cyra\CYRA\cyrabhch\CYRABHCH\cyrabhchdsc\CYRABHCHDSC\cyrabhdze\CYRABHDZE\cyrabhha\CYRABHHA\cyrae\CYRAE\cyrb\CYRB\cyrbyus\CYRBYUS\cyrc\CYRC\cyrch\CYRCH\cyrchldsc\CYRCHLDSC\cyrchrdsc\CYRCHRDSC\cyrchvcrs\CYRCHVCRS\cyrd\CYRD\cyrdelta\CYRDELTA\cyrdje\CYRDJE\cyrdze\CYRDZE\cyrdzhe\CYRDZHE\cyre\CYRE\cyreps\CYREPS\cyrerev\CYREREV\cyrery\CYRERY\cyrf\CYRF\cyrfita\CYRFITA\cyrg\CYRG\cyrgdsc\CYRGDSC\cyrgdschcrs\CYRGDSCHCRS\cyrghcrs\CYRGHCRS\cyrghk\CYRGHK\cyrgup\CYRGUP\cyrh\CYRH\cyrhdsc\CYRHDSC\cyrhhcrs\CYRHHCRS\cyrhhk\CYRHHK\cyrhrdsn\CYRHRDSN\cyri\CYRI\cyrie\CYRIE\cyrii\CYRII\cyrishrt\CYRISHRT\cyrishrtdsc\CYRISHRTDSC\cyrizh\CYRIZH\cyrje\CYRJE\cyrk\CYRK\cyrkbeak\CYRKBEAK\cyrkdsc\CYRKDSC\cyrkhcrs\CYRKHCRS\cyrkhk\CYRKHK\cyrkvcrs\CYRKVCRS\cyrl\CYRL\cyrldsc\CYRLDSC\cyrlhk\CYRLHK\cyrlje\CYRLJE\cyrm\CYRM\cyrmdsc\CYRMDSC\cyrmhk\CYRMHK\cyrn\CYRN\cyrndsc\CYRNDSC\cyrng\CYRNG\cyrnhk\CYRNHK\cyrnje\CYRNJE\cyrnlhk\CYRNLHK\cyro\CYRO\cyrotld\CYROTLD\cyrp\CYRP\cyrphk\CYRPHK\cyrq\CYRQ\cyrr\CYRR\cyrrdsc\CYRRDSC\cyrrhk\CYRRHK\cyrrtick\CYRRTICK\cyrs\CYRS\cyrsacrs\CYRSACRS\cyrschwa\CYRSCHWA\cyrsdsc\CYRSDSC\cyrsemisftsn\CYRSEMISFTSN\cyrsftsn\CYRSFTSN\cyrsh\CYRSH\cyrshch\CYRSHCH\cyrshha\CYRSHHA\cyrt\CYRT\cyrtdsc\CYRTDSC\cyrtetse\CYRTETSE\cyrtshe\CYRTSHE\cyru\CYRU\cyrushrt\CYRUSHRT\cyrv\CYRV\cyrw\CYRW\cyry\CYRY\cyrya\CYRYA\cyryat\CYRYAT\cyryhcrs\CYRYHCRS\cyryi\CYRYI\cyryo\CYRYO\cyryu\CYRYU\cyrz\CYRZ\cyrzdsc\CYRZDSC\cyrzh\CYRZH\cyrzhdsc\CYRZHDSC"
  );
  Ok(())
}

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Font Encoding
  // We ALSO need to read in or set the char=>unicode mapping.

  // fontenc.sty (2025/07/18) un-marks itself at its end — `\global\let
  // \ver@fontenc.sty\relax`, `\global\let\opt@fontenc.sty\relax` — so EVERY
  // `\usepackage[<encs>]{fontenc}` loads it again with the new encodings
  // (no option clash). Perl's binding is loaded once (Package.pm:2328), so
  // montex's second request (mls.sty:416 `[LMS,LMO,LMA,LMC,T1]` after
  // ctib.sty's `[LCT,T1]`) never input lmcenc.def → `\MyTogrog` undefined
  // (SHARED, pdflatex clean). The loader honours the declaration
  // (content.rs `already_handled`). Guard:
  // `perfect_kernel_batch56::fontenc_reloads_with_new_encodings`.
  AssignValue!("fontenc.sty_unmarks_itself" => true, Some(Scope::Global));

  DeclareOption!(None, {
    let current_option = Expand!(T_CS!("\\CurrentOption")).to_string();
    push_value("font_encodings", Stored::String(pin(current_option)))?;
  });

  // WELL... Actually, some "encodings" map the normal 7bit (or 8)
  // apparently ASCII input characters to a completely different font.
  // EG. OT2 maps to cyrillic.

  ProcessOptions!();
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  if let Some(font_encodings) = lookup_vecdeque("font_encodings")
    && !font_encodings.is_empty()
  {
    setup_cyrillic()?;
    let mut any_encoding = false;
    for encoding_stored in font_encodings.into_iter() {
      if let Stored::String(enc_sym) = encoding_stored {
        let encoding = to_string(enc_sym);
        // Skip the synthetic "ASCII" encoding leaked by Semiverbatim scope
        // (state.rs::begin_semiverbatim sets local font encoding to "ASCII"
        // "to stay as ASCII as possible"). If a Semiverbatim-scoped option
        // expansion of `\@defaultenc → \f@encoding` runs while that scope
        // is live, the option vector picks up "ASCII", and the load loop
        // tries `\InputDefinitions{asciienc}` — no such file exists in TL,
        // and the runaway recovery branch then trips the 100M-token limit
        // (witness 2402.02591: `\usepackage{tipa}` whose tipa.sty L55
        // `\RequirePackage[T3,\@defaultenc]{fontenc}` is what triggers it).
        // ASCII is not a real LaTeX font encoding — silently skip.
        if encoding == "ASCII" {
          continue;
        }
        DefMacro!(T_CS!("\\encodingdefault"), None, Tokens!(Explode!(encoding)),
            scope => Some(Scope::Global));
        let encfile = encoding.to_lowercase() + "enc";
        // Load fontmap BEFORE the enc def file, so \DeclareTextSymbol
        // can look up glyph positions during def loading.
        let has_fontmap = load_font_map(&encoding).is_some();
        // fontenc.sty:81-83 (formats from 2020/02/02 on): the `.def` is input
        // only while `\T@<enc>` is undefined. The format preloads T1, OT1,
        // TS1, OML, OMS and OMX (the dump carries `\T@T1` …), and Perl skips
        // them through the dumped `t1enc.def_loaded` flag (Package.pm:2328-
        // 2330), which our dump reader drops. Re-inputting t1enc.def re-ran
        // `\DeclareFontEncoding{T1}` and t1enc.dfu at document time, making
        // `ș`/`ț` active `\textcommabelow s` — the kernel's `\ooalign` fallback,
        // so "Roșca" came out as a two-row tabular, and inside a natbib
        // `\bibitem` label, whose author list is split at commas, a
        // PushbackLimit Fatal (arXiv 2605.20924, 2605.08338, 2605.19649,
        // 2605.23281, 2605.13873, 2605.31401, 2605.21804; Perl and pdflatex
        // clean). Guard: `perfect_kernel_batch56::fontenc_keeps_preloaded_encoding`.
        if !is_defined(&s!("\\T@{encoding}")) {
          InputDefinitions!(&encfile, extension => Some(Cow::Borrowed("def")));
        }
        if has_fontmap {
          MergeFont!(encoding => encoding);
        }
        any_encoding = true;
      } else {
        let message = s!(
          "Only strings should be stored as font encoding names, at: {:?}",
          encoding_stored
        );
        Error!("fontenc", "font_encodings", message);
      }
    }
    // fontenc.sty:116 `\usefont\encodingdefault…`: the encoding in force is
    // `\encodingdefault` after the last option, fontmap or not (one without
    // decodes through OT1, `decoding_encoding`). Only the mapped ones were
    // merged above (Perl fontenc.sty.ltxml:90-99 alike), so `[LGR,TU]` left
    // LGR active and every Latin letter of the body came out Greek
    // (greek-fontenc's test-tuenc-greek, recall 25 %). Under pdfTeX,
    // tuenc.def itself turns the default to T1 ("Defaulting to T1 encoding").
    if any_encoding {
      let encoding = Expand!(T_CS!("\\encodingdefault")).to_string();
      if !encoding.is_empty() && encoding != "ASCII" {
        MergeFont!(encoding => decoding_encoding(encoding));
      }
    }
  }
  // fontenc.sty:116 ends in `\selectfont`, with or without options, whose `\pickup@font` (latex.ltx :12576-12579,
  // :10582-10585) defines the NFSS name and `\font@name`; `\fontname\csname\f@encoding/…\endcsname` in the
  // preamble reads it (2010.06061). The family/series/shape defaults are not applied here (Perl alike), so a code
  // set but not yet selected (`\fontfamily{cmss}` before fontenc) names another font: with `define` false nothing is
  // defined and `\font@name` is the font in force (`\the\font`).
  pickup_font(nfss_codes_denote_font())?;
  // `\let\opt@fontenc.sty\relax`: the option list does not carry over
  // into the next load.
  AssignValue!("font_encodings" => Stored::VecDequeStored(VecDeque::new()), Some(Scope::Global));

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
});
