//! babel_support.sty — LaTeXML support macros for babel
//! Perl: babel_support.sty.ltxml (169 lines)
//!
//! Provides: Unicode quote characters, language→ISO mapping,
//! \selectlanguage hook for xml:lang attribute.
use crate::prelude::*;

/// Map a babel language option to its BCP 47 / ISO language tag.
/// Ported from Perl babel_support.sty.ltxml's `$bbl_language_map`.
/// Used by both `\ltx@bbl@select@language` (runtime switch) and
/// `\lx@babel@activate@mainlang` (load-time main-language resolution).
pub fn babel_language_to_iso(lang: &str) -> Option<&'static str> {
  match lang {
    "albanian" => Some("sq"),
    "acadian" | "canadien" => Some("fr-CA"),
    "afrikaans" => Some("af"),
    "american" | "USenglish" => Some("en-US"),
    "australian" => Some("en-AU"),
    "austrian" | "naustrian" => Some("de-AT"),
    "bahasa" | "bahasai" | "indon" | "indonesian" => Some("in"),
    "bahasam" | "malay" | "meyalu" => Some("ms"),
    "basque" => Some("eu"),
    "breton" => Some("br"),
    "bulgarian" => Some("bg"),
    "brazil" | "brazilian" => Some("pt-BR"),
    "british" | "UKenglish" => Some("en-GB"),
    "canadian" => Some("en-CA"),
    "catalan" => Some("ca"),
    "croatian" => Some("hr"),
    "czech" => Some("cs"),
    "danish" => Some("da"),
    "dutch" => Some("nl"),
    "english" => Some("en"),
    "esperanto" => Some("eo"),
    "estonian" => Some("et"),
    "finnish" => Some("fi"),
    "francais" | "french" | "frenchb" => Some("fr"),
    "galician" => Some("gl"),
    "german" | "germanb" | "ngerman" | "ngermanb" => Some("de"),
    "greek" | "polutonikogreek" => Some("el"),
    "hebrew" => Some("he"),
    "hindi" => Some("hi"),
    "hungarian" => Some("hu"),
    "icelandic" => Some("is"),
    "interlingua" => Some("ia"),
    "irish" => Some("ga"),
    "italian" => Some("it"),
    "latin" => Some("la"),
    "lowersorbian" => Some("dsb"),
    "newzealand" => Some("en-NZ"),
    "norsk" | "nynorsk" => Some("nn"),
    "nswissgerman" | "swissgerman" => Some("gsw"),
    "polish" => Some("pl"),
    "portuges" | "portuguese" => Some("pt"),
    "romanian" => Some("ro"),
    "romansh" => Some("rm"),
    "russian" | "russianb" => Some("ru"),
    "samin" => Some("se"),
    "scottish" => Some("gd"),
    "serbian" | "serbianc" => Some("sr"),
    "slovak" => Some("sk"),
    "slovene" => Some("sl"),
    "spanish" => Some("es"),
    "swedish" => Some("sv"),
    "thai" => Some("th"),
    "turkish" => Some("tr"),
    "ukraineb" | "ukrainian" => Some("uk"),
    "usorbian" | "uppersorbian" => Some("hsb"),
    "vietnamese" | "vietnam" => Some("vi"),
    "welsh" => Some("cy"),
    _ => None,
  }
}

/// True (locally) while the document has switched the shorthand `ch` off (`\shorthandoff`).
pub(crate) fn shorthand_off_key(ch: char) -> String { s!("babel_shorthand_off:{ch}") }

/// Flip the French active punctuation (`:`, `;`, `!`, `?`) to catcode ACTIVE
/// and attach their thin-space dispatch meanings. Shared by the runtime
/// `\selectlanguage` hook (body switches) and the `\begin{document}` deferral
/// (preamble switches — see `\lx@bbl@begindoc@french@punct`). Real babel turns
/// shorthands on only at `\begin{document}`; activating in the preamble
/// corrupts packages loaded after `\selectlanguage{french}`.
pub(crate) fn activate_french_active_punct() {
  for &(ch, cs_name) in &[
    (':', "\\lx@french@punct@colon"),
    (';', "\\lx@french@punct@semi"),
    ('!', "\\lx@french@punct@exclam"),
    ('?', "\\lx@french@punct@question"),
  ] {
    // (babel sets a shorthand's catcode at \begin{document} alone, so no language switch undoes `\shorthandoff`)
    if lookup_bool(&shorthand_off_key(ch)) {
      continue;
    }
    if let Some(defn) = lookup_meaning(&T_CS!(cs_name)) {
      assign_catcode(ch, Catcode::ACTIVE, Some(Scope::Global));
      assign_meaning(&T_ACTIVE!(ch), defn, Some(Scope::Global));
    }
  }
}

