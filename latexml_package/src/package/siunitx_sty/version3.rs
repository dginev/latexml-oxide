//! siunitx version 3: the TeX tree's `siunitx.sty` parses, rounds and prints; its parsed number and unit, token lists of
//! known shape, are written as our `XMDual`s beside its ink. Each hook names its siunitx.sty line (TeX Live 2025, 3.4.14).
use std::sync::LazyLock;

use latexml_core::binding::own_file::tree_text;
use rustc_hash::FxHashSet;

use super::{
  number_font,
  version2::{SIX_LOAD_COMPAT1, add_si_column, read_si_cell},
};
use crate::prelude::*;

mod angles;
mod complex;
mod compounds;
mod duals;
mod input;
mod numbers;
mod printing;
mod quantities;
mod release_3_3;
mod tables;
mod units;

/// The hooks, in the order they are read.
const HOOKS: [&str; 9] = [
  duals::DUALS,
  numbers::NUMBERS,
  units::UNITS,
  quantities::QUANTITIES,
  compounds::COMPOUNDS,
  angles::ANGLES,
  complex::COMPLEX,
  printing::PRINTING,
  input::INPUT,
];

/// What keeps the hooks off the TeX tree's siunitx: a name of its own that they use and it does not define, their
/// arity in it. A release before 3.3 (TeX Live 2022 and 2023) lacks some.
pub(super) fn missing_in_the_tree() -> Option<String> {
  match tree_text("siunitx.sty") {
    Some(text) => missing_in(&text),
    None => Some("there is no siunitx.sty".to_string()),
  }
}

fn missing_in(text: &str) -> Option<String> {
  let defined: FxHashSet<(&str, &str)> = own_names(text)
    .chain(own_names(release_3_3::RELEASE_3_3))
    .collect();
  HOOKS
    .iter()
    .chain([&tables::TABLES])
    .flat_map(|hook| own_names(hook))
    .find(|name| !defined.contains(name))
    .map(|(stem, signature)| {
      let variable = stem.starts_with(['l', 'c', 'g']);
      let colon = if variable { "" } else { ":" };
      s!("its siunitx.sty has no \\{stem}{colon}{signature}")
    })
}

/// The control words of siunitx in `text`, module name and signature apart; those of a conditional (`\foo:nTF`,
/// `\foo_p:n`) as its definition names it (`\foo:n`).
fn own_names(text: &str) -> impl Iterator<Item = (&str, &str)> {
  text.split('\\').skip(1).filter_map(|rest| {
    let letters = |c: char| !(c.is_ascii_alphabetic() || c == '_' || c == '@');
    let (stem, rest) = rest.split_at(rest.find(letters).unwrap_or(rest.len()));
    let bare = stem
      .trim_start_matches(['l', 'c', 'g'])
      .trim_start_matches('_');
    if !bare.starts_with("siunitx_") {
      return None;
    }
    let signature = rest.strip_prefix(':').map_or("", |signature| {
      &signature[..signature.find(letters).unwrap_or(signature.len())]
    });
    Some((
      stem.strip_suffix("_p").unwrap_or(stem),
      signature.trim_end_matches(['T', 'F']),
    ))
  })
}

