//! A raw class or package that carries authblk's code (copernicus, esapub, icrc, xru2005, jkas, iet's `authblk-TI.sty`)
//! is served by our authblk binding (OXIDIZED_DESIGN_DIVERGENCES #1584), as a shipped `authblk.sty` is (#731).
use latexml_core::{common::local_assignments::local_state_unlocked_guard, state::mark_unloaded};

use super::*;
use crate::base_utilities::note_binding_load;

/// Whether the raw file's `\affil` and `\author` are authblk's, by what they write: `\AB@affillist` (authblk.sty:162)
/// and `\AB@authlist` (:139). A class whose papers call another setter defines no such `\affil` (crm-article.cls's
/// `\affiliation`, 1906.10107).
fn carries_authblk() -> bool {
  file_body(&T_CS!("\\affil")).is_some_and(|body| {
    written_stores(body.unlist_ref(), None)
      .iter()
      .any(|(store, _)| *store == T_CS!("\\AB@affillist"))
  }) && class_author_stores().contains(&T_CS!("\\AB@authlist"))
}

/// What the copy's `\author` (`\lx@dropped@author`) does that authblk's does not.
#[derive(Default)]
struct AuthorEdits {
  /// The arguments past `[key]{name}`, each with whether the copy links it to `orcid.org` (jkas.cls:269
  /// `\renewcommand\author[3][]`, whose `\orcid{#3}{#2}` does; 2504.09801, 2602.08037).
  extra:      Vec<bool>,
  /// An author without a key prints no number: the copy reads no `\AB@thenote` (authblk.sty:117; 1112.1509).
  unnumbered: bool,
}

fn author_edits() -> AuthorEdits {
  let Some(Stored::Expandable(author)) = lookup_meaning(&T_CS!("\\lx@dropped@author")) else {
    return AuthorEdits::default();
  };
  let (Some(params), Some(ExpansionBody::Tokens(body))) =
    (author.get_parameters(), author.get_expansion())
  else {
    return AuthorEdits::default();
  };
  let body = body.unlist_ref();
  let params = params.get_parameters();
  let extra = match params {
    [key, name, extra @ ..] if key.optional && undelimited(name) => extra
      .iter()
      .take_while(|param| !param.optional && undelimited(param))
      .enumerate()
      .map(|(at, _)| linked_to_orcid(body, at + 3))
      .collect(),
    _ => return AuthorEdits::default(),
  };
  AuthorEdits {
    extra,
    unnumbered: !reads_of(body).contains(&T_CS!("\\AB@thenote")),
  }
}

/// Whether `body` gives argument `#<arg>` alone to a macro whose text names `orcid.org` or runs orcidlink's
/// `\orcidlink` (2606.12613's jkas.cls:263).
fn linked_to_orcid(body: &[Token], arg: usize) -> bool {
  let group = [T_BEGIN!(), T_ARG!(arg), T_END!()];
  let links = |macro_body: &Tokens| {
    let code = s!("{macro_body}");
    ["orcid.org", "\\orcidlink"]
      .iter()
      .any(|link| code.contains(link))
  };
  body
    .windows(4)
    .any(|w| w[1..] == group && file_body(&w[0]).as_ref().is_some_and(links))
}

/// After a raw file is read: the authblk binding takes over the copy's commands ([`carries_authblk`]). It is loaded
/// as code, not as a package, which some of these classes refuse (rrparticle.cls:172, 1211.1938), and counts as not
/// loaded, as in TeX. `\@author` is emptied first: the binding expands it, and copernicus.cls's holds an `\if…`.
pub(super) fn serve_authblk_copy() -> Result<()> {
  if !carries_authblk() {
    return Ok(());
  }
  let affil = T_CS!("\\affil");
  let Some(Stored::Expandable(copy)) = lookup_meaning(&affil) else {
    return Ok(());
  };
  let edits = author_edits();
  // (its other names: authblk-modified.sty's `\let\address\affil`, 2008.13280)
  let aliases = current_meanings_where(
    |stored| matches!(stored, Stored::Expandable(d) if Rc::ptr_eq(d, &copy)),
  );
  let_i(&T_CS!("\\@author"), &T_CS!("\\@empty"), Some(Scope::Global));
  with_origin(DefinitionOrigin::Binding, || {
    input_definitions("authblk", InputDefinitionOptions {
      extension: Some(Cow::Borrowed("sty")),
      notex: true,
      reloadable: true,
      ..InputDefinitionOptions::default()
    })
  })?;
  mark_unloaded("authblk.sty");
  for (alias, _) in aliases {
    let alias = with(alias, |name| T_CS!(name));
    if alias != affil {
      let_i(&alias, &affil, Some(Scope::Global));
    }
  }
  // (the copy's `\affil`, refused by the binding's lock, still runs for its side effects, OXIDIZED_DESIGN_DIVERGENCES
  // #959: rrparticle.cls:553 defines `\email` in it, 1502.06328)
  with_origin(DefinitionOrigin::File, || {
    let _locked = local_state_unlocked_guard(false);
    install_definition(Stored::Expandable(copy), Some(Scope::Global));
  });
  if edits.extra.is_empty() && !edits.unnumbered {
    return Ok(());
  }
  // (authblk's `\author` still, by whose conventions its block is read)
  note_binding_load("authblk", "sty", || {
    with_origin(DefinitionOrigin::Binding, || define_edited_author(&edits))
  })
}

/// authblk's `\author` with the copy's edits: the iD is the author's contact, any other argument past the name an
/// affiliation (as the kernel's `\lx@author@trailing`, OXIDIZED_DESIGN_DIVERGENCES #920), an empty one nothing.
fn define_edited_author(edits: &AuthorEdits) -> Result<()> {
  let (author, plain) = (T_CS!("\\author"), T_CS!("\\lx@authblk@author"));
  let_i(&plain, &author, Some(Scope::Global));
  // (the key of an author without one: a blank key is authblk's own way to print no number)
  let keyless = if edits.unnumbered { " " } else { "" };
  let mut body = s!("\\lx@authblk@keyed{{{keyless}}}{{#1}}{{#2}}");
  for (at, orcid) in edits.extra.iter().enumerate() {
    let add = if *orcid { "orcid" } else { "affiliation" };
    body.push_str(&s!("\\lx@authblk@add{{\\lx@add@{add}}}{{#{}}}", at + 3));
  }
  let body = mouth::tokenize_internal(TeXString::assembled(body));
  let params = convert_latex_args(edits.extra.len() as i64 + 2, Some(Tokens::new(Vec::new())))?;
  DefMacro!("\\lx@authblk@keyed{}{}{}", sub[(keyless, key, name)] {
    // (`Maxaffil` is 0 once a key is given, authblk.sty:118: before, the names stand over their affiliations)
    let key = if !key.is_empty() {
      Some(key)
    } else if !keyless.is_empty() && counter_value("Maxaffil")?.value_of() == 0 {
      Some(keyless)
    } else {
      None
    };
    Ok(Invocation!(T_CS!("\\lx@authblk@author"), vec![key, Some(name)]))
  }, scope => Some(Scope::Global));
  DefMacro!("\\lx@authblk@add{}{}", sub[(add, text)] {
    match add.unlist_ref().first() {
      Some(add) if !is_blank(&text) => Ok(Invocation!(*add, vec![None, Some(text)])),
      _ => Ok(Tokens!()),
    }
  }, scope => Some(Scope::Global));
  DefMacro!(author, params, body, scope => Some(Scope::Global), locked => true);
  Ok(())
}
