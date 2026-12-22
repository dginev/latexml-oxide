use crate::prelude::*;

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own):
/// inst_support: an `\inst` after a comma is the name's before it. It owns the `\author` of OmniBus, which makes `\alignauthor` a no-op
/// (OmniBus.cls.ltxml:76) that parts the columns of what the class stands in for (sig-alternate.cls:283, sigchi.cls), as nothing
/// printed tells: its column break.
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "inst_support",
  binding: "inst_support.sty",
  inst_after_comma: true,
  cite: "Perl inst_support.sty.ltxml:33-35; OD #807 (2401.16957)",
  block_breaks: &[("\\alignauthor", FmBreakKind::Column)],
  ..FM_KERNEL_CONVENTIONS
};

/// The keys the names carry, and those the addresses of the block give ([`keyed_author_address`]), each
/// followed by `\u{1}`.
const NAME_KEYS: &str = "lx_keyed_name_keys";
const GIVEN_KEYS: &str = "lx_keyed_given_keys";
/// How many addresses the document gives, and how many of them have no key.
const ADDRESSES: &str = "lx_keyed_addresses";
const UNKEYED_ADDRESSES: &str = "lx_keyed_addresses_unkeyed";

fn count_one(counter: &str) {
  let count = lookup_int(counter) + 1;
  assign_value(counter, Stored::Int(count), Some(Scope::Global));
}

fn note_keys(list: &str, keys: &[String]) {
  let mut noted = lookup_string(list);
  for key in keys {
    noted.push_str(key);
    noted.push('\u{1}');
  }
  assign_value(list, Stored::String(pin(&noted)), Some(Scope::Global));
}

fn noted_key(list: &str, key: &str) -> bool { lookup_string(list).split('\u{1}').any(|k| k == key) }

/// A note answers the names' `mark`: where it is a key too (`\author[1,*]{…}`), no address has to.
pub fn answer_name_mark(mark: &str) { note_keys(GIVEN_KEYS, &[mark.to_string()]); }

/// The label reference an address's `key` is until a name carries it ([`set_label_ref`]).
fn address_ref(key: &str) -> String { s!("address:{key}") }

/// `call` with the braced `key`s before its closing `]`, and the braced `content` after it.
fn keyed_call(call: &str, key: Vec<Token>, content: Tokens) -> Tokens {
  let mut out = mouth::tokenize_internal(TeXString::assembled(call.to_string())).unlist();
  out.push(T_BEGIN!());
  out.extend(key);
  out.extend([T_END!(), T_OTHER!("]"), T_BEGIN!()]);
  out.extend(content.unlist());
  out.push(T_END!());
  Tokens::new(out)
}