LoadDefinitions!({
  raw_tex(input::OPTIONS)?;
  // The tree's file, not an old copy the paper ships (1308.6282), under its own name.
  let file = if papers_own_copy("siunitx.sty").is_some() {
    raw_tex(input::NAME)?;
    "siunitx/siunitx"
  } else {
    "siunitx"
  };
  InputDefinitions!(file, noltxml => true, extension => Some(Cow::Borrowed("sty")));
  RawTeX!(r"\ExplSyntaxOff");

  // Perl siunitx.sty.ltxml L1009: a unit is one identifier, its name the meaning, its ink siunitx's.
  DefConstructor!("\\lx@unit{}{}",
    "<ltx:XMWrap role='ID' meaning='#1' class='ltx_unit'>#2</ltx:XMWrap>",
    require_math => true, reversion => "#2");
  DefMath!("\\lx@six@micro", None, "\u{00B5}", role => "UNKNOWN", name => "micro", reversion => "\u{00B5}");
  DefMath!("\\lx@six@celsius", None, "\u{00B0}C", role => "UNKNOWN", name => "", meaning => "celsius", reversion => "\u{00B0}C");
  DefMath!("\\lx@six@percent", None, "%", role => "UNKNOWN", name => "", meaning => "percent", reversion => "\\%");
  DefMath!("\\lx@six@degree", None, "\u{00B0}", role => "UNKNOWN", name => "", meaning => "degree", reversion => "\u{00B0}");
  DefMath!("\\lx@six@arcmin", None, "\u{2032}", role => "UNKNOWN", name => "", meaning => "arcminute", reversion => "\u{2032}");
  DefMath!("\\lx@six@arcsec", None, "\u{2033}", role => "UNKNOWN", name => "", meaning => "arcsecond", reversion => "\u{2033}");
  number_font::define()?;
  // How a unit's declaration goes on: as it stands; the earlier reading (a unit of version 1's names is declared where it
  // is used); the document's own command (`\DeclareSIUnit\Msun{\Msun}`); an Error where it prints.
  DefMacro!("\\lx@six@declared@by Token {}", sub[(unit, text)] {
    let way = if !leads_to(&text, &unit, &mut FxHashSet::default())? {
      "\\use_i:nnnn"
    } else if has_meaning(&reading_of(&unit)) || unit.with_str(|name| OLD_UNITS.contains(&name)) {
      "\\use_ii:nnnn"
    } else if has_meaning(&unit) {
      "\\use_iii:nnnn"
    } else {
      "\\use_iv:nnnn"
    };
    Ok(Tokens!(T_CS!(way)))
  });
  raw_tex(release_3_3::RELEASE_3_3)?;
  for hook in HOOKS {
    raw_tex(hook)?;
  }

  // Inside a unit each unit command is its reading (siunitx.sty:6771, `\l_siunitx_unit_symbolic_seq`), those of
  // siunitx-version-1.cfg too where the unit names one (`\micron`, `\arcsec`: 2412.06573, 2302.00450).
  DefPrimitive!("\\lx@six@activate@units{}", sub[(unit)] {
    if names_an_old_unit(&unit, 8)? {
      declare_old_units()?;
    }
    if let Some(units) = lookup_definition(&T_CS!("\\l_siunitx_unit_symbolic_seq"))?
      && let Some(ExpansionBody::Tokens(body)) = units.get_expansion()
    {
      for unit in body.unlist_ref().iter().filter(|token| token.get_catcode() == Catcode::CS) {
        let reading = reading_of(unit);
        if has_meaning(&reading) {
          let_i(unit, &reading, None);
        }
      }
    }
  });
  if x_equals(&T_CS!("\\l_lxs_version_i_bool"), &T_CS!("\\c_true_bool")) {
    declare_old_units()?;
  }

  // An S cell is read by Perl's reader (`read_si_cell`), its number set by siunitx.
  DefPrimitive!("\\lx@si@column@end", {});
  DefPrimitive!("\\lx@si@column@prefix", {});
  DefMacro!("\\lx@si@column@prep []", "\\lx@six@column@keys{#1}");
  DefMacro!("\\lx@SI@column@parse", sub[_args] {
    Ok(with_argument("\\lx@six@number@cell", read_si_cell()?))
  });
  DefMacro!("\\lx@six@read@unit@cell", sub[_args] {
    Ok(with_argument("\\lx@six@unit@cell", read_si_cell()?))
  });
  DefMacro!("\\lx@six@number@column Optional", sub[args] {
    add_si_column(args.first().cloned().and_then(ArgWrap::owned_tokens), "\\lx@SI@column@parse");
  });
  DefMacro!("\\lx@six@unit@column Optional", sub[args] {
    add_si_column(args.first().cloned().and_then(ArgWrap::owned_tokens), "\\lx@si@column@parse");
  });
  raw_tex(tables::TABLES)?;
  // Its formulas start a paragraph themselves; a `\leavevmode` before them is an indented paragraph in a `p` cell.
  for command in USER_COMMANDS {
    let code = T_CS!(s!("\\{command} code"));
    if let Some(defn) = lookup_definition(&code)?
      && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
    {
      let leave = T_CS!("\\mode_leave_vertical:");
      let body: Vec<Token> = body
        .unlist_ref()
        .iter()
        .filter(|t| **t != leave)
        .copied()
        .collect();
      let options = ExpandableOptions {
        protected: true,
        long: true,
        nopack_parameters: true,
        ..Default::default()
      };
      def_macro(
        code,
        defn.get_parameters().cloned(),
        Tokens::new(body),
        Some(options),
      )?;
    }
  }
  // A repeated load's options are read too (latex.ltx:18752-18762; 2407.06981).
  AssignValue!("siunitx.sty_keyval_setter" => "\\sisetup", Scope::Global);
  // (`\ExplSyntaxOff` leaves `~` a space here, version2.rs)
  assign_catcode('~', Catcode::ACTIVE, Some(Scope::Global));
});

