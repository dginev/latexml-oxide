use core::slice::Iter;
use std::{borrow::Cow, fmt};

use libxml::tree::Node;
use rustc_hash::FxHashMap as HashMap;

use super::keyval::{has_keyval, keyval_get, keyval_qname};
use crate::{
  BoxOps, Digested, NO_PROPERTIES,
  binding::def::dialect::def_macro,
  common::{
    arena::{self, SymHashMap},
    error::{emit_warn, *},
    font::Font,
    object::Object,
    store::Stored,
  },
  definition::{
    ExpansionBody, argument::ArgWrap, expandable::ExpandableOptions, register::RegisterType,
  },
  document::Document,
  gullet::{self, ExpansionLevel},
  parameter::read_braced_value,
  state::{self, Scope},
  token::{Catcode, Token},
  tokens::Tokens,
};

#[derive(Debug, Clone)]
struct KVData {
  key:            String,
  value:          Option<ArgWrap>,
  use_default:    bool,
  primary_keyset: String,
  keysets:        Vec<String>,
  digested_value: Option<Digested>,
}

thread_local! {
  /// The (prefix, key, keysets) of each unknown key reported in this conversion, each reported once.
  static SEEN_MISSING: std::cell::RefCell<rustc_hash::FxHashSet<(String, String, String)>> =
    std::cell::RefCell::default();
}

/// A key list whose input ran out before `until`: at the end of an `\input` file read as a macro's argument it is TeX's
/// runaway, reported once by the call it abandons (tex.web §338, §392; OD #304); elsewhere Perl's Error (KeyVals.pm:226).
fn fell_off_end(until: Token, startloc: &crate::common::locator::Locator) -> Result<()> {
  if !gullet::argument_runaway() && !gullet::argument_ran_off_a_file()? {
    let message = s!(
      "Fell off end expecting {} while reading KeyVal key",
      until.stringify()
    );
    Error!("expected", until, message, s!("key started at {startloc}"));
  }
  Ok(())
}

/// Forget the unknown keys reported: a conversion reports its own (`initialize_report`, as Perl's `$$state{status} = {}`
/// per conversion, LaTeXML.pm:232), not only those a persistent worker's earlier paper did not (ST3).
pub fn reset_unknown_keys_reported() { SEEN_MISSING.with_borrow_mut(|seen| seen.clear()); }

#[allow(dead_code)] // TODO: remove when KeyVals is fully implemented
#[derive(Debug, Clone)]
pub struct KeyVals {
  // which KeyVals are we parsing and how do we behave?
  prefix:               String,
  /// `keysets should be a list of keysets to find keys inside of.
  /// It defaults to ["_anonymous_"] if empty.
  keysets:              Vec<String>,
  skip:                 Vec<String>,
  set_all:              bool,
  set_internals:        bool,
  /// Read by `\setkeys`: the values are for the keys' own codes.
  by_setkeys:           bool,
  /// The reader keeps all after a key's first `=`, as `\kvsetkeys` does (kvsetkeys.sty:335); `\setkeys` ends the value
  /// at a second one.
  whole_values:         bool,
  skip_missing:         SkipMissing,
  was_digested:         bool,
  hook_missing:         Option<Token>,
  // all the internal representations
  tuples:               Vec<KVData>,
  cached_pairs:         Vec<(String, ArgWrap)>,
  cached_hash:          HashMap<String, Vec<ArgWrap>>,
  cached_hash_digested: HashMap<String, Vec<Digested>>,
  /// The tokens each typed length value states (`width=0.48\textwidth`), in the order given, kept under
  /// `parameter::KEEP_STATED_LENGTHS` ([`Self::stated_entry`]).
  stated:               Vec<(String, Tokens)>,
}

impl Default for KeyVals {
  fn default() -> Self {
    KeyVals {
      prefix:               "KV".to_string(),
      keysets:              vec!["_anonymous_".to_string()],
      skip:                 Vec::new(),
      set_all:              false,
      set_internals:        false,
      by_setkeys:           false,
      whole_values:         false,
      skip_missing:         SkipMissing::None,
      was_digested:         false,
      hook_missing:         None,
      tuples:               Vec::new(),
      cached_pairs:         Vec::new(),
      cached_hash:          HashMap::default(),
      cached_hash_digested: HashMap::default(),
      stated:               Vec::new(),
    }
  }
}

impl PartialEq for KeyVals {
  fn eq(&self, _other: &KeyVals) -> bool {
    false // TODO ?
  }
}

impl fmt::Display for KeyVals {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let mut first = true;
    for (key, value) in &self.cached_pairs {
      if !first {
        // Perl uses comma without space for KeyVals serialization
        write!(f, ",")?;
      }
      write!(f, "{}={}", key, value)?;
      first = false;
    }
    Ok(())
  }
}

impl Object for KeyVals {
  fn stringify(&self) -> String { self.to_string() }

  fn be_digested(mut self) -> Result<Digested> {
    if self.was_digested {
      Info!(
        "ignore",
        "keyvals",
        "Skipping digestion of \\setkeys as requested (did you digest a KeyVals twice?) "
      );
    } else {
      crate::stomach::digest(self.set_keys_expansion())?;
    }

    // iterate over the tuples, digesting the values
    for tuple in self.tuples.iter_mut() {
      let KVData {
        key,
        value,
        primary_keyset,
        digested_value,
        ..
      } = tuple;
      if digested_value.is_none() {
        // avoid accidental repeats?
        let keytype_opt = keyval_get(&keyval_qname(&self.prefix, primary_keyset, key), "type");
        let v = if let Some(Stored::Parameter(keytype)) = keytype_opt {
          match value.take() {
            Some(v) => keytype.digest(v, None)?,
            _ => None,
          }
        } else {
          match value.take() {
            Some(v) => Some(v.be_digested()?),
            _ => None,
          }
        };
        tuple.digested_value = v;
      }
    }
    // TODO: DG: KeyVals digestion feels very iffy while porting it over to Rust.
    // had to add an explicit "rebuild" to cache the digested values in the new
    // "cached_hash_digested" It feels like the entire object should be reorganized to leverage
    // a little more of the well-typed capabilities we have here.
    self.rebuild(None);
    self.was_digested = true;
    Ok(self.into())
  }
}

