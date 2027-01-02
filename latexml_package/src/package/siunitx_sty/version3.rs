//! siunitx version 3: the TeX tree's `siunitx.sty` parses, rounds and prints; its parsed number and unit, token lists of
//! known shape, are written as our `XMDual`s beside its ink. The hooks are read against siunitx 3.6.8 ([`READ_AGAINST`]), whose
//! siunitx.sty lines they name; `release_3_4` and `release_3_3` give an older one its names.
use std::sync::LazyLock;

use latexml_core::binding::own_file::tree_text;
use rustc_hash::FxHashSet;

use super::{
  number_font,
  version2::{
    SIX_LOAD_COMPAT1, add_si_column, define_unparsed_cell, no_cell_formula, read_si_cell,
  },
};
use crate::{
  prelude::*,
  shipped_class::{shipped_copy_text, shipped_file_text, stand_in_request},
};

mod angles;
mod complex;
mod compounds;
mod duals;
mod durations;
mod input;
mod numbers;
mod printing;
mod quantities;
mod release_3_3;
mod release_3_4;
mod tables;
mod units;

/// The hooks, in the order they are read.
const HOOKS: [&str; 10] = [
  duals::DUALS,
  numbers::NUMBERS,
  units::UNITS,
  quantities::QUANTITIES,
  compounds::COMPOUNDS,
  angles::ANGLES,
  complex::COMPLEX,
  printing::PRINTING,
  input::INPUT,
  input::UNIT_FORMS,
];

/// The siunitx release the hooks were last read against, function by function.
pub const READ_AGAINST: &str = "3.6.8";

