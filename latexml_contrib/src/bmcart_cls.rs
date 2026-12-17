//! bmcart.cls (BioMed Central's article class): the papers ship the class (it is not in TeX Live), and it is read raw
//! (OXIDIZED_DESIGN_DIVERGENCES #444). Its `{frontmatter}` lets `\title`, `\author` and `\address` to its printers
//! (:966-984 `\set@frontmatter@cmd`): `\title@fmt` typesets the title in the `{fmbox}` (:1034-1053), `\author@fmt`
//! the name with the marks of its `addressref` keys (:1198-1255), and `\address@fmt` stores the address by its `id`
//! (:1287-1296) for the "Author details" block that `\thebibliography` prints (:1708-1712 `\printaddresses`), which
//! the kernel's bibliography constructor never runs. Read raw, the document had no title, no creator and no address
//! (1711.01177: the title page as boxes, the marks "??"). So, after the read, the three printers are the frontmatter's,
//! as elsart_support_core's `\author[labels]`/`\address[label]` are (elsart_support_core.sty.ltxml:35-42): each
//! `\author` a creator requesting its `addressref`/`presentaddressref` ids, with its `email` addresses; each `\address`
//! an affiliation labelled by its `id` (the class's `aff<n>` when it has none); and the `{fmbox}` the box only holds
//! them. Its end prints the thanksbox (:1002 `\auto@set@thanksbox`), whose marks the binding settles there: each
//! article note under the glyph the class prints, the corresponding author's e-mail named "Correspondence: "
//! (2112.10068; OD #842), the "Full list of author information …" line a print flourish. Perl has no binding: OmniBus,
//! whose `\author` read "[" as the name. Guards `perfect_kernel_batch78m::bmcart_frontmatter_is_frontmatter`,
//! `perfect_kernel_batchbmcart`.
//!
//! The title, author and address printers map onto the frontmatter API as the class prints them (OD #460's rule);
//! witnesses and detail: `docs/archive/OD_FRONTMATTER_RECORDS_2026-11-15.md`, #842.
//!
//! The thanksbox's marks. The class prints its article notes and the correspondence only in the thanksbox at
//! `\end{fmbox}` (:1435-1443 `\auto@set@thanksbox`): `\printcorrtext` first (the corresponding author's mark, then
//! `\corref@text`, "Correspondence: ", :843, and the e-mail), then each `{artnotes}` note in `\bmcartnote@id@list`
//! order under its `\thanksmark`. Each mark steps `thanks`, printed `\getitemvalue{bmcsymbol}{n}` from
//! `*,\textdagger,\^{}` (:1095-1097); a note's `symbol` key is its mark and steps nothing (:1393-1398); a sole author's
//! correspondence prints no mark (:1076-1087); past the list the mark is empty (pdflatex errs on the aux label). The
//! corresponding author is the last with a `corref` key (:1218-1222), save with one address, where the key does nothing
//! (:1066-1074), else the first with an `email` (`\authorcorref@notset` through the aux, :944, :1166, :1212-1217). The
//! copies differ, so the binding reads which rule its copy has from the copy's own definitions: the 2017/07/31 class
//! makes every `corref` author corresponding, one mark and "Correspondence: a; b"
//! (`\xdef\corr@author@id{\corr@author@id,\author@id}` in `\author@fmt`, :1225; it ignores the key only for one address
//! and one author, :1072-1076; 2012.08156, 2101.05946), and one 2017 copy's `\endfrontmatter` never calls
//! `\set@authorcorref@notset`, so no e-mailed author corresponds by default (2409.06429).
//!
//! The binding settles this at `\end{fmbox}` (`\lx@bmcart@thanksbox`; nothing when the paper set its own `{thanksbox}`,
//! no correspondence where the paper's own `\auto@set@thanksbox` holds no `\printcorrtext`, no marks where it holds no
//! `\printartnotes`):
//! - each note contact carries the glyph its mark prints (`_fnmark`, read from the class's own list), so a note two
//!   names cite is one shared note under that mark, as printed (`symbol={\%}` `%`, `symbol={**}` `**`; OD #1054, the
//!   elsarticle `\fntext` precedent), and one a single name cites stays its contact (FIDELITY_CHARTER §4, "marks follow
//!   placement");
//! - the corresponding author's e-mail contact is named `\corref@text`, not "Email: " (the one contact, not a second
//!   copy of the address), and the correspondence's own mark on that name is not written; a `\corref@text` the paper
//!   empties (1902.08707) names nothing, the e-mail keeping "Email: ";
//! - with no `corref` key in force the first e-mailed author corresponds, the aux's settled state (pdflatex settles it
//!   on pass 3);
//! - several corresponding authors (the 2017 class) share one note under the correspondence's mark, `\corref@text` and
//!   their addresses joined by "; " (`\ead@sep`, :1475-1480), and their e-mails are not also contacts (a user ruling;
//!   the queued contact's address digests to nothing, which drops it; the note follows the names' article notes, the
//!   class prints it before them); every other author's e-mail stays a contact (a user ruling: more metadata);
//! - a mark past the list is an Error, as pdflatex errs on the label `\bmcsymbol@item@4` it writes, and leaves the note
//!   unmarked.
//!
//! Witness 2112.10068 (`Sharma1†, Jain2† … Chaterji1*`, `*Correspondence: schaterji@purdue.edu`, `† Equal contributor`;
//! the note had been "Note: Equal contributor" under each name, no glyph). Repros
//! `sectioning-frontmatter/bmcart_marks_copy/` with the unmodified class, local only (its licence asks a changed copy
//! to be renamed); guards `perfect_kernel_batchbmcart::{shared_note_is_one_marked_note,
//! note_symbol_is_its_mark_and_steps_nothing, note_without_corresponding_author_takes_the_first_mark,
//! first_emailed_author_corresponds_without_corref, one_address_ignores_corref, last_corref_author_corresponds,
//! empty_correspondence_text_names_nothing, every_corref_author_shares_one_correspondence_in_the_2017_class,
//! note_symbol_is_the_mark_as_printed, fourth_mark_past_the_list_errs, own_thanksbox_printing_neither_marks_nothing}`
//! (the 2017 one beside the 2017 class, `bmcart2017_copy/`). (OD #842)
use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

