//! hepunits.sty over siunitx, and for a paper written for hepunits 1.x over SIunits as well.
//!
//! TL's hepunits 2.0.0 (2020/04/10) loads siunitx and declares its units with `\DeclareSIUnit` (:33, :45-137),
//! free-standing only under `freestanding` (:37-39), so siunitx makes each free unit `\ERROR` at `\begin{document}`
//! and `$m=125\,\GeV$` of a paper written for 1.x (2007-2020) lost its unit (1104.2893, 1111.2437, 1808.02634,
//! 1012.5966, 1510.07658). A copy the paper ships is read as TeX reads it (1005.1784, 1908.02179, 1202.1391 ship
//! 1.1.1). Without a 2.0-only option (`sicmds`, `freestanding`; :23, :25) or siunitx loaded first, 1.1.1 (2007/09/27)
//! is read beside 2.0: its options, SIunits (:81-83) and its units by SIunits' `\addunit` (:18, :89-172), with 2.0's
//! units kept for siunitx's arguments (`\SI{5}{\GeV}`). `\unit` is SIunits' own (SIunits.sty:113) where the era is
//! proven 1.x, else it reads either era's call (1505.05783, 1810.00016), a `\unit` defined before hepunits (units.sty)
//! kept for the one-argument calls. OXIDIZED_DESIGN_DIVERGENCES #1307, KNOWN_PERL_ERRORS #1464.
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: hepunits.sty.ltxml — extension of siunitx with additional units
  let siunits_first = package_loaded("SIunits");
  // A `\unit` defined before hepunits (units; unitsdef loads it), other than SIunits' binding's `\let\unit\SI`:
  // 2.0's siunitx keeps it (siunitx.sty:9189, `\NewDocumentCommand` refuses), 1.x's SIunits replaces it (:113).
  let unit_before = is_defined("\\unit") && !unit_is_siunits_binding();
  if papers_own_copy("hepunits.sty").is_some() {
    // The paper's copy, as TeX reads it (1005.1784, 1908.02179, 1202.1391 ship 1.1.1). A 1.x copy loads SIunits; one
    // that defines its own `\unit` keeps it.
    InputDefinitions!("hepunits", noltxml => true, extension => Some(Cow::Borrowed("sty")));
    if !siunits_first && package_loaded("SIunits") {
      restore_siunitx_numbers()?;
      siunits_own_unit();
    }
  } else if written_for_hepunits_2() {
    RequirePackage!("siunitx");
    InputDefinitions!("hepunits", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  } else {
    let proven_1 = written_for_hepunits_1();
    if unit_before {
      Let!("\\lx@hepunits@unit", "\\unit");
    }
    RawTeX!(HEPUNITS_1_OPTIONS);
    if !siunits_first {
      restore_siunitx_numbers()?;
    }
    // 2.0's file between 1.1.1's packages and units, its `\ProcessOptions` (:26) given none, the class's hidden too:
    // 1.1.1's took them (an unknown one errs once), and 2.0's `noprefixcmds` branch (:27) `\def`s through its own
    // `\fi`. Its :20 resets 1.1.1's `\@HEPopt@noprefixcmds`, kept aside in `\lx@hepunits@noprefixcmds`.
    let class_options = lookup_value("class_options");
    if class_options.is_some() {
      assign_value("class_options", Stored::VecDequeStored(VecDeque::new()), Some(Scope::Global));
    }
    let read = with_let(&T_CS!("\\opt@hepunits.sty"), &T_CS!("\\@empty"), || {
      InputDefinitions!("hepunits", noltxml => true, extension => Some(Cow::Borrowed("sty")));
      Ok(())
    });
    if let Some(class_options) = class_options {
      assign_value("class_options", class_options, Some(Scope::Global));
    }
    read?;
    RawTeX!(HEPUNITS_1_UNITS);
    if proven_1 {
      siunits_own_unit();
    } else if !siunits_first {
      // Either era's call (1505.05783, 1810.00016): SIunits' `\unit{<number>}{<unit>}` (SIunits.sty:113) where its
      // first argument has a digit and a non-empty `{` group follows; else `\si` or the earlier `\unit`. OD #1307.
      let one = if unit_before { "\\lx@hepunits@unit" } else { "\\si" };
      DefMacro!("\\unit", sub[_args] {
        let braced = |command: &str, options: Option<Tokens>, argument: Tokens| {
          let mut out = vec![T_CS!(command)];
          if let Some(options) = options {
            out.push(T_OTHER!("["));
            out.extend(options.unlist());
            out.push(T_OTHER!("]"));
          }
          out.push(T_BEGIN!());
          out.extend(argument.unlist());
          out.push(T_END!());
          Tokens::new(out)
        };
        if let Some(options) = read_optional(None)? {
          return Ok(braced(one, Some(options), read_arg(ExpansionLevel::Off)?));
        }
        let first = read_arg(ExpansionLevel::Off)?;
        // A catcode-12 digit at any depth (`$\sqrt{2}$`, `[300,380]`), read off the tokens, not their spelling.
        let digit = first.unlist_ref().iter().any(|t| {
          t.get_catcode() == Catcode::OTHER && (u32::from(b'0')..=u32::from(b'9')).contains(&t.get_charcode())
        });
        // A script outside `$…$`, `\(…\)` is a unit's (`\unit{km/s^2} {for $x>0$}`; DG 2026-12-17), by meaning (`\sp`):
        // 1.1.1's default `textstyle` sets the number in text (SIunits.sty:113, :552), where TeX rejects a bare script.
        let mut in_math = false;
        let bare_script = first.unlist_ref().iter().any(|t| match t.get_catcode() {
          Catcode::SUPER | Catcode::SUB => !in_math,
          Catcode::MATH => {
            in_math = !in_math;
            false
          },
          Catcode::CS => {
            if x_equals(t, &T_SUPER!()) || x_equals(t, &T_SUB!()) {
              return !in_math;
            } else if x_equals(t, &T_MATH!()) {
              in_math = !in_math;
            } else if x_equals(t, &T_CS!("\\(")) {
              in_math = true;
            } else if x_equals(t, &T_CS!("\\)")) {
              in_math = false;
            }
            false
          },
          _ => false,
        });
        // Opening with a siunitx unit or prefix, the digit is an exponent's (`\unit{\metre^{2}} {see}`), siunitx's.
        let opens_with_unit = first.unlist_ref().iter().find(|t| t.get_catcode() != Catcode::SPACE).is_some_and(|t| {
          t.get_catcode() == Catcode::CS
            && lookup_mapping("siunitx_macros", t.to_string().trim_start_matches('\\')).is_some()
        });
        let quantity = digit && !bare_script && !opens_with_unit && {
          let _tabs = SuppressedTabMarks::for_argument_scan();
          let mut peeked = Vec::new();
          let next = loop {
            match read_token()? {
              Some(token) if token.get_catcode() == Catcode::SPACE => peeked.push(token),
              next => break next,
            }
          };
          let group = next.as_ref().is_some_and(|token| token.get_catcode() == Catcode::BEGIN);
          peeked.extend(next);
          // `\newcommand\lumi{\unit{cm^{-2}}}` … `\lumi{}`: an empty group is the one-argument form's, put back.
          let empty = group && {
            let inner = read_token()?;
            let empty = inner.as_ref().is_some_and(|token| token.get_catcode() == Catcode::END);
            peeked.extend(inner);
            empty
          };
          unread_vec(peeked);
          group && !empty
        };
        Ok(braced(if quantity { "\\lx@siunits@quantity" } else { one }, None, first))
      }, protected => true);
    }
  }
});