/// What an older release has under another name: that name, today's, and the code that gives the release today's. It
/// is run where the first is defined and the second is not.
type Renamed = (&'static str, &'static str, &'static str);

/// The older releases' names, the oldest release first.
fn renamed() -> impl Iterator<Item = Renamed> {
  release_3_3::RELEASE_3_3
    .into_iter()
    .chain(release_3_4::RELEASE_3_4)
}

/// What only releases since 3.5.0 have: its own function, and the hooks over it.
const DURATIONS: (&str, &str) = (r"\siunitx_duration:nnn", durations::DURATIONS);

/// The functions the hooks reach by `\use:c`, whose names a key completes (`prefix-mode`): the part they share.
const NAMED_BY_A_KEY: [&str; 2] = [
  "__siunitx_quantity_parsed_",
  "__siunitx_complex_format_polar_",
];

/// What keeps the hooks off the TeX tree's siunitx: a name of its own that they use and it does not have, their
/// arity in it. A release before 3.3 (TeX Live 2022 and 2023) lacks some; a new one may.
pub fn missing_in_the_tree() -> Option<String> {
  match tree_text("siunitx.sty") {
    Some(text) => missing_in(&text),
    None => Some("there is no siunitx.sty".to_string()),
  }
}

fn missing_in(text: &str) -> Option<String> {
  let mut defined: FxHashSet<(&str, &str)> = own_names(text).collect();
  let has = |name: &str| own_names(name).all(|name| defined.contains(&name));
  let given: Vec<&str> = renamed()
    .filter(|(old, new, _)| has(old) && !has(new))
    .map(|(_, _, code)| code)
    .collect();
  let durations = has(DURATIONS.0);
  if let Some(name) = NAMED_BY_A_KEY.iter().find(|name| !text.contains(*name)) {
    return Some(s!("its siunitx.sty has no \\{name}<mode>:n"));
  }
  defined.extend(given.into_iter().flat_map(own_names));
  HOOKS
    .iter()
    .chain([&tables::TABLES])
    .chain(durations.then_some(&DURATIONS.1))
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

/// siunitx.sty asked for under another name, as the `SIunitx` of a paper's own copy (2012.10996, 1305.6480, 2603.08203):
/// the options given to that name are siunitx.sty's (latex.ltx:18833-18838). A version 2 copy reads them as the keys
/// of siunitx (`\ProcessKeysOptions{siunitx}`), a version 3 one as those of the name asked for (latex.ltx:19519): an Error.
fn take_the_requests_options() -> Result<()> {
  let request = do_expand(T_CS!("\\@currname"))?.to_string();
  if request == "siunitx" || file_loaded("siunitx.sty") {
    return Ok(());
  }
  if let Some(options) = lookup_value(&s!("opt@{request}.sty")) {
    assign_value("opt@siunitx.sty", options, Some(Scope::Global));
  }
  for list in ["opt", "@raw@opt"] {
    let_i(
      &T_CS!(s!("\\{list}@siunitx.sty")),
      &T_CS!(s!("\\{list}@{request}.sty")),
      Some(Scope::Global),
    );
  }
  let copy = [request.as_str(), "siunitx"]
    .into_iter()
    .find(|name| papers_own_copy(&s!("{name}.sty")).is_some())
    .and_then(|name| shipped_file_text(name, "sty"));
  // (siunitx 3.3 in the tree may name its keys as version 2 does)
  let by_the_name = |text: String| text.contains("\\ProcessKeyOptions");
  if copy.is_some_and(|copy| !by_the_name(copy))
    && tree_text("siunitx.sty").is_some_and(by_the_name)
  {
    raw_tex(KEYS_OF_SIUNITX)?;
  }
  Ok(())
}

/// Was siunitx asked for as a copy of its version 2 under a name of its own? Every other file that declares siunitx is read
/// as TeX reads it, with what the paper put in it: a version 3 copy, or a small file of its own that names siunitx by mistake.
/// The mark is version 2's number reader, in no version 3 (siunitx-v2.sty; 2.5c, 1308.6282; 2.8b, 2012.10996).
fn is_a_renamed_version_2_copy() -> Result<bool> {
  Ok(
    stand_in_request()? != "siunitx"
      && shipped_copy_text("sty")?.is_some_and(|text| text.contains("siunitx_number_in_parse")),
  )
}

/// siunitx.sty:9115 `\ProcessKeyOptions`, for the next call alone, reads the keys of siunitx.
const KEYS_OF_SIUNITX: &str = r#"\ExplSyntaxOn
\cs_new_eq:NN \lxs_process_key_options: \ProcessKeyOptions
\cs_gset_protected:Npn \ProcessKeyOptions
  { \cs_gset_eq:NN \ProcessKeyOptions \lxs_process_key_options: \ProcessKeyOptions [ siunitx ] }
\ExplSyntaxOff"#;

LoadDefinitions!({
  raw_tex(input::OPTIONS)?;
  // The tree's file, not an old copy the paper ships (1308.6282), under its own name or another (2502.02724's
  // siunitx-v2.sty, 2303.06742, 2211.05927), whose version 2 code the hooks do not fit.
  if is_a_renamed_version_2_copy()? {
    leave_renamed_copy_unread();
  }
  let file = if papers_own_copy("siunitx.sty").is_some() {
    raw_tex(input::NAME)?;
    "siunitx/siunitx"
  } else {
    "siunitx"
  };
  take_the_requests_options()?;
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
  DefMath!("\\lx@six@angstrom", None, "\u{00C5}", role => "UNKNOWN", name => "", meaning => "angstrom", reversion => "\u{00C5}");
  DefMath!("\\lx@six@arcmin", None, "\u{2032}", role => "UNKNOWN", name => "", meaning => "arcminute", reversion => "\u{2032}");
  DefMath!("\\lx@six@arcsec", None, "\u{2033}", role => "UNKNOWN", name => "", meaning => "arcsecond", reversion => "\u{2033}");
  // Between an exponent marker and its exponent (Perl siunitx.sty.ltxml:595).
  DefMath!("\\lx@six@InvisiblePower", None, "\u{2062}", reversion => "", name => "", meaning => "power", role => "MULOP");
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
  // `\__siunitx_unit_literal_power:nn` (siunitx.sty:6801 `#2^{#1}`) where no unit follows the power (`\kilo\joule/\meter\cubic`,
  // 1404.6546): the power of what stands before it, as version 2 prints kJ/m³; siunitx takes the closing brace for #2.
  DefMacro!("\\lx@six@literal@power{}", sub[(power)] {
    let operand = match peek_token()? {
      Some(next) => match next.get_catcode() {
        Catcode::END | Catcode::SPACE | Catcode::SUPER | Catcode::SUB | Catcode::ACTIVE => None,
        Catcode::OTHER if next.with_str(|c| c == "/" || c == ".") => None,
        _ => Some(read_arg(ExpansionLevel::Off)?),
      },
      None => None,
    };
    let mut out = match operand {
      Some(operand) => operand.unlist(),
      None => {
        Info!("siunitx", "lx-version-2-unit", "A power with no unit after it in a literal unit is read as siunitx version 2 read it.");
        Vec::new()
      },
    };
    out.extend([T_SUPER!(), T_BEGIN!()]);
    out.extend(power.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // How many arguments a script's control word takes (`M_\mathrm{eq}{\rm pc}`: one group is the subscript's).
  DefMacro!("\\lx@six@arguments@of Token", sub[(name)] {
    let count = lookup_definition(&name)?
      .and_then(|defn| defn.get_parameters().map(Parameters::get_num_args))
      .unwrap_or(0);
    Ok(Tokens::new(count.to_string().chars().map(|c| T_OTHER!(c.to_string())).collect()))
  });
  for (old, new, code) in renamed() {
    if has_meaning(&T_CS!(old)) && !has_meaning(&T_CS!(new)) {
      raw_tex(code)?;
    }
  }
  for hook in HOOKS {
    raw_tex(hook)?;
  }
  if has_meaning(&T_CS!(DURATIONS.0)) {
    raw_tex(DURATIONS.1)?;
  }

  // Inside a unit each unit command is its reading (siunitx.sty:6434, `\l_siunitx_unit_symbolic_seq`), those of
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

  // An S cell is read by Perl's reader (`read_si_cell`), its number set by siunitx; with `parse-numbers` off it is not
  // read (`\siunitx_cell_begin:w`).
  define_unparsed_cell()?;
  DefPrimitive!("\\lx@si@column@prefix", {});
  DefMacro!("\\lx@si@column@prep []", sub[args] {
    no_cell_formula();
    let keys = args.into_iter().next().and_then(ArgWrap::owned_tokens);
    Ok(with_argument("\\lx@six@column@keys", keys.unwrap_or_default()))
  });
  DefMacro!("\\lx@SI@column@parse", sub[_args] {
    Ok(if x_equals(&T_CS!("\\l_siunitx_number_parse_bool"), &T_CS!("\\c_true_bool")) {
      with_argument("\\lx@six@number@cell", read_si_cell()?)
    } else {
      Tokens!(T_CS!("\\lx@si@unparsed@cell"))
    })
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
  // The names version 2 left free, for a paper that defines them after the package (1503.08326, 1405.6467); those it
  // defined before are its own already (`input::INPUT`).
  let made: Vec<String> = NEW_NAMES
    .iter()
    .filter(|name| !has_meaning(&T_CS!(s!("\\lxs_document_{name}:"))))
    .map(|name| s!("\\{name}"))
    .collect();
  mark_later_names(&made.iter().map(String::as_str).collect::<Vec<_>>());
});

/// The commands siunitx 3 has and siunitx 2 left free (siunitx.sty:9163-9700; `\duration` since 3.5): `input::OPTIONS` has
/// the same list.
pub(super) const NEW_NAMES: [&str; 9] = [
  "qty",
  "unit",
  "qtylist",
  "qtyproduct",
  "qtyrange",
  "numproduct",
  "complexnum",
  "complexqty",
  "duration",
];

/// siunitx's commands that begin with `\mode_leave_vertical:` (siunitx.sty:9692-10262).
const USER_COMMANDS: [&str; 16] = [
  "qty",
  "duration",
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
    // (siunitx.sty:6304, 6332: a reading tells the parser its own name)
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
    let Some(text) = tree_text("siunitx.sty").filter(|text| missing_in(text).is_none()) else {
      util::test_skip::skip_this("no siunitx.sty from 3.3 on");
      return;
    };
    let used = "\\__siunitx_number_output_exponent_auxiv:nnn";
    assert_eq!(
      missing_in(&text.replace(used, "\\__siunitx_number_output_exponent_new:nnn")),
      Some(s!("its siunitx.sty has no {used}"))
    );
  }
}