const BMCART: RawRead = RawRead {
  shipped: true,
  ..RawRead::new("bmcart", "cls")
};

/// The `key=value` pairs of a keyval list at its top level, each value without the spaces and the one pair of braces
/// around it (`addressref={cmu1,eth}`: `cmu1,eth`); a key given no value (`corref`, :1153 its default) an empty one.
fn keyval_pairs(list: &Tokens) -> Vec<(String, Vec<Token>)> {
  let mut items: Vec<Vec<Token>> = vec![Vec::new()];
  let mut depth = 0usize;
  for t in list.unlist_ref() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ if depth == 0 && *t == T_OTHER!(",") => {
        items.push(Vec::new());
        continue;
      },
      _ => {},
    }
    if let Some(item) = items.last_mut() {
      item.push(*t);
    }
  }
  items
    .into_iter()
    .filter_map(|item| {
      let eq = item
        .iter()
        .position(|t| *t == T_OTHER!("="))
        .unwrap_or(item.len());
      let key = Tokens::new(item[..eq].to_vec())
        .to_string()
        .trim()
        .to_string();
      if key.is_empty() {
        return None;
      }
      let mut value: &[Token] = item.get(eq + 1..).unwrap_or_default();
      while let [first, rest @ ..] = value
        && first.get_catcode() == Catcode::SPACE
      {
        value = rest;
      }
      while let [rest @ .., last] = value
        && last.get_catcode() == Catcode::SPACE
      {
        value = rest;
      }
      if let [open, inner @ .., close] = value
        && open.get_catcode() == Catcode::BEGIN
        && close.get_catcode() == Catcode::END
      {
        value = inner;
      }
      Some((key, value.to_vec()))
    })
    .collect()
}