impl BoxOps for KeyVals {
  fn with_properties<R, FnR>(&self, caller: FnR) -> R
  where FnR: FnOnce(&SymHashMap<Stored>) -> R {
    caller(NO_PROPERTIES)
  }
  fn get_string(&self) -> Result<Cow<'_, str>> { Ok(Cow::Owned(self.to_string())) }
  fn set_property<T: Into<Stored>>(&mut self, _key: &str, _value: T) {
    emit_warn(
      "internal",
      "keyvals",
      "set_property on KeyVals not supported",
    );
  }
  fn be_absorbed(&self, _document: &mut Document) -> Result<Vec<Node>> { Ok(Vec::new()) } // TODO
  fn get_font(&self) -> Result<Option<std::rc::Rc<Font>>> { Ok(None) } // TODO
  fn compute_size(
    &self,
    _options: SymHashMap<Stored>,
  ) -> Result<(
    crate::common::dimension::Dimension,
    crate::common::dimension::Dimension,
    crate::common::dimension::Dimension,
  )> {
    use crate::common::dimension::Dimension;
    Ok((
      Dimension::default(),
      Dimension::default(),
      Dimension::default(),
    ))
  }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub enum SkipMissing {
  #[default]
  /// throw errors
  None,
  /// silently ignore all missing keys
  All,
  /// store all missing keys under the provided token
  Store(Token),
}

#[derive(Default)]
pub struct KeyvalsConfig {
  pub prefix:        Option<String>,
  pub keysets:       Vec<String>,
  pub set_all:       bool,
  pub set_internals: bool,
  pub by_setkeys:    bool,
  pub whole_values:  bool,
  pub skip:          Vec<String>,
  pub skip_missing:  SkipMissing,
  pub hook_missing:  Option<Token>,
}

impl KeyVals {
  ///======================================================================
  /// The KeyVals constructor
  ///======================================================================
  /// This defines the KeyVals data object that can appear in the datastream
  /// along with tokens, boxes, etc.
  /// Thus it has to be digestible, however we may not want to digest it more
  /// than once.
  ///**********************************************************************
  pub fn new(options: KeyvalsConfig) -> Self {
    // parse all the arguments
    let KeyvalsConfig {
      prefix,
      mut keysets,
      set_all,
      set_internals,
      by_setkeys,
      whole_values,
      skip,
      skip_missing,
      hook_missing,
    } = options;
    let prefix = prefix.unwrap_or_else(|| String::from("KV"));
    // The EMPTY family is a family (xkeyval.tex:83-88): pst-xkey.tex:53-57
    // accumulates `\pst@famlist` as ",pstricks", so every `\psset` searches
    // "" (pstricks.tex:808-810 `precode`/`postcode`/`exchange`, pst-node.tex's
    // `Xnodesep` family) before "pstricks". Perl KeyVals.pm:52 drops the empty
    // entries (its `keyval_qname` doubled the `@` and collided with pstricks'
    // delimited `\psset@@…` helpers; `keyval_qname` now uses xkeyval's header
    // rule instead) — KNOWN_PERL_ERRORS #212, DIVERGENCES #219. Only an
    // ABSENT list falls back to `_anonymous_`.
    if keysets.is_empty() {
      keysets = vec![String::from("_anonymous_")];
    }
    KeyVals {
      prefix,
      keysets,
      skip,
      set_all,
      set_internals,
      by_setkeys,
      whole_values,
      skip_missing,
      hook_missing,
      ..KeyVals::default()
    }
  }

  //======================================================================
  // Resolution to KeySets
  //======================================================================

  /// Return a list of the keysets in which this key is defined
  fn resolve_keyval_for(&self, key: &str) -> Vec<String> {
    let prefix = &self.prefix;
    let allkeysets = &self.keysets;
    let keysets: Vec<_> = self
      .keysets
      .iter()
      .filter(|kset| has_keyval(prefix, kset, key))
      .collect();
    // throw an error (not really), unless we record the missing macros
    // Since we're not as obsessive about declaring ALL keys, we'll soften the blow
    if keysets.is_empty() {
      if self.skip_missing == SkipMissing::None {
        // Rate-limit: only emit Info the first time this (prefix, key,
        // keysets) tuple fires. A large `tabular` with 700 rows can
        // otherwise produce 700 identical "Encountered unknown KeyVals
        // key 'vattach'" messages (arxiv 1709.05096), each allocating
        // a formatted String + going through the log backend. Perl's
        // Info() has an equivalent deduper in Error.pm via
        // maxWarnings limits; our rate-limit is per (prefix,key,keysets)
        // and unbounded in count, so the first occurrence is always
        // visible but repeats are silently dropped.
        let all_joined = allkeysets.join(",");
        // (a speculative digestion's diagnostics go with it: what it sees is not seen, or the document's own Warning goes unsaid)
        let is_new = SEEN_MISSING.with(|cell| {
          let seen = (prefix.clone(), key.to_string(), all_joined.clone());
          if gullet::in_speculative_digestion() {
            !cell.borrow().contains(&seen)
          } else {
            cell.borrow_mut().insert(seen)
          }
        });
        if is_new && !(prefix == "KV" && unknown_keyval_keys_ignored()) {
          // Intentional divergence from Perl (KeyVals.pm L97 uses Info).
          // An unknown KeyVal key in `\setkeys` (non-starred) is the
          // package binding admitting it doesn't recognise an option
          // the user actually requested — the key's effect (formatting,
          // rendering options) is silently dropped. For siunitx
          // specifically this cascades into broken `\SI{}` expansion,
          // which leaves bare control sequences in math and produces
          // duplicated xml:id (witness: 1410.8171). Promoted to Warn
          // so each unique missing key surfaces as a status_code=1
          // (`[warn]` in the canvas), and a binding gap can't ship
          // green.
          //
          // EXCEPT for the 'Frontmatter' keyset (PR #2767): its design
          // passes undeclared keys by construction (the engine's own
          // \lx@add@date uses `name={...}`; class bindings pass through
          // arbitrary attributes). Perl Infos there; mirror that level
          // so frontmatter-bearing papers don't all turn status_code=1.
          if all_joined == "Frontmatter" {
            Info!(
              "undefined",
              "Encountered unknown KeyVals key",
              s!("'{key}' with prefix '{prefix}' not defined in '{all_joined}'")
            );
          } else {
            Warn!(
              "undefined",
              "Encountered unknown KeyVals key",
              s!(
                "'{key}' with prefix '{prefix}' not defined in '{all_joined}', were you perhaps using \\setkeys instead of \\setkeys*?"
              )
            );
          }
        }
      }
      return Vec::new();
    }
    // return either the first or all of the KeyVal objects
    // TODO: SymStr would avoid the allocation.
    if self.set_all {
      keysets.into_iter().cloned().collect()
    } else {
      vec![keysets[0].clone()]
    }
  }

  fn can_resolve_keyval_for(&self, key: &str) -> bool {
    // iterate over the keysets
    self
      .keysets
      .iter()
      .any(|keyset| has_keyval(&self.prefix, keyset, key))
  }

  /// Return the 1st of the keysets, or the 1st one of the KeyVals itself
  fn get_primary_keyval<'a>(&'a self, keysets: &'a [String]) -> &'a str {
    match keysets.first() {
      None => self.keysets[0].as_str(),
      Some(kset) => kset.as_str(),
    }
  }