/// The author and address pair of the classes that link them by key, elsarticle's (Perl elsart_support_core.sty.ltxml:
/// 35-39): `\lx@keyed@author{keys}{name}` and `\lx@keyed@address{key}{text}`. An address no name's key or typed mark
/// carries, or without a key, is placed as OmniBus's `\address`; a name's key nothing gives is a Warning.
pub fn keyed_author_address() -> Result<()> {
  DefMacro!("\\lx@keyed@author{}{}", sub[(keys, name)] {
    let keys = printed_label_pieces(&keys)?;
    let typed = typed_name_marks(&name)?;
    for key in keys.iter().chain(&typed) {
      set_label_ref(&address_ref(key), key);
    }
    note_keys(NAME_KEYS, &keys);
    if keys.is_empty() {
      return Ok(Invocation!(T_CS!("\\lx@add@author@split"), vec![None, Some(name)]));
    }
    let keys = keys.join(",");
    Ok(keyed_call("\\lx@add@author@split[annotations=", ExplodeText!(&keys), name))
  });
  // (the label waits for the names, which may follow: `\lx@label@ref`)
  DefMacro!("\\lx@keyed@address{}{}", sub[(key, text)] {
    let keys = printed_label_pieces(&key)?;
    count_one(ADDRESSES);
    if keys.is_empty() {
      count_one(UNKEYED_ADDRESSES);
    }
    note_keys(GIVEN_KEYS, &keys);
    // (the note the plain path reads: 2011.00446)
    if keys.is_empty() || legend_of_a_carried_mark(&text)? {
      return Ok(Invocation!(T_CS!("\\lx@add@address"), vec![None, Some(text)]));
    }
    let mut label = Vec::new();
    for key in &keys {
      if !label.is_empty() {
        label.push(T_OTHER!(","));
      }
      label.extend([T_CS!(LABEL_REF), T_BEGIN!()]);
      label.extend(ExplodeText!(&address_ref(key)));
      label.push(T_END!());
    }
    Ok(keyed_call("\\lx@add@contact[role=address,annotate=1,label=", label, text))
  });
  // (once, at the end: an address may follow `\maketitle`; the class prints no key where the one address has none,
  // WileyNJD-v2.cls:1714 `\ifnum\addcount=1`: 1712.09144, 1803.08171, 1808.01346, 2101.03183, 2405.16551)
  DefPrimitive!("\\lx@keyed@unanswered", {
    if lookup_int(ADDRESSES) == 1 && lookup_int(UNKEYED_ADDRESSES) == 1 {
      return Ok(Vec::new());
    }
    let names = lookup_string(NAME_KEYS);
    let mut lost: Vec<&str> = Vec::new();
    for key in names.split('\u{1}').filter(|key| !key.is_empty()) {
      if !noted_key(GIVEN_KEYS, key) && !lost.contains(&key) {
        lost.push(key);
      }
    }
    if !lost.is_empty() {
      Warn!(
        "frontmatter",
        "unanswered_author_key",
        s!(
          "No \\address has the key(s) the authors name: {}",
          lost.join(", ")
        )
      );
    }
  });
  at_end_document(TokenizeInternal!("\\lx@keyed@unanswered"))?;
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  // Perl: inst_support.sty.ltxml (PR #2767)
  // This bit of code supports the \inst style institution markup
  // used by several document classes and styles [aa, llncs, sv]
  // HOWEVER, the care support is now built into Engine/Base_Utility
  // so this shouldn't be needed.

  // In inst style, the \author (used once for each author)
  // gets some "labels" which are used to connect to \affiliation
  // (also one per affiliation); the affiliation with the matching label
  // is attached to the author.

  // \author[marks]{author}
  // Perl inst_support.sty.ltxml L33 defines `\author{}` — a SINGLE-arg macro
  // that DROPS the optional `[marks]` its own comment documents, and whose
  // `\lx@clear@creators` wipes prior authors on every call. A class using the
  // inst convention of one `\author[label]{name}` PER author (ifacconf:
  // `\author[First]{Eryn Vaid}` ×4) then reads the literal `[` as the name and
  // keeps only the last — Perl and Rust both emit a single `[` personname
  // (shared upstream bug; witness arXiv:2605.00004, whose pdflatex PDF lists all
  // four authors). Surpass-Perl (OXIDIZED_DESIGN #53):
  //   * accept the optional `[marks]` so `[` is never mistaken for the name,
  //   * take the name from #2, the whole list one `\lx@add@author@split` call the reading cuts at its `\and`s (the
  //     `Sep(And)` events the rehearsal digests: a macro-held one too, which Perl's split by spelling missed; P2-1,
  //     OD #993), then each piece at its commas, " and " and " \& " (`R. Braun\inst{1} and W. B. Burton\inst{2}`,
  //     astro-ph9810433; 63e),
  //   * ACCUMULATE across calls — drop the per-call `\lx@clear@creators`, which
  //     is a no-op on the first call anyway, so single-`\author` classes are
  //     unaffected. (llncs, sv and aa define their own `\author` — aa's the kernel's
  //     replacing one aa.cls keeps, OXIDIZED_DESIGN #922. Restoring Perl's clear
  //     here (92b) changed 162 of 1,305 OmniBus papers with two or more `\author`
  //     calls, most of them stacking classes reached through OmniBus — achemso,
  //     autart, pasj00, lipics, the AMS `-l` classes, oup, a subfile of a revtex
  //     main —, so the clear stays dropped until each binding says its class's:
  //     OXIDIZED_DESIGN #920.)
  // The `[marks]` (author↔affiliation label) are dropped, matching Perl's own handling; a class that prints them links
  // the two by [`keyed_author_address`].
  DefMacro!("\\author[]{}",
    "\\lx@add@author@split{#2}\\lx@author@trailing");
  // \institute{list}: one `labelseq=affiliation` contact call per institute (Perl L36-38 splits by spelling at
  // `\and`/`\And`), cut at the kernel's `\and` by meaning as well — a macro holding only the separator, a `\let` copy
  // where the document renewed `\and` — which the spelling missed, so a piece holding an `\email` is one call of its
  // own, not one call the emitter writes whole for every author (Option C P2-2, OXIDIZED_DESIGN_DIVERGENCES #995;
  // `\lx@splitting@by@meaning`, the cut eptcs's cells share). A separator the spelling cut keeps its cut whatever it
  // means (a renewed `\and`); one a macro holds together with institutes stays in its piece, which the reading cuts.
  DefMacro!("\\institute{}",
    "\\lx@clear@frontmatter{ltx:contact}[role=affiliation]\\lx@splitting@by@meaning{\\lx@add@contact[role=affiliation,labelseq=affiliation]}{\\and\\And}{#1}");
  DefMacro!("\\inst{}", "\\lx@request@frontmatter@annotation[affiliation]{#1}");

  // \and variants — Perl L41-45
  Let!("\\at", "\\and"); // Actually this is different than \and, but...
  Let!("\\iand", "\\and");
  Let!("\\nand", "\\and");
  Let!("\\lastand", "\\and");
  Let!("\\AND", "\\and");
});