/// SIunits' binding turns siunitx's number parsing off for its `\let\unit\SI`; hepunits 1.x loads no siunitx and its
/// `\unit` is SIunits' own (`\lx@siunits@quantity`), so a paper's `\SI{2.5e-3}{\GeV}`, `\num{12345.678}` and a later
/// siunitx's `\numrange{60}{5e4}` (2608.25790) keep siunitx's defaults (siunitx_sty/version2.rs). Not for a paper
/// that loaded SIunits itself, whose `\unit` stays that binding's.
fn restore_siunitx_numbers() -> Result<()> {
  RawTeX!(r"\lx@six@own@sisetup{parse-numbers = true, input-product = x}");
  Ok(())
}

/// Whether `\unit` is SIunits' binding's `\let\unit\SI` (siunits_sty.rs).
fn unit_is_siunits_binding() -> bool {
  package_loaded("SIunits") && x_equals(&T_CS!("\\unit"), &T_CS!("\\lx@six@own@SI"))
}

/// SIunits' own `\unit` (SIunits.sty:113) where `\unit` is still SIunits' binding's, not one that a shipped copy or a
/// package loaded after SIunits defined.
fn siunits_own_unit() {
  if unit_is_siunits_binding() {
    Let!("\\unit", "\\lx@siunits@quantity");
  }
}