  fn read_keyword_from(&self, close: Token) -> Result<(Tokens, Option<Token>)> {
    // set of tokens we will expand
    let mut tokens = Vec::new();
    let delim = &[close, T_OTHER!(","), T_OTHER!("=")];
    // skip leading spaces
    gullet::skip_spaces()?;

    let mut last_token = None;
    // Real keyval reads each comma item as a delimited macro argument
    // (keyval.sty `\KV@do#1,`, tex.web §392): the KEY is taken UNEXPANDED and
    // a `{…}` inside it is opaque. Perl's readKeyWordFrom (KeyVals.pm:273-286)
    // and this port expanded while scanning and ended the key at the first
    // `}`/`,`/`=` — so an enumitem shortlabel macro, verifica.cls:245-252
    // `\setlist[test]{\@risp,leftmargin=*}` with `\@risp` = `\fbox{…}`,
    // was unfolded into its box code, cut at an inner `}`, and the tail of
    // the option list plus the real closing `}` landed in the stream:
    // "Attempt to close a group that switched to mode horizontal" ×3 per
    // document (verifica example1-5). enumitem's shortlabel path receives
    // the key `\@risp` itself, as real enumitem does. Guard:
    // `perfect_kernel_batch54::keyval_key_is_brace_aware`.
    let mut depth: usize = 0;
    while let Some(token) = gullet::read_token()? {
      // skip to the next iteration if we have a paragraph
      if token == T_CS!("\\par") {
        continue;
      }
      // A brace inside the key is part of it; only an END at depth 0 can be
      // the closing delimiter.
      match token.get_catcode() {
        Catcode::BEGIN => {
          depth += 1;
          tokens.push(token);
          continue;
        },
        Catcode::END if depth > 0 => {
          depth -= 1;
          tokens.push(token);
          continue;
        },
        _ => {},
      }
      // if we have one of out delimiters (outside any group), we end
      if delim.contains(&token) {
        last_token = Some(token);
        break;
      }
      tokens.push(token);
    }
    let mut tokens = Tokens::new(tokens);
    // xkeyval.tex L140-146 `\XKV@ifcmd`: a key may be wrapped as
    // `\savevalue{key}` / `\gsavevalue{key}`. Real xkeyval detects the leading
    // command on the unexpanded key and strips it; here the wrapper macros
    // (xkeyval_sty.rs) latch the pending-save flags and expand to the bare
    // key, so only a key that STARTS with one of them is expanded.
    if let Some(first) = tokens.unlist_ref().first()
      && (*first == T_CS!("\\savevalue") || *first == T_CS!("\\gsavevalue"))
    {
      tokens = gullet::do_expand(tokens)?;
    }
    // return the tokens and the last token
    Ok((tokens, last_token))
  }

  //======================================================================
  // Public accessors of all the values
  //======================================================================
  // Note: The API of this need to be stable, as people may be using it

  /// The tokens the last of `keys` given states as its length value (`width=0.48\textwidth`), where they were kept
  /// (`parameter::KEEP_STATED_LENGTHS`), with the key that stated them (`width`, `totalheight`; the value they gave is
  /// [`Self::get_value`]'s): a key given again replaces its value.
  pub fn stated_entry(&self, keys: &[&str]) -> Option<(&str, &Tokens)> {
    self
      .stated
      .iter()
      .rev()
      .find(|(key, _)| keys.contains(&key.as_str()))
      .map(|(key, tokens)| (key.as_str(), tokens))
  }

  /// return the value of a given key. If multiple values are given, return the last one.
  pub fn get_value(&self, key: &str) -> Option<&ArgWrap> {
    // Since we (by default) accumulate lists of values when repeated,
    // we need to provide the "common" thing: return the last value given.
    match self.cached_hash.get(key) {
      None => None,
      Some(value) => value.last(),
    }
  }
  /// return the digested value of a given key. If multiple values are given, return the last one.
  /// This call does *not* digest the value, and will return None if called pre-digestion
  pub fn get_value_digested(&self, key: &str) -> Option<&Digested> {
    // Since we (by default) accumulate lists of values when repeated,
    // we need to provide the "common" thing: return the last value given.
    match self.cached_hash_digested.get(key) {
      None => None,
      Some(value) => value.last(),
    }
  }

  /// return a list of values for a given key
  pub fn get_values(&self, key: &str) -> Option<&Vec<ArgWrap>> { self.cached_hash.get(key) }
  /// return the digested values of a given key, in the order given
  pub fn get_values_digested(&self, key: &str) -> Option<&Vec<Digested>> {
    self.cached_hash_digested.get(key)
  }

  /// return the set of key-value pairs
  pub fn get_pairs(&self) -> Iter<'_, (String, ArgWrap)> { self.cached_pairs.iter() }
  /// consume KeyVals and return a flat HashMap
  pub fn as_flat_hash(self) -> HashMap<String, ArgWrap> {
    let mut flat_hash = HashMap::default();
    for (k, mut vec) in self.cached_hash {
      if let Some(v) = vec.pop() {
        flat_hash.insert(k, v);
      }
    }
    flat_hash
  }
  /// consume KeyVals and return the cached HashMap of input values
  pub fn as_hash(self) -> HashMap<String, Vec<ArgWrap>> { self.cached_hash }
  /// consume KeyVals and return the cached HashMap of digested values
  pub fn as_hash_digested(self) -> HashMap<String, Vec<Digested>> { self.cached_hash_digested }
  /// returns a key => ToString(value)
  pub fn get_hash(&self) -> HashMap<String, String> {
    let mut hashed = HashMap::default();
    for (k, v) in &self.cached_hash {
      hashed.insert(
        k.clone(),
        v.iter()
          .map(ToString::to_string)
          .collect::<Vec<String>>()
          .join(""),
      );
    }
    hashed
  }
  /// returns a key => ToString(value)
  pub fn get_hash_digested(&self) -> HashMap<String, String> {
    let mut hashed = HashMap::default();
    for (k, v) in &self.cached_hash_digested {
      hashed.insert(
        k.clone(),
        v.iter()
          .map(ToString::to_string)
          .collect::<Vec<String>>()
          .join(""),
      );
    }
    hashed
  }

  // return a hash of key-value pairs
  pub fn get_keyvals(&self) -> &HashMap<String, Vec<ArgWrap>> { &self.cached_hash }

  // checks if the value for a given key exists
  pub fn has_key(&self, key: &str) -> bool { self.cached_hash.contains_key(key) }