#[rustfmt::skip]
LoadDefinitions!({
  // etoolbox is not babel's: italian.ldf:176 and occitan.ldf:131 load it themselves (0710.5177), and a document under
  // any other language may define `\undef` or `\ifblank` itself (1709.00744; Perl loads none here either).

  // Pre-define `\bbl@languages` as an empty stub so any babel-XX.tex
  // language file that references it at L21 (e.g. babel-german.tex,
  // babel-italian.tex) finds something. babel.sty itself guards with
  // `\ifx\bbl@languages\@undefined` (L266, L978) but the per-language
  // .tex files do NOT — they assume `\bbl@languages` was set up by
  // an earlier babel.sty load. With our `\usepackage[<lang>]{babel}`
  // path, the language `.tex` is sometimes processed before babel.sty
  // finishes its own setup; pre-defining here covers that load order.
  // Mirrors the conditional definition in `nil.ldf.ltxml` (Perl L20-21
  // / Rust nil_ldf.rs:6-8) but applied at the `babel_support` layer
  // so it's always in scope before any lang.tex loads.
  if !IsDefined!(&T_CS!("\\bbl@languages")) {
    def_macro_noop("\\bbl@languages")?;
  }

  // Unicode quote characters (Perl L24-42)
  //
  // Perl: DefPrimitiveI('\ij', undef, "ij") etc. — DefPrimitive with literal
  // string body, emits a Box. Rust uses DefMacro with string body which
  // expands and re-tokenizes into character tokens. Both produce the same
  // HTML output; for these simple language-shortcut/digraph CSes the DP
  // audit flags 15 structural DefPrimitiveI↔DefMacro mismatches that are
  // intentional — DefMacro is idiomatic Rust for plain-text CS aliases.
  DefMacro!("\\ij", "ij");
  DefMacro!("\\IJ", "IJ");

  DefMacro!("\\flq", "\u{2039}");
  DefMacro!("\\frq", "\u{203A}");
  DefMacro!("\\flqq", "\u{00AB}");
  DefMacro!("\\frqq", "\u{00BB}");

  DefMacro!("\\glq", "\u{201A}");
  DefMacro!("\\grq", "\u{2018}");
  DefMacro!("\\glqq", "\u{201E}");
  DefMacro!("\\grqq", "\u{201C}");

  DefMacro!("\\SS", "SS");

  DefMacro!("\\guilsinglleft", "\u{2039}");
  DefMacro!("\\guilsinglright", "\u{203A}");
  DefMacro!("\\guillemotleft", "\u{00AB}");
  DefMacro!("\\guillemotright", "\u{00BB}");

  // Shutup about hyphenation patterns (Perl L45)
  def_macro_noop("\\@nopatterns{}")?;

  // babel.sty:1692 `\nobreak\hskip\z@skip`: a line may break here, which no `tex=` of a formula should say (Dutch `"e`)
  RawTeX!(r"\let\bbl@allowhyphens\@empty");

  // Hook into \select@language, \foreign@language, \bbl@switch
  // to set xml:lang attribute via MergeFont(language)
  Let!("\\ltx@save@bbl@switch", "\\bbl@switch");
  Let!("\\ltx@save@select@language", "\\select@language");
  Let!("\\ltx@save@foreign@language", "\\foreign@language");

  RawTeX!(r#"\def\select@language#1{\ltx@save@select@language{#1}\ltx@bbl@select@language{#1}}"#);
  RawTeX!(r#"\def\foreign@language#1{\ltx@save@foreign@language{#1}\ltx@bbl@select@language{#1}}"#);
  RawTeX!(r#"\def\bbl@switch#1{\ltx@save@bbl@switch{#1}\ltx@bbl@select@language{#1}}"#);

  DefPrimitive!("\\ltx@bbl@select@language{}", sub[(language)] {
    let lang = language.to_string();
    let iso = babel_language_to_iso(&lang);
    if let Some(code) = iso {
      // Set cf@encoding to current encoding
      def_macro(T_CS!("\\cf@encoding"), None,
        do_expand(T_CS!("\\f@encoding"))?, None)?;
      // Merge language into font → produces xml:lang attribute
      merge_font(Font { language: Some(Cow::Owned(code.to_string())), ..Font::default() });
      // Greek needs nothing here: greek.ldf is raw-loaded, so `\extrasgreek`'s `\greekscript` selects LGR, babel's
      // active `~` dispatches to polytonic Greek's `\bbl@greek@tilde` shorthand (greek.ldf:575-579, babel.sty:
      // 1531-1533), and `\noextrasgreek` restores both (`\BabelGreekRestoreFontEncoding`, greek.ldf:150-170). A
      // copy of that here set the perispomeni for any Greek and, saved again when this hook ran a second time (from
      // `\select@language` and its `\bbl@switch`), kept it after Greek: every later tie printed ῀ (Perl has none).
      // Guard `perfect_kernel_batch60::greek_tilde_is_polytonic_and_restored`.
      // French active punctuation: Perl's frenchb.ldf `\extrasfrench`
      // hook activates `:`, `;`, `!`, `?` to emit a thin space before them;
      // `\noextrasfrench` deactivates on language exit. We mirror that.
      //
      // Dispatch primitives are defined in babel_sty.rs unconditionally.
      // Real babel defers shorthand activation to `\begin{document}`:
      // flipping `:;!?` to active while still in the PREAMBLE corrupts any
      // package loaded after `\selectlanguage{french}` — e.g. adjustbox,
      // whose graphicx `!` natural-size sentinel then tokenizes as an active
      // char and the glue parser hits it: "Missing close parenthesis in Glue
      // expr. Got T_ACTIVE[!]". Skip activation in the preamble; babel
      // re-fires `\selectlanguage{\bbl@main@language}` at `\begin{document}`
      // (via its AtBeginDocument hook), running this hook again with
      // `inPreamble` cleared, which performs the activation then. A body-level
      // `\selectlanguage` switch (inPreamble already false) still activates
      // immediately. Witness 1712.07003 (`\selectlanguage{french}` in the
      // preamble, then `\usepackage{adjustbox}`).
      if code == "fr" && !lookup_bool("inPreamble") {
        // Entering French in the document body: activate immediately. Preamble
        // switches are deferred to \begin{document} by the begin-document hook
        // below (so packages loaded after \selectlanguage see catcode-12 `!`).
        activate_french_active_punct();
      }
      // Leaving French does not automatically deactivate the
      // active-char meanings. The dispatch primitives (\lx@french@punct@*)
      // check \languagename themselves and fall back to bare punctuation in
      // non-French groups. DOCUMENT_LANGUAGE is only set once at babel-init
      // by \lx@babel@activate@mainlang (setting per-\selectlanguage would
      // clobber the root xml:lang when the body switches languages).
    }
  });

  // Deferred French-shorthand activation. The `\selectlanguage` hook above
  // skips activation while `inPreamble`, so `\selectlanguage{french}` followed
  // by `\usepackage{adjustbox}` (or any package whose macros embed a literal
  // `!`, e.g. graphicx's natural-size sentinel) loads with `!` still catcode-12
  // — matching real babel, which turns shorthands on at `\begin{document}`.
  // Re-run the activation here if the resolved document language is French.
  // Witness 1712.07003. (Body-level `\selectlanguage` switches happen after
  // `inPreamble` is cleared and activate immediately in the hook above.)
  DefPrimitive!("\\lx@bbl@begindoc@french@punct", {
    if lookup_string("DOCUMENT_LANGUAGE") == "fr" {
      activate_french_active_punct();
    }
  });
  RawTeX!(r"\AtBeginDocument{\lx@bbl@begindoc@french@punct}");

  // Pretend we've got hyphenation patterns for ANY language (Perl L158-167). A language the format has patterns for
  // (`\l@french`) is tested by expansion only, as babel's own `\iflanguage` (babel.sty:562-568) — cjs-rcs-article.cls:368
  // `\edef\CJS@runningauthor@and{\iflanguage{french}{ et }{ and }}` (2608.13762); Perl's `\edef\@@@@lang{…}` (read
  // nowhere) was undefined there, an Error (KNOWN_PERL_ERRORS #861). Only an unknown one is allocated.
  DefMacro!("\\iflanguage{}", r#"\expandafter\ifx\csname l@#1\endcsname\relax
  \expandafter\newlanguage\csname l@#1\endcsname\fi
\ifnum\csname l@#1\endcsname=\language
  \expandafter\@firstoftwo
\else
  \expandafter\@secondoftwo
\fi"#);
});