/// siunitx's commands that begin with `\mode_leave_vertical:` (siunitx.sty:9165-9562).
const USER_COMMANDS: [&str; 15] = [
  "qty",
  "ang",
  "unit",
  "qtylist",
  "numlist",
  "qtyproduct",
  "numproduct",
  "qtyrange",
  "numrange",
  "complexnum",
  "complexqty",
  "tablenum",
  "si",
  "SIlist",
  "SIrange",
];

/// The one abbreviation version 3 dropped (siunitx-abbreviations.cfg:58).
const AMU: &str = r"\DeclareSIUnit \amu { \atomicmassunit }";

fn declare_old_units() -> Result<()> {
  raw_tex(&s!("\\ExplSyntaxOn{SIX_LOAD_COMPAT1}{AMU}\\ExplSyntaxOff"))
}

/// The unit names version 3 dropped.
static OLD_UNITS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
  SIX_LOAD_COMPAT1
    .lines()
    .chain([AMU])
    .filter_map(|line| line.split_whitespace().nth(1))
    .collect()
});

/// The macro siunitx keeps a unit command's reading in.
fn reading_of(unit: &Token) -> Token {
  T_CS!(unit.with_str(|name| s!("\\__siunitx_unit_{name}:w")))
}

/// Whether `text` names `unit`, itself or through the readings of the units it names: siunitx would read it for ever.
fn leads_to(text: &Tokens, unit: &Token, seen: &mut FxHashSet<Token>) -> Result<bool> {
  let mut names = text.unlist_ref().iter();
  while let Some(token) = names.next() {
    if token.get_catcode() != Catcode::CS {
      continue;
    }
    // (siunitx.sty:6641, 6671: a reading tells the parser its own name)
    if token.with_str(|name| name.starts_with("\\__siunitx_unit_parse_")) {
      names.next();
    } else if token == unit {
      return Ok(true);
    } else if seen.insert(*token)
      && let Some(reading) = lookup_definition(&reading_of(token))?
      && let Some(ExpansionBody::Tokens(body)) = reading.get_expansion()
      && leads_to(body, unit, seen)?
    {
      return Ok(true);
    }
  }
  Ok(false)
}

/// Whether `unit`, or a unit declared by it, names a unit of siunitx-version-1.cfg that is not declared now.
fn names_an_old_unit(unit: &Tokens, depth: usize) -> Result<bool> {
  for token in unit
    .unlist_ref()
    .iter()
    .filter(|token| token.get_catcode() == Catcode::CS)
  {
    match lookup_definition(&reading_of(token))? {
      Some(reading) if depth > 0 => {
        if let Some(ExpansionBody::Tokens(body)) = reading.get_expansion()
          && names_an_old_unit(body, depth - 1)?
        {
          return Ok(true);
        }
      },
      Some(_) => {},
      // (`\csname amu\endcsname` spells a name not seen yet)
      None => {
        if token.with_str(|name| OLD_UNITS.contains(&name))
          || *token == T_CS!("\\csname") && !has_meaning(&reading_of(&T_CS!("\\amu")))
        {
          return Ok(true);
        }
      },
    }
  }
  Ok(false)
}

/// `command` before `argument`, braced.
fn with_argument(command: &str, argument: Tokens) -> Tokens {
  let mut out = vec![T_CS!(command), T_BEGIN!()];
  out.extend(argument.unlist());
  out.push(T_END!());
  Tokens::new(out)
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Red (SIURAWr0): only the functions the hooks replace were looked for; without this one, which they call, every
  /// exponent was an Error and lost.
  #[test]
  fn a_name_the_hooks_only_use_is_looked_for() {
    let Some(text) = tree_text("siunitx.sty") else {
      return;
    };
    if missing_in(&text).is_some() {
      return; // a release before 3.3
    }
    let used = "\\__siunitx_number_output_exponent_auxiv:nnn";
    assert_eq!(
      missing_in(&text.replace(used, "\\__siunitx_number_output_exponent_new:nnn")),
      Some(s!("its siunitx.sty has no {used}"))
    );
  }
}