/// The options given to hepunits (`keys`: its own, `opt@hepunits.sty`, and the class's, `class_options`).
fn given_options(keys: &[&str]) -> Vec<String> {
  keys
    .iter()
    .flat_map(|key| lookup_vecdeque(key).unwrap_or_default())
    .flat_map(|item| match item {
      Stored::String(s) => vec![with(s, |s| s.trim().to_string())],
      Stored::Strings(ss) => ss
        .iter()
        .map(|s| with(*s, |s| s.trim().to_string()))
        .collect(),
      _ => vec![],
    })
    .collect()
}

/// Whether the paper was written for hepunits 2.0: it gives an option only 2.0 declares (:23, :25), or it loaded
/// siunitx first, which errs on the SIunits 1.1.1 loads (siunitx.sty:55-68 `incompatible-package`; SIunits' binding
/// loads siunitx's machinery, so a paper that loaded SIunits is not one of these).
fn written_for_hepunits_2() -> bool {
  (package_loaded("siunitx") && !package_loaded("SIunits"))
    || given_options(&["opt@hepunits.sty", "class_options"])
      .iter()
      .any(|option| matches!(option.as_str(), "sicmds" | "freestanding"))
}

/// Whether the paper was written for hepunits 1.x: it gives hepunits an option only 1.1.1 declares (its
/// `\DeclareOption`s in [`HEPUNITS_1_OPTIONS`] other than `noprefixcmds`, which 2.0.0 declares too, :24): `textstyle`,
/// `notextstyle` (1808.02634), `cdot`, the space options, `squaren`, `Gray`, `binary`, `derived`, …; not a class
/// option, which 2.0.0 ignores where undeclared, so babel's `\documentclass[italian]` proves nothing.
fn written_for_hepunits_1() -> bool {
  let declared: Vec<&str> = HEPUNITS_1_OPTIONS
    .split("\\DeclareOption{")
    .skip(1)
    .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
    .filter(|name| *name != "noprefixcmds")
    .collect();
  given_options(&["opt@hepunits.sty"])
    .iter()
    .any(|option| declared.contains(&option.as_str()))
}