  //======================================================================
  // Value Related Reversion
  //======================================================================
  pub fn set_keys_expansion(&self) -> Tokens {
    let skip_keys = &self.skip;
    let set_internals = self.set_internals;
    let prefix = &self.prefix;

    // Handle skipMissing store token (xkeyval feature)
    let rmmacro = match &self.skip_missing {
      SkipMissing::Store(token) => Some(*token),
      _ => None,
    };
    let hook_missing = self.hook_missing;

    // Read the existing leftover list from rmmacro ONE STEP (its body), as
    // xkeyval.tex L497 `\XKV@addtolist@o\XKV@rm\XKV@tempa` does. Perl
    // (KeyVals.pm:345-346) fully `Expand`s it — but a leftover VALUE may name a
    // macro that is only defined by the time its key code runs:
    // chessboard.sty:1439 saves `trimarea=\board` at load time, and `\board`
    // is `\edef`'d inside `\chessboard` (:1087) just before the leftovers are
    // dispatched (:1110); every intermediate `\setkeys*` re-read `\XKV@rm`
    // and raised "undefined \board" (chessboard-skakps). Perl never reaches
    // this: its xkeyval stub stops at `\XKV@testopta`. Guard:
    // `perfect_kernel_batch54::setrmkeys_keeps_leftover_values_unexpanded`.
    let mut rmtokens: Vec<Token> = Vec::new();
    if let Some(rm) = rmmacro
      && let Ok(Some(defn)) = state::lookup_expandable(&rm, None)
      && let Ok(body) = defn.invoke(true)
    {
      rmtokens = body.unlist();
    }

    let mut tokens: Vec<Token> = Vec::new();

    // Define xkeyval internals if needed
    if set_internals {
      let keysets_joined = self.keysets.join(",");
      let skip_joined = self.skip.join(",");
      tokens.push(T_CS!("\\def"));
      tokens.push(T_CS!("\\XKV@fams"));
      tokens.push(T_BEGIN!());
      tokens.extend(Explode!(keysets_joined));
      tokens.push(T_END!());
      tokens.push(T_CS!("\\def"));
      tokens.push(T_CS!("\\XKV@na"));
      tokens.push(T_BEGIN!());
      tokens.extend(Explode!(skip_joined));
      tokens.push(T_END!());
    }

    // Iterate over key-value pairs
    for tuple in &self.tuples {
      let KVData {
        key,
        value,
        use_default,
        primary_keyset,
        keysets,
        ..
      } = tuple;

      // Skip keys in the skip list
      if skip_keys.iter().any(|s| s == key) {
        continue;
      }

      // If no keysets resolved for this key
      if keysets.is_empty() {
        // Store in rmmacro if defined
        if rmmacro.is_some()
          && let Ok(rev) = self.revert_keyval(
            key,
            primary_keyset,
            value.as_ref(),
            *use_default,
            rmtokens.is_empty(),
          )
        {
          rmtokens.extend(rev);
        }
        // Call hookMissing if defined
        if let Some(hm) = hook_missing
          && let Ok(rev) =
            self.revert_keyval(key, primary_keyset, value.as_ref(), *use_default, true)
        {
          tokens.push(hm);
          tokens.push(T_BEGIN!());
          tokens.extend(rev);
          tokens.push(T_END!());
        }
        continue;
      }

      // Iterate over all valid keysets
      for keyset in keysets {
        let qname = keyval_qname(prefix, keyset, key);
        if !has_keyval(prefix, keyset, key) {
          Info!(
            "undefined",
            "Encountered unknown KeyVals key",
            s!("'{key}' with prefix '{prefix}' not defined in '{keyset}'")
          );
        } else if matches!(keyval_get(&qname, "disabled"), Some(Stored::Bool(true))) {
          Warn!("undefined", "keyval", s!("`{key}' has been disabled. "));
        } else {
          // Define xkeyval internals per-key if needed
          if set_internals {
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@prefix"));
            tokens.push(T_BEGIN!());
            tokens.extend(Explode!(s!("{prefix}@")));
            tokens.push(T_END!());
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@tfam"));
            tokens.push(T_BEGIN!());
            tokens.extend(Explode!(keyset));
            tokens.push(T_END!());
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@header"));
            tokens.push(T_BEGIN!());
            // xkeyval.tex:83-88 `\XKV@makehd`: no `<family>@` segment for the
            // empty family (same rule as `keyval_qname`).
            tokens.extend(Explode!(if keyset.is_empty() {
              s!("{prefix}@")
            } else {
              s!("{prefix}@{keyset}@")
            }));
            tokens.push(T_END!());
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@tkey"));
            tokens.push(T_BEGIN!());
            tokens.extend(Explode!(key));
            tokens.push(T_END!());
          }

          // Perl: if ($useDefault) { push(@tokens, T_CS('\\' . $qname . '@default')); }
          //       else { push(@tokens, T_CS('\\' . $qname), T_BEGIN, Revert($value), T_END); }
          // Note: Perl unconditionally emits \qname@default for bare keys. In Rust, we guard
          // with has_meaning to avoid undefined-CS errors when @default was never registered
          // (e.g., xkeyval DeclareOptionX keys without default values).
          if *use_default && has_default_command(&qname) {
            // Call the @default macro (bare key with registered default)
            tokens.push(T_CS!(s!("\\{qname}@default")));
          } else if *use_default && defined_by_a_file(&T_CS!(s!("\\{qname}"))) {
            tokens.extend(no_value_report(key).unlist());
          } else {
            // Call the macro with the value (or empty if bare key without default)
            tokens.push(T_CS!(s!("\\{qname}")));
            tokens.push(T_BEGIN!());
            if let Some(v) = value
              && let Ok(reverted) = v.revert()
            {
              tokens.extend(reverted.unlist());
            }
            tokens.push(T_END!());
          }

          // Reset xkeyval internals per-key
          if set_internals {
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@prefix"));
            tokens.push(T_BEGIN!());
            tokens.push(T_END!());
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@tfam"));
            tokens.push(T_BEGIN!());
            tokens.push(T_END!());
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@header"));
            tokens.push(T_BEGIN!());
            tokens.push(T_END!());
            tokens.push(T_CS!("\\def"));
            tokens.push(T_CS!("\\XKV@tkey"));
            tokens.push(T_BEGIN!());
            tokens.push(T_END!());
          }
        }
      }
    }

    // Assign rmmacro with collected missing keys
    if let Some(rm) = rmmacro {
      tokens.push(T_CS!("\\def"));
      tokens.push(rm);
      tokens.push(T_BEGIN!());
      tokens.extend(rmtokens);
      tokens.push(T_END!());
    }

    // Reset all internals if applicable
    if set_internals {
      tokens.push(T_CS!("\\def"));
      tokens.push(T_CS!("\\XKV@fams"));
      tokens.push(T_BEGIN!());
      tokens.push(T_END!());
      tokens.push(T_CS!("\\def"));
      tokens.push(T_CS!("\\XKV@na"));
      tokens.push(T_BEGIN!());
      tokens.push(T_END!());
    }

    Tokens::new(tokens)
  }

  pub fn revert(&self) -> Result<Tokens> {
    let mut tokens = Vec::new();
    // iterate over the key-value pairs
    for tuple in &self.tuples {
      let KVData {
        key,
        value,
        use_default,
        keysets: _,
        primary_keyset,
        digested_value,
      } = tuple;
      if !primary_keyset.is_empty() {
        // Post-digestion `be_digested` has `take()`n the raw `value`, leaving
        // the value only in `digested_value`; fall back to reverting that, so a
        // reverted KeyVals keeps `key=value` instead of collapsing to a bare
        // `key` (issue #627). Mirrors `rebuild`'s digested-value fallback.
        // `strip_braces`: the digested value reverts with its own `{…}` wrapper,
        // but `revert_keyval`/`rebrace` re-add braces only when the value has an
        // outer comma — so strip one level first to match Perl's
        // `rebrace(Revert($value))` (no braces for a plain value).
        let digested_fallback = match (value, digested_value) {
          (None, Some(dv)) => Some(ArgWrap::Tokens(dv.revert()?.strip_braces())),
          _ => None,
        };
        let reverted = self.revert_keyval(
          key,
          primary_keyset,
          value.as_ref().or(digested_fallback.as_ref()),
          *use_default,
          tokens.is_empty(),
        )?;
        tokens.extend(reverted);
      }
    }
    // and return the list of tokens
    Ok(Tokens::new(tokens))
  }