/// The authors read (the class's `author` counter, :1199).
const AUTHOR_COUNT: &str = "lx_bmcart_author_count";
/// The authors with a `corref` key, as `<n>,` each.
const CORREF_AUTHORS: &str = "lx_bmcart_corref_authors";
/// The first author with an `email` key.
const FIRST_EMAILED: &str = "lx_bmcart_first_emailed";
/// The corresponding authors the thanksbox settled, as `,<n>,` each.
const CORRESPONDING: &str = "lx_bmcart_corresponding";
/// The class makes every `corref` author a corresponding author (the 2017/07/31 class, :1225), not the last alone.
const CORREF_LISTS: &str = "lx_bmcart_corref_lists";
/// The class makes the first author with an `email` the corresponding author where no `corref` key works (:944).
const CORREF_DEFAULT: &str = "lx_bmcart_corref_default";
/// The article notes' ids, as `<id>,` each, in the order `\printartnotes` prints them (`\bmcartnote@id@list`, :1384).
const NOTE_IDS: &str = "lx_bmcart_note_ids";
/// The `symbol` key of note `<id>`, its id appended.
const NOTE_SYMBOL: &str = "lx_bmcart_note_symbol_";
/// The mark the thanksbox prints for note `<id>`, its id appended.
const NOTE_MARK: &str = "lx_bmcart_note_mark_";
/// The e-mail addresses of `corref` author `<n>` (the 2017 class), its number appended, as `a; b`.
const EMAILS: &str = "lx_bmcart_emails_";
/// The corresponding authors one shared correspondence note carries, as `,<n>,` each (the 2017 class, several).
const CORR_NOTE: &str = "lx_bmcart_corr_note";
/// That note's mark and its addresses.
const CORR_NOTE_MARK: &str = "lx_bmcart_corr_note_mark";
const CORR_NOTE_TEXT: &str = "lx_bmcart_corr_note_text";

/// What a mark prints (`*`, `\textdagger`, `\^{}`; a `symbol` key's `$\star$`, its math symbol's glyph; `**`), as
/// digested.
fn printed_mark(mark: Tokens) -> Result<String> {
  let ink: Vec<&Token> = mark
    .unlist_ref()
    .iter()
    .filter(|t| {
      !matches!(
        t.get_catcode(),
        Catcode::SPACE | Catcode::BEGIN | Catcode::END
      )
    })
    .collect();
  if let [open, symbol, close] = ink.as_slice()
    && open.get_catcode() == Catcode::MATH
    && close.get_catcode() == Catcode::MATH
    && let Some(glyph) = math_symbol_glyph(symbol)
  {
    return Ok(glyph);
  }
  Ok(digest_text(mark)?.to_string().trim().to_string())
}

/// The glyph of the class's `thanks` counter at `n` (:1095-1097 `\thethanks`, `\getitemvalue{bmcsymbol}{n}`: *, †,
/// ^), none past its list, where pdflatex prints none (and errs on the label it writes).
fn thanks_mark(n: usize) -> Result<String> {
  Ok(
    match lookup_definition(&T_CS!(s!("\\bmcsymbol@item@{n}")))? {
      Some(defn) => match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => printed_mark(body.clone())?,
        _ => String::new(),
      },
      None => String::new(),
    },
  )
}

/// Whether the class's macro `cs` holds `pattern` in its body.
fn body_holds(cs: &str, pattern: &[Token]) -> Result<bool> {
  Ok(match lookup_definition(&T_CS!(cs))? {
    Some(defn) => matches!(defn.get_expansion(), Some(ExpansionBody::Tokens(body))
      if body.unlist_ref().windows(pattern.len()).any(|at| at == pattern)),
    None => false,
  })
}

/// An `id` key's value as the characters it is spelled with: bmcart.cls reads ids only inside `\csname` (:1137-1154
/// `\csname addressref@\addressref@id\endcsname`, :1284-1289 `\csname address@\address@id\endcsname`), while the
/// frontmatter's `annotations` and `label` keys digest theirs (Perl Base_Utility.pool.ltxml:250-251), where `aalto_cs`
/// was a math subscript (2009.00252, 1403.3568).
fn id_chars(tokens: &[Token]) -> Vec<Token> { Explode!(Tokens::new(tokens.to_vec()).to_string()) }

/// `tokens` in braces.
fn braced(tokens: &[Token]) -> Vec<Token> {
  let mut out = Vec::with_capacity(tokens.len() + 2);
  out.push(T_BEGIN!());
  out.extend_from_slice(tokens);
  out.push(T_END!());
  out
}