/// hepunits 1.1.1 :17-83: its options, those passed on to SIunits, and the packages it loads (SIunits' binding loads
/// siunitx's machinery, whose free commands it leaves free).
const HEPUNITS_1_OPTIONS: &str = r"\DeclareRobustCommand{\@NewUnit}[2]{\addunit{#1}{#2}}
\def\@yes{yes}
\def\@HEPopt@noprefixcmds{}
\def\@SIopt@cdot{}
\def\@SIopt@space{mediumspace}
\def\@SIopt@qspace{thickqspace}
\def\@SIopt@amssquare{squaren}
\def\@SIopt@pstricks{}
\def\@SIopt@Gray{}
\def\@SIopt@italian{}
\def\@SIopt@textstyle{yes}
\def\@SIopt@binary{}
\def\@SIopt@noams{}
\def\@SIopt@derivedinbase{}
\def\@SIopt@derived{}
\DeclareOption{noprefixcmds}{\def\@HEPopt@noprefixcmds{yes}}
\DeclareOption{cdot}{\def\@SIopt@cdot{yes}}
\DeclareOption{thickspace}{\def\@SIopt@space{thickspace}}
\DeclareOption{mediumspace}{\def\@SIopt@space{mediumspace}}
\DeclareOption{thinspace}{\def\@SIopt@space{thinspace}}
\DeclareOption{thickqspace}{\def\@SIopt@qspace{thickqspace}}
\DeclareOption{mediumqspace}{\def\@SIopt@qspace{mediumqspace}}
\DeclareOption{thinqspace}{\def\@SIopt@qspace{thinqspace}}
\DeclareOption{noamssquareissue}{\def\@SIopt@amssquare{}}
\DeclareOption{amssymb}{\def\@SIopt@amssquare{amssymb}}
\DeclareOption{squaren}{\def\@SIopt@amssquare{squaren}}
\DeclareOption{pstricks}{\def\@SIopt@pstricks{yes}}
\DeclareOption{Gray}{\def\@SIopt@Gray{yes}}
\DeclareOption{italian}{\def\@SIopt@italian{yes}}
\DeclareOption{textstyle}{\def\@SIopt@textstyle{yes}}
\DeclareOption{notextstyle}{\def\@SIopt@textstyle{}}
\DeclareOption{binary}{\def\@SIopt@binary{yes}}
\DeclareOption{noams}{\def\@SIopt@noams{yes}}
\DeclareOption{derivedinbase}{\def\@SIopt@derivedinbase{yes}}
\DeclareOption{derived}{\def\@SIopt@derived{yes}}
\ProcessOptions
\ifx\@SIopt@cdot\@yes\PassOptionsToPackage{cdot}{SIunits}\fi
\ifx\@SIopt@pstricks\@yes\PassOptionsToPackage{pstricks}{SIunits}\fi
\ifx\@SIopt@Gray\@yes\PassOptionsToPackage{Gray}{SIunits}\fi
\ifx\@SIopt@italian\@yes\PassOptionsToPackage{italian}{SIunits}\fi
\ifx\@SIopt@textstyle\@yes\PassOptionsToPackage{textstyle}{SIunits}\fi
\ifx\@SIopt@binary\@yes\PassOptionsToPackage{binary}{SIunits}\fi
\ifx\@SIopt@noams\@yes\PassOptionsToPackage{noams}{SIunits}\fi
\ifx\@SIopt@derivedinbase\@yes\PassOptionsToPackage{derivedinbase}{SIunits}\fi
\ifx\@SIopt@derived\@yes\PassOptionsToPackage{derived}{SIunits}\fi
\ifx\@SIopt@space\@empty\else\PassOptionsToPackage{\@SIopt@space}{SIunits}\fi
\ifx\@SIopt@qspace\@empty\else\PassOptionsToPackage{\@SIopt@qspace}{SIunits}\fi
\ifx\@SIopt@amssquare\@empty\else\PassOptionsToPackage{\@SIopt@amssquare}{SIunits}\fi
\RequirePackage{amsmath}
\RequirePackage{xspace}
\RequirePackage{SIunits}
\let\lx@hepunits@noprefixcmds\@HEPopt@noprefixcmds";