  fn revert_keyval(
    &self,
    key: &str,
    keyset: &str,
    value_opt: Option<&ArgWrap>,
    use_default: bool,
    is_first: bool,
  ) -> Result<Vec<Token>> {
    // get the key-value definition
    let keytype_stored = keyval_get(&keyval_qname(&self.prefix, keyset, key), "type");
    // define the tokens
    let mut tokens = Vec::new();
    // write comma and key, unless in the first iteration
    if !is_first {
      tokens.push(T_OTHER!(","));
    }
    tokens.extend(Explode!(key));
    // write the default (if applicable)
    if !use_default && let Some(value) = value_opt {
      tokens.push(T_OTHER!("="));
      let mut reverted_tokens = Vec::new();
      if let Some(Stored::Parameter(keytype)) = keytype_stored {
        // TODO: The types here are a little curious. The stored value must be cast back into
        // Tokens if Parameter's revert works on Tokens. Or should that revert call work on
        // ArgWrap?
        if let Some(reverted) = keytype.revert(Some(value.revert()?))? {
          reverted_tokens.extend(reverted.unlist());
        }
      } else {
        reverted_tokens.extend(value.revert()?.unlist());
      }
      tokens.extend(self.rebrace(Tokens::new(reverted_tokens)).unlist());
    }
    Ok(tokens)
  }

  /// When reverting a KeyVals value, we may need to wrap in {}, eg. if a "," appears outside of any bracing, or a "=",
  /// which ends the value when it is read again (keyval.sty `\KV@split`; 2605.09051 `{\ifnum\value{…}=3…}`).
  fn rebrace(&self, tokens: Tokens) -> Tokens {
    let mut level: i32 = 0;
    let mut needs_brace = tokens.is_empty();
    for t in tokens.unlist_ref() {
      let cc = t.get_catcode();
      if cc == Catcode::BEGIN {
        level += 1;
      }
      if cc == Catcode::END {
        level -= 1;
        // Note that '{ }} {' is still unbalanced
        // even though the left and right braces match in count.
        if level < 0 {
          break;
        }
      } else if level <= 0 && cc == Catcode::OTHER && t.with_str(|s| matches!(s, "," | "=")) {
        // Outer comma or equals sign?
        needs_brace = true;
        break;
      }
    }
    if needs_brace {
      let mut wrapped = vec![T_BEGIN!()];
      wrapped.extend(tokens.unlist());
      wrapped.push(T_END!());
      Tokens::new(wrapped)
    } else {
      tokens
    }
  }

  //======================================================================
  // Changing contained values
  //======================================================================

  pub fn add_value(
    &mut self,
    key: &str,
    value_arg: ArgWrap,
    use_default: bool,
    no_rebuild: bool,
  ) -> Result<()> {
    // figure out the keyset(s) for the key to be added
    let keysets = self.resolve_keyval_for(key);
    let primary_keyset = self.get_primary_keyval(keysets.as_slice()).to_owned();

    // and add the new tuple to the set of tuples
    let value = if use_default {
      match keyval_get(&keyval_qname(&self.prefix, &primary_keyset, key), "default") {
        None => Some(ArgWrap::Tokens(Tokens!())), // bare key with no default: empty value
        Some(v) => {
          let arg: Result<ArgWrap> = v.into();
          Some(arg?)
        },
      }
    } else {
      Some(value_arg)
    };
    self.tuples.push(KVData {
      key: key.to_string(),
      value,
      use_default,
      keysets,
      primary_keyset,
      digested_value: None,
    });
    // we now need to rebuild, unless we were asked not to
    // TODO: Maybe only update the last element?
    if !no_rebuild {
      self.rebuild(None);
    }
    Ok(())
  }

  /// Whether the declared `key` was given without a value and has no default.
  pub fn lacks_a_value(&self, key: &str) -> bool {
    self.tuples.iter().any(|tuple| {
      let qname = keyval_qname(&self.prefix, &tuple.primary_keyset, key);
      tuple.key == key
        && tuple.use_default
        && has_keyval(&self.prefix, &tuple.primary_keyset, key)
        && keyval_get(&qname, "default").is_none()
        && !has_default_command(&qname)
    })
  }

  pub fn set_value(&mut self, key: &str, value: ArgWrap, use_default: bool) -> Result<()> {
    // delete the existing values by skipping key
    self.rebuild(Some(key));
    // Perl: if (ref $value eq 'ARRAY') { foreach ... addValue(..., 1) } rebuild()
    //       elsif (defined($value)) { addValue($key, $value, $useDefault) }
    //       else { just delete (already done by rebuild above) }
    match &value {
      ArgWrap::None => {
        // undef — just delete (already done by rebuild above)
        Ok(())
      },
      _ => {
        // single value — set normally
        self.add_value(key, value, use_default, false)
      },
    }
  }

  fn rebuild(&mut self, skip_opt: Option<&str>) {
    // the new data structures to create
    let mut newtuples: Vec<KVData> = Vec::new();
    let mut pairs = Vec::new();
    let mut hash: HashMap<String, Vec<ArgWrap>> = HashMap::default();
    let mut hash_digested: HashMap<String, Vec<Digested>> = HashMap::default();

    for tuple in self.tuples.drain(..) {
      // take all the elements we need from the stack
      let KVData {
        key,
        value,
        use_default,
        primary_keyset,
        keysets,
        digested_value,
      } = tuple;
      // if we want to skip some values, we need to store new tuples
      let key_str = key.as_str();
      if let Some(skip) = skip_opt
        && skip == key_str
      {
        continue;
      }
      if let Some(v) = value.as_ref() {
        // push key / value into the pair
        pairs.push((key.clone(), v.clone()));

        // we always use Vec<ArgWrap> storage, just push the new value in
        let entry = hash.entry(key.clone()).or_default();
        entry.push(v.clone());
      } else if let Some(ref dv) = digested_value {
        // After digestion, value is taken but digested_value is set.
        // Populate cached_pairs from the digested value (matching Perl's rebuild behavior).
        let fallback = ArgWrap::Tokens(dv.revert().unwrap_or_default());
        pairs.push((key.clone(), fallback.clone()));
        let entry = hash.entry(key.clone()).or_default();
        entry.push(fallback);
      }
      // if we have a digested value, push that in the Vec<Digested> hash storage
      if let Some(ref dvalue) = digested_value {
        let entry = hash_digested.entry(key.clone()).or_default();
        entry.push(dvalue.clone());
      }

      // Record.
      newtuples.push(KVData {
        key,
        value,
        use_default,
        primary_keyset,
        keysets,
        digested_value,
      });
    }
    // store all of the values
    self.cached_pairs = pairs;
    self.cached_hash = hash;
    self.cached_hash_digested = hash_digested;
    self.tuples = newtuples;
  }

  //======================================================================
  // parsing values from a gullet
  //======================================================================

  // A KeyVal argument MUST be delimited by either braces or brackets (if optional)
  // This method reads the keyval pairs INCLUDING the delimiters, (rather than
  // parsing after the fact), since some values may have special catcode needs.

