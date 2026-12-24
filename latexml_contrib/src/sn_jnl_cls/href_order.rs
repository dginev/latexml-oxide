//! sn-jnl's `\href` without the class's `pdflatex` option, in either order of its two arguments.

use latexml_package::prelude::*;

/// Set at the first `\href` whose arguments changed places, which one Info reports.
const SWAPPED: &str = "sn-jnl.cls:href_swapped";

/// sn-jnl.cls:1462-1467 makes `\href` breakurl's `\burlalt{shown}{link}`; most authors write hyperref's
/// `\href{link}{shown}`. The arguments change places only where the first is plainly no link and the second is one
/// (OXIDIZED_DESIGN_DIVERGENCES #654; 2112.15439, 2502.15856, 2203.09162, 2308.15559, 2401.05832, 2309.09353).
pub(super) fn define_href() -> Result<()> {
  Let!("\\lx@sn@hyper@href", "\\href");
  DefMacro!("\\href", sub[_args] {
    // (the first argument as hyperref reads an address, its catcodes neutral, but not yet expanded)
    read_until(&Tokens!(T_BEGIN!()))?;
    begin_semiverbatim(Some(&['%']));
    let first = read_balanced(ExpansionLevel::Off, false, false)?;
    end_semiverbatim()?;
    let second = read_required_arg(ExpansionLevel::Off, "{}")?;
    let swap = !may_be_target(&first.to_string()) && is_link(&second.to_string());
    if swap && !lookup_bool(SWAPPED) {
      assign_value(SWAPPED, true, Some(Scope::Global));
      Info!("expected", "\\href",
        "\\href{text}{link}, the class's order without its `pdflatex' option: the second argument is the link");
    }
    let (link, shown) = if swap { (second, as_text(first)) } else { (first, second) };
    let mut call = vec![T_CS!("\\lx@sn@hyper@href"), T_BEGIN!()];
    call.extend(link.unlist());
    call.extend([T_END!(), T_BEGIN!()]);
    call.extend(shown.unlist());
    call.push(T_END!());
    Ok(Tokens::new(call))
  }, protected => true);
  Ok(())
}

/// `address`, read with an address's catcodes, as text: `$` opens a formula again, and a special character outside one
/// prints itself, as the class's `\Hurl` prints it.
fn as_text(address: Tokens) -> Tokens {
  let mut in_formula = false;
  let text = address.unlist().into_iter().map(|t| {
    if matches!(
      t.get_catcode(),
      Catcode::CS | Catcode::BEGIN | Catcode::END | Catcode::LETTER
    ) {
      return t;
    }
    match t.with_str(|s| s.chars().next()) {
      Some('$') => {
        in_formula = !in_formula;
        T_MATH!()
      },
      Some('_') if in_formula => T_SUB!(),
      Some('^') if in_formula => T_SUPER!(),
      Some('^') => T_CS!("\\textasciicircum"),
      Some('~') => T_ACTIVE!('~'),
      Some(c @ ('_' | '&' | '#' | '%')) => T_CS!(s!("\\{c}")),
      _ => t,
    }
  });
  Tokens::new(text.collect())
}

/// `text` without the spaces and braces around it.
fn bare(text: &str) -> &str {
  let text = text.trim();
  match text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
    Some(inner) => bare(inner),
    None => text,
  }
}

/// An absolute address and nothing else.
fn is_link(text: &str) -> bool { starts_as_link(text) && !bare(text).contains(char::is_whitespace) }

/// An absolute address at the start: `scheme://…` or `mailto:…`.
fn starts_as_link(text: &str) -> bool {
  let text = bare(text);
  let scheme = |scheme: &str| {
    scheme.starts_with(|c: char| c.is_ascii_alphabetic())
      && scheme
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
  };
  text.split_once("://").is_some_and(|(before, after)| {
    scheme(before) && after.starts_with(|c: char| !c.is_whitespace())
  }) || starts_with_any(text, &["mailto:"])
}

/// What may be a link's target: an address, nothing, a command, an anchor, or a form only links have.
fn may_be_target(text: &str) -> bool {
  let bare = bare(text);
  starts_as_link(text)
    || bare.is_empty()
    || bare.starts_with(['\\', '#'])
    || starts_with_any(bare, &["run:", "file:", "tel:", "urn:", "www."])
}

fn starts_with_any(text: &str, prefixes: &[&str]) -> bool {
  prefixes.iter().any(|prefix| {
    text
      .get(..prefix.len())
      .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The pairs of the census: only a plain text before an absolute address changes places.
  #[test]
  fn only_plain_text_before_an_address_changes_places() {
    let swaps = |first: &str, second: &str| !may_be_target(first) && is_link(second);
    for (first, second) in [
      ("EFSGNS", "https://example.org/a_b.jsp?n=2&m=3"),
      ("DOI:10.1016/x", "https://doi.org/10.1016/x"),
      ("here.", " {https://figshare.com/articles/1}"),
      ("name", "mailto:name@host"),
    ] {
      assert!(swaps(first, second), "{first} | {second}");
    }
    for (first, second) in [
      ("https://a.b/c", "https://a.b/ c"),
      ("https://a.b", "text"),
      ("mailto:n@h", "https://a.b"),
      ("", "https://a.b"),
      ("#sec", "https://a.b"),
      ("www.a.b", "https://a.b"),
      ("\\textbf{here}", "https://a.b"),
      ("name@host", "\\nolinkurl{name@host}"),
      ("10.1038/x", "doi: 10.1038/x"),
      ("here", "Goku"),
      ("here", "see https://a.b"),
      ("here", "https:// a.b"),
      (
        "arXiv:2101.1",
        "https://arxiv.org/abs/2101.1 (accessed 2 May)",
      ),
      ("https://a.b/ c", "https://a.b/c"),
    ] {
      assert!(!swaps(first, second), "{first} | {second}");
    }
  }
}