/// hepunits 1.1.1 :89-172, its units.
const HEPUNITS_1_UNITS: &str = r"\let\@HEPopt@noprefixcmds\lx@hepunits@noprefixcmds
\@NewUnit{\Hz}{\hertz}
\ifx\@HEPopt@noprefixcmds\@empty
\@NewUnit{\nm}{\nano\metre}
\@NewUnit{\micron}{\micro\metre}
\@NewUnit{\mm}{\milli\metre}
\@NewUnit{\cm}{\centi\metre}
\@NewUnit{\mrad}{\milli\rad}
\@NewUnit{\as}{\atto\second}
\@NewUnit{\fs}{\femto\second}
\@NewUnit{\ps}{\pico\second}
\@NewUnit{\ns}{\nano\second}
\@NewUnit{\mHz}{\milli\hertz}
\@NewUnit{\kHz}{\kilo\hertz}
\@NewUnit{\MHz}{\mega\hertz}
\@NewUnit{\GHz}{\giga\hertz}
\@NewUnit{\THz}{\tera\hertz}
\fi
\@NewUnit{\gauss}{G}
\@NewUnit{\invcmsqpersecond}{\rpsquare{\centi\metre}\usk\reciprocal{\second}}
\@NewUnit{\invcmsqpersec}{\invcmsqpersecond}
\DeclareRobustCommand{\lumiunits}{\invcmsqpersecond}
\@NewUnit{\invbarn}{\reciprocal\barn\xspace}
\ifx\@HEPopt@noprefixcmds\@empty
\@NewUnit{\nanobarn}{\nano\barn\xspace}
\@NewUnit{\picobarn}{\pico\barn\xspace}
\@NewUnit{\femtobarn}{\femto\barn\xspace}
\@NewUnit{\attobarn}{\atto\barn\xspace}
\@NewUnit{\zeptobarn}{\zepto\barn\xspace}
\@NewUnit{\yoctobarn}{\yocto\barn\xspace}
\@NewUnit{\invnanobarn}{\nano\invbarn\xspace}
\@NewUnit{\invpicobarn}{\pico\invbarn\xspace}
\@NewUnit{\invfemtobarn}{\femto\invbarn\xspace}
\@NewUnit{\invattobarn}{\atto\invbarn\xspace}
\@NewUnit{\invzeptobarn}{\zepto\invbarn\xspace}
\@NewUnit{\invyoctobarn}{\yocto\invbarn\xspace}
\@NewUnit{\invnb}{\invnanobarn}
\@NewUnit{\invpb}{\invpicobarn}
\@NewUnit{\invfb}{\invfemtobarn}
\@NewUnit{\invab}{\invattobarn}
\@NewUnit{\invzb}{\invzeptobarn}
\@NewUnit{\invyb}{\invyoctobarn}
\fi
\DeclareRobustCommand{\clight}{\ensuremath{c}}
\@NewUnit{\eV}{\electronvolt\xspace}
\@NewUnit{\inveV}{\reciprocal\electronvolt\xspace}
\@NewUnit{\eVoverc}{\ensuremath{\eV\!/\clight}\xspace}
\@NewUnit{\eVovercsq}{\ensuremath{\eV\!/\clight^{2}}\xspace}
\ifx\@HEPopt@noprefixcmds\@empty
\@NewUnit{\meV}{\milli\eV}
\@NewUnit{\keV}{\kilo\eV}
\@NewUnit{\MeV}{\mega\eV}
\@NewUnit{\GeV}{\giga\eV}
\@NewUnit{\TeV}{\tera\eV}
\@NewUnit{\minveV}{\milli\inveV}
\@NewUnit{\kinveV}{\kilo\inveV}
\@NewUnit{\MinveV}{\mega\inveV}
\@NewUnit{\GinveV}{\giga\inveV}
\@NewUnit{\TinveV}{\tera\inveV}
\@NewUnit{\meVoverc}{\ensuremath{\milli\eVoverc}\xspace}
\@NewUnit{\keVoverc}{\ensuremath{\kilo\eVoverc}\xspace}
\@NewUnit{\MeVoverc}{\ensuremath{\mega\eVoverc}\xspace}
\@NewUnit{\GeVoverc}{\ensuremath{\giga\eVoverc}\xspace}
\@NewUnit{\TeVoverc}{\ensuremath{\tera\eVoverc}\xspace}
\@NewUnit{\meVovercsq}{\ensuremath{\milli\eVovercsq}\xspace}
\@NewUnit{\keVovercsq}{\ensuremath{\kilo\eVovercsq}\xspace}
\@NewUnit{\MeVovercsq}{\ensuremath{\mega\eVovercsq}\xspace}
\@NewUnit{\GeVovercsq}{\ensuremath{\giga\eVovercsq}\xspace}
\@NewUnit{\TeVovercsq}{\ensuremath{\tera\eVovercsq}\xspace}
\fi";