  /// xkeyval `\savekeys` membership: the save list for `<prefix>@<keyset>@`
  /// lives in `\XKV@<prefix>@<keyset>@save` (xkeyval.tex L407-415, maintained
  /// by the verbatim `\XKV@savekeys` port in xkeyval_sty.rs); entries are key
  /// names, optionally wrapped as `\global{key}` for a global save. Returns
  /// `Some(global)` when `key` is listed.
  fn save_listed(&self, keyset: &str, key: &str) -> Option<bool> {
    let cs = T_CS!(s!("\\XKV@{}", keyval_qname(&self.prefix, keyset, "save")));
    state::lookup_meaning(&cs)?;
    let body = gullet::do_expand(Tokens!(cs)).ok()?.to_string();
    for entry in body.split(',') {
      let e = entry.trim();
      let (global, name) = match e.strip_prefix("\\global") {
        Some(rest) => (true, rest),
        None => (false, e),
      };
      let name = name
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .trim();
      if name == key {
        return Some(global);
      }
    }
    None
  }

  /// xkeyval.tex L560-583 `\XKV@replacepointers`: splice every
  /// `\usevalue{X}` in a value with the stored `\XKV@<header>X@value` body
  /// (one macro level, re-scanned so a stored value may itself point on),
  /// EAGERLY at `\setkeys` time under the key's own header. The key code
  /// then receives the literal value, so a value it stores for later
  /// (pmdraw.sty:1704-1706 `\renewcommand{\pmdraw@tikz}{#1}`, consumed inside
  /// the tikzpicture at :1857-1860) never carries an unresolved pointer into
  /// a context whose active `\setkeys` header differs — the lazy `\usevalue`
  /// macro (xkeyval_sty.rs) produced 501 "no value recorded" errors on
  /// pmdraw. A missing store errors and drops the pointer (L570-571); a
  /// back-linking pointer cancels the replacement (L573-576).
  fn replace_pointers(&self, keyset: &str, value: Tokens) -> Result<Tokens> {
    let usevalue = T_CS!("\\usevalue");
    if !value.unlist_ref().contains(&usevalue) {
      return Ok(value);
    }
    let mut toks: Vec<Token> = value.unlist();
    let mut out: Vec<Token> = Vec::with_capacity(toks.len());
    let mut seen: Vec<String> = Vec::new();
    let mut i = 0;
    while i < toks.len() {
      if toks[i] != usevalue {
        out.push(toks[i]);
        i += 1;
        continue;
      }
      // the pointer's key: a braced group or the single next token
      let mut j = i + 1;
      let key = if j < toks.len() && toks[j].get_catcode() == Catcode::BEGIN {
        let mut depth = 0;
        let mut inner = Vec::new();
        while j < toks.len() {
          match toks[j].get_catcode() {
            Catcode::BEGIN => depth += 1,
            Catcode::END => {
              depth -= 1;
              if depth == 0 {
                j += 1;
                break;
              }
            },
            _ => {},
          }
          if depth > 1 || toks[j].get_catcode() != Catcode::BEGIN {
            inner.push(toks[j]);
          }
          j += 1;
        }
        Tokens::new(inner).to_string()
      } else if j < toks.len() {
        j += 1;
        toks[j - 1].to_string()
      } else {
        String::new()
      };
      let key = key.trim().to_string();
      let cs = T_CS!(s!(
        "\\XKV@{}@value",
        keyval_qname(&self.prefix, keyset, &key)
      ));
      // xkeyval.tex L569 `\XKV@ifundefined` tests DEFINEDNESS, not the body:
      // a key saved with an empty value (pmdraw.sty:2191-2264 `tikz={}`,
      // `label node={}` …) is `\let` to an empty-bodied macro (L525-527) and
      // replaces to nothing. `Expandable::new` collapses an empty Tokens body
      // to `expansion = None`, so `get_expansion()` alone reads it as
      // unrecorded — pmdraw manual, 501 `no value recorded` errors + cap.
      let body = match state::lookup_definition(&cs) {
        Ok(Some(defn)) => Some(match defn.get_expansion() {
          Some(ExpansionBody::Tokens(body)) => body.clone(),
          _ => Tokens::new(Vec::new()),
        }),
        _ => None,
      };
      match body {
        None => {
          Error!(
            "undefined",
            "\\usevalue",
            s!("no value recorded for key `{key}'; ignored")
          );
          toks.drain(i..j);
        },
        Some(_) if seen.contains(&key) => {
          Error!(
            "unexpected",
            "\\usevalue",
            "back linking pointers; pointer replacement canceled"
          );
          toks.drain(i..j);
        },
        Some(body) => {
          seen.push(key);
          toks.splice(i..j, body.unlist());
        },
      }
    }
    Ok(Tokens::new(out))
  }

  /// Store a saved key value as `\XKV@<prefix>@<keyset>@<key>@value`
  /// (xkeyval.tex L521-528).
  fn store_saved_value(&self, keyset: &str, key: &str, value: Tokens, global: bool) -> Result<()> {
    let cs = T_CS!(s!(
      "\\XKV@{}@value",
      keyval_qname(&self.prefix, keyset, key)
    ));
    let options = global.then(|| ExpandableOptions {
      scope: Some(Scope::Global),
      ..ExpandableOptions::default()
    });
    def_macro(cs, None, ExpansionBody::Tokens(value), options)
  }