LoadDefinitions!({
  if read_raw(&BMCART)? {
    // (the copies differ in who corresponds: 2112.10068's 2014/01/24 class the last `corref` author, :1219, 2012.08156's
    // and 2101.05946's 2017/07/31 one each, :1225 `\xdef\corr@author@id{\corr@author@id,\author@id}`; 2409.06429's
    // 2017 copy never makes the first e-mailed author one, its `\endfrontmatter` no `\set@authorcorref@notset`)
    let lists = body_holds("\\author@fmt", &[T_CS!("\\corr@author@id"), T_OTHER!(",")])?;
    assign_value(CORREF_LISTS, lists, Some(Scope::Global));
    let default = body_holds("\\endfrontmatter", &[T_CS!("\\set@authorcorref@notset")])?;
    assign_value(CORREF_DEFAULT, default, Some(Scope::Global));
    // :1034-1053: the title, its optional keys (`\setkeys{title}`) the page's
    DefMacro!("\\title@fmt[]{}", "\\lx@add@title{#2}");
    // :1198-1255: the author, its name parts as the printed name reads them (:1247-1249: `\inits` dropped, the others
    // as written), requesting the addresses its `addressref` and `presentaddressref` keys name; its `email` addresses
    // (`email={a@x, b@y}`, 1711.01177) its contacts, a possible corresponding author's named where the thanksbox decides
    DefMacro!("\\author@fmt[]{}", sub[(keys, name)] {
      let pairs = keys.as_ref().map(keyval_pairs).unwrap_or_default();
      let mut labels: Vec<Token> = Vec::new();
      // (:1153-1158, :1212-1222: the corresponding author, whom the thanksbox settles, `\lx@bmcart@thanksbox`, is one
      // with a `corref` key or the first with an `email`: its e-mail's name the class's "Correspondence: ")
      let n = lookup_int(AUTHOR_COUNT) + 1;
      assign_value(AUTHOR_COUNT, Stored::Int(n), Some(Scope::Global));
      let corref = pairs.iter().any(|(key, _)| key == "corref");
      if corref {
        let mut list = lookup_string(CORREF_AUTHORS);
        list.push_str(&s!("{n},"));
        assign_value(CORREF_AUTHORS, Stored::String(pin(&list)), Some(Scope::Global));
      }
      let first_emailed =
        lookup_int(FIRST_EMAILED) == 0 && pairs.iter().any(|(key, _)| key == "email");
      if first_emailed {
        assign_value(FIRST_EMAILED, Stored::Int(n), Some(Scope::Global));
      }
      for (key, value) in &pairs {
        if (key == "addressref" || key == "presentaddressref") && !value.is_empty() {
          if !labels.is_empty() {
            labels.push(T_OTHER!(","));
          }
          labels.extend(id_chars(value));
        }
        // (:1131-1143: the article notes its `noteref` key, and `thanksref`, whose alias it is, names; each id the
        // `note:`-labelled contact `\@bmcartnote` makes)
        if key == "noteref" || key == "thanksref" {
          for id in value.split(|t| *t == T_OTHER!(",")) {
            let id: Vec<Token> =
              id.iter().copied().filter(|t| t.get_catcode() != Catcode::SPACE).collect();
            if id.is_empty() {
              continue;
            }
            if !labels.is_empty() {
              labels.push(T_OTHER!(","));
            }
            labels.extend(ExplodeText!("note:"));
            labels.extend(id_chars(&id));
          }
        }
      }
      // (a 2017 class's `corref` author may share the correspondence note, `\lx@bmcart@corrnote`)
      let shares = corref && lookup_bool(CORREF_LISTS);
      if shares {
        if !labels.is_empty() {
          labels.push(T_OTHER!(","));
        }
        labels.extend(ExplodeText!("note:lx@bmcart@corr"));
      }
      let mut out = TokenizeInternal!("\\lx@add@creator[role=author,annotations=").unlist();
      out.extend(braced(&labels));
      out.push(T_OTHER!("]"));
      let mut shown = TokenizeInternal!(
        "\\def\\inits#1{}\\def\\fnm#1{#1}\\def\\snm#1{#1}\\def\\particle#1{#1}\\def\\suffix#1{#1}"
      )
      .unlist();
      shown.extend(name.unlist());
      out.extend(braced(&braced(&shown)));
      for (key, value) in &pairs {
        if key != "email" {
          continue;
        }
        for address in value.split(|t| *t == T_OTHER!(",") || *t == T_OTHER!(";")) {
          let address: Vec<Token> =
            address.iter().copied().filter(|t| t.get_catcode() != Catcode::SPACE).collect();
          if !address.is_empty() {
            out.extend(TokenizeInternal!("\\lx@add@email").unlist());
            if corref || first_emailed {
              let name = s!("[name={{\\lx@bmcart@emailname{{{n}}}}}]");
              out.extend(TokenizeInternal!(TeXString::assembled(name)).unlist());
            }
            if shares {
              let key = s!("{EMAILS}{n}");
              let mut list = lookup_string(&key);
              if !list.is_empty() {
                list.push_str("; ");
              }
              list.push_str(&Tokens::new(address.clone()).to_string());
              assign_value(&key, Stored::String(pin(&list)), Some(Scope::Global));
              let mut held = TokenizeInternal!(TeXString::assembled(s!("\\lx@bmcart@email{{{n}}}"))).unlist();
              held.extend(braced(&address));
              out.extend(braced(&held));
            } else {
              out.extend(braced(&address));
            }
          }
        }
      }
      Ok(Tokens::new(out))
    });
    // :1287-1296: the address, labelled by its `id` key, else the class's `aff<n>`; its parts as the class prints them
    // (:1298-1304 `\address@definitions`, without the space its body opens with; a `\\` the kernel's line break)
    DefMacro!("\\address@fmt[]{}", sub[(keys, text)] {
      let n = lookup_int("lx_bmcart_address_count") + 1;
      assign_value("lx_bmcart_address_count", Stored::Int(n), Some(Scope::Global));
      let id = keys
        .as_ref()
        .map(keyval_pairs)
        .unwrap_or_default()
        .into_iter()
        .find(|(key, _)| key == "id")
        .map(|(_, value)| value)
        .unwrap_or_else(|| ExplodeText!(&s!("aff{n}")));
      let mut out = TokenizeInternal!("\\lx@add@contact[role=affiliation,label=").unlist();
      out.extend(braced(&id_chars(&id)));
      out.push(T_OTHER!("]"));
      let mut shown = TokenizeInternal!(
        "\\def\\orgdiv#1{#1}\\def\\orgname#1{#1}\\def\\street#1{#1}\\def\\postcode#1{#1}\\def\\postbox#1{#1}\\def\\city#1{#1}\\def\\state#1{#1}\\def\\cny#1{#1}\\let\\interref\\surl"
      )
      .unlist();
      shown.extend(text.unlist());
      out.extend(braced(&braced(&shown)));
      Ok(Tokens::new(out))
    });
    // :1391-1395: an article note (`\note[id=n1]{Corresponding author}` in `{artnotes}`, :1371-1378), which the class
    // stores by its `id` for `\printartnotes` (:1406-1409) to print under the title block's rule (:999-1002
    // `\auto@set@thanksbox`, :1440-1447), a note of the authors whose `noteref` names it, as elsart_support_core's
    // `\fntext[label]` is (1507.06515 "Corresponding author", 2007.00437 "Second corresponding author: …", 2112.10068
    // "Equal contributor"), under the mark the thanksbox prints for it (`\lx@bmcart@notemark`)
    DefMacro!("\\@bmcartnote[]{}", sub[(keys, text)] {
      let pairs = keys.as_ref().map(keyval_pairs).unwrap_or_default();
      let id = pairs
        .iter()
        .find(|(key, _)| key == "id")
        .map(|(_, value)| value.clone())
        .filter(|value| !value.is_empty());
      let mut out = TokenizeInternal!("\\lx@add@contact[role=note").unlist();
      let mut shown = Vec::new();
      if let Some(id) = id {
        out.extend(TokenizeInternal!(",label=").unlist());
        let mut label = ExplodeText!("note:");
        label.extend(id_chars(&id));
        out.extend(braced(&label));
        let id = Tokens::new(id).to_string();
        let mut ids = lookup_string(NOTE_IDS);
        ids.push_str(&s!("{id},"));
        assign_value(NOTE_IDS, Stored::String(pin(&ids)), Some(Scope::Global));
        let symbol = pairs.iter().find(|(key, _)| key == "symbol").map(|(_, value)| value);
        if let Some(symbol) = symbol {
          let symbol = Stored::Tokens(Tokens::new(symbol.clone()));
          assign_value(&s!("{NOTE_SYMBOL}{id}"), symbol, Some(Scope::Global));
        }
        shown = TokenizeInternal!("\\lx@bmcart@notemark").unlist();
        shown.extend(braced(&ExplodeText!(&id)));
      }
      out.push(T_OTHER!("]"));
      shown.extend(text.unlist());
      out.extend(braced(&shown));
      Ok(Tokens::new(out))
    });
    // The mark of note `#1`, read where the frontmatter digests the note: the one the thanksbox gave it, the class's
    // footnote mark (`_fnmark`) the frontmatter shows on every name carrying the note (OD #1054).
    DefMacro!("\\lx@bmcart@notemark{}", sub[(id)] {
      let glyph = lookup_string(&s!("{NOTE_MARK}{}", id.to_string().trim()));
      Ok(if glyph.is_empty() {
        Tokens::default()
      } else {
        // (the glyph as characters, never re-read: `symbol={\%}` prints "%")
        let mut out = TokenizeInternal!("\\lx@fm@entry@attr").unlist();
        out.extend(braced(&ExplodeText!("_fnmark")));
        out.extend(braced(&ExplodeText!(&glyph)));
        Tokens::new(out)
      })
    });
    // :993-1012: the `{fmbox}` only holds the frontmatter calls; its end prints the thanksbox
    DefMacro!("\\bmc@fmbox", "");
    DefMacro!(
      "\\bmc@endfmbox",
      "\\lx@bmcart@thanksbox\\lx@bmcart@corrnote"
    );
    // :1435-1463 `\auto@set@thanksbox`: who corresponds and the mark each note prints, as `\printcorrtext` and
    // `\printartnotes` settle them (OD #842; pdflatex, 2112.10068: "*Correspondence: schaterji@purdue.edu", "† Equal contributor").
    DefPrimitive!("\\lx@bmcart@thanksbox", sub[()] {
      if !matches!(lookup_definition(&T_CS!("\\auto@set@thanksbox"))?,
        Some(defn) if matches!(defn.get_expansion(), Some(ExpansionBody::Tokens(_))))
      {
        return Ok(Vec::new());
      }
      let corref: Vec<i64> =
        lookup_string(CORREF_AUTHORS).split(',').filter_map(|n| n.parse().ok()).collect();
      let (authors, addresses) = (lookup_int(AUTHOR_COUNT), lookup_int("lx_bmcart_address_count"));
      // (one address makes `corref` a key that does nothing, :1066-1074; the 2017 class only with one author too)
      let lists = lookup_bool(CORREF_LISTS);
      let keyed = !corref.is_empty() && (addresses != 1 || lists && authors != 1);
      let first_emailed = lookup_int(FIRST_EMAILED);
      // (a paper's own thanksbox printing neither, probe nonotes: no correspondence, no marks)
      let prints = |cs: &str| body_holds("\\auto@set@thanksbox", &[T_CS!(cs)]);
      let corresponding: Vec<i64> = match corref.last() {
        _ if !prints("\\printcorrtext")? => Vec::new(),
        Some(last) if keyed => if lists { corref.clone() } else { vec![*last] },
        _ if lookup_bool(CORREF_DEFAULT) && first_emailed > 0 => vec![first_emailed],
        _ => Vec::new(),
      };
      let mut step = 0;
      if !corresponding.is_empty() {
        let listed: String = corresponding.iter().map(|n| s!(",{n},")).collect();
        assign_value(CORRESPONDING, Stored::String(pin(&listed)), Some(Scope::Global));
        // (its mark, a single author's, is shown on no name, FIDELITY_CHARTER §4: the step alone)
        if authors != 1 {
          step = 1;
        }
        // (several, the 2017 class's: one "Correspondence: a; b" under one mark, :1475-1480 `\ead@sep`, a note the
        // names share, which carries their addresses: 2012.08156, 2101.05946)
        if corresponding.len() > 1 {
          let addresses: Vec<String> = corresponding
            .iter()
            .map(|n| lookup_string(&s!("{EMAILS}{n}")))
            .filter(|a| !a.is_empty())
            .collect();
          assign_value(CORR_NOTE, Stored::String(pin(&listed)), Some(Scope::Global));
          assign_value(CORR_NOTE_MARK, Stored::String(pin(thanks_mark(1)?)), Some(Scope::Global));
          assign_value(CORR_NOTE_TEXT, Stored::String(pin(addresses.join("; "))), Some(Scope::Global));
        }
      }
      if !prints("\\printartnotes")? {
        return Ok(Vec::new());
      }
      let ids = lookup_string(NOTE_IDS);
      let mut marked: Vec<&str> = Vec::new();
      for id in ids.split(',').filter(|id| !id.is_empty()) {
        let printed = match lookup_tokens(&s!("{NOTE_SYMBOL}{id}")) {
          Some(symbol) => printed_mark(symbol)?,
          None => {
            step += 1;
            let mark = thanks_mark(step)?;
            // (past `bmcsymbol` the mark is `\csname bmcsymbol@item@4\endcsname`, `\relax`: pdflatex errs on the label
            // it writes)
            if mark.is_empty() {
              Error!(
                "frontmatter",
                "mark",
                s!("bmcart: article note {id}'s mark is mark {step}, past the class's bmcsymbol list; kept unmarked")
              );
            }
            mark
          },
        };
        // (a repeated id keeps the label its first mark wrote, :334-338 `\safelabel`)
        if marked.contains(&id) {
          continue;
        }
        marked.push(id);
        if !printed.is_empty() {
          assign_value(&s!("{NOTE_MARK}{id}"), Stored::String(pin(&printed)), Some(Scope::Global));
        }
      }
      Ok(Vec::new())
    });
    // The correspondence note several corresponding authors share (the 2017 class, `\lx@bmcart@thanksbox`): the class's
    // `\corref@text` and their addresses, under the correspondence's mark.
    DefMacro!("\\lx@bmcart@corrnote", sub[()] {
      if lookup_string(CORR_NOTE).is_empty() {
        return Ok(Tokens::default());
      }
      let mut out = TokenizeInternal!("\\lx@add@contact[role=note,label=note:lx@bmcart@corr]").unlist();
      let mut shown = TokenizeInternal!("\\lx@fm@entry@attr").unlist();
      shown.extend(braced(&ExplodeText!("_fnmark")));
      shown.extend(braced(&ExplodeText!(&lookup_string(CORR_NOTE_MARK))));
      shown.extend(TokenizeInternal!("\\corref@text").unlist());
      shown.extend(ExplodeText!(&lookup_string(CORR_NOTE_TEXT)));
      out.extend(braced(&shown));
      Ok(Tokens::new(out))
    });
    // The address `#2` of author `#1`'s e-mail contact, read where the frontmatter digests it: none, which drops the
    // contact, where the shared correspondence note carries it.
    DefMacro!("\\lx@bmcart@email{}{}", sub[(n, address)] {
      Ok(if lookup_string(CORR_NOTE).contains(&s!(",{},", n.to_string().trim())) {
        Tokens::default()
      } else {
        address
      })
    });
    // The name of author `#1`'s e-mail, read where the frontmatter digests it: the corresponding author's the class's
    // `\corref@text` (:843 "Correspondence: "), as `\printcorrtext` prints it before the address (:1458-1463); one a
    // paper empties (1902.08707's `\setattribute{corref}{text}{}`) names nothing, the e-mail keeps its own name.
    DefMacro!("\\lx@bmcart@emailname{}", sub[(n)] {
      let corresponding = lookup_string(CORRESPONDING).contains(&s!(",{},", n.to_string().trim()));
      let printed = match lookup_definition(&T_CS!("\\corref@text"))? {
        Some(defn) => matches!(defn.get_expansion(), Some(ExpansionBody::Tokens(text))
          if text.unlist_ref().iter().any(|t| t.get_catcode() != Catcode::SPACE)),
        None => false,
      };
      Ok(if corresponding && printed {
        TokenizeInternal!("\\corref@text")
      } else {
        TokenizeInternal!("\\lx@contact@email@name")
      })
    });
  }
});