  pub fn read_from(&mut self, until: Token, silence_missing: bool) -> Result<()> {
    // if we want to force skip_missing keys, we set it up here
    let skip_missing = self.skip_missing.clone();
    let hook_missing = self.hook_missing;
    // if we want to silence all missing errors, store them in a hook
    if silence_missing {
      self.skip_missing = SkipMissing::All;
      self.hook_missing = None;
    }

    // read the opening token and figure out where we are
    let startloc = gullet::get_locator();
    // set and read tokens
    let _open = gullet::read_token()?;

    // xkeyval pointer system (\savevalue/\usevalue/\savekeys — xkeyval.tex
    // L405-436, L518-533, L560-583): record the active prefix/keysets so the
    // \usevalue closure (xkeyval_sty.rs) can resolve the
    // `\XKV@<header><key>@value` stores this read creates below.
    state::assign_value(
      "XKV@ptr@prefix",
      Stored::String(arena::pin(&self.prefix)),
      None,
    );
    state::assign_value(
      "XKV@ptr@keysets",
      Stored::String(arena::pin(self.keysets.join(","))),
      None,
    );

    // the typed lengths' stated tokens kept (`stated_entry`)
    let mut stated: Vec<(String, Tokens)> = Vec::new();
    let punct_tks = Tokens!(T_OTHER!(","));
    let until_tks = Tokens!(until);
    // iterate over all the key-value pairs to read
    loop {
      // gobble leading spaces
      gullet::skip_spaces()?;
      if gullet::if_next(T_BEGIN!())? {
        // Protect against redundant {} wrapping
        gullet::read_token()?;
        gullet::unread(gullet::read_balanced(ExpansionLevel::Off, false, false)?.strip_braces());
        gullet::skip_spaces()?;
      }
      // Read a single keyword, get a delimiter and a set of keyword tokens
      let (ktoks, mut delim_opt) = self.read_keyword_from(until)?;

      // if there was no delimiter at the end, we throw an error
      if delim_opt.is_none() {
        fell_off_end(until, &startloc)?;
      }

      // turn the key tokens into a string and trim whitespace
      // (keyval.sty:41-48 names the key's code in a `\csname`, where a macro expands: geometry.sty:342
      // `\setkeys{Gm}{\Gm@key=\Gm@value}`, 1605.09383; any other name ends it, and is kept as written: 1912.00312)
      let mut names = ktoks
        .unlist_ref()
        .iter()
        .filter(|t| t.get_catcode().is_active_or_cs())
        .peekable();
      let named_by_macro = self.by_setkeys
        && names.peek().is_some()
        && names.all(|name| {
          state::lookup_expandable(name, Some(false))
            .ok()
            .flatten()
            .is_some_and(|d| d.get_conditional_type().is_none() && d.get_num_args() == 0)
        });
      let key_str = if named_by_macro {
        gullet::do_expand(ktoks)?.to_string()
      } else {
        ktoks.to_string()
      };
      let key = key_str.trim();

      // if we have a non-empty key
      if !key.is_empty() {
        let mut value = ArgWrap::None;
        // if we have an '=', we explcity assign a value
        let is_explicit = delim_opt == Some(T_OTHER!("="));
        if is_explicit {
          // setup the key-codes to properly read
          let resolved_kv = self.resolve_keyval_for(key);
          let keyset = self.get_primary_keyval(&resolved_kv);
          let keytype_opt = keyval_get(&keyval_qname(&self.prefix, keyset, key), "type");
          if let Some(Stored::Parameter(ref keytype)) = keytype_opt {
            keytype.setup_catcodes();
          }
          // read until comma
          let mut toks = Vec::new();
          let mut value_ended = false;
          loop {
            // TODO: The types are a bit unnatural here - we need the plural Tokens for read_match,
            //       but we expect the singular Token as a delimiter result, since we are matching
            // on a char separator
            delim_opt = gullet::read_match(&[&punct_tks, &until_tks])?.map(|tks| tks.into());
            if delim_opt.is_some() {
              break; // only until we hit a delim.
            }
            if let Some(tok) = gullet::read_token()? {
              // keyval.sty:35 `#1=#2=#3`: a second `=` ends the value, the rest is dropped (2201.08122, 1001.2188)
              value_ended |= !self.whole_values && tok == T_OTHER!("=");
              let first = toks.len();
              // Copy next token to args
              toks.push(tok);
              if tok.get_catcode() == Catcode::BEGIN {
                let balanced_arg = gullet::read_balanced(ExpansionLevel::Off, false, false)?;
                if !balanced_arg.is_empty() {
                  toks.extend(balanced_arg.unlist());
                }
                toks.push(T_END!());
              }
              if value_ended {
                toks.truncate(first);
              }
            } else {
              break;
            }
          }
          if delim_opt.is_none() {
            fell_off_end(until, &startloc)?;
          }
          // reparse (and expand) the tokens representing the value
          let mut raw_value_tks: Option<Tokens> = None;
          if !toks.is_empty() {
            // xkeyval.tex L525-528 saves the RAW value (pointers unresolved)
            // before L529 replaces the pointers for the key code.
            let raw_toks = Tokens::new(toks).strip_braces_n(2);
            raw_value_tks = Some(raw_toks.clone());
            let stripped_toks = self.replace_pointers(keyset, raw_toks)?;
            if !stripped_toks.is_empty() {
              if let Some(Stored::Parameter(ref keytype)) = keytype_opt {
                let operand = keytype.name == crate::pin!("SetlengthDimension");
                // a length's tokens as stated, where they are kept (`stated_entry`)
                if (operand
                  || keytype.name == crate::pin!("Dimension")
                  || keytype.name == crate::pin!("Glue"))
                  && state::lookup_bool(crate::parameter::KEEP_STATED_LENGTHS)
                {
                  stated.push((key.to_string(), stripped_toks.clone()));
                }
                // A key whose code gives its value to `\setlength` (graphicx.sty:65, :164) gets it as given from
                // `\setkeys`; a constructor reads it as `\setlength` does, calc's expressions included (2209.13997).
                value = if operand && self.by_setkeys {
                  ArgWrap::Tokens(stripped_toks)
                } else if operand {
                  read_braced_value(stripped_toks, RegisterType::Dimension)?
                    .0
                    .into()
                } else {
                  keytype.reparse(stripped_toks)?
                };
              } else {
                value = ArgWrap::Tokens(stripped_toks);
              }
            }
          }
          // An explicit `=` always assigns a value, even when it is empty
          // (`key=` or `key={}`): that is an EXPLICIT empty override, distinct
          // from a missing key. Keep it as empty Tokens rather than the
          // `ArgWrap::None` the value was initialised to — `None` is reserved
          // for a missing key and its Display is the literal string "None",
          // which leaks into consumers that stringify the value. Concretely, a
          // starred matrix with no alignment bracket emits `alignment=` (empty);
          // without this the keyval value was "None", so `\lx@gen@matrix@bindings`
          // saw `alignment="None"` instead of defaulting to "c", producing a
          // malformed column alignment that made a `\dots` cell swallow the next
          // `&` → "Stray alignment". Witness 1910.00678.
          if value.is_none() {
            value = ArgWrap::Tokens(Tokens!());
          }
          // and cleanup
          if let Some(Stored::Parameter(ref keydef)) = keytype_opt {
            keydef.revert_catcodes()?;
          }
          // xkeyval pointer system: `\savevalue{key}` latched the pending
          // flags while the key portion expanded (closure in xkeyval_sty.rs),
          // and a `\savekeys` list can mark the key persistently (entries may
          // be `\global{key}`). Mirror xkeyval.tex L521-528: store the value
          // as `\XKV@<prefix>@<keyset>@<key>@value` so raw packages can read
          // it back (chessboard.sty L1221-1229
          // `\boolean{\XKV@UFCB@locset@psset@value}`, xskak.sty L415).
          let pending_rkv = state::lookup_bool("XKV@ptr@rkv");
          let pending_sg = state::lookup_bool("XKV@ptr@sg");
          if pending_rkv || pending_sg {
            state::assign_value("XKV@ptr@rkv", Stored::from(false), None);
            state::assign_value("XKV@ptr@sg", Stored::from(false), None);
          }
          let save_global = if pending_rkv {
            Some(pending_sg)
          } else {
            self.save_listed(keyset, key)
          };
          if let Some(global) = save_global {
            let value_tks =
              raw_value_tks.unwrap_or_else(|| value.clone().owned_tokens().unwrap_or_default());
            self.store_saved_value(keyset, key, value_tks, global)?;
          }
        }
        // and store our value please
        if !silence_missing || self.can_resolve_keyval_for(key) {
          self.add_value(key, value, !is_explicit, false)?;
        }
      }

      // we finish if we have the last element, or where the input ran out (Perl's next `equals` dies on the
      // undefined delimiter, KeyVals.pm:261; this loop met the same end 100 times)
      if delim_opt.is_none() || delim_opt.as_ref() == Some(&until) {
        break;
      }
    }

    self.stated.extend(stated);
    // rebuild and return nothing
    self.rebuild(None);

    // restore all settings if we silenced the missing keys
    if silence_missing {
      self.skip_missing = skip_missing;
      self.hook_missing = hook_missing;
    }
    Ok(())
  }

  /// TODO: This is an improvised method for switching KeyVals into Tokens, but losing all collected
  /// metadata.
  /// The long-term solution ought to be via a type system extension, where the
  /// arguments to our before-digest closures are a vector of a new type
  /// ReadValue ::= [Token, KeyVals, RegisterValue]       potentially?
  /// On the other hand, we can also put the
  /// extra effort of *postponing* the build of KV metadata until digestion,
  /// this way not losing any time reserializing metadata
  pub fn into_tokens(self) -> Result<Tokens> {
    let mut tks: Vec<Token> = Vec::new();
    for (k, v) in self.cached_pairs.into_iter() {
      tks.push(T_OTHER!(k));
      match v {
        ArgWrap::Tokens(vtks) => {
          let expanded = gullet::do_expand(vtks)?;
          let mut exp_str = expanded.to_string();
          if exp_str == "{}" {
            exp_str.clear();
          }
          tks.push(T_OTHER!(exp_str));
        },
        ArgWrap::Token(vtk) => tks.push(vtk),
        other => {
          emit_warn(
            "internal",
            "keyvals",
            &format!("Unexpected ArgWrap variant in KeyVals revert: {other:?}"),
          );
        },
      }
    }
    Ok(Tokens::new(tks))
  }
}

impl From<KeyVals> for Result<Option<Digested>> {
  fn from(value: KeyVals) -> Result<Option<Digested>> {
    let tmp: Digested = value.into();
    tmp.into()
  }
}

/// keyval.sty:49-57 `\KV@default` reports a key given without a value that has no default, and does not run it
/// (csquotes' `english` ran with an empty value and called itself: 2309.08677, 2408.02136, 2511.00251). The report is the
/// document's own `\KV@err`, which KOMA's scrbase.sty keeps silent.
pub fn no_value_report(key: &str) -> Tokens {
  let mut report = vec![T_CS!("\\KV@err"), T_BEGIN!()];
  report.extend(Explode!(s!("No value specified for {key}")));
  report.push(T_END!());
  Tokens::new(report)
}

/// Whether the key has a default, `\<qname>@default` (keyval.sty:51).
fn has_default_command(qname: &str) -> bool { state::has_meaning(&T_CS!(s!("\\{qname}@default"))) }

/// Whether a raw file or the document defined the key command `cs`: a binding's key may have a default in TeX that the
/// binding does not record (`hidelinks`, `showframe`).
fn defined_by_a_file(cs: &Token) -> bool {
  matches!(state::lookup_definition(cs), Ok(Some(defn)) if !defn.get_origin().is_latexml_owned())
}

/// Whether keyval's unknown-key report has been switched off: keyval.sty raises it through `\KV@errx`
/// (keyval.sty:41-42, :60-65), which a package may redefine to do nothing for its own `\setkeys` — CoverPage.sty:128
/// `\def\KV@errx##1{\relax}` ("keyval: ignore unknown keys") for a BibTeX record's other fields. Then TeX reports
/// nothing, and neither does the native `\setkeys`. (keyval's default and `unknownkeyserror` raise an error; this
/// engine warns.)
fn unknown_keyval_keys_ignored() -> bool {
  match state::lookup_definition(&T_CS!("\\KV@errx")) {
    Ok(Some(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.unlist_ref().iter().all(|t| *t == T_CS!("\\relax")),
      _ => true,
    },
    _ => false,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn skip_missing_default_is_none() {
    let s = SkipMissing::default();
    assert_eq!(s, SkipMissing::None);
  }

  #[test]
  fn skip_missing_variants_not_equal() {
    assert_ne!(SkipMissing::None, SkipMissing::All);
  }

  #[test]
  fn keyvals_config_default_all_empty() {
    let c = KeyvalsConfig::default();
    assert!(c.prefix.is_none());
    assert!(c.keysets.is_empty());
    assert!(!c.set_all);
    assert!(!c.set_internals);
    assert!(c.skip.is_empty());
    assert_eq!(c.skip_missing, SkipMissing::None);
    assert!(c.hook_missing.is_none());
  }

  #[test]
  fn keyvals_default_prefix_and_anonymous_keyset() {
    // Default KeyVals has prefix=KV, keysets=["_anonymous_"].
    let kv = KeyVals::default();
    assert_eq!(kv.prefix, "KV");
    assert_eq!(kv.keysets, vec!["_anonymous_".to_string()]);
    assert!(!kv.set_all);
    assert!(!kv.set_internals);
  }

  #[test]
  fn keyvals_new_with_empty_keysets_defaults_to_anonymous() {
    let kv = KeyVals::new(KeyvalsConfig::default());
    assert_eq!(kv.keysets, vec!["_anonymous_".to_string()]);
  }

  #[test]
  fn keyvals_new_with_custom_keysets_preserved() {
    let cfg = KeyvalsConfig {
      keysets: vec!["tabular".to_string(), "array".to_string()],
      ..KeyvalsConfig::default()
    };
    let kv = KeyVals::new(cfg);
    assert_eq!(kv.keysets.len(), 2);
    assert_eq!(kv.keysets[0], "tabular");
  }

  #[test]
  fn keyvals_new_custom_prefix() {
    let cfg = KeyvalsConfig {
      prefix: Some("P".to_string()),
      ..KeyvalsConfig::default()
    };
    let kv = KeyVals::new(cfg);
    assert_eq!(kv.prefix, "P");
  }

  #[test]
  fn keyvals_new_default_prefix_on_none() {
    let cfg = KeyvalsConfig {
      prefix: None,
      ..KeyvalsConfig::default()
    };
    let kv = KeyVals::new(cfg);
    assert_eq!(kv.prefix, "KV");
  }

  #[test]
  fn keyvals_new_set_all_flag() {
    let cfg = KeyvalsConfig {
      set_all: true,
      ..KeyvalsConfig::default()
    };
    let kv = KeyVals::new(cfg);
    assert!(kv.set_all);
  }

  #[test]
  fn keyvals_new_keeps_the_empty_family() {
    // `\pst@famlist` accumulates as ",pstricks" (pst-xkey.tex:53-57); xkeyval
    // searches the empty family first, and its key macros are `\psset@<key>`
    // (keyval_qname's header rule), so nothing collides with pstricks'
    // delimited `\psset@@…` helpers. Perl drops the entry (KPE #212).
    let cfg = KeyvalsConfig {
      keysets: vec!["".to_string(), "pstricks".to_string()],
      ..KeyvalsConfig::default()
    };
    let kv = KeyVals::new(cfg);
    assert_eq!(kv.keysets, vec!["".to_string(), "pstricks".to_string()]);
  }

  #[test]
  fn keyvals_new_all_empty_keysets_stay_the_empty_family() {
    // Explicit empty entries are the empty family; only an ABSENT list
    // falls back to _anonymous_.
    let cfg = KeyvalsConfig {
      keysets: vec!["".to_string(), "".to_string()],
      ..KeyvalsConfig::default()
    };
    let kv = KeyVals::new(cfg);
    // An explicit empty family is xkeyval's empty family, not `_anonymous_`.
    assert_eq!(kv.keysets, vec!["".to_string(), "".to_string()]);
  }
}
